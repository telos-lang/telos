//! Source-language, compiler, ADT, and vertical integration tests.
//!
//! This is a semantic submodule of the unified `core` integration binary.
//! Files are grouped by language responsibility while retaining focused test
//! filtering through their module paths.

use super::vm_support;

#[path = "algebraic_data/associated_gc.rs"]
mod algebraic_data_associated_gc;
#[path = "algebraic_data/associated_reification.rs"]
mod algebraic_data_associated_reification;
#[path = "algebraic_data/associated_runtime.rs"]
mod algebraic_data_associated_runtime;
#[path = "algebraic_data/behavior.rs"]
mod algebraic_data_behavior;
#[path = "algebraic_data/conformance.rs"]
mod algebraic_data_conformance;
#[path = "algebraic_data/construction_primitives.rs"]
mod algebraic_data_construction_primitives;
#[path = "algebraic_data/execution.rs"]
mod algebraic_data_execution;
#[path = "algebraic_data/gc.rs"]
mod algebraic_data_gc;
#[path = "algebraic_data/gc_scenarios.rs"]
mod algebraic_data_gc_scenarios;
#[path = "algebraic_data/pattern_context.rs"]
mod algebraic_data_pattern_context;
#[path = "algebraic_data/scenarios.rs"]
mod algebraic_data_scenarios;
#[path = "compiler/associated_lowering.rs"]
mod compiler_associated_lowering;
#[path = "compiler/lowering.rs"]
mod compiler_lowering;
#[path = "compiler/lowering_scenarios.rs"]
mod compiler_lowering_scenarios;
#[path = "compiler/runtime_intrinsic_entry_domain.rs"]
mod compiler_runtime_intrinsic_entry_domain;
#[path = "compiler/runtime_intrinsics.rs"]
mod compiler_runtime_intrinsics;

#[path = "abstract_classes.rs"]
mod abstract_classes;
#[path = "associated_traits.rs"]
mod associated_traits;
#[path = "chars.rs"]
mod chars;
#[path = "conditional_conformance.rs"]
mod conditional_conformance;
#[path = "checked_throw.rs"]
mod checked_throw;
#[path = "data_e2e.rs"]
mod data_e2e;
#[path = "data_runtime.rs"]
mod data_runtime;
#[path = "derived_conformance.rs"]
mod derived_conformance;
#[path = "field_lifecycle.rs"]
mod field_lifecycle;
#[path = "rest_activation.rs"]
mod rest_activation;
#[path = "sum_trait_defaults.rs"]
mod sum_trait_defaults;
#[path = "generic_conformance.rs"]
mod generic_conformance;
#[path = "inherent_impl.rs"]
mod inherent_impl;
#[path = "iteration.rs"]
mod iteration;
#[path = "maps.rs"]
mod maps;
#[path = "native_decline.rs"]
mod native_decline;
#[path = "numeric_values.rs"]
mod numeric_values;
#[path = "option.rs"]
mod option;
#[path = "protocol_types.rs"]
mod protocol_types;
#[path = "range_last_option.rs"]
mod range_last_option;
#[path = "specialization_conformance.rs"]
mod specialization_conformance;
#[path = "strings_text_model.rs"]
mod strings_text_model;
#[path = "error_recipes.rs"]
mod error_recipes;
#[path = "traits.rs"]
mod traits;
#[path = "type_form_runtime.rs"]
mod type_form_runtime;

#[path = "typed_interception.rs"]
mod typed_interception;
