# F-007: telos-core tests rewrite the committed `artifacts/universe.telosc`

**Status:** resolved (`352e7e8dd`, option A). The cause (stale fingerprints after the signature-hash change) is probable, not confirmed. The regenerated artifact is committed with that change, and a re-run of `canonical-bootstrap-stack` leaves its hash unchanged.
**Index:** [README](../README.md). **Run:** [2026-10-31 partial run](../2026-10-31-telos-partial-run-s01-member-const.md).

## Symptom

After a `telos-core` test run, `git status` shows `M artifacts/universe.telosc`. No source file for the artifact was edited.

## Analysis

- `.cargo/config.toml` sets `TELOS_UNIVERSE_ARTIFACT` to `artifacts/universe.telosc`. The config comment says a stale artifact is rebuilt in place under a lock. The store is `telos-core/src/modules/universe_artifact_store.rs`.
- The S01 change adds `is_const` to `hash_member_signature_structure` (`telos-ast/src/structural_hash.rs`). That function feeds the signature input fingerprint (`telos-semantic/src/db/fingerprint.rs`). Every member's signature hash changes, so the committed artifact's recorded fingerprints no longer match.
- Not verified: the exact staleness check, and whether the artifact differs only in fingerprints. Check with `git diff --stat` and a byte-level comparison of the old and new artifacts.

## Options

A. Regenerate and commit `artifacts/universe.telosc` together with the S01 change.

B. Keep `is_const` out of the hash while it is `false`, so existing members hash as before. Changes the hash scheme, so it needs review.

C. Revert `artifacts/universe.telosc` to `HEAD` and accept an in-place rebuild on every run. Noisy, and the working tree stays dirty.

## Next steps

1. Pick A, B, or C. The working copy currently holds the rebuilt artifact, uncommitted.
2. Re-run `cargo test -p telos-core --lib` and confirm the artifact is either committed or stable.
