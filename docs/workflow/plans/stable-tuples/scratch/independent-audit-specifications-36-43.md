# Independent audit — Stable Tuples specifications 36–43

Date: 2026-12-11. HEAD c444b3e7670cf6b76e9f4fe9971f90b818411355, live dirty worktree.
Scope: read all eight specs, compare earlier owner rules, inspect compiler/VM seams,
rerun reference/corpus checks and independently enumerate finite visible transforms.
No production code, normative spec, accepted decision, Universe or test changes.

## Verdict

Coherent overall architecture; retain existing ProductPlanner integration and
semantic/physical authority separation. Not ready for unconditional ratification.
Several source-confirmed baseline problems and specification completeness gaps
must be resolved before broader optimization and G8 certification.

## Reproduced checks

- 44/44 specification and 40/40 fixture hashes matched the 40–43 snapshot.
- Python reference: 13,659 top-level cases passed; G1 corpus --check passed
  (41 shapes, 161 concrete values, 325 relation and 1,278 membership cases).
- Independent finite coordinate check: p,l in 0..8, all normalized intervals,
  compare root selection and second interval to direct sequence slicing:
  4,185 first intervals and 71,181 nested interval compositions passed.
  This verifies the normalized mapping, not runtime Range normalization or the VM.
- git diff --check for plan passed.
- No Rust build/test execution or benchmark. Source findings are not runtime
  reproduction; arithmetic offset counterexample is derived from inspected code.

## Findings and proposed disposition

| ID | Severity | Specs | Finding / required correction |
| --- | --- | --- | --- |
| O-A01 | High | 36/38 | product_opt.rs:68–95, 287–354, 1132+, 1396+ use accumulated child offsets and add parent again. Nested 3-leaf shape (a,(b,c)): c stored 2, parent edge 1 -> 3, beyond planned slots. Ratify child-local convention or equivalent, validate every nested path and span before emission. |
| O-A02 | High | 36/38 | product_opt.rs:557–568, 710, 747–760 and expr.rs:1900–1918, 1939–1951. Ephemeral path admitted without scalar/subshape validation; unwrap_or(0) for non-scalar/missing path; disabled mode only gates binding decisions; active path counter ignores actual path and emitter errors at materialized leaf boundary. Classify Scalar, VirtualSubshape, MaterializedLeaf+remaining checked path, Unsupported. Validate all uses before committing; preserve ordinary suffix access including represented reads. |
| O-A03 | High | 36/38 | VirtualValueId described as compiler-local dynamic instance. Separate static value definition/version identity from actual activation/iteration instance; cache validity not established by compile-time identity. Alias support optional until storage lifetime/dataflow qualified. |
| O-A04 | High | 36/38/39 | Current anonymous Tuple lowering spec has positional_len/labels but no source_to_logical map; semantic_lowering.rs:8310+, 8436+ only admits static labels/no expansion. Do not claim current computed keys skipped; admission currently excludes them. Require explicit ordered contribution mapping, include key reservation/effect event and reject invalid path before any emission. |
| O-A05 | High | 37/38 | General rewrite law needs explicit evaluation barrier schedule: t[r1()][r2()] must complete first range validation/error and preserve snapshot before evaluating r2; preserve acquisition failure, selected callable and runtime guards/interception. Do not reorder equality component effects or cache hash without stable child hash proof (19). |
| O-A06 | High | 38/39 | 39 publication wording requires exact recipe materialization before publication even though 14/24 allow derived/deferred visible type and dynamic finish_tuple registers None. Separate verified type authority from eager reification; when failure observable preserve original failure boundary or decline sinking. Document construction input order vs storage layout and actual generic environment. |
| O-A07 | High | 39 | take_parts drains three Vecs and clears index but does not itself enforce pending-state or single consumption; dispatch checks has_pending. Completed token must be consuming, validated, rooted, destination-specific (assembly completion != invocation admission). Verify all paths incl zip truncation, reuse, selector/arity and GC/reentry; do not claim existing GC bug without reproducing safepoint path. |
| Q-A08 | Medium | 40 | Typed static identity not fully expressible by untyped value patterns (e.g. None); define pattern vs typed identity comparisons separately; use independent expected type/host oracle for exact identity. Define initializer-root lookup site mapping and missing/multiple checked facts; nonvacuous executed-site counts, observation instrumentation can change effects/escape, compare ordinary control. |
| Q-A09 | High | 41 | Mutating label order may create a different valid shape, not malformed wire. Distinguish structural invalidity, stale/forged authenticated fact, and valid changed product; recompute checksums for deeper tests and bind to original authority. Source denial prohibits reanalysis from source attachments, not legitimate span/provenance metadata. Incremental acceptance must require actual required reuse vs conservative valid recomputation. |
| Q-A10 | High | 42/43 | Conditional 'qualified path' can be vacuous if all candidates reject. Create mandatory scenario ledger with concrete eligibility witnesses, selected path, expected counters/units, permitted fallback and negative control. Explicitly include 14 compact root/no added range fields, 15 labelAt/index O(1) and no temporary Vec hot path, 18 dynamic invocation no intermediate immutable Tuple, 19 static backing/identity and 23 observed-element scaling. Budget before samples, separate setup/observations, required vs optional optimization. |
| Q-A11 | Medium | 43 | Existing principal TDR list omits 0084/0085/0087/0088/0096/0101; these contain pack-domain Map/Positionals, lazy reified type sequence and classifier rules. Review their exact clauses and supersession edges; no automatic retirement. Include registry validator and canonical docs path reconciliation. |
| Q-A12 | Medium | 40–43 | Define machine-readable acceptance evidence schema/manifest and immutable build snapshot linkage; 43 currently says logical record only. Pass vs Blocked must identify prerequisite and owner, no skipped/ignored success. Keep G0–G8 and existing 43 invariants; do not duplicate semantic rules. |

