# ACQ-038b qualification evidence

Selected real-Ecom fresh-store shadow acquisition passed for W1 and E1: **6/6 probes**. Exact frontier sizes were 55 for `query.sortOrders(_,by)`, 95 for `manufacturing.requirements(_,quantity)`, and 69 for `properties.reserveThenReleaseRestoresEverySmallStockState()`.

## Verification

- `final-acquisition-tests.log`: 4 passed, 0 failed.
- `final-roundtrip-test.log`: 1 passed, 0 failed.
- `final-archon-build.log`: debug Archon build passed with `perf-observability`.
- `ecom-final-w1/`: minimal W1 probe and report.
- `ecom-final/`: W1 plus E1 matrix, detailed reports, and probe output.
- `debug-binary-final.sha256`: final debug executable digest.
- `universe-before-final-build.sha256` and `universe-after-final-build.sha256`: repository Universe digest, unchanged at `d5b6d06fdc98dfbdf1febcb8c705aeb64b782d90ec56056d8c67a853b459743d`.
- `retained-universe-final.sha256`: retained fixture digest `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Each probe reconstructed the checked body into an independent `TypeStore` and installed it through the shadow receiver's acquisition publication path. The receiver's dependency authority was copied from the producer for this diagnostic. An explicit real-Ecom provider invocation counter, receiving-generation dependency reconstruction, persistent cross-process transport, and release cost qualification remain open.

Earlier failed probes are retained alongside the successful runs to preserve the diagnosis history. No release executable or Universe artifact was replaced.
