import init, * as bindings from "./generated/extend_ai_office_art.js";
import { createLoader } from "./loader.js";

// Without a source, the generated module fetches the .wasm file beside it.
export const loadOfficeArt = createLoader(init, bindings, () => undefined);
