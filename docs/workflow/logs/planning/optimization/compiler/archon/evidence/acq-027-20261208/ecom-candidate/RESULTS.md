# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-08T06:05:32.563677+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `ff8f9ddf956491fb83ea7c3ca88a4390bfa2efc50498a4159faf578bf265cd92`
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
| `ecom` | 33055.04 ms | 0.00 ms | 10856.43 ms | 0.00 ms | 0.328× | 0 |

## Raw samples

- **ecom** cold: `[33055.04]`; warm: `[10856.43]`
