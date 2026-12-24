mod xkcd;

use std::time::Duration;
use tokio::sync::mpsc;
use egui;
use egui::{Color32, FontData, FontInsert, RichText, Vec2};
use egui::SizeHint::Size;
use egui_extras::StripBuilder;
use tokio::time::timeout;
use crate::graphics::xkcd::XkcdWindow;

pub struct Application {
    pub x : f32,
    pub y : f32,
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
            x : 0.0,
            y : 0.0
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
    fn logic(&mut self, ctx: &egui::Context, _frame : &mut eframe::Frame) {
        ctx.plugin_or_default::<egui_async::EguiAsyncPlugin>();
    }
    fn ui(&mut self, ui : &mut egui::Ui, _frame: &mut eframe::Frame) {
        let window_size = ui.ctx().viewport_rect();
        self.x = window_size.max.x - window_size.min.x;
        self.y = window_size.max.y - window_size.min.y;
        // Top Panel (Title)
        egui::Panel::top("title").show(ui, |ui| {

            egui::MenuBar::new().ui(ui, |ui| {
                ui.monospace(egui::RichText::new("seRveR display v2").size(24.0).color(egui::Color32::LIGHT_GREEN).italics());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {

                    if ui.button(egui::RichText::new("X").size(24.0).color(egui::Color32::LIGHT_RED)).clicked() {
                        let _ = self.xkcd.request_and_update();

                        // ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close)
                    }
                })
            });
            ui.add_space(10.0);
        });


        // Left Panel; going to display "Logging Terminal"
        let _ = egui::Panel::left("left_panel").max_size(self.x * 0.9)
            .frame(egui::Frame::new()
                .stroke(egui::Stroke::new(5.0,Color32::from_hex("#2E2E2D").expect("WRONG HEX CODE")))
                .corner_radius(10.0)
                .fill(Color32::DARK_GRAY))
            .show(ui, |ui| {
                egui::Frame::new()

                    .corner_radius(5)
                    .inner_margin(10.0)
                    .stroke(egui::Stroke::new(2f32, Color32::PURPLE))
                    .fill(Color32::BLACK)
                    .show(ui, |ui| {
                        egui::MenuBar::new().ui(ui, |ui| {
                            ui.monospace(RichText::new("Logging Terminal").color(Color32::WHITE));

                        })

                    });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.set_max_size(Vec2::from([1920.0,1000.0]));

            self.xkcd.ui(ui, _frame);

        });


    }
}


// TEXT STYLING:
// ui.monospace, ui.heading, ui.label(egui::RichText::new(TEXT_HERE).size(f32).color(egui::Color32::COLOR)

