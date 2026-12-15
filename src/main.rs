mod spotify_handling;

use iced;
use dotenvy::dotenv;
use std::env;
use iced::widget::sensor::Key;

enum Message {

}

#[derive(Default)]
struct SpotifyWidget {

    album_image : String, //URL TO IMAGE
    song_title : String,
    artist_title : String,
    album_title : String,
    progress_ms : u32,
    duration_ms : u32,


}






#[tokio::main]
async fn main() {
    spotify_handling::return_spotify().await;

}
