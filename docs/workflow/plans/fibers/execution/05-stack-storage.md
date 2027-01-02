# Keeping stackful execution

[Design index](../README.md) · 05 · Proposed contract

## Representation decision

An execution owns a growable Telos operand stack, call frames, open upvalues and the interpreter's pending control operations. A suspended computation retains the whole live Telos call chain. A default task can call an ordinary helper that eventually waits on I/O and then return through the same helpers. Its callers require no alternate callable signatures.

Keep the arena object and the running VM's live storage described in [execution and activation state](../../../../../docs/spec/arch/vm/execution.md). The control transfer moves the ownership of container storage. The depth of the chain must not determine how many frames a normal switch copies.

## Save and restore obligations

| State | Reason to preserve it |
|---|---|
| Operand positions, frame offsets, instruction indices | Reenter immediately after the sanctioned suspension site and deliver exactly one result |
| Captured mutable cells and the per-fiber open-upvalue index | Slot 3 of one fiber must never address slot 3 of a different fiber |
| Pending transfers, control records, destination and active cleanup | Preserve a return, raise or protected handler that is partway through an operation |
| Dynamic receiver, lexical origin and frame tokens | Keep super sends and non-local return destinations valid under the existing rules |
| Type and conformance environments, checked boundaries, dispatch-world lease | Resume with identical [semantic evidence](../typing/16-runtime-evidence.md) |
| Reentry floor, invariant receiver set and tracing identity | Keep native restrictions, recursion guards and diagnostics local to their actual owner |

At transfer, finish or save the instruction's operand window and make both executions reachable. Move the outgoing storage into its owner, restore the incoming storage and establish the incoming destination. Only then allow another dispatch or collection. Do not allocate through a path that can collect an unrooted intermediate. Machine registers or Rust locals must never be needed after a permitted guest suspension.

## Alternatives and costs

State-machine lowering could compact selected suspension points, at the cost of new compiler work across arbitrary calls and dynamic dispatch. Per-fiber native stacks would couple switching to the host ABI and make native references part of the GC problem. The existing representation avoids both. It does retain spare capacity and requires the collector to visit parked roots. Separate [retention work](../performance/41-allocation.md) must measure both.

Switch a chain at depths 1, 10, 100 and 1,000. Assert stable receiver and captured-cell identities, one returned value, no copied frame sequence and no capacity growth on the second identical pass. Measure direct handoff separately from queue and registration work.
