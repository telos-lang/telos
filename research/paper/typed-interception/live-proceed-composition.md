# Escaped Proceed across compatible later worlds

**Status:** finite model and formal composition source authored; **AUTHORED_NOT_RUN / UNCHECKED**.  
**Claim:** TI-P8.  
**Dependencies:** P3 selected-Arm/Proceed contract plus the P1 behavior-world publication registry.

## 1. The semantic question

A source-owned `Proceed<S, Arm>` may escape the handler activation and be called
later. The type it promises remains:

```text
(arguments <: Arm.Arguments)
    -> Arm.Result
```

The live-world rule must decide which dispatch world a later call uses.

The intended answer is:

```text
retain the old Arm contract
but
select the target in the latest accepted world
```

It is **not**:

```text
freeze target binding at capture time
```

and it is also **not**:

```text
reuse the complete old dispatch world forever
```

Those alternatives would defeat live behavior evolution.

## 2. P3 contribution: retained source Arm

The VM-created Invocation establishes one selected source Arm:

```text
Arm = exact selected source route arm
Arm.Result <: Site.Result
```

An escaped Proceed retains the selector, fixed generic descriptor, selected-arm
argument contract, selected-arm result contract, target surface and authority
needed for a fresh send.

The finite P3 model already expresses fresh reselection:

```text
Proceed(target, arguments)
    -> ordinary select in target_world
    -> TargetArm
```

with:

```text
TargetArm.Arguments <: Arm.Arguments
TargetArm.Result    <: Arm.Result
```

for an admitted Proceed.

## 3. P1 contribution: the Arm contract becomes a live dependency

An escaped capability can remain callable after arbitrary accepted
publications. Therefore its Arm contract must participate in publication
validation for as long as the capability remains live.

The finite composition converts the retained Arm into a P1 call certificate:

```text
ProceedCallCert = {
    Receiver  = S
    Selector  = Arm.Selector
    Arguments = Arm.Arguments
    G         = Arm.G
    Result    = Arm.Result
}
```

The formal bridge additionally requires the certificate's explicit exact-call domain to equal the complete finite domain generated from `S`, `Arm.Arguments`, the exact selector and fixed `G`. Its encoded runtime-key domain must equal `map encode_exact_call` over that structural domain. An empty, partial, or structurally/runtime-mismatched certificate is therefore not a valid escaped-Proceed dependency.

It then registers that certificate as a live dependency:

```text
CodeImage(
    id = proceed-capability:<capability-id>,
    dependencies = [ProceedCallCert]
)
```

The use of `CodeImage` in the finite model is a representation convenience:
P1's registry validates dependencies associated with live executable
authority. A production implementation may use a dedicated capability
dependency record instead. The theorem-significant fact is lifetime:

```text
Proceed is callable
    =>
its Arm-derived call dependency remains in the publication authority set
```

## 4. Publication rule

For a candidate later world `W1`:

```text
publish(W0, W1)
```

may succeed only if every live dependency remains satisfied in `W1`.

Thus, while the escaped Proceed exists:

```text
W1 |= ProceedCallCert
```

must hold for every accepted `W1`.

This allows useful changes. A later world may add a more-specific target arm:

```text
W0:
    add(Expr) -> ExprId

W1:
    add(Expr)        -> ExprId
    add(SpecialExpr) -> SpecialExprId

SpecialExprId <: ExprId
```

A later Proceed whose actual argument is `SpecialExpr` may select the new
`SpecialExpr` arm. Its result remains inside the retained source Arm contract.

By contrast, a candidate that leaves only:

```text
add(Node) -> Result
```

for a Proceed retained as:

```text
add(Expr) -> ExprId
```

must be rejected because `Result </: ExprId`.

## 5. Invocation rule after publication

The capability does not execute through the world at capture.

The finite model calls:

```text
proceed_reselect(state.current, retained_invocation, ...)
```

where `state.current` is the latest successfully published world.

The retained invocation contributes only the stable source contract:

```text
selector
G
Arm.Arguments
Arm.Result
```

The current world contributes executable target selection.

Therefore:

```text
captured epoch e0
accepted publication e1
escaped Proceed invoked after e1
    =>
target selection occurs in world(e1)
```

while still using the original fixed `G`.

## 6. Formal composition

`TypedInterceptionLiveProceed.v` defines `ProceedArmCertificate`.

It relates:

```text
FiniteInvocationEvidence
```

from P3 to a P1 `CallCert` whose fields equal the retained Arm contract.

The main authored results are:

```text
publish_success_preserves_loaded_code

escaped_proceed_contract_survives_publication

escaped_proceed_later_target_result_refines_source_arm

escaped_proceed_keeps_source_selector_generic_and_arguments
```

The proof path is intentionally explicit:

