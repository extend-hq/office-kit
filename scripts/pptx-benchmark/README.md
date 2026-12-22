# PowerPoint parser benchmark

Run from the repository root. Generated inputs, native output, digests, profiles and reports stay under `output/pptx-benchmark-20261106/`. Source fixtures are fetched at pinned public repository commits; packages are content-hash deduplicated. The corpus is a regression suite, not a production prevalence sample.

```sh
python3 scripts/pptx-benchmark/download.py
uv venv output/pptx-benchmark-20261106/venv --python 3.12
uv pip install --python output/pptx-benchmark-20261106/venv/bin/python -r scripts/pptx-benchmark/requirements.txt
cargo build --release --locked --manifest-path scripts/pptx-benchmark/Cargo.toml
python3 scripts/pptx-benchmark/run.py --phase comparison
python3 scripts/pptx-benchmark/run.py --phase legacy --legacy
python3 scripts/pptx-benchmark/assess.py comparison
output/pptx-benchmark-20261106/venv/bin/python scripts/pptx-benchmark/report.py comparison
python3 -m http.server 8776 --bind 127.0.0.1 --directory output/pptx-benchmark-20261106/report
```

Use a new phase name after changing a parser, dependency, timed adapter or executable. A phase resumes its existing records; do not mix identities. Current corpus/scorer hashes and dependency locks belong with the report. Native timings include complete production parsing and corresponding native model/IR construction. Python-pptx additionally materializes the fields used by the benchmark, because its object model is lazy. MarkItDown uses the dedicated PPTX converter without OCR or an LLM.

Five warm samples average 1–10 parses after one cold parse. Reads, imports, process launch, explicit destruction, reference construction, hashing and output serialization are outside the warm timer. Python GC may run during timed work. Run timing jobs sequentially after builds, accuracy checks and other owned CPU work finish. Save raw samples, load averages, failure statuses, source identity and executable hashes. Source drawing-tree order is the ordered-text reference, not a claim about human reading order.

The independent reference reads ZIP and XML with Python's standard library and verifies CRCs. It covers literal slide text, table structure, explicit formatting, note-body text, classic chart caches and explicit top-level frames. Failures count as zero on reference-bearing content. Empty reference units do not contribute to macro text scores. Timings use only inputs completed by every compared engine. Raw source-literal precision/F1 remains visible because inherited layout/master text, SmartArt caches and chart expansions can legitimately add text. No reference has been altered to credit parser omissions.

Picture recall matches explicit slide-picture placements to actual retained bytes, preserving multiplicity per slide. Background/style fills, inherited placements and rendered-pixel fidelity are separate scopes. The table-literal metric permits added characters but requires every source non-whitespace character in order within a single one-to-one matched output table. Exact-anchor results remain alongside it. Formatting uses explicitly marked contiguous run five-grams and remains sensitive to segmentation. Native output models without a scored field are explicitly labeled; untouched source/package XML is not credited as parsed semantics.

The Rust runner takes `ENGINE INPUT OUTPUT REPEATS [full]`. `OUTPUT=-` disables serialization and digesting. With an output path, `full_sha256` covers every serialized native field before compacting diagnostic storage, including payloads, XML and SVG. `full` saves the complete output for diagnosing parity failures. The JSON object representation canonicalizes key order; array order is retained. Freeze the runner and dependency graph before optimization.

`spec_inventory.py` inventories all declarations in the locally extracted relevant ECMA schemas; inventory presence does not establish support. The original scores, saved baseline and tuning/holdout split remain immutable during optimization.

For performance changes, `feedback.py --label NAME --stage parity` builds and snapshots a release candidate, then verifies every serialized field and failure status against the frozen baseline. Use `--stage timing --count 15` for tuning. After selecting a candidate, `--stage timing --split holdout --count 0` measures the saved untouched holdout, with interleaved baseline/candidate/Office Oxide runs and a paired bootstrap interval. Do not tune on holdout results.

`semantic_gate.py --label NAME` audits the specific semantic changes in this iteration: valid empty presentations, complete classic-chart series and structured notes. It requires all unrelated output to remain exactly equal, every previously retained chart series to survive, and changed notes/chart caches to match the independent source. Notes retain the existing flattened text and add paragraphs/runs; the adapter reads this structure when present. The reference and original-output scores remain unchanged.

## Additional checks

The relationship, text field, image fallback, comment, table and editing probes generate focused inputs in the output directory. See the [package relationships](../../docs/pptx-packaging.md), [text fields](../../docs/pptx-fields.md), [image selection](../../docs/pptx-images.md), [comments](../../docs/pptx-comments.md), [table grids](../../docs/pptx-tables.md) and [editing metadata](../../docs/pptx-editing.md) contracts for the expected behavior.

Use the [peer runner](peers/README.md) to compare other parsers and the [Apache POI adapter](poi/README.md) to collect an independent reference. Keep input manifests, baselines, renderings and measurement reports in the local output directory.
