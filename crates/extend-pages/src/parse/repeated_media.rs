//! Bounds the media a document repeats. Every picture in the model holds its own copy, so a
//! short document that refers to one large image many times would take gigabytes.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::relationships::parse_part_relationships;
use crate::package::OoxmlPackage;

/// Bytes of media that references after the first may add to a model.
pub(crate) const MAX_REPEATED_BYTES: u64 = 256 * 1024 * 1024;

/// Returns the assets without the most repeated ones, and their names, when a document
/// repeats more than [`MAX_REPEATED_BYTES`]. Compatibility markup lists a picture twice, so
/// two more uses of every asset are always allowed.
pub(crate) fn bounded_assets(
    pkg: &OoxmlPackage,
    assets: &HashMap<String, Vec<u8>>,
    max_repeated_bytes: u64,
) -> Option<(HashMap<String, Vec<u8>>, BTreeSet<String>)> {
    let mut uses = BTreeMap::<String, usize>::new();
    for part in pkg.parts.values() {
        if part.name.ends_with(".rels") {
            continue;
        }
        let mut targets = parse_part_relationships(pkg, &part.name);
        targets.retain(|_, target| assets.contains_key(target));
        if targets.is_empty() {
            continue;
        }
        for value in quoted_values(&part.content) {
            if let Some(target) = targets.get(value) {
                *uses.entry(target.clone()).or_default() += 1;
            }
        }
    }
    let mut repeats: Vec<(u64, String)> = uses
        .into_iter()
        .map(|(name, count)| (assets[&name].len() as u64 * count.saturating_sub(3) as u64, name))
        .collect();
    let mut total: u64 = repeats.iter().map(|(bytes, _)| bytes).sum();
    if total <= max_repeated_bytes {
        return None;
    }
    repeats.sort();
    let mut omitted = BTreeSet::new();
    while total > max_repeated_bytes {
        let Some((bytes, name)) = repeats.pop() else { break };
        total -= bytes;
        omitted.insert(name);
    }
    let kept = assets
        .iter()
        .filter(|(name, _)| !omitted.contains(*name))
        .map(|(name, bytes)| (name.clone(), bytes.clone()))
        .collect();
    Some((kept, omitted))
}

/// Everything between two equal quotes, which includes each attribute value.
fn quoted_values(xml: &str) -> impl Iterator<Item = &str> {
    let bytes = xml.as_bytes();
    memchr::memchr2_iter(b'"', b'\'', bytes).filter_map(move |start| {
        let end = memchr::memchr(bytes[start], &bytes[start + 1..])?;
        Some(&xml[start + 1..start + 1 + end])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_most_repeated_asset_is_omitted() {
        let mut pkg = crate::create_minimal_docx_package(Some(
            &["<a:blip r:embed=\"rId1\"/>".repeat(50), "<a:blip r:embed='rId2'/>".repeat(5)].concat(),
        ));
        pkg.parts.get_mut("word/_rels/document.xml.rels").unwrap().content = concat!(
            r#"<Relationships><Relationship Id="rId1" Target="media/a.png"/>"#,
            r#"<Relationship Id="rId2" Target="media/b.png"/></Relationships>"#,
        ).into();
        for name in ["word/media/a.png", "word/media/b.png"] {
            pkg.binary_assets.insert(name.into(), vec![0; 1000]);
        }
        assert!(bounded_assets(&pkg, &pkg.binary_assets, 49_000).is_none());
        let (kept, omitted) = bounded_assets(&pkg, &pkg.binary_assets, 10_000).unwrap();
        assert_eq!(kept.keys().collect::<Vec<_>>(), ["word/media/b.png"]);
        assert_eq!(omitted.into_iter().collect::<Vec<_>>(), ["word/media/a.png"]);
    }
}
