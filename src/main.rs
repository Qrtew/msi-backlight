//! MSI Backlight − управление подсветкой клавиатуры MSI Katana GF76 11UC (MS-17L2).
//!
//! Железо: однозонная красная подсветка, 4 уровня (0..3) через EC-регистр 0xD3 = 0x80 | уровень.
//! Доступ к EC: WMI root\wmi, класс MSI_ACPI (Get_Data / Set_Data) − без сторонних драйверов.
//! Нужны права администратора: программа сама запросит повышение через UAC.
//!
//! Режимы командной строки (для диагностики):
//!   --selftest        проверка записи/чтения всех 4 уровней (с возвратом исходного)
//!   --status          показать текущий уровень из EC
//!   --log <файл>      записать вывод диагностики в файл (полезно для GUI-сборки)
//!   --smoke <сек>     автотест окна: открыть, подождать N секунд, записать результат и закрыть

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case)]

mod app;
mod ec;
mod engine;
mod hook;
mod i18n;
mod keyboard;
mod sysinfo;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::{IsUserAnAdmin, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK, SW_SHOWNORMAL};

use ec::{WmiEc, EC_KBD, LEVEL_NAMES};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn is_admin() -> bool {
    unsafe { IsUserAnAdmin().as_bool() }
}

fn message_box(text: &str, caption: &str, style: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) {
    let t = wide(text);
    let c = wide(caption);
    unsafe {
        MessageBoxW(None, PCWSTR(t.as_ptr()), PCWSTR(c.as_ptr()), style);
    }
}

/// Заключает аргумент в кавычки, если в нём есть пробелы или кавычки.
fn quote_arg(s: &str) -> String {
    if !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c == '"') {
        s.to_string()
    } else {
        let mut out = String::from("\"");
        let mut backslashes = 0usize;
        for ch in s.chars() {
            if ch == '\\' {
                backslashes += 1;
            } else if ch == '"' {
                out.push_str(&"\\".repeat(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            } else {
                out.push_str(&"\\".repeat(backslashes));
                out.push(ch);
                backslashes = 0;
            }
        }
        out.push_str(&"\\".repeat(backslashes * 2));
        out.push('"');
        out
    }
}

/// Перезапуск себя с правами администратора (UAC). true − запуск инициирован.
fn try_elevate() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let params: String = args.iter().map(|a| quote_arg(a)).collect::<Vec<_>>().join(" ");
    let dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();

    let exe_w = wide(&exe.to_string_lossy());
    let params_w = wide(&params);
    let dir_w = wide(&dir.to_string_lossy());
    unsafe {
        let r = ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(exe_w.as_ptr()),
            PCWSTR(params_w.as_ptr()),
            PCWSTR(dir_w.as_ptr()),
            SW_SHOWNORMAL,
        );
        (r.0 as isize) > 32
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn emit(log_path: &Option<String>, text: &str) {
    match log_path {
        Some(p) => {
            let _ = std::fs::write(p, text);
        }
        None => println!("{text}"),
    }
}

/// Проверка записи/чтения всех 4 уровней яркости с возвратом исходного.
fn run_selftest(log_path: &Option<String>) {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
    }
    let mut lines: Vec<String> = Vec::new();
    let res: Result<(), String> = (|| {
        lines.push(format!("admin: {}", is_admin()));
        let t0 = Instant::now();
        let ctrl = WmiEc::connect()?;
        lines.push(format!(
            "connected in {:.1} ms, firmware={:?}",
            t0.elapsed().as_secs_f64() * 1000.0,
            ctrl.firmware
        ));

        let t0 = Instant::now();
        let mut v = 0u8;
        for _ in 0..10 {
            v = ctrl.read_byte(EC_KBD)?;
        }
        lines.push(format!(
            "read 0xD3 x10: {:.1} ms/call (value 0x{:02X})",
            t0.elapsed().as_secs_f64() * 100.0,
            v
        ));

        let orig = ctrl.get_level()?;
        lines.push(format!("original level: {orig}"));
        let mut all_ok = true;
        for lv in 0..=3u8 {
            let t0 = Instant::now();
            ctrl.set_level(lv)?;
            let dt = t0.elapsed().as_secs_f64() * 1000.0;
            let rb = ctrl.get_level()?;
            let good = rb == lv;
            all_ok &= good;
            lines.push(format!(
                "set {lv} -> readback {rb} (write {dt:.1} ms) {}",
                if good { "OK" } else { "FAIL" }
            ));
            std::thread::sleep(Duration::from_millis(250));
        }
        ctrl.set_level(orig)?;
        let rb = ctrl.get_level()?;
        lines.push(format!("restored: {rb}"));
        if !all_ok {
            return Err("не все уровни подтвердились при чтении".to_string());
        }
        Ok(())
    })();

    match res {
        Ok(()) => lines.push("RESULT: OK".to_string()),
        Err(e) => {
            lines.push(format!("ERROR: {e}"));
            lines.push("RESULT: FAIL".to_string());
        }
    }
    emit(log_path, &lines.join("\n"));
}

