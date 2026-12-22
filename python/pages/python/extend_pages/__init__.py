"""Parse Word and OpenDocument text documents into a structured model.

Every function returns plain Python data decoded from the same JSON contract as
the ``extend-pages`` crate. Option and field names use camelCase, as in that
JSON. Invalid input raises ``ValueError``.
"""

from __future__ import annotations

import json
from collections.abc import Mapping
from typing import Any

from . import _native

__all__ = ["__version__", "export", "parse", "parse_bundle"]
__version__: str = _native.__version__

Data = bytes | bytearray | memoryview


def _options(options: Mapping[str, Any] | None) -> str | None:
    return None if options is None else json.dumps(dict(options))


def parse(data: Data, options: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Parse a DOCX, legacy DOC or OpenDocument text file into the document model.

    ``options`` accepts ``include3dModels`` and ``deferArtwork``.
    """
    return json.loads(_native.parse(bytes(data), _options(options)))


def parse_bundle(data: Data, options: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Parse a document into structured blocks, comments, charts and assets.

    ``options`` accepts ``includeWords``, ``include3dModels``, ``includeRevisions``,
    ``includeCharts`` and ``deduplicateAssets``.
    """
    return json.loads(_native.parse_bundle(bytes(data), _options(options)))


def export(request: Mapping[str, Any]) -> dict[str, Any]:
    """Export bundle blocks to HTML, with tables as HTML, Markdown or CSV.

    ``request`` holds ``blocks`` and optionally ``assets``, ``revisionInlines``
    and ``options`` from :func:`parse_bundle`. The result has the combined
    ``content`` and ``blockContent`` keyed by block ID.
    """
    return json.loads(_native.export(json.dumps(dict(request))))
