---
id: PROOF-REFINEMENT-MEASURE.P2
kind: handoff
status: BLOCKED
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: codex/proof-refinement-measure-integration
source_test_base_head: 4d029b722e32bc9cd96107ac9c562ca5fecbcf23
previous_handoff_head: 07f87db0f242702a3984962ade725cd38c170070
continuation_base_head: 603cf3bd145415e91b56651d7bf9b5fe8aa40718
---

# P2 handoff — source-binding prerequisite remains separate

## Current state

P2 is partial and blocked at its source-denied provider acceptance gate. The
user decided to keep source-binding publication repair outside P2. Do not add
that repair to P2 or weaken the acceptance test.

The gate fails while building the full canonical Universe image, before it
builds the provider package:

```text
callable: universe:text.line_map::LineMap.init
binding: BindingId(1), name `sub`, range 1405..1408, origin BodyLocal
failure: callable source binding lacks its canonical formal attachment
```

The ownership question for this separate prerequisite is canonical formal
binding attachment/publication for body locals. After that prerequisite is
resolved, rerun the P2 source-denied gate once. Only then can provider artifact
round-trip, provider source removal, consumer specialization, and source-free
execution be evaluated.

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
- Canonical static lowering now converts exact integer `TypeForm` operands in
  binary-value positions and retains a static block's final expression. The
  two-row nested-loop canonical regression passes. Direct canonical execution
  of the 27-row scaling fixture also returns `true`; its source-backed
  `const valid` evaluation still stops with
  `UnsupportedOperation(ExpressionId { owner: BodyId(0), local:
  LocalExpressionId(3) })`. The static intrinsic registry authorizes
  `NumberAdd` only. Source-side relational execution is a separate P0
  prerequisite and was not added to P2.
- The source-denied gate has not reached provider build or source-denied
  consumer execution.

## P1 state relevant to the shared worktree

The tuple source now parses and expresses both iterator factories as explicit
`TupleIterator<***Es>.call(self)` calls. The latest strict G1 census has four
errors: three `Iterable` conformance conflicts and one incomplete `TypeTest`
conformance. The two tuple inference diagnostics are gone. These remaining
errors are outside the accepted P1 scope; do not run artifact currentness while
G1 is nonzero.

## Worktree and delivery

- Worktree: `/Users/altunhasanli/.codex/worktrees/proof-refinement-measure/telos`
- Branch: `codex/proof-refinement-measure-integration`
- Source test base HEAD: `4d029b722e32bc9cd96107ac9c562ca5fecbcf23`
- Current branch tip before this continuation: `603cf3bd145415e91b56651d7bf9b5fe8aa40718`.
- The P2 source/tests and this continuation's lifecycle-record updates are
  uncommitted. Only the P2 scope and its records are in this working diff.
- `main` has not been changed or merged, and `artifacts/universe.telosc`
  remains untouched.

## Next steps

1. Track and complete the canonical formal source-binding attachment repair as
   a separate prerequisite.
2. Keep the static-loop source/canonical mismatch as a separate P0 item. Any
   source-side `<` support must use a checked canonical callable and an
   explicitly authorized static intrinsic; do not infer it from syntax.
3. After the binding-publication prerequisite changes, rerun the exact P2
   source-denied gate once. It must establish provider export, source removal,
   consumer specialization, source-free loading, and execution.
4. Keep P1's four-error G1 census and both P2/P0 blockers separate. Do not
   refresh the Universe artifact or claim P2 completion.
