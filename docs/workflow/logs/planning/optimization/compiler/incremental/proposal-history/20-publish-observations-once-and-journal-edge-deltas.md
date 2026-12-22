> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 20 · Normalize observations once and journal changed memberships

Scoped ticket [T0131](../../../../../../tasks/open/opt.semantic.semantic-db-transaction-delta-journal.md). The acceptance audit records the remaining proposal scope and qualification limits.


**P0 for high fan-in edits, P1 for cold publication.** This targets actual body publication and transaction rollback. It leaves [07](../../../../../../plans/optimization/compiler/incremental/07-schedule-bodies-by-observed-producers.md) responsible for the number and order of provider executions.

## Timing and source proof

The [cold trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) contains 1,183 `callable_body.post_checker` spans totaling **407.53 ms** across the closure. In the [warm root](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json), 362 spans total **170.56 ms**. Following each span to the enclosing request and summing per full callable key gives just 23.62 ms for the ten costliest warm keys. Optimize the common path. This timer also includes product fingerprinting, tentative reads and lazy dependencies. Measure their shares first.

[query_callable_body_with_requirement_inner](../../../../../../../../telos-semantic/src/db/query.rs) calls `DependencyRecorder::finish`, converts edges back to observations, and calls `publish_observed_product_ready`. [checked_observation_edges](../../../../../../../../telos-semantic/src/db/mod.rs) inserts keys into a BTreeMap, validates current fingerprints and reconstructs edges. [DependencyIndex::replace_dependencies_with_leaves](../../../../../../../../telos-semantic/src/db/dependency.rs) sorts and deduplicates again, constructs a union of mutable keys and replaces reverse memberships. `remember_reverse` clones a full dependent set on first touch. One edited consumer of a producer with F dependents can incur O(F) backup even when membership ends unchanged. `discard_for_recompute` can already remove the old edges before replacement.

## T1 — Keep the live publication authority

Split counters at analysis digest, tentative-read capture, lazy owner settlement, recorder finish, currentness check, forward installation, reverse mutation, undo and downstream revocation. Record logical observations, duplicates, conflicts, key copies, reverse fan-in and entries copied. Separate attempts that block before publication.

Introduce a private ordered observation batch for one dependent. Reuse the existing derived order of dependency then observed fingerprint. Collapse identical pairs only. Preserve conflicts for the validator. Keep the ordinary arbitrary-iterator API as oracle and for detached candidates. At its existing logical point, validate immutable-key rejection, revision, self-edges and conflicting reads first, then compare each unique read against current authority in key order. Preserve which error wins. Record the original observed fingerprint even when lazy settlement published a different one. A missed positive or negative observation cannot become a successful empty batch.

Have the validator alone produce an opaque validated batch consumed immediately under the same mutable DB borrow. Transfer the sorted edges directly into a private index installation path. Avoid a second sort, cloned dependent round trip and temporary BTreeMap on this route. Leave trusted artifact publication, blocked products and general callers on their existing paths until separately proven. Never route live providers through a bypass of observation validation.

## T2 — Journal by edge, including removal before recompute

1. Preserve the first pre-transaction forward value for each touched key by moving it into the journal when possible. Compare sorted old/new dependencies by key. Replace observed fingerprints on the forward row even when reverse membership is identical. Use actual reverse membership and current immutable-leaf classification. Immutable evidence remains a forward observation.
2. For each actual reverse mutation record first-touch membership of `(dependency, dependent)` and whether the reverse row existed before its first mutation. Repeated discard, reinsert and removal must roll back to the original set including the distinction between absent and empty. Never defer an observable removal until publication. Use the same helpers in replace, remove and purge. For a genuine bulk retirement retain the existing whole-row journal only if it cannot conflict with membership undo.
3. On rollback restore memberships without journaling, restore row existence and original forward vectors, then verify the existing DB state, products, dirty set, revision and pending replacement rollback. On commit discard the journal. Preserve `record_product_transition` and transitive same-revision revocation. A changed product must still visit every affected consumer. An equal product may have a changed observation frontier.

## G1 — Discriminators

Use [DB tests](../../../../../../../../telos-semantic/src/db/mod.rs) for rollback, publication transitions, transitive revocation and detached observation validation. Add a reference-model sequence of replace → discard → republish equal value with new dependencies → purge → rollback and commit. Include a stale observation before a conflicting pair, self edge, empty bucket, absent immutable leaf, changed observed fingerprint with unchanged membership, blocked exact static owner, cancellation after replacement and several consumers of one producer.

At F = 1, 64, 1,024 and 16,384 edit one consumer without changing the producer. Require zero copies of untouched reverse members, undo proportional to actual changed memberships, a single normalization on the selected path, unchanged products, edges, errors and first terminal. Then change the producer and confirm the full necessary invalidation. Record paired cold publication and retained update times, allocations and rollback costs per [protocol](../../../../../../plans/optimization/compiler/incremental/evidence-and-latency-budgets.md). If fingerprint computation dominates, report it separately. Do not swap the portable digest for raw store slots.


## Current-tree implementation blueprint (2026-12-12)

Implement T1 and T2 as separately reviewable changes. T1 removes repeated normalization while preserving the current dependency index; T2 changes transaction journaling only after T1 parity is established.

### Files and symbols

- `telos-semantic/src/db/dependency.rs`
  - `DependencyRecorder`
  - `DependencyIndex`
  - `DependencyIndexUndo`
  - `replace_dependencies_with_leaves`
  - `remove_dependencies`
  - `purge_keys`
- `telos-semantic/src/db/mod.rs`
  - `checked_observation_edges`
  - `publish_observed_ready`
  - `publish_observed_blocked`
  - `publish_observed_product_ready`
- `telos-semantic/src/db/query.rs`
  - callable-body publication path

### T1. Carry one ordered observation batch from recorder to index

Replace the recorder's anonymous `Vec<DependencyEdge>` result with a private typed batch:

```rust
struct OrderedObservations {
    edges: Vec<DependencyEdge>,
}

impl DependencyRecorder {
    fn finish(mut self) -> OrderedObservations;
}
```

`finish` sorts by dependency then observed fingerprint and collapses only exact duplicate pairs. Conflicting fingerprints for one dependency remain adjacent and must survive into validation.

Do not manufacture a newer fingerprint during normalization.

### T1. Validate once and consume the validated batch directly

Introduce:

```rust
struct ValidatedObservationBatch {
    dependent: QueryKey,
    edges: Vec<DependencyEdge>,
}
```

Change the live validator to accept `OrderedObservations` on the optimized provider path and return `ValidatedObservationBatch`.

Validation order remains:

1. immutable canonical dependent rejection;
2. revision check;
3. self-edge rejection;
4. conflicting duplicate detection;
5. current fingerprint comparison in deterministic key order.

Preserve the exact first `LivePublicationError`.

Keep the arbitrary-iterator `checked_observation_edges` adapter for detached candidates and tests; it may normalize independently.

### T1. Add an already-normalized index installation path

Add a private method:

```rust
fn replace_validated_dependencies_with_leaves(
    &mut self,
    batch: ValidatedObservationBatch,
    is_immutable: impl Fn(&QueryKey) -> bool,
)
```

It consumes the sorted unique validated edges without sorting or deduplicating again.

In debug/tests, assert monotonic order and absence of exact duplicates. Do not expose this method to artifact/trusted callers that have not passed live observation validation.

### T1. Instrument every remaining publication stage

Record:

- recorder input observations;
- exact duplicates;
- conflicting duplicate groups;
- currentness checks;
- forward edges installed;
- reverse memberships inserted/removed;
- key clones/bytes where measurable;
- analysis fingerprint time;
- tentative/lazy settlement time.

This distinguishes T1 savings from product fingerprinting or lazy-owner work that remains in `post_checker`.

### T2. Journal reverse membership deltas rather than whole sets

Replace first-touch full-row cloning with membership-level undo:

```rust
struct ReverseMembershipUndo {
    dependency: QueryKey,
    dependent: QueryKey,
    originally_present: bool,
}

struct ReverseRowExistenceUndo {
    dependency: QueryKey,
    existed_before_transaction: bool,
}
```

Keep first-touch forward-row ownership separately. Moving the previous forward vector into undo is preferred when the operation no longer needs it.

Centralize reverse mutations:

```rust
fn insert_reverse_membership(&mut self, dependency: &QueryKey, dependent: &QueryKey);
fn remove_reverse_membership(&mut self, dependency: &QueryKey, dependent: &QueryKey);
```

Those helpers record row existence and original membership exactly once per transaction.

### T2. Preserve absent-versus-empty semantics

Rollback must restore:

- whether a reverse row existed before the transaction;
- every membership's original presence;
- the original forward vector;
- observed fingerprints even when membership is unchanged.

Do not leave empty reverse rows that did not exist before the transaction, and do not delete a pre-existing empty row if that distinction is observable to current invariants/tests.

Rollback restoration itself must not journal.

### T2. Keep product transition and invalidation semantics unchanged

`record_product_transition`, same-revision transitive revocation, dirty-set behavior and pending replacement rollback remain authoritative.

Changing one producer still visits every affected consumer. Optimizing the journal must not suppress necessary reverse closure work.

### Tests

Add a reference-model sequence:

```text
replace
→ discard
→ republish equal value with different dependencies
→ purge
→ rollback
```

and the same sequence with commit.

Cover stale-before-conflict error ordering, self-edge, empty batch, immutable leaf, changed observed fingerprint with same membership, blocked exact static owner and cancellation after replacement.

At reverse fan-in 1/64/1,024/16,384 edit one consumer while the producer remains unchanged and require zero copies of untouched dependents. Then change the producer and confirm complete invalidation.

### Delivery order

Ship T1 first and remeasure `post_checker`. Implement T2 only if reverse-set journaling remains material in retained edits or high-fan-in fixtures. Keep both changes independently revertible.
