# Buildwork consolidation inventory

Status: **non-normative migration record**, 2026-11-30. Worktree baseline: `fdd3ccfce` plus local changes.

Rows marked **review** are initial triage, not clause-by-clause verification. Retained documents do not acquire normative authority. The architecture and semantic owners in `docs/spec` take precedence.

## Disposition matrix

| Document | Topic / candidate owner | Action | Review status |
|---|---|---|---|
| [README.md](README.md) | BW decision ledger | MERGE / HISTORICAL | authority clarified; per-ID review pending |
| [arch/dispatch-reflection/CURRENT-HANDOFF.md](arch/dispatch-reflection/CURRENT-HANDOFF.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/CURRENT-SOURCE-MAP.md](arch/dispatch-reflection/CURRENT-SOURCE-MAP.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/I1-call-capability-evidence.md](arch/dispatch-reflection/I1-call-capability-evidence.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/I2-route-resolution-kernel.md](arch/dispatch-reflection/I2-route-resolution-kernel.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/I3-route-reflection-descriptors.md](arch/dispatch-reflection/I3-route-reflection-descriptors.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/I4-executable-route-reflection.md](arch/dispatch-reflection/I4-executable-route-reflection.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/I5-interception-runtime.md](arch/dispatch-reflection/I5-interception-runtime.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/I6-artifacts-and-migration.md](arch/dispatch-reflection/I6-artifacts-and-migration.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/I7-certification.md](arch/dispatch-reflection/I7-certification.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/IMPLEMENTATION-STATUS.md](arch/dispatch-reflection/IMPLEMENTATION-STATUS.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/PLAN.md](arch/dispatch-reflection/PLAN.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/README.md](arch/dispatch-reflection/README.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/VERIFICATION.md](arch/dispatch-reflection/VERIFICATION.md) | Dispatch semantics / reflection / typed-dispatch architecture | IMPLEMENTATION | review |
| [arch/dispatch-reflection/dispatch-capability-architecture.md](arch/dispatch-reflection/dispatch-capability-architecture.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/families-authority-cross-amendment.md](arch/dispatch-reflection/families-authority-cross-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/methods-dynamic-route-amendment.md](arch/dispatch-reflection/methods-dynamic-route-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/reflection-route-descriptors-amendment.md](arch/dispatch-reflection/reflection-route-descriptors-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/reflection-views-and-snapshots.md](arch/dispatch-reflection/reflection-views-and-snapshots.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/reified-types-call-key-amendment.md](arch/dispatch-reflection/reified-types-call-key-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/route-reflection-architecture.md](arch/dispatch-reflection/route-reflection-architecture.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/route-sets-reflection-amendment.md](arch/dispatch-reflection/route-sets-reflection-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/surfaces-route-arm-amendment.md](arch/dispatch-reflection/surfaces-route-arm-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/typed-dispatch-route-resolution-amendment.md](arch/dispatch-reflection/typed-dispatch-route-resolution-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/dispatch-reflection/typed-interception-capability-amendment.md](arch/dispatch-reflection/typed-interception-capability-amendment.md) | Dispatch semantics / reflection / typed-dispatch architecture | OPEN / MERGE candidate | review |
| [arch/references/research-report-route-algebra-semantic-subtyping.md](arch/references/research-report-route-algebra-semantic-subtyping.md) | Research evidence | HISTORICAL | review |
| [arch/references/research-report-second-order-technical-audit-telos-route-algebra.md](arch/references/research-report-second-order-technical-audit-telos-route-algebra.md) | Research evidence | HISTORICAL | review |
| [arch/references/research-report-typed-route-sets-and-static-dispatch-planning.md](arch/references/research-report-typed-route-sets-and-static-dispatch-planning.md) | Research evidence | HISTORICAL | review |
| [arch/typed-dispatch/README.md](arch/typed-dispatch/README.md) | Canonical typed-dispatch architecture | MERGE / HISTORICAL | review |
| [arch/typed-dispatch/current-implementation-map.md](arch/typed-dispatch/current-implementation-map.md) | Canonical typed-dispatch architecture | MERGE / HISTORICAL | dated replacement map; remainder review |
| [arch/typed-dispatch/dispatch-worlds-and-runtime.md](arch/typed-dispatch/dispatch-worlds-and-runtime.md) | Canonical typed-dispatch architecture | MERGE / HISTORICAL | capture timing verified; semantic owner updated; remainder review |
| [arch/typed-dispatch/route-composition-and-application.md](arch/typed-dispatch/route-composition-and-application.md) | Canonical typed-dispatch architecture | MERGE / HISTORICAL | review |
| [arch/typed-dispatch/typed-dispatch-artifacts-and-incrementality.md](arch/typed-dispatch/typed-dispatch-artifacts-and-incrementality.md) | Canonical typed-dispatch architecture | MERGE / HISTORICAL | planning requirements retained outside spec; current source seams described |
| [arch/typed-dispatch/typed-dispatch-lowering-and-planning.md](arch/typed-dispatch/typed-dispatch-lowering-and-planning.md) | Canonical typed-dispatch architecture | MERGE / HISTORICAL | review |
| [arch/typed-dispatch/typed-dispatch-model.md](arch/typed-dispatch/typed-dispatch-model.md) | Canonical typed-dispatch architecture | MERGE / HISTORICAL | review |
| [impl/telos-buildwork-A0-implementation-plan.md](impl/telos-buildwork-A0-implementation-plan.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-A1-detailed-implementation-plan.md](impl/telos-buildwork-A1-detailed-implementation-plan.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-b0-implementation-plan.md](impl/telos-buildwork-b0-implementation-plan.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-b0-next-audit-2026-11-07.md](impl/telos-buildwork-b0-next-audit-2026-11-07.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-b1-implementation-plan.md](impl/telos-buildwork-b1-implementation-plan.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-b2-corrected.md](impl/telos-buildwork-b2-corrected.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-b2-implementation-plan.md](impl/telos-buildwork-b2-implementation-plan.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-p0-implementation-plan.md](impl/telos-buildwork-p0-implementation-plan.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-p0-requirements-analysis.md](impl/telos-buildwork-p0-requirements-analysis.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-p2-closure-change-spec.md](impl/telos-buildwork-p2-closure-change-spec.md) | Implementation history / plans | IMPLEMENTATION | review |
| [impl/telos-buildwork-ratified-p1-spec-fixes-guide.md](impl/telos-buildwork-ratified-p1-spec-fixes-guide.md) | Implementation history / plans | IMPLEMENTATION | review |
| [mostrecent/typed-dispatch.md](mostrecent/typed-dispatch.md) | Dispatch proposal vs current dispatch owners | MERGE / OPEN candidate | review |
| [probes/01-pack-levels.md](probes/01-pack-levels.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/02-call-shapes.md](probes/02-call-shapes.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/03-tuple-and-pack.md](probes/03-tuple-and-pack.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/04-lane-subtyping.md](probes/04-lane-subtyping.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/05-product-surfaces.md](probes/05-product-surfaces.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/06-reification-and-descriptors.md](probes/06-reification-and-descriptors.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/07-rest-dispatch.md](probes/07-rest-dispatch.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/08-never-and-unit.md](probes/08-never-and-unit.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/09-records-and-rows.md](probes/09-records-and-rows.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/10-iteration-and-indexing.md](probes/10-iteration-and-indexing.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/11-decidability.md](probes/11-decidability.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/12-wider-coherence.md](probes/12-wider-coherence.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/13-usage-sketches.md](probes/13-usage-sketches.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/14-proto-core.md](probes/14-proto-core.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/15-proto-surfaces.md](probes/15-proto-surfaces.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/16-proto-sketches.md](probes/16-proto-sketches.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/README.md](probes/README.md) | Probe or investigation evidence | HISTORICAL | review |
| [probes/evidence/01-pack-levels.evidence.md](probes/evidence/01-pack-levels.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/02-call-shapes.evidence.md](probes/evidence/02-call-shapes.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/03-tuple-and-pack.evidence.md](probes/evidence/03-tuple-and-pack.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/04-lane-subtyping.evidence.md](probes/evidence/04-lane-subtyping.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/05-product-surfaces.evidence.md](probes/evidence/05-product-surfaces.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/06-reification-and-descriptors.evidence.md](probes/evidence/06-reification-and-descriptors.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/07-rest-dispatch.evidence.md](probes/evidence/07-rest-dispatch.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/08-never-and-unit.evidence.md](probes/evidence/08-never-and-unit.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/09-records-and-rows.evidence.md](probes/evidence/09-records-and-rows.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/10-iteration-and-indexing.evidence.md](probes/evidence/10-iteration-and-indexing.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/11-decidability.evidence.md](probes/evidence/11-decidability.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/12-wider-coherence.evidence.md](probes/evidence/12-wider-coherence.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/13-usage-sketches.evidence.md](probes/evidence/13-usage-sketches.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/14-proto-core.evidence.md](probes/evidence/14-proto-core.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/15-proto-surfaces.evidence.md](probes/evidence/15-proto-surfaces.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/16-proto-sketches.evidence.md](probes/evidence/16-proto-sketches.evidence.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [probes/evidence/README.md](probes/evidence/README.md) | Probe observations; no semantic owner | HISTORICAL | review |
| [proto/INDEX.md](proto/INDEX.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/authoring.md](proto/authoring.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/authority-and-reflection.md](proto/authority-and-reflection.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/deferred.md](proto/deferred.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/kernel.md](proto/kernel.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/language-additions.md](proto/language-additions.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/live-handle.md](proto/live-handle.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/object-semantics.md](proto/object-semantics.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/package-layout.md](proto/package-layout.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/proto.md](proto/proto.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/ratified-impact.md](proto/ratified-impact.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/soundness.md](proto/soundness.md) | Proto design; no adoption inferred | OPEN | review |
| [proto/verification.md](proto/verification.md) | Proto design; no adoption inferred | OPEN | review |
| [ratified/conversions.md](ratified/conversions.md) | Typing/conversions; traits; selectors; numerics | OPEN / PROMOTE candidate | core separated conceptually; adoption and source gaps |
| [ratified/data-product-construction-decomposition-authority.md](../../../spec/lang/product/construction.md) | Product suite and structural reflection | RETIRE | reconciled; redirect |
| [ratified/data-product-model.md](../../../spec/lang/product/model.md) | Product suite and structural reflection | RETIRE | reconciled; redirect |
| [reports/2026-11-06-probe-evidence-evaluation.md](reports/2026-11-06-probe-evidence-evaluation.md) | Probe or investigation evidence | HISTORICAL | review |
| [reports/2026-11-06-soundness-decidability-and-toolchain-investigation.md](reports/2026-11-06-soundness-decidability-and-toolchain-investigation.md) | Probe or investigation evidence | HISTORICAL | review |
| [reports/typed-dispatch-1.md](reports/typed-dispatch-1.md) | Probe or investigation evidence | HISTORICAL | review |
| [reports/typed-dispatch-2.md](reports/typed-dispatch-2.md) | Probe or investigation evidence | HISTORICAL | review |
| [reports/typed-dispatch-3.md](reports/typed-dispatch-3.md) | Probe or investigation evidence | HISTORICAL | review |
| [reports/typed-dispatch-4.md](reports/typed-dispatch-4.md) | Probe or investigation evidence | HISTORICAL | review |
| [typed-dispatch-fable-prompt.md](typed-dispatch-fable-prompt.md) | Dispatch handoff or prompt | IMPLEMENTATION | review |
| [typed-dispatch-handoff.md](typed-dispatch-handoff.md) | Dispatch handoff or prompt | IMPLEMENTATION | review |

Non-Markdown probe raw outputs, helper scripts and research PDFs are retained as evidence/tooling; they are not candidate normative documents.

## Verified migration decisions

- Product model and constructor/decomposition proposals: current product, component, construction, initialization, behavior, sum and reflection owners cover the surviving core. Older rules about constructor access, hidden-arity exactness, defaults, partial self and variants are superseded. Two old pages are now redirects.
- The old dispatch runtime capture rule is explicitly adopted into the world semantic owner and execution/world architecture, corroborated by `invoke_at`.
- The old typed-dispatch artifact packet and incremental-dependencies chapter retain prospective package/linked scope and invalidation requirements in planning history. Only the current exact module-route fact and persistence mechanisms are described in the current architecture.
- The historical architecture packet indexes are demoted; the new canonical implementation map is dated and expressly non-normative.
- Product constructor schema and omission, keyed structural equality/hash order are made explicit; source inspection is not runtime parity certification.

## Conversion promotion gate

The stable candidate is explicit `as` with annotation-compatible subsumption/adoption first and ordinary `From<S>` route dispatch only as the next alternative. The source proposal specifies no downcast, no implicit From, no chaining or lifting, complete targets, static coverage, same-arm agreement, and termination/no-raise/purity evidence. A Dynamic source cannot select From. This is not yet promoted: the source proposal explicitly requires adoption by current owners; parser, trait, effect evidence, selector adoption and direct-send parity need review. Keep existing algebraic realization semantics intact until the open exception is resolved. The proposed owner is a focused typing conversion chapter, with trait/selector/route cross-references rather than duplicated contracts.

## BW ledger and remaining review

BW-121/BW-132 are conversion candidates, not implementation receipts. BW-091/BW-093 and their later SumData amendments must be read against the current product/sum and class-tower owners. BW-035/BW-046 family-authority rules must be checked against the current callable/authority chapters; static Family evidence is not a frozen Method snapshot. The other BW decisions require individual ownership and supersession review.

Next: clause-level audit of the remaining architecture packets, the full BW ledger, proto, and evidence/implementation documents; record any missing accepted rules, identify conflicts, and only then retire additional documents.

## Architecture promotion policy correction — 2026-11-30

Only completed implementation slices with current evidence enter docs/spec/arch. The earlier architecture target chapters and certification plans were relocated to implementation-spec/architecture-history; their requirements are no longer current architectural claims. Static bound Family source observations are retained below as unfinished-work evidence, not promoted.

| Concern | Current source seam | Observed evidence / limit |
|---|---|---|
| Static bound Family | `telos-semantic/src/static_value/store.rs`, `static_callable.rs`, `static_eval/machine.rs` | Static allocation identity, receiver, types, behavioral selector spec, viewer and member evidence; member evidence is not a frozen Method snapshot. |
| Static Family artifacts | `telos-semantic/src/static_value/artifact.rs` | Export and relocation of stable owners, receiver/type references and member evidence; shape validation is explicitly not visibility authentication. Runtime materialization and full acquisition/import authority parity require separate verification. |

## Disposition at 9c848a004

The buildwork source directory is retired. Two fully migrated product redirect copies were deleted. Other materials remain archived: unresolved conversions/proto, proposed dispatch amendments, implementation planning, probes and research evidence. This is document-level disposition, not clause-level adoption of the entire BW ledger. The canonical dispatch/product/reflection owners and current architecture retain precedence.
