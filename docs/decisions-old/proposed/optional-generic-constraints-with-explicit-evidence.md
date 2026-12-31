# TDR — Optional generic constraints use explicit caller evidence

- Status: Proposed
- Proposed: 2026-11-02
- Related: [TDR-0100](../accepted/0100-const-is-the-static-call-contract.md)
  (static-call contract); [TDR-0106](../accepted/0106-proof-predicates-are-proof-refining-conditions.md)
  (branch-local proof refinement)
- This proposal is unnumbered and does not reserve an accepted TDR number.

## Context

Current generic constraints are mandatory obligations of a callable. TDR-0106
allows a proven predicate to refine a static branch, but version 1 deliberately
adds no runtime slot for that branch-local fact. A separate feature could let
a generic callable declare an optional obligation and use it when the caller
can provide proof, while retaining a defined path when the caller has none.

This proposal does not change current language rules. It explores an explicit
callable contract for optional evidence. The declaration syntax remains open.

## Proposed direction

An optional constraint is part of the callable's declared generic contract. A
caller supplies either canonical evidence for the declared goal or `None`.
Conceptually, the slot has the form `Evidence<Goal> | None`; this notation is
descriptive, not proposed surface syntax.

The caller may supply evidence only when the canonical proof authority proves
the exact goal. It supplies `None` when proof is unavailable. `None` never
means that the goal is false, and an unresolved goal must not be converted to
negative evidence. The callee can use the obligation only in a region that has
checked that the slot contains evidence. That region may form a symbolic
projection and normalize it only under the matching proof. The absence path
has no such assumption.

### Static behavior

During static evaluation, a closed goal that is proven yields a proof-bearing
slot; a refuted or unavailable goal yields `None`. An open goal remains
symbolic until specialization. The evaluator may select a branch only when
the slot's value is known. The proof remains scoped to the evidence-present
region and cannot escape through a result type or binding after the join.

### Runtime behavior

The callable contract includes an explicit conditional evidence slot. The
caller constructs `Some(proof)` through the canonical proof authority or
passes `None`; the callee branches on that slot. This is an ordinary declared
callable contract, separate from an implicit slot for a branch-local
`Conforms`, `Equivalent`, or `Subtype` condition. The runtime representation,
calling convention, slot ordering, and cost remain open design questions.

### Artifact and compatibility concerns

Artifacts would need to preserve the optional-goal declaration and its stable
slot identity in callable signatures and callable-body metadata. They may
carry the symbolic goal for later proof construction, but must not persist a
caller-specific proof result as portable authority. Cache fingerprints and
callable compatibility must include changes to the optional goal and slot
contract. Any new wire tag requires an explicit schema boundary, old-reader
rejection, and compatibility tests; this proposal does not assume that
TDR-0106's V10 symbolic-goal work defines the optional-slot wire format.

## Open questions

- What surface syntax distinguishes optional constraints from mandatory
  `where` obligations?
- Is the evidence slot visible as a normal optional value, or only through a
  dedicated proof-guard construct?
- How do optional slots compose with higher-rank calls, closures, overrides,
  and cross-package declared-call contracts?
- What proof representation and runtime calling convention preserve stable
  identity without exposing forgeable evidence values?
- Which artifact and callable schemas change, and what compatibility policy
  applies to cached and published artifacts?

## Consequences if adopted

Generic libraries could use a capability when a caller can prove it and retain
a fallback path when the caller cannot. The feature would add an explicit
callable ABI and artifact contract. It would not alter TDR-0106 v1's rule that
branch-local proof assumptions have no runtime evidence slot.
