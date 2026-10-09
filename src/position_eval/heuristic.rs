use crate::{
    game_state::position::Position,
    position_eval::{evaluator::Score, features},
};

fn partial_heuristic(position: Position) -> Score {
    let material_score = features::material(position);
    let inactive_pieces_score = features::enemy_inactive_pieces(position);
    let placement_score = features::pieces_placement(position);
    let advancement_score = features::advancement(position);
    material_score + inactive_pieces_score + placement_score + advancement_score
}

pub fn heuristic(position: Position) -> Score {
    if position.is_lost() {
        Score::MIN
    } else if position.flip_turn().is_lost() {
        Score::MAX
    } else {
        partial_heuristic(position) - partial_heuristic(position.flip_turn())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::{bitboard::Bitboard, player_color::PlayerColor, square::Square};

    #[test]
    fn test_heuristic_symmetric_position() {
        assert_eq!(heuristic(Position::default()), 0.0);
    }

    #[test]
    fn test_heuristic_lost_position() {
        let mover_trapped = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(1)),
            light: Bitboard::from(Square(4))
                | Bitboard::from(Square(5))
                | Bitboard::from(Square(8))
                | Bitboard::from(Square(10)),
            kings: Bitboard::default(),
        };
        assert_eq!(heuristic(mover_trapped), Score::MIN);
    }

    #[test]
    fn test_heuristic_opponent_lost_position() {
        let opponent_trapped = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(0))
                | Bitboard::from(Square(21))
                | Bitboard::from(Square(22))
                | Bitboard::from(Square(17))
                | Bitboard::from(Square(19)),
            light: Bitboard::from(Square(26)),
            kings: Bitboard::default(),
        };
        assert_eq!(heuristic(opponent_trapped), Score::MAX);
    }

    #[test]
    fn test_heuristic_favors_material() {
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(9)) | Bitboard::from(Square(25)),
            light: Bitboard::from(Square(10)),
            kings: Bitboard::default(),
        };
        assert!(heuristic(position) > 0.0);
    }
}
