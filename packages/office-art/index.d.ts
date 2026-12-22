import type * as Bindings from "./generated/extend_ai_office_art.js";

export type OfficeArt = Omit<typeof Bindings, "default" | "initSync">;

/**
 * Instantiates the WebAssembly module once and resolves to its functions.
 * Without a source, browsers and bundlers fetch the .wasm file beside the
 * module and Node.js reads it from disk. Pass a compiled module, bytes, a
 * URL or a response where neither works, such as in edge workers.
 */
export function loadOfficeArt(source?: Bindings.InitInput | Promise<Bindings.InitInput>): Promise<OfficeArt>;
export type { ArtContext, PaintBounds, RenderedArt, ResolvedColor, TextFill } from "./generated/extend_ai_office_art.js";
