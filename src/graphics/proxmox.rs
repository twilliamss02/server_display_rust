use std::collections::HashMap;
use std::env;
use std::sync::mpsc::{channel, Receiver, Sender};
use dotenvy::{dotenv, from_path};
use egui::{include_image, Color32, Vec2};
use reqwest::{Client, Method, Request, RequestBuilder, Url};
use reqwest::header::HeaderMap;
use serde_json::Value;
use crate::{api, egui};
use crate::graphics::ThemeStructure;




pub struct ProxmoxWindow {
    client : RequestBuilder,
    theme : &'static ThemeStructure,
    is_loading : bool,
    tx : Sender<Result<HashMap<String, Node>, String>>,
    rx : Receiver<Result<HashMap<String, Node>, String>>,
    node_collection: HashMap<String, Node>,


}
#[derive(Default, Debug)]
pub struct Node {
    pub name : String,
    pub status : String,
    pub mem : u128,
    pub maxmem : u128,
}

pub enum SpecificNode {
    Jupiter(Node),
    Neptune(Node),
    Venus(Node),
    Earth(Node),
    Error(),
}
impl Node {
    pub fn new(data : &HashMap<String, Value>) -> Node {
        match data["status"].as_str().unwrap() {


            // If node is offline.
            "offline" => Node {
                name : data["node"].to_string().replace("\"", ""),
                status : String::from("offline"),
                ..Node::default()

            },
            "online" => Node {
                name : data["node"].to_string().replace("\"", ""),
                status : String::from("online"),
                mem: data["mem"].as_i64().unwrap() as u128,
                maxmem: data["maxmem"].as_i64().unwrap() as u128,
            },
            _ => {
                Node::default()}
        }
    }
}
impl ProxmoxWindow {
    pub fn new(theme: &'static ThemeStructure) -> Self {
        dotenv()
            .expect("ERROR LOADING .ENV! CHECK IF EXISTS.");
        let (tx, rx) = channel();
        let secret = env::var("PROXMOX_SECRET").unwrap();
        let header: String = format!("PVEAPIToken=root@pam!server={}", secret.trim());
        let client = Client::builder()
            .danger_accept_invalid_certs(true)
            .build().unwrap()
            .get("https://192.168.68.62:8006/api2/json/nodes/")

            .header("Authorization", header);


        ProxmoxWindow {
            theme,
            tx,
            rx,
            is_loading: false,
            node_collection: HashMap::new(),
            client,

        }
    }
    pub fn fetch(&mut self, ctx: &egui::Context, rt: &tokio::runtime::Runtime) {

        self.is_loading = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();

        let cloned_client = self.client.try_clone().unwrap();


        // if let Some(client) = cloned_client {
        rt.spawn(async move {
            let result = api::return_proxmox_request(cloned_client).await;
            let _ = tx.send(result.map_err(|e| e.to_string())).expect("TODO: panic message");
            ctx.request_repaint();
        }
        );


    }
    fn return_ram_text(&self, mem: u128, maxmem : u128, size : f32) -> egui::RichText {
        if maxmem == 0 {
            return egui::RichText::new("").color(Color32::GREEN).size(size).monospace()

        }
        let ratio = (mem / maxmem) as f32;

        if ratio <= 0.4 {
            egui::RichText::new(format!("{:.2} GB", mem as f32 / 1000000000.0 )).color(Color32::GREEN).size(size).monospace()

        } else if ratio <= 0.75 {
            egui::RichText::new(format!("{:.2} GB", mem as f32 / 1000000000.0 )).color(Color32::YELLOW).size(size).monospace()

        } else {
            egui::RichText::new(format!("{:.2} GB", mem as f32 / 1000000000.0 )).color(Color32::RED).size(size).monospace()

        }

    }
    fn return_status_text(&self, status: String, size : f32) -> egui::RichText {
        if status == String::from("online") {
            egui::RichText::new("ONLINE").color(Color32::GREEN).size(size).monospace()

        } else {
            egui::RichText::new("ONLINE").color(Color32::RED).size(size).monospace()

        }
    }
    fn return_styled_text(&self, text: impl Into<String>, size : f32) -> egui::RichText {
        egui::RichText::new(text).color(Color32::from_hex(self.theme.text).unwrap()).size(size).monospace()
    }
    fn make_node_frame(&self, ui: &mut egui::Ui, node_name : &str,width : f32) {
        // We found the node, successful
        if let Some(node) = self.node_collection.get(node_name) {
            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.take_available_width();
                ui.set_max_size(Vec2::new(ui.available_width() / 4.1, ui.available_height()));
                ui.add_space(20.0);

                ui.add(egui::Image::from_uri(format!("file:///assets/{}.png", node.name.clone())).fit_to_exact_size(Vec2::from([100.0, 100.0])));
                ui.add_space(20.0);
                ui.label(self.return_status_text(node.status.clone(), 30.0));
                ui.add_space(60.0);

                ui.label(self.return_ram_text(node.mem, node.maxmem, 25.0));

            });
        // Didn't find the node, unsuccessful
        } else {
            ui.take_available_width();
            ui.set_max_size(Vec2::new(ui.available_width() / 4.1, ui.available_height()));
            ui.add_space(20.0);

            ui.add(egui::Image::from_uri(format!("file:///assets/{}.png", node_name)).fit_to_exact_size(Vec2::from([100.0, 100.0])));
            ui.add_space(20.0);

            ui.label(self.return_styled_text("ERROR", 20.0));
        };

        }
    }



impl eframe::App for ProxmoxWindow {

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Ok(Ok(data)) = self.rx.try_recv() {
            self.node_collection = data;
        }
        let size = ui.available_width() * self.theme.text_size;

        // MAIN LEFT TO RIGHT LAYOUT
        ui.columns(4, |columns|{

            self.make_node_frame(&mut columns[0], "venus", size);
            self.make_node_frame(&mut columns[1], "earth",size);
            self.make_node_frame(&mut columns[2], "jupiter",size);
            self.make_node_frame(&mut columns[3], "neptune",size);

        });

    }
}




