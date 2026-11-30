# Behavior-World Refinement: Verification and Results Plan

**Status:** proposed evaluation plan; no tests, experiments, benchmarks, or builds have been run for this plan.

This plan evaluates the claim that live typed dispatch can expose a newly published route to the next send while preserving every static contract carried by loaded code. It is for a future implementation and paper. The current VM does not implement immutable dispatch worlds or publication-time contract validation.

## Semantic basis and scope

The design target is `docs/work/history/buildwork/ratified/route-sets.md`, especially WORLD-IMMUTABLE, WORLD-ATOMIC-PUBLISH, WORLD-SEND-LATEST, WORLD-ONE-SEND, WORLD-STATIC-COMPAT, WORLD-METHOD-FROZEN, and WORLD-PROXY-SHAPE. These laws are ratified within the future buildwork proposal; the document says they do not describe current VM behavior. The runtime details are in `docs/work/history/buildwork/arch/typed-dispatch/dispatch-worlds-and-runtime.md`, particularly §§5, 9, 11–13, 38–44, and 86–92. `docs/work/history/buildwork/arch/typed-dispatch/current-implementation-map.md` records the implementation gap: current method authority is mutable class dictionaries and `VM::world_version` is a cache invalidation epoch.

The experiment should cover behavior evolution, route contracts, and dispatch assumptions. It should not claim object-layout migration, heap-state transformation, termination preservation, contextual equivalence, or version consistency. A mixed-world stack is an intended execution: an activation may have been entered through an older exact method handle while its later nested sends capture newer worlds.

## Questions and planned experiments

| ID | Question | Planned evidence |
|---|---|---|
| E1 | Does a compiler-produced `Call(T,s,A,R)` certificate describe every exact receiver and argument tuple admitted by the static call domain? | Exhaustive comparison in the finite model and differential checks against the runtime reference selector. |
| E2 | Does publication admit useful route changes and reject every candidate that breaks a loaded obligation? | A fixed compatibility matrix, plus generated candidate worlds over small finite universes. |
| E3 | Can every send capture one coherent world while nested sends observe the newest publication? | Deterministic interleaving cases at argument evaluation, after capture, and during an outer activation. |
| E4 | Can code loading and world publication race without dropping a live dependency? | Barrier-controlled transaction schedules and stress histories with a linearizable state log. |
| E5 | Do caches preserve the uncached selector result under world changes and generic specialization? | Cold, warm, negative-hit, eviction, and post-publication equivalence cases. |
| E6 | Do frozen methods, proxies, generic descriptors, and old bodies retain exactly the obligations and behavior they promise? | Cross-world reflection and activation scenarios with exact identity records. |
| E7 | Is the mechanism useful and affordable in practice? | Repository/history replay, update admission rates, publication latency, retained memory, and send overhead. |

All rows are planned. E7 requires the immutable-world implementation and is not a present result.

## Certificate contract under evaluation

For a checked call, `Call(T,s,A,R)` names the exact selector `s`, receiver type/domain `T`, argument type vector `A`, and promised result bound `R`. The finite model enumerates the exact runtime receiver/argument tuples in that domain. For each tuple, a valid certificate records that the effective route in the captured world has a total, unique least admitting arm and that the selected arm's result type is a subtype of `R`. The certificate also names the generic descriptor `G` and conformance evidence when those inputs can affect selection.

The model uses a finite nominal hierarchy and a closed set of exact ground runtime types. Route behavior remains open to additions and replacement within that universe. Conditional applicability is a total decidable predicate over the finite receiver specialization, selector, generic descriptor, and evidence domain. A validator result of `Unknown`, an exhausted budget, or malformed evidence rejects the candidate; no such outcome is converted to `true` or `false` by assumption.

Loaded-code assumptions include `Call` coverage/result certificates, route coherence, selector availability, finality and sealed-hierarchy facts, conditional applicability, stable trait witnesses, and exact direct-binding assumptions. A direct-binding assumption records the exact arm or method identity, executable binding identity, and body digest. If compiled code inlines a body, the assumption also records the inline body digest. A changed target or body invalidates that assumption even when the signature is unchanged. A call relying only on `Call(T,s,A,R)` may accept a changed body if all its semantic obligations still hold.

The live dependency registry retains assumptions while compiled code remains loadable or executable. A frozen `Method` pins the exact acquired body; it does not remove the body's loaded assumptions while that body can run. Sends made by that body remain live and are checked against the registry like other sends. A proxy retains its creation-time exposed shape; its live target behavior remains subject to the shape and call certificates held by the proxy.

## Acceptance cases

The implementation suite should make every case below an executable, named regression. “Accept” means the candidate becomes current in one publication step. “Reject” means the old state remains the sole authority and remains usable.

| Case | Initial world and obligation | Candidate or schedule | Expected result |
|---|---|---|---|
| A1: covariant specialization | `f(Expr) -> Text`; loaded `Call(T,f,(Expr),Text)` | Add `f(HtmlExpr) -> HtmlText`, with `HtmlExpr <: Expr` and `HtmlText <: Text` | Accept; a later old call with an `HtmlExpr` selects the new arm and returns within `Text`. |
| A2: result widening | Same call certificate | Add `f(HtmlExpr) -> Socket`, where `Socket` is not a subtype of `Text` | Reject before visibility. |
| A3: lost coverage | Loaded call is covered by an `Expr` arm | Remove or narrow the only arm so an admitted exact tuple has no arm | Reject. |
| A4: incoherent overlap | Loaded route is coherent | Add two incomparable arms that both admit one exact tuple and have no meet arm | Reject as a candidate invariant failure; runtime must not tie-break. |
| A5: useful disjoint route | Loaded `Call` domain excludes a newly added exact type | Add an arm on that disjoint region | Accept if global coherence, visibility, and other assumptions remain valid. |
| A6: covariance through a meet | Existing overlapping arms have a valid least meet arm | Add a route change whose selected least arm remains unique and result-bounded on every certified tuple | Accept; check all tuples, not source declaration order. |
| A7: unknown conditional | A call certificate depends on a decidable condition in the fragment | Candidate introduces a condition whose evaluator returns `Unknown` or exceeds its budget | Reject; record the undecidable dependency and preserve the prior world. |
| A8: condition changes outside domain | A conditional member is used only for one finite receiver/generic region | Change applicability on an unrelated region | Accept only when the dependency index proves the changed region disjoint from every active certificate. |
| A9: final entry | Loaded code carries `Final(C,s)` | Add, replace, or conditionally shadow the final entry | Reject or require prior controlled invalidation; no silent publication. |
| A10: exact direct binding | Code directly calls exact binding `b` | Replace `b` with `b2` while preserving its selector and signature | Reject while the exact-binding assumption is active. |
| A11: inlined body identity | Code embeds body digest `h1` | Publish same method identity with body digest `h2` | Reject or invalidate/recompile the dependent image before publication. Matching signatures do not satisfy the body-identity guard. |
| A12: stable arm, changed body, indirect call | Loaded code has `Call` but no direct or inline assumption | Replace implementation while preserving coverage, unique least arm, and result bound | Accept; subsequent live sends use the new world's exact binding. |
| A13: nested mixed-world send | Outer activation entered under `W0` | Publish compatible `W1` before the body issues a nested send | Outer in-flight send remains on its captured world; nested send captures `W1`. |
| A14: publication during argument evaluation | `W0` is current when the call expression begins | An argument expression publishes `W1` before outer target resolution | Outer send captures `W1` after all argument expressions. |
| A15: publication after capture | Outer send has captured `W0` | Publish `W1` before route selection/helper completion | All behavior-sensitive steps of that outer send use `W0`; helper recapture is forbidden. |
| A16: exact generic descriptor | A generic route has two ground instantiations with different selected arms | Reuse receiver and argument classes but vary exact `G` or conformance evidence | Selection and cache entries distinguish the instantiations; each dynamic inference computes `G` once per route family. |
| A17: incomplete generic reification | A runtime value lacks an exact descriptor required for the certificate | Attempt typed route selection | Reject/raise the specified boundary error; never substitute a coarser nominal class as proof. |
| A18: fixed proxy surface | Proxy is created with exposed shape `S` | Target world adds an otherwise compatible public member outside `S` | Accept only if the proxy still exposes exactly `S`; new target calls use the captured invocation world. |
| A19: proxy contract violation | Proxy carries `Call(T,s,A,R)` for a declared surface member | Candidate changes that member's result or removes coverage | Reject. |
| A20: frozen method | A `Method` captures binding `b` in `W0` | Publish `W1` replacing its live route binding | Frozen invocation still uses `b`; sends inside its body capture `W1` and must satisfy its retained certificates. |
| A21: frozen family snapshot | Family captures arms and exact implementations in `W0` | Add a new arm in `W1` | Old family enumerates its `W0` snapshot; newly captured family sees `W1`. |
| A22: negative cache | A selector/arm miss is cached in `W0` | Publish `W1` adding a matching selector or route | The `W0` miss cannot satisfy a `W1` lookup; the new send sees the new entry. |
| A23: cache equivalence | A route call has cold, warm, and evicted cache paths | Vary world, runtime argument types, exact `G`, and evidence | Every path selects the same exact binding/result/failure as the uncached reference selector for that captured world. |
| A24: assumption-registration race | Publisher validates against registry epoch `e` | Concurrent loader commits code with a restrictive certificate before publisher commits | Publisher's compare-and-publish fails and revalidates against the new registry, or loader observes the new world and refuses to load; no certificate is missed. |
| A25: world-publication race | Two candidates are validated against the same base state | Commit both in adversarial order | At most one CAS wins; loser rebases and revalidates or rejects. No candidate overwrites an intervening publication. |
| A26: failed candidate atomicity | Current state is `(epoch, W, registry)` | Candidate fails coherence, budget, exact-binding, or compatibility validation | The full prior tuple remains current; no class map, cache authority, registry entry, or epoch is partially changed. |
| A27: stale generated code | Loaded artifact carries a call certificate and exact body identity | Artifact relocation or executable binding disagrees with the certificate | Load or publication rejects before code becomes callable. |
| A28: source-free parity | A source build and its `.telosc` artifact encode the same finite world | Load one from source and one from artifact | Route contracts, selected arm, compatibility verdict, proxy shape, and frozen handles agree. |

## Planned method and data generation

The finite reference generator should enumerate nominal subtype DAGs up to a declared bound, selector entries, argument arities, arm domains, result types, conditional truth tables, and loaded certificate sets. It should discard invalid initial worlds only through the independent well-formedness checker. For each valid initial world it generates one-step candidate edits: add, remove, narrow, widen, replace, change a condition, alter finality, alter a witness, alter a proxy shape, or corrupt a binding relocation.

For every generated candidate, compare three independently implemented results:

1. The reference semantic predicate `World ⊨ Dependencies` over the finite denotation.
2. The production candidate validator.
3. A cold static recheck of each loaded call domain against the candidate world.

The required soundness direction is: **validator accepts ⇒ every active certificate remains true under the reference semantics and cold recheck**. Completeness is secondary. Conservative rejection is recorded as a precision cost, not mislabeled as a soundness defect.

For accepted worlds, enumerate all certified receiver/argument tuples and compare uncached route resolution, cached route resolution, and direct-binding execution where guarded. A run is invalid if the route kernel or a cache hits an undecided type relation and treats it as a positive or negative result.

## Atomic state and publication protocol

The registry and world must publish through one versioned state record, conceptually:

```text
BehaviorState {
  publication_epoch,
  current_world_id,
  current_world,
  loaded_code_registry,
  active_dependency_index
}
```

The epoch is a serialization/CAS token, not a semantic subtype or ordering relation between worlds. Loading code commits the executable image and its dependencies together. A world candidate validates against one captured `BehaviorState`; commit is a compare-and-publish of the complete state. If another loader or publisher changes that state first, validation retries against the new state. Code cannot execute before its obligations are registered. Publication cannot observe a world without the code registry paired with it.

E4 should use deterministic barriers at each protocol boundary, then randomized stress schedules. Each history is checked against a sequential specification that serializes whole code-registration and world-publication transactions. Record the linearization point, base epoch, retry count, validation inputs, and final current tuple. A stress pass without a linearizability checker is insufficient evidence.

## Evidence and result schemas

Store machine-readable results as JSON Lines or an equivalent typed format. Every record must identify the implementation revision, model revision, generator seed, case ID, and whether the result is `planned`, `executed`, `passed`, `failed`, or `inconclusive`.

**World transition record**

```json
{
  "case_id": "A24",
  "base_epoch": 11,
  "base_world": "opaque-id",
  "candidate_digest": "sha256:...",
  "changed_keys": ["class/selector/route"],
  "registry_digest": "sha256:...",
  "active_certificate_ids": ["cert-..."],
  "validator": "accept|reject|unknown",
  "reason_codes": [],
  "commit_epoch": 12,
  "linearization_event": "event-...",
  "old_state_unchanged_on_reject": true
}
```

**Call observation record**

```json
{
  "site": "module/callsite",
  "certificate": "Call(T,s,A,R)",
  "captured_world": "opaque-id",
  "receiver_type": "ExactTypeId",
  "argument_types": ["ExactTypeId"],
  "generic_descriptor": "ExactDescriptorId",
  "selected_arm": "StableArmId",
  "binding_id": "ExecutableBindingId",
  "body_digest": "sha256:...",
  "cache_path": "cold|hit|negative-hit|evicted",
  "result_type": "ExactTypeId",
  "result_within_contract": true
}
```

**Performance summary** must report warm and cold send overhead against the same baseline build, confidence interval and sample count; publication p50/p95/p99 by changed-key count and active-certificate count; candidate bytes and peak memory; retained old-world bytes and collection latency; and the runtime/toolchain/hardware configuration. Include both one-arm sends and multi-arm sends. Report publication retries separately from validation cost.

**History-replay summary** must identify each source revision pair, the semantic edit classifier, changed behavior keys, active dependencies, result (`accepted`, `rejected`, `requires-recompile`, `outside-model`), validation time, and a manually reviewable explanation. Deduplicate mechanical edits and count one logical behavior change once.

No result field may be filled from a proposal, expected value, or synthetic oracle. Preserve raw traces and failed cases.

## Planned empirical corpus and comparison

1. Replay method-level changes from Telos package history after the implementation is usable. Include route additions, body replacement, removal, conditional change, trait-witness change, finality, and module load. Manually adjudicate a sample of classifier outputs.
2. Construct an external method-addition sample from Julia package histories only as a shape/prevalence comparison. Do not present Julia updates as type-safe Telos updates without mapping their types and behavior explicitly.
3. Compare admission against three baselines: reject every changed behavior key; accept every ABI/signature-compatible edit; and rebuild/retypecheck every affected module. Report correctness and update coverage separately.
4. Measure capture overhead, route dispatch overhead, publication validation scaling, and old-world retention. Measure candidate validation versus changed keys and dependent certificates; test whether reverse dependency indexes avoid scanning unaffected code.

Use warmup, repeated process-level samples, fixed compiler flags and pinned hardware. Report effect sizes and confidence intervals. Do not use the general VM benchmark suite as a proxy for route-heavy behavior: include a small, named benchmark family that exercises one-arm sends, polymorphic arms, nested sends, publication, and retained frozen handles.

## Falsifiers and decision thresholds

The core thesis is falsified by any reproducible accepted candidate that makes a previously certified typed send miss, choose an ambiguous arm, or return a value outside `R`; by any stale helper/cache path that observes mixed worlds within one send; or by a load/publication history that publishes code without its dependency record or publishes a candidate without validating a concurrently committed record.

The proposed theorem is falsified by a counterexample in the declared finite fragment to preservation or no-stuck dispatch under the stated validator, including cases with a nested publication between sends. A Lean proof that assumes candidate satisfaction as an input rather than deriving it from the executable validator does not count as evidence.

The practical research direction should be reconsidered if the method-history corpus admits fewer than half of well-formed method-level changes that preserve the observed source-level call contracts, or if per-send world capture adds more than 5% to representative warm-send time after world leases and cache keys are engineered. These are proposal thresholds, not measured results. A threshold miss is reported; it does not justify changing the corpus or the metric after observation.

The main novelty claim should be withdrawn if a close reading of UpgradeJ, Juliette, or another prior system establishes the same combination of explicit loaded call-domain obligations, latest-world capture at each send, and safe selection of newly added runtime-specialized arms in already-loaded code.

## Threats to validity

- **Model coverage:** a finite closed nominal hierarchy cannot support unrestricted class loading. It isolates route evolution while preserving a sound finite decision problem; it does not prove the full open-hierarchy implementation.
- **Certificate coverage:** an omitted optimizer or reflection assumption can make a correct checker irrelevant. Audit compiled bytecode, inlining products, frozen handles, proxies, negative lookups, and trait witnesses against emitted dependency records.
- **Type identity:** a correct route proof can fail if runtime descriptors collapse distinct generic instantiations. Require exact descriptor tests and artifact round trips.
- **Implementation agreement:** a Lean/reference model and Rust validator may share an incorrect assumption. Differential selection, independently generated finite worlds, and hand-audited counterexamples reduce this risk.
- **Corpus selection:** repository history is small and self-selected. Report corpus boundaries and include a separate external sample without treating it as representative of all live systems.
- **Concurrency:** deterministic interleavings establish protocol cases; stress testing alone cannot prove linearizability. State the synchronization model and use a history checker.
- **Performance:** synthetic dispatch mixes can overstate or understate the benefit. Publish benchmark source, workload, machine configuration, and raw samples.
- **Retention:** memory held by active frozen handles may differ from normal application workloads. Report the number and lifetime distribution of retained worlds and exact code bodies.

## Required final evidence table

The paper's results section should end with one row per claim: claim ID, artifact, method, number of cases or samples, result, confidence/uncertainty, failures, and link to raw evidence. Every number must be traceable to a raw record. Mark unfinished work `not run`; do not upgrade a planned case to a result based on source inspection or a proof sketch.
