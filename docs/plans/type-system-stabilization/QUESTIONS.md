# Questions

Ordered by implementation leverage.

## Q1 — What is the final static operational result model?

Current state:

- kinded parameter reads write `completed_kinded_result`;
- `ReifyKindedResult` explicitly converts kinded results to first-class Type values;
- TypeForm binary operands are lowered through the value lane;
- `TypeIntersection` writes a result back to `completed_kinded_result` based on `source_eval_lane`.

C1 must determine whether the correct general model is:

1. a `DenoteTypeValue` / `ConsumeKindedValue` inverse adapter;
2. typed operational nodes with explicit result domains;
3. another existing evaluator abstraction that can be generalized.

The answer must work for union, applications, locals, branch results, imported definitions, and future TypeForm-valued static operations.

## Q2 — Which LocalType intersection operations are mathematically required?

The current compile blockers are straightforward exhaustive matches, but the correct branch is not necessarily identical to union. Each must be classified against the proof operation it implements.

## Q3 — Which currently union-only semantic algorithms require intersection support?

Audit at minimum:

- traits;
- editor/API presentation;
- static membership;
- route extraction;
- flow transfer;
- pattern checking/coverage;
- existential coercion;
- substitution/environment/projection/variance;
- inference;
- type lambdas and scoped types;
- exact-case and GADT proof paths.

Some are intentionally union-specific. The plan requires explicit justification either way.

## Q4 — Is semantic artifact schema versioning already sufficient for TypeV1::Intersection?

`TypeV1::Intersection` exists and validation is present. Verify schema/version guards, historical decoding behavior, and collision with concurrent artifact changes.

## Q5 — What canonical ordering is used for normalized algebraic members?

The spec forbids process-local IDs/source order/display text as durable ordering authority. Confirm that every semantic/runtime/artifact canonicalizer uses a portable semantic order or stable fingerprint where durability is required.

## Q6 — What is the exact supported reverse-reflection domain?

Define which `TypeDescriptor.Intersection` members are accepted for reconstruction: closed proper types only, authority-filtered nominal references, structural members, generic declarations, singleton descriptors, etc.

## Q7 — What remains unsupported in runtime membership after current TestOf work?

Build an explicit admission matrix rather than inferring support from `type_is_ground` or descriptor availability.

## Q8 — Which exact-case/intersection disjointness proofs are available?

T0515 says disjointness is equivalent to an intersection of `Never`, but the compiler need not eagerly prove every empty intersection. Identify the solver's proof-complete fragments, especially distinct exact cases and closed variants.

## Q9 — How are relation/hash caches bounded and world-scoped?

The descriptor spec requires cache policy not to become semantics. Audit memory lifetime, world/viewer guards, cancellation and invalidation.

## Q10 — Which integration packages currently depend on unfinished parallel work?

`packages/http`, `packages/telos-parser`, and `examples/ecom` are final gates, but failures must be attributed to this program versus matching/callable/collections/data work rather than patched indiscriminately.
