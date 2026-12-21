# Release `archon check` isolated-state benchmark

- Timestamp: `2026-12-07T21:12:00.841118+00:00`
- Source ref: `working-tree package snapshot`
- Source commit: `89fa9338f45d5be29527602568db8453853e3abb`
- Archon SHA-256: `0fe1bb35480509360fc90a0d094719e93607bef2e7db34ae41e94577dc8f4f9a`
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
| `cli` | 3632.06 ms | 0.00 ms | 3398.82 ms | 0.00 ms | 0.936× | 0 |
| `measure` | 3389.50 ms | 0.00 ms | 3299.92 ms | 0.00 ms | 0.974× | 0 |
| `ecom` | 21849.13 ms | 0.00 ms | 5199.87 ms | 0.00 ms | 0.238× | 0 |
| `weave-composable-api` | 6173.72 ms | 0.00 ms | 6559.60 ms | 0.00 ms | 1.063× | 0 |

## Raw samples

- **cli** cold: `[3632.06]`; warm: `[3398.82]`
- **measure** cold: `[3389.5]`; warm: `[3299.92]`
- **ecom** cold: `[21849.13]`; warm: `[5199.87]`
- **weave-composable-api** cold: `[6173.72]`; warm: `[6559.6]`
