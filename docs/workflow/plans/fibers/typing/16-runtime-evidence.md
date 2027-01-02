# Runtime typing and portable programs

[Design index](../README.md) · 16 · Proposed contract

## Frame identity across suspension

A switch must be transparent to existing call evidence. At a suspension in a generic method, the executing frame already owns substitutions, conformance evidence and checked boundaries. Preserve those identities through parking, GC, resumption, return and unwind. The scheduler cannot reconstruct them from a printed class name or runtime sample.

Use the [frame definition](../../../../../telos-core/src/frame.rs#L104), [VM map](../../../../../docs/spec/arch/vm/execution.md), [generic constraints](../../../../../docs/spec/lang/typing/generic-constraints.md) and [variance laws](../../../../../docs/spec/lang/typing/type/type.generic-constructor-variance.md) as the starting points.

| Case | Required observable |
|---|---|
| Generic closure captures a type parameter and an applied value | Same type descriptor and checked result before and after a wait |
| Two executions instantiate the same method differently | Neither receives the other's substitution or associated witness |
| Bound method calls through a trait view | Same concrete receiver, selected method, associated projection and permitted surface |
| Open argument binding or pending return validation | Finish checking against the original caller and boundary |
| Suspended control inside a dispatch probe | Preserve the active dispatch world and destination |
| Closure targets a dead or foreign home frame | Existing frame validity check refuses the transfer even on slot reuse |

## Heterogeneous scheduling

Queue a runnable capability or `() -> Unit` closure holding the appropriate instantiated cell. The queue cannot inspect or replace its result. Do not infer `Task<User> <: Task<Dynamic>`. A read-only projection is a candidate for covariance and a write-only endpoint for contravariance only when the actual declarations and all public positions permit it. Start invariant where no variance is justified. An erased observation of the current fiber is insufficient evidence of its return type.

## Portable boundary

The [artifact contract](../../../../../docs/spec/compiler/telosc.md) allows program code, declarations and required metadata. Never serialize a live fiber, continuation, registered waiter, queue, resource, execution identity or open stack. New primitive declarations require agreement between Universe, the [native catalog](../../../../../telos-native-surface/src/generated.rs), bootstrap, runtime and loader. Reject an incompatible image at the existing compatibility boundary. Do not require an opcode or schema change without demonstrating missing representation.

Run the same program from source and as a source-denied artifact in a fresh process. Construct the fibers after load. Pause before a generic return, collect, resume with a different application active elsewhere and inspect reflection, witness choice and the result. Include malformed or missing evidence at a checked boundary. Neither a dynamic cast nor explicit type arguments may mask an inference regression.
