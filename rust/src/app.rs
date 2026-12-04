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
        Self { config: Config::load(), strokes: Vec::new(), current: Vec::new(), show_settings: false, status: platform::capability_note().into() }
    }
}
impl TinyHandApp {
    fn save(&mut self) {
        self.status = match self.config.save() { Ok(()) => "Settings saved".into(), Err(e) => format!("Could not save settings: {e}") };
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
        let (pos, pressed, down, released, escape) = ctx.input(|i| (i.pointer.interact_pos(), i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.primary_released(), i.key_pressed(egui::Key::Escape)));
        if escape { self.config.enabled = !self.config.enabled; }
        if self.config.enabled {
            if pressed { self.current.clear(); }
            if down { if let Some(p) = pos { self.current.push(p); } }
            if released && !self.current.is_empty() { self.strokes.push(std::mem::take(&mut self.current)); }
        }
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("tinyhand_canvas")));
        for stroke in self.strokes.iter().chain(std::iter::once(&self.current)) {
            for pair in stroke.windows(2) {
                painter.line_segment([pair[0], pair[1]], Stroke::new(4.0, Color32::WHITE));
                painter.line_segment([pair[0], pair[1]], Stroke::new(2.0, self.color()));
            }
        }
        if self.config.enabled {
            if let Some(p) = ctx.input(|i| i.pointer.hover_pos()) {
                let r = 10.0 * self.config.pointer_scale;
                painter.circle_filled(p, r, self.color());
                painter.circle_stroke(p, r, Stroke::new(2.0, Color32::WHITE));
                if self.config.pointer_style != "laser" {
                    painter.text(p + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP, "✋", egui::FontId::proportional(25.0 * self.config.pointer_scale), Color32::WHITE);
                }
            }
        }
        if self.config.show_toolbar {
            egui::Area::new(egui::Id::new("tinyhand_toolbar")).anchor(egui::Align2::CENTER_TOP, [0.0, 18.0]).show(ctx, |ui| {
                egui::Frame::window(ui.style()).corner_radius(12.0).show(ui, |ui| ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("✋ TinyHand").strong());
                    if ui.button(if self.config.enabled { "On" } else { "Off" }).clicked() { self.config.enabled = !self.config.enabled; }
                    if ui.button("Undo").clicked() { self.strokes.pop(); }
                    if ui.button("Clear").clicked() { self.strokes.clear(); self.current.clear(); }
                    if ui.button("Settings").clicked() { self.show_settings = !self.show_settings; }
                    if ui.button("Hide").clicked() { self.config.show_toolbar = false; }
                }));
            });
        }
        if self.show_settings {
            egui::Window::new("TinyHand settings").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.checkbox(&mut self.config.sound_enabled, "Sound effects enabled");
                ui.checkbox(&mut self.config.show_toolbar, "Show toolbar");
                egui::ComboBox::from_id_salt("pointer_style").selected_text(&self.config.pointer_style).show_ui(ui, |ui| {
                    for s in ["lavender", "glove", "coral", "plush", "robot", "laser"] { ui.selectable_value(&mut self.config.pointer_style, s.into(), s); }
                });
                ui.add(egui::Slider::new(&mut self.config.pointer_scale, 0.5..=2.5).text("Pointer scale"));
                if ui.button("Save settings").clicked() { self.save(); }
                ui.label(egui::RichText::new(&self.status).small());
            });
        }
    }
}
