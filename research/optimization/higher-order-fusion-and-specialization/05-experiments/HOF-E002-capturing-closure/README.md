# HOF-E002 — immutable scalar capture baseline

State: fixture specified; execution pending provenance-qualified benchmark binary.

## Question

What additional structural cost appears when the same exact callback captures one immutable scalar local?

## Pair

`capturedCallbackLoop` creates an immutable `offset = 7`, passes `|x| { x + offset }` to the same higher-order loop, and returns 5,650 for inputs 0 through 99.

`capturedDirectLoop` performs the same arithmetic directly with the same local.

## Why this is distinct from E001

The current Telos compiler/runtime captures a binding through an upvalue descriptor/cell even when later analysis might prove its value immutable and nonescaping.

This experiment therefore adds capture representation to the E001 callback/frame cost.

## Required observations

- `Closure` opcode count;
- `GetUpvalue` executions;
- total heap-allocation delta versus direct loop;
- source-frame push/return delta;
- invocation/send delta.

The runtime summary does not currently expose upvalue allocation as a distinct class. Do not invent a count. If E002's total allocation delta remains ambiguous after source/bytecode inspection, add narrower instrumentation only then.

## Later negative control

A mutable captured variable shared between callback and enclosing scope should remain a separate correctness probe. Its purpose is to demonstrate a case where replacing the upvalue cell with an immutable argument would be illegal.

No optimization is implemented by this experiment.
