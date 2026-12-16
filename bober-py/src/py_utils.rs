use bober_core::game_state::{
    bitboard::{Bitboard, BitboardMask},
    square::SquareOffset,
};
use pyo3::prelude::*;

#[pyfunction]
pub fn mask_to_squares(mask: BitboardMask) -> Vec<SquareOffset> {
    Bitboard(mask).into_iter().map(|s| s.0).collect()
}
