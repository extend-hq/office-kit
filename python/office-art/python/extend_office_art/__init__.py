"""Render Office pictures, shapes, text fills and ink to SVG.

Drawings refer to theme colors, images and styles stored elsewhere in their
document, so the caller passes resolvers for them. Unsupported or unchanged
artwork returns ``None``. Exceptions raised by a resolver are passed on.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from typing import Any

from . import _native

__all__ = [
    "__version__", "normalize_raster", "render_ink", "render_picture", "render_shape", "render_text_fill",
]
__version__: str = _native.__version__

ColorResolver = Callable[[str], "str | tuple[str, float] | None"]
ImageResolver = Callable[[str], "str | None"]
StyleResolver = Callable[[str, int, str], "str | None"]


def _decode(art: str | None) -> dict[str, Any] | None:
    return None if art is None else json.loads(art)


def render_picture(
    xml: str,
    source: str,
    width: float,
    height: float,
    *,
    resolve_color: ColorResolver,
    resolve_image: ImageResolver | None = None,
    resolve_style: StyleResolver | None = None,
) -> dict[str, Any] | None:
    """Render a DrawingML picture, given its image as a data URI.

    ``resolve_color`` receives a DrawingML color element and returns
    ``"#RRGGBB"``, a ``(color, opacity)`` pair or ``None``. The result has the
    ``svg`` and its ``paintBounds``.
    """
    return _decode(_native.render_picture(xml, source, width, height, resolve_color, resolve_image, resolve_style))


def render_shape(
    properties_xml: str,
    style_xml: str,
    width: float,
    height: float,
    *,
    resolve_color: ColorResolver,
    resolve_image: ImageResolver | None = None,
    resolve_style: StyleResolver | None = None,
) -> dict[str, Any] | None:
    """Render shape or connector properties, without their text."""
    return _decode(
        _native.render_shape(properties_xml, style_xml, width, height, resolve_color, resolve_image, resolve_style)
    )


def render_text_fill(fill_xml: str, id: str, *, resolve_color: ColorResolver) -> dict[str, str] | None:
    """Render a text fill to SVG paint ``attributes`` and ``definitions``."""
    fill = _native.render_text_fill(fill_xml, id, resolve_color)
    return None if fill is None else {"attributes": fill[0], "definitions": fill[1]}


def render_ink(xml: str, width: float, height: float) -> dict[str, Any] | None:
    """Render InkML traces."""
    return _decode(_native.render_ink(xml, width, height))


def normalize_raster(source: str) -> str | None:
    """Convert a base64 image data URI, including TIFF, to a PNG data URI."""
    return _native.normalize_raster(source)
