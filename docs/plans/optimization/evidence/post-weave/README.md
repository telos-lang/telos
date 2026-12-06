# Post-Weave Optimization Evidence (Ranks 0–14)

Executed on `feat/const-data` (`7c441349ce9c4c81d30d71b4e1709cce09626744+`).

Rank status describes the result verified for that rank; it does not automatically close a parent ticket. Current ticket states and remaining acceptance are authoritative in the linked ticket files.

## Summary of Matched Ecom Release Gains (Phase 0 -> Phase 4)

| Benchmark | Phase 0 Baseline | Phase 2 (Ranks 3–4, 9–11) | Phase 3 (Ranks 15–18) | Phase 4 (Rank 19) | Total Speedup |
|---|---:|---:|---:|---:|---:|
| `pricingEnterpriseBatch` | 262.10 ms/iter | 214.37 ms/iter | 181.73 ms/iter | **166.28 ms/iter** | **1.58x** |
| `pricingStressBatch` | 2643.83 ms/iter | 2128.50 ms/iter | 1749.46 ms/iter | **1677.84 ms/iter** | **1.58x** |
| `signedFiscalRoundingBatch` | 165.45 ms/iter | 125.54 ms/iter | 98.15 ms/iter | **90.15 ms/iter** | **1.84x** |

## Per-Rank Logs

| Rank | Ticket(s) | Log | Status |
|---:|---|---|---|
| 0 | `SCN-001` + `RTO-001` | [rank-00-SCN-001-RTO-001.md](rank-00-SCN-001-RTO-001.md) | `MEASURED_VERIFIED` |
| 1 | `SCN-012` / `SBUD-009` | [rank-01-SCN-012.md](rank-01-SCN-012.md) | `FOCUSED_TESTED` |
| 2 | `SCN-018` / `SCO-009` | [rank-02-SCN-018.md](rank-02-SCN-018.md) | `FOCUSED_TESTED` |
| 3 | `RTO-006A` | [rank-03-RTO-006A.md](rank-03-RTO-006A.md) | `FOCUSED_TESTED` |
| 4 | `OPT-025` | [rank-04-OPT-025.md](rank-04-OPT-025.md) | `FOCUSED_TESTED` |
| 5 | `SCN-014` | [rank-05-SCN-014.md](rank-05-SCN-014.md) | `FOCUSED_TESTED` |
| 6 | `SCN-015` | [rank-06-SCN-015.md](rank-06-SCN-015.md) | `FOCUSED_TESTED` |
| 7 | `SCN-016` | [rank-07-SCN-016.md](rank-07-SCN-016.md) | `FOCUSED_TESTED` |
| 8 | `SCN-020` / `OPT-026` | [rank-08-SCN-020.md](rank-08-SCN-020.md) | `FOCUSED_TESTED` |
| 9 | `RTO-002A` | [rank-09-RTO-002A.md](rank-09-RTO-002A.md) | `MEASURED_VERIFIED` |
| 10 | `RTO-002B/C/D` (+ `OPT-027`) | [rank-10-RTO-002BCD.md](rank-10-RTO-002BCD.md) | `MEASURED_VERIFIED` |
| 11 | `OPT-032` | [rank-11-OPT-032.md](rank-11-OPT-032.md) | `MEASURED_VERIFIED` |
| 12 | `SCN-009` | [rank-12-SCN-009.md](rank-12-SCN-009.md) | `FOCUSED_TESTED` |
| 13 | `SCN-007` + `SCN-008` | [rank-13-SCN-007-008.md](rank-13-SCN-007-008.md) | `FOCUSED_TESTED` |
| 14 | `SCN-010` | [rank-14-SCN-010.md](rank-14-SCN-010.md) | `FOCUSED_TESTED` |
| 15 | `RTO-007A` | [rank-15-RTO-007A.md](rank-15-RTO-007A.md) | `CLOSED_NO_CHANGE` |
| 16 | `RTO-005` + `InvokeAssociatedFamilyPack` | [rank-16-RTO-005-check.md](rank-16-RTO-005-check.md) | `DEFERRED / IMPLEMENTED` |
| 17 | `RTO-011` (`ConstructData` stack buffers) | [rank-17-RTO-011-construct-data.md](rank-17-RTO-011-construct-data.md) | `MEASURED_VERIFIED` |
| 18 | `RTO-003` (`TryRuntimeIntrinsic` Int ops) | [rank-18-RTO-003.md](rank-18-RTO-003.md) | `MEASURED_VERIFIED` |
| 19 | `RIF Phase G` (`~/`, `%`) + `ProductStorage` inline words | [rank-19-RIF-phaseG-ProductStorage.md](rank-19-RIF-phaseG-ProductStorage.md) | `MEASURED_VERIFIED` |
