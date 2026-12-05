# RTO-005 — Make exact callable capabilities cheap while preserving live-vs-frozen semantics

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

An exact acquired capability has already paid selector-domain and access acquisition cost. The current source makes an important semantic distinction: a live exact `FamilyObject` does **not** freeze an old Method, while `BoundMethodObject` does retain a frozen binding. Repeated invocation should therefore remove invariant selector/shape work and use a world-guarded target cache for live Family without changing that distinction.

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

## Target representations by capability kind

Do not force all callable references into one representation.

### Live exact Family

Current `FamilyObject` already retains:

```text
receiver
exact selector/spec
access/origin authority
optional conditional/trait evidence
```

Add/reuse:

```text
predecoded invocation shape
disposable current-world target cache
world generation/authority guard
```

The cached Method is an optimization, not the capability's semantic identity.

### Frozen BoundMethod

Current `BoundMethodObject` already retains:

```text
method/route head
capture-time route arm snapshot
receiver
conformance environment
```

Do not add current-world lookup to it. Optimize only activation overhead if measured.

### Pattern/MethodFamily forms

Keep their member/snapshot semantics separate. They may need shape-keyed caches later, but are not the Ecom exact-call first target.

## Exact vs pattern Family

This ticket must not optimize wildcard/pattern Family values by pretending they are exact.

Separate paths:

- live exact Family -> predecoded shape + world-guarded cached target + selected activation;
- frozen BoundMethod -> direct captured binding activation;
- unbound exact Family -> bind receiver, preserve live authority, then use exact Family path;
- pattern/multi-selector Family -> current candidate selection/publication lease, possibly with its own future shape cache.

The runtime type should be able to tell which form it has without decoding selector text.

## Invocation path

Desired repeated live exact Family call:

```text
load Family capability
validate arguments against predecoded RTO-002 shape
capture/read current dispatch-world generation
probe receiver-fixed exact-target cache
cache hit -> selected activation
cache miss -> existing live Family resolver -> refill
```

No per-call on a valid hit:

- selector encoding/decoding;
- label-vector construction;
- full hierarchy lookup;
- candidate vector construction.

For BoundMethod, the method is already frozen; there should be no hierarchy lookup even before RTO-005.

## Live-world versus frozen semantics are now a required differential

Current source establishes:

- live `FamilyObject`: retains contract/publication authority, not an old Method/world;
- `BoundMethodObject`: frozen Method/route binding;
- `MethodFamilyObject`: immutable captured method-family snapshot.

The implementation must preserve these three categories.

The remaining Ecom question is which category `&policy.apply(_)` lowers to on the active branch. Capture the disassembly/runtime object rather than inferring from syntax alone.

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

- live exact Family cache hit: zero selector decode and zero label allocation;
- live exact Family cache hit: zero hierarchy/method lookup after the world/key guard;
- live exact Family publication change: cache miss/refresh and correct new behavior;
- BoundMethod: zero current-world lookup before and after optimization;
- pattern Family: no semantic simplification into exact behavior.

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

- live Family: current-world/publication authority + refreshable target cache;
- BoundMethod/MethodFamily snapshot: frozen binding/snapshot;
- selected method handle only where the capability semantics actually freeze one.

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

It is acceptable for exact acquisition to do more invariant work once:

```text
acquire
 -> validate exact selector/domain
 -> validate/capture access authority
 -> retain/precompute invocation shape
 -> allocate callable capability
```

For a live Family, do **not** freeze the current Method merely to make acquisition more expensive once; method publication remains live semantics.

The payoff comes from repeated invocation.

However acquisition must not eagerly materialize large generic environments if they are only needed after later type arguments become known. Retain recipe/evidence appropriately.

## Invocation-time work budget

Target for a closed live exact Family:

```text
load capability
 -> predecoded shape check
 -> cheap world/key guard
 -> cached selected activation
```

A world read/guard remains necessary because the Family is live. The expensive resolver is avoided only on a valid cache hit.

Target for BoundMethod:

```text
load frozen binding + receiver
 -> selected/captured activation
```

No world lookup should be introduced.

## Publication differential test

Maintain two explicit fixtures.

Live Family:

```text
install M1
acquire exact Family F
call F -> M1
publish M2
call F -> current live-Family semantics, normally M2
```

Frozen BoundMethod:

```text
install M1
capture/bind B
publish M2
call B -> M1 frozen binding
```

These tests protect against collapsing distinct capability semantics.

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
