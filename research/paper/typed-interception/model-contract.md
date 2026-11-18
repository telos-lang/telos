# Finite reference-model contract

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


## Purpose

The Python model is a falsification and correspondence tool. It is not Telos and it is not authoritative merely because a control eventually passes.

P3 extends the existing finite dispatch model rather than defining a second selector.

## Shared authority

The shared kernel continues to own subtype relations, exact runtime domains, route arms, argument admission, unique-least selection, route-result monotonicity, finite call domains, and static result bounds.

`interception.py` imports these operations and must not copy or weaken them. `interception_machine.py` is an operational layer over those same operations; it must delegate both source invocation construction and every target selection to the shared selector.

## P3 objects

### SiteKey

The caller's static operation key: exact selector, fixed ground generic descriptor, static argument bounds, and static result bound.

### ArmKey

The actual declared runtime-selected arm: arm identity, same exact selector, same ground generic descriptor, declared argument bounds, and declared result.

### InvocationEvidence

A Site/Arm pair plus the exact runtime call that caused selection. Model construction succeeds only after the ordinary call certificate and shared selector succeed.

### ResultMappedRoute

Armwise result mapping retaining source arm identity. This is the finite correspondence counterpart of `Rekey<Arm,T>`. A mapped route is admitted only when its target results preserve route-result monotonicity.

### CallerResultRepresentation

Analyzes how one concrete caller Result type represents the finite armwise semantic result alternatives. `sound` means every semantic bound is below the concrete Result. `exact` additionally means the concrete Result's finite downward closure has no extra known types. Exactness is precision; soundness is the preservation gate. Neither changes the Arm-indexed handler bound.

### ProceedSelection

A fresh ordinary target selection under a retained Arm contract. The target-selected arm must retain selector/G, admit the replacement exact arguments, refine the retained Arm parameter pack, and return below the retained Arm result.

### Entry target selection and FinalityIndex

The fixed-surface machine performs an ordinary target selection at stub entry and records `entry_target_arm`. `FinalityIndex` classifies that exact target-selected arm, not the retained source/proxy Arm. The entry target may be strictly more specific. This does not duplicate P1 publication semantics; it is a fixed-surface classification input.

### RestClauseStub

Models finite synthesis: one symbolic stub can serve many exact selectors, but every generated Site/Arm key records the actual incoming selector.

## Negative-model separation

The P3 model intentionally has two connected representations:

1. nominal route/result types used by the finite dispatch checker;
2. finite denotational result regions used to expose `F(join Ri)` versus `join F(Ri)`.

The canonical negative fixture connects them by requiring the nominal mapped route to be admitted before the denotational witness is considered.

## Required controls

A promoted P3 model record must cover broad Site versus narrow source Arm, result refinement, unique Rekey, incomplete mapping rejection, mapped-route monotonicity rejection, the admitted canonical negative witness, a join-preserving control, safe-but-imprecise versus exact caller Result representation, entry target selection that may be narrower than the source Arm, target-based finality classification, fresh Proceed reselection, Proceed argument bounds, arbitrary-depth same-surface stack unwind, fixed G, exact rest selectors, final bypass/direct return, nonidentity mapped-final rejection at the caller boundary, and identity mapped-final acceptance.

## Nonclaims

Model evidence alone does not establish compiler key generation, VM selection, production finality lookup, escaping-capability GC safety, zero-allocation virtualization, reflection opacity, generic inference, or inline-cache correctness. The fixed-surface machine also does not prove live-world safety. Those belong to implementation correspondence, runtime trace evidence, P1 composition, and later certification.
