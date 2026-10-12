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
        let goes_to_promotion = self.turn.promotion_rank().is_occupied(to);
        let mut next_kings = self
            .kings
            .with(from, false)
            .with(to, was_king_before || goes_to_promotion);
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

    pub fn collect_moves_at(self, square: Square) -> Vec<GameMove> {
        assert_square_validity!(square);
        let mut moves = vec![];
        self.visit_moves(&mut |game_move| {
            if game_move.start == square {
                moves.push(game_move);
            }
        });
        moves
    }

    #[inline]
    pub const fn moving_pieces(self) -> Bitboard {
        if self.turn.is_dark() {
            self.dark
        } else {
            self.light
        }
    }

    #[inline]
    pub const fn enemy_pieces(self) -> Bitboard {
        if self.turn.is_dark() {
            self.light
        } else {
            self.dark
        }
    }

    pub fn has_moves_at(self, square: Square) -> bool {
        assert_square_validity!(square);
        self.get_quiet_at(square).not_empty() || self.get_jumps_at(square).not_empty()
    }

    pub fn is_lost(self) -> bool {
        for piece_square in self.moving_pieces().into_iter() {
            if self.has_moves_at(piece_square) {
                return false;
            }
        }
        true
    }

    // private helper functions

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
            if !self.kings.is_occupied(from) && self.turn.promotion_rank().is_occupied(to) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flip_turn() {
        let position = Position::default();
        assert_eq!(position.flip_turn().turn, PlayerColor::Light);
        assert_eq!(position.flip_turn().flip_turn(), position);
    }

    #[test]
    fn test_move_piece() {
        let position = Position::default();
        let next = position.move_piece(Square(8), Square(12));
        assert!(!next.dark.is_occupied(Square(8)));
        assert!(next.dark.is_occupied(Square(12)));
        assert_eq!(next.light, position.light);
        assert_eq!(next.turn, position.turn);
    }

    #[test]
    fn test_move_piece_jump() {
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(8)),
            light: Bitboard::from(Square(12)),
            kings: Bitboard::default(),
        };
        let next = position.move_piece(Square(8), Square(17));
        assert!(next.dark.is_occupied(Square(17)));
        assert!(!next.light.is_occupied(Square(12)));
        assert_eq!(next.turn, position.turn);
    }

    #[test]
    fn test_move_piece_promotes_man() {
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(26)),
            light: Bitboard::default(),
            kings: Bitboard::default(),
        };
        let next = position.move_piece(Square(26), Square(30));
        assert!(next.dark.is_occupied(Square(30)));
        assert!(next.kings.is_occupied(Square(30)));
    }

    #[test]
    fn test_visit_moves() {
        let mut visited = 0;
        Position::default().visit_moves(&mut |_game_move| visited += 1);
        assert_eq!(visited, 7);
    }

    #[test]
    fn test_visit_moves_forces_captures() {
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(8)) | Bitboard::from(Square(26)),
            light: Bitboard::from(Square(12)),
            kings: Bitboard::default(),
        };
        let moves = position.collect_moves();
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].start, Square(8));
        assert_eq!(moves[0].history.len(), 1);
    }

    #[test]
    fn test_collect_moves() {
        let moves = Position::default().collect_moves();
        assert_eq!(moves.len(), 7);
        assert!(moves.iter().all(|game_move| game_move.history.len() == 1));
    }

    #[test]
    fn test_default() {
        let position = Position::default();
        assert_eq!(position.turn, PlayerColor::Dark);
        assert_eq!(position.dark, Bitboard::INIT_DARK);
        assert_eq!(position.light, Bitboard::INIT_LIGHT);
        assert_eq!(position.kings, Bitboard::default());
    }

    #[test]
    fn test_display() {
        let test_cases = [
            Position::default(),
            Position {
                turn: PlayerColor::Dark,
                dark: Bitboard::from(Square(0)) | Bitboard::from(Square(4)),
                light: Bitboard::from(Square(9)),
                kings: Bitboard::from(Square(0)) | Bitboard::from(Square(9)),
            },
        ];
        for position in test_cases {
            let board: String = position
                .to_string()
                .lines()
                .take(Bitboard::HEIGHT)
                .collect();
            let count = |symbol: char| board.chars().filter(|&s| s == symbol).count();
            let ones = |bitboard: Bitboard| bitboard.0.count_ones() as usize;
            assert_eq!(
                count(SYMBOL_DARK_MAN),
                ones(position.dark & !position.kings)
            );
            assert_eq!(
                count(SYMBOL_DARK_KING),
                ones(position.dark & position.kings)
            );
            assert_eq!(
                count(SYMBOL_LIGHT_MAN),
                ones(position.light & !position.kings)
            );
            assert_eq!(
                count(SYMBOL_LIGHT_KING),
                ones(position.light & position.kings)
            );
        }
    }

    #[test]
    fn test_moving_pieces() {
        let position = Position::default();
        assert_eq!(position.moving_pieces(), position.dark);
        assert_eq!(position.flip_turn().moving_pieces(), position.light);
    }

    #[test]
    fn test_enemy_pieces() {
        let position = Position::default();
        assert_eq!(position.enemy_pieces(), position.light);
        assert_eq!(position.flip_turn().enemy_pieces(), position.dark);
    }

    #[test]
    fn test_has_moves_at() {
        let position = Position::default();
        assert!(position.has_moves_at(Square(8)));
        let blocked = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(1)),
            light: Bitboard::from(Square(4))
                | Bitboard::from(Square(5))
                | Bitboard::from(Square(8))
                | Bitboard::from(Square(10)),
            kings: Bitboard::default(),
        };
        assert!(!blocked.has_moves_at(Square(1)));
    }

    #[test]
    fn test_is_lost() {
        assert!(!Position::default().is_lost());
        let blocked = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(1)),
            light: Bitboard::from(Square(4))
                | Bitboard::from(Square(5))
                | Bitboard::from(Square(8))
                | Bitboard::from(Square(10)),
            kings: Bitboard::default(),
        };
        assert!(blocked.is_lost());
    }

    #[test]
    fn test_collect_moves_at() {
        let position = Position::default();
        assert_eq!(position.collect_moves_at(Square(8)).len(), 1);
        let moves = position.collect_moves_at(Square(9));
        assert_eq!(moves.len(), 2);
        assert!(moves.iter().all(|game_move| game_move.start == Square(9)));

        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(8)) | Bitboard::from(Square(26)),
            light: Bitboard::from(Square(12)),
            kings: Bitboard::default(),
        };
        assert!(position.collect_moves_at(Square(26)).is_empty());
        assert_eq!(position.collect_moves_at(Square(8)).len(), 1);
    }
}
