# Memoizing Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Reuse a previously computed result when the complete admitted input and freshness policy allow it.

## Design

Memoize uses MemoKey, selector matching, epochs and expiration. Cache only eligible operations and retain typed recovery of the selected result.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/aspects_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("memoization caches by arguments and evicts by recency") || {
  let clock = ManualClock(0)
  let pure = Pure()
  let memo = Memoize.everything(capacity: 2, clock: clock)
  let svc = Weave.of(pure).with(memo).build
  Test.expectEqual(svc.square(3), 9, "first call")
  Test.expectEqual(svc.square(3), 9, "second call")
  Test.expectEqual(pure.evaluations, 1, "second call is a hit")
  Test.expectEqual(memo.store.hits, 1, "one hit")
  svc.square(4)
  svc.square(5)
  Test.expectEqual(memo.store.size, 2, "capacity bounds retained entries")
  svc.square(3)
  Test.expectEqual(pure.evaluations, 4, "3 was evicted and recomputed")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Memoize capacity two; repeated square(3) hits, eviction triggers recomputation.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Equivalent admitted inputs hit the same fresh entry; invalidation or expiry forces a new activation.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A cache key must represent every result-relevant input, including authorization scope where needed. Mutable results and effectful operations are unsafe to memoize by default.

## Alternatives and trade-offs

Use explicit domain caching when invalidation or identity depends on domain-specific state.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/memoize.telos) — locate `data MemoKey`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
