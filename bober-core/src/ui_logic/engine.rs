use crate::{
    game_state::{game_move::GameMove, position::Position},
    position_eval::{
        evaluator::CachedEvaluator, heuristic::heuristic, negamax::negamax_eval_par_factory,
        score::Score,
    },
};

pub const DEFAULT_DEPTH: u8 = 12;
pub const MAX_DEPTH: u8 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    InvalidDepth,
}

#[derive(Debug, Clone)]
pub struct Engine {
    depth: u8,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(DEFAULT_DEPTH)
    }
}

impl Engine {
    #[inline]
    pub fn new(depth: u8) -> Self {
        debug_assert!(depth <= MAX_DEPTH, "engine: exceeded max depth");
        Self { depth }
    }

    #[inline]
    pub fn depth(&self) -> u8 {
        self.depth
    }

    #[inline]
    pub fn set_depth(&mut self, new_depth: u8) -> Result<(), EngineError> {
        if new_depth <= MAX_DEPTH {
            self.depth = new_depth;
            Ok(())
        } else {
            Err(EngineError::InvalidDepth)
        }
    }

    #[inline]
    pub fn set_exceeding_depth(&mut self, new_depth: u8) {
        self.depth = new_depth;
    }

    pub fn evaluate(&self, position: Position) -> Score {
        negamax_eval_par_factory(|| CachedEvaluator::new(heuristic), position, self.depth)
    }

    pub fn analyse_moves(&self, position: Position) -> Vec<(GameMove, Score)> {
        let mut moves_with_eval = vec![];
        position.visit_moves(&mut |game_move| {
            let move_eval = -negamax_eval_par_factory(
                || CachedEvaluator::new(heuristic),
                game_move.resulting_position(position),
                self.depth,
            );
            moves_with_eval.push((game_move, move_eval));
        });
        moves_with_eval
    }

    pub fn best_move(&self, position: Position) -> Option<(GameMove, Score)> {
        let mut answer = None;
        position.visit_moves(&mut |game_move| {
            let move_eval = -negamax_eval_par_factory(
                || CachedEvaluator::new(heuristic),
                game_move.resulting_position(position),
                self.depth,
            );
            if let Some((_, best_eval)) = answer {
                if move_eval > best_eval {
                    answer = Some((game_move, move_eval))
                }
            } else {
                answer = Some((game_move, move_eval))
            }
        });
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::bitboard::Bitboard;
    use crate::game_state::packed_path::PackedPath;
    use crate::game_state::player_color::PlayerColor;
    use crate::game_state::square::Square;
    use crate::position_eval::heuristic::heuristic;
    use crate::position_eval::score::MAX_SCORE;

    #[test]
    fn test_best_move_matches_analyse_moves() {
        let engine = Engine::new(3);
        let position = Position::default();
        let analysed = engine.analyse_moves(position);
        let best = engine.best_move(position);
        let max_score = analysed.iter().map(|(_, score)| *score).max();
        assert_eq!(best.map(|(_, score)| score), max_score);
        if let Some((best_move, best_score)) = best {
            assert!(
                analysed
                    .iter()
                    .any(|(game_move, score)| game_move == &best_move && score == &best_score)
            );
            let first_max = analysed
                .iter()
                .find(|(_, score)| *score == best_score)
                .map(|(game_move, _)| game_move)
                .unwrap();
            assert_eq!(&best_move, first_max);
        }
    }

    #[test]
    fn test_best_move_deterministic() {
        let position = Position::default();
        assert_eq!(
            Engine::new(3).best_move(position),
            Engine::new(3).best_move(position)
        );
    }

    #[test]
    fn test_best_move_finds_winning_capture() {
        let engine = Engine::new(1);
        let position = Position {
            turn: PlayerColor::Dark,
            dark: Bitboard::from(Square(8)),
            light: Bitboard::from(Square(12)),
            kings: Default::default(),
        };
        assert_eq!(
            engine.best_move(position),
            Some((
                GameMove::new(Square(8), PackedPath::default().push(Square(17))),
                MAX_SCORE
            ))
        );
    }

    #[test]
    fn test_lost_position_returns_none() {
        let engine = Engine::new(3);
        let position = Position {
            turn: PlayerColor::Light,
            dark: Bitboard::from(Square(1)),
            light: Default::default(),
            kings: Default::default(),
        };
        assert_eq!(engine.best_move(position), None);
    }

    #[test]
    fn test_depth_zero_is_static_greedy() {
        let engine = Engine::new(0);
        let position = Position::default();
        let mut expected = None;
        position.visit_moves(&mut |game_move| {
            let eval = -heuristic(game_move.resulting_position(position));
            if expected.map_or(true, |(_, best)| eval > best) {
                expected = Some((game_move, eval));
            }
        });
        assert_eq!(engine.best_move(position), expected);
    }

    #[test]
    fn test_evaluate_matches_shallower_best_move_score() {
        let engine = Engine::new(3);
        let position = Position::default();
        let shallower = Engine::new(2);
        assert_eq!(
            engine.evaluate(position),
            shallower.best_move(position).unwrap().1
        );
    }

    #[test]
    fn test_set_depth_rejects_exceeding_cap() {
        let mut engine = Engine::new(3);
        assert_eq!(engine.set_depth(21), Err(EngineError::InvalidDepth));
        assert_eq!(engine.set_depth(MAX_DEPTH), Ok(()));
        assert_eq!(engine.depth(), MAX_DEPTH);
    }

    #[test]
    fn test_set_exceeding_depth_bypasses_cap() {
        let mut engine = Engine::new(3);
        engine.set_exceeding_depth(25);
        assert_eq!(engine.depth(), 25);
        engine.set_exceeding_depth(2);
        let _ = engine.evaluate(Position::default());
    }

    #[test]
    #[should_panic]
    fn test_new_exceeding_depth() {
        let _engine = Engine::new(21);
    }

    #[test]
    fn test_search_consistency_playouts() {
        let engine = Engine::new(3);
        let mut plies = 0;
        'play: for game in 0..6 {
            let mut position = Position::default();
            for _ in 0..25 {
                plies += 1;
                if position.is_lost() {
                    assert_eq!(engine.best_move(position), None);
                    continue 'play;
                }
                let analysed = engine.analyse_moves(position);
                let best = engine.best_move(position);
                let max_score = analysed.iter().map(|(_, score)| *score).max();
                assert_eq!(best.map(|(_, score)| score), max_score);
                if let Some((best_move, best_score)) = best {
                    assert!(
                        analysed
                            .iter()
                            .any(|(game_move, score)| game_move == &best_move
                                && score == &best_score)
                    );
                    let first_max = analysed
                        .iter()
                        .find(|(_, score)| *score == best_score)
                        .map(|(game_move, _)| game_move)
                        .unwrap();
                    assert_eq!(&best_move, first_max);
                }
                let moves = position.collect_moves();
                let pick = (plies + game) % moves.len();
                position = moves[pick].resulting_position(position);
                position = position.flip_turn();
            }
        }
    }
}
