# Case study: representation attributes and implementation provision

Status: **worked case for the candidate attribute specification**, 2026-11-19.

This case covers attributes that change physical representation or supply bodies to declarations that are intentionally bodyless.

## 1. Lazy getter

```telos
native primitive class lazyState<T> is Object {
  init Self()
  native get(_ compute: () -> T) -> T
}

data lazy()
impl Attribute for lazy {}

data lazyRead<S, G, T>(
  state: LayoutSlot<S, lazyState<T>>,
) where G |= ArmOf<S>

impl<S, G, T> ImplementationTransform<S, G> for lazyRead<S, G, T>
  where G |= ArmOf<S>,
        G::Arguments == Pack<>,
        G::Result == T
{
  invoke(_ invocation: ImplementationInvocation<S, G>) -> G::Result {
    let state = self.state.getOrInit(invocation.receiver) {
      lazyState<T>()
    }

    state.get { invocation.proceed() }
  }
}

impl<S, G, T> LayoutDerive<S, GetterTarget<S, G, T>> for lazy
  where G |= ArmOf<S>
{
  derive(_ target: GetterTarget<S, G, T>, _ context: LayoutContext<S, GetterTarget<S, G, T>>)
    -> LayoutPlan<GetterTarget<S, G, T>>
  {
    let state = context.reserve<lazyState<T>>(#state)
    context.transform(target.callable, using: lazyRead<S, G, T>(state))
    context.finish
  }
}
```

Usage:

```telos
class document {
  @lazy
  ast -> Ast = parser.parse(source)
}
```

The declared getter remains `() -> Ast`; only its implementation and hidden cache state change.

## 2. Weak storage

A weak attribute is a physical representation choice for an existing logical optional reference.

```telos
native primitive class weakCell<T> is Object {
  native Self.from(_ value: Option<T>) -> weakCell<T>
  native load -> Option<T>
}

data weak()
impl Attribute for weak {}

data weakRepresentation<T>()

impl<T> StorageRepresentation<Option<T>> for weakRepresentation<T> {
  type Physical = weakCell<T>

  initialize(_ logical: Option<T>) -> weakCell<T> {
    weakCell<T>.from(logical)
  }

  read(_ cell: StorageCell<weakCell<T>>) -> Option<T> {
    cell.load.load
  }

  write(_ cell: StorageCell<weakCell<T>>, _ value: Option<T>) -> Void {
    cell.store(weakCell<T>.from(value))
  }
}

impl<S, G, W, T>
  LayoutDerive<S, MutablePropertyTarget<S, G, W, Option<T>>>
  for weak
  where G |= ArmOf<S>, W |= ArmOf<S>
{
  derive(
    _ target: MutablePropertyTarget<S, G, W, Option<T>>,
    _ context: LayoutContext<S, MutablePropertyTarget<S, G, W, Option<T>>>,
  ) -> LayoutPlan<MutablePropertyTarget<S, G, W, Option<T>>> {
    let storage = target.storage.get()
    context.represent(storage, using: weakRepresentation<T>())
    context.finish
  }
}
```

Usage:

```telos
class node {
  @weak
  mut parent: Option<node> = None
}
```

`parent` remains logically `Option<node>`. The weak handle is not exposed and cannot become Eq/Hash state by accident.

## 3. Atomic storage

Atomic representation is constrained by an ordinary capability:

```telos
trait AtomicRepresentable {
  type AtomicStorage
  Self.atomic(_ value: Self) -> Self::AtomicStorage
  Self.atomicLoad(_ storage: Self::AtomicStorage) -> Self
  Self.atomicStore(_ storage: Self::AtomicStorage, _ value: Self) -> Void
}

data atomic()
impl Attribute for atomic {}

data atomicRepresentation<T>() where T |= AtomicRepresentable

impl<T> StorageRepresentation<T> for atomicRepresentation<T>
  where T |= AtomicRepresentable
{
  type Physical = T::AtomicStorage

  initialize(_ logical: T) -> T::AtomicStorage { T.atomic(logical) }

  read(_ cell: StorageCell<T::AtomicStorage>) -> T {
    T.atomicLoad(cell.load)
  }

  write(_ cell: StorageCell<T::AtomicStorage>, _ value: T) -> Void {
    T.atomicStore(cell.load, value)
  }
}

impl<S, G, W, T> LayoutDerive<S, MutablePropertyTarget<S, G, W, T>> for atomic
  where G |= ArmOf<S>,
        W |= ArmOf<S>,
        T |= AtomicRepresentable
{
  derive(
    _ target: MutablePropertyTarget<S, G, W, T>,
    _ context: LayoutContext<S, MutablePropertyTarget<S, G, W, T>>,
  ) -> LayoutPlan<MutablePropertyTarget<S, G, W, T>> {
    context.represent(target.storage.get(), using: atomicRepresentation<T>())
    context.finish
  }
}
```

Invalid use on a non-atomic-representable type fails by ordinary generic conformance resolution.

## 4. Bit-width representation

`@bits` illustrates static configuration. This base API gives each target a compact representation; cross-field coalescing into one shared word would require a separately specified aggregate-layout protocol and is not silently implied here.

```telos
data bits(width: Int)
impl Attribute for bits {}

native data bitStorage(width: Int, value: UInt64)

data bitRepresentation(width: Int)

impl StorageRepresentation<Int> for bitRepresentation {
  type Physical = bitStorage

  initialize(_ logical: Int) -> bitStorage {
    bitStorage(width: width, value: logical.toUInt64Checked(width: width))
  }

  read(_ cell: StorageCell<bitStorage>) -> Int {
    cell.load.value.toInt
  }

  write(_ cell: StorageCell<bitStorage>, _ value: Int) -> Void {
    cell.store(bitStorage(
      width: width,
      value: value.toUInt64Checked(width: width),
    ))
  }
}

impl<S, G, W> LayoutDerive<S, MutablePropertyTarget<S, G, W, Int>> for bits
  where G |= ArmOf<S>, W |= ArmOf<S>
{
  derive(
    _ target: MutablePropertyTarget<S, G, W, Int>,
    _ context: LayoutContext<S, MutablePropertyTarget<S, G, W, Int>>,
  ) -> LayoutPlan<MutablePropertyTarget<S, G, W, Int>> {
    if width <= 0 or width > 64 {
      AttributeError("bits width must be 1...64").raise()
    }

    context.represent(target.storage.get(), using: bitRepresentation(width))
    context.finish
  }
}
```

Because `width` changes physical layout, it must be a static attribute value.

## 5. Configuration-backed body provision

Body provision is useful when the declaration's API should be explicit but its implementation is framework-derived.

```telos
native class environment {
  native Self.require(_ key: String) -> String
}

data config(key: String)
impl Attribute for config {}

data configStringBody<S, C>(key: String)
  where C |= ArmOf<S>

impl<S, C> ImplementationBody<S, C> for configStringBody<S, C>
  where C |= ArmOf<S>,
        C::Arguments == Pack<>,
        C::Result == String
{
  invoke(_ invocation: DerivedInvocation<S, C>) -> C::Result {
    environment.require(self.key)
  }
}

impl<S, C> LayoutDerive<S, PendingCallableTarget<S, C>> for config
  where C |= ArmOf<S>,
        C::Arguments == Pack<>,
        C::Result == String
{
  derive(
    _ target: PendingCallableTarget<S, C>,
    _ context: LayoutContext<S, PendingCallableTarget<S, C>>,
  ) -> LayoutPlan<PendingCallableTarget<S, C>> {
    context.provide(
      target,
      using: configStringBody<S, C>(self.key),
    )
    context.finish
  }
}
```

Usage:

```telos
class settings {
  @config(key: "DATABASE_URL")
  databaseUrl -> String
}
```

The getter declaration is visible to the type checker, docs and IDE before its body is provided.

## 6. RPC body provision

An RPC method can likewise be declared statically and implemented by a typed transport helper.

```telos
native data httpMethod { Get, Post, Put, Delete }

native class rpcRuntime {
  native Self.invoke<C>(
    method: httpMethod,
    path: String,
    arguments: C::Arguments,
  ) -> C::Result
    where C |= CallShape
}

data rpc(method: httpMethod, path: String)
impl Attribute for rpc {}

data rpcBody<S, C>(
  method: httpMethod,
  path: String,
) where C |= ArmOf<S>

impl<S, C> ImplementationBody<S, C> for rpcBody<S, C>
  where C |= ArmOf<S>
{
  invoke(_ invocation: DerivedInvocation<S, C>) -> C::Result {
    rpcRuntime.invoke<C>(
      method: self.method,
      path: self.path,
      arguments: invocation.arguments,
    )
  }
}

impl<S, C> LayoutDerive<S, PendingCallableTarget<S, C>> for rpc
  where C |= ArmOf<S>
{
  derive(
    _ target: PendingCallableTarget<S, C>,
    _ context: LayoutContext<S, PendingCallableTarget<S, C>>,
  ) -> LayoutPlan<PendingCallableTarget<S, C>> {
    context.provide(
      target,
      using: rpcBody<S, C>(self.method, self.path),
    )
    context.finish
  }
}
```

Usage:

```telos
class userService {
  @rpc(method: httpMethod.Get, path: "/users/:id")
  get(_ id: UserId) -> User raises RpcError

  @rpc(method: httpMethod.Post, path: "/users")
  create(_ request: CreateUser) -> User raises RpcError
}
```

`rpcRuntime.invoke<C>` is the transport boundary responsible for serializers/decoders and the declared raises/effect contract. It does not infer a method signature from runtime reflection; `C` already is the method's exact contract.

## 7. Why this is preferable to method installation

A dynamic ORM/RPC/config framework in another language might add properties or methods to a class at load time. Here the programmer must declare the API, while attributes derive representation/implementation.

This preserves:

- completion/navigation;
- static call checking;
- exact route-set admission;
- generic inference;
- effect/error checking;
- trait witness checking;
- stable reflection identity;
- incremental dependency tracking.

## 8. Case conclusions

Representation and provider attributes give substantial metaprogramming power while keeping the language surface explicit. The important restriction is not that attributes must be passive; it is that their power operates **behind existing typed declarations**.
