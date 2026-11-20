# Case study: representation attributes and implementation provision

Status: **worked case for the candidate attribute specification**, revised 2026-11-20.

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
  ) -> Unit {
    context.reserve<LazyState<T>>(#state)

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
  ) -> Unit {
    context.transformGetter(
      target,
      using: lazyRead<R, T>(
        context.layout<LazyState<T>>(#state)
      ),
    )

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

## 2. Out of scope: weak, atomic and fixed-width storage

`@weak`, `@atomic` and `@bits`/fixed-width integer representations are
**not** part of this proposal. Telos core has no weak-reference primitive, and
atomic/fixed-width representations are dropped by decision (2026-11-20).
`StorageRepresentation` remains the general physical-backing mechanism that a
future, separately specified primitive could use.

## 3. Configuration-backed getter provision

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
  ) -> Unit {
    context.provideGetter(
      target,
      using: configStringBody<R>(self.key),
    )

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

## 4. RPC method provision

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
  ) -> Unit {
    context.provide(
      target,
      using: rpcBody<R, A, Out>(self.method, self.path),
    )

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

## 5. Why explicit declarations matter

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

## 6. Case result

Representation and provider attributes deliver substantial metaprogramming
power without granting arbitrary member installation.
