---
id: PROOF-REFINEMENT-MEASURE.P2
kind: requirements-analysis
title: Open static-application, proof-evidence, dependency, and artifact stability
status: BLOCKED
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: codex/proof-refinement-measure-integration
baseline_commit: 0f2d2f7b8e204e1e103ca2d01dae550d11d95cc8
execution_start_commit: 18d418627feaa15200d9dc821ecfa8a6520b9b8a
depends_on:
  - P0 static iteration correctness for full law-table acceptance
  - P1 Universe authority before final P4 acceptance
feeds:
  - P3 law-table prototype and P10 acceptance
  - P4 production Measure acceptance
---

# P2 — Requirements analysis: open static-application, proof-evidence, dependency, and artifact stability

## 1. Executive summary

P2 should **not** redesign Telos static evaluation. The branch already contains
the correct architectural direction for open Type-returning static definitions:

```text
TypeData::StaticApplication
CanonicalCheckedStaticApplication
OperationalNode::StaticApplication
StaticApplicationKey
StaticSpecializationEnvironmentKey
StaticTrustedBranchContext
artifact/static type representations
```

The implementation problem is now one of **semantic closure and publication
correctness**.

P2 must prove that a symbolic application such as:

```telos
Product<K, R>
```

has one stable semantic identity and preserves that identity through:

```text
source checking
    ↓
generic signatures / where clauses
    ↓
type substitution
    ↓
static specialization
    ↓
proof refinement
    ↓
incremental dependency tracking
    ↓
canonical operational lowering
    ↓
artifact export
    ↓
artifact import
    ↓
source-denied consumer specialization
```

The branch must also establish that proof facts used while reducing an open
application do not become unconditional merely because the evaluator was able
to use them inside a branch.

The bounded P2 outcome is:

> Open Type-returning static applications are a stable compiler semantic form,
> not an inference artifact or syntax-only placeholder. They remain symbolic
> when insufficient facts exist, reduce when specialization supplies sufficient
> facts, invalidate when semantic dependencies change, and can be exported,
> imported, specialized, and executed without provider source.

This is the compiler capability needed by the Measure law-table prototype, but
P2 is deliberately package-independent. Production `Quantity` remains on
`ProductKind` / `QuotientKind` during this program.

---

# 2. Current branch architecture

## 2.1 Dedicated canonical type form already exists

The current branch contains:

```rust
TypeData::StaticApplication {
    definition: DeclarationId,
    arguments: Box<[TypeId]>,
    result_kind: KindId,
}
```

This is the correct representation.

Its documented contract is that an open application of a Type-returning static
definition is semantically distinct from ordinary nominal constructor
application.

P2 must preserve this distinction.

`TypeData::Applied` remains the representation for ordinary generic/static
constructor applications. P2 must not broaden `Applied` so that it also means
procedural Type-returning static evaluation.

---

## 2.2 Canonical checked applications already exist

The branch also contains:

```rust
pub struct CanonicalCheckedStaticApplication {
    pub id: StaticApplicationId,
    pub source_range: SourceRange,
    pub target: DeclarationId,
    pub signature: StaticDefinitionSignature,
    pub arguments: Box<[CanonicalStaticApplicationArgument]>,
}
```

with argument classes including:

```rust
KindedTerm
KindedExpression
Value
```

and canonical operational execution through:

```rust
OperationalNode::StaticApplication {
    application_ordinal,
    arguments,
}
```

P2 therefore does not need a new static-call representation.

The requirement is to prove that the checked application row remains the
authority for:

- target declaration;
- argument order;
- argument domain;
- static result domain;
- canonical operational application ordinal;
- specialization.

---

## 2.3 Type substitution already handles static applications

The current `TypeSubstitution` path has explicit support for:

```rust
TypeData::StaticApplication {
    definition,
    arguments,
    result_kind,
}
```

and recursively substitutes the arguments before re-interning the static
application with the same declaration and result kind.

That is the intended invariant:

```text
substitute(Product<K,R>, K := Mass, R := Acceleration)
    =
Product<Mass,Acceleration>
```

not:

```text
some newly inferred unrelated application
```

and not:

```text
Applied<Product, ...>
```

P2 must strengthen tests around this path and ensure later specialization
reduces the substituted application when enough facts are known.

---

# 3. Fundamental semantic identity

The canonical identity of an open Type-returning static application is:

```text
(
    static definition declaration identity,
    ordered semantic arguments,
    static result kind
)
```

At evaluator execution time, the memo/specialization identity additionally
contains the normalized specialization/proof environment required to
distinguish semantically different executions.

