mod xkcd;
pub mod logging;

use std::sync::Arc;

use egui;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, FontInsert, InsertFontFamily, RichText, Stroke, Vec2};

use crate::graphics::logging::LoggingWindow;
use crate::graphics::xkcd::XkcdWindow;


const COMMON_OUTER_MARGIN : f32 = 10f32;
const COMMON_INNER_MARGIN : f32 = 10f32;
const COMMON_STROKE_WIDTH : f32 = 5f32;
const COMMON_CORNER_RADIUS : f32 = 15f32;
pub struct Application {
    pub fonts : FontDefinitions,
    pub x : f32,
    pub y : f32,
    xkcd: XkcdWindow,
    logging_window: LoggingWindow,
    // nasa : NasaWindow,
    // proxmox : ProxmoxWindow,
    // spotify : SpotifyWindow,
}


impl Application {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        //MESSY FONT HANDLINGS
        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert(
            "app_bold".to_owned(),
            Arc::from(FontData::from_static(include_bytes!("../assets/jb_reg.ttf"))));

        fonts.families.insert(
            FontFamily::Name(Arc::from("jb_bold")),
            vec!["app_bold".to_string()]);

        egui_extras::install_image_loaders(&cc.egui_ctx);
        Application {
            fonts: fonts,
            xkcd: XkcdWindow::new(),
            logging_window : LoggingWindow::new(),
            x : 0.0,
            y : 0.0
        }
    }

}


impl eframe::App for Application {
    fn logic(&mut self, ctx: &egui::Context, _frame : &mut eframe::Frame) {
        ctx.plugin_or_default::<egui_async::EguiAsyncPlugin>();
    }
    fn ui(&mut self, ui : &mut egui::Ui, _frame: &mut eframe::Frame) {
        let window_size = ui.ctx().viewport_rect();
        gradient(ui, Color32::from_hex("#2E2E2D").unwrap(), Color32::from_hex("#8F8F8D").unwrap());






        self.x = window_size.max.x - window_size.min.x;
        self.y = window_size.max.y - window_size.min.y;


        // Top Panel (Title)
        egui::Panel::top("title")
            .show_separator_line(false)
            .show(ui, |ui| {


            egui::MenuBar::new().ui(ui, |ui| {
                ui.monospace(RichText::new("seRveR display v2").size(24.0).color(Color32::LIGHT_GREEN).italics());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {

                    if ui.button(RichText::new("X").size(24.0).color(Color32::LIGHT_RED)).clicked() {
                        let _ = self.xkcd.request_and_update();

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
                .inner_margin(COMMON_INNER_MARGIN)
                .corner_radius(COMMON_CORNER_RADIUS)
                .stroke(make_stroke(COMMON_STROKE_WIDTH, "#AAAAAA"))
                .fill(Color32::BLACK))
            .show(ui, |ui| {
                egui::Frame::new()
                    .corner_radius(COMMON_CORNER_RADIUS)
                    .fill(Color32::BLACK)
                    .show(ui, |ui| {
                        self.logging_window.ui(ui, _frame);


                    });
                ui.allocate_space(ui.available_size());

            });

        // RIGHT TWO PANELS
        egui::Panel::right("right_panel")
            .show_separator_line(false)

            .frame(egui::Frame::new()
                .inner_margin(COMMON_INNER_MARGIN)
                .corner_radius(COMMON_CORNER_RADIUS)

                // .fill(Color32::BLACK)
                )

                .show(ui, |ui| {
                    // ui.set_max_width(1000.0);

                    // TOP RIGHT WINDOW
                    egui::Frame::new()
                        .inner_margin(COMMON_INNER_MARGIN)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .stroke(make_stroke(COMMON_STROKE_WIDTH, "#1B691E"))
                        .fill(Color32::BLUE)

                        .show(ui, |ui| {
                            ui.set_max_height(self.y / 1.9);

                            ui.label("TEEEESTT two");
                            ui.allocate_space(ui.available_size())

                        });
                    // ui.separator();
                    // BOTTOM RIGHT WINDOW
                    egui::Frame::new()
                        .inner_margin(COMMON_INNER_MARGIN)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .stroke(make_stroke(COMMON_STROKE_WIDTH, "#E3A640"))
                        .fill(Color32::PURPLE)
                        .show(ui, |ui| {
                            // ui.set_max_height(self.y / 1.9);

                            ui.label("TESSST");
                            ui.take_available_height();
                            ui.allocate_space(ui.available_size())
                        });

                });

        // MIDDLE TWO PANELS
        egui::CentralPanel::default()

            .frame(egui::Frame::new()
                .inner_margin(COMMON_INNER_MARGIN)
                .corner_radius(COMMON_CORNER_RADIUS))

                .show(ui, |ui| {

                    // TOP MIDDLE WINDOW
                    egui::Frame::new()
                        .outer_margin(COMMON_OUTER_MARGIN)
                        .inner_margin(COMMON_INNER_MARGIN)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .fill(Color32::from_hex("#E5D0AA").expect("HEX CODE ERROR"))
                        .stroke(make_stroke(COMMON_STROKE_WIDTH, "#FFFFFF"))

                        .show(ui, |ui| {
                            ui.take_available_width();

                            ui.set_max_height(self.y / 1.9);

                            self.xkcd.ui(ui, _frame);
                        });
                    // BOTTOM MIDDLE WINDOW
                    egui::Frame::new()
                        .outer_margin(COMMON_OUTER_MARGIN)
                        .inner_margin(COMMON_INNER_MARGIN)
                        .corner_radius(COMMON_CORNER_RADIUS)
                        .fill(Color32::BLACK)
                        .stroke(make_stroke(COMMON_STROKE_WIDTH, "#B05BB0"))

                        .show(ui, |ui| {
                            ui.take_available_width();

                            ui.set_max_height(self.y / 1.9);
                            ui.label("TESSST");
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

    ui.painter().add(egui::Shape::mesh(mesh));

}