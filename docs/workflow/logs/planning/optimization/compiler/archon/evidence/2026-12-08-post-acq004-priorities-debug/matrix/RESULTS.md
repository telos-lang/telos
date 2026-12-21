# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T21:28:45.910640+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c`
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
| `cli` | 11221.96 ms | 0.00 ms | 11281.55 ms | 0.00 ms | 1.005× | 0 |
| `weave-composable-api` | 23622.03 ms | 0.00 ms | 25601.25 ms | 0.00 ms | 1.084× | 0 |
| `measure` | 10385.85 ms | 0.00 ms | 10447.51 ms | 0.00 ms | 1.006× | 0 |

## Raw samples

- **cli** cold: `[11221.96]`; warm: `[11281.55]`
- **weave-composable-api** cold: `[23622.03]`; warm: `[25601.25]`
- **measure** cold: `[10385.85]`; warm: `[10447.51]`
