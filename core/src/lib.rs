pub mod consts;
pub mod embeddings;
use pyo3::prelude::*;

#[pyfunction]
fn double(value: f64) -> f64 {
    value * 2.0
}

#[pymodule]
fn _rust(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(double, module)?)
}
