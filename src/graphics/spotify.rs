// Spotify Specific Script : Holds the Spotify Window + Logic.



// use std::time::Instant;
// use iced;
// use iced::Task;
// use iced::widget::ProgressBar;
// use iced_core::Image;
// use reqwest::ClientBuilder;
// use rspotify::AuthCodeSpotify;
// use crate::api;
// use crate::api::return_spotify_request;
// 
// const SPOTIFY_IMAGE_PATH : &str = "/assets/spotify_logo.png";
// 
// #[derive(Debug, Clone)]
// pub enum Message {
//     Tick(Instant),
//     Collected,
// }
// 
// pub struct SpotifyWindow {
//     track_image_path : String,
//     track_name : String,
//     artist_name : String,
//     progress_ms : u16,
//     duration_ms : u16,
//     is_loading : bool,
// 
// }
// 
// impl SpotifyWindow {
//     // CLIENT NEEDS TO BE UNWRAPPED PRIOR TO FUNCTION. NEEDS TO BE DONE IN main.rs.
//     pub fn tick(&self, message : Message, client : AuthCodeSpotify) -> Task<Message> {
//         match message {
//             Message::Tick(_) => {
//                 Task::perform(return_spotify_request(&client), Message::Collected)
//             }
//             Message::Collected => {
// 
//             }
//         }
//         Task::none()
//     }
// }


