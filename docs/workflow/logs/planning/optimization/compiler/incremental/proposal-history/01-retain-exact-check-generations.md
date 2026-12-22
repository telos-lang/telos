> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 01 · Retain a validated check generation across Archon invocations

Scoped ticket [T0157](../../../../../../tasks/closed/opt.compile.archon.exact-noop-root-check.md). The acceptance audit records the remaining proposal scope and qualification limits.


**Priority P0 for repeated checks.** Make the second unchanged check pay for proving input equality and returning the existing result. This is the first slice of a long-lived compiler service. Ordinary one-shot checks stay available.

## Evidence and scope

The [controlled Ecom matrix](../../../../../../tasks/closed/opt.compile.archon.exact-noop-root-check.md) recorded 3.786 s and 362 body recomputations on check after check. Check after build took 2.704 s with zero root capture. A separate [pinned release sample](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/OVERVIEW.md) spent 1,224 of 3,350 recorder ms in semantic update and 944 ms loading the toolchain. These are historical, inclusive observations. Neither difference predicts the speedup on this checkout.

In `archon/src/build.rs::run`, dependencies run before the root check. In `telos-core/src/toolchain/execute.rs::check_package_with_state_impl`, graph realization precedes the prior probe. `incremental/engine.rs::probe_semantic_prior_impl` needs an existing generation, its object and successful validation. On a miss, `modules/package_executable.rs::check_package_from_resolved_graph` admits the closure and calls `modules/package_image.rs::check_resolved_root` with a cold session. A successful check supplies no new root build object for that probe. Repeating an ordinary check can therefore repeat the entire root pass indefinitely.

## Architecture decision

Retain a **compiler-owned, in-memory generation** over immutable inputs. Use the existing check pipeline to construct it. This takes the open ACQ-002 Phase B use case through process reuse. It requires neither a writable success stamp nor a full build. It accelerates a fresh CLI client attached to a live worker. A fresh compiler process still pays cold cost.

1. Extract a request-scoped operation behind the ordinary production source-root path. First call it twice in process. Preserve project discovery, resolution errors, dependency build obligations, target validation and the existing exact build-backed path. Start with a hit after dependency freshness has been established. Exclude development, unit tests, framework sources, and requests for images or documentation.
2. Core owns a generation containing the validated graph and admitted handles, the successful check result including any observable diagnostics, and an exact input manifest. Derive it from the bytes and search decisions actually consumed. Include directory membership and negative lookups, source markers, contents and canonical paths, resolved graph and entry, target, compile options, producer and compiler build identity, policy and limits, Universe, framework authority and ordered dependency object identities. Reuse the normalized inputs in `package_incremental_inputs` and the source scanner. Prove scanner coverage against discovery before allowing a hit. Rehash mutable files, including same-size replacements. Watcher events can force misses only.
3. Read discovery and analysis through the same pinned view. Confirm the generation still matches the request before publication. On a race retry from a coherent view or decline reuse. If equality is incomplete, run the normal path. Publish only complete, successful, diagnostic-equivalent checks. Cancellation and failed edits leave the last good generation immutable. A revert must pass the entire comparison.
4. Give Archon an opt-in local worker with one serialized compiler owner per compatible toolchain and workspace. Use a private user-owned endpoint, versioned handshake, bounded memory, idle eviction and clean restart. Send request inputs and return normal diagnostics and exit status. Reject foreign or stale peers. Recompute authority inside the worker. Transport failure falls back to a one-shot check, semantic failure is final. Never hold a package state lock across client waits. Audit process-global prelude and registry state before sharing a worker between roots.
5. Only move the hit earlier than dependency processing once the worker can re-establish the same dependency and output obligations. Reuse unchanged loaded toolchain handles by exact authenticated bytes and policy. An absent required projection or a changed dependency must still trigger normal handling.

## Proof and performance

Extend `telos-core/tests/core/modules/plan_parity.rs` and add an Archon two-client test. Run clean → unchanged → failing body edit → revert, then vary target, dependency bytes with equal interface, limits, Universe, source membership, symlink destination and missing object independently. Check cold diagnostic identity and exit code. Test worker death, cancellation, two clients racing an edit and eviction. Assert no root artifact, generation pointer or executable is published by check.

On the second eligible request require **zero root capture, semantic updates and actual body provider entries**. For a resident toolchain hit also require zero Universe reconstruction. Report scan and hash time, dependency work, IPC, launch, peak and steady RSS. Benchmark independent one-shot, first worker request, repeated clients, build-backed exact and edited requests on Ecom, CLI and weave-composable-api. Pin executable and isolated toolchain bytes, copy package closures with marker files intact, isolate package state and receipts, and alternate observer-off release arms. Record median, MAD and tails separately from detailed traces. Require a repeatable end-to-end improvement including client cost. Keep the worker opt-in if cold launch or memory makes the trade unattractive.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Treat the worker as a delivery mechanism for the retained compiler owner proven by tickets 02 and 18. First make two requests to one in-process owner; only then add the local IPC process.

### Files and ownership boundaries

- `archon/src/build.rs` / command dispatch
  - route eligible standalone production checks to a reusable owner
- `telos-core/src/toolchain/execute.rs`
  - retained check request/continuation
- ticket 18's `RetainedCheckClosure`
- ticket 02's `RetainedPackageCheckSession`
- Archon-local worker/transport module to be created beside current CLI/build orchestration
- vertical/two-client tests in `archon/tests`

### 1. Compose one compiler check owner in process

Introduce:

```rust
struct CompilerCheckOwner {
    toolchain: Arc<LoadedToolchainAuthority>,
    workspaces: BTreeMap<WorkspaceOwnerKey, WorkspaceCheckOwner>,
}

struct WorkspaceCheckOwner {
    closure: Option<RetainedCheckClosure>,
    package: Option<RetainedPackageCheckSession>,
    last_success: Option<ExactCheckGeneration>,
}
```

Serialize mutation of one compatible workspace owner. Different owners may coexist subject to the memory policy; do not share mutable semantic state between them.

### 2. Define the exact successful generation manifest

`ExactCheckGeneration` stores the successful diagnostics/status plus an immutable manifest derived from inputs actually consumed:

```rust
struct ExactCheckGeneration {
    manifest: ExactCheckInputManifest,
    result: CachedCheckResult,
    closure_generation: RetainedClosureGeneration,
    package_revision: SuccessfulPackageRevisionId,
}
```

The manifest includes, at minimum:

- canonical source paths and exact content digests;
- source marker files and discovery directory membership;
- negative lookup decisions/candidates;
- resolved graph, aliases, entry and target;
- compile/configuration/product modes;
- validation/query limits;
- toolchain build and exact Universe identity;
- framework authority/receipt decisions;
- ordered dependency object identities/digests/capabilities;
- compiler/producer build identity.

Re-use normalized scanner/incremental inputs where they already encode the same authority. Do not create a weaker parallel equality oracle.

### 3. Route requests by retained disposition

Expose an in-process method:

```rust
fn check_with_owner(
    owner: &mut WorkspaceCheckOwner,
    request: CheckRequest,
    cancel: &CancellationToken,
) -> Result<CheckResponse, CheckExecutionError>;
```

Routing:

- exact full-input match: recheck mandatory mutable/output obligations and return cached diagnostics/status;
- dependency closure equal but root changed: ticket 18 returns `RootChanged`, then ticket 02 applies the exact source delta;
- incompatible/unknown input: run the ordinary cold path and atomically publish new retained state on success.

A failure/cancellation never destroys the last successful generation unless the retained working state is independently proven invalid.

### 4. Prove two in-process requests before IPC

Add a production-equivalent harness that invokes `check_with_owner` twice over the same workspace/toolchain object. Required sequence:

```text
clean success
→ unchanged success
→ failing body edit
→ different valid body edit
→ revert
```

Assert the unchanged second request has zero root provider entries and no root artifact publication. Assert the edit path uses the retained closure/session rather than artifact-backed reconstruction.

### 5. Add a versioned private worker protocol

After in-process parity, introduce an Archon-local worker with a small handshake:

```rust
struct WorkerHandshake {
    protocol_version: u32,
    compiler_build: CompilerBuildIdentity,
    toolchain_digest: ArtifactDigest,
}
```

Use a user-owned private endpoint with platform-appropriate permissions. Reject mismatched protocol/compiler/toolchain before accepting a request.

The client sends request authority/paths/options; the worker independently opens, hashes and authenticates mutable inputs. Client-provided digests are hints, not trust.

### 6. Worker lifecycle and locking

Rules:

- one serialized compiler owner per compatible workspace/toolchain key;
- bounded number/bytes of resident owners;
- idle eviction may discard any retained state;
- worker restart always falls back to a normal first request;
- never hold package-state/workspace locks while waiting on client IPC;
- transport failure may fall back to one-shot execution, but a semantic/compiler failure returned by the worker is final.

Audit process-global prelude/native/registry state before serving unrelated roots in one worker process. Split worker pools if those globals cannot safely vary by toolchain.

### 7. Preserve one-shot semantics

The ordinary one-shot path remains the reference implementation and fallback. `archon check` must still work with the worker disabled/dead.

A worker hit may not publish a root package artifact, executable or generation pointer that the one-shot check would not publish.

### 8. Tests

Add two-client tests for:

- unchanged request;
- root edit;
- dependency edit with equal interface;
- limits/Universe/target change;
- source membership and symlink change;
- worker death between requests;
- cancellation;
- two clients racing an edit;
- eviction/restart;
- bad edit then revert.

Compare diagnostics and exit status with independent one-shot checks of the same bytes.

### Completion discriminator

For an eligible unchanged second client request require zero root capture, zero semantic updates, zero actual body providers and—when the resident toolchain is reused—zero Universe reconstruction. Report validation/hash/IPC/client-launch cost separately; the hit is only successful if end-to-end client wall time improves.
