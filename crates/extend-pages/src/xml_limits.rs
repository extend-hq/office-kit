//! Structural limits for XML parts taken from untrusted packages.
//!
//! The document walkers recurse once per nested element, and exhausting the stack
//! aborts the process instead of returning an error. Checking a part before it is
//! walked keeps every one of those walkers inside a known depth.

/// Open elements allowed at once. Leaves room for deeply nested tables and drawings
/// while keeping the walkers inside a 2 MiB thread stack.
pub(crate) const MAX_DEPTH: usize = 256;

/// Attributes allowed on one element. Duplicate detection compares each attribute with
/// the ones before it.
pub(crate) const MAX_ATTRIBUTES: usize = 512;

/// Distinct namespaces allowed in one part. Assigning prefixes compares them pairwise.
pub(crate) const MAX_NAMESPACES: usize = 512;

/// Weight of a paragraph relative to other elements. An empty paragraph takes a few bytes
/// of XML and a few kilobytes in the model.
const PARAGRAPH_WEIGHT: usize = 10;

/// Checks well-formed XML and returns the weight of its elements. Markup inside comments
/// and CDATA sections is text.
pub(crate) fn check(xml: &str) -> Result<usize, String> {
    scan(xml, false)
}

/// Weight of the elements in a part, or the most there is for one that fails the checks.
pub(crate) fn weight(xml: &str) -> usize {
    check(xml).unwrap_or(usize::MAX)
}

/// Checks XML that no parser accepted. The tag scanners that read such a part do not
/// recognize comments or CDATA sections, so markup inside them counts too.
pub(crate) fn check_malformed(xml: &str) -> Result<(), String> {
    scan(xml, true).map(|_| ())
}

fn scan(xml: &str, sections_are_markup: bool) -> Result<usize, String> {
    let bytes = xml.as_bytes();
    let mut open: Vec<&[u8]> = Vec::with_capacity(32);
    let mut weight = 0;
    let mut cursor = 0;
    while let Some(offset) = memchr::memchr(b'<', &bytes[cursor..]) {
        let start = cursor + offset;
        let rest = &bytes[start..];
        let section_end = match rest.get(1) {
            Some(b'!' | b'?') if sections_are_markup => Some(1),
            Some(b'!') if rest.starts_with(b"<!--") => section_length(rest, b"-->"),
            Some(b'!') if rest.starts_with(b"<![CDATA[") => section_length(rest, b"]]>"),
            Some(b'?') => section_length(rest, b"?>"),
            Some(b'!') => Some(1),
            _ => None,
        };
        if let Some(length) = section_end {
            cursor = start + length;
            continue;
        }
        if rest.get(1) == Some(&b'/') {
            let Some(end) = memchr::memchr(b'>', rest) else {
                break;
            };
            let name = element_name(&rest[2..end]);
            // A closing tag ends the nearest open element of its name. One that matches
            // nothing must not lower the depth of the elements that are still open.
            if let Some(position) = open.iter().rposition(|open| open.eq_ignore_ascii_case(name)) {
                open.truncate(position);
            }
            cursor = start + end + 1;
            continue;
        }
        let Some(end) = opening_tag_length(xml, start) else {
            break;
        };
        let tag = &rest[..end];
        // The shortest attribute, ` a=""`, takes five bytes.
        if tag.len() > MAX_ATTRIBUTES * 5
            && memchr::memchr2_iter(b'"', b'\'', tag).count() > MAX_ATTRIBUTES * 2
        {
            return Err(format!("an element has more than {MAX_ATTRIBUTES} attributes"));
        }
        let name = element_name(&tag[1..]);
        weight += if matches!(name, b"p" | [.., b':', b'p']) { PARAGRAPH_WEIGHT } else { 1 };
        if !tag.ends_with(b"/>") {
            if open.len() >= MAX_DEPTH {
                return Err(format!("elements are nested more than {MAX_DEPTH} levels deep"));
            }
            open.push(name);
        }
        cursor = start + end;
    }
    Ok(weight)
}

