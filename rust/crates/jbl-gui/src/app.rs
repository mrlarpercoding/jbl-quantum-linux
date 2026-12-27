// app.rs — JBL Quantum control UI: Lighting / Sound / Equalizer / Info tabs.
//
// Visual language: JBL QuantumENGINE — near-black panels, JBL orange (#FF4713)
// accents, Quantum RGB highlights, rounded cards, and the Tux/Quantum logo.
//
// Borrow pattern: nested `ui.*` closures only mutate `self` fields and set local flags;
// device calls (which need `&mut self` methods or the `Arc<Device>`) happen outside those
// closures. This keeps the borrow checker happy without contortions.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, Stroke};
use eframe::CreationContext;
use jbl_core::device::{Device, Status};
use jbl_core::presets::{self, Frame};

use crate::eq;
use crate::logo;

// ---------------------------------------------------------------------------
// JBL QuantumENGINE palette
// ---------------------------------------------------------------------------
const JBL_ORANGE: Color32 = Color32::from_rgb(255, 71, 19); // #FF4713 brand
const JBL_BG: Color32 = Color32::from_rgb(13, 13, 16); // window / panel
const JBL_HEADER: Color32 = Color32::from_rgb(19, 19, 23);
const JBL_CARD: Color32 = Color32::from_rgb(24, 24, 29); // card fill
const JBL_CARD_BORDER: Color32 = Color32::from_rgb(44, 44, 52);
const JBL_TEXT: Color32 = Color32::from_rgb(240, 240, 243);
const JBL_WEAK: Color32 = Color32::from_rgb(148, 148, 156);
const JBL_TRACK: Color32 = Color32::from_rgb(46, 46, 54); // slider track
const JBL_HOVER: Color32 = Color32::from_rgb(38, 38, 45);
const JBL_DANGER: Color32 = Color32::from_rgb(255, 120, 100);

/// Build the QuantumENGINE dark theme.
fn jbl_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.panel_fill = JBL_BG;
    v.window_fill = JBL_BG;
    v.window_stroke = Stroke::new(1.0, JBL_CARD_BORDER);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(8);
    v.faint_bg_color = Color32::from_rgb(20, 20, 24); // table stripes
    v.extreme_bg_color = Color32::from_rgb(8, 8, 10); // text edits / scrollbar
    v.override_text_color = Some(JBL_TEXT);
    v.weak_text_color = Some(JBL_WEAK);
    v.hyperlink_color = JBL_ORANGE;
    v.selection.bg_fill = JBL_ORANGE; // drives the slider trailing fill
    v.button_frame = true;
    v.slider_trailing_fill = true;

    // Round every widget.
    v.widgets.noninteractive.corner_radius = CornerRadius::same(6);
    v.widgets.inactive.corner_radius = CornerRadius::same(6);
    v.widgets.hovered.corner_radius = CornerRadius::same(6);
    v.widgets.active.corner_radius = CornerRadius::same(6);
    v.widgets.open.corner_radius = CornerRadius::same(6);

    // Non-interactive: separators, window outlines.
    v.widgets.noninteractive.bg_fill = JBL_CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, JBL_CARD_BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, JBL_TEXT);

    // Inactive: buttons at rest, slider track.
    v.widgets.inactive.bg_fill = JBL_TRACK;
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(33, 33, 39);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, JBL_CARD_BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, JBL_TEXT);

    // Hovered: faint orange tint + orange outline.
    v.widgets.hovered.bg_fill = JBL_HOVER;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(54, 40, 36);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, JBL_ORANGE);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, JBL_TEXT);

    // Active: JBL orange (selected tab, slider grab, checkbox tick).
    v.widgets.active.bg_fill = JBL_ORANGE;
    v.widgets.active.weak_bg_fill = JBL_ORANGE;
    v.widgets.active.bg_stroke = Stroke::new(1.0, JBL_ORANGE);
    v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);

    // Open: combo dropdown.
    v.widgets.open.bg_fill = JBL_HOVER;
    v.widgets.open.weak_bg_fill = JBL_HOVER;
    v.widgets.open.bg_stroke = Stroke::new(1.0, JBL_ORANGE);
    v.widgets.open.fg_stroke = Stroke::new(1.0, JBL_TEXT);

    v
}

