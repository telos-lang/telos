# RTO-005 — Make acquired exact bound callables cheap to invoke

Priority: **P1**  
State: **OPEN**  
Primary workload: pricing.  
Depends on: RTO-001, RTO-002; coordinate RTO-004.  
Existing owner: OPT-011 Family/callable execution.

## Problem

Ecom pricing binds:

```telos
let apply = &policy.apply(_)
```

once, then invokes `apply(...)` 10,000 or 100,000 times.

An exact acquired capability has already paid discovery/acquisition cost. Repeated invocation should not repeatedly enumerate Family candidates, rebuild selector shapes, or rediscover the selected method if the capability semantics retain an exact target.

The current runtime has multiple representations and paths for:

- `Family`;
- `UnboundFamily`;
- `MethodFamily`;
- `BoundMethodFamily`;
- blocks/closures;
- associated/acquired callable references.

RTO-005 must identify which representation Ecom's bound reference uses and make its steady-state `call` path minimal.

## Required audit

Trace `&policy.apply(_)` from compiler lowering through:

- bytecode emitted for acquisition;
- heap object created;
- stored receiver;
- selector/family descriptor;
- dispatch-world lease/capture;
- environment/evidence retained;
- `VM::activate_function`;
- Family activation helpers;
- eventual `call_selected_method_at_site`.

Record RTO-001 counters for candidate scans, encode/decode, world captures and method lookups per bound invocation.

## Target representation

For an **exact bound** callable, prefer a representation conceptually containing:

```text
receiver
exact selected method/callable
predecoded invocation layout
source/selector identity for diagnostics
runtime type/conformance environment or recipe if needed
viewer/access authority if semantically retained
dispatch-world lease/generation required by acquisition semantics
```

The representation may reuse existing Family fields; do not add redundant copies if they already exist.

## Exact vs pattern Family

This ticket must not optimize wildcard/pattern Family values by pretending they are exact.

Separate paths:

- exact bound method capability -> direct selected activation;
- unbound exact capability -> bind receiver then direct selected activation;
- pattern/multi-selector Family -> current candidate selection, possibly with its own future cache.

The runtime type should be able to tell which form it has without decoding selector text.

## Invocation path

Desired repeated call:

```text
load bound capability
validate retained world/target authority if needed
push/reuse bound receiver in call window
activate selected target using RTO-002 layout
```

No per-call:

- family discovery walk;
- selector encoding;
- selector decoding;
- candidate vector construction;
- exact-method hierarchy lookup already frozen by acquisition.

## Historical world semantics

Callable references in Telos may intentionally retain historical dispatch authority. This is not cache staleness; it can be semantics.

The implementation must therefore answer:

- does `&policy.apply(_)` freeze the selected implementation or only the selector?
- does it retain a `DispatchWorld` lease?
- does rebinding preserve the same world?
- what happens after method publication/redefinition?
- how does GC trace historical method/world handles?

Do not replace a frozen capability with "current world + IC" if the spec requires historical invocation.

## Stack/reentry safety

Use the existing stack window and activation machinery. If the bound receiver must be inserted/rearranged, preserve:

- GC rooting;
- native reentry;
- checked return boundaries;
- exception cleanup;
- fiber suspension;
- non-local return rules for blocks.

Avoid temporary `Vec<Value>` unless reentry safety requires ownership.

## Verification

Functional:

- bound exact instance method;
- unbound exact then bind;
- separately acquired exact reference;
- method redefinition after acquisition;
- old/new world invocation comparison;
- private/access-controlled method acquired legally;
- generic method with environment evidence;
- throwing method;
- nested reentry/fiber;
- pattern Family remains dynamic.

Structural:

- repeated exact bound calls: zero Family candidate enumeration;
- zero selector encode/decode;
- zero ordinary hierarchy lookup;
- no new world capture per call if capture already belongs to the capability.

Performance:

- exact-bound microbench;
- `pricingEnterpriseBatch`;
- `pricingStressBatch`.

## Exit criteria

If Ecom's `apply` already enters an exact selected target with negligible overhead, document that evidence and close/narrow the ticket rather than invent another representation.


## Trace the Ecom case as the first implementation fixture

Use the exact pricing source as the diagnostic fixture:

```telos
let policy = DiscountPolicy(1000, Money(0))
let apply = &policy.apply(_)
...
apply(Money(...))
```

The implementer should capture:

1. acquisition bytecode for `&policy.apply(_)`;
2. heap object variant created;
3. fields stored in that object;
4. how `apply(...)` lowers;
5. which branch of `activate_function`/Family activation it enters;
6. candidate selection and selector/layout work on each call.

Add a disassembly/example to the evidence folder. This prevents optimizing the wrong Family category.

## Exact capability state model

Split the conceptual state into four layers:

### Semantic identity

- original selector/operation;
- exact vs pattern acquisition;
- side (instance/class);
- stable callable/requirement identity if available.

### Bound value

- receiver;
- viewer/access authority if retained.

### Dispatch authority

- historical world lease or current-world generation;
- selected method handle if frozen;
- target cache if refreshable.

### Invocation shape

- predecoded RTO-002 layout;
- fixed/rest/labeled information;
- call-environment recipe.

The runtime object need not store these as four structs, but the code should make it clear which fields answer which question.

## Avoid accidental candidate re-enumeration

Current helper `selectors_for_bound_method_family` can build selector/layout vectors for a Family pattern. That is appropriate for a pattern Family.

An exact bound capability should have a discriminator that lets `activate_function` skip this function entirely.

Do not optimize `selectors_for_bound_method_family` first if the Ecom object should never need it.

## Acquisition-time work budget

It is acceptable for exact acquisition to do more work once:

```text
acquire
 -> resolve exact selector/target
 -> validate access
 -> capture/freeze authority
 -> retain/precompute layout
 -> allocate callable capability
```

The payoff comes from repeated invocation.

However acquisition must not eagerly materialize large generic environments if they are only needed after later type arguments become known. Retain recipe/evidence appropriately.

## Invocation-time work budget

Target for a closed exact bound method:

```text
load capability
 -> push/rearrange bound receiver
 -> validate world/target lease if required
 -> existing selected activation
```

No:

- selector parser;
- hierarchy lookup;
- Family candidate vector;
- method-table scan;
- new DispatchWorld capture if already frozen;
- access re-derivation if acquisition authority is persistent by semantics.

## Old-world test scenario

A mandatory test should resemble:

```text
install method M1
acquire bound exact callable F
publish replacement M2
call F
ordinary current-world send
```

Expected outputs must come from the callable/reference specification.

This test is the key guard against "optimizing" historical semantics into current-world semantics.

## GC/rooting considerations

If exact capability stores:

- receiver ObjRef/Value;
- method ObjRef;
- historical world/route metadata;
- environment/evidence handles;

the object's trace implementation must retain all necessary roots.

If method handles are already kept alive by world/callable structures, document that ownership rather than double-rooting arbitrarily.

Forced GC between acquisition and invocation is mandatory coverage.

## Interaction with RTO-004

RTO-004 and RTO-005 should share the selected activation seam, but differ in how they obtain authority:

```text
RTO-004: compiler/executable proof -> selected target
RTO-005: runtime acquisition capability -> selected target
```

Do not merge the authority types merely because both end in the same method.

## Additional benchmark

Create a microbenchmark with:

- direct ordinary method send;
- bound exact method created once then called N times;
- pattern Family call if supported.

This distinguishes whether the bound abstraction has become as cheap as it should be and ensures pattern semantics are not accidentally optimized into exact behavior.
