> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 15 · Share relocated query keys and immutable Universe evidence

Scoped ticket [T0128](../../../../../../tasks/open/opt.semantic.compact-query-id-dependency-graph.md). The acceptance audit records the remaining proposal scope and qualification limits.


**P0 for repeated admissions, P1 for compact edges.** [05](../../../../../../plans/optimization/compiler/incremental/05-decode-each-dependency-once-per-command.md) shares portable inputs. This change targets the receiving compiler after decoding. Start with a low-risk source of copying that also applies to the empty dependency set.

## Work to remove

The [warm trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) spends 61.07 ms reconstructing Universe query authority. Four package-set admissions total 754.91 ms. Within those, portable decode is 235.84 ms and semantic generation is 282.38 ms. The remaining 236.69 ms includes setup, metadata and executable work. None of these values isolates key copies. The [cold trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) includes two empty admissions.

1. In [artifact/query.rs](../../../../../../../../telos-semantic/src/artifact/query.rs), `reconstruct_query_image_v4_with_owner_catalog_and_allocation_budget` resolves roots and evidence separately, clones into `all_keys`, sorts and deduplicates, recovers indices, then clones both endpoints per edge and keys again for entries and fingerprints. For R roots, E evidence rows, D edge occurrences and U distinct relocated keys that is R + E + 2D + R + U requested key clones in these loops alone. Heap cost depends on key shape.
2. In [canonical_image.rs](../../../../../../../../telos-semantic/src/canonical_image.rs), `CanonicalDependencyFingerprints::Frozen` already wraps a shared sorted map. `clone_with_allocation_budget` walks and reowns every key. [compose_artifact_semantic_base_impl](../../../../../../../../telos-core/src/modules/telosc_compiler_wire.rs) invokes it on the same Universe fingerprints on each composition. Each appended generation also rebuilds upstream witness and signature vectors.
3. [admit_package_set_with_target](../../../../../../../../telos-core/src/modules/package_executable.rs) binds the publishing target by input position, registers all project claims, and validates executables with the other images, the conformance owner set and, where required, a proof snapshot through that generation. A digest hit on a package in a different set cannot bypass this work.

## T1 — Share only frozen evidence

Inventory source versus frozen roots and charge by generation using the existing query reconstruction census and loader allocation diagnostics. Add a private constructor for a borrowed or Arc-shared immutable fingerprint table from the exact admitted Universe. Keep `clone_with_allocation_budget` for independently owned copies and mutable input. Tie the handle to the loaded world, store prefix, project authority and validation policy. Never reuse a key containing a native ID after relocation into another world.

Keep the old logical allocation threshold for equivalent requests. Capture the required copy charge at freeze time using the existing budgeted key-layout routines, accounting for vector storage, nested identities and sorted-map construction. Charge through the composition child on reuse. Fall back to the original path for unmatched policy, unknown shape or tighter limits. Do not scan keys merely to calculate a hit. Measure physical bytes and ledger charges separately.

Move cumulative vectors for witness fingerprints, callable signature tables and other measured prefix lists outside the package loop. Initialize them from Universe, present immutable slices, append only after a successful generation, and preserve iteration order and all repeats. Keep prefix-world membership and source-denial checks. Do not expose later siblings during import. Share the completed Universe-only base for repeated empty sets only after proving the same project map, limits, receipts and store lineage. Registration of a new source root belongs to a private extension of the base.

## T2 — Reduce reconstruction copies before changing APIs

Resolve in the current order into one budgeted vector of owned `(query key, role, wire ordinal)` rows. Sort by the live key, then role and ordinal. Assign one dense slot per equal group and build the two wire-to-live slot arrays. Preserve root/root and evidence/evidence duplicate detection in the existing precedence and allow root/evidence overlap. Resolve a live root product in preference to an evidence-only fingerprint. Preserve all policy checks, aggregate-owner equality, typed product fingerprint calculation and edge order. Move canonical keys into final storage when the last use allows it.

If edge endpoint bytes dominate, add a loaded-only sorted key arena with root and evidence rows referring to slots. Use an edge iterator yielding borrowed endpoint keys and the exact observed fingerprint. Keep mutable SemanticDb and serialized identity unchanged. Use the existing loaded closure checks and color-stack cycle test over slots. A caller requiring owned edges gets them at the actual mutation boundary. First audit callers requiring stable borrowed slices. Stop for review before changing any public reader contract. Coordinate with [the compact-query ticket](../../../../../../tasks/open/opt.semantic.compact-query-id-dependency-graph.md).

## G1 — Evidence

Test overlapping root/evidence keys, distinct wire names collapsing after relocation, duplicate rows, cycles, stale external observations, nested selectors, allocation exhaustion and cancellation. Compare key order, every observed edge, entry and fingerprint against the original reconstruction. Use `query_allocation_test.rs`, artifact compatibility cases, the loader retry tests and a chain with an independently inserted earlier sibling. Assert unchanged native owner resolution and failure order.

For compatible admissions require zero traversal of the Universe fingerprint table for the purpose of cloning it, including empty sets. For T2 report actual endpoint copies at fixed owners and increasing fan-in, query reconstruction time, prefix size, retained bytes and total command cost. Require lower [paired wall time](../../../../../../plans/optimization/compiler/incremental/evidence-and-latency-budgets.md) or a separately demonstrated scaling win. Reject any cross-prefix native shortcut. Keep the simple shared-root patch if compact edges do not justify the API cost.


## Current-tree implementation blueprint (2026-12-12)

Implement the low-risk sharing of frozen Universe evidence and cumulative prefix vectors first. Compact loaded-query IDs are a separate second slice and must not be required for the initial win.

### Files and symbols

- `telos-semantic/src/canonical_image.rs`
  - `CanonicalDependencyFingerprints`
  - frozen clone paths
- `telos-semantic/src/artifact/query.rs`
  - `reconstruct_query_image_v4_with_owner_catalog_and_allocation_budget`
- `telos-core/src/modules/telosc_compiler_wire.rs`
  - `compose_artifact_semantic_base_impl`
- package admission tests and query allocation/compatibility suites

### T1. Share an immutable frozen fingerprint table

Add a private/shared construction path so a validated Universe generation can expose its exact sorted fingerprint map by `Arc`:

```rust
impl CanonicalDependencyFingerprints {
    fn from_shared_frozen(
        fingerprints: Arc<SortedFingerprintMap>,
        logical_copy_charge: AllocationCharge,
    ) -> Self;
}
```

Use the live sorted-map type rather than introducing a second representation solely for this ticket.

The shared table is eligible only when the loaded Universe identity, TypeStore/native prefix, project authority and validation policy are exactly the same.

Never share a table containing relocated native IDs into a different world/store lineage.

### T1. Preserve logical allocation thresholds

At freeze/creation time capture the charge the existing owned-copy path would require. On reuse, replay that charge against the composition child budget.

If policy, shape or remaining allowance cannot reproduce the old success/failure boundary, execute the existing clone path. Physical sharing may reduce RSS/CPU; it must not make a low-budget request newly admissible.

### T1. Keep cumulative prefix vectors outside the package loop

In `compose_artifact_semantic_base_impl`, initialize Universe prefix vectors once for measured append-only families such as witness fingerprints and callable-signature tables.

For each admitted package:

1. expose only Universe plus earlier admitted generations;
2. perform current package import/validation;
3. append the successful generation's rows in canonical order.

A later sibling must never become visible to an earlier generation because a vector was shared too broadly.

### T1. Share the empty-set base only under identical authority

Repeated empty admissions may reuse the completed Universe-only base only if project map, limits, receipts, formal image and store lineage all match.

Registering a new source root or artifact package is an extension of that base, not mutation of the shared object.

### T2. Resolve portable query keys once

If endpoint/key copies remain material, replace repeated root/evidence resolution with one ordered row vector:

```rust
struct RelocatedQueryRow {
    key: QueryKey,
    role: RelocatedQueryRole,
    wire_ordinal: u32,
}
```

Resolve in existing wire order, then sort by live key, role and ordinal. Assign one dense slot per equal key group and construct wire→slot tables.

Preserve existing duplicate precedence:

- root/root duplicate rejection;
- evidence/evidence duplicate rejection;
- permitted root/evidence overlap;
- live root product preferred over evidence-only fingerprint.

### T2. Add a loaded-only key arena only if endpoint copying dominates

A future internal loaded representation may store edges by dense slots and yield borrowed keys. Keep `SemanticDb`, serialized `QueryKey` identity and public artifact format unchanged.

Any API requiring owned edges performs the copy at the actual mutable/publication boundary. Stop before changing public reader contracts without a separate review.

### Tests and discriminator

Cover root/evidence overlap, relocated-name collapse, duplicate rows, cycles, stale external observations, nested selectors, low-budget reuse and a package inserted earlier in the prefix.

For T1 require zero traversal of the Universe fingerprint table for copying on compatible admissions, including empty sets. Verify exact query order, fingerprints, native owner resolution and first failure against the owned-copy oracle.
