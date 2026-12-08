# Exact no-op root check — freshness and authority analysis

Status: **SOURCE-PROVEN / ARCHITECTURE DECIDED; NO IMPLEMENTATION**

Date: 2026-12-07

## Question

Can `BuildAction::Check` avoid root semantic capture entirely when the current package, target, producer and dependency authority exactly match a previously successful compilation?

This analysis separates:

1. **build -> check**: a prior package artifact exists;
2. **check -> check**: the only prior success was another check-only invocation.

## Existing exact-fresh build proof

`IncrementalBuilder::build_inner` already implements a fail-closed exact-fresh path.

It:

1. opens and locks the package state directory;
2. reads the current generation manifest for the profile;
3. scans package source and computes per-module fingerprints plus a whole-source digest;
4. computes current producer fingerprints;
5. computes a build key over package identity/profile, sources, producer families and dependencies;
6. requires exact build-key, producer and module-fingerprint equality for `is_exact_fresh`;
7. reads the content-addressed prior artifact object;
8. verifies its content digest;
9. invokes the caller's artifact validator;
10. only then returns `Disposition::Unchanged`.

The manifest itself is not authority.

### Build-key inputs

Current `compute_build_key` includes:

- package name;
- package namespace;
- package version;
- profile;
- whole source digest;
- every sorted source-module path/content digest;
- producer fingerprints: frontend, semantic, lowering, container, shared;
- each dependency name;
- exact dependency artifact digest;
- dependency interface digest.

For package builds, the request additionally synthesizes:

- `@universe`: exact Universe artifact + interface digest;
- `@configuration`: digest covering normalized package graph, toolchain configuration, compilation configuration, selected target, target entry, realized source entry and presentation option;
- each realized dependency package exact artifact + interface digest.

The profile is derived from compile mode plus a target digest covering target identity/entry and realized source entry.

`BuildAction` and the output destination are not themselves part of this semantic/configuration identity. Therefore a build and check of the same package target can share the same underlying input authority.

## Producer-family refinement

The existing full artifact build key is intentionally broader than semantic freshness.

Producer semantics state:

- Frontend: invalidates all products.
- Semantic: invalidates semantic products and below.
- Shared: invalidates all products.
- Lowering: reuses semantic products; invalidates executable products.
- Container: reuses all products; re-encodes the container.

The incremental engine already treats frontend/semantic/shared mismatch as hard semantic cold, while lowering-only and container-only changes are eligible for relowering/reassembly.

Therefore an exact **semantic check** freshness oracle should require:

- frontend equality;
- semantic equality;
- shared equality;

and should not reject semantic freshness merely because lowering or container producer fingerprints changed, provided the prior semantic artifact still admits successfully under the current reader, authority set and validation limits.

The current full build `BuildKey` may be retained as a conservative first implementation, but the architectural target is a semantic freshness key/policy rather than making check depend on downstream producers.

## Can a prior successful build authorize a check?

**Yes, with existing trust semantics.**

A prior build can authorize a later exact check when all current semantic inputs match and the prior object is independently admitted.

The existing package validator:

- parses and authenticates artifact bytes;
- loads/admit the package against the exact current Universe and dependency artifact slices;
- checks package capabilities required by the caller;
- checks artifact source provenance against the generation manifest;
- preserves special canonical testing-framework compiler-receipt rules.

A successful prior build necessarily passed the same package semantic error gates before artifact publication. With exact current source/config/dependency/semantic-producer authority and successful current artifact admission, rerunning semantic analysis cannot add information to the check result.

For check freshness specifically, executable capability need not be required. A validated compiler-only package artifact is sufficient semantic authority; a full executable artifact is also sufficient.

### Conservative dependency rule

The safe initial check freshness rule should retain exact dependency artifact identity, not interface digest alone.

The root semantic checker can depend on admitted semantic/query products that are not represented by the module-world interface digest. Narrowing dependency authority later would require an explicit semantic dependency digest/contract.

## Does check already have the information needed?

**Architecturally yes; the current API does not thread it.**

Archon's `Builder` already has:

- the resolved package graph;
- selected target;
- exact built dependency artifacts/digests;
- loaded Universe;
- package state directory via `package_state_dir(...)`;
- compilation configuration.

The check plan contains the same normalized package/target/source authority used by build planning.

However:

- `check_package()` currently accepts only plan, Universe and limits;
- it does not accept a state directory;
- it does not invoke the incremental freshness coordinator;
- it always realizes the graph and captures the root package.

The missing piece is factoring the existing freshness logic into a reusable probe/oracle, not discovering new authority.

## Can a prior successful check authorize another fresh-process check today?

**No.**

The current check path:

```text
check_package()
  -> check_package_from_resolved_graph()
  -> capture_resolved_graph()
  -> map(|_| ())
```

returns `Result<(), ...>` and publishes no root generation, artifact, semantic cache object or trusted durable receipt.

Therefore a second process has no independently admissible proof that the previous check succeeded.

A package-local unsigned file containing “this input key was green” is **not acceptable** under the existing cache trust model.

Existing Telos decisions explicitly require:

- persistent unsigned cache claims do not confer trust;
- a manifest/digest-bound serialized receipt alone is not authority;
- cross-process no-op must retain full admission unless trusted durable provenance is ratified.

## Why a lightweight unsigned check receipt is rejected

A record such as:

```text
semantic_key = ...
status = success
```

could be modified or fabricated inside disposable package state. Hashing the record does not solve the problem because an attacker who can modify it can recompute an unkeyed hash.

Current exact-fresh builds avoid this by independently validating the content-addressed package artifact and threading a process-local typed validation receipt.

Any check->check skip must preserve an equivalent trust boundary.

## Existing compiler-only artifact as a possible check cache

Telos already has a compiler-only package `.telosc` format carrying:

- ModuleWorld;
- SemanticWorld;
- QueryImage;
- Metadata;
- optional semantic attributes/presentation/test catalog.

`load_package_telosc_from_slices` admits compiler-only artifacts; executable capability is separately exposed by `LoadedPackageArtifact::is_executable()`.

This makes a compiler-only artifact a plausible durable semantic authority object for check->check reuse.

However the current writer is **not a free semantic receipt**. `project_package_sections` invokes `ProgramCompiler::project_analyzed_for_package_image` to obtain semantic metadata before encoding the compiler-only container. That may introduce substantial lowering/projection work.

Therefore check->check cache publication must not be adopted blindly. Its first-check publication cost must be measured, and ideally compiler-only semantic cache projection should avoid executable/lowering work that is irrelevant to future checking.

A check cache must also use a separate state/profile namespace so it does not replace the current full build generation with a compiler-only object.

## Decided architecture

### Common semantic freshness oracle

Factor current source/config/dependency/producer classification from the artifact builder into a reusable operation, conceptually:

```text
derive semantic freshness inputs
  -> read current compatible state
  -> compare source/module/config/dependency authority
  -> classify semantic producer compatibility
  -> independently admit candidate durable object
  -> return process-local typed ValidatedFreshness receipt
```

The oracle must never return Fresh from a manifest alone.

### Phase A — validated prior artifact -> check

Implement first.

For `CheckOnly`:

1. build/authenticate dependencies as today;
2. derive current semantic freshness inputs;
3. inspect compatible package state;
4. if a prior full or compiler-only package artifact matches semantic inputs:
   - read/hash object;
   - admit it against exact current Universe/dependencies/limits;
   - preserve canonical testing-framework rules;
   - return check success without root semantic capture;
5. otherwise perform normal check capture.

This can reuse prior **build/run/test** products when they describe the same exact root target/configuration.

### Phase B — check -> check durable semantic cache

Conditional.

After a successful check, optionally publish a separately namespaced semantic cache artifact that can be independently admitted by a later process.

Do not implement Phase B until:

- publication/projection cost is measured;
- the compiler-only projection is shown cheap enough or is split from unnecessary lowering;
- state namespace/capability policy is defined;
- hostile cache/changed limits/dependency/Universe tests are specified.

If no acceptable independently validated semantic cache object exists, fresh-process check->check remains a semantic recheck. Do **not** substitute an unsigned success receipt.

## Interaction with ACQ-001 and ACQ-003

ACQ-001 specializes checks that actually execute so they do not construct discarded compiler-image products; portable incremental-graph capture remains its largest measured component. ACQ-003 separately removes the regressed wholesale module-value body reanalysis inside the remaining semantic validation path.

The exact-no-op path sits above it:

```text
CheckOnly
  -> semantic freshness probe
     -> fresh: return success; no root capture
     -> miss: root check capture
          -> ACQ-001 requests check-minimal products
          -> ACQ-003 keeps body work dependency-sensitive
```

These optimizations are complementary.

## Expected effect on ecom

Current warm detailed `ecom` root capture is approximately 11.26 s, including ~5.35 s semantic update and ~5.77 s dead check-only graph capture.

After ACQ-001, an unavoidable check should lose the graph cost and any additional compiler-image projections proven unnecessary to checking. ACQ-003 then removes the broad late module-value body pass from the semantic work that remains.

When Phase A exact freshness hits a previously validated root artifact, root semantic capture should also disappear. Remaining time is expected to be dominated by toolchain load, dependency freshness/admission, source fingerprinting and validated prior-object admission.

No wall-time speedup is claimed until matched release qualification.

## Existing global ownership

This plan-local target must not duplicate established global tasks:

- `opt.compile.package-build-scheduling-and-incrementality` owns package-level incremental build coordination and explicitly calls for actual Archon no-op qualification;
- closed `opt.compile.freshness-order-and-projection` owns the existing cheap-first exact-fresh classification;
- closed `opt.artifact.authenticated-admission-reuse` owns the trust-boundary rule and typed in-process admission receipts.

The qualification-plan ticket should be treated as a focused check-path integration/measurement slice over those existing foundations. If promoted globally later, fold it into the existing compile/incrementality ownership rather than create a duplicate authority program.
