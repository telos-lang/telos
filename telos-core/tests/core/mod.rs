#![allow(clippy::result_large_err)]
//! Unified core integration tests.
//!
//! Modules are grouped by semantic responsibility. Runtime tests consume
//! compiler output; they do not recreate semantic match proofs.

#[path = "../support/vm.rs"]
mod vm_support;

#[path = "typing_integration/mod.rs"]
mod typing_integration;

#[path = "typed_dispatch/mod.rs"]
mod typed_dispatch;

#[path = "language/mod.rs"]
mod language;

#[path = "../native_adt_runtime.rs"]
mod native_adt_runtime;

#[path = "compiler/semantic_boundary.rs"]
mod compiler_semantic_boundary;
#[path = "modules/attribute_artifact_equivalence.rs"]
mod modules_attribute_artifact_equivalence;
#[path = "modules/attribute_forwarding.rs"]
mod modules_attribute_forwarding;
#[path = "modules/attribute_representation.rs"]
mod modules_attribute_representation;
#[path = "modules/canonical_artifact.rs"]
mod modules_canonical_artifact;
#[path = "modules/compile.rs"]
mod modules_compile;
#[path = "modules/concurrency_artifact.rs"]
mod modules_concurrency_artifact;
#[path = "modules/runtime_intrinsic_entry_domain_hostile_artifact.rs"]
mod modules_entry_domain_hostile_artifact;
#[path = "modules/executable_serialization.rs"]
mod modules_executable_serialization;
#[path = "modules/linking.rs"]
mod modules_linking;
#[path = "modules/measure_probes.rs"]
mod modules_measure_probes;
#[path = "modules/package_acceptance.rs"]
mod modules_package_acceptance;
#[path = "modules/package_artifact.rs"]
mod modules_package_artifact;
#[path = "modules/package_chain.rs"]
mod modules_package_chain;
#[path = "modules/package_chain_matrix.rs"]
mod modules_package_chain_matrix;
#[path = "modules/package_chain_support.rs"]
mod modules_package_chain_support;
#[path = "modules/package_documentation.rs"]
mod modules_package_documentation;
#[path = "modules/package_info.rs"]
mod modules_package_info;
#[path = "modules/parity.rs"]
mod modules_parity;
#[path = "modules/parse_package.rs"]
mod modules_parse_package;
#[path = "modules/plan_parity.rs"]
mod modules_plan_parity;
#[path = "modules/project_reflection.rs"]
mod modules_project_reflection;
#[path = "modules/range_qualification.rs"]
mod modules_range_qualification;
#[path = "modules/reflection.rs"]
mod modules_reflection;
#[path = "modules/slotmap_package.rs"]
mod modules_slotmap_package;
#[path = "modules/static_callable_artifact.rs"]
mod modules_static_callable_artifact;
#[path = "modules/telogue_project.rs"]
mod modules_telogue_project;
#[path = "modules/tuple_artifacts.rs"]
mod modules_tuple_artifacts;
#[path = "modules/universe.rs"]
mod modules_universe;
#[path = "modules/universe_artifact_store.rs"]
mod modules_universe_artifact_store;
#[path = "native/contracts.rs"]
mod native_surface_contracts;
#[path = "object_model/invariants.rs"]
mod object_model_invariants;
#[path = "reflection/reflection.rs"]
mod reflection;
#[path = "reflection/census.rs"]
mod reflection_census;
#[path = "reflection/conformance.rs"]
mod reflection_conformance;
#[path = "reflection/type_metadata.rs"]
mod type_metadata_invariants;

#[path = "compiler/attribute_staging.rs"]
mod compiler_attribute_staging;
#[path = "compiler/case_trait_dispatch.rs"]
mod compiler_case_trait_dispatch;
#[path = "compiler/case_trait_not_equal.rs"]
mod compiler_case_trait_not_equal;
#[path = "compiler/contract_metadata.rs"]
mod compiler_contract_metadata;
#[path = "compiler/declaration_dispatch.rs"]
mod compiler_declaration_dispatch;
#[path = "compiler/product_optimization.rs"]
mod compiler_product_optimization;
#[path = "compiler/static_const.rs"]
mod compiler_static_const;
#[path = "collections/array.rs"]
mod core_array;
#[path = "collections/bag.rs"]
mod core_bag;
#[path = "collections/bijection.rs"]
mod core_bijection;
#[path = "collections/buffer.rs"]
mod core_buffer;
#[path = "collections/contract.rs"]
mod core_collections;
#[path = "collections/indexed_dict.rs"]
mod core_indexed_dict;
#[path = "collections/interval.rs"]
mod core_interval;
#[path = "collections/iteration_constructors.rs"]
mod core_iteration_constructors;
#[path = "collections/mutable_bag.rs"]
mod core_mutable_bag;
#[path = "collections/ordered_set.rs"]
mod core_ordered_set;
#[path = "collections/outgoing_packs.rs"]
mod core_outgoing_packs;
#[path = "collections/outgoing_packs_completion.rs"]
mod core_outgoing_packs_completion;
#[path = "collections/persistent_hash.rs"]
mod core_persistent_hash;
#[path = "collections/range_map.rs"]
mod core_range_map;
#[path = "collections/retained_order.rs"]
mod core_retained_order;
#[path = "collections/slice.rs"]
mod core_slice;
#[path = "collections/symbol_selector.rs"]
mod core_symbol_selector;
#[path = "collections/vector.rs"]
mod core_vector;
#[path = "execution/artifact_side_tables.rs"]
mod execution_artifact_side_tables;
#[path = "execution/binding_init.rs"]
mod execution_binding_init;
#[path = "execution/compiler_authority.rs"]
mod execution_compiler_authority;
#[path = "execution/depth_limits.rs"]
mod execution_depth_limits;
#[path = "execution/existential_runtime.rs"]
mod execution_existential_runtime;
#[path = "execution/family_runtime.rs"]
mod execution_family_runtime;
#[path = "execution/impl_witness_environment.rs"]
mod execution_impl_witness_environment;
#[path = "execution/repair_regressions.rs"]
mod execution_repair_regressions;
#[path = "execution/send_arity.rs"]
mod execution_send_arity;
#[path = "execution/static_const.rs"]
mod execution_static_const;
#[path = "collections/list_capacity.rs"]
mod list_capacity;
#[path = "memory/gc.rs"]
mod memory_gc;
#[path = "memory/pack_gc.rs"]
mod memory_pack_gc;
#[path = "modules/runtime.rs"]
mod modules_runtime;
#[path = "observability/disassembly.rs"]
mod observability_disassembly;
#[path = "observability/super_disassembly.rs"]
mod observability_super_disassembly;
#[path = "collections/record_field_keys.rs"]
mod record_field_keys;
#[path = "repl/immutability.rs"]
mod repl_immutability;
#[path = "repl/session.rs"]
mod repl_session;
#[path = "repl/source_maps.rs"]
mod repl_source_maps;

#[path = "audit_probes/mod.rs"]
mod audit_probes;
#[path = "vm_execution_control.rs"]
mod vm_execution_control;

#[test]
#[cfg(feature = "test-timings")]
#[ignore = "enable in T7 after runtime image lands"]
fn image_instances_do_not_recompile_universe() {
    // Filled in with structural assertions once the runtime image is implemented.
}
