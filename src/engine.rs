//! Backlight engine: a separate thread that talks to the EC and plays effects.
//! The UI sends commands through a channel; when the window closes the channel closes, the thread
//! restores the original brightness level and exits.

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::ec::WmiEc;
use crate::hook;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Static,
    Breath,
    Pulse,
    Strobe,
    Candle,
    Ramp,
    Reactive,
}

pub const EFFECTS: [Effect; 7] = [
    Effect::Static,
    Effect::Breath,
    Effect::Pulse,
    Effect::Strobe,
    Effect::Candle,
    Effect::Ramp,
    Effect::Reactive,
];

impl Effect {
    /// Whether the effect uses the speed slider.
    pub fn is_animated(self) -> bool {
        matches!(self, Effect::Breath | Effect::Pulse | Effect::Strobe | Effect::Candle | Effect::Ramp)
    }
}

/// Engine error (the UI text is translated into the selected language).
#[derive(Clone, Debug)]
pub enum EngineError {
    Connect(String),
    ReadLevel(String),
    Lost(String),
}

#[derive(Clone, Copy, Debug)]
pub enum Command {
    Level(u8),
    Effect(Effect),
    Speed(f32),
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub effect: Effect,
    pub level: u8,
    pub speed: f32,
    pub current: Option<u8>,
    pub firmware: String,
    pub error: Option<EngineError>,
    pub connected: bool,
    pub initial_level: Option<u8>,
}

pub struct SharedState {
    pub effect: Effect,
    pub level: u8,
    pub speed: f32,
    pub current: Option<u8>,
    pub firmware: String,
    pub error: Option<EngineError>,
    pub connected: bool,
    pub initial_level: Option<u8>,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            effect: Effect::Static,
            level: 3,
            speed: 1.0,
            current: None,
            firmware: String::new(),
            error: None,
            connected: false,
            initial_level: None,
        }
    }
}

impl SharedState {
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            effect: self.effect,
            level: self.level,
            speed: self.speed,
            current: self.current,
            firmware: self.firmware.clone(),
            error: self.error.clone(),
            connected: self.connected,
            initial_level: self.initial_level,
        }
    }
}

fn lock(shared: &Arc<Mutex<SharedState>>) -> std::sync::MutexGuard<'_, SharedState> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct EngineHandle {
    tx: Option<Sender<Command>>,
    join: Option<JoinHandle<()>>,
    pub shared: Arc<Mutex<SharedState>>,
}

impl EngineHandle {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::channel::<Command>();
        let shared = Arc::new(Mutex::new(SharedState::default()));
        let shared2 = Arc::clone(&shared);
        let join = thread::Builder::new()
            .name("backlight-engine".into())
            .spawn(move || engine_thread(rx, shared2))
            .ok();
        Self { tx: Some(tx), join, shared }
    }

    pub fn send(&self, cmd: Command) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(cmd);
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        lock(&self.shared).snapshot()
    }

    /// Stops the engine and waits for it to restore the original brightness.
    pub fn shutdown(&mut self) {
        self.tx.take();
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Animation keyframes: (sequence of levels, step duration in seconds).
fn keyframes(effect: Effect) -> Option<(&'static [u8], f64)> {
    match effect {
        Effect::Breath => Some((&[0, 1, 2, 3, 3, 2, 1], 0.30)),
        Effect::Pulse => Some((&[3, 0, 3, 0, 1, 0, 0, 0], 0.13)),
        Effect::Strobe => Some((&[3, 0], 0.07)),
        Effect::Ramp => Some((&[3, 2, 1, 0, 1, 2], 0.11)),
        _ => None,
    }
}

fn rand_u64(state: &mut u64) -> u64 {
    // xorshift64*
    let mut x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545F4914F6CDD1D)
}

fn rand_f64(state: &mut u64) -> f64 {
    (rand_u64(state) >> 11) as f64 / ((1u64 << 53) as f64)
}

