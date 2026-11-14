# Formal probe seed

`BehaviorWorldSeed.v` is a proposed Rocq/Coq standard-library seed for the paper's finite model. It contains an executable Boolean validator for enumerated call domains and code registrations, soundness lemmas for those checks, an atomic state transition for registration and world publication, and a theorem that publication preserves the identities recorded by frozen methods.

**Status:** the historical five-file gate is recorded separately in [FIRST-RESULTS.md](FIRST-RESULTS.md). The **current post-gate continuation is unexecuted**: no Coq/Rocq command, test, syntax checker, or probe was run while authoring the latest operational changes. Treat every newly authored theorem below as source-only until a fresh gate checks the current branch revision.

The seed intentionally treats each integer call key as an opaque member of a finite static domain. It does not establish that a compiler's enumeration covers every value admitted by `Call(T,s,A,R)`. Its world route table already contains one resolved binding per exact call key. It therefore does not prove that this binding is the unique least admitting arm under Telos's route-subtyping relation. Those interfaces are the main proof obligations in P05 and P06.

The resolved seed now shares `FiniteDispatchCore.subtypeb` with the semantic kernel; the earlier rank-based result-order toy is no longer the active result-checking model. Direct certificates still compare binding, body, body digest, and optional inline-body digest. The finite core avoids any cryptographic assumption by representing digests as structural identifiers; an implementation correspondence must separately justify digest collision handling.


## Operational outline boundary

`MixedWorldMachineOutline.v` now distinguishes `ProgramStep` from `PublicationStep`. The combined `Step` relation is reserved for arbitrary interleavings used by preservation and mixed-world safety; the no-stuck target quantifies only over `ProgramStep`. This prevents a publication transition from serving as fake progress for a computation whose send cannot proceed.

This separation remains **source-only at the current continuation**, but body checking, certificate-domain checking, and code/world linkage are now executable rather than abstract interfaces. Publication preservation and several program-step cases have authored proof scripts. End-to-end program preservation is reduced to invocation preservation; progress remains open.


## Finite dispatch semantic kernel

`FiniteDispatchCore.v` is the newly authored, still-unchecked semantic layer below the original seed. Unlike `BehaviorWorldSeed.v`, it does not take an opaque integer call-key table as the primary dispatch semantics. It introduces explicit finite type identities, a finite reflexive/transitive subtype closure, exact call tuples, route arms, componentwise admission/specificity, unique-least selection, route result monotonicity, exact call-domain generation from runtime subtypes, and finite route ambiguity checks.

The kernel deliberately permits a route-level `Miss`: world formation rejects ambiguity and malformed metadata, while an active `Call` obligation separately requires total coverage for its generated exact domain. This separation matches the paper's distinction between a coherent world and a caller-specific coverage contract.

No theorem in `FiniteDispatchCore.v` is reported as checked. The file contains only one small local soundness lemma plus explicit open obligations for subtype validity, exact domain generation, least-arm selection, world validity, call checking, and projection into the older resolved-row seed.


## Semantic-to-resolved-row projection

`SemanticProjection.v` is the newly authored, unchecked representation bridge between `FiniteDispatchCore.v` and `BehaviorWorldSeed.v`. Projection is intentionally relative to a finite list of exact calls, normally the union of active generated call domains. For each exact call it:

1. encodes the structural call tuple into a canonical natural-number key;
2. resolves the semantic world to one selected arm;
3. obtains executable body metadata from an explicit binding-metadata table;
4. emits one resolved seed row keyed by the encoded exact call;
5. rejects projection on semantic miss/ambiguity, missing/duplicate binding metadata, invalid semantic world, or duplicate encoded keys.

The binding metadata table is deliberate. A semantic arm carries stable arm/binding identity and its declared result, but not body identity or inline digest. Projecting those fields from arm identity would collapse live-call compatibility into exact-body compatibility and make the Direct-certificate story unsound.

The bridge also defines `ProjectedCallCert`, whose exact domain is generated from semantic type bounds and whose encoded domain is the key projection of those exact calls. `projected_call_okb` checks resolved rows using `FiniteDispatchCore.subtypeb`, not the old seed's `Nat.leb`.

`BehaviorWorldSeed.call_cert_okb` now uses the same `FiniteDispatchCore.subtypeb` relation as the semantic kernel, so the former numeric-result-order blocker is removed. The remaining correspondence obligation is structural: prove exact-call encoding/domain projection and selected-arm row projection, then lift that relation through `call_cert_okb`, dependencies, and the registry.


## Resolved-row nominal subtype migration

`BehaviorWorldSeed.DispatchWorld` now carries `world_types : FiniteTypes`. `Binding.binding_result`, call receiver/argument/result bounds, and call checking use the finite nominal type identities and `subtypeb`. `CallCert` also retains the exact generic descriptor identity.

Publication now fails unless the candidate carries exactly the same finite type/runtime/subtype environment as the current world, matching the theorem's fixed-universe scope. The executable equality gate is `finite_types_eqb`; its exactness theorem is an explicit open obligation in `FiniteDispatchCore.v`.

The operational outline still uses `Nat.le` for toy value/environment typing. That relation is now clearly separate from dispatch-result subtyping and must be migrated before claiming an end-to-end nominal value-typing theorem.


## Operational exact-tag migration

`MixedWorldMachineOutline.v` now uses the same finite nominal type identities as the dispatch/checker layers. A runtime `Value` carries `value_type : TypeId` plus an opaque payload; `ValueTyped`, `OperandTyped`, `ExprTyped`, body parameter/result bounds, continuation return bounds, and the final mixed-world safety target are stated with `subtypeb`.

Send capture no longer depends on an abstract `encode_key` variable. It constructs an `ExactCall` from the captured receiver type, argument exact types, certificate selector, and certificate generic descriptor, then computes `lease_key := encode_exact_call exact`. `LeaseCertified` additionally requires that the stored exact call is precisely the tuple reconstructed from the captured values and certificate.

This removes the previous split where dispatch/certificates used nominal subtyping but machine values used `Nat.le`. The next proof obligations are now genuinely semantic rather than representational: evaluation soundness, generated-domain membership at capture, selected binding/body admission, and concrete configuration typing.


## Executable body and world-link checking

`MixedWorldMachineOutline.v` no longer leaves `check_body` or `code_world_linkb` abstract.

The body checker infers a principal static result for the small ANF expression language. Literal/local operands are validated against the finite nominal type environment; sends require an equal retained `CallCert`, typed receiver/arguments, and produce the certificate result bound; a body is accepted only when the inferred result is a subtype of its declared return bound.

The world-link checker validates all retained bodies together. It rejects duplicate body/code identities, incompatible reuse of the same binding identity, unresolved body references, body/digest/inline mismatches, parameter-domain mismatch, and body returns wider than the selected binding's declared result. Resolved `Binding` rows now retain receiver and argument-domain bounds specifically so this validation does not depend on decoding the opaque call key.

The current continuation additionally checks that every call dependency's encoded certificate domain is exactly the projection of `generate_call_domain`. Authored source proofs cover exact certificate equality, expression inference, body checking, and `world_link_checker_sound`. None of these latest scripts has been rerun through Coq in this continuation.


## Concrete configuration typing

The operational outline now fixes the configuration-typing predicate instead of parameterizing preservation/progress over an arbitrary proposition. `ContinuationTyped` is indexed by continuation input-hole and final-result bounds; `ControlTyped` covers `Evaluate`, `Returned`, and `Captured`; `TypedConfiguration` combines control typing with current-world validity, registry/code agreement, dependency satisfaction, and code/body linkage.

Captured-control typing explicitly retains the historical lease world's validity and `WorldLinked` evidence, in addition to exact-call/certificate evidence and fixed finite-type-environment equality. This is necessary because publication validates the new current world, but `S_Invoke` still resolves and invokes through the world captured before publication.

The outline now has authored proofs for publication body extension, historical-link retention, captured-control typing preservation, candidate world linkage, registry/code agreement, current dependency satisfaction, and full publication-step preservation. These proofs have not been machine checked at the current revision.


## Preservation case scaffold

The operational outline now exposes one proof target per `ProgramStep` constructor plus separate program/publication preservation targets. This is intentionally diagnostic: a failure in capture-domain completeness, historical linkage, or continuation composition should surface in the corresponding case instead of being obscured inside one large theorem.

Authored preservation scripts now cover `Return`, `Let`, `ResumeLet`, `Capture`, `ReturnToCaller`, and publication. `program_step_preservation_from_invoke` shows that `S_Invoke` is the sole remaining program-step preservation lane. `mixed_world_safety_from_preservation` and `mixed_world_safety_from_invoke` reduce finite-prefix result safety to that preservation result. The unresolved architectural issue is proving that the resolved row selected by an encoded lease key admits the lease's structural exact receiver/arguments without assuming global key injectivity or adding an oracle premise to `S_Invoke`.


## First-results gate

`FirstResults.v` and `FIRST-RESULTS.md` now define the first bounded mechanization gate intended to produce paper-usable evidence. The corpus computes a baseline accepted call, a covariant specialization that preserves the old call, a widening specialization that is rejected, an ambiguous overlap that is rejected, and a semantic-to-resolved-row projection whose seed checker accepts the same old call contract.

This gate is intentionally below the full preservation theorem. If the files compile and the examples reduce as stated, the paper may report those finite-model results as checked experimental evidence while still marking general projection, preservation, progress, and implementation correspondence as open.

The same slice also authors actual proof scripts for finite type-environment equality reflection, exact `CallCert` equality, expression-inference soundness, body-checker soundness, current-registry extraction of `CallSatisfied`, and publication body retention. None is counted as checked until Rocq/Coq runs.


## General soundness beyond the closed first-results examples

The semantic kernel now authors `generate_call_domain_sound`: membership in the generated finite call domain implies an exact runtime receiver and exact runtime arguments, each below its declared static bound, with the requested selector/generic identity. The reverse completeness direction remains open.

`semantic_call_okb_sound` now lifts executable `semantic_call_okb = true` into `SemanticCallSatisfied`: every generated call is within bounds, resolves to `Selected winner`, and that winner's result is below the promised result bound.

The projection bridge now authors domain-transfer, resolved-checker soundness, and row-provenance lemmas. In particular, `project_call_row_sound` and `project_rows_sound` connect every successfully projected row back to an actually selected semantic arm and its input/result metadata. These proofs remain unexecuted until the Rocq/Coq gate is run.


## Exact-domain and selector proofs authored

The finite semantic kernel now has authored proof scripts for both directions of call-domain enumeration. `generate_call_domain_exact` states that generated membership is equivalent to the receiver and every argument being an exact runtime type below its declared bound, with exact selector and generic identity.

The selector now has a forward soundness theorem, `select_arms_selected_least`: whenever the executable selector returns `Selected winner`, the winner is in the source arm set, admits the call, is below every admitting arm, and is unique among candidates satisfying that leastness property. The converse characterization remains open.

`route_result_monotoneb_sound` now connects the executable route covariance checker to the declarative result-order consequence for distinct comparable arms.

`FirstResults.v` uses `select_arms_selected_least` to establish that the covariant Dog specialization is the unique least admitting arm for the exact Dog call.
