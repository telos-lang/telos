# `final` members

Status: ratified within the future proposal on 2026-11-04.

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
- **FIN-HAS-BODY.** A final member must have a body. `final` on a trait
  requirement is a compile error.
- **FIN-NO-REDEFINE.** These are compile errors:
  - a subclass declares a selector that a superclass marks final;
  - an `impl` block declares a selector that the conformed trait, or any of its
    elaborated supertraits, marks final.

  Combined `impl A + B for C` blocks are checked per split conformance.
- **FIN-FORWARD.** `forward T to m` stubs may route to a final member of `m`'s
  type. That's allowed because forwarding reaches the final implementation
  unchanged.
- **FIN-NOT-INTERCEPTED.** Proxy synthesis never routes a final member through
  an interceptor or transformer. The stub sends it straight to the target, and
  surface maps leave it unchanged (SURF-MAP-SKIPS), so its route stays
  accurate. See [typed-interception.md](typed-interception.md).
- **FIN-SURFACE.** Final members are ordinary entries of `T::Surface`, flagged
  in the row (SURF-ENTRY-FINAL).
  - `SurfaceEntry` carries `isFinal: Bool` ([reflection.md](reflection.md))
    so that runtime proxy synthesis can apply FIN-NOT-INTERCEPTED.
  - Protocol forms cannot declare `final`. Finality is a property of an
    implementation, not of required behavior.
- **FIN-DISPATCH.** A send that statically resolves to a final member may bind
  directly, without a dispatch lookup. On `any Tr` receivers, final provided
  members bind without a conformance lookup.
- **FIN-ORDER.** `final` precedes `native` and `const`, as in
  `final native raise() -> Never` and `final const arity -> Int`.

## Out of scope

`final` on classes. Non-inheritable classes already cover closing a hierarchy.
