# ECOM-013 — Multi-module static production profile and consumer materialization

- Priority: P1
- Status: Investigation candidate
- Owner area: Compiler / static evaluation and artifact
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The full production chain constructs custom measure kinds and dimensions, computes quantity/energy/cost/volume/duration, executes throwing const validation, exports results, and imports them into manufacturing. No ecom evaluation has been run. Existing measure static proof/artifact tests and static bound Family tests do not establish this aggregate workload.
Evidence: `src/production_measure.telos::verifyStandardProfile`, `src/manufacturing.telos::precomputedPackagingFeedsOperationalBom`, `src/packaging_units.telos`, `src/fiscal.telos::staticTaxGetter`; `telos-semantic/tests/semantic/integration/static_callable_execution.rs` includes static getter and generic Family cases.
Depends on ECOM-001/002, ECOM-011/012 investigation results.

## Minimal probe or reproduction target

```text
const standardOutput = standardProduction.output
const standardProfileVerified = verifyStandardProfile()
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Require Reduced results, not symbolic/unknown/blocked/dynamic, for each constant: 288 items, 36000 kJ, 59500 minor units, 24 L, 140 seconds and true validation. Inspect first causal terminal and budget metrics separately. Require source-free artifact reimport, exact type/identity, runtime recomputation and BOM result 576. A false expected constant must cause a static failure, not deferred runtime validation.
