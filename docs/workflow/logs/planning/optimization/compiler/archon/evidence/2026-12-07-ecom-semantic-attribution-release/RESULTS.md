# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T15:04:57.949476+00:00`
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
| `ecom` | 38138.34 ms | 0.00 ms | 14695.53 ms | 0.00 ms | 0.385× | 0 |

## Raw samples

- **ecom** cold: `[38138.34]`; warm: `[14695.53]`
