use bober_core::game_state::{bitboard::BitboardMask, position::Position, square::SquareOffset};
use derive_more::Display;
use pyo3::prelude::*;

use crate::{py_game_move::PyGameMove, py_player_color::PyPlayerColor};

#[pyclass(
    name = "Position",
    module = "bober_draughts",
    eq,
    hash,
    str,
    frozen,
    from_py_object
)]
#[derive(PartialEq, Hash, Display, Clone)]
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

    #[getter]
    pub fn turn(&self) -> PyPlayerColor {
        self.0.turn.into()
    }

    #[getter]
    pub fn dark_mask(&self) -> BitboardMask {
        self.0.dark.0
    }

    #[getter]
    pub fn light_mask(&self) -> BitboardMask {
        self.0.light.0
    }

    #[getter]
    pub fn kings_mask(&self) -> BitboardMask {
        self.0.kings.0
    }

    pub fn flip_turn(&self) -> Self {
        Self(self.0.flip_turn())
    }

    pub fn move_piece(&self, from_square: SquareOffset, to_square: SquareOffset) -> Self {
        Self(self.0.move_piece(from_square.into(), to_square.into()))
    }

    pub fn moves(&self) -> Vec<PyGameMove> {
        let mut moves = vec![];
        self.0.visit_moves(&mut |game_move| {
            moves.push(game_move.into());
        });
        moves
    }

    pub fn moves_at(&self, square: SquareOffset) -> Vec<PyGameMove> {
        let mut moves = vec![];
        self.0.visit_moves(&mut |game_move| {
            if game_move.start.0 == square {
                moves.push(game_move.into());
            }
        });
        moves
    }

    pub fn moving_pieces_mask(&self) -> BitboardMask {
        self.0.moving_pieces().0
    }

    pub fn enemy_pieces(&self) -> BitboardMask {
        self.0.enemy_pieces().0
    }

    pub fn has_moves_at(&self, square: SquareOffset) -> bool {
        self.0.has_moves_at(square.into())
    }

    pub fn is_lost(&self) -> bool {
        self.0.is_lost()
    }
}

impl From<Position> for PyPosition {
    fn from(value: Position) -> Self {
        Self(value)
    }
}

impl From<PyPosition> for Position {
    fn from(value: PyPosition) -> Self {
        value.0
    }
}
