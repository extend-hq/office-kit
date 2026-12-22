//! This repository's parsers: `extend-pages` for text documents and `extend-slides`
//! for presentations and drawings.

#[path = "../../../harness.rs"]
mod harness;

fn document_text(bytes: &[u8]) -> Result<String, String> {
    let model = extend_pages::parse_odt(bytes)?;
    Ok(extend_pages::extract_document_blocks(&model).body_text())
}

fn presentation_text(bytes: &[u8]) -> Result<String, String> {
    extend_slides::parse_presentation(bytes, &extend_slides::ParseLimits::server())
        .map(|document| document.body_text())
        .map_err(|error| error.to_string())
}

fn main() {
    harness::run(|bytes, _| match extend_odf::sniff(bytes).map(|kind| kind.family) {
        Some(extend_odf::OdfFamily::Text) => document_text(bytes),
        Some(extend_odf::OdfFamily::Presentation | extend_odf::OdfFamily::Graphics) => presentation_text(bytes),
        _ => Err("not an OpenDocument text, presentation or drawing file".into()),
    });
}
