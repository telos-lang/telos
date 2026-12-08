# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T22:23:05.448256+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8`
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
| `weave-composable-api` | 11773.42 ms | 0.00 ms | 11830.26 ms | 0.00 ms | 1.005× | 0 |
| `cli` | 6496.21 ms | 0.00 ms | 6593.88 ms | 0.00 ms | 1.015× | 0 |
| `measure` | 7312.24 ms | 0.00 ms | 7270.49 ms | 0.00 ms | 0.994× | 0 |
| `ecom` | 58555.07 ms | 0.00 ms | 11938.61 ms | 0.00 ms | 0.204× | 0 |

## Raw samples

- **weave-composable-api** cold: `[11773.42]`; warm: `[11830.26]`
- **cli** cold: `[6496.21]`; warm: `[6593.88]`
- **measure** cold: `[7312.24]`; warm: `[7270.49]`
- **ecom** cold: `[58555.07]`; warm: `[11938.61]`
