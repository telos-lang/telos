# Finite-kernel correspondence for typed interception

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


## Status

**AUTHORED_NOT_RUN / UNCHECKED**

This document records the intended correspondence between the shared finite typed-dispatch kernel and the P3 typed-interception calculus. It is a source-level proof plan and audit map. It does not claim that the Rocq/Coq files have been parsed or certified.

## 1. Purpose

The positive P3 theorem should not assume an abstract selector whose premises already state the desired Site/Arm relationship. The finite mechanization now uses `FiniteDispatchCore.v` as the selection authority.

The bridge has three layers:

1. **shared dispatch facts** — exact call domains, `resolve_call`, unique least selection, route-result monotonicity;
2. **P3 finite evidence** — Site/Arm invocation evidence, retained-Arm target representation, mapped caller alternatives, stack links;
3. **abstract operational machine** — handler entry/return, Proceed, target return, final bypass, preservation/progress.

The central research requirement is that layer 2 is *derived* from layer 1 and only then converted into layer 3.

## 2. Concrete Site

`FiniteSite` contains:

```text
receiver bound
exact selector
argument bounds
ground generic descriptor G
result bound
```

Its exact runtime call domain is not producer-supplied. It is:

```text
generate_call_domain
  finite_types
  receiver_bound
  selector
  argument_bounds
  G
```

This reuses the shared semantic definition.

`site_checkedb` is exactly `semantic_call_okb` over those fields.

## 3. TI-P1 from the shared kernel

Given:

```text
site_checkedb world site = true
call ∈ site_domain world site
```

`semantic_call_okb_sound` yields:

```text
ExactCallWithinBounds call Site
exists winner:
  resolve_call world call = Selected winner
  winner.Result <: Site.Result
```

The bridge then opens the selected route entry and applies `select_arms_selected_least` to derive that `winner`:

- is a declared arm of the actual route;
- admits the exact runtime arguments;
- is least among all admitting declared arms;
- is unique among least admitting candidates.

This is packaged as:

```text
FiniteInvocationEvidence world site call winner
```

Therefore the finite P1 statement is not “there exists some Arm satisfying the desired result bound.” It identifies the Arm returned by the shared `resolve_call`.

### Selector and generic identity

`ExactCallWithinBounds` additionally gives:

```text
call.selector = Site.selector
call.G = Site.G
```

The machine Arm key inherits selector/G from that checked Site identity while retaining the actual selected arm identity, parameters, and result.

## 4. Why Site arguments are not required to contain Arm parameters

The bridge does **not** assert:

```text
Arm.Parameters <: Site.ArgumentBounds
```

as a general theorem.

That relation is stronger than ordinary overload admission requires. An exact runtime type may inhabit both the static Site bound and a selected overload domain even when those two declared types are incomparable.

The sound invariant is:

```text
ExactArguments <: Site.ArgumentBounds
ExactArguments <: Arm.Parameters
```

This is why the abstract final/direct-selection relation no longer requires `TargetArm.Arguments <: Site.Arguments`. Exact call admission belongs to the concrete dispatch evidence.

## 5. TI-P3 from unique least selection and route monotonicity

`Proceed` retains a source/proxy Arm contract but performs an ordinary send against the target surface.

To derive the target-selected result bound without assuming it directly, the finite target route must contain an admitting broad arm representing the retained contract:

```text
broad.Parameters = retained.Parameters
broad.Result     = retained.Result
broad admits exact Proceed call
```

The actual target selection is:

```text
resolve_call target_world target_call = Selected target
```

Because `target` is the unique least admitting arm and `broad` is admitting:

```text
target.Parameters <: broad.Parameters
```

hence:

```text
target.Parameters <: retained.Parameters
```

For results, checked route monotonicity gives, for a distinct more-specific target arm:

```text
target.Result <: broad.Result
```

and therefore:

```text
target.Result <: retained.Result
```

If `target` is the represented broad arm itself, finite subtype reflexivity supplies the same result.

This decomposition matters:

- **argument refinement** comes from leastness;
- **result refinement** comes from the route-result covariance law.

Neither is introduced as a free P3 axiom.

## 6. Concrete machine adapter

`TypedInterceptionFiniteMachineBridge.v` converts finite evidence into the abstract machine vocabulary.

### Source invocation

From `FiniteInvocationEvidence` it constructs:

```text
SourceInvocation
  machine_site_key(Site)
  machine_selected_arm_key(Site, winner)
```

with:

```text
same selector
same G
winner.Result <: Site.Result
```

### Proceed selection

From `FiniteProceedEvidence` it constructs:

```text
ProceedSelection
  retained Arm key
  target Arm key
```

with:

```text
same selector
same G
target.Parameters <: retained.Parameters
target.Result <: retained.Result
```

The exact target call separately proves that its selector/G equal the retained Site identity.

### Entry target / finality

The same concrete target-selection evidence can be used for entry-time finality classification.

For ordinary interception, the direct target result is accepted by the original caller because:

```text
EntryTarget.Result
  <: RetainedArm.Result
  <: Site.Result
```

For result-mapped interception this implication does **not** hold in general. A final path bypasses the handler, so no result transformation occurs. Final direct result acceptance remains an explicit mapped-caller gate.

## 7. Caller result contracts

The abstract machine now uses a downward-closed predicate:

```text
caller_accepts : ResultType -> Prop
```

instead of equating “caller result” with one synthetic finite `TypeId`.

This is important for the finite mapping theorem.

### Ordinary caller

Ordinary interception instantiates:

```text
caller_accepts(R) := R <: Site.Result
```

### Mapped caller

The finite mapped surface computes:

