---
id: COLL007.C1.P1
kind: plan
status: IN_PROGRESS
completion: PARTIAL
verification: BASELINE_BLOCKED
---

# Independent foundation slice

## Implemented in production

- D028 sticky exhaustion for ListIter, BufferIter, IndexedDictIter,
  OrderedSetIter, MutableBagIter and MutableBagEntriesIter. Preserve prior
  live traversal before first None; do not ratify R005.
- D031 List direct at/subscript and direct writes reject negative indices;
  optional get normalizes and checks before raw read; fallback receives
  original index only on miss. The default-valued subscript retains its
  separate legacy normalization contract pending complete D031 audit.
- C02 bounded BufferObject host storage: insert/remove, fallible range copy,
  and Clone preserving reserved capacity. These are host mechanics only;
  no source selectors or frozen nominal class. Existing Buffer/Slice view
  contracts remain unchanged; shifts may only be used by private storage
  with no positional aliases.
- P05 empty/singleton List rawReplaceSlice fast paths; multi-element self-splice
  retains snapshot-before-mutation. No compiler send elimination or changed
  dispatch guard. No new catchable resource-budget semantics asserted.
- Tests: bounded storage unit cases, all small splice spans differential model,
  source integration cases for strict List and six cursor types, updated
  existing collection contract harness for strict List vs optional Tuple.

## Next work

1. Rebuild after callable/evidence work stabilizes; run focused tests and
   regenerate Universe artifact using normal project workflow, not the stale
   binary. Resolve any collection-specific failures.
2. Complete remaining D031 migration (Array/Bytes and their test callers).
3. C01: trace exact effective bilateral evidence through updated capability
   and selector-domain coverage machinery. Ratify R001 and R006 capture
   contracts before production dependent topology; no ad-hoc current-world
   comparator.
4. C02: select separate nominal FrozenStorage and private bounded facade or
   equivalent proven representation; integrate source/GC/native contracts and
   artifact/static stance. No public Buffer shifts.
5. Promote reference collections only after prerequisite gates; retain
   failure-atomic heap and composite admission blockers.
