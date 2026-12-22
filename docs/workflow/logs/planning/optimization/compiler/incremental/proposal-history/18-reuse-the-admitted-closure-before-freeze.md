> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 18 · Reuse the admitted dependency closure before scheduling freezes

Scoped ticket [T0095](../../../../../../tasks/open/opt.semantic.body-value-reuse.md). The acceptance audit records the remaining proposal scope and qualification limits.


**P0 for unchanged checks and root edits.** This implements the early hit deferred by [01](../../../../../../plans/optimization/compiler/incremental/01-retain-exact-check-generations.md). [02](../../../../../../plans/optimization/compiler/incremental/02-drive-package-checks-by-source-delta.md) needs the same operation on a root miss. Build the in-process discriminator before adding IPC.

## The latency constraint

In the [warm sample](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) 594.71 ms elapse before the root check inside the root action. Its own graph realization and dependency admission take another 346.74 ms. A worker that keeps only the semantic session still enters up to **941.45 ms** of this historical path. Saving all body checks cannot meet a 200 ms edit target with that path intact.

[Builder::run](../../../../../../../../archon/src/build.rs) calls `build_dependencies` before constructing the root CheckOnly plan. `freeze` asks the incremental engine to build or validate, then reads and parses the output. [realize_graph](../../../../../../../../telos-core/src/toolchain/execute.rs) realizes artifacts again. [admit_and_register_root](../../../../../../../../telos-core/src/modules/package_executable.rs) admits the set, extends a copy of its project registry and selects the source root. Use this last split to retain the immutable prefix separately from root work.

## T1 — Record the successful path

Archon owns discovery and the selected action. Core owns the private reusable handle. Record the validated node plans in canonical dependency order, aliases, origin, target, output location and required capability. Capture each node's actual positive and negative resolution inputs, source inventory, consumed content digests, directory membership, canonical source identities, profile, producers, current manifest and generation, object identity and projection bytes. Record `@universe` and `@configuration` from `package_incremental_inputs`, exact framework decisions, limits and the ordered dependency set. Include the loaded toolchain definition, selected immutable bytes, native policy and any external inputs to validation.

Keep one successful root dependency admission, including the exact project map, availability, compiler base, ordered claims, target role, wrapper and receipt authority. Retain only handles with immutable backing and a proven lifetime. Keep the prior successful result, current working module revision and dependency generation separate. Do not retain VM state or locks.

## T2 — Reestablish equality without reconstructing the world

1. Resolve the command normally. Restrict the fast path to the standalone production source check in 01. For each node, use the existing generation/manifest validation rules under the package state lock. Check all normal output and receipt obligations, including absent, changed and unreadable projections. A missing projection must go through normal repair. Preserve any mandatory state maintenance on a hit. Do not hold locks across client waits.
2. Pin each distinct file read for this request. Share content and digest computations across the scanner, resolver, artifact checks and parser only when the bytes and domain match. Recheck mutable membership, missing candidates and canonical paths. [scan_and_hash_sources](../../../../../../../../telos-core/src/incremental/engine.rs) can ask [SourceStatIndex](../../../../../../../../telos-core/src/incremental/state.rs) for a digest by size, mtime and inode. These fields alone cannot prove byte equality for a retained hit. If a fresh digest contradicts a stat hit, force authoritative rescan on the fallback too. Test an overwrite preserving all three.
3. Compare the raw object digest, the artifact header digest and interface digest in their respective domains. Reuse the validated handle only for identical pinned bytes or an equivalent authenticated immutable object and matching policy. Track bytes hashed once per file per stability pass. Watch events are negative hints. When immutable storage is unavailable, measure the reread floor explicitly. Never bypass explicit dependency errors.
4. Finalize from one coherent view. Recheck generation pointers, discovery decisions and mutable paths before returning or committing. On a race retry once from a new pinned view, then use the ordinary path. A mid-request revert must not mix source or artifact generations. Do not invalidate an old handle while another reader holds it.

## T3 — Route the result

| Condition | Operation |
|---|---|
| Closure and root equal to successful request | Return cached diagnostics and status after output checks |
| Closure equal, root bytes changed, discovery unchanged | Reuse admitted base, supply exact batch to 02, keep all finalization checks |
| Closure equal, root graph or product request changed | Reuse only if project extension and demand can be proved independently, otherwise rebuild |
| Dependency changed, unknown evidence, receipt drift, incompatible limits | Ordinary resolution, freeze and admission, then replace the closure atomically |
| Failed or cancelled root edit | Preserve the successful generation, merge pending delta or discard uncertain working state |

For a real hit, skip `build_libraries` and avoid constructing a graph from path rereads. Construct the validated plan with the same ordered receipts and use a core-only continuation after admission. No cached result may manufacture a root artifact. Preserve valid build-backed behavior after external builds and cleans. Test an independent worker restart with no inherited success.

## G1 — Cost and correctness

Use `archon/tests/vertical.rs` with two clients and `telos-core/tests/core/modules/plan_parity.rs`. Compare ordinary and retained check on unchanged → root edit → failure → different edit → revert. Mutate one dependency privately, change an alias, remove a receipt, truncate a projection, roll the current pointer back, retarget a symlink and race a competing publisher. Use a source-denying importer. Compare diagnostics, eligibility, output repair, ownership, exit and subsequent build.

On the second unchanged request and a compatible root edit require **zero dependency freezes, portable decodes, semantic generations, executable validations and Universe imports**. On unchanged also require zero root update and provider entries. Record scan bytes, hash time, lock waits, toolchain checks, admission, IPC, output and resident growth. Use [the client-wall protocol](../../../../../../plans/optimization/compiler/incremental/evidence-and-latency-budgets.md). Break out mutable-directory versus immutable-store results. If rereading 40+ MB of Universe plus dependencies exceeds the budget, report the required storage guarantee and measured miss. Do not make equality weaker.


## Current-tree implementation blueprint (2026-12-12)

Build the in-process retained-closure continuation before adding the worker/IPC layer from ticket 01. The reusable object is an authenticated compiler prefix, not a collection of trusted paths.

### Files and symbols

- `archon/src/build.rs`
  - `Builder::run`
  - dependency planning/build boundary
- `telos-core/src/toolchain/execute.rs`
  - `realize_graph`
  - source-root check continuation
- `telos-core/src/modules/package_executable.rs`
  - `admit_package_set_with_target`
  - `admit_and_register_root`
- `telos-core/src/incremental/engine.rs`
  - source/object validation and `scan_and_hash_sources`
- `telos-core/src/incremental/state.rs`
  - stat index remains a hint only
- tests: `archon/tests/vertical.rs`, `telos-core/tests/core/modules/plan_parity.rs`

### 1. Introduce an immutable retained closure handle

Add a core-owned object representing one successful dependency admission:

```rust
struct RetainedCheckClosure {
    key: RetainedClosureKey,
    admitted_base: Arc<ComposedArtifactSemanticBase>,
    projects: Arc<ProjectUniverse>,
    availability: Arc<AvailabilityContract>,
    dependency_records: Arc<[RetainedDependencyRecord]>,
    framework_authority: RetainedFrameworkAuthority,
}

struct RetainedDependencyRecord {
    plan_ordinal: u32,
    identity: StableProjectRef,
    artifact_path: PathBuf,
    object_digest: ArtifactDigest,
    artifact_digest: ArtifactDigest,
    interface_digest: ArtifactDigest,
    generation: PackageGenerationIdentity,
    required_capability: PackageArtifactRole,
}
```

Use the exact current types for generation and capability identity. Never retain package-state locks, mutable file handles or VM state.

### 2. Define the exact compatibility key

`RetainedClosureKey` must bind every non-root input that changes admission semantics:

- loaded toolchain definition and exact selected Universe bytes;
- compiler/producer build identity;
- validation limits and policy;
- resolved package identities, aliases and canonical dependency order;
- target/product mode;
- framework decisions and receipts;
- compile/configuration mode;
- external authority required by admission.

Do not key only by package artifact digests.

### 3. Add a continuation after dependency admission

Factor the source-root path so normal cold execution reaches a continuation equivalent to:

```rust
fn check_source_root_over_admitted_base(
    request: ValidatedRootCheckRequest<'_>,
    closure: &RetainedCheckClosure,
    source_delta: RootSourceDelta,
    retained_session: Option<&mut RetainedPackageCheckSession>,
) -> Result<CheckResult, PlanExecutionError>;
```

The cold path creates the same inputs and calls this continuation after normal admission. The retained path may call it directly only after closure equality is re-established.

### 4. Re-establish equality from one coherent request view

For every dependency, validate under the normal package-state lock:

- current generation/manifest;
- required projection presence and readability;
- raw object bytes/digest;
- parsed artifact/header digest;
- interface digest;
- producer identity and policy;
- required receipt/capability.

For mutable source/discovery inputs, pin request-local reads and compute fresh content digests where exact equality is required. File size/mtime/inode from `SourceStatIndex` are acceleration hints, never proof.

Recheck directory membership, canonical paths, symlink targets and negative resolution candidates. Watch events may force a miss but never certify a hit.

### 5. Share each mutable file read within the stability pass

Use a request-local pinned-file table:

```rust
struct PinnedInputView {
    files: BTreeMap<CanonicalPath, PinnedFile>,
    directories: BTreeMap<CanonicalPath, DirectorySnapshot>,
}
```

Scanner, resolver and equality comparison may share bytes/digests only when they refer to the same pinned input and domain.

If a fresh digest disagrees with a stat-index hit, invalidate the hint and force authoritative fallback from the same coherent view.

### 6. Return an explicit disposition

```rust
enum RetainedClosureDisposition {
    ExactHit,
    RootChanged { delta: RootSourceDelta },
    Miss(RetainedClosureMiss),
}
```

Routing:

- `ExactHit`: return the prior successful diagnostics/status after mandatory output checks; no root semantic update;
- `RootChanged`: reuse admitted base and hand the exact source batch to ticket 02's retained package session;
- `Miss`: execute ordinary dependency build/realization/admission and atomically replace the retained closure on success.

A failed or cancelled root edit never replaces the last good closure.

### 7. Preserve publication/repair obligations

A retained hit must still perform state/output maintenance that the normal command contract requires. Missing or truncated projections, receipt drift and invalid current pointers force normal repair/fallback.

A check must not manufacture or advance a root executable artifact.

### 8. Differential tests

Exercise unchanged → edit → failure → different edit → revert, plus:

- dependency byte edit with equal public interface;
- same-size/same-mtime/inode-preserving overwrite;
- alias change;
- removed receipt/projection;
- symlink retarget;
- current-pointer rollback;
- dependency publisher racing the check;
- source-denied import;
- cancellation during equality pass.

Compare retained and cold paths for diagnostics, exit status, ownership, output repair and subsequent full build.

### Completion discriminator

For a compatible root body edit require zero dependency freezes, portable decodes, semantic generations, executable validations and Universe imports before ticket 02 receives the root delta. For an unchanged request additionally require zero root semantic update/provider entries.
