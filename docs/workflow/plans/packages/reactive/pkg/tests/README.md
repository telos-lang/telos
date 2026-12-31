# Verification

Use the [package setup](../README.md) to set `ARCHON_TOOLCHAIN` and `ARCHON`. From `pkg`, run the VM tests and the standalone compiler checks separately.

```sh
"$ARCHON" test --test invariants --catalog --locked --offline
"$ARCHON" test --test invariants --seed 20261229 --timeout 0 --locked --offline
"$ARCHON" test --test invariants --filter proxy_test --locked --offline
python3 tests/verify_contracts.py
```

The single [integration target](src/invariants.telos) imports each suite once. The generated cases can exceed the debug VM's default timeout. Use `--filter generated` to select the four properties and `--timeout 0` to allow them to finish.

| Suite | Behavior under test |
|---|---|
| [Core](src/core_test.telos) | Clock and runtime identity, equality policies, read handles and cross-runtime isolation |
| [Graph](src/graph_test.telos) | Ordered verification, diamonds, cutoff, branches, cycles, purity, batches, untracked reads, recovery and bounded effects |
| [Scope](src/scope_test.telos) | Teardown order, nested registration, failed roots, cleanup errors, stale generations and cancellation during a rerun |
| [Proxies](src/proxy_test.telos) | Selector routing, keyed isolation, watcher waves, stacking, shallow children, final accessors and concrete confinement |
| [Transformations](src/transform_test.telos) | Typed arguments, deferred calls, repeatability, read-only authority and ownership of lifted results |
| [Attributes](src/attr_test.telos) | Attributed properties, first-read signal allocation, purity, generic classes, memoization per receiver, action batching and untracked members |
| [Interoperation](src/interop_test.telos) | Two diamonds. One crosses a proxy, capability, signal, nominal getter and transformed call. The other adds an attributed property and `signalize`. Both arms must agree. |
| [Properties](src/property_test.telos) | Incremental DAG vs. a fresh oracle, layered diamonds, slot reuse and injected exceptions. Each property checks 100 generated seeds, zero discards and seed root 20261229. |

## Consumer checks

[verify_contracts.py](verify_contracts.py) creates an independent Archon project for each fixture. A [negative test](negative) must fail at its intended expression with the expected diagnostic class. Link errors, unrelated diagnostics and successful compiles fail that check. A [positive contract](contracts) must compile, and each `_test.telos` consumer must run at least one passing test. Only the clamping check imports the attributes demo.

The script exits nonzero while any contract remains unsatisfied. Do not run Archon against this package at the same time. Concurrent builds share its cache and can fail with `artifact.digest_mismatch`. Select individual cases by filename stem, for example `python3 tests/verify_contracts.py cross_domain_key dynamic_proxy_target`. The [implementation record](../../STATUS.md) lists the outstanding cases and the [conformance matrix](../../spec/verification-and-conformance.md) defines the intended behavior.

### Compile the blocked modules

The default library builds with its existing public exports. [surfaces.py](surfaces.py) can add one factory family or all of them to a temporary copy of the same `src` tree. It rebases the manifest's path dependencies and changes only module exposure and re-export declarations in the copy. No source bodies or test expectations are substituted.

```sh
python3 tests/verify_contracts.py --list
python3 tests/verify_contracts.py --surface current --provider-only
python3 tests/verify_contracts.py --surface readonly --provider-only
python3 tests/verify_contracts.py --surface observable --provider-only
python3 tests/verify_contracts.py --surface pipeline --provider-only
python3 tests/verify_contracts.py --surface full --provider-only
python3 tests/verify_contracts.py readonly_api_test observable_test signalize_test pipeline_test
python3 tests/verify_contracts.py all_modes_test
python3 tests/verify_rebuild.py
```

By default, each fixture uses the least additional surface it requires. `--surface full` forces all exports for every selected fixture. `--surface current` imports the unmodified package. After the upstream fixes, run the complete suite once against each of those two surfaces and require the same results. Today the full provider stops in the parser. Use the [reproducer ledger](../../upstream/REACTUP.C1.P1.md#reproducer-ledger) to isolate failures hidden behind it.

There are 25 positive probes and 11 expected rejections. [inherited_storage_test](contracts/inherited_storage_test.telos) and [transformed_context_test](contracts/transformed_context_test.telos) reproduce two toolchain defects without importing the package. [all_modes_test](contracts/all_modes_test.telos) joins the public APIs after the individual providers compile. The [rebuild check](verify_rebuild.py) adds a selector, removes it from a warm provider and checks an identical cold provider. Successful exits cover buildability. Internal query and diagnostic equivalence require the upstream incremental tests.
