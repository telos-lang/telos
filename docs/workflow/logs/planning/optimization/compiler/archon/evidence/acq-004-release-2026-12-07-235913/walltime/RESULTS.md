# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T21:13:26.745428+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `0fe1bb35480509360fc90a0d094719e93607bef2e7db34ae41e94577dc8f4f9a`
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
| `cli` | 3465.62 ms | 33.41 ms | 3447.28 ms | 18.06 ms | 0.995× | 0 |
| `measure` | 3288.25 ms | 1.52 ms | 3279.51 ms | 26.61 ms | 0.997× | 0 |
| `ecom` | 20392.82 ms | 183.20 ms | 5239.62 ms | 135.22 ms | 0.257× | 0 |
| `weave-composable-api` | 6153.47 ms | 75.81 ms | 5937.40 ms | 17.69 ms | 0.965× | 0 |

## Raw samples

- **cli** cold: `[3693.32, 3432.21, 3465.62]`; warm: `[3443.91, 3465.34, 3404.59, 3534.88, 3447.28]`
- **measure** cold: `[3375.01, 3286.74, 3288.25]`; warm: `[3306.12, 3236.2, 3279.51, 3316.53, 3272.7]`
- **ecom** cold: `[20209.62, 21432.98, 20392.82]`; warm: `[5064.71, 5239.62, 5484.69, 5104.4, 5272.39]`
- **weave-composable-api** cold: `[6153.47, 6285.77, 6077.66]`; warm: `[5937.4, 5908.88, 5932.3, 6021.14, 5955.09]`
