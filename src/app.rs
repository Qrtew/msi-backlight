//! Интерфейс MSI Backlight на egui/eframe (тёмная тема, красный акцент).

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, CursorIcon, FontFamily, FontId, Frame, Margin, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};

use crate::engine::{Command, EngineHandle, Snapshot, EFFECTS};
use crate::hook;
use crate::i18n::Lang;
use crate::keyboard::{self, Key};
use crate::sysinfo::MachineInfo;

const BG: Color32 = Color32::from_rgb(0x13, 0x13, 0x17);
const PANEL: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x22);
const PANEL2: Color32 = Color32::from_rgb(0x26, 0x26, 0x2e);
const PANEL3: Color32 = Color32::from_rgb(0x30, 0x30, 0x3a);
const ACCENT: Color32 = Color32::from_rgb(0xe0, 0x24, 0x2e);
const ACCENT_HI: Color32 = Color32::from_rgb(0xff, 0x3b, 0x45);
const TEXT: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf5);
const DIM: Color32 = Color32::from_rgb(0x9a, 0x9a, 0xa6);
const OK: Color32 = Color32::from_rgb(0x4c, 0xd0, 0x7d);
const WARN: Color32 = Color32::from_rgb(0xe6, 0xb4, 0x50);
const KEY_BG: Color32 = Color32::from_rgb(0x2b, 0x2b, 0x35);
const KEY_BORDER: Color32 = Color32::from_rgb(0x3a, 0x3a, 0x46);
const KEY_TEXT: Color32 = Color32::from_rgb(0xcf, 0xcf, 0xd9);

pub const WINDOW_W: f32 = 934.0;
pub const WINDOW_H: f32 = 780.0;

fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8 };
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let segoe = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf");
    let segoe_bold = std::fs::read(r"C:\Windows\Fonts\segoeuib.ttf");
    let yahei = std::fs::read(r"C:\Windows\Fonts\msyh.ttc");
    let yahei_bold = std::fs::read(r"C:\Windows\Fonts\msyhbd.ttc");

    if let Ok(data) = segoe {
        fonts.font_data.insert("segoe".to_owned(), egui::FontData::from_owned(data));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".to_owned());
    }
    let prop_fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();

    // Китайские иероглифы: Microsoft YaHei (обычный).
    if let Ok(data) = yahei {
        fonts.font_data.insert("msyh".to_owned(), egui::FontData::from_owned(data));
        fonts.families.entry(FontFamily::Proportional).or_default().push("msyh".to_owned());
    }

    let mut bold_family = match segoe_bold {
        Ok(data) => {
            fonts.font_data.insert("segoe_bold".to_owned(), egui::FontData::from_owned(data));
            vec!["segoe_bold".to_owned()]
        }
        Err(_) => prop_fallback.into_iter().filter(|n| n != "msyh").collect(),
    };
    // Китайские иероглифы: Microsoft YaHei Bold, затем обычный как запасной.
    if let Ok(data) = yahei_bold {
        fonts.font_data.insert("msyhbd".to_owned(), egui::FontData::from_owned(data));
        bold_family.push("msyhbd".to_owned());
    }
    if fonts.font_data.contains_key("msyh") {
        bold_family.push("msyh".to_owned());
    }
    fonts.families.insert(FontFamily::Name("bold".into()), bold_family);
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.slider_width = 280.0;

    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = PANEL3;
    v.selection.bg_fill = ACCENT_HI;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.noninteractive.bg_fill = PANEL3;
    v.widgets.noninteractive.weak_bg_fill = PANEL3;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.bg_fill = PANEL3;
    v.widgets.inactive.weak_bg_fill = PANEL3;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.bg_fill = ACCENT_HI;
    v.widgets.hovered.weak_bg_fill = ACCENT_HI;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT;
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    style.visuals = v;
    ctx.set_style(style);
}

