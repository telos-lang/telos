---
ticket_code: T0018
---

# opt.bytecode.store-pop-fusion — Fuse mechanically paired SetLocal and Pop bytecodes

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** bytecode.rs::Bytecode contains SetLocal and Pop; the portable instruction manifest has no SetLocalPop entry.

**Remaining** Record dynamic SetLocal/Pop pair frequency. If justified, verify stack and local error ordering, portable opcode round trips, jump targets and exact dispatch counts.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **2 of 26**  
Priority: **P0**  
Estimated effort: **S–M**  
Expected benefit: **High**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Introduce an explicit fused bytecode, provisionally `SetLocalPop(slot)`, with semantics exactly equivalent to:

```text
SetLocal(slot)
Pop
```

That is: copy the top stack value into an already-live local slot, then consume exactly that top operand.

The objective is one fewer interpreter dispatch for a compiler-generated mechanical pair. This ticket must **not** change `SetLocal` into a consuming store globally.

## Why this is a correctness-sensitive superinstruction

`SetLocal -> Pop` occurs in product virtualization, pattern/match temporaries, loop bookkeeping, and scratch materialization. It is tempting to treat this as a trivial peephole, but prior LANG008 work established that the `Pop` is part of frame/operand-stack discipline: omitting it in loop/pattern lowering caused corruption/hangs.

Therefore the fused form needs:

- an explicit stack effect;
- the same local-slot validation as `SetLocal`;
- artifact validation support;
- wire-compatible opcode registration;
- targeted compiler adoption at known mechanical sites.

## Current source ownership

Primary surfaces:

- `telos-core/src/bytecode.rs`
  - `Bytecode::SetLocal(u16)`;
  - `Bytecode::Pop`;
  - `BYTECODE_NAMES`;
  - `Bytecode::VARIANTS`;
  - `Bytecode::index`;
- `telos-core/src/vm/dispatch.rs`
  - `SetLocal` handler;
  - `Pop` handler;
- compiler emitters:
  - `telos-core/src/compiler/lib/product_opt.rs`;
  - `telos-core/src/compiler/lib/patterns.rs`;
  - `telos-core/src/compiler/lib/match_expr.rs`;
  - `telos-core/src/compiler/lib/loops.rs`;
  - `telos-core/src/compiler/lib/expr.rs`;
- artifact surfaces:
  - `telos-core/src/artifact/instruction.rs`;
  - `telos-core/src/artifact/validate.rs`;
  - `telos-compiler-artifact/src/executable/instruction.rs`;
- VM bytecode specification:
  - `docs/specs/vm/bytecodes.md`.

The portable opcode manifest currently ends at tag 157 (`TryRuntimeIntrinsic`). Any new portable opcode must receive a new appended tag; do **not** renumber existing opcodes merely to place the fusion beside `SetLocal`.

## Normative semantics

### Stack effect

Pre-state:

```text
... value
```

Post-state:

```text
...
```

and `local[slot]` contains the exact former top value.

Abstract transfer:

```text
require stack_height >= 1
require slot is live
local[slot] = old(top)
stack_height -= 1
```

### Error ordering

If `slot` is invalid, the fused instruction must fail exactly where `SetLocal(slot)` would fail. It must not pop first and then discover that the destination local is invalid.

Logical implementation order:

1. ensure top value exists;
2. compute/validate `local_idx`;
3. copy top value into local;
4. pop top value.

### Local/operand separation

The compiler emits the fusion only where the original pair is already valid. Do not broaden the optimization to a case where consuming the top value would remove part of the live local window.

### Source range

Use the assignment/store source range for the fused instruction. Do not lose diagnostic provenance because the eliminated `Pop` carried the same or a nearby range.

## Detailed implementation plan

### Phase A — inventory dynamic pair frequency

Before adding an opcode, classify executed `SetLocal -> Pop` successors using the opcode histogram's `(closure_id, ip)` information.

Distinguish at least:

| Pair class | Typical owner | Expected action |
|---|---|---|
| virtual product leaf store | `product_opt.rs` | fuse |
| match/pattern temp store | pattern/match lowering | fuse |
| loop state bookkeeping | loop lowering | fuse if exactly adjacent |
| bilateral fallback spill | `expr.rs` | fuse after rank 1 |
| ordinary assignment whose value is used | general expression lowering | do not fuse |
| pair separated by control/source-sensitive operation | any | do not fuse |

Use **executed** frequency, not source occurrence count, to justify the opcode.

### Phase B — add opcode infrastructure first

Add `Bytecode::SetLocalPop(u16)` and update all exhaustive machinery:

- `BYTECODE_NAMES`;
- `Bytecode::VARIANTS`;
- `Bytecode::index`;
- VM dispatch;
- chunk-to-portable conversion;
- portable instruction definition;
- opcode manifest;
- codec test variants;
- artifact structural validator;
- disassembly/spec documentation where applicable.

Preserve the compile-time size invariant for `Bytecode`; if the new variant changes representation size, stop and inspect why rather than silently weakening the assertion.

### Phase C — artifact compatibility

Append the portable opcode at the next free wire tag on the implementation baseline. Existing tags must remain stable.

If repository policy requires a schema/version bump for extending the manifest, perform it explicitly and update source-free compatibility tests.

Validator transfer for the fused instruction:

```text
pre:
  stack >= 1
  slot is live local
post:
  stack -= 1
  live-local set unchanged
control:
  fallthrough
```

Malformed artifacts must still reject:

- empty-stack execution;
- out-of-range/dead local slot;
- incompatible branch joins caused by wrong stack-height assumptions.

### Phase D — compiler-directed adoption

Prefer a compiler helper expressing intent, for example:

```text
emit_set_local_and_discard(slot, range)
```

which emits `SetLocalPop`.

Convert known mechanical sites explicitly before considering a global peephole. Compiler-directed emission is easier to audit because each caller already knows that the stored expression result is intentionally discarded.

### Phase E — product optimizer adoption

Prioritize product virtual-leaf initialization because scalar replacement can emit several stores per product.

Verify:

- head/leaf slot numbering is unchanged;
- each leaf occupies exactly one live frame slot;
- no leaf value remains on the operand stack;
- scratch reservation count is unchanged by this ticket;
- nested product flattening remains identical.

### Phase F — patterns/matches/loops

Migrate exact pairs in pattern temp claims, match scrutinee/result storage, loop ordinal/state updates, and while-let/matching frame setup.

These require dedicated regressions because incorrect stack cleanup in these paths has previously produced semantic corruption.

### Phase G — optional residual peephole

Only after explicit sites are migrated, inspect whether a significant number of eligible static successor pairs remain.

If so, a local compiler peephole may fuse exact adjacent `SetLocal(slot), Pop` pairs. It must not cross labels, jumps, exception boundaries, or source-sensitive instructions.

## Interaction with rank 1

Rank 1 should eliminate many store/pop pairs from successful runtime-intrinsic hits entirely. Rank 2 then targets the pairs that remain in:

- intrinsic miss materialization;
- product virtualization;
- patterns/matches/loops;
- unrelated compiler temporaries.

Therefore final retain/revert evidence should preferably use the **post-rank-1** dynamic pair count.

## Telemetry contract

Report:

```text
SetLocal retired
Pop retired
SetLocalPop retired
static adjacent SetLocal->Pop sites
executed adjacent SetLocal->Pop pairs
```

The important metric is:

```text
old eligible dynamic pair: 2 retired opcodes
new eligible dynamic pair: 1 retired opcode
```

## Correctness matrix

- simple local temp store/discard;
- product virtual leaf;
- several consecutive virtual leaves;
- nested product;
- match scrutinee temp;
- pattern temp;
- while-let loop state;
- captured local/upvalue adjacent to destination slot;
- nested expression with outer operands live;
- branch join after fused store;
- invalid local slot artifact;
- empty-stack malformed artifact;
- source-free round trip;
- opcode manifest/tag stability.

## Performance acceptance

Run:

1. a tight store/discard microbenchmark;
2. a product virtualization microbenchmark;
3. canonical Ecom pricing/fiscal workloads.

The fused handler must not add heap allocation, selector work, or a helper call large enough to erase the dispatch saving.

If post-rank-1 execution shows the pair is no longer common enough to justify an extra opcode/artifact surface, this ticket may be narrowed or closed.

## Failure modes

- inserting the portable opcode in the middle of the tag table;
- changing `SetLocal` semantics globally;
- popping before validating the local destination;
- validator still treating the fused opcode as stack-neutral;
- fusing across a control-flow boundary;
- missing a loop/pattern path where the explicit `Pop` is correctness-critical;
- accidentally changing `Bytecode` representation size.

## Non-goals

- a general superinstruction framework;
- arbitrary opcode fusion;
- `ReserveScratchRange` / `ReleaseScratchRange`;
- eliminating scratch locals;
- specialized small-index local opcodes;
- changing assignment-expression semantics.

## Start/finish gate

May start immediately.

The ticket closes when the fused opcode has exact semantics, artifact/validator parity, compiler adoption at proven mechanical sites, and measured reduction in executed pair dispatches.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
