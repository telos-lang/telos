# Running the collection examples

The [public program](contracts/src/main.telos) uses the collection facade,
algorithm selectors and standard iteration traits. It compares the endpoint types to
a List model and exercises snapshots, bulk construction, nested options
and cursor behavior. The [heap program](heap/src/main.telos) runs
[owner checks](../source/tests/heap_checks.telos) against the shared sift
code. Its comparison callback is a test input. No public heap or tree uses
it. The [ordered program](ordered/src/main.telos) needs R001.

The [sorting program](sort/src/main.telos) calls the
[owner test](../source/tests/ordering_checks.telos) for stable merge,
ordering failures, comparison budgets and binary search against a linear
model. The public sorting selectors belong to the ordered program.

The public program also compares prefix edits with a plain hash map,
checks overlapping copies in both directions and exercises map callbacks
and cursor adapters. [Rope](rope/src/main.telos) checks text and calls
[the owner validator](../source/tests/rope_checks.telos). The separate
[zipLongest consumer](longest/src/main.telos) checks typed optional lanes
and unequal inputs. It remains a failing compiler reproducer.

Follow [the runner instructions](../IMPLEMENTER.md) for source and fresh
artifact modes. [Status](../STATUS.md) records which programs executed.

## Earlier capability probes

The three loose files target the installed Universe separately.

- `01-buffer-vector-smoke.telos` covers bounded Buffer and immutable Vector.
- `02-range-map-source-tree.telos` uses the existing source tree in RangeMap.
- `03-product-temporary.telos` builds a helper product for inspection.

[The legacy runner](../scripts/run-source-probes.sh) writes its own
evidence log. Its result does not cover the new source overlay. Historical
records describe the compiler and library revision used on each run.