/// Кнопка с ручной отрисовкой: активная − красная, при наведении светлеет.
fn draw_button(ui: &mut egui::Ui, size: Vec2, label: &str, font: FontId, active: bool, enabled: bool) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let (bg, fg) = if !enabled {
        (PANEL2, DIM)
    } else if active {
        (ACCENT, Color32::WHITE)
    } else if resp.hovered() {
        (PANEL3, Color32::WHITE)
    } else {
        (PANEL2, TEXT)
    };
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(6.0), bg);
    p.text(rect.center(), Align2::CENTER_CENTER, label, font, fg);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

pub struct App {
    engine: EngineHandle,
    rows: Vec<Vec<Key>>,
    names: HashMap<u32, &'static str>,
    info: MachineInfo,
    lang: Lang,
    speed: f32,
    hook_ok: bool,
    smoke_deadline: Option<Instant>,
    smoke_log: Option<PathBuf>,
    smoke_done: bool,
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        smoke_secs: Option<f32>,
        smoke_log: Option<PathBuf>,
        hook_ok: bool,
        info: MachineInfo,
    ) -> Self {
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx);

        // winit уже зарегистрировал raw input; снимаем регистрацию клавиатуры,
        // иначе хук не получает клавиши, когда окно программы активно.
        hook::disable_keyboard_raw_input();

        let engine = EngineHandle::start();
        let rows = keyboard::layout();
        let names = keyboard::names(&rows);

        Self {
            engine,
            rows,
            names,
            info,
            lang: Lang::load(),
            speed: 1.0,
            hook_ok,
            smoke_deadline: smoke_secs.map(|s| Instant::now() + Duration::from_secs_f32(s.max(0.1))),
            smoke_log,
            smoke_done: false,
        }
    }

    fn body(&mut self, ui: &mut egui::Ui, snap: &Snapshot, keys: &hook::KeySnapshot, now: Instant, latest_key: &Option<String>) {
        // ---------- ЗАГОЛОВОК + ПЕРЕКЛЮЧАТЕЛЬ ЯЗЫКА ----------
        ui.horizontal(|ui| {
            ui.label(RichText::new("MSI Backlight").font(bold(26.0)).color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if draw_button(ui, Vec2::new(48.0, 26.0), "ENG", bold(11.5), self.lang == Lang::En, true) {
                    if self.lang != Lang::En {
                        self.lang = Lang::En;
                        self.lang.save();
                    }
                }
                if draw_button(ui, Vec2::new(48.0, 26.0), "РУС", bold(11.5), self.lang == Lang::Ru, true) {
                    if self.lang != Lang::Ru {
                        self.lang = Lang::Ru;
                        self.lang.save();
                    }
                }
                if draw_button(ui, Vec2::new(48.0, 26.0), "中文", bold(11.5), self.lang == Lang::Zh, true) {
                    if self.lang != Lang::Zh {
                        self.lang = Lang::Zh;
                        self.lang.save();
                    }
                }
            });
        });
        let lang = self.lang;
        ui.add_space(2.0);

        // ---------- МОДЕЛЬ (определяется автоматически) ----------
        let (subtitle, subtitle_color) = if self.info.detected() {
            let base = self.info.subtitle();
            if self.info.is_tested_model() {
                (base, DIM)
            } else {
                (format!("{base} · {}", lang.untested_tag()), WARN)
            }
        } else {
            (lang.model_unknown().to_string(), WARN)
        };
        ui.label(RichText::new(subtitle).font(font(12.0)).color(subtitle_color));
        ui.add_space(10.0);

        let gap = 6.0;

        Frame::none()
            .fill(PANEL)
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                // ширину берём у внутренней области панели, иначе ряд кнопок
                // получается шире панели и правый край окна обрезается
                let full_w = ui.available_width();
                let cell_w = (full_w - gap * 3.0) / 4.0;

                // ---------- ЯРКОСТЬ ----------
                ui.label(RichText::new(lang.brightness()).font(bold(12.0)).color(ACCENT_HI));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for i in 0..4u8 {
                        let label = format!("{} · {}", i, lang.level(i));
                        if draw_button(ui, Vec2::new(cell_w, 38.0), &label, bold(13.5), snap.level == i, true) {
                            self.engine.send(Command::Level(i));
                        }
                    }
                });

                // ---------- ЭФФЕКТЫ ----------
                ui.add_space(10.0);
                ui.label(RichText::new(lang.effects()).font(bold(12.0)).color(ACCENT_HI));
                ui.add_space(6.0);
                for row in 0..2 {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for col in 0..4 {
                            if let Some(&eff) = EFFECTS.get(row * 4 + col) {
                                let active = snap.effect == eff;
                                if draw_button(ui, Vec2::new(cell_w, 36.0), lang.effect_title(eff), bold(12.5), active, true) {
                                    self.engine.send(Command::Effect(eff));
                                }
                            }
                        }
                    });
                    if row == 0 {
                        ui.add_space(6.0);
                    }
                }
                ui.add_space(6.0);
                ui.label(RichText::new(lang.effect_hint(snap.effect)).font(font(12.0)).color(DIM));

                // ---------- СКОРОСТЬ ----------
                ui.add_space(6.0);
                let animated = snap.effect.is_animated();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.label(RichText::new(lang.speed()).font(bold(12.0)).color(if animated { TEXT } else { DIM }));
                    ui.spacing_mut().slider_width = 280.0;
                    let resp = ui.add_enabled(
                        animated,
                        egui::Slider::new(&mut self.speed, 0.4..=3.0).step_by(0.1).show_value(false),
                    );
                    if resp.changed() {
                        self.engine.send(Command::Speed(self.speed));
                    }
                    ui.label(
                        RichText::new(format!("×{:.1}", self.speed))
                            .font(bold(12.0))
                            .color(if animated { TEXT } else { DIM }),
                    );
                    ui.label(RichText::new(lang.speed_note()).font(font(11.0)).color(DIM));
                });
            });

        // ---------- СТАТУС ----------
        ui.add_space(10.0);
        let (status_text, status_color) = if let Some(err) = &snap.error {
            (format!("⚠ {}", lang.error(err)), ACCENT_HI)
        } else if !snap.connected {
            (lang.connecting().to_string(), DIM)
        } else {
            let lvl = lang.level_display(snap.current);
            (lang.status_connected(&snap.firmware, &lvl), OK)
        };
        ui.label(RichText::new(status_text).font(font(12.0)).color(status_color));
        ui.add_space(6.0);

        // ---------- ВИРТУАЛЬНАЯ КЛАВИАТУРА ----------
        let (head_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
        ui.painter().text(
            head_rect.left_center(),
            Align2::LEFT_CENTER,
            lang.virtual_keyboard(),
            bold(12.0),
            ACCENT_HI,
        );
        if let Some(name) = latest_key {
            ui.painter().text(
                head_rect.right_center(),
                Align2::RIGHT_CENTER,
                format!("{}  {name}", lang.key()),
                bold(12.0),
                TEXT,
            );
        }
        ui.add_space(4.0);

        // canvas
        let kb_w = ui.available_width();
        let n_rows = self.rows.len();
        let kh = 34.0f32;
        let kgap = 5.0f32;
        let km = 9.0f32;
        let kb_h = km * 2.0 + n_rows as f32 * kh + (n_rows as f32 - 1.0) * kgap;
        let (canvas, _) = ui.allocate_exact_size(Vec2::new(kb_w, kb_h), Sense::hover());
        let p = ui.painter();
        p.rect_filled(canvas, Rounding::same(8.0), PANEL);
        p.rect_stroke(canvas, Rounding::same(8.0), Stroke::new(1.0_f32, PANEL3));

        let unit = (kb_w - 2.0 * km + kgap) / 15.0;
        let mut y = canvas.top() + km;
        for row in &self.rows {
            let mut x = canvas.left() + km;
            for key in row {
                let w = key.units * unit - kgap;
                let r = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, kh));
                let inten = keys
                    .times
                    .get(&key.vk)
                    .map(|t| {
                        let age = now.saturating_duration_since(*t).as_secs_f32();
                        if age < 0.45 {
                            1.0 - age / 0.45
                        } else {
                            0.0
                        }
                    })
                    .unwrap_or(0.0);
                p.rect_filled(r, Rounding::same(4.0), mix(KEY_BG, ACCENT_HI, inten));
                p.rect_stroke(r, Rounding::same(4.0), Stroke::new(1.0_f32, KEY_BORDER));
                if !key.label.is_empty() {
                    let chars = key.label.chars().count();
                    let fnt = if chars == 1 { bold(12.5) } else { font(11.0) };
                    p.text(r.center(), Align2::CENTER_CENTER, key.label, fnt, KEY_TEXT);
                }
                x += key.units * unit;
            }
            y += kh + kgap;
        }
        // «дышащая» полоса под клавиатурой − отражает текущую ступень яркости
        let glow_t = match snap.current {
            Some(cur) => 0.15 + 0.75 * (cur.min(3) as f32 / 3.0),
            None => 0.0,
        };
        let glow_color = mix(PANEL, ACCENT_HI, glow_t);
        let glow = Rect::from_min_max(
            Pos2::new(canvas.left() + km, canvas.bottom() - 6.5),
            Pos2::new(canvas.right() - km, canvas.bottom() - 3.5),
        );
        p.rect_filled(glow, Rounding::same(1.5), glow_color);

        // ---------- ПРИМЕЧАНИЯ ----------
        ui.add_space(8.0);
        ui.label(RichText::new(lang.whole_keyboard_note()).font(font(11.0)).color(DIM));
        ui.add_space(4.0);
        ui.label(RichText::new(lang.restore_note(snap.initial_level)).font(font(11.0)).color(DIM));
    }

    fn finish_smoke(&mut self, ctx: &egui::Context, snap: &Snapshot, presses: u64, keys: &hook::KeySnapshot) {
        if self.smoke_done {
            return;
        }
        self.smoke_done = true;
        let mut vks: Vec<u32> = keys.times.keys().copied().collect();
        vks.sort();
        let vk_names: Vec<String> = vks
            .iter()
            .map(|vk| format!("0x{vk:02X}"))
            .collect();
        let msg = format!(
            "smoke: connected={} firmware={} level={:?} error={:?} presses={} keys=[{}] hook={}\n",
            snap.connected, snap.firmware, snap.current, snap.error, presses, vk_names.join(","), self.hook_ok
        );
        match &self.smoke_log {
            Some(path) => {
                let _ = std::fs::write(path, msg);
            }
            None => println!("{msg}"),
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let snap = self.engine.snapshot();
        let keys = hook::snapshot();
        let now = Instant::now();

        // синхронизируем локальное значение ползунка с движком
        self.speed = snap.speed.clamp(0.4, 3.0);

        // последняя нажатая клавиша для строки «Клавиша: ...»
        let latest_key: Option<String> = keys
            .times
            .iter()
            .max_by_key(|(_, t)| **t)
            .filter(|(_, t)| now.saturating_duration_since(**t) < Duration::from_millis(1500))
            .map(|(vk, _)| {
                if *vk == 0x20 {
                    self.lang.space().to_string()
                } else {
                    self.names
                        .get(vk)
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| format!("VK 0x{:02X}", vk))
                }
            });

        egui::CentralPanel::default().frame(Frame::none().fill(BG)).show(ctx, |ui| {
            Frame::none()
                .inner_margin(Margin::symmetric(18.0, 14.0))
                .show(ui, |ui| {
                    self.body(ui, &snap, &keys, now, &latest_key);
                });
        });

        if let Some(deadline) = self.smoke_deadline {
            if !self.smoke_done && Instant::now() >= deadline {
                let snap2 = self.engine.snapshot();
                let keys2 = hook::snapshot();
                self.finish_smoke(ctx, &snap2, keys2.press_count, &keys2);
            }
        }

        // ~30 кадров/с: нужны для плавного затухания подсветки клавиш и статуса
        ctx.request_repaint_after(Duration::from_millis(33));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.engine.shutdown();
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.engine.shutdown();
    }
}
