# Runtime intrinsic fast-path decisions

Status: **RATIFIED**  
These rulings are normative for the runtime-intrinsics implementation. A later change that contradicts one of them must update this ledger explicitly and explain the semantic/performance reason.

## RIF-D001 — Exact callable identity is the authority root

Runtime intrinsic recognition is never based on selector spelling, owner spelling, or source syntax alone.

The compiler must bind an intrinsic to the exact callable selected by semantic analysis.

## RIF-D002 — Runtime intrinsic identity is distinct from existing native intrinsic identity

`RuntimeIntrinsicOperation` is a separate execution-optimization channel from `NativeIntrinsicId`.

The two may describe related operations, but they have different compatibility, lowering, and runtime lifecycles.

## RIF-D003 — Operation identity and representation shape are separate

`NumberMul` names canonical semantics.

`ImmediateIntImmediateInt` names one physical execution lane.

Do not create semantic operation IDs such as `NumberMulIntInt` merely to encode representation.

## RIF-D004 — Semantic type does not imply physical representation

Static `Int` includes immediate Int and LargeInt.

A site may be semantically authorized for Int while requiring a runtime representation guard for an immediate-i64 executor.

## RIF-D005 — Representation proof is explicit

Every intrinsic lowering site records one of:

```rust
RuntimeRepresentationProof::Guarded(shape)
RuntimeRepresentationProof::Guaranteed {
    shape,
    basis: RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
}
```

A guaranteed site performs no release-mode representation eligibility check.

## RIF-D006 — Runtime guards protect representation, not dispatch authority

The normal scalar guard checks only physical value shape.

It does not perform class lookup, selector lookup, method lookup, inline-cache probing, world-generation validation, or callable identity validation.

Those facts are proved before execution.

## RIF-D007 — `Value::class()` is not the scalar intrinsic guard

Immediate scalar fast paths inspect raw representation metadata.

General class projection is too broad and would reintroduce object-model work unrelated to the physical lane.

## RIF-D008 — Guard and kernel execute in one interpreter event

Do not emit a portable `GuardIntPair; AddInt` sequence.

`TryRuntimeIntrinsic` performs representation selection and the canonical kernel within one VM dispatch.

## RIF-D009 — The portable bytecode surface remains small

The portable VM exposes only the generic intrinsic execution forms required by the control-flow contract.

Operation-specific forms such as `GuardedAdd`, `GuardedMul`, `IntAddLocalLocal`, etc. are not permanent portable bytecodes.

## RIF-D010 — Runtime executor identity may be specialized

Artifact materialization resolves operation + representation proof into a compact VM-local executor such as `IntAddI64`.

This executor identity is runtime metadata and is not serialized as a host pointer.

## RIF-D011 — Portable proof metadata and hot runtime metadata are different structures

Portable sites retain semantic identity and validation information.

Resolved runtime sites retain only the executor/input-plan/flags needed on the hot path.

Successful execution must not repeatedly read cold proof metadata.

## RIF-D012 — The first executor dispatch is a compact enum dispatcher

The baseline implementation uses a compact resolved executor enum and out-of-line execution helper.

A materialization-only function-pointer executor may be benchmarked later, but is not the initial contract.

## RIF-D013 — Main interpreter arms stay microscopic

`run_until_inner` must not contain large operation matches or cold intrinsic diagnostics.

Telos interpreter layout sensitivity is a design constraint even where exact regression magnitude varies by build/layout.

## RIF-D014 — Successful intrinsic execution bypasses callable activation

A hit does not create a Telos call frame or native activation context.

It enters the shared canonical kernel below the source/native activation ABI.

## RIF-D015 — Successful intrinsic execution uses the VM stack as its default ABI

Operands are read directly from the existing value stack.

No `InvocationLayout`, `ArgumentView`, native argument array, or temporary `Vec<Value>` is constructed.

## RIF-D016 — Miss must preserve fallback-compatible operands

A `TryRuntimeIntrinsic` representation miss must leave the logical operands usable by the ordinary fallback path.

The bytecode/CFG spec defines the exact stack-transfer form.

## RIF-D017 — Bilateral scratch machinery is cold-only

Intrinsic execution is attempted before `ReserveScratchLocal`, `ReleaseScratchLocal`, candidate arming, or reflected-preference machinery.

