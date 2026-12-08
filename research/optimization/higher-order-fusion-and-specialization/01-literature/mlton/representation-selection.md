# MLton representation selection and Telos correspondence

Pinned source: `4906345074e3d1c494c6772ca60a0acbcb31493e`.

## What ClosureConvert itself selects

ClosureConvert selects two explicit representations:

1. environment = tuple of free variables;
2. higher-order value = generated datatype constructor identifying a possible lambda and carrying its environment.

It also globalizes eligible values before environment construction, reducing capture payloads.

## What remains for downstream optimization

The generated SSA still contains normal first-order datatypes, tuples, cases and calls. `Ssa.shrinkFunction` may be invoked during closure conversion and the complete SSA program subsequently enters the standard SSA simplification pipeline.

This means closure conversion is not required to prove every representation optimization itself. It exposes higher-order semantics to ordinary first-order optimizers.

## Relevance to Telos and IASR

The analogous Telos decomposition should be investigated as:

```text
callable-target proof
        +
capture/environment facts
        |
        v
first-order selected worker
        +
ordinary value optimization / IASR
```

If captures are immutable products, IASR may be able to virtualize or scalarize environment constituents. If shared mutable upvalue identity is required, the environment cannot be treated as an ordinary immutable tuple.

## Non-transferable assumptions

MLton's environment representation does not by itself account for Telos:

- open upvalues tied to a live or parked fiber stack;
- shared mutable capture cells;
- non-local returns through a home-frame token;
- lexical class / `super` context;
- intrinsic member context;
- runtime type and conformance environments.

Those must remain explicit legality dimensions in the Telos design.
