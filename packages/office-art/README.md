# @extend-ai/office-art

Render Office pictures, shapes, connectors, text fills and ink to SVG in the browser or Node.js. This package contains the [`extend-office-art`](https://github.com/extend-hq/office-kit/tree/main/crates/extend-office-art) Rust renderer compiled to WebAssembly. To parse whole files, use [`@extend-ai/pages`](https://www.npmjs.com/package/@extend-ai/pages) or [`@extend-ai/slides`](https://www.npmjs.com/package/@extend-ai/slides), which already include rendered artwork.

```bash
npm install @extend-ai/office-art
```

```js
import { loadOfficeArt } from "@extend-ai/office-art";

const art = await loadOfficeArt();
const theme = { accent1: "#4472C4" };

const shape = `
<p:spPr>
  <a:prstGeom prst="roundRect"/>
  <a:solidFill><a:schemeClr val="accent1"/></a:solidFill>
</p:spPr>`;

const rendered = art.renderShape(shape, "", 192, 96, {
  resolveColor(xml) {
    const name = /schemeClr val="(\w+)"/.exec(xml)?.[1];
    return theme[name] && { color: theme[name] };
  },
});
console.log(rendered?.svg);
```

| Function | Returns |
| --- | --- |
| `renderPicture(xml, source, width, height, context)` | A picture with its crop, color changes, border and effects. `source` is an image data URI. |
| `renderShape(propertiesXml, styleXml, width, height, context)` | Shape or connector geometry, fill, outline and effects, without text. |
| `renderTextFill(fillXml, id, context)` | SVG `attributes` and `definitions` for a text fill. |
| `renderInk(xml, width, height)` | InkML traces. |
| `normalizeRaster(source)` | A PNG data URI, converted from PNG, JPEG, GIF, BMP, TIFF or WebP. |

Rendered artwork has `svg` and `paintBounds`, in pixels. Unsupported or unchanged artwork returns `undefined`; keep the original image or shape in that case.

Drawings refer to theme colors, images and styles stored elsewhere in the document. `context.resolveColor(xml)` receives a DrawingML color element and returns `{ color, opacity }` or nothing. `resolveImage(relationshipId)` and `resolveStyleReference(kind, index, placeholderXml)` are optional. Errors thrown by a resolver are passed on.

`loadOfficeArt()` instantiates the module once. Browsers and bundlers fetch the `.wasm` file beside the module, and Node.js reads it from disk. Where neither works, such as in edge workers, pass a compiled module, bytes, URL or response: `loadOfficeArt(source)`. The file is exported as `@extend-ai/office-art/extend_ai_office_art_bg.wasm`.

The package is MIT licensed and bundles OFL-licensed font data and third-party code. See `FONT-DATA-LICENSE` and `THIRD-PARTY-NOTICES.txt`.
