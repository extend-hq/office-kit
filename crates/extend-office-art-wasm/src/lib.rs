//! WebAssembly bindings for the shared Office artwork renderer.

use std::cell::RefCell;

use extend_office_art::{PictureContext, ResolvedColor, StyleReferenceKind};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
export interface ResolvedColor {
  /** A `#RRGGBB` color. */
  color: string;
  /** Opacity from 0 to 1. Defaults to 1. */
  opacity?: number;
}

export interface ArtContext {
  /** Resolves a DrawingML color element against the document theme. */
  resolveColor(xml: string): ResolvedColor | null | undefined;
  /** Resolves an image relationship ID to a data URI. */
  resolveImage?(relationshipId: string): string | null | undefined;
  /** Resolves a theme style reference to its DrawingML. */
  resolveStyleReference?(
    kind: "fill" | "line" | "effect",
    index: number,
    placeholderXml: string,
  ): string | null | undefined;
}

export interface PaintBounds {
  xPx: number;
  yPx: number;
  widthPx: number;
  heightPx: number;
  layoutWidthPx: number;
  layoutHeightPx: number;
}

export interface RenderedArt {
  svg: string;
  /** Pixels painted outside the layout box, when they differ from it. */
  paintBounds?: PaintBounds;
}

export interface TextFill {
  attributes: string;
  definitions: string;
}
"#;

#[derive(Deserialize)]
struct Color {
    color: String,
    opacity: Option<f64>,
}

#[derive(Serialize)]
struct TextFill {
    attributes: String,
    definitions: String,
}

/// Calls back into the caller's resolvers and keeps the first error they throw.
struct Context {
    resolvers: JsValue,
    error: RefCell<Option<JsValue>>,
}

impl Context {
    fn call(&self, name: &str, arguments: &[JsValue]) -> Option<JsValue> {
        if self.error.borrow().is_some() {
            return None;
        }
        let result = js_sys::Reflect::get(&self.resolvers, &name.into()).and_then(|resolver| {
            match resolver.dyn_ref::<js_sys::Function>() {
                Some(resolver) => resolver.apply(&self.resolvers, &arguments.iter().collect()),
                None => Ok(JsValue::UNDEFINED),
            }
        });
        match result {
            Ok(value) if value.is_null() || value.is_undefined() => None,
            Ok(value) => Some(value),
            Err(error) => {
                self.error.replace(Some(error));
                None
            }
        }
    }

    fn text(&self, name: &str, arguments: &[JsValue]) -> Option<String> {
        let value = self.call(name, arguments)?;
        let text = value.as_string();
        if text.is_none() {
            let message = format!("{name} must return a string.");
            self.error.replace(Some(js_sys::TypeError::new(&message).into()));
        }
        text
    }
}

impl PictureContext for Context {
    fn resolve_color(&self, xml: &str) -> Option<ResolvedColor> {
        let value = self.call("resolveColor", &[xml.into()])?;
        match serde_wasm_bindgen::from_value::<Color>(value) {
            Ok(Color { color, opacity }) => Some(ResolvedColor { color, opacity }),
            Err(error) => {
                self.error.replace(Some(error.into()));
                None
            }
        }
    }

    fn resolve_image(&self, relationship_id: &str) -> Option<String> {
        self.text("resolveImage", &[relationship_id.into()])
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
        self.text("resolveStyleReference", &[kind.into(), index.into(), placeholder_xml.into()])
    }
}

fn encode(value: Option<impl Serialize>) -> Result<JsValue, JsValue> {
    match value {
        None => Ok(JsValue::UNDEFINED),
        Some(value) => Ok(serde_wasm_bindgen::to_value(&value)?),
    }
}

fn with_context<T: Serialize>(
    resolvers: JsValue,
    render: impl FnOnce(&Context) -> Option<T>,
) -> Result<JsValue, JsValue> {
    let context = Context { resolvers, error: RefCell::new(None) };
    let rendered = render(&context);
    match context.error.into_inner() {
        Some(error) => Err(error),
        None => encode(rendered),
    }
}

/// Renders a DrawingML picture and its resolved image source to SVG.
/// Returns `undefined` when the original image needs no changes or is unsupported.
#[wasm_bindgen(js_name = renderPicture, unchecked_return_type = "RenderedArt | undefined")]
pub fn render_picture(
    xml: &str,
    source: &str,
    width: f64,
    height: f64,
    #[wasm_bindgen(unchecked_param_type = "ArtContext")] context: JsValue,
) -> Result<JsValue, JsValue> {
    with_context(context, |context| {
        extend_office_art::render_picture(xml, source, width, height, context)
    })
}

/// Renders shape or connector properties to SVG. Text layout stays with the caller.
#[wasm_bindgen(js_name = renderShape, unchecked_return_type = "RenderedArt | undefined")]
pub fn render_shape(
    #[wasm_bindgen(js_name = propertiesXml)] properties_xml: &str,
    #[wasm_bindgen(js_name = styleXml)] style_xml: &str,
    width: f64,
    height: f64,
    #[wasm_bindgen(unchecked_param_type = "ArtContext")] context: JsValue,
) -> Result<JsValue, JsValue> {
    with_context(context, |context| {
        extend_office_art::render_shape(properties_xml, style_xml, width, height, context)
    })
}

/// Renders a text fill to SVG paint attributes and definitions.
#[wasm_bindgen(js_name = renderTextFill, unchecked_return_type = "TextFill | undefined")]
pub fn render_text_fill(
    #[wasm_bindgen(js_name = fillXml)] fill_xml: &str,
    id: &str,
    #[wasm_bindgen(unchecked_param_type = "ArtContext")] context: JsValue,
) -> Result<JsValue, JsValue> {
    with_context(context, |context| {
        extend_office_art::render_text_fill(fill_xml, id, context).map(|fill| TextFill {
            attributes: fill.attributes,
            definitions: fill.definitions,
        })
    })
}

/// Renders InkML traces to SVG.
#[wasm_bindgen(js_name = renderInk, unchecked_return_type = "RenderedArt | undefined")]
pub fn render_ink(xml: &str, width: f64, height: f64) -> Result<JsValue, JsValue> {
    encode(extend_office_art::render_ink(xml, width, height))
}

/// Converts a base64 image data URI, including TIFF, to a PNG data URI.
#[wasm_bindgen(js_name = normalizeRaster)]
pub fn normalize_raster(source: &str) -> Option<String> {
    extend_office_art::normalize_raster(source)
}
