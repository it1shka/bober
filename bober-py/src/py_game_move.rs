use bober_core::game_state::{
    game_move::GameMove,
    packed_path::PackedPath,
    square::{Square, SquareOffset},
};
use pyo3::prelude::*;

use crate::py_position::PyPosition;

#[pyclass(
    name = "GameMove",
    module = "bober_draughts",
    eq,
    hash,
    frozen,
    from_py_object
)]
#[derive(PartialEq, Hash, Clone)]
pub struct PyGameMove(GameMove);

#[pymethods]
impl PyGameMove {
    #[new]
    pub fn new(start_square: SquareOffset, history: Vec<SquareOffset>) -> Self {
        Self(GameMove {
            start: start_square.into(),
            history: PackedPath::from_iter(history.into_iter().map(Square)),
        })
    }

    #[getter]
    pub fn start_square(&self) -> SquareOffset {
        self.0.start.0
    }

    #[getter]
    pub fn history(&self) -> Vec<SquareOffset> {
        self.0.history.into_iter().map(|s| s.0).collect()
    }

    pub fn resulting_position(&self, starting_position: PyPosition) -> PyPosition {
        self.0.resulting_position(starting_position.into()).into()
    }
}

impl From<GameMove> for PyGameMove {
    fn from(value: GameMove) -> Self {
        Self(value)
    }
}

impl From<PyGameMove> for GameMove {
    fn from(value: PyGameMove) -> Self {
        value.0
    }
}
