# G1a — ordered Tuple relation and membership

Status: IMPLEMENTED / FOCUSED_TESTED (G1a only).
Baseline: feat/const-data, c444b3e76; dirty checkout with existing staged reports,
compiler, parser, semantic and fixture work preserved. No edits to existing
normative specifications or Universe.

## 1. Source confirmation and regression additions

Authority: spec 02, 04, 25; impl-spec/01; implementation/README ST-01.

- Semantic relation already enforces ordered labels but excludes Unit/Tuple
  cross-relations and rejects Unconstrained -> Typed(Any).
- A required literal Never remains a Tuple node but does not yet establish
  ordinary bottom subtyping.
- Runtime membership finds fixed labels anywhere and filters remainder by
  name, contradicting ordered semantic relation. TupleView already supports Unit.
- Added three direct semantic tests and one base/overlay runtime test before
  changing production logic. No pre-patch test execution yet.
- Scope: preserve legacy Pack and keyed Record policies; no executable slot
  authority or artifact format changes in this slice.

## 2. Production patch

- Unit uses the same ordered product reducer as Tuple with an empty closed
  lane pair; typed Any tail is normalized only in the Tuple relation view.
- Direct required Never establishes bottom subtyping after proper kind checks;
  no TypeId rewriting, recursion, or slot proof is introduced.
- Tuple runtime membership checks required labeled prefix coordinates before
  payloads and checks the contiguous suffix against its tail bound.
- Tuple snapshots now reject failed physical reads as Unavailable; the source
  is temporarily rooted across recursive payload checks. Legacy Pack matching
  remains unchanged; keyed Record code is untouched.
- Next: focused compile/test feedback; full G1 remains open.

## 3. Initial verification and baseline blocker

- Scoped git diff --check passed; reverted unrelated rustfmt-only hunks.
- cargo test -p telos-semantic --lib stable_tuple -- --nocapture failed to
  compile unrelated existing tests (four E0061 missing data_semantics arguments
  in artifact/export/{checked_body_roundtrip,proof}.rs; E0425 in db/query.rs
  where a perf-observability-only helper is called without that feature).
- The export signature addition is present in the pre-existing dirty diff.
  Neither error involves the Tuple changes; no unrelated test edits made.
- Moved the three new semantic cases to the canonical integration-test
  hierarchy to bypass the unrelated library-test compile blockers.
- cargo test -p telos-semantic --test semantic stable_tuple -- --nocapture:
  PASS, 3 selected / 3 passed (2867 filtered, 0.01s test execution, 25.33s
  total process). Unit, Any admission, bottom identity, ordered relation.
- Extended runtime regression to check an unresolved nominal plus a definite
  bad suffix (NotMember dominates Unavailable), and unordered Record parity.
  Kernel VM sufficient; no full Universe bootstrap required for new test.

- cargo test -p telos-core --lib stable_tuple_ordered_membership_base_and_overlay
  -- --nocapture: PASS, 1 selected / 1 passed (709 filtered, 0.01s test
  execution, 38.35s total process).
- Both focused processes exited 0. No full crate or workspace certification,
  no runtime subtype translation / artifact validation gate, no GC stress test.
  The semantic library-test baseline blocker remains independently open.
- Next: G1b checked formation, literal bottom-tail normalization and
  substitution/deep-normalization consumers.
