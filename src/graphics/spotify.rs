use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use egui::Color32;
use crate::{api, egui};
use crate::graphics::{make_stroke, COMMON_CORNER_RADIUS, ThemeStructure};
use dominant_color_rs::{dominant_color, Settings, dominant_colors};
use rspotify::AuthCodeSpotify;
use futures::executor::block_on;
use tokio::task::JoinHandle;

pub struct SpotifyWindow {
    theme : &'static ThemeStructure,
    tx : Sender<HashMap<String,String>>,
    rx : Receiver<HashMap<String,String>>,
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
        SpotifyWindow {
            client,
            track_name: "".to_string(),
            album_name: "".to_string(),
            artist_name: "".to_string(),
            track_image_link: "".to_string(),
            progress_ms: "".to_string(),
            theme,
            tx,
            rx,
            is_loading : false,
            success : false,

            duration_ms: "".to_string(),
        }
    }
    pub async fn fetch(&mut self, ctx : &egui::Context) {
        self.is_loading = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        if let Ok(client) = &self.client {
            let result = api::return_spotify_request(&client).await;
            match result {
                Ok(x) => {
                    self.track_name = x["track_name"].clone();
                    self.track_image_link = x["track_image_link"].clone();
                    self.duration_ms = x["duration_ms"].clone();
                    self.progress_ms = x["progress_ms"].clone();
                    self.artist_name = x["artist_name"].clone();
                    self.album_name = x["album_name"].clone();
                    self.success = x["success"].parse().unwrap_or(false);

                }
                Err(e) => {}
            }

        }


    }
    fn return_styled_text(&self,text : &str) -> egui::RichText {
        egui::RichText::new(text).color(Color32::from_hex(self.theme.text).unwrap()).monospace().size(30.0)
    }
}


impl eframe::App for SpotifyWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.spacing_mut().item_spacing.x = 40.0;
        if ui.available_width() < 40.0 {
            return
        }


        ui.columns(2, |columns| {
            columns[0].add_space(100.0);

            // First column; the track image.
            columns[0].with_layout(egui::Layout::top_down(egui::Align::Center), |columns| {
                let response = columns.add(egui::Image::from_uri(self.track_image_link.clone()));
                columns.painter().rect_stroke(
                    response.rect,
                    15.0,
                    make_stroke(15.0, self.theme.heading),
                    egui::StrokeKind::Middle);
                columns.add_space(100.0);

            });



            // Second column; track info.           // columns[0].add_space(100.0);
            columns[1].with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {



                let progress = (self.progress_ms.parse().unwrap_or(0) / self.duration_ms.parse().unwrap_or(1));
                // println!("{}", progress);

                let progress_bar = egui::ProgressBar::new(progress as f32)
                    .fill(Color32::from_hex(self.theme.text).unwrap())

                    .corner_radius(COMMON_CORNER_RADIUS);
                // .animate(true);

                ui.add_space(100.0);
                ui.label(self.return_styled_text(self.track_name.clone().as_str()));
                ui.add_space(40.0);

                ui.label(self.return_styled_text(format!("{} by {}", self.album_name.clone(), self.artist_name.clone()).as_str()));
                ui.add_space(30.0);

                if self.success {
                    ui.label(self.return_styled_text(
                        ms_to_mins(
                            self.progress_ms.parse().unwrap_or(0.0),
                            self.duration_ms.parse().unwrap_or(1.0)).as_str()));
                }

            });
        })
    }
}
// ui.add(progress_bar);


fn ms_to_mins(progress_ms: f32, duration_ms: f32) -> String {
    let progress_time = format!("{}:{:02}", progress_ms / 60000.0, progress_ms % 60000.0);
    let duration_time = format!("{}:{:02}", duration_ms / 60000.0, duration_ms % 60000.0);
    format!("{}/{}", progress_time, duration_time)

}
fn return_dom_colors(img : String) -> [Color32; 2] {
    let response = dominant_colors(&image::open(img).unwrap(), &Settings::default());
    let x = response[0];
    let rgb1 = [(response[0][0] * 256.0) as u8, (response[0][1] * 256.0) as u8, (response[0][2] * 256.0) as u8];
    let rgb2 = [(response[1][0] * 256.0) as u8, (response[1][1] * 256.0) as u8, (response[1][2] * 256.0) as u8];
    [Color32::from_rgb(rgb1[0], rgb1[1], rgb1[2]), Color32::from_rgb( rgb2[0], rgb2[1], rgb2[2])]

}