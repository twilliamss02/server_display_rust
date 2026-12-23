use std::sync::Arc;
use egui::include_image;
use image::{image_dimensions, EncodableLayout};
use reqwest::Client;
use crate::api::{XkcdRequest};
use super::egui;

pub struct XkcdWindow {
    pub comic_num : String,
    pub comic_title : String,
    pub comic_image : std::sync::Arc<[u8]>,
    pub client : Client,

}

pub enum Command {
    Default,
    Data(&'static [u8])
}


impl XkcdWindow {
    pub fn new() -> XkcdWindow {
        XkcdWindow {
            comic_num: String::new(),
            comic_title: String::new(),
            comic_image: Arc::from(*include_bytes!("../.././assets/xkcd_default.jpg")),
            client : Client::new()
        }
    }

    pub async fn request_and_update(& mut self) -> Result<(), reqwest::Error> {

        let response : XkcdRequest = self.client.get("https://xkcd.com/info.0.json").send()
            .await?
            .json()
            .await?;
        let comic_image = reqwest::get(&response.img)
            .await?
            .bytes()
            .await?;

        self.comic_num = response.num.to_string();
        self.comic_title = response.title;
        self.comic_image = comic_image.to_vec().into();



        Ok(())
    }
}
impl eframe::App for XkcdWindow {
    fn ui(&mut self, ui : &mut egui::Ui, _frame : &mut eframe::Frame) {
        egui::Frame::new()
            .fill(egui::Color32::WHITE)
            .stroke(egui::Stroke::new(5.0, egui::Color32::PURPLE))
            .corner_radius(2.0)
            .inner_margin(10)
            .outer_margin(20)
            .show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    ui.heading(return_styled_text(self.comic_num.clone()));
                });

                ui.add(egui::Image::from_bytes(format!("bytes://comic_{}", self.comic_num), self.comic_image.clone()));
            });
    }
}



fn return_styled_text(text : impl Into<String>) -> egui::RichText{
    egui::RichText::new(text).color(egui::Color32::WHITE).strong()
}
