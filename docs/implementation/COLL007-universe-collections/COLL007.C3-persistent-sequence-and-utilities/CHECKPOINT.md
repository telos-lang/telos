---
id: COLL007.C3
kind: checkpoint
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# Persistent sequences and collection utilities

The [implementation sequence](../../../workflow/plans/universe/collections/IMPLEMENTER.md)
separates the ordinary collection modules from the families that require
retained order. C1 owns the storage and dispatch proofs. C3 consumes the
existing nominal storage module and keeps the new algorithms in Telos.

| Plan | Status | Completion | Verification |
| --- | --- | --- | --- |
| [COLL007.C3.P1](COLL007.C3.P1-independent-collections.md) | COMPLETE | IMPLEMENTED | FOCUSED_TESTED |

## Current evidence

P1 started at `201284b75` in the modified consolidation candidate. The
[walkthrough](COLL007.C3.P1-walkthrough.md) records the installed modules,
tests and known failures. The [handoff](COLL007.C3.P1-handoff.md) gives
the incremental commands.

| Gate | Result |
| --- | --- |
| Source consumers | 15 public contract groups and the separate longest-pair probe passed under release contracts |
| Artifact consumers | Both compiled and executed with source bootstrap denied. A repeat build reused all 261 modules and recomputed zero queries |
| [Package tests](../../../../packages/universe/tests/testing/collections/.telos) | 23 passed as a separate Archon consumer of the builtin image, zero skipped or filtered |
| Field semantics | 32 tests passed, including valid and invalid defaults and checked pair construction |
| Storage and owner checks | Five focused core tests, the release and artifact storage probes, the Rope validator and heap mechanics passed |

## Preserved contracts and amendment

The installed API keeps immutable history, writable aliases, the original
literal families and explicit collection imports. The storage module and
tree nodes stay private. Hash operations use the existing Map and Set rules.

After both forms of the longest-pair adapter lost tuple evidence, the
user authorized investigation of the compiler path. P1 expanded to share
the declared expectation for field defaults with the lifecycle checker.
The original labeled tuple and compiler proof requirement are unchanged.

## Open gates

The direct Archon library link and debug storage run were
`BASELINE_BLOCKED` in P1. Pre-integration copies reproduced the iteration
cycle and the two debug inference errors. Keep the separate consumer gate
until Archon can link the builtin library directly.

[C1.P11](../COLL007.C1-foundations/COLL007.C1.P11-walkthrough.md) supplies
retained ordering. [C2.P1](../COLL007.C2-ordered-collections/CHECKPOINT.md)
owns the ordered integration, including the heap engine, queues, stable
sort and search. The counted sort checks now pass with the installed
Universe in the isolated source test. R006 and measurements remain open.
