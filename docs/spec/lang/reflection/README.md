# Reflection

Status: **authoritative index for Telos NEXT**, accepted 2026-11-16; structural reflection relocated/reconciled 2026-11-30.

Reflection is a projection of existing semantic identities and runtime state. It
does not define a second type relation, dispatch system, module identity, or
authority model.

## Canonical documents

| Question | Owner |
|---|---|
| What are the public type-form classifiers? | [Type forms and reified type values](../typing/type-values.md) |
| How are semantic types, routes, surfaces and executable methods reified? | [Runtime typing reflection](runtime-typing.md) |
| How are descriptor representations canonicalized and fingerprinted? | [Descriptor canonicalization](descriptor-canonicalization.md) |
| What can a viewer observe and what does descriptor/capability possession authorize? | [Reflection authority](authority.md) |
| What metadata values and live module/package/project handles exist? | [Reflection metadata and live handles](metadata.md) |
| How are Product/Sum classification and viewer-scoped structural shape reflected? | [Structural reflection](structural.md) |
| What are selectors, routes and callable capabilities? | [Dispatch](../dispatch/README.md) |

The November 16 P3 consolidation audit is retained as historical implementation context. Canonicalization and reflection authority are now owned directly by the authoritative documents above.

## Core laws

- **REFL-PROJECTION.** Reflection observes semantic objects; it does not create
  alternate identities for them.
- **REFL-IDENTITY-AUTHORITY.** Authority may restrict observation, but it does
  not alter semantic identity.
- **REFL-CACHE-NOT-AUTHORITY.** Interning or caching metadata never grants
  permission to observe data unavailable to the current viewer.
- **REFL-DESCRIPTOR-NOT-CLASS.** A `TypeDescriptor` is not the same thing as
  the live runtime class used for dispatch.
- **REFL-CONTRACT-VS-HANDLE.** Immutable route/type descriptors and executable
  method handles are distinct concepts even when they refer to the same
  behavior.
