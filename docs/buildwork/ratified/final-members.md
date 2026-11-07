# `final` members

Status: ratified within the future proposal on 2026-11-04. `final intrinsic` and
`final intrinsic native` added on 2026-11-06.

`final` marks a member whose implementation cannot be replaced: not by a
subclass, not by a trait conformance, and not by an interceptor.

```telos
trait Error {
  message -> String
  cause -> Option<AnyError> = None
  final native raise() -> Never
}
```

## Rules

- **FIN-TARGETS.** `final` may modify an instance or class-side method of a
  class, or a *provided* member of a trait. A provided member is one with a
  body, including a `native` body.
- **FIN-HAS-BODY.** A final member must have a body, except a bodyless `final intrinsic`
  member (FIN-INTRINSIC). `final` on a trait requirement is a compile error.
- **FIN-NO-REDEFINE.** These are compile errors:
  - a subclass declares a selector that a superclass marks final;
  - an `impl` block declares a selector that the conformed trait, or any of its
    elaborated supertraits, marks final.

  Combined `impl A + B for C` blocks are checked per split conformance.
- **FIN-FORWARD.** `forward T to m` stubs may route to a final member of `m`'s
  type. That's allowed because forwarding reaches the final implementation
  unchanged.
- **FIN-NOT-INTERCEPTED / FIN-TARGET-EFFECTIVE.** A proxy checks finality against the exact target's effective entry in the current target-send world and bypasses the handler for final behavior. A nominal, protocol, existential or structural view cannot erase finality (FIN-VIEW-CANNOT-ERASE). Direct bindings and cached policy obey WORLD-CACHE.
- **FIN-TRANSFORM-PRESERVES.** A transforming proxy is constructed only if every target-final route is preserved identically by its mapped route. Reject construction otherwise. Later worlds must preserve this obligation or publication fails (FIN-PROXY-WORLD).
- **FIN-SURFACE.** Final members other than bodyless `final intrinsic` members
  (FIN-INTRINSIC-ABSENT) are ordinary entries of `T::Surface`, flagged in the row
  (SURF-ENTRY-FINAL).
  - `SurfaceEntry` carries `isFinal: Bool` ([reflection.md](reflection.md)) for visible surface information; it is not the authority for exact target finality.
  - Protocol forms cannot declare `final`. Finality is a property of an
    implementation, not of required behavior.
- **FIN-ROUTE-SET.** `final` marks every arm of a route set or none, and a final set
  admits no new arm (ROUTE-FINAL-UNIFORM, [route-sets.md](route-sets.md)).
- **FIN-DISPATCH.** A send that statically resolves to a final member may bind
  directly, without a dispatch lookup. On `any Tr` receivers, final provided
  members bind without a conformance lookup.
- **FIN-WORLD.** Finality is immutable within one published `DispatchWorld`.
  A candidate world that would add or shadow an existing final entry is
  rejected before publication.
- **FIN-DIRECT-WORLD.** Direct binding/devirtualization is valid only under
  the world assumptions that proved it. Mutable dev/REPL execution guards or
  deoptimizes the binding before it can run against another world.
- **FIN-RELOAD-BODY.** Reloading an owner-authored final body publishes a new
  world with a new implementation; it never mutates the old world's entry or
  permits a same-world override.
- **FIN-ORDER.** `final` comes first, then `const`, the implementation modifiers and
  `primitive`, as in `final native raise() -> Never`, `final const arity -> Int`,
  `final const intrinsic ===(_ other: Any) -> Bool` and
  `final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily`.

## `final intrinsic` members

Three members are compiler-owned operations, and all three are declared in source. `is` and
`===` are language operations with no runtime method. `>>` on a class object also has a
runtime route.

```telos
native primitive class Any {
  /// `x is T` and `x is not T`. Runs a certified membership plan (TDR-0103).
  final const intrinsic is<B>(_ target: TestOf<B>) -> Bool

  /// `x === y`. Total over every pair of values (VALUE-EGAL).
  final const intrinsic ===(_ other: Any) -> Bool
}

native primitive class Behavior is Object {
  /// `C >> pattern`. Folded and refined for static operands, otherwise a runtime
  /// snapshot (BEH-SHIFT-REFINE, [families.md](families.md)).
  final const intrinsic native >>(_ pattern: SelectorPattern) -> AnyMethodFamily
}
```

- **FIN-INTRINSIC.** On a method, `intrinsic` means the compiler owns the operator form:
  its lowering, typing and folding at the call site. It is legal only with `final` in
  `universe`, and only for the three members above. The compiler recognizes the declaration,
  not the spelling. A bodyless instance `intrinsic` method must be `final`.
- **FIN-INTRINSIC-NATIVE.** `intrinsic` says who owns the operator form, and `native` says a
  runtime body exists, so the two may combine on these members.
  - `intrinsic` alone declares a facade with no runtime method: `is` and `===`.
  - `intrinsic native` adds a runtime route: `>>`. Its surface entry, `Method`, callable
    references, `perform` and `Dynamic` sends use that route, and its `Method` reports
    `ImplementationKind::Native`.
  - `primitive` still requires `native`, and `>>` isn't `primitive`, since
    its capture isn't irreducible.
- **FIN-INTRINSIC-AGREE.** The operator form and the runtime route of an `intrinsic native`
  member produce the same value for the same operands. The operator form may have a more
  precise static type.
- **FIN-INTRINSIC-OWNER.** `Behavior#>>` is reserved only within its owner, through
  FIN-NO-REDEFINE, so a class-side `Self.>>(_)` is a compile error. `>>(_)` on other classes
  is unrelated, as in `Int#>>`, because their instances aren't class objects. A send with a
  non-class or `Dynamic` receiver stays an ordinary send.

The next four rules apply to the bodyless members, `is` and `===`.

- **FIN-INTRINSIC-ABSENT.** The member has no method-table selector, `Method`, `Family`,
  callable reference or `T::Surface` entry.
  - `forward` and `Proxy` never stub it, so `p === p` compares the proxy itself.
  - `Responds<#===(_)>` never holds, and `respondsTo` and `understands` answer `false`.
  - This is an exception to reflective totality (P3), as TDR-0103 already makes for `is`.
- **FIN-INTRINSIC-RESERVED.** Its exact selector can't be declared in any form (class,
  `data`, trait, impl or protocol), on the instance or class side, including in `universe`.
  This widens FIN-NO-REDEFINE, since class objects also descend from `Any`. Other shapes
  stay free, such as `is(expected:)` and `Goals.is(_, _)`.
- **FIN-INTRINSIC-NO-SEND.** `x.is(T)`, `x.===(y)` and `&Any#===(_)` are compile errors that
  name the operator, including on a `Dynamic` receiver. A closure replaces a reference.
  `perform(#===(_), y)` is a terminal miss and reaches ordinary dNU, which can't change what
  the operator answers.
- **FIN-INTRINSIC-TYPING.** `x === y` types as `Bool` with no dispatch lookup, for operands of
  any type, including a bare type parameter, `any Tr` and `Dynamic`. `is` keeps the typing in
  `docs/specs/typing/type-tests.md`.

Each member justifies itself against P2. `is` takes a type form or `TestOf<B>` on its right
and has one membership authority. `===` can't be written in Telos, and VALUE-EGAL needs one
total answer that no class or proxy can change. `>>` gives a static class and pattern a typed
constant result that no ordinary signature can express. Final alone would permit folding, but
not the refined type.

`<=>` is not in this group. Its selector name is fixed, but it is an ordinary, overridable
send (ORD-SELECTOR, [core-traits.md](core-traits.md)).

A closure stands in for a reference to `===` or `is`: `|x| obj === x`, or `&t.admits(_)` for a
`TestOf<B>` value. `&Shape.>>(_)` is a real reference, through the runtime route.

## Proposed amendments if adopted

| Target | Change |
|---|---|
| TDR-0103 | `Object.is` becomes `Any#is`. `===` becomes a second facade. A method can no longer be declared with the selector `is(_)`. |
| `docs/specs/typing/type-tests.md:1467` | **Reversal.** §29 allows a user `is(_ other: Dynamic)`. Its example moves to another selector, since `s.is(x)` and `s is T` could otherwise disagree. `:60`, `:2079`, `:2109` and `:2121` name `Any`. `:1453` drops the override wording. |
| `docs/specs/source-declarations.md:19-24` | `intrinsic` and `native` may combine on a `final` method in `universe` (FIN-INTRINSIC-NATIVE). The canonical order adds `final` first and places `intrinsic` before `native`. Every other declaration keeps one implementation modifier. |
| `docs/specs/source-declarations.md:284-288` | The explicit facade designation is bodyless `final intrinsic`, with `Any#is` and `Any#===` as its only members. |
| `docs/specs/callables/reflection.md:121-157` | `Behavior >> spec` is `final const intrinsic native`, not ordinary overridable dispatch. See [families.md](families.md). |
| [class-tower.md](class-tower.md) | VALUE-EGAL states non-overriding through this section. The surface split lists `is` and `===` separately. |
| [surfaces.md](surfaces.md), [typed-interception.md](typed-interception.md) | `is` and `===` have no entry, so neither is a final or sacred entry. `>>` has an ordinary final entry. |

## Implementation

`is` and `===` land with step 2, because `Any` is `intrinsic data` until then. Until that step,
the `is` facade stays on `Object`. `>>` lands with step 8.

| Location | Work |
|---|---|
| `packages/universe/src/object/object.telos:47`, `:96-98` | Move both declarations to `Any`. |
| `telos-semantic/src/checker/context.rs:184-190` | Recognize the facade by declaration instead of the hard-coded `Object` owner. |
| `telos-semantic/src/checker/expression.rs:5518` | `BinaryOp::Same` stops resolving a selector (FIN-INTRINSIC-TYPING). |
| `telos-core/src/universe/primitives.rs:118`, `telos-core/src/primitive/object.rs:220-227` | Remove the `===(_)` primitive. `Bytecode::Same` stays the only execution path. |
| `telos-semantic/src/const_native.rs:101` | Key constant evaluation of `===` on the operator, not a callable. |
| `telos-core/src/compiler/lib/class_decl.rs:486-491` | Reserve both selectors from the facades, and drop the `universe` exemption. |
| `telos-ast/src/parser.rs:4811`, `:4853` | Accept `intrinsic native` under FIN-INTRINSIC-NATIVE, in that order. Every other pair still raises `modifier.duplicate_implementation`. |
| `telos-ast/src/ast.rs`, `telos-core/src/compiler/lib/class_decl.rs:28-29` | Carry a separate intrinsic flag next to `ImplementationKind::Native`, so `skips_bodyless_member` still installs the `>>` route. |
| `packages/universe/src/object/behavior.telos:28` | Redeclare `>>` as `final const intrinsic native`. |
| `telos-semantic/src/checker/expression.rs:5502` | BEH-SHIFT-REFINE on a class-object receiver. |
| `telos-semantic/src/const_native.rs` | Register a static implementation for `Behavior#>>`, which `const native` requires. |
| `telos-core/src/primitive/class.rs:87-135` | BEH-SHIFT-PATTERN-ONLY: remove Symbol sniffing and the `Method` result. |
| `artifacts/universe.telosc` | Regenerate. |

## To confirm

These come from static reading, and nothing has been run.

| Finding | Source |
|---|---|
| The `catch` status looks stale: it says handlers still dispatch `is(_)`, but `telos-core`, `telos-semantic` and `telos-cli` contain no such selector string. The handler path wasn't traced. | `docs/specs/typing/type-tests.md:39` |
| No `.telos` source declares a single-slot `is(_)` or sends `.===(` or `#===(`. Test programs embedded in Rust weren't searched. | `packages/`, `examples/` |
| Static evaluation can discharge `is`, which `const` on the facade relies on. The specification permits it, but a narrow search of the evaluator found no support. | `docs/specs/typing/type-tests.md:450`, `telos-semantic/src/static_eval/machine.rs` |
| The checker accepts `const` on an instance `native` member, despite `const.no-static-receiver` in the specification. `Object#===` and `Number#+` already do this. | `docs/specs/source-declarations.md`, `packages/universe/src/scalar/number.telos:11` |
| A constant `MethodFamily` can materialize, since classes exist only after load. | `telos-semantic/src/const_native.rs` |

## Open

- **`ImplementationKind::Intrinsic` and `isIntrinsic`.** `is` and `===` have no `Method`, and
  `>>` reports `Native`, so neither has an inhabitant. Both are removal candidates
  ([methods.md](methods.md)).
- **Proxies over class objects.** FIN-NOT-INTERCEPTED sends `p >> pattern` to the target class,
  so a proxy that keeps this entry exposes that class's full snapshot. A proxy can drop the
  entry with `Omit`, but whether attenuating proxies must do so by default is undecided.
- **The sacred selector set.** `===` leaves it. What remains isn't enumerated in any
  ratified document.

## Out of scope

`final` on classes. Non-inheritable classes already cover closing a hierarchy.