A successful hit executes none of that work.

## RIF-D018 — Intrinsic hit is the fallthrough path

The common hit path must not require an unconditional success jump after `TryRuntimeIntrinsic`.

The fallback block is cold and explicitly transferred to on miss.

## RIF-D019 — Generic dispatch is not the LargeInt slow path by design

Once an intrinsic has complete semantic-domain authority, failure of the immediate-i64 lane should enter the intrinsic's LargeInt/mixed semantic slow lane.

Generic Telos dispatch is reserved for semantics the intrinsic does not cover.

## RIF-D020 — Coverage is explicit

Sites distinguish:

```rust
IntrinsicCoverage::FastShapeOnly
IntrinsicCoverage::CompleteSemanticDomain
```

The first safe slice may use `FastShapeOnly`; mature canonical numeric operations target `CompleteSemanticDomain`.

## RIF-D021 — Integer overflow is not a miss

Immediate Int `+`, `-`, or `*` overflow remains inside the canonical integer intrinsic.

It promotes the result according to Telos integer semantics.

## RIF-D022 — Immediate overflow promotion avoids temporary operand BigInts

For two immediate i64 operands, exact i128 arithmetic is used where sufficient before final normalization/allocation.

The implementation must not construct two temporary `BigInt` operands simply to perform overflow promotion.

## RIF-D023 — LargeInt inputs are borrowed, not cloned for convenience

Complete-domain LargeInt kernels borrow heap operands where legal and end those borrows before heap mutation/result insertion.

Comparisons/hashes must avoid result BigInt allocation.

## RIF-D024 — Float lanes are immediate and allocation-free

Canonical Float arithmetic/predicates operate directly on the immediate binary64 representation.

Guaranteed Float lanes have no representation guard.

## RIF-D025 — Comparison predicates are first-class intrinsic targets

`<`, `<=`, `>`, `>=`, and compare operations must be eligible for RIF rather than remaining generic sends solely because they are predicate-shaped calls.

## RIF-D026 — Predicate + branch fusion is a runtime execution-plan optimization

When a Boolean intrinsic feeds an immediate conditional branch, runtime materialization may compare and branch directly without materializing the Boolean on the stack.

This does not create a combinatorial portable opcode family.

## RIF-D027 — Operand-source quickening is runtime-local

Local/local, local/constant, and constant/local operand acquisition may be encoded in the resolved runtime input plan.

Portable artifacts remain semantic and do not grow `IntAddLocalConst`-style variants.

## RIF-D028 — Existing in-place superinstruction constraints apply to RIF quickening

Quickening must preserve branch legality, spans, stack transfer, validator invariants, cache indexing, and step/debug semantics.

It must not casually relayout portable control flow.

## RIF-D029 — Virtualization outranks runtime intrinsics

If an aggregate or intermediate can be eliminated entirely through scalar replacement/virtualization, do that instead of materializing it for an intrinsic.

## RIF-D030 — Primitive entry and RIF share canonical kernels

There is one semantic implementation per canonical operation.

The native/source entry wraps the kernel with ABI/activation behavior; the runtime intrinsic reaches the same kernel through a representation-specialized executor.

## RIF-D031 — Runtime intrinsic metadata participates in native compatibility

Native catalog fingerprinting must include the runtime-intrinsic mapping.

A runtime with different intrinsic bindings must not silently accept an executable compiled against another mapping.

## RIF-D032 — Portable site identity is the bytecode's semantic source of truth

The bytecode references a runtime-intrinsic site.

It does not duplicate operation identity in instruction operands in a way that could disagree with the site.

## RIF-D033 — Artifact admission revalidates all persisted authority

Decoded intrinsic metadata is untrusted until admission verifies callable identity, operation mapping, representation proof, authority class, coverage, operand count, and native/certificate anchors.

## RIF-D034 — Host pointers are never serialized

Artifacts persist stable semantic metadata only.

Runtime executor pointers, VM object handles, world generations, cache entries, and process-local addresses are materialization products.

## RIF-D035 — Intrinsic behavioral flags are derived, not artifact-authored

Properties such as operand count, allocation, raising, decline, reentrancy, and environment requirements come from the trusted canonical operation descriptor.

