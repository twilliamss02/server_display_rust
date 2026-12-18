mod api_requests;

use iced;
use reqwest::Client;










#[tokio::main]
async fn main() {
    let xkcd_client : Client = Client::new();
    let proxmox_client = api_requests::return_proxmox_client().await;
    let spotify_client = api_requests::return_spotify_client().await;
    api_requests::return_spotify_request(&spotify_client.unwrap()).await.expect("TODO: panic message");
    api_requests::return_nasa_request().await;
    api_requests::return_xkcd_response(&xkcd_client).await;
    api_requests::return_proxmox_request(&mut proxmox_client.unwrap());

}
