# Which layer decides what

[Design index](../README.md) · 03 · Proposed contract

## Scope

One Telos VM owns the heap and runs one guest computation at a time. Ordinary method calls, closure invocation and dispatch keep their existing meaning. A suspension can let another computation mutate shared storage. A sequence of guest instructions between existing transfer points keeps its current interleaving guarantees.

Preserve stackful execution and make scheduling programmable from an ordinary package. A user may supply the queue policy alone or drive an execution using the same public primitives available to Universe. A package needs no compiler recognition, runtime registration by name or permission to declare its own primitives. [Source declarations](../../../../../docs/spec/lang/objects/source-declarations.md) reserve those declarations for canonical Universe.

## Ownership

| Owner | Exclusive responsibility | Exposed contract |
|---|---|---|
| VM | Save and restore execution, validate control authority, preserve frame and GC invariants, safely enter and leave native operations | Opaque execution handles, checked operations and stops |
| Host event interface | Monotonic clock, checked operation registration, readiness, bounded polling and resource cleanup | Owned event registrations and checked delivery |
| Semantic analyzer | Apply existing callable, generic, visibility, alias and flow rules | Canonical types and valid flow facts at every continuation |
| Compiler and loader | Preserve semantic products and native signatures | Equivalent source and portable execution |
| Universe | Typed data, task ownership, waits, cancellation, composition, default scheduling and diagnostics | Ordinary classes, traits, sums, closures and modules |
| Application libraries | Alternative policies, protocols, models and drivers | The same public execution and event rights within their owned resources |

A native fast path may inline a proven default operation. It cannot impose an independent ordering on a custom driver. A waiting driver must never have to undo a successor choice already made inside `park`.

## Constraints

Keep the existing grammar, type algebra, callable categories and inference rules. No implicit argument search, effect annotations, new ownership rules, compiler-known task names or special syntax for suspension. Changes that correct invalid flow facts or preserve existing runtime evidence are in scope. A failing signature probe first requires a smaller ordinary encoding or a demonstrated defect against the current specification.

The execution model remains cooperative. Collection and host accounting checks do not grant permission to run a different task. Programmability costs an extra boundary for custom scheduling and makes progress depend on the selected policy. The benefit is that an application can change fairness, event handling and deterministic ordering without modifying the interpreter.

## Acceptance

A package must be able to run the [custom driver examples](../scheduling/23-custom-drivers.md) through the public interface. Deny access to internal queue mutation, raw frame storage and unchecked wake tokens. Run the default and optimized drivers through the [same trace comparison](../performance/42-fast-path.md).