/// Текущее состояние EC (для диагностики).
fn run_status(log_path: &Option<String>) {
    let text = (|| -> Result<String, String> {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            );
        }
        let ctrl = WmiEc::connect()?;
        let lv = ctrl.get_level()?;
        let raw = ctrl.read_byte(EC_KBD)?;
        Ok(format!(
            "firmware={} level={} ({}) raw_0xD3=0x{:02X}",
            ctrl.firmware, lv, LEVEL_NAMES[(lv & 3) as usize], raw
        ))
    })()
    .unwrap_or_else(|e| format!("ERROR: {e}"));
    emit(log_path, &text);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let log_path = arg_value(&args, "--log");

    if !is_admin() {
        if try_elevate() {
            return;
        }
        message_box(
            "Для управления подсветкой нужны права администратора.\nЗапустите программу от имени администратора.",
            "MSI Backlight",
            MB_OK | MB_ICONERROR,
        );
        return;
    }

    if args.iter().any(|a| a == "--selftest") {
        run_selftest(&log_path);
        return;
    }
    if args.iter().any(|a| a == "--status") {
        run_status(&log_path);
        return;
    }

    // Один экземпляр GUI (два одновременно перезаписывали бы уровень друг друга).
    // Хэндл мьютекса живёт до конца main.
    let _instance_mutex = unsafe { CreateMutexW(None, false, w!("Local\\MSI_Backlight_Katana_GF76")) };
    match &_instance_mutex {
        Ok(_) => {
            if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                message_box(
                    "MSI Backlight уже запущена.\nЗакройте уже открытое окно программы.",
                    "MSI Backlight",
                    MB_OK | MB_ICONINFORMATION,
                );
                return;
            }
        }
        Err(e) => {
            message_box(&format!("Не удалось создать мьютекс программы: {e}"), "MSI Backlight", MB_OK | MB_ICONERROR);
            return;
        }
    }

    let smoke_secs: Option<f32> = arg_value(&args, "--smoke").and_then(|s| s.replace(',', ".").parse::<f32>().ok());
    let smoke_log: Option<PathBuf> = if smoke_secs.is_some() {
        log_path.clone().map(PathBuf::from)
    } else {
        None
    };

    // Модель, плата и версия BIOS определяются автоматически (реестр, данные UEFI).
    let info = sysinfo::MachineInfo::detect();
    let title = if info.product.is_empty() {
        "MSI Backlight".to_string()
    } else {
        format!("MSI Backlight − {}", info.product)
    };

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([app::WINDOW_W, app::WINDOW_H])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_title(&title),
        ..Default::default()
    };

    let hook_ok = hook::install();
    let run = eframe::run_native(
        &title,
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, smoke_secs, smoke_log, hook_ok, info)))),
    );
    if let Err(e) = run {
        let msg = format!("Не удалось запустить окно программы: {e}");
        if log_path.is_some() {
            emit(&log_path, &msg);
        }
        message_box(&msg, "MSI Backlight", MB_OK | MB_ICONERROR);
    }
}
