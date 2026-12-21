# Runtime intrinsic fast-path architecture

Status: **RATIFIED IMPLEMENTATION TARGET**  
Scope: runtime intrinsic authority, execution architecture, representation guards, VM integration, fallback boundaries, and optimization hierarchy.

## 1. Purpose

Runtime intrinsics remove work that is semantically redundant once the compiler has already proved the exact Telos operation selected at a call site.

A runtime intrinsic is:

> A pre-authorized, pre-resolved execution plan for a canonical Telos operation, executed directly over runtime value representations without replaying Telos method dispatch or callable activation.

A runtime intrinsic is **not**:

- selector-specialized dynamic dispatch;
- a shortened native call;
- an inline-cache entry with a different name;
- a second implementation of the standard library;
- a VM peephole inferred from method spelling;
- a license to weaken Telos error, authority, allocation, or observable identity semantics.

The architecture exists to make the following transformation legal and explicit:

```text
ordinary Telos call
  -> selector/candidate resolution
  -> method identity
  -> activation
  -> native/source ABI
  -> canonical operation

runtime intrinsic
  -> already-proved operation identity
  -> minimal representation selection
  -> canonical operation
```

The optimization boundary is therefore **above the canonical semantic kernel and below callable activation**.

---

## 2. Normative optimization hierarchy

Lowering and runtime specialization must prefer the strongest applicable optimization in this order:

```text
compile-time evaluation / constant folding
        ↓
virtualization / scalar replacement
        ↓
unguarded runtime intrinsic
        ↓
guarded runtime intrinsic
        ↓
intrinsic semantic slow lane
        ↓
exact statically selected direct call
        ↓
generic Telos dispatch
```

This ordering is normative.

Consequences:

1. Do not materialize an aggregate solely so an intrinsic can read it if virtualization can remove the aggregate.
2. Do not emit a guarded intrinsic when representation analysis has already proved the required physical shape.
3. Do not re-enter generic method dispatch merely because a fast representation lane misses when the same authorized intrinsic has a semantic slow lane.
4. Use direct selected invocation when callable activation remains semantically required.
5. Use generic dispatch only when the call is not safely covered by stronger proof.

RIF and opt.call.statically-selected-direct-invoke therefore have different boundaries:

```text
opt.call.statically-selected-direct-invoke
  selected target
    -> callable activation
    -> kernel

RIF
  resolved intrinsic site
    -> representation lane
    -> kernel
```

---

## 3. Architectural invariant: prove once, execute many

The semantic system is the authority source.

```text
checker / semantic resolution
  -> exact selected callable
  -> intrinsic registry binding
  -> runtime intrinsic lowering site
  -> executable semantic site
  -> artifact validation
  -> runtime materialization
  -> compact resolved executor
  -> canonical kernel
```

The VM never discovers intrinsic eligibility from:

- selector text;
- class names;
- method names;
- runtime hierarchy search;
- source-body pattern matching;
- a successful inline-cache probe.

If a runtime site exists, semantic eligibility has already been proved and artifact admission has already validated the persisted proof.

The hot path must not re-prove those facts.

---

## 4. Identity layers

The implementation must keep the following identities distinct.

| Identity | Meaning | Example |
|---|---|---|
| callable identity | exact Telos declaration selected | canonical typed `Number.+(_)` arm |
| operation identity | stable semantic kernel family | `NumberAdd` |
| semantic domain | language-level values for which the operation is defined | `Int × Int` |
| representation lane | physical value shape optimized by one executor | immediate Int × immediate Int |
| representation proof | whether that shape needs a runtime test | `Guarded` or `Guaranteed` |
| authority | why activation may be bypassed | exact callable / certified wrapper |
| coverage | whether only one shape or the complete semantic domain is intrinsic | fast-shape-only / complete-domain |
| runtime input plan | how operands are physically obtained | stack / local-local / local-const |
| runtime executor | compact VM-local implementation identity | `IntAddI64` |
| cold proof metadata | persisted validation/debug information | callable, anchor, shape, authority |

No single enum should collapse these concepts.

In particular, `RuntimeIntrinsicOperation` must not encode VM object handles, class IDs, world generations, input locations, or runtime cache state.

