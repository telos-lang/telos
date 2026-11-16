# `final` members

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This specification owns member finality and the three compiler-owned intrinsic
member forms `Any#is`, `Any#===`, and `Behavior#>>`.

Dispatch, route-set formation, callable capabilities and proxy mediation are
owned by [dispatch](../dispatch/README.md). In particular, finality limits
behavioral replacement; it is not an interception or proxy-bypass mechanism.

## 1. Meaning of `final`

`final` marks an implementation-bearing member whose effective behavior
cannot be replaced or extended by a later inheritance/conformance layer.

```telos
trait Error {
  message -> String
  cause -> Option<AnyError> = None
  final native raise() -> Never
}
```

- **FIN-TARGETS.** `final` may modify an instance or class-side method of a
  class, or a provided member of a trait. A provided trait member has an
  implementation body, including a native implementation.
- **FIN-HAS-BODY.** A final member has an implementation body except for the
  explicitly bodyless `final intrinsic` facade forms defined below.
  `final` on an ordinary trait requirement is a compile error.
- **FIN-NO-REDEFINE.** A subclass or applicable conformance cannot declare,
  shadow, specialize, add a disjoint arm to, or otherwise change the effective
  selector route set of an inherited final member.
- **FIN-ROUTE-SET.** Finality applies uniformly to the whole effective route
  set for one selector. A final route set admits no later arm additions.
- **FIN-FORWARD.** Compile-time forwarding may target final behavior because
  forwarding does not redefine the target implementation.
- **FIN-ORDER.** Canonical modifier order places `final` before `const`,
  implementation modifiers and `primitive`.

These rules are formation rules. They do not change the type of an already
formed protocol row.

## 2. Finality is not structural surface identity

Finality belongs to implementations/declarations.

It is not part of protocol row equality or subtyping.

A visible final implementation remains an ordinary surface entry when the
operation has an ordinary routed entry. Reflection may report finality as
metadata.

- **FIN-SURFACE-METADATA.** `SurfaceEntry.isFinal`,
  `Method.isFinal`, and equivalent descriptors are reflective metadata.
- **FIN-NOT-PROTOCOL-MODIFIER.** Protocol forms cannot declare `final`.
- **FIN-NOT-ROW-IDENTITY.** Two structural callable contracts do not become
  different protocol types merely because one implementation is final.
- **FIN-NOT-MAP-EXCEPTION.** Uniform argument/result surface mapping does not
  skip an entry because its current implementation is final.

See [surfaces.md](../dispatch/surfaces.md).

## 3. Finality does not bypass mediation

A final implementation can still be observed through an interceptor,
transformer, forwarding object, or capability boundary when the corresponding
selector is exposed by that boundary.

- **FIN-MEDIATION.** A non-reserved final selector reaches an applicable proxy
  interceptor or transformer exactly like a non-final selector.
- **FIN-NO-TARGET-BYPASS.** Runtime proxy dispatch does not inspect target
  finality and bypass a handler.
- **FIN-NO-TRANSFORM-PRESERVATION-RULE.** A transforming proxy does not need to
  preserve final routes identically merely because the source implementation
  is final. The transformed surface is governed by ordinary uniform mapping
  and route-set admission.
- **FIN-NO-PROXY-WORLD-OBLIGATION.** Existing proxies impose no special
  finality-preservation rule on later dispatch-world publication.
- **FIN-CAPABILITY.** Capability attenuation is secure by generated stub shape.
  Final target methods omitted from the attenuated surface remain unreachable.

These rules supersede the former `FIN-NOT-INTERCEPTED`,
`FIN-TARGET-EFFECTIVE`, `FIN-TRANSFORM-PRESERVES`,
`FIN-VIEW-CANNOT-ERASE`, and `FIN-PROXY-WORLD` rules.

See [typed interception](../dispatch/typed-interception.md).

## 4. Direct binding and devirtualization

Finality can justify direct binding only when the compiler has enough receiver
representation information to prove that the final nominal implementation is
the implementation the send would otherwise reach.

- **FIN-DIRECT-NOMINAL.** A statically exact nominal receiver may permit direct
  binding to a final implementation.
- **FIN-DIRECT-NO-STRUCTURAL-BYPASS.** A protocol, existential, structural,
  proxy, attenuated capability, or other mediated receiver does not become
  directly bindable merely because an underlying or reflected declaration is
  final.
- **FIN-DIRECT-WORLD.** Direct binding is valid only under the dispatch-world
  assumptions that proved it. Mutable dev/REPL execution guards or
  deoptimizes the binding before it runs against an incompatible world.
- **FIN-RELOAD-BODY.** Reloading an owner-authored final body may publish a new
  world with a replacement body for that same declaration identity when the
  reload model permits it. It does not authorize another owner to override the
  member in one effective world.

Finality therefore closes the replacement lattice without creating an
interception escape hatch.

## 5. World admission

Within a published dispatch world, finality is immutable metadata of the
effective declaration/route set.

A candidate world is rejected if ordinary inheritance/conformance formation
would add, shadow, specialize, or otherwise replace an already-final effective
selector in a way forbidden by this specification.

- **FIN-WORLD.** Final replacement constraints are checked before world
  publication.
- **FIN-WORLD-NO-MEDIATION-POLICY.** World admission does not encode proxy
  bypass or transformer-preservation policy for final entries.

The generic world rules remain those of
[route-sets.md](../dispatch/route-sets.md).

## 6. Compiler-owned intrinsic members

Three source declarations use `final intrinsic` semantics:

```telos
native primitive class Any {
  /// `x is T` and `x is not T`.
  final const intrinsic is<B>(_ target: TestOf<B>) -> Bool

  /// Total semantic exactness.
  final const intrinsic ===(_ other: Any) -> Bool
}

native primitive class Behavior is Object {
  /// Typed/snapshot family acquisition.
  final const intrinsic native >>(
    _ pattern: SelectorPattern
  ) -> AnyMethodFamily
}
```

`intrinsic` says the compiler owns an operator/syntax form and its typing or
folding. `native` independently says that an ordinary runtime route exists.

- **FIN-INTRINSIC.** On a member, `intrinsic` is legal only for
  compiler-owned operations explicitly named by an owning language
  specification. The three forms above are the current set.
- **FIN-INTRINSIC-NATIVE.** `intrinsic native` is legal when the compiler owns
  the operator form and a runtime route also exists.
- **FIN-INTRINSIC-AGREE.** An intrinsic operator form and its runtime route,
  when both exist, produce semantically equal results for the same operands.
  The operator form may retain a more precise static type.

### 6.1 `is` and `===` are bodyless facades

`is` and `===` have no ordinary runtime Method.

They therefore have no:

- method-table selector entry;
- `Method` or `DynamicMethod`;
- `Family` or callable-reference capability;
- ordinary `T::Surface` entry;
- proxy/forward stub.

- **FIN-INTRINSIC-ABSENT.** Bodyless intrinsic facades are absent from ordinary
  routed surface/reflection.
- **FIN-INTRINSIC-RESERVED.** Their compiler-owned operator selector forms
  cannot be redeclared as ordinary members in a way that would make the
  operator and an ordinary send disagree.
- **FIN-INTRINSIC-NO-SEND.** Source forms attempting to treat these operator
  facades as ordinary member sends/references are compile errors. A Dynamic
  send with the corresponding ordinary selector does not become the operator;
  absent an actual routed declaration it is a terminal ordinary selector miss.
- **FIN-INTRINSIC-TYPING.** `x === y` has type `Bool` for operands of any
  type. `x is T` follows the language type-test specification.
- **FIN-INTRINSIC-PROXY-SELF.** Because no proxy stub exists for either
  operation, both operators observe the proxy/capability value itself.

The exact semantic equality relation of `===` is owned by
[Values](values.md) and [Class Tower](class-tower.md).

### 6.2 `Behavior#>>` has a runtime route

`Behavior#>>` is different: it is `intrinsic native`.

It therefore has an ordinary final runtime route and participates in:

- the Behavior surface;
- `Method` reflection;
- callable references;
- ordinary/Dynamic sends;
- proxy mediation when the exposed proxy surface includes that selector.

Its intrinsic operator form may fold/refine a static Behavior + pattern into a
more precise `MethodFamily` type.

- **FIN-SHIFT-RUNTIME.** `Behavior#>>` has one ordinary runtime Method route.
- **FIN-SHIFT-TYPED.** Static operator typing/refinement follows
  [typed-callables.md](../dispatch/typed-callables.md).
- **FIN-SHIFT-FINAL.** Subclasses cannot replace the `Behavior#>>` route.
- **FIN-SHIFT-MEDIATED.** Finality does not prevent a proxy exposing that
  selector from mediating the call.

## 7. Relationship to the reserved root surface

The routed reserved `Any` selector set is defined exclusively by
[surfaces.md](../dispatch/surfaces.md).

`is` and `===` are not in that routed set because they have no surface
entry.

`Behavior#>>` is not an `Any` root selector. It is ordinary Behavior
behavior, although its declaration is final and intrinsic-native.

- **FIN-ROOT-OWNERSHIP.** This document does not create additional proxy-sacred
  selectors.
- **FIN-NO-SACRED-SET.** There is no open-ended "sacred selector" mechanism.
  Root-reserved behavior is the closed set owned by the surface specification.

## 8. Diagnostics

The compiler should distinguish:

| Condition | Diagnostic class |
|---|---|
| subclass/conformance changes a final effective selector | final-member replacement error |
| `final` on bodyless ordinary requirement | final-member requires implementation |
| mixed final/non-final arms in one effective route set | route-set finality error |
| ordinary declaration attempts a reserved bodyless intrinsic operator form | intrinsic-reserved declaration error |
| source attempts ordinary send/reference syntax for bodyless `is`/`===` | intrinsic operator misuse |
| proxy/interceptor handles a final member | valid; no diagnostic |

## 9. Invariants

| ID | Statement |
|---|---|
| FIN-TARGETS | final applies only to implementation-bearing member forms, plus designated intrinsic facades |
| FIN-HAS-BODY | ordinary final members have implementations |
| FIN-NO-REDEFINE | inheritance/conformance cannot replace or extend final effective behavior |
| FIN-ROUTE-SET | finality is uniform over one effective selector route set |
| FIN-SURFACE-METADATA | finality is reflective metadata, not protocol row identity |
| FIN-MEDIATION | final non-reserved behavior remains interceptable/transformable |
| FIN-DIRECT-NOMINAL | direct binding requires receiver representation proof |
| FIN-DIRECT-NO-STRUCTURAL-BYPASS | structural/proxy typing never grants a finality bypass |
| FIN-WORLD | final replacement constraints are checked before world publication |
| FIN-INTRINSIC-ABSENT | bodyless intrinsic facades have no routed surface entry |
| FIN-INTRINSIC-NATIVE | an intrinsic operator may also own a runtime native route |
| FIN-INTRINSIC-PROXY-SELF | bodyless intrinsic operations observe the proxy itself |
| FIN-SHIFT-MEDIATED | Behavior#>> remains mediable despite finality |
| FIN-NO-SACRED-SET | root-reserved selectors are the closed set owned by surfaces.md |
