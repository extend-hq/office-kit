//! Native module behind the `extend_office_art` Python package.
//!
//! Artwork is returned as JSON text, which the Python package decodes. Rendering
//! holds the interpreter lock because it calls the caller's resolvers.

use std::cell::RefCell;

use extend_office_art::{PictureContext, RenderedPicture, ResolvedColor, StyleReferenceKind};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Calls the caller's resolvers and keeps the first exception they raise.
struct Context<'py> {
    color: Bound<'py, PyAny>,
    image: Option<Bound<'py, PyAny>>,
    style: Option<Bound<'py, PyAny>>,
    error: RefCell<Option<PyErr>>,
}

impl Context<'_> {
    fn run<T>(&self, resolve: impl FnOnce() -> PyResult<Option<T>>) -> Option<T> {
        if self.error.borrow().is_some() {
            return None;
        }
        resolve().unwrap_or_else(|error| {
            self.error.replace(Some(error));
            None
        })
    }

    fn finish<T>(self, rendered: Option<T>) -> PyResult<Option<T>> {
        match self.error.into_inner() {
            Some(error) => Err(error),
            None => Ok(rendered),
        }
    }
}

impl PictureContext for Context<'_> {
    fn resolve_color(&self, xml: &str) -> Option<ResolvedColor> {
        self.run(|| {
            let value = self.color.call1((xml,))?;
            if value.is_none() {
                return Ok(None);
            }
            if let Ok(color) = value.extract::<String>() {
                return Ok(Some(ResolvedColor { color, opacity: None }));
            }
            let (color, opacity) = value.extract::<(String, f64)>()?;
            Ok(Some(ResolvedColor { color, opacity: Some(opacity) }))
        })
    }

    fn resolve_image(&self, relationship_id: &str) -> Option<String> {
        self.run(|| match &self.image {
            Some(resolve) => resolve.call1((relationship_id,))?.extract(),
            None => Ok(None),
        })
    }

    fn resolve_style_reference(
        &self,
        kind: StyleReferenceKind,
        index: u32,
        placeholder_xml: &str,
    ) -> Option<String> {
        let kind = match kind {
            StyleReferenceKind::Fill => "fill",
            StyleReferenceKind::Line => "line",
            StyleReferenceKind::Effect => "effect",
        };
        self.run(|| match &self.style {
            Some(resolve) => resolve.call1((kind, index, placeholder_xml))?.extract(),
            None => Ok(None),
        })
    }
}

fn context<'py>(
    color: Bound<'py, PyAny>,
    image: Option<Bound<'py, PyAny>>,
    style: Option<Bound<'py, PyAny>>,
) -> Context<'py> {
    Context { color, image, style, error: RefCell::new(None) }
}

fn encode(art: Option<RenderedPicture>) -> PyResult<Option<String>> {
    art.map(|art| serde_json::to_string(&art))
        .transpose()
        .map_err(|error| PyValueError::new_err(error.to_string()))
}

#[pyfunction]
fn render_picture<'py>(
    xml: &str,
    source: &str,
    width: f64,
    height: f64,
    color: Bound<'py, PyAny>,
    image: Option<Bound<'py, PyAny>>,
    style: Option<Bound<'py, PyAny>>,
) -> PyResult<Option<String>> {
    let context = context(color, image, style);
    let art = extend_office_art::render_picture(xml, source, width, height, &context);
    encode(context.finish(art)?)
}

#[pyfunction]
fn render_shape<'py>(
    properties_xml: &str,
    style_xml: &str,
    width: f64,
    height: f64,
    color: Bound<'py, PyAny>,
    image: Option<Bound<'py, PyAny>>,
    style: Option<Bound<'py, PyAny>>,
) -> PyResult<Option<String>> {
    let context = context(color, image, style);
    let art = extend_office_art::render_shape(properties_xml, style_xml, width, height, &context);
    encode(context.finish(art)?)
}

#[pyfunction]
fn render_text_fill<'py>(
    fill_xml: &str,
    id: &str,
    color: Bound<'py, PyAny>,
) -> PyResult<Option<(String, String)>> {
    let context = context(color, None, None);
    let fill = extend_office_art::render_text_fill(fill_xml, id, &context);
    Ok(context.finish(fill)?.map(|fill| (fill.attributes, fill.definitions)))
}

#[pyfunction]
fn render_ink(py: Python<'_>, xml: &str, width: f64, height: f64) -> PyResult<Option<String>> {
    encode(py.detach(|| extend_office_art::render_ink(xml, width, height)))
}

#[pyfunction]
fn normalize_raster(py: Python<'_>, source: &str) -> Option<String> {
    py.detach(|| extend_office_art::normalize_raster(source))
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add_function(wrap_pyfunction!(render_picture, module)?)?;
    module.add_function(wrap_pyfunction!(render_shape, module)?)?;
    module.add_function(wrap_pyfunction!(render_text_fill, module)?)?;
    module.add_function(wrap_pyfunction!(render_ink, module)?)?;
    module.add_function(wrap_pyfunction!(normalize_raster, module)?)?;
    Ok(())
}
