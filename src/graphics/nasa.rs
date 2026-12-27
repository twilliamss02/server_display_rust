use std::collections::HashMap;
use std::sync::Arc;
use egui_async::Bind;
use image::{EncodableLayout};
use reqwest::Client;
use super::{egui, Application, COMMON_INNER_MARGIN, COMMON_OUTER_MARGIN, make_stroke, COMMON_CORNER_RADIUS, ThemeStructure};

pub struct NasaWindow {
    theme : &'static ThemeStructure,
    client : Client,
    pub data : HashMap<String, String>,
    pub img : String,
    pub request_bind: Bind<HashMap<String, String>, String>

}

impl NasaWindow {
    pub fn new(theme : &'static ThemeStructure) -> Self {
        NasaWindow {
            theme,
            client : Client::new(),
            data : HashMap::new(),
            img : String::new(),
            request_bind : Bind::new(true),
        }
    }
    fn return_styled_text(&self,text : impl Into<String>) -> egui::RichText{
        egui::RichText::new(text).color(egui::Color32::from_hex(self.theme.text).unwrap()).strong().monospace().size(30.0)
    }
}



impl eframe::App for NasaWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame : &mut eframe::Frame) {
        ui.vertical_centered(|ui| {
            ui.label(self.return_styled_text("APOD TITLE"));
            ui.add_space(10.0);

            let response  = ui.add(egui::Image::from_uri("https://assets.science.nasa.gov/content/dam/science/cds/apod/apod/2026/december/winter_sh2106.jpg"));
            ui.painter().rect_stroke(
                response.rect,
                15.0,
                make_stroke(15.0, self.theme.heading),
                egui::StrokeKind::Middle);
            ui.add_space(10.0);




        });
    }
}




