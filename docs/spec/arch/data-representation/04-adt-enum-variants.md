# Runtime sum and variant representation

Sources: `telos-core/src/{adt.rs,heap/adt.rs,vm/adt.rs}`.

The runtime registry distinguishes root declarations (RuntimeEnumId),
semantic VariantId mapped to RuntimeVariantId, and exact applied root
types mapped to RuntimeSumSpecializationId. Root descriptors retain root
class, representation and variant IDs. Variant descriptors retain exact
semantic variant identity, root ID, discriminant, shape, payload arity,
optional layout, behavior class and optional singleton value.

`VM::construct_variant_value_with_specialization` dispatches on the
root's certified representation:

- General: checks payload arity; a singleton uses AdtSingleton, optionally
  with specialization; a non-nullary case uses AdtCaseObject and packed
  ProductStorage, retaining the optional specialization.
- NativeOption: validates the native bound variant IDs and arity; None
  uses the immediate None representation, Some wraps the underlying Value.
- NativeBool: validates the native true/false variant IDs and zero payload,
  then returns an immediate Bool.

The VM registry interns sum specialization by root ID and exact runtime
type. IDs and discriminants are local runtime coordinates; portable
artifacts need semantic identities and relocation. GC traces case payloads
via layout offsets. Source variant syntax, root contracts, visibility,
and match completeness are governed by [sum semantics](../../lang/product/sums-and-variants.md).
