#[allow(dead_code)]
mod api;
mod graphics;


use std::env;
use dotenvy::dotenv;
use iced;
use reqwest::{Client, ClientBuilder};
use anyhow::{Context, Result};
use tokio::time::Instant;
use crate::graphics::{App, Message};


fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(App::return_theme())
        .run()

}
