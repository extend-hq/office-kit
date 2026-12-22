"""Generate minimal OOXML input in memory for binding tests."""

import io
import sys
from zipfile import ZIP_DEFLATED, ZipFile


def build_input(package):
    rels = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
    types = "application/vnd.openxmlformats-officedocument"
    if package == "pages":
        main = "word/document.xml"
        kind = "wordprocessingml.document"
        parts = {main: (
            '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">'
            '<w:body><w:p><w:r><w:t>Text</w:t></w:r></w:p></w:body></w:document>'
        )}
    elif package == "slides":
        main = "ppt/presentation.xml"
        kind = "presentationml.presentation"
        ns = "http://schemas.openxmlformats.org/presentationml/2006/main"
        parts = {
            main: (
                f'<p:presentation xmlns:p="{ns}" xmlns:r="{rels}">'
                '<p:sldIdLst><p:sldId id="256" r:id="rId1"/></p:sldIdLst>'
                '<p:sldSz cx="12192000" cy="6858000"/></p:presentation>'
            ),
            "ppt/_rels/presentation.xml.rels": (
                '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
                f'<Relationship Id="rId1" Type="{rels}/slide" Target="slides/slide1.xml"/></Relationships>'
            ),
            "ppt/slides/slide1.xml": (
                f'<p:sld xmlns:p="{ns}" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
                '<p:cSld><p:spTree><p:sp><p:nvSpPr><p:cNvPr id="2" name="Text"/></p:nvSpPr>'
                '<p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm>'
                '<a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="123456"/></a:solidFill></p:spPr>'
                '<p:txBody><a:bodyPr/><a:p><a:r><a:t>Text</a:t></a:r></a:p></p:txBody>'
                '</p:sp></p:spTree></p:cSld></p:sld>'
            ),
        }
    else:
        raise ValueError(package)

    slide_type = (f'<Override PartName="/ppt/slides/slide1.xml" ContentType="{types}.presentationml.slide+xml"/>'
                  if package == "slides" else "")
    parts["[Content_Types].xml"] = (
        '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
        '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        '<Default Extension="xml" ContentType="application/xml"/>'
        f'<Override PartName="/{main}" ContentType="{types}.{kind}.main+xml"/>{slide_type}</Types>'
    )
    parts["_rels/.rels"] = (
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        f'<Relationship Id="rId1" Type="{rels}/officeDocument" Target="{main}"/></Relationships>'
    )
    output = io.BytesIO()
    with ZipFile(output, "w", ZIP_DEFLATED) as archive:
        for path, xml in parts.items():
            archive.writestr(path, xml)
    return output.getvalue()


if __name__ == "__main__":
    sys.stdout.buffer.write(build_input(sys.argv[1]))
