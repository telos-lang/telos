# MATCH001.C5.P2 Handoff

## Established Interfaces
- `CoverageSubject::{selector_provenance, arm_arguments_provenance}` carry interception provenance through `CoverageEngine` and `domain_cache`.
- `DomainDecomposition::ClosedSurface` and `useful_closed_surface_domain` enforce `ROOT-PROXY-LOCAL` exclusion and closed-surface exhaustiveness without wildcards.
- `checker::selector_interception` provides `extract_selector_provenance`, `extract_arm_arguments_provenance`, `resolve_selector_arm_refinement`, `merge_selector_refinement_into_proof`, `refine_arm_arguments_pattern`, and `active_single_arm_for_invocation`.
- `CheckingContext::active_selector_refinements` scopes active `SelectorBranchRefinement` facts to match arms, and `gadt_proof::apply_branch_proof` reduces matching `TypeData::AssociatedProjection` equalities.

## Deferred / Baseline Failures
- Class D: `semantic::capabilities::surfaces::inherited_typed_rest_contribution_preserves_parent_contracts` (`ReturnMismatch` on inherited rest method with no match or selector patterns).

## Next Action
Proceed to **`MATCH001.C6`** (Compiler-Owned `matches` / `not matches` Predicate & `if let`/`while let` Flow Closure).
