---
ticket_code: T0017
---

# opt.bytecode.scratch-free-intrinsic — Make successful runtime-intrinsic execution scratch-free

State: **PLANNED / NOT AUTHORIZED**  
Rank: **1 of 17**  
Priority: **P0**  
Estimated effort: **M**  
Expected benefit: **Very high**  
Plan: [evaluate-data-opt](../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../plans/evaluate-data-opt/tickets/README.md)

## Executive target

The successful `TryRuntimeIntrinsic` lane must execute directly from the already-evaluated operands:

```text
compile lhs
compile rhs
TryRuntimeIntrinsic miss
    hit  -> consume lhs/rhs, push result, continue
    miss -> preserve lhs/rhs, materialize fallback scratch, execute canonical bilateral path
```

The intrinsic hit must not reserve compiler scratch locals, copy operands through locals, reload them, or release scratch locals. Scratch state belongs exclusively to the miss continuation that actually needs stable/reorderable operands for ordinary/reflected bilateral dispatch.

## Current source state

The VM already has the key primitive needed for this optimization.

- `telos-core/src/bytecode.rs::Bytecode::TryRuntimeIntrinsic` explicitly guarantees that a miss leaves its operands intact and branches by `miss_offset`; a hit consumes them and pushes one result.
- `telos-core/src/vm/dispatch.rs` implements that contract for the current immediate-Int executors.
- `telos-core/src/compiler/lib/expr.rs::compile_bilateral_binary` currently reserves `$bilateral_left` and `$bilateral_right` before the intrinsic attempt, stores each operand with `SetLocal -> Pop`, then reloads them with `GetLocal`.
- `ReserveScratchLocal` is not a cheap logical declaration: its VM handler inserts into the frame-local window and updates open-upvalue slot indices. `ReleaseScratchLocal` performs the inverse operation.

Therefore the current hot intrinsic hit pays for machinery needed only by the cold fallback.

## Important semantic invariant: dispatch-world lifetime

`ReserveScratchLocal` and `ReleaseScratchLocal` currently call `finish_bilateral_dispatch_world(...)`. The reserve-side comment explicitly uses this to clear a stale bilateral world lease before a new evaluation.

Moving scratch reservation to the miss path must not accidentally allow a stale dispatch-world capture to survive a successful intrinsic. Treat dispatch-world lifetime as a separate semantic invariant from scratch allocation.

The first implementation should make the cleanup ownership explicit. A likely bounded design is to finish the matching bilateral world at the `TryRuntimeIntrinsic` boundary, or at an equivalent bilateral-evaluation boundary shared by both hit and miss. Do not simply delete the reserve/release side effect because the stack locals disappeared.

## Required invariants

### I1 — evaluation order

`lhs` is evaluated exactly once before `rhs`; neither is duplicated or re-evaluated to make the fast path convenient.

### I2 — miss preservation

At the intrinsic miss target the stack still contains the original values in source order:

```text
... lhs rhs
```

Every direct/reflected fallback attempt must derive from those exact values.

### I3 — hit stack effect

For the current binary intrinsics:

```text
... lhs rhs -> ... result
```

The continuation observes exactly one result and no scratch locals.

### I4 — branch-local scratch

The intrinsic hit must never execute `ReleaseScratchLocal` for slots it did not reserve. Fast and fallback paths must join only after fallback cleanup.

Preferred conceptual shape:

```text
<lhs>
<rhs>
TryRuntimeIntrinsic miss
Jump done

miss:
    ReserveScratchLocal left
    ReserveScratchLocal right
    # top is rhs
    SetLocal right
    Pop
    # top is lhs
    SetLocal left
    Pop
    ... existing bilateral fallback ...
fallback_success:
    ReleaseScratchLocal right
    ReleaseScratchLocal left
done:
```

The exact slot ordering may differ, but the artifact validator must see coherent local liveness and identical operand-stack height at joins.

### I5 — eligibility is unchanged

`eligible_bilateral_int_intrinsic` remains the semantic authority. This ticket does not broaden the admitted operators or bypass checked boundaries/call environments.

### I6 — canonical miss remains complete

LargeInt/non-immediate operands, division edge cases, unsupported physical shapes, direct/reflected lookup, decline behavior, route admission, and language errors continue through the existing canonical machinery.

## Detailed implementation plan

### Phase A — freeze the structural baseline

Capture disassembly/opcode counts for:

- immediate-Int `*`, `+`, `-`;
- comparisons;
- `~/` and `%`;
- LargeInt/non-immediate misses;
- division/modulo edge misses;
- one reflected/direct fallback case.

Record at least `ReserveScratchLocal`, `ReleaseScratchLocal`, `SetLocal`, `Pop`, `GetLocal`, `TryRuntimeIntrinsic`, `BilateralPreferReflected`, and candidate invoke opcodes.

### Phase B — split fast evaluation from fallback materialization

Refactor `compile_bilateral_binary` so an intrinsic-eligible expression evaluates both operands directly onto the stack, then emits `TryRuntimeIntrinsic` immediately.

On miss, reserve the two compiler-owned slots and spill the still-live operands in reverse stack order (`rhs`, then `lhs`) before entering the existing fallback graph.

Prefer a small helper for materializing bilateral operands from a live stack into scratch locals rather than duplicating this sequence in each fallback orientation.

### Phase C — repair dispatch-world ownership explicitly

Audit `finish_bilateral_dispatch_world`, `begin_bilateral_dispatch_world`, `ensure_bilateral_dispatch_world`, `BilateralPreferReflected`, candidate arming, and unsupported exhaustion.

Move only the stale-lease cleanup that was accidentally coupled to scratch reservation. Both hit and miss paths must end with the same world-lifetime semantics as today.

### Phase D — preserve executable validation

`ReserveScratchLocal` / `ReleaseScratchLocal` participate in executable local-liveness validation. Add validator/fixture coverage for:

- fast branch with no fallback slots;
- miss branch that reserves/releases both;
- branch join with identical stack height;
- nested expressions with outer operands live;
- loops re-entering the same intrinsic site;
- open upvalues above the scratch insertion point.

Do not weaken the validator to make the new control flow legal.

### Phase E — keep artifact format stable if possible

The preferred implementation introduces no new bytecode. Existing `TryRuntimeIntrinsic` already has the needed conditional-branch contract.

Any proposal for a new opcode must first demonstrate why compiler control-flow restructuring cannot express the optimization.

### Phase F — remeasure

After correctness is established:

1. rerun opcode histogram;
2. verify intrinsic attempt/hit counts are unchanged;
3. verify reserve/release and local spill/reload traffic disappears from successful hits;
4. run default-build timing;
5. only then consider miss-path optimization.

## Telemetry contract

Provide enough structural evidence to derive:

```text
runtime_intrinsic.attempt
runtime_intrinsic.hit
runtime_intrinsic.miss
bilateral.fallback_materialization
successful intrinsic executions that also execute scratch reserve/release  # target: 0
```

If a dedicated hot counter would perturb timing, derive the last metric from opcode-site histograms instead.

## Correctness matrix

| Case | Required result |
|---|---|
| immediate Int hit | zero scratch, one result |
| LargeInt/non-immediate miss | operands preserved; canonical fallback |
| integer overflow promotion | canonical result |
| floor divide/modulo edge cases | canonical error/result |
| reflected candidate wins | same selected candidate/result |
| direct candidate missing | same reflected/unsupported behavior |
| nested bilateral expression | no operand corruption |
| loop re-entry | no stale dispatch-world lease |
| open upvalues near scratch window | no slot corruption |
| source-free artifact | identical behavior |
| malformed artifact | still rejected |

## Structural acceptance

On a successful intrinsic hit:

```text
ReserveScratchLocal = 0
ReleaseScratchLocal = 0
SetLocal/Pop spill  = 0
GetLocal reload     = 0
TryRuntimeIntrinsic = 1
result count        = 1
```

## Failure modes

- Fast hit jumps through fallback cleanup and releases non-existent locals.
- Miss spills operands in the wrong order because `rhs` is top-of-stack.
- Scratch insertion changes operand addressing and fallback reads shifted values.
- Dispatch-world cleanup disappears with scratch reservation.
- Outer-expression operands are corrupted by branch-local slot insertion.
- Artifact local-liveness checks are weakened instead of satisfied.

## Non-goals

- broadening intrinsic eligibility;
- Float intrinsics;
- removing physical representation guards;
- changing numeric semantics;
- redesigning bilateral dispatch;
- general register allocation;
- optimizing the miss path beyond safe materialization.

## Start/finish gate

May start immediately.

The ticket closes only when the successful intrinsic path is structurally scratch-free **and** bilateral dispatch-world/liveness semantics are explicitly preserved. Merely removing a subset of `GetLocal` instructions is insufficient.
