use bober_core::game_state::player_color::PlayerColor;
use iced::{
    Color, Element,
    Length::Fill,
    Padding, Theme,
    widget::{button, canvas, column, container, radio, row, text, text_input},
};

use crate::{
    app_state::{AppMessage, AppState},
    board::Board,
};

const BOARD_BACKGROUND: Color = Color::from_rgb8(0x2B, 0x36, 0x23);

pub fn app_view(state: &AppState) -> Element<'_, AppMessage> {
    row![
        container(board_view(state))
            .width(Fill)
            .height(Fill)
            .padding(Padding::from([20, 0]))
            .style(|_theme: &Theme| container::Style {
                background: Some(BOARD_BACKGROUND.into()),
                ..Default::default()
            }),
        container(controls_view(state)).width(250),
    ]
    .into()
}

fn board_view(state: &AppState) -> Element<'_, AppMessage> {
    canvas(Board {
        game: &state.game,
        selected: state.selected,
        is_flipped: state.user_color.is_dark(),
        status: state.game.status(),
    })
    .width(Fill)
    .height(Fill)
    .into()
}

fn controls_view(state: &AppState) -> Element<'_, AppMessage> {
    let is_enabled = !state.is_ui_locked;
    container(
        column![
            text!["Controls"].size(24),
            column![
                text!["Depth:"],
                text_input("Depth...", &state.raw_depth)
                    .on_input_maybe(
                        is_enabled.then_some(|i: String| {
                            AppMessage::ChangeDepth { new_raw_depth: i }
                        })
                    )
                    .on_submit_maybe(is_enabled.then_some(AppMessage::SubmitDepth))
            ]
            .spacing(4),
            column![
                text!["Playing as:"],
                row![
                    radio("Black", PlayerColor::Dark, Some(state.user_color), |c| {
                        AppMessage::ChangeUserColor { new_user_color: c }
                    })
                    .style(radio_style(is_enabled)),
                    radio("White", PlayerColor::Light, Some(state.user_color), |c| {
                        AppMessage::ChangeUserColor { new_user_color: c }
                    })
                    .style(radio_style(is_enabled)),
                ]
                .spacing(16)
            ]
            .spacing(4),
            button("Reset position")
                .on_press_maybe(is_enabled.then_some(AppMessage::ResetPosition))
        ]
        .spacing(16),
    )
    .width(Fill)
    .height(Fill)
    .padding(Padding::from([10, 20]))
    .style(|theme: &Theme| container::Style {
        background: Some(theme.palette().primary.into()),
        text_color: Some(Color::WHITE),
        ..Default::default()
    })
    .into()
}

fn radio_style(is_enabled: bool) -> impl Fn(&Theme, radio::Status) -> radio::Style {
    move |theme, status| {
        let style = radio::default(theme, status);
        if is_enabled {
            return style;
        }
        radio::Style {
            dot_color: style.dot_color.scale_alpha(0.4),
            background: Color::TRANSPARENT.into(),
            border_color: style.border_color.scale_alpha(0.4),
            text_color: Some(Color::WHITE.scale_alpha(0.4)),
            ..style
        }
    }
}
