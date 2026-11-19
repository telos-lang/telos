# Production correspondence: P3 implementation pass

Status: re-audit of the production proxy/interception path after the
implementation pass that followed
[`production-correspondence-ratified.md`](production-correspondence-ratified.md)
(audited at `df3e6777c`). This file covers obligations 1, 2, 5 and 6 of that
audit as changed by the implementation commit. Obligation 3 (transforming
proxies) and 6c (TI-E1) are unchanged and are not re-audited here; obligation 4
(no final-route bypass) is re-observed by a schema-3 trace.

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | production correspondence (source re-audit + production runtime probes + schema-3 production traces) |
| implementation revision | `cf9ebaf7b` (implementation) and `203c95dd8` (tests); traces and logs acquired at `203c95dd8` |
| run record | [`../probes/evidence/runs/2026-11-19-p3-production-trace/`](../probes/evidence/runs/2026-11-19-p3-production-trace/README.md) |
| verdict vocabulary | **met**, **partial**, **missing**, as in the ratified audit; the ledger uses EVIDENCE-CONTRACT status words |

## Summary

| # | Obligation | Before (`df3e6777c`) | Now |
|---|---|---|---|
| 1 | Site/Arm construction | partial | **partial**: proven/checked site mode, surface-route Site and surface-class Arm selection implemented; Dynamic sends reach the stub without a caller contract and are misclassified as proven |
| 2 | Proceed | met (plain) | **met** (plain); first-class `Invocation.continuation` added |
| 3 | Transforming proxies | missing | missing (not touched) |
| 4 | No final-route bypass | met | **met**; schema-3 trace accepted by the oracle |
| 5 | Handler delivery | missing / partial | **partial**: per-send resolution in the send-site world, no selector-text path; a subclass handler override is never observed |
| 6a | Continuation-token correlation | missing | **met**: per-activation token, inner capture records the outer token; trace accepted by the oracle |
| 6b | Escaped Proceed dependency | missing | **met** (runtime mechanism): weak lease registry, publication refusal, release on collection |
| 6c | TI-E1 | missing | missing (not touched) |

## 1. Site/Arm construction: partial

Implemented (`telos-core/src/vm/interception.rs`, `capture_intercepted_call`):

- `InterceptionSiteMode::{Proven, Checked}` is carried on `InterceptionCall`
  and in every `interception_enter` trace event.
- A request without a caller contract is **proven**: its Site is the declared
  route contract of `S` under the fixed `G` (`surface_route_site`: per-slot
  union of the S-route arm parameters and the union of their results), and
  `Arm::Result <: Site::Result` is asserted as a route fact rather than copied
  from the selected arm. `proven_site_selects_the_source_arm_in_the_surface_route`
  observes `Site::Result` wider than the arm in a handler.
- A request with a caller contract is **checked**: no `Arm::Result <:
  Site::Result` fact is required before the handler; `check_checked_site_boundary`
  tests the final value after the handler returns.
- For nominal `S` the arm is selected in `S`'s route (`ArmSelection::Surface`);
  structural `S` still selects on the target class.
- Caller `G` is read from the callee environment instead of being re-inferred.

Deviation (open): **Dynamic sends reach the stub without a caller contract.**
The mode is decided by contract presence, and a send through a statically
`Dynamic` receiver arrives at `activate_proxy_stub` with
`site_contract = None`. The VM therefore labels it proven, takes the surface
route contract as Site, and never runs the boundary check. Observed:

- the `checked-reject` trace records `site_mode: "proven"`,
  `site.result: "Int | String"`, `deliver` with `check: "none"`; the oracle
  rejects it against the authored checked manifest
  (`traced Site differs from manifest`);
- `checked_site_defers_the_result_check_to_the_outer_boundary` is ignored with
  this reason.

The same probe without a proxy (`let bad: Int = Opaque.pass(Target()).pick(false)`)
also completes without a `TypeError`, so the missing contract is upstream of
interception (checker publication or send-path transport), and DSP-RESULT-EXPECTS
is not observed on plain Dynamic sends either. Separately, a `let x: Dynamic = e`
annotation is narrowed back to `e`'s static type by the checker, so fixtures
need an opaque `Dynamic` source (`Opaque.pass`).

## 2. Proceed: met (plain proxies)

Unchanged reselection and retained-arm check. New: `Invocation.continuation ->
Proceed<S, Arm>` (Universe `callable/dispatch.telos`, native
`invocation_continuation`) mints a fresh repeatable `Proceed`.
`escaped_continuation_runs_fresh_target_sends_after_the_handler_returned`
calls an escaped continuation twice after the handler returned and observes two
further live target sends.

## 4. No final-route bypass: met

The `final-route` fixture's trace (`final audit()` through a generated proxy)
is `interception_enter → proceed_select → target_return → handler_return →
deliver` and passes the schema-3 oracle.

## 5. Handler delivery: partial

Implemented: the `InterceptionHandler` enum (`Lookup`, `Projected`), the
selector-text driver and `INTERCEPT_SELECTOR` are removed. Every delivery goes
through `drive_generated_interception_handler`, which captures the send-site
dispatch world and resolves the compiler-selected requirement callable on each
send; Rust callers can no longer deliver by selector text
(PROXY-NO-TEXT-FALLBACK met).

Deviation (open): **a subclass handler override is not observed.**
`resolve_conformance_method_in_world` (`telos-core/src/vm/dispatch.rs`) returns
the detached impl method for the selected `CallableId` before consulting the
receiver's class, so a subclass `impl Intercept<S>` is never reached and the
override branch in `drive_generated_interception_handler` is unreachable.
`subclass_intercept_override_is_observed_live` is ignored with this reason.
Fixing it needs a runtime lookup of the most specific conformance for the
receiver class, which the VM does not have.

## 6a. Continuation-token correlation: met

`ContinuationToken { fiber_seq, frame_index, generation, ordinal }` is pushed
around every `resume_interception` target send; each capture records the
innermost active token as `parent_continuation`.
`nested_proxy_interception_records_the_outer_proceed_token_as_parent` asserts
that the inner `interception_enter.parent_continuation_token` equals the outer
`proceed_select.continuation_token`, and the `stacked` trace passes the
oracle's stack-link checks.

## 6b. Escaped Proceed dependency: met (runtime mechanism)

Each `continuation` capture registers a `ContinuationLease` (target class,
selector, fixed `G`, arity, retained `Arm::Result`) held strongly by the
`Proceed` payload and weakly by `InterceptionRuntimeState`.
`install_method_binding` calls `validate_continuation_dependencies` first and
refuses a publication on the target class or an ancestor whose declared result
under the lease's `G` does not refine the retained result.
`live_continuation_lease_refuses_unproven_publication_until_released` (unit
test) observes refusal while the lease is alive and admission after release.
Not observed from source: a guest-level publication that the lease refuses,
because no source construct publishes a method into an existing class at run
time in these fixtures.

## Other changes found in this pass

- `artifacts/universe.telosc` and `telos-native-surface/src/generated.rs` are
  regenerated for the new native.
- Natives returning an interception capability skip native result
  specialization (`typing/reify.rs`): the capability's exact type is intrinsic.
- Package artifacts still refuse any chunk with a proxy-creation site
  (`telos-core/src/artifact/project.rs`), and a Dynamic `Proxy(of:via:)` send
  has no certified handler. The source-free package test therefore checks
  capability authority only and no longer delivers a call.
