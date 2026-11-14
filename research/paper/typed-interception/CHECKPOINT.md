# Typed-interception research checkpoint

**Branch:** `next`

**Status:** substantial source groundwork authored. Under the current no-run instruction, none of the newly added P3 model, proof, runtime-oracle, or benchmark source is promoted as executed evidence.

## Authored groundwork

### Organization

- P1 paper artifacts isolated under `behavior-world-refinement/`.
- Shared finite dispatch/proof/runtime/evidence infrastructure retained under `probes/`.
- P3 paper artifacts isolated under `typed-interception/`.

### P3 finite model

Authored Site/Arm keys, machine-style invocation construction, result mapping, mapped-route monotonicity, source-arm Rekey correspondence, composition helpers, finite denotational join witnesses, an admitted canonical negative fixture, Proceed target reselection, replacement-argument checks, stack chains, final bypass, final-route transform preservation, symbolic-rest exact selectors, and fixed generic propagation.

### Formal source

Authored but unchecked:

- `TypedInterceptionSeed.v`;
- `TypedInterceptionNegative.v`;
- Site/Arm refinement;
- Proceed target-result refinement through Arm to Site;
- two-layer stack result refinement;
- concrete `BoxMixed` counterexample;
- join-preserving control.

### Runtime correspondence source

Authored but unrun:

- `runtime/interception_trace_oracle.py`;
- Site/Arm/exact-call manifest checking;
- generic and selector equality;
- exact argument admission;
- Arm result refinement;
- Proceed target refinement;
- stack-parent Site = outer Arm;
- final bypass;
- explicit rejection of typed-path erasure/cast/forgery events.

## Deliberately unresolved

`MapArguments` remains outside the first theorem because transformed caller Site and source target Arm inhabit different surfaces. Full operational preservation/progress, compiler/VM CallKey construction, reflection/authority closure, P1-backed live-world Proceed, and performance evidence also remain open.

## Next sequence after this checkpoint

1. Define a fixed-world small-step interception calculus.
2. Connect mapped-route correspondence to a unique Rekey theorem.
3. Add generated-stub entry/handler-return rules and preservation/progress.
4. Add Proceed and stack operational rules.
5. Add rest/generic/finality extension lemmas.
6. Specify production compiler/VM trace points and independent manifests.
7. Author Telos probe programs once the relevant implementation paths stabilize.
8. When execution is allowed, run model controls first, then proof gates, mutation controls, and production trace adapters.