Portable artifacts cannot assert arbitrary flags to widen optimization eligibility.

## RIF-D036 — First authority class is exact callable

The initial implementation emits `ExactCallable` authority only.

Current-world/virtual target caches are deferred.

## RIF-D037 — Decline semantics are never erased implicitly

A `MayDecline` candidate cannot be treated as total unless the intrinsic contract separately proves totality on the selected representation/domain.

## RIF-D038 — Fallback reuses existing Telos semantics

Intrinsic miss enters the existing selected/generic path.

The intrinsic executor does not implement a second method resolver or bilateral semantics engine.

## RIF-D039 — Source wrappers require explicit certification

No VM AST-text peepholes are allowed.

A source wrapper is intrinsic-authorized only through a stable certificate bound to callable identity, body/semantic digest, delegated canonical operation, and normalization/version information.

## RIF-D040 — Read-only structural operations precede mutation

Lengths, raw equality/hash, projections, and indexed reads may be optimized after scalar numeric operations.

Mutation intrinsics are deferred until heap-byte accounting, GC/write-barrier, resource, and aliasing contracts are explicit.

## RIF-D041 — Allocation is governed by semantic result, not execution tier

Entering RIF never itself justifies allocation.

Immediate arithmetic, comparisons, Float operations, predicates, lengths, raw equality, immediate hashes, tuple/data reads, and Option-wrapped indexed reads are zero-allocation on their ordinary successful lanes.

## RIF-D042 — `Some` wrapping remains allocation-free

Where Telos represents `Some` through value metadata, RIF uses that representation.

Do not allocate an Option object for an indexed-read fast path.

## RIF-D043 — Existential carriers fail closed initially

Until a shared existential unwrapping contract exists, existentially wrapped operands miss the intrinsic path rather than duplicating unboxing semantics inside executors.

## RIF-D044 — RIF does not create a private safepoint system

Intrinsic execution obeys the VM's existing GC/execution-control legality.

opt.runtime.safepoint-polling-fast-path owns common reactor/safepoint polling optimization.

## RIF-D045 — Allocating kernels keep operands rooted

When an intrinsic may allocate, live operands remain GC-visible until it is safe to release them and the result is published before the next observing safepoint.

## RIF-D046 — Error/provenance parity is mandatory

Intrinsic and ordinary execution agree on error kind, payload, bounds/resource behavior, numeric policy, source span/call-site attribution, exception propagation, and observable identity.

## RIF-D047 — Cold diagnostics stay cold

Successful execution does not routinely inspect selector strings, source strings, stable callable references, primitive keys, or proof/certificate diagnostics.

Those are consulted only for validation or exceptional paths.

## RIF-D048 — Rich lowering-site identity is the target

Intrinsic facts attach to the exact lowering/call edge, not merely selector or naked source range.

The key must be able to distinguish source identity, site kind, interpolation identity, and bilateral orientation where needed.

## RIF-D049 — The same intrinsic publication mechanism serves all selected calls

Bilateral operators, ordinary operators, unary methods, normal statically selected calls, and certified wrappers all consume the same runtime-intrinsic substrate.

## RIF-D050 — Runtime micro-op runs are post-baseline

Short nonallocating/nonreentrant intrinsic runs may later execute under one interpreter dispatch when safepoint/stepping rules allow.

The first RIF implementation must not depend on this optimization.

## RIF-D051 — Catalog expansion is evidence-driven

The initial forcing sequence is small Int arithmetic and comparisons, then Float and read-only structural operations.

Do not implement the complete catalog before the first slice proves semantic safety and measurable structural removal.

## RIF-D052 — Hard successful-hit invariants are testable requirements

A successful immediate scalar hit must be demonstrably free of class lookup, selector work, IC/method lookup, callable activation, argument ABI construction, bilateral scratch/candidate setup, and unintended heap allocation.

These are acceptance criteria, not aspirational comments.

## RIF-D053 — Guard code generation is verified empirically

Source-level helper shape is insufficient.

The implementation must inspect compiler output and benchmark the guard/executor path so the intended combined representation test and predictable branch actually materialize.

## RIF-D054 — Performance measurement treats interpreter layout as a controlled variable

Historical Telos results show code-layout sensitivity, including cases where merely adding an opcode arm correlated with regression.

