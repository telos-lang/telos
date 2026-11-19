# Case study: metadata and typed framework registration

Status: **worked case for the candidate attribute specification**, revised 2026-11-19.

Many annotation-heavy frameworks need typed metadata and discovery, not
physical layout or call interception.

## 1. Passive persistence/serialization metadata

Source-facing attribute values are ordinary data:

```telos
data table(_ name: String)
impl Attribute for table {}

data column(_ name: String)
impl Attribute for column {}

data jsonName(_ name: String)
impl Attribute for jsonName {}
```

Candidate component usage:

```telos
@table("users")
data user deriving(Eq, Hash) (
  @column("id")
  @jsonName("user_id")
  id: UserId,

  @column("display_name")
  name: String,
)
```

The declaration-level `@table` uses current attachment grammar. Component
attributes require the symmetric data-component placement completion described
in [syntax-and-migration.md](syntax-and-migration.md).

These metadata values do not alter storage, Eq/Hash, or member shape. A
separately specified ORM/serialization derivation or framework consumes them.

## 2. Registration is not dispatch installation

`RegistrationDerive` emits a frozen record whose target is an existing
compiler-created declaration target:

```text
existing callable declaration
  ↓
typed Registration<K,Target,M>
  ↓
framework registry/index

not:

attribute
  ↓
install a new method in the class
```

The compiler derives `RegistrationTarget` only for legal canonical target
forms.

Framework duplicate-key rules are separate from Telos route-set rules.

## 3. HTTP routes

Rich configuration can use one ordinary labeled data construction inside the
single-line positional outer attribute application.

```telos
data httpVerb {
  Get
  Post
  Put
  Patch
  Delete
}

data routeOptions(
  verb: httpVerb,
  path: String,
  consumes: Option<String>,
  produces: Option<String>,
)

data route(_ options: routeOptions)
impl Attribute for route {}

data httpRouteKey(
  _ verb: httpVerb,
  _ path: String,
)

data httpRouteMetadata(
  _ consumes: Option<String>,
  _ produces: Option<String>,
)

impl<R, A: CompletePack<Type>, Out>
  RegistrationDerive<CallableTarget<R, A, Out>>
  for route
{
  register(
    _ target: CallableTarget<R, A, Out>,
    _ context: RegistrationContext<CallableTarget<R, A, Out>>,
  ) -> RegistrationPlan<CallableTarget<R, A, Out>> {
    context.publish(
      httpRouteKey(self.options.verb, self.options.path),
      target,
      metadata: httpRouteMetadata(
        self.options.consumes,
        self.options.produces,
      ),
    )

    context.finish
  }
}
```

Usage:

```telos
class userController {
  @route(routeOptions(verb: httpVerb.Get, path: "/users/:id", consumes: Option::None, produces: Option::Some("application/json")))
  get(_ id: UserId) -> User { ... }

  @route(routeOptions(verb: httpVerb.Post, path: "/users", consumes: Option::Some("application/json"), produces: Option::Some("application/json")))
  create(_ request: CreateUser) -> User { ... }
}
```

The framework can construct a typed/checked adapter from the target's declared
Pack/result. Runtime path matching does not guess method signatures.

## 4. CLI commands

```telos
data command(
  _ name: String,
  _ summary: String,
)
impl Attribute for command {}

data commandKey(_ name: String)
data commandMetadata(_ summary: String)

impl<R, A: CompletePack<Type>, Out>
  RegistrationDerive<CallableTarget<R, A, Out>>
  for command
{
  register(
    _ target: CallableTarget<R, A, Out>,
    _ context: RegistrationContext<CallableTarget<R, A, Out>>,
  ) -> RegistrationPlan<CallableTarget<R, A, Out>> {
    context.publish(
      commandKey(self.name),
      target,
      metadata: commandMetadata(self.summary),
    )
    context.finish
  }
}
```

Usage:

```telos
class commands {
  @command("build", "Build the current project")
  build(_ options: buildOptions) -> ExitCode { ... }
}
```

An application may make command parsing depend on the declared
`buildOptions` type rather than an untyped array of reflected arguments.

## 5. Tests: shape-specific registration

Tests are a useful reason to retain specialized canonical target types.

```telos
data test(_ timeout: Option<Duration>)
impl Attribute for test {}

data testKey(
  _ owner: TypeDescriptor,
  _ selector: Selector,
)

data testMetadata(_ timeout: Option<Duration>)

impl<R>
  RegistrationDerive<NullaryMethodTarget<R, Unit>>
  for test
{
  register(
    _ target: NullaryMethodTarget<R, Unit>,
    _ context: RegistrationContext<NullaryMethodTarget<R, Unit>>,
  ) -> RegistrationPlan<NullaryMethodTarget<R, Unit>> {
    context.publish(
      testKey(target.owner, target.selector),
      target,
      metadata: testMetadata(self.timeout),
    )
    context.finish
  }
}
```

Usage:

```telos
class userTests {
  @test(Option::Some(Duration.seconds(1)))
  createsUser() -> Unit { ... }
}
```

A method with parameters or a non-`Unit` result has no applicable
`RegistrationDerive<NullaryMethodTarget<R,Unit>>` conformance. No direct Pack
equality test is required.

## 6. Event handlers

The handler's declared parameter type already identifies the event type, so the
attribute does not need a redundant type argument:

```telos
data handles()
impl Attribute for handles {}

data handlerKey(_ event: TypeDescriptor)
data handlerMetadata()

impl<R, E>
  RegistrationDerive<UnaryMethodTarget<R, E, Unit>>
  for handles
{
  register(
    _ target: UnaryMethodTarget<R, E, Unit>,
    _ context: RegistrationContext<UnaryMethodTarget<R, E, Unit>>,
  ) -> RegistrationPlan<UnaryMethodTarget<R, E, Unit>> {
    context.publish(
      handlerKey(target.argumentType),
      target,
      metadata: handlerMetadata(),
    )
    context.finish
  }
}
```

Usage:

```telos
class accountHandlers {
  @handles
  deposit(_ event: Deposit) -> Unit { ... }

  @handles
  withdraw(_ event: Withdraw) -> Unit { ... }
}
```

At runtime the event bus may dynamically choose registrations by exact event
type. Every registered callable was nevertheless statically proven to be a
one-argument `Unit` method of the registered event type.

## 7. Registration conflicts

Typical framework policies differ:

| Framework | Typical key rule |
|---|---|
| HTTP | `(verb,path)` unique unless explicit route-family semantics are defined |
| CLI | command name unique |
| tests | many unique `(owner,selector)` entries |
| event bus | many handlers may share one event key |

A registration conflict is a framework registry error, not a dispatch
route-set collision.

## 8. Runtime erasure boundary

A heterogeneous runtime registry may eventually erase concrete target types for
storage. That erasure is a framework-defined checked boundary, not a loss of
evidence during declaration formation:

```text
canonical Target
  → statically validate adapter from target shape
  → freeze typed Registration
  → optionally erase behind checked registry entry
  → runtime lookup
  → checked adapter activation
```

This replaces the dynamic-framework pattern of method-name lookup, parameter
guessing and late invocation failure.

## 9. Why registration is orthogonal to interception

`@route`, `@command`, `@test`, and `@handles` need discoverability.
They need not wrap ordinary direct calls to their methods.

Making them dynamic interceptors would add irrelevant runtime mediation and
conflate two separate capabilities.

## 10. Case result

Typed registration gives Telos annotation-framework ergonomics while retaining
explicit declarations, static method shape, stable identity, and auditable
checked boundaries.
