# extend-pages

by Extend

Parse Word (`.docx`, legacy `.doc`) and OpenDocument text (`.odt`) files into a structured document model, extract source-grounded blocks, and export them to HTML. This package wraps the [`extend-pages`](https://github.com/extend-hq/office-kit/tree/main/crates/extend-pages) Rust crate; parsing runs natively and releases the interpreter lock.

```bash
python -m pip install extend-pages
```

```python
from pathlib import Path

import extend_pages

data = Path("report.docx").read_bytes()

model = extend_pages.parse(data)
bundle = extend_pages.parse_bundle(data, {"includeWords": True, "includeRevisions": True})
html = extend_pages.export({"blocks": bundle["blocks"], "assets": bundle.get("assets", {})})
print(html["content"])
```

| Function | Returns |
| --- | --- |
| `parse(data, options=None)` | The document model. Options: `include3dModels`, `deferArtwork`. |
| `parse_bundle(data, options=None)` | Blocks, comments, and optionally words, revisions, charts and deduplicated assets. |
| `export(request)` | Combined `content` and per-block `blockContent`, with tables as HTML, Markdown or CSV. |

Results are plain dictionaries and lists decoded from the crate's JSON contract, so field and option names are camelCase. See the [structured export contract](https://github.com/extend-hq/office-kit/blob/main/docs/structured-export.md) for the bundle and export fields. Invalid files, options and requests raise `ValueError`.

Wheels support CPython 3.10 and later on Linux, macOS and Windows. The package is MIT licensed and bundles OFL-licensed font data and third-party Rust code; see `FONT-DATA-LICENSE` and `THIRD-PARTY-NOTICES.txt` in the distribution.
