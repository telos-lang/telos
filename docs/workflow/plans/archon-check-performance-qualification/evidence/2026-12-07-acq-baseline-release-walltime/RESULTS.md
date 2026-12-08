# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T19:42:18.000654+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`
- Archon SHA-256: `49a3d8097a6d3a24ef490d4f71eb846420b11307b15566626b34ecb172dda278`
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
| `cli` | 5701.15 ms | 21.11 ms | 5681.30 ms | 19.35 ms | 0.997× | 0 |
| `measure` | 8421.07 ms | 54.11 ms | 8303.30 ms | 61.13 ms | 0.986× | 0 |
| `ecom` | 34324.42 ms | 180.15 ms | 14252.47 ms | 148.04 ms | 0.415× | 0 |
| `weave-composable-api` | 27057.03 ms | 115.59 ms | 27224.69 ms | 274.70 ms | 1.006× | 0 |

## Raw samples

- **cli** cold: `[5948.63, 5701.15, 5680.04]`; warm: `[5673.24, 5681.3, 5700.65, 5772.93, 5657.48]`
- **measure** cold: `[8421.07, 8520.96, 8366.96]`; warm: `[8177.15, 8206.58, 8332.1, 8364.43, 8303.3]`
- **ecom** cold: `[34635.61, 34144.27, 34324.42]`; warm: `[13995.2, 14299.6, 14252.47, 14104.43, 14521.68]`
- **weave-composable-api** cold: `[26310.27, 27172.62, 27057.03]`; warm: `[27224.69, 27219.9, 28036.42, 26950.0, 27717.57]`
