# COLL007.C3.P1 handoff

Use [the checkpoint](CHECKPOINT.md) for current gates and
[the walkthrough](COLL007.C3.P1-walkthrough.md) for diagnostics.
The working source under `packages/universe/src` includes all six
adapters. The overlay runner retains its original smaller combinations
for reproducing the independent draft probes.

From the repository root use live-source Telos and Archon binaries from
the same producer. For this checkout the incremental Rust test profile
already had compatible dependencies. Run the Cargo commands serially.

```sh
export CARGO_INCREMENTAL=1 RUSTFLAGS='' RUSTC_WRAPPER=''
export TELOS_UNIVERSE_SOURCE=live RUST_MIN_STACK=33554432
cargo test --offline -p telos-semantic --test semantic -- capabilities::fields:: --test-threads=1
cargo test --offline -p telos-cli --test universe_edits --no-run
cargo test --offline -p archon --test vertical --no-run
docs/workflow/plans/universe/collections/scripts/check-installed.sh
```

The [runner](../../../workflow/plans/universe/collections/scripts/check-installed.sh)
accepts absolute `TELOS` and `ARCHON` paths. Set `COLLECTIONS_CACHE` to reuse
a specific incremental directory. The default is `target/collections`.
It builds a temporary toolchain image, runs the public probes and selects
only the `collections` target from the package tests. The repository
toolchain artifact stays untouched. Keep the source and artifact checks
separate when diagnosing failures.

## Remaining owners

1. C1 owns [retained comparison](../../../workflow/plans/universe/collections/checkpoints/C01-ordering-evidence.md).
   Establish canonical bilateral capture, including both directions,
   call boundaries, private decline and the originating world. Verify
   publication across worlds, GC and artifact readmission before exposing
   B-tree, heap, priority or ordered algorithm APIs. R006 still owns
   hash evidence across publication.
2. Track the Archon library cycle, nested pattern cleanup and incremental
   removal of a test-only callable separately. The private sort probe also
   needs the generic inference conflict classified. The tuple failure has
   a semantic regression and its original consumer can run unchanged.
3. Continue the [verification matrix](../../../workflow/plans/universe/collections/verification/test-matrix.md)
   for payload lifetime, resource bounds, retained memory and comparison
   costs. The release performance and optimizer gates belong to C4.
