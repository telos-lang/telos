# ACQ-004 — Release wall-time comparison

## Provenance

- Before commit: 72e22ce169a5d7aa43a2ab25141b6c4ec0a97746
- Before binary: c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d
- After commit: 89fa9338f45d5be29527602568db8453853e3abb
- After binary: 0fe1bb35480509360fc90a0d094719e93607bef2e7db34ae41e94577dc8f4f9a

| Package | State | Before ms | After ms | Saved ms | Reduction | Speedup |
|---|---|---:|---:|---:|---:|---:|
| cli | cold | 4201.39 | 3465.62 | 735.77 | 17.51% | 1.212x |
| cli | warm | 4103.60 | 3447.28 | 656.32 | 15.99% | 1.190x |
| measure | cold | 3661.96 | 3288.25 | 373.70 | 10.20% | 1.114x |
| measure | warm | 3671.56 | 3279.51 | 392.05 | 10.68% | 1.120x |
| ecom | cold | 23254.78 | 20392.82 | 2861.96 | 12.31% | 1.140x |
| ecom | warm | 7078.82 | 5239.62 | 1839.20 | 25.98% | 1.351x |
| weave-composable-api | cold | 8645.55 | 6153.47 | 2492.08 | 28.83% | 1.405x |
| weave-composable-api | warm | 8612.66 | 5937.40 | 2675.26 | 31.06% | 1.451x |
