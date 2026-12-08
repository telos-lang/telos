# Semantic incremental — rejected supertrait contract authority

ACQ-031 / T0093 / T0094. Existing Child conformance gains/removes parent Gate without changing discovery membership; ACQ-030 baseline retained dispatch 0 versus cold 1. Reuse TraitSurface product through observed implication traversal; three-revision cold parity and 23/23 incremental integration pass. No new query or persistence promotion; witness applicability, projection and other read families remain open. [Analysis](../../plans/archon-check-performance-qualification/analysis/contextual-rejected-supertrait-contract-authority.md). Debug build, 11/11 additional tests, Ecom 4/4 passed; timings excluded due to external compilation; correctness prerequisite, no speedup claim.


## Final structural verification and Ecom smoke (wall time excluded)

23/23 incremental integration; 4/4 generic-conformance unit; 6/6 query-policy; 1/1 artifact-manifest; debug Archon build passed. Four Ecom detailed DEBUG fresh-process commands passed. Independent writable Universe and package state, pre/post binary SHA verified. External IASR probe and other Cargo/Rustc workloads overlapped both benchmark variants (competing-processes.txt); raw timings retained only as functional smoke, not a matched latency qualification.

| Workload | ACQ-030 ms | ACQ-031 ms |
|---|---:|---:|
| cold | 50461.46 | 48812.18 |
| warm | 16376.99 | 13056.11 |

| Counter | Cold pre → post | Warm pre → post |
|---|---:|---:|
| generic_conformance_proof_queries | 2728 → 2728 | 789 → 789 |
| generic_conformance_proof_attempts | 3086 → 3086 | 945 → 945 |
| conformance_bucket_reads | 23148 → 23148 | 9428 → 9428 |
| conformance_contributions_examined | 39516 → 39516 | 13333 → 13333 |
| trait_surfaces_examined | 1797 → 1797 | 76 → 76 |
| callable_body_recomputed | 1181 → 1181 | 362 → 362 |

No separate fingerprint-construction, exclusive read capture or replay measurement for this slice; query lifecycle metrics retained in matched-counter-comparison.json. The regression establishes correctness, not avoided provider execution. No release, feature-off, broad suite, or portable certification. Original Universe preserved; pre-slice debug executable preserved. No commits/pushes or global lifecycle closure.
