> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 23 · Resolve occurrence targets once per lowered module

Canonical owner [T0202](../../../../../../tasks/open/opt.compile.lowering-binding-occurrence-join.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

Likely win. A module's occurrence targets stay fixed while lowering iterates callable attachments. The compiler can perform one lookup per occurrence and replay matches in the original order.

Planning only, 2026-12-12. [Debug controls and limits](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md).

## Measured join

On a [lowering cache miss](../../../../../../../../telos-core/src/modules/compile.rs#L4666), [project_module_lowering_with_source_analyses_and_wrappers](../../../../../../../../telos-core/src/modules/semantic_lowering.rs#L3885) builds a callable-local site map, emits declarations and then walks every occurrence in the module. [target_for](../../../../../../../../telos-semantic/src/source_index/occurrence.rs#L255) is a lookup in the same immutable `exact_targets` map throughout.

| Cold `extra` | Attachments | Current lookups | One pass per module | Occurrence writes | Loop ms |
|---|---:|---:|---:|---:|---:|
| Testkit | 154 | 79,613 | 5,261 | 962 | 77.25 |
| Hypothesis | 282 | 231,122 | 13,136 | 2,857 | 297.37 |
| Measure | 326 | 230,767 | 6,147 | 628 | 199.62 |
| Total | 762 | 541,502 | 24,544 | 4,447 | 574.24 |

The one-pass column includes all 97 modules, even those without an attachment. At least 516,958 lookups can disappear. The timer covers the occurrence loop including retained hits and writes. 574.24 ms is the gross serial ceiling before indexing, gathering and ordering. The rest of binding projection stays outside that estimate. A lowering reuse hit has no saving.

## Incremental cost after the empty-input skip

[28](../../../../../../plans/optimization/compiler/incremental/28-skip-empty-formal-binding-attachments.md) removes the 355 scans that cannot write. The remaining 407 attachments cover 67 modules and 286,839 lookups. The first nonempty attachment per module accounts for 23,878 lookups. Reusing those targets removes a further 262,961 lookups. The remaining scans cost 344.29 ms in total, including 26.95 ms for the first nonempty pass per module. These are subsets of the same trace, so count the original 574.24 ms only once.

## Preserve the exact write sequence

1. At the first nonempty attachment, enumerate the module's `occurrences.all()` once. Use the existing `target_for(&occurrence.site)`. For `SemanticTargetId::Binding(site)` only, append the occurrence ordinal and range to a list keyed by the complete target `SourceSiteId`. Borrow within this projection and drop the lists at module exit.
2. Keep the outer callable order and its `binding_by_site` collection unchanged, including duplicate-site overwrite behavior. Emit formal declaration ranges first as today. Gather rows for its sites with the callable's own `BindingId`, order by original occurrence ordinal, then insert the ranges. Keep a direct scan for a single attachment if measurement justifies it.
3. This is the same ordered subsequence selected by the existing pair of lookups. Two sites can share a range. Site order or a global range merge could change the last write. A callable-local ID must never identify a binding in another callable. Keep missing attachments, unresolved occurrences and advisory targets out of the result exactly as before.

## Acceptance

Use the nested loop as a test-only oracle. Compare the ordered inserts and complete lowering, including read safety, diagnostics, first projection error and emitted package products. Include shadowing, captures, nested patterns, duplicate ranges, repeated target sites and missing source sites. Start with [formal attachments](../../../../../../../../telos-semantic/tests/semantic/integration/source_index.rs#L1394) and [shared pattern bindings](../../../../../../../../telos-core/tests/core/language/algebraic_data/pattern_context.rs#L31). Compare fresh and reused lowering after edit and revert.

Hold occurrence count fixed and vary attachment count. Require a bounded single target pass, unchanged 4,447 occurrence writes on this fixture and lower total projection time including temporary storage. Preserve query and allocation budget outcomes. Recheck relevance on the product selected by [04](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md).
