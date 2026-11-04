---
id: PROOF-REFINEMENT-MEASURE.P2
kind: walkthrough
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: codex/proof-refinement-measure-integration
source_test_base_head: 4d029b722e32bc9cd96107ac9c562ca5fecbcf23
handoff_head: 07f87db0f242702a3984962ade725cd38c170070
---

# P2 walkthrough — partial execution

## Outcome

P2 remains partial. Focused semantic, proof-refinement, projection, and
dependency regressions pass. The source-denied provider acceptance gate fails
before provider construction because full canonical Universe publication
cannot attach a formal identity to the body-local `sub` binding in
`LineMap.init`. The user directed that this source-binding repair remain a
separate prerequisite, so it was not included in P2.

## Changes present in the worktree

- Canonical and scoped artifact import now reconstructs
  `StaticApplication`, retaining the definition, ordered arguments, and result
  kind. Import rejects an application whose result kind disagrees with its
  declared kind.
- Regression coverage checks static-application substitution identity,
  canonical/scoped artifact round-trip, trusted proof context in application
  and residual identities, proof substitution and conflicting-binding
  invalidation, and the closed resolver missing-law diagnostic.
- Source-backed static evaluation now maps `throw` to the same static-raise
  failure class used by canonical lowering.
- The two tuple iterator construction sites use explicit
  `TupleIterator<***Es>.call(self)` calls. This restores parseable Universe
  source while preserving the intended primary `call` selector; complete-pack
  inference remains unresolved and outside P1.

## Focused verification

All listed commands were run with `RUSTFLAGS=''` and passed:

```sh
cargo test -p telos-semantic --lib open_static_application -j 2 -- --test-threads=1 --nocapture
cargo test -p telos-semantic --lib trusted_condition -j 2 -- --test-threads=1 --nocapture
cargo test -p telos-semantic --test semantic closed_static_application_reports_the_resolvers_missing_law -j 2 -- --test-threads=1 --nocapture
cargo test -p telos-semantic --test semantic static_type_application -j 2 -- --test-threads=2 --nocapture
```

The following eight semantic regressions each passed individually:

```text
open_branch_proof_refinement_typechecks_without_closed_specialization
branch_local_proof_refinement_escape_is_rejected_at_join
consumed_branch_proof_does_not_taint_a_later_independent_result
open_runtime_proof_branch_does_not_publish_runtime_evidence
static_while_loop_proof_condition_scope
projection_in_proven_conformance_branch_checks_and_reduces
projection_without_evidence_does_not_normalize
closed_false_equivalence_selects_the_next_branch
```

`exported_const_value_change_invalidates_importer` also passed.

## Blocked acceptance evidence

The P2 exit command selected one test and failed before provider construction:

```sh
RUSTFLAGS='' cargo test -p telos-core --test core open_proof_resolver_specializes_from_source_denied_provider_artifact -j 2 -- --test-threads=1 --nocapture
```

The failure is `CanonicalImage(IncompletePublication(...))` in
`telos-core/tests/core/modules/package_chain_support.rs:41`. The exact missing
attachment is for `LineMap.init`'s body-local `sub`, `BindingId(1)`, source range
`1405..1408`. The gate did not reach provider artifact construction, source
deletion, or consumer execution.

The strict P1 G1 source gate was also refreshed after the tuple syntax repair.
It selected one test and failed with six diagnostics: three incompatible
`Iterable` conformances, one incomplete `TypeTest` conformance, and two
`type.generic.underconstrained` diagnostics at the explicit tuple iterator
factory calls. No tuple parse error remains. The full census is recorded in
`CHECKPOINT.md`.

No artifact currentness test or artifact refresh was performed. The worktree
contains unrelated staged and untracked changes; none were staged or altered
during this work. The branch tip also advanced to `07f87db0f` during this pass
through the separate documentation commit `BW-053/BW-054`; that commit changes
only `docs/buildwork/` files and does not overlap the tested semantic sources.
