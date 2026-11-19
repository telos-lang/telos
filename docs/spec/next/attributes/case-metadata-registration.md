# Case study: metadata and typed framework registration

Status: **worked case for the candidate attribute specification**, 2026-11-19.

Not every useful attribute needs layout or interception. Rich typed metadata plus immutable registration products cover ORMs, serializers, HTTP routing, CLI commands, tests, event handlers, plugin hooks and similar reflection-heavy frameworks.

## 1. Passive ORM and serialization metadata

```telos
data table(name: String)
impl Attribute for table {}

data column(name: String)
impl Attribute for column {}

data jsonName(name: String)
impl Attribute for jsonName {}

@table(name: "users")
data user(
  @column(name: "id")
  @jsonName(name: "user_id")
  id: UserId,

  @column(name: "display_name")
  name: String,
) deriving Eq, Hash
```

`@column` and `@jsonName` do not modify storage, equality, hashing or member shape. A persistence/serialization derivation or framework explicitly consumes them.

## 2. Registration protocol

A registration attribute can publish immutable metadata pointing to an existing callable:

```telos
intrinsic data Registration<K, S, C, M> internal(
  key: K,
  target: CallableTarget<S, C>,
  metadata: M,
) where C |= ArmOf<S>

native primitive class RegistrationContext<Target> is Object {
  native publish<K, S, C, M>(
    _ key: K,
    _ target: CallableTarget<S, C>,
    metadata: M,
  ) -> Void
    where C |= ArmOf<S>

  native finish -> RegistrationPlan<Target>
}

trait RegistrationDerive<Target> |= Attribute {
  register(
    _ target: Target,
    _ context: RegistrationContext<Target>,
  ) -> RegistrationPlan<Target>
}
```

The registration product is not a dispatch-table entry. It is a frozen framework index entry whose target already exists.

## 3. HTTP routes

```telos
native data httpVerb { Get, Post, Put, Patch, Delete }

data httpRouteKey(
  verb: httpVerb,
  path: String,
)

data httpRouteMetadata(
  consumes: Option<String>,
  produces: Option<String>,
)

data route(
  verb: httpVerb,
  path: String,
  consumes: Option<String> = None,
  produces: Option<String> = None,
)
impl Attribute for route {}

impl<S, C> RegistrationDerive<CallableTarget<S, C>> for route
  where C |= ArmOf<S>
{
  register(
    _ target: CallableTarget<S, C>,
    _ context: RegistrationContext<CallableTarget<S, C>>,
  ) -> RegistrationPlan<CallableTarget<S, C>> {
    context.publish(
      httpRouteKey(verb: self.verb, path: self.path),
      target,
      metadata: httpRouteMetadata(
        consumes: self.consumes,
        produces: self.produces,
      ),
    )

    context.finish
  }
}
```

Usage:

```telos
class userController {
  @route(
    verb: httpVerb.Get,
    path: "/users/:id",
    produces: Some("application/json"),
  )
  get(_ id: UserId) -> User { ... }

  @route(
    verb: httpVerb.Post,
    path: "/users",
    consumes: Some("application/json"),
    produces: Some("application/json"),
  )
  create(_ request: CreateUser) -> User { ... }
}
```

The HTTP framework can validate codec evidence against each target's exact `C::Arguments` and `C::Result` during registration elaboration or at its defined checked boundary.

## 4. CLI commands

```telos
data commandKey(name: String)
data commandMetadata(summary: String)

data command(name: String, summary: String)
impl Attribute for command {}

impl<S, C> RegistrationDerive<CallableTarget<S, C>> for command
  where C |= ArmOf<S>
{
  register(
    _ target: CallableTarget<S, C>,
    _ context: RegistrationContext<CallableTarget<S, C>>,
  ) -> RegistrationPlan<CallableTarget<S, C>> {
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
  @command(name: "build", summary: "Build the current project")
  build(_ options: buildOptions) -> ExitCode { ... }
}
```

The command declaration remains an ordinary method. Argument parser derivation can be driven by the declared `buildOptions` type rather than by untyped positional reflection.

## 5. Tests

```telos
data testKey(owner: TypeDescriptor, selector: Selector)
data testMetadata(timeout: Option<Duration>)

data test(timeout: Option<Duration> = None)
impl Attribute for test {}

impl<S, C> RegistrationDerive<CallableTarget<S, C>> for test
  where C |= ArmOf<S>,
        C::Arguments == Pack<>,
        C::Result == Void
{
  register(
    _ target: CallableTarget<S, C>,
    _ context: RegistrationContext<CallableTarget<S, C>>,
  ) -> RegistrationPlan<CallableTarget<S, C>> {
    context.publish(
      testKey(owner: target.owner, selector: target.selector),
      target,
      metadata: testMetadata(timeout: self.timeout),
    )
    context.finish
  }
}
```

An invalid test signature is rejected through ordinary applicability: there is no matching registration conformance for a method with arguments or non-`Void` result.

Usage:

```telos
class userTests {
  @test(timeout: Some(1.second))
  createsUser() -> Void { ... }
}
```

## 6. Event handlers

Event registration can make the event type part of metadata while the callable remains explicitly declared:

```telos
data handlerKey(event: TypeDescriptor)
data handlerMetadata()

data handles(event: Type)
impl Attribute for handles {}
```

A framework-specific `RegistrationDerive` conformance validates that the target accepts exactly the event type (or an explicitly allowed compatible domain) before publishing the entry.

Usage:

```telos
class accountHandlers {
  @handles(event: Deposit)
  deposit(_ event: Deposit) -> Void { ... }

  @handles(event: Withdraw)
  withdraw(_ event: Withdraw) -> Void { ... }
}
```

At runtime the bus may dynamically choose which registered handler to activate based on the event's exact type. The registration phase nevertheless guarantees that every stored target can accept the event domain promised by its key.

## 7. Duplicate keys and conflicts

Registration consumers must define uniqueness/coexistence rules.

Examples:

- HTTP `(verb,path)` usually requires uniqueness or an explicitly ordered route family;
- CLI command names usually require uniqueness;
- tests naturally permit many unique `(owner,selector)` keys;
- event handlers intentionally permit many targets for one event key.

These are registry semantics, not method-dispatch semantics. A registration conflict does not create or remove a Telos route.

## 8. Runtime invocation

A heterogeneous framework registry may eventually erase concrete `S`/`C` for storage. Erasure occurs only at a specified checked boundary. The compile-time registration product retains the canonical target and exact contract used to build the adapter.

This avoids the common dynamic-framework pattern:

```text
reflect method
→ inspect strings
→ guess parameter mapping
→ invoke with Object[]/Any
→ discover mismatch at runtime
```

and replaces it with:

```text
canonical CallableTarget<S,C>
→ validate framework adapter against C::Arguments/C::Result
→ freeze registration
→ runtime lookup
→ checked/typed adapter activation
```

## 9. Why registration is distinct from interception

`@route`, `@command`, `@test`, and `@handles` do not need to wrap normal calls to their methods. They need discoverability and a separate framework entry path. Treating them as interceptors would impose runtime overhead on ordinary direct calls and conflate two different capabilities.

The attribute model therefore keeps registration orthogonal to layout and dynamic behavior.

## 10. Case conclusions

Typed registration gives Telos the ergonomics associated with annotation-heavy frameworks while retaining explicit declarations, static signatures, stable callable identity, and auditable checked boundaries.
