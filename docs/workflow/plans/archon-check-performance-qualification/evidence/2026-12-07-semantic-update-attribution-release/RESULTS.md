# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T14:55:37.006527+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Archon SHA-256: `fdef90933f669c117870494db60830ae096ac1e8cfb9d207632aba742b191773`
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
| `cli` | 5994.38 ms | 0.00 ms | 6145.96 ms | 0.00 ms | 1.025× | 0 |
| `measure` | 8930.56 ms | 0.00 ms | 8497.68 ms | 0.00 ms | 0.952× | 0 |
| `weave-composable-api` | 25995.33 ms | 0.00 ms | 25765.76 ms | 0.00 ms | 0.991× | 0 |

## Raw samples

- **cli** cold: `[5994.38]`; warm: `[6145.96]`
- **measure** cold: `[8930.56]`; warm: `[8497.68]`
- **weave-composable-api** cold: `[25995.33]`; warm: `[25765.76]`
