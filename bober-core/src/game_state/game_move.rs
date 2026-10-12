use crate::game_state::{packed_path::PackedPath, position::Position, square::Square};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameMove {
    pub start: Square,
    pub history: PackedPath,
}

impl GameMove {
    #[inline]
    pub const fn new(start: Square, history: PackedPath) -> Self {
        debug_assert!(
            start.is_valid(),
            "game move: cannot start from an invalid square"
        );
        debug_assert!(!history.is_empty(), "game move: history must not be empty");
        Self { start, history }
    }

    pub fn resulting_position(self, starting_position: Position) -> Position {
        let mut from = self.start;
        let mut position = starting_position;
        for to in self.history {
            position = position.move_piece(from, to);
            from = to;
        }
        position.flip_turn()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let start = Square(0);
        let history = PackedPath::default().push(Square(4));
        let game_move = GameMove::new(start, history);
        assert_eq!(game_move.start, start);
        assert_eq!(game_move.history, history);
    }

    #[test]
    #[should_panic]
    fn test_new_invalid_square() {
        let _game_move = GameMove::new(Square(-1), PackedPath::default().push(Square(0)));
    }

    #[test]
    #[should_panic]
    fn test_new_invalid_path() {
        let _game_move = GameMove::new(Square(0), PackedPath::default());
    }

    #[test]
    fn test_resulting_position() {
        let (from, to) = (Square(8), Square(12));
        let initial_position = Position::default();
        let game_move = GameMove::new(from, PackedPath::default().push(to));
        let position_after_move = game_move.resulting_position(initial_position);
        assert!(!position_after_move.dark.is_occupied(from));
        assert!(position_after_move.dark.is_occupied(to));
        assert_eq!(position_after_move.turn, initial_position.turn.opposite());
    }
}
