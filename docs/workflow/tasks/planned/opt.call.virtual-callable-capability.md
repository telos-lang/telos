---
ticket_code: T0023
---

# opt.call.virtual-callable-capability — Virtualize non-escaping callable capabilities without freezing live semantics

State: **PLANNED**
Rank: **8 of 26**  
Priority: **P0–P1**  
Estimated effort: **L**  
Expected benefit: **Very high in pricing**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Elide the physical heap representation of a first-class callable capability when the compiler can prove that the capability:

- is immutable;
- does not escape;
- is not reflected on or compared as a value;
- is used only through a statically understood invocation operation;
- retains enough acquisition authority to reproduce canonical live/frozen semantics.

Primary motivating shape:

```telos
let policy = DiscountPolicy(1000, Money(0))
let apply = &policy.apply(_)
...
apply(amount)
```

The desired compiler state is conceptually:

```text
apply := VirtualCallableCapability {
    kind: LiveExactFamily,
    receiver: <policy value or virtual product leaves>,
    selector/operation: apply(_),
    acquisition authority: ...,
    trait/conditional evidence: ...,
}
```

rather than an allocated `Object::Family` when no program operation observes that object as a value.

## Repository semantics that constrain this optimization

### Live `FamilyObject` is not a frozen Method

`telos-core/src/heap/object.rs::FamilyObject` retains:

- `receiver: Value`;
- exact/pattern `FamilySpec`;
- optional restricted selector scope;
- `ExactFamilyAuthority` or pattern publication authority;
- conditional dispatch entries;
- optional trait-dispatch evidence.

The source explicitly documents:

> A live Family retains a contract dependency, not an old Method or world.

Therefore capability virtualization cannot replace a live Family with a cached `Method` or `BoundMethodObject`.

### `BoundMethodObject` is different

`BoundMethodObject` retains:

- a specific method/route head;
- capture-time route-arm snapshot;
- receiver;
- captured conformance environment.

Its `world_binding()` reconstructs a **frozen** binding. This is a different semantic capability and must remain distinct in the virtual representation.

### Method-family snapshots are different again

`MethodFamilyObject` and `BoundMethodFamilyObject` retain immutable captured method-family state. Do not route them through the live-Family optimization merely because both are callable.

## Existing lowering authority

`ModuleLoweringSemantics::callable_references` already classifies prefix-`&` acquisition through `CallableReferenceLoweringSpec`.

Relevant variants include:

- `MakeBoundFamily` — live receiver-bound Family;
- `MakeUnboundFamily` — live receiver-independent Family;
- `MakeAssumedFamily` — live exact Family from caller evidence;
- `MakeExistentialFamily` — live exact Family from packed evidence;
- `MakeResolvedBoundMethod` — exact frozen bound method;
- constructor/component thunks;
- `MakeAssociatedFamily` — frozen associated family descriptor.

`FamilyApplicationLoweringSpec` separately classifies first-class family application.

This is the authoritative basis for virtualization. Do not decide capability kind from syntax such as the presence of `&` alone.

## Mandatory Ecom trace gate

Before implementation, capture the exact pricing path:

1. semantic `CallableReferenceLoweringSpec` for `&policy.apply(_)`;
2. bytecode emitted at acquisition;
3. runtime `Object` variant currently allocated;
4. exact versus pattern Family spec;
5. retained conditional/trait evidence;
6. bytecode/lowering spec for `apply(...)`;
7. actual VM activation branch;
8. dynamic allocation count for the capability;
9. selector decode / current-world lookup count.

If the measured source is not a live exact `FamilyObject`, rewrite the first implementation slice around the observed representation rather than forcing the plan.

## Semantic model for a virtual capability

Use a compiler-only representation distinct from heap objects.

Conceptual shape:

```rust
enum VirtualCallableCapabilityKind {
    LiveExactFamily,
    LiveAssumedFamily,
    LiveExistentialFamily,
    FrozenBoundMethod,       // optional later lane
    FrozenAssociatedFamily,  // optional later lane
}

struct VirtualCallableCapability {
    binding: BindingId,
    kind: VirtualCallableCapabilityKind,
    receiver: Option<VirtualValueRef>,
    operation: FamilyOperationShape,
    acquisition: StableCapabilityAuthority,
    call_environment: Option<StableCallEnvironmentRecipe>,
    result_type: Option<RuntimeTypeRecipe>,
}
```

The representation is not persisted as runtime object identity. It is an optimization of a source value whose identity is proven unobserved.

## Acquisition semantics must still occur at the acquisition point

Virtualization removes **representation**, not language-visible acquisition checks.

If ordinary Family acquisition performs runtime work that can fail or establish authority, preserve its timing:

- access/viewer validation;
- selector-domain restriction authentication;
- trait/conditional evidence capture;
- exact/pattern inventory validation;
- any required runtime type/surface check.

Do not defer a potentially failing acquisition-time check until the first call merely because no heap object is created.

