# Const-Native Architecture

**Status:** Draft implementation architecture  
**Repository:** `telos-lang/telos`  
**Observed `main`:** `354308559e4d3d8172521390ffa5b782093fad18` — `merge: F01 foreign detached method artifact references`  
**Observed date:** 2026-10-31  
**Implements:** [TDR-0100 — `const` is the static-call contract](../../decisions/accepted/0100-const-is-the-static-call-contract.md)  
**Normative owners:** [Static Evaluation](../../spec/lang/typing/static-evaluation.md), [Source Declarations](../../spec/lang/objects/source-declarations.md), [Numeric Types](../../spec/lang/numeric/numeric-types.md), [`type.static-value`](../../spec/lang/typing/type/type.static-value.md), [Telosc](../../spec/compiler/telosc.md)
**Companion architecture:** [Static Callable Architecture](static-callable-architecture.md), [Static Value Architecture](static-value-architecture.md), [Static Artifact Architecture](static-artifact-architecture.md)  
**Implementation program:** [P2 — Static data and the `const` contract](plans/P2-static-data-and-const.md)

---

## 1. Purpose and authority

This document defines the implementation architecture for **`const native`**: the narrow mechanism by which an ordinary Telos callable whose runtime implementation is native may also participate in static evaluation.

The architecture owns:

- exact callable authorization;
- the compiler-side registry from semantic callable identity to a static-native operation;
- deterministic operation identities;
- shared primitive kernels used by both static and runtime adapters;
- static/runtime result and failure agreement;
- Universe declaration/registry validation;
- semantic-version and artifact dependency behavior for native static execution;
- migration from the current one-operation `StaticIntrinsicRegistry`;
- the verification gates required before a native operation is admitted to the static subset.

This document does **not** define the source-language meaning of `const`, `native`, numeric operators, String/Symbol/Bytes semantics, or the type algebra. Those meanings remain owned by `docs/specs/`.

If this document conflicts with a normative specification, the normative specification wins and this document must be amended before implementation proceeds.

The principal architectural law is:

> **A source token, native implementation, runtime intrinsic ID, or host function never authorizes compile-time execution. Only an exact checker-selected Telos callable that is declared `const native` and present in the canonical const-native registry may execute through a registered deterministic semantic operation.**

A second law follows:

> **The static evaluator and runtime native adapter may have different representations, but they must delegate the admitted operation to one semantic implementation contract.**

---

## 2. Normative contract summarized for implementation

The implementation must realize the following existing rules.

### 2.1 `const` and `native` are orthogonal declaration properties

For a callable:

```text
const
```

means the callable participates in the static-call contract.

```text
native
```

means its live runtime implementation is supplied by the native runtime/VM subsystem.

Therefore:

```telos
const native ...
```

means both:

1. the runtime has a canonical native implementation; and
2. the compiler has an explicitly registered static implementation satisfying static/runtime agreement.

A plain `native` callable is not statically executable merely because the compiler knows its runtime implementation.

### 2.2 `const native` is Universe-only

The source declaration contract permits `const native` only in the canonical Universe project and only when the callable has a registered static implementation.

User packages cannot register arbitrary native code for compile-time execution.

### 2.3 Static calls require exact ordinary semantic resolution

Static lowering consumes the ordinary checker’s exact selected callable, specialization, and proof evidence.

The const-native subsystem therefore receives a **selected callable identity**. It does not perform dispatch.

### 2.4 Host natives never execute in static evaluation

The evaluator does not call:

- a runtime function pointer;
- a VM native table entry;
- an FFI symbol;
- a host library function merely because the runtime implementation uses it.

It invokes a compiler-owned deterministic semantic operation associated with the exact selected callable.

### 2.5 Static/runtime agreement

If a `const native` call reduces statically to static value `v`, the ordinary runtime call returns a value `staticEquivalent` to `v`.

This is `SE-CONST-AGREEMENT` / CONST-AGREEMENT.

The implementation must also preserve equivalent deterministic failure behavior where the operation has language-defined failure cases.

---

## 3. Current repository state

At the observed revision, the full const-native architecture is **not implemented**.

### 3.1 Existing static intrinsic allowlist

`telos-semantic/src/static_intrinsic.rs` currently defines:

```rust
pub enum StaticIntrinsicOperation {
    NumberAdd,
}

pub struct StaticIntrinsicRegistry {
    operations: BTreeMap<CallableId, StaticIntrinsicOperation>,
}
```

The registry is constructed from the canonical Universe native surface and maps the exact semantic identity of:

```text
Number.+(_)
```

to `NumberAdd`.

This existing slice already establishes one important architectural precedent:

- authorization is keyed by the complete `CallableId`;
- the native surface selector is used to construct the canonical callable key;
- only expressions whose ordinary analysis is `Ready` and whose selected callable matches the exact registry key receive a static-operation authorization fact.

That behavior must be retained.

### 3.2 Current Universe declarations are not yet migrated

The currently observed Universe scalar sources still declare relevant operations as ordinary `native` / `native primitive`, not `const native`.

For example, `Number` currently owns native declarations for:

```text
+  -  *  /  %  ~/  **
<  <=  >  >=
compare
unary +  unary -
```

and `Int` owns native bitwise/shift operations.

Therefore the current one-operation `StaticIntrinsicRegistry` is a pre-contract compiler allowlist, not yet the final source-declared const-native system.

### 3.3 P2 contains a useful but incomplete draft operation enum

The P2 plan proposes an enum containing Int arithmetic, Float arithmetic, Bool operations, String/Symbol/Bytes operations, and later type-value operations.

The architecture must not treat that example list as normative or complete.

One concrete omission is exponentiation: `numeric-types.md` specifies `Int ** Int`, including exact Int results for nonnegative exponents and Float results for negative exponents, while the P2 example enum does not include power.

The final operation catalog must therefore be generated from **normative semantic coverage plus the exact Universe surface**, not copied mechanically from the old example enum.

---

## 4. Architectural invariants

| Invariant | Rule |
|---|---|
| **CN-EXACT-CALLABLE-AUTHORITY** | Authorization is keyed by the exact checker-selected Telos callable identity. |
| **CN-DECLARATION-REGISTRY-BIJECTION** | Every canonical `const native` declaration has exactly one registry entry, and every registry entry names exactly one canonical `const native` declaration. |
| **CN-UNIVERSE-ONLY** | Only canonical Universe declarations may acquire const-native authorization. |
| **CN-NO-SYNTAX-AUTHORITY** | Operator spelling, accessor spelling, or AST node kind does not authorize a const-native operation. |
| **CN-NO-HOST-NATIVE** | Static evaluation never invokes arbitrary runtime-native, FFI, libm, system, or host callbacks. |
| **CN-SHARED-SEMANTICS** | Static and runtime adapters delegate admitted operations to the same semantic kernel or the same lower semantic algebra. |
| **CN-CONST-AGREEMENT** | Static and runtime successful results are static-equivalent. |
| **CN-FAILURE-AGREEMENT** | Language-defined deterministic failure conditions agree between static and runtime execution. |
| **CN-DETERMINISTIC** | Kernel output depends only on canonical operands and semantic operation version, not platform process state, locale, clock, random state, allocation identity, or host mutable globals. |
| **CN-NO-VM-VALUES-IN-KERNEL** | Shared primitive kernels accept neutral values, not VM `Value`, `ObjRef`, semantic `StaticValueRef`, query IDs, or compiler session identity. |
| **CN-NO-CALLABLE-IDS-IN-KERNEL** | The kernel does not know which Telos declaration authorized it. Callable identity is an adapter/registry concern. |
| **CN-STABLE-OPERATION-IDENTITY** | Every admitted operation has a stable semantic identity and semantic revision suitable for hashing and artifact dependency tracking. |
| **CN-SEMANTIC-REVISION-INVALIDATES** | A kernel semantic change that can change a static result changes the operation semantic identity and invalidates dependent static results. |
| **CN-NUMERIC-TYPE-LAWS** | Numeric kernels implement `numeric-types.md`, not host-language integer/float shortcuts. |
| **CN-TYPE-ALGEBRA-SINGLE-OWNER** | Type-value const natives delegate to the canonical type algebra; they do not duplicate subtype/equivalence/union logic in the primitive-kernel crate. |
| **CN-STATIC-VALUE-BOUNDARY** | Static adapter conversion to/from `StaticValueStore` is separate from primitive computation. |
| **CN-RUNTIME-BOUNDARY** | Runtime adapter conversion to/from VM representation is separate from primitive computation. |

---

## 5. System decomposition

The final implementation has five cooperating pieces.

```text
ordinary checker-selected CallableId
              |
              v
    ConstNativeRegistry
              |
              v
     ConstNativeOperation
              |
      +-------+--------+
      |                |
      v                v
static adapter    runtime adapter
      |                |
      +-------+--------+
              |
              v
  deterministic semantic kernel
```

A sixth piece validates the authored Universe declarations against the registry.

### 5.1 Semantic registry owner

Recommended location:

```text
telos-semantic/src/const_native/
```

Responsibilities:

- canonical registry construction;
- exact `CallableId -> ConstNativeOperation` mapping;
- source-declaration validation support;
- static evaluator adapter;
- stable operation semantic identity;
- conversion between static semantic values and kernel-neutral values.

It must not own runtime `Value` conversion.

### 5.2 Shared primitive-kernel owner

