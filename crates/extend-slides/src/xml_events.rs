//! Text and attribute values of `quick_xml` events.
use quick_xml::{
    escape::unescape,
    events::{attributes::Attribute, Event},
    Error,
};
use std::borrow::Cow;

/// Attribute value with references resolved. Line breaks and tabs are kept as written.
pub(crate) fn attribute_value<'a>(attribute: &Attribute<'a>) -> Result<Cow<'a, str>, Error> {
    Ok(match &attribute.value {
        Cow::Borrowed(raw) => unescape(decode(raw)?)?,
        Cow::Owned(raw) => Cow::Owned(unescape(decode(raw)?)?.into_owned()),
    })
}

/// Text that a `Text` or `GeneralRef` event stands for. The reader reports `a &amp; b` as
/// two texts with a reference between them.
pub(crate) fn text<'a>(event: &Event<'a>) -> Result<Cow<'a, str>, Error> {
    match event {
        Event::Text(text) => Ok(text.decode()?),
        Event::GeneralRef(_) => {
            let mut raw = String::new();
            push_raw_text(event, &mut raw)?;
            Ok(Cow::Owned(unescape(&raw)?.into_owned()))
        }
        _ => Ok(Cow::Borrowed("")),
    }
}

/// Appends a `Text` or `GeneralRef` event as it was written, for callers that trim an
/// element's whole text before resolving its references.
pub(crate) fn push_raw_text(event: &Event<'_>, output: &mut String) -> Result<(), Error> {
    match event {
        Event::Text(text) => output.push_str(&text.decode()?),
        Event::GeneralRef(reference) => {
            output.push('&');
            output.push_str(&reference.decode()?);
            output.push(';');
        }
        _ => {}
    }
    Ok(())
}

fn decode(raw: &[u8]) -> Result<&str, Error> {
    std::str::from_utf8(raw).map_err(|error| Error::Encoding(error.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_are_joined_with_the_text_around_them() {
        let mut reader = quick_xml::Reader::from_str("<a b=\"1\n&lt;&#x32;\">x &amp; &#121;&quot;z</a>");
        let mut joined = String::new();
        let mut raw = String::new();
        loop {
            let event = reader.read_event().unwrap();
            if let Event::Start(start) = &event {
                let attribute = start.attributes().next().unwrap().unwrap();
                assert_eq!(attribute_value(&attribute).unwrap(), "1\n<2");
            }
            if event == Event::Eof {
                break;
            }
            joined.push_str(&text(&event).unwrap());
            push_raw_text(&event, &mut raw).unwrap();
        }
        assert_eq!(joined, "x & y\"z");
        assert_eq!(raw, "x &amp; &#121;&quot;z");
    }

    #[test]
    fn unknown_entities_are_errors() {
        let mut reader = quick_xml::Reader::from_str("<a>&unknown;</a>");
        reader.read_event().unwrap();
        assert!(text(&reader.read_event().unwrap()).is_err());
    }
}
