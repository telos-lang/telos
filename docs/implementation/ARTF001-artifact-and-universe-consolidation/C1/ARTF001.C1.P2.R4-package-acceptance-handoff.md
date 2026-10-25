---
id: ARTF001.C1.P2.R4
kind: handoff
status: IN_PROGRESS
completion: PARTIAL
verification: BASELINE_BLOCKED
date: 2026-10-24
---

# Continue after package acceptance

Use `CHECKPOINT.md` as shared state and the companion package acceptance
receipt for the exit matrix and CI observation. Work in `.worktrees/artifact`
on `feat/artifact-universe-consolidation`; preserve the separate dirty main
checkout. The earlier focused-closure records describe the delivered query
test migration at `3690f668e`.

## Established interfaces and invariants

- The compatibility importer remains test-only. Query-owner tests use the
  current private production resolver and explicit V5 owner catalog.
- Callable traversal assigns data-construction ordinals canonically. Runtime
  roots are ordered before exporter allocation and positional reference
  construction. Stable parameter ordering uses owner-relative ordinals.
- Owned metadata rows and declaration callable references have canonical
  producer order. Generic declaration order remains intact.
- Metadata header provenance consumes the same effective stable project
  identities as exported owners. The explicit package source fingerprint is
  preserved. Do not restore physical checkout paths for published packages,
  omit header fields from construction digests, or introduce another identity
  authority.
- `exact_metadata_digest` still hashes the complete serialized bundle.
  Runtime descriptors, recipes, layouts and positional mappings are unchanged.
- Real SlotMap executable-package build/load/run after source removal, complete
  package byte determinism, hostile admission controls and the diamond
  dependency test passed. Preserve the source-unavailable negative control,
  zero-bootstrap assertions and valid retries after hostile rejection.
- All three existing SHA-1 vectors passed through both VM routes. Their typed
  expected Lists implement the accepted sequence-family rule. Do not change
  the hash algorithm, equality semantics, long input or octets to repair this
  fixture again. The isolated project avoids unrelated UUID getter conflicts.

## Reuse and limits

`PHALCOM_TEST_FULL_TELOSC_PATH=/tmp/artf001-closure-current-universe.telosc`
reuses the local full Universe fixture. Direct test-binary execution requires
`RUST_MIN_STACK=33554432`, as configured for Cargo. The package determinism
proof holds that Universe input fixed; it does not certify construction
determinism of fresh Universe artifacts.

The focused package slice is implemented. Full P2/general-artifact acceptance
remains withheld: broader failures and remaining certification limits are
recorded in the acceptance receipt. Do not infer whole-load allocation
certification from the passing query-closure allocation test, or promote P3
from package execution alone.

Read the interim exit matrix before choosing further work. Established baseline
failures were recorded; three core failures still need comparison. Keep the receipt,
session-parent, provenance, memory and Universe fixes already present at the
starting revision. No architectural amendment was required for this slice.

## Stop boundary and delivery state

This handoff was prepared after the first broader gate sequence, before the
user later authorized delivery. The continuation is now committed and pushed;
its focused CI result is pending. No validation process remains running. Do
not report a CI PASS until the new workflow run completes.

Production changes are confined to `modules/compile.rs`,
`modules/semantic_lowering.rs` and semantic `metadata/export.rs`. Other task
changes are the acceptance test/registration, diamond controls, UUID SHA-1
fixture, source-denial workflow and these records. Preserve the earlier
focused-closure records as the first delivered slice.

The final core clippy pass is `/tmp/artf001-final-clippy-core-clean.log`.
It typechecked two equivalent test-only cleanups: sorting by the borrowed
callable key and borrowing a single dependency slice instead of cloning its
bytes. No runtime test was repeated after those changes. Existing warnings
remain outside the changed lines; the new acceptance file has none.

## Exact next queue

Do not repeat the completed artifact/parity parents or restart the full parse
runtime corpus by reflex. The broader core command was canceled after
1147.21 seconds inside that corpus, after 28 completed passing parents. Its
test and four CLI processes were terminated. The aggregate command is
incomplete, and two source SlotMap parents were never reached.

`/tmp/artf001-supplemental-gates.py` is prepared but **has not been run**. It
executes this queue serially and writes
`/tmp/artf001-supplemental-gates.json`:

1. Current worktree: `cargo test -p phalcom-core --test core
   modules_slotmap_package -- --nocapture --test-threads=1` (two remaining
   source SlotMap parents).
2. Current worktree: only lower-crate test targets skipped after their first
   failures, with `--no-fail-fast`. Type-meta still needs `static_int`.
   Compiler-artifact still needs enum requirements, stable identity and both
   static-value targets. Modules still needs all integration targets after
   `builtin_catalog`, especially package authority/receipt rejection. The
   script derives these target lists from the completed logs so it does not
   repeat already-executed targets.
3. Lower-crate doctests.
4. Untouched predecessor: four core library selectors, two test threads:
   `method::tests::method_selector_round_trip_including_init_prefix`,
   `modules::canonical_artifact::temporary_loaded_publication_allocation_census::temporary_current_loaded_publication_allocation_census`,
   `modules::compile_session::tests::retained_random_fixture_replacement_publishes_current_source`,
   `vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work`.
5. Untouched predecessor: the two semantic integration failures,
   `declaration_metadata_read_records_declaration_shell_dependency` and
   `legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains`.

The predecessor is a `git archive` of untouched HEAD, not a modified checkout:
`/var/folders/jf/p7qvhf1s29b2fdxg3hl8l7z00000gn/T/artf001-predecessor-yh73241b`.
Its pointer is `/tmp/artf001-predecessor-path.txt`. The script uses the artifact
worktree's target directory to reuse dependency builds; source files remain
separate. No predecessor command has run. The allocation census, retained
Random recipe and bootstrap count remain classification C until that evidence
is acquired. The census currently observes query boundary allocator delta
1315781 against ledger delta 0. Do not weaken that assertion or add a Random
fallback.

If the scratch archive disappears, recreate it from exact revision
`3690f668ea67dd0041161c88430a654f3dada88c`, not a later HEAD containing this patch.

## Evidence locations and remaining completion

- `/tmp/artf001-final-gates.json`: all executed broader commands. The canceled
  core partition is explicitly marked `CANCELED`.
- `/tmp/artf001-completed-core-boundaries.json`: the 28 completed passing
  parents and the incomplete corpus parent.
- `/tmp/artf001-scoped-format.json`: formatter differences do not overlap task
  changes. Repository-wide formatting remains red at unrelated lines.
- `/tmp/artf001-core-corpus-canceled.json`: cancellation reason and owned process
  tree.
- Focused logs are listed in the walkthrough; broader logs are listed in the
  receipt. The source-denied and determinism failures from the original
  handoff are now resolved; do not restart their diagnosis.

After the queue, classify failures using live evidence and update checkpoint
and receipt before promoting P2. Observe the semantic consolidation and
source-denial workflows at the delivered revision. The workflow change has
been pushed but is not represented as a passing gate.
