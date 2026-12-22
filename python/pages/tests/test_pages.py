from importlib.metadata import version
from pathlib import Path
import subprocess
import sys

import pytest

import extend_pages


@pytest.fixture(scope="module")
def data():
    generator = Path(__file__).resolve().parents[3] / "scripts" / "binding_inputs.py"
    return subprocess.check_output([sys.executable, generator, "pages"])


def test_version_matches_distribution():
    assert extend_pages.__version__ == version("extend-pages")


def test_parse_returns_document_model(data):
    model = extend_pages.parse(data)
    assert model["nodes"]
    assert "metadata" in model


def test_parse_accepts_buffers_and_options(data):
    deferred = extend_pages.parse(memoryview(bytearray(data)), {"deferArtwork": True})
    assert len(deferred["nodes"]) == len(extend_pages.parse(data)["nodes"])


def test_bundle_exports_to_html(data):
    bundle = extend_pages.parse_bundle(data, {"includeWords": True})
    assert bundle["blocks"]
    exported = extend_pages.export({"blocks": bundle["blocks"], "assets": bundle.get("assets", {})})
    assert exported["content"]
    assert isinstance(exported["blockContent"], dict)


def test_rejects_invalid_input(data):
    with pytest.raises(ValueError):
        extend_pages.parse(b"not a document")
    with pytest.raises(ValueError, match="Invalid parser options"):
        extend_pages.parse(data, {"deferArtwork": "yes"})
    with pytest.raises(ValueError, match="Invalid export request"):
        extend_pages.export({"blocks": "none"})
