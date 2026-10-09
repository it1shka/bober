use crate::{
    game_state::position::Position,
    position_eval::evaluator::{Evaluator, Score},
};

pub fn negamax<E: Evaluator>(
    evaluator: &mut E,
    position: Position,
    depth: u8,
    mut alpha: Score,
    beta: Score,
) -> Score {
    if depth == 0 {
        return evaluator.evaluate(position);
    }
    let mut best = Score::MIN;
    let mut stop = false;
    position.visit_moves(&mut |game_move| {
        if stop {
            return;
        }
        let next_eval = -negamax(
            evaluator,
            game_move.resulting_position(position),
            depth - 1,
            -beta,
            -alpha,
        );
        best = best.max(next_eval);
        alpha = alpha.max(best);
        if alpha >= beta {
            stop = true;
        }
    });
    best
}

pub fn negamax_eval<E: Evaluator>(evaluator: &mut E, position: Position, depth: u8) -> Score {
    negamax(evaluator, position, depth, Score::MIN, Score::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::{bitboard::Bitboard, player_color::PlayerColor, square::Square};
    use crate::position_eval::evaluator::CachedEvaluator;
    use crate::position_eval::heuristic::heuristic;

    struct ConstantEvaluator(Score);

    impl Evaluator for ConstantEvaluator {
        fn evaluate(&mut self, _position: Position) -> Score {
            self.0
        }
    }

    #[test]
    fn test_negamax_depth_zero_returns_evaluation() {
        let mut evaluator = ConstantEvaluator(3.0);
        assert_eq!(
            negamax(
                &mut evaluator,
                Position::default(),
                0,
                Score::MIN,
                Score::MAX
            ),
            3.0
        );
    }

    #[test]
    fn test_negamax_finds_winning_capture() {
        let mut evaluator = CachedEvaluator::new(heuristic);
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(8)),
            light: Bitboard::from(Square(12)),
            kings: Bitboard::default(),
        };
        assert_eq!(
            negamax(&mut evaluator, position, 1, Score::MIN, Score::MAX),
            Score::MAX
        );
    }

    #[test]
    fn test_negamax_lost_position() {
        let mut evaluator = CachedEvaluator::new(heuristic);
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(1)),
            light: Bitboard::from(Square(4))
                | Bitboard::from(Square(5))
                | Bitboard::from(Square(8))
                | Bitboard::from(Square(10)),
            kings: Bitboard::default(),
        };
        assert_eq!(
            negamax(&mut evaluator, position, 1, Score::MIN, Score::MAX),
            Score::MIN
        );
    }

    #[test]
    fn test_negamax_opponent_lost_position() {
        let mut evaluator = CachedEvaluator::new(heuristic);
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(0))
                | Bitboard::from(Square(21))
                | Bitboard::from(Square(22))
                | Bitboard::from(Square(17))
                | Bitboard::from(Square(19)),
            light: Bitboard::from(Square(26)),
            kings: Bitboard::default(),
        };
        assert_eq!(
            negamax(&mut evaluator, position, 1, Score::MIN, Score::MAX),
            Score::MAX
        );
    }

    #[test]
    fn test_negamax_eval_matches_full_window() {
        let mut evaluator = CachedEvaluator::new(heuristic);
        let through_wrapper = negamax_eval(&mut evaluator, Position::default(), 3);
        let through_raw = negamax(
            &mut evaluator,
            Position::default(),
            3,
            Score::MIN,
            Score::MAX,
        );
        assert_eq!(through_wrapper, through_raw);
    }
}
