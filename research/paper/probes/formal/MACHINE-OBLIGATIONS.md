# Operational proof-assistant continuation

**Status: UNCHECKED OUTLINE.** `MixedWorldMachineOutline.v` has not been parsed, compiled, or proved by Coq/Rocq. Its named `...Obligation` definitions state research targets; they are not theorems. The authoring session ran no proof assistant, test, syntax checker, or probe.

## What the extension adds

The [seed](BehaviorWorldSeed.v) checks a finite table of already-resolved targets. The [machine outline](MixedWorldMachineOutline.v) adds a first-order A-normal expression language, pure operand evaluation, certificate-indexed expression typing, checked-body specifications, immutable captured-send leases, continuations, body invocation, and atomic publication with new-code dependencies included.

One body may execute a send, survive publication, and execute another send. Each `S_Capture` reads the current world; `S_Invoke` reads only the retained lease. Publication preserves current control and continuation, so it does not retarget an existing captured send. Bodies have no inherited world parameter. Their later sends are live.

`S_ReturnToCaller` intentionally does not check or assume that the returned value satisfies the promised bound. That fact must follow from body typing, linkage, and the caller certificate. Adding it as an unproved premise would make the safety argument circular. A future runtime boundary check is a separate language rule, not a substitute for proving the typed-core theorem.

## Interfaces still to implement

1. **Finite types and domain generation.** The first executable layer is authored in `FiniteDispatchCore.v`: finite type identities, runtime exact types, an explicit finite subtype closure, runtime-subtype filtering, and cartesian exact-domain generation. It remains unchecked and still needs reflection theorems: relation validity, membership iff bounds, duplicate treatment, and a bridge from Telos's canonical parent graph to the finite closure. `BehaviorWorldSeed.cert_finite_domain` must ultimately be generated/projected from this semantics rather than trusted from artifact input.
2. **Effective route formation and selection.** `FiniteDispatchCore.v` now provides unconditional arm admission, componentwise specificity, unique-least selection, result monotonicity, exact route-key uniqueness, same-arity checks, and finite ambiguity rejection. Still missing are receiver-first effective-route composition, guards/conditional evidence, generic-sensitive applicability, and a proof that projection into `BehaviorWorldSeed.world_routes` preserves the selected binding. A unique resolved row is not itself that proof.
3. **Semantic projection.** `SemanticProjection.v` authors a domain-relative projection from exact semantic calls to resolved seed rows. It requires an explicit binding metadata table for body/digest fields, rejects duplicate encoded keys, and defines route-resolution soundness/completeness targets. `BehaviorWorldSeed` now shares the same `subtypeb` result relation, so the old numeric-result-order blocker is gone. Still open: prove exact-call key injectivity, generated-domain exactness, projection soundness/completeness, and lift call correspondence through dependency/registry validation.
4. **Body checker.** The executable `check_body` is now authored. It structurally infers operand/expression types for the bounded ANF language, verifies exact `CallDependency` membership, checks receiver/argument admission, requires known declared bounds, and checks the inferred result below the body return bound. Open proofs: `CallCertEqbExact`, `ExprInferenceSound`, and `BodyCheckerSound`; completeness is optional unless later required.
5. **Link checker.** The executable `code_world_linkb` is now authored. Resolved bindings retain receiver/argument input-domain metadata. The checker validates all retained old+new bodies, unique body/code identities, compatible reuse of a binding identity, exact body/digest/inline metadata, input-domain inclusion into the body parameters, and body-return covariance into the selected binding result. `WorldLinkCheckerSound` remains open. Do not weaken the linker by using equal names or stable arm identity as evidence of equal executable bodies.
6. **Operational exact-tag typing.** `MixedWorldMachineOutline.v` now represents each runtime value as an exact `TypeId` plus opaque payload, types operands/environments with `subtypeb`, constructs `ExactCall` directly from captured runtime tags plus selector/generic identity, and uses `encode_exact_call` instead of an abstract runtime key encoder. `LeaseCertified` now binds the stored exact call to the captured receiver/arguments as well as to the encoded key and active certificate. Still open: prove operand/environment evaluation soundness, derive encoded-domain membership from projected certificate generation, and prove that invoke/linkage starts a body under parameter bounds compatible with the selected binding.
7. **Configuration typing.** Concrete `ContinuationTyped`, `ControlTyped`, and `TypedConfiguration` judgments are now authored. They cover owner-scoped expression typing, typed saved environments, `ResumeLet`/`ReturnBound` composition, certified captured leases, current-world registry satisfaction, and retained-world/body linkage. These are unchecked definitions, not preservation proofs. The next step is to establish admissible weakening/retention and prove operand evaluation, capture, invoke, and publication preservation.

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

These are definitions of proof targets, not proved theorems. The current no-reclamation policy is deliberately conservative; unload/GC must come later with a reachability theorem.

## Lemma order and actual proof work

1. `value/operand/environment soundness`: exact runtime tags inhabit their declared nominal bounds under `subtypeb`; typed local lookup and operand evaluation do not fail.
2. `generated_domain_exact` and `capture_domain_member`: connect captured exact value tags to `generate_call_domain`, `project_call_cert`, and encoded certificate membership. This should use `ExactCallEncodingInjective` rather than an abstract `encode_key` premise.
3. `resolve_least_correct` and `link_body_admission`: connect the selected target to the checked body's input/output types.
4. `call_cert_eqb_exact`, `expr_inference_sound`, `body_checker_sound`, and `world_link_checker_sound`: derive typing, identity, admission, and result-link properties from the authored executable checks, not caller-provided assertions.
5. `publication_registry_union`: accepted publication validates old and new dependencies together and extends immutable body identity without replacing old records.
6. `capture_typed`: preserve the original call proof inside a lease and prove the lease's `ExactCall` is exactly reconstructed from captured receiver/argument tags plus certificate selector/generic identity. This proof depends on current-world registry satisfaction and projected-domain completeness at capture.
7. `invoke_typed`: use the lease's world, obtain argument admission, start the retained selected body, and compose its return bound with the old caller's continuation.
8. `publication_preserves_control_typing`: preserve active old control and lease evidence while replacing only current-world obligations and adding code.
9. `program_step_preservation` and `publication_step_preservation`: prove each relation separately, including `S_ReturnToCaller` without assuming the desired bound; derive combined `step_preservation` for `Step`.
10. `program_progress`: prove a `ProgramStep` or a terminal value without using `PublicationStep` to hide stuck computation.
11. `mixed_world_safety`: induction over finite execution prefixes, then canonical forms at normal return. No termination or fairness claim follows.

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

**Important remaining issue:** the current `WorldLinked` relation only quantifies resolved bindings in the given world and does not itself prove every historical binding survives code registration or that all historical bodies remain retained. Prove publication monotonicity for immutable body/code identities and historical linkage; do not assume it in `S_Invoke`. The current judgments have not been parsed by Coq/Rocq. The next stage must establish a successful parser/typechecker gate before claiming theorem progress.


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

The following obligations now have concrete proof scripts in source:

- `finite_types_eqb_exact`;
- `call_cert_eqb_exact`;
- `expr_inference_sound`;
- `body_checker_sound`;
- `current_call_dependency_satisfied`;
- `publication_body_extension`.

They are still unverified until the proof assistant checks them.

Proof authoring also exposed and corrected one statement defect: historical-link retention across publication requires equality between the current finite type environment and the captured lease world's finite type environment. That premise is already present in `CT_Captured`; it is now explicit in `CapturedHistoricalLinkRetentionObligation`. Without it, newly added bodies could be typed under the candidate/current universe but not under an unrelated historical universe, so the prior obligation was unjustifiably strong.
