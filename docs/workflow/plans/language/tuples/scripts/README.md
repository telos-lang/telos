# Stable Tuples — specification verification

This directory contains an independent executable model of the shape rules in
[02](../spec/02-tuple-type-shape-and-open-lanes.md) and
[25](../spec/25-tuple-lookup-and-slice-shape-calculus.md).
It does not import or run the Telos compiler. It is an oracle for reviewing
the specification and a starting point for future compiler conformance fixtures.

## Run

From the stable-tuples workspace:

```sh
python3 scripts/verify_tuple_shape_calculus.py
python3 scripts/verify_tuple_shape_calculus.py --domain integer-lookup
python3 scripts/verify_tuple_shape_calculus.py --json
```

Python 3.10+; standard library only. No setup, build, dependency installation,
network access, or generated state is required. Failure exits nonzero and
identifies the fixture ID or generated counterexample. The JSON output is suitable
for recording verification evidence; the counts are top-level cases, not all
nested witness evaluations.

## Fixture layout

Each of the six subdirectories in scripts/cases/ contains a cases.json array of
independently declared expectations with unique stable case IDs. The fixture
format is intentionally language-neutral, not executable Telos syntax.

A shape object has four optional fields:

| Field | Meaning |
| --- | --- |
| p | Array of required positional payloads |
| l | Ordered array of [canonical label, payload] pairs |
| pt | Positional remainder payload |
| lt | Labeled remainder payload |

Missing fields mean empty fixed prefix or closed remainder. Payloads are
strings (e.g. Int, Int\|String, Any, Never). Never remainders are effectively
closed. The reference model uses a finite disjoint atom universe (Int, String,
Bool, Symbol, Other), with Any as the full set and Never as the empty set.
The fixture label strings stand for opaque canonical Symbol identities;
the model does not parse selector syntax or verify Telos's canonical encoder.

A lookup expectation contains payload, presence (Guaranteed, Conditional,
Impossible, or the separate Uninhabited state), and slot (null or ["P"/"L", index]).
The internal integer oracle also compares origin candidates, not just payload
types, so equal-type but distinct structural components are distinguishable.

Example:

```json
{
  "id": "variable-component-guaranteed",
  "shape": {
    "p": ["Int"],
    "pt": "String",
    "l": [["#ready", "Bool"]]
  },
  "key": 1,
  "expected": {
    "payload": "String|Bool",
    "presence": "Guaranteed",
    "slot": null
  }
}
```

Construction parts are contribution shape objects, or {"computed":"Bool"}
for exactly one unknown runtime Symbol label with that payload. The latter
has an open labeled type bound but exactly one entry in the concrete oracle.
A construction fixture may declare reject or expect_runtime_duplicate.
Slicing ranges are [lower, upper, upperInclusive] with null for an omitted
endpoint. Optional witness_size/witness_nonempty fields request an explicit
concrete witness for a homogeneous positional open subject. Bounds fixtures use [size, normalizedStart, normalizedEnd], after
the Tuple descending-range-to-empty rule. A dynamic range fixture sets
dynamic=true and supplies the expected envelope; a dynamic Symbol fixture
uses expected_payload. Generic-substitution fixtures describe concrete
receiver alternatives, an integer key, optional literal symbolic_key, and
the expected substituted facts.

## Verification method

| Domain | Analytical model | Independent concrete comparison |
| --- | --- | --- |
| Integer | Segment interval candidates, arity and fixed slot | Enumerate sufficient tail-length witnesses for each tested distance and index the concrete origin sequence |
| Symbol | Exact fixed label or open-tail bound | Enumerate unique labeled sequences with queried keys and atomic payload assignments |
| Subtyping | Ordered lane-prefix relation | Check concrete source inhabitants against target membership; additionally check At payload monotonicity on accepted generated pairs |
| Construction | Prefix-safe accumulation | Enumerate contributions in order, reject duplicates, and check successful products against the inferred bound |
| Slicing | Integral bounds normalization, exact closed/determinate open policy, lane envelope | Independently select concrete entries by index predicates; check membership, exact atomic closed shapes, and all normalized dynamic intervals in small fixtures |
| Generic substitution | Deferred receiver/key projection, union combination | Flatten concrete inhabitants across alternatives before deriving lookup facts |

The generated integer matrix reproduces the original 1,152 cases
(4 positional prefix lengths × 4 labeled prefix lengths × 2 positional tail
states × 2 labeled tail states × 18 signed indices). The signed-extreme
fixtures separately check the analytical path without enumerating enormous
tail lengths.

## Scope and limitations

This is not a proof of the full Telos type system and not a compiler test.
The finite atom/label domains and bounded witnesses cover the modeled
prefix/tail rules, not arbitrary nominal relations, recursive types,
general symbolic concatenations, value-dependent generic constraints,
or all possible shapes. Generic substitution models a deferred lookup
query in an environment; it is not the Telos substitution engine.
The slice model tests integral coordinates, not Float-to-Int conversion,
malformed Range objects, or runtime error propagation. The range model
follows the integral-coordinate portion of Universe collection/range.telos,
including inclusive upper endpoints before -size remaining zero.
Extreme indices are evaluated under the abstract unbounded-tail model;
a future concrete representable arity limit requires additional tests.

No tests establish actual checker behavior, native ABI/Option reification,
callable authority, static evaluator effects, property resolution,
artifact validation, bytecode, runtime representations or optimization
performance. Those require Telos-specific implementation fixtures.
The current open-slice policy deliberately falls back to independent lane
envelopes for complex shapes; exact finite-union slice synthesis is not modeled.

Keep fixture expectations independent of the analytical implementation.
When changing spec 25, update the model and relevant expectations explicitly,
add a counterexample fixture, and record the verification result. Do not
regenerate expectations from the function under test.

## Targeted semantic reconciliation (2026-12-10)

The oracle now proves universal raw affine margins before descending-empty
normalization. The expanded boundary sweep covers 7 minimum cardinalities
and 1,352 endpoint configurations each; the direct concrete selection
predicate enumerates through the sum of endpoint magnitudes (small test
domain only). It independently checks universal emptiness. Explicit cases
include nonempty witnesses after late intersections, arbitrary-precision
bounds, and equivalent end-relative/omitted upper bounds. Full Python
suite: 13,659 top-level cases (102 explicit, 13,557 generated).
The bounded enumeration is qualification evidence, not the unbounded proof.

## Production G1 differential adapter

The independent reference still runs without the compiler. Export its
subtyping fixtures and generated shape grid, plus a mixed-lane grid and
deduplicated concrete membership witnesses, with:

    python3 scripts/export_g1_production_cases.py
    python3 scripts/export_g1_production_cases.py --check

The deterministic output is checked into the actual test tree at
`telos-semantic/tests/fixtures/tuples/relations.json` so regression tests
do not depend on keeping this plan directory at build time. The test
reader is `telos-semantic/tests/support/tuple_oracle.rs`.

Run from the repository root:

    cargo test -p telos-semantic --test semantic tuple_production_relation_matches_independent_oracle -- --nocapture
    cargo test -p telos-core --lib tuple_production_runtime_matches_independent_oracle -- --nocapture

The runtime suite checks all base/overlay relation directions and both
membership target representations. Nondefinitive outcomes fail the test.
The finite reference atoms map to disjoint nominal test types (Other to
Float); runtime uses actual VM primitive values. Canonical label spelling
is opaque here, not a qualification of source Symbol encoding.

## Qualification authority

Spec 40 owns independent reference/production differential evidence;
specs 41–43 own integration, performance and release qualification.
Historical case totals are not additive and do not establish production parity.
