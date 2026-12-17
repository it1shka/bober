use std::fmt;

use bober_core::{
    game_state::square::SquareOffset,
    ui_logic::piece::{Piece, PieceKind},
};
use derive_more::Display;
use pyo3::prelude::*;

use crate::py_player_color::PyPlayerColor;

#[pyclass(
    name = "PieceKind",
    module = "bober_draughts",
    eq,
    eq_int,
    hash,
    frozen,
    str,
    from_py_object
)]
#[derive(PartialEq, Hash, Clone)]
pub enum PyPieceKind {
    #[pyo3(name = "MAN")]
    Man,
    #[pyo3(name = "KING")]
    King,
}

#[pymethods]
impl PyPieceKind {
    #[getter]
    pub fn is_man(&self) -> bool {
        matches!(self, Self::Man)
    }

    #[getter]
    pub fn is_king(&self) -> bool {
        matches!(self, Self::King)
    }
}

impl fmt::Display for PyPieceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Man => "MAN",
            Self::King => "KING",
        })
    }
}

impl From<PieceKind> for PyPieceKind {
    fn from(value: PieceKind) -> Self {
        match value {
            PieceKind::Man => Self::Man,
            PieceKind::King => Self::King,
        }
    }
}

impl From<PyPieceKind> for PieceKind {
    fn from(value: PyPieceKind) -> Self {
        match value {
            PyPieceKind::Man => Self::Man,
            PyPieceKind::King => Self::King,
        }
    }
}

#[pyclass(
    name = "Piece",
    module = "bober_draughts",
    eq,
    hash,
    str,
    frozen,
    from_py_object
)]
#[derive(PartialEq, Hash, Display, Clone)]
pub struct PyPiece(Piece);

#[pymethods]
impl PyPiece {
    #[new]
    pub fn new(kind: PyPieceKind, color: PyPlayerColor, square: SquareOffset) -> Self {
        Self(Piece {
            kind: kind.into(),
            color: color.into(),
            square: square.into(),
        })
    }

    #[getter]
    pub fn kind(&self) -> PyPieceKind {
        self.0.kind.into()
    }

    #[getter]
    pub fn color(&self) -> PyPlayerColor {
        self.0.color.into()
    }

    #[getter]
    pub fn square(&self) -> SquareOffset {
        self.0.square.0
    }
}

impl From<Piece> for PyPiece {
    fn from(value: Piece) -> Self {
        Self(value)
    }
}

impl From<PyPiece> for Piece {
    fn from(value: PyPiece) -> Self {
        value.0
    }
}
