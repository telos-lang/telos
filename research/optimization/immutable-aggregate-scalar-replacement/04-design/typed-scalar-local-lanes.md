# Typed scalar local lanes — provisional architecture

Status: DERIVED / SOURCE-GROUNDED. This refines T0151 interaction with IASR; it is not an implementation authorization.

## Ownership split

T0148 narrows materialized ProductStorage. It does not narrow virtual IASR leaves in frames.

T0151 owns physical VM local lanes narrower than Value.

The IASR semantic model should remain representation-neutral:

    VirtualLeafLocation = ValueLocal | TypedScalarLocal | ...

with T0151 deciding when a scalar leaf can inhabit TypedScalarLocal.

## Why the current Value stack cannot simply shrink selected slots

Today one numeric local index is simultaneously:
- a FunctionState local slot;
- an offset into VM.stack: Vec<Value>;
- an offset into parked FiberObject.stack: Vec<Value>;
- the key basis for open upvalues;
- the operand domain of GetLocal/SetLocal/ReserveScratchLocal/ReleaseScratchLocal;
- the max_slots/artifact validation domain.

A physically mixed-width slot array would break this one-index invariant and force every ordinary local access, stack shift, upvalue capture, fiber park/resume and validator to understand variable byte offsets.

That is too invasive for the first typed-local slice.

## Preferred first physical design: scalar side stack

Keep the universal stack unchanged:

    value_stack: Vec<Value>

Add a non-reference scalar side stack:

    scalar_stack: Vec<u64>

One u64 lane can carry:
- I64 bit pattern;
- F64 bits;
- Bool;
- Symbol payload;
- other proven pointer-free 64-bit scalars later.

Callable/executable metadata assigns each typed local a ScalarLaneKind and a scalar-lane index.

Conceptually:

    ScalarLocalLayout {
        lanes: Box<[ScalarLaneKind]>,
    }

    ScalarLaneKind = I64 | F64 | Bool | Symbol

Do not put ObjRef or universal Value payloads in this side stack.

## Activation storage

Each activation needs a scalar-frame base and count.

Two implementation shapes are plausible:

1. add scalar_offset to CallFrame;
2. maintain a parallel per-frame scalar-offset vector so CallFrame remains unchanged.

The second avoids widening every CallFrame but adds one parallel state vector to VM/Fiber and one indexed lookup when typed bytecodes execute. Measure both before choosing.

At frame entry:

    scalar_base = scalar_stack.len()
    scalar_stack.resize(scalar_base + callable.scalar_slot_count, 0)

At ordinary/non-local unwind:

    scalar_stack.truncate(frame.scalar_base)

Fiber park/resume must move/swap scalar_stack and any scalar-frame-base state alongside Value stack, frames, open upvalues and control stack.

## GC

The initial scalar side stack contains no references and is not scanned.

This is a principal advantage over a mixed generic lane representation: root classification remains static and cheap.

If a future lane may contain a reference, it needs a separate precise root descriptor and should not be added under T0151's first scalar-only contract.

## Local bytecodes

Do not add a branch to every existing GetLocal/SetLocal to ask whether a slot is typed.

Prefer explicit typed-local operations or runtime-prepared equivalents:

    GetScalarLocal(kind, lane)
    SetScalarLocal(kind, lane)

When executed as logical standalone operations:
- GetScalarLocal boxes/materializes a canonical Value onto the universal operand stack;
- SetScalarLocal consumes/checks a universal Value and stores raw bits.

Those standalone conversions are boundaries, not the hot target.

## Hot scalar-to-scalar execution

Existing runtime-intrinsic machinery already has:
- I64/F64/Bool specialized executors;
- local/constant producer quickening;
- branch fusion;
- proof-authorized guard elision.

But existing producer plans acquire Value and normal intrinsic hits return/push Value. Therefore merely adding typed storage while using the current intrinsic executor unchanged creates repeated box/unbox traffic.

The profitable path needs a scalar transform such as:

    typed local producer(s)
      -> raw intrinsic kernel
      -> typed local destination / fused branch

without constructing intermediate Value.

