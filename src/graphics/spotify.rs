use std::borrow::Cow;
use std::collections::HashMap;

use std::sync::mpsc::{Receiver, Sender, channel};
use egui::Color32;
use crate::api;
use bytes;
use bytes::Bytes;
use super::{make_stroke, COMMON_CORNER_RADIUS, ThemeStructure};
use dominant_color_rs::{dominant_color, Settings, dominant_colors};

use rspotify::AuthCodeSpotify;


pub struct SpotifyWindow {
    theme : &'static ThemeStructure,
    tx : Sender<HashMap<String,String>>,
    rx : Receiver<HashMap<String,String>>,
    image_tx : Sender<Bytes>,
    image_rx : Receiver<Bytes>,
    is_loading : bool,
    client : Result<AuthCodeSpotify,rspotify::ClientError>,
    pub track_name : String,
    pub album_name : String,
    pub artist_name : String,
    pub track_image_link : String,
    pub progress_ms : String,
    pub duration_ms : String,
    success : bool,

}

impl SpotifyWindow {
    pub async fn new(theme : &'static ThemeStructure) -> Self {
        let client_handle = tokio::spawn(api::return_spotify_client());

        let client = client_handle.await.unwrap();
        let (tx, rx) = channel();
        let (image_tx, image_rx) = channel();
        SpotifyWindow {
            client,
            track_name: "Nothing is playing right now...".to_string(),
            album_name: "".to_string(),
            artist_name: "".to_string(),
            track_image_link: "file:///assets/spotify_logo.png".to_string(),
            progress_ms: "".to_string(),
            theme,
            tx,
            rx,
            image_tx,
            image_rx,
            is_loading : false,
            success : false,

            duration_ms: "".to_string(),
        }
    }
    pub fn fetch(&mut self, ctx: &egui::Context, rt : &tokio::runtime::Runtime) {
        self.is_loading = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();


            if let Ok(client) = &self.client {
                let cloned_client = client.clone();
                rt.spawn( async move {
                    let result = api::return_spotify_request(&cloned_client).await;
                    match result {
                        Ok(x) => {
                            let _ = tx.send(x);
                            ctx.request_repaint();}
                        Err(e) => {
                            let mut x = HashMap::new();
                            x.insert("success".to_string(), "false".to_string());
                            let _ = tx.send(x);
                            ctx.request_repaint();

                        }
                    }

            });
        };
    }
    fn return_styled_text(&self,text : &str, size : f32) -> egui::RichText {
        egui::RichText::new(text).color(Color32::from_hex(self.theme.text).unwrap()).monospace().size(size)
    }
}

async fn fetch_image(url: String) -> Result<bytes::Bytes, reqwest::Error> {
    let response = reqwest::get(url).await?;
    let returning = response.bytes().await?;
    Ok(returning)

}

impl eframe::App for SpotifyWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        let width = ui.available_width();
        if ui.available_width() < 40.0 {
            return
        }



        if let Ok(x) = self.rx.try_recv() {
            if x["success"] == "true".to_string() {
                self.is_loading = false;
                self.track_name = x["track_name"].clone();
                self.track_image_link = x["track_image_link"].clone();
                self.duration_ms = x["duration_ms"].clone();
                self.progress_ms = x["progress_ms"].clone();
                self.artist_name = x["artist_name"].clone();
                self.album_name = x["album_name"].clone();
                self.success = x["success"].parse().unwrap_or(false);
            } else {
                self.is_loading = false;
                self.track_name = "Nothing is playing right now...".to_string();
                self.track_image_link = String::from("file:///assets/spotify_logo.png");

                self.success = x["success"].parse().unwrap_or(false);
            }



        }
        ui.spacing_mut().item_spacing.x = 25.0;



        ui.columns(2, |columns| {
            // columns[0].add_space(60.0);

            // First column; the track image.
            columns[0].with_layout(egui::Layout::top_down(egui::Align::Center), |column_one| {
                let response: egui::Response = {
                    let img = egui::Image::from_uri(self.track_image_link.as_str().replace("\"", ""));
                    column_one.add(img)
                };

                column_one.painter().rect_stroke(
                    response.rect,
                    15.0,
                    make_stroke(15.0, self.theme.heading),
                    egui::StrokeKind::Middle);
                // column_one.add_space(100.0);

            });



            // Second column; track info.
            columns[1].with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {



                let progress = (self.progress_ms.parse().unwrap_or(0.0) / self.duration_ms.parse().unwrap_or(1.0));

                let progress_bar = egui::ProgressBar::new(progress as f32)
                    .fill(Color32::from_hex(self.theme.text).unwrap())

                    .corner_radius(COMMON_CORNER_RADIUS);

                ui.add_space(60.0);
                ui.label(self.return_styled_text(self.track_name.clone().replace("\"", "").as_str(), 37.0));
                ui.add_space(40.0);
                if !(self.artist_name  == String::new()) {
                    ui.label(self.return_styled_text(format!("{} by {}", self.album_name.clone().replace("\"", ""), self.artist_name.clone().replace("\"", "")).as_str(), 23.0));

                }
                ui.add_space(30.0);

                if self.success {
                    ui.label(self.return_styled_text(
                        ms_to_mins(
                            self.progress_ms.parse().unwrap_or(0.0),
                            self.duration_ms.parse().unwrap_or(1.0)).as_str(),20.0));
                }
                ui.add(progress_bar);


            });
        })
    }
}


fn ms_to_mins(progress_ms: f32, duration_ms: f32) -> String {
    let progress_sec = progress_ms / 1000.0;
    let duration_sec = duration_ms / 1000.0;
    let progress_time = format!("{:.0}:{:02.0}", (progress_sec / 60.0).floor(), progress_sec % 60.0);
    let duration_time = format!("{:.0}:{:02.0}", (duration_sec / 60.0).floor(), duration_sec % 60.0);
    format!("{}/{}", progress_time, duration_time)

}
fn return_dom_colors(img : String) -> [Color32; 2] {
    let response = dominant_colors(&image::open(img).unwrap(), &Settings::default());
    let x = response[0];
    let rgb1 = [(response[0][0] * 256.0) as u8, (response[0][1] * 256.0) as u8, (response[0][2] * 256.0) as u8];
    let rgb2 = [(response[1][0] * 256.0) as u8, (response[1][1] * 256.0) as u8, (response[1][2] * 256.0) as u8];
    [Color32::from_rgb(rgb1[0], rgb1[1], rgb1[2]), Color32::from_rgb( rgb2[0], rgb2[1], rgb2[2])]

}