# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-08T05:23:32.237340+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `ae80c42ecc5638d06e541a8ac5b25e75796861dbc0617116ee09ceed3d431bb2`
- Universe artifact SHA-256: `b4ac1edd4aacae63369882b44de919f1018c6d1c16a7d48ac106b3a2d534566a`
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
| `ecom` | 9240.95 ms | 0.00 ms | 8738.10 ms | 0.00 ms | 0.946× | 0 |

## Raw samples

- **ecom** cold: `[9240.95]`; warm: `[8738.1]`
