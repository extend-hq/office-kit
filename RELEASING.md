# Publishing

Pull requests and pushes to `main` run checks only. To publish to a registry, manually run the corresponding workflow on `main` in `extend-hq/office-kit` and clear **dry_run**. The default is a dry run. Configure trusted publishers and environments before the first release.

## Rust crates

CI and both release scripts check that workspace crates and their Office dependencies use the [current package names](README.md#packages). Run `python3 scripts/release.py check-workspace` to verify this policy without packaging or contacting a registry.

`extend-pages` and `extend-pages-wasm` share a release version: bump both whenever either package changes. The release check rejects mismatched versions. Other crates have independent Cargo versions. For a change to a crate's packaged source or manifest, bump the version in the same PR and run `cargo update --workspace` to refresh the lockfile. Update local dependency requirements when the new version falls outside their range. Rebuild the browser chart distribution when its Rust renderer or bindings change.

On pull requests and pushes affecting the Rust workspace, CI packages the workspace and compares each existing version with its verified crates.io archive. Changing published contents without changing the version fails the check and lists the differing paths. The comparison ignores Cargo's checkout metadata, original unnormalized manifest and generated library lockfile.

During a release, native and WebAssembly checks run before Cargo publishes pending crates in dependency order. Cargo waits for dependencies to appear in the index before uploading their dependents. A retry skips completed uploads. To verify a clean checkout locally, run `python3 scripts/release.py dry-run`. To recover an interrupted release, run **Release crates** on `main` with the dry-run option cleared.

Configure a crates.io trusted publisher for each crate with repository owner `extend-hq`, repository `office-kit`, workflow `release.yml` and environment `crates-io`. Restrict that GitHub environment to `main`. Publish the first version of each new crate with an API token that permits creating those crate names (crates.io accepts five new crates at once, then one every ten minutes; run the publish command again to continue), then register this publisher under each crate's crates.io settings. Configure the new names before relying on the automated release workflow.

This workflow uses the Cargo project's short-lived publisher credentials and serial release jobs, together with the branch and manifest triggers used in the Leo workspace. See the [Cargo release workflow](https://github.com/rust-lang/cargo/blob/master/.github/workflows/release.yml), [Leo release workflow](https://github.com/ProvableHQ/leo/blob/master/.github/workflows/publish-crates.yml) and [crates.io trusted publishing guide](https://crates.io/docs/trusted-publishing).

## npm and Python packages

| Package | Registry | Version follows | Workflow |
| --- | --- | --- | --- |
| `@extend-ai/office-art` | npm | `extend-office-art-wasm` | `npm-release.yml` |
| `@extend-ai/office-charts` | npm | `extend-office-charts-wasm` | `npm-release.yml` |
| `@extend-ai/office-fonts` | npm | its own version | `npm-release.yml` |
| `@extend-ai/pages` | npm | `extend-pages-wasm` | `npm-release.yml` |
| `@extend-ai/slides` | npm | `extend-slides-wasm` | `npm-release.yml` |
| `extend-office-art` | PyPI | `extend-office-art` | `python-release.yml` |
| `extend-pages` | PyPI | `extend-pages` | `python-release.yml` |
| `extend-slides` | PyPI | `extend-slides` | `python-release.yml` |

Match each npm version to its WebAssembly crate in `packages/<name>/package.json`, or in the root `package.json` for `@extend-ai/office-charts`. Match each Python version to its native parser in `python/<name>/Cargo.toml` and pin that parser with `=`. Refresh the Python lockfile with `cargo update --workspace --manifest-path python/Cargo.toml`. Run `python3 scripts/bindings.py check` to verify the package names, imports, versions and pins.

The Python bindings are a separate Cargo workspace under `python/`, because PyO3 needs a Python interpreter, which the root workspace's WebAssembly checks do not have. Each package builds one abi3 wheel per platform for CPython 3.10 and later.

To build and check locally:

```bash
node packages/build.mjs office-art pages slides
node packages/check.mjs office-art pages slides
node python/prepare.mjs office-art pages slides
maturin build --manifest-path python/office-art/Cargo.toml --release --locked --out python/office-art/dist
maturin build --manifest-path python/pages/Cargo.toml --release --locked --out python/pages/dist
maturin build --manifest-path python/slides/Cargo.toml --release --locked --out python/slides/dist
python -m pip install python/office-art/dist/*.whl python/pages/dist/*.whl python/slides/dist/*.whl pytest
python -m pytest python/office-art/tests python/pages/tests python/slides/tests
```

The build scripts copy `LICENSE` and `FONT-DATA-LICENSE` into each package and write its `THIRD-PARTY-NOTICES.txt` from the Cargo dependency graph, including vendored `third-party/` notices. These copies are git-ignored and regenerated for every build. A build fails when a bundled dependency's published crate includes no license text. Vendor that crate's upstream license under `third-party/licenses/`, with a `SOURCE.md` that records its repository, tag, commit and file, and map the crate version to it in `browser/notices.mjs`.

The npm and PyPI workflows build and test every package before any upload. A manual release skips versions that are already on the registry. The Python wheels and source archives use the import name as their filename prefix, such as `extend_pages-`. Scoped npm tarballs use `extend-ai-<name>-`.

Both registries use trusted publishing, so the workflows hold no tokens. Create GitHub environments named `npm` and `pypi` and restrict them to `main`.

- **PyPI:** add a pending publisher for each of `extend-office-art`, `extend-pages` and `extend-slides`, with owner `extend-hq`, repository `office-kit`, workflow `python-release.yml` and environment `pypi`. The first publish creates the project.
- **npm:** the `@extend-ai` scope must allow the publishing account. In each package's settings, add a trusted publisher with organization `extend-hq`, repository `office-kit`, workflow `npm-release.yml` and environment `npm`. If npm does not offer these settings for a package that has never been published, build it as above and publish its first version from a maintainer account with `npm publish ./packages/<name> --access public` (`npm publish . --access public` for the charts package), then add the publisher. Trusted publishing needs npm 11.5.1 or later; the workflow installs it. The `repository.url` in each `package.json` must name this repository exactly.

## Browser distribution

Each published crate also gets a GitHub release named `<crate>-v<version>`, with its `.crate` archive, registry link, API documentation and source link. The release workflow creates these after Cargo finishes publishing. To recover missing GitHub releases from a packaged checkout, run `python3 scripts/github_releases.py`.

Install the WebAssembly target with `rustup target add wasm32-unknown-unknown` and the packaging tool with `cargo install --locked wasm-pack@0.15.0`. The same package is published to npm. After a browser package change, update its `package.json` version, rebuild with `npm run build:browser`, and check with `npm run check:browser`. Push a `charts-browser-v<version>` tag pointing to a commit on `main`. The browser release workflow verifies the tag, builds both variants from source, packs the JS, types and WASM, and attaches the tarball to that release.

## Shared Office fonts

From the repository root, run `python3 -m pip install fonttools==4.68.0 brotli==1.2.1` in a virtual environment, then `npm run build:fonts` and `npm pack ./packages/office-fonts --dry-run`. The build produces the WOFF2 files, lazy modules, CSS and Fontconfig configuration from the bundled TTFs. Keep generated web assets out of version control.

The shared font package is published to npm and attached to GitHub Releases. Bump `packages/office-fonts/package.json` when its packaged contents change, validate the package, and push an `office-fonts-v<version>` tag on `main`. The font release workflow regenerates the web assets and attaches the packed package. React viewers install it from npm, then bundle the selected lazy font chunks and redistribution notices.
