# Exact Method

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Inspect or retain one specific implementation rather than a family that selects an arm at activation.

## Design

Acquire an exact Method under the authority and invariance rules for implementation identity. Keep the declaring owner and exact argument/result contract explicit; do not infer exactness from a selector-shaped family reference.

### Exact Method selection and checked invocation

![Exact Method selection and checked invocation](diagrams/exact-method-call.diagram.svg)

Illustrative selection from a frozen family, followed by checked message construction and invocation. An exact Method is distinct from a live family dispatch.

### Family and Method acquisition contracts

![Family and Method acquisition contracts](diagrams/callable-acquisition-anatomy.diagram.svg)

The four acquisition forms illustrate receiver binding and live versus frozen selection. Exact Method invocation takes a checked message and an explicit receiver. The cards annotate source usages rather than claiming these are literal Universe declarations.

### Universe callable class relationships

![Universe callable class relationships](diagrams/universe-callable-class-relations.diagram.svg)

Selected nominal superclass declarations in the current Universe sources. UnboundFamily and Method are Object subclasses, whereas Family, BoundMethod and Proceed inherit Function. Ranks organize the drawing; only the labeled edges assert immediate superclass relations.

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

Expected assertions (not observed): methodFor selects a Method; checked Message invokes it; result 7000.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A certified exact acquisition identifies the intended implementation. A different implementation with a compatible surface is not interchangeable by identity.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Exact Method is not a general strategy handle. Prefer a family for ordinary polymorphic sends.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Repository reference](../../../../../../../docs/spec/lang/callables/references.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
