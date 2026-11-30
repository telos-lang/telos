# TDR-0106 — Proof predicates are proof-refining conditions

- Ratified: 2026-11-02
- Status: Accepted
- Date: 2026-11-02
- Related: [TDR-0100](./0100-const-is-the-static-call-contract.md) (static-call boundary); [TDR-0103](./0103-compiler-owned-type-tests-retain-testable-refinement.md) (`is` remains value refinement)
- Related specifications: [Static Evaluation](../../spec/lang/typing/static-evaluation.md), [Generic Constraints](../../spec/lang/typing/generic-constraints.md), [Associated Types](../../spec/lang/typing/associated-types.md), [Type Tests](../../spec/lang/typing/type-tests.md)
- Implementation status: Partial and unverified. Work is in progress; this record does not claim end-to-end compiler conformance.

## Context

`Conforms`, `Equivalent`, and `Subtype` are compiler-owned predicates with a
public result of `Bool`. Before this decision, the language contract did not
make a proven predicate's type relation available inside the selected branch.
In particular, a generic static `type` body could not use a proven
`Conforms<A, Trait>` relation to form a trait-qualified associated projection.

The language already has a separate flow-refinement mechanism for `is` and
`is not`. That mechanism refines knowledge about a runtime value. This record
defines type-relation evidence from proof predicates without changing value
membership or runtime type tests.

## Decision

### D1. Refining predicates

Exactly the compiler-owned predicates `Conforms`, `Equivalent`, and `Subtype`
from Universe module `core.proof` can refine type evidence. A `Conforms` goal
refines only when its trait argument resolves to a nominal trait with a trait
surface. `Conforms<A, Product>`, `Conforms<A, OrderedProduct>`,
`Conforms<A, UnorderedProduct>`, and `Conforms<A, Sum>` continue to return a
Boolean but do not refine in this version.

The following forms do not refine type-relation evidence: a user `type`
declaration that wraps a predicate; a predicate result stored in a `let`
binding; runtime `==` between type values; and a Boolean-valued `const fn`.
`is` and `is not` continue to refine runtime values under TDR-0103 and the Type
Tests specification; they do not establish these generic type relations.

### D2. Positive and negative facts

The true region of a positive proof condition assumes its corresponding goal.
The false region records the negated goal only for reachability, pruning, and
diagnostics. A negative fact MUST NOT justify a projection, conformance,
coherence result, derived-rule proof, or specialization. For an open generic,
failure to prove a goal is not proof that the goal is false.

### D3. Refining condition shapes

Condition shape is determined syntactically after stripping parentheses. The
rules below concern proof facts; existing value refinements from type tests
continue to follow their own specification.

| Condition | Then-region proof facts | Else-region proof facts |
|---|---|---|
| `P`, a proof predicate | Positive goal of `P` | Negative fact for `P`, for pruning only |
| `not C` | False facts of `C` | True facts of `C` |
| `C1 and C2` | Union of true facts of both; check `C2` under the true facts of `C1` | None |
| `C1 or C2` | None in this version | Union of false facts of both, for pruning only |
| Any other Boolean expression | None | None |

An opaque Boolean expression may occur inside `and` or `or`; it contributes no
proof facts. For `C1 or C2`, check `C2` under the false facts of `C1`; those
facts may prune paths but cannot serve as evidence.

### D4. Regions and control flow

Proof facts apply in `if` then and else blocks and through `else if` chains.
Negative facts from earlier conditions in a chain may prune paths but cannot
serve as evidence. An early exit such as `if not P { return }` makes `P`
available after the conditional when the other predecessor is unreachable.

For `while P`, the body receives the true facts of `P`; after the loop, only
negative facts from the condition may remain. Control-flow joins retain only facts
common to reachable predecessors. An unreachable predecessor is the identity
of a join. Non-escaping closures created in a refined region may use its facts
only during static evaluation. Facts do not propagate across function
boundaries. This decision adds no pattern-guard syntax.

### D5. Static and runtime contexts

Refinement is available in `type` declaration bodies, constant initializers,
and `const fn` bodies while they are being statically evaluated. In a
runtime-lowered body, a refining predicate with an open subject is rejected
with `proof.refinement.open_runtime_condition`. A predicate over closed exact
types is decided statically; its selected branch is checked under the proven
facts and unreachable branches may be pruned.

Version 1 adds no conditional evidence slot to generic runtime layouts. Runtime
code may consume evidence established by its caller through the existing
generic-constraint contract, but branch-local assumptions from a proof
condition have no runtime slot.

