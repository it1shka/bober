use crate::{
    game_state::{bitboard::Bitboard, position::Position, square::SquareOffset},
    position_eval::evaluator::Score,
};

// Material heuristic

const MAN_WEIGHT: Score = 1.0;
const KING_WEIGHT: Score = 2.0;

pub fn material(position: Position) -> Score {
    let man_score =
        (position.moving_pieces() & !position.kings).occupied_count() as Score * MAN_WEIGHT;
    let king_score =
        (position.moving_pieces() & position.kings).occupied_count() as Score * KING_WEIGHT;

    man_score + king_score
}

// Inactive pieces

const INACTIVE_MAN_WEIGHT: Score = 0.1;
const INACTIVE_KING_WEIGHT: Score = 0.5;

pub fn enemy_inactive_pieces(position: Position) -> Score {
    let opponent_position = position.flip_turn();
    opponent_position
        .moving_pieces()
        .into_iter()
        .filter_map(|square| {
            if opponent_position.has_moves_at(square) {
                None
            } else if opponent_position.kings.is_occupied(square) {
                Some(INACTIVE_KING_WEIGHT)
            } else {
                Some(INACTIVE_MAN_WEIGHT)
            }
        })
        .sum()
}

// Pieces placement

const BACK_RANK_MEN_WEIGHT: Score = 0.20;
const EDGE_MEN_WEIGHT: Score = 0.15;
const CENTER_KING_WEIGHT: Score = 0.25;

const EDGES: Bitboard = Bitboard(0b0000_0001_1000_0001_1000_0001_1000_0000);
const CENTER: Bitboard = Bitboard(0b0000_0000_0110_0110_0110_0110_0000_0000);

pub fn pieces_placement(position: Position) -> Score {
    let men = position.moving_pieces() & !position.kings;
    let kings = position.moving_pieces() & position.kings;
    let home_rank_men_score =
        (position.turn.home_rank() & men).occupied_count() as Score * BACK_RANK_MEN_WEIGHT;
    let edge_men_score = (EDGES & men).occupied_count() as Score * EDGE_MEN_WEIGHT;
    let center_king_score = (CENTER & kings).occupied_count() as Score * CENTER_KING_WEIGHT;
    home_rank_men_score + edge_men_score + center_king_score
}

// Advancement

const ADVANCEMENT_WEIGHT: Score = 0.1;

const DARK_PROMOTION_RANK_IDX: SquareOffset = 7;
const LIGHT_PROMOTION_RANK_IDX: SquareOffset = 0;
const MAX_RANK_DISTANCE: SquareOffset = 7;

pub fn advancement(position: Position) -> Score {
    let promotion_rank_index = if position.turn.is_dark() {
        DARK_PROMOTION_RANK_IDX
    } else {
        LIGHT_PROMOTION_RANK_IDX
    };
    (position.moving_pieces() & !position.kings)
        .into_iter()
        .map(|square| {
            let distance = (square.row() - promotion_rank_index).abs();
            (MAX_RANK_DISTANCE - distance) as Score
        })
        .sum::<f32>()
        * ADVANCEMENT_WEIGHT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::player_color::PlayerColor;
    use crate::game_state::square::Square;

    #[test]
    fn test_material() {
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(9))
                | Bitboard::from(Square(25))
                | Bitboard::from(Square(26)),
            light: Bitboard::from(Square(10)),
            kings: Bitboard::from(Square(26)),
        };
        assert_eq!(material(position), 2.0 * MAN_WEIGHT + KING_WEIGHT);
    }

    #[test]
    fn test_enemy_inactive_pieces() {
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(2))
                | Bitboard::from(Square(3))
                | Bitboard::from(Square(24)),
            light: Bitboard::from(Square(6)) | Bitboard::from(Square(23)),
            kings: Bitboard::default(),
        };
        assert_eq!(enemy_inactive_pieces(position), INACTIVE_MAN_WEIGHT);
    }

    #[test]
    fn test_pieces_placement() {
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(0))
                | Bitboard::from(Square(7))
                | Bitboard::from(Square(17)),
            light: Bitboard::from(Square(9)),
            kings: Bitboard::from(Square(17)),
        };
        assert_eq!(
            pieces_placement(position),
            BACK_RANK_MEN_WEIGHT + EDGE_MEN_WEIGHT + CENTER_KING_WEIGHT
        );
    }

    #[test]
    fn test_advancement() {
        let dark_man = |square: i8| Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(square)),
            light: Bitboard::default(),
            kings: Bitboard::default(),
        };
        let light_man = |square: i8| Position {
            turn: PlayerColor::Light,
            dark: Bitboard::default(),
            light: Bitboard::from(Square(square)),
            kings: Bitboard::default(),
        };
        assert_eq!(advancement(dark_man(25)), 6.0 * ADVANCEMENT_WEIGHT);
        assert_eq!(advancement(dark_man(1)), 0.0);
        assert_eq!(advancement(light_man(9)), 5.0 * ADVANCEMENT_WEIGHT);
        assert_eq!(advancement(light_man(25)), 1.0 * ADVANCEMENT_WEIGHT);
    }
}