The identity must **not** depend on:

- source range;
- local expression ID;
- parser node identity;
- inference-variable allocation;
- TypeId allocation order across stores;
- diagnostic incident ID;
- source-file absolute path.

A source site may have a local `StaticApplicationId`, but that local ID is not
the durable identity of the type-level function itself.

---

# 4. P2 scope

P2 owns the following areas.

## 4.1 Open static type applications

Support symbolic applications of Type-returning static definitions in:

- generic return types;
- parameter annotations;
- local binding annotations;
- generic constraints;
- `where` constraints;
- class-side type/member lookup;
- associated projections reached from the result;
- imported declarations.

## 4.2 Specialization

An open application must be reducible after concrete substitutions become
available.

Example:

```text
Product<K,R>
    +
K := Mass
R := Acceleration
    ↓
Product<Mass,Acceleration>
    ↓
Force
```

The transition must preserve the original static-definition declaration
identity and must evaluate using the checked/canonical definition body.

## 4.3 Proof refinement

Branch facts such as:

```text
Equivalent<A,B>
Conforms<A,T<B>>
A <: B
```

may refine computation inside the branch where those propositions are known.

P2 owns the rules governing whether a residual/result may carry those facts
outside the immediate evaluation frame.

## 4.4 Dependency tracking

Static applications must be invalidated when semantic inputs used by their
evaluation change even if the changed value retains the same declared type.

## 4.5 Artifact portability

Open static definitions and symbolic applications must remain usable after the
provider source is removed.

P2 owns export/import fidelity for the static-application representation and
canonical static program only to the extent required for this source-denied
specialization contract.

---

# 5. Explicit non-goals

P2 must not include:

- P0 exact static-iteration index/value repair;
- Universe source cleanup except when needed to run P2 exit gates;
- Measure law-table package acceptance itself;
- production replacement of `ProductKind` / `QuotientKind`;
- production phantom `Quantity` representation;
- static-evaluation fuel increases;
- broad optimizer work;
- new general metaprogramming syntax;
- general dependent typing;
- a new proof solver;
- artifact format redesign unrelated to open static applications;
- workspace-wide testing.

P2 may expose bugs in these areas, but fixes should be moved to the owning
program phase unless they directly block P2's semantic contract.

---

# 6. Architectural guardrails

P2 must preserve the following contracts.

## 6.1 `StaticApplication` remains distinct from `Applied`

Do not solve a normalization problem by converting:

```rust
TypeData::StaticApplication
```

to:

```rust
TypeData::Applied
```

The former denotes procedural Type-returning static computation; the latter
denotes constructor application.

## 6.2 Open means symbolic, not missing

If the compiler sees:

```telos
Product<K,R>
```

and `K`/`R` are still open parameters, inability to choose a concrete branch is
not evidence that a law is absent.

Required behavior:

```text
insufficient facts
    → retain symbolic StaticApplication
```

not:

```text
insufficient facts
    → evaluate missing-law throw
```

Exact missing-law diagnostics belong only to a closed specialization for which
the resolver has sufficient facts.

## 6.3 Proof absence is not proof of negation

For open `Conforms<K, ProductLaw<R>>`, lack of a currently selected witness
must not be interpreted as `false` unless the semantic context proves that the
query is closed and authoritative.

## 6.4 No syntax-authorized execution

A static operation or call is executable only if semantic checking authorized
it.

P2 must not add evaluator logic of the form:

```text
"this syntax looks like a known operation, so execute it"
```

The evaluator consumes checked semantic authority.

## 6.5 No inference-local publication

Inference variables, local rigid IDs, source-local expression IDs, or
ephemeral checker state must not escape into:

- canonical `TypeData`;
- exported metadata;
- artifact identity;
- imported signatures;
- incremental dependency keys.

## 6.6 Production Measure semantics stay unchanged

P2 must not change production `Quantity` arithmetic simply to prove the new
resolver architecture.

---

# 7. Critical soundness issue: condition-evidence escape

The current static evaluator contains:

```rust
const CONDITION_EVIDENCE_ESCAPE_CHECKED: bool = true;
```

while its nearby comment says condition witnesses remain gated until their
dependencies are attached to residual results and validated at publication
boundaries.

The branch also contains a `StaticTrustedBranchContext` capable of carrying:

```text
type bindings
Equal(...)
Subtype(...)
Conforms(...)
```

with residual/static specialization state.

This is a central P2 requirement.

P2 must **resolve the semantic status**, not merely the comment.

There are only two acceptable outcomes.

## Outcome A — escape is proven sound

Keep condition-evidence escape enabled only if tests prove:

1. a proof-dependent residual records every proposition required for its later
   specialization;
2. those propositions are substituted when generic parameters specialize;
3. conflicting later specialization invalidates or blocks the trusted context;
4. branch-local evidence is not published as unconditional global conformance;
5. a result cannot be reused under a caller lacking the required proof;
6. memoization keys distinguish executions whose proof environments differ;
7. source and canonical evaluation agree;
8. artifact export/import does not erase the proof dependency required for
   source-denied specialization.

If these conditions are satisfied, remove or update the stale "gated" comment
and document the invariant explicitly.

## Outcome B — escape is not yet proven sound

Fail closed.

Condition witnesses must remain usable within the immediate checked branch,
but proof-dependent results must not escape that branch as reusable
unconditional values/types.

Do not preserve `true` merely because current happy-path tests pass.

---

# 8. Existing proof infrastructure that P2 should reuse

The current branch already has:

```rust
CanonicalStaticProofFact::Equal
CanonicalStaticProofFact::Subtype
CanonicalStaticProofFact::Conforms
```

and:

```rust
StaticTrustedBranchContext
StaticApplicationEnvironmentKey
StaticSpecializationEnvironmentKey
```

with normalization/substitution support.

That is enough architecture for P2.

Do not introduce a parallel proof-environment type unless a concrete missing
invariant requires it.

The work should focus on:

- where the context is captured;
- how it enters residual identity;
- how it is substituted;
- where it is validated;
- when it is discarded;
- whether it survives only as evaluator-local trusted provenance or is
  accidentally converted into global proof authority.

---

# 9. P2.T0 — freeze the baseline invariants

Before changing implementation, encode the following invariants in comments or
tests at the owning layer.

### I1 — declaration identity

```text
StaticApplication.definition
```

does not change across substitution or specialization.

### I2 — argument order

Arguments remain aligned with the checked static-definition parameter order.

### I3 — result kind

A Type-returning resolver retains its declared result kind through semantic
store, artifact export/import, and specialization.

### I4 — open preservation

Unresolved open applications remain symbolic rather than failing as missing
laws.

### I5 — exact reduction

Closed applications reduce when the checked body proves a result.

### I6 — proof-scoped refinement

Branch-local proof facts may refine a branch but cannot become unconditional
authority.

### I7 — dependency completeness

Changing a static input used by an application invalidates the application
even when the input's declared type is unchanged.

### I8 — source independence

Imported canonical static definitions can specialize without provider source.

Gate T0 with existing focused tests only; no implementation change is required
if the invariants are already represented correctly.

---

# 10. P2.T1 — harden canonical `StaticApplication` type identity

## Requirement

Verify every semantic type traversal that recursively handles type structure
has an explicit and correct `StaticApplication` case where necessary.

High-risk operations include:

- substitution;
- type formatting;
- type equality/interning;
- structural fingerprinting;
- allocation-shift-stable fingerprinting;
- metadata/type-store export;
- metadata/type-store import;
- scoped type conversion;
- generic signature freezing/thawing;
- canonical root registration.

Do not add cases blindly. For each traversal, determine whether
`StaticApplication` should:

```text
recurse
preserve
normalize
reject
```

according to that traversal's contract.

## Required direct regression

Add or strengthen one low-level semantic test:

```text
open_static_application_substitution_preserves_definition_and_result_kind
```

Conceptually:

```telos
type Pick<A: Type, B: Type>: Type { ... }
```

Create/open:

```text
Pick<K,R>
```

Substitute:

```text
K := Int
R := String
```

Assert:

```text
form = StaticApplication
definition unchanged
arguments = [Int,String]
result kind unchanged
```

Do not require evaluation in this low-level test. Evaluation belongs to T2.

---

# 11. P2.T2 — open-to-exact specialization

## Requirement

A concrete specialization of an open application must feed into the existing
static-definition evaluator and reduce through the checked/canonical body.

Expected progression:

```text
StaticApplication(Product, [K,R])
        │
        │ substitution
        v
StaticApplication(Product, [Mass,Acceleration])
        │
        │ exact static evaluation
        v
Force
```

The evaluator may memoize the exact specialization, but the memo key must use
semantic identity, not source-site identity.

## Required behaviors

### Concrete branch selection

A closed `Equivalent`/`Conforms` predicate chooses the semantically correct
branch.

### Associated projection normalization

If the selected branch returns:

```telos
<A as ProductLaw<B>>::Output
```

the projection reduces only with valid conformance evidence.

### Class-side lookup

For a result such as:

```telos
Product<K,R>.canonical
```

the compiler preserves assumed class-side conformance while open and resolves
the correct class-side member after specialization.

### Missing exact law

A fully closed unsupported product may fail with the resolver's intended
missing-law path.

An open generic application may not.

---

# 12. P2.T2 focused tests

Reuse the current proof-refinement tests before adding new coverage.

Relevant existing tests include:

```text
generic_static_type_application_preserves_signature_and_assumed_class_side_evidence
concrete_static_type_application_reads_checked_constant_in_binding_annotation
concrete_static_type_application_reads_imported_constant
concrete_static_type_application_specializes_tuple_iteration
projection_in_proven_conformance_branch_checks_and_reduces
projection_without_evidence_does_not_normalize
closed_false_equivalence_selects_the_next_branch
```

The preferred inner command is:

```bash
RUSTFLAGS='' cargo test \
  -p telos-semantic \
  --test semantic \
  static_type_application \
  -j 2 \
  -- --test-threads=2 --nocapture
```

Run a more specific test name while debugging one failure.

Do not precede this with `cargo check` unless Rust compilation itself is
currently broken.

---

# 13. P2.T3 — distinguish symbolic result from failure

P2 needs explicit negative coverage for the difference between:

```text
open unresolved
```

and:

```text
closed unsupported
```

## Required regression

Add one test if equivalent coverage is not already present:

```text
open_static_application_does_not_publish_missing_law
```

Example shape:

```telos
trait Law<Rhs: Type> { type Output }

type Resolve<A: Type, B: Type>: Type {
  if Conforms<A, Law<B>> {
    return <A as Law<B>>::Output
  }
  throw Error.new("missing")
}

generic<A: Type, B: Type>() -> Resolve<A,B> ...
```

The generic signature must form successfully.

Then separately instantiate an exact unsupported pair and require the intended
closed failure.

This test protects the open-world semantics required by third-party laws.

---

# 14. P2.T4 — proof refinement and escape soundness

This task is the main semantic audit within P2.

## 14.1 Branch-local evidence

Existing tests must remain authoritative:

```text
open_branch_proof_refinement_typechecks_without_closed_specialization
branch_local_proof_refinement_escape_is_rejected_at_join
consumed_branch_proof_does_not_taint_a_later_independent_result
open_runtime_proof_branch_does_not_publish_runtime_evidence
static_while_loop_proof_condition_scope
```

These cover different failure modes and must not be collapsed into one broad
"proof refinement works" test.

## 14.2 Trusted context identity

If a residual depends on:

```text
Conforms<A, Trait<B>>
```

then a memoized/static residual created under that proof cannot be reused under
an environment lacking it.

Required invariant:

```text
application arguments equal
but proof environments differ
    ⇒ not automatically the same reusable result
```

The evaluator may normalize proof environments so semantically equivalent
proof sets share a key, but it may not drop the distinction.

## 14.3 Substitution of trusted facts

When:

```text
A := Int
B := String
```

a stored proof:

```text
Conforms<A, ProductLaw<B>>
```

must become:

```text
Conforms<Int, ProductLaw<String>>
```

The branch already has low-level tests around substitution/composition of
canonical proof facts. Preserve and extend those rather than duplicating the
logic in higher layers.

## 14.4 Conflicting specialization

If branch refinement states:

```text
A == X
```

and a later specialization supplies an incompatible binding, the trusted
context becomes inapplicable.

It must not force the old branch result.

Add a focused regression if this exact contradiction is not covered.

---

# 15. P2.T5 — result publication boundary

P2 must identify the exact boundary at which an evaluator result becomes
reusable semantic authority.

Potential result classes include:

```text
Reduced value
Reduced kinded type
Symbolic residual
Memoized static application result
Published static constant
Published type alias/application
Artifact static definition result
```

For each class, determine:

1. Can it depend on branch-local proofs?
2. If yes, where are those dependencies stored?
3. How are they validated before reuse?
4. Are they included in memo identity?
5. Can they cross an artifact boundary?
6. Can they become part of a public declaration signature?

P2 does not need a new generalized dependency framework if the existing trusted
context already answers these questions.

But the answers must be explicit and regression-tested.

---

# 16. P2.T6 — incremental dependency closure

The current branch already has:

```text
exported_const_value_change_invalidates_importer
static_type_application_refreshes_when_same_typed_constant_changes
```

The latter is essential.

It proves that:

```telos
const choose: Bool = true
```

changing to:

```telos
const choose: Bool = false
```

invalidates:

```telos
type Pick<T: Type>: Type { ... }
```

even though `choose` remains type `Bool`.

