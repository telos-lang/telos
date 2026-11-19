# Dynamic attributes and typed runtime behavior

Status: **candidate normative specification for Telos NEXT**, 2026-11-19.

Semantic ownership: pre-publication binding of runtime behavior to existing declarations and its relationship to accepted typed interception.

## 1. Meaning of dynamic

`dynamic` in this specification means **runtime execution under a statically installed, typed contract**. It does not mean late attachment or runtime modification of the declaration.

```text
compile/declaration formation:
  @retry → validate target → bind typed handler → freeze

runtime:
  call → retry handler → proceed → observe result/failure
```

This distinction is central. Telos gets dynamic behavior without turning classes into mutable method dictionaries after type checking.

## 2. Protocol

```telos
trait DynamicBehavior<S, C> |= Attribute
  where C |= ArmOf<S>
{
  bind(
    _ target: CallableTarget<S, C>,
    _ context: DynamicContext<S, C>,
  ) -> DynamicPlan<S, C>
}
```

The compiler invokes `bind` before publication. The returned plan is immutable installation metadata.

`DynamicBehavior` is intentionally separate from `Intercept<S>`. The first is a **declaration-formation protocol**; the second is the accepted **runtime handler protocol**.

## 3. Runtime handler

Runtime behavior uses the accepted typed interception API:

```telos
trait Intercept<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

Therefore dynamic attributes inherit the core interception guarantees:

- Site retains the caller contract;
- Arm is the actual selected route arm;
- selector and fixed route generics agree;
- `invocation.arguments` is `Arm::Arguments`;
- `proceed()` returns `Arm::Result`;
- handler genericity prevents unchecked result fabrication;
- invocation/continuation internals remain opaque;
- proceed is a live ordinary target send.

**ATTR-DYNAMIC-NO-ERASURE.** A dynamic attribute does not build an untyped Message or route through dNU merely to mediate an ordinary typed call.

## 4. Exact-target binding

`DynamicContext<S,C>.intercept` binds the handler to the exact callable target represented by `C`. The handler may be generic over the surface, but delivery is restricted by the installation plan.

This matters for route sets:

```telos
class formatter {
  @timed
  format(_ value: Int) -> String { ... }

  format(_ value: Float) -> String { ... }
}
```

The attribute on the `Int` declaration binds only that declared arm. It does not silently apply to the `Float` arm because both share a selector.

A future explicit route-set attribute target may be added, but it must be a distinct canonical target category rather than name-based expansion.

## 5. Class-wide binding

A class-level dynamic attribute may explicitly choose the existing interceptable surface through `DynamicClassBehavior<S>` and `DynamicClassContext<S>.interceptAll`.

```telos
@logged
class service {
  find(_ id: Id) -> Item { ... }
  save(_ item: Item) -> Void { ... }
}
```

This is still surface-preserving. The class-wide plan covers only arms already admitted when the class is published. It does not subscribe to hypothetical future method additions.

## 6. Receiver-local runtime state

Dynamic handlers frequently need state: locks, circuit-breaker counters, reactive nodes or caches.

They do not receive the hidden target receiver from proxy `Invocation`, because that would violate the accepted opaque-invocation authority model. Instead a layout+dynamic attribute binds one of its own slots:

```telos
let state = context.boundLayout<breakerState>(#state)
context.intercept(circuitBreakerIntercept(state, failures: 5))
```

`BoundLayoutSlot<T>` is resolved by the mediation runtime against the current receiver. It reveals only operations on the attribute-owned slot.

## 7. Runtime dynamism that remains legal

Once installed, a handler may make ordinary runtime decisions:

- retry based on the actual thrown/returned failure;
- choose a backend from a runtime service registry;
- consult a feature flag;
- read clock/timeouts;
- open/commit/rollback a transaction;
- update receiver-local state;
- track reactive dependencies based on the properties actually read;
- enforce authorization using the current principal/capability;
- emit metrics/logging/tracing;
- schedule an effect;
- choose among statically compatible strategies.

The runtime decision may choose **which behavior runs**, but not the declared callable type.

## 8. Runtime replacement is not legal

The following are outside this model:

```telos
service.addAttribute(retry(maximum: 3))       // invalid concept
service.removeAttribute(#retry)               // invalid concept
service.defineMethod(#foo, block)              // not attribute authority
service.retry = retry(maximum: 9)              // no installation mutation
```

A program needing third-party runtime wrapping uses a Proxy/capability object rather than mutating the original declaration.

## 9. Effects and raises

A dynamic handler cannot widen a target's public effect/raise contract.

Examples:

- `@timed` must handle failures from its telemetry path or use an effect already admitted by the target;
- `@transaction` cannot introduce `TransactionError` unless the target contract permits it or the attribute translates/handles it;
- `@retry` may repeat the call but ultimately returns/raises only values admitted by the target.

This rule is checked when the dynamic plan is admitted.

## 10. Proceed multiplicity

Accepted interception permits zero or more `proceed` calls. Attributes should state their multiplicity semantics.

| Attribute | Typical proceed count |
|---|---:|
| `@logged` | exactly one |
| `@timed` | exactly one |
| `@retry` | one or more |
| `@featureGate` | zero or one |
| `@memoized` | zero or one |
| `@circuitBreaker` | zero or one |

The type system guarantees result types; library semantics/laws specify multiplicity and side-effect expectations.

## 11. `final` and intrinsic behavior

This proposal follows accepted dispatch semantics: `final` limits replacement but is not by itself a mediation bypass. A final method may still be mediated when the ordinary interception model permits it.

Compiler-owned operations with no interceptable route cannot be targeted. `DynamicBehavior` requires an actual callable target admitted by the dispatch model.

## 12. Performance

Undecorated calls should have no attribute-specific allocation or generalized Message construction.

For a decorated call:

- arguments may remain an invocation view;
- Invocation/Proceed may be virtualized when nonescaping;
- bound layout access may compile to a known slot/offset or equivalent optimized representation;
- a no-state handler may be a canonical static value;
- only the affected declaration/surface needs mediation metadata.

Class-wide attributes may require one class-level mediation flag/plan pointer, but that topology is fixed before instances exist.

## 13. Dynamic invariants

| ID | Rule |
|---|---|
| ATTR-DYNAMIC-PREBIND | dynamic behavior is bound before publication |
| ATTR-DYNAMIC-TARGET | binding names an existing canonical callable/surface |
| ATTR-DYNAMIC-NO-SURFACE | binding does not widen or rewrite the surface |
| ATTR-DYNAMIC-NO-ERASURE | typed mediation reuses typed Invocation/Intercept |
| ATTR-DYNAMIC-RESULT | handler returns the selected Arm result |
| ATTR-DYNAMIC-RECEIVER-OPAQUE | hidden receiver authority is not exposed through Invocation |
| ATTR-DYNAMIC-BOUND-STATE | receiver-local state is reached through attribute-owned bound slots |
| ATTR-DYNAMIC-NO-LATE-MUTATION | no post-publication attach/remove/rebind |
| ATTR-DYNAMIC-EFFECT-CLOSED | mediation does not widen the target's effect/raise contract |
