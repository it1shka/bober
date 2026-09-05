use crate::game_state::{
    bitboard::{Bitboard, is_occupied},
    constants::{
        BITBOARD_EMPTY, BITBOARD_INIT_DARK, BITBOARD_INIT_LIGHT, BOARD_HEIGHT, BOARD_WIDTH,
        PLAYER_DARK,
    },
    player_color::{PlayerColor, color_to_string},
};

use std::fmt;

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
            turn: PLAYER_DARK,
            dark: BITBOARD_INIT_DARK,
            light: BITBOARD_INIT_LIGHT,
            kings: BITBOARD_EMPTY,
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
                let symbol = if is_occupied(self.dark, offset) {
                    if is_occupied(self.kings, offset) {
                        SYMBOL_DARK_KING
                    } else {
                        SYMBOL_DARK_MAN
                    }
                } else if is_occupied(self.light, offset) {
                    if is_occupied(self.kings, offset) {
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
            write!(f, "\n")?;
        }
        write!(f, "To move: {}", color_to_string(self.turn))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_position_fmt() {
        let result = Position::initial().to_string();
        let expected = indoc! {"
            -M-M-M-M
            M-M-M-M-
            -M-M-M-M
            *-*-*-*-
            -*-*-*-*
            m-m-m-m-
            -m-m-m-m
            m-m-m-m-
            To move: dark"};
        assert_eq!(result, expected);
    }
}
