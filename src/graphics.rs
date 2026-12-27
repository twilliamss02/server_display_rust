pub mod xkcd;
pub mod logging;
pub mod nasa;
pub mod proxmox;
mod spotify;

use std::sync::Arc;

use egui;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontInsert, InsertFontFamily, RichText, Stroke, Vec2};

use crate::graphics::logging::LoggingWindow;
use crate::graphics::nasa::NasaWindow;
use crate::graphics::proxmox::ProxmoxWindow;
use crate::graphics::spotify::SpotifyWindow;
use crate::graphics::xkcd::XkcdWindow;

pub enum Window {

}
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




}


const DARK_THEME: ThemeStructure = ThemeStructure {
    bg_primary : "#4A4646",
    bg_secondary : "#252829",
    top_left_ol : "#CCCCCC",
    top_mid_ol: "#CCCCCC",
    top_right_ol: "#CCCCCC",
    bottom_mid_ol: "#CCCCCC",
    bottom_right_ol: "#CCCCCC",
    top_right_fill: "#AAAAAA",
    top_mid_fill: "#195761",
    bottom_right_fill: "#6B4512",
    bottom_mid_fill: "#3B206B",
    logging_top_fill : "#002966",
    logging_bottom_fill : "#000E24",
    main_title : "#003D99",
    title : "#FFFFFF",
    heading : "#FFFFFF",
    text : "#FFFFFF",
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
};
pub struct Application {
    theme : &'static ThemeStructure,
    pub fonts : FontDefinitions,
    pub x : f32,
    pub y : f32,
    xkcd_window: XkcdWindow,
    logging_window: LoggingWindow,
    nasa_window: NasaWindow,
    proxmox_window: ProxmoxWindow,
    spotify_window: SpotifyWindow,
}


impl Application {
    pub fn new(cc: &eframe::CreationContext) -> Self {

        //MESSY FONT HANDLINGS
        let mut fonts = FontDefinitions::default();
        // fonts.font_data.insert(
        //     "app_bold".to_owned(),
        //     Arc::from(FontData::from_static(include_bytes!("../assets/jb_reg.ttf"))));
        //
        // fonts.families.insert(
        //     FontFamily::Name(Arc::from("jb_bold")),
        //     vec!["app_bold"]);

        // egui_extras::install_image_loaders(&cc.egui_ctx);

        let theme = &DARK_ARCTIC_THEME;
        Application {
            theme : theme,
            fonts: fonts,
            xkcd_window: XkcdWindow::new(theme),
            logging_window : LoggingWindow::new(theme),
            nasa_window : NasaWindow::new(theme),
            proxmox_window : ProxmoxWindow::new(theme),
            spotify_window : SpotifyWindow::new(theme),
            x : 0.0,
            y : 0.0,

        }
    }

}


impl eframe::App for Application {
    fn logic(&mut self, ctx: &egui::Context, _frame : &mut eframe::Frame) {
        ctx.plugin_or_default::<egui_async::EguiAsyncPlugin>();
    }
    fn ui(&mut self, ui : &mut egui::Ui, _frame: &mut eframe::Frame) {
        let window_size = ui.ctx().viewport_rect();
        gradient(ui, Color32::from_hex(self.theme.bg_primary).unwrap(), Color32::from_hex(self.theme.bg_secondary).unwrap());






        self.x = window_size.max.x - window_size.min.x;
        self.y = window_size.max.y - window_size.min.y;


        // TOP PANEL (Title)
        egui::Panel::top("title")
            .show_separator_line(false)
            .show(ui, |ui| {


            egui::MenuBar::new().ui(ui, |ui| {
                ui.monospace(RichText::new("seRveR display v2").size(24.0).color(Color32::from_hex(self.theme.main_title).unwrap()).italics());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {

                    if ui.button(RichText::new("X").size(24.0).color(Color32::LIGHT_RED)).clicked() {

                        // ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close)
                    }
                })
            });
            // ui.add_space(10.0);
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
                // egui::Frame::new()
                    // .outer_margin(COMMON_OUTER_MARGIN)
                    // .inner_margin(COMMON_INNER_MARGIN)
                    // // .corner_radius(COMMON_CORNER_RADIUS)
                    // .show(ui, |ui| {
                    //     // gradient(ui, Color32::from_hex(self.theme.logging_top_fill).unwrap(), Color32::from_hex(self.theme.logging_bottom_fill).unwrap());
                    //
                    //     self.logging_window.ui(ui, _frame);
                    //
                    //
                    // });
                // ui.allocate_space(ui.available_size());

            });

        // RIGHT TWO PANELS
        egui::Panel::right("right_panel")
            .show_separator_line(false)

            .frame(egui::Frame::new()
                // .inner_margin(COMMON_INNER_MARGIN)
                // .corner_radius(COMMON_CORNER_RADIUS)
            )

                .show(ui, |ui| {
                    // ui.set_max_width(1000.0);


                    // TOP RIGHT WINDOW
                    egui::Frame::new()
                        .outer_margin(COMMON_OUTER_MARGIN)
                        .inner_margin(COMMON_INNER_MARGIN + 20.0)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .stroke(make_stroke(COMMON_STROKE_WIDTH,self.theme.top_right_ol))
                        .fill(Color32::from_hex(self.theme.top_right_fill).unwrap())

                        .show(ui, |ui| {
                            ui.set_max_height(self.y / 2.5  );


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
        egui::CentralPanel::default()


            .frame(egui::Frame::new()
                // .inner_margin(COMMON_INNER_MARGIN)
                // .outer_margin(COMMON_OUTER_MARGIN)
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
                            // ui.take_available_width();
                            //
                            ui.set_max_height(self.y / 2.5  );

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

                            // ui.take_available_width();

                            self.nasa_window.ui(ui, _frame);
                            ui.take_available_space();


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
    // let (rect, _response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ui.available_height()), egui::Sense::hover());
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