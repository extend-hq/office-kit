import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";

// Pin missing upstream license texts by dependency version for review on upgrades.
const VENDORED_LICENSES = {
  "base64-simd@0.8.0": "third-party/licenses/nugine-simd-0.8.0",
  "vsimd@0.8.0": "third-party/licenses/nugine-simd-0.8.0",
};

export function thirdPartyNotices(root, {
  crate = "extend-office-charts-wasm",
  manifest = "Cargo.toml",
  platform = "wasm32-unknown-unknown",
  dataNotice = "Bundled font and map data notices are in FONT-DATA-LICENSE and MAP-DATA-LICENSE.",
} = {}) {
  const args = ["metadata", "--locked", "--offline", "--all-features", "--format-version", "1", "--manifest-path", manifest];
  for (const triple of [platform ?? []].flat()) args.push("--filter-platform", triple);
  const result = spawnSync("cargo", args, { cwd: root, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  if (result.status !== 0) throw Error(result.stderr || "Cannot read renderer dependency metadata.");
  const metadata = JSON.parse(result.stdout);
  const graph = new Map(metadata.resolve.nodes.map(node => [node.id, node]));
  const reached = new Set();
  const visit = id => {
    if (reached.has(id)) return;
    reached.add(id);
    for (const dependency of graph.get(id)?.deps ?? []) {
      if (dependency.dep_kinds.some(kind => kind.kind !== "dev")) visit(dependency.pkg);
    }
  };
  visit(metadata.packages.find(pkg => pkg.name === crate).id);
  const notices = metadata.packages.filter(pkg => reached.has(pkg.id)).sort((a, b) => a.name.localeCompare(b.name)).map(pkg => {
    const directory = dirname(pkg.manifest_path);
    const extra = pkg.name === "extend-office-art" ? [
      "src/geometry_data/LICENSE.apache-poi", "src/geometry_data/NOTICE.apache-poi",
      "src/geometry_data/LICENSE.ecma", "src/geometry_data/SOURCE.md",
      ...["arimo", "carlito", "tinos", "cousine"].map(family => `src/fonts/${family}/LICENSE`),
    ] : [];
    const discovered = readdirSync(directory, { withFileTypes: true })
      .filter(entry => entry.isFile() && /^(?:licen[cs]e|copying|copyright|notice|unlicense)(?:$|[._-]|s(?:$|[._-]))/i.test(entry.name))
      .map(entry => entry.name).sort();
    const vendored = existsSync(join(directory, "third-party"))
      ? readdirSync(join(directory, "third-party"), { withFileTypes: true })
        .filter(entry => entry.isFile()).map(entry => `third-party/${entry.name}`).sort()
      : [];
    const upstream = VENDORED_LICENSES[`${pkg.name}@${pkg.version}`];
    const external = upstream
      ? readdirSync(join(root, upstream)).sort().map(name => join(root, upstream, name))
      : [];
    const paths = [...new Set([pkg.license_file, ...discovered, ...extra, ...vendored].filter(Boolean))]
      .map(path => join(directory, path)).concat(external);
    const text = paths.map(path => readFileSync(path, "utf8").replace(/\r\n/g, "\n").replace(/[ \t]+$/gm, "")).join("\n\n");
    if (!text.trim()) throw Error(`Missing license text for ${pkg.name} ${pkg.version}.`);
    return `${pkg.name} ${pkg.version}\n${pkg.license ?? ""}\n${pkg.repository ?? ""}\n\n${text}`;
  }).join("\n\n--------------------\n\n").trimEnd() + "\n";
  const platforms = [platform ?? []].flat();
  return `Scope: non-development Cargo dependencies of ${crate} for ${platforms.join(", ") || "every target platform"}, with all features enabled.\n`
    + "This is not a workspace-wide dependency notice inventory.\n"
    + `${dataNotice}\n\n`
    + notices;
}
