mod py_game_move;
mod py_player_color;
mod py_position;
mod py_utils;

use pyo3::prelude::*;

#[pymodule]
fn bober_draughts(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(py_utils::mask_to_squares, m)?)?;
    m.add_class::<py_player_color::PyPlayerColor>()?;
    m.add_class::<py_position::PyPosition>()?;
    m.add_class::<py_game_move::PyGameMove>()?;
    Ok(())
}
