---
ticket_code: T0191
legacy_id: ACQ-037
---

# opt.compile.archon.portable-dependency-frontier — Portable observed dependency frontier

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/artifact/export/checked_body_frontier.rs defines CheckedBodyDependencyFrontier and relocation; checked_body_roundtrip.rs validates source attachment.

**Remaining** Extend typed frontier family audits and reject missing, changed, duplicate or unsupported observations. Reconstruct against source-denied receiving generations before enabling acquisition.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.



P0, T0094/T0095. ACQ-037 A: PORTABILITY_VERIFIED for DataDeclaration. ACQ-037 B.1/B.2: PORTABLE_FRONTIER_AND_CURRENTNESS_VERIFIED — compiler-private typed frontier supports the selected 15/15 families and 219/219 Ecom observations, exact relocation has 0 lost/added/changed rows, duplicate conflicts/incomplete/unsupported frontiers reject, and the receiving SemanticDb validates original observations through the existing mutation-free live-publication authority. ACQ-037 C: ENUM_PORTABILITY_AND_COMPLETENESS_VERIFIED — store-aware EnumDeclaration digest repairs raw-slot instability and audited omitted enum/variant/constructor/case/visibility semantics; focused regression, structural artifact reconstruction, 10/10 neighboring fingerprint tests, debug build and Ecom cold/edit pass. No ordinary artifact policy promotion, provider installation, release run or latency claim. Remaining: evidence-driven portability audit for other families and DataDeclaration expansion completeness, then complete source-only value authority and ACQ-038 provider-free installation. [Frontier analysis](../../plans/optimization/compiler/archon/analysis/portable-observed-callable-dependency-frontier.md) · [Enum analysis](../../plans/optimization/compiler/archon/analysis/portable-enum-declaration-fingerprints.md) · [B evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-037b-20261208/) · [C evidence](../../logs/planning/optimization/compiler/archon/evidence/acq-037c-20261208/).
