# @extend-ai/pages

Parse Word (`.docx`, legacy `.doc`) and OpenDocument text (`.odt`) files in the browser or Node.js. Get an editable document model, extract structured blocks, export them to HTML, and save the model as DOCX. This package contains the [`extend-pages`](https://github.com/extend-hq/office-kit/tree/main/crates/extend-pages) Rust parser compiled to WebAssembly.

```bash
npm install @extend-ai/pages
```

```js
import { readFile } from "node:fs/promises";
import { loadPages } from "@extend-ai/pages";

const pages = await loadPages();
const bytes = await readFile("report.docx");

const bundle = JSON.parse(pages.parse_document_bundle_wasm(bytes, "{}"));
const { content } = JSON.parse(pages.export_document_wasm(JSON.stringify({
  blocks: bundle.blocks,
  assets: bundle.assets ?? {},
})));
```

| Function | Returns |
| --- | --- |
| `build_doc_model_from_bytes(bytes, options?)` | The document `model` and its source `package`. |
| `serialize_docx_wasm(model, package)` | DOCX bytes for an edited model. |
| `parse_document_bundle_wasm(bytes, optionsJson)` | Blocks, comments and requested extras, as JSON text. |
| `export_document_wasm(requestJson)` | Combined `content` and per-block `blockContent`, as JSON text. |

See the [structured export contract](https://github.com/extend-hq/office-kit/blob/main/docs/structured-export.md) for options and fields. Invalid files and options throw.

`loadPages()` instantiates the module once. Browsers and bundlers fetch the `.wasm` file beside the module, and Node.js reads it from disk. Where neither works, such as in edge workers, pass a compiled module, bytes, URL or response: `loadPages(source)`. The file is exported as `@extend-ai/pages/extend_ai_pages_bg.wasm`.

To display documents in React, use [`@extend-ai/react-docx`](https://www.npmjs.com/package/@extend-ai/react-docx).

The package is MIT licensed and bundles OFL-licensed font data and third-party code. See `FONT-DATA-LICENSE` and `THIRD-PARTY-NOTICES.txt`.
