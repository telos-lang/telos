# Nominal data runtime descriptors

Sources: `telos-core/src/data.rs`, `heap/data.rs`, `vm/data.rs`,
`vm/attribute.rs`, `compiler/lib/data_decl.rs` and
`modules/semantic_lowering.rs` (paths relative to telos-core/src unless
already qualified).

A declaration is represented by semantic owner and canonical
`DataComponentId` values; runtime behavior is associated with a class.
`RuntimeDataRegistry` interns concrete descriptors by declaration and
optional exact runtime type. `RuntimeDataDescriptor` retains behavior class,
layout, exact type, optional declaration-ordinal to specialization-slot map
and optional represented-slot recipes.

`VM::register_data_from_spec` registers declaration schema.
`construct_data_from_spec` binds the exported exact type and applies
the argument-to-component permutation. The mapping validates arity,
bounds and uniqueness. Ordinary `construct_data_value` checks layout
arity; zero components use an immediate DataSingleton descriptor ID,
otherwise DataObject holds descriptor ID and ProductStorage.

`get_data_component` maps the declaration coordinate to the physical
specialization slot. It rejects direct loads for represented components;
`vm/attribute.rs` owns represented-data build/read callback entry and
physical layout composition. Logical observation cannot bypass those
gateways. A slot-only declaration is not made a public projection by
the physical presence of its storage.

Source-level constructor admission, projection authority and generated
getter rules belong to [product semantics](../../lang/product/README.md).
Do not derive their rules from the private layout representation.
