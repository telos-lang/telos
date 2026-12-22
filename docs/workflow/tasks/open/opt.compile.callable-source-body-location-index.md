---
ticket_code: T0199
---

# opt.compile.callable-source-body-location-index — Index source callable body locations

State: **OPEN**  
Priority: **P1**  
Proposals: [08](../../plans/optimization/compiler/incremental/08-index-source-body-locations.md)

## Implemented scope

CallableSourceIndex and indexed_source_body_for_callable select locations within the exact source generation. The scan remains the fallback for detached sources and non-primary definitions. Focused source-index oracle and scale measurements are recorded.

## Remaining acceptance

Qualify class-member scale, direct body handoff and production parity on edited and reverted sources. Preserve ordinal, initializer and definition-origin identity. Release and isolated construction attribution remain open.

## Source and evidence

- [`telos-semantic/src/semantic_shard.rs`](../../../../telos-semantic/src/semantic_shard.rs)
- [`indexed_source_body_for_callable`](../../../../telos-semantic/src/session.rs)
- [`source_callable_index_matches_scan_across_generation_and_ordinals`](../../../../telos-semantic/src/session.rs)

Historical focused evidence is recorded in [semantic-index-callable-source-bodies](../../logs/opt/2026-12-12-semantic-index-callable-source-bodies.md). These results came from the separate optimization worktree and include the limitations described in those records. The live source was inspected for this reconciliation. No tests or builds were run.

## Ownership

This ticket owns the scoped implementation and remaining acceptance above. Coordinate broader compilation and release qualification with [qualification baseline](opt.compile.qualification-baseline.md). Preserve the existing source, identity, authority and failure contracts.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 08 · Source callable body location index

Keep source-generation-local coordinates for canonical function/member identities and refresh them on each source generation. Forward an already selected body where possible; preserve scan fallback for detached or non-primary definitions. Preserve overload, side, indexer and initializer/factory distinctions.

**Acceptance**

Compare index and scan for duplicate selectors, deleted first arms, range shifts, rejected declarations, replacement and rollback. Scale 16/64/256/1,024 members; require one ordinal traversal per generation and no prefix scans on indexed hits. Measure index construction and release cost.

[Planning record](../../plans/optimization/compiler/incremental/08-index-source-body-locations.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/08-index-source-body-locations.md)

Source entry points to recheck

- [telos-semantic/src/semantic_shard.rs](../../../../telos-semantic/src/semantic_shard.rs)
- [telos-semantic/src/module_functions.rs](../../../../telos-semantic/src/module_functions.rs)
- [telos-semantic/src/checker/declaration_signature.rs](../../../../telos-semantic/src/checker/declaration_signature.rs)
- [telos-semantic/src/session.rs](../../../../telos-semantic/src/session.rs)
- [telos-semantic/src/db/query.rs](../../../../telos-semantic/src/db/query.rs)
