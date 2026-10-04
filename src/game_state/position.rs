use std::fmt;

use crate::game_state::{
    bitboard::Bitboard,
    game_move::GameMove,
    packed_path::PackedPath,
    player_color::PlayerColor,
    square::{OptionSquareExtension, Square, SquareOffset},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub turn: PlayerColor,
    pub dark: Bitboard,
    pub light: Bitboard,
    pub kings: Bitboard,
}

macro_rules! assert_square_validity {
    ($square:expr) => {
        debug_assert!($square.is_valid(), "position: square is invalid");
    };
}

impl Position {
    // public interface

    #[inline]
    pub const fn flip_turn(self) -> Self {
        Self {
            turn: self.turn.opposite(),
            ..self
        }
    }

    pub const fn move_piece(self, from: Square, to: Square) -> Self {
        assert_square_validity!(from);
        assert_square_validity!(to);
        let was_king_before = self.kings.is_occupied(from);
        let goes_to_last_rank = self.turn.last_rank().is_occupied(to);
        let mut next_kings = self
            .kings
            .with(from, false)
            .with(to, was_king_before || goes_to_last_rank);
        let (mut next_dark, mut next_light) = if self.turn.is_dark() {
            (self.dark.with(from, false).with(to, true), self.light)
        } else {
            (self.dark, self.light.with(from, false).with(to, true))
        };
        if let Some(between) = from.between(to) {
            next_kings = next_kings.with(between, false);
            if self.turn.is_dark() {
                next_light = next_light.with(between, false);
            } else {
                next_dark = next_dark.with(between, false);
            }
        }
        Position {
            turn: self.turn,
            dark: next_dark,
            light: next_light,
            kings: next_kings,
        }
    }

    pub fn visit_moves(self, visitor: &mut impl FnMut(GameMove)) {
        let mut jumps_available = false;
        self.visit_jump_moves(None, PackedPath::default(), &mut |game_move| {
            jumps_available = true;
            visitor(game_move);
        });
        if !jumps_available {
            self.visit_silent_moves(visitor);
        }
    }

    pub fn collect_moves(self) -> Vec<GameMove> {
        let mut moves = vec![];
        self.visit_moves(&mut |game_move| {
            moves.push(game_move);
        });
        moves
    }

    // private helper functions

    #[inline]
    const fn moving_pieces(self) -> Bitboard {
        if self.turn.is_dark() {
            self.dark
        } else {
            self.light
        }
    }

    #[inline]
    const fn enemy_pieces(self) -> Bitboard {
        if self.turn.is_dark() {
            self.light
        } else {
            self.dark
        }
    }

    fn get_quiet(self) -> impl Iterator<Item = (Square, Square)> {
        self.moving_pieces().into_iter().flat_map(move |from| {
            self.get_quiet_at(from)
                .into_iter()
                .map(move |to| (from, to))
        })
    }

    fn get_jumps(self) -> impl Iterator<Item = (Square, Square)> {
        self.moving_pieces().into_iter().flat_map(move |from| {
            self.get_jumps_at(from)
                .into_iter()
                .map(move |to| (from, to))
        })
    }

    fn get_quiet_at(self, square: Square) -> Bitboard {
        assert_square_validity!(square);
        let occupied = self.light | self.dark;
        let direction = if self.kings.is_occupied(square) {
            square.top_left().bitboard()
                | square.top_right().bitboard()
                | square.bottom_left().bitboard()
                | square.bottom_right().bitboard()
        } else if self.turn.is_dark() {
            square.top_left().bitboard() | square.top_right().bitboard()
        } else {
            square.bottom_left().bitboard() | square.bottom_right().bitboard()
        };
        direction & !occupied
    }

    fn get_jumps_at(self, square: Square) -> Bitboard {
        assert_square_validity!(square);
        let occupied = self.light | self.dark;
        let enemy = self.enemy_pieces();
        let direction = if self.kings.is_occupied(square) {
            (Bitboard::from((square.top_left().bitboard() & enemy).not_empty())
                & square.top_left_jump().bitboard())
                | (Bitboard::from((square.top_right().bitboard() & enemy).not_empty())
                    & square.top_right_jump().bitboard())
                | (Bitboard::from((square.bottom_left().bitboard() & enemy).not_empty())
                    & square.bottom_left_jump().bitboard())
                | (Bitboard::from((square.bottom_right().bitboard() & enemy).not_empty())
                    & square.bottom_right_jump().bitboard())
        } else if self.turn.is_dark() {
            (Bitboard::from((square.top_left().bitboard() & enemy).not_empty())
                & square.top_left_jump().bitboard())
                | (Bitboard::from((square.top_right().bitboard() & enemy).not_empty())
                    & square.top_right_jump().bitboard())
        } else {
            (Bitboard::from((square.bottom_left().bitboard() & enemy).not_empty())
                & square.bottom_left_jump().bitboard())
                | (Bitboard::from((square.bottom_right().bitboard() & enemy).not_empty())
                    & square.bottom_right_jump().bitboard())
        };
        direction & !occupied
    }

    fn visit_silent_moves(self, visitor: &mut impl FnMut(GameMove)) {
        self.get_quiet()
            .for_each(|(from, to)| visitor(GameMove::new(from, PackedPath::default().push(to))))
    }

    fn visit_jump_moves(
        self,
        start: Option<Square>,
        history: PackedPath,
        visitor: &mut dyn FnMut(GameMove),
    ) {
        let mut looper = |from, to| {
            let start = start.unwrap_or(from);
            assert_square_validity!(start);
            let history = history.push(to);
            if !self.kings.is_occupied(from) && self.turn.last_rank().is_occupied(to) {
                visitor(GameMove::new(start, history));
                return;
            }
            let mut can_jump_further = false;
            self.move_piece(from, to)
                .visit_jump_moves(Some(start), history, &mut |game_move| {
                    can_jump_further = true;
                    visitor(game_move);
                });
            if !can_jump_further {
                visitor(GameMove::new(start, history));
            }
        };
        if let Some(last) = history.last() {
            self.get_jumps_at(last)
                .into_iter()
                .for_each(|to| looper(last, to))
        } else {
            self.get_jumps().for_each(|(from, to)| looper(from, to))
        }
    }
}

impl Default for Position {
    fn default() -> Self {
        Self {
            turn: PlayerColor::Dark,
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
