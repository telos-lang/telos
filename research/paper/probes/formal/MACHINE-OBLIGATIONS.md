# Operational proof-assistant continuation

**Status: CURRENT CONTINUATION UNCHECKED.** The historical five-file gate recorded in [FIRST-RESULTS.md](FIRST-RESULTS.md) does not certify the current continuation. The source through the post-audit operational work has **not** been parsed or compiled in this continuation: no proof assistant, test, syntax checker, or probe was run. Several former `...Obligation` targets now have authored theorem scripts, but they remain source claims until a fresh Coq 8.20.1 gate accepts them.

## What the extension adds

The [seed](BehaviorWorldSeed.v) checks a finite table of already-resolved targets. The [machine outline](MixedWorldMachineOutline.v) adds a first-order A-normal expression language, pure operand evaluation, certificate-indexed expression typing, checked-body specifications, immutable captured-send leases, continuations, body invocation, and atomic publication with new-code dependencies included.

One body may execute a send, survive publication, and execute another send. Each `S_Capture` reads the current world; `S_Invoke` reads only the retained lease. Publication preserves current control and continuation, so it does not retarget an existing captured send. Bodies have no inherited world parameter. Their later sends are live.

`S_ReturnToCaller` intentionally does not check or assume that the returned value satisfies the promised bound. That fact must follow from body typing, linkage, and the caller certificate. Adding it as an unproved premise would make the safety argument circular. A future runtime boundary check is a separate language rule, not a substitute for proving the typed-core theorem.

## Interfaces still to implement

1. **Finite types and domain generation.** The first executable layer is authored in `FiniteDispatchCore.v`: finite type identities, runtime exact types, an explicit finite subtype closure, runtime-subtype filtering, and cartesian exact-domain generation. It remains unchecked and still needs reflection theorems: relation validity, membership iff bounds, duplicate treatment, and a bridge from Telos's canonical parent graph to the finite closure. `BehaviorWorldSeed.cert_finite_domain` must ultimately be generated/projected from this semantics rather than trusted from artifact input.
2. **Effective route formation and selection.** `FiniteDispatchCore.v` now provides unconditional arm admission, componentwise specificity, unique-least selection, result monotonicity, exact route-key uniqueness, same-arity checks, and finite ambiguity rejection. Still missing are receiver-first effective-route composition, guards/conditional evidence, generic-sensitive applicability, and a proof that projection into `BehaviorWorldSeed.world_routes` preserves the selected binding. A unique resolved row is not itself that proof.
3. **Semantic projection.** `SemanticProjection.v` authors a domain-relative projection from exact semantic calls to resolved seed rows. It requires an explicit binding metadata table for body/digest fields, rejects duplicate encoded keys, and defines route-resolution soundness/completeness targets. `BehaviorWorldSeed` now shares the same `subtypeb` result relation, so the old numeric-result-order blocker is gone. Still open: prove exact-call key injectivity, generated-domain exactness, projection soundness/completeness, and lift call correspondence through dependency/registry validation.
4. **Body checker.** `check_body` now also verifies that every `CallDependency` carries exactly `map encode_exact_call (generate_call_domain ...)` for its declared receiver/argument bounds, selector, and generic identity. `BodyTyped` retains that producer invariant. Authored source proofs now include exact certificate equality, expression-inference soundness, body-checker soundness, generated-domain completeness for captured values, and existential encoded-domain soundness without assuming global encoder injectivity.
5. **Link checker.** `code_world_linkb` validates retained bodies, body/code identity uniqueness, compatible binding-ID reuse, exact body/digest/inline metadata, input-domain inclusion, and body-return covariance. `world_link_checker_sound` is now authored. Declarative `BindingLinked` uses retained membership plus stable identity/metadata rather than procedural lookup order, which makes historical linkage monotone under safe body extension.
6. **Operational exact-tag typing.** Exact runtime tags, operand/environment evaluation, exact-call reconstruction, and encoded-domain membership at capture now have authored source lemmas. `capture_step_preservation` and `return_to_caller_step_preservation` are authored without adding safety premises to the transition rules. The remaining operational defect is **invocation admission/provenance**: a generic resolved `DispatchWorld` does not yet prove that the row found for an encoded lease key was projected from that lease's structural exact call, so the selected binding's receiver/argument bounds cannot yet be connected to the captured operands without an additional representation invariant.
7. **Configuration typing and publication.** `ContinuationTyped`, `ControlTyped`, and `TypedConfiguration` remain the concrete judgments. Body extension, historical `WorldLinked` retention, captured-control typing across publication, registry/code agreement, current-world dependency satisfaction, candidate world linkage, and `publication_step_preservation` now have authored proofs. All program-step preservation and finite-prefix mixed-world result safety are reduced by theorem to `InvokeStepPreservationObligation`.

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

1. **Fresh Coq gate.** Compile and assumption-audit the current source before treating any continuation theorem as evidence. No probe was run while authoring this continuation.
2. **Invocation provenance.** Close the representation gap between a lease's structural `ExactCall` and the resolved row selected by its encoded key. The proof must establish receiver/argument admission for the selected binding without assuming global `encode_exact_call` injectivity and without adding the desired admission fact as an oracle premise to `S_Invoke`.
3. **Invoke preservation.** Once provenance supplies binding input admission, use historical `WorldLinked` to start the retained body under its checked parameter environment and compose `body return <: binding result <: certificate result`.
4. **Program/combined preservation.** `program_step_preservation_from_invoke`, `preservation_from_invoke`, and `preservation_decomposition_from_invoke` are already authored; the invoke case is now the only missing program-step lane.
5. **Finite-prefix safety.** `mixed_world_safety_from_preservation` and `mixed_world_safety_from_invoke` are authored, so result safety closes once invocation preservation is proved and accepted by Coq.
6. **Program progress.** Prove a real `ProgramStep` or terminal state; publication may not witness progress. Progress still requires the invocation/provenance result and canonical-form/existence reasoning.
7. **Production correspondence.** Only after the finite machine closes should the paper claim compiler/runtime correspondence, concurrency/linearizability, reclamation safety, or broader route semantics.

**Progress relation repair now authored, still unchecked:** the outline separates `ProgramStep` from `PublicationStep` and defines combined `Step` only for interleaving/preservation. `ProgramProgressObligation` quantifies over `ProgramStep`, so an unrelated publication cannot witness progress for a stuck computation. This is source preparation only: until Rocq/Coq checks the file and the concrete typing relation is proved, it is not evidence that progress holds.

## Cases missing from the core outline

The outline has no native calls, exceptions, mutable store, closures, frozen invocation syntax, direct-call syntax, proxy transformations, or user effects. They are staged proof extensions, not silently covered. A-normal-form source lowering must preserve receiver/argument evaluation order and the post-operand capture boundary. Value tags stand in for values; actual reification is a separate runtime correspondence theorem.

Extend one feature at a time: exact direct binding; frozen method invocation with live nested sends; effectful source operand evaluation; store typing; explicit language errors; proxies/continuations; then reclamation and implementation concurrency. Each extension must list new observations, roots, certificates, transition cases, and additional theorem assumptions.

The outline's atomic publication is not a compare-and-swap implementation proof. P10's bounded history checker covers complete concrete histories against an abstract object. A full implementation theorem still needs a simulation/linearizability argument for the actual synchronization and memory model.

## Future checking and stopping conditions

After execution is separately authorized, choose and record one installed Coq/Rocq toolchain compatible with the standard-library imports. From this directory, the intended initial commands are `coqc BehaviorWorldSeed.v`, then `coqc MixedWorldMachineOutline.v`; these commands have **not** been run and no version is pinned yet. A parser success establishes syntax/type formation only, not the missing preservation result.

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

**Important remaining issue:** historical linkage retention is now authored and no longer the architectural blocker. The unresolved issue is exact-call-to-row provenance at invocation. `WorldLinked` can prove that a resolved binding links to a checked body, but a generic `DispatchWorld` still lacks enough structural evidence to prove that the binding found at `lease_key` admits the particular `lease_exact_call`. Solve that representation problem explicitly; do not hide it behind an `S_Invoke` premise. The current continuation has not been parsed by Coq/Rocq.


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
- conditional program/combined preservation from `InvokeStepPreservationObligation`;
- conditional finite-prefix `MixedWorldSafetyObligation` from preservation/invoke preservation.

They are all **unverified in the current continuation** until the proof assistant checks them.

Proof authoring also exposed and corrected one statement defect: historical-link retention across publication requires equality between the current finite type environment and the captured lease world's finite type environment. That premise is already present in `CT_Captured`; it is now explicit in `CapturedHistoricalLinkRetentionObligation`. Without it, newly added bodies could be typed under the candidate/current universe but not under an unrelated historical universe, so the prior obligation was unjustifiably strong.
