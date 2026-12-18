# Symbolic header equality and source activation — 2026-12-18

## Scope

This receipt qualifies the Workstream A semantic tranche that makes declaration-owned header equality consumable by ordinary checker admission without choosing a canonical representative for two symbolic associated projections. It also restores the preserved `HeaderAssumed` semantic-dispatch path and removes an invalid global-candidate search for rigid direct lexical projections.

## Implemented contracts

- Checker equality now exposes `GenericEquivalenceProof` rather than collapsing header proof state to `bool`.
- Declaration-owned header equality is consulted only for two symbolic associated projections after identity/direct/branch-local equality fails.
- Contextual scalar realization is considered only after lexical equality returns definitive `NotProven`; blocked/cancelled/budgeted equality cannot publish `EmbedReal`.
- Header equality scans the complete declaration-owned header and reports conflicting endpoints as `Ambiguous` rather than selecting the first source-order equality.
- `HeaderAssumed` semantic dispatch remains distinct from direct assumed slots.
- A rigid type parameter with an exact direct lexical conformance and an authenticated associated requirement remains symbolic before global derived/exact candidate discovery. This prevents unrelated implementations from specializing an abstract lexical parameter and removes the repeated proof-search cost observed in `IterSupport.group`.

## Focused qualification

Passed:

- `types::projection::proven_condition_tests::rigid_lexical_projection_stays_symbolic_before_derived_candidate_discovery`
- `types::projection::proven_condition_tests::checker_projection_memo_replays_only_completed_blocked_parameter_goals`
- `generic_evidence::tests::lexical_header_equivalence_preserves_missing_surface_and_unresolved_arguments`
- `symbolic_header_item_equality_admits_callback_without_scalar_realization`
- all four semantic `header_assumed_dispatch` tests

The symbolic callback witness verifies that the nested projection remains symbolic, no contextual realization is attached, no `EmbedReal` dependency is published, and the source trait surface is recorded.

## Broader qualification

`generic_associated_constraints`: **24/25**. The only failure is the inherited assertion:

```text
associated_specialization_elaborates_to_conforms_and_equivalent
Equality must be canonically oriented (left <= right)
```

`algebraic_realization`: **11/14**. The three failures are unrelated unresolved `cos`/`sin` diagnostics from `universe:numeric.float_complex`. A pristine `git archive HEAD` baseline reproduces the same three failures, so this tranche does not regress that filter.

## Canonical source result

A fresh debug CLI build with `CARGO_INCREMENTAL=0` and `TELOS_UNIVERSE_ARTIFACT_STRICT=1` advances through canonical Universe semantic analysis. The former `Folds.foldMap` symbolic-equality failure and the subsequent `IterSupport.group` 10,000-step budget failure are gone.

Lowering then fails closed at the intended next architectural boundary:

```text
lowering projection error in universe:collection.bag:
contextual realization cannot lower this generic evidence shape:
header witness dispatch requires executable entry transport
```

This is the Workstream A2 boundary. Source `HeaderAssumed` semantics are canonical; executable header witness transport is not yet activated.

## Performance localization

Before the rigid lexical projection correction, repeated `<I as Iterate>::Item` / `Cursor` normalization entered global candidate discovery and cost roughly 669 steps per query. With the authenticated direct-lexical symbolic return, direct projections require only root/subject normalization, nested header projections are substantially cheaper, and `IterSupport.group` completes below the query budget (observed around 5.1k steps versus the prior ~7.5k baseline and the recovered >10k failure).

Temporary tracing used to localize this was removed before qualification.
