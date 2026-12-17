use bober_core::game_state::player_color::PlayerColor;
use pyo3::prelude::*;
use std::fmt::Display;

#[pyclass(
    name = "Color",
    module = "bober_draughts",
    eq,
    eq_int,
    hash,
    frozen,
    str,
    from_py_object
)]
#[derive(PartialEq, Hash, Clone)]
pub enum PyPlayerColor {
    #[pyo3(name = "DARK")]
    Dark,
    #[pyo3(name = "LIGHT")]
    Light,
}

#[pymethods]
impl PyPlayerColor {
    #[getter]
    pub fn opposite(&self) -> Self {
        match self {
            Self::Dark => Self::Light,
            _ => Self::Dark,
        }
    }
}

impl Display for PyPlayerColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Dark => "DARK",
            _ => "LIGHT",
        })
    }
}

impl From<PlayerColor> for PyPlayerColor {
    fn from(value: PlayerColor) -> Self {
        match value {
            PlayerColor::Dark => Self::Dark,
            _ => Self::Light,
        }
    }
}

impl From<PyPlayerColor> for PlayerColor {
    fn from(value: PyPlayerColor) -> PlayerColor {
        match value {
            PyPlayerColor::Dark => PlayerColor::Dark,
            _ => PlayerColor::Light,
        }
    }
}
