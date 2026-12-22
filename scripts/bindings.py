"""Check the versions of the npm and Python packages and list unpublished ones.

    python3 scripts/bindings.py check
    python3 scripts/bindings.py pending npm|pypi

Each package publishes the version of the crate it wraps: an npm package the
version of its WebAssembly crate, a Python package the version of its parser.
The font package wraps no crate and has its own version.
"""

import argparse
import json
from pathlib import Path
import subprocess
import sys
import tomllib
import urllib.error

from release import fetch

ROOT = Path(__file__).resolve().parent.parent
PACKAGES = {
    "office-art": {"npm": "@extend-ai/office-art", "wasm": "extend-office-art-wasm", "pypi": "extend-office-art", "parser": "extend-office-art"},
    "pages": {"npm": "@extend-ai/pages", "wasm": "extend-pages-wasm", "pypi": "extend-pages", "parser": "extend-pages"},
    "slides": {"npm": "@extend-ai/slides", "wasm": "extend-slides-wasm", "pypi": "extend-slides", "parser": "extend-slides"},
}

# npm packages without a Python counterpart, built outside packages/build.mjs.
NPM_ONLY = {
    "office-charts": {"npm": "@extend-ai/office-charts", "wasm": "extend-office-charts-wasm", "manifest": "package.json"},
    "office-fonts": {"npm": "@extend-ai/office-fonts", "wasm": None, "manifest": "packages/office-fonts/package.json"},
}


def workspace_versions():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"], cwd=ROOT, text=True,
    ))
    return {package["name"]: package["version"] for package in metadata["packages"]}


def npm_manifest(name):
    path = NPM_ONLY[name]["manifest"] if name in NPM_ONLY else f"packages/{name}/package.json"
    return json.loads((ROOT / path).read_text())


def python_project(name):
    return tomllib.loads((ROOT / "python" / name / "pyproject.toml").read_text())


def python_manifest(name):
    return tomllib.loads((ROOT / "python" / name / "Cargo.toml").read_text())


def problems(versions):
    found = []
    for name, package in (PACKAGES | NPM_ONLY).items():
        npm = npm_manifest(name)
        if npm["name"] != package["npm"]:
            found.append(f"packages/{name} must be named {package['npm']}.")
        if package["wasm"] and npm["version"] != versions[package["wasm"]]:
            found.append(f"{package['npm']} {npm['version']} must match {package['wasm']} {versions[package['wasm']]}.")
    for name, package in PACKAGES.items():
        project = python_project(name)
        if project["project"]["name"] != package["pypi"]:
            found.append(f"python/{name} must be named {package['pypi']}.")
        module = package["pypi"].replace("-", "_") + "._native"
        if project["tool"]["maturin"]["module-name"] != module:
            found.append(f"python/{name} must build {module}.")
        parser = versions[package["parser"]]
        manifest = python_manifest(name)
        if manifest["package"]["name"] != package["parser"] + "-python":
            found.append(f"python/{name} must build the {package['parser']}-python crate.")
        if manifest["package"]["version"] != parser:
            found.append(f"python/{name} {manifest['package']['version']} must match {package['parser']} {parser}.")
        requirement = manifest["dependencies"][package["parser"]]["version"]
        if requirement != f"={parser}":
            found.append(f"python/{name} must pin {package['parser']} ={parser}, not {requirement}.")
    return found


def published(registry, name):
    package = (PACKAGES | NPM_ONLY)[name]
    if registry == "npm":
        url = f"https://registry.npmjs.org/{package['npm'].replace('/', '%2f')}/{npm_manifest(name)['version']}"
    else:
        url = f"https://pypi.org/pypi/{package['pypi']}/{python_manifest(name)['package']['version']}/json"
    try:
        fetch(url)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return False
        raise
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mode", choices=["check", "pending"])
    parser.add_argument("registry", nargs="?", choices=["npm", "pypi"])
    arguments = parser.parse_args()
    if found := problems(workspace_versions()):
        sys.exit("\n".join(found))
    if arguments.mode == "check":
        subprocess.run(
            ["cargo", "metadata", "--locked", "--format-version=1", "--manifest-path", "python/Cargo.toml"],
            cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
        )
        print("Package versions match their crates: " + ", ".join(PACKAGES))
        return
    if not arguments.registry:
        parser.error("pending needs a registry: npm or pypi")
    names = PACKAGES | NPM_ONLY if arguments.registry == "npm" else PACKAGES
    print(json.dumps([name for name in names if not published(arguments.registry, name)]))


if __name__ == "__main__":
    main()