Recommended dedicated lower crate:

```text
telos-const-kernel
```

unless implementation audit identifies an existing lower crate that cleanly satisfies the same dependency constraints.

Responsibilities:

- exact Int arithmetic;
- numeric combination semantics;
- Float operations explicitly admitted by the normative spec;
- byte-level String/Symbol/Bytes operations;
- simple Bool operations if they need a shared kernel;
- deterministic fault classification.

It must not depend on:

```text
telos-semantic
telos-core
CallableId
DeclarationId
StaticValueRef
TypeId
VM Value
ObjRef
module/session/query state
```

### 5.3 Type-algebra owner

Type-value operations do not belong in the primitive kernel if their canonical implementation already exists in:

```text
telos-type-meta
```

or the shared type-algebra layer.

The const-native registry may authorize operations such as:

```text
type kind
type shape
type equality
subtyping
equivalence
union
intersection
admission/narrowing
application/constructor projection
```

but the adapter delegates them to the canonical type algebra.

This avoids semantic duplication between static evaluation, type checking, reflection, and runtime type values.

### 5.4 Runtime adapter owner

Runtime native adapters remain in the runtime/native subsystem, for example:

```text
telos-core/src/primitive/
```

They:

1. decode runtime values;
2. call the shared semantic kernel;
3. normalize the result into the canonical runtime representation;
4. map semantic faults to the canonical runtime failure/raise path.

They do not implement a second arithmetic semantics.

### 5.5 Universe validation owner

The canonical Universe build step validates declaration/registry agreement.

A successful Universe build proves:

```text
authored `const native` set
      ==
registered const-native callable set
```

by exact semantic callable identity.

---

## 6. Exact authorization model

### 6.1 Registry key

The in-session registry key is the exact semantic callable identity:

```rust
CallableId
```

not:

```text
selector text
owner name text
NativeIntrinsicId
operation token
runtime native table index
source range
```

The exact key includes the semantic owner, dispatch side, and selector.

### 6.2 Registry value

Conceptually:

```rust
pub struct ConstNativeRegistration {
    pub operation: ConstNativeOperation,
    pub semantic_identity: ConstNativeSemanticIdentity,
}
```

The semantic identity is described in §17.

### 6.3 Selection precedes authorization

For:

```telos
a + b
```

the pipeline is:

```text
syntax
  -> ordinary semantic resolution
  -> exact selected callable
  -> registry lookup
  -> const-native authorization
```

Never:

```text
`+` token
  -> NumberAdd
```

### 6.4 Ready-state requirement

Only a fully ready/certified ordinary call may receive const-native authorization.

If ordinary analysis is:

```text
Unknown
Blocked
Dynamic
Cancelled
BudgetExceeded
InternalFailure
Invalid
```

the registry is not consulted as a way to manufacture semantics.

### 6.5 No user extension of the registry

The production registry is constructed from compiler-owned canonical Universe metadata.

Public APIs may query it.

Ordinary compiler clients and user packages may not insert arbitrary `CallableId -> operation` entries.

Tests may use a synthetic registry builder in a test-only module.

---

## 7. Registry construction

### 7.1 Build from stable Universe descriptors

Registry construction should begin from canonical native-surface descriptors and canonical Universe declaration identities.

Each row specifies:

```text
Universe owner
dispatch side
selector
expected declaration category
expected implementation kind = native
expected const modifier = true
ConstNativeOperation
semantic revision
```

### 7.2 Exact resolution

Construction resolves each descriptor to one exact canonical `CallableId`.

Missing or ambiguous resolution is a build failure.

### 7.3 Duplicate prevention

Reject:

- two descriptors that resolve to the same callable with different operations;
- duplicate semantic operation registrations where the operation contract requires one callable;
- a const-native declaration represented by more than one callable identity accidentally.

### 7.4 Stable ordering

The registry uses deterministic ordering for:

- diagnostics;
- fingerprint construction;
- artifact semantic digest construction;
- generated conformance tables.

A `BTreeMap` keyed by canonical identity is sufficient for the in-memory implementation if `CallableId` ordering is canonical inside one session.

Persistent encoding uses stable callable references.

---

## 8. Declaration/registry bijection

Universe build validation is a hard gate.

### 8.1 Declaration -> registry

For every authored callable whose normalized declaration product is:

```text
is_const = true
implementation = native
```

the canonical registry must contain the exact callable.

Otherwise fail with a diagnostic equivalent to:

```text
const-native declaration has no static implementation
```

including:

- stable declaration/callable identity;
- owner;
- dispatch side;
- selector;
- source provenance where available.

### 8.2 Registry -> declaration

For every registry row, the resolved canonical callable must be authored as `const native`.

If the declaration is merely `native`, fail the Universe build.

The registry must not silently upgrade a declaration to const-native status.

