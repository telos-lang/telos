---
status: IN_PROGRESS
completion: IMPLEMENTED
verification: BASELINE_BLOCKED
branch: feat/const-data
starting_head: 7633aed0b02751e8645f6ce86c323e309b3857ce
retired_plan: dbaf71907:docs/plans/unblock-ecom/telos-patch-1-luna-implementation-plan.md
---

# Patch 1 walkthrough: durable case-local trait authority

## Result

Patch 1 now carries checked case-local trait-operation authority through native
semantic analysis, V48 semantic-world artifacts, validation, source-free
import, and semantic fingerprints. Executable capture still rejects
`InvokeCaseTraitRequirement` at the existing guard.

The supplied plan has no checkpoint record or stable `PROGRAM.Cn.Pn` ID. This
walkthrough and its handoff sit beside the plan; no competing checkpoint state
was introduced.

## Implementation

- `CaseTraitDispatch` retains the exact constructor `TypeParameterId`, the
  owning match arm and variant, selected trait requirement and evidence slot,
  operator kind, and both operand expression IDs. The existing identical-rigid
  and closure-boundary checks remain in place.
- Semantic-world V48 stores a sorted side table with callable-local expression
  ordinals. V47 reads no case authority. Structural validation checks local
  rows; proof validation checks the match arm, case instantiation, rigid
  binding, local conformance, trait requirement, operator profile, and slot.
- Export emits the checked certificate. Source-free import restores it through
  owner-aware type-parameter relocation and rejects missing or misaligned rows.
- Fingerprinting includes every certificate field, uses portable semantic
  identities, and excludes source ranges.
- The artifact tests cover the V48 codec and V47 compatibility. Semantic tests
  cover exact round-trip, hostile mutations, fingerprint changes, and the
  native fail-closed cases.

## Verification

Focused checks passed:

- `RUSTFLAGS='' cargo check -p telos-compiler-artifact`
- `RUSTFLAGS='' cargo check -p telos-semantic`
- `RUSTFLAGS='' cargo check -p telos-core`
- `RUSTFLAGS='' cargo test -p telos-semantic source_free_import_restores_case_trait_dispatch -- --nocapture`
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic comparison_on_opened_case_uses_its_bound_and_has_closed_result -- --nocapture`
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic case_local_ordering_authority_fails_closed_outside_its_proven_profile -- --nocapture`
- `RUSTFLAGS='' cargo test -p telos-compiler-artifact case_trait_dispatch -- --nocapture` (2 tests)
- `RUSTFLAGS='' cargo test -p telos-core --test core source_case_ordering_cannot_be_exported_as_caller_slot_dispatch -- --nocapture` (1 test, 117.80 seconds)
- The focused semantic-library case-trait fingerprint and deferred-import tests passed (5 tests).
- `git diff --check` and targeted formatting checks for changed Rust hunks passed.

`cargo fmt --all -- --check` did not pass. It reported formatting differences
across the existing workspace, including unrelated files. Those files were
left untouched. The workspace formatting gate remains unresolved; no broad
formatting pass was applied.

The integrated review also found two missing acceptance checks: slot parity
does not compare every portable `(key, slot)` pair with
`GenericEvidenceLayout::build`, and V47 coverage tests the schema-gated row
wrapper rather than a complete legacy callable-analysis record with the
appended field absent. Patch 1's implementation exists, but its acceptance
record remains open until those checks are added.

No workspace test suite or Ecom runtime test was run. Patch 1 does not enable
runtime capture.
