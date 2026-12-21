> Historical proposal retained from the 2026-12-12 planning snapshot. The [current disposition](../../../../../../plans/optimization/compiler/incremental/12-parallelize-standalone-check-dependencies.md) governs remaining work. Relative Markdown links have been adjusted for this location.

# 12 · Schedule independent dependencies of a standalone check concurrently

**Priority P0 for cold CLI wall time.** Start with this change alongside [03](../../../../../../plans/optimization/compiler/incremental/03-share-native-dispatch-in-impl-and-trait-passes.md). It can overlap entire independent package checks without sharing a mutable semantic store. No daemon or artifact schema change is needed.

## Confirmed serial path

`archon/src/cli.rs` dispatches a standalone check through the session builder. `archon/src/build.rs::build_libraries` walks normal topological order and blocks on each freeze. The workspace branch instead calls `archon/src/scheduler.rs::WorkspaceBuildExecutor::compile_libraries`, which has bounded workers, a ready queue, dependency counters and per-node receipts. The standalone path never makes this scheduler choice.

In the live manifests `examples/ecom/Archon.toml` names testkit, hypothesis and measure. Hypothesis needs testkit. Measure lists testkit as a **development** dependency only. For this production check, measure can overlap the testkit → hypothesis chain. The [cold Ecom trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) records successive dependency captures of about 550, 1,424 and 1,091 ms. Measure's capture alone represents roughly a second of work that could overlap on that historical machine. Actual savings depend on contention, full node duration and shared state.

## Scheduling decision

1. Extract the workspace executor's scheduling core around a resolved graph, exactly realized library nodes, the toolchain, output authority and jobs. Keep workspace selection outside it. Build the standalone set from `ResolvedPackageGraph::production_closure` minus the root. Preserve existing package origins, library target choice, permissions, offline realization, package state roots and output destinations. Use the existing jobs setting and keep jobs=1 as the reference.
2. Select prerequisites using `ResolvedNode::dependencies()` for production. The current workspace loop iterates all edges whose targets are in the required set. Copying that condition would serialize development-only edges whenever both endpoints happen to be selected. Preserve workspace overlay semantics separately. Deduplicate multiple aliases to one node for scheduling while keeping all aliases in validated plans. Assert complete scheduler coverage before root entry.
3. Reuse `Builder::build_single_library` and inject only completed transitive prerequisites in canonical order. Preserve exact path and digest receipts. Avoid cloning every completed package into every worker. Invoke the existing root path after injecting the entire required set, and verify its built map suppresses duplicate freezes. Do not let completion order change plan numbering or admission order.
4. Audit testing-framework receipt publication, shared filesystem targets, prelude initialization and intrinsic and artifact identity scopes. Serialize conflicting publishers at their actual resource. Inherit observer context correctly. Use a common worker and memory budget across package and [body parallelism](../../../../../../plans/optimization/compiler/incremental/10-check-independent-bodies-in-parallel.md). Avoid nested pools that wait for each other. Never hold the queue lock during compilation or state locking.
5. Preserve deterministic errors. Stop admitting work that cannot precede a known failure in the reference order, settle earlier eligible failures, join workers and report the earliest canonical failure. Do not run dependents of failed nodes. If serial failure semantics require avoiding later successful writes, stage publication and release it in reference order, or leave that class serial.

## Evidence required

Add standalone tests alongside `archon/tests/vertical.rs` and keep `archon/tests/workspace.rs` as the adjacent parity surface. Use a deterministic scheduler barrier to prove two independent nodes can run, and that a shared predecessor runs once. Include the Ecom production/dev pattern, diamond, aliases, one chain, two racing failures, cancellation and a failed dependency with prior good state. Compare paths, digests, build dispositions, output, diagnostics and subsequent artifact import across job counts.

Record per-node queue, start, finish and publication time. For isolated release samples compare jobs=1, 2 and 4 on Ecom, a broad graph and a serial control. Include first check, repeated check and one dependency edit. Report critical path, peak RSS, CPU and command median and MAD. Verify gains remain after [04](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) if adopted. Do not sum concurrent semantic spans as wall time.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Reuse the proven workspace scheduler machinery, but do not reuse its graph-edge selection blindly. Standalone production checks require production-edge semantics and reference-order error publication.

### Files and symbols

- `archon/src/build.rs`
  - `Builder::build_libraries`
  - `Builder::build_single_library`
  - `Builder::inject_built_package`
  - `Builder::run`
- `archon/src/scheduler.rs`
  - `WorkspaceBuildExecutor::compile_libraries`
  - extract the DAG scheduling core
- resolved graph types for dependency-kind access
- tests:
  - `archon/tests/vertical.rs`
  - `archon/tests/workspace.rs`
  - scheduler unit tests in `archon/src/scheduler.rs`

### 1. Extract a graph-neutral bounded DAG executor

Create a private scheduler input containing canonical node order and true prerequisites:

```rust
struct LibrarySchedule {
    nodes: Vec<NodeId>,
    prerequisites: BTreeMap<NodeId, Vec<NodeId>>,
}

struct ScheduledLibraryResult {
    built: BTreeMap<NodeId, BuiltPackage>,
}
```

Expose a reusable helper in `scheduler.rs`:

```rust
fn compile_library_schedule(
    schedule: &LibrarySchedule,
    jobs: usize,
    compile: impl Fn(NodeId, &BTreeMap<NodeId, BuiltPackage>)
        -> Result<BuiltPackage, BuildError>
        + Sync,
) -> Result<ScheduledLibraryResult, BuildError>
```

The map supplied to a worker contains only completed prerequisites required by that node, not every completed sibling.

### 2. Build standalone prerequisites from production edges only

For `Builder::run` on an ordinary production target:

- take the root production closure;
- exclude the root;
- include only `DependencyKind::Normal` prerequisites among selected nodes;
- deduplicate aliases to the same node;
- preserve resolved canonical/topological order as the reference order.

Do not serialize a development-only edge merely because both endpoints happen to be selected.

### 3. Reuse `build_single_library`

Each worker creates its own short-lived `Builder` over the same immutable resolved `ProjectGraph` and toolchain. Inject only completed transitive prerequisites required by that node.

After scheduling, inject all results into the root builder in canonical order. The normal root path must see the same artifact map and must not freeze a dependency again.

### 4. Preserve deterministic failure order

Worker completion order must not select the user-visible error. Track:

```rust
struct ScheduledFailure {
    ordinal: usize,
    error: BuildError,
}
```

Once a failure is known:

- never schedule its dependents;
- stop scheduling nodes that cannot precede the earliest known failing ordinal where reference semantics require it;
- join in-flight work;
- publish the earliest canonical failure.

If successful later-node publication would become observable before an earlier failure, stage that publication or keep that resource class serial.

### 5. Share one command-level concurrency budget

Use Archon's existing `jobs` limit. Do not create nested unbounded pools.

Ticket 10 must eventually consume the same permit source. This ticket stays package-only unless introducing a shared permit abstraction is a no-risk extraction of the existing integer limit.

### 6. Remove the current full built-map clone per worker

The existing workspace executor clones `guard.built`. During extraction, build a prerequisite-only snapshot:

```rust
let prerequisite_builds = schedule.prerequisites[&node_id]
    .iter()
    .map(|id| (*id, guard.built[id].clone()))
    .collect::<BTreeMap<_, _>>();
```

This both lowers scheduler overhead and defines the correct standalone worker contract.

### 7. Audit concrete shared publishers

Before enabling parallel execution, identify and serialize only actual conflicting resources:

- package-state directories/locks;
- output destinations;
- testing-framework receipt publication;
- process-global prelude/registry initialization;
- observability context.

Never hold the scheduler mutex while compiling.

### 8. Tests

Use deterministic barriers to prove overlap. Cover:

- two independent leaves run concurrently;
- diamond predecessor runs once;
- Ecom-style normal/dev pattern;
- alias duplication;
- chain remains serial;
- racing failures return canonical first failure;
- cancellation;
- failed dependency with prior good state;
- jobs=1 parity.

Compare artifact paths, digests, state dispositions, diagnostics and subsequent imports across jobs 1/2/4.

### Completion discriminator

For `testkit -> hypothesis` plus independent `measure`, require `measure` to overlap the chain while root entry waits for all required production nodes. Report the new critical path, not summed concurrent semantic spans.
