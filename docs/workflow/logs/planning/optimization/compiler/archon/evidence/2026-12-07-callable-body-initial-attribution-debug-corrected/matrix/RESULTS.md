# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T20:31:19.845894+00:00`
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
| `measure` | 10888.23 ms | 0.00 ms | 11142.05 ms | 0.00 ms | 1.023× | 0 |
| `ecom` | 76424.23 ms | 0.00 ms | 21027.00 ms | 0.00 ms | 0.275× | 0 |
| `weave-composable-api` | 28959.14 ms | 0.00 ms | 28610.24 ms | 0.00 ms | 0.988× | 0 |

## Raw samples

- **measure** cold: `[10888.23]`; warm: `[11142.05]`
- **ecom** cold: `[76424.23]`; warm: `[21027.0]`
- **weave-composable-api** cold: `[28959.14]`; warm: `[28610.24]`
