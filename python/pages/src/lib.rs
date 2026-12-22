//! Native module behind the `extend_pages` Python package.
//!
//! Each function takes JSON options and returns JSON text in the same contract as
//! the WebAssembly bindings; the Python package decodes it. Parsing runs without
//! holding the interpreter lock.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use serde::de::DeserializeOwned;
use serde::Serialize;

fn decode<T: DeserializeOwned + Default>(json: Option<&str>, what: &str) -> PyResult<T> {
    match json {
        None => Ok(T::default()),
        Some(json) => serde_json::from_str(json)
            .map_err(|error| PyValueError::new_err(format!("Invalid {what}: {error}"))),
    }
}

fn encode(value: &impl Serialize) -> PyResult<String> {
    serde_json::to_string(value).map_err(|error| PyValueError::new_err(error.to_string()))
}

/// Parses DOCX, legacy DOC or OpenDocument text bytes into document model JSON.
#[pyfunction]
#[pyo3(signature = (data, options=None))]
fn parse(py: Python<'_>, data: &[u8], options: Option<&str>) -> PyResult<String> {
    let options: extend_pages::ParseOptions = decode(options, "parser options")?;
    py.detach(|| {
        let model = extend_pages::parse_document_model_with_options(data, &options)
            .map_err(PyValueError::new_err)?;
        encode(&model)
    })
}

/// Parses document bytes into a structured extraction bundle as JSON.
#[pyfunction]
#[pyo3(signature = (data, options=None))]
fn parse_bundle(py: Python<'_>, data: &[u8], options: Option<&str>) -> PyResult<String> {
    let options: extend_pages::ExtractDocumentBundleOptions = decode(options, "bundle options")?;
    py.detach(|| {
        let bundle =
            extend_pages::parse_document_bundle(data, options).map_err(PyValueError::new_err)?;
        encode(&bundle)
    })
}

/// Exports blocks from an export request, given as JSON, to HTML and tables.
#[pyfunction]
fn export(py: Python<'_>, request: &str) -> PyResult<String> {
    py.detach(|| {
        let request: extend_pages::ExportRequest = serde_json::from_str(request)
            .map_err(|error| PyValueError::new_err(format!("Invalid export request: {error}")))?;
        let exported = extend_pages::export_document(&request).map_err(PyValueError::new_err)?;
        encode(&exported)
    })
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add_function(wrap_pyfunction!(parse, module)?)?;
    module.add_function(wrap_pyfunction!(parse_bundle, module)?)?;
    module.add_function(wrap_pyfunction!(export, module)?)?;
    Ok(())
}
