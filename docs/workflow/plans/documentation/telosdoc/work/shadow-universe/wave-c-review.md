# Wave C shadow audit

## Scope

`wave-c/` mirrors the first-wave dispatch/callable/reflection source files. `wave-c.patch` is the normalized diff against current production source.

## Non-comment source changes

Automated patch filtering found exactly the ratified precision corrections:

```diff
- type Source: Intercepted<S>
+ type Source |= ArmOf<S>

- selector -> Selector { self.message.selector }
+ selector -> Site::Sel { Site::Sel }

- native message -> Message<Selector, Site::Arguments, Site::Result>
+ native message -> Message<Site::Sel, Site::Arguments, Site::Result>

- selector -> Selector { _site.selector }
+ selector -> Site::Sel { Site::Sel }

- message -> Message<Selector, Site::Arguments, Site::Result> { _site.message }
+ message -> Message<Site::Sel, Site::Arguments, Site::Result> { _site.message }

- native selector -> Selector
+ native selector -> Option<Selector>

- native pattern -> SelectorPattern
+ native pattern -> Option<SelectorPattern>
```

These corrections follow the accepted typed-dispatch/interception model and observed Family runtime behavior.

## Resolved drift

`TypeDescriptor.structural(viewedFrom:)` was previously recorded as missing, but current Universe source now exposes the canonical viewer-scoped structural projection. The shadow documents the live member rather than staging an addition.

## Deliberately unstaged gaps

### SelectorPattern canonical helpers

The source still lacks canonical helpers such as `SelectorPattern.parse`, `exactly`, `setters`, `subscriptSetters`, and `everything`. Runtime `Selector.parse` even points pattern input at the unavailable `SelectorPattern.parse`.

The shadow does not invent bodies or native declarations for those missing operations. They remain explicit implementation work.

### `intrinsic trait` syntax

Compiler-derived dispatch evidence remains temporarily spelled ordinary `trait` because the parser does not yet support the ratified intrinsic/sealed source spelling. The shadow documents the no-user-conformance rule but does not introduce syntax the parser cannot accept.

### `DispatchSide::Class` terminology

The associated-family model distinguishes associated `::` dispatch from ordinary dot dispatch on a class object. The shadow leaves the enum spelling unchanged until that naming/model question is ratified.

## Documentation improvements captured

- Selector identity excludes parameter/result types and route identity.
- SelectorPattern is described as a domain over exact selectors, not a wildcard selector itself.
- Message is documented as the caller-visible typed invocation contract.
- Function is the erased/common runtime callable base.
- Method/BoundMethod are frozen exact implementation capabilities.
- Family/UnboundFamily/AssociatedFamily are live operation capabilities with distinct receiver/associated semantics.
- Protocol/dispatch evidence entry points teach the public model before proof machinery.
- Invocation and Transformation preserve caller-site versus selected-arm/source-arm precision.
- TypeDescriptor, TypeShape, Type/TypeForm, and runtime class are explicitly distinct.
- Reflection docs omit interning/pool/authority-token representation detail.

## Promotion requirements

Before applying the Wave C patch:

1. implement the Family optional result types through native-surface/runtime signatures;
2. align compiler/typechecker handling with `Site::Sel` projections and `MappedArmOf.Source |= ArmOf<S>`;
3. implement or deliberately revise the missing SelectorPattern canonical surface;
4. decide/implement the sealed intrinsic-trait source representation;
5. run callable/dispatch/reflection conformance tests and Telosdoc link/render checks;
6. refresh the shadow against current production source immediately before migration.