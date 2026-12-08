# HOF-E001 — exact noncapturing callback baseline

State: fixture specified; execution pending provenance-qualified benchmark binary.

## Question

What structural/runtime cost does Telos currently pay when a syntactically exact, noncapturing block is passed as a first-class callback and called repeatedly?

This experiment intentionally excludes iterator adapters and captures.

## Pair

`callbackLoop` calls an argument block once per iteration.

`directLoop` executes the same arithmetic directly in the loop.

Both use 100 iterations and return 5,050.

The callback is a literal at the call site, so its code identity is syntactically exact even though no general higher-order target propagation optimization is assumed to exist.

## Expected current structural delta

The callback arm is expected to exhibit:

- at least one `Bytecode::Closure` materialization per outer benchmark invocation;
- repeated callback source-frame activations;
- additional invocation/send work;
- two guest heap objects per block materialization under the current `Bytecode::Closure` implementation: Closure + Block.

There are no captured locals, so no upvalue cell should be needed for the callback itself.

## Acceptance

Correctness test must pass before measurements.

Record:

- opcode histogram;
- runtime counters;
- attribution binary provenance;
- later, counters-off release timing distribution.

No optimization is implemented by this experiment.
