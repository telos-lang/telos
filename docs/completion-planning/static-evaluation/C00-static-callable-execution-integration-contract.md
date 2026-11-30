# C00 — Static Callable Execution Integration Contract

**Repository:** `telos-lang/telos`  
**Baseline:** `d70b637c841a82deff47f92c19f16b25e8ba805b`  
**Document type:** implementation integration contract  
**Status:** proposed first implementation-plan artifact  
**Primary implementation scope:** P2 phase 7, static callable execution, artifact publication, incremental invalidation, and `packages/measure` execution proof  
**Normative authorities:** TDR-0100, `docs/spec/lang/typing/static-evaluation.md`, `docs/spec/lang/objects/source-declarations.md`, `docs/spec/compiler/telosc.md`
**Implementation-plan authority:** `docs/implementation-spec/type-system-and-callables/plans/P2-static-data-and-const.md`

---

## 1. Purpose

This artifact freezes the cross-subsystem integration contracts required before the remaining static-callable implementation work is split into parallel work packages.

It is deliberately not a second language specification and not a replacement for the existing P2 implementation plan. Its purpose is to eliminate implementation ambiguity at the boundaries between:

- source declaration modeling;
- semantic checking and call resolution;
- generic specialization and proof transport;
- canonical static IR;
- static eligibility analysis;
- the static evaluator;
- `const native` authorization and shared kernels;
- compiler artifact publication and loading;
- semantic-body hashing and incremental invalidation;
- source-free downstream static execution;
- `packages/measure` acceptance and execution proof.

The principal architectural law of this plan is:

> **Static execution consumes canonical semantic authority; it does not rediscover semantics from syntax.**

The second principal law is:

> **Source/API visibility and artifact execution reachability are distinct concepts.**

The third principal law is:

> **Source-built and artifact-loaded static callable execution must converge on the same canonical executable representation and evaluator.**

These laws are required to make the remaining work parallelizable without producing incompatible subsystem-local designs.

---

## 2. Problem statement

The repository already contains substantial foundations for static values, static definitions, semantic evidence, exact dispatch, artifact semantic products, and static evaluation. The remaining work is not simply “add `const fn` execution.” The unfinished area crosses several compiler boundaries that currently carry partially overlapping representations.

The implementation must simultaneously guarantee:

1. exact semantic call resolution;
2. sound generic and conditional evidence transport;
3. deterministic static eligibility;
4. one canonical static executable representation;
5. correct source/runtime agreement for `const native`;
6. source-independent downstream execution from `.telosc`;
7. exact incremental invalidation;
8. compatibility with recursive callable graphs;
9. package-boundary `const` enforcement;
10. enough static expressiveness to compile and evaluate the `measure` package catalog.

If these decisions are made independently inside S01, S02, S03, S05, S06, A01, and A02, the system is likely to produce duplicate semantic authority, incompatible hashes, or a source-only implementation that cannot execute dependency code from artifacts.

C00 therefore precedes implementation convergence.

---

## 3. Baseline repository facts

This contract is based on the repository state at:

```text
d70b637c841a82deff47f92c19f16b25e8ba805b
```

Relevant recent commits include:

```text
d70b637c  docs: record implementation progress and handoffs
13030232  fix(measure): align package with static const behavior
4140d66d  feat(types): advance static values and associated data
```

### 3.1 Existing normative `const` model

TDR-0100 and `docs/spec/lang/typing/static-evaluation.md` already establish:

- static eligibility is a body property;
- ordinary eligible callables may be inferred within one package;
- a static call crossing a package boundary requires declared `const`;
- declared `const` bodies must be checked at the definition;
- `const` does not change ordinary runtime call behavior;
- `const native` is the only compile-time native execution mechanism;
- static/runtime results must agree;
- static calls require exact resolution;
- non-escaping closure literals may execute statically;
- `throw` is an allowed static path and produces `StaticRaise`;
- value-returning unresolved type-position calls may residualize opaquely;
- calls returning `Type` in type position must reduce fully;
- static memoization and budget behavior must be deterministic.

### 3.2 Existing parser/AST mismatch

`ParsedModifiers` already contains:

```rust
is_const: bool
const_range: Option<SourceRange>
```

`FunctionDef` also carries `is_const` and `const_range`.

However, general member declarations such as `MethodDef`, getters, setters, and index methods do not yet consistently carry the `const` declaration contract.

This means declaration parsing recognizes the concept, but the common callable/member semantic model is not yet complete.

### 3.3 Existing canonical static program

`telos-semantic/src/static_definition.rs` already defines `CanonicalStaticProgram`.

Its current owner is a `StaticBodyId`, and `StaticBodyId` is declaration-based:

```rust
pub struct StaticBodyId(pub DeclarationId);
```

That identity is natural for static definitions but is not sufficient as the unique canonical owner for arbitrary ordinary callables such as multiple methods on one declaration.

### 3.4 Existing canonical semantic call products

`ExpressionAnalysis` already carries proof-bearing call information, including:

```rust
callable: Option<CallableId>
call_specialization: Option<CallSpecialization>
conditional_dispatch: Option<ConditionalDispatchSelection>
conditional_capability: Option<ConditionalSelectedCallCapability>
trait_dispatch: Option<TraitDispatchSite>
```

`CallSpecialization` already carries:

```rust
pub callable: CallableId
pub bindings: Box<[(TypeParameterId, StaticArgument)]>
pub conformances: Box<[GenericCallConformanceBinding]>
```

The static pipeline must consume these products rather than construct an independent call-resolution system.

### 3.5 Existing static evaluator specialization model

`StaticSpecializationEnvironmentKey` already stores normalized:

- static argument bindings;
- type bindings;
- proof constraints.

This provides a basis for canonical evaluator specialization, residual specialization, and memoization.

### 3.6 Existing operational lowering is not yet semantically authoritative for calls

Current operational lowering still maps source binary operator spellings directly into `StaticBinaryOp` variants.

That is not valid as the general callable model because source spelling does not prove which callable was semantically selected.

For example, an overloaded `+` must execute the selected overloaded callable if it is static-eligible. It must not become `IntAdd` merely because the token is `+`.

### 3.7 Existing conditional applicability has more states than current dispatch propagation

Conditional implementation applicability distinguishes outcomes including:

- `Applicable`;
- `NotApplicable`;
- `Unknown`;
- `Blocked`;
- `Dynamic`;
- `Cancelled`;
- `BudgetExceeded`;
- `InternalFailure`.

Some current call paths discard non-`Applicable` results as if they were simple candidate absence.

That is unsound for exact static execution.

### 3.8 Existing artifact specification publishes static bodies incompletely for transitive foreign execution

The current intended model separates:

- public declared `const` bodies;
- package-internal inferred-static bodies.

The package-internal lane is described as loadable only within the same project/package.

That is insufficient if a public cross-package `const` callable transitively executes an undeclared/private eligible helper and the provider source is unavailable.

