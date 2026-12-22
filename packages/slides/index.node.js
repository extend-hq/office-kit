import { readFile } from "node:fs/promises";
import init, * as bindings from "./generated/extend_ai_slides.js";
import { createLoader } from "./loader.js";

export const loadSlides = createLoader(
  init,
  bindings,
  () => readFile(new URL("./generated/extend_ai_slides_bg.wasm", import.meta.url)),
);
