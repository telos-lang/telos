//! Canonical enum behavior and closed-requirement semantic builder.
//!
//! This module analyzes enum-root behavior (defaults and closed requirements)
//! and variant-local case behavior, building canonical semantic signatures
//! and requirement objects before session publication and body checking.

use super::context::CheckingContext;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::enum_requirements::{EnumRequirement, EnumRequirementId};
use crate::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide, VariantId};
use crate::impls::{
    CallableDefinitionOrigin, ConditionalInherentMember, ConditionalInherentMemberSet, EffectiveCallableDefinition, InherentBodyContext, InherentImplTarget,
};
use crate::signature::CallableSemanticSignature;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use telos_ast::ast::EnumDef;

/// Canonical semantic product containing all behavior declared on an enum root and its cases.
#[derive(Clone, Debug, PartialEq)]
pub struct EnumBehaviorProduct {
    pub owner: DeclarationId,
    pub root_defaults: Box<[CallableSemanticSignature]>,
    pub root_requirements: Box<[EnumRequirement]>,
    pub case_implementations: BTreeMap<VariantId, Box<[CallableSemanticSignature]>>,
    /// Identities generated from the structural enum declaration, not source impls.
    pub generated_payload_getters: BTreeSet<CallableId>,
    /// Definitions and dispatch members projected from the same accepted case members.
    pub case_definitions: BTreeMap<CallableId, EffectiveCallableDefinition>,
    pub case_conditional_members: BTreeMap<InherentImplTarget, ConditionalInherentMemberSet>,
    pub diagnostics: Box<[SemanticDiagnostic]>,
}

