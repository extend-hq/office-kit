# @extend-ai/slides

Parse PowerPoint (`.pptx`, legacy `.ppt`) and OpenDocument (`.odp`, `.odg`) presentations in the browser or Node.js. Get a structured slide model, extract blocks, and export them to HTML. This package contains the [`extend-slides`](https://github.com/extend-hq/office-kit/tree/main/crates/extend-slides) Rust parser compiled to WebAssembly.

```bash
npm install @extend-ai/slides
```

```js
import { readFile } from "node:fs/promises";
import { loadSlides } from "@extend-ai/slides";

const slides = await loadSlides();
const bytes = await readFile("deck.pptx");

const document = slides.parse_presentation(bytes);
const bundle = JSON.parse(slides.parse_presentation_bundle_wasm(bytes, "{}"));
```

| Function | Returns |
| --- | --- |
| `detect_presentation_format(bytes)` | `"pptx"`, `"ppt"`, `"odp"` or `"odg"`. |
| `parse_presentation(bytes, options?)` | The slide model. |
| `parse_presentation_bundle_wasm(bytes, optionsJson)` | Slide manifests, blocks, comments and requested extras, as JSON text. |
| `export_presentation_wasm(requestJson)` | Combined `content` and per-block `blockContent`, as JSON text. |

`new slides.ParsedPresentation(bytes, options)` keeps a parsed file in WebAssembly memory so that artwork can be rendered on demand. Call `free()` when finished with it.

See the [presentation export contract](https://github.com/extend-hq/office-kit/blob/main/docs/pptx-structured-export.md) for options and fields. Invalid files and options throw.

`loadSlides()` instantiates the module once. Browsers and bundlers fetch the `.wasm` file beside the module, and Node.js reads it from disk. Where neither works, such as in edge workers, pass a compiled module, bytes, URL or response: `loadSlides(source)`. The file is exported as `@extend-ai/slides/extend_ai_slides_bg.wasm`.

To display presentations in React, use [`@extend-ai/react-pptx`](https://www.npmjs.com/package/@extend-ai/react-pptx).

The package is MIT licensed and bundles OFL-licensed font data and third-party code. See `FONT-DATA-LICENSE` and `THIRD-PARTY-NOTICES.txt`.
