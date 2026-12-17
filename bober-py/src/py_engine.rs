use bober_core::{position_eval::score::Score, ui_logic::engine::Engine};
use pyo3::prelude::*;

use crate::{py_game_move::PyGameMove, py_position::PyPosition};

#[pyclass(name = "Engine", module = "bober_draughts", from_py_object)]
#[derive(Clone)]
pub struct PyEngine(Engine);

#[pymethods]
impl PyEngine {
    #[new]
    pub fn new(depth: u8) -> Self {
        Self(Engine::new(depth))
    }

    #[getter]
    pub fn depth(&self) -> u8 {
        self.0.depth()
    }

    pub fn set_depth(&mut self, new_depth: u8) {
        self.0.set_exceeding_depth(new_depth);
    }

    pub fn evaluate(&self, py: Python<'_>, position: PyPosition) -> Score {
        py.detach(|| self.0.evaluate(position.into()))
    }

    pub fn analyse_moves(&self, py: Python<'_>, position: PyPosition) -> Vec<(PyGameMove, Score)> {
        py.detach(|| {
            self.0
                .analyse_moves(position.into())
                .into_iter()
                .map(|(game_move, score)| (game_move.into(), score))
                .collect()
        })
    }

    pub fn best_move(&self, py: Python<'_>, position: PyPosition) -> Option<(PyGameMove, Score)> {
        py.detach(|| {
            self.0
                .best_move(position.into())
                .map(|(game_move, score)| (game_move.into(), score))
        })
    }
}
