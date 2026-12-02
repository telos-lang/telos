# Runtime specialization — reuse the metadata hierarchy

Date: 2026-12-02
Subplan/task: [OPT-T10.3–T10.4](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED for the focused metadata-only fixtures
Source: `feat/const-data`, HEAD `d7cde8d1c`, dirty checkout; [source and binary hashes](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/provenance.txt).

## Problem and baseline

Without a semantic snapshot, callable receiver specialization rebuilt a hierarchy by scanning installed metadata and decoding superclass templates on each specialization miss. The generated templates contain semantic `TypeId`s, so reuse must retain the `TypeStore` lineage that owns them. The baseline is the prior code path; no matched timing or allocation sample was captured.

## Implemented change

`RuntimeMetadataHierarchy` holds metadata templates, their type-store baseline and translation memos under the VM typing registry. Metadata-only specialization forks the baseline for query-local work. Pool or module publication invalidates the cached metadata authority. Snapshot-backed specialization retains its existing snapshot hierarchy. A live hierarchy view uses incrementally maintained declaration/class indexes, reads only relevant live superclass edges and preserves the previous template precedence. Specialization cache entries retain the live edges actually consulted and validate them on reuse. Failed specializations are not cached.

## Verification

The instrumented [relation tests](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/hierarchy-final.log) passed 5/5. They cover hierarchy baseline reuse, generic superclass-template projection, aliasing, the metadata declaration boundary and a changed live edge. The [specialization counter fixture](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/hierarchy-counter.log) passed 1/1. Its assertions exercise two distinct receiver misses, a warm hit, a failed lookup after a live-parent change and a subsequent hit after restoration.

| Counter for the five receiver requests | Observed |
|---|---:|
| Specialization cache hits | 2 |
| Specialization cache misses | 3 |
| Metadata hierarchy builds | 1 |

These are structural counters for one synthetic fixture, not a time or memory comparison.

## Remaining risks and follow-up

A focused follow-up passed 3/3 ([log](../01-initial-typing-performance/evidence/2026-12-02-closed-recipe-reuse/hierarchy-publication-values.log)). It covers pool and module publication invalidation of the hierarchy and specialization caches, projection of a superclass with a static value argument, and isolation of paired-value mutations between forks and their baseline. This is a small unit fixture, not a stress test. Source-denied inherited generic callable execution and broader snapshot authority coverage remain unverified. Metadata templates retain the previous precedence over a conflicting live superclass edge; resolving that behavior differently requires a separate authority decision. General type relations still have other hierarchy construction paths, and this record does not qualify the complete T10 gate.