/// A horizontal Quantum-RGB rainbow gradient (for accent strips).
fn rgb_gradient(w: usize, h: usize) -> (Vec<u8>, usize, usize) {
    let stops = [
        [255.0, 59.0, 78.0],
        [255.0, 154.0, 60.0],
        [255.0, 233.0, 60.0],
        [60.0, 255.0, 142.0],
        [60.0, 233.0, 255.0],
        [90.0, 107.0, 255.0],
        [180.0, 76.0, 255.0],
        [255.0, 59.0, 78.0],
    ];
    let n = stops.len();
    let mut rgba = vec![0u8; w * h * 4];
    for x in 0..w {
        let t = x as f32 / (w - 1).max(1) as f32;
        let seg = t * (n - 1) as f32;
        let i = (seg as usize).min(n - 2);
        let f = seg - i as f32;
        let a = stops[i];
        let b = stops[i + 1];
        let r = (a[0] + (b[0] - a[0]) * f).round().clamp(0.0, 255.0) as u8;
        let g = (a[1] + (b[1] - a[1]) * f).round().clamp(0.0, 255.0) as u8;
        let bl = (a[2] + (b[2] - a[2]) * f).round().clamp(0.0, 255.0) as u8;
        for y in 0..h {
            let idx = (y * w + x) * 4;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = bl;
            rgba[idx + 3] = 255;
        }
    }
    (rgba, w, h)
}

/// A rounded, bordered "card" with an orange section title.
/// Plain Frame (not central_panel): central_panel pins the card to the
/// viewport height, which inside a ScrollArea clips the bottom controls
/// and defeats scrolling. Plain Frame sizes to content, so the scroll
/// area can actually scroll.
fn section<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::default()
        .fill(JBL_CARD)
        .stroke(Stroke::new(1.0, JBL_CARD_BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::vec2(16.0, 14.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(11.0)
                        .strong()
                        .color(JBL_ORANGE),
                );
            });
            ui.add_space(9.0);
            add(ui)
        })
        .inner
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Lighting,
    Sound,
    Equalizer,
    Info,
}

pub struct JblApp {
    device: Option<Arc<Device>>,
    device_err: Option<String>,
    status: Option<Status>,
    last_status: Instant,

    // Lighting
    light_on: bool,
    color: [f32; 3], // 0..1 for egui::color_edit_button_rgb
    preset_idx: usize,
    anim_speed: u8,
    applying: Arc<AtomicBool>,

    // Sound
    sidetone: u8,
    standby: u8,
    /// Boom-mic LED (write-only output report; local state only).
    led_on: bool,
    last_reconnect: Instant,

    // Equalizer
    eq_info: Option<eq::EqInfo>,
    eq_checked: bool,
    eq_enabled: bool,
    eq_gains: [f32; 10],
    eq_preset_sel: usize,
    eq_msg: String,

    tab: Tab,

    // Textures
    logo_tex: egui::TextureHandle,
    rgb_tex: egui::TextureHandle,

    /// When true, the X button hides to the tray instead of quitting.
    /// Persisted in ~/.config/jbl-quantum/close-to-tray.
    close_to_tray: Arc<AtomicBool>,
}

fn prefs_path() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|h| {
        std::path::PathBuf::from(h).join(".config/jbl-quantum/close-to-tray")
    })
}

pub fn load_close_to_tray() -> bool {
    prefs_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| s.trim() == "1")
        .unwrap_or(false)
}

pub fn save_close_to_tray(v: bool) {
    if let Some(p) = prefs_path() {
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(p, if v { "1\n" } else { "0\n" });
    }
}

