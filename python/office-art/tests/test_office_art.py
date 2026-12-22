from importlib.metadata import version

import pytest

import extend_office_art as art

SHAPE = (
    '<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"'
    ' xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
    '<a:prstGeom prst="rect"/><a:solidFill><a:schemeClr val="accent1"/></a:solidFill></p:spPr>'
)
FILL = '<a:solidFill><a:schemeClr val="accent1"/></a:solidFill>'
INK = (
    '<inkml:ink xmlns:inkml="http://www.w3.org/2003/InkML">'
    '<inkml:trace>0 0, 100 100, 200 50</inkml:trace></inkml:ink>'
)
# A 1x1 GIF.
GIF = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7"


def test_version_matches_distribution():
    assert art.__version__ == version("extend-office-art")


def test_shape_uses_the_resolved_color():
    seen = []

    def color(xml):
        seen.append(xml)
        return "#123456", 0.5

    rendered = art.render_shape(SHAPE, "", 96, 48, resolve_color=color)
    assert "accent1" in seen[0]
    assert rendered["svg"].startswith("<svg")
    assert "#123456" in rendered["svg"]
    assert "0.5" in rendered["svg"]


def test_text_fill():
    fill = art.render_text_fill(FILL, "fill", resolve_color=lambda xml: "#123456")
    assert "#123456" in fill["attributes"]


def test_resolver_errors_reach_the_caller():
    def fail(xml):
        raise LookupError("no theme")

    with pytest.raises(LookupError, match="no theme"):
        art.render_shape(SHAPE, "", 96, 48, resolve_color=fail)
    with pytest.raises(TypeError):
        art.render_shape(SHAPE, "", 96, 48, resolve_color=lambda xml: 7)


def test_ink():
    assert art.render_ink(INK, 96, 48)["svg"].startswith("<svg")
    assert art.render_ink("<invalid/>", 96, 48) is None


def test_normalize_raster_returns_png():
    assert art.normalize_raster(GIF).startswith("data:image/png;base64,")
    assert art.normalize_raster("data:image/gif;base64,AAAA") is None
