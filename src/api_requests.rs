use std::fmt::Debug;
use std::env;
use std::cmp::Ordering;
use std::ops::Deref;
use dotenvy;
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use chrono;

// For Spotify
use rspotify;
use rspotify::clients::OAuthClient;
use rspotify::{scopes, AuthCodeSpotify};

//For Nasa
use reqwest;

//For Proxmox
use leeca_proxmox;
use leeca_proxmox::NodeListItem;

#[derive(Default, Debug)]
pub struct SpotifyRequest {
    track_name : String,
    album_name : String,
    artist_name : String,
    track_image_link : String,
    progress_ms : u16,
    duration_ms : u16,

}
#[derive(Default,Deserialize,Debug)]
pub struct NasaRequest {
    title : String,
    hdurl : String,

}


#[derive(Default,Debug)]
enum RamStatus {
    #[default]
    Low, //0-60
    Medium,//61-80
    High,//81-100
}
#[derive(Default,Debug,Deserialize)]
pub struct NodeRequest {
    node : String,
    status : String,
    ram_usage : f32,
    ram_status : RamStatus,
    up_time_sec : Option<u64>,

}
#[derive(Default, Deserialize,Debug)]
pub struct XkcdRequest {
    num: i16,
    title: String,
    img: String,
}


fn return_ram_status(usage_ratio : f32) -> RamStatus {
    if usage_ratio < 0.6 { RamStatus::Low } else if usage_ratio < 80.0 { RamStatus::Medium } else { RamStatus::High }
}

fn new_from_NodeListItem(node_list_item: NodeListItem) -> Result<NodeRequest, Box<dyn std::error::Error>> {
            let ram_ratio = (node_list_item.mem.unwrap_or(0) / node_list_item.maxmem.unwrap_or(1)) as f32;
            Ok(NodeRequest {
                node : node_list_item.node,
                status : node_list_item.status,
                ram_usage : ram_ratio,
                ram_status : return_ram_status(ram_ratio),
                up_time_sec : node_list_item.uptime, })
}

pub async fn return_nasa_request() -> Result<NasaRequest, Box<dyn std::error::Error>> {
    dotenv()?;
    let mut nasa_url : String = env::var("NASA_APOD_URL")?;
    nasa_url.push_str(&chrono::Local::now().date_naive().to_string().as_str()[2..].replace("-", ""));

    let client = reqwest::Client::new();
    let response : NasaRequest  = client.get(nasa_url).send().await?.json().await?;

    Ok(response)


}

pub async fn return_proxmox_client() -> Result<leeca_proxmox::ProxmoxClient, Box<dyn std::error::Error>> {
    let mut client = leeca_proxmox::ProxmoxClient::builder()
        .host("192.168.68.62")
        .credentials("root", env::var("PROXMOX_PASSWORD")?, "pam")
        .secure(true)
        .build().await?;
    Ok(client)

}
pub async fn return_proxmox_request(client : & mut leeca_proxmox::ProxmoxClient) -> Result<Vec<NodeRequest>, Box<dyn std::error::Error>> {
    //TODO : Rewrite all of this and remove the crate. 
    client.login().await?;
    client.save_session_to_file(".proxmox_session.json")?;
    let mut node_collection = Vec::new();
    for node in client.nodes().await?.iter() {
        node_collection.push(
            new_from_NodeListItem(*node)
        );
    }
    println!("{:#?}", node_collection);
    Ok(node_collection?)





}
//Because initializing the client for pulling xkcd is so simple, we do not need a "return_xkcd_client()" function.
pub async fn return_xkcd_response(client : &reqwest::Client) -> Result<XkcdRequest, Box<dyn std::error::Error>> {

    let response : XkcdRequest = client.get("https://xkcd.com/info.0.json").send().await?.json().await?;
    println!("{:?}", response);

    Ok(response)
}


pub async fn return_spotify_client() -> Result<AuthCodeSpotify, Box<dyn std::error::Error>>{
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