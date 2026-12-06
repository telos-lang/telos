# Inside a Telos object

A value is more than its stored fields. Its nominal class supplies behavior, its static type describes what the compiler knows, and a structural surface describes a viewer-relative callable contract. These relationships are not interchangeable.

The example constructs an account containing a tuple, a mixed-lane pack, nested product data, an exact sum case, a selector pattern, and a keyed record. The [complete Telos example](example.telos) includes the declarations, initializer and reflection expressions.

```telos
let account = Account(1250)
let accountType: Type = Account
let declaredDescriptor = TypeDescriptor.reflect<Account>()
let runtimeDescriptor = TypeDescriptor(of: account)
```

The explorer below is an authored, source-backed snapshot of this example, not a live debugger or a complete compiler capture. The stored values follow the initializer; selected class and surface inventories deliberately omit other members. The structural protocol is a separate contract, not a second allocated object.

![Explore an Account value, its class and projected surfaces](account.inspector.svg)

## Follow the semantic relationships

Expand **Stored state** to see the fields and their types. The getter `balance` is behavior, not another stored field. Expand **Runtime class** to distinguish declared behavior from inherited behavior; `Any.is` is a compiler-only operation, not an executable reflective method.

Under **Static type**, expand `::Surface` or `::Associated`. Associated constructors belong to a separate surface from instance calls. A method's result or declaration owner is another inspectable entity. A return reference to an ancestor is shown as a compact cycle marker rather than a duplicate inventory.

## Explore projection results

The **Related protocol** branch contains the open `Requested` contract. Expand `::Requirements` and its result: the optional `flush()` entry disappears, while the tail remains open. Then expand `::Closed` on the result: the extension tail closes. Reopening it returns the earlier normalized type. Closing a surface does not itself remove optional entries, and the implicit reserved base is retained throughout.

The parameterized `::MapResults<Opt>` application demonstrates a different kind of transformation: expand its result, then the return type of `balance`, to inspect the applied type `Opt<Int>` and its type argument. This is a type-level transformation, not the execution of a method.

The projection results are pre-authored semantic observations based on the surface rules and normalization fixtures; the browser does not evaluate Telos expressions. An unavailable result is explicitly marked.

See the [example source](example.telos), [surface specification](../../../../../../docs/spec/lang/dispatch/surfaces.md), and [authority and capabilities](../13-authority-and-capabilities/README.md) for the distinction between contracts and executable authority.

## Inspect structural values and reflection

Expand **Stored state** to compare the tuple and the mixed-lane pack. A tuple has fixed ordered components; a pack preserves independent positional and labeled lanes. The pack's field annotation is broader than its exact value descriptor. Under the tuple's type, follow `::Positionals`, `::Labeled`, `::Entries`, or `::At<0>` into the resulting type-level entities. These are not interchangeable with runtime Pack values. The tuple's static structural projections also expose `Kind`, `Shape`, `OrderedShape` and the positional/labeled entry packs. Static shape access is evidence- and authority-sensitive; the example uses public shapes.

Expand `_metadata` to see unordered record coordinates, then follow its type's `::UnorderedShape` result. `::Lookup<#region>` yields Required(String), while the missing key in the closed shape yields Absent. The descriptor branch instead exposes RecordRowDescriptor and individual RecordFieldDescriptor values.

Expand the holder and address to examine nested nominal product data. The status branch distinguishes the exact `Active(7)` case from the sum declaration. The selector pattern exposes selected observations (`base` and `matches`) rather than hypothetical internal fields.

The **Reflection** branch separates the reified type value, the canonical `TypeDescriptor`, and descriptive method/surface metadata. Follow `TypeDescriptor.reflect<Account>()` and `TypeDescriptor(of: account)` to the shared illustrative nominal descriptor. The descriptor's `surface(viewedFrom: __module__)` result is a descriptive `SurfaceDescriptor` value, not the protocol type itself. Its selected entries contain exact selectors, presence and route contracts; a method descriptor does not confer executable authority.

For nested data, follow `structural(viewedFrom: __module__)` into `StructuralObservation::Product` or `::Sum`. Expand ordered shapes and their reified type entries. The exact case observes its payload, while the sum observes the variant inventory. Tuple and Pack descriptors separately expose their descriptor payloads. The explorer does not claim that every structural descriptor supports every reflective operation.

All results are finite authored observations, not a live VM capture. The source is an instructional example; the combined program has not been independently compiled here. Missing or partial observations are explicitly marked. See the [structural reflection specification](../../../../../../docs/spec/lang/reflection/structural.md) and [type-member rules](../../../../../../docs/spec/lang/typing/type-members.md).

## Additional snapshots

The following three independent explorers focus on semantic relationships that are easier to understand in isolation. Each uses a finite, authored snapshot and the same navigation controls as the Account example.

### 1. A currency-indexed envelope

A static generic argument need not be a proper type. Here, the currency is a canonical value that classifies an immutable amount. Wrapping the amount preserves that argument in the outer data type.

```telos
const data Currency { USD EUR }
const data Amount<C: Currency>(_ value: Int)
const data Envelope<C: Currency>(_ amount: Amount<C>)

const fn wrap<C: Currency>(_ value: Amount<C>) -> Envelope<C> {
  Envelope<C>(value)
}

let amount = Amount<Currency::USD>(7)
let envelope = wrap(amount)
```

![Inspect the currency-indexed envelope](examples/currency-envelope/currency-envelope.inspector.svg)

Expand the nested amount, then its static argument. In the descriptor comparison, inspect the singleton argument of each applied descriptor. The integers can be identical while the currency-indexed types remain different. The `currency` getter observes the static parameter; it is not a second stored component.

[Complete example](examples/currency-envelope/main.telos).

### 2. Inherited generic behavior

An inherited declaration retains its original generic signature. The effective callable contract specializes that signature for the actual receiver and applicable associated-type evidence.

```telos
trait Carrier {
  type Item
  produce() -> Self::Item
}

class IntCarrier {}
impl Carrier for IntCarrier {
  type Item = Int
  produce() -> Int = 77
}

base class Box<T> where T |= Carrier {
  unwrap(_ owner: T) -> T::Item = owner.produce()
}
class IntBox is Box<IntCarrier> {}
```

![Inspect inherited generic behavior](examples/specialized-carrier/specialized-carrier.inspector.svg)

Follow the applied superclass to its declaration and its `Carrier` evidence. Compare the declared `unwrap(_)` signature with the effective signature, where `T` is `IntCarrier` and `T::Item` is `Int`. The reflective selection branch exposes the selected signature and its result descriptor separately from the original declaration.

[Complete example](examples/specialized-carrier/main.telos).

### 3. A delegated file reader

Static restriction and runtime attenuation are different mechanisms. A static protocol view of a file does not allocate another object; attenuation creates a separate generated receiver with a closed delegated surface.

```telos
let file = File()
let view: ReaderView = file
let reader = Capability.attenuate<Reader, File>(file)
```

![Inspect the delegated file reader](examples/attenuated-file/attenuated-file.inspector.svg)

Expand the generated receiver and its selected forwarding stub. Follow the closed surface's projections and compare the selected observations with the owner-context bindings. The construction context is an educational annotation, not a reflective path from the capability to its hidden target. The opaque generated identity is not fabricated.

[Complete example](examples/attenuated-file/main.telos) · [Authority and capabilities](../13-authority-and-capabilities/README.md).

All three examples are adapted from existing language or reflection fixtures and guide examples. Their combined source and authored observations are not independently compiled or captured in this documentation build.
