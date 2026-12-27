use dotenvy::from_path;
use egui::{include_image, Color32};
use crate::egui;
use crate::graphics::ThemeStructure;

pub struct ProxmoxWindow {
    theme : &'static ThemeStructure,

}



impl ProxmoxWindow {
    pub fn new(theme : &'static ThemeStructure) -> Self {
        ProxmoxWindow {
            theme,

        }
    }
    fn return_styled_text(&self,text : impl Into<String>) -> egui::RichText {
        egui::RichText::new(text).color(Color32::from_hex(self.theme.text).unwrap()).size(20.0).monospace()
    }
    fn make_node_frame(&self,ui: &mut egui::Ui,node_name : &str) {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.take_available_width();
            ui.set_max_size(egui::Vec2::new(ui.available_width() / 4.1, ui.available_height()));
            ui.label("hi");
            ui.add(egui::Image::from_uri(format!("file://assets/{}.png", node_name)));
            ui.add_space(20.0);
            ui.label(self.return_styled_text("STATUS"));
            ui.add_space(20.0);

            ui.label(self.return_styled_text("RAM"));
            ui.add_space(20.0);

            ui.label(self.return_styled_text("OTHER"));
        });

    }
}



impl eframe::App for ProxmoxWindow {

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        // MAIN LEFT TO RIGHT LAYOUT
        ui.columns(4, |columns|{
            self.make_node_frame(&mut columns[0], "jupiter");
            self.make_node_frame(&mut columns[1], "venus");
            self.make_node_frame(&mut columns[2], "earth");
            self.make_node_frame(&mut columns[3], "neptune");










        });

    }
}




