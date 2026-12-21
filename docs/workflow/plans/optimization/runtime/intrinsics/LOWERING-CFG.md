# Compiler lowering and CFG integration

Status: **RATIFIED IMPLEMENTATION SPECIFICATION**

This document defines how compiler-proven runtime intrinsic sites are inserted into executable bytecode without paying bilateral scratch/dispatch overhead on successful hits.

The central lowering requirement is:

> Evaluate source operands exactly once, attempt the intrinsic while they are still stack-resident, and create bilateral scratch state only on the cold generic fallback edge.

---

## 1. Current implementation and the cost to remove

Current `Compiler::compile_bilateral_binary` begins by reserving two scratch locals:

```text
ReserveScratchLocal(left)
compile lhs
SetLocal(left)
Pop

ReserveScratchLocal(right)
compile rhs
SetLocal(right)
Pop
```

It later reloads them with `GetLocal` before candidate dispatch.

This has important generic semantics, but it is the wrong successful RIF shape.

`ReserveScratchLocal`/`ReleaseScratchLocal` are not metadata-only operations. At runtime they:

- finish a matching bilateral dispatch-world lease;
- insert/remove a stack slot;
- scan and relocate open-upvalue indices at/above the insertion/removal point.

Therefore a successful intrinsic must not execute them merely to preserve operands for a fallback that is not taken.

---

## 2. Target fast-path shape

For an eligible single-orientation bilateral site:

```text
compile lhs
compile rhs

TryRuntimeIntrinsic(site, operands=2, miss -> deferred_cold_fallback)

hot continuation
```

The successful path executes no scratch reservation, no operand spill/reload, and no bilateral candidate machinery.

The miss edge retains:

```text
[..., lhs, rhs]
```

and transfers to a deferred cold fallback block.

---

## 3. Why the cold fallback is deferred

An inline generic fallback would normally require either:

- an unconditional success jump paid by every intrinsic hit; or
- making intrinsic hit the taken branch rather than fallthrough.

The ratified architecture keeps the hot hit as fallthrough and avoids an additional success opcode.

Therefore RIF introduces compiler support for **deferred cold blocks**.

A function's normal executable body ends at its terminal return. Intrinsic fallback stubs are appended after that terminal path and are reachable only by explicit branch.

Conceptually:

```text
main body:

    compile lhs
    compile rhs
    TryRuntimeIntrinsic miss -> cold_17

continuation_17:
    ... ordinary hot code ...
    ...
    Return


deferred cold region:

cold_17:
    ... construct generic bilateral scratch state ...
    ... existing generic candidate semantics ...
    Jump continuation_17
```

Normal fallthrough never reaches the cold region.

---

## 4. Deferred fallback record

During main-body emission, record enough information to emit the cold stub later.

Conceptually:

```rust
struct DeferredRuntimeIntrinsicFallback {
    try_ip: usize,
    continuation_ip: usize,

    source_range: SourceRange,

    kind: DeferredRuntimeIntrinsicFallbackKind,

    active_local_depth: u16,
}
```

For bilateral fallback, the kind contains the already-published semantic/candidate information needed to reuse the existing generic lowering.

Conceptually:

```rust
enum DeferredRuntimeIntrinsicFallbackKind {
    BilateralSingleCandidate {
        orientation: BilateralOrientation,
        direct_selector: u16,
        reflected_selector: u16,
        operator: u16,
        validate_ordering: bool,
    },
}
```

Exact representation may follow current compiler conventions.

Do not store/re-evaluate operand ASTs in the deferred record.

The operands arrive on the stack from the `TryRuntimeIntrinsic` miss edge.

---

## 5. Evaluation order

Main-body emission remains:

```text
compile lhs
compile rhs
```

in source order.

Each expression executes exactly once.

The intrinsic uses those values directly.

On miss, the same two values enter the cold fallback.

No AST operand is recompiled/re-evaluated.

Therefore side effects and exceptions during operand evaluation preserve existing Telos order.

---

## 6. Cold-only scratch construction

At cold-block entry:

```text
[..., lhs, rhs]
```

Capture the active lexical-local depth from the original site:

```text
scratch_base = active_local_depth
left_slot    = scratch_base
right_slot   = scratch_base + 1
```

The cold block emits:

