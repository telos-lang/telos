# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T20:24:13.106011+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `0fb5d3f94e6b8893c5060e3d05cc7f8c5f536072`
- Archon SHA-256: `7c1b75d0a8117181ae1e86226ddaefec50c83c86e27112136e8098b43446e65c`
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
| `cli` | 4373.83 ms | 0.00 ms | 4249.57 ms | 0.00 ms | 0.972× | 0 |
| `measure` | 3893.72 ms | 0.00 ms | 3695.66 ms | 0.00 ms | 0.949× | 0 |
| `ecom` | 26110.93 ms | 0.00 ms | 7959.33 ms | 0.00 ms | 0.305× | 0 |
| `weave-composable-api` | 9582.99 ms | 0.00 ms | 9940.98 ms | 0.00 ms | 1.037× | 0 |

## Raw samples

- **cli** cold: `[4373.83]`; warm: `[4249.57]`
- **measure** cold: `[3893.72]`; warm: `[3695.66]`
- **ecom** cold: `[26110.93]`; warm: `[7959.33]`
- **weave-composable-api** cold: `[9582.99]`; warm: `[9940.98]`
