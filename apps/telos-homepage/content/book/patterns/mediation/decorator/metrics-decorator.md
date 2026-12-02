# Metrics Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Collect performance observations without changing the operation's domain result.

## Design

Timing and LeanTiming interceptors use a Clock and TimingSink. Measure at the declared boundary and decide which dimensions to retain; use a bounded aggregation policy.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/aspects_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("timing feeds per-selector latency statistics") || {
  let clock = ManualClock(0)
  let counter = Counter(clock: clock, cost: Duration.milliseconds(5))
  let histogram = Histogram()
  let svc = Weave.of(counter).with(Timing(histogram, clock: clock)).build
  svc.double(1)
  svc.double(2)
  svc.double(3)
  svc.add(1, 1)
  let stats = histogram.stats(for: Selector.parse("double(_)").unwrap).unwrap
  Test.expectEqual(stats.count, 3, "three timed calls")
  Test.expectEqual(stats.meanNanoseconds, 5000000, "each call cost five milliseconds")
  Test.expectEqual(stats.minNanoseconds, stats.maxNanoseconds, "deterministic clock gives equal extremes")
  Test.expectEqual(histogram.count, 4, "four observations in all")
  Test.expectEqual(histogram.selectors.size, 2, "two selectors")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): ManualClock and Histogram: three double calls at 5ms, four observations, two selectors.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: One activation contributes one timing observation; the caller still receives the admitted result.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Measurement overhead, clock behavior, cardinality and exception-path treatment are separate concerns.

## Alternatives and trade-offs

Use sampling or lean timing for hot paths; use tracing for causal relationships.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/timing.telos) — locate `data Timing<Sink>`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
