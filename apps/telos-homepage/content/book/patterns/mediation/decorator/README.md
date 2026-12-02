# Decorator

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Wrap behavior to observe or enforce additional semantics while preserving the promised contract.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Family organization at a glance

![Decorator recipes grouped into mechanisms, observation, policy and operational behavior](diagrams/recipe-organization.diagram.svg)

These four editorial groups cover the fifteen planned recipes. They are not disjoint implementation categories; for example, logging may use either a semantic wrapper or typed interception.

## Representative design

Intercept an operation generically without replacing its selected result type with Any.

Implement Intercept<S> over Site and Arm constrained by CallSite<S> and Intercepted<S>. Invocation exposes the admitted operation and proceed; return Arm::Result. Retry is one concrete source example of this generic contract.

## Guarantees and trade-offs

A well-typed interceptor is not necessarily transparent: it may change effect count, timing or failures. Repeated proceed reselects the target. Prefer a semantic wrapper for a small domain API; use generic interception when selector-independent behavior is necessary.

## Representative walkthrough

Read [Typed Interceptor Decorator](typed-interceptor-decorator.md) for the source-oriented design and expected demonstration. The interceptor can observe or repeat an admitted send and must return the selected arm's result or fail through an admitted boundary. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/interception_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("proceed is repeatable and each call is a fresh send") || {
  let clock = ManualClock(0)
  let counter = Counter(clock: clock, cost: Duration.milliseconds(1))
  let svc = Weave.of(counter).with(Twice()).build
  Test.expectEqual(svc.double(21), 42, "answer of the second delivery")
  Test.expectEqual(counter.runs, 2, "target ran twice for one call (INT-PROCEED-REPEATABLE)")
}
```

Expected assertions (not observed): Twice implements Intercept<S> and returns Arm::Result. double(21) returns 42, target runs twice.

See [Typed Interceptor Decorator](typed-interceptor-decorator.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Semantic Decorator | Guarded payment capture; preserve domain failure contract | [semantic-decorator.md](semantic-decorator.md) |
| Associated-Type-Preserving Decorator | Measured decoder projects Input, Output, Failure | [associated-type-preserving-decorator.md](associated-type-preserving-decorator.md) |
| Typed Interceptor Decorator | Generic Proxy with Site/Arm and proceed | [typed-interceptor-decorator.md](typed-interceptor-decorator.md) |
| Logging Decorator | Log selector and admitted context; handle exceptional exit | [logging-decorator.md](logging-decorator.md) |
| Tracing Decorator | Nested spans and outcome; do not leak private data | [tracing-decorator.md](tracing-decorator.md) |
| Metrics Decorator | Count and time invocations; preserve results | [metrics-decorator.md](metrics-decorator.md) |
| Auditing Decorator | Record business action, actor and outcome with explicit retention policy | [auditing-decorator.md](auditing-decorator.md) |
| Contract Decorator | Pre/postconditions and defined failure contract | [contract-decorator.md](contract-decorator.md) |
| Authorization Decorator | Policy gate; distinguish denial from arbitrary result substitution | [authorization-decorator.md](authorization-decorator.md) |
| Memoizing Decorator | Reified generic cache key; purity/freshness and hash laws | [memoizing-decorator.md](memoizing-decorator.md) |
| Retry Decorator | Retry only admitted failures and safe/idempotent effects | [retry-decorator.md](retry-decorator.md) |
| Timeout Decorator | Explicit timeout contract; do not imply cancellation | [timeout-decorator.md](timeout-decorator.md) |
| Transaction Decorator | Unit of work; commit/rollback and nested boundaries | [transaction-decorator.md](transaction-decorator.md) |
| Single-Flight Decorator | Coalesce concurrent equivalent requests; explicit cancellation semantics | [single-flight-decorator.md](single-flight-decorator.md) |
| Argument-Normalizing Decorator | Rewrite arguments only within certified selected contract | [argument-normalizing-decorator.md](argument-normalizing-decorator.md) |

## Source and verification notes

- Source seed: [packages/weave/src/intercept](../../../../../../../packages/weave/src/intercept). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/interception.md](../../../../../../../docs/spec/lang/dispatch/interception.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/typed-pipelines.md](../../capabilities/typed-pipelines.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: P03, P04, CAP07, CAP24.