---

## 5. Shared operation vocabulary

The stable operation vocabulary belongs in a VM-independent common layer, conceptually:

```text
telos-common/src/runtime_intrinsic.rs
```

Representative initial shape:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicOperation {
    NumberAdd,
    NumberSub,
    NumberMul,

    NumberLess,
    NumberLessEqual,
    NumberGreater,
    NumberGreaterEqual,
    NumberCompare,
    NumberNegate,

    FloatIsFinite,
    FloatIsInfinite,
    FloatIsNaN,

    BoolNot,
    CharCodePoint,

    StringByteCount,
    StringRawEquals,
    StringHash,

    ListLength,
    ListRawAt,
    // append only with a canonical shared kernel and explicit contract
}
```

The enum is implementation metadata, not Telos syntax.

Operation identity names semantics. It does not imply a particular representation.

For example:

```text
RuntimeIntrinsicOperation::NumberAdd
  + Guarded(ImmediateIntImmediateInt)
      -> IntAddI64

RuntimeIntrinsicOperation::FloatIsFinite
  + Guaranteed {
        shape: Float,
        basis: CanonicalDomain,
    }
      -> FloatIsFinite
```

---

## 6. Native metadata and registry

Canonical native declarations publish runtime-intrinsic identity separately from existing semantic/native intrinsic metadata.

Conceptually:

```rust
pub runtime_intrinsic: Option<RuntimeIntrinsicOperation>,
```

on the native surface specification.

The native declaration may use metadata such as:

```rust
runtime_intrinsic = NumberMul
```

This channel is distinct from existing `NativeIntrinsicId`. The two have different meanings:

- `NativeIntrinsicId` is existing native/semantic metadata;
- `RuntimeIntrinsicOperation` authorizes a VM execution projection of a canonical operation.

The semantic registry is keyed by exact callable identity, not selector:

```rust
CallableId -> RuntimeIntrinsicBinding
```

A binding describes the canonical operation, legal execution shapes, and whether the **entire exact-callable semantic domain** has a canonical physical shape. There must be no second handwritten selector table in the VM.

Typed native arms do not automatically imply a canonical receiver representation. For example, a `Number.*(_)` arm whose argument arm is `Float` is still owned by `Number`; unless the exact callable domain proves both operands have one physical shape, its binding remains representation-variable and the call site stays guarded.

Native catalog fingerprinting must include the runtime-intrinsic mapping so a compiled executable cannot silently load against a runtime whose canonical mapping changed while signatures remained compatible.

---

## 7. Semantic authority

The first implementation authorizes only exact selected callables.

Conceptually:

```rust
pub enum RuntimeIntrinsicAuthoritySpec {
    ExactCallable,
    CertifiedWrapper,
}
```

The initial emitted class is `ExactCallable`.

For bilateral operators, `CandidateBinding::Exact(callable)` is the initial authority source. The selected callable must already be non-overridable for that site according to existing semantic evidence.

Eligibility additionally requires:

- exact callable identity;
- operation-registry match;
- proven entry evidence;
- no checked/intercepted boundary that callable bypass would violate;
- no required invocation-dependent call environment;
- a supported representation lane;
- decline behavior either proven impossible for the lane or represented in the intrinsic execution contract;
- exact orientation where bilateral semantics require it.

Current-world / virtual authority caching is explicitly not part of the first implementation.

Future dynamic authority classes may exist, but they must not cause hierarchy lookup inside the fast opcode. A stale authority cache misses to the ordinary path.

---

## 8. Rich lowering-site identity

Runtime intrinsic semantic facts must be attached to the exact selected-call edge.

Do not use a naked `SourceRange` as the long-term identity if multiple semantic events can share a range.

The target key is conceptually:

```rust
pub struct RuntimeIntrinsicSiteKey {
    pub site: LoweringSite,
    pub orientation: Option<BilateralOrientation>,
}
```

where `LoweringSite` already carries source identity, range, lowering-site kind, and interpolation identity where applicable.

The same publication mechanism must serve:

- bilateral operators;
- ordinary operators;
- unary methods;
- ordinary statically selected calls;
- certified wrappers.

There must not be separate intrinsic systems for operator syntax and ordinary call syntax.

---

## 9. Representation proof

Semantic type and physical representation are different.

The required model is:

```rust
pub enum RuntimeRepresentationProof {
    Guarded(RuntimeIntrinsicFastShape),
    Guaranteed {
        shape: RuntimeIntrinsicFastShape,
        basis: RuntimeRepresentationGuaranteeBasis,
    },
}

