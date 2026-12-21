# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-08T05:24:22.830350+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `ae80c42ecc5638d06e541a8ac5b25e75796861dbc0617116ee09ceed3d431bb2`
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
| `weave-composable-api` | 2996.11 ms | 47.05 ms | 3064.22 ms | 54.64 ms | 1.023× | 0 |

## Raw samples

- **weave-composable-api** cold: `[3356.26, 2996.11, 2949.05]`; warm: `[3149.32, 3009.58, 3353.05, 3053.17, 3064.22]`
