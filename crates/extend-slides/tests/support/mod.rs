use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};

fn shape(id: usize, name: &str, body: &str, text: &str) -> String {
    let y = id * 900_000;
    format!(
        r#"<p:sp>
          <p:nvSpPr><p:cNvPr id="{id}" name="{name}"/></p:nvSpPr>
          <p:spPr>
            <a:xfrm><a:off x="100000" y="{y}"/><a:ext cx="5000000" cy="800000"/></a:xfrm>
            <a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="245588"/></a:solidFill>
          </p:spPr>
          <p:txBody>{body}<a:p>{text}</a:p></p:txBody>
        </p:sp>"#
    )
}

pub fn layout_presentation() -> Vec<u8> {
    let plain = "<a:bodyPr/>";
    let run = "<a:r><a:t>A</a:t></a:r>";
    let spaced = r#"<a:r><a:rPr kern="1200" spc="75"/><a:t>A</a:t></a:r>"#;
    let slides = [
        shape(2, "Plain", plain, run),
        shape(
            2,
            "JustifiedText",
            plain,
            &format!(r#"<a:pPr algn="just"/>{run}"#),
        ) + &shape(
            3,
            "DistributedText",
            plain,
            &format!(r#"<a:pPr algn="dist"/>{run}"#),
        ),
        shape(2, "SplitRuns", plain, &spaced.repeat(3)),
        shape(
            2,
            "ExplicitTabs",
            plain,
            r#"<a:pPr defTabSz="914400">
            <a:tabLst><a:tab pos="1234440" algn="l"/><a:tab pos="2743200" algn="ctr"/>
            <a:tab pos="4297680" algn="r"/></a:tabLst></a:pPr>
            <a:r><a:t>A</a:t></a:r><a:tab/><a:r><a:t>B</a:t></a:r>"#,
        ) + &shape(
            3,
            "HangingIndent",
            plain,
            &format!(r#"<a:pPr marL="400050" indent="-228600"/>{run}"#),
        ),
        shape(
            2,
            "JapaneseText",
            plain,
            r#"<a:pPr eaLnBrk="1" hangingPunct="1"/>
            <a:r><a:rPr lang="ja-JP"><a:ea typeface="Yu Gothic"/></a:rPr><a:t>文</a:t></a:r>"#,
        ) + &shape(
            3,
            "ArabicText",
            plain,
            r#"<a:pPr rtl="1"/>
            <a:r><a:rPr lang="ar-SA"><a:cs typeface="Noto Naskh Arabic"/><a:rtl/></a:rPr><a:t>نص</a:t></a:r>"#,
        ),
        shape(
            2,
            "TwoColumns",
            r#"<a:bodyPr numCol="2" spcCol="182880"/>"#,
            run,
        ) + &shape(
            3,
            "NormalAutofit",
            r#"<a:bodyPr><a:normAutofit fontScale="88000" lnSpcReduction="12000"/></a:bodyPr>"#,
            run,
        ),
        shape(2, "Vertical", r#"<a:bodyPr vert="vert"/>"#, run),
        shape(2, "Rotated", r#"<a:bodyPr rot="5400000"/>"#, run),
    ];
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut part = |path: &str, xml: &str| {
        zip.start_file(path, SimpleFileOptions::default()).unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    };
    let mut ids = String::new();
    let mut rels = String::new();
    for (index, shapes) in slides.iter().enumerate() {
        let n = index + 1;
        ids.push_str(&format!(r#"<p:sldId id="{}" r:id="rId{n}"/>"#, 256 + index));
        rels.push_str(&format!(
            r#"<Relationship Id="rId{n}" Target="slides/slide{n}.xml"/>"#
        ));
        part(
            &format!("ppt/slides/slide{n}.xml"),
            &format!(
                r#"<p:sld xmlns:p="p" xmlns:a="a"><p:cSld><p:spTree>{shapes}</p:spTree></p:cSld></p:sld>"#
            ),
        );
    }
    part(
        "ppt/presentation.xml",
        &format!(
            r#"<p:presentation xmlns:p="p" xmlns:r="r"><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>"#
        ),
    );
    part(
        "ppt/_rels/presentation.xml.rels",
        &format!("<Relationships>{rels}</Relationships>"),
    );
    zip.finish().unwrap().into_inner()
}
