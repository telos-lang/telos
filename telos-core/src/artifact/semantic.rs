//! Portable projection of the executable semantic side tables attached by the emitter.

use crate::chunk::ExecutableSemanticPool;
use crate::modules::semantic_lowering::{DataConstructionLoweringSpec, ExecutableFamilyTarget, ExecutableInvocationTarget, ExecutableRestMode};
use crate::typing::{RuntimeCallEnvironmentRecipe, RuntimeConformanceSlotRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
use std::sync::Arc;
use telos_compiler_artifact::attribute::{
    PortableAttributeChainBodySpecV1, PortableExecutableAttributeSectionV1, PortableExecutableCallEvidenceV1, PortableStaticDescriptorV1,
};
use telos_compiler_artifact::executable::constant::{SelectorPatternV1, StableClassRefV1};
use telos_compiler_artifact::executable::prototype::{
    ConstantId, PortableCaseAnchorKindV1, PortableCaseProvenanceAnchorV1, PortableCaseTraitSiteV1, PortableFamilyRestrictionSiteV1,
    PortableProxyCreationSiteV1, PortableResolvedCallEnvironmentSiteV1, PortableSendSiteKindV1, PortableSendSiteV2, PortableVariantConstructionSiteV1,
    PrototypeOwnerV1,
};
use telos_compiler_artifact::executable::semantic::*;
use telos_semantic::impls::RequirementSelectionTemplate;
use telos_semantic::metadata::stable_identity::{to_stable_callable, to_stable_declaration, to_stable_impl, to_stable_module, to_stable_variant};
use telos_semantic::snapshot::SemanticSnapshot;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::generic::StableTypeParameterOwnerRef;

#[derive(Debug)]
pub(crate) struct SemanticProjectionError {
    pub family: &'static str,
    pub reason: String,
}

pub(crate) type ProjectionResult<T> = Result<T, SemanticProjectionError>;

fn fail<T>(family: &'static str, reason: impl Into<String>) -> ProjectionResult<T> {
    Err(SemanticProjectionError { family, reason: reason.into() })
}

#[derive(Debug)]
pub(crate) struct ProjectedSemanticPool {
    pub pool: PortableSemanticPoolV1,
    pub send_sites: Vec<PortableSendSiteV2>,
    pub proxy_creation_sites: Vec<PortableProxyCreationSiteV1>,
    pub family_restriction_sites: Vec<PortableFamilyRestrictionSiteV1>,
    pub resolved_call_environments: Vec<PortableResolvedCallEnvironmentSiteV1>,
    pub variant_constructions: Vec<PortableVariantConstructionSiteV1>,
    pub case_trait_sites: Vec<PortableCaseTraitSiteV1>,
    pub case_provenance_anchors: Vec<PortableCaseProvenanceAnchorV1>,
}

/// Chunk-level side tables projected alongside the semantic pool.
pub(crate) struct ChunkSideTables<'a> {
    pub prototype_owner: Option<&'a PrototypeOwnerV1>,
    pub portable_case_metadata_owner: Option<&'a telos_type_meta::identity::StableCallableRef>,
    pub send_sites: &'a std::collections::HashMap<usize, crate::chunk::ExecutableSendSite>,
    pub proxy_creation_sites: &'a std::collections::HashMap<usize, Arc<crate::chunk::ExecutableProxyCreationSpec>>,
    pub family_restriction_sites: &'a std::collections::HashMap<usize, Arc<crate::chunk::ExecutableFamilyRestrictionSpec>>,
    pub type_test_surfaces: &'a [Arc<crate::typing::membership::SurfaceTestSpec>],
    pub resolved_call_environments: &'a std::collections::HashMap<usize, u16>,
    pub variant_constructions: &'a std::collections::HashMap<usize, Arc<crate::modules::semantic_lowering::VariantConstructionLoweringSpec>>,
    pub case_trait_sites: &'a std::collections::HashMap<usize, crate::chunk::CaseTraitSite>,
    pub case_provenance_anchors: &'a std::collections::HashMap<usize, crate::chunk::CaseProvenanceAnchor>,
    pub portable_case_trait_sites: &'a [PortableCaseTraitSiteV1],
    pub portable_case_provenance_anchors: &'a [PortableCaseProvenanceAnchorV1],
    pub native_anchor_by_key: &'a std::collections::HashMap<telos_native_meta::PrimitiveKey, telos_compiler_artifact::executable::constant::NativeAnchorId>,
}

pub(crate) fn project_semantic_pool(
    vm: &crate::vm::VM,
    snapshot: &SemanticSnapshot,
    source: &ExecutableSemanticPool,
    constants: &[ConstantId],
    side_tables: ChunkSideTables<'_>,
) -> ProjectionResult<ProjectedSemanticPool> {
    let ChunkSideTables {
        prototype_owner,
        portable_case_metadata_owner,
        send_sites,
        proxy_creation_sites,
        family_restriction_sites,
        type_test_surfaces,
        resolved_call_environments,
        variant_constructions,
        case_trait_sites,
        case_provenance_anchors,
        portable_case_trait_sites,
        portable_case_provenance_anchors,
        native_anchor_by_key,
    } = side_tables;
    // Keep this exhaustive so every emitter-pool field gets an explicit
    // portable, reconstructed, or runtime-only disposition.
    let ExecutableSemanticPool {
        enum_specs: _,
        variant_targets: _,
        variant_target_index: _,
        data_specs: _,
        data_targets: _,
        data_target_index: _,
        data_constructions: _,
        data_construction_caches: _,
        anonymous_product_specs: _,
        call_environment_recipes: _,
        // Runtime-only; expanded into each InvokeConditional's portable operands.
        conditional_invocations: _,
        associated_targets: _,
        associated_target_caches: _,
        family_descriptors: _,
        conditional_family_descriptors: _,
        acquired_family_descriptors: _,
        family_operations: _,
        family_candidate_sets: _,
        trait_invocations: _,
        runtime_trait_invocations: _,
        trait_requirement_invocations: _,
        type_parameter_class_receivers: _,
        existential_requirement_invocations: _,
        existential_packs: _,
        checked_existential_packs: _,
        type_tests: _,
        runtime_test_carriers: _,
        console_intrinsics,
        exact_value_types: _,
        runtime_intrinsic_proofs: _,
        // Runtime-only exact interception handler witnesses; not serialized by this projection.
        interception_handlers: _,
    } = source;
    if source.trait_invocations.len() != source.runtime_trait_invocations.len() {
        return fail(
            "trait_invocations",
            format!(
                "semantic/runtime trait invocation slot counts diverge: semantic={}, runtime={}",
                source.trait_invocations.len(),
                source.runtime_trait_invocations.len()
            ),
        );
    }
    for (index, (semantic, runtime)) in source.trait_invocations.iter().zip(&source.runtime_trait_invocations).enumerate() {
        let expected = crate::chunk::ExecutableTraitInvocationSpec::from_semantic(semantic);
        if &expected != runtime {
            return fail("trait_invocations", format!("semantic/runtime trait invocation slot {index} disagrees"));
        }
    }

    let mut project = SemanticPoolProjector {
        vm,
        snapshot,
        source_constants: constants,
        output: empty_pool(),
        construction_specs: source.data_constructions.clone(),
        active_types: std::collections::HashSet::new(),
        active_kinds: std::collections::HashSet::new(),
    };

    project.output.variant_targets = source.variant_targets.iter().map(to_stable_variant).collect();
    project.output.data_targets = source.data_targets.iter().map(|target| to_stable_declaration(&target.owner)).collect();
    project.output.type_parameter_class_receivers = source.type_parameter_class_receivers.iter().map(portable_type_parameter).collect();

    for spec in source.enum_specs.iter() {
        project.output.enum_specs.push(project.enum_spec(spec)?);
    }
    for spec in source.data_specs.iter() {
        project.output.data_specs.push(project.data_spec(spec)?);
    }
    for spec in &source.anonymous_product_specs {
        let product = project.anonymous_product(spec)?;
        project.output.anonymous_products.push(product);
    }
    // Data-construction operands are positional bytecode references. Preserve
    // every source slot, including structurally equal recipes in distinct
    // slots; nested family targets may reuse this prefix when their recipe is
    // semantically identical.
    for construction in &source.data_constructions {
        let row = project.data_construction(construction)?;
        project.output.data_constructions.push(row);
    }

    // Bytecode operands address source slots, including equal recipes in
    // distinct slots. Only recipes reached through nested products may reuse
    // an existing entry after this source-indexed prefix is complete.
    for recipe in &source.call_environment_recipes {
        let row = project.call_environment(recipe)?;
        project.output.call_environments.push(row);
    }
    for target in &source.associated_targets {
        let target = project.invocation_target(target)?;
        project.output.associated_targets.push(target);
    }
    for descriptor in &source.family_descriptors {
        let mut entries = Vec::with_capacity(descriptor.entries.len());
        for entry in descriptor.entries.iter() {
            entries.push(PortableFamilyEntryV1 {
                operation: portable_operation(&entry.operation),
                member_kind: match entry.member_kind {
                    telos_semantic::types::family::FamilyMemberTypeKind::Value => PortableFamilyMemberKindV1::Value,
                    telos_semantic::types::family::FamilyMemberTypeKind::Callable => PortableFamilyMemberKindV1::Callable,
                },
                target: project.family_target(&entry.target)?,
            });
        }
        project.output.family_descriptors.push(PortableFamilyDescriptorV1 { entries });
    }
    for descriptor in &source.conditional_family_descriptors {
        let mut entries = Vec::with_capacity(descriptor.entries.len());
        for entry in descriptor.entries.iter() {
            let fallback_method = project
                .source_constants
                .get(entry.fallback_method as usize)
                .copied()
                .ok_or_else(|| SemanticProjectionError {
                    family: "conditional_family_descriptors",
                    reason: format!("fallback method constant {} is out of bounds", entry.fallback_method),
                })?;
            let call_environment = entry
                .call_environment_recipe
                .as_ref()
                .map(|recipe| project.ensure_call_environment(recipe))
                .transpose()?;
            entries.push(PortableConditionalFamilyEntryV1 {
                operation: portable_operation(&entry.operation),
                selector: project.vm.resolve_symbol(entry.selector).to_owned(),
                declaring_owner: to_stable_declaration(&entry.declaring_owner),
                side: portable_dispatch_side(entry.side),
                fallback_method,
                call_environment,
            });
        }
        project.output.conditional_families.push(PortableConditionalFamilyV1 { entries });
    }
    for (inventory, descriptor) in source.acquired_family_descriptors.iter().enumerate() {
        for (member, invocation) in descriptor.trait_invocations.iter() {
            project.output.trait_family_members.push(PortableTraitFamilyMemberV1 {
                inventory: inventory as u16,
                member: *member,
                invocation: *invocation,
            });
        }
        for (member, invocation) in descriptor.assumed_invocations.iter() {
            project.output.assumed_family_members.push(PortableTraitFamilyMemberV1 {
                inventory: inventory as u16,
                member: *member,
                invocation: *invocation,
            });
        }
        for (member, invocation) in descriptor.existential_invocations.iter() {
            project.output.existential_family_members.push(PortableTraitFamilyMemberV1 {
                inventory: inventory as u16,
                member: *member,
                invocation: *invocation,
            });
        }
        project.output.acquired_families.push(PortableAcquiredFamilyV1 {
            members: descriptor
                .members
                .iter()
                .map(|member| PortableAcquiredFamilyMemberV1 {
                    callable: to_stable_callable(&member.callable),
                    selector: member.domain.fixed().encode(),
                    positional_rest: member.domain.positional_rest(),
                    labeled_rest: member.domain.labeled_rest(),
                })
                .collect(),
            conditional: descriptor.conditional,
        });
    }
    project.output.family_operations = source.family_operations.iter().map(portable_operation).collect();
    for candidates in &source.family_candidate_sets {
        let mut portable = Vec::with_capacity(candidates.candidates.len());
        for candidate in candidates.candidates.iter() {
            portable.push(PortableFamilyCandidateV1 {
                operation: portable_operation(&candidate.operation),
                target: candidate.target.as_ref().map(|target| project.invocation_target(target)).transpose()?,
            });
        }
        project.output.family_candidate_sets.push(PortableFamilyCandidateSetV1 { candidates: portable });
    }
    for (index, invocation) in source.trait_invocations.iter().enumerate() {
        let portable = project.trait_invocation(invocation)?;
        project.output.trait_invocations.push(portable);
        if let Some(call_selector) = &invocation.call_selector {
            project
                .output
                .trait_call_selectors
                .push(telos_compiler_artifact::executable::semantic::PortableTraitCallSelectorV1 {
                    target: telos_compiler_artifact::executable::semantic::PortableTraitCallTargetV1::TraitInvocation { index: index as u32 },
                    call_selector: call_selector.encode(),
                });
        }
    }
    for (index, invocation) in source.trait_requirement_invocations.iter().enumerate() {
        let call_environment = invocation
            .call_environment_recipe
            .as_ref()
            .map(|recipe| project.ensure_call_environment(recipe))
            .transpose()?;
        project.output.trait_requirement_invocations.push(PortableTraitRequirementInvocationV1 {
            requirement: portable_trait_requirement(&invocation.requirement),
            requirement_slot: invocation.requirement_slot,
            call_environment,
        });
        if let Some(call_selector) = &invocation.call_selector {
            project
                .output
                .trait_call_selectors
                .push(telos_compiler_artifact::executable::semantic::PortableTraitCallSelectorV1 {
                    target: telos_compiler_artifact::executable::semantic::PortableTraitCallTargetV1::TraitRequirementInvocation { index: index as u32 },
                    call_selector: call_selector.encode(),
                });
        }
    }
    for (index, invocation) in source.existential_requirement_invocations.iter().enumerate() {
        project
            .output
            .existential_requirement_invocations
            .push(PortableExistentialRequirementInvocationV1 {
                trait_ref: to_stable_declaration(&invocation.trait_ref.declaration),
                requirement: portable_trait_requirement(&invocation.requirement),
                view_hint: invocation.view_hint,
                slot: invocation.slot,
                erases_self_result: invocation.erases_self_result,
            });
        if let Some(call_selector) = &invocation.call_selector {
            project
                .output
                .trait_call_selectors
                .push(telos_compiler_artifact::executable::semantic::PortableTraitCallSelectorV1 {
                    target: telos_compiler_artifact::executable::semantic::PortableTraitCallTargetV1::ExistentialRequirementInvocation { index: index as u32 },
                    call_selector: call_selector.encode(),
                });
        }
    }
    for pack in &source.existential_packs {
        let portable = project.existential_pack(pack)?;
        project.output.existential_packs.push(portable);
    }
    for pack in &source.checked_existential_packs {
        let target = project.runtime_type_recipe(pack.target)?;
        project.output.checked_existential_packs.push(PortableCheckedExistentialPackV1 {
            target_trait_ref: to_stable_declaration(&pack.target_trait_ref.declaration),
            target,
        });
    }
    for test in &source.type_tests {
        let target = project.runtime_type_recipe(test.target)?;
        project.output.type_tests.push(PortableReifiedTypeTestV1 {
            target,
            viewer: to_stable_module(&test.viewer),
        });
    }
    for carrier in &source.runtime_test_carriers {
        let bound = project.runtime_type_recipe(carrier.bound)?;
        let result_carrier = carrier.result_carrier.map(|recipe| project.runtime_type_recipe(recipe)).transpose()?;
        project.output.runtime_test_carriers.push(PortableRuntimeTestCarrierV1 {
            bound,
            result_carrier,
            viewer: to_stable_module(&carrier.viewer),
        });
    }
    for &recipe in &source.exact_value_types {
        let portable = project.runtime_type_recipe(recipe)?;
        project.output.exact_value_types.push(portable);
    }
    if !console_intrinsics.is_empty() {
        project.output.console_intrinsics = crate::artifact::console_intrinsic::encode_console_intrinsics(console_intrinsics);
    }
    let intrinsic_registry = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical();
    for (index, proof) in source.runtime_intrinsic_proofs.iter().enumerate() {
        let (binding, authority, native_anchor) = match proof.authority {
            telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::ExactCallable => {
                let Some(binding) = intrinsic_registry.binding_for_callable(&proof.callable) else {
                    return fail(
                        "runtime_intrinsics",
                        format!("runtime intrinsic site {index} references unregistered callable {:?}", proof.callable),
                    );
                };
                let Some(key) = proof.native_key else {
                    return fail(
                        "runtime_intrinsics",
                        format!("exact-callable runtime intrinsic site {index} is missing its native PrimitiveKey"),
                    );
                };
                let native_anchor = if native_anchor_by_key.is_empty() {
                    // Package executable images do not carry a local `native_anchors` table
                    // (Universe owns all native anchors). Admission verifies the exact
                    // `callable` against P7 authority, `RuntimeIntrinsicRegistry`,
                    // `NATIVE_SURFACE_CATALOG`, and the Universe prefix anchors.
                    None
                } else {
                    let Some(&anchor_id) = native_anchor_by_key.get(&key) else {
                        return fail(
                            "runtime_intrinsics",
                            format!("runtime intrinsic site {index} native key {key:?} has no captured NativeAnchorId"),
                        );
                    };
                    Some(anchor_id)
                };
                (binding, PortableRuntimeIntrinsicAuthorityV1::ExactCallable, native_anchor)
            }
            telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::CertifiedWrapper => {
                let Some(cert) = &proof.wrapper_certificate else {
                    return fail(
                        "runtime_intrinsics",
                        format!("certified-wrapper runtime intrinsic site {index} is missing its wrapper certificate"),
                    );
                };
                if cert.callable != to_stable_callable(&proof.callable) {
                    return fail(
                        "runtime_intrinsics",
                        format!("certified-wrapper runtime intrinsic site {index} callable disagrees with certificate"),
                    );
                }
                let delegated = match super::semantic_materialize::materialize_runtime_intrinsic_callable(&cert.delegated_callable) {
                    Ok(callable) => callable,
                    Err(detail) => return fail("runtime_intrinsics", detail),
                };
                let Some(binding) = intrinsic_registry.binding_for_callable(&delegated) else {
                    return fail(
                        "runtime_intrinsics",
                        format!(
                            "certified-wrapper runtime intrinsic site {index} delegated callable {:?} is unregistered",
                            delegated
                        ),
                    );
                };
                let cert_idx = if let Some(pos) = project
                    .output
                    .runtime_intrinsic_wrapper_certificates
                    .iter()
                    .position(|existing| existing == cert)
                {
                    pos
                } else {
                    let pos = project.output.runtime_intrinsic_wrapper_certificates.len();
                    project.output.runtime_intrinsic_wrapper_certificates.push(cert.clone());
                    pos
                };
                let Ok(cert_u32) = u32::try_from(cert_idx) else {
                    return fail("runtime_intrinsics", "wrapper certificate index exceeds u32".to_owned());
                };
                let cert_id = telos_compiler_artifact::executable::semantic::RuntimeIntrinsicWrapperCertificateId(cert_u32);
                (binding, PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { certificate: cert_id }, None)
            }
        };
        if binding.operation != proof.operation {
            return fail(
                "runtime_intrinsics",
                format!(
                    "runtime intrinsic site {index} operation {:?} disagrees with canonical binding {:?}",
                    proof.operation, binding.operation
                ),
            );
        }
        if binding.native_key != proof.native_key {
            return fail(
                "runtime_intrinsics",
                format!(
                    "runtime intrinsic site {index} native key {:?} disagrees with canonical binding {:?}",
                    proof.native_key, binding.native_key
                ),
            );
        }
        project.output.runtime_intrinsics.push(PortableRuntimeIntrinsicSiteV1 {
            operation: portable_runtime_intrinsic_operation(proof.operation),
            callable: to_stable_callable(&proof.callable),
            representation: portable_runtime_representation_proof(proof.representation),
            authority,
            coverage: portable_runtime_intrinsic_coverage(proof.coverage),
            orientation: proof.orientation.map(portable_bilateral_orientation),
            native_anchor,
        });
    }
    let mut site_rows = send_sites.iter().collect::<Vec<_>>();
    site_rows.sort_by_key(|(instruction, _)| **instruction);
    let mut portable_send_sites = Vec::with_capacity(site_rows.len());
    for (&instruction, site) in site_rows {
        let kind = match site {
            crate::chunk::ExecutableSendSite::Proven { .. } => PortableSendSiteKindV1::Proven,
            crate::chunk::ExecutableSendSite::Checked { caller_contract, .. } => PortableSendSiteKindV1::Checked {
                construction: project.ensure_data_construction(&caller_contract.message_construction)?,
            },
            crate::chunk::ExecutableSendSite::Unrecorded => {
                return fail("send_sites", "an unrecorded dispatch marker is never a persisted send-site row");
            }
        };
        // Checked Tuple result authority is defined by exact metadata roots,
        // including dependent templates. Keep those roots canonical rather
        // than decomposing them into a separate structural recipe graph.
        let checked_tuple_at = site.tuple_at().is_some();
        let mut push_exact_recipe =
            |recipe: Option<crate::typing::RuntimeTypeRecipe>, canonical: bool, label: &'static str| -> Result<Option<u32>, SemanticProjectionError> {
                let Some(recipe) = recipe else {
                    return Ok(None);
                };
                let portable = if canonical {
                    project.canonical_runtime_type_recipe(recipe)?
                } else {
                    project.runtime_type_recipe(recipe)?
                };
                let index = u32::try_from(project.output.exact_value_types.len()).map_err(|_| SemanticProjectionError {
                    family: "send_sites",
                    reason: format!("{label} index exceeds u32"),
                })?;
                project.output.exact_value_types.push(portable);
                Ok(Some(index))
            };
        let caller_surface = push_exact_recipe(site.caller_surface(), checked_tuple_at, "caller surface")?;
        let proven_contract = site.proven_contract();
        let proven_arguments = push_exact_recipe(proven_contract.as_ref().map(|c| c.arguments), false, "proven arguments")?;
        let proven_result = push_exact_recipe(proven_contract.as_ref().map(|c| c.result), checked_tuple_at, "proven result")?;
        let tuple_at = if let Some(at) = site.tuple_at_ref() {
            use crate::primitive::tuple::TupleCheckedKeyRecipe;
            use telos_compiler_artifact::executable::prototype::{PortableRangeKeyV1, PortableTupleAtSiteV1, PortableTupleOperationV1};
            if prototype_owner.is_none() || matches!(prototype_owner, Some(PrototypeOwnerV1::Callable { callable }) if callable != at.owner.as_ref()) {
                return fail("send_sites", "Tuple at site disagrees with canonical callable prototype owner");
            }
            let receiver = push_exact_recipe(Some(at.recipes.receiver), true, "Tuple operation receiver")?.unwrap();
            let payload = push_exact_recipe(Some(at.recipes.payload), true, "Tuple operation payload")?.unwrap();
            let result = push_exact_recipe(Some(at.recipes.result), true, "Tuple operation result")?.unwrap();
            let (operation, key, key_symbol, key_range) = match (at.operation, &at.recipes.key) {
                (crate::primitive::tuple::TupleCheckedOperation::SafeInteger, TupleCheckedKeyRecipe::Integer(key_term)) => (
                    PortableTupleOperationV1::SafeIntegerLookup,
                    push_exact_recipe(
                        Some(match at.legacy_literal_bits {
                            Some(_) => RuntimeTypeRecipe::Closed(*key_term),
                            None => RuntimeTypeRecipe::Template(*key_term),
                        }),
                        true,
                        "Tuple at key",
                    )?
                    .unwrap(),
                    None,
                    None,
                ),
                (crate::primitive::tuple::TupleCheckedOperation::RaisingInteger, TupleCheckedKeyRecipe::Integer(key_term)) => (
                    PortableTupleOperationV1::RaisingIntegerLookup,
                    push_exact_recipe(
                        Some(match at.legacy_literal_bits {
                            Some(_) => RuntimeTypeRecipe::Closed(*key_term),
                            None => RuntimeTypeRecipe::Template(*key_term),
                        }),
                        true,
                        "Tuple subscript key",
                    )?
                    .unwrap(),
                    None,
                    None,
                ),
                (crate::primitive::tuple::TupleCheckedOperation::SafeSymbol, TupleCheckedKeyRecipe::Symbol(symbol)) => {
                    (PortableTupleOperationV1::SafeSymbolLookup, payload, Some(symbol.to_string()), None)
                }
                (crate::primitive::tuple::TupleCheckedOperation::RaisingSymbol, TupleCheckedKeyRecipe::Symbol(symbol)) => {
                    (PortableTupleOperationV1::RaisingSymbolLookup, payload, Some(symbol.to_string()), None)
                }
                (crate::primitive::tuple::TupleCheckedOperation::RangeSlice, TupleCheckedKeyRecipe::Range { lower, upper, upper_inclusive }) => {
                    let lower = match lower {
                        Some(term) => push_exact_recipe(Some(RuntimeTypeRecipe::Closed(*term)), true, "Tuple slice lower")?,
                        None => None,
                    };
                    let upper = match upper {
                        Some(term) => push_exact_recipe(Some(RuntimeTypeRecipe::Closed(*term)), true, "Tuple slice upper")?,
                        None => None,
                    };
                    (
                        PortableTupleOperationV1::RangeSlice,
                        result,
                        None,
                        Some(PortableRangeKeyV1 {
                            lower,
                            upper,
                            upper_inclusive: *upper_inclusive,
                        }),
                    )
                }
                _ => return fail("send_sites", "checked Tuple operation disagrees with key recipe"),
            };
            Some(PortableTupleAtSiteV1 {
                expression: at.expression,
                receiver_slot: at.receiver_slot,
                literal_bits: at.legacy_literal_bits.unwrap_or_default(),
                receiver,
                key,
                payload: if operation == PortableTupleOperationV1::RangeSlice { result } else { payload },
                result,
                operation,
                key_symbol,
                key_range,
            })
        } else {
            None
        };
        let actual_scalar_arguments = if let Some(candidate) = site.actual_scalar_candidate()
            && tuple_at.is_none()
            && super::validate::scalar_candidate_source_eligible(snapshot, prototype_owner, candidate)
        {
            use telos_compiler_artifact::executable::prototype::{PortableActualScalarArgumentV1, PortableActualScalarArgumentsV1};
            let contributions = candidate
                .contributions
                .iter()
                .map(|slot| {
                    Ok(PortableActualScalarArgumentV1 {
                        producer: slot.producer,
                        label: slot.label.as_deref().map(str::to_owned),
                        recipe: push_exact_recipe(slot.recipe, true, "actual scalar argument")?,
                    })
                })
                .collect::<Result<Vec<_>, SemanticProjectionError>>()?;
            Some(PortableActualScalarArgumentsV1 {
                expression: candidate.expression,
                contributions,
            })
        } else {
            None
        };
        portable_send_sites.push(PortableSendSiteV2 {
            caller_surface,
            proven_arguments,
            proven_result,
            tuple_at,
            actual_scalar_arguments,
            instruction: u32::try_from(instruction).map_err(|_| SemanticProjectionError {
                family: "send_sites",
                reason: format!("send-site instruction {instruction} exceeds u32"),
            })?,
            kind,
        });
    }

    let mut proxy_site_rows = proxy_creation_sites.iter().collect::<Vec<_>>();
    proxy_site_rows.sort_by_key(|(instruction, _)| **instruction);
    let mut portable_proxy_creation_sites = Vec::with_capacity(proxy_site_rows.len());
    for (&instruction, spec) in proxy_site_rows {
        let instruction = u32::try_from(instruction).map_err(|_| SemanticProjectionError {
            family: "proxy_creation_sites",
            reason: format!("proxy-creation instruction {instruction} exceeds u32"),
        })?;
        let handler = spec
            .handler
            .as_ref()
            .map(|handler| match handler {
                crate::chunk::ExecutableProxyCreationHandler::Exact {
                    kind,
                    coordinate,
                    handler_invocation_slot,
                    site_parameter,
                    arm_parameter,
                    live,
                } => {
                    if (*handler_invocation_slot as usize) >= project.output.trait_invocations.len() {
                        return fail(
                            "proxy_creation_specs",
                            format!(
                                "proxy-creation handler invocation slot {handler_invocation_slot} is out of bounds (pool has {})",
                                project.output.trait_invocations.len()
                            ),
                        );
                    }
                    Ok(PortableProxyCreationHandlerV1::ExactAt {
                        kind: portable_interception_handler_kind(*kind),
                        wrapper: coordinate.wrapper.clone(),
                        evidence_slot: coordinate.slot,
                        handler_invocation: *handler_invocation_slot,
                        site_parameter: portable_type_parameter(site_parameter),
                        arm_parameter: portable_type_parameter(arm_parameter),
                        live: portable_interception_handler_live(live),
                    })
                }
                crate::chunk::ExecutableProxyCreationHandler::Forwarded { kind, coordinate } => Ok(PortableProxyCreationHandlerV1::ForwardedAt {
                    kind: portable_interception_handler_kind(*kind),
                    wrapper: coordinate.wrapper.clone(),
                    evidence_slot: coordinate.slot,
                }),
            })
            .transpose()?;
        let transform = spec.transform.map(|recipe| project.runtime_type_recipe(recipe)).transpose()?;
        let spec_index = u32::try_from(project.output.proxy_creation_specs.len()).map_err(|_| SemanticProjectionError {
            family: "proxy_creation_specs",
            reason: "proxy-creation spec count exceeds u32".into(),
        })?;
        project.output.proxy_creation_specs.push(PortableProxyCreationSpecV1 {
            selectors: spec.selectors.as_ref().map(|selectors| selectors.iter().map(|s| s.to_string()).collect()),
            handler,
            transform,
            delivery: if let Some(route) = &spec.final_route {
                PortableProxyDeliveryV1::FinalRoute {
                    callable: to_stable_callable(route),
                }
            } else if spec.argument_map_identity {
                PortableProxyDeliveryV1::IdentityArgumentMap
            } else {
                PortableProxyDeliveryV1::Ordinary
            },
        });
        portable_proxy_creation_sites.push(PortableProxyCreationSiteV1 { instruction, spec: spec_index });
    }

    let mut restriction_site_rows = family_restriction_sites.iter().collect::<Vec<_>>();
    restriction_site_rows.sort_by_key(|(instruction, _)| **instruction);
    let mut portable_family_restriction_sites = Vec::with_capacity(restriction_site_rows.len());
    for (&instruction, spec) in restriction_site_rows {
        let instruction = u32::try_from(instruction).map_err(|_| SemanticProjectionError {
            family: "family_restriction_sites",
            reason: format!("Family restriction instruction {instruction} exceeds u32"),
        })?;
        let spec_index = u32::try_from(project.output.family_restriction_specs.len()).map_err(|_| SemanticProjectionError {
            family: "family_restriction_specs",
            reason: "Family restriction spec count exceeds u32".into(),
        })?;
        let scope_type = spec.scope_type.map(|recipe| project.runtime_type_recipe(recipe)).transpose()?;
        let result_type = project.runtime_type_recipe(spec.result_type)?;
        project.output.family_restriction_specs.push(PortableFamilyRestrictionSpecV1 {
            domains: spec
                .scope
                .domains()
                .iter()
                .map(|domain| PortableSelectorDomainV1 {
                    fixed: domain.fixed().encode(),
                    positional_rest: domain.positional_rest(),
                    labeled_rest: domain.labeled_rest(),
                })
                .collect(),
            scope_type,
            result_type,
        });
        portable_family_restriction_sites.push(PortableFamilyRestrictionSiteV1 { instruction, spec: spec_index });
    }

    // `TypeTestSurface` operands index this table directly, so source order
    // is preserved.
    for spec in type_test_surfaces {
        let portable = project.surface_test(spec)?;
        project.output.type_test_surfaces.push(portable);
    }

    // Call-environment recipes keep their source-indexed prefix (see above),
    // so the emitter's recipe index is the portable environment index.
    let mut environment_rows = resolved_call_environments.iter().collect::<Vec<_>>();
    environment_rows.sort_by_key(|(instruction, _)| **instruction);
    let mut portable_resolved_call_environments = Vec::with_capacity(environment_rows.len());
    for (&instruction, &environment) in environment_rows {
        if usize::from(environment) >= source.call_environment_recipes.len() {
            return fail(
                "resolved_call_environments",
                format!(
                    "resolved call environment {environment} is out of bounds (pool has {})",
                    source.call_environment_recipes.len()
                ),
            );
        }
        portable_resolved_call_environments.push(PortableResolvedCallEnvironmentSiteV1 {
            instruction: u32::try_from(instruction).map_err(|_| SemanticProjectionError {
                family: "resolved_call_environments",
                reason: format!("resolved call-environment instruction {instruction} exceeds u32"),
            })?,
            environment: u32::from(environment),
        });
    }

    let mut variant_rows = variant_constructions.iter().collect::<Vec<_>>();
    variant_rows.sort_by_key(|(instruction, _)| **instruction);
    let mut portable_variant_constructions = Vec::with_capacity(variant_rows.len());
    for (&instruction, spec) in variant_rows {
        let instruction = u32::try_from(instruction).map_err(|_| SemanticProjectionError {
            family: "variant_constructions",
            reason: format!("variant-construction instruction {instruction} exceeds u32"),
        })?;
        // Skip source-only specs whose type recipe was not registered in the
        // portable metadata pool (sentinel pool u32::MAX); otherwise project
        // the exact variant specialization recipe.
        let type_recipe = match spec.type_recipe {
            RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base { pool, .. }) | RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool, .. })
                if pool.0 == u32::MAX =>
            {
                continue;
            }
            recipe => project.runtime_type_recipe(recipe)?,
        };
        let construction_index = u32::try_from(project.output.variant_constructions.len()).map_err(|_| SemanticProjectionError {
            family: "variant_constructions",
            reason: "variant-construction count exceeds u32".into(),
        })?;
        project.output.variant_constructions.push(PortableVariantConstructionV1 {
            variant: to_stable_variant(&spec.variant),
            arity: spec.arity,
            type_recipe,
        });
        portable_variant_constructions.push(PortableVariantConstructionSiteV1 {
            instruction,
            construction: construction_index,
        });
    }

    let mut output = project.output;
    canonicalize_type_recipe_ids(&mut output)?;
    let (portable_case_trait_sites, portable_case_provenance_anchors) = project_case_trait_metadata(
        snapshot,
        prototype_owner,
        portable_case_metadata_owner,
        case_trait_sites,
        case_provenance_anchors,
        portable_case_trait_sites,
        portable_case_provenance_anchors,
    )?;
    Ok(ProjectedSemanticPool {
        pool: output,
        send_sites: portable_send_sites,
        proxy_creation_sites: portable_proxy_creation_sites,
        family_restriction_sites: portable_family_restriction_sites,
        resolved_call_environments: portable_resolved_call_environments,
        variant_constructions: portable_variant_constructions,
        case_trait_sites: portable_case_trait_sites,
        case_provenance_anchors: portable_case_provenance_anchors,
    })
}

fn project_case_trait_metadata(
    snapshot: &SemanticSnapshot,
    prototype_owner: Option<&PrototypeOwnerV1>,
    portable_case_metadata_owner: Option<&telos_type_meta::identity::StableCallableRef>,
    case_trait_sites: &std::collections::HashMap<usize, crate::chunk::CaseTraitSite>,
    case_provenance_anchors: &std::collections::HashMap<usize, crate::chunk::CaseProvenanceAnchor>,
    portable_case_trait_sites: &[PortableCaseTraitSiteV1],
    portable_case_provenance_anchors: &[PortableCaseProvenanceAnchorV1],
) -> ProjectionResult<(Vec<PortableCaseTraitSiteV1>, Vec<PortableCaseProvenanceAnchorV1>)> {
    use telos_semantic::identity::ExpressionId;

    let has_native_case_metadata = !case_trait_sites.is_empty() || !case_provenance_anchors.is_empty();
    let has_portable_case_metadata = !portable_case_trait_sites.is_empty() || !portable_case_provenance_anchors.is_empty();
    if has_native_case_metadata && (has_portable_case_metadata || portable_case_metadata_owner.is_some()) {
        return fail("case_trait_sites", "native and transported portable case metadata overlap");
    }
    if !has_native_case_metadata && has_portable_case_metadata {
        let Some(PrototypeOwnerV1::Callable { callable }) = prototype_owner else {
            return fail("case_trait_sites", "transported case metadata requires an exact callable-owned prototype");
        };
        if portable_case_metadata_owner != Some(callable) {
            return fail("case_trait_sites", "transported case metadata owner disagrees with its prototype owner");
        }
        return Ok((portable_case_trait_sites.to_vec(), portable_case_provenance_anchors.to_vec()));
    }
    if !has_native_case_metadata {
        if portable_case_metadata_owner.is_some() {
            return fail("case_trait_sites", "transported case metadata owner is present without case rows");
        }
        return Ok((Vec::new(), Vec::new()));
    }

    let native_owner = case_trait_sites
        .values()
        .next()
        .map(|site| &site.callable)
        .or_else(|| case_provenance_anchors.values().next().map(|anchor| &anchor.callable))
        .expect("nonempty case metadata has an owner");
    if case_trait_sites.values().any(|site| &site.callable != native_owner) || case_provenance_anchors.values().any(|anchor| &anchor.callable != native_owner) {
        return fail("case_trait_sites", "case-trait site and anchor rows have different callable owners");
    }
    let Some(PrototypeOwnerV1::Callable { callable: expected_owner }) = prototype_owner else {
        return fail("case_trait_sites", "case-trait metadata requires an exact callable-owned prototype");
    };
    if telos_semantic::metadata::stable_identity::to_stable_callable(native_owner) != *expected_owner {
        return fail("case_trait_sites", "case-trait metadata owner disagrees with its prototype owner");
    }

    let mut matching_analyses = snapshot
        .executable_analyses()
        .filter(|(owner, analysis)| *owner == native_owner && analysis.callable == *native_owner);
    let Some((_, analysis)) = matching_analyses.next() else {
        return fail("case_trait_sites", "case-trait metadata owner has no executable semantic analysis");
    };
    if matching_analyses.next().is_some() {
        return fail("case_trait_sites", "case-trait metadata owner has ambiguous executable semantic analyses");
    }

    let identity_ordinals =
        telos_semantic::artifact::export::callable_analysis_identity_ordinals(native_owner, analysis).map_err(|error| SemanticProjectionError {
            family: "case_trait_sites",
            reason: format!("canonical callable identity ordinal projection failed: {error}"),
        })?;
    let expression_ordinal = |expression: ExpressionId, family| {
        identity_ordinals.expression(expression).ok_or_else(|| SemanticProjectionError {
            family,
            reason: format!("expression {expression:?} is outside the owning callable analysis"),
        })
    };

    let mut native_sites = case_trait_sites.iter().collect::<Vec<_>>();
    native_sites.sort_by_key(|(instruction, _)| **instruction);
    let mut portable_sites = Vec::with_capacity(native_sites.len());
    for (&instruction, site) in native_sites {
        let instruction = u32::try_from(instruction).map_err(|_| SemanticProjectionError {
            family: "case_trait_sites",
            reason: format!("case-trait instruction {instruction} exceeds u32"),
        })?;
        let operation = expression_ordinal(site.operation, "case_trait_sites")?;
        if analysis
            .expressions
            .get(&site.operation)
            .is_none_or(|expression| expression.case_trait_dispatch.is_none())
        {
            return fail(
                "case_trait_sites",
                format!("operation expression {operation} has no Patch-1 case-trait certificate"),
            );
        }
        portable_sites.push(PortableCaseTraitSiteV1 { instruction, operation });
    }

    let mut native_anchors = case_provenance_anchors.iter().collect::<Vec<_>>();
    native_anchors.sort_by_key(|(instruction, _)| **instruction);
    let mut portable_anchors = Vec::with_capacity(native_anchors.len());
    for (&instruction, anchor) in native_anchors {
        let instruction = u32::try_from(instruction).map_err(|_| SemanticProjectionError {
            family: "case_provenance_anchors",
            reason: format!("case provenance instruction {instruction} exceeds u32"),
        })?;
        let kind = match &anchor.kind {
            crate::chunk::CaseProvenanceAnchorKind::VariantTest { match_expression, arm_index } => PortableCaseAnchorKindV1::VariantTest {
                match_expression: expression_ordinal(*match_expression, "case_provenance_anchors")?,
                arm: *arm_index,
            },
            crate::chunk::CaseProvenanceAnchorKind::Payload {
                match_expression,
                arm_index,
                binding,
                field,
            } => {
                let binding = identity_ordinals.binding(*binding).ok_or_else(|| SemanticProjectionError {
                    family: "case_provenance_anchors",
                    reason: format!("binding {binding:?} is outside the owning callable analysis"),
                })?;
                PortableCaseAnchorKindV1::Payload {
                    match_expression: expression_ordinal(*match_expression, "case_provenance_anchors")?,
                    arm: *arm_index,
                    binding,
                    field: field.index,
                }
            }
            crate::chunk::CaseProvenanceAnchorKind::BindingRead { expression } => {
                let ordinal = expression_ordinal(*expression, "case_provenance_anchors")?;
                if analysis.expressions.get(expression).is_none_or(|row| row.binding_read.is_none()) {
                    return fail(
                        "case_provenance_anchors",
                        format!("binding-read expression {ordinal} has no exact binding identity"),
                    );
                }
                PortableCaseAnchorKindV1::BindingRead { expression: ordinal }
            }
            crate::chunk::CaseProvenanceAnchorKind::BindingInitialization { binding, producer } => {
                let binding_ordinal = identity_ordinals.binding(*binding).ok_or_else(|| SemanticProjectionError {
                    family: "case_provenance_anchors",
                    reason: format!("binding {binding:?} is outside the owning callable analysis"),
                })?;
                let producer_ordinal = expression_ordinal(*producer, "case_provenance_anchors")?;
                let Some(relation) = analysis.checked_case_result_bindings.get(binding) else {
                    return fail(
                        "case_provenance_anchors",
                        format!("binding {binding_ordinal} has no exact checked case-result binding relation"),
                    );
                };
                if relation.producer != *producer {
                    return fail(
                        "case_provenance_anchors",
                        format!(
                            "binding {binding_ordinal} producer {producer_ordinal} disagrees with semantic relation {:?}",
                            relation.producer
                        ),
                    );
                }
                if analysis.expressions.get(producer).is_none_or(|row| row.checked_case_call_transfer.is_none()) {
                    return fail(
                        "case_provenance_anchors",
                        format!("binding-initialization producer {producer_ordinal} has no exact semantic transfer"),
                    );
                }
                PortableCaseAnchorKindV1::BindingInitialization {
                    binding: binding_ordinal,
                    producer_expression: producer_ordinal,
                }
            }
            crate::chunk::CaseProvenanceAnchorKind::CheckedCall {
                expression,
                case_local,
                variant,
            } => {
                let ordinal = expression_ordinal(*expression, "case_provenance_anchors")?;
                if analysis.expressions.get(expression).is_none_or(|row| row.checked_case_call_transfer.is_none()) {
                    return fail(
                        "case_provenance_anchors",
                        format!("checked-call expression {ordinal} has no exact semantic transfer"),
                    );
                }
                PortableCaseAnchorKindV1::CheckedCall {
                    expression: ordinal,
                    case_local: *case_local,
                    variant: *variant,
                }
            }
        };
        portable_anchors.push(PortableCaseProvenanceAnchorV1 { instruction, kind });
    }
    Ok((portable_sites, portable_anchors))
}