### D6. Evidence and static evaluation

At a checking point, effective evidence is the lexical generic evidence
composed with positive facts from the current flow region. A branch assumption
has origin `ProofCondition(ExpressionId)`. A conformance assumption entails
the trait-header obligations through ordinary generic-evidence entailment; it
does not create a conformance identity. Equivalence facts refine the existing
equivalence classes, and subtype facts become ordinary subtype constraints.

When static evaluation selects a branch from a proven condition, it carries the
condition's actual proof into that branch. For `Conforms`, the branch uses the
same proven conformance evidence rather than conducting a second search. Open
conditions remain symbolic and are reevaluated after specialization closes
their subjects. Residual identity and incremental fingerprints must preserve
the proof facts that affect branch evaluation.

### D7. Escape rule

Branch-local evidence cannot escape its region. The type of an `if` expression,
a binding visible after the join, and the declared result type must be
well-formed under the joined facts. Otherwise the compiler reports
`proof.refinement.escape` at the predicate. A `type` body may return a type
value formed within its proven branch, such as
`<A as Trait<B>>::Output`; that returned type value is not itself an escape.

### D8. Failure to prove

In a closed static context, an outcome of `Unknown`, `Blocked`, or `Dynamic`
selects neither branch and remains an invalid static outcome under the existing
static-evaluation rules. Failure to prove is not `false`. `Conforms<Dynamic,
Trait>` is never proven and never refines.

### D9. Soundness

The rule is sound for the following reasons:

1. A branch is entered with positive evidence only when the corresponding
   predicate is proven, and the assumption is exactly that predicate's goal.
2. Specialization re-proves the predicate after its subjects become closed.
3. Closed-type predicates are stable along the package dependency graph:
   conformances are declared in the module owning the trait or target, derived
   rules are declared in the trait's module, and classes are closed under
   TDR-0053. Canonical relations over closed exact types therefore remain fixed;
   a separately compiled consumer cannot observe the same closed predicate
   change truth value.
4. Assumptions create neither conformance identity nor coherence participation.
5. Negative facts never serve as evidence.

### D10. Diagnostics

The compiler reports:

- `proof.refinement.escape` as an error when branch-local evidence escapes;
- `proof.refinement.open_runtime_condition` as an error for an open refining
  condition in runtime-lowered code;
- `proof.refinement.non_refining_alias` as a lint when a predicate is used
  through a `let` binding or user `type` alias and a later operation needs its
  evidence;
- `proof.condition.unreachable_branch` as a warning for a refuted closed
  predicate or contradictory facts, such as `Equivalent<Int, String>`.

The diagnostic for forming a projection without evidence should suggest a
matching `where` constraint or a direct `if Conforms<...>` condition. It must
distinguish missing evidence from a refuted conformance.

## Consequences

Static proof predicates provide scoped type evidence while preserving the
existing conformance, coherence, and type-test authorities. The normative
rules are in the specifications listed above. Implementation and verification
status remain separate from this accepted decision.

## Implementation-facing artifact clarification

This clarification preserves the version 1 language rules above. A portable
artifact may retain an unresolved symbolic predicate goal so a generic static
body can be reevaluated after specialization. It must not serialize the
evaluator's proof result as durable conformance evidence. When evaluation
proves a goal, it captures that result for the active positive region and may
reuse the same proof to normalize an associated projection there. The proof
result is scoped to that evaluation and region; it creates no conformance
identity and no runtime evidence slot.

Forming a canonical trait-qualified projection under the positive assumption
remains valid. The projection may stay symbolic in a portable program;
normalizing it to an implementation-specific associated type requires
matching positive proof evidence. A negative fact or an unresolved goal does
not authorize normalization.

The artifact boundary is the enclosing `SemanticWorldV4` wire record, which
contains both `StaticCallableBodyRecordV1` and `CanonicalStaticProgramV1`
paths. There is no separately versioned static-bodies section. In
`OperationalOpV1`, tags 0–23 retain their meaning; the new symbolic-goal
operation uses tag 24 and is gated on semantic-world schema V10 in both paths.
V8 and V9 remain readable, while readers that predate V10 reject V10
artifacts. Artifact import validation must reject tag 24 under an older
schema and reject malformed or unsupported goals rather than silently
treating them as proof.

This wire-format direction does not add conditional constraints to callable
signatures. The separate proposal for those contracts is
[`Optional generic constraints use explicit caller evidence`](../proposed/optional-generic-constraints-with-explicit-evidence.md);
it does not change D5's version 1 runtime rule.