P2 must preserve cold/incremental equivalence.

## Required dependency categories

P2 should verify at least:

### D1 — direct local constant read

A static application reads a module constant.

### D2 — imported constant read

A static application reads a constant from another module.

### D3 — nested static definition

`Outer<T>` invokes `Inner<T>` and a dependency of `Inner` changes.

### D4 — proof/conformance input

A selected conformance or associated output changes or disappears.

### D5 — static-definition body change

The resolver implementation changes while its declaration signature remains
the same.

### D6 — artifact-imported static definition

A consumer sees a changed provider artifact and does not reuse the previous
specialization merely because the public surface spelling is unchanged.

Not all six require new tests if existing dependency fingerprints already
cover the path. Add a regression only where the branch currently lacks direct
evidence.

---

# 17. P2.T6 minimal test strategy

Do not create a large matrix first.

Start with the existing incremental tests:

```bash
RUSTFLAGS='' cargo test \
  -p telos-semantic \
  --test semantic \
  static_type_application_refreshes_when_same_typed_constant_changes \
  -j 2 \
  -- --test-threads=2 --nocapture
```

and:

```bash
RUSTFLAGS='' cargo test \
  -p telos-semantic \
  --test semantic \
  exported_const_value_change_invalidates_importer \
  -j 2 \
  -- --test-threads=2 --nocapture
```

If test placement/filter naming requires the actual incremental test target
rather than `--test semantic`, use the repository's owning integration target;
do not replace the focused test with a workspace-wide run.

After those pass, add only the smallest missing transitive case.

The highest-value missing regression is likely:

```text
imported static definition body/constant change
    → consumer StaticApplication re-specializes
    → cold and incremental diagnostics/result agree
```

---

# 18. P2.T7 — artifact representation fidelity

The branch already represents symbolic static applications in durable type
metadata/artifact structures.

P2 must prove round-trip fidelity for:

```text
definition identity
argument order
argument type identities
result kind
```

## Required invariant

For an exported generic signature containing:

```telos
Product<K,R>
```

the imported signature must still denote the same static application.

It must not import as:

```text
Unknown
Applied
nominal Product
erased Type
```

## Direct artifact regression

Add one focused round-trip assertion if the existing source-denied test does
not inspect the imported generic signature closely enough.

Suggested shape:

```text
provider exports generic callable:
    result -> Product<K,R>

export provider artifact
remove provider source
load/import artifact
inspect imported result type
assert StaticApplication(
    definition = provider Product,
    arguments = [K,R],
    result kind = Type
)
```

Then specialize that signature in a consumer.

This combines representation fidelity with real semantic use.

---

# 19. P2.T8 — canonical static program fidelity

Artifact publication of an open static resolver must retain the canonical
program required to execute it later.

For a resolver:

```telos
type Product<A: Type, B: Type>: Type {
  if Conforms<A, ProductLaw<B>> {
    return <A as ProductLaw<B>>::Output
  }
  throw Error.new("MissingProductLaw")
}
```

the provider artifact must retain:

- two parameter domains;
- static result domain `Type`;
- proof predicate for `Conforms`;
- associated projection semantics;
- canonical branch structure;
- dependency identities;
- operational/static application rows required by nested calls.

Do not serialize source AST as a substitute for canonical semantic authority.

---

# 20. P2.T9 — source-denied provider acceptance

The current branch already has the strongest P2 end-to-end test:

```text
open_proof_resolver_specializes_from_source_denied_provider_artifact
```

It:

1. builds a provider containing an open resolver;
2. inspects the provider artifact;
3. verifies the canonical program retains a proof predicate;
4. removes provider source;
5. compiles a consumer using the provider artifact;
6. specializes `Product<Int,String>`;
7. verifies the result type is `Bool`;
8. removes consumer source;
9. loads the source-free package chain;
10. runs it and checks `true`.

This should be the **P2 exit gate**, not the inner-loop test.

Run:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  open_proof_resolver_specializes_from_source_denied_provider_artifact \
  -j 2 \
  -- --test-threads=1 --nocapture
