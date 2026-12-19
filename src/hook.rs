//! Глобальный низкоуровневый хук клавиатуры (WH_KEYBOARD_LL).
//! Ловит нажатия в любом приложении, пока работает MSI Backlight:
//! нужен для режима «Реакция на клавиши» и подсветки виртуальной клавиатуры.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

static TRACKER: OnceLock<Mutex<Tracker>> = OnceLock::new();
static HOOK_OK: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Tracker {
    down: HashSet<u32>,
    times: HashMap<u32, Instant>,
    last_press: Option<Instant>,
    press_count: u64,
}

fn tracker() -> &'static Mutex<Tracker> {
    TRACKER.get_or_init(|| Mutex::new(Tracker::default()))
}

/// Снимок состояния для UI: когда какие клавиши нажимались.
pub struct KeySnapshot {
    pub times: HashMap<u32, Instant>,
    pub press_count: u64,
}

pub fn snapshot() -> KeySnapshot {
    match tracker().lock() {
        Ok(t) => KeySnapshot { times: t.times.clone(), press_count: t.press_count },
        Err(_) => KeySnapshot { times: HashMap::new(), press_count: 0 },
    }
}

/// Сколько времени прошло с последнего нажатия клавиши (None — ещё не было).
pub fn last_press_elapsed() -> Option<Duration> {
    tracker().lock().ok().and_then(|t| t.last_press).map(|t| t.elapsed())
}

/// Отменяет регистрацию raw input для клавиатуры, которую делает winit
/// (eframe/egui) при создании окна.
///
/// Windows перестаёт вызывать низкоуровневый хук WH_KEYBOARD_LL для ввода,
/// пока на переднем плане окно процесса, зарегистрировавшего raw input
/// клавиатуры (проверено: без отмены хук не видит клавиши, когда окно
/// приложения активно; в других процессах и в фоне — видит).
/// egui не использует DeviceEvent::Key (только DeviceEvent мыши), а обычные
/// WM_KEYDOWN приходят как раньше — на работу интерфейса отмена не влияет.
pub fn disable_keyboard_raw_input() {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Input::{RegisterRawInputDevices, RAWINPUTDEVICE, RIDEV_REMOVE};
    let device = RAWINPUTDEVICE {
        usUsagePage: 0x01, // HID_USAGE_PAGE_GENERIC
        usUsage: 0x06,     // HID_USAGE_GENERIC_KEYBOARD
        dwFlags: RIDEV_REMOVE,
        hwndTarget: HWND(std::ptr::null_mut()),
    };
    unsafe {
        let _ = RegisterRawInputDevices(&[device], std::mem::size_of::<RAWINPUTDEVICE>() as u32);
    }
}

#[allow(dead_code)]
pub fn hook_installed() -> bool {
    HOOK_OK.load(Ordering::SeqCst)
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 {
        let wp = wparam.0 as u32;
        let is_down = wp == WM_KEYDOWN || wp == WM_SYSKEYDOWN;
        let is_up = wp == WM_KEYUP || wp == WM_SYSKEYUP;
        if is_down || is_up {
            let kb = *(lparam.0 as *const KBDLLHOOKSTRUCT);
            let vk = kb.vkCode;
            if let Ok(mut t) = tracker().lock() {
                if is_down {
                    if t.down.insert(vk) {
                        let now = Instant::now();
                        // подчищаем старые записи, чтобы карта не росла бесконечно
                        if t.times.len() > 64 {
                            t.times.retain(|_, ts| now.duration_since(*ts) < Duration::from_secs(2));
                        }
                        t.times.insert(vk, now);
                        t.last_press = Some(now);
                        t.press_count = t.press_count.wrapping_add(1);
                    }
                } else {
                    t.down.remove(&vk);
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// Устанавливает глобальный хук в отдельном потоке с циклом сообщений.
/// Возвращает true, если хук успешно установлен.
///
/// Вызывается из main до eframe::run_native. После создания окна App::new
/// снимает регистрацию raw input клавиатуры (см. disable_keyboard_raw_input):
/// без этого Windows не вызывает WH_KEYBOARD_LL, пока окно программы активно.
pub fn install() -> bool {
    let (tx, rx) = mpsc::channel::<bool>();
    thread::Builder::new()
        .name("keyboard-hook".into())
        .spawn(move || unsafe {
            let hmod = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
            match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0) {
                Ok(hook) => {
                    HOOK_OK.store(true, Ordering::SeqCst);
                    let _ = tx.send(true);
                    let mut msg = MSG::default();
                    // низкоуровневый хук вызывает колбэк через очередь сообщений этого потока
                    loop {
                        let r = GetMessageW(&mut msg, None, 0, 0);
                        if r.0 <= 0 {
                            break;
                        }
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    let _ = UnhookWindowsHookEx(hook);
                    HOOK_OK.store(false, Ordering::SeqCst);
                }
                Err(_) => {
                    let _ = tx.send(false);
                }
            }
        })
        .ok();
    rx.recv_timeout(Duration::from_secs(2)).unwrap_or(false)
}
