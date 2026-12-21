# Research probes

These files answer narrow capability questions. They are not permanent correctness tests and are intentionally outside Universe package source.

Run the sibling script `scripts/run-source-probes.sh` from any working directory.

Current checkout status: execution is blocked before probe source runs by unrelated active Family/Universe source-index work. The failure is preserved under `../../../../logs/planning/universe/collections/evidence/`.

## Probes

- `01-buffer-vector-smoke.telos` — bounded Buffer and immutable Vector basics.
- `02-range-map-source-tree.telos` — source-level balanced persistent tree precedent.
- `03-product-temporary.telos` — helper product for later disassembly/scalar-replacement inspection.

When the checkout is healthy, preserve raw output rather than editing a probe until it passes. If a probe reveals a real capability gap, record the gap first.