This can reuse the runtime-overlay pattern:
- discover GetScalarLocal / intrinsic / SetScalarLocal or branch sequences;
- prepare a compact runtime-local transform plan;
- execute raw u64/i64/f64 inputs directly;
- on guarded miss, reconstruct canonical Value operands and jump to the existing semantic fallback.

Logical portable bytecode can remain explicit and auditable while the runtime overlay removes conversion traffic on the proven hit path.

## Integer overflow

Current IntAddI64/IntSubI64/IntMulI64 kernels return Value because an i64 overflow may promote to BigInt and allocate.

An I64 typed destination is legal only when proof establishes the result remains I64, or when a guard/miss path can:
1. reconstruct canonical Values;
2. execute the existing promotion-capable semantic kernel;
3. leave the result in Value representation.

A typed lane must never silently wrap.

Float/Bool/Symbol have simpler fixed-width domains but still require exact semantic/provenance authority.

## Conversion boundaries

Typed local -> Value when crossing:
- ordinary dynamic/unboxed-unaware call ABI;
- generic whole-value store;
- reflection;
- materialized aggregate component that expects Value;
- source closure capture in first scope;
- synthetic deopt capture unless a typed shared-capture design exists;
- debug/local inspection that requires a Value.

Value -> typed local only when exact proof validates the lane representation.

## Capture policy

First T0151 slice should not invent typed upvalues.

For source closure capture, decline typed storage or box/switch the binding to Value before the capture boundary.

Semantic-while fallback makes this especially important. T0145 can keep Money leaves virtual as Values using the synthetic multi-leaf Value-upvalue bridge, but those leaves should remain Value lanes when the fallback must share mutable state.

Therefore first T0151 may not narrow the canonical Ecom mutable accumulator even if IASR removes its Data allocation. That is acceptable: T0151 is a later residual optimization.

A later typed-upvalue design would need a shared mutable scalar cell with open/closed semantics equivalent to Upvalue<Value>, plus fiber and GC integration.

## IASR integration

VirtualProductStorage must not encode ValueLocal as semantic identity.

After T0151 proof/lane selection:

    Money(Int-proven-I64)
      -> VirtualLeafLocation::TypedScalarLocal(I64, lane)

while an unproven Int leaf remains:

    VirtualLeafLocation::ValueLocal(slot)

Mixed virtual products are allowed conceptually.

Materialization converts each leaf through its canonical logical Value boundary before existing ConstructData/BuildStatic* unless a later storage-direct proof authorizes a narrower bridge.

## Frame pressure accounting

Current IASR Value leaf: 16 bytes.
Typed scalar leaf: 8 bytes in scalar_stack.

But activation overhead includes scalar-base metadata and possible vector growth. Savings matter only for enough live typed slots or sufficiently hot operations.

M3/T0151 telemetry should report:
- scalar slots per activation;
- peak scalar_stack bytes;
- Value slots avoided;
- conversions to/from Value;
- scalar-to-scalar intrinsic hits;
- fallback reconstructions;
- frame metadata overhead;
- fiber parked scalar bytes.

## Artifact implications

Current portable prototypes serialize max_slots, upvalue captures and local_names but no scalar-lane layout.

A source-free executable needs stable scalar layout/proof authority, so T0151 requires an artifact schema extension or a stable recipe from which runtime preparation reconstructs the layout.

Do not serialize process-local scalar buffer offsets.

## First admissible scope

Restrict initial typed locals to:
- non-captured compiler-proven locals;
- scalar-only I64/F64/Bool/Symbol;
- no references;
- no source-visible address/identity;
- statically bounded lifetime within one activation;
- operations with proof-backed scalar-to-scalar runtime intrinsic support;
- explicit Value bridge at every unsupported boundary.

Defer:
- typed upvalues;
- typed call ABI;
- reference lanes;
- arbitrary mixed-width operand stack;
- register allocation/JIT concerns.

## Decision

Keep IASR Value-leaf implementation as the first product-elimination architecture. T0151 should be layered afterward using a separate pointer-free scalar side stack plus fused scalar producer/consumer execution if profiling proves Value traffic remains material.