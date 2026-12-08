# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T14:30:54.071498+00:00`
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
| `cli` | 6311.21 ms | 0.00 ms | 6201.99 ms | 0.00 ms | 0.983× | 0 |
| `measure` | 8738.92 ms | 0.00 ms | 9869.71 ms | 0.00 ms | 1.129× | 0 |
| `weave-composable-api` | 28297.70 ms | 0.00 ms | 26848.13 ms | 0.00 ms | 0.949× | 0 |
| `weave` | 19943.80 ms | 0.00 ms | 17398.45 ms | 0.00 ms | 0.872× | 0 |
| `ecom` | 34119.32 ms | 0.00 ms | 14096.45 ms | 0.00 ms | 0.413× | 0 |

## Raw samples

- **cli** cold: `[6311.21]`; warm: `[6201.99]`
- **measure** cold: `[8738.92]`; warm: `[9869.71]`
- **weave-composable-api** cold: `[28297.7]`; warm: `[26848.13]`
- **weave** cold: `[19943.8]`; warm: `[17398.45]`
- **ecom** cold: `[34119.32]`; warm: `[14096.45]`
