use pyo3::prelude::*;
use scannerlib::nasl::Code;

#[pyfunction]
fn parse_nasl_to_json(nasl: &str) -> PyResult<String> {
    let code = Code::from_string(nasl).parse();
    let result = code.result().ok().ok_or_else(|| {
        PyErr::new::<pyo3::exceptions::PySyntaxError, _>("Failed to parse NASL code")
    })?;
    serde_json::to_string(&result).map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
}

#[pymodule]
fn scanner(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_nasl_to_json, m)?)?;
    Ok(())
}