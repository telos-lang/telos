# Formal probe seed

`BehaviorWorldSeed.v` is a proposed Rocq/Coq standard-library seed for the paper's finite model. It contains an executable Boolean validator for enumerated call domains and code registrations, soundness lemmas for those checks, an atomic state transition for registration and world publication, and a theorem that publication preserves the identities recorded by frozen methods.

**Status:** the historical five-file gate is recorded separately in [FIRST-RESULTS.md](FIRST-RESULTS.md). The **current post-gate continuation is unexecuted**: no Coq/Rocq command, test, syntax checker, or probe was run while authoring the latest operational changes. Treat every newly authored theorem below as source-only until a fresh gate checks the current branch revision.

The resolved world still uses encoded integer keys for lookup, but `CallCert` no longer treats those keys as the semantic authority. Each certificate retains its structural exact-call domain plus the encoded projection. `call_cert_okb` resolves `encode_exact_call call` for every structural call and checks exact receiver provenance, argument admission, and result covariance. Compiler generation and production runtime correspondence remain separate bridge obligations.

The resolved seed now shares `FiniteDispatchCore.subtypeb` with the semantic kernel; the earlier rank-based result-order toy is no longer the active result-checking model. Direct certificates still compare binding, body, body digest, and optional inline-body digest. The finite core avoids any cryptographic assumption by representing digests as structural identifiers; an implementation correspondence must separately justify digest collision handling.


## Operational outline boundary

`MixedWorldMachineOutline.v` now distinguishes `ProgramStep` from `PublicationStep`. The combined `Step` relation is reserved for arbitrary interleavings used by preservation and mixed-world safety; the no-stuck target quantifies only over `ProgramStep`. This prevents a publication transition from serving as fake progress for a computation whose send cannot proceed.

This separation remains **source-only at the current continuation**. Body checking, structural certificate-domain checking, code/world linkage, every program-step preservation case, publication preservation, combined preservation, `program_progress`, and finite-prefix `mixed_world_safety` now have authored proof scripts. None of those current scripts has been rerun through Coq.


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

`BehaviorWorldSeed.call_cert_okb` now uses the same `FiniteDispatchCore.subtypeb` relation as the semantic kernel and operates over retained structural exact calls. The projection bridge has authored pointwise and whole-certificate correspondence for exact receiver provenance, selected-arm argument admission, and result covariance without requiring global encoder injectivity. Production encoding/runtime correspondence remains separate.


## Resolved-row nominal subtype migration

`BehaviorWorldSeed.DispatchWorld` carries `world_types : FiniteTypes`. `Binding.binding_result`, call receiver/argument/result bounds, and call checking use finite nominal type identities and `subtypeb`. `CallCert` retains the exact generic descriptor, structural exact-call domain, encoded key projection, and promised result bound.

Publication now fails unless the candidate carries exactly the same finite type/runtime/subtype environment as the current world, matching the theorem's fixed-universe scope. The executable equality gate is `finite_types_eqb`; its exactness theorem is an explicit open obligation in `FiniteDispatchCore.v`.

The operational outline uses the same `subtypeb` relation for runtime value/environment bounds, body parameters/results, continuation bounds, and final safety. The former `Nat.le` split has been removed from the current source.


## Operational exact-tag migration

`MixedWorldMachineOutline.v` now uses the same finite nominal type identities as the dispatch/checker layers. A runtime `Value` carries `value_type : TypeId` plus an opaque payload; `ValueTyped`, `OperandTyped`, `ExprTyped`, body parameter/result bounds, continuation return bounds, and the final mixed-world safety target are stated with `subtypeb`.

Send capture no longer depends on an abstract `encode_key` variable. It constructs an `ExactCall` from the captured receiver type, argument exact types, certificate selector, and certificate generic descriptor, then computes `lease_key := encode_exact_call exact`. `LeaseCertified` additionally requires that the stored exact call is precisely the tuple reconstructed from the captured values and certificate.

This removes the previous dispatch/value subtyping split. The current source additionally derives structural and encoded domain membership at capture, target admission from the retained exact call, body admission through historical `WorldLinked`, and result composition through the caller certificate.


## Executable body and world-link checking

`MixedWorldMachineOutline.v` no longer leaves `check_body` or `code_world_linkb` abstract.

The body checker infers a principal static result for the small ANF expression language. Literal/local operands are validated against the finite nominal type environment; sends require an equal retained `CallCert`, typed receiver/arguments, and produce the certificate result bound; a body is accepted only when the inferred result is a subtype of its declared return bound.

The world-link checker validates all retained bodies together. It rejects duplicate body/code identities, incompatible reuse of the same binding identity, unresolved body references, body/digest/inline mismatches, parameter-domain mismatch, and body returns wider than the selected binding's declared result. Resolved `Binding` rows now retain receiver and argument-domain bounds specifically so this validation does not depend on decoding the opaque call key.

The current continuation checks both halves of certificate formation: `cert_exact_domain = generate_call_domain ...` and `cert_finite_domain = map encode_exact_call cert_exact_domain`. Authored source proofs cover certificate equality, expression inference, body checking, `world_link_checker_sound`, structural/encoded domain completeness, and resolved target admission. None of these latest scripts has been rerun through Coq in this continuation.


## Concrete configuration typing

The operational outline now fixes the configuration-typing predicate instead of parameterizing preservation/progress over an arbitrary proposition. `ContinuationTyped` is indexed by continuation input-hole and final-result bounds; `ControlTyped` covers `Evaluate`, `Returned`, and `Captured`; `TypedConfiguration` combines control typing with current-world validity, registry/code agreement, dependency satisfaction, and code/body linkage.

Captured-control typing explicitly retains the historical lease world's validity and `WorldLinked` evidence, in addition to exact-call/certificate evidence and fixed finite-type-environment equality. This is necessary because publication validates the new current world, but `S_Invoke` still resolves and invokes through the world captured before publication.

The outline now has authored proofs for publication body extension, historical-link retention, captured-control typing preservation, candidate world linkage, registry/code agreement, current dependency satisfaction, and full publication-step preservation. These proofs have not been machine checked at the current revision.


## Preservation case scaffold

The operational outline now exposes one proof target per `ProgramStep` constructor plus separate program/publication preservation targets. This is intentionally diagnostic: a failure in capture-domain completeness, historical linkage, or continuation composition should surface in the corresponding case instead of being obscured inside one large theorem.

Authored preservation scripts now cover `Return`, `Let`, `ResumeLet`, `Capture`, `Invoke`, `ReturnToCaller`, and publication. `program_step_preservation`, combined `preservation`, and `preservation_decomposition` are authored unconditionally. Operand-evaluation completeness and retained invocation existence support an authored `program_progress`, while `mixed_world_safety` proves finite-prefix result safety from preservation. The invocation provenance gap is closed in the model by retaining structural exact calls in `CallCert`; no global key-injectivity assumption or extra `S_Invoke` safety premise is used.


## First-results gate

`FirstResults.v` and `FIRST-RESULTS.md` now define the first bounded mechanization gate intended to produce paper-usable evidence. The corpus computes a baseline accepted call, a covariant specialization that preserves the old call, a widening specialization that is rejected, an ambiguous overlap that is rejected, and a semantic-to-resolved-row projection whose seed checker accepts the same old call contract.

The historical first-results gate remains narrower than the newly authored operational continuation. Until the current five-file chain is rerun, the paper may cite only the historical checked finite-model evidence; current preservation, progress, and mixed-world safety remain **authored but unverified**.

The same slice also authors actual proof scripts for finite type-environment equality reflection, exact `CallCert` equality, expression-inference soundness, body-checker soundness, current-registry extraction of `CallSatisfied`, and publication body retention. None is counted as checked until Rocq/Coq runs.


## General soundness beyond the closed first-results examples

The semantic kernel authors `generate_call_domain_sound`, `generate_call_domain_complete`, and `generate_call_domain_exact`: generated membership is equivalent to an exact runtime receiver/argument tuple below the declared bounds with the requested selector/generic identity. Current continuation changes remain unverified until the fresh gate runs.

`semantic_call_okb_sound` now lifts executable `semantic_call_okb = true` into `SemanticCallSatisfied`: every generated call is within bounds, resolves to `Selected winner`, and that winner's result is below the promised result bound.

The projection bridge now authors domain-transfer, resolved-checker soundness, and row-provenance lemmas. In particular, `project_call_row_sound` and `project_rows_sound` connect every successfully projected row back to an actually selected semantic arm and its input/result metadata. These proofs remain unexecuted until the Rocq/Coq gate is run.


## Exact-domain and selector proofs authored

The finite semantic kernel now has authored proof scripts for both directions of call-domain enumeration. `generate_call_domain_exact` states that generated membership is equivalent to the receiver and every argument being an exact runtime type below its declared bound, with exact selector and generic identity.

The selector now has a forward soundness theorem, `select_arms_selected_least`: whenever the executable selector returns `Selected winner`, the winner is in the source arm set, admits the call, is below every admitting arm, and is unique among candidates satisfying that leastness property. The converse characterization remains open.

`route_result_monotoneb_sound` now connects the executable route covariance checker to the declarative result-order consequence for distinct comparable arms.

`FirstResults.v` uses `select_arms_selected_least` to establish that the covariant Dog specialization is the unique least admitting arm for the exact Dog call.
