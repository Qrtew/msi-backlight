//! Раскладка виртуальной клавиатуры: подпись, виртуальный код клавиши (VK), ширина в юнитах.

use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Key {
    pub label: &'static str,
    pub vk: u32,
    pub units: f32,
}

const fn k(label: &'static str, vk: u32, units: f32) -> Key {
    Key { label, vk, units }
}

/// 6 рядов, в каждом ровно 15 юнитов ширины.
pub fn layout() -> Vec<Vec<Key>> {
    let row0 = vec![
        k("Esc", 0x1B, 1.0),
        k("F1", 0x70, 1.0), k("F2", 0x71, 1.0), k("F3", 0x72, 1.0), k("F4", 0x73, 1.0),
        k("F5", 0x74, 1.0), k("F6", 0x75, 1.0), k("F7", 0x76, 1.0), k("F8", 0x77, 1.0),
        k("F9", 0x78, 1.0), k("F10", 0x79, 1.0), k("F11", 0x7A, 1.0), k("F12", 0x7B, 1.0),
        k("PrtSc", 0x2C, 1.0), k("Del", 0x2E, 1.0),
    ];
    let row1 = vec![
        k("`", 0xC0, 1.0),
        k("1", 0x31, 1.0), k("2", 0x32, 1.0), k("3", 0x33, 1.0), k("4", 0x34, 1.0),
        k("5", 0x35, 1.0), k("6", 0x36, 1.0), k("7", 0x37, 1.0), k("8", 0x38, 1.0),
        k("9", 0x39, 1.0), k("0", 0x30, 1.0), k("-", 0xBD, 1.0), k("=", 0xBB, 1.0),
        k("Backspace", 0x08, 2.0),
    ];
    let row2 = vec![
        k("Tab", 0x09, 1.5),
        k("Q", 0x51, 1.0), k("W", 0x57, 1.0), k("E", 0x45, 1.0), k("R", 0x52, 1.0),
        k("T", 0x54, 1.0), k("Y", 0x59, 1.0), k("U", 0x55, 1.0), k("I", 0x49, 1.0),
        k("O", 0x4F, 1.0), k("P", 0x50, 1.0), k("[", 0xDB, 1.0), k("]", 0xDD, 1.0),
        k("\\", 0xDC, 1.5),
    ];
    let row3 = vec![
        k("Caps", 0x14, 1.75),
        k("A", 0x41, 1.0), k("S", 0x53, 1.0), k("D", 0x44, 1.0), k("F", 0x46, 1.0),
        k("G", 0x47, 1.0), k("H", 0x48, 1.0), k("J", 0x4A, 1.0), k("K", 0x4B, 1.0),
        k("L", 0x4C, 1.0), k(";", 0xBA, 1.0), k("'", 0xDE, 1.0),
        k("Enter", 0x0D, 2.25),
    ];
    let row4 = vec![
        k("Shift", 0xA0, 2.25),
        k("Z", 0x5A, 1.0), k("X", 0x58, 1.0), k("C", 0x43, 1.0), k("V", 0x56, 1.0),
        k("B", 0x42, 1.0), k("N", 0x4E, 1.0), k("M", 0x4D, 1.0),
        k(",", 0xBC, 1.0), k(".", 0xBE, 1.0), k("/", 0xBF, 1.0),
        k("Shift", 0xA1, 2.75),
    ];
    let row5 = vec![
        k("Ctrl", 0xA2, 1.25), k("Win", 0x5B, 1.25), k("Alt", 0xA4, 1.25),
        k("", 0x20, 7.5),
        k("Alt", 0xA5, 1.25), k("Win", 0x5C, 1.25), k("Ctrl", 0xA3, 1.25),
    ];
    vec![row0, row1, row2, row3, row4, row5]
}

/// Имена клавиш для строки «Клавиша: ...» (пробел подставляется из i18n).
pub fn names(rows: &[Vec<Key>]) -> HashMap<u32, &'static str> {
    let mut m = HashMap::new();
    for row in rows {
        for key in row {
            if !key.label.is_empty() {
                m.entry(key.vk).or_insert(key.label);
            }
        }
    }
    m.insert(0x25, "←");
    m.insert(0x26, "↑");
    m.insert(0x27, "→");
    m.insert(0x28, "↓");
    m.insert(0x24, "Home");
    m.insert(0x23, "End");
    m.insert(0x21, "PgUp");
    m.insert(0x22, "PgDn");
    m.insert(0x2D, "Ins");
    m
}
