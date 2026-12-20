// Xkcd Specific Script : Holds the Xkcd Window + Logic.

use iced::{Element, Task};
use reqwest::Client;
use tokio::time::Instant;
use crate::api::{return_xkcd_response, XkcdRequest};

pub enum Message {
    Tick(Instant),
    Collected(Result<XkcdRequest, String>)

}
pub struct XkcdWindow {
    num: i16,
    title : String,
    comic_image: iced_core::image::Handle,
    client : Client,

}



impl XkcdWindow {

    pub fn update(&mut self, message : Message) -> Task<Message> {
        match message {
            Message::Collected(Err(_)) => {
                Task::none()
            }
            Message::Collected(Ok(d)) => {

                self.num = d.num;
                self.title = d.title;
                self.comic_image = d.img_bytes;
                Task::none()

            }
            Message::Tick(_) => {
                self.fetch()


            }
        }
    }
    pub fn fetch(&self) -> Task<Message> {
        let client = self.client.clone();
        Task::perform(return_xkcd_response(client), |x| Message::Collected(x))
    }
    pub fn view(&self) -> Element<'_, Message> {
        let number_widget = iced::widget::text(self.num);
        let title_widget = iced::widget::text(self.title.clone()).size(50);
        let image_widget = iced::widget::image(self.comic_image.clone());
        iced::widget::column![number_widget, title_widget, image_widget].spacing(10).into()
    }
}