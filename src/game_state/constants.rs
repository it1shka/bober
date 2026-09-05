use crate::game_state::{bitboard::Bitboard, player_color::PlayerColor};

pub const BOARD_HEIGHT: usize = 8;
pub const BOARD_WIDTH: usize = BOARD_HEIGHT / 2;
pub const SQUARE_COUNT: usize = BOARD_HEIGHT * BOARD_HEIGHT / 2;

pub const BITBOARD_INIT_DARK: Bitboard = 0b0000_0000_0000_0000_0000_1111_1111_1111;
pub const BITBOARD_INIT_LIGHT: Bitboard = 0b1111_1111_1111_0000_0000_0000_0000_0000;
pub const BITBOARD_EMPTY: Bitboard = 0b0000_0000_0000_0000_0000_0000_0000_0000;

pub const PLAYER_DARK: PlayerColor = true;
pub const PLAYER_LIGHT: PlayerColor = false;