### 3.9 Existing artifact infrastructure already has stable callable identities

`StableCallableRef` exists and carries stable callable identity including owner, dispatch side, and selector.

This should be reused for portable callable-static body identity.

### 3.10 Existing CI is workspace-oriented

`.github/workflows/ci.yml` runs workspace build/test gates using the pinned nightly toolchain.

There is no root `scripts/test.sh` contract to rely on.

`.github/workflows/artifact-source-denial-focused.yml` already provides precedent for fresh-process source-denied artifact tests and should inform the final `measure` execution proof.

---

## 4. Scope

C00 freezes the implementation contracts required by the following work packages.

### Foundation

- F01 — foreign detached-method references;
- F02 — final unresolved-name soundness;
- F03 — conditional dispatch terminal soundness;
- F04 — import/evidence/runtime regression closure;
- F05 — Archon-based `measure` harness and CI integration.

### Static callable execution

- S01 — `const` declaration model;
- S02 — canonical checked-call authority;
- S03 — general canonical static IR and lowering;
- S04 — eligibility analysis and static call graph;
- S05 — `const native` registry and shared kernels;
- S06 — call frames, memoization, and budgets;
- S07 — structured execution, closures, raise, control;
- S08 — residual static calls in type positions.

### Artifact and incremental

- A01 — portable static callable bodies;
- A02 — semantic body hashes, execution hashes, and static-use invalidation.

### `measure`

- M01 — static `Rational`;
- M02 — static `Dimension`;
- M03 — static unit-expression and unit construction;
- M04 — static standard catalog migration;
- M05 — static `Quantity` / `Point` algebra.

### Verification

- V01 — source-free, incremental, GC, cold/warm, and static/runtime agreement proof;
- L01 — numeric suffix literal lowering after semantic execution is proven.

---

## 5. Non-goals

C00 does not define:

- numeric suffix syntax;
- compiler-managed unit registries;
- domain-specific measure semantics in the compiler;
- final performance micro-optimizations;
- exact private helper names;
- specific collection types where semantics are unaffected;
- a replacement for the existing static type-level function model;
- a second static evaluator;
- a second independent generic evidence representation;
- a second call-resolution engine;
- a VM-based implementation of compile-time execution.

C00 also does not require rewriting the entire existing static-definition subsystem before general callable execution can land.

The required direction is convergence, not wholesale replacement.

---

# 6. Contract C-01 — declaration contract and static eligibility are distinct

## 6.1 Required semantic distinction

A callable has two independent properties:

### Declaration contract

```text
RuntimeOrdinary
DeclaredConst
```

### Static eligibility state

```text
NotQueried
Eligible(program)
Blocked(blocking_site)
```

These must not be collapsed into a single semantic Boolean.

The source-level `is_const` flag records the declaration contract only.

The semantic pipeline must be able to represent:

| Declaration | Eligibility | Meaning |
|---|---|---|
| ordinary | not queried | runtime callable, static status unknown |
| ordinary | eligible | inferred static callable usable within package |
| ordinary | blocked | runtime-only for static purposes |
| declared `const` | eligible | valid static contract |
| declared `const` | blocked | definition error |

## 6.2 Required behavior

A declared `const` callable:

1. requests static eligibility eagerly;
2. fails its definition with `const.body-not-static` if blocked;
3. is the only ordinary callable eligible for foreign-package static entry;
4. remains an ordinary runtime callable.

An undeclared callable:

1. may be inferred static on demand;
2. may be used by static callers in the same package;
3. is not directly statically callable across a package boundary;
4. may still be required as a transitive executable implementation dependency of a foreign public `const` entry.

## 6.3 AST requirement

Common callable/member declarations must carry the declaration contract consistently.

The implementation should eliminate divergent source authority where possible.

Recommended direction:

```rust
struct MethodDef {
    ...
    is_const: bool,
    const_range: Option<SourceRange>,
}
```

and corresponding canonical representation for getters, setters, index methods, and other callable declaration categories that legally admit the modifier.

`FunctionDef` should not become an independently authoritative duplicate if it embeds a `MethodDef`.

## 6.4 Gate

C-01 is satisfied when:

- parser legality is complete;
- AST/source products carry the same `const` contract across all allowed callable categories;
- semantic callable definition authority can distinguish declaration contract from computed eligibility;
- invalid placements produce the normative diagnostics.

---

# 7. Contract C-02 — exact checked-call authority is owned by the semantic checker

## 7.1 Core rule

Static lowering must consume the exact semantic call selection produced by ordinary checking.

It must never repeat:

- overload selection;
- generic inference;
- conditional inherent applicability;
- trait/conformance selection;
- associated-type normalization;
- receiver-owner specialization;
- callable accessibility decisions.

## 7.2 Canonical input

The static-call projection should be derived from the already-published per-expression products.

Conceptually:

```rust
struct CheckedStaticCallAuthority {
    callable: CallableId,
    specialization: Option<CallSpecialization>,
    conditional_capability: Option<ConditionalSelectedCallCapability>,
    trait_dispatch: Option<TraitDispatchSite>,
    result_type: TypeId,
}
```

The exact final Rust type may differ.

The invariant is more important than the shape:

> Static lowering is a projection of semantic authority, not a new semantic query system.

## 7.3 Required semantic contents

A canonical checked call must preserve all information that can change execution or result typing:

- exact `CallableId`;
- receiver side/dispatch side where relevant;
- generic type/value/static argument bindings;
- exact or forwarded conformance evidence;
- conditional implementation capability;
- trait dispatch evidence;
- normalized result type;
- any owner specialization required for exact method execution;
- any explicit dynamic boundary classification.

## 7.4 Invalid states

Static lowering must not produce an executable call for:

- unresolved callable identity;
- ambiguous dispatch;
- proof-incomplete conditional dispatch;
- proof-incomplete trait dispatch;
- unauthorized dynamic dispatch;
- invalid or incomplete specialization;
- unresolved associated result type required by execution;
- access-denied target.

## 7.5 Gate

C-02 is satisfied when compiler tests prove that:

1. static lowering consumes the exact checker selection;
2. two semantically different overloaded calls with the same syntax lower differently;
3. lowering cannot re-run or change dispatch;
4. generic/conditional evidence remains identical to the checked call authority.

---

# 8. Contract C-03 — static program ownership must represent arbitrary callables

## 8.1 Problem

`StaticBodyId(DeclarationId)` is not a sufficient identity for arbitrary ordinary methods.

Multiple callable bodies can share one declaration owner.

## 8.2 Required model

The canonical static program owner must be generalized.

Recommended direction:

```rust
enum StaticProgramOwner {
    Definition(DeclarationId),
    Callable(CallableId),
    Constant(StaticConstantId),
}
```

Equivalent representations are acceptable if they preserve the same identity properties.

## 8.3 Requirements

A static program owner must:

