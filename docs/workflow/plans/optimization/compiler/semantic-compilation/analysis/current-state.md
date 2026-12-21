# Current-state analysis

Audit branch: `feat/const-data`  
Production-source revision: `7633aed0b02751e8645f6ce86c323e309b3857ce`

A compare against planning head `6a1f594bfb4e6fcd7b37b5c804f8128548b36c10` shows no production-source changes; the findings below remain current.

## Executive assessment

Telos is already architected as a fine-grained incremental compiler. The remaining optimization problem is not coarse invalidation. It is **work amplification inside a small invalidation frontier** plus **coarse work after semantic analysis**.

The current shape is:

```text
precise invalidation
  -> relatively small semantic frontier
  -> locally broad fixed-point/checking work
  -> allocation-heavy structural traversal
  -> coarse snapshot materialization
  -> coarse runtime projection/lowering
```

The target is:

```text
precise invalidation
  -> small semantic frontier
  -> event-driven + memoized checking
  -> allocation-light canonical traversal
  -> persistent snapshot root delta
  -> dependency-local lowering delta
```

## Existing strengths that must be preserved

### Fine-grained semantic identity

`QueryKind::ALL` contains 52 query families. They distinguish parsing/interfaces, declaration and trait surfaces, conformance/dispatch, callable definition/signature/body/control/effects/contracts, verification, static products, names/exports/routes, and other semantic products.

This gives the compiler enough semantic granularity to avoid module-wide invalidation.

### Dependency fingerprints and early cutoff

`SemanticDb` validates local dependencies against current product fingerprints. Recomputing a product to the same fingerprint can preserve dependents rather than forcing their provider execution. Removed products still invalidate reverse closure because no replacement fingerprint exists.

### Transactionality

Semantic updates execute under a database transaction plus workspace/session state restoration. Failure/cancellation can restore prior query/product state and retained store/snapshot roots.

### Persistent TypeStore

The store has frozen canonical authority plus persistent local overlays. The publication seam explicitly reports `type_store_snapshot_deep_copies = 0`.

### Incremental semantic session

The session retains module semantic structure shards, exact-name/public-route state, generic-header and alias reverse dependencies, body products, and product fingerprints across revisions.

### Build/incremental artifact protocol

The compiler tracks source fingerprints, producer fingerprints, persisted query graphs, and build dispositions. The foundation exists to extend reuse into lowering and restart scenarios.

## Confirmed local cost defects

### 1. Inference is scheduled by repeated global rounds

`InferenceSession::propagate_with_control`:

- clones `self.constraints`;
- visits every constraint;
- calls `propagate_subtype_edges`;
- clones `var_terms`;
- builds a representative vector from every variable;
- clones lower/upper bounds during reconciliation;
- builds another representative vector to validate solved bounds;
- repeats while any change occurred.

The session already carries `variable_constraint_indices`, but that map is populated during successful constraint evaluation, not at constraint insertion. It cannot simply be renamed into the scheduler watcher graph.

### 2. Inference dense IDs are stored sparsely

`InferVarId` values are allocated from `next_var_index` and appended to `variables`, yet substitutions, bounds, aliases, terms and watcher/provenance structures use multiple HashMaps. `find_var` follows HashMap aliases; several metadata operations search `variables.iter().find(... id ...)`.

Alias merging also rebuilds complete `bound_origins` and `bound_roles` maps using `std::mem::take`, even though only one representative changes.

### 3. Relation recursion discards completed work

`check_subtype_impl` inserts `(sub, sup)` into `visited`, computes recursively, then removes the pair. This prevents immediate recursion cycles but does not reuse a completed proof/refutation.

It also clones both canonical `TypeData` nodes before dispatch.

Ordered tuple/pack checking constructs two vectors of references for positional/labeled lanes and a separate `Vec<(TypeId, TypeId)>` of obligations.

### 4. Row solver copies global state for local speculation

`RecordRowSolver` currently owns exactly:

```rust
next_var: u32,
allocated: Vec<RecordRowVarId>,
substitutions: HashMap<RecordRowVarId, RecordRowTerm<V>>,
lacks: Vec<RecordRowLacks>,
```

`unify` and `solve_many` clone the entire solver to get atomic failure semantics.

Normalization creates a fresh HashSet and starts with `term.fields.to_vec()`, recursively extending fields from substitutions. `lacks` membership/propagation repeatedly scans the vector.

Shape unification additionally builds `field_equations`, `only_left`, and `only_right` vectors.

### 5. Substitution clones before it knows whether anything changes

`TypeSubstitution::apply_with_arena` starts with:

```rust
match store.get(ty).clone() {
```

It then maps many structural child arrays into new Vec/Box values, including `Applied`, `StaticApplication`, union/intersection, tuple, callable, family and projection cases.

A substitution that does not affect a subtree can therefore still traverse and allocate substantially.

### 6. Interner hit path constructs an owned structural key

`TypeStore::intern_with_kind` forms:

```rust
let key = (data.clone(), kind);
```

before frozen-prefix or local interner lookup.

### 7. Historical binder recovery can scan the entire parameter arena

`intern_type_parameter` first checks the current owner/index entry, then falls back to:

```rust
(0..self.parameter_count() as u32)
    .map(TypeParameterId)
    .find(...)
```

to reselect prior semantic history.

### 8. Semantic DB transaction start still has global-copy behavior

The query/product undo journal is largely per-key, but `SemanticDbUndoJournal::new` clones:

- `db.scheduler`;
- `db.dirty_current`.

The existing perf layer already records scheduler snapshot entries, confirming this is recognized as measurable work.

### 9. Snapshot materialization counter is coarse

Publication currently executes:

```rust
stats.snapshot_full_map_materializations += 8;
stats.snapshot_roots_replaced += 8;
```

The surrounding comment calls these observational counters for BTreeMap roots frozen wholesale. It does **not** map each unit of eight to a named root. The first optimization step is attribution, not assuming an exact root inventory.

### 10. Executable lowering is coarser than semantic analysis

`compile.rs` repeatedly filters `semantic.executable_analyses()` by module while collecting runtime roots. Later it loops runtime modules and calls `project_module_lowering_with_source`.

The Universe incremental path records all linked modules as rebuilt after canonical re-lowering. BuildStats already has `executable_modules_rebuilt` and `executable_modules_reused`; the missing piece is a product-level reuse boundary.

### 11. Cross-process reuse is intentionally conservative

`canonical_query_persistence` classifies callable bodies, checked static bodies, generic conformance, conformance dispatch, effective witness routes, and trait dispatch buckets as `OpenWorld`.

`incremental_query_persistence` maps OpenWorld/Unsupported to `SessionOnly`. This is correct until complete authority/evidence slices exist.

## Optimization principle

Every change should move one cost from “proportional to all local/global state” toward “proportional to changed or observed state.”

Examples:

| Current | Target |
|---|---|
| all constraints × rounds | dirty constraints × actual changes |
| relation requests × duplicate subgraphs | unique canonical relation pairs |
| whole row solver per attempt | changed row entries per attempt |
| whole provenance map per alias union | provenance owned by merged representatives |
| whole scheduler/dirty set per transaction | changed membership only |
| whole snapshot map | changed persistent root/shard |
| all runtime modules | affected runtime modules |
