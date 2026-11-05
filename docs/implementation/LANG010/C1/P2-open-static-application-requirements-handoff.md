---
id: PROOF-REFINEMENT-MEASURE.P2
kind: handoff
status: BLOCKED
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: codex/proof-refinement-measure-integration
source_test_base_head: 4d029b722e32bc9cd96107ac9c562ca5fecbcf23
previous_handoff_head: 07f87db0f242702a3984962ade725cd38c170070
continuation_base_head: f8c8d92368a3ddffb23dd22ab6146ac23bd0ebae
---

# P2 handoff — source-binding prerequisite remains separate

## Current state

P2 is partial and blocked at its source-denied provider acceptance gate. The
source-binding publication repair was completed separately as LANG010.C1.PR3;
do not weaken the acceptance test.

The 2026-11-05 retry did not report the former `LineMap.init` failure. It
failed while publishing the full canonical Universe image, before provider build:

```text
callable: universe:collections.bytes::OpenMode.name (instance getter)
failure: declaration dispatch callable has no canonical semantic signature
```

Classify the new publication failure separately. The retry did not evaluate
provider artifact round-trip, provider source removal, consumer specialization,
or source-free execution.

## Result-publication boundary

The canonical program carries the checked proof predicate. It does not carry a
branch witness as an unconditional declaration fact. The evaluator records
consumed condition evidence in `StaticTrustedBranchContext`; residual
interning, application memo identity, and query fingerprinting retain that
context. Specialization substitutes and validates it before reuse. The escape
and join regressions cover branch-local non-escape. The source-denied gate is
still needed to prove that the full artifact path preserves the same behavior.

## Established P2 evidence

- Open `StaticApplication` substitution and canonical/scoped artifact import:
  2/2 focused tests pass.
- Trusted proof environment memo identity, proof substitution/conflict
  handling, and residual interning identity: 3/3 focused tests pass.
- Closed missing-law behavior and the `static_type_application` group pass;
  the latter selected 5 tests.
- Eight named proof-refinement and projection tests pass individually.
- Same-typed and imported constant invalidation tests pass.
- The nested static-definition edit regression passes and matches cold
  diagnostics. The direct checked/canonical resolver parity regression passes
  for both a proven associated-type result and a closed missing-law raise.
- Residual fingerprinting distinguishes an otherwise identical residual that
  carries trusted proof context.
- A focused canonical-program export/import regression preserves a `Conforms`
  proof predicate, its stable owner, its result kind, and relocated type IDs.
  This is a codec-level check; full package validation and source-denied
  consumer execution remain unverified.
- `open_static_application_survives_export_and_import_in_generic_signature`
  passes (1/1). It exercises `TypeStore::project_artifact` followed by type
  graph reconstruction and checks canonical application identity, ordered
  parameter arguments, Type result kind, and scoped binder positions in a
  generic type-lambda signature. Callable-signature package import and the
  source-denied consumer path remain unverified.
- Canonical static lowering now requires a unique ready checked expression and
  exact checked static-operation authority for arithmetic. Only the existing
  `NumberAdd` intrinsic is accepted. Ready undispatched `and`/`or` remain
  structural short-circuit forms; unary operations without a compiler-owned
  authorization are rejected. Source evaluation routes an exact registered
  intrinsic to its existing `ApplyBinary` path instead of trying to execute a
  native callable with no static body. Focused NumberAdd source/canonical
  regressions pass, as does focused unary rejection.
- The former canonical relational-loop result was syntax-authorized and is no
  longer accepted. In the two-row fixture, `i < j` is Ready with a selected
  callable but has no static-operation row: source evaluation produces the
  expected result, while canonical lowering rejects it. In the 27-row fixture,
  `i < j` is `DynamicBoundary`, with no callable or static-operation row;
  lowering rejects the non-ready expression and source-backed evaluation
  reports `UnsupportedOperation`. The focused authority group passes 2/2.
  Relational static execution and source/canonical parity remain separate P0
  work and were not added to P2.
- User ruling (2026-11-05): keep P2 bounded. Do not restore syntax-authorized
  comparison evaluation or widen this plan to add relational callable or
  intrinsic authority. Track relational comparison semantics and matching
  source/canonical behavior as separate P0 work. P2 remains blocked on the
  independent `LineMap.init` body-local binding attachment prerequisite.
- T11 now propagates canonical authority through nested calls and residual
  specialization, with explicit missing-definition and missing-program errors.
  Its focused regression and the existing checked/canonical parity regression
  passed. The source-denied gate has not reached provider build or consumer
  execution.

## P1 state relevant to the shared worktree

The private tuple iterator now uses `TupleIterator<Source, ItemType>` with a
typed accessor, removing complete-pack inference from its factory. The latest strict G1 census has four
errors: three `Iterable` conformance conflicts and one incomplete `TypeTest`
conformance. The two tuple inference diagnostics are gone. These remaining
errors are outside the accepted P1 scope; do not run artifact currentness while
G1 is nonzero.

## Worktree and delivery

- Worktree: `/Users/altunhasanli/.codex/worktrees/proof-refinement-measure/telos`
- Branch: `codex/proof-refinement-measure-integration`
- Source test base HEAD: `4d029b722e32bc9cd96107ac9c562ca5fecbcf23`
- This continuation started from `b08807a4fbcfedcfddc177f2a1820d2142dab484`.
- The requested Buildwork probe set is a separate commit:
  `6c737258c` (`docs(buildwork): add typed prototype probe set`).
- The P2 authority correction and its checkpoint/handoff evidence are included
  in the branch-tip commit containing this handoff. At publication, verify a
  clean worktree and parity with the branch's origin tracking ref.
- `main` has not been changed or merged, and `artifacts/universe.telosc`
  remains untouched.

## Next steps

1. Keep relational static-loop execution and source/canonical parity in
   separate P0 work. Any source-side `<` support must use a checked canonical
   callable and explicitly authorized static operation; do not infer authority
   from syntax.
2. Classify the new `OpenMode.name` canonical signature publication failure;
   keep it separate from P2 unless its ownership is established otherwise.
3. Once its prerequisite is resolved, the P2 source-denied gate must establish
   provider export, source removal, consumer specialization, source-free
   loading, and execution.
4. Keep P1's four-error G1 census and both P2/P0 blockers separate. Do not
   refresh the Universe artifact or claim P2 completion.
