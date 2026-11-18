# Typed-interception probe plan

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


The canonical cross-paper probe taxonomy is [../probes/PROBE-ARCHITECTURE.md](../probes/PROBE-ARCHITECTURE.md). This file assigns P3 acceptance requirements.

## Phase A — negative result

1. Start from the canonical admitted fixture in `../probes/model/interception_examples.py`: abstract `Node`, exact runtime `Expr`/`Stmt`, covariant branch results, and a mapped route that remains monotone.
2. Confirm surface admission independently from the denotational witness.
3. Produce the `box-mixed` value accepted by hypothetical `F(Site.Result)` but outside the armwise transformed caller result.
4. Shrink and preserve any independently generated counterexample to the same essential shape.
5. Add the join-preserving positive control.
6. Separate the exact-join characterization from the wider-static-upper-bound case.
7. Mutate the positive dual-index rule back to Site-indexing and require the suite to fail.

Gate: no positive implementation claim until the negative witness is independently reproducible.

## Phase B — key construction

Acquire compiler/runtime evidence for TI-KEY-01 through TI-KEY-07. Dumps/traces must show structural inputs, not pointer addresses only. The exact incoming selector and fixed `G` must be observable in debug/probe builds.

Gate: every Invocation construction path proves the same Site/Arm relation.

## Phase C — mapped surfaces, Rekey, and caller Result representation

Cover identity mapping, result mapping, corresponding-arm uniqueness, final/sacred skipping, generic/rest preservation, and transform composition. Generate random valid route sets and reject non-monotone mapped results before proxy creation.

For each mapped call, independently compute armwise semantic caller bounds and inspect the concrete compiler-emitted caller Result. Require safe containment. Where exact precision is claimed, enumerate the frozen finite type universe and reject any spurious concrete Result inhabitant.

Gate: no call path computes the **handler bound** from Site when the spec requires Arm; every concrete caller Result safely contains the semantic mapped outcomes.

## Phase D — Proceed and stacking

Test direct Proceed, changed arguments within `Arm.Arguments`, target more-specific reselection, zero/multiple Proceed calls according to the language policy, escape promotion, and stacks of depth 1/2/4/8. Record handler order and each Site/Arm pair.

The reference model now has a first operational stack handoff state. Add controls that kill: reusing the original broad Site for the inner layer; reconstructing/re-inferring G; handing off across a mismatched target/source world; or treating a transformed stack as if the same-surface untransformed rule applied.

Gate: inner same-surface Site equals outer Arm, the handoff uses the outer target surface as the inner source surface, and the deepest returned result remains within every enclosing retained Arm/Site during unwind. Production acceptance requires a nested return timeline or equivalent VM correspondence, not only structural parent IDs.

## Phase E — generics and rest

For generic routes, compare explicit and inferred calls after inference has produced one ground descriptor. For dynamic generic sends, instrument the inference boundary and assert exactly one fixed `G` feeds both Site and Arm.

For rest surfaces, vary exact selectors through one symbolic declaration and assert one rest stub plus exact per-call keys.

## Phase F — finality, opacity, authority

Attempt interception of target-final routes through direct calls, narrowed views, transformed views, reflection, acquired method/family handles, typed perform, message conversion, and proxy stacking. The handler must not become a bypass around finality or an authority escalation path.

## Phase G — allocation and performance

Benchmark:

- direct one-arm;
- direct multi-arm;
- no-op proxy one-arm;
- no-op proxy multi-arm;
- stack depth 2/4/8;
- logging/timing handler;
- result-mapping handler;
- escaped Proceed;
- generic route;
- rest selector;
- final bypass;
- megamorphic proxy types.

Record latency distributions, allocations/send, bytes/send, GC events, inline-cache hit/miss, generated proxy types/stubs, and code size.

The strongest local implementation claim should be zero heap allocation for nonescaping/no-identity-observation views. Do not promise universal zero allocation.

## Phase H — differential fuzzing

Generate finite subtype graphs and route families satisfying shared world formation. For each static site and exact runtime tuple, compare:

- independent reference selection;
- production direct dispatch;
- production proxied dispatch;
- Site/Arm trace;
- Rekey result;
- stacked proxy result.

Preserve failing seeds and minimized cases.

## Required mutation kills

The submission evidence must show that probes kill, at minimum: Site-for-Arm Rekey, dropped result refinement, first-admitting selection, illegal mapped monotonicity, reuse of the original broad Site in an inner same-surface stack layer, generic reconstruction between stack layers, final-route interception, wrong-arm finality classification, pseudo rest selector, escaped raw-stack invocation state, and cache reuse across selector/G.

## No-run status

This plan is authored only. No probe listed here was executed during the repository reorganization.


## Production trace v2 controls

- **TI-TRACE-01:** independent manifest Site/Arm/entry-target tuple matches emitted stub-entry evidence.
- **TI-TRACE-02:** mapped handler emits exactly one Rekey event matching the independently expected mapped Arm.
- **TI-TRACE-03:** every Proceed has a unique `proceed_id` and exactly one matching target return to the handler.
- **TI-TRACE-04:** target return type refines the actual target-selected Arm result.
- **TI-TRACE-05:** handler result refines both its precise handler bound and the caller-result contract.
- **TI-TRACE-06:** final bypass contains no handler entry/return or Proceed activity and has one direct target return.
- **TI-TRACE-07:** finality is checked against the entry target Arm, not inferred from the retained source Arm.
- **TI-TRACE-08:** explicit untyped-message dispatch, dynamic result cast, or forged invocation events fail the typed-path oracle.
