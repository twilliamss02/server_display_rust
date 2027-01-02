use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use crate::api;
use super::{egui, make_stroke, ThemeStructure};


pub struct XkcdWindow {
    theme : &'static ThemeStructure,
    is_loading : bool,
    tx : Sender<Result<HashMap<String, String>, String>>,
    rx : Receiver<Result<HashMap<String, String>, String>>,


    pub title : String,
    pub num : String,
    pub img : String,

}




impl XkcdWindow {

    pub fn new(theme : &'static ThemeStructure) -> XkcdWindow {
        let (tx, rx) = channel();
        XkcdWindow {
            tx,
            rx,
            is_loading : false,
            theme,
            title: String::from("comic title"),
            num : String::from("comic number"),
            img : String::from("file:///assets/xkcd_default.jpg"),


        }
    }
    fn return_styled_text(&self, text : impl Into<String>, size : f32) -> egui::RichText {
        egui::RichText::new(text).color(egui::Color32::from_hex(self.theme.text).unwrap()).strong().monospace().size(size)
    }
    pub fn fetch(&mut self, ctx: &egui::Context) {
        self.is_loading = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let request = ehttp::Request::get("https://xkcd.com/info.0.json");

        ehttp::fetch(request, move |response | {
            let parsed = api::return_formatted_json(response);

            let _ = tx.send(Ok(parsed));
            ctx.request_repaint();
        });

    }

    
}
impl eframe::App for XkcdWindow {
    fn ui(&mut self, ui : &mut egui::Ui, _frame : &mut eframe::Frame) {
        if let Ok(result) = self.rx.try_recv() {
            self.is_loading = false;



            match result {
                Ok(data) => {
                    if data["success"] == String::from("true") {
                        self.title = data["title"].clone();
                        self.img = data["img"].clone();
                        self.num = data["num"].clone();}

                }
                Err(_) => {}
            }

        }
        ui.vertical_centered(|ui| {
            ui.label(self.return_styled_text(self.title.clone(),30.0));
            ui.add_space(10.0);
            // ui.horizontal() shrinks to fit its contents instead of filling width (vertical_centered fills width)
            let response  = ui.add(egui::Image::from_uri(self.img.clone()));

            ui.painter().rect_stroke(
                response.rect,
                5.0,
                make_stroke(5.0, self.theme.heading),
                egui::StrokeKind::Middle);
            ui.add_space(10.0);

            ui.label(self.return_styled_text(format!("#{}",self.num.clone()), 15.0));
        });

    }
}




