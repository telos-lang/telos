# Telos `codex/proof-refinement` — Repository Map and Detailed Implementation Plan

**Repository:** `telos-lang/telos`  
**Branch:** `codex/proof-refinement`  
**Remote HEAD verified during analysis:** `8d333ba8af311cad70dfcafad00cf0ced4c19edb`  
**Merge base / `main` at analysis time:** `74d6ff508abff8895a4413a882e53d51ca9729bf`  
**Branch shape:** one commit ahead of `main`, approximately 170 changed files  
**Branch commit:** `wip: continue proof refinement and Measure law tables`  
**Purpose of this document:** map the implementation as it exists in the repository, identify the exact producer/consumer boundaries for proof refinement, generic evidence, static evaluation, artifacts, executable evidence, and `measure`, and provide an ordered implementation program to move the branch from focused success to merge-ready semantic closure.

> **Verification note:** this document is based on detailed source inspection of the remote branch. Commands listed below are implementation/acceptance gates unless explicitly described as repository state already reported by the branch's existing records. This analysis did not independently execute the full test suite.

---

# 1. Executive conclusion

`codex/proof-refinement` is not a small `measure` feature branch. It is a cross-cutting compiler architecture branch whose actual dependency chain is:

```text
surface syntax
  ↓
proof-predicate semantic recognition
  ↓
control-flow proof facts
  ↓
generic evidence / equality / subtype authority
  ↓
associated projection normalization
  ↓
static symbolic evaluation and specialization
  ↓
portable operational artifacts and fingerprints
  ↓
generic call specialization
  ↓
runtime evidence layout/materialization
  ↓
bytecode / VM execution
  ↓
Measure kind algebra and static validation
```

The branch has implemented meaningful pieces at every layer, but those layers are at **different completion states**. The most important distinction is between:

1. **implemented representation**,  
2. **implemented but deliberately gated authority**,  
3. **implemented and exercised in closed static cases**,  
4. **known fail-closed limitations**, and  
5. **unsafe/incorrect fallbacks that must be fixed before merge**.

The repository currently demonstrates a strong closed-static path. A compiler-owned predicate such as:

```telos
if Conforms<A, ProductLaw<B>> {
  return (<A as ProductLaw<B>>::Output)
}
```

can be represented, residualized while open, re-evaluated after specialization, and reduced in closed `measure` cases. The `measure` package has also been migrated to the cleaner canonical-kind model:

```telos
trait ProductKind<Rhs> {
  type Output
}
```

with the result value obtained through:

```telos
(<K as ProductKind<R>>::Output).canonical
```

rather than a redundant witness method.

However, the branch is **not yet semantically closed** around open branch proof authority. The source explicitly says so in two central gates:

```rust
/// Returns lexical evidence until branch escape validation is implemented.
/// Flow can collect condition facts without making them proof authority.
pub(crate) fn effective_generic_evidence(&self)
    -> Cow<'_, GenericEvidenceEnvironment>
{
    Cow::Borrowed(&self.generic_evidence)
}
```

and:

```rust
// D7's dependency tracking is required before the evaluator may
// consume branch witnesses...
const CONDITION_EVIDENCE_ESCAPE_CHECKED: bool = false;
```

This is not an incidental TODO. It defines the next architectural step: **implement proof-region escape/dependency tracking first, then activate branch proof authority in the checker and evaluator.**

In addition, source inspection identifies four concrete correctness defects/gaps that should be fixed before that activation:

1. **Runtime trait-default antecedent projection errors are silently discarded** in `telos-core/src/modules/compile.rs`.
2. **`AbstractProjection` lowers to `Bytecode::Nil`** in runtime bytecode generation.
3. **`StaticSpecializationEnvironmentKey::compose_with_supplied` substitutes equality/subtype proof facts but leaves `Conforms` proof facts unsubstituted**, allowing stale open conformance keys to survive environment composition.
4. **Static `while` evaluation does not mirror checker proof-condition scoping**: unlike `if`, source and operational loop evaluation do not create predicate-observation scopes or install true-condition proof scopes for the body.

The recommended program therefore has two horizons:

## Horizon A — merge-critical proof-refinement closure

Complete the proof/evidence architecture that the current branch already promises:

- fail closed on runtime evidence materialization;
- remove type-projection-to-`Nil`;
- make specialization proof keys substitution-correct;
- implement D7 proof dependency/escape tracking;
- enable branch-local evidence in the checker;
- enable branch witness consumption in static normalization;
- align static-loop proof scoping with checker semantics;
- centralize executable evidence materialization;
- harden artifact/source-free behavior;
- run compiler-wide and `measure` acceptance gates.

## Horizon B — law-table language enablement

Only after Horizon A is stable:

- type-level iteration/subscript over type tuples;
- use of static type functions in generic signatures / where clauses;
- `Never`/throw-only static type bodies;
- runtime use of computed `KindProduct<K,R>`;
- resolver budget/scale;
- permanent cross-package law-table resolver proof.

That ordering matters. Making the law table more expressive before proof authority and runtime evidence are closed would increase the number of paths depending on incomplete semantics.

---

# 2. Repository implementation map

## 2.1 Status legend

| Status | Meaning |
|---|---|
| **Implemented** | Representation/behavior exists and is internally wired. |
| **Closed-static proven** | Existing tests/fixtures exercise the behavior after specialization to closed types. |
| **Deliberately gated** | Code exists but authority is intentionally disabled pending another invariant. |
| **Fail-closed limitation** | Compiler explicitly rejects a case; acceptable short-term if specified/tested. |
| **Defect** | Current behavior can discard required information or substitute incorrect semantics. |
| **Prototype** | Experimental `measure`/language model not suitable as production operator surface yet. |

---

## 2.2 Top-level subsystem inventory

| Layer | Key files | Current state | Main remaining work |
|---|---|---|---|
| Parser | `telos-ast/src/parser.rs` | **Implemented** | Preserve projection-expression and expression-body tests |
| Proof predicate recognition | `telos-semantic/src/checker/expression.rs`, `checker/proof_predicate.rs` | **Implemented** | Improve diagnostic precision and authority integration |
| Proof fact model | `telos-semantic/src/proof_fact.rs` | **Implemented** | Strengthen proof provenance across joins |
| Flow refinement | `checker/flow/predicate.rs`, `checker/flow/state.rs`, `checker/control.rs` | **Implemented** | D7 escape/dependency integration |
| Effective generic evidence | `checker/context.rs` | **Deliberately gated** | Activate `flow.proofs` only after D7 |
| Generic evidence | `generic_evidence.rs` | **Implemented foundation** | Provenance, branch dependency integration, tests |
| Projection normalization | `types/projection.rs` | **Implemented foundation** | Consume branch proofs safely and publish dependencies |
| Static evaluator predicates | `static_eval/machine.rs` | **Closed-static proven / partially gated** | D7 activation; loop parity; precise terminals |
| Static specialization keys | `static_eval/application.rs`, `static_eval/specialize.rs` | **Implemented with defect** | Substitute `Conforms` in composed env; dependency tests |
| Static residual identity | `static_eval/residual.rs` | **Implemented** | Verify proof-context identity/invalidation |
| Static operational IR | `static_definition.rs` | **Implemented** | No architectural rewrite needed |
| Artifact wire format | `telos-compiler-artifact/src/semantic/operational.rs` | **Implemented V10** | Compatibility/source-free matrix |
| Artifact import/export | `telos-semantic/src/artifact/*` | **Implemented** | Permanent cross-package proof |
| Fingerprints | `telos-semantic/src/db/fingerprint.rs` | **Implemented foundation** | Incremental invalidation tests for proof dependencies |
| Runtime semantic lowering | `telos-core/src/modules/semantic_lowering.rs` | **Implemented with explicit limitations** | Recursive evidence environments; type projection boundary |
| Runtime evidence recipe | `telos-core/src/modules/compile.rs` | **Defect** | Stop swallowing antecedent errors; centralize materializer |
| Runtime type-form lowering | `telos-core/src/compiler/lib/expr.rs` | **Defect** | Remove `AbstractProjection -> Nil`; audit type parameters |
| Universe iteration | `packages/universe/src/collections/iteration/.telos`, range files | **Implemented / focused tested** | Preserve `last` vs `lastOption` regression |
| Dynamic binding fix | `checker/statement.rs` | **Implemented / focused tested** | Preserve sentinel tests |
| `measure` kind model B | `packages/measure/src/algebra/kind.telos`, `standard/kinds.telos`, `quantity/quantity.telos` | **Implemented** | Keep as production surface |
| Static law validation | `packages/measure/src/standard/validation.telos` | **Implemented** | Keep exact compile-time validation |
| Law-table model D | `packages/measure/prototypes/law-table/*` | **Prototype** | P1/P2/P3/P5/P9/P10 capabilities |
| Measure verification | `.github/workflows/measure-verification.yml`, `scripts/verify.sh`, Rust probes | **Strong focused gate** | Add proof architecture adversarial tests |

---

# 3. End-to-end architecture map

## 3.1 Source proof predicate to semantic goal

### Source

The language exposes compiler-owned predicates:

```telos
Equivalent<A, B>
Subtype<A, B>
Conforms<A, Trait>
```

### Recognition

`telos-semantic/src/checker/expression.rs` recognizes a type-application whose origin resolves to one of the canonical compiler-owned proof predicate declarations.

The semantic representation is defined in `telos-semantic/src/checker/proof_predicate.rs`:

```rust
pub enum ProofPredicateGoal {
    Equivalent {
        left: TypeId,
        right: TypeId,
    },
    Subtype {
        lower: TypeId,
        upper: TypeId,
    },
    Conforms {
        key: GenericConformanceKey,
    },
}
```

A checked site records:

```rust
pub struct ProofPredicateResolution {
    pub expression: ExpressionId,
    pub range: SourceRange,
    pub goal: ProofPredicateGoal,
    pub result_type: TypeId,
}
```

The result type is canonical `Bool`.

### Important authority rule

The checker recognizes only compiler-owned predicates. A user function/alias that returns `Bool` does not inherit proof authority merely because it computes one of these predicates.

That separation should be preserved.

---

## 3.2 Parser support that the branch added

`telos-ast/src/parser.rs` makes three changes relevant to this architecture:

1. Qualified projections such as:

   ```telos
   <K as ProductKind<R>>::Output
   ```

   can start an expression.

2. They can be parsed as `Expr::TypeForm`, making a projected type usable as a class-side receiver in expressions.

3. Expression-bodied method syntax:

   ```telos
   name -> String = "Length"
   ```

   desugars into a one-expression block.

These are supporting language changes for the canonical `measure` model. They should remain independently tested because a parser regression would present as a downstream type/evidence failure.

---

# 4. Proof facts and control flow

## 4.1 Canonical fact model

`telos-semantic/src/proof_fact.rs` introduces:

```rust
pub enum ProofFact {
    Conforms {
        key: GenericConformanceKey,
    },
    Equal {
        left: TypeId,
        right: TypeId,
    },
    Subtype {
        lower: TypeId,
        upper: TypeId,
    },
}
```

`Equal` is canonicalized by operand order.

`ProofFactSet` separates three semantic lanes:

```text
positive     = may become branch-local proof authority
negative     = false/reachability information, never evidence
prune_only   = true enough for path pruning, explicitly not evidence
```

This separation is one of the strongest design decisions in the branch.

## 4.2 Boolean composition semantics

`checker/flow/predicate.rs` implements the TDR-0106 shape rules:

| Condition | True path | False path |
|---|---|---|
| `P` | positive `P` | negative `P` |
| `not P` | false facts of `P` | true facts of `P` |
| `P and Q` | union positive facts | no combined proof |
| `P or Q` | no combined proof | facts demoted to prune-only |
| opaque Bool | none | none |

The right side of short-circuit `and` is checked under the true facts from the left. The right side of `or` is checked under the false-path information, but any positive facts created through nested negation are demoted before they can become evidence.

This is conservative and appropriate.

## 4.3 Runtime-open predicate boundary

`extract_flow_proof_facts` removes open predicate facts in runtime phase.

`diagnose_open_runtime_proof_conditions` reports:

```text
proof.refinement.open_runtime_condition
```

for open proof-refining conditions in runtime-lowered bodies.

This preserves the current version-1 rule: Telos does **not** yet add conditional evidence slots to generic runtime ABIs.

## 4.4 Flow-state joins

`checker/flow/state.rs` stores:

```rust
pub proofs: ProofFactSet
```

Join behavior:

- unreachable predecessors are ignored;
- one reachable predecessor is identity;
- positive and negative sets are intersected across reachable predecessors;
- a proposition true on both paths but evidence on at most one remains `prune_only`.

This is the correct high-level policy.

## 4.5 Provenance weakness

The fact set currently stores one origin expression per proposition:

```rust
positive_origins: BTreeMap<ProofFact, ExpressionId>
```

When two paths establish the same proposition, deterministic origin selection uses the minimum `ExpressionId`.

That is deterministic but not a complete logical justification.

Example:

```telos
if flag {
  if Equivalent<A, B> {
    ...
  }
} else {
  if Equivalent<A, B> {
    ...
  }
}
// A == B may be valid on every reachable predecessor,
// but no single predicate expression alone describes the join proof.
```

The proposition may be sound after the join; the *explanation/dependency* is disjunctive.

This becomes important once proof facts can drive:

- projection normalization,
- static memoization,
- incremental invalidation,
- diagnostics,
- escape checking.

This should be addressed during D7 rather than left as a cosmetic origin choice.

---

# 5. The central deliberate gate: checker branch evidence is not active yet

This is the most important repository fact for the next implementer.

`telos-semantic/src/checker/context.rs` currently contains:

```rust
/// Returns lexical evidence until branch escape validation is implemented.
/// Flow can collect condition facts without making them proof authority.
pub(crate) fn effective_generic_evidence(
    &self,
) -> Cow<'_, GenericEvidenceEnvironment> {
    Cow::Borrowed(&self.generic_evidence)
}
```

Many downstream checker operations have already been refactored to call:

```rust
ctx.effective_generic_evidence()
```

rather than reading `ctx.generic_evidence` directly.

This is deliberate architectural staging.

## 5.1 What exists already

The flow system knows which facts are true in a branch.

The generic evidence system knows how to overlay those facts without changing runtime layout.

Projection normalization knows how to accept proven conformance witnesses and track consumed proof goals.

Call checking has hooks through `effective_generic_evidence`.

## 5.2 What is not yet enabled

The checker does **not** currently do:

```rust
self.generic_evidence
    .with_branch_assumptions(&self.flow.proofs)
```

as its effective evidence.

Therefore, open source checking must not be described as fully implementing TDR-0106 branch authority yet.

Closed static evaluation can still work because specialization closes the types and exact conformance search can resolve the projection without relying on an open checker assumption.

## 5.3 Why simply switching it on is unsafe

If branch evidence normalizes a type or justifies a conformance and the resulting value/type escapes the region, the compiler needs to know whether the result remains valid after the join.

Examples:

```telos
let x =
  if Conforms<A, Trait> {
    <A as Trait>::Output
  } else {
    Other
  }
```

or:

```telos
if Conforms<A, Trait> {
  value = makeValueDependingOnTrait<A>()
}
// value used here
```

The branch proof cannot be silently converted into unconditional evidence.

This is the missing D7 proof-escape/dependency architecture.

---

# 6. Generic evidence architecture

## 6.1 Assumption origin is already modeled

`telos-semantic/src/generic_evidence.rs` distinguishes:

```rust
pub enum AssumedConformanceOrigin {
    GenericParameter {
        owner: TypeParameterOwner,
    },

    ProofCondition {
        expression: ExpressionId,
    },
}
```

This is critical.

A lexical bound:

```telos
where A |= Trait
```

and a branch assumption:

```telos
if Conforms<A, Trait> { ... }
```

may prove the same proposition but they do not have the same lifetime or runtime representation.

## 6.2 Branch assumptions are deliberately slot-free

`GenericEvidenceEnvironment::with_branch_assumptions`:

- consumes only positive facts;
- ignores facts without provenance;
- adds `Equivalent`, `Subtype`, or `Conforms` to the semantic constraint set;
- creates `AssumedConformanceEvidence` with `ProofCondition` origin;
- recomputes equivalence/refinement relations;
- **retains the existing runtime layout unchanged**.

This is exactly the correct v1 contract:

```text
branch proof changes semantic reasoning
≠
branch proof changes runtime generic ABI
```

Preserve this.

## 6.3 Runtime forwarding is explicitly blocked

Generic call specialization in `checker/call.rs` rejects a conformance assumption whose origin is `ProofCondition` when it would need to be forwarded as runtime evidence.

Derived evidence is also rejected if its nested proof depends on a proof-condition assumption.

This is an important safety barrier and should remain after branch evidence is activated.

D7 should make branch evidence usable for **static/checking-local reasoning**, not accidentally turn it into a runtime evidence slot.

---

# 7. Equality proof dependencies

`GenericEvidenceEnvironment::branch_equivalence_dependencies` is already a useful piece of the future D7 architecture.

It:

1. first accepts equivalence established lexically;
2. overlays branch assumptions;
3. builds a graph from lexical equivalence edges and positive branch equality facts;
4. excludes source-less, negative, and prune-only facts;
5. chooses a deterministic path using lexicographic cost:

```text
(branch-edge count, total edge count)
```

This preferentially uses lexical facts and minimizes branch dependence.

That logic should be integrated into proof dependency recording rather than replaced.

Potential later optimization:

```text
lexical union-find / equivalence index
+
small branch-local edge overlay
```

Do not optimize until dependency correctness is fully tested.

---

# 8. Projection normalization

## 8.1 Normalization modes

`telos-semantic/src/types/projection.rs` has explicit authority modes:

```rust
ProjectionNormalizationMode::AbstractTrait
ProjectionNormalizationMode::SourceConformance
ProjectionNormalizationMode::Exact
ProjectionNormalizationMode::Generic
```

This separation is strong and should be preserved.

## 8.2 Evaluator-local proven witnesses

`ProjectionNormalizationContext` can receive:

```rust
.with_proven_conformances(...)
.with_used_proof_goals(...)
```

The comments correctly state that evaluator proof-session results are **not portable assertions**.

When a matching proven conformance is supplied, the normalizer validates that the witness actually establishes the exact subject/trait goal before using the associated binding.

For exact evidence it requires, among other things:

```text
exact target matches
exact trait ref matches
trait-header proof state is complete
```

For derived evidence it validates the corresponding exact source or guarded rule.

Assumed and compiler-derived evidence are not accepted as an exact proof witness for this path.

## 8.3 Consumed proof dependencies

Successful root normalization can record which proof goals were actually consumed through:

```rust
used_proof_goals
pending_proof_goals
```

This is precisely the mechanism D7 should build upon.

The correct future rule is not:

```text
all facts visible in branch become dependencies
```

but:

```text
only proof facts actually consumed by the produced semantic result
become result dependencies
```

That reduces cache fragmentation and makes escape analysis precise.

---

# 9. Static evaluation architecture

## 9.1 Symbolic operational representation

`telos-semantic/src/static_definition.rs` contains:

```rust
OperationalNode::ProofPredicate {
    goal: ProofPredicateGoal,
    result_type: TypeId,
}
```

The node stores a symbolic goal, not durable proof evidence.

This is the right representation for portable static bodies.

## 9.2 Predicate evaluation

`StaticEvaluator::evaluate_proof_predicate` preserves the important outcome distinctions.

### Open goal

If a goal contains open type terms:

```text
→ produce symbolic proof residual
```

### Equivalent

- proven => `true`;
- distinct rigid closed canonical types with `NotProven` => `false`;
- otherwise unresolved `NotProven` => symbolic residual;
- blocked/dynamic/budget/etc remain distinct.

### Subtype

- proven => true;
- refuted => false;
- blocked/dynamic/budget/etc propagate.

### Conforms

- performs a real conformance proof;
- proven exact/derived evidence is recorded in the current predicate-observation scope;
- missing closed proof => false;
- ambiguous/incomplete/coherence conflict currently becomes an invalid static outcome;
- unknown/blocked/dynamic/budget retain their classifications.

This structure is fundamentally correct.

## 9.3 Condition witness scopes

For `if`:

1. evaluator creates a `predicate_observations` scope;
2. evaluates condition;
3. selects only proofs that were actually observed in evaluated leaves;
4. installs those proofs in `condition_proof_scopes`;
5. evaluates selected branch;
6. pops proof scope.

For `and`, the right operand runs under real proofs from a true left condition.

For `or`, false-left evaluation does not grant positive conformance evidence.

The operational evaluator mirrors the source evaluator for `if` and logical `and`.

## 9.4 Trusted residual identity

`capture_trusted_branch_context()` overlays:

- existing match branch proof environments;
- active condition conformance keys.

`StaticResidualStore` interns:

```text
(ResidualData, StaticTrustedBranchContext)
```

rather than `ResidualData` alone.

This means symbolic residual identity already distinguishes different trusted branch contexts.

That is a sound foundation for proof-dependent specialization.

---

# 10. Static evaluator D7 gate

Two functions make the missing architecture explicit.

## 10.1 Published/specialized result normalization

`normalize_specialized_type` intentionally does:

```rust
let proven_conformances = BTreeMap::new();
```

with the comment that condition witnesses must not affect published result types until proof-dependency escape tracking exists.

## 10.2 Condition-local normalization

`normalize_condition_type` contains:

```rust
const CONDITION_EVIDENCE_ESCAPE_CHECKED: bool = false;
```

and therefore does not currently supply `condition_proof_scopes` to projection normalization.

This gate must not simply be flipped.

First implement:

- proof dependency capture,
- branch result dependency publication,
- join/escape validation,
- specialization identity integration.

Then enable the proof map.

---

# 11. Concrete gap: static `while` does not mirror proof scoping

Checker semantics give a `while P` body the true facts of `P`.

The static evaluator currently does not.

## 11.1 Source evaluator

For `Expr::If`:

```rust
self.predicate_observations.push(BTreeMap::new());
...
```

then branch proof scopes are installed.

For `Expr::While`:

```rust
work.push(Work::AfterWhileCondition(while_expression));
work.push(Work::Evaluate(&while_expression.condition));
```

There is no corresponding observation scope.

`AfterWhileCondition` only reads the Bool and enters the body.

## 11.2 Operational evaluator

`OperationalNode::While` likewise evaluates its condition without opening a predicate observation scope. `AfterOperationalWhileCondition` enters the body without installing true-condition proofs.

## 11.3 Required behavior

The evaluator should mirror TDR/checker semantics:

```text
evaluate loop condition under a fresh observation scope
↓
if true:
    derive true-condition witness scope
    push it
    evaluate body
    pop it
    re-evaluate condition with fresh observation scope
if false:
    do not expose positive proof evidence after loop
```

`break` and `continue` must unwind the condition proof scope correctly.

Tests must cover both source-backed and canonical operational programs.

---

# 12. Static specialization environment

## 12.1 Canonical proof facts

`telos-semantic/src/static_eval/application.rs` defines:

```rust
pub enum CanonicalStaticProofFact {
    Equal(TypeId, TypeId),
    Subtype {
        lower: TypeId,
        upper: TypeId,
    },
    Conforms {
        key: GenericConformanceKey,
    },
}
```

`StaticTrustedBranchContext::substitute` correctly substitutes all three forms.

## 12.2 Concrete bug/asymmetry in environment composition

`StaticSpecializationEnvironmentKey::compose_with_supplied` substitutes:

- equality operands;
- subtype operands;

but currently handles conformance as:

```rust
CanonicalStaticProofFact::Conforms { key } => {
    final_constraints.insert(
        CanonicalStaticProofFact::Conforms {
            key: key.clone()
        }
    );
}
```

The conformance subject and trait arguments are not substituted through the composed substitution.

This disagrees with:

- `StaticTrustedBranchContext::substitute`;
- `substitute_proof_goal`;
- `canonical_conformance_key`.

## 12.3 Risk

An environment can contain:

```text
Conforms<A, Trait<B>>
```

and later specialize:

```text
A = Int
B = String
```

while retaining the stale open conformance fact in its canonical specialization environment.

Potential consequences include:

- wrong residual identity;
- incorrect no-new-facts equality;
- memoization fragmentation or collision by semantic meaning;
- stale proof dependency surviving after concrete specialization.

## 12.4 Required fix

Factor conformance-key substitution into one helper and use it consistently in:

- trusted branch context substitution;
- specialization environment composition;
- proof goal substitution;
- canonical conformance-key construction where appropriate.

Add exact tests:

```text
Conforms<A, Trait<B>>
+ A := Int
+ B := String
→ Conforms<Int, Trait<String>>
```

and verify old/open and new/closed environments do not compare equal.

---

# 13. Artifact architecture

## 13.1 Wire representation

`telos-compiler-artifact/src/semantic/operational.rs` adds:

```rust
ProofPredicateGoalV1
```

with variants:

```text
0 Equivalent
1 Subtype
2 Conforms
```

and `OperationalOpV1` tag `24`:

```rust
ProofPredicate {
    goal,
    result_type,
}
```

Tag 24 is accepted only under semantic-world schema V10.

## 13.2 Artifact validation

The artifact layer validates:

- result type exists;
- result is canonical Bool;
- referenced type IDs exist;
- conformance subject is valid;
- trait owner is valid;
- argument count is bounded;
- nominal trait surface exists unless the declaration is a recognized structural classifier;
- trait generic arity matches.

This is a strong boundary.

## 13.3 Import/export

`telos-semantic/src/artifact/operational.rs`:

- registers type roots for proof goals;
- exports type IDs and conformance keys into artifact IDs;
- imports/relocates them into the consumer type store.

The operation remains a symbolic goal.

## 13.4 Fingerprints

`telos-semantic/src/db/fingerprint.rs` includes:

- callable proof predicate resolutions;
- operational proof predicate nodes;
- semantic type/conformance identity.

This means proof goals participate in semantic/static product identity.

## 13.5 Remaining proof

The missing high-value gate is **source-free specialization**:

```text
provider source → artifact
remove provider source
consumer imports artifact
consumer specializes open proof resolver
result == source-backed specialization
```

The existing P10 prototype should become a permanent integration test.

---

# 14. Runtime generic evidence architecture

## 14.1 Semantic source

`checker/call.rs` publishes generic call conformance bindings with sources such as:

```rust
GenericCallConformanceSource::Exact
GenericCallConformanceSource::Forwarded
GenericCallConformanceSource::Derived
GenericCallConformanceSource::CompilerDerived
```

A `ProofCondition` assumption is deliberately not forwardable into runtime layout.

## 14.2 Callee-owned trait-default layout

The branch corrected an important issue in `telos-core/src/modules/compile.rs`.

For selected trait defaults, the requirement-slot prefix now comes from:

```rust
trait_default_body_evidence_layout(&callable, &analyzed.semantic)?.len()
```

rather than the caller's evidence layout length.

This is the correct ownership rule:

```text
slot numbering belongs to the selected callee
```

## 14.3 Antecedent slot projection

`telos-core/src/modules/semantic_lowering.rs::project_antecedent_slots` handles:

- derived conformance nested signatures;
- exact trait-header signatures;
- normalized obligation alignment;
- exact prerequisite proof-key matching;
- requirement selection.

It has explicit error cases for inconsistent/proof-incomplete evidence.

## 14.4 Explicit limitation: recursive exact runtime evidence

Exact prerequisite evidence currently must satisfy:

```rust
exact_prerequisite_has_flat_runtime_environment(...)
```

Otherwise lowering returns:

```text
"recursive exact trait-header runtime environments are not supported"
```

This is acceptable as a short-term fail-closed limitation if:

- it is documented;
- an exact test proves the compiler rejects such a case;
- no caller silently discards the error.

Do not expand this capability in the same patch as the P0 correctness fix unless a real current program requires it.

---

# 15. Confirmed runtime evidence defect: projection errors are swallowed

In both exact and derived trait-default recipe construction, `compile.rs` currently uses:

```rust
if let Ok(antecedents) =
    project_antecedent_slots(
        &antecedent_evidence,
        &analyzed.semantic,
    )
{
    ...
}
```

An `Err` means the compiler could not construct required executable evidence.

Continuing compilation after that error can create a partial runtime conformance recipe.

## Required correction

Change the contract to:

```rust
let antecedents =
    project_antecedent_slots(
        &antecedent_evidence,
        &analyzed.semantic,
    )
    .map_err(|error| {
        ProgramCompileError::GenericEvidenceLayout(
            format!(
                "failed to materialize trait-default antecedent evidence \
                 for {callable}: {error}"
            )
        )
    })?;
```

Then validate completeness.

No evidence materialization error should be interpreted as “zero antecedents.”

---

# 16. Runtime evidence recipe architecture should be centralized

Current recipe construction is distributed across exact and derived branches in `ProgramCompiler`.

This creates repeated logic for:

- selecting requirement callables;
- finding default requirement slots;
- calculating prefixes;
- projecting antecedents;
- creating nested slot recipes;
- forwarding caller slots;
- attaching type bindings.

The code frequently creates:

```rust
nested_slots: Box::new([])
```

for selections.

That may be correct when the selected callable genuinely has no nested executable evidence, but the construction itself does not prove that.

## Recommended target API

```rust
fn materialize_runtime_evidence(
    selected_callable: &CallableId,
    selection: &RequirementSelectionTemplate,
    proof: &GenericConformanceEvidence,
    context: &RuntimeEvidenceMaterializationContext<'_>,
) -> Result<ValidatedRuntimeEvidenceRecipe, RuntimeEvidenceMaterializationError>
```

The result should guarantee:

- callee-layout identity;
- every required slot populated exactly once;
- no out-of-range slots;
- no conflicting duplicates;
- nested evidence recursively complete;
- forwarded slots explicitly authorized;
- fail-closed behavior.

The VM should consume a complete recipe and should never repair missing semantic evidence.

---

# 17. Confirmed runtime type-form defect: abstract projection becomes `Nil`

`telos-core/src/modules/semantic_lowering.rs` classifies associated/type-member projections as:

```rust
RuntimeTypeFormValueSpec::AbstractProjection
```

`telos-core/src/compiler/lib/expr.rs` then treats:

```rust
TypeParameter { .. } | AbstractProjection
```

as:

```rust
self.emit(Bytecode::Nil, range);
```

An unresolved type projection is not semantically nil.

## Required classification

Every type-form value at executable lowering must be one of:

| Category | Behavior |
|---|---|
| closed materializable type | emit runtime type representation |
| reified type parameter, if supported | emit its runtime representation |
| static-only type parameter | reject value materialization |
| static-only associated projection | reject value materialization |
| projection normalized to closed type | emit closed representation |
| actual nil | emit `Bytecode::Nil` |

The correct short-term fix is to make unsupported runtime materialization explicit.

Also audit `TypeParameter { .. } -> Nil`; it may be the same sentinel problem.

---

# 18. `measure` production architecture

## 18.1 Kind traits

`packages/measure/src/algebra/kind.telos` now uses the canonical-kind model:

```telos
trait QuantityKind {
  @class canonical -> Self
  name -> String
  dimension -> Dimension
}

trait ProductKind<Rhs> {
  type Output
}

trait QuotientKind<Rhs> {
  type Output
}
```

This is a major improvement over witness-method laws.

It removes the possibility that a law declares:

```text
associated Output = C
```

but returns a value of another type from a witness method.

## 18.2 Quantity operators

`packages/measure/src/quantity/quantity.telos` uses:

```telos
const *<R>(_ other: Quantity<R, N>)
  -> Quantity<<K as ProductKind<R>>::Output, N>
  where
    R |= QuantityKind,
    K |= ProductKind<R>,
    <K as ProductKind<R>>::Output |= QuantityKind,
    N |= QuantityScalar
```

and builds the kind through:

```telos
let outputKind =
  (<K as ProductKind<R>>::Output).canonical
```

It then validates the law's dimension at runtime/static evaluation:

```telos
let expected =
  self.kind.dimension * other.kind.dimension

if not outputKind.dimension.equivalent(expected) {
  throw InvalidSemanticLawError.new(...)
}
```

The quotient path is symmetric.

This is the right production surface today.

## 18.3 Standard law ownership

`packages/measure/src/standard/kinds.telos` consolidates the standard semantic kinds and laws in one module.

This solves the conformance ownership problem without creating cycles between per-domain kind modules.

The current catalog has:

- 40 kinds;
- 106 directed product/quotient laws;
- 27 underlying triples.

The one-module closed algebra is a reasonable implementation constraint under current Telos coherence/ownership rules.

## 18.4 Static law validation

`packages/measure/src/standard/validation.telos` defines:

```telos
type ValidateKindLaws: Bool { ... }
```

and checks every directed law against dimensions.

This provides compile-time dimensional validation independently of runtime quantity construction.

---

# 19. Law-table prototype architecture

## 19.1 Catalog

`packages/measure/prototypes/law-table/src/laws.telos` expresses the standard algebra as 27 triples:

```telos
type StandardLaws = (
  (Area, Length, Length),
  (Volume, Length, Area),
  ...
)
```

## 19.2 Resolver

`resolver.telos` conceptually implements:

```text
standard row lookup
→ commuted product
→ extension conformance
→ ambiguity detection
→ missing-law error
```

For product fallback, square and non-square cases differ to avoid incorrectly declaring a law ambiguous merely because `A == B`.

This is the right prototype policy.

## 19.3 Why it is not production operator surface yet

The branch's own capability report identifies blockers:

### Law probe P1/P2 — type-level tuple iteration/subscript

The language cannot yet reliably iterate `StandardLaws` as type tuples and use:

```telos
law[i]
```

as a type term.

### Law probe P3 — static type functions in signatures

A generic method signature cannot yet use a static type function such as:

```telos
KindProduct<K, R>
```

as a signature/constraint-forming computation.

This is the largest blocker to replacing `ProductKind` constraints with a central resolver.

### Law probe P5 — throw-only type body

A type function whose only terminal is a throw is rejected because the checker requires a type-form result of kind `Type`.

### P9 — resolver budget

Worst-case row scans need budget calibration and memoization proof.

### P10 — cross-package resolver

Provider/consumer source-free behavior is not yet a permanent gate.

Therefore:

> Do not replace the production `ProductKind` / `QuotientKind` operator surface with model D in the merge-critical phase.

Use the table as:

- catalog;
- generator/validator;
- future language stress test.

---

# 20. Measure verification architecture

## 20.1 CI workflow

`.github/workflows/measure-verification.yml`:

1. validates the law catalog;
2. builds Archon from the checkout;
3. runs `packages/measure/scripts/verify.sh`.

It uses strict committed Universe-artifact behavior in CI and embedded Universe source.

## 20.2 Package script

`packages/measure/scripts/verify.sh` runs:

```text
Archon check
Archon build
Archon runtime tests
build custom-units
build custom-units-consumer
build static-algebra
cargo test telos-core modules_measure_probes
```

This is a good division:

```text
Archon = package-facing behavior
Rust probes = exact compiler-internal claims
```

## 20.3 Exact compiler probes

`telos-core/tests/core/modules/measure_probes.rs` asserts:

- exact compile-fail diagnostic code and source span;
- no unrelated package errors;
- compile-pass analysis;
- exact static reduction;
- exact `Rational` structure/value;
- specialized generic bindings;
- selected callable identity;
- conformance evidence.

This is much stronger than a CLI-output-only test.

Preserve this style.

---

# 21. Merge-critical implementation findings

## MC-01 — D7 proof escape/dependency tracking is missing

**Severity:** architectural blocker to full TDR-0106 authority  
**State:** deliberately gated, not an accidental regression

### Evidence

- `effective_generic_evidence()` is lexical-only.
- evaluator condition witness normalization is disabled.
- comments explicitly reference missing escape tracking.

### Requirement

Implement proof consumption/dependency tracking before activating branch evidence.

---

## MC-02 — Runtime antecedent projection errors are swallowed

**Severity:** high correctness defect  
**State:** confirmed source defect

### Requirement

Propagate errors and validate complete runtime recipe.

---

## MC-03 — `AbstractProjection -> Bytecode::Nil`

**Severity:** high semantic defect  
**State:** confirmed source defect

### Requirement

Reject unsupported runtime materialization or reify correctly.

---

## MC-04 — `Conforms` static specialization fact is not substituted during environment composition

**Severity:** high-medium cache/specialization correctness  
**State:** confirmed asymmetry

### Requirement

Use one canonical proof-fact substitution helper.

---

## MC-05 — Static `while` lacks proof-condition scope parity

**Severity:** medium-high semantic incompleteness  
**State:** confirmed source/evaluator mismatch

### Requirement

Implement source and operational loop condition observation/proof scopes.

---

## MC-06 — Joined proof provenance is compressed to one expression

**Severity:** medium architecture risk; becomes important when D7 activates  
**State:** representation limitation

### Requirement

Represent proof justification/dependency independently of display origin.

---

## MC-07 — Recursive exact antecedent runtime environments are unsupported

**Severity:** capability limitation, not a current unsoundness if fail-closed  
**State:** explicit limitation

### Requirement

Keep rejection and test it in Horizon A. Implement recursive materialization later only if required.

---

# 22. Target D7 architecture

D7 should not be implemented as “make `effective_generic_evidence()` include `flow.proofs`.”

It needs three pieces:

```text
1. proof authority
2. proof consumption
3. proof escape/publication validation
```

## 22.1 Authority representation

Keep `ProofFact` as proposition identity.

Add a separate justification representation.

Recommended:

```rust
pub struct ProofFactSet {
    positive: BTreeSet<ProofFact>,
    negative: BTreeSet<ProofFact>,
    prune_only: BTreeSet<ProofFact>,

    positive_justifications:
        BTreeMap<ProofFact, ProofJustificationId>,

    // diagnostic origins can remain separate.
}
```

Arena:

```rust
pub enum ProofJustification {
    Predicate(ExpressionId),

    Lexical {
        owner: TypeParameterOwner,
        ordinal: u32,
    },

    All(Box<[ProofJustificationId]>),

    Any(Box<[ProofJustificationId]>),
}
```

Alternative minimal implementation if this is too invasive:

```rust
enum ProofOrigin {
    Predicate(ExpressionId),
    Joined(Box<[ExpressionId]>),
}
```

But a normalized arena is preferable for incremental identity.

## 22.2 Consumed dependency set

Any operation that succeeds only because of branch proof authority must report which proof facts it consumed.

Define something like:

```rust
#[derive(Clone, Debug, Default)]
pub struct ProofDependencySet {
    facts: BTreeMap<ProofFact, ProofJustificationId>,
}
```

Potential consumers:

- equivalence proof;
- subtype check if branch subtype is used;
- assumed conformance resolution;
- associated projection normalization;
- generic call applicability;
- static member/type projection.

Do not automatically attach every visible proof fact to every expression.

## 22.3 Result dependency

Extend relevant checked semantic results with proof dependencies.

Candidates:

```text
TypedExpression / expression analysis
CallSpecialization
projection normalization result
static residual trusted context
branch value/local type publication
```

The exact storage should be centralized enough that a branch result can be validated at an escape boundary.

## 22.4 Escape rule

At a branch join or publication boundary:

```text
result proof dependencies
⊆ proof authority valid in joined region
```

If not:

- either preserve a symbolic conditional result where static semantics permit it;
- or report `proof.refinement.escape`.

A branch-local type computation returned directly from a static type function is a special allowed form when its returned type value is itself the selected branch result and is not being treated as unconditional evidence outside that static computation.

This distinction must be encoded, not inferred from a blanket exemption.

---

# 23. Activating checker branch evidence after D7

Once dependency/escape tracking exists, change:

```rust
pub(crate) fn effective_generic_evidence(&self)
    -> Cow<'_, GenericEvidenceEnvironment>
```

to return a branch-refined environment when positive facts exist.

Conceptually:

```rust
pub(crate) fn effective_generic_evidence(
    &self,
) -> Cow<'_, GenericEvidenceEnvironment> {
    if self.flow.proofs.positive.is_empty() {
        return Cow::Borrowed(&self.generic_evidence);
    }

    Cow::Owned(
        self.generic_evidence
            .with_branch_assumptions(&self.flow.proofs)
    )
}
```

However, the production version should also:

- record/return the dependency source when a branch fact is actually consumed;
- not treat missing origin as authority;
- preserve the original runtime layout;
- be phase-aware if necessary;
- keep runtime call forwarding rejection.

## Required tests

```telos
type Resolve<A: Type, B: Type>: Type {
  if Conforms<A, ProductKind<B>> {
    return <A as ProductKind<B>>::Output
  }
  ...
}
```

must type-check *open* inside the true branch because of branch evidence, not only happen to reduce after closed specialization.

Also test:

```telos
if Equivalent<A, B> {
  // operations requiring A == B
}
```

and subtype.

---

# 24. Activating evaluator branch witnesses after D7

Replace the compile-time constant gate:

```rust
const CONDITION_EVIDENCE_ESCAPE_CHECKED: bool = false;
```

with real dependency-aware proof supply.

When a projection normalization consumes a condition witness:

1. pass active exact/derived proof map;
2. collect `used_proof_goals`;
3. attach those goals to the produced residual/result identity;
4. validate escape at publication;
5. preserve the same dependency through specialization.

`normalize_specialized_type` should likewise be allowed to use active condition proof witnesses only when the resulting published type carries/validates those dependencies.

---

# 25. Implementation program

The following stages are ordered by semantic dependency.

---

## Stage A0 — Freeze baseline and add targeted failing tests

**Goal:** make current gaps reproducible before modifying architecture.

### Record branch

```bash
git rev-parse HEAD
git merge-base main HEAD
git status --short
```

Expected inspected baseline:

```text
HEAD  8d333ba8af311cad70dfcafad00cf0ced4c19edb
base  74d6ff508abff8895a4413a882e53d51ca9729bf
```

Do not stash/reset/format globally.

### Add tests first for

1. antecedent projection failure;
2. abstract projection runtime value;
3. conformance fact substitution during environment composition;
4. `while Conforms<...>` static body proof scope;
5. open checker branch projection requiring proof evidence.

The fifth test should remain expected-failing/gated until D7 implementation.

---

# 26. Stage A1 — Fail-closed runtime evidence

**Priority:** P0

## Files

- `telos-core/src/modules/compile.rs`
- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/tests/core/*`

## Tasks

### A1.1 Propagate `project_antecedent_slots` errors

Fix exact and derived paths.

### A1.2 Validate slot completeness

Before storing a trait-default recipe, assert/validate:

- all slot indices in range;
- no duplicate incompatible slot;
- all callee-required runtime slots present;
- antecedent prefix matches callee layout;
- requirement offset uses callee requirement map.

### A1.3 Preserve explicit recursive-evidence limitation

Keep:

```text
recursive exact trait-header runtime environments are not supported
```

as a compile-time failure for now.

Add a direct test.

### A1.4 Validate nested selection

Any selected callable with non-empty evidence layout must not receive `nested_slots: []` without proof that its required environment is supplied elsewhere.

## Acceptance

- no `if let Ok(project_antecedent_slots(...))` remains in executable recipe construction;
- malformed proof-complete evidence cannot compile to a partial recipe;
- existing `Iterable.lastOption` runtime regression remains green.

---

# 27. Stage A2 — Correct runtime type-form lowering

**Priority:** P0

## Files

- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/src/compiler/lib/expr.rs`
- runtime lowering tests.

## Tasks

### A2.1 Replace `AbstractProjection`

Prefer:

```rust
StaticOnlyProjection {
    projection: TypeId,
}
```

rather than a name that implies it is a runtime value.

### A2.2 Reject materialization

At expression value emission:

```rust
return Err(
    CompilerError::StaticTypeFormHasNoRuntimeValue {
        projection,
        range,
    }
);
```

Use the repository's existing compiler error structure rather than inventing a public diagnostic if a lower-level compile error is appropriate.

### A2.3 Audit type parameters

Determine whether:

```rust
RuntimeTypeFormValueSpec::TypeParameter { .. }
→ Bytecode::Nil
```

is semantically justified.

If Telos does not reify generic type parameters as runtime values, reject their runtime materialization too.

### A2.4 Preserve erased static type use

Do not reject associated projections merely because they exist in a type annotation. Only fail when executable lowering actually demands a runtime value.

## Acceptance

No unresolved type form is represented by `Nil` merely because it lacks a runtime representation.

---

# 28. Stage A3 — Fix specialization proof substitution

**Priority:** P0/P1, small isolated correctness patch

## File

- `telos-semantic/src/static_eval/application.rs`
- possibly `static_eval/specialize.rs`.

## Task

Extract:

```rust
fn substitute_canonical_proof_fact(
    fact: &CanonicalStaticProofFact,
    substitution: &TypeSubstitution,
    types: &mut TypeStore,
) -> Result<CanonicalStaticProofFact, ...>
```

Use it from:

- `StaticTrustedBranchContext::substitute`;
- `StaticSpecializationEnvironmentKey::compose_with_supplied`.

Ensure `Conforms` substitutes:

- canonical subject;
- every trait argument.

## Tests

```text
Equal<A,B>       → Equal<Int,String>
Subtype<A,B>     → Subtype<Int,String>
Conforms<A,T<B>> → Conforms<Int,T<String>>
```

Also test transitive type-binding closure.

---

# 29. Stage A4 — Static loop proof-scope parity

**Priority:** P1

## File

- `telos-semantic/src/static_eval/machine.rs`

## Source evaluator protocol

When encountering `Expr::While`:

```text
push predicate observation scope
evaluate condition
pop observations
if condition true:
    derive source_condition_proofs(condition, true, observations)
    push condition proof scope
    evaluate body
    pop proof scope
    repeat with a fresh observation scope
if false:
    finish loop
```

## Operational evaluator protocol

Mirror the same behavior for:

```rust
OperationalNode::While
```

Do not reuse the previous iteration's proof observations.

## Control unwind

`break`, `continue`, return/raise, and evaluator errors must not leak condition proof scopes.

Use explicit work continuations rather than relying on incidental stack shape.

## Tests

- true closed `Conforms` body can consume the matching witness;
- false predicate body not executed;
- `continue` gets a fresh condition proof;
- `break` does not expose proof after loop;
- source and operational evaluation agree.

---

# 30. Stage A5 — Implement D7 proof dependency and escape tracking

**Priority:** P1, architectural center of remaining work

## Files

Primary:

- `telos-semantic/src/proof_fact.rs`
- `checker/flow/state.rs`
- `checker/control.rs`
- `checker/context.rs`
- `generic_evidence.rs`
- `types/projection.rs`
- `static_eval/application.rs`
- `static_eval/machine.rs`
- `db/fingerprint.rs`.

## Subtasks

### A5.1 Proof justification arena

Separate proposition identity from proof justification.

### A5.2 Consumer dependency API

Proof consumers should be able to report consumed branch facts.

### A5.3 Projection dependency

Wire `with_used_proof_goals` through checker/evaluator projection normalization.

### A5.4 Equality dependency

Use `branch_equivalence_dependencies`.

### A5.5 Conformance dependency

When a branch `ProofCondition` assumption is used, record that exact fact.

### A5.6 Join provenance

On join:

- proposition stays positive only if valid on all reachable predecessors;
- justification becomes a canonical `Any` of predecessor justifications;
- prune-only remains non-authoritative.

### A5.7 Escape validation

At branch-result and binding publication boundaries, ensure dependencies are valid in the destination region.

### A5.8 Diagnostic

Implement/finish:

```text
proof.refinement.escape
```

with:

- predicate source;
- escaping type/value site;
- recommended lexical `where` constraint where appropriate.

## Acceptance

No branch-local proof may silently become unconditional after a join.

---

# 31. Stage A6 — Activate `effective_generic_evidence`

After A5 only.

## Tasks

### A6.1 Checker

Overlay positive branch facts.

### A6.2 Projection

Allow checker projection normalization to consume branch evidence and publish dependencies.

### A6.3 Generic inference

Ensure equality/subtype proof facts may solve relevant inference obligations only while valid.

### A6.4 Generic call checking

Preserve current rule:

```text
ProofCondition conformance cannot be forwarded as runtime generic evidence
```

unless the call is completely statically resolved and no runtime slot is required.

### A6.5 Runtime open conditions

Keep existing diagnostic boundary. Do not create a new runtime conditional-evidence ABI in this stage.

---

# 32. Stage A7 — Activate static condition witness normalization

After A5/A6.

## Tasks

Replace the constant gate with proof-dependency-aware behavior.

### Local branch normalization

Use:

```rust
condition_proof_scopes
```

as exact/derived proof witnesses.

### Consumed-proof recording

Collect only proof goals actually used by successful normalization.

### Residual identity

Ensure those dependencies reach:

```text
StaticTrustedBranchContext
StaticApplicationKey
StaticResidualStore interning
```

### Result publication

Before a type/value escapes the branch, validate dependencies.

### Source/operational parity

Both AST-backed evaluator and imported canonical operational evaluator must behave identically.

---

# 33. Stage A8 — Centralize runtime evidence materialization

After fail-closed A1 is stable.

## Goal

Replace duplicate recipe assembly with a validated materializer.

## Proposed structure

```rust
pub(crate) struct RuntimeEvidenceMaterializationContext<'a> {
    pub snapshot: &'a SemanticSnapshot,
    pub caller_layout: &'a GenericEvidenceLayout,
    pub call_type_recipes: ...,
}

pub(crate) struct ValidatedRuntimeEvidenceRecipe {
    pub callee_layout: RuntimeEvidenceLayoutIdentity,
    pub slots: Box<[RuntimeConformanceSlotRecipe]>,
}
```

## Materializer responsibilities

- exact evidence;
- derived evidence;
- forwarded evidence;
- trait default;
- conformance callable;
- inherent/conditional selection;
- antecedents;
- sibling requirements;
- nested evidence;
- type bindings;
- slot validation;
- cycle detection.

## Do not

Move proof search into the VM.

---

# 34. Stage A9 — Artifact/source-free proof closure

## Files

- `telos-compiler-artifact/src/semantic/operational.rs`
- `telos-compiler-artifact/src/semantic/world.rs`
- `telos-semantic/src/artifact/*`
- artifact tests
- provider/consumer integration fixtures.

## Compatibility matrix

| Writer | Reader | Expected |
|---|---|---|
| V8 | V10 | accept |
| V9 | V10 | accept |
| V10 | V10 | accept |
| old schema carrying op 24 | V10 | reject |
| V10 non-Bool proof result | V10 | reject |
| V10 invalid type ID | V10 | reject |
| V10 invalid trait owner | V10 | reject |
| V10 wrong trait arity | V10 | reject |

## Source-free integration test

Provider exports an open static resolver.

Consumer:

- has no provider source;
- loads provider artifact;
- supplies closed arguments;
- specializes proof goal;
- normalizes associated projection;
- obtains same result as source-backed path.

Test success, missing law, ambiguity, and open residual behavior.

---

# 35. Stage A10 — Incremental/fingerprint proof

## Required tests

Changing any of the following must invalidate a dependent static product:

- proof predicate trait declaration;
- proof predicate type argument;
- associated binding used by selected proof;
- conformance implementation selected by a proof;
- branch equality used by normalization.

Unrelated branch facts that are not consumed should not unnecessarily invalidate the result if the dependency architecture supports used-only dependency tracking.

---

# 36. Stage A11 — Merge-critical regression matrix

## Proof predicates

Cartesian coverage:

```text
{Equivalent, Subtype, Conforms}
×
{direct, not, and, or}
×
{if, else-if, while, early-return, join}
```

## Conformance forms

```text
Exact
Assumed lexical
Assumed proof condition
Derived conditional
Derived guarded rule
Compiler derived structural
```

## Projection forms

```text
associated projection
type-member projection
closed
open
closed after specialization
proof-dependent
lexically refined
```

## Evidence runtime forms

```text
exact + no antecedent
exact + one antecedent
exact + multiple antecedents
derived + nested evidence
trait default
explicit conformance callable
forwarded caller slot
unsupported recursive exact antecedent
```

---

# 37. Horizon B — law-table language enablement

Only begin after Horizon A merge criteria are satisfied.

---

## Stage B1 — Type-level tuple iteration and subscript

### Problem

The prototype wants:

```telos
for law in StandardLaws {
  if Equivalent<law[1], A> { ... }
}
```

Current type tuple iteration/subscript does not provide a stable type term to the static resolver.

### Required architecture

Do not special-case `StandardLaws`.

Generalize static iteration so a tuple of `Type` values yields kinded/static type terms.

Required operations:

```text
read tuple element as type-valued static term
index/subscript with compile-time integer
preserve kind = Type
carry residual if tuple/index is open where supported
```

### Tests

- homogeneous type tuple;
- tuple-of-tuples;
- nested `law[0]`, `law[1]`, `law[2]`;
- invalid index;
- value tuple must not masquerade as type tuple;
- artifact round trip.

---

# 38. Stage B2 — Static type function use in signatures

### Problem

The desired operator surface might use:

```telos
-> Quantity<Product<K,R>, N>
```

or constraints involving a static type resolver.

Current signature publication fails before the static type function can participate canonically.

### Required design

Static type functions used in signatures need a stable semantic form before body evaluation.

Options:

1. canonical static type-application term in the type store;
2. eagerly evaluate only when arguments are closed;
3. retain a symbolic static type application when arguments are open and specialize it later.

The third is the general solution.

### Requirements

- signature identity includes target static definition and canonical arguments;
- substitution traverses static type applications;
- normalization can reduce them when closed;
- artifacts serialize them source-free;
- fingerprints include static-definition semantic identity;
- recursive static type applications participate in cycle/budget control.

Do not implement this as a textual alias expansion.

---

# 39. Stage B3 — `Never` / throw-only static type bodies

### Problem

A resolver whose terminal behavior is:

```telos
throw MissingKindLaw...
```

may have no ordinary type-form result on that path.

### Required semantics

A static `type` body should permit paths that terminate with `Never`.

The definition remains valid if every reachable normal return satisfies the declared kind and every other path is non-returning.

This should reuse ordinary control-flow terminal analysis rather than special-case `throw`.

### Diagnostic behavior

At a closed call that reaches throw:

```text
static.raise
```

should identify:

- type function;
- specialization arguments;
- throw site;
- call site.

---

# 40. Stage B4 — Runtime computed kind use

After B2.

Verify:

```telos
Product<K,R>.canonical
```

in a generic method can lower through the existing static/runtime boundary without:

- re-running a law scan at ordinary runtime if compile-time specialization can resolve it;
- substituting type forms with nil;
- losing result-kind runtime metadata.

Compare generated executable recipe with the existing `ProductKind` constraint path.

---

# 41. Stage B5 — Resolver budget and memoization

A 27-row product lookup can perform approximately four equality checks per row in the naive worst case, plus fallback proof search.

Measure:

```text
static fuel
proof queries
equality queries
memo hits
row iterations
residual specializations
```

Required tests:

- first-row match;
- last-row match;
- no standard match + extension;
- no law;
- repeated same `(A,B)` lookup;
- many unique pairs.

Cache by canonical argument identity and relevant proof environment.

Do not allow the table to bypass static evaluation budgets.

---

# 42. Stage B6 — Cross-package law resolver

Promote P10 provider/consumer to a permanent test.

Test:

- standard law in provider;
- third-party law in consumer where coherence permits;
- source-free provider artifact;
- ambiguity;
- missing law;
- schema/fingerprint invalidation.

This stage also determines whether the table can become an authoritative language/library surface rather than a validation artifact.

---

# 43. Recommended production decision for `measure`

Until B1–B6 are done:

## Keep

```text
Model B:
ProductKind / QuotientKind associated Output
+
QuantityKind.canonical
+
static dimension validation
```

## Use law table for

- catalog deduplication analysis;
- CI validation;
- code generation if desired;
- compiler capability probes.

## Do not yet use law table for

- production `Quantity.*` return type;
- generic signature formation;
- replacement of generic conformance constraints.

This gives `measure` reliable open-generic ergonomics today while continuing to exercise the future language path.

---

# 44. Exact test plan by package

## `telos-ast`

Add/retain:

```text
qualified projection expression
qualified projection as class-side receiver
expression-bodied member
projection inside static type function body
```

## `telos-semantic`

Add:

```text
proof fact boolean composition
proof join provenance
proof escape accepted/rejected
effective branch evidence
branch equality dependency
branch conformance dependency
branch subtype dependency
while proof body scope
condition proof specialization substitution
projection proof consumption
runtime-open proof rejection
```

## `telos-compiler-artifact`

Add:

```text
V10 proof op roundtrip
old-schema rejection for tag 24
malformed goal rejection
Bool result validation
trait arity validation
source-free relocation
```

## `telos-core`

Add:

```text
exact trait-default antecedent
derived trait-default antecedent
multiple antecedents
invalid/incomplete antecedent compile error
nested selection recipe
runtime projection materialization rejection
runtime type parameter materialization boundary
source-free provider consumer
```

## `packages/measure`

Add/retain:

```text
law catalog validation
static law dimension validation
exact static proof constants
runtime/static exact agreement
third-party custom units
wrong kind
wrong law
missing law
ambiguous extension law
open generic resolver probes
```

---

# 45. Validation commands

Use constrained concurrency initially:

```bash
export RUST_TEST_THREADS=2
```

## Focused semantic gates

```bash
cargo test -j 2 -p telos-semantic --test semantic proof_refinement
cargo test -j 2 -p telos-semantic --test semantic dynamic_option_sentinel
cargo test -j 2 -p telos-semantic --test semantic last_option_range
```

Exact test filters may differ according to the repository's test module names; inspect before running rather than relying on stale command strings.

## Core focused gates

```bash
cargo test -j 2 -p telos-core --test core modules_measure_probes
cargo test -j 2 -p telos-core --test core range_last_stays_scalar_while_generic_iterable_last_option_is_optional
```

## Artifact

```bash
cargo test -j 2 -p telos-compiler-artifact
```

## Source-bootstrap compiler gates

```bash
export TELOS_UNIVERSE_ARTIFACT=''

cargo test -j 2 -p telos-semantic
cargo test -j 2 -p telos-compiler-artifact
cargo test -j 2 -p telos-core
```

## Normal artifact-backed gates

Run separately:

```bash
unset TELOS_UNIVERSE_ARTIFACT

cargo test -j 2 -p telos-semantic
cargo test -j 2 -p telos-compiler-artifact
cargo test -j 2 -p telos-core
```

Source bootstrap and artifact-backed execution prove different properties. Both matter.

## Measure

```bash
python3 packages/measure/prototypes/law-table/tools/laws.py packages/measure
packages/measure/scripts/verify.sh
```

The script is the package-facing aggregate gate.

---

# 46. Commit decomposition

Do not continue the branch as another monolithic compiler commit.

Recommended sequence:

1. `test(core): expose trait-default antecedent materialization failures`
2. `fix(core): fail closed on antecedent evidence projection`
3. `test(core): cover runtime abstract projection materialization`
4. `fix(core): remove abstract type projection nil lowering`
5. `test(static): specialize conformance proof facts through composed environments`
6. `fix(static): canonicalize substituted conformance proof facts`
7. `test(static): cover proof-refining while conditions`
8. `fix(static): align while proof scopes with checker semantics`
9. `refactor(semantic): add proof justification and dependency identities`
10. `feat(semantic): validate proof dependency escape`
11. `feat(semantic): activate branch effective generic evidence`
12. `feat(static): enable dependency-tracked condition witness normalization`
13. `refactor(core): centralize runtime evidence materialization`
14. `test(artifact): complete V10 proof predicate compatibility matrix`
15. `test(integration): source-free proof resolver specialization`
16. `test(measure): expand adversarial semantic-law matrix`
17. `docs: reconcile proof refinement implementation status`
18. later Horizon B commits, each capability separately.

---

# 47. Review checkpoints

## R0 — Safety floor

Must be true before broader semantic activation:

- no swallowed antecedent projection errors;
- no `AbstractProjection -> Nil`;
- `Conforms` proof facts substitute correctly;
- static loop proof scopes match checker semantics.

## R1 — D7 semantic authority

Must be true before enabling `effective_generic_evidence`:

- proof dependencies represented;
- join provenance represented;
- escape validation implemented;
- diagnostics exist;
- negative/prune-only facts proven non-authoritative.

## R2 — Checker/evaluator activation

Must be true:

- open branch projection checks using proof evidence;
- branch proof cannot escape;
- static evaluator consumes exact condition witness;
- source and operational evaluator agree.

## R3 — Runtime evidence

Must be true:

- one validated materialization path;
- exact/derived/forwarded cases covered;
- recursive unsupported case fails explicitly;
- no runtime semantic repair.

## R4 — Artifact closure

Must be true:

- V10 matrix;
- source-free specialization;
- proof-dependent fingerprints/invalidation.

## R5 — Measure closure

Must be true:

- law catalog;
- static dimension validation;
- exact static values;
- runtime agreement;
- discriminating negatives;
- custom units.

## R6 — Merge readiness

Must be true:

- full relevant workspace/package suites pass in selected bootstrap modes;
- no temporary tracing/debug output;
- documentation distinguishes focused Measure completion from full TDR implementation;
- branch diff contains no unrelated generated artifact drift.

---

# 48. Performance plan

Do not optimize the proof system blindly.

Instrument:

| Counter | Purpose |
|---|---|
| proof predicate evaluations | proof workload |
| conformance proof searches | search cost |
| exact/derived proof reuse hits | reuse effectiveness |
| projection normalization calls | duplicate work |
| branch equivalence graph traversals | D7 equality cost |
| static residual intern hits | symbolic reuse |
| static application memo hits | specialization reuse |
| evidence recipe materializations | runtime compile cost |
| nested evidence depth | pathological generic chains |
| artifact proof-goal validation count | import cost |

Compare:

```text
main
vs
proof-refinement before D7
vs
proof-refinement after D7
```

on:

- Universe source bootstrap;
- `measure`;
- a synthetic generic-evidence stress fixture.

The branch's static-evaluation budget architecture should remain the authority. Proof refinement must charge work through existing query/static budgets rather than introduce an unmetered proof path.

---

# 49. Diagnostic requirements

Preserve exact terminal distinctions.

| Condition | Diagnostic/outcome |
|---|---|
| open static proof | symbolic residual |
| closed missing conformance | false / missing law according to caller semantics |
| ambiguous conformance | ambiguity/coherence terminal |
| incomplete evidence | incomplete/blocked terminal |
| branch evidence escape | `proof.refinement.escape` |
| open runtime proof condition | `proof.refinement.open_runtime_condition` |
| runtime evidence materialization failure | compile error, not partial recipe |
| unsupported runtime type-form value | explicit lowering error |
| static budget exhaustion | budget diagnostic |
| malformed artifact | artifact validation error |

Reduce use of generic `UnsupportedExpression` for cases with known semantic meaning over time. It is acceptable internally during development, but merge-quality diagnostics should preserve actionable categories at public boundaries.

---

# 50. Documentation updates required

Update:

- TDR-0106 implementation status;
- `docs/spec/lang/typing/generic-constraints.md`;
- `docs/spec/lang/typing/associated-types.md`;
- `docs/spec/lang/typing/static-evaluation.md`;
- `docs/spec/lang/typing/type-tests.md`;
- `docs/implementation-spec/measure-and-units/law-table-and-proof-refinement.md`;
- `docs/implementation/MEASURE-static-evaluation/C1-static-proof/*`.

Clarify the revision mismatch in historical checkpoint records: they refer to the earlier `74d6ff508` worktree/base state while the remote implementation branch now has HEAD `8d333ba8`.

Do not erase the historical checkpoint. Add explicit:

```text
base revision
implementation revision
verification revision
bootstrap mode
```

fields.

---

# 51. Definition of done for Horizon A

The branch is ready to merge as proof-refinement infrastructure when all of the following hold.

## Proof semantics

- direct `Equivalent`, `Subtype`, and nominal `Conforms` refinement is correct;
- `not`, `and`, `or`, `if`, `else-if`, `while`, and early exit have tested fact semantics;
- negative and prune-only facts cannot provide evidence;
- branch-local positive facts have valid proof justification;
- joined proof authority is sound.

## Escape/dependency

- proof consumers report dependencies;
- branch-dependent result cannot escape without validation;
- unused visible facts do not automatically become dependencies;
- `proof.refinement.escape` is precise.

## Static evaluator

- open goals residualize;
- closed stable misses refute only when semantically justified;
- exact predicate proof is reused by matching projection;
- source/operational evaluator parity;
- loops propagate true proof scopes;
- conformance specialization keys are canonical after substitution.

## Runtime

- open runtime proof conditions remain rejected;
- branch proof assumptions do not invent runtime ABI slots;
- runtime evidence recipes are callee-layout-complete;
- evidence projection errors fail compilation;
- no type-level projection becomes nil.

## Artifacts

- symbolic goals round-trip under V10;
- malformed goals reject;
- source-free specialization works;
- fingerprints include proof-relevant semantic identity.

## Measure

- production remains Model B;
- 40-kind / 106-law catalog remains coherent;
- static dimensional validation passes;
- exact static values pass;
- runtime agreement passes;
- negative fixtures remain discriminating.

---

# 52. Definition of done for Horizon B

The law table can replace explicit directed impls as a production resolver only when:

1. type-level tuple iteration/subscript is first-class and kind-safe;
2. static type functions have canonical open representation in signatures;
3. throw-only/Never static bodies are valid;
4. computed result kind can flow through generic method signatures and runtime lowering;
5. table scans respect static budget and memoization;
6. source-free cross-package resolution is tested;
7. third-party extension/coherence behavior is specified;
8. ambiguity behavior is deterministic;
9. diagnostics are at least as good as current `ProductKind` constraint diagnostics.

Until then, Model B is the correct production design.

---

# 53. Final execution recommendation

The repository does **not** need another broad redesign. Most of the correct abstractions already exist:

- canonical `ProofFact`;
- positive/negative/prune-only lanes;
- proof-condition origin on assumed conformance;
- slot-free branch evidence overlay;
- rich generic proof outcomes;
- normalization modes;
- proven-conformance witness injection;
- used-proof-goal tracking;
- symbolic proof residuals;
- trusted residual context;
- V10 symbolic artifact operation;
- callee-owned evidence layout;
- exact `measure` compiler probes.

The remaining work is primarily about **closing authority boundaries**.

Execute in this order:

```text
fail-closed runtime evidence
        +
correct type-form lowering
        +
canonical proof substitution
        +
loop proof parity
        ↓
D7 proof dependencies and escape
        ↓
activate checker branch evidence
        ↓
activate evaluator condition witnesses
        ↓
centralize runtime evidence materialization
        ↓
source-free artifact proof
        ↓
full Measure/compiler gates
```

Then, and only then:

```text
type-tuple iteration
→ static type functions in signatures
→ throw-only static type bodies
→ computed generic KindProduct
→ budget/cross-package law resolver
```

The architectural invariant to use as the final review criterion is:

> **A proof may cross a compiler boundary only if its authority, dependencies, and lifetime are preserved. If a boundary cannot preserve them, the compiler must residualize or reject; it must never silently convert proof incompleteness into absence, `false`, `Nil`, an empty evidence environment, or an incomplete runtime recipe.**

That invariant unifies the remaining checker, evaluator, artifact, runtime-evidence, and `measure` work and gives the branch a clear path from current focused success to a defensible merge.