impl JblApp {
    pub fn new(cc: &CreationContext<'_>, close_to_tray: Arc<AtomicBool>) -> Self {
        cc.egui_ctx.set_visuals(jbl_visuals());

        let logo_tex = {
            let (rgba, w, h) = logo::decode_logo();
            let img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
            cc.egui_ctx.load_texture("jbl_logo", img, egui::TextureOptions::LINEAR)
        };
        let rgb_tex = {
            let (rgba, w, h) = rgb_gradient(512, 8);
            let img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
            cc.egui_ctx.load_texture("jbl_rgb", img, egui::TextureOptions::LINEAR)
        };

        let (device, device_err) = match Device::open() {
            Ok(d) => (Some(Arc::new(d)), None),
            Err(e) => (None, Some(e.to_string())),
        };
        let mut app = JblApp {
            device,
            device_err,
            status: None,
            last_status: Instant::now() - Duration::from_secs(10), // force first refresh
            light_on: false,
            color: [0.2, 1.0, 0.8],
            preset_idx: 0,
            anim_speed: 100,
            applying: Arc::new(AtomicBool::new(false)),
            sidetone: 0,
            standby: 6,
            led_on: true,
            last_reconnect: Instant::now(),
            eq_info: None,
            eq_checked: false,
            eq_enabled: false,
            eq_gains: [0.0; 10],
            eq_preset_sel: 0,
            eq_msg: String::new(),
            tab: Tab::Lighting,
            logo_tex,
            rgb_tex,
            close_to_tray,
        };
        app.refresh_status();
        app
    }

    fn refresh_status(&mut self) {
        if self.applying.load(Ordering::SeqCst) {
            return; // device is busy applying a lighting preset
        }
        if let Some(dev) = &self.device {
            self.status = Some(dev.status());
            self.last_status = Instant::now();
            if let Some(st) = &self.status {
                self.light_on = st.lighting.unwrap_or(0) != 0;
                self.sidetone = st.sidetone.unwrap_or(0);
                self.standby = st.standby.unwrap_or(6);
            }
        }
    }

    fn connect(&mut self) {
        match Device::open() {
            Ok(d) => {
                self.device = Some(Arc::new(d));
                self.device_err = None;
                self.refresh_status();
            }
            Err(e) => self.device_err = Some(e.to_string()),
        }
    }

    /// Apply a lighting preset on a background thread (apply_frames blocks ~3s).
    fn apply_preset(&mut self) {
        // Ignore clicks while a preset is already applying: two threads writing
        // keyframes to the same hidraw fd interleave and corrupt the sequence.
        if self.applying.swap(true, Ordering::SeqCst) {
            return;
        }
        // The Animation speed slider is the speed override; previously it was
        // dead UI and apply_preset always used the preset's built-in speed.
        let speed = self.anim_speed;
        let frames: &'static [Frame] = presets::PRESETS[self.preset_idx].frames;
        if let Some(dev) = self.device.clone() {
            let applying = self.applying.clone();
            std::thread::spawn(move || {
                dev.apply_frames(speed, frames);
                applying.store(false, Ordering::SeqCst);
            });
        } else {
            self.applying.store(false, Ordering::SeqCst);
        }
    }

    // ---- Header ----

