use crate::{
    game_state::{game_move::GameMove, position::Position},
    position_eval::{
        evaluator::{Evaluator, SharedCachedEvaluator},
        heuristic::heuristic,
        negamax::negamax_eval_par_shared,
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
pub struct Engine<E: Evaluator + Sync> {
    depth: u8,
    evaluator: E,
}

pub type DefaultEngineEvaluator = SharedCachedEvaluator<fn(Position) -> Score>;

impl Default for Engine<DefaultEngineEvaluator> {
    fn default() -> Self {
        let evaluator = SharedCachedEvaluator::new(heuristic as _);
        Self::new(DEFAULT_DEPTH, evaluator)
    }
}

impl<E: Evaluator + Sync> Engine<E> {
    #[inline]
    pub fn new(depth: u8, evaluator: E) -> Self {
        Self { depth, evaluator }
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
    pub fn set_depth_unchecked(&mut self, new_depth: u8) {
        self.depth = new_depth;
    }

    pub fn evaluate(&self, position: Position) -> Score {
        negamax_eval_par_shared(&self.evaluator, position, self.depth)
    }

    pub fn analyse_moves(&self, position: Position) -> Vec<(GameMove, Score)> {
        let mut moves_with_eval = vec![];
        position.visit_moves(&mut |game_move| {
            let move_eval = -negamax_eval_par_shared(
                &self.evaluator,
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
            let move_eval = -negamax_eval_par_shared(
                &self.evaluator,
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
