# Case study: representation attributes and implementation provision

Status: **worked case for the candidate attribute specification**, revised 2026-11-19.

This case covers physical representation changes and implementations supplied to
explicit declaration-only members.

## 1. Lazy getter

`@lazy` needs hidden receiver state and an existing getter implementation.

```telos
native primitive class LazyState<T> is Object {
  init Self()

  native get(_ compute: () -> T) -> T
}

data lazy()
impl Attribute for lazy {}

impl<R, T>
  LayoutDerive<R, GetterTarget<R, T>>
  for lazy
  where GetterTarget<R, T> |= StatefulLayoutTarget<R>
{
  deriveLayout(
    _ target: GetterTarget<R, T>,
    _ context: LayoutContext<R, GetterTarget<R, T>>,
  ) -> LayoutPlan<GetterTarget<R, T>> {
    context.reserve<LazyState<T>>(#state)
    context.finish
  }
}

data lazyRead<R, T>(
  _ state: LayoutSlot<R, LazyState<T>>,
)

impl<R, T>
  GetterImplementationTransform<R, T>
  for lazyRead<R, T>
{
  invoke(
    _ invocation: GetterImplementationInvocation<R, T>
  ) -> T {
    let state = self.state.getOrInit(
      invocation.receiver,
      || { LazyState<T>() },
    )

    state.get(|| { invocation.proceed() })
  }
}

impl<R, T>
  ImplementationDerive<R, GetterTarget<R, T>>
  for lazy
{
  deriveImplementation(
    _ target: GetterTarget<R, T>,
    _ context: ImplementationContext<R, GetterTarget<R, T>>,
  ) -> ImplementationPlan<GetterTarget<R, T>> {
    context.transformGetter(
      target,
      using: lazyRead<R, T>(
        context.layout<LazyState<T>>(#state)
      ),
    )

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

The public declaration remains `() -> Ast`.

## 2. Weak storage

A weak attribute changes physical backing of an existing logical
`Option<T>` property.

```telos
native primitive class WeakCell<T> is Object {
  native Self.from(_ value: Option<T>) -> WeakCell<T>
  native load -> Option<T>
}

data weak()
impl Attribute for weak {}

data weakRepresentation<T>()

impl<T> StorageRepresentation<Option<T>> for weakRepresentation<T> {
  type Physical = WeakCell<T>

  initialize(_ logical: Option<T>) -> WeakCell<T> {
    WeakCell<T>.from(logical)
  }

  read(_ cell: StorageCell<WeakCell<T>>) -> Option<T> {
    cell.load.load
  }

  write(
    _ cell: StorageCell<WeakCell<T>>,
    _ value: Option<T>,
  ) -> Unit {
    cell.store(WeakCell<T>.from(value))
  }
}

impl<R, T>
  LayoutDerive<R, MutablePropertyTarget<R, Option<T>>>
  for weak
  where MutablePropertyTarget<R, Option<T>>
        |= StorageLayoutTarget<R, Option<T>>
{
  deriveLayout(
    _ target: MutablePropertyTarget<R, Option<T>>,
    _ context: LayoutContext<R, MutablePropertyTarget<R, Option<T>>>,
  ) -> LayoutPlan<MutablePropertyTarget<R, Option<T>>> {
    match target.storage {
      Option::Some(storage) => {
        context.represent(
          storage,
          using: weakRepresentation<T>(),
        )
      }
      Option::None => {
        context.reject("weak requires replaceable property storage")
      }
    }

    context.finish
  }
}
```

Usage:

```telos
class node {
  @weak
  mut parent: Option<node> = Option::None
}
```

The logical property type remains `Option<node>`; weak-handle identity is not
exposed as property semantics.

## 3. Atomic storage

Applicability is an ordinary trait constraint.

```telos
trait AtomicRepresentable {}

native primitive class AtomicCell<T> is Object
  where T |= AtomicRepresentable
{
  init Self(_ value: T)

  native load -> T
  native store(_ value: T) -> Unit
}

data atomic()
impl Attribute for atomic {}

data atomicRepresentation<T>()
  where T |= AtomicRepresentable

impl<T> StorageRepresentation<T> for atomicRepresentation<T>
  where T |= AtomicRepresentable
{
  type Physical = AtomicCell<T>

  initialize(_ logical: T) -> AtomicCell<T> {
    AtomicCell<T>(logical)
  }

  read(_ cell: StorageCell<AtomicCell<T>>) -> T {
    cell.load.load
  }

  write(
    _ cell: StorageCell<AtomicCell<T>>,
    _ value: T,
  ) -> Unit {
    cell.load.store(value)
  }
}

impl<R, T>
  LayoutDerive<R, MutablePropertyTarget<R, T>>
  for atomic
  where T |= AtomicRepresentable,
        MutablePropertyTarget<R, T> |= StorageLayoutTarget<R, T>
{
  deriveLayout(
    _ target: MutablePropertyTarget<R, T>,
    _ context: LayoutContext<R, MutablePropertyTarget<R, T>>,
  ) -> LayoutPlan<MutablePropertyTarget<R, T>> {
    match target.storage {
      Option::Some(storage) => {
        context.represent(
          storage,
          using: atomicRepresentation<T>(),
        )
      }
      Option::None => {
        context.reject("atomic requires replaceable property storage")
      }
    }

    context.finish
  }
}
```

A non-`AtomicRepresentable` logical type has no applicable layout conformance.

## 4. Fixed-width integer representation

Outer attribute arguments use current positional syntax.

```telos
data bits(_ width: Int)
impl Attribute for bits {}

native primitive class BitWord is Object {
  native Self.from(_ value: Int, _ width: Int) -> BitWord
  native value -> Int
}

data bitRepresentation(_ width: Int)

impl StorageRepresentation<Int> for bitRepresentation {
  type Physical = BitWord

  initialize(_ logical: Int) -> BitWord {
    BitWord.from(logical, self.width)
  }

  read(_ cell: StorageCell<BitWord>) -> Int {
    cell.load.value
  }

  write(
    _ cell: StorageCell<BitWord>,
    _ value: Int,
  ) -> Unit {
    cell.store(BitWord.from(value, self.width))
  }
}
```

Class-property applicability:

```telos
impl<R>
  LayoutDerive<R, MutablePropertyTarget<R, Int>>
  for bits
  where MutablePropertyTarget<R, Int> |= StorageLayoutTarget<R, Int>
{
  deriveLayout(
    _ target: MutablePropertyTarget<R, Int>,
    _ context: LayoutContext<R, MutablePropertyTarget<R, Int>>,
  ) -> LayoutPlan<MutablePropertyTarget<R, Int>> {
    if self.width < 1 or self.width > 64 {
      context.reject("bits width must be between 1 and 64")
    }

    match target.storage {
      Option::Some(storage) => {
        context.represent(
          storage,
          using: bitRepresentation(self.width),
        )
      }
      Option::None => {
        context.reject("bits requires replaceable property storage")
      }
    }

    context.finish
  }
}
```

Usage:

```telos
class header {
  @bits(3)
  mut flags: Int = 0
}
```

The same attribute may support a data component through a distinct target
conformance:

```telos
impl<D>
  LayoutDerive<D, DataComponentTarget<D, Int>>
  for bits
  where DataComponentTarget<D, Int> |= StorageLayoutTarget<D, Int>
{
  deriveLayout(
    _ target: DataComponentTarget<D, Int>,
    _ context: LayoutContext<D, DataComponentTarget<D, Int>>,
  ) -> LayoutPlan<DataComponentTarget<D, Int>> {
    if self.width < 1 or self.width > 64 {
      context.reject("bits width must be between 1 and 64")
    }

    context.represent(
      target.storage,
      using: bitRepresentation(self.width),
    )
    context.finish
  }
}
```

Candidate data-component placement:

```telos
data packet deriving(Eq, Hash) (
  @bits(3)
  flags: Int,

  @bits(5)
  mode: Int,
)
```

Component attributes in this example require the symmetric data-component
parser/AST completion specified by [syntax-and-migration.md](syntax-and-migration.md).

`flags` and `mode` remain complete logical state. Aggregate coalescing of
several components into one shared machine word is deliberately outside the
base per-component representation protocol.

## 5. Configuration-backed getter provision

This example uses current declaration-only syntax plus the candidate pending-
provider semantic extension.

```telos
native primitive class Environment is Object {
  native Self.require(_ key: String) -> String
}

data config(_ key: String)
impl Attribute for config {}

data configStringBody<R>(
  _ key: String,
)

impl<R> GetterImplementationBody<R, String>
  for configStringBody<R>
{
  invoke(
    _ invocation: DerivedGetterInvocation<R, String>
  ) -> String {
    Environment.require(self.key)
  }
}

impl<R>
  ImplementationDerive<R, PendingGetterTarget<R, String>>
  for config
{
  deriveImplementation(
    _ target: PendingGetterTarget<R, String>,
    _ context: ImplementationContext<R, PendingGetterTarget<R, String>>,
  ) -> ImplementationPlan<PendingGetterTarget<R, String>> {
    context.provideGetter(
      target,
      using: configStringBody<R>(self.key),
    )
    context.finish
  }
}
```

Usage:

```telos
class settings {
  @config("DATABASE_URL")
  databaseUrl -> String
}
```

The compiler forms `databaseUrl -> String` before the provider runs; the
attribute cannot invent that declaration.

## 6. RPC method provision

The RPC provider demonstrates preservation of an arbitrary declared complete
argument Pack.

```telos
data httpMethod {
  Get
  Post
  Put
  Delete
}

native primitive class RpcRuntime is Object {
  native Self.invoke<
    R,
    A: CompletePack<Type>,
    Out,
  >(
    _ method: httpMethod,
    _ path: String,
    _ arguments: A,
  ) -> Out
}

data rpc(
  _ method: httpMethod,
  _ path: String,
)
impl Attribute for rpc {}

data rpcBody<
  R,
  A: CompletePack<Type>,
  Out,
>(
  _ method: httpMethod,
  _ path: String,
)

impl<R, A: CompletePack<Type>, Out>
  ImplementationBody<R, A, Out>
  for rpcBody<R, A, Out>
{
  invoke(
    _ invocation: DerivedInvocation<R, A, Out>
  ) -> Out {
    RpcRuntime.invoke<R, A, Out>(
      self.method,
      self.path,
      invocation.arguments,
    )
  }
}

impl<R, A: CompletePack<Type>, Out>
  ImplementationDerive<R, PendingCallableTarget<R, A, Out>>
  for rpc
{
  deriveImplementation(
    _ target: PendingCallableTarget<R, A, Out>,
    _ context: ImplementationContext<R, PendingCallableTarget<R, A, Out>>,
  ) -> ImplementationPlan<PendingCallableTarget<R, A, Out>> {
    context.provide(
      target,
      using: rpcBody<R, A, Out>(self.method, self.path),
    )
    context.finish
  }
}
```

Usage:

```telos
class userService {
  @rpc(httpMethod.Get, "/users/:id")
  get(_ id: UserId) -> Result<User, RpcError>

  @rpc(httpMethod.Post, "/users")
  create(_ request: CreateUser) -> Result<User, RpcError>
}
```

The provider receives the exact source declaration Pack/result. It does not
derive a method signature from runtime reflection.

## 7. Why explicit declarations matter

A dynamic framework elsewhere might add `databaseUrl`, `get`, or `create`
to a class at load time.

Here the programmer writes the API and the compiler forms it first. Attributes
may derive representation or executable bodies behind that API.

This preserves:

- completion/navigation;
- static call checking;
- route-set admission;
- generic inference;
- nominal conformance checking;
- stable reflection identity;
- incremental dependency tracking.

## 8. Case result

Representation and provider attributes deliver substantial metaprogramming
power without granting arbitrary member installation.