### 8.3 Placement

If a user package authors `const native`, source declaration validation rejects it before registry construction.

The registry never becomes an escape hatch around placement rules.

### 8.4 Regeneration gates

Any generated native-surface metadata must be regenerated or checked in the same change that edits const-native Universe declarations.

The native-surface gate and registry-bijection gate are separate:

- native-surface verifies authored native metadata;
- const-native validation verifies static authorization.

---

## 9. Operation taxonomy

`ConstNativeOperation` is a compiler semantic operation vocabulary.

It should be grouped by semantic owner rather than by whichever runtime representation happens to implement it.

A representative target shape is:

```rust
#[non_exhaustive]
pub enum ConstNativeOperation {
    Numeric(NumericConstOp),
    Int(IntConstOp),
    Float(FloatConstOp),
    Bool(BoolConstOp),
    String(StringConstOp),
    Symbol(SymbolConstOp),
    Bytes(BytesConstOp),
    Type(TypeConstOp),
}
```

The exact Rust decomposition is implementation-local.

The semantic distinctions are not.

### 9.1 Numeric operations owned by `Number`

The current Universe surface places the generic arithmetic operators on `Number`.

Therefore operations such as:

```text
+  -  *  /  %  ~/  **
<  <=  >  >=
compare
unary +  unary -
```

should be modeled according to the selected `Number` callable and operand semantics, not incorrectly pre-labeled as `IntAdd` solely because both current operands happen to be Int.

This matters for mixed Int/Float behavior.

### 9.2 Int-specific operations

`Int` owns operations whose semantics are genuinely Int-specific, including:

```text
&
|
^
~
<<
>>
bitAt
bitCount
bitLength
trailingZeros
```

Only the subset intentionally admitted to static execution is registered.

### 9.3 Float-specific operations

Float-specific const-native candidates may include only those admitted by the normative static-evaluation contract and supporting specs.

The current normative minimum explicitly mentions:

```text
+ - * / sqrt comparisons
```

through the appropriate selected callable ownership.

Other Float methods such as:

```text
fma
nextUp
nextDown
ulp
totalCompare
copySign
scalePow2
```

are not automatically const-native merely because they are deterministic-looking.

Each requires explicit semantic admission.

### 9.4 String, Symbol, and Bytes

The admitted operations are byte/content deterministic.

Formatting operations that may depend on locale, unstable host algorithms, object formatting, or arbitrary `toString` dispatch are not admitted merely because their receiver is a String-like type.

### 9.5 Type operations

Type operations are registry operations whose implementation adapter delegates to the canonical type algebra.

They do not enter the primitive-kernel crate.

---

## 10. Numeric semantics

The primitive kernel must implement `numeric-types.md` exactly.

### 10.1 Int

`Int` is exact and unbounded.

The kernel must never:

- wrap at machine word size;
- route large arithmetic through Float;
- make static semantics depend on small-int versus large-int runtime representation.

A neutral kernel representation may distinguish small and large storage for performance:

```rust
enum IntRef<'a> {
    Small(i64),
    Big(&'a BigInt),
}
```

but that distinction is not language semantics.

### 10.2 Addition, subtraction, multiplication

For two Int operands:

```text
+ - *
```

return exact Int.

For a Float participant, the operation follows the Float-domain conversion and result rules.

### 10.3 True division

`/` is **true division** and returns `Float`, including for `Int / Int`.

The implementation must never reuse integer quotient or floor-division code for this operator.

### 10.4 Floor division

`~/` returns exact Int with the language-defined floor semantics.

The P2 plan historically called it truncating in one source comment; the normative `numeric-types.md` contract is authoritative.

### 10.5 Remainder

Integer `%` follows the floor-division remainder relation.

The kernel must test negative-operand combinations explicitly.

### 10.6 Exponentiation

`**` is part of the normative numeric surface and must be represented when admitted.

For:

```text
Int ** Int
```

the semantics include:

- nonnegative exponent -> exact Int;
- negative exponent -> Float;
- zero to negative exponent -> divide-by-zero failure.

This operation must not disappear because an implementation-plan sample enum omitted it.

### 10.7 Shifts and bit operations

Integer bit operations use infinite two’s-complement semantics.

Right shift is arithmetic floor division by a power of two.

Negative shift counts fail according to the language contract.

---

## 11. Float determinism

Float is the highest-risk primitive category because artifact reproducibility requires bit-stable behavior across supported hosts.

### 11.1 Required semantic basis

The normative model is IEEE-754 binary64.

For admitted operations the implementation must guarantee:

- the specified rounding behavior;
- no FMA contraction when the operation is separately `a * b` or `a + b`;
- signed-zero behavior required by the Float API;
- deterministic infinity/subnormal behavior;
- no observable NaN payload divergence under the language model.

### 11.2 Do not rely on undocumented host behavior

The architecture does not bless:

```text
"Rust/host did something reasonable"
```

as a semantic proof.

A host primitive may be used only when the compiler’s supported-platform contract guarantees the required result or when exhaustive/conformance evidence establishes the required operation behavior.

Otherwise use a software/reference implementation.

### 11.3 `sqrt`

If `sqrt` is admitted, the implementation must guarantee the normative rounding behavior on all supported targets.

A platform libm call is not automatically acceptable.

### 11.4 Transcendentals

Transcendental functions are excluded unless static and runtime execution use one deterministic implementation satisfying the normative contract.

### 11.5 NaN result normalization

If NaN payloads are unobservable by the language, an implementation may normalize produced NaNs **only if both static and runtime adapters observe the same language semantics**.

Do not erase signed zero; it is observable through the Float surface.

### 11.6 Static Float identity gate

`type.static-value.md` currently lists detailed floating-point static identity as explicitly deferred.

Therefore:

- the kernel may define operational Float results;
- static-value storage may preserve exact binary64 bits;
- artifact hashing/equality must continue to use the canonical static-value semantics implemented by the static-value architecture;
- no const-native design document may silently invent a new `staticEquivalent(Float, Float)` law.

If full cross-artifact Float static identity requires a normative amendment, that amendment is a gate for claiming complete Float const-native conformance.

---

## 12. Neutral primitive-kernel API

The shared kernel exposes semantic functions over neutral representations.

Example shape:

```rust
pub enum KernelIntRef<'a> {
    Small(i64),
    Big(&'a BigInt),
}

pub enum KernelInt {
    Small(i64),
    Big(BigInt),
}

pub enum NumericRef<'a> {
    Int(KernelIntRef<'a>),
    Float(f64),
}

pub enum NumericValue {
    Int(KernelInt),
    Float(f64),
}
```

This is illustrative.

The important properties are:

- no VM ownership;
- no static-store ownership;
- no semantic callable IDs;
- no query handles;
- no allocation identity exposed as semantics.

### 12.1 Input validation

The adapters validate language-level types before calling the kernel.

The kernel may still defend against impossible variants and return an internal invariant error in debug/test builds.

### 12.2 Output normalization

The kernel returns semantic values.

Adapters normalize those values into:

```text
StaticInt / StaticFloat / interned bytes
```

or:

```text
runtime immediate / LargeInt / Float / runtime object
```

without changing their language meaning.

---

## 13. Deterministic fault model

Operations with language-defined failures must not directly allocate runtime exceptions in the kernel.

Use a stable fault vocabulary, for example:

```rust
pub enum ConstNativeFault {
    DivideByZero,
    InvalidShiftCount,
    NonFiniteFloorDivision,
    InvalidIndex,
    InvalidConversion,
    // operation-specific additions
}
```

The exact list follows normative language failures.

### 13.1 Static adapter

The static adapter maps a kernel fault to the static-evaluation failure/raise representation required by the owning specification.

It does not instantiate a runtime error object.

### 13.2 Runtime adapter

The runtime adapter maps the same kernel fault to the canonical runtime raise/failure path.

### 13.3 Failure agreement

Verification pairs must test both success and failure.

For the same canonical operands:

```text
static operation -> corresponding static failure
runtime operation -> corresponding runtime failure
```

The public failure category and relevant arguments must agree.

---

## 14. Static evaluator adapter

The static adapter is deliberately thin.

Pipeline:

```text
selected exact call
    -> ConstNativeRegistry lookup
    -> argument type/arity contract already checked
    -> StaticValueRef decode
    -> neutral kernel arguments
    -> shared kernel/type algebra
    -> neutral result/fault
    -> StaticValueStore intern
    -> Reduced(value) / Invalid(...)
```

### 14.1 No redispatch

The adapter does not:

- inspect the source operator;
- search method tables;
- infer numeric result type independently;
- choose a different overload based on runtime-like operand tags.

Any operand-dependent semantic branch exists only where the exact selected callable’s normative semantics require it, such as the generic `Number` operations.

### 14.2 Result contract validation

In debug/assertion paths and focused tests, validate that the produced static value is compatible with the ordinary checker’s selected result type.

A mismatch is a compiler/kernel bug.

### 14.3 Static-value allocation

The adapter uses the canonical `StaticValueStore` APIs.

It never creates evaluator-private duplicate primitive value objects.

---

## 15. Runtime adapter

The runtime adapter follows the same semantic operation.

Pipeline:

```text
runtime call to exact native declaration
    -> VM argument decode
    -> neutral kernel arguments
    -> shared kernel/type algebra
    -> neutral result/fault
    -> canonical runtime representation / raise
```

