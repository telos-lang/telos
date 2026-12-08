# Executable provenance indexes and storage reclamation

Date: 2026-12-08 | IMPLEMENTED / FOCUSED DEBUG VERIFIED; release and broader gates open. Owner T0050 opt.artifact.io-and-validation-reuse.

Reclaimed 11.36 GiB actual available storage by clearing regenerable sccache and 43 old unlinked duplicate Cargo executable outputs; retained all incremental directories, release/debug baselines, libraries, package state and evidence. Subsequent build/test used part of recovered space; sccache daemon capped at 1 GiB.

Two validation-local bounded indexes eliminate repeated whole signature/prototype scans, retain exact callable cardinality/typed-arm identities and full closure alias mutation checks. Each <= 2 MiB optional scratch, fallible scan fallback. No ABI change.

| Scenario | Prior wall ms | Candidate wall ms | Prior Universe provenance ms | Candidate Universe provenance ms | Prior forwarded ms (all spans) | Candidate forwarded ms (all spans) | Bodies |
|---|---:|---:|---:|---:|---:|---:|---:|
| D0-build | 44893.549 | 42953.825 | 653.850 | 285.968 | 284.953 | 30.643 | 1181 |
| D0-check | 5972.440 | 5275.923 | 674.376 | 284.881 | 290.903 | 29.283 | 0 |
| E2-private-dependency-body | 19408.860 | 20001.492 | 663.596 | 324.091 | 285.337 | 29.884 | 689 |
| E2-private-dependency-body-restored | 6017.827 | 5518.648 | 668.510 | 300.800 | 290.254 | 30.906 | 0 |

D0-check forwarded authority 290.903 -> 29.283 ms (9.93x); Universe provenance 674.376 -> 284.881 ms (-57.76%); wall 5972.440 -> 5275.923 ms (-11.66%). All four debug commands passed; unchanged semantic work and exact historical reversion. Single samples; edited-source wall increased. No release claim.

31 selected core cases passed across original and isolated-artifact runs; initial strict producer-state failure documented, real Universe unchanged. Four previously deferred registry unit tests passed. Broad/embedded/source-denied and release gates open.

Analysis: ../../plans/archon-check-performance-qualification/analysis/executable-provenance-indexes.md.
Evidence: qualification plan evidence/storage-admission-20261208-065034/.

## Standalone result records (retrospective)

- [ACQ-018 — Index exact forwarding caller signature cardinality](2026-12-08-executable-forwarded-conformance-caller-index.md)
- [ACQ-019 — Index lexical child prototypes for captured-cell mutation proof](2026-12-08-executable-nested-prototype-capture-adjacency.md)

Historical shared measurements are retained; do not double-count them as independent speedups.
