# Static Callable Architecture

**Status:** Draft implementation architecture  
**Repository:** `telos-lang/telos`  
**Observed revision:** `d70b637c841a82deff47f92c19f16b25e8ba805b` (`main`, 2026-10-31)  
**Implements:** [TDR-0100 — `const` is the static-call contract](../../decisions/accepted/0100-const-is-the-static-call-contract.md), with static-data interaction from [TDR-0098](../../decisions/accepted/0098-static-data-is-decided-per-value.md)  
**Normative owners:** [Static Evaluation](../../spec/lang/typing/static-evaluation.md), [Dispatch](../../spec/lang/dispatch/README.md), [Methods](../../spec/lang/dispatch/typed-callables.md), [Module Functions](../../spec/lang/callables/functions.md), [Generic Constraints](../../spec/lang/typing/generic-constraints.md), [Traits and Conformance](../../spec/lang/objects/traits.md), [Inference and Annotations](../../spec/next/typing/inference-and-annotations.md), [Telosc](../../spec/compiler/telosc.md)
**Related implementation program:** [P2 — Static data and the `const` contract](plans/P2-static-data-and-const.md)  
**Companion architecture:** [Static Value Architecture](static-value-architecture.md)

---

## 1. Purpose and authority

This document defines the compiler implementation architecture for executing ordinary Telos callables during static evaluation.

It covers:

- how ordinary semantic analysis authorizes a static call;
- how checked callable meaning is projected into source-independent static IR;
- how callable eligibility is computed;
- how generic specialization, conformance evidence, and associated normalization are transported;
- how the evaluator executes calls with explicit frames;
- how recursion, residual calls, closures, `throw`, budgets, and memoization work;
- how declared `const` bodies and their implementation dependencies are published in `.telosc`;
- how source and artifact execution share one semantic program model.

It does **not** redefine source-language dispatch, inference, conformance, or `const` semantics. Those are normative in `docs/specs/`.

The central architectural law is:

> **Ordinary semantic analysis owns selection; static lowering owns representation; the static evaluator owns execution.**

The evaluator is not a second type checker, not a second dispatch engine, not a compile-time VM, and not a syntax interpreter with privileged operator meanings.

---

## 2. Normative execution model

### 2.1 Static evaluation executes ordinary semantics through a restricted strategy

Static evaluation is an alternate evaluation strategy for a defined subset of ordinary Telos constructs.

It may execute:

- Telos-bodied callables whose checked bodies are static-eligible;
- exactly authorized `const native` operations;
- structural/static forms directly owned by the Static Evaluation specification.

It may not execute arbitrary host natives, runtime VM bytecode, dynamic dispatch, or source-level behavior whose target was not established exactly.

### 2.2 `const` is a boundary contract

Inside one package, static eligibility may be inferred.

Across package boundaries, a statically executed callable must be declared `const`.

A declared `const`:

- is checked eagerly for static eligibility;
- is an ordinary runtime callable as well;
- publishes source-independent static IR;
- participates in static dependency fingerprints.

### 2.3 Static/runtime agreement is mandatory

If a `const` call statically reduces to `v`, the corresponding runtime call must return a value static-equivalent to `v`.

This constrains both Telos-bodied `const` execution and `const native` authorization.

---

## 3. Architectural invariants

| Invariant | Rule |
|---|---|
| **SC-CHECKER-AUTHORITY** | Static lowering consumes exact ordinary semantic products; it never independently selects a callable. |
| **SC-NO-SECOND-DISPATCH** | The evaluator does not perform source-level overload, member, trait, conditional-impl, or associated-type selection. |
| **SC-SYNTAX-NOT-AUTHORITY** | Operator/accessor/subscript syntax never authorizes a primitive static operation by spelling alone. |
| **SC-EXACT-TARGET** | Every executable static call has an exact checked target or remains a symbolic residual. |
| **SC-EVIDENCE-PRESERVED** | Generic substitution, conformance/witness evidence, associated bindings, and other execution-relevant proof facts selected by checking are retained in the static call product. |
| **SC-INCOMPLETE-NOT-ABSENT** | `Unknown`, `Blocked`, `Dynamic`, `Cancelled`, `BudgetExceeded`, and `InternalFailure` never become “candidate absent”. Only proven non-applicability does. |
| **SC-IR-ONLY-EXECUTION** | General Telos-bodied static callables execute from canonical static IR, never by reinterpreting their source AST. |
| **SC-SOURCE-ARTIFACT-ONE-PATH** | Source-built and artifact-loaded bodies enter the evaluator through the same canonical program representation. |
| **SC-EXPLICIT-FRAMES** | Static calls and recursive execution use explicit evaluator frames, not unbounded host-language recursion. |
| **SC-NO-RUNTIME-HEAP** | Evaluator frames, closures, and locals contain semantic static values/residuals, not VM objects. |
| **SC-CONST-BOUNDARY** | Cross-package entry requires a declared `const` callable. |
| **SC-HELPER-NON-API** | A transported helper body does not become source-visible or directly callable merely because a public `const` body depends on it. |
| **SC-NO-HOST-NATIVES** | A native operation runs statically only through explicit `const native` authorization. |
| **SC-DETERMINISTIC-BUDGET** | Cache state and memoization do not change success/failure or budget results. |
| **SC-OPAQUE-RESIDUAL** | Symbolic value-returning calls remain canonical opaque call residuals until specialization closes their inputs. |
| **SC-STABLE-ARTIFACT-ID** | Published call targets use stable callable/declaration/type/value identities, never raw query/session IDs. |

---

## 4. Current repository state

The current repository already contains a substantial Generation-1 static execution system.

### 4.1 Checked static body products

`telos-semantic/src/static_definition.rs` defines `CheckedStaticBody`, which already aggregates ordinary semantic facts for one static body:

- expression analysis;
- binding analysis;
- static operation resolution;
- nested checked static applications;
- checked constructors and payload mapping;
- associated-resolution facts;
- sequence-literal resolution;
- match and pattern proof products;
- proof graph;
- static iteration lanes;
- proof predicates;
- parameter and local-slot layouts;
- stable module-constant identities;
- dependencies and fingerprints.

This is the right authority boundary: static execution should consume these facts rather than rediscover them.

### 4.2 Canonical static program

The repository already defines:

```rust
pub struct CanonicalStaticProgram {
    pub owner: StaticBodyId,
    pub parameter_count: u32,
    pub local_count: u32,
    pub root: OperationalNode,
    pub applications: Arc<[CanonicalCheckedStaticApplication]>,
    pub kinded_parameters: Arc<[u32]>,
    pub static_constant_reads: Arc<[SymbolId]>,
    pub dependencies: Arc<[SemanticDependency]>,
    pub result: StaticValueDomain,
    pub input_fingerprint: InputFingerprint,
    pub module_binding_fingerprint: Option<ProductFingerprint>,
}
```

and explicitly describes it as a **source-independent executable owner**.

This concept should be retained and generalized rather than replaced.

### 4.3 Current IR limitations

Current `OperationalNode` covers:

- constants;
- parameters/locals;
- static constant reads;
- unary/binary operations;
- static-definition applications;
- static construction;
- member projection;
- `if`;
- sequences;
- tuples;
- blocks;
- `return`.

It does not yet fully model the general static-call subset required by TDR-0100, including all of:

```text
ordinary callable invocation
match
while
for
break / continue
non-escaping closures
closure application
throw
static type tests
generalized specialized call authority
```

### 4.4 Current program ownership is still static-definition-shaped

`StaticBodyId` currently wraps `DeclarationId`, and existing nested applications primarily model static definitions.

General callable execution must extend this ownership model to exact callable identity without regressing existing type/static-definition semantics.

The target should support a canonical owner concept able to distinguish two different selectors/callables on one declaration owner.

---

## 5. Semantic authority pipeline

The required pipeline is:

```text
source syntax
    ↓
ordinary name resolution
    ↓
ordinary type checking / generic inference
    ↓
ordinary member / module-function / trait / impl resolution
    ↓
associated-type and result normalization
    ↓
exact checked call product
    ↓
static eligibility authorization
    ↓
canonical source-independent static call IR
    ↓
explicit static evaluation machine
```

Every arrow is an ownership boundary.

### 5.1 Name resolution happens first

A bare name or qualified path must already have its ordinary semantic meaning.

Static lowering does not decide whether:

```telos
f(...)
```

means a local value call, module function, implicit receiver send, imported binding, or some other language form.

### 5.2 Generic inference happens first

Static lowering does not infer type/value parameters from argument expressions.

It consumes the final checked substitutions or a deliberately symbolic specialization product.

### 5.3 Dispatch happens first

For an operation such as:

```telos
receiver.member(arg)
```

the checker owns:

- selector identity;
- candidate lookup;
- access;
- conditional applicability;
- conformance/witness selection;
- exact callable identity.

The static evaluator consumes the selected result.

### 5.4 Associated normalization happens first

If execution depends on an associated output such as:

```text
<ProductKind evidence>::Output
```

the checked semantic product must retain the selected evidence/binding. The evaluator does not re-run open-world conformance search.

### 5.5 Static authorization happens after ordinary meaning is known

Only once the exact ordinary call is known does static evaluation decide whether that call is executable under the static subset and `const` boundary.

This ordering prevents syntax-driven semantic divergence.

---

## 6. Canonical checked call product

The implementation needs one canonical static-call authority product.

The exact Rust names may vary, but the semantics should be equivalent to:

```rust
pub struct CanonicalCheckedStaticCall {
    pub target: StableOrSessionCallableRef,
    pub dispatch_side: DispatchSide,
    pub specialization: CanonicalStaticSpecialization,
    pub evidence: CanonicalStaticEvidence,
    pub arguments: Box<[CanonicalCheckedCallArgument]>,
    pub result: CheckedStaticCallResult,
    pub execution: StaticExecutionAuthority,
}
```

### 6.1 Target

The target is the exact callable selected by ordinary checking.

Session-local form may use `CallableId`. Persistent form uses `StableCallableRef` or equivalent stable identity.

A declaration ID alone is insufficient when one owner has multiple selectors or dispatch sides.

### 6.2 Specialization

`CanonicalStaticSpecialization` carries execution-relevant substitutions such as:

```text
type parameters
static value parameters
pack/row parameters where executable semantics need them
receiver specialization
owner specialization
```

It contains only canonical semantic terms. Query-local inference variables must be closed or represented as explicitly symbolic residual inputs before publication.

### 6.3 Evidence

The call product retains proof/evidence needed to execute the already-selected operation, for example:

```text
selected conformance
selected requirement witness
nested conformance evidence
associated type bindings
lexical assumed evidence
conditional implementation proof
```

The evaluator need not understand every proof rule. It needs enough canonical information to:

1. identify the already-selected executable body;
2. bind any execution environment that body requires;
3. preserve dependency identity.

### 6.4 Arguments

Arguments are aligned to the callable's canonical parameter shape after ordinary argument checking.

Static IR should not depend on reconstructing source labels, spreads, or parser layout once checking has produced the canonical argument mapping.

Source-range information may be retained separately for diagnostics.

### 6.5 Result

The checked result records the exact ordinary result contract after specialization.

Static execution returning a value inconsistent with that result is a compiler invariant failure, not a new inference opportunity.

---

## 7. Operator, accessor, and sugar lowering

### 7.1 No syntax-authorized primitives

This is invalid architecture:

```text
source `a + b`
    ↓
OperationalNode::Binary(Add)
    ↓
built-in integer/number addition
```

unless the checker has already established that the selected call is the canonical const-native operation represented by that node.

### 7.2 Correct lowering

The correct model is:

```text
source `a + b`
    ↓
ordinary checked call selection
    ↓
exact callable identity
    ↓
static authorization
       ├─ const-native registry hit
       │      ↓
       │   primitive static operation
       │
       └─ Telos-bodied eligible callable
              ↓
           static Call
```

The same rule applies to:

- unary operators;
- subscripts;
- getters;
- setters where static semantics permit them;
- callable sugar;
- interpolation conversion;
- protocol/capability syntax.

### 7.3 Specialized intrinsic IR is allowed after authorization

The canonical static IR may use compact nodes such as `StaticBinaryOp::Add` for performance if and only if the lowering records that the checker-selected exact callable authorized that semantic operation.

An optimized node is therefore a **lowered semantic operation**, not a source-syntax interpretation.

---

## 8. Static eligibility query

The canonical query is conceptually:

```text
callable_static_program(callable, relevant semantic world)
    -> Eligible(CanonicalStaticProgram)
     | Blocked(BlockingSite)
     | other preserved semantic terminal state where applicable
```

### 8.1 Lowering and eligibility are one authority boundary

A callable is statically eligible if its checked body can be lowered completely into the static subset.

Therefore the lowering operation itself should report the first canonical blocker rather than building a partially executable program and hoping the evaluator discovers unsupported syntax later.

### 8.2 Blocking site

A blocking product should carry:

```rust
struct BlockingSite {
    callable: CallableIdentity,
    construct: BlockingConstruct,
    source_site: OptionalSourceProvenance,
    call_chain: Box<[CallableIdentity]>,
}
```

Representative constructs:

```text
class instance allocation
field mutation
escaping closure
mutable closure capture
Dynamic send
inexact dispatch
non-const native
try/catch
fiber/yield/await
runtime module binding read
cross-package non-const call
unresolved required proof
```

### 8.3 Declared `const`

A declared `const` requests eligibility eagerly at its definition.

Failure produces the normative `const.body-not-static` family of diagnostics with the canonical blocking chain.

### 8.4 Inferred helper

An undeclared callable may be queried lazily when reached by a static call inside the same package.

Its eligibility is implementation metadata, not public source API.

---

## 9. Static call graph and recursion

### 9.1 Graph nodes

The static call graph uses exact callable identities, not names or declaration owners.

Two selectors on the same owner are different nodes.

### 9.2 Edges

An edge exists when a checked static program contains an authorized static call to another Telos-bodied callable.

A `const native` operation is a terminal authorized operation, not a Telos-body graph node unless the implementation needs a uniform pseudo-node for diagnostics.

### 9.3 SCC eligibility

Mutual recursion uses a greatest-fixpoint eligibility analysis over strongly connected components.

Conceptually:

```text
start each member provisionally eligible
remove members with local blockers
remove members whose required outgoing call is blocked
repeat to fixpoint
```

An SCC containing only recursive call edges and otherwise legal static constructs is eligible.

### 9.4 Runtime recursion versus eligibility recursion

Eligibility graph analysis answers:

> “May these bodies participate in static execution?”

Actual evaluation separately detects call cycles by invocation key:

```text
callable identity
+ canonical receiver
+ canonical arguments
+ specialization/evidence environment
```

Same callable with changing arguments is not automatically a cycle.

---

## 10. Canonical static IR

### 10.1 Program ownership

A general callable program should be owned by exact callable identity.

The implementation may keep `CanonicalStaticProgram` as the common container for both static definitions and callables, but owner identity must distinguish them unambiguously.

One possible internal design is:

```rust
enum StaticProgramOwner {
    StaticDefinition(StableOrSessionDeclarationRef),
    Callable(StableOrSessionCallableRef),
}
```

Another is separate wrapper types over one shared program body.

The choice is implementation-local; artifact identity remains exact and stable.

### 10.2 Minimum node set

The general static subset requires canonical nodes equivalent to:

```text
Constant
ReadParameter
ReadReceiver
ReadLocal
WriteLocal
ReadStaticConstant

AuthorizedPrimitive
Call
Closure
ApplyClosure

StaticConstruction
MemberProjection

If
Match
While
For

Break
Continue
Return
Throw

Sequence
Tuple
Record/Pack construction as needed
TypeTest

Block
```

Not every construct needs a separate node if a lower canonical form is cleaner, but source semantics must remain recoverable without source AST.

### 10.3 Program-local tables

Large semantic products should be factored into program-local canonical tables rather than duplicated into every node:

```text
call table
type-test plan table
pattern/match table
constructor table
stable constant-read table
optional diagnostic source map
```

Operational nodes can refer to deterministic local ordinals.

### 10.4 No source identity in executable meaning

Canonical executable meaning excludes:

```text
AST node IDs
ExpressionId
BindingId when only query-local
source byte offsets
file paths
diagnostic strings
query execution order
raw CallableId / TypeId / StaticValueId in persistent form
```

Session programs may temporarily use local IDs internally; artifact projection must relocate them.

---

## 11. Static evaluator machine

### 11.1 Explicit frames

General callable execution uses an explicit frame stack.

Conceptually:

```rust
struct StaticCallFrame {
    program: Arc<CanonicalStaticProgram>,
    receiver: Option<EvalSlot>,
    locals: Vec<Option<EvalSlot>>,
    specialization: StaticSpecializationEnvironment,
    evidence: StaticEvidenceEnvironment,
    return_continuation: ...,
    memo_key: Option<StaticCallKey>,
    cost_at_entry: StaticCost,
}
```

The concrete structure may be optimized, but host-language recursion must not be the semantic call stack.

### 11.2 Evaluation slots

Evaluator-local slots distinguish:

```rust
enum EvalSlot {
    Value(StaticValueRef),
    Residual(StaticResidualRef),
    Closure(StaticClosureId),
}
```

A closure is evaluator-local state. It is not a `StaticValueData` variant.

### 11.3 Receiver

A static instance method on `data`/enum receives the static data/variant value as `self`.

A class-side static call receives the static class/type value required by the class-side semantic model.

A class instance can never enter this path because class instances are not static values.

### 11.4 Locals

`let mut` inside a static body is evaluator-local mutable state.

It must not mutate:

- runtime fields;
- module runtime bindings;
- static values already interned in `StaticValueStore`.

Assignment updates the frame-local slot.

### 11.5 Control flow

`return`, `break`, `continue`, and `throw` are evaluator control outcomes, not user values.

They should be represented by internal machine continuations/outcomes rather than smuggled through static values.

---

## 12. Function-valued arguments and closures

### 12.1 Allowed closure form

A static call may receive:

- a non-escaping closure literal; or
- an exact reference to a static-eligible callable,

where allowed by the normative function-argument rule.

### 12.2 Closure representation

An evaluator-local closure contains:

```text
canonical body/program reference
parameter layout
captured evaluator slots
creation frame depth / lifetime marker
```

### 12.3 No escape

A closure may not:

- be returned as the result of static evaluation;
- be inserted into `StaticValueStore`;
- be stored inside static data/record/tuple/sequence values;
- outlive the root static evaluation.

### 12.4 Mutable capture

Capture of evaluator-local mutable state by a closure is forbidden when the normative static subset says so.

Prefer rejecting this at lowering/eligibility rather than discovering it only during execution.

---

## 13. Static `throw`

### 13.1 Semantic result

Reaching an allowed `throw` ends static execution with:

```text
Invalid(StaticRaise)
```

The runtime exception object is not allocated.

### 13.2 Canonical raise product

Lowering should retain the already-resolved exception constructor/call shape needed for diagnostics.

Conceptually:

```rust
StaticRaise {
    exception_constructor: CanonicalCallableOrConstructorRef,
    arguments: Box<[StaticRaiseArgument]>,
}
```

This must be narrower than “execute arbitrary class construction”.

### 13.3 Argument evaluation

Static diagnostic arguments may be evaluated according to the normative rule. Any non-static portion is represented conservatively in the diagnostic product; it is not permission to execute arbitrary runtime behavior.

---

## 14. Residual static calls

### 14.1 When residualization is valid

Generic static computation may encounter an exact callable with symbolic inputs.

For value-returning calls where the language permits residualization, represent:

```text
ResidualCall {
    callee,
    canonical symbolic arguments,
    specialization/evidence dependencies
}
```

### 14.2 Opaque meaning

The residual is opaque.

The evaluator must not symbolically unfold the callee body merely because it has source/static IR.

This avoids:

- code explosion;
- unstable simplification;
- accidental dependence on source body presentation;
- unsound reasoning across unresolved dispatch/evidence.

### 14.3 Re-specialization

When all required inputs become closed, specialization re-attempts the ordinary authorized static call using the retained canonical target/evidence.

### 14.4 Type-returning calls

Where the normative spec requires a `Type`-returning call in a type position to reduce fully, a remaining residual is a compile-time diagnostic rather than a publishable type term.

---

## 15. Trait-bound and conditional calls

### 15.1 Symbolic receiver

A trait-bound or conditional call whose receiver/evidence is not yet exact remains unresolved/residual according to the ordinary semantic product.

The static evaluator does not select a speculative witness.

### 15.2 Exact specialization

After specialization provides exact receiver and conformance evidence, ordinary semantic authority selects the exact witness.

The resulting selected witness then follows ordinary static-call eligibility and cross-package `const` rules.

### 15.3 Proof-terminal preservation

The following outcomes remain distinct:

```text
Applicable / Proven
NotApplicable / Refuted
Unknown
Blocked
Dynamic
Cancelled
BudgetExceeded
InternalFailure
```

Only `NotApplicable` means “continue as though this candidate is absent.”

No static lowering path may convert an unresolved proof state into:

- dynamic dispatch;
- message miss;
- `doesNotUnderstand`;
- a different fallback candidate;
- successful eligibility.

---

## 16. `const native` boundary

This architecture defines where `const native` plugs into the call system; the detailed primitive-kernel catalog may live in a dedicated companion architecture.

### 16.1 Authorization key

The registry is keyed by exact callable identity.

Conceptually:

```rust
ConstNativeRegistry:
    CallableId/StableCallableRef -> ConstNativeOperation
```

An operator token or runtime intrinsic enum is not sufficient authorization.

### 16.2 Shared semantics

A `const native` operation must use a deterministic semantic implementation shared with the runtime path or otherwise proven to satisfy exact static/runtime agreement.

### 16.3 No host native calls

The evaluator never invokes an arbitrary runtime native function pointer.

It invokes only the registered static implementation for the exact selected callable.

### 16.4 Universe validation

The canonical Universe build validates both directions:

```text
every `const native` declaration has a registered static operation
every registered static operation names the intended `const native` declaration
```

Mismatches fail the build.

---

## 17. Memoization, cycles, and deterministic budgets

### 17.1 Memo key

A semantic memo key includes every execution-relevant input:

```text
exact callable identity
receiver, if any
canonical static arguments
specialization environment
evidence environment where it changes execution
```

### 17.2 Closures and memoization

Calls with evaluator-local closure values may require memoization to be disabled or use a closure-independent proof that the key is stable.

Do not hash process-local closure arena IDs into persistent semantic cache identity.

### 17.3 Cost replay

A memoized result stores its semantic cost: logical fuel, semantic bytes, residual nodes, and the maximum additional call depth reached within the scope.

On a hit, the evaluator charges the recorded cost atomically before returning the result. The depth check adds the recorded relative peak to the caller's current depth, then leaves active depth unchanged.

Warm builds must not succeed under a budget that would fail cold merely because the body was memoized.

Only query-pure scopes are eligible for memoization. The evaluator compares the query-budget activity marker at scope entry and exit. If semantic query work changes that marker, the evaluator does not retain the result for replay; query work has its own budget policy and may be reset or charged differently from static execution.

### 17.4 Separate meters and shared root

QueryBudget continues to bound semantic-query work such as steps, type relations, and SCC iterations. StaticEvalBudget separately bounds guest execution with logical fuel, semantic bytes, residual nodes, and active/peak static call depth. Each meter accounts for its own work.

One StaticEvalBudget belongs to one root evaluation. Direct static calls use it in the current evaluator; nested evaluator instances receive that same meter for the duration of their work. An independent root evaluation starts with a fresh meter. A chain of nested static calls therefore shares limits for fuel, value shape, residual nodes, and call depth.

Fuel measures logical guest work. Guest-node evaluation and operations with work proportional to their inputs receive charges. Scheduling, diagnostic bookkeeping, and wall-clock time do not determine fuel charges. Cancellation checks remain active independently of the fuel count.

`StaticEvaluator::static_metrics` reports fuel, semantic bytes, residual nodes,
peak call depth, memo hits, replayed fuel, and executed native-operation fuel. Setting
`TELOS_STATIC_EVAL_METRICS` prints these counters for static constants during
semantic session analysis.

The parse-kernel static-budget reproducer with a 65-byte path used 24,992 fuel,
8,774 semantic bytes, no residual nodes, and a peak call depth of 7 in the
November 2026 development build. The default limits are 1,000,000 fuel,
64 MiB in semantic bytes, 10,000 residual nodes, and call depth 1,024. This
measurement describes that fixture and cost model, not a general input limit.

### 17.5 Memory budget

Semantic-byte accounting uses semantic shape:

```text
big-integer limbs
string/symbol/bytes contents
structural value elements
closure/frame shape only if a future policy includes it
```

Residual-node count and static call depth use separate counters.

Host allocator overhead is not part of the budget identity.

The model accounts for a value node and its immediate shape; it does not recursively recount every child reachable from a value. Reused canonical children therefore do not make a parent charge depend on the full history or allocation layout of the graph.

### 17.6 Implementation status

Under checkpoint `SEMA010.C1` (Plan `SEMA010.C1.P1`), the static-evaluation budget architecture is implemented and certified:
1. **Metered Execution & Bounds**: All guest execution, loops, call steps, operational construction, and sequence expansions are deterministically metered against `StaticEvalBudget` (fuel, semantic bytes, residual nodes, call depth).
2. **Canonical Record Patterns**: Record pattern lookups exploit canonical field ordering (`FieldKey::canonical_cmp`) using $O(\log n)$ binary search with exact logarithmic fuel charging and cancellation checkpoints.
3. **Structural Reflection**: `StructuralReflectionProjector` is wired through `StaticEvalBudget` and `CancellationToken`. Every projection step verifies cancellation, shapes are resolved via logarithmic binary search, and all interned reflection values are precharged.
4. **Deterministic Memo Replay**: Replaying cached results verifies non-mutating capacity via `can_charge_cost(cost)`. When a memo replay would exceed limits, execution falls back to chronological cold execution, guaranteeing that memoized and cold runs yield identical `BudgetReport` failure dimensions.
5. **Zero-Clone Nested Evaluators**: Nested evaluators transfer parent memo and application tracking via `std::mem::take` with scoped restoration, eliminating unmetered heap map cloning.
6. **Unified Arithmetic Cost**: Source-AST and canonical operational evaluation share `charge_binary_operation`, ensuring representation-independent fuel and byte charges.
7. **Artifact Certification**: Source-denied provider packages (`parse-kernel`, `semver`, `measure`) compile and evaluate static callables with 100% provider source denial.

---

## 18. Artifact publication

### 18.1 One semantic program representation

A source-built declared `const` body is lowered to `CanonicalStaticProgram`.

Artifact publication serializes the semantic program.

Artifact loading reconstructs the same semantic program representation.

The evaluator does not have a “source mode” and a separate “artifact mode”.

### 18.2 Stable owner identity

Published callable programs use exact stable callable identity:

```text
StableCallableRef
    owner
    dispatch side
    selector
```

Declaration identity alone is insufficient.

### 18.3 Public entry lane

A public declared `const` callable is a cross-package entry point.

Its body is published as static IR and is eligible to be entered only when ordinary import/access/call semantics authorize the call.

### 18.4 Reachable helper lane

A public body may depend on non-public or inferred-static helpers.

Those helper programs may be transported as implementation dependencies.

Transport does not:

- export the helper;
- grant direct source entry;
- weaken access control;
- turn inferred eligibility into public `const`.

The helper is executable only along an already-authorized static call edge.

### 18.5 Project-only lane

Bodies needed only within one package/project remain private implementation artifacts and are not part of cross-package entry authority.

### 18.6 Source maps

Source provenance is optional diagnostic metadata separate from semantic program identity.

Source-free dependency execution must work without provider source files.

---

## 19. Semantic hashing and invalidation

### 19.1 Direct body hash

Each static body has a direct semantic hash over its own executable meaning.

It includes:

- canonical operations;
- stable referenced semantic identities;
- canonical constants embedded directly;
- call-site semantic target information that changes meaning.

It excludes:

- source ranges;
- file paths;
- comments/whitespace;
- diagnostic wording;
- query-local IDs;
- allocation order.

### 19.2 Transitive execution identity

A static result may depend on helpers whose own direct bodies can change while the caller's direct body text/IR remains unchanged.

Therefore direct body hash and transitive execution identity remain distinct, as specified by `.telosc`.

Recursive static-call components are hashed coherently as SCCs rather than through infinite recursive hash expansion.

### 19.3 Static-use records

A consumer records the execution identities actually consumed by its static results.

Incremental invalidation uses those semantic dependencies rather than source timestamps or provider-source presence.

### 19.4 No accidental API promotion

A helper's presence in a transitive execution hash does not make it public API. Fingerprint visibility and source visibility remain separate concepts.

---

## 20. Source-free execution

A dependency's provider source must not be required once its accepted artifact contains the necessary static body closure.

A valid source-free path is:

```text
provider source
    ↓ build
provider .telosc
    ├─ semantic interface
    ├─ STATIC_BODIES public entries
    ├─ reachable helper bodies
    └─ stable execution identities

consumer compile
    ↓
ordinary imported callable resolution
    ↓
stable const entry
    ↓
artifact-loaded CanonicalStaticProgram
    ↓
static execution
```

No stage reparses or semantically rechecks provider source.

Artifact validation replaces source trust at this boundary.

---

## 21. Interaction with static values

The evaluator produces and consumes the canonical value substrate defined by `static-value-architecture.md`.

It may store in `StaticValueStore`:

- primitive reduced values;
- structural products;
- data/variant values;
- sequences;
- packs;
- type-level values.

It may **not** store:

- frames;
- closures;
- residuals;
- control outcomes;
- source-expression handles.

A `Reduced` result is a static value.

A `Symbolic` result is evaluator/residual state and remains outside `StaticValueStore` unless a normative static value explicitly represents the symbolic entity.

---

## 22. Diagnostics architecture

Diagnostics should preserve the semantic authority that failed.

Representative classes:

```text
const.body-not-static
static.callee-not-const
static.escaping-closure
static.type-call-not-reduced
const.no-static-receiver
const.override-not-const
static raise diagnostics
budget/cancellation outcomes
blocked proof/certification outcomes
```

A diagnostic should report:

1. the static entry callable;
2. the call chain;
3. the exact blocking operation/callee;
4. relevant source spans when available;
5. whether the cause is a language error, unresolved proof, budget/cancellation, or compiler/artifact failure.

Do not flatten:

```text
Unknown
Blocked
Dynamic
Cancelled
BudgetExceeded
InternalFailure
```

into one “not const” message when the distinction matters for correction and soundness.

---

## 23. Query/database architecture

### 23.1 Canonical query

The final database should expose a query equivalent to:

```text
CallableStaticProgram(CallableIdentity)
```

that returns a canonical program or a preserved blocking/failure product.

### 23.2 Dependency inputs

The query depends on:

```text
checked callable body
canonical callable signature
selected call products
generic specialization facts
conformance/evidence products
static constant identities
constructor/type-test plans
const-native registry version/identity
relevant artifact imports
```

### 23.3 No AST dependency after lowering

Once a canonical program is published, evaluation does not require the AST.

Source provenance can remain attached for diagnostics but must not be necessary for executable meaning.

### 23.4 Incremental SCC publication

Eligibility results for mutually recursive components should be published coherently so that one member does not observe a stale mixture of pre- and post-invalidation eligibility for the same SCC.

---

## 24. Migration from current static-definition machinery

The repository already has useful foundations. Migration should extend them rather than fork them.

### 24.1 Preserve `CanonicalStaticProgram`

Use it as the common source-independent executable representation.

Generalize owner identity and node/table coverage.

### 24.2 Preserve checked-body authority

`CheckedStaticBody` already proves the right architectural pattern: evaluator-specific lowering consumes a frozen composition of ordinary semantic products.

General callable bodies should reuse the same principle, preferably through common checked-call/body product types rather than duplicating semantic indexes.

### 24.3 Generalize `CanonicalCheckedStaticApplication`

Current static-definition application rows already separate:

```text
operational application ordinal
```

from:

```text
exact checked target/signature/argument mapping
```

General calls should use an analogous or unified canonical table carrying exact callable identity, specialization, and evidence.

### 24.4 Remove direct syntax-to-primitive paths

Audit `StaticBinaryOp`, `StaticUnaryOp`, member projection, and other compact nodes.

Every optimized semantic operation must be traceable to an ordinary checked authority product.

### 24.5 Add missing control nodes

Add/lower the normative static subset:

```text
match
while
for
break
continue
call
closure
apply closure
throw
type test
```

without falling back to AST interpretation.

### 24.6 Switch evaluator entry points

Source static evaluation should enter the canonical program path first.

Once parity is proven, retire AST-only execution paths for semantics that canonical IR owns.

---

## 25. Implementation work decomposition

This architecture can be implemented in parallelizable units after normative gaps are closed.

### SC-A — Checked call projection

Deliver:

- exact call product;
- specialization/evidence projection;
- stable/session callable identity adapters;
- operator/accessor authorization through exact target.

### SC-B — Program ownership and IR

Deliver:

- callable owner identity;
- generalized call table;
- missing control/call nodes;
- stable canonical traversal/ordinals;
- optional source maps.

### SC-C — Eligibility and call graph

Deliver:

- blocking classification;
- SCC graph/fixpoint;
- eager declared-const checks;
- lazy same-package inferred helper checks;
- cross-package const boundary.

### SC-D — Evaluator frames

Deliver:

- call frames;
- receiver/parameter binding;
- locals and control flow;
- recursion/cycle keys;
- call-chain diagnostics.

### SC-E — Closures and raise

Deliver:

- evaluator-local closure arena;
- non-escape enforcement;
- mutable-capture rejection;
- static raise product.

### SC-F — Residual calls and specialization

Deliver:

- opaque call residual;
- stable residual identity;
- re-specialization;
- exact witness/call execution after closure.

### SC-G — Artifact publication

Deliver:

- `STATIC_BODIES`;
- stable callable refs;
- public/reachable-helper/project-only lanes;
- direct semantic hash;
- transitive execution identity;
- static-use records;
- source-free loader.

### SC-H — Agreement and determinism

Deliver:

- runtime/static pairs;
- cold/warm/memoized budget tests;
- source-free parity;
- incremental invalidation probes.

---

## 26. Required verification ladder

Do not validate the architecture only with synthetic evaluator unit tests.

Use progressively richer real Telos bodies.

### 26.1 Direct calls

```telos
const fn cells(rows: Int, columns: Int) -> Int {
    rows * columns
}

const n = cells(rows: 2, columns: 3)
```

Proves:

- module-function call identity;
- argument binding;
- primitive authorization;
- return.

### 26.2 Data receiver

```telos
data Layout { RowMajor ColumnMajor }

impl Layout {
    const stride(rows: Int, columns: Int) -> Int { ... }
}
```

Proves exact static data receiver dispatch.

### 26.3 Loop and mutation

Use exact Rational normalization/GCD-style code.

Proves:

- `while`;
- local mutation;
- `%`;
- floor division;
- control flow.

### 26.4 Recursion and match

Use recursive Dimension/data algorithms.

Proves:

- recursive calls;
- variant match;
- changing-argument recursion;
- data construction.

### 26.5 Generic specialization

Use `LinearUnit<K>` or another generic static method.

Proves:

- exact substitution;
- specialized result type;
- generic body reuse.

### 26.6 Trait/conformance evidence

Use a call whose implementation depends on exact conformance and associated output.

Proves:

- evidence transport;
- selected witness execution;
- associated normalization;
- no second proof search in the evaluator.

### 26.7 Cross-package const

Provider exposes public `const`; consumer performs a new static computation.

Proves:

- `STATIC_BODIES`;
- stable callable identity;
- package boundary;
- artifact-loaded program.

### 26.8 Reachable private helper

Public `const` calls a private/inferred helper.

Consumer source cannot name helper directly, but source-free static execution succeeds through the authorized edge.

### 26.9 Incremental body change

Change a consumed helper body.

Expected:

- consumer static result invalidates according to transitive execution identity;
- unrelated source-only change does not.

---

## 27. Negative verification

The architecture is unsound unless these cases fail for the right reason.

### 27.1 Dynamic dispatch

A call whose target is `Dynamic` never enters static execution.

### 27.2 Unresolved conditional applicability

`Unknown` or `Blocked` applicability never falls through to another candidate or runtime DNU.

### 27.3 Cross-package non-const

A foreign callable that is otherwise eligible but not declared `const` produces `static.callee-not-const`.

### 27.4 Non-const native

A runtime native without registered static authorization never executes at compile time.

### 27.5 Escaping closure

Returning or storing an evaluator closure produces `static.escaping-closure`.

### 27.6 Runtime module binding

Reading a runtime `let`/`let mut` module binding from static execution is rejected.

### 27.7 Inexact type-position call

A required Type-valued call that remains residual fails with the normative diagnostic.

### 27.8 Budget determinism

Cold, warm, and memoized runs with the same deliberately insufficient budget all end with equivalent `BudgetExceeded` results.

---

## 28. Performance requirements

### 28.1 One-time lowering

Canonical lowering should be memoized by semantic body identity and dependencies.

Evaluation must not reconstruct static IR per invocation.

### 28.2 Program sharing

Recursive and repeated calls share `Arc<CanonicalStaticProgram>` or equivalent immutable program ownership.

### 28.3 Compact call ordinals

Operational nodes should reference program-local call entries by compact ordinals where practical.

Persistent artifact encoding maps those entries to stable semantic identities.

### 28.4 Avoid proof re-solving in hot execution

Evidence transport is not only a soundness requirement; it prevents repeated conformance/inference work in recursive static algorithms.

### 28.5 Bounded evaluator state

All loops, recursion, residual growth, and structural allocations are charged to deterministic budgets.

No evaluator feature may bypass cancellation.

---

## 29. Ownership boundaries with adjacent architectures

### Static Value Architecture owns

- canonical reduced values;
- structural/data value interning;
- exact-value/type bridge;
- materialization.

### Const Native Architecture owns

- admitted operation catalog;
- shared deterministic kernels;
- runtime/static primitive adapters;
- Universe registry validation.

### Static Artifact Architecture owns

- concrete wire schema;
- section tags/versions;
- portable stable identities;
- hashing codec;
- reader/writer validation details.

This document owns how call semantics depend on those systems, not their internal implementation.

---

## 30. Deferred topics

This architecture does not settle:

- authored `const` trait requirements;
- trait-object static dispatch;
- arbitrary class-instance methods in static evaluation;
- arbitrary runtime reflection;
- unrestricted closure values;
- compile-time I/O or effects;
- transcendental Float const execution without a shared deterministic kernel;
- partial evaluation of `Dynamic`;
- symbolic unfolding of opaque residual calls;
- numeric suffix literal syntax.

Those require separate normative decisions.

---

## 31. Completion criteria

The static-callable architecture is implemented when all of the following are true:

1. every general static call consumes an exact ordinary checked target;
2. operator/accessor syntax cannot independently authorize primitive execution;
3. specialization and execution-relevant proof evidence survive lowering;
4. unresolved conditional/trait applicability cannot become miss/fallback/dynamic dispatch;
5. every eligible Telos body executes from canonical source-independent IR;
6. recursive calls use explicit evaluator frames and deterministic cycle keys;
7. loops, match, closures, `throw`, and static type tests required by the normative subset execute from that IR;
8. declared `const` bodies are checked eagerly and same-package helpers may be inferred lazily;
9. cross-package entry requires declared `const`;
10. public const bodies can execute source-free from `.telosc`, including required non-public helper bodies;
11. `const native` execution is authorized by exact callable identity and never invokes arbitrary host natives;
12. memoized and cold execution have equivalent budget behavior;
13. static/runtime agreement tests pass for representative operations;
14. incremental invalidation follows consumed static execution identities rather than source presence;
15. real package workloads such as `measure` execute Rational, Dimension, generic unit, conformance, and associated-output static computations without compiler-owned domain special cases.

At that point Telos has one coherent static callable machine: ordinary semantic analysis selects meaning once, canonical IR preserves it, and the static evaluator executes that meaning deterministically across source, incremental, and artifact-backed builds.
