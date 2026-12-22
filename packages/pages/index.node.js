import { readFile } from "node:fs/promises";
import init, * as bindings from "./generated/extend_ai_pages.js";
import { createLoader } from "./loader.js";

export const loadPages = createLoader(
  init,
  bindings,
  () => readFile(new URL("./generated/extend_ai_pages_bg.wasm", import.meta.url)),
);