    fn ui_header(&self, ui: &mut egui::Ui) {
        egui::Frame::central_panel(ui.style())
            .fill(JBL_HEADER)
            .stroke(Stroke::new(1.0, JBL_CARD_BORDER))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::vec2(16.0, 12.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Image::from_texture(&self.logo_tex)
                            .max_size(egui::vec2(48.0, 48.0))
                            .corner_radius(CornerRadius::same(10)),
                    );
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("JBL")
                                    .size(24.0)
                                    .strong()
                                    .color(JBL_TEXT),
                            );
                            ui.label(
                                egui::RichText::new("QUANTUM")
                                    .size(24.0)
                                    .strong()
                                    .color(JBL_ORANGE),
                            );
                        });
                        ui.label(
                            egui::RichText::new("Quantum610 Wireless  ·  Control Center")
                                .size(12.0)
                                .weak(),
                        );
                    });
                    // Status pill: dot + label + battery, right-aligned.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (dot, label) = match (&self.device, &self.status) {
                            (Some(_), Some(s)) => match s.link {
                                Some(1) => (Color32::from_rgb(90, 220, 130), "Connected"),
                                Some(_) => (Color32::from_rgb(255, 200, 60), "Headset off"),
                                None => (Color32::from_rgb(90, 220, 130), "Connected"),
                            },
                            _ => (JBL_DANGER, "Disconnected"),
                        };
                        egui::Frame::default()
                            .fill(Color32::from_rgb(20, 20, 24))
                            .stroke(Stroke::new(1.0, JBL_CARD_BORDER))
                            .corner_radius(CornerRadius::same(16))
                            .inner_margin(egui::vec2(12.0, 6.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new("●").color(dot));
                                    ui.label(egui::RichText::new(label).color(JBL_TEXT));
                                    if let Some(s) = &self.status {
                                        if let Some(b) = s.battery {
                                            ui.label(
                                                egui::RichText::new(format!("{b}%"))
                                                    .color(JBL_WEAK),
                                            );
                                        }
                                        // Report 0x67: 0 = muted, non-zero = unmuted.
                                        if s.mute.unwrap_or(1) == 0 {
                                            ui.label(
                                                egui::RichText::new("muted").color(JBL_DANGER),
                                            );
                                        }
                                    }
                                });
                            });
                    });
                });
            });
    }

    // ---- Tab bar ----

    fn ui_tabs(&mut self, ui: &mut egui::Ui) {
        // Segmented control: one shared pill, equal-width segments.
        egui::Frame::default()
            .fill(Color32::from_rgb(20, 20, 24))
            .stroke(Stroke::new(1.0, JBL_CARD_BORDER))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::vec2(4.0, 4.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let tabs = [
                        (Tab::Lighting, "Lighting"),
                        (Tab::Sound, "Sound"),
                        (Tab::Equalizer, "Equalizer"),
                        (Tab::Info, "Info"),
                    ];
                    for (tab, label) in tabs {
                        let selected = self.tab == tab;
                        let rt = egui::RichText::new(label)
                            .size(14.0)
                            .color(if selected { Color32::WHITE } else { JBL_WEAK })
                            .strong();
                        let btn = egui::Button::new(rt)
                            .fill(if selected { JBL_ORANGE } else { Color32::TRANSPARENT })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7))
                            .min_size(egui::vec2(120.0, 32.0));
                        if ui.add(btn).clicked() {
                            self.tab = tab;
                        }
                    }
                });
            });
    }

    // ---- Lighting tab ----

    fn ui_lighting(&mut self, ui: &mut egui::Ui) {
        section(ui, "LIGHTING", |ui| {
            // Quantum RGB accent strip.
            ui.add(
                egui::Image::from_texture(&self.rgb_tex)
                    .fit_to_exact_size(egui::vec2(ui.available_width(), 6.0))
                    .corner_radius(CornerRadius::same(3)),
            );
            ui.add_space(12.0);

            if ui.toggle_value(&mut self.light_on, "Lighting on").changed() {
                if let Some(dev) = self.device.clone() {
                    dev.light_set(self.light_on);
                }
            }
            ui.add_space(6.0);
            if ui.toggle_value(&mut self.led_on, "Mic LED").changed() {
                if let Some(dev) = self.device.clone() {
                    dev.led(self.led_on);
                }
            }
            ui.add_space(6.0);

            let mut apply_color = false;
            ui.horizontal(|ui| {
                ui.label("Logo color");
                ui.color_edit_button_rgb(&mut self.color);
                apply_color = ui.button("Apply color").clicked();
            });
            if apply_color {
                if let Some(dev) = self.device.clone() {
                    let c = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    dev.light_color(c(self.color[0]), c(self.color[1]), c(self.color[2]));
                }
            }
            ui.add_space(6.0);

            let names: Vec<&str> = presets::PRESETS.iter().map(|p| p.name).collect();
            let mut apply_preset = false;
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("light_preset")
                    .selected_text(names[self.preset_idx])
                    .show_ui(ui, |ui| {
                        for (i, n) in names.iter().enumerate() {
                            ui.selectable_value(&mut self.preset_idx, i, *n);
                        }
                    });
                apply_preset = ui.button("Apply preset").clicked();
            });
            if apply_preset {
                self.apply_preset();
            }
            if self.applying.load(Ordering::SeqCst) {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Applying preset…");
                });
            }
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label("Animation speed");
                ui.add(
                    egui::Slider::new(&mut self.anim_speed, 25..=100)
                        .step_by(25.0)
                        .show_value(true),
                );
            });
        });
    }

    // ---- Sound tab ----

    fn ui_sound(&mut self, ui: &mut egui::Ui) {
        section(ui, "SOUND", |ui| {
            let mut apply_sidetone = false;
            ui.horizontal(|ui| {
                ui.label("Sidetone (mic monitoring)");
                ui.add(egui::Slider::new(&mut self.sidetone, 0..=255).show_value(true));
                apply_sidetone = ui.button("Apply").clicked();
            });
            if apply_sidetone {
                if let Some(dev) = self.device.clone() {
                    dev.sidetone_set(self.sidetone);
                }
            }
            ui.add_space(6.0);

            let mut apply_standby = false;
            ui.horizontal(|ui| {
                ui.label("Standby (minutes)");
                ui.add(egui::Slider::new(&mut self.standby, 0..=60).show_value(true));
                apply_standby = ui.button("Apply").clicked();
            });
            if apply_standby {
                if let Some(dev) = self.device.clone() {
                    dev.standby_set(self.standby);
                }
            }
        });

        ui.add_space(8.0);

        section(ui, "STATUS", |ui| {
            if let Some(st) = &self.status {
                // Report 0x67: 0 = muted, non-zero = unmuted. Was inverted.
                let mute = st.mute.unwrap_or(1) == 0;
                ui.horizontal(|ui| {
                    ui.label("Microphone:");
                    ui.colored_label(
                        if mute { JBL_DANGER } else { JBL_TEXT },
                        if mute { "MUTED" } else { "unmuted" },
                    );
                });
                ui.label(format!(
                    "Game / chat balance: {}",
                    st.balance.unwrap_or(0)
                ));
                ui.horizontal(|ui| {
                    ui.label("Wireless link:");
                    ui.colored_label(
                        if st.link == Some(1) {
                            Color32::from_rgb(90, 220, 130)
                        } else {
                            JBL_DANGER
                        },
                        if st.link == Some(1) {
                            "connected"
                        } else {
                            "headset off"
                        },
                    );
                });
                ui.label(
                    egui::RichText::new("(mute and balance are controlled by the headset buttons)")
                        .small()
                        .weak(),
                );
            } else {
                ui.label("No device data — connect the dongle.");
            }
        });
    }

    // ---- Equalizer tab ----

    fn ui_equalizer(&mut self, ui: &mut egui::Ui) {
        if !self.eq_checked {
            self.eq_info = eq::discover();
            self.eq_checked = true;
            self.eq_msg = if self.eq_info.is_some() {
                "EQ installed.".to_string()
            } else {
                "EQ not installed. Run the JBL setup to enable it.".to_string()
            };
        }

        let Some(info) = self.eq_info.clone() else {
            section(ui, "EQUALIZER", |ui| {
                ui.colored_label(Color32::from_rgb(220, 180, 60), &self.eq_msg);
                if ui.button("Re-check").clicked() {
                    self.eq_checked = false;
                }
            });
            return;
        };

        section(ui, "EQUALIZER", |ui| {
            // Enable / disable (switches the default sink).
            let mut toggle = false;
            ui.horizontal(|ui| {
                toggle = ui.toggle_value(&mut self.eq_enabled, "EQ enabled").changed();
            });
            if toggle {
                let ok = if self.eq_enabled {
                    eq::enable(&info)
                } else {
                    eq::disable(&info)
                };
                if !ok {
                    // toggle_value already flipped the field; flip it back so the
                    // switch never claims a sink change that did not happen.
                    self.eq_enabled = !self.eq_enabled;
                    self.eq_msg = "Failed to switch default sink.".to_string();
                } else {
                    self.eq_msg = format!(
                        "EQ {}.",
                        if self.eq_enabled { "enabled" } else { "disabled" }
                    );
                }
            }

            ui.add_space(8.0);

            // Preset selection.
            let names: Vec<&str> = jbl_core::eq::EQ_PRESETS.iter().map(|p| p.name).collect();
            let mut apply_preset = false;
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("eq_preset")
                    .selected_text(self.eq_preset_label())
                    .show_ui(ui, |ui| {
                        for (i, n) in names.iter().enumerate() {
                            ui.selectable_value(&mut self.eq_preset_sel, i, *n);
                        }
                    });
                apply_preset = ui.button("Apply preset").clicked();
            });
            if apply_preset {
                if let Some(p) = jbl_core::eq::EQ_PRESETS.get(self.eq_preset_sel) {
                    self.eq_gains = p.gains;
                    // Actually push the gains to PipeWire. Previously this only
                    // moved the sliders and the audio never changed.
                    let ok = eq::apply_gains(&info, &self.eq_gains);
                    self.eq_msg = if ok {
                        "Preset applied.".to_string()
                    } else {
                        "Failed to apply preset gains.".to_string()
                    };
                }
            }

            ui.add_space(10.0);
            ui.label(egui::RichText::new("Band gains (dB)").strong());
            ui.add_space(4.0);
            // Two columns of five: fits the 640x480 minimum without scrolling.
            ui.columns(2, |columns| {
                for (col, ui) in columns.iter_mut().enumerate() {
                    for row in 0..5 {
                        let i = col * 5 + row;
                        let freq = jbl_core::eq::BAND_FREQS[i];
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{freq:.0} Hz"))
                                    .size(12.0)
                                    .color(JBL_WEAK),
                            );
                            ui.add(
                                egui::Slider::new(&mut self.eq_gains[i], -12.0..=12.0)
                                    .show_value(true),
                            );
                        });
                    }
                }
            });

            ui.add_space(6.0);
            let mut apply_gains = false;
            let mut flat = false;
            ui.horizontal(|ui| {
                apply_gains = ui.button("Apply gains").clicked();
                flat = ui.button("Flat").clicked();
            });
            if flat {
                self.eq_gains = [0.0; 10];
            }
            if apply_gains || flat {
                let ok = eq::apply_gains(&info, &self.eq_gains);
                self.eq_msg = if ok {
                    "Gains applied.".to_string()
                } else {
                    "Failed to apply gains.".to_string()
                };
            }

            if !self.eq_msg.is_empty() {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(&self.eq_msg).weak());
            }
        });
    }

    fn eq_preset_label(&self) -> String {
        jbl_core::eq::EQ_PRESETS
            .get(self.eq_preset_sel)
            .map(|p| p.name.to_string())
            .unwrap_or_else(|| "—".into())
    }

    // ---- Info tab ----

    fn ui_info(&mut self, ui: &mut egui::Ui) {
        section(ui, "DEVICE INFO", |ui| {
            if ui.button("Refresh").clicked() {
                self.refresh_status();
            }
            ui.add_space(6.0);

            let Some(st) = &self.status else {
                ui.label("No device data. Connect the dongle and press Refresh.");
                return;
            };

            egui::Grid::new("info_grid").striped(true).show(ui, |ui| {
                ui.label("Battery");
                ui.label(match st.battery {
                    Some(b) => format!("{b}%"),
                    None => "—".into(),
                });
                ui.end_row();

                ui.label("Hardware");
                ui.label(match st.hw {
                    Some((maj, min)) => format!("{maj}.{min}"),
                    None => "—".into(),
                });
                ui.end_row();

                ui.label("Firmware");
                ui.label(match st.fw {
                    Some((maj, min, pat)) => format!("{maj}.{min}.{pat}"),
                    None => "—".into(),
                });
                ui.end_row();

                ui.label("Serial");
                ui.label(st.serial.clone().unwrap_or_else(|| "—".into()));
                ui.end_row();

                ui.label("Link");
                ui.label(match st.link {
                    Some(1) => "connected".into(),
                    Some(v) => format!("state {v}"),
                    None => "—".into(),
                });
                ui.end_row();

                ui.label("Lighting");
                ui.label(if st.lighting.unwrap_or(0) != 0 {
                    "on"
                } else {
                    "off"
                });
                ui.end_row();

                ui.label("Sidetone");
                ui.label(st.sidetone.map(|v| v.to_string()).unwrap_or_else(|| "—".into()));
                ui.end_row();

                ui.label("Standby");
                ui.label(st.standby.map(|v| format!("{v} min")).unwrap_or_else(|| "—".into()));
                ui.end_row();

                ui.label("Device");
                ui.label(st.path.clone());
                ui.end_row();

                ui.label("Connection");
                ui.label(
                    if self.device.is_some() {
                        "connected (dongle)"
                    } else {
                        "disconnected"
                    },
                );
                ui.end_row();
            });
        });

        ui.add_space(8.0);

        section(ui, "APP SETTINGS", |ui| {
            let mut ct = self.close_to_tray.load(Ordering::Relaxed);
            if ui
                .checkbox(&mut ct, "Close to tray")
                .on_hover_text(
                    "X button hides to the tray instead of quitting. \
                     On Wayland the compositor owns window mapping, so hiding \
                     is a no-op there — the process keeps running and the tray \
                     icon re-focuses the window.",
                )
                .changed()
            {
                self.close_to_tray.store(ct, Ordering::Relaxed);
                save_close_to_tray(ct);
            }
            ui.label(
                egui::RichText::new("Tray Quit always exits. The X button quits unless Close to tray is on.")
                    .small()
                    .weak(),
            );
        });
    }
}

