# Layout and implementation attributes

Status: **candidate normative specification for Telos NEXT**, 2026-11-19.

Semantic ownership: `LayoutDerive`, hidden state, physical storage adapters, implementation transforms, pending-body provision, and the data/class representation boundary.

## 1. Layout is not surface synthesis

A layout attribute may change how an existing declaration is represented or executed. It does not change what declarations exist.

The allowed products are:

- hidden class state;
- a physical representation for existing logical storage;
- a typed wrapper around an existing implementation;
- a typed body for an existing bodyless callable;
- derivation-support metadata consumed by an independently authorized derivation.

Disallowed products include new methods, route arms, getters, setters, fields, data components, associated types, trait conformances or superclasses.

## 2. Evaluation

`LayoutDerive` is an ordinary user-implementable trait with compiler-recognized staging:

```telos
trait LayoutDerive<S, Target> |= Attribute {
  derive(
    _ target: Target,
    _ context: LayoutContext<S, Target>,
  ) -> LayoutPlan<Target>
}
```

The compiler executes the selected `derive` witness during declaration formation in a deterministic attribute evaluator. The hook is not a normal runtime send and is not a `const` trait requirement.

Ordinary helper functions may be called only when they are admissible in that evaluator. Runtime I/O, clock reads, random values, mutable global state and runtime object identity cannot decide layout.

## 3. Hidden state

`reserve<T>(#key)` creates implementation storage belonging to one exact attribute application.

```telos
data lazy()
impl Attribute for lazy {}

impl<S, G, T> LayoutDerive<S, GetterTarget<S, G, T>> for lazy
  where G |= ArmOf<S>
{
  derive(_ target: GetterTarget<S, G, T>, _ context: LayoutContext<S, GetterTarget<S, G, T>>)
    -> LayoutPlan<GetterTarget<S, G, T>>
  {
    context.reserve<lazyState<T>>(#state)
    context.finish
  }
}
```

The compiler admits `reserve` only when the target carries `StatefulLayoutTarget<S>`. Identity-bearing class instances are the primary case.

### Slot semantics

A slot:

- is not in `S::Surface`;
- has no source selector;
- cannot witness a trait requirement;
- is excluded from user field reflection;
- is excluded from equality/hash derivation unless another spec explicitly treats its **logical projection**, never its physical bytes, as part of semantics;
- is GC-traced according to `T` when materialized;
- may be optimized away when semantically unobservable.

## 4. Data restriction

Data objects are allocation-identity-free and their declared components are complete semantic state. Therefore a layout attribute on data cannot add receiver-local mutable side state.

Valid data layout work is representational:

```telos
data header(
  @bits(width: 3) flags: Int,
  @bits(width: 5) mode: Int,
) deriving Eq, Hash
```

The bits attribute may pack the existing logical values into shared machine storage. It may not add a hidden mutable cache whose identity distinguishes otherwise equal `header` values.

**ATTR-DATA-REPRESENTATION-ONLY.** Data layout attributes may change physical representation only when component projection, exact type, construction, equality, hashing, pattern matching and reflection remain representation-independent.

## 5. Storage representation adapters

A representation attribute uses `StorageRepresentation<T>` rather than rewriting a property's source type:

```telos
trait StorageRepresentation<T> {
  type Physical
  initialize(_ logical: T) -> Self::Physical
  read(_ cell: StorageCell<Self::Physical>) -> T
  write(_ cell: StorageCell<Self::Physical>, _ value: T) -> Void
}
```

Examples include:

- `@weak` storing a weak handle while exposing `Option<T>`;
- `@atomic` storing a machine atomic while exposing `Int` or another `AtomicRepresentable` type;
- `@bits(width: n)` storing a bit slice while exposing an integer/enum logical value;
- endian-aware foreign-memory fields;
- compressed/encrypted backing when the representation contract preserves the declared logical semantics.

Representation adapters are validated for one existing `StorageTarget<S,T>`. A second adapter that claims the same target is a conflict.

## 6. Implementation transforms

Implementation transforms wrap an existing callable contract:

```telos
trait ImplementationTransform<S, C>
  where C |= ArmOf<S>
{
  invoke(_ invocation: ImplementationInvocation<S, C>) -> C::Result
}
```

The wrapper gets exact `C::Arguments` and must return exact `C::Result`. `proceed` has the same contract.

This supports:

- lazy getter caching;
- validation/normalization around an existing setter;
- read/write tracking;
- memoization when the exact argument pack satisfies required constraints;
- tracing that should be part of the implementation rather than generic proxy-style interception.

Because the wrapper is indexed by one exact declared arm, it works for labeled arguments and route arms without an open variadic closure forwarding feature.

## 7. Pending implementation provision

A body provider may fill only a bodyless declaration already present in the structural surface.

```telos
class settings {
  @config(key: "DATABASE_URL")
  databaseUrl -> String
}
```

Before the attribute runs, the compiler has already created:

```text
selector       databaseUrl
arguments      Pack<>
result         String
visibility     source-declared/default visibility
owner          settings
callable arm   canonical ArmId
body state     pending
```

The attribute receives `PendingCallableTarget<settings, C>` and may call `context.provide(...)` with an `ImplementationBody<settings,C>`.

An attribute cannot call `provide` for a selector that has no declaration.

### Why bodyless declarations matter

This preserves the static API and makes documentation/tooling honest. A reader can see that `databaseUrl -> String` exists even without knowing the `@config` implementation mechanism. Removing the attribute leaves a missing-body diagnostic rather than silently deleting the method from the type.

## 8. Body and effect correctness

A transformed/provided body is checked exactly as an ordinary implementation of the declared arm would be checked.

It must respect:

- exact selector/arm identity;
- generic bounds;
- argument and result types;
- declared raises/effects;
- access rules;
- final/intrinsic restrictions;
- static-call metadata where relevant;
- route-set monotonicity/coherence.

An attribute cannot hide a new checked error by placing it in a wrapper. If retry/transaction infrastructure can raise another error, that error must already be admitted by the target contract or be handled internally.

## 9. Final and intrinsic members

`final` prevents replacement in ordinary inheritance/conformance terms. Whether an implementation transform may wrap a final member is a separate mediation decision. This proposal follows the accepted dispatch model: finality is not itself an interception bypass.

Compiler-owned intrinsic semantics may forbid implementation transformation when their owning spec says the implementation is semantically fixed. `LayoutContext.transform` rejects such a target.

## 10. Example: normalized property

```telos
data trimmed()
impl Attribute for trimmed {}

data trimSetter<S, W>(
  callable: CallableTarget<S, W>,
) where W |= ArmOf<S>

impl<S, W> ImplementationTransform<S, W> for trimSetter<S, W>
  where W |= ArmOf<S>,
        W::Arguments == Pack<String>
{
  invoke(_ invocation: ImplementationInvocation<S, W>) -> W::Result {
    let value = invocation.arguments.0.trim
    invocation.proceed(with: (value,))
  }
}

impl<S, G, W> LayoutDerive<S, MutablePropertyTarget<S, G, W, String>> for trimmed
  where G |= ArmOf<S>, W |= ArmOf<S>
{
  derive(
    _ target: MutablePropertyTarget<S, G, W, String>,
    _ context: LayoutContext<S, MutablePropertyTarget<S, G, W, String>>,
  ) -> LayoutPlan<MutablePropertyTarget<S, G, W, String>> {
    context.transform(target.setter, using: trimSetter<S, W>(target.setter))
    context.finish
  }
}
```

Usage:

```telos
class user {
  @trimmed
  mut displayName: String = ""
}
```

No setter was synthesized by `@trimmed`; the mutable property declaration already owns it.

## 11. Layout invariants

| ID | Rule |
|---|---|
| ATTR-LAYOUT-NO-SURFACE | layout planning never creates public/member surface |
| ATTR-LAYOUT-STATE-EVIDENCE | hidden mutable receiver state requires `StatefulLayoutTarget` evidence |
| ATTR-DATA-REPRESENTATION-ONLY | data layout preserves complete component-defined semantics |
| ATTR-STORAGE-LOGICAL-TYPE | physical representation never changes the declared logical type |
| ATTR-STORAGE-EXCLUSIVE | one storage target has at most one physical representation owner |
| ATTR-TRANSFORM-CONTRACT | an implementation transform preserves exact C arguments/result |
| ATTR-PROVIDE-PENDING | body provision requires an existing pending declaration |
| ATTR-BODY-CHECKED | provided/transformed bodies obey ordinary callable correctness rules |
