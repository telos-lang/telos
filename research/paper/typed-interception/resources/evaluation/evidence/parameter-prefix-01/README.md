# P2 — immutable eager parameter prefix

Branch feat/interception-isolated. Prior profile measured 1157 of 2211
native main-thread samples in semantic subtype adapter construction during
capture. Preserve exact mapped-result identity fast path from P1; change
only its nonidentical subtype fallback. General subtype callers retain the
old eager constructor. No Stable Tuples source is modified in its worktree.

## Authority and ownership

RuntimeRelationParameterPrefix captures RuntimeTypes::new before any query
inputs or heap observations. It preserves eager parameter order, variance,
kind-dependent imports, type and value memos and reverse provenance. The
registry retains an immutable Arc; a query forks the TypeStore and the
StaticValueStore with fresh lineage IDs and requalifies static value memo
references. Numeric prefix coordinates are preserved within each fork.
No subtype decision is cached. Invalid non-metadata prefix state is not
retained (the optional cache records optimization unavailability, not a
negative judgment). An empty parameter registry takes the old path.

Cache invalidation: metadata pool, nominal binding and module identity
publication. Live superclass edits are observed by the unchanged
build_hierarchy on each query. No heap objects or overlay handles are
retained by the prefix. The original relation-outcome classification and
inspection fallback are unchanged. P3 (hierarchy reuse) is deliberately not
implemented: RuntimeHierarchyView's live-edge precedence and the ordered
build_hierarchy loop must be proven equivalent for duplicate declarations,
missing live bindings and metadata templates before substituting them.

## Qualification

Final normal debug build: 18 focused regression tests passed. Differential
comparison includes 7x7 generic/nominal forms and 14x14 exact static,
record, pack, tuple and Dynamic argument forms (245 comparisons). Tests
also exercise live superclass updates, pool/module/nominal publication
invalidation, unsupported representations, static-value lineage and
query-local mutation isolation. Final counter-enabled rerun passed all three focused tests. Initial Rust test-only type
inference error and command syntax retry are retained in logs.

The scaling pilot is explicitly ignored by ordinary test runs and compiled
only without runtime-counters. It runs 5 alternating 32-query rounds per
implementation at 0, 128 and 1024 unrelated generic parameters. Each
query checks the same nonidentical Cat <: Animal judgment. Cold first
query time is recorded separately. results.json contains raw values,
median ns/query, ratios and source hashes. Final warm gains are about
11.7x and 15.6x; the empty-registry bypass avoids the earlier measured
small regression. No timing threshold is asserted in semantic tests.
These are synthetic debug-kernel measurements, not optimized-release or
end-to-end Aegis speedups. The earlier runtime-counters timing output is
not used as performance evidence. Concurrent host load remains a caveat.

Reproduce from the isolated worktree:

```sh
cargo test -p telos-core --lib -j 2 relation_parameter_prefix_scaling_pilot -- --ignored --nocapture --test-threads=1
```

The canonical Universe in the isolated snapshot still cannot be rebuilt
because of the previously recorded inference blocker. The active upstream
artifact has the same SHA-256 as the preserved isolated artifact. Do not
substitute an unqualified artifact. Once upstream resolves the blocker,
reconcile selectively, build the isolated driver and Universe, and run
native qualification, matched benchmark, profile and separate counters.
P2 should especially benefit unequal mapped results such as a selected
Pair<ExpressionArtifact> refining an arm-correlated union. The measured
identity hit/fallback distribution remains outstanding.
