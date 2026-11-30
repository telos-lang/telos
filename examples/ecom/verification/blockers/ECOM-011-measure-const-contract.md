# ECOM-011 — Audit transitive const eligibility of measure arithmetic

- Priority: P1
- Status: Investigation candidate
- Owner area: measure / static evaluator
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The exact Rational unary minus and comparison methods are currently ordinary (not explicitly const), but const Rational subtraction calls unary minus; QuantityScalar.negateScalar calls it, and const UnitExpr.define/scaled use Rational <=. LinearUnit power is also ordinary while SI unit definitions use it in const initializers. This is an eligibility boundary to investigate, not proof of rejection: same-project body inference or selected static execution may already establish the needed eligibility. Existing static-algebra and source-free artifact tests demonstrate intended coverage, not fresh results.
Evidence: `packages/measure/src/exact/rational.telos`, `algebra/scalar.telos`, `unit/expression.telos`, `unit/linear.telos`, `standard/si/geometry.telos`; `telos-core/tests/core/modules/static_callable_artifact.rs::measure_static_algebra_reduces_from_source_denied_provider_artifact`.
Affected: literal_resolution.negativeMass, cold_chain.referenceDifference, packaging units, all derived SI units and production constants. ECOM-001/002 may mask these paths.

## Minimal probe or reproduction target

```text
from measure.standard.si.base import kg
const negative = -kg(2)
const expected = negative.in(kg)
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Run ordinary-call controls before suffix forms; inspect actual static eligibility/proof and execution terminals for concrete callees, especially foreign package artifacts. Require exact -2/1 and unchanged runtime behavior. If eligibility is rejected, determine whether missing const annotations are a library defect or whether evidence propagation is the compiler defect; avoid declaring all ordinary trait routes const.
