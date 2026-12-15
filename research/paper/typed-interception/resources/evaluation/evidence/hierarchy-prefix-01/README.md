# P3 — ordered immutable hierarchy prefix

Branch: feat/interception-isolated. Debug-only qualification.

P3 extends the exact eager parameter prefix with ordered metadata hierarchy
contributions and imported generic supertype templates. It does not substitute
the specialization hierarchy cache: the eager builder selects the first
available parent in pool/declaration order and imports the first convertible
template independently of live-edge availability. A later live parent may not
override an earlier metadata parent. OrderedRelationHierarchy reproduces that
sequence, resolving live superclass edges and reverse nominal identities when
queried. A live parent without reverse identity falls through to the next
contribution; a reverse identity without a metadata declaration is retained.
The registry invalidates both prefixes on pool, module and nominal publication.
No live parent edge, proof result, guest value or dispatch selection is cached.
Type and static-value stores remain query-local forks with fresh lineages.
P2 remains available as fallback if a metadata-only prefix cannot be captured.
Only nonidentical mapped-capture refinement uses P3 in this slice.

## Verification

Final normal debug regression: 20/20. Includes 245 generic/static form
comparisons against the eager implementation, 54 ordered-world subtype
comparisons (six world states), 16 cycle/unavailable comparisons, exact parent
and template parity, nominal/module/pool invalidation, value-dependent template
projection and independent fork mutation. Counter-enabled tests: 3/3.
The extra value-template check also passed separately. An initial test insertion
script failed before writing; its accidental zero-test Cargo invocation is not
counted as qualification. The corrected run actually executed all gates.

## Scaling pilot

Compare P2 (cached eager parameters, rebuilt hierarchy) with P3 (ordered
hierarchy prefix). One unrelated parameter and 0/128/1024 unrelated declarations
with superclass templates; same Cat <: Animal query; 5 alternating 32-query
rounds per mode. Normal debug build without runtime-counters. Cold first query
recorded separately. See results.json and scaling.log. Gains are synthetic
warm-kernel results, not end-to-end Aegis or release performance. Host load was
shared. Timing predates a test-only addition; production code is unchanged.

Reproduce from the isolated root:

```sh
cargo test -p telos-core --lib -j 2 relation_hierarchy_prefix_scaling_pilot -- --ignored --nocapture --test-threads=1
```

The isolated canonical Universe build remains blocked by the prior semantic
inference failure. Upstream and isolated Universe artifacts have identical
SHA-256 b5ac6ea6828ccd9a981582b7465b093cad0036598f8a8536c26cee77ad0b02da.
Do not claim application speedups until a compatible toolchain/artifact pair
executes the native fixtures and matched benchmarks. Next investigate generic
conformance environment materialization (P4) and then reprofile the complete
native path after Universe admission.
