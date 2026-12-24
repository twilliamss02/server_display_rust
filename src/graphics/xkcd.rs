use std::collections::HashMap;
use std::sync::Arc;
use egui::{include_image, Vec2};
use egui::Role;
use egui_async::Bind;
use image::{image_dimensions, EncodableLayout};
use reqwest::Client;

use super::{egui, Application};

pub struct XkcdWindow {
    pub client : Client,
    pub data : HashMap<String, String>,
    pub img : Arc<[u8]>,
    pub request_bind : Bind<HashMap<String, String>, String>

}




impl XkcdWindow {
    pub fn new() -> XkcdWindow {
        XkcdWindow {
            client : Client::new(),
            data : HashMap::new(),
            img : Arc::from([1]),
            request_bind: Bind::new(true),

        }
    }

    pub async fn request_and_update(& mut self) -> Result<(), reqwest::Error> {

        let response = self.client.get("https://xkcd.com/info.0.json").send()
            .await?
            .json::<HashMap<String, String>>()
            .await?;
        let comic_image = reqwest::get(&response["img"])
            .await?
            .bytes()
            .await?;

        println!("{:?}", response);

        self.data = response;
        self.img = Arc::from(comic_image.as_bytes());



        Ok(())
    }
}
impl eframe::App for XkcdWindow {
    fn ui(&mut self, ui : &mut egui::Ui, _frame : &mut eframe::Frame) {
        ui.group(|ui| {
            ui.set_max_size(Vec2::from([1920.0 * 0.35, 1080.0 * 0.5]));
            ui.label(return_styled_text("COMIC_NUM"));
            ui.label(return_styled_text("COMIC_TITLE"));
            ui.image("https://imgs.xkcd.com/comics/observatory.png");

            // ui.add_sized(Vec2::new(100f32,100f32),
            //     egui::Image::from_uri("https://imgs.xkcd.com/comics/observatory.png"))

        });
    }
}



fn return_styled_text(text : impl Into<String>) -> egui::RichText{
    egui::RichText::new(text).color(egui::Color32::WHITE).strong()
}
