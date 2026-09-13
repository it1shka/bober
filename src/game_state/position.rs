use std::fmt;

use crate::game_state::{
    bitboard::Bitboard,
    player_color::PlayerColor,
    square::{Square, SquareOffset},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub turn: PlayerColor,
    pub dark: Bitboard,
    pub light: Bitboard,
    pub kings: Bitboard,
}

impl Default for Position {
    fn default() -> Self {
        Self {
            turn: PlayerColor::DARK,
            dark: Bitboard::INIT_DARK,
            light: Bitboard::INIT_LIGHT,
            kings: Bitboard::default(),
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
        for row in 0..Bitboard::HEIGHT {
            for col in 0..Bitboard::WIDTH {
                let offset = (Bitboard::HEIGHT - row - 1) * Bitboard::WIDTH + col;
                let square = Square(offset as SquareOffset);
                let symbol = if self.dark.is_occupied(square) {
                    if self.kings.is_occupied(square) {
                        SYMBOL_DARK_KING
                    } else {
                        SYMBOL_DARK_MAN
                    }
                } else if self.light.is_occupied(square) {
                    if self.kings.is_occupied(square) {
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
