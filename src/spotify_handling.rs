use rspotify;
use std::{env, io};
use std::io::Write;
use dotenvy;
use dotenvy::dotenv;
use std::collections::HashSet;
use rspotify::clients::{BaseClient, OAuthClient};

pub async fn return_spotify() {
    dotenv()
        .expect("Error loading .env!");
    let credentials = rspotify::Credentials::new(
        env::var("CLIENT_ID")
            .expect("error loading client id!")
            .as_str(),
        env::var("CLIENT_SECRET")
            .expect("error loading client secret")
            .as_str(),

    );
    let mut scopes = HashSet::new();
    scopes.insert(String::from("user-read-currently-playing"));

    let client = rspotify::AuthCodeSpotify::new(
        credentials,
        rspotify::OAuth::from_env(scopes).unwrap()

    );
    // println!("{}",client.get_authorize_url(true).unwrap());
    //
    //
    // let mut code = String::new();
    // io::stdin()
    //     .read_line(&mut code)
    //     .expect("ERROR CODE");
    // let parsed_code = client.parse_response_code(&code).unwrap();
    // client.request_token(&parsed_code).await.expect("TODO: panic message");
    // println!("{:?}", client.refresh_token().await);
    // println!("{:?}", client.current_user_playing_item().await);



}
