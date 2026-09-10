use std::fmt;

use crate::game_state::{
    bitboard::Bitboard,
    constants::{BOARD_HEIGHT, BOARD_WIDTH},
    player_color::PlayerColor,
};

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub turn: PlayerColor,
    pub dark: Bitboard,
    pub light: Bitboard,
    pub kings: Bitboard,
}

impl Position {
    pub const fn initial() -> Self {
        Self {
            turn: PlayerColor::DARK,
            dark: Bitboard::INIT_DARK,
            light: Bitboard::INIT_LIGHT,
            kings: Bitboard::EMPTY,
        }
    }
}

const SYMBOL_WHITE: char = '-';
const SYMBOL_EMPTY: char = '*';
const SYMBOL_DARK_MAN: char = 'm';
const SYMBOL_DARK_KING: char = 'k';
const SYMBOL_LIGHT_MAN: char = 'M';
const SYMBOL_LIGHT_KING: char = 'K';

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..BOARD_HEIGHT {
            for col in 0..BOARD_WIDTH {
                let offset = (BOARD_HEIGHT - row - 1) * BOARD_WIDTH + col;
                let symbol = if self.dark.is_occupied(offset) {
                    if self.kings.is_occupied(offset) {
                        SYMBOL_DARK_KING
                    } else {
                        SYMBOL_DARK_MAN
                    }
                } else if self.light.is_occupied(offset) {
                    if self.kings.is_occupied(offset) {
                        SYMBOL_LIGHT_KING
                    } else {
                        SYMBOL_LIGHT_MAN
                    }
                } else {
                    SYMBOL_EMPTY
                };
                if row % 2 == 0 {
                    write!(f, "{}{}", SYMBOL_WHITE, symbol)?;
                } else {
                    write!(f, "{}{}", symbol, SYMBOL_WHITE)?;
                }
            }
            writeln!(f)?;
        }
        write!(f, "To move: {}", self.turn)?;
        Ok(())
    }
}
