# Evidence index

Evidence in this folder is generated or captured from the live checkout. Preserve blocked/negative results.

- `current-state.txt` — branch/HEAD/toolchain/status summary and recent relevant commits.
- `collection-inventory.txt` — source-level collection/storage/ordering inventory.
- `fanout-model.csv` — deterministic structural B-tree model output; not runtime performance evidence.
- `source-probes-latest.txt` — most recent executable Telos source-probe output.
- `dev-run-blocker.txt` — concise record of the current unrelated Universe-index blocker.
- `source-draft-validation.txt` — current plan/link/Telos-parser/rustfmt validation receipt for architectural source drafts.
- `perf-matrix.csv` — generated 2,592-case C05 workload matrix from `scripts/generate-perf-matrix.py`; declaration only, not performance results.

Regenerate with scripts under `../../../../../plans/universe/collections/scripts/` rather than editing raw evidence to match expectations.