### 15.1 Representation normalization

For Int, the runtime adapter normalizes small/large representations according to the existing runtime representation policy.

A result that mathematically fits the immediate representation may become immediate even if one input was a heap `LargeInt`.

### 15.2 No semantic fork

Existing runtime implementations that contain duplicate arithmetic logic must be migrated to the shared kernel before the operation is certified as const-native.

A wrapper around old runtime code is not enough if static execution uses independent logic.

---

## 16. Type-value const natives

Type-value operations need separate adapter treatment.

### 16.1 Shared owner

Operations such as:

```text
kind
shape
type equality
hash/fingerprint where specified
subtyping
equivalence
union
intersection
testability
admission/narrowing
type application
constructor projection
```

must reuse the canonical type algebra.

### 16.2 No primitive duplicate

Do not add a second union/intersection/subtyping implementation to `telos-const-kernel`.

### 16.3 Static adapter

The adapter converts `StaticValueData::Type(TypeId)` and canonical static arguments into the type-algebra API and interns the result back through the paired type/static-value stores.

### 16.4 Runtime adapter

Runtime type-value natives call the same lower type-algebra operation through the runtime type-value bridge.

This is required for static/runtime agreement.

---

## 17. Stable const-native semantic identity

Artifact-backed static evaluation introduces a requirement beyond an in-session `CallableId`.

A static result that consumed:

```text
Number.+(_)
```

must be invalidated if the compiler changes the semantic implementation of the authorized operation in a way that can change the result, even if the source declaration and selector are unchanged.

### 17.1 Identity structure

Conceptually:

```rust
pub struct ConstNativeSemanticIdentity {
    pub operation: StableConstNativeOperationId,
    pub semantic_revision: u32,
    pub semantic_fingerprint: [u8; 32],
}
```

The exact representation may be more compact.

### 17.2 Operation ID

The stable operation ID identifies the semantic operation, not a runtime function address.

Examples:

```text
numeric.add
numeric.true-div
numeric.floor-div
numeric.pow
int.shift-right
float.sqrt
string.concat
type.union
```

### 17.3 Semantic revision/fingerprint

Change it when executable semantics can change for the same inputs.

Do not change it for:

- refactoring;
- private function names;
- source formatting;
- code motion;
- performance optimization proven semantics-preserving.

### 17.4 Per-operation precision

Prefer per-operation semantic identities over one monolithic registry version.

Changing `Bytes.concat` should not invalidate static results that only used `Int.+`.

A global digest may still be derived for compatibility/header validation.

### 17.5 Artifact relation

Static IR records the exact stable callable target.

Its execution dependency identity also records the authorized const-native semantic identity.

On artifact load or static execution, the compiler verifies:

```text
stable callable
    -> current const-native registration
    -> matching semantic identity
```

A mismatch invalidates/rejects the stale static result rather than silently reusing it.

---

## 18. Static artifact interaction

The const-native subsystem does not publish Telos bodies for native operations.

Instead, `STATIC_BODIES` programs contain authorized native-call operations or stable call edges whose execution dependency includes the const-native semantic identity.

### 18.1 No fake body

Do not serialize a pseudo Telos body for `const native`.

### 18.2 Semantic body hash

A caller’s **direct body hash** includes the selected stable callable identity and the canonical static operation form used at that site.

It does not recursively copy the kernel implementation hash into the caller body hash.

### 18.3 Execution identity

The caller’s transitive execution identity includes the semantic identities of const-native operations reachable by its static program.

Therefore a kernel semantic revision invalidates consumed static results without pretending the source body changed.

### 18.4 Source-free execution

A source-free consumer does not need Universe source to execute an admitted const-native call.

It needs:

- canonical imported callable identity;
- current compiler/Universe registry;
- matching semantic operation identity;
- static body program that names the call.

---

## 19. Operation catalog construction procedure

Before implementation lands, build the final catalog mechanically from the authoritative surfaces.

### Step 1 — enumerate normative admitted semantic categories

From:

```text
docs/spec/lang/typing/static-evaluation.md §16
docs/spec/lang/numeric/numeric-types.md
String/Symbol/Bytes owning specs
type algebra specs
```

### Step 2 — enumerate exact Universe declarations

Use the generated native surface and source definitions.

### Step 3 — map semantic category to exact callable

For each operation record:

```text
owner
dispatch side
selector
parameter/result contract
normative semantic owner
kernel/algebra implementation
failure behavior
semantic revision
```

### Step 4 — identify unsupported normative operations

Any normative operation with no deterministic shared implementation remains **not admitted** until the kernel is available.

### Step 5 — identify accidentally proposed operations

A P2/example enum entry with no normative static-execution requirement is not automatically admitted.

### Step 6 — validate completeness

