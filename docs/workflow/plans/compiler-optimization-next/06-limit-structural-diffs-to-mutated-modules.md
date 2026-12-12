# 06 · Stop rescanning unchanged source during retained semantic updates

**Priority P0 for retained sessions with large workspaces.** This is a specific correction under [the retained-session audit](../../tasks/open/opt.semantic.retained-session-delta-floor.md). It applies directly to existing module sessions and to [02](02-drive-package-checks-by-source-delta.md). The work scales with untouched source today. Its wall-time share requires measurement.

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
