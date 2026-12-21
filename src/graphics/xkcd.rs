use iced::Task;
use iced::widget::text;
use iced_core::Font;
use reqwest::Client;
use tokio::time::Instant;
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
    is_fetching : bool,
    comic_num : String,
    comic_title : String,
    comic_image : iced::widget::image::Handle,
    dummy_count : i8,
    client : Option<Client>,
}


impl XkcdWindow {

    pub fn new() -> Self {
        let client = Client::new();
        let data = api::return_xkcd_response(&client);
        return_self_from_response(Err("new".to_string()))



    }


    pub fn update(&mut self, m : Message) -> Task<Message>{

        match m {
            Message::Tick(_) => {
                self.dummy_count += 1;
                //NEED TO ADD TASK::PERFORM()
                Task::none()

            }
            Message::None => {
                Task::none()
            }
            _ => {Task::none()}
        }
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




fn return_self_from_response(data : Result<XkcdRequest, String>) -> XkcdWindow {
    match data {
        Ok(response) => {
            XkcdWindow {
                is_fetching : false,
                comic_num : response.num.to_string(),
                comic_title : response.title,
                comic_image : response.img_bytes,
                dummy_count : 1,

                client: None,
            }
        }
        Err(e) => {
            XkcdWindow {
                is_fetching : false,
                comic_num : String::from("comic_num"),
                comic_title : String::from("comic_title"),
                comic_image : api::xkcd_default_handle(),
                dummy_count : 1,

                client: None,
            }
        }
    }

}