The final catalog is reviewed against the normative set.

This procedure specifically prevents omissions such as exponentiation.

---

## 20. Migration from `StaticIntrinsicRegistry`

Migration should be monotonic.

### CN1 — Preserve current exact authority test

Keep the existing invariant:

```text
Ready ordinary analysis
+ exact selected CallableId
+ registry membership
= static operation authorization
```

### CN2 — Introduce `const_native` module

Create:

```text
telos-semantic/src/const_native/mod.rs
telos-semantic/src/const_native/adapter.rs
```

with public documentation and missing-docs enforcement.

### CN3 — Replace operation vocabulary

Retire `StaticIntrinsicOperation::NumberAdd` in favor of the complete semantic operation vocabulary.

### CN4 — Add shared primitive kernel

Introduce or identify the lower shared crate.

Move semantics there before claiming const-native agreement.

### CN5 — Migrate runtime native implementations

Runtime adapters call the shared kernels.

### CN6 — Add Universe `const` modifiers

Only after matching registry entries and shared kernels exist, change the intended canonical declarations from:

```telos
native
```

to:

```telos
const native
```

### CN7 — Add bijection validation

Make mismatch a canonical Universe build failure.

### CN8 — Add semantic operation identities

Wire per-operation semantic identities into static execution dependency tracking.

### CN9 — Delete obsolete static-intrinsic paths

Once all static operation authorization goes through const-native or other explicitly owned semantic mechanisms, remove `static_intrinsic.rs` and compatibility exports/tests.

---

## 21. Verification architecture

Every registered operation requires paired static/runtime conformance evidence.

### 21.1 Registry tests

Verify:

- exact callable match authorizes;
- same selector on wrong owner does not;
- same owner/selector on wrong dispatch side does not;
- unresolved/invalid expression does not;
- user declaration cannot register;
- missing declaration fails registry construction where appropriate.

### 21.2 Universe bijection tests

Synthetic catalog tests:

1. `const native` declaration without registry row -> failure;
2. registry row naming plain `native` declaration -> failure;
3. duplicate mapping -> failure;
4. wrong selector/owner -> failure;
5. complete canonical set -> success.

### 21.3 Int vector tests

Include:

- zero;
- ±1;
- immediate boundary;
- one-limb and multi-limb big integers;
- very large positive/negative values;
- carry/borrow boundaries;
- division signs;
- floor remainder signs;
- large shifts;
- negative shift failures;
- exponentiation boundaries.

### 21.4 Mixed numeric tests

For every admitted generic Number operation test:

```text
Int, Int
Int, Float
Float, Int
Float, Float
```

where the language permits the pair.

### 21.5 Float bit-vector tests

Test:

- ±0;
- smallest/largest subnormal;
- smallest normal;
- max finite;
- ±infinity;
- multiple NaN inputs;
- rounding-boundary cases;
- overflow/underflow;
- cancellation to signed zero;
- `sqrt` edge cases.

Compare static and runtime results according to the normative static-equivalence rule.

### 21.6 String/Symbol/Bytes tests

Include:

- empty;
- ASCII;
- multibyte UTF-8;
- embedded zero bytes where Bytes permits them;
- long concatenations;
- boundary indices;
- invalid indices/failures.

### 21.7 Type algebra tests

Compare static and runtime type-value operations over:

- nominal types;
- generics;
- unions/intersections;
- exact types;
- type forms/kinds;
- associated projections after normalization;
- Dynamic boundaries where the operation is legal.

### 21.8 Failure agreement tests

Pair static/runtime tests for every language-defined failure branch.

### 21.9 Artifact invalidation test

Build a static result consuming one operation semantic identity.

Change only that operation’s semantic revision in a synthetic test.

Expected:

- the static-use dependency mismatches/invalidates;
- unrelated const-native users remain valid.

---

## 22. Cross-platform determinism gate

A const-native operation is not certified merely because it passes on one development host.

### 22.1 Required property

For the same canonical operands and operation semantic revision:

```text
static kernel result
```

must be the same language-semantic result on every supported compiler host.

### 22.2 CI strategy

For host-sensitive operations, maintain deterministic conformance vectors and run them on the supported CI target matrix.

### 22.3 Unsupported host behavior

If an operation cannot satisfy the contract on a supported host, it must not be const-native on that host unless the compiler provides a portable implementation.

Do not silently accept host divergence.

---

## 23. Performance architecture

Correctness dominates, but the architecture should avoid unnecessary translation.

### 23.1 Borrow neutral inputs

Large Int, String, and Bytes operands should be borrowed into kernel views where possible.

### 23.2 Normalize once

Avoid:

```text
StaticInt -> BigInt clone -> runtime-like wrapper -> BigInt clone -> StaticInt
```

when a borrowed neutral representation can perform the operation directly.

