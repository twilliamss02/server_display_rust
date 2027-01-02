use std::collections::HashMap;
use std::fmt::Debug;
use std::{env};
use dotenvy;
use dotenvy::dotenv;
use serde::{Deserialize};
use chrono;

use ehttp;
use ehttp::Response;
// For Spotify
use rspotify;
use rspotify::clients::OAuthClient;
use rspotify::{scopes, AuthCodeSpotify};

//For Nasa
use reqwest;
use reqwest::{Client, RequestBuilder, Url};
use serde_json::Value;
use crate::graphics::Application;
//For Proxmox
use crate::graphics::proxmox::Node;


pub fn return_formatted_json(response: Result<Response, ehttp::Error>) -> HashMap<String, String> {
    if let Ok(raw_response) = response {
        let raw = serde_json::from_str::<HashMap<String, Value>>(raw_response.text().unwrap());
        let data : Result<HashMap<String, Value>, serde_json::Error> = match raw {
            Ok(d) => {Ok(d)},
            Err(e) => {
                let mut x = HashMap::new();
                x.insert(String::from("success"), Value::String("false".to_string()));
                Ok(x)
            }
        };
        let mut parsed : HashMap<String, String> = data.unwrap().into_iter().map(|(k,v)| {
            let val_str = match v {
                Value::String(s) => s,
                other => other.to_string(),
            };
            (k, val_str)
        })
            .collect();
        parsed.insert(String::from("success"), String::from("true"));
        return parsed
    }
    let mut x = HashMap::new();
    x.insert(String::from("success"), String::from("false"));
    x


}
pub async fn return_proxmox_request(client : RequestBuilder) -> Result<HashMap<String, Node>, Box<dyn std::error::Error>>{
    // -> Result<HashMap<String, Vec<HashMap<String,String>>>, Box<dyn std::error::Error>>
    let raw = client.send().await?.text().await?;
    let data : HashMap<String, Vec<HashMap<String,Value>>> = serde_json::from_str(&raw)?;
    let mut node_collection: HashMap<String, Node> = HashMap::new();
    for raw_node_data in data["data"].iter() {
        node_collection.insert(raw_node_data["node"].to_string().replace("\"", ""), Node::new(&raw_node_data));
    }
    Ok(node_collection)
}
pub async fn return_spotify_client() -> Result<AuthCodeSpotify, rspotify::ClientError> {
    dotenv()
        .expect("ERROR LOADING .ENV! CHECK IF EXISTS.");
    let credentials = rspotify::Credentials::from_env()
        .expect("ERROR READING RSPOTIFY .ENV VARIABLES!");
    let scopes = scopes!["user-read-currently-playing"];

    // Request authorization
    let client = AuthCodeSpotify::with_config(
        credentials,
        rspotify::OAuth::from_env(scopes).unwrap(), //from_env = redirect_uri
        rspotify::Config {
            token_cached:true,
            token_refreshing:true,
            ..rspotify::Config::default()
        }
    );

    // Authorization approved; now get code and state from redirect uri.
    let url = client.get_authorize_url(true)?;
    client.prompt_for_token(&url).await?;
    Ok(client)


}
pub async fn return_spotify_request(client : &AuthCodeSpotify) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    // Attempt to get currently playing item. Will return Ok("null") if nothing is playing.
    let crpl = client.current_user_playing_item().await?;
    let currently_playing = {
        match &crpl {
            Some(t) => {
                // turning struct into string, then initializing json obj from that string.
                let full_data: Value = serde_json::from_str(&serde_json::to_string(&t)?)?;
                let mut returning_map : HashMap<String, String> = HashMap::new();

                returning_map.insert("success".to_string(), "true".to_string());
                returning_map.insert("track_name".to_string(), full_data["item"]["name"].to_string());
                returning_map.insert("track_image_link".to_string(), full_data["item"]["album"]["images"][0]["url"].to_string());
                returning_map.insert("duration_ms".to_string(), full_data["item"]["duration_ms"].to_string());
                returning_map.insert("progress_ms".to_string(), full_data["progress_ms"].to_string());
                returning_map.insert("artist_name".to_string(), full_data["item"]["artists"][0]["name"].to_string());
                returning_map.insert("album_name".to_string(), full_data["item"]["album"]["name"].to_string());
                returning_map

            }
            // Default data; if nothing is playing or another condition.
            //TODO: Verify local file compatibility
            _ => {
                let mut returning_map : HashMap<String, String> = HashMap::new();
                returning_map.insert("success".to_string(), "false".to_string());
                returning_map
            }

        }
    };
    // println!("{:?}", &currently_playing);
    Ok(currently_playing)
}