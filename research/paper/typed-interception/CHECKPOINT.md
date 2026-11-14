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
- `TypedInterceptionFiniteBridge.v`;
- `TypedInterceptionFiniteMachineBridge.v`;
- `TypedInterceptionFiniteExtensions.v`;
- Site/Arm refinement derived from the shared finite selector for the concrete instantiation;
- functional armwise result mapping and structural Rekey shape;
- Proceed target-result refinement through Arm to Site;
- two-layer stack result refinement;
- concrete `BoxMixed` counterexample;
- join-preserving control;
- fixed-surface handler/Proceed/final-bypass small-step relation;
- local preservation theorem source;
- local progress theorem source;
- concrete checked-Site -> actual `resolve_call` selected Arm construction;
- declared least/admitting Arm provenance;
- concrete Proceed argument refinement from leastness and result refinement from checked route covariance;
- finite mapped caller-result alternatives with downward-closed acceptance;
- concrete same-surface stack key equality/result chain;
- finite exact-selector rest and fixed-G extension lemmas;
- entry-target finality keyed by selected target identity.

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

`MapArguments` remains outside the first theorem because transformed caller Site and source target Arm inhabit different surfaces. The concrete finite bridge to `FiniteDispatchCore` is now authored, including P1/P3 evidence derivation and a finite-alternative TI-P2 caller contract. Still open are proof-assistant certification, the production representation theorem connecting those finite alternatives to Telos's concrete transformed Result type, compiler/VM CallKey construction, full nested stack unwind/transformed-stack composition, reflection/authority closure, P1-backed live-world Proceed, and performance evidence.

## Next sequence after this checkpoint

1. Statically review the new finite bridge for proof-source coherence and remove any remaining duplicated abstract assumption that can be derived from `FiniteDispatchCore`.
2. Connect finite mapped caller acceptance to Telos's actual transformed static Result representation; do not collapse it back to `F(Site.Result)`.
3. Extend stack composition from entry handoff to nested return/unwind and then to transformed stacks.
4. Specify exact compiler IR and VM trace points that produce Site, source Arm, entry target Arm, Rekey Arm, caller contract, and Proceed target evidence.
5. Author production Telos probe programs once those implementation points stabilize.
6. Add reflection/authority attack probes and allocation/materialization instrumentation requirements.
7. Compose escaped/live Proceed with the certified P1 behavior-world theorem only after that dependency is available.
8. When execution is allowed, run model controls first, then the complete proof dependency slice, mutation controls, and production trace adapters.
