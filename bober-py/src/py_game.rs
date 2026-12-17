use std::{collections::HashSet, fmt};

use bober_core::{
    game_state::{game_move::GameMove, square::SquareOffset},
    ui_logic::game::{Game, GameStatus},
};
use pyo3::{exceptions::PyValueError, prelude::*};

use crate::{
    py_game_move::PyGameMove, py_piece::PyPiece, py_player_color::PyPlayerColor,
    py_position::PyPosition,
};

#[pyclass(name = "GameStatus", module = "bober_draughts", eq, str)]
#[derive(PartialEq, Clone)]
pub enum PyGameStatus {
    Running {},
    Draw {},
    WonBy { color: PyPlayerColor },
}

#[pymethods]
impl PyGameStatus {
    #[getter]
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running {})
    }
}

impl fmt::Display for PyGameStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Running {} => f.write_str("running"),
            Self::Draw {} => f.write_str("draw"),
            Self::WonBy { color } => write!(f, "won by {}", color),
        }
    }
}

impl From<GameStatus> for PyGameStatus {
    fn from(value: GameStatus) -> Self {
        match value {
            GameStatus::Running => Self::Running {},
            GameStatus::Draw => Self::Draw {},
            GameStatus::WonBy { color } => Self::WonBy {
                color: color.into(),
            },
        }
    }
}

impl From<PyGameStatus> for GameStatus {
    fn from(value: PyGameStatus) -> Self {
        match value {
            PyGameStatus::Running {} => Self::Running,
            PyGameStatus::Draw {} => Self::Draw,
            PyGameStatus::WonBy { color } => Self::WonBy {
                color: color.into(),
            },
        }
    }
}

#[pyclass(name = "Game", module = "bober_draughts")]
pub struct PyGame(Game);

#[pymethods]
impl PyGame {
    #[new]
    pub fn new(position: PyPosition) -> Self {
        PyGame(Game::unchecked_new(position.into()))
    }

    #[staticmethod]
    pub fn initial() -> Self {
        PyGame(Game::default())
    }

    #[getter]
    pub fn position(&self) -> PyPosition {
        self.0.position().into()
    }

    pub fn is_draw(&self) -> bool {
        self.0.is_draw()
    }

    pub fn status(&self) -> PyGameStatus {
        self.0.status().into()
    }

    pub fn pieces(&self) -> Vec<PyPiece> {
        self.0.pieces().map(|p| p.into()).collect()
    }

    pub fn piece_at(&self, square: SquareOffset) -> Option<PyPiece> {
        self.0.piece_at(square.into()).map(|p| p.into())
    }

    pub fn move_piece(&mut self, from: SquareOffset, to: SquareOffset) -> PyResult<()> {
        self.0
            .move_piece(from.into(), to.into())
            .or(Err(PyValueError::new_err("failed to perform a move")))
    }

    pub fn apply_move(&mut self, game_move: PyGameMove) -> PyResult<()> {
        let game_move: GameMove = game_move.into();
        let mut prev_square = game_move.start;
        for next_square in game_move.history {
            self.0
                .move_piece(prev_square, next_square)
                .or(Err(PyValueError::new_err("failed to perform a move")))?;
            prev_square = next_square;
        }
        Ok(())
    }

    pub fn moves_at(&self, at: SquareOffset) -> HashSet<SquareOffset> {
        self.0
            .moves_at(at.into())
            .into_iter()
            .map(|s| s.0)
            .collect()
    }

    pub fn can_move_at(&self, at: SquareOffset) -> bool {
        self.0.can_move_at(at.into())
    }
}
