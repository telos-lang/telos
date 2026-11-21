# Layout and implementation attributes

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: hidden physical state, storage representation, existing-body
transformation and pending-body provision.

## 1. Separate authorities

Layout and implementation are adjacent phases but distinct capabilities:

```text
LayoutDerive
  reserve hidden state
  select physical storage representation

ImplementationDerive
  wrap an existing body
  supply one already-declared pending body
```

An attribute may implement both. `LayoutDerive` alone cannot replace
executable behavior.

## 2. Layout uses nominal hosts

```telos
trait LayoutDerive<R, Target> {
  deriveLayout(
    _ target: Target,
    _ context: LayoutContext<R, Target>,
  ) -> Unit
}
```

`R` is the nominal representation owner, not a protocol/viewer surface.

The compiler executes this exact protocol requirement during declaration
formation in a deterministic restricted evaluator. It is ordinary Telos
method syntax, not a general source-level `const` requirement.

Runtime I/O, random values, clocks and runtime object identity cannot decide a
published layout.

## 3. Hidden class state

The compiler issues the layout context for the exact nominal target. The
declaration transaction checks whether that target can own hidden mutable
state and whether a representation names existing logical storage. Generic
intrinsic marker traits for these checks are deferred.

A slot:

- has no selector;
- is not a source field/component;
- is absent from behavioral surfaces;
- cannot satisfy a trait requirement;
- is excluded from ordinary field/component reflection;
- has GC semantics determined by `T`;
- may be optimized or virtualized when unobservable.

This supports caches, locks, reactive nodes and breaker state without a global
receiver-keyed side table.

## 4. Data restriction

Data values are allocation-identity-free and their declared components are
complete semantic state.

A data layout attribute may replace physical backing of an existing component,
but may not reserve identity-sensitive receiver-local state.

Component placement itself is the small parser/AST completion specified by
[syntax-and-migration.md](syntax-and-migration.md).

Example candidate syntax:

```telos
data packet (
  @bits(3)
  flags: Int,

  @bits(5)
  mode: Int,
) deriving (Eq, Hash)
```

The physical representation may change. `flags` and `mode` remain the
logical components used by construction, decomposition, equality/hash and
reflection.

## 5. Storage representation

```telos
trait StorageRepresentation<T> {
  type Physical

  initialize(_ logical: T) -> Self::Physical
  read(_ cell: StorageCell<Self::Physical>) -> T
  write(_ cell: StorageCell<Self::Physical>, _ value: T) -> Unit
}
```

A representation changes physical backing only. The source-level logical type
remains `T`.

Typical uses include:

- weak handles behind `Option<T>`;
- atomic storage behind an `AtomicRepresentable` value;
- fixed-width integer storage;
- endian-aware foreign-memory lanes;
- transparent compressed/encrypted representations whose logical projection is
  exact.

One exact `StorageTarget<R,T>` or `DataComponentTarget<R,T>` has at most one
representation owner. A component hook passes its issued component target to
`LayoutContext.representComponent`; it does not convert the component to a
class-field storage target. Both operations require the target issued to the
current hook.

## 6. Implementation derivation

```telos
trait ImplementationDerive<R, Target> {
  deriveImplementation(
    _ target: Target,
    _ context: ImplementationContext<R, Target>,
  ) -> Unit
}
```

Implementation derivation runs after layout and compiler-owned nominal
derivation.

General callable transforms preserve:

```telos
A: CompletePack<Type>
Out
```

through `ImplementationInvocation<R,A,Out>`.

Property transforms use specialized APIs:

```telos
trait GetterImplementationTransform<R, T> {
  invoke(_ invocation: GetterImplementationInvocation<R, T>) -> T
}

trait SetterImplementationTransform<R, T> {
  invoke(_ invocation: SetterImplementationInvocation<R, T>) -> Unit
}
```

This avoids treating an abstract complete Pack as a tuple merely to recover a
setter value.

## 7. Pending body provision

Current source syntax already admits a declaration-only signature:

```telos
class settings {
  @config("DATABASE_URL")
  databaseUrl -> String
}
```

Current concrete-class compilation would normally reject this because no body
exists.

The provider extension defers that rejection only after unique provider
preflight. The compiler then exposes a `PendingGetterTarget<settings,String>`
to the attached attribute.

Before provider execution, the declaration already has:

```text
selector       databaseUrl
nominal owner  settings
shape          Getter
result         String
visibility     source declaration
body state     pending-provider obligation
```

Exactly one provider must satisfy the obligation in the same declaration
transaction.

For ordinary methods the target is
`PendingCallableTarget<R,A,Out>`, preserving the declaration's complete
argument Pack/result.

## 8. Body correctness

A provided or transformed body is checked as an implementation of the same
canonical declaration.

It must preserve:

- nominal owner/declaration identity;
- selector and declaration route identity;
- generic binders/bounds;
- declared argument Pack and result;
- access and finality rules;
- intrinsic restrictions;
- route-set coherence/monotonicity;
- separate static-call eligibility when relevant.

Current Telos runtime errors remain ordinary runtime semantics. This proposal
does not invent a typed raises/effect row.

## 9. Final and intrinsic operations

Accepted dispatch semantics make `final` a replacement restriction, not an
automatic mediation bypass.

An implementation transform may wrap a final declaration only where the
ordinary semantic owner permits mediation/transformation.

A compiler-owned intrinsic whose semantics are fixed by its owner is not
transformable; `ImplementationContext` rejects such a target.

## 10. Example: normalized setter

```telos
data trimmed()
impl Attribute for trimmed {}

data trimSetter<R>()

impl<R> SetterImplementationTransform<R, String> for trimSetter<R> {
  invoke(
    _ invocation: SetterImplementationInvocation<R, String>
  ) -> Unit {
    invocation.proceed(with: invocation.value.trim)
  }
}

impl<R>
  ImplementationDerive<R, MutablePropertyTarget<R, String>>
  for trimmed
{
  deriveImplementation(
    _ target: MutablePropertyTarget<R, String>,
    _ context: ImplementationContext<R, MutablePropertyTarget<R, String>>,
  ) -> Unit {
    context.transformSetter(
      target.setter,
      using: trimSetter<R>(),
    )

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

The property declaration already owns getter/setter surface. `@trimmed`
changes only setter implementation.

## 11. Layout/implementation invariants

| ID | Rule |
|---|---|
| ATTR-LAYOUT-NOMINAL | physical layout is owned by nominal host R, never a structural caller surface |
| ATTR-LAYOUT-NO-SURFACE | layout planning never creates public/member surface |
| ATTR-LAYOUT-STATE-EVIDENCE | hidden mutable state requires compiler target evidence |
| ATTR-DATA-REPRESENTATION-ONLY | data layout preserves component-complete value semantics |
| ATTR-STORAGE-LOGICAL-TYPE | physical representation does not change logical source type |
| ATTR-STORAGE-EXCLUSIVE | one exact logical storage target has one representation owner |
| ATTR-IMPLEMENTATION-SEPARATE | layout authority does not imply body-transform/provider authority |
| ATTR-TRANSFORM-CONTRACT | transforms preserve the canonical declaration Pack/result |
| ATTR-PROVIDE-PENDING | provider consumes a compiler-created pending declaration target |
| ATTR-PROVIDE-EXACTLY-ONE | one pending callable has exactly one successful provider |
| ATTR-BODY-CHECKED | transformed/provided bodies obey ordinary callable rules |
