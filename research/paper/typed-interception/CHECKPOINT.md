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

The model now also contains `interception_machine.py`, a fixed-surface small-step control machine with explicit Stub/Handler/Target/Done/Rejected states. It distinguishes ordinary handler bounds from rekeyed mapped-handler bounds, performs an ordinary entry-target selection for finality classification, models Proceed as a separate fresh target selection, resumes handlers with target result bounds, and bypasses handlers when the actual entry target Arm is final. Authored controls cover identity forwarding, broad source Arm -> narrower target reselection, target-based finality classification, mapped return typing, illegal mapped ReturnLast, zero-Proceed handlers, final bypass, nonidentity mapped-final rejection at the caller boundary, identity mapped-final acceptance, and replacement-argument rejection.

### Formal source

Authored but unchecked:

- `TypedInterceptionSeed.v`;
- `TypedInterceptionNegative.v`;
- `TypedInterceptionRekey.v`;
- `TypedInterceptionMachine.v`;
- Site/Arm refinement;
- functional armwise result mapping and structural Rekey shape;
- Proceed target-result refinement through Arm to Site;
- two-layer stack result refinement;
- concrete `BoxMixed` counterexample;
- join-preserving control;
- fixed-surface handler/Proceed/final-bypass small-step relation;
- local preservation theorem source;
- local progress theorem source.

### Runtime correspondence source

Authored but unrun:

- `runtime/interception_trace_oracle.py`;
- v2 independent manifest/trace schema;
- Site/Arm/exact-call manifest checking;
- ordinary versus mapped handler-result contracts;
- independently expected Rekey Arm checking;
- generic and selector equality;
- exact argument admission;
- Arm result refinement;
- Proceed target refinement plus paired target-return evidence;
- stack-parent Site = outer Arm;
- entry-target Arm correspondence for finality classification;
- final bypass with no handler/Proceed lifecycle and one direct target return;
- handler-result-to-caller-contract checking;
- explicit rejection of typed-path erasure/cast/forgery events.

## Deliberately unresolved

`MapArguments` remains outside the first theorem because transformed caller Site and source target Arm inhabit different surfaces. The local fixed-surface preservation/progress source is now authored, but proof-assistant certification, connection to the shared finite selector definitions, compiler/VM CallKey construction, reflection/authority closure, P1-backed live-world Proceed, and performance evidence remain open.

## Next sequence after this checkpoint

1. Statically align `TypedInterceptionMachine.v` with the concrete `FiniteDispatchCore.v` key/selection types so TI-P1/TI-P3 premises become imported lemmas rather than parallel abstract records.
2. Mechanize mapped caller-result construction so the TI-P2 premise `RekeyArm.Result <: TransformedCaller.Result` is derived from the same finite surface definitions used by the negative theorem.
3. Add same-surface stack transitions to the small-step machine rather than retaining stack composition only as a structural lemma/model check.
4. Add generic/rest/finality extension lemmas over the operational machine.
5. Specify exact compiler IR and VM trace points that produce the v2 manifest/trace fields.
6. Author production Telos probe programs once those implementation points stabilize.
7. Add reflection/authority attack probes and allocation/materialization instrumentation requirements.
8. When execution is allowed, run model controls first, then proof gates, mutation controls, and production trace adapters.