## Confirmed source facts and limits

- product_opt.rs: MAX_VIRTUAL_PRODUCT_LEAVES=8 and depth>4 cutoff; current tests
  nested mixed product returns constant 200, not proof of nested projection.
  Nested Data test uses already-materialized p1/p2 leaves; must inspect
  actual optimized path rather than assume direct recursively nested coverage.
- project_slot_repr_type in semantic_lowering.rs:9508 maps Float/Bool/Symbol
  to specialized layout; Int remains Value. 39's Int64 representability warning
  is correct, not evidence of an existing Int64 selection defect.
- product/mod.rs:210–251 dynamic finish_tuple duplicate-checks, splits labels,
  appends values, encodes ProductStorage, registers descriptor with None.
  :397–430 static constructor instantiates type recipe. storage.rs word encoding
  and two-word inline model confirmed. dispatch.rs:6337+ drains then zips.
- 15 normalized lane formulas are correct; 37 should reference formula owner
  instead of leave arbitrary empty interval choices implicit. Zero total
  visible count yields Unit; hidden labels remain inaccessible.
- 22 requires committed metadata and failure timing preservation; 23
  reification bounds remain applicable. No claim that metadata acquisition,
  BigInt arithmetic or exact type construction is universally O(1).

## Current implementation blockers

Live implementation/README still G2a3, G1 focused-tested, full G1 release
qualification open. Earlier bootstrap repaired. Imported demand acquisition
does not close portable StaticConstant dependency closure; ignored test
stable_tuple_static_key_demand_reuses_source_denied_constant_owner remains
nonpassing. Ordinary nonliteral key demand, durable contributions, G2b,
expectation runner, broader artifact/optimizer qualification open. Preserve
current implementation work and logs.

## Next step

Targeted semantic/architecture reconciliation of 36–43 and owner crossrefs
(12/14–19/22/23/24/27/30/31/00/impl-spec/08), plus executable baseline
regression probes under the appropriate implementation milestone. Keep
this audit as evidence, not ratification or gate closure.
