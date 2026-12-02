# Decorator Stack

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Compose mediation layers while making order and effects explicit.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Nested interceptor order](diagrams/mediation-decorator-stack-overview.diagram.svg)

Calls enter the outermost layer first and returns unwind in reverse order.

### Interceptor entry and return order

![Interceptor entry and return order](diagrams/interceptor-round-trip.diagram.svg)

Illustrative nested call with one proceed per layer. Entry travels from outer to inner; successful return unwinds the stack in reverse. Policies may alter this behavior.

## Representative design

Compose retry and other resilience controls with a deliberate nesting order.

Weaver builds a surface through layers. Write the activation order explicitly: an outer deadline covers the complete inner retry sequence only if deadline/cancellation semantics support it. An inner per-attempt timeout differs from an overall timeout.

## Guarantees and trade-offs

The existing Weaver API is a source anchor, not evidence of a production timeout or cancellation implementation. Changing stack order changes observable behavior. Use a single wrapper when policies share state and ordering cannot safely be factored.

## Representative walkthrough

Read [Resilience Stack](resilience-stack.md) for the source-oriented design and expected demonstration. A first retryable error and second success follow the chosen attempt policy; observe effect counts and elapsed budget at each layer. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/interception_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("the last layer added runs first") || {
  let trail = List<String>()
  let svc = Weave.of(Accounts())
    .with(Tag("a", trail))
    .with(Tag("b", trail))
    .with(Tag("c", trail))
    .build
  svc.open("x", balance: 1)
  Test.expectEqual(trail.join(" "), "c> b> a> <a <b <c", "stacking order")
}
```

Expected assertions (not observed): Tags compose inside-out: c> b> a> <a <b <c. This checks order, not a production logging policy.

See [Observable Command Stack](observable-command-stack.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Resilience Stack | Retry, timeout and fallback order; typed failure semantics | [resilience-stack.md](resilience-stack.md) |
| Secure Audited Stack | Authorization before sensitive work; audit outcome and confinement | [secure-audited-stack.md](secure-audited-stack.md) |
| Cache–Authorization Order | Prevent cached results bypassing policy | [cache-authorization-order.md](cache-authorization-order.md) |
| Observable Command Stack | Tracing, replay evidence and command interpreter | [observable-command-stack.md](observable-command-stack.md) |

## Source and verification notes

- Source seed: [packages/weave/src/intercept](../../../../../../../packages/weave/src/intercept). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/proxies.md](../../../../../../../docs/spec/lang/dispatch/proxies.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: P05.
