# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-20T14:38:19.279149+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `99051514aa7c05eb99be22fe7aef501583ffa049`
- Archon SHA-256: `758da3dbed0beecc3a98d6b3201a61f0eacbabbbdc9f8d803eed9975a6954d6d`
- Universe artifact SHA-256: `11c990c7e2540f454ddb99cd65fa00b74594959fa423f49037f5ceb1e15f5020`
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
| `cli` | 1973.28 ms | 0.00 ms | 1755.46 ms | 20.78 ms | 0.890× | 0 |
| `measure` | 1662.22 ms | 0.00 ms | 1599.09 ms | 6.69 ms | 0.962× | 0 |
| `semver` | 1306.02 ms | 0.00 ms | 1270.10 ms | 1.65 ms | 0.972× | 0 |
| `telos` | 16456.19 ms | 0.00 ms | 3447.33 ms | 38.38 ms | 0.209× | 0 |

## Raw samples

- **cli** cold: `[1973.28]`; warm: `[1776.25, 1755.46, 1734.09]`
- **measure** cold: `[1662.22]`; warm: `[1592.39, 1599.09, 1651.51]`
- **semver** cold: `[1306.02]`; warm: `[1237.64, 1271.75, 1270.1]`
- **telos** cold: `[16456.19]`; warm: `[3528.04, 3447.33, 3408.95]`