- uniquely identify every executable static body;
- preserve exact callable identity for methods;
- support stable artifact conversion;
- participate in diagnostics and call traces;
- participate in memoization and cycle detection;
- participate in dependency recording;
- participate in hashing;
- support source maps without using source location as identity.

## 8.4 Stable artifact identity

Callable programs must serialize through stable callable identity, not raw in-process `CallableId`.

`StableCallableRef` is the canonical candidate.

## 8.5 Gate

C-03 is satisfied when:

- two methods on one type cannot collide;
- source and artifact program owners round-trip deterministically;
- call-chain diagnostics identify exact callables;
- static memo keys use exact executable owner identity.

---

# 9. Contract C-04 — canonical static IR is the only executable representation of general static callables

## 9.1 Core rule

Every general static callable executes from `CanonicalStaticProgram`.

Source execution and artifact execution converge on the same evaluator path.

```text
source
  -> checked semantic body
  -> canonical static program
  -> evaluator

artifact
  -> decoded semantic program
  -> canonical static program
  -> same evaluator
```

## 9.2 Structural operations

The static IR may directly represent structural language semantics such as:

- constants;
- parameter/local reads;
- local writes;
- static constant reads;
- data construction;
- immutable member projection;
- tuples/sequences/blocks;
- `if`;
- `match`;
- `while`;
- structural static `for`;
- `break`;
- `continue`;
- `return`;
- type tests;
- closure creation/application;
- static raise.

## 9.3 Ordinary calls

Ordinary Telos calls must be represented by exact semantic target identity.

Recommended shape:

```rust
Call {
    site: StaticCallSiteId,
    receiver: Option<NodeRef>,
    arguments: Box<[NodeRef]>,
}
```

with a side table:

```rust
struct CanonicalStaticCallSite {
    target: CallableId,
    specialization: ...,
    conditional_capability: ...,
    trait_evidence: ...,
    result_type: TypeId,
}
```

Embedding all fields directly in the node is acceptable, but one canonical per-call-site authority is preferred.

## 9.4 `const native`

A source binary operator token must not directly authorize a native operation.

The only legal transformation is:

```text
checked exact callable
    -> registry lookup by callable identity
    -> authorized ConstNativeOperation
```

## 9.5 Source spelling is not semantic authority

This rule is mandatory:

> `BinaryOp::Add` is not sufficient evidence for `IntAdd`.

An overloaded operator must execute the exact selected Telos callable if eligible.

## 9.6 Short-circuit operations

If `&&` and `||` have short-circuit semantics, the IR must preserve those semantics and must not blindly translate them into eager binary primitive calls.

## 9.7 Gate

C-04 is satisfied when:

- ordinary call execution no longer depends on AST operator spelling;
- source and artifact callables run through one canonical program interpreter;
- user-overloaded operators cannot be mistaken for built-in arithmetic.

---

# 10. Contract C-05 — proof-incomplete dispatch must remain a semantic terminal

## 10.1 Core rule

Only a proven `NotApplicable` result removes a conditional candidate from consideration.

The following are not equivalent to absence:

- `Unknown`;
- `Blocked`;
- `Dynamic`;
- `Cancelled`;
- `BudgetExceeded`;
- `InternalFailure`.

## 10.2 Dispatch result model

Recommended direction:

```rust
enum ResolvedDispatchResult {
    Found(Box<ResolvedDispatch>),
    Ambiguous(Vec<ResolvedDispatch>),
    Missing { visited_owners: Box<[DeclarationId]> },
    Terminal(DispatchTerminal),
    Dynamic,
}
```

where:

```rust
enum DispatchTerminal {
    Trait(TraitDispatchTerminal),
    Conditional(ConditionalDispatchTerminal),
}
```

Equivalent separate variants are acceptable.

## 10.3 Candidate-set rule

The implementation must not simply return a terminal when the first unresolved candidate is seen.

A proven applicable candidate may win only when unresolved candidates cannot:

- outrank it;
- tie it;
- make the result ambiguous;
- invalidate specificity ordering.

If an unresolved candidate can still affect the winner, dispatch is proof-incomplete.

## 10.4 Static requirement

Static execution requires exact resolved authority.

A proof-incomplete terminal must therefore block static lowering/execution.

It must not degrade into:

- `Missing`;
- ordinary dynamic dispatch;
- an arbitrary winner.

## 10.5 Gate

C-05 is satisfied when regressions demonstrate:

1. `Unknown` cannot become `Missing`;
2. proof-incomplete conditional candidates cannot silently fall back to runtime/dynamic semantics;
3. a provably dominant candidate can still be selected where unresolved candidates cannot compete;
4. static lowering rejects any unresolved terminal.

---

# 11. Contract C-06 — specialization and evidence are transported, not recreated

## 11.1 Required pipeline

```text
checked call authority
    -> canonical static call-site specialization
    -> evaluator frame environment
    -> memo identity
    -> portable artifact representation
```

No stage may independently infer a different specialization.

## 11.2 Canonical identity contents

Specialization identity must include all execution-relevant information:

- generic type bindings;
- generic static/value argument bindings;
- generic conformance bindings;
- conditional implementation proof;
- trait evidence;
- owner specialization;
- relevant associated normalization;
- any proof facts required by static type tests or branch validation.

## 11.3 Canonicalization requirements

The identity must be deterministic with respect to:

- parameter order;
- canonical type identity;
- canonical static value identity;
- stable evidence ordering;
- normalized proof facts.

It must exclude:

- inference-variable IDs;
- query-local arena order;
- raw source ranges;
- raw temporary proof handles;
- execution order.

## 11.4 Evaluator relationship

`StaticSpecializationEnvironmentKey` should become the evaluator-facing normalized projection of this authority rather than a separate semantic inference layer.

## 11.5 Memoization relationship

Static memoization keys must include specialization/evidence environment identity.

A key of only:

```text
callable + receiver + value arguments
```

is insufficient for generic/conditional execution.

## 11.6 Gate

C-06 is satisfied when generic measure-style operations preserve exact associated/evidence selections from checker to evaluator and artifact.

---

# 12. Contract C-07 — `const native` authorization and shared deterministic kernels

## 12.1 Authorization rule

Only exact callables declared `const native` in the canonical Universe and registered in the const-native registry may execute through native compile-time kernels.

## 12.2 Registry

The registry is keyed by exact callable identity:

```rust
BTreeMap<CallableId, ConstNativeOperation>
```

or equivalent deterministic mapping.

There is no selector-only or token-only authorization.

## 12.3 Shared kernel

Static and runtime execution must share the deterministic lower implementation wherever CONST-AGREEMENT requires exact agreement.

Recommended architecture:

```text
telos semantic adapter
      \
       -> neutral const kernel
      /
telos core runtime adapter
```

The lower kernel must not depend on:

- semantic DB;
- `CallableId`;
- runtime VM object handles;
- static-value store handles;
- query infrastructure.

## 12.4 Minimum operation review

