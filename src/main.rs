use eframe::{egui, NativeOptions, CreationContext};
use egui::ViewportBuilder;
mod api;
mod graphics;

fn main() -> eframe::Result {
    let rt = tokio::runtime::Runtime::new().expect("RT ERROR");
    
    let _enter = rt.enter();
    
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1920.0,1080.0]),
        ..NativeOptions::default()
    };

    eframe::run_native("server_display", options,
    Box::new( |_cc| {
        egui_extras::install_image_loaders(&_cc.egui_ctx);
        let app = rt.block_on(graphics::Application::new(_cc));
        
        Ok(Box::new(app))
    }
    )
    )
}
