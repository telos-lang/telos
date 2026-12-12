# 14 · Share immutable wire validation and replay scoped authority

**P0 for fresh processes.** First remove repeated owner searches. Then eliminate the second traversal for a proven scope-independent subset. This is separate from [09](09-index-portable-query-evidence.md), which indexes portable query evidence, and [05](05-decode-each-dependency-once-per-command.md), which shares decoding between plans.

## Two traversals with different obligations

The [warm report](../archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) has **150.40 ms** in Universe semantic decode and **76.18 ms** later in import wire validation. Cold has 151.45 and 77.94 ms. Both include work other than the shared checks. The second interval bounds the direct opportunity from removing that traversal on the historical Universe.

* In [world.rs](../../../../telos-compiler-artifact/src/semantic/world.rs), `SemanticWorldV4::decode_with_allocation_budget` checks payload schemas, normalizes legacy rows, then runs `validate_with_allocation_budget`. This reaches `validate_with_scoped_invocation_authority` without a scope or callbacks.
* In [import.rs](../../../../telos-semantic/src/artifact/import.rs), `validate_and_import_semantic_world_inner_scoped` constructs a stable owner catalog and calls the same validator with an explicit project set and two callbacks. It also checks payload completeness. Local rows supplied by an artifact cannot authenticate an external owner.
* Explicit scope changes behavioral lookup, rest capture, case call carrier locality and structural invocation classification. An empty explicit set can differ from absent scope. Even an apparent Universe with no upstream package must prove equivalence.

## T1 — Index the validation view

Instrument visits and comparisons inside `validate_behavioral_callable`, `behavioral_rest_capture_intersects`, case transfer validation and `validate_invocation_target`. Count callback entries, allocations and time separately for wire and scoped checks. Build sorted borrowed tables by full stable identity for the expensive families only. Preserve the union of signatures, enum requirements, trait members and class/instance dispatch facts for existence. Use a **separate first-signature index** for rest shape. Preserve project membership tests over signatures, analyses and module statics. Retain exact constructor and component bounds. Never let an index decide external authority.

Use original position as the secondary sort key. Match first-row, any-row, uniqueness and malformed-row outcomes of each original predicate. Preserve visit and error order. Use bounded, budgeted scratch. On insufficient headroom use the scan path from the original transaction. Retain public validators for raw or mutated DTOs. Compare with the scan oracle before moving to T2.

## T2 — Carry proof of the local pass

Add a private-field `ValidatedSemanticWire` in the artifact crate. It owns the normalized immutable world and the exact decoder/validation policy, schema, limits and a validation summary. Only the successful decoder can create it. Expose shared access, never a mutable view. Consuming it into a mutable world discards the proof. Existing raw-world entry points retain complete validation. Thread the wrapper through [canonical_artifact.rs](../../../../telos-core/src/modules/canonical_artifact.rs) first, then [telosc_compiler_wire.rs](../../../../telos-core/src/modules/telosc_compiler_wire.rs). No on-disk success bit.

Begin with a very narrow predicate. During wire validation record whether any branch consulted scope, deferred an owner, classified an upstream reference or could have selected a callback. For the first fast path require zero such sites, identical policy, unchanged rows and matching limits. A non-empty census sends the world through the original scoped validator. Record actual coverage. Do not keep a fast path with no relevant hits.

For useful coverage, factor every scope-sensitive predicate into a shared routine. Emit an ordered list of its row coordinates and inputs during the first walk, including hits classified local in that walk. Replay each routine at the original point against the receiving module world, allowlist, owner catalog, signatures and structural contracts. Preserve **all** nested calls, callback order and error precedence. Replay the logical local allocation charges between sites with the same child boundaries. If a branch changes which later checks execute, mark that class unsupported or replay its complete enclosing validator. Maintain a coverage test enumerating all accesses to the three scope fields. New access without a replay classification disables this path.

## T3 — Keep loading transactional

Use [AllocationBudget](../../../../telos-type-meta/src/allocation.rs) children, success-only commit and the same section ceiling. Record the logical charge for the reusable checks separately from decoder storage. Never credit deferred calls executed in the receiver. If the replay cannot prove the old remaining allowance and first failure, use the full validator from a pristine child **before** invoking any receiver callback. Account for index and trace storage, including temporary bytes. Keep completeness, import-phase conversion, type relocation, query fingerprints, formal projection, executable validation and publication in their existing order.

## G1 — Differential rejection and scale

Add paired raw/wrapped cases beside `telos-compiler-artifact/tests/hostile_matrix_test.rs`, `semantic_world_callable_analysis_test.rs` and semantic artifact compatibility tests. Cover a forged embedded external signature, missing upstream member, matching callable but wrong rest layout, foreign variant without constructor, data component out of range, applied carrier with wrong origin, schema upgrade, duplicate phases, two ordered defects, exact and one-byte-short child and total budgets. Compare first error, consumed charge where required, callbacks, complete imported products and retry after failed publication.

Measure 64–4,096 signatures and call sites, Universe alone, a dependency chain and a leaf. Report comparisons, reusable and scoped visits, replay bytes, full fallbacks, allocation pressure and paired load/check wall per [protocol](evidence-and-latency-budgets.md). Require zero second local visits for a supported fixture and exactly the reference scoped decisions. Keep just T1 if the replay is costly or the proof is incomplete. Stop for any weaker validation, changed durable encoding or new trust boundary.
