use iced;
use iced::Theme;
use iced::widget::{ProgressBar};
use iced_core::*;
use crate::api_requests;


const MAIN_FONT : iced::font::Font = iced::font::Font {
    family : iced::font::Family::Monospace,
    weight : iced::font::Weight::Bold,
    stretch : iced::font::Stretch::Normal,
    style : iced::font::Style::Normal,
};
enum Message {
    Initializing,
    Online,
    Updating,
}

struct SpotifyWindow {
    track_progress_bar : ProgressBar<'static>,
    track_image :  Image,
    track_name : iced::widget::Text<'static>
}

struct MainWindow {

}


impl SpotifyWindow {

    fn new(data : api_requests::SpotifyRequest) -> Self {
        Self {
            track_progress_bar : ProgressBar::new(1.0..=1.0,0.0)

        }
    }
}