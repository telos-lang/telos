# Contract Boundary

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Distinguish expected failure from invalid contracts or external representations.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![External failure translation](diagrams/errors-contract-boundary-overview.diagram.svg)

Translate only the failures admitted by the boundary contract.

## Representative design

Convert untrusted representation into an admissible domain value exactly once at a boundary.

Use a parser or structural check, then a validated factory. On failure retain an explicit domain outcome; never construct private evidence with unchecked external values.

## Guarantees and trade-offs

A type test proves membership in a testable type, not business validation. Keep malformed input and policy denial distinct if needed. Use Option for indistinguishable absence, Result for meaningful failure reasons.

## Representative walkthrough

Read [External Input Refinement](external-input-refinement.md) for the source-oriented design and expected demonstration. Positive input yields a validated amount; zero or negative input yields a rejected outcome without entering the core. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/transformers_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("catching turns raised errors into results on a new surface") || {
  let svc = Weave.of(Accounts()).transforming<Attempted>(Catching()).build
  match svc.deposit("a", amount: 5) {
    Result::Ok(balance) => Test.expectEqual(balance, 5, "success is Ok")
    Result::Error(error) => Test.expect(false, "deposit must not fail: \(error.message)")
  }
  match svc.withdraw("a", amount: 50) {
    Result::Ok(_) => Test.expect(false, "overdraft must fail")
    Result::Error(error) => Test.expectContains(error.message, "below 50", "failure is data")
  }
}
```

Expected assertions (not observed): Catching normalizes raised errors: deposit Ok(5), overdraft Error.

See [Checked Result Boundary](checked-result-boundary.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Contract Violation | Document preconditions and appropriate violation behavior | [contract-violation.md](contract-violation.md) |
| External Input Refinement | Parse/check before constructing domain evidence | [external-input-refinement.md](external-input-refinement.md) |
| Checked Result Boundary | Validate result at dynamic or interoperability boundary | [checked-result-boundary.md](checked-result-boundary.md) |

## Source and verification notes

- Source seed: [packages/telos-parser/src/diagnostic.telos](../../../../../../../packages/telos-parser/src/diagnostic.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/diagnostic/README.md](../../../../../../../docs/spec/lang/diagnostic/README.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: E02, E03.
