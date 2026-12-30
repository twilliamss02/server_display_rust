use std::collections::HashMap;
use std::env;
use std::sync::mpsc::{channel, Receiver, Sender};
use dotenvy::{dotenv, from_path};
use egui::{include_image, Color32, Vec2};
use reqwest::{Client, Method, Request, RequestBuilder, Url};
use reqwest::header::HeaderMap;
use crate::{api, egui};
use crate::graphics::ThemeStructure;

pub struct ProxmoxWindow {
    client : RequestBuilder,
    theme : &'static ThemeStructure,
    is_loading : bool,
    tx : Sender<Result<HashMap<String, String>, String>>,
    rx : Receiver<Result<HashMap<String, String>, String>>,
    node_collection: HashMap<String, SpecificNode>,


}
#[derive(Default)]
pub struct Node {
    name : String,
    status : String,
    mem : i16,
    maxmem : i16,
    ip : String,
}

pub enum SpecificNode {
    Jupiter(Node),
    Neptune(Node),
    Venus(Node),
    Earth(Node),
}
impl ProxmoxWindow {
    pub fn new(theme : &'static ThemeStructure) -> Self {
        dotenv()
            .expect("ERROR LOADING .ENV! CHECK IF EXISTS.");
        let (tx, rx) = channel();
        let mut headers : HeaderMap<String> = HeaderMap::default();
        let proxmox_secret = env::var("PROXMOX_SECRET")
            .expect("ERROR READING PROXMOX SECRET .ENV VARIABLES!");


        ProxmoxWindow {
            theme,
            tx,
            rx, is_loading : false,
            node_collection: HashMap::new(),
            client : Client::new().get(Url::parse("http://192.168.68.62:8006/api2/json/").unwrap())
                .header("Authentication:",format!("PVEAPIToken=root@pam!server={}", proxmox_secret))
        }
    }
    pub fn fetch(&mut self, ctx: &egui::Context, rt : &tokio::runtime::Runtime) {
        println!("3");

        self.is_loading = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();

        // let cloned_client = self.client.try_clone();


        // if let Some(client) = cloned_client {
            rt.spawn(async move {
                let client = Client::new().get(Url::parse("http://192.168.68.62:8006/api2/json/").unwrap())
                    .header("Authorization",format!("PVEAPIToken=root@pam!server={}", env::var("PROXMOX_SECRET").unwrap()));
                println!("1");
                let result = api::return_proxmox_request(client).await;
                match result {
                    Ok(data_center) => {
                        println!("{:#?}", data_center);
                    }
                    Err(e) => {println!("{:#?}", e)}
                }


            });

        // }



    }
    fn return_styled_text(&self,text : impl Into<String>) -> egui::RichText {
        egui::RichText::new(text).color(Color32::from_hex(self.theme.text).unwrap()).size(20.0).monospace()
    }
    fn make_node_frame(&self,ui: &mut egui::Ui,node_name : &str) {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.take_available_width();
            ui.set_max_size(egui::Vec2::new(ui.available_width() / 4.1, ui.available_height()));
            ui.label("hi");
            ui.add(egui::Image::from_uri(format!("file:///assets/{}.png", node_name)).fit_to_exact_size(Vec2::from([100.0,100.0])));
            ui.add_space(20.0);
            ui.label(self.return_styled_text("STATUS"));
            ui.add_space(20.0);

            ui.label(self.return_styled_text("RAM"));
            ui.add_space(20.0);

            ui.label(self.return_styled_text("OTHER"));
        });

    }
}



impl eframe::App for ProxmoxWindow {

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        // MAIN LEFT TO RIGHT LAYOUT
        ui.columns(4, |columns|{
            self.make_node_frame(&mut columns[0], "jupiter");
            self.make_node_frame(&mut columns[1], "venus");
            self.make_node_frame(&mut columns[2], "earth");
            self.make_node_frame(&mut columns[3], "neptune");










        });

    }
}




