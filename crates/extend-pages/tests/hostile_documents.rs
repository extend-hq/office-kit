//! Small documents that ask for a disproportionate amount of work. Each has to end in an
//! error or a bounded model; a stack overflow or a failed allocation would end the process.
use extend_pages::{
    build_doc_model, create_minimal_docx_package, export_document, parse_docx,
    parse_document_blocks, package_to_bytes, DocModel, DocNode, ExportOptions, ExportRequest,
    TableFormat,
};

const W: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math""#;

fn docx(body: &str, styles: Option<&str>) -> Vec<u8> {
    let xml = format!("<w:document {W}><w:body>{body}</w:body></w:document>");
    let mut package = create_minimal_docx_package(Some(&xml));
    if let Some(styles) = styles {
        let mut part = package.parts["word/document.xml"].clone();
        part.name = "word/styles.xml".into();
        part.content = format!("<w:styles {W}>{styles}</w:styles>");
        package.parts.insert(part.name.clone(), part);
        package.parts.get_mut("word/_rels/document.xml.rels").unwrap().content = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rIdStyles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#.into();
    }
    package_to_bytes(&package).unwrap()
}

fn model(body: &str, styles: Option<&str>) -> DocModel {
    build_doc_model(&parse_docx(&docx(body, styles)).unwrap())
}

#[test]
fn deep_nesting_is_an_error() {
    for (open, close) in [
        ("<w:tbl><w:tr><w:tc>", "</w:tc></w:tr></w:tbl>"),
        ("<m:oMath><m:f><m:num>", "</m:num></m:f></m:oMath>"),
        ("<w:sdt><w:sdtContent>", "</w:sdtContent></w:sdt>"),
        ("<w:ins>", ""),
    ] {
        let body = open.repeat(5_000) + &close.repeat(5_000);
        let error = parse_docx(&docx(&body, None)).unwrap_err();
        assert!(error.contains("levels deep"), "{open}: {error}");
    }
}

#[test]
fn moderate_nesting_is_read() {
    let cell = |content: &str| format!("<w:tbl><w:tr><w:tc>{content}<w:p/></w:tc></w:tr></w:tbl>");
    let body = (0..12).fold("<w:p/>".to_owned(), |inner, _| cell(&inner));
    let model = model(&body, None);
    assert!(matches!(model.nodes[0], DocNode::Table(_)));
}

#[test]
fn elements_with_countless_attributes_are_an_error() {
    let attributes: String = (0..5_000).map(|index| format!(" a{index}=\"\"")).collect();
    let error = parse_docx(&docx(&format!("<w:p{attributes}/>"), None)).unwrap_err();
    assert!(error.contains("attributes"), "{error}");
}

#[test]
fn small_archives_cannot_hold_countless_elements() {
    let error = parse_docx(&docx(&"<w:p/>".repeat(300_000), None)).unwrap_err();
    assert!(error.contains("too many elements"), "{error}");
}

#[test]
fn column_spans_do_not_size_the_grid() {
    let cell = r#"<w:tc><w:tcPr><w:gridSpan w:val="2147483647"/></w:tcPr><w:p/></w:tc>"#;
    let model = model(&format!("<w:tbl><w:tr>{cell}{cell}</w:tr></w:tbl>"), None);
    assert!(serde_json::to_string(&model).unwrap().len() < 100_000);
}

#[test]
fn style_chains_and_cycles_end() {
    let style = |kind: &str, index: usize, base: usize| {
        format!(
            r#"<w:style w:type="{kind}" w:styleId="s{index}"><w:name w:val="s{index}"/><w:basedOn w:val="s{base}"/><w:pPr><w:spacing w:after="{index}"/></w:pPr></w:style>"#
        )
    };
    let paragraph = r#"<w:p><w:pPr><w:pStyle w:val="s0"/></w:pPr><w:r><w:t>x</w:t></w:r></w:p>"#;
    for kind in ["paragraph", "character", "table"] {
        for last_base in [0, 9_999] {
            let styles: String = (0..3_000)
                .map(|index| style(kind, index, if index == 2_999 { last_base } else { index + 1 }))
                .collect();
            assert_eq!(model(paragraph, Some(&styles)).nodes.len(), 1);
        }
    }
}

#[test]
fn markdown_table_cells_escape_document_text() {
    let text = "&lt;img src=x onerror=alert(1)&gt; a &amp; b";
    let bytes = docx(
        &format!("<w:tbl><w:tr><w:tc><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"),
        None,
    );
    let blocks = parse_document_blocks(&bytes).unwrap().blocks;
    let export = |table_format| {
        let options = ExportOptions { table_format, ..Default::default() };
        export_document(&ExportRequest { blocks: blocks.clone(), options, ..Default::default() })
            .unwrap()
            .content
    };
    assert!(export(TableFormat::Markdown).contains(&format!("| {text} |")));
    assert!(export(TableFormat::Html).contains(text));
    assert!(export(TableFormat::Csv).contains("\"<img src=x onerror=alert(1)> a & b\""));
}
