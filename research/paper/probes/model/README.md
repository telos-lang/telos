# Finite dispatch and mixed-world reference models

**Status:** source authored; **not executed in this continuation**. No Python
interpreter, unit test, linter, type checker, probe, benchmark, or Coq command
was run while producing the current model sources.

This package contains two deliberately distinct layers:

1. the original metadata-only finite oracle in `core.py`, retained for the
   existing P01-P04 probes and their stable imports; and
2. a Coq-aligned structural model that connects exact call domains,
   semantic-to-resolved projection, checked bodies, certificate-producing
   elaboration, and a send-local mixed-world machine.

Neither layer is the Telos compiler or runtime. Results from these modules must
be reported as reference-model evidence, never as production Telos evidence.

## Architecture

```text
core.TypeGraph / core.DispatchWorld
              |
              v
semantic.ExactCall
semantic.StructuralCallCert
              |
       +------+------+
       |             |
       v             v
 checker       compiler
       |             |
       +------+------+
              v
       projection
              |
              v
      ProjectedWorld
              |
              v
          machine
              |
       +------+------+
       |             |
       v             v
 incremental     scenarios
```

Structural exact calls are the semantic authority. Encoded keys are a
length-delimited lookup projection and are never decoded to recover semantic
facts. This mirrors the current formal development, where invocation safety
uses retained structural call provenance rather than assuming global key
injectivity.

## Files

| File | Purpose |
|---|---|
| `core.py` | Original immutable finite type graph, exact receiver route tables, independent selectors, metadata certificates, sequential publication, and route-key dependency index. |
| `semantic.py` | Structural `ExactCall`, complete finite call-domain generation, canonical research key encoding, and `StructuralCallCert` formation checks. |
| `decisions.py` | Explicit `Accept` / `Reject` / `Unknown` algebra, reason codes, and deterministic work budgets. |
| `projection.py` | Explicit binding metadata and domain-relative projection from semantic arms to immutable resolved rows. |
| `checker.py` | Semantic and resolved checking for Call, Direct, Inline, Absent, and Final assumptions, plus projection-domain collection and full candidate validation. |
| `machine.py` | Typed ANF research syntax, checked bodies, retained code registry, immutable leases, program steps, and atomic abstract publication. |
| `compiler.py` | Tiny raw syntax and certificate-producing elaboration into the checked machine syntax. |
| `incremental.py` | Structural dependency footprints, reverse index, and changed-key selective dependency revalidation with global world/projection checks retained. |
| `generators.py` | Deterministic nested nominal worlds and complete certificate fixtures for bounded differential testing. |
| `mutations.py` | Named adversarial input mutations for domain omission, key collision, route loss, result changes, and binding-metadata corruption. |
| `mutants.py` | Deliberately unsound checker/selector variants used to prove the negative controls distinguish the intended semantics from common shortcuts. |
| `codec.py` | Canonical JSON serialization for semantic worlds, binding metadata, and retained Call/Direct/Inline/Absent/Final dependencies. |
| `shrink.py` | Deterministic greedy reduction of failing model vectors under a caller-supplied interestingness predicate. |
| `scenarios.py` | Canonical old-activation scenario with two sends, a compatible `W1`, and a result-widening candidate. |
| `structural_sweep.py` | Deterministic generated full-vs-incremental differential sweep across six candidate classes per baseline. |
| `trace_vectors.py` | Drives the executable mixed-world model and emits JSON in the offline runtime trace-oracle schema. |
| `linearizability_vectors.py` | Derives P10 abstract world-compatibility sets from structural Call/Direct validation and emits bounded history JSON. |
| `cache.py` | World-aware semantic resolution cache keyed by `(world_id, ExactCall)`, with structural world-ID reuse detection and an intentionally broken unversioned mutant. |
| `handles.py` | Exact-method handles and frozen-family snapshots with distinct frozen-target vs live-nested-send temporal semantics. |
| `proxy.py` | Frozen proxy shapes, live forwarding stubs, retained proxy obligations, and explicit single-/multi-shot live `Proceed` tokens. |
| `retention.py` | Abstract executable-root ownership, dependency lifetime, retired-world retention, and conservative body/world reclamation. |
| `reclamation.py` | Bounded hazard-protected capture-vs-reclamation state machine plus a broken hazard-ignoring reclaimer mutant. |
| `staging.py` | Private candidate staging, structured failure/cancellation/stale outcomes, and one atomic authority-changing publication boundary. |
| `dynamic_boundary.py` | Checked vs trusted dynamic-result boundaries for native/reflective/foreign/serialized producers. |
| `scope.py` | Fixed-universe/type-hierarchy/runtime-type/generic scope diagnostics for P20. |
| `scaling.py` | Deterministic structural scaling matrix with full/incremental work-budget counts, projection-domain size, and controlled refusal. |
| `artifact.py` | Portable research-artifact codec/verifier for checked bodies, registrations, dependencies, schema/size limits, and source-free root reconstruction. |
| `provenance.py` | Per-`Send` obligation-origin extraction and body dependency-completeness audit for the toy compiler. |
| `reification.py` | Canonical exact type/generic/witness/lookup-context descriptors plus a fail-closed projection into the bounded `ExactCall` subset. |
| `test_structural_model.py` | Structural-domain, encoded-domain, budget, projection-provenance, and widening controls. |
| `test_compiler_model.py` | Certificate-producing elaboration and body-result controls. |
| `test_machine_model.py` | One-send coherence, later-send freshness, historical invocation, terminal result, and atomic rejection controls. |
| `test_incremental_model.py` | Full/incremental verdict equivalence, unrelated edits, and metadata-only Direct invalidation. |
| `test_model_artifacts.py` | Canonical codec, deterministic generator, and shrinking controls. |
| `test_mutation_controls.py` | Counterexamples that kill source-order, no-covariance, and trusted-domain mutants. |
| `test_structural_sweep.py` | Small generated differential-sweep controls, including zero-arity routes. |
| `test_trace_vectors.py` | Model-derived trace ordering, world capture, selected arm, rejection, and caller-identity controls. |
| `test_linearizability_vectors.py` | Model-derived compatibility partition plus stale/reject/capture history-shape controls. |
| `test_cache_model.py` | Cold/warm equivalence, cross-world specialization, generic-key separation, world-ID reuse, and stale unversioned-cache controls. |
| `test_handles_model.py` | Exact-handle freezing, frozen-family selection, live resolution, and nested live-send freshness from an old frozen body. |
| `test_proxy_model.py` | Frozen shape/live target forwarding, retained proxy contracts, proxy result bounds, and post-publication `Proceed` controls. |
| `test_retention_model.py` | Public-code ownership, escaped-handle dependency retention, body reclamation, and frozen-world lifetime controls. |
| `test_reclamation_model.py` | Six capture/reclaim interleavings, hazard-protocol safety, live-lease retention, and use-after-reclaim mutant controls. |
| `test_staging_model.py` | Fault-matrix atomicity, cancellation, stale generation, budget exhaustion, recovery, and successful commit controls. |
| `test_dynamic_boundary.py` | Checked dynamic-result subtype/mismatch cases plus explicit trusted-boundary assumption classification. |
| `test_assumptions_model.py` | Direct vs Call, Inline content, Final-family shape, and full/incremental invalidation controls. |
| `test_scope_model.py` | New subtype, hierarchy rewire, runtime exact-type growth, generic growth, and non-guaranteed behavior-identity controls. |
| `test_scaling_model.py` | Domain-cardinality, sparse/dense invalidation, controlled budget refusal, and small-matrix agreement controls. |
| `test_artifact_model.py` | Source-free round trip, schema/size limits, duplicate identities, payload tampering, and dependency-stripping controls. |
| `test_provenance_model.py` | Exact send-origin paths, emitted dependency retention, stripping attribution, and extra optimization-assumption controls. |
| `test_reification_model.py` | Generic-instance/module/variant/proxy identity, generic-environment, witness/context, and complete receiver-domain controls. |
| `fixtures.py` | Original fixed nominal hierarchy used by the metadata probes. |
| `enumerate.py` | Original bounded selector differential enumerator. |
| `history.py` | Original seeded metadata-edit history. |

The original `test_*.py` files remain unchanged. The v2 structural/model tests
listed above are now authored as specification controls for the local validation
pass. **None of them was executed while authoring this continuation.**

## Structural certificate discipline

A structural call certificate stores both:

```text
exact_domain
    = generate_call_domain(
        finite type universe,
        static receiver bound,
        selector,
        static argument bounds,
        generic descriptor
      )

encoded_domain
    = map(encode_exact_call, exact_domain)
```

`StructuralCallCert.formation_errors` recomputes both equalities and rejects
duplicate structural calls or encoded-key collisions. Candidate checking then
performs the semantic selection check and independently rechecks the projected
resolved rows.

A missing route, ambiguous least arm, result widening, malformed domain,
projection mismatch, changed direct target/body, invalidated negative lookup,
or exhausted work budget is non-accepting. Budget exhaustion is `Unknown`, never compatibility.

## Semantic-to-resolved projection

`project_world` takes:

- one valid semantic `DispatchWorld`;
- an explicit table of immutable `BindingMetadata`; and
- the finite set of exact calls that active dependencies require.

For every exact call it selects the semantic arm first, then projects the
selected binding/body metadata. The resulting `ResolvedBinding` retains:

- selected arm identity;
- binding identity;
- body identity and digest;
- optional inline digest;
- exact receiver provenance for the projected row;
- selected arm argument bounds; and
- selected arm result type.

The resolved checker therefore does not need to decode the encoded key to
recover input-domain facts.

## Mixed-world machine

`machine.py` provides the bounded executable counterpart of the current Coq
operational outline.

The expression language contains:

```text
Return operand
Let bound body
Send cert receiver arguments
```

A `Send` evaluates its already-ANF operands and captures the current
`ProjectedWorld` exactly once. The resulting immutable `Lease` stores the
captured world, structural exact call, encoded key, receiver/arguments, and
retained certificate. Invocation later resolves only through that lease's
historical world.

Bodies do not carry an inherited world. A later `Send` executed by an old
body therefore captures the then-current published world. Publication preserves
the current control and continuation and conservatively retains all old bodies.

`ReturnBound` is intentionally not a dynamic type check. The program step
consumes it structurally, matching the formal machine: result safety is meant
to follow from body typing, binding linkage, and the caller certificate rather
than from adding the desired property as a transition premise.

## Certificate-producing elaboration

`compiler.py` is not a Telos compiler. It is a small executable elaborator for
the research calculus.

For every raw `Send`, it:

1. obtains the receiver and argument static types from the local type
   environment;
2. computes the complete finite exact call domain;
3. constructs a `StructuralCallCert`;
4. checks that certificate in the compile-time semantic world; and
5. emits the checked `Send` plus the dependency record.

Thus the research machine can be exercised without treating a producer-supplied
certificate as trusted theorem evidence.

## Exact reification descriptors

`reification.py` adds a structural descriptor layer above the bounded string
`TypeId` model. Exact type identity includes module, nominal constructor,
recursive generic arguments, optional sum variant, and optional generated proxy
identity. Generic environments are owner-qualified maps from binder identity to
exact type descriptors. Rich reified calls may additionally carry witness
evidence and lookup context.

Canonical research identities use the full deterministic structural encoding,
not a hash, so semantic equality does not depend on an assumed collision-free
digest. A deliberately lossy nominal-only key is retained only for negative
controls.

The current `ExactCall` can represent exact receiver/argument identities and
one canonical generic-environment identity. It cannot represent witness evidence
or non-default lookup context. `to_bounded_exact_call` therefore raises
`UnsupportedBoundedProjection` for those cases rather than dropping a semantic
discriminator.

The authored P13 controls distinguish `Box<Int>` from `Box<Text>`, same-spelled
types in different modules, variants, generated proxy identities, owner-qualified
generic environments, and witness identities. A finite receiver-domain fixture
also places both exact Box instances below one static `Box` bound and requires
the generated Call domain to cover both; removing one exact route becomes an
uncovered-tuple rejection.

This remains a representation model. It does not prove that the Telos runtime
can recover these descriptors from actual values, witnesses, proxies, or
execution contexts.

## Portable research artifacts and source-send provenance

`artifact.py` defines a research-only portable artifact for the bounded
calculus. It serializes the semantic world, binding metadata, checked ANF
bodies, code registrations, and retained dependency records. Its source-free
loader has no source/compiler callback and reconstructs authority only after
re-running body typing, body/registration dependency agreement, semantic
candidate validation, projection, and body linkage.

The verifier independently scans executable `Send` syntax and requires every
embedded `StructuralCallCert` to survive in the owning body's dependency set.
It then requires every body dependency to survive in the owning
`CodeRegistration`. Mutation controls deliberately strip those sections,
recompute all SHA-256 integrity fields, and still require semantic rejection.
The hashes are explicitly **not authentication**; an attacker can recompute
them, so verifier correctness cannot be replaced by checksum success.

The artifact format has explicit schema/version and resource limits for byte
size, routes, binding metadata, bodies, registrations, dependency count, and
body-expression depth. Successful load reports zero source fallbacks and zero
compiler invocations by construction of the loader API. This is a research
artifact, not `.telosc`, and does not establish production relocation,
authentication, source isolation, or separate-process behavior.

`provenance.py` walks the toy checked-body AST and records one exact origin row
for each live `Send`, including its expression path and emitted certificate.
This closes the model-level bridge for source sends only. Flow narrowing,
trait/surface proofs, generic inference, reflective constant folding,
optimization-generated Direct/Inline/Absent/Final assumptions, callbacks, and
native code still require independent producer provenance in the real compiler.

## Incremental validation

The structural incremental path keeps two expensive operations global:

- candidate world coherence; and
- projection of the complete active exact-call domain.

Only dependency revalidation is restricted by the changed route-key reverse
index. Call dependencies index every exact receiver/selector in their generated
domain; Direct and Inline dependencies index their exact call; Absent
dependencies index the missing route key itself; Final dependencies index every
exact receiver/selector in their closed family shape so a later specialization
cannot escape invalidation.
This is deliberately conservative. The intended local test is equality
of full and incremental verdict/state over generated histories before any
performance interpretation.

## Optimization assumptions and fixed-universe scope

The structural checker now models five distinct retained assumption classes:

- `Call`: coverage, unique least selection, and result covariance over the
  generated exact domain; selected target/body may change.
- `Direct`: one exact call must keep its binding/body identity.
- `Inline`: Direct identity plus the consumed inline-content digest.
- `Absent`: one exact receiver/selector entry must remain absent.
- `Final`: the semantic arm shape of one selector family across every runtime
  subtype below a receiver bound must remain unchanged.

`Final` deliberately excludes executable body metadata, so body replacement is
not conflated with family closure. `Direct` deliberately ignores inline content
unless an older vector explicitly populated its compatibility field; new
inline-sensitive assumptions use `InlineDependency`.

`scope.py` makes the fixed-core theorem boundary explicit. It diagnoses added
or removed nominal types, subtype-parent rewiring, runtime exact-type-set
changes, and generic-descriptor changes. `enforce_fixed_scope` remains
conservative: any type-graph identity change is `TYPE_UNIVERSE_CHANGED`, and
any generic-descriptor-universe change is `GENERIC_UNIVERSE_CHANGED`. No
open-world revalidation algorithm is claimed.

The authored P20 controls also encode an intended non-guarantee: replacing a
body with observably different behavior of the same declared result type can
remain compatible with a Call-only contract. The bounded theorem preserves the
stated type/dispatch contract, not value-level contextual equivalence,
termination, or application invariants.

## World-aware cache model

`cache.py` models cache transparency for the bounded semantic fragment. Its
correct cache key contains both the immutable `world_id` and the complete
structural `ExactCall`. It also remembers the semantic world associated with
each world ID and rejects reuse of one ID for structurally different worlds.

`UnversionedResolutionCache` is deliberately unsound: it keys only by
`ExactCall`. The authored control warms that mutant in `W0`, then resolves
the same Dog call in compatible `W1`; it returns the stale old arm even though
both worlds satisfy the caller contract. This is the exact P15 distinction
between contract compatibility and cache-resolution equivalence.

The cache model does not yet include evidence/access-context discriminators that
the bounded `ExactCall` type does not represent. Those remain explicit scope
limits rather than implicit cache-key claims.

## Frozen handles and retention

`handles.py` separates three temporal categories instead of treating every
callable alike:

- `ExactMethodHandle` freezes one selected binding and exact body.
- `FrozenFamilySnapshot` resolves through its acquired immutable projected
  world.
- ordinary `machine.Send` remains live and captures the current world at the
  send boundary.

An exact handle invocation deliberately keeps the invocation-time published
root even while entering the frozen old body. Consequently, a nested ordinary
send executed by that old body remains live and can capture a newer world.

`retention.py` models semantic ownership independently of Python reference
counts. Loaded code, exact handles, frozen families, frames/callbacks, and
continuations are represented as owners of body identities, live-send
dependencies, and (when required) historical worlds. Candidate publication is
validated against the union of dependencies owned by reachable roots.

Collection is deliberately conservative: current projected bindings and
retention owners root bodies; only frozen-world owners root retired worlds.
The model can therefore express the P17 sequence "public code unloaded, escaped
handle remains, incompatible update still rejected, handle released, body/world
become reclaimable" without pretending to specify a production GC algorithm.

The bounded extension now also models proxies and `Proceed`, but they remain
outside the Coq core theorem. `proxy.py` freezes the proxy's external stub shape
at creation while each existing stub performs a fresh live target send in the
invocation-time current world. Proxy creation emits one retained Call
certificate per stub; a proxy ownership root therefore keeps those obligations
active even after the code that created it unloads.

`ProceedToken` retains receiver, arguments, and Call contract but deliberately
does not retain a behavior world. Invoking it later starts a fresh live send in
the then-current world. Single-shot is the default; multi-shot must be
explicitly requested. Proxy direct-return results are checked against the
frozen stub result contract before typed consumption.

This proxy model does not implement arbitrary interceptor bodies, generic
continuation substitution, argument-shape rewriting beyond replacement values,
reflective proxy descriptors, weak references, cycles, or native roots.
Separate typing/continuation/retention/formal lemmas are still required before
claiming full P16 soundness.

`reclamation.py` separately models the narrow capture-vs-reclamation race. A
reader first publishes a hazard for the observed current world, then converts
that hazard into a counted lease. A retired world can be reclaimed only when it
has neither hazards nor live leases. The explorer enumerates all six merges of
`protect → pin` with `publish → reclaim`. A deliberate mutant that ignores
hazards admits the concrete use-after-reclaim schedule
`protect(W0) → publish(W1) → reclaim(W0) → pin(W0)`.

This is a sequentially consistent abstract protocol, not a proof of a specific
atomic memory-order implementation.

## Private staging and dynamic trust boundaries

`staging.py` wraps the abstract publication operation in an explicit private
candidate lifecycle. Artifact decode, relocation, body checking, route
formation, guard evaluation, certificate enumeration, reverse-index work,
allocation, initializer staging, generation comparison, and ownership transfer
are modeled as pre-publication stages. Fault injection or cancellation at any
stage returns the original `Configuration` unchanged. The only authority-
changing operation is the final existing `publication_step`.

This does not model real initialization side effects or allocator behavior; it
models the paper's atomic-visibility law and structured outcomes. Budget
exhaustion remains `Unknown`, cancellation is `Unknown`, and a stale
generation is a definite non-mutating rejection.

`dynamic_boundary.py` models the point where an unproved producer returns a
runtime-tagged value to typed code. Checked boundaries resume typed code only
when the exact runtime tag is below the promised result type. A mismatch is
rejected before typed consumption. Trusted boundaries use the separate
`TRUSTED_UNCHECKED` verdict and explicitly set `theorem_covered=False`;
trust is therefore recorded as an assumption rather than mislabeled as a
successful check.

The model assumes runtime tags are truthful. Memory corruption, forged object
layout, FFI ABI validity, and artifact provenance remain outside this bounded
result-boundary model.

## Canonical paper scenario

`scenarios.build_paper_scenario()` constructs source data for the decisive
mixed-world history:

```text
old report body starts under W0
  -> first describe send captures W0
  -> compatible W1 is published
  -> same report activation continues
  -> second describe send captures W1
  -> Dog-specific body can execute
```

The fixture also supplies a `Dog -> Socket` candidate that violates the old
`Text` result contract and should be rejected by candidate validation.

The scenario factory performs only model construction/validation when called;
this continuation did not call it.

## Local validation commands

The following v2 commands are authored entry points for the local validation
pass. They are procedures, **not recorded results**:

```sh
python3 -m unittest model.test_structural_model
python3 -m unittest model.test_compiler_model
python3 -m unittest model.test_machine_model
python3 -m unittest model.test_incremental_model
python3 -m unittest model.test_model_artifacts
python3 -m unittest model.test_mutation_controls
python3 -m unittest model.test_structural_sweep
python3 -m unittest model.test_trace_vectors
python3 -m unittest model.test_linearizability_vectors
python3 -m unittest model.test_cache_model
python3 -m unittest model.test_handles_model
python3 -m unittest model.test_proxy_model
python3 -m unittest model.test_retention_model
python3 -m unittest model.test_reclamation_model
python3 -m unittest model.test_staging_model
python3 -m unittest model.test_dynamic_boundary
python3 -m unittest model.test_assumptions_model
python3 -m unittest model.test_scope_model
python3 -m unittest model.test_scaling_model
python3 -m unittest model.test_artifact_model
python3 -m unittest model.test_provenance_model
python3 -m unittest model.test_reification_model
```

Two additional executable model probes are authored for local acquisition:

```sh
python3 -m model.structural_sweep --start-seed 0 --cases 32 --arity 1
python3 -m model.trace_vectors > /tmp/behavior-world-model-trace.json
python3 -m model.linearizability_vectors overlap-stale-publish > /tmp/behavior-world-model-history.json
python3 -m model.scaling --receiver-depths 1,2,4 --argument-depths 1,2,4 --arities 0,1,2 --arm-counts 1,2,4 --refusal-budget 0
```

The first emits a JSON differential summary and exits nonzero on any baseline
failure or full/incremental mismatch. The second drives the canonical mixed-
world machine and emits the same wire schema consumed by
`runtime/trace_oracle.py`. The third emits structural scaling rows: exact-domain
cells, changed keys, affected dependency indexes, global projection-call count,
and explicit checker `WorkBudget` units for full/incremental validation. It is
not a wall-clock benchmark and intentionally reports projection size separately
because projection remains global. Because that trace is generated from the model, it
is correspondence evidence between research artifacts, not independent Telos
runtime evidence.

The previously documented commands remain the intended entry points for the
legacy P01-P04 model once local testing resumes:

```sh
python3 -m unittest model.test_selector
python3 -m unittest model.test_certificates
python3 -m unittest model.test_transactions
python3 -m unittest model.test_incremental
python3 -m unittest model.test_history
python3 -m model.enumerate --max-arms 3
python3 -m model.enumerate --max-arms 9
python3 -m model.history --seed 314159 --steps 40
```

They are listed as procedures, not recorded results.

## Model boundary

The research model deliberately remains finite and closed over exact runtime
types. It does not implement production Telos parsing, lowering, `.telosc` artifacts,
native code, reflection, proxies, production cache storage/eviction,
garbage collection, object-layout migration, runtime type creation, arbitrary
structural types, or the real concurrency/memory model.

The structural model also retains the current bounded route representation:
semantic entries are keyed by exact receiver and selector. Receiver-first
effective-route composition from the full Telos language remains a production
and richer-model correspondence obligation.

The Python model can provide bounded executable evidence for selection,
certificate completeness, projection, abstract publication, mixed-world
execution, mutation controls, and incremental locality. It cannot establish
that the Telos compiler emits complete dependencies or that the Telos VM
implements these transitions.
