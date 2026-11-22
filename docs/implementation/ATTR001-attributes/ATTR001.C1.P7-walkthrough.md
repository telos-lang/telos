---
id: ATTR001.C1.P7
kind: walkthrough
status: COMPLETE
completion: COMPLETE
verification: FOCUSED_TESTED
---

# ATTR001.C1.P7 — Completion Walkthrough

## Delivered

- Preserved exact callable provenance on reflected method descriptors and
  reused the canonical callable reflection resolver for attribute applications.
- Canonicalized executable attribute semantic-pool recipe IDs together with
  every attribute-section root that refers to them, including descriptors,
  evidence, witnesses, registrations, representations, and reflection rows.
- Relocated canonical physical runtime types by structural fingerprint when a
  package metadata pool changes node ordering.
- Shared route-aware declaration-surface fingerprinting across live query,
  aggregate, and artifact-import paths.
- Updated the storage/reflection fixture to assert the authoritative ordinal
  (`15,1,1`).

## Verification evidence

- `RUSTFLAGS='' cargo check -p telos-core --lib` — passed.
- Focused four-path storage/reflection equivalence — passed, 1/1.
- Complete `modules_attribute_artifact_equivalence` module — passed, 4/4.
- `RUSTFLAGS='' cargo test -p telos-semantic fingerprint --lib` — passed,
  33/33.
- `git diff --check` — passed.

The repository still contains unrelated staged/unstaged URL and documentation
changes. They were not modified or included in this work unit. Broad workspace
build certification passed. Workspace formatting is blocked by pre-existing
rustfmt drift; workspace tests are blocked by the unrelated Archon v1 lockfile
fixture expecting `checksum` while the serializer emits `source-digest`; and
workspace clippy is blocked by the pre-existing `large_enum_variant` denial in
`telos-ast`. The remaining Phase 9 feature matrix is deferred, so this record
claims focused verification plus a passing workspace build, not release
certification.
