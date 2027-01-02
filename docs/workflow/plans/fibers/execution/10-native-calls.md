# Suspension through callbacks

[Design index](../README.md) · 10 · Proposed contract

## Classify native call sites

A Rust function that synchronously waits for a guest callback result may have locals required after the call. The VM cannot restore those Rust frames from a parked Telos stack. Preserve the reentry guard until the complete remaining operation has an explicit VM representation.

| Native work | Suspension rule | Required implementation |
|---|---|---|
| Leaf arithmetic or lookup with no guest callback | Finishes before another guest turn | Return normally, release transient state |
| Tail call into guest code | Guest callee may suspend if the remaining path is safe | Enter the guest frame and let the outer dispatch loop drive it |
| Multi-step callback protocol | Allow suspension after migration of remaining steps | Store a traced control record with the pending operation and destination |
| Operation holding an unmanaged borrow, host stack obligation or inconsistent transient table | Refuse suspension at the boundary | Preserve the existing floor check and report the known native site |

The [native call ABI](../../../../../docs/spec/arch/vm/execution.md) already distinguishes returned values, entered frames, entered control and fiber switches. [Control transfer](../../../../../telos-core/src/vm/control.rs) owns continuation steps. Prefer extending that path to a recursive interpreter invocation. Lua similarly documents the requirement for an appropriate continuation at a C boundary. [Lua yield rules](https://www.lua.org/manual/5.4/manual.html#lua_yieldk).

## Worked migration

For a collection traversal, capture the receiver, index, mutation guard, callback, result destination and next action before invoking the callback. Retain a reference to the current element if the contract requires it. Resume by consuming the callback result once, then apply the collection's existing mutation policy and advance. Never rerun a getter, argument expression or callback to recover position. An exception or non-local transfer abandons the pending normal step and enters the existing unwind path.

Control records consume memory and add a branch per callback. A pure guest implementation can avoid native obligations at the cost of additional dispatch. Choose after profiling. Preserve explicit refusal for operations that cannot safely release transient state.

## Review cases

Compare a direct loop and a migrated callback with a suspended element visit. Count visits, mutations, returns and cleanup actions. Force GC inside the suspended callback. Repeat through nested handlers, a control destination and a genuinely restricted native operation. The last case must raise before publishing a wait, leave no registration and preserve the parent continuation. Do not claim that all user callbacks can suspend until each owning path has evidence.
