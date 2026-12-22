> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 19 · Take the body-only module branch before copying workspace maps

Scoped ticket [T0113](../../../../../../tasks/open/opt.semantic.retained-session-delta-floor.md). The acceptance audit records the remaining proposal scope and qualification limits.


**P0 for retained edit scaling.** This removes work before [06](../../../../../../plans/optimization/compiler/incremental/06-limit-structural-diffs-to-mutated-modules.md) even begins. It can be developed with the existing module session while [02](../../../../../../plans/optimization/compiler/incremental/02-drive-package-checks-by-source-delta.md) connects real package roots.

## Confirmed work on the fast path

In [WorkspaceModuleSession::derive_rebuild](../../../../../../../../telos-modules/src/session.rs) around lines 2062–2075, the method clones the interface table, linked modules, resolved imports, reverse importers, sites by importer and reverse site importers **before** comparing changed interfaces. Import products already use delayed copying. The branch around 2171 reports zero relinked components but returns the original interfaces and site maps, discarding their temporary copies. The branch still scans all import products for the negative count, collects all parsed source handles, clones topology to change generation and copies linked fingerprints, component maps and diagnostics. `apply_batch` then constructs another complete interface view without fingerprints.

Some clones copy keys and sets, others copy Arc handles. [ModuleAuthorityMap](../../../../../../../../telos-modules/src/authority.rs) distinguishes an owned source map from a shared frozen map. A claim about copied payload bytes requires instrumentation. Zero filesystem resolution misses says nothing about these loops.

## T1 — Make the decision before materialization

Extract a private staged interface delta from the current changed-module loop. Read old interface and exposure facts from the shared root. Build each new interface once in the current order, preserving old and new fingerprints, changed exposures, diagnostic and blocked outcomes. Do not mutate the published roots during classification. Begin with existing-source replacements only, unchanged project authority, source identities, membership and locations, no removals or recovery, and a previously linked workspace.

If the original body-only predicate holds and every additional precondition is proven, commit just source updates, aliases as required, generation and topology version. Reuse the same linked, interface, import, reverse and component roots. For all other cases pass staged results into the existing slow path, with the same removal order, discovery, import invalidation, diagnostics and component decisions. A failed interface build must still report the original error. Do not use semantic structural hash equality to classify a module interface.

Use a private result variant for retained graph versus replaced graph. On retain, leave session-owned BTreeMaps in place. Avoid forcing them through the owned fields of `RebuildOutput`. Share existing Arc roots in the public update, cache the interface-only projection with its authoritative interface root, and derive the negative-resolution count when import products change. Retain the late-failure injection point and one generation advance only after all fallible steps. First keep the public parsed-source map and topology clone to isolate the win.

## T2 — Remove remaining full materialization on the compiler path

Measure each remaining copy at 1, 32, 256 and 1,024 untouched modules with fixed changed text and separately increasing import fan-out. If material, add a compiler-internal update view over a persistent ordered source map with additions, replacements and tombstones. Use the same authoritative entries as the ordinary update. Avoid an unbounded overlay chain. Expose point lookup, ordered iteration and membership. Keep the existing public update API as a materializing adapter. A shallow Arc around a BTreeMap that is cloned on every write still costs O(workspace).

Keep resolver generation in a fresh topology header, sharing immutable tables only when every topology fact is unchanged. Preserve `ModuleTopology` fingerprint semantics. Do not mutate a generation held by an old reader. Carry the same roots to [update_module_workspace_with_link_and_budget](../../../../../../../../telos-semantic/src/session.rs). Avoid building a full key set solely to merge pending semantic edits. Test membership for changed, removed and identity-changed keys in the authoritative view. Use the merged pending delta after cancellation. Retain the full linked-interface comparison unless a shared root or a complete changed-interface set proves its result. Stop for review if a public topology or semantic ownership contract must change.

## G1 — Differential test

Use [workspace_session](../../../../../../../../telos-modules/tests/workspace_session.rs), [import_resolution_reuse](../../../../../../../../telos-modules/tests/import_resolution_reuse.rs), workspace component linking and semantic [publication failpoints](../../../../../../../../telos-semantic/src/session/publication_tests.rs). Compare forced slow path, optimized branch and fresh analysis. Exercise fixed-size and growing bodies, shifted import spans, negative lookup becoming present, renamed directory marker, interface error, move with same module ID, alias disappearance, deletion/re-add, late failure, held old reader and failed edit followed by another module edit.

For T1 require one changed interface build, zero graph-map clones to enter the branch, no relinks, unchanged import and reverse Arc identity, zero negative-count scans and no repeated interface projection. For T2 count parsed-source entries and topology nodes copied. Require growth with changed records only for those optimized roots. Report remaining full traversals in the semantic session, wall time, allocations and RSS over 1,000 edits. Compare with the [shared protocol](../../../../../../plans/optimization/compiler/incremental/evidence-and-latency-budgets.md). Defer T2 if the materialization is negligible.


## Current-tree implementation blueprint (2026-12-12)

Implement T1 independently of the package-retention work. The existing `WorkspaceModuleSession` is already sufficient to prove the body-only graph branch.

### Files and symbols

- `telos-modules/src/session.rs`
  - `WorkspaceModuleSession::derive_rebuild`
  - `WorkspaceModuleSession::apply_batch`
  - `RebuildOutput`
  - `WorkspaceModuleStats`
- `telos-modules/src/authority.rs`
  - `ModuleAuthorityMap` only if T2 is justified
- tests:
  - `telos-modules/tests/workspace_session.rs`
  - `telos-modules/tests/import_resolution_reuse.rs`
  - component-linking tests

### 1. Separate interface classification from graph materialization

Introduce a private staged result:

```rust
struct StagedInterfaceDelta {
    replacements: BTreeMap<ModuleId, (Arc<ModuleInterface>, ModuleInterfaceFingerprint)>,
    added_modules: BTreeSet<ModuleId>,
    changed_interfaces: BTreeSet<ModuleId>,
    changed_exposures: BTreeSet<ModuleId>,
    diagnostics: BTreeMap<ModuleId, Vec<ModuleDiagnostic>>,
    blocked_modules: BTreeSet<ModuleId>,
}
```

Build this directly from `changed_modules` against `self.interfaces` without cloning `self.interfaces`.

The classification step must preserve the current source order and current first error. It may allocate only records for modules named by the mutation batch.

### 2. Decide the body-only branch before cloning graph roots

After interface staging:

```rust
let can_retain_graph =
    staged.changed_interfaces.is_empty()
        && removed_modules.is_empty()
        && identity_changes.is_empty()
        && self.linked.is_some();
```

If true, return a dedicated retained variant before cloning:

- interface table;
- linked modules;
- resolved imports;
- reverse importers;
- site maps;
- reverse site maps;
- component maps.

Do not use semantic structural fingerprints for this decision. The module interface builder remains the authority.

### 3. Represent retained and rebuilt outputs explicitly

Replace the current all-owned `RebuildOutput` shape internally with:

```rust
enum RebuildGraphOutput {
    Retained {
        // Existing shared roots from WorkspaceModuleSession.
    },
    Rebuilt {
        // Existing owned/replaced roots.
    },
}
```

Keep exact field types aligned with the current session fields; do not add `Arc` solely to satisfy this sketch if a field already has a shared-root type.

`apply_batch` consumes either variant and publishes one new generation. A retained variant must preserve Arc identity of every topology/import root that is semantically unchanged.

### 4. Avoid the negative-resolution full scan

On the retained body-only branch, `negative_resolutions_reused` is statistical information. Cache the current negative count when import products are actually rebuilt, or carry it as a root summary. Do not scan every import product solely to fill a metric.

Update that summary only when import products change.

### 5. Keep parsed-source materialization as the first control

For T1, continue constructing the public `parsed_sources` map and continue cloning the topology header to advance generation. This deliberately isolates the graph-root win.

Add counters for each root clone/materialization so the remaining O(workspace) costs are visible.

### 6. T2 only after evidence

If parsed-source/topology copies dominate after T1, introduce a compiler-internal persistent source view:

```rust
struct RetainedSourceMap {
    base: Arc<OrderedSourceMap>,
    replacements: BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
    removals: BTreeSet<ModuleId>,
}
```

Requirements:

- ordered iteration identical to the materialized map;
- bounded overlay depth: flatten on publication or after one generation;
- point lookup and membership without constructing a union key set;
- old readers keep the previous immutable root;
- public APIs that require an owned map materialize at their boundary.

Do not ship T2 as part of the first patch unless T1 metrics demonstrate the remaining copy cost.

### 7. Differential tests

For a body edit with unchanged interface require:

```text
interface builds                 = 1 changed module
graph-map clones before decision = 0
component relinks                = 0
import root Arc identity         = unchanged
reverse root Arc identity        = unchanged
negative import scans            = 0
generation advances              = exactly 1
```

Exercise shifted import spans, missing candidate becoming present, interface error, alias disappearance, source move with same module ID, delete/re-add, held old reader, late failure and failed edit followed by a different-module edit.

Compare forced slow path, retained path and fresh rebuild for linked products, diagnostics, resolution results and generation semantics.
