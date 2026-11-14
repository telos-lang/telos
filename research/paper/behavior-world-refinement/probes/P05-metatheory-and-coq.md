# P05 — Mixed-world metatheory and Rocq/Coq probe

**Probe status: UNAVAILABLE.** This packet specifies a proof investigation. The accompanying semantic, projection, checker, and machine sources are explicitly **UNCHECKED**; no Rocq/Coq compiler, proof checker, linter, or syntax checker has been run. The theorems below are targets, not results.

## Question

Can a loaded typed activation safely issue a send in a newly published world when publication preserves every active static dependency, while one send remains pinned to one immutable snapshot?

The paper's answer depends on two arguments. A call certificate must state a property of every exact runtime tuple admitted by its static receiver and argument types. A candidate must be checked against the complete live registry, including code reached through frozen handles. Preservation then follows across a sequence of atomic registrations and publications. A proof about stable dispatch inside one version is insufficient; the key case has one activation issue sends in distinct worlds.

## Hypotheses to make explicit

1. **Finite exact universe.** A fixed finite set of exact runtime type identities and exact call keys is enumerable. Nominal subtype tests are decidable and agree with the fragment's subtype judgment.
2. **Exact reification.** Every runtime value has the exact tag that dispatch admission uses. Generic arguments and evidence are exact when they affect selection.
3. **World validity.** The candidate's effective entries are coherent; each covered call tuple resolves to one unique least admitting arm. The runtime does not invent a source-order tie-break.
4. **Certificate generation.** A compiled call `Call(T,s,A,R)` enumerates the complete finite denotation of `(T,s,A)`, and derives `R` from checked arm results. The runtime checker re-evaluates that obligation against candidate behavior.
5. **Body typing.** Every executable body is checked against its declared result and call dependencies. Trusted native bodies have a separate explicit contract.
6. **Atomic state.** A successful code registration installs its image and dependencies together. A successful publication installs the world and serialization epoch together after checking all registered dependencies.
7. **Lifetime.** An image's dependencies remain active while a frame or frozen callable can execute that image. A frozen method invokes its captured exact body; nested sends in that body capture current worlds normally.
8. **Unknown fails closed.** An undecidable predicate, missing descriptor, exhausted budget, malformed route, or incomplete certificate never yields an accepted candidate.

The finite universe fixes class identity and layout. The result permits behavior updates over existing exact types. It does not prove the safety of adding new runtime types, migrating fields, changing heap representation, or transforming persistent state.

## Formal program and module graph

The proof should be developed in dependency order. Module names are proposed; the existing seed does not yet have these modules.

```text
FiniteTypes
  ├── RouteSemantics
  │     ├── WorldValidity
  │     └── CallDomain
  ├── Certificates
  │     └── Checker (executable Boolean/tri-state functions)
  ├── StaticTyping ── emits certificates ──┐
  └── ExecutableBindings                   │
                                            ▼
AtomicState ──► DispatchMachine ──► Preservation ──► Progress
                     │                  │
                     ├──► MixedWorldSafety
                     ├──► FrozenHandleSafety
                     └──► CacheCorrectness
Checker ───────────────► CheckerSoundness
ChangedKeyIndex ───────► DependencyLocality
```

`research/paper/probes/formal/FiniteDispatchCore.v` now sketches the semantic bottom layer for finite types, exact call-domain generation, arms, least selection, result monotonicity, and world coherence; `BehaviorWorldSeed.v` remains the higher resolved-row checker/registry seed. It models finite encoded call keys as `nat` and a world table containing already-resolved bindings. Result compatibility now uses the same finite nominal `subtypeb` relation as `FiniteDispatchCore`; the remaining abstraction is the projection from semantic exact calls/selected arms to those resolved rows. The resolved-row seed defines a list-based check of every certified key, checks exact direct binding/body/digest identity, and models atomic code registration and publication. It now carries the same finite nominal type environment and `subtypeb` result relation as `FiniteDispatchCore.v`, retains the generic descriptor in `CallCert`, and rejects publication across a changed finite type universe. `SemanticProjection.v` authors the representation layer for exact-call keys, selected-arm rows, executable binding metadata, and generated certificate domains. Its proof obligations remain open.

## Target theorem statements

### Checker soundness

Let `CallDomain(T,s,A)` be the exact finite set represented by the certificate. The executable checker must establish:

```text
checkCall(W, Call(T,s,A,R)) = accept
  -> forall q in CallDomain(T,s,A),
       exists! arm, select(W,q) = arm
       / result(arm) <: R.
```

The uniqueness is semantic uniqueness of the least admitting arm. A table with one result row per key is a sufficient executable representation only after the table-to-route-selector correspondence has been proved.

### Certificate-generation soundness

```text
Γ ⊢ send(receiver, s, arguments) : R
  -> compiler emits c = Call(T,s,A,R)
  / c's enumerated domain equals the denotation of the typed call
  / source typing justifies c in the compile-time world.
```

This bridge cannot be supplied as a premise to the publication theorem. It must follow from an algorithmic typing or elaboration derivation that records the actual static receiver, argument bounds, result bound, generic instantiation, and relevant evidence.

### Candidate soundness

```text
validate(W', ActiveCode) = accept
  -> ValidWorld(W')
  / for every c registered by ActiveCode, W' ⊨ c.
```

The checker must compute this result from certificate data. A theorem assuming `W' ⊨ c` proves the satisfaction lemma, not publication validation.

### Registry invariant

For every reachable state `S`:

```text
forall image in S.loadedCode,
  forall dependency d in image.dependencies,
    S.currentWorld ⊨ d.
```

Prove preservation separately for atomic code registration and atomic world publication. Registration verifies the new image against the current world before installing code and dependencies as one transition. Publication verifies all active dependencies before swapping the current world and advancing the serialization epoch as one transition.

### Mixed-world preservation and no-stuck dispatch

The main result is an induction over the machine's real transition relation:

```text
WellTypedState(S) /
S ->* S'
  -> WellTypedState(S').
```

`WellTypedState` must include typed locals/operand stacks, typed method bodies, exact code identities, and the registry invariant above. A subsidiary progress theorem should state that each well-typed state can take a **program execution step**, return, or produce a specified language-level error. Publication is a separate transition class and cannot be used to witness progress. In particular, a `Call` certificate accepted in the captured world must not become a missing-selector, uncovered-arm, or ambiguous-arm stuck state.

This result allows an old frame to capture a newer world at a nested send boundary. It does not establish termination, equivalence of returned values across worlds, or whole-activation version consistency.

### Send-local coherence

```text
capture(send j) = W
  -> lookup(j), condition(j), genericFix(j), select(j), target(j)
     all use W.
```

For a nested send `k` begun after publication of `W1`, `capture(k)=W1` may hold while the enclosing body was selected in `W0`. This is the operational premise that distinguishes the result from world-age freezing.

## Proof strategy and controls

Build one lemma at a time from `FiniteDispatchCore.v`, `SemanticProjection.v`, and the exact-tag machine outline: finite subtype-closure reflection; fixed-universe equality exactness; finite-domain enumeration exactness; exact-call encoding injectivity; unique least selection; semantic-to-resolved-row projection; projected `Call` correspondence; value/operand/environment soundness; capture-domain membership; call-certificate equality reflection; expression-inference soundness; body-checker soundness; world-link-checker soundness; direct-body identity; registry-checker soundness; atomic registry invariant; program-step preservation; publication-step preservation; combined-step preservation; program progress/no-stuck; locality. Keep the actual checker executable and use its output in the preservation proof.

Use positive controls that must pass: adding an already-known `Dog` arm returning a subtype of a `Text`-like result bound; registering a new image whose certificate is true in the current world; publishing a world that changes an unrelated key. Use negative controls that must fail: widened result, removed coverage, ambiguous overlap, changed exact direct target, changed inline body digest, unknown conditional, and publication checked against a stale registry epoch.

Deliberately break proof assumptions in separate control variants. Removing result covariance should expose the bad-result counterexample. Removing coverage should expose an accepted typed send with no target. Replacing least selection with source order should expose an ambiguity/order-dependence example. Dropping the dependency registry should expose an old frozen body whose nested send is no longer protected. Splitting registry and world publication should expose a load/publication race.

## Pass, fail, and unavailable criteria

| Outcome | Criterion |
|---|---|
| **Pass** | The declared executable checker is proved sound; compiler certificate generation is connected to typing; atomic state preservation is proved; the operational preservation and progress statements use the actual transition relation and the send-local world token. The axiom report contains only reviewed foundational assumptions. |
| **Fail** | A finite counterexample reaches a typed send that misses, chooses an ambiguous arm, returns outside `R`, or calls a changed body under an exact binding assumption; or a proof requires assuming the candidate's desired satisfaction instead of deriving it from the checker. |
| **Unavailable** | Exact type reification, the compiler-to-certificate relation, effective route composition, the runtime world transition, or method-body typing is absent. In that case, restrict the result and report the open bridge rather than substituting a table-level lemma for mixed-world safety. |

Every result must state the fragment and hypotheses. A theorem only about the seed's route table is a seed theorem, not a Telos theorem.

## Evidence to retain

For each theorem, retain: exact declaration name and source revision; statement; proof dependencies; finite-universe bounds; the executable function whose soundness is proved; positive and negative example definitions; axiom audit; `sorryAx` audit; and a mapping from formal objects to compiler/runtime objects. Store checker outputs as `planned`, `executed`, `passed`, `failed`, or `unavailable`. Do not mark anything passed until the proof assistant has checked it.

## Current status and limits

The resolved-row seed is intended to demonstrate that finite list validation can yield a sound call-result and registry check. It still uses encoded integer call keys and a route table projected to one target per key, but result checking and the operational value-typing outline now share the finite nominal subtype relation. Its proof source has not been checked. It cannot support the paper's theorem until the key-domain, route-planner, typing, code identity, and execution bridges are proved.


### Concrete configuration judgment

The machine outline no longer leaves `TypedConfiguration` as a caller-supplied predicate. Preservation and progress are now stated directly over the authored configuration judgment. This removes the vacuous instantiation risk where an arbitrary false predicate could make preservation trivial.

The critical mixed-world case is `CT_Captured`: it retains the captured world's validity and code/body linkage while the configuration's current world may later change. Publication therefore needs explicit body-extension and historical-link-retention lemmas before the generic preservation theorem. Treat these as prerequisites to `publication_preserves_control_typing`, not as facts implicit in the transition rule.


### Preservation decomposition

The machine now states preservation case-by-case. The first proof pass should not begin with the combined `Step` theorem. Prove the reusable evaluation/subtype transport lemmas, then each constructor-specific proposition. Only after all six program cases and publication preservation are established should `ProgramStepPreservationObligation`, `PublicationStepPreservationObligation`, and finally `PreservationObligation` be discharged.

The two principal semantic stress points are:

1. **Capture:** expression typing + environment evaluation + active registry satisfaction must construct a certified historical lease, including exact-domain membership.
2. **Invoke:** historical `WorldLinked` must yield the exact retained body and orient parameter/result subtyping correctly; the operational rule itself supplies only resolution and body lookup.


### First useful mechanization gate

Before attempting full preservation, check the closed `FirstResults.v` corpus after its dependencies. Its positive and negative controls directly exercise the paper's motivating refinement claim and the semantic-to-resolved checker path.

A passing first gate is sufficient to report a **bounded checked finite-model result**: covariant specialization preserves the old call contract in the instantiated model, while result widening and ambiguity are rejected. It is not sufficient to report the general refinement theorem or mixed-world safety.

This slice also moves several prerequisites from “named obligation” to “authored proof script.” Their status remains unchecked until kernel execution and assumption inspection.


### General checker-soundness progress

The first-results work now extends beyond closed computation. `generate_call_domain_sound` establishes the sound half of the finite-domain bridge, and `semantic_call_okb_sound` states the general checker-to-declarative result for every tuple actually generated by a `Call` domain.

The projection layer similarly has authored row-provenance and projected-seed-checker soundness proofs. This does not yet establish general `ProjectionResolveSound/Complete`, because the latter still needs encoded-key uniqueness and the relationship between projected rows and resolved lookup. It does materially reduce that proof to key uniqueness/lookup rather than provenance of binding metadata.


### Exact-domain and selector milestones

Two formerly central open bridges are now substantially reduced in source:

- `generate_call_domain_exact` authors the full bidirectional characterization of the finite call domain;
- `select_arms_selected_least` authors the forward executable-selector theorem, including admission, leastness, and uniqueness among least candidates;
- `route_result_monotoneb_sound` authors the checked covariance consequence for distinct comparable arms.

The remaining selector work is the converse characterization and the larger world-validity theorem. For the paper's first results, the forward theorem is already enough to justify that the computed covariant specialization winner is the unique least admitting arm.
