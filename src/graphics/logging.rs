use eframe::epaint::Color32;
use egui::{RichText, StrokeKind};
use super::{egui, gradient, make_stroke, COMMON_OUTER_MARGIN, ThemeStructure};





pub struct LoggingWindow {
    pub activity_history : Vec<String>,
    pub text_buffer : String,
    pub theme : &'static ThemeStructure,

}


impl LoggingWindow {
    pub fn new(theme : &'static ThemeStructure) -> Self {
        LoggingWindow {
            activity_history : Vec::new(),
            text_buffer : String::new(),
            theme : &theme,


        }
    }
    fn return_styled_text(&self,text : impl Into<String>) -> RichText {
        RichText::new(text).size(15.0).color(Color32::from_hex(self.theme.text).unwrap()).strong().monospace()

    }
}


impl eframe::App for LoggingWindow {
    fn ui(&mut self,ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center),|ui| {
            ui.add_space(20.0);

            ui.label(self.return_styled_text("Logging Terminal").size(25.0).color(Color32::from_hex(self.theme.title).unwrap()));

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.set_max_width(ui.available_width() * 0.85);
                ui.add_space(10.0);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.text_buffer)
                        .margin(COMMON_OUTER_MARGIN)
                        .text_color(Color32::BLACK)
                        .background_color(Color32::WHITE)
                        .hint_text(">logging command")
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
                    ui.label(self.return_styled_text(activity_output));
                }


            });
        });

    }
}


