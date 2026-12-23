use super::egui;

pub struct XkcdWindow {
    pub comic_num : String,
    pub comic_title : String,
    pub comic_image : egui::Image<'static>,
}




impl XkcdWindow {

    pub fn new() -> XkcdWindow {
        XkcdWindow {
            comic_num : String::new(),
            comic_title : String::new(),
            comic_image : egui::Image::new(
                egui::include_image!("../.././assets/xkcd_default.jpg")
            )
        }
    }
}

impl eframe::App for XkcdWindow {
    fn ui(&mut self, ui : &mut egui::Ui, frame : &mut eframe::Frame) {
    }
}