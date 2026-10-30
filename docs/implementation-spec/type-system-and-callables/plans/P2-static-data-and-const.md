# P2 — Static data and the `const` contract

| Field | Value |
|---|---|
| Plan | P2 |
| Phases | 2b (per-value static `data`; static terms leave the type store), 7 (the `const` contract) |
| Depends on | Phase 2b: P1 phase 1 (T2, T5, T6). Phase 7: phase 2b, P3 (module functions, for `const fn`), P5 (static `is` and type patterns share the membership plans) |
| Unblocks | P1 phase 3 (static `Kind` values), P4 phase 4 (static data for `Kind`, `TypeShape`, `Argument`), P4 phase 5 (`const native` protocol registration) |
| Normative authority | [Static Evaluation](../../../specs/static-evaluation.md) §1–§20; [`type.data`](../../../specs/typing/type/type.data.md) T0850–T0875; [`type.static-value`](../../../specs/typing/type/type.static-value.md) T0250–T0264; [Source Declarations](../../../specs/source-declarations.md) §1 (modifier order); [`.telosc`](../../../specs/compiler-artifacts/telosc.md) "Static bodies for `const` callables"; [Data Objects](../../../specs/objects/data-objects.md); [Type Members](../../../specs/type-members.md) (associated `data`) |
| Decisions | [TDR-0098](../../../decisions/accepted/0098-static-data-is-decided-per-value.md), [TDR-0100](../../../decisions/accepted/0100-const-is-the-static-call-contract.md), [TDR-0101](../../../decisions/accepted/0101-classifiers-are-proper-types.md) §1 (vocabulary) |
| Draft input | [static-data-and-const-contract.md](../static-data-and-const-contract.md) |
| Shared decisions | [README](../README.md) AD-1, AD-2, AD-8, AD-9, AD-10 |
| State | [implementation-state.md](../implementation-state.md) §2, §3 |

## 1. Objective

Phase 2b: a data construction is a static value exactly when its constructor is static-eligible and every argument is static. `type data` disappears into `data`. The type store holds no static terms: static values live in the static-value store, and types refer to them by id.

Phase 7: static evaluation can call Telos-bodied callables under one checked contract. Eligibility is inferred inside a package and declared (`const`) across packages. `const native` operations run shared lower-level primitive kernels at compile time and at runtime. Declared `const` bodies are published as static IR in `.telosc`; semantic body hashes enter the public API fingerprint, while source provenance is carried separately.

## 2. Scope

**Owns**

- `telos-semantic`: `TypeData`/`StaticArgument`/`KindData::StaticDomain` cleanup; `TypeData::Exact`; static membership of values; data construction in the evaluator; materialization of static data; the eligibility query; static calls, closures, raise, memo, budget memory meter; the `const native` authorization registry and semantic adapter; static-call residuals; the `type.value-function` lint.
- `telos-ast`: retirement of `type data`; the `const` declaration modifier; generic value arguments that are calls or qualified data constructions.
- `telos-type-meta` and `telos-compiler-artifact`: metadata and graph codecs without static terms; the `STATIC_BODIES` section; static-use records.
- `telos-core`: runtime native adapters of the admitted operations call the shared lower-level kernels; materialization of static data and `Option` values; runtime overlay arguments.
- `telos-const-kernel` (or an existing equivalent lower-level crate): deterministic pure primitive kernels shared by the semantic evaluator and VM adapters; it has no dependency on semantic/session/runtime identity or values.
- Universe: `const native` on admitted operations; rewrite of `type data` users; `numerics.special` stays non-`const`.

**Does not own**

- Classifier elaboration and kinds (P1). P2 deletes P1's legacy bridge (P1 §5.6) because it deletes the legacy terms.
- The type-value protocol natives (`|`, `&`, `kind`, …). P4 registers them in the registry this plan builds.
- Module-function syntax and lowering (P3); P2 consumes `const fn`'s `FunctionDef.is_const`.
- The membership plan algebra (P5); P2's static `is` calls the static path of P5's kernel.
- `const` trait requirements; a shared transcendental kernel (deferred by TDR-0100).

## 3. Normative requirements traced to tasks

| Requirement | Source | Task |
|---|---|---|
| A construction is static iff the constructor is eligible and the arguments are static | TDR-0098 §1, SE §3, T0260 | T4, T9 |
| `type data` retired (`data.retired-type-data`) | TDR-0098 §2 | T3 |
| Static data materializes lazily as ordinary immutable instances | TDR-0098 §2, SE §12 | T4 |
| Class types and mutable collections have no static inhabitants | TDR-0098 §3 | P1 T5 (diagnostic), T2 (membership) |
| Static values leave the type store; `exact(v)` is the singleton type | TDR-0098 §5 | T2 |
| Static subset; exact resolution | SE §15.1, §15.2 | T8, T9 |
| Inferred within a package, declared across (`static.callee-not-const`) | SE §15.3, SE-CONST-BOUNDARY | T8 |
| Declared `const`: legal targets, `const.body-not-static`, `const.no-static-receiver`, `const.override-not-const`, modifier order | SE §15.4, Source Declarations §1 | T7, T8 |
| Runtime calls stay ordinary (T0259) | SE §15.5 | T9 (no runtime change) |
| CONST-AGREEMENT; admitted `const native` set; no host natives | SE §16, T0262, SE-NO-HOST-NATIVES | T10, T15 |
| Function arguments; no closure escapes | SE §17 | T9 |
| Static raise | SE §18 | T9 |
| Opaque residual calls; `Type`-returning calls must reduce; `type` vs `const fn`; `type.value-function` | SE §19, T0264, SE-OPAQUE-RESIDUAL | T11, T13 |
| Memo and budget determinism; memory meter | SE §9, §10, SE-DETERMINISTIC-BUDGET, T0263 | T9, T15 |
| Static IR publication, fingerprints, static-use records | SE §13, `.telosc` "Static bodies" | T12 |

## 4. Current state (verified 2026-10-30)

| Concern | Anchor | Fact |
|---|---|---|
| Static values | [`telos-semantic/src/static_value/store.rs:263`](../../../../telos-semantic/src/static_value/store.rs) | `StaticValueData { Unit, Bool, Char, Int, Float, String, Symbol, Type(TypeId), StaticTerm(TypeId), Tuple, Sequence, Record, Data, Variant, Pack }`; errors `NonProperType`, `ProperTypeAsStaticTerm` (`:298`) |
| Static terms in types | [`telos-semantic/src/types/store.rs:270`](../../../../telos-semantic/src/types/store.rs)–`:278` | `TypeData::ConstInt(StaticInt)`, `TypeData::StaticData(AlgebraicStaticTerm)`, `TypeData::StaticDomainForm { domain }` (`:217`) |
| Static domains | `store.rs:287`, `:302`, `:317`, `:349` | `StaticDomainData { ConstInt, Nominal, Associated }`, `AlgebraicStaticTerm`, `StaticArgument { Term(TypeId), RecordRow, DynamicType }`, `AlgebraicStaticConstructorData`; `TypeStore` fields `static_domains`, `static_constructors`, `const_int_domain` (`:487`–`:490`); `StaticDataFormationError` (`:186`) |
| Kind of static terms | [`telos-semantic/src/types/kind.rs:25`](../../../../telos-semantic/src/types/kind.rs) | `KindData::StaticDomain(StaticDomainId)`, 40 uses in 19 files |
| `type data` parsing | [`telos-ast/src/parser.rs:1538`](../../../../telos-ast/src/parser.rs) (`parse_type_data`); [`telos-ast/src/ast.rs:297`](../../../../telos-ast/src/ast.rs) (`AlgebraicPhase`) | a separate declaration category |
| `type data` users | 6 `.telos` files (`telos-core/tests/core/typing_integration/sources/rows/*.telos`, `telos-core/tests/integration/server/**`, `telos-lsp/tests/fixtures/semantic/*`), 12 Rust test files; Universe's four `intrinsic type data` are removed by P1 T10 | migration set |
| Evaluator | [`telos-semantic/src/static_eval/machine.rs:341`](../../../../telos-semantic/src/static_eval/machine.rs) (`StaticEvaluator`), `:512` (`SavedFrame`), `:640` (`Work`), `:56` (`StaticArgument { Kinded, Value, Residual }`) | explicit work stack; frames are saved by value; application memo `BTreeMap<StaticApplicationKey, StaticMemoResult>` |
| Static IR | [`telos-semantic/src/static_definition.rs:82`](../../../../telos-semantic/src/static_definition.rs) (`OperationalNode`), `:151` (`CanonicalStaticProgram`); codec [`telos-compiler-artifact/src/semantic/operational.rs`](../../../../telos-compiler-artifact/src/semantic/operational.rs) | covers constants, parameters, locals, unary/binary ops, static applications, constructions, member projection, `if`, sequences, tuples, blocks, `return`; no `match`, loops, calls, closures, or `throw` |
| Static authorization | [`telos-semantic/src/static_intrinsic.rs:43`](../../../../telos-semantic/src/static_intrinsic.rs) | `StaticIntrinsicRegistry` keyed by `CallableId`, one operation `NumberAdd` |
| Runtime intrinsic ids | [`telos-native-meta/src/primitive.rs:55`](../../../../telos-native-meta/src/primitive.rs) | `NativeIntrinsicId { BoolAnd, BoolOr, BoolNot }` — not the key for `const native` |
| Budget | [`telos-semantic/src/types/outcome.rs:61`](../../../../telos-semantic/src/types/outcome.rs) | `QueryBudget` steps/pairs/SCC/depth/notes/residual nodes; no memory meter; default `max_steps: 10_000` |
| Queries | [`telos-semantic/src/db/key.rs:202`](../../../../telos-semantic/src/db/key.rs) | per-callable queries `CallableBody`, `CallableEffects`, `CallableControl`, `CallableTermination`; no SCC utility for call graphs (the scheduler only budgets SCC rounds, `outcome.rs:140`) |
| Generic value arguments | `parser.rs:2393` (`is_value_generic_argument_ahead`) | only literals and negated numbers |
| Modifiers | `parser.rs:349` (`ParsedModifiers`) | visibility, implementation, `primitive`; no `const`; `const` at statement start is a binding (`:1548`), and in member position a const field (`:4815`, `:4898`) |
| Metadata | [`telos-type-meta/src/type_node.rs:227`](../../../../telos-type-meta/src/type_node.rs) (`StaticArgumentRef`), `:245` (`StaticDataRef`), `:264`–`:265`; [`kind.rs:11`](../../../../telos-type-meta/src/kind.rs) (`StaticDomainRef`); [`static_value.rs:34`](../../../../telos-type-meta/src/static_value.rs) (`StaticValueNode`) | static terms mirrored as type nodes |
| Runtime overlay | [`telos-core/src/typing/overlay.rs`](../../../../telos-core/src/typing/overlay.rs) (`RuntimeStaticArgument::Term`), [`typing/inspect.rs:239`](../../../../telos-core/src/typing/inspect.rs) | |
| Lowering of constants | [`telos-core/src/modules/semantic_lowering.rs:1931`](../../../../telos-core/src/modules/semantic_lowering.rs) (`project_static_constants`) | materialization descriptors already exist |
| Runtime `Int` | [`telos-core/src/value/mod.rs:32`](../../../../telos-core/src/value/mod.rs) (`normalize_bigint`), `heap/object.rs:188` (`LargeInt`) | unbounded, like `StaticInt`; agreement is achievable |
| `Option` | [`packages/universe/src/option.telos:18`](../../../../packages/universe/src/option.telos) | `native data Option<T> { Some(_ value: T)  None }`; each construction is eligible only when its canonical constructor is static-eligible and all arguments are static; immediate runtime representation alone does not establish static eligibility |

## 5. Target architecture

### 5.1 Types refer to static values (phase 2b)

```rust
// telos-semantic/src/types/store.rs
pub enum StaticArgument {
    /// A type-level entity of any kind (including pack representation nodes).
    Type(TypeId),
    /// A static value of the paired static-value store (AD-2).
    Value(StaticValueId),
    /// An unordered Record row argument.
    RecordRow(RecordRowId),
    /// `Boundary::Dynamic` as a generic argument (TLD §10).
    Dynamic,
}
```

`size_of::<StaticArgument>() == 8` (asserted in a unit test). `TypeData` loses `ConstInt`, `StaticData`, and `StaticDomainForm` and gains:

```rust
/// `exact(v)`: the singleton type of a static value. Kind `Type`.
Exact(StaticValueId),
```

`TypeStore` loses `static_domains`, `static_domain_to_id`, `static_constructors`, `static_constructor_to_id`, `const_int_domain`, their frozen-prefix fields, `StaticDomainId`, `AlgebraicStaticConstructorId`, `AlgebraicStaticConstructorData`, `AlgebraicStaticTerm`, `StaticDomainData`, and `StaticDataFormationError`. It gains:

```rust
/// Construction-time identity of the semantic type/static-value store pair.
pair_id: SemanticStorePairId,

/// Converts a static value reference into a type argument; rejects a foreign lineage.
pub fn value_argument(&mut self, values: &StaticValueStore, value: StaticValueRef) -> Result<StaticArgument, StorePairError>;
/// `exact(v)`.
pub fn exact(&mut self, values: &StaticValueStore, value: StaticValueRef) -> Result<TypeId, StorePairError>;
```

`SemanticStorePairId` is opaque and process-local. Create it when the paired semantic
stores are constructed and store it immutably in both `TypeStore` and
`StaticValueStore`. Keep `StaticValueStoreId` and `StaticValueRef { store, value }` for
concrete static-value ownership; the pair id is a separate compatibility check. Validate
in this order before inserting any id: (1) the reference's store id matches `values.id()`,
(2) `self.pair_id()` equals `values.pair_id()`, then (3) accept the value id. A paired
snapshot façade may own these checks. Independent standalone constructors, if retained for
tests, require explicit pairing and cannot become compatible through first use. Clones
that preserve lineage copy the pair id; independent worlds receive a fresh one. Frozen
prefix/snapshot forks preserve it only with the same lineage. Artifact relocation creates
a fresh pair and imports both graphs together. Pair ids are never serialized or included
in stable fingerprints.

The semantic snapshot/image constructor should allocate one fresh pair id and construct
both stores with it, for example through `SemanticStores::new()` or
`TypeStore::new_in_pair(pair)` / `StaticValueStore::new_in_pair(pair)`. Lower-level
standalone constructors may remain for utilities only when the pairing is explicit; an
ordinary semantic path must not allow unrelated stores to become compatible by whichever
store is passed first.

`StaticValueData` loses `StaticTerm(TypeId)`. `Type(TypeId)` accepts every type-level entity whose kind is a real kind (`Type`, `Row`, `Arrow`, `Bound`, `Parameter`), so `List` as a static value is `Type(id of List)` with classifier `TypeForm<Type -> Type>`. Packs of type-level entities keep P1's `TypePack(TypeId)`. The errors `NonProperType` and `ProperTypeAsStaticTerm` are deleted; a `PackRepr`-kinded id passed to `Type` is `StaticValueStoreError::PackRepresentationAsType`.

`KindData::StaticDomain` and P1's `legacy_term_classifier` are deleted. `argument_fits(Value(v), T)` (P1 §5.6) calls the new static membership function:

```rust
// telos-semantic/src/static_value/membership.rs (new, #![deny(missing_docs)])
/// `v ∈ T` for a closed static value (SE §7 proof mapping: proof, refutation, unknown).
pub fn static_value_in_type(values: &StaticValueStore, types: &mut TypeStore, hierarchy: &dyn TypeHierarchy, value: StaticValueRef, ty: TypeId) -> StaticMembership;
pub enum StaticMembership { Member, NotMember, Unknown }
```

Rules: `Int`/`Float`/`String`/`Symbol`/`Bool`/`Char`/`Unit` values by their canonical type and subtyping; `Data`/`Variant` values by nominal declaration and, for applied generic data, by their recorded type arguments; `exact(w)` by value identity (`v == w` as refs, which is canonical); unions and `Any`/`Never` structurally; class types `NotMember` (no static inhabitants); a type value `t` against `TypeForm<k>` by `kind_of(t) == k`. This is the static half of the membership kernel; P5 reuses it for static `is`.

### 5.2 `type data` and associated static domains

`type data D { … }` parses as `data D { … }` and emits `data.retired-type-data` (error) with the fix-it that deletes `type `. `AlgebraicPhase::Static` and `parse_type_data` are deleted. An associated `type data` member becomes an associated `data` member: `StaticDomainData::Associated { declaration, owner_arguments }` becomes the applied type `Applied { origin: Nominal(associated data declaration), arguments: owner_arguments }`, using the owner and placement checks of [Type Members](../../../specs/type-members.md) unchanged (`TypeMemberDomain` for those members points at the data declaration).

### 5.3 Static construction and materialization (phase 2b)

A constructor is **canonical** when it is a case of a `data`, `native data`, or `intrinsic data` sum, or the primary constructor of a product `data` that has no user constructor body. Canonical constructions with static arguments evaluate to `StaticValueData::Data`/`Variant` in phase 2b. A user constructor body is static-eligible only through the phase-7 eligibility query; until phase 7 lands, a static construction through a user constructor is `static.non-static-construction` (gap SG-P2-1) naming the constructor.

Materialization uses the existing descriptor path (`StaticConstantLoweringSpec`, `semantic_lowering.rs:1931`) extended by value form:

| Static value | Runtime value | Allocation |
|---|---|---|
| nullary variant of any data | `ValueTag::DataSingleton` / `AdtSingleton` immediate | none |
| `Option::None`, `Option::Some(x)` | immediate `None` / `Some` depth encoding (TDR-0077) over the materialized `x` | none beyond `x` |
| `Boundary::Dynamic` | `DataSingleton` of `Boundary` | none |
| other data/variant values | one immutable instance per materialized constant, shared by every load | one per constant |
| `Kind`, `Parameter`, `TypeShape`, `Argument` values | P4 (needs the runtime typing classes) | — |

### 5.4 Generic value arguments (phase 2b parse, phase 7 calls)

`is_value_generic_argument_ahead` (`parser.rs:2393`) also accepts, in this order:

1. a path `A(::B)*` followed by `(` whose first segment resolves later as a data type: a qualified data construction (`Shape::Vector(3)`) — parsed as an expression, phase 2b;
2. `Identifier(` with no `::`: a static call (`cells(rows: R, columns: C)`) — parsed as an expression with no trailing closure, phase 7 (T11);
3. `(` followed by a non-type token: a parenthesized static expression.

A bare qualified path without `(` (`Layout::RowMajor`, `Option::None`) still parses as a type form, because it is ambiguous with an exact-case type. Elaboration is classifier-directed (TLD §9): against a `TypeForm<_>` classifier it is the exact-case type; against any other classifier it is evaluated as a static expression through the existing `Work::EvaluateTypeForm` path (`machine.rs:642`). No spelling decides.

### 5.5 The `const` modifier (phase 7)

`ParsedModifiers` gains `is_const: bool` and `const_range: Option<SourceRange>`. Canonical order: visibility, `const`, implementation, `primitive` (Source Declarations §1); out of order is the existing modifier-order diagnostic. `MethodDef`, `GetterDef`, `IndexMethodDef`, and P3's `FunctionDef` gain `is_const` and `const_range`.

Disambiguation (one token of lookahead after `const`):

| After `const` | Meaning |
|---|---|
| `fn`, `native`, `intrinsic`, `primitive` | declaration modifier |
| at statement or member start: `Identifier` then `=` or `:` | const binding or const field (unchanged) |
| in a member body: `Identifier` then `(`, `->`, `<`, `{`, or `[` | const method / getter / index method |
| `@class` already parsed | class-side const method |

Checks at the declaration (checker, `CallableDefinition` query): `const` on an instance method of a class is `const.no-static-receiver`; an override of a `const` class-side method that is not `const` is `const.override-not-const`; `const native` outside the canonical Universe project is the existing native-placement diagnostic; `const native` without a registry entry fails the Universe build (T10).

### 5.6 Static IR is the only executable form of a static callable (phase 7)

Every static callable (declared `const` or inferred eligible) is executed from a `CanonicalStaticProgram`, never from its AST. Lowering a checked body to static IR *is* the eligibility check: a construct outside the static subset makes lowering return a `BlockingSite`. One query produces both:

```rust
// QueryKey::CallableStaticProgram(CallableId)  (telos-semantic/src/db/key.rs)
pub type StaticProgramResult = Result<Arc<CanonicalStaticProgram>, Arc<BlockingSite>>;

pub struct BlockingSite {
    /// The construct that leaves the static subset (SE §15.1).
    pub construct: BlockingConstruct,
    /// Where it is, in the callable that contains it.
    pub site: SourceRange,
    /// Static call chain from the queried callable to the blocked one.
    pub chain: Box<[CallableId]>,
}

pub enum BlockingConstruct {
    ClassInstantiation, FieldMutation, EscapingClosure, MutableCapture, DynamicSend,
    InexactDispatch, NonConstNative, TryCatch, FiberOperation, ModuleRuntimeBinding,
    CrossPackageNonConst { callee: CallableId },
}
```

Executing IR in the same session as source keeps cold (artifact-loaded) and warm (source) evaluation on one code path, so they agree by construction (SE §13, TT-I16-style parity).

`OperationalNode` (`static_definition.rs:82`) gains the nodes the static subset needs:

```rust
Match { scrutinee: Box<OperationalNode>, arms: Box<[OperationalArm]> },  // arms carry the resolved pattern decision (variant ids, projections, bindings)
While { condition: Box<OperationalNode>, body: Box<OperationalNode> },
For { source: Box<OperationalNode>, binding: OperationalPattern, body: Box<OperationalNode> },  // structural iteration, never the runtime iterator protocol (SE §8)
Break, Continue,
Call { target: StaticCallTarget, receiver: Option<Box<OperationalNode>>, arguments: Box<[OperationalNode]> },
Closure { parameters: u32, captures: Box<[u32]>, body: Box<OperationalNode> },
ApplyClosure { callee: Box<OperationalNode>, arguments: Box<[OperationalNode]> },
Throw { constructor: OperationalTarget, arguments: Box<[OperationalNode]> },
TypeTest { subject: Box<OperationalNode>, plan: u32 /* index into the program's static type-test plans (P5) */, negated: bool },

pub enum StaticCallTarget {
    ModuleFunction(CallableId),               // P3
    DataMethod(CallableId),                   // exact: data and enums are closed and final
    ClassSideMethod { class: DeclarationId, callable: CallableId },  // exact in the metaclass tower
    ConstNative(ConstNativeOperation),
}
```

Eligibility of a callable depends on its callees. The static call graph is the set of `Call` edges in lowered programs. A new module `telos-semantic/src/static_eval/call_graph.rs` (`#![deny(missing_docs)]`) computes strongly connected components with Tarjan's algorithm (iterative, explicit stack) and takes the greatest fixpoint per component: start with every member eligible, remove members whose own body blocks or that call a removed member or a blocked callee outside the component, repeat until stable. Cost O(V + E) per round and at most |SCC| rounds, each charged through `QueryBudget::charge_scc_iteration` (`outcome.rs:145`). The query result of every member of an SCC is published together, so invalidation of one member invalidates the component.

Package boundary (SE-CONST-BOUNDARY): an edge whose callee's `ModuleId.project` differs from the caller's and whose callee is not declared `const` blocks with `CrossPackageNonConst`; when the edge is reached during evaluation, the diagnostic is `static.callee-not-const` with a fix-it inserting `const` when the callee's source is in the workspace.

Declared `const`: the `CallableDefinition` check requests `CallableStaticProgram` eagerly and reports `const.body-not-static` with the `BlockingSite` rendered as "`cells` → `helper` → `Clock.now` (not `const`)". Undeclared callables are lowered lazily on first static use.

### 5.7 The evaluator's call frames (phase 7)

```rust
// telos-semantic/src/static_eval/machine.rs
enum EvalSlot {
    Value(StaticValueRef),
    Residual(StaticResidualRef),
    Closure(StaticClosureId),   // evaluator-local; never a static value
}

struct CallFrame {
    program: Arc<CanonicalStaticProgram>,
    locals: SmallVec<[Option<EvalSlot>; 8]>,
    receiver: Option<StaticValueRef>,
    memo_key: Option<StaticCallKey>,   // None when an argument is a closure
    cost_at_entry: StaticCost,
}

struct StaticClosure { program: Arc<CanonicalStaticProgram>, body: OperationalNodeRef, captured: Box<[EvalSlot]>, frame_depth: u32 }
```

- **Frames.** `Work::EnterStaticCall` pushes a `CallFrame` onto an explicit `Vec<CallFrame>`; `Work::FinishStaticCall` pops it. No host recursion; maximum depth comes from `QueryBudget::max_type_depth` (`static.depth-exceeded` reuses `BudgetExceeded`).
- **Closures.** A `Closure` node allocates a `StaticClosure` in an evaluator-local arena (`Vec<StaticClosure>` freed when the root evaluation ends). It records the frame depth where it was created. Returning from a frame whose result contains a `Closure` slot is `static.escaping-closure`; storing a closure in a data construction is the same error. A closure that captures a `let mut` binding is rejected at lowering (`MutableCapture`).
- **Raise.** `Throw` stops evaluation with `StaticEvalError::StaticRaise { constructor: OperationalTarget, static_arguments: Box<[Option<StaticValueRef>]> }`; arguments that are not static are `None`. The error value is never built (SE §18).
- **Memo.** `StaticCallKey { callable: CallableId, receiver: Option<StaticValueRef>, arguments: Box<[StaticValueRef]>, environment: StaticSpecializationEnvironmentKey }`. The memo maps keys to `StaticMemoEntry { result: StaticEvalOutcome, cost: StaticCost }`. On a hit the evaluator charges `cost` to the budget before returning the result (SE-DETERMINISTIC-BUDGET). A cross-query cache (the query database) stores the same `cost`, so a warm build charges exactly what a cold build charged. In-progress keys detect cycles exactly as `active_application_index` does today.
- **Budget memory meter.** `QueryBudget` gains `max_static_bytes: u64` (default 64 MiB) and `static_bytes_used: u64`. The meter is charged by value shape, never by allocator behavior: `StaticInt` 8 bytes per 64-bit limb (minimum 8), `String`/`Symbol`/`Bytes` their byte length, every `Tuple`/`Sequence`/`Pack`/`Record`/`Data` element 16 bytes, each interned new value 16 bytes of header. Interning an already-present value charges nothing extra, and a memo hit charges the recorded cost, which includes the bytes of the original computation. `StaticCost { steps: u64, bytes: u64 }`.

### 5.8 `const native` registry and shared kernels (phase 7)

`static_intrinsic.rs` is replaced by `telos-semantic/src/const_native/` (`#![deny(missing_docs)]` in each file):

```rust
// const_native/mod.rs
/// Compile-time implementations of `const native` callables, keyed by exact callable identity.
pub struct ConstNativeRegistry { by_callable: BTreeMap<CallableId, ConstNativeOperation> }

#[non_exhaustive]
pub enum ConstNativeOperation {
    IntAdd, IntSub, IntMul, IntFloorDiv, IntRem, IntNeg, IntCompare, IntEq,
    IntBitAnd, IntBitOr, IntBitXor, IntShl, IntShr,
    NumberTrueDiv,                                  // `/` returns Float (numeric-types §Int)
    FloatAdd, FloatSub, FloatMul, FloatDiv, FloatSqrt, FloatNeg, FloatCompare, FloatEq,
    BoolAnd, BoolOr, BoolNot,
    StringConcat, StringSize, StringCompare, StringEq, StringByteAt,
    SymbolEq, BytesConcat, BytesSize, BytesAt,
    // P4 appends: TypeKind, TypeShape, TypeDisplay, TypeEq, TypeHash, TypeIsSubtype,
    //             TypeIsEquivalent, TypeUnion, TypeIntersection, TypeTestable, Admits, Narrow,
    //             Apply, Constructor
}

impl ConstNativeRegistry {
    /// Builds the registry from the canonical native surface; every row must name an exact `CallableId`.
    pub fn from_canonical_universe() -> Result<Self, ConstNativeRegistryError>;
    pub fn operation(&self, callable: &CallableId) -> Option<ConstNativeOperation>;
}
```

The `telos-semantic/src/const_native/` module owns the canonical `ConstNativeRegistry`,
`ConstNativeOperation`, source-declaration validation, and the static-evaluator adapter.
Deterministic primitive implementations live in a lower shared crate
(`telos-const-kernel`, unless implementation audit finds an existing better owner) that
both semantic and core depend on. This crate has no dependency on `telos-semantic`,
`telos-core`, `CallableId`, query/session infrastructure, runtime `Value`/`ObjRef`, or
static-value/type identities. It holds pure functions over neutral inputs such as
`IntRef<'_> { Small(i64), Big(&BigInt) }`, `f64`, and `&[u8]`, returning
`IntValue { Small(i64), Big(BigInt) }` and equivalent values. These are called by both
adapters:

- the static evaluator converts `StaticInt` to `IntRef` and back;
- the runtime natives in `telos-core/src/primitive/{int.rs,number.rs,float.rs,boolean.rs,string.rs,symbol.rs,bytes.rs}` convert `Value` (`Int` immediate or `LargeInt`) to `IntRef` and normalize the result with `normalize_bigint`.

Float rules in the kernel: results computed with Rust `f64` operators (no FMA; Rust never contracts), `sqrt` via `f64::sqrt` (correctly rounded), every NaN result replaced by the canonical quiet NaN `f64::from_bits(0x7ff8_0000_0000_0000)`. Transcendental functions are not in the enum.

Universe build validation (`telos-core/src/modules/canonical_universe.rs` build step): every declaration with `const native` must have a registry entry, and every registry entry must name a `const native` declaration; either mismatch fails the build with both identities listed. Host natives have no entries and are never callable statically (SE-NO-HOST-NATIVES).

### 5.9 Static calls in type positions (phase 7)

`StaticResidualData` (`static_eval/residual.rs`) gains `Call { callable: CallableId, arguments: Box<[StaticEvalTerm]> }`, interned by `(callable, canonical arguments)` (T0264), so two identical residuals are the same `StaticResidualRef` and unify. `specialize_residual` (`static_eval/specialize.rs`) re-attempts reduction when every argument is closed; it never unfolds a call with a symbolic argument (SE-OPAQUE-RESIDUAL). A call whose result classifier is `Type` (or any `TypeForm<_>`) in a type position that does not reduce is `static.type-call-not-reduced`, suggesting a `type` declaration.

### 5.10 Static IR in `.telosc` (phase 7)

New `STATIC_BODIES` section in `telos-compiler-artifact/src/static_bodies.rs`. At
implementation landing, inspect the live section registry and choose an unused tag and
schema version; do not reserve a fixed number in this plan. The section is REQUIRED when
present.

```text
StaticBodiesV1
  public:   [StaticBodyEntryV1]   // declared `const` callables
  internal: [StaticBodyEntryV1]   // undeclared eligible callables used statically by another module of the package
StaticBodyEntryV1
  owner:    StableCallableRef
  semantic: SemanticStaticProgramV1 (canonical executable meaning)
  source_map: optional StaticSourceMapV1 (diagnostic provenance)
  semantic_hash: [u8; 32] BLAKE3("telos.telosc.v1.static-body.semantic" + canonical semantic encoding)
```

`CanonicalStaticProgram` carries or links a semantic program and a separate source map.
The semantic program includes all executable operations and stable referenced identities;
deterministic local ordinals derive from canonical traversal, not allocation order. The
source map carries ranges, URIs, AST/session IDs used for diagnostics, call sites, and
presentation data. The semantic hash excludes source ranges/paths/line/column, comments,
whitespace, diagnostics and note ordering, source-map entries, AST identity, session
arena IDs, raw `CallableId`/`DeclarationId`, raw `TypeId`/`StaticValueId`/
`StaticValueStoreId`/`SemanticStorePairId`, and query execution order. Encode references
through stable identities, stable fingerprints, or canonical artifact references. The
hash includes every semantic input that can change execution or static results.

- The public API fingerprint (module interface fingerprint, `telos-semantic/src/db/fingerprint.rs`) hashes each public entry's `semantic_hash` in owner order. Internal entries are excluded. Source-only movement or formatting therefore does not invalidate static dependencies.
- Internal entries are decoded only when the loading module's `ModuleId.project` equals the artifact's project; otherwise the reader skips the lane without decoding.
- `SEMANTIC_WORLD` gains, per module, `static_uses: [(StableCallableRef, [u8; 32])]` — semantic body hashes consumed by static results. The loader verifies each against the loaded `STATIC_BODIES`; a mismatch rejects the artifact with both hashes. The incremental database invalidates a dependent only when a semantic hash changes.

### 5.11 Performance and memory budget

| Path | Design | Budget |
|---|---|---|
| type arguments | `StaticArgument` 8 bytes, `Copy` | no growth of `TypeData::Applied` |
| `exact(v)` | one interned node per distinct value | — |
| eligibility | one query per callable, SCC published together | O(V+E) per round |
| static call | explicit frames; `SmallVec<[_; 8]>` locals; memo by refs | no host recursion |
| memo hit | O(1) lookup + budget charge | identical budget results cold/warm |
| runtime `Int` ops | shared kernel `#[inline]` with `i64` fast path | `bench-vm arith_send` within 2% of baseline |
| static IR artifacts | bounded by `ValidationLimits` (`telos-compiler-artifact/src/limits.rs`) with a new `max_static_body_nodes` (default 1,000,000) | loader rejects oversize |

## 6. Tasks

### Phase 2b

#### T1. Close the P2 specification gaps

- **Goal.** Resolve SG-P2-1 … SG-P2-5 (§11) by amending the owning specifications; rerun `registry`.
- **Files.** `docs/specs/static-evaluation.md` (diagnostic list for `static.*` and `const.*`, `static.non-static-construction`; generic value-argument forms), `docs/specs/typing/type/type.data.md` (`data.retired-type-data`), `docs/specs/compiler-artifacts/telosc.md` (static-body semantic hash and source-map separation; choose an unused section tag/schema version at implementation landing), `docs/specs/vm/bytecodes.md` (none for P2).

#### T2. Static values leave the type store

- **Files and anchors.** `types/store.rs:186`, `:207`–`:340`, `:356`–`:385`, `:470`–`:560` (deletions and additions of §5.1), `:1054`, `:1241`, `:1278`, `:2313`–`:2327` (producers and formatting of the deleted nodes); `types/kind.rs:25` (delete `StaticDomain`) and its 40 uses in 19 files; `types/fits.rs` (delete `legacy_term_classifier`, call `static_value_in_type`); new `static_value/membership.rs`; `static_value/store.rs:263` (delete `StaticTerm`; widen `Type`), `:298` (errors); `static_domain.rs` (no `StaticDomain` kinds); every producer of `ConstInt` (integer static arguments become `StaticArgument::Value(Int)`) and of `StaticData` (become `Data`/`Variant` values).
- **Tests.** `size_of::<StaticArgument>() == 8`; `Vector<Float, 3>` and `Vector<Float, 3>` intern to one `TypeId`; mismatched concrete store IDs and semantic pair IDs are rejected before graph mutation; independent worlds receive fresh pair IDs, while lineage-preserving clones retain them; `exact(3) <: Int`; `static_value_in_type` table tests for every rule of §5.1; T0250–T0258 and T0261 named tests.
- **Rustdoc.** All new items; deleted items' docs go with them.

#### T3. Retire `type data`

- **Files and anchors.** `telos-ast/src/parser.rs:1538`–`:1543` (`parse_type_data` deleted; `type data` parses as `data` with `data.retired-type-data`), `ast.rs:297` (`AlgebraicPhase` reduced to the single runtime phase, then removed with its uses); `telos-semantic` associated static-domain declarations (`AssociatedStaticDomainDeclarationId` → associated data declaration), `types/type_member.rs`.
- **Migration commit.** "data: retire type data" rewrites the 6 `.telos` files and the 12 Rust test sources listed in §4; adds negative fixture `telos-core/tests/fixtures/language/compile-errors/type_data_retired.telos` pinning `data.retired-type-data`.
- **Tests.** Former `type data` cases produce the same static results as `data`; associated `data` placement errors are unchanged.

#### T4. Static construction and materialization

- **Files and anchors.** `static_eval/machine.rs` (`Work::ConstructionNext`, `FinishOperationalConstruction`: canonical constructors of any `data`); `static_definition.rs` (`OperationalTarget::{DataConstructor, VariantConstructor}` for ordinary data); `telos-semantic/src/materialization.rs`; `telos-core/src/modules/semantic_lowering.rs:1931` (descriptor forms of §5.3); `telos-core` constant loading for immediates; parser `is_value_generic_argument_ahead` rule 1 and 3 of §5.4.
- **Universe files.** None (Option is used as is).
- **Tests.** Corpus label `static-data` (new directory and `#[test] fn static_data()`): `const d = Direction::North`, `Matrix<Layout::RowMajor>` as a generic argument, `const o = Option::Some(3)` materialized as an immediate (`o.class === Some`), `const b = Dynamic` binds a `Boundary`, a user-constructor construction rejected with `static.non-static-construction`. Kind values for P1 phase 3: `const k = Kind::Arrow(Pack(Parameter(BinderMode::Single, Type)), Type)` reduces (no materialization yet).

#### T5. Metadata, codecs, and runtime readers for phase 2b

- **Files and anchors.** `telos-type-meta/src/type_node.rs:227`, `:245`, `:264`–`:265` (delete; add `TypeNode::Exact(StaticValueNodeId)` and `StaticArgumentRef::{Type, Value(StaticValueNodeId), RecordRow, GeneralRecordRow, Dynamic}`); `kind.rs:11`, `:30` (delete `StaticDomainRef`, `KindNode::StaticDomain`); `stable_hash.rs` (a value argument hashes the value node's fingerprint); `validate.rs`; `header.rs:19`; `telos-semantic/src/types/artifact.rs`, `static_value/artifact.rs`; `telos-compiler-artifact/src/semantic/{type_store.rs, static_value.rs}`; `telos-core/src/typing/overlay.rs` (`RuntimeStaticArgument::{Type, Value}`), `typing/inspect.rs:239`, `:318`.
- **Tests.** Round trips; readers reject the previous schema.

#### T6. Phase-2b agreement

- **Tests.** `telos-core/tests/incremental.rs`: editing a `data` case's payload invalidates a dependent constant and leaves an unrelated one green; the same program loaded from `.telosc` and from source produces identical static values and diagnostics.

### Phase 7

#### T7. The `const` modifier

- **Files and anchors.** `telos-ast/src/parser.rs:349` (`ParsedModifiers`), `:4660`–`:4760` (modifier parsing and order), `:1548`, `:4815`, `:4898`, `:6104` (disambiguation of §5.5); `ast.rs:2055` (`MethodDef`), `:2087` (`GetterDef`), `IndexMethodDef`, P3 `FunctionDef`; checker `CallableDefinition` (diagnostics of §5.5).
- **Diagnostics added.** `const.no-static-receiver`, `const.override-not-const`.
- **Tests.** Parse table for every row of §5.5; `private const fn`, `const native primitive`; out-of-order modifiers rejected; `const x = 1` at top level and in a class body unchanged.

#### T8. Static program lowering and eligibility

- **Files and anchors.** `static_definition.rs:82` (nodes of §5.6), `:151`; new `static_eval/lower.rs` (checked body → IR, returning `BlockingSite`), new `static_eval/call_graph.rs`; `db/key.rs:202`/`:271` (`QueryKey::CallableStaticProgram`, `QueryKind::CallableStaticProgram`), `db/query.rs` (provider), `db/fingerprint.rs` (program fingerprint input); `telos-compiler-artifact/src/semantic/operational.rs` (codec rows for the new nodes).
- **Diagnostics added.** `const.body-not-static`, `static.callee-not-const`.
- **Tests.** One positive and one negative case per row of SE §15.1; mutual recursion: an eligible SCC (`isEven`/`isOdd`) and a blocked SCC (one member reads `Clock.now`); cross-package call without `const` rejected, within a package accepted; the fix-it inserts `const` at the callee's modifier slot.

#### T9. Static calls, closures, raise, memo, and memory budget

- **Files and anchors.** `static_eval/machine.rs:341` (fields of §5.7), `:512` (`SavedFrame` becomes `CallFrame`), `:640` (`Work::{EnterStaticCall, FinishStaticCall, ApplyClosure}`), `:5887` (`Stop`); `static_eval/error.rs` (`StaticRaise`); `static_eval/application.rs` (memo entries with cost); `types/outcome.rs:61` (memory meter, `StaticCost`).
- **Diagnostics added.** `static.escaping-closure`.
- **Tests.** `const a = applyTwice(|n| n * 3, 2)` is 18; a non-static closure argument reports the call chain; a closure-returning call is rejected; `throw ArgumentError.new("x")` in a static path renders constructor and message; `Layout::RowMajor.stride(rows: 4, columns: 8)` is 8 (data method); a class-side `@class const` call on a static class value.

#### T10. `const native` registry, shared kernels, and Universe declarations

- **Files and anchors.** Replace `telos-semantic/src/static_intrinsic.rs` with `telos-semantic/src/const_native/{mod.rs, adapter.rs}` for the registry and evaluator adapter; add `telos-const-kernel` (or reuse a clearly suitable existing lower-level crate) and wire workspace dependencies; update `telos-core/src/primitive/{int.rs, number.rs, float.rs, boolean.rs, string.rs, symbol.rs, bytes.rs}` to call the shared kernels; update `telos-core/src/modules/canonical_universe.rs` build validation; regenerate `telos-native-surface` (`native-surface` gate). Keep `ConstNativeOperation` and `CallableId` authorization in `telos-semantic`. P4 type-value operations continue to use the shared type algebra in `telos-type-meta`, not the primitive-kernel crate.
- **Universe files.** `packages/universe/src/scalar/int.telos`, `scalar/float.telos`, `scalar/number.telos` (the `Number` operator declarations), `scalar/bool.telos`, `scalar/string.telos`, `scalar/symbol.telos`, `collections/bytes.telos`: add `const` to each admitted `native` declaration (`native` → `const native`). The declarations are listed at task start with `rg -n 'native ' packages/universe/src/scalar packages/universe/src/collections/bytes.telos` and filtered to the operations of the `ConstNativeOperation` enum.
- **Tests.** Build validation fails on a `const native` with no entry and on an entry with no declaration (two unit tests with a synthetic catalog).

#### T11. Static calls in type positions

- **Files and anchors.** `static_eval/residual.rs` (`Call`), `static_eval/specialize.rs` (re-reduction); `telos-ast/src/parser.rs:2393` (rule 2 of §5.4); type formation of value arguments (`types/annotation.rs`, `GenericArgumentSyntax::Value`).
- **Diagnostics added.** `static.type-call-not-reduced`.
- **Tests.** `class Grid<R: Int, C: Int> { cellsBuffer -> Vector<Float, cells(rows: R, columns: C)> }` in generic code; two identical residuals unify; one reduces after `Grid<2, 3>` specialization to `Vector<Float, 6>`; a `Type`-returning call with symbolic arguments is rejected.

#### T12. Static IR publication

- **Files and anchors.** New `telos-compiler-artifact/src/static_bodies.rs`; inspect the live section registry and assign an unused section tag/schema at landing; `container.rs` (schema acceptance); `payload.rs` (writer); `limits.rs` (`max_static_body_nodes`); `telos-semantic/src/artifact/` (export and import of semantic programs, optional diagnostic source maps, and `static_uses`); `db/fingerprint.rs` (public API semantic-hash input).
- **Tests.** A semantic body edit changes its semantic hash and the public API fingerprint; source-only movement, comments, or formatting leave the semantic hash unchanged; an internal helper edit does not change the public API fingerprint; a dependent in another package records the semantic hash and is invalidated by its change; tampered hashes are rejected by the loader; stable identity encoding is independent of raw arena IDs; a module of another project cannot decode the internal lane.

#### T13. Lint `type.value-function`

- **Files.** `telos-semantic/src/advisory/` (new lint module): a `type` declaration none of whose parameters or result is classified by a `TypeForm<_>` and which is never used at type level (no kinded argument use, no application in a type position, computed from the reference index).
- **Tests.** `type Double<N: Int>: Int = N * 2` used only in `const x = Double<3>` gets the lint and the `const fn` rewrite; used as `Vector<Float, Double<3>>` it does not.

#### T14. Migration and documentation of `const`

- **Universe.** `numerics.special` functions stay non-`const` (TDR-0100 §4); no change beyond P3.
- **Docs.** Remove statements that static computation exists only in `type` and `const` initializers from tooling docs that repeat them, found with `rg -n "const functions\|const methods" docs/specs docs/internals`.

#### T15. Agreement and determinism tests

- **Files.** `telos-core/tests/core/typing_integration/const_agreement.rs` (new); `telos-semantic/tests/semantic/static_budget.rs` (new).
- **Agreement.** A deterministic xorshift64* generator (seed fixed in the test, 10,000 cases per operation; the workspace has no property-testing dependency) draws `Int` operands across the `i64` boundary and into `BigInt`, `Float` operands including ±0, subnormals, ±∞, and NaN, and byte strings; each `ConstNativeOperation` result computed statically through the evaluator equals the runtime result of the same Telos expression, compared with static equivalence (T0262).
- **Determinism.** One program whose evaluation exceeds the budget produces byte-identical `BudgetExceeded` diagnostics cold, warm (memo populated by an earlier query), and incremental (after an unrelated edit) (T0263).

## 7. Gates

| Gate | Phase | Commands (AD-9 names) | Covers |
|---|---|---|---|
| G1 | 2b | `semantic`, `type-meta`, `artifact`, `ast` | T2, T3, T5 unit and codec tests; T0250–T0261 |
| G2 | 2b | `lang static-data`, `lang compile-errors`, `core`, `invariants` | T3, T4; T0850–T0875 restated as static-data laws |
| G3 | 2b | `incremental`, `cargo test -p telos-core --test core typing_integration` | T6: cold and incremental agree |
| G4 | 2b | absence gate (command below), must print nothing | static terms gone |
| G5 | 7 | `ast`, `semantic` | T7, T8 |
| G6 | 7 | `lang static-calls` (new label: calls, closures, raise, data methods, class-side methods, cross-package in a two-project fixture), `lang static-data` | SE §15–§18 |
| G7 | 7 | `cargo test -p telos-core --test core typing_integration const_agreement`; `cargo test -p telos-semantic static_budget` | T15: T0262, T0263, SE-DETERMINISTIC-BUDGET |
| G8 | 7 | `artifact`, `incremental`, `allocation` | T12; static-use invalidation |
| G9 | 7 | `bench-vm arith_send bare_send`; median of 5 runs ≤ 2% above `benchmarks/vm/BASELINE.md` | shared kernels on the runtime hot path |
| G10 | every landing | `registry`, `native-surface`, `docs` for `telos-ast telos-semantic telos-type-meta telos-compiler-artifact telos-core`, `workspace` | registry laws; rustdoc |

G4 command:

```bash
rg -n 'ConstInt|StaticData\(|StaticDomainData|AlgebraicStaticTerm|KindData::StaticDomain|StaticTerm\(|StaticDomainRef' telos-semantic/src telos-type-meta/src telos-core/src telos-compiler-artifact/src
```

Registry laws by name in tests: T0250–T0264, T0864–T0875.

## 8. Artifact and schema changes

| Landing | Change | Schema |
|---|---|---|
| Phase 2b (T5) | type nodes without static terms; `Exact`; value arguments; `StaticValueData` without `StaticTerm` | type metadata, type graph, static-value graph, `SEMANTIC_WORLD` section: next free numbers (AD-8) |
| Phase 7 (T8) | new operational nodes | operational codec version inside the static-value graph: bumped |
| Phase 7 (T12) | `STATIC_BODIES` section; `static_uses` in `SEMANTIC_WORLD` | choose an unused section tag/schema at landing after inspecting the live artifact registry; bump the `SEMANTIC_WORLD` section schema |

## 9. Dependencies

| On | For | Kind |
|---|---|---|
| P1 T2, T5, T6 | phase 2b (classifiers and `fits`) | hard |
| P3 T1–T5 | `const fn` targets and `StaticCallTarget::ModuleFunction` | hard for phase 7 |
| P5 T2, T6 | static `is` and type patterns in static IR (`TypeTest` node) | hard for phase 7 |
| — | P1 phase 3 needs T4 (static `Kind` values) | P2 provides |
| — | P4 needs T2, T4, T10 (registry) | P2 provides |

Splitting option: `const` methods on `data` need T7–T10 but not P3 or P5. If an early landing is wanted, T7–T10 can land without `StaticCallTarget::ModuleFunction` and without the `TypeTest` node, which are added when P3 and P5 land. The default is one phase-7 landing.

## 10. Risks

| Risk | Likelihood | Mitigation |
|---|---|---|
| Two-way references between type and value stores break relocation | medium | construction-time `SemanticStorePairId`; import both graphs into a fresh pair; T6 artifact round trip |
| Executing IR instead of AST loses diagnostics precision | medium | `OperationalNode` keeps source ranges for each call, construction, and throw (as `CanonicalCheckedStaticApplication.source_range` does today) |
| Kernel adoption slows runtime arithmetic | medium | `i64` fast path inline; G9 bench gate |
| Budget meter differs between cold and warm | low | charges are shape-derived and memo entries store cost; G7 |
| `const` disambiguation breaks existing const fields | low | §5.5 table is exhaustive over existing grammar; T7 parse table includes every existing form |
| Static IR size bloats artifacts | low | only declared `const` and statically used internal helpers are published; limit in `ValidationLimits` |

## 11. Specification gaps

| Id | Gap | Proposed resolution (amend before the task) | Blocks |
|---|---|---|---|
| SG-P2-1 | No diagnostic code for a construction that is not static (non-static argument or ineligible constructor), named by TDR-0098 Consequences | SE adds `static.non-static-construction` | T4 |
| SG-P2-2 | Catalog entries for `static.callee-not-const`, `static.escaping-closure`, `static.type-call-not-reduced`, `const.body-not-static`, `const.no-static-receiver`, `const.override-not-const`, `data.retired-type-data` | SE §20 gains a Diagnostics table; `type.data` notes `data.retired-type-data` | T3, T7–T11 |
| SG-P2-3 | Generic value-argument forms (`Shape::Vector(3)`, `cells(…)`, parenthesized expressions) are not in any grammar | SE §19 states the three forms of §5.4 and classifier-directed elaboration of bare qualified paths | T4, T11 |
| SG-P2-4 | `.telosc` names static bodies but no section tag, lanes, or static-use records | telosc.md specifies the semantic-body/source-map contract; choose an unused section tag and schema when T12 lands, and specify static-use records | T12 |
| SG-P2-5 | Memory budget units are unspecified (SE §10 says only "counts memory") | SE §10 states that charges are derived from value shape (limbs, bytes, elements), not allocator behavior, so the meter is deterministic across hosts | T9 |

## 12. Rustdoc obligations

New modules `static_value/membership.rs`, `static_eval/lower.rs`, `static_eval/call_graph.rs`, `const_native/mod.rs`, `const_native/adapter.rs`, `telos-const-kernel`, and `telos-compiler-artifact/src/static_bodies.rs` start with `//!` and `#![deny(missing_docs)]`. Every new public item, field, and variant in `store.rs`, `static_value/store.rs`, `static_definition.rs`, `machine.rs` (public items only), `outcome.rs`, `db/key.rs`, `ast.rs`, and the metadata crates has `///` docs naming its specification section. Each lower-kernel function documents its exact semantics (rounding, NaN, overflow promotion) because CONST-AGREEMENT depends on it.

## 13. Deferred

`const` trait requirements; a shared deterministic transcendental kernel; static-raise rendering beyond constructor shape and static arguments; symbolic unfolding of residual calls (rejected by TDR-0100).
