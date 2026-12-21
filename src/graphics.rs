use iced::Task;
use iced_core::Theme;
use tokio::time::Instant;
use crate::graphics::xkcd::XkcdWindow;

pub mod xkcd;
pub mod spotify;




pub enum Message {
    Tick(Instant),
    None,
    FontLoaded(Result<(), iced::font::Error>)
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


        match m {
            Message::Tick(_) => {
                //Send update to all children.
                self.xkcd_window.update(m);

            }
            Message::None => {}
            Message::FontLoaded(result) => {}
        }
    }
    pub fn view(&self) -> iced::Element<'_, Message> {
        self.xkcd_window.view()
    }




    pub fn return_theme() -> Theme {
        Theme::Dracula
    }
    pub fn load_font() -> Task<Message> {
        iced::font::load(include_bytes!("../assets/JetBrainsMono-Regular.ttf")).map(Message::FontLoaded)

    }
}