---
ticket_code: T0204
---

# opt.artifact.type-root-entry-registration — Register type roots in one tree search

State: **OPEN**  
Priority: **P1**  
Proposals: [25](../../plans/optimization/compiler/incremental/25-register-type-roots-with-one-tree-search.md)

## Implemented scope

TypeExportContext::register_root uses the BTreeMap entry API after lineage and graph-closure checks. Historical focused and matched debug evidence covers error precedence, graph bytes and registration time.

## Remaining acceptance

Complete allocation-budget and broad export qualification, full metadata determinism and release. Preserve exact duplicate-key errors, graph ordering and budget outcomes.

## Source and evidence

- [`TypeExportContext::register_root`](../../../../telos-semantic/src/types/artifact.rs)
- [`optimization_root_entry_preserves_error_precedence_and_graph_bytes`](../../../../telos-semantic/src/types/artifact.rs)

Historical focused evidence is recorded in [semantic-register-type-roots-entry](../../logs/opt/2026-12-12-semantic-register-type-roots-entry.md). These results came from the separate optimization worktree and include the limitations described in those records. The live source was inspected for this reconciliation. No tests or builds were run.

## Ownership

This ticket owns the scoped implementation and remaining acceptance above. Coordinate broader compilation and release qualification with [qualification baseline](opt.compile.qualification-baseline.md). Preserve the existing source, identity, authority and failure contracts.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 25 · Type root registration

Keep lineage and graph-closed checks in their original order and retain the single BTreeMap entry search. Equal roots retain the existing value; conflicting roots report the incoming key with unchanged error precedence. Preserve graph closure and binder selection.

**Acceptance**

Compare old and entry paths for new, equal, conflicting, foreign and closed roots, including combined errors. Compare map state, exported IDs, bytes, limits and imports. Require one descent per new key and measure total registration/projection without per-lookup timers.

[Planning record](../../plans/optimization/compiler/incremental/25-register-type-roots-with-one-tree-search.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/25-register-type-roots-with-one-tree-search.md)

Source entry points to recheck

- [telos-core/src/modules/package_artifact.rs](../../../../telos-core/src/modules/package_artifact.rs)
- [telos-semantic/src/types/artifact.rs](../../../../telos-semantic/src/types/artifact.rs)
- [telos-compiler-artifact/src/semantic/type_store.rs](../../../../telos-compiler-artifact/src/semantic/type_store.rs)
- [telos-core/tests/core/modules/package_acceptance.rs](../../../../telos-core/tests/core/modules/package_acceptance.rs)
