# VM execution and activation state

**Status:** implemented source map at 9c848a004, 2026-11-30.
Evidence: telos-core/src/vm/mod.rs, vm/dispatch.rs, vm/control.rs, frame.rs,
method/object.rs, heap/fiber.rs. No fresh execution suite was run.

## State ownership

The VM owns a single heap. Its frames, operand stack, open upvalues and
control stack are the running fiber's live state. A parked FiberObject
holds corresponding vectors and map, its status, entry and result, park
generation, resume destination, and completion observer. Stack offsets
remain relative to that fiber's own stack. Switching fibers exchanges the
live state with the parked state rather than copying each activation.
Native re-entry depth is separately tracked from native activation depth;
fiber switching is guarded against re-entrant interpreter execution.
The bilateral dispatch-world lease follows the fiber.

## Activation

CallFrame contains a closure handle, receiver context, instruction index,
stack offset, caller source span and VM-global generation. It also retains
an optional block home-frame token, foreign receiver guard, runtime type
and conformance environment IDs, optional existential result evidence,
and separate checked-return and callee-result-integrity boundaries. Both
boundaries retain the caller module used for reflected membership checks, so
`heap/trace.rs` traces those module handles for live and parked frames. The
stack window begins at the receiver and arguments. The generation participates
in non-local return authority; a reused frame slot cannot by itself establish
a valid home frame.

The dispatch loop uses run_until and run_until_inner to drive execution
relative to a frame boundary. It closes open upvalues when unwinding the
corresponding stack region. VM-owned control activations represent pending
continuations and transfers separately from ordinary call frames.

The native entry ABI reports one of four CallOutcome variants:
Returned(Value), EnteredFrame, EnteredControl or SwitchedFiber. EnteredFrame
allows the existing dispatch loop to continue a newly entered bytecode
activation without recursively driving it. LegacyPrimitiveFn is an
explicit migration adapter, not a second language-level call model.

## Scope

This map documents the established representation and control ownership,
not every error, scheduler, unwinding or artifact path. The accepted
language contracts for [dispatch](../../lang/dispatch/README.md),
[closures](../../lang/callables/closures.md) and
[diagnostics](../../lang/diagnostic/README.md) remain independent.
