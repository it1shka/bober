use rayon::prelude::*;
use std::sync::atomic::{AtomicI16, Ordering};

use crate::{
    game_state::position::Position,
    position_eval::{
        evaluator::Evaluator,
        score::{MAX_SCORE, MIN_SCORE, Score},
    },
};

pub fn negamax(
    evaluator: &impl Evaluator,
    position: Position,
    depth: u8,
    mut alpha: Score,
    beta: Score,
) -> Score {
    if depth == 0 {
        return evaluator.evaluate(position);
    }
    let mut best = MIN_SCORE;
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

pub fn negamax_eval(evaluator: &impl Evaluator, position: Position, depth: u8) -> Score {
    negamax(evaluator, position, depth, MIN_SCORE, MAX_SCORE)
}

pub fn negamax_eval_par_factory<E: Evaluator>(
    evaluator_factory: impl Fn() -> E + Sync,
    position: Position,
    depth: u8,
) -> Score {
    if depth == 0 {
        return evaluator_factory().evaluate(position);
    }
    let alpha = AtomicI16::new(MIN_SCORE);
    position
        .collect_moves()
        .into_par_iter()
        .map_init(
            || evaluator_factory(),
            |local_evaluator, game_move| {
                let current_alpha = alpha.load(Ordering::Relaxed);
                let value = -negamax(
                    local_evaluator,
                    game_move.resulting_position(position),
                    depth - 1,
                    -MAX_SCORE,
                    -current_alpha,
                );
                if value > current_alpha {
                    alpha.fetch_max(value, Ordering::Relaxed);
                }
                value
            },
        )
        .max()
        .unwrap_or(MIN_SCORE)
}

pub fn negamax_eval_par_shared(
    evaluator: &(impl Evaluator + Sync),
    position: Position,
    depth: u8,
) -> Score {
    if depth == 0 {
        return evaluator.evaluate(position);
    }
    let alpha = AtomicI16::new(MIN_SCORE);
    position
        .collect_moves()
        .into_par_iter()
        .map(|game_move| {
            let current_alpha = alpha.load(Ordering::Relaxed);
            let value = -negamax(
                evaluator,
                game_move.resulting_position(position),
                depth - 1,
                -MAX_SCORE,
                -current_alpha,
            );
            if value > current_alpha {
                alpha.fetch_max(value, Ordering::Relaxed);
            }
            value
        })
        .max()
        .unwrap_or(MIN_SCORE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::{bitboard::Bitboard, player_color::PlayerColor, square::Square};
    use crate::position_eval::evaluator::{CachedEvaluator, SharedCachedEvaluator};
    use crate::position_eval::heuristic::heuristic;

    struct ConstantEvaluator(Score);

    impl Evaluator for ConstantEvaluator {
        fn evaluate(&self, _position: Position) -> Score {
            self.0
        }
    }

    #[test]
    fn test_negamax_depth_zero_returns_evaluation() {
        let evaluator = ConstantEvaluator(300);
        assert_eq!(
            negamax(&evaluator, Position::default(), 0, MIN_SCORE, MAX_SCORE),
            300
        );
    }

    #[test]
    fn test_negamax_finds_winning_capture() {
        let evaluator = CachedEvaluator::new(heuristic);
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(8)),
            light: Bitboard::from(Square(12)),
            kings: Bitboard::default(),
        };
        assert_eq!(
            negamax(&evaluator, position, 1, MIN_SCORE, MAX_SCORE),
            MAX_SCORE
        );
    }

    #[test]
    fn test_negamax_lost_position() {
        let evaluator = CachedEvaluator::new(heuristic);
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
            negamax(&evaluator, position, 1, MIN_SCORE, MAX_SCORE),
            MIN_SCORE
        );
    }

    #[test]
    fn test_negamax_opponent_lost_position() {
        let evaluator = CachedEvaluator::new(heuristic);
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
            negamax(&evaluator, position, 1, MIN_SCORE, MAX_SCORE),
            MAX_SCORE
        );
    }

    #[test]
    fn test_negamax_eval_matches_full_window() {
        let evaluator = CachedEvaluator::new(heuristic);
        let through_wrapper = negamax_eval(&evaluator, Position::default(), 3);
        let through_raw = negamax(&evaluator, Position::default(), 3, MIN_SCORE, MAX_SCORE);
        assert_eq!(through_wrapper, through_raw);
    }

    #[test]
    fn test_negamax_eval_par_factory_matches_sequential() {
        let evaluator = CachedEvaluator::new(heuristic);
        let sequential = negamax_eval(&evaluator, Position::default(), 3);
        let parallel =
            negamax_eval_par_factory(|| CachedEvaluator::new(heuristic), Position::default(), 3);
        assert_eq!(sequential, parallel);
    }

    #[test]
    fn test_negamax_eval_par_shared_matches_sequential() {
        let evaluator = SharedCachedEvaluator::new(heuristic);
        let sequential = negamax_eval(&evaluator, Position::default(), 3);
        let parallel = negamax_eval_par_shared(&evaluator, Position::default(), 3);
        assert_eq!(sequential, parallel);
    }

    #[test]
    fn test_negamax_eval_par_depth_zero() {
        let evaluator = CachedEvaluator::new(heuristic);
        let expected = negamax_eval(&evaluator, Position::default(), 0);
        assert_eq!(
            negamax_eval_par_factory(|| CachedEvaluator::new(heuristic), Position::default(), 0),
            expected
        );
        let shared_evaluator = SharedCachedEvaluator::new(heuristic);
        assert_eq!(
            negamax_eval_par_shared(&shared_evaluator, Position::default(), 0),
            expected
        );
    }

    #[test]
    fn test_negamax_eval_par_lost_position() {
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
            negamax_eval_par_factory(|| CachedEvaluator::new(heuristic), position, 1),
            MIN_SCORE
        );
        let shared_evaluator = SharedCachedEvaluator::new(heuristic);
        assert_eq!(
            negamax_eval_par_shared(&shared_evaluator, position, 1),
            MIN_SCORE
        );
    }
}
