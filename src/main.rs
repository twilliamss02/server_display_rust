mod api_requests;

use iced;
use dotenvy::dotenv;
use std::env;
use iced::widget::sensor::Key;










#[tokio::main]
async fn main() {
    api_requests::return_spotify().await;
    api_requests::return_nasa().await;
    api_requests::return_xkcd().await;

}
