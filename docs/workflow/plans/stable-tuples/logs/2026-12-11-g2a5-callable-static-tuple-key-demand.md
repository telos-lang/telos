# G2a5: Callable static Tuple key demand

Ordinary callable static-key demand and selective replay are implemented and
focused-tested at `feat/const-data` HEAD `c444b3e76`. Static-callable
dependency cycles and later Tuple portability work remain open.
No staging, commits, pushes, or cleanup.

## Checker and provider path

For a computed Tuple label, the checker uses the typed binding read, checked
static phase, and module-value origin to select the exact `StaticConstantId`.
An authoritative reduced leaf supplies the exact Symbol spelling and adds the
StaticConstant dependency to the body. If the leaf is unavailable, the checker
records an exact pending query demand. It does not turn that label into a
runtime tail. Runtime parameters and shadowing bindings keep the runtime lane.

`ObservedCallableAnalysis` carries the pending query keys. The CallableBody
provider selects the first StaticConstant key in deterministic order and
blocks on that exact owner before recording dependencies or publishing a
partial body. Cached formal replay now preserves the same exact StaticConstant
owner when an existing body edge becomes unavailable after an edit, allowing
the session to service it.

## Session acquisition and retry

The convergence worklist maps each exact StaticConstant owner to only the
bodies waiting on it. It services one ordered owner per round through the
existing demand driver, checks that the result is an authoritative reduced
leaf with a valid value, refreshes the resolver's constant and value views,
and retries only those bodies. Initial convergence and the later module-value
body pass use this path. Type-member prerequisites retain their existing
service path; cancellation, budget exhaustion, blocked outcomes, and failures
propagate. A repeated block for the same body and owner fails closed instead
of looping.

No query root was added for StaticConstant dependency evidence. No new edge is
invented during acquisition, and no schema or fingerprint compatibility change
was needed for G2a5.

## Verification

- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic stable_tuple_static_symbol_constant_keys_are_exact_and_shadowing_stays_runtime -j 2`: passed, 1 test; 2,889 filtered out. Covers a module constant, its alias, exact dependency edges, and a shadowing runtime parameter.
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic callable_static_tuple_key_demand_replays_on_constant_edit_only_for_its_body -j 2`: passed, 1 test; 2,889 filtered out. Changes `#first` to `#other`, checks the exact StaticConstant edge, retains an unrelated callable body, and compares warm output with cold analysis.
- `git diff --check`: passed.

The direct helper assertions in the semantic library test module were not run.
An earlier lib-test attempt does not compile in this checkout because other
unit-test callers omit `data_semantics` and a `db/query.rs` helper call is
outside its `perf-observability` cfg. No broad suite or release gate ran.

## Next work

Continue with the next Stable Tuples acceptance item. Static-callable
initializer dependencies and cycle handling remain separate from this slice.
Construction evidence and static Tuple value or residual portability also
remain open; no legacy Pack retirement or new public Tuple API is implied.
