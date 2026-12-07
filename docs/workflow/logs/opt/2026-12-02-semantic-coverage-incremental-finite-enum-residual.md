# Semantic coverage — incremental finite-enum residual

Date: 2026-12-02
Subplan: [OPT-T40](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED (adopted historical stabilization evidence)

## Problem

Wide plain token enums in parser analysis exhausted query budgets through repeated general coverage decomposition. An independent artifact-root secondary ordinal collision also appeared with wide enums.

## Implemented change

Prior stabilization added targeted nominal variant-domain decomposition and PlainEnumResidual to `telos-semantic/src/checker/coverage/domain.rs` and `usefulness.rs`. Eligible plain payload-free, non-generic enum matches keep incremental remaining-case state and fall back to the general proof matrix for unsupported shapes. Budgeted traversal and deterministic witnesses are preserved. Artifact EnumContract root ordinals were separately corrected to avoid collisions; that correction is correctness, not a claimed speedup.

## Verification

The [historical focused log](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/wide-enum-test.log) records `cargo test -p telos-semantic --lib wide_enum_match_and_artifact_roots_do_not_exhaust_or_collide`: one passed, 0 failures (4.51 s debug test execution; not a matched benchmark). The regression checks a 128-case exhaustive match and artifact graph root closure. Current source inspection confirms PlainEnumResidual and the regression remain present. [Original stabilization record](../../type-system-stabilization/journal/2026-12-02-three-package-migration.md).

No new baseline or fresh timing comparison for this specific change. Guarded arms, alternative fallback, redundant cases, coverage witness determinism, 32/128/512 scaling and current-source retest are still required. This log adopts a verified earlier structural improvement; it does not attribute it to the current patch.
