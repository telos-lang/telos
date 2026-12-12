# Optimization qualification inputs

These sources have ordinary semantic expectations. They are not assertions
that an instrumented run has the same escape analysis or allocation behavior
as an uninstrumented production compile.

At each selected optimization milestone, inspect ordinary checked/lowered
products and measure the actual relevant allocation/reification counters:

| Function/site | Required qualified behavior |
| --- | --- |
| scalar | fixed checked slot; no Tuple carrier for the nonescaping product |
| guaranteed | guaranteed variable-coordinate read, not falsely fixed; no user-visible bounds failure path |
| nestedSize | compose visible slice ranges and size; avoid unnecessary materialization |
| RestConsumer.count | count the admitted residual invocation lanes without allocating a rest carrier when qualified |
| descriptorCount | count an authenticated immutable metadata sequence without reifying its elements |
| descriptorLast | reify only the selected descriptor; preserve safe Option and failure behavior |

The full semantic fixture suite, including tuple-evaluation-order.telos,
tuple-escape-and-forwarding.telos and tuple-reflection-sequences.telos,
must pass on both the baseline and optimized paths. Validate allocation and
fusion goals only at the relevant implementation milestone with qualified
backing authority and no observational instrumentation forcing realization.
Exact opcode names, counter schema, and the verification adapter are deferred
until implementation; do not infer allocation elimination from stdout or
from the value expectations.

## Qualification authority

Spec 42 owns the complete allocation, complexity and benchmark protocol;
specs 36–39 own the optimization architecture. Mandatory semantic refinement
remains active with product optimization disabled.

## Mandatory path qualification

Spec 42 P01–P13 is the minimum positive witness ledger. Bind exact
case IDs, selected paths, operation-local counters/units and contrasting
controls before measurement. Correct fallback alone is not a positive pass.
Use spec 43 evidence manifests and keep expectation instrumentation out
of physical measurements.
