pub mod xkcd;
pub mod logging;
pub mod nasa;
pub mod proxmox;
pub mod spotify;
pub mod api_connector;

use std::cmp::PartialEq;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time;
use std::time::Duration;
use egui;
use egui::{Color32, FontDefinitions,RichText, Stroke,};

use tokio::runtime::Runtime;
use tokio::time::{interval, MissedTickBehavior};
use crate::graphics::logging::LoggingWindow;
use crate::graphics::nasa::NasaWindow;
use crate::graphics::proxmox::ProxmoxWindow;
use crate::graphics::spotify::SpotifyWindow;
use crate::graphics::xkcd::XkcdWindow;


const COMMON_OUTER_MARGIN : f32 = 10f32;
const COMMON_INNER_MARGIN : f32 = 10f32;
const COMMON_STROKE_WIDTH : f32 = 5f32;
const COMMON_CORNER_RADIUS : f32 = 15f32;

// ALL FIELDS SHOULD BE HEX CODES.
pub struct ThemeStructure {
    // MAIN BG FILL COLORS
    bg_primary : &'static str,
    bg_secondary : &'static str,

    // STROKE COLORS
    top_left_ol : &'static str,
    top_mid_ol : &'static str,
    top_right_ol : &'static str,
    bottom_mid_ol : &'static str,
    bottom_right_ol : &'static str,

    // WINDOW FILL COLORS
    top_right_fill : &'static str,
    top_mid_fill : &'static str,
    bottom_right_fill : &'static str,
    bottom_mid_fill : &'static str,
    logging_top_fill : &'static str,
    logging_bottom_fill : &'static str,

    // TEXT COLORS
    main_title : &'static str,
    title : &'static str,
    heading : &'static str,
    text : &'static str,

    //TEXT SIZE (AS RATIOS OF SCREEN WIDTH)
    main_title_size : f32,
    title_size : f32,
    heading_size : f32,
    text_size : f32,






}


const DARK_THEME: ThemeStructure = ThemeStructure {
    bg_primary : "#2C2C2C",
    bg_secondary : "#252829",
    top_left_ol : "#CCCCCC",
    top_mid_ol: "#CCCCCC",
    top_right_ol: "#CCCCCC",
    bottom_mid_ol: "#CCCCCC",
    bottom_right_ol: "#CCCCCC",
    top_right_fill: "#AAAAAA",
    top_mid_fill: "#195761",
    bottom_right_fill: "#171111",
    bottom_mid_fill: "#3B206B",
    logging_top_fill : "#002966",
    logging_bottom_fill : "#000E24",
    main_title : "#003D99",
    title : "#FFFFFF",
    heading : "#FFFFFF",
    text : "#FFFFFF",

    main_title_size : 0.02,
    title_size : 0.01,
    heading_size : 0.01,
    text_size : 0.06,
};
const DARK_ARCTIC_THEME : ThemeStructure = ThemeStructure {
    bg_primary: "#000E24",
    bg_secondary: "#000E24",
    top_left_ol: "#66A3FF",
    top_mid_ol: "#66A3FF",
    top_right_ol: "#66A3FF",
    bottom_mid_ol: "#66A3FF",
    bottom_right_ol: "#66A3FF",
    top_right_fill: "#002966",
    top_mid_fill: "#002966",
    bottom_right_fill: "#002966",
    bottom_mid_fill: "#002966",
    logging_top_fill: "#002966",
    logging_bottom_fill: "#002966",
    main_title : "#0052CC",
    title : "#CCE0FF",
    heading: "#99C2FF",
    text: "#E5F0FF",
    main_title_size : 0.02,
    title_size : 0.01,
    heading_size : 0.01,
    text_size : 0.06,
};
const MINT_THEME : ThemeStructure = ThemeStructure {
    bg_primary: "#003323",
    bg_secondary: "#006646",
    top_left_ol: "#00FFAE",
    top_mid_ol: "#00FFAE",
    top_right_ol: "#00FFAE",
    bottom_mid_ol: "#00FFAE",
    bottom_right_ol: "#00FFAE",
    top_right_fill: "#00CC8B",
    top_mid_fill: "#00CC8B",
    bottom_right_fill: "#00CC8B",
    bottom_mid_fill: "#00CC8B",
    logging_top_fill: "#00CC8B",
    logging_bottom_fill: "#00CC8B",
    main_title : "#99FFDF",
    title : "#E5FFF7",
    heading: "#E5FFF7",
    text: "#E5FFF7",
    main_title_size : 0.02,
    title_size : 0.05,
    heading_size : 0.05,
    text_size : 0.04,
};

const THEME_BANK : [ThemeStructure ; 3] = [
    DARK_ARCTIC_THEME,
    DARK_THEME,
    MINT_THEME,

];

pub struct Application {
    pub x : f32,
    pub y : f32,
    pub theme : &'static ThemeStructure,
    pub xkcd_window: XkcdWindow,
    pub logging_window: LoggingWindow,
    pub nasa_window: NasaWindow,
    pub proxmox_window: ProxmoxWindow,
    pub spotify_window: SpotifyWindow,
    pub tx : Sender<Result<String, String>>,
    pub rx: Receiver<Result<String, String>>,
    pub rt : Runtime,
    pub loading : bool,
    update_tx : Sender<bool>,
    update_rx : Receiver<bool>,
}


impl Application {
    fn update(&mut self, ui: &mut egui::Ui) {
        self.xkcd_window.fetch(&ui.ctx());
        self.nasa_window.fetch(&ui.ctx());
        self.spotify_window.fetch(&ui.ctx(), &self.rt);
        self.proxmox_window.fetch(&ui.ctx(), &self.rt);
    }
    pub async fn new(cc: &eframe::CreationContext<'_>) -> Self {

        //MESSY FONT HANDLINGS

        let (tx, rx) = mpsc::channel();
        let rt = Runtime::new().expect("ERROR CREATING RUNTIME");

        let (update_tx, update_rx) = mpsc::channel();
        let copied_update_tx = update_tx.clone();
        let copied_ctx = cc.egui_ctx.clone();

        tokio::spawn(async move {

            loop {
                tokio::time::sleep(Duration::from_secs(2)).await;
                let _ = copied_update_tx.send(true);
                copied_ctx.request_repaint();
            }
        }
        );




        let theme = &MINT_THEME;
        Application {
            tx,
            rx,
            theme,
            xkcd_window: XkcdWindow::new(theme),
            logging_window : LoggingWindow::new(theme),
            nasa_window : NasaWindow::new(theme),
            proxmox_window : ProxmoxWindow::new(theme),
            spotify_window : SpotifyWindow::new(theme).await,
            x : 0.0,
            y : 0.0,
            loading : false,
            rt,
            update_tx,
            update_rx
        }
    }

}



impl eframe::App for Application {

    fn logic(&mut self, ctx: &egui::Context, _frame : &mut eframe::Frame) {
        ctx.plugin_or_default::<egui_async::EguiAsyncPlugin>();

    }
    fn ui(&mut self, ui : &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Ok(updating) = self.update_rx.try_recv() {
            if updating {
                self.update(ui);

            }
        }


        let window_size = ui.ctx().viewport_rect();
        gradient(ui, Color32::from_hex(self.theme.bg_primary).unwrap(), Color32::from_hex(self.theme.bg_secondary).unwrap());






        self.x = window_size.max.x - window_size.min.x;
        self.y = window_size.max.y - window_size.min.y;


        // TOP PANEL (Title)
        egui::Panel::top("title")
            .show_separator_line(false)
            .show(ui, |ui| {


            egui::MenuBar::new().ui(ui, |ui| {
                ui.monospace(RichText::new("seRveR display v2").size(20.0).color(Color32::from_hex(self.theme.main_title).unwrap()).italics());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {

                    if ui.button(RichText::new(">").size(30.0).color(Color32::from_hex(self.theme.title).unwrap()).strong()).clicked() {
                    }
                    if ui.button(RichText::new("X").size(30.0).color(Color32::LIGHT_RED)).clicked() {
                        ui.close();
                    }
                })
            });
        });


        // LEFT ONE PANEL
        egui::Panel::left("left_panel")
            .max_size(self.x * 0.9)
            .show_separator_line(false)

            .frame(egui::Frame::new()
                .outer_margin(COMMON_OUTER_MARGIN)
                .corner_radius(COMMON_CORNER_RADIUS)
                .fill(Color32::from_hex(self.theme.logging_top_fill).unwrap())

                .stroke(make_stroke(COMMON_STROKE_WIDTH,self.theme.top_left_ol)))

                // Does not have a .fill() because it will be a gradient.


            .show(ui, |ui| {
                self.logging_window.ui(ui, _frame);


            });

        // RIGHT TWO PANELS
        egui::Panel::right("right_panel")
            .default_size(250.0)
            .show_separator_line(false)

            .frame(egui::Frame::new()

            )

                .show(ui, |ui| {


                    // TOP RIGHT WINDOW
                    egui::Frame::new()
                        .outer_margin(COMMON_OUTER_MARGIN)
                        .inner_margin(COMMON_INNER_MARGIN + 20.0)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .stroke(make_stroke(COMMON_STROKE_WIDTH,self.theme.top_right_ol))
                        .fill(Color32::from_hex(self.theme.top_right_fill).unwrap())
                        .show(ui, |ui| {
                            ui.set_max_height(self.y / 3.0);


                            self.spotify_window.ui(ui, _frame);

                        });
                    // ui.separator();
                    // BOTTOM RIGHT WINDOW
                    egui::Frame::new()
                        .outer_margin(COMMON_OUTER_MARGIN)
                        .inner_margin(COMMON_INNER_MARGIN)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .stroke(make_stroke(COMMON_STROKE_WIDTH,self.theme.bottom_right_ol))
                        .fill(Color32::from_hex(self.theme.bottom_right_fill).unwrap())
                        .show(ui, |ui| {
                            // ui.set_max_height(self.y / 1.9);
                            self.proxmox_window.ui(ui, _frame);
                            // ui.set_max_width(1080.0 / 3.0);
                            ui.take_available_space();

                        });

                });

        // MIDDLE TWO PANELS
        egui::CentralPanel::no_frame()


            .frame(egui::Frame::new()
            )

                .show(ui, |ui| {

                    // TOP MIDDLE WINDOW
                    egui::Frame::new()
                        .outer_margin(COMMON_OUTER_MARGIN)
                        .inner_margin(COMMON_INNER_MARGIN + 20.0)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .fill(Color32::from_hex(self.theme.top_mid_fill).unwrap())
                        .stroke(make_stroke(COMMON_STROKE_WIDTH,self.theme.top_mid_ol))
                        .show(ui, |ui| {
                            ui.set_max_height(self.y / 3.0);
                            self.xkcd_window.ui(ui, _frame);
                        });
                    // BOTTOM MIDDLE WINDOW
                    egui::Frame::new()
                        .outer_margin(COMMON_OUTER_MARGIN)
                        .inner_margin(COMMON_INNER_MARGIN + 20.0)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .fill(Color32::from_hex(self.theme.bottom_mid_fill).unwrap())
                        .stroke(make_stroke(COMMON_STROKE_WIDTH,self.theme.bottom_mid_ol))
                        .show(ui, |ui| {
                            self.nasa_window.ui(ui, _frame);
                            ui.take_available_height();
                        });
            });
    }
}


// TEXT STYLING:
pub fn make_stroke(width : f32, hex : &str) -> Stroke {
    Stroke::new(width, Color32::from_hex(hex).expect("HEX CODE ERROR"))
}


pub fn gradient(ui : &mut egui::Ui, top: Color32,bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    let rect = ui.max_rect();

    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);

    mesh.add_triangle(0,1,2);
    mesh.add_triangle(1,3,2);
    let painter = ui.painter().with_clip_rect(rect);

    painter.add(egui::Shape::mesh(mesh));
}