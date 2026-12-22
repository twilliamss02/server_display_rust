// Main graphical component. "Parent" of the sub-windows (spotify, proxmox, xkcd, and nasa).

use iced::Task;
use iced_core::Theme;
use tokio::time::Instant;
use crate::graphics::xkcd::XkcdWindow;

pub mod xkcd;
pub mod spotify;




pub enum Message {
    Tick,
    None,
    FontLoaded(Result<(), iced::font::Error>),
    Quit,
    //KeyboardInput(key)


}


#[derive(Clone)]
pub struct App {
    pub xkcd_window: XkcdWindow
}



impl App {

    pub fn new() -> Self {
        App {
            xkcd_window: XkcdWindow::new()
        }

    }
    pub fn update(&mut self, m : Message) {

    }
    pub fn view(&self) -> iced::Element<'_, Message> {
        iced::widget::text("Hey").into()

    }




    pub fn return_theme() -> Theme {
        Theme::Dracula
    }
    pub fn load_font() -> Task<Message> {
        iced::font::load(include_bytes!("../assets/JetBrainsMono-Regular.ttf")).map(Message::FontLoaded)

    }
}