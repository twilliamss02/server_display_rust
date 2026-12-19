mod api_requests;
mod gui;

use std::env;
use dotenvy::dotenv;
use iced;
use reqwest::{Client, ClientBuilder};
use anyhow::{Context, Result};







#[tokio::main]
async fn main() -> Result<()>{
    dotenv()
        .expect("ERROR READING .ENV");

    //Initial client declarations. Only need one initialization, clients can be reused in the .get() process.
    let xkcd_client : Client = Client::new();
    let secret = env::var("PROXMOX_SECRET")?;
    let header : String = format!("PVEAPIToken=root@pam!server={}", secret.trim());
    let mut proxmox_client = Client::builder()
        .danger_accept_invalid_certs(true)
        .build()?
        .get("https://192.168.68.62:8006/api2/json/nodes")

        .header("Authorization", header);



    Ok(())

}
