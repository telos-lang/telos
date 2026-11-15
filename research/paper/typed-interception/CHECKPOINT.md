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
- `TypedInterceptionFiniteStack.v`;
- `TypedInterceptionTransformedStack.v`;
- `TypedInterceptionLiveProceed.v`;
- `TypedInterceptionAuthority.v`;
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
- arbitrary-depth ordinary same-surface unwind proofs showing the returned result remains below every enclosing Arm and Site;
- arbitrary-depth staged transformed-stack return proofs with one result per frame, every child result crossing the immediate parent source-Arm boundary, and every frame result accepted by its own mapped caller; adjacent transformed results are not equated;
- escaped-Proceed composition source mapping the retained P3 Arm contract into a live P1 `CallCert`, requiring the certificate's exact-call domain to equal the complete Arm-derived finite Proceed domain and its runtime-key domain to be the exact encoding of that structural domain, preserving it through accepted publication, and bounding later-world target results by the retained source Arm;
- scoped TI-P11 authority provenance source proving that reflection-only transitions preserve capability possession and that every capability in a mixed trace has initial-possession or VM-mint provenance.

### Proxy synthesis production correspondence

A new source audit now separates latent proxy/interception infrastructure from executable proxy synthesis. Production has `MethodKind::ProxyStub`, `InterceptionRequest`, exact selector/fixed-G/creator-authority fields, and the downstream capture/delivery VM. However, `Proxy.of` and `Proxy.transforming` in Universe still return `target`, no generated `ProxyStub` construction/install path was located in the audited compiler/module sources, and no selected-stub dispatch diversion forming `InterceptionRequest` was located. TI-P5/TI-P9 production correspondence is therefore blocked on synthesis/wiring rather than on the downstream VM request shape.

Transforming synthesis has an additional dual-contract requirement: handler `Site` remains source-indexed (`Site |= Call<S>`), while the external proxy caller uses the mapped surface/result constructed by the checker. Current `InterceptionRequest` carries one `surface` plus one initiating caller `site_contract`, so it does not explicitly represent a source handler Site contract separately from the mapped external caller contract. The current `Invocation.message -> Message<Site::Arguments, Site::Result>` API exposes the same design seam for result-changing transformers. The lowest-risk first implementation keeps `Site`/message source-indexed and stores transformed external caller metadata separately. See `production-proxy-synthesis-correspondence.md` and `probes/analysis/interception_proxy_synthesis_audit.py`.

### Production source correspondence

A source audit of `next@149746fcfcd04278359c9e54da0237af12823e4e` now maps the paper's Site/Arm/Proceed concepts to concrete runtime structures. `RuntimeCallKey` is a runtime-only overlay node carrying surface, exact selector, fixed generics, pack, result, and intercepted status. `InterceptionCall` retains the selected method identity, instantiated argument/result types, Site/Arm keys, closed caller Message contract, target and authority state. `capture_intercepted_call` derives Site from the closed caller Message contract, derives Arm from the actual selected route arm, and checks selected result <: caller result before capability construction. `resume_interception` performs a fresh target selection under captured fixed G and checks the returned value against the retained source Arm result.

The audit also records three important limits: (1) current Arm construction stores the selected-arm Pack in `RuntimeCallKeyPack::Caller` even though the overlay enum documents `Lanes` for Arm keys; (2) canonical `Rekey` identity, strict `ground_result_rekey_witness` recipe grounding, and the crate-private low-level result-only Rekey call-key constructor now exist. The remaining gap is transport/integration: no compiler-certified proxy/Transformer metadata path supplies the mapped-result recipe/stable Arm parameter/target surface to that helper or uses the resulting key for exact mapped-handler delivery; (3) `capture_intercepted_call` unconditionally heap-allocates Invocation, so TI-E1 is an implementation gap today. `runtime-rekey-correspondence.md` now narrows the minimal result-only production reducer further: semantic `MapResults` already applies/beta-reduces the transform, so the compiler should preserve result-map provenance plus a **pre-lowered mapped-result runtime recipe** parameterized by the source `Arm`. The VM binds that parameter to the actual ground source `RuntimeCallKey`, grounds the recipe with existing runtime type instantiation, and constructs the target key without needing a general runtime TypeLambda evaluator or reconstructed semantic surface row. `probes/analysis/interception_rekey_evaluation_audit.py` guards that seam; the finite Rekey model continues to reject row-order/shape guessing. `rekey-metadata-placement.md` and `probes/analysis/interception_rekey_metadata_audit.py` now locate the durable ownership seam: the witness belongs to proxy/transform construction, not `RouteArmLoweringSpec`; mapped-result transport can reuse `RuntimeTypeRecipe` and exact trait-invocation projections, but production has no executable/portable proxy-construction semantic-pool entry, no immutable `ProxyStub` descriptor link, and no `InterceptionRequest` transform witness. Artifact support therefore requires an explicit semantic-pool schema migration and recipe-ID remapping; no world-local `ObjRef`/`ClassId`/RuntimeCallKey may be serialized. `transformer-witness-correspondence.md` and `probes/analysis/interception_handler_witness_audit.py` now narrow handler delivery further: Telos already has `ExecutableTraitInvocationSpec`, exact selected callable identity, current-world realization, and full conformance-slot materialization. `RuntimeTypeEnvironment::with_binding_checked` and `materialize_trait_environment_with_ground_bindings_in_world` now land the conflict-safe direct-binding path inside exact trait invocation materialization; compiler recipe bindings, conformance slots, selected callable identity and current-world realization remain intact. `ground_result_rekey_witness` uses the same merge primitive while adding Arm. `project_interception_handler_ground_bindings` now lands compiler-side stable Site/Arm role projection from canonical handler identity and validated witness generic correspondence. The remaining interception adaptation is **transport** of those projected roles plus the exact handler invocation spec to the proxy/stub, followed by replacement of ordinary `around(_)` lookup with the exact materializer/selected witness activation. No runtime role inference is needed or permitted. See also `production-correspondence-149746fc.md`, `probes/model/interception_production_bridge.py`, and `probes/model/interception_runtime_rekey.py`.

A separate TI-P10 source audit now identifies a production finality transport gap. Semantic `SurfaceRouteArm` records `is_final`, but `RouteArmLoweringSpec` does not project it into executable route metadata, the selected runtime `MethodObject`/route-arm metadata has no finality bit, and `capture_intercepted_call`/`deliver_interception` have no entry-target final-bypass gate. The v2 final-bypass oracle therefore remains a target contract rather than current VM evidence. See `production-finality-correspondence.md` and `probes/analysis/interception_finality_audit.py`.

For TI-P8, production already provides durable GC-owned escaped `Proceed` state, immutable generation-stamped `DispatchWorld` snapshots with lease-retained history, and fresh target selection through a newly captured current world on each `resume_interception`. What production does **not** yet provide is the P1 live-dependency publication authority: `publish_dispatch_class` publishes a new immutable world without validating active call-contract dependencies, and escaped Proceed capabilities do not register their retained Arm contract for publication validation/lifetime tracking. The finite/formal live-Proceed composition is therefore authored, but production later-world safety remains blocked specifically on dependency registration, compatibility validation, and safe dependency reclamation.

### Reflection/authority source correspondence

The TI-P11 source-audit slice now includes `reflection-authority-correspondence.md`, `probes/analysis/interception_authority_audit.py`, and mutation controls. Current source exposes no Invocation target/raw-call projection; Invocation and Proceed have no source initializer; canonical dispatch capabilities are sealed against explicit source `impl`, including `Call` and `Intercepted`; `InterceptionCall` is a host-public Rust type but its sensitive fields remain `pub(crate)`; `Object.rawAttributes` remains internal; audited generic reflection has no `Object::Interception` raw-state branch; canonical TypeDescriptor materialization rejects runtime CallKey. Production test source now rejects forged `Call`/`Intercepted` impls and attacks real VM-created Invocation/Proceed capabilities through guessed raw selectors, fail-closed exact-type/CallKey reflection, ordinary class-side `call()` construction attempts, and forced-GC identity/opacity checks. Those tests are authored but unrun, so TI-P11 remains unpromoted. Under the current implementation there is no interception-specific public descriptor/cache payload for TI-AUTH-07; any future public CallKey descriptor/cache is a mandatory re-certification point.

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
- nested logical `parent_proceed_id` identity and uniqueness;
- runtime continuation-token equality across parent `proceed_select`, nested child entry, and matching parent resume `target_return`; the token is `(fiber_seq, frame_index, generation, ordinal)` and is intentionally not supplied by the manifest;
- child lifecycle nesting between parent `proceed_select` and matching parent resume `target_return`;
- child completion dynamic result equality with the result used to resume the parent;
- transformed child caller-result bounds refining the parent retained source Arm;
- entry-target Arm correspondence for finality classification;
- final bypass with no handler/Proceed lifecycle and one direct target return;
- handler-result-to-caller-contract checking;
- explicit rejection of typed-path erasure/cast/forgery events.

## Deliberately unresolved

`MapArguments` remains outside the first theorem because transformed caller Site and source target Arm inhabit different surfaces. The concrete finite bridge to `FiniteDispatchCore` is authored, including P1/P3 evidence derivation, finite-alternative TI-P2 caller semantics, safe/exact concrete Result representation contracts, arbitrary-depth ordinary same-surface unwind, and staged result-only transformed-stack composition. Still open are proof-assistant certification, a dedicated proxy-construction semantic product carrying result-map provenance plus the pre-lowered mapped-result recipe and exact Transformer witness through executable/portable artifact metadata, transport of the now-projected stable handler `Site`/`Arm` roles plus exact handler-witness transport/activation (the conflict-safe exact materializer support itself is now landed), transport of compiler-certified Rekey metadata into the landed runtime grounding/construction path, executable transformed proxy synthesis/handler delivery, certification of the now-located concrete transformed caller Result construction against the safe/exact representation contract, executable transport of selected target-arm finality plus pre-handler bypass, proof-assistant certification of the now-authored arbitrary-depth transformed staged relation, **actual production continuation-token instrumentation/VM correspondence** for the now-authored nested-unwind trace contract; the VM has generation-stamped `FrameToken` and synchronous target-drive windows but no per-Proceed disambiguator/child propagation yet, executable reflection/authority closure, certification of the authored P1/P3 live-Proceed composition plus production dependency lifetime/publication support, and allocation optimization/performance evidence. Ordinary Site/Arm/Proceed source construction is now mapped to concrete VM structures but remains unexecuted as research evidence.

## Next sequence after this checkpoint

1. Statically review/certify the complete P3 formal dependency slice when execution is permitted; do not weaken statements to obtain a green proof gate.
2. Continue the result-only `Rekey<Arm,T>` transport/integration now that canonical Rekey identity, strict source-Arm recipe grounding, and the low-level ground key constructor have landed, as described in `runtime-rekey-correspondence.md`, `rekey-metadata-placement.md`, and `transformer-witness-correspondence.md`: create a dedicated proxy-construction semantic product; preserve compiler mapping provenance, the abstract source-Arm parameter, a pre-lowered mapped-result `RuntimeTypeRecipe`, and the exact Transformer invocation witness; project stable late-binding parameter identities for handler `Site`/`Arm`; project everything into executable and portable semantic pools with schema migration and recipe-ID remapping; give generated stubs immutable access to that descriptor; merge the actual ground Site/Arm RuntimeCallKeys into the exact trait invocation environment with conflict rejection; activate the compiler-selected trait witness rather than rediscovering `around(_)`; independently construct Rekey; and remove mapped-handler fallback to source `Arm.Result`. Do not attach Rekey to ordinary route-arm lowering, infer handler generic roles by arity/name, serialize world-local runtime handles, drop conformance slots, or add a general runtime type-lambda evaluator merely for P3. The transformed static caller Result is already located as the mapped selected-arm result or canonical union of mapped least-covering results; certify that construction against the **safe/exact representation** contract rather than searching for a different representation.
3. Certify the now-authored arbitrary-depth staged transformed-stack source. Preserve the per-frame result vector and immediate source-Arm resume boundaries; do not collapse them into one propagated result or a blanket `F(G(R))` law.
4. Before instrumenting final bypass, carry `SurfaceRouteArm.is_final` through executable route lowering onto the actual selected target Arm and branch before Invocation/handler entry. For nested return/resume evidence, reuse generation-stamped `FrameToken` but add a per-Proceed ordinal/sequence and an active target-drive correlation stack so child capture receives the actual parent continuation token. Then instrument `capture_intercepted_call`, handler `around` resolution, `resume_interception`, final-bypass selection, and nested child return/resume. Emit Site/Arm runtime key identities before pretty-printing, and do not fabricate Rekey evidence until the runtime can reduce it concretely.
5. Author production Telos probe programs once those implementation points stabilize.
6. Execute the now-expanded TI-AUTH production attack suite: compiler-derived conformance forgery (TI-AUTH-03), VM-only capability construction via class-side `call()` attacks (TI-AUTH-01/02), guessed raw selectors (TI-AUTH-06), fail-closed CallKey descriptor materialization (TI-AUTH-05), and forced-GC identity opacity (TI-AUTH-08). TI-AUTH-04 is covered structurally plus by the direct runtime surface attack. Treat TI-AUTH-07 as a future reopening gate unless a public CallKey/reflection cache is introduced; if it is, add viewer-crossing cache tests and prove there is no capability-strengthening inverse. Review any future public CallKey descriptor for that inverse. Separately, treat zero-allocation interception as an optimization task: the audited VM currently allocates Invocation unconditionally, while Message remains lazy.
7. Certify `TypedInterceptionLiveProceed.v` only after its exact P1 publication dependency is certified; in production, add a lifetime-correct escaped-capability dependency registration that remains authoritative until the last callable Proceed is unreachable.
8. When execution is allowed, run model controls first, then the complete proof dependency slice, mutation controls, and production trace adapters.
