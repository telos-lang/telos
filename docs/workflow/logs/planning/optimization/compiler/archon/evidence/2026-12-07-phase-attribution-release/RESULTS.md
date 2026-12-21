# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T14:09:14.022900+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Archon SHA-256: `ef0b2bc6991c438589d27812b58f073cb08b6dd813078a6ae391ece56caa82bc`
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
| `cli` | 5668.84 ms | 0.00 ms | 5548.15 ms | 0.00 ms | 0.979× | 0 |
| `measure` | 8220.12 ms | 0.00 ms | 8584.85 ms | 0.00 ms | 1.044× | 0 |
| `weave-composable-api` | 26629.91 ms | 0.00 ms | 25232.05 ms | 0.00 ms | 0.948× | 0 |
| `weave` | 19902.25 ms | 0.00 ms | 16315.32 ms | 0.00 ms | 0.820× | 0 |
| `ecom` | 34699.54 ms | 0.00 ms | 14273.72 ms | 0.00 ms | 0.411× | 0 |

## Raw samples

- **cli** cold: `[5668.84]`; warm: `[5548.15]`
- **measure** cold: `[8220.12]`; warm: `[8584.85]`
- **weave-composable-api** cold: `[26629.91]`; warm: `[25232.05]`
- **weave** cold: `[19902.25]`; warm: `[16315.32]`
- **ecom** cold: `[34699.54]`; warm: `[14273.72]`
