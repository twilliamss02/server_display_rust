use std::fs;
use std::fs::File;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use chrono::{DateTime, Local, Timelike};
use chrono::format::{DelayedFormat, StrftimeItems};
use eframe::epaint::Color32;
use egui::{Id, RichText, StrokeKind};
use egui::text_edit::TextEditState;
use super::{egui, gradient, make_stroke, COMMON_OUTER_MARGIN, ThemeStructure};



static ACTIVATED : AtomicBool = AtomicBool::new(false);
const LOGGING_OUTPUT : &'static str = "./logging_output/";

pub struct LoggingWindow {
    pub activity_history : Vec<String>,
    pub text_buffer : String,
    pub theme : &'static ThemeStructure,

}
// COPY AND PASTE FROM SEPARATE REPO:
fn append_time(file_path : String, full_time_string : String) {
    let file_contents = File::options()
        .create(true)
        .append(true)
        .open(format!("{}{}", LOGGING_OUTPUT,&file_path));
    writeln!(file_contents.unwrap(), "\n{}", full_time_string)
        .expect("Failed.");
}
fn write_end_time(file_path : String, full_time_string: String) {
    let mut contents : Vec<String> = fs::read_to_string(format!("{}{}", LOGGING_OUTPUT,&file_path))
        .unwrap().lines()
        .map(String::from)
        .collect();

    let past_full_time_string = contents.last();
    let past_split: Vec<&str> = past_full_time_string.unwrap().split(",").collect();
    let full_time_string_split : Vec<&str> = full_time_string.split(",").collect();
    let new_full_time_string = format!("{},{},{},{}",
                                       past_full_time_string.unwrap(),
                                       &full_time_string_split[1],
                                       full_time_string_split[2],
                                       full_time_string_split[2].parse::<u32>().expect("Error 1") - past_split[2].parse::<u32>().expect("Error 2"));
    contents.pop();
    contents.push(format!("{}", new_full_time_string ));
    fs::write(&file_path, contents.join("\n")).expect("Error 3");
}

fn decide(file_path : String, full_time_string : String) {
    if !ACTIVATED.load(Ordering::Relaxed) {
        append_time(file_path, full_time_string);
        ACTIVATED.store(true, Ordering::Relaxed);
    } else {
        write_end_time(file_path, full_time_string);
        ACTIVATED.store(false, Ordering::Relaxed);
    }
}


// SERVER DISPLAY IMPLEMENTATION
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
                if response.changed() {
                    let current_now : DateTime<Local> = Local::now();
                    let current_date: DelayedFormat<StrftimeItems> = current_now.format("%Y-%m-%d");
                    let current_time: DelayedFormat<StrftimeItems> = current_now.format("%H:%M:%S");
                    let current_minutes: u32 = (current_now.hour() * 60) + current_now.minute();
                    let full_time_string : String = format!("{current_date},{current_time},{current_minutes}");
                    match self.text_buffer.as_str() {
                        "p" => {
                            append_time(String::from("number_one.csv"), full_time_string);
                            self.activity_history.push(format!("number_one appended @ {}", current_time));
                        },
                        "s" => {
                            decide(String::from("showering.csv"), full_time_string);
                            self.activity_history.push(format!("showering appended @ {}", current_time));
                        },
                        _ => {}
                    }
                    self.text_buffer.clear()

                }
                for activity_output in self.activity_history.iter() {
                    ui.label(self.return_styled_text(activity_output).size(ui.available_width() * self.theme.text_size));
                }


            });
        });

    }
}


