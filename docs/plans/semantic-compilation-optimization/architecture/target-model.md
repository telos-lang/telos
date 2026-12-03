# Target architecture

## 1. Checker-local execution context

Each callable/proof analysis should own a bounded scratch context that contains reusable local computation state:

```rust
struct CheckerScratch {
    relation: RelationContext,
    substitution: SubstitutionContext,
    // scratch vectors/sets reused between operations
}
```

This state is not a semantic product. It exists to prevent repeated allocation/computation during one query and is discarded at query completion.

## 2. Worklist inference

Replace round-based global scanning with event-driven scheduling:

```text
VarSlot mutation
    -> watcher list
    -> enqueue ConstraintId if not already queued
    -> evaluate constraint
    -> mutate zero or more VarSlots
    -> enqueue their watchers
```

The queue reaches a fixed point when empty. Budget charging tracks actual constraint evaluations/requeues, not synthetic full rounds.

## 3. Dense solver state

```rust
struct VarSlot {
    parent: InferVarId,
    rank_or_size: u32,
    substitution: Option<TypeId>,
    static_value: Option<StaticValueId>,
    lower: SmallVec<[TypeId; 2]>,
    upper: SmallVec<[TypeId; 2]>,
    term: Option<InferenceTerm>,
    version: u32,
}
```

Use maps only for genuinely sparse/non-dense identities.

## 4. Relation context

```rust
enum RelationMemo {
    InProgress,
    Proven,
    Refuted(RelationFailureCompact),
    StableBlocked(BlockReason),
}
```

Key by the semantically relevant relation mode and canonical operands. Operational outcomes such as cancellation/budget exhaustion are never committed as proof results.

## 5. Row solver journal

Row mutations are journaled:

```text
checkpoint
  mutate aliases/substitutions/lacks
  success -> discard journal range
  failure -> undo journal range
```

Normalization caches use variable versions/solver epoch so rollback cannot expose stale normal forms.

## 6. Persistent snapshot roots

Snapshot fields that are currently rebuilt as whole B-trees migrate to persistent/sharded roots. Publication compares changed semantic products and reuses old roots by pointer identity whenever possible.

## 7. Incremental lowering graph

Desired product decomposition:

```text
CallableBody/Analysis
   -> CallableRuntimeRoots
   -> CallEnvironmentProduct(call-site/callable)
   -> CallableLowering
   -> ModuleLowering
   -> ExecutableModule
   -> Package artifact assembly
```

A module-level product is allowed to rebuild from changed children, but unrelated modules must reuse their executable product.

## 8. Persistence authority

Cross-process products carry:

- producer/schema authority;
- canonical/frozen store lineage;
- exact input fingerprint;
- exact dependency product fingerprints;
- world-sensitive roots such as candidate-catalog/hierarchy fingerprints where applicable.

Persisted data is advisory until validated by the current process.

## 9. Internal compact identities

Long term, `SemanticDb` may intern typed `QueryKey` values into dense `QueryId` values for hot dependency storage. Public/debug/serialization boundaries remain typed and deterministic.

## 10. Parallel execution

Parallelism is a final layer, not a workaround for repeated work. Eligible tasks must have:

- immutable inputs;
- explicit dependencies;
- bounded local scratch;
- deterministic publication;
- no unsynchronized canonical-ID allocation whose order affects durable identity.

Prefer parallelism across independent callable/module/proof/lowering products after the above conditions hold.