pub(crate) struct SemanticPoolProjector<'a> {
    vm: &'a crate::vm::VM,
    snapshot: &'a SemanticSnapshot,
    source_constants: &'a [ConstantId],
    output: PortableSemanticPoolV1,
    construction_specs: Vec<Arc<DataConstructionLoweringSpec>>,
    active_types: std::collections::HashSet<RuntimeTypeRef>,
    active_kinds: std::collections::HashSet<crate::typing::handle::RuntimeKindRef>,
}

impl<'a> SemanticPoolProjector<'a> {
    pub(crate) fn new(vm: &'a crate::vm::VM, snapshot: &'a SemanticSnapshot, source_constants: &'a [ConstantId]) -> Self {
        Self {
            vm,
            snapshot,
            source_constants,
            output: empty_pool(),
            construction_specs: Vec::new(),
            active_types: std::collections::HashSet::new(),
            active_kinds: std::collections::HashSet::new(),
        }
    }

    pub(crate) fn finish_attributes(self, section: &mut PortableExecutableAttributeSectionV1) -> ProjectionResult<()> {
        section.semantic_pool = self.output;
        canonicalize_attribute_type_recipes(section)
    }
}

fn append_recipe_key_part(output: &mut Vec<u8>, bytes: &[u8]) {
    output.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    output.extend_from_slice(bytes);
}

fn append_recipe_key_debug(output: &mut Vec<u8>, value: &impl std::fmt::Debug) {
    // Callers pass stable non-recipe payloads; recipe IDs are expanded recursively first.
    append_recipe_key_part(output, format!("{value:?}").as_bytes());
}

fn append_recipe_key_children(output: &mut Vec<u8>, children: impl IntoIterator<Item = Vec<u8>>) {
    let children = children.into_iter().collect::<Vec<_>>();
    output.extend_from_slice(&(children.len() as u64).to_be_bytes());
    for child in children {
        append_recipe_key_part(output, &child);
    }
}

fn portable_kind_recipe_key(
    recipes: &[PortableKindRecipeV1],
    id: PortableKindRecipeId,
    memo: &mut [Option<Vec<u8>>],
    active: &mut std::collections::BTreeSet<u32>,
    depth: usize,
) -> ProjectionResult<Vec<u8>> {
    if depth > 128 {
        return fail("kind_recipes", "portable kind key exceeds maximum structural depth");
    }
    let index = id.0 as usize;
    if let Some(key) = memo.get(index).and_then(Option::as_ref) {
        return Ok(key.clone());
    }
    if !active.insert(id.0) {
        return fail("kind_recipes", "portable kind recipe graph contains a cycle");
    }
    let recipe = recipes.get(index).ok_or_else(|| SemanticProjectionError {
        family: "kind_recipes",
        reason: format!("portable kind recipe {} is out of bounds", id.0),
    })?;
    let mut key = Vec::new();
    match recipe {
        PortableKindRecipeV1::Canonical { digest } => {
            key.push(0);
            key.extend_from_slice(digest);
        }
        PortableKindRecipeV1::Type => key.push(1),
        PortableKindRecipeV1::Arrow { parameters, result } => {
            key.push(2);
            let parameters = parameters
                .iter()
                .map(|parameter| portable_kind_recipe_key(recipes, *parameter, memo, active, depth + 1))
                .collect::<ProjectionResult<Vec<_>>>()?;
            append_recipe_key_children(&mut key, parameters);
            append_recipe_key_part(&mut key, &portable_kind_recipe_key(recipes, *result, memo, active, depth + 1)?);
        }
    }
    active.remove(&id.0);
    memo[index] = Some(key.clone());
    Ok(key)
}

