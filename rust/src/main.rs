mod app;
mod config;
mod platform;

#[cfg(test)]
mod tests;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TinyHand")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "TinyHand",
        options,
        Box::new(|_cc| Ok(Box::new(app::TinyHandApp::default()))),
    )
}