pub enum RuntimeRepresentationGuaranteeBasis {
    CanonicalDomain,
}
```

### Guarded

The semantic operation is authorized, but current values may have more than one physical representation.

Example:

```text
semantic domain: Int × Int

possible physical values:
  immediate i64 Int
  heap LargeInt
```

An immediate-i64 executor therefore requires a representation test.

### Guaranteed

A dedicated physical-representation proof owner (opt.proof.guaranteed-representation-proofs, or an explicitly equivalent durable compiler/semantic proof) proves the exact physical form needed by the executor.

Semantic type spelling alone is never the guarantee. In particular, static `Int` does not imply immediate i64.

The proof must survive lowering, artifact capture/admission, and executable materialization.

The release-mode intrinsic performs no representation eligibility test.

This distinction is mandatory in the first data model even though first-wave sites remain guarded until a durable representation proof exists.

---

## 10. Guards protect representation only

The runtime guard answers only:

> Are the operands physically represented in the form required by this execution lane?

It must not answer:

> Is this still the correct method?

For immediate binary Int execution, the conceptual guard is:

```text
lhs is raw immediate Int
AND
rhs is raw immediate Int
```

For the current 16-byte `Value`, that means tag/wrapper metadata only.

The optimized pair check should target one common miss branch rather than repeated general-purpose introspection. Conceptually:

```rust
let bad =
    ((lhs_meta ^ RAW_INT_BITS) |
     (rhs_meta ^ RAW_INT_BITS))
    & RAW_TAG_AND_DEPTH_MASK;

if bad != 0 {
    return slow_or_miss();
}
```

The exact expression is implementation-specific and must be assembly/benchmark verified.

The normal intrinsic hot path must not call `Value::class()`.

It must not probe:

- class hierarchy;
- method tables;
- inline caches;
- selector interners;
- dispatch-world state;
- `MethodObject`;
- callable metadata.

Those facts belong to semantic proof and artifact admission.

---

## 11. Guard and execution are one VM event

The portable instruction stream must not use:

```text
GuardIntPair
AddInt
```

because that pays two interpreter dispatches and two copies of shared per-op VM overhead.

Guarding and execution are fused:

```text
TryRuntimeIntrinsic #site
```

A resolved site may internally mean `GuardedIntAddI64`, but operation-specific guarded forms are runtime executor identities, not a family of permanent portable bytecodes.

The two portable conceptual operations are:

```rust
Bytecode::TryRuntimeIntrinsic(RuntimeIntrinsicSiteId)
Bytecode::RuntimeIntrinsic(RuntimeIntrinsicSiteId)
```

`TryRuntimeIntrinsic` supports a representation miss/fallback edge.

`RuntimeIntrinsic` is emitted only when both semantic authority and required representation are guaranteed.

---

## 12. Portable proof metadata versus hot runtime metadata

Portable artifacts preserve rich proof information.

Conceptually:

```rust
pub struct PortableRuntimeIntrinsicSiteV1 {
    pub operation: PortableRuntimeIntrinsicOperationV1,
    pub callable: StableCallableRef,
    pub representation: PortableRuntimeRepresentationProofV1,
    pub authority: PortableRuntimeIntrinsicAuthorityV1,
    pub orientation: Option<PortableBilateralOrientationV1>,
    pub native_anchor: Option<NativeAnchorId>,
    pub coverage: PortableIntrinsicCoverageV1,
}
```

Artifact admission validates that record and materializes compact runtime metadata:

```rust
pub struct ResolvedRuntimeIntrinsic {
    pub executor: RuntimeIntrinsicExecutor,
    pub input_plan: RuntimeIntrinsicInputPlan,
    pub flags: RuntimeIntrinsicExecutionFlags,
}
```

The successful hot path must not touch diagnostic strings, selector strings, stable callable references, primitive keys, source hashes, or semantic proof records.

Cold proof/debug metadata may remain available separately for validation and exceptional diagnostics.

---

## 13. Executor materialization

Representation shape is folded into executor identity during materialization.

Do not perform:

```text
switch operation
  -> switch representation
      -> execute
```

for every hit.

Materialization resolves the pair once:

```rust
pub enum RuntimeIntrinsicExecutor {
    IntAddI64,
    IntSubI64,
    IntMulI64,

    IntLessI64,
    IntLessEqualI64,
    IntGreaterI64,
    IntGreaterEqualI64,

    FloatAddF64,
    FloatSubF64,
    FloatMulF64,
    FloatLessF64,

    FloatIsFinite,
    FloatIsInfinite,
    FloatIsNaN,

    BoolNot,
    CharCodePoint,

    StringByteCount,
    StringRawEquals,
    StringHash,

    ListLength,
    ListRawAt,
}
```

The first implementation should use a compact resolved enum and an out-of-line executor dispatcher.

A materialization-only function-pointer executor may be benchmarked later, but it is not required by the architecture and is not serialized.

---

## 14. Interpreter integration

The main interpreter arm must remain microscopic:

```rust
Bytecode::TryRuntimeIntrinsic(site) => {
    self.execute_try_runtime_intrinsic(site)?;
}

Bytecode::RuntimeIntrinsic(site) => {
    self.execute_runtime_intrinsic(site)?;
}
```

Operation-specific matching, cold failure logic, and diagnostics belong out of line.

This requirement exists because Telos performance work has demonstrated meaningful sensitivity to interpreter code size and layout. The exact magnitude is benchmark-dependent, but layout sensitivity is an established constraint.

The implementation must therefore avoid:

- one portable opcode per operation;
- one portable opcode per operand-location combination;
- large operation matches inline in `run_until_inner`;
- cold diagnostics embedded in the hot arm.

---

## 15. Stack-resident intrinsic ABI

The default runtime intrinsic ABI consumes operands directly from the VM stack.

Binary shape:

```rust
let len = self.stack.len();
let lhs = self.stack[len - 2];
let rhs = self.stack[len - 1];

match execute(site, lhs, rhs)? {
    IntrinsicOutcome::Hit(result) => {
        self.stack[len - 2] = result;
        self.stack.truncate(len - 1);
    }
    IntrinsicOutcome::Miss => {
        // stack remains fallback-compatible
        branch_to_cold_fallback();
    }
}
```

Required invariant:

> A representation miss leaves the logical operands available to the generic fallback exactly as required by the fallback contract.

The successful path constructs none of:

- `InvocationLayout`;
- `ArgumentView`;
- native argument buffers;
- temporary `Vec<Value>`;
- source/native activation frames.

---

## 16. Activation boundary

A successful runtime intrinsic executes below native/source activation.

It performs zero:

- selector lookup or interning;
- inline-cache probes;
- hierarchy or method lookup;
- `MethodObject` lookup;
- `CallFrame` creation;
- `NativeMethodContext` creation;
- native context push/pop;
- native activation-depth updates;
- `InvocationLayout` construction;
- `ArgumentView` construction;
- native argument staging;
- type/conformance environment materialization;
- checked-return activation machinery unless the intrinsic contract explicitly requires equivalent behavior.

The intrinsic and ordinary primitive entry share the canonical semantic kernel, not the activation ABI.

---

## 17. Bilateral lowering and cold fallback

Intrinsic hits must execute before bilateral scratch machinery.

Required CFG:

```text
evaluate lhs
evaluate rhs
TryRuntimeIntrinsic
  hit
    -> result
    -> hot continuation

  genuine miss
    -> cold fallback
    -> preserve/spill only now if required
    -> ReserveScratchLocal
    -> existing bilateral candidate machinery
    -> existing invocation/fallback
    -> ReleaseScratchLocal
```

A successful intrinsic hit must execute zero:

- `ReserveScratchLocal`;
- `ReleaseScratchLocal`;
- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`.

This is a P0 acceptance condition.

Fallback is the existing Telos path. The intrinsic executor does not implement a second resolver.

---

## 18. Hot-path fallthrough

The successful intrinsic path must be laid out as the hot fallthrough path.

Avoid:

```text
TryRuntimeIntrinsic
Jump success
cold fallback
success:
```

Prefer a CFG in which hit continues directly and miss transfers to a cold block.

This matters because every avoidable bytecode dispatch also carries interpreter bookkeeping such as execution-control and safepoint servicing.

The exact branch encoding belongs to `BYTECODE-CONTRACT.md`, but the architectural rule is fixed: **hit is the common path; cold fallback must not impose an unconditional success jump**.

---

## 19. Fast lane and semantic slow lane

An intrinsic can cover more than one physical representation of the same canonical operation.

Required model:

```rust
pub enum IntrinsicCoverage {
    FastShapeOnly,
    CompleteSemanticDomain,
}
```

The first safe implementation may begin with `FastShapeOnly`.

The mature target for canonical numeric operations is `CompleteSemanticDomain`:

```text
IntAdd intrinsic
  immediate × immediate
    -> i64 hot lane

  immediate × LargeInt
    -> integer intrinsic slow lane

  LargeInt × immediate
    -> integer intrinsic slow lane

  LargeInt × LargeInt
    -> integer intrinsic slow lane

  value outside authorized semantic domain
    -> generic fallback
```

Once callable authority is known, LargeInt should not require replaying method dispatch merely because the i64 representation lane was unavailable.

---

## 20. Integer arithmetic contract

The immediate lanes for `+`, `-`, and `*` are:

```text
raw immediate representation test
  -> machine operation
  -> overflow branch
  -> immediate result
```

No heap allocation occurs when the result remains immediate.

Overflow is not an intrinsic miss.

Overflow enters a canonical integer promotion slow path.

For immediate i64 operands, use exact wide arithmetic where mathematically sufficient:

```text
i64 + i64 -> exact i65 -> representable in i128
i64 - i64 -> exact i65 -> representable in i128
i64 * i64 -> exact i128
```

The promotion path should:

1. compute the exact wide result;
2. enforce Telos integer resource/bit limits;
3. normalize the result;
4. allocate a LargeInt only if required.

Do not construct two temporary `BigInt` operands merely to represent two already-known i64 values.

The optimized path must be differential-tested against the canonical integer kernel.

---

## 21. LargeInt intrinsic slow lanes

Complete-domain integer executors should borrow LargeInt operands directly from heap storage.

Conceptual pattern:

```rust
let result = {
    let lhs_big = borrow_large_int(lhs);
    let rhs_big = borrow_large_int(rhs);
    integer_kernel(lhs_big, rhs_big, limit)?
};

// heap borrows end before result insertion
normalize_integer_result(result, &mut vm.heap)
```

Do not clone LargeInt operands solely to enter the kernel.

Comparisons and hashes should avoid result BigInt allocation entirely.

---

## 22. Float contract

Float is an immediate binary64 representation and has no LargeFloat counterpart.

A guarded Float lane therefore requires only raw Float representation checks.

A guaranteed Float lane requires no runtime representation check.

The hot path is:

```text
load payload bits
  -> reinterpret f64
  -> host FP operation
  -> construct immediate Float
```

Initial Float coverage should include arithmetic, comparisons, and predicates such as finite/NaN/infinite where canonical semantics permit direct host operations.

---

## 23. Comparisons and branch fusion

Numeric comparisons are first-class intrinsic operations:

```text
<
<=
>
>=
<=>
```

They must not remain generic sends merely because they are predicates.

Immediate integer comparison is:

```text
representation guard
  -> signed compare
  -> immediate Bool
```

There is no arithmetic overflow or result allocation.

When a Boolean-producing intrinsic is immediately consumed by control flow, materialization may fuse:

```text
compare
  -> produce Bool
  -> JumpIfFalse
```

into:

```text
compare
  -> branch
```

This is a runtime execution-plan optimization, not a new portable opcode family.

---

## 24. Read-only structural intrinsics

After scalar numeric operations, prioritize read-only operations whose result is immediate or already stored.

Examples:

- String byte count;
- String raw equality;
- String hash;
- List/Array/Vector/Slice/Tuple/Bytes length;
- raw indexed reads;
- tuple/data projection;
- byte reads.

These operations must share canonical storage/indexing helpers with ordinary primitive execution.

Do not independently reproduce bounds, normalization, equality, or indexing semantics inside RIF.

---

## 25. Allocation policy

Normative rule:

> Intrinsic execution allocates only when the semantic result requires heap representation.

Expected zero-allocation successful lanes include:

- immediate Int arithmetic without promotion;
- Float arithmetic;
- numeric comparisons;
- Bool operations;
- Char operations;
- Float predicates;
- bounded hashes returning immediate Int;
- collection lengths;
- String byte count;
- String raw equality;
- tuple/data reads;
- Option-producing indexed reads.

Telos `Some` metadata wrapping is immediate, so a read returning `Some(existing_value)` must not allocate an Option object.

Operations such as String concatenation/slicing may still allocate because the semantic result requires a new heap object.

RIF eliminates activation/dispatch overhead; it does not weaken identity or allocation semantics.

---

## 26. Mutation policy

Initial RIF coverage is pure/read-only.

Mutation fast paths are deferred until heap mutation contracts are explicit for:

- exact byte accounting;
- GC accounting;
- write barriers;
- resource limits;
- aliasing behavior;
- mutation-specific safepoint requirements.

Do not fast-path container mutation by directly reaching into backing storage before those contracts are settled.

---

## 27. Certified source wrappers

A trivial source wrapper may acquire intrinsic authority only through an explicit compiler/checker certificate.

The certificate must bind at least:

- stable callable identity;
- body/semantic digest;
- delegated canonical callable;
- delegated intrinsic operation;
- semantic/compiler normalization version;
- trusted admission status.

No AST-text matching is permitted in `telos-core`.

A certified wrapper must be observationally equivalent to the delegated kernel for result, errors, effects, authority, and source-visible behavior.

Once certified, the wrapper may bypass both source-frame and native-activation overhead.

---

## 28. Runtime input quickening

The portable artifact remains semantic. Runtime materialization may specialize operand acquisition.

Conceptually:

```rust
pub enum RuntimeIntrinsicInputPlan {
    Stack,

    UnaryLocal(u16),

    BinaryLocalLocal(u16, u16),
    BinaryLocalConst(u16, u16),
    BinaryConstLocal(u16, u16),
}
```

A pattern such as:

```text
GetLocal a
GetLocal b
TryRuntimeIntrinsic #12
```

may be quickened to a resolved input plan that reads locals directly and skips redundant producer work.

Physical dispatch elision is subject to **two additional correctness prerequisites**:

1. a complete in-memory independent-entry/branch-target inventory (opt.bytecode.cfg-transform-safety), because the pre-RIF `Chunk::branch_targets()` does not enumerate every live conditional branch form;
2. the shared execution-control batching contract from opt.runtime.safepoint-polling-fast-path, because the current VM services execution control and GC/reactor safepoints before every opcode.

Without those prerequisites the runtime may discover/record a candidate plan, but it must not physically skip logical producer dispatches in the default execution mode.

Once enabled, quickening must preserve:

- complete branch-target legality;
- source spans;
- stack transfer;
- validator invariants;
- cache indexing;
- execution-control/safepoint legality;
- exact step/debug semantics where enabled.

Do not create portable opcode families such as `IntAddLocalLocal`, `IntAddLocalConst`, etc.

---

## 29. Runtime intrinsic runs

A later optimization may execute short certified runs of nonallocating/nonreentrant intrinsic micro-operations within one interpreter dispatch.

This is interpreter quickening, not JIT compilation.

It is legal only when execution-control semantics permit batching: no due GC/reactor service, no exact stepping requirement, and no operation that may re-enter unexpectedly.

This is explicitly post-baseline work. The first RIF implementation must not depend on it.

---

## 30. Safepoint and execution-control policy

RIF does not define a private safepoint system.

It uses the VM's normal safepoint and execution-control legality rules.

opt.runtime.safepoint-polling-fast-path owns reduction of common reactor/safepoint polling overhead **and the shared legality contract for batching multiple logical bytecodes between service points**.

Baseline RIF opcodes can land before opt.runtime.safepoint-polling-fast-path because one intrinsic remains one ordinary dispatch-loop instruction.

The plans are complementary:

- baseline RIF reduces generic dispatch/activation inside one VM instruction;
- opt.runtime.safepoint-polling-fast-path reduces the common prefix cost of remaining VM operations;
- opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion/opt.runtime.intrinsic-micro-runs may physically remove additional dispatch-loop iterations only under opt.runtime.safepoint-polling-fast-path's batching/service-cadence contract.

Intrinsic kernels that allocate must leave live operands rooted until allocation is safe and must publish the result before the next safepoint boundary that can observe it.

---

## 31. Error and provenance parity

Intrinsic execution must preserve canonical Telos behavior for:

- error kind;
- error payload;
- integer/resource limits;
- division rules;
- bounds behavior;
- source span;
- call-site attribution;
- exception propagation;
- observable identity and equality semantics.

Cold source/diagnostic metadata may be consulted only when an error actually occurs.

The successful fast path must not pay routine diagnostic processing cost.

---

## 32. Existential carriers

The initial implementation fails closed for existentially wrapped operands unless a shared, centrally specified unwrapping contract is introduced.

Initial behavior:

```text
supported raw representation
  -> intrinsic lane

existential carrier
  -> intrinsic miss / ordinary path
```

Do not duplicate existential unboxing semantics independently inside intrinsic executors.

---

## 33. Structural operation descriptor and execution-lane contract

Behavioral properties are not operation-wide.

One operation may have multiple physical lanes with different runtime behavior. Canonical `NumberMul` is the forcing example:

```text
ImmediateIntImmediateInt
    -> checked i64 multiply
    -> may allocate only on overflow promotion

FloatFloat
    -> direct f64 multiply
    -> does not allocate
```

The trusted metadata therefore has two levels.

### Operation structural descriptor

```rust
pub struct RuntimeIntrinsicOperationDescriptor {
    pub operands: u8,
    pub result_count: u8,
}
```

This owns representation-independent stack facts.

### Exact execution-lane contract

```rust
pub struct RuntimeIntrinsicExecutionLaneContract {
    pub totality: IntrinsicTotality,

    pub may_allocate: bool,
    pub may_raise: bool,
    pub may_decline: bool,

    pub requires_call_environment: bool,
    pub requires_caller_authority: bool,
    pub requires_native_context: bool,

    pub may_reenter: bool,

    pub supports_branch_fusion: bool,
    pub supports_input_quickening: bool,
    pub supports_micro_run: bool,
}
```

The runtime/compiler derives the lane contract from the trusted exact binding plus:

```text
representation shape
coverage
```

Portable artifacts do not supply arbitrary behavioral flags.

This exact-lane contract drives:

- totality/decline eligibility;
- materialized runtime flags;
- quickening eligibility;
- branch-fusion eligibility;
- micro-run eligibility;
- safepoint/allocation expectations;
- test generation.

The operation structural descriptor alone drives operand/result-count validation.

---

## 34. Canonical kernel factorization

Primitive/native entry and RIF must share semantic kernels.

Required layering:

```text
ordinary primitive/native entry
  -> activation / ABI checks
  -> canonical kernel
                  ↑
runtime intrinsic executor
  -> representation lane
  -> canonical kernel
```

Prohibited layering:

```text
primitive implementation A
intrinsic reimplementation B
```

Shared helpers must own the exact semantics of:

- integer arithmetic/promotion;
- numeric comparison;
- String raw equality/hash/byte count;
- collection length;
- index normalization/bounds;
- structural reads.

---

## 35. Initial operation priority

The implementation order is:

1. immediate Int `+`, `-`, `*`;
2. Int `<`, `<=`, `>`, `>=`;
3. comparison + branch fusion;
4. Float arithmetic and predicates;
5. collection and String lengths;
6. indexed reads with allocation-free Option wrapping;
7. String byte count/hash/raw equality;
8. certified trivial source wrappers;
9. integer equality/hash witnesses for Map/Set;
10. Range/iterator stepping;
11. complete-domain LargeInt lanes;
12. expensive math;
13. mutation only after accounting contracts are complete.

Catalog expansion is evidence-driven. Do not implement a broad catalog before the first numeric slice demonstrates both semantic parity and structural runtime savings.

---

## 36. Hard hot-path acceptance criteria

A successful immediate `Int + Int` intrinsic hit must show zero:

- `Value::class()` calls;
- selector decoding or interning;
- inline-cache probes;
- hierarchy lookup;
- method lookup;
- `MethodObject` lookup;
- source `CallFrame` creation;
- native activation;
- `NativeMethodContext` creation;
- `InvocationLayout`;
- `ArgumentView`;
- native argument buffers;
- temporary `Vec<Value>`;
- type/conformance environment materialization;
- `ReserveScratchLocal`;
- `ReleaseScratchLocal`;
- bilateral candidate setup;
- Telos heap allocation when the result remains immediate.

The target successful shape is:

```text
one intrinsic interpreter dispatch
  + representation guard when required
  + machine operation
  + stack/result update
```

For `Guaranteed` sites:

```text
0 release-mode representation eligibility checks
```

---

## 37. Guard acceptance criteria

For guarded binary immediate operations, the normal runtime guard is limited to physical representation of the operands.

Target:

```text
two metadata tests
  -> one common predicted miss branch
```

or an equivalent/lower-cost machine sequence.

Class checks are not acceptable as the normal scalar intrinsic guard.

Callable/method/world checks are not acceptable on every execution.

The actual compiler output must be inspected and benchmarked; source-level helper shape alone is not sufficient evidence.

---

## 38. Allocation acceptance criteria

The following successful ordinary lanes must allocate zero Telos heap objects:

- immediate Int arithmetic without promotion;
- Float arithmetic;
- numeric comparisons;
- Bool/Char immediate operations;
- Float predicates;
- collection length;
- String byte count/raw equality;
- immediate-result hashes;
- tuple/data projection;
- Option-producing indexed reads.

Development/performance instrumentation must make accidental allocation in these lanes observable.

---

## 39. Runtime observability

Development/performance builds should expose counters sufficient to distinguish intrinsic behavior:

```text
intrinsic_attempts
intrinsic_fast_hits
intrinsic_slow_lane_hits
intrinsic_representation_misses
intrinsic_generic_fallbacks
intrinsic_overflow_promotions
intrinsic_allocations
intrinsic_wrapper_elisions
intrinsic_branch_fusions
intrinsic_quickened_sites
```

Counters should be aggregatable by operation/site family.

The purpose is to separate:

- guard cost;
- shape-miss rate;
- semantic slow-lane use;
- generic fallback;
- allocation;
- fusion/quickening effectiveness.

---

## 40. Non-goals of the first implementation

The baseline implementation does not include:

- JIT compilation;
- machine-code generation;
- tracing;
- general adaptive optimization;
- mutable-container fast paths;
- arbitrary source-body optimization;
- serialized host function pointers;
- operation-specific portable opcode explosion;
- virtual/current-world intrinsic target caching.

Those can be evaluated only after the baseline architecture is measured.

---

## 41. Final execution model

```text
                         semantic analysis
                               │
                    proves exact callable
                    proves intrinsic authority
                               │
                               ▼
                    runtime intrinsic lowering
                               │
                               ▼
                        portable proof
                               │
                      artifact admission
                  validates semantic/native identity
                               │
                               ▼
                     resolved runtime site
                               │
              ┌────────────────┴────────────────┐
              │                                 │
      Guaranteed representation        Guarded representation
              │                                 │
              │                         minimal representation
              │                               test
              │                          ┌──────┴──────┐
              │                          │             │
              │                       fast lane   semantic slow lane
              │                          │             │
              └──────────────────────────┴──────┬──────┘
                                                │
                                         canonical kernel
                                                │
                                         result publication
                                                │
                                         hot continuation

Only when the intrinsic does not cover the required semantics:
                                                │
                                                ▼
                                      generic Telos fallback
```

The governing rule is:

> **Prove semantics once. Validate artifacts once. Guard only physical representation when necessary. Execute directly on VM values. Stay inside intrinsic authority across semantic slow lanes. Allocate only when the semantic result requires it. Re-enter generic dispatch only when the intrinsic genuinely does not cover the operation.**