After those checks, retain the resulting stable acquisition authority in compiler/runtime-prepared metadata rather than `Object::Family` when escape analysis permits.

## Capability-use analysis

Add a small dedicated use summary rather than overloading product use analysis.

Conceptual taxonomy:

```rust
enum CallableCapabilityUse {
    Invoke { operation, range },
    ImmutableAlias { target },
    Return,
    PassAsValue,
    Store,
    Capture,
    Reflect,
    CompareIdentity,
    Restrict,
    DynamicApplication,
}
```

Initial virtualization eligibility:

```text
all uses are Invoke
or narrowly supported immutable aliases that themselves satisfy invoke-only use
```

Materialize/decline for:

- return;
- opaque argument passing;
- global/field/collection storage;
- escaping closure capture;
- reflection (`spec`, `selector`, `pattern`, `isExact`, etc.);
- identity/sameness observation;
- dynamic shape application not modeled by the optimizer;
- Family restriction unless the restriction operation itself is modeled as a virtual capability transform.

## Binding identity and aliasing

Key virtual capability state by semantic `BindingId`, not source variable spelling.

An immutable alias may point to the same virtual capability if both bindings remain non-escaping/invoke-only. Do not allocate a second capability merely because the source creates another immutable name.

Do not conflate this with `opt.data.alias-propagation`; share a generic binding-to-virtual-value concept if one emerges, but keep callable semantics separate.

## Receiver representation

The receiver may be:

- an ordinary materialized `Value` local;
- a constant/static value;
- a virtual transparent product from LANG005;
- an inline receiver/parameter from exact inlining / inlined-call scalarization.

Use a representation-neutral `VirtualValueRef`/equivalent.

### Important Data opportunity

For pricing, `policy` is itself transparent Data. If the capability is invoke-only and its target is inlined, the compiler should be able to retain:

```text
DiscountPolicy
  basisPoints            -> Int leaf
  minimum.minorUnits     -> Int leaf
```

without ever constructing either the `DiscountPolicy` object or the `FamilyObject`.

This is why virtual callable capability elimination is upstream of the full inlined-call scalarization acceptance target.

## Live Family invocation semantics

A virtual live Family must still observe the same publication/current-world behavior as a materialized live Family.

Two execution lanes are valid.

### Lane A — exact inline fast path

If `opt.call.exact-inline` authorizes guarded or stable exact inlining:

```text
virtual capability
 -> validate target/world guard when required
 -> inline body using virtual receiver
```

### Lane B — selected/live fallback

On guard miss or when not inlined:

```text
virtual capability authority
 -> capture current dispatch world
 -> run the same authoritative live resolver
 -> `opt.call.statically-selected-direct-invoke`
```

The fallback does not necessarily need to allocate a `FamilyObject` if runtime helpers can consume the same acquisition authority directly.

However, if reusing the canonical live resolver safely requires a real Family in the first implementation, **lazy materialization on the fallback path is acceptable**. Correctness is more important than eliminating a rare miss allocation.

## Live versus frozen differential requirement

Mandatory test pair:

```text
install M1
acquire live Family F
invoke F -> M1
publish legal M2
invoke F -> current live behavior (M2 where publication semantics select it)
```

versus:

```text
install M1
capture frozen BoundMethod B
invoke B -> M1
publish M2
invoke B -> M1
```

The virtualized live capability must match the first sequence, never the second.

## Trait/conditional/assumed evidence

### Trait-derived Family

`FamilyObject::trait_dispatch` retains invocation/evidence needed to resolve the live target in the current dispatch world.

Virtual state must retain equivalent semantic authority and acquiring caller environment inputs. Do not reduce trait-backed Family to `receiver + selector`.

### Conditional family entries

`MakeBoundFamily` may retain compiler-selected conditional members. Virtual invocation must preserve their applicability/declaring-owner semantics exactly.

### Assumed generic Family

`MakeAssumedFamily` depends on the caller's active conformance slot. If the virtual capability survives across a region where that environment changes or escapes, decline virtualization unless the evidence is explicitly retained.

### Existential Family

Packed existential evidence belongs to the capability. First implementation may defer this lane if it complicates lifetime/rooting.

## Family restriction

`Family.restrict<Q>()` is a capability transformation, not an ordinary call.

Initial choices:

- mark restriction as an escape/materialization boundary; or
- later add a virtual transform that narrows the retained selector scope/evidence without allocating.

Do not silently treat restriction as identity.

## GC and lifetime

A heap `FamilyObject` normally traces its receiver and retained evidence.

When virtualized:

- materialized receiver values must remain rooted in ordinary frame locals;
- virtual product leaves remain rooted `Value` slots;
- any heap-owned evidence/reference retained by compiler-prepared state must have an explicit rooting owner;
- no VM-local cache may retain an untraced `ObjRef` merely because the source Family allocation was removed.

Audit forced-GC between acquisition and every invocation.

## Source and diagnostics

