# Finite reference-model contract

## Purpose

The Python model is a falsification and correspondence tool. It is not Telos and it is not authoritative merely because a control eventually passes.

P3 extends the existing finite dispatch model rather than defining a second selector.

## Shared authority

The shared kernel continues to own subtype relations, exact runtime domains, route arms, argument admission, unique-least selection, route-result monotonicity, finite call domains, and static result bounds.

`interception.py` imports these operations and must not copy or weaken them.

## P3 objects

### SiteKey

The caller's static operation key: exact selector, fixed ground generic descriptor, static argument bounds, and static result bound.

### ArmKey

The actual declared runtime-selected arm: arm identity, same exact selector, same ground generic descriptor, declared argument bounds, and declared result.

### InvocationEvidence

A Site/Arm pair plus the exact runtime call that caused selection. Model construction succeeds only after the ordinary call certificate and shared selector succeed.

### ResultMappedRoute

Armwise result mapping retaining source arm identity. This is the finite correspondence counterpart of `Rekey<Arm,T>`. A mapped route is admitted only when its target results preserve route-result monotonicity.

### ProceedSelection

A fresh ordinary target selection under a retained Arm contract. The target-selected arm must retain selector/G, admit the replacement exact arguments, refine the retained Arm parameter pack, and return below the retained Arm result.

### FinalityIndex

Models only the P3 finality question: whether the exact selected target arm bypasses interception. It does not duplicate P1 publication semantics.

### RestClauseStub

Models finite synthesis: one symbolic stub can serve many exact selectors, but every generated Site/Arm key records the actual incoming selector.

## Negative-model separation

The P3 model intentionally has two connected representations:

1. nominal route/result types used by the finite dispatch checker;
2. finite denotational result regions used to expose `F(join Ri)` versus `join F(Ri)`.

The canonical negative fixture connects them by requiring the nominal mapped route to be admitted before the denotational witness is considered.

## Required controls

A promoted P3 model record must cover broad Site versus narrow Arm, result refinement, unique Rekey, incomplete mapping rejection, mapped-route monotonicity rejection, the admitted canonical negative witness, a join-preserving control, Proceed reselection, Proceed argument bounds, stack chaining, fixed G, exact rest selectors, final bypass, and final mapped-route identity.

## Nonclaims

Model evidence alone does not establish compiler key generation, VM selection, escaping-capability GC safety, zero-allocation virtualization, reflection opacity, production finality enforcement, generic inference, or inline-cache correctness. Those belong to the implementation correspondence and runtime trace layers.
