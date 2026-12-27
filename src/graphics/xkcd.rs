use std::collections::HashMap;
use std::sync::Arc;
use egui_async::Bind;
use image::{EncodableLayout};
use reqwest::Client;

use super::{egui, Application, COMMON_INNER_MARGIN, COMMON_OUTER_MARGIN, make_stroke, COMMON_CORNER_RADIUS, ThemeStructure};

pub struct XkcdWindow {
    theme : &'static ThemeStructure,
    pub client : Client,
    pub data : HashMap<String, String>,
    pub img : Arc<[u8]>,
    pub request_bind : Bind<HashMap<String, String>, String>

}




impl XkcdWindow {
    pub fn new(theme : &'static ThemeStructure) -> XkcdWindow {
        XkcdWindow {
            theme,
            client : Client::new(),
            data : HashMap::new(),
            img : Arc::from([1]),
            request_bind: Bind::new(true),

        }
    }
    fn return_styled_text(&self, text : impl Into<String>) -> egui::RichText{
        egui::RichText::new(text).color(egui::Color32::from_hex(self.theme.text).unwrap()).strong().monospace().size(30.0)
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
        ui.vertical_centered(|ui| {
            ui.label(self.return_styled_text("COMIC_TITLE"));
            ui.add_space(10.0);
            // ui.horizontal() shrinks to fit its contents instead of filling width (vertical_centered fills width)
            let response  = ui.add(egui::Image::from_uri("https://imgs.xkcd.com/comics/observatory.png"));

            ui.painter().rect_stroke(
                response.rect,
                15.0,
                make_stroke(15.0, self.theme.heading),
                egui::StrokeKind::Middle);
            ui.add_space(10.0);

            ui.label(self.return_styled_text("COMIC_NUM"));
        });

    }
}




