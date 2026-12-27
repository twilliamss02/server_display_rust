use dotenvy::from_path;
use egui::{include_image, Color32};
use crate::egui;





pub struct ProxmoxWindow {

}



impl ProxmoxWindow {
    pub fn new() -> Self {
        ProxmoxWindow {

        }
    }
}



impl eframe::App for ProxmoxWindow {

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        // MAIN LEFT TO RIGHT LAYOUT
        ui.columns(4, |columns|{
            make_node_frame(&mut columns[0], "jupiter");
            make_node_frame(&mut columns[1], "venus");
            make_node_frame(&mut columns[2], "earth");
            make_node_frame(&mut columns[3], "neptune");










        });

    }
}


fn make_node_frame(ui: &mut egui::Ui,node_name : &str) {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.take_available_width();
                ui.set_max_size(egui::Vec2::new(ui.available_width() / 4.1, ui.available_height()));
                ui.label("hi");
                ui.add(egui::Image::from_uri(format!("file://assets/{}.png", node_name)));
                ui.label(return_styled_text("RAM"));
                ui.label(return_styled_text("STATUS"));
                ui.label(return_styled_text("OTHER"));
                });

}

fn return_styled_text(text : impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).color(Color32::WHITE).size(20.0).monospace()
}