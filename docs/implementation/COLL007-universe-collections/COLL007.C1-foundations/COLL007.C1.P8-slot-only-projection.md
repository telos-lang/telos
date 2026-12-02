# P8 — Slot-only structural projection and static iteration

Worktree: const-data, feat/const-data. Partial TASK-0454 continuation.

## Implemented

- Separate observable nominal data projection materialization from the complete
  constructor/layout materializer. Exclude slot-only components before their
  type substitution. Preserve canonical DataComponentIds and complete state.
- Apply the projected shape to structural classifier consumers, including
  compile-time structural descriptors and type iteration.
- Static data value iteration validates owner, constructor and stored component
  identity/order, then walks only projectable component indices. Charge the
  scan against static fuel. Restrict the special fixed Record facade decoding
  to the canonical Universe Record owner, rather than arbitrary record/variant
  payload pairs.
- Correct checked unordered value iteration mode and record constructor mapping
  to use the declared external label rather than the local backing name.
- Diagnose ordered visible components following hidden state using
  data.projection_order. Reject expansions after slot-only ordered state
  conservatively until empty-expansion proof is supported.
- Filter slot-only descriptive declaration metadata using existing private
  storage viewer/caller authority intersection; no artifact schema change.
  Privileged descriptive metadata retains original source indices and cannot
  manufacture a getter. This uses the current same-module private metadata
  convention; it is not a general implementation of all projection visibilities.

## Verification

Initial shape regression passed. After adding projection-order validation,
2/2 slot-only structural regressions passed. Initial ordered static sum and
type count passed. Unordered record regression exposed incorrect iteration
mode and construction mapping; see logs for the initial failures and retry.

## Open

- Nominal data patterns are not implemented by the existing tuple/record
  pattern checker; variant projection matching, case-slot syntax and full
  visibility syntax remain open. Do not claim complete decomposition privacy.
- TypeStore::format_value renders all static data/variant payloads without
  declaration/viewer authority; diagnostic rendering needs a separate
  authority-aware path. Public structural observations still need coverage.
- Portable exact-case evidence, nested Option specializations, canonical
  source baseline and storage integration remain open. No PersistentVector
  promotion or complete workspace certification.

## Verified outcomes

- Structural reflection suite: 4/4 passed, including both new slot-only
  regressions (ordered and unordered shapes, all-hidden product, suffix rule).
- Static for suite: 3/3 passed after fixing record constructor label mapping;
  the new regression proves ordered values sum to 5, type count is 2, and
  unordered values sum to 7 despite hidden value 1000. Existing checked-mode
  and open-tail regressions pass.
- Initial runtime suite: generic owner access and complete-state exactness
  passed, including no synthesized slot-only getter. Reflection fixture
  failed at obsolete postfix match syntax; corrected to prefix match.
- Task validation and index check passed; scoped git diff --check passed.
- Existing dirty artifact was refreshed automatically by core test bootstrap
  after producer fingerprint change; do not reset concurrent work.

Runtime retry: owner-access/exactness again passed. Reflection fixture passed
the previous syntax boundary but failed because inline REPL compilation does
not admit universe.reflect imports. Converted the fixture to an explicit
temporary Archon project, following existing data integration fixtures.
The converted reflection fixture has not yet executed; viewer authority
filtering is therefore implemented but not end-to-end verified.

Final distinct positive tests: 8 (4 structural, 3 static for, 1 runtime).
One reflection integration remains unverified after fixture correction.
