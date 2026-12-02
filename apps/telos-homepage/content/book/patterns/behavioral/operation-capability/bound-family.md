# Bound Family

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Acquire an operation while retaining its live receiver and typed selector contract.

## Design

Use a selector-shaped family acquisition, not an erased function pointer. The pricing parity fixture acquires &engine.route(_, channel), invokes it with the same labeled arguments, then compares ordinary dispatch.

![Callable acquisition modes](diagrams/behavioral-operation-capability-overview.diagram.svg)

### Bound family acquisition and invocation

![Bound family acquisition and invocation](diagrams/family-acquisition-call.diagram.svg)

Conceptual live-family acquisition and later invocation. The selected route can depend on admitted arguments at invocation, rather than being frozen at acquisition.

### Family and Method acquisition contracts

![Family and Method acquisition contracts](diagrams/callable-acquisition-anatomy.diagram.svg)

The four acquisition forms illustrate receiver binding and live versus frozen selection. Exact Method invocation takes a checked message and an explicit receiver. The cards annotate source usages rather than claiming these are literal Universe declarations.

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

Expected assertions (not observed): Live bound family returns 7000, as do direct, rebound, frozen and exact calls in one world.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A physical/online request produces physical-online in the direct and bound paths; changing admitted arguments selects the appropriate route.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Do not infer that bound means frozen, exact Method, or captured argument. Acquisition and invocation are separate operations.

## Alternatives and trade-offs

Use a closure to capture concrete arguments; use an exact Method only when a specific implementation identity is required.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Full repository source](../../../../../../../examples/ecom/src/dispatch_pricing.telos) — locate `fn callableRoutesAgreeWithDirectMultiDispatch`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)

### Family · source declaration

![Family · source declaration](diagrams/source-declaration-78810816a74e3bf533e8.diagram.svg)

Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.
