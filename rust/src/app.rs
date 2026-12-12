use crate::{config::Config, platform};
use eframe::egui::{self, Color32, Pos2, Stroke};

pub struct TinyHandApp {
    config: Config,
    strokes: Vec<Vec<Pos2>>,
    current: Vec<Pos2>,
    show_settings: bool,
    status: String,
}

impl Default for TinyHandApp {
    fn default() -> Self {
        Self {
            config: Config::load(),
            strokes: Vec::new(),
            current: Vec::new(),
            show_settings: false,
            status: platform::capability_note().into(),
        }
    }
}

impl TinyHandApp {
    fn save(&mut self) {
        self.status = match self.config.save() {
            Ok(()) => "Settings saved".into(),
            Err(error) => format!("Could not save settings: {error}"),
        };
    }

    fn color(&self) -> Color32 {
        match self.config.pointer_style.as_str() {
            "coral" => Color32::from_rgb(242, 105, 95),
            "plush" => Color32::from_rgb(75, 145, 240),
            "robot" => Color32::from_rgb(50, 190, 145),
            "laser" => Color32::from_rgb(255, 40, 70),
            _ => Color32::from_rgb(183, 151, 255),
        }
    }
}

impl eframe::App for TinyHandApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        let (pos, pressed, down, released, escape, undo, clear) = ctx.input(|input| {
            (
                input.pointer.interact_pos(),
                input.pointer.primary_pressed(),
                input.pointer.primary_down(),
                input.pointer.primary_released(),
                input.key_pressed(egui::Key::Escape),
                input.modifiers.command && input.key_pressed(egui::Key::Z),
                input.modifiers.command && input.modifiers.shift && input.key_pressed(egui::Key::C),
            )
        });

        if escape {
            self.config.enabled = !self.config.enabled;
        }
        if undo {
            self.strokes.pop();
        }
        if clear {
            self.strokes.clear();
            self.current.clear();
        }

        if self.config.enabled {
            if pressed {
                self.current.clear();
            }
            if down {
                if let Some(pointer) = pos {
                    if self
                        .current
                        .last()
                        .is_none_or(|last| last.distance(pointer) >= 1.5)
                    {
                        self.current.push(pointer);
                    }
                }
            }
            if released && !self.current.is_empty() {
                self.strokes.push(std::mem::take(&mut self.current));
            }
        }

        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("tinyhand_canvas"),
        ));
        for stroke in self.strokes.iter().chain(std::iter::once(&self.current)) {
            for pair in stroke.windows(2) {
                painter.line_segment(
                    [pair[0], pair[1]],
                    Stroke::new(self.config.pen_width + 2.0, Color32::from_black_alpha(150)),
                );
                painter.line_segment(
                    [pair[0], pair[1]],
                    Stroke::new(self.config.pen_width, self.color()),
                );
            }
        }

        if self.config.enabled {
            if let Some(pointer) = ctx.input(|input| input.pointer.hover_pos()) {
                let radius = 10.0 * self.config.pointer_scale;
                painter.circle_filled(pointer, radius, self.color());
                painter.circle_stroke(pointer, radius, Stroke::new(2.0, Color32::WHITE));
                if self.config.pointer_style != "laser" {
                    painter.text(
                        pointer + egui::vec2(12.0, 10.0),
                        egui::Align2::LEFT_TOP,
                        "✋",
                        egui::FontId::proportional(25.0 * self.config.pointer_scale),
                        Color32::WHITE,
                    );
                }
            }
        }

        if self.config.show_toolbar {
            egui::Area::new(egui::Id::new("tinyhand_toolbar"))
                .anchor(egui::Align2::CENTER_TOP, [0.0, 18.0])
                .show(ctx, |ui| {
                    egui::Frame::window(ui.style())
                        .corner_radius(12.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("✋ TinyHand").strong());
                                if ui
                                    .button(if self.config.enabled { "On" } else { "Off" })
                                    .clicked()
                                {
                                    self.config.enabled = !self.config.enabled;
                                }
                                if ui.button("Undo").clicked() {
                                    self.strokes.pop();
                                }
                                if ui.button("Clear").clicked() {
                                    self.strokes.clear();
                                    self.current.clear();
                                }
                                if ui.button("Settings").clicked() {
                                    self.show_settings = !self.show_settings;
                                }
                                if ui.button("Hide toolbar").clicked() {
                                    self.config.show_toolbar = false;
                                }
                            });
                        });
                });
        }

        if self.show_settings {
            egui::Window::new("TinyHand settings")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.checkbox(&mut self.config.sound_enabled, "Sound effects enabled");
                    ui.checkbox(&mut self.config.show_toolbar, "Show toolbar");
                    egui::ComboBox::from_id_salt("pointer_style")
                        .selected_text(&self.config.pointer_style)
                        .show_ui(ui, |ui| {
                            for style in ["lavender", "glove", "coral", "plush", "robot", "laser"] {
                                ui.selectable_value(
                                    &mut self.config.pointer_style,
                                    style.into(),
                                    style,
                                );
                            }
                        });
                    ui.add(
                        egui::Slider::new(&mut self.config.pointer_scale, 0.5..=2.5)
                            .text("Pointer scale"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.config.pen_width, 1.0..=12.0).text("Pen width"),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Save settings").clicked() {
                            self.save();
                        }
                        if ui.button("Reset defaults").clicked() {
                            self.config = Config::default();
                            self.status = "Defaults restored (save to keep them)".into();
                        }
                    });
                    ui.label(egui::RichText::new(&self.status).small());
                    ui.label(
                        egui::RichText::new(
                            "Esc: toggle • Ctrl/Cmd+Z: undo • Ctrl/Cmd+Shift+C: clear",
                        )
                        .small(),
                    );
                });
        }
    }
}
