use iced::Task;
use iced::widget::text;
use iced_core::Font;
use reqwest::Client;
use crate::iced;
use super::Message;
use crate::api;
use crate::api::XkcdRequest;


const JB_FONT : Font = Font::with_name("JetBrains Mono");

pub enum ChildMessage {
    Tick(Message),
    FontLoaded(Message),
}


#[derive(Debug, Clone)]
pub struct XkcdWindow {
    comic_num : String,
    comic_title : String,
    comic_image : iced::widget::image::Handle,
    dummy_count : i8,
    client : Client,
}


impl XkcdWindow {

    pub fn new() -> Self {
        XkcdWindow {
            comic_num : "0".to_string(),
            comic_title : "Null".to_string(),
            comic_image : return_default_handle(),
            dummy_count : 1,
            client : Client::new()
        }
    }
    pub fn update(&mut self, m : Message) -> Task<Message>{
        Task::none()
    }
    pub fn view(&self) -> iced::Element<'_, Message> {
        iced::widget::column![
            iced::widget::text(self.comic_title.clone()).font(JB_FONT),
            iced::widget::image(self.comic_image.clone()),
            iced::widget::text(self.comic_num.clone()).font(JB_FONT)
        ]

        .spacing(20)
            .into()

    }

}
fn return_default_handle() -> iced::widget::image::Handle {
    iced::widget::image::Handle::from_path("assets/xkcd_default.jpg")
}
// Widget styling shortcuts





