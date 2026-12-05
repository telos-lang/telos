# Runtime optimization open questions

These questions are ordered by how strongly they affect implementation architecture. They should be answered with source/spec evidence or focused probes before the dependent optimization is considered stable.

## Q1 — What exactly does an acquired exact callable freeze?

This is the central RTO-005 authority question.

For source such as:

```telos
let apply = &policy.apply(_)
```

determine whether the resulting runtime value captures:

- receiver only;
- receiver + selector;
- receiver + currently selected method;
- receiver + selected method + historical dispatch world;
- runtime type/conformance environment;
- caller/viewer access authority.

The optimization strategy differs radically depending on the answer. If exact acquisition semantically freezes the selected implementation, repeated current-world lookup is wrong as well as slow. If it freezes only selector/receiver identity, current-world lookup remains necessary.

Required evidence:

- callable/Family specification;
- acquisition lowering;
- runtime object representation;
- tests around method publication/redefinition after acquisition.

## Q2 — What invalidates a built-in numeric fast path?

RTO-003 needs a precise answer to whether core numeric behavior can be:

- overridden by subclasses;
- intercepted;
- changed by world publication;
- reflected to the right operand;
- replaced at runtime for the exact core Int class.

Potential outcomes:

1. exact core Int behavior is sealed/pristine and a tag check is enough;
2. tag + world generation is required;
3. per-class behavior epoch is required;
4. only compiler-proven sacred-selector sites may specialize safely.

Do not implement quickening until one of these is established.

## Q3 — Can ordinary call-site structural shape be made portable without selector-text duplication?

RTO-002 should identify the canonical portable representation of:

- base selector;
- positional count;
- labels;
- getter/method/setter/subscript kind;
- setter lane.

The artifact may retain encoded selector text for identity/reflection while storing a compact structural projection. The validator must prove the two agree rather than treating them as independent truth.

## Q4 — Which current calls already have exact target evidence?

Inventory compiler/lowering output for:

- trait-selected calls;
- associated invocations;
- conditional calls;
- data components;
- existential requirements;
- ordinary nominal calls where checker resolution is exact.

RTO-004 should start with the target category that already has the cleanest stable runtime projection, not force a new proof pipeline into ordinary sends first.

## Q5 — How expensive is runtime environment materialization on real Ecom hot paths?

The current send path can materialize type and conformance environments before or during activation. RTO-001 must distinguish:

- recipe present but resolves to empty;
- non-empty environment materialization;
- reused/interned environment;
- per-call allocation/copy.

If Ecom's hot methods are closed/non-generic, direct-call work should aggressively skip empty environment machinery. If not, environment preparation may need a separate optimization sub-ticket.

## Q6 — Is call-site dispatch-world capture itself expensive?

RTO-002 does not automatically remove world capture because current-world/historical semantics are dynamic.

Measure:

- capture count;
- Arc/Rc/refcount or clone cost;
- generation read;
- whether a cheap borrowed/current handle can be used on ordinary uncaptured sites;
- whether source-range lookup is involved only for bilateral lease reuse.

Do not assume "world capture" means a large clone; inspect the actual representation.

## Q7 — How much of fiscal time is generic bilateral dispatch versus method/frame overhead?

The fiscal workload is the primary discriminator between:

- RTO-003 numeric specialization;
- RTO-007 interpreter/frame work;
- RTO-008 polling;
- RTO-006 component reads.

Opcode/operator/frame counters should answer this before broad implementation.

## Q8 — Are Ecom data values identity-free by language contract?

RTO-009 assumes immutable `data` values can have representation-independent semantics. Verify whether any API exposes physical object identity for data instances.

If identity is observable, compact immediate representation requires either preserving a stable identity abstraction or restricting eligibility further.

## Q9 — How is generic data evidence retained today?

For a value such as `FiscalAmount<C>`, determine where runtime type/conformance identity lives:

- data descriptor;
- object payload/side table;
- constructor environment;
- erased because behavior is monomorphically sufficient.

This decides whether compact generic data can exist without a heap sidecar.

## Q10 — Does the current Value metadata budget permit both DispatchKey and compact data?

RTO-009 and RTO-010 must jointly document:

- current tag bits;
- wrapper bits;
- reserved bits;
- payload interpretation;
- maximum key namespace;
- compatibility with LargeInt/Float/Object references.

If the budget is too tight, prefer descriptor indirection or a different representation strategy rather than squeezing unsafe truncation into fixed bits.

## Q11 — Which frame fields are truly hot?

Before splitting `CallFrame`, collect access frequency for:

- closure;
- ip;
- stack offset;
- type environment;
- conformance environment;
- source range;
- checked-return metadata;
- foreign receiver guard;
- home-frame/nonlocal-return metadata.

RTO-007 should optimize observed cache footprint, not theoretical struct size alone.

## Q12 — What is the required reactor/cancellation latency?

RTO-008 needs explicit latency constraints. An instruction-cadence poll can be optimized only if the replacement has a target bound for:

- worker completion;
- timers;
- pollable readiness;
- cancellation;
- scheduler fairness.

Throughput-only acceptance is insufficient.

## Q13 — What artifact compatibility policy applies to new executable metadata?

RTO-002/RTO-004 may require schema changes. Clarify whether:

- old artifacts are rejected after schema bump;
- migration is supported;
- only same-toolchain artifacts are expected;
- Universe artifacts require regeneration.

The implementation plan should include the correct compatibility work rather than assuming backward compatibility.

## Q14 — What profile threshold justifies a JIT?

RTO-012 should define an explicit readiness criterion, for example:

- interpreter dispatch/call activation remains a substantial profile share after M2;
- hot callables execute enough iterations to amortize compilation;
- tiering metadata is stable;
- expected speedup exceeds compile/maintenance overhead.

Until then, JIT remains a deferred architecture direction.