```text
ReserveScratchLocal(left_slot)
ReserveScratchLocal(right_slot)

SetLocal(right_slot)
Pop

SetLocal(left_slot)
Pop
```

Given current `ReserveScratchLocal` semantics, each reservation inserts the local beneath the operand temporaries. After the spill:

```text
[..., left_local=lhs, right_local=rhs]
```

The generic candidate path can then reuse the current scratch-based bilateral lowering.

This work occurs only after intrinsic miss.

---

## 7. Cold scratch slots and compiler local accounting

Deferred scratch slots are dynamic cold-only locals.

They are not live on the hot path.

The compiler must nevertheless account for their maximum slot index in whatever metadata/validation bounds local indices.

Required invariant:

```text
hot path:
    no runtime slot exists for deferred scratch

cold block:
    ReserveScratchLocal creates slot(s)
    ...
    ReleaseScratchLocal removes slot(s)
    Jump continuation

continuation:
    frame local layout exactly matches hot path
```

Future lexical locals may reuse numeric indices after the original site because deferred scratch is released before rejoin.

The cold-block emitter must use the **captured `FunctionState.num_locals` value from the source site**, not the ambient compiler local depth at finalization time.

Critical implementation rule: finalization-time cold emission must not call the ordinary `reserve_pack_scratch()` helper, because that helper calls `add_local()` and mutates lexical compiler state.

Introduce an explicit deferred-scratch emission API that:

- emits raw `ReserveScratchLocal`/`ReleaseScratchLocal` instructions for the historical slot IDs;
- updates `FunctionState.max_slots`;
- does not mutate `locals`, `num_locals`, or ordinary local-name bookkeeping.

Flush deferred blocks after the normal terminal `Return` but before `max_slots` is frozen, the `FunctionState` is popped, or `Chunk::fuse_superinstructions()` runs. Every callable-finalization path must use the same ordering.

---

## 8. Bilateral dispatch-world lease semantics

Current `ReserveScratchLocal` finishes a matching bilateral dispatch-world lease.

Moving scratch reservation to the cold edge changes when this cleanup executes:

- intrinsic hit: no bilateral candidate world is required and no scratch cleanup is performed;
- intrinsic miss: cold `ReserveScratchLocal` clears any matching stale lease **after operand evaluation and before generic candidate world capture**.

This preserves the important generic invariant: candidate lookup after a miss observes the world current after the new operands' evaluation effects.

The intrinsic hit does not consult or reuse a bilateral dispatch world.

A successful intrinsic must therefore not call `begin_bilateral_dispatch_world`, `ensure_bilateral_dispatch_world`, or `finish_bilateral_dispatch_world` merely for compatibility with generic lowering.

---

## 9. Cold generic candidate reuse

After spilling operands, reuse existing generic bilateral lowering rather than reimplementing dispatch.

For direct orientation:

```text
GetLocal(left_slot)
GetLocal(right_slot)
emit_bilateral_candidate(direct_selector, Direct)
```

For reflected orientation:

```text
GetLocal(right_slot)
GetLocal(left_slot)
emit_bilateral_candidate(reflected_selector, Reflected)
```

All existing candidate semantics remain:

- proven invocation when available;
- call-environment path where required;
- `TryInvokeExact` residual probe;
- `ArmBilateralCandidate` private-decline handling;
- existing source-span attachment.

The intrinsic executor does not duplicate these rules.

---

## 10. Cold success

When the generic candidate succeeds:

1. perform existing result validation such as `ValidateOrdering` when required;
2. release right/left scratch slots;
3. jump back to the recorded hot continuation with exactly one result on the operand stack.

Conceptually:

```text
generic result
ReleaseScratchLocal(right_slot)
ReleaseScratchLocal(left_slot)
Jump continuation_ip
```

The release operations remove the inserted locals beneath the result, preserving the result at the top of the stack.

---

## 11. Cold exhaustion

When the single generic candidate exhausts:

```text
GetLocal(left_slot)
GetLocal(right_slot)
RaiseUnsupported(...)
```

`RaiseUnsupported` remains the canonical exhaustion path and performs the existing bilateral-world cleanup/error construction.

There is no rejoin on this edge.

Do not invent an intrinsic-specific unsupported error.

---

## 12. Deferred block placement

Deferred RIF cold blocks are emitted only after the function's normal terminal path.

Requirements:

