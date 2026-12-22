import unittest
import urllib.error
from unittest.mock import patch

import bindings

VERSIONS = {
    "extend-office-art": "0.3.0", "extend-office-art-wasm": "0.3.0", "extend-office-charts-wasm": "0.4.0",
    "extend-pages": "1.2.0", "extend-pages-wasm": "1.2.0",
    "extend-slides": "2.0.1", "extend-slides-wasm": "2.0.0",
}
NPM = {
    "office-art": {"name": "@extend-ai/office-art", "version": "0.3.0"},
    "office-charts": {"name": "@extend-ai/office-charts", "version": "0.4.0"},
    "office-fonts": {"name": "@extend-ai/office-fonts", "version": "7.0.0"},
    "pages": {"name": "@extend-ai/pages", "version": "1.2.0"},
    "slides": {"name": "@extend-ai/slides", "version": "2.0.0"},
}


def manifest(version, pin):
    version, pin = {"office-art": "0.3.0", **version}, {"office-art": "=0.3.0", **pin}
    return lambda name: {
        "package": {"name": f"extend-{name}-python", "version": version[name]},
        "dependencies": {f"extend-{name}": {"version": pin[name]}},
    }


PYTHON = manifest({"pages": "1.2.0", "slides": "2.0.1"}, {"pages": "=1.2.0", "slides": "=2.0.1"})


class BindingVersionTests(unittest.TestCase):
    def test_accepts_versions_matching_their_crates(self):
        with patch.object(bindings, "npm_manifest", NPM.get), patch.object(bindings, "python_manifest", PYTHON):
            self.assertEqual(bindings.problems(VERSIONS), [])

    def test_npm_package_follows_its_webassembly_crate(self):
        with patch.object(bindings, "npm_manifest", {**NPM, "slides": {**NPM["slides"], "version": "2.0.1"}}.get):
            with patch.object(bindings, "python_manifest", PYTHON):
                self.assertEqual(bindings.problems(VERSIONS), [
                    "@extend-ai/slides 2.0.1 must match extend-slides-wasm 2.0.0.",
                ])

    def test_python_package_follows_and_pins_its_parser(self):
        stale = manifest({"pages": "1.1.0", "slides": "2.0.1"}, {"pages": "=1.2.0", "slides": "2.0.1"})
        with patch.object(bindings, "npm_manifest", NPM.get), patch.object(bindings, "python_manifest", stale):
            self.assertEqual(bindings.problems(VERSIONS), [
                "python/pages 1.1.0 must match extend-pages 1.2.0.",
                "python/slides must pin extend-slides =2.0.1, not 2.0.1.",
            ])

    def test_registry_and_import_names_are_checked_independently(self):
        wrong_scope = {**NPM, "pages": {**NPM["pages"], "name": "@extend/pages"}}
        project = bindings.python_project("slides")
        project["project"]["name"] = "extend-ai-slides"
        project["tool"]["maturin"]["module-name"] = "extend_ai_slides._native"
        projects = {"office-art": bindings.python_project("office-art"), "pages": bindings.python_project("pages"), "slides": project}
        with patch.object(bindings, "npm_manifest", wrong_scope.get), patch.object(bindings, "python_manifest", PYTHON):
            with patch.object(bindings, "python_project", projects.get):
                self.assertEqual(bindings.problems(VERSIONS), [
                    "packages/pages must be named @extend-ai/pages.",
                    "python/slides must be named extend-slides.",
                    "python/slides must build extend_slides._native.",
                ])

    def test_pending_queries_the_published_version(self):
        missing = urllib.error.HTTPError("url", 404, "Not Found", None, None)
        with patch.object(bindings, "npm_manifest", NPM.get), patch.object(bindings, "python_manifest", PYTHON):
            with patch.object(bindings, "fetch", side_effect=[None, missing]) as fetch:
                self.assertTrue(bindings.published("npm", "pages"))
                self.assertFalse(bindings.published("pypi", "slides"))
        self.assertEqual([call.args[0] for call in fetch.call_args_list], [
            "https://registry.npmjs.org/@extend-ai%2fpages/1.2.0",
            "https://pypi.org/pypi/extend-slides/2.0.1/json",
        ])


if __name__ == "__main__":
    unittest.main()
