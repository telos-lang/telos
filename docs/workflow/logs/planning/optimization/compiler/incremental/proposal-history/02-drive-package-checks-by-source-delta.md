> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 02 · Carry the package semantic session across source edits

Scoped ticket [T0177](../../../../../../tasks/open/opt.compile.archon.typed-check-prior-acquisition.md). The acceptance audit records the remaining proposal scope and qualification limits.


**Priority P0 for edit latency.** Keep the live semantic database and update the changed package through its module session. This is the first change to implement in the semantic integration layer. Test it in process independently of [01](../../../../../../plans/optimization/compiler/incremental/01-retain-exact-check-generations.md). Use that worker to deliver it across CLI calls.

## Why retaining the whole session matters

The [edited Ecom build census](../../../../../../plans/optimization/compiler/archon/analysis/callable-body-acquisition-eligibility-census.md) found 329 checker invocations over 298 keys. Module functions accounted for 1,653 of 1,943 summed checker ms. The [earlier edited check experiment](../../../../../../plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md) cut recomputations from 362 to 329 but increased debug wall time by 13.13% with extra admission. These are separate diagnostic experiments. The key question is how many unrelated providers a single edit can avoid without importing another artifact.

* `telos-core/src/modules/package_image.rs` creates a local semantic session after discovery. Even the resumed branch reconstructs a session over prior evidence. The session goes out of scope at the end of capture.
* `modules/compile.rs::link_analyze_finalize_for_package_image` uses generation zero and `link_analyze_finalize_in_session` passes complete sources to `update_with_budget_and_cancel`. Retaining only the returned snapshot drops the module mutation history.
* `modules/compile_session.rs::ProgramCompilationSession` already connects batch mutations to `update_executable_module_workspace` for a synthetic standalone fixture. Package ownership, external modules, entry reachability and availability require a package adapter.
* `telos-semantic/src/session.rs::update_module_workspace_with_link_and_budget` passes removals, identity changes, graph state and changed modules through the canonical delta path. It merges pending failed updates. `db/query.rs` counts actual invocations immediately before checker dispatch.

## Build sequence

1. Introduce one package check owner in core. Pin the admitted base, workspace and project mapping, product request, entry, availability, policy, compile and attribute modes. Initialize the real resolved module universe from package discovery. Prove its interfaces, resolution, canonical import products and symbolic link match the existing path before using delta mode. Do not reuse the fixture's synthetic IDs or its Universe-only import restriction.
2. Begin with one private body replacement, fixed discovery and exact dependency closure. Keep full discovery as a temporary oracle. Feed the actual source revision, location and parsed unit through the existing module session. Preserve source ownership checks and denied dependency reads. Advance generation once per batch. Reuse the session's DB, type store and static authorities. Run the ordinary executable requirement projection, link finalization, owned diagnostic checks and package identity calculation every time they are required.
3. Extend to a batch of edits, deletion, renaming, import changes and reachability changes. Revisit negative resolution decisions and prune unreachable modules. Until the adapter proves complete change coverage, fall back to fresh discovery and analysis on those cases. Replace full discovery with indexed invalidation only after equivalent discovery is demonstrated.
4. Keep last successful check input and working module revision separate. After semantic failure use pending delta recovery only when complete. After a link, cancellation or finalization failure with uncertain state discard the working session. Incoming requests must never read a half-published revision. A changed external base, project mapping, product mode or toolchain starts a new owner. Bound retained bytes and revision history. Eviction is always legal.
5. Keep session-only facts in the session. No durable policy change, cross-store raw ID reuse or ACQ-040 dependency. Reuse decisions stay in SemanticDb. Preserve the existing build path and the experimental prior path as independent controls.

## Acceptance

Add package parity cases alongside `telos-core/tests/core/modules/plan_parity.rs`. For every revision compare a fresh check, a retained check and, in a test-only inspection arm, normalized semantic products, observed dependency edges, source attachments, diagnostics with ranges, projected requirements and finalization failures. Exercise an unchanged sibling with a shifted source offset, private body edit, inferred public result change, added previously absent candidate, witness removal, static key edit, bad edit then different valid edit, deletion, cancellation and revert. Include source-denied dependencies.

Require zero provider entries for demonstrably unaffected bodies in a fixed independent-module fixture. A changed inferred result must wake its actual consumers. In Ecom change one small body and separately one expensive module function. Break down all actual provider invocations by callable and reason, count re-parsed modules, measure discovery, validation, update, finalization and RSS after repeated edit cycles. Compare matched observer-off release edit medians and tails with fresh exact-only check and with the experimental admitted prior. Report the first cold request separately. Reject promotion if savings disappear after discovery or worker overhead, or a semantic difference survives.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Implement this after the body-edit floor corrections in tickets 19-T1 and 06. The first proof is an in-process package owner; IPC/process retention belongs to ticket 01.

### Files and symbols

- `telos-core/src/modules/compile_session.rs`
  - `ProgramCompilationSession` as architectural precedent only
- `telos-core/src/modules/package_image.rs`
  - `check_resolved_root_with_seed`
  - `capture_resolved_root_in_mode`
- `telos-core/src/modules/compile.rs`
  - `link_analyze_finalize_for_package_image`
- `telos-modules/src/session.rs`
  - `WorkspaceModuleSession`
  - `WorkspaceSourceBatchMutation`
- `telos-semantic/src/session.rs`
  - `SemanticWorkspaceSession`
  - canonical delta update path
- package plan-parity/incremental tests

### 1. Introduce a package-owned retained session

Add a core-internal owner:

```rust
struct RetainedPackageCheckSession {
    compatibility: PackageSessionCompatibility,
    module_session: WorkspaceModuleSession,
    semantic_session: SemanticWorkspaceSession,
    successful_revision: Option<SuccessfulPackageRevision>,
    working_revision: WorkingPackageRevision,
}
```

`PackageSessionCompatibility` binds:

- admitted external semantic base;
- project mapping and package identity;
- entry module/target;
- product request;
- availability contract;
- compile and attribute execution modes;
- validation/query limits;
- toolchain/Universe identity.

Any incompatible change discards the owner and starts cold.

### 2. Initialize from the real package graph, not the fixture model

`ProgramCompilationSession` demonstrates retained module+semantic sessions but its synthetic identity and Universe-only import restriction are not reusable here.

Create the initial `WorkspaceModuleSession` from the actual package discovery result:

- resolved package project IDs;
- package-owned source roots;
- external module authority from the admitted closure;
- exact import products/aliases;
- real entry and runtime reachability.

Before using incremental updates, compare this initial session's interfaces, imports, linked modules and semantic finalization against the existing cold package path.

### 3. Route source changes through the canonical module mutation API

For a retained request, parse/identify changed package sources and construct the same `WorkspaceSourceBatchMutation` records used by ordinary module-session updates.

The first supported mutation class is one existing source file with unchanged discovery membership and unchanged dependency closure.

Advance module generation exactly once per accepted batch. Feed the resulting module update into the retained `SemanticWorkspaceSession` through its normal delta-aware update API.

Do not mutate semantic shards or DB products directly from package code.

### 4. Retain semantic DB/store/static authority in place

The retained owner keeps:

- `SemanticDb` query/product state;
- `TypeStore` lineage;
- static values/definitions attached to the session;
- module semantic shards;
- observed dependency edges;
- working module mutation history.

Do not reconstruct the session from a canonical snapshot after every edit. Snapshot/artifact resume remains a separate control path.

### 5. Re-run required package finalization

Incremental semantic reuse does not imply reusable package success. After every accepted semantic update run the ordinary required finalization for the selected check product:

- executable/runtime requirement projection where required by check semantics;
- link finalization;
- owned diagnostic rejection;
- package/source identity calculation needed by the command;
- availability and source-ownership checks.

Only work proven unnecessary by an existing exact product may be skipped.

### 6. Separate last successful state from the working revision

`successful_revision` contains the last fully successful check result and source/input identity.

`working_revision` may contain a failed semantic edit and pending delta state.

Rules:

- semantic failure may retain the working session only when the canonical pending-delta mechanism completely describes the failed mutation;
- uncertain link/finalization/cancellation failure discards the working owner or restores from a proven checkpoint;
- no incoming request may observe half-published state;
- a later valid edit after failure must compare against the real working source revision, not pretend the failed edit never happened.

### 7. Expand mutation coverage in stages

Enable in order:

1. one private body replacement;
2. multiple body replacements in one batch;
3. inferred public result/signature change;
4. deletion/re-add;
5. source rename/location change;
6. import change and newly present/absent candidate;
7. reachability/topology change.

Each new class remains cold-fallback until its discovery/delta completeness is demonstrated against a fresh analysis.

### 8. Package-session API

Expose a narrow core continuation used by ticket 18:

```rust
impl RetainedPackageCheckSession {
    fn update_and_check(
        &mut self,
        request: &ValidatedPackageCheckRequest,
        mutations: PackageSourceMutations,
        cancel: &CancellationToken,
    ) -> Result<RetainedPackageCheckResult, PlanExecutionError>;
}
```

The request carries already-authenticated external closure authority. The method does not build dependencies, reload Universe or publish package artifacts.

### 9. Differential tests

For each revision, run three arms over identical bytes:

1. fresh package check;
2. retained package check;
3. test-only normalized semantic comparison.

Exercise unchanged sibling offset shift, private body edit, inferred public result change, added missing candidate, witness removal, static-key change, bad edit → different valid edit, deletion, cancellation and revert.

Compare diagnostics/ranges, semantic products, observed edges, projected requirements and finalization failures.

### Completion discriminator

In an independent-module fixture, editing one private body must produce zero actual provider entries for demonstrably unaffected sibling bodies. A changed inferred result must still wake every actual consumer. Report module rebuilds, provider executions, finalization cost and retained RSS separately.
