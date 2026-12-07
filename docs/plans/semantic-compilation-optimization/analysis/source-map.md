# Verified source map

Branch: `feat/const-data`  
Production-source audit revision: `7633aed0b02751e8645f6ce86c323e309b3857ce`  
Source-equivalence verified through: `13e506349b56f29be342d47864d6dc4cf85e6abe`

GitHub compare from the production audit revision through the verification head shows documentation-only changes. Line numbers below therefore describe current production source at this boundary.

Line numbers are navigation aids; symbols are the durable anchors.

## Inference — `telos-semantic/src/checker/inference.rs`

| Approx. lines | Symbol | Finding |
|---:|---|---|
| 641–675 | `InferenceSession` | multiple HashMaps keyed by dense InferVarId |
| 897–908 | `fresh_variable_with_support_in_frame` | dense monotonically allocated IDs |
| 912–919 | `find_var` | HashMap alias-chain traversal |
| 943–973 | `add_constraint*` | append without watcher index population |
| 2740–2960 | `propagate_with_control` | full rounds, clones, repeated bound validation |
| 3353–3366 | `record_variable_constraint_indices` | index populated after evaluation |
| 4112–4138 | `bind` | linear metadata search by ID |
| 4480–4530 | variable-variable unification | global bound provenance rebuild |

Coordinate resource accounting with [opt.semantic.work-attribution-and-budget-diagnostics](../../../workflow/tasks/closed/opt.semantic.work-attribution-and-budget-diagnostics.md) and the budget-oriented umbrella [opt.semantic.inference-relation-projection-proof-work](../../../workflow/tasks/open/opt.semantic.inference-relation-projection-proof-work.md).

## Relations — `telos-semantic/src/types/relation.rs`

| Approx. lines | Symbol | Finding |
|---:|---|---|
| 441+ | `check_subtype_bounded` | bounded relation entry |
| 578–600 | `OrderedLane` / `OrderedProduct::of` | lane Vec allocations |
| 614–640 | `check_ordered_product_subtype` | aggregates obligations |
| 645+ | `ordered_lane_obligations` | Vec<(TypeId, TypeId)> |
| 727–733 | recursive gate | active pair then cloned TypeData |
| 1222 | `visited.remove` | no completed-result memo |

`types/outcome.rs` confirms heterogeneous BlockReason/RelationOutcome states; this justifies conservative memoization.

## Row solver — `telos-semantic/src/types/row_solver.rs`

| Approx. lines | Symbol | Finding |
|---:|---|---|
| 210–216 | `RecordRowSolver` | next_var, allocated, substitutions, lacks |
| 234–238 | `fresh_var` | speculative allocation |
| 241–250 | `add_lacks` | normalize + linear scan |
| 259–277 | `normalize_term*` | fresh HashSet + field copy |
| 344–425 | `unify_shape_with_control` | three proportional vectors + fresh var |
| 427–447 | lacks propagation | linear scans + temp Vec |
| 452–463 | `unify` | whole solver clone |
| 482+ | `solve_many` | clone-and-commit |

Resource terminal correctness of the convenience API is owned by [opt.semantic.preserve-resource-outcomes-and-budget-provenance](../../../workflow/tasks/closed/opt.semantic.preserve-resource-outcomes-and-budget-provenance.md). opt.semantic.row-solver-transaction-journal must preserve/follow that correction.

## Substitution — `telos-semantic/src/types/substitution.rs`

`TypeSubstitution::apply_with_arena` starts by cloning `store.get(ty)` and then eagerly reconstructs structural forms such as Applied, StaticApplication, Union/Intersection, Tuple, Callable, Family and projections.

## TypeStore — `telos-semantic/src/types/store.rs`

| Approx. lines | Symbol | Finding |
|---:|---|---|
| 968–1000 | `intern_type_parameter` | historical full arena scan |
| 1024+ | `find_type_parameter_id` | current frozen/local lookup already allocation-conscious |
| 1416–1432 | `intern_with_kind` | `(data.clone(), kind)` before lookup |

## Semantic DB

### `db/mod.rs`

`SemanticDbUndoJournal::new` clones scheduler and dirty_current while most query/product state uses per-key undo.

### `db/scheduler.rs`

QueryScheduler is a deterministic `BTreeSet<QueryKey>`; `pop_next` clones/removes the minimum key.

### `db/key.rs`

`QueryKind::ALL` contains 52 families.

## Snapshot — `session.rs`

Publication records:

```rust
snapshot_full_map_materializations += 8;
snapshot_roots_replaced += 8;
type_store_snapshot_deep_copies = 0;
```

The code does not enumerate the eight; opt.semantic.persistent-snapshot-roots must first attribute actual materialization sites.

## Persistence

`canonical_image.rs` marks GenericConformance, ConformanceDispatch, EffectiveWitnessRoute, TraitDispatchBucket, CallableBody and CheckedStaticBody OpenWorld.

`incremental/policy.rs` maps OpenWorld/Unsupported to SessionOnly.

## Lowering

- `compile.rs::project_analyzed_with_projection` repeatedly filters executable analyses by module.
- every runtime module reaches `project_module_lowering_with_source`.
- `semantic_lowering.rs::project_module_lowering_with_source` itself scans executable analyses for its module.
- BuildStats already distinguishes executable rebuilt/reused counts.
- Universe re-lowering currently counts all linked modules rebuilt.

## Observability

Existing counters cover query lifecycle, store forks, semantic undo, scheduler snapshot entries, relation steps, and generic inference visits. opt.runtime.allocation-and-memory-observability extends structural counters; opt.semantic.work-attribution-and-budget-diagnostics owns QueryBudget charge attribution by semantic work kind/source region.
