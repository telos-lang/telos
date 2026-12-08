# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T15:12:54.506308+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Archon SHA-256: `49a3d8097a6d3a24ef490d4f71eb846420b11307b15566626b34ecb172dda278`
- Universe artifact SHA-256: `d5b6d06fdc98dfbdf1febcb8c705aeb64b782d90ec56056d8c67a853b459743d`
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
| `cli` | 5928.68 ms | 0.00 ms | 5502.08 ms | 0.00 ms | 0.928× | 0 |
| `measure` | 8645.37 ms | 0.00 ms | 8702.52 ms | 0.00 ms | 1.007× | 0 |
| `weave-composable-api` | 25258.42 ms | 0.00 ms | 25594.01 ms | 0.00 ms | 1.013× | 0 |

## Raw samples

- **cli** cold: `[5928.68]`; warm: `[5502.08]`
- **measure** cold: `[8645.37]`; warm: `[8702.52]`
- **weave-composable-api** cold: `[25258.42]`; warm: `[25594.01]`
