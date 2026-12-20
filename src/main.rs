mod api;
mod graphics;

use std::env;
use dotenvy::dotenv;
use iced;
use reqwest::{Client, ClientBuilder};
use anyhow::{Context, Result};







#[tokio::main]
async fn main() -> Result<iced::Result, Box<dyn std::error::Error>>{
    dotenv()
        .expect("ERROR READING .ENV");
    
    iced::run(
        graphics::App::update,
        graphics::App::view//Boot function,
        //Update
        //View
    )?;


    Ok(Ok(()))

}