The existing P2 inventory must be audited against the actual Universe and `measure` requirements.

At minimum review:

- `IntAdd`;
- `IntSub`;
- `IntMul`;
- integer floor division;
- integer remainder;
- integer negation;
- integer compare/equality;
- integer bit operations;
- integer shifts;
- integer exponentiation if admitted by the language surface;
- numeric true division;
- required float arithmetic/comparison;
- string concatenation and byte-level operations;
- symbol/bytes operations;
- boolean operations where eager semantics are valid.

Do not rewrite `measure` solely to compensate for an accidentally incomplete primitive static surface if the corresponding operation is part of ordinary deterministic language semantics.

## 12.5 Universe validation

Universe construction must fail if:

- a `const native` declaration has no registry operation;
- a registry entry targets a declaration that is not `const native`.

## 12.6 Gate

C-07 is satisfied when static and runtime primitive agreement tests execute the same canonical input vectors and produce equivalent results.

---

# 13. Contract C-08 — artifact execution reachability is distinct from source/API visibility

## 13.1 Problem

A foreign public `const` callable may transitively call a private or undeclared but inferred-static helper.

The downstream compiler must execute that helper without provider source.

The helper must not become source-visible or directly callable merely because its executable body is available in the artifact.

## 13.2 Required distinction

```text
source/API visibility
    !=
artifact execution reachability
```

## 13.3 Required artifact lanes

Recommended semantic model:

### PublicEntry

Declared `const` callable that may be entered by authorized cross-package static source calls.

### ReachableHelper

Non-public or undeclared static-eligible callable that is required by the transitive execution closure of an exported/public `const` entry.

It is executable only as a target of already-authorized static IR edges.

### ProjectOnly

Static-eligible body used only by callers inside the same package and not required by an externally executable closure.

The exact wire representation may use separate arrays or flags.

The semantic distinction is mandatory.

## 13.4 External access rule

The presence of `ReachableHelper` in an artifact does not change source visibility, exports, or access control.

The compiler must reject an external source call to a private helper exactly as it would with source present.

## 13.5 Execution rule

When evaluating an authorized public foreign `const` call, the evaluator may follow canonical program call edges into `ReachableHelper` bodies.

It must not construct new entry authority from helper availability alone.

## 13.6 Alternative rejected

Inlining all private helpers into public static bodies is rejected as the general solution because it:

- duplicates bodies;
- complicates recursion;
- destroys callable identity;
- harms memoization;
- changes diagnostic call chains;
- causes source and artifact execution graphs to diverge.

## 13.7 Gate

C-08 is satisfied by a source-denied test where:

1. a provider exports a `const` callable;
2. that callable invokes a private/inferred-static helper;
3. provider source is absent;
4. consumer static evaluation succeeds;
5. direct consumer source access to the helper is still rejected.

---

# 14. Contract C-09 — direct semantic body hashes and transitive execution hashes are distinct

## 14.1 Direct semantic body hash

Each static callable body has a hash over its own canonical semantic program:

```text
body_hash(callable)
```

This hash includes:

- executable operations;
- stable referenced identities;
- semantic result-affecting local inputs.

It excludes:

- source ranges;
- source paths;
- comments;
- whitespace;
- diagnostic formatting;
- source-map entries;
- raw process-local IDs;
- query order.

A change to a transitive callee body does not necessarily change the caller's direct body hash.

## 14.2 Execution closure hash

A separate execution identity commits to all statically executable dependencies that can affect the result:

```text
execution_hash(callable)
```

Conceptually it includes:

- the callable's own direct body hash;
- execution hashes of external SCC dependencies;
- exact const-native semantic versions/identities;
- any other execution-relevant stable semantic inputs.

## 14.3 Why both are required

Example:

```text
Rational.of
    -> Rational.gcd
```

If only `Rational.gcd` changes:

- `body_hash(Rational.of)` may remain unchanged;
- `execution_hash(Rational.of)` must change;
- downstream static results consuming `Rational.of` must invalidate.

## 14.4 SCC hashing

Recursive call graphs require component hashing.

Required deterministic algorithmic semantics:

1. build the static callable graph;
2. compute strongly connected components;
3. canonically order members of each SCC by stable callable identity;
4. hash each member's direct program with intra-SCC edges represented by canonical member identity;
5. hash the ordered SCC component;
6. hash external dependencies over the SCC condensation DAG;
7. derive each member's execution identity from its SCC execution identity plus stable member identity if needed.

The implementation algorithm may differ if it produces equivalent deterministic semantics.

## 14.5 Public API fingerprint

The following identities remain distinct:

```text
type/interface fingerprint
direct static body hash
transitive execution hash
```

The public module/API fingerprint may continue to include published direct semantic body hashes as specified.

Static-use invalidation must additionally track the execution identity required to guarantee correctness.

## 14.6 Required invalidation behavior

| Edit | Direct body hash | Execution hash | Public type/API | Consumer static result |
|---|---:|---:|---:|---:|
| comment only | same | same | same | retain |
| source move only | same | same | same | retain |
| own executable change | change | change | maybe same | invalidate |
| reachable private helper change | caller same | caller changes | same | invalidate |
| unreachable private helper change | same | same | same | retain |
| signature/type change | likely changes | changes | changes | recheck/invalidate |

## 14.7 Gate

C-09 is satisfied when incremental tests demonstrate exact invalidation for the table above.

---

# 15. Contract C-10 — static execution proof has explicit observability requirements

A successful runtime result is not proof that the program executed statically.

For a required-static expression, acceptance must prove:

1. the expression was evaluated in a static context;
2. every ordinary call had exact semantic target authority;
3. every call target had a valid static program;
4. every native operation was authorized by exact `const native` identity;
5. no unauthorized dynamic boundary occurred;
6. no runtime module binding was read;
7. execution produced a static evaluation result rather than runtime fallback;
8. the static result has the expected semantic type;
9. static dependencies were recorded;
10. runtime observation, where requested, materialized the already-computed static value rather than recomputing its semantics dynamically.

## 15.1 Required compiler-level assertions

Compiler tests should be able to assert facts structurally equivalent to:

```text
outcome = Reduced(value)

value type =
    Quantity<Force, Rational>

dynamic boundaries = 0

runtime binding reads = 0

static call dependency closure =
    expected stable callable set
```

Stdout-only tests are insufficient.

## 15.2 Gate

C-10 is satisfied when the final `measure` execution proof can demonstrate static evaluation independently of runtime output.

---

# 16. Canonical evaluator result model

C00 freezes the distinction between eligibility failure and execution failure.

## 16.1 Eligibility

```text
Eligible(program)
Blocked(blocking_site)
```

Typical blocking causes include:

- class instance construction outside static rules;
- field mutation;
- escaping closure;
- mutable closure capture;
- unresolved/dynamic send;
- inexact dispatch;
- non-const native;
- `try`/`catch`;
- fiber/yield/await behavior;
- runtime module binding read;
- cross-package call to undeclared `const`.

## 16.2 Execution

```text
Reduced(value)
Symbolic(residual)
Invalid(static_error)
BudgetExceeded(...)
Cancelled
```

A valid `throw` path does not make the callable ineligible.

It produces an execution result such as:

```text
Invalid(StaticRaise(...))
```

## 16.3 Closed `const` initializer rule

A top-level or otherwise required closed `const` initializer may not complete as an unresolved symbolic residual.

---

# 17. Source and artifact execution parity

This is a non-negotiable architecture invariant.

## 17.1 Source path

```text
source AST
    -> semantic checking
    -> exact semantic products
    -> canonical static program
    -> evaluator
```

## 17.2 Artifact path

```text
.telosc
    -> validation
    -> stable identity relocation
    -> canonical static program
    -> same evaluator
```

## 17.3 Prohibited architecture

Do not retain the following as the final callable execution design:

```text
source static calls -> AST interpreter
artifact static calls -> operational interpreter
```

## 17.4 Transitional allowance

Existing static-definition execution paths may remain temporarily during migration.

However, general callable execution is not considered complete until source and artifact callable execution use the same canonical program semantics.

---

# 18. Relationship to existing static definitions

Existing static definitions and general callable static execution must share infrastructure without forcing an immediate rewrite of all static-definition machinery.

The target convergence model is:

```text
StaticApplication
    -> static definition application

Call
    -> ordinary callable invocation

Both share:
    static value store
    specialization environment
    evaluator work stack
    budget
    residual subsystem
    proof context
    artifact identity system
```

C00 explicitly rejects a permanent architecture with:

- one evaluator for type/static definitions;
- another evaluator for `const` callables.

---

# 19. Static call graph and eligibility contract

## 19.1 Graph edges

The static callable graph consists of exact semantic call edges between canonical callable programs.

An edge must retain enough information to enforce:

- package-boundary `const`;
- exact specialization;
- proof/evidence requirements;
- transitive artifact reachability.

## 19.2 SCC semantics

Mutual recursion is analyzed by strongly connected component.

Eligibility follows the greatest-fixpoint model already specified by TDR-0100.

## 19.3 Declared `const`

Declared `const` eagerly requests eligibility.

If any path in its execution closure is statically forbidden, the declaration is rejected.

## 19.4 Ordinary helper

An undeclared helper is analyzed lazily on static use.

## 19.5 Package boundary

A cross-package static call requires a declared `const` target.

A same-package call may target inferred-static code.

## 19.6 Reachable helper publication

If a public foreign-executable `const` entry depends on a same-package inferred-static helper, the helper must become artifact execution-reachable without becoming source-public.

---

# 20. Static evaluator frame contract

The evaluator must use explicit Telos call frames.

Recommended model:

```rust
struct CallFrame {
    program: Arc<CanonicalStaticProgram>,
    receiver: Option<StaticValueRef>,
    locals: ...,
    specialization: StaticSpecializationEnvironmentKey,
    memo_key: Option<StaticCallKey>,
    cost_at_entry: StaticCost,
}
```

## 20.1 No host recursion

Telos recursion must not rely on Rust call-stack recursion.

## 20.2 Closure arena

Static closures are evaluator-local execution objects.

They are not persistent static values.

Returning or storing an escaping closure is rejected.

## 20.3 Memo identity

A memo key includes at least:

- executable callable/program identity;
- receiver;
- static arguments;
- specialization/evidence environment.

## 20.4 Deterministic budget

Memo hits charge the same semantic computation cost as cold execution.

Cross-query cache state must not change `BudgetExceeded` behavior.

## 20.5 Memory budget

Static execution uses a semantic memory-cost model rather than host allocator-observed bytes.

---

# 21. Const-native shared-kernel contract

The lower shared primitive kernel must be deterministic and independent of compiler/runtime object stores.

Example dependency rule:

```text
telos-semantic
      \
       -> lower const kernel
      /
telos-core
```

It must not create a dependency:

```text
telos-core -> telos-semantic
```

or require runtime VM objects in semantic evaluation.

Any proposed new kernel crate must be justified against existing lower-level crate ownership before creation.

---

# 22. Artifact publication contract

## 22.1 New static-body section

A dedicated static-body section is required.

At implementation landing:

- register normative section tag `8` as `STATIC_BODIES`;
- implement section schema `1` from `docs/spec/compiler/telosc.md`;
- enforce the specified validation limits and fail-closed decoder behavior;
- preserve independent section/program schema versioning for future evolution.

The numeric tag and initial schema are no longer planning decisions.

## 22.2 Canonical program encoding

The wire representation contains:

- stable program owner;
- canonical executable operations;
- stable referenced identities;
- portable specialization/evidence data;
- source-map reference or optional source map;
- direct semantic body hash;
- execution dependency information.

It does not contain:

- raw AST;
- process-local IDs;
- VM values;
- evaluator frames.

## 22.3 Source map separation

Diagnostic provenance is attachment data and is excluded from semantic equality/hashing.

## 22.4 Reachability metadata

Artifact encoding must distinguish at least:

- externally authorized public static entry;
- transitively execution-reachable helper;
- package-only static body.

The exact wire format may use flags or separate collections.

---

# 23. Artifact validation requirements

Readers fail closed on:

- unknown required static-body schema;
- invalid program owner;
- dangling callable reference;
- invalid stable type/evidence reference;
- malformed local index;
- out-of-range node reference;
- duplicate conflicting program owner;
- hash mismatch;
- invalid public/helper reachability graph;
- unauthorized external static entry;
- invalid static-use dependency reference;
- validation-limit exhaustion.

Add explicit limits for static-body:

- total program count;
- maximum nodes per program;
- total nodes;
- total call sites;
- total stable-reference count;
- source-map attachment size if present;
- aggregate decoded allocation budget.

---

# 24. Versioning contract

Executable artifact evolution and semantic static-body evolution are separate concerns.

## 24.1 Detached-method executable change

F01 may require a new executable constant recipe for foreign canonical detached method reference.

This does not automatically imply a bytecode ABI change.

F01 must explicitly determine:

- executable schema compatibility;
- reader behavior;
- whether an executable schema bump is required.

## 24.2 Static-body semantic change

A01 introduces a new semantic artifact section and likely corresponding semantic-world dependency records.

A01 must explicitly define:

- section schema;
- semantic-world schema impact;
- old reader behavior;
- old artifact behavior;
- hostile input tests.

Do not conflate semantic static-body schema changes with bytecode ABI changes.

---

# 25. Required normative specification amendments

C00 identifies specification gaps that must be patched before final implementation certification.

## 25.1 Amendment A — execution-reachable helpers

Amend `docs/spec/compiler/telosc.md` and, if necessary, `docs/spec/lang/typing/static-evaluation.md` to state:

> A foreign public `const` body may depend on non-public/inferred-static implementation helpers. Their executable bodies may be transported as artifact implementation dependencies without granting source visibility or external entry authority.

## 25.2 Amendment B — direct body hash vs execution closure hash

Clarify the distinction between:

- canonical direct semantic body hash;
- transitive execution identity used for dependent static-result invalidation.

## 25.3 Amendment C — checked call authority

Amend static-evaluation exact-resolution language to state:

> Static lowering consumes the exact checked semantic target, specialization, and proof evidence. It does not repeat dispatch, generic inference, or associated normalization.

## 25.4 Amendment D — proof-incomplete conditional dispatch

Clarify that unresolved applicability/evidence is not equivalent to missing candidate and may not silently become dynamic dispatch.

## 25.5 Amendment E — general callable program identity

Specify that executable static callable bodies use exact callable identity, not declaration identity alone.

---

# 26. Parallel work-package boundaries

C00 exists primarily to allow safe parallel development.

## 26.1 S01 — declaration model

Owns:

- parser/AST propagation;
- legal placement;
- modifier order;
- definition-time declaration contract;
- override rules.

Must not:

- define static IR;
- decide artifact execution reachability;
- implement new generic inference.

## 26.2 S02 — checked-call authority

Owns:

- projection of exact call authority;
- semantic call-side-table contract;
- preservation of specialization/evidence.

Must not:

- reimplement static evaluator;
- create new dispatch semantics independently of F03.

## 26.3 S03 — canonical static IR

Owns:

- `CanonicalStaticProgram` generalization;
- static program owner;
- canonical call nodes/side tables;
- structural operation lowering.

Must not:

- re-run call resolution;
- authorize primitives by syntax;
- invent artifact wire formats independently of A01.

## 26.4 S04 — eligibility/call graph

Owns:

- static callable graph;
- SCC eligibility;
- package-boundary blocking;
- `BlockingSite`;
- eager declared-const checking.

Must consume S02/S03 authority.

## 26.5 S05 — const-native

Owns:

- registry;
- operation enum;
- source declaration validation;
- shared kernel interfaces.

Must not:

- let evaluator infer primitive operations from AST syntax.

## 26.6 S06 — evaluator frames/memo/budget

Owns:

- call frames;
- memoization;
- cycle tracking;
- deterministic cost;
- specialization application.

Must not:

- add semantically meaningful IR variants without coordination with S03.

## 26.7 S07 — structured execution

Owns:

- `match`;
- loops;
- closures;
- apply-closure;
- `throw`;
- type tests;
- structured control execution.

## 26.8 S08 — residual calls

Owns:

- value-returning opaque call residuals;
- specialization/retry;
- full-reduction requirement for `Type` results.

## 26.9 A01 — artifact static bodies

Owns:

- wire schema;
- export/import;
- stable identity encoding;
- reachability lanes;
- validation limits;
- source maps.

Must serialize S03 semantics, not invent its own.

## 26.10 A02 — hashing/invalidation

Owns:

- direct body hash;
- execution hash;
- SCC execution hashing;
- static-use recording;
- incremental invalidation.

Must not derive semantic meaning from raw source or process-local IDs.

---

# 27. Shared-file ownership matrix

| File / subsystem | Primary integration owner | Required coordination |
|---|---|---|
| `telos-ast/src/ast.rs` | S01 | parser users |
| `telos-ast/src/parser.rs` | S01 | source declarations |
| `telos-semantic/src/checker/analysis.rs` | S02 | F03, artifact semantic world |
| `telos-semantic/src/checker/context.rs` | F03/S02 integration | call checking, conditional applicability |
| `telos-semantic/src/dispatch.rs` | F03 | S02 |
| `telos-semantic/src/static_definition.rs` | S03 | S04, S06, A01 |
| `telos-semantic/src/artifact/operational.rs` | S03/A01 integration | import/export |
| `telos-semantic/src/static_eval/machine.rs` | S06/S07 | S03, S05 |
| `telos-semantic/src/static_eval/application.rs` | S06 | S02/S08 |
| `telos-semantic/src/db/key.rs` | S04/A02 | query/fingerprint |
| `telos-semantic/src/db/fingerprint.rs` | A02 | S02, A01 |
| `telos-semantic/src/session.rs` | F02/A02 | import publication/incremental |
| `telos-semantic/src/const_native/*` | S05 | S03/S06 |
| `telos-compiler-artifact/src/section.rs` | A01 | schema owner |
| `telos-compiler-artifact/src/static_bodies.rs` | A01 | S03/A02 |
| `telos-compiler-artifact/src/semantic/world.rs` | A01/A02 | semantic-world versioning |
| `telos-core/src/artifact/capture.rs` | F01 | executable schema |
| `telos-core/src/artifact/materialize.rs` | F01 | dependency canonical identity |
| `packages/measure/src/exact/*` | M01 | static engine consumers |
| `packages/measure/src/dimension/*` | M02 | static engine consumers |
| `packages/measure/src/unit/*` | M03 | static engine consumers |
| `packages/measure/src/standard/*` | M04 | catalog |
| `packages/measure/src/quantity/*` | M05 | associated/evidence semantics |

Rule:

> A parallel task may consume a shared contract, but it must not silently redefine another task's semantic authority.

---

# 28. Canonical examples required by C00

These examples must become contract tests or plan fixtures.

## 28.1 Declared public const + inferred private helper

```telos
data Rational(numerator: Int, denominator: Int)

impl Rational {
    @class const
    of(_ n: Int, over d: Int) -> Rational {
        let divisor = Rational.gcd(n, d)
        ...
    }

    @class
    private gcd(_ a: Int, _ b: Int) -> Int {
        ...
    }
}
```

Proves:

- declared/inferred distinction;
- private-helper artifact reachability;
- transitive execution invalidation.

## 28.2 Overloaded operator

```telos
data Weird(value: Int)

impl Weird {
    +(_ other: Weird) -> Weird {
        Weird(self.value - other.value)
    }
}

const x = Weird(10) + Weird(3)
```

Proves source token spelling cannot authorize `IntAdd`.

## 28.3 Conditional generic evidence

A minimal fixture should model a quantity/product relation where output type is selected through conditional/associated evidence.

Proves:

- exact checker selection;
- evidence transport;
- associated result type preservation;
- memo environment identity.

## 28.4 Source-denied foreign public call

Provider:

```telos
const fn normalize(_ n: Int) -> Int {
    helper(n)
}

private fn helper(_ n: Int) -> Int {
    ...
}
```

Consumer:

```telos
const x = normalize(10)
```

Provider source must be unavailable during consumer compile.

## 28.5 Recursive SCC

```telos
const fn even(_ n: Int) -> Bool {
    if n == 0 { true } else { odd(n - 1) }
}

const fn odd(_ n: Int) -> Bool {
    if n == 0 { false } else { even(n - 1) }
}
```

Proves:

- eligibility SCC;
- program identity;
- call frames;
- recursive execution hash.

---

# 29. Foundation prerequisites and interaction

C00 does not require all foundation work to be complete before every static task starts, but it freezes interaction rules.

## 29.1 F01 — detached foreign method references

Required before runtime `measure` artifact tests are considered stable.

The executable constant schema should support canonical foreign method reference rather than recursively serializing dependency closure-backed methods by value.

Use stable callable identity.

## 29.2 F02 — unresolved-name soundness

Provisional unresolved names may exist during early checking/import refinement.

They must not survive the final semantic authority boundary as executable/static-ready expressions.

## 29.3 F03 — conditional terminal soundness

Required before S02 can certify exact conditional static calls.

## 29.4 F04 — regression closure

Must add depth-3/depth-4 imported static binding/evidence regressions and targeted generic/associated result regressions.

## 29.5 F05 — measure harness

Replace legacy package verification assumptions with Archon and compiler-level exact diagnostic/static-proof assertions.

---

# 30. Development waves

## Wave 1 — contract and foundation

Parallel:

- C00 finalization;
- F01;
- F02;
- F03;
- F04;
- F05;
- S01;
- S05 initial shared-kernel inventory;
- A01 schema design constrained by C08/C09.

Exit:

- no unresolved C00 semantic alternatives;
- foundation failures have deterministic ownership.

## Wave 2 — canonical callable engine

Parallel with agreed interfaces:

- S02 checked-call authority;
- S03 canonical static program generalization;
- S04 eligibility graph/SCC;
- S06 frames/memo/budget;
- S07 structured execution;
- A01 codec implementation;
- A02 hash/invalidation implementation.

Exit:

- source general callable executes statically through canonical IR;
- artifact general callable round-trips.

## Wave 3 — core static library semantics

- M01 `Rational`;
- M02 `Dimension`;
- S08 type-position residual support;
- source-denied provider/consumer fixtures.

Exit:

- exact static `Rational` and dimension computation proven.

## Wave 4 — units and quantity semantics

- M03;
- M04;
- M05.

Exit:

- complete measure catalog statically constructible;
- generic unit/quantity algebra preserves exact associated evidence.

## Wave 5 — certification

- V01 full source-free/incremental/GC/cold-warm agreement;
- L01 numeric suffix sugar;
- workspace CI and cleanup.

---

# 31. Gates

## G0 — baseline

- pinned repository baseline recorded;
- pinned Rust toolchain recorded;
- clean working tree;
- required package manager/tool versions recorded.

## G1 — foundation/runtime

- `measure` check;
- `measure` run;
- `measure` tests;
- detached foreign method regression.

## G2 — semantic soundness

- unresolved names cannot reach final executable authority;
- conditional unknown/blocked states preserved;
- exact proof terminals tested.

## G3 — `const` declaration model

- parser/AST;
- legal targets;
- illegal targets;
- override law;
- source API metadata.

## G4 — canonical IR

- general callable owner identity;
- exact call sites;
- no syntax-derived arithmetic authority;
- source lowering deterministic.

## G5 — const-native agreement

- registry/declaration bijection;
- static/runtime agreement vectors;
- integer operation coverage required by `measure`.

## G6 — evaluator

- explicit recursion;
- closures;
- static raise;
- structured control;
- memo;
- deterministic budget.

## G7 — eligibility

- direct eligible/blocked;
- recursive SCC;
- package boundary;
- inferred same-package helper.

## G8 — artifact codec

- public entries;
- reachable helpers;
- project-only bodies;
- hostile validation;
- exact stable identity relocation.

## G9 — hashing/invalidation

- source-only changes retained;
- own semantic changes invalidate;
- reachable helper changes invalidate;
- unreachable helper changes do not.

## G10 — static Rational and Dimension

- compiler-level `Reduced` assertions;
- exact values;
- exact types;
- no dynamic/runtime fallback.

## G11 — static unit construction

- Prefix;
- UnitExpr;
- LinearUnit;
- Affine/Approximate units where applicable.

## G12 — quantity algebra

- generic product/quotient;
- associated output kind;
- exact quantity result types.

## G13 — source-free dependency execution

- provider source absent;
- fresh process;
- consumer static evaluation succeeds from artifact bodies.

## G14 — durability

- GC survival;
- cold/warm agreement;
- deterministic budget;
- static/runtime value agreement.

## G15 — suffix sugar

- aliasing;
- shadowing;
- normal call resolution;
- no compiler unit registry.

## G16 — workspace

Run the repository CI-equivalent workspace gates:

```text
cargo +nightly-2026-07-10 build --workspace --all-targets
cargo +nightly-2026-07-10 test --workspace --all-targets
```

plus repository-standard format/clippy/miri gates where applicable.

---

# 32. Final `measure` execution proof

The primary end-to-end proof should use a provider/consumer setup in a fresh source-denied process.

Provider exports units and callable static bodies through artifact.

Consumer computes semantically equivalent code to:

```telos
const gravity = mps2(10)
const mass = kg(1500)
const weight = mass * gravity
let observed = weight.in(N)
```

The proof must assert:

1. provider source is unavailable;
2. `kg`, `mps2`, and `N` are loaded from artifact semantic/static data;
3. required public const bodies are loaded from artifact;
4. transitively reachable private/inferred helpers are executable from artifact;
5. `ProductKind<Acceleration>` for `Mass` is the exact selected generic relation;
6. associated `Output` resolves to `Force`;
7. static result type is exactly `Quantity<Force, Rational>`;
8. static reference magnitude is exactly `15000`;
9. no dynamic dispatch fallback occurred;
10. no runtime module binding was read to compute the const;
11. runtime materialization preserves the exact generic semantic type;
12. runtime observation prints the expected result;
13. cold and warm builds agree;
14. changing a reachable helper invalidates consumer static results;
15. changing an unreachable helper does not;
16. GC between compile/load/use does not invalidate canonical identities.

Only after this proof should literal sugar such as:

```telos
const gravity = 10mps2
const mass = 1500kg
```

be added.

The suffix syntax must lower into ordinary binding/call semantics and must not introduce compiler-owned unit meaning.

---

# 33. Rejected architectural alternatives

## 33.1 Re-resolving calls inside the static evaluator

Rejected because it creates duplicate semantic authority and can diverge from ordinary checked/runtime lowering.

## 33.2 Operator-token primitive lowering

Rejected because source spelling does not prove selected callable identity.

## 33.3 AST execution for source and IR execution for artifacts

Rejected as final architecture because source and artifact semantics can drift.

## 33.4 Publicizing helper declarations to solve artifact reachability

Rejected because execution reachability must not alter source/API access.

## 33.5 Inlining all reachable private helpers into public const bodies

Rejected as general architecture because it harms recursion, identity, memoization, diagnostics, and parity.

## 33.6 One recursively transitive body hash only

Rejected because direct body semantic identity and transitive execution invalidation answer different questions.

