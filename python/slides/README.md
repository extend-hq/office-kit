# extend-slides

by Extend

Parse PowerPoint (`.pptx`, legacy `.ppt`) and OpenDocument (`.odp`, `.odg`) presentations into a structured slide model, extract source-grounded blocks, and export them to HTML. This package wraps the [`extend-slides`](https://github.com/extend-hq/office-kit/tree/main/crates/extend-slides) Rust crate; parsing runs natively and releases the interpreter lock.

```bash
python -m pip install extend-slides
```

```python
from pathlib import Path

import extend_slides

data = Path("deck.pptx").read_bytes()

print(extend_slides.detect_format(data))  # "pptx"
document = extend_slides.parse(data)
bundle = extend_slides.parse_bundle(data)
html = extend_slides.export({"blocks": bundle["blocks"], "assets": bundle.get("assets", {})})
```

| Function | Returns |
| --- | --- |
| `detect_format(data)` | `"pptx"`, `"ppt"`, `"odp"` or `"odg"`. |
| `parse(data, options=None)` | The slide model. Options: `include3dModels`, `deferArtwork`. |
| `parse_bundle(data, options=None)` | Slide manifests, blocks, comments, and optionally charts and deduplicated assets. |
| `export(request)` | Combined `content` and per-block `blockContent`, with tables as HTML, Markdown or CSV. |

Results are plain dictionaries and lists decoded from the crate's JSON contract, so field and option names are camelCase. See the [presentation export contract](https://github.com/extend-hq/office-kit/blob/main/docs/pptx-structured-export.md) for the bundle and export fields. Invalid files, options and requests raise `ValueError`.

Wheels support CPython 3.10 and later on Linux, macOS and Windows. The package is MIT licensed and bundles OFL-licensed font data and third-party Rust code; see `FONT-DATA-LICENSE` and `THIRD-PARTY-NOTICES.txt` in the distribution.
