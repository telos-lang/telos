---
id: PROOF-REFINEMENT-MEASURE.P2
kind: walkthrough
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: codex/proof-refinement-measure-integration
source_test_base_head: 4d029b722e32bc9cd96107ac9c562ca5fecbcf23
previous_handoff_head: 07f87db0f242702a3984962ade725cd38c170070
continuation_base_head: f8c8d92368a3ddffb23dd22ab6146ac23bd0ebae
---

# P2 walkthrough — partial execution

## Outcome

P2 remains partial. Focused semantic, proof-refinement, projection, and
dependency regressions pass. The source-denied provider acceptance gate fails
before provider construction because full canonical Universe publication
cannot attach a formal identity to the body-local `sub` binding in
`LineMap.init`. The user directed that this source-binding repair remain a
separate prerequisite, so it was not included in P2.

The continuation added focused evidence for nested static-definition
invalidation, checked/canonical resolver parity, trusted-proof fingerprinting,
and canonical-program proof-predicate export/import. These checks do not unblock
the full provider gate.

The result-publication audit found that canonical programs retain the checked
predicate, while consumed condition evidence stays in evaluator-local
`StaticTrustedBranchContext`. Residuals, application memo identities, and
query fingerprints retain that context. Specialization substitutes and
validates it before reuse. Existing escape and join tests cover non-escape;
the source-denied package gate is still needed to verify this boundary after
artifact publication.

Canonical static lowering also now keeps exact integer `TypeForm` operands in
binary value positions and includes the final expression in static blocks. The
two-row nested-loop canonical test passes. A direct canonical run of the
27-row scaling fixture returns `true`, then the fixture's source-backed
`const valid` evaluation fails with `UnsupportedOperation` at expression
`BodyId(0)/LocalExpressionId(3)`. The source path currently does not authorize
the relational operation through the static intrinsic registry, which only
contains `NumberAdd`; this P0 issue remains separate from P2.

## Changes present in the worktree

- Canonical and scoped artifact import now reconstructs
  `StaticApplication`, retaining the definition, ordered arguments, and result
  kind. Import rejects an application whose result kind disagrees with its
  declared kind.
- Regression coverage checks static-application substitution identity,
  canonical/scoped artifact round-trip, trusted proof context in application
  and residual identities, proof substitution and conflicting-binding
  invalidation, and the closed resolver missing-law diagnostic. New
  continuation coverage also checks canonical-program artifact round-trip of a
  `Conforms` predicate, nested static-definition invalidation, source/canonical
  result and failure parity, and trusted-proof retention in residual
  fingerprints. A type-graph export/import regression also covers an open
  `StaticApplication` in canonical and scoped forms inside a generic type-lambda
  signature, preserving declaration identity, ordered arguments, result kind,
  and binder positions.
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

The continuation's focused checks passed:

```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic nested_static_definition_body_change_invalidates_outer_application -j 2 -- --test-threads=1 --nocapture
RUSTFLAGS='' cargo test -p telos-semantic --test semantic checked_and_canonical_static_resolver_agree_on_proof_branch_and_missing_law -j 2 -- --test-threads=1 --nocapture
RUSTFLAGS='' cargo test -p telos-semantic --lib residual_fingerprint_preserves_trusted_proof_dependency -j 2 -- --test-threads=1 --nocapture
RUSTFLAGS='' cargo test -p telos-semantic --lib canonical_program_artifact_round_trip_preserves_conformance_predicate -j 2 -- --test-threads=1 --nocapture
```

The generic-signature type-graph round-trip check passed:

```sh
RUSTFLAGS='' cargo test -p telos-semantic --lib open_static_application_survives_export_and_import_in_generic_signature -j 2 -- --test-threads=1 --nocapture
```

It selected one test and passed. This verifies type-graph export/import only;
callable-signature package import and source-denied consumer execution remain
unverified.

All four selected exactly one test and passed. The artifact regression covers
the canonical-program type/operation codec in process; it does not construct a
validated package artifact or exercise source-denied loading.

The focused nested-loop command selected two regressions. The two-row
canonical test passed. In the 27-row test, the added direct canonical check
passed, while the existing source-backed constant assertion failed with
`UnsupportedOperation(ExpressionId { owner: BodyId(0), local:
LocalExpressionId(3) })`. This is recorded as a separate static-loop parity
prerequisite, not as proof of source-denied artifact behavior.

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

The latest strict P1 G1 source gate selected one test and failed with four
diagnostics: three incompatible `Iterable` conformances and one incomplete
`TypeTest` conformance. The two tuple inference diagnostics were removed by the
bounded source repair; the remaining census is recorded in `CHECKPOINT.md`.

No artifact currentness test or artifact refresh was performed. The committed
artifact remains untouched. At the start of this continuation the branch tip
was `603cf3bd1`; no merge into `main` was performed.