- no normal fallthrough enters a cold block;
- each `TryRuntimeIntrinsic.miss_offset` is patched to its cold label;
- each successful cold block jumps to its original continuation;
- source spans use the original call/operator range;
- CFG validation sees both forward miss and backward rejoin edges;
- block emission is deterministic.

If the compiler already has an equivalent out-of-line/deferred block mechanism at implementation time, reuse it. Otherwise RIF owns adding the minimal generic facility required by this contract.

---

## 13. Branch patching

Use central patch helpers.

Required patch lifecycle:

```text
main emission:
    try_ip = emit TryRuntimeIntrinsic { miss_offset: 0 }
    continuation_ip = chunk_len()
    record deferred fallback

function finalization:
    cold_ip = chunk_len()
    patch try_ip.miss_offset -> cold_ip

    emit cold fallback

    emit/patch Jump -> continuation_ip
```

Do not calculate relative offsets manually at every call site.

Backward rejoin jumps must use the same relative-offset validation rules as existing jumps.

---

## 14. First bilateral eligibility lookup

The compiler consumes the semantic product.

Conceptually:

```rust
fn runtime_intrinsic_for_bilateral(
    &self,
    range: SourceRange,
    orientation: BilateralOrientation,
) -> Option<&RuntimeIntrinsicLoweringSpec>
```

The actual lookup should use `RuntimeIntrinsicSiteKey` / `LoweringSite`, not remain permanently range-only.

The helper does not:

- inspect selector spelling;
- recompute types;
- query the native registry;
- decide exact vs virtual;
- infer representation.

Those were semantic-analysis responsibilities.

---

## 15. Compiler emission helper

Recommended responsibility:

```rust
fn emit_runtime_intrinsic_site(
    &mut self,
    spec: &RuntimeIntrinsicLoweringSpec,
    range: SourceRange,
) -> Result<u16, CompilerError>
```

It:

1. adds/deduplicates the executable intrinsic proof;
2. obtains site index;
3. validates the local structural operand count against the descriptor;
4. emits either `TryRuntimeIntrinsic` or `RuntimeIntrinsic` according to proof/control-flow requirements;
5. records any deferred fallback.

It does not execute semantic eligibility logic.

---

## 16. Choosing `TryRuntimeIntrinsic` versus `RuntimeIntrinsic`

Compiler decision is mechanical from the semantic spec.

### Emit `RuntimeIntrinsic`

When the validated site has no normal miss edge, initially:

```text
representation = Guaranteed {
    shape,
    basis: CanonicalDomain
}
AND operation/coverage does not require generic fallback
```

### Emit `TryRuntimeIntrinsic`

When:

```text
representation = Guarded(...)
AND FastShapeOnly
```

or another admitted partiality condition requires fallback.

For complete-domain executors, the representation fast-lane miss remains inside intrinsic execution; only cases genuinely outside coverage use the miss edge.

---

## 17. Bilateral one-candidate target CFG

Final baseline CFG:

```text
# HOT MAIN BODY

<compile lhs>
<compile rhs>

TryRuntimeIntrinsic site, operands=2, miss -> cold_fallback

continuation:
    ... surrounding expression ...


# COLD REGION AFTER NORMAL FUNCTION EXIT

cold_fallback:
    ReserveScratchLocal(left)
    ReserveScratchLocal(right)

    SetLocal(right)
    Pop
    SetLocal(left)
    Pop

    GetLocal(receiver)
    GetLocal(argument)

    <existing emit_bilateral_candidate>
    [ValidateOrdering]

    ReleaseScratchLocal(right)
    ReleaseScratchLocal(left)
    Jump continuation

unsupported:
    GetLocal(left)
    GetLocal(right)
    RaiseUnsupported
```

This is the required structural target for the first bilateral RIF slice.

---

## 18. Hot-path structural acceptance

For an intrinsic hit in the one-candidate bilateral path, emitted/executed bytecode must contain zero dynamic executions of:

```text
ReserveScratchLocal
SetLocal for bilateral preservation
Pop for bilateral preservation
GetLocal reload for bilateral preservation
ReleaseScratchLocal

BilateralPreferReflected
ArmBilateralCandidate
TryInvokeExact
DisarmBilateralCandidate
```

Operand producer bytecodes remain until runtime quickening removes them.

---

## 19. Two-candidate bilateral sites

