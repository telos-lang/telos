# Production correspondence: ratified dispatch suite

Status: source audit of the Telos production proxy/interception path against
the dispatch suite ratified 2026-11-16 (`docs/spec/lang/dispatch/`
`interception.md`, `proxies.md`, `transformers.md`, `soundness.md`). It
supersedes, for ratified purposes, every earlier production audit in this
directory (`production-correspondence-149746fc.md`,
`production-caller-result-correspondence.md`,
`production-continuation-correspondence.md`,
`production-finality-correspondence.md`,
`production-proxy-synthesis-correspondence.md`,
`runtime-rekey-correspondence.md`). Those audits predate commit `70371773a`
and several of them target the withdrawn Rekey and final-bypass design.

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | production correspondence (source audit + existing production runtime probes) |
| audited revision | `df3e6777c` (branch `claude/upbeat-curran-4ad862` = `next`@`3ba475ec9` + model branch `claude/hopeful-leakey-0f9cd6`) |
| production identity | production sources are byte-identical to `70371773a`: `git diff --stat 70371773a HEAD -- telos-core telos-semantic packages telos-native-surface` is empty |
| dirty state | clean at audit time; this file, the run record and the ledger are the only edits |
| run record | [`../probes/evidence/runs/2026-11-19-p3-production-audit/`](../probes/evidence/runs/2026-11-19-p3-production-audit/README.md) (test log, source digests) |
| method | read-only source reading with file:line evidence; one focused test run (`telos-core --test core language::typed_interception`); no Rust source changed; no production trace instrumentation exists, so no trace was acquired |

Verdict vocabulary in this file: **met** (the ratified rule is implemented on
the production path), **partial** (implemented with a named deviation),
**missing** (not implemented, or implemented by the withdrawn design). The
claim ledger uses only the status vocabulary of
[`EVIDENCE-CONTRACT.md`](../probes/EVIDENCE-CONTRACT.md); the mapping is in the
last section.

Line numbers refer to the audited revision.

## Summary

| # | Obligation | Rules | Verdict |
|---|---|---|---|
| 1 | Site/Arm construction | INT-SITE-ARM, INT-PROVEN-SITE-RESULT, INT-CHECKED-SITE-RESULT, INT-MESSAGE-CALLER, INT-G-PRESERVED | **partial** |
| 2 | Proceed: fresh live target send under captured `G`, checked against the retained arm | INT-PROCEED-LIVE, INT-TARGET-RESELECTS, INT-PROCEED-G | **met** (plain proxies) |
| 3 | Transforming proxies: exposed-set selection, `MappedArmOf` provenance, no Rekey, no source preselection | XFORM-NO-REKEY, XFORM-NO-SOURCE-PRESELECT, XFORM-CORRESPONDENCE, SOUND-XFORM-EXPOSED-SELECT, SOUND-XFORM-SOURCE-PROVENANCE | **missing** |
| 4 | No final-route bypass | FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED | **met** |
| 5 | Handler delivery: live proven requirement send, no selector-text fallback | PROXY-HANDLER-LIVE, PROXY-HANDLER-REQUIREMENT, PROXY-NO-TEXT-FALLBACK | **missing** (live) / **partial** (text fallback) |
| 6a | Nested Proceed continuation-token correlation | trace contract (TI-P6) | **missing** |
| 6b | Escaped Proceed world-dependency registration | INT-PROCEED-ESCAPABLE, worlds.md | **missing** |
| 6c | Invocation allocation (TI-E1) | representation.md | **missing** (unconditional heap allocation) |

## 1. Site/Arm construction: partial

Ratified requirement (interception.md section 2): Site is the caller's call key
(exact selector, fixed `G`, caller pack, caller result); Arm is the actual
selected arm of `S`; `Site::Sel = Arm::Sel`, `Site::Generics = Arm::Generics`;
`Arm::Result <: Site::Result` is a guarantee at proven sites and is not
fabricated at checked sites, where the outer boundary checks the final value.

Met:

- One selection per capture. `capture_intercepted_call` resolves the arm itself
  (`telos-core/src/vm/interception.rs:283-291`) and both keys are built from
  the same selector and the same `resolved.generics`
  (`interception.rs:335-336`), so `Site::Sel = Arm::Sel` and
  `Site::Generics = Arm::Generics` hold by construction.
- Arm is actual selected-arm evidence: `resolved.arm` from
  `select_route_arms` after `fix_route_generics`
  (`interception.rs:213-229`), stored as `InterceptionCall.arm`
  (`interception.rs:342`). Arm arguments and result come from the selected
  arm's published metadata (`interception.rs:292-309`).
- Only the VM constructs `Invocation`: `native_repr` marking
  (`interception.rs:147-161`), allocation only in `capture_intercepted_call`
  (`interception.rs:352-357`; `telos-core/src/heap/interception.rs:14-19`).

Deviations:

1. **Proven sites carry no caller contract.** The checker forms a caller
   contract only for sends it could not bind statically
   (`telos-semantic/src/caller_contract.rs:1`;
   `telos-semantic/src/checker/context.rs:3584-3586` returns when `bound`).
   The proxy stub receives that optional contract
   (`telos-core/src/vm/send.rs:938`; `telos-core/src/vm/proxy.rs:578-581`),
   and with none the VM synthesizes the Site from the selected Arm:
   `None => (arm_pack, result_type, None)` (`interception.rs:331-333`). At a
   statically bound send the Site therefore carries the arm's pack and result,
   not the caller's. `Arm::Result <: Site::Result` holds by identity rather than
   as the caller's guarantee, and `Invocation.message` reifies without the
   caller's `A`/`R` (`interception.rs:727`), contrary to INT-MESSAGE-CALLER.
2. **No proven/checked classification is transported.** `RuntimeCallKey`
   carries `intercepted: bool` but no site mode (`interception.rs:378-390`).
   Whenever a contract is present the VM requires
   `Arm::Result <: Site::Result` before the handler runs and fails otherwise
   (`interception.rs:323-325`). At a checked site the ratified rule supplies no
   such fact and defers to the outer boundary, so production rejects calls the
   suite admits when the handler's eventual value would satisfy `Site::Result`.
   Conversely, a site whose contract was dropped as ambiguous
   (`telos-core/src/modules/semantic_lowering.rs:2827-2830`) gets the
   fabricated `Site = Arm` of deviation 1, which INT-CHECKED-SITE-RESULT
   forbids. No outer final-value check against `Site::Result` exists on the
   plain-proxy path; the only external result check is the transforming
   `external_contract` (`interception.rs:566-571`).
3. **Arm is selected in the target's route set, not `S`'s.** Selection looks
   the selector up on the target's runtime class
   (`interception.rs:179-181`, `204-227`). For a nominal `S` equal to the
   target class this coincides with `S`; for a subclass target or a structural
   `S` the selected arm is a target arm. For a structural `S` the call keys are
   also indexed by the target's exact runtime type instead of `S`
   (`proxy.rs:484-488`), contrary to PROXY-ONE-SURFACE.
4. **Caller `G` is not transported.** The stub passes `type_arguments: None`
   (`proxy.rs:588`), so `G` is re-inferred once at capture by the Dynamic-G
   kernel (`interception.rs:287`, `40`). Site and Arm share it, but it is not
   the caller's already-fixed `G` (INT-G-PRESERVED).

Production probes: `invocation_frame_grounds_arm_arguments_and_result_for_membership`,
`invocation_membership_survives_source_free_package_loading` and
`proxy_of_delivers_calls_to_the_interceptor`
(`telos-core/tests/core/language/typed_interception.rs:65`, `85`, `211`).
None observes the Site key at a proven site or a checked-site rejection.

## 2. Proceed: met for plain proxies

Ratified requirement (interception.md section 3): every Proceed call is a fresh
ordinary target send with the same exact selector, the same fixed `G`,
replacement arguments checked against `Arm::Arguments`, creator authority and
the dispatch world current at that call; the target may reselect, and
ROUTE-MONOTONE keeps the result within `Arm::Result`.

Evidence (`telos-core/src/vm/interception.rs:752-821`, `resume_interception`):

- Fresh target selection on every call: `resolve_interception_target` runs per
  activation (`interception.rs:796-804`) and captures the current dispatch
  world inside the resolution (`interception.rs:180-181`), so a later world is
  observed (INT-PROCEED-LIVE, INT-TARGET-RESELECTS).
- Captured `G`: `GenericSupply::Fixed(call.type_arguments)`
  (`interception.rs:800`); `G` is never re-inferred (INT-PROCEED-G).
- Replacement arguments checked against the retained arm lanes
  (`interception.rs:779-790`).
- Result checked against the retained arm result `call.result_type`
  (`interception.rs:815-816`).
- Authority: creator authority for `proceed`, caller authority for explicit
  `forward(to:)` (`interception.rs:791-792`;
  `telos-core/src/primitive/interception.rs:45-53`).
- Repeatable: `Invocation` and `Proceed` share one immutable
  `Arc<InterceptionCall>` (`interception.rs:686-700`;
  `heap/interception.rs:51-66`).

Caveats: the retained arm inherits deviation 3 of section 1 (a target arm, not
necessarily an arm of `S`). On the transforming path the retained arm is the
source arm chosen by source preselection (section 3), not a `MappedArmOf`
source. The production probe
`proceed_is_repeatable_and_reselects_a_more_specific_target_arm`
(`typed_interception.rs:258`) drives `capture_intercepted_call` and
`capture_proceed` through the Rust API with `InterceptionHandler::Lookup`, not
through a generated stub; it observes reselection and repeatability but
exercises neither the retained-result rejection nor a world change.

## 3. Transforming proxies: missing

Ratified requirement (transformers.md sections 1, 3 and 5; soundness.md
section 6): the exposed route set `S::MapArguments<FA>::MapResults<FR>` is
admitted; the VM selects `ExposedArm` in that set against the mapped caller
values; the source arm comes only from compiler-owned `MappedArmOf`
derivation; the handler receives a `Transformation<S, FA, FR, Site, ExposedArm>`;
no Rekey lookup and no source-arm preselection exist.

Production implements the withdrawn result-only Rekey design:

- Universe surface: `TransformSend<S, T>` returns `Rekey<Arm, T>::Result`
  over a source-surface `Invocation` (`packages/universe/src/callable/dispatch.telos:97`,
  `108-115`); `Proxy.transforming<T, F, X>` exposes
  `T::Surface::MapResults<F>` with no argument map
  (`packages/universe/src/proxy.telos:45-49`); the type-level law
  `Proxy.rekeyedResult<F, S, Arm>` (`proxy.telos:61-73`). No `Transformation`,
  `MappedArmOf` or `TransformedSurface` declaration exists in
  `packages/universe/src` (search empty).
- Synthesis reads the Rekey law (`telos-core/src/vm/proxy.rs:91-104`,
  `220-248`; `telos-core/src/primitive/proxy.rs:76-78`) and installs it in
  every transforming stub (`proxy.rs:317-343`). Stubs keep the source entry's
  callable metadata (`proxy.rs:365-391`); no exposed route set is formed or
  admitted.
- Source preselection: the transforming stub demotes the caller's mapped
  contract to an external return check and indexes the call by the source
  surface (`proxy.rs:574-581`); `capture_intercepted_call` then selects a
  source arm with the caller's values (`interception.rs:283-291`), contrary to
  XFORM-NO-SOURCE-PRESELECT and SOUND-XFORM-EXPOSED-SELECT.
- Runtime Rekey lookup: `rekey_selected_arm` grounds
  `ground_result_rekey_witness` and `rekey_result_call_key` for the selected
  source arm (`interception.rs:616-652`), used as the handler-result bound
  (`interception.rs:555-565`), contrary to XFORM-NO-REKEY and
  SOUND-XFORM-SOURCE-PROVENANCE.
- The transformer receives an `Invocation`, not a `Transformation`
  (`interception.rs:352-357`); the exact-projected path rejects transformers
  outright (`interception.rs:407-412`).

The production probes `transforming_proxy_rekeys_selected_arm_result` and
`transforming_proxy_rejects_site_only_mixed_result`
(`typed_interception.rs:952`, `966`) target this Rekey path, and both **fail**
at this revision: the fixture is rejected at compile time because `Doubler`
does not satisfy `TransformSend<T::Surface, T::Surface::MapResults<F>>` at the
creation call (see Test run). The Rekey-era runtime path is therefore not
reachable end to end from these fixtures. Had it run, the result-only fragment
would agree in value with the ratified semantics (for a result-only map the
selected exposed arm is the FR-image of the source winner,
`result_only_exposed_selection_is_mapped_source_selection`, run
`2026-11-18-p3-ratified`); the mechanism would still not.
`transforming_proxy_requires_creation_evidence`
(`typed_interception.rs:983-1003`) passes vacuously: its fixture fails to
compile and the body is guarded by `if let Ok(program)`.

## 4. No final-route bypass: met

Ratified requirement (proxies.md section 3): no runtime branch bypasses the
handler for a final target entry, and no transforming construction rule
requires final routes to stay unmapped.

Evidence:

- The stub path has no finality input. `activate_proxy_stub` delivers every
  intercepting or transforming stub to `deliver_interception`
  (`telos-core/src/vm/proxy.rs:569-599`, comment at `570-571`); a
  case-insensitive search for `final` in `vm/proxy.rs`, `vm/interception.rs`,
  `primitive/proxy.rs`, `primitive/interception.rs` and
  `heap/interception.rs` finds only that comment and unrelated words, and
  finds no finality test in `vm/send.rs`, `vm/dispatch.rs` or
  `vm/dispatch_world.rs`.
- Final entries receive stubs: structural creation evidence filters only
  optional, non-routable and reserved entries
  (`telos-core/src/modules/semantic_lowering.rs:1213-1216`); nominal shape
  filters only reserved selectors and access (`proxy.rs:265-286`).
- Production probe `proxy_of_mediates_final_target_entries`
  (`typed_interception.rs:746-779`): a `final audit()` call through
  `Proxy(of:via:)` increments the interceptor's counter.

Residue (documentation only): the `Intercepted<S>` doc comment still says
"Target-effective finality is checked at send time"
(`packages/universe/src/callable/dispatch.telos:90-93`); no code implements it.

## 5. Handler delivery: live send missing, text fallback partial

Ratified requirement (interception.md section 5): proxy creation retains
evidence naming the conformance application and the `intercept(around)`
requirement, not a frozen body; each intercepted send performs a live proven
send of that requirement in the current handler-dispatch world; delivery never
searches for a method by selector text.

PROXY-HANDLER-LIVE / PROXY-HANDLER-REQUIREMENT: **missing** on generated
proxies.

- Generated proxies always deliver through `InterceptionHandler::Generated`
  (`proxy.rs:593`), whose handler is the witness slot materialized once at
  creation (`proxy.rs:168-177`, `186-218`) and cached in the generated type key
  and stub spec (`proxy.rs:66`, `311-316`, `501`).
- `drive_generated_interception_handler` activates that slot's
  `world_binding()` (`interception.rs:486-501`), a `FrozenMethodBinding`
  (`telos-core/src/typing/conformance_environment.rs:56-64`). No dispatch-world
  capture or trait re-resolution happens per send. The creation-time check that
  the witness is the compiler-selected callable runs only at creation
  (`proxy.rs:520-533`).
- A live path exists but is unreachable from production:
  `drive_exact_interception_handler` captures the send-site world and
  materializes the trait environment per call (`interception.rs:398-453`), but
  `InterceptionHandler::Projected` has no constructor outside
  `interception.rs` (search of `telos-core/src` and tests).

PROXY-NO-TEXT-FALLBACK: **partial**.

- Generated proxies never reach the text path: `Generated` is checked first and
  the transforming case requires it (`interception.rs:522-524`, `546`).
- The text path still exists in the public VM API.
  `InterceptionHandler::Lookup` is the `#[default]` variant
  (`interception.rs:76-84`) and resolves the constant
  `"intercept(around)"` by ordinary lookup (`interception.rs:23`, `573-610`).
  Only Rust callers construct it (`typed_interception.rs:306`, `402`, `471`).
- Requirement identification is text-keyed at two compile/creation points,
  each inside an identity-checked scope: lowering picks the requirement whose
  encoded selector is `"intercept(around)"` or `"transformSend(around)"` within
  an exact interception-trait evidence record
  (`semantic_lowering.rs:1245-1251`), and creation finds the witness by
  selector text among the creating frame's conformance slots
  (`proxy.rs:168-177`), then cross-checks it against the compiler-selected
  callable and its stable Site/Arm roles (`proxy.rs:206-216`, `520-533`).

## 6. Continuations and allocation

### 6a. Nested Proceed continuation-token correlation: missing

`InterceptionCall` has no continuation token or activation identity
(`heap/interception.rs:20-49`), and `resume_interception` propagates none
(`interception.rs:752-821`). The schema-3 oracle requires a per-Proceed token
to correlate nested handler entries with their continuation. The production
probe `proxy_stacking_runs_outer_then_inner_then_unwinds_inner_then_outer`
(`typed_interception.rs:144-208`) observes order through a side-effect digit
trace only.

### 6b. Escaped Proceed dependency registration: missing

- A first-class `Proceed` is not acquirable from source. The Universe
  `Invocation` declares no `continuation` accessor
  (`packages/universe/src/callable/dispatch.telos:118-143`); `capture_proceed`
  (`interception.rs:686-700`) has no production caller; only the Rust test API
  uses it (`typed_interception.rs:258-350`).
- No world-dependency registration, publication-time validation or release
  exists for captured continuations: `InterceptionCall` holds no world
  dependency (`heap/interception.rs:20-49`), and `publish_dispatch_class`
  (`telos-core/src/vm/dispatch_world.rs:199-204`) has no interception hook (no
  `interception`/`proceed` reference in `dispatch_world.rs`).

### 6c. Invocation allocation (TI-E1): missing

Every intercepted send heap-allocates the `Invocation`
(`interception.rs:352-357`), an `Arc<InterceptionCall>` and a boxed copy of
the arguments (`interception.rs:337-351`). Every `capture_proceed` allocates a
`Proceed` (`interception.rs:690-696`). There is no nonescaping fast path and no
allocation benchmark.

## Other findings in scope (outside obligations 1-6)

- PROXY-SURFACE-EXPLICIT / PROXY-NO-IMPLICIT-T-SURFACE: the Universe
  constructor is `Self<T, I>(of:via:) -> T::Surface` with
  `I |= Intercept<T::Surface>` (`packages/universe/src/proxy.telos:16-20`); the
  ratified `Self<S, T, I>` with explicit `S` is not implemented. The stacking
  test documents this (`typed_interception.rs:182-186`).
- PROXY-REST-SYMBOLIC (TI-P9): `vm/proxy.rs` has no rest-specific synthesis;
  stubs are cloned one per method-table entry (`proxy.rs:258-287`, `365-393`).
  Not probed.
- `forward(to:with:)` is absent from the Universe `Invocation`
  (`dispatch.telos:142` declares only `forward(to:)`).
- Stale doc: `synthesize_proxy` says stubs "resolve the handler by lookup"
  without a witness (`proxy.rs:432-433`), but intercepting synthesis fails
  without one (`proxy.rs:310-316`).

## Test run

Command (repository root):
`RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception -- --test-threads=2`.
Raw logs, timestamps and toolchain are in the
[run record](../probes/evidence/runs/2026-11-19-p3-production-audit/README.md).

Observed: 17 selected, 14 passed, 2 failed, 1 ignored (`scratch_probe_driver`).

| Test | Result | Section |
|---|---|---|
| `invocation_frame_grounds_arm_arguments_and_result_for_membership` | ok | 1 |
| `invocation_membership_survives_source_free_package_loading` | ok | 1 |
| `proxy_of_delivers_calls_to_the_interceptor` | ok | 1, 5 |
| `proceed_is_repeatable_and_reselects_a_more_specific_target_arm` | ok | 2 |
| `forward_to_explicit_target_does_not_borrow_hidden_target_private_authority` | ok | 2 |
| `proxy_stacking_runs_outer_then_inner_then_unwinds_inner_then_outer` | ok | 6a |
| `proxy_of_mediates_final_target_entries` | ok | 4 |
| `proxy_of_shape_follows_static_surface`, `proxy_of_keeps_reserved_root_selectors_local` | ok | other |
| `capability_attenuate_*` (4) | ok | out of scope |
| `transforming_proxy_requires_creation_evidence` | ok, vacuous (fixture does not compile; body guarded by `if let Ok`) | 3 |
| `transforming_proxy_rekeys_selected_arm_result` | **FAILED** | 3 |
| `transforming_proxy_rejects_site_only_mixed_result` | **FAILED** | 3 |

Both failures are compile-time rejections of the fixture at the
`Proxy.transforming<Builder, Dual, Doubler>(target:via:)` creation:
`type.generic.constraint_unsatisfied: ... does not conform to trait TransformSend`.
No transforming proxy is constructed, so the Rekey-era runtime path these tests
target is not exercised end to end at `70371773a`.

The run rewrote the committed `artifacts/universe.telosc` (the committed copy is
stale relative to the Universe source). A re-run of the three transforming
tests with the rebuilt artifact in place failed identically, so the failures do
not depend on artifact freshness. The rewritten artifact was restored to the
committed version and is not part of this audit.

## Ledger mapping

Production column of the P3 rows in
[`claim-ledger.md`](../probes/evidence/claim-ledger.md), using only
EVIDENCE-CONTRACT vocabulary. `BLOCKED` names the missing production
prerequisite. `INCONCLUSIVE` marks rows where production probes ran but do not
decide the claim. No row is promoted to `CHECKED_IMPLEMENTATION` except where a
production probe directly observes the claim.

| Row | Production status | Basis |
|---|---|---|
| TI-N1 | `FAILED` | the optional production control `transforming_proxy_rejects_site_only_mixed_result` ran and its fixture failed to type-check; it also targets the Rekey path |
| TI-P1 | `BLOCKED` | section 1: proven-site caller contract and site mode not transported; Site synthesized from Arm |
| TI-P2 | `BLOCKED` | section 3: ratified transforming path not implemented; Rekey-era probe fails to type-check |
| TI-P2P | `BLOCKED` | needs the ratified transforming path and a trace emitter |
| TI-P3 | `INCONCLUSIVE` | section 2 met in source; the probe observes reselection and repeatability, not the retained-result bound or a world change |
| TI-P4 | `BLOCKED` | section 5: delivery activates a frozen creation-time witness; transforming bound is Rekey |
| TI-P5 | `BLOCKED` | stub construction and diversion now exist; sections 1, 3 and 5 preconditions missing |
| TI-P5C | `BLOCKED` | section 1 deviation 2: checked sites get a required or fabricated Arm <: Site fact; no outer final-value check |
| TI-P6 | `BLOCKED` | section 6a: no continuation token |
| TI-P6T | `BLOCKED` | sections 6a and 3 |
| TI-P7 | unchanged (`PLANNED`) | the differential no-op run is an evaluation item outside this audit |
| TI-P8 | `BLOCKED` | section 6b: Proceed not acquirable from source; no dependency registration |
| TI-P9 | `BLOCKED` | no rest-specific synthesis located; not probed |
| TI-P10 | `CHECKED_IMPLEMENTATION` (intercepting proxies) | section 4: no bypass branch; `proxy_of_mediates_final_target_entries` observes a final call reaching the interceptor |
| TI-P11 | `AUTHORED_NOT_RUN` | only the explicit-forward authority control ran (pass); the reflection/unwrap attack suite did not |
| TI-E1 | `BLOCKED` | section 6c: unconditional allocation |

The TI-P10 promotion is scoped: it covers intercepting proxies only, the
observation is a side-effect counter rather than a schema-3 trace, and the
transforming path (non-ratified) is excluded.

## Follow-ups (not done here)

Implementation work, in dependency order:

1. Transport the caller's call key to proxy stubs for statically bound sends,
   with a proven/checked site mode; move the checked-site result test to the
   outer boundary (section 1).
2. Replace the frozen generated-handler witness with a live proven
   requirement send per call (section 5); retire or test-gate
   `InterceptionHandler::Lookup`.
3. Implement the ratified transforming path: exposed route-set derivation and
   admission, `MappedArmOf` provenance on stubs, exposed-arm selection,
   `Transformation` capability; remove `Rekey`, `rekeyedResult` and
   `rekey_selected_arm` (section 3).
4. Add `Invocation.continuation`, a per-Proceed continuation token, and
   escaped-continuation world-dependency registration (section 6).
5. Add a production trace emitter for the schema-3 oracle, then acquire the
   TI-P1/P3/P6/P10 traces.

Housekeeping: the committed `artifacts/universe.telosc` is stale relative to
the Universe source at `70371773a` (see Test run).
