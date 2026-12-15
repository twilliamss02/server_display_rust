use std::collections::HashMap;
use std::thread::current;
use serde_json::Serializer;
use dotenvy;
use dotenvy::dotenv;
use rspotify;
use rspotify::clients::OAuthClient;
use rspotify::scopes;
use json;
use rspotify::model::{track, PlayableItem};
use serde::Serialize;

#[derive(Default, Serialize)]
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

    //1. Request authorization
    let client = rspotify::AuthCodeSpotify::with_config(
        credentials,
        rspotify::OAuth::from_env(scopes).unwrap(), //from_env = redirect_uri
        rspotify::Config {
            token_cached:true,
            token_refreshing:true,
            ..rspotify::Config::default()
        }
    );

    //Authorization approved; now get code and state from redirect uri.
    let url = client.get_authorize_url(true)
        .expect("ERROR WITH URL");
    client.prompt_for_token(&url).await
        .expect("ERROR PROMPTING FOR TOKEN");


    let currently_playing = serde_json::ser::to_string_pretty(&client.current_user_playing_item()
        .await
        .expect("ERROR READING CURRENTLY PLAYING")
        .unwrap_or();
    println!("{:?}", currently_playing);



    // let mut currently_playing_structure =
    //     match currently_playing {
    //     //If nothing is currently playing, the value will be None. Need to accommodate this.
    //     None => {
    //         CurrentlyPlayingData {
    //             track_name: "Nothing is playing right now...".to_string(),
    //             album_name: "".to_string(),
    //             artist_name: "".to_string(),
    //             track_image_link: "".to_string(),
    //             progress_ms: 0,
    //             duration_ms: 0,
    //         }
    //     }
    //     //Okay, something IS currently playing. Need to properly load it into the struct.
    //     Some(t) => {
    //         CurrentlyPlayingData {
    //             track_name: match t.item.unwrap() {
    //                 PlayableItem::Track(track::FullTrack) => {
    //                     t.item.unwrap().
    //                 }
    //             },
    //             album_name:,
    //             artist_name:,
    //             track_image_link:,
    //             progress_ms:t.progress.unwrap().num_milliseconds() as u16,
    //             duration_ms:,
    //         }
    //
    //
    //     }



}
