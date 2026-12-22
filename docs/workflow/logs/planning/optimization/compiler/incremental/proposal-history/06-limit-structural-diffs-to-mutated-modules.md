> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 06 · Stop rescanning unchanged source during retained semantic updates

Scoped ticket [T0168](../../../../../../tasks/closed/opt.compile.archon.capture-local-source-revision-identity.md) · [T0154](../../../../../../tasks/open/opt.incremental.source-revision-identity-reuse.md). The acceptance audit records the remaining proposal scope and qualification limits.


**Priority P0 for retained sessions with large workspaces.** This is a specific correction under [the retained-session audit](../../../../../../tasks/open/opt.semantic.retained-session-delta-floor.md). It applies directly to existing module sessions and to [02](../../../../../../plans/optimization/compiler/incremental/02-drive-package-checks-by-source-delta.md). The work scales with untouched source today. Its wall-time share requires measurement.

## Source proof

In `telos-semantic/src/session.rs::update_candidate_with_budget_and_cancel_and_delta` around 2485, the loop over all input sources computes `structural_unchanged` **before** testing `delta_driven && !explicitly_changed`. For that branch the result is ignored. For a changed module the chosen constructor computes the fingerprint again. The non-delta branch selects reuse by a different source fingerprint.

`semantic_shard.rs::ModuleSemanticStructureShard::structural_fingerprint` walks members, sorts body ranges, copies source to a String, deletes ranges in reverse order and hashes the surviving words. Every unchanged module can therefore pay for body removal and a full source copy. Many deletions can move the same trailing bytes repeatedly. `with_source` and `from_source` both call this routine.

The session then builds a new map, and `contribution_delta` around 1348 unions all old and new module keys and compares route selectors, aliases and declaration, hierarchy, conformance, signature and body maps even when both sides reference the exact same immutable shard. Provider reuse and existing editor-index scan counters do not account for this work.

## Ordered implementation

1. Add separate counters for structural hash calls, bytes copied, range deletions, shard pairs visited, fingerprint entries compared and actual reconstructions. Record the current path for a single body edit with increasing unrelated text. Keep a test-only full-diff oracle.
2. Move the unchanged-delta branch ahead of structural hashing. Require an existing previous shard and the complete merged delta, including identity changes and pending failed edits. For the ordinary complete-input path perform its existing full-source equality test first. Compute a structural fingerprint once only when needed. Pass it privately to the selected constructor, tied to the exact parsed unit. Keep public constructors correct for independent callers.
3. Skip pair comparison on identical shard Arcs. Then constrain contribution comparison to replacements, additions, removals and identity changes collected during shard selection. Include provenance-only replacements and modules whose body moved while their structural fingerprint stayed equal. Compare every field of the old and new contribution deltas, including removed IDs, empty catalogs and selectors. Fall back to full comparison for incomplete mutation authority.
4. If map construction still dominates, stage changed entries and tombstones against the immutable previous root using existing persistent map infrastructure where compatible. Keep deterministic ordering, transaction rollback and old readers. Accept this slice only after allocation evidence. Do not claim to eliminate all workspace scans. The linked-interface comparison and catalog validation are separate costs.
5. Preserve the existing fingerprint algorithm and byte stream. Do not infer that equal structural hashes imply equal implementation bodies. Preserve per-revision validation in `db/query.rs::refresh_conformance_candidate_catalog_root`. A ready product can still require currentness work under `db/mod.rs::validate_reuse`.

## Tests and promotion

Extend `telos-semantic/tests/semantic/incremental/recomputation_metrics.rs::production_module_delta_body_edit_reuses_structural_world`. Hold the edit fixed while growing 1, 32, 256 untouched modules and then increasing untouched body sizes. Require **zero structural hash calls on unchanged retained modules**, at most one per changed parsed unit on the shard selection path, and zero comparisons inside shared shard pairs. Measure select, diff and total retained-update time plus allocations. Track whole-map traversal separately.

Use `incremental/product_stability.rs`, `workspace_indexing.rs` and `session/publication_tests.rs` for shifted source ranges, expression and block functions, reordered impls, alias removal, hidden-to-visible routes, whitespace, malformed recovery, delete/re-add, cancellation and failed batch followed by an unrelated edit. Require exact delta, diagnostic, source-navigation and product parity with full diff and cold analysis. Verify previous snapshots remain unchanged. Reject any new map representation that worsens retained memory or fails to improve paired release edit latency.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Pin this slice to the live `SemanticWorkspaceSession` at `2419e4ca65bb`. The first implementation must only remove work that the authoritative `SemanticModuleDelta` already proves unnecessary.

### Files and exact change points

- `telos-semantic/src/session.rs`
  - `update_candidate_with_budget_and_cancel_and_delta`
  - `contribution_delta`
- `telos-semantic/src/semantic_shard.rs`
  - `ModuleSemanticStructureShard::structural_fingerprint`
  - `ModuleSemanticStructureShard::with_source`
  - `ModuleSemanticStructureShard::from_source`
- tests:
  - `telos-semantic/tests/semantic/incremental/recomputation_metrics.rs`
  - `incremental/product_stability.rs`
  - `workspace_indexing.rs`
  - publication/failure tests already colocated with `session.rs`

### 1. Take the authoritative unchanged branch before hashing

The current loop computes `structural_fingerprint(source)` before the `delta_driven && !explicitly_changed` branch. Reverse that order:

```rust
for (module, source) in &input.sources {
    let explicitly_changed =
        delta_changed_modules.contains(module)
            || delta_identity_changes.contains(module);

    if delta_driven && !explicitly_changed {
        if let Some(previous) = previous_structure_shards.get(module) {
            semantic_structure_shards.insert(module.clone(), Arc::clone(previous));
            structural_reused_modules.insert(module.clone());
            stats.semantic_structure_shards_reused += 1;
            continue;
        }
    }

    // Only changed/unknown modules reach structural comparison.
    ...
}
```

Use `previous_structure_shards`, not only `self.semantic_structure_shards`, so rollback/retry semantics continue to compare against the transaction's captured pre-update authority.

If a supposedly unchanged module has no previous shard, do not invent reuse. Fall through to the ordinary constructor.

### 2. Compute one structural fingerprint for a changed source

Add a private constructor that accepts the already-computed fingerprint:

```rust
fn with_source_and_fingerprint(
    previous: &Arc<Self>,
    source: Arc<ParsedModuleUnit>,
    source_fingerprint: u64,
) -> Arc<Self>
```

Likewise, allow the rebuild path to pass a computed fingerprint into a private `from_source_with_fingerprint` helper. Public `with_source` / `from_source` keep their current behavior and compute the fingerprint themselves.

The changed-module path becomes:

```rust
let structural_fingerprint =
    ModuleSemanticStructureShard::structural_fingerprint(source);

if structural_fingerprint == previous.source_fingerprint {
    ModuleSemanticStructureShard::with_source_and_fingerprint(
        previous,
        source.clone(),
        structural_fingerprint,
    )
} else {
    ModuleSemanticStructureShard::from_source_with_fingerprint(
        source.clone(),
        structural_fingerprint,
    )
}
```

This prevents the current comparison-plus-constructor double computation.

### 3. Restrict contribution comparison to changed shard pairs

Change `contribution_delta` so identical immutable shard roots are a constant-time no-op:

```rust
if let (Some(old), Some(new)) = (old_shards.get(module), new_shards.get(module))
    && Arc::ptr_eq(old, new)
{
    continue;
}
```

Prefer passing an explicit candidate key set derived from additions, removals, replacements and identity changes:

```rust
fn contribution_delta_for_modules(
    current: &BTreeMap<ModuleId, Arc<ModuleSemanticStructureShard>>,
    previous: &BTreeMap<ModuleId, Arc<ModuleSemanticStructureShard>>,
    candidates: &BTreeSet<ModuleId>,
) -> ContributionDelta
```

Keep the existing full `contribution_delta` as a test/slow-path oracle until all delta producers are proven complete.

### 4. Preserve provenance-only and source-range changes

Structural equality is not source equality. When a changed module retains declaration structure, `with_source_and_fingerprint` must still refresh:

- `source`;
- callable body fingerprints;
- module-function body/signature fingerprints;
- conformance source fingerprints;
- source ranges/navigation facts;
- module-function diagnostics whose ranges move.

Do not reuse the previous whole shard merely because the structural fingerprint matches.

### 5. Add counters that distinguish skipped work from reuse

Extend semantic update statistics/perf counters with:

```text
structural_hash_calls
structural_hash_source_bytes
structural_hash_body_ranges_removed
contribution_shard_pairs_considered
contribution_shard_pairs_arc_equal
contribution_fields_compared
```

The retained-update success condition is zero structural-hash bytes for untouched modules, not merely a lower semantic-provider count.

### 6. Differential tests

Add a scale fixture that edits one fixed body while growing unrelated modules: 1, 32, 256, 1,024. Assert:

```text
unchanged-module structural hash calls = 0
changed parsed unit structural hashes  <= 1
Arc-equal contribution comparisons     = 0 field comparisons
```

Cover:

- shifted body ranges with identical declaration structure;
- whitespace-only body changes;
- added/removed declaration;
- identity change;
- deletion and re-add;
- malformed recovery;
- failed edit followed by an unrelated edit;
- cancellation after shard selection.

For every case compare the optimized result to the existing full-diff oracle for diagnostics, products, source navigation and invalidation roots.

### 7. First delivery boundary

Ship steps 1–3 before changing map representation. Only pursue persistent-map/root changes from the original ticket if profiling after this slice shows map materialization is still material. This keeps the first patch a semantic no-op with a narrow proof surface.
