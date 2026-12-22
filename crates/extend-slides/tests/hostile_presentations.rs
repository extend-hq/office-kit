//! Small presentations that ask for a disproportionate amount of work. Each has to end in an
//! error or a bounded document; a stack overflow or a failed allocation would end the process.
use std::io::{Cursor, Write};

use extend_slides::{
    export_presentation, extract_presentation_blocks, parse_presentation, ExportOptions,
    ExportRequest, ExtractPresentationBlocksOptions, ParseError, ParseLimits, SlideNode, TableFormat,
};
use zip::{write::SimpleFileOptions, ZipWriter};

/// A presentation that lists its only slide `references` times.
fn pptx(tree: &str, references: usize, media: &[u8]) -> Vec<u8> {
    let ids: String = (0..references)
        .map(|index| format!(r#"<p:sldId id="{}" r:id="rId1"/>"#, 256 + index))
        .collect();
    let presentation = format!(
        r#"<p:presentation xmlns:p="p" xmlns:r="r"><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>"#
    );
    let slide = format!(
        r#"<p:sld xmlns:p="p" xmlns:a="a"><p:cSld><p:spTree>{tree}</p:spTree></p:cSld></p:sld>"#
    );
    let relationships = r#"<Relationships><Relationship Id="rId1" Target="slides/slide1.xml"/></Relationships>"#;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("ppt/presentation.xml", presentation.as_bytes()),
        ("ppt/_rels/presentation.xml.rels", relationships.as_bytes()),
        ("ppt/slides/slide1.xml", slide.as_bytes()),
        ("ppt/media/image1.png", media),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn group_depth(mut nodes: &[SlideNode]) -> usize {
    let mut depth = 0;
    while let Some(SlideNode::Group { children, .. }) = nodes.first() {
        nodes = children;
        depth += 1;
    }
    depth
}

#[test]
fn groups_nest_up_to_the_depth_limit() {
    let nested = |depth: usize| {
        let open = r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="2" name="Group" descr="Nested"/></p:nvGrpSpPr>"#;
        pptx(&(open.repeat(depth) + &"</p:grpSp>".repeat(depth)), 1, b"")
    };
    let document = parse_presentation(&nested(100), &ParseLimits::default()).unwrap();
    let nodes = &document.slides[0].nodes;
    assert_eq!(group_depth(nodes), 100);
    let SlideNode::Group { name, metadata, .. } = &nodes[0] else { unreachable!() };
    assert_eq!(name, "Group");
    assert_eq!(metadata.as_ref().unwrap().alt_text.as_deref(), Some("Nested"));
    assert!(matches!(
        parse_presentation(&nested(5_000), &ParseLimits::default()),
        Err(ParseError::ResourceLimit(_))
    ));
}

#[test]
fn expansion_is_bounded_by_the_size_of_the_archive() {
    let bytes = pptx("", 1, &vec![0; 100 * 1024 * 1024]);
    assert!(bytes.len() < 1024 * 1024);
    let result = parse_presentation(&bytes, &ParseLimits::default());
    assert!(matches!(result, Err(ParseError::ResourceLimit(_))));
}

#[test]
fn a_slide_listed_many_times_counts_every_time() {
    let elements = "<p:extLst/>".repeat(50_000);
    let result = parse_presentation(&pptx(&elements, 2, b""), &ParseLimits::default());
    assert_eq!(result.unwrap().slides.len(), 2);
    let result = parse_presentation(&pptx(&elements, 15, b""), &ParseLimits::default());
    assert!(matches!(result, Err(ParseError::ResourceLimit(_))));
}

#[test]
fn markdown_table_cells_escape_document_text() {
    let table = r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="4" name="Table"/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="100" cy="100"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblGrid><a:gridCol w="100"/></a:tblGrid><a:tr h="100"><a:tc><a:txBody><a:p><a:r><a:t>&lt;b&gt; a &amp; b</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let document = parse_presentation(&pptx(table, 1, b""), &ParseLimits::default()).unwrap();
    let blocks = extract_presentation_blocks(
        &document,
        &ExtractPresentationBlocksOptions::default(),
    )
    .unwrap()
    .blocks;
    let options = ExportOptions { table_format: TableFormat::Markdown, ..Default::default() };
    let content = export_presentation(&ExportRequest { blocks, options, ..Default::default() })
        .unwrap()
        .content;
    assert!(content.contains("| &lt;b&gt; a &amp; b |"), "{content}");
}
