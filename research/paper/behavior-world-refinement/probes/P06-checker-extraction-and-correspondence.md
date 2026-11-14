# P06 — Checker extraction and implementation correspondence probe

**Probe status: UNAVAILABLE.** This packet defines how to connect a future proof-assistant checker to portable certificates and the Telos runtime. No extraction, checker execution, build, test, or syntax check has been performed.

## Question

Can a finite executable checker be shown to validate the same call domains, selected bindings, and active dependencies that the compiler and VM use, while ensuring that `Unknown` or missing evidence rejects publication?

`BehaviorWorldSeed.v` still demonstrates a table-level checker, while `FiniteDispatchCore.v` now supplies an explicit finite semantic source for type bounds, exact call tuples, route arms, and least selection: each finite key resolves to one binding, the binding result is checked against the certificate bound, and all registered obligations are checked before publication. The main risk is the boundary between that model and production data. A correct proof over integers is not evidence that a serializer, compiler, runtime reifier, route kernel, inline cache, or atomic publication protocol has the same meaning.

## Objects requiring a representation relation

Define explicit encode/decode relations for each row below. Do not compare pretty-printed names or transient addresses.

| Formal object | Production counterpart | Correspondence obligation |
|---|---|---|
| Exact finite type tag | Canonical runtime type descriptor | Distinct ground instantiations that change arm admission remain distinct after artifact load and VM reification. |
| Finite call key | `(receiver specialization, exact selector, argument tags, G, evidence, access context)` | Key encoding is injective over every discriminator used by applicability and route selection. |
| `Call(T,s,A,R)` | Compiler-emitted static call certificate | Every admitted runtime tuple is represented; result bound matches semantic call typing. |
| Route arms and specificity | Effective route set and shared selector | Runtime exact winner equals the formal unique least arm for the same world and exact inputs. |
| Executable binding ID | World-owned stable method/arm relocation | Selected arm invokes the exact target identity from the captured world without selector recovery. |
| Body and inline digest | Executable body identity, inlining metadata, direct-call guard | Body-only replacement invalidates every old direct/inline assumption that embeds that body. |
| Active dependency registry | Loaded artifact/code registry plus frozen-handle roots | Every code body that can execute has its dependencies registered for the whole reachable lifetime. |
| `world_id` and epoch | Published world identity and registry/world CAS stamp | World ID is opaque; epoch serializes state changes and is never interpreted as semantic compatibility. |

The formal call domain is `Q(T,s,A)` over a finite exact universe. The primary proof obligation is **domain completeness**: the compiler's certificate encoder includes every receiver/argument specialization admitted by `T` and `A`, including generic descriptors and conditional evidence. A finite list generated from current class tables is incomplete for a theorem quantifying over an open future hierarchy. The theorem must therefore state the closed-world fragment or prove an open-world rule that covers future types.

## Checker interface to specify

Use a total result type that distinguishes success, semantic rejection, and lack of proof:

```text
Decision = Accept(checked_dependencies, checked_world_identity)
         | Reject(reason_codes)
         | Unknown(reason_codes)
```

Required invariants:

1. Only `Accept` can enter the atomic publication transaction.
2. A missing route, non-unique least arm, result outside `R`, finality violation, changed direct target, changed inline body, stale relocation, malformed descriptor, exhausted budget, and unknown condition have structured non-accepting results.
3. Positive, negative, conditional, generic-inference, proxy, trait, and exact-binding dependencies use their canonical semantic identities. Cache hits cannot manufacture proof evidence.
4. The checked result is bound to both candidate-world identity and active-registry epoch. If either changes before commit, the result is stale and must be recomputed.
5. Code registration checks the new code and its obligations against the current world and commits both together. World publication checks the full retained registry and commits the new world, epoch, and registry snapshot together.

An implementation may use a lock rather than a lock-free CAS. Its contract is the same: code registration and publication must linearize against one nominated state. A candidate validated against epoch `e` cannot commit after a competing registration changed the active dependency set at `e+1` unless validation is repeated.

## Planned proof and comparison procedure

### 1. Specify the independent denotation

Write a small reference interpreter for the bounded route semantics that enumerates exact call keys directly from type denotations. It should compute receiver-first effective routes, conditional applicability, fixed generic instantiations, argument admission, and the unique least arm. It must not call the candidate checker or reuse its key construction.

### 2. Prove checker soundness and finite completeness

For each finite certificate, establish:

```text
checker(W, cert) = Accept -> referenceSatisfies(W, cert)
referenceSatisfies(W, cert) -> checker(W, cert) = Accept
```

The second direction applies only when the finite relation is decidable and the budget is sufficient. With budgets, `Unknown` is permitted and is a completeness loss. No theorem may coerce `Unknown` to `Accept`.

The resolved-row seed's `forallb` lemmas cover checking every projected key. `FiniteDispatchCore.v` authors executable candidates for the finite subtype relation, `Q(T,s,A)` generation, arm admission, unique-least selection, result monotonicity, and finite ambiguity checks. `SemanticProjection.v` now adds structural exact-call key encoding, a domain-relative semantic-world projection, explicit arm-binding-to-body metadata, projected certificate domains, and a projected checker that deliberately reuses the semantic `subtypeb` relation. Proofs are still needed for key injectivity, fixed-universe equality exactness, projection soundness/completeness, and call-check correspondence through the registry, plus receiver-first route composition, conditional guards, generic evidence, artifact relocation, and production direct-binding identity.

### 3. Connect source typing to the portable record

Prove or independently audit that algorithmic call typing produces exactly the `Call` record that is serialized. Round-trip the record through the `.telosc` encoder/decoder, validating bounds, stable IDs, version tags, complete dependency lists, and digest algorithm identifiers. Artifact loading rechecks semantic certificates; it does not infer routes from runtime method dictionaries.

Use corrupted-artifact controls: remove one domain member, widen `R`, swap a binding relocation, delete a direct-binding dependency, alter an inline digest, truncate the dependency list, and replace an exact generic descriptor with a coarser class descriptor. Every mutation must reject or produce a differential counterexample.

### 4. Compare candidate validation with rechecking

For each candidate generated over small finite worlds, compare:

- proof-assistant checker result;
- independently implemented reference satisfaction;
- production candidate validator;
- a cold semantic recheck of each old call under the candidate;
- route selection with caches disabled.

Required soundness direction: production `Accept` implies reference satisfaction and cold recheck for every active dependency. False rejection is classified as conservative imprecision. A mismatch in the soundness direction is a release blocker for the system claim.

### 5. Verify transaction binding

Log one state record containing publication epoch, current world ID, code registry, active dependency index, and candidate base ID. Force code registration and world publication to race at each boundary. The commit succeeds only if the whole validated state still matches. Compare histories with a sequential reference specification. This checks correspondence between proof assumptions and atomic implementation; it does not prove all hardware memory-model behavior without a separate synchronization argument.

## Exact target and inline body controls

Direct binding is a target identity claim. A certificate should identify the exact method/arm identity and executable binding that the compiled instruction invokes. If the code embeds a body, its inline digest is also part of the obligation. Replacing the same selector entry with a body that has an equal signature must still fail that exact assumption.

Conversely, a general `Call(T,s,A,R)` certificate need not forbid body replacement when the code performs a live send and the candidate still has total, unique selection with result subtype `R`. The test corpus must distinguish those code shapes. If every call is treated as direct, the checker will be sound but may reject most useful changes; if none is treated as direct, compiled assumptions can be invalidated.

Frozen methods add a lifetime case. A frozen handle invokes its captured body identity after publication. The old code's nested sends remain in the active dependency registry as long as the handle can activate that body. Releasing a frame does not retire a dependency still reachable through a frozen handle. Once neither active frames nor frozen handles can reach code, registry removal may be allowed; that lifecycle is not in the seed and needs a reachability proof in the runtime.

## Extraction options and trust boundary

Two routes are available:

1. **Proof assistant extraction.** Extract the executable finite checker to OCaml and compare it with a separate reference implementation. This avoids hand-porting Boolean logic but still trusts the extraction mechanism, OCaml compiler/runtime, serialization, identity decoding, and the final call into the VM. Extraction is not an end-to-end proof of the Rust publication path.
2. **Cross-language refinement.** Keep the production validator in Rust and prove a representation/refinement theorem between its accepted/rejected outcomes and the Rocq definition. This needs a maintained formal model of relevant Rust data transformations and concurrency protocol. Property-based differential tests are useful controls, but do not replace this proof.

The project should not describe option 1 as a verified Rust checker. If only differential testing is practical, call the checker a proof-derived reference oracle and state that the production implementation correspondence remains empirical.

## Pass, fail, and unavailable criteria

| Outcome | Criterion |
|---|---|
| **Pass** | All accepted production candidates agree with the formal checker, independent oracle, and cold recheck; generated portable certificates round-trip without losing assumptions; stale epochs force retry; negative controls reject; exact binding and inline digests are checked at the activation path. |
| **Fail** | Any accepted candidate violates one active `Call`, `Direct`, `Final`, `Conditional`, `Surface`, or proxy obligation; any test demonstrates key collision or omitted dependency; a stale validation commits after registry/world state changed. |
| **Unavailable** | No stable canonical identities, complete code registry, portable certificate schema, exact runtime type descriptors, or atomic publication boundary exists. The conclusion is “correspondence not established,” not “tests pass.” |

## Evidence record

For each probe case, retain the seed and generated worlds, source and artifact certificate bytes, codec version, implementation revision, formal world/certificate digests, registry epoch, production/reference verdicts, recheck result, selected arm and binding, cache state, reason codes, and raw race history. Include counts of accepted, rejected, unknown, and mismatched candidates. Preserve counterexamples with minimized world, dependency, and call-domain records.

Status of this packet: all procedures are planned. No checker, extraction, artifact round-trip, differential comparison, race, or implementation test has been run.


### Shared result relation

The semantic kernel, projected resolved rows, and `BehaviorWorldSeed.call_cert_okb` now use the same executable finite nominal subtype decision procedure, `subtypeb`. This removes the earlier unsound temptation to encode nominal subtyping as numeric ranking.

The remaining implementation-correspondence obligation is to show that the production subtype query represents the same canonical finite relation for the theorem fragment, and that candidate publication cannot swap that relation mid-history. The formal seed now enforces the latter with `finite_types_eqb`; its exactness theorem remains to be checked.


### Body/link representation correspondence

The formal resolved binding now contains the selected input-domain metadata needed by the executable code/body linker: exact receiver bound for the projected row, selected arm argument bounds, declared result, binding identity, body identity, body digest, and optional inline digest. Production correspondence must show that these are the same properties consumed by the actual activation/link path.

The formal linker is deliberately stronger than a name/signature lookup. An implementation comparison must detect at least: missing body relocation, duplicate/reused immutable IDs, digest mismatch, argument-domain narrowing by the executable body, body-result widening relative to the binding result, and inconsistent metadata for repeated rows with the same binding identity.
