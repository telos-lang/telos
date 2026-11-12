# Proposed Amendment to `typed-dispatch.md` — Shared Route Resolution Authority

**Status:** Proposed normative amendment.
**Target:** `typed-dispatch.md`.
**Purpose:** State explicitly that ordinary/Dynamic sends, typed interception, and executable reflection project one semantic route-resolution operation and preserve the same failure phases.

## 1. Shared-resolution rule

Add:

> **DSP-ROUTE-KERNEL.** Once selector/declaration resolution and generic-state establishment have produced an effective instantiated route, every component that needs arm selection uses the same semantic route-selection authority. Runtime sends, proxy stubs, reflective `DynamicRoute.resolve`, and equivalent tooling queries may have different presentations/caches, but they must agree on the unique selected arm or the same no-admitting-arm result for the same world, receiver specialization, fixed `G`, and exact argument type descriptors.

The implementation need not expose one public function. The semantic authority must nevertheless be singular.

## 2. Fixed-`G` resolution

Define the conceptual operation:

```text
selectArm(
  effectiveRoute,
  fixed G,
  exact runtime argument descriptors,
) -> Selected(ResolvedRouteArmKey) | NoAdmittingArm
```

It applies the existing route-set admission, specificity, monotonicity, and ambiguity laws.

No consumer may reinterpret arm ordering or specificity independently.

## 3. Dynamic-`G` resolution

Where the initiating boundary has not fixed `G`, use the existing Dynamic generic inference authority first:

```text
infer G from effective route + argument descriptors
        ↓
G fixed exactly once
        ↓
selectArm(effectiveRoute, G, argument descriptors)
```

Add:

- **DSP-DYNAMIC-G-ONCE.** A Dynamic/proxy/reflection operation does not try a different generic instantiation merely because fixed-`G` arm selection later fails.
- **DSP-DYNAMIC-G-SHARED.** Dynamic reflective resolution and Dynamic send resolution use the same generic inference semantics and produce equivalent fixed `G` for equivalent inputs/world.

## 4. Failure phases

Preserve these distinctions:

```text
selector/declaration absent
    → terminal miss / dNU path where applicable

invalid supplied fixed G / generic instantiation failure
    → typed generic-instantiation failure

Dynamic generic inference failure
    → typed generic-inference failure

selector and G established, but no arm admits arguments
    → route argument/type failure

selected arm
    → result checked against caller/site contract
```

Add:

- **DSP-FAILURE-PHASES.** Reflection/tooling APIs that expose dispatch resolution must not collapse these phases into one “not found” result.
- **DSP-NO-ARM-NOT-MISS.** A selector whose effective route exists but has no admitting arm is not a selector miss.

## 5. Result contracts

The selected runtime arm may be narrower than the caller application's route/result contract. The caller contract remains authoritative at the send boundary.

Existing result covariance and `DSP-RESULT-EXPECTS` rules continue to apply.

For typed interception:

```text
Arm::Result <: Site::Result
```

For `Proceed`, target reselection must remain within `Arm::Result` by route monotonicity/covariance.

## 6. Reflection projection

Add:

- **DSP-REFLECTION-PROJECTION.** Executable route reflection is a projection of dispatch planning, not a second dispatch system. A reflection implementation may return descriptors, diagnostics, and method handles, but arm identity comes from the shared resolution authority.
- **DSP-REFLECTION-NO-SIGNATURE-LOOP.** It is nonconforming to implement reflective route choice by an independently maintained loop over reflected signatures if that loop can disagree with normal dispatch.

## 7. Proceed boundary

Add:

- **DSP-PROCEED-BOUNDARY.** `Proceed.proceed` / `proceed(with:)` establish an ordinary new send boundary after replacement argument evaluation. They preserve fixed `G`, capture the latest compatible target world at that boundary, and use `DSP-ROUTE-KERNEL` for target arm selection.

## 8. Invariants

| ID | Statement |
|---|---|
| DSP-ROUTE-KERNEL | every arm-selection consumer projects one semantic authority. |
| DSP-DYNAMIC-G-ONCE | Dynamic generic inference fixes one G before arm selection. |
| DSP-DYNAMIC-G-SHARED | Dynamic reflection and Dynamic send infer G identically for identical inputs/world. |
| DSP-FAILURE-PHASES | selector miss, fixed-G instantiation failure, Dynamic inference failure, no arm, and selection remain distinct. |
| DSP-NO-ARM-NOT-MISS | no admitting arm is not dNU/selector absence. |
| DSP-REFLECTION-PROJECTION | executable reflection projects dispatch resolution rather than inventing a parallel system. |
| DSP-REFLECTION-NO-SIGNATURE-LOOP | independent reflection-only arm algorithms are forbidden. |
| DSP-PROCEED-BOUNDARY | proceed establishes a fresh ordinary target send boundary. |
