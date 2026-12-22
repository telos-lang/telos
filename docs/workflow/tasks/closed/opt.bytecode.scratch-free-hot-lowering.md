---
ticket_code: T0009
---

# opt.bytecode.scratch-free-hot-lowering — Scratch-free hot lowering and deferred cold fallback

Priority: **P0**  
State: **CLOSED / VERIFIED**  
Depends on: opt.proof.runtime-intrinsic-identity-and-proof, opt.bytecode.bytecode-and-vm-execution, opt.artifact.artifact-validation-and-parity.  
First forcing consumer: opt.runtime.numeric-int-float-fast-paths `NumberMul`.  
Blocks: performance acceptance of opt.runtime.numeric-int-float-fast-paths; opt.call.selected-call-intrinsic-lowering reuse of deferred fallback infrastructure.

## 1. Objective

Change compiler lowering so a successful runtime intrinsic does **not** pay any of the generic bilateral preservation/dispatch machinery.

The ratified target is:

```text
compile lhs
compile rhs
TryRuntimeIntrinsic miss -> deferred cold fallback
hot continuation
```

and only on miss:

```text
ReserveScratchLocal
ReserveScratchLocal
spill operands
existing generic bilateral candidate machinery
ReleaseScratchLocal
ReleaseScratchLocal
Jump hot continuation
```

This ticket is the implementation unit that turns RIF from “method dispatch shortcut” into the intended VM-overhead elimination.

---

## 2. Why this ticket is P0

Current `compile_bilateral_binary` reserves scratch locals **before** operand evaluation.

Current `ReserveScratchLocal` / `ReleaseScratchLocal` are not cheap compiler bookkeeping. At runtime they may:

- insert/remove stack slots;
- scan/reindex open upvalues;
- finish bilateral dispatch-world leases.

If RIF is inserted after that machinery, a successful arithmetic hit still pays substantial VM overhead.

Therefore scratch-free hot lowering is a baseline acceptance requirement, not a later optimization.

---

## 3. Normative references

- [../LOWERING-CFG.md](../../plans/optimization/runtime/intrinsics/LOWERING-CFG.md)
- [../BYTECODE-CONTRACT.md](../../plans/optimization/runtime/intrinsics/BYTECODE-CONTRACT.md)
- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../VERIFICATION.md](../../plans/optimization/runtime/intrinsics/VERIFICATION.md)
- [../RISKS.md](../../plans/optimization/runtime/intrinsics/RISKS.md)

---

## 4. Current code owner

Primary current insertion point:

```text
telos-core/src/compiler/lib/expr.rs
Compiler::compile_bilateral_binary
Compiler::emit_bilateral_candidate
```

Before implementation, refresh exact symbol/file ownership.

Do not rewrite `emit_bilateral_candidate` semantics unless needed for reuse from the cold block.

---

## 5. Deliverable A — deferred cold-block infrastructure

Add a per-function list of deferred cold blocks/fallback stubs.

The live compiler's per-function owner is `telos-core/src/compiler/lib/state.rs::FunctionState`. Prefer storing the deferred list there (or in an equivalently scoped per-function structure), because finalization must flush the records while that exact `FunctionState` is still active.

Conceptually:

```rust
struct DeferredRuntimeIntrinsicFallback {
    try_ip: usize,
    continuation_ip: usize,
    source_range: SourceRange,
    active_local_depth: u16,
    kind: DeferredRuntimeIntrinsicFallbackKind,
}
```

The fallback kind contains semantic/compiler data needed to emit the generic path later.

For first bilateral use:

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

Exact fields may be simplified to existing compiler abstractions.

Do not store operand ASTs.

---

## 6. Deliverable B — cold-region emission

Emit deferred fallback blocks only after the function's normal terminal execution path and **before** the compiler freezes `max_slots`, pops the `FunctionState`, or calls `Chunk::fuse_superinstructions()`.

The live compiler has multiple callable-finalization paths. Introduce/reuse one `flush_deferred_runtime_intrinsic_fallbacks()` step and invoke it consistently from every path rather than fixing only ordinary methods.

Conceptual layout:

```text
main body
...
TryRuntimeIntrinsic miss -> cold_0
hot continuation
...
Return

cold_0:
...
Jump hot continuation
```

Requirements:

- normal fallthrough cannot enter cold region;
- each miss target is a valid instruction boundary;
- rejoin target is the exact original continuation;
- source span remains original operator/call span;
- emission order is deterministic.

If the compiler already gains a generic out-of-line block facility before this ticket lands, reuse it rather than creating an RIF-only duplicate.

---

## 7. Deliverable C — captured local depth

The deferred record must capture the runtime local-slot depth active at the original source site.

For the current compiler this is the checked `FunctionState.num_locals` value at RIF emission time. Call it `active_local_depth` in the record, but do not derive it later from scope depth or the final `locals` vector.

Do **not** use the compiler's ambient local depth when cold stubs are finally emitted.

Reason:

- later main-body compilation may open/close scopes;
- numeric local slot IDs may be reused;
- cold scratch must reproduce the original frame layout when entered.

Add an explicit helper/API if current compiler bookkeeping cannot reference historical local depth safely.

---

## 8. Deliverable D — cold scratch slot reservation

At cold entry the stack is:

```text
[..., lhs, rhs]
```

Create two **runtime scratch slots** at the captured active local depth.

Critical implementation rule: the deferred cold emitter must **not** call the current `reserve_pack_scratch()` helper. That helper calls `add_local()`, mutates the compiler's lexical `locals`/`num_locals`, appends synthetic local-name bookkeeping, and is only correct while compiling the lexical site itself. At finalization time that state describes a different scope.

Add a low-level deferred-scratch emission helper, conceptually:

```rust
fn emit_deferred_scratch_reserve(
    &mut self,
    base_slot: u16,
    count: u16,
    range: SourceRange,
) -> Result<(), CompilerError>
```

It must:

- emit the runtime `ReserveScratchLocal` instructions for the historical slots;
- update `FunctionState.max_slots` to cover `base_slot + count`;
- **not** mutate `FunctionState.locals`;
- **not** mutate `FunctionState.num_locals`;
- **not** fabricate ordinary lexical locals or pollute `local_names`.

Cold release similarly emits raw `ReleaseScratchLocal` instructions without changing lexical compiler state.

Conceptually:

```text
left_slot  = active_local_depth
right_slot = active_local_depth + 1

ReserveScratchLocal(left_slot)
ReserveScratchLocal(right_slot)
```

Then spill the operands.

Because current scratch reservation inserts beneath current temporaries, verify the exact post-reservation stack layout before finalizing instruction order.

The intended logical result after spill:

```text
[..., left_local=lhs, right_local=rhs]
```

Do not assume this ordering without a focused VM/compiler test.

---

## 9. Deliverable E — cold operand spill

Use the existing stack/local instructions to transfer the already-evaluated miss operands into scratch slots.

One valid logical order is:

```text
SetLocal(right_slot)
Pop
SetLocal(left_slot)
Pop
```

provided current scratch insertion semantics make the top values `rhs` then `lhs`.

Verify with direct bytecode stack tests.

No source operand is re-evaluated.

---

## 10. Deliverable F — generic candidate reuse

Once operands are in cold scratch, invoke the existing generic candidate emission.

Direct orientation:

```text
GetLocal(left_slot)
GetLocal(right_slot)
emit_bilateral_candidate(... Direct ...)
```

Reflected orientation:

```text
GetLocal(right_slot)
GetLocal(left_slot)
emit_bilateral_candidate(... Reflected ...)
```

Preserve:

- proven invocation;
- exact probe;
- private decline;
- call environment;
- source span;
- existing unsupported behavior.

Do not reimplement bilateral dispatch in the cold-block emitter.

---

## 11. Deliverable G — generic success rejoin

On generic success:

1. perform existing result validation where required;
2. release scratch slots in correct reverse order;
3. jump back to original continuation with exactly one result value.

Conceptually:

```text
[result above scratch locals]
ReleaseScratchLocal(right_slot)
ReleaseScratchLocal(left_slot)
Jump continuation
```

Verify `ReleaseScratchLocal` preserves the result stack value while removing inserted locals.

---

## 12. Deliverable H — unsupported exhaustion

On candidate exhaustion:

```text
GetLocal(left_slot)
GetLocal(right_slot)
RaiseUnsupported
```

Use existing `RaiseUnsupported`.

Do not invent an RIF-specific unsupported error.

The error carries source-order operands and original direct operator selector according to current semantics.

---

## 13. Deliverable I — hot main-body lowering

For an eligible RIF bilateral site, compile:

```text
<lhs>
<rhs>
TryRuntimeIntrinsic(site, operands=2, miss_offset=placeholder)
<continuation>
```

Do not emit before the intrinsic:

- `ReserveScratchLocal`;
- bilateral preservation `SetLocal`;
- preservation `Pop`;
- reload `GetLocal`;
- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`.

The hit path is fallthrough.

---

## 14. Deliverable J — one-candidate scope only

Baseline RIF bilateral lowering applies only where semantic authority proves exactly one executable orientation.

Do not alter the general two-candidate path.

Current two-candidate logic involving:

```text
BilateralPreferReflected
direct/reflected fallback lattice
```

remains unchanged.

A future design may optimize it only with proof of both candidate identities/preference semantics.

---

## 15. Deliverable K — dispatch-world lease correctness

Current scratch reservation also calls `finish_bilateral_dispatch_world`.

Moving it to the cold edge must preserve world semantics.

Required behavior:

### Intrinsic hit

- no bilateral dispatch world is needed;
- no `ensure_bilateral_dispatch_world`;
- no `finish_bilateral_dispatch_world` solely for RIF.

### Intrinsic miss

- cold `ReserveScratchLocal` clears matching stale lease before generic candidate lookup;
- candidate lookup captures the world current **after** operand evaluation.

This is critical when operand evaluation can publish/change methods or world state.

---

## 16. Deliverable L — compiler local-bound metadata

Cold scratch slots may use local indices not live on the hot path.

Ensure chunk/function metadata permits those slot IDs.

The live compiler records `FunctionState.max_slots` as the callable's peak local-slot count. Update it explicitly so:

```text
max_slots >= active_local_depth + deferred_scratch_count
```

while preserving the fact that deferred scratch is dynamically inserted only on the cold path.

Do not increase `num_locals`, append lexical `Local` rows, or allocate permanent hot-path slots merely to satisfy metadata.

---

## 17. Deliverable M — branch patching

Extend/reuse central branch patch utilities for:

```text
TryRuntimeIntrinsic miss -> forward cold block
cold success Jump -> backward hot continuation
```

Do not hand-calculate relative offsets in each emission site.

Validate overflow/range according to existing bytecode branch encoding.

---

## 18. Tests — emitted shape

Compiler/disassembly test for forcing `NumberMul` must show:

```text
<operand producers>
TryRuntimeIntrinsic
<hot continuation>
...
<normal terminal>
...
<cold fallback containing scratch/candidate machinery>
```

No scratch bytecodes before `TryRuntimeIntrinsic`.

---

## 19. Tests — evaluation once

Use operands with observable side effects/counters.

Verify:

- lhs evaluated once;
- rhs evaluated once;
- same left-to-right order;
- intrinsic hit does not re-evaluate;
- intrinsic miss cold path does not re-evaluate.

---

## 20. Tests — locals/scopes

Cover:

- deferred fallback flush occurs before `FunctionState` pop and `Chunk::fuse_superinstructions()`;
- every callable-finalization path flushes its own deferred list;
- deferred scratch updates `max_slots` but leaves `num_locals`, `locals`, and `local_names` unchanged;
- RIF site in nested lexical scope;
- locals declared after RIF site;
- multiple RIF sites at different local depths;
- slot reuse after scope exit;
- closure capturing a local below scratch insertion point;
- closure capturing a local above relevant historical slot where legal;
- cold fallback then hot continuation using later locals.

No corruption.

---

## 21. Tests — upvalue relocation

Because scratch insertion/removal can reindex open upvalues, create a fixture where cold fallback occurs with live captured locals.

Verify:

- captured values survive reserve/release;
- closure observes correct local after fallback;
- hot intrinsic path performs no upvalue relocation.

---

## 22. Tests — dispatch-world regression

Required loop fixture:

1. an iteration reaches generic bilateral fallback;
2. a later operand evaluation changes/publishes method state;
3. next iteration misses RIF;
4. cold scratch reservation clears stale lease;
5. generic candidate observes new world.

Also test:

- prior generic miss followed by many intrinsic hits;
- frame exit prunes stale owner;
- non-local unwind remains safe;
- unsupported exhaustion cleans world.

---

## 23. Structural counters

For successful forcing hit require:

```text
ReserveScratchLocal       = 0
ReleaseScratchLocal       = 0
bilateral SetLocal/Pop    = 0
bilateral reload GetLocal = 0
BilateralPreferReflected  = 0
ArmBilateralCandidate     = 0
TryInvokeExact            = 0
native activation         = 0
```

This is the ticket's primary structural exit gate.

---

## 24. Performance gate

Compare:

- old generic single-candidate operator lowering;
- RIF VM substrate inserted after scratch, if useful as an intermediate diagnostic;
- final scratch-free RIF lowering.

The final result must demonstrate that scratch removal contributes structurally and does not introduce a compiler/CFG regression.

Use default release build for timings.

---

## 25. Non-goals

opt.bytecode.scratch-free-hot-lowering does not:

- optimize two-candidate bilateral preference;
- generalize to arbitrary selected calls (opt.call.selected-call-intrinsic-lowering);
- add producer quickening (opt.bytecode.runtime-input-quickening);
- add predicate/branch fusion (opt.bytecode.predicate-branch-fusion);
- alter semantic eligibility;
- add new numeric kernels;
- change artifact authority model.

---

## 26. Exit criteria

opt.bytecode.scratch-free-hot-lowering is complete when the first source-level `NumberMul` intrinsic:

1. evaluates operands exactly once;
2. attempts RIF while operands are stack-resident;
3. executes zero scratch/candidate machinery on hit;
4. enters a valid deferred cold generic fallback on miss;
5. preserves local/upvalue/dispatch-world semantics;
6. rejoins the exact hot continuation with identical stack shape;
7. passes source and source-free artifact execution.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