### 23.3 Result ownership

The kernel owns newly allocated large results.

Adapters consume them into their target representation.

### 23.4 No caches with semantic effect

Kernel caches are permitted only if they do not change:

- result;
- failure;
- budget behavior where the evaluator charges the operation;
- semantic fingerprint.

---

## 24. Budget accounting

The static evaluator, not the kernel, owns compile-time resource policy.

Before running an admitted operation, the static adapter derives a deterministic cost from semantic operand shape and charges the root static evaluation meter. The current cost record carries logical fuel and semantic bytes for the result. Evaluator-level accounting continues to own residual-node and call-depth limits.

Examples:

```text
Int add       ~ limb counts
Int multiply  ~ operand limb product or chosen deterministic model
String concat ~ input/output byte counts
Type union    ~ canonical type-algebra work units
```

Host wall-clock time is not semantic cost.

Cost arithmetic must be checked. If a cost calculation overflows, treat it as budget exhaustion instead of wrapping to a smaller charge. Charge the operation's fuel and semantic-byte cost together before the kernel runs so a rejected operation does not partially consume the meter.

The formulas are operation-specific. Integer arithmetic can use operand bit and limb counts; string operations can use input and output byte lengths. A formula must reflect the logical work and shape of the admitted semantic operation, not a host implementation's allocation strategy or timing.

Changing a deterministic cost formula is an evaluation-policy change and may require a budget-model revision. It does not necessarily change the operation's result semantic identity.

### 24.1 Implementation status

The current working tree contains pre-execution cost functions for the registered const-native subset. The cost catalog is incomplete, and static/runtime agreement and cost coverage have not passed all required gates. Every admitted operation needs a deterministic cost rule. The current subset does not establish that the full native catalog is implemented.

---

## 25. Diagnostics

The architecture should preserve distinctions among:

```text
declaration not legal here
const-native declaration not registered
registry target not declared const native
call is not exact
call selected a non-const native
operation is not admitted statically
kernel deterministic fault
compiler/kernel invariant failure
artifact semantic-operation mismatch
```

Do not collapse all failures into “native is not const”.

A registry mismatch diagnostic should print the stable semantic callable identity, not raw session IDs.

---

## 26. Security and trust boundary

Const-native is deliberately restrictive because it executes during compilation.

The subsystem must guarantee:

- no arbitrary native pointer invocation;
- no filesystem/network/process access;
- no environment-variable observation;
- no clock/random access;
- no locale dependence;
- no runtime module-state reads;
- no global mutable runtime caches visible to semantics;
- bounded allocations under evaluator policy;
- no object identity leaks.

The shared kernel is effectively part of the trusted semantic computing base and should remain small and dependency-light.

---

## 27. Interaction with `measure`

`packages/measure` must not receive any measure-specific const-native operation.

The package should execute using:

- ordinary Telos-bodied static callables;
- generic static dispatch;
- the same general Int/Number primitive operations available to all programs.

In particular, Rational normalization may require:

```text
while
local mutation
%
~/
comparison
negation
```

Those operations must work because the language’s general static callable/const-native architecture supports them, not because the compiler recognizes Rational or units.

---

## 28. Non-goals

This architecture does not provide:

- user-defined compile-time native plugins;
- FFI at compile time;
- arbitrary pure native inference;
- automatic const qualification of every deterministic-looking native;
- a replacement for Telos-bodied `const fn`;
- domain-specific compiler intrinsics for units;
- symbolic algebra over native operations;
- unrestricted host math libraries;
- authored const trait requirements.

---

## 29. Completion criteria

Const-native architecture is implemented when all of the following are true:

1. `StaticIntrinsicRegistry` is retired or reduced to no independent semantic authority;
2. `ConstNativeRegistry` is keyed by exact selected callable identity;
3. every production registration resolves to canonical Universe only;
4. every registered callable is authored `const native`;
5. every authored `const native` callable has exactly one registry row;
6. static evaluation never invokes arbitrary host/runtime-native code;
7. admitted primitive operations use one shared deterministic kernel for static and runtime adapters;
8. type-value operations reuse one canonical type algebra;
9. `/`, `~/`, `%`, `**`, mixed numeric behavior, and bit operations match `numeric-types.md`;
10. deterministic faults map coherently to static and runtime behavior;
11. const-native operation semantic identities participate in static execution dependency identity;
12. a semantic kernel change invalidates only consumers of the changed operation when possible;
13. cross-platform conformance tests pass for every admitted host-sensitive operation;
14. static/runtime agreement tests cover successful and failing cases;
15. no measure-specific or package-specific native operation exists.

At that point, `const native` is a small, auditable bridge between Telos semantic call authority and deterministic primitive execution rather than a general permission to run native code during compilation.
