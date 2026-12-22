import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { checkVersion, PACKAGES } from "./build.mjs";

const root = resolve(fileURLToPath(new URL("../", import.meta.url)));

function buildInput(name) {
  const python = process.env.PYTHON || (process.platform === "win32" ? "python" : "python3");
  return execFileSync(python, [resolve(root, "scripts/binding_inputs.py"), name]);
}

const smoke = {
  async "office-art"({ loadOfficeArt }) {
    const art = await loadOfficeArt();
    assert.equal(await loadOfficeArt(), art);
    const shape = '<p:spPr><a:prstGeom prst="rect"/><a:solidFill><a:schemeClr val="accent1"/></a:solidFill></p:spPr>';
    const colors = [];
    const context = {
      resolveColor(xml) {
        colors.push(xml);
        return { color: "#123456", opacity: 0.5 };
      },
    };
    const { svg } = art.renderShape(shape, "", 96, 48, context);
    assert.match(svg, /^<svg\b.*#123456/s);
    assert.match(colors[0], /accent1/);
    assert.match(art.renderTextFill('<a:solidFill><a:schemeClr val="accent1"/></a:solidFill>', "fill", context).attributes, /#123456/);
    assert.throws(() => art.renderShape(shape, "", 96, 48, { resolveColor() { throw new RangeError("no theme"); } }), RangeError);
    assert.throws(() => art.renderShape(shape, "", 96, 48, { resolveColor: () => 7 }));
    const ink = '<inkml:ink xmlns:inkml="http://www.w3.org/2003/InkML"><inkml:trace>0 0, 100 100, 200 50</inkml:trace></inkml:ink>';
    assert.match(art.renderInk(ink, 96, 48).svg, /^<svg\b/);
    assert.equal(art.renderInk("<invalid/>", 96, 48), undefined);
    const gif = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";
    assert.match(art.normalizeRaster(gif), /^data:image\/png;base64,/);
  },
  async pages({ loadPages }) {
    const pages = await loadPages();
    assert.equal(await loadPages(), pages);
    const bytes = buildInput("pages");
    const { model, package: source } = pages.build_doc_model_from_bytes(bytes);
    assert.ok(model.nodes.length > 0, "the document model has no nodes");
    const bundle = JSON.parse(pages.parse_document_bundle_wasm(bytes, "{}"));
    assert.ok(bundle.blocks.length > 0, "the bundle has no blocks");
    const saved = pages.serialize_docx_wasm(model, source);
    assert.equal(Buffer.from(saved.subarray(0, 2)).toString(), "PK");
    assert.throws(() => pages.parse_docx_wasm(new Uint8Array([1, 2, 3])));
  },
  async slides({ loadSlides }) {
    const slides = await loadSlides();
    assert.equal(await loadSlides(), slides);
    const bytes = buildInput("slides");
    assert.equal(slides.detect_presentation_format(bytes), "pptx");
    const document = slides.parse_presentation(bytes);
    assert.ok(document.slides.length > 0, "the presentation has no slides");
    const bundle = JSON.parse(slides.parse_presentation_bundle_wasm(bytes, "{}"));
    assert.equal(bundle.slides.length, document.slides.length);
    const handle = new slides.ParsedPresentation(bytes, undefined);
    assert.equal(handle.document().slides.length, document.slides.length);
    handle.free();
    assert.throws(() => slides.parse_presentation(new Uint8Array([1, 2, 3])));
  },
};

async function check(name) {
  const manifest = checkVersion(name);
  const directory = resolve(root, "packages", name);
  const entries = manifest.exports["."];
  for (const target of [entries.node, entries.default, entries.types, ...Object.values(manifest.exports).filter((value) => typeof value === "string")]) {
    assert.ok(existsSync(resolve(directory, target)), `${manifest.name} exports missing ${target}; run node packages/build.mjs ${name}`);
  }
  await smoke[name](await import(pathToFileURL(resolve(directory, entries.node))));

  const pack = spawnSync("npm", ["pack", "--dry-run", "--json", "--ignore-scripts"], { cwd: directory, encoding: "utf8" });
  assert.equal(pack.status, 0, pack.stderr);
  const packed = new Set(JSON.parse(pack.stdout)[0].files.map((file) => file.path));
  for (const file of manifest.files) assert.ok(packed.has(file), `${manifest.name} would not publish ${file}`);
  assert.ok(packed.has("README.md"), `${manifest.name} has no README`);
  const notices = readFileSync(resolve(directory, "THIRD-PARTY-NOTICES.txt"), "utf8");
  assert.match(notices, new RegExp(`^Scope: non-development Cargo dependencies of ${PACKAGES[name].crate} `));
  for (const crate of [PACKAGES[name].crate, PACKAGES[name].crate.replace(/-wasm$/, "")]) {
    const vendored = resolve(root, "crates", crate, "third-party");
    if (!existsSync(vendored)) continue;
    for (const file of readdirSync(vendored)) {
      const first = readFileSync(resolve(vendored, file), "utf8").trim().split("\n")[0];
      assert.ok(notices.includes(first), `${manifest.name} notices omit ${crate}/third-party/${file}`);
    }
  }
  console.log(`${manifest.name} ${manifest.version}: ok (${packed.size} files)`);
}

const names = process.argv.slice(2);
if (!names.length || names.some((name) => !smoke[name])) {
  console.error(`Usage: node packages/check.mjs ${Object.keys(smoke).join("|")} ...`);
  process.exit(2);
}
for (const name of names) await check(name);
