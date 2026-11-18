# 2026-11-19 P3 production audit: ratified dispatch suite

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | production correspondence: source audit plus existing production runtime probes |
| claim_id | production columns of TI-N1, TI-P1, TI-P2, TI-P2P, TI-P3, TI-P4, TI-P5, TI-P5C, TI-P6, TI-P6T, TI-P8, TI-P9, TI-P10, TI-P11, TI-E1 |
| revision | `df3e6777cf54c64f53ce256ad1cf1f59b13d27d1` (branch `claude/upbeat-curran-4ad862`: `next`@`3ba475ec9` plus model branch `claude/hopeful-leakey-0f9cd6`) |
| production identity | production sources byte-identical to `70371773a34baf2fb81db041809e7ffb1ff9d508` (`git diff --stat 70371773a HEAD -- telos-core telos-semantic packages telos-native-surface` empty) |
| dirty state | clean tree when the test ran; digests of every audited file in `source-manifest.txt` |
| tool/runtime | `rustc 1.99.0-nightly (af3d95584 2026-07-09)`, `cargo 1.99.0-nightly (59800466c 2026-07-07)`, macOS (Darwin 25.5.0) |
| acquired | 2026-11-18T21:18:52Z to 2026-11-18T21:23:05Z (UTC; local date 2026-11-19) |
| input manifest / seed | fixed test fixtures in `telos-core/tests/core/language/typed_interception.rs`; no seed |
| audit report | [`../../../../typed-interception/production-correspondence-ratified.md`](../../../../typed-interception/production-correspondence-ratified.md) |
| status | mixed per claim; see the ledger and the audit report |

## Command

Run from the repository root:

```sh
RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception -- --test-threads=2
```

| Log | Observed |
|---|---|
| `typed-interception-tests.log` | 17 tests selected: 14 passed, 2 failed, 1 ignored (`scratch_probe_driver`); `exit=101` |
| `transforming-rerun.log` | re-run of the three transforming tests; see below |

The log is force-added because `*.log` is ignored repo-wide.

## Observed results

| Test | Result | Bears on |
|---|---|---|
| `invocation_frame_grounds_arm_arguments_and_result_for_membership` | ok | TI-P1 (arm keys) |
| `invocation_membership_survives_source_free_package_loading` | ok | TI-P1 (arm keys) |
| `proxy_of_delivers_calls_to_the_interceptor` | ok | TI-P5 (stub delivery) |
| `proceed_is_repeatable_and_reselects_a_more_specific_target_arm` | ok | TI-P3 (reselection, repeatability; Rust capture API, no stub) |
| `forward_to_explicit_target_does_not_borrow_hidden_target_private_authority` | ok | TI-P11 (explicit-forward authority) |
| `proxy_stacking_runs_outer_then_inner_then_unwinds_inner_then_outer` | ok | TI-P6 (order only; no token) |
| `proxy_of_mediates_final_target_entries` | ok | TI-P10 |
| `proxy_of_shape_follows_static_surface` | ok | PROXY-SHAPE-FROM-S |
| `proxy_of_keeps_reserved_root_selectors_local` | ok | PROXY-ROOT-LOCAL |
| `capability_attenuate_*` (4 tests) | ok | attenuation (out of P3 scope) |
| `transforming_proxy_requires_creation_evidence` | ok, vacuous | its fixture does not compile and the test body is guarded by `if let Ok(program)` |
| `transforming_proxy_rekeys_selected_arm_result` | **FAILED** | TI-P2 (Rekey-era path) |
| `transforming_proxy_rejects_site_only_mixed_result` | **FAILED** | TI-N1 control (Rekey-era path) |

Both failures are compile-time rejections of the fixture, before any runtime
transforming behavior is reached:

```text
Error type.generic.constraint_unsatisfied: generic constraint unsatisfied: type does not conform to trait `TransformSend`
```

The rejected span is the `Proxy.transforming<Builder, Dual, Doubler>(target:via:)`
creation call. At this revision no transforming proxy is constructed by these
fixtures.

### Artifact side effect and re-run

The first run rewrote `artifacts/universe.telosc`: committed digest
`14e1a761300d0753545c98666a64182c287249b118cc2d2b0bc25408b618a583` (also in
`source-manifest.txt`), after the run
`6c2fb6f1424cb0620d8667f563f35a8de91bb654e72561e2bca29ba16753612b`. The
committed artifact is therefore stale relative to the Universe source at
`70371773a`.

To rule out staleness as the cause of the failures, the transforming tests
were re-run with the rebuilt artifact in place (unchanged across the re-run):

```sh
RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception::transforming -- --test-threads=2
```

| Log | Acquired | Observed |
|---|---|---|
| `transforming-rerun.log` | 2026-11-18T21:25:03Z to 2026-11-18T21:25:08Z | 3 selected: 1 passed (`transforming_proxy_requires_creation_evidence`, vacuous), 2 failed with the same `TransformSend` diagnostic; `exit=101` |

The failures do not depend on artifact freshness. The rewritten artifact was
then restored to the committed version (`git checkout -- artifacts/universe.telosc`);
it is not part of this record.

## Reviewer interpretation

- The run is evidence about the production code as it stands; it acquires no
  schema-3 trace, because production has no trace emitter.
- Passing probes are cited only where they observe the claim directly
  (TI-P10). Elsewhere they are recorded as context and the claim stays
  `INCONCLUSIVE` or `BLOCKED`.
- The two failures mean the Rekey-era transforming path does not type-check
  end to end at `70371773a`. They do not test the ratified transforming design,
  which production does not implement (audit report, section 3).

## Exclusions

- No Rust source was changed and no trace instrumentation was added.
- No world-publication, escaped-continuation, reflection-attack or allocation
  probe exists to run; those rows rest on the source audit alone.
- The wider `scripts/test.sh core` gate was not run; only the
  `language::typed_interception` filter.
