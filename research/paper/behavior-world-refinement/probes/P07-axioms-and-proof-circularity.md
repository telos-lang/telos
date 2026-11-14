# P07 — Axiom, trust-boundary, and proof-circularity audit

**Probe status: NOT AUDITED BY A PROOF KERNEL.** This is a review plan for the formal source. No proof assistant, axiom printer, source scanner, or syntax checker has been run.

## Purpose

The paper's safety claim rests on a chain from source typing to a finite certificate, from that certificate to executable candidate validation, and from validation to the world used by the runtime. A theorem can be mathematically correct while missing one of those links. This packet identifies the assumptions that must be audited and the circular shortcuts that would make the result uninformative.

## Intended dependency graph

```text
finite type/subtype model
       │
       ├── exact-domain enumeration soundness
       ├── arm admission and unique-least soundness
       └── body typing / exact binding identity
                │
                ▼
  compiler typing -> portable Call/Direct dependencies
                │
                ▼
 executable checkCall/checkWorld/checkRegistry
                │
                ├── check_sound -> dependency satisfaction
                ├── unknown_rejects -> fail-closed behavior
                └── candidate accepted only on computed results
                              │
                              ▼
 atomic register/publish transitions preserve registry invariant
                              │
                              ▼
 operational preservation + no-stuck dispatch
                              │
                              ▼
 mixed-world safety for arbitrary finite transition traces
```

The top bridge (source typing to complete portable certificates) and lower bridge (formal transitions to the production concurrency/runtime implementation) are independent obligations. Neither follows from a checker theorem alone.

## Non-circular proof obligations

### The validator computes the proposition

Define `CallSatisfied W c` declaratively over every key in the finite static call domain. Define a separate executable `checkCall W c` by finite iteration, dispatch result lookup, unique selection check, and result-subtype check. Prove `checkCall_sound`; prove completeness only where the decision procedure and budget suffice.

Do not define `checkCall W c := decide (CallSatisfied W c)` and then cite the result as an implementation proof unless the decidable decision procedure and its representation are themselves the artifact under study. A proposition-to-Boolean definition can be legitimate in the model, but it does not establish correspondence to the production validator by naming them alike.

### The candidate premise is not the theorem conclusion

The desired publication theorem is:

```text
checkCandidate(S, W') = Accept
  -> ValidWorld(W') /\ forall d in ActiveDependencies(S), W' satisfies d.
```

Do not state the theorem as:

```text
W' satisfies every dependency -> publication preserves every dependency.
```

That implication may be a useful transition lemma after checker soundness, but it does not prove the checker or the admission gate.

### The certificate does not carry the conclusion

The portable `Call(T,s,A,R)` record contains finite domain data and semantic identities. It must not contain a producer-supplied proof field asserting that every future world preserves the call. The compiler proof establishes that the serialized domain is complete for the typed source call. The validator rechecks candidate satisfaction from decoded fields.

### The route selector does not assume coherence

Define a route checker over finite arms and a semantic selection function that returns `Selected`, `Miss`, `Ambiguous`, or `Unknown`. Prove that candidate well-formedness excludes `Ambiguous` for covered calls and that executable selection returns the unique least admitting arm. Avoid source-order tie-breaking and avoid a theorem whose premise already states “the first matching arm is the unique least arm.”

### The typing theorem does not assume all sends are safe

Progress must derive a send's target and result from its typed call certificate, the exact runtime tags, and the registry invariant. It must not use a semantic rule that grants arbitrary targets for typed sends or hide a no-target outcome inside a “successful send” premise.

### Exact calls account for body identity

Stable semantic arm identity does not imply stable executable code. A `Direct` obligation compares the exact arm/method target, executable binding, body identity, and inline-body identity when code embeds a body. Do not discharge it merely with equal selector, method name, or signature. Keep live `Call` obligations distinct from exact `Direct` obligations so the formal system can accept a safe indirect body replacement.

## Trust-boundary inventory

| Boundary | Required audit | Residual trust if not mechanized |
|---|---|---|
| Rocq/Coq kernel and standard library | Print theorem assumptions; inspect imported modules and any classical/extensionality principles. | Proof assistant implementation and its foundational kernel remain trusted. |
| Finite subtype relation | Prove Boolean test reflection and relation laws used by dispatch/result checking. | Any separately assumed relation soundness weakens the theorem. |
| Domain enumeration | Prove `enumerate(T,s,A)` is complete and contains only admitted exact tuples. | Incomplete lists make validator soundness vacuous for omitted values. |
| Certificate serialization | Prove or audit encode/decode preserves stable IDs, all dependency variants, bounds, and digests. | A dropped or aliased field can bypass proof obligations. |
| Route planning | Prove runtime route selection agrees with formal unique least selection, including conditional filtering and generic fixing. | A projected table seed does not establish semantic route correctness. |
| Executable bodies | Prove source/body typing and exact binding invocation; enumerate trusted native contracts. | A wrong body result or stale relocation can violate preservation outside the checker. |
| Body digests | Bind algorithm, input bytes, and collision behavior into the executable contract. | A digest collision may make different inlined bodies appear identical. The finite seed uses structural IDs instead. |
| Registry lifetime | Prove every activatable image's dependencies remain registered, including frames and frozen methods. | Premature dependency retirement can admit an unsafe later world. |
| World publication | Prove lock/CAS protocol linearizable with code registration and world replacement as one state record. | The abstract atomic transition alone does not prove Rust memory ordering or native re-entry behavior. |
| Extracted checker | State extraction backend, compiler/runtime versions, data codec, and proof boundary. | Proof of Rocq function does not automatically certify Rust/OCaml execution. |
| Cache and reflection paths | Prove cache keys include every semantic discriminator and reflection consumes one captured world or frozen snapshot. | A stale hit or mutable reflection scan can bypass otherwise sound publication. |

## Seed-specific audit notes

`FiniteDispatchCore.v` and `BehaviorWorldSeed.v` are intentionally finite algorithm sketches. If a proof assistant later accepts them, that result will cover only their declarations:

- `FiniteDispatchCore.generate_call_domain` is now an executable semantic candidate derived from runtime exact types and static bounds, but its exactness theorem is still open. `BehaviorWorldSeed.cert_finite_domain` remains supplied data until a proved projection connects the two.
- Call keys are natural numbers. Injectivity over receiver, selector, argument tags, generic descriptors, evidence, and access context is not proved.
- `BehaviorWorldSeed.world_routes` is still a table with one already-resolved target per key. `FiniteDispatchCore` computes admitting arms and a unique least candidate; `SemanticProjection.v` now defines the domain-relative row projection, but injectivity and resolve soundness/completeness remain unchecked obligations.
- `world_validb` rejects duplicate keys in that flattened table. It is not Telos route coherence or closed-world link validation.
- `BehaviorWorldSeed` now uses the same `FiniteDispatchCore.subtypeb` result relation as the semantic layer and stores that finite type environment in each resolved world. The remaining trust boundary is correspondence between this finite relation and Telos's canonical subtype relation, plus proof that `finite_types_eqb` really fixes the universe across publication.
- `CallDependency` checks coverage/result bound for enumerated keys. `DirectDependency` compares binding, body, digest, and inline digest identities, but the seed does not establish digest-to-bytecode correspondence.
- `registry_okb_sound` proves the list checker implies satisfaction for the listed dependencies. `publish_success_world_satisfies_registry` proves the abstract functional transition carries that property. The seed does not model concurrent Rust code or code unload/GC roots.
- `publish_preserves_frozen_identities` shows a record update leaves the frozen-identity list unchanged. It does not prove frozen invocation semantics or method-body typing.

No theorem in this packet should be described as machine checked. The prior source was labeled UNCHECKED and no proof commands have been run.

## Future audit procedure

After a pinned Rocq/Coq toolchain and actual proof sources exist:

1. Check every source file with the pinned kernel. Preserve compiler output and revision hashes.
2. Print assumptions for each top-level theorem: call-check soundness, certificate-generation soundness, candidate-check soundness, registry invariant, preservation, progress, mixed-world safety, exact direct-binding soundness, and locality.
3. Reject unreviewed `Axiom`, `Admitted`, `admit`, `Abort`, opaque proof escapes, or external assumptions. Treat section `Variable`/`Parameter` declarations separately: they are acceptable only as explicit theorem parameters during scaffolding, must appear in theorem assumptions, and must be instantiated or carried honestly into the final statement. The runtime key encoder, body checker, and code/world linker are now executable definitions rather than abstract parameters; audit their soundness theorems instead of treating their names as evidence. Inspect generated dependencies rather than relying on text search alone.
4. Run the kernel's independent checking command for the built proof objects where supported. Record its trust base.
5. Execute finite positive/negative examples and mutation controls. A proof assistant success does not establish that examples cover implementation correspondence.
6. Audit extraction or cross-language refinement separately. Record every unverified parser, codec, runtime, synchronization, hash, GC, and native-code component.
7. Compare the final paper theorem verbatim with the checked declaration and its hypotheses. Narrow the prose claim if the formal theorem is narrower.

Expected audit artifacts: toolchain pin, build transcript, theorem/assumption manifest, dependency graph, source hashes, finite-example results, extraction/refinement note, and a residual trust-boundary table. These artifacts do not exist yet.

## Pass, fail, and unavailable criteria

| Outcome | Criterion |
|---|---|
| **Pass** | All top-level claims reduce to checked definitions and theorems; assumptions are explicit and justified; certificate generation, validator execution, route selection, and atomic publication are linked by proved or narrowly audited correspondence. |
| **Fail** | A top-level result depends circularly on candidate satisfaction, full-domain coverage, unique selection, or preservation; an unreviewed axiom supplies the central property; a changed inline body passes an old exact assumption; or an accepted finite counterexample violates the call result bound. |
| **Unavailable** | The proof source has not been checked, assumptions have not been printed, or a major implementation bridge is missing. This is the current status. |

## Falsifiers and limits

The formal story fails if a top-level progress theorem can advance solely by publication while program execution is stuck; if the accepted checker result cannot be refined to actual runtime dispatch; if publication races can commit against a stale dependency set; if route addition needs a theorem premise equivalent to the desired result; or if exact body changes escape direct-binding invalidation. A successful seed proof would establish only a finite list-checker and abstract state update. It would not establish the manuscript's type-safety theorem without the omitted metatheory and correspondence proofs.


### Projection-specific circularity checks

The representation bridge must not hide any of the properties it is intended to prove. In particular:

- key injectivity must follow from the structural encoder, not from assuming different semantic calls receive different seed keys;
- body metadata must come from an explicit binding/body representation relation, not from equating arm identity with body identity;
- projection success may conservatively reject a key collision, but a proof of completeness must establish that distinct certified calls do not collide;
- result-type correspondence must continue to use the shared nominal subtype decision procedure; no later extraction layer may reintroduce numeric TypeId ordering as a substitute;
- projected-domain completeness must be derived from `generate_call_domain`, not from trusting `BehaviorWorldSeed.cert_finite_domain`.


### Fixed-universe gate audit

The publication rule now checks structural equality of the finite type environment before accepting a new world. Audit this in two directions: `finite_types_eqb = true` must imply structural equality, and structurally equal environments must be accepted. A one-way or collision-prone equality test could undermine the theorem's “fixed nominal universe” premise even if route and certificate checks are otherwise correct.


### Operational exact-tag audit

The machine layer now removes the former abstract runtime key encoder and bare numeric value-subtyping relation. Audit the new boundary for different circularity risks:

- `Value.value_type` must correspond to the exact runtime tag actually used by production dispatch; a proof over a forged or coarser tag is not sufficient;
- `LeaseCertified` must derive the stored `ExactCall` from the captured receiver/argument values and certificate selector/generic identity, not merely assume an arbitrary exact call with the same encoded key;
- encoded-domain membership at capture must come from generated/projected certificate completeness plus key injectivity, not from a premise that the runtime key is already in the certificate;
- body invocation must derive parameter compatibility and result typing from checked binding/body linkage; do not add those facts as premises to `S_Invoke` or `S_ReturnToCaller`;
- fixed-universe equality must ensure that old bodies remain typed under the same nominal relation after publication.


### Body/link checker circularity checks

The new executable linker reduces an important proof gap but creates concrete audit targets:

- `call_cert_eqb` must reflect actual `CallCert` equality; otherwise a body may typecheck against a different dependency with colliding metadata;
- expression inference must be proved sound for every branch, especially `Let` and `Send`;
- `find_body` is safe only together with the checked body-ID uniqueness invariant;
- binding input-domain inclusion must be oriented correctly: the selected binding's admitted receiver/argument domain must be contained in the body's accepted parameter domain;
- body return covariance must be derived as `body.return <: binding.result`, never the reverse;
- repeated rows with one binding identity may vary by exact receiver row, but may not silently change body/digest, argument domain, or result type;
- projection of binding input-domain metadata must be proved to come from the actual selected semantic arm, not artifact-supplied replacement metadata.


### Configuration-typing circularity audit

The concrete machine judgment closes a previous vacuity hole, but audit the following carefully:

- `CT_Captured` must retain historical world validity and historical `WorldLinked`; current-world validity cannot substitute for either;
- publication preservation must prove old bodies are retained and historical bindings still find the same immutable body/digest metadata;
- `KT_ReturnBound` may use subtyping, but `S_ReturnToCaller` itself must not assume the returned value already satisfies the caller bound;
- `CT_Evaluate` must recover the executing owner's retained dependencies through `OwnerBody` plus registry/code agreement; do not grant arbitrary dependency sets to expressions;
- the empty continuation's subtype premise must ultimately compose with finite-subtype transitivity to derive `MixedWorldSafetyObligation`;
- no theorem may replace `TypedConfiguration` with a weaker ad hoc predicate solely to make preservation provable.


### Preservation-case audit

Audit constructor-specific proofs before accepting a combined preservation theorem:

- `Return` must use operand evaluation soundness rather than asserting the returned value type;
- `Let` and `ResumeLet` must reconstruct the continuation/environment judgments structurally;
- `Capture` must derive active `CallSatisfied` from registry ownership and current-world satisfaction, then derive encoded-domain membership from typed runtime values;
- `Invoke` must use historical-world linkage, not the current world's binding table;
- `ReturnToCaller` must consume `KT_ReturnBound` and subtype transport, not add a dynamic result-bound premise;
- publication must prove body extension and historical-link retention separately from candidate-current-world validation.

A combined theorem proved from a stronger bespoke step relation would not discharge these obligations.


### First-results audit boundary

If `FirstResults.v` checks, audit the result as a finite executable example corpus, not as a substitute for general theorems. The examples legitimately establish the computed outcomes for their closed universe. They do not prove encoder injectivity, all-world domain completeness, projection correctness for arbitrary worlds, or mixed-world preservation.

For the newly authored proof scripts, print assumptions before describing them as mechanized facts. In particular, verify that no unexpected section parameter, classical axiom, or imported opaque assumption enters `finite_types_eqb_exact`, `call_cert_eqb_exact`, `expr_inference_sound`, `body_checker_sound`, `current_call_dependency_satisfied`, or `publication_body_extension`.


### Newly authored general-proof audit

The new general proofs should be audited at three distinct boundaries:

- `generate_call_domain_sound` proves only soundness of members that are generated; do not describe it as bidirectional exact-domain completeness until the reverse implication is proved.
- `semantic_call_okb_sound` proves checker acceptance implies `Selected` plus result bound for the generated domain; it does not prove candidate-world validity or arm-addition monotonicity.
- projection row provenance establishes where emitted binding metadata came from, but does not by itself prove that `resolve` on the encoded key returns that row. General projection resolve soundness still requires key injectivity/uniqueness plus lookup correspondence.

These distinctions should remain explicit in any first paper-results prose.


### Exact-domain and selector proof audit

The new proofs close important model-level gaps but do not erase the implementation trust boundary.

- `generate_call_domain_exact` is about the formal finite runtime-type list and formal subtype closure; production correspondence still requires proving that those represent Telos runtime exact tags and canonical subtype queries.
- `select_arms_selected_least` proves the forward property of the executable selector. Do not claim an iff characterization until the converse is checked.
- the uniqueness clause is uniqueness among candidates satisfying the stated leastness property; it does not replace the separate world-coherence proof for all runtime tuples.
- `route_result_monotoneb_sound` depends on the formal arm-order relation and formal result subtype relation; production route-planner correspondence remains separate.
