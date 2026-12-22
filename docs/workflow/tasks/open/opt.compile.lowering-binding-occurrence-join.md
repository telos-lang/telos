---
ticket_code: T0202
---

# opt.compile.lowering-binding-occurrence-join — Join lowering bindings by source site

State: **OPEN**  
Priority: **P1**  
Proposals: [23](../../plans/optimization/compiler/incremental/23-join-lowering-bindings-by-source-site.md) · [28](../../plans/optimization/compiler/incremental/28-skip-empty-formal-binding-attachments.md)

## Implemented scope

Empty formal-binding attachments are skipped. A single nonempty attachment uses a scan; multiple attachments lazily use index_binding_occurrences and ordered_binding_occurrences. The recorded matched debug comparison covers the combined join and skip.

## Remaining acceptance

Qualify allocation budgets, full source-free/runtime lowering, collision and owner cases, edit/revert and release. Preserve callable-local binding identities, occurrence order and last-write behavior. Attribute combined gains once.

## Source and evidence

- [`index_binding_occurrences`](../../../../telos-core/src/modules/semantic_lowering.rs)
- [`ordered_binding_occurrences`](../../../../telos-core/src/modules/semantic_lowering.rs)
- [`project_module_lowering_with_source_analyses_and_wrappers`](../../../../telos-core/src/modules/semantic_lowering.rs)

Historical focused evidence is recorded in [lowering-index-binding-occurrences-by-source-site](../../logs/opt/2026-12-12-lowering-index-binding-occurrences-by-source-site.md) · [lowering-skip-empty-formal-binding-attachments](../../logs/opt/2026-12-12-lowering-skip-empty-formal-binding-attachments.md). These results came from the separate optimization worktree and include the limitations described in those records. The live source was inspected for this reconciliation. No tests or builds were run.

## Ownership

This ticket owns the scoped implementation and remaining acceptance above. Coordinate broader compilation and release qualification with [qualification baseline](opt.compile.qualification-baseline.md). Preserve the existing source, identity, authority and failure contracts.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 23 · Lowering binding occurrence join

For multiple nonempty attachments, retain the single module occurrence index keyed by complete source site. Gather with each callable’s own binding IDs, retain original occurrence order and declaration writes, and preserve last-write behavior. Keep the empty skip and single-attachment scan where appropriate.

**Acceptance**

Compare ordered inserts and complete lowering with the nested-loop oracle for shadowing, captures, duplicate ranges and missing sites. Check diagnostics, safety, first errors, budgets, edit/revert and source-free products. Measure total projection including temporary storage; attribute the combined 23/28 gain once.

[Planning record](../../plans/optimization/compiler/incremental/23-join-lowering-bindings-by-source-site.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/23-join-lowering-bindings-by-source-site.md)

Source entry points to recheck

- [telos-core/src/modules/compile.rs](../../../../telos-core/src/modules/compile.rs)
- [telos-core/src/modules/semantic_lowering.rs](../../../../telos-core/src/modules/semantic_lowering.rs)
- [telos-semantic/src/source_index/occurrence.rs](../../../../telos-semantic/src/source_index/occurrence.rs)
- [telos-semantic/tests/semantic/integration/source_index.rs](../../../../telos-semantic/tests/semantic/integration/source_index.rs)
- [telos-core/tests/core/language/algebraic_data/pattern_context.rs](../../../../telos-core/tests/core/language/algebraic_data/pattern_context.rs)

### 28 · Skip empty formal-binding attachments

Preserve the binding-block skip for attachments with no formal bindings. A parameterless callable may still bind locals. Preserve subsequent expression and safety passes and the nonempty path. The shared owner also covers the occurrence join in 23.

**Acceptance**

Compare missing and empty attachments, local bindings, shadowing and shared ranges against the original loop. Check complete range maps, lowering, diagnostics, observations, first failure and budgets after edit/revert. Record the skipped scans and total lowering time without counting savings twice.

[Planning record](../../plans/optimization/compiler/incremental/28-skip-empty-formal-binding-attachments.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/28-skip-empty-formal-binding-attachments.md)

Source entry points to recheck

- [telos-core/src/modules/semantic_lowering.rs](../../../../telos-core/src/modules/semantic_lowering.rs)
- [telos-semantic/src/source_index/occurrence.rs](../../../../telos-semantic/src/source_index/occurrence.rs)
- [telos-semantic/tests/semantic/integration/source_index.rs](../../../../telos-semantic/tests/semantic/integration/source_index.rs)
- [telos-core/tests/core/language/algebraic_data/pattern_context.rs](../../../../telos-core/tests/core/language/algebraic_data/pattern_context.rs)
