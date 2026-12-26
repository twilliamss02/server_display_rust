use eframe::epaint::Color32;
use egui::{RichText, StrokeKind};
use super::{egui, gradient, make_stroke};





pub struct LoggingWindow {
    pub activity_history : Vec<String>,
    pub text_buffer : String,

}


impl LoggingWindow {
    pub fn new() -> Self {
        LoggingWindow {
            activity_history : Vec::new(),
            text_buffer : String::new(),


        }
    }
}


impl eframe::App for LoggingWindow {
    fn ui(&mut self,ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min),|ui| {
            egui::MenuBar::new().ui(ui, |ui| {

                ui.label(return_styled_text("Logging Terminal").size(30.0));

            });
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.text_buffer)
                        .text_color(Color32::BLACK)
                        .background_color(Color32::WHITE)
                        .hint_text(">logging command")
                        .min_size(egui::Vec2::new(ui.available_width(), 25.0))
                );

                // ui.painter().rect(
                //     response.rect,
                //     15.0,
                //     Color32::from_hex("#AAAAAA").unwrap(),
                //     make_stroke(1.0, "#FFFFFF"),
                //     StrokeKind::Middle
                // );
                if response.changed() {
                    // TODO : MATCH LOGGING COMMAND
                }
                for activity_output in self.activity_history.iter() {
                    ui.label(return_styled_text(activity_output));
                }


            });
        });

    }
}


fn return_styled_text(text : impl Into<String>) -> RichText {
    RichText::new(text).size(15.0).color(Color32::WHITE).strong().monospace()

}