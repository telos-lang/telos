# Status

Audit base: `feat/const-data@7633aed0b02751e8645f6ce86c323e309b3857ce`.

## Current state

**Planning state: READY FOR IMPLEMENTATION.**

The repository already has a strong semantic query/invalidation architecture. The work in this folder is focused on local algorithmic work amplification, publication cost, and coarse lowering reuse. No production source changes are made by this planning commit.

## Confirmed source-level findings

| Finding | Ticket | State |
|---|---|---|
| Inference fixed-point loop clones/scans all constraints repeatedly | SCO-001 | CONFIRMED |
| Dense `InferVarId` state is distributed across multiple `HashMap`s | SCO-002 | CONFIRMED |
| Relation cycle tracking is not a completed-result memo | SCO-003 | CONFIRMED |
| Relation traversal clones `TypeData` and creates scratch collections | SCO-004 | CONFIRMED |
| Row solver uses whole-solver cloning for transactional attempts | SCO-005 | CONFIRMED |
| Row normalization/lacks handling performs repeated allocation/scans | SCO-006 | CONFIRMED |
| Substitution/materialization eagerly rebuilds many structural nodes | SCO-007 | CONFIRMED |
| Type interning constructs owned keys before knowing whether lookup hits | SCO-008 | CONFIRMED |
| Type-parameter historical semantic recovery may scan all parameters | SCO-009 | CONFIRMED |
| Snapshot publication records eight whole-map materializations | SCO-010 | CONFIRMED |
| Runtime/executable projection re-walks semantic analyses and relowers runtime modules | SCO-011 | CONFIRMED |
| Cross-process persistence intentionally excludes expensive open-world products | SCO-012 | CONFIRMED DESIGN LIMIT |
| Semantic DB hot graph uses typed `QueryKey` B-trees | SCO-013 | CONFIRMED |
| Exact allocation/live-memory attribution is incomplete | SCO-014 | CONFIRMED MEASUREMENT GAP |
| Semantic scheduler is deterministic/serial, not a dependency-parallel executor | SCO-015 | CONFIRMED; DEFERRED |

## Implementation boundary

Start with SCO-014 instrumentation hooks sufficient to measure the P0 changes, then SCO-001 + SCO-002, then SCO-003 + SCO-004. Do not begin SCO-015 parallelism before P0/P1 locality work is measured.

## Immediate implementation queue

1. **SCO-014** — add low-overhead counters for constraint evaluations/requeues, relation memo activity, TypeData clone/scratch elimination, row checkpoints, snapshot materialization, and module lowering reuse.
2. **SCO-001** — replace inference full-pass iteration with dirty-constraint work queue.
3. **SCO-002** — migrate dense variable state to indexed slots after worklist behavior is test-covered.
4. **SCO-003** — introduce query-local relation context and completed-result memo.
5. **SCO-004** — remove relation node clones and temporary obligation/lane vectors.
6. **SCO-005/SCO-006** — row solver rollback journal and indexed normalization/lacks.
7. **SCO-010** — persistent snapshot roots.
8. **SCO-011** — incremental lowering products.

## Evidence policy

Each implementation must record:

- exact source revision;
- relevant test commands;
- before/after work counters;
- correctness comparison against a cold/fresh path;
- wall time only when runs are matched and complete;
- allocation/RSS when the change targets memory;
- any increased code complexity or retained-memory trade-off.

Structural wins may be recorded before wall-time qualification, but must be labeled structural rather than measured throughput wins.
