# Planning decisions

| ID | Decision | Status |
|---|---|---|
| D01 | Preserve Iter/Iterate, exact associated types, for lowering | Existing authority |
| D02 | Cursor<T> and IndexedCursor<S,T> share lifecycle and position | User-approved architecture |
| D03 | Labeled transition product; StatefulCursor<S,T> shares state | Selected candidate, C1 gate |
| D04 | No implicit cloning; factory freshness by contract | Proposed |
| D05 | Explicit leaf Iter and explicit collection Iterate; inherited next witness | Baseline, C0/C1 gate |
| D06 | Automatic source conformance only after coherence ratification | Gated |
| D07 | Remove Iterators; module functions distributed by implementation | Revised selected direction |
| D08 | Preserve live/snapshot/fail-fast/immutable/consuming semantics | Existing policy |
| D09 | Retain optimized native/tree paths if abstraction hurts | Proposed |
| D10 | Audit exact Cursor and module/declaration identity before migration | Proposed |
| D11 | Broader typed Family/Method/object acceptance | Gated |
| D12 | No new syntax/opcodes/implicit deriving | Proposed |
| D13 | Exceptions propagate; state commits on successful transition | Proposed |
| D14 | IndexedIter enumeration distinct from IndexedSourceIter | Proposed |
| D15 | iterable(_) canonical repeatable-source constructor; no duplicate fromFactory | Selected direction |
| D16 | No generic constructor exports into root prelude | Selected direction |
| D17 | SequentialSource default sequentialCursor, no auto evidence | Candidate, C0/C3 gate |
| D18 | Add base/cursors/sources first; adapter/consumer relocation compatibility-gated | Proposed |
| D19 | successors, cycle, bound reader overload and convenience aliases outside baseline | Deferred |
