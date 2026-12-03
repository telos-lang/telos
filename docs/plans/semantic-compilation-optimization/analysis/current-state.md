# Current-state audit

Audit base: `feat/const-data@7633aed0b02751e8645f6ce86c323e309b3857ce`.

## What is already optimized

Telos already has the prerequisites of a serious incremental compiler:

- `SemanticDb` maintains typed query states, products, dependency fingerprints, reverse dependencies, revision-local recompute/revalidation sets, dirty-current state, transaction rollback and last-known-good products.
- Query identities are fine-grained across modules, declarations, signatures, bodies, fields, traits, conformance, names/routes, static products and verification products.
- Source edits can recompute a provider and preserve downstream products when the provider republishes the same semantic fingerprint.
- `SemanticWorkspaceSession` retains structure shards and maintains targeted reverse dependency structures for generic headers, alias contracts, declaration signatures and other semantic relationships.
- `TypeStore` separates immutable/frozen canonical authority from persistent local overlays. Snapshot publication records zero type-store deep copies at its publication seam.
- Cross-process incremental state includes structural query products/evidence and a persisted incremental dependency graph.
- The LSP owns a retained semantic session, cancellation epochs, latest-wins coalescing and immutable snapshot publication.
- Package build infrastructure distinguishes unchanged, reassembled, relowered, incremental and cold dispositions.

The optimization problem is therefore not “add caching”. It is to remove repeated work **inside** the remaining query computation and to make post-semantic compilation as incremental as the semantic graph.

## Confirmed work amplification

### Inference

`checker/inference.rs` contains a bounded fixed-point loop that clones the complete constraint vector for a round, clones term maps, materializes representative vectors, clones lower/upper-bound vectors and performs repeated relation checks. The session already records variable-to-constraint indices, which can become the watcher graph for a dirty worklist.

### Relations

`types/relation.rs` creates a fresh visited set per top-level bounded relation. The visited set represents only the current recursion stack; completed subjudgments are not retained as a memo. Recursive checking clones `TypeData` for both sides and tuple/pack comparison builds temporary lane/obligation vectors.

### Row solver

`types/row_solver.rs` normalizes through temporary field vectors and per-normalization seen sets. Transactional unification is implemented using `self.clone()` and commit-by-replacement. `lacks` constraints are retained in a linear collection.

### Type rewriting and interning

`types/substitution.rs` frequently maps children into new `Vec`/`Box<[T]>` structures even when a substitution does not affect a subtree. `types/store.rs::intern_with_kind` constructs an owned key using `data.clone()` before determining whether the canonical value is already interned. Type-parameter interning can search historical parameter IDs linearly to recover a previous semantic binder identity.

### Snapshot publication

`session.rs` explicitly records:

```rust
stats.snapshot_full_map_materializations += 8;
stats.snapshot_roots_replaced += 8;
stats.type_store_snapshot_deep_copies = 0;
```

The comment states that several `BTreeMap` roots are still frozen wholesale. This creates a workspace-sized floor even when semantic recomputation is tiny.

### Lowering

`telos-core/src/modules/compile.rs::project_analyzed_with_projection` builds runtime-root collections and call/trait environment recipes by walking executable semantic analyses, then invokes `project_module_lowering_with_source` for each runtime module. Incremental Universe/package machinery can reuse semantic evidence, but semantic edits still lead to coarse executable reprojection.

### Cross-process reuse

The persistence policy is intentionally conservative. Structural products persist; open-world/session-sensitive body/proof/dispatch products remain non-persistable. Correctness is favored over aggressive replay, but restart builds therefore cannot yet reach retained-session reuse levels.

## Architectural conclusion

The compiler currently resembles:

```text
precise semantic invalidation
        -> small query frontier
        -> locally expensive solver/relation operations
        -> several whole-map publication steps
        -> coarse runtime lowering
```

The target is:

```text
precise semantic invalidation
        -> small query frontier
        -> worklist/memoized allocation-light checking
        -> persistent-root snapshot delta
        -> dependency-local lowering delta
```

No language feature needs to be removed to reach that architecture.
