use bober_core::game_state::{
    bitboard::{Bitboard, BitboardMask},
    square::{Square, SquareOffset},
};
use pyo3::prelude::*;

#[pyfunction]
pub fn mask_to_squares(mask: BitboardMask) -> Vec<SquareOffset> {
    Bitboard(mask).into_iter().map(|s| s.0).collect()
}

#[pyfunction]
pub fn square_is_valid(square: SquareOffset) -> bool {
    Square(square).is_valid()
}

#[pyfunction]
pub fn square_row_col(square: SquareOffset) -> (SquareOffset, SquareOffset) {
    let square = Square(square);
    (square.row(), square.col())
}