/// Builds the canonical [`EnumBehaviorProduct`] from [`crate::impls::InherentImplContribution`]s.
pub fn build_enum_behavior(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    _enum_def: Option<&EnumDef>,
    contributions: &[crate::impls::InherentImplContribution],
) -> EnumBehaviorProduct {
    let mut diagnostics = Vec::new();
    let mut root_defaults = Vec::new();
    let mut root_requirements = Vec::new();
    let mut case_implementations: BTreeMap<VariantId, Vec<CallableSemanticSignature>> = BTreeMap::new();
    let mut case_definitions = BTreeMap::new();
    let mut generated_payload_getters = BTreeSet::new();
    let mut case_conditional_members = BTreeMap::new();
    let mut seen_root_selectors = HashSet::new();

    let _root_owner = CallableOwnerId::Declaration(owner.clone());

    // Generated payload getters are exact-case-owned callables, not methods
    // of the sum root. Publish their declared result contracts before admitting
    // case implementations, so a source implementation cannot replace a
    // final generated projection.
    if let Some(info) = ctx.enum_info(owner).filter(|info| info.static_data.is_none()) {
        for variant in &info.variants {
            let Some(case) = ctx.variant_info(variant) else { continue };
            for field in &case.fields {
                if !field.is_projectable() {
                    continue;
                }
                let Ok(selector) = telos_common::selector::Selector::getter(field.local_name.as_ref()) else {
                    continue;
                };
                let callable = CallableId::new(variant.clone(), selector.clone(), DispatchSide::Instance);
                generated_payload_getters.insert(callable.clone());
                case_implementations.entry(variant.clone()).or_default().push(CallableSemanticSignature {
                    callable,
                    owner: owner.clone(),
                    side: DispatchSide::Instance,
                    selector,
                    generics: None,
                    parameters: Box::new([]),
                    declared_return: field.declared_type.clone(),
                    return_validation: crate::signature::ReturnContractValidation::NotApplicable,
                    inferred_return: None,
                    source: field.source.clone(),
                    implementation: telos_common::modifier::ImplementationKind::Telos,
                    native_id: None,
                    effects: telos_native_meta::EffectSpec::Pure,
                    raises: telos_native_meta::RaisesSpec::Known(&[]),
                    flow: telos_native_meta::ReturnFlowSpec::Value,
                    lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
                    static_call_contract: if info.is_static_capable() {
                        crate::signature::StaticCallContract::DeclaredConst
                    } else {
                        crate::signature::StaticCallContract::RuntimeOrdinary
                    },
                    is_final: true,
                    is_intrinsic: false,
                });
            }
        }
    }

    // Process normalized InherentImplContributions
    for contribution in contributions {
        diagnostics.extend(contribution.diagnostics.iter().cloned());

        match &contribution.target {
            crate::impls::InherentImplTarget::Declaration(target_decl) if target_decl == owner => {
                for member in contribution.members.iter() {
                    let side = member.signature.side;
                    let selector = &member.signature.selector;

                    if member.is_requirement {
                        if side == DispatchSide::Class {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::EnumCaseStaticBehaviorUnsupported,
                                format!("class-side requirement is not supported on enum `{}`", owner.name),
                                member.signature.source.as_ref().map(|s| s.range).unwrap_or_default(),
                            ));
                            continue;
                        }
                        if !seen_root_selectors.insert((selector.clone(), side)) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::ImplMemberConflict,
                                format!("duplicate root requirement `{}` on enum `{}`", selector, owner.name),
                                member.signature.source.as_ref().map(|s| s.range).unwrap_or_default(),
                            ));
                            continue;
                        }
                        let req_id = EnumRequirementId::new(owner.clone(), selector.clone());
                        let req_source = member.signature.source.clone();
                        root_requirements.push(EnumRequirement {
                            id: req_id,
                            signature: member.signature.clone(),
                            source: req_source,
                        });
                    } else {
                        // Instance-side bodyful member -> root default
                        if side == DispatchSide::Instance {
                            if !seen_root_selectors.insert((selector.clone(), side)) {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    ctx.current_module.clone(),
                                    DiagnosticCode::ImplMemberConflict,
                                    format!("duplicate root member `{}` on enum `{}`", selector, owner.name),
                                    member.signature.source.as_ref().map(|s| s.range).unwrap_or_default(),
                                ));
                                continue;
                            }
                            root_defaults.push(member.signature.clone());
                        }
                    }
                }
            }
            crate::impls::InherentImplTarget::ExactEnumCase(variant_id) if &variant_id.owner == owner => {
                for member in contribution.members.iter() {
                    let side = member.signature.side;
                    let selector = &member.signature.selector;

                    if side == DispatchSide::Class {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::EnumCaseStaticBehaviorUnsupported,
                            format!("case-local behavior on variant `{}` cannot be class-side", variant_id.selector.encode()),
                            member.signature.source.as_ref().map(|s| s.range).unwrap_or_default(),
                        ));
                        continue;
                    }

                    let case_list = case_implementations.entry(variant_id.clone()).or_default();
                    if case_list.iter().any(|existing| existing.selector == *selector) {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ImplMemberConflict,
                            format!("duplicate case implementation `{}` on variant `{}`", selector, variant_id.selector.encode()),
                            member.signature.source.as_ref().map(|s| s.range).unwrap_or_default(),
                        ));
                        continue;
                    }
                    case_list.push(member.signature.clone());
                    // Admission is decided above, once. Never project rejected
                    // candidates into definition or conditional dispatch authority.
                    let contract = member.signature.declaration_contract();
                    if !member.is_requirement && member.signature.native_id.is_none() && member.has_executable_body_authority {
                        case_definitions.insert(
                            member.callable.clone(),
                            EffectiveCallableDefinition {
                                callable: member.callable.clone(),
                                origin: CallableDefinitionOrigin::InherentImpl(contribution.id.clone()),
                                source_member_index: member.source_member,
                                contract: contract.clone(),
                                body_provenance: member.body_provenance.clone(),
                                inherent_body_context: Some(InherentBodyContext {
                                    generic_signature: contribution.generic_signature.clone(),
                                    covering: contribution.covering.clone(),
                                    source_target_head: contribution.source_target_head,
                                }),
                            },
                        );
                    }
                    if let Some(domain) = contribution.domain.clone() {
                        case_conditional_members
                            .entry(contribution.target.clone())
                            .or_insert_with(|| ConditionalInherentMemberSet::new(Some(contribution.target.clone())))
                            .add_member(ConditionalInherentMember {
                                impl_id: contribution.id.clone(),
                                domain,
                                is_conditionally_applicable: contribution.is_conditionally_applicable,
                                callable: member.callable.clone(),
                                signature_template: contract,
                                visibility: member.visibility,
                                source_member: member.source_member,
                                is_requirement: member.is_requirement,
                            });
                    }
                }
            }
            _ => {}
        }
    }

    let case_boxed = case_implementations.into_iter().map(|(k, v)| (k, v.into_boxed_slice())).collect();

    EnumBehaviorProduct {
        owner: owner.clone(),
        root_defaults: root_defaults.into_boxed_slice(),
        root_requirements: root_requirements.into_boxed_slice(),
        case_implementations: case_boxed,
        generated_payload_getters,
        case_definitions,
        case_conditional_members,
        diagnostics: diagnostics.into_boxed_slice(),
    }
}
