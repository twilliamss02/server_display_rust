// Main Graphics Parent Script : Handles the GUI

use iced;

use iced::{time, Element, Subscription, Task};
use iced::font;
use iced::Font;
use std::time::{Duration, Instant};
use crate::graphics::xkcd::XkcdWindow;

//NEED TO BE PUBLIC
pub mod spotify;
pub mod xkcd;

const MAIN_FONT : Font = Font {
    family : font::Family::Monospace,
    weight : font::Weight::Bold,
    stretch : font::Stretch::Normal,
    style : font::Style::Normal,
};

#[derive(Debug, Clone)]
pub enum Message {
    StartCollection(Instant),
    // SpotifyMessage(spotify::Message),
    EndCollection,
}








pub struct App {
    running : bool,
    xkcd_window: XkcdWindow,
}


impl App {
    pub fn update(&mut self, _message: Message) -> Task<Message>{
        match _message {
            Message::StartCollection(_) => {
                Task::perform(self.xkcd_window.fetch(), |x| Message::EndCollection(x))


            }
            Message::EndCollection => {

            }
        }

    }

    pub fn view(&self) -> Element<'_, Message> {
        self.xkcd_window.view().into

    }
    pub fn start_collection_loop(&self) -> Subscription<Message> {
        if self.running {
            time::every(Duration::from_secs(1)).map(Message::StartCollection)
        } else {
            Subscription::none()
        }
    }
}
