use parking_lot::Mutex;
use std::cell::RefCell;

use rapidhash::RapidHashMap;

use crate::{game_state::position::Position, position_eval::score::Score};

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
    use crate::game_state::{bitboard::Bitboard, player_color::PlayerColor, square::Square};

    #[test]
    fn test_cached_evaluator() {
        let evaluator = CachedEvaluator::new(|_position| 0);
        let result_a = evaluator.evaluate(Position::default());
        let result_b = evaluator.evaluate(Position::default());
        assert_eq!(evaluator.cache_size(), 1);
        assert_eq!(result_a, 0);
        assert_eq!(result_b, 0);
    }

    #[test]
    fn test_shared_cached_evaluator() {
        let evaluator = SharedCachedEvaluator::new(|_position| 0);
        let result_a = evaluator.evaluate(Position::default());
        let result_b = evaluator.evaluate(Position::default());
        assert_eq!(evaluator.cache_size(), 1);
        assert_eq!(result_a, 0);
        assert_eq!(result_b, 0);
    }

    #[test]
    fn test_shared_cached_evaluator_evaluates_once() {
        let counter = std::cell::Cell::new(0usize);
        let evaluator = SharedCachedEvaluator::new(|_position| {
            counter.set(counter.get() + 1);
            150
        });
        assert_eq!(evaluator.evaluate(Position::default()), 150);
        assert_eq!(evaluator.evaluate(Position::default()), 150);
        assert_eq!(counter.get(), 1);
    }

    #[test]
    fn test_shared_cached_evaluator_is_shared_across_threads() {
        let positions: Vec<Position> = (0..8)
            .map(|offset| Position {
                turn: PlayerColor::Dark,
                dark: Bitboard::from(Square(offset)),
                light: Bitboard::default(),
                kings: Bitboard::default(),
            })
            .collect();
        let evaluator = SharedCachedEvaluator::new(|_position| 250);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let evaluator = &evaluator;
                let positions = &positions;
                scope.spawn(move || {
                    for position in positions {
                        for _ in 0..3 {
                            assert_eq!(evaluator.evaluate(*position), 250);
                        }
                    }
                });
            }
        });
        assert_eq!(evaluator.cache_size(), positions.len());
    }
}