fn engine_thread(rx: Receiver<Command>, shared: Arc<Mutex<SharedState>>) {
    let mut ctrl: Option<WmiEc> = None;
    let mut orig: Option<u8> = None;
    let mut initial_synced = false;

    let (mut effect, mut level, mut speed) = {
        let s = lock(&shared);
        (s.effect, s.level, s.speed)
    };
    let mut phase = 0.0f64;
    let mut last_t = Instant::now();
    let mut last_written: Option<u8> = None;
    let mut next_candle = Instant::now();
    let mut candle_level = 3u8;
    let mut rng: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15)
        | 1;
    let mut next_connect = Instant::now();

    loop {
        // ---- commands from the UI ----
        let mut state_changed = false;
        let mut disconnected = false;
        loop {
            match rx.try_recv() {
                Ok(Command::Level(l)) => {
                    level = l.min(3);
                    state_changed = true;
                }
                Ok(Command::Effect(e)) => {
                    effect = e;
                    state_changed = true;
                }
                Ok(Command::Speed(s)) => {
                    speed = s.clamp(0.2, 5.0);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        if disconnected {
            break;
        }
        if state_changed {
            phase = 0.0;
            next_candle = Instant::now();
            last_t = Instant::now();
            last_written = None;
        }
        {
            let mut s = lock(&shared);
            s.effect = effect;
            s.level = level;
            s.speed = speed;
        }

        // ---- connect / reconnect ----
        if ctrl.is_none() && Instant::now() >= next_connect {
            match WmiEc::connect() {
                Ok(c) => match c.get_level() {
                    Ok(lv) => {
                        let mut s = lock(&shared);
                        if orig.is_none() {
                            orig = Some(lv);
                            s.initial_level = Some(lv);
                        }
                        if !initial_synced {
                            initial_synced = true;
                            level = lv;
                            s.level = lv;
                        }
                        s.firmware = c.firmware.clone();
                        s.connected = true;
                        s.error = None;
                        s.current = Some(lv);
                        last_written = Some(lv);
                        drop(s);
                        ctrl = Some(c);
                    }
                    Err(e) => {
                        let mut s = lock(&shared);
                        s.connected = false;
                        s.error = Some(EngineError::ReadLevel(e));
                        next_connect = Instant::now() + Duration::from_millis(300);
                    }
                },
                Err(e) => {
                    let mut s = lock(&shared);
                    s.connected = false;
                    s.error = Some(EngineError::Connect(e));
                    next_connect = Instant::now() + Duration::from_millis(300);
                }
            }
        }

        // ---- compute the target level ----
        let now = Instant::now();
        let dt = now.saturating_duration_since(last_t).as_secs_f64().min(0.25);
        last_t = now;

        let target: u8 = match effect {
            Effect::Static => level,
            Effect::Reactive => match hook::last_press_elapsed() {
                Some(age) if age < Duration::from_millis(100) => 3,
                Some(age) if age < Duration::from_millis(220) => 2,
                Some(age) if age < Duration::from_millis(360) => 1,
                _ => level,
            },
            Effect::Candle => {
                if now >= next_candle {
                    let r = rand_u64(&mut rng) % 10;
                    candle_level = match r {
                        0 => 0,
                        1 | 2 => 1,
                        3..=6 => 2,
                        _ => 3,
                    };
                    let dur = (0.05 + rand_f64(&mut rng) * 0.13) / speed.max(0.05) as f64;
                    next_candle = now + Duration::from_secs_f64(dur);
                }
                candle_level
            }
            other => {
                let (seq, step) = keyframes(other).unwrap_or((&[3, 0], 0.1));
                phase += dt * speed as f64;
                let idx = ((phase / step) as usize) % seq.len();
                seq[idx]
            }
        };

        // ---- write to EC when changed ----
        if last_written != Some(target) && ctrl.is_some() {
            let attempt = ctrl.as_ref().unwrap().set_level(target);
            let outcome: Result<(), String> = if attempt.is_ok() {
                Ok(())
            } else {
                // Lost connection: reconnect and try again.
                match WmiEc::connect() {
                    Ok(c2) => match c2.set_level(target) {
                        Ok(()) => {
                            ctrl = Some(c2);
                            Ok(())
                        }
                        Err(e) => Err(e),
                    },
                    Err(e) => Err(e),
                }
            };
            match outcome {
                Ok(()) => {
                    last_written = Some(target);
                    let mut s = lock(&shared);
                    s.current = Some(target);
                    s.connected = true;
                    s.error = None;
                    if let Some(c) = &ctrl {
                        s.firmware = c.firmware.clone();
                    }
                }
                Err(e) => {
                    let mut s = lock(&shared);
                    s.error = Some(EngineError::Lost(e));
                }
            }
        }

        thread::sleep(Duration::from_millis(8));
    }

    // ---- restore the brightness level that was active before launch ----
    if let (Some(c), Some(o)) = (&ctrl, orig) {
        let _ = c.set_level(o);
    }
}
