# ECOM-007 — Constrained exact GADT variant methods previously produced dNU

- Priority: P1
- Status: Previously observed; retest required
- Owner area: Compiler / runtime dispatch
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The earlier nine-module ecom baseline compiled and ran 16 tests successfully, with 9 failures reported as runtime method lookup failures on constrained OrderField variants (eq, gt, ascending, isSome). This is historical evidence from the package README, not a fresh reproduction at 9c848a004. The current branch includes later conditional Family and evidence work, including 9c848a004 and 911234a97; no conclusion about current failure status.
Evidence: `examples/ecom/README.md` verification boundary; `src/query.telos` constrainedFieldMethodDispatch; `telos-core/tests/core/language/inherent_impl.rs` contains later conditional Family regression tests.
Affected: query, report_packs, workflows and dependent integration tests.

## Minimal probe or reproduction target

```text
let field: OrderField<Money> = Total
let predicate = field.gt(Money(100))
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Reproduce direct sends first, then bound activation with the same conditional evidence; preserve the exact applied GADT/variant type, conformance environment and route through semantic analysis, lowering and VM execution. Run original focused query tests on the new matched toolchain and record exact error or closure evidence. Avoid replacing intended methods with module helpers.