```text
P3 FiniteInvocationEvidence
    ↓
ProceedArmCertificate
    ↓
CallDependency in live P1 registration
    ↓
accepted BehaviorWorldSeed.publish
    ↓
publish_success_world_satisfies_registry
    ↓
CallSatisfied(new world, ProceedCallCert)
    ↓
new-world target result <: retained source Arm.Result
```

The proof does not assume "compatible later world" as an unexplained premise;
compatibility is obtained through the executable P1 registry checker's accepted
publication relation.

## 7. Finite controls

`test_interception_live_proceed.py` authors four controls.

### Compatible new specialization

Capture under:

```text
Expr -> ExprId
```

then publish:

```text
SpecialExpr -> SpecialExprId
```

with:

```text
SpecialExprId <: ExprId
```

Expected:

```text
publication accepted
later Proceed selects SpecialExpr arm
G is unchanged
later epoch is observed
```

### Incompatible widening

Remove the retained-compatible Expr arm so the remaining target is:

```text
Node -> Result
```

Expected:

```text
publication rejected with RESULT_WIDENING
old state remains authoritative
```

### Dependency lifetime

Remove the capability's live dependency registration while retaining the
capability object.

Expected:

```text
invoke_live_proceed rejects:
LIVE_PROCEED_DEPENDENCY_NOT_RETAINED
```

### Compatible implementation replacement

Replace the selected target body's binding/body identity without changing its
typed route contract.

Expected:

```text
publication accepted
later Proceed uses the new current-world implementation
```

This deliberately distinguishes indirect typed call authority from a frozen
exact binding.

## 8. Production correspondence

The current production VM already has two useful pieces of the desired shape.

### GC-owned escaped state

`Proceed` owns an `Arc<InterceptionCall>` through a heap object. It does not
retain a raw stack-frame pointer.

### Fresh selection

`resume_interception` performs a fresh target lookup/selection and checks its
returned value against the retained `InterceptionCall.result_type`, which is
the source Arm result.

The production VM now implements an important part of P1's machinery:
`DispatchWorld` is immutable/persistent, each publication advances a generation,
old worlds remain alive while captured through `Arc<DispatchWorld>`, and ordinary
sends execute against an explicit `DispatchWorldCapture`.

For escaped Proceed specifically, `resolve_interception_target` calls
`capture_dispatch_world()` for every fresh target send. A Proceed invoked after
publication therefore selects in a newly captured **current** world rather than
silently reusing the Invocation's original world.

What production does **not** yet implement is the live-dependency half of the P1
publication authority. `publish_dispatch_class` currently creates/publishes the
new immutable world without validating a registry of active call contracts, and
an escaped `Proceed` does not register its retained Arm contract as a
publication dependency.

Consequently current production behavior supports:

```text
escaped capability owns durable typed state
+ immutable generation-stamped dispatch worlds
+ fresh current-world target selection on invocation
```

but cannot yet establish:

```text
every later behavior publication was admitted only after validating
the escaped capability's retained Arm contract
```

The missing TI-P8 production mechanism is therefore specifically
**live-dependency registration, publication-time compatibility validation, and
lifetime-correct dependency release**—not immutable-world capture itself.

## 9. Lifetime rule

The formal/model slice currently registers the Proceed dependency and keeps it
indefinitely.

A production implementation needs a precise release condition:

```text
dependency may be removed only when no live capability can invoke it
```

Possible implementations include:

- the Proceed heap object's lifetime directly roots one dependency token;
- one ref-counted dependency owner shared by Invocation and all cloned Proceed
  capabilities;
- GC finalization/reclamation removes the dependency only after the last
  capability becomes unreachable;
- a world/dependency epoch structure retains dead records until it is safe to
  reclaim them.

The theorem does not require a particular data structure. It requires that no
publication can stop validating the dependency while a callable Proceed still
exists.

## 10. Mutation obligations

TI-P8 must reject at least:

```text
M36: capability remains live but its Arm contract is never registered
M37: later invocation reuses capture world instead of latest accepted world
M38: dependency is dropped while a callable capability remains
M39: later invocation reconstructs/infer a different G
M40: registered exact-call domain omits callable Arm tuples
M41: encoded runtime-key domain disagrees with structural exact-call domain
```

Each violates a different part of the composition.

## 11. Promotion boundary

TI-P8 cannot be promoted until all of the following hold:

1. the relevant P1 publication/registry theorem source is proof-assistant
   certified;
2. `TypedInterceptionLiveProceed.v` is certified against that exact P1
   revision;
3. production publication retains and validates escaped-Proceed dependencies;
4. production capability lifetime/reclamation cannot drop a dependency early;
5. an instrumented run demonstrates a capability captured before publication
   selecting a compatible newly published specialization afterward;
6. an incompatible candidate is rejected while the capability is live;
7. trace evidence confirms the same fixed `G` and retained Arm result contract.

Until then the correct status is:

```text
AUTHORED_NOT_RUN
BLOCKED on certified P1 + production publication correspondence
```
