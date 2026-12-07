# Target architecture

## Design objective

The system should make cost proportional to **changed semantic facts and actually observed dependencies**.

The target is not one giant cache. It is a hierarchy of bounded local mechanisms:

```text
SemanticDb invalidation
    ↓
checker/query-local scratch
    ├─ inference worklist
    ├─ relation memo
    ├─ substitution memo
    └─ row rollback/normalization state
    ↓
semantic product publication
    ↓
persistent snapshot roots
    ↓
incremental lowering products
    ↓
artifact reassembly
```

## 1. Checker scratch ownership

A callable/proof provider may own reusable scratch for its lifetime:

```rust
struct CheckerScratch {
    relation: RelationContext,
    substitution: SubstitutionContext,
}
```

Scratch is never persisted as semantic authority. It is discarded after the query/provider completes.

Benefits:

- trivial invalidation;
- bounded memory;
- no revision-key design required;
- natural reuse across many inference constraints in the same body/proof.

## 2. Event-driven inference

### Constraint arena

Constraints remain stably indexed:

```rust
#[repr(transparent)]
struct ConstraintId(u32);
```

Insertion performs complete variable observation indexing.

### Variable state

A future dense shape:

```rust
struct VarSlot {
    metadata: InferenceVariable,
    parent: InferVarId,
    substitution: Option<TypeId>,
    value_substitution: Option<StaticValueId>,
    lower_bounds: Vec<TypeId>,
    upper_bounds: Vec<TypeId>,
    deferred_term: Option<InferenceTerm>,
    watchers: Vec<ConstraintId>,
    version: u32,
}
```

Do not adopt inline-small-vector types without checking crate dependencies and observed cardinalities. A plain Vec is acceptable in the first correctness patch.

### Scheduling

```text
constraint insertion
  -> index observed vars
  -> enqueue once

variable/bound/alias/term mutation
  -> increment version
  -> enqueue watchers if not already queued

queue empty
  -> local fixed point
```

Subtype edges and row equations can use separate dirty queues initially if folding them into the same arena obscures provenance.

## 3. Local provenance ownership

Bound origins/roles should no longer be globally rekeyed when representatives merge. A representative should own or reference only its own provenance bucket.

Candidate models:

- bucket on VarSlot;
- stable-original-var provenance + representative resolution on lookup;
- small-to-large bucket merge.

The chosen model should preserve exact diagnostic constraint/origin lookup.

## 4. Relation context

Initial state machine:

```rust
enum RelationMemo {
    InProgress,
    Proven,
    Refuted(RelationFailureCompact),
}
```

Algorithm:

```text
lookup
  definitive hit -> return
  InProgress -> existing recursive-fixpoint behavior
  absent -> insert InProgress -> compute
    Proven/Refuted -> store definitive result
    anything else -> remove entry and return without caching
```

The key includes canonical operands plus any relation mode/flags that change semantics.

## 5. Canonical structural traversal

Relation and substitution should avoid owning a full cloned node solely to permit recursive mutable-store calls.

Preferred sequence:

1. borrow canonical node briefly;
2. extract compact scalar IDs/metadata needed by the branch;
3. release borrow;
4. recurse/intern;
5. rebuild only when a child actually changed.

For large child arrays, consider stable arena handles or two-pass traversal before copying the entire array.

## 6. Row transactions

Current row mutable state is journaled directly.

Example undo entries:

```rust
enum RowUndo<V> {
    FreshVar {
        previous_next_var: u32,
        previous_allocated_len: usize,
    },
    Substitution {
        var: RecordRowVarId,
        previous: Option<RecordRowTerm<V>>,
    },
    LacksPush {
        previous_len: usize,
    },
    NormalizationVersion {
        var: RecordRowVarId,
        previous: u32,
    },
}
```

Exact variants can be compressed—for append-only Vec state, storing prior lengths at checkpoint may be enough.

Nested checkpoints should either be supported deliberately or rejected by invariant.

## 7. Row normalization/indexing

A later slot/index representation may add:

```rust
struct RowVarState {
    version: u32,
    lacks: Vec<FieldKey>,
    cached_normal_form: Option<CachedNormalForm>,
}
```

Do not add a union-find parent field unless the solver representation actually changes to require one.

## 8. Semantic DB delta transaction

Most query/product rollback is already per-key. Extend that model to scheduler/dirty membership.

Example:

```rust
struct MembershipUndo {
    key: QueryKey,
    was_present: bool,
}
```

Record first mutation per key, then invert on rollback. A scheduler `clear` path needs either a specialized snapshot or a logged drain; measure actual mutation patterns before choosing.

## 9. Persistent snapshot roots

Snapshot publication should know which semantic tables changed. For each root:

```text
no relevant product change -> Arc::clone(previous_root)
changed subset -> replace affected shard/path only
```

Module/declaration sharding is often preferable to a generic persistent map if ownership is naturally module-scoped.

The hard-coded “8” counter must be replaced by real named materialization accounting before migration decisions.

## 10. Incremental lowering

First-stage product graph:

```text
Semantic module inputs
  -> ModuleRuntimeRoots
  -> ModuleEnvironmentRecipes
  -> ModuleLoweringSemantics
  -> ExecutableModule
```

A stable `ModuleLoweringInputFingerprint` covers every semantic/link/producer input actually observed by `project_module_lowering_with_source`.

Only after module-level reuse is measured should callable-level lowering be introduced.

## 11. Persistence authority

Persisted body/proof values require:

- current producer/schema;
- valid canonical store lineage or stable relocation;
- input fingerprint;
- dependency product fingerprints;
- candidate/hierarchy/world fingerprints where relevant;
- safe decode/resource limits.

Persisted values are advisory until revalidated.

## 12. Compact QueryId

If measured useful:

```rust
struct QueryId(u32);

struct QueryInterner {
    key_to_id: HashMap<QueryKey, QueryId>,
    id_to_key: Vec<QueryKey>,
}
```

Use QueryId only in hot process-local graph storage. Typed QueryKey remains the semantic/debug/persistence boundary.

## 13. Parallel execution

Parallelism must consume immutable/published inputs and produce independently commit-able outputs.

First candidate: module lowering after opt.semantic.incremental-lowering-query-graph.

Checker/proof parallelism needs a deterministic canonical TypeStore plan such as:

- task-local ephemeral types followed by deterministic canonical merge; or
- a canonicalization service with ordering independent of task completion.

A global mutex around TypeStore is not the target architecture.
