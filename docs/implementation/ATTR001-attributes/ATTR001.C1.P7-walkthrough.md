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
build/test/clippy certification and the remaining Phase 9 feature matrix are
deferred; this record therefore claims focused verification, not release
certification.
