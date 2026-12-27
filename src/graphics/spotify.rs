use egui::Color32;
use crate::egui;
use crate::graphics::{make_stroke, COMMON_CORNER_RADIUS, ThemeStructure};
use dominant_color_rs::{dominant_color, Settings, dominant_colors};

pub struct SpotifyWindow {
    theme : &'static ThemeStructure,

}

impl SpotifyWindow {
    pub fn new(theme : &'static ThemeStructure) -> Self {
        SpotifyWindow {
            theme,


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
            let response = columns[0].add(egui::Image::from_uri("https://assets.science.nasa.gov/content/dam/science/cds/apod/apod/2026/december/winter_sh2106.jpg"));
            columns[0].painter().rect_stroke(
                response.rect,
                15.0,
                make_stroke(15.0, self.theme.heading),
                egui::StrokeKind::Middle);
            columns[0].add_space(100.0);


            // Second column; track info.           // columns[0].add_space(100.0);
            columns[1].with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                let progress_ms: f32 = 2300.0;
                let duration_ms: f32 = 5000.0;

                let progress = (progress_ms / duration_ms);
                // println!("{}", progress);

                let progress_bar = egui::ProgressBar::new(progress)
                    .fill(Color32::from_hex(self.theme.text).unwrap())

                    .corner_radius(COMMON_CORNER_RADIUS);
                // .animate(true);

                ui.add_space(100.0);
                ui.label(self.return_styled_text("Track Name"));
                ui.add_space(40.0);

                ui.label(self.return_styled_text("'Album name' by 'Artist'"));
                ui.add_space(30.0);
                ui.label(self.return_styled_text(" 3:50 / 7:04"));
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