```telos
intrinsic data Message<
  +TSel <: Selector,
  +A <: Pack<***: Any>,
  +R,
> internal(
  for selector: TSel,
  with arguments: A,
  of types: PositionalPack<TypeDescriptor>,
)
```

```telos
export native primitive class Invocation<S, Site, Arm> is Object
  where
    Site |= Call<S>,
    Arm |= Intercepted<S>
{
  native arguments -> Arm::Arguments

  const selector -> Site::Sel
    = Site::Sel

  const types -> PositionalPack<TypeDescriptor>
    = Site::typeArguments

  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result
       >

  native proceed() -> Arm::Result

  native proceed(
    with arguments: Arm::Arguments
  ) -> Arm::Result

  native forward(
    to target: S
  ) -> Arm::Result
}
```

```telos
// Any#perform
native primitive perform<C |= Call<Self>>(
  _ selector: C::Sel,
  with arguments: C::Arguments,
) -> C::Result
```

```telos
// DynamicMethod#invoke
native invoke<A, R>(
  _ message: Message<A, R>,
  on receiver: Any,
) -> R
```

```telos
from universe.behavior import Behavior
from universe.message import Message
from universe.pack import Pack
from universe.reflect.routes import DynamicMethod
from universe.selector import Selector
from universe.type.dispatch import Call
from universe.type.type import TestOf

export abstract base native primitive class Any {
  native primitive class -> Behavior

  native toString -> String

  /// Universal equality is total.
  const native ==(_ other: Any) -> Bool

  const native !=(_ other: Any) -> Bool

  final const intrinsic is<B>(
    _ target: TestOf<B>
  ) -> Bool

  final const intrinsic ===(
    _ other: Any
  ) -> Bool

  /// Generic value-pattern relation; no dynamic-send authority is required.
  native matches(_ other: Any) -> Bool

  /// Exact selector lookup.
  native respondsTo(_ selector: Selector) -> Bool

  /// Exact first, then compatible rest declaration.
  native understands(_ selector: Selector) -> Bool

  /// Typed reflective send.
  native primitive perform<C>(
    _ selector: C::Sel,
    with arguments: C::Arguments,
  ) -> C::Result
    where C |= Call<Self>

  /// Terminal Dynamic-boundary miss.
  native doesNotUnderstand<TSel, A, R>(
    _ message: Message<TSel, A, R>
  ) -> R
    where
      TSel <: Selector,
      A <: Pack<***: Any>

  /// Runtime-selector acquisition returns a checked erased handle,
  /// not an untyped value.
  native methodFor(_ selector: Selector) -> Option<DynamicMethod>
}
```

```telos
// DynamicMethod#typed
dynamicMethod.typed<H, Sel, F>()
  -> Result<Method<H, Sel, F>, TypeError>
```

```telos
native doesNotUnderstand<TSel, A, R>(
  _ message: Message<TSel, A, R>
) -> R
  where
    TSel <: Selector,
    A <: Pack<***: Any>
```

```telos
export abstract base native primitive class Behavior is Object {
  native name -> String

  /// Absent for generated behavior.
  native constructor -> Option<TypeConstructor>

  native superclass -> Option<Behavior>

  native methods -> MethodTable

  native effectiveMethods -> MethodTable

  native surface(
    from viewer: Module
  ) -> SurfaceDescriptor

  final const intrinsic native >>(
    _ pattern: SelectorPattern
  ) -> AnyMethodFamily

  native methodFamily<S, P>(
    matching spec: FamilySpec
  ) -> Result<MethodFamily<S, P>, TypeError>
    where P |= Protocol

  native boundMethodFamily<P>(
    matching spec: FamilySpec,
    on receiver: Any,
  ) -> Result<BoundMethodFamily<P>, TypeError>
    where P |= Protocol

  native attributes<A>() -> PositionalPack<A>

  native hasInstance(
    _ value: Any
  ) -> Bool
}
```

```telos
/// Covariant in the exposed protocol fragment.
native primitive class Family<+P |= Protocol> is Function { 
  native spec -> FamilySpec
}

/// Contravariant receiver domain; covariant exposed fragment.
native primitive class UnboundFamily<-S, +P |= Protocol> is Object {
  native spec -> FamilySpec

  native bind(to receiver: S) -> Family<P>
}

/// Dynamic receiver is the explicit checked boundary.
native primitive class DynamicFamily is Function {
  native spec -> FamilySpec

  native typed<P |= Protocol>()
    -> Result<Family<P>, TypeError>
}
```

```telos
native primitive class MethodFamily<-S, +P |= Protocol> {
  native spec -> FamilySpec

  native owner -> TypeDescriptor

  native methods -> PositionalPack<DynamicMethod>

  native methodFor<A, Sel: Selector>(
    _ selector: Sel
  ) -> Method<S, Sel, ArmRoute<P, Sel, A>>
    where
      A <: Pack<***: Any>,
      P |= Understands<Sel>

  native bind(to receiver: S) -> BoundMethodFamily<P>
}

native primitive class BoundMethodFamily<+P |= Protocol> is Function {
  native spec -> FamilySpec
}
```

```telos
native primitive class Method<-H, Sel: Selector, +F> is Object
  where H |= Understands<Sel>
{
  const selector -> Selector = Sel

  native declarationRoute -> DispatchRoute
  
  native holder -> TypeDescriptor
  
  native signature -> CallableSignature
  
  native kind -> ImplementationKind
  
  native isFinal -> Bool
  
  native isConst -> Bool

  native invoke<G: PositionalPack<Type>>(
    on receiver: H,
    with arguments: Instantiated<Sel, F, G>::Arguments,
  ) -> Instantiated<Sel, F, G>::Result

  native bind(to receiver: H) -> BoundMethod<H, Sel, F>

  native attributes<T>() -> PositionalPack<T>
}
```