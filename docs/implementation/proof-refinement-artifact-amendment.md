# Proof refinement artifact amendment

> **Level 2 material amendment.** This note governs the artifact work for
> proof refinement before implementation resumes. It preserves TDR-0106's
> version 1 language rules and supersedes handoff assumptions that conflict
> with the boundaries below.

## Invalidated handoff premises

- The artifact does not have an independently versioned `STATIC_BODIES`
  section. `StaticCallableBodyRecordV1` and `CanonicalStaticProgramV1` are
  carried within `SemanticWorldV4`; version the containing semantic-world
  wire schema.
- A proof result is not a portable artifact fact. Portable artifacts retain
  symbolic predicate goals for later static reevaluation; evaluation-time
  proof results stay scoped to the branch that used them.
- Projection evidence is not a prerequisite for forming the canonical
  symbolic projection. Positive evidence gates normalization to an exact
  associated type.
- The expected projection result is established by a closed specialization
  and its matching proof, not by trusting a serialized proof result or
  repeating an unrelated conformance search.

## Fixed design

1. Preserve TDR-0106 v1: direct `Conforms`, `Equivalent`, and `Subtype`
   conditions provide the specified branch-local facts; negative facts are
   for pruning only; open runtime conditions remain rejected; branch-local
   facts do not create a runtime slot or escape their region.
2. Serialize only a portable symbolic goal and the residual control-flow
   information needed to reevaluate it. Do not serialize an evaluator proof,
   inferred conformance identity, inference-local ID, or success bit that can
   be mistaken for proof authority.
3. When the canonical proof operation proves a goal during static evaluation,
   capture its returned proof in the current evaluation context. Make it
   available only in the positive branch, and reuse that proof for projection
   normalization in that branch. Do not run a second search as a substitute
   for the captured result.
4. Keep the trait-qualified projection as a symbolic canonical term while
   generic. Formation checks the projection's declaration and identity rules;
   normalization requires positive evidence for the exact goal. Missing,
   negative, or unresolved evidence cannot normalize it.

## Wire and compatibility boundary

The affected paths are the static-callable body records and canonical static
program records nested in `SemanticWorldV4`. Add no separate section or
sub-schema. In `OperationalOpV1`, keep tags 0–23 stable and add the symbolic
predicate-goal operation as tag 24, gated on semantic-world schema V10 in
both paths. V8 and V9 artifacts remain decodable; a V8 or V9 decoder rejects
V10, and a V10 decoder continues to accept supported V8 and V9 inputs.

The isolated `codex/proof-refinement` branch is currently based on schema V9,
so V10 remains the next schema on that branch. The user's main checkout has
separate uncommitted V10 schema work. Reconcile that work when integrating;
do not overwrite it or introduce a second V10 implementation.

Validation fails closed: tag 24 under V8/V9, an unknown tag, a malformed
goal, an invalid branch association, or an unsupported predicate cannot be
accepted as evidence. Validate stable canonical references and the goal's
shape before static evaluation consumes it.

## Parser boundary

TDR-0106 D7's projection example is a type annotation used as a type-valued
branch result. Expression parsing now recognizes the existing qualified
projection lookahead as an `Expr::TypeForm`; the same lookahead lets `return`
consume it as a value. A plain infix `<` still starts only after its left
operand, and `<T> =>> T` remains on the type-lambda path. Semantic analysis
continues to decide which expression contexts may use type forms. Focused AST
coverage was added, but has not been run.

## Correct projection oracle

Use a nominal trait with an associated `Item`, a concrete conformance that
binds `Item` to `Int`, and this generic static definition:

```telos
type Select<T: Type>: Type =
    if Conforms<T, Trait> { <T as Trait>::Item } else { Unit }
```

Check these outcomes:

- Before specialization, the portable artifact preserves the symbolic goal
  and projection; it does not prefill the associated type or store a proof.
- At a closed specialization where the canonical proof operation proves the
  exact goal, evaluation captures that proof and normalizes the projection to
  the associated type declared by that conformance.
- A missing, refuted, or unresolved proof does not normalize the projection
  and does not select the positive branch.
- Source evaluation and artifact round-trip evaluation produce the same
  result and preserve the same failure behavior.

The oracle is projection normalization under the exact positive proof. It is
not proof-gated formation of the symbolic projection.

## D7 escape amendment

The D7 consultation keeps TDR-0106's escape rule unchanged and narrows how
the implementation should enforce it. `TypeKnowledge` records the type and
its epistemic status; it does not record which branch assumptions produced
that type. Keep proof dependencies in query-local checker/evaluator state, not
in `TypeKnowledge`, durable expression products, or the artifact format.

Record a dependency only when an operation consumes positive proof evidence.
Projection normalization must report which condition proof supplied an
associated binding. Equality refinement must retain the equality edge or
deterministic path that replaced a symbolic type with a concrete one. This
provenance remains necessary when, for example, `A == B` and `B == Int` cause
a result to be stored as `Int`; the resulting `TypeId` cannot recover those
premises. Do not mark every fact in the current branch as a dependency.

At a control-flow boundary, check dependencies on the branch result and on
outer bindings written in the branch. A dependency may cross the boundary
only if its positive fact remains in the joined flow state. Joins retain facts
common to reachable predecessors; an unreachable predecessor does not remove
a fact, so an early exit such as `if not P { return }` leaves `P` available
after the conditional. Negative facts never satisfy a dependency. If a
required fact is absent, report `proof.refinement.escape` at its predicate.

A type body may return a type value formed under a proven branch as its
terminal result. That exception does not cover storing the value in a binding
visible after the join; the binding must be valid under the joined facts.
Branch proofs remain scoped evaluation state and do not become runtime
evidence or portable type-value provenance.

D7 handling remains pending. The current flow model records branch facts and
joins them, but it has no consumed-proof dependency tracking for normalized
expression results or outer bindings. Keep the overall implementation
`PARTIAL` and verification `UNVERIFIED` until the checks below are implemented
and verified.

Required focused cases:

1. A direct terminal type-body result formed in a proven branch is accepted
   and uses the captured conformance proof for projection normalization.
2. Storing that type value in an outer binding and using it after the join
   reports `proof.refinement.escape` at the introducing predicate.
3. A branch equality that normalizes a symbolic type to a concrete `TypeId`
   retains its actual equality path as a dependency and reports an escape if
   the value crosses a join without those facts.
4. An independent result is not tainted by a proof condition that its typing
   did not consume.
5. A common proof fact survives a join, and `if not P { return }` leaves `P`
   available through the sole reachable successor.

## Gates and status

1. Parser gate: parse the inline projection in an `if` branch and a
   `return`, while retaining infix `<` and type-lambda behavior.
2. Wire gate: tests cover new-tag V10 round trips, V8/V9 compatibility,
   and fail-closed rejection by old schemas across both affected paths.
3. Evaluator gate: focused tests show proof capture, positive-region
   scope, same-proof reuse, and no normalization from negative or unresolved
   goals.
4. Projection gate: the specialization oracle above passes through source
   and artifact evaluation.
5. Escape gate: the focused D7 cases above pass, including concrete-type
   equality refinement and bindings visible after a join.
6. Status gate: keep implementation `PARTIAL` and verification
   `UNVERIFIED` until these gates complete. No current source diff or focused
   test result is certified by this amendment.

The optional-constraints proposal in
[`optional-generic-constraints-with-explicit-evidence.md`](../decisions/proposed/optional-generic-constraints-with-explicit-evidence.md)
is separate. It does not amend TDR-0106 or authorize implicit branch-local
runtime evidence.