```text
reachable_selected_results(world, Site)
mapped_caller_results(F, world, Site)
```

where the latter is the armwise image of actual reachable selected-arm results.

The selected source arm satisfies:

```text
F(Arm.Result) ∈ mapped_caller_results(F, world, Site)
```

The concrete mapped caller predicate is:

```text
MappedCallerAccepts(result) :=
  exists bound in mapped_caller_results:
    result <: bound
```

This predicate is downward closed by finite subtype transitivity.

Therefore the machine can accept:

```text
HandlerBound = F(Arm.Result)
```

without manufacturing a synthetic `F(Site.Result)` or assuming a union constructor.

### Concrete Result representation

`TypedInterceptionResultRepresentation.v` separates two claims about Telos's concrete transformed static Result `C`.

**Safe representation** requires:

```text
forall semantic armwise bound B:
  B <: C
```

and, by downward closure, every semantically accepted result also inhabits `C`. This is sufficient for preservation because the handler bound remains `Rekey<Arm>.Result`.

**Exact representation** additionally requires, for every known finite type `R`:

```text
R <: C
iff
R is accepted by the armwise semantic caller contract
```

Exactness is a precision theorem. A broad nominal `C` may be safe but imprecise without making interception unsound. The negative theorem reappears only if that broad caller Result is reused as the handler bound.

## 8. Result-only Rekey

`TypedInterceptionRekey.v` defines armwise mapping:

```text
map_arm(a) = {
  identity  = a.identity
  selector  = a.selector
  G         = a.G
  arguments = a.arguments
  result    = F(a.result)
}
```

The finite machine adapter converts this directly to the abstract `RekeyShape`.

Functional correspondence proves uniqueness of the constructed target arm *shape*. Route admission remains separate:

```text
mapped specific result <: mapped broad result
```

must still hold wherever the source arm domains are ordered.

This separation is essential to the negative theorem: an invalid surface transform must fail route formation before interception is considered.

## 9. Same-surface stacks

For one same-surface handoff:

```text
Site_inner.selector = Site_outer.selector
Site_inner.G        = Site_outer.G
Site_inner.arguments = Arm_outer.parameters
Site_inner.result    = Arm_outer.result
```

The finite bridge proves literal abstract key equality:

```text
machine_site_key(inner) =
machine_selected_arm_key(outer, Arm_outer)
```

and the shared subtype closure composes:

```text
Arm_inner.Result
  <: Site_inner.Result
   = Arm_outer.Result
  <: Site_outer.Result
```

The Python operational model contains `StackHandoffState` plus an arbitrary-depth `StackMachineState` driver.

A valid handoff requires:

- the outer target surface equals the inner source surface;
- both layers are currently in the same-surface/non-transforming stack fragment;
- inner Site selector/G/argument bounds/result equal the outer selected Arm.

Nested Proceed pushes a suspended outer-handler continuation. When a deeper layer completes, unwind checks the result against the retained outer Arm before restoring that handler. `TypedInterceptionFiniteStack.v` formalizes the arbitrary-depth result chain and proves the returned result refines every enclosing Arm and Site. Full abnormal-control-flow semantics and transformed stacks remain later work.

## 10. Generic identity

Generic inference is not modeled inside the selector.

The checked Site already contains one ground `G`, and exact-domain membership proves:

```text
ExactCall.G = Site.G
```

`FiniteProceedEvidence` requires the target call to retain the same Site `G`, and the machine target key uses that same descriptor.

No arm-by-arm generic reinference operation appears in the bridge.

## 11. Rest exactness

`TypedInterceptionFiniteExtensions.v` models one symbolic rest stub as a declaration template:

```text
receiver bound
argument bounds
G
result bound
stub identity
```

Instantiation takes the incoming exact selector:

```text
instantiate_rest_site(stub, incoming_selector)
```

and only substitutes that selector.

A checked invocation then proves:

```text
call.selector = incoming_selector
call.G = stub.G
```

The single stub identity is independent of selector instantiation. This is the formal counterpart of finite synthesis with exact per-call selector identity.

## 12. Entry-target finality

Finality is represented by a key containing:

```text
target receiver
exact selector
selected target arm identity
```

The retained source/proxy Arm is deliberately absent from the finality key.

This permits the required case:

```text
retained source Arm: broad, nonfinal
actual entry target Arm: narrower, final
```

without ambiguity.

The operational machine must bypass the handler based on the latter.

## 13. What remains abstract

Even after this bridge, the following are not proved:

- compiler construction of the source Site;
- compiler/runtime encoding of `CallKey`;
- equality between production route selection and `FiniteDispatchCore.resolve_call`;
- production mapped-surface generation;
- production proof/trace that the concrete transformed caller Result satisfies safe representation; exactness only if claimed;
- inline-cache correctness;
- reflection opacity / no-forgery;
- allocation and GC-root safety;
- live-world escaped Proceed;
- argument-changing mappings;
- transformed stack composition;
- effects/exceptions and exactly-once abnormal unwind semantics;
- production nested stack unwind tracing.

Those require separate correspondence or extension theorems.

## 14. Certification gate

Before any finite theorem row is promoted beyond `AUTHORED_NOT_RUN`:

1. run Rocq/Coq on the complete P3 dependency slice;
2. eliminate syntax/proof failures without weakening statements;
3. run `Print Assumptions` for promoted theorem families;
4. confirm no `Admitted`, `Axiom`, or equivalent desired-conclusion oracle was introduced;
5. record exact revision/toolchain/commands/raw output;
6. cross-check the formal selector outcomes against the Python reference model.

Until then these files remain authored proof source only.
