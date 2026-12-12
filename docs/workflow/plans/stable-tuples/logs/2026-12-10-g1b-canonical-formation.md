# G1b — checked canonical Tuple formation

Status: CHECKED FORMATION IMPLEMENTED / FOCUSED_TESTED. Full G1b/G1 open.
Predecessor: G1a implemented and focused-tested; see its separate log.

## 1. Verified source seams and scope

- TypeStore::open_tuple asserts on wrong kind, duplicate labels and order;
  literal Never tails currently remain open. Unit closure currently occurs
  only when both raw remainder states are closed.
- Substitution, environment materialization and projection normalization
  already reconstruct through open_tuple; deep checker normalization
  currently bypasses it and ignores tail applications.
- Source annotation elaboration already diagnoses kind/order/duplicate
  failures, but still ends in the asserting constructor.
- Validated static metadata import for closed Tuple still uses tuple().
  Full open/base/scoped metadata topology and portable artifact versioning
  remain G1c; do not silently normalize old artifact identities here.
- Add a checked constructor with an internal trusted wrapper; preserve
  label order, distinct Typed(Any) identity, and required Never components.

## 2. Implementation

- Added TupleFormationError and TupleLane, try_tuple and try_open_tuple.
  Validate local TypeId bounds, proper kind, unique exact label spellings,
  positional-before-labeled order and encoded fixed arity before interning.
  The trusted wrapper remains for existing internal consumers.
- Literal Never tail normalizes to closed; closed empty becomes Unit.
  Required Never and Typed(Any) remain distinct canonical forms.
- Migrated direct non-expansion source annotation and closed static metadata
  import to fallible formation. Deep static-type application normalization
  now visits both tails and routes changed shapes through the constructor.
- Added two semantic regressions: malformed formation never publishes
  a new TypeId, and substitution of Never into both tails closes the shape.
- Not yet verified against production compilation.

## 3. Focused verification

- cargo test -p telos-semantic --test semantic stable_tuple -- --nocapture:
  PASS, 5 selected / 5 passed (2867 filtered, 0.01s execution, 63.49s process).
  Both malformed formation and direct/checked substitution regressions passed;
  all three G1a semantic cases still pass.
- No new production type formation warnings/errors in the focused build.
- Scoped diff --check passed. Existing explicit-generic syntax edits in
  checker/context.rs are preserved.
- Remaining: adjacent annotation/substitution test filters, final runtime
  regression on the updated dependency, G1c import and metadata authority.
- Adjacent annotation suite: 78 selected / 78 passed (2.93s).
- Adjacent substitution suite: 7 selected / 7 passed (0.00s).
- Final runtime regression against the rebuilt semantic dependency: PASS,
  1 selected / 1 passed (709 filtered, 0.01s execution, 35.02s total process).

## 4. Remaining gates and takeover

- Normalized borrowed shape API including Unit, with invariant validation
  before exposing authoritative lane partitions; no new slot authority yet.
- Dedicated source bottom-tail and deep static application regression,
  including both typed tails; current annotation suite and direct substitution
  are green but do not exhaust these cases.
- Direct Tuple import publication bypasses:
  telos-semantic/src/artifact/type_import.rs (TypeV1::Tuple, tuple_type),
  telos-semantic/src/types/artifact.rs (TypeV1::Tuple, tuple).
  Validate/normalize under explicit artifact compatibility/version policy,
  not a silent mutation of a portable fingerprint.
- telos-type-meta/src/validate.rs: four base/scoped closed/open Tuple
  validation branches. Reject malformed label/order/kind/presence topology.
- telos-core/src/typing/relation.rs: open Tuple reverse conversion,
  runtime relation parity, overlay and recipe topology.
- Full G1 oracle adapter, source-free and malformed artifact qualification;
  no physical-coordinate or projection proof publication until complete.

Final focused evidence on this tree: 5 new semantic tests, 78 annotation tests,
7 substitution tests, 1 runtime test, all passed (91 distinct tests). No full
workspace, release or GC stress certification. Existing semantic lib-test
compilation failures recorded in G1a remain untouched. No staging, commits,
pushes, cleanup, Universe source or fixture changes by this batch.
