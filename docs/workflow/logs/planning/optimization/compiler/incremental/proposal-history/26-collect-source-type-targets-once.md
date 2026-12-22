> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 26 · Collect all source type targets in one walk per module

Canonical owner [T0205](../../../../../../tasks/open/opt.semantic.source-target-collection-and-ordering.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

Definite repeated work on source-index builds. The largest case was Measure's `standard.kinds`, where 147 conformance statements each triggered the same module walk. Apply only where source products are requested.

Planning only, 2026-12-12. [Debug controls and limits](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md).

## Why the results are reusable

[build_source_semantic_index](../../../../../../../../telos-semantic/src/session.rs#L19248) calls [resolve_type_reference_targets inside each conformance](../../../../../../../../telos-semantic/src/session.rs#L19359), then [asks for three products](../../../../../../../../telos-semantic/src/session.rs#L19401) for every rebuilt module. [All three helpers](../../../../../../../../telos-semantic/src/source_index/builder.rs#L120) initialize the same `TypeReferenceTargetCollector`, visit the entire statement list with empty initial binders and return a different field. Each already computes the other fields.

The input is the same module, parsed program and [linked resolver](../../../../../../../../telos-semantic/src/resolver.rs#L633) within this index build. Mutations to associated projection output never feed that traversal. The trait range filter is the only per-conformance work here that needs the returned map. The [resolver has interior state](../../../../../../../../telos-semantic/src/resolver.rs#L20). Restrict reuse to an unchanged authority within this call. Retain independent walks for any resolver whose lookup records an observable sequence or can see mutations between walks.

| Cold `details` | Per-impl walks | Rebuilt modules | Total walks now | Per-impl ms | Three publication loops ms |
|---|---:|---:|---:|---:|---:|
| Testkit | 17 | 17 | 68 | 7.83 | 7.32 |
| Hypothesis | 44 | 43 | 173 | 9.94 | 14.81 |
| Measure | 158 | 37 | 269 | 130.08 | 9.06 |
| Total | 219 | 97 | 510 | 147.85 | 31.19 |

One walk per module removes 413 of 510 traversals on these inputs. The 179.03 ms combined interval includes necessary collection and publication inserts. All 19 modules with conformance walks also needed publication. Even retaining the first walk in each of these 19 modules, the 200 later conformance walks alone took 143.10 ms. The independent `extra` run measured 122.63 ms for Measure's conformance walks alone. Standalone Measure spent only 1.37 ms in the entire check-only source-index phase. Do not extrapolate to that path.

## Plan and oracle

1. Return all collector fields from one private helper. Keep the existing public projections intact for isolated callers. Retain a test reference that runs the original traversals independently.
2. Compute once on the first conformance or when the module needs publication. Reuse the exact range map for each trait reference. Preserve the first contained entry in `BTreeMap` iteration order, including overlaps, missing targets, multiple trait refs and shadowed generic names. Leave associated member collection in statement order.
3. Retain the current `previous` and `rebuild_modules` publication guard. A conformance may still require a lookup when publication is skipped. Move the three outputs into the existing insertion loops, preserving order and module ownership. Prefer releasing each module's maps immediately if the two loops can safely be fused. Avoid retaining results across snapshots.
4. Compare complete target maps, associated requirements, declaration and reference ranges, diagnostics, dependency edges, semantic and presentation fingerprints. Include [owner-qualified projections](../../../../../../../../telos-semantic/tests/semantic/integration/source_index.rs#L275), [impl members](../../../../../../../../telos-semantic/tests/semantic/integration/source_index.rs#L1762) and [associated type rename](../../../../../../../../telos-semantic/tests/semantic/incremental/associated_types.rs#L305). Exercise unchanged modules, edit, failure and revert against fresh analysis.

Require 97 traversals on this fixture, no extra resolver observations or budget changes and lower total index time including temporary storage. Reject any difference in the first failing location or editor navigation.
