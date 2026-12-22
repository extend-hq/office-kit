# extend-office-art

by Extend

Render Office pictures, shapes, connectors, text fills and ink to SVG. This package wraps the [`extend-office-art`](https://github.com/extend-hq/office-kit/tree/main/crates/extend-office-art) Rust crate. To parse whole files, use [`extend-pages`](https://pypi.org/project/extend-pages/) or [`extend-slides`](https://pypi.org/project/extend-slides/), which already include rendered artwork.

```bash
python -m pip install extend-office-art
```

```python
import extend_office_art

theme = {"accent1": "#4472C4"}


def resolve_color(xml):
    return next((color for name, color in theme.items() if f'val="{name}"' in xml), None)


shape = """
<p:spPr>
  <a:prstGeom prst="roundRect"/>
  <a:solidFill><a:schemeClr val="accent1"/></a:solidFill>
</p:spPr>
"""
art = extend_office_art.render_shape(shape, "", 192, 96, resolve_color=resolve_color)
svg = art["svg"]
```

| Function | Returns |
| --- | --- |
| `render_picture(xml, source, width, height, *, resolve_color, ...)` | A picture with its crop, color changes, border and effects. `source` is an image data URI. |
| `render_shape(properties_xml, style_xml, width, height, *, resolve_color, ...)` | Shape or connector geometry, fill, outline and effects, without text. |
| `render_text_fill(fill_xml, id, *, resolve_color)` | SVG `attributes` and `definitions` for a text fill. |
| `render_ink(xml, width, height)` | InkML traces. |
| `normalize_raster(source)` | A PNG data URI, converted from PNG, JPEG, GIF, BMP, TIFF or WebP. |

Rendered artwork is a dictionary with `svg` and `paintBounds`, in pixels. Unsupported or unchanged artwork returns `None`; keep the original image or shape in that case.

Drawings refer to theme colors, images and styles stored elsewhere in the document. `resolve_color(xml)` receives a DrawingML color element and returns `"#RRGGBB"`, a `(color, opacity)` pair or `None`. `resolve_image(relationship_id)` returns a data URI, and `resolve_style(kind, index, placeholder_xml)` returns the DrawingML for a `"fill"`, `"line"` or `"effect"` theme style. Exceptions raised by a resolver are passed on.

Wheels support CPython 3.10 and later on Linux, macOS and Windows. The package is MIT licensed and bundles OFL-licensed font data and third-party code; see `FONT-DATA-LICENSE` and `THIRD-PARTY-NOTICES.txt` in the distribution.
