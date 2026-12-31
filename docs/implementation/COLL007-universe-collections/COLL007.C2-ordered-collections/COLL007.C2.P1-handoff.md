# COLL007.C2.P1 handoff

The [public collection facade](../../../../packages/universe/src/collection/.telos)
exposes the four sorted map and set types, their cursors, the two heap
types and both priority queues. Import sorting, bounds, search and extrema
from [algorithms](../../../../packages/universe/src/collection/algorithms/.telos).
The [ordering capability](../COLL007.C1-foundations/COLL007.C1.P11-handoff.md)
and tree representation stay inside the implementation.

Use the live-source toolchain from the C1 handoff. Build Archon serially
with the same incremental profile. The commands below include the adjacent
contract and longest-pair probes in the installed integration run.

```sh
plan=docs/workflow/plans/universe/collections
cargo test --offline -p archon --test vertical --no-run -j 1
bash "$plan/scripts/check-installed.sh"
bash "$plan/scripts/check-collections.sh" ordered-model
bash "$plan/scripts/validate-plan.sh"
```

The first Cargo command prepares Archon without running its vertical tests.
Use a separate temporary toolchain for package tests. It preserves the
builtin identity and avoids linking a second iteration library.

Next, extend the [correctness matrix](../../../workflow/plans/universe/collections/verification/correctness.md)
beyond the exhaustive three-key histories. Target both borrow directions
and generated bounds on larger trees. Keep the reference kernel while
measuring node, copy and dispatch costs. Sorted bulk construction and
in-place node ownership require separate evidence.
