# Consolidated implementation frontier — 2026-12-11

Status snapshot: G2a6 V57 / G2b partial log (04:40), HEAD c444b3e76,
dirty worktree. This is an implementation handoff, not another normative
owner or gate status. Use live implementation/README.md and logs for
subsequent changes. Do not revert concurrent work.

## Already established focused evidence

- G2a4: StaticConstant tag 45, dependency-only profile, stable owner/value
  fingerprint, source-denied constant-owner probe. No reusable query root.
- G2a5: exact ordinary callable demand, shadowing and alias behavior,
  selective replay, warm/cold parity. Subsequent unit-target recovery
  reports 20 passing focused tests.
- G2a6: local bidirectional value-domain execution frontier, checked
  callable application owner tables, V57 portable local application
  execution and five malformed-row rejects. Earlier combined 120 tests;
  latest combined 196 includes 65 inference tests. Do not add overlapping
  runs. Cross-package and source-denied early application acquisition are
  not qualified.
- G2b: proper open solver shape, independent typed tails, canonical/scoped
  conversion and subtype inference. Do not reimplement InferenceTupleShape.

## Remaining integration order

These work packages may proceed independently where their checked interfaces
are stable. No new numbering beyond the recorded G2 slices is assigned.

| Work | Source seam inspected | Required exit |
| --- | --- | --- |
| G2a6 external authority | static_constant_demand.rs; session.rs; static_callable.rs StaticExecutionOwner; artifact/export.rs and import.rs application rows | authenticated external owner/target acquisition, exact edges and fingerprints, source-denied early execution, cycle/diagnostic parity; no source fallback |
| G2a6 general execution | existing callable/definition operational machine | required kinded/assumed/family applications and static-owner scheduling; ordinary runtime lowering where applicable; no invented ready products |
| G2a7 checked construction | checker/expression.rs TupleConstructionLane and synthesize_tuple_literal | owner-qualified source-ordered contribution evidence, computed key sites, typed payload, lane/extent/expansion admission, reservation schedule; publish atomically |
| G2a7 portable consumers | spec 27 plus existing semantic analysis/export/import, semantic_lowering, static_eval/machine.rs | durable relocated checked plan, hostile-row rejection, static/runtime consumers preserve effects and failure ordering |
| G2b kinded bridge | checker/inference.rs inference_tuple_lanes; types/store.rs tuple_from_packs and concat | preserve open fixed prefix and both independent tails through proper/kinded conversion; symbolic concatenation, correlated complete binder and rest adapters |
| G3 calculus | spec 25 and impl-spec/03 | shared production lookup/presence/slot and slice typing, Map/At semantics and independent differential tests |

## Concrete current source boundaries

- inference.rs:4683 returns None from inference_tuple_lanes for any
  nonclosed shape. Keep that fail-closed guard until an equivalent open
  lane representation is implemented and validated. Do not simply remove it.
- types/store.rs:3084 tuple_from_packs concretizes two closed internal lane
  arrays, otherwise retains TupleFromPacks. Extend existing kinded
  normalization, not a parallel proper Pack representation. Preserve
  correlation of complete binder lanes, scope, label identity, declared
  tail state, substitution, occurs checks and portable closure.
- checker/expression.rs:4373 retains prefix_count independently of payload
  readiness. G2a7 must consume the checked contribution facts, including
  computed exact labels' actual key sites, rather than rederive from
  inferred TypeId or flatten AST entries. Use the existing sparse owner
  analysis products and validate the exact mapped initializer.
- static_eval/machine.rs:3781–3785 admits positional Tuple entries and
  rejects labeled/expanded entries; TupleNext at 4800 is positional.
  Extend the existing evaluator with checked plan consumption, not an
  independent AST evaluator. Reserve/check computed labels before payload
  and preserve effects on all failure paths. Static value/backing/residual
  portability under 19/20/28 remains a required downstream contract.

## Qualification boundary

Keep G1 full release and G2 full acceptance open. Reuse the independent
reference corpus and focused production tests; add source-denied package
chains for external applications, source-ordered construction effect
probes, and open generic binder/rest round trips. Validate actual current
compiler/Universe provenance. No expectation runner implementation claimed.

Canonical expectation syntax now belongs to the separate TelosDoc
Expectations draft (dotted namespaces). The 40 Stable Tuples source fixtures
remain historical migration inputs; do not silently implement a second
permanent parser. Preserve original phase/reason and observation subjects.
Physical witnesses P01–P13 and source-denied qualification are independent.

This handoff is source inspection and log reconciliation only. No compiler
build, production test execution, code change, Universe replacement, staging,
commit or push performed in this consolidation.
