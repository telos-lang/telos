# Handoff: checked-dispatch return boundary, remaining work after C10/C11

Updated 2026-11-19. Untracked; delete once picked up. Plan: `/Users/altunhasanli/.gemini/antigravity/brain/a17d61b1-0f2c-40f6-9eca-7d0deff446be/implementation_plan.md` (C10 = P9, C11 = P10).

## 0. Environment

- Disk is nearly full (~3.6 GiB free). Build with `CARGO_INCREMENTAL=0`, `-j 2`..`-j 4`, `RUST_TEST_THREADS=2`.
- Worktree `/Users/altunhasanli/telos-lang/.worktrees/next`, branch `fix/checked-dispatch-return-boundary`.
- Leave `packages/weave/**`, `packages/weave/probes/`, `packages/weave/scripts/`, `research/paper/typed-interception/work/` alone. No `cargo fmt`.
- One test binary: export `RUST_MIN_STACK=33554432`, `TELOS_UNIVERSE_ARTIFACT=$PWD/artifacts/universe.telosc`, `TELOS_UNIVERSE_STATE=$PWD/packages/universe/.telos`.
- `TELOS_UNIVERSE_ARTIFACT_STRICT=1` panics with "compiler producer fingerprints changed" as soon as any compiler source changes, even when `telos universe build --fresh` output is byte-identical to the committed artifact (it was after C10). Run without strict, and check the artifact with two `--fresh` builds plus `cmp`.

## 1. Done

| Commit | What |
|---|---|
| `e2677c12a` | Regenerated `artifacts/universe.telosc` (two fresh builds byte-identical). Still byte-identical after C10. |
| `1c0d607da` | C10. `CheckedCallSiteSpec { message_construction, arguments, result }` in `chunk.rs`. A/R split once: `from_exact_message` at source lowering (nodes of the exact bundle under `EXACT_BUNDLE_PLACEHOLDER_POOL`, rebound by `VM::checked_site_index_type` in `vm/data.rs`), `from_relocated_message` at artifact materialize. `checked_site_expected_result` and interception capture no longer inspect Message type arguments. `None` policy: `Chunk::send_sites_recorded` (set for schema ≥ 10 artifact prototypes) plus `ExecutableSendSite::Unrecorded` from `Chunk::dispatch_send_site_at`; interception fails closed on it. |
| `2a9bf91ea` | C11. Trace fixtures on `CallSite<S>` + `.on(TypeError)`; all four pass the oracle (`checked-reject`: checked, `site.result: Int`, `boundary_reject`). Manifest `exact_call.arguments` is `["False"]`. |

12-case matrix (P10) coverage:

| Case | Test |
|---|---|
| 1, 2 | `plain_dynamic_source_send_checks_result_boundary` |
| 3 | `plain_dynamic_native_send_checks_result_boundary` |
| 4, 5 | `checked_site_defers_the_result_check_to_the_outer_boundary` |
| 6 | `plain_dynamic_warm_inline_cache_preserves_result_check` |
| 7 | unit only: `compiler::lib::scope::send_site_attachment_tests` (Checked row on an `InvokeSpecialized` ip). No end-to-end program found where a checked send itself lowers to `InvokeSpecialized`. |
| 8 | `checked_generic_send_checks_the_instantiated_caller_result` (new) |
| 9 | `checked_rest_backed_send_reports_the_exact_caller_selector` (new; reports `collect(_,_)`) |
| 10 | `modules_package_chain::checked_send_site_boundary_survives_source_free_package_loading` |
| 11 | `modules_package_chain::corrupt_checked_send_site_contract_fails_artifact_loading_closed` (new; the executable codec refuses out-of-range and non-`Message` contracts on encode) |
| 12 | `plain_dynamic_non_local_return_checks_result_boundary` |

## 2. Deferred by user decision (2026-11-19): `CALL-NO-ARM-CONFLATION` (C10 item 3)

Deferred alongside MSG-SELECTOR-TYPED. Precision gap only: the joined route contract used as the proven `Site` is a sound over-approximation. When picked up, the recommended shape is "narrower-only": the checker publishes caller A/R for a bound send only when either is strictly narrower than the route's joined lanes/result (covers multi-arm result narrowing and single-arm pack narrowing); absent payload keeps today's route Site; reuse `CheckedCallSiteSpec` as an optional construction on the proven row; land as its own commit.

Proven sites carry no caller facts: `CallBoundaryAnalysis::Proven` and `ExecutableSendSite::Proven` are payload-free, so interception's Proven branch (`vm/interception.rs`, `surface_route_site`) can only use the joined route contract. Doing this needs:

1. Semantic: publish caller `A` and `R` (= ResultFor) for bound sends. Plain bound sends stage nothing today (`resolve_call_boundary` `(_, true)` arm in `telos-semantic/src/checker/context.rs`); only union calls (`stage_proven_call`) and unbound ones stage. Argument facts are built in `checker/call.rs` (`push_caller_argument_slot`).
2. Lowering/VM: `ExecutableSendSite::Proven { caller: Option<Arc<CheckedCallSiteSpec>> }` (reusing the Message-construction split); in the Proven branch use caller A/R as `Site` and keep the `Arm::Result <: Site::Result` check.
3. Artifact: schema-10 `PortableSendSiteKindV1::Proven` needs an optional construction; codec + validator.

Open design question for the user: emitting a Message construction (metadata bundle) for every bound send is a real compile-time and artifact-size cost. Options: every bound send; only bound sends whose route entry has more than one candidate arm or whose caller A is narrower than the declared lanes; or defer with MSG-SELECTOR-TYPED.

Also note: artifact packages cannot create proxies yet ("generated proxy whose surface evidence is not yet portable"), so the `Unrecorded` fail-closed path is covered by a direct `InterceptionRequest` test, not a package round trip.

## 3. Known failures (pre-existing; re-measure, don't trust zero)

- `typed_interception`: `transforming_proxy_rejects_site_only_mixed_result`, `transforming_proxy_rekeys_selected_arm_result` (now 25 pass, 2 fail, 3 ignored).
- telos-core lib: 14 failures. Checked against parent sources with identical messages: `repeated_full_vms_reuse_global_compiler_work` ("checked return boundary requires unavailable runtime membership evidence"), `dynamic_method_reflects_its_captured_route_and_kind`, `typed_route_arm_reflection_resolves_its_exact_callable_metadata`. Others as before (`every_reifiable_metadata_type_round_trips`, census ledger, schema-18 test bundles, etc.).
- `modules_package_chain::`: 5 failures, all `PackageOrigin::Path is not registered`.
- Not run this pass: clippy, `cargo doc`, telos-semantic, telos-compiler-artifact suites.

## 4. Results of the 2026-11-19 pass (stopped early, user request)

Run on HEAD `2a9bf91ea` plus the fixes committed below. Local `next` fast-forwarded to `origin/next` (`9e0ff4a36`, 164 commits ahead of the branch; no file overlap, all 93 next-side files under `research/paper`).

| Gate | Result |
|---|---|
| `cargo clippy -p telos-core -p telos-semantic -p telos-compiler-artifact --tests` | exit 0; 211 warnings repo-wide. One on a branch-added line (unneeded `mut`, test in `telos-core/src/modules/semantic_lowering.rs`), fixed. |
| `cargo doc --no-deps` (same crates) | exit 0; 70 warnings repo-wide. Two on branch-added lines (public docs linking private `pub(crate)` root-key fns in `semantic_lowering.rs`), fixed by plain code spans. Not re-run after that edit. None mention the new named items. |
| `cargo test -p telos-semantic --lib` | 586 passed, 11 failed. Count matches the known 11. Names not yet compared against base. |
| `cargo test -p telos-semantic --test semantic` | INCOMPLETE: killed before summary line. Partial failure list = 83: `capabilities::` 20 (known), `foundations` 28, `incremental` 25, `golden` 3, `families` 3, `impls` 1, `documentation` 1, `adts` 1, `canonical_parameter_advisory` 1. The 63 non-capabilities failures are not on the handoff's known list. |
| Base comparison (`ca0b1d3a4`) | NOT DONE. Temp worktree add failed (exit 128); no base run. Needed before the 63 can be called pre-existing. |
| `telos-compiler-artifact`, core gates, artifact currency check, `cargo fmt` | NOT RUN. |

Artifact: `artifacts/universe.telosc` unchanged by these runs (`git status artifacts` clean). Target dir ~19 GiB; disk ~3.3 GiB free.

fmt note: repo `rustfmt.toml` (max_width 160, CI runs `cargo fmt --all --check`). 48 of 49 branch-touched Rust files already fail it at base, so fmt touches lines outside the branch. Plan: fmt only those files, separate commit, right before merge.