```

Do not repeatedly pay for this test while a semantic-layer discriminator is
still failing.

---

# 21. P2.T10 — imported class-side lookup

The Measure prototype requires use of forms conceptually equivalent to:

```telos
Product<K,R>.canonical
```

after `Product<K,R>` is retained symbolically in a generic signature.

P2 must prove:

1. the symbolic receiver is a valid Type-valued static application;
2. the checker can use assumed class-side conformance evidence while generic;
3. specialization substitutes the receiver;
4. the computed result reduces;
5. the class-side member lookup remains the checked target;
6. source-denied import does not degrade the lookup to name-based dynamic
   resolution.

The existing test:

```text
generic_static_type_application_preserves_signature_and_assumed_class_side_evidence
```

is the primary semantic-layer gate.

P3 will exercise the real canonical/phantom package forms.

---

# 22. P2.T11 — diagnostic authority

P2 must preserve clear diagnostic distinctions.

## Open unresolved

No missing-law diagnostic merely because parameters are open.

## Closed unsupported

The exact application may produce the resolver's intended static raise or
constraint failure.

## Missing evidence

A projection without proof must remain unresolved/blocked according to the
existing projection semantics, not normalize speculatively.

## Artifact corruption or missing body

If an imported static definition lacks required canonical authority, fail with
an artifact/static-definition error rather than silently attempting source
fallback in source-denied mode.

## Dynamic runtime boundary

An open Type-returning static resolver must not become a runtime reflection
operation simply because it cannot yet reduce.

---

# 23. P2.T12 — source/canonical parity

Where an exact static application can be executed both from checked source and
from the canonical program, require:

```text
result(source checked body)
    =
result(canonical program)
```

including:

- reduced type/value;
- static failure class;
- proof requirement;
- specialization behavior.

P0 establishes this for exact loop mechanics.

P2 establishes it for open-to-exact application specialization.

Do not allow the source evaluator to use semantic facts that the canonical
program cannot represent.

---

# 24. Representation and artifact audit matrix

Before declaring P2 complete, audit these representation crossings.

| Boundary | Required property |
|---|---|
| parser/type resolver → semantic store | open static application is recognized |
| semantic store → substitution | declaration and result kind preserved |
| substitution → evaluator | exact arguments available |
| evaluator → residual | required proof environment retained |
| residual → re-specialization | proof/type substitutions applied |
| evaluator → memo | semantic proof environment included where required |
| store → metadata/artifact | stable declaration + arguments + kind exported |
| artifact → store | exact form reconstructed |
| imported signature → consumer | same symbolic application visible |
| imported canonical body → specialization | no provider source required |

Any boundary that drops one of those properties is a P2 blocker.

---

# 25. Fast verification policy

P2 should follow the repository-wide bounded verification policy.

Set once:

```bash
export RUSTFLAGS=''
export RUST_TEST_THREADS=2
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
```

Use:

```bash
-j 2
```

for Cargo.

Heavy artifact tests:

```bash
--test-threads=1
```

Do not use:

```bash
cargo clean
cargo check --workspace
cargo test --workspace
cargo test --all
```

during P2.

---

# 26. When `cargo check` is justified

A focused behavioral test is preferred because it compiles the relevant crate
and validates behavior.

Use `cargo check` only after a cross-crate representation/schema edit that
temporarily makes the test target expensive or impossible to compile.

For example, after changing durable `StaticApplication` metadata:

```bash
RUSTFLAGS='' cargo check \
  -p telos-type-meta \
  -p telos-compiler-artifact \
  -p telos-semantic \
  --tests \
  -j 2
```

Run this once after the schema/representation edit.

Once compilation is restored, return to exact tests.

---

# 27. Recommended implementation/test cadence

## Inner loop A — semantic application identity

Run one of:

```text
generic_static_type_application_preserves_signature_and_assumed_class_side_evidence
concrete_static_type_application_reads_checked_constant_in_binding_annotation
concrete_static_type_application_reads_imported_constant
concrete_static_type_application_specializes_tuple_iteration
```

## Inner loop B — proof escape

Run one exact proof regression:

```text
branch_local_proof_refinement_escape_is_rejected_at_join
consumed_branch_proof_does_not_taint_a_later_independent_result
open_runtime_proof_branch_does_not_publish_runtime_evidence
```

## Inner loop C — invalidation

Run:

```text
static_type_application_refreshes_when_same_typed_constant_changes
```

## Milestone gate

Run the `static_type_application` focused group and relevant proof group.

## Exit gate

Run:

```text
open_proof_resolver_specializes_from_source_denied_provider_artifact
```

once.

---

# 28. Proposed P2 task ordering

The implementation should proceed in this order.

```text
T0  Freeze semantic invariants
 │
 v
T1  StaticApplication identity/traversal audit
 │
 v
T2  Open-to-exact specialization
 │
 ├──────────────┐
 v              v
T3 open/closed  T4 proof escape soundness
distinction      │
 │               v
 │              T5 publication boundary
 └──────┬────────┘
        v
T6 dependency/invalidation
        │
        v
