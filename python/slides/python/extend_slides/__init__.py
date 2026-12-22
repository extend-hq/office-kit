"""Parse PowerPoint and OpenDocument presentations into a structured model.

Every function returns plain Python data decoded from the same JSON contract as
the ``extend-slides`` crate. Option and field names use camelCase, as in that
JSON. Invalid input raises ``ValueError``.
"""

from __future__ import annotations

import json
from collections.abc import Mapping
from typing import Any, Literal

from . import _native

__all__ = ["__version__", "detect_format", "export", "parse", "parse_bundle"]
__version__: str = _native.__version__

Data = bytes | bytearray | memoryview


def _options(options: Mapping[str, Any] | None) -> str | None:
    return None if options is None else json.dumps(dict(options))


def detect_format(data: Data) -> Literal["pptx", "ppt", "odp", "odg"]:
    """Name the presentation format of the bytes."""
    return _native.detect_format(bytes(data))  # type: ignore[return-value]


def parse(data: Data, options: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Parse a PPTX, legacy PPT, ODP or ODG file into the slide model.

    ``options`` accepts ``include3dModels`` and ``deferArtwork``.
    """
    return json.loads(_native.parse(bytes(data), _options(options)))


def parse_bundle(data: Data, options: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Parse a presentation into slide manifests, blocks, comments, charts and assets."""
    return json.loads(_native.parse_bundle(bytes(data), _options(options)))


def export(request: Mapping[str, Any]) -> dict[str, Any]:
    """Export bundle blocks to HTML, with tables as HTML, Markdown or CSV.

    ``request`` holds ``blocks`` and optionally ``assets`` and ``options`` from
    :func:`parse_bundle`. The result has the combined ``content`` and
    ``blockContent`` keyed by block ID.
    """
    return json.loads(_native.export(json.dumps(dict(request))))
