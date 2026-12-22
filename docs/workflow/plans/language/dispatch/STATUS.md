# Status

> [T0230 — Complete typed dispatch and reflection migration](../../../tasks/open/lang.dispatch-and-reflection.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Planning drafted from live source inspection, 2026-11-30. Implementation underway; no complete checkpoint certified. Pack reification and fixed Message G now implemented; see [Pack/Message receipt](../../../logs/planning/language/dispatch/journal/2026-11-30-pack-message-g.md). Root observational reflection, descriptive method tables, and initial explicit exact acquisition landed locally; see [root reflection receipt](../../../logs/planning/language/dispatch/journal/2026-11-30-root-reflection.md) and [descriptive reflection/acquisition receipt](../../../logs/planning/language/dispatch/journal/2026-11-30-descriptive-reflection-acquisition.md).

Shared instantiated physical argument admission now implemented for descriptive reflection, checked rest sends and exact DynamicMethod activation; generic multi-arm checked selection partially integrated. See [arm contract receipt](../../../logs/planning/language/dispatch/journal/2026-11-30-instantiated-arm-contract.md).

Canonical exact-selector mapping now feeds fixed-label Dynamic-G inference, rest admission, descriptor selection, interception and attribute projections; see [lane mapping receipt](../../../logs/planning/language/dispatch/journal/2026-11-30-canonical-lane-mapping.md).

K04 declaration-owner specialization, `Self`/associated-type projection reduction, trait `TypeConstructor` materialization, and conformance-evidence transport are now implemented and verified across direct sends, `Dynamic`, `Message#send(to:)`, `Interception`, `MethodTable`/`DynamicRoute`, and `DynamicMethod`; see [K04 specialization & conformance receipt](../../../logs/planning/language/dispatch/journal/2026-11-30-k04-specialization-conformance.md).

| Area | Observed status | Required next action |
|---|---|---|
| Selectors/route kernel | mechanisms present | parity, structural pattern and exact/rest audit |
| Families | live bound, unbound, associated declarations present; Dynamic/frozen public classes absent from inspected callable declarations | migrate APIs, prove source/static/runtime/artifact parity |
| Methods | initial Behavior.acquire and selector-scoped DynamicMethod implemented; typed conversion and activation incomplete | holder/evidence transport, invokeOn, freezing, legacy migration |
| Reflection | root methodFor, MethodTable and DynamicRoute expose descriptive results; exact acquisition separate | Pack reification and inherited multi-arm effectiveMethods regression pass; public Pack descriptor refinement pending review; static rejection, conditional/proxy cases, artifact and viewer parity |
| Typed dispatch | fixed Message G retained; shared argument admission for checked rest sends and DynamicMethod; partial generic multi-arm selection | complete conformance evidence, structured boundary errors, remaining legacy entry paths and Family gateway |
| Mediation | Invocation/Transformation/Proxy declarations exist; outdated types and surface inference | explicit S, mapped provenance, portability |
| Structural reflection | shape types present; public observation needs comparison | complete viewer-scoped projection |
| Artifacts | semantic import/dispatch seams present | remeasure source-free and fresh-build compatibility |
| Tests | core all-target check and isolated fresh Universe build passed; reflection 10/10; Message 5/5; focused rest interception 1/1; dynamic rest attributes 4/4; continuation dependency 1/1; Pack planner and round-trip each pass; prior GC 15/19 | inline constructor/sequence lowering failures, corpus migration and checkpoint gates remain |

Concurrent edits in unrelated areas and possibly callable implementation are present; do not revert them. Historical HANDOFF-checked-dispatch-c10-c11.md refers to a different worktree and date; its failure counts and deferred decisions are hypotheses, not current facts. The generated inventories are a syntax/text census, not an exhaustive semantic parser. Review prose-only API obligations manually.

The curated architecture/type-implementation-register.tsv assigns 206 named types/legacy candidates to checkpoints, source targets and implementation mechanisms. Generated raw census includes illustrative types and duplicate occurrences; it is not the canonical type count.
