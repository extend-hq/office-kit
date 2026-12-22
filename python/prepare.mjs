// Copies license files into a Python package and writes its third-party
// notices, so that wheels and the sdist carry them:
//   node python/prepare.mjs office-art|pages|slides
import { thirdPartyNotices } from "../browser/notices.mjs";
import { spawnSync } from "node:child_process";
import { copyFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("../", import.meta.url)));
const names = process.argv.slice(2);
if (!names.length || names.some((name) => !["office-art", "pages", "slides"].includes(name))) {
  console.error("Usage: node python/prepare.mjs office-art|pages|slides ...");
  process.exit(2);
}
// Include all supported wheel targets when collecting notices.
const WHEEL_PLATFORMS = [
  "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
  "x86_64-apple-darwin", "aarch64-apple-darwin", "x86_64-pc-windows-msvc",
];
const fetch = spawnSync("cargo", ["fetch", "--locked", "--manifest-path", "python/Cargo.toml"], { cwd: root, stdio: "inherit" });
if (fetch.status !== 0) process.exit(fetch.status ?? 1);
for (const name of names) {
  const directory = resolve(root, "python", name);
  for (const file of ["LICENSE", "FONT-DATA-LICENSE"]) copyFileSync(resolve(root, file), resolve(directory, file));
  writeFileSync(resolve(directory, "THIRD-PARTY-NOTICES.txt"), thirdPartyNotices(root, {
    crate: `extend-${name}-python`,
    manifest: "python/Cargo.toml",
    platform: WHEEL_PLATFORMS,
    dataNotice: "Bundled font data notices are in FONT-DATA-LICENSE.",
  }));
}
