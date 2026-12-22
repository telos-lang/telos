---
ticket_code: T0200
---

# opt.artifact.portable-structural-evidence-index — Index portable structural evidence validation

State: **OPEN**  
Priority: **P1**  
Proposals: [09](../../plans/optimization/compiler/incremental/09-index-portable-query-evidence.md)

## Implemented scope

PortableStructuralIndexV4 provides bounded borrowed scratch for batch validation and refresh. The scan remains the overflow path. Historical differential tests and real Universe measurements cover the focused index.

## Remaining acceptance

Stress capacity overflow and fallback, qualify full admission and release. Preserve first errors, ambiguity, foreign-owner deferral and allocation budget behavior. The historical broader round-trip run had two failures with unproven baseline status.

## Source and evidence

- [`PortableStructuralIndexV4`](../../../../telos-compiler-artifact/src/query.rs)
- [`validate_portable_structural_fingerprints_v4`](../../../../telos-compiler-artifact/src/query.rs)

Historical focused evidence is recorded in [artifact-index-portable-structural-evidence](../../logs/opt/2026-12-12-artifact-index-portable-structural-evidence.md). These results came from the separate optimization worktree and include the limitations described in those records. The live source was inspected for this reconciliation. No tests or builds were run.

## Ownership

This ticket owns the scoped implementation and remaining acceptance above. Coordinate broader compilation and release qualification with [qualification baseline](opt.compile.qualification-baseline.md). Preserve the existing source, identity, authority and failure contracts.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 09 · Portable structural evidence index

Use the bounded borrowed validation view for batch validation and refresh. Preserve missing, unique and ambiguous owner outcomes, exact source/nominal identity and error precedence. Index construction must fall back with a pristine child budget when the scan would succeed.

**Acceptance**

Compare indexed and scan paths for collisions, foreign owners, wrong arms, forged rows, late duplicates and one-byte-short budgets. Require identical first errors and refreshed/encoded bytes. Measure owner/locality visits and hash bytes separately from total time.

[Planning record](../../plans/optimization/compiler/incremental/09-index-portable-query-evidence.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/09-index-portable-query-evidence.md)

Source entry points to recheck

- [telos-compiler-artifact/src/query.rs](../../../../telos-compiler-artifact/src/query.rs)
- [telos-semantic/src/artifact/export.rs](../../../../telos-semantic/src/artifact/export.rs)
- [telos-semantic/src/artifact/query_product_import.rs](../../../../telos-semantic/src/artifact/query_product_import.rs)
