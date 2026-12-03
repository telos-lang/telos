# SCO-002 — Replace dense-ID inference HashMaps with indexed variable slots

Priority: **P0**  
State: **OPEN / source-confirmed**  
Parent: OPT-006  
Primary source: `telos-semantic/src/checker/inference.rs`  
Depends on: SCO-014; preferably implement after or immediately with SCO-001.

## Problem

`InferVarId` is a dense session-local integer identity, but solver state is spread across several hash maps keyed by `InferVarId`, including substitutions, value substitutions, lower/upper bounds, aliases and structural terms.

Dense IDs should not pay repeated hashing, bucket indirection and per-map capacity overhead in the hottest local solver.

The current representation also scatters one variable's state across multiple tables, hurting locality and making every mutation/wakeup operation touch several independent structures.

## Recommended design

Consolidate per-variable state into one indexed arena:

```rust
struct InferenceVariableSlot {
    descriptor: InferenceVariable, // or the required stable metadata fields
    parent: InferVarId,
    rank_or_size: u32,

    substitution: Option<TypeId>,
    value_substitution: Option<StaticValueId>,

    lower_bounds: SmallVec<[TypeId; 2]>,
    upper_bounds: SmallVec<[TypeId; 2]>,

    term: Option<InferenceTerm>,

    version: u32,
}
```

Then:

```rust
fn slot(&self, id: InferVarId) -> &InferenceVariableSlot {
    &self.variables[id.index()]
}
```

Use an existing small-vector dependency only if already present/approved in the crate; otherwise begin with `Vec<TypeId>` and optimize inline capacity later based on observed bound distributions.

## Union-find

The existing alias map should become a conventional union-find parent field. Preserve current canonical representative semantics and any deterministic representative choice required by diagnostics.

Path compression is desirable but must be considered together with rollback/speculative behavior. If inference state itself does not rollback, ordinary path compression is fine. If a future inference checkpoint needs rollback, use reversible union-find or avoid compression during speculative sections.

## Sparse exceptions

Do not force every inference-related structure into the slot if it is truly keyed by another sparse identity. The goal is:

- dense variable-owned state -> slot;
- constraint-owned state -> constraint arena;
- rare relation/provenance side tables -> retain maps if appropriate.

## Migration sequence

1. Add accessor methods around existing maps so callers stop knowing storage details.
2. Introduce slot fields one category at a time.
3. Move aliases/representatives first because SCO-001 watchers need stable representative semantics.
4. Move substitutions/value substitutions.
5. Move lower/upper bounds.
6. Move `var_terms`.
7. Remove obsolete hash maps and map-specific clone paths.
8. Replace `variables.iter().map(find_var).collect::<Vec<_>>()` patterns with direct representative iteration/deduplicated dense markers.

## Representative iteration

Avoid allocating a `Vec<InferVarId>` merely to visit unique representatives. Options:

- dense epoch marker vector;
- check `find_var(id) == id` if representative ownership guarantees it;
- maintain active representative set if unions are frequent.

Prefer the simplest correct dense approach and measure.

## Invariants

- `InferVarId` remains query-local and is never promoted to canonical `TypeId`.
- Slot indexing must validate/debug-assert bounds.
- A representative merge must combine lower bounds, upper bounds, structural terms, substitutions, watchers/provenance exactly as current semantics require.
- No state may be silently dropped when two variables alias.
- Diagnostic provenance attached to variables must be preserved.
- Memory must be released with the inference session.

## Tests

Add or adapt tests for:

- variable creation/index stability;
- representative/path compression correctness;
- alias chains;
- merge with bounds on both sides;
- merge with existing substitution;
- conflicting substitutions;
- structural term merge;
- static value variables;
- large variable counts;
- unchanged diagnostic rendering.

## Measurement

SCO-014 should capture:

- inference variable count;
- peak lower/upper bound lengths;
- hash-map lookup counters before removal if practical;
- allocation bytes for large inference fixture;
- bytes per variable estimate from `size_of` plus heap bounds.

Compare 100, 1,000 and 10,000 synthetic variables with sparse and bound-heavy patterns.

## Acceptance

- no primary per-variable `HashMap<InferVarId, ...>` tables remain for state representable in the slot;
- worklist operations from SCO-001 can resolve a variable and its watchers without multiple hash lookups;
- large synthetic inference memory decreases or at minimum does not regress materially;
- all inference semantics and diagnostics remain equivalent;
- no canonical type-store growth is introduced.

## Non-goals

- query graph compact IDs (SCO-013);
- canonical `TypeStore` representation changes;
- parallel solver execution.
