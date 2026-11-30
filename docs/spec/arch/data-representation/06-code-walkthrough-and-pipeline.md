# Product compilation and materialization pipeline

Source-reviewed pipeline, not an execution trace or proof of full
source/artifact parity.

1. Semantic analysis assigns declarations, constructors, components and
   exact type identities. The product language owners determine admission.
2. `telos-core/src/modules/semantic_lowering.rs` projects checked
   construction products: `build_data_construction_spec_with_info`,
   `static_data_argument_mapping`, `project_anonymous_products`,
   and runtime type roots. Missing constructor metadata and wrong
   component identity are explicit failure paths with regression tests.
3. The compiler consumes the products in `compiler/lib/data_decl.rs`,
   `enum_decl.rs` and product lowering/optimization.
4. VM data registration and construction use `vm/data.rs`; sum
   construction uses `vm/adt.rs`; anonymous finalizers live in
   `product/mod.rs`. The VM binds runtime type/shape/layout registries
   and constructs immediate or heap-backed values.
5. Physical representation uses `ProductStorage` and the appropriate
   descriptor. Logical observation and represented-slot callbacks
   remain separate from raw word access. GC follows `heap/trace.rs`.

Example implementation seams, not normative source-syntax examples:

| Product | Construction owner | Result |
|---|---|---|
| Nominal two-component data | `construct_data_from_spec` | DataObject with exact descriptor |
| Nullary nominal data | `construct_data_value` | DataSingleton |
| General nonempty variant | `construct_variant_value_with_specialization` | AdtCaseObject |
| Native Option Some | same variant gateway | wrapped Value |
| Anonymous Record | `finish_record` or `finish_record_from_spec` | canonical key layout or EmptyRecord |
| Anonymous Pack | `finish_pack` or `finish_pack_from_spec` | Pack root or EmptyPack |

Current source regressions include
`static_data_component_mapping_tracks_ids_and_rejects_unrepresented_expansions`
and `static_data_mapping_rejects_wrong_constructor_owner_and_component_identity`
in semantic_lowering.rs; represented data parity regressions live in
`telos-core/tests/core/modules/attribute_representation.rs`.
No fresh test execution is asserted.
