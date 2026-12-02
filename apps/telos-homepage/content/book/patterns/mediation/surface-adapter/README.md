# Surface Adapter

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Transform a typed surface through a uniform argument/result relationship.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Uniform result transformation](diagrams/mediation-surface-adapter-overview.diagram.svg)

Catching changes the result contract while preserving selector shape and existing Option nesting.

## Representative design

Transform each selected result through one type-level mapping rather than erase the result to a common dynamic type.

The TransformSend examples include Catching, Timed, Postponing and Quieting. Each maps the selected result under a corresponding result constructor; maintain selector and argument coherence.

## Guarantees and trade-offs

A result mapping changes the surface and may change evaluation/failure timing. It is not an ordinary transparent interceptor. Use Intercept when the original result type must remain unchanged.

## Representative walkthrough

Read [Uniform Result Map](uniform-result-map.md) for the source-oriented design and expected demonstration. A transformed operation exposes the mapped result contract, not the original result type with an unchecked wrapper. This is not an execution receipt.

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

Expected assertions (not observed): Attempted preserves successful value type: deposit Ok(5), overdraft Error.

See [Uniform Result Map](uniform-result-map.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Uniform Argument Map | Encoded arguments; preserve labels and route coherence | [uniform-argument-map.md](uniform-argument-map.md) |
| Uniform Result Map | Authorization-aware result representation | [uniform-result-map.md](uniform-result-map.md) |
| Bidirectional Codec Adapter | Encode/decode concrete values across remote boundary | [bidirectional-codec-adapter.md](bidirectional-codec-adapter.md) |
| Virtual Proxy | Lazy realization under preserved or transformed contract | [virtual-proxy.md](virtual-proxy.md) |
| Transformation Coherence | Reject map that collapses distinguishable routes | [transformation-coherence.md](transformation-coherence.md) |

## Source and verification notes

- Source seed: [docs/spec/lang/dispatch/transformers.md](../../../../../../../docs/spec/lang/dispatch/transformers.md). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/transformers.md](../../../../../../../docs/spec/lang/dispatch/transformers.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: P07, CAP25.
