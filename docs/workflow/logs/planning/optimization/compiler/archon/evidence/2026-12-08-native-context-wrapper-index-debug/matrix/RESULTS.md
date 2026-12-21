# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T22:07:32.964105+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437`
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
| `weave-composable-api` | 13470.89 ms | 0.00 ms | 13131.91 ms | 0.00 ms | 0.975× | 0 |
| `cli` | 7720.65 ms | 0.00 ms | 7781.49 ms | 0.00 ms | 1.008× | 0 |

## Raw samples

- **weave-composable-api** cold: `[13470.89]`; warm: `[13131.91]`
- **cli** cold: `[7720.65]`; warm: `[7781.49]`
