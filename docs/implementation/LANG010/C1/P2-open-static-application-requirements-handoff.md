---
id: PROOF-REFINEMENT-MEASURE.P2
kind: handoff
status: BLOCKED
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: codex/proof-refinement-measure-integration
source_test_base_head: 4d029b722e32bc9cd96107ac9c562ca5fecbcf23
handoff_head: 07f87db0f242702a3984962ade725cd38c170070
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

## Established P2 evidence

- Open `StaticApplication` substitution and canonical/scoped artifact import:
  2/2 focused tests pass.
- Trusted proof environment memo identity, proof substitution/conflict
  handling, and residual interning identity: 3/3 focused tests pass.
- Closed missing-law behavior and the `static_type_application` group pass;
  the latter selected 5 tests.
- Eight named proof-refinement and projection tests pass individually.
- Same-typed and imported constant invalidation tests pass.
- The source-denied gate has not reached provider build or source-denied
  consumer execution.

## P1 state relevant to the shared worktree

The tuple source now parses and expresses both iterator factories as explicit
`TupleIterator<***Es>.call(self)` calls. The refreshed strict G1 census still
has six errors, including two `type.generic.underconstrained` diagnostics at
those calls. The other four are three `Iterable` conformance conflicts and one
incomplete `TypeTest` conformance. These remain outside the accepted P1 scope;
do not run artifact currentness while G1 is nonzero.

## Worktree and delivery

- Worktree: `/Users/altunhasanli/.codex/worktrees/proof-refinement-measure/telos`
- Branch: `codex/proof-refinement-measure-integration`
- Source test base HEAD: `4d029b722e32bc9cd96107ac9c562ca5fecbcf23`
- Handoff HEAD: `07f87db0f242702a3984962ade725cd38c170070`; it adds only the
  separate documentation changes for BW-053/BW-054 under `docs/buildwork/`.
- P2 changes and lifecycle records were uncommitted when this handoff was
  prepared. The later user-requested delivery is recorded in branch history.
- The staged deletion of `examples/symbolic/src/torture.telos`, untracked
  `docs/buildwork/considering/`, and other existing user changes were preserved.
- `artifacts/universe.telosc` was not changed.

## Next steps

1. Track and complete the canonical formal source-binding attachment repair as
   a separate prerequisite.
2. Rerun the exact P2 source-denied gate after that prerequisite; do not run it
   repeatedly before the publication defect changes.
3. If provider construction succeeds, verify the remaining source-denied
   artifact and execution assertions in that same gate.
4. Resume the remaining P2 audit items in the active requirements plan,
   especially reusable-result publication, nested dependency invalidation,
   canonical resolver fidelity, and final source/canonical parity.
5. Keep P1's six-error G1 census and P2's source-denied blocker separate. Do not
   refresh the Universe artifact or claim P2 completion.
