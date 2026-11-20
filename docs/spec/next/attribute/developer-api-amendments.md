# Attribute developer API amendments

Status: **candidate normative amendment for Telos NEXT**, revised 2026-11-20.

This document corrects the staging model of the developer API in
[../attributes/developer-api.md](../attributes/developer-api.md).

## 1. Hooks return `Unit`

Public `LayoutPlan`, `ImplementationPlan`, `RegistrationPlan`, and
`DynamicPlan` values are unnecessary in the source-facing API.

The compiler-owned declaration transaction is the plan.

The privileged protocols should therefore be shaped as ordinary methods that
record effects through their scoped context and return `Unit`:

```telos
trait LayoutDerive<R, Target> {
  deriveLayout(
    _ target: Target,
    _ context: LayoutContext<R, Target>,
  ) -> Unit
}

trait ImplementationDerive<R, Target> {
  deriveImplementation(
    _ target: Target,
    _ context: ImplementationContext<R, Target>,
  ) -> Unit
}

trait RegistrationDerive<Target> {
  register(
    _ target: Target,
    _ context: RegistrationContext<Target>,
  ) -> Unit
}

trait DynamicBehavior<R, Target> {
  bind(
    _ target: Target,
    _ context: DynamicContext<R, Target>,
  ) -> Unit
}
```

Class-wide dynamic behavior follows the same rule.

There is no public `context.finish`.

## 2. Context calls are compiler effects

Representative contexts are:

```telos
native primitive class AttributeContext is Object {
  native reject(_ message: String) -> Never
}

native primitive class LayoutContext<R, Target> is AttributeContext {
  native reserve<T>(_ key: Symbol) -> LayoutSlot<R, T>
    where Target |= StatefulLayoutTarget<R>

  native represent<T, Rep>(
    _ storage: StorageTarget<R, T>,
    using representation: Rep,
  ) -> Unit
    where Target |= StorageLayoutTarget<R, T>,
          Rep |= StorageRepresentation<T>
}

native primitive class DynamicContext<R, Target> is AttributeContext {
  native layout<T>(_ key: Symbol) -> DynamicLayoutSlot<R, T>

  native intercept<I>(_ interceptor: I) -> Unit
    where I |= DeclarationIntercept<R>
}
```

These declarations describe capability surfaces. Their operations are valid
only when invoked on a compiler-issued context during the exact privileged
hook. They are not general runtime APIs and are not `const native`
operations.

## 3. Capability authority is nominal and unforgeable

A user-defined object exposing a method named `reserve`, `publish`, or
`intercept` receives no privilege.

Authority derives from:

```text
exact compiler-known protocol
+
compiler-created target
+
compiler-issued context identity
+
current attribute application identity
+
current declaration transaction
```

Target/context constructors remain internal.

## 4. Transactional effect IR

A compiler implementation may normalize context calls to an internal effect
set such as:

```text
ReserveSlot
RepresentStorage
TransformImplementation
ProvideImplementation
PublishRegistration
InstallInterceptor
Reject
```

This IR is not a Telos metaprogramming API.

Hooks cannot request arbitrary AST/source mutation, add selectors, add route
arms, add fields/components, change generic binders, or synthesize nominal
conformance.

## 5. Own-slot rule

A later phase may access only hidden layout reserved by the same exact
attribute application.

The effective slot identity is conceptually:

```text
(declaration identity, attribute application ordinal, local key)
```

so two applications may both use `#state` without collision.

## 6. Persisted runtime payloads

Values passed to `transform`, `provide`, `publish`, or `intercept`
must be safely materializable from the static elaboration result.

The normal pattern is immutable `data` configuration:

```telos
data retryIntercept(
  every: Duration,
  maximum: Int,
)
```

Mutable runtime state belongs in ordinary runtime objects or hidden layout,
not in an identity-bearing object constructed during static elaboration.

Escaping compile-time closures are not a general persistence mechanism.

## 7. Example

```telos
data retry(
  every: Duration,
  maximum: Int,
)
impl Attribute for retry {}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for retry
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    if self.every <= Duration.nanoseconds(0) {
      context.reject("retry interval must be positive")
    }

    if self.maximum < 1 {
      context.reject("retry maximum must be positive")
    }

    context.intercept(
      retryIntercept(
        every: self.every,
        maximum: self.maximum,
      )
    )
  }
}
```

The validation and immutable policy construction occur during declaration
elaboration. The resulting interceptor executes at runtime.

## 8. Invariants

| ID | Rule |
|---|---|
| ATTR-API-UNIT-HOOKS | source-facing privileged hooks record effects and return `Unit` |
| ATTR-API-NO-PUBLIC-PLAN | compiler transaction plans are not user values |
| ATTR-API-CAPABILITY-EFFECT | context operations are scoped compiler effects, not ordinary `const native` calls |
| ATTR-API-UNFORGEABLE | source cannot fabricate target/context authority |
| ATTR-API-MATERIALIZABLE | persisted transforms/providers/registrations/interceptors are materializable from static elaboration |