impl eframe::App for JblApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.device.is_none() && self.last_reconnect.elapsed() >= Duration::from_secs(5) {
            self.last_reconnect = Instant::now();
            self.connect();
            ctx.request_repaint();
        }
        if self.last_status.elapsed() >= Duration::from_secs(2) {
            self.refresh_status();
            ctx.request_repaint();
        }
        if self.applying.load(Ordering::SeqCst) {
            ctx.request_repaint(); // keep the spinner moving while a preset applies
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.ui_header(ui);
        ui.add_space(10.0);
        self.ui_tabs(ui);
        ui.add_space(12.0);

        if self.device.is_none() {
            egui::Frame::central_panel(ui.style())
                .fill(Color32::from_rgb(50, 22, 18))
                .stroke(Stroke::new(1.0, Color32::from_rgb(122, 52, 42)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("JBL device not connected")
                                .strong()
                                .color(JBL_DANGER),
                        );
                        if ui.button("Retry").clicked() {
                            self.connect();
                        }
                    });
                    if let Some(err) = &self.device_err {
                        ui.label(egui::RichText::new(err).small().weak());
                    }
                });
            ui.add_space(8.0);
        }

        // Tab content scrolls: at the 640x480 minimum the Equalizer tab
        // (10 band sliders + preset controls) is taller than the window.
        egui::ScrollArea::vertical()
            .id_salt("tab_content")
            .auto_shrink([false, false])
            .show(ui, |ui| match self.tab {
                Tab::Lighting => self.ui_lighting(ui),
                Tab::Sound => self.ui_sound(ui),
                Tab::Equalizer => self.ui_equalizer(ui),
                Tab::Info => self.ui_info(ui),
            });
    }
}