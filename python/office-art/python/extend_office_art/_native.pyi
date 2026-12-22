from collections.abc import Callable

__version__: str

_Color = Callable[[str], str | tuple[str, float] | None]
_Image = Callable[[str], str | None]
_Style = Callable[[str, int, str], str | None]

def render_picture(
    xml: str, source: str, width: float, height: float,
    color: _Color, image: _Image | None, style: _Style | None,
) -> str | None: ...
def render_shape(
    properties_xml: str, style_xml: str, width: float, height: float,
    color: _Color, image: _Image | None, style: _Style | None,
) -> str | None: ...
def render_text_fill(fill_xml: str, id: str, color: _Color) -> tuple[str, str] | None: ...
def render_ink(xml: str, width: float, height: float) -> str | None: ...
def normalize_raster(source: str) -> str | None: ...
