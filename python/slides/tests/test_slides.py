from importlib.metadata import version
from pathlib import Path
import subprocess
import sys

import pytest

import extend_slides


@pytest.fixture(scope="module")
def data():
    generator = Path(__file__).resolve().parents[3] / "scripts" / "binding_inputs.py"
    return subprocess.check_output([sys.executable, generator, "slides"])


def test_version_matches_distribution():
    assert extend_slides.__version__ == version("extend-slides")


def test_detect_format(data):
    assert extend_slides.detect_format(data) == "pptx"
    with pytest.raises(ValueError):
        extend_slides.detect_format(b"")


def test_parse_returns_slide_model(data):
    document = extend_slides.parse(data)
    assert document["format"] == "pptx"
    assert document["slides"]


def test_parse_accepts_buffers_and_options(data):
    deferred = extend_slides.parse(bytearray(data), {"deferArtwork": True})
    assert len(deferred["slides"]) == len(extend_slides.parse(data)["slides"])


def test_bundle_exports_to_html(data):
    bundle = extend_slides.parse_bundle(data)
    assert bundle["slides"]
    exported = extend_slides.export({"blocks": bundle["blocks"], "assets": bundle.get("assets", {})})
    assert exported["content"]
    assert isinstance(exported["blockContent"], dict)


def test_rejects_invalid_input(data):
    with pytest.raises(ValueError):
        extend_slides.parse(b"not a presentation")
    with pytest.raises(ValueError, match="Invalid parser options"):
        extend_slides.parse(data, {"deferArtwork": "yes"})
