# G1c — metadata and runtime Tuple topology

Status: IMPLEMENTED / FOCUSED_TESTED for the described topology and recipe changes. Full G1 remains open.
Predecessor: G1a focused-tested, G1b checked formation focused-tested.
Worktree feat/const-data; preserve existing unrelated changes.

## 1. Source audit and first implementation

- Four base/scoped closed/open Tuple branches have inconsistent checks;
  shared validation now checks owner/child proper kind, topological order,
  required presence, encoded arity, lane order and unique exact labels.
  Scratch label sorting is allocation-budgeted and does not reorder the shape.
- Runtime metadata and overlay Tuple translation now uses fallible canonical
  formation. Semantic-to-runtime reverse conversion now supports both open
  tails and preserves typed/unconstrained identity. Empty closed conversion
  uses Unit.
- No metadata version bump in this first topology patch. Canonical legacy
  identity policy (empty and literal bottom tails) and scoped template
  canonicalization remain to be qualified, not silently assumed.

## 2. Borrowed shape and portable import

- Introduced TupleShapeRef and TypeStore::tuple_shape, including Unit,
  independent borrowed fixed lanes, both tails, lane-relative checked access.
  Partition is linear (no allocation), computed once; not a slot proof.
- Existing structural classifier now borrows this view rather than cloning
  the entire Tuple. Canonical formation is still the producer-side authority.
- The two portable TypeV1 import paths now reject duplicate labels, late
  positional entries, noncanonical closed-empty Tuple and literal Never tails.
  The policy is reject/rebuild for these noncanonical proper wire identities
  rather than silent identity repair. No global schema version change.
- Added borrowed shape, runtime open-lane round-trip/admission and portable
  graph rejection regressions.
- Metadata schema compatibility: 28/28 passed before new matrix.
- New topology matrix: 1 test passed, 28 base/scoped closed/open cases.
- Runtime and semantic compilation/qualification in progress.

## 3. Runtime recipe and base metadata identity

- Added one normalization boundary for Tuple recipe results. Both base
  and overlay literal Never references close typed tails, empty closed
  results publish Unit, and required Never or typed Any remain distinct.
  Scoped open Tuple wire templates can now instantiate their fixed and
  remainder children and participate in the existing closure check.
- Base metadata now refuses noncanonical empty Tuple, closed OpenTuple
  and literal Never remainder identities, with a rebuild diagnostic.
  This is an explicit rejection policy for affected legacy shapes, not
  a global schema bump. Scoped template representation migration remains
  separate; valid scoped bound tails are not rejected.
- Static metadata import now supports OpenTuple using fallible formation.
- Runtime conversion and ordered membership tests: 2/2 passed after the
  first topology patch. Borrowed shape + portable graph suite: 7/7 passed.
- A first semantic integration test build exposed a wrong import path in
  the new test; corrected to types::store::artifact, then passed.
- Final metadata schema_compat suite: 30/30 passed (includes the 28-case
  topology matrix and 4 noncanonical identity negatives).
- Final semantic stable_tuple filter: 8/8 passed, including the static
  metadata OpenTuple round-trip.
- Final runtime recipe/membership/conversion suite: 3/3 passed. Initial
  build needed one mechanical test-only OpenTupleTypeRef import correction.
- Adjacent runtime environment suite: 17/17; runtime relation suite: 8/8
  (includes two of the focused runtime regressions).
- Structural classification suite: 2/3 passed. Both shape/descriptor tests
  passed; pre-existing structural Universe identity assertion compares
  universe:reflect.structural with universe:reflection.structural. Its
  test and identity source were not changed by this batch. Record as
  unrelated baseline failure; do not modify the assertion or Universe.
- Adjacent semantic schema_v10 export test: 1/1 passed.
- Scoped git diff --check passed; all invoked processes finished.

## 4. Remaining G1 qualification

- Run the production differential adapter against scripts/cases/subtyping
  and generated membership/subtyping witnesses; not yet implemented.
- The borrowed shape view checks ordered partition and canonical tail/empty
  state; duplicate/kind validation is producer-side. Audit remaining raw
  interning producers before using it as executable evidence. The relation
  reducer still uses its existing owned lane vectors; no performance claim.
- Complete scoped semantic/wire identity migration, including empty template
  representation and open Tuple scoped semantic terms. Runtime scoped
  instantiation support is not equivalent to compiler-wide scoped support.
- Overlay interner is still a general trusted API; audit all direct Tuple
  construction sites and recipe producers. Exact metadata reflection and
  source-free artifacts need broader qualification before projection authority.
- Dedicated deep static application and source bottom-tail regressions remain.
- Full release/workspace, GC stress, and fixture qualification not run.
  The previous unrelated semantic library-test compile blockers have not
  been repaired or requalified.

Verification classification: focused-tested, with one adjacent baseline
failure. Final distinct passing tests in this batch: 67 (30 metadata schema,
8 semantic Stable Tuple, 17 runtime environment, 8 runtime relation,
1 runtime membership, 2 structural classification, 1 semantic metadata).
No new stage, commit, push, Universe edit, or existing fixture/spec edit.

