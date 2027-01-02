//! Program materialization: populates VM runtime structures from a CompiledProgram.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{ModuleObject, Object, RuntimeExportRef};
use crate::modules::compile::CompiledProgram;
use crate::modules::linkage::{BindingRef, CompileBindings, RuntimeLinkedRead};
use crate::modules::registry::ModuleRecord;
use crate::vm::{RuntimeRoots, VM};
use std::collections::HashMap;
use std::sync::Arc;
use telos_common::identity::BUILTIN_UNIVERSE;
use telos_modules::LinkedReadSpec;

fn remap_runtime_type_ref(runtime_type: crate::typing::RuntimeTypeRef, pool_id: crate::typing::MetadataPoolId) -> crate::typing::RuntimeTypeRef {
    match runtime_type {
        crate::typing::RuntimeTypeRef::Base { node, .. } => crate::typing::RuntimeTypeRef::Base { pool: pool_id, node },
        crate::typing::RuntimeTypeRef::Overlay(id) => crate::typing::RuntimeTypeRef::Overlay(id),
    }
}

fn remap_runtime_type_recipe(recipe: crate::typing::RuntimeTypeRecipe, pool_id: crate::typing::MetadataPoolId) -> crate::typing::RuntimeTypeRecipe {
    match recipe {
        crate::typing::RuntimeTypeRecipe::Closed(runtime_type) => crate::typing::RuntimeTypeRecipe::Closed(remap_runtime_type_ref(runtime_type, pool_id)),
        crate::typing::RuntimeTypeRecipe::Template(runtime_type) => crate::typing::RuntimeTypeRecipe::Template(remap_runtime_type_ref(runtime_type, pool_id)),
    }
}

fn remap_runtime_bindings(
    bindings: &mut Box<[(telos_type_meta::StableTypeParameterRef, crate::typing::RuntimeTypeRecipe)]>,
    pool_id: crate::typing::MetadataPoolId,
) {
    *bindings = bindings
        .iter()
        .map(|(parameter, recipe)| (parameter.clone(), remap_runtime_type_recipe(*recipe, pool_id)))
        .collect();
}

fn remap_runtime_conformance_slots(slots: &mut Box<[crate::typing::RuntimeConformanceSlotRecipe]>, pool_id: crate::typing::MetadataPoolId) {
    for slot in slots.iter_mut() {
        remap_runtime_conformance_slot(slot, pool_id);
    }
}

fn remap_runtime_conformance_slot(slot: &mut crate::typing::RuntimeConformanceSlotRecipe, pool_id: crate::typing::MetadataPoolId) {
    match slot {
        crate::typing::RuntimeConformanceSlotRecipe::Selection { nested_slots, .. } => {
            remap_runtime_indexed_conformance_slots(nested_slots, pool_id);
        }
        crate::typing::RuntimeConformanceSlotRecipe::DerivedConditional {
            type_bindings, nested_slots, ..
        } => {
            remap_runtime_bindings(type_bindings, pool_id);
            remap_runtime_indexed_conformance_slots(nested_slots, pool_id);
        }
        crate::typing::RuntimeConformanceSlotRecipe::Forwarded(_) | crate::typing::RuntimeConformanceSlotRecipe::Packed(_) => {}
    }
}

fn remap_runtime_indexed_conformance_slots(slots: &mut Box<[(u16, crate::typing::RuntimeConformanceSlotRecipe)]>, pool_id: crate::typing::MetadataPoolId) {
    for (_, slot) in slots.iter_mut() {
        remap_runtime_conformance_slot(slot, pool_id);
    }
}

fn remap_call_environment_recipe(recipe: &mut Arc<crate::typing::RuntimeCallEnvironmentRecipe>, pool_id: crate::typing::MetadataPoolId) {
    let recipe = Arc::make_mut(recipe);
    remap_runtime_bindings(&mut recipe.bindings, pool_id);
    remap_runtime_conformance_slots(&mut recipe.conformance_slots, pool_id);
}

fn remap_trait_invocation(spec: &mut crate::modules::semantic_lowering::TraitInvocationSpec, pool_id: crate::typing::MetadataPoolId) {
    remap_runtime_bindings(&mut spec.type_bindings, pool_id);
    if let Some(recipe) = &mut spec.call_environment_recipe {
        remap_call_environment_recipe(recipe, pool_id);
    }
}

fn remap_trait_requirement_invocation(spec: &mut crate::modules::semantic_lowering::TraitRequirementInvocationSpec, pool_id: crate::typing::MetadataPoolId) {
    if let Some(recipe) = &mut spec.call_environment_recipe {
        remap_call_environment_recipe(recipe, pool_id);
    }
}

fn remap_for_requirement(requirement: &mut crate::modules::semantic_lowering::ForIterationRequirementSpec, pool_id: crate::typing::MetadataPoolId) {
    match requirement {
        crate::modules::semantic_lowering::ForIterationRequirementSpec::Selected(spec) => remap_trait_invocation(spec, pool_id),
        crate::modules::semantic_lowering::ForIterationRequirementSpec::Requirement(spec) => remap_trait_requirement_invocation(spec, pool_id),
    }
}

fn remap_data_construction_type_recipe(recipe: crate::typing::RuntimeTypeRecipe, pool_id: crate::typing::MetadataPoolId) -> crate::typing::RuntimeTypeRecipe {
    use crate::typing::{MetadataPoolId, RuntimeTypeRecipe, RuntimeTypeRef};

    match recipe {
        RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base { pool: MetadataPoolId(0), node }) => {
            RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base { pool: pool_id, node })
        }
        RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool: MetadataPoolId(0), node }) => {
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool: pool_id, node })
        }
        // Source-only exact-metadata placeholders are intentionally not
        // remapped. Source execution replaces them from exact_type; portable
        // projection must reject them if the P7 root census missed a type.
        recipe => recipe,
    }
}

fn remap_data_construction(construction: &mut Arc<crate::modules::semantic_lowering::DataConstructionLoweringSpec>, pool_id: crate::typing::MetadataPoolId) {
    let construction = Arc::make_mut(construction);
    construction.type_recipe = remap_data_construction_type_recipe(construction.type_recipe, pool_id);
}

fn remap_variant_construction(
    construction: &mut Arc<crate::modules::semantic_lowering::VariantConstructionLoweringSpec>,
    pool_id: crate::typing::MetadataPoolId,
) {
    let construction = Arc::make_mut(construction);
    construction.type_recipe = remap_data_construction_type_recipe(construction.type_recipe, pool_id);
}

fn remap_static_constant_data_recipes(
    descriptor: &mut Arc<crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor>,
    pool_id: crate::typing::MetadataPoolId,
) {
    use crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor as D;

    fn remap(descriptor: &mut D, pool_id: crate::typing::MetadataPoolId) {
        use crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor as D;

        match descriptor {
            D::Materialized(_) => {}
            D::Sequence { elements, .. } | D::Tuple(elements) => {
                for element in Arc::make_mut(elements) {
                    remap(element, pool_id);
                }
            }
            D::Record(fields) => {
                for (_, field) in Arc::make_mut(fields) {
                    remap(field, pool_id);
                }
            }
            D::LabeledTuple { positionals, labeled } | D::Pack { positionals, labeled } => {
                for element in Arc::make_mut(positionals) {
                    remap(element, pool_id);
                }
                for (_, element) in Arc::make_mut(labeled) {
                    remap(element, pool_id);
                }
            }
            D::Variant { payload, .. } => {
                for element in Arc::make_mut(payload) {
                    remap(element, pool_id);
                }
            }
            D::Data { construction, components, .. } => {
                remap_data_construction(construction, pool_id);
                for component in Arc::make_mut(components) {
                    remap(component, pool_id);
                }
            }
            D::BoundFamily { receiver, .. } => remap(Arc::make_mut(receiver), pool_id),
            D::LayoutSlot { dynamic_type, .. } => {
                if let Some(exact) = dynamic_type {
                    *exact = remap_runtime_type_ref(*exact, pool_id);
                }
            }
            D::TypeValue { recipe, .. } => {
                *recipe = remap_runtime_type_recipe(*recipe, pool_id);
            }
        }
    }

    remap(Arc::make_mut(descriptor), pool_id);
}

fn remap_invocation_target(target: &mut crate::modules::semantic_lowering::ExecutableInvocationTarget, pool_id: crate::typing::MetadataPoolId) {
    if let crate::modules::semantic_lowering::ExecutableInvocationTarget::DataConstructor { construction, .. } = target {
        remap_data_construction(construction, pool_id);
    }
}

fn remap_family_descriptor(descriptor: &mut Arc<crate::modules::semantic_lowering::ExecutableFamilyDescriptor>, pool_id: crate::typing::MetadataPoolId) {
    let descriptor = Arc::make_mut(descriptor);
    for entry in descriptor.entries.iter_mut() {
        match &mut entry.target {
            crate::modules::semantic_lowering::ExecutableFamilyTarget::Behavioral { target } => remap_invocation_target(target, pool_id),
            crate::modules::semantic_lowering::ExecutableFamilyTarget::DataConstructor { construction, .. } => {
                remap_data_construction(construction, pool_id);
            }
            crate::modules::semantic_lowering::ExecutableFamilyTarget::Singleton { construction, .. }
            | crate::modules::semantic_lowering::ExecutableFamilyTarget::VariantConstructor { construction, .. } => {
                if let Some(construction) = construction {
                    remap_variant_construction(construction, pool_id);
                }
            }
            crate::modules::semantic_lowering::ExecutableFamilyTarget::DataComponent { .. } => {}
        }
    }
}

fn remap_family_candidates(candidates: &mut [crate::modules::semantic_lowering::ExecutableFamilyCandidate], pool_id: crate::typing::MetadataPoolId) {
    for candidate in candidates {
        if let Some(target) = &mut candidate.target {
            remap_invocation_target(target, pool_id);
        }
    }
}

fn remap_associated_data_recipes(spec: &mut crate::modules::semantic_lowering::AssociatedLoweringSpec, pool_id: crate::typing::MetadataPoolId) {
    use crate::modules::semantic_lowering::AssociatedLoweringSpec as A;
    match spec {
        A::ConstructData { construction, .. } | A::MakeDataConstructorThunk { construction, .. } => {
            remap_data_construction(construction, pool_id);
        }
        A::InvokeResolvedAssociated { target, .. } | A::MakeResolvedBoundMethod { target } => {
            remap_invocation_target(target, pool_id);
        }
        A::MakeAssociatedFamily { descriptor } => remap_family_descriptor(descriptor, pool_id),
        A::DynamicInvoke { candidates } => remap_family_candidates(candidates, pool_id),
        A::SingletonLoad { construction, .. } | A::ConstructVariant { construction, .. } | A::MakeVariantConstructorThunk { construction, .. } => {
            if let Some(construction) = construction {
                remap_variant_construction(construction, pool_id);
            }
        }
        A::GetDataComponent { .. }
        | A::GetVariantSlot { .. }
        | A::GetTupleSlot { .. }
        | A::GetDataProductSlot { .. }
        | A::LoadCallKeySelector { .. }
        | A::MakeDataComponentThunk { .. } => {}
    }
}

fn remap_callable_reference_data_recipes(spec: &mut crate::modules::semantic_lowering::CallableReferenceLoweringSpec, pool_id: crate::typing::MetadataPoolId) {
    use crate::modules::semantic_lowering::CallableReferenceLoweringSpec as C;
    match spec {
        C::MakeResolvedBoundMethod { target } => remap_invocation_target(target, pool_id),
        C::MakeDataConstructorThunk { construction, .. } => remap_data_construction(construction, pool_id),
        C::MakeAssociatedFamily { descriptor } => remap_family_descriptor(descriptor, pool_id),
        C::MakeVariantConstructorThunk { construction, .. } => {
            if let Some(construction) = construction {
                remap_variant_construction(construction, pool_id);
            }
        }
        C::MakeBoundFamily { result_type, .. } | C::MakeAssumedFamily { result_type, .. } | C::MakeExistentialFamily { result_type, .. } => {
            if let Some(recipe) = result_type {
                *recipe = remap_runtime_type_recipe(*recipe, pool_id);
            }
        }
        C::MakeUnboundFamily { .. } | C::MakeDataComponentThunk { .. } => {}
    }
}

fn remap_family_application_data_recipes(spec: &mut crate::modules::semantic_lowering::FamilyApplicationLoweringSpec, pool_id: crate::typing::MetadataPoolId) {
    use crate::modules::semantic_lowering::FamilyApplicationLoweringSpec as F;
    match spec {
        F::Static { target: Some(target), .. } => remap_invocation_target(target, pool_id),
        F::DynamicPack { candidates, .. } => remap_family_candidates(candidates, pool_id),
        F::Static { target: None, .. } => {}
    }
}

fn remap_executable_pattern_recipes(pattern: &mut crate::modules::semantic_lowering::ExecutablePattern, pool_id: crate::typing::MetadataPoolId) {
    use crate::modules::semantic_lowering::ExecutablePattern as P;
    match pattern {
        P::Wildcard
        | P::Bool(_)
        | P::Char(_)
        | P::Int(_)
        | P::String(_)
        | P::Symbol(_)
        | P::IntRange { .. }
        | P::CharRange { .. }
        | P::SelectorPattern(_)
        | P::Binding { .. } => {}
        P::TypeTest { operation, .. } => match operation {
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Reified(spec) => {
                let spec = Arc::make_mut(spec);
                spec.target = remap_runtime_type_recipe(spec.target, pool_id);
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Surface(spec) => {
                Arc::make_mut(spec).remap_recipes(|recipe| remap_runtime_type_recipe(recipe, pool_id));
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::RuntimeCarrier(spec) => {
                let spec = Arc::make_mut(spec);
                spec.bound = remap_runtime_type_recipe(spec.bound, pool_id);
                if let Some(result_carrier) = &mut spec.result_carrier {
                    *result_carrier = remap_runtime_type_recipe(*result_carrier, pool_id);
                }
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Constant(_)
            | crate::modules::semantic_lowering::TypeTestLoweringOperation::NominalAncestry { .. } => {}
        },
        P::Variant { candidates } => {
            for candidate in candidates.iter_mut() {
                for field in candidate.fields.iter_mut() {
                    remap_executable_pattern_recipes(&mut field.child, pool_id);
                }
            }
        }
        P::Product { membership, fields, .. } => {
            if let Some(spec) = membership {
                let spec = Arc::make_mut(spec);
                spec.target = remap_runtime_type_recipe(spec.target, pool_id);
            }
            for (_, child) in fields.iter_mut() {
                remap_executable_pattern_recipes(child, pool_id);
            }
        }
        P::Or { alternatives } => {
            for alt in alternatives.iter_mut() {
                remap_executable_pattern_recipes(alt, pool_id);
            }
        }
        P::Tuple {
            entries,
            pos_rest,
            lab_rest,
            complete_rest,
        } => {
            for entry in entries.iter_mut() {
                remap_executable_pattern_recipes(&mut entry.child, pool_id);
            }
            for rest in [pos_rest, lab_rest, complete_rest].into_iter().flatten() {
                remap_executable_pattern_recipes(rest, pool_id);
            }
        }
        P::List { elements, rest, .. } => {
            for element in elements.iter_mut() {
                remap_executable_pattern_recipes(element, pool_id);
            }
            if let Some(rest) = rest {
                remap_executable_pattern_recipes(rest, pool_id);
            }
        }
        P::Record { entries, rest } => {
            for (_, child) in entries.iter_mut() {
                remap_executable_pattern_recipes(child, pool_id);
            }
            if let Some(rest) = rest {
                remap_executable_pattern_recipes(rest, pool_id);
            }
        }
        P::Map { entries, .. } => {
            for (_, child) in entries.iter_mut() {
                remap_executable_pattern_recipes(child, pool_id);
            }
        }
    }
}

fn remap_existential_evidence(evidence: &mut super::semantic_lowering::ExistentialEvidenceRecipe, pool_id: crate::typing::MetadataPoolId) {
    for view in &mut evidence.views {
        for slot in view.slots.iter_mut().flatten() {
            remap_runtime_conformance_slot(slot, pool_id);
        }
    }
}

fn remap_lowering_metadata_pool(lowering: &mut crate::modules::semantic_lowering::ModuleLoweringSemantics, pool_id: crate::typing::MetadataPoolId) {
    for spec in lowering.type_form_values.values_mut() {
        match spec {
            crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ReifiedApplication { recipe: Some(recipe), .. }
            | crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ReifiedTypeForm { recipe: Some(recipe) }
            | crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::TypeParameter { recipe: Some(recipe), .. } => {
                *recipe = remap_runtime_type_recipe(*recipe, pool_id);
            }
            _ => {}
        }
    }
    // A packed conditional method can carry type recipes both directly
    // and beneath a default's sibling selection. Relocate them before
    // bytecode capture just like an ordinary call environment.
    for pack in lowering.existential_packs.values_mut() {
        use super::semantic_lowering::ExistentialPackRecipe;
        match &mut pack.recipe {
            ExistentialPackRecipe::Exact(evidence) | ExistentialPackRecipe::Assumed(evidence) | ExistentialPackRecipe::Derived(evidence) => {
                remap_existential_evidence(evidence, pool_id);
            }
            ExistentialPackRecipe::Union { alternatives } => {
                for (_, evidence) in alternatives {
                    remap_existential_evidence(evidence, pool_id);
                }
            }
        }
    }
    for pack in lowering.checked_existential_packs.values_mut() {
        pack.target = remap_runtime_type_recipe(pack.target, pool_id);
    }
    for test in lowering.type_tests.values_mut() {
        match &mut test.operation {
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Reified(spec) => {
                let spec = Arc::make_mut(spec);
                spec.target = remap_runtime_type_recipe(spec.target, pool_id);
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Surface(spec) => {
                Arc::make_mut(spec).remap_recipes(|recipe| remap_runtime_type_recipe(recipe, pool_id));
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::RuntimeCarrier(spec) => {
                let spec = Arc::make_mut(spec);
                spec.bound = remap_runtime_type_recipe(spec.bound, pool_id);
                if let Some(result_carrier) = &mut spec.result_carrier {
                    *result_carrier = remap_runtime_type_recipe(*result_carrier, pool_id);
                }
            }
            _ => {}
        }
    }
    for match_spec in lowering.matches.values_mut() {
        for arm in match_spec.arms.iter_mut() {
            remap_executable_pattern_recipes(&mut arm.pattern, pool_id);
        }
    }
    for site_spec in lowering.pattern_sites.values_mut() {
        remap_executable_pattern_recipes(&mut site_spec.pattern, pool_id);
    }

    for constant in lowering.static_constants.values_mut() {
        if let Some(descriptor) = &mut constant.runtime_descriptor {
            remap_static_constant_data_recipes(descriptor, pool_id);
        }
    }
    for descriptor in lowering.attribute_configurations.values_mut() {
        remap_static_constant_data_recipes(descriptor, pool_id);
    }
    for spec in lowering.attribute_representations.values_mut() {
        remap_static_constant_data_recipes(&mut spec.representation, pool_id);
        remap_attribute_call_evidence(&mut spec.evidence, pool_id);
        spec.physical_type = remap_runtime_type_recipe(spec.physical_type, pool_id);
        remap_runtime_conformance_slot(&mut spec.initialize_witness.recipe, pool_id);
        remap_runtime_conformance_slot(&mut spec.read_witness.recipe, pool_id);
        remap_runtime_conformance_slot(&mut spec.write_witness.recipe, pool_id);
    }
    for chain in lowering.attribute_chains.values_mut().chain(lowering.attribute_publication_chains.values_mut()) {
        chain.rest_arm_pack = chain.rest_arm_pack.map(|recipe| remap_runtime_type_recipe(recipe, pool_id));
        for recipe in Arc::make_mut(&mut chain.forward_recipes).values_mut().flat_map(|recipes| recipes.iter_mut()) {
            remap_call_environment_recipe(&mut recipe.environment, pool_id);
        }
        for mediator in chain.mediators.iter_mut() {
            remap_static_constant_data_recipes(&mut mediator.value, pool_id);
            remap_attribute_call_evidence(&mut mediator.evidence, pool_id);
            remap_runtime_conformance_slot(&mut mediator.witness.recipe, pool_id);
        }
        if let crate::modules::semantic_lowering::AttributeChainBodyLoweringSpec::Provided { body, evidence, witness, .. } = &mut chain.body {
            remap_static_constant_data_recipes(body, pool_id);
            remap_attribute_call_evidence(evidence, pool_id);
            remap_runtime_conformance_slot(&mut witness.recipe, pool_id);
        }
    }
    for registration in lowering.attribute_registrations.iter_mut() {
        remap_static_constant_data_recipes(&mut registration.key, pool_id);
        remap_static_constant_data_recipes(&mut registration.metadata, pool_id);
        remap_attribute_call_evidence(&mut registration.evidence, pool_id);
    }
    for reflection in lowering.declaration_reflections.values_mut() {
        let reflection = Arc::make_mut(reflection);
        for member in reflection.storage_members.iter_mut() {
            member.logical_type = member.logical_type.map(|recipe| remap_runtime_type_recipe(recipe, pool_id));
        }
        for comp in reflection.components.iter_mut() {
            comp.logical_type = comp.logical_type.map(|recipe| remap_runtime_type_recipe(recipe, pool_id));
        }
        for variant in reflection.variants.iter_mut() {
            for comp in variant.components.iter_mut() {
                comp.logical_type = comp.logical_type.map(|recipe| remap_runtime_type_recipe(recipe, pool_id));
            }
        }
    }
    for spec in lowering.anonymous_products.values_mut() {
        let spec = Arc::make_mut(spec);
        spec.type_recipe = remap_runtime_type_recipe(spec.type_recipe, pool_id);
    }
    for spec in lowering.sequence_literals.values_mut() {
        if let Some(recipe) = &mut spec.exact_type {
            *recipe = remap_runtime_type_recipe(*recipe, pool_id);
        }
    }
    for recipe in lowering.block_types.values_mut() {
        *recipe = remap_runtime_type_recipe(*recipe, pool_id);
    }
    for spec in lowering.associated.values_mut() {
        remap_associated_data_recipes(spec, pool_id);
    }
    for spec in lowering.family_applications.values_mut() {
        remap_family_application_data_recipes(spec, pool_id);
    }
    for recipe in lowering.call_environment_recipes.values_mut() {
        remap_call_environment_recipe(recipe, pool_id);
    }
    for recipe in lowering.conditional_call_environment_recipes.values_mut() {
        remap_call_environment_recipe(recipe, pool_id);
    }
    for spec in lowering.conditional_invocations.values_mut() {
        if let Some(recipe) = &mut spec.call_environment_recipe {
            remap_call_environment_recipe(recipe, pool_id);
        }
    }
    for spec in lowering.resolved_invocations.values_mut() {
        remap_invocation_target(&mut spec.target, pool_id);
        if let Some(recipe) = &mut spec.call_environment_recipe {
            remap_call_environment_recipe(recipe, pool_id);
        }
    }
    for spec in lowering.trait_invocations.values_mut() {
        remap_trait_invocation(spec, pool_id);
    }
    for spec in lowering.trait_requirement_invocations.values_mut() {
        remap_trait_requirement_invocation(spec, pool_id);
    }
    for spec in lowering.case_trait_invocations.values_mut() {
        remap_trait_requirement_invocation(&mut spec.invocation, pool_id);
    }
    for spec in lowering.callable_references.values_mut() {
        remap_callable_reference_data_recipes(spec, pool_id);
        match spec {
            crate::modules::semantic_lowering::CallableReferenceLoweringSpec::MakeBoundFamily {
                conditional_members,
                trait_invocation,
                pattern_trait_invocations,
                pattern_assumed_invocations,
                ..
            }
            | crate::modules::semantic_lowering::CallableReferenceLoweringSpec::MakeUnboundFamily {
                conditional_members,
                trait_invocation,
                pattern_trait_invocations,
                pattern_assumed_invocations,
                ..
            } => {
                for member in conditional_members.iter_mut() {
                    if let Some(recipe) = &mut member.call_environment_recipe {
                        remap_call_environment_recipe(recipe, pool_id);
                    }
                }
                if let Some(invocation) = trait_invocation.as_deref_mut() {
                    remap_trait_invocation(invocation, pool_id);
                }
                for (_, invocation) in pattern_trait_invocations.iter_mut() {
                    remap_trait_invocation(invocation, pool_id);
                }
                for (_, invocation) in pattern_assumed_invocations.iter_mut() {
                    remap_trait_requirement_invocation(invocation, pool_id);
                }
            }
            crate::modules::semantic_lowering::CallableReferenceLoweringSpec::MakeAssumedFamily { invocation, .. } => {
                remap_trait_requirement_invocation(invocation, pool_id);
            }
            _ => {}
        }
    }
    for spec in lowering.for_iteration_lanes.values_mut() {
        remap_for_requirement(&mut spec.iterator, pool_id);
        remap_for_requirement(&mut spec.next, pool_id);
    }
    for spec in lowering.positional_expansions.values_mut() {
        remap_for_requirement(&mut spec.iterator, pool_id);
        remap_for_requirement(&mut spec.next, pool_id);
    }
    for spec in lowering.proxy_creation_sites.values_mut() {
        let spec = Arc::make_mut(spec);
        if let Some(transform) = &mut spec.transform {
            *transform = remap_runtime_type_recipe(*transform, pool_id);
        }
        if let Some(crate::modules::semantic_lowering::ProxyCreationHandlerSpec::Exact { handler, .. }) = &mut spec.handler {
            remap_trait_invocation(&mut Arc::make_mut(handler).handler_invocation, pool_id);
        }
    }
    for spec in lowering.family_restriction_sites.values_mut() {
        let spec = Arc::make_mut(spec);
        if let Some(scope_type) = &mut spec.scope_type {
            *scope_type = remap_runtime_type_recipe(*scope_type, pool_id);
        }
        spec.result_type = remap_runtime_type_recipe(spec.result_type, pool_id);
    }
    for entry in lowering.runtime_test_carrier_ops.values_mut() {
        let spec = Arc::make_mut(&mut entry.spec);
        spec.bound = remap_runtime_type_recipe(spec.bound, pool_id);
        if let Some(result_carrier) = &mut spec.result_carrier {
            *result_carrier = remap_runtime_type_recipe(*result_carrier, pool_id);
        }
    }
    for arm in lowering.route_arms.values_mut().chain(lowering.effective_route_arms.values_mut()) {
        for expected in Arc::make_mut(&mut arm.expected).iter_mut() {
            for atom in expected.atoms.iter_mut() {
                *atom = remap_runtime_type_ref(*atom, pool_id);
            }
        }
    }
    // A Checked send's caller `Message` contract is a data construction like
    // any other: its bundle-local base handle must name the program pool, or
    // portable capture would resolve it against Universe pool 0.
    for spec in lowering.actual_scalar_arguments.values_mut() {
        for slot in spec.contributions.iter_mut() {
            slot.recipe = slot.recipe.map(|recipe| remap_runtime_type_recipe(recipe, pool_id));
        }
    }
    for site in lowering.send_sites.values_mut().chain(lowering.bilateral_send_sites.values_mut()) {
        match site {
            crate::chunk::ExecutableSendSite::Proven {
                caller_surface,
                caller_contract,
                actual_scalar_candidate,
            } => {
                if let Some(candidate) = actual_scalar_candidate {
                    for slot in Arc::make_mut(candidate).contributions.iter_mut() {
                        slot.recipe = slot.recipe.map(|recipe| remap_runtime_type_recipe(recipe, pool_id));
                    }
                }
                *caller_surface = caller_surface.map(|recipe| remap_data_construction_type_recipe(recipe, pool_id));
                if let Some(contract) = caller_contract.as_mut() {
                    contract.arguments = remap_data_construction_type_recipe(contract.arguments, pool_id);
                    contract.result = remap_data_construction_type_recipe(contract.result, pool_id);
                    if let Some(at) = contract.tuple_at.as_mut() {
                        let recipes = Arc::make_mut(&mut at.recipes);
                        recipes.receiver = remap_runtime_type_recipe(recipes.receiver, pool_id);
                        match &mut recipes.key {
                            crate::primitive::tuple::TupleCheckedKeyRecipe::Integer(key) => {
                                *key = remap_runtime_type_ref(*key, pool_id);
                            }
                            crate::primitive::tuple::TupleCheckedKeyRecipe::Range { lower, upper, .. } => {
                                if let Some(lower) = lower {
                                    *lower = remap_runtime_type_ref(*lower, pool_id);
                                }
                                if let Some(upper) = upper {
                                    *upper = remap_runtime_type_ref(*upper, pool_id);
                                }
                            }
                            crate::primitive::tuple::TupleCheckedKeyRecipe::Symbol(_) => {}
                        }
                        recipes.payload = remap_runtime_type_recipe(recipes.payload, pool_id);
                        recipes.result = remap_runtime_type_recipe(recipes.result, pool_id);
                    }
                }
            }
            crate::chunk::ExecutableSendSite::Checked { caller_surface, .. } => {
                *caller_surface = caller_surface.map(|recipe| remap_data_construction_type_recipe(recipe, pool_id));
            }
            crate::chunk::ExecutableSendSite::Unrecorded => {}
        }
        if let crate::chunk::ExecutableSendSite::Checked { caller_contract, .. } = site {
            let caller_contract = Arc::make_mut(caller_contract);
            remap_data_construction(&mut caller_contract.message_construction, pool_id);
            // Split indices of a source-lowered contract name its exact bundle
            // and are rebound by the VM; only relocated indices follow the pool.
            if caller_contract.message_construction.exact_type.is_none() {
                caller_contract.arguments = remap_data_construction_type_recipe(caller_contract.arguments, pool_id);
                caller_contract.result = remap_data_construction_type_recipe(caller_contract.result, pool_id);
            }
        }
    }
    for realization in lowering.contextual_realizations.values_mut() {
        let spec = Arc::make_mut(realization);
        remap_for_requirement(&mut spec.realization, pool_id);
        if let crate::modules::semantic_lowering::ContextualRealizationOperationLowering::Basis {
            basis_construction,
            coefficient_one,
            ..
        } = &mut spec.operation
        {
            remap_data_construction(basis_construction, pool_id);
            if let Some(invocation) = coefficient_one {
                remap_for_requirement(invocation, pool_id);
            }
        }
    }
}

fn remap_attribute_call_evidence(evidence: &mut crate::modules::semantic_lowering::AttributeCallEvidenceLoweringSpec, pool_id: crate::typing::MetadataPoolId) {
    let mut bindings = evidence.type_bindings.to_vec();
    for (_, recipe) in &mut bindings {
        *recipe = remap_runtime_type_recipe(*recipe, pool_id);
    }
    evidence.type_bindings = bindings.into_boxed_slice();
    let mut slots = evidence.conformance_slots.to_vec();
    for slot in &mut slots {
        let mut args = slot.trait_args.to_vec();
        for arg in &mut args {
            *arg = remap_runtime_type_recipe(*arg, pool_id);
        }
        slot.trait_args = args.into_boxed_slice();
        remap_runtime_conformance_slot(&mut slot.slot_recipe, pool_id);
    }
    evidence.conformance_slots = slots.into_boxed_slice();
}

impl VM {
    /// Rejects a guard policy different from the one that finalized the read layout.
    pub(crate) fn validate_program_compile_mode(&self, program: &CompiledProgram) -> PhResult<()> {
        if self.compile_mode != program.compile_mode() {
            return Err(RuntimeError::Internal(format!(
                "program finalized for {:?} cannot execute with {:?} contract guards",
                program.compile_mode(),
                self.compile_mode
            ))
            .into());
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn install_semantic_metadata_bundle(
        &mut self,
        metadata_bundle: Arc<telos_type_meta::SemanticMetadataBundle>,
    ) -> PhResult<crate::typing::handle::MetadataPoolId> {
        self.install_semantic_metadata_bundle_with_snapshot(metadata_bundle, None)
    }

    pub(crate) fn install_semantic_metadata_bundle_with_snapshot(
        &mut self,
        metadata_bundle: Arc<telos_type_meta::SemanticMetadataBundle>,
        semantic_snapshot: Option<Arc<telos_semantic::SemanticSnapshot>>,
    ) -> PhResult<crate::typing::handle::MetadataPoolId> {
        let pool_id = crate::typing::handle::MetadataPoolId(self.typing_registry.pool_count() as u32);
        if pool_id.0 > 0 {
            if let Some(canonical) = self.typing_registry.get_pool(crate::typing::handle::MetadataPoolId(0)) {
                if metadata_bundle.header.semantic_model_version != canonical.bundle.header.semantic_model_version {
                    return Err(RuntimeError::Internal(format!(
                        "incompatible metadata bundle: semantic model version {} does not match canonical environment {}",
                        metadata_bundle.header.semantic_model_version, canonical.bundle.header.semantic_model_version,
                    ))
                    .into());
                }
                if metadata_bundle.header.native_surface_schema_version != canonical.bundle.header.native_surface_schema_version {
                    return Err(RuntimeError::Internal(format!(
                        "incompatible metadata bundle: native surface schema version {} does not match canonical environment {}",
                        metadata_bundle.header.native_surface_schema_version, canonical.bundle.header.native_surface_schema_version,
                    ))
                    .into());
                }
            }
        }
        let pool = crate::typing::loader::load_metadata_bundle(pool_id, metadata_bundle, &telos_type_meta::validate::ValidationLimits::default())?
            .with_semantic_snapshot(semantic_snapshot);
        let registered = self.typing_registry.register_pool(pool);
        debug_assert_eq!(registered, pool_id);
        Ok(registered)
    }

    /// Compares the runtime selector spelling of a detached method with its
    /// canonical semantic callable identity. Rest declarations deliberately
    /// use two representations: runtime method tables retain the pseudo-slot
    /// (`*`, `**`, or `***`) while semantic callable identity contains only
    /// the fixed selector prefix and carries rest shape in the signature.
    fn detached_callable_selector_matches(&self, stable_selector: &str, method: &crate::method::MethodObject) -> bool {
        let runtime_selector = self.resolve_symbol(method.signature.selector);
        if runtime_selector == stable_selector {
            return true;
        }
        let Some(rest) = method.signature.rest.as_ref() else {
            return false;
        };
        let Ok(stable) = telos_common::selector::Selector::try_decode_exact(stable_selector) else {
            return false;
        };
        let (runtime_base, _, runtime_kind) = crate::method::decode_selector(runtime_selector);
        let telos_common::selector::SelectorBase::Named(stable_base) = &stable.base else {
            return false;
        };
        if stable.kind != telos_common::selector::SelectorKind::Method
            || !matches!(runtime_kind, crate::method::SignatureKind::Method(_))
            || stable_base.as_str() != runtime_base
        {
            return false;
        }
        let fixed_positionals = stable
            .slots
            .iter()
            .take_while(|slot| matches!(slot, telos_common::selector::SelectorSlot::Positional))
            .count();
        if fixed_positionals != rest.fixed_positionals() as usize {
            return false;
        }
        let mut labels = stable.slots[fixed_positionals..].iter();
        rest.fixed_labels().iter().all(|runtime_label| {
            matches!(
                labels.next(),
                Some(telos_common::selector::SelectorSlot::Label(label))
                    if label.as_str() == self.resolve_symbol(*runtime_label)
            )
        }) && labels.next().is_none()
    }

    /// Attaches the already-validated metadata record for `stable_callable`
    /// to a detached executable method by exact identity.
    ///
    /// Detached methods have no class dictionary entry from which their
    /// conformance owner or dispatch side could be recovered. Their metadata
    /// must therefore be registered at the same point as their callable
    /// identity, never inferred from a selector or holder.
    pub(crate) fn bind_detached_callable_metadata(
        &mut self,
        stable_callable: &telos_type_meta::identity::StableCallableRef,
        method: crate::heap::ObjRef,
    ) -> PhResult<()> {
        let Some(crate::heap::Object::Method(method_object)) = self.heap.try_get(method) else {
            return Err(RuntimeError::Internal(format!(
                "detached callable metadata binding requires a live MethodObject for {stable_callable:?}"
            ))
            .into());
        };
        let selector = self.resolve_symbol(method_object.signature.selector);
        if !self.detached_callable_selector_matches(stable_callable.selector.as_ref(), method_object) {
            return Err(RuntimeError::Internal(format!(
                "detached callable selector mismatch: method `{selector}` vs metadata `{}`",
                stable_callable.selector
            ))
            .into());
        }

        let metadata_ref = self
            .typing_registry
            .lookup_callable_metadata(stable_callable)
            .ok_or_else(|| RuntimeError::Internal(format!("detached callable metadata is missing for {stable_callable:?}")))?;
        let metadata = self
            .typing_registry
            .get_pool(metadata_ref.pool)
            .and_then(|pool| pool.bundle.callables.get(metadata_ref.record.0 as usize))
            .ok_or_else(|| RuntimeError::Internal(format!("detached callable metadata record is unavailable for {stable_callable:?}")))?;
        if metadata.callable != *stable_callable {
            return Err(RuntimeError::Internal(format!(
                "detached callable metadata identity mismatch: record {:?} vs requested {:?}",
                metadata.callable, stable_callable
            ))
            .into());
        }

        let callable_ref = crate::typing::side_table::RuntimeCallableRef {
            pool: metadata_ref.pool,
            record: metadata_ref.record,
        };
        self.typing_registry
            .method_semantics
            .insert_if_consistent(method, callable_ref)
            .map_err(|existing| {
                RuntimeError::Internal(format!(
                    "detached method {method:?} already has conflicting callable metadata {existing:?}; requested {callable_ref:?}"
                ))
            })?;
        Ok(())
    }

    pub(crate) fn signature_for_structural_selector(&mut self, selector: &telos_common::selector::Selector) -> crate::method::Signature {
        let selector_sym = self.interner.intern(&selector.encode());
        let positional_count = selector
            .slots
            .iter()
            .filter(|slot| matches!(slot, telos_common::selector::SelectorSlot::Positional))
            .count();
        let (kind, positional_arity) = match selector.kind {
            telos_common::selector::SelectorKind::Getter => (crate::method::SignatureKind::Getter, 0),
            telos_common::selector::SelectorKind::Setter => (crate::method::SignatureKind::Setter, 1),
            telos_common::selector::SelectorKind::Method => (
                crate::method::SignatureKind::Method(u8::try_from(selector.slots.len()).unwrap_or(u8::MAX)),
                u8::try_from(positional_count).unwrap_or(u8::MAX),
            ),
            telos_common::selector::SelectorKind::SubscriptGet => (
                crate::method::SignatureKind::SubscriptGet(u8::try_from(selector.slots.len()).unwrap_or(u8::MAX)),
                u8::try_from(positional_count).unwrap_or(u8::MAX),
            ),
            telos_common::selector::SelectorKind::SubscriptSet => (
                crate::method::SignatureKind::SubscriptSet(u8::try_from(selector.slots.len()).unwrap_or(u8::MAX)),
                u8::try_from(positional_count + 1).unwrap_or(u8::MAX),
            ),
        };
        crate::method::Signature::new(selector_sym, kind, positional_arity)
    }

    /// Transitional Getter projection retained for reflection alongside synthetic
    /// module-holder projection Methods on `Module<m>`.
    pub(crate) fn materialize_legacy_getter_projection_from_routes(
        &mut self,
        id: &telos_modules::ModuleId,
        interface: &telos_modules::LinkedModuleInterface,
    ) -> PhResult<()> {
        let obj_ref = self
            .module_registry
            .get(id)
            .ok_or_else(|| RuntimeError::Internal(format!("module {id} not registered for export materialization")))?
            .object;
        let mut exports = HashMap::new();

        for (selector, route) in &interface.routes {
            let signature = self.signature_for_structural_selector(selector);
            match &route.target {
                telos_modules::LinkedModuleRouteTarget::Binding { symbol, semantics, access } => {
                    let target_mod_obj = self
                        .module_registry
                        .get(&symbol.module)
                        .ok_or_else(|| RuntimeError::Internal(format!("export target module {} not registered", symbol.module)))?
                        .object;
                    let target_sym = self.interner.intern(&symbol.name);
                    if *semantics == telos_modules::ModuleBindingSemantics::StaticConstant {
                        if *access == telos_modules::ModuleBindingAccess::Get {
                            let reference = crate::modules::RuntimeStaticConstantRef {
                                module: target_mod_obj,
                                name: target_sym,
                            };
                            if let (telos_common::selector::SelectorKind::Getter, telos_common::selector::SelectorBase::Named(name)) =
                                (selector.kind, &selector.base)
                            {
                                let public_sym = self.interner.intern(name);
                                exports.insert(public_sym, RuntimeExportRef::StaticConstant(reference));
                            }
                            self.install_module_projection_method(obj_ref, signature, crate::method::ModuleProjection::StaticConstantGet(reference));
                        }
                        continue;
                    }
                    let slot = match self.heap.module(target_mod_obj).slot_of(target_sym) {
                        Some(slot) => slot,
                        None => self.heap.module_mut(target_mod_obj).declare(target_sym)?,
                    };
                    if symbol.module.project.is_universe() {
                        let declaration = telos_modules::DeclarationId::new(symbol.module.clone(), symbol.name.clone());
                        if let Some(class_id) = self.resolve_universe_declaration_class(&declaration)
                            && class_id != self.universe.classes.none_class
                        {
                            self.heap.module_mut(target_mod_obj).set_global(slot, crate::value::Value::obj(class_id))?;
                        }
                    }
                    let binding = BindingRef {
                        module: target_mod_obj,
                        slot: u16::try_from(slot)
                            .map_err(|_| RuntimeError::Internal(format!("export binding slot overflow in {}::{}", symbol.module, symbol.name)))?,
                    };
                    match access {
                        telos_modules::ModuleBindingAccess::Get => {
                            if let (telos_common::selector::SelectorKind::Getter, telos_common::selector::SelectorBase::Named(name)) =
                                (selector.kind, &selector.base)
                            {
                                let public_sym = self.interner.intern(name);
                                exports.insert(public_sym, RuntimeExportRef::Binding(binding));
                            }
                            self.install_module_projection_method(obj_ref, signature, crate::method::ModuleProjection::BindingGet(binding));
                        }
                        telos_modules::ModuleBindingAccess::Set => {
                            if *semantics == (telos_modules::ModuleBindingSemantics::Runtime { mutable: true }) {
                                self.install_module_projection_method(obj_ref, signature, crate::method::ModuleProjection::BindingSet(binding));
                            }
                        }
                    }
                }
                telos_modules::LinkedModuleRouteTarget::Module(target_mod_id) => {
                    let target_mod_obj = self
                        .module_registry
                        .get(target_mod_id)
                        .ok_or_else(|| RuntimeError::Internal(format!("export target module {target_mod_id} not registered")))?
                        .object;
                    if let (telos_common::selector::SelectorKind::Getter, telos_common::selector::SelectorBase::Named(name)) = (selector.kind, &selector.base) {
                        let public_sym = self.interner.intern(name);
                        exports.insert(public_sym, RuntimeExportRef::Module(target_mod_obj));
                    }
                    self.install_module_projection_method(obj_ref, signature, crate::method::ModuleProjection::ModuleGet(target_mod_obj));
                }
                telos_modules::LinkedModuleRouteTarget::Function { .. } => {}
            }
        }

        self.heap.module_mut(obj_ref).exports = exports;
        Ok(())
    }

    /// Materializes `LinkedModuleRouteTarget::Function` routes onto `Module<m>` after
    /// canonical detached module methods have been compiled or materialized.
    pub(crate) fn materialize_module_function_routes_for_module(
        &mut self,
        id: &telos_modules::ModuleId,
        interface: &telos_modules::LinkedModuleInterface,
    ) -> PhResult<()> {
        let obj_ref = self
            .module_registry
            .get(id)
            .ok_or_else(|| RuntimeError::Internal(format!("module {id} not registered for function route materialization")))?
            .object;

        for (selector, route) in &interface.routes {
            let telos_modules::LinkedModuleRouteTarget::Function {
                module: target_mod_id,
                selector: canonical_selector,
            } = &route.target
            else {
                continue;
            };
            let callable_id = telos_semantic::CallableId::new(
                telos_semantic::identity::module_behavior_declaration(target_mod_id.clone()),
                canonical_selector.clone(),
                telos_semantic::DispatchSide::Instance,
            );
            let Some(target_method) = self.detached_method_objects.get(&callable_id).copied() else {
                continue;
            };
            let target_mod_obj = self
                .module_registry
                .get(target_mod_id)
                .ok_or_else(|| RuntimeError::Internal(format!("function export target module {target_mod_id} not registered")))?
                .object;
            if target_mod_id == id && selector == canonical_selector {
                self.heap.method_mut(target_method).visibility = crate::method::MemberVisibility::Public;
                let _ = self.install_module_behavior_method(obj_ref, target_method);
            } else {
                let mut signature = self.signature_for_structural_selector(selector);
                signature.rest = self.heap.method(target_method).signature.rest.clone();
                self.install_module_projection_method(
                    obj_ref,
                    signature,
                    crate::method::ModuleProjection::ForwardMethod {
                        target_method,
                        receiver: target_mod_obj,
                    },
                );
            }
        }
        Ok(())
    }

    /// Materializes one module's symbolic linked reads and transitional Getter
    /// projection into VM-local references. Canonical Universe compilation uses this same seam,
    /// so an eagerly allocated builtin module cannot drift from its linked
    /// interface's export surface.
    pub(crate) fn materialize_linked_reads_for_module(&mut self, id: &telos_modules::ModuleId, compiled_mod: &crate::modules::CompiledModule) -> PhResult<()> {
        self.materialize_linked_authority_for_module(id, &compiled_mod.linked_reads, &compiled_mod.interface)
    }

    pub(crate) fn materialize_linked_authority_for_module(
        &mut self,
        id: &telos_modules::ModuleId,
        linked_reads: &[LinkedReadSpec],
        interface: &telos_modules::LinkedModuleInterface,
    ) -> PhResult<()> {
        let obj_ref = self
            .module_registry
            .get(id)
            .ok_or_else(|| RuntimeError::Internal(format!("module {id} not registered for linked reads")))?
            .object;
        let mut materialized_reads = Vec::with_capacity(linked_reads.len());

        for read_spec in linked_reads {
            let runtime_read = match read_spec {
                LinkedReadSpec::Module(target_id) => {
                    let target_obj = self
                        .module_registry
                        .get(target_id)
                        .ok_or_else(|| RuntimeError::Internal(format!("linked read target module {target_id} not registered")))?
                        .object;
                    RuntimeLinkedRead::Module(target_obj)
                }
                LinkedReadSpec::Binding(symbol_id) => {
                    let constant = self.static_constant_spec(&symbol_id.module, symbol_id.name.as_ref());
                    if constant.is_some() {
                        let target_obj = self
                            .module_registry
                            .get(&symbol_id.module)
                            .ok_or_else(|| RuntimeError::Internal(format!("linked read target module {} not registered", symbol_id.module)))?
                            .object;
                        let name = self.interner.intern(&symbol_id.name);
                        RuntimeLinkedRead::StaticConstant(crate::modules::RuntimeStaticConstantRef { module: target_obj, name })
                    } else {
                        let target_obj = self
                            .module_registry
                            .get(&symbol_id.module)
                            .ok_or_else(|| RuntimeError::Internal(format!("linked read target module {} not registered", symbol_id.module)))?
                            .object;
                        let sym = self.interner.intern(&symbol_id.name);
                        let slot = match self.heap.module(target_obj).slot_of(sym) {
                            Some(slot) => slot,
                            None => self.heap.module_mut(target_obj).declare(sym)?,
                        };
                        if symbol_id.module.project.is_universe() {
                            let declaration = telos_modules::DeclarationId::new(symbol_id.module.clone(), symbol_id.name.clone());
                            if let Some(class_id) = self.resolve_universe_declaration_class(&declaration)
                                && class_id != self.universe.classes.none_class
                            {
                                self.heap.module_mut(target_obj).set_global(slot, crate::value::Value::obj(class_id))?;
                            }
                        }
                        RuntimeLinkedRead::Binding(BindingRef {
                            module: target_obj,
                            slot: u16::try_from(slot)
                                .map_err(|_| RuntimeError::Internal(format!("linked binding slot overflow in {}::{}", symbol_id.module, symbol_id.name)))?,
                        })
                    }
                }
            };
            materialized_reads.push(runtime_read);
        }

        self.heap.module_mut(obj_ref).linked_reads = materialized_reads;
        self.materialize_legacy_getter_projection_from_routes(id, interface)?;
        Ok(())
    }

    /// Materializes the immutable P2 Universe module topology without reading
    /// source or consulting a source provider. Initializers are attached later
    /// from validated executable recipes.
    pub(crate) fn materialize_universe_artifact_topology(&mut self, image: &telos_semantic::canonical_image::CanonicalUniverseFormalImage) -> PhResult<()> {
        for (id, linked) in image.linked().modules.iter() {
            let display_name = id.to_string();
            let name_sym = self.interner.intern(&display_name);
            let mut module = ModuleObject::new(id.clone(), linked.interface.kind, display_name.clone(), name_sym, display_name, None, true);
            module.metadata = Some(Arc::new(linked.interface.metadata.clone()));
            let object = self.heap.alloc(Object::Module(Box::new(module)));
            self.ensure_module_behavior_class(object);
            self.privileged_modules.insert(object);
            self.module_registry
                .register_new(
                    id.clone(),
                    ModuleRecord::prepared(
                        object,
                        crate::modules::registry::RuntimeProgramId(0),
                        crate::modules::registry::ModulePlanFingerprint(0),
                    ),
                )
                .map_err(|error| RuntimeError::Internal(error.to_string()))?;
        }

        let root_id = telos_modules::ModuleId::universe_root();
        let root = self
            .module_registry
            .get(&root_id)
            .ok_or_else(|| RuntimeError::Internal("artifact Universe root is absent".into()))?
            .object;
        for (id, linked) in image.linked().modules.iter() {
            let object = self.module_registry.get(id).expect("artifact module allocated").object;
            let mut globals = linked
                .bindings
                .local_globals
                .iter()
                .map(|(name, slot)| (slot.0, name.as_ref()))
                .collect::<Vec<_>>();
            globals.sort_by_key(|(slot, _)| *slot);
            for (expected, name) in globals {
                let symbol = self.interner.intern(name);
                let actual = self.heap.module_mut(object).declare(symbol)?;
                if actual != expected as usize {
                    return Err(RuntimeError::Internal(format!("artifact global layout mismatch for {id}::{name}: {actual} != {expected}")).into());
                }
            }

            let parent = if id.path.is_root() {
                object
            } else {
                let parent_id = telos_modules::ModuleId::universe(
                    id.path
                        .parent()
                        .ok_or_else(|| RuntimeError::Internal(format!("artifact module {id} has no parent")))?,
                );
                self.module_registry
                    .get(&parent_id)
                    .ok_or_else(|| RuntimeError::Internal(format!("artifact parent {parent_id} is absent")))?
                    .object
            };
            self.heap.module_mut(object).package = Some(if linked.interface.kind == telos_modules::ModuleKind::Package {
                object
            } else {
                parent
            });
            self.heap.module_mut(object).root_package = Some(root);
        }

        self.runtime_roots = Some(RuntimeRoots { universe: root, entry: None });
        Ok(())
    }

    /// Relocates finalized artifact reads after canonical metadata is installed,
    /// so static constants resolve through the same authority as source bootstrap.
    pub(crate) fn materialize_universe_artifact_linkage(&mut self, image: &telos_semantic::canonical_image::CanonicalUniverseFormalImage) -> PhResult<()> {
        for (id, linked) in image.linked().modules.iter() {
            self.materialize_linked_authority_for_module(id, &linked.linked_reads, &linked.interface)?;
        }
        Ok(())
    }

    /// Materializes a closed, linked compiled program into VM module objects,
    /// global layouts, linked read slots, and export tables without running initializers.
    pub fn materialize_program(&mut self, program: &CompiledProgram) -> PhResult<()> {
        self.validate_program_compile_mode(program)?;
        // Phase 1: Allocate all module/package objects in the Prepared state (idempotent).
        for (id, compiled_mod) in &program.modules {
            if !self.module_registry.contains_key(id) {
                let display_name = id.to_string();
                let name_sym = self.interner.intern(&display_name);
                let path = compiled_mod
                    .source
                    .as_ref()
                    .map(|s| s.display_path.display().to_string())
                    .unwrap_or_else(|| display_name.clone());

                let mut module_obj = ModuleObject::new(id.clone(), compiled_mod.kind, display_name, name_sym, path, None, false);
                module_obj.metadata = Some(Arc::new(compiled_mod.interface.metadata.clone()));
                module_obj.lowering = Some(compiled_mod.lowering.clone());
                let obj_ref = self.heap.alloc(Object::Module(Box::new(module_obj)));
                if id.project.is_universe() {
                    self.privileged_modules.insert(obj_ref);
                }
                self.module_registry
                    .register_new(
                        id.clone(),
                        ModuleRecord::prepared(
                            obj_ref,
                            crate::modules::registry::RuntimeProgramId(1),
                            crate::modules::registry::ModulePlanFingerprint(0),
                        ),
                    )
                    .map_err(|e| RuntimeError::Internal(e.to_string()))?;
            }
        }

        // Phase 1b: Allocate per-module runtime behavior class pairs (`Module⟨m⟩`).
        for id in program.modules.keys() {
            let obj_ref = self.module_registry.get(id).expect("module allocated").object;
            self.ensure_module_behavior_class(obj_ref);
        }

        // Phase 2: Materialize lexical context intrinsics (__module__, __package__, __root__, __project__) and ownership.
        let module_sym = self.interner.intern("__module__");
        let package_sym = self.interner.intern("__package__");
        let root_sym = self.interner.intern("__root__");
        let project_sym = self.interner.intern("__project__");

        for (id, compiled_mod) in &program.modules {
            let obj_ref = self.module_registry.get(id).expect("module allocated").object;

            // 1. __module__ is bound to the current module object.
            self.define_global(obj_ref, module_sym, crate::value::Value::obj(obj_ref))?;

            // 2. Ownership and context resolution according to ModuleKind and ProjectIdentity.
            let (nearest_pkg_id, root_pkg_id, proj_pid) = match &id.project {
                telos_modules::ProjectIdentity::Resolved(pid) => {
                    let is_standalone = program.project_universe.get_project(*pid).map(|p| p.is_standalone_package()).unwrap_or(false);
                    let parent = if id.path.is_root() {
                        if compiled_mod.kind == telos_modules::ModuleKind::Package {
                            None
                        } else {
                            Some(telos_modules::ModuleId::resolved(*pid, telos_modules::ModulePath::root()))
                        }
                    } else {
                        id.path.parent().map(|p| telos_modules::ModuleId::resolved(*pid, p))
                    };
                    let root = if is_standalone {
                        None
                    } else {
                        Some(telos_modules::ModuleId::resolved(*pid, telos_modules::ModulePath::root()))
                    };
                    (parent, root, if is_standalone { None } else { Some(*pid) })
                }
                telos_modules::ProjectIdentity::Universe => {
                    let parent = if id.path.is_root() {
                        if compiled_mod.kind == telos_modules::ModuleKind::Package {
                            None
                        } else {
                            Some(telos_modules::ModuleId::universe(telos_modules::ModulePath::root()))
                        }
                    } else {
                        id.path.parent().map(telos_modules::ModuleId::universe)
                    };
                    let root = Some(telos_modules::ModuleId::universe_root());
                    (parent, root, None)
                }
                telos_modules::ProjectIdentity::Synthetic(sid) => {
                    let parent = id.path.parent().map(|p| telos_modules::ModuleId::synthetic(*sid, p));
                    (parent, None, None)
                }
            };

            // Set package
            let pkg_val = if compiled_mod.kind == telos_modules::ModuleKind::Package {
                if let Some(parent_id) = nearest_pkg_id {
                    if let Some(record) = self.module_registry.get(&parent_id) {
                        self.heap.module_mut(obj_ref).package = Some(record.object);
                    }
                } else {
                    self.heap.module_mut(obj_ref).package = Some(obj_ref);
                }
                crate::value::Value::obj(obj_ref).wrap_some()?
            } else {
                if let Some(pkg_id) = nearest_pkg_id {
                    if let Some(record) = self.module_registry.get(&pkg_id) {
                        let pkg_obj = record.object;
                        self.heap.module_mut(obj_ref).package = Some(pkg_obj);
                        crate::value::Value::obj(pkg_obj).wrap_some()?
                    } else {
                        crate::value::Value::none()
                    }
                } else {
                    self.heap.module_mut(obj_ref).package = None;
                    crate::value::Value::none()
                }
            };
            self.define_global(obj_ref, package_sym, pkg_val)?;

            // Set root_package and __root__
            let root_val = if let Some(root_id) = root_pkg_id {
                if let Some(record) = self.module_registry.get(&root_id) {
                    let root_obj = record.object;
                    self.heap.module_mut(obj_ref).root_package = Some(root_obj);
                    crate::value::Value::obj(root_obj).wrap_some()?
                } else {
                    crate::value::Value::none()
                }
            } else {
                self.heap.module_mut(obj_ref).root_package = None;
                crate::value::Value::none()
            };
            self.define_global(obj_ref, root_sym, root_val)?;

            // Set __project__ (defined only in active development project context)
            let project_val = if let Some(pid) = proj_pid {
                if let Some(resolved_proj) = program.project_universe.get_project(pid) {
                    if let Some(manifest) = &resolved_proj.manifest {
                        let root_pkg_id = telos_modules::ModuleId::resolved(pid, telos_modules::ModulePath::root());
                        if let Some(root_record) = self.module_registry.get(&root_pkg_id) {
                            let root_pkg_ref = root_record.object;
                            let namespace_sym = self.interner.intern(resolved_proj.namespace.as_str());
                            let manifest_ref = crate::modules::reflection_cache::ReflectionCache::construct_project_manifest(self, resolved_proj)?;
                            let identity_ref = crate::modules::reflection_cache::ReflectionCache::get_or_create_project_identity(self, &resolved_proj.name);
                            let dev_entry = manifest.entry.as_ref().map(|entry| {
                                let entry_mod_id = telos_modules::ModuleId::resolved(
                                    pid,
                                    telos_modules::ModulePath::from_components(
                                        entry
                                            .split('.')
                                            .skip(1)
                                            .filter_map(|c| telos_modules::ModuleComponent::from_identifier(c).ok())
                                            .collect::<Vec<_>>(),
                                    ),
                                );
                                crate::modules::reflection_cache::ReflectionCache::get_or_create_module_identity(self, &entry_mod_id)
                            });

                            let mut dep_values: Vec<crate::value::Value> = Vec::new();
                            for (comp, (_, spec)) in &manifest.dependencies {
                                let dependency_id = resolved_proj.dependencies.get(comp).copied().ok_or_else(|| {
                                    RuntimeError::Internal(format!(
                                        "resolved project `{}` has no project-graph edge for dependency `{comp}`",
                                        resolved_proj.name
                                    ))
                                })?;
                                let dependency = program.project_universe.get_project(dependency_id).ok_or_else(|| {
                                    RuntimeError::Internal(format!(
                                        "resolved project `{}` points dependency `{comp}` at missing project {dependency_id}",
                                        resolved_proj.name
                                    ))
                                })?;
                                let dependency_root_id = telos_modules::ModuleId::resolved(dependency_id, telos_modules::ModulePath::root());
                                let dependency_root = self
                                    .module_registry
                                    .get(&dependency_root_id)
                                    .ok_or_else(|| {
                                        RuntimeError::Internal(format!("resolved dependency `{comp}` has no materialized root package {dependency_root_id}"))
                                    })?
                                    .object;

                                let requirement = match spec {
                                    telos_modules::manifest::DependencySpec::Registry { package, requirement } => {
                                        Some(telos_modules::package_info::PackageRequirementDescriptor {
                                            alias: comp.as_str().to_string().into_boxed_str(),
                                            package: package.as_str().to_owned(),
                                            version_requirement: requirement.to_string(),
                                            optional: false,
                                        })
                                    }
                                    telos_modules::manifest::DependencySpec::Path { .. } => None,
                                };
                                let origin = dependency.manifest_dir().unwrap_or_else(|| dependency.root_dir.clone());
                                let requirement = requirement
                                    .as_ref()
                                    .map(|descriptor| crate::modules::reflection_cache::ReflectionCache::get_or_create_package_requirement(self, descriptor))
                                    .transpose()?;
                                let package_info_descriptor = dependency
                                    .manifest
                                    .as_ref()
                                    .map(telos_modules::package_info::PackageInfoDescriptor::from_manifest)
                                    .unwrap_or_else(|| telos_modules::package_info::PackageInfoDescriptor::standalone(dependency.namespace.as_str()));
                                let package_info =
                                    crate::modules::reflection_cache::ReflectionCache::get_or_create_package_info(self, &package_info_descriptor)?;
                                let dependency_alias = self.interner.intern(comp.as_str());
                                let dependency = crate::modules::reflection_cache::ReflectionCache::construct_resolved_project_dependency(
                                    self,
                                    dependency_alias,
                                    requirement,
                                    package_info,
                                    dependency_root,
                                    &origin,
                                )?;
                                dep_values.push(dependency);
                            }
                            let deps_tuple = crate::product::finish_tuple(self, dep_values, Vec::new())
                                .map_err(|error| crate::product::runtime_error(self, "Project dependencies", error))?;

                            let proj_obj = crate::modules::reflection_cache::ReflectionCache::get_or_create_project(
                                self,
                                &resolved_proj.name,
                                namespace_sym,
                                resolved_proj.clone(),
                                manifest_ref,
                                root_pkg_ref,
                                deps_tuple,
                                dev_entry,
                                identity_ref,
                            );
                            crate::value::Value::obj(proj_obj).wrap_some()?
                        } else {
                            crate::value::Value::none()
                        }
                    } else {
                        crate::value::Value::none()
                    }
                } else {
                    crate::value::Value::none()
                }
            } else {
                crate::value::Value::none()
            };
            self.define_global(obj_ref, project_sym, project_val)?;
        }

        // Phase 3: Materialize declaration blueprints (classes/globals from artifact).
        for (id, compiled_mod) in &program.modules {
            let obj_ref = self.module_registry.get(id).expect("module allocated").object;
            for decl in &compiled_mod.plan.declarations {
                match decl {
                    crate::modules::RuntimeDeclarationBlueprint::Global { symbol, .. } => {
                        let sym = self.interner.intern(&symbol.name);
                        self.heap.module_mut(obj_ref).declare(sym)?;
                    }
                    crate::modules::RuntimeDeclarationBlueprint::Enum(enum_bp) => {
                        let sym = self.interner.intern(&enum_bp.symbol.name);
                        self.heap.module_mut(obj_ref).declare(sym)?;
                    }
                    crate::modules::RuntimeDeclarationBlueprint::Class(_class_bp) => {}
                }
            }
        }

        // Phase 4: Materialize linked reads and export tables.
        for (id, compiled_mod) in &program.modules {
            self.materialize_linked_reads_for_module(id, compiled_mod)?;
        }

        // Phase 5 is intentionally folded into Phase 4. Canonical Universe
        // compilation also calls `materialize_linked_reads_for_module`, so both
        // runtime paths now share exactly one linked-export projection.

        // Phase 6: Top-level closures are compiled on-demand by run_compiled rather than pre-stored on plans.

        // Phase 7: Record entry handle on VM runtime roots.
        let entry_obj = self
            .module_registry
            .get(&program.entry)
            .ok_or_else(|| RuntimeError::Internal(format!("entry module {} not registered", program.entry)))?
            .object;
        let universe_obj = self.universe_module().unwrap_or(entry_obj);
        self.runtime_roots = Some(RuntimeRoots {
            universe: universe_obj,
            entry: Some(entry_obj),
        });

        // Phase 8: Load immutable semantic metadata pool into typing registry if present.
        if let Some(ref metadata_bundle) = program.semantic_metadata {
            let metadata_pool_id = self.install_semantic_metadata_bundle_with_snapshot(metadata_bundle.clone(), program.semantic_snapshot.clone())?;

            let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&program.project_universe);
            for module_id in program.modules.keys() {
                let stable_module = telos_semantic::metadata::stable_identity::to_stable_module_with_context(module_id, &identity_context);
                // Register module identity even when the module has no nominal
                // declaration rows. Receiverless module functions use the
                // synthetic <module-behavior> callable owner and still need an
                // exact ModuleIdentity for route reflection.
                self.typing_registry.register_module_identity(module_id.clone(), stable_module.clone());
                for declaration in metadata_bundle.declarations.iter().filter(|record| record.declaration.module == stable_module) {
                    if let Some(name) = declaration.declaration.path.last() {
                        self.typing_registry
                            .register_declaration_identity(module_id.clone(), name.clone(), declaration.declaration.clone());
                    }
                }
            }
            if let Some(ref snapshot) = program.semantic_snapshot {
                for (decl_id, _) in snapshot.trait_headers.iter() {
                    let stable_decl = telos_semantic::metadata::stable_identity::to_stable_declaration_with_context(decl_id, &identity_context);
                    self.typing_registry
                        .register_declaration_identity(decl_id.module.clone(), decl_id.name.clone(), stable_decl);
                }
            }

            // Compiler projection currently emits bundle-local base handles.
            // Materialization assigns the bundle its VM pool identity, so
            // rewrite the executable lowering products before any initializer
            // can consume them. Canonical Universe source is installed once
            // as pool 0 during VM bootstrap; user programs receive their own
            // pool and remain isolated from that baseline.
            for (id, compiled_mod) in &program.modules {
                let Some(module) = self.module_registry.get(id).map(|record| record.object) else {
                    continue;
                };
                let mut lowering = (*compiled_mod.lowering).clone();
                remap_lowering_metadata_pool(&mut lowering, metadata_pool_id);
                self.heap.module_mut(module).lowering = Some(Arc::new(lowering));
            }

            // Register nominal class bindings with their canonical Universe
            // source-module identity.
            for binding in telos_native_meta::UNIVERSE_BINDINGS.iter() {
                let class_id = self.universe.classes.resolve(binding.key);
                let module_path = binding
                    .key
                    .source_path()
                    .iter()
                    .map(|component| (*component).into())
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                let decl_ref = telos_type_meta::identity::StableDeclarationRef {
                    module: telos_type_meta::identity::StableModuleRef {
                        project: telos_type_meta::identity::StableProjectRef::Builtin {
                            namespace: BUILTIN_UNIVERSE.namespace.into(),
                            version: BUILTIN_UNIVERSE.version.into(),
                        },
                        path: module_path,
                    },
                    path: Box::new([binding.name.into()]),
                };
                self.typing_registry.register_nominal_binding(decl_ref, class_id);
            }

            // Non-Universe class objects are created by module initializers, so
            // their callable metadata is bound after initialization below.
            self.pending_metadata_pool = Some((metadata_pool_id, metadata_bundle.clone()));
            self.pending_metadata_project_universe = Some(program.project_universe.clone());
            self.pending_route_arm_lowering = program.modules.iter().map(|(id, compiled)| (id.clone(), compiled.lowering.clone())).collect();
        }

        Ok(())
    }

    /// Binds runtime callable metadata for one materialized class.
    ///
    /// This is also the on-demand bootstrap path for Universe declarations;
    /// the final Universe-wide sweep remains the completeness pass.
    pub(crate) fn bind_metadata_for_class(&mut self, class_id: crate::heap::ClassId) -> PhResult<()> {
        let module_id = self
            .classes
            .iter()
            .find(|(_, candidate)| **candidate == class_id)
            .map(|(key, _)| self.heap.module(key.module).id.clone());
        // Universe source modules can execute checked sends before the final
        // post-bootstrap `bind_universe_metadata_callables` sweep. Do not
        // defer their metadata here: the canonical Pool-0 declaration records
        // are already loaded before source execution, so bind the exact class
        // on demand just like any other declaration. The later bulk sweep is
        // idempotent and remains the completeness pass.
        let class_name = self.heap.class(class_id).name.clone();
        let known_declaration = self.typing_registry.declaration_for_nominal(class_id).cloned().or_else(|| {
            module_id
                .as_ref()
                .and_then(|id| self.typing_registry.declaration_identity(id, &class_name).cloned())
        });
        if let Some(target_declaration) = known_declaration {
            let found = self.typing_registry.pools().iter().enumerate().find_map(|(pool_idx, loaded)| {
                loaded
                    .bundle
                    .declarations
                    .iter()
                    .find(|record| record.declaration == target_declaration)
                    .map(|record| {
                        (
                            crate::typing::handle::MetadataPoolId(pool_idx as u32),
                            std::sync::Arc::clone(&loaded.bundle),
                            record.clone(),
                        )
                    })
            });
            if let Some((pool_id, bundle, declaration)) = found {
                self.bind_declaration_method_semantics(class_id, pool_id, &bundle, &declaration);
                if let (Some(module_id), Some(projects)) = (module_id.as_ref(), self.pending_metadata_project_universe.clone())
                    && let Some(lowering) = self.pending_route_arm_lowering.get(module_id).cloned()
                {
                    let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
                    let _ = self.bind_route_arm_metadata_for_class(class_id, &declaration.declaration, &lowering, &identity_context);
                }
                return Ok(());
            }
        }
        let Some((metadata_pool_id, metadata_bundle)) = self.pending_metadata_pool.clone() else {
            return Ok(());
        };
        let Some(module_id) = module_id else {
            return Ok(());
        };

        let stable_module = telos_semantic::metadata::stable_identity::to_stable_module_with_context(
            &module_id,
            &telos_semantic::metadata::stable_identity::StableIdentityContext::new(
                self.pending_metadata_project_universe.as_ref().expect("pending metadata project universe"),
            ),
        );
        for declaration in metadata_bundle
            .declarations
            .iter()
            .filter(|record| record.declaration.module == stable_module && record.declaration.path.last().is_some_and(|name| name.as_ref() == class_name))
        {
            self.bind_declaration_method_semantics(class_id, metadata_pool_id, &metadata_bundle, declaration);
            // Route arms are not entries of the method dictionary. A class
            // reached during its own module's initializer has not had the
            // post-initialization route-arm pass yet, so bind its arms here.
            // This is best effort: the post-initialization pass re-runs the
            // binding and reports any inconsistency.
            if let (Some(lowering), Some(projects)) = (
                self.pending_route_arm_lowering.get(&module_id).cloned(),
                self.pending_metadata_project_universe.clone(),
            ) {
                let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
                let _ = self.bind_route_arm_metadata_for_class(class_id, &declaration.declaration, &lowering, &identity_context);
            }
        }
        Ok(())
    }

    fn bind_declaration_method_semantics(
        &mut self,
        class_id: crate::heap::ClassId,
        metadata_pool_id: crate::typing::handle::MetadataPoolId,
        metadata_bundle: &telos_type_meta::bundle::SemanticMetadataBundle,
        declaration: &telos_type_meta::declaration::DeclarationTypeRecord,
    ) {
        let instance_methods = self.heap.class(class_id).methods.clone();
        let instance_rest_methods = self.heap.class(class_id).rest_methods.clone();
        let metaclass_id = self.heap.class(class_id).class;
        let class_methods = self.heap.class(metaclass_id).methods.clone();
        let class_rest_methods = self.heap.class(metaclass_id).rest_methods.clone();
        let mut method_semantics = Vec::new();
        let candidates = self
            .typing_registry
            .get_pool(metadata_pool_id)
            .and_then(|pool| pool.callable_candidates(metadata_bundle, declaration));
        let fallback_end = if candidates.is_none() { metadata_bundle.callables.len() } else { 0 };
        if metadata_pool_id.0 == 0 {
            crate::perf_counter!(telos_observability::PerfCounter::MetadataCallableBindRequests, 1);
            crate::perf_counter!(
                telos_observability::PerfCounter::MetadataCallableCandidateVisits,
                candidates.as_ref().map_or(fallback_end, Vec::len)
            );
        }
        let records = candidates.into_iter().flatten().chain(0..fallback_end);
        for record in records {
            let callable = &metadata_bundle.callables[record];
            let (target_methods, target_rest_methods) = if declaration.instance_callables.iter().any(|candidate| candidate == &callable.callable) {
                (&instance_methods, &instance_rest_methods)
            } else if declaration.class_callables.iter().any(|candidate| candidate == &callable.callable) {
                (&class_methods, &class_rest_methods)
            } else if matches!(&callable.callable.owner, telos_type_meta::identity::StableCallableOwnerRef::Declaration(owner) if owner == &declaration.declaration)
            {
                // Inherent `impl` members are owned by the declaration but
                // are not listed among its primary callables.
                match callable.callable.side {
                    telos_type_meta::identity::StableDispatchSide::Instance => (&instance_methods, &instance_rest_methods),
                    telos_type_meta::identity::StableDispatchSide::Class => (&class_methods, &class_rest_methods),
                }
            } else {
                continue;
            };
            let is_rest = callable
                .parameters
                .iter()
                .any(|param| !matches!(param.rest, telos_type_meta::declaration::RestModeRef::None));
            let matched = if is_rest {
                let (base, _, _) = crate::method::decode_selector(&callable.callable.selector);
                let base_sym = self.interner.intern(&base);
                target_rest_methods.get(&base_sym).copied()
            } else {
                let selector = self.interner.intern(&callable.callable.selector);
                target_methods.get(&selector).copied()
            };
            if let Some(method) = matched {
                if matches!(self.heap.method(method).kind, crate::method::MethodKind::RouteHead) {
                    continue;
                }
                method_semantics.push((
                    method,
                    crate::typing::side_table::RuntimeCallableRef {
                        pool: metadata_pool_id,
                        record: telos_type_meta::declaration::CallableRecordId(record as u32),
                    },
                ));
            }
        }
        self.typing_registry.register_nominal_binding(declaration.declaration.clone(), class_id);
        for (method, callable) in method_semantics {
            self.typing_registry.method_semantics.insert(method, callable);
        }
    }

    /// Binds canonical Universe callable metadata (Pool 0) after source-owned
    /// primitives and class aliases are installed.
    pub(crate) fn bind_universe_metadata_callables(&mut self) -> PhResult<()> {
        let pool_id = crate::typing::handle::MetadataPoolId(0);
        let Some(loaded) = self.typing_registry.get_pool(pool_id).cloned() else {
            return Ok(());
        };
        for declaration in &loaded.bundle.declarations {
            let class_id = if let Some(cid) = self.typing_registry.resolve_nominal(&declaration.declaration) {
                Some(cid)
            } else if declaration.declaration.path.len() == 1 {
                let name_sym = self.interner.intern(&declaration.declaration.path[0]);
                telos_semantic::metadata::stable_identity::from_stable_module(&declaration.declaration.module)
                    .ok()
                    .and_then(|module_id| self.module_registry.get(&module_id))
                    .and_then(|record| {
                        self.classes
                            .get(&crate::vm::ClassKey {
                                module: record.object,
                                name: name_sym,
                            })
                            .copied()
                    })
            } else {
                None
            };
            let Some(class_id) = class_id else {
                continue;
            };
            if self.heap.as_class(class_id).is_none() {
                continue;
            }
            self.bind_declaration_method_semantics(class_id, pool_id, &loaded.bundle, declaration);
            if let Some(projects) = self.pending_metadata_project_universe.clone()
                && let Ok(module_id) = telos_semantic::metadata::stable_identity::from_stable_module(&declaration.declaration.module)
                && let Some(lowering) = self.pending_route_arm_lowering.get(&module_id).cloned()
            {
                let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
                self.bind_route_arm_metadata_for_class(class_id, &declaration.declaration, &lowering, &identity_context)?;
            }
        }
        Ok(())
    }

    /// Binds callable metadata to the exact executable methods of a typed
    /// route. The class dictionary contains only the route head, so arm
    /// identity comes from the source `CallableId` plus its canonical lowering
    /// rank, checked against the rank retained on each runtime arm.
    fn bind_route_arm_metadata_for_class(
        &mut self,
        class_id: crate::heap::ClassId,
        stable_declaration: &telos_type_meta::identity::StableDeclarationRef,
        lowering: &crate::modules::semantic_lowering::ModuleLoweringSemantics,
        identity_context: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
    ) -> PhResult<()> {
        use telos_semantic::identity::DispatchSide;

        // A descendant's local arm can occupy a different rank in its
        // effective route. Bind that local executable to its exact source
        // record; inherited aliases keep the metadata of their frozen leaf.
        let effective_local = lowering
            .effective_route_arms
            .iter()
            .filter_map(|((receiver, callable), spec)| (callable.try_declaration_owner() == Some(receiver)).then_some((callable, spec)));
        let declared_only = lowering.route_arms.iter().filter(|(callable, _)| {
            callable
                .try_declaration_owner()
                .is_none_or(|owner| !lowering.effective_route_arms.contains_key(&(owner.clone(), (*callable).clone())))
        });
        for (callable, spec) in effective_local.chain(declared_only) {
            let Some(owner) = callable.try_declaration_owner() else {
                // Conformance and detached module callables are bound at their
                // exact compilation site, where their MethodObject is known.
                continue;
            };
            if telos_semantic::metadata::stable_identity::to_stable_declaration_with_context(owner, identity_context) != *stable_declaration {
                continue;
            }
            let signature = lowering
                .callable_signatures
                .get(callable)
                .ok_or_else(|| RuntimeError::Internal(format!("typed route lowering has no callable signature for {callable:?}")))?;

            let target_class = match callable.side {
                DispatchSide::Instance => class_id,
                DispatchSide::Class => self.heap.class(class_id).class,
            };
            let selector_text = crate::compiler::lib::runtime_callable_selector(signature);
            let selector = self.interner.intern(&selector_text);
            let head = self.heap.class(target_class).get_method(selector).ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "typed route callable {callable:?} has no runtime route head for declaration {stable_declaration:?}"
                ))
            })?;
            let arms = match self.heap.method(head).route.as_deref() {
                Some(crate::method::MethodRoute::Head { arms }) => arms,
                _ => {
                    return Err(RuntimeError::Internal(format!("typed route callable {callable:?} resolves to a non-route method head")).into());
                }
            };
            if arms.len() != usize::from(spec.arm_count) {
                return Err(RuntimeError::Internal(format!(
                    "typed route callable {callable:?} expects {} runtime arms, found {}",
                    spec.arm_count,
                    arms.len()
                ))
                .into());
            }

            let mut exact_arm = None;
            for arm in arms.iter().flatten().copied() {
                let Some(crate::method::MethodRoute::Arm(runtime_arm)) = self.heap.method(arm).route.as_deref() else {
                    continue;
                };
                if runtime_arm.rank == spec.rank && runtime_arm.arm_count == spec.arm_count && exact_arm.replace(arm).is_some() {
                    return Err(RuntimeError::Internal(format!(
                        "typed route callable {callable:?} has multiple runtime arms at canonical rank {}",
                        spec.rank
                    ))
                    .into());
                }
            }
            let method = exact_arm
                .ok_or_else(|| RuntimeError::Internal(format!("typed route callable {callable:?} has no runtime arm at canonical rank {}", spec.rank)))?;
            if self.resolve_symbol(self.heap.method(method).signature.selector) != selector_text.as_str() {
                return Err(RuntimeError::Internal(format!(
                    "typed route callable {callable:?} resolved to a runtime method with a different selector"
                ))
                .into());
            }

            let stable_callable = telos_semantic::metadata::stable_identity::to_stable_callable_with_context(callable, identity_context);
            let metadata_ref = self
                .typing_registry
                .lookup_callable_metadata(&stable_callable)
                .ok_or_else(|| RuntimeError::Internal(format!("typed route callable metadata is missing for {stable_callable:?}")))?;
            let metadata = self
                .typing_registry
                .get_pool(metadata_ref.pool)
                .and_then(|pool| pool.bundle.callables.get(metadata_ref.record.0 as usize))
                .ok_or_else(|| RuntimeError::Internal(format!("typed route callable metadata is unavailable for {stable_callable:?}")))?;
            if metadata.callable != stable_callable {
                return Err(RuntimeError::Internal(format!(
                    "typed route callable metadata identity mismatch: record {:?} vs requested {:?}",
                    metadata.callable, stable_callable
                ))
                .into());
            }

            let runtime_callable = crate::typing::side_table::RuntimeCallableRef {
                pool: metadata_ref.pool,
                record: metadata_ref.record,
            };
            self.typing_registry
                .method_semantics
                .insert_if_consistent(method, runtime_callable)
                .map_err(|existing| {
                    RuntimeError::Internal(format!(
                        "typed route arm {method:?} at rank {} already has conflicting callable metadata {existing:?}; requested {runtime_callable:?}",
                        spec.rank
                    ))
                })?;
        }
        Ok(())
    }

    pub(crate) fn bind_non_universe_metadata_callables(&mut self, program: &CompiledProgram) -> PhResult<()> {
        let Some(ref metadata_bundle) = program.semantic_metadata else {
            return Ok(());
        };
        let Some((_, metadata_bundle)) = self.pending_metadata_pool.clone() else {
            return Ok(());
        };

        let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&program.project_universe);
        for module_id in program.modules.keys() {
            if module_id.project.is_universe() {
                continue;
            }
            let Some(compiled_module) = program.modules.get(module_id) else {
                continue;
            };
            let stable_module = telos_semantic::metadata::stable_identity::to_stable_module_with_context(module_id, &identity_context);
            for declaration in metadata_bundle.declarations.iter().filter(|record| record.declaration.module == stable_module) {
                let Some(name) = declaration.declaration.path.last() else {
                    continue;
                };
                let Some(module_object) = self.module_registry.get(module_id).map(|record| record.object) else {
                    continue;
                };
                let Some(slot) = self.heap.module(module_object).slot_of(self.interner.intern(name)) else {
                    continue;
                };
                let Some(class_id) = self.heap.module(module_object).get_by_slot(slot).and_then(|value| value.as_obj()) else {
                    continue;
                };
                if self.heap.as_class(class_id).is_none() {
                    continue;
                }

                self.bind_metadata_for_class(class_id)?;
                self.bind_route_arm_metadata_for_class(class_id, &declaration.declaration, &compiled_module.lowering, &identity_context)?;
            }
        }
        Ok(())
    }

    /// Compiles and attaches a source closure for `id` using precomputed bindings.
    pub fn compile_program_module_closure(&mut self, id: &telos_modules::ModuleId, source: &str, program: &CompiledProgram) -> PhResult<crate::heap::ObjRef> {
        self.validate_program_compile_mode(program)?;
        let obj_ref = self
            .module_registry
            .get(id)
            .ok_or_else(|| RuntimeError::Internal(format!("module {id} not found in registry")))?
            .object;
        let mut bindings = CompileBindings::from_executable_linked_program(&program.linked, id);
        if let (Some(b), Some(snapshot)) = (bindings.as_mut(), program.semantic_snapshot.as_ref()) {
            if let Some(alias) = snapshot.cli_derivation_aliases.get(id) {
                b.register_runtime_module_alias(&alias.local_alias, &alias.cli_root_module);
            }
            for alias in snapshot.recipe_aliases.get(id).into_iter().flatten() {
                b.register_runtime_module_alias(&alias.name, &alias.provider);
            }
        }
        let observe = program.observe_expectations && id == &program.entry;
        let closure = if let Some(unit) = program.semantic_snapshot.as_ref().and_then(|s| s.sources.get(id)) {
            let source_id = self.heap.module_mut(obj_ref).push_source(Arc::new(source.to_string()));
            self.compile_ast_as_with_bindings_observed(
                obj_ref,
                source_id,
                (*unit.program).clone(),
                crate::compiler::lib::UnitKind::File,
                bindings,
                observe,
            )?
        } else {
            self.compile_closure_as_with_bindings_observed(obj_ref, source, crate::compiler::lib::UnitKind::File, bindings, observe)?
        };
        self.heap.module_mut(obj_ref).closure = Some(closure);
        if let Some(compiled_mod) = program.modules.get(id) {
            self.materialize_module_function_routes_for_module(id, &compiled_mod.interface)?;
        }
        Ok(closure)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_type_meta::bundle::SemanticMetadataBundle;
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::header::*;

    fn test_bundle(semantic_model_version: u32) -> Arc<SemanticMetadataBundle> {
        Arc::new(SemanticMetadataBundle {
            header: SemanticMetadataHeader {
                schema_version: TYPE_METADATA_SCHEMA_VERSION,
                semantic_model_version,
                producer: ProducerIdentity("test".into()),
                producer_version: "1".into(),
                native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
                profile: MetadataProfile::RuntimePublic,
                features: MetadataFeatures::default(),
                identity_scheme: ArtifactIdentityScheme::V1Standard,
                source_fingerprint: Fingerprint128::ZERO,
                interface_fingerprint: Fingerprint128::ZERO,
            },
            kinds: Box::new([]),
            types: Box::new([]),
            scoped_types: Box::new([]),
            parameters: Box::new([]),
            generic_signatures: Box::new([]),
            declarations: Box::new([]),
            static_domains: Box::new([]),
            static_values: Box::new([]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            aliases: Box::new([]),
            callables: Box::new([]),
            fields: Box::new([]),
            module_roots: Box::new([]),
            runtime_roots: Box::new([]),
            occurrences: Box::new([]),
            extensions: Box::new([]),
        })
    }

    #[test]
    fn data_construction_remap_distinguishes_p7_root_from_source_exact_placeholder() {
        use crate::typing::{MetadataPoolId, RuntimeTypeRecipe, RuntimeTypeRef};
        use telos_type_meta::type_node::TypeNodeId;

        let target = MetadataPoolId(9);
        let p7 = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(7),
        });
        assert_eq!(
            remap_data_construction_type_recipe(p7, target),
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: target,
                node: TypeNodeId(7),
            })
        );

        let source_only = RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base {
            pool: MetadataPoolId(u32::MAX),
            node: TypeNodeId(3),
        });
        assert_eq!(
            remap_data_construction_type_recipe(source_only, target),
            source_only,
            "source-only exact metadata must never alias a P7 node by numeric index"
        );
    }

    #[test]
    fn trait_requirement_call_environment_uses_the_installed_module_pool() {
        use crate::modules::semantic_lowering::{LoweringSite, LoweringSiteKind, ModuleLoweringSemantics, TraitRequirementInvocationSpec};
        use crate::typing::{MetadataPoolId, RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
        use telos_common::{range::SourceRange, selector::Selector};
        use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
        use telos_semantic::traits::TraitRequirementId;
        use telos_type_meta::{StableTypeParameterOwnerRef, StableTypeParameterRef, type_node::TypeNodeId};

        let module = telos_modules::ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "Strategy".into());
        let selector = Selector::try_decode_exact("draw(drawData)").expect("selector");
        let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
        let stable_callable = telos_semantic::metadata::stable_identity::to_stable_callable(&callable);
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Callable(stable_callable.clone()),
            index: 0,
        };
        let site = LoweringSite::new(
            telos_modules::SourceId("test".into()),
            SourceRange { start: 0, end: 1 },
            LoweringSiteKind::TraitRequirementInvoke,
        );
        let mut lowering = ModuleLoweringSemantics::new(module);
        lowering.trait_requirement_invocations.insert(
            site.clone(),
            TraitRequirementInvocationSpec {
                requirement: TraitRequirementId {
                    owner,
                    selector,
                    side: DispatchSide::Instance,
                },
                requirement_slot: 0,
                call_environment_recipe: Some(Arc::new(RuntimeCallEnvironmentRecipe {
                    callable: stable_callable,
                    bindings: Box::new([(
                        parameter,
                        RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                            pool: MetadataPoolId(0),
                            node: TypeNodeId(204),
                        }),
                    )]),
                    conformance_slots: Box::new([]),
                })),
                call_selector: None,
            },
        );

        remap_lowering_metadata_pool(&mut lowering, MetadataPoolId(3));

        let recipe = lowering.trait_requirement_invocations[&site].call_environment_recipe.as_ref().expect("recipe");
        assert_eq!(
            recipe.bindings[0].1,
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(3),
                node: TypeNodeId(204),
            })
        );
    }

    #[test]
    fn packed_conditional_siblings_use_the_installed_module_pool() {
        use crate::modules::semantic_lowering::{
            ExistentialEvidenceRecipe, ExistentialPackRecipe, ExistentialPackSpec, ExistentialViewRecipe, ModuleLoweringSemantics, RuntimeDiscriminator,
        };
        use crate::typing::{MetadataPoolId, RuntimeConformanceSlotRecipe as Slot, RuntimeTypeRecipe, RuntimeTypeRef};
        use telos_common::{range::SourceRange, selector::Selector};
        use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
        use telos_type_meta::{StableTypeParameterOwnerRef, StableTypeParameterRef, type_node::TypeNodeId};

        let module = telos_modules::ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "Example".into());
        let view = telos_semantic::traits::TraitRef::new(owner.clone(), Box::new([]) as Box<[_]>);
        let selector = Selector::getter("detail").unwrap();
        let callable = CallableId::new(owner, selector.clone(), DispatchSide::Instance);
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Callable(telos_semantic::metadata::stable_identity::to_stable_callable(&callable)),
            index: 0,
        };
        let evidence = |pool| {
            let direct = Slot::DerivedConditional {
                callable: callable.clone(),
                selector: selector.clone(),
                type_bindings: Box::new([(parameter.clone(), RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base { pool, node: TypeNodeId(8) }))]),
                nested_slots: Box::new([]),
            };
            let default = Slot::Selection {
                callable: callable.clone(),
                selector: selector.clone(),
                nested_slots: Box::new([(3, direct.clone())]),
            };
            ExistentialEvidenceRecipe {
                views: Box::new([ExistentialViewRecipe {
                    trait_ref: view.clone(),
                    slots: Box::new([None, Some(direct), Some(default)]),
                }]),
            }
        };
        let pack = |pool| ExistentialPackSpec {
            target_trait_ref: view.clone(),
            recipe: ExistentialPackRecipe::Union {
                alternatives: Box::new([(RuntimeDiscriminator::Any, evidence(pool))]),
            },
        };
        let site = SourceRange { start: 1, end: 2 };
        let mut lowering = ModuleLoweringSemantics::new(module);
        lowering.existential_packs.insert(site, pack(MetadataPoolId(0)));
        remap_lowering_metadata_pool(&mut lowering, MetadataPoolId(2));
        assert_eq!(lowering.existential_packs[&site], pack(MetadataPoolId(2)));
    }

    #[test]
    fn iteration_and_assumed_family_requirement_recipes_use_installed_module_pool() {
        use crate::modules::semantic_lowering::{
            CallableReferenceLoweringSpec, ForIterationLoweringSpec, ForIterationRequirementSpec, LoweringSite, LoweringSiteKind, ModuleLoweringSemantics,
            PositionalExpansionLoweringSpec, TraitRequirementInvocationSpec,
        };
        use crate::typing::{MetadataPoolId, RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
        use telos_common::{range::SourceRange, selector::Selector};
        use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
        use telos_semantic::traits::TraitRequirementId;
        use telos_semantic::types::id::TypeId;
        use telos_type_meta::{StableTypeParameterOwnerRef, StableTypeParameterRef, type_node::TypeNodeId};

        let module = telos_modules::ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "Strategy".into());
        let selector = Selector::try_decode_exact("draw(drawData)").expect("selector");
        let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
        let stable_callable = telos_semantic::metadata::stable_identity::to_stable_callable(&callable);
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Callable(stable_callable.clone()),
            index: 0,
        };
        let invocation = |node| TraitRequirementInvocationSpec {
            requirement: TraitRequirementId {
                owner: owner.clone(),
                selector: selector.clone(),
                side: DispatchSide::Instance,
            },
            requirement_slot: 0,
            call_environment_recipe: Some(Arc::new(RuntimeCallEnvironmentRecipe {
                callable: stable_callable.clone(),
                bindings: Box::new([(
                    parameter.clone(),
                    RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                        pool: MetadataPoolId(0),
                        node: TypeNodeId(node),
                    }),
                )]),
                conformance_slots: Box::new([]),
            })),
            call_selector: None,
        };
        let span = SourceRange { start: 0, end: 1 };
        let source = telos_modules::SourceId("test".into());
        let mut lowering = ModuleLoweringSemantics::new(module);

        lowering.for_iteration_lanes.insert(
            span,
            ForIterationLoweringSpec {
                source: span,
                item_type: TypeId(1),
                iterator_type: TypeId(2),
                iterator: ForIterationRequirementSpec::Requirement(invocation(301)),
                next: ForIterationRequirementSpec::Requirement(invocation(302)),
            },
        );
        lowering.positional_expansions.insert(
            SourceRange { start: 2, end: 3 },
            PositionalExpansionLoweringSpec {
                source: SourceRange { start: 2, end: 3 },
                item_type: TypeId(3),
                iterator_type: TypeId(4),
                iterator: ForIterationRequirementSpec::Requirement(invocation(303)),
                next: ForIterationRequirementSpec::Requirement(invocation(304)),
            },
        );
        let family_site = LoweringSite::new(source.clone(), SourceRange { start: 4, end: 5 }, LoweringSiteKind::CallableReference);
        lowering.callable_references.insert(
            family_site.clone(),
            CallableReferenceLoweringSpec::MakeAssumedFamily {
                invocation: invocation(305),
                result_type: Some(RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                    pool: MetadataPoolId(0),
                    node: TypeNodeId(307),
                })),
            },
        );
        let pattern_family_site = LoweringSite::new(source, SourceRange { start: 6, end: 7 }, LoweringSiteKind::CallableReference);
        lowering.callable_references.insert(
            pattern_family_site.clone(),
            CallableReferenceLoweringSpec::MakeUnboundFamily {
                spec: telos_semantic::checker::associated::BehavioralFamilySpec::Pattern(
                    telos_common::selector::SelectorPattern::try_decode_pattern("draw(...)").expect("pattern selector"),
                ),
                callable: false,
                admitted_members: Box::new([]),
                conditional_members: Box::new([]),
                trait_invocation: None,
                pattern_trait_invocations: Box::new([]),
                pattern_assumed_invocations: Box::new([(0, invocation(306))]),
                pattern_existential_invocations: Box::new([]),
            },
        );

        let target_pool = MetadataPoolId(9);
        remap_lowering_metadata_pool(&mut lowering, target_pool);

        let remapped_recipe = |spec: &TraitRequirementInvocationSpec| spec.call_environment_recipe.as_ref().expect("call environment recipe").bindings[0].1;
        let check_node = |spec: &TraitRequirementInvocationSpec, node| {
            assert_eq!(
                remapped_recipe(spec),
                RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                    pool: target_pool,
                    node: TypeNodeId(node),
                })
            );
        };

        let lane = &lowering.for_iteration_lanes[&span];
        let ForIterationRequirementSpec::Requirement(iterator) = &lane.iterator else {
            panic!("expected requirement-based iterator");
        };
        let ForIterationRequirementSpec::Requirement(next) = &lane.next else {
            panic!("expected requirement-based next");
        };
        check_node(iterator, 301);
        check_node(next, 302);

        let expansion = &lowering.positional_expansions[&SourceRange { start: 2, end: 3 }];
        let ForIterationRequirementSpec::Requirement(iterator) = &expansion.iterator else {
            panic!("expected requirement-based positional iterator");
        };
        let ForIterationRequirementSpec::Requirement(next) = &expansion.next else {
            panic!("expected requirement-based positional next");
        };
        check_node(iterator, 303);
        check_node(next, 304);

        let CallableReferenceLoweringSpec::MakeAssumedFamily { invocation, result_type } = &lowering.callable_references[&family_site] else {
            panic!("expected assumed family");
        };
        check_node(invocation, 305);
        assert_eq!(
            *result_type,
            Some(RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: target_pool,
                node: TypeNodeId(307),
            }))
        );

        let CallableReferenceLoweringSpec::MakeUnboundFamily {
            pattern_assumed_invocations, ..
        } = &lowering.callable_references[&pattern_family_site]
        else {
            panic!("expected pattern unbound family");
        };
        assert_eq!(pattern_assumed_invocations.len(), 1);
        check_node(&pattern_assumed_invocations[0].1, 306);
    }

    #[test]
    fn attribute_physical_type_recipe_is_remapped_to_the_module_pool() {
        use crate::modules::semantic_lowering::{
            AttributeProtocolWitnessLoweringSpec, AttributeRepresentationLoweringSpec, ModuleLoweringSemantics, StaticConstantRuntimeDescriptor,
        };
        use crate::typing::{MetadataPoolId, RuntimeConformanceSlotRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;
        use telos_semantic::attribute_analysis::{AttributeApplicationId, AttributeOwnerId, AttributeStorageId};
        use telos_semantic::identity::{DeclarationId, DispatchSide, FieldId};
        use telos_semantic::traits::TraitRequirementId;
        use telos_type_meta::type_node::TypeNodeId;

        let module = telos_modules::ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "PhysicalOwner".into());
        let field = FieldId::new(owner.clone(), "value", DispatchSide::Instance);
        let storage = AttributeStorageId::Field(field.clone());
        let attribute = DeclarationId::new(module.clone(), "Packed".into());
        let application = AttributeApplicationId {
            owner: AttributeOwnerId::Field(field),
            declaration: attribute,
            name: "Packed".into(),
            occurrence: 0,
        };
        let requirement = TraitRequirementId {
            owner: DeclarationId::new(module.clone(), "StorageRepresentation".into()),
            selector: Selector::try_decode_exact("initialize(_)").expect("canonical selector"),
            side: DispatchSide::Instance,
        };
        let witness = || AttributeProtocolWitnessLoweringSpec {
            requirement: requirement.clone(),
            recipe: RuntimeConformanceSlotRecipe::Forwarded(0),
        };
        let mut lowering = ModuleLoweringSemantics::new(module);
        lowering.attribute_representations.insert(
            storage.clone(),
            AttributeRepresentationLoweringSpec {
                application,
                range: SourceRange { start: 0, end: 0 },
                storage: storage.clone(),
                representation: Arc::new(StaticConstantRuntimeDescriptor::Materialized(
                    telos_semantic::materialization::MaterializationDescriptor::Unit,
                )),
                evidence: Default::default(),
                physical_type: RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                    pool: MetadataPoolId(0),
                    node: TypeNodeId(7),
                }),
                initialize_witness: witness(),
                read_witness: witness(),
                write_witness: witness(),
            },
        );

        let target = MetadataPoolId(9);
        remap_lowering_metadata_pool(&mut lowering, target);

        assert_eq!(
            lowering
                .attribute_representations
                .get(&storage)
                .expect("representation remains installed")
                .physical_type,
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: target,
                node: TypeNodeId(7),
            }),
        );
    }

    #[test]
    fn metadata_bundle_installation_validates_canonical_compatibility() {
        let mut vm = VM::new_kernel();
        let pool0 = vm
            .install_semantic_metadata_bundle(test_bundle(SEMANTIC_MODEL_VERSION))
            .expect("pool 0 installs");
        assert_eq!(pool0.0, 0);

        let pool1 = vm
            .install_semantic_metadata_bundle(test_bundle(SEMANTIC_MODEL_VERSION))
            .expect("compatible pool installs");
        assert_eq!(pool1.0, 1);

        let err = vm
            .install_semantic_metadata_bundle(test_bundle(SEMANTIC_MODEL_VERSION + 1))
            .expect_err("incompatible pool must fail");
        assert!(err.to_string().contains("semantic model version"));
    }

    #[test]
    fn universe_callable_metadata_can_be_rebound_on_demand_before_bulk_sweep() {
        let mut vm = VM::new();
        let option = vm.universe.classes.option_class;
        let selector = vm.get_or_intern("isSome");
        let method = vm.heap.class(option).get_method(selector).expect("Option source method is installed");
        let expected = vm
            .typing_registry
            .method_semantics
            .get(method)
            .expect("completed bootstrap binds Option callable metadata");

        vm.typing_registry.method_semantics.remove(method);
        assert_eq!(vm.typing_registry.method_semantics.get(method), None);

        vm.bind_metadata_for_class(option).expect("canonical Universe metadata rebinds on demand");
        assert_eq!(vm.typing_registry.method_semantics.get(method), Some(expected));
    }

    #[test]
    fn typed_route_arm_reflection_resolves_its_exact_callable_metadata() {
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        use crate::typing::side_table::RuntimeCallableRef;
        use telos_semantic::identity::DeclarationId;
        use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_callable_with_context};

        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(
            "base class Base {}\n\
             class Specific is Base {}\n\
             class Router {\n\
               choose(_ value: Base) -> Int { 1 }\n\
               choose(_ value: Specific) -> Int { 2 }\n\
             }\n",
        )))
        .expect("typed route source compiles");
        let entry_module = program.entry.clone();
        let compiled_module = program.modules.get(&entry_module).expect("entry module exists");
        let router_declaration = DeclarationId::new(entry_module.clone(), "Router".into());
        let mut route_callables = compiled_module
            .lowering
            .route_arms
            .iter()
            .filter(|(callable, _)| callable.try_declaration_owner() == Some(&router_declaration) && callable.selector.encode() == "choose(_)")
            .map(|(callable, route)| (callable.clone(), route.rank))
            .collect::<Vec<_>>();
        route_callables.sort_by_key(|(callable, _)| callable.local.0);
        assert_eq!(route_callables.len(), 2, "both source declarations are typed route arms");
        assert_eq!(
            route_callables.iter().map(|(callable, rank)| (callable.local.0, *rank)).collect::<Vec<_>>(),
            vec![(0, 1), (1, 0)],
            "specificity rank differs from source declaration order"
        );

        let mut vm = VM::new();
        vm.run_compiled(&program).expect("typed route module initializes");
        let module_object = vm.module_registry.get(&entry_module).expect("entry module is registered").object;
        let router_symbol = vm.interner.find("Router").expect("Router symbol exists");
        let router_class = vm
            .heap
            .module(module_object)
            .get(router_symbol)
            .and_then(|value| value.as_obj())
            .expect("Router class is initialized");
        let selector_symbol = vm.interner.find("choose(_)").expect("route selector exists");
        let route_head = vm.heap.class(router_class).get_method(selector_symbol).expect("Router has one route head");
        let arms = match vm.heap.method(route_head).route.as_deref() {
            Some(crate::method::MethodRoute::Head { arms }) => arms,
            _ => panic!("choose(_) resolves to a route head"),
        };
        let identity_context = StableIdentityContext::new(&program.project_universe);

        for (callable, expected_rank) in route_callables {
            let method = arms
                .iter()
                .flatten()
                .copied()
                .find(|method| {
                    matches!(
                        vm.heap.method(*method).route.as_deref(),
                        Some(crate::method::MethodRoute::Arm(route)) if route.rank == expected_rank
                    )
                })
                .expect("runtime route arm retains its canonical rank");
            let stable_callable = to_stable_callable_with_context(&callable, &identity_context);
            let expected = vm
                .typing_registry
                .lookup_callable_metadata(&stable_callable)
                .expect("compiled callable metadata exists");
            assert_eq!(
                vm.typing_registry.method_semantics.get(method),
                Some(RuntimeCallableRef {
                    pool: expected.pool,
                    record: expected.record,
                }),
                "route arm rank {expected_rank} resolves its own callable metadata"
            );
            let record = vm
                .typing_registry
                .get_pool(expected.pool)
                .and_then(|pool| pool.bundle.callables.get(expected.record.0 as usize))
                .expect("route arm callable record exists");
            assert_eq!(record.callable, stable_callable);
        }
    }
}
