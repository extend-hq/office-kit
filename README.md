# Office Kit

[![CI](https://github.com/extend-hq/office-kit/actions/workflows/check.yml/badge.svg)](https://github.com/extend-hq/office-kit/actions/workflows/check.yml) [![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Rust parsers for Word, PowerPoint and [OpenDocument](docs/opendocument.md) text and presentations, shared Office chart and artwork rendering, and browser WASM bindings. Powers [React DOCX](https://github.com/extend-hq/react-docx), [React XLSX](https://github.com/extend-hq/react-xlsx), and [React PPTX](https://github.com/extend-hq/react-pptx). React XLSX handles workbook parsing and calculation separately.

Rust and Python use hyphens in package names and underscores in imports. For Word, use `extend-pages` and import `extend_pages`. For PowerPoint, use `extend-slides` and import `extend_slides`. The npm packages keep the `@extend-ai` scope.

## Packages

| Crate | Purpose |
| --- | --- |
| [extend-office-charts](crates/extend-office-charts) | Render Office chart definitions to SVG |
| [extend-office-art](crates/extend-office-art) | Render Office pictures, shapes and connectors |
| [extend-office-art-wasm](crates/extend-office-art-wasm) | WebAssembly bindings for Office artwork rendering |
| [extend-odf](crates/extend-odf) | Read OpenDocument packages, styles, text and drawings for the parsers |
| [extend-office-charts-wasm](crates/extend-office-charts-wasm) | WebAssembly bindings for Office chart rendering |
| [extend-pages](crates/extend-pages) | Parse Word documents into a structured document model |
| [extend-pages-wasm](crates/extend-pages-wasm) | WebAssembly bindings for the Word parser |
| [extend-slides](crates/extend-slides) | Parse PowerPoint presentations into a structured slide model |
| [extend-slides-wasm](crates/extend-slides-wasm) | WebAssembly bindings for the PowerPoint parser |

### Install

Use `cargo add extend-pages`, `cargo add extend-slides` or `cargo add extend-office-art` for the native crates. Each binding follows the version of the crate it wraps.

| Package | Install | Wraps |
| --- | --- | --- |
| [`@extend-ai/pages`](packages/pages) | `npm install @extend-ai/pages` | `extend-pages-wasm` |
| [`@extend-ai/slides`](packages/slides) | `npm install @extend-ai/slides` | `extend-slides-wasm` |
| [`@extend-ai/office-art`](packages/office-art) | `npm install @extend-ai/office-art` | `extend-office-art-wasm` |
| [`@extend-ai/office-charts`](browser) | `npm install @extend-ai/office-charts` | `extend-office-charts-wasm` |
| [`@extend-ai/office-fonts`](packages/office-fonts) | `npm install @extend-ai/office-fonts` | Bundled fonts |
| [`extend-pages`](python/pages) | `pip install extend-pages` | `extend-pages` |
| [`extend-slides`](python/slides) | `pip install extend-slides` | `extend-slides` |
| [`extend-office-art`](python/office-art) | `pip install extend-office-art` | `extend-office-art` |

```js
import { loadPages } from "@extend-ai/pages";

const pages = await loadPages();
const { model } = pages.build_doc_model_from_bytes(bytes);
```

```python
import extend_slides

bundle = extend_slides.parse_bundle(open("deck.pptx", "rb").read())
```

The browser chart package exposes `@extend-ai/office-charts` and `@extend-ai/office-charts/full`.

```js
import { loadOfficeCharts } from "@extend-ai/office-charts/full";

const renderer = await loadOfficeCharts();
const svg = renderer.renderChart(chartXml, options);
```

The default entry includes 2D bar, line, area and scatter charts; `/full` adds the other supported families. Unsupported layouts can return `null`. [Office fonts](packages/office-fonts) load separately from chart WASM.

## Development

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-pack@0.15.0
cargo test --workspace --locked
cargo check --workspace --locked --target wasm32-unknown-unknown
npm run build:browser
npm run check:browser
npm run build:packages
npm run check:packages
```

Use Rust 1.93.1, Node.js 24 and Python 3.11 or later for the checks above. The browser and parser builds generate WebAssembly and JavaScript in ignored directories. The binding tests create their inputs in memory.

For the [font package](packages/office-fonts), install the Python dependencies in a virtual environment and run `npm run build:fonts` from the repository root. The [release guide](RELEASING.md) covers dependencies, Python wheels and versioning.

| Work | Start here |
| --- | --- |
| Word parsing, source references and serialization | [extend-pages](crates/extend-pages), [structured export](docs/structured-export.md) |
| PowerPoint parsing and slide models | [extend-slides](crates/extend-slides) |
| Shared chart and artwork rendering | [extend-office-charts](crates/extend-office-charts), [extend-office-art](crates/extend-office-art), [art architecture](docs/office-art-architecture.md) |
| Browser loaders and chart WASM | [browser](browser), [chart WASM bindings](crates/extend-office-charts-wasm) |
| npm and Python packages | [npm packages](packages), [Python bindings](python), [version checks](scripts/bindings.py) |
| Benchmarks and visual comparisons | [DOCX parser tools](scripts/parser-benchmark/README.md), [PPTX parser tools](scripts/pptx-benchmark/README.md), [chart tools](scripts/chart-fidelity/README.md), [art tools](scripts/image-fidelity/README.md) |
| Versions and publication from main | [Release guide](RELEASING.md) |

Parser and shared renderer fixes belong here; React layout and interaction changes belong in the viewer repositories. Rust crates and npm packages have independent versions.

## License

[MIT](LICENSE). Bundled dependencies and data have additional [notices](THIRD-PARTY-NOTICES.txt), [font licenses](FONT-DATA-LICENSE), and [map licenses](MAP-DATA-LICENSE); check individual crates for their notices.
