use bober_core::game_state::{
    bitboard::BitboardMask,
    position::Position,
    square::{Square, SquareOffset},
};
use derive_more::Display;
use pyo3::{exceptions::PyValueError, prelude::*};

use crate::py_player_color::PyPlayerColor;

#[pyclass(name = "Position", eq, hash, str, frozen)]
#[derive(PartialEq, Hash, Display)]
pub struct PyPosition(Position);

#[pymethods]
impl PyPosition {
    #[new]
    fn new(
        turn: PyPlayerColor,
        dark_mask: BitboardMask,
        light_mask: BitboardMask,
        kings_mask: BitboardMask,
    ) -> Self {
        Self(Position {
            turn: turn.into(),
            dark: dark_mask.into(),
            light: light_mask.into(),
            kings: kings_mask.into(),
        })
    }

    #[staticmethod]
    pub fn initial() -> Self {
        Self(Position::default())
    }

    pub fn flip_turn(&self) -> Self {
        Self(self.0.flip_turn())
    }

    pub fn move_piece(&self, from: SquareOffset, to: SquareOffset) -> PyResult<Self> {
        let from_square: Square = from.into();
        let to_square: Square = to.into();
        if from_square.is_valid() && to_square.is_valid() {
            PyResult::Ok(Self(self.0.move_piece(from_square, to_square)))
        } else {
            PyResult::Err(PyValueError::new_err(
                "either 'from' or 'to' square is invalid",
            ))
        }
    }

    // pub fn moves(&self) -> Vec<...>
    // pub fn moves_at(&self, square: SquareOffset)
}
