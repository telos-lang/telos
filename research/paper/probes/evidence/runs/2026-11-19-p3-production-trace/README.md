# 2026-11-19 P3 production traces: schema-3 oracle over the implementation pass

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | production runtime traces (schema 3) checked by the offline oracle; production runtime probes |
| claim_id | production columns of TI-P1, TI-P3, TI-P5C, TI-P6, TI-P8, TI-P10 |
| revision | `1c0d607dabcf5dcf42180f24318c0e00738bd126` (branch `fix/checked-dispatch-return-boundary`, C10); first acquired at `203c95dd80ff081969cd0b1836f4d2e48d8642b2` |
| dirty state | audited sources clean at acquisition (untracked `packages/weave` and research work present); digests in `source-manifest.txt` |
| tool/runtime | `rustc 1.99.0-nightly (af3d95584 2026-07-09)`, `cargo 1.99.0-nightly (59800466c 2026-07-07)`, Python 3, macOS (Darwin 25.5.0) |
| acquired | re-acquired 2026-11-19T09:54Z (UTC); first acquisition 2026-11-19T03:25:33Z to 03:27:15Z |
| input manifest / seed | fixtures `TRACE_FIXTURES` in `telos-core/tests/core/language/typed_interception.rs` (copied here as `*.telos`); manifests authored in `authored-manifests.py`; no seed |
| audit report | [`../../../../typed-interception/production-correspondence-p3-implementation.md`](../../../../typed-interception/production-correspondence-p3-implementation.md) |
| status | all four fixtures pass the oracle |

## Commands

Run from the repository root.

Traces (one JSON trace and the fixture source per fixture):

```sh
RUST_TEST_THREADS=2 TELOS_TRACE_OUT=<dir> cargo test -j 2 -p telos-core --test core \
  language::typed_interception::emit_production_interception_traces -- --exact --ignored
```

Manifests and oracle:

```sh
python3 authored-manifests.py <dir>
python3 research/paper/probes/runtime/interception_trace_oracle.py <dir>/<name>.manifest.json <dir>/<name>.trace.json
```

Focused production tests:

```sh
RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception -- --test-threads=2
RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --lib vm::interception -- --test-threads=2
```

## Manifests

The manifests are written from the fixture source and the ratified suite, not
from the traces: site mode, Site and arm types, expected Proceed count, stack
links and caller bounds. Arm identity labels use the production display form
(`Holder.selector`; a generated proxy class displays as `Proxy<T>`). The
`checked-reject` manifest states what INT-CHECKED-SITE-RESULT requires for
`let bad: Int = leaked.pick(false)` through a statically `Dynamic` receiver:
a checked site with caller `R = Int`.

## Oracle results

| Fixture | What it exercises | Oracle | Log line |
|---|---|---|---|
| `plain` | one generated proxy, identity handler | PASS | `call1:proven:plain:delivered:proceed=1` |
| `stacked` | proxy over proxy through a protocol surface | PASS | `call1` and `call2` delivered; `call2.parent_continuation_token` equals `call1/proceed1`'s token |
| `final-route` | `final audit()` through a generated proxy | PASS | `call1:proven:plain:delivered:proceed=1` |
| `checked-reject` | Dynamic receiver, caller `R = Int`, handler returns `"one"` | PASS | `call1:checked:plain:rejected:proceed=1` |

Re-acquisition (C11). The fixtures now bound `Site |= CallSite<S>` (a
checked site exposes `CallSite<S>`, never `Call<S>`), and `checked-reject`
observes the rejection with `.on(TypeError)`: a result-boundary `TypeError`
is data, not an `Error` subclass, so `.attempt()` never caught it. The trace
records `site_mode: "checked"`, `site.result: "Int"`, and `boundary_reject`
with `check: "site_result"` after the handler returned `String`.

The `checked-reject` manifest changed in one place: `exact_call.arguments`
is `["False"]`, the exact type of the evaluated `false`, with `False <: Bool`
added to the subtype pairs. The earlier manifest wrote the declared lane
`Bool` there; the first acquisition never reached that comparison because
the Site already differed.

The first acquisition failed `checked-reject` with `traced Site differs from
manifest`: the Dynamic send reached the proxy stub without a caller
contract, so the trace recorded `site_mode: "proven"` and no checked
boundary existed. Checked send-site contracts (C8 to C10) closed that gap.

## Production tests

| Log | Observed |
|---|---|
| `typed-interception-tests.log` | 30 selected: 25 passed, 2 failed, 3 ignored; `exit=101` |
| `interception-unit-tests.log` | 5 passed, 0 failed; `exit=0` |

| Test | Result | Bears on |
|---|---|---|
| `checked_site_defers_the_result_check_to_the_outer_boundary` | ok | TI-P5C (handler runs, outer boundary rejects, `calls == 2`) |
| `proven_site_selects_the_source_arm_in_the_surface_route` | ok | TI-P1 |
| `proceed_is_repeatable_and_reselects_a_more_specific_target_arm` | ok | TI-P3 |
| `nested_proxy_interception_records_the_outer_proceed_token_as_parent` | ok | TI-P6 |
| `escaped_continuation_runs_fresh_target_sends_after_the_handler_returned` | ok | TI-P8 |
| `proxy_of_mediates_final_target_entries` | ok | TI-P10 |
| `subclass_intercept_override_is_observed_live` | ignored (gap) | TI-P4 (PROXY-HANDLER-LIVE) |
| `transforming_proxy_rekeys_selected_arm_result`, `transforming_proxy_rejects_site_only_mixed_result` | **FAILED**, unchanged since the first acquisition | TI-P2, TI-N1 |

Wider gates at C10 (not stored here): `telos-core --lib` 431 passed / 14
failed; `--test core modules_package_chain::` 7 passed / 5 failed, all five on
`canonical Universe variant PackageOrigin::Path is not registered`. The lib
failures outside typed interception were spot-checked against the parent
commit's sources (`repeated_full_vms_reuse_global_compiler_work`,
`dynamic_method_reflects_its_captured_route_and_kind`,
`typed_route_arm_reflection_resolves_its_exact_callable_metadata` fail there
with the same messages).

The logs are force-added because `*.log` is ignored repo-wide.
