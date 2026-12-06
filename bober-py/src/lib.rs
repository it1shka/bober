mod py_player_color;
mod py_position;

use pyo3::prelude::*;

#[pymodule]
fn bober_draughts(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<py_player_color::PyPlayerColor>()?;
    m.add_class::<py_position::PyPosition>()?;
    Ok(())
}
