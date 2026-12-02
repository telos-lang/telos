# Retry Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Retry a failed operation only under an explicit failure and effect policy.

## Design

RetryPolicy owns total attempts, backoff, retryable predicate and selector coverage. Retry invokes proceed again and pauses between attempts; a RecordingSleeper can observe the schedule without real waiting.

### Repeated proceed calls

![Repeated proceed calls](diagrams/retry-attempts.diagram.svg)

Illustrative retry policy with one failed attempt and one successful attempt. Each proceed is a fresh invocation; safe retry requires an appropriate operation contract.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/aspects_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("retry delivers again until success and records backoff") || {
  let flaky = Flaky(failures: 2)
  let sleeper = RecordingSleeper()
  let policy = RetryPolicy(
    maxAttempts: 3,
    backoff: Backoff::Exponential(Duration.milliseconds(10), 2, Duration.milliseconds(30)),
    retryable: |error| { true },
    pattern: Option<SelectorPattern>::None
  )
  let retry = Retry(policy, sleeper: sleeper)
  let svc = Weave.of(flaky).with(retry).build
  Test.expectEqual(svc.fetch(10), 13, "third attempt succeeds")
  Test.expectEqual(flaky.calls, 3, "three deliveries")
  Test.expectEqual(retry.retries, 2, "two retries")
  Test.expectEqual(sleeper.pauses.at(0), Duration.milliseconds(10), "first pause")
  Test.expectEqual(sleeper.pauses.at(1), Duration.milliseconds(20), "second pause")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): fetch(10) succeeds at 13 on attempt three; pauses 10ms and 20ms.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: With a two-attempt policy, a retryable first error and successful second attempt yield the second result; non-retryable failure propagates.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Repeated proceed is a new ordinary send and may select a different arm. Idempotence, deduplication and total deadline must be established separately.

## Alternatives and trade-offs

Use failover for alternative providers; use no retry for non-idempotent operations without an idempotency contract.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/retry.telos) — locate `data RetryPolicy`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
