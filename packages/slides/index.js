import init, * as bindings from "./generated/extend_ai_slides.js";
import { createLoader } from "./loader.js";

// Without a source, the generated module fetches the .wasm file beside it.
export const loadSlides = createLoader(init, bindings, () => undefined);
