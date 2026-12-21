# Qualification and blockers

This verification plan predates promotion. The current package is
`packages/telos-semantic`; the latest direct package checks and the unified
facade dependency blocker are recorded in [`STATUS.md`](../STATUS.md) and
[`results.md`](../verification/results.md). The remaining feature gates below
are still open.

## Evidence classes

- Source-observed: branch declarations and existing fixtures inspected.
- Structurally reviewed: candidate changes inspected through GitHub, not executed.
- Parser-qualified: exact modified source parses with zero syntax diagnostics.
- Semantic-qualified: compiler links the package against matching Universe and typechecks exact call sites.
- Runtime-qualified: focused and full tests pass; differential outputs and performance compared.

All modernization batches are structurally reviewed only. The candidate now intentionally depends on the approved refutable for-let grammar and Universe additions in [universe](universe/README.md). Apply and qualify them in an isolated local verification checkout before checking the semantic draft. Previous local blocker was Universe semantic_model_version 1 versus compiler expected 2. Regenerate or select a compatible Universe in a local verification environment; no external files may be changed as part of this scoped GitHub work.

## Feature qualification

| Feature | Current evidence | Required probe |
|---|---|---|
| for | core fixture source | List iteration with early return, nested loops, mutation of separate builders |
| find/any | Iterate declarations | first match, empty, no extra callbacks |
| map/toList | Iter/Iterate declarations | eager materialization, order, shared allocator capture, empty list |
| while let | known language form | worklist pop with nested pattern and exhaustion |
| for let | approved target, not implemented in compiler | implement and qualify [refutable lane contract](refutable-for.md) before parsing staged source |
| zip/indexed/fold | declarations | strict mismatch behavior, item binding, generic accumulator and evaluation order |
| Analysis composition | staged | Ready map/flatMap, invalid/blocked preservation, fail-fast traversal and call counts |
| Relation aggregation | staged | lazy necessary/sufficient search, first blocker, unsupported fallback and budget consumption |
| List copy/appendAll/findLast | candidate definitions only | see Universe qualification cases |
| IndexedDict | branch source | typed key equality, first-hit identity, seed IDs, metrics and memoization |
| Eq/Hash | branch traits | nominal IDs, sum payload equality, collisions, immutable keys |

## Gate before promotion

1. Pin compiler and Universe artifacts, baseline and candidate revisions.
2. Parse every staged Telos source/test module and record exact counts and diagnostics.
3. Typecheck the entire staged package and tests. For failures record exact command, file/range, diagnostic and minimal independent reproduction; do not weaken typing or change production code in this workstream.
4. Run all existing index, workspace, type, relation, substitution, signature and conformance suites, including new workspace input-order regression. Compare deterministic outputs to the pinned baseline.
5. Profile parser corpus and larger packages: elapsed time, peak memory, allocations, iterator dispatch, interning and relation metrics. Separate compiler startup/artifact costs from package workloads. Report regressions, not just line-count reductions.
6. For residual indexed loops record the reason; no arbitrary zero-loop target.

A failed gate remains open. GitHub commits do not establish executed tests.

## Third-pass gates

Qualify native indexed/parallel lanes, range numeric conversion, contextual variant ownership and nested matches. The prior parser does not support for-let; the user has now approved for-let-in, deliberately used in the source. See fourth-pass gates. Apply candidate Universe additions U1–U5, including actual BTreeMap runtime/storage implementation and exports, before compiling candidate semantic source. Compare exact diagnostic order for packages with duplicate IDs and namespaces, modules sharing IDs across packages, rows with duplicate fields, canonical allocation-independent union/intersection order, and stable equal-key package/module sorting. Measure comparison count, allocations, small-map overhead, and duplicate-heavy output costs. Do not report speedups without runtime evidence.

## Fourth-pass gates

Implement production refutable for-let lane support in a separately authorized checkout; apply U4 Arena and its exports along with U1–U3. Run mixed Analysis/Option pattern fixtures (including source ordinals and strict zip); verify fail-fast traversal never drops blocked/invalid. Qualify typed arena bounds, seed IDs, key/value association and metrics. Compare workspace first-match lookup order and allocation cost. The source intentionally cannot parse with the pre-extension compiler; do not substitute a fallback or claim a parser pass.

## Fifth-pass gates

Apply U5 FrozenList and revised Arena bounds. Compile the new immutable shape signatures, preserve the old standalone elaborateType adapter, and qualify generation-owned indexed elaboration. Differential tests and performance matrix are in [structural interning](structural-interning.md). Track legacy rendering demand and size; do not force serialization of pathological shared DAGs. Verify all constructor call sites and refutable lane prerequisites before promoting.

## Sixth-pass gates

Requalify Scope class and FrozenList publication signatures in package/module/surface products, including all direct constructor and standalone List adapter callers. Execute scope snapshot/precedence/ambiguity-order tests, import/reexport and duplicate diagnostics, and shared-DAG degenerate normalization. Compare complete module link products for every round in cyclic and acyclic graphs; profile directories and scopes. See [publication and lookup](publication-and-lookup.md). Existing for-let and U1–U5 dependencies remain.

## Seventh-pass gates

Apply BTreeMap.popFirst plus prior U1–U5 and refutable iteration requirements. Compile class/constructor migrations, typed alias lookup closure capture and indexed resolver call sites. Differentially qualify alias worklist and overlay authority using [alias worklists](alias-worklists.md); measure attempts and actual runtime index costs. No local execution evidence.

## Eighth-pass gates

Qualify the shared generic TypeKeyCodec and compressed comparator with [compressed ordering](compressed-ordering.md). Differentially compare the dirty scheduler against the prior full-round linker per [module worklists](module-worklists.md). Exercise deep DAGs without calling canonicalKey, nonmonotone export ambiguity, exact origin/order preservation, duplicate first-wins semantics, and cap exhaustion. Existing U1–U5 and for-let remain prerequisites. No compiler execution evidence.

## Ninth-pass gates

Compile and run bounded type/row canonical rendering, iterative ordering and frozen binder/signature changes. Qualify exact UTF-8 output limits, depth-96 rejection, first-wins signature status and copy isolation. Verify callers of frozen product constructors and standalone List adapters. Query-local relation memoization is a documented next slice, not implemented. See [bounded products](bounded-products.md). Prior U1–U5 and refutable for-let prerequisites remain.
