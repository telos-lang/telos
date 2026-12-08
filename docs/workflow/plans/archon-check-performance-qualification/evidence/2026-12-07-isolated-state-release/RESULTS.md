# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T13:26:35.595632+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Archon SHA-256: `4231d58e7702a2b3ded9875cbf65acceaa18287d2e8523b74d41fdae8a3233c1`
- Universe artifact SHA-256: `d5b6d06fdc98dfbdf1febcb8c705aeb64b782d90ec56056d8c67a853b459743d`
- Host: `Darwin 25.5.0 arm64`
- Rustc: `rustc 1.99.0-nightly (af3d95584 2026-07-09)`

## Protocol

- Every timed sample launches a fresh `archon` process.
- State-cold samples remove all package-local `.telos` directories in the standalone sandbox and remove the package target directory before every sample.
- State-warm samples reuse the package-local `.telos` state and target directory left by the final state-cold sample.
- Sandbox creation, state cleanup and report I/O are outside timed regions.

## Results

| Package | Cold median | Cold MAD | Warm median | Warm MAD | Warm / cold | Exit |
|---|---:|---:|---:|---:|---:|---:|
| `cli` | 5360.85 ms | 38.24 ms | 5393.70 ms | 66.36 ms | 1.006× | 0 |
| `measure` | 8482.13 ms | 340.76 ms | 8708.57 ms | 85.75 ms | 1.027× | 0 |
| `weave-composable-api` | 27180.17 ms | 288.97 ms | 26349.01 ms | 367.56 ms | 0.969× | 0 |

## Raw samples

- **cli** cold: `[5399.09, 5360.85, 5213.49]`; warm: `[5202.91, 5391.94, 5460.06, 5393.7, 5982.9]`
- **measure** cold: `[8056.88, 8482.13, 8822.89]`; warm: `[8794.32, 8870.85, 8708.57, 8584.67, 8645.28]`
- **weave-composable-api** cold: `[27180.17, 27469.14, 25704.47]`; warm: `[26018.41, 27222.28, 26773.05, 26349.01, 25981.45]`
