# Operation Capability

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Acquire and pass behavior without losing selector or owner relationships.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

### Family and Method acquisition contracts

![Family and Method acquisition contracts](diagrams/callable-acquisition-anatomy.diagram.svg)

The four acquisition forms illustrate receiver binding and live versus frozen selection. Exact Method invocation takes a checked message and an explicit receiver. The cards annotate source usages rather than claiming these are literal Universe declarations.

## Visual overview

![Callable acquisition modes](diagrams/behavioral-operation-capability-overview.diagram.svg)

Receiver binding, dispatch-world policy and exact implementation identity are distinct axes.

## Representative design

Acquire an operation while retaining its live receiver and typed selector contract.

Use a selector-shaped family acquisition, not an erased function pointer. The pricing parity fixture acquires &engine.route(_, channel), invokes it with the same labeled arguments, then compares ordinary dispatch.

## Guarantees and trade-offs

Do not infer that bound means frozen, exact Method, or captured argument. Acquisition and invocation are separate operations. Use a closure to capture concrete arguments; use an exact Method only when a specific implementation identity is required.

## Representative walkthrough

Read [Bound Family](bound-family.md) for the source-oriented design and expected demonstration. A physical/online request produces physical-online in the direct and bound paths; changing admitted arguments selects the appropriate route. This is not an execution receipt.

### Universe callable class relationships

![Universe callable class relationships](diagrams/universe-callable-class-relations.diagram.svg)

Selected nominal superclass declarations in the current Universe sources. UnboundFamily and Method are Object subclasses, whereas Family, BoundMethod and Proceed inherit Function. Ranks organize the drawing; only the labeled edges assert immediate superclass relations.

### Live family and receiver binding contracts

![Live family and receiver binding contracts](diagrams/universe-family-contract.diagram.svg)

The actual Universe family declarations distinguish live bound acquisition, unbound acquisition and the structural selector-domain specification. This is selected source anatomy, not a claim of complete runtime support.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../examples/ecom/src/historical_pricing.telos) and [package manifest](../../../../../../../examples/ecom/Archon.toml) for the dependency context. Selected test case:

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

Expected assertions (not observed): Live bound family returns 7000, as do direct, rebound, frozen and exact calls in one world.

See [Bound Family](bound-family.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Bound Family | Acquire price selector and retain live receiver | [bound-family.md](bound-family.md) |
| Unbound Operation Template | Bind route family to multiple engines | [unbound-operation-template.md](unbound-operation-template.md) |
| Associated Factory | Acquire associated constructor or parse behavior | [associated-factory.md](associated-factory.md) |
| Exact Method | Acquire implementation handle; verify invariance | [exact-method.md](exact-method.md) |
| Frozen Family | Capture typed arm set; distinguish from mutable state snapshot | [frozen-family.md](frozen-family.md) |
| Selector-Pattern Family | Acquire multiple selectors and preserve labels | [selector-pattern-family.md](selector-pattern-family.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/historical_pricing.telos](../../../../../../../examples/ecom/src/historical_pricing.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/typed-callables.md](../../../../../../../docs/spec/lang/dispatch/typed-callables.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: B02, B03, B04, CAP15, CAP16, CAP17.
