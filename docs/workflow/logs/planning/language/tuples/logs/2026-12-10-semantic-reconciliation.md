# Stable Tuples — targeted semantic reconciliation

Date: 2026-12-10. Branch: feat/const-data. HEAD:
c444b3e7670cf6b76e9f4fe9971f90b818411355 (dirty working source).
Scope: normative/implementation specifications, independent reference
kernels and target fixtures. No production edits by this pass. Preserve
G1a/G1b changes and their separate focused-test evidence.

## Findings and decisions

The earlier independent audit discovered 113 false empty-slice claims
across 1,352 small endpoint combinations on a homogeneous open Tuple.
The Python oracle used samples of max(a,b), where the final affine piece
could begin beyond the sampled region. Example 10..-10 is nonempty for
N>=21. The standalone Rust kernels already proved raw margins and the
final slope. Reconcile normative 25, Python and both Rust references:
prove raw affine margins at both breakpoint sides and minimum; prove
final slope, then perform descending-empty normalization for concrete
execution. Test Whole then Empty, fixed prefix/suffix, remove fixed
prefix with universally b=N, otherwise envelope. A present inclusive -1
upper is equivalent to an omitted upper when b=N universally; previously
Rust and Python differed in this case. No endpoint-magnitude iteration in
the analytical algorithms.

Retain the current ratified Unconstrained/Typed(Any) declaration
distinction (equal admission, distinct canonical reflection identity);
retain common-fixed-coordinate dot admission and behavioral precedence.
Do not promote guaranteed variable-coordinate union lookup to dot
projection, or richer suffix/cardinality/partial-lane/finite-union
inference, within this repair. These remain explicit future language
extensions. labelAt literal invalid coordinates retain ordinary raising
behavior, not the static-impossible subscript diagnostic.

## Audit disposition

| Finding | Disposition |
| --- | --- |
| AUD-001 | Raw-affine proof reconciled; reference regression passes. |
| AUD-002 | G1a source fix and focused test already recorded; full production qualification open. |
| AUD-003 | Checked physical coordinate requirement retained; implementation/forgery tests open. |
| AUD-004/005 | Preserve lane-aware construction and exact Symbol authority; implementation open. |
| AUD-006 | G1b checked formation landed; full metadata/import validation remains G1c. |
| AUD-007 | Keep canonical declaration distinction; G1a admission correction recorded. |
| AUD-008/009 | Explicit observation vs transformation variance and three-way inhabitance evidence; dependent proof outcomes preserved. |
| AUD-010/011 | Runtime overlay ordering and complete reflection remain production gates. |
| AUD-012/013/014 | Retain existing precision/dot policy; defer richer shape evidence and union projection extensions. |
| AUD-015 | Add two populated union Option arms and nested Option fixture; actual ABI qualification open. |
| AUD-016 | All scalar labels reserve before payload on runtime failure path; host effect witness still required. |
| AUD-017 | Require immutable backing slot contents and overlap-safe transfer, not just live frame; repeated forwarding fixture added. |
| AUD-018/019 | Typed interning/fingerprints distinct from ordinary equality; source-ordered residual plan required until order-sensitive work resolves. |

Other clarifications: checked proper-type / kinded expansion bridge
(spec 03), postfix ordinal chain lexical boundary (06), reflection
acquisition validation/planning/allocation/reification costs independently
qualified (22). Implementation specs 00–08 aligned with these decisions.
No new public grammar, runtime representation or compiler feature added.

## Executed verification

- Python standard-library oracle: 13,659 top-level cases, 102 explicit +
  13,557 generated. Original 4,187 baseline retained; +8 explicit and
  +9,464 generated. Slice domain 29 explicit +12,056 generated. New
  boundary sweep independently selects concrete indices across all
  1,352 endpoint combinations and 7 minimum cardinalities, through a
  horizon beyond summed endpoint magnitudes in this finite test domain.
- Isolated std-only Rust reference: 7/7 test functions passed, including
  7,200 shape/range combinations with independent concrete comparison.
- Isolated offline locked BigInt Cargo reference: 9/9 test functions
  passed, including 7,200 small-grid parity comparisons with the bounded
  reference plus arbitrary-precision endpoint regressions. These parity
  comparisons are not additional independent semantic cases. Temporary
  isolated build targets removed; production target untouched.
- Source fixture count remains 39; 498 expectation directives (236 value,
  204 type, 22 runtimeType, 11 staticValue, 14 presence, 11 slot).
  Seven existing source fixtures extended.
- Old development binary target/debug/telos dev parse: five changed
  fixtures parse directly (option-results, subtyping, type-reflection,
  runtime-errors, escape-and-forwarding); slicing and structural-projection
  fail at existing ordinal syntax. Both parse in temporary ordinal-to-
  subscript syntax probes, including explicit replacement of .0.1 by
  [0][1]. This is not a test of the target ordinal grammar or typing.
- Existing historical manifests preserved. Current scope and per-file
  SHA-256 evidence in scratch/verification-semantic-reconciliation-2026-12-10.json.

## Remaining qualification

No production compiler, native ABI, actual Telos fixture execution,
source-free artifact, corruption, GC, layout or performance certification
by this pass. The target expectation runner is not implemented. G1a/G1b
focused tests are historical evidence of separately implemented work,
not rerun here. Preserve their known unrelated semantic lib-test compile
blockers. Next production step is G1c: normalized borrowed shape access,
portable base/scoped validation, runtime overlay/recipe relation parity
and artifact round trip. No structural proof publication until those gates
are met. Add actual host duplicate-label effect witnesses, generic
inhabitance outcomes, typed static identity/residual resumption tests and
overlapping-window stress at the respective implementation milestones.
No staging, commits, pushes, production build-cache changes or edits
outside the Stable Tuples planning workspace.
