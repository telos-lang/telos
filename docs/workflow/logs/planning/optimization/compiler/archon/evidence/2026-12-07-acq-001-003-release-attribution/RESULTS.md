# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T19:36:24.819338+00:00`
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
| `cli` | 4472.64 ms | 0.00 ms | 4189.39 ms | 0.00 ms | 0.937× | 0 |
| `measure` | 3757.40 ms | 0.00 ms | 3601.30 ms | 0.00 ms | 0.958× | 0 |
| `ecom` | 23965.83 ms | 0.00 ms | 7335.44 ms | 0.00 ms | 0.306× | 0 |
| `weave-composable-api` | 8746.78 ms | 0.00 ms | 8836.96 ms | 0.00 ms | 1.010× | 0 |

## Raw samples

- **cli** cold: `[4472.64]`; warm: `[4189.39]`
- **measure** cold: `[3757.4]`; warm: `[3601.3]`
- **ecom** cold: `[23965.83]`; warm: `[7335.44]`
- **weave-composable-api** cold: `[8746.78]`; warm: `[8836.96]`