#[allow(
    clippy::too_many_arguments,
    reason = "Recursive structural hashing keeps parallel type and kind relocation state explicit"
)]
fn portable_type_recipe_key(
    recipes: &[PortableTypeRecipeV1],
    kind_recipes: &[PortableKindRecipeV1],
    id: PortableTypeRecipeId,
    memo: &mut [Option<Vec<u8>>],
    active: &mut std::collections::BTreeSet<u32>,
    kind_memo: &mut [Option<Vec<u8>>],
    active_kinds: &mut std::collections::BTreeSet<u32>,
    depth: usize,
) -> ProjectionResult<Vec<u8>> {
    if depth > 128 {
        return fail("type_recipes", "portable type key exceeds maximum structural depth");
    }
    let index = id.0 as usize;
    if let Some(key) = memo.get(index).and_then(Option::as_ref) {
        return Ok(key.clone());
    }
    if !active.insert(id.0) {
        return fail("type_recipes", "portable type recipe graph contains a cycle");
    }
    let recipe = recipes.get(index).ok_or_else(|| SemanticProjectionError {
        family: "type_recipes",
        reason: format!("portable type recipe {} is out of bounds", id.0),
    })?;
    let mut key = Vec::new();
    match recipe {
        PortableTypeRecipeV1::Canonical { digest } => {
            key.push(0);
            key.extend_from_slice(digest);
        }
        PortableTypeRecipeV1::Parameter { parameter } => {
            key.push(1);
            append_recipe_key_debug(&mut key, parameter);
        }
        PortableTypeRecipeV1::Applied { origin, arguments } => {
            key.push(2);
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *origin, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
            let arguments = arguments
                .iter()
                .map(|argument| portable_type_recipe_key(recipes, kind_recipes, *argument, memo, active, kind_memo, active_kinds, depth + 1))
                .collect::<ProjectionResult<Vec<_>>>()?;
            append_recipe_key_children(&mut key, arguments);
        }
        PortableTypeRecipeV1::Tuple { elements } => {
            key.push(3);
            let elements = elements
                .iter()
                .map(|element| portable_type_recipe_key(recipes, kind_recipes, *element, memo, active, kind_memo, active_kinds, depth + 1))
                .collect::<ProjectionResult<Vec<_>>>()?;
            append_recipe_key_children(&mut key, elements);
        }
        PortableTypeRecipeV1::Record { labels, values } => {
            key.push(4);
            append_recipe_key_debug(&mut key, labels);
            let values = values
                .iter()
                .map(|value| portable_type_recipe_key(recipes, kind_recipes, *value, memo, active, kind_memo, active_kinds, depth + 1))
                .collect::<ProjectionResult<Vec<_>>>()?;
            append_recipe_key_children(&mut key, values);
        }
        PortableTypeRecipeV1::Pack { positionals, labels, labeled } => {
            key.push(5);
            let positionals = positionals
                .iter()
                .map(|value| portable_type_recipe_key(recipes, kind_recipes, *value, memo, active, kind_memo, active_kinds, depth + 1))
                .collect::<ProjectionResult<Vec<_>>>()?;
            append_recipe_key_children(&mut key, positionals);
            append_recipe_key_debug(&mut key, labels);
            let labeled = labeled
                .iter()
                .map(|value| portable_type_recipe_key(recipes, kind_recipes, *value, memo, active, kind_memo, active_kinds, depth + 1))
                .collect::<ProjectionResult<Vec<_>>>()?;
            append_recipe_key_children(&mut key, labeled);
        }
        PortableTypeRecipeV1::Union { members } => {
            key.push(6);
            let mut members = members
                .iter()
                .map(|member| portable_type_recipe_key(recipes, kind_recipes, *member, memo, active, kind_memo, active_kinds, depth + 1))
                .collect::<ProjectionResult<Vec<_>>>()?;
            members.sort_unstable();
            append_recipe_key_children(&mut key, members);
        }
        PortableTypeRecipeV1::Dynamic => key.push(7),
        PortableTypeRecipeV1::Nominal { class } => {
            key.push(8);
            append_recipe_key_debug(&mut key, class);
        }
        PortableTypeRecipeV1::TupleLabeled { elements } => {
            key.push(9);
            key.extend_from_slice(&(elements.len() as u64).to_be_bytes());
            for element in elements {
                append_recipe_key_debug(&mut key, &element.label);
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, element.ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
        }
        PortableTypeRecipeV1::OpenTuple {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            key.push(21);
            key.extend_from_slice(&(elements.len() as u64).to_be_bytes());
            for element in elements {
                append_recipe_key_debug(&mut key, &element.label);
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, element.ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
            for tail in [positional_remainder, labeled_remainder] {
                match tail {
                    PortableTupleRemainderV1::Closed => key.push(0),
                    PortableTupleRemainderV1::Unconstrained => key.push(1),
                    PortableTupleRemainderV1::Typed { ty } => {
                        key.push(2);
                        append_recipe_key_part(
                            &mut key,
                            &portable_type_recipe_key(recipes, kind_recipes, *ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                        );
                    }
                }
            }
        }
        PortableTypeRecipeV1::RecordKeys { fields } => {
            key.push(10);
            key.extend_from_slice(&(fields.len() as u64).to_be_bytes());
            for field in fields {
                append_recipe_key_debug(&mut key, &field.key);
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, field.ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
        }
        PortableTypeRecipeV1::Callable { parameters, return_type } => {
            key.push(11);
            key.extend_from_slice(&(parameters.len() as u64).to_be_bytes());
            for parameter in parameters {
                append_recipe_key_debug(&mut key, &parameter.label);
                append_recipe_key_debug(&mut key, &parameter.rest);
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, parameter.ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *return_type, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
        }
        PortableTypeRecipeV1::CallableExact { parameters, return_type } => {
            key.push(19);
            key.extend_from_slice(&(parameters.len() as u64).to_be_bytes());
            for parameter in parameters {
                append_recipe_key_debug(&mut key, &parameter.label);
                append_recipe_key_debug(&mut key, &parameter.rest_mode);
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, parameter.ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *return_type, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
        }
        PortableTypeRecipeV1::CallableContract { parameters, return_type } => {
            key.push(20);
            key.extend_from_slice(&(parameters.len() as u64).to_be_bytes());
            for parameter in parameters {
                append_recipe_key_debug(&mut key, &parameter.label);
                append_recipe_key_debug(&mut key, &parameter.rest_mode);
                append_recipe_key_debug(&mut key, &parameter.rest_value);
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, parameter.ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *return_type, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
        }
        PortableTypeRecipeV1::TypeLambda { parameters, body } => {
            key.push(12);
            key.extend_from_slice(&(parameters.len() as u64).to_be_bytes());
            for parameter in parameters {
                append_recipe_key_debug(&mut key, &parameter.name);
                append_recipe_key_part(
                    &mut key,
                    &portable_kind_recipe_key(kind_recipes, parameter.kind, kind_memo, active_kinds, depth + 1)?,
                );
            }
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *body, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
        }
        PortableTypeRecipeV1::Special { name } => {
            key.push(13);
            append_recipe_key_debug(&mut key, name);
        }
        PortableTypeRecipeV1::SelfType { class } => {
            key.push(14);
            append_recipe_key_debug(&mut key, class);
        }
        PortableTypeRecipeV1::TypePack { elements } => {
            key.push(16);
            key.extend_from_slice(&(elements.len() as u64).to_be_bytes());
            for element in elements {
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, *element, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
        }
        PortableTypeRecipeV1::LabeledTypePack { labels, elements } => {
            key.push(17);
            append_recipe_key_debug(&mut key, labels);
            key.extend_from_slice(&(elements.len() as u64).to_be_bytes());
            for element in elements {
                append_recipe_key_part(
                    &mut key,
                    &portable_type_recipe_key(recipes, kind_recipes, *element, memo, active, kind_memo, active_kinds, depth + 1)?,
                );
            }
        }
        PortableTypeRecipeV1::CompleteTypePack { positionals, labeled } => {
            key.push(18);
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *positionals, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *labeled, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
        }
        PortableTypeRecipeV1::AppliedStatic { origin, arguments } => {
            key.push(15);
            append_recipe_key_part(
                &mut key,
                &portable_type_recipe_key(recipes, kind_recipes, *origin, memo, active, kind_memo, active_kinds, depth + 1)?,
            );
            key.extend_from_slice(&(arguments.len() as u64).to_be_bytes());
            for argument in arguments {
                match argument {
                    PortableStaticTypeArgumentV1::Term { ty } => {
                        key.push(0);
                        append_recipe_key_part(
                            &mut key,
                            &portable_type_recipe_key(recipes, kind_recipes, *ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                        );
                    }
                    PortableStaticTypeArgumentV1::RecordRow { fields, tail } => {
                        key.push(1);
                        key.extend_from_slice(&(fields.len() as u64).to_be_bytes());
                        for field in fields {
                            append_recipe_key_debug(&mut key, &field.key);
                            append_recipe_key_part(
                                &mut key,
                                &portable_type_recipe_key(recipes, kind_recipes, field.ty, memo, active, kind_memo, active_kinds, depth + 1)?,
                            );
                        }
                        append_recipe_key_debug(&mut key, tail);
                    }
                    PortableStaticTypeArgumentV1::DynamicType => key.push(2),
                    PortableStaticTypeArgumentV1::ValueParameter { parameter } => {
                        key.push(3);
                        append_recipe_key_debug(&mut key, parameter);
                    }
                    PortableStaticTypeArgumentV1::Value { digest } => {
                        key.push(4);
                        key.extend_from_slice(digest);
                    }
                }
            }
        }
    }
    active.remove(&id.0);
    memo[index] = Some(key.clone());
    Ok(key)
}

fn remap_type_recipe_id(id: &mut PortableTypeRecipeId, remap: &[PortableTypeRecipeId]) -> ProjectionResult<()> {
    *id = *remap.get(id.0 as usize).ok_or_else(|| SemanticProjectionError {
        family: "type_recipes",
        reason: format!("portable type recipe reference {} is out of bounds", id.0),
    })?;
    Ok(())
}

fn rewrite_type_recipe_refs(
    recipe: &mut PortableTypeRecipeV1,
    keys: &[Vec<u8>],
    remap: &[PortableTypeRecipeId],
    kind_remap: &[PortableKindRecipeId],
) -> ProjectionResult<()> {
    match recipe {
        PortableTypeRecipeV1::Canonical { .. }
        | PortableTypeRecipeV1::Parameter { .. }
        | PortableTypeRecipeV1::Dynamic
        | PortableTypeRecipeV1::Nominal { .. }
        | PortableTypeRecipeV1::Special { .. }
        | PortableTypeRecipeV1::SelfType { .. } => {}
        PortableTypeRecipeV1::Applied { origin, arguments } => {
            remap_type_recipe_id(origin, remap)?;
            for argument in arguments {
                remap_type_recipe_id(argument, remap)?;
            }
        }
        PortableTypeRecipeV1::Tuple { elements } => {
            for element in elements {
                remap_type_recipe_id(element, remap)?;
            }
        }
        PortableTypeRecipeV1::Record { values, .. } => {
            for value in values {
                remap_type_recipe_id(value, remap)?;
            }
        }
        PortableTypeRecipeV1::Pack { positionals, labeled, .. } => {
            for value in positionals.iter_mut().chain(labeled.iter_mut()) {
                remap_type_recipe_id(value, remap)?;
            }
        }
        PortableTypeRecipeV1::Union { members } => {
            members.sort_by(|left, right| keys[left.0 as usize].cmp(&keys[right.0 as usize]));
            for member in members {
                remap_type_recipe_id(member, remap)?;
            }
        }
        PortableTypeRecipeV1::TupleLabeled { elements } => {
            for element in elements {
                remap_type_recipe_id(&mut element.ty, remap)?;
            }
        }
        PortableTypeRecipeV1::OpenTuple {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            for element in elements {
                remap_type_recipe_id(&mut element.ty, remap)?;
            }
            for tail in [positional_remainder, labeled_remainder] {
                if let PortableTupleRemainderV1::Typed { ty } = tail {
                    remap_type_recipe_id(ty, remap)?;
                }
            }
        }
        PortableTypeRecipeV1::RecordKeys { fields } => {
            for field in fields {
                remap_type_recipe_id(&mut field.ty, remap)?;
            }
        }
        PortableTypeRecipeV1::Callable { parameters, return_type } => {
            for parameter in parameters {
                remap_type_recipe_id(&mut parameter.ty, remap)?;
            }
            remap_type_recipe_id(return_type, remap)?;
        }
        PortableTypeRecipeV1::CallableExact { parameters, return_type } => {
            for parameter in parameters {
                remap_type_recipe_id(&mut parameter.ty, remap)?;
            }
            remap_type_recipe_id(return_type, remap)?;
        }
        PortableTypeRecipeV1::CallableContract { parameters, return_type } => {
            for parameter in parameters {
                remap_type_recipe_id(&mut parameter.ty, remap)?;
            }
            remap_type_recipe_id(return_type, remap)?;
        }
        PortableTypeRecipeV1::TypeLambda { parameters, body } => {
            for parameter in parameters {
                remap_kind_recipe_id(&mut parameter.kind, kind_remap)?;
            }
            remap_type_recipe_id(body, remap)?;
        }
        PortableTypeRecipeV1::TypePack { elements } | PortableTypeRecipeV1::LabeledTypePack { elements, .. } => {
            for element in elements {
                remap_type_recipe_id(element, remap)?;
            }
        }
        PortableTypeRecipeV1::CompleteTypePack { positionals, labeled } => {
            remap_type_recipe_id(positionals, remap)?;
            remap_type_recipe_id(labeled, remap)?;
        }
        PortableTypeRecipeV1::AppliedStatic { origin, arguments } => {
            remap_type_recipe_id(origin, remap)?;
            for argument in arguments {
                match argument {
                    PortableStaticTypeArgumentV1::Term { ty } => remap_type_recipe_id(ty, remap)?,
                    PortableStaticTypeArgumentV1::RecordRow { fields, .. } => {
                        for field in fields {
                            remap_type_recipe_id(&mut field.ty, remap)?;
                        }
                    }
                    PortableStaticTypeArgumentV1::DynamicType
                    | PortableStaticTypeArgumentV1::ValueParameter { .. }
                    | PortableStaticTypeArgumentV1::Value { .. } => {}
                }
            }
        }
    }
    Ok(())
}

fn remap_kind_recipe_id(id: &mut PortableKindRecipeId, remap: &[PortableKindRecipeId]) -> ProjectionResult<()> {
    *id = *remap.get(id.0 as usize).ok_or_else(|| SemanticProjectionError {
        family: "kind_recipes",
        reason: format!("portable kind recipe reference {} is out of bounds", id.0),
    })?;
    Ok(())
}

fn rewrite_kind_recipe_refs(recipe: &mut PortableKindRecipeV1, remap: &[PortableKindRecipeId]) -> ProjectionResult<()> {
    if let PortableKindRecipeV1::Arrow { parameters, result } = recipe {
        for parameter in parameters {
            remap_kind_recipe_id(parameter, remap)?;
        }
        remap_kind_recipe_id(result, remap)?;
    }
    Ok(())
}

fn remap_runtime_type_recipe(recipe: &mut PortableRuntimeTypeRecipeV1, remap: &[PortableTypeRecipeId]) -> ProjectionResult<()> {
    match recipe {
        PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => remap_type_recipe_id(ty, remap),
    }
}

fn remap_type_binding(binding: &mut PortableTypeBindingV1, remap: &[PortableTypeRecipeId]) -> ProjectionResult<()> {
    remap_runtime_type_recipe(&mut binding.recipe, remap)
}

fn remap_conformance_slot(slot: &mut PortableConformanceSlotV1, remap: &[PortableTypeRecipeId]) -> ProjectionResult<()> {
    match slot {
        PortableConformanceSlotV1::Selection { nested, .. } => {
            for entry in nested {
                remap_conformance_slot(&mut entry.recipe, remap)?;
            }
        }
        PortableConformanceSlotV1::Forwarded { .. } | PortableConformanceSlotV1::Packed { .. } => {}
        PortableConformanceSlotV1::DerivedConditional { bindings, nested, .. } => {
            for binding in bindings {
                remap_type_binding(binding, remap)?;
            }
            for entry in nested {
                remap_conformance_slot(&mut entry.recipe, remap)?;
            }
        }
    }
    Ok(())
}

fn remap_trait_selection_target(target: &mut PortableTraitSelectionTargetV1, remap: &[PortableTypeRecipeId]) -> ProjectionResult<()> {
    if let PortableTraitSelectionTargetV1::DataComponent { specialized_type, .. } = target {
        remap_type_recipe_id(specialized_type, remap)?;
    }
    Ok(())
}

fn canonicalize_type_recipe_ids(pool: &mut PortableSemanticPoolV1) -> ProjectionResult<Vec<PortableTypeRecipeId>> {
    let original_kinds = pool.kind_recipes.clone();
    let kind_remap = canonicalize_kind_recipe_ids(&mut pool.kind_recipes)?;
    let original = pool.type_recipes.clone();
    let mut type_memo = vec![None; original.len()];
    let mut kind_memo = vec![None; original_kinds.len()];
    for index in 0..original.len() {
        portable_type_recipe_key(
            &original,
            &original_kinds,
            PortableTypeRecipeId(u32::try_from(index).map_err(|_| SemanticProjectionError {
                family: "type_recipes",
                reason: "portable type recipe count exceeds u32".into(),
            })?),
            &mut type_memo,
            &mut std::collections::BTreeSet::new(),
            &mut kind_memo,
            &mut std::collections::BTreeSet::new(),
            0,
        )?;
    }
    let keys = type_memo
        .into_iter()
        .map(|key| {
            key.ok_or_else(|| SemanticProjectionError {
                family: "type_recipes",
                reason: "portable type recipe key was not computed".into(),
            })
        })
        .collect::<ProjectionResult<Vec<_>>>()?;

    let mut representative_by_key = std::collections::BTreeMap::<Vec<u8>, usize>::new();
    for (index, key) in keys.iter().enumerate() {
        representative_by_key.entry(key.clone()).or_insert(index);
    }
    let mut remap = vec![PortableTypeRecipeId(0); original.len()];
    let mut key_to_id = std::collections::BTreeMap::<Vec<u8>, PortableTypeRecipeId>::new();
    for (index, key) in representative_by_key.keys().enumerate() {
        let id = PortableTypeRecipeId(u32::try_from(index).map_err(|_| SemanticProjectionError {
            family: "type_recipes",
            reason: "canonical portable type recipe count exceeds u32".into(),
        })?);
        key_to_id.insert(key.clone(), id);
    }
    for (index, key) in keys.iter().enumerate() {
        remap[index] = *key_to_id.get(key).ok_or_else(|| SemanticProjectionError {
            family: "type_recipes",
            reason: "canonical portable type recipe key has no assigned ID".into(),
        })?;
    }
    // Rebuild canonical rows now that every old coordinate has a remap.
    let mut canonical_recipes = Vec::with_capacity(representative_by_key.len());
    for representative in representative_by_key.values() {
        let mut recipe = original[*representative].clone();
        rewrite_type_recipe_refs(&mut recipe, &keys, &remap, &kind_remap)?;
        canonical_recipes.push(recipe);
    }
    pool.type_recipes = canonical_recipes;

    for construction in &mut pool.data_constructions {
        remap_runtime_type_recipe(&mut construction.type_recipe, &remap)?;
    }
    for product in &mut pool.anonymous_products {
        remap_runtime_type_recipe(&mut product.type_recipe, &remap)?;
    }
    for pack in &mut pool.checked_existential_packs {
        remap_runtime_type_recipe(&mut pack.target, &remap)?;
    }
    for test in &mut pool.type_tests {
        remap_runtime_type_recipe(&mut test.target, &remap)?;
    }
    for carrier in &mut pool.runtime_test_carriers {
        remap_runtime_type_recipe(&mut carrier.bound, &remap)?;
        if let Some(result_carrier) = &mut carrier.result_carrier {
            remap_runtime_type_recipe(result_carrier, &remap)?;
        }
    }
    for recipe in &mut pool.exact_value_types {
        remap_runtime_type_recipe(recipe, &remap)?;
    }
    for spec in &mut pool.proxy_creation_specs {
        if let Some(transform) = &mut spec.transform {
            remap_runtime_type_recipe(transform, &remap)?;
        }
    }
    for spec in &mut pool.family_restriction_specs {
        if let Some(scope_type) = &mut spec.scope_type {
            remap_runtime_type_recipe(scope_type, &remap)?;
        }
        remap_runtime_type_recipe(&mut spec.result_type, &remap)?;
    }
    for spec in &mut pool.type_test_surfaces {
        spec.for_each_runtime_type_recipe_mut(&mut |recipe| remap_runtime_type_recipe(recipe, &remap))?;
    }
    for construction in &mut pool.variant_constructions {
        remap_runtime_type_recipe(&mut construction.type_recipe, &remap)?;
    }
    for environment in &mut pool.call_environments {
        for binding in &mut environment.bindings {
            remap_type_binding(binding, &remap)?;
        }
        for slot in &mut environment.conformance_slots {
            remap_conformance_slot(slot, &remap)?;
        }
    }
    for invocation in &mut pool.trait_invocations {
        remap_trait_selection_target(&mut invocation.selection, &remap)?;
        for target in &mut invocation.requirement_targets {
            remap_trait_selection_target(&mut target.target, &remap)?;
        }
        for antecedent in &mut invocation.antecedent_slots {
            remap_trait_selection_target(&mut antecedent.target, &remap)?;
        }
        for binding in &mut invocation.type_bindings {
            remap_type_binding(binding, &remap)?;
        }
    }
    for pack in &mut pool.existential_packs {
        for alt in &mut pack.alternatives {
            for view in &mut alt.evidence.views {
                for slot in &mut view.slots {
                    remap_conformance_slot(&mut slot.recipe, &remap)?;
                }
            }
        }
    }
    Ok(remap)
}

fn canonicalize_attribute_type_recipes(section: &mut PortableExecutableAttributeSectionV1) -> ProjectionResult<()> {
    // Attribute roots live outside the shared pool, but use the same recipe IDs.
    let remap = canonicalize_type_recipe_ids(&mut section.semantic_pool)?;
    let optional = |recipe: &mut Option<PortableRuntimeTypeRecipeV1>| {
        if let Some(recipe) = recipe {
            remap_runtime_type_recipe(recipe, &remap)?;
        }
        Ok(())
    };
    for entry in &mut section.method_chains {
        let chain = &mut entry.chain;
        optional(&mut chain.rest_arm_pack)?;
        for mediator in &mut chain.mediators {
            remap_attribute_descriptor(&mut mediator.value, &remap)?;
            remap_attribute_evidence(&mut mediator.evidence, &remap)?;
            remap_conformance_slot(&mut mediator.witness.recipe, &remap)?;
        }
        if let PortableAttributeChainBodySpecV1::Provided { body, evidence, witness, .. } = &mut chain.body {
            remap_attribute_descriptor(body, &remap)?;
            remap_attribute_evidence(evidence, &remap)?;
            remap_conformance_slot(&mut witness.recipe, &remap)?;
        }
    }
    for spec in section.representations.iter_mut().flat_map(|module| &mut module.specs) {
        remap_runtime_type_recipe(&mut spec.physical_type, &remap)?;
        remap_attribute_descriptor(&mut spec.representation, &remap)?;
        remap_attribute_evidence(&mut spec.evidence, &remap)?;
        for witness in [&mut spec.initialize_witness, &mut spec.read_witness, &mut spec.write_witness] {
            remap_conformance_slot(&mut witness.recipe, &remap)?;
        }
    }
    for spec in section.registrations.iter_mut().flat_map(|module| &mut module.specs) {
        remap_attribute_descriptor(&mut spec.key, &remap)?;
        remap_attribute_descriptor(&mut spec.metadata, &remap)?;
        remap_attribute_evidence(&mut spec.evidence, &remap)?;
    }
    for spec in section.reflections.iter_mut().flat_map(|module| &mut module.declarations) {
        for member in &mut spec.storage_members {
            optional(&mut member.logical_type)?;
        }
        for component in spec
            .components
            .iter_mut()
            .chain(spec.variants.iter_mut().flat_map(|variant| &mut variant.components))
        {
            optional(&mut component.logical_type)?;
        }
    }
    Ok(())
}

fn remap_attribute_evidence(evidence: &mut PortableExecutableCallEvidenceV1, remap: &[PortableTypeRecipeId]) -> ProjectionResult<()> {
    for binding in &mut evidence.type_bindings {
        remap_runtime_type_recipe(&mut binding.recipe, remap)?;
    }
    for binding in &mut evidence.conformance_slots {
        for argument in &mut binding.trait_args {
            remap_runtime_type_recipe(argument, remap)?;
        }
        remap_conformance_slot(&mut binding.slot_recipe, remap)?;
    }
    Ok(())
}

fn remap_attribute_descriptor(descriptor: &mut PortableStaticDescriptorV1, remap: &[PortableTypeRecipeId]) -> ProjectionResult<()> {
    use PortableStaticDescriptorV1 as D;
    match descriptor {
        D::Materialized { .. } => {}
        D::Sequence { elements, .. } | D::Tuple { elements } | D::Variant { payload: elements, .. } => {
            for element in elements {
                remap_attribute_descriptor(element, remap)?;
            }
        }
        D::Record { entries } => {
            for entry in entries {
                remap_attribute_descriptor(&mut entry.value, remap)?;
            }
        }
        D::Pack { positionals, labeled } => {
            for value in positionals.iter_mut().chain(labeled.iter_mut().map(|entry| &mut entry.value)) {
                remap_attribute_descriptor(value, remap)?;
            }
        }
        D::Data { construction, components } => {
            remap_runtime_type_recipe(&mut construction.type_recipe, remap)?;
            for component in components {
                remap_attribute_descriptor(component, remap)?;
            }
        }
        D::LayoutSlot { dynamic_type, .. } => {
            if let Some(recipe) = dynamic_type {
                remap_runtime_type_recipe(recipe, remap)?;
            }
        }
        D::TypeValue { recipe, .. } => {
            remap_runtime_type_recipe(recipe, remap)?;
        }
    }
    Ok(())
}

fn canonicalize_kind_recipe_ids(recipes: &mut Vec<PortableKindRecipeV1>) -> ProjectionResult<Vec<PortableKindRecipeId>> {
    let mut memo = vec![None; recipes.len()];
    for index in 0..recipes.len() {
        portable_kind_recipe_key(
            recipes,
            PortableKindRecipeId(u32::try_from(index).map_err(|_| SemanticProjectionError {
                family: "kind_recipes",
                reason: "portable kind recipe count exceeds u32".into(),
            })?),
            &mut memo,
            &mut std::collections::BTreeSet::new(),
            0,
        )?;
    }
    let keys = memo
        .into_iter()
        .map(|key| {
            key.ok_or_else(|| SemanticProjectionError {
                family: "kind_recipes",
                reason: "portable kind recipe key was not computed".into(),
            })
        })
        .collect::<ProjectionResult<Vec<_>>>()?;
    let mut representative_by_key = std::collections::BTreeMap::<Vec<u8>, usize>::new();
    for (index, key) in keys.iter().enumerate() {
        representative_by_key.entry(key.clone()).or_insert(index);
    }
    let mut key_to_id = std::collections::BTreeMap::<Vec<u8>, PortableKindRecipeId>::new();
    for (index, key) in representative_by_key.keys().enumerate() {
        key_to_id.insert(
            key.clone(),
            PortableKindRecipeId(u32::try_from(index).map_err(|_| SemanticProjectionError {
                family: "kind_recipes",
                reason: "canonical portable kind recipe count exceeds u32".into(),
            })?),
        );
    }
    let remap = keys
        .iter()
        .map(|key| {
            key_to_id.get(key).copied().ok_or_else(|| SemanticProjectionError {
                family: "kind_recipes",
                reason: "canonical portable kind recipe key has no assigned ID".into(),
            })
        })
        .collect::<ProjectionResult<Vec<_>>>()?;
    let mut canonical = Vec::with_capacity(representative_by_key.len());
    for representative in representative_by_key.values() {
        let mut recipe = recipes[*representative].clone();
        rewrite_kind_recipe_refs(&mut recipe, &remap)?;
        canonical.push(recipe);
    }
    *recipes = canonical;
    Ok(remap)
}

impl SemanticPoolProjector<'_> {
    fn enum_spec(&self, spec: &crate::modules::semantic_lowering::EnumLoweringSpec) -> ProjectionResult<PortableEnumSpecV1> {
        let mut variants = Vec::with_capacity(spec.variants.len());
        for variant in spec.variants.iter() {
            let shape = match variant.shape {
                telos_semantic::enum_semantics::VariantShape::Singleton => PortableVariantShapeV1::Singleton,
                telos_semantic::enum_semantics::VariantShape::Constructor => PortableVariantShapeV1::Positional {
                    arity: u32::try_from(variant.payload_fields.len()).map_err(|_| SemanticProjectionError {
                        family: "enum_specs",
                        reason: "variant payload count exceeds u32".into(),
                    })?,
                },
            };
            let fields = variant
                .payload_fields
                .iter()
                .map(|field| PortableVariantFieldV1 {
                    index: field.id.index,
                    local_name: field.local_name.to_string(),
                    slot: field.slot,
                })
                .collect();
            variants.push(PortableVariantSpecV1 {
                variant: to_stable_variant(&variant.id),
                shape,
                fields,
                layout: variant.layout.as_ref().map(portable_layout),
            });
        }
        Ok(PortableEnumSpecV1 {
            owner: to_stable_declaration(&spec.owner),
            representation: match spec.representation {
                crate::adt::RuntimeAdtRepresentation::NativeOption => PortableAdtRepresentationV1::OptionImmediate,
                crate::adt::RuntimeAdtRepresentation::General => PortableAdtRepresentationV1::TaggedHeap,
                crate::adt::RuntimeAdtRepresentation::NativeBool => PortableAdtRepresentationV1::BoolImmediate,
            },
            variants,
        })
    }

    fn data_spec(&self, spec: &crate::modules::semantic_lowering::DataDeclarationLoweringSpec) -> ProjectionResult<PortableDataSpecV1> {
        Ok(PortableDataSpecV1 {
            owner: to_stable_declaration(&spec.owner),
            layout: spec.layout.as_ref().map(portable_layout),
            components: spec
                .components
                .iter()
                .map(|component| PortableDataComponentV1 {
                    index: component.id.index,
                    local_name: component.local_name.to_string(),
                    logical_index: component.logical_index,
                })
                .collect(),
        })
    }

    pub(crate) fn ensure_data_construction(&mut self, spec: &Arc<DataConstructionLoweringSpec>) -> ProjectionResult<u32> {
        let index = if let Some(index) = self.construction_specs.iter().position(|existing| existing.as_ref() == spec.as_ref()) {
            index
        } else {
            self.construction_specs.push(spec.clone());
            self.construction_specs.len() - 1
        };
        while self.output.data_constructions.len() <= index {
            let row_index = self.output.data_constructions.len();
            let row_spec = self.construction_specs[row_index].clone();
            let row = self.data_construction(&row_spec)?;
            self.output.data_constructions.push(row);
        }
        u32::try_from(index).map_err(|_| SemanticProjectionError {
            family: "data_constructions",
            reason: "data construction index exceeds u32".into(),
        })
    }

    pub(crate) fn data_construction(&mut self, spec: &DataConstructionLoweringSpec) -> ProjectionResult<PortableDataConstructionV1> {
        let exact_type = spec.exact_type.as_ref().ok_or_else(|| SemanticProjectionError {
            family: "data_constructions",
            reason: "portable projection requires source exact-type metadata".into(),
        })?;
        if exact_type.runtime_roots.is_empty() {
            return fail("data_constructions", "exact type metadata has no runtime root");
        }
        // Source execution keeps a per-construction exact metadata bundle for
        // descriptor binding, but the portable executable must reference the
        // program's persisted P7 metadata authority. The lowering type recipe
        // is remapped to that program pool during compilation/materialization.
        let type_recipe = self.runtime_type_recipe(spec.type_recipe)?;
        Ok(PortableDataConstructionV1 {
            constructor: to_stable_declaration(&spec.constructor.owner),
            exact_type_digest: exact_metadata_digest(exact_type)?,
            type_recipe,
            layout: portable_layout(&spec.layout),
            argument_to_component: spec.argument_to_component.to_vec(),
            component_to_logical: spec.component_to_logical.to_vec(),
        })
    }

    fn family_variant_construction(&mut self, spec: &crate::modules::semantic_lowering::VariantConstructionLoweringSpec) -> ProjectionResult<u32> {
        let type_recipe = self.runtime_type_recipe(spec.type_recipe)?;
        let row = PortableVariantConstructionV1 {
            variant: to_stable_variant(&spec.variant),
            arity: spec.arity,
            type_recipe,
        };
        let index = self
            .output
            .variant_constructions
            .iter()
            .position(|existing| existing == &row)
            .unwrap_or_else(|| {
                self.output.variant_constructions.push(row);
                self.output.variant_constructions.len() - 1
            });
        u32::try_from(index).map_err(|_| SemanticProjectionError {
            family: "variant_constructions",
            reason: "variant construction index exceeds u32".into(),
        })
    }

    fn family_target(&mut self, target: &ExecutableFamilyTarget) -> ProjectionResult<PortableFamilyTargetV1> {
        Ok(match target {
            ExecutableFamilyTarget::Singleton {
                variant,
                construction: Some(spec),
            } => PortableFamilyTargetV1::SpecializedSingleton {
                variant: to_stable_variant(variant),
                construction: self.family_variant_construction(spec)?,
            },
            ExecutableFamilyTarget::Singleton { variant, construction: None } => PortableFamilyTargetV1::Singleton {
                variant: to_stable_variant(variant),
            },
            ExecutableFamilyTarget::Behavioral { target } => PortableFamilyTargetV1::Behavioral {
                target: self.invocation_target(target)?,
            },
            ExecutableFamilyTarget::VariantConstructor {
                variant,
                construction: Some(spec),
            } => PortableFamilyTargetV1::SpecializedVariantConstructor {
                variant: to_stable_variant(variant),
                construction: self.family_variant_construction(spec)?,
            },
            ExecutableFamilyTarget::VariantConstructor { variant, construction: None } => PortableFamilyTargetV1::VariantConstructor {
                variant: to_stable_variant(variant),
            },
            ExecutableFamilyTarget::DataConstructor { constructor, construction } => PortableFamilyTargetV1::DataConstructor {
                constructor: to_stable_declaration(&constructor.owner),
                construction: self.ensure_data_construction(construction)?,
            },
            ExecutableFamilyTarget::DataComponent { component, .. } => PortableFamilyTargetV1::DataComponent {
                component: PortableDataComponentRefV1 {
                    owner: to_stable_declaration(&component.owner),
                    index: component.index,
                },
            },
        })
    }

    fn invocation_target(&mut self, target: &ExecutableInvocationTarget) -> ProjectionResult<PortableInvocationTargetV1> {
        Ok(match target {
            ExecutableInvocationTarget::Behavioral {
                lookup_owner,
                callable,
                operation,
                rest_mode,
            } => PortableInvocationTargetV1::Behavioral {
                lookup_owner: to_stable_declaration(lookup_owner),
                callable: to_stable_callable(callable),
                operation: portable_operation(operation),
                rest_mode: portable_rest_mode(*rest_mode),
            },
            ExecutableInvocationTarget::VariantConstructor { variant } => PortableInvocationTargetV1::VariantConstructor {
                variant: to_stable_variant(variant),
            },
            ExecutableInvocationTarget::DataConstructor { constructor, construction } => PortableInvocationTargetV1::DataConstructor {
                constructor: to_stable_declaration(&constructor.owner),
                construction: self.ensure_data_construction(construction)?,
            },
            ExecutableInvocationTarget::DataComponent { component, .. } => PortableInvocationTargetV1::DataComponent {
                component: PortableDataComponentRefV1 {
                    owner: to_stable_declaration(&component.owner),
                    index: component.index,
                },
            },
            ExecutableInvocationTarget::Intrinsic { callable, intrinsic } => PortableInvocationTargetV1::Intrinsic {
                callable: to_stable_callable(callable),
                intrinsic: *intrinsic as u8,
            },
        })
    }

    pub(crate) fn ensure_call_environment(&mut self, recipe: &Arc<RuntimeCallEnvironmentRecipe>) -> ProjectionResult<PortableCallEnvironmentId> {
        let candidate = self.call_environment(recipe)?;
        if let Some(index) = self.output.call_environments.iter().position(|existing| existing == &candidate) {
            return Ok(PortableCallEnvironmentId(u32::try_from(index).map_err(|_| SemanticProjectionError {
                family: "call_environment_recipes",
                reason: "call environment index exceeds u32".into(),
            })?));
        }
        let id = PortableCallEnvironmentId(u32::try_from(self.output.call_environments.len()).map_err(|_| SemanticProjectionError {
            family: "call_environment_recipes",
            reason: "call environment index exceeds u32".into(),
        })?);
        self.output.call_environments.push(candidate);
        Ok(id)
    }

    fn call_environment(&mut self, recipe: &RuntimeCallEnvironmentRecipe) -> ProjectionResult<PortableCallEnvironmentV1> {
        let mut source_bindings = recipe.bindings.iter().collect::<Vec<_>>();
        source_bindings.sort_by(|(left, _), (right, _)| left.cmp(right));
        let bindings = source_bindings
            .into_iter()
            .map(|(parameter, ty)| {
                Ok(PortableTypeBindingV1 {
                    parameter: portable_type_parameter(parameter),
                    recipe: self.runtime_type_recipe(*ty)?,
                })
            })
            .collect::<ProjectionResult<Vec<_>>>()?;
        let conformance_slots = recipe
            .conformance_slots
            .iter()
            .map(|slot| self.conformance_slot(slot))
            .collect::<ProjectionResult<Vec<_>>>()?;
        Ok(PortableCallEnvironmentV1 {
            callable: recipe.callable.clone(),
            bindings,
            conformance_slots,
        })
    }

    pub(crate) fn conformance_slot(&mut self, recipe: &RuntimeConformanceSlotRecipe) -> ProjectionResult<PortableConformanceSlotV1> {
        Ok(match recipe {
            RuntimeConformanceSlotRecipe::Selection {
                callable,
                selector,
                nested_slots,
            } => PortableConformanceSlotV1::Selection {
                callable: to_stable_callable(callable),
                selector: exact_selector_pattern(selector),
                nested: self.conformance_entries(nested_slots)?,
            },
            RuntimeConformanceSlotRecipe::Packed(spec) => {
                if !spec.trait_ref.arguments.is_empty() {
                    return fail("packed conformance", "cannot erase applied trait arguments from a packed requirement");
                }
                PortableConformanceSlotV1::Packed {
                    invocation: PortableExistentialRequirementInvocationV1 {
                        trait_ref: to_stable_declaration(&spec.trait_ref.declaration),
                        requirement: portable_trait_requirement(&spec.requirement),
                        view_hint: spec.view_hint,
                        slot: spec.slot,
                        erases_self_result: spec.erases_self_result,
                    },
                }
            }
            RuntimeConformanceSlotRecipe::Forwarded(slot) => PortableConformanceSlotV1::Forwarded { slot: *slot },
            RuntimeConformanceSlotRecipe::DerivedConditional {
                callable,
                selector,
                type_bindings,
                nested_slots,
            } => {
                let bindings = type_bindings
                    .iter()
                    .map(|(parameter, ty)| {
                        Ok(PortableTypeBindingV1 {
                            parameter: portable_type_parameter(parameter),
                            recipe: self.runtime_type_recipe(*ty)?,
                        })
                    })
                    .collect::<ProjectionResult<Vec<_>>>()?;
                PortableConformanceSlotV1::DerivedConditional {
                    callable: to_stable_callable(callable),
                    selector: exact_selector_pattern(selector),
                    bindings,
                    nested: self.conformance_entries(nested_slots)?,
                }
            }
        })
    }

    fn conformance_entries(&mut self, slots: &[(u16, RuntimeConformanceSlotRecipe)]) -> ProjectionResult<Vec<PortableConformanceSlotEntryV1>> {
        let mut entries = slots
            .iter()
            .map(|(slot, recipe)| {
                Ok(PortableConformanceSlotEntryV1 {
                    slot: *slot,
                    recipe: self.conformance_slot(recipe)?,
                })
            })
            .collect::<ProjectionResult<Vec<_>>>()?;
        entries.sort_by_key(|entry| entry.slot);
        Ok(entries)
    }

    fn trait_invocation(&mut self, spec: &crate::modules::semantic_lowering::TraitInvocationSpec) -> ProjectionResult<PortableTraitInvocationV1> {
        let selection = self.trait_selection_target(&spec.selection.selection)?;
        let mut requirement_targets = spec
            .selection
            .requirement_targets
            .iter()
            .map(|(requirement, target)| {
                Ok(PortableTraitRequirementTargetV1 {
                    requirement: portable_trait_requirement(requirement),
                    target: self.trait_selection_target(target)?,
                })
            })
            .collect::<ProjectionResult<Vec<_>>>()?;
        requirement_targets.sort_by(|left, right| trait_requirement_order(&left.requirement, &right.requirement));
        let antecedent_slots = spec
            .antecedent_slots
            .iter()
            .map(|(slot, target, selector)| {
                Ok(PortableTraitAntecedentSlotV1 {
                    slot: *slot,
                    target: self.trait_selection_target(target)?,
                    selector: selector.encode(),
                })
            })
            .collect::<ProjectionResult<Vec<_>>>()?;
        let type_bindings = spec
            .type_bindings
            .iter()
            .map(|(parameter, ty)| {
                Ok(PortableTypeBindingV1 {
                    parameter: portable_type_parameter(parameter),
                    recipe: self.runtime_type_recipe(*ty)?,
                })
            })
            .collect::<ProjectionResult<Vec<_>>>()?;
        Ok(PortableTraitInvocationV1 {
            source_impl: to_stable_impl(&spec.selection.source_impl),
            selection,
            selection_is_trait_default: matches!(
                spec.selection.selection,
                telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. }
            ),
            requirement: portable_trait_requirement(&spec.selection.requirement),
            requirement_slot: spec.requirement_slot,
            requirement_slots: spec
                .requirement_slots
                .iter()
                .map(|(requirement, slot)| PortableTraitRequirementSlotV1 {
                    requirement: portable_trait_requirement(requirement),
                    slot: *slot,
                })
                .collect(),
            requirement_targets,
            antecedent_slots,
            type_bindings,
            call_environment: spec
                .call_environment_recipe
                .as_ref()
                .map(|recipe| self.ensure_call_environment(recipe))
                .transpose()?,
        })
    }

    fn trait_selection_target(&mut self, target: &RequirementSelectionTemplate) -> ProjectionResult<PortableTraitSelectionTargetV1> {
        Ok(match target {
            RequirementSelectionTemplate::ConformanceCallable { callable }
            | RequirementSelectionTemplate::InherentCallable { callable, .. }
            | RequirementSelectionTemplate::TraitDefault { callable } => PortableTraitSelectionTargetV1::Callable {
                callable: to_stable_callable(callable),
            },
            RequirementSelectionTemplate::ConditionalInherent { candidate, .. } => PortableTraitSelectionTargetV1::Callable {
                callable: to_stable_callable(&candidate.callable),
            },
            RequirementSelectionTemplate::DataComponent { component, specialized_type } => PortableTraitSelectionTargetV1::DataComponent {
                component: PortableDataComponentRefV1 {
                    owner: to_stable_declaration(&component.owner),
                    index: component.index,
                },
                specialized_type: self.semantic_type_id(*specialized_type)?,
            },
        })
    }

    fn metadata_static_value_parameter(
        &self,
        pool: crate::typing::handle::MetadataPoolId,
        node: telos_type_meta::static_value::StaticValueNodeId,
    ) -> Option<telos_type_meta::generic::StableTypeParameterRef> {
        use telos_type_meta::static_value::StaticValueNode;
        use telos_type_meta::type_node::TypeNode;

        let loaded = self.vm.typing_registry.get_pool(pool)?;
        let value = &loaded.bundle.static_values.get(node.0 as usize)?.node;
        let ty = match value {
            StaticValueNode::StaticTerm(ty) | StaticValueNode::Type(ty) => *ty,
            _ => return None,
        };
        match &loaded.bundle.types.get(ty.0 as usize)?.form {
            TypeNode::Parameter(parameter) => Some(parameter.clone()),
            _ => None,
        }
    }

    fn static_value_digest(
        &self,
        pool: crate::typing::handle::MetadataPoolId,
        node: telos_type_meta::static_value::StaticValueNodeId,
    ) -> ProjectionResult<[u8; 32]> {
        let entry = self
            .vm
            .typing_registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.static_values.get(node.0 as usize))
            .ok_or_else(|| SemanticProjectionError {
                family: "type_recipes",
                reason: format!("static value reference pool={} node={} is unresolved", pool.0, node.0),
            })?;
        Ok(stable_value_digest(entry.structural_fingerprint))
    }

    pub(crate) fn runtime_type_recipe(&mut self, recipe: RuntimeTypeRecipe) -> ProjectionResult<PortableRuntimeTypeRecipeV1> {
        Ok(match recipe {
            RuntimeTypeRecipe::Closed(ty) => PortableRuntimeTypeRecipeV1::Closed {
                ty: self.type_recipe(ty, 0, false)?,
            },
            RuntimeTypeRecipe::Template(ty) => PortableRuntimeTypeRecipeV1::Template {
                ty: self.type_recipe(ty, 0, true)?,
            },
        })
    }

    /// Exact semantic roots have already been registered in metadata.
    /// Preserve the full canonical form (including stable owner binders)
    /// and the independent runtime substitution mode.
    fn canonical_runtime_type_recipe(&mut self, recipe: RuntimeTypeRecipe) -> ProjectionResult<PortableRuntimeTypeRecipeV1> {
        let (ty, template) = match recipe {
            RuntimeTypeRecipe::Closed(ty) => (ty, false),
            RuntimeTypeRecipe::Template(ty) => (ty, true),
        };
        let RuntimeTypeRef::Base { pool, node } = ty else {
            return fail("send_sites", "checked Tuple result recipe lacks canonical metadata root");
        };
        let entry = self
            .vm
            .typing_registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
            .ok_or_else(|| SemanticProjectionError {
                family: "send_sites",
                reason: "checked Tuple result metadata root is absent".into(),
            })?;
        let ty = self.intern_type_recipe(PortableTypeRecipeV1::Canonical {
            digest: stable_type_digest(entry.structural_fingerprint),
        })?;
        Ok(if template {
            PortableRuntimeTypeRecipeV1::Template { ty }
        } else {
            PortableRuntimeTypeRecipeV1::Closed { ty }
        })
    }

    pub(crate) fn semantic_type_id(&mut self, ty: telos_semantic::types::id::TypeId) -> ProjectionResult<PortableTypeRecipeId> {
        let mut exporter = telos_semantic::metadata::export::MetadataExporter::new(
            &self.snapshot.store,
            None,
            None,
            None,
            telos_type_meta::header::MetadataProfile::RuntimePublic,
        );
        let fingerprint = exporter.type_fingerprint(ty).map_err(|error| SemanticProjectionError {
            family: "trait_invocations",
            reason: format!("canonical semantic type identity is unavailable: {error}"),
        })?;
        self.intern_type_recipe(PortableTypeRecipeV1::Canonical {
            digest: stable_type_digest(fingerprint),
        })
    }

    fn type_recipe(&mut self, ty: RuntimeTypeRef, depth: usize, preserve_parameter_identity: bool) -> ProjectionResult<PortableTypeRecipeId> {
        if depth > 128 {
            return fail("type_recipes", "runtime type recipe exceeds maximum structural depth");
        }
        if !self.active_types.insert(ty) {
            return fail("type_recipes", "runtime type recipe contains a cycle");
        }
        let result = match ty {
            RuntimeTypeRef::Base { pool, node } => {
                let entry = self
                    .vm
                    .typing_registry
                    .get_pool(pool)
                    .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                    .ok_or_else(|| SemanticProjectionError {
                        family: "type_recipes",
                        reason: format!("canonical runtime type reference pool={} node={} is unresolved", pool.0, node.0),
                    })?;
                let recipe = match &entry.form {
                    telos_type_meta::type_node::TypeNode::Parameter(parameter) => PortableTypeRecipeV1::Parameter {
                        parameter: portable_type_parameter(parameter),
                    },
                    telos_type_meta::type_node::TypeNode::Applied { origin, arguments } if preserve_parameter_identity => {
                        let origin = self.type_recipe(RuntimeTypeRef::Base { pool, node: *origin }, depth + 1, true)?;
                        let arguments = arguments
                            .iter()
                            .map(|argument| {
                                Ok(match argument {
                                    telos_type_meta::type_node::StaticArgumentRef::Term(node) => PortableStaticTypeArgumentV1::Term {
                                        ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: *node }, depth + 1, true)?,
                                    },
                                    telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) => {
                                        if row.remainder.is_some() {
                                            return fail(
                                                "type_recipes",
                                                "generic runtime template contains an anonymous record-row remainder that the executable recipe cannot represent",
                                            );
                                        }
                                        PortableStaticTypeArgumentV1::RecordRow {
                                            fields: row
                                                .fields
                                                .iter()
                                                .map(|field| {
                                                    Ok(PortableRecordTypeFieldV1 {
                                                        key: portable_field_key_ref(&field.key),
                                                        ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1, true)?,
                                                    })
                                                })
                                                .collect::<ProjectionResult<Vec<_>>>()?,
                                            tail: row.tail.as_ref().map(portable_type_parameter),
                                        }
                                    }
                                    telos_type_meta::type_node::StaticArgumentRef::GeneralRecordRow(_) => {
                                        return fail(
                                            "type_recipes",
                                            "generic runtime template contains an in-process generalized record row",
                                        );
                                    }
                                    telos_type_meta::type_node::StaticArgumentRef::DynamicType => PortableStaticTypeArgumentV1::DynamicType,
                                    telos_type_meta::type_node::StaticArgumentRef::Value(value) => {
                                        if let Some(parameter) = self.metadata_static_value_parameter(pool, *value) {
                                            PortableStaticTypeArgumentV1::ValueParameter {
                                                parameter: portable_type_parameter(&parameter),
                                            }
                                        } else {
                                            PortableStaticTypeArgumentV1::Value { digest: self.static_value_digest(pool, *value)? }
                                        }
                                    }
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?;
                        PortableTypeRecipeV1::AppliedStatic { origin, arguments }
                    }
                    telos_type_meta::type_node::TypeNode::Union(members) if preserve_parameter_identity => PortableTypeRecipeV1::Union {
                        members: members
                            .iter()
                            .map(|member| self.type_recipe(RuntimeTypeRef::Base { pool, node: *member }, depth + 1, true))
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    telos_type_meta::type_node::TypeNode::Tuple(elements) if preserve_parameter_identity => PortableTypeRecipeV1::TupleLabeled {
                        elements: elements
                            .iter()
                            .map(|element| {
                                Ok(PortableTupleTypeElementV1 {
                                    label: element.label.as_ref().map(ToString::to_string),
                                    ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: element.ty }, depth + 1, true)?,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    telos_type_meta::type_node::TypeNode::OpenTuple(tuple) if preserve_parameter_identity => {
                        use telos_type_meta::type_node::AnonymousTupleRemainderRef as R;
                        let elements = tuple
                            .elements
                            .iter()
                            .map(|element| {
                                Ok(PortableTupleTypeElementV1 {
                                    label: element.label.as_ref().map(ToString::to_string),
                                    ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: element.ty }, depth + 1, true)?,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?;
                        let mut tail = |remainder| -> ProjectionResult<PortableTupleRemainderV1> {
                            Ok(match remainder {
                                R::None => PortableTupleRemainderV1::Closed,
                                R::Unconstrained => PortableTupleRemainderV1::Unconstrained,
                                R::Typed(node) => PortableTupleRemainderV1::Typed {
                                    ty: self.type_recipe(RuntimeTypeRef::Base { pool, node }, depth + 1, true)?,
                                },
                            })
                        };
                        PortableTypeRecipeV1::OpenTuple {
                            elements,
                            positional_remainder: tail(tuple.positional_remainder)?,
                            labeled_remainder: tail(tuple.labeled_remainder)?,
                        }
                    }
                    telos_type_meta::type_node::TypeNode::Record(fields) if preserve_parameter_identity => PortableTypeRecipeV1::RecordKeys {
                        fields: fields
                            .iter()
                            .map(|field| {
                                Ok(PortableRecordTypeFieldV1 {
                                    key: portable_field_key_ref(&field.key),
                                    ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1, true)?,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    telos_type_meta::type_node::TypeNode::Callable(callable)
                        if preserve_parameter_identity && callable.parameters.iter().any(|parameter| parameter.rest_value.is_some()) =>
                    {
                        PortableTypeRecipeV1::CallableContract {
                            parameters: callable
                                .parameters
                                .iter()
                                .map(|parameter| {
                                    Ok(PortableContractCallableTypeParameterV1 {
                                        label: parameter.label.as_ref().map(ToString::to_string),
                                        ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: parameter.ty }, depth + 1, true)?,
                                        rest_mode: portable_exact_callable_rest_mode(parameter.exact_rest_mode())?,
                                        rest_value: parameter.rest_value.map(portable_rest_value_kind),
                                    })
                                })
                                .collect::<ProjectionResult<Vec<_>>>()?,
                            return_type: self.type_recipe(
                                RuntimeTypeRef::Base {
                                    pool,
                                    node: callable.return_type,
                                },
                                depth + 1,
                                true,
                            )?,
                        }
                    }
                    telos_type_meta::type_node::TypeNode::Callable(callable)
                        if preserve_parameter_identity && callable.parameters.iter().any(|parameter| parameter.rest) =>
                    {
                        PortableTypeRecipeV1::CallableExact {
                            parameters: callable
                                .parameters
                                .iter()
                                .map(|parameter| {
                                    Ok(PortableExactCallableTypeParameterV1 {
                                        label: parameter.label.as_ref().map(ToString::to_string),
                                        ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: parameter.ty }, depth + 1, true)?,
                                        rest_mode: portable_exact_callable_rest_mode(parameter.exact_rest_mode())?,
                                    })
                                })
                                .collect::<ProjectionResult<Vec<_>>>()?,
                            return_type: self.type_recipe(
                                RuntimeTypeRef::Base {
                                    pool,
                                    node: callable.return_type,
                                },
                                depth + 1,
                                true,
                            )?,
                        }
                    }
                    telos_type_meta::type_node::TypeNode::Callable(callable) if preserve_parameter_identity => PortableTypeRecipeV1::Callable {
                        parameters: callable
                            .parameters
                            .iter()
                            .map(|parameter| {
                                Ok(PortableCallableTypeParameterV1 {
                                    label: parameter.label.as_ref().map(ToString::to_string),
                                    ty: self.type_recipe(RuntimeTypeRef::Base { pool, node: parameter.ty }, depth + 1, true)?,
                                    rest: parameter.rest,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?,
                        return_type: self.type_recipe(
                            RuntimeTypeRef::Base {
                                pool,
                                node: callable.return_type,
                            },
                            depth + 1,
                            true,
                        )?,
                    },
                    _ => PortableTypeRecipeV1::Canonical {
                        digest: stable_type_digest(entry.structural_fingerprint),
                    },
                };
                self.intern_type_recipe(recipe)
            }
            RuntimeTypeRef::Overlay(id) => {
                let node = self
                    .vm
                    .runtime_typing_context
                    .overlay
                    .type_node(id)
                    .cloned()
                    .ok_or_else(|| SemanticProjectionError {
                        family: "type_recipes",
                        reason: format!("runtime overlay type {} is unresolved", id.0),
                    })?;
                let recipe = match node {
                    crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class } => PortableTypeRecipeV1::Nominal {
                        class: stable_class(self.vm, class)?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                        let mut portable_args = Vec::with_capacity(arguments.len());
                        let mut all_terms = true;
                        for argument in arguments.iter() {
                            match argument {
                                crate::typing::overlay::RuntimeStaticArgument::Term(ty) => {
                                    portable_args.push(PortableStaticTypeArgumentV1::Term {
                                        ty: self.type_recipe(*ty, depth + 1, preserve_parameter_identity)?,
                                    });
                                }
                                crate::typing::overlay::RuntimeStaticArgument::RecordRow(row) => {
                                    all_terms = false;
                                    let fields = row
                                        .fields
                                        .iter()
                                        .map(|field| {
                                            Ok(PortableRecordTypeFieldV1 {
                                                key: portable_field_key(&field.key),
                                                ty: self.type_recipe(field.ty, depth + 1, preserve_parameter_identity)?,
                                            })
                                        })
                                        .collect::<ProjectionResult<Vec<_>>>()?;
                                    portable_args.push(PortableStaticTypeArgumentV1::RecordRow {
                                        fields,
                                        tail: row.tail.as_ref().map(portable_type_parameter),
                                    });
                                }
                                crate::typing::overlay::RuntimeStaticArgument::DynamicType => {
                                    all_terms = false;
                                    portable_args.push(PortableStaticTypeArgumentV1::DynamicType);
                                }
                                crate::typing::overlay::RuntimeStaticArgument::ValueParameter(parameter) => {
                                    all_terms = false;
                                    portable_args.push(PortableStaticTypeArgumentV1::ValueParameter {
                                        parameter: portable_type_parameter(parameter),
                                    });
                                }
                                crate::typing::overlay::RuntimeStaticArgument::Value { pool, node } => {
                                    all_terms = false;
                                    portable_args.push(if let Some(parameter) = self.metadata_static_value_parameter(*pool, *node) {
                                        PortableStaticTypeArgumentV1::ValueParameter {
                                            parameter: portable_type_parameter(&parameter),
                                        }
                                    } else {
                                        PortableStaticTypeArgumentV1::Value {
                                            digest: self.static_value_digest(*pool, *node)?,
                                        }
                                    });
                                }
                            }
                        }
                        let origin = self.type_recipe(origin, depth + 1, preserve_parameter_identity)?;
                        if all_terms {
                            PortableTypeRecipeV1::Applied {
                                origin,
                                arguments: portable_args
                                    .into_iter()
                                    .map(|argument| match argument {
                                        PortableStaticTypeArgumentV1::Term { ty } => ty,
                                        _ => unreachable!("all_terms excludes heterogeneous type arguments"),
                                    })
                                    .collect(),
                            }
                        } else {
                            PortableTypeRecipeV1::AppliedStatic {
                                origin,
                                arguments: portable_args,
                            }
                        }
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::Union(members) => PortableTypeRecipeV1::Union {
                        members: members
                            .iter()
                            .map(|member| self.type_recipe(*member, depth + 1, preserve_parameter_identity))
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::Intersection(_) => {
                        return fail(
                            "type_recipes",
                            "runtime intersection types require a versioned executable type-recipe representation",
                        );
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::TypePack(elements) => PortableTypeRecipeV1::TypePack {
                        elements: elements
                            .iter()
                            .map(|element| self.type_recipe(*element, depth + 1, preserve_parameter_identity))
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::LabeledTypePack(elements) => PortableTypeRecipeV1::LabeledTypePack {
                        labels: elements.iter().map(|element| element.label.to_string()).collect(),
                        elements: elements
                            .iter()
                            .map(|element| self.type_recipe(element.element, depth + 1, preserve_parameter_identity))
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled } => PortableTypeRecipeV1::CompleteTypePack {
                        positionals: self.type_recipe(positionals, depth + 1, preserve_parameter_identity)?,
                        labeled: self.type_recipe(labeled, depth + 1, preserve_parameter_identity)?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements) => {
                        let mut positionals = Vec::new();
                        let mut labels = Vec::new();
                        let mut labeled = Vec::new();
                        for element in elements.iter() {
                            let ty = self.type_recipe(element.ty, depth + 1, preserve_parameter_identity)?;
                            match &element.label {
                                Some(label) => {
                                    labels.push(label.to_string());
                                    labeled.push(ty);
                                }
                                None => positionals.push(ty),
                            }
                        }
                        PortableTypeRecipeV1::Pack { positionals, labels, labeled }
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::OpenPack { .. } => {
                        return fail("type_recipes", "open runtime argument packs are not portable");
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::OpenTuple {
                        elements,
                        positional_remainder,
                        labeled_remainder,
                    } => {
                        use crate::typing::overlay::RuntimePackRemainder as R;
                        let elements = elements
                            .iter()
                            .map(|element| {
                                Ok(PortableTupleTypeElementV1 {
                                    label: element.label.as_ref().map(ToString::to_string),
                                    ty: self.type_recipe(element.ty, depth + 1, preserve_parameter_identity)?,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?;
                        let mut tail = |remainder| -> ProjectionResult<PortableTupleRemainderV1> {
                            Ok(match remainder {
                                R::None => PortableTupleRemainderV1::Closed,
                                R::Unconstrained => PortableTupleRemainderV1::Unconstrained,
                                R::Typed(ty) => PortableTupleRemainderV1::Typed {
                                    ty: self.type_recipe(ty, depth + 1, preserve_parameter_identity)?,
                                },
                            })
                        };
                        PortableTypeRecipeV1::OpenTuple {
                            elements,
                            positional_remainder: tail(positional_remainder)?,
                            labeled_remainder: tail(labeled_remainder)?,
                        }
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::AnonymousRecord { .. } => {
                        return fail("type_recipes", "open runtime records are not portable");
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements) => PortableTypeRecipeV1::TupleLabeled {
                        elements: elements
                            .iter()
                            .map(|element| {
                                Ok(PortableTupleTypeElementV1 {
                                    label: element.label.as_ref().map(ToString::to_string),
                                    ty: self.type_recipe(element.ty, depth + 1, preserve_parameter_identity)?,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::Record(fields) => PortableTypeRecipeV1::RecordKeys {
                        fields: fields
                            .iter()
                            .map(|field| {
                                Ok(PortableRecordTypeFieldV1 {
                                    key: portable_field_key(&field.key),
                                    ty: self.type_recipe(field.ty, depth + 1, preserve_parameter_identity)?,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::Callable { parameters, return_type }
                        if parameters.iter().any(|parameter| parameter.rest_value.is_some()) =>
                    {
                        PortableTypeRecipeV1::CallableContract {
                            parameters: parameters
                                .iter()
                                .map(|parameter| {
                                    Ok(PortableContractCallableTypeParameterV1 {
                                        label: parameter.label.as_ref().map(ToString::to_string),
                                        ty: self.type_recipe(parameter.ty, depth + 1, preserve_parameter_identity)?,
                                        rest_mode: portable_exact_callable_rest_mode(parameter.exact_rest_mode())?,
                                        rest_value: parameter.rest_value.map(portable_rest_value_kind),
                                    })
                                })
                                .collect::<ProjectionResult<Vec<_>>>()?,
                            return_type: self.type_recipe(return_type, depth + 1, preserve_parameter_identity)?,
                        }
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::Callable { parameters, return_type }
                        if parameters.iter().any(|parameter| parameter.rest) =>
                    {
                        PortableTypeRecipeV1::CallableExact {
                            parameters: parameters
                                .iter()
                                .map(|parameter| {
                                    Ok(PortableExactCallableTypeParameterV1 {
                                        label: parameter.label.as_ref().map(ToString::to_string),
                                        ty: self.type_recipe(parameter.ty, depth + 1, preserve_parameter_identity)?,
                                        rest_mode: portable_exact_callable_rest_mode(parameter.exact_rest_mode())?,
                                    })
                                })
                                .collect::<ProjectionResult<Vec<_>>>()?,
                            return_type: self.type_recipe(return_type, depth + 1, preserve_parameter_identity)?,
                        }
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::Callable { parameters, return_type } => PortableTypeRecipeV1::Callable {
                        parameters: parameters
                            .iter()
                            .map(|parameter| {
                                Ok(PortableCallableTypeParameterV1 {
                                    label: parameter.label.as_ref().map(ToString::to_string),
                                    ty: self.type_recipe(parameter.ty, depth + 1, preserve_parameter_identity)?,
                                    rest: parameter.rest,
                                })
                            })
                            .collect::<ProjectionResult<Vec<_>>>()?,
                        return_type: self.type_recipe(return_type, depth + 1, preserve_parameter_identity)?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::TypeLambda { parameters, body } => {
                        let mut portable_parameters = Vec::with_capacity(parameters.len());
                        for parameter in parameters.iter() {
                            portable_parameters.push(PortableTypeLambdaParameterV1 {
                                name: parameter.name.to_string(),
                                kind: self.kind_recipe(parameter.kind, depth + 1)?,
                            });
                        }
                        PortableTypeRecipeV1::TypeLambda {
                            parameters: portable_parameters,
                            body: self.type_recipe(body, depth + 1, preserve_parameter_identity)?,
                        }
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::Special(name) => PortableTypeRecipeV1::Special { name: name.to_string() },
                    crate::typing::overlay::RuntimeOverlayTypeNode::SelfType(class) => PortableTypeRecipeV1::SelfType {
                        class: class.map(|class| stable_class(self.vm, class)).transpose()?,
                    },
                    crate::typing::overlay::RuntimeOverlayTypeNode::ExactCase { .. } => {
                        return fail("type_recipes", "runtime exact-case evidence is not portable");
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(_) => {
                        return fail("type_recipes", "runtime call keys are not portable");
                    }
                    crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceOf(_)
                    | crate::typing::overlay::RuntimeOverlayTypeNode::Surface(_)
                    | crate::typing::overlay::RuntimeOverlayTypeNode::SurfaceSelf(_) => {
                        return fail("type_recipes", "runtime behavioral surfaces are not portable");
                    }
                };
                self.intern_type_recipe(recipe)
            }
        };
        self.active_types.remove(&ty);
        result
    }

    fn kind_recipe(&mut self, kind: crate::typing::handle::RuntimeKindRef, depth: usize) -> ProjectionResult<PortableKindRecipeId> {
        if depth > 128 {
            return fail("kind_recipes", "runtime kind recipe exceeds maximum structural depth");
        }
        if !self.active_kinds.insert(kind) {
            return fail("kind_recipes", "runtime kind recipe contains a cycle");
        }
        let recipe = match kind {
            crate::typing::handle::RuntimeKindRef::Base { pool, node } => {
                let fingerprint = self
                    .vm
                    .typing_registry
                    .get_pool(pool)
                    .and_then(|loaded| loaded.bundle.kinds.get(node.0 as usize))
                    .map(|entry| entry.structural_fingerprint)
                    .ok_or_else(|| SemanticProjectionError {
                        family: "kind_recipes",
                        reason: format!("canonical runtime kind reference pool={} node={} is unresolved", pool.0, node.0),
                    })?;
                PortableKindRecipeV1::Canonical {
                    digest: stable_type_digest(fingerprint),
                }
            }
            crate::typing::handle::RuntimeKindRef::Overlay(id) => {
                match self
                    .vm
                    .runtime_typing_context
                    .overlay
                    .kind_node(id)
                    .cloned()
                    .ok_or_else(|| SemanticProjectionError {
                        family: "kind_recipes",
                        reason: format!("runtime overlay kind {} is unresolved", id.0),
                    })? {
                    crate::typing::overlay::RuntimeOverlayKindNode::Type => PortableKindRecipeV1::Type,
                    crate::typing::overlay::RuntimeOverlayKindNode::Arrow { parameters, result } => PortableKindRecipeV1::Arrow {
                        parameters: parameters
                            .iter()
                            .map(|parameter| self.kind_recipe(*parameter, depth + 1))
                            .collect::<ProjectionResult<Vec<_>>>()?,
                        result: self.kind_recipe(*result, depth + 1)?,
                    },
                }
            }
        };
        self.active_kinds.remove(&kind);
        self.intern_kind_recipe(recipe)
    }

    fn intern_type_recipe(&mut self, recipe: PortableTypeRecipeV1) -> ProjectionResult<PortableTypeRecipeId> {
        if let Some(index) = self.output.type_recipes.iter().position(|existing| existing == &recipe) {
            return Ok(PortableTypeRecipeId(u32::try_from(index).map_err(|_| SemanticProjectionError {
                family: "type_recipes",
                reason: "type recipe index exceeds u32".into(),
            })?));
        }
        let id = PortableTypeRecipeId(u32::try_from(self.output.type_recipes.len()).map_err(|_| SemanticProjectionError {
            family: "type_recipes",
            reason: "type recipe index exceeds u32".into(),
        })?);
        self.output.type_recipes.push(recipe);
        Ok(id)
    }

    fn intern_kind_recipe(&mut self, recipe: PortableKindRecipeV1) -> ProjectionResult<PortableKindRecipeId> {
        if let Some(index) = self.output.kind_recipes.iter().position(|existing| existing == &recipe) {
            return Ok(PortableKindRecipeId(u32::try_from(index).map_err(|_| SemanticProjectionError {
                family: "kind_recipes",
                reason: "kind recipe index exceeds u32".into(),
            })?));
        }
        let id = PortableKindRecipeId(u32::try_from(self.output.kind_recipes.len()).map_err(|_| SemanticProjectionError {
            family: "kind_recipes",
            reason: "kind recipe index exceeds u32".into(),
        })?);
        self.output.kind_recipes.push(recipe);
        Ok(id)
    }

    fn existential_pack(&mut self, spec: &crate::modules::semantic_lowering::ExistentialPackSpec) -> ProjectionResult<PortableExistentialPackSpecV1> {
        let alternatives = match &spec.recipe {
            crate::modules::semantic_lowering::ExistentialPackRecipe::Exact(ev)
            | crate::modules::semantic_lowering::ExistentialPackRecipe::Assumed(ev)
            | crate::modules::semantic_lowering::ExistentialPackRecipe::Derived(ev) => {
                vec![PortableExistentialAlternativeV1 {
                    discriminator: None,
                    evidence: self.existential_evidence(ev)?,
                }]
            }
            crate::modules::semantic_lowering::ExistentialPackRecipe::Union { alternatives } => alternatives
                .iter()
                .map(|(disc, ev)| {
                    let discriminator = match disc {
                        crate::modules::semantic_lowering::RuntimeDiscriminator::Class(decl) => Some(decl.clone()),
                        crate::modules::semantic_lowering::RuntimeDiscriminator::Any => None,
                    };
                    Ok(PortableExistentialAlternativeV1 {
                        discriminator,
                        evidence: self.existential_evidence(ev)?,
                    })
                })
                .collect::<ProjectionResult<Vec<_>>>()?,
        };
        Ok(PortableExistentialPackSpecV1 {
            target_trait_ref: to_stable_declaration(&spec.target_trait_ref.declaration),
            alternatives,
        })
    }

    fn existential_evidence(
        &mut self,
        ev: &crate::modules::semantic_lowering::ExistentialEvidenceRecipe,
    ) -> ProjectionResult<PortableExistentialEvidenceRecipeV1> {
        let mut views = Vec::with_capacity(ev.views.len());
        for view in ev.views.iter() {
            let mut slots = Vec::new();
            for (idx, slot) in view.slots.iter().enumerate() {
                if let Some(recipe) = slot {
                    slots.push(PortableExistentialViewSlotV1 {
                        slot: idx as u16,
                        recipe: self.conformance_slot(recipe)?,
                    });
                }
            }
            views.push(PortableExistentialViewRecipeV1 {
                trait_ref: to_stable_declaration(&view.trait_ref.declaration),
                slots,
            });
        }
        Ok(PortableExistentialEvidenceRecipeV1 { views })
    }
}

fn empty_pool() -> PortableSemanticPoolV1 {
    PortableSemanticPoolV1 {
        type_recipes: Vec::new(),
        kind_recipes: Vec::new(),
        enum_specs: Vec::new(),
        variant_targets: Vec::new(),
        data_specs: Vec::new(),
        data_targets: Vec::new(),
        data_constructions: Vec::new(),
        anonymous_products: Vec::new(),
        call_environments: Vec::new(),
        associated_targets: Vec::new(),
        family_descriptors: Vec::new(),
        conditional_families: Vec::new(),
        acquired_families: Vec::new(),
        trait_family_members: Vec::new(),
        assumed_family_members: Vec::new(),
        existential_family_members: Vec::new(),
        family_operations: Vec::new(),
        family_candidate_sets: Vec::new(),
        trait_invocations: Vec::new(),
        trait_requirement_invocations: Vec::new(),
        type_parameter_class_receivers: Vec::new(),
        type_tests: Vec::new(),
        runtime_test_carriers: Vec::new(),
        exact_value_types: Vec::new(),
        existential_requirement_invocations: Vec::new(),
        existential_packs: Vec::new(),
        checked_existential_packs: Vec::new(),
        trait_call_selectors: Vec::new(),
        proxy_creation_specs: Vec::new(),
        family_restriction_specs: Vec::new(),
        type_test_surfaces: Vec::new(),
        variant_constructions: Vec::new(),
        runtime_intrinsics: Vec::new(),
        runtime_intrinsic_wrapper_certificates: Vec::new(),
        console_intrinsics: Vec::new(),
        provenance: None,
    }
}

pub(super) fn portable_runtime_intrinsic_operation(
    operation: telos_common::runtime_intrinsic::RuntimeIntrinsicOperation,
) -> PortableRuntimeIntrinsicOperationV1 {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation as Op;
    match operation {
        Op::NumberAdd => PortableRuntimeIntrinsicOperationV1::NumberAdd,
        Op::NumberSub => PortableRuntimeIntrinsicOperationV1::NumberSub,
        Op::NumberMul => PortableRuntimeIntrinsicOperationV1::NumberMul,
        Op::NumberLess => PortableRuntimeIntrinsicOperationV1::NumberLess,
        Op::NumberLessEqual => PortableRuntimeIntrinsicOperationV1::NumberLessEqual,
        Op::NumberGreater => PortableRuntimeIntrinsicOperationV1::NumberGreater,
        Op::NumberGreaterEqual => PortableRuntimeIntrinsicOperationV1::NumberGreaterEqual,
        Op::NumberCompare => PortableRuntimeIntrinsicOperationV1::NumberCompare,
        Op::FloatIsFinite => PortableRuntimeIntrinsicOperationV1::FloatIsFinite,
        Op::FloatIsNaN => PortableRuntimeIntrinsicOperationV1::FloatIsNaN,
        Op::FloatIsInfinite => PortableRuntimeIntrinsicOperationV1::FloatIsInfinite,
        Op::FloatAbs => PortableRuntimeIntrinsicOperationV1::FloatAbs,
        Op::BoolNot => PortableRuntimeIntrinsicOperationV1::BoolNot,
        Op::CharCodePoint => PortableRuntimeIntrinsicOperationV1::CharCodePoint,
        Op::CharUtf8Length => PortableRuntimeIntrinsicOperationV1::CharUtf8Length,
        Op::CharIsAscii => PortableRuntimeIntrinsicOperationV1::CharIsAscii,
        Op::CharIsAsciiDigit => PortableRuntimeIntrinsicOperationV1::CharIsAsciiDigit,
        Op::CharIsAsciiAlphabetic => PortableRuntimeIntrinsicOperationV1::CharIsAsciiAlphabetic,
        Op::CharIsAsciiLowercase => PortableRuntimeIntrinsicOperationV1::CharIsAsciiLowercase,
        Op::CharIsAsciiUppercase => PortableRuntimeIntrinsicOperationV1::CharIsAsciiUppercase,
        Op::CharIsAsciiAlphanumeric => PortableRuntimeIntrinsicOperationV1::CharIsAsciiAlphanumeric,
        Op::CharIsAsciiHexDigit => PortableRuntimeIntrinsicOperationV1::CharIsAsciiHexDigit,
        Op::CharIsWhitespace => PortableRuntimeIntrinsicOperationV1::CharIsWhitespace,
        Op::CharIsControl => PortableRuntimeIntrinsicOperationV1::CharIsControl,
        Op::CharHash => PortableRuntimeIntrinsicOperationV1::CharHash,
        Op::NumberFloorDiv => PortableRuntimeIntrinsicOperationV1::NumberFloorDiv,
        Op::NumberMod => PortableRuntimeIntrinsicOperationV1::NumberMod,
        Op::OptionIsSome => PortableRuntimeIntrinsicOperationV1::OptionIsSome,
        Op::OptionIsNone => PortableRuntimeIntrinsicOperationV1::OptionIsNone,
        Op::StringByteCount => PortableRuntimeIntrinsicOperationV1::StringByteCount,
        Op::StringHash => PortableRuntimeIntrinsicOperationV1::StringHash,
        Op::StringByteAt => PortableRuntimeIntrinsicOperationV1::StringByteAt,
        Op::StringIsCharBoundary => PortableRuntimeIntrinsicOperationV1::StringIsCharBoundary,
        Op::StringRawEquals => PortableRuntimeIntrinsicOperationV1::StringRawEquals,
        Op::ListLength => PortableRuntimeIntrinsicOperationV1::ListLength,
        Op::ArrayLength => PortableRuntimeIntrinsicOperationV1::ArrayLength,
        Op::VectorLength => PortableRuntimeIntrinsicOperationV1::VectorLength,
        Op::SliceLength => PortableRuntimeIntrinsicOperationV1::SliceLength,
        Op::TupleSize => PortableRuntimeIntrinsicOperationV1::TupleSize,
        Op::TuplePositionalSize => PortableRuntimeIntrinsicOperationV1::TuplePositionalSize,
        Op::TupleLabeledSize => PortableRuntimeIntrinsicOperationV1::TupleLabeledSize,
        Op::TupleLabelAt => PortableRuntimeIntrinsicOperationV1::TupleLabelAt,
        Op::BytesSize => PortableRuntimeIntrinsicOperationV1::BytesSize,
        Op::BytesRawAt => PortableRuntimeIntrinsicOperationV1::BytesRawAt,
        Op::ListRawAt => PortableRuntimeIntrinsicOperationV1::ListRawAt,
        Op::ArrayRawAt => PortableRuntimeIntrinsicOperationV1::ArrayRawAt,
        Op::VectorRawAt => PortableRuntimeIntrinsicOperationV1::VectorRawAt,
        Op::SliceRawAt => PortableRuntimeIntrinsicOperationV1::SliceRawAt,
        Op::TupleAt => PortableRuntimeIntrinsicOperationV1::TupleAt,
    }
}

fn portable_runtime_intrinsic_fast_shape(shape: telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape) -> PortableRuntimeIntrinsicFastShapeV1 {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape as Shape;
    match shape {
        Shape::ImmediateInt => PortableRuntimeIntrinsicFastShapeV1::ImmediateInt,
        Shape::ImmediateIntImmediateInt => PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt,
        Shape::Float => PortableRuntimeIntrinsicFastShapeV1::Float,
        Shape::FloatFloat => PortableRuntimeIntrinsicFastShapeV1::FloatFloat,
        Shape::Bool => PortableRuntimeIntrinsicFastShapeV1::Bool,
        Shape::Char => PortableRuntimeIntrinsicFastShapeV1::Char,
        Shape::OptionCarrier => PortableRuntimeIntrinsicFastShapeV1::OptionCarrier,
        Shape::StringObject => PortableRuntimeIntrinsicFastShapeV1::StringObject,
        Shape::StringObjectImmediateInt => PortableRuntimeIntrinsicFastShapeV1::StringObjectImmediateInt,
        Shape::StringObjectStringObject => PortableRuntimeIntrinsicFastShapeV1::StringObjectStringObject,
        Shape::ListObject => PortableRuntimeIntrinsicFastShapeV1::ListObject,
        Shape::ArrayObject => PortableRuntimeIntrinsicFastShapeV1::ArrayObject,
        Shape::VectorObject => PortableRuntimeIntrinsicFastShapeV1::VectorObject,
        Shape::SliceObject => PortableRuntimeIntrinsicFastShapeV1::SliceObject,
        Shape::TupleValue => PortableRuntimeIntrinsicFastShapeV1::TupleValue,
        Shape::TupleValueImmediateInt => PortableRuntimeIntrinsicFastShapeV1::TupleValueImmediateInt,
        Shape::BytesObject => PortableRuntimeIntrinsicFastShapeV1::BytesObject,
        Shape::BytesObjectImmediateInt => PortableRuntimeIntrinsicFastShapeV1::BytesObjectImmediateInt,
        Shape::ListObjectImmediateInt => PortableRuntimeIntrinsicFastShapeV1::ListObjectImmediateInt,
        Shape::ArrayObjectImmediateInt => PortableRuntimeIntrinsicFastShapeV1::ArrayObjectImmediateInt,
        Shape::VectorObjectImmediateInt => PortableRuntimeIntrinsicFastShapeV1::VectorObjectImmediateInt,
        Shape::SliceObjectImmediateInt => PortableRuntimeIntrinsicFastShapeV1::SliceObjectImmediateInt,
    }
}

fn portable_runtime_representation_proof(proof: telos_common::runtime_intrinsic::RuntimeRepresentationProof) -> PortableRuntimeRepresentationProofV1 {
    use telos_common::runtime_intrinsic::{RuntimeRepresentationGuaranteeBasis as Basis, RuntimeRepresentationProof as Proof};
    match proof {
        Proof::Guarded(shape) => PortableRuntimeRepresentationProofV1::Guarded {
            shape: portable_runtime_intrinsic_fast_shape(shape),
        },
        Proof::Guaranteed { shape, basis } => PortableRuntimeRepresentationProofV1::Guaranteed {
            shape: portable_runtime_intrinsic_fast_shape(shape),
            basis: match basis {
                Basis::CanonicalDomain => PortableRuntimeRepresentationGuaranteeBasisV1::CanonicalDomain,
            },
        },
    }
}

#[allow(dead_code)]
fn portable_runtime_intrinsic_authority(authority: telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec) -> PortableRuntimeIntrinsicAuthorityV1 {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec as Auth;
    match authority {
        Auth::ExactCallable => PortableRuntimeIntrinsicAuthorityV1::ExactCallable,
        Auth::CertifiedWrapper => unreachable!("CertifiedWrapper authority requires its certificate id"),
    }
}

fn portable_runtime_intrinsic_coverage(coverage: telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage) -> PortableRuntimeIntrinsicCoverageV1 {
    use telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage as Cov;
    match coverage {
        Cov::FastShapeOnly => PortableRuntimeIntrinsicCoverageV1::FastShapeOnly,
        Cov::CompleteSemanticDomain => PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain,
    }
}

fn portable_bilateral_orientation(orientation: crate::modules::semantic_lowering::BilateralOrientation) -> PortableBilateralOrientationV1 {
    use crate::modules::semantic_lowering::BilateralOrientation as Ori;
    match orientation {
        Ori::Direct => PortableBilateralOrientationV1::Direct,
        Ori::Reflected => PortableBilateralOrientationV1::Reflected,
    }
}

fn portable_interception_handler_kind(kind: crate::modules::semantic_lowering::InterceptionHandlerKind) -> PortableInterceptionHandlerKindV1 {
    use crate::modules::semantic_lowering::InterceptionHandlerKind;
    match kind {
        InterceptionHandlerKind::Interceptor => PortableInterceptionHandlerKindV1::Interceptor,
        InterceptionHandlerKind::Transformer => PortableInterceptionHandlerKindV1::Transformer,
    }
}

fn portable_layout(layout: &crate::product::ProductLayoutSpec) -> PortableProductLayoutV1 {
    PortableProductLayoutV1 {
        components: layout
            .components
            .iter()
            .map(|component| PortableProductComponentV1 {
                logical_index: component.logical_index,
                repr: match component.repr {
                    crate::product::ProductSlotRepr::Int64 => PortableProductSlotReprV1::Int64,
                    crate::product::ProductSlotRepr::Float64 => PortableProductSlotReprV1::Float64,
                    crate::product::ProductSlotRepr::Bool => PortableProductSlotReprV1::Bool,
                    crate::product::ProductSlotRepr::Symbol => PortableProductSlotReprV1::Symbol,
                    crate::product::ProductSlotRepr::Value => PortableProductSlotReprV1::Value,
                },
            })
            .collect(),
    }
}

pub(crate) fn portable_operation(operation: &telos_semantic::types::family::FamilyOperationShape) -> PortableFamilyOperationV1 {
    use telos_common::selector::{SelectorKind, SelectorSlot};
    PortableFamilyOperationV1 {
        kind: match operation.kind {
            SelectorKind::Getter => PortableSelectorKindV1::Getter,
            SelectorKind::Setter => PortableSelectorKindV1::Setter,
            SelectorKind::Method => PortableSelectorKindV1::Method,
            SelectorKind::SubscriptGet => PortableSelectorKindV1::SubscriptGet,
            SelectorKind::SubscriptSet => PortableSelectorKindV1::SubscriptSet,
        },
        slots: operation
            .slots
            .iter()
            .map(|slot| match slot {
                SelectorSlot::Positional => PortableSelectorSlotV1::Positional,
                SelectorSlot::Label(label) => PortableSelectorSlotV1::Label { label: label.clone() },
            })
            .collect(),
    }
}

fn portable_rest_value_kind(role: telos_type_meta::declaration::RestValueKindRef) -> PortableRestValueKindV1 {
    use telos_type_meta::declaration::RestValueKindRef as R;
    match role {
        R::Unconstrained => PortableRestValueKindV1::Unconstrained,
        R::Element => PortableRestValueKindV1::Element,
        R::Lane => PortableRestValueKindV1::Lane,
    }
}

fn portable_exact_callable_rest_mode(mode: Option<telos_type_meta::declaration::RestModeRef>) -> ProjectionResult<PortableRestModeV1> {
    use telos_type_meta::declaration::RestModeRef as R;
    match mode {
        Some(R::None) => Ok(PortableRestModeV1::None),
        Some(R::Positional) => Ok(PortableRestModeV1::Positional),
        Some(R::Labeled) => Ok(PortableRestModeV1::Labeled),
        Some(R::Complete) => Ok(PortableRestModeV1::Complete),
        _ => fail("type_recipes", "callable parameter has no exact rest lane authority"),
    }
}

fn portable_rest_mode(mode: ExecutableRestMode) -> PortableRestModeV1 {
    match mode {
        ExecutableRestMode::None => PortableRestModeV1::None,
        ExecutableRestMode::Positional => PortableRestModeV1::Positional,
        ExecutableRestMode::Labeled => PortableRestModeV1::Labeled,
        ExecutableRestMode::Complete => PortableRestModeV1::Complete,
    }
}

fn portable_dispatch_side(side: telos_semantic::identity::DispatchSide) -> telos_type_meta::identity::StableDispatchSide {
    match side {
        telos_semantic::identity::DispatchSide::Instance => telos_type_meta::identity::StableDispatchSide::Instance,
        telos_semantic::identity::DispatchSide::Class => telos_type_meta::identity::StableDispatchSide::Class,
    }
}

fn portable_trait_requirement(requirement: &telos_semantic::traits::TraitRequirementId) -> PortableTraitRequirementV1 {
    PortableTraitRequirementV1 {
        owner: to_stable_declaration(&requirement.owner),
        selector: requirement.selector.encode(),
        side: portable_dispatch_side(requirement.side),
    }
}

fn trait_requirement_order(left: &PortableTraitRequirementV1, right: &PortableTraitRequirementV1) -> std::cmp::Ordering {
    (&left.owner, &left.selector, left.side).cmp(&(&right.owner, &right.selector, right.side))
}

fn portable_interception_handler_live(
    live: &crate::modules::semantic_lowering::InterceptionHandlerLiveSpec,
) -> telos_compiler_artifact::executable::semantic::PortableInterceptionHandlerLiveV1 {
    use telos_compiler_artifact::executable::semantic::{
        PortableInterceptionHandlerLiveV1, PortableInterceptionHandlerOverrideV1, PortableTypeParameterRenameV1,
    };
    PortableInterceptionHandlerLiveV1 {
        proven_target: live.proven_target.as_ref().map(to_stable_declaration),
        overrides: live
            .overrides
            .iter()
            .map(|candidate| PortableInterceptionHandlerOverrideV1 {
                target: to_stable_declaration(&candidate.target),
                callable: to_stable_callable(&candidate.callable),
                binder_renames: candidate
                    .binder_renames
                    .iter()
                    .map(|(renamed, original)| PortableTypeParameterRenameV1 {
                        renamed: portable_type_parameter(renamed),
                        original: portable_type_parameter(original),
                    })
                    .collect(),
            })
            .collect(),
    }
}

pub(crate) fn portable_type_parameter(parameter: &telos_type_meta::StableTypeParameterRef) -> PortableTypeParameterRefV1 {
    PortableTypeParameterRefV1 {
        owner: match &parameter.owner {
            StableTypeParameterOwnerRef::Declaration(owner) => PortableTypeParameterOwnerV1::Declaration { owner: owner.clone() },
            StableTypeParameterOwnerRef::Callable(owner) => PortableTypeParameterOwnerV1::Callable { owner: owner.clone() },
            StableTypeParameterOwnerRef::Impl(owner) => PortableTypeParameterOwnerV1::Implementation { owner: owner.clone() },
        },
        index: parameter.index,
    }
}

pub(super) fn exact_selector_pattern(selector: &telos_common::selector::Selector) -> SelectorPatternV1 {
    let pattern = telos_common::selector::SelectorPattern {
        base: match &selector.base {
            telos_common::selector::SelectorBase::Named(name) => telos_common::selector::SelectorBasePattern::Named(name.clone()),
            telos_common::selector::SelectorBase::Subscript => telos_common::selector::SelectorBasePattern::Subscript,
        },
        kind: telos_common::selector::SelectorKindPattern::Exact(selector.kind),
        prefix: selector.slots.clone(),
        suffix: Box::new([]),
        has_gap: false,
    };
    crate::artifact::project::project_selector_pattern(&pattern)
}

pub(crate) fn portable_field_key(key: &telos_semantic::field_key::FieldKey) -> PortableFieldKeyV1 {
    match key {
        telos_semantic::field_key::FieldKey::Symbol(text) => PortableFieldKeyV1::Symbol { text: text.to_string() },
        telos_semantic::field_key::FieldKey::String(text) => PortableFieldKeyV1::String { text: text.to_string() },
        telos_semantic::field_key::FieldKey::Int(value) => PortableFieldKeyV1::Integer {
            decimal: value.to_bigint().to_string(),
        },
        telos_semantic::field_key::FieldKey::Bool(value) => PortableFieldKeyV1::Boolean { value: *value },
    }
}

pub(crate) fn portable_field_key_ref(key: &telos_type_meta::field_key::FieldKeyRef) -> PortableFieldKeyV1 {
    match key {
        telos_type_meta::field_key::FieldKeyRef::Symbol(text) => PortableFieldKeyV1::Symbol { text: text.to_string() },
        telos_type_meta::field_key::FieldKeyRef::String(text) => PortableFieldKeyV1::String { text: text.to_string() },
        telos_type_meta::field_key::FieldKeyRef::Int(value) => PortableFieldKeyV1::Integer {
            decimal: value.to_bigint().to_string(),
        },
        telos_type_meta::field_key::FieldKeyRef::Bool(value) => PortableFieldKeyV1::Boolean { value: *value },
    }
}

fn stable_class(vm: &crate::vm::VM, class: crate::heap::ClassId) -> ProjectionResult<StableClassRefV1> {
    crate::artifact::project::project_class_reference(vm, class).map_err(|error| SemanticProjectionError {
        family: "type_recipes",
        reason: format!("class type has no stable semantic owner: {error}"),
    })
}

pub(super) fn stable_type_digest(fingerprint: Fingerprint128) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.semantic-type.v1");
    hasher.update(fingerprint.as_bytes());
    *hasher.finalize().as_bytes()
}

fn stable_value_digest(fingerprint: Fingerprint128) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.semantic-value.v1");
    hasher.update(fingerprint.as_bytes());
    *hasher.finalize().as_bytes()
}

fn exact_metadata_digest(bundle: &telos_type_meta::SemanticMetadataBundle) -> ProjectionResult<[u8; 32]> {
    let encoded = serde_json::to_vec(bundle).map_err(|error| SemanticProjectionError {
        family: "data_constructions",
        reason: format!("exact type metadata could not be fingerprinted: {error}"),
    })?;
    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.exact-type-metadata.v1");
    hasher.update(&encoded);
    Ok(*hasher.finalize().as_bytes())
}

impl SemanticPoolProjector<'_> {
    fn anonymous_product(
        &mut self,
        spec: &crate::modules::semantic_lowering::AnonymousProductConstructionLoweringSpec,
    ) -> ProjectionResult<PortableAnonymousProductV1> {
        let kind = match &spec.kind {
            crate::modules::semantic_lowering::AnonymousProductConstructionKind::Tuple { positional_len, labels } => PortableAnonymousProductKindV1::Tuple {
                positional_len: *positional_len,
                labels: labels.iter().map(ToString::to_string).collect(),
            },
            crate::modules::semantic_lowering::AnonymousProductConstructionKind::Record {
                logical_keys,
                source_to_logical,
            } => PortableAnonymousProductKindV1::Record {
                logical_keys: logical_keys.iter().map(portable_field_key).collect(),
                source_to_logical: source_to_logical.to_vec(),
            },
            crate::modules::semantic_lowering::AnonymousProductConstructionKind::Pack { positional_len, labels } => PortableAnonymousProductKindV1::Pack {
                positional_len: *positional_len,
                labels: labels.iter().map(ToString::to_string).collect(),
            },
        };
        Ok(PortableAnonymousProductV1 {
            kind,
            layout: portable_layout(&spec.layout),
            type_recipe: self.runtime_type_recipe(spec.type_recipe)?,
        })
    }
}

// Structural-surface type-test projection (`SurfaceTestSpec`).
impl SemanticPoolProjector<'_> {
    fn surface_test(&mut self, spec: &crate::typing::membership::SurfaceTestSpec) -> ProjectionResult<PortableSurfaceTestSpecV1> {
        Ok(PortableSurfaceTestSpecV1 {
            classes: spec.classes.to_vec(),
            reified: spec
                .reified
                .iter()
                .map(|recipe| self.runtime_type_recipe(*recipe))
                .collect::<ProjectionResult<Vec<_>>>()?,
            surfaces: spec.surfaces.iter().map(|row| self.surface_row(row)).collect::<ProjectionResult<Vec<_>>>()?,
            terms: spec.terms.iter().map(|term| self.surface_term(term)).collect::<ProjectionResult<Vec<_>>>()?,
            viewer: to_stable_module(&spec.viewer),
        })
    }

    fn surface_row(&mut self, row: &crate::typing::membership::SurfaceRowSpec) -> ProjectionResult<PortableSurfaceRowV1> {
        Ok(PortableSurfaceRowV1 {
            is_recursive: row.is_recursive,
            entries: row
                .entries
                .iter()
                .map(|entry| {
                    Ok(PortableSurfaceEntryV1 {
                        selector: entry.selector.to_string(),
                        optional: entry.optional,
                        arms: self.surface_arms(&entry.arms)?,
                    })
                })
                .collect::<ProjectionResult<Vec<_>>>()?,
            rest_entries: row
                .rest_entries
                .iter()
                .map(|entry| {
                    Ok(PortableSurfaceRestEntryV1 {
                        domain: match &entry.domain {
                            telos_common::selector::SurfaceRestDomain::LegacyPattern(pattern) => {
                                PortableSurfaceRestDomainV1::LegacyPattern(crate::artifact::project::project_selector_pattern(pattern))
                            }
                            domain => PortableSurfaceRestDomainV1::Declared { encoded: domain.encode() },
                        },
                        optional: entry.optional,
                        arms: self.surface_arms(&entry.arms)?,
                    })
                })
                .collect::<ProjectionResult<Vec<_>>>()?,
            closed: row.closed,
        })
    }

    fn surface_arms(&mut self, arms: &[crate::typing::membership::SurfaceArmSpec]) -> ProjectionResult<Vec<PortableSurfaceArmV1>> {
        arms.iter()
            .map(|arm| {
                Ok(PortableSurfaceArmV1 {
                    is_final: arm.is_final,
                    routable: arm.routable,
                    parameters: self.surface_params(&arm.parameters)?,
                    return_type: self.surface_term(&arm.return_type)?,
                })
            })
            .collect()
    }

    fn surface_params(&mut self, parameters: &[crate::typing::membership::SurfaceParamSpec]) -> ProjectionResult<Vec<PortableSurfaceParamV1>> {
        use crate::typing::membership::SurfaceRestMode;
        parameters
            .iter()
            .map(|parameter| {
                Ok(PortableSurfaceParamV1 {
                    label: parameter.label.as_ref().map(|label| label.to_string()),
                    rest: match (parameter.rest, parameter.rest_value.map(portable_rest_value_kind)) {
                        (SurfaceRestMode::None, None) => PortableSurfaceRestModeV1::None,
                        (SurfaceRestMode::Positional, None) => PortableSurfaceRestModeV1::Positional,
                        (SurfaceRestMode::Labeled, None) => PortableSurfaceRestModeV1::Labeled,
                        (SurfaceRestMode::Complete, None) => PortableSurfaceRestModeV1::Complete,
                        (SurfaceRestMode::Positional, Some(value)) => PortableSurfaceRestModeV1::PositionalContract { value },
                        (SurfaceRestMode::Labeled, Some(value)) => PortableSurfaceRestModeV1::LabeledContract { value },
                        (SurfaceRestMode::Complete, Some(value)) => PortableSurfaceRestModeV1::CompleteContract { value },
                        (SurfaceRestMode::None, Some(_)) => unreachable!("fixed parameter has a rest role"),
                    },
                    ty: self.surface_term(&parameter.ty)?,
                })
            })
            .collect()
    }

    fn surface_elements(&mut self, elements: &[crate::typing::membership::SurfaceTupleElementSpec]) -> ProjectionResult<Vec<PortableSurfaceTupleElementV1>> {
        elements
            .iter()
            .map(|element| {
                Ok(PortableSurfaceTupleElementV1 {
                    label: element.label.as_ref().map(|label| label.to_string()),
                    ty: self.surface_term(&element.ty)?,
                })
            })
            .collect()
    }

    fn surface_remainder(&mut self, remainder: &crate::typing::membership::SurfaceTupleRemainderSpec) -> ProjectionResult<PortableSurfaceTupleRemainderV1> {
        use crate::typing::membership::SurfaceTupleRemainderSpec;
        Ok(match remainder {
            SurfaceTupleRemainderSpec::None => PortableSurfaceTupleRemainderV1::None,
            SurfaceTupleRemainderSpec::Unconstrained => PortableSurfaceTupleRemainderV1::Unconstrained,
            SurfaceTupleRemainderSpec::Typed(ty) => PortableSurfaceTupleRemainderV1::Typed {
                ty: Box::new(self.surface_term(ty)?),
            },
        })
    }

    fn surface_record(&mut self, record: &crate::typing::membership::SurfaceRecordSpec) -> ProjectionResult<PortableSurfaceRecordV1> {
        use crate::typing::membership::SurfaceRecordTailSpec;
        Ok(PortableSurfaceRecordV1 {
            fields: record
                .fields
                .iter()
                .map(|field| {
                    Ok(PortableSurfaceRecordFieldV1 {
                        key: portable_field_key(&field.key),
                        ty: self.surface_term(&field.ty)?,
                        optional: field.optional,
                    })
                })
                .collect::<ProjectionResult<Vec<_>>>()?,
            tail: match &record.tail {
                SurfaceRecordTailSpec::Closed => PortableSurfaceRecordTailV1::Closed,
                SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => PortableSurfaceRecordTailV1::AnonymousUnconstrained {
                    key_type: Box::new(self.surface_term(key_type)?),
                },
                SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => PortableSurfaceRecordTailV1::AnonymousTyped {
                    key_type: Box::new(self.surface_term(key_type)?),
                    value_type: Box::new(self.surface_term(value_type)?),
                },
            },
        })
    }

    fn surface_values(&mut self, values: &[crate::typing::membership::SurfaceStaticValueSpec]) -> ProjectionResult<Vec<PortableSurfaceStaticValueV1>> {
        values.iter().map(|value| self.surface_value(value)).collect()
    }

    fn surface_indexed_values(
        &mut self,
        values: &[(u32, crate::typing::membership::SurfaceStaticValueSpec)],
    ) -> ProjectionResult<Vec<PortableSurfaceIndexedValueV1>> {
        values
            .iter()
            .map(|(index, value)| {
                Ok(PortableSurfaceIndexedValueV1 {
                    index: *index,
                    value: self.surface_value(value)?,
                })
            })
            .collect()
    }

    fn surface_value(&mut self, value: &crate::typing::membership::SurfaceStaticValueSpec) -> ProjectionResult<PortableSurfaceStaticValueV1> {
        use crate::typing::membership::SurfaceStaticValueSpec as V;
        Ok(match value {
            V::Unit => PortableSurfaceStaticValueV1::Unit,
            V::Bool(value) => PortableSurfaceStaticValueV1::Bool { value: *value },
            V::Char(value) => PortableSurfaceStaticValueV1::Char { scalar: u32::from(*value) },
            V::Int(value) => PortableSurfaceStaticValueV1::Int {
                decimal: value.to_bigint().to_string(),
            },
            V::FloatBits(bits) => PortableSurfaceStaticValueV1::FloatBits { bits: *bits },
            V::String(text) => PortableSurfaceStaticValueV1::String { text: text.to_string() },
            V::Symbol(text) => PortableSurfaceStaticValueV1::Symbol { text: text.to_string() },
            V::SelectorPattern(encoded) => PortableSurfaceStaticValueV1::SelectorPattern { encoded: encoded.to_string() },
            V::Type(ty) => PortableSurfaceStaticValueV1::Type {
                ty: Box::new(self.surface_term(ty)?),
            },
            V::Tuple(elements) => PortableSurfaceStaticValueV1::Tuple {
                elements: self.surface_values(elements)?,
            },
            V::Sequence { result_type, elements } => PortableSurfaceStaticValueV1::Sequence {
                result_type: Box::new(self.surface_term(result_type)?),
                elements: self.surface_values(elements)?,
            },
            V::Record(fields) => PortableSurfaceStaticValueV1::Record {
                fields: fields
                    .iter()
                    .map(|(key, value)| {
                        Ok(PortableSurfaceKeyedValueV1 {
                            key: portable_field_key(key),
                            value: self.surface_value(value)?,
                        })
                    })
                    .collect::<ProjectionResult<Vec<_>>>()?,
            },
            V::Data {
                declaration,
                result_type,
                components,
            } => PortableSurfaceStaticValueV1::Data {
                declaration: declaration.clone(),
                result_type: Box::new(self.surface_term(result_type)?),
                components: self.surface_indexed_values(components)?,
            },
            V::Variant { variant, result_type, fields } => PortableSurfaceStaticValueV1::Variant {
                variant: variant.clone(),
                result_type: Box::new(self.surface_term(result_type)?),
                fields: self.surface_indexed_values(fields)?,
            },
            V::Pack { positionals, labeled } => PortableSurfaceStaticValueV1::Pack {
                positionals: self.surface_values(positionals)?,
                labeled: labeled
                    .iter()
                    .map(|(label, value)| {
                        Ok(PortableSurfaceLabeledValueV1 {
                            label: label.to_string(),
                            value: self.surface_value(value)?,
                        })
                    })
                    .collect::<ProjectionResult<Vec<_>>>()?,
            },
        })
    }

    fn surface_term(&mut self, term: &crate::typing::membership::SurfaceTypeTerm) -> ProjectionResult<PortableSurfaceTermV1> {
        use crate::typing::membership::{SurfaceStaticArgument, SurfaceTypeTerm as T};
        Ok(match term {
            T::Reified(recipe) => PortableSurfaceTermV1::Reified {
                recipe: self.runtime_type_recipe(*recipe)?,
            },
            T::Surface(row) => PortableSurfaceTermV1::Surface { row: self.surface_row(row)? },
            T::RecursiveSelf(depth) => PortableSurfaceTermV1::RecursiveSelf { depth: *depth },
            T::Applied { origin, arguments } => PortableSurfaceTermV1::Applied {
                origin: Box::new(self.surface_term(origin)?),
                arguments: arguments
                    .iter()
                    .map(|argument| {
                        Ok(match argument {
                            SurfaceStaticArgument::Term(ty) => PortableSurfaceStaticArgumentV1::Term { ty: self.surface_term(ty)? },
                            SurfaceStaticArgument::RecordRow(record) => PortableSurfaceStaticArgumentV1::RecordRow {
                                record: self.surface_record(record)?,
                            },
                            SurfaceStaticArgument::Value(value) => PortableSurfaceStaticArgumentV1::Value {
                                value: self.surface_value(value)?,
                            },
                        })
                    })
                    .collect::<ProjectionResult<Vec<_>>>()?,
            },
            T::ExactCase {
                declaration,
                selector,
                enum_type,
            } => PortableSurfaceTermV1::ExactCase {
                declaration: declaration.clone(),
                selector: selector.to_string(),
                enum_type: Box::new(self.surface_term(enum_type)?),
            },
            T::Union(members) => PortableSurfaceTermV1::Union {
                members: members.iter().map(|member| self.surface_term(member)).collect::<ProjectionResult<Vec<_>>>()?,
            },
            T::Tuple {
                elements,
                positional_remainder,
                labeled_remainder,
            } => PortableSurfaceTermV1::Tuple {
                elements: self.surface_elements(elements)?,
                positional_remainder: self.surface_remainder(positional_remainder)?,
                labeled_remainder: self.surface_remainder(labeled_remainder)?,
            },
            T::Pack {
                elements,
                positional_remainder,
                labeled_remainder,
            } => PortableSurfaceTermV1::Pack {
                elements: self.surface_elements(elements)?,
                positional_remainder: self.surface_remainder(positional_remainder)?,
                labeled_remainder: self.surface_remainder(labeled_remainder)?,
            },
            T::Record(record) => PortableSurfaceTermV1::Record {
                record: self.surface_record(record)?,
            },
            T::Callable { parameters, return_type } => PortableSurfaceTermV1::Callable {
                parameters: self.surface_params(parameters)?,
                return_type: Box::new(self.surface_term(return_type)?),
            },
        })
    }
}

#[cfg(test)]
mod type_recipe_canonicalization_tests {
    use super::*;

    #[test]
    fn tuple_open_executable_recipe_projection_and_source_free_materialization() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode as N, RuntimePackRemainder as R, RuntimeTupleElement};
        use telos_semantic::identity::{SemanticRevision, WorkspaceId};
        let snapshot = SemanticSnapshot::new(
            WorkspaceId(0),
            SemanticRevision(0),
            0,
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let (pool, root) = {
            let mut vm = crate::vm::VM::new_kernel();
            let context = &mut vm.runtime_typing_context;
            let any = context.overlay.type_ref(N::Special("Any".into()));
            let unit = context.overlay.type_ref(N::Special("Unit".into()));
            let ty = context
                .try_tuple_ref(
                    &vm.typing_registry,
                    Box::new([
                        RuntimeTupleElement { label: None, ty: unit },
                        RuntimeTupleElement {
                            label: Some("z".into()),
                            ty: any,
                        },
                        RuntimeTupleElement {
                            label: Some("a".into()),
                            ty: unit,
                        },
                    ]),
                    R::Typed(any),
                    R::Unconstrained,
                )
                .unwrap();
            let mut projector = SemanticPoolProjector::new(&vm, &snapshot, &[]);
            let root = projector.runtime_type_recipe(RuntimeTypeRecipe::Closed(ty)).unwrap();
            let mut pool = projector.output;
            let remap = canonicalize_type_recipe_ids(&mut pool).unwrap();
            let mut root = root;
            remap_runtime_type_recipe(&mut root, &remap).unwrap();
            (pool, root)
        };
        let mut receiver = crate::vm::VM::new_kernel();
        let RuntimeTypeRecipe::Closed(result) = super::super::semantic_materialize::materialize_runtime_type_recipe(&mut receiver, &pool, &[], &root).unwrap()
        else {
            panic!("closed recipe must stay closed");
        };
        let RuntimeTypeRef::Overlay(id) = result else {
            panic!("expected open overlay");
        };
        let context = &receiver.runtime_typing_context;
        let Some(N::OpenTuple {
            elements,
            positional_remainder: R::Typed(tail),
            labeled_remainder: R::Unconstrained,
        }) = context.overlay.type_node(id)
        else {
            panic!("both tail states must survive");
        };
        assert_eq!(
            elements.iter().map(|e| e.label.as_deref()).collect::<Vec<_>>(),
            vec![None, Some("z"), Some("a")]
        );
        let RuntimeTypeRef::Overlay(tail) = tail else {
            panic!("expected literal Any overlay");
        };
        assert!(matches!(context.overlay.type_node(*tail), Some(N::Special(name)) if name.as_ref() == "Any"));
    }

    #[test]
    fn tuple_attributes_v2_reflection_root_survives_source_free_relocation() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode as N, RuntimePackRemainder as R, RuntimeTupleElement};
        use telos_compiler_artifact::attribute::{
            ATTRIBUTE_SECTION_SCHEMA_V2, AttributeArtifactSectionV1, AttributeSectionLimitsV1, PortableDataComponentReflectionSpecV1,
            PortableDeclarationReflectionSpecV1, PortableModuleDeclarationReflectionsV1,
        };
        use telos_semantic::identity::{DeclarationId, SemanticRevision, WorkspaceId};
        let module = telos_modules::ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "TupleAttributeProbe".into());
        let bytes = {
            let snapshot = SemanticSnapshot::new(
                WorkspaceId(0),
                SemanticRevision(0),
                0,
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let mut vm = crate::vm::VM::new_kernel();
            let context = &mut vm.runtime_typing_context;
            let any = context.overlay.type_ref(N::Special("Any".into()));
            let unit = context.overlay.type_ref(N::Special("Unit".into()));
            let ty = context
                .try_tuple_ref(
                    &vm.typing_registry,
                    Box::new([
                        RuntimeTupleElement {
                            label: Some("z".into()),
                            ty: unit,
                        },
                        RuntimeTupleElement {
                            label: Some("a".into()),
                            ty: any,
                        },
                    ]),
                    R::Typed(any),
                    R::Unconstrained,
                )
                .unwrap();
            let mut projector = SemanticPoolProjector::new(&vm, &snapshot, &[]);
            let root = projector.runtime_type_recipe(RuntimeTypeRecipe::Closed(ty)).unwrap();
            let mut executable = PortableExecutableAttributeSectionV1 {
                semantic_pool: empty_pool(),
                hidden_layouts: vec![],
                method_chains: vec![],
                representations: vec![],
                registrations: vec![],
                reflections: vec![PortableModuleDeclarationReflectionsV1 {
                    module: to_stable_module(&module),
                    declarations: vec![PortableDeclarationReflectionSpecV1 {
                        owner: to_stable_declaration(&owner),
                        applications: vec![],
                        storage_members: vec![],
                        variants: vec![],
                        callable_applications: vec![],
                        components: vec![PortableDataComponentReflectionSpecV1 {
                            source_index: 0,
                            name: Some("payload".into()),
                            logical_type: Some(root),
                            applications: vec![],
                        }],
                    }],
                }],
            };
            projector.finish_attributes(&mut executable).unwrap();
            AttributeArtifactSectionV1 {
                error_recipes: Vec::new(),
                semantic_modules: vec![],
                executable: Some(executable),
            }
            .encode()
            .unwrap()
        };
        assert_eq!(&bytes[..4], &ATTRIBUTE_SECTION_SCHEMA_V2.to_le_bytes());
        let section = AttributeArtifactSectionV1::decode(
            &bytes,
            &telos_compiler_artifact::ValidationLimits::default(),
            &AttributeSectionLimitsV1::default(),
        )
        .unwrap();
        let mut vm = crate::vm::VM::new_kernel();
        let relocated = super::super::semantic_materialize::materialize_executable_attribute_section(&mut vm, section.executable.as_ref().unwrap()).unwrap();
        let Some(RuntimeTypeRecipe::Closed(RuntimeTypeRef::Overlay(id))) = relocated.reflections[&module][&owner].components[0].logical_type else {
            panic!("attribute root did not retain its runtime Tuple type");
        };
        let context = &vm.runtime_typing_context;
        let Some(N::OpenTuple {
            elements,
            positional_remainder: R::Typed(tail),
            labeled_remainder: R::Unconstrained,
        }) = context.overlay.type_node(id)
        else {
            panic!("attribute reflection lost its Tuple shape");
        };
        assert_eq!(elements.iter().map(|e| e.label.as_deref()).collect::<Vec<_>>(), vec![Some("z"), Some("a")]);
        let RuntimeTypeRef::Overlay(tail) = tail else {
            panic!("expected Any overlay");
        };
        assert!(matches!(context.overlay.type_node(*tail), Some(N::Special(name)) if name.as_ref() == "Any"));
    }

    #[test]
    fn source_only_data_type_recipe_cannot_enter_portable_pool() {
        use telos_semantic::identity::{DataConstructorId, DeclarationId, SemanticRevision, WorkspaceId};
        use telos_semantic::metadata::MetadataExporter;
        use telos_type_meta::header::MetadataProfile;

        let snapshot = SemanticSnapshot::new(
            WorkspaceId(0),
            SemanticRevision(0),
            0,
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let module = telos_modules::ModuleId::universe_root();
        let exact_type = MetadataExporter::new(&snapshot.store, None, None, None, MetadataProfile::RuntimePublic)
            .build_bundle(&[(&module, "data", snapshot.store.unit())])
            .expect("unit type exports as a runtime root");
        let root = exact_type.runtime_roots.first().expect("metadata has a runtime root").form;
        let spec = Arc::new(DataConstructionLoweringSpec {
            constructor: DataConstructorId::new(DeclarationId::new(module, "Probe".into())),
            exact_type: Some(Arc::new(exact_type)),
            type_recipe: RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base {
                pool: crate::typing::MetadataPoolId(u32::MAX),
                node: root,
            }),
            layout: crate::product::ProductLayoutSpec::new(vec![]),
            argument_to_component: Box::new([]),
            component_to_logical: Box::new([]),
        });
        let mut source = ExecutableSemanticPool::new();
        source.add_data_construction(spec, Default::default()).expect("construction fits in pool");
        let error = project_semantic_pool(
            &crate::vm::VM::new_kernel(),
            &snapshot,
            &source,
            &[],
            ChunkSideTables {
                prototype_owner: None,
                portable_case_metadata_owner: None,
                send_sites: &std::collections::HashMap::new(),
                proxy_creation_sites: &std::collections::HashMap::new(),
                family_restriction_sites: &std::collections::HashMap::new(),
                type_test_surfaces: &[],
                resolved_call_environments: &std::collections::HashMap::new(),
                variant_constructions: &std::collections::HashMap::new(),
                case_trait_sites: &std::collections::HashMap::new(),
                case_provenance_anchors: &std::collections::HashMap::new(),
                portable_case_trait_sites: &[],
                portable_case_provenance_anchors: &[],
                native_anchor_by_key: &std::collections::HashMap::new(),
            },
        )
        .expect_err("a source-only type recipe cannot be persisted");
        assert_eq!(error.family, "type_recipes");
        assert!(error.reason.contains("unresolved"), "unexpected error: {error:?}");
    }

    #[test]
    fn projection_preserves_equal_call_environment_slots_addressed_by_bytecode() {
        use telos_semantic::identity::{SemanticRevision, WorkspaceId};
        use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide};
        let snapshot = SemanticSnapshot::new(
            WorkspaceId(0),
            SemanticRevision(0),
            0,
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let vm = crate::vm::VM::new_kernel();
        let recipe = Arc::new(RuntimeCallEnvironmentRecipe {
            callable: StableCallableRef {
                owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
                    module: telos_semantic::metadata::stable_identity::to_stable_module(&telos_modules::ModuleId::universe_root()),
                    path: vec!["Probe".into()].into(),
                }),
                side: StableDispatchSide::Instance,
                selector: "probe".into(),
            },
            bindings: Box::new([]),
            conformance_slots: Box::new([]),
        });
        let mut source = ExecutableSemanticPool::new();
        let span = telos_common::range::SourceRange::default();
        let first = source.add_call_environment_recipe(recipe.clone(), span).unwrap();
        let second = source.add_call_environment_recipe(recipe, span).unwrap();
        assert_ne!(first, second);
        let projected = project_semantic_pool(
            &vm,
            &snapshot,
            &source,
            &[],
            ChunkSideTables {
                prototype_owner: None,
                portable_case_metadata_owner: None,
                send_sites: &std::collections::HashMap::new(),
                proxy_creation_sites: &std::collections::HashMap::new(),
                family_restriction_sites: &std::collections::HashMap::new(),
                type_test_surfaces: &[],
                resolved_call_environments: &std::collections::HashMap::new(),
                variant_constructions: &std::collections::HashMap::new(),
                case_trait_sites: &std::collections::HashMap::new(),
                case_provenance_anchors: &std::collections::HashMap::new(),
                portable_case_trait_sites: &[],
                portable_case_provenance_anchors: &[],
                native_anchor_by_key: &std::collections::HashMap::new(),
            },
        )
        .unwrap();
        assert_eq!(projected.pool.call_environments.len(), 2);
        assert_eq!(
            projected.pool.call_environments[first as usize],
            projected.pool.call_environments[second as usize]
        );
    }

    fn canonical(digest: u8) -> PortableTypeRecipeV1 {
        PortableTypeRecipeV1::Canonical { digest: [digest; 32] }
    }

    fn tuple_product(type_recipe: u32) -> PortableAnonymousProductV1 {
        PortableAnonymousProductV1 {
            kind: PortableAnonymousProductKindV1::Tuple {
                positional_len: 0,
                labels: Vec::new(),
            },
            layout: PortableProductLayoutV1 { components: Vec::new() },
            type_recipe: PortableRuntimeTypeRecipeV1::Template {
                ty: PortableTypeRecipeId(type_recipe),
            },
        }
    }

    #[test]
    fn recipe_ids_and_global_union_members_ignore_discovery_order() {
        let mut first = empty_pool();
        first.type_recipes = vec![
            canonical(2),
            canonical(1),
            PortableTypeRecipeV1::Union {
                members: vec![PortableTypeRecipeId(0), PortableTypeRecipeId(1), PortableTypeRecipeId(0)],
            },
            PortableTypeRecipeV1::Tuple {
                elements: vec![PortableTypeRecipeId(2), PortableTypeRecipeId(1)],
            },
        ];
        first.anonymous_products.push(tuple_product(3));

        let mut second = empty_pool();
        second.type_recipes = vec![
            canonical(1),
            canonical(2),
            PortableTypeRecipeV1::Tuple {
                elements: vec![PortableTypeRecipeId(3), PortableTypeRecipeId(0)],
            },
            PortableTypeRecipeV1::Union {
                members: vec![PortableTypeRecipeId(1), PortableTypeRecipeId(0), PortableTypeRecipeId(1)],
            },
        ];
        second.anonymous_products.push(tuple_product(2));

        canonicalize_type_recipe_ids(&mut first).expect("first recipe graph canonicalizes");
        canonicalize_type_recipe_ids(&mut second).expect("second recipe graph canonicalizes");

        assert_eq!(first.type_recipes, second.type_recipes);
        assert_eq!(first.anonymous_products, second.anonymous_products);
        let union = first
            .type_recipes
            .iter()
            .find_map(|recipe| match recipe {
                PortableTypeRecipeV1::Union { members } => Some(members),
                _ => None,
            })
            .expect("union recipe remains present");
        assert_eq!(union.len(), 3, "canonicalization preserves union cardinality");
        assert_eq!(union[1], union[2], "canonicalization preserves repeated contributions");
    }

    #[test]
    fn ordered_applied_arguments_remain_ordered() {
        let mut first = empty_pool();
        first.type_recipes = vec![
            canonical(1),
            canonical(2),
            PortableTypeRecipeV1::Applied {
                origin: PortableTypeRecipeId(0),
                arguments: vec![PortableTypeRecipeId(0), PortableTypeRecipeId(1)],
            },
        ];
        let mut second = empty_pool();
        second.type_recipes = vec![
            canonical(1),
            canonical(2),
            PortableTypeRecipeV1::Applied {
                origin: PortableTypeRecipeId(0),
                arguments: vec![PortableTypeRecipeId(1), PortableTypeRecipeId(0)],
            },
        ];

        canonicalize_type_recipe_ids(&mut first).expect("first recipe graph canonicalizes");
        canonicalize_type_recipe_ids(&mut second).expect("second recipe graph canonicalizes");

        assert_ne!(first.type_recipes, second.type_recipes);
    }

    #[test]
    fn kind_recipe_ids_and_type_lambda_references_ignore_discovery_order() {
        let mut first = empty_pool();
        first.kind_recipes = vec![
            PortableKindRecipeV1::Canonical { digest: [2; 32] },
            PortableKindRecipeV1::Type,
            PortableKindRecipeV1::Arrow {
                parameters: vec![PortableKindRecipeId(0)],
                result: PortableKindRecipeId(1),
            },
            PortableKindRecipeV1::Type,
            PortableKindRecipeV1::Arrow {
                parameters: vec![PortableKindRecipeId(0)],
                result: PortableKindRecipeId(3),
            },
        ];
        first.type_recipes = vec![
            canonical(9),
            PortableTypeRecipeV1::TypeLambda {
                parameters: vec![PortableTypeLambdaParameterV1 {
                    name: "T".into(),
                    kind: PortableKindRecipeId(2),
                }],
                body: PortableTypeRecipeId(0),
            },
        ];
        if let PortableTypeRecipeV1::TypeLambda { parameters, .. } = &mut first.type_recipes[1] {
            parameters.push(PortableTypeLambdaParameterV1 {
                name: "U".into(),
                kind: PortableKindRecipeId(4),
            });
        }

        let mut second = empty_pool();
        second.kind_recipes = vec![
            PortableKindRecipeV1::Type,
            PortableKindRecipeV1::Canonical { digest: [2; 32] },
            PortableKindRecipeV1::Type,
            PortableKindRecipeV1::Arrow {
                parameters: vec![PortableKindRecipeId(1)],
                result: PortableKindRecipeId(0),
            },
            PortableKindRecipeV1::Arrow {
                parameters: vec![PortableKindRecipeId(1)],
                result: PortableKindRecipeId(2),
            },
        ];
        second.type_recipes = vec![
            PortableTypeRecipeV1::TypeLambda {
                parameters: vec![PortableTypeLambdaParameterV1 {
                    name: "T".into(),
                    kind: PortableKindRecipeId(4),
                }],
                body: PortableTypeRecipeId(1),
            },
            canonical(9),
        ];
        if let PortableTypeRecipeV1::TypeLambda { parameters, .. } = &mut second.type_recipes[0] {
            parameters.push(PortableTypeLambdaParameterV1 {
                name: "U".into(),
                kind: PortableKindRecipeId(3),
            });
        }

        canonicalize_type_recipe_ids(&mut first).expect("first recipe graph canonicalizes");
        canonicalize_type_recipe_ids(&mut second).expect("second recipe graph canonicalizes");

        assert_eq!(first.kind_recipes, second.kind_recipes);
        assert_eq!(first.kind_recipes.len(), 3, "equivalent kind recipes are interned once");
        assert_eq!(first.type_recipes, second.type_recipes);
    }
}