The virtual capability remains a source-level value. Preserve acquisition and call source ranges separately:

- acquisition diagnostics point to `&receiver.selector`;
- invocation diagnostics point to `apply(...)`;
- access/evidence failures retain canonical range ownership.

## Detailed implementation plan

### Phase A — trace and classify Ecom

Complete the mandatory representation trace and add permanent counters/fixtures proving the acquisition kind.

### Phase B — capability-use planner

Build a per-callable plan keyed by `BindingId`:

```text
CallableCapabilityPlan
  acquisition spec
  use summary
  virtualization decision/reason
```

Rejection reasons should include:

```text
NonFamilyRepresentation
PatternFamily
MutableBinding
Returned
PassedOpaque
Stored
Captured
Reflected
IdentityObserved
DynamicApplication
RestrictionUnsupported
EvidenceLifetimeUnsupported
```

### Phase C — virtual exact live Family

Implement only `MakeBoundFamily` with exact selector and invoke-only local use.

At acquisition:

- evaluate receiver exactly once;
- perform required acquisition validation;
- bind virtual capability metadata;
- emit no `Object::Family` allocation.

### Phase D — invoke through selected activation

Compile invocation of the virtual capability directly from retained authority and receiver source.

First prove parity without inlining; this isolates capability elision from exact inlining.

### Phase E — integrate exact inlining

Allow the receiver source to flow into `opt.call.exact-inline`. If receiver is a virtual product, `opt.data.inlined-call-scalarization` will consume its leaves.

### Phase F — aliases and additional exact Family kinds

Add immutable invoke-only aliases, then consider assumed/trait/existential exact Family variants based on profile coverage.

### Phase G — lazy materialization boundaries

If a virtual capability reaches a rare value-observation boundary, materialize the canonical capability immediately before that boundary rather than disabling virtualization for its entire lifetime where safe.

This is optional follow-up and should not delay the core invoke-only lane.

## Telemetry contract

Report:

```text
callable_capability.considered
callable_capability.virtualized
callable_capability.rejected_by_reason
Family allocations by acquisition site
virtual capability invocations
live resolver calls
selected activation calls
inline activations
fallback Family materializations
world guard hit/miss
```

For Ecom, explicitly report `&policy.apply(_)` acquisition count and dynamic invocation count.

## Structural acceptance

For an invoke-only exact live Family local:

```text
heap Family allocation       = 0
Family object load on call   = 0
selector decode on hot path  = 0 when prepared
receiver re-evaluation       = 0
live/current-world semantics = preserved
selected/inline activation   = 1 per invocation
```

If `opt.data.inlined-call-scalarization` also succeeds, the captured transparent receiver may remain unmaterialized.

## Correctness matrix

- exact live Family, one invocation;
- repeated invocation in loop;
- immutable alias with invoke-only uses;
- labeled arguments;
- getter/call operation mismatch;
- private/protected legally acquired selector;
- conditional selected member;
- trait-backed exact Family;
- assumed generic Family (when supported);
- route-head live behavior;
- legal publication after acquisition;
- frozen BoundMethod control;
- reflection use -> materialize/decline;
- return/store/capture -> materialize/decline;
- forced GC between acquisition/invocation;
- fiber/reentry;
- source-free executable.

## Ecom acceptance

For pricing:

1. prove which capability `&policy.apply(_)` creates;
2. eliminate its heap allocation if eligible;
3. prove all 10k/100k calls use virtual invocation;
4. measure whether receiver `DiscountPolicy` remains virtual after the rank-13 virtualization wave;
5. compare call/invoke/Data allocation counters before timing claims.

## Failure modes

- freezing a live Family into a `Method`/BoundMethod;
- deferring acquisition-time access failure until first invocation;
- dropping conditional/trait evidence;
- treating pattern Family as exact;
- losing the receiver as a GC root;
- allocating a Family on every virtual invocation fallback;
- using variable spelling instead of `BindingId`;
- identity/reflection use accidentally observing that the object was elided;
- re-resolving under a different world than the one used for activation.

## Non-goals

- optimizing pattern Family;
- changing callable reference semantics;
- converting live Family to BoundMethod;
- removing all first-class callable allocations globally;
- escaping capability virtualization;
- dynamic pack specialization;
- replacing `opt.call.statically-selected-direct-invoke`.

## Start/finish gate

Representation tracing is mandatory before implementation.

The first implementation closes when an exact, invoke-only, non-escaping live Family can remain virtual from acquisition through repeated invocation, with zero Family allocation and exact live publication/evidence/access semantics.

## Live source reconciliation — 2026-12-21

Lifecycle **PLANNED**. Existing exact Family and BoundMethod paths preserve distinct live and captured semantics. The virtual callable capability proposal remains unimplemented; establish the Ecom trace and escape/identity contract before authorization.

Source anchors: `telos-core/src/vm/send.rs::acquire_exact_family_authority, activate_bound_method`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
