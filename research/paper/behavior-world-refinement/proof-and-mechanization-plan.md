# Behavior-World Refinement: Proof and Rocq/Coq Plan

**Status:** proposed mechanization plan with unchecked Rocq/Coq seed sources. No proof-assistant build, parser check, kernel check, or theorem result has been run. The existing `.v` files are scaffolding, not machine-checked evidence.

The mechanization will establish a precise, deliberately bounded result: a loaded program remains type-safe across a sequence of compatible behavior-world publications when each send captures one immutable world and each candidate passes a mechanically checked registry of finite behavioral obligations. The proof does not claim termination, contextual equivalence, transaction-level version consistency, arbitrary object-layout evolution, or soundness for type features omitted from the fragment.

## Semantic authority and theorem target

The target world laws are in `docs/work/history/buildwork/ratified/route-sets.md` (WORLD-IMMUTABLE, WORLD-SEND-LATEST, WORLD-ONE-SEND, WORLD-STATIC-COMPAT, WORLD-METHOD-FROZEN, WORLD-PROXY-SHAPE) and the implementation-facing invariants are in `docs/work/history/buildwork/arch/typed-dispatch/dispatch-worlds-and-runtime.md`. The buildwork document is an architectural target. It explicitly distinguishes the target from current implementation. The paper must retain that status distinction.

The central judgment is satisfaction, not a universal whole-world subtype:

```text
World ⊨ Dependency
Publish(W') is permitted iff
  ValidWorld(W') ∧ ∀ d ∈ ActiveDependencies, W' ⊨ d
```

`World ⊨ d` is defined extensionally over a finite domain. This avoids relying on a vague “world is compatible” axiom. Candidate validation computes the predicate from exact route semantics, exact binding identities, and active certificates. An undecidable condition or missing identity makes validation fail closed.

## The bounded calculus

### Types and values

Use a finite exact type environment, a decidable nominal subtype relation, and finite runtime values carrying exact ground type identities. The current Rocq/Coq seed represents this as `FiniteTypes` plus `subtypeb`, and candidate publication checks structural equality of that environment to enforce the fixed-universe theorem scope. Prove reflexivity and transitivity from the finite parent relation. Use only a fixed, sealed nominal universe in the theorem-bearing fragment. A candidate may add or replace route behavior for existing exact receiver types; it may not add a new nominal type. This keeps call domains enumerable while retaining open runtime route evolution.

Arguments are finite vectors of values. `ArgTy` is the corresponding vector of static bounds. A type environment assigns finite types to locals. Generic dispatch is limited to a finite set of exact, ground descriptors `G`; each route invocation fixes one `G` before arm selection. A separate cache-equivalence theorem checks that descriptor identity is represented in the cache key.

### Routes and unique least-arm selection

An arm contains stable semantic identity, an argument-domain vector, result type, optional finite applicability condition, and an exact executable binding. A route entry is keyed by exact receiver type and selector. Admission is decidable in the fragment. Arm specificity is componentwise subtype over argument domains. The selector is defined by an executable function that returns one of:

```text
selected(arm)
miss
ambiguous
unknown
```

The well-formedness checker independently requires each pair of overlapping arms to be ordered or to have a designated meet arm, and requires a unique least admitting arm for every enumerated runtime tuple. It does not use declaration order as a tie-break. The preservation theorem relies on the checker result, not on a hand-written route relation that presupposes unique selection.

### `Call(T,s,A,R)` certificates

The certificate syntax records:

```text
Call(T, s, A, G, R)
  T: receiver-domain type
  s: exact selector identity
  A: finite vector of static argument bounds
  G: exact generic descriptor (or the distinguished nongeneric value)
  R: promised result bound
```

`CallDomain(T,A)` is computed as the finite set of exact runtime receiver/argument tuples whose components are subtypes of the static bounds. The certificate checker enumerates every tuple, obtains the effective entry for `(receiver, s)`, runs the unique least-arm selector, and checks that the selected arm's result is a subtype of `R`. A missing entry, route miss, ambiguity, unknown condition, missing generic evidence, or non-covariant result returns `false` or a structured rejection reason.

Additional dependency constructors cover `Final(receiver, selector)`, `Sealed(root, closureDigest)`, `Conditional(region, predicateDigest)`, `StableWitness(requirement, witnessDigest)`, `ProxyShape(proxyId, exposedShape)`, and `Direct(site, exactTarget, bindingId, bodyDigest, inlineDigest?)`. Direct assumptions are exact. A signature match cannot discharge a changed target or body digest. A `Call` certificate without `Direct` does not demand target identity; it demands coverage, uniqueness, and result covariance only.

### Worlds, state, and transitions

A world is an immutable finite map of receiver/selector entries, exact bindings, finality and sealing facts, conditional tables, trait witnesses, and proxy metadata. In the current bounded formal artifact, each resolved binding additionally retains its selected receiver/argument input-domain metadata so the executable code/body linker can validate invocation admission and result covariance without decoding the finite call key. `WorldWellFormed` is computed. There is no mutation operation on a published `World`.

The machine state is:

```text
State = {
  epoch : Nat,
  current : DispatchWorld,
  loadedCode : FiniteMap CodeId Code,
  dependencies : FiniteMap CodeId (List Dependency),
  reverseIndex : DependencyKey → FiniteSet CodeId
}
```

The `epoch` is a serialization token. World identity is opaque; numeric order has no semantic meaning. The machine exposes two atomic transitions:

1. `registerCode(code, deps)` checks the code/image and its certificates against the current world, then installs the code and dependency set together.
2. `publish(candidate)` checks candidate well-formedness and every active dependency against the candidate, then replaces `current` and advances `epoch` in the same state transition.

There is no intermediate state containing a code image without its obligations, or a candidate world without the registry against which it was validated. Failed transitions leave the complete prior state unchanged. Concurrent attempts are abstracted as a serial order of these atomic transitions; implementation linearizability is a separate experiment.

### Expression and activation semantics

The core expression language has exact-type-tagged runtime values, local variables, sequencing, a send form, direct calls, exact frozen-method invocation, and a publication instruction used by the meta-level test harness. The current Rocq/Coq outline represents each value as an exact `TypeId` plus opaque payload and types it with the same `subtypeb` relation used by route/result validation. It includes explicit exception outcomes as values in the operational semantics so the progress theorem does not mistake a permitted language error for a stuck machine.

Ordinary sends evaluate receiver and arguments exactly once before acquiring `current`. The captured runtime type tags, certificate selector, and exact generic descriptor form an `ExactCall`; its canonical encoding is the lease key. The resulting send lease is threaded through entry lookup, conditional applicability, generic fixing, route selection, and exact binding. Target activation executes the exact binding selected in the lease's world. It does not redo selector lookup. A method frame records code identity and its static certificate set; it does not pin the whole program to the world's identity. A nested send evaluates under its own boundary and captures the then-current world.

A frozen method value stores exact code/binding identity. Invoking it uses that identity. Its body still issues ordinary live sends. The loaded-code registry retains its certificates while the body can be activated from a frozen handle or an active frame.

## Theorems and dependencies

| Theorem | Claim | Main dependencies |
|---|---|---|
| `checkCall_sound` | If the executable checker accepts `Call(T,s,A,G,R)` in `W`, the computed domain is exactly the runtime tuples under the static bounds, and every such tuple resolves to a selected arm whose result is below `R`. The forward selector theorem establishes that any returned winner is the unique least admitting candidate. | Exact finite-domain theorem, executable selector soundness, subtype decision soundness. |
| `validateCandidate_sound` | If `publish(W')` is accepted, `W'` satisfies every dependency registered in the pre-state. | Executable certificate checker soundness, world well-formedness checker soundness. |
| `registerCode_sound` | A code image is never in a reachable state without all its certified dependencies registered and satisfied by the current world. | Atomic state transition definition; image/certificate pairing. |
| `preservation_step` | A configuration satisfying the concrete `TypedConfiguration` judgment remains well typed after expression, dispatch, activation, or accepted publication steps. | `checkCall_sound`, exact-binding correctness, active-dependency invariant. |
| `progress_no_stuck` | A well-typed configuration with values in the finite runtime domain either takes a **program step**, returns, or produces a specified language-level exception; an unrelated publication step cannot discharge progress. A covered typed call never gets stuck for missing or ambiguous dispatch. | Coverage certificates, well-formed worlds, value typing, finite type relation. |
| `mixed_world_safety` | Old frames may continue after publication; each later send is safe in the newly captured world because every loaded frame's certificate remains active and satisfied. | Preservation, registry lifetime invariant, per-send capture rule. |
| `send_capture_coherence` | Once a send acquires `W`, every behavior-sensitive phase of that send uses `W`, even if a publication transition occurs before completion. | Send-lease transition rules; no recapture by helpers. |
| `nested_send_freshness` | A nested send started after publication captures the new current world while its caller may be old code. | Send-boundary evaluation rule and mixed-world configuration. |
| `arm_addition_preserves_call` | A more-specific arm addition preserves an active `Call` when the merged route stays coherent and result monotonicity holds. | Old totality, unique-least lemma, componentwise specificity, `ROUTE-MONOTONE`. |
| `dependency_locality` | If a candidate changes only keys `K`, a complete reverse dependency index permits rechecking only assumptions indexed by `K`; all others retain their truth. | Key-footprint soundness and dependency noninterference. |
| `direct_body_change_rejected` | A changed exact target/body/inline digest cannot satisfy the old active `Direct` certificate. | Exact identity comparison; hash collision assumptions are excluded by using structural body IDs in the core. |
| `cache_semantics_irrelevant` | Cached resolution yields the same exact binding and outcome as uncached resolution for the same world and exact semantic inputs. | Complete cache-key lemma and lookup equivalence. |

`preservation_step` and `progress_no_stuck` form the safety result. They do not prove termination. They do not equate executions across worlds. They do not require all frames to observe one world. The result preserves the static typing of expressions and method results across allowed publication steps.

## Proof of route-addition monotonicity

For each tuple `x` in a certified call domain, the old route has a unique least admitting arm `b`. After adding arm `a`, there are three outcomes. If `a` does not admit `x`, `b` remains least. If `a` admits `x` and `b` remains least, the old result bound applies. If `a` becomes the new least arm, route coherence orders it at least as specifically as `b`; result monotonicity gives `result(a) <: result(b)`, and transitivity yields `result(a) <: R`. A tie, incomparable overlap without a meet, or missing arm violates candidate well-formedness and cannot enter the accepted-transition premise.

This lemma must be tested against exhaustive small route sets before it is used in the preservation proof. The proof must not assume that source declaration order selects the winner or that every newly introduced arm is safe merely because it is “more specific.”

## Rocq/Coq project structure

The chosen proof-assistant track for the current research artifact is Rocq/Coq, matching the checked-in seed sources under `research/paper/probes/formal/`. Do not maintain a parallel Lean specification: two proof languages would create avoidable semantic drift before the core theorem is stable. Pin one Rocq/Coq toolchain before the first run and record the exact version with every result.

The current files `FiniteDispatchCore.v`, `SemanticProjection.v`, `BehaviorWorldSeed.v`, and `MixedWorldMachineOutline.v` are intentionally staged scaffolding. Once they parse and the first semantic/checker lemmas are stable, split them along the following module boundaries without changing semantics:

```text
FiniteTypes.v          finite types, subtype relation, exact values
RouteSemantics.v       arms, admission, least selection, coherence
WorldValidity.v        immutable finite worlds and computed validity
Projection.v           exact-call keys, selected-arm rows, binding metadata bridge
Certificates.v         Call and optimizer/reflection dependencies
Checker.v              executable checkCall and validateCandidate
SyntaxTyping.v         expressions, typing, code identities
Machine.v              current state, send leases, program/publication transitions
Preservation.v         dispatch, activation, publication lemmas
Progress.v             program-step no-stuck result
Locality.v             changed-key and reverse-index results
Examples.v             accepted and rejected executable examples
```

Keep checker functions executable. The checker should return structured reasons such as missing selector, uncovered tuple, ambiguous least arm, result widening, unknown condition, changed direct target, changed inline digest, stale relocation, finality violation, or incomplete evidence. Prove soundness of these functions. A theorem whose premises directly assert `W' ⊨ d` or `ValidWorld W'` without deriving them from the validator is only a lemma about the specification predicate; it is not the publication theorem.

## Certificate generation and static typing

The proof must bridge a typed call to its certificate. Define a small algorithmic typing rule that computes the finite static call domain, establishes coverage in the compile-time world, derives the static result bound `R`, and emits the actual `Call` record. Prove `typing_emits_sound_certificate`. The validator later recomputes satisfaction in each candidate world from the certificate payload.

Do not put a proposition such as “all future worlds preserve this call” into the certificate constructor. Do not accept a `ValidCertificate` proof object supplied by the producer. Artifact loading recomputes or validates the portable record, then the publication checker reasons from its checked fields. The derivation connecting source call typing to the emitted record is part of the mechanization, not trusted metadata.

## Atomic registry/world proof

Use a single state transition to pair the current world with loaded images and their assumptions. Prove the invariant:

```text
For every loaded code image c and every d in dependencies[c],
the current world satisfies d.
```

For code registration, the transition checks all new obligations before inserting code and obligations together. For world publication, the transition checks the complete active registry before replacing the current world. Induct over transitions to prove the invariant. Model unload only when no active frame or frozen handle can invoke the code; otherwise the code and its obligations remain live.

The implementation's atomic `(registry_epoch, world_id, registry, world)` record and CAS/retry protocol needs a separate refinement proof or linearizability review. The Rocq/Coq abstract machine is intended to prove that any successful atomic history is safe. It does not itself prove the Rust synchronization implementation linearizable.

## Decidability and unknown cases

The proof fragment makes subtype, route applicability, exact receiver membership, generic descriptor equality, and conditional predicates decidable by finite computation. Add an explicit `Unknown` result to the checker interface even where the current finite evaluator cannot produce it. Prove that `Unknown` never yields `Accepted`. Model resource exhaustion as a rejection result. This prevents the formal boundary from silently treating incomplete reasoning as success.

Exclude arbitrary user-defined predicates, open reflection, dynamic generic inference beyond a finite exact descriptor set, structural row types, user-defined variance, and runtime type creation. State those exclusions in theorem statements and in the paper's soundness scope. A later extension may add one feature only after defining a decidable, sound applicability interface and updating the certificate domain.

## Mechanization acceptance gates

1. **Model gate:** finite-universe equality, route order, admission, candidate validity, call domain, and `Call` satisfaction are executable definitions with no custom axioms.
2. **Counterexample gate:** first run the closed `FirstResults.v` corpus: accept the baseline and covariant specialization, reject result widening and incomparable ambiguity, and confirm safe semantic-to-resolved projection. Then extend examples to removed coverage, unknown guards, and changed exact inline bodies.
3. **Checker gate:** prove `checkCall_sound` and `validateCandidate_sound` from the executable functions. Enumerate all small worlds up to documented bounds and compare acceptance to a separately written reference evaluator.
4. **Transition gate:** first prove the authored body checker and world-link checker sound; then prove `registerCode_sound`, `preservation_step`, `send_capture_coherence`, and `nested_send_freshness` by induction on the actual machine transition relation.
5. **Safety gate:** prove subtype/value transport and operand-evaluation lemmas; prove each `ProgramStep` constructor separately; prove publication body-extension/historical-link retention and `PublicationStep` preservation; derive combined `Step` preservation; then prove `progress_no_stuck` over the program-step relation under explicit finite-value hypotheses; keep preservation over the combined program/publication relation; then derive `mixed_world_safety` over arbitrary interleavings of accepted publications and program steps.
6. **Optimization gate:** prove that exact direct bindings, inlined body digests, cached route resolution, negative lookups, and frozen method handles match their declared dependency rules.
7. **Locality gate:** prove reverse-index completeness and `dependency_locality`; benchmark the implementation later. The theorem establishes semantic sufficiency of the index, not a particular runtime speed.

For each theorem, save the Rocq/Coq declaration, theorem statement, dependencies, and a generated axiom report. The eventual evidence manifest should include Rocq/Coq version, source revision, proof-assistant build result, printed theorem assumptions/axiom report, a check that `sorryAx` is absent, and the finite enumeration bounds. These are future checks; none have been run.

## Axiom and circularity audit

Before calling the result mechanized, inspect all theorem dependencies for:

- `sorry`, `admit`, custom `axiom`, `opaque` assumptions, or unchecked external declarations;
- a publication rule that is defined as “the candidate satisfies every dependency” and then used as the only validator without an executable check;
- call certificates whose constructor embeds the desired preservation theorem;
- direct-binding rules that equate stable arm identity with unchanged executable body;
- a route selector that chooses source order or assumes the unique-least property it is meant to establish;
- a proof of progress that assumes every typed send has a target instead of deriving it from the active `Call` certificate;
- a concurrency argument that treats two independent writes as one atomic state transition without a linearization premise.

Use the finite checker to derive route coverage and candidate acceptance. Prove the checker soundness first, then prove preservation using only those checked outputs. Any axiom needed for body hashing or runtime code identity must be stated as a cryptographic or identity assumption in the implementation theorem; keep it out of the core type-safety theorem by using structural identifiers there.

## Counterexamples that should break the model

Keep a dedicated collection of deliberately unsound variants. Removing result covariance must make the bad `Socket` specialization counterexample typecheck or make preservation fail. Removing totality must expose an accepted typed call with no arm. Removing unique-least coherence must expose nondeterministic or order-sensitive selection. Dropping active dependencies at method-entry return must expose an old frozen method whose nested send violates a forgotten certificate. Splitting the world and registry commits must expose a publication/load schedule with an unvalidated loaded call. Omitting generic descriptor identity from a cache key must produce a cache/reference mismatch. These failing variants are proof and design diagnostics; do not weaken the counterexample when a theorem fails.

## Limits of the result

The calculus establishes no-stuck type safety for the finite dispatch fragment under its exact operational rules. It permits an old frame to issue a new send in a newer world. A `Call` certificate guarantees coverage, a unique least arm, and a result subtype. Separate exact-binding certificates protect direct or inline assumptions. Each publication is checked against the union of active code and frozen-handle dependencies.

The result says nothing about whether two executions return the same value, whether a computation terminates, whether a complete transaction sees one source version, whether heap layouts can change, or whether an arbitrary production `telos` file belongs to the formal fragment. Those claims require separate models and evidence.


### First execution milestone

The formal directory now includes `_CoqProject` with dependency order and `FIRST-RESULTS.md` with the first evidence protocol. The initial milestone is intentionally not “prove mixed-world safety.” It is:

```text
semantic kernel parses
        ↓
resolved-row seed parses
        ↓
projection bridge parses
        ↓
machine/checker proof scripts parse
        ↓
FirstResults.v computes expected positive/negative cases
        ↓
assumption audit on first authored theorems
```

Only after that milestone is green should proof effort move into capture/invoke/publication preservation.


The current source now authors the checker-soundness half of this row as `semantic_call_okb_sound`. Do not strengthen the prose to “unique least” until `select_arms_unique_least` is separately proved.


The current source authors `generate_call_domain_exact`, `select_arms_selected_least`, and `route_result_monotoneb_sound`. The next general semantic milestone is `semantic_world_validb_sound`, followed by encoded-key injectivity and resolved lookup correspondence for general projection soundness.
