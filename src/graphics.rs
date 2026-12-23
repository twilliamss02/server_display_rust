mod xkcd;

use std::time::Duration;
use tokio::sync::mpsc;
use egui;
use egui::{FontData, FontInsert};
use egui::SizeHint::Size;
use egui_extras::StripBuilder;
use tokio::time::timeout;
use crate::graphics::xkcd::XkcdWindow;

pub struct Application {
    xkcd: XkcdWindow
    // nasa : NasaWindow,
    // proxmox : ProxmoxWindow,
    // spotify : SpotifyWindow,
}


impl Application {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Application {
            xkcd: XkcdWindow::new(),
        }
    }
    pub fn return_font() -> FontInsert {
        let mono = egui::FontFamily::Monospace;
        FontInsert::new(
            "JetBrainsMono",
            FontData::from_static(include_bytes!(".././assets/JetBrainsMono-Regular.ttf")),
            vec![egui::InsertFontFamily { family: mono, priority: egui::epaint::text::FontPriority::Lowest }])
    }
}


impl eframe::App for Application {
    fn ui(&mut self, ui : &mut egui::Ui, _frame: &mut eframe::Frame) {
        let window_size = ui.ctx().viewport_rect();
        let x = window_size.max.x - window_size.min.x;
        let y = window_size.max.y - window_size.min.y;
        // Top Panel (Title)
        egui::Panel::top("title").show(ui, |ui| {

            egui::MenuBar::new().ui(ui, |ui| {
                ui.monospace(egui::RichText::new("seRveR display v2").size(24.0).color(egui::Color32::LIGHT_GREEN).italics());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {

                    if ui.button(egui::RichText::new("X").size(24.0).color(egui::Color32::LIGHT_RED)).clicked() {
                        // let _ = self.xkcd.request_and_update().await?;

                        // ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close)
                    }
                })
            })
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Max), |ui| {
                self.xkcd.ui(ui, _frame);


            })
        });


    }
}


// TEXT STYLING:
// ui.monospace, ui.heading, ui.label(egui::RichText::new(TEXT_HERE).size(f32).color(egui::Color32::COLOR)

