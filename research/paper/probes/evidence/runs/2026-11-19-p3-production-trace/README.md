# 2026-11-19 P3 production traces: schema-3 oracle over the implementation pass

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | production runtime traces (schema 3) checked by the offline oracle; production runtime probes |
| claim_id | production columns of TI-P1, TI-P3, TI-P5C, TI-P6, TI-P8, TI-P10 |
| revision | `203c95dd80ff081969cd0b1836f4d2e48d8642b2` (branch `next`) |
| dirty state | tracked tree clean at acquisition; digests in `source-manifest.txt` |
| tool/runtime | `rustc 1.99.0-nightly (af3d95584 2026-07-09)`, `cargo 1.99.0-nightly (59800466c 2026-07-07)`, Python 3, macOS (Darwin 25.5.0) |
| acquired | 2026-11-19T03:25:33Z to 2026-11-19T03:27:15Z (UTC) |
| input manifest / seed | fixtures `TRACE_FIXTURES` in `telos-core/tests/core/language/typed_interception.rs` (copied here as `*.telos`); manifests authored in `authored-manifests.py`; no seed |
| audit report | [`../../../../typed-interception/production-correspondence-p3-implementation.md`](../../../../typed-interception/production-correspondence-p3-implementation.md) |
| status | mixed per claim; see the ledger |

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
| `checked-reject` | Dynamic receiver, caller `R = Int`, handler returns `"one"` | **FAIL** | `traced Site differs from manifest` |

`checked-reject` fails because the production trace records `site_mode:
"proven"`, `site.result: "Int | String"` and `deliver` with `check: "none"`:
the Dynamic send reaches the proxy stub without a caller contract, so no
checked boundary exists to reject the value. See section 1 of the audit
report.

## Production tests

| Log | Observed |
|---|---|
| `typed-interception-tests.log` | 23 selected: 17 passed, 2 failed, 4 ignored; `exit=101` |
| `interception-unit-tests.log` | 5 passed, 0 failed |

| Test | Result | Bears on |
|---|---|---|
| `escaped_continuation_runs_fresh_target_sends_after_the_handler_returned` | ok | TI-P8 (escape, repeatability, live sends) |
| `live_continuation_lease_refuses_unproven_publication_until_released` (unit) | ok | TI-P8 (publication refusal, release) |
| `nested_proxy_interception_records_the_outer_proceed_token_as_parent` | ok | TI-P6 (token correlation) |
| `proven_site_selects_the_source_arm_in_the_surface_route` | ok | TI-P1 (proven Site from S's route) |
| `proceed_is_repeatable_and_reselects_a_more_specific_target_arm` | ok | TI-P3 |
| `proxy_of_mediates_final_target_entries` | ok | TI-P10 |
| `checked_site_defers_the_result_check_to_the_outer_boundary` | ignored (gap) | TI-P5C |
| `subclass_intercept_override_is_observed_live` | ignored (gap) | TI-P4 (PROXY-HANDLER-LIVE) |
| `transforming_proxy_rekeys_selected_arm_result`, `transforming_proxy_rejects_site_only_mixed_result` | **FAILED**, unchanged | TI-P2, TI-N1 (Rekey-era fixtures rejected at compile time, as in the 2026-11-19 audit) |

Wider gates at the same tree (not stored here): `telos-core --lib` 424 passed /
14 failed and `telos-core --test core` 680 passed / 462 failed / 27 ignored.
The failing sets are identical to a clean-`88ed49444` baseline run on the same
machine (lib 423/14, integration 677/462/24), so this pass adds no regression;
those pre-existing failures are outside typed interception.

The logs are force-added because `*.log` is ignored repo-wide.