T7 artifact type round-trip
        │
        v
T8 canonical program fidelity
        │
        v
T9 source-denied provider acceptance
        │
        v
T10/T11/T12 integration assertions
```

T4/T5 may be implemented in parallel with T2/T3 if they touch separate files,
but they must converge before artifact acceptance.

---

# 29. Detailed completion gates

## Gate G1 — semantic form stability

Pass when:

- `StaticApplication` remains distinct from `Applied`;
- substitution preserves definition, ordered arguments, and result kind;
- open generic signatures retain the symbolic form;
- no inference-local identity escapes.

## Gate G2 — specialization

Pass when:

- open application remains symbolic;
- exact specialization reduces;
- associated output projection reduces with proof;
- class-side lookup works under generic assumed evidence.

## Gate G3 — proof soundness

Pass when:

- branch-local evidence does not escape unconditionally;
- trusted context is included where required for reusable residual identity;
- proof facts substitute correctly;
- conflicting specialization does not reuse an invalid branch result;
- the status of `CONDITION_EVIDENCE_ESCAPE_CHECKED` is explicitly justified.

## Gate G4 — incremental correctness

Pass when:

- same-typed static constant changes invalidate the result;
- imported static inputs invalidate the consumer;
- incremental result/diagnostics equal cold analysis.

## Gate G5 — artifact fidelity

Pass when:

- static application form round-trips;
- canonical resolver body round-trips;
- proof predicate survives export/import;
- consumer specializes without provider source.

## Gate G6 — P2 acceptance

Pass when:

```text
open_proof_resolver_specializes_from_source_denied_provider_artifact
```

passes on the final P2 commit.

---

# 30. Risks and required responses

## Risk R1 — over-normalizing an open application

Symptom:

```text
Product<K,R>
```

attempts evaluation and reaches missing-law throw.

Response:

- preserve symbolic application;
- distinguish incomplete evidence from closed false evidence.

## Risk R2 — proof context omitted from memo identity

Symptom:

a result obtained under `Conforms<A,T>` is reused where that proof is absent.

Response:

- attach trusted context to residual/application environment identity;
- add differing-proof-environment regression.

## Risk R3 — proof context becomes global conformance

Symptom:

branch-local witness appears in general conformance lookup after the branch.

Response:

- keep trusted proof context evaluator-local/residual-scoped;
- reject publication at join.

## Risk R4 — result kind lost during artifact round-trip

Symptom:

imported `StaticApplication` degrades to an unconstrained Type form.

Response:

- preserve kind in artifact type entry/root;
- assert exact imported kind.

## Risk R5 — TypeId allocation leakage

Symptom:

cold/imported analysis differs only because type allocation order changed.

Response:

- use stable declaration/type metadata identity and structural fingerprints;
- add allocation-shift regression only at the owning layer.

## Risk R6 — incomplete dependency fingerprints

Symptom:

same public type, changed constant/body, stale static application reused.

Response:

- include the semantic input/static definition dependency in the application
  product/fingerprint;
- compare incremental and cold analysis.

## Risk R7 — source fallback hides artifact defect

Symptom:

consumer succeeds while provider source remains available but fails after
source removal.

Response:

- P2 exit gate must physically remove provider source before consumer
  compilation.

---

# 31. Files likely involved

Likely implementation surfaces include:

```text
telos-semantic/src/types/store.rs
telos-semantic/src/types/substitution.rs
telos-semantic/src/static_definition.rs
telos-semantic/src/static_eval/application.rs
telos-semantic/src/static_eval/machine.rs
telos-semantic/src/checker/expression.rs
telos-semantic/src/checker/context.rs
telos-semantic/src/artifact/...
telos-semantic/src/metadata/...
telos-type-meta/src/type_node.rs
telos-compiler-artifact/src/semantic/type_store.rs
```

Tests:

```text
telos-semantic/tests/semantic/integration/proof_refinement.rs
telos-semantic/tests/semantic/incremental/static_artifacts.rs
telos-core/tests/core/modules/static_callable_artifact.rs
```

This is an ownership map, not a requirement to modify every file.

Prefer the smallest patch that restores the semantic invariant.

---

# 32. Required tests versus optional tests

## Mandatory existing semantic tests

Keep green:

```text
projection_in_proven_conformance_branch_checks_and_reduces
projection_without_evidence_does_not_normalize
closed_false_equivalence_selects_the_next_branch
generic_static_type_application_preserves_signature_and_assumed_class_side_evidence
concrete_static_type_application_reads_checked_constant_in_binding_annotation
concrete_static_type_application_reads_imported_constant
concrete_static_type_application_specializes_tuple_iteration
open_branch_proof_refinement_typechecks_without_closed_specialization
branch_local_proof_refinement_escape_is_rejected_at_join
consumed_branch_proof_does_not_taint_a_later_independent_result
open_runtime_proof_branch_does_not_publish_runtime_evidence
```

## Mandatory incremental tests

```text
exported_const_value_change_invalidates_importer
static_type_application_refreshes_when_same_typed_constant_changes
```

## Mandatory artifact exit test

```text
open_proof_resolver_specializes_from_source_denied_provider_artifact
```

## New tests only if not already covered

At most these focused additions should be needed:

```text
open_static_application_substitution_preserves_definition_and_result_kind
open_static_application_does_not_publish_missing_law
imported_static_application_round_trips_generic_signature
proof_dependent_residual_is_not_reused_without_required_context
```

Avoid growing P2 into a large test-matrix project.

---

# 33. P2 acceptance criteria

P2 is complete only when all of the following are true.

## Representation

- [ ] `TypeData::StaticApplication` remains the canonical semantic form.
- [ ] It is not replaced with or encoded as `TypeData::Applied`.
- [ ] Declaration identity is stable through substitution.
- [ ] Argument order is stable.
- [ ] Result kind is stable.
- [ ] Formatting/fingerprinting/export/import paths handle it consistently.

## Open semantics

- [ ] Open applications remain symbolic.
- [ ] Open absence of witness is not treated as negative proof.
- [ ] Exact closed applications reduce when supported.
- [ ] Exact unsupported applications fail through the intended resolver path.

## Specialization

- [ ] Substitution produces the expected specialized static application.
- [ ] Exact specialization invokes the checked/canonical static definition.
- [ ] Associated projections normalize only with valid evidence.
- [ ] Generic class-side lookup preserves assumed evidence and specializes.

## Proof soundness

- [ ] Branch-local proof facts do not become unconditional.
- [ ] Consumed proof does not contaminate later independent computation.
- [ ] Runtime/open proof branches do not publish runtime evidence as static fact.
- [ ] Trusted proof context substitutes correctly.
- [ ] Conflicting later specialization cannot reuse invalid proof-dependent
      results.
- [ ] `CONDITION_EVIDENCE_ESCAPE_CHECKED` has a justified final state and
      accurate documentation.

## Dependencies

- [ ] Same-typed static constant changes invalidate applications.
- [ ] Imported semantic input changes invalidate consumers.
- [ ] Incremental and cold analysis agree.
- [ ] Nested/static definition dependencies are not lost.

## Artifact/source independence

- [ ] Open static definition canonical program is exported.
- [ ] Symbolic static application representation is exportable/importable.
- [ ] Proof predicates needed by specialization survive artifact publication.
- [ ] Consumer specializes provider resolver after provider source deletion.
- [ ] Source-free package loads and executes.

## Scope discipline

- [ ] No static-evaluation budget increase.
- [ ] No production Measure law architecture migration.
- [ ] No workspace-wide tests required for completion.
- [ ] No Universe artifact refresh performed by P2.
- [ ] No syntax-authorized evaluator bypass introduced.

---

# 34. Required completion evidence

The final P2 completion record should include:

```text
branch
commit SHA
changed files
semantic focused tests
incremental focused tests
artifact exit test
condition-evidence escape decision
new tests added
known deferred issues
```

It must record the result of the focused semantic group, for example:

```bash
RUSTFLAGS='' cargo test \
  -p telos-semantic \
  --test semantic \
  static_type_application \
  -j 2 \
  -- --test-threads=2 --nocapture
```

The proof-scope tests actually touched by the implementation.

The incremental tests.

And the final source-denied gate:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  open_proof_resolver_specializes_from_source_denied_provider_artifact \
  -j 2 \
  -- --test-threads=1 --nocapture
```

---

# 35. Definition of done

P2 is done when the compiler can make this statement truthfully:

> `Product<K,R>` is a first-class symbolic static type computation. It retains
> the identity of `Product`, the ordered semantic identities of `K` and `R`,
> and its result kind while generic. When `K` and `R` become concrete, the same
> application specializes through the checked canonical resolver. Any proof
> facts used for that reduction remain scoped dependencies rather than global
> facts. Any static constants, definitions, or conformances used by the
> computation participate in invalidation. The resolver can be exported,
> imported, specialized, and executed after its source has been removed.

Once that contract is established, P3 can treat the compiler facility as
stable infrastructure and focus exclusively on the real Measure law-table
package, canonical/phantom representations, and P10 extension acceptance.