## 33.7 Treating `Unknown` conditional applicability as `NotApplicable`

Rejected as unsound.

## 33.8 VM execution at compile time

Rejected because the static contract forbids runtime-only effects and requires compiler-controlled deterministic resource bounds.

---

# 34. Implementation invariants

The following invariants are binding on all later work packages.

### C00-I01 — checker authority

A static call target is the exact target selected by ordinary semantic checking.

### C00-I02 — no semantic rediscovery

Static lowering/evaluation does not redo dispatch, generic inference, or conditional applicability.

### C00-I03 — exact program identity

Every executable static callable body has a unique exact program owner.

### C00-I04 — one callable executable representation

General source and artifact static callable execution use canonical static IR.

### C00-I05 — proof preservation

Generic, trait, and conditional evidence required by execution is preserved into the call site and specialization environment.

### C00-I06 — package const boundary

Foreign static entry requires declared `const`.

### C00-I07 — helper reachability without visibility escalation

Private/inferred helpers may be artifact-executable transitively without becoming source-public.

### C00-I08 — const-native authorization by identity

Only exact registered `const native` callables execute native compile-time kernels.

### C00-I09 — static/runtime agreement

Every reduced const-native/static call agrees with runtime semantics for the same inputs.

### C00-I10 — deterministic resources

Memo/cache state cannot change static outcome or budget result.

### C00-I11 — direct/transitive hash separation

Direct canonical body identity and transitive execution invalidation identity are distinct.

### C00-I12 — SCC-safe execution identity

Recursive callable graphs have deterministic non-recursive hash semantics.

### C00-I13 — static proof is structural

Runtime output alone is not acceptance proof.

### C00-I14 — no measure special casing

The compiler gains general language semantics only; no unit/dimension registry or measure-specific evaluator behavior is introduced.

---

# 35. Definition of done for C00

C00 is complete only when the following implementation decisions have no unresolved alternatives:

- source `const` contract vs inferred eligibility;
- canonical general static program owner;
- exact checked-call authority;
- specialization/evidence transport;
- proof-incomplete conditional dispatch semantics;
- canonical call IR;
- const-native identity authorization;
- source/artifact evaluator parity;
- artifact public-entry vs execution-helper distinction;
- direct body hash vs execution hash;
- recursive SCC execution hashing;
- static-use invalidation semantics;
- compiler-level static-proof criteria;
- artifact versioning responsibility boundaries;
- shared-file ownership for parallel implementation.

The following may remain implementation choices:

- exact collection types;
- exact internal helper names;
- exact new section tag number;
- implementation of SCC algorithm;
- internal storage optimizations;
- placement of the shared primitive kernel if an existing lower-level owner is preferable.

---

# 36. C00 integration question

Before any dependent work package claims its interface is stable, all teams must be able to answer this question identically:

> Given a checked generic call in a public foreign-executable `const` method to a package-private conditional helper, what exact semantic call authority is lowered, what exact program identity is encoded, what specialization/evidence reaches the evaluator, which artifact body authorizes helper execution, and which execution hash invalidates a downstream consumer if that helper changes?

The required answer is:

1. ordinary semantic checking selects the exact callable and proof-bearing specialization;
2. static lowering projects that authority without re-resolution;
3. the call is encoded in canonical static IR using exact callable identity;
4. the evaluator receives the normalized specialization/evidence environment;
5. the public entry authorizes the cross-package call;
6. the helper is artifact-published as transitively execution-reachable implementation code, without becoming source-public;
7. the evaluator follows the authorized canonical call edge into the helper;
8. the public entry's transitive execution identity changes when that reachable helper's semantic body changes;
9. the downstream static-use record therefore invalidates;
10. source/API visibility remains unchanged.

---

# 37. Immediate implementation handoff after C00

Once C00 is accepted, the first implementation wave may proceed in parallel:

```text
F01 foreign detached-method references
F02 final unresolved-name soundness
F03 conditional terminal soundness
F04 import/evidence regressions
F05 measure Archon harness

S01 const declaration model
S05 const-native inventory/kernel foundation

S02 checked-call authority design
S03 canonical program owner/IR design
A01 artifact static-body schema
A02 execution-hash design
```

S02, S03, A01, and A02 may begin implementation only against the contracts frozen here.

No work package may silently redefine:

- call authority;
- static program ownership;
- helper execution reachability;
- specialization/evidence identity;
- hash semantics.

Any required change to those contracts must amend C00 first.

---

# 38. Completion target

C00 is successful when the remaining static-callable implementation can be divided among parallel agents/branches while preserving one coherent end-to-end architecture:

```text
source declaration contract
        |
        v
ordinary semantic checking
        |
        v
exact call + specialization + proof authority
        |
        v
canonical static callable program
        |
        +------------------+
        |                  |
        v                  v
eligibility graph      artifact serialization
        |                  |
        +--------+---------+
                 |
                 v
       canonical static evaluator
                 |
                 v
       deterministic static result
                 |
        +--------+--------+
        |                 |
        v                 v
incremental use      runtime materialization
identity             / observation
```

The implementation is not considered complete until the `measure` source-free execution proof passes through this architecture without compiler-level measure special cases.

---

# 39. Implementation status

Recorded at the first implementation landing. This section tracks progress only; it does not change any contract above.

## 39.1 Wave 1 contract finalization

- Section 25 amendments A–E are applied to the normative text:
  - `docs/spec/lang/typing/static-evaluation.md` §15.2: checked-call authority (Amendment C) and proof-incomplete dispatch (Amendment D); §15.3: execution-reachable helpers (Amendment A).
  - `docs/spec/compiler/telosc.md` Static bodies: exact callable program identity (Amendment E), direct body hash versus transitive execution identity (Amendment B), and the three artifact lanes of §13.3.
- Amendments describe target behavior. Their implementation is owned by A01 and A02, which are not started.

## 39.2 S01 declaration model (partial)

Landed:

- `const` contract is carried on `MethodDef`, `GetterDef`, `SetterDef`, and `IndexMethodDef` as `is_const` and `const_range`.
- `FunctionDef` no longer duplicates the contract; it reads `method.is_const`.
- The structural signature hash includes `is_const`; source ranges stay excluded.
- Member `const` parses in `impl`, `trait`, and `class` bodies. A `const _field` or `const mut _field` still takes the retired field diagnostic.
- Diagnostics:
  - `const.no-static-receiver`: a class instance member declared `const`; a class-side member carries `@class` or `@constructor`.
  - `const.illegal_target`: `const` on a trait requirement or on a field.

Not yet landed in S01:

- `const.override-not-const` and override rules: need the class hierarchy, a semantic-pass concern.
- Owner-kind check for `const` members declared in `impl` blocks: the parser does not know the owner kind.

## 39.3 Not started

F01–F05, S02–S08, A01–A02, M01–M05, V01, and L01 have no implementation under this section. The Wave 2 gates in §31 (G4 onward) are not reached.
