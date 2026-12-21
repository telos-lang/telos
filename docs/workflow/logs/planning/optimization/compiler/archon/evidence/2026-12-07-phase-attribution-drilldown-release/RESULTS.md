# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T14:29:25.297899+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Archon SHA-256: `3b7e08968b2885c8b299519c1d02a39a8317579156aed907645ca40c2f522075`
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
| `cli` | 6199.74 ms | 0.00 ms | 5542.55 ms | 0.00 ms | 0.894× | 0 |
| `measure` | 8322.30 ms | 0.00 ms | 8386.80 ms | 0.00 ms | 1.008× | 0 |
| `weave-composable-api` | 26920.44 ms | 0.00 ms | 27133.12 ms | 0.00 ms | 1.008× | 0 |
| `weave` | 22558.33 ms | 0.00 ms | 19045.77 ms | 0.00 ms | 0.844× | 0 |
| `ecom` | 37166.87 ms | 0.00 ms | 14484.01 ms | 0.00 ms | 0.390× | 0 |

## Raw samples

- **cli** cold: `[6199.74]`; warm: `[5542.55]`
- **measure** cold: `[8322.3]`; warm: `[8386.8]`
- **weave-composable-api** cold: `[26920.44]`; warm: `[27133.12]`
- **weave** cold: `[22558.33]`; warm: `[19045.77]`
- **ecom** cold: `[37166.87]`; warm: `[14484.01]`
