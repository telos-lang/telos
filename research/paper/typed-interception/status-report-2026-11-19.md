# Typed interception (P3): status report, 2026-11-19

**Follow-up (same day).** The two proof-script fixes from section 2.2 are
applied, and the gate run is recorded at
`probes/evidence/runs/2026-11-19-p3-extension-formal/`. TI-P5C is reconciled
with the C10 traces (now INCONCLUSIVE), and the documentation in section 5 is
updated. Production fixes for section 4.3 run on a separate branch.

Analysis of `research/paper` at `next`@`d7daf6457`, read against the production
sources at that revision. Covers the proofs and how complete they are, the
evidence ledgers, and the implementation state of typed dispatch,
interception, proxies and capabilities.

## 0. Method and what was executed

Read: `typed-interception/` (CHECKPOINT, README, paper, theorem and
correspondence documents), `probes/evidence/claim-ledger.md`,
`typed-interception-subclaim-status.json`, run records under
`probes/evidence/runs/`, `probes/formal/` (README, gates, sources), and the
production paths `telos-core/src/vm/{interception,proxy,dispatch}.rs`,
`telos-core/src/artifact/project.rs`, `telos-core/src/typing/capability.rs`,
`packages/universe/src/proxy.telos` and `docs/spec/lang/dispatch/`.

Executed in this analysis (Coq 8.20.1, opam switch `telos-coq`):

| Command | Result |
|---|---|
| `probes/formal/gate-p3.sh all` on the committed tree | **FAIL** at `TypedInterceptionGenericFamilies.v:71`, so the assumption audit never ran |
| per-file `coqc` of the remaining libraries in a scratch copy | everything compiles except `TypedInterceptionForwardAuthority.v:130` |
| the same two files with the proof-script fixes in section 2.2, then `audit_p3.py` over all 20 P3 libraries | **AUDIT OK: 236/236 closed under the global context across 20 libraries** |
| `probes/formal/gate.sh` (base kernel) | **GATE OK 8/8, AUDIT OK 217/217** |

Not executed: any Cargo test, the Python model suites, the trace oracle,
benchmarks or CI. Production figures below come from the committed run
records. The newest run (`2026-11-19-p3-production-trace`, re-acquired at
`1c0d607da` = C10) predates HEAD by four commits: rustfmt, a clippy fix in
`semantic_lowering.rs`, and a merge that changes semantic Option-case
resolution and Universe build determinism. None of the four touches
`vm/interception.rs`, `vm/proxy.rs` or the interception dispatch path in
substance, but the traces have not been re-acquired at HEAD.

## 1. Executive summary

- **Proofs.** The ratified central result is mechanized and checked:
  TI-N1/N2/N3, the mediation calculus metatheory (preservation, progress,
  strong normalization, termination, arm integrity, proven-site no-rejection,
  identity transparency), the finite instantiation over `FiniteDispatchCore`
  with every premise discharged, stacks (TI-P6, TI-P6T), live Proceed over the
  P1 seed (TI-P8), rest and fixed G (TI-P9), and scoped authority (TI-P11).
  Gate G3 is met. Four post-ratification extension libraries were authored
  but never run. Two compile and close as written. The other two fail on
  `simpl`-related tactic defects, so the committed gate is red. With
  one-line fixes the full set closes (236/236). None of the four is promoted yet.
- **Model.** The Python reference model and the schema-3 oracle implement the
  ratified semantics (CHECKED_MODEL). Extension, live-handler and
  structural-surface models are CHECKED_MODEL in standalone runs.
- **Production.** The plain-interception path now largely follows the
  ratified design: site modes, surface-route Site, live Proceed reselection,
  continuation tokens and leases, a trace recorder, no final bypass, and
  (since C8 to C10) checked send-site contracts that reach the proxy stub.
  All four schema-3 traces pass the oracle. The open gaps are the
  transforming path (still the withdrawn Rekey design; two tests fail to
  compile), live handler overrides (TI-P4), proven-site caller A/R
  (CALL-NO-ARM-CONFLATION, deferred), symbolic rest stubs (TI-P9),
  portable proxy artifacts, and allocation (TI-E1).
- **Bookkeeping drift.** The claim ledger, the canonical subclaim JSON,
  CHECKPOINT, README and paper sections 8, 9 and 11 still report TI-P5C as
  FAILED and the old gate figures. The C10 trace re-acquisition already
  contradicts them.
- **Evaluation and novelty.** Gates G1 and G5 to G7 have not started.

## 2. Proofs and mechanization

### 2.1 Checked libraries (run `2026-11-18-p3-ratified`, re-confirmed today)

| Library | Claims | Status |
|---|---|---|
| `FiniteDispatchCore` | shared finite subtype/route/least-arm kernel | CHECKED_PROOF |
| `TypedInterceptionCharacterization` | TI-N1 order level (`dual_site_only_unsound`, `dual_defeats_every_site_only_rule`), TI-N2 (`site_only_safe_iff_preserves_join`), TI-N3 (`index_must_separate_mapped_results`, `arm_identity_index_is_sound_and_full`) | CHECKED_PROOF |
| `TypedInterceptionSiteOnlyMachine` | TI-N1 operational (`site_only_handler_bound_breaks_proven_delivery`) | CHECKED_PROOF |
| `TypedInterceptionMachine` | calculus Theorems 1 to 7: `fixed_machine_preservation/progress/safety/strongly_normalizing/terminates`, `proven_event_delivers_within_arm`, `boundary_rejection_is_checked_and_within_arm`, `identity_handler_transparent` | CHECKED_PROOF |
| `TypedInterceptionFiniteBridge`, `…FiniteMachineBridge` | TI-P1 construction, TI-P3 Proceed refinement | CHECKED_PROOF |
| `TypedInterceptionExposedSelection` | TI-P2: `finite_transformation_theorem`, `select_arms_natural`, `result_only_exposed_selection_is_mapped_source_selection`, `exposed_selected_arm_has_source` | CHECKED_PROOF |
| `TypedInterceptionFiniteExtensions` | TI-P9 rest exact selector, fixed G | CHECKED_PROOF |
| `TypedInterceptionResultRepresentation` | TI-P2P safe compared with exact caller result | CHECKED_PROOF |
| `TypedInterceptionFiniteStack`, `…TransformedStack` | TI-P6, TI-P6T | CHECKED_PROOF |
| `TypedInterceptionLiveProceed` (+ `BehaviorWorldSeed`, `ExactCallEncoding`) | TI-P8 over the P1 publication registry | CHECKED_PROOF |
| `TypedInterceptionAuthority` | TI-P11 scoped no-forgery | CHECKED_PROOF |
| `TypedInterceptionSeed`, `…Negative`, `…Rekey` | historical vocabulary, hand-listed witness, MappedArmOf derivation (the file name is historical) | CHECKED_PROOF |

The audit (`audit_p3.py`) rejects `Admitted`, `admit`, `Abort`, `Axiom`,
`Parameter`, `Conjecture` and any top-level `Variable`, `Context` or
`Hypothesis`, and requires `Print Assumptions` to be closed. Section premises
that remain (preorder, decidable `<:`, finite lub, a valid finite universe)
are listed in paper section 8 and are the stated model, not hidden axioms.

### 2.2 Post-ratification extensions (authored 2026-11-19, marked AUTHORED_NOT_RUN)

| Library | Purpose | Result today |
|---|---|---|
| `TypedInterceptionEvidenceRoles` | separates checked Site, proven Call, ArmOf, Intercepted and mapped provenance | compiles and closes unmodified |
| `TypedInterceptionLowerArguments` | SOUND-XFORM-LOWER-SHAPE: pack traversal preserves position, labels, rest topology, assigned lane, slot typing | compiles and closes unmodified (deprecation warning: `map_length` should become `length_map`) |
| `TypedInterceptionGenericFamilies` | mapping commutes with fixed-G instantiation under pointwise premises | **fails, line 71**: `simpl` does not unfold `instantiate_arm`/`uniform_map_arm`, so the rewrite finds no subterm. Fix: `unfold instantiate_arm, uniform_map_arm; simpl.` |
| `TypedInterceptionForwardAuthority` | explicit `forward(to:)` confused-deputy rule (`ExplicitTargetGrant`) | **fails, line 130**: `simpl` reduces `Nat.eqb explicit explicit` before the rewrite. Fix: `unfold grant_for_target, is_explicit_target_grant; cbn [grant_target grant_origin].` |

The two fixes exist only in a scratch copy. The patch is at
`/private/tmp/claude-501/-Users-altunhasanli--claude-spares-spare-fsuUoN/ec6fa46d-78ca-40a1-8e34-f0490b3125fe/scratchpad/p3-proof-script-fixes.patch`.
With them applied, all 20 P3 libraries close (236/236; the 215 from the
ratified run plus 21 new items). Promotion still needs the fixes committed
and a recorded `gate-p3.sh all` run under `probes/evidence/runs/`.

Note: the statements are weak in places. `GenericFamilies` proves commutation
only under the hypotheses that instantiation commutes pointwise with FA and
FR, so it is an algebraic lemma, not a derivation from the kernel's generic
machinery. `ForwardAuthority` is a list-filter model over `nat` targets,
detached from the machine. Both are honest about this in their headers. They
close the formal gaps listed in paper section 11 only in that scoped sense.

### 2.3 Gaps in the formal story

- Generic route families and symbolic transformed surfaces are not in the
  finite instantiation (only the abstract calculus and the new commutation
  lemma cover them).
- The live world is covered only for escaped Proceed (type safety under
  accepted publication, not equivalence). Theorems 1 to 7 assume a fixed world.
- Handler-body effects, exceptions and non-termination are outside the calculus.
- No mechanized link from the calculus to the Rust VM. Correspondence is by
  source audit plus oracle-checked traces, which is the paper's stated method.

## 3. Claim completion (proof / model / production)

Production states come from the ledger. Where the C10 run contradicts the
ledger, the corrected reading is in brackets.

| Claim | Proof | Model | Production (ledger) | Notes |
|---|---|---|---|---|
| TI-N1 site-only unsound | CHECKED | CHECKED | FAILED | production control targets the Rekey path and is rejected at compile time (`TransformSend` unsatisfied) |
| TI-N2 join boundary | CHECKED | PLANNED | optional | |
| TI-N3 arm index canonical | CHECKED | n/a | n/a | |
| TI-P1 Site/Arm construction | CHECKED | CHECKED (structural S) | INCONCLUSIVE | children: P1b, P1e, P1f checked; P1a blocked (proven Site is still the route contract, CALL-NO-ARM-CONFLATION deferred); P1c (no G re-inference differential); P1d nominal S only |
| TI-P2 transforming mediation | CHECKED | CHECKED | BLOCKED | all 8 children blocked: no exposed route set, MappedArmOf or exposed-first selection; Rekey still executes |
| TI-P2P representation | CHECKED | CHECKED | BLOCKED | needs TI-P2 path |
| TI-P3 Proceed reselection | CHECKED | CHECKED | INCONCLUSIVE | retained-result rejection after a world change not exercised |
| TI-P4 handler bound / live handler | CHECKED | CHECKED | BLOCKED | subclass override unreachable (section 4.3) |
| TI-P5 progress/SN | CHECKED | CHECKED | BLOCKED | depends on P1a, P4, P2 |
| TI-P5C checked sites | CHECKED | CHECKED | FAILED **[stale: `checked-reject` passes the oracle at C10; P5C-a and P5C-d now have passing evidence; P5C-c (valid checked result accepted) has no positive trace, so the honest parent state is INCONCLUSIVE]** | |
| TI-P6 same-surface stacks | CHECKED | CHECKED | CHECKED_IMPLEMENTATION | token links verified by oracle |
| TI-P6T transformed stacks | CHECKED | CHECKED | BLOCKED | TI-P2 path |
| TI-P7 identity transparency | CHECKED | CHECKED | eval PLANNED | no differential no-op run |
| TI-P8 escaped Proceed live | CHECKED | CHECKED (release) | INCONCLUSIVE | lease mechanism unit-tested; no guest-level W0, W1, W2 publication experiment |
| TI-P9 rest stub | CHECKED | n/a | BLOCKED | no symbolic rest synthesis in `vm/proxy.rs` |
| TI-P10 no final bypass | CHECKED | CHECKED | CHECKED_IMPLEMENTATION | traced |
| TI-P11 authority | CHECKED (scoped); forward rule authored, closes with fix | CHECKED (forward) | AUTHORED_NOT_RUN | explicit-forward test passes; reflection attack suite not run |
| TI-E1 allocation-free no-op | n/a | n/a | BLOCKED | every send allocates `Invocation`, `Arc<InterceptionCall>` and an argument copy |

Paper gates: G2 and G3 met. G4 is partial (plain path only). G1 novelty and
G5 to G7 (dispatch agreement, opacity attack suite, performance) have not
started. G8 is mostly in place (run records, digests, pinned toolchain), but
no benchmark data exists.

## 4. Implementation status

### 4.1 Typed dispatch

- The kernel the paper relies on (route sets, unique-least selection, exact
  selectors, checked boundaries) is implemented. The normative suite is
  `docs/spec/lang/dispatch/` (ratified 2026-11-16).
- Merged in `fix/checked-dispatch-return-boundary` (C1 to C10):
  `ExecutableSendSite` attached to every send bytecode and propagated through
  all dispatch paths. Dynamic return boundaries are enforced across dispatch,
  control and unwind paths, unified as `VM::check_result_boundary`. Checked
  call sites are separated from proven call keys, and schema-10 artifacts
  persist proven and checked send-site rows. `CheckedCallSiteSpec` splits A
  and R once at lowering and materialization. Artifact chunks without a row
  dispatch as `Unrecorded`, and interception fails closed on them
  (`vm/interception.rs:445`).
- This closes the earlier upstream defect: Dynamic sends lost their caller
  contract, and DSP-RESULT-EXPECTS was not observed even without a proxy.
- Deferred: **CALL-NO-ARM-CONFLATION**. Proven sites carry no caller A/R, so
  a proven Site is synthesized from `S`'s route contract. This needs semantic
  publication for bound sends and a schema-10 Proven row payload. It blocks
  TI-P1a.
- Deferred by decision: **MSG-SELECTOR-TYPED** (`TSel` erased to `Selector`).
- Unrelated wider failures at C10: `telos-core --lib` 431 passed / 14 failed;
  `modules_package_chain::` 5 failed on `PackageOrigin::Path is not registered`.

### 4.2 Interception (plain path)

Met:

- `InterceptionSiteMode::{Proven, Checked}` on every `InterceptionCall` and
  trace event. A checked site runs the outer boundary after the handler
  (`check_checked_site_boundary`), and no Arm <: Site fact is required first.
- A proven Site is the declared route contract of `S` under fixed G. For a
  nominal `S` the Arm is selected in `S`'s route. Caller G is read from the
  callee environment, not re-inferred.
- Proceed (`resume_interception`) reselects in the current world under the
  captured G and checks against the retained arm. It is repeatable.
- `Invocation.continuation -> Proceed<S, Arm>` is acquirable from source.
  Escaped continuations re-send live.
- `ContinuationToken` per activation, with the parent token recorded on
  nested capture.
- `ContinuationLease` (weak registry). `install_method_binding` calls
  `validate_continuation_dependencies` and refuses a publication that widens
  a retained result; the lease is released on drop.
- Schema-3 trace recorder (`TELOS_TRACE_OUT`). `plain`, `stacked`,
  `final-route` and `checked-reject` all pass the oracle.

Open:

- Structural `S` still selects on the target class (TI-P1d structural).
- No production experiment for live-world publication against a held lease
  (TI-P8c/d/e).
- Retained-result rejection after a world change is not exercised (TI-P3).

### 4.3 Proxies

Met: generated stubs (`synthesize_proxy`, `activate_proxy_stub`), shape from
the static surface, reserved root selectors kept local, final entries
mediated, stacking, explicit-forward authority. The frozen-witness and
selector-text delivery paths have been removed (PROXY-NO-TEXT-FALLBACK).

Open, in dependency order:

1. **Transforming path is the withdrawn Rekey design.** `Proxy.transforming`
   with `TransformSend` and `MapResults<F>` in `packages/universe/src/proxy.telos`,
   the `rekeyedResult` law member, and `rekey_selected_arm`
   (`telos-core/src/vm/interception.rs:835`, called at `:782`). There is no
   exposed route set, `MappedArmOf`, `Transformation` capability or
   exposed-first selection. `transforming_proxy_rekeys_selected_arm_result`
   and `transforming_proxy_rejects_site_only_mixed_result` fail at compile
   time. `transforming_proxy_requires_creation_evidence` passes vacuously
   (guarded by `if let Ok(program)`). The Universe doc comments still
   describe the Rekey design as current.
2. **Live handler override (TI-P4).** `resolve_conformance_method_in_world`
   (`telos-core/src/vm/dispatch.rs:2505`) returns the detached impl for the
   selected `CallableId` before consulting the receiver class, so a subclass
   `impl Intercept<S>` is never reached. The test is ignored
   (`typed_interception.rs:1319`). The fix needs a most-specific-conformance
   lookup for the receiver class.
3. **Symbolic rest stub (TI-P9).** Stubs are cloned one per method-table entry.
4. **Artifact portability.** `ExecutableProjectionError::UnportableProxyCreation`
   (`telos-core/src/artifact/project.rs:108`) refuses any chunk with a
   proxy-creation site. The paper side has a portable recipe model
   (`interception_artifact_recipe.py`, CHECKED_MODEL), but the compiler and
   loader have none.
5. **TI-E1.** No nonescaping or allocation-free path, and no allocation benchmark.

### 4.4 Capabilities

Three distinct authority mechanisms are in play.

- **Attenuated capabilities** (`Capability.attenuate<P, T>`,
  `docs/spec/lang/dispatch/capabilities.md`, rules CAP-CLOSED,
  CAP-FORWARD-ONLY, CAP-NO-EXTRA, CAP-ROOT-LOCAL, CAP-DYNAMIC-CONFINED,
  CAP-REFLECTION-CONFINED, CAP-NO-RECOVER, CAP-FINAL-NO-HOLE). These are
  implemented as closed-surface generated stubs driven by creation evidence
  on the calling send; they fail closed without that evidence. Four tests pass:
  confines target to protocol, rejects a Dynamic target, keeps root selectors
  local, rejects a generic wrapper surface. They are out of P3's claim
  scope, and no audit against CAP-REFLECTION-CONFINED or CAP-NO-RECOVER
  has been recorded.
- **Mediation capabilities** (`Invocation`, `Proceed`). TI-P11 is a scoped,
  checked no-forgery proof. The explicit-forward deputy rule is modelled in
  Python (CHECKED_MODEL) and in Coq (closes with the fix above). Production:
  `forward_to_explicit_target_does_not_borrow_hidden_target_private_authority`
  passes, but the reflection/unwrap attack suite (G6) has not been run.
  Natives returning an interception capability skip result specialization
  (`typing/reify.rs`).
- **Typing reflection capabilities** (`telos-core/src/typing/capability.rs`,
  10 VM-owned `TypingCapability` bits). These belong to the reflection
  authority model and are not part of P3.

## 5. Inconsistencies to fix (documentation only)

1. `claim-ledger.md` TI-P5C row and `typed-interception-subclaim-status.json`
   (TI-P5C-a and -d FAILED; P1a blocker text citing TI-P5C) predate the C10
   re-acquisition. Commit `2a9bf91ea` updated only the run directory. The
   `checked_site_defers_the_result_check_to_the_outer_boundary` test now
   passes rather than being ignored.
2. `CHECKPOINT.md` "Not done" item (1) and paper sections 9 and 11 still say
   Dynamic sends reach the stub without a contract and the checked trace fails.
3. Paper section 8, README and CHECKPOINT cite "18/18, 215/215" for
   `gate-p3.sh all`. The gate now covers 20 libraries plus 2 dependencies and
   fails as committed.
4. Paper section 9's first paragraph and table describe the `70371773a`
   state as current. Only the following paragraph reflects the implementation pass.
5. Paper section 11 says LowerArguments and the deputy rule are not
   mechanized. They are now authored, and (with the fixes) they close.
6. `packages/universe/src/proxy.telos` doc comments present result-only
   Rekey as the design.

## 6. Recommended next steps

1. Commit the two proof-script fixes, run `gate-p3.sh all`, and record a run
   that promotes the four extension libraries. Optionally fix the
   `map_length` deprecation.
2. Reconcile the TI-P5C ledger, JSON, CHECKPOINT and paper with the C10
   traces, and add a positive checked-accept trace for TI-P5C-c.
3. Production, in order: ratified transforming path with Rekey removed
   (unblocks TI-P2, TI-P2P, TI-P6T, TI-N1 control); receiver-class
   conformance lookup (TI-P4); CALL-NO-ARM-CONFLATION (TI-P1a); symbolic rest
   stub (TI-P9); portable proxy-creation evidence; TI-E1.
4. Evidence: guest-level W0, W1, W2 lease experiment (TI-P8), world-change
   Proceed rejection (TI-P3), structural-S production trace (TI-P1d), G
   re-inference differential (TI-P1c).
5. Evaluation and novelty: G5 differential, G6 attack suite, G7
   allocation/latency protocol, G1 primary-source comparison.

## 7. Reproduction

```bash
eval $(opam env --switch=telos-coq)
research/paper/probes/formal/gate-p3.sh all
research/paper/probes/formal/gate.sh
```

```bash
RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception -- --test-threads=2
```
