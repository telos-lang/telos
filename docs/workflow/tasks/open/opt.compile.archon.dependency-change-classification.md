---
ticket_code: T0178
legacy_id: ACQ-024
---

# opt.compile.archon.dependency-change-classification — Dependency-change classification and identity separation gate

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate validates observations; artifact/export/checked_body_frontier.rs checks portable keys and completeness.

**Remaining** Exercise implementation-only, interface and topology edits with independently validated current closure. Compare relocated products and executable bytes against cold compilation.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.



Priority P0 incremental; classifier structurally verified; actual cross-dependency implementation/interface reuse remains blocked. Owner T0049/T0095; T0093/T0094 and T0135 coordination. Classify exact artifact tuples versus same module-world digest or changed topology/module world; fail closed unless exact. Reject incompatible dependencies before freshness source scan and prior object admission. No change to portable identity or admitted executable authority. [Analysis](../../plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md).

Remaining: certified product-level interface authority and old-to-current identity relocation, open-world completeness, independently validated current dependency closure, byte parity, source-denied and edited dependency scenarios. No speedup claim.
