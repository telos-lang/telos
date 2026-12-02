# Unbound Operation Template

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Reuse a typed selector family across multiple compatible receivers.

## Design

Acquire the unbound selector family on the owner and bind it to a receiver before activation. The pricing fixture demonstrates &PricingEngine#route(_, channel) followed by bind.

### Universe callable class relationships

![Universe callable class relationships](diagrams/universe-callable-class-relations.diagram.svg)

Selected nominal superclass declarations in the current Universe sources. UnboundFamily and Method are Object subclasses, whereas Family, BoundMethod and Proceed inherit Function. Ranks organize the drawing; only the labeled edges assert immediate superclass relations.

### Live family and receiver binding contracts

![Live family and receiver binding contracts](diagrams/universe-family-contract.diagram.svg)

The actual Universe family declarations distinguish live bound acquisition, unbound acquisition and the structural selector-domain specification. This is selected source anatomy, not a claim of complete runtime support.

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

Expected assertions (not observed): Acquire &DiscountPolicy#apply(_) and bind a receiver; result 7000.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Direct, bound and rebound invocations on equivalent receiver state agree; an inadmissible receiver or selector must be rejected.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

An unbound family describes a receiver-relative operation set, not a free callable with an implicit arbitrary receiver.

## Alternatives and trade-offs

Use a bound family when the receiver is already fixed, or an exact Method for invariant implementation identity.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Full repository source](../../../../../../../examples/ecom/src/dispatch_pricing.telos) — locate `let unbound =`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
