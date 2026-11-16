# Compile-time forwarding

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This document owns source-level `forward T to member` synthesis. Runtime
`Invocation.forward(to:)` and `Transformation.forward(to:)` are mediation
redirect operations owned by [interception.md](interception.md) and
[transformers.md](transformers.md), and their authority rule is owned by
[authority.md](authority.md).

## 1. Compile-time forward

Compile-time delegation:

```telos
class LoggingRenderer {
  private let target: Renderer
  forward Renderer to target
}
```

For `forward S to member`:

1. `member` has a type whose surface is a subtype of `S`;
2. for each required routable extension entry of `S` not declared by the
   forwarding class, the compiler emits a real proven-send method;
3. symbolic rest requirements emit symbolic/generic forwarding stubs rather
   than infinite expansion;
4. optional entries are forwarded only when the member proves them required;
5. reserved root selectors are never generated;
6. direct class declarations win over forwarded entries; an inherited entry
   is a conflict (FORWARD-INHERITED-CONFLICT);
7. conflicting forward sources for one selector are a compile error unless the
   class declares the selector itself.

- **FORWARD-PROVEN.** Generated forwarding bodies are proven sends, never
  Dynamic reflection.
- **FORWARD-ROOT-LOCAL.** Reserved root operations stay on the forwarding object.
- **FORWARD-ROUTE.** Multi-arm forwarding uses ordinary route-set semantics.
- **FORWARD-FINAL.** A forward may target a final implementation; finality does
  not prevent mediation/delegation.
- **FORWARD-MEMBER-STATIC.** Step 1 needs a proven static subtype: a member
  whose static type is `Dynamic` (or reaches `S` only through a checked
  conversion) is a compile error, because every generated body must be a
  proven send (FORWARD-PROVEN).
- **FORWARD-INHERITED-CONFLICT.** A forwarded entry whose selector the class
  inherits from a superclass is a compile error unless the class declares the
  selector itself. A forward never silently overrides an inherited
  implementation; a class that declares it is checked by ordinary override
  rules.
- **FORWARD-SURFACE.** The forwarding class surface includes its declared plus
  successfully forwarded entries.

## 2. Relationship to runtime forwarding

Compile-time forwarding generates ordinary proven-send stubs and participates
in class surface formation. It is not the runtime mediation continuation API,
does not acquire hidden proxy-target authority, and does not alter selector or
route-set semantics.
