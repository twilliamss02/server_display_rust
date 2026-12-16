
use dotenvy;
use dotenvy::dotenv;
use rspotify;
use rspotify::clients::OAuthClient;
use rspotify::scopes;

use serde::Serialize;

#[derive(Default, Serialize, Debug)]
struct CurrentlyPlayingData {
    track_name : String,
    album_name : String,
    artist_name : String,
    track_image_link : String,
    progress_ms : u16,
    duration_ms : u16,

}


pub async fn return_spotify() {
    dotenv()
        .expect("Error loading .env!");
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
        .await
        .expect("ERROR READING CURRENTLY PLAYING");

    let currently_playing : CurrentlyPlayingData = {
        match &crpl {
            Some(_) => {
                let full_data: serde_json::Value = serde_json::from_str(&serde_json::to_string(&crpl.unwrap()).unwrap()).unwrap();
                println!("{:#?}", &full_data);
                CurrentlyPlayingData {
                    track_name: full_data["item"]["name"].to_string(),
                    track_image_link: full_data["item"]["images"][0]["url"].to_string(),
                    duration_ms : full_data["item"]["duration_ms"].as_u64().unwrap() as u16,
                    progress_ms : full_data["progress_ms"].as_u64().unwrap() as u16,
                    artist_name : full_data["item"]["artists"][0]["name"].to_string(),
                    album_name : full_data["item"]["album"]["name"].to_string(),
                }

            }
            None => {
                CurrentlyPlayingData {
                    track_name: "Nothing is playing right now...".to_string(),
                    ..CurrentlyPlayingData::default()
                }
            }
        }
    };



    println!("{:?}", &currently_playing);







}
