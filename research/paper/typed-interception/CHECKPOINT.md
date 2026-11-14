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

The model now also contains `interception_machine.py`, a fixed-surface small-step control machine with explicit Stub/Handler/Target/Done/Rejected states. It distinguishes ordinary handler bounds from rekeyed mapped-handler bounds, performs an ordinary entry-target selection for finality classification, models Proceed as a separate fresh target selection, resumes handlers with target result bounds, and bypasses handlers when the actual entry target Arm is final. The same file has an arbitrary-depth ordinary same-surface stack driver that suspends outer handlers across nested Proceed and unwinds inner completion results through every retained outer Arm. `interception_transformed_stack.py` now checks mapped stack boundaries statically, and `interception_transformed_stack_machine.py` adds a separate result-only operational stack driver. A child proxy's caller-visible result must refine the enclosing retained **source Arm** before resuming `Proceed`; only after resumption may the parent handler return through its own Rekeyed Arm bound. Authored controls therefore distinguish staged transformed composition from an unsupported blanket `F(G(R))` rule and reject both mapped-child widening and mapped-parent `ReturnLast` leakage.

### Formal source

Authored but unchecked:

- `TypedInterceptionSeed.v`;
- `TypedInterceptionNegative.v`;
- `TypedInterceptionRekey.v`;
- `TypedInterceptionMachine.v`;
- `TypedInterceptionFiniteBridge.v`;
- `TypedInterceptionFiniteMachineBridge.v`;
- `TypedInterceptionFiniteExtensions.v`;
- `TypedInterceptionResultRepresentation.v`;
- `TypedInterceptionFiniteStack.v`;\n- `TypedInterceptionTransformedStack.v`;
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
- entry-target finality keyed by selected target identity;
- safe versus exact concrete transformed caller Result representation contracts;
- arbitrary-depth ordinary same-surface unwind proofs showing the returned result remains below every enclosing Arm and Site;\n- staged transformed-stack boundary proofs separating child caller result -> parent source Arm from parent handler result -> parent mapped caller.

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
- stack-parent Site = outer Arm;\n- nested `parent_proceed_id` identity and uniqueness;\n- child lifecycle nesting between parent `proceed_select` and matching parent resume `target_return`;\n- child completion dynamic result equality with the result used to resume the parent;\n- transformed child caller-result bounds refining the parent retained source Arm;
- entry-target Arm correspondence for finality classification;
- final bypass with no handler/Proceed lifecycle and one direct target return;
- handler-result-to-caller-contract checking;
- explicit rejection of typed-path erasure/cast/forgery events.

## Deliberately unresolved

`MapArguments` remains outside the first theorem because transformed caller Site and source target Arm inhabit different surfaces. The concrete finite bridge to `FiniteDispatchCore` is authored, including P1/P3 evidence derivation, finite-alternative TI-P2 caller semantics, safe/exact concrete Result representation contracts, arbitrary-depth ordinary same-surface unwind, and staged result-only transformed-stack composition. Still open are proof-assistant certification, production evidence that Telos's actual transformed static Result satisfies at least the safe representation contract, an arbitrary-depth formal operational theorem for transformed stacks, **actual production instrumentation/VM correspondence** for the now-authored nested-unwind trace contract, compiler/VM CallKey construction, reflection/authority closure, P1-backed live-world Proceed, and performance evidence.

## Next sequence after this checkpoint

1. Statically review/certify the complete P3 formal dependency slice when execution is permitted; do not weaken statements to obtain a green proof gate.
2. Locate and specify the actual Telos compiler representation of transformed static caller Result, then prove/trace the **safe containment** contract; claim exactness only if the concrete representation has no extra known inhabitants.
3. Certify the staged transformed-stack source and extend the two-frame formal boundary result to arbitrary-depth operational correspondence. Preserve the source-Arm/HandlerBound distinction; do not replace it with a blanket `F(G(R))` law.
4. Specify exact compiler IR and VM trace points that produce Site, source Arm, entry target Arm, Rekey Arm, semantic caller bounds, concrete caller Result, Proceed target evidence, child invocation identity, and the child-return-to-parent-resume link required by `parent_proceed_id`.
5. Author production Telos probe programs once those implementation points stabilize.
6. Add reflection/authority attack probes and allocation/materialization instrumentation requirements.
7. Compose escaped/live Proceed with the certified P1 behavior-world theorem only after that dependency is available.
8. When execution is allowed, run model controls first, then the complete proof dependency slice, mutation controls, and production trace adapters.
