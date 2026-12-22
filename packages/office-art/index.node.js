import { readFile } from "node:fs/promises";
import init, * as bindings from "./generated/extend_ai_office_art.js";
import { createLoader } from "./loader.js";

export const loadOfficeArt = createLoader(
  init,
  bindings,
  () => readFile(new URL("./generated/extend_ai_office_art_bg.wasm", import.meta.url)),
);
