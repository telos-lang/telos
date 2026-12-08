# ecom release performance attribution — preliminary report

Date: 2026-12-07  
Binary SHA-256: `fdef90933f669c117870494db60830ae096ac1e8cfb9d207632aba742b191773`  
Source commit: `7c6897a4d76fb8c6d765ec2818030253e88fd699`

This is single-sample diagnostic attribution, not statistical performance qualification. The host had unrelated long-running processes during this measurement, so absolute latency should not be used as a final before/after baseline. Structural counts and ownership remain useful and replicate the prior generation.

## Wall time and package-state effect

| State | Wall time | Recorder time | Package captures |
|---|---:|---:|---:|
| state-cold | 38,138.34 ms | 38,102.65 ms | 4 |
| state-warm | 14,695.53 ms | 14,656.59 ms | 1 |

Warm/cold is **0.385×**, a **61.5% wall-time reduction**. The cold sandbox contains `ecom` plus path dependencies `testkit`, `measure`, and `hypothesis`; cold execution captures all four packages, while warm execution captures only the root. The large cold/warm delta is therefore dependency artifact reuse, not evidence of root semantic no-op reuse.

## Warm root-package ownership

| Owner | Time | Share of recorded wall |
|---|---:|---:|
| incremental graph canonicalization | 5,773.82 ms | 39.4% |
| semantic update | 5,351.40 ms | 36.5% |
| toolchain load | 2,086.12 ms | 14.2% |

Semantic update plus incremental graph canonicalization account for **75.9% of recorded wall time** and **98.8% of the 11,263.56 ms package-capture span**. This makes both first-order optimization surfaces for this workload.

## Warm semantic-update ownership

The semantic update is covered to **99.806%** by direct child spans, leaving only **10.40 ms** unattributed.

| Semantic phase | Time | Share of semantic update |
|---|---:|---:|
| module bodies | 3,815.32 ms | 71.3% |
| callable signatures | 547.13 ms | 10.2% |
| callable bodies, initial | 349.24 ms | 6.5% |
| conformances | 188.47 ms | 3.5% |
| source index | 183.14 ms | 3.4% |
| static definitions | 115.91 ms | 2.2% |
| snapshot publication | 59.27 ms | 1.1% |

The dominant semantic target is therefore **module-body processing**, not the already-timed callable-body provider itself. Measured callable-body recomputation totals only 692.09 ms and callable-declaration-contract recomputation 442.21 ms, while the module-body phase is 3.82 s. Before optimizing individual providers, the module-body phase should be decomposed enough to distinguish module refinement/replay, checker orchestration, flow/inference/relation work, and repeated publication work.

## Incremental graph

Warm root graph:

- persisted nodes: **3,259**
- persisted dependencies: **2,121**
- graph canonicalization: **5,773.82 ms**
- node-capture accumulated timing: **5,755.78 ms**, average **1.766 ms/node**
- stable-query-key conversion: **3,688.45 ms**, average **1.130 ms/sample**
- dependency conversion: **2,072.39 ms**, average **0.636 ms/node**

These distribution timers are nested and must not be added as independent wall-time buckets. They show that portable identity conversion remains the dominant ownership inside graph capture.

## Replication against the prior generation

The structural workload shape exactly replicates the prior ecom attribution run:

- warm persisted nodes: **3,259**
- warm persisted dependencies: **2,121**
- cold persisted nodes: **8,491**
- cold persisted dependencies: **6,030**
- warm callable-body recomputations: **478**
- warm callable-declaration-contract recomputations: **680**
- cold package captures: **4**
- warm package captures: **1**

Current absolute warm wall time is about 4.2% above the prior detailed run, while semantic time is only about 1.7% above it and graph time about 6.7% above it. With concurrent host activity, that variance reinforces using this dataset for ownership rather than final speed certification.

## Preliminary priority signal

For ecom specifically, the measured priority order is:

1. eliminate or avoid check-only incremental-graph canonicalization where correctness permits;
2. decompose and reduce `semantic.update.module_bodies`;
3. eliminate root semantic work entirely on exact no-op checks before micro-optimizing provider internals;
4. reduce callable-signature and callable-body work on unavoidable checks;
5. address the roughly 2.1 s fresh-process toolchain/Universe floor independently.

No optimization ticket is activated by this report.
