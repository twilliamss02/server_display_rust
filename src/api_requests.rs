use std::fmt::Debug;
use std::env;
use dotenvy;
use dotenvy::dotenv;
use serde::Serialize;
use chrono;

// For Spotify
use rspotify;
use rspotify::clients::OAuthClient;
use rspotify::scopes;

//For Nasa
use reqwest;

#[derive(Default, Serialize, Debug)]
pub struct SpotifyRequest {
    track_name : String,
    album_name : String,
    artist_name : String,
    track_image_link : String,
    progress_ms : u16,
    duration_ms : u16,

}
#[derive(Default, Serialize,Debug)]
pub struct NasaRequest {
    image_name : String,
    image_url : String,

}


pub async fn return_spotify() -> SpotifyRequest {
    dotenv()
        .expect("ERROR LOADING .ENV! CHECK IF EXISTS.");
    let credentials = rspotify::Credentials::from_env()
        .expect("ERROR READING RSPOTIFY .ENV VARIABLES!");
    let scopes = scopes!["user-read-currently-playing"];

    // Request authorization
    let client = rspotify::AuthCodeSpotify::with_config(
        credentials,
        rspotify::OAuth::from_env(scopes).unwrap(), //from_env = redirect_uri
        rspotify::Config {
            token_cached:true,
            token_refreshing:true,
            ..rspotify::Config::default()
        }
    );

    // Authorization approved; now get code and state from redirect uri.
    let url = client.get_authorize_url(true)
        .expect("ERROR WITH URL");
    client.prompt_for_token(&url).await
        .expect("ERROR PROMPTING FOR TOKEN");

    // Attempt to get currently playing item. Will return Ok("null") if nothing is playing.
    let crpl = client.current_user_playing_item()
        .await;

    let currently_playing : SpotifyRequest = {
        match &crpl {
            Some(t) => {
                // turning struct into string, then initializing json obj from that string.
                let full_data: serde_json::Value = serde_json::from_str(&serde_json::to_string(&t.unwrap()).unwrap()).unwrap();
                println!("{:#?}", &full_data);
                SpotifyRequest {
                    track_name: full_data["item"]["name"].to_string(),
                    track_image_link: full_data["item"]["images"][0]["url"].to_string(),
                    duration_ms : full_data["item"]["duration_ms"].as_u64().unwrap() as u16,
                    progress_ms : full_data["progress_ms"].as_u64().unwrap() as u16,
                    artist_name : full_data["item"]["artists"][0]["name"].to_string(),
                    album_name : full_data["item"]["album"]["name"].to_string(),
                }

            }
            // Default data; if nothing is playing.
            None => {
                SpotifyRequest {
                    track_name: "Nothing is playing right now...".to_string(),
                    ..SpotifyRequest::default()
                }
            }
        }
    };
    // println!("{:?}", &currently_playing);
    currently_playing











}

pub async fn return_nasa()  {
    dotenv()
        .expect("ERROR LOADING .ENV! CHECK IF EXISTS.");
    let mut nasa_url : String = env::var("NASA_APOD_URL")
        .expect("ERROR GETTING NASA URL!");
    nasa_url.push_str(&chrono::Local::now().date_naive().to_string().as_str()[2..].replace("-", ""));
    println!("{:?}", &nasa_url);

    let client = reqwest::Client::new().get(nasa_url);
    let raw_response = client.send().await.unwrap().text().await.unwrap();
    println!("{:#?}", raw_response);










}