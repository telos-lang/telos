# MATCH001.C5.P2 Walkthrough — `CallSite<S>` / `Intercept<S>` Closed-Surface Coverage, `ROOT-PROXY-LOCAL` & Branch Proof Reduction

- **Completion State:** `IMPLEMENTED`
- **Verification State:** `FOCUSED_TESTED`

## Changes Made
- **Provenance structs (`telos-semantic/src/checker/coverage/subject.rs`):** Added `SelectorSubjectProvenance` and `ArmArgumentsProvenance` to `CoverageSubject` (preserving `Eq + Hash + PartialEq` for `domain_cache`).
- **Closed-surface coverage (`telos-semantic/src/checker/coverage/{domain.rs, selector_domain.rs, usefulness.rs}`):**
  - Added `DomainDecomposition::ClosedSurface { entries, rest_entries, exclude_reserved_root }` for closed `TypeData::Surface` rows (`SurfaceRowTail::Closed`).
  - Implemented `useful_closed_surface_domain` honoring `ROOT-PROXY-LOCAL` (`is_reserved_any_root_selector`, marking `#toString` `Impossible`, `MC-SEL-01`), tracking both exact entries and `SurfaceRestEntry` domains, and failing closed (`BlockReason::ReflectionBoundary`) on partially sliced rest domains.
- **Interception provenance & refinement (`telos-semantic/src/checker/selector_interception.rs`, NEW):**
  - Extracted `SelectorSubjectProvenance` for `Site::Sel` / `Arm::Sel` (`CallKeySelector`), `invocation.selector`, and `transformation.selector`, and `ArmArgumentsProvenance` for nested `invocation.arguments` inside multi-arm `#sel` branches (`MC-SEL-03`).
  - Implemented `resolve_selector_arm_refinement` (exact route lookup via `effective_route` + `specialize_declared_rest_domain_arm`, pattern narrowing via `pick_surface_fragment` with single-exact-selector collapse, and reachable-only OR intersection).
  - Fixed `store.surface_from_row(row_id)` (`TypeData::Surface`) vs `store.surface_row_type(row_id)` (`TypeData::SurfaceRow`) so narrowed fragments preserve proper-type surface representation.
  - Added `refine_arm_arguments_pattern` and `active_single_arm_for_invocation` without conflating `Site::Arguments` with `Arm::Arguments` (`CALL-NO-ARM-CONFLATION`).
- **Checker & proof hooks (`telos-semantic/src/checker/{mod.rs, context.rs, expression.rs, gadt_proof.rs}`):**
  - Added scoped `CheckingContext::active_selector_refinements` (saved/restored per match arm alongside `active_local_constraints`).
  - Extended `gadt_proof::apply_branch_proof` to reduce `TypeData::AssociatedProjection` against `TypeConstraint::Equal` equations.
  - Wired `selector_refinement` into `MatchArmResolution`, intersected `selector_refinements` across reachable OR alternatives in `pattern_common_proof`, and narrowed `invocation.arguments` in `synthesize_get_property` for single-arm refinements.

## Verification Evidence
- `RUSTFLAGS='' cargo test -p telos-semantic --lib checker::coverage::selector_domain::tests` — **2 passed; 0 failed** (`closed_surface_exhaustive_and_excludes_reserved_root` verifies `#toString` `Impossible`, 5-arm `Store` closure exhaustive without wildcard)
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::surfaces` — **28 passed; 1 failed** (sole failure `inherited_typed_rest_contribution_preserves_parent_contracts` classified **Class D**: unrelated inherited rest-method return typing with no match or selector patterns)
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::` — **216 passed; 0 failed; 7 ignored**