fn section_length(bytes: &[u8], terminator: &[u8]) -> Option<usize> {
    Some(memchr::memmem::find(bytes, terminator).map_or(bytes.len(), |end| end + terminator.len()))
}

fn element_name(bytes: &[u8]) -> &[u8] {
    let end = bytes
        .iter()
        .position(|byte| byte.is_ascii_whitespace() || matches!(byte, b'/' | b'>'))
        .unwrap_or(bytes.len());
    &bytes[..end]
}

fn opening_tag_length(xml: &str, start: usize) -> Option<usize> {
    let rest = &xml.as_bytes()[start..];
    let end = memchr::memchr(b'>', rest)?;
    let tag = &rest[..end];
    // Balanced double quotes and no single quote prove that this `>` ends the tag.
    if memchr::memchr(b'\'', tag).is_none() && memchr::memchr_iter(b'"', tag).count() % 2 == 0 {
        return Some(end + 1);
    }
    crate::xml::tag_token_end(xml, start).map(|end| end - start)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nested(depth: usize) -> String {
        format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth))
    }

    #[test]
    fn depth_is_bounded() {
        assert!(check(&nested(MAX_DEPTH)).is_ok());
        assert!(check(&nested(MAX_DEPTH + 1)).is_err());
        assert!(check(&"<a><b/></a>".repeat(MAX_DEPTH * 2)).is_ok());
    }

    #[test]
    fn unmatched_closing_tags_do_not_hide_depth() {
        let xml = format!("{}{}", "<a></b>".repeat(MAX_DEPTH + 1), "</a>".repeat(MAX_DEPTH + 1));
        assert!(check(&xml).is_err());
        let xml = "<a><W:B></w:b></a>".repeat(MAX_DEPTH * 2);
        assert!(check(&xml).is_ok());
    }

    #[test]
    fn quoted_delimiters_do_not_hide_depth() {
        for tag in ["<a b='\"' c=\"/>\">", "<a b=\"/>\">", "<a b='/>'>"] {
            assert!(check(&tag.repeat(MAX_DEPTH + 1)).is_err(), "{tag}");
        }
        assert!(check(&"<a b=\">\"/>".repeat(MAX_DEPTH + 1)).is_ok());
    }

    #[test]
    fn comments_and_sections_count_only_for_malformed_parts() {
        for (open, close) in [("<!--", "-->"), ("<![CDATA[", "]]>")] {
            let xml = format!("<a>{open}{}{close}</a>", "<b>".repeat(MAX_DEPTH + 1));
            assert!(check(&xml).is_ok());
            assert!(check_malformed(&xml).is_err());
        }
    }

    #[test]
    fn attributes_are_bounded() {
        let element = |count: usize| {
            let attributes: String = (0..count).map(|index| format!(" a{index}=\"\"")).collect();
            format!("<a{attributes}/>")
        };
        assert!(check(&element(MAX_ATTRIBUTES)).is_ok());
        assert!(check(&element(MAX_ATTRIBUTES + 1)).is_err());
        assert!(check(&format!("<a b=\"{}\"/>", "x".repeat(MAX_ATTRIBUTES * 16))).is_ok());
    }

    #[test]
    fn paragraphs_weigh_more_than_other_elements() {
        assert_eq!(check("<w:body><w:p/><p></p><w:tcPr/></w:body>"), Ok(2 + 2 * PARAGRAPH_WEIGHT));
    }

    #[test]
    fn truncated_markup_ends_the_scan() {
        for xml in ["", "<", "<a", "</", "<a></a", "<!--", "<![CDATA[", "<?", "<a b=\"", "<a b='>"] {
            assert!(check(xml).is_ok(), "{xml}");
            assert!(check_malformed(xml).is_ok(), "{xml}");
        }
    }
}