The baseline compiler does not intrinsic-lower arbitrary sites where both orientations remain executable.

Current:

```text
BilateralPreferReflected
...
direct/reflected fallback lattice
```

remains unchanged.

A future two-candidate intrinsic must preserve preference/override/private-decline semantics and is a separate design unit.

Do not opportunistically put `TryRuntimeIntrinsic` before `BilateralPreferReflected`.

---

## 20. Compare operator

`<=>`/compare is not required to be the first forcing slice.

When added:

- intrinsic operation descriptor guarantees canonical Ordering semantics;
- reflected orientation transformation remains exact;
- generic cold path retains `ValidateOrdering`;
- intrinsic hit may omit `ValidateOrdering` only when the trusted operation descriptor proves the result contract.

The omission is semantic proof, not a local peephole.

---

## 21. Predicate operators outside bilateral lowering

Current ordinary predicate operators such as `<`, `<=`, `>`, `>=` may lower through the ordinary operator-send path rather than `compile_bilateral_binary`.

RIF must therefore generalize to selected calls after the first bilateral forcing slice.

Required architecture:

```text
semantic selected callable
    -> RuntimeIntrinsicLoweringSpec
    -> generic selected-call compiler hook
    -> RuntimeIntrinsic/TryRuntimeIntrinsic
```

Do not move those operators into bilateral syntax solely to obtain RIF.

---

## 22. Generic selected-call hook

Before emitting an exact/resolved invocation whose semantic edge carries a RIF spec:

1. compile receiver/arguments once in ordinary source order;
2. emit the runtime intrinsic directly over the stack operands;
3. if a genuine miss is possible, defer the existing selected/generic invocation as a cold fallback using the same out-of-line mechanism;
4. otherwise continue hot.

This establishes one compiler substrate for operators, methods, and wrappers.

---

## 23. Source-wrapper lowering

A certified wrapper call site publishes the same `RuntimeIntrinsicLoweringSpec`.

The compiler does not care whether authority originated from:

- canonical native metadata;
- certified source wrapper;
- later protocol specialization.

All converge on the same executable intrinsic proof and bytecodes.

---

## 24. Producer quickening

Baseline source lowering remains stack-based.

After materialization, a pattern such as:

```text
GetLocal a
GetLocal b
TryRuntimeIntrinsic #site
```

may resolve to a `BinaryLocalLocal` input plan.

Compiler lowering does not emit dedicated `IntAddLocalLocal` bytecodes.

Portable CFG remains correct without quickening.

---

## 25. Predicate/branch fusion

Compiler lowering emits normal semantic comparison + conditional branch first.

Runtime materialization may later fuse the pair when:

- result is Boolean;
- branch is sole consumer;
- no branch target enters between producer/consumer;
- stepping/debug semantics permit.

The compiler must not make portable correctness depend on fusion.

---

## 26. Scratch-world regression tests

Because current `ReserveScratchLocal` also manages bilateral dispatch-world lifetime, lowering tests must include a loop where:

1. a prior iteration enters generic bilateral fallback and establishes a dispatch-world lease;
2. later operand evaluation changes method/world state;
3. the next iteration misses the intrinsic;
4. cold scratch reservation clears the stale lease before candidate lookup;
5. generic lookup observes the post-operand current world.

Also test repeated intrinsic hits after a prior generic fallback to ensure the unused stale lease cannot affect intrinsic results and is pruned on frame exit.

---

## 27. Compiler implementation sequence

The lowering work should land in this order:

1. add semantic intrinsic-site lookup helper;
2. add executable-site insertion helper;
3. add deferred cold-block infrastructure with source-span/patch support;
4. add cold bilateral operand-spill helper using captured active local depth;
5. emit first single-orientation `TryRuntimeIntrinsic` before any scratch reservation;
6. reuse existing `emit_bilateral_candidate` in cold block;
7. add structural tests proving hot path contains no scratch/candidate operations;
8. generalize the same mechanism to ordinary selected calls;
9. repair/centralize complete post-emission branch-target safety through opt.bytecode.cfg-transform-safety;
10. consume the shared opt.runtime.safepoint-polling-fast-path service-cadence contract;
11. only then enable physical quickening/fusion.

---

## 28. Governing lowering rule

> The generic path may remain complex; the successful intrinsic path may not pre-pay for that complexity.
