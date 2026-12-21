# G2a2 — Unordered expansion admission and exact Symbol consistency

Branch feat/const-data, HEAD c444b3e76. Partial G2a implementation,
FOCUSED_TESTED for the parser/checker/static Record/native effect slice.
Full runtime integration and exact nonliteral static key demand remain open.
Concurrent changes preserved.

## Implemented

- Canonical exact Symbol encoder now supplies Pack static argument labels,
  explicit Record type Symbol keys, literal computed Record keys, and
  static Record evaluator label spelling. Reject selector patterns in
  exact parser-label contexts. Do not widen the heterogeneous FieldKey
  domain or add grammar sugar; direct subscript label syntax differs
  between current product grammars.
- Labeled Tuple expansion from known Record rows and canonical Map/MutMap
  applications: never infer ordered fixed entries from unordered
  presentation; retain preceding fixed Tuple prefix, join possible
  payloads into labeled remainder. Preserve known required Record label
  collisions and existing non-Symbol Record diagnostic. Map keys and
  anonymous Record tails retain runtime per-entry Symbol admission.
  Symbolic Record tails remain unresolved instead of being fabricated.
  Complete expansion does not admit Record/Map; explicit invalid-source
  diagnostic owns the failed construction. Positional unresolved
  iteration evidence is not converted into a definite type rejection.
- Contextual typed tail expectations are applied only after proving the
  current contribution is past all target fixed entries. Withhold
  expectations after unavailable prefix evidence. Carry invalid label
  diagnostic cause into construction status. Never computed key/required
  widened scalar and literal Never expansion source do not silently
  collapse to a successful Unit shape.
- Native execution-floor regression verifies computed key expression
  changes state to 1, then duplicate reservation raises before payload
  changes state to 99. No source-authored Universe required.
- Added full checked compiler/VM Record/Map expansion probe, pending
  bootstrap repair. No ABI changes.

## Verified

| Suite | Result |
| --- | --- |
| cargo test -p telos-ast --test integration family_selector_syntax -j 2 | 14 passed |
| cargo test -p telos-ast --test integration record_field_key -j 2 | 7 passed |
| cargo test -p telos-semantic --test semantic foundations::expression_composition -j 2 | 32 passed |
| cargo test -p telos-semantic --test semantic stable_tuple_shared_symbol_authority -j 2 | 1 passed |
| cargo test -p telos-core --test core stable_tuple_duplicate_computed_reservation_precedes_payload_effect -j 2 | 1 passed |
| git diff --check | passed |

55 distinct passing tests in this batch; some overlap earlier slices.
Parser probe uses quoted subscript spelling in argument pack because
direct #[_] label is not admitted there. Static Record probe uses
computed literal selector Symbols because direct selector-shaped Record
literal labels are not accepted by the present grammar.

Full runtime run (stable_tuple_ excluding source-denied package test):
all three tests failed before assertions in Universe artifact refresh,
with collection.range_map associated lookup lowering unavailable.
The earlier G2a runtime parity test failed at the same bootstrap boundary.
This is not independently established as a predecessor defect: there are
concurrent compiler/checker edits, and the current batch changes producer
fingerprints. Universe artifact file remained present; no freshness
bypass, manual replacement or source modification was performed.
The isolated native probe initially used a class constructor and failed
on missing canonical constructor authority in context-free interpretation.
Replaced the probe with module state and conditional expressions to
isolate the intended builder behavior; both key evaluation and payload
non-evaluation are asserted, and the probe passes.
Full checked Record/Map runtime probe remains active, not ignored.
No claim of full runtime parity or release qualification.

## Static key scheduling

Read the actual session and query paths. Preliminary module binding
authority predates ordinary body queries, while P7 constant evaluation
can itself consume checked callable programs. A wholesale P7 reorder
would introduce a body/constant acquisition dependency cycle.
Do not restore the eager constant read or infer different shapes based
on cached constant availability.

Added scratch/g2a-static-key-demand-integration.md with source-confirmed
phase ordering, demand transport and replay requirements, explicit
constant/body cycle and cached dependency invalidation obligations.
Added fixtures/tuple-static-construction-keys.telos as a target fixture
for const, alias and runtime shadowing; not production-qualified.
No completed static demand scheduler or durable contribution side table
is claimed.

## Next

- Repair/attribute Universe refresh blocker and rerun full checked runtime
  tests, including source-denied package qualification.
- Implement exact static-key demand/replay with the session-owned driver
  and checked callable acquisition boundary. Preserve lexical binding
  identity and value dependency fingerprints; do not use incidental
  readiness. Then implement durable contribution products per spec 27,
  static labeled Tuple values/residuals per 28, and G2b solver.
- General Record/Map symbolic bounds, MutMap integration, runtime key
  rejection/GC, and complete static evaluation remain to qualify.

No commit, push, staging, cleanup or full-workspace/release certification.
