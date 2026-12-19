//! Тексты интерфейса на русском (RU), английском (EN) и китайском (ZH) языках.

use std::path::PathBuf;

use crate::engine::{Effect, EngineError};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Ru,
    En,
    Zh,
}

impl Lang {
    /// Язык интерфейса по умолчанию: английский.
    /// Последний выбранный язык хранится в `%APPDATA%\MSI Backlight\lang.txt`.
    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Lang::En;
        };
        match std::fs::read_to_string(path) {
            Ok(s) => match s.trim().to_ascii_lowercase().as_str() {
                "ru" => Lang::Ru,
                "zh" => Lang::Zh,
                _ => Lang::En,
            },
            Err(_) => Lang::En,
        }
    }

    pub fn save(self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, match self {
            Lang::Ru => "ru",
            Lang::En => "en",
            Lang::Zh => "zh",
        });
    }

    fn config_path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("LOCALAPPDATA"))?;
        Some(PathBuf::from(base).join("MSI Backlight").join("lang.txt"))
    }

    pub fn brightness(self) -> &'static str {
        match self {
            Lang::Ru => "ЯРКОСТЬ",
            Lang::En => "BRIGHTNESS",
            Lang::Zh => "亮度",
        }
    }

    pub fn effects(self) -> &'static str {
        match self {
            Lang::Ru => "ЭФФЕКТЫ",
            Lang::En => "EFFECTS",
            Lang::Zh => "效果",
        }
    }

    pub fn level(self, i: u8) -> &'static str {
        let i = (i & 3) as usize;
        match self {
            Lang::Ru => ["Выкл", "Низкий", "Средний", "Максимум"][i],
            Lang::En => ["Off", "Low", "Medium", "Maximum"][i],
            Lang::Zh => ["关闭", "低", "中", "最高"][i],
        }
    }

    pub fn effect_title(self, e: Effect) -> &'static str {
        match (self, e) {
            (Lang::Ru, Effect::Static) => "Статично",
            (Lang::Ru, Effect::Breath) => "Дыхание",
            (Lang::Ru, Effect::Pulse) => "Пульс",
            (Lang::Ru, Effect::Strobe) => "Строб",
            (Lang::Ru, Effect::Candle) => "Свеча",
            (Lang::Ru, Effect::Ramp) => "Рампа",
            (Lang::Ru, Effect::Reactive) => "Реакция на клавиши",
            (Lang::En, Effect::Static) => "Static",
            (Lang::En, Effect::Breath) => "Breathing",
            (Lang::En, Effect::Pulse) => "Pulse",
            (Lang::En, Effect::Strobe) => "Strobe",
            (Lang::En, Effect::Candle) => "Candle",
            (Lang::En, Effect::Ramp) => "Ramp",
            (Lang::En, Effect::Reactive) => "Key reaction",
            (Lang::Zh, Effect::Static) => "静态",
            (Lang::Zh, Effect::Breath) => "呼吸",
            (Lang::Zh, Effect::Pulse) => "脉冲",
            (Lang::Zh, Effect::Strobe) => "频闪",
            (Lang::Zh, Effect::Candle) => "烛光",
            (Lang::Zh, Effect::Ramp) => "波浪",
            (Lang::Zh, Effect::Reactive) => "按键反应",
        }
    }

    pub fn effect_hint(self, e: Effect) -> &'static str {
        match (self, e) {
            (Lang::Ru, Effect::Static) => "Горит выбранный уровень яркости.",
            (Lang::Ru, Effect::Breath) => "Плавное затухание и разгорание.",
            (Lang::Ru, Effect::Pulse) => "Двойной импульс, как сердцебиение.",
            (Lang::Ru, Effect::Strobe) => "Быстрое мигание максимум/выкл.",
            (Lang::Ru, Effect::Candle) => "Случайное живое мерцание.",
            (Lang::Ru, Effect::Ramp) => "Бегущая волна яркости 3→2→1→0→1→2.",
            (Lang::Ru, Effect::Reactive) => {
                "При нажатии любой клавиши: вспышка 3→2→1. Совет: выставьте уровень 0 или 1, чтобы вспышка была заметна."
            }
            (Lang::En, Effect::Static) => "Stays at the selected brightness level.",
            (Lang::En, Effect::Breath) => "Smooth fading out and glowing up.",
            (Lang::En, Effect::Pulse) => "Double pulse, like a heartbeat.",
            (Lang::En, Effect::Strobe) => "Fast flashing between maximum and off.",
            (Lang::En, Effect::Candle) => "Random lively flicker.",
            (Lang::En, Effect::Ramp) => "Running brightness wave 3→2→1→0→1→2.",
            (Lang::En, Effect::Reactive) => {
                "Any key press gives a flash 3→2→1. Tip: set level 0 or 1 so the flash is clearly visible."
            }
            (Lang::Zh, Effect::Static) => "保持所选亮度级别。",
            (Lang::Zh, Effect::Breath) => "平滑地渐暗和渐亮。",
            (Lang::Zh, Effect::Pulse) => "像心跳一样的双重脉冲。",
            (Lang::Zh, Effect::Strobe) => "在最高和关闭之间快速闪烁。",
            (Lang::Zh, Effect::Candle) => "随机自然闪烁。",
            (Lang::Zh, Effect::Ramp) => "流动的亮度波浪 3→2→1→0→1→2。",
            (Lang::Zh, Effect::Reactive) => {
                "按任意键时闪烁 3→2→1。提示：将亮度设为 0 或 1，闪烁会更明显。"
            }
        }
    }

    pub fn speed(self) -> &'static str {
        match self {
            Lang::Ru => "Скорость",
            Lang::En => "Speed",
            Lang::Zh => "速度",
        }
    }

    pub fn speed_note(self) -> &'static str {
        match self {
            Lang::Ru => "(только для анимаций)",
            Lang::En => "(animations only)",
            Lang::Zh => "(仅用于动画)",
        }
    }

    pub fn virtual_keyboard(self) -> &'static str {
        match self {
            Lang::Ru => "ВИРТУАЛЬНАЯ КЛАВИАТУРА",
            Lang::En => "VIRTUAL KEYBOARD",
            Lang::Zh => "虚拟键盘",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Lang::Ru => "Клавиша:",
            Lang::En => "Key:",
            Lang::Zh => "按键:",
        }
    }

    pub fn space(self) -> &'static str {
        match self {
            Lang::Ru => "Пробел",
            Lang::En => "Space",
            Lang::Zh => "空格",
        }
    }

    pub fn connecting(self) -> &'static str {
        match self {
            Lang::Ru => "Подключение к MSI_ACPI…",
            Lang::En => "Connecting to MSI_ACPI…",
            Lang::Zh => "正在连接 MSI_ACPI…",
        }
    }

    pub fn status_connected(self, firmware: &str, level_text: &str) -> String {
        match self {
            Lang::Ru => format!("● Подключено  ·  прошивка {firmware}  ·  сейчас: {level_text}"),
            Lang::En => format!("● Connected  ·  firmware {firmware}  ·  now: {level_text}"),
            Lang::Zh => format!("● 已连接  ·  固件 {firmware}  ·  当前: {level_text}"),
        }
    }

    pub fn level_display(self, level: Option<u8>) -> String {
        match level {
            Some(c) => format!("{} ({})", self.level(c), c & 3),
            None => "−".to_string(),
        }
    }

    pub fn error(self, e: &EngineError) -> String {
        match (self, e) {
            (Lang::Ru, EngineError::Connect(d)) => format!("Не удалось подключиться к MSI_ACPI: {d}"),
            (Lang::En, EngineError::Connect(d)) => format!("Failed to connect to MSI_ACPI: {d}"),
            (Lang::Zh, EngineError::Connect(d)) => format!("无法连接到 MSI_ACPI：{d}"),
            (Lang::Ru, EngineError::ReadLevel(d)) => format!("Не удалось прочитать уровень подсветки: {d}"),
            (Lang::En, EngineError::ReadLevel(d)) => format!("Failed to read the backlight level: {d}"),
            (Lang::Zh, EngineError::ReadLevel(d)) => format!("无法读取背光亮度：{d}"),
            (Lang::Ru, EngineError::Lost(d)) => format!("Потеряна связь с EC: {d}"),
            (Lang::En, EngineError::Lost(d)) => format!("Lost connection to the EC: {d}"),
            (Lang::Zh, EngineError::Lost(d)) => format!("与 EC 的连接已断开：{d}"),
        }
    }

    pub fn model_unknown(self) -> &'static str {
        match self {
            Lang::Ru => "Модель не определена",
            Lang::En => "Model not detected",
            Lang::Zh => "未检测到型号",
        }
    }

    pub fn untested_tag(self) -> &'static str {
        match self {
            Lang::Ru => "модель не из проверенных",
            Lang::En => "untested model",
            Lang::Zh => "未验证型号",
        }
    }

    pub fn whole_keyboard_note(self) -> &'static str {
        match self {
            Lang::Ru => "Подсветка действует на всю клавиатуру целиком (одна зона).",
            Lang::En => "The backlight affects the whole keyboard as a single zone.",
            Lang::Zh => "背光作用于整个键盘（单区）。",
        }
    }

    pub fn restore_note(self, initial: Option<u8>) -> String {
        match (self, initial) {
            (Lang::Ru, Some(lv)) => format!(
                "При закрытии окна возвращается исходный уровень яркости ({} · {}).",
                lv & 3,
                self.level(lv)
            ),
            (Lang::Ru, None) => "При закрытии окна возвращается исходный уровень яркости.".to_string(),
            (Lang::En, Some(lv)) => format!(
                "Closing the window restores the original brightness level ({} · {}).",
                lv & 3,
                self.level(lv)
            ),
            (Lang::En, None) => "Closing the window restores the original brightness level.".to_string(),
            (Lang::Zh, Some(lv)) => format!(
                "关闭窗口时将恢复原始亮度级别（{} · {}）。",
                lv & 3,
                self.level(lv)
            ),
            (Lang::Zh, None) => "关闭窗口时将恢复原始亮度级别。".to_string(),
        }
    }
}
