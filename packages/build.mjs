// Builds an npm package from its WebAssembly binding crate:
//   node packages/build.mjs office-art|pages|slides
import { thirdPartyNotices } from "../browser/notices.mjs";
import { spawnSync } from "node:child_process";
import { copyFileSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const PACKAGES = {
  "office-art": { crate: "extend-office-art-wasm", outName: "extend_ai_office_art" },
  pages: { crate: "extend-pages-wasm", outName: "extend_ai_pages" },
  slides: { crate: "extend-slides-wasm", outName: "extend_ai_slides" },
};

const root = resolve(fileURLToPath(new URL("../", import.meta.url)));

export function crateVersion(crate) {
  const result = spawnSync("cargo", ["metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"], {
    cwd: root, encoding: "utf8", maxBuffer: 16 * 1024 * 1024,
  });
  if (result.status !== 0) throw Error(result.stderr || "Cannot read workspace metadata.");
  const pkg = JSON.parse(result.stdout).packages.find((candidate) => candidate.name === crate);
  if (!pkg) throw Error(`Unknown crate ${crate}.`);
  return pkg.version;
}

export function checkVersion(name) {
  const { crate } = PACKAGES[name];
  const manifest = JSON.parse(readFileSync(resolve(root, "packages", name, "package.json"), "utf8"));
  const version = crateVersion(crate);
  if (manifest.version !== version) {
    throw Error(`${manifest.name} ${manifest.version} must match ${crate} ${version}.`);
  }
  return manifest;
}

function build(name) {
  const { crate, outName } = PACKAGES[name];
  checkVersion(name);
  const directory = resolve(root, "packages", name);
  const output = resolve(directory, "generated");
  rmSync(output, { recursive: true, force: true });
  const rustflags = [
    ...(process.env.CARGO_ENCODED_RUSTFLAGS?.split("\x1f") ?? process.env.RUSTFLAGS?.split(/\s+/) ?? []),
    `--remap-path-prefix=${homedir()}=/home/builder`,
    `--remap-path-prefix=${root}=.`,
  ].filter(Boolean).join("\x1f");
  const result = spawnSync(
    "wasm-pack",
    ["build", resolve(root, "crates", crate), "--target", "web", "--release", "--no-pack",
      "--out-dir", output, "--out-name", outName, "--", "--locked"],
    {
      stdio: "inherit",
      env: { ...process.env, CARGO_INCREMENTAL: "0", CARGO_ENCODED_RUSTFLAGS: rustflags },
    },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
  // wasm-pack writes a catch-all .gitignore, which npm would also read as an ignore list.
  rmSync(resolve(output, ".gitignore"), { force: true });
  for (const file of ["LICENSE", "FONT-DATA-LICENSE"]) copyFileSync(resolve(root, file), resolve(directory, file));
  writeFileSync(resolve(directory, "THIRD-PARTY-NOTICES.txt"), thirdPartyNotices(root, {
    crate,
    dataNotice: "Bundled font data notices are in FONT-DATA-LICENSE.",
  }));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const names = process.argv.slice(2);
  if (!names.length || names.some((name) => !PACKAGES[name])) {
    console.error(`Usage: node packages/build.mjs ${Object.keys(PACKAGES).join("|")} ...`);
    process.exit(2);
  }
  for (const name of names) build(name);
}
