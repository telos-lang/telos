---
ticket_code: T0205
---

# opt.semantic.source-target-collection-and-ordering — Collect source targets once and sort by borrowed identity

State: **OPEN**  
Priority: **P1**  
Proposals: [26](../../plans/optimization/compiler/incremental/26-collect-source-type-targets-once.md) · [27](../../plans/optimization/compiler/incremental/27-borrow-source-identities-during-sort.md)

## Implemented scope

collect_source_type_targets shares one traversal for three maps per module and the source-index sorts compare borrowed full identities. These changes share source-index parity and allocation qualification, with separate focused evidence.

## Remaining acceptance

Resolve or classify the two recorded source-index integration failures, verify expression ordering and interval winners, measure allocation and release cost. Preserve linked resolver authority, source order, diagnostic spans and edit/revert parity.

## Source and evidence

- [`collect_source_type_targets`](../../../../telos-semantic/src/source_index/builder.rs)
- [`build_source_semantic_index`](../../../../telos-semantic/src/session.rs)
- [`OccurrenceIndex::new`](../../../../telos-semantic/src/source_index/occurrence.rs)
- [`expression_products`](../../../../telos-semantic/src/source_index/mod.rs)

Historical focused evidence is recorded in [semantic-collect-source-type-targets-once](../../logs/opt/2026-12-12-semantic-collect-source-type-targets-once.md) · [semantic-borrow-source-identities-during-sort](../../logs/opt/2026-12-12-semantic-borrow-source-identities-during-sort.md). These results came from the separate optimization worktree and include the limitations described in those records. The live source was inspected for this reconciliation. No tests or builds were run.

## Ownership

This ticket owns the scoped implementation and remaining acceptance above. Coordinate broader compilation and release qualification with [qualification baseline](opt.compile.qualification-baseline.md). Preserve the existing source, identity, authority and failure contracts.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 26 · Source type target collection

Retain the single collection of three target maps per unchanged module/resolver authority and reuse the exact range map for conformance lookup. Preserve first contained BTreeMap entry, statement order, shadowing and previous/rebuild publication guards. Release temporary maps per module where safe; retain independent walks when resolver observations or mutations differ.

**Acceptance**

Compare full maps, requirements, ranges, diagnostics, edges and fingerprints against independent walks for edits, failure and revert. On the recorded fixture require 97 traversals and no extra resolver observations or budget changes. Measure total index time and temporary memory.

[Planning record](../../plans/optimization/compiler/incremental/26-collect-source-type-targets-once.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/26-collect-source-type-targets-once.md)

Source entry points to recheck

- [telos-semantic/src/session.rs](../../../../telos-semantic/src/session.rs)
- [telos-semantic/src/source_index/builder.rs](../../../../telos-semantic/src/source_index/builder.rs)
- [telos-semantic/src/resolver.rs](../../../../telos-semantic/src/resolver.rs)
- [telos-semantic/tests/semantic/integration/source_index.rs](../../../../telos-semantic/tests/semantic/integration/source_index.rs)
- [telos-semantic/tests/semantic/incremental/associated_types.rs](../../../../telos-semantic/tests/semantic/incremental/associated_types.rs)

### 27 · Borrow source identities during sorting

Retain stable borrowed comparisons of start, length, kind/role priority and full site identity for occurrences, and start, length and full identity for expressions. Preserve all three occurrence construction stages, tie order and interval priorities.

**Acceptance**

Compare complete sequences, target maps, interval winners, references, diagnostics and fingerprints against the cloning oracle. Cover equal keys with distinct payloads, nested/empty ranges, distinct owners and incremental shifts. Require zero sort-key identity clones and measure CPU, memory and command time after 26.

[Planning record](../../plans/optimization/compiler/incremental/27-borrow-source-identities-during-sort.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/27-borrow-source-identities-during-sort.md)

Source entry points to recheck

- [telos-semantic/src/source_index/occurrence.rs](../../../../telos-semantic/src/source_index/occurrence.rs)
- [telos-semantic/src/source_index/mod.rs](../../../../telos-semantic/src/source_index/mod.rs)
- [telos-semantic/src/identity.rs](../../../../telos-semantic/src/identity.rs)
- [telos-semantic/tests/semantic/integration/source_index.rs](../../../../telos-semantic/tests/semantic/integration/source_index.rs)
