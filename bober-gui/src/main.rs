mod app_state;
mod app_view;
mod board;

use std::sync::Arc;

use iced::{
    self, Color, Theme,
    theme::{Custom, Palette},
    window::Settings,
};

use crate::{app_state::AppState, app_view::app_view};

const PRIMARY_COLOR: Color = Color::from_rgb8(0x4F, 0x6B, 0x39);

fn main() -> iced::Result {
    iced::application(AppState::default, AppState::update, app_view)
        .title("Bober: English Draughts 8x8 Engine")
        .theme(Theme::Custom(Arc::new(Custom::new(
            "Bober".to_string(),
            Palette {
                primary: PRIMARY_COLOR,
                ..Palette::LIGHT
            },
        ))))
        .window(Settings {
            fullscreen: true,
            ..Default::default()
        })
        .run()
}
