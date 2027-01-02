use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{channel, Receiver, Sender};
use serde_json::Value;
use crate::api;
use super::{egui, make_stroke, ThemeStructure};




pub struct NasaWindow {
    theme : &'static ThemeStructure,

    pub title : String,
    pub img : String,
    is_loading : bool,
    tx : Sender<Result<HashMap<String, String>, String>>,
    rx : Receiver<Result<HashMap<String, String>, String>>,

}

impl NasaWindow {
    pub fn new(theme : &'static ThemeStructure) -> Self {
        let (tx, rx) = channel();
        NasaWindow {
            tx,
            rx,
            is_loading : false,
            theme,
            title : String::from("Nasa Astronomy Picture of the Day"),

            img : String::from("file:///assets/nasa_logo.png"),

        }
    }
    fn return_styled_text(&self,text : impl Into<String>, size : f32) -> egui::RichText{
        egui::RichText::new(text).color(egui::Color32::from_hex(self.theme.text).unwrap()).strong().monospace().size(size)
    }
    pub fn fetch(&mut self, ctx: &egui::Context) {
        self.is_loading = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let mut nasa_url = String::from("https://science.nasa.gov/wp-json/wp/v2/apod-basic/");
        nasa_url.push_str(&chrono::Local::now().date_naive().to_string().as_str()[2..].replace("-", ""));

        let request = ehttp::Request::get(nasa_url);

        ehttp::fetch(request, move |response| {
            // let mut default = HashMap::new();
            // default.insert(String::from("success"), Value::String(String::from("false")));
            // let raw = match serde_json::from_str::<HashMap<String, Value>>(response.unwrap().text().unwrap()) {
            //     Ok(value) => {value},
            //     Err(e) => { default}
            // };
            // println!("{:#?}", raw);

            let parsed = api::return_formatted_json(response);



            let _ = tx.send(Ok(parsed));
            ctx.request_repaint();


        });

    }
}



impl eframe::App for NasaWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame : &mut eframe::Frame) {

        if let Ok(result) = self.rx.try_recv() {
            self.is_loading = false;

            match result {
                Ok(data) => {
                    if let Some(url) = data.get("hdurl") {
                        self.img = url.clone();
                    } else {
                        self.img = String::from("file:///assets/nasa_logo.png");
                    }
                    if let Some(title) = data.get("title") {
                        self.title = title.clone();

                    }

                }
                Err(_) => {}
            }
        }
        ui.vertical_centered(|ui| {
            ui.label(self.return_styled_text(self.title.clone(), 30.0));
            ui.add_space(10.0);

            let response  = ui.add(egui::Image::from_uri(self.img.clone()));
            ui.painter().rect_stroke(
                response.rect,
                10.0,
                make_stroke(8.0, self.theme.heading),
                egui::StrokeKind::Middle);
            // ui.add_space(10.0);




        });
    }
}




