mod spotify_handling;

use iced;
use dotenvy::dotenv;
use std::env;
use std::io::{self, Write};
use iced::widget::text_input;
use spotify_rs::{AuthCodeClient, RedirectUrl};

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
pub async fn main() -> Result<(), Box<dyn std::error::Error>>{
    dotenv().ok();
    let refresh_token = spotify_rs::Token::deserialize()

    let redirect_uri = RedirectUrl::new("https://example.com".to_owned())?;

    // let auto_refresh = true;
    let spotify = AuthCodeClient::from_access_token(
        env::var("CLIENT_ID")?,
        env::var("CLIENT_SECRET")?,
        true,
        env::var("REFRESH_TOKEN")
    )
    // println!("AAA{}", spotify_rs::album("album").get(& mut spotify).await?.name);
    Ok(())

}
