# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-08T06:51:16.255030+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `ce27ae88b63473c0312a076d443f1e716d8210c684579591373c88ebc1167eaa`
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
| `ecom` | 73862.63 ms | 0.00 ms | 11673.08 ms | 0.00 ms | 0.158× | 0 |

## Raw samples

- **ecom** cold: `[73862.63]`; warm: `[11673.08]`
