---
ticket_code: T0153
---

# opt.data.virtual-structural-ops — Answer representation-independent product observations without materialization

State: **PLANNED / NOT AUTHORIZED**  
Rank: **23 of 26**  
Priority: **P2**  
Estimated effort: **M–L**  
Expected benefit: **Medium–high where structural observations force residual materialization**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Keep a transparent product virtual through language operations whose result can be derived from authoritative product identity/shape/leaves without exposing or requiring a backing allocation.

Candidate operations include exact class/type observation and transparent value sameness where semantics make representation independence explicit.

## Scope must be proof-driven

Do not create a generic rule that "structural operations are safe."

Every optimized operation needs a semantic authority proving that the canonical result is independent of backing allocation and dynamic override behavior.

Initial candidates:

- `.class` / exact behavior class for exact known Data;
- exact type/descriptor queries already proven by optimizer facts;
- transparent Data `===` where accepted semantics define value sameness rather than heap handle identity;
- equivalent Tuple/Record observations only where their accepted value semantics provide the same authority.

## Equality and hash caution

Do not automatically optimize overridable `==`, `hash`, `toString`, getter sends, or arbitrary protocols.

A later slice may implement componentwise equality/hash only when semantic lowering proves the exact non-overridable operation and effect/failure ordering.

## Example

Avoid:

```text
virtual Money leaf
 -> ConstructData
 -> .class
```

when exact product facts already identify the canonical behavior class.

Likewise, if transparent `===` semantics are defined recursively by exact product identity + component sameness, compare virtual leaves directly rather than materializing both sides.

## Representation-independent result model

Extend product-use classification so a use can be:

```text
Projection
VirtualObservation(operation)
WholeValueBoundary
Opaque
```

A virtual observation does not count as a whole-value materialization use.

## Mixed virtual/materialized operands

For operations such as transparent sameness:

- virtual/virtual may compare exact identity + leaves;
- virtual/materialized may either project canonical components from the materialized side or materialize the virtual side;
- choose the cheaper legal path from cost/profile evidence.

Never inspect raw represented-storage words when logical projection semantics are required.

## Exact-type recovery

Virtual shapes must retain enough exact Data/structural type authority to answer supported reflection without constructing a runtime object.

Phantom/generic arguments are part of exact type identity even when no payload leaf represents them.

## Telemetry

Record:

```text
virtual_observation.class
virtual_observation.type
virtual_observation.same
virtual_observation.materialization_avoided
virtual_observation.fallback
```

and attribute residual structural-operation materializations by cause.

## Acceptance

- supported `.class`/type observations on exact virtual Data emit no ConstructData;
- transparent sameness agrees for virtual/virtual, virtual/materialized and forced-materialized controls;
- phantom/generic Data returns exact identical reflection results;
- represented components do not leak physical words;
- dynamic/overridable operations retain canonical dispatch;
- source-free artifacts preserve authority.

## Start gate

Use `opt.data.materialization-attribution` after rank 13 to establish whether these observations are a meaningful residual cause before broadening beyond the cheapest exact cases.

## Non-goals

- bypassing arbitrary method dispatch;
- universal structural hash optimization;
- changing language equality semantics;
- reflection caching unrelated to virtual products.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::emit_virtual_projection and emit_virtual_materialization handle existing virtual products. General representation-independent equality/hash observation is a separate planned consumer.

Require exact type and operation authority, mixed-representation behavior and materialization fallback before adding structural operations. No tests or builds were run for this review.
