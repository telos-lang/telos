# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T19:37:59.256977+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`
- Archon SHA-256: `c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d`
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
| `cli` | 4201.39 ms | 42.25 ms | 4103.60 ms | 16.35 ms | 0.977× | 0 |
| `measure` | 3661.96 ms | 32.47 ms | 3671.56 ms | 44.25 ms | 1.003× | 0 |
| `ecom` | 23254.78 ms | 135.14 ms | 7078.82 ms | 17.24 ms | 0.304× | 0 |
| `weave-composable-api` | 8645.55 ms | 11.95 ms | 8612.66 ms | 4.86 ms | 0.996× | 0 |

## Raw samples

- **cli** cold: `[4592.1, 4201.39, 4159.14]`; warm: `[4132.46, 4060.68, 4087.24, 4103.6, 4111.01]`
- **measure** cold: `[3629.49, 3661.96, 3750.12]`; warm: `[3800.52, 3627.31, 3671.56, 3708.11, 3574.1]`
- **ecom** cold: `[23254.78, 23440.24, 23119.64]`; warm: `[7104.92, 7065.54, 7099.34, 7078.82, 7061.58]`
- **weave-composable-api** cold: `[8657.5, 8613.07, 8645.55]`; warm: `[8636.07, 8612.66, 8515.94, 8617.29, 8607.8]`
