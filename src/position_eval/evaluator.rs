use rapidhash::RapidHashMap;

use crate::game_state::position::Position;

pub type Score = f32;

pub trait Evaluator {
    fn evaluate(&mut self, position: Position) -> Score;
}

pub struct CachedEvaluator<F: Fn(Position) -> Score> {
    eval_fn: F,
    cache: RapidHashMap<Position, Score>,
}

impl<F: Fn(Position) -> Score> CachedEvaluator<F> {
    pub fn new(eval_fn: F) -> Self {
        Self {
            eval_fn,
            cache: RapidHashMap::default(),
        }
    }

    #[inline]
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }
}

impl<F: Fn(Position) -> Score> Evaluator for CachedEvaluator<F> {
    fn evaluate(&mut self, position: Position) -> Score {
        *self
            .cache
            .entry(position)
            .or_insert_with(|| (self.eval_fn)(position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cached_evaluator() {
        let mut evaluator = CachedEvaluator::new(|_position| 0.0);
        let result_a = evaluator.evaluate(Position::default());
        let result_b = evaluator.evaluate(Position::default());
        assert_eq!(evaluator.cache_size(), 1);
        assert_eq!(result_a, 0.0);
        assert_eq!(result_b, 0.0);
    }
}
