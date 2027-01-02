//! Source-free relocation of validated portable executable semantic side tables.

use crate::chunk::{
    ConditionalFamilyDescriptor, ConditionalFamilyEntry, ExecutableSemanticPool, ExecutableTraitInvocationSpec, ExecutableTraitSelectionTarget,
};
use crate::error::{PhError, PhResult, RuntimeError};
use crate::modules::semantic_lowering::{
    AnonymousProductConstructionKind, AnonymousProductConstructionLoweringSpec, DataComponentLoweringSpec, DataConstructionLoweringSpec,
    DataDeclarationLoweringSpec, EnumLoweringSpec, ExecutableFamilyCandidate, ExecutableFamilyCandidateSet, ExecutableFamilyDescriptor, ExecutableFamilyEntry,
    ExecutableFamilyTarget, ExecutableInvocationTarget, ExecutableRestMode, ExistentialEvidenceRecipe, ExistentialPackRecipe, CheckedExistentialPackSpec, ExistentialPackSpec,
    ExistentialRequirementInvocationSpec, ExistentialViewRecipe, RuntimeDiscriminator, TraitRequirementInvocationSpec, VariantConstructionLoweringSpec,
    VariantFieldLoweringSpec, VariantLoweringSpec,
};
use crate::product::{ProductComponentSpec, ProductLayoutSpec, ProductSlotRepr};
use crate::typing::{
    RuntimeCallEnvironmentRecipe, RuntimeCallableParameter, RuntimeConformanceSlotRecipe, RuntimeKindRef, RuntimeOverlayKindNode, RuntimeOverlayTypeNode,
    RuntimeOverlayTypeParameter, RuntimeRecordField, RuntimeRecordRow, RuntimeStaticArgument, RuntimeTupleElement, RuntimeTypeRecipe, RuntimeTypeRef,
};
use crate::vm::VM;
use std::cell::Cell;
use std::sync::Arc;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorSlot};
use telos_compiler_artifact::executable::constant::{SelectorBaseV1, SelectorKindPatternV1, SelectorKindV1, SelectorPatternV1, SelectorSlotV1};
use telos_compiler_artifact::executable::prototype::ConstantId;
use telos_compiler_artifact::executable::semantic as portable;
use telos_semantic::enum_semantics::VariantShape;
use telos_semantic::identity::{DataComponentId, DataConstructorId, VariantFieldId};
use telos_semantic::metadata::stable_identity::{
    from_stable_callable, from_stable_declaration, from_stable_dispatch_side, from_stable_module, from_stable_variant,
};
use telos_semantic::traits::TraitRequirementId;
use telos_semantic::types::family::{FamilyMemberTypeKind, FamilyOperationShape};
use telos_type_meta::generic::{StableTypeParameterOwnerRef, StableTypeParameterRef};

fn internal(message: impl Into<String>) -> PhError {
    RuntimeError::Internal(message.into()).into()
}

/// Relocated semantic pool plus chunk-level structural-surface type tests and
/// variant-construction specializations.
pub(crate) type MaterializedSemanticPool = (
    ExecutableSemanticPool,
    Vec<Arc<crate::typing::membership::SurfaceTestSpec>>,
    Vec<Arc<VariantConstructionLoweringSpec>>,
);

pub(crate) fn materialize_semantic_pool(
    vm: &mut VM,
    source: &portable::PortableSemanticPoolV1,
    local_constants: &[ConstantId],
    native_anchors: &[telos_compiler_artifact::executable::compatibility::PortableNativeAnchorV1],
) -> PhResult<MaterializedSemanticPool> {
    let mut relocator = SemanticPoolRelocator::new(vm, source, local_constants, native_anchors);
    let surfaces = source
        .type_test_surfaces
        .iter()
        .map(|spec| relocator.surface_test(spec).map(Arc::new))
        .collect::<PhResult<Vec<_>>>()?;
    let variant_constructions = source
        .variant_constructions
        .iter()
        .map(|row| {
            let variant = from_stable_variant(&row.variant).map_err(internal)?;
            let type_recipe = relocator.runtime_type_recipe(&row.type_recipe)?;
            Ok(Arc::new(VariantConstructionLoweringSpec {
                variant,
                arity: row.arity,
                exact_type: None,
                type_recipe,
            }))
        })
        .collect::<PhResult<Vec<_>>>()?;
    Ok((relocator.materialize()?, surfaces, variant_constructions))
}

pub(super) fn materialize_runtime_type_recipe(
    vm: &mut VM,
    source: &portable::PortableSemanticPoolV1,
    local_constants: &[ConstantId],
    recipe: &portable::PortableRuntimeTypeRecipeV1,
) -> PhResult<RuntimeTypeRecipe> {
    SemanticPoolRelocator::new(vm, source, local_constants, &[]).runtime_type_recipe(recipe)
}

struct SemanticPoolRelocator<'a> {
    vm: &'a mut VM,
    source: &'a portable::PortableSemanticPoolV1,
    local_constants: &'a [ConstantId],
    native_anchors: &'a [telos_compiler_artifact::executable::compatibility::PortableNativeAnchorV1],
    type_memo: Vec<Option<RuntimeTypeRef>>,
    type_active: Vec<bool>,
    kind_memo: Vec<Option<RuntimeKindRef>>,
    kind_active: Vec<bool>,
    data_constructions: Vec<Arc<DataConstructionLoweringSpec>>,
    call_environments: Vec<Arc<RuntimeCallEnvironmentRecipe>>,
}

impl<'a> SemanticPoolRelocator<'a> {
    fn new(
        vm: &'a mut VM,
        source: &'a portable::PortableSemanticPoolV1,
        local_constants: &'a [ConstantId],
        native_anchors: &'a [telos_compiler_artifact::executable::compatibility::PortableNativeAnchorV1],
    ) -> Self {
        Self {
            vm,
            source,
            local_constants,
            native_anchors,
            type_memo: vec![None; source.type_recipes.len()],
            type_active: vec![false; source.type_recipes.len()],
            kind_memo: vec![None; source.kind_recipes.len()],
            kind_active: vec![false; source.kind_recipes.len()],
            data_constructions: Vec::with_capacity(source.data_constructions.len()),
            call_environments: Vec::with_capacity(source.call_environments.len()),
        }
    }

    fn materialize(mut self) -> PhResult<ExecutableSemanticPool> {
        let mut output = ExecutableSemanticPool::new();

        for row in &self.source.enum_specs {
            output.enum_specs.push(Arc::new(self.enum_spec(row)?));
        }

        for row in &self.source.variant_targets {
            let variant = from_stable_variant(row).map_err(internal)?;
            let index = u16::try_from(output.variant_targets.len()).map_err(|_| internal("artifact variant target count exceeds u16"))?;
            if output.variant_target_index.insert(variant.clone(), index).is_some() {
                return Err(internal("validated artifact contains duplicate runtime variant target"));
            }
            output.variant_targets.push(variant);
        }

        for row in &self.source.data_specs {
            output.data_specs.push(Arc::new(self.data_spec(row)?));
        }

        for row in &self.source.data_targets {
            let owner = from_stable_declaration(row).map_err(internal)?;
            let constructor = DataConstructorId::new(owner);
            let index = u16::try_from(output.data_targets.len()).map_err(|_| internal("artifact data target count exceeds u16"))?;
            if output.data_target_index.insert(constructor.clone(), index).is_some() {
                return Err(internal("validated artifact contains duplicate runtime data target"));
            }
            output.data_targets.push(constructor);
        }

        for row in self.source.data_constructions.clone() {
            let construction = Arc::new(self.data_construction(&row)?);
            self.data_constructions.push(Arc::clone(&construction));
            output.data_constructions.push(construction);
            output.data_construction_caches.push(Cell::new(None));
        }

        for row in self.source.anonymous_products.clone() {
            output.anonymous_product_specs.push(Arc::new(self.anonymous_product(&row)?));
        }

        for row in self.source.call_environments.clone() {
            let recipe = Arc::new(self.call_environment(&row)?);
            self.call_environments.push(Arc::clone(&recipe));
            output.call_environment_recipes.push(recipe);
        }

        for row in self.source.associated_targets.clone() {
            output.associated_targets.push(self.invocation_target(&row)?);
            output.associated_target_caches.push(Cell::new(None));
        }

        for row in self.source.family_descriptors.clone() {
            let entries = row
                .entries
                .iter()
                .map(|entry| {
                    Ok(ExecutableFamilyEntry {
                        operation: family_operation(&entry.operation),
                        member_kind: match &entry.member_kind {
                            portable::PortableFamilyMemberKindV1::Value => FamilyMemberTypeKind::Value,
                            portable::PortableFamilyMemberKindV1::Callable => FamilyMemberTypeKind::Callable,
                        },
                        target: self.family_target(&entry.target)?,
                    })
                })
                .collect::<PhResult<Vec<_>>>()?;
            output.family_descriptors.push(Arc::new(ExecutableFamilyDescriptor {
                entries: entries.into_boxed_slice(),
            }));
        }

        for row in self.source.conditional_families.clone() {
            let entries = row
                .entries
                .iter()
                .map(|entry| self.conditional_family_entry(entry))
                .collect::<PhResult<Vec<_>>>()?;
            output.conditional_family_descriptors.push(ConditionalFamilyDescriptor {
                entries: entries.into_boxed_slice(),
            });
        }

        for (index, row) in self.source.acquired_families.iter().enumerate() {
            let members = row
                .members
                .iter()
                .map(|member| {
                    let selector = Selector::try_decode_exact(&member.selector).map_err(|e| internal(e.to_string()))?;
                    let domain = if member.positional_rest || member.labeled_rest {
                        telos_common::selector::SelectorDomain::with_rest(selector, member.positional_rest, member.labeled_rest)
                    } else {
                        telos_common::selector::SelectorDomain::exact(selector)
                    };
                    Ok(crate::modules::semantic_lowering::ExecutableAcquiredFamilyMember {
                        callable: from_stable_callable(&member.callable).map_err(internal)?,
                        domain,
                    })
                })
                .collect::<PhResult<Vec<_>>>()?;
            output.acquired_family_descriptors.push(crate::chunk::AcquiredFamilyDescriptor {
                members: Arc::from(members.into_boxed_slice()),
                conditional: row.conditional,
                trait_invocations: self
                    .source
                    .trait_family_members
                    .iter()
                    .filter(|entry| entry.inventory as usize == index)
                    .map(|entry| (entry.member, entry.invocation))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                assumed_invocations: self
                    .source
                    .assumed_family_members
                    .iter()
                    .filter(|entry| entry.inventory as usize == index)
                    .map(|entry| (entry.member, entry.invocation))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                existential_invocations: self
                    .source
                    .existential_family_members
                    .iter()
                    .filter(|entry| entry.inventory as usize == index)
                    .map(|entry| (entry.member, entry.invocation))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            });
        }

        output.family_operations = self.source.family_operations.iter().map(family_operation).collect();

        for row in self.source.family_candidate_sets.clone() {
            let candidates = row
                .candidates
                .iter()
                .map(|candidate| {
                    Ok(ExecutableFamilyCandidate {
                        operation: family_operation(&candidate.operation),
                        target: candidate.target.as_ref().map(|target| self.invocation_target(target)).transpose()?,
                    })
                })
                .collect::<PhResult<Vec<_>>>()?;
            output.family_candidate_sets.push(ExecutableFamilyCandidateSet {
                candidates: candidates.into_boxed_slice(),
            });
        }

        for row in self.source.trait_invocations.clone() {
            output.runtime_trait_invocations.push(self.trait_invocation(&row)?);
        }

        for row in &self.source.trait_requirement_invocations {
            let call_environment_recipe = row
                .call_environment
                .map(|id| {
                    self.call_environments
                        .get(id.0 as usize)
                        .cloned()
                        .ok_or_else(|| internal(format!("trait requirement call environment {} is absent", id.0)))
                })
                .transpose()?;
            output.trait_requirement_invocations.push(TraitRequirementInvocationSpec {
                requirement: trait_requirement(&row.requirement)?,
                requirement_slot: row.requirement_slot,
                call_environment_recipe,
                call_selector: None,
            });
        }

        for row in &self.source.existential_requirement_invocations {
            let decl = from_stable_declaration(&row.trait_ref).map_err(internal)?;
            output.existential_requirement_invocations.push(ExistentialRequirementInvocationSpec {
                trait_ref: telos_semantic::traits::TraitRef {
                    declaration: decl,
                    arguments: Box::new([]),
                },
                requirement: trait_requirement(&row.requirement)?,
                view_hint: row.view_hint,
                slot: row.slot,
                erases_self_result: row.erases_self_result,
                call_selector: None,
            });
        }

        for entry in &self.source.trait_call_selectors {
            let selector = Selector::try_decode_exact(&entry.call_selector).map_err(|error| internal(error.to_string()))?;
            match &entry.target {
                portable::PortableTraitCallTargetV1::TraitInvocation { index } => {
                    let spec = output
                        .runtime_trait_invocations
                        .get_mut(*index as usize)
                        .ok_or_else(|| internal(format!("trait call selector target {} is absent", index)))?;
                    spec.call_selector = Some(selector);
                }
                portable::PortableTraitCallTargetV1::TraitRequirementInvocation { index } => {
                    let spec = output
                        .trait_requirement_invocations
                        .get_mut(*index as usize)
                        .ok_or_else(|| internal(format!("trait requirement call selector target {} is absent", index)))?;
                    spec.call_selector = Some(selector);
                }
                portable::PortableTraitCallTargetV1::ExistentialRequirementInvocation { index } => {
                    let spec = output
                        .existential_requirement_invocations
                        .get_mut(*index as usize)
                        .ok_or_else(|| internal(format!("existential requirement call selector target {} is absent", index)))?;
                    spec.call_selector = Some(selector);
                }
            }
        }

        for row in &self.source.existential_packs {
            let target_decl = from_stable_declaration(&row.target_trait_ref).map_err(internal)?;
            let pack_spec = self.existential_pack(row, target_decl)?;
            output.existential_packs.push(pack_spec);
        }
        for row in &self.source.checked_existential_packs {
            output.checked_existential_packs.push(CheckedExistentialPackSpec {
                target_trait_ref: telos_semantic::traits::TraitRef::new(from_stable_declaration(&row.target_trait_ref).map_err(internal)?, []),
                target: self.runtime_type_recipe(&row.target)?,
            });
        }
        for row in &self.source.type_tests {
            output.type_tests.push(Arc::new(crate::typing::membership::ReifiedTypeTestSpec {
                target: self.runtime_type_recipe(&row.target)?,
                viewer: from_stable_module(&row.viewer).map_err(internal)?,
            }));
        }
        for row in &self.source.runtime_test_carriers {
            let bound = self.runtime_type_recipe(&row.bound)?;
            let result_carrier = row.result_carrier.as_ref().map(|recipe| self.runtime_type_recipe(recipe)).transpose()?;
            output.runtime_test_carriers.push(Arc::new(crate::typing::membership::RuntimeTestCarrierSpec {
                bound,
                result_carrier,
                viewer: from_stable_module(&row.viewer).map_err(internal)?,
            }));
        }
        for recipe in &self.source.exact_value_types {
            output.exact_value_types.push(self.runtime_type_recipe(recipe)?);
        }
        for row in &self.source.runtime_intrinsics {
            let callable = materialize_runtime_intrinsic_callable(&row.callable).map_err(internal)?;
            let authority = runtime_intrinsic_authority(&row.authority);
            let (native_key, wrapper_certificate) = match (&row.native_anchor, &row.authority) {
                (Some(anchor_id), portable::PortableRuntimeIntrinsicAuthorityV1::ExactCallable) => {
                    let anchor = self
                        .native_anchors
                        .get(anchor_id.0 as usize)
                        .ok_or_else(|| internal(format!("runtime intrinsic native anchor {} is out of bounds", anchor_id.0)))?;
                    let key = telos_native_surface::NATIVE_SURFACE_CATALOG
                        .iter()
                        .map(|record| record.surface.key)
                        .find(|key| crate::native::primitive_binding_key(*key) == anchor.binding_key)
                        .ok_or_else(|| {
                            internal(format!(
                                "runtime intrinsic native anchor '{}' does not match any canonical primitive key",
                                anchor.binding_key
                            ))
                        })?;
                    (Some(key), None)
                }
                (Some(_), portable::PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { .. }) => {
                    return Err(internal("runtime intrinsic site with CertifiedWrapper authority must not carry native_anchor"));
                }
                (None, portable::PortableRuntimeIntrinsicAuthorityV1::ExactCallable) => {
                    if !self.native_anchors.is_empty() {
                        return Err(internal(
                            "Universe runtime intrinsic site with ExactCallable authority is missing native_anchor",
                        ));
                    }
                    let binding = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical()
                        .binding_for_callable(&callable)
                        .ok_or_else(|| internal(format!("package runtime intrinsic callable {:?} is not in canonical registry", callable)))?;
                    (binding.native_key, None)
                }
                (None, portable::PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { certificate }) => {
                    let cert = self
                        .source
                        .runtime_intrinsic_wrapper_certificates
                        .get(certificate.0 as usize)
                        .ok_or_else(|| internal(format!("runtime intrinsic wrapper certificate {} is out of bounds", certificate.0)))?
                        .clone();
                    let delegated = materialize_runtime_intrinsic_callable(&cert.delegated_callable).map_err(internal)?;
                    let binding = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical()
                        .binding_for_callable(&delegated)
                        .ok_or_else(|| internal(format!("certified wrapper delegated callable {:?} is not in canonical registry", delegated)))?;
                    (binding.native_key, Some(cert))
                }
            };
            output.runtime_intrinsic_proofs.push(crate::chunk::ExecutableRuntimeIntrinsicProof {
                operation: runtime_intrinsic_operation(&row.operation),
                callable,
                representation: runtime_representation_proof(&row.representation),
                authority,
                coverage: runtime_intrinsic_coverage(&row.coverage),
                native_key,
                orientation: row.orientation.as_ref().map(runtime_bilateral_orientation),
                wrapper_certificate,
            });
        }

        output.type_parameter_class_receivers = self
            .source
            .type_parameter_class_receivers
            .iter()
            .map(type_parameter)
            .collect::<PhResult<Vec<_>>>()?;

        if !self.source.console_intrinsics.is_empty() {
            output.console_intrinsics = crate::artifact::console_intrinsic::decode_console_intrinsics(&self.source.console_intrinsics).map_err(internal)?;
        }

        // Artifact chunks carry only runtime trait evidence. The semantic proof
        // rows are a source-compiler projection input and are intentionally not
        // reconstructed from durable executable data.
        output.trait_invocations = Vec::new();

        Ok(output)
    }

    fn enum_spec(&self, row: &portable::PortableEnumSpecV1) -> PhResult<EnumLoweringSpec> {
        let owner = from_stable_declaration(&row.owner).map_err(internal)?;
        let representation = match &row.representation {
            portable::PortableAdtRepresentationV1::OptionImmediate => crate::adt::RuntimeAdtRepresentation::NativeOption,
            portable::PortableAdtRepresentationV1::TaggedHeap => crate::adt::RuntimeAdtRepresentation::General,
            portable::PortableAdtRepresentationV1::BoolImmediate => crate::adt::RuntimeAdtRepresentation::NativeBool,
        };
        let variants = row
            .variants
            .iter()
            .map(|variant| {
                let id = from_stable_variant(&variant.variant).map_err(internal)?;
                let shape = match &variant.shape {
                    portable::PortableVariantShapeV1::Singleton => VariantShape::Singleton,
                    portable::PortableVariantShapeV1::Positional { .. } => VariantShape::Constructor,
                    portable::PortableVariantShapeV1::Named { .. } => {
                        return Err(internal("portable named enum payload has no current executable lowering representation"));
                    }
                };
                let payload_fields = variant
                    .fields
                    .iter()
                    .map(|field| VariantFieldLoweringSpec {
                        id: VariantFieldId::new(id.clone(), field.index),
                        local_name: field.local_name.clone().into_boxed_str(),
                        slot: field.slot,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                Ok(VariantLoweringSpec {
                    id,
                    shape,
                    payload_fields,
                    layout: variant.layout.as_ref().map(product_layout),
                })
            })
            .collect::<PhResult<Vec<_>>>()?;
        Ok(EnumLoweringSpec {
            owner,
            representation,
            variants: variants.into_boxed_slice(),
        })
    }

    fn data_spec(&self, row: &portable::PortableDataSpecV1) -> PhResult<DataDeclarationLoweringSpec> {
        let owner = from_stable_declaration(&row.owner).map_err(internal)?;
        let components = row
            .components
            .iter()
            .map(|component| DataComponentLoweringSpec {
                id: DataComponentId::new(owner.clone(), component.index),
                local_name: component.local_name.clone().into_boxed_str(),
                logical_index: component.logical_index,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Ok(DataDeclarationLoweringSpec {
            owner,
            layout: row.layout.as_ref().map(product_layout),
            components,
        })
    }

    fn data_construction(&mut self, row: &portable::PortableDataConstructionV1) -> PhResult<DataConstructionLoweringSpec> {
        let owner = from_stable_declaration(&row.constructor).map_err(internal)?;
        Ok(DataConstructionLoweringSpec {
            constructor: DataConstructorId::new(owner),
            exact_type: None,
            type_recipe: self.runtime_type_recipe(&row.type_recipe)?,
            layout: product_layout(&row.layout),
            argument_to_component: row.argument_to_component.clone().into_boxed_slice(),
            component_to_logical: row.component_to_logical.clone().into_boxed_slice(),
        })
    }

    fn anonymous_product(&mut self, row: &portable::PortableAnonymousProductV1) -> PhResult<AnonymousProductConstructionLoweringSpec> {
        let kind = match &row.kind {
            portable::PortableAnonymousProductKindV1::Tuple { positional_len, labels } => AnonymousProductConstructionKind::Tuple {
                positional_len: *positional_len,
                labels: labels.iter().cloned().map(String::into_boxed_str).collect::<Vec<_>>().into_boxed_slice(),
            },
            portable::PortableAnonymousProductKindV1::Record {
                logical_keys,
                source_to_logical,
            } => AnonymousProductConstructionKind::Record {
                logical_keys: logical_keys.iter().map(field_key).collect::<PhResult<Vec<_>>>()?.into_boxed_slice(),
                source_to_logical: source_to_logical.clone().into_boxed_slice(),
            },
            portable::PortableAnonymousProductKindV1::Pack { positional_len, labels } => AnonymousProductConstructionKind::Pack {
                positional_len: *positional_len,
                labels: labels.iter().cloned().map(String::into_boxed_str).collect::<Vec<_>>().into_boxed_slice(),
            },
        };
        Ok(AnonymousProductConstructionLoweringSpec {
            kind,
            layout: product_layout(&row.layout),
            type_recipe: self.runtime_type_recipe(&row.type_recipe)?,
        })
    }

    fn call_environment(&mut self, row: &portable::PortableCallEnvironmentV1) -> PhResult<RuntimeCallEnvironmentRecipe> {
        Ok(RuntimeCallEnvironmentRecipe {
            callable: row.callable.clone(),
            bindings: row
                .bindings
                .iter()
                .map(|binding| Ok((type_parameter(&binding.parameter)?, self.runtime_type_recipe(&binding.recipe)?)))
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            conformance_slots: row
                .conformance_slots
                .iter()
                .map(|slot| self.conformance_slot(slot))
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
        })
    }

    fn conformance_slot(&mut self, row: &portable::PortableConformanceSlotV1) -> PhResult<RuntimeConformanceSlotRecipe> {
        Ok(match row {
            portable::PortableConformanceSlotV1::Selection { callable, selector, nested } => RuntimeConformanceSlotRecipe::Selection {
                callable: from_stable_callable(callable).map_err(internal)?,
                selector: exact_selector_pattern(selector)?,
                nested_slots: nested
                    .iter()
                    .map(|entry| Ok((entry.slot, self.conformance_slot(&entry.recipe)?)))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
            },
            portable::PortableConformanceSlotV1::Packed { invocation } => {
                RuntimeConformanceSlotRecipe::Packed(Arc::new(ExistentialRequirementInvocationSpec {
                    trait_ref: telos_semantic::traits::TraitRef::new(from_stable_declaration(&invocation.trait_ref).map_err(internal)?, Vec::new()),
                    requirement: trait_requirement(&invocation.requirement)?,
                    view_hint: invocation.view_hint,
                    slot: invocation.slot,
                    erases_self_result: invocation.erases_self_result,
                    call_selector: None,
                }))
            }
            portable::PortableConformanceSlotV1::Forwarded { slot } => RuntimeConformanceSlotRecipe::Forwarded(*slot),
            portable::PortableConformanceSlotV1::DerivedConditional {
                callable,
                selector,
                bindings,
                nested,
            } => RuntimeConformanceSlotRecipe::DerivedConditional {
                callable: from_stable_callable(callable).map_err(internal)?,
                selector: exact_selector_pattern(selector)?,
                type_bindings: bindings
                    .iter()
                    .map(|binding| Ok((type_parameter(&binding.parameter)?, self.runtime_type_recipe(&binding.recipe)?)))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
                nested_slots: nested
                    .iter()
                    .map(|entry| Ok((entry.slot, self.conformance_slot(&entry.recipe)?)))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
            },
        })
    }

    fn existential_pack(
        &mut self,
        row: &portable::PortableExistentialPackSpecV1,
        target_decl: telos_semantic::identity::DeclarationId,
    ) -> PhResult<ExistentialPackSpec> {
        let recipe = if row.alternatives.len() == 1 && row.alternatives[0].discriminator.is_none() {
            let ev = self.existential_evidence(&row.alternatives[0].evidence)?;
            ExistentialPackRecipe::Exact(ev)
        } else {
            let mut alternatives = Vec::with_capacity(row.alternatives.len());
            for alt in &row.alternatives {
                let disc = match &alt.discriminator {
                    Some(decl) => RuntimeDiscriminator::Class(decl.clone()),
                    None => RuntimeDiscriminator::Any,
                };
                let ev = self.existential_evidence(&alt.evidence)?;
                alternatives.push((disc, ev));
            }
            ExistentialPackRecipe::Union {
                alternatives: alternatives.into_boxed_slice(),
            }
        };
        Ok(ExistentialPackSpec {
            target_trait_ref: telos_semantic::traits::TraitRef {
                declaration: target_decl,
                arguments: Box::new([]),
            },
            recipe,
        })
    }

    fn existential_evidence(&mut self, row: &portable::PortableExistentialEvidenceRecipeV1) -> PhResult<ExistentialEvidenceRecipe> {
        let mut views = Vec::with_capacity(row.views.len());
        for view_row in &row.views {
            let decl = from_stable_declaration(&view_row.trait_ref).map_err(internal)?;
            let max_slot = view_row.slots.iter().map(|s| s.slot as usize).max().map(|m| m + 1).unwrap_or(0);
            let mut slots: Vec<Option<RuntimeConformanceSlotRecipe>> = vec![None; max_slot];
            for slot_entry in &view_row.slots {
                slots[slot_entry.slot as usize] = Some(self.conformance_slot(&slot_entry.recipe)?);
            }
            views.push(ExistentialViewRecipe {
                trait_ref: telos_semantic::traits::TraitRef {
                    declaration: decl,
                    arguments: Box::new([]),
                },
                slots: slots.into_boxed_slice(),
            });
        }
        Ok(ExistentialEvidenceRecipe {
            views: views.into_boxed_slice(),
        })
    }

    fn invocation_target(&mut self, row: &portable::PortableInvocationTargetV1) -> PhResult<ExecutableInvocationTarget> {
        Ok(match row {
            portable::PortableInvocationTargetV1::Behavioral {
                lookup_owner,
                callable,
                operation,
                rest_mode,
            } => ExecutableInvocationTarget::Behavioral {
                lookup_owner: from_stable_declaration(lookup_owner).map_err(internal)?,
                callable: from_stable_callable(callable).map_err(internal)?,
                operation: family_operation(operation),
                rest_mode: rest_mode_value(rest_mode),
            },
            portable::PortableInvocationTargetV1::VariantConstructor { variant } => ExecutableInvocationTarget::VariantConstructor {
                variant: from_stable_variant(variant).map_err(internal)?,
            },
            portable::PortableInvocationTargetV1::DataConstructor { constructor, construction } => {
                let owner = from_stable_declaration(constructor).map_err(internal)?;
                let construction = self
                    .data_constructions
                    .get(*construction as usize)
                    .cloned()
                    .ok_or_else(|| internal(format!("artifact data construction {} is absent", construction)))?;
                ExecutableInvocationTarget::DataConstructor {
                    constructor: DataConstructorId::new(owner),
                    construction,
                }
            }
            portable::PortableInvocationTargetV1::DataComponent { component } => {
                let owner = from_stable_declaration(&component.owner).map_err(internal)?;
                ExecutableInvocationTarget::DataComponent {
                    component: telos_semantic::identity::DataComponentId::new(owner, component.index),
                    logical_index: component.index,
                }
            }
            portable::PortableInvocationTargetV1::Intrinsic { callable, intrinsic } => {
                let intrinsic = telos_semantic::console_intrinsic::ConsoleIntrinsicId::ALL
                    .get(*intrinsic as usize)
                    .copied()
                    .ok_or_else(|| internal(format!("invalid console intrinsic tag {intrinsic}")))?;
                ExecutableInvocationTarget::Intrinsic {
                    callable: from_stable_callable(callable).map_err(internal)?,
                    intrinsic,
                }
            }
        })
    }

    fn family_variant_construction(&mut self, index: u32) -> PhResult<Arc<VariantConstructionLoweringSpec>> {
        let row = self
            .source
            .variant_constructions
            .get(index as usize)
            .cloned()
            .ok_or_else(|| internal("family variant construction is absent"))?;
        Ok(Arc::new(VariantConstructionLoweringSpec {
            variant: from_stable_variant(&row.variant).map_err(internal)?,
            arity: row.arity,
            exact_type: None,
            type_recipe: self.runtime_type_recipe(&row.type_recipe)?,
        }))
    }

    fn family_target(&mut self, row: &portable::PortableFamilyTargetV1) -> PhResult<ExecutableFamilyTarget> {
        Ok(match row {
            portable::PortableFamilyTargetV1::SpecializedSingleton { variant, construction } => ExecutableFamilyTarget::Singleton {
                variant: from_stable_variant(variant).map_err(internal)?,
                construction: Some(self.family_variant_construction(*construction)?),
            },
            portable::PortableFamilyTargetV1::SpecializedVariantConstructor { variant, construction } => ExecutableFamilyTarget::VariantConstructor {
                variant: from_stable_variant(variant).map_err(internal)?,
                construction: Some(self.family_variant_construction(*construction)?),
            },
            portable::PortableFamilyTargetV1::Singleton { variant } => ExecutableFamilyTarget::Singleton {
                variant: from_stable_variant(variant).map_err(internal)?,
                construction: None,
            },
            portable::PortableFamilyTargetV1::Behavioral { target } => ExecutableFamilyTarget::Behavioral {
                target: self.invocation_target(target)?,
            },
            portable::PortableFamilyTargetV1::VariantConstructor { variant } => ExecutableFamilyTarget::VariantConstructor {
                variant: from_stable_variant(variant).map_err(internal)?,
                construction: None,
            },
            portable::PortableFamilyTargetV1::DataConstructor { constructor, construction } => {
                let owner = from_stable_declaration(constructor).map_err(internal)?;
                let construction = self
                    .data_constructions
                    .get(*construction as usize)
                    .cloned()
                    .ok_or_else(|| internal(format!("artifact family data construction {} is absent", construction)))?;
                ExecutableFamilyTarget::DataConstructor {
                    constructor: DataConstructorId::new(owner),
                    construction,
                }
            }
            portable::PortableFamilyTargetV1::DataComponent { component } => {
                let owner = from_stable_declaration(&component.owner).map_err(internal)?;
                ExecutableFamilyTarget::DataComponent {
                    component: telos_semantic::identity::DataComponentId::new(owner, component.index),
                    logical_index: component.index,
                }
            }
        })
    }

    fn conditional_family_entry(&mut self, row: &portable::PortableConditionalFamilyEntryV1) -> PhResult<ConditionalFamilyEntry> {
        let local = self
            .local_constants
            .iter()
            .position(|candidate| *candidate == row.fallback_method)
            .ok_or_else(|| {
                internal(format!(
                    "conditional-family fallback constant {} is not local to its prototype",
                    row.fallback_method.0
                ))
            })?;
        let fallback_method = u16::try_from(local).map_err(|_| internal("conditional-family fallback local constant exceeds u16"))?;
        let call_environment_recipe = row
            .call_environment
            .map(|id| {
                self.call_environments
                    .get(id.0 as usize)
                    .cloned()
                    .ok_or_else(|| internal(format!("conditional-family call environment {} is absent", id.0)))
            })
            .transpose()?;
        Ok(ConditionalFamilyEntry {
            operation: family_operation(&row.operation),
            selector: self.vm.interner.intern(&row.selector),
            declaring_owner: from_stable_declaration(&row.declaring_owner).map_err(internal)?,
            side: from_stable_dispatch_side(row.side),
            fallback_method,
            call_environment_recipe,
        })
    }

    fn trait_invocation(&mut self, row: &portable::PortableTraitInvocationV1) -> PhResult<ExecutableTraitInvocationSpec> {
        let mut requirement_targets = row
            .requirement_targets
            .iter()
            .map(|target| Ok((trait_requirement(&target.requirement)?, self.trait_target(&target.target)?)))
            .collect::<PhResult<Vec<_>>>()?;
        requirement_targets.sort_by(|(left, _), (right, _)| left.cmp(right));

        Ok(ExecutableTraitInvocationSpec {
            selection: self.trait_target(&row.selection)?,
            selection_is_trait_default: row.selection_is_trait_default,
            requirement: trait_requirement(&row.requirement)?,
            requirement_slot: row.requirement_slot,
            requirement_slots: row
                .requirement_slots
                .iter()
                .map(|slot| Ok((trait_requirement(&slot.requirement)?, slot.slot)))
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            requirement_targets: requirement_targets.into_boxed_slice(),
            antecedent_slots: row
                .antecedent_slots
                .iter()
                .map(|slot| {
                    Ok((
                        slot.slot,
                        self.trait_target(&slot.target)?,
                        Selector::try_decode_exact(&slot.selector).map_err(|error| internal(error.to_string()))?,
                    ))
                })
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            type_bindings: row
                .type_bindings
                .iter()
                .map(|binding| Ok((type_parameter(&binding.parameter)?, self.runtime_type_recipe(&binding.recipe)?)))
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            call_environment_recipe: row
                .call_environment
                .map(|id| {
                    self.call_environments
                        .get(id.0 as usize)
                        .cloned()
                        .ok_or_else(|| internal(format!("trait call environment {} is absent", id.0)))
                })
                .transpose()?,
            call_selector: None,
        })
    }

    fn trait_target(&mut self, row: &portable::PortableTraitSelectionTargetV1) -> PhResult<ExecutableTraitSelectionTarget> {
        Ok(match row {
            portable::PortableTraitSelectionTargetV1::Callable { callable } => {
                ExecutableTraitSelectionTarget::Callable(from_stable_callable(callable).map_err(internal)?)
            }
            portable::PortableTraitSelectionTargetV1::DataComponent { component, .. } => ExecutableTraitSelectionTarget::DataComponent(DataComponentId::new(
                from_stable_declaration(&component.owner).map_err(internal)?,
                component.index,
            )),
        })
    }

    fn runtime_type_recipe(&mut self, row: &portable::PortableRuntimeTypeRecipeV1) -> PhResult<RuntimeTypeRecipe> {
        Ok(match row {
            portable::PortableRuntimeTypeRecipeV1::Closed { ty } => RuntimeTypeRecipe::Closed(self.type_recipe(*ty)?),
            portable::PortableRuntimeTypeRecipeV1::Template { ty } => RuntimeTypeRecipe::Template(self.type_recipe(*ty)?),
        })
    }

    fn type_recipe(&mut self, id: portable::PortableTypeRecipeId) -> PhResult<RuntimeTypeRef> {
        let index = id.0 as usize;
        if let Some(value) = self.type_memo.get(index).and_then(|value| *value) {
            return Ok(value);
        }
        let Some(active) = self.type_active.get_mut(index) else {
            return Err(internal(format!("artifact type recipe {} is absent", id.0)));
        };
        if *active {
            return Err(internal(format!("artifact type recipe {} is cyclic", id.0)));
        }
        *active = true;
        let row = self
            .source
            .type_recipes
            .get(index)
            .cloned()
            .ok_or_else(|| internal(format!("artifact type recipe {} is absent", id.0)))?;

        let result = match row {
            portable::PortableTypeRecipeV1::Canonical { digest } => self.canonical_type(&digest)?,
            portable::PortableTypeRecipeV1::Parameter { parameter } => self.parameter_type(&type_parameter(&parameter)?)?,
            portable::PortableTypeRecipeV1::Applied { origin, arguments } => {
                let origin = self.type_recipe(origin)?;
                let arguments = arguments
                    .into_iter()
                    .map(|argument| self.type_recipe(argument).map(RuntimeStaticArgument::Term))
                    .collect::<PhResult<Vec<_>>>()?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                    origin,
                    arguments: arguments.into_boxed_slice(),
                })
            }
            portable::PortableTypeRecipeV1::Tuple { elements } => {
                let elements = elements
                    .into_iter()
                    .map(|ty| {
                        Ok(RuntimeTupleElement {
                            label: None,
                            ty: self.type_recipe(ty)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                use crate::typing::overlay::RuntimePackRemainder as R;
                self.vm
                    .runtime_typing_context
                    .try_tuple_ref(&self.vm.typing_registry, elements.into_boxed_slice(), R::None, R::None)
                    .ok_or_else(|| internal("invalid artifact Tuple recipe"))?
            }
            portable::PortableTypeRecipeV1::Record { labels, values } => {
                if labels.len() != values.len() {
                    return Err(internal("artifact record type recipe label/value arity mismatch"));
                }
                let fields = labels
                    .into_iter()
                    .zip(values)
                    .map(|(label, ty)| {
                        Ok(RuntimeRecordField {
                            key: telos_semantic::FieldKey::string(label),
                            ty: self.type_recipe(ty)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                self.vm
                    .runtime_typing_context
                    .overlay
                    .type_ref(RuntimeOverlayTypeNode::Record(fields.into_boxed_slice()))
            }
            portable::PortableTypeRecipeV1::Pack { positionals, labels, labeled } => {
                if labels.len() != labeled.len() {
                    return Err(internal("artifact Pack type recipe label/value arity mismatch"));
                }
                let mut elements = Vec::with_capacity(positionals.len() + labels.len());
                for ty in positionals {
                    elements.push(RuntimeTupleElement {
                        label: None,
                        ty: self.type_recipe(ty)?,
                    });
                }
                for (label, ty) in labels.into_iter().zip(labeled) {
                    elements.push(RuntimeTupleElement {
                        label: Some(label.into_boxed_str()),
                        ty: self.type_recipe(ty)?,
                    });
                }
                self.vm
                    .runtime_typing_context
                    .overlay
                    .type_ref(RuntimeOverlayTypeNode::Pack(elements.into_boxed_slice()))
            }
            portable::PortableTypeRecipeV1::Union { members } => {
                let members = members.into_iter().map(|member| self.type_recipe(member)).collect::<PhResult<Vec<_>>>()?;
                self.vm
                    .runtime_typing_context
                    .overlay
                    .type_ref(RuntimeOverlayTypeNode::Union(members.into_boxed_slice()))
            }
            portable::PortableTypeRecipeV1::Dynamic => self
                .vm
                .runtime_typing_context
                .overlay
                .type_ref(RuntimeOverlayTypeNode::Special("Dynamic".into())),
            portable::PortableTypeRecipeV1::Nominal { class } => {
                let class = resolve_class(self.vm, &class)?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class })
            }
            portable::PortableTypeRecipeV1::TupleLabeled { elements } => {
                let elements = elements
                    .into_iter()
                    .map(|element| {
                        Ok(RuntimeTupleElement {
                            label: element.label.map(String::into_boxed_str),
                            ty: self.type_recipe(element.ty)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                use crate::typing::overlay::RuntimePackRemainder as R;
                self.vm
                    .runtime_typing_context
                    .try_tuple_ref(&self.vm.typing_registry, elements.into_boxed_slice(), R::None, R::None)
                    .ok_or_else(|| internal("invalid artifact Tuple recipe"))?
            }
            portable::PortableTypeRecipeV1::OpenTuple {
                elements,
                positional_remainder,
                labeled_remainder,
            } => {
                use crate::typing::overlay::RuntimePackRemainder as R;
                use portable::PortableTupleRemainderV1 as P;
                let elements = elements
                    .into_iter()
                    .map(|element| {
                        Ok(RuntimeTupleElement {
                            label: element.label.map(String::into_boxed_str),
                            ty: self.type_recipe(element.ty)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                let mut tail = |remainder| -> PhResult<R> {
                    Ok(match remainder {
                        P::Closed => R::None,
                        P::Unconstrained => R::Unconstrained,
                        P::Typed { ty } => R::Typed(self.type_recipe(ty)?),
                    })
                };
                let positional = tail(positional_remainder)?;
                let labeled = tail(labeled_remainder)?;
                self.vm
                    .runtime_typing_context
                    .try_tuple_ref(&self.vm.typing_registry, elements.into_boxed_slice(), positional, labeled)
                    .ok_or_else(|| internal("invalid artifact open Tuple recipe"))?
            }
            portable::PortableTypeRecipeV1::RecordKeys { fields } => {
                let fields = fields
                    .into_iter()
                    .map(|field| {
                        Ok(RuntimeRecordField {
                            key: field_key(&field.key)?,
                            ty: self.type_recipe(field.ty)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                self.vm
                    .runtime_typing_context
                    .overlay
                    .type_ref(RuntimeOverlayTypeNode::Record(fields.into_boxed_slice()))
            }
            portable::PortableTypeRecipeV1::Callable { parameters, return_type } => {
                let parameters = parameters
                    .into_iter()
                    .map(|parameter| {
                        Ok(RuntimeCallableParameter {
                            label: parameter.label.map(String::into_boxed_str),
                            ty: self.type_recipe(parameter.ty)?,
                            rest: parameter.rest,
                            rest_mode: None,
                            rest_value: None,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                let return_type = self.type_recipe(return_type)?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                    parameters: parameters.into_boxed_slice(),
                    return_type,
                })
            }
            portable::PortableTypeRecipeV1::CallableExact { parameters, return_type } => {
                let parameters = parameters
                    .into_iter()
                    .map(|parameter| {
                        Ok(RuntimeCallableParameter {
                            label: parameter.label.map(String::into_boxed_str),
                            ty: self.type_recipe(parameter.ty)?,
                            rest: !matches!(parameter.rest_mode, portable::PortableRestModeV1::None),
                            rest_mode: match parameter.rest_mode {
                                portable::PortableRestModeV1::None => None,
                                portable::PortableRestModeV1::Positional => Some(telos_type_meta::declaration::RestModeRef::Positional),
                                portable::PortableRestModeV1::Labeled => Some(telos_type_meta::declaration::RestModeRef::Labeled),
                                portable::PortableRestModeV1::Complete => Some(telos_type_meta::declaration::RestModeRef::Complete),
                            },
                            rest_value: None,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                let return_type = self.type_recipe(return_type)?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                    parameters: parameters.into_boxed_slice(),
                    return_type,
                })
            }
            portable::PortableTypeRecipeV1::CallableContract { parameters, return_type } => {
                let parameters = parameters
                    .into_iter()
                    .map(|parameter| {
                        Ok(RuntimeCallableParameter {
                            label: parameter.label.map(String::into_boxed_str),
                            ty: self.type_recipe(parameter.ty)?,
                            rest: !matches!(parameter.rest_mode, portable::PortableRestModeV1::None),
                            rest_mode: match parameter.rest_mode {
                                portable::PortableRestModeV1::None => None,
                                portable::PortableRestModeV1::Positional => Some(telos_type_meta::declaration::RestModeRef::Positional),
                                portable::PortableRestModeV1::Labeled => Some(telos_type_meta::declaration::RestModeRef::Labeled),
                                portable::PortableRestModeV1::Complete => Some(telos_type_meta::declaration::RestModeRef::Complete),
                            },
                            rest_value: parameter.rest_value.map(|role| match role {
                                portable::PortableRestValueKindV1::Unconstrained => telos_type_meta::declaration::RestValueKindRef::Unconstrained,
                                portable::PortableRestValueKindV1::Element => telos_type_meta::declaration::RestValueKindRef::Element,
                                portable::PortableRestValueKindV1::Lane => telos_type_meta::declaration::RestValueKindRef::Lane,
                            }),
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                let return_type = self.type_recipe(return_type)?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                    parameters: parameters.into_boxed_slice(),
                    return_type,
                })
            }
            portable::PortableTypeRecipeV1::TypeLambda { parameters, body } => {
                let parameters = parameters
                    .into_iter()
                    .map(|parameter| {
                        Ok(RuntimeOverlayTypeParameter {
                            name: parameter.name.into_boxed_str(),
                            kind: self.kind_recipe(parameter.kind)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                let body = self.type_recipe(body)?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::TypeLambda {
                    parameters: parameters.into_boxed_slice(),
                    body,
                })
            }
            portable::PortableTypeRecipeV1::Special { name } => self
                .vm
                .runtime_typing_context
                .overlay
                .type_ref(RuntimeOverlayTypeNode::Special(name.into_boxed_str())),
            portable::PortableTypeRecipeV1::SelfType { class } => {
                let class = class.as_ref().map(|class| resolve_class(self.vm, class)).transpose()?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::SelfType(class))
            }
            portable::PortableTypeRecipeV1::TypePack { elements } => {
                let elements = elements.into_iter().map(|element| self.type_recipe(element)).collect::<PhResult<Vec<_>>>()?;
                self.vm
                    .runtime_typing_context
                    .overlay
                    .type_ref(RuntimeOverlayTypeNode::TypePack(elements.into_boxed_slice()))
            }
            portable::PortableTypeRecipeV1::LabeledTypePack { labels, elements } => {
                if labels.len() != elements.len() {
                    return Err(internal("artifact labeled type-pack recipe label/value arity mismatch"));
                }
                let elements = labels
                    .into_iter()
                    .zip(elements)
                    .map(|(label, element)| {
                        Ok(crate::typing::overlay::RuntimeLabeledTypePackElement {
                            label: label.into_boxed_str(),
                            element: self.type_recipe(element)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?;
                self.vm
                    .runtime_typing_context
                    .overlay
                    .type_ref(RuntimeOverlayTypeNode::LabeledTypePack(elements.into_boxed_slice()))
            }
            portable::PortableTypeRecipeV1::CompleteTypePack { positionals, labeled } => {
                let positionals = self.type_recipe(positionals)?;
                let labeled = self.type_recipe(labeled)?;
                self.vm
                    .runtime_typing_context
                    .overlay
                    .type_ref(RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled })
            }
            portable::PortableTypeRecipeV1::AppliedStatic { origin, arguments } => {
                let origin = self.type_recipe(origin)?;
                let arguments = arguments
                    .into_iter()
                    .map(|argument| self.static_argument(argument))
                    .collect::<PhResult<Vec<_>>>()?;
                self.vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                    origin,
                    arguments: arguments.into_boxed_slice(),
                })
            }
        };

        self.type_active[index] = false;
        self.type_memo[index] = Some(result);
        Ok(result)
    }

    fn static_argument(&mut self, row: portable::PortableStaticTypeArgumentV1) -> PhResult<RuntimeStaticArgument> {
        Ok(match row {
            portable::PortableStaticTypeArgumentV1::Term { ty } => RuntimeStaticArgument::Term(self.type_recipe(ty)?),
            portable::PortableStaticTypeArgumentV1::RecordRow { fields, tail } => RuntimeStaticArgument::RecordRow(RuntimeRecordRow {
                fields: fields
                    .into_iter()
                    .map(|field| {
                        Ok(RuntimeRecordField {
                            key: field_key(&field.key)?,
                            ty: self.type_recipe(field.ty)?,
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
                tail: tail.as_ref().map(type_parameter).transpose()?,
            }),
            portable::PortableStaticTypeArgumentV1::DynamicType => RuntimeStaticArgument::DynamicType,
            portable::PortableStaticTypeArgumentV1::ValueParameter { parameter } => RuntimeStaticArgument::ValueParameter(type_parameter(&parameter)?),
            portable::PortableStaticTypeArgumentV1::Value { digest } => {
                let value = self
                    .vm
                    .typing_registry
                    .canonical_value_for_digest(&digest)
                    .ok_or_else(|| internal("validated artifact canonical static value digest is absent from the installed typing registry"))?;
                RuntimeStaticArgument::Value {
                    pool: value.pool,
                    node: value.node,
                }
            }
        })
    }

    fn kind_recipe(&mut self, id: portable::PortableKindRecipeId) -> PhResult<RuntimeKindRef> {
        let index = id.0 as usize;
        if let Some(value) = self.kind_memo.get(index).and_then(|value| *value) {
            return Ok(value);
        }
        let Some(active) = self.kind_active.get_mut(index) else {
            return Err(internal(format!("artifact kind recipe {} is absent", id.0)));
        };
        if *active {
            return Err(internal(format!("artifact kind recipe {} is cyclic", id.0)));
        }
        *active = true;
        let row = self
            .source
            .kind_recipes
            .get(index)
            .cloned()
            .ok_or_else(|| internal(format!("artifact kind recipe {} is absent", id.0)))?;
        let result = match row {
            portable::PortableKindRecipeV1::Canonical { digest } => self.canonical_kind(&digest)?,
            portable::PortableKindRecipeV1::Type => self.vm.runtime_typing_context.overlay.kind_ref(RuntimeOverlayKindNode::Type),
            portable::PortableKindRecipeV1::Arrow { parameters, result } => {
                let parameters = parameters
                    .into_iter()
                    .map(|parameter| self.kind_recipe(parameter))
                    .collect::<PhResult<Vec<_>>>()?;
                let result = self.kind_recipe(result)?;
                self.vm.runtime_typing_context.overlay.kind_ref(RuntimeOverlayKindNode::Arrow {
                    parameters: parameters.into_boxed_slice(),
                    result: Box::new(result),
                })
            }
        };
        self.kind_active[index] = false;
        self.kind_memo[index] = Some(result);
        Ok(result)
    }

    fn canonical_type(&self, digest: &[u8; 32]) -> PhResult<RuntimeTypeRef> {
        self.vm
            .typing_registry
            .canonical_type_for_digest(digest)
            .ok_or_else(|| internal("validated artifact canonical type digest is absent from the installed typing registry"))
    }

    fn canonical_kind(&self, digest: &[u8; 32]) -> PhResult<RuntimeKindRef> {
        self.vm
            .typing_registry
            .canonical_kind_for_digest(digest)
            .ok_or_else(|| internal("validated artifact canonical kind digest is absent from the installed typing registry"))
    }

    fn parameter_type(&self, parameter: &StableTypeParameterRef) -> PhResult<RuntimeTypeRef> {
        if let Some(found) = self.vm.typing_registry.parameter_type_nodes().get(parameter).copied() {
            return Ok(found);
        }
        Err(internal(format!(
            "validated artifact type parameter {parameter:?} has no installed runtime type node"
        )))
    }
}

fn resolve_class(vm: &VM, reference: &telos_compiler_artifact::executable::constant::StableClassRefV1) -> PhResult<crate::heap::ClassId> {
    let class = vm
        .typing_registry
        .resolve_nominal(&reference.declaration)
        .ok_or_else(|| internal(format!("artifact class {:?} is not materialized", reference.declaration)))?;
    Ok(match reference.side {
        telos_type_meta::identity::StableDispatchSide::Instance => class,
        telos_type_meta::identity::StableDispatchSide::Class => vm.heap.class(class).class,
    })
}

fn product_layout(row: &portable::PortableProductLayoutV1) -> ProductLayoutSpec {
    ProductLayoutSpec::new(
        row.components
            .iter()
            .map(|component| ProductComponentSpec {
                logical_index: component.logical_index,
                repr: match &component.repr {
                    portable::PortableProductSlotReprV1::Int64 => ProductSlotRepr::Int64,
                    portable::PortableProductSlotReprV1::Float64 => ProductSlotRepr::Float64,
                    portable::PortableProductSlotReprV1::Bool => ProductSlotRepr::Bool,
                    portable::PortableProductSlotReprV1::Symbol => ProductSlotRepr::Symbol,
                    portable::PortableProductSlotReprV1::Value => ProductSlotRepr::Value,
                },
            })
            .collect(),
    )
}

/// Materializes the live handler candidates of one proxy-creation handler
/// (PROXY-HANDLER-LIVE).
pub(super) fn interception_handler_live(
    row: &portable::PortableInterceptionHandlerLiveV1,
) -> PhResult<crate::modules::semantic_lowering::InterceptionHandlerLiveSpec> {
    let overrides = row
        .overrides
        .iter()
        .map(|candidate| {
            Ok(crate::modules::semantic_lowering::InterceptionHandlerOverrideSpec {
                target: from_stable_declaration(&candidate.target).map_err(internal)?,
                callable: from_stable_callable(&candidate.callable).map_err(internal)?,
                binder_renames: candidate
                    .binder_renames
                    .iter()
                    .map(|rename| Ok((type_parameter(&rename.renamed)?, type_parameter(&rename.original)?)))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
            })
        })
        .collect::<PhResult<Vec<_>>>()?;
    Ok(crate::modules::semantic_lowering::InterceptionHandlerLiveSpec {
        proven_target: row.proven_target.as_ref().map(from_stable_declaration).transpose().map_err(internal)?,
        overrides: overrides.into_boxed_slice(),
    })
}

pub(super) fn type_parameter(row: &portable::PortableTypeParameterRefV1) -> PhResult<StableTypeParameterRef> {
    Ok(StableTypeParameterRef {
        owner: match &row.owner {
            portable::PortableTypeParameterOwnerV1::Declaration { owner } => StableTypeParameterOwnerRef::Declaration(owner.clone()),
            portable::PortableTypeParameterOwnerV1::Callable { owner } => StableTypeParameterOwnerRef::Callable(owner.clone()),
            portable::PortableTypeParameterOwnerV1::Implementation { owner } => StableTypeParameterOwnerRef::Impl(owner.clone()),
        },
        index: row.index,
    })
}

fn field_key(row: &portable::PortableFieldKeyV1) -> PhResult<telos_semantic::FieldKey> {
    Ok(match row {
        portable::PortableFieldKeyV1::Symbol { text } => telos_semantic::FieldKey::symbol(text.clone()),
        portable::PortableFieldKeyV1::String { text } => telos_semantic::FieldKey::string(text.clone()),
        portable::PortableFieldKeyV1::Integer { decimal } => {
            let value = decimal
                .parse::<num_bigint::BigInt>()
                .map_err(|error| internal(format!("invalid portable integer field key {decimal:?}: {error}")))?;
            telos_semantic::FieldKey::int(value.into())
        }
        portable::PortableFieldKeyV1::Boolean { value } => telos_semantic::FieldKey::bool(*value),
    })
}

fn family_operation(row: &portable::PortableFamilyOperationV1) -> FamilyOperationShape {
    FamilyOperationShape {
        kind: match &row.kind {
            portable::PortableSelectorKindV1::Getter => telos_common::selector::SelectorKind::Getter,
            portable::PortableSelectorKindV1::Setter => telos_common::selector::SelectorKind::Setter,
            portable::PortableSelectorKindV1::Method => telos_common::selector::SelectorKind::Method,
            portable::PortableSelectorKindV1::SubscriptGet => telos_common::selector::SelectorKind::SubscriptGet,
            portable::PortableSelectorKindV1::SubscriptSet => telos_common::selector::SelectorKind::SubscriptSet,
        },
        slots: row
            .slots
            .iter()
            .map(|slot| match slot {
                portable::PortableSelectorSlotV1::Positional => telos_common::selector::SelectorSlot::Positional,
                portable::PortableSelectorSlotV1::Label { label } => telos_common::selector::SelectorSlot::Label(label.clone()),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    }
}

fn rest_mode_value(row: &portable::PortableRestModeV1) -> ExecutableRestMode {
    match row {
        portable::PortableRestModeV1::None => ExecutableRestMode::None,
        portable::PortableRestModeV1::Positional => ExecutableRestMode::Positional,
        portable::PortableRestModeV1::Labeled => ExecutableRestMode::Labeled,
        portable::PortableRestModeV1::Complete => ExecutableRestMode::Complete,
    }
}

fn trait_requirement(row: &portable::PortableTraitRequirementV1) -> PhResult<TraitRequirementId> {
    Ok(TraitRequirementId {
        owner: from_stable_declaration(&row.owner).map_err(internal)?,
        selector: Selector::try_decode_exact(&row.selector).map_err(|error| internal(error.to_string()))?,
        side: from_stable_dispatch_side(row.side),
    })
}

fn exact_selector_pattern(row: &SelectorPatternV1) -> PhResult<Selector> {
    if row.has_gap || !row.suffix.is_empty() {
        return Err(internal("runtime conformance selector must be an exact selector pattern"));
    }
    let kind = match &row.kind {
        SelectorKindPatternV1::Exact { kind } => match kind {
            SelectorKindV1::Getter => SelectorKind::Getter,
            SelectorKindV1::Setter => SelectorKind::Setter,
            SelectorKindV1::Method => SelectorKind::Method,
            SelectorKindV1::SubscriptGet => SelectorKind::SubscriptGet,
            SelectorKindV1::SubscriptSet => SelectorKind::SubscriptSet,
        },
        SelectorKindPatternV1::Any | SelectorKindPatternV1::AnyNamed | SelectorKindPatternV1::NamedAccessors | SelectorKindPatternV1::AnySubscript => {
            return Err(internal("runtime conformance selector pattern is not exact"));
        }
    };
    let base = match &row.base {
        SelectorBaseV1::Named { name } => SelectorBase::Named(name.clone()),
        SelectorBaseV1::Subscript => SelectorBase::Subscript,
        SelectorBaseV1::Any => return Err(internal("runtime conformance selector base must not be wildcard")),
    };
    let slots = row
        .prefix
        .iter()
        .map(|slot| match slot {
            SelectorSlotV1::Positional => SelectorSlot::Positional,
            SelectorSlotV1::Label { label } => SelectorSlot::Label(label.clone()),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    Selector::new(base, kind, slots).map_err(|error| internal(error.to_string()))
}

// Structural-surface type-test relocation (`SurfaceTestSpec`).
impl SemanticPoolRelocator<'_> {
    fn surface_test(&mut self, row: &portable::PortableSurfaceTestSpecV1) -> PhResult<crate::typing::membership::SurfaceTestSpec> {
        Ok(crate::typing::membership::SurfaceTestSpec {
            classes: row.classes.clone().into_boxed_slice(),
            reified: row
                .reified
                .iter()
                .map(|recipe| self.runtime_type_recipe(recipe))
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            surfaces: row
                .surfaces
                .iter()
                .map(|surface| self.surface_row(surface))
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            terms: row
                .terms
                .iter()
                .map(|term| self.surface_term(term))
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            viewer: from_stable_module(&row.viewer).map_err(internal)?,
        })
    }

    fn surface_row(&mut self, row: &portable::PortableSurfaceRowV1) -> PhResult<crate::typing::membership::SurfaceRowSpec> {
        use crate::typing::membership::{SurfaceEntrySpec, SurfaceRestEntrySpec, SurfaceRowSpec};
        Ok(SurfaceRowSpec {
            is_recursive: row.is_recursive,
            entries: row
                .entries
                .iter()
                .map(|entry| {
                    Ok(SurfaceEntrySpec {
                        selector: entry.selector.as_str().into(),
                        optional: entry.optional,
                        arms: self.surface_arms(&entry.arms)?,
                    })
                })
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            rest_entries: row
                .rest_entries
                .iter()
                .map(|entry| {
                    Ok(SurfaceRestEntrySpec {
                        domain: match &entry.domain {
                            portable::PortableSurfaceRestDomainV1::LegacyPattern(pattern) => {
                                super::materialize::portable_selector_pattern(pattern.clone())?.into()
                            }
                            portable::PortableSurfaceRestDomainV1::Declared { encoded } => {
                                let domain = telos_common::selector::SurfaceRestDomain::try_decode(encoded).map_err(|e| internal(e.to_string()))?;
                                if !matches!(domain, telos_common::selector::SurfaceRestDomain::Declared(_)) {
                                    return Err(internal("invalid declared structural rest domain"));
                                }
                                domain
                            }
                        },
                        optional: entry.optional,
                        arms: self.surface_arms(&entry.arms)?,
                    })
                })
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            closed: row.closed,
        })
    }

    fn surface_arms(&mut self, arms: &[portable::PortableSurfaceArmV1]) -> PhResult<Box<[crate::typing::membership::SurfaceArmSpec]>> {
        arms.iter()
            .map(|arm| {
                Ok(crate::typing::membership::SurfaceArmSpec {
                    is_final: arm.is_final,
                    routable: arm.routable,
                    parameters: self.surface_params(&arm.parameters)?,
                    return_type: self.surface_term(&arm.return_type)?,
                })
            })
            .collect::<PhResult<Vec<_>>>()
            .map(Vec::into_boxed_slice)
    }

    fn surface_params(&mut self, parameters: &[portable::PortableSurfaceParamV1]) -> PhResult<Box<[crate::typing::membership::SurfaceParamSpec]>> {
        use crate::typing::membership::{SurfaceParamSpec, SurfaceRestMode};
        parameters
            .iter()
            .map(|parameter| {
                Ok(SurfaceParamSpec {
                    label: parameter.label.as_deref().map(Into::into),
                    rest: match parameter.rest {
                        portable::PortableSurfaceRestModeV1::None => SurfaceRestMode::None,
                        portable::PortableSurfaceRestModeV1::Positional | portable::PortableSurfaceRestModeV1::PositionalContract { .. } => {
                            SurfaceRestMode::Positional
                        }
                        portable::PortableSurfaceRestModeV1::Labeled | portable::PortableSurfaceRestModeV1::LabeledContract { .. } => SurfaceRestMode::Labeled,
                        portable::PortableSurfaceRestModeV1::Complete | portable::PortableSurfaceRestModeV1::CompleteContract { .. } => {
                            SurfaceRestMode::Complete
                        }
                    },
                    rest_value: parameter.rest.value_kind().map(|role| match role {
                        portable::PortableRestValueKindV1::Unconstrained => telos_type_meta::declaration::RestValueKindRef::Unconstrained,
                        portable::PortableRestValueKindV1::Element => telos_type_meta::declaration::RestValueKindRef::Element,
                        portable::PortableRestValueKindV1::Lane => telos_type_meta::declaration::RestValueKindRef::Lane,
                    }),
                    ty: self.surface_term(&parameter.ty)?,
                })
            })
            .collect::<PhResult<Vec<_>>>()
            .map(Vec::into_boxed_slice)
    }

    fn surface_elements(
        &mut self,
        elements: &[portable::PortableSurfaceTupleElementV1],
    ) -> PhResult<Box<[crate::typing::membership::SurfaceTupleElementSpec]>> {
        elements
            .iter()
            .map(|element| {
                Ok(crate::typing::membership::SurfaceTupleElementSpec {
                    label: element.label.as_deref().map(Into::into),
                    ty: self.surface_term(&element.ty)?,
                })
            })
            .collect::<PhResult<Vec<_>>>()
            .map(Vec::into_boxed_slice)
    }

    fn surface_remainder(&mut self, row: &portable::PortableSurfaceTupleRemainderV1) -> PhResult<crate::typing::membership::SurfaceTupleRemainderSpec> {
        use crate::typing::membership::SurfaceTupleRemainderSpec;
        Ok(match row {
            portable::PortableSurfaceTupleRemainderV1::None => SurfaceTupleRemainderSpec::None,
            portable::PortableSurfaceTupleRemainderV1::Unconstrained => SurfaceTupleRemainderSpec::Unconstrained,
            portable::PortableSurfaceTupleRemainderV1::Typed { ty } => SurfaceTupleRemainderSpec::Typed(Box::new(self.surface_term(ty)?)),
        })
    }

    fn surface_record(&mut self, row: &portable::PortableSurfaceRecordV1) -> PhResult<crate::typing::membership::SurfaceRecordSpec> {
        use crate::typing::membership::{SurfaceRecordFieldSpec, SurfaceRecordSpec, SurfaceRecordTailSpec};
        Ok(SurfaceRecordSpec {
            fields: row
                .fields
                .iter()
                .map(|field| {
                    Ok(SurfaceRecordFieldSpec {
                        key: field_key(&field.key)?,
                        ty: self.surface_term(&field.ty)?,
                        optional: field.optional,
                    })
                })
                .collect::<PhResult<Vec<_>>>()?
                .into_boxed_slice(),
            tail: match &row.tail {
                portable::PortableSurfaceRecordTailV1::Closed => SurfaceRecordTailSpec::Closed,
                portable::PortableSurfaceRecordTailV1::AnonymousUnconstrained { key_type } => SurfaceRecordTailSpec::AnonymousUnconstrained {
                    key_type: Box::new(self.surface_term(key_type)?),
                },
                portable::PortableSurfaceRecordTailV1::AnonymousTyped { key_type, value_type } => SurfaceRecordTailSpec::AnonymousTyped {
                    key_type: Box::new(self.surface_term(key_type)?),
                    value_type: Box::new(self.surface_term(value_type)?),
                },
            },
        })
    }

    fn surface_values(&mut self, rows: &[portable::PortableSurfaceStaticValueV1]) -> PhResult<Box<[crate::typing::membership::SurfaceStaticValueSpec]>> {
        rows.iter()
            .map(|row| self.surface_value(row))
            .collect::<PhResult<Vec<_>>>()
            .map(Vec::into_boxed_slice)
    }

    fn surface_indexed_values(
        &mut self,
        rows: &[portable::PortableSurfaceIndexedValueV1],
    ) -> PhResult<Box<[(u32, crate::typing::membership::SurfaceStaticValueSpec)]>> {
        rows.iter()
            .map(|row| Ok((row.index, self.surface_value(&row.value)?)))
            .collect::<PhResult<Vec<_>>>()
            .map(Vec::into_boxed_slice)
    }

    fn surface_value(&mut self, row: &portable::PortableSurfaceStaticValueV1) -> PhResult<crate::typing::membership::SurfaceStaticValueSpec> {
        use crate::typing::membership::SurfaceStaticValueSpec as V;
        use portable::PortableSurfaceStaticValueV1 as P;
        Ok(match row {
            P::Unit => V::Unit,
            P::Bool { value } => V::Bool(*value),
            P::Char { scalar } => V::Char(char::from_u32(*scalar).ok_or_else(|| internal(format!("invalid portable surface char scalar {scalar}")))?),
            P::Int { decimal } => {
                let value = decimal
                    .parse::<num_bigint::BigInt>()
                    .map_err(|error| internal(format!("invalid portable surface integer {decimal:?}: {error}")))?;
                V::Int(telos_semantic::scalar::StaticInt::new(value))
            }
            P::FloatBits { bits } => V::FloatBits(*bits),
            P::String { text } => V::String(text.as_str().into()),
            P::Symbol { text } => V::Symbol(text.as_str().into()),
            P::SelectorPattern { encoded } => V::SelectorPattern(encoded.as_str().into()),
            P::Type { ty } => V::Type(Box::new(self.surface_term(ty)?)),
            P::Tuple { elements } => V::Tuple(self.surface_values(elements)?),
            P::Sequence { result_type, elements } => V::Sequence {
                result_type: Box::new(self.surface_term(result_type)?),
                elements: self.surface_values(elements)?,
            },
            P::Record { fields } => V::Record(
                fields
                    .iter()
                    .map(|field| Ok((field_key(&field.key)?, self.surface_value(&field.value)?)))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
            ),
            P::Data {
                declaration,
                result_type,
                components,
            } => V::Data {
                declaration: declaration.clone(),
                result_type: Box::new(self.surface_term(result_type)?),
                components: self.surface_indexed_values(components)?,
            },
            P::Variant { variant, result_type, fields } => V::Variant {
                variant: variant.clone(),
                result_type: Box::new(self.surface_term(result_type)?),
                fields: self.surface_indexed_values(fields)?,
            },
            P::Pack { positionals, labeled } => V::Pack {
                positionals: self.surface_values(positionals)?,
                labeled: labeled
                    .iter()
                    .map(|entry| Ok((Box::<str>::from(entry.label.as_str()), self.surface_value(&entry.value)?)))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
            },
        })
    }

    fn surface_term(&mut self, row: &portable::PortableSurfaceTermV1) -> PhResult<crate::typing::membership::SurfaceTypeTerm> {
        use crate::typing::membership::{SurfaceStaticArgument, SurfaceTypeTerm as T};
        use portable::PortableSurfaceTermV1 as P;
        Ok(match row {
            P::Reified { recipe } => T::Reified(self.runtime_type_recipe(recipe)?),
            P::Surface { row } => T::Surface(self.surface_row(row)?),
            P::RecursiveSelf { depth } => T::RecursiveSelf(*depth),
            P::Applied { origin, arguments } => T::Applied {
                origin: Box::new(self.surface_term(origin)?),
                arguments: arguments
                    .iter()
                    .map(|argument| {
                        Ok(match argument {
                            portable::PortableSurfaceStaticArgumentV1::Term { ty } => SurfaceStaticArgument::Term(self.surface_term(ty)?),
                            portable::PortableSurfaceStaticArgumentV1::RecordRow { record } => SurfaceStaticArgument::RecordRow(self.surface_record(record)?),
                            portable::PortableSurfaceStaticArgumentV1::Value { value } => SurfaceStaticArgument::Value(self.surface_value(value)?),
                        })
                    })
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
            },
            P::ExactCase {
                declaration,
                selector,
                enum_type,
            } => T::ExactCase {
                declaration: declaration.clone(),
                selector: selector.as_str().into(),
                enum_type: Box::new(self.surface_term(enum_type)?),
            },
            P::Union { members } => T::Union(
                members
                    .iter()
                    .map(|member| self.surface_term(member))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice(),
            ),
            P::Tuple {
                elements,
                positional_remainder,
                labeled_remainder,
            } => T::Tuple {
                elements: self.surface_elements(elements)?,
                positional_remainder: self.surface_remainder(positional_remainder)?,
                labeled_remainder: self.surface_remainder(labeled_remainder)?,
            },
            P::Pack {
                elements,
                positional_remainder,
                labeled_remainder,
            } => T::Pack {
                elements: self.surface_elements(elements)?,
                positional_remainder: self.surface_remainder(positional_remainder)?,
                labeled_remainder: self.surface_remainder(labeled_remainder)?,
            },
            P::Record { record } => T::Record(self.surface_record(record)?),
            P::Callable { parameters, return_type } => T::Callable {
                parameters: self.surface_params(parameters)?,
                return_type: Box::new(self.surface_term(return_type)?),
            },
        })
    }
}

pub(crate) struct RelocatedExecutableAttributeSection {
    pub(crate) method_chains: std::collections::HashMap<u32, Arc<crate::modules::semantic_lowering::AttributeExecutableChainLoweringSpec>>,
    pub(crate) representations: std::collections::BTreeMap<
        telos_modules::ModuleId,
        std::collections::BTreeMap<
            telos_semantic::attribute_analysis::AttributeStorageId,
            crate::modules::semantic_lowering::AttributeRepresentationLoweringSpec,
        >,
    >,
    pub(crate) registrations: std::collections::BTreeMap<telos_modules::ModuleId, Box<[crate::modules::semantic_lowering::AttributeRegistrationLoweringSpec]>>,
    pub(crate) reflections: std::collections::BTreeMap<
        telos_modules::ModuleId,
        std::collections::BTreeMap<telos_semantic::identity::DeclarationId, Arc<crate::modules::semantic_lowering::DeclarationReflectionLoweringSpec>>,
    >,
}

pub(crate) fn materialize_executable_attribute_section(
    vm: &mut VM,
    attr: &telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1,
) -> PhResult<RelocatedExecutableAttributeSection> {
    let mut relocator = SemanticPoolRelocator::new(vm, &attr.semantic_pool, &[], &[]);
    for row in attr.semantic_pool.data_constructions.clone() {
        let construction = Arc::new(relocator.data_construction(&row)?);
        relocator.data_constructions.push(construction);
    }
    for row in attr.semantic_pool.call_environments.clone() {
        let recipe = Arc::new(relocator.call_environment(&row)?);
        relocator.call_environments.push(recipe);
    }

    let mut method_chains = std::collections::HashMap::with_capacity(attr.method_chains.len());
    for entry in &attr.method_chains {
        let spec = relocator.attribute_executable_chain(&entry.chain)?;
        method_chains.insert(entry.constant_id, Arc::new(spec));
    }

    let mut representations = std::collections::BTreeMap::new();
    for module_row in &attr.representations {
        let module_id = from_stable_module(&module_row.module).map_err(internal)?;
        let mut module_reps = std::collections::BTreeMap::new();
        for spec in &module_row.specs {
            let lowered = relocator.attribute_representation(spec)?;
            module_reps.insert(lowered.storage.clone(), lowered);
        }
        representations.insert(module_id, module_reps);
    }

    let mut registrations = std::collections::BTreeMap::new();
    for module_row in &attr.registrations {
        let module_id = from_stable_module(&module_row.module).map_err(internal)?;
        let mut module_regs = Vec::with_capacity(module_row.specs.len());
        for spec in &module_row.specs {
            module_regs.push(relocator.attribute_registration(spec)?);
        }
        registrations.insert(module_id, module_regs.into_boxed_slice());
    }

    let mut reflections = std::collections::BTreeMap::new();
    for module_row in &attr.reflections {
        let module_id = from_stable_module(&module_row.module).map_err(internal)?;
        let mut module_refls = std::collections::BTreeMap::new();
        for decl in &module_row.declarations {
            let lowered = relocator.declaration_reflection(decl)?;
            module_refls.insert(lowered.owner.clone(), Arc::new(lowered));
        }
        reflections.insert(module_id, module_refls);
    }

    Ok(RelocatedExecutableAttributeSection {
        method_chains,
        representations,
        registrations,
        reflections,
    })
}

fn attribute_application_id(
    row: &telos_compiler_artifact::attribute::PortableAttributeApplicationIdV1,
) -> PhResult<telos_semantic::attribute_analysis::AttributeApplicationId> {
    telos_semantic::artifact::attribute_import::import_application_id(row, &mut telos_type_meta::allocation::AllocationBudget::new(usize::MAX))
        .map_err(|err| internal(format!("invalid portable attribute application id: {err}")))
}

fn attribute_storage_id(
    row: &telos_compiler_artifact::attribute::PortableAttributeStorageIdV1,
) -> PhResult<telos_semantic::attribute_analysis::AttributeStorageId> {
    use telos_compiler_artifact::attribute::PortableAttributeStorageIdV1 as P;
    use telos_semantic::attribute_analysis::AttributeStorageId as S;
    use telos_semantic::identity::FieldId;

    Ok(match row {
        P::Field { field } => S::Field(FieldId::new(
            from_stable_declaration(&field.owner).map_err(internal)?,
            field.name.as_ref(),
            from_stable_dispatch_side(field.side),
        )),
        P::DataComponent { component } => S::DataComponent(DataComponentId::new(
            from_stable_declaration(&component.owner).map_err(internal)?,
            component.index,
        )),
    })
}

fn attribute_source_range(span: &telos_compiler_artifact::module_world::SpanV1) -> telos_common::range::SourceRange {
    telos_common::range::SourceRange::new(
        usize::try_from(span.start).unwrap_or(usize::MAX),
        usize::try_from(span.end).unwrap_or(usize::MAX),
    )
}

fn attribute_wrapper_frame(row: &telos_compiler_artifact::attribute::PortableWrapperFrameV1) -> telos_semantic::attribute_context::WrapperFrame {
    use telos_compiler_artifact::attribute::PortableWrapperFrameV1 as P;
    use telos_semantic::attribute_context::WrapperFrame as W;
    match row {
        P::Callable => W::Callable,
        P::Getter => W::Getter,
        P::Setter => W::Setter,
    }
}

fn attribute_reflection_apps(
    rows: &[telos_compiler_artifact::attribute::PortableAttributeApplicationReflectionSpecV1],
) -> Box<[crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec]> {
    use telos_compiler_artifact::attribute::{PortableAttributeEffectKindV1 as PE, PortableAttributeStageKindV1 as PS};
    use telos_semantic::attribute_publication::{AttributeEffectKind as SE, AttributeStageKind as SS};

    rows.iter()
        .map(|row| crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec {
            source_ordinal: row.source_ordinal,
            stage: match row.stage {
                PS::Static => SS::Static,
                PS::RuntimeRetained => SS::RuntimeRetained,
            },
            effects: row
                .effects
                .iter()
                .map(|eff| match eff {
                    PE::HiddenState => SE::HiddenState,
                    PE::StorageRepresentation => SE::StorageRepresentation,
                    PE::ImplementationTransform => SE::ImplementationTransform,
                    PE::ImplementationProvider => SE::ImplementationProvider,
                    PE::Registration => SE::Registration,
                    PE::RuntimeMediation => SE::RuntimeMediation,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
}

fn materialization_descriptor(
    row: &telos_compiler_artifact::attribute::PortableMaterializationDescriptorV1,
) -> PhResult<telos_semantic::materialization::MaterializationDescriptor> {
    use telos_compiler_artifact::attribute::{PortableDeferredStructuralKindV1, PortableMaterializationDescriptorV1 as P, PortableSequenceKindV1};
    use telos_semantic::materialization::{DeferredStructuralKind, MaterializationDescriptor as M, SequenceMaterializationKind};

    let seq_kind = |k: &PortableSequenceKindV1| match k {
        PortableSequenceKindV1::Vector => SequenceMaterializationKind::Vector,
        PortableSequenceKindV1::FrozenArray => SequenceMaterializationKind::FrozenArray,
    };
    Ok(match row {
        P::Unit => M::Unit,
        P::Bool { value } => M::Bool(*value),
        P::Char { scalar } => M::Char(char::from_u32(*scalar).ok_or_else(|| internal(format!("invalid portable materialization char scalar {scalar}")))?),
        P::Int { decimal } => {
            let value = decimal
                .parse::<num_bigint::BigInt>()
                .map_err(|error| internal(format!("invalid portable materialization integer {decimal:?}: {error}")))?;
            M::Int(telos_semantic::scalar::StaticInt::new(value))
        }
        P::Float { bits } => M::Float(telos_semantic::static_value::StaticFloat::from_bits(*bits)),
        P::String { text } => M::String(text.as_str().into()),
        P::Symbol { text } => M::Symbol(text.as_str().into()),
        P::Sequence { kind, elements } => M::Sequence {
            kind: seq_kind(kind),
            elements: Arc::from(elements.iter().map(materialization_descriptor).collect::<PhResult<Vec<_>>>()?),
        },
        P::Tuple { elements } => M::Tuple(Arc::from(elements.iter().map(materialization_descriptor).collect::<PhResult<Vec<_>>>()?)),
        P::Record { entries } => M::Record(Arc::from(
            entries
                .iter()
                .map(|entry| Ok((field_key(&entry.key)?, materialization_descriptor(&entry.value)?)))
                .collect::<PhResult<Vec<_>>>()?,
        )),
        P::Pack { positionals, labeled } => M::Pack {
            positionals: Arc::from(positionals.iter().map(materialization_descriptor).collect::<PhResult<Vec<_>>>()?),
            labeled: Arc::from(
                labeled
                    .iter()
                    .map(|entry| Ok((Arc::<str>::from(entry.label.as_str()), materialization_descriptor(&entry.value)?)))
                    .collect::<PhResult<Vec<_>>>()?,
            ),
        },
        P::NullaryVariant { variant } => M::NullaryVariant(from_stable_variant(variant).map_err(internal)?),
        P::Variant { variant, payload } => M::Variant {
            variant: from_stable_variant(variant).map_err(internal)?,
            payload: Arc::from(payload.iter().map(materialization_descriptor).collect::<PhResult<Vec<_>>>()?),
        },
        P::DeferredStructural { kind } => M::DeferredStructural(match kind {
            PortableDeferredStructuralKindV1::Tuple => DeferredStructuralKind::Tuple,
            PortableDeferredStructuralKindV1::Sequence => DeferredStructuralKind::Sequence,
            PortableDeferredStructuralKindV1::Record => DeferredStructuralKind::Record,
            PortableDeferredStructuralKindV1::Data => DeferredStructuralKind::Data,
            PortableDeferredStructuralKindV1::Variant => DeferredStructuralKind::Variant,
            PortableDeferredStructuralKindV1::Pack => DeferredStructuralKind::Pack,
            PortableDeferredStructuralKindV1::Type => DeferredStructuralKind::Type,
        }),
        P::Unsupported { reason } => M::Unsupported(reason.clone()),
    })
}

impl SemanticPoolRelocator<'_> {
    fn static_descriptor(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableStaticDescriptorV1,
    ) -> PhResult<crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor> {
        use crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor as S;
        use telos_compiler_artifact::attribute::{PortableSequenceKindV1, PortableStaticDescriptorV1 as P};
        use telos_semantic::materialization::SequenceMaterializationKind;

        let seq_kind = |k: &PortableSequenceKindV1| match k {
            PortableSequenceKindV1::Vector => SequenceMaterializationKind::Vector,
            PortableSequenceKindV1::FrozenArray => SequenceMaterializationKind::FrozenArray,
        };
        Ok(match row {
            P::Materialized { descriptor } => S::Materialized(materialization_descriptor(descriptor)?),
            P::Sequence { kind, elements } => S::Sequence {
                kind: seq_kind(kind),
                elements: Arc::from(elements.iter().map(|elem| self.static_descriptor(elem)).collect::<PhResult<Vec<_>>>()?),
            },
            P::Tuple { elements } => S::Tuple(Arc::from(
                elements.iter().map(|elem| self.static_descriptor(elem)).collect::<PhResult<Vec<_>>>()?,
            )),
            P::Record { entries } => S::Record(Arc::from(
                entries
                    .iter()
                    .map(|entry| Ok((field_key(&entry.key)?, self.static_descriptor(&entry.value)?)))
                    .collect::<PhResult<Vec<_>>>()?,
            )),
            P::Pack { positionals, labeled } => S::Pack {
                positionals: Arc::from(positionals.iter().map(|elem| self.static_descriptor(elem)).collect::<PhResult<Vec<_>>>()?),
                labeled: Arc::from(
                    labeled
                        .iter()
                        .map(|entry| Ok((Arc::<str>::from(entry.label.as_str()), self.static_descriptor(&entry.value)?)))
                        .collect::<PhResult<Vec<_>>>()?,
                ),
            },
            P::Variant { variant, payload } => S::Variant {
                variant: from_stable_variant(variant).map_err(internal)?,
                payload: Arc::from(payload.iter().map(|elem| self.static_descriptor(elem)).collect::<PhResult<Vec<_>>>()?),
            },
            P::Data { construction, components } => S::Data {
                construction: Arc::new(self.data_construction(construction)?),
                components: Arc::from(components.iter().map(|elem| self.static_descriptor(elem)).collect::<PhResult<Vec<_>>>()?),
            },
            P::LayoutSlot {
                application,
                key,
                dynamic_type,
            } => {
                let dynamic_type = match dynamic_type {
                    Some(recipe) => {
                        let (RuntimeTypeRecipe::Closed(ty) | RuntimeTypeRecipe::Template(ty)) = self.runtime_type_recipe(recipe)?;
                        Some(ty)
                    }
                    None => None,
                };
                S::LayoutSlot {
                    application: attribute_application_id(application)?,
                    key: key.as_str().into(),
                    dynamic_type,
                }
            }
            P::TypeValue { recipe, certify_test } => S::TypeValue {
                recipe: self.runtime_type_recipe(recipe)?,
                certify_test: *certify_test,
            },
        })
    }

    fn attribute_call_evidence(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableExecutableCallEvidenceV1,
    ) -> PhResult<crate::modules::semantic_lowering::AttributeCallEvidenceLoweringSpec> {
        let type_bindings = row
            .type_bindings
            .iter()
            .map(|binding| Ok((type_parameter(&binding.parameter)?, self.runtime_type_recipe(&binding.recipe)?)))
            .collect::<PhResult<Vec<_>>>()?
            .into_boxed_slice();
        let conformance_slots = row
            .conformance_slots
            .iter()
            .map(|slot| {
                let trait_owner = from_stable_declaration(&slot.trait_owner).map_err(internal)?;
                let trait_args = slot
                    .trait_args
                    .iter()
                    .map(|arg| self.runtime_type_recipe(arg))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice();
                let slot_recipe = self.conformance_slot(&slot.slot_recipe)?;
                Ok(crate::modules::semantic_lowering::AttributeConformanceBindingLoweringSpec {
                    trait_owner,
                    trait_args,
                    slot_recipe,
                })
            })
            .collect::<PhResult<Vec<_>>>()?
            .into_boxed_slice();
        Ok(crate::modules::semantic_lowering::AttributeCallEvidenceLoweringSpec {
            type_bindings,
            conformance_slots,
        })
    }

    fn attribute_protocol_witness(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableProtocolWitnessSpecV1,
    ) -> PhResult<crate::modules::semantic_lowering::AttributeProtocolWitnessLoweringSpec> {
        let side = match row.requirement_side {
            0 => telos_semantic::identity::DispatchSide::Instance,
            1 => telos_semantic::identity::DispatchSide::Class,
            other => return Err(internal(format!("invalid portable protocol witness requirement_side {other}"))),
        };
        let requirement = TraitRequirementId {
            owner: from_stable_declaration(&row.requirement_owner).map_err(internal)?,
            selector: Selector::try_decode_exact(&row.requirement_selector).map_err(|error| internal(error.to_string()))?,
            side,
        };
        Ok(crate::modules::semantic_lowering::AttributeProtocolWitnessLoweringSpec {
            requirement,
            recipe: self.conformance_slot(&row.recipe)?,
        })
    }

    fn attribute_executable_chain(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableAttributeExecutableChainV1,
    ) -> PhResult<crate::modules::semantic_lowering::AttributeExecutableChainLoweringSpec> {
        use crate::compiler::attribute_plan::MediationTier;
        use crate::modules::semantic_lowering::{
            AttributeChainBodyLoweringSpec, AttributeExecutableChainLoweringSpec, AttributeForwardEvidence, AttributeForwardReceiver, AttributeForwardRecipe,
            AttributeMediatorLoweringSpec,
        };
        use telos_compiler_artifact::attribute::{PortableAttributeChainBodySpecV1, PortableAttributeForwardEvidenceV1, PortableMediationTierV1};

        let target = from_stable_callable(&row.target).map_err(internal)?;
        let rest_arm_pack = row.rest_arm_pack.as_ref().map(|recipe| self.runtime_type_recipe(recipe)).transpose()?;
        let mediators = row
            .mediators
            .iter()
            .map(|med| {
                Ok(AttributeMediatorLoweringSpec {
                    application: attribute_application_id(&med.application)?,
                    range: attribute_source_range(&med.range),
                    tier: match med.tier {
                        PortableMediationTierV1::Implementation => MediationTier::Implementation,
                        PortableMediationTierV1::Dynamic => MediationTier::Dynamic,
                    },
                    frame: attribute_wrapper_frame(&med.frame),
                    value: Arc::new(self.static_descriptor(&med.value)?),
                    evidence: self.attribute_call_evidence(&med.evidence)?,
                    witness: self.attribute_protocol_witness(&med.witness)?,
                })
            })
            .collect::<PhResult<Vec<_>>>()?
            .into_boxed_slice();
        let body = match &row.body {
            PortableAttributeChainBodySpecV1::Declared => AttributeChainBodyLoweringSpec::Declared,
            PortableAttributeChainBodySpecV1::Provided {
                application,
                range,
                frame,
                body,
                evidence,
                witness,
            } => AttributeChainBodyLoweringSpec::Provided {
                application: attribute_application_id(application)?,
                range: attribute_source_range(range),
                frame: attribute_wrapper_frame(frame),
                body: Arc::new(self.static_descriptor(body)?),
                evidence: self.attribute_call_evidence(evidence)?,
                witness: self.attribute_protocol_witness(witness)?,
            },
        };
        let mut forward_recipes = std::collections::BTreeMap::new();
        for fwd in &row.forward_recipes {
            let mut recipes = Vec::with_capacity(fwd.recipes.len());
            for r in &fwd.recipes {
                let environment = self
                    .call_environments
                    .get(r.environment.0 as usize)
                    .cloned()
                    .ok_or_else(|| internal(format!("forward recipe call environment {} is absent", r.environment.0)))?;
                let receiver = r
                    .receiver
                    .as_ref()
                    .map(|recv| -> PhResult<AttributeForwardReceiver> {
                        let parameters = recv.parameters.iter().map(type_parameter).collect::<PhResult<Vec<_>>>()?.into_boxed_slice();
                        let evidence = recv
                            .evidence
                            .iter()
                            .map(|ev| {
                                ev.as_ref().map(|ev| match ev {
                                    PortableAttributeForwardEvidenceV1::Initiating { slot } => AttributeForwardEvidence::Initiating(*slot),
                                    PortableAttributeForwardEvidenceV1::Receiver { slot } => AttributeForwardEvidence::Receiver(*slot),
                                })
                            })
                            .collect::<Vec<_>>()
                            .into_boxed_slice();
                        Ok(AttributeForwardReceiver {
                            declaration: recv.declaration.clone(),
                            parameters,
                            matches_initiating: recv.matches_initiating,
                            evidence,
                        })
                    })
                    .transpose()?;
                recipes.push(AttributeForwardRecipe { environment, receiver });
            }
            forward_recipes.insert(fwd.target.clone(), recipes.into_boxed_slice());
        }
        Ok(AttributeExecutableChainLoweringSpec {
            target,
            rest_arm_pack,
            mediators,
            body,
            forward_recipes: Arc::new(forward_recipes),
        })
    }

    fn attribute_representation(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableAttributeRepresentationSpecV1,
    ) -> PhResult<crate::modules::semantic_lowering::AttributeRepresentationLoweringSpec> {
        Ok(crate::modules::semantic_lowering::AttributeRepresentationLoweringSpec {
            application: attribute_application_id(&row.application)?,
            range: attribute_source_range(&row.range),
            storage: attribute_storage_id(&row.storage)?,
            representation: Arc::new(self.static_descriptor(&row.representation)?),
            evidence: self.attribute_call_evidence(&row.evidence)?,
            physical_type: self.runtime_type_recipe(&row.physical_type)?,
            initialize_witness: self.attribute_protocol_witness(&row.initialize_witness)?,
            read_witness: self.attribute_protocol_witness(&row.read_witness)?,
            write_witness: self.attribute_protocol_witness(&row.write_witness)?,
        })
    }

    fn attribute_registration(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableAttributeRegistrationSpecV1,
    ) -> PhResult<crate::modules::semantic_lowering::AttributeRegistrationLoweringSpec> {
        Ok(crate::modules::semantic_lowering::AttributeRegistrationLoweringSpec {
            application: attribute_application_id(&row.application)?,
            target: from_stable_callable(&row.target).map_err(internal)?,
            key: Arc::new(self.static_descriptor(&row.key)?),
            metadata: Arc::new(self.static_descriptor(&row.metadata)?),
            evidence: self.attribute_call_evidence(&row.evidence)?,
        })
    }

    fn data_component_reflection(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableDataComponentReflectionSpecV1,
    ) -> PhResult<crate::modules::semantic_lowering::DataComponentReflectionLoweringSpec> {
        Ok(crate::modules::semantic_lowering::DataComponentReflectionLoweringSpec {
            source_index: row.source_index,
            name: row.name.as_deref().map(Into::into),
            logical_type: row.logical_type.as_ref().map(|r| self.runtime_type_recipe(r)).transpose()?,
            applications: attribute_reflection_apps(&row.applications),
        })
    }

    fn declaration_reflection(
        &mut self,
        row: &telos_compiler_artifact::attribute::PortableDeclarationReflectionSpecV1,
    ) -> PhResult<crate::modules::semantic_lowering::DeclarationReflectionLoweringSpec> {
        use crate::modules::semantic_lowering::{DataVariantReflectionLoweringSpec, DeclarationReflectionLoweringSpec, StorageMemberReflectionLoweringSpec};
        use telos_common::modifier::Visibility;

        let owner = from_stable_declaration(&row.owner).map_err(internal)?;
        let storage_members = row
            .storage_members
            .iter()
            .map(|member| {
                let visibility = match member.visibility {
                    0 => Visibility::Public,
                    1 => Visibility::Private,
                    2 => Visibility::Protected,
                    3 => Visibility::Module,
                    4 => Visibility::Package,
                    5 => Visibility::Internal,
                    other => return Err(internal(format!("invalid portable storage member visibility {other}"))),
                };
                Ok(StorageMemberReflectionLoweringSpec {
                    source_index: member.source_index,
                    name: member.name.as_str().into(),
                    is_property: member.is_property,
                    is_mutable: member.is_mutable,
                    visibility,
                    logical_type: member.logical_type.as_ref().map(|r| self.runtime_type_recipe(r)).transpose()?,
                    applications: attribute_reflection_apps(&member.applications),
                })
            })
            .collect::<PhResult<Vec<_>>>()?
            .into_boxed_slice();
        let components = row
            .components
            .iter()
            .map(|comp| self.data_component_reflection(comp))
            .collect::<PhResult<Vec<_>>>()?
            .into_boxed_slice();
        let variants = row
            .variants
            .iter()
            .map(|variant| {
                let v_comps = variant
                    .components
                    .iter()
                    .map(|comp| self.data_component_reflection(comp))
                    .collect::<PhResult<Vec<_>>>()?
                    .into_boxed_slice();
                Ok(DataVariantReflectionLoweringSpec {
                    source_index: variant.source_index,
                    name: variant.name.as_str().into(),
                    applications: attribute_reflection_apps(&variant.applications),
                    components: v_comps,
                })
            })
            .collect::<PhResult<Vec<_>>>()?
            .into_boxed_slice();
        let mut callable_applications = std::collections::BTreeMap::new();
        for entry in &row.callable_applications {
            let callable = from_stable_callable(&entry.callable).map_err(internal)?;
            callable_applications.insert(callable, attribute_reflection_apps(&entry.applications));
        }
        Ok(DeclarationReflectionLoweringSpec {
            owner,
            applications: attribute_reflection_apps(&row.applications),
            storage_members,
            components,
            variants,
            callable_applications,
        })
    }
}

pub(crate) fn materialize_runtime_intrinsic_callable(
    callable: &telos_type_meta::identity::StableCallableRef,
) -> Result<telos_semantic::identity::CallableId, String> {
    use telos_semantic::identity::{CallableId, CallableOwnerId, split_source_callable_selector};
    use telos_semantic::metadata::stable_identity::{from_stable_declaration, from_stable_dispatch_side, from_stable_impl, from_stable_variant};
    let owner = match &callable.owner {
        telos_type_meta::identity::StableCallableOwnerRef::Declaration(declaration) => CallableOwnerId::Declaration(from_stable_declaration(declaration)?),
        telos_type_meta::identity::StableCallableOwnerRef::Variant(variant) => CallableOwnerId::Variant(from_stable_variant(variant)?),
        telos_type_meta::identity::StableCallableOwnerRef::Conformance(implementation) => CallableOwnerId::Conformance(from_stable_impl(implementation)?),
    };
    let (selector_text, local) =
        split_source_callable_selector(&callable.selector).ok_or_else(|| "stable runtime-intrinsic callable selector has malformed local id".to_owned())?;
    let selector = telos_common::selector::Selector::try_decode_exact(selector_text)
        .map_err(|err| format!("stable runtime-intrinsic callable selector is not canonical: {err}"))?;
    Ok(CallableId::new(owner, selector, from_stable_dispatch_side(callable.side)).with_local(local))
}

pub(super) fn runtime_intrinsic_operation(
    operation: &portable::PortableRuntimeIntrinsicOperationV1,
) -> telos_common::runtime_intrinsic::RuntimeIntrinsicOperation {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation as Op;
    match operation {
        portable::PortableRuntimeIntrinsicOperationV1::NumberAdd => Op::NumberAdd,
        portable::PortableRuntimeIntrinsicOperationV1::NumberSub => Op::NumberSub,
        portable::PortableRuntimeIntrinsicOperationV1::NumberMul => Op::NumberMul,
        portable::PortableRuntimeIntrinsicOperationV1::NumberLess => Op::NumberLess,
        portable::PortableRuntimeIntrinsicOperationV1::NumberLessEqual => Op::NumberLessEqual,
        portable::PortableRuntimeIntrinsicOperationV1::NumberGreater => Op::NumberGreater,
        portable::PortableRuntimeIntrinsicOperationV1::NumberGreaterEqual => Op::NumberGreaterEqual,
        portable::PortableRuntimeIntrinsicOperationV1::NumberCompare => Op::NumberCompare,
        portable::PortableRuntimeIntrinsicOperationV1::FloatIsFinite => Op::FloatIsFinite,
        portable::PortableRuntimeIntrinsicOperationV1::FloatIsNaN => Op::FloatIsNaN,
        portable::PortableRuntimeIntrinsicOperationV1::FloatIsInfinite => Op::FloatIsInfinite,
        portable::PortableRuntimeIntrinsicOperationV1::FloatAbs => Op::FloatAbs,
        portable::PortableRuntimeIntrinsicOperationV1::BoolNot => Op::BoolNot,
        portable::PortableRuntimeIntrinsicOperationV1::CharCodePoint => Op::CharCodePoint,
        portable::PortableRuntimeIntrinsicOperationV1::CharUtf8Length => Op::CharUtf8Length,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsAscii => Op::CharIsAscii,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsAsciiDigit => Op::CharIsAsciiDigit,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsAsciiAlphabetic => Op::CharIsAsciiAlphabetic,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsAsciiLowercase => Op::CharIsAsciiLowercase,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsAsciiUppercase => Op::CharIsAsciiUppercase,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsAsciiAlphanumeric => Op::CharIsAsciiAlphanumeric,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsAsciiHexDigit => Op::CharIsAsciiHexDigit,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsWhitespace => Op::CharIsWhitespace,
        portable::PortableRuntimeIntrinsicOperationV1::CharIsControl => Op::CharIsControl,
        portable::PortableRuntimeIntrinsicOperationV1::CharHash => Op::CharHash,
        portable::PortableRuntimeIntrinsicOperationV1::NumberFloorDiv => Op::NumberFloorDiv,
        portable::PortableRuntimeIntrinsicOperationV1::NumberMod => Op::NumberMod,
        portable::PortableRuntimeIntrinsicOperationV1::OptionIsSome => Op::OptionIsSome,
        portable::PortableRuntimeIntrinsicOperationV1::OptionIsNone => Op::OptionIsNone,
        portable::PortableRuntimeIntrinsicOperationV1::StringByteCount => Op::StringByteCount,
        portable::PortableRuntimeIntrinsicOperationV1::StringHash => Op::StringHash,
        portable::PortableRuntimeIntrinsicOperationV1::StringByteAt => Op::StringByteAt,
        portable::PortableRuntimeIntrinsicOperationV1::StringIsCharBoundary => Op::StringIsCharBoundary,
        portable::PortableRuntimeIntrinsicOperationV1::StringRawEquals => Op::StringRawEquals,
        portable::PortableRuntimeIntrinsicOperationV1::ListLength => Op::ListLength,
        portable::PortableRuntimeIntrinsicOperationV1::ArrayLength => Op::ArrayLength,
        portable::PortableRuntimeIntrinsicOperationV1::VectorLength => Op::VectorLength,
        portable::PortableRuntimeIntrinsicOperationV1::SliceLength => Op::SliceLength,
        portable::PortableRuntimeIntrinsicOperationV1::TupleSize => Op::TupleSize,
        portable::PortableRuntimeIntrinsicOperationV1::TuplePositionalSize => Op::TuplePositionalSize,
        portable::PortableRuntimeIntrinsicOperationV1::TupleLabeledSize => Op::TupleLabeledSize,
        portable::PortableRuntimeIntrinsicOperationV1::TupleLabelAt => Op::TupleLabelAt,
        portable::PortableRuntimeIntrinsicOperationV1::BytesSize => Op::BytesSize,
        portable::PortableRuntimeIntrinsicOperationV1::BytesRawAt => Op::BytesRawAt,
        portable::PortableRuntimeIntrinsicOperationV1::ListRawAt => Op::ListRawAt,
        portable::PortableRuntimeIntrinsicOperationV1::ArrayRawAt => Op::ArrayRawAt,
        portable::PortableRuntimeIntrinsicOperationV1::VectorRawAt => Op::VectorRawAt,
        portable::PortableRuntimeIntrinsicOperationV1::SliceRawAt => Op::SliceRawAt,
        portable::PortableRuntimeIntrinsicOperationV1::TupleAt => Op::TupleAt,
    }
}

pub(super) fn runtime_intrinsic_fast_shape(
    shape: &portable::PortableRuntimeIntrinsicFastShapeV1,
) -> telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape as Shape;
    match shape {
        portable::PortableRuntimeIntrinsicFastShapeV1::ImmediateInt => Shape::ImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt => Shape::ImmediateIntImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::Float => Shape::Float,
        portable::PortableRuntimeIntrinsicFastShapeV1::FloatFloat => Shape::FloatFloat,
        portable::PortableRuntimeIntrinsicFastShapeV1::Bool => Shape::Bool,
        portable::PortableRuntimeIntrinsicFastShapeV1::Char => Shape::Char,
        portable::PortableRuntimeIntrinsicFastShapeV1::OptionCarrier => Shape::OptionCarrier,
        portable::PortableRuntimeIntrinsicFastShapeV1::StringObject => Shape::StringObject,
        portable::PortableRuntimeIntrinsicFastShapeV1::StringObjectImmediateInt => Shape::StringObjectImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::StringObjectStringObject => Shape::StringObjectStringObject,
        portable::PortableRuntimeIntrinsicFastShapeV1::ListObject => Shape::ListObject,
        portable::PortableRuntimeIntrinsicFastShapeV1::ArrayObject => Shape::ArrayObject,
        portable::PortableRuntimeIntrinsicFastShapeV1::VectorObject => Shape::VectorObject,
        portable::PortableRuntimeIntrinsicFastShapeV1::SliceObject => Shape::SliceObject,
        portable::PortableRuntimeIntrinsicFastShapeV1::TupleValue => Shape::TupleValue,
        portable::PortableRuntimeIntrinsicFastShapeV1::TupleValueImmediateInt => Shape::TupleValueImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::BytesObject => Shape::BytesObject,
        portable::PortableRuntimeIntrinsicFastShapeV1::BytesObjectImmediateInt => Shape::BytesObjectImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::ListObjectImmediateInt => Shape::ListObjectImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::ArrayObjectImmediateInt => Shape::ArrayObjectImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::VectorObjectImmediateInt => Shape::VectorObjectImmediateInt,
        portable::PortableRuntimeIntrinsicFastShapeV1::SliceObjectImmediateInt => Shape::SliceObjectImmediateInt,
    }
}

pub(super) fn runtime_representation_proof(
    proof: &portable::PortableRuntimeRepresentationProofV1,
) -> telos_common::runtime_intrinsic::RuntimeRepresentationProof {
    use telos_common::runtime_intrinsic::{RuntimeRepresentationGuaranteeBasis as Basis, RuntimeRepresentationProof as Proof};
    match proof {
        portable::PortableRuntimeRepresentationProofV1::Guarded { shape } => Proof::Guarded(runtime_intrinsic_fast_shape(shape)),
        portable::PortableRuntimeRepresentationProofV1::Guaranteed { shape, basis } => Proof::Guaranteed {
            shape: runtime_intrinsic_fast_shape(shape),
            basis: match basis {
                portable::PortableRuntimeRepresentationGuaranteeBasisV1::CanonicalDomain => Basis::CanonicalDomain,
            },
        },
    }
}

pub(super) fn runtime_intrinsic_authority(
    authority: &portable::PortableRuntimeIntrinsicAuthorityV1,
) -> telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec {
    match authority {
        portable::PortableRuntimeIntrinsicAuthorityV1::ExactCallable => telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::ExactCallable,
        portable::PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { .. } => {
            telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::CertifiedWrapper
        }
    }
}

pub(super) fn runtime_intrinsic_coverage(coverage: &portable::PortableRuntimeIntrinsicCoverageV1) -> telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage as Cov;
    match coverage {
        portable::PortableRuntimeIntrinsicCoverageV1::FastShapeOnly => Cov::FastShapeOnly,
        portable::PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain => Cov::CompleteSemanticDomain,
    }
}

pub(super) fn runtime_bilateral_orientation(orientation: &portable::PortableBilateralOrientationV1) -> crate::modules::semantic_lowering::BilateralOrientation {
    use crate::modules::semantic_lowering::BilateralOrientation as Ori;
    match orientation {
        portable::PortableBilateralOrientationV1::Direct => Ori::Direct,
        portable::PortableBilateralOrientationV1::Reflected => Ori::Reflected,
    }
}
