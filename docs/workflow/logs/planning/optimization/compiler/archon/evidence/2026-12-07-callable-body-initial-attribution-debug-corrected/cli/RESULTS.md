# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T20:24:18.550409+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `0fb5d3f94e6b8893c5060e3d05cc7f8c5f536072`
- Archon SHA-256: `30112c4a144360334c5e024163c4e4ba11892cf63600f2b61171224550797964`
- Universe artifact SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`
- Host: `Darwin 25.5.0 arm64`
- Rustc: `rustc 1.99.0-nightly (af3d95584 2026-07-09)`

## Protocol

- Every timed sample launches a fresh `archon` process.
- State-cold samples remove package-root `.telos` compiler-state directories in the standalone sandbox and remove the package target directory before every sample.
- State-warm samples reuse the package-local `.telos` state and target directory left by the final state-cold sample.
- Sandbox creation, state cleanup and report I/O are outside timed regions.

## Results

| Package | Cold median | Cold MAD | Warm median | Warm MAD | Warm / cold | Exit |
|---|---:|---:|---:|---:|---:|---:|
| `cli` | 12962.90 ms | 0.00 ms | 12743.70 ms | 0.00 ms | 0.983× | 0 |

## Raw samples

- **cli** cold: `[12962.9]`; warm: `[12743.7]`
