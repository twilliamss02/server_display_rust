use eframe::{egui, NativeOptions};
use egui::ViewportBuilder;

mod api;
mod graphics;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1920.0,1080.0]),
        ..NativeOptions::default()
    };
    eframe::run_native("server_display", options,
    Box::new(|_cc| Ok(Box::new(graphics::Application::new(_cc)))))
}
