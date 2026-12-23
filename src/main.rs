use eframe::egui;
mod api;
mod graphics;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native("MY APP", options,
    Box::new(|_cc| Ok(Box::new(graphics::Application::new(_cc)))))
}