RIF benchmarks must therefore compare equivalent builds carefully and avoid attributing all movement to semantic work removal without layout controls.

## RIF-D055 — Compatibility versions are chosen from implementation-time HEAD

Do not hard-code stale schema/ABI numbers in the architectural decision.

At landing time, inspect current executable schema, portable bytecode ABI, and opcode-tag allocation, then increment/reserve from the actual branch state.

## RIF-D056 — No hidden semantic shortcuts

If activation performs required authority, interception, environment, checked-return, or other observable behavior, RIF is not legal unless the intrinsic contract explicitly preserves that behavior.

In those cases use exact selected invocation or the generic path.

## RIF-D057 — The governing rule

The subsystem follows one rule:

> Prove semantics once. Validate artifacts once. Guard only physical representation when necessary. Execute directly on VM values. Stay inside intrinsic authority across semantic slow lanes. Allocate only when the semantic result requires it. Re-enter generic dispatch only when the intrinsic genuinely does not cover the operation.

## RIF-D058 — Post-emission transforms require a complete independent-entry inventory

No quickener/fuser may physically skip an instruction based on the pre-RIF partial branch-target helper.

opt.bytecode.cfg-transform-safety establishes one complete in-memory relative-branch/independent-entry barrier and migrates existing fusion to it. opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion consume that barrier.

## RIF-D059 — Dispatch-eliding quickening consumes the shared execution-control batching contract

The current VM services execution control and the GC/reactor safepoint before every opcode.

Baseline RIF remains one opcode and can land independently.

Any optimization that physically skips producer/consumer opcode dispatches — including opt.bytecode.runtime-input-quickening, opt.bytecode.predicate-branch-fusion and opt.runtime.intrinsic-micro-runs — may do so only when opt.runtime.safepoint-polling-fast-path says the logical operations may legally execute between service points. RIF does not define a private exception.

## RIF-D060 — Guaranteed representation has a dedicated proof owner

Operation-specific tickets do not infer `Guaranteed` from semantic type.

opt.proof.guaranteed-representation-proofs owns the first admissible guarantee basis, `CanonicalDomain`, which the loader can independently revalidate from the trusted operation/callable semantic domain and runtime representation ABI. Static Int is not canonical-immediate because LargeInt is legal.

Compiler-local range/dataflow guarantees remain guarded until a separately ratified stable evidence/certificate format exists.

## RIF-D061 — Deferred cold scratch is not a lexical compiler local

opt.bytecode.scratch-free-hot-lowering cold blocks emit runtime scratch slots using the historical `FunctionState.num_locals` depth captured at the source site.

Finalization-time cold emission must update peak `max_slots` but must not mutate current lexical `locals`, `num_locals`, or ordinary local-name bookkeeping via `reserve_pack_scratch`.

## RIF-D062 — Exhaustive executable surfaces land atomically with artifact support

Because live artifact conversion exhaustively matches `Bytecode` and `ExecutableSemanticPool`, new RIF bytecode/pool variants must land with corresponding opt.artifact.artifact-validation-and-parity portable capture/admission/materialization support, or with an explicit fail-closed conversion in the same buildable change.

A long-lived source-only executable format is not permitted.

## RIF-D063 — Behavioral execution contracts are lane-specific

`RuntimeIntrinsicOperation` owns semantic identity, not one universal allocation/reentrancy/fusion profile.

Structural operand/result counts come from an operation descriptor. Behavioral flags come from the trusted exact execution-lane contract selected by:

```text
exact callable binding
+ representation shape
+ coverage
```

This is required because lanes of the same operation can differ materially. For example, immediate Int multiplication may allocate on overflow while Float multiplication is nonallocating.

Artifact rows never author these flags.

## RIF-D064 — Canonical-domain guarantees describe the complete exact callable domain

A typed native arm constraining an argument does not by itself prove the receiver representation.

For example, the `Number.*(_)` `arm = "Float"` callable remains owned by `Number`; its exact-callable domain must be treated as representation-variable unless the complete callable domain proves otherwise.

opt.proof.guaranteed-representation-proofs therefore prefers exact callables such as `Float.isFinite`, `Bool.not`, or `Char.codePoint` whose whole semantic domain can be proven canonical.
