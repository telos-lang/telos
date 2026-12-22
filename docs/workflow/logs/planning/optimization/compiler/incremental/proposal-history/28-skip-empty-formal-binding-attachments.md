> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 28 · Skip occurrence scans for callables without formal bindings

Canonical owner [T0202](../../../../../../tasks/open/opt.compile.lowering-binding-occurrence-join.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

**Definite skip.** This is the cheapest independent part of the [lowering join](../../../../../../plans/optimization/compiler/incremental/23-join-lowering-bindings-by-source-site.md). It needs one empty-input check and no index. Measure it first and subtract it from 23.

Planning only, 2026-12-12. [Debug controls and limits](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md).

## Zero useful writes

In [module lowering](../../../../../../../../telos-core/src/modules/semantic_lowering.rs#L3885), a callable can have an attachment with zero `formal_bindings`. The code constructs an empty map and walks every occurrence anyway. Filtering the `extra` probe by zero entries in `binding_by_site` gives the following disjoint subset of the 762 attachment loops.

| Dependency | Empty attachments | Target lookups | Binding targets found | Writes | Scan ms |
|---|---:|---:|---:|---:|---:|
| Testkit | 45 | 16,918 | 3,879 | 0 | 14.48 |
| Hypothesis | 104 | 51,128 | 11,762 | 0 | 59.36 |
| Measure | 206 | 186,617 | 9,969 | 0 | 156.12 |
| Total | 355 | 254,663 | 25,610 | 0 | 229.96 |

Each `JOIN` row records occurrence count, number of binding targets, successful inserts and map length. Pair it with the preceding `DISC occ-join` interval. All 355 empty maps produced zero inserts. This class of work consumed about 230 ms of serial scan time out of 574 ms in 23. The timer includes probe counters. Any further improvement in the same loop must come from the remaining 344 ms.

## Why the skip is exact

The local map is built exclusively from the current attachment. An empty input has no declaration ranges to publish and cannot match a target. [target_for](../../../../../../../../telos-semantic/src/source_index/occurrence.rs#L255) reads an immutable map without diagnostics, dependency recording or query charges. Even a matching site in another callable has no authority here. The rest of this iteration contains no other effects. Empty parameter lists alone do not establish this condition because a body can bind locals.

## Change and verification

1. Immediately after the existing `formal_attachment` check, continue the callable loop when `attachment.formal_bindings.is_empty()`. Leave every nonempty case and the subsequent expression and safety passes unchanged. If the loop acquires another responsibility, restrict the guard to the binding block.
2. Compare with the existing loop on missing attachments, present empty attachments, a parameterless callable with local bindings, shadowed reads and two callables sharing a source range. Include [formal attachment identity](../../../../../../../../telos-semantic/tests/semantic/integration/source_index.rs#L1394) and [failed pattern scope](../../../../../../../../telos-core/tests/core/language/algebraic_data/pattern_context.rs#L23). Compare the complete range map, lowering, diagnostics, observations, first failure and budget behavior after edit and revert.
3. On the same inputs require 407 remaining scans, 286,839 lookups and all 4,447 original occurrence writes. Check total lowering time without loop timers. Reprice 23 only after this gate.
