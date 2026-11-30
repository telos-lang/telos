# ECOM-012 — Generic reflected operator evidence and value-indexed result publication

- Priority: P1
- Status: Investigation candidate
- Owner area: Compiler / static execution
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The ecom workload combines reflected multiplication, generic Mul/RMul associated Output, a static Currency argument and a foreign-package Quantity. Existing bound Family and measure static algebra regressions are present, but this composition has not been run. StaticEvalError includes MissingConformanceEvidence and CallableBlocked; these are possible terminals, not observed diagnostics.
Evidence: `src/commercial_units.telos` tariffProduct, reflectedTariffProduct, referenceGenericDirect/Reflected; `telos-semantic/src/static_eval/error.rs`; `docs/spec/lang/dispatch/bilateral-operators.md`, `docs/spec/lang/traits/operators.md`.
Depends on ECOM-001/002 for literal paths; ordinary-call controls can isolate evidence independently.

## Minimal probe or reproduction target

```text
const direct = tariffProduct(usdPerKg(10), kg(50))
const reflected = reflectedTariffProduct(kg(50), usdPerKg(10))
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Both must publish ExactCharge<Currency::USD> with Rational(50000,1), and materialize that exact type at runtime. Compare concrete direct, concrete reflected, generic direct and explicit reflected sends in source and artifact-backed modes. Inspect selected orientation, associated Output, conformance evidence and static specialization. Only promote to confirmed after a causal failure is found.
