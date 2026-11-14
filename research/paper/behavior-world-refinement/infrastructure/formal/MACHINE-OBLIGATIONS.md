# Operational proof-assistant continuation

**Status: CURRENT CONTINUATION UNCHECKED.** The historical five-file gate recorded in [FIRST-RESULTS.md](FIRST-RESULTS.md) does not certify the current continuation. The source through the post-audit operational work has **not** been parsed or compiled in this continuation: no proof assistant, test, syntax checker, or probe was run. Several former `...Obligation` targets now have authored theorem scripts, but they remain source claims until a fresh Coq 8.20.1 gate accepts them.

## What the extension adds

The [seed](../../../probes/formal/BehaviorWorldSeed.v) checks a finite table of already-resolved targets. The [machine outline](../../../probes/formal/MixedWorldMachineOutline.v) adds a first-order A-normal expression language, pure operand evaluation, certificate-indexed expression typing, checked-body specifications, immutable captured-send leases, continuations, body invocation, and atomic publication with new-code dependencies included.

One body may execute a send, survive publication, and execute another send. Each `S_Capture` reads the current world; `S_Invoke` reads only the retained lease. Publication preserves current control and continuation, so it does not retarget an existing captured send. Bodies have no inherited world parameter. Their later sends are live.

`S_ReturnToCaller` intentionally does not check or assume that the returned value satisfies the promised bound. That fact must follow from body typing, linkage, and the caller certificate. Adding it as an unproved premise would make the safety argument circular. A future runtime boundary check is a separate language rule, not a substitute for proving the typed-core theorem.

## Interfaces still to implement

1. **Finite types and domain generation.** `FiniteDispatchCore.v` provides finite type identities, runtime exact types, an explicit reflexive/transitive subtype closure, runtime-subtype filtering, and cartesian exact-domain generation. The machine no longer trusts certificate key lists as authority: each `CallCert` retains a structural `cert_exact_domain`, and `check_body` requires that domain to equal `generate_call_domain ...` and `cert_finite_domain` to equal its encoded projection. Production reflection/canonical-parent correspondence remains outside this bounded model.
2. **Effective route formation and selection.** `FiniteDispatchCore.v` now provides unconditional arm admission, componentwise specificity, unique-least selection, result monotonicity, exact route-key uniqueness, same-arity checks, and finite ambiguity rejection. Still missing are receiver-first effective-route composition, guards/conditional evidence, generic-sensitive applicability, and a proof that projection into `BehaviorWorldSeed.world_routes` preserves the selected binding. A unique resolved row is not itself that proof.
3. **Semantic projection.** `SemanticProjection.v` projects exact semantic calls into resolved seed rows with explicit binding metadata and duplicate-key rejection. The current correspondence path does **not** require global `encode_exact_call` injectivity: structural exact calls remain in certificates, while encoded keys are only the runtime lookup projection. The strengthened projected checker now preserves exact receiver provenance, selected-arm argument admission, and result covariance pointwise and across certificates. Production encoding correspondence and a global encoder theorem remain optional/out-of-scope for this finite safety result.
4. **Body checker.** `check_body` now also verifies that every `CallDependency` carries exactly `map encode_exact_call (generate_call_domain ...)` for its declared receiver/argument bounds, selector, and generic identity. `BodyTyped` retains that producer invariant. Authored source proofs now include exact certificate equality, expression-inference soundness, body-checker soundness, generated-domain completeness for captured values, and existential encoded-domain soundness without assuming global encoder injectivity.
5. **Link checker.** `code_world_linkb` validates retained bodies, body/code identity uniqueness, compatible binding-ID reuse, exact body/digest/inline metadata, input-domain inclusion, and body-return covariance. `world_link_checker_sound` is now authored. Declarative `BindingLinked` uses retained membership plus stable identity/metadata rather than procedural lookup order, which makes historical linkage monotone under safe body extension.
6. **Operational exact-tag typing.** Exact runtime tags, operand/environment evaluation, exact-call reconstruction, structural/encoded domain membership, and resolved-target admission are now connected in source. `CallSatisfied` quantifies the structural exact domain and proves that resolving `encode_exact_call call` yields a target whose receiver provenance is exact, whose argument domain admits the call, and whose result is below the certificate result. `lease_certified_target_admission` and `invoke_step_preservation` use that evidence without adding a premise to `S_Invoke` and without assuming global encoding injectivity.
7. **Configuration typing, preservation, progress, and safety.** Publication retention and `publication_step_preservation` are authored. `program_step_preservation`, combined `preservation`, `program_progress`, and finite-prefix `mixed_world_safety` are now also authored source theorems. The bounded machine therefore has no intentional theorem hole left in this lane; the remaining work is proof-assistant execution/repair and assumption audit.

## Configuration typing authored; proof obligations next

The machine now contains concrete `ContinuationTyped`, `ControlTyped`, and `TypedConfiguration` judgments.

- `ContinuationTyped g bodies stack hole final` types the continuation as a function from a value below `hole` to the final result bound. `KT_Empty` closes by subtyping; `KT_ResumeLet` restores the saved owner/environment and types the continuation expression under the hole prepended to the saved environment; `KT_ReturnBound` checks the callee result below the caller-promised bound.
- `CT_Evaluate` requires a retained owner body, a typed environment, expression typing under that body's dependencies, and a compatible continuation.
- `CT_Returned` requires the returned exact value to inhabit the continuation hole.
- `CT_Captured` retains finite-type-environment equality, **historical world validity**, `LeaseCertified`, typed captured operands, historical `WorldLinked`, and a continuation expecting the certificate result.
- `TypedConfiguration` combines current-world validity, registry/code agreement, current-world dependency satisfaction, current-world code/body linkage, and typed control.

Historical worlds do **not** need to satisfy dependencies loaded after capture. They do need to remain valid and linked to the immutable selected bodies used by the captured send. The current world separately satisfies every still-retained body's dependencies, which is what permits old bodies to make later live sends in newer worlds.

The source now names three specific publication obligations rather than burying this issue inside general preservation:

- `PublicationBodyExtensionObligation`: accepted publication retains every old body;
- `CapturedHistoricalLinkRetentionObligation`: adding code/publishing a candidate preserves linkage for a captured historical world;
- `CapturedTypingPublicationObligation`: a captured control state remains typed after publication.

All three publication targets above now have authored theorem scripts, and the source additionally derives candidate world linkage, registry/code agreement, current-world dependency satisfaction, control-typing transport, and full `PublicationStepPreservationObligation`. None of these new scripts has been executed in the current continuation. The no-reclamation policy remains deliberately conservative; unload/GC still requires a later reachability theorem.

## Lemma order and actual proof work

1. **Fresh Coq gate.** Compile the current five-file chain with the recorded Coq 8.20.1 toolchain. Stop on the first failure and repair proof scripts only; do not weaken propositions or operational rules to satisfy the checker.
2. **Assumption audit.** Run `Print Assumptions` over the newly authored structural-domain, checker/linker, preservation, progress, and safety declarations. The intended bounded result must not depend on `Admitted`, custom axioms, or an injected invocation oracle.
3. **Closed examples.** Re-run the positive/negative `FirstResults.v` corpus because strengthening `CallCert` and `call_cert_okb` changes the executable resolved checker from key/result-only validation to structural input-admission + result validation.
4. **Documentation certification.** Only after the current revision checks should the status documents promote `invoke_step_preservation`, `program_step_preservation`, `preservation`, `program_progress`, or `mixed_world_safety` from authored source to machine-checked results.
5. **Production correspondence.** Compiler/runtime correspondence, concurrency/linearizability, reclamation, source-to-ANF simulation, guards/generics beyond the bounded model, and implementation synchronization remain separate later programs.

**Progress theorem now authored, still unchecked:** `program_progress` performs canonical-form reasoning over `ControlTyped`. Typed operand reads are shown to produce values; `Returned` is either terminal or consumes one continuation frame; and `Captured` obtains a resolvable retained target/body from `LeaseCertified` plus historical `WorldLinked`. The theorem quantifies only over `ProgramStep`, so publication cannot hide a stuck computation.

## Cases missing from the core outline

The outline has no native calls, exceptions, mutable store, closures, frozen invocation syntax, direct-call syntax, proxy transformations, or user effects. They are staged proof extensions, not silently covered. A-normal-form source lowering must preserve receiver/argument evaluation order and the post-operand capture boundary. Value tags stand in for values; actual reification is a separate runtime correspondence theorem.

Extend one feature at a time: exact direct binding; frozen method invocation with live nested sends; effectful source operand evaluation; store typing; explicit language errors; proxies/continuations; then reclamation and implementation concurrency. Each extension must list new observations, roots, certificates, transition cases, and additional theorem assumptions.

The outline's atomic publication is not a compare-and-swap implementation proof. P10's bounded history checker covers complete concrete histories against an abstract object. A full implementation theorem still needs a simulation/linearizability argument for the actual synchronization and memory model.

## Future checking and stopping conditions

After execution is separately authorized, use the historical probe toolchain recorded in [FIRST-RESULTS.md](FIRST-RESULTS.md): Coq **8.20.1** on the `telos-coq` switch unless the environment has intentionally changed. Run the full dependency order `FiniteDispatchCore.v`, `BehaviorWorldSeed.v`, `SemanticProjection.v`, `MixedWorldMachineOutline.v`, then `FirstResults.v`. No command from that gate was run while authoring the current continuation.

Run the axiom audit in P07 on the actual proved declarations. Never replace an open theorem by `Admitted`, insert a desired safety property into certificate constructors, or define `TypedConfiguration` to make preservation vacuous. Check that concrete positive and negative programs inhabit the intended typing/execution judgments. A proof that accepts no programs proves little.

Stop and reconsider the model if preserving a live send requires freezing all nested sends, if body dependencies must disappear to admit the motivating update, or if the checker requires an unproved oracle for its own conclusion. Those outcomes contradict the paper's intended claim and require an explicit model amendment.


### Fixed-universe publication gate

The resolved-row runtime state now stores the finite type environment inside each world and publication checks `finite_types_eqb current candidate` before validating the candidate registry. This matches the current theorem's fixed nominal universe. Before using that gate in preservation, prove `FiniteTypesEqbExact`; otherwise the Boolean gate is only an executable intention, not a checked statement that the subtype universe is unchanged.


### Executable body/link checker status

The checker interfaces are no longer abstract `Variable` declarations. `check_body` and `code_world_linkb` are executable definitions in the machine outline, but **no proof assistant has checked their syntax or soundness**.

A resolved `Binding` now carries `binding_receiver_bound` and `binding_argument_bounds`. These fields are projected from the exact semantic call and selected arm, respectively. The linker requires:

```text
binding receiver bound <: body receiver bound
binding argument bounds <: body argument bounds
body return bound <: binding declared result
```

The same binding identity may occur in multiple resolved rows, but its body identity/digests, argument-domain vector, and result type must agree. Receiver exact bounds are allowed to differ between rows because one executable binding may be reached for more than one exact receiver specialization.


## Concrete configuration judgment (source-only increment)

The machine now fixes the typing predicate in `PreservationObligation`, `ProgramProgressObligation`, and `MixedWorldSafetyObligation` to `TypedConfiguration`, rather than accepting an arbitrary predicate that could be instantiated with `False`. `ContinuationTyped` is indexed by input-hole and final-result bounds. `ControlTyped` separately covers evaluating expressions, returned values, and captured leases. A captured lease carries `LeaseCertified`, typed captured operands, equality of its historical finite type environment, and `WorldLinked` for the historical target against the retained bodies.

**Current boundary:** the exact-call-to-row provenance problem is now represented explicitly rather than inferred from key identity. `CallCert` retains `cert_exact_domain`; `call_cert_okb` resolves each encoded structural call and checks exact receiver provenance, argument admission, and result covariance. `invoke_step_preservation` consumes those checked facts together with historical `WorldLinked`. No global encoder injectivity theorem and no extra `S_Invoke` safety premise is used. The remaining uncertainty is proof-script/kernel acceptance because this continuation has not been parsed by Coq/Rocq.


## Per-transition preservation scaffold

The machine source now names the preservation proof surface explicitly rather than leaving only a monolithic `PreservationObligation`.

Reusable semantic targets:

- `ValueTypingTransitiveObligation`
- `EvalOperandSoundObligation`
- `EvalOperandsSoundObligation`
- `CurrentCallDependencySatisfiedObligation`

Program-step targets:

- `ReturnStepPreservationObligation`
- `LetStepPreservationObligation`
- `ResumeLetStepPreservationObligation`
- `CaptureStepPreservationObligation`
- `InvokeStepPreservationObligation`
- `ReturnToCallerStepPreservationObligation`
- `ProgramStepPreservationObligation`

Publication/combined targets:

- `PublicationStepPreservationObligation`
- `PreservationDecompositionObligation`

The intended proof dependency is:

```text
finite subtype transitivity/reflection
        ↓
value/operand/environment evaluation
        ↓
Return / Let / ResumeLet
        ↓
current Call dependency satisfaction + generated-domain membership
        ↓
Capture
        ↓
historical WorldLinked + binding/body admission
        ↓
Invoke / ReturnToCaller
        ↓
program-step preservation

body extension + historical-link retention + registry union
        ↓
publication-step preservation
        ↓
combined Step preservation
```

`S_Capture` must derive `LeaseCertified` from the current registry and generated certificate domain. `S_Invoke` must derive body admission/result composition from historical `WorldLinked`; neither transition may gain safety premises that are absent from the operational rule.


## Foundational proofs authored in the first-results slice

The following additional machine results now have concrete proof scripts in source:

- certificate-domain exactness checking for every call dependency;
- `encoding_domain_complete` and non-injective `encoding_domain_sound`;
- `world_link_checker_sound`;
- `publication_body_extension`;
- `captured_historical_link_retention`;
- `captured_typing_publication`;
- publication world-link, registry-agreement, current-invariant, and control-typing lemmas;
- `return_step_preservation`, `let_step_preservation`, `resume_let_step_preservation`;
- `capture_step_preservation`;
- `return_to_caller_step_preservation`;
- `publication_step_preservation`;
- `invoke_step_preservation`;
- unconditional `program_step_preservation`, combined `preservation`, and `preservation_decomposition`;
- operand/operand-list evaluation completeness and retained invocation existence;
- `program_progress` over `ProgramStep`;
- unconditional finite-prefix `mixed_world_safety`.

They are all **unverified in the current continuation** until the proof assistant checks them.

Proof authoring also exposed and corrected one statement defect: historical-link retention across publication requires equality between the current finite type environment and the captured lease world's finite type environment. That premise is already present in `CT_Captured`; it is now explicit in `CapturedHistoricalLinkRetentionObligation`. Without it, newly added bodies could be typed under the candidate/current universe but not under an unrelated historical universe, so the prior obligation was unjustifiably strong.
