# Typed-interception conjunctive subclaim ledger

**Status:** human-readable projection of `typed-interception-subclaim-status.json`. Parent promotion is governed by [../EVIDENCE-CONTRACT.md](../EVIDENCE-CONTRACT.md); the JSON record is canonical for automated promotion checks.

This ledger decomposes the production-facing parent claims whose previous rows bundled several independent semantic obligations. A checked theorem or model result does not automatically promote the corresponding production child.

## TI-P1 — Site / Arm construction

| Child | Obligation | Model / proof state | Production state at latest recorded production run | Promotion blocker |
|---|---|---|---|---|
| TI-P1a | captured Site is the initiating caller Site, not reconstructed from the selected Arm or a broad route surrogate | checked model / checked proof | **BLOCKED** | proven production path still uses a route-contract Site rather than demonstrating the canonical caller key (CALL-NO-ARM-CONFLATION deferred: proven sites carry no caller A/R) |
| TI-P1b | Site selector = Arm selector = exact incoming selector | checked model / checked proof | **CHECKED_IMPLEMENTATION** for recorded plain/stacked/final traces | rest-selector production coverage still separate under TI-P9 |
| TI-P1c | one fixed generic descriptor `G` is preserved through Site and Arm without re-inference | checked central model / checked central proof; symbolic transformed-family Python extension **CHECKED_MODEL** in `2026-11-19-p3-extension-model`; Coq extension authored but unchecked | **INCONCLUSIVE** | recorded traces agree where `G` is present, but no production generic differential proves absence of re-inference; preregistered `generic-transformed-family.json` |
| TI-P1d | interception Arm is selected from promised surface `S`, not from hidden target extras | central model/proof checked; standalone structural-`S` adversarial control **CHECKED_MODEL** in `2026-11-19-p3-live-handler-structural-model` | **CHECKED_IMPLEMENTATION** for nominal `S` only | structural `S` production experiment remains unclosed; preregistered `future-experiments/structural-surface-selection.json` |
| TI-P1e | Site arguments retain caller pack while Arm arguments retain selected declared pack; they may differ | checked model / checked proof | **CHECKED_IMPLEMENTATION** for recorded broad-Site/narrow-Arm cases | checked caller-pack transport is traced only for the Dynamic-receiver `checked-reject` fixture |
| TI-P1f | at proven sites, selected Arm result refines Site result | checked model / checked proof | **CHECKED_IMPLEMENTATION** for recorded proven traces | none for the traced plain subset |

**Parent TI-P1:** **INCONCLUSIVE**. The checked implementation evidence is a subset only; full promotion remains forbidden until TI-P1a, TI-P1c and structural TI-P1d close.

## TI-P2 — transformed mediation

| Child | Obligation | Model / proof state | Production state | Promotion blocker |
|---|---|---|---|---|
| TI-P2a | mapped route set is independently admitted by ordinary route formation | checked model / checked proof | **BLOCKED** | ratified transformed route construction absent |
| TI-P2b | runtime selects ExposedArm in `TransformedSurface<S,FA,FR>` | checked model / checked proof | **BLOCKED** | current production path remains pre-ratification |
| TI-P2c | Source arm is retained `MappedArmOf` derivation provenance, not structural reverse lookup | checked model; proof checked for existing finite formulation | **BLOCKED** | no production `MappedArmOf` transport |
| TI-P2d | `ExposedArm.Arguments = MapPack(Source.Arguments,FA)` | central transformed model checked; standalone `LowerArguments` pack/type topology **CHECKED_MODEL** in `2026-11-19-p3-extension-model`; Coq extension authored but unchecked | **BLOCKED** | no ratified transformed production path |
| TI-P2e | `ExposedArm.Result = FR<Source.Result>` | checked model / checked proof | **BLOCKED** | no ratified transformed production path |
| TI-P2f | mapped caller values are never source-preselected before lowering | focused nonidentity-FA model control authored | **BLOCKED** | production still needs exposed-first selection |
| TI-P2g | no executable Rekey lookup participates in transformed mediation | model/oracle forbid Rekey events; static ratification audit authored | **BLOCKED** | executable/runtime Rekey residue remains until migration |
| TI-P2h | symbolic generic route families are grounded from one fixed `G`; uniform mapping and instantiation commute and no mapped-side re-inference occurs | symbolic Python generic-family model **CHECKED_MODEL** in `2026-11-19-p3-extension-model`; Coq `TypedInterceptionGenericFamilies` authored but unchecked | **BLOCKED** | no production generic transformed-family correspondence trace; preregistered `generic-transformed-family.json` |

**Parent TI-P2:** **BLOCKED** in production. No subset result may promote it.

## TI-P5C — checked caller sites

| Child | Obligation | Model / proof state | Production state | Promotion blocker |
|---|---|---|---|---|
| TI-P5C-a | checked Site remains `CallSite<S>` and is not promoted to proven `Call<S>` | checked model / checked proof | **CHECKED_IMPLEMENTATION** for the recorded Dynamic-receiver `checked-reject` trace at C10 (`site_mode: checked`) | only one checked path is traced; Message/perform sends and artifact-loaded checked rows are not |
| TI-P5C-b | VM does not require or fabricate `Arm.Result <: Site.Result` for checked Site | checked model / checked proof | **CHECKED_IMPLEMENTATION** for the recorded `checked-reject` trace: the handler is entered although `Arm.Result = Int \| String` is not a subtype of `Site.Result = Int` | only one checked path is traced |
| TI-P5C-c | final value inside checked `Site.Result` is accepted | checked model / checked proof | **INCONCLUSIVE** | no production trace of a checked site whose final value lies inside `Site.Result` |
| TI-P5C-d | final value outside checked `Site.Result` is rejected at the outer boundary | checked model / checked proof | **CHECKED_IMPLEMENTATION** for the recorded `checked-reject` trace: `String` is rejected by `boundary_reject` (`site_result`) for caller `R = Int` | only one checked path is traced |
| TI-P5C-e | proven sites do not boundary-reject | checked model / checked proof | **CHECKED_IMPLEMENTATION** for recorded proven traces | none for the traced plain subset |

**Parent TI-P5C:** **INCONCLUSIVE**. The C10 re-acquisition (`runs/2026-11-19-p3-production-trace`) closes the earlier FAILED children for the traced Dynamic-receiver fixture. Promotion needs a checked-accept trace (TI-P5C-c) and checked traces beyond that one fixture.

## TI-P8 — escaped Proceed across worlds

| Child | Obligation | Model / proof state | Production state | Promotion blocker |
|---|---|---|---|---|
| TI-P8a | source code can acquire an escaped Proceed / continuation | checked proof contract; model support | **CHECKED_IMPLEMENTATION** | source-level acquisition observed |
| TI-P8b | escaped Proceed is repeatable and performs fresh target sends | checked model / checked proof | **CHECKED_IMPLEMENTATION** in focused implementation test | no full-world trace yet |
| TI-P8c | a compatible later world is observed by an existing Proceed | checked model / checked proof | **INCONCLUSIVE** | no guest-level W0→W1 production experiment |
| TI-P8d | incompatible result-widening publication is refused while the retained Proceed lease is live | checked proof | **CHECKED_IMPLEMENTATION** at focused lease/unit level | still needs guest-level publication trace for publication claim |
| TI-P8e | once the continuation dependency dies, the old lease no longer blocks publication | explicit release semantics and focused model controls authored; proof extension not yet checked | **INCONCLUSIVE** | no end-to-end W2 retry after release |

**Parent TI-P8:** **INCONCLUSIVE** until the W0/W1/W2/release experiment is acquired. Preregistered multi-phase production plan: `future-experiments/live-proceed-world.json`.

## Promotion rule

A parent is `CHECKED_IMPLEMENTATION` only if every required child is `CHECKED_IMPLEMENTATION` at compatible revisions and scopes. A scoped child such as “nominal `S` only” cannot silently satisfy a broader structural-surface parent obligation.
