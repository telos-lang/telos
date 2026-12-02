# Direct–Family Parity

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Demonstrate that acquisition and activation preserve the semantics of ordinary dispatch.

## Design

Use equivalent receiver state, selector and argument pack across direct, bound and unbound/rebound paths. The ecom pricing parity test exercises the intersection route and distinct runtime variants.

![Same contract, multiple execution routes](diagrams/verification-behavioral-parity-overview.diagram.svg)

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../examples/ecom/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../examples/ecom/src/historical_pricing.telos)
- [Package implementation modules](../../../../../../../examples/ecom/src)
- [testkit dependency](../../../../../../../packages/testkit)
- [measure dependency](../../../../../../../packages/measure)
- [hypothesis dependency](../../../../../../../packages/hypothesis)

```telos
@test
fn exactLiveUnboundAndFrozenPricingAgreeInOneWorld() -> Unit {
  let policy = DiscountPolicy(1250, Money(0))
  let direct = policy.apply(Money(8000))
  let live = &policy.apply(_)
  let unbound = &DiscountPolicy#apply(_)
  let frozen = DiscountPolicy.frozenFamily(#apply(_))
  let historical = capturePrice(Money(8000), policy: policy)
  expectEqual(direct.minorUnits, 7000)
  expectEqual(live(Money(8000)).minorUnits, direct.minorUnits)
  expectEqual(unbound.bind(policy)(Money(8000)).minorUnits, direct.minorUnits)
  expectEqual(frozen.bind(policy)(Money(8000)).minorUnits, direct.minorUnits)
  expectEqual(historical.replay.minorUnits, direct.minorUnits)
  // Exact implementation acquisition is separate from an unbound Family.
  match frozen.methodFor<Pack<Money>, #apply(_)>(#apply(_)) {
    Ok(method) => {
      match Message<Selector, Pack<Money>, Money>(for: #apply(_), with: Pack(Money(8000))) {
        Ok(message) => expectEqual(method.invoke(message, on: policy).minorUnits, direct.minorUnits)
        Error(_) => expect(false)
      }
    }
    Error(_) => expect(false)
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): Each callable acquisition and exact invocation returns 7000 in one world.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Physical online resolves to physical-online; digital online resolves to online, and digital store resolves to general.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Equal outputs on one fixture do not establish parity for effects, failures, live receiver changes or every route.

## Alternatives and trade-offs

Expand the matrix to exact Method and frozen families only when their different semantics are part of the test.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Full repository source](../../../../../../../examples/ecom/src/dispatch_pricing.telos) — locate `fn callableRoutesAgreeWithDirectMultiDispatch`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
