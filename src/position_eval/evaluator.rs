use parking_lot::Mutex;
use std::cell::RefCell;

use rapidhash::RapidHashMap;

use crate::game_state::position::Position;

pub type Score = f32;

pub trait Evaluator {
    fn evaluate(&self, position: Position) -> Score;
}

pub struct CachedEvaluator<F: Fn(Position) -> Score> {
    eval_fn: F,
    cache: RefCell<RapidHashMap<Position, Score>>,
}

impl<F: Fn(Position) -> Score> CachedEvaluator<F> {
    pub fn new(eval_fn: F) -> Self {
        Self {
            eval_fn,
            cache: RefCell::new(RapidHashMap::default()),
        }
    }

    #[inline]
    pub fn cache_size(&self) -> usize {
        self.cache.borrow().len()
    }
}

impl<F: Fn(Position) -> Score> Evaluator for CachedEvaluator<F> {
    fn evaluate(&self, position: Position) -> Score {
        *self
            .cache
            .borrow_mut()
            .entry(position)
            .or_insert_with(|| (self.eval_fn)(position))
    }
}

pub struct SharedCachedEvaluator<F: Fn(Position) -> Score> {
    eval_fn: F,
    shared_cache: Mutex<RapidHashMap<Position, Score>>,
}

impl<F: Fn(Position) -> Score> SharedCachedEvaluator<F> {
    pub fn new(eval_fn: F) -> Self {
        Self {
            eval_fn,
            shared_cache: Mutex::new(RapidHashMap::default()),
        }
    }

    pub fn cache_size(&self) -> usize {
        self.shared_cache.lock().len()
    }
}

impl<F: Fn(Position) -> Score> Evaluator for SharedCachedEvaluator<F> {
    fn evaluate(&self, position: Position) -> Score {
        if let Some(&cached_result) = self.shared_cache.lock().get(&position) {
            return cached_result;
        }
        let fresh_evaluation = (self.eval_fn)(position);
        *self
            .shared_cache
            .lock()
            .entry(position)
            .or_insert(fresh_evaluation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cached_evaluator() {
        let evaluator = CachedEvaluator::new(|_position| 0.0);
        let result_a = evaluator.evaluate(Position::default());
        let result_b = evaluator.evaluate(Position::default());
        assert_eq!(evaluator.cache_size(), 1);
        assert_eq!(result_a, 0.0);
        assert_eq!(result_b, 0.0);
    }
}
