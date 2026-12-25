use eframe::epaint::Color32;
use egui::RichText;
use super::{egui};





pub struct LoggingWindow {
    pub activity_history : Vec<String>

}


impl LoggingWindow {
    pub fn new() -> Self {
        LoggingWindow {
            activity_history :Vec::new(),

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