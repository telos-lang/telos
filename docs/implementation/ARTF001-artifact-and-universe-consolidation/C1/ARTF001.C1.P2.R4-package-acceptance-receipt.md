---
id: ARTF001.C1.P2.R4
kind: acceptance
status: IN_PROGRESS
completion: PARTIAL
verification: BASELINE_BLOCKED
date: 2026-10-24
---

# Interim package acceptance receipt

**Decision: final P2/general-artifact acceptance is WITHHELD.** The focused
package execution, determinism, hostile-control and SHA-1 objectives passed.
Broader verification has failures and incomplete coverage. The user requested
a stop at the next logical boundary before baseline comparison and delivery.

Validated source is `3690f668ea67dd0041161c88430a654f3dada88c` plus the
committed package-acceptance continuation described in the walkthrough. At
receipt preparation, nothing had been staged and no new commit, push or CI run
had been produced.
Both focused jobs at the delivered query-test revision passed in
[run 40075434005](https://github.com/aureat/phalcom-lang/actions/runs/40075434005).
That run does not certify the later producer changes; their focused CI result
is pending.

## Focused results

| Objective | Completed evidence |
|---|---|
| Canonical metadata producer order | Opposite insertion-order regression passes. |
| Construction provenance | New regression fails before the correction; all 3 package projection regressions pass afterward. |
| Whole-file SlotMap determinism | 1 passed, 18.13 seconds, separate processes and checkout paths, fixed Universe input. |
| Full SlotMap package after source removal | Passes source-output parity, source-unavailable control, fresh-process source denial and zero canonical-bootstrap assertions. |
| Hostile admission and diamond dependencies | Passes; source-removal and diamond parents together: 2 passed in 177.47 seconds. |
| Existing SHA-1 vectors | All 3 vectors pass on both VM routes; parent: 1 passed in 161.62 seconds. Also passed in the later core partition. |
| Final test-only lint cleanup | Core clippy passes after equivalent sort-key and borrowed-slice cleanup. No remaining warning names `package_acceptance.rs`. Runtime tests were not repeated after those mechanical changes. |

The provenance correction follows the read-only advisory decision. Complete
construction bundles remain the digest input. No identity scheme, runtime
mapping, equality semantics or hash implementation changed. No plan amendment
was required.

## Broader gate matrix

Commands used the pinned nightly with empty `RUSTFLAGS` and `RUSTC_WRAPPER`.
They ran serially. Each log is `/tmp/artf001-final-<gate>.log` below.

| Gate suffix | Command/partition | Result |
|---|---|---|
| `format` | `cargo fmt --all -- --check` | FAIL: existing formatting differences. Scoped comparison found no formatter edits overlapping task changes. |
| `type-meta` | `cargo test -p phalcom-type-meta` | 24 passed, 1 failed; later targets not reached. |
| `compiler-artifact` | `cargo test -p phalcom-compiler-artifact` | 127 passed, 1 failed; later targets not reached. |
| `modules` | `cargo test -p phalcom-modules` | 24 passed, 2 failed; later targets, including package authority, not reached. |
| `semantic-lib` | `cargo test -p phalcom-semantic --lib -- --test-threads=2` | 381 passed, 7 failed. |
| `semantic-integration` | `--test semantic -- artifact metadata ordinary_image_session image_backed --nocapture --test-threads=2` | 71 passed, 2 failed; 2249 filtered out. All ordinary image-session cases passed. |
| `semantic-allocation` | `--test artifact-allocation -- --nocapture --test-threads=1` | 1 passed: exact query-closure allocator requests and rollback. This is narrower than whole-load certification. |
| `core-lib` | `cargo test -p phalcom-core --lib -- --test-threads=2` | 264 passed, 4 failed; three require predecessor classification. |
| `core-artifact-package` | Canonical artifact, executable serialization, SHA-1, parse and SlotMap parents | CANCELED in `parse_runtime_fixtures_pass` after 28 completed passing parents. No aggregate PASS. Two SlotMap parents were not reached. |
| `workspace-compile` | `cargo test --workspace --no-run` | FAIL: E0601, missing `main` in unchanged `phalcom-core/examples/perf_workloads.rs`. |
| `clippy-semantic` | `cargo clippy -p phalcom-semantic --lib` | PASS with existing warnings. |
| `clippy-core-clean` | `cargo clippy -p phalcom-core --lib --test core` | PASS after 2 new test warnings were corrected; existing warnings remain outside task changes. |
| `doc` | `cargo doc -p phalcom-semantic -p phalcom-core --no-deps` | PASS with existing warnings. No new public API was added. |

The canceled core partition completed every `modules_canonical_artifact`
parent, including source-denied compilation, source-free execution, positive
compiled-program parity, all five negative-diagnostic comparisons, loader
hostile controls and budget-limit checks. Executable serialization, SHA-1,
the ListSource snapshot/GC checks and declared-entry parse compilation also
passed. The broad parse corpus launches many fresh CLI processes; it was
canceled after the command had run 1147.21 seconds. Its owned test/CLI process
tree was terminated. This is incomplete corpus evidence, not a test failure.

## Failure classification

### D: unrelated or established baseline

- `schema_v13_field_keys_and_static_values_roundtrip_and_validate`: treats
  version 14 as unsupported while current metadata supports 14. Its crate has
  no dependency on the changed semantic/core producers.
- `associated_denotation_rejects_member_without_primary_owner_authority`:
  validation accepts the forged owner. The untouched compiler-artifact crate
  does not depend on semantic/core; retain this negative failure for separate
  work and do not weaken its assertion.
- `bcat_08_root_alias_does_not_create_synthetic_declaration` and
  `bcat_09_non_root_source_declarations_are_not_implicitly_exported`: unchanged
  builtin catalog expectations fail. Modules does not consume the modified
  semantic/core code.
- The seven semantic library failures are the same named cases in the existing
  baseline inventory: the two `artifact::export::proof` callable-proof tests;
  `list_get_returns_inferred_anonymous_variant_union_contract`;
  `loaded_formal_image_final_arc_failure_does_not_commit_and_retry_succeeds`;
  `callable_proof_fingerprint_preserves_local_branch_authority`;
  `tracking_resolver_demands_the_exact_unready_type_member_owner`; and
  `callable_proof_publication_preserves_nested_constructor_visibility`.
  Current output includes retired-variant syntax errors, proof fingerprint
  assertions, the alias return-basis expectation and the external-publication
  fixture assertion. The formerly failing trusted-receipt case now passes.
- `declaration_metadata_read_records_declaration_shell_dependency` uses the
  unchanged checking context directly, with no metadata export.
- `legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains` fails
  in unchanged `export_type_form`, before the modified bundle producer.
- Core selector round-trip fails in the unchanged pure selector implementation.
  The prepared predecessor command includes it as a control.
- Workspace missing-example-main and unrelated formatting differences are
  observed at unchanged paths/lines.

### C: predecessor comparison still required

`temporary_current_loaded_publication_allocation_census` fails with query
boundary ledger delta 0 versus observed allocator delta 1315781. Do not infer
whole-load allocation acceptance from the separate passing query-closure test.

`retained_random_fixture_replacement_publishes_current_source` fails with
`GenericEvidenceLayout`, missing the runtime conformance recipe for semantic
slot 0 at `Generator.shuffle` / the `Generator.bytes` requirement. No fallback
or assertion change was attempted.

`repeated_full_vms_reuse_global_compiler_work` observes canonical link count 1
where it expects 0. Predecessor comparison must distinguish an existing
bootstrap expectation from any change in behavior; do not alter its counters.

An untouched archive of HEAD was prepared for this bounded comparison, but
no predecessor validation command ran before the user's stop request. These
three failures remain C; no baseline claim or corrective design is adopted.

## Remaining acceptance and delivery

Resume from the handoff's prepared serial queue: unfinished SlotMap parents,
later lower-crate targets skipped after their first failure, and the bounded
predecessor comparison. Classify new evidence without repairing unrelated
failures. The full parse runtime corpus, full semantic/core corpus, workspace
runtime/release gates and fresh Universe construction determinism are not
certified by this continuation.

After that boundary is resolved, update this receipt and checkpoint and review
the complete scoped diff before promoting P2. The package continuation has
since been committed and pushed; focused CI observation remains pending. P2
remains partial and P3 is not promoted.
