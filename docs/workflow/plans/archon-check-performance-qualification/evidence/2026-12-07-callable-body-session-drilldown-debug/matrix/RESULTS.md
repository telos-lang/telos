# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T20:40:57.426993+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `0fb5d3f94e6b8893c5060e3d05cc7f8c5f536072`
- Archon SHA-256: `6e290931fff502a69143712f98f3c4d5e7836f93a9596c18e8227898b88bc4ea`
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
| `weave-composable-api` | n/a | n/a | n/a | n/a | n/a | 0 |
| `measure` | n/a | n/a | n/a | n/a | n/a | 0 |
| `cli` | n/a | n/a | n/a | n/a | n/a | 0 |
| `ecom` | n/a | n/a | n/a | n/a | n/a | 0 |

## Raw samples

- **weave-composable-api** cold: `[30191.79]`; warm: `[]`
- **measure** cold: `[11139.46]`; warm: `[]`
- **cli** cold: `[14088.5]`; warm: `[]`
- **ecom** cold: `[77826.18]`; warm: `[]`
