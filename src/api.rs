use std::collections::HashMap;
use std::fmt::Debug;
use std::{env, io};
use std::io::Bytes;
use std::iter::Map;
use dotenvy;
use dotenvy::dotenv;
use serde::{Deserialize};
use chrono;
use iced::widget::image;

// For Spotify
use rspotify;
use rspotify::clients::OAuthClient;
use rspotify::{scopes, AuthCodeSpotify};

//For Nasa
use reqwest;
use reqwest::{Client, ClientBuilder, RequestBuilder, Url};
//For Proxmox

#[derive(Default, Debug)]
pub struct SpotifyRequest {
    pub track_name : String,
    pub album_name : String,
    pub artist_name : String,
    pub track_image_link : String,
    pub progress_ms : u16,
    pub duration_ms : u16,

}

#[derive(Default,Deserialize,Debug)]
pub struct NasaRequest {
    title : String,
    hdurl : String,

}

#[derive(Deserialize, Debug)]
struct DataCenterRequest {
    data : [Node;4]
}
#[derive(Default,Debug)]
enum RamStatus {
    #[default]
    Low, //0-60
    Medium,//61-80
    High,//81-100
}
#[derive(Debug,Deserialize,Clone)]
pub struct Node {
    node: String,
    status: String,
    mem: Option<f32>,
    maxmem: Option<f32>,
    uptime: Option<u64>,
    ssl_fingerprint: String,
    id: String,
    maxdisk: Option<u64>,
    level: Option<String>,
    cpu: Option<f64>,
    r#type: String,
    maxcpu: Option<u8>,
    disk: Option<u64>,
}


#[derive(Deserialize,Debug)]
pub struct XkcdRequest {
    pub num: i16,
    pub title: String,
    pub img: String,
    
    #[serde(skip_deserializing, default = "xkcd_default_handle")]
    pub img_bytes: image::Handle,
}


fn return_ram_status(usage_ratio : f32) -> RamStatus {
    if usage_ratio < 0.6 { RamStatus::Low } else if usage_ratio < 80.0 { RamStatus::Medium } else { RamStatus::High }
}



pub async fn return_nasa_request() -> Result<NasaRequest, Box<dyn std::error::Error>> {
    dotenv()?;
    let mut nasa_url : String = env::var("NASA_APOD_URL")?;
    nasa_url.push_str(&chrono::Local::now().date_naive().to_string().as_str()[2..].replace("-", ""));

    let client = reqwest::Client::new();
    let response : NasaRequest  = client.get(nasa_url).send().await?.json().await?;


    Ok(response)


}


pub async fn return_proxmox_request(client : RequestBuilder) -> Result<HashMap<String, Node>, Box<dyn std::error::Error>> {
    let mut node_collection : HashMap<String, Node> = HashMap::new();
    let response : DataCenterRequest = client.send().await?.json().await?;

    for node_info in &response.data {
        node_collection.insert(node_info.node.to_owned(), node_info.clone());

    }
    Ok(node_collection)





}
//Because initializing the client for pulling xkcd is so simple, we do not need a "return_xkcd_client()" function.
pub async fn return_xkcd_response(client : &reqwest::Client) -> Result<XkcdRequest, String> {

    let mut response : XkcdRequest = client.get("https://xkcd.com/info.0.json").send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let comic_image = reqwest::get(&response.img)
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    response.img_bytes = image::Handle::from_bytes(comic_image);


    println!("{:?}", response);

    Ok(response)
}

pub fn xkcd_default_handle() -> image::Handle {
    image::Handle::from_path("/assets/xkcd_default.png")
}

pub async fn return_spotify_client() -> Result<AuthCodeSpotify, Box<dyn std::error::Error>> {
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
pub async fn return_spotify_request(client : &AuthCodeSpotify) -> Result<SpotifyRequest, Box<dyn std::error::Error>> {


    // Attempt to get currently playing item. Will return Ok("null") if nothing is playing.
    let crpl = client.current_user_playing_item().await?;

    let currently_playing : SpotifyRequest = {
        match &crpl {
            Some(t) => {
                // turning struct into string, then initializing json obj from that string.
                let full_data: serde_json::Value = serde_json::from_str(&serde_json::to_string(&t)?)?;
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
            // Default data; if nothing is playing or another condition.
            //TODO: Verify local file compatibility
            _ => {
                SpotifyRequest {
                    track_name: "Nothing is playing right now...".to_string(),
                    ..SpotifyRequest::default()
                }
            }

        }
    };
    // println!("{:?}", &currently_playing);
    Ok(currently_playing)
}