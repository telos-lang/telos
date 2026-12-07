# Open questions

Only questions that materially affect architecture or implementation order belong here.

## Q1 — What currently dominates successful retained edit latency?

Source inspection proves several scaling defects, but it does not rank their current wall-time contribution. opt.runtime.allocation-and-memory-observability should produce phase/work counters for:

- inference;
- relation;
- row solving;
- snapshot publication;
- lowering.

Do not reorder the program based on intuition after those measurements exist.

## Q2 — What is the minimal complete watcher dependency of each InferenceConstraint variant?

A constraint can observe direct `InferenceTerm::Var` nodes, variables nested inside structural terms, projection state, row equations, and bounds created during evaluation. opt.semantic.inference-worklist-solver needs a precise function:

```text
constraint -> observed inference variables / secondary queues
```

The watcher graph must be complete before the full-scan fallback can be removed.

## Q3 — Should subtype-edge propagation become part of the same worklist?

`propagate_with_control` currently runs `propagate_subtype_edges` once per global round after all constraints. The first worklist patch may retain a separate dirty-edge queue. Folding subtype edges into the constraint arena may simplify scheduling, but only if provenance/diagnostics remain clear.

## Q4 — What relation outcomes are safely memoizable beyond Proven/Refuted?

`BlockReason` includes unresolved dependencies, recursive fixpoints, inference non-convergence, reflection/native boundaries, and budget-like states. The initial design intentionally does not memoize Blocked/DynamicBoundary outcomes. A later extension needs an outcome-by-outcome authority proof.

## Q5 — What TypeStore borrowing/view design removes clone pressure without fighting mutable interning?

Both relation and substitution currently use `store.get(id).clone()` because recursion may need `&mut TypeStore`. Candidate designs:

- short borrow + copy canonical child IDs;
- immutable frozen/arena view separated from mutable interner;
- stable arena slice/range handles;
- two-phase “inspect then mutate” helpers.

Choose the least invasive safe design first.

## Q6 — Can inference representative merges avoid path compression initially?

Current `find_var` walks a HashMap alias chain and does not compress. opt.semantic.dense-inference-variable-storage can switch to dense parents. Path compression is desirable, but only after ensuring no rollback/provenance rule needs historical parent structure.

## Q7 — What is the best ownership model for bound provenance?

opt.semantic.inference-provenance-local-merge needs to replace global-map rekeying. Candidate models:

- provenance vectors/maps stored directly on the representative slot;
- stable original-variable provenance plus representative lookup at read time;
- per-variable provenance buckets merged small-to-large.

The design must preserve diagnostic constraint/origin lookup and role de-duplication.

## Q8 — How much row shape allocation remains after the rollback journal?

opt.semantic.row-unification-streaming-diff should measure field-equation and left/right-difference element counts separately. If payload-equation ownership requires a returned vector, only eliminate the avoidable difference buffers rather than forcing an overcomplicated iterator API.

## Q9 — Which snapshot structures are actually responsible for the coarse “8” counter?

The current code does not say. opt.semantic.persistent-snapshot-roots must attribute real materialization sites before choosing persistent-map versus sharded-root migration. The answer may be more or fewer than eight physical copies.

## Q10 — Can SemanticDb scheduler rollback be represented as an operation journal?

opt.semantic.semantic-db-transaction-delta-journal should inspect scheduler mutation sites. If scheduler changes are only insert/remove/clear, a compact inverse-operation log or “remember key previous membership once” journal can replace a full BTreeSet clone.

Likewise `dirty_current` should use per-key prior-membership journaling.

## Q11 — What is the minimal sound ModuleLoweringInputFingerprint?

The fingerprint must include all semantic/link/runtime facts that affect emitted module lowering but exclude unrelated workspace generation. Source inspection should enumerate every `project_module_lowering_with_source` input and every snapshot table it reads.

## Q12 — What open-world evidence primitive should be persisted first?

opt.semantic.cross-process-body-proof-persistence should not assume callable bodies are automatically the easiest value. The current canonical policy marks body/proof/dispatch OpenWorld and candidate catalogs Unsupported. A likely sequence is:

1. persist enough evidence to authenticate the observed open-world slice;
2. then persist selected values whose dependencies are fully represented.

## Q13 — Is QueryKey graph representation actually a material cost?

opt.semantic.compact-query-id-dependency-graph is evidence-gated. If provider/checker/lowering time dominates and DB memory is modest, defer compact IDs.

## Q14 — What concurrency unit is deterministic without TypeStore mutation contention?

Likely first target: module lowering after opt.semantic.incremental-lowering-query-graph. Callable checking/proof parallelism requires a more explicit canonicalization strategy.

## Q15 — When should incremental parsing be reconsidered?

Only once successful edit profiles show parsing is a material residual latency floor after semantic and lowering work become delta-proportional.
