import init, * as bindings from "./generated/extend_ai_pages.js";
import { createLoader } from "./loader.js";

// Without a source, the generated module fetches the .wasm file beside it.
export const loadPages = createLoader(init, bindings, () => undefined);
