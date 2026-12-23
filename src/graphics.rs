mod xkcd;

use tokio::sync::mpsc;
use egui;
use egui::{FontData, FontInsert};
use crate::graphics::xkcd::XkcdWindow;

pub struct Application {
    xkcd: XkcdWindow
    // nasa : NasaWindow,
    // proxmox : ProxmoxWindow,
    // spotify : SpotifyWindow,
}


impl Application {
    pub fn new(cc : &eframe::CreationContext) -> Self {
        Application {
            xkcd : XkcdWindow::new(),
        }

    }
    pub fn return_font() -> FontInsert {
        let mono = egui::FontFamily::Monospace;
        FontInsert::new(
            "JetBrainsMono",
            FontData::from_static(include_bytes!(".././assets/JetBrainsMono-Regular.ttf")),
            vec![egui::InsertFontFamily {family: mono, priority: egui::epaint::text::FontPriority::Lowest}])


    }
}

impl eframe::App for Application {
    fn ui(&mut self, ui : &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().set_theme(egui::Theme::Dark);
        ui.ctx().add_font(Application::return_font());
        egui::Panel::top("title").show(ui, |ui| {
            ui.heading("seRveR display").
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("He");
        });
        // ui.label(self.xkcd.comic_title.clone());

    }
}