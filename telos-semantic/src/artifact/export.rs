//! Semantic-owned artifact export for structural primary contracts (`PERF003.C2.P7.T7.A`).

#[cfg(any(test, feature = "perf-observability"))]
mod checked_body_frontier;
#[cfg(any(test, feature = "perf-observability"))]
mod checked_body_roundtrip;
mod explanation;
pub(super) mod proof;

use crate::data_semantics::{DataComponentSemantic, DataConstructorParameter, DataProductContribution, DataSemanticTable, DataShape};
use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact, DeclaredTypeState};
use crate::declarations::DeclarationTypeTable;
use crate::enum_semantics::{AlgebraicCasePayloadKind, EnumSemanticTable, VariantFieldSemantic, VariantShape, VariantVisibility};
use crate::metadata::stable_identity::{
    to_stable_callable_with_context, to_stable_declaration_with_context, to_stable_dispatch_side, to_stable_field_with_context, to_stable_impl_with_context,
    to_stable_module_with_context, to_stable_variant_with_context,
};
use crate::type_alias::TypeAliasTable;
use crate::types::case_environment::CaseTypeEnvironment;
use crate::types::evidence::{DynamicReason, EvidenceOrigin, EvidenceStatus, TypeKnowledge, UnknownReason};
use crate::types::parameter::{GenericConstraint, GenericParameterMode, GenericSignature, SelfRole, TypeParameterOwner, TypeTerm};
use crate::types::relation::MapTypeHierarchy;
use crate::types::store::TypeStore;
use crate::types::store::artifact::TypeExportContext;
use crate::types::variance::Variance;
use std::collections::BTreeSet;
use telos_common::modifier::Visibility;
use telos_compiler_artifact::semantic::aggregates::*;
use telos_compiler_artifact::semantic::type_store::{
    CanonicalRootFamilyTag, CanonicalTypeRootKey, ParameterModeV1, ParameterOwnerV1, SelfRoleV1, SelfTypeV1, StableOwnerRef, VarianceV1,
};
use telos_compiler_artifact::{ArtifactError, ValidationError, ValidationLimits};

pub(super) fn referential(message: impl Into<String>) -> ArtifactError {
    ValidationError::ReferentialIntegrity(message.into()).into()
}

/// Requires stable numbering backed by the exact identity serialized at export.
///
/// This conservatively checks the whole universe, including unrelated projects.
/// A namespace bit alone is insufficient: publishing overrides and resolver
/// receipts must derive the same numeric ID. Physical source realizations have
/// no durable logical URI authority and cannot cross this boundary.
pub(crate) fn require_durable_numbering(identity: &crate::metadata::stable_identity::StableIdentityContext<'_>) -> Result<(), ArtifactError> {
    use crate::metadata::stable_identity::to_stable_project_with_context;
    use telos_modules::{ProjectIdNamespace, ProjectIdentity, stable_project_id};

    for project in identity.projects.projects() {
        let reject = |reason: String| {
            ArtifactError::from(ValidationError::NonDurableProjectNumbering(format!(
                "{} ({}): {reason}",
                project.name, project.id
            )))
        };
        if project.id.namespace() != ProjectIdNamespace::Stable {
            return Err(reject("ephemeral project identities cannot participate in durable artifact export".into()));
        }
        let stable = to_stable_project_with_context(&ProjectIdentity::Resolved(project.id), identity);
        let derived = stable_project_id(&stable).map_err(|error| reject(format!("project has no durable identity authority: {error}")))?;
        if derived != project.id {
            return Err(reject("project ID does not match the ID derived from its durable project identity".into()));
        }
    }
    Ok(())
}

/// Exports a parameter owner through the caller's stable identity authority.
pub fn export_parameter_owner(
    owner: &TypeParameterOwner,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<ParameterOwnerV1, ArtifactError> {
    Ok(match owner {
        TypeParameterOwner::Declaration(decl) => ParameterOwnerV1::Declaration {
            owner: to_stable_declaration_with_context(decl, identity),
        },
        TypeParameterOwner::Callable(callable) => ParameterOwnerV1::Callable {
            owner: to_stable_callable_with_context(callable, identity),
        },
        TypeParameterOwner::Impl(r#impl) => ParameterOwnerV1::Impl {
            owner: to_stable_impl_with_context(r#impl, identity),
        },
    })
}

pub fn export_variance(variance: Variance) -> VarianceV1 {
    match variance {
        Variance::Covariant => VarianceV1::Covariant,
        Variance::Contravariant => VarianceV1::Contravariant,
        Variance::Invariant => VarianceV1::Invariant,
    }
}

pub fn export_mode(mode: GenericParameterMode) -> ParameterModeV1 {
    match mode {
        GenericParameterMode::Single => ParameterModeV1::Single,
        GenericParameterMode::PositionalPack => ParameterModeV1::PositionalPack,
        GenericParameterMode::LabeledPack => ParameterModeV1::LabeledPack,
        GenericParameterMode::CompletePack => ParameterModeV1::CompletePack,
    }
}

pub fn export_self_role(role: SelfRole) -> SelfRoleV1 {
    match role {
        SelfRole::InstanceType => SelfRoleV1::InstanceType,
        SelfRole::ReceiverValue => SelfRoleV1::ReceiverValue,
    }
}

pub fn export_type_term(term: &TypeTerm, types: &TypeExportContext<'_>) -> Result<TypeTermV1, ArtifactError> {
    match term {
        TypeTerm::Canonical(ty) => Ok(TypeTermV1::Canonical { ty: types.ty(*ty)? }),
        TypeTerm::SelfType(term) => Ok(TypeTermV1::SelfType {
            term: SelfTypeV1 {
                owner: to_stable_declaration_with_context(&term.owner, types.identity_context()),
                side: to_stable_dispatch_side(term.side),
                role: export_self_role(term.role),
            },
        }),
        TypeTerm::Infer(_) => Err(referential("inference variables cannot be published to artifact")),
    }
}

pub(super) fn export_trait_ref_identity(trait_ref: &crate::traits::TraitRef, types: &TypeExportContext<'_>) -> Result<TraitRefV1, ArtifactError> {
    Ok(TraitRefV1 {
        declaration: to_stable_declaration_with_context(&trait_ref.declaration, types.identity_context()),
        arguments: trait_ref.arguments.iter().map(|&argument| types.ty(argument)).collect::<Result<Vec<_>, _>>()?,
    })
}

pub fn export_callable_query_owner(
    key: &crate::db::QueryKey,
    types: &TypeExportContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::CallableQueryOwnerV1, ArtifactError> {
    use crate::db::QueryKey;
    use telos_compiler_artifact::semantic::world::{CallableFieldRefV1, CallableQueryOwnerV1 as Portable, ConformanceTargetV1};

    Ok(match key {
        QueryKey::CallableSignature(callable) => Portable::CallableSignature {
            callable: to_stable_callable_with_context(callable, types.identity_context()),
        },
        QueryKey::FieldSignature(field) => {
            let field = to_stable_field_with_context(field, types.identity_context());
            Portable::FieldSignature {
                field: CallableFieldRefV1 {
                    owner: field.owner,
                    side: field.side,
                    name: field.name,
                },
            }
        }
        QueryKey::GenericConformance(key) => Portable::GenericConformance {
            subject: export_type_term(&key.subject, types)?,
            trait_ref: export_trait_ref_identity(&key.trait_ref, types)?,
        },
        QueryKey::TraitDispatchBucket(key) => Portable::TraitDispatchBucket {
            target_family: match &key.target_family {
                crate::trait_dispatch::TraitDispatchTargetFamily::Declaration(declaration) => ConformanceTargetV1::Declaration {
                    declaration: to_stable_declaration_with_context(declaration, types.identity_context()),
                },
                crate::trait_dispatch::TraitDispatchTargetFamily::ExactEnumCase(variant) => ConformanceTargetV1::ExactEnumCase {
                    variant: to_stable_variant_with_context(variant, types.identity_context()),
                },
            },
            selector: export_exact_selector(&key.selector),
            side: to_stable_dispatch_side(key.side),
        },
        unsupported => {
            return Err(referential(format!(
                "query owner kind {} is not admitted in callable semantic artifacts",
                unsupported.kind().as_str()
            )));
        }
    })
}

pub fn export_constraint(constraint: &GenericConstraint, types: &TypeExportContext<'_>) -> Result<GenericConstraintV1, ArtifactError> {
    Ok(match constraint {
        GenericConstraint::Subtype { lower, upper } => GenericConstraintV1::Subtype {
            lower: export_type_term(lower, types)?,
            upper: export_type_term(upper, types)?,
        },
        GenericConstraint::Equivalent { left, right } => {
            let (left, right) = if crate::types::annotation::portable_term_cmp(types.store(), left, right).is_gt() {
                (right, left)
            } else {
                (left, right)
            };
            GenericConstraintV1::Equivalent {
                left: export_type_term(left, types)?,
                right: export_type_term(right, types)?,
            }
        }
        GenericConstraint::Conforms { subject, trait_ref } => GenericConstraintV1::Conforms {
            subject: export_type_term(subject, types)?,
            trait_ref: TraitRefV1 {
                declaration: to_stable_declaration_with_context(&trait_ref.declaration, types.identity_context()),
                arguments: trait_ref.arguments.iter().map(|&arg| types.ty(arg)).collect::<Result<Vec<_>, _>>()?,
            },
        },
    })
}

pub fn export_generic_signature(sig: &GenericSignature, types: &TypeExportContext<'_>) -> Result<GenericSignatureV1, ArtifactError> {
    let owner = export_parameter_owner(&sig.owner, types.identity_context())?;
    let parameters = sig.parameters.iter().map(|&p| types.parameter(p)).collect::<Result<Vec<_>, _>>()?;
    let parameter_kinds = sig.parameter_kinds.iter().map(|&k| types.kind(k)).collect::<Result<Vec<_>, _>>()?;
    let parameter_kind_shapes = sig.parameter_kind_shapes.to_vec();
    let parameter_variances = sig.parameter_variances.iter().map(|&v| export_variance(v)).collect();
    let parameter_modes = sig.parameter_modes.iter().map(|&m| export_mode(m)).collect();
    // Constraints form a conjunction; equality is symmetric. Native TypeId
    // ordering is local to one arena and cannot determine portable ordering.
    let mut rows = Vec::with_capacity(sig.constraints.len());
    for constraint in &sig.constraints {
        let mut normalized = constraint.clone();
        if let GenericConstraint::Equivalent { left, right } = &mut normalized {
            if crate::types::annotation::portable_term_cmp(types.store(), left, right).is_gt() {
                std::mem::swap(left, right);
            }
        }
        let portable = export_constraint(&normalized, types)?;
        let shape = crate::types::annotation::generic_constraint_shape(types.store(), &normalized);
        rows.push((portable.canonical_order_key()?, portable, shape));
    }
    // Retain source/signature constraint order so executable generic evidence slot layout
    // matches between callee lowering and caller runtime environment recipes.
    let constraint_shapes = if sig.constraint_shapes.is_empty() {
        Vec::new()
    } else {
        rows.iter().map(|row| row.2.clone()).collect()
    };
    let constraints = rows.into_iter().map(|row| row.1).collect();

    Ok(GenericSignatureV1 {
        owner,
        parameters,
        parameter_kinds,
        parameter_kind_shapes,
        parameter_variances,
        parameter_modes,
        constraint_shapes,
        constraints,
    })
}

pub fn export_declared_type_state(state: &DeclaredTypeState, types: &TypeExportContext<'_>) -> Result<DeclaredTypeStateV1, ArtifactError> {
    Ok(match state {
        DeclaredTypeState::Known(term) => DeclaredTypeStateV1::Known {
            term: export_type_term(term, types)?,
        },
        DeclaredTypeState::Dynamic(reason) => DeclaredTypeStateV1::Dynamic {
            reason: match reason {
                DynamicReason::ExplicitEscape => DynamicReasonV1::ExplicitEscape,
                DynamicReason::DynamicRestPack => DynamicReasonV1::DynamicRestPack,
                DynamicReason::RuntimeReflection => DynamicReasonV1::RuntimeReflection,
            },
        },
        DeclaredTypeState::Unknown(reason) => DeclaredTypeStateV1::Unknown {
            reason: match reason {
                UnknownReason::NoTypeEvidence => UnknownReasonV1::NoTypeEvidence,
                UnknownReason::MissingInitializer => UnknownReasonV1::MissingInitializer,
                UnknownReason::UnannotatedDeclaration => UnknownReasonV1::UnannotatedDeclaration,
                UnknownReason::UnresolvedName(name) => UnknownReasonV1::UnresolvedName { name: name.clone() },
                UnknownReason::DynamicMessageSend => UnknownReasonV1::DynamicMessageSend,
                UnknownReason::OpaqueNative => UnknownReasonV1::OpaqueNative,
                UnknownReason::RecursiveFixpoint => UnknownReasonV1::RecursiveFixpoint,
                UnknownReason::UncheckedExpression => UnknownReasonV1::UncheckedExpression,
                UnknownReason::SyntaxError => UnknownReasonV1::SyntaxError,
                UnknownReason::UnderconstrainedTypeVariable => UnknownReasonV1::UnderconstrainedTypeVariable,
                UnknownReason::InferenceConflict => UnknownReasonV1::InferenceConflict,
                UnknownReason::InferenceAmbiguous => UnknownReasonV1::InferenceAmbiguous,
                UnknownReason::InferenceBlocked => UnknownReasonV1::InferenceBlocked,
                UnknownReason::InferenceCancelled => UnknownReasonV1::InferenceCancelled,
                UnknownReason::InferenceBudgetExceeded => UnknownReasonV1::InferenceBudgetExceeded,
                UnknownReason::SuppressedByInvalidCause => UnknownReasonV1::SuppressedByInvalidCause,
                UnknownReason::ExistentialEscape => UnknownReasonV1::ExistentialEscape,
            },
        },
    })
}

pub fn export_declared_type_basis(basis: DeclaredTypeBasis) -> DeclaredTypeBasisV1 {
    match basis {
        DeclaredTypeBasis::Unspecified => DeclaredTypeBasisV1::Unspecified,
        DeclaredTypeBasis::SourceAnnotation => DeclaredTypeBasisV1::SourceAnnotation,
        DeclaredTypeBasis::NativeSignature => DeclaredTypeBasisV1::NativeSignature,
        DeclaredTypeBasis::DeclarationSemantics => DeclaredTypeBasisV1::DeclarationSemantics,
        DeclaredTypeBasis::ConstructorSemantics => DeclaredTypeBasisV1::ConstructorSemantics,
        DeclaredTypeBasis::InitializerInference => DeclaredTypeBasisV1::InitializerInference,
        DeclaredTypeBasis::BodyInference => DeclaredTypeBasisV1::BodyInference,
        DeclaredTypeBasis::ContextualTyping => DeclaredTypeBasisV1::ContextualTyping,
        DeclaredTypeBasis::PatternDecomposition => DeclaredTypeBasisV1::PatternDecomposition,
    }
}

pub fn export_declared_type_fact(fact: &DeclaredTypeFact, types: &TypeExportContext<'_>) -> Result<DeclaredTypeFactV1, ArtifactError> {
    Ok(DeclaredTypeFactV1 {
        state: export_declared_type_state(&fact.state, types)?,
        basis: export_declared_type_basis(fact.basis),
    })
}

fn export_unknown_reason(reason: &UnknownReason) -> UnknownReasonV1 {
    match reason {
        UnknownReason::NoTypeEvidence => UnknownReasonV1::NoTypeEvidence,
        UnknownReason::MissingInitializer => UnknownReasonV1::MissingInitializer,
        UnknownReason::UnannotatedDeclaration => UnknownReasonV1::UnannotatedDeclaration,
        UnknownReason::UnresolvedName(name) => UnknownReasonV1::UnresolvedName { name: name.clone() },
        UnknownReason::DynamicMessageSend => UnknownReasonV1::DynamicMessageSend,
        UnknownReason::OpaqueNative => UnknownReasonV1::OpaqueNative,
        UnknownReason::RecursiveFixpoint => UnknownReasonV1::RecursiveFixpoint,
        UnknownReason::UncheckedExpression => UnknownReasonV1::UncheckedExpression,
        UnknownReason::SyntaxError => UnknownReasonV1::SyntaxError,
        UnknownReason::UnderconstrainedTypeVariable => UnknownReasonV1::UnderconstrainedTypeVariable,
        UnknownReason::InferenceConflict => UnknownReasonV1::InferenceConflict,
        UnknownReason::InferenceAmbiguous => UnknownReasonV1::InferenceAmbiguous,
        UnknownReason::InferenceBlocked => UnknownReasonV1::InferenceBlocked,
        UnknownReason::InferenceCancelled => UnknownReasonV1::InferenceCancelled,
        UnknownReason::InferenceBudgetExceeded => UnknownReasonV1::InferenceBudgetExceeded,
        UnknownReason::SuppressedByInvalidCause => UnknownReasonV1::SuppressedByInvalidCause,
        UnknownReason::ExistentialEscape => UnknownReasonV1::ExistentialEscape,
    }
}

fn export_dynamic_reason(reason: &DynamicReason) -> DynamicReasonV1 {
    match reason {
        DynamicReason::ExplicitEscape => DynamicReasonV1::ExplicitEscape,
        DynamicReason::DynamicRestPack => DynamicReasonV1::DynamicRestPack,
        DynamicReason::RuntimeReflection => DynamicReasonV1::RuntimeReflection,
    }
}

fn export_source_span(
    source: &crate::diagnostic::SemanticSourceSpan,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<EnumRequirementSourceV1, ArtifactError> {
    Ok(EnumRequirementSourceV1 {
        module: to_stable_module_with_context(&source.module, identity),
        range: telos_compiler_artifact::module_world::SpanV1 {
            start: u64::try_from(source.range.start).map_err(|_| referential("callable source start exceeds portable range"))?,
            end: u64::try_from(source.range.end).map_err(|_| referential("callable source end exceeds portable range"))?,
        },
    })
}

fn export_type_knowledge(knowledge: &TypeKnowledge, types: &TypeExportContext<'_>) -> Result<TypeKnowledgeV1, ArtifactError> {
    Ok(match knowledge {
        TypeKnowledge::Known(evidence) => TypeKnowledgeV1::Known {
            ty: types.ty(evidence.ty())?,
            status: match evidence.status() {
                EvidenceStatus::Established => EvidenceStatusV1::Established,
                EvidenceStatus::Assumed => EvidenceStatusV1::Assumed,
            },
            origin: match evidence.origin() {
                EvidenceOrigin::Syntax => EvidenceOriginV1::Syntax,
                EvidenceOrigin::DeclarationSemantics => EvidenceOriginV1::DeclarationSemantics,
                EvidenceOrigin::ConstructorSemantics => EvidenceOriginV1::ConstructorSemantics,
                EvidenceOrigin::CallableSignature => EvidenceOriginV1::CallableSignature,
                EvidenceOrigin::NativeSignature => EvidenceOriginV1::NativeSignature,
                EvidenceOrigin::DeveloperAnnotation => EvidenceOriginV1::DeveloperAnnotation,
                EvidenceOrigin::GenericInference => EvidenceOriginV1::GenericInference,
                EvidenceOrigin::Flow => EvidenceOriginV1::Flow,
                EvidenceOrigin::FieldLifecycle => EvidenceOriginV1::FieldLifecycle,
                EvidenceOrigin::ContextualDerivation => EvidenceOriginV1::ContextualDerivation,
                EvidenceOrigin::PatternDecomposition => EvidenceOriginV1::PatternDecomposition,
            },
            provenance: EvidenceSetV1 {
                ranges: evidence
                    .provenance()
                    .ranges
                    .iter()
                    .map(|range| {
                        Ok::<_, ArtifactError>(telos_compiler_artifact::module_world::SpanV1 {
                            start: u64::try_from(range.start).map_err(|_| referential("evidence range start exceeds portable range"))?,
                            end: u64::try_from(range.end).map_err(|_| referential("evidence range end exceeds portable range"))?,
                        })
                    })
                    .collect::<Result<Vec<_>, ArtifactError>>()?,
                descriptions: evidence
                    .provenance()
                    .descriptions
                    .iter()
                    .map(|description| description.clone().into_boxed_str())
                    .collect(),
            },
        },
        TypeKnowledge::Unknown(reason) => TypeKnowledgeV1::Unknown {
            reason: export_unknown_reason(reason),
        },
        TypeKnowledge::Dynamic(reason) => TypeKnowledgeV1::Dynamic {
            reason: match export_dynamic_reason(reason) {
                DynamicReasonV1::ExplicitEscape => DynamicReasonV1::ExplicitEscape,
                DynamicReasonV1::DynamicRestPack => DynamicReasonV1::DynamicRestPack,
                DynamicReasonV1::RuntimeReflection => DynamicReasonV1::RuntimeReflection,
            },
        },
    })
}

pub fn export_visibility(visibility: Visibility) -> VisibilityV1 {
    match visibility {
        Visibility::Public => VisibilityV1::Public,
        Visibility::Private => VisibilityV1::Private,
        Visibility::Protected => VisibilityV1::Protected,
        Visibility::Module => VisibilityV1::Module,
        Visibility::Package => VisibilityV1::Package,
        Visibility::Internal => VisibilityV1::Internal,
    }
}

pub fn export_data_shape(shape: DataShape) -> DataShapeV1 {
    match shape {
        DataShape::Tuple => DataShapeV1::Tuple,
        DataShape::Record => DataShapeV1::Record,
    }
}

pub fn export_variant_shape(shape: VariantShape) -> VariantShapeV1 {
    match shape {
        VariantShape::Singleton => VariantShapeV1::Singleton,
        VariantShape::Constructor => VariantShapeV1::Constructor,
    }
}

pub fn export_payload_kind(kind: AlgebraicCasePayloadKind) -> PayloadKindV1 {
    match kind {
        AlgebraicCasePayloadKind::Singleton => PayloadKindV1::Singleton,
        AlgebraicCasePayloadKind::Tuple => PayloadKindV1::Tuple,
        AlgebraicCasePayloadKind::Record => PayloadKindV1::Record,
        AlgebraicCasePayloadKind::ExplicitEmpty => PayloadKindV1::ExplicitEmpty,
    }
}

pub fn export_expansion_mode(mode: telos_ast::ast::ExpansionMode) -> ExpansionModeV1 {
    match mode {
        telos_ast::ast::ExpansionMode::Positional => ExpansionModeV1::Positional,
        telos_ast::ast::ExpansionMode::Labeled => ExpansionModeV1::Labeled,
        telos_ast::ast::ExpansionMode::Complete => ExpansionModeV1::Complete,
    }
}

pub fn export_static_data(
    static_data: &crate::algebraic_semantics::StaticAlgebraicDeclarationInfo,
    types: &TypeExportContext<'_>,
) -> Result<StaticAlgebraicDeclarationV1, ArtifactError> {
    Ok(StaticAlgebraicDeclarationV1 {
        domain: types.domain(static_data.domain)?,
        constructors: static_data.constructors.iter().map(|&c| types.constructor(c)).collect::<Result<Vec<_>, _>>()?,
    })
}

pub fn export_case_environment(env: &CaseTypeEnvironment, types: &TypeExportContext<'_>) -> Result<CaseEnvironmentV1, ArtifactError> {
    let mut bindings = Vec::with_capacity(env.bindings.len());
    for (&param, &ty) in &env.bindings {
        bindings.push(CaseBindingV1 {
            parameter: types.parameter(param)?,
            ty: types.ty(ty)?,
        });
    }
    bindings.sort_by_key(|b| b.parameter.0);

    let equalities = env.equalities.iter().map(|eq| export_constraint(eq, types)).collect::<Result<Vec<_>, _>>()?;

    Ok(CaseEnvironmentV1 { bindings, equalities })
}

pub fn export_data_component(comp: &DataComponentSemantic, types: &TypeExportContext<'_>) -> Result<DataComponentSemanticV1, ArtifactError> {
    Ok(DataComponentSemanticV1 {
        local_name: comp.local_name.clone(),
        external_label: comp.external_label.clone(),
        declared_type: export_declared_type_fact(&comp.declared_type, types)?,
    })
}

pub fn export_data_constructor_parameter(param: &DataConstructorParameter, types: &TypeExportContext<'_>) -> Result<DataConstructorParameterV1, ArtifactError> {
    Ok(DataConstructorParameterV1 {
        external_label: param.external_label.clone(),
        local_name: param.local_name.clone(),
        declared_type: export_declared_type_fact(&param.declared_type, types)?,
    })
}

pub fn export_shape_contribution(contribution: &DataProductContribution, types: &TypeExportContext<'_>) -> Result<DataProductContributionV1, ArtifactError> {
    Ok(match contribution {
        DataProductContribution::Component(comp) => DataProductContributionV1::Component {
            component: export_data_component(comp, types)?,
        },
        DataProductContribution::Expansion(exp) => DataProductContributionV1::Expansion {
            mode: export_expansion_mode(exp.mode),
            operand: export_declared_type_fact(&exp.operand, types)?,
        },
    })
}

pub fn export_variant_field(field: &VariantFieldSemantic, types: &TypeExportContext<'_>) -> Result<VariantFieldV1, ArtifactError> {
    Ok(VariantFieldV1 {
        local_name: field.local_name.clone(),
        external_label: field.external_label.clone(),
        declared_type: export_declared_type_fact(&field.declared_type, types)?,
    })
}

pub fn export_variant_constructor_parameter(
    param: &crate::enum_semantics::VariantConstructorParameter,
    types: &TypeExportContext<'_>,
) -> Result<VariantConstructorParameterV1, ArtifactError> {
    Ok(VariantConstructorParameterV1 {
        external_label: param.external_label.clone(),
        local_name: param.local_name.clone(),
        declared_type: export_declared_type_fact(&param.declared_type, types)?,
    })
}

pub fn export_variant_visibility(v: &VariantVisibility) -> VariantVisibilityV1 {
    VariantVisibilityV1 {
        name: export_visibility(v.name),
        construct: export_visibility(v.construct),
        payload: export_visibility(v.payload),
    }
}

/// Registers roots required by structural primary contracts into `TypeExportContext`
/// prior to graph closure.
pub fn register_structural_primary_roots(
    types: &mut TypeExportContext<'_>,
    data_table: &DataSemanticTable,
    enum_table: &EnumSemanticTable,
    declarations: &DeclarationTypeTable,
    hierarchy: &MapTypeHierarchy,
    type_aliases: &TypeAliasTable,
) -> Result<(), ArtifactError> {
    register_structural_primary_roots_scoped(
        types,
        &super::projection::ArtifactProjectionScope::whole_image(),
        data_table,
        enum_table,
        declarations,
        hierarchy,
        type_aliases,
    )
}

/// Registers structural primary roots for exactly the declarations and variants `scope` owns.
///
/// A dependency-owned declaration referenced by an owned row (a superclass, a
/// field type) is not rooted here; it enters the closure only as structure.
pub fn register_structural_primary_roots_scoped(
    types: &mut TypeExportContext<'_>,
    scope: &super::projection::ArtifactProjectionScope,
    data_table: &DataSemanticTable,
    enum_table: &EnumSemanticTable,
    declarations: &DeclarationTypeTable,
    hierarchy: &MapTypeHierarchy,
    type_aliases: &TypeAliasTable,
) -> Result<(), ArtifactError> {
    let lineage = types.expected_lineage();

    for (decl_id, info) in declarations.iter() {
        if !scope.owns_declaration(decl_id) {
            continue;
        }
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::DeclarationShell,
            owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(decl_id, types.identity_context())),
            product_subkey: 0,
        };
        types.register_type_root(lineage, key, info.form)?;

        // DeclarationTypeInfo retains the canonical class-object form beside
        // the source-facing declaration form. Preserve it in the portable
        // type prefix so import can relocate it without extending the frozen
        // store through an unbudgeted local interning mutation.
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::DeclarationShell,
            owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(decl_id, types.identity_context())),
            product_subkey: 1,
        };
        if let Some(class_object_type) = info.class_object_type {
            types.register_type_root(lineage, key, class_object_type)?;
        }
    }

    for (decl_id, info) in type_aliases.iter() {
        if !scope.owns_declaration(decl_id) {
            continue;
        }
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::HierarchyAndAlias,
            owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(decl_id, types.identity_context())),
            product_subkey: 0,
        };
        types.register_type_root(lineage, key, info.form)?;
    }

    for (decl_id, _) in hierarchy.iter_superclasses() {
        if !scope.owns_declaration(decl_id) {
            continue;
        }
        if let Some(template) = hierarchy.supertype_template(decl_id) {
            let key = CanonicalTypeRootKey {
                family_tag: CanonicalRootFamilyTag::HierarchyAndAlias,
                owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(decl_id, types.identity_context())),
                product_subkey: 1,
            };
            types.register_type_root(lineage, key, template.supertype)?;
        }
    }

    for (decl_id, info) in data_table.data_decls.iter() {
        if !scope.owns_declaration(decl_id) {
            continue;
        }
        let owner = StableOwnerRef::Declaration(to_stable_declaration_with_context(decl_id, types.identity_context()));
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::DataContract,
            owner,
            product_subkey: 0,
        };
        types.register_type_root(lineage, key, info.root_form)?;
    }

    for (decl_id, info) in enum_table.enums.iter() {
        if !scope.owns_declaration(decl_id) {
            continue;
        }
        let owner = StableOwnerRef::Declaration(to_stable_declaration_with_context(decl_id, types.identity_context()));
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::EnumContract,
            owner: owner.clone(),
            product_subkey: 0,
        };
        types.register_type_root(lineage, key, info.root_form)?;
        for (index, variant_id) in info.variants.iter().enumerate() {
            if let Some(variant) = enum_table.variant_info(variant_id) {
                let key_variant = CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::EnumContract,
                    owner: owner.clone(),
                    product_subkey: (1 + 2 * index) as u32,
                };
                types.register_variant_root(lineage, key_variant, variant.type_handle)?;
                let key_type = CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::EnumContract,
                    owner: owner.clone(),
                    product_subkey: (2 + 2 * index) as u32,
                };
                types.register_type_root(lineage, key_type, variant.exact_case_template)?;
            }
        }
    }

    for (var_id, info) in enum_table.variants.iter() {
        if !scope.owns_variant(var_id) {
            continue;
        }
        let owner = StableOwnerRef::Variant(to_stable_variant_with_context(var_id, types.identity_context()));
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::VariantContract,
            owner,
            product_subkey: 0,
        };
        types.register_variant_root(lineage, key, info.type_handle)?;
    }

    Ok(())
}

#[cfg(test)]
mod structural_type_roots_tests {
    use super::*;
    use crate::declarations::NominalDeclarationHeader;
    use crate::identity::{DeclarationId, ModuleId};
    use crate::types::store::TypeStore;

    #[test]
    fn portable_unions_and_generic_constraints_ignore_native_allocation_order() {
        fn fixture(reverse: bool) -> (telos_compiler_artifact::semantic::type_store::TypeGraphV1, GenericSignatureV1) {
            let projects = telos_modules::ProjectUniverse::new();
            let mut store = TypeStore::new();
            let a_owner = DeclarationId::new(ModuleId::universe_root(), "OrderA".into());
            let b_owner = DeclarationId::new(ModuleId::universe_root(), "OrderB".into());
            let (a, b) = if reverse {
                let b = store.nominal_type(b_owner.clone());
                (store.nominal_type(a_owner.clone()), b)
            } else {
                let a = store.nominal_type(a_owner.clone());
                (a, store.nominal_type(b_owner.clone()))
            };
            let union = store.union(&[a, b]);
            let mut constraints = vec![
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(if reverse { b } else { a }),
                    right: TypeTerm::Canonical(if reverse { a } else { b }),
                },
                GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(a),
                    upper: TypeTerm::Canonical(b),
                },
            ];
            if reverse {
                constraints.reverse();
            }
            // Export retains signature constraint order (generic evidence slot layout), so
            // conjunction order is canonicalized where signatures are produced. Model that here.
            constraints.sort_by(|left, right| crate::types::annotation::portable_constraint_cmp(&store, left, right));
            let shapes = constraints
                .iter()
                .map(|constraint| crate::types::annotation::generic_constraint_shape(&store, constraint))
                .collect::<Vec<_>>();
            let signature = GenericSignature::with_constraints(TypeParameterOwner::Declaration(a_owner.clone()), Box::new([]), constraints.into_boxed_slice())
                .with_constraint_shapes(shapes.into_boxed_slice());
            let mut roots = TypeExportContext::new(&store, crate::metadata::stable_identity::StableIdentityContext::new(&projects));
            for (owner, ty, subkey) in [(&a_owner, a, 0), (&b_owner, b, 0), (&a_owner, union, 1)] {
                let key = CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::DeclarationShell,
                    owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(owner, roots.identity_context())),
                    product_subkey: subkey,
                };
                roots.register_type_root(roots.expected_lineage(), key, ty).unwrap();
            }
            roots.close_graph(&store, &ValidationLimits::default()).unwrap();
            (
                roots.project_graph(&store, &ValidationLimits::default()).unwrap(),
                export_generic_signature(&signature, &roots).unwrap(),
            )
        }
        let cold = fixture(false);
        let reordered = fixture(true);
        assert_eq!(cold.0, reordered.0, "portable union members ignore native allocation order");
        assert_eq!(cold.1, reordered.1, "conjunction order and equality orientation are portable");
    }

    #[test]
    fn portable_root_only_union_and_intersection_ignore_native_allocation_order() {
        fn fixture(reverse: bool, intersection: bool) -> telos_compiler_artifact::semantic::type_store::TypeGraphV1 {
            let projects = telos_modules::ProjectUniverse::new();
            let mut store = TypeStore::new();
            let root_owner = DeclarationId::new(ModuleId::universe_root(), "AlgebraRoot".into());
            let a_owner = DeclarationId::new(ModuleId::universe_root(), "OrderA".into());
            let b_owner = DeclarationId::new(ModuleId::universe_root(), "OrderB".into());
            let (a, b) = if reverse {
                let b = store.nominal_type(b_owner);
                (store.nominal_type(a_owner), b)
            } else {
                let a = store.nominal_type(a_owner);
                (a, store.nominal_type(b_owner))
            };
            let algebra = if intersection { store.intersection(&[a, b]) } else { store.union(&[a, b]) };
            let mut roots = TypeExportContext::new(&store, crate::metadata::stable_identity::StableIdentityContext::new(&projects));
            let key = CanonicalTypeRootKey {
                family_tag: CanonicalRootFamilyTag::DeclarationShell,
                owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(&root_owner, roots.identity_context())),
                product_subkey: u32::from(intersection),
            };
            roots.register_type_root(roots.expected_lineage(), key, algebra).unwrap();
            roots.close_graph(&store, &ValidationLimits::default()).unwrap();
            roots.project_graph(&store, &ValidationLimits::default()).unwrap()
        }

        assert_eq!(
            fixture(false, false),
            fixture(true, false),
            "root-only union export must not depend on native member allocation order"
        );
        assert_eq!(
            fixture(false, true),
            fixture(true, true),
            "root-only intersection export must not depend on native member allocation order"
        );
    }

    #[test]
    fn declaration_shell_roots_retain_class_object_types_in_the_frozen_prefix() {
        let limits = ValidationLimits::default();
        let declaration = DeclarationId::new(ModuleId::universe_root(), "ArtifactShellRoot".into());
        let mut source_store = TypeStore::new();
        let header = NominalDeclarationHeader::from_signature(&mut source_store, declaration.clone(), None);
        let class_object_type = header.class_object_type;
        let mut declarations = DeclarationTypeTable::new();
        declarations.insert(header.into_type_info(None));

        let artifact_identity_projects_1 = telos_modules::ProjectUniverse::new();
        let mut roots = TypeExportContext::new(
            &source_store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_1),
        );
        register_structural_primary_roots(
            &mut roots,
            &DataSemanticTable::new(),
            &EnumSemanticTable::new(),
            &declarations,
            &MapTypeHierarchy::new(),
            &TypeAliasTable::new(),
        )
        .expect("register structural roots");
        roots.close_graph(&source_store, &limits).expect("close type roots");
        roots.ty(class_object_type).expect("class-object type is part of the portable graph");

        let graph = roots.project_graph(&source_store, &limits).expect("project type graph");
        let (imported_store, _) = TypeStore::import_type_graph(&graph, &limits).expect("import frozen type prefix");
        assert!(
            imported_store.class_object_type_id(&declaration).is_some(),
            "the frozen prefix must contain the class-object form used by declaration-shell import"
        );
    }
}

/// Projects all structural primary contracts into a bounded, deterministic wire DTO.
pub fn export_structural_primary_contracts(
    types: &TypeExportContext<'_>,
    data_table: &DataSemanticTable,
    enum_table: &EnumSemanticTable,
    declarations: &DeclarationTypeTable,
    hierarchy: &MapTypeHierarchy,
    type_aliases: &TypeAliasTable,
    limits: &ValidationLimits,
) -> Result<StructuralPrimaryContractsV1, ArtifactError> {
    export_structural_primary_contracts_scoped(
        types,
        &super::projection::ArtifactProjectionScope::whole_image(),
        data_table,
        enum_table,
        declarations,
        hierarchy,
        type_aliases,
        limits,
    )
}

/// Exports structural primary contracts for exactly the declarations `scope` owns.
///
/// References to dependency-owned declarations (superclasses, component types)
/// survive as stable references; their contracts are not re-exported.
#[allow(clippy::too_many_arguments)]
pub fn export_structural_primary_contracts_scoped(
    types: &TypeExportContext<'_>,
    scope: &super::projection::ArtifactProjectionScope,
    data_table: &DataSemanticTable,
    enum_table: &EnumSemanticTable,
    declarations: &DeclarationTypeTable,
    hierarchy: &MapTypeHierarchy,
    type_aliases: &TypeAliasTable,
    limits: &ValidationLimits,
) -> Result<StructuralPrimaryContractsV1, ArtifactError> {
    let mut declaration_shells = Vec::new();
    let mut sorted_declarations = declarations.iter().filter(|(id, _)| scope.owns_declaration(id)).collect::<Vec<_>>();
    sorted_declarations.sort_by(|a, b| a.0.cmp(b.0));

    let mut generic_signatures = Vec::new();

    for (decl_id, info) in sorted_declarations {
        let declaration = to_stable_declaration_with_context(decl_id, types.identity_context());
        let self_type = types.ty(info.form)?;
        let parameters = if let Some(sig) = &info.generic_signature {
            sig.parameters.iter().map(|&p| types.parameter(p)).collect::<Result<Vec<_>, _>>()?
        } else {
            Vec::new()
        };
        declaration_shells.push(DeclarationShellV1 {
            declaration,
            self_type,
            parameters,
        });

        if let Some(sig) = &info.generic_signature {
            generic_signatures.push(export_generic_signature(sig, types)?);
        }
    }

    let mut hierarchy_and_aliases = Vec::new();
    let mut seen_hierarchy = BTreeSet::new();

    let mut superclasses = hierarchy.iter_superclasses().filter(|(id, _)| scope.owns_declaration(id)).collect::<Vec<_>>();
    superclasses.sort_by(|a, b| a.0.cmp(b.0));

    for (class_id, super_id) in superclasses {
        seen_hierarchy.insert(class_id.clone());
        let declaration = to_stable_declaration_with_context(class_id, types.identity_context());
        let superclass = Some(to_stable_declaration_with_context(super_id, types.identity_context()));
        let aliased_type = type_aliases.get(class_id).map(|a| types.ty(a.form)).transpose()?;
        hierarchy_and_aliases.push(HierarchyAndAliasV1 {
            declaration,
            superclass,
            aliased_type,
        });
    }

    let mut aliases = type_aliases.iter().filter(|(id, _)| scope.owns_declaration(id)).collect::<Vec<_>>();
    aliases.sort_by(|a, b| a.0.cmp(b.0));

    for (alias_id, info) in aliases {
        if seen_hierarchy.contains(alias_id) {
            continue;
        }
        let declaration = to_stable_declaration_with_context(alias_id, types.identity_context());
        let aliased_type = Some(types.ty(info.form)?);
        hierarchy_and_aliases.push(HierarchyAndAliasV1 {
            declaration,
            superclass: None,
            aliased_type,
        });
    }

    let mut data_contracts = Vec::new();
    let mut data_decls = data_table.data_decls.iter().filter(|(id, _)| scope.owns_declaration(id)).collect::<Vec<_>>();
    data_decls.sort_by(|a, b| a.0.cmp(b.0));

    for (_, info) in data_decls {
        let owner = to_stable_declaration_with_context(&info.owner, types.identity_context());
        let root_form = types.ty(info.root_form)?;
        let generic_signature = info.generic_signature.as_ref().map(|s| export_generic_signature(s, types)).transpose()?;
        let static_data = info.static_data.as_ref().map(|s| export_static_data(s, types)).transpose()?;
        let shape = export_data_shape(info.shape);
        let components = info.components.iter().map(|c| export_data_component(c, types)).collect::<Result<Vec<_>, _>>()?;
        let constructor_visibility = export_visibility(info.constructor.visibility);
        let constructor_parameters = info
            .constructor
            .parameters
            .iter()
            .map(|p| export_data_constructor_parameter(p, types))
            .collect::<Result<Vec<_>, _>>()?;
        let constructor_result_type = types.ty(info.constructor.result_type_template)?;
        let shape_contributions = info
            .shape_template
            .contributions
            .iter()
            .map(|c| export_shape_contribution(c, types))
            .collect::<Result<Vec<_>, _>>()?;

        data_contracts.push(DataInfoV1 {
            owner,
            root_form,
            generic_signature,
            static_data,
            shape,
            components,
            constructor_visibility,
            constructor_parameters,
            constructor_result_type,
            shape_contributions,
        });
    }

    let mut enum_contracts = Vec::new();
    let mut enums = enum_table.enums.iter().filter(|(id, _)| scope.owns_declaration(id)).collect::<Vec<_>>();
    enums.sort_by(|a, b| a.0.cmp(b.0));

    let mut variant_contracts = Vec::new();

    for (_, info) in enums {
        let owner = to_stable_declaration_with_context(&info.owner, types.identity_context());
        let root_form = types.ty(info.root_form)?;
        let generic_signature = info.generic_signature.as_ref().map(|s| export_generic_signature(s, types)).transpose()?;
        let static_data = info.static_data.as_ref().map(|s| export_static_data(s, types)).transpose()?;
        let default_result_type = types.ty(info.default_result_type)?;
        let variants = info
            .variants
            .iter()
            .map(|value| to_stable_variant_with_context(value, types.identity_context()))
            .collect();

        for variant_id in info.variants.iter() {
            let Some(var_info) = enum_table.variant_info(variant_id) else {
                return Err(referential(format!("missing variant info for {:?}", variant_id)));
            };
            let variant = to_stable_variant_with_context(&var_info.id, types.identity_context());
            let variant_type = types.variant(var_info.type_handle)?;
            let shape = export_variant_shape(var_info.shape);
            let payload_kind = export_payload_kind(var_info.payload_kind);
            let fields = var_info.fields.iter().map(|f| export_variant_field(f, types)).collect::<Result<Vec<_>, _>>()?;
            let result_type = types.ty(var_info.result_type_template)?;
            let exact_case_type = types.ty(var_info.exact_case_template)?;
            let case_environment = export_case_environment(&var_info.case_environment, types)?;
            let constructor = var_info
                .constructor
                .as_ref()
                .map(|c| -> Result<VariantConstructorV1, ArtifactError> {
                    let c_sig = c.generic_signature.as_ref().map(|s| export_generic_signature(s, types)).transpose()?;
                    let params = c
                        .parameters
                        .iter()
                        .map(|p| export_variant_constructor_parameter(p, types))
                        .collect::<Result<Vec<_>, _>>()?;
                    let res_ty = types.ty(c.result_type_template)?;
                    let case_ty = types.ty(c.exact_case_template)?;
                    Ok(VariantConstructorV1 {
                        generic_signature: c_sig,
                        parameters: params,
                        result_type: res_ty,
                        exact_case_type: case_ty,
                    })
                })
                .transpose()?;
            let visibility = export_variant_visibility(&var_info.visibility);

            variant_contracts.push(VariantInfoV1 {
                variant,
                variant_type,
                shape,
                payload_kind,
                fields,
                result_type,
                exact_case_type,
                case_environment,
                constructor,
                visibility,
            });
        }

        enum_contracts.push(EnumInfoV1 {
            owner,
            root_form,
            generic_signature,
            static_data,
            default_result_type,
            variants,
        });
    }

    let contracts = StructuralPrimaryContractsV1 {
        declaration_shells,
        hierarchy_and_aliases,
        generic_signatures,
        data_contracts,
        enum_contracts,
        variant_contracts,
    };
    contracts.validate(limits)?;
    Ok(contracts)
}

use crate::artifact::query::validate_query_image_closure_with_allocation_budget;
use crate::artifact::validate::compute_witness_layout_fingerprint;
use crate::canonical_image::{CanonicalDependencyFingerprints, CanonicalSemanticQueryImage};
use crate::enum_requirements::{CaseRequirementStatus, EnumRequirement, EnumRequirementTable};
use crate::snapshot::SemanticSnapshot;
use crate::static_value::StaticExportContext;
use std::collections::BTreeMap;
use telos_compiler_artifact::query::{
    DependencyEvidenceEntryV2, LegacyPortableQueryKeyV1, PortableQueryKindV1, QueryImageV2, QueryProductRefV2, QueryRootEntryV2,
};
use telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1;
use telos_compiler_artifact::semantic::world::{
    AssociatedFamilyIdentityV1, AssociatedFamilyKindV1, AssociatedFamilyRecordV1, AssociatedMemberV1, AssociatedStaticDomainRecordV1,
    AssociatedSurfaceRecordV1, AssociatedValueDenotationV1, BehavioralFamilyDenotationV1, BehavioralFamilySpecV1, CallableAnalysisRecordV1,
    CallableAnalysisSourceOwnerV1, CallableAnalysisStatusV1, CallableAssociatedTypeRequirementIdentityV1, CallableBindingAssumptionBasisV1,
    CallableBindingAuthorityV1, CallableBindingConsistencyV1, CallableBindingContractOriginV1, CallableBindingRowV1, CallableBlockReasonV1,
    CallableBudgetKindV1, CallableBudgetReportV1, CallableCallSpecializationV1, CallableCausalInvalidityV1, CallableDefinitionBodyProvenanceV1,
    CallableDefinitionOriginV1, CallableDefinitionRecordV1, CallableExpressionRowV1, CallableExpressionStatusV1, CallableGeneratedBindingReasonV1,
    CallableInitializationStateV1, CallableParameterIdentityV1, CallableParameterV1 as PortableCallableParameter, CallableRefutationReasonV1,
    CallableRequirementIdentityV1, CallableSignatureRecordV1, CallableStaticArgumentBindingV1, CallableSuppressionCauseV1, CapturedAssociatedMemberV1,
    CapturedBehavioralMemberV1, CaseRequirementResultV1, CaseRequirementStatusV1, CaseTraitOperatorV1, ConditionalDispatchSelectionV1, ConformanceHeadRecordV1,
    ConformanceTargetV1, ConstructorInitializationRecordV2, ConstructorParamFieldV1, CoveringImplParameterBindingV1, CoveringImplSubstitutionV1,
    DeclarationSurfaceRecordV1, EffectSpecV1, EnumRequirementOwnerV1, EnumRequirementRecordV1, EnumRequirementSourceV1, EvidenceOriginV1, EvidenceSetV1,
    EvidenceStatusV1, ExactSelectorV1, FamilyOperationShapeV1, FieldSignatureV1, ImplementationKindV1, InherentBodyContextV1, InheritedRequirementContractV1,
    IntrinsicTypeOperationV1, InvocationTargetV1, LabeledParameterSpecV1, NativeEffectV1, NativeLifecycleSpecV1, NativeSurfaceIdV2, ParameterContractV1,
    ParameterTupleSpecV1, RaisesSpecV1, RestParameterSpecV1, RestValueContractV1, ReturnContractValidationV1, ReturnFlowV1, SelectorKindPatternV1,
    SelectorKindV1, SelectorPatternSpecV1, SelectorSlotV1, SemanticDenotationV1, SemanticWorldV3, StaticCallContractV1, StoredPropertyBackingOriginV1,
    StoredPropertyFactV1, TraitAssociatedTypeRequirementV1, TraitRequirementOriginV1, TraitSurfaceMemberV1, TraitSurfaceRecordV1, TypeExprSpecV1,
    TypeKnowledgeV1, TypeMemberDeclarationRecordV1, TypeMemberDomainV1, TypeMemberImplementationV1, TypeMemberParameterV1, WitnessPlanV1,
};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::identity::{StableAssociatedStaticDomainDeclarationRef, StableCallableRef};

fn export_callable_analysis_status(status: crate::checker::analysis::CallableAnalysisStatus) -> Result<CallableAnalysisStatusV1, ArtifactError> {
    Ok(match status {
        crate::checker::analysis::CallableAnalysisStatus::Complete => CallableAnalysisStatusV1::Complete,
        crate::checker::analysis::CallableAnalysisStatus::Partial => CallableAnalysisStatusV1::Partial,
        crate::checker::analysis::CallableAnalysisStatus::Blocked => CallableAnalysisStatusV1::Blocked,
        crate::checker::analysis::CallableAnalysisStatus::Cancelled => CallableAnalysisStatusV1::Cancelled,
        crate::checker::analysis::CallableAnalysisStatus::BudgetExceeded => CallableAnalysisStatusV1::BudgetExceeded,
        crate::checker::analysis::CallableAnalysisStatus::InternalFailure(_) => {
            return Err(referential("internal callable-analysis incidents have no portable artifact identity"));
        }
    })
}

#[derive(Clone, Debug)]
enum CallableBindingSourceAuthority {
    Source {
        site: crate::identity::SourceSiteId,
        range: telos_common::range::SourceRange,
    },
    GeneratedReceiver,
}

fn export_binding_authority(
    origin: &crate::checker::analysis::CallableBindingOrigin,
    source: Option<&CallableBindingSourceAuthority>,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<CallableBindingAuthorityV1, ArtifactError> {
    use crate::identity::SourceOwner;

    match (origin, source) {
        (crate::checker::analysis::CallableBindingOrigin::BodyLocal, Some(CallableBindingSourceAuthority::Source { site, range })) => {
            let site_owner = match &site.owner {
                SourceOwner::Module(module) => CallableAnalysisSourceOwnerV1::Module {
                    module: to_stable_module_with_context(module, identity),
                },
                SourceOwner::Callable(callable) => CallableAnalysisSourceOwnerV1::Callable {
                    callable: to_stable_callable_with_context(callable, identity),
                },
            };
            Ok(CallableBindingAuthorityV1::BodyLocalSource {
                site_owner,
                site_local: site.local.0,
                declaration_range: telos_compiler_artifact::module_world::SpanV1 {
                    start: u64::try_from(range.start).map_err(|_| referential("binding declaration start exceeds portable range"))?,
                    end: u64::try_from(range.end).map_err(|_| referential("binding declaration end exceeds portable range"))?,
                },
            })
        }
        (crate::checker::analysis::CallableBindingOrigin::BodyLocal, Some(CallableBindingSourceAuthority::GeneratedReceiver)) => {
            Ok(CallableBindingAuthorityV1::BodyLocalGenerated {
                reason: CallableGeneratedBindingReasonV1::ImplicitReceiver,
            })
        }
        (crate::checker::analysis::CallableBindingOrigin::BodyLocal, None) => {
            Err(referential("callable body-local binding lacks exact source or generated authority"))
        }
        (crate::checker::analysis::CallableBindingOrigin::ModuleValue { symbol, import }, None) => Ok(CallableBindingAuthorityV1::ModuleValue {
            module: to_stable_module_with_context(&symbol.module, identity),
            name: symbol.name.to_string(),
            import_binding: import.map(|id| id.0),
        }),
        (crate::checker::analysis::CallableBindingOrigin::ModuleValue { .. }, Some(_)) => {
            Err(referential("module-value binding cannot acquire callable-local source authority"))
        }
    }
}

fn export_binding_budget(report: &crate::types::outcome::BudgetReport) -> CallableBudgetReportV1 {
    CallableBudgetReportV1 {
        kind: match report.kind {
            crate::types::outcome::BudgetKind::Steps => CallableBudgetKindV1::Steps,
            crate::types::outcome::BudgetKind::RelationPairs => CallableBudgetKindV1::RelationPairs,
            crate::types::outcome::BudgetKind::SccIterations => CallableBudgetKindV1::SccIterations,
            crate::types::outcome::BudgetKind::TypeDepth => CallableBudgetKindV1::TypeDepth,
            crate::types::outcome::BudgetKind::DiagnosticNotes => CallableBudgetKindV1::DiagnosticNotes,
            crate::types::outcome::BudgetKind::ResidualNodes => CallableBudgetKindV1::ResidualNodes,
            crate::types::outcome::BudgetKind::StaticFuel => CallableBudgetKindV1::StaticFuel,
            crate::types::outcome::BudgetKind::StaticSemanticBytes => CallableBudgetKindV1::StaticSemanticBytes,
            crate::types::outcome::BudgetKind::StaticCallDepth => CallableBudgetKindV1::StaticCallDepth,
        },
        limit: report.limit,
        used: report.used,
    }
}

fn export_callable_block_reason(reason: &crate::types::outcome::BlockReason, types: &TypeExportContext<'_>) -> Result<CallableBlockReasonV1, ArtifactError> {
    use crate::types::outcome::BlockReason;
    Ok(match reason {
        BlockReason::UnknownType(reason) => CallableBlockReasonV1::UnknownType {
            reason: export_unknown_reason(reason),
        },
        BlockReason::UnresolvedDependency(module) => CallableBlockReasonV1::UnresolvedDependency {
            project_source: module
                .project
                .source
                .0
                .to_str()
                .ok_or_else(|| referential("unresolved dependency project path is not portable UTF-8"))?
                .into(),
            module_path: module.path.components().iter().map(|part| part.to_string().into_boxed_str()).collect(),
        },
        BlockReason::InvalidAnnotation(code) => CallableBlockReasonV1::InvalidAnnotation {
            diagnostic_code: code.as_str().into(),
        },
        BlockReason::RecursiveFixpoint => CallableBlockReasonV1::RecursiveFixpoint,
        BlockReason::InferenceDidNotConverge => CallableBlockReasonV1::InferenceDidNotConverge,
        BlockReason::OpaqueNative(message) => CallableBlockReasonV1::OpaqueNative { message: message.clone() },
        BlockReason::ReflectionBoundary => CallableBlockReasonV1::ReflectionBoundary,
        BlockReason::UnavailableSemanticOwner(owner) => CallableBlockReasonV1::UnavailableSemanticOwner {
            owner: export_callable_query_owner(owner, types)?,
        },
        BlockReason::BudgetExceeded(report) => CallableBlockReasonV1::BudgetExceeded {
            report: export_binding_budget(report),
        },
        BlockReason::SuppressedDependency => CallableBlockReasonV1::SuppressedDependency,
    })
}

fn export_callable_expression_status(
    status: &crate::checker::analysis::AnalysisStatus,
    ordinals: &CallableAnalysisOrdinalMap,
    types: &TypeExportContext<'_>,
) -> Result<CallableExpressionStatusV1, ArtifactError> {
    use crate::checker::analysis::AnalysisStatus;

    Ok(match status {
        AnalysisStatus::Ready => CallableExpressionStatusV1::Ready,
        AnalysisStatus::Invalid(cause) => CallableExpressionStatusV1::Invalid {
            cause: *ordinals
                .diagnostic_causes
                .get(cause)
                .ok_or_else(|| referential("callable expression status references an absent diagnostic cause"))?,
        },
        AnalysisStatus::Suppressed(crate::checker::causal::SuppressionCause::One(cause)) => CallableExpressionStatusV1::Suppressed {
            cause: CallableSuppressionCauseV1::One {
                cause: *ordinals
                    .diagnostic_causes
                    .get(cause)
                    .ok_or_else(|| referential("callable expression suppression references an absent diagnostic cause"))?,
            },
        },
        AnalysisStatus::Suppressed(crate::checker::causal::SuppressionCause::Multiple) => CallableExpressionStatusV1::Suppressed {
            cause: CallableSuppressionCauseV1::Multiple,
        },
        AnalysisStatus::Blocked(reason) => CallableExpressionStatusV1::Blocked {
            reason: export_callable_block_reason(reason, types)?,
        },
        AnalysisStatus::DynamicBoundary(reason) => CallableExpressionStatusV1::DynamicBoundary {
            reason: export_dynamic_reason(reason),
        },
        AnalysisStatus::Cancelled => CallableExpressionStatusV1::Cancelled,
        AnalysisStatus::BudgetExceeded(report) => CallableExpressionStatusV1::BudgetExceeded {
            report: export_binding_budget(report),
        },
        AnalysisStatus::InternalFailure(_) => return Err(referential("expression internal incident has no canonical artifact owner")),
    })
}

pub(super) fn export_generic_conformance_key(
    key: &crate::generic_evidence::GenericConformanceKey,
    types: &TypeExportContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::GenericConformanceKeyV1, ArtifactError> {
    Ok(telos_compiler_artifact::semantic::world::GenericConformanceKeyV1 {
        subject: export_type_term(&key.subject, types)?,
        trait_ref: export_trait_ref_identity(&key.trait_ref, types)?,
    })
}

fn export_callable_requirement_identity(
    requirement: &crate::traits::TraitRequirementId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> telos_compiler_artifact::semantic::world::CallableRequirementIdentityV1 {
    telos_compiler_artifact::semantic::world::CallableRequirementIdentityV1 {
        owner: to_stable_declaration_with_context(&requirement.owner, identity),
        selector: requirement.selector.encode().into_boxed_str(),
        side: match requirement.side {
            crate::identity::DispatchSide::Instance => 0,
            crate::identity::DispatchSide::Class => 1,
        },
    }
}

fn export_checked_case_operator(operator: crate::checker::analysis::CaseTraitOperator) -> CaseTraitOperatorV1 {
    use crate::checker::analysis::CaseTraitOperator;
    match operator {
        CaseTraitOperator::LessThan => CaseTraitOperatorV1::LessThan,
        CaseTraitOperator::LessThanOrEqual => CaseTraitOperatorV1::LessThanOrEqual,
        CaseTraitOperator::GreaterThan => CaseTraitOperatorV1::GreaterThan,
        CaseTraitOperator::GreaterThanOrEqual => CaseTraitOperatorV1::GreaterThanOrEqual,
        CaseTraitOperator::Compare => CaseTraitOperatorV1::Compare,
        CaseTraitOperator::Equal => CaseTraitOperatorV1::Equal,
    }
}

fn export_callable_case_operators(
    analysis: &crate::checker::analysis::CallableAnalysis,
    ordinals: &CallableAnalysisOrdinalMap,
) -> Result<Vec<telos_compiler_artifact::semantic::world::CallableCheckedCaseOperatorV1>, ArtifactError> {
    use telos_compiler_artifact::semantic::world::CallableCheckedCaseOperatorV1;
    let mut rows = Vec::new();
    for (id, expression) in &analysis.expressions {
        let Some(operator) = expression.checked_case_operator else { continue };
        if !expression.status.is_ready() || expression.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean {
            continue;
        }
        if expression.id != *id {
            return Err(referential("checked case operator has mismatched expression identity"));
        }
        let ordinal = ordinals
            .expressions
            .get(id)
            .copied()
            .ok_or_else(|| referential("checked case operator references an expression outside its callable"))?;
        rows.push(CallableCheckedCaseOperatorV1 {
            expression: ordinal,
            operator: export_checked_case_operator(operator),
        });
    }
    rows.sort_unstable_by_key(|row| row.expression);
    Ok(rows)
}

fn export_callable_checked_case_calls(
    analysis: &crate::checker::analysis::CallableAnalysis,
    ordinals: &CallableAnalysisOrdinalMap,
    types: &TypeExportContext<'_>,
) -> Result<
    (
        Vec<telos_compiler_artifact::semantic::world::CallableCheckedCaseCallTransferV1>,
        Vec<telos_compiler_artifact::semantic::world::CallableCheckedCaseResultBindingV1>,
    ),
    ArtifactError,
> {
    use telos_compiler_artifact::semantic::world::{CallableCheckedCaseCallArgumentV1, CallableCheckedCaseCallTransferV1, CallableCheckedCaseResultBindingV1};
    let expression_ordinal = |id: &crate::identity::ExpressionId| {
        ordinals
            .expressions
            .get(id)
            .copied()
            .ok_or_else(|| referential("checked case call references an expression outside its callable"))
    };
    let mut producer_expressions = BTreeSet::new();
    let mut result_bindings = BTreeSet::new();
    for (operation_id, operation) in analysis.expressions.iter() {
        let Some(dispatch) = operation.case_trait_dispatch.as_deref() else { continue };
        if operation.id != *operation_id {
            return Err(referential("case-trait operation map key disagrees with its expression identity"));
        }
        for operand_id in [dispatch.left_expression, dispatch.right_expression] {
            let operand = analysis
                .expressions
                .get(&operand_id)
                .ok_or_else(|| referential("case-trait certificate references an absent operand expression"))?;
            if let Some(transfer) = &operand.checked_case_call_transfer {
                if transfer.match_expression != dispatch.match_expression
                    || transfer.arm_index != dispatch.arm_index
                    || transfer.variant != dispatch.variant
                    || transfer.constructor_parameter != dispatch.constructor_parameter
                {
                    return Err(referential("checked case call operand disagrees with its exact case certificate"));
                }
                producer_expressions.insert(operand_id);
            }
            let Some(binding_id) = operand.binding_read else { continue };
            let Some(result) = analysis.checked_case_result_bindings.get(&binding_id) else {
                continue;
            };
            if result.binding != binding_id
                || result.match_expression != dispatch.match_expression
                || result.arm_index != dispatch.arm_index
                || result.variant != dispatch.variant
                || result.constructor_parameter != dispatch.constructor_parameter
            {
                return Err(referential("checked case result binding disagrees with its exact case certificate"));
            }
            let producer = analysis
                .expressions
                .get(&result.producer)
                .ok_or_else(|| referential("checked case result binding references an absent producer expression"))?;
            let Some(transfer) = &producer.checked_case_call_transfer else {
                return Err(referential("checked case result binding references an uncertified producer"));
            };
            if transfer.match_expression != result.match_expression
                || transfer.arm_index != result.arm_index
                || transfer.variant != result.variant
                || transfer.constructor_parameter != result.constructor_parameter
            {
                return Err(referential("checked case result binding disagrees with its checked producer subject"));
            }
            producer_expressions.insert(result.producer);
            result_bindings.insert(binding_id);
        }
    }
    let mut rows = Vec::new();
    for id in producer_expressions {
        let expression = analysis
            .expressions
            .get(&id)
            .ok_or_else(|| referential("checked case call producer expression is absent"))?;
        let Some(transfer) = &expression.checked_case_call_transfer else { continue };
        if expression.id != id || !expression.status.is_ready() || expression.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean {
            return Err(referential("checked case call producer is not an exact clean ready expression"));
        }
        if transfer.argument_bindings.iter().filter(|binding| **binding == transfer.carrier).count() != 1 {
            return Err(referential("checked case call carrier is not a unique exact argument"));
        }
        let arguments = transfer
            .argument_bindings
            .iter()
            .map(|binding| {
                Ok(CallableCheckedCaseCallArgumentV1 {
                    expression: expression_ordinal(&binding.argument_expression)?,
                    argument_index: u32::try_from(binding.argument_index).map_err(|_| referential("checked case call argument index exceeds wire range"))?,
                    formal_index: u32::try_from(binding.formal_index).map_err(|_| referential("checked case call formal index exceeds wire range"))?,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        rows.push(CallableCheckedCaseCallTransferV1 {
            expression: expression_ordinal(&id)?,
            target: to_stable_callable_with_context(&transfer.target, types.identity_context()),
            binder: types.parameter(transfer.binder)?,
            match_expression: expression_ordinal(&transfer.match_expression)?,
            arm_index: transfer.arm_index,
            variant: to_stable_variant_with_context(&transfer.variant, types.identity_context()),
            constructor_parameter: types.parameter(transfer.constructor_parameter)?,
            arguments,
            carrier_argument_index: u32::try_from(transfer.carrier.argument_index)
                .map_err(|_| referential("checked case call carrier index exceeds wire range"))?,
        });
    }
    rows.sort_unstable_by_key(|row| row.expression);
    let mut binding_rows = Vec::with_capacity(result_bindings.len());
    for binding in result_bindings {
        let result = analysis
            .checked_case_result_bindings
            .get(&binding)
            .ok_or_else(|| referential("checked case result binding disappeared during export"))?;
        if result.binding != binding {
            return Err(referential("checked case result binding key disagrees with its binding identity"));
        }
        binding_rows.push(CallableCheckedCaseResultBindingV1 {
            binding: ordinals
                .bindings
                .get(&binding)
                .copied()
                .ok_or_else(|| referential("checked case result references a binding outside its callable"))?,
            producer_expression: expression_ordinal(&result.producer)?,
            match_expression: expression_ordinal(&result.match_expression)?,
            arm_index: result.arm_index,
            variant: to_stable_variant_with_context(&result.variant, types.identity_context()),
            constructor_parameter: types.parameter(result.constructor_parameter)?,
        });
    }
    binding_rows.sort_unstable_by_key(|row| row.binding);
    Ok((rows, binding_rows))
}

fn export_callable_case_trait_dispatches(
    callable: &crate::identity::CallableId,
    analysis: &crate::checker::analysis::CallableAnalysis,
    ordinals: &CallableAnalysisOrdinalMap,
    types: &TypeExportContext<'_>,
) -> Result<Vec<telos_compiler_artifact::semantic::world::CallableCaseTraitDispatchV1>, ArtifactError> {
    use crate::checker::analysis::AnalysisStatus;
    use crate::checker::causal::CausalInvalidity;
    use telos_compiler_artifact::semantic::world::CallableCaseTraitDispatchV1;

    if analysis.callable != *callable || ordinals.owner != to_stable_callable_with_context(callable, types.identity_context()) {
        return Err(referential("case-trait certificate export has a foreign callable owner"));
    }
    let expression_ordinal = |expression: &crate::identity::ExpressionId| {
        ordinals
            .expressions
            .get(expression)
            .copied()
            .ok_or_else(|| referential("case-trait certificate references an expression outside its callable"))
    };
    let mut rows = Vec::new();
    for (expression_id, expression) in &analysis.expressions {
        let Some(dispatch) = expression.case_trait_dispatch.as_deref() else {
            continue;
        };
        if expression.id != *expression_id || !matches!(expression.status, AnalysisStatus::Ready) || expression.causal_invalidity != CausalInvalidity::Clean {
            return Err(referential("case-trait certificate operation is not a clean ready expression"));
        }
        rows.push(CallableCaseTraitDispatchV1 {
            expression: expression_ordinal(expression_id)?,
            operator: match dispatch.operator {
                crate::checker::analysis::CaseTraitOperator::LessThan => CaseTraitOperatorV1::LessThan,
                crate::checker::analysis::CaseTraitOperator::LessThanOrEqual => CaseTraitOperatorV1::LessThanOrEqual,
                crate::checker::analysis::CaseTraitOperator::GreaterThan => CaseTraitOperatorV1::GreaterThan,
                crate::checker::analysis::CaseTraitOperator::GreaterThanOrEqual => CaseTraitOperatorV1::GreaterThanOrEqual,
                crate::checker::analysis::CaseTraitOperator::Compare => CaseTraitOperatorV1::Compare,
                crate::checker::analysis::CaseTraitOperator::Equal => CaseTraitOperatorV1::Equal,
            },
            match_expression: expression_ordinal(&dispatch.match_expression)?,
            arm_index: dispatch.arm_index,
            variant: to_stable_variant_with_context(&dispatch.variant, types.identity_context()),
            constructor_parameter: types.parameter(dispatch.constructor_parameter)?,
            trait_declaration: to_stable_declaration_with_context(&dispatch.trait_declaration, types.identity_context()),
            requirement: export_callable_requirement_identity(&dispatch.requirement, types.identity_context()),
            slot: dispatch.slot,
            left_expression: expression_ordinal(&dispatch.left_expression)?,
            right_expression: expression_ordinal(&dispatch.right_expression)?,
        });
    }
    rows.sort_unstable_by_key(|row| row.expression);
    if rows.windows(2).any(|pair| pair[0].expression >= pair[1].expression) {
        return Err(referential("case-trait certificates are not unique by operation expression"));
    }
    Ok(rows)
}

fn export_callable_associated_type_requirement_identity(
    requirement: &crate::traits::AssociatedTypeRequirementId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> telos_compiler_artifact::semantic::world::CallableAssociatedTypeRequirementIdentityV1 {
    telos_compiler_artifact::semantic::world::CallableAssociatedTypeRequirementIdentityV1 {
        owner: to_stable_declaration_with_context(&requirement.owner, identity),
        index: requirement.index,
    }
}

fn export_callable_type_environment(
    environment: &crate::types::environment::TypeEnvironment,
    types: &TypeExportContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::CallableTypeEnvironmentV1, ArtifactError> {
    use telos_compiler_artifact::semantic::type_store::StaticArgumentV1;
    use telos_compiler_artifact::semantic::world::CallableStaticArgumentBindingV1;

    let mut bindings = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (&parameter, &ty) in &environment.bindings {
        if !seen.insert(parameter) {
            return Err(referential("callable conformance environment binds one parameter more than once"));
        }
        bindings.push(CallableStaticArgumentBindingV1 {
            parameter: types.parameter(parameter)?,
            argument: StaticArgumentV1::Term { term: types.ty(ty)? },
        });
    }
    for (&parameter, &value) in &environment.value_bindings {
        if !seen.insert(parameter) {
            return Err(referential("callable conformance environment binds one parameter more than once"));
        }
        bindings.push(CallableStaticArgumentBindingV1 {
            parameter: types.parameter(parameter)?,
            argument: types.args(&[crate::types::store::StaticArgument::Value(value)])?.remove(0),
        });
    }
    for &parameter in &environment.dynamic_bindings {
        if !seen.insert(parameter) {
            return Err(referential("callable conformance environment binds one parameter more than once"));
        }
        bindings.push(CallableStaticArgumentBindingV1 {
            parameter: types.parameter(parameter)?,
            argument: StaticArgumentV1::DynamicType,
        });
    }
    for (&parameter, &row) in &environment.row_bindings {
        if !seen.insert(parameter) {
            return Err(referential("callable conformance environment binds one parameter more than once"));
        }
        bindings.push(CallableStaticArgumentBindingV1 {
            parameter: types.parameter(parameter)?,
            argument: StaticArgumentV1::RecordRow { row: types.row(row)? },
        });
    }
    bindings.sort_unstable_by_key(|binding| binding.parameter);
    Ok(telos_compiler_artifact::semantic::world::CallableTypeEnvironmentV1 {
        bindings,
        self_binding: environment.self_binding.map(|ty| types.ty(ty)).transpose()?,
    })
}

fn export_callable_type_bindings(
    bindings: impl IntoIterator<Item = (crate::types::id::TypeParameterId, crate::types::id::TypeId)>,
    types: &TypeExportContext<'_>,
) -> Result<Vec<telos_compiler_artifact::semantic::world::CallableTypeBindingV1>, ArtifactError> {
    let mut rows = bindings
        .into_iter()
        .map(|(parameter, ty)| {
            Ok(telos_compiler_artifact::semantic::world::CallableTypeBindingV1 {
                parameter: types.parameter(parameter)?,
                ty: types.ty(ty)?,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    rows.sort_unstable_by_key(|row| row.parameter);
    if rows.windows(2).any(|pair| pair[0].parameter == pair[1].parameter) {
        return Err(referential("callable evidence substitution has duplicate parameters"));
    }
    Ok(rows)
}

fn export_callable_requirement_views<'a>(
    views: impl IntoIterator<Item = (&'a crate::traits::TraitRequirementId, &'a crate::traits::InstantiatedTraitRequirement)>,
    types: &TypeExportContext<'_>,
) -> Result<Vec<telos_compiler_artifact::semantic::world::CallableRequirementViewV1>, ArtifactError> {
    views
        .into_iter()
        .map(|(requirement, view)| {
            if &view.requirement != requirement {
                return Err(referential("callable requirement view key disagrees with its value"));
            }
            Ok(telos_compiler_artifact::semantic::world::CallableRequirementViewV1 {
                requirement: export_callable_requirement_identity(requirement, types.identity_context()),
                callable: to_stable_callable_with_context(&view.callable, types.identity_context()),
                signature: export_callable_signature(&view.signature, types)?,
                visibility: export_visibility(view.visibility),
                default_callable: view
                    .default_callable
                    .as_ref()
                    .map(|callable| to_stable_callable_with_context(callable, types.identity_context())),
            })
        })
        .collect()
}

fn export_semantic_diagnostic(
    diagnostic: &crate::diagnostic::SemanticDiagnostic,
    ordinals: Option<&CallableAnalysisOrdinalMap>,
    portable_explanations: Option<&BTreeMap<crate::identity::CallableId, BTreeMap<crate::identity::ExplanationId, u32>>>,
    portable_causes: Option<&BTreeMap<crate::identity::DiagnosticCauseId, u32>>,
    types: &TypeExportContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::CallableEvidenceDiagnosticV1, ArtifactError> {
    use crate::diagnostic::{DiagnosticGuidance, DiagnosticSeverity};
    use telos_compiler_artifact::semantic::world as wire;

    let span = |range: telos_common::range::SourceRange| -> Result<telos_compiler_artifact::module_world::SpanV1, ArtifactError> {
        Ok(telos_compiler_artifact::module_world::SpanV1 {
            start: u64::try_from(range.start).map_err(|_| referential("callable diagnostic range start exceeds portable range"))?,
            end: u64::try_from(range.end).map_err(|_| referential("callable diagnostic range end exceeds portable range"))?,
        })
    };
    let labels = diagnostic
        .labels
        .iter()
        .map(|label| {
            Ok(wire::CallableEvidenceDiagnosticLabelV1 {
                source: export_source_span(&label.span, types.identity_context())?,
                range: span(label.range)?,
                message: label.message.clone().into_boxed_str(),
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let guidance = diagnostic
        .guidance
        .iter()
        .map(|guidance| {
            Ok(match guidance {
                DiagnosticGuidance::ChangeAnnotation { range, ty } => wire::CallableEvidenceDiagnosticGuidanceV1::ChangeAnnotation {
                    range: span(*range)?,
                    ty: types.ty(*ty)?,
                },
                DiagnosticGuidance::SupplyAssignableValue { expected } => wire::CallableEvidenceDiagnosticGuidanceV1::SupplyAssignableValue {
                    expected: types.ty(*expected)?,
                },
                DiagnosticGuidance::UseCallableShape { callable } => wire::CallableEvidenceDiagnosticGuidanceV1::UseCallableShape {
                    callable: to_stable_callable_with_context(callable, types.identity_context()),
                },
                DiagnosticGuidance::EstablishTypeEvidence { range, expected } => wire::CallableEvidenceDiagnosticGuidanceV1::EstablishTypeEvidence {
                    range: span(*range)?,
                    expected: expected.map(|ty| types.ty(ty)).transpose()?,
                },
                DiagnosticGuidance::ResolveGenericParameter { parameter } => wire::CallableEvidenceDiagnosticGuidanceV1::ResolveGenericParameter {
                    parameter: types.parameter(*parameter)?,
                },
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let explanations = diagnostic
        .explanations
        .iter()
        .map(|reference| {
            let callable = to_stable_callable_with_context(&reference.callable, types.identity_context());
            let ordinal = match ordinals {
                Some(ordinals) => {
                    if callable != ordinals.owner {
                        return Err(referential("evidence diagnostic references an explanation owned by another callable"));
                    }
                    ordinals
                        .explanations
                        .get(&reference.explanation)
                        .copied()
                        .ok_or_else(|| referential("evidence diagnostic references an absent callable explanation"))?
                }
                None => portable_explanations
                    .and_then(|by_callable| by_callable.get(&reference.callable))
                    .and_then(|ordinals| ordinals.get(&reference.explanation))
                    .copied()
                    .ok_or_else(|| referential("trait diagnostic references an absent callable explanation"))?,
            };
            Ok(wire::CallableEvidenceExplanationRefV1 { callable, ordinal })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let fixes = diagnostic
        .fixes
        .iter()
        .map(|fix| {
            Ok(wire::CallableEvidenceDiagnosticFixV1 {
                message: fix.message.clone().into_boxed_str(),
                replacement: fix
                    .replacement
                    .as_ref()
                    .map(|(range, text)| {
                        Ok::<_, ArtifactError>(wire::CallableEvidenceDiagnosticReplacementV1 {
                            range: span(*range)?,
                            text: text.clone().into_boxed_str(),
                        })
                    })
                    .transpose()?,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    Ok(wire::CallableEvidenceDiagnosticV1 {
        code: diagnostic.code.as_str().into(),
        severity: match diagnostic.severity {
            DiagnosticSeverity::Error => wire::CallableDiagnosticSeverityV1::Error,
            DiagnosticSeverity::Warning => wire::CallableDiagnosticSeverityV1::Warning,
            DiagnosticSeverity::Information => wire::CallableDiagnosticSeverityV1::Information,
            DiagnosticSeverity::Hint => wire::CallableDiagnosticSeverityV1::Hint,
        },
        message: diagnostic.message.clone().into_boxed_str(),
        primary: export_source_span(&diagnostic.primary, types.identity_context())?,
        primary_range: span(diagnostic.primary_range)?,
        labels,
        notes: diagnostic.notes.iter().cloned().map(String::into_boxed_str).collect(),
        helps: diagnostic.helps.iter().cloned().map(String::into_boxed_str).collect(),
        guidance,
        explanations,
        fixes,
        root_cause: match (ordinals, diagnostic.root_cause) {
            (Some(ordinals), Some(cause)) => Some(
                ordinals
                    .diagnostic_causes
                    .get(&cause)
                    .copied()
                    .ok_or_else(|| referential("evidence diagnostic references an absent callable diagnostic cause"))?,
            ),
            (None, Some(cause)) => Some(
                portable_causes
                    .and_then(|causes| causes.get(&cause))
                    .copied()
                    .ok_or_else(|| referential("trait diagnostic references an unregistered diagnostic cause"))?,
            ),
            (_, None) => None,
        },
    })
}

pub(super) struct CallableConformanceEvidenceExport<'borrow, 'identity> {
    types: &'borrow TypeExportContext<'identity>,
    store: &'borrow TypeStore,
    ordinals: Option<&'borrow CallableAnalysisOrdinalMap>,
    portable_explanations: Option<&'borrow BTreeMap<crate::identity::CallableId, BTreeMap<crate::identity::ExplanationId, u32>>>,
    portable_causes: Option<&'borrow BTreeMap<crate::identity::DiagnosticCauseId, u32>>,
    max_nodes: usize,
    max_depth: usize,
    active_arc_addresses: std::collections::HashSet<usize>,
    nodes: Vec<telos_compiler_artifact::semantic::world::CallableConformanceEvidenceNodeV1>,
}

impl<'borrow, 'identity> CallableConformanceEvidenceExport<'borrow, 'identity> {
    pub(super) fn new_for_standalone(types: &'borrow TypeExportContext<'identity>, store: &'borrow TypeStore, limits: &ValidationLimits) -> Self {
        Self {
            types,
            store,
            ordinals: None,
            portable_explanations: None,
            portable_causes: None,
            max_nodes: limits.max_semantic_entries_per_family.max(10_000),
            max_depth: limits.max_recursion_depth.max(64),
            active_arc_addresses: std::collections::HashSet::new(),
            nodes: Vec::new(),
        }
    }

    pub(super) fn into_nodes(self) -> Vec<telos_compiler_artifact::semantic::world::CallableConformanceEvidenceNodeV1> {
        self.nodes
    }

    fn push_node(&mut self, node: telos_compiler_artifact::semantic::world::CallableConformanceEvidenceNodeV1) -> Result<u32, ArtifactError> {
        if self.nodes.len() >= self.max_nodes {
            return Err(referential("callable conformance evidence node limit exceeded during export"));
        }
        let ordinal = u32::try_from(self.nodes.len()).map_err(|_| referential("callable evidence ordinal exceeds portable range"))?;
        self.nodes.push(node);
        Ok(ordinal)
    }

    fn binding(
        &mut self,
        binding: &crate::checker::analysis::GenericCallConformanceBinding,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableGenericCallConformanceBindingV1, ArtifactError> {
        use crate::checker::analysis::GenericCallConformanceSource as Source;
        use telos_compiler_artifact::semantic::world as wire;
        if depth > self.max_depth {
            return Err(referential("callable conformance evidence nesting limit exceeded during export"));
        }
        let source = match &binding.source {
            Source::Exact { evidence } => wire::CallableGenericCallConformanceSourceV1::Exact {
                evidence: self.evidence(&crate::generic_evidence::GenericConformanceEvidence::Exact(evidence.clone()), depth + 1)?,
            },
            Source::Forwarded { caller_conformance } => wire::CallableGenericCallConformanceSourceV1::Forwarded {
                caller_conformance: export_generic_conformance_key(caller_conformance, self.types)?,
            },
            Source::Derived { evidence } => wire::CallableGenericCallConformanceSourceV1::Derived {
                evidence: self.evidence(&crate::generic_evidence::GenericConformanceEvidence::Derived(evidence.clone()), depth + 1)?,
            },
            Source::CompilerDerived { evidence } => wire::CallableGenericCallConformanceSourceV1::CompilerDerived {
                evidence: self.evidence(
                    &crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(evidence.clone()),
                    depth + 1,
                )?,
            },
        };
        Ok(wire::CallableGenericCallConformanceBindingV1 {
            callee_conformance: export_generic_conformance_key(&binding.callee_conformance, self.types)?,
            source,
        })
    }

    pub(super) fn evidence(&mut self, evidence: &crate::generic_evidence::GenericConformanceEvidence, depth: usize) -> Result<u32, ArtifactError> {
        use crate::generic_evidence::{DerivedConformanceOrigin, GenericConformanceEvidence, NestedGenericEvidence};
        use telos_compiler_artifact::semantic::world as wire;
        if depth > self.max_depth {
            return Err(referential("callable conformance evidence nesting limit exceeded during export"));
        }
        match evidence {
            GenericConformanceEvidence::Exact(exact) => {
                let address = std::sync::Arc::as_ptr(exact) as usize;
                if !self.active_arc_addresses.insert(address) {
                    return Err(referential("callable conformance evidence contains a recursive Arc cycle"));
                }
                let result = (|| {
                    let proofs = exact
                        .trait_header_conformance_proofs
                        .as_ref()
                        .map(|proofs| {
                            proofs
                                .iter()
                                .map(|(key, evidence)| {
                                    Ok(wire::CallableGenericConformanceProofRefV1 {
                                        key: export_generic_conformance_key(key, self.types)?,
                                        evidence: self.evidence(evidence, depth + 1)?,
                                    })
                                })
                                .collect::<Result<Vec<_>, ArtifactError>>()
                        })
                        .transpose()?;
                    let requirements = exact
                        .requirements
                        .iter()
                        .map(|(requirement, selection)| {
                            Ok(wire::CallableRequirementSelectionEntryV1 {
                                requirement: export_callable_requirement_identity(requirement, self.types.identity_context()),
                                selection: self.selection(selection, depth + 1)?,
                            })
                        })
                        .collect::<Result<Vec<_>, ArtifactError>>()?;
                    let mut associated_types = Vec::with_capacity(exact.associated_types.len());
                    for (requirement, binding) in &exact.associated_types {
                        if &binding.requirement != requirement {
                            return Err(referential("exact conformance associated-type key disagrees with its binding"));
                        }
                        associated_types.push(wire::CallableExactAssociatedTypeBindingV1 {
                            requirement: export_callable_associated_type_requirement_identity(requirement, self.types.identity_context()),
                            value: match binding.value {
                                crate::impls::AssociatedTypeBindingValue::Type(ty) => {
                                    wire::CallableAssociatedTypeBindingValueV1::Type { ty: self.types.ty(ty)? }
                                }
                                crate::impls::AssociatedTypeBindingValue::Dynamic => wire::CallableAssociatedTypeBindingValueV1::Dynamic,
                            },
                            source_impl: to_stable_impl_with_context(&binding.source_impl, self.types.identity_context()),
                            source: export_source_span(&binding.source, self.types.identity_context())?,
                        });
                    }
                    if exact.source_head.source_impl != exact.source_impl {
                        return Err(referential("exact conformance evidence head disagrees with its source implementation"));
                    }
                    let exact_wire = wire::CallableExactConformanceEvidenceV1 {
                        source_head: super::identity::to_stable_conformance_head_with_context(&exact.source_head, self.types.identity_context()),
                        exact_target: self.types.ty(exact.exact_target)?,
                        exact_trait_ref: export_trait_ref_identity(&exact.exact_trait_ref, self.types)?,
                        impl_environment: export_callable_type_environment(&exact.impl_environment, self.types)?,
                        requirement_views: export_callable_requirement_views(exact.requirement_views.iter(), self.types)?,
                        requirements,
                        associated_types,
                        trait_header_contract: exact
                            .trait_header_contract
                            .iter()
                            .map(|constraint| export_constraint(constraint, self.types))
                            .collect::<Result<Vec<_>, _>>()?,
                        trait_header_conformance_proofs: proofs,
                    };
                    self.push_node(wire::CallableConformanceEvidenceNodeV1::Exact { evidence: exact_wire })
                })();
                self.active_arc_addresses.remove(&address);
                result
            }
            GenericConformanceEvidence::Assumed(assumed) => {
                let crate::generic_evidence::AssumedConformanceOrigin::GenericParameter { owner } = &assumed.origin else {
                    return Err(referential("non-direct assumed proof evidence cannot be exported as callable generic evidence"));
                };
                self.push_node(wire::CallableConformanceEvidenceNodeV1::Assumed {
                    key: export_generic_conformance_key(&assumed.key, self.types)?,
                    owner: export_parameter_owner(owner, self.types.identity_context())?,
                })
            }
            GenericConformanceEvidence::Derived(derived) => {
                let address = std::sync::Arc::as_ptr(derived) as usize;
                if !self.active_arc_addresses.insert(address) {
                    return Err(referential("callable derived evidence contains a recursive Arc cycle"));
                }
                let result = (|| {
                    let origin = match &derived.origin {
                        DerivedConformanceOrigin::ConditionalSource { exact_source } => wire::CallableDerivedConformanceOriginV1::ConditionalSource {
                            exact_source: self.evidence(&GenericConformanceEvidence::Exact(exact_source.clone()), depth + 1)?,
                        },
                        DerivedConformanceOrigin::GuardedRule {
                            rule,
                            exact_subject,
                            exact_trait_ref,
                        } => {
                            let rule_wire = self.derived_rule(rule, depth + 1)?;
                            wire::CallableDerivedConformanceOriginV1::GuardedRule {
                                rule: rule_wire,
                                exact_subject: self.types.ty(*exact_subject)?,
                                exact_trait_ref: export_trait_ref_identity(exact_trait_ref, self.types)?,
                            }
                        }
                    };
                    let mut bindings = derived
                        .impl_bindings
                        .bindings()
                        .iter()
                        .map(|(&parameter, &ty)| (parameter, ty))
                        .collect::<Vec<_>>();
                    let mut portable_bindings = Vec::with_capacity(derived.impl_bindings.len());
                    for (parameter, ty) in bindings.drain(..) {
                        portable_bindings.push(wire::CallableStaticArgumentBindingV1 {
                            parameter: self.types.parameter(parameter)?,
                            argument: self.types.args(&[crate::types::store::StaticArgument::Term(ty)])?.remove(0),
                        });
                    }
                    for (&parameter, &value) in derived.impl_bindings.value_bindings().iter() {
                        portable_bindings.push(wire::CallableStaticArgumentBindingV1 {
                            parameter: self.types.parameter(parameter)?,
                            argument: self.types.args(&[crate::types::store::StaticArgument::Value(value)])?.remove(0),
                        });
                    }
                    portable_bindings.sort_unstable_by_key(|binding| binding.parameter);
                    let mut nested = Vec::with_capacity(derived.nested.len());
                    for item in &derived.nested {
                        nested.push(match item {
                            NestedGenericEvidence::Conformance(evidence) => wire::CallableNestedGenericEvidenceV1::Conformance {
                                evidence: self.evidence(evidence, depth + 1)?,
                            },
                            NestedGenericEvidence::Equivalent => wire::CallableNestedGenericEvidenceV1::Equivalent,
                            NestedGenericEvidence::Subtype => wire::CallableNestedGenericEvidenceV1::Subtype,
                        });
                    }
                    self.push_node(wire::CallableConformanceEvidenceNodeV1::Derived {
                        evidence: wire::CallableDerivedConformanceEvidenceV1 {
                            origin,
                            impl_bindings: portable_bindings,
                            nested,
                        },
                    })
                })();
                self.active_arc_addresses.remove(&address);
                result
            }
            GenericConformanceEvidence::CompilerDerived(derived) => {
                let classification = match &derived.classification {
                    crate::structural::StructuralClassification::Unsupported => wire::CallableStructuralClassificationV1::Unsupported,
                    crate::structural::StructuralClassification::OrderedProduct(form) => wire::CallableStructuralClassificationV1::OrderedProduct {
                        form: match form {
                            crate::structural::OrderedProductForm::Unit => wire::CallableOrderedProductFormV1::Unit,
                            crate::structural::OrderedProductForm::Tuple => wire::CallableOrderedProductFormV1::Tuple,
                            crate::structural::OrderedProductForm::TupleFromPacks => wire::CallableOrderedProductFormV1::TupleFromPacks,
                            crate::structural::OrderedProductForm::Pack => wire::CallableOrderedProductFormV1::Pack,
                            crate::structural::OrderedProductForm::PackFromPacks => wire::CallableOrderedProductFormV1::PackFromPacks,
                            crate::structural::OrderedProductForm::Data { owner } => wire::CallableOrderedProductFormV1::Data {
                                owner: to_stable_declaration_with_context(owner, self.types.identity_context()),
                            },
                        },
                    },
                    crate::structural::StructuralClassification::UnorderedProduct(form) => wire::CallableStructuralClassificationV1::UnorderedProduct {
                        form: match form {
                            crate::structural::UnorderedProductForm::Record => wire::CallableUnorderedProductFormV1::Record,
                            crate::structural::UnorderedProductForm::Data { owner } => wire::CallableUnorderedProductFormV1::Data {
                                owner: to_stable_declaration_with_context(owner, self.types.identity_context()),
                            },
                        },
                    },
                    crate::structural::StructuralClassification::Sum { owner } => wire::CallableStructuralClassificationV1::Sum {
                        owner: to_stable_declaration_with_context(owner, self.types.identity_context()),
                    },
                };
                let kind = match derived.kind {
                    crate::generic_evidence::CompilerDerivedConformanceKind::Product => wire::CallableCompilerDerivedConformanceKindV1::Product,
                    crate::generic_evidence::CompilerDerivedConformanceKind::OrderedProduct => wire::CallableCompilerDerivedConformanceKindV1::OrderedProduct,
                    crate::generic_evidence::CompilerDerivedConformanceKind::UnorderedProduct => {
                        wire::CallableCompilerDerivedConformanceKindV1::UnorderedProduct
                    }
                    crate::generic_evidence::CompilerDerivedConformanceKind::Sum => wire::CallableCompilerDerivedConformanceKindV1::Sum,
                    crate::generic_evidence::CompilerDerivedConformanceKind::Behavioral => wire::CallableCompilerDerivedConformanceKindV1::Behavioral,
                    crate::generic_evidence::CompilerDerivedConformanceKind::Protocol => wire::CallableCompilerDerivedConformanceKindV1::Protocol,
                };
                self.push_node(wire::CallableConformanceEvidenceNodeV1::CompilerDerived {
                    evidence: wire::CallableCompilerDerivedConformanceEvidenceV1 {
                        key: export_generic_conformance_key(&derived.key, self.types)?,
                        kind,
                        classification,
                    },
                })
            }
        }
    }

    fn selection(
        &mut self,
        selection: &crate::impls::RequirementSelectionTemplate,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableRequirementSelectionV1, ArtifactError> {
        use crate::impls::RequirementSelectionTemplate as Native;
        use telos_compiler_artifact::semantic::world as wire;
        if depth > self.max_depth {
            return Err(referential("callable requirement-selection nesting limit exceeded during export"));
        }
        Ok(match selection {
            Native::ConformanceCallable { callable } => wire::CallableRequirementSelectionV1::ConformanceCallable {
                callable: to_stable_callable_with_context(callable, self.types.identity_context()),
            },
            Native::InherentCallable {
                callable,
                conditional_impl,
                applicability,
            } => wire::CallableRequirementSelectionV1::InherentCallable {
                callable: to_stable_callable_with_context(callable, self.types.identity_context()),
                conditional_impl: conditional_impl
                    .as_ref()
                    .map(|impl_id| to_stable_impl_with_context(impl_id, self.types.identity_context())),
                applicability: applicability.as_ref().map(|value| self.inherent_specialization(value, depth + 1)).transpose()?,
            },
            Native::ConditionalInherent { candidate, pending, fallback } => wire::CallableRequirementSelectionV1::ConditionalInherent {
                candidate: self.effective_inherent_witness(candidate, depth + 1)?,
                pending: self.completeness(pending)?,
                fallback: fallback
                    .as_deref()
                    .map(|selection| self.selection(selection, depth + 1).map(Box::new))
                    .transpose()?,
            },
            Native::DataComponent { component, specialized_type } => wire::CallableRequirementSelectionV1::DataComponent {
                owner: to_stable_declaration_with_context(&component.owner, self.types.identity_context()),
                index: component.index,
                specialized_type: self.types.ty(*specialized_type)?,
            },
            Native::TraitDefault { callable } => wire::CallableRequirementSelectionV1::TraitDefault {
                callable: to_stable_callable_with_context(callable, self.types.identity_context()),
            },
        })
    }

    fn derived_rule(
        &mut self,
        rule: &crate::derived_conformance::DerivedConformanceRule,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableDerivedConformanceRuleV1, ArtifactError> {
        use telos_compiler_artifact::semantic::world as wire;
        if depth > self.max_depth {
            return Err(referential("derived conformance rule nesting limit exceeded during export"));
        }
        if rule.associated_type_plan.impl_id != rule.impl_id || rule.head_id.source_impl != rule.impl_id {
            return Err(referential("derived conformance associated-type plan disagrees with its rule owner"));
        }
        let mut requirements = Vec::with_capacity(rule.requirements.len());
        for (requirement, selection) in &rule.requirements {
            if requirement.owner != rule.trait_ref.declaration {
                return Err(referential("derived rule selection belongs to another trait"));
            }
            requirements.push(wire::CallableRequirementSelectionEntryV1 {
                requirement: export_callable_requirement_identity(requirement, self.types.identity_context()),
                selection: self.selection(selection, depth + 1)?,
            });
        }
        Ok(wire::CallableDerivedConformanceRuleV1 {
            head_id: super::identity::to_stable_conformance_head_with_context(&rule.head_id, self.types.identity_context()),
            source_module: to_stable_module_with_context(&rule.source_module, self.types.identity_context()),
            target_parameter: self.types.parameter(rule.target_parameter)?,
            target_template: self.types.ty(rule.target_template)?,
            trait_ref: export_trait_ref_identity(&rule.trait_ref, self.types)?,
            generic_signature: export_generic_signature(&rule.generic_signature, self.types)?,
            associated_type_plan: self.associated_type_plan(&rule.associated_type_plan)?,
            requirement_views: export_callable_requirement_views(rule.requirement_views.iter(), self.types)?,
            requirements,
            source: export_source_span(&rule.source, self.types.identity_context())?,
        })
    }

    fn inherent_specialization(
        &mut self,
        specialization: &crate::impls::InherentImplSpecialization,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableInherentImplSpecializationV1, ArtifactError> {
        let mut bindings = specialization.bindings.iter().map(|(&parameter, &ty)| (parameter, ty)).collect::<Vec<_>>();
        bindings.sort_unstable_by_key(|(parameter, _)| *parameter);
        Ok(telos_compiler_artifact::semantic::world::CallableInherentImplSpecializationV1 {
            impl_id: to_stable_impl_with_context(&specialization.impl_id, self.types.identity_context()),
            receiver: self.types.ty(specialization.receiver)?,
            owner_view: self.types.ty(specialization.owner_view)?,
            bindings: export_callable_type_bindings(bindings, self.types)?,
            environment: export_callable_type_environment(&specialization.environment, self.types)?,
            conformance_provenance: specialization
                .conformance_provenance
                .as_ref()
                .map(|bindings| bindings.iter().map(|binding| self.binding(binding, depth + 1)).collect())
                .transpose()?,
        })
    }

    fn conditional_capability(
        &mut self,
        capability: &crate::dispatch::ConditionalSelectedCallCapability,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableConditionalSelectedCallCapabilityV1, ArtifactError> {
        if capability.selection.impl_id != capability.applicability.impl_id {
            return Err(referential("conditional call capability applicability belongs to another implementation"));
        }
        Ok(telos_compiler_artifact::semantic::world::CallableConditionalSelectedCallCapabilityV1 {
            selection: export_conditional_dispatch_selection(&capability.selection, self.types.identity_context()),
            applicability: self.inherent_specialization(&capability.applicability, depth + 1)?,
        })
    }

    fn trait_dispatch_site(
        &mut self,
        site: &crate::trait_dispatch::TraitDispatchSite,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableTraitDispatchSiteV1, ArtifactError> {
        use crate::trait_dispatch::TraitDispatchSite;
        use telos_compiler_artifact::semantic::world as wire;

        Ok(match site {
            TraitDispatchSite::AbstractRequirement { requirement } => wire::CallableTraitDispatchSiteV1::AbstractRequirement {
                requirement: export_callable_requirement_identity(requirement, self.types.identity_context()),
            },
            TraitDispatchSite::Assumed(selection) => wire::CallableTraitDispatchSiteV1::Assumed {
                conformance: export_generic_conformance_key(&selection.conformance, self.types)?,
                requirement: export_callable_requirement_identity(&selection.requirement, self.types.identity_context()),
                signature: export_callable_signature(&selection.signature, self.types)?,
            },
            TraitDispatchSite::HeaderAssumed { coordinate, signature } => wire::CallableTraitDispatchSiteV1::HeaderAssumed {
                ordinal: wire::HeaderConstraintOrdinalV1(
                    u32::try_from(coordinate.header.constraint_index).map_err(|_| referential("header constraint ordinal exceeds u32"))?,
                ),
                source: export_generic_conformance_key(&coordinate.header.source, self.types)?,
                instantiated: export_generic_conformance_key(&coordinate.header.instantiated, self.types)?,
                requirement: export_callable_requirement_identity(&coordinate.requirement, self.types.identity_context()),
                signature: export_callable_signature(signature, self.types)?,
            },
            TraitDispatchSite::Existential(selection) => wire::CallableTraitDispatchSiteV1::Existential {
                trait_ref: export_trait_ref_identity(&selection.trait_ref, self.types)?,
                requirement: export_callable_requirement_identity(&selection.requirement, self.types.identity_context()),
                signature: export_callable_signature(&selection.signature, self.types)?,
            },
            TraitDispatchSite::Evidenced(selection) => wire::CallableTraitDispatchSiteV1::Evidenced {
                selection: self.trait_dispatch_selection(selection, depth + 1)?,
            },
        })
    }

    fn trait_dispatch_selection(
        &mut self,
        selection: &crate::trait_dispatch::TraitDispatchSelection,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableTraitDispatchSelectionV1, ArtifactError> {
        use telos_compiler_artifact::semantic::world as wire;
        let expected_fingerprint = crate::db::fingerprint::generic_conformance_evidence_fingerprint(&selection.evidence, self.store);
        if selection.evidence_fingerprint != expected_fingerprint {
            return Err(referential("trait dispatch selection carries a stale evidence fingerprint"));
        }
        let mut requirement_targets = Vec::with_capacity(selection.requirement_targets.len());
        for (requirement, target) in &selection.requirement_targets {
            requirement_targets.push(wire::CallableRequirementSelectionEntryV1 {
                requirement: export_callable_requirement_identity(requirement, self.types.identity_context()),
                selection: self.selection(target, depth + 1)?,
            });
        }
        if selection.source_head.source_impl != selection.source_impl {
            return Err(referential("trait dispatch selection head disagrees with its source implementation"));
        }
        Ok(wire::CallableTraitDispatchSelectionV1 {
            source_head: super::identity::to_stable_conformance_head_with_context(&selection.source_head, self.types.identity_context()),
            exact_target: self.types.ty(selection.exact_target)?,
            exact_trait_ref: export_trait_ref_identity(&selection.exact_trait_ref, self.types)?,
            requirement: export_callable_requirement_identity(&selection.requirement, self.types.identity_context()),
            callable: selection
                .callable
                .as_ref()
                .map(|callable| to_stable_callable_with_context(callable, self.types.identity_context())),
            signature: export_callable_signature(&selection.signature, self.types)?,
            evidence: self.evidence(&selection.evidence, depth + 1)?,
            selection: self.selection(&selection.selection, depth + 1)?,
            requirement_targets,
        })
    }

    fn for_iteration_requirement(
        &mut self,
        requirement: &crate::checker::analysis::ForIterationRequirementResolution,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableForIterationRequirementV1, ArtifactError> {
        use crate::checker::analysis::ForIterationRequirementResolution as Native;
        use telos_compiler_artifact::semantic::world::CallableForIterationRequirementV1 as Portable;
        Ok(match requirement {
            Native::HeaderAssumed { coordinate, signature } => Portable::HeaderAssumed {
                ordinal: telos_compiler_artifact::semantic::world::IterationHeaderOrdinalV1(
                    u32::try_from(coordinate.header.constraint_index).map_err(|_| referential("header constraint ordinal exceeds u32"))?,
                ),
                source: export_generic_conformance_key(&coordinate.header.source, self.types)?,
                instantiated: export_generic_conformance_key(&coordinate.header.instantiated, self.types)?,
                requirement: export_callable_requirement_identity(&coordinate.requirement, self.types.identity_context()),
                signature: export_callable_signature(signature, self.types)?,
            },
            Native::Evidence {
                conformance,
                evidence,
                requirement,
                signature,
            } => Portable::Evidence {
                conformance: export_generic_conformance_key(conformance, self.types)?,
                evidence: self.evidence(evidence, depth + 1)?,
                requirement: export_callable_requirement_identity(requirement, self.types.identity_context()),
                signature: export_callable_signature(signature, self.types)?,
            },
            Native::AbstractRequirement { requirement, signature } => Portable::AbstractRequirement {
                requirement: export_callable_requirement_identity(requirement, self.types.identity_context()),
                signature: export_callable_signature(signature, self.types)?,
            },
        })
    }

    fn effective_inherent_witness(
        &mut self,
        witness: &crate::impls::EffectiveInherentWitness,
        depth: usize,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableEffectiveInherentWitnessV1, ArtifactError> {
        Ok(telos_compiler_artifact::semantic::world::CallableEffectiveInherentWitnessV1 {
            callable: to_stable_callable_with_context(&witness.callable, self.types.identity_context()),
            signature: export_callable_signature(&witness.signature, self.types)?,
            visibility: export_visibility(witness.visibility),
            owner: to_stable_declaration_with_context(&witness.owner, self.types.identity_context()),
            conditional_impl: witness
                .conditional_impl
                .as_ref()
                .map(|impl_id| to_stable_impl_with_context(impl_id, self.types.identity_context())),
            applicability: witness
                .applicability
                .as_ref()
                .map(|value| self.inherent_specialization(value, depth + 1))
                .transpose()?,
            conditional_domain: witness.conditional_domain.as_ref().map(|domain| self.inherent_domain(domain)).transpose()?,
        })
    }

    fn inherent_domain(
        &self,
        domain: &crate::impls::InherentImplDomain,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableInherentImplDomainV1, ArtifactError> {
        use telos_compiler_artifact::semantic::world::CallableInherentImplTargetV1 as Target;
        Ok(telos_compiler_artifact::semantic::world::CallableInherentImplDomainV1 {
            impl_id: to_stable_impl_with_context(&domain.impl_id, self.types.identity_context()),
            target: match &domain.target {
                crate::impls::InherentImplTarget::Declaration(declaration) => Target::Declaration {
                    declaration: to_stable_declaration_with_context(declaration, self.types.identity_context()),
                },
                crate::impls::InherentImplTarget::ExactEnumCase(variant) => Target::ExactEnumCase {
                    variant: to_stable_variant_with_context(variant, self.types.identity_context()),
                },
            },
            head_type: self.types.ty(domain.head_type)?,
            generic_signature: domain
                .generic_signature
                .as_ref()
                .map(|signature| export_generic_signature(signature, self.types))
                .transpose()?,
            constraints: domain
                .constraints
                .iter()
                .map(|constraint| export_constraint(constraint, self.types))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    fn associated_type_plan(
        &self,
        plan: &crate::impls::ConformanceAssociatedTypePlan,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableConformanceAssociatedTypePlanV1, ArtifactError> {
        use telos_compiler_artifact::semantic::world as wire;
        let mut bindings = Vec::with_capacity(plan.bindings.len());
        for (requirement, binding) in &plan.bindings {
            if &binding.requirement != requirement {
                return Err(referential("associated-type plan key disagrees with its binding"));
            }
            bindings.push(wire::CallableAssociatedTypeBindingTemplateV1 {
                requirement: export_callable_associated_type_requirement_identity(requirement, self.types.identity_context()),
                value: match binding.value_template {
                    crate::impls::AssociatedTypeBindingValue::Type(ty) => wire::CallableAssociatedTypeBindingValueV1::Type { ty: self.types.ty(ty)? },
                    crate::impls::AssociatedTypeBindingValue::Dynamic => wire::CallableAssociatedTypeBindingValueV1::Dynamic,
                },
                source_impl: to_stable_impl_with_context(&binding.source_impl, self.types.identity_context()),
                source: export_source_span(&binding.source, self.types.identity_context())?,
            });
        }
        let failures = plan
            .failures
            .iter()
            .map(|failure| {
                Ok(wire::CallableAssociatedTypeBindingFailureV1 {
                    kind: match failure.kind {
                        crate::impls::AssociatedTypeBindingFailureKind::Missing => wire::CallableAssociatedTypeBindingFailureKindV1::Missing,
                        crate::impls::AssociatedTypeBindingFailureKind::Duplicate => wire::CallableAssociatedTypeBindingFailureKindV1::Duplicate,
                        crate::impls::AssociatedTypeBindingFailureKind::Unknown => wire::CallableAssociatedTypeBindingFailureKindV1::Unknown,
                        crate::impls::AssociatedTypeBindingFailureKind::Invalid => wire::CallableAssociatedTypeBindingFailureKindV1::Invalid,
                    },
                    name: failure.name.clone(),
                    reason: failure.reason.clone(),
                    source: export_source_span(&failure.source, self.types.identity_context())?,
                    requirement: failure
                        .requirement
                        .as_ref()
                        .map(|requirement| export_callable_associated_type_requirement_identity(requirement, self.types.identity_context())),
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        Ok(wire::CallableConformanceAssociatedTypePlanV1 {
            impl_id: to_stable_impl_with_context(&plan.impl_id, self.types.identity_context()),
            bindings,
            failures,
            diagnostics: plan
                .diagnostics
                .iter()
                .map(|diagnostic| export_semantic_diagnostic(diagnostic, self.ordinals, self.portable_explanations, self.portable_causes, self.types))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    fn completeness(
        &self,
        state: &crate::impls::ConformanceCompleteness,
    ) -> Result<telos_compiler_artifact::semantic::world::CallableConformanceCompletenessV1, ArtifactError> {
        use crate::impls::ConformanceCompleteness as Native;
        use telos_compiler_artifact::semantic::world as wire;
        Ok(match state {
            Native::Complete => wire::CallableConformanceCompletenessV1::Complete,
            Native::Incomplete { failures } => wire::CallableConformanceCompletenessV1::Incomplete {
                failures: failures
                    .iter()
                    .map(|failure| -> Result<wire::CallableConformanceFailureV1, ArtifactError> {
                        Ok(match failure {
                            crate::impls::ConformanceFailure::Behavioral(failure) => wire::CallableConformanceFailureV1::Behavioral {
                                requirement: export_callable_requirement_identity(&failure.requirement, self.types.identity_context()),
                                reason: failure.reason.clone(),
                            },
                            crate::impls::ConformanceFailure::AssociatedType(failure) => wire::CallableConformanceFailureV1::AssociatedType {
                                failure: wire::CallableAssociatedTypeBindingFailureV1 {
                                    kind: match failure.kind {
                                        crate::impls::AssociatedTypeBindingFailureKind::Missing => wire::CallableAssociatedTypeBindingFailureKindV1::Missing,
                                        crate::impls::AssociatedTypeBindingFailureKind::Duplicate => {
                                            wire::CallableAssociatedTypeBindingFailureKindV1::Duplicate
                                        }
                                        crate::impls::AssociatedTypeBindingFailureKind::Unknown => wire::CallableAssociatedTypeBindingFailureKindV1::Unknown,
                                        crate::impls::AssociatedTypeBindingFailureKind::Invalid => wire::CallableAssociatedTypeBindingFailureKindV1::Invalid,
                                    },
                                    name: failure.name.clone(),
                                    reason: failure.reason.clone(),
                                    source: export_source_span(&failure.source, self.types.identity_context())?,
                                    requirement: failure
                                        .requirement
                                        .as_ref()
                                        .map(|requirement| export_callable_associated_type_requirement_identity(requirement, self.types.identity_context())),
                                },
                            },
                        })
                    })
                    .collect::<Result<Vec<_>, ArtifactError>>()?,
            },
            Native::Unknown(reason) => wire::CallableConformanceCompletenessV1::Unknown {
                reason: export_unknown_reason(reason),
            },
            Native::Blocked(reason) => wire::CallableConformanceCompletenessV1::Blocked {
                reason: export_callable_block_reason(reason, self.types)?,
            },
            Native::Dynamic(obligation) => wire::CallableConformanceCompletenessV1::Dynamic {
                reason: obligation.reason.clone().into_boxed_str(),
            },
            Native::Cancelled => wire::CallableConformanceCompletenessV1::Cancelled,
            Native::BudgetExceeded(report) => wire::CallableConformanceCompletenessV1::BudgetExceeded {
                report: export_binding_budget(report),
            },
            Native::InternalFailure(message) => wire::CallableConformanceCompletenessV1::InternalFailure { message: message.clone() },
            // The wire schema has no coherence-conflict slot, and this partial
            // state must never publish as executable authority. Publishing it as
            // an internal-failure terminal keeps it unresolved without inventing
            // a new wire format.
            Native::CoherenceConflict(impls) => wire::CallableConformanceCompletenessV1::InternalFailure {
                message: format!("coherence conflict among {} implementations", impls.len()).into_boxed_str(),
            },
        })
    }
}

fn export_binding_consistency(
    consistency: &crate::checker::binding::BindingConsistency,
    types: &TypeExportContext<'_>,
) -> Result<CallableBindingConsistencyV1, ArtifactError> {
    use crate::checker::binding::{AssumptionBasis, BindingConsistency};
    Ok(match consistency {
        BindingConsistency::Unconstrained => CallableBindingConsistencyV1::Unconstrained,
        BindingConsistency::Validated => CallableBindingConsistencyV1::Validated,
        BindingConsistency::Assumed { basis } => CallableBindingConsistencyV1::Assumed {
            basis: match basis {
                AssumptionBasis::MissingValueEvidence(reason) => CallableBindingAssumptionBasisV1::MissingValueEvidence {
                    reason: export_unknown_reason(reason),
                },
                AssumptionBasis::CallableParameterContract => CallableBindingAssumptionBasisV1::CallableParameterContract,
                AssumptionBasis::ContextualParameterContract => CallableBindingAssumptionBasisV1::ContextualParameterContract,
                AssumptionBasis::DerivedEvidence(origin) => CallableBindingAssumptionBasisV1::DerivedEvidence {
                    origin: match origin {
                        EvidenceOrigin::Syntax => EvidenceOriginV1::Syntax,
                        EvidenceOrigin::DeclarationSemantics => EvidenceOriginV1::DeclarationSemantics,
                        EvidenceOrigin::ConstructorSemantics => EvidenceOriginV1::ConstructorSemantics,
                        EvidenceOrigin::CallableSignature => EvidenceOriginV1::CallableSignature,
                        EvidenceOrigin::NativeSignature => EvidenceOriginV1::NativeSignature,
                        EvidenceOrigin::DeveloperAnnotation => EvidenceOriginV1::DeveloperAnnotation,
                        EvidenceOrigin::GenericInference => EvidenceOriginV1::GenericInference,
                        EvidenceOrigin::Flow => EvidenceOriginV1::Flow,
                        EvidenceOrigin::FieldLifecycle => EvidenceOriginV1::FieldLifecycle,
                        EvidenceOrigin::ContextualDerivation => EvidenceOriginV1::ContextualDerivation,
                        EvidenceOrigin::PatternDecomposition => EvidenceOriginV1::PatternDecomposition,
                    },
                },
            },
        },
        BindingConsistency::Refuted { actual, expected, reason } => CallableBindingConsistencyV1::Refuted {
            actual: types.ty(*actual)?,
            expected: types.ty(*expected)?,
            reason: match reason {
                crate::types::relation::RefutationReason::IncompatibleNominal => CallableRefutationReasonV1::IncompatibleNominal,
                crate::types::relation::RefutationReason::TypeMismatch => CallableRefutationReasonV1::TypeMismatch,
                crate::types::relation::RefutationReason::UnionMemberMismatch => CallableRefutationReasonV1::UnionMemberMismatch,
            },
        },
        BindingConsistency::DynamicBoundary { obligation } => CallableBindingConsistencyV1::DynamicBoundary {
            reason: obligation.reason.clone().into_boxed_str(),
        },
        BindingConsistency::Blocked(reason) => CallableBindingConsistencyV1::Blocked {
            reason: export_callable_block_reason(reason, types)?,
        },
        BindingConsistency::Cancelled => CallableBindingConsistencyV1::Cancelled,
        BindingConsistency::BudgetExceeded(report) => CallableBindingConsistencyV1::BudgetExceeded {
            report: export_binding_budget(report),
        },
        BindingConsistency::InternalFailure(message) => CallableBindingConsistencyV1::InternalFailure { message: message.clone() },
    })
}

fn export_callable_binding_contract(
    contract: &crate::checker::binding::BindingContract,
    types: &TypeExportContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::CallableBindingContractV1, ArtifactError> {
    use crate::checker::binding::BindingContractOrigin;
    use telos_compiler_artifact::semantic::world::CallableBindingContractOriginV1 as PortableOrigin;
    Ok(telos_compiler_artifact::semantic::world::CallableBindingContractV1 {
        ty: types.ty(contract.ty)?,
        origin: match contract.origin {
            BindingContractOrigin::SourceAnnotation => PortableOrigin::SourceAnnotation,
            BindingContractOrigin::InferredInitializer => PortableOrigin::InferredInitializer,
            BindingContractOrigin::CallableParameter => PortableOrigin::CallableParameter,
            BindingContractOrigin::ContextualBlockParameter => PortableOrigin::ContextualBlockParameter,
            BindingContractOrigin::PatternBinding => PortableOrigin::PatternBinding,
            BindingContractOrigin::StaticParameter => PortableOrigin::StaticParameter,
        },
        source: contract.source.map(export_source_range).transpose()?,
    })
}

fn export_callable_causal_invalidity(
    invalidity: crate::checker::causal::CausalInvalidity,
    ordinals: &CallableAnalysisOrdinalMap,
) -> Result<CallableCausalInvalidityV1, ArtifactError> {
    Ok(match invalidity {
        crate::checker::causal::CausalInvalidity::Clean => CallableCausalInvalidityV1::Clean,
        crate::checker::causal::CausalInvalidity::One(cause) => CallableCausalInvalidityV1::One {
            cause: *ordinals
                .diagnostic_causes
                .get(&cause)
                .ok_or_else(|| referential("callable fact references an absent diagnostic cause"))?,
        },
        crate::checker::causal::CausalInvalidity::Multiple => CallableCausalInvalidityV1::Multiple,
    })
}

fn export_callable_flow_state(
    flow: &crate::checker::analysis::FlowStateSummary,
    ordinals: &CallableAnalysisOrdinalMap,
    types: &TypeExportContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::CallableFlowStateSummaryV1, ArtifactError> {
    use telos_compiler_artifact::semantic::world as wire;
    let mut bindings = Vec::with_capacity(flow.bindings.len());
    for (binding, summary) in &flow.bindings {
        bindings.push(wire::CallableFlowBindingSummaryV1 {
            binding: *ordinals
                .bindings
                .get(binding)
                .ok_or_else(|| referential("callable flow summary references an absent binding"))?,
            knowledge: export_type_knowledge(&summary.knowledge, types)?,
            contract: summary
                .contract
                .as_ref()
                .map(|contract| export_callable_binding_contract(contract, types))
                .transpose()?,
            consistency: export_binding_consistency(&summary.consistency, types)?,
            mutable: summary.mutable,
            initialization: match summary.initialization {
                crate::checker::flow::InitializationState::Uninitialized => wire::CallableInitializationStateV1::Uninitialized,
                crate::checker::flow::InitializationState::MaybeInitialized => wire::CallableInitializationStateV1::MaybeInitialized,
                crate::checker::flow::InitializationState::DefinitelyInitialized => wire::CallableInitializationStateV1::DefinitelyInitialized,
            },
        });
    }
    bindings.sort_unstable_by_key(|binding| binding.binding);
    let mut fields = Vec::with_capacity(flow.fields.len());
    for (field, summary) in &flow.fields {
        fields.push(wire::CallableFlowFieldSummaryV1 {
            field: wire::StaticFieldDependencyV1 {
                owner: to_stable_declaration_with_context(&field.owner, types.identity_context()),
                side: to_stable_dispatch_side(field.side),
                name: field.name.clone(),
            },
            contract: export_type_knowledge(&summary.contract, types)?,
            current: export_type_knowledge(&summary.current, types)?,
            initialization: match summary.initialization {
                crate::checker::flow::InitializationState::Uninitialized => wire::CallableInitializationStateV1::Uninitialized,
                crate::checker::flow::InitializationState::MaybeInitialized => wire::CallableInitializationStateV1::MaybeInitialized,
                crate::checker::flow::InitializationState::DefinitelyInitialized => wire::CallableInitializationStateV1::DefinitelyInitialized,
            },
            validity: match &summary.validity {
                crate::checker::flow::FieldContractValidity::Unchecked => wire::CallableFieldContractValidityV1::Unchecked,
                crate::checker::flow::FieldContractValidity::Validated => wire::CallableFieldContractValidityV1::Validated,
                crate::checker::flow::FieldContractValidity::Assumed => wire::CallableFieldContractValidityV1::Assumed,
                crate::checker::flow::FieldContractValidity::Refuted => wire::CallableFieldContractValidityV1::Refuted,
                crate::checker::flow::FieldContractValidity::Blocked(reason) => wire::CallableFieldContractValidityV1::Blocked {
                    reason: export_callable_block_reason(reason, types)?,
                },
                crate::checker::flow::FieldContractValidity::DynamicBoundary(obligation) => wire::CallableFieldContractValidityV1::DynamicBoundary {
                    reason: obligation.reason.clone().into_boxed_str(),
                },
            },
            causal_invalidity: export_callable_causal_invalidity(summary.causal_invalidity, ordinals)?,
        });
    }
    fields
        .sort_unstable_by(|left, right| (&left.field.owner, left.field.side, &left.field.name).cmp(&(&right.field.owner, right.field.side, &right.field.name)));
    Ok(wire::CallableFlowStateSummaryV1 {
        bindings,
        fields,
        fact_count: u64::try_from(flow.fact_count).map_err(|_| referential("callable flow fact count exceeds portable range"))?,
    })
}

/// Deterministic, callable-qualified coordinates for every existing body-local
/// identity family. These maps are also the closure boundary used by the
/// eventual wire projection; raw numeric IDs never cross a callable owner.
struct CallableAnalysisOrdinalMap {
    owner: StableCallableRef,
    expressions: BTreeMap<crate::identity::ExpressionId, u32>,
    bindings: BTreeMap<crate::identity::BindingId, u32>,
    flow_nodes: BTreeMap<crate::identity::FlowNodeId, u32>,
    flow_edges: BTreeMap<crate::identity::FlowEdgeId, u32>,
    explanations: BTreeMap<crate::identity::ExplanationId, u32>,
    diagnostic_causes: BTreeMap<crate::identity::DiagnosticCauseId, u32>,
    pattern_sites: BTreeMap<crate::match_semantics::PatternSiteKey, u32>,
}

fn assign_local_ordinals<T: Copy + Ord>(ids: impl IntoIterator<Item = T>) -> Result<BTreeMap<T, u32>, ArtifactError> {
    let mut output = BTreeMap::new();
    for (ordinal, id) in ids.into_iter().enumerate() {
        let ordinal = u32::try_from(ordinal).map_err(|_| referential("callable-local artifact ordinal overflow"))?;
        output.insert(id, ordinal);
    }
    Ok(output)
}

/// Canonical callable-local ordinals for body expression and binding identities.
///
/// Executable side-table producers use this read-only projection instead of
/// independently reproducing semantic artifact identity ordering.
#[derive(Clone, Debug)]
pub struct CallableAnalysisIdentityOrdinals {
    expressions: BTreeMap<crate::identity::ExpressionId, u32>,
    bindings: BTreeMap<crate::identity::BindingId, u32>,
}

impl CallableAnalysisIdentityOrdinals {
    pub fn expression(&self, id: crate::identity::ExpressionId) -> Option<u32> {
        self.expressions.get(&id).copied()
    }

    pub fn expressions(&self) -> impl Iterator<Item = (crate::identity::ExpressionId, u32)> + '_ {
        self.expressions.iter().map(|(id, ordinal)| (*id, *ordinal))
    }

    pub fn binding(&self, id: crate::identity::BindingId) -> Option<u32> {
        self.bindings.get(&id).copied()
    }

    pub fn bindings(&self) -> impl Iterator<Item = (crate::identity::BindingId, u32)> + '_ {
        self.bindings.iter().map(|(id, ordinal)| (*id, *ordinal))
    }
}

/// Builds canonical body-local expression and binding ordinals for one
/// callable analysis, with the same owner checks and ordering as semantic
/// artifact export.
pub fn callable_analysis_identity_ordinals(
    callable: &crate::identity::CallableId,
    analysis: &crate::checker::analysis::CallableAnalysis,
) -> Result<CallableAnalysisIdentityOrdinals, ArtifactError> {
    if analysis.callable != *callable {
        return Err(referential("callable analysis table key does not match its owner"));
    }
    let body_ids = analysis
        .expressions
        .keys()
        .map(|expression| expression.owner)
        .collect::<std::collections::BTreeSet<_>>();
    if body_ids.len() > 1 {
        return Err(referential("callable analysis contains expression identities from multiple bodies"));
    }
    for (id, expression) in &analysis.expressions {
        if id != &expression.id {
            return Err(referential("callable expression map key disagrees with its owner record"));
        }
    }
    for (id, binding) in &analysis.bindings {
        if id != &binding.binding {
            return Err(referential("callable binding map key disagrees with its owner record"));
        }
    }
    Ok(CallableAnalysisIdentityOrdinals {
        expressions: assign_local_ordinals(analysis.expressions.keys().copied())?,
        bindings: assign_local_ordinals(analysis.bindings.keys().copied())?,
    })
}

impl CallableAnalysisOrdinalMap {
    fn local_counts(&self) -> [usize; 7] {
        [
            self.expressions.len(),
            self.bindings.len(),
            self.flow_nodes.len(),
            self.flow_edges.len(),
            self.explanations.len(),
            self.diagnostic_causes.len(),
            self.pattern_sites.len(),
        ]
    }

    fn new(
        callable: &crate::identity::CallableId,
        analysis: &crate::checker::analysis::CallableAnalysis,
        identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
    ) -> Result<Self, ArtifactError> {
        use crate::checker::analysis::{AnalysisStatus, CallableAnalysisStatus};
        use crate::checker::causal::CausalInvalidity;
        use crate::explain::node::EvidenceRef;

        if !analysis.internal_incidents.is_empty() || matches!(analysis.status, CallableAnalysisStatus::InternalFailure(_)) {
            return Err(referential("canonical callable analysis cannot contain internal incidents"));
        }
        let local_ordinals = callable_analysis_identity_ordinals(callable, analysis)?;
        for (_id, expression) in &analysis.expressions {
            if expression.call.is_some() {
                return Err(referential("call-resolution handle has no canonical artifact owner"));
            }
        }
        for (id, node) in analysis.flow_graph.node_entries() {
            if id != &node.id {
                return Err(referential("callable flow-node map key disagrees with its owner record"));
            }
        }
        for (id, edge) in analysis.flow_graph.edge_entries() {
            if id != &edge.id {
                return Err(referential("callable flow-edge map key disagrees with its owner record"));
            }
            if edge.predicate.is_some() {
                return Err(referential("flow predicate handle has no canonical artifact owner"));
            }
        }

        let expressions = local_ordinals.expressions;
        let bindings = local_ordinals.bindings;
        let flow_nodes = assign_local_ordinals(analysis.flow_graph.node_ids().copied())?;
        let flow_edges = assign_local_ordinals(analysis.flow_graph.edge_ids().copied())?;
        let explanations = assign_local_ordinals(analysis.explanations.iter().map(|(id, _)| *id))?;
        let pattern_sites = assign_local_ordinals(analysis.pattern_site_resolutions.keys().copied())?;

        fn add_cause(causes: &mut std::collections::BTreeSet<crate::identity::DiagnosticCauseId>, cause: crate::identity::DiagnosticCauseId) {
            causes.insert(cause);
        }
        fn add_causal(causes: &mut std::collections::BTreeSet<crate::identity::DiagnosticCauseId>, causal: CausalInvalidity) {
            if let CausalInvalidity::One(cause) = causal {
                causes.insert(cause);
            }
        }
        let mut causes = std::collections::BTreeSet::new();
        for expression in analysis.expressions.values() {
            match &expression.status {
                AnalysisStatus::Invalid(cause) => add_cause(&mut causes, *cause),
                AnalysisStatus::Suppressed(crate::checker::causal::SuppressionCause::One(cause)) => add_cause(&mut causes, *cause),
                AnalysisStatus::InternalFailure(_) => return Err(referential("expression internal incident has no canonical artifact owner")),
                _ => {}
            }
            add_causal(&mut causes, expression.causal_invalidity);
        }
        for binding in analysis.bindings.values() {
            add_causal(&mut causes, binding.causal_invalidity);
        }
        for exit in &analysis.exits.normal_returns {
            match &exit.status {
                AnalysisStatus::Invalid(cause) => add_cause(&mut causes, *cause),
                AnalysisStatus::Suppressed(crate::checker::causal::SuppressionCause::One(cause)) => add_cause(&mut causes, *cause),
                AnalysisStatus::InternalFailure(_) => return Err(referential("exit internal incident has no canonical artifact owner")),
                _ => {}
            }
            add_causal(&mut causes, exit.causal_invalidity);
        }
        for field in analysis
            .entry_flow
            .fields
            .values()
            .chain(analysis.exits.normal_returns.iter().flat_map(|exit| exit.flow.fields.values()))
            .chain(analysis.exits.throws.iter().flat_map(|flow| flow.fields.values()))
        {
            add_causal(&mut causes, field.causal_invalidity);
        }
        for diagnostic in analysis.diagnostics.iter() {
            if let Some(cause) = diagnostic.root_cause {
                add_cause(&mut causes, cause);
            }
        }
        for (_, node) in analysis.explanations.iter() {
            for evidence in &node.evidence {
                if let EvidenceRef::Suppressed { cause } = evidence {
                    add_cause(&mut causes, *cause);
                }
            }
        }
        let diagnostic_causes = assign_local_ordinals(causes)?;

        let has_binding = |id: &crate::identity::BindingId| bindings.contains_key(id);
        let has_explanation = |id: &crate::identity::ExplanationId| explanations.contains_key(id);
        let has_cause = |id: &crate::identity::DiagnosticCauseId| diagnostic_causes.contains_key(id);

        for expression in analysis.expressions.values() {
            if expression.binding_read.is_some_and(|id| !has_binding(&id))
                || expression.binding_write.is_some_and(|id| !has_binding(&id))
                || expression.explanation.is_some_and(|id| !has_explanation(&id))
            {
                return Err(referential("callable expression references an absent binding or explanation"));
            }
            match expression.status {
                AnalysisStatus::Invalid(cause) | AnalysisStatus::Suppressed(crate::checker::causal::SuppressionCause::One(cause)) if !has_cause(&cause) => {
                    return Err(referential("callable expression references an absent diagnostic cause"));
                }
                _ => {}
            }
            if let CausalInvalidity::One(cause) = expression.causal_invalidity
                && !has_cause(&cause)
            {
                return Err(referential("callable expression causal state references an absent diagnostic cause"));
            }
        }
        for binding in analysis.bindings.values() {
            if binding.explanation.is_some_and(|id| !has_explanation(&id)) {
                return Err(referential("callable binding references an absent explanation"));
            }
            if let CausalInvalidity::One(cause) = binding.causal_invalidity
                && !has_cause(&cause)
            {
                return Err(referential("callable binding causal state references an absent diagnostic cause"));
            }
        }
        for edge in analysis.flow_graph.edges() {
            if !flow_nodes.contains_key(&edge.source) || !flow_nodes.contains_key(&edge.target) {
                return Err(referential("callable flow edge references an absent node"));
            }
            let source = analysis.flow_graph.node(&edge.source).expect("validated source node");
            let target = analysis.flow_graph.node(&edge.target).expect("validated target node");
            if !source.successors.contains(&edge.id) || !target.predecessors.contains(&edge.id) {
                return Err(referential("callable flow edge is missing from its endpoint adjacency index"));
            }
        }
        for node in analysis.flow_graph.nodes() {
            if node.predecessors.windows(2).any(|pair| pair[0] >= pair[1])
                || node.successors.windows(2).any(|pair| pair[0] >= pair[1])
                || node
                    .predecessors
                    .iter()
                    .any(|edge| !flow_edges.contains_key(edge) || analysis.flow_graph.edge(edge).is_none_or(|flow_edge| flow_edge.target != node.id))
                || node
                    .successors
                    .iter()
                    .any(|edge| !flow_edges.contains_key(edge) || analysis.flow_graph.edge(edge).is_none_or(|flow_edge| flow_edge.source != node.id))
            {
                return Err(referential("callable flow node references an absent edge"));
            }
        }
        if analysis.flow_graph.entry().is_some_and(|entry| !flow_nodes.contains_key(&entry))
            || analysis.flow_graph.exits().iter().any(|exit| !flow_nodes.contains_key(exit))
        {
            return Err(referential("callable flow graph entry or exit references an absent node"));
        }
        for (id, node) in analysis.explanations.iter() {
            if id != &node.id {
                return Err(referential("callable explanation map key disagrees with its node identity"));
            }
            if node.parents.iter().any(|parent| !has_explanation(parent)) {
                return Err(referential("callable explanation references an absent parent"));
            }
            for evidence in &node.evidence {
                match evidence {
                    EvidenceRef::CallResolution(_) => return Err(referential("explanation call-resolution handle has no canonical artifact owner")),
                    EvidenceRef::BindingVersion { binding, .. } if !has_binding(binding) => {
                        return Err(referential("callable explanation references an absent binding"));
                    }
                    EvidenceRef::Suppressed { cause } if !has_cause(cause) => {
                        return Err(referential("callable explanation references an absent diagnostic cause"));
                    }
                    _ => {}
                }
            }
        }
        if analysis.return_explanation.is_some_and(|id| !has_explanation(&id)) {
            return Err(referential("callable return references an absent explanation"));
        }
        for diagnostic in analysis.diagnostics.iter() {
            if diagnostic.root_cause.is_some_and(|id| !has_cause(&id))
                || diagnostic
                    .explanations
                    .iter()
                    .any(|reference| &reference.callable != callable || !has_explanation(&reference.explanation))
            {
                return Err(referential("callable diagnostic references an absent owner-local cause or explanation"));
            }
        }
        for exit in &analysis.exits.normal_returns {
            if exit
                .direct_result_dependency
                .as_ref()
                .is_some_and(|dependency| !analysis.dependencies.contains(dependency))
            {
                return Err(referential("callable return references an absent direct-result dependency"));
            }
        }
        for flow in std::iter::once(&analysis.entry_flow)
            .chain(analysis.exits.normal_returns.iter().map(|exit| &exit.flow))
            .chain(analysis.exits.throws.iter())
        {
            if flow.bindings.keys().any(|binding| !has_binding(binding)) {
                return Err(referential("callable flow state references an absent binding"));
            }
        }

        Ok(Self {
            owner: to_stable_callable_with_context(callable, identity),
            expressions,
            bindings,
            flow_nodes,
            flow_edges,
            explanations,
            diagnostic_causes,
            pattern_sites,
        })
    }
}

fn export_callable_analysis_record(
    callable_id: &crate::identity::CallableId,
    analysis: &crate::checker::analysis::CallableAnalysis,
    binding_source_authorities: &std::collections::BTreeMap<crate::identity::BindingId, CallableBindingSourceAuthority>,
    types: &TypeExportContext<'_>,
    store: &TypeStore,
    data_semantics: &crate::data_semantics::DataSemanticTable,
    limits: &ValidationLimits,
) -> Result<CallableAnalysisRecordV1, ArtifactError> {
    if analysis.callable != *callable_id {
        return Err(referential("callable analysis table key does not match its owner"));
    }
    if let Err(violation) = crate::checker::analysis::validate_executable_semantic_authority(analysis) {
        return Err(referential(format!(
            "complete callable {callable_id:?} contains required unresolved name `{}` at {:?}",
            violation.name, violation.source
        )));
    }
    let ordinals = CallableAnalysisOrdinalMap::new(callable_id, analysis, types.identity_context())?;
    if analysis.binding_origins.len() != analysis.bindings.len()
        || analysis.binding_origins.keys().any(|binding| !ordinals.bindings.contains_key(binding))
        || ordinals.bindings.keys().any(|binding| !analysis.binding_origins.contains_key(binding))
    {
        return Err(referential("callable binding storage-origin map is incomplete or contains a foreign binding"));
    }
    if binding_source_authorities.keys().any(|binding| !ordinals.bindings.contains_key(binding)) {
        return Err(referential("callable source authority references an absent owner-local binding"));
    }
    let flow_nodes = analysis
        .flow_graph
        .nodes()
        .map(|node| {
            use telos_compiler_artifact::semantic::world::{CallableFlowNodeKindV1, CallableFlowNodeV1};
            let kind = match node.kind {
                crate::checker::flow::graph::FlowNodeKind::Entry => CallableFlowNodeKindV1::Entry,
                crate::checker::flow::graph::FlowNodeKind::Exit => CallableFlowNodeKindV1::Exit,
                crate::checker::flow::graph::FlowNodeKind::Statement(index) => CallableFlowNodeKindV1::Statement {
                    index: u32::try_from(index).map_err(|_| referential("flow statement index exceeds portable range"))?,
                },
                crate::checker::flow::graph::FlowNodeKind::BranchCondition => CallableFlowNodeKindV1::BranchCondition,
                crate::checker::flow::graph::FlowNodeKind::LoopHeader => CallableFlowNodeKindV1::LoopHeader,
                crate::checker::flow::graph::FlowNodeKind::Join => CallableFlowNodeKindV1::Join,
                crate::checker::flow::graph::FlowNodeKind::Throw => CallableFlowNodeKindV1::Throw,
                crate::checker::flow::graph::FlowNodeKind::Unreachable => CallableFlowNodeKindV1::Unreachable,
            };
            Ok(CallableFlowNodeV1 {
                kind,
                range: telos_compiler_artifact::module_world::SpanV1 {
                    start: u64::try_from(node.range.start).map_err(|_| referential("flow node range start exceeds portable range"))?,
                    end: u64::try_from(node.range.end).map_err(|_| referential("flow node range end exceeds portable range"))?,
                },
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let flow_edges = analysis
        .flow_graph
        .edges()
        .map(|edge| {
            use telos_compiler_artifact::semantic::world::CallableFlowEdgeKindV1;
            let kind = match edge.kind {
                crate::checker::flow::graph::FlowEdgeKind::Normal => CallableFlowEdgeKindV1::Normal,
                crate::checker::flow::graph::FlowEdgeKind::TrueBranch => CallableFlowEdgeKindV1::TrueBranch,
                crate::checker::flow::graph::FlowEdgeKind::FalseBranch => CallableFlowEdgeKindV1::FalseBranch,
                crate::checker::flow::graph::FlowEdgeKind::BackEdge => CallableFlowEdgeKindV1::BackEdge,
                crate::checker::flow::graph::FlowEdgeKind::Break => CallableFlowEdgeKindV1::Break,
                crate::checker::flow::graph::FlowEdgeKind::Continue => CallableFlowEdgeKindV1::Continue,
                crate::checker::flow::graph::FlowEdgeKind::Return => CallableFlowEdgeKindV1::Return,
                crate::checker::flow::graph::FlowEdgeKind::Throw => CallableFlowEdgeKindV1::Throw,
                crate::checker::flow::graph::FlowEdgeKind::Unreachable => CallableFlowEdgeKindV1::Unreachable,
            };
            Ok(telos_compiler_artifact::semantic::world::CallableFlowEdgeV1 {
                source: ordinals.flow_nodes[&edge.source],
                target: ordinals.flow_nodes[&edge.target],
                kind,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let flow_graph = telos_compiler_artifact::semantic::world::CallableFlowGraphV1 {
        nodes: flow_nodes,
        edges: flow_edges,
        entry: analysis.flow_graph.entry().map(|entry| ordinals.flow_nodes[&entry]),
        exits: analysis.flow_graph.exits().iter().map(|exit| ordinals.flow_nodes[exit]).collect(),
    };
    let mut conformance_export = CallableConformanceEvidenceExport {
        types,
        store,
        ordinals: Some(&ordinals),
        portable_explanations: None,
        portable_causes: None,
        max_nodes: limits.max_semantic_entries_per_family,
        max_depth: limits.max_recursion_depth,
        active_arc_addresses: std::collections::HashSet::new(),
        nodes: Vec::new(),
    };
    let mut expressions = Vec::with_capacity(analysis.expressions.len());
    let mut ordered_expressions = analysis.expressions.iter().collect::<Vec<_>>();
    ordered_expressions.sort_unstable_by_key(|(expression_id, _)| ordinals.expressions[expression_id]);
    for (expression_id, expression) in ordered_expressions {
        if expression.call.is_some() {
            return Err(referential("call resolution ids have no admitted portable callable owner"));
        }
        let trait_dispatch_candidates = expression
            .trait_dispatch_candidates
            .as_ref()
            .map(|candidates| {
                candidates
                    .iter()
                    .map(|candidate| export_callable_trait_dispatch_candidate(candidate, &mut conformance_export, 0))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        let contextual_realization = expression
            .contextual_realization
            .as_deref()
            .map(|realization| export_callable_contextual_realization(realization, &ordinals, &mut conformance_export))
            .transpose()?
            .map(Box::new);
        let status = export_callable_expression_status(&expression.status, &ordinals, types)?;
        let range = telos_compiler_artifact::module_world::SpanV1 {
            start: u64::try_from(expression.range.start).map_err(|_| referential("callable expression range start exceeds portable range"))?,
            end: u64::try_from(expression.range.end).map_err(|_| referential("callable expression range end exceeds portable range"))?,
        };
        let knowledge = export_type_knowledge(&expression.knowledge, types)?;
        let causal_invalidity = match expression.causal_invalidity {
            crate::checker::causal::CausalInvalidity::Clean => CallableCausalInvalidityV1::Clean,
            crate::checker::causal::CausalInvalidity::One(cause) => CallableCausalInvalidityV1::One {
                cause: *ordinals
                    .diagnostic_causes
                    .get(&cause)
                    .ok_or_else(|| referential("callable expression causal state references an absent diagnostic cause"))?,
            },
            crate::checker::causal::CausalInvalidity::Multiple => CallableCausalInvalidityV1::Multiple,
        };
        let binding_read_safety = expression.binding_read_safety.map(|safety| match safety {
            crate::checker::flow::BindingReadSafety::ProvenInitialized => {
                telos_compiler_artifact::semantic::world::CallableBindingReadSafetyV1::ProvenInitialized
            }
            crate::checker::flow::BindingReadSafety::DefinitelyUninitialized => {
                telos_compiler_artifact::semantic::world::CallableBindingReadSafetyV1::DefinitelyUninitialized
            }
            crate::checker::flow::BindingReadSafety::RuntimeCheckRequired => {
                telos_compiler_artifact::semantic::world::CallableBindingReadSafetyV1::RuntimeCheckRequired
            }
        });
        let binding_read = expression
            .binding_read
            .map(|binding| {
                ordinals
                    .bindings
                    .get(&binding)
                    .copied()
                    .ok_or_else(|| referential("callable expression reads an absent owner-local binding"))
            })
            .transpose()?;
        let binding_write = expression
            .binding_write
            .map(|binding| {
                ordinals
                    .bindings
                    .get(&binding)
                    .copied()
                    .ok_or_else(|| referential("callable expression writes an absent owner-local binding"))
            })
            .transpose()?;
        let denotation = expression
            .denotation
            .as_ref()
            .map(|denotation| export_semantic_denotation(denotation, types))
            .transpose()?;
        let call_specialization = expression
            .call_specialization
            .as_ref()
            .map(|specialization| -> Result<_, ArtifactError> {
                if expression.callable.as_ref().is_some_and(|callable| callable != &specialization.callable) {
                    return Err(referential("call specialization target disagrees with its expression callable"));
                }
                let mut bindings = specialization
                    .bindings
                    .iter()
                    .map(|(parameter, argument)| {
                        let argument = match argument {
                            crate::types::store::StaticArgument::Term(term) => {
                                telos_compiler_artifact::semantic::type_store::StaticArgumentV1::Term { term: types.ty(*term)? }
                            }
                            crate::types::store::StaticArgument::RecordRow(row) => {
                                telos_compiler_artifact::semantic::type_store::StaticArgumentV1::RecordRow { row: types.row(*row)? }
                            }
                            crate::types::store::StaticArgument::DynamicType => telos_compiler_artifact::semantic::type_store::StaticArgumentV1::DynamicType,
                            crate::types::store::StaticArgument::Value(_) => types.args(std::slice::from_ref(argument))?.remove(0),
                        };
                        Ok(CallableStaticArgumentBindingV1 {
                            parameter: types.parameter(*parameter)?,
                            argument,
                        })
                    })
                    .collect::<Result<Vec<_>, ArtifactError>>()?;
                bindings.sort_unstable_by_key(|binding| binding.parameter);
                if bindings.windows(2).any(|pair| pair[0].parameter == pair[1].parameter) {
                    return Err(referential("call specialization has duplicate static-argument parameters"));
                }
                let conformances = specialization
                    .conformances
                    .iter()
                    .map(|binding| conformance_export.binding(binding, 0))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(CallableCallSpecializationV1 {
                    callable: to_stable_callable_with_context(&specialization.callable, types.identity_context()),
                    bindings,
                    conformances,
                })
            })
            .transpose()?;
        let conditional_capability = expression
            .conditional_capability
            .as_ref()
            .map(|capability| {
                if expression.conditional_dispatch.as_ref() != Some(&capability.selection) {
                    return Err(referential("conditional call capability disagrees with its expression dispatch selection"));
                }
                conformance_export.conditional_capability(capability, 0)
            })
            .transpose()?;
        let trait_dispatch = expression
            .trait_dispatch
            .as_ref()
            .map(|site| conformance_export.trait_dispatch_site(site, 0))
            .transpose()?
            .map(Box::new);
        expressions.push(CallableExpressionRowV1 {
            ordinal: ordinals.expressions[expression_id],
            range,
            knowledge,
            callable: expression
                .callable
                .as_ref()
                .map(|value| to_stable_callable_with_context(value, types.identity_context())),
            conditional_dispatch: expression
                .conditional_dispatch
                .as_ref()
                .map(|selection| export_conditional_dispatch_selection(selection, types.identity_context())),
            conditional_capability,
            trait_dispatch,
            trait_dispatch_candidates,
            contextual_realization,
            status,
            causal_invalidity,
            explanation: expression
                .explanation
                .map(|explanation| {
                    ordinals
                        .explanations
                        .get(&explanation)
                        .copied()
                        .ok_or_else(|| referential("callable expression references an absent explanation"))
                })
                .transpose()?,
            binding_read_safety,
            binding_read,
            binding_write,
            denotation,
            call_specialization,
        });
    }
    expressions.sort_unstable_by_key(|expression| expression.ordinal);

    let mut bindings = Vec::with_capacity(analysis.bindings.len());
    for (binding_id, state) in analysis.bindings.iter() {
        let origin = match analysis.binding_origins.get(binding_id) {
            Some(origin) => origin,
            None => return Err(referential("callable binding is missing its storage origin")),
        };
        let denotation = state
            .denotation
            .as_ref()
            .map(|denotation| export_semantic_denotation(denotation, types))
            .transpose()?;
        let range = telos_compiler_artifact::module_world::SpanV1 {
            start: u64::try_from(state.range.start).map_err(|_| referential("callable binding range start exceeds portable range"))?,
            end: u64::try_from(state.range.end).map_err(|_| referential("callable binding range end exceeds portable range"))?,
        };
        let contract = state
            .contract
            .as_ref()
            .map(|contract| -> Result<_, ArtifactError> {
                let source = contract
                    .source
                    .map(|source| -> Result<_, ArtifactError> {
                        Ok(telos_compiler_artifact::module_world::SpanV1 {
                            start: u64::try_from(source.start).map_err(|_| referential("callable binding contract source start exceeds portable range"))?,
                            end: u64::try_from(source.end).map_err(|_| referential("callable binding contract source end exceeds portable range"))?,
                        })
                    })
                    .transpose()?;
                Ok(telos_compiler_artifact::semantic::world::CallableBindingContractV1 {
                    ty: types.ty(contract.ty)?,
                    origin: match contract.origin {
                        crate::checker::binding::BindingContractOrigin::SourceAnnotation => CallableBindingContractOriginV1::SourceAnnotation,
                        crate::checker::binding::BindingContractOrigin::InferredInitializer => CallableBindingContractOriginV1::InferredInitializer,
                        crate::checker::binding::BindingContractOrigin::CallableParameter => CallableBindingContractOriginV1::CallableParameter,
                        crate::checker::binding::BindingContractOrigin::ContextualBlockParameter => CallableBindingContractOriginV1::ContextualBlockParameter,
                        crate::checker::binding::BindingContractOrigin::PatternBinding => CallableBindingContractOriginV1::PatternBinding,
                        crate::checker::binding::BindingContractOrigin::StaticParameter => CallableBindingContractOriginV1::StaticParameter,
                    },
                    source,
                })
            })
            .transpose()?;
        let causal_invalidity = match state.causal_invalidity {
            crate::checker::causal::CausalInvalidity::Clean => CallableCausalInvalidityV1::Clean,
            crate::checker::causal::CausalInvalidity::One(cause) => CallableCausalInvalidityV1::One {
                cause: *ordinals
                    .diagnostic_causes
                    .get(&cause)
                    .ok_or_else(|| referential("callable binding causal state references an absent diagnostic cause"))?,
            },
            crate::checker::causal::CausalInvalidity::Multiple => CallableCausalInvalidityV1::Multiple,
        };
        let authority = export_binding_authority(origin, binding_source_authorities.get(binding_id), types.identity_context())?;
        bindings.push(CallableBindingRowV1 {
            ordinal: ordinals.bindings[binding_id],
            name: state.name.clone(),
            parameter: state.parameter.as_ref().map(|parameter| CallableParameterIdentityV1 {
                callable: to_stable_callable_with_context(&parameter.callable, types.identity_context()),
                index: parameter.index,
            }),
            range,
            contract,
            current: export_type_knowledge(&state.current, types)?,
            denotation,
            consistency: export_binding_consistency(&state.consistency, types)?,
            causal_invalidity,
            mutable: state.mutable,
            initialization: match state.initialization {
                crate::checker::flow::InitializationState::Uninitialized => CallableInitializationStateV1::Uninitialized,
                crate::checker::flow::InitializationState::MaybeInitialized => CallableInitializationStateV1::MaybeInitialized,
                crate::checker::flow::InitializationState::DefinitelyInitialized => CallableInitializationStateV1::DefinitelyInitialized,
            },
            version: state.version,
            explanation: state
                .explanation
                .map(|explanation| {
                    ordinals
                        .explanations
                        .get(&explanation)
                        .copied()
                        .ok_or_else(|| referential("callable binding references an absent explanation"))
                })
                .transpose()?,
            authority,
        });
    }
    bindings.sort_unstable_by_key(|binding| binding.ordinal);

    use telos_compiler_artifact::semantic::world as wire;
    let mut for_iteration_lanes = Vec::with_capacity(analysis.for_iteration_lanes.len());
    for (expression, lane) in analysis.for_iteration_lanes.iter() {
        if expression != &lane.source_expression {
            return Err(referential("for-iteration lane key disagrees with its source expression"));
        }
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("for-iteration lane references an absent owner-local expression"))?;
        for_iteration_lanes.push(wire::CallableForIterationLaneV1 {
            expression,
            source_range: export_source_range(lane.source_range)?,
            source_type: types.ty(lane.source_type)?,
            item_type: types.ty(lane.item_type)?,
            iterator_type: types.ty(lane.iterator_type)?,
            iterator: conformance_export.for_iteration_requirement(&lane.iterator, 0)?,
            next: conformance_export.for_iteration_requirement(&lane.next, 0)?,
        });
    }
    for_iteration_lanes.sort_unstable_by_key(|lane| lane.expression);

    let mut positional_expansions = Vec::with_capacity(analysis.positional_expansions.len());
    for (expression, expansion) in analysis.positional_expansions.iter() {
        if expression != &expansion.source_expression {
            return Err(referential("positional expansion key disagrees with its source expression"));
        }
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("positional expansion references an absent owner-local expression"))?;
        positional_expansions.push(wire::CallablePositionalExpansionV1 {
            expression,
            source_range: export_source_range(expansion.source_range)?,
            source_type: types.ty(expansion.source_type)?,
            item_type: types.ty(expansion.item_type)?,
            iterator_type: types.ty(expansion.iterator_type)?,
            iterator: conformance_export.for_iteration_requirement(&expansion.iterator, 0)?,
            next: conformance_export.for_iteration_requirement(&expansion.next, 0)?,
        });
    }
    positional_expansions.sort_unstable_by_key(|expansion| expansion.expression);
    let mut known_invalid_positional_expansions = Vec::with_capacity(analysis.known_invalid_positional_expansions.len());
    for (expression, expansion) in analysis.known_invalid_positional_expansions.iter() {
        if expression != &expansion.source_expression {
            return Err(referential("known-invalid positional expansion key disagrees with its source expression"));
        }
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("known-invalid positional expansion references an absent owner-local expression"))?;
        known_invalid_positional_expansions.push(wire::CallableKnownInvalidPositionalExpansionV1 {
            expression,
            source_range: export_source_range(expansion.source_range)?,
            source_type: types.ty(expansion.source_type)?,
        });
    }
    known_invalid_positional_expansions.sort_unstable_by_key(|expansion| expansion.expression);
    let mut type_tests = Vec::with_capacity(analysis.type_tests.len());
    for (expression, test) in analysis.type_tests.iter() {
        if expression != &test.expression {
            return Err(referential("type-test key disagrees with its expression"));
        }
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("type test references an absent owner-local expression"))?;
        let classification = match &test.classification {
            crate::checker::type_test::TypeTestClassification::ProvenTrue => wire::CallableTypeTestClassificationV1::ProvenTrue,
            crate::checker::type_test::TypeTestClassification::ProvenFalse => wire::CallableTypeTestClassificationV1::ProvenFalse,
            crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::NominalAncestry { classes }) => {
                wire::CallableTypeTestClassificationV1::NominalAncestry {
                    classes: classes
                        .iter()
                        .map(|class| to_stable_declaration_with_context(class, types.identity_context()))
                        .collect(),
                }
            }
            crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::Reified { target, viewer }) => {
                wire::CallableTypeTestClassificationV1::Reified {
                    target: types.ty(*target)?,
                    viewer: to_stable_module_with_context(viewer, types.identity_context()),
                }
            }
            crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::Surface {
                classes,
                surfaces,
                viewer,
            }) => {
                let mut exported_surfaces = Vec::with_capacity(surfaces.len());
                for surface in surfaces.iter() {
                    exported_surfaces.push(types.ty(*surface)?);
                }
                wire::CallableTypeTestClassificationV1::Surface {
                    classes: classes
                        .iter()
                        .map(|class| to_stable_declaration_with_context(class, types.identity_context()))
                        .collect(),
                    surfaces: exported_surfaces,
                    viewer: to_stable_module_with_context(viewer, types.identity_context()),
                }
            }
            crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::RuntimeCarrier {
                binding,
                carrier_type,
                bound,
                viewer,
            }) => {
                let crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding {
                    binding: target_binding,
                    carrier_type: target_carrier,
                    upper_bound,
                } = test.target
                else {
                    return Err(referential("runtime-carrier classification disagrees with static type-test target"));
                };
                if target_binding != *binding || target_carrier != *carrier_type || upper_bound != *bound {
                    return Err(referential("runtime-carrier classification disagrees with runtime target binding"));
                }
                let binding = *ordinals
                    .bindings
                    .get(binding)
                    .ok_or_else(|| referential("runtime-carrier type test references an absent owner-local binding"))?;
                wire::CallableTypeTestClassificationV1::RuntimeCarrier {
                    binding,
                    carrier_type: types.ty(*carrier_type)?,
                    bound: types.ty(*bound)?,
                    viewer: to_stable_module_with_context(viewer, types.identity_context()),
                }
            }
        };
        if !matches!(classification, wire::CallableTypeTestClassificationV1::RuntimeCarrier { .. })
            && matches!(test.target, crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { .. })
        {
            return Err(referential("runtime target binding requires runtime-carrier classification"));
        }
        type_tests.push(wire::CallableTypeTestV1 {
            expression,
            source_range: export_source_range(test.source_range)?,
            subject_type: test.subject_type.map(|ty| types.ty(ty)).transpose()?,
            target_type: types.ty(test.upper_bound_type())?,
            negated: test.negated,
            classification,
        });
    }
    type_tests.sort_unstable_by_key(|test| test.expression);

    let mut existential_coercions = Vec::with_capacity(analysis.existential_coercions.len());
    for (range, coercion) in analysis.existential_coercions.iter() {
        if range != &coercion.source_range {
            return Err(referential("existential coercion key disagrees with its source range"));
        }
        existential_coercions.push(wire::CallableExistentialCoercionV1 {
            source_range: export_source_range(coercion.source_range)?,
            subject_type: types.ty(coercion.subject_type)?,
            target_type: types.ty(coercion.target_type)?,
            kind: match coercion.kind {
                crate::checker::existential_coercion::ExistentialCoercionKind::Pack => wire::CallableExistentialCoercionKindV1::Pack,
                crate::checker::existential_coercion::ExistentialCoercionKind::Upcast => wire::CallableExistentialCoercionKindV1::Upcast,
                crate::checker::existential_coercion::ExistentialCoercionKind::Checked => wire::CallableExistentialCoercionKindV1::Checked,
            },
        });
    }
    existential_coercions.sort_unstable_by_key(|coercion| (coercion.source_range.start, coercion.source_range.end));

    let mut sequence_literals = Vec::with_capacity(analysis.sequence_literals.len());
    for (expression, literal) in analysis.sequence_literals.iter() {
        if expression != &literal.source_expression {
            return Err(referential("sequence literal key disagrees with its source expression"));
        }
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("sequence literal references an absent owner-local expression"))?;
        let construction = match literal.construction {
            crate::checker::analysis::SequenceConstructionPlan::Fixed { element_count } => wire::CallableSequenceConstructionV1::Fixed {
                element_count: u64::try_from(element_count).map_err(|_| referential("sequence element count exceeds portable range"))?,
            },
            crate::checker::analysis::SequenceConstructionPlan::Expanded => wire::CallableSequenceConstructionV1::Expanded,
            crate::checker::analysis::SequenceConstructionPlan::VectorIdentitySpread { source_range, extent } => {
                wire::CallableSequenceConstructionV1::VectorIdentitySpread {
                    source_range: export_source_range(source_range)?,
                    extent: types.ty(extent)?,
                }
            }
        };
        let exact_expansions = literal
            .exact_expansions
            .iter()
            .map(|(range, expansion)| {
                Ok(wire::CallableSequenceExpansionEntryV1 {
                    source_range: export_source_range(*range)?,
                    expansion: match expansion {
                        crate::checker::analysis::SequenceExpansionResolution::TuplePositionals { extent } => {
                            wire::CallableSequenceExpansionV1::TuplePositionals { extent: types.ty(*extent)? }
                        }
                        crate::checker::analysis::SequenceExpansionResolution::VectorStorage { extent } => {
                            wire::CallableSequenceExpansionV1::VectorStorage { extent: types.ty(*extent)? }
                        }
                    },
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        sequence_literals.push(wire::CallableSequenceLiteralV1 {
            expression,
            source_range: export_source_range(literal.source_range)?,
            family: match literal.family {
                crate::checker::analysis::SequenceLiteralFamily::List => wire::CallableSequenceFamilyV1::List,
                crate::checker::analysis::SequenceLiteralFamily::Array => wire::CallableSequenceFamilyV1::Array,
                crate::checker::analysis::SequenceLiteralFamily::Vector => wire::CallableSequenceFamilyV1::Vector,
            },
            result_type: types.ty(literal.result_type)?,
            element_type: types.ty(literal.element_type)?,
            extent: literal.extent.map(|extent| types.ty(extent)).transpose()?,
            construction,
            exact_expansions,
        });
    }
    sequence_literals.sort_unstable_by_key(|literal| literal.expression);

    let mut associated_resolutions = Vec::with_capacity(analysis.associated_resolutions.len());
    for (expression, resolution) in analysis.associated_resolutions.iter() {
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("associated resolution references an absent owner-local expression"))?;
        let family = resolution.family.as_ref().map(|family| wire::AssociatedFamilyIdentityV1 {
            owner: to_stable_declaration_with_context(&family.owner, types.identity_context()),
            selector: export_associated_selector(&family.base),
        });
        let kind = match &resolution.kind {
            crate::checker::associated::AssociatedResolutionKind::ExactValue { member, value_type } => wire::CallableAssociatedResolutionKindV1::ExactValue {
                member: export_associated_member(member, types.identity_context()),
                value_type: types.ty(*value_type)?,
            },
            crate::checker::associated::AssociatedResolutionKind::VariantSlotRead { field, value_type } => {
                wire::CallableAssociatedResolutionKindV1::VariantSlotRead {
                    variant: to_stable_variant_with_context(&field.variant, types.identity_context()),
                    index: field.index,
                    value_type: types.ty(*value_type)?,
                }
            }
            crate::checker::associated::AssociatedResolutionKind::TupleProjection {
                receiver,
                key,
                slot,
                value_type,
            } => {
                use crate::types::store::TupleLane;
                use telos_ast::ast::PropertyKey;
                let (named, key) = match key {
                    PropertyKey::Named(name) => (true, name.clone()),
                    PropertyKey::Ordinal(digits) => (false, digits.clone()),
                };
                wire::CallableAssociatedResolutionKindV1::TupleProjection {
                    receiver: ordinals
                        .expressions
                        .get(receiver)
                        .copied()
                        .ok_or_else(|| referential("missing Tuple projection receiver"))?,
                    named,
                    key,
                    slot: match slot.lane {
                        TupleLane::Positional => wire::CallableTupleAtSlotV1::Positional { index: slot.index },
                        TupleLane::Labeled => wire::CallableTupleAtSlotV1::Labeled { index: slot.index },
                    },
                    value_type: types.ty(*value_type)?,
                }
            }
            crate::checker::associated::AssociatedResolutionKind::DataExpansionField { logical_index, value_type } => {
                let pack_valid = match store.get(resolution.owner_form) {
                    crate::types::store::TypeData::Pack(pack) => {
                        pack.is_closed()
                            && pack
                                .elements
                                .get(*logical_index as usize)
                                .is_some_and(|element| element.label.is_some() && element.ty == *value_type)
                            && resolution.lookup_owner.module.project == telos_modules::ProjectIdentity::Universe
                            && resolution.lookup_owner.name.as_ref() == "Pack"
                    }
                    _ => false,
                };
                let record_row = match store.get(resolution.owner_form) {
                    crate::types::store::TypeData::Record(row) => Some(*row),
                    crate::types::store::TypeData::Applied { origin, arguments }
                        if store.nominal_origin_declaration(*origin)
                            == Some(&crate::core_surface::identity::StructuralDomainUniverseIds::canonical().record) =>
                    {
                        match arguments.as_ref() {
                            [crate::types::store::StaticArgument::RecordRow(row)] => Some(*row),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let record_valid = record_row.is_some_and(|row| {
                    let row = store.record_row(row);
                    resolution.lookup_owner == crate::core_surface::identity::StructuralDomainUniverseIds::canonical().record
                        && matches!(row.tail, crate::types::row::RecordRowTail::Closed)
                        && row
                            .fields
                            .get(*logical_index as usize)
                            .is_some_and(|field| matches!(field.key, crate::field_key::FieldKey::Symbol(_)) && field.ty == *value_type)
                });
                let nominal_valid = data_semantics.data_info(&resolution.lookup_owner).is_some_and(|info| {
                    let mut proof_store = store.clone();
                    crate::data_semantics::materialize_data_product_shape(&mut proof_store, info, resolution.owner_form)
                        .ok()
                        .filter(|shape| shape.state == crate::data_semantics::DataProductShapeState::Concrete)
                        .and_then(|shape| shape.components.get(*logical_index as usize).cloned())
                        .is_some_and(|component| {
                            component.component.is_none()
                                && component.label.is_some()
                                && component.ty == Some(*value_type)
                                && component.expansion_source.is_some()
                        })
                });
                if resolution.family.is_some() || (!pack_valid && !record_valid && !nominal_valid) {
                    return Err(referential(
                        "data expansion field lacks exact closed Pack, closed Record, or nominal data-product authority",
                    ));
                }
                wire::CallableAssociatedResolutionKindV1::DataExpansionField {
                    logical_index: *logical_index,
                    value_type: types.ty(*value_type)?,
                }
            }
            crate::checker::associated::AssociatedResolutionKind::StaticInvoke {
                member,
                target,
                result_type,
                argument_mapping,
            } => wire::CallableAssociatedResolutionKindV1::StaticInvoke {
                member: export_associated_member(member, types.identity_context()),
                target: export_invocation_target(target, types.identity_context()),
                result_type: types.ty(*result_type)?,
                argument_mapping: argument_mapping.as_ref().map(|mapping| mapping.to_vec()),
            },
            _ => return Err(referential("associated resolution variant is outside the admitted portable profile")),
        };
        associated_resolutions.push(wire::CallableAssociatedResolutionV1 {
            expression,
            owner_form: types.ty(resolution.owner_form)?,
            lookup_owner: to_stable_declaration_with_context(&resolution.lookup_owner, types.identity_context()),
            family,
            kind,
        });
    }
    associated_resolutions.sort_unstable_by_key(|resolution| resolution.expression);

    let mut callable_reference_resolutions = Vec::with_capacity(analysis.callable_reference_resolutions.len());
    for (expression, resolution) in analysis.callable_reference_resolutions.iter() {
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("callable reference resolution references an absent owner-local expression"))?;
        let kind = match &resolution.kind {
            crate::checker::associated::CallableReferenceResolutionKind::BoundFamily { family_type, spec, members } => {
                let spec = match spec {
                    crate::checker::associated::BehavioralFamilySpec::Exact(selector) => wire::BehavioralFamilySpecV1::Exact {
                        selector: export_exact_selector(selector),
                    },
                    crate::checker::associated::BehavioralFamilySpec::Pattern(pattern) => wire::BehavioralFamilySpecV1::Pattern {
                        pattern: export_selector_pattern(pattern),
                    },
                };
                let mut portable_members = Vec::with_capacity(members.len());
                for member in members.iter() {
                    let conditional_capability = member
                        .conditional_capability
                        .as_ref()
                        .map(|capability| {
                            if member.conditional.as_ref() != Some(&capability.selection) {
                                return Err(referential("bound behavioral capability disagrees with its conditional selection"));
                            }
                            conformance_export.conditional_capability(capability, 0)
                        })
                        .transpose()?;
                    portable_members.push(wire::CallableBoundBehavioralMemberV1 {
                        operation: export_family_operation_shape(&member.operation),
                        member_kind: match member.member_kind {
                            crate::types::family::FamilyMemberTypeKind::Value => wire::CallableFamilyMemberKindV1::Value,
                            crate::types::family::FamilyMemberTypeKind::Callable => wire::CallableFamilyMemberKindV1::Callable,
                        },
                        target: export_invocation_target(&member.target, types.identity_context()),
                        callable_type: types.ty(member.callable_type)?,
                        conditional: member
                            .conditional
                            .as_ref()
                            .map(|selection| export_conditional_dispatch_selection(selection, types.identity_context())),
                        conditional_capability,
                        trait_dispatch: member
                            .trait_dispatch
                            .as_ref()
                            .map(|site| conformance_export.trait_dispatch_site(site, 0))
                            .transpose()?,
                    });
                }
                wire::CallableReferenceResolutionKindV1::BoundFamily {
                    family_type: types.ty(*family_type)?,
                    spec,
                    members: portable_members,
                }
            }
            crate::checker::associated::CallableReferenceResolutionKind::UnboundFamily {
                receiver_type,
                protocol_type,
                callable_type,
                spec,
                members,
            } => {
                let spec = match spec {
                    crate::checker::associated::BehavioralFamilySpec::Exact(selector) => wire::BehavioralFamilySpecV1::Exact {
                        selector: export_exact_selector(selector),
                    },
                    crate::checker::associated::BehavioralFamilySpec::Pattern(pattern) => wire::BehavioralFamilySpecV1::Pattern {
                        pattern: export_selector_pattern(pattern),
                    },
                };
                let mut portable_members = Vec::with_capacity(members.len());
                for member in members.iter() {
                    let conditional_capability = member
                        .conditional_capability
                        .as_ref()
                        .map(|capability| {
                            if member.conditional.as_ref() != Some(&capability.selection) {
                                return Err(referential("unbound behavioral capability disagrees with its conditional selection"));
                            }
                            conformance_export.conditional_capability(capability, 0)
                        })
                        .transpose()?;
                    portable_members.push(wire::CallableBoundBehavioralMemberV1 {
                        operation: export_family_operation_shape(&member.operation),
                        member_kind: match member.member_kind {
                            crate::types::family::FamilyMemberTypeKind::Value => wire::CallableFamilyMemberKindV1::Value,
                            crate::types::family::FamilyMemberTypeKind::Callable => wire::CallableFamilyMemberKindV1::Callable,
                        },
                        target: export_invocation_target(&member.target, types.identity_context()),
                        callable_type: types.ty(member.callable_type)?,
                        conditional: member
                            .conditional
                            .as_ref()
                            .map(|selection| export_conditional_dispatch_selection(selection, types.identity_context())),
                        conditional_capability,
                        trait_dispatch: member
                            .trait_dispatch
                            .as_ref()
                            .map(|site| conformance_export.trait_dispatch_site(site, 0))
                            .transpose()?,
                    });
                }
                wire::CallableReferenceResolutionKindV1::UnboundFamily {
                    receiver_type: types.ty(*receiver_type)?,
                    protocol_type: types.ty(*protocol_type)?,
                    callable_type: callable_type.map(|ty| types.ty(ty)).transpose()?,
                    spec,
                    members: portable_members,
                }
            }
            crate::checker::associated::CallableReferenceResolutionKind::Associated(associated) => {
                let family = associated.family.as_ref().map(|family| wire::AssociatedFamilyIdentityV1 {
                    owner: to_stable_declaration_with_context(&family.owner, types.identity_context()),
                    selector: export_associated_selector(&family.base),
                });
                let associated_kind = match &associated.kind {
                    crate::checker::associated::AssociatedResolutionKind::ExactCallable { member, target, callable_type } => {
                        wire::CallableReferenceAssociatedKindV1::ExactCallable {
                            member: export_associated_member(member, types.identity_context()),
                            target: export_invocation_target(target, types.identity_context()),
                            callable_type: types.ty(*callable_type)?,
                        }
                    }
                    crate::checker::associated::AssociatedResolutionKind::Family { family_type, members } => {
                        let mut portable_members = Vec::with_capacity(members.len());
                        for member in members.iter() {
                            portable_members.push(wire::CallableSpecializedAssociatedMemberV1 {
                                member: export_associated_member(&member.member, types.identity_context()),
                                operation: export_family_operation_shape(&member.operation),
                                value_type: types.ty(member.value_type)?,
                                target: member.target.as_ref().map(|target| export_invocation_target(target, types.identity_context())),
                            });
                        }
                        wire::CallableReferenceAssociatedKindV1::Family {
                            family_type: types.ty(*family_type)?,
                            members: portable_members,
                        }
                    }
                    _ => {
                        return Err(referential(
                            "associated callable-reference contains a resolution kind outside the callable-reference contract",
                        ));
                    }
                };
                wire::CallableReferenceResolutionKindV1::Associated {
                    resolution: wire::CallableReferenceAssociatedResolutionV1 {
                        owner_form: types.ty(associated.owner_form)?,
                        lookup_owner: to_stable_declaration_with_context(&associated.lookup_owner, types.identity_context()),
                        family,
                        kind: associated_kind,
                    },
                }
            }
        };
        callable_reference_resolutions.push(wire::CallableReferenceResolutionV1 { expression, kind });
    }
    callable_reference_resolutions.sort_unstable_by_key(|resolution| resolution.expression);

    let mut family_applications = Vec::with_capacity(analysis.family_applications.len());
    for (expression, application) in analysis.family_applications.iter() {
        use crate::checker::associated::{FamilyApplicationKind, FamilyApplicationSelection};
        let expression = *ordinals
            .expressions
            .get(expression)
            .ok_or_else(|| referential("family application references an absent owner-local expression"))?;
        let export_candidates = |candidates: &[crate::checker::associated::FamilyApplicationCandidate]| {
            candidates
                .iter()
                .map(|candidate| {
                    Ok(wire::CallableFamilyApplicationCandidateV1 {
                        operation: export_family_operation_shape(&candidate.operation),
                        target: candidate
                            .target
                            .as_ref()
                            .map(|target| export_invocation_target(target, types.identity_context())),
                        callable_type: types.ty(candidate.callable_type)?,
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()
        };
        let selection = match (application.selector.as_ref(), &application.selection) {
            (
                Some(selector),
                FamilyApplicationSelection::Static {
                    operation,
                    target,
                    callable_type,
                    result_type,
                },
            ) => wire::CallableFamilyApplicationSelectionV1::StaticSelected {
                selector: export_exact_selector(selector),
                operation: export_family_operation_shape(operation),
                target: target.as_ref().map(|target| export_invocation_target(target, types.identity_context())),
                callable_type: types.ty(*callable_type)?,
                result_type: types.ty(*result_type)?,
            },
            (
                None,
                FamilyApplicationSelection::Static {
                    operation,
                    target,
                    callable_type,
                    result_type,
                },
            ) => wire::CallableFamilyApplicationSelectionV1::Static {
                operation: export_family_operation_shape(operation),
                target: target.as_ref().map(|target| export_invocation_target(target, types.identity_context())),
                callable_type: types.ty(*callable_type)?,
                result_type: types.ty(*result_type)?,
            },
            (Some(selector), FamilyApplicationSelection::Dynamic { candidates, result_type }) => wire::CallableFamilyApplicationSelectionV1::DynamicSelected {
                selector: export_exact_selector(selector),
                candidates: export_candidates(candidates)?,
                result_type: result_type.map(|ty| types.ty(ty)).transpose()?,
            },
            (None, FamilyApplicationSelection::Dynamic { candidates, result_type }) => wire::CallableFamilyApplicationSelectionV1::Dynamic {
                candidates: export_candidates(candidates)?,
                result_type: result_type.map(|ty| types.ty(ty)).transpose()?,
            },
        };
        family_applications.push(wire::CallableFamilyApplicationV1 {
            expression,
            family_type: types.ty(application.family_type)?,
            kind: match application.kind {
                FamilyApplicationKind::Associated => wire::CallableFamilyApplicationKindV1::Associated,
                FamilyApplicationKind::Behavioral => wire::CallableFamilyApplicationKindV1::Behavioral,
            },
            selection,
        });
    }
    family_applications.sort_unstable_by_key(|application| application.expression);

    let entry_flow = export_callable_flow_state(&analysis.entry_flow, &ordinals, types)?;
    let normal_returns = analysis
        .exits
        .normal_returns
        .iter()
        .map(|exit| {
            Ok(wire::CallableNormalReturnV1 {
                knowledge: export_type_knowledge(&exit.knowledge, types)?,
                flow: export_callable_flow_state(&exit.flow, &ordinals, types)?,
                status: export_callable_expression_status(&exit.status, &ordinals, types)?,
                causal_invalidity: export_callable_causal_invalidity(exit.causal_invalidity, &ordinals)?,
                direct_result_dependency: exit
                    .direct_result_dependency
                    .as_ref()
                    .map(|value| to_stable_callable_with_context(value, types.identity_context())),
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let throws = analysis
        .exits
        .throws
        .iter()
        .map(|flow| export_callable_flow_state(flow, &ordinals, types))
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let return_validation = export_return_validation(analysis.return_validation);

    let constructor_super_initializer = analysis
        .constructor_super_initializer
        .as_ref()
        .map(|resolution| -> Result<_, ArtifactError> {
            Ok(telos_compiler_artifact::semantic::world::ConstructorSuperInitializerV1 {
                call_range: telos_compiler_artifact::module_world::SpanV1 {
                    start: u64::try_from(resolution.call_range.start).map_err(|_| referential("constructor super-call start exceeds portable range"))?,
                    end: u64::try_from(resolution.call_range.end).map_err(|_| referential("constructor super-call end exceeds portable range"))?,
                },
                initializer: to_stable_callable_with_context(&resolution.initializer, types.identity_context()),
            })
        })
        .transpose()?;
    let (local_proof_graph, match_resolutions, pattern_site_resolutions, match_test_resolutions) = proof::export_callable_proofs(analysis, &ordinals, types)?;
    Ok(CallableAnalysisRecordV1 {
        callable: to_stable_callable_with_context(callable_id, types.identity_context()),
        body_source_owner: analysis.body_source_owner.as_ref().map(|owner| match owner {
            crate::identity::SourceOwner::Module(module) => CallableAnalysisSourceOwnerV1::Module {
                module: to_stable_module_with_context(module, types.identity_context()),
            },
            crate::identity::SourceOwner::Callable(callable) => CallableAnalysisSourceOwnerV1::Callable {
                callable: to_stable_callable_with_context(callable, types.identity_context()),
            },
        }),
        body_range: telos_compiler_artifact::module_world::SpanV1 {
            start: u64::try_from(analysis.body_range.start).map_err(|_| referential("callable body range start exceeds portable range"))?,
            end: u64::try_from(analysis.body_range.end).map_err(|_| referential("callable body range end exceeds portable range"))?,
        },
        status: export_callable_analysis_status(analysis.status)?,
        exits_unreachable: analysis.exits.unreachable,
        flow_graph,
        constructor_super_initializer,
        expressions,
        conformance_evidence: conformance_export.nodes,
        bindings,
        for_iteration_lanes,
        positional_expansions,
        known_invalid_positional_expansions,
        type_tests,
        existential_coercions,
        sequence_literals,
        associated_resolutions,
        callable_reference_resolutions,
        family_applications,
        local_proof_graph,
        match_resolutions,
        pattern_site_resolutions,
        entry_flow,
        normal_returns,
        throws,
        return_validation,
        explanations: explanation::export_explanations(analysis, &ordinals, types)?,
        return_explanation: analysis
            .return_explanation
            .map(|id| {
                ordinals
                    .explanations
                    .get(&id)
                    .copied()
                    .ok_or_else(|| referential("return explanation is absent"))
            })
            .transpose()?,
        diagnostic_cause_count: u32::try_from(ordinals.diagnostic_causes.len()).map_err(|_| referential("too many diagnostic causes"))?,
        diagnostics: analysis
            .diagnostics
            .iter()
            .map(|diagnostic| export_semantic_diagnostic(diagnostic, Some(&ordinals), None, None, types))
            .collect::<Result<_, _>>()?,
        dependencies: analysis
            .dependencies
            .iter()
            .map(|value| to_stable_callable_with_context(value, types.identity_context()))
            .collect(),
        semantic_dependencies: export_ordered_semantic_dependencies(&analysis.semantic_dependencies, types)?,
        match_test_resolutions,
    })
}

fn export_callable_trait_dispatch_candidate(
    candidate: &crate::trait_dispatch::TraitEvidencedMemberCandidate,
    conformance_export: &mut CallableConformanceEvidenceExport<'_, '_>,
    depth: usize,
) -> Result<telos_compiler_artifact::semantic::world::CallableTraitDispatchCandidateV1, ArtifactError> {
    use crate::trait_dispatch::TraitDispatchConvergenceKey as Native;
    use telos_compiler_artifact::semantic::world as wire;

    let expected_fingerprint = crate::db::fingerprint::generic_conformance_evidence_fingerprint(&candidate.evidence, conformance_export.store);
    if candidate.evidence_fingerprint != expected_fingerprint {
        return Err(referential("trait dispatch candidate carries a stale evidence fingerprint"));
    }
    let mut requirement_targets = Vec::with_capacity(candidate.requirement_targets.len());
    for (requirement, target) in candidate.requirement_targets.iter() {
        requirement_targets.push(wire::CallableRequirementSelectionEntryV1 {
            requirement: export_callable_requirement_identity(requirement, conformance_export.types.identity_context()),
            selection: conformance_export.selection(target, depth + 1)?,
        });
    }
    let convergence = match &candidate.convergence {
        Native::Inherent(callable) => wire::CallableTraitDispatchConvergenceV1::Inherent {
            callable: to_stable_callable_with_context(callable, conformance_export.types.identity_context()),
        },
        Native::ConditionalInherent {
            callable,
            impl_id,
            applicability_fingerprint,
        } => wire::CallableTraitDispatchConvergenceV1::ConditionalInherent {
            callable: to_stable_callable_with_context(callable, conformance_export.types.identity_context()),
            implementation: to_stable_impl_with_context(impl_id, conformance_export.types.identity_context()),
            applicability_fingerprint: applicability_fingerprint.raw(),
        },
        Native::DataComponent(component) => wire::CallableTraitDispatchConvergenceV1::DataComponent {
            owner: to_stable_declaration_with_context(&component.owner, conformance_export.types.identity_context()),
            index: component.index,
        },
        Native::ConformanceCallable(callable) => wire::CallableTraitDispatchConvergenceV1::ConformanceCallable {
            callable: to_stable_callable_with_context(callable, conformance_export.types.identity_context()),
        },
        Native::TraitDefault {
            callable,
            evidence_fingerprint,
        } => wire::CallableTraitDispatchConvergenceV1::TraitDefault {
            callable: to_stable_callable_with_context(callable, conformance_export.types.identity_context()),
            evidence_fingerprint: evidence_fingerprint.raw(),
        },
    };
    if candidate.source_head.source_impl != candidate.source_impl {
        return Err(referential("trait dispatch candidate head disagrees with its source implementation"));
    }
    Ok(wire::CallableTraitDispatchCandidateV1 {
        source_head: super::identity::to_stable_conformance_head_with_context(&candidate.source_head, conformance_export.types.identity_context()),
        exact_target: conformance_export.types.ty(candidate.exact_target)?,
        exact_trait_ref: export_trait_ref_identity(&candidate.exact_trait_ref, conformance_export.types)?,
        requirement: export_callable_requirement_identity(&candidate.requirement, conformance_export.types.identity_context()),
        signature: export_callable_signature(&candidate.signature, conformance_export.types)?,
        evidence: conformance_export.evidence(&candidate.evidence, depth + 1)?,
        selection: conformance_export.selection(&candidate.selection, depth + 1)?,
        requirement_targets,
        convergence,
    })
}

fn export_callable_contextual_realization(
    realization: &crate::checker::analysis::ContextualRealization,
    ordinals: &CallableAnalysisOrdinalMap,
    conformance_export: &mut CallableConformanceEvidenceExport<'_, '_>,
) -> Result<telos_compiler_artifact::semantic::world::CallableContextualRealizationV1, ArtifactError> {
    use crate::checker::analysis::{
        AlgebraicBasisAxis, ContextualRealizationOperation, RealizationCapabilitySelection, RealizationCoefficientSource, RealizationEvaluationPlan,
    };
    use telos_compiler_artifact::semantic::world as wire;

    let expression = |id| {
        ordinals
            .expressions
            .get(&id)
            .copied()
            .ok_or_else(|| referential("contextual realization references an absent owner-local expression"))
    };
    let capability = |selection: &RealizationCapabilitySelection,
                      conformance_export: &mut CallableConformanceEvidenceExport<'_, '_>|
     -> Result<wire::CallableRealizationCapabilityV1, ArtifactError> {
        Ok(match selection {
            RealizationCapabilitySelection::Evidenced(selection) => wire::CallableRealizationCapabilityV1::Evidenced {
                selection: conformance_export.trait_dispatch_selection(selection, 0)?,
            },
            RealizationCapabilitySelection::Assumed(selection) => wire::CallableRealizationCapabilityV1::Assumed {
                conformance: export_generic_conformance_key(&selection.conformance, conformance_export.types)?,
                requirement: export_callable_requirement_identity(&selection.requirement, conformance_export.types.identity_context()),
                signature: export_callable_signature(&selection.signature, conformance_export.types)?,
            },
        })
    };
    let axis = |axis| match axis {
        AlgebraicBasisAxis::I => wire::CallableAlgebraicBasisAxisV1::I,
        AlgebraicBasisAxis::J => wire::CallableAlgebraicBasisAxisV1::J,
        AlgebraicBasisAxis::K => wire::CallableAlgebraicBasisAxisV1::K,
    };
    let operation = match &realization.operation {
        ContextualRealizationOperation::Basis {
            basis_type,
            axis: basis_axis,
            coefficient,
            evaluation,
        } => {
            let coefficient = match coefficient {
                RealizationCoefficientSource::One { scalar_type, one } => wire::CallableRealizationCoefficientV1::One {
                    scalar_type: conformance_export.types.ty(*scalar_type)?,
                    capability: capability(one, conformance_export)?,
                },
                RealizationCoefficientSource::IntegerLiteral { digits, radix } => wire::CallableRealizationCoefficientV1::IntegerLiteral {
                    digits: digits.clone(),
                    radix: *radix,
                },
                RealizationCoefficientSource::FloatLiteral { bits } => wire::CallableRealizationCoefficientV1::FloatLiteral { bits: *bits },
                RealizationCoefficientSource::Expression {
                    expression: coefficient_expression,
                    scalar_type,
                } => wire::CallableRealizationCoefficientV1::Expression {
                    expression: expression(*coefficient_expression)?,
                    scalar_type: conformance_export.types.ty(*scalar_type)?,
                },
            };
            let evaluation = match evaluation {
                RealizationEvaluationPlan::LiteralCoefficientThenAxis => wire::CallableRealizationEvaluationV1::LiteralCoefficientThenAxis,
                RealizationEvaluationPlan::MultiplicativeIdentityThenSourceBasis => {
                    wire::CallableRealizationEvaluationV1::MultiplicativeIdentityThenSourceBasis
                }
                RealizationEvaluationPlan::SourceOperands {
                    first,
                    second,
                    coefficient,
                    basis,
                } => wire::CallableRealizationEvaluationV1::SourceOperands {
                    first: expression(*first)?,
                    second: expression(*second)?,
                    coefficient: expression(*coefficient)?,
                    basis: expression(*basis)?,
                },
            };
            wire::CallableContextualRealizationOperationV1::Basis {
                basis_type: conformance_export.types.ty(*basis_type)?,
                axis: axis(*basis_axis),
                coefficient,
                evaluation,
            }
        }
        ContextualRealizationOperation::RealEmbedding { value, scalar_type } => wire::CallableContextualRealizationOperationV1::RealEmbedding {
            value: expression(*value)?,
            scalar_type: conformance_export.types.ty(*scalar_type)?,
        },
    };
    Ok(wire::CallableContextualRealizationV1 {
        source_expression: expression(realization.source_expression)?,
        source_range: export_source_range(realization.source_range)?,
        source_type: conformance_export.types.ty(realization.source_type)?,
        target_type: conformance_export.types.ty(realization.target_type)?,
        operation,
        realization: capability(&realization.realization, conformance_export)?,
    })
}

fn enum_requirement_callable(
    requirement: &EnumRequirement,
    owner: &crate::identity::DeclarationId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<StableCallableRef, ArtifactError> {
    let expected = crate::identity::CallableId::new(
        crate::identity::CallableOwnerId::Declaration(owner.clone()),
        requirement.id.selector.clone(),
        crate::identity::DispatchSide::Instance,
    );
    if requirement.id.owner != *owner
        || requirement.signature.owner != *owner
        || requirement.signature.callable != expected
        || requirement.signature.side != crate::identity::DispatchSide::Instance
        || requirement.signature.selector != requirement.id.selector
    {
        return Err(referential("enum requirement identity disagrees with its canonical callable signature"));
    }
    Ok(to_stable_callable_with_context(&requirement.signature.callable, identity))
}

fn export_rest_mode(mode: telos_ast::ast::RestMode) -> u8 {
    match mode {
        telos_ast::ast::RestMode::None => 0,
        telos_ast::ast::RestMode::Positional => 1,
        telos_ast::ast::RestMode::Labeled => 2,
        telos_ast::ast::RestMode::Complete => 3,
    }
}

pub(super) fn export_native_type_expr(ty: &telos_native_meta::TypeExprSpec) -> TypeExprSpecV1 {
    use telos_native_meta::TypeExprSpec as Native;
    match ty {
        Native::Unknown => TypeExprSpecV1::Unknown,
        Native::Never => TypeExprSpecV1::Never,
        Native::SelfType => TypeExprSpecV1::SelfType,
        Native::Universe(owner) => TypeExprSpecV1::Universe { owner: owner.name().into() },
        Native::Parameter(name) => TypeExprSpecV1::Parameter { name: (*name).into() },
        Native::Applied { origin, arguments } => TypeExprSpecV1::Applied {
            origin: Box::new(export_native_type_expr(origin)),
            arguments: arguments.iter().map(export_native_type_expr).collect(),
        },
        Native::Member { subject, name } => TypeExprSpecV1::Member {
            subject: Box::new(export_native_type_expr(subject)),
            name: (*name).into(),
        },
        Native::Union(members) => TypeExprSpecV1::Union {
            members: members.iter().map(export_native_type_expr).collect(),
        },
        Native::Tuple(tuple) => TypeExprSpecV1::Tuple {
            tuple: ParameterTupleSpecV1 {
                positional: tuple.positional.iter().map(export_native_type_expr).collect(),
                labeled: tuple
                    .labeled
                    .iter()
                    .map(|parameter| LabeledParameterSpecV1 {
                        label: parameter.label.into(),
                        ty: Box::new(export_native_type_expr(parameter.ty)),
                    })
                    .collect(),
                rest: tuple.rest.map(|rest| RestParameterSpecV1 {
                    ty: rest.ty.map(|ty| Box::new(export_native_type_expr(ty))),
                }),
            },
        },
        Native::OpenCompletePack(elem) => TypeExprSpecV1::OpenCompletePack {
            elem: Box::new(export_native_type_expr(elem)),
        },
        Native::OpenTuple { positional_rest, labeled_rest } => TypeExprSpecV1::OpenTuple {
            positional_rest: positional_rest.map(|ty| Box::new(export_native_type_expr(ty))),
            labeled_rest: labeled_rest.map(|ty| Box::new(export_native_type_expr(ty))),
        },
    }
}

pub(super) fn export_native_effects(effects: telos_native_meta::EffectSpec) -> EffectSpecV1 {
    match effects {
        telos_native_meta::EffectSpec::Unknown => EffectSpecV1::Unknown,
        telos_native_meta::EffectSpec::Pure => EffectSpecV1::Pure,
        telos_native_meta::EffectSpec::Known(effects) => EffectSpecV1::Known {
            effects: effects
                .iter()
                .map(|effect| match effect {
                    telos_native_meta::NativeEffect::Mutation => NativeEffectV1::Mutation,
                    telos_native_meta::NativeEffect::Io => NativeEffectV1::Io,
                    telos_native_meta::NativeEffect::Scheduling => NativeEffectV1::Scheduling,
                    telos_native_meta::NativeEffect::Reflection => NativeEffectV1::Reflection,
                    telos_native_meta::NativeEffect::Nondeterminism => NativeEffectV1::Nondeterminism,
                    telos_native_meta::NativeEffect::Blocking => NativeEffectV1::Blocking,
                })
                .collect(),
        },
    }
}

pub(super) fn export_native_raises(raises: telos_native_meta::RaisesSpec) -> RaisesSpecV1 {
    match raises {
        telos_native_meta::RaisesSpec::Unknown => RaisesSpecV1::Unknown,
        telos_native_meta::RaisesSpec::Known(types) => RaisesSpecV1::Known {
            types: types.iter().map(export_native_type_expr).collect(),
        },
    }
}

pub(super) fn export_return_flow(flow: telos_native_meta::ReturnFlowSpec) -> Result<ReturnFlowV1, ArtifactError> {
    Ok(match flow {
        telos_native_meta::ReturnFlowSpec::Value => ReturnFlowV1::Value,
        telos_native_meta::ReturnFlowSpec::Receiver => ReturnFlowV1::Receiver,
        telos_native_meta::ReturnFlowSpec::Argument(index) => ReturnFlowV1::Argument {
            index: u64::try_from(index).map_err(|_| referential("callable return flow index exceeds portable range"))?,
        },
        telos_native_meta::ReturnFlowSpec::Never => ReturnFlowV1::Never,
        telos_native_meta::ReturnFlowSpec::Unknown => ReturnFlowV1::Unknown,
    })
}

pub(super) fn export_native_lifecycle(lifecycle: telos_native_meta::NativeLifecycleSpec) -> NativeLifecycleSpecV1 {
    NativeLifecycleSpecV1 {
        since: lifecycle.since.map(Into::into),
        deprecated_since: lifecycle.deprecated_since.map(Into::into),
        replacement: lifecycle.replacement.map(Into::into),
    }
}

fn export_return_validation(validation: crate::signature::ReturnContractValidation) -> ReturnContractValidationV1 {
    match validation {
        crate::signature::ReturnContractValidation::NotApplicable => ReturnContractValidationV1::NotApplicable,
        crate::signature::ReturnContractValidation::Unchecked => ReturnContractValidationV1::Unchecked,
        crate::signature::ReturnContractValidation::Satisfied(EvidenceStatus::Established) => ReturnContractValidationV1::Satisfied {
            status: EvidenceStatusV1::Established,
        },
        crate::signature::ReturnContractValidation::Satisfied(EvidenceStatus::Assumed) => ReturnContractValidationV1::Satisfied {
            status: EvidenceStatusV1::Assumed,
        },
        crate::signature::ReturnContractValidation::Refuted => ReturnContractValidationV1::Refuted,
        crate::signature::ReturnContractValidation::Blocked => ReturnContractValidationV1::Blocked,
        crate::signature::ReturnContractValidation::DynamicBoundary => ReturnContractValidationV1::DynamicBoundary,
    }
}

pub(super) fn export_callable_signature(
    signature: &crate::signature::CallableSemanticSignature,
    types: &TypeExportContext<'_>,
) -> Result<CallableSignatureRecordV1, ArtifactError> {
    if signature.callable.owner.try_declaration().is_some_and(|owner| owner != &signature.owner) {
        return Err(referential("callable signature owner disagrees with its callable identity"));
    }
    let side = match signature.side {
        crate::identity::DispatchSide::Instance => 0,
        crate::identity::DispatchSide::Class => 1,
    };
    if signature.callable.side != signature.side || signature.callable.selector != signature.selector {
        return Err(referential("callable signature dispatch identity disagrees with its callable key"));
    }
    let generics = signature
        .generics
        .as_ref()
        .map(|generics| export_generic_signature(generics, types))
        .transpose()?;
    let mut parameters = Vec::with_capacity(signature.parameters.len());
    for (index, parameter) in signature.parameters.iter().enumerate() {
        let index = u32::try_from(index).map_err(|_| referential("callable parameter index exceeds portable range"))?;
        if parameter.id.callable != signature.callable || parameter.id.index != index {
            return Err(referential("callable parameter identity disagrees with its signature"));
        }
        let rest_mode = export_rest_mode(parameter.rest);
        let contract = match &parameter.contract {
            crate::signature::ParameterContract::Fixed(fact) => ParameterContractV1::Fixed {
                fact: export_declared_type_fact(fact, types)?,
            },
            crate::signature::ParameterContract::Rest { mode, contract } => ParameterContractV1::Rest {
                mode: export_rest_mode(*mode),
                contract: match contract {
                    crate::signature::RestValueContract::Unconstrained => RestValueContractV1::Unconstrained,
                    crate::signature::RestValueContract::Element(fact) => RestValueContractV1::Element {
                        fact: export_declared_type_fact(fact, types)?,
                    },
                    crate::signature::RestValueContract::Lane(ty) => RestValueContractV1::Lane { ty: types.ty(*ty)? },
                    crate::signature::RestValueContract::Invalid(reason) => RestValueContractV1::Invalid {
                        reason: export_unknown_reason(reason),
                    },
                },
            },
        };
        parameters.push(PortableCallableParameter {
            callable: to_stable_callable_with_context(&parameter.id.callable, types.identity_context()),
            index,
            local_name: parameter.local_name.clone(),
            external_label: parameter.external_label.clone(),
            declared_type: export_declared_type_fact(&parameter.declared_type, types)?,
            rest_mode,
            contract,
            source: parameter
                .source
                .as_ref()
                .map(|source| export_source_span(source, types.identity_context()))
                .transpose()?,
        });
    }
    let inferred_return = signature
        .inferred_return
        .as_ref()
        .map(|knowledge| export_type_knowledge(knowledge, types))
        .transpose()?;
    let native_id = signature.native_id.map(|native_id| {
        let key = native_id.0;
        NativeSurfaceIdV2 {
            owner: key.owner.name().into(),
            side: match key.side {
                telos_native_meta::NativeDispatch::Instance => 0,
                telos_native_meta::NativeDispatch::Class => 1,
            },
            selector: key.selector.into(),
            arm: key.arm.into(),
        }
    });
    let effects = export_native_effects(signature.effects);
    let raises = export_native_raises(signature.raises);
    let flow = export_return_flow(signature.flow)?;
    let lifecycle = export_native_lifecycle(signature.lifecycle);
    if signature.native_id.is_none()
        && (matches!(&effects, EffectSpecV1::Known { effects } if !effects.is_empty())
            || matches!(&raises, RaisesSpecV1::Known { types } if !types.is_empty())
            || lifecycle.since.is_some()
            || lifecycle.deprecated_since.is_some()
            || lifecycle.replacement.is_some())
    {
        return Err(referential(
            "non-catalog static native metadata cannot be reconstructed without an owned metadata representation",
        ));
    }
    Ok(CallableSignatureRecordV1 {
        callable: to_stable_callable_with_context(&signature.callable, types.identity_context()),
        owner: to_stable_declaration_with_context(&signature.owner, types.identity_context()),
        side,
        selector: signature.selector.to_string().into_boxed_str(),
        generics,
        parameters,
        declared_return: export_declared_type_fact(&signature.declared_return, types)?,
        return_validation: export_return_validation(signature.return_validation),
        inferred_return,
        source: signature
            .source
            .as_ref()
            .map(|source| export_source_span(source, types.identity_context()))
            .transpose()?,
        implementation: match signature.implementation {
            telos_common::modifier::ImplementationKind::Telos => ImplementationKindV1::Telos,
            telos_common::modifier::ImplementationKind::Native => ImplementationKindV1::Native,
            telos_common::modifier::ImplementationKind::Foreign => ImplementationKindV1::Foreign,
            telos_common::modifier::ImplementationKind::Intrinsic => ImplementationKindV1::Intrinsic,
        },
        native_id,
        effects,
        raises,
        flow,
        lifecycle,
        static_call_contract: export_static_call_contract(signature.static_call_contract),
        is_final: signature.is_final,
        is_intrinsic: signature.is_intrinsic,
    })
}

fn export_static_call_contract(contract: crate::signature::StaticCallContract) -> StaticCallContractV1 {
    match contract {
        crate::signature::StaticCallContract::RuntimeOrdinary => StaticCallContractV1::RuntimeOrdinary,
        crate::signature::StaticCallContract::DeclaredConst => StaticCallContractV1::DeclaredConst,
    }
}

fn export_callable_definition(
    definition: &crate::impls::EffectiveCallableDefinition,
    canonical_signature: &CallableSignatureRecordV1,
    store: &crate::types::store::TypeStore,
    types: &TypeExportContext<'_>,
) -> Result<CallableDefinitionRecordV1, ArtifactError> {
    use crate::impls::{CallableDefinitionBodyProvenance, CallableDefinitionOrigin};

    if definition.callable != definition.contract.callable {
        return Err(referential("accepted callable definition key disagrees with its declaration contract"));
    }
    if canonical_signature.callable != to_stable_callable_with_context(&definition.callable, types.identity_context()) {
        return Err(referential("accepted callable definition key disagrees with its canonical signature row"));
    }
    let origin = match &definition.origin {
        CallableDefinitionOrigin::PrimaryDeclaration => CallableDefinitionOriginV1::PrimaryDeclaration,
        CallableDefinitionOrigin::InherentImpl(impl_id) => CallableDefinitionOriginV1::InherentImpl {
            impl_id: to_stable_impl_with_context(impl_id, types.identity_context()),
        },
        CallableDefinitionOrigin::ConformanceWitness(impl_id) => CallableDefinitionOriginV1::ConformanceWitness {
            impl_id: to_stable_impl_with_context(impl_id, types.identity_context()),
        },
    };
    let body_provenance = match &definition.body_provenance {
        CallableDefinitionBodyProvenance::SourceBody => CallableDefinitionBodyProvenanceV1::SourceBody,
        CallableDefinitionBodyProvenance::GeneratedDelegation { target_field } => CallableDefinitionBodyProvenanceV1::GeneratedDelegation {
            target_field: target_field.clone(),
        },
        CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { component } => {
            CallableDefinitionBodyProvenanceV1::GeneratedDataComponentProjection {
                owner: to_stable_declaration_with_context(&component.owner, types.identity_context()),
                index: component.index,
            }
        }
    };
    let inherent_body_context = definition
        .inherent_body_context
        .as_ref()
        .map(|context| -> Result<_, ArtifactError> {
            let covering = context
                .covering
                .as_ref()
                .map(|covering| -> Result<_, ArtifactError> {
                    if covering.impl_to_decl.len() != covering.decl_to_impl.len() {
                        return Err(referential("covering impl substitution is not a bijection"));
                    }
                    let mut forward_native = covering
                        .impl_to_decl
                        .iter()
                        .map(|(&implementation, &declaration)| (implementation, declaration))
                        .collect::<Vec<_>>();
                    let mut inverse_native = covering
                        .decl_to_impl
                        .iter()
                        .map(|(&declaration, &implementation)| (implementation, declaration))
                        .collect::<Vec<_>>();
                    forward_native.sort_unstable_by_key(|(implementation, _)| *implementation);
                    inverse_native.sort_unstable_by_key(|(_, declaration)| *declaration);
                    if forward_native.windows(2).any(|pair| pair[0].0 >= pair[1].0) || inverse_native.windows(2).any(|pair| pair[0].1 >= pair[1].1) {
                        return Err(referential("covering impl substitution contains duplicate parameter identities"));
                    }
                    let expected_impl = match &definition.origin {
                        CallableDefinitionOrigin::InherentImpl(impl_id) => impl_id,
                        _ => return Err(referential("covering substitution is attached to a non-inherent definition")),
                    };
                    for &(impl_parameter, declaration_parameter) in &forward_native {
                        if covering.decl_to_impl.get(&declaration_parameter) != Some(&impl_parameter) {
                            return Err(referential("covering impl substitution maps are not exact inverses"));
                        }
                        let impl_info = store
                            .try_type_parameter(impl_parameter)
                            .ok_or_else(|| referential("covering impl substitution references an absent implementation parameter"))?;
                        let declaration_info = store
                            .try_type_parameter(declaration_parameter)
                            .ok_or_else(|| referential("covering impl substitution references an absent declaration parameter"))?;
                        if impl_info.owner != TypeParameterOwner::Impl(expected_impl.clone())
                            || declaration_info.owner != TypeParameterOwner::Declaration(definition.contract.owner.clone())
                            || impl_info.kind != declaration_info.kind
                        {
                            return Err(referential("covering impl substitution is not an owner-correct, kind-preserving bijection"));
                        }
                    }
                    let mut impl_to_decl = forward_native
                        .into_iter()
                        .map(|(impl_parameter, declaration_parameter)| {
                            Ok(CoveringImplParameterBindingV1 {
                                impl_parameter: types.parameter(impl_parameter)?,
                                declaration_parameter: types.parameter(declaration_parameter)?,
                            })
                        })
                        .collect::<Result<Vec<_>, ArtifactError>>()?;
                    let mut decl_to_impl = inverse_native
                        .into_iter()
                        .map(|(impl_parameter, declaration_parameter)| {
                            Ok(CoveringImplParameterBindingV1 {
                                impl_parameter: types.parameter(impl_parameter)?,
                                declaration_parameter: types.parameter(declaration_parameter)?,
                            })
                        })
                        .collect::<Result<Vec<_>, ArtifactError>>()?;
                    // Rooted export assigns portable coordinates independently of
                    // native allocation order, especially after a warm import.
                    impl_to_decl.sort_unstable_by_key(|binding| binding.impl_parameter);
                    decl_to_impl.sort_unstable_by_key(|binding| binding.declaration_parameter);
                    Ok(CoveringImplSubstitutionV1 { impl_to_decl, decl_to_impl })
                })
                .transpose()?;
            Ok(InherentBodyContextV1 {
                generic_signature: context
                    .generic_signature
                    .as_ref()
                    .map(|signature| export_generic_signature(signature, types))
                    .transpose()?,
                covering,
                source_target_head: types.ty(context.source_target_head)?,
            })
        })
        .transpose()?;
    let is_inherent = matches!(&definition.origin, CallableDefinitionOrigin::InherentImpl(_));
    if is_inherent != inherent_body_context.is_some()
        || (matches!(&definition.origin, CallableDefinitionOrigin::ConformanceWitness(_))
            && !matches!(&definition.body_provenance, CallableDefinitionBodyProvenance::SourceBody))
    {
        return Err(referential(
            "accepted callable definition origin, context, and body provenance are inconsistent",
        ));
    }

    Ok(CallableDefinitionRecordV1 {
        callable: to_stable_callable_with_context(&definition.callable, types.identity_context()),
        origin,
        source_member_index: u32::try_from(definition.source_member_index).map_err(|_| referential("callable source member index exceeds portable range"))?,
        // The wire format duplicates the full effective signature, not just
        // the declaration contract. Reuse the exact canonical row; the
        // imported definition still reconstructs only its declaration contract.
        signature: canonical_signature.clone(),
        body_provenance,
        inherent_body_context,
    })
}

#[allow(dead_code, reason = "kept as the whole-image adapter for the scoped artifact exporter")]
pub(super) fn export_enum_requirements(
    requirements: &EnumRequirementTable,
    enum_semantics: &EnumSemanticTable,
    types: &TypeExportContext<'_>,
) -> Result<Vec<EnumRequirementOwnerV1>, ArtifactError> {
    export_enum_requirements_scoped(requirements, enum_semantics, &super::projection::ArtifactProjectionScope::whole_image(), types)
}

/// Exports enum requirements for exactly the enums `scope` owns, failing closed
/// unless the owned requirement rows cover the owned enum set.
pub(super) fn export_enum_requirements_scoped(
    requirements: &EnumRequirementTable,
    enum_semantics: &EnumSemanticTable,
    scope: &super::projection::ArtifactProjectionScope,
    types: &TypeExportContext<'_>,
) -> Result<Vec<EnumRequirementOwnerV1>, ArtifactError> {
    let owned_enums = enum_semantics.enums.iter().filter(|(id, _)| scope.owns_declaration(id)).count();
    let owned_requirements = requirements.requirements.iter().filter(|(id, _)| scope.owns_declaration(id)).count();
    let owned_statuses = requirements.case_statuses.iter().filter(|(id, _)| scope.owns_declaration(id)).count();
    if owned_requirements != owned_enums || owned_statuses != owned_requirements {
        return Err(referential("enum requirement table does not cover the published enum owner set"));
    }

    let mut owners = Vec::with_capacity(owned_requirements);
    for (owner, owner_requirements) in requirements.requirements.iter().filter(|(id, _)| scope.owns_declaration(id)) {
        let enum_info = enum_semantics
            .enum_info(owner)
            .ok_or_else(|| referential("enum requirement owner has no structural enum authority"))?;
        let statuses = requirements
            .case_statuses
            .get(owner)
            .ok_or_else(|| referential("enum requirement owner has no case-status table entry"))?;
        let stable_owner = to_stable_declaration_with_context(owner, types.identity_context());

        let mut requirement_records = Vec::with_capacity(owner_requirements.len());
        for (source_order, requirement) in owner_requirements.iter().enumerate() {
            let source_order = u32::try_from(source_order).map_err(|_| referential("enum requirement source order exceeds portable range"))?;
            let source = requirement
                .source
                .as_ref()
                .map(|source| -> Result<_, ArtifactError> {
                    if source.module != owner.module || source.range.start > source.range.end {
                        return Err(referential("enum requirement source span disagrees with its owner"));
                    }
                    Ok(EnumRequirementSourceV1 {
                        module: to_stable_module_with_context(&source.module, types.identity_context()),
                        range: telos_compiler_artifact::module_world::SpanV1 {
                            start: u64::try_from(source.range.start).map_err(|_| referential("enum requirement span start exceeds portable range"))?,
                            end: u64::try_from(source.range.end).map_err(|_| referential("enum requirement span end exceeds portable range"))?,
                        },
                    })
                })
                .transpose()?;
            requirement_records.push(EnumRequirementRecordV1 {
                requirement: enum_requirement_callable(requirement, owner, types.identity_context())?,
                signature: export_callable_signature(&requirement.signature, types)?,
                source_order,
                source,
            });
        }
        requirement_records.sort_unstable_by(|left, right| left.requirement.cmp(&right.requirement));

        let expected_status_count = owner_requirements
            .len()
            .checked_mul(enum_info.variants.len())
            .ok_or_else(|| referential("enum requirement case status count overflow"))?;
        if statuses.len() != expected_status_count {
            return Err(referential("enum requirement case statuses do not cover requirements and variants"));
        }
        let mut status_records = Vec::with_capacity(statuses.len());
        if !enum_info.variants.is_empty() {
            for (index, status) in statuses.iter().enumerate() {
                let requirement_order = index / enum_info.variants.len();
                let variant_order = index % enum_info.variants.len();
                let requirement = &owner_requirements[requirement_order];
                let variant = &enum_info.variants[variant_order];
                if status.requirement != requirement.id || status.variant != *variant {
                    return Err(referential("enum requirement case status order disagrees with semantic owner order"));
                }
                let portable_status = match &status.status {
                    CaseRequirementStatus::Satisfied { implementation } => CaseRequirementStatusV1::Satisfied {
                        implementation: to_stable_callable_with_context(implementation, types.identity_context()),
                    },
                    CaseRequirementStatus::Missing => CaseRequirementStatusV1::Missing,
                    CaseRequirementStatus::Incompatible { implementation } => CaseRequirementStatusV1::Incompatible {
                        implementation: to_stable_callable_with_context(implementation, types.identity_context()),
                    },
                    CaseRequirementStatus::Blocked => CaseRequirementStatusV1::Blocked,
                };
                status_records.push(CaseRequirementResultV1 {
                    variant: to_stable_variant_with_context(variant, types.identity_context()),
                    requirement: enum_requirement_callable(requirement, owner, types.identity_context())?,
                    requirement_order: u32::try_from(requirement_order).map_err(|_| referential("enum requirement order exceeds portable range"))?,
                    variant_order: u32::try_from(variant_order).map_err(|_| referential("enum variant order exceeds portable range"))?,
                    status: portable_status,
                });
            }
        }

        owners.push(EnumRequirementOwnerV1 {
            owner: stable_owner,
            requirements: requirement_records,
            case_statuses: status_records,
        });
    }
    owners.sort_unstable_by(|left, right| left.owner.cmp(&right.owner));

    for (owner, _) in requirements.case_statuses.iter() {
        if !requirements.requirements.contains_key(owner) {
            return Err(referential("enum case-status owner has no requirement owner row"));
        }
    }
    Ok(owners)
}

pub(crate) fn export_type_member_selector(selector: &crate::types::type_member::TypeMemberSelector) -> TypeMemberSelectorV1 {
    match selector {
        crate::types::type_member::TypeMemberSelector::Named(name) => TypeMemberSelectorV1::Named { name: name.to_string() },
        crate::types::type_member::TypeMemberSelector::Subscript => TypeMemberSelectorV1::Subscript,
    }
}

fn export_associated_selector(base: &telos_common::selector::SelectorBase) -> TypeMemberSelectorV1 {
    match base {
        telos_common::selector::SelectorBase::Named(name) => TypeMemberSelectorV1::Named { name: name.clone() },
        telos_common::selector::SelectorBase::Subscript => TypeMemberSelectorV1::Subscript,
    }
}

fn export_type_member_domain(domain: crate::types::type_member::TypeMemberDomain, types: &TypeExportContext<'_>) -> Result<TypeMemberDomainV1, ArtifactError> {
    Ok(match domain {
        crate::types::type_member::TypeMemberDomain::Kind(kind) => TypeMemberDomainV1::Kind { kind: types.kind(kind)? },
        crate::types::type_member::TypeMemberDomain::ValueType(ty) => TypeMemberDomainV1::ValueType { ty: types.ty(ty)? },
    })
}

fn export_intrinsic_type_operation(operation: crate::types::type_member::IntrinsicTypeOperation) -> IntrinsicTypeOperationV1 {
    use crate::types::type_member::IntrinsicTypeOperation as Native;
    match operation {
        Native::TuplePositionals => IntrinsicTypeOperationV1::TuplePositionals,
        Native::TupleLabeled => IntrinsicTypeOperationV1::TupleLabeled,
        Native::TupleEntries => IntrinsicTypeOperationV1::TupleEntries,
        Native::TupleElement => IntrinsicTypeOperationV1::TupleElement,
        Native::TupleAt => IntrinsicTypeOperationV1::TupleAt,
        Native::TupleMap => IntrinsicTypeOperationV1::TupleMap,
        Native::RecordFields => IntrinsicTypeOperationV1::RecordFields,
        Native::RecordValue => IntrinsicTypeOperationV1::RecordValue,
        Native::RecordMap => IntrinsicTypeOperationV1::RecordMap,
        Native::TypePackMap => IntrinsicTypeOperationV1::TypePackMap,
        Native::LabeledTypePackMap => IntrinsicTypeOperationV1::LabeledTypePackMap,
        Native::RecordRowMap => IntrinsicTypeOperationV1::RecordRowMap,
        Native::CompleteTypePackPositionals => IntrinsicTypeOperationV1::CompleteTypePackPositionals,
        Native::CompleteTypePackLabeled => IntrinsicTypeOperationV1::CompleteTypePackLabeled,
        Native::CompleteTypePackMap => IntrinsicTypeOperationV1::CompleteTypePackMap,
        Native::UnorderedShapeLookup => IntrinsicTypeOperationV1::UnorderedShapeLookup,
        Native::UnorderedShapeView => IntrinsicTypeOperationV1::UnorderedShapeView,
        Native::UnorderedShapeTail => IntrinsicTypeOperationV1::UnorderedShapeTail,
        Native::BehavioralSurface => IntrinsicTypeOperationV1::BehavioralSurface,
        Native::BehavioralAssociated => IntrinsicTypeOperationV1::BehavioralAssociated,
        Native::ProtocolLookup => IntrinsicTypeOperationV1::ProtocolLookup,
        Native::ProtocolResolve => IntrinsicTypeOperationV1::ProtocolResolve,
        Native::ProtocolPick => IntrinsicTypeOperationV1::ProtocolPick,
        Native::ProtocolOmit => IntrinsicTypeOperationV1::ProtocolOmit,
        Native::ProtocolMerge => IntrinsicTypeOperationV1::ProtocolMerge,
        Native::ProtocolOverride => IntrinsicTypeOperationV1::ProtocolOverride,
        Native::ProtocolOptional => IntrinsicTypeOperationV1::ProtocolOptional,
        Native::ProtocolAllOptional => IntrinsicTypeOperationV1::ProtocolAllOptional,
        Native::ProtocolClosed => IntrinsicTypeOperationV1::ProtocolClosed,
        Native::ProtocolOpen => IntrinsicTypeOperationV1::ProtocolOpen,
        Native::ProtocolRequirements => IntrinsicTypeOperationV1::ProtocolRequirements,
        Native::ProtocolMapResults => IntrinsicTypeOperationV1::ProtocolMapResults,
        Native::ProtocolMapArguments => IntrinsicTypeOperationV1::ProtocolMapArguments,
    }
}

fn export_type_member_implementation(implementation: telos_common::modifier::ImplementationKind) -> TypeMemberImplementationV1 {
    match implementation {
        telos_common::modifier::ImplementationKind::Telos => TypeMemberImplementationV1::Telos,
        telos_common::modifier::ImplementationKind::Native => TypeMemberImplementationV1::Native,
        telos_common::modifier::ImplementationKind::Foreign => TypeMemberImplementationV1::Foreign,
        telos_common::modifier::ImplementationKind::Intrinsic => TypeMemberImplementationV1::Intrinsic,
    }
}

fn export_associated_family_kind(kind: crate::associated::AssociatedFamilyKind) -> AssociatedFamilyKindV1 {
    match kind {
        crate::associated::AssociatedFamilyKind::Variant => AssociatedFamilyKindV1::Variant,
        crate::associated::AssociatedFamilyKind::DataConstructor => AssociatedFamilyKindV1::DataConstructor,
        crate::associated::AssociatedFamilyKind::StaticDomain => AssociatedFamilyKindV1::StaticDomain,
        crate::associated::AssociatedFamilyKind::TypeMember => AssociatedFamilyKindV1::TypeMember,
        crate::associated::AssociatedFamilyKind::IntrinsicTypeMember => AssociatedFamilyKindV1::IntrinsicTypeMember,
    }
}

fn export_associated_static_domain_declaration(
    declaration: &crate::identity::AssociatedStaticDomainDeclarationId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> StableAssociatedStaticDomainDeclarationRef {
    StableAssociatedStaticDomainDeclarationRef {
        owner: to_stable_declaration_with_context(&declaration.owner, identity),
        name: declaration.name.clone(),
    }
}

fn export_static_case_domain(
    domain: &crate::identity::StaticDomainDeclarationId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> telos_compiler_artifact::semantic::world::StaticCaseDomainV1 {
    use telos_compiler_artifact::semantic::world::StaticCaseDomainV1;
    match domain {
        crate::identity::StaticDomainDeclarationId::Nominal(declaration) => StaticCaseDomainV1::Nominal {
            declaration: to_stable_declaration_with_context(declaration, identity),
        },
        crate::identity::StaticDomainDeclarationId::Associated(declaration) => StaticCaseDomainV1::Associated {
            declaration: export_associated_static_domain_declaration(declaration, identity),
        },
    }
}

/// The checker records a set of observations ordered by native identities.
fn export_ordered_semantic_dependencies(
    dependencies: &[crate::checker::analysis::SemanticDependency],
    types: &TypeExportContext<'_>,
) -> Result<Vec<telos_compiler_artifact::semantic::world::StaticSemanticDependencyV1>, ArtifactError> {
    let mut portable = dependencies
        .iter()
        .map(|dependency| {
            let dependency = export_static_semantic_dependency(dependency, types)?;
            Ok((dependency.canonical_order_key()?, dependency))
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    portable.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
    Ok(portable.into_iter().map(|(_, dependency)| dependency).collect())
}

fn export_static_semantic_dependency(
    dependency: &crate::checker::analysis::SemanticDependency,
    types: &TypeExportContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::StaticSemanticDependencyV1, ArtifactError> {
    use crate::checker::analysis::SemanticDependency as Dependency;
    use telos_compiler_artifact::semantic::world::{ConformanceTargetV1, StaticConstantSymbolV1, StaticSemanticDependencyV1 as Portable};
    Ok(match dependency {
        Dependency::DeclarationShell(owner) => Portable::DeclarationShell {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::TraitHeader(owner) => Portable::TraitHeader {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::CallableSignature(callable) => Portable::CallableSignature {
            callable: to_stable_callable_with_context(callable, types.identity_context()),
        },
        Dependency::CallableDeclarationContract(callable) => Portable::CallableDeclarationContract {
            callable: to_stable_callable_with_context(callable, types.identity_context()),
        },
        Dependency::FieldSignature(field) => Portable::FieldSignature {
            field: telos_compiler_artifact::semantic::world::StaticFieldDependencyV1 {
                owner: to_stable_declaration_with_context(&field.owner, types.identity_context()),
                side: to_stable_dispatch_side(field.side),
                name: field.name.clone(),
            },
        },
        Dependency::DeclarationSurface(owner) => Portable::DeclarationSurface {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::TraitSurface(owner) => Portable::TraitSurface {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::ConformanceDispatch(head_id) => Portable::ConformanceHeadDispatch {
            head: super::identity::to_stable_conformance_head_with_context(head_id, types.identity_context()),
        },
        Dependency::TraitDispatchBucket(bucket) => Portable::TraitDispatchBucket {
            target: match &bucket.target_family {
                crate::trait_dispatch::TraitDispatchTargetFamily::Declaration(declaration) => ConformanceTargetV1::Declaration {
                    declaration: to_stable_declaration_with_context(declaration, types.identity_context()),
                },
                crate::trait_dispatch::TraitDispatchTargetFamily::ExactEnumCase(variant) => ConformanceTargetV1::ExactEnumCase {
                    variant: to_stable_variant_with_context(variant, types.identity_context()),
                },
            },
            selector: export_exact_selector(&bucket.selector),
            side: to_stable_dispatch_side(bucket.side),
        },
        Dependency::GenericConformance(key) => Portable::GenericConformance {
            subject: export_type_term(&key.subject, types)?,
            trait_ref: export_trait_ref_identity(&key.trait_ref, types)?,
        },
        Dependency::HierarchyEdge(owner) => Portable::HierarchyEdge {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::LinkedInterface(module) => Portable::LinkedInterface {
            module: to_stable_module_with_context(module, types.identity_context()),
        },
        Dependency::DataDeclaration(owner) => Portable::DataDeclaration {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::EnumDeclaration(owner) => Portable::EnumDeclaration {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::AssociatedSurface(owner) => Portable::AssociatedSurface {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::TypeMemberDeclaration(member) => Portable::TypeMemberDeclaration {
            owner: to_stable_declaration_with_context(&member.owner, types.identity_context()),
            selector: export_type_member_selector(&member.selector),
        },
        Dependency::StaticDomainCaseCatalog(domain) => Portable::StaticDomainCaseCatalog {
            domain: export_static_case_domain(domain, types.identity_context()),
        },
        Dependency::StaticCaseSignature(case) => Portable::StaticCaseSignature {
            domain: export_static_case_domain(&case.domain, types.identity_context()),
            selector: export_exact_selector(&case.selector),
        },
        Dependency::StaticDefinition(owner) => Portable::StaticDefinition {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::StaticConstant(id) => Portable::StaticConstant {
            symbol: StaticConstantSymbolV1 {
                module: to_stable_module_with_context(&id.0.module, types.identity_context()),
                name: id.0.name.clone(),
            },
        },
        Dependency::ModuleStaticBindingCatalog(module) => Portable::ModuleStaticBindingCatalog {
            module: to_stable_module_with_context(module, types.identity_context()),
        },
        Dependency::ConstructorInitialization(owner) => Portable::ConstructorInitialization {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
        },
        Dependency::ResolvedImport(site) => Portable::ResolvedImport {
            module: to_stable_module_with_context(&site.importer, types.identity_context()),
            local_id: site.local.0,
        },
        Dependency::LinkedName(module, name) => Portable::LinkedName {
            module: to_stable_module_with_context(module, types.identity_context()),
            name: name.clone().into_boxed_str(),
        },
        Dependency::PublicExport(module, name) => Portable::PublicExport {
            module: to_stable_module_with_context(module, types.identity_context()),
            name: name.clone().into_boxed_str(),
        },
        Dependency::ModuleStaticBindings(module) => Portable::ModuleStaticBindings {
            module: to_stable_module_with_context(module, types.identity_context()),
        },
        Dependency::ModuleBehaviorCatalog(module) => Portable::ModuleBehaviorCatalog {
            module: to_stable_module_with_context(module, types.identity_context()),
        },
        Dependency::ModuleBehaviorRoute(module, selector) => Portable::ModuleBehaviorRoute {
            module: to_stable_module_with_context(module, types.identity_context()),
            selector: export_exact_selector(selector),
        },
    })
}

fn export_static_constant_symbol(
    id: &crate::static_constant::StaticConstantId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> telos_compiler_artifact::semantic::world::StaticConstantSymbolV1 {
    telos_compiler_artifact::semantic::world::StaticConstantSymbolV1 {
        module: to_stable_module_with_context(&id.0.module, identity),
        name: id.0.name.clone(),
    }
}

fn export_source_range(range: telos_common::range::SourceRange) -> Result<telos_compiler_artifact::module_world::SpanV1, ArtifactError> {
    Ok(telos_compiler_artifact::module_world::SpanV1 {
        start: u64::try_from(range.start).map_err(|_| referential("static-case source start exceeds portable range"))?,
        end: u64::try_from(range.end).map_err(|_| referential("static-case source end exceeds portable range"))?,
    })
}

fn export_associated_member(
    member: &crate::associated::AssociatedMemberId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> AssociatedMemberV1 {
    match member {
        crate::associated::AssociatedMemberId::Variant(variant) => AssociatedMemberV1::Variant {
            variant: to_stable_variant_with_context(variant, identity),
        },
        crate::associated::AssociatedMemberId::DataConstructor(constructor) => AssociatedMemberV1::DataConstructor {
            owner: to_stable_declaration_with_context(&constructor.owner, identity),
        },
        crate::associated::AssociatedMemberId::DataComponent(component) => AssociatedMemberV1::DataComponent {
            owner: to_stable_declaration_with_context(&component.owner, identity),
            index: component.index,
        },
        crate::associated::AssociatedMemberId::StaticDomain(declaration) => AssociatedMemberV1::StaticDomain {
            declaration: export_associated_static_domain_declaration(declaration, identity),
        },
        crate::associated::AssociatedMemberId::TypeMember(member) => AssociatedMemberV1::TypeMember {
            owner: to_stable_declaration_with_context(&member.owner, identity),
            selector: export_type_member_selector(&member.selector),
        },
    }
}

pub(super) struct ExportedAssociatedAuthority {
    pub type_member_declarations: Vec<TypeMemberDeclarationRecordV1>,
    pub associated_static_domains: Vec<AssociatedStaticDomainRecordV1>,
    pub associated_surfaces: Vec<AssociatedSurfaceRecordV1>,
}

fn export_selector_kind(kind: telos_common::selector::SelectorKind) -> SelectorKindV1 {
    use telos_common::selector::SelectorKind as Native;
    match kind {
        Native::Getter => SelectorKindV1::Getter,
        Native::Setter => SelectorKindV1::Setter,
        Native::Method => SelectorKindV1::Method,
        Native::SubscriptGet => SelectorKindV1::SubscriptGet,
        Native::SubscriptSet => SelectorKindV1::SubscriptSet,
    }
}

fn export_selector_slot(slot: &telos_common::selector::SelectorSlot) -> SelectorSlotV1 {
    match slot {
        telos_common::selector::SelectorSlot::Positional => SelectorSlotV1::Positional,
        telos_common::selector::SelectorSlot::Label(label) => SelectorSlotV1::Label {
            label: label.clone().into_boxed_str(),
        },
    }
}

pub(crate) fn export_family_operation_shape(shape: &crate::types::family::FamilyOperationShape) -> FamilyOperationShapeV1 {
    FamilyOperationShapeV1 {
        kind: export_selector_kind(shape.kind),
        slots: shape.slots.iter().map(export_selector_slot).collect(),
    }
}

pub(crate) fn export_exact_selector(selector: &telos_common::selector::Selector) -> ExactSelectorV1 {
    ExactSelectorV1 {
        base: export_associated_selector(&selector.base),
        kind: export_selector_kind(selector.kind),
        slots: selector.slots.iter().map(export_selector_slot).collect(),
    }
}

pub(crate) fn export_selector_pattern(pattern: &telos_common::selector::SelectorPattern) -> SelectorPatternSpecV1 {
    use telos_common::selector::SelectorKindPattern as Native;
    SelectorPatternSpecV1 {
        base: match &pattern.base {
            telos_common::selector::SelectorBasePattern::Named(name) => export_associated_selector(&telos_common::selector::SelectorBase::Named(name.clone())),
            telos_common::selector::SelectorBasePattern::Subscript => export_associated_selector(&telos_common::selector::SelectorBase::Subscript),
            telos_common::selector::SelectorBasePattern::Any => export_associated_selector(&telos_common::selector::SelectorBase::Named("_".to_string())),
        },
        kind: match pattern.kind {
            Native::Any => SelectorKindPatternV1::Any,
            Native::AnyNamed => SelectorKindPatternV1::AnyNamed,
            Native::NamedAccessors => SelectorKindPatternV1::NamedAccessors,
            Native::AnySubscript => SelectorKindPatternV1::AnySubscript,
            Native::Exact(kind) => SelectorKindPatternV1::Exact {
                kind: export_selector_kind(kind),
            },
        },
        prefix: pattern.prefix.iter().map(export_selector_slot).collect(),
        suffix: pattern.suffix.iter().map(export_selector_slot).collect(),
        has_gap: pattern.has_gap,
    }
}

fn export_invocation_target(
    target: &crate::identity::InvocationTargetId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> InvocationTargetV1 {
    match target {
        crate::identity::InvocationTargetId::Behavioral(callable) => InvocationTargetV1::Behavioral {
            callable: to_stable_callable_with_context(callable, identity),
        },
        crate::identity::InvocationTargetId::VariantConstructor(constructor) => InvocationTargetV1::VariantConstructor {
            variant: to_stable_variant_with_context(&constructor.variant, identity),
        },
        crate::identity::InvocationTargetId::DataConstructor(constructor) => InvocationTargetV1::DataConstructor {
            owner: to_stable_declaration_with_context(&constructor.owner, identity),
        },
        crate::identity::InvocationTargetId::DataComponent(component) => InvocationTargetV1::DataComponent {
            owner: to_stable_declaration_with_context(&component.owner, identity),
            index: component.index,
        },
    }
}

fn export_conditional_dispatch_selection(
    selection: &crate::dispatch::ConditionalDispatchSelection,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> ConditionalDispatchSelectionV1 {
    ConditionalDispatchSelectionV1 {
        impl_id: to_stable_impl_with_context(&selection.impl_id, identity),
        callable: to_stable_callable_with_context(&selection.callable, identity),
        declaring_owner: to_stable_declaration_with_context(&selection.declaring_owner, identity),
        side: match selection.side {
            crate::identity::DispatchSide::Instance => 0,
            crate::identity::DispatchSide::Class => 1,
        },
    }
}

pub(super) fn export_semantic_denotation(
    denotation: &crate::types::denotation::SemanticDenotation,
    types: &TypeExportContext<'_>,
) -> Result<SemanticDenotationV1, ArtifactError> {
    use crate::types::denotation::{AssociatedValueDenotation, SemanticDenotation};
    Ok(match denotation {
        SemanticDenotation::TypeForm(ty) => SemanticDenotationV1::TypeForm { ty: types.ty(*ty)? },
        SemanticDenotation::Kind(kind) => SemanticDenotationV1::Kind { kind: types.kind(*kind)? },
        SemanticDenotation::StaticDomain(domain) => SemanticDenotationV1::StaticDomain {
            domain: types.domain(*domain)?,
        },
        SemanticDenotation::StaticTerm(term) => SemanticDenotationV1::StaticTerm { term: types.ty(*term)? },
        SemanticDenotation::StaticApplication(_) => {
            return Err(referential("checked static-application rows are not retained by a portable callable body"));
        }
        SemanticDenotation::AssociatedValue(value) => SemanticDenotationV1::AssociatedValue {
            value: match &**value {
                AssociatedValueDenotation::Exact {
                    owner_form,
                    lookup_owner,
                    member,
                    target,
                } => AssociatedValueDenotationV1::Exact {
                    owner_form: types.ty(*owner_form)?,
                    lookup_owner: to_stable_declaration_with_context(lookup_owner, types.identity_context()),
                    member: export_associated_member(member, types.identity_context()),
                    target: target.as_ref().as_ref().map(|value| export_invocation_target(value, types.identity_context())),
                },
                AssociatedValueDenotation::Family {
                    owner_form,
                    lookup_owner,
                    family,
                    members,
                } => AssociatedValueDenotationV1::Family {
                    owner_form: types.ty(*owner_form)?,
                    lookup_owner: to_stable_declaration_with_context(lookup_owner, types.identity_context()),
                    family: AssociatedFamilyIdentityV1 {
                        owner: to_stable_declaration_with_context(&family.owner, types.identity_context()),
                        selector: export_associated_selector(&family.base),
                    },
                    members: members
                        .iter()
                        .map(|member| CapturedAssociatedMemberV1 {
                            operation: export_family_operation_shape(&member.operation),
                            member: export_associated_member(&member.member, types.identity_context()),
                            target: member.target.as_ref().map(|value| export_invocation_target(value, types.identity_context())),
                        })
                        .collect(),
                },
            },
        },
        SemanticDenotation::BehavioralFamily(family) => SemanticDenotationV1::BehavioralFamily {
            family: BehavioralFamilyDenotationV1 {
                receiver_type: types.ty(family.receiver_type)?,
                receiver_application: family.receiver_application.map(|ty| types.ty(ty)).transpose()?,
                spec: match &family.spec {
                    crate::checker::associated::BehavioralFamilySpec::Exact(selector) => BehavioralFamilySpecV1::Exact {
                        selector: export_exact_selector(selector),
                    },
                    crate::checker::associated::BehavioralFamilySpec::Pattern(pattern) => BehavioralFamilySpecV1::Pattern {
                        pattern: export_selector_pattern(pattern),
                    },
                },
                members: family
                    .members
                    .iter()
                    .map(|member| CapturedBehavioralMemberV1 {
                        operation: export_family_operation_shape(&member.operation),
                        target: export_invocation_target(&member.target, types.identity_context()),
                        conditional: member
                            .conditional
                            .as_ref()
                            .map(|value| export_conditional_dispatch_selection(value, types.identity_context())),
                    })
                    .collect(),
            },
        },
        SemanticDenotation::ModuleDescriptor(module) => SemanticDenotationV1::ModuleDescriptor {
            module: to_stable_module_with_context(module, types.identity_context()),
        },
    })
}

#[allow(dead_code, reason = "kept as the whole-image adapter for the scoped artifact exporter")]
pub(super) fn export_associated_authority(
    type_member_products: &crate::parent_map::ParentMap<
        crate::types::type_member::TypeMemberDeclarationId,
        std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>,
    >,
    static_domain_products: &crate::ordered_map::OrderedMap<
        crate::identity::AssociatedStaticDomainDeclarationId,
        std::sync::Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>,
    >,
    surface_products: &crate::associated::AssociatedFamilyTable,
    types: &TypeExportContext<'_>,
) -> Result<ExportedAssociatedAuthority, ArtifactError> {
    export_associated_authority_scoped(
        type_member_products,
        static_domain_products,
        surface_products,
        &super::projection::ArtifactProjectionScope::whole_image(),
        types,
    )
}

/// Exports associated type-member, static-domain, and surface authority owned by `scope`.
pub(super) fn export_associated_authority_scoped(
    type_member_products: &crate::parent_map::ParentMap<
        crate::types::type_member::TypeMemberDeclarationId,
        std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>,
    >,
    static_domain_products: &crate::ordered_map::OrderedMap<
        crate::identity::AssociatedStaticDomainDeclarationId,
        std::sync::Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>,
    >,
    surface_products: &crate::associated::AssociatedFamilyTable,
    scope: &super::projection::ArtifactProjectionScope,
    types: &TypeExportContext<'_>,
) -> Result<ExportedAssociatedAuthority, ArtifactError> {
    let mut type_member_products = type_member_products.iter().filter(|(id, _)| scope.owns_type_member(id)).collect::<Vec<_>>();
    type_member_products.sort_unstable_by_key(|(left, _)| *left);
    let mut type_member_declarations = Vec::with_capacity(type_member_products.len());
    for (id, product) in type_member_products {
        if id != &product.id || product.signature.selector != id.selector {
            return Err(referential("type-member declaration identity does not match its checked product"));
        }
        let parameters = product
            .signature
            .parameters
            .iter()
            .map(|parameter| {
                Ok(TypeMemberParameterV1 {
                    name: parameter.name.clone(),
                    domain: export_type_member_domain(parameter.domain, types)?,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        type_member_declarations.push(TypeMemberDeclarationRecordV1 {
            owner: to_stable_declaration_with_context(&id.owner, types.identity_context()),
            selector: export_type_member_selector(&id.selector),
            parameters,
            result_domain: export_type_member_domain(product.signature.result_domain, types)?,
            intrinsic: product.signature.intrinsic.map(export_intrinsic_type_operation),
            implementation: export_type_member_implementation(product.signature.implementation),
        });
    }

    let mut associated_static_domains = Vec::with_capacity(static_domain_products.len());
    for (id, product) in static_domain_products.iter().filter(|(id, _)| scope.owns_associated_static_domain(id)) {
        if id != &product.id {
            return Err(referential("associated static-domain identity does not match its checked product"));
        }
        associated_static_domains.push(AssociatedStaticDomainRecordV1 {
            declaration: export_associated_static_domain_declaration(id, types.identity_context()),
            domain: types.domain(product.domain)?,
            constructors: product
                .constructors
                .iter()
                .map(|&constructor| types.constructor(constructor))
                .collect::<Result<Vec<_>, _>>()?,
        });
    }

    let mut associated_surface_products = surface_products
        .surfaces
        .iter()
        .filter(|(id, _)| scope.owns_declaration(id))
        .collect::<Vec<_>>();
    associated_surface_products.sort_unstable_by_key(|(left, _)| *left);
    let mut associated_surfaces = Vec::with_capacity(associated_surface_products.len());
    for (owner, surface) in associated_surface_products {
        if owner != &surface.owner {
            return Err(referential("associated surface owner does not match its table identity"));
        }
        let mut families = Vec::with_capacity(surface.families.len());
        for (base, family) in &surface.families {
            if family.id.owner != *owner || family.id.base != *base {
                return Err(referential("associated family identity does not match its surface key"));
            }
            families.push(AssociatedFamilyRecordV1 {
                selector: export_associated_selector(base),
                kind: export_associated_family_kind(family.kind),
                members: family
                    .members
                    .iter()
                    .map(|member| export_associated_member(member, types.identity_context()))
                    .collect(),
            });
        }
        associated_surfaces.push(AssociatedSurfaceRecordV1 {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
            families,
        });
    }

    Ok(ExportedAssociatedAuthority {
        type_member_declarations,
        associated_static_domains,
        associated_surfaces,
    })
}

fn export_static_callable_program(
    program: &crate::static_callable::StaticCallableProgram,
    analysis: &crate::checker::analysis::CallableAnalysis,
    store: &TypeStore,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    limits: &ValidationLimits,
) -> Result<telos_compiler_artifact::semantic::world::StaticCallableProgramV1, ArtifactError> {
    use telos_compiler_artifact::semantic::world as wire;

    if analysis.callable != program.callable {
        return Err(referential("static callable program and analysis owners disagree"));
    }

    let ordinals = CallableAnalysisOrdinalMap::new(&program.callable, analysis, types.identity_context())?;
    let mut evidence = CallableConformanceEvidenceExport {
        types,
        store,
        ordinals: Some(&ordinals),
        portable_explanations: None,
        portable_causes: None,
        max_nodes: limits.max_semantic_entries_per_family,
        max_depth: limits.max_recursion_depth,
        active_arc_addresses: std::collections::HashSet::new(),
        nodes: Vec::new(),
    };

    let calls = program
        .calls
        .iter()
        .map(|site| {
            let specialization = site
                .specialization
                .as_ref()
                .map(|specialization| -> Result<_, ArtifactError> {
                    let mut bindings = specialization
                        .bindings
                        .iter()
                        .map(|(parameter, argument)| {
                            let argument = match argument {
                                crate::types::store::StaticArgument::Term(term) => {
                                    telos_compiler_artifact::semantic::type_store::StaticArgumentV1::Term { term: types.ty(*term)? }
                                }
                                crate::types::store::StaticArgument::RecordRow(row) => {
                                    telos_compiler_artifact::semantic::type_store::StaticArgumentV1::RecordRow { row: types.row(*row)? }
                                }
                                crate::types::store::StaticArgument::DynamicType => {
                                    telos_compiler_artifact::semantic::type_store::StaticArgumentV1::DynamicType
                                }
                                crate::types::store::StaticArgument::Value(_) => types.args(std::slice::from_ref(argument))?.remove(0),
                            };
                            Ok(wire::CallableStaticArgumentBindingV1 {
                                parameter: types.parameter(*parameter)?,
                                argument,
                            })
                        })
                        .collect::<Result<Vec<_>, ArtifactError>>()?;
                    bindings.sort_unstable_by_key(|binding| binding.parameter);
                    if bindings.windows(2).any(|pair| pair[0].parameter == pair[1].parameter) {
                        return Err(referential("static call specialization has duplicate parameters"));
                    }
                    let conformances = specialization
                        .conformances
                        .iter()
                        .map(|binding| evidence.binding(binding, 0))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(wire::CallableCallSpecializationV1 {
                        callable: to_stable_callable_with_context(&specialization.callable, types.identity_context()),
                        bindings,
                        conformances,
                    })
                })
                .transpose()?;
            let dispatch = match &site.dispatch {
                crate::static_callable::StaticCallDispatch::Exact => wire::StaticCallableDispatchV1::Exact,
                crate::static_callable::StaticCallDispatch::Assumed { conformance, requirement } => wire::StaticCallableDispatchV1::Assumed {
                    conformance: export_generic_conformance_key(conformance, types)?,
                    requirement: export_callable_requirement_identity(requirement, types.identity_context()),
                },
            };
            Ok(wire::StaticCallableCallSiteV1 {
                target: to_stable_callable_with_context(&site.target, types.identity_context()),
                specialization,
                dispatch,
                conditional_capability: site
                    .conditional
                    .as_ref()
                    .map(|capability| evidence.conditional_capability(capability, 0))
                    .transpose()?,
                result_type: site.result_type.map(|ty| types.ty(ty)).transpose()?,
                source: telos_compiler_artifact::module_world::SpanV1 {
                    start: u64::try_from(site.source_range.start).map_err(|_| referential("static call source range start exceeds portable range"))?,
                    end: u64::try_from(site.source_range.end).map_err(|_| referential("static call source range end exceeds portable range"))?,
                },
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;

    let patterns = program
        .patterns
        .iter()
        .map(|pattern| {
            let mut bindings = pattern
                .bindings
                .iter()
                .map(|(binding, slot)| {
                    let binding = *ordinals
                        .bindings
                        .get(binding)
                        .ok_or_else(|| referential("static pattern binding is absent from its callable owner"))?;
                    Ok(wire::StaticCallablePatternBindingV1 { binding, slot: *slot })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            bindings.sort_unstable_by_key(|binding| binding.binding);
            if bindings.windows(2).any(|pair| pair[0].binding == pair[1].binding) {
                return Err(referential("static callable pattern contains duplicate bindings"));
            }
            let match_expression = *ordinals
                .expressions
                .get(&pattern.match_expression)
                .ok_or_else(|| referential("static callable pattern match expression is absent from its callable owner"))?;
            Ok(wire::StaticCallablePatternV1 {
                match_expression,
                arm_index: pattern.arm_index,
                bindings,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    if program.static_constant_reads.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(referential("static callable constant reads are not uniquely sorted"));
    }
    let mut static_constant_reads = program
        .static_constant_reads
        .iter()
        .map(|symbol| wire::StaticConstantSymbolV1 {
            module: to_stable_module_with_context(&symbol.module, types.identity_context()),
            name: symbol.name.clone(),
        })
        .collect::<Vec<_>>();
    static_constant_reads.sort_unstable_by(|left, right| (&left.module, &left.name).cmp(&(&right.module, &right.name)));
    if static_constant_reads
        .windows(2)
        .any(|pair| (&pair[0].module, &pair[0].name) >= (&pair[1].module, &pair[1].name))
    {
        return Err(referential("static callable constant reads are not uniquely sorted"));
    }

    let mut applications = wire::StaticCallableApplicationRowsV1::default();
    for (ordinal, row) in program.applications.iter().enumerate() {
        let expression = ordinals
            .expressions
            .get(&row.expression)
            .copied()
            .ok_or_else(|| referential("static callable application expression is absent"))?;
        let checked = analysis
            .static_applications
            .get(&row.expression)
            .ok_or_else(|| referential("static callable application lacks checked authority"))?;
        if checked.target != row.target || checked.signature != row.signature || checked.source_range != row.source_range {
            return Err(referential("static callable application disagrees with checked authority"));
        }
        let arguments = row
            .arguments
            .iter()
            .map(|argument| {
                use crate::static_definition::CanonicalStaticApplicationArgument as A;
                Ok(match argument {
                    A::Value { parameter_index } => wire::CanonicalStaticApplicationArgumentV1::Value {
                        parameter_index: *parameter_index,
                    },
                    _ => return Err(referential("unsupported callable application execution argument")),
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        applications.expressions.push(expression);
        applications.rows.push(wire::CanonicalCheckedStaticApplicationV1 {
            ordinal: u32::try_from(ordinal).map_err(|_| referential("static callable application ordinal exceeds portable range"))?,
            source: export_source_range(row.source_range)?,
            target: to_stable_declaration_with_context(&row.target, types.identity_context()),
            signature: crate::artifact::operational::export_static_definition_signature(&row.signature, types)?,
            arguments,
        });
    }

    Ok(wire::StaticCallableProgramV1 {
        parameter_count: program.parameter_count,
        local_count: program.local_count,
        root: crate::artifact::operational::export_op(&program.root, statics, types)?,
        calls,
        patterns,
        conformance_evidence: evidence.nodes,
        static_constant_reads,
        applications,
    })
}

fn export_static_callable_body_records(
    snapshot: &SemanticSnapshot,
    scope: &super::projection::ArtifactProjectionScope,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    limits: &ValidationLimits,
) -> Result<Vec<telos_compiler_artifact::semantic::world::StaticCallableBodyRecordV1>, ArtifactError> {
    let lanes = crate::artifact::operational::static_callable_artifact_lanes(snapshot, scope)?;
    let mut records = Vec::with_capacity(lanes.len());
    for (callable, lane) in lanes {
        let Some(crate::static_callable::StaticCallableLowering::Program(program)) = snapshot.static_callable_programs.get(&callable) else {
            return Err(referential("static callable body lane has no executable program"));
        };
        let analysis = snapshot
            .callable_analyses
            .get(&callable)
            .ok_or_else(|| referential("static callable program has no canonical callable analysis"))?;
        records.push(telos_compiler_artifact::semantic::world::StaticCallableBodyRecordV1 {
            callable: to_stable_callable_with_context(&callable, types.identity_context()),
            lane,
            program: export_static_callable_program(program, analysis, &snapshot.store, types, statics, limits)?,
        });
    }
    records.sort_unstable_by(|left, right| left.callable.cmp(&right.callable));
    Ok(records)
}

/// Exports the whole snapshot as the artifact-owned semantic world.
///
/// Canonical Universe convenience; package artifacts use [`export_semantic_world_scoped`].
pub fn export_semantic_world(
    snapshot: &SemanticSnapshot,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    limits: &ValidationLimits,
) -> Result<SemanticWorldV3, ArtifactError> {
    let scope = super::projection::ArtifactProjectionScope::whole_image();
    export_semantic_world_scoped(
        super::projection::ArtifactSemanticProjection::new(snapshot, &scope, *types.identity_context()),
        types,
        statics,
        limits,
    )
}

/// Exports exactly the primary semantic rows the projection's scope owns.
///
/// Dependency-owned rows are omitted; references from owned rows to
/// dependency identities survive as stable references. Derived aggregates
/// (conditional inherent sets) are rebuilt from owned contributions only.
/// `types` and `statics` must have been rooted through the same scope.
pub fn export_semantic_world_scoped(
    projection: super::projection::ArtifactSemanticProjection<'_>,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    limits: &ValidationLimits,
) -> Result<SemanticWorldV3, ArtifactError> {
    if projection
        .snapshot()
        .callable_analyses
        .iter()
        .any(|(id, analysis)| projection.scope().owns_callable(id) && !analysis.static_applications.is_empty())
    {
        return Err(referential("legacy semantic world cannot represent callable static application authority"));
    }
    if projection.snapshot().callable_analyses.iter().any(|(id, analysis)| {
        projection.scope().owns_callable(id) && analysis.expressions.values().any(|expression| expression.tuple_at_source_observation.is_some())
    }) {
        return Err(referential("legacy semantic world cannot represent checked Tuple at observations"));
    }
    export_semantic_world_base(projection, types, statics, limits)
}

fn export_semantic_world_base(
    projection: super::projection::ArtifactSemanticProjection<'_>,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    limits: &ValidationLimits,
) -> Result<SemanticWorldV3, ArtifactError> {
    use telos_compiler_artifact::semantic::world as wire;

    let snapshot = projection.snapshot();
    let scope = projection.scope();
    require_durable_numbering(projection.identity_context())?;
    validate_semantic_world_export_coverage(snapshot, scope, projection.identity_context())?;

    let type_graph = types.project_graph(&snapshot.store, limits)?;
    let structural_contracts = export_structural_primary_contracts_scoped(
        types,
        scope,
        &snapshot.data_semantics,
        &snapshot.enum_semantics,
        &snapshot.declarations,
        &snapshot.hierarchy,
        &snapshot.type_aliases,
        limits,
    )?;
    let static_values = statics.project_graph(snapshot.static_values.as_ref(), types, limits)?;

    let mut ordered_analyses = snapshot.callable_analyses.iter().filter(|(id, _)| scope.owns_callable(id)).collect::<Vec<_>>();
    ordered_analyses.sort_unstable_by(|(left, _), (right, _)| {
        to_stable_callable_with_context(left, projection.identity_context()).cmp(&to_stable_callable_with_context(right, projection.identity_context()))
    });
    let mut portable_explanations = BTreeMap::new();
    let mut portable_causes = BTreeMap::new();
    for (callable, analysis) in ordered_analyses {
        let ordinals = CallableAnalysisOrdinalMap::new(callable, analysis, projection.identity_context())?;
        portable_explanations.insert(callable.clone(), ordinals.explanations);
        for cause in ordinals.diagnostic_causes.keys() {
            if !portable_causes.contains_key(cause) {
                let ordinal = u32::try_from(portable_causes.len()).map_err(|_| referential("witness diagnostic cause ordinal overflow"))?;
                portable_causes.insert(*cause, ordinal);
            }
        }
    }

    let mut ordered_witness_plans = snapshot
        .conformance_witness_plans
        .iter()
        .filter(|(head_id, _)| scope.owns_impl(&head_id.source_impl))
        .collect::<Vec<_>>();
    ordered_witness_plans.sort_unstable_by(|(left, _), (right, _)| {
        super::identity::to_stable_conformance_head_with_context(left, projection.identity_context())
            .cmp(&super::identity::to_stable_conformance_head_with_context(right, projection.identity_context()))
    });
    for (_, plan) in &ordered_witness_plans {
        for diagnostic in plan.diagnostics.iter().chain(plan.associated_type_plan.diagnostics.iter()) {
            if let Some(cause) = diagnostic.root_cause
                && !portable_causes.contains_key(&cause)
            {
                let ordinal = u32::try_from(portable_causes.len()).map_err(|_| referential("witness diagnostic cause ordinal overflow"))?;
                portable_causes.insert(cause, ordinal);
            }
        }
    }
    for rule in snapshot
        .derived_conformance_rules
        .iter()
        .filter(|rule| scope.owns_impl(&rule.head_id.source_impl))
    {
        for diagnostic in &rule.associated_type_plan.diagnostics {
            if let Some(cause) = diagnostic.root_cause
                && !portable_causes.contains_key(&cause)
            {
                let ordinal = u32::try_from(portable_causes.len()).map_err(|_| referential("derived-rule diagnostic cause ordinal overflow"))?;
                portable_causes.insert(cause, ordinal);
            }
        }
    }

    let mut ordered_static_definitions = snapshot
        .static_definitions
        .iter()
        .filter(|(id, product)| scope.owns_declaration(id) && product.canonical_program.is_some())
        .collect::<Vec<_>>();
    ordered_static_definitions.sort_unstable_by(|(left, _), (right, _)| {
        to_stable_declaration_with_context(left, projection.identity_context()).cmp(&to_stable_declaration_with_context(right, projection.identity_context()))
    });
    for (_, product) in &ordered_static_definitions {
        for diagnostic in product.diagnostics.iter() {
            if let Some(cause) = diagnostic.root_cause
                && !portable_causes.contains_key(&cause)
            {
                let ordinal = u32::try_from(portable_causes.len()).map_err(|_| referential("static diagnostic cause ordinal overflow"))?;
                portable_causes.insert(cause, ordinal);
            }
        }
    }
    let mut ordered_static_constants = snapshot
        .static_constants
        .iter()
        .filter(|(id, _)| scope.owns_static_constant(id))
        .collect::<Vec<_>>();
    ordered_static_constants.sort_unstable_by_key(|(left, _)| *left);
    for (_, product) in &ordered_static_constants {
        for diagnostic in product.diagnostics.iter() {
            if let Some(cause) = diagnostic.root_cause
                && !portable_causes.contains_key(&cause)
            {
                let ordinal = u32::try_from(portable_causes.len()).map_err(|_| referential("static constant diagnostic cause ordinal overflow"))?;
                portable_causes.insert(cause, ordinal);
            }
        }
    }
    let mut static_definitions = Vec::with_capacity(ordered_static_definitions.len());
    for (owner, product) in ordered_static_definitions {
        if &product.definition.id != owner {
            return Err(referential("static definition table key disagrees with its product owner"));
        }
        let program = product
            .canonical_program
            .as_ref()
            .ok_or_else(|| referential("static definition has no canonical static program"))?;
        if program.owner.0 != *owner {
            return Err(referential("canonical static program belongs to a different definition"));
        }
        let alias_info = if let Some(alias) = &product.alias_info {
            if alias.declaration != *owner || snapshot.type_aliases.get(owner) != Some(alias.as_ref()) {
                return Err(referential("static definition alias projection disagrees with structural alias authority"));
            }
            Some(to_stable_declaration_with_context(owner, projection.identity_context()))
        } else {
            None
        };
        let dependencies = program
            .dependencies
            .iter()
            .map(|dependency| export_static_semantic_dependency(dependency, types))
            .collect::<Result<Vec<_>, _>>()?;
        let canonical_program = crate::artifact::operational::export_canonical_static_program(program, statics, types, dependencies)?;
        let signature = crate::artifact::operational::export_static_definition_signature(&product.definition.signature, types)?;
        let diagnostics = product
            .diagnostics
            .iter()
            .map(|diagnostic| export_semantic_diagnostic(diagnostic, None, Some(&portable_explanations), Some(&portable_causes), types))
            .collect::<Result<Vec<_>, _>>()?;
        static_definitions.push(wire::StaticDefinitionRecordV1 {
            id: to_stable_declaration_with_context(owner, projection.identity_context()),
            signature,
            source: export_source_range(product.definition.source_range)?,
            alias_info,
            canonical_program,
            diagnostics,
        });
    }

    let mut static_constants = Vec::with_capacity(ordered_static_constants.len());
    for (owner, product) in ordered_static_constants {
        let authority = product
            .authority
            .as_ref()
            .ok_or_else(|| referential("static constant has no source-independent authority"))?;
        if owner != &product.id {
            return Err(referential("static constant table key disagrees with its product owner"));
        }
        let crate::static_eval::StaticEvalOutcome::Reduced(value) = &product.outcome else {
            return Err(referential(format!(
                "canonical static constants require Reduced outcomes: `{owner}` is {:?}",
                product.outcome
            )));
        };
        if product.value != Some(*value)
            || product
                .checked
                .as_ref()
                .is_some_and(|checked| &crate::static_constant::StaticConstantAuthority::from_checked(checked) != authority)
        {
            return Err(referential("static constant outcome or authority disagrees with its source product"));
        }
        let dependencies = export_ordered_semantic_dependencies(&authority.dependencies, types)?;
        let static_constant_reads = authority
            .static_constant_reads
            .iter()
            .map(|symbol| export_static_constant_symbol(&crate::static_constant::StaticConstantId(symbol.clone()), projection.identity_context()))
            .collect();
        let record_key_static_constant_reads = authority
            .record_key_static_constant_reads
            .iter()
            .map(|symbol| export_static_constant_symbol(&crate::static_constant::StaticConstantId(symbol.clone()), projection.identity_context()))
            .collect();
        let diagnostics = product
            .diagnostics
            .iter()
            .map(|diagnostic| export_semantic_diagnostic(diagnostic, None, Some(&portable_explanations), Some(&portable_causes), types))
            .collect::<Result<Vec<_>, _>>()?;
        static_constants.push(wire::StaticConstantRecordV1 {
            symbol: export_static_constant_symbol(owner, projection.identity_context()),
            declaration_source: export_source_range(product.declaration_range)?,
            initializer_source: export_source_range(product.initializer_range)?,
            input_fingerprint: wire::StaticConstantInputRevision(telos_type_meta::fingerprint::Fingerprint128(
                *authority.input_fingerprint.fingerprint().as_bytes(),
            )),
            dependencies,
            static_constant_reads,
            record_key_static_constant_reads,
            result_type: authority.result_type.map(|ty| types.ty(ty)).transpose()?,
            outcome: wire::StaticConstantOutcomeV1::Reduced { value: statics.value(*value)? },
            lkg_value: product.lkg_value.map(|value| statics.value(value)).transpose()?,
            diagnostics,
        });
    }

    let mut ordered_module_bindings = snapshot
        .module_static_bindings
        .iter()
        .filter(|(id, _)| scope.owns_module(id))
        .collect::<Vec<_>>();
    ordered_module_bindings.sort_unstable_by_key(|(left, _)| *left);
    let mut module_static_bindings = Vec::with_capacity(ordered_module_bindings.len());
    for (module, index) in ordered_module_bindings {
        if index.module() != module {
            return Err(referential("module static-binding table key disagrees with its index owner"));
        }
        let mut bindings = Vec::with_capacity(index.len());
        let mut exported_symbols = std::collections::BTreeSet::new();
        for (symbol, fact) in index.iter() {
            if symbol != &fact.symbol {
                return Err(referential("module static-binding key disagrees with its fact symbol"));
            }
            // An imported fact from another project is owned (and exported)
            // by that project's artifact; consumers re-seed it on import.
            if !scope.owns_module(&fact.symbol.module) {
                continue;
            }
            exported_symbols.insert(symbol.clone());
            let analysis = snapshot.callable_analyses.get(&fact.source_body).ok_or_else(|| {
                referential(format!(
                    "module static binding `{}` in `{module}` references an absent callable analysis `{:?}`",
                    symbol.name, fact.source_body
                ))
            })?;
            if analysis.bindings.get(&fact.source_binding) != Some(&fact.state) {
                return Err(referential(format!(
                    "module static binding state disagrees with its callable owner row: `{}` in `{module}` fact={:?} owner={:?}",
                    symbol.name,
                    fact.state,
                    analysis.bindings.get(&fact.source_binding)
                )));
            }
            let ordinals = CallableAnalysisOrdinalMap::new(&fact.source_body, analysis, projection.identity_context())?;
            let source_binding_ordinal = ordinals
                .bindings
                .get(&fact.source_binding)
                .copied()
                .ok_or_else(|| referential("module static binding references an absent owner-local binding ordinal"))?;
            bindings.push(wire::ModuleStaticBindingRecordV1 {
                symbol: export_static_constant_symbol(&crate::static_constant::StaticConstantId(symbol.clone()), projection.identity_context()),
                source_body: to_stable_callable_with_context(&fact.source_body, projection.identity_context()),
                source_binding_ordinal,
                phase: match fact.phase {
                    crate::module_bindings::ModuleBindingPhase::StaticConstant => wire::ModuleStaticBindingPhaseV1::StaticConstant,
                    crate::module_bindings::ModuleBindingPhase::Runtime => wire::ModuleStaticBindingPhaseV1::Runtime,
                },
                declaration_source: export_source_range(fact.declaration_range)?,
                initializer_source: fact.initializer_range.map(export_source_range).transpose()?,
            });
        }
        let visible_names = index
            .visible_symbol_bindings()
            .filter(|(_, symbol)| exported_symbols.contains(*symbol))
            .map(|(name, symbol)| wire::ModuleStaticBindingVisibleNameV1 {
                name: name.into(),
                symbol: export_static_constant_symbol(&crate::static_constant::StaticConstantId(symbol.clone()), projection.identity_context()),
            })
            .collect();
        module_static_bindings.push(wire::ModuleStaticBindingIndexV1 {
            module: to_stable_module_with_context(module, projection.identity_context()),
            bindings,
            visible_names,
        });
    }

    let mut witness_plans = Vec::new();
    for (owner, plan) in ordered_witness_plans {
        if owner != &plan.head_id || owner.source_impl != plan.impl_id || plan.associated_type_plan.impl_id != plan.impl_id {
            return Err(referential("conformance witness plan identity disagrees with its owner"));
        }
        let head_id = super::identity::to_stable_conformance_head_with_context(&plan.head_id, projection.identity_context());
        let source_module = to_stable_module_with_context(&plan.source_module, projection.identity_context());
        let mut trait_args = Vec::with_capacity(plan.trait_ref_template.arguments.len());
        for a in &plan.trait_ref_template.arguments {
            trait_args.push(types.ty(*a)?);
        }
        let trait_ref_template = TraitRefV1 {
            declaration: to_stable_declaration_with_context(&plan.trait_ref_template.declaration, projection.identity_context()),
            arguments: trait_args,
        };
        let target_template = types.ty(plan.target_template)?;
        let generic_signature = if let Some(g) = &plan.generic_signature {
            Some(export_generic_signature(g, types)?)
        } else {
            None
        };
        let mut conformance_export = CallableConformanceEvidenceExport {
            types,
            store: &snapshot.store,
            ordinals: None,
            portable_explanations: Some(&portable_explanations),
            portable_causes: Some(&portable_causes),
            max_nodes: limits.max_semantic_entries_per_family,
            max_depth: limits.max_recursion_depth,
            active_arc_addresses: std::collections::HashSet::new(),
            nodes: Vec::new(),
        };
        let requirement_views = export_callable_requirement_views(plan.requirement_views.iter(), types)?;
        let mut requirements = Vec::with_capacity(plan.requirements.len());
        for (req_id, selection) in &plan.requirements {
            if req_id.owner != plan.trait_ref_template.declaration {
                return Err(referential("witness requirement selection belongs to another trait"));
            }
            requirements.push(wire::CallableRequirementSelectionEntryV1 {
                requirement: export_callable_requirement_identity(req_id, projection.identity_context()),
                selection: conformance_export.selection(selection, 0)?,
            });
        }
        let associated_type_plan = conformance_export.associated_type_plan(&plan.associated_type_plan)?;
        let completeness = conformance_export.completeness(&plan.completeness)?;
        let diagnostics = plan
            .diagnostics
            .iter()
            .map(|diagnostic| export_semantic_diagnostic(diagnostic, None, Some(&portable_explanations), Some(&portable_causes), types))
            .collect::<Result<Vec<_>, _>>()?;
        if plan.fingerprint != crate::impls::conformance_witness_plan_fingerprint(plan, &snapshot.store) {
            return Err(referential("conformance witness plan fingerprint is stale"));
        }
        let fingerprint = plan.fingerprint.raw();
        let ordered_selected_callables: Vec<StableCallableRef> = plan
            .requirements
            .values()
            .filter_map(|req| match req {
                crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
                | crate::impls::RequirementSelectionTemplate::InherentCallable { callable, .. }
                | crate::impls::RequirementSelectionTemplate::TraitDefault { callable } => {
                    Some(to_stable_callable_with_context(callable, projection.identity_context()))
                }
                _ => None,
            })
            .collect();
        let slot_layout_fingerprint = compute_witness_layout_fingerprint(&ordered_selected_callables);
        witness_plans.push(WitnessPlanV1 {
            head_id,
            source_module,
            trait_ref_template,
            target_template,
            generic_signature,
            requirement_views,
            requirements,
            associated_type_plan,
            invalid_explicit_members: plan.invalid_explicit_members,
            completeness,
            diagnostics,
            conformance_evidence: conformance_export.nodes,
            fingerprint,
            ordered_selected_callables,
            slot_layout_fingerprint,
        });
    }

    let mut ordered_derived_rules = snapshot
        .derived_conformance_rules
        .iter()
        .filter(|rule| scope.owns_impl(&rule.head_id.source_impl))
        .collect::<Vec<_>>();
    ordered_derived_rules.sort_unstable_by(|left, right| {
        super::identity::to_stable_conformance_head_with_context(&left.head_id, projection.identity_context()).cmp(
            &super::identity::to_stable_conformance_head_with_context(&right.head_id, projection.identity_context()),
        )
    });
    let mut derived_conformance_rules = Vec::with_capacity(ordered_derived_rules.len());
    for rule in ordered_derived_rules {
        if rule.associated_type_plan.impl_id != rule.impl_id || rule.head_id.source_impl != rule.impl_id {
            return Err(referential("derived conformance rule identity disagrees with its owner"));
        }
        if rule.fingerprint != crate::derived_conformance::derived_conformance_rule_fingerprint(rule, &snapshot.store) {
            return Err(referential("derived conformance rule fingerprint is stale"));
        }
        let mut conformance_export = CallableConformanceEvidenceExport {
            types,
            store: &snapshot.store,
            ordinals: None,
            portable_explanations: Some(&portable_explanations),
            portable_causes: Some(&portable_causes),
            max_nodes: limits.max_semantic_entries_per_family,
            max_depth: limits.max_recursion_depth,
            active_arc_addresses: std::collections::HashSet::new(),
            nodes: Vec::new(),
        };
        let rule = conformance_export.derived_rule(rule, 0)?;
        derived_conformance_rules.push(wire::DerivedConformanceRuleRecordV1 {
            rule,
            conformance_evidence: conformance_export.nodes,
        });
    }

    let mut callable_signatures = Vec::new();
    for (_, sig) in snapshot.callable_signatures.iter().filter(|(id, _)| scope.owns_callable(id)) {
        callable_signatures.push(export_callable_signature(sig, types)?);
    }
    callable_signatures.sort_unstable_by(|left, right| left.callable.cmp(&right.callable));

    let mut callable_definitions = Vec::new();
    for (callable, definition) in snapshot.callable_definitions.iter().filter(|(id, _)| scope.owns_callable(id)) {
        if callable != &definition.callable {
            return Err(referential("callable definition table key disagrees with its owner"));
        }
        let canonical_sig = snapshot
            .callable_signatures
            .get(callable)
            .ok_or_else(|| referential("callable definition has no canonical signature row"))?;
        let stable_callable = to_stable_callable_with_context(callable, types.identity_context());
        let canonical_row = callable_signatures
            .binary_search_by(|row| row.callable.cmp(&stable_callable))
            .ok()
            .map(|index| &callable_signatures[index])
            .ok_or_else(|| referential("callable definition has no exported canonical signature row"))?;
        let mut synchronized = definition.clone();
        synchronized.contract = canonical_sig.declaration_contract();
        callable_definitions.push(export_callable_definition(&synchronized, canonical_row, &snapshot.store, types)?);
    }
    callable_definitions.sort_unstable_by(|left, right| left.callable.cmp(&right.callable));

    let mut callable_analyses = Vec::new();
    for (callable_id, analysis) in snapshot.callable_analyses.iter().filter(|(id, _)| scope.owns_callable(id)) {
        let source_callable = snapshot.callable_signatures.id_for_body(callable_id).unwrap_or_else(|| callable_id.clone());
        let mut binding_source_authorities = std::collections::BTreeMap::new();
        for (binding, state) in &analysis.bindings {
            match analysis.binding_origins.get(binding) {
                Some(crate::checker::analysis::CallableBindingOrigin::ModuleValue { .. }) if state.parameter.is_none() => continue,
                Some(crate::checker::analysis::CallableBindingOrigin::ModuleValue { .. }) => {
                    return Err(referential("callable parameter cannot originate from module storage"));
                }
                Some(crate::checker::analysis::CallableBindingOrigin::BodyLocal) => {}
                None => return Err(referential("callable binding lacks its explicit storage origin")),
            }
            if let Some(site) = snapshot.source_index.source_site_for_binding(callable_id, *binding) {
                binding_source_authorities.insert(
                    *binding,
                    CallableBindingSourceAuthority::Source {
                        site: site.id.clone(),
                        range: site.range,
                    },
                );
            } else if let Some(parameter) = state.parameter.as_ref()
                && snapshot.source_index.parameter_source_site_is_indexed(&source_callable, parameter) == Some(false)
            {
                binding_source_authorities.insert(*binding, CallableBindingSourceAuthority::GeneratedReceiver);
            } else {
                return Err(referential(format!(
                    "callable source binding lacks its canonical formal attachment: callable={callable_id:?}, source_callable={source_callable:?}, binding={binding:?}, name={:?}, range={:?}, parameter={:?}, origin={:?}",
                    state.name,
                    state.range,
                    state.parameter,
                    analysis.binding_origins.get(binding),
                )));
            }
        }
        callable_analyses.push(export_callable_analysis_record(
            callable_id,
            analysis,
            &binding_source_authorities,
            types,
            &snapshot.store,
            &snapshot.data_semantics,
            limits,
        )?);
    }
    callable_analyses.sort_unstable_by(|left, right| left.callable.cmp(&right.callable));

    let mut trait_owners = snapshot.trait_surfaces.iter().filter(|(id, _)| scope.owns_declaration(id)).collect::<Vec<_>>();
    trait_owners.sort_unstable_by(|(left, _), (right, _)| {
        to_stable_declaration_with_context(left, projection.identity_context()).cmp(&to_stable_declaration_with_context(right, projection.identity_context()))
    });
    let mut portable_explanations = BTreeMap::new();
    for (callable, analysis) in snapshot.callable_analyses.iter().filter(|(id, _)| scope.owns_callable(id)) {
        portable_explanations.insert(callable.clone(), assign_local_ordinals(analysis.explanations.iter().map(|(id, _)| *id))?);
    }
    let mut portable_causes = BTreeMap::new();
    for (_, surface) in &trait_owners {
        for diagnostic in &surface.diagnostics {
            let Some(cause) = diagnostic.root_cause else {
                continue;
            };
            if !portable_causes.contains_key(&cause) {
                let ordinal = u32::try_from(portable_causes.len()).map_err(|_| referential("trait diagnostic cause ordinal overflow"))?;
                portable_causes.insert(cause, ordinal);
            }
        }
    }

    let mut trait_surfaces = Vec::new();
    for (decl_id, surface) in trait_owners {
        let declaration = to_stable_declaration_with_context(decl_id, projection.identity_context());
        let header = snapshot
            .trait_headers
            .get(decl_id)
            .ok_or_else(|| referential("trait surface has no canonical trait-header owner"))?;
        if &header.declaration != decl_id || header.generic_signature != surface.generic_signature {
            return Err(referential("trait surface generic signature disagrees with its header owner"));
        }
        let generic_signature = header
            .generic_signature
            .as_ref()
            .map(|signature| export_generic_signature(signature, types))
            .transpose()?;
        let mut members = surface
            .iter()
            .map(|(requirement, member)| -> Result<_, ArtifactError> {
                let declared = member.origin.is_declared();
                if &member.requirement != requirement
                    || (&requirement.owner == decl_id) != declared
                    || member.signature.callable != member.callable
                    || member.signature.owner != requirement.owner
                    || member.signature.selector != requirement.selector
                    || member.signature.side != requirement.side
                    || member.default_present != member.default_source.is_some()
                {
                    return Err(referential("trait surface member disagrees with its complete callable owner"));
                }
                // A declared member publishes its canonical callable row. An
                // inherited member publishes its contract specialized to this
                // trait's parameters, which is not any callable's own row.
                let signature = if declared {
                    snapshot.callable_signatures.get(&member.callable).unwrap_or(&member.signature)
                } else {
                    &member.signature
                };
                let origin = match member.origin.inherited() {
                    None => TraitRequirementOriginV1::Declared,
                    Some(origin) => TraitRequirementOriginV1::Inherited {
                        application: export_trait_ref_identity(&origin.application, types)?,
                        additional: origin
                            .additional
                            .iter()
                            .map(|contract| -> Result<_, ArtifactError> {
                                Ok(InheritedRequirementContractV1 {
                                    application: export_trait_ref_identity(&contract.application, types)?,
                                    signature: export_callable_signature(&contract.signature, types)?,
                                })
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                    },
                };
                Ok(TraitSurfaceMemberV1 {
                    requirement: CallableRequirementIdentityV1 {
                        owner: to_stable_declaration_with_context(&requirement.owner, projection.identity_context()),
                        selector: requirement.selector.to_string().into_boxed_str(),
                        side: match requirement.side {
                            crate::identity::DispatchSide::Instance => 0,
                            crate::identity::DispatchSide::Class => 1,
                        },
                    },
                    callable: to_stable_callable_with_context(&member.callable, projection.identity_context()),
                    signature: export_callable_signature(signature, types)?,
                    visibility: export_visibility(member.visibility),
                    source: export_source_span(&member.source, projection.identity_context())?,
                    source_member_index: u32::try_from(member.source_member_index)
                        .map_err(|_| referential("trait member source ordinal exceeds portable range"))?,
                    default_present: member.default_present,
                    default_source: member
                        .default_source
                        .as_ref()
                        .map(|source| export_source_span(source, projection.identity_context()))
                        .transpose()?,
                    origin,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        // Portable rows are ordered by stable identity, which need not agree
        // with in-memory declaration order once members have several owners.
        members.sort_by(|left, right| {
            (&left.requirement.owner, &left.requirement.selector, left.requirement.side).cmp(&(
                &right.requirement.owner,
                &right.requirement.selector,
                right.requirement.side,
            ))
        });
        let reaches =
            |owner: &crate::identity::DeclarationId| owner == decl_id || surface.transitive_supertraits.iter().any(|parent| &parent.declaration == owner);
        let mut associated_types = surface
            .associated_types
            .iter()
            .map(|(requirement, associated)| -> Result<_, ArtifactError> {
                if &associated.requirement != requirement || !reaches(&requirement.owner) {
                    return Err(referential("trait associated-type owner disagrees with its surface key"));
                }
                let domain = match associated.domain {
                    crate::types::type_member::TypeMemberDomain::Kind(kind) => TypeMemberDomainV1::Kind { kind: types.kind(kind)? },
                    crate::types::type_member::TypeMemberDomain::ValueType(ty) => TypeMemberDomainV1::ValueType { ty: types.ty(ty)? },
                };
                Ok(TraitAssociatedTypeRequirementV1 {
                    requirement: CallableAssociatedTypeRequirementIdentityV1 {
                        owner: to_stable_declaration_with_context(&requirement.owner, projection.identity_context()),
                        index: requirement.index,
                    },
                    name: associated.name.clone(),
                    domain,
                    source: export_source_span(&associated.source, projection.identity_context())?,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        associated_types.sort_by(|left, right| (&left.requirement.owner, left.requirement.index).cmp(&(&right.requirement.owner, right.requirement.index)));
        let direct_supertraits = surface
            .direct_supertraits
            .iter()
            .map(|edge| export_trait_ref_identity(edge, types))
            .collect::<Result<Vec<_>, _>>()?;
        let transitive_supertraits = surface
            .transitive_supertraits
            .iter()
            .map(|application| export_trait_ref_identity(application, types))
            .collect::<Result<Vec<_>, _>>()?;
        let diagnostics = surface
            .diagnostics
            .iter()
            .map(|diagnostic| export_semantic_diagnostic(diagnostic, None, Some(&portable_explanations), Some(&portable_causes), types))
            .collect::<Result<Vec<_>, _>>()?;
        trait_surfaces.push(TraitSurfaceRecordV1 {
            declaration,
            generic_signature,
            header_source: export_source_span(&header.source, projection.identity_context())?,
            direct_supertraits,
            transitive_supertraits,
            members,
            associated_types,
            diagnostics,
        });
    }
    trait_surfaces.sort_unstable_by(|left, right| left.declaration.cmp(&right.declaration));

    let mut dispatch_surfaces = Vec::new();
    for (decl_id, surface) in snapshot.surfaces.iter().filter(|(id, _)| scope.owns_declaration(id)) {
        let declaration = to_stable_declaration_with_context(decl_id, projection.identity_context());
        let dispatch_callables =
            |side: crate::identity::DispatchSide, member_surface: &crate::surface::MemberSurface| -> Result<Vec<wire::DispatchCallableFactV1>, ArtifactError> {
                let mut callables = Vec::with_capacity(member_surface.callables.len());
                for (callable, knowledge) in &member_surface.callables {
                    if callable.owner != crate::identity::CallableOwnerId::Declaration(decl_id.clone()) || callable.side != side {
                        return Err(referential("declaration dispatch callable owner or side disagrees with its surface"));
                    }
                    let semantic = snapshot.callable_signatures.get(callable).ok_or_else(|| {
                        let candidates = snapshot
                            .callable_signatures
                            .iter_module(&decl_id.module)
                            .filter(|(candidate, _)| {
                                candidate.owner == crate::identity::CallableOwnerId::Declaration(decl_id.clone())
                                    && candidate.selector.kind == callable.selector.kind
                                    && candidate.selector.base == callable.selector.base
                            })
                            .map(|(candidate, _)| candidate.clone())
                            .collect::<Vec<_>>();
                        referential(format!(
                            "declaration dispatch callable has no canonical semantic signature: {callable:?}; same-owner selector candidates={candidates:?}"
                        ))
                    })?;
                    let projected = crate::checker::declaration_signature::project_semantic_signature(semantic);
                    let retained = member_surface
                        .callable_signatures
                        .get(&callable.selector)
                        .ok_or_else(|| referential("declaration dispatch callable has no final projected signature"))?;
                    // A typed route head is retained for the whole selector: its
                    // arms are validated through their own canonical semantic
                    // signatures, not through the head projection.
                    let primary_arm = retained.route.is_none();
                    if retained.selector != callable.selector || (primary_arm && &retained.return_type != knowledge) {
                        return Err(referential("declaration dispatch callable knowledge disagrees with its final projection"));
                    }
                    let mut projected_with_final_return = projected;
                    projected_with_final_return.return_type = retained.return_type.clone();
                    if primary_arm && projected_with_final_return != *retained {
                        return Err(referential("declaration dispatch signature differs from its canonical semantic projection"));
                    }
                    let visibility = member_surface
                        .callable_visibility
                        .get(&callable.selector)
                        .copied()
                        .ok_or_else(|| referential("declaration dispatch callable has no retained visibility"))?;
                    callables.push(wire::DispatchCallableFactV1 {
                        callable: to_stable_callable_with_context(callable, projection.identity_context()),
                        knowledge: export_type_knowledge(knowledge, types)?,
                        visibility: export_visibility(visibility),
                    });
                }
                callables.sort_unstable_by(|left, right| left.callable.cmp(&right.callable));
                Ok(callables)
            };
        let instance_callables = dispatch_callables(crate::identity::DispatchSide::Instance, &surface.instance)?;
        let class_callables = dispatch_callables(crate::identity::DispatchSide::Class, &surface.class)?;
        let mut fields = Vec::new();
        for (field_side, member_surface) in [
            (crate::identity::DispatchSide::Instance, &surface.instance),
            (crate::identity::DispatchSide::Class, &surface.class),
        ] {
            for (name, knowledge) in &member_surface.fields {
                let field_id = member_surface
                    .fields_by_name
                    .get(name)
                    .ok_or_else(|| referential("declaration field has no stable field identity"))?;
                if field_id.owner != *decl_id || field_id.side != field_side || field_id.name.as_ref() != name {
                    return Err(referential("declaration field identity disagrees with its dispatch surface"));
                }
                let field_signature = snapshot.field_signatures.get(field_id);
                if field_signature.is_some_and(|signature| {
                    signature.field != *field_id || signature.owner != *decl_id || signature.side != field_side || signature.name.as_ref() != name
                }) {
                    return Err(referential("declaration field signature disagrees with its stable field identity"));
                }
                let visibility = member_surface
                    .field_visibility
                    .get(name)
                    .copied()
                    .ok_or_else(|| referential("declaration field has no retained visibility"))?;
                let (declared_type, mutable, source) = match field_signature {
                    Some(signature) => {
                        if signature.source.as_ref().is_some_and(|source| source.module != decl_id.module) {
                            return Err(referential("declaration field source belongs to a different module"));
                        }
                        let source = signature
                            .source
                            .as_ref()
                            .map(|source| {
                                Ok::<_, ArtifactError>(telos_compiler_artifact::module_world::SpanV1 {
                                    start: u64::try_from(source.range.start).map_err(|_| referential("field source start exceeds portable range"))?,
                                    end: u64::try_from(source.range.end).map_err(|_| referential("field source end exceeds portable range"))?,
                                })
                            })
                            .transpose()?;
                        (
                            Some(export_declared_type_fact(&signature.declared_type, types)?),
                            Some(signature.mutable),
                            source,
                        )
                    }
                    None => (None, None, None),
                };
                fields.push(FieldSignatureV1 {
                    owner: to_stable_declaration_with_context(decl_id, projection.identity_context()),
                    name: name.clone().into_boxed_str(),
                    declared_type,
                    knowledge: export_type_knowledge(knowledge, types)?,
                    mutable,
                    side: match field_side {
                        crate::identity::DispatchSide::Instance => 0,
                        crate::identity::DispatchSide::Class => 1,
                    },
                    visibility: export_visibility(visibility),
                    source,
                });
            }
        }
        for (field_id, field_signature) in snapshot.field_signatures.iter_owner(decl_id) {
            let member_surface = surface.surface(field_signature.side);
            if field_signature.owner != *decl_id || field_signature.field != *field_id || !member_surface.fields.contains_key(field_signature.name.as_ref()) {
                return Err(referential("declaration field signature has no final dispatch surface field"));
            }
        }
        fields.sort_unstable_by(|left, right| (left.side, &left.name).cmp(&(right.side, &right.name)));
        let mut stored_properties = Vec::new();
        for (property_side, member_surface) in [
            (crate::identity::DispatchSide::Instance, &surface.instance),
            (crate::identity::DispatchSide::Class, &surface.class),
        ] {
            for (property_name, product) in &member_surface.stored_properties {
                if product.owner != *decl_id || product.side != property_side || product.property_name.as_ref() != property_name {
                    return Err(referential("stored-property identity disagrees with its declaration dispatch surface"));
                }
                stored_properties.push(StoredPropertyFactV1 {
                    property_name: property_name.clone().into_boxed_str(),
                    side: match property_side {
                        crate::identity::DispatchSide::Instance => 0,
                        crate::identity::DispatchSide::Class => 1,
                    },
                    backing_field: to_stable_field_with_context(&product.backing_field, projection.identity_context()),
                    getter: to_stable_callable_with_context(&product.getter, projection.identity_context()),
                    setter: product
                        .setter
                        .as_ref()
                        .map(|setter| to_stable_callable_with_context(setter, projection.identity_context())),
                    backing_origin: match product.backing_origin {
                        crate::signature::StoredPropertyBackingOrigin::Implicit => StoredPropertyBackingOriginV1::Implicit,
                        crate::signature::StoredPropertyBackingOrigin::Existing => StoredPropertyBackingOriginV1::Existing,
                        crate::signature::StoredPropertyBackingOrigin::Fused => StoredPropertyBackingOriginV1::Fused,
                    },
                });
            }
        }
        stored_properties.sort_unstable_by(|left, right| (left.side, &left.property_name).cmp(&(right.side, &right.property_name)));
        dispatch_surfaces.push(DeclarationSurfaceRecordV1 {
            declaration,
            instance_callables,
            class_callables,
            fields,
            stored_properties,
        });
    }

    let mut conditional_inherent_sets = Vec::new();
    for (target, set) in snapshot.dispatch.conditional_members().iter() {
        let portable_target = match target {
            crate::impls::InherentImplTarget::Declaration(declaration) => wire::InherentImplTargetV1::Declaration {
                declaration: to_stable_declaration_with_context(declaration, projection.identity_context()),
            },
            crate::impls::InherentImplTarget::ExactEnumCase(variant) => wire::InherentImplTargetV1::ExactEnumCase {
                variant: to_stable_variant_with_context(variant, projection.identity_context()),
            },
        };
        if set.target.as_ref() != Some(target) {
            return Err(referential("conditional inherent member set target disagrees with its resolver owner"));
        }
        // Rebuild the target bucket from owned contributions only: ownership follows
        // the contributing impl, never the (possibly dependency-owned) target.
        let owned_members = set.members.iter().filter(|member| scope.owns_impl(&member.impl_id)).collect::<Vec<_>>();
        if owned_members.is_empty() {
            continue;
        }
        let mut domains = BTreeMap::new();
        for member in owned_members.iter().copied() {
            if let Some(existing) = domains.insert(member.impl_id.clone(), member.domain.clone())
                && existing.as_ref() != member.domain.as_ref()
            {
                return Err(referential("conditional inherent members disagree about their shared impl domain"));
            }
        }
        let domains = domains
            .into_iter()
            .map(|(impl_id, domain)| -> Result<_, ArtifactError> {
                if domain.impl_id != impl_id || &domain.target != target {
                    return Err(referential("conditional inherent domain identity disagrees with its set"));
                }
                Ok(wire::InherentImplDomainV1 {
                    impl_id: to_stable_impl_with_context(&impl_id, projection.identity_context()),
                    target: portable_target.clone(),
                    head_type: types.ty(domain.head_type)?,
                    generic_signature: domain
                        .generic_signature
                        .as_ref()
                        .map(|signature| export_generic_signature(signature, types))
                        .transpose()?,
                    constraints: domain
                        .constraints
                        .iter()
                        .map(|constraint| export_constraint(constraint, types))
                        .collect::<Result<Vec<_>, _>>()?,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        let members = owned_members
            .iter()
            .copied()
            .enumerate()
            .map(|(member_order, member)| -> Result<_, ArtifactError> {
                let member_order = u32::try_from(member_order).map_err(|_| referential("conditional inherent member order exceeds portable range"))?;
                Ok(wire::ConditionalInherentMemberV1 {
                    impl_id: to_stable_impl_with_context(&member.impl_id, projection.identity_context()),
                    member_order,
                    is_conditionally_applicable: member.is_conditionally_applicable,
                    callable: to_stable_callable_with_context(&member.callable, projection.identity_context()),
                    signature: export_callable_signature(&member.signature_template.to_initial_effective_signature(), types)?,
                    visibility: export_visibility(member.visibility),
                    source_member_index: u32::try_from(member.source_member)
                        .map_err(|_| referential("conditional inherent source ordinal exceeds portable range"))?,
                    is_requirement: member.is_requirement,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        conditional_inherent_sets.push(wire::ConditionalInherentSetV1 {
            target: portable_target,
            domains,
            members,
        });
    }
    conditional_inherent_sets.sort_unstable_by(|left, right| match (&left.target, &right.target) {
        (wire::InherentImplTargetV1::Declaration { declaration: left }, wire::InherentImplTargetV1::Declaration { declaration: right }) => left.cmp(right),
        (wire::InherentImplTargetV1::ExactEnumCase { variant: left }, wire::InherentImplTargetV1::ExactEnumCase { variant: right }) => left.cmp(right),
        (wire::InherentImplTargetV1::Declaration { .. }, wire::InherentImplTargetV1::ExactEnumCase { .. }) => std::cmp::Ordering::Less,
        (wire::InherentImplTargetV1::ExactEnumCase { .. }, wire::InherentImplTargetV1::Declaration { .. }) => std::cmp::Ordering::Greater,
    });

    let mut conformance_heads = Vec::new();
    for (head_id, contribution) in snapshot.conformance_index.iter().filter(|(id, _)| scope.owns_impl(&id.source_impl)) {
        if contribution.head_id != *head_id || contribution.impl_id != head_id.source_impl {
            return Err(referential("conformance contribution identity disagrees with its table key"));
        }
        let stable_head = super::identity::to_stable_conformance_head_with_context(head_id, projection.identity_context());
        let source_module = to_stable_module_with_context(&contribution.source_module, projection.identity_context());
        let target = match &contribution.target {
            crate::impls::ConformanceTarget::Declaration(decl) => ConformanceTargetV1::Declaration {
                declaration: to_stable_declaration_with_context(decl, projection.identity_context()),
            },
            crate::impls::ConformanceTarget::ExactEnumCase(variant) => ConformanceTargetV1::ExactEnumCase {
                variant: to_stable_variant_with_context(variant, projection.identity_context()),
            },
        };
        let target_type = types.ty(contribution.target_head)?;
        let trait_decl = to_stable_declaration_with_context(&contribution.trait_ref.declaration, projection.identity_context());
        let mut args = Vec::with_capacity(contribution.trait_ref.arguments.len());
        for a in &contribution.trait_ref.arguments {
            args.push(types.ty(*a)?);
        }
        let generic_signature = if let Some(g) = &contribution.generic_signature {
            Some(export_generic_signature(g, types)?)
        } else {
            None
        };
        conformance_heads.push(ConformanceHeadRecordV1 {
            head_id: stable_head,
            source_module,
            target,
            target_type,
            trait_ref: TraitRefV1 {
                declaration: trait_decl,
                arguments: args,
            },
            generic_signature,
            authorized: contribution.authorized,
            eligible: contribution.eligible,
        });
    }

    let mut constructor_initializations = Vec::new();
    for (_, product) in snapshot
        .constructor_initializations
        .iter()
        .filter(|(_, product)| scope.owns_callable(&product.factory))
    {
        let factory = to_stable_callable_with_context(&product.factory, projection.identity_context());
        let initializer = to_stable_callable_with_context(&product.initializer, projection.identity_context());
        let origin = match product.origin {
            crate::signature::ConstructorOrigin::SourceInitializer => 0,
            crate::signature::ConstructorOrigin::DerivedFields => 1,
            crate::signature::ConstructorOrigin::DataPrimary => 2,
            crate::signature::ConstructorOrigin::PrimaryHeader => 4,
        };
        let field_input_fingerprint = telos_type_meta::fingerprint::Fingerprint128(*product.field_input_fingerprint.fingerprint().as_bytes());
        let default_fields = product.default_fields.iter().map(|f| f.name.clone()).collect();
        let parameter_fields = product
            .parameter_fields
            .iter()
            .map(|pf| ConstructorParamFieldV1 {
                parameter_index: pf.parameter.index,
                field_name: pf.field.name.clone(),
                field_side: match pf.field.side {
                    crate::identity::DispatchSide::Instance => 0,
                    crate::identity::DispatchSide::Class => 1,
                },
            })
            .collect();
        constructor_initializations.push(ConstructorInitializationRecordV2 {
            factory,
            initializer,
            origin,
            field_input_fingerprint,
            default_fields,
            parameter_fields,
            defaulted_parameters: product.defaulted_parameters.to_vec(),
        });
    }

    let ExportedAssociatedAuthority {
        type_member_declarations,
        associated_static_domains,
        associated_surfaces,
    } = export_associated_authority_scoped(
        &snapshot.type_member_declarations,
        &snapshot.associated_static_domains,
        &snapshot.associated_surfaces,
        scope,
        types,
    )?;
    let enum_requirements = export_enum_requirements_scoped(&snapshot.enum_requirements, &snapshot.enum_semantics, scope, types)?;

    let mut static_case_catalogs = Vec::with_capacity(snapshot.static_case_catalogs.len());
    for (domain, catalog) in snapshot.static_case_catalogs.iter().filter(|(id, _)| scope.owns_static_domain(id)) {
        if domain != &catalog.domain {
            return Err(referential("static-case catalog table key disagrees with its owner"));
        }
        let mut cases = Vec::with_capacity(catalog.cases.len());
        for case in catalog.cases.iter() {
            if case.id.domain != *domain {
                return Err(referential("static-case identity belongs to another catalog domain"));
            }
            let shape = match &case.shape {
                crate::static_case::StaticCaseShape::Singleton => wire::StaticCaseShapeV1::Singleton,
                crate::static_case::StaticCaseShape::Constructor { slots } => wire::StaticCaseShapeV1::Constructor {
                    slots: slots.iter().map(export_selector_slot).collect(),
                },
            };
            cases.push(wire::StaticCaseHeaderV1 {
                selector: export_exact_selector(&case.id.selector),
                shape,
                source: export_source_range(case.source_range)?,
            });
        }
        static_case_catalogs.push(wire::StaticDomainCaseCatalogRecordV1 {
            domain: export_static_case_domain(domain, projection.identity_context()),
            cases,
        });
    }
    let mut static_case_signatures = Vec::with_capacity(snapshot.static_case_signatures.len());
    for (case_id, signature) in snapshot.static_case_signatures.iter().filter(|(id, _)| scope.owns_static_case(id)) {
        if case_id != &signature.id {
            return Err(referential("static-case signature table key disagrees with its owner"));
        }
        static_case_signatures.push(wire::StaticCaseSignatureRecordV1 {
            domain: export_static_case_domain(&case_id.domain, projection.identity_context()),
            selector: export_exact_selector(&case_id.selector),
            parameter_kinds: signature.parameter_kinds.iter().map(|&kind| types.kind(kind)).collect::<Result<Vec<_>, _>>()?,
            source: export_source_range(signature.source_range)?,
        });
    }

    let world = SemanticWorldV3 {
        type_graph,
        structural_contracts,
        enum_requirements,
        static_values,
        static_definitions,
        static_constants,
        module_static_bindings,
        witness_plans,
        derived_conformance_rules,
        callable_signatures,
        callable_definitions,
        callable_analyses,
        trait_surfaces,
        dispatch_surfaces,
        conditional_inherent_sets,
        conformance_heads,
        constructor_initializations,
        type_member_declarations,
        associated_static_domains,
        static_case_catalogs,
        static_case_signatures,
        associated_surfaces,
    };
    world.validate(limits)?;
    Ok(world)
}

/// Exports the current-main semantic authority required by schema V4.
///
/// This adapter preserves the existing P7 semantic family exporter, then adds
/// the current declaration, alias, module-execution, and callable-phase facts
/// from their native owners. It never fills new wire fields with defaults.
pub fn export_semantic_world_v4(
    snapshot: &SemanticSnapshot,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    module_world: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    limits: &ValidationLimits,
) -> Result<telos_compiler_artifact::semantic::world::SemanticWorldV4, ArtifactError> {
    export_semantic_world_v4_with_runtime_requirements(snapshot, types, statics, module_world, &snapshot.generated_runtime_requirements, limits)
}

/// Exports current-main semantic authority with the exact executable runtime
/// requirements used to finalize the module graph.
///
/// Compiler-derived requirements belong in the persisted execution authority
/// whenever the corresponding finalized graph uses them to omit eager edges.
/// Passing the finalizer's canonical requirement slice keeps artifact
/// validation on the same authority as source compilation.
pub fn export_semantic_world_v4_with_runtime_requirements(
    snapshot: &SemanticSnapshot,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    module_world: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    runtime_requirements: &[telos_modules::RuntimeDependencyRequirement],
    limits: &ValidationLimits,
) -> Result<telos_compiler_artifact::semantic::world::SemanticWorldV4, ArtifactError> {
    let scope = super::projection::ArtifactProjectionScope::whole_image();
    export_semantic_world_v4_scoped(
        super::projection::ArtifactSemanticProjection::new(snapshot, &scope, *types.identity_context()),
        types,
        statics,
        module_world,
        runtime_requirements,
        limits,
    )
}

/// Exports the scope's canonical class-instantiation rows in declaration order.
///
/// Requirements are stable callable references in canonical order; no compiler
/// symbol, class id or selector-only set is persisted.
pub(crate) fn export_class_instantiations(
    snapshot: &SemanticSnapshot,
    scope: &super::projection::ArtifactProjectionScope,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::ClassInstantiationRowsV1, ArtifactError> {
    use telos_compiler_artifact::semantic::world as wire;

    let mut rows = Vec::new();
    for (declaration, product) in snapshot.class_instantiation.iter().filter(|(id, _)| scope.owns_declaration(id)) {
        let mut requirements: Vec<_> = product
            .unresolved
            .iter()
            .map(|requirement| to_stable_callable_with_context(&requirement.callable, identity))
            .collect();
        requirements.sort();
        requirements.dedup();
        rows.push(wire::ClassInstantiationRecordV1 {
            declaration: to_stable_declaration_with_context(declaration, identity),
            declared_abstract: product.declared_abstract,
            requirements,
        });
    }
    rows.sort_by(|left, right| left.declaration.cmp(&right.declaration));
    Ok(wire::ClassInstantiationRowsV1::Available(rows))
}

/// Exports schema-V4 semantic authority for exactly the rows the projection's scope owns.
///
/// `module_world` must be the artifact's own (scope-projected) module world, and
/// `types`/`statics` must have been rooted through the same scope.
pub fn export_semantic_world_v4_scoped(
    projection: super::projection::ArtifactSemanticProjection<'_>,
    types: &TypeExportContext<'_>,
    statics: &StaticExportContext,
    module_world: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    runtime_requirements: &[telos_modules::RuntimeDependencyRequirement],
    limits: &ValidationLimits,
) -> Result<telos_compiler_artifact::semantic::world::SemanticWorldV4, ArtifactError> {
    use telos_compiler_artifact::semantic::world as wire;

    let snapshot = projection.snapshot();
    let scope = projection.scope();
    let base = export_semantic_world_base(projection, types, statics, limits)?;
    let structural_contracts = export_structural_primary_contracts_v2(snapshot, scope, types, base.structural_contracts, limits)?;
    let module_execution_authority = export_module_execution_authority(snapshot, scope, module_world, runtime_requirements, projection.identity_context())?;
    let static_callable_bodies = export_static_callable_body_records(snapshot, scope, types, statics, limits)?;
    let class_instantiations = export_class_instantiations(snapshot, scope, projection.identity_context())?;
    let mut scoped_deprecations = super::deprecation::portable_deprecation_table(&snapshot.deprecations);
    scoped_deprecations.declarations.retain(|id, _| scope.owns_declaration(id));
    scoped_deprecations.callables.retain(|id, _| scope.owns_callable(id));
    scoped_deprecations.fields.retain(|id, _| scope.owns_field(id));
    scoped_deprecations.data_components.retain(|id, _| scope.owns_declaration(&id.owner));
    let deprecations = if scoped_deprecations.is_empty() {
        wire::DeprecationTableWireV1::default()
    } else {
        wire::DeprecationTableWireV1(super::deprecation::encode_deprecation_table(&scoped_deprecations))
    };

    let mut native_analyses = BTreeMap::new();
    for (callable, analysis) in snapshot.callable_analyses.iter().filter(|(id, _)| scope.owns_callable(id)) {
        let stable = to_stable_callable_with_context(callable, projection.identity_context());
        if native_analyses.insert(stable, (callable, analysis)).is_some() {
            return Err(referential("callable analyses have duplicate stable owners"));
        }
    }

    let module_products = module_execution_authority
        .import_phase_products
        .iter()
        .map(|product| {
            let rows = product
                .bindings
                .iter()
                .map(|binding| (binding.binding, binding.summary.clone()))
                .collect::<BTreeMap<_, _>>();
            (product.module.clone(), (product, rows))
        })
        .collect::<BTreeMap<_, _>>();

    let mut callable_analyses = Vec::with_capacity(base.callable_analyses.len());
    for record in base.callable_analyses {
        let Some((callable, analysis)) = native_analyses.get(&record.callable).copied() else {
            return Err(referential("callable phase evidence has no native analysis owner"));
        };
        let mut observed_import_phases = Vec::with_capacity(analysis.observed_import_phases.len());
        let stable_module = to_stable_module_with_context(callable.module(), projection.identity_context());
        let module_product = module_products.get(&stable_module);
        for (binding, phase) in analysis.observed_import_phases.iter() {
            if &binding.site.importer != callable.module() {
                return Err(referential("callable observed import phase belongs to a different module"));
            }
            let ordinal = if let Some((wire_product, _)) = module_product
                && !wire_product.site_binding_counts.is_empty()
            {
                wire_product
                    .expanded_binding_ordinal(binding.site.local.0, binding.local.0)?
                    .ok_or_else(|| referential("callable observed import phase references an absent source binding"))?
            } else {
                module_world
                    .source_import_binding_ordinal(&stable_module, binding.site.local.0, binding.local.0)?
                    .ok_or_else(|| referential("callable observed import phase references an absent source binding"))?
            };
            let summary = module_product
                .and_then(|(_, bindings)| bindings.get(&ordinal))
                .ok_or_else(|| referential("callable observed import phase has no module phase summary"))?;
            let callable_phase = export_dependency_phase(*phase);
            if !module_phase_covers_callable_observation(summary, &callable_phase) {
                return Err(referential(format!(
                    "callable observed import phase disagrees with its module summary: callable={:?}, source_binding={binding:?}, ordinal={ordinal}, callable_phase={:?}, module_summary={summary:?}",
                    callable, phase,
                )));
            }
            observed_import_phases.push(wire::CallableObservedImportPhaseV1 {
                binding: ordinal,
                phase: callable_phase,
            });
        }
        observed_import_phases.sort_unstable_by_key(|phase| phase.binding);
        let ordinals = CallableAnalysisOrdinalMap::new(callable, analysis, projection.identity_context())?;
        let case_trait_dispatches = export_callable_case_trait_dispatches(callable, analysis, &ordinals, types)?;
        let mut portable = wire::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(record, observed_import_phases);
        portable.case_trait_dispatches.rows_mut().extend(case_trait_dispatches);
        portable.checked_case_operators.rows = export_callable_case_operators(analysis, &ordinals)?;
        let (checked_case_calls, checked_case_result_bindings) = export_callable_checked_case_calls(analysis, &ordinals, types)?;
        portable.checked_case_calls.0 = checked_case_calls;
        portable.checked_case_result_bindings.0 = checked_case_result_bindings;
        for (expression, row) in analysis.static_applications.iter() {
            use crate::static_definition::CheckedStaticApplicationArgument as A;
            let expression_ordinal = |id| {
                ordinals
                    .expressions
                    .get(id)
                    .copied()
                    .ok_or_else(|| referential("checked callable application references absent expression"))
            };
            let arguments = row
                .arguments
                .iter()
                .map(|argument| {
                    Ok(match argument {
                        A::Value { parameter_index, expression } => wire::CallableStaticApplicationArgumentV1::Value {
                            parameter_index: *parameter_index,
                            expression: expression_ordinal(expression)?,
                        },
                        A::Kinded { parameter_index, term } => wire::CallableStaticApplicationArgumentV1::Kinded {
                            parameter_index: *parameter_index,
                            term: types.ty(*term)?,
                        },
                        A::KindedExpression { parameter_index, expression } => wire::CallableStaticApplicationArgumentV1::KindedExpression {
                            parameter_index: *parameter_index,
                            expression: expression_ordinal(expression)?,
                        },
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            portable.static_applications.0.push(wire::CallableStaticApplicationV1 {
                expression: expression_ordinal(expression)?,
                source: export_source_range(row.source_range)?,
                target: to_stable_declaration_with_context(&row.target, types.identity_context()),
                signature: crate::artifact::operational::export_static_definition_signature(&row.signature, types)?,
                arguments,
            });
        }
        portable.static_applications.0.sort_unstable_by_key(|row| row.expression);

        let expression_ordinal = |id: &crate::identity::ExpressionId| {
            ordinals
                .expressions
                .get(id)
                .copied()
                .ok_or_else(|| referential("Tuple construction authority references absent expression"))
        };
        for (expression, construction) in analysis.tuple_constructions.iter() {
            use crate::checker::analysis::{TupleConstructionContribution as C, TupleConstructionLabelEvidence as L, TupleExpansionAdmission as A};
            use telos_compiler_artifact::semantic::world::{
                CallableTupleConstructionContributionV1 as WC, CallableTupleConstructionLabelV1 as WL, CallableTupleExpansionAdmissionV1 as WA,
                CallableTupleExpansionModeV1 as WM,
            };

            let mut contributions = Vec::with_capacity(construction.contributions.len());
            for contribution in construction.contributions.iter() {
                contributions.push(match contribution {
                    C::Positional {
                        source_range,
                        value_expression,
                        value_type,
                    } => WC::Positional {
                        source: export_source_range(*source_range)?,
                        value_expression: expression_ordinal(value_expression)?,
                        value_type: value_type.map(|value_type| types.ty(value_type)).transpose()?,
                    },
                    C::Labeled {
                        source_range,
                        label,
                        value_expression,
                        value_type,
                    } => {
                        let label = match label {
                            L::Exact { symbol, key_expression } => WL::Exact {
                                symbol: symbol.to_string(),
                                key_expression: key_expression.as_ref().map(expression_ordinal).transpose()?,
                            },
                            L::Runtime { key_expression } => WL::Runtime {
                                key_expression: expression_ordinal(key_expression)?,
                            },
                        };
                        WC::Labeled {
                            source: export_source_range(*source_range)?,
                            label,
                            value_expression: expression_ordinal(value_expression)?,
                            value_type: value_type.map(|value_type| types.ty(value_type)).transpose()?,
                        }
                    }
                    C::Expand {
                        source_range,
                        mode,
                        value_expression,
                        source_type,
                        admission,
                    } => {
                        let mode = match mode {
                            telos_ast::ast::ExpansionMode::Positional => WM::Positional,
                            telos_ast::ast::ExpansionMode::Labeled => WM::Labeled,
                            telos_ast::ast::ExpansionMode::Complete => WM::Complete,
                        };
                        let admission = match admission {
                            A::Tuple => WA::Tuple,
                            A::LegacyPack => WA::LegacyPack,
                            A::Record => WA::Record,
                            A::Map => WA::Map,
                            A::Iteration { item_type } => WA::Iteration {
                                item_type: types.ty(*item_type)?,
                            },
                        };
                        WC::Expand {
                            source: export_source_range(*source_range)?,
                            mode,
                            value_expression: expression_ordinal(value_expression)?,
                            source_type: types.ty(*source_type)?,
                            admission,
                        }
                    }
                });
            }
            portable
                .tuple_constructions
                .0
                .push(telos_compiler_artifact::semantic::world::CallableTupleConstructionV1 {
                    expression: expression_ordinal(expression)?,
                    source: export_source_range(construction.source_range)?,
                    result_type: construction.result_type.map(|result_type| types.ty(result_type)).transpose()?,
                    contributions,
                });
        }
        portable.tuple_constructions.0.sort_unstable_by_key(|row| row.expression);
        for (id, expression) in &analysis.expressions {
            let Some(shape) = &expression.actual_scalar_arguments else { continue };
            if !expression.status.is_ready()
                || expression.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                || expression.callable.as_ref() != Some(&shape.target)
                || !shape.matches_producers(*id, expression.range, &analysis.expressions)
            {
                return Err(referential("detached actual scalar argument evidence"));
            }
            let contributions = shape
                .contributions
                .iter()
                .map(|slot| {
                    Ok(wire::CallableActualScalarArgumentV1 {
                        producer: expression_ordinal(&slot.producer)?,
                        label: slot.label.clone(),
                        ty: slot.ty.map(|ty| types.ty(ty)).transpose()?,
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            portable.actual_scalar_arguments.0.push(wire::CallableActualScalarArgumentsV1 {
                expression: expression_ordinal(id)?,
                target: to_stable_callable_with_context(&shape.target, types.identity_context()),
                contributions,
            });
        }
        portable.actual_scalar_arguments.0.sort_unstable_by_key(|row| row.expression);
        for (id, expression) in &analysis.expressions {
            use crate::caller_contract::CheckedPackContributionKind as K;
            use wire::CallableCheckedPackContributionKindV1 as W;
            let Some(shape) = &expression.checked_pack_arguments else {
                continue;
            };
            if !expression.status.is_ready()
                || expression.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                || expression.callable.as_ref() != Some(&shape.target)
                || !shape.matches_producers(*id, expression.range, &analysis.expressions)
            {
                return Err(referential("detached checked pack obligation"));
            }
            let contributions = shape
                .contributions
                .iter()
                .map(|slot| {
                    let kind = match &slot.kind {
                        K::Positional => W::Positional,
                        K::Labeled(label) => W::Labeled { label: label.clone() },
                        K::ExpandPositionals => W::ExpandPositionals,
                        K::ExpandLabels => W::ExpandLabels,
                        K::ExpandComplete => W::ExpandComplete,
                    };
                    use crate::caller_contract::{CheckedPackLiteral as L, CheckedPackProducerProof as P, CheckedPackProjectionKind as PK};
                    use wire::{CallableCheckedPackLiteralV1 as WL, CallableCheckedPackProducerProofV1 as WP, CallableCheckedPackProjectionKindV1 as WK};
                    let proof = match &slot.proof {
                        Some(P::Literal(literal)) => Some(WP::Literal {
                            literal: match literal {
                                L::Bool(value) => WL::Bool { value: *value },
                                L::Int(decimal) => WL::Int { decimal: decimal.clone() },
                                L::Float(bits) => WL::Float { bits: *bits },
                                L::Char(scalar) => WL::Char { scalar: *scalar },
                                L::String(text) => WL::String { text: text.clone() },
                                L::Symbol(text) => WL::Symbol { text: text.clone() },
                            },
                        }),
                        Some(P::LocalAlias { initializer }) => Some(WP::LocalAlias {
                            initializer: expression_ordinal(initializer)?,
                        }),
                        Some(P::Projection { root, steps }) => Some(WP::Projection {
                            root: expression_ordinal(root)?,
                            steps: steps
                                .iter()
                                .map(|step| {
                                    Ok(wire::CallableCheckedPackProjectionV1 {
                                        expression: expression_ordinal(&step.expression)?,
                                        kind: match step.kind {
                                            PK::Positionals => WK::Positionals,
                                            PK::Labeled => WK::Labeled,
                                            PK::RangeSlice => WK::RangeSlice,
                                        },
                                    })
                                })
                                .collect::<Result<Vec<_>, ArtifactError>>()?,
                        }),
                        None => None,
                    };
                    Ok(wire::CallableCheckedPackContributionV1 {
                        producer: expression_ordinal(&slot.producer)?,
                        kind,
                        proof: wire::CallableCheckedPackProducerEvidenceV1(proof),
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            portable.checked_pack_arguments.0.push(wire::CallableCheckedPackArgumentsV1 {
                expression: expression_ordinal(id)?,
                target: to_stable_callable_with_context(&shape.target, types.identity_context()),
                contributions,
            });
        }
        portable.checked_pack_arguments.0.sort_unstable_by_key(|row| row.expression);
        for (id, expression) in &analysis.expressions {
            use crate::core_surface::tuple_calls::{
                CanonicalTupleCallOperation as Op, TupleAtKeyOrigin as O, TupleAtSourceKey as K, TupleObservedResult, TupleRangeEndpoint,
            };
            use crate::types::tuple_calculus::{Observation, Presence};
            use wire::{
                CallableTupleAtKeyV1 as WK, CallableTupleAtPresenceV1 as WP, CallableTupleAtResultV1 as WR, CallableTupleAtSlotV1 as WS,
                CallableTupleOperationV1 as WO, CallableTupleRangeEndpointV1 as WRE,
            };
            let Some(row) = &expression.tuple_at_source_observation else {
                continue;
            };
            if !row.belongs_to(*id, expression.callable.as_ref()) {
                return Err(referential("Tuple at observation has detached expression authority"));
            }
            let term = || types.ty(row.key_term().ok_or_else(|| referential("Tuple at exact/dependent key has no term"))?);
            let export_range_endpoint = |ep: &TupleRangeEndpoint| -> Result<WRE, ArtifactError> {
                let term = types.ty(ep.term)?;
                match &ep.origin {
                    O::Literal => Ok(WRE::Literal { term }),
                    O::SignedLiteral(callable) => Ok(WRE::SignedLiteral {
                        term,
                        callable: to_stable_callable_with_context(callable, types.identity_context()),
                    }),
                    O::ModuleConstant(id) => Ok(WRE::ModuleConstant {
                        term,
                        symbol: wire::StaticConstantSymbolV1 {
                            module: to_stable_module_with_context(&id.0.module, types.identity_context()),
                            name: id.0.name.clone(),
                        },
                    }),
                    O::StaticTerm(_) => Err(referential("Tuple RangeSlice endpoint has unsupported static term origin")),
                }
            };
            let key = match row.key() {
                K::Exact { origin, .. } => match origin {
                    O::Literal => WK::Literal { term: term()? },
                    O::SignedLiteral(callable) => WK::SignedLiteral {
                        term: term()?,
                        callable: to_stable_callable_with_context(callable, types.identity_context()),
                    },
                    O::StaticTerm(_) => WK::StaticTerm { term: term()? },
                    O::ModuleConstant(id) => WK::ModuleConstant {
                        term: term()?,
                        symbol: wire::StaticConstantSymbolV1 {
                            module: to_stable_module_with_context(&id.0.module, types.identity_context()),
                            name: id.0.name.clone(),
                        },
                    },
                },
                K::ExactSymbol { value, origin } => match origin {
                    O::Literal => WK::SymbolLiteral { value: value.to_string() },
                    O::ModuleConstant(id) => WK::SymbolModuleConstant {
                        value: value.to_string(),
                        symbol: wire::StaticConstantSymbolV1 {
                            module: to_stable_module_with_context(&id.0.module, types.identity_context()),
                            name: id.0.name.clone(),
                        },
                    },
                    O::SignedLiteral(_) | O::StaticTerm(_) => return Err(referential("Tuple Symbol lookup has invalid exact-key origin")),
                },
                K::RangeConstant {
                    id,
                    value,
                    lower_term,
                    upper_term,
                } => WK::RangeModuleConstant {
                    symbol: wire::StaticConstantSymbolV1 {
                        module: to_stable_module_with_context(&id.0.module, types.identity_context()),
                        name: id.0.name.clone(),
                    },
                    lower: value.lower().map(telos_compiler_artifact::semantic::static_value::StaticRangeBoundV1::from),
                    upper: value.upper().map(telos_compiler_artifact::semantic::static_value::StaticRangeBoundV1::from),
                    inclusive: value.upper_inclusive(),
                    lower_term: lower_term.map(|term| types.ty(term)).transpose()?,
                    upper_term: upper_term.map(|term| types.ty(term)).transpose()?,
                },
                K::ExactRange { lower, upper, inclusive } => WK::RangeExact {
                    lower: lower.as_ref().map(export_range_endpoint).transpose()?,
                    upper: upper.as_ref().map(export_range_endpoint).transpose()?,
                    inclusive: *inclusive,
                },
                K::Dependent(_) => WK::Dependent { term: term()? },
                K::Runtime => match row.contract().operation() {
                    Op::SafeSymbolLookup | Op::RaisingSymbolLookup => WK::SymbolRuntime,
                    Op::RangeSlice => WK::RangeRuntime,
                    _ => WK::Runtime,
                },
                K::UnavailableStatic => match row.contract().operation() {
                    Op::SafeSymbolLookup | Op::RaisingSymbolLookup => WK::SymbolUnavailableStatic,
                    Op::RangeSlice => WK::RangeUnavailableStatic,
                    _ => WK::UnavailableStatic,
                },
            };
            let result = if let Some(symbolic) = row.symbolic_result() {
                WR::Symbolic {
                    payload: types.ty(symbolic.payload())?,
                    result: types.ty(symbolic.result())?,
                }
            } else {
                match row.observed_result() {
                    None => WR::Absent,
                    Some(Observation::Uninhabited) => WR::Uninhabited,
                    Some(Observation::Symbolic) => return Err(referential("symbolic Tuple at result missing projection")),
                    Some(Observation::Resolved(TupleObservedResult::Lookup(result))) => WR::Resolved {
                        payload: types.ty(result.payload())?,
                        result: types.ty(result.result())?,
                        presence: match result.presence() {
                            Presence::Guaranteed => WP::Guaranteed,
                            Presence::Conditional => WP::Conditional,
                            Presence::Impossible => WP::Impossible,
                        },
                        slot: result.slot().map(|slot| match slot.lane {
                            crate::types::store::TupleLane::Positional => WS::Positional { index: slot.index },
                            crate::types::store::TupleLane::Labeled => WS::Labeled { index: slot.index },
                        }),
                    },
                    Some(Observation::Resolved(TupleObservedResult::Slice(slice))) => WR::Slice {
                        result: types.ty(slice.result())?,
                    },
                }
            };
            let result = if row.requires_executable_result() {
                match result {
                    WR::Resolved {
                        payload,
                        result,
                        presence,
                        slot,
                    } => WR::RequiredResolved {
                        payload,
                        result,
                        presence,
                        slot,
                    },
                    WR::Symbolic { payload, result } => WR::RequiredSymbolic { payload, result },
                    WR::Slice { result } => WR::RequiredSlice { result },
                    _ => return Err(referential("mandatory Tuple at result lacks recipe roots")),
                }
            } else {
                result
            };
            portable.tuple_at.0.push(wire::CallableTupleAtV1 {
                expression: expression_ordinal(id)?,
                receiver_expression: expression_ordinal(&row.receiver_expression())?,
                key_expression: expression_ordinal(&row.key_expression())?,
                receiver: types.ty(row.receiver())?,
                callable: to_stable_callable_with_context(row.contract().callable(), types.identity_context()),
                declaration_revision: telos_type_meta::fingerprint::Fingerprint128(*row.contract().declaration_revision().fingerprint().as_bytes()),
                option_origin: row.contract().option_origin().map(|id| types.ty(id)).transpose()?,
                key,
                result,
                operation: match row.contract().operation() {
                    Op::SafeIntegerLookup => WO::SafeIntegerLookup,
                    Op::SafeSymbolLookup => WO::SafeSymbolLookup,
                    Op::RaisingIntegerLookup => WO::RaisingIntegerLookup,
                    Op::RaisingSymbolLookup => WO::RaisingSymbolLookup,
                    Op::RangeSlice => WO::RangeSlice,
                },
            });
        }
        portable.tuple_at.0.sort_unstable_by_key(|row| row.expression);
        callable_analyses.push(portable);
    }

    let world = wire::SemanticWorldV4 {
        type_graph: base.type_graph,
        structural_contracts,
        enum_requirements: base.enum_requirements,
        static_values: base.static_values,
        static_definitions: base.static_definitions,
        static_constants: base.static_constants,
        module_static_bindings: base.module_static_bindings,
        witness_plans: base.witness_plans,
        derived_conformance_rules: base.derived_conformance_rules,
        callable_signatures: base.callable_signatures,
        callable_definitions: base.callable_definitions,
        callable_analyses,
        trait_surfaces: base.trait_surfaces,
        dispatch_surfaces: base.dispatch_surfaces,
        conditional_inherent_sets: base.conditional_inherent_sets,
        conformance_heads: base.conformance_heads,
        constructor_initializations: base.constructor_initializations,
        type_member_declarations: base.type_member_declarations,
        associated_static_domains: base.associated_static_domains,
        static_case_catalogs: base.static_case_catalogs,
        static_case_signatures: base.static_case_signatures,
        associated_surfaces: base.associated_surfaces,
        module_execution_authority,
        static_callable_bodies,
        class_instantiations,
        deprecations,
    };
    world.validate(limits)?;
    #[cfg(feature = "perf-observability")]
    if std::env::var_os("TELOS_CHECKED_BODY_ROUNDTRIP").is_some_and(|v| v == "1") {
        checked_body_roundtrip::probe_package(projection, &world, module_world, limits);
    }
    Ok(world)
}

fn export_structural_primary_contracts_v2(
    snapshot: &SemanticSnapshot,
    scope: &super::projection::ArtifactProjectionScope,
    types: &TypeExportContext<'_>,
    base: telos_compiler_artifact::semantic::aggregates::StructuralPrimaryContractsV1,
    limits: &ValidationLimits,
) -> Result<telos_compiler_artifact::semantic::aggregates::StructuralPrimaryContractsV2, ArtifactError> {
    use telos_compiler_artifact::semantic::aggregates as wire;

    let mut declaration_shells = Vec::with_capacity(base.declaration_shells.len());
    for shell in base.declaration_shells {
        let declaration = snapshot
            .declarations
            .iter()
            .find_map(|(id, info)| (to_stable_declaration_with_context(id, types.identity_context()) == shell.declaration).then_some((id, info)))
            .ok_or_else(|| referential("declaration shell has no native declaration authority"))?;
        let (id, info) = declaration;
        let generic_signature = info
            .generic_signature
            .as_ref()
            .map(|signature| export_generic_signature(signature, types))
            .transpose()?;
        let supertype_template = info
            .supertype_template
            .as_ref()
            .map(|template| {
                if template.declaration != *id {
                    return Err(referential("generic supertype template owner disagrees with declaration"));
                }
                Ok(wire::GenericSupertypeTemplateV1 {
                    declaration: to_stable_declaration_with_context(&template.declaration, types.identity_context()),
                    supertype: types.ty(template.supertype)?,
                    structural_form: template.structural_form.clone(),
                })
            })
            .transpose()?;
        let binding = wire::DeclarationTypeBindingV1 {
            semantic_form: match info.binding.semantic_form {
                crate::declarations::DeclarationSemanticForm::Ordinary => wire::DeclarationSemanticFormV1::Ordinary,
                crate::declarations::DeclarationSemanticForm::Intrinsic(crate::declarations::IntrinsicTypeApplication::Tuple) => {
                    wire::DeclarationSemanticFormV1::IntrinsicTuple
                }
                crate::declarations::DeclarationSemanticForm::Intrinsic(crate::declarations::IntrinsicTypeApplication::Record) => {
                    wire::DeclarationSemanticFormV1::IntrinsicRecord
                }
                crate::declarations::DeclarationSemanticForm::Intrinsic(crate::declarations::IntrinsicTypeApplication::Pack) => {
                    wire::DeclarationSemanticFormV1::IntrinsicPack
                }
            },
            runtime_owner: info.binding.runtime_owner.map(export_intrinsic_runtime_owner),
        };
        declaration_shells.push(wire::DeclarationShellV2 {
            declaration: shell.declaration,
            self_type: shell.self_type,
            class_object_type: info.class_object_type.map(|ty| types.ty(ty)).transpose()?,
            kind: types.kind(info.kind)?,
            binding,
            parameters: shell.parameters,
            generic_signature,
            supertype_template,
            intrinsic_type_owner: info.binding.runtime_owner.map(export_intrinsic_runtime_owner),
        });
    }

    let mut intrinsic_static_domains_by_owner = BTreeMap::new();
    for declaration in snapshot
        .declarations
        .intrinsic_static_domain_declarations()
        .filter(|id| scope.owns_declaration(id))
    {
        let kind = snapshot
            .declarations
            .intrinsic_static_domain_kind(declaration)
            .ok_or_else(|| referential("intrinsic static-domain iterator has no registered kind"))?;
        let owner = to_stable_declaration_with_context(declaration, types.identity_context());
        let kind = types.kind(kind)?;
        if intrinsic_static_domains_by_owner.insert(owner, kind).is_some_and(|previous| previous != kind) {
            return Err(referential("intrinsic static-domain owner has conflicting kinds"));
        }
    }
    let intrinsic_static_domains = intrinsic_static_domains_by_owner
        .into_iter()
        .map(|(declaration, kind)| wire::IntrinsicStaticDomainRecordV1 { declaration, kind })
        .collect();

    let mut intrinsic_type_owners_by_owner = BTreeMap::new();
    for declaration in snapshot
        .declarations
        .intrinsic_type_owner_declarations()
        .filter(|id| scope.owns_declaration(id))
    {
        let owner = snapshot
            .declarations
            .intrinsic_type_owner(declaration)
            .ok_or_else(|| referential("intrinsic type-owner iterator has no registered owner"))?;
        let declaration = to_stable_declaration_with_context(declaration, types.identity_context());
        let owner = export_intrinsic_type_owner(owner);
        if let Some(previous) = intrinsic_type_owners_by_owner.get(&declaration) {
            if previous != &owner {
                return Err(referential("intrinsic type-owner declaration has conflicting owners"));
            }
        } else {
            intrinsic_type_owners_by_owner.insert(declaration, owner);
        }
    }
    let intrinsic_type_owners = intrinsic_type_owners_by_owner
        .into_iter()
        .map(|(declaration, owner)| wire::IntrinsicTypeOwnerRecordV1 { declaration, owner })
        .collect();

    let mut algebraic_static_capabilities_by_owner = BTreeMap::new();
    for (declaration, info) in snapshot.data_semantics.data_decls.iter().filter(|(id, _)| scope.owns_declaration(id)) {
        let capability = snapshot
            .declarations
            .algebraic_static_capability(declaration)
            .ok_or_else(|| referential("data contract has no algebraic static-capability projection"))?;
        if capability != info.static_capability {
            return Err(referential("data contract static capability disagrees with declaration projection"));
        }
        let stable = to_stable_declaration_with_context(declaration, types.identity_context());
        let wire_capability = match capability {
            crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly => wire::AlgebraicStaticCapabilityV1::RuntimeOnly,
            crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst => wire::AlgebraicStaticCapabilityV1::DeclaredConst,
        };
        if algebraic_static_capabilities_by_owner.insert(stable, wire_capability).is_some() {
            return Err(referential("duplicate data static-capability owner"));
        }
    }
    for (declaration, info) in snapshot.enum_semantics.enums.iter().filter(|(id, _)| scope.owns_declaration(id)) {
        let capability = snapshot
            .declarations
            .algebraic_static_capability(declaration)
            .ok_or_else(|| referential("enum contract has no algebraic static-capability projection"))?;
        if capability != info.static_capability {
            return Err(referential("enum contract static capability disagrees with declaration projection"));
        }
        let stable = to_stable_declaration_with_context(declaration, types.identity_context());
        let wire_capability = match capability {
            crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly => wire::AlgebraicStaticCapabilityV1::RuntimeOnly,
            crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst => wire::AlgebraicStaticCapabilityV1::DeclaredConst,
        };
        if algebraic_static_capabilities_by_owner.insert(stable, wire_capability).is_some() {
            return Err(referential("algebraic owner is duplicated across data and enum contracts"));
        }
    }
    let algebraic_static_capabilities = wire::AlgebraicStaticCapabilityRowsV1::Available(
        algebraic_static_capabilities_by_owner
            .into_iter()
            .map(|(declaration, capability)| wire::AlgebraicStaticCapabilityRecordV1 { declaration, capability })
            .collect(),
    );

    let mut hierarchy_ids = BTreeMap::<crate::identity::DeclarationId, Option<crate::identity::DeclarationId>>::new();
    for (declaration, superclass) in snapshot.hierarchy.iter_superclasses().filter(|(id, _)| scope.owns_declaration(id)) {
        hierarchy_ids.insert(declaration.clone(), Some(superclass.clone()));
    }
    for (declaration, info) in snapshot.declarations.iter().filter(|(id, _)| scope.owns_declaration(id)) {
        if info.supertype_template.is_some() || info.class_object_type.is_some() {
            hierarchy_ids.entry(declaration.clone()).or_insert(None);
        }
    }
    let mut hierarchy_edges = Vec::with_capacity(hierarchy_ids.len());
    for (declaration, superclass) in hierarchy_ids {
        let supertype_template = snapshot
            .declarations
            .supertype_template(&declaration)
            .map(|template| {
                if template.declaration != declaration {
                    return Err(referential("hierarchy template owner disagrees with declaration"));
                }
                Ok(wire::GenericSupertypeTemplateV1 {
                    declaration: to_stable_declaration_with_context(&template.declaration, types.identity_context()),
                    supertype: types.ty(template.supertype)?,
                    structural_form: template.structural_form.clone(),
                })
            })
            .transpose()?;
        let policy = snapshot
            .hierarchy
            .inheritance_policy(&declaration)
            .ok_or_else(|| referential("hierarchy declaration has no canonical inheritance policy"))?;
        hierarchy_edges.push(wire::HierarchyEdgeRecordV2 {
            declaration: to_stable_declaration_with_context(&declaration, types.identity_context()),
            superclass: superclass
                .as_ref()
                .map(|value| to_stable_declaration_with_context(value, types.identity_context())),
            supertype_template,
            is_base: policy.is_base,
            is_sealed: policy.is_sealed,
        });
    }

    let mut type_aliases = Vec::new();
    for (declaration, alias) in snapshot.type_aliases.iter().filter(|(id, _)| scope.owns_declaration(id)) {
        if declaration != &alias.declaration || alias.source.module != declaration.module {
            return Err(referential("type alias identity or logical source owner disagrees with its declaration"));
        }
        type_aliases.push(wire::TypeAliasRecordV1 {
            declaration: to_stable_declaration_with_context(declaration, types.identity_context()),
            kind: types.kind(alias.kind)?,
            kind_shape: alias.kind_shape.clone(),
            generic_signature: alias
                .generic_signature
                .as_ref()
                .map(|signature| export_generic_signature(signature, types))
                .transpose()?,
            form: types.ty(alias.form)?,
            structural_form: alias.structural_form.clone(),
            dependencies: alias
                .dependencies
                .iter()
                .map(|value| to_stable_declaration_with_context(value, types.identity_context()))
                .collect(),
            source_span: export_source_range(alias.source.range)?,
        });
    }

    let contracts = wire::StructuralPrimaryContractsV2 {
        declaration_shells,
        intrinsic_static_domains,
        intrinsic_type_owners,
        algebraic_static_capabilities,
        hierarchy_edges,
        type_aliases,
        generic_signatures: base.generic_signatures,
        data_contracts: base.data_contracts,
        enum_contracts: base.enum_contracts,
        variant_contracts: base.variant_contracts,
    };
    contracts.validate(limits)?;
    Ok(contracts)
}

fn export_intrinsic_runtime_owner(owner: crate::declarations::IntrinsicRuntimeOwner) -> telos_compiler_artifact::semantic::aggregates::IntrinsicRuntimeOwnerV1 {
    use telos_compiler_artifact::semantic::aggregates::IntrinsicRuntimeOwnerV1 as WireOwner;
    match owner {
        crate::declarations::IntrinsicRuntimeOwner::Tuple => WireOwner::Tuple,
        crate::declarations::IntrinsicRuntimeOwner::Record => WireOwner::Record,
        crate::declarations::IntrinsicRuntimeOwner::Pack => WireOwner::Pack,
    }
}

fn export_intrinsic_type_owner(owner: crate::declarations::IntrinsicTypeOwner) -> telos_compiler_artifact::semantic::aggregates::IntrinsicTypeOwnerV1 {
    use telos_compiler_artifact::semantic::aggregates::IntrinsicTypeOwnerV1 as WireOwner;
    match owner {
        crate::declarations::IntrinsicTypeOwner::Tuple => WireOwner::Tuple,
        crate::declarations::IntrinsicTypeOwner::Record => WireOwner::Record,
        crate::declarations::IntrinsicTypeOwner::TypePack => WireOwner::TypePack,
        crate::declarations::IntrinsicTypeOwner::LabeledTypePack => WireOwner::LabeledTypePack,
        crate::declarations::IntrinsicTypeOwner::CompleteTypePack => WireOwner::CompleteTypePack,
        crate::declarations::IntrinsicTypeOwner::RecordRow => WireOwner::RecordRow,
        crate::declarations::IntrinsicTypeOwner::UnorderedShape => WireOwner::UnorderedShape,
        crate::declarations::IntrinsicTypeOwner::Behavioral => WireOwner::Behavioral,
        crate::declarations::IntrinsicTypeOwner::Protocol => WireOwner::Protocol,
    }
}

fn export_dependency_phase(phase: telos_modules::graph::DependencyPhase) -> telos_compiler_artifact::semantic::world::DependencyPhaseV1 {
    use telos_compiler_artifact::semantic::world::DependencyPhaseV1 as WirePhase;
    match phase {
        telos_modules::graph::DependencyPhase::InterfaceOnly => WirePhase::InterfaceOnly,
        telos_modules::graph::DependencyPhase::Runtime => WirePhase::Runtime,
    }
}

fn module_phase_covers_callable_observation(
    summary: &telos_compiler_artifact::semantic::world::ImportPhaseSummaryV1,
    observed: &telos_compiler_artifact::semantic::world::DependencyPhaseV1,
) -> bool {
    use telos_compiler_artifact::semantic::world::DependencyPhaseV1 as Phase;
    summary.observed && matches!((&summary.phase, observed), (Phase::Runtime, _) | (Phase::InterfaceOnly, Phase::InterfaceOnly))
}

pub(crate) fn export_runtime_dependency_requirements(
    requirements: &[telos_modules::linker::RuntimeDependencyRequirement],
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<Vec<telos_compiler_artifact::semantic::world::RuntimeDependencyRequirementV1>, ArtifactError> {
    use telos_compiler_artifact::semantic::world as wire;
    use telos_modules::graph::{
        RuntimeDependencyReason, RuntimeRequirementProducer, RuntimeRequirementProduct, RuntimeRequirementTarget, RuntimeRequirementTiming,
    };

    let mut runtime_requirements = Vec::with_capacity(requirements.len());
    for requirement in requirements {
        if requirement.provenance.consumer != requirement.importer || requirement.provenance.target.module() != &requirement.dependency {
            return Err(referential("runtime dependency requirement provenance disagrees with its edge"));
        }
        let read_target = requirement.read_target.as_ref().map(|target| match target {
            telos_modules::linker::LinkedReadSpec::Module(module) => wire::LinkedReadSpecV1::Module {
                module: to_stable_module_with_context(module, identity),
            },
            telos_modules::linker::LinkedReadSpec::Binding(symbol) => wire::LinkedReadSpecV1::Binding {
                symbol: telos_type_meta::identity::StableDeclarationRef {
                    module: to_stable_module_with_context(&symbol.module, identity),
                    path: Box::new([symbol.name.clone()]),
                },
            },
        });
        let target = match &requirement.provenance.target {
            RuntimeRequirementTarget::Module(module) => wire::RuntimeRequirementTargetV1::Module {
                module: to_stable_module_with_context(module, identity),
            },
            RuntimeRequirementTarget::Binding { module, name } => wire::RuntimeRequirementTargetV1::Binding {
                module: to_stable_module_with_context(module, identity),
                name: name.clone(),
            },
        };
        runtime_requirements.push(wire::RuntimeDependencyRequirementV1 {
            importer: to_stable_module_with_context(&requirement.importer, identity),
            dependency: to_stable_module_with_context(&requirement.dependency, identity),
            range: export_source_range(requirement.range)?,
            reason: match requirement.reason {
                RuntimeDependencyReason::WholeModuleImport => wire::RuntimeDependencyReasonV1::WholeModuleImport,
                RuntimeDependencyReason::SelectiveValueImport => wire::RuntimeDependencyReasonV1::SelectiveValueImport,
                RuntimeDependencyReason::ReExport => wire::RuntimeDependencyReasonV1::ReExport,
                RuntimeDependencyReason::RuntimeDeclarationReference => wire::RuntimeDependencyReasonV1::RuntimeDeclarationReference,
            },
            read_target,
            provenance: wire::RuntimeRequirementProvenanceV1 {
                consumer: to_stable_module_with_context(&requirement.provenance.consumer, identity),
                producer: match requirement.provenance.producer {
                    RuntimeRequirementProducer::DeclarationRead => wire::RuntimeRequirementProducerV1::DeclarationRead,
                    RuntimeRequirementProducer::ImportRead => wire::RuntimeRequirementProducerV1::ImportRead,
                    RuntimeRequirementProducer::CompilerGeneratedRead => wire::RuntimeRequirementProducerV1::CompilerGeneratedRead,
                    RuntimeRequirementProducer::CallableOwner => wire::RuntimeRequirementProducerV1::CallableOwner,
                    RuntimeRequirementProducer::PatternOwner => wire::RuntimeRequirementProducerV1::PatternOwner,
                    RuntimeRequirementProducer::ConformanceTypeOwner => wire::RuntimeRequirementProducerV1::ConformanceTypeOwner,
                    RuntimeRequirementProducer::ContextualReceiverRead => wire::RuntimeRequirementProducerV1::ContextualReceiverRead,
                    RuntimeRequirementProducer::MetadataTypeOwner => wire::RuntimeRequirementProducerV1::MetadataTypeOwner,
                    RuntimeRequirementProducer::StaticConstantRead => wire::RuntimeRequirementProducerV1::StaticConstantRead,
                },
                target,
                product: match requirement.provenance.product {
                    RuntimeRequirementProduct::CanonicalIdentity => wire::RuntimeRequirementProductV1::CanonicalIdentity,
                    RuntimeRequirementProduct::MetadataDescriptor => wire::RuntimeRequirementProductV1::MetadataDescriptor,
                    RuntimeRequirementProduct::RuntimeObject => wire::RuntimeRequirementProductV1::RuntimeObject,
                    RuntimeRequirementProduct::SourceInitializedValue => wire::RuntimeRequirementProductV1::SourceInitializedValue,
                },
                timing: match requirement.provenance.timing {
                    RuntimeRequirementTiming::BeforeSourceExecution => wire::RuntimeRequirementTimingV1::BeforeSourceExecution,
                    RuntimeRequirementTiming::DuringModuleInitializer => wire::RuntimeRequirementTimingV1::DuringModuleInitializer,
                    RuntimeRequirementTiming::AfterBootstrap => wire::RuntimeRequirementTimingV1::AfterBootstrap,
                },
            },
        });
    }
    runtime_requirements.sort_unstable_by(wire::RuntimeDependencyRequirementV1::canonical_cmp);
    Ok(runtime_requirements)
}

fn export_module_execution_authority(
    snapshot: &SemanticSnapshot,
    scope: &super::projection::ArtifactProjectionScope,
    module_world: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    runtime_requirements: &[telos_modules::RuntimeDependencyRequirement],
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<telos_compiler_artifact::semantic::world::ModuleExecutionAuthorityV1, ArtifactError> {
    use telos_compiler_artifact::semantic::world as wire;

    let mut import_phase_products = Vec::with_capacity(module_world.modules.len());
    for module_row in &module_world.modules {
        let Some((module, product)) = snapshot
            .import_phase_products
            .iter()
            .filter(|(module, _)| scope.owns_module(module))
            .find(|(module, _)| to_stable_module_with_context(module, identity) == module_row.identity)
        else {
            return Err(referential("module world module has no current import phase product"));
        };
        if product.module != *module {
            return Err(referential("module import phase product key disagrees with its owner"));
        }
        let site_count = module_row.imports.len();
        let mut site_binding_counts = vec![0u32; site_count];
        for source_binding in product.bindings.keys() {
            if source_binding.site.importer != *module {
                return Err(referential("module import phase binding belongs to a different importer"));
            }
            let site_idx = source_binding.site.local.0 as usize;
            let Some(slot) = site_binding_counts.get_mut(site_idx) else {
                return Err(referential("module import phase product references an absent import site"));
            };
            let needed = source_binding
                .local
                .0
                .checked_add(1)
                .ok_or_else(|| referential("source import binding ordinal exceeds u32"))?;
            if needed > *slot {
                *slot = needed;
            }
        }
        let wire_product_counts = site_binding_counts.clone();
        let mut bindings = Vec::with_capacity(product.bindings.len());
        let mut expected_count = 0u32;
        let mut site_bases = Vec::with_capacity(site_count);
        for &count in &site_binding_counts {
            site_bases.push(expected_count);
            expected_count = expected_count
                .checked_add(count)
                .ok_or_else(|| referential("expanded source import binding count exceeds u32"))?;
        }
        for (source_binding, summary) in &product.bindings {
            let site_idx = source_binding.site.local.0 as usize;
            let base = site_bases[site_idx];
            let ordinal = base
                .checked_add(source_binding.local.0)
                .ok_or_else(|| referential("source import binding ordinal exceeds u32"))?;
            bindings.push(wire::ModuleImportPhaseBindingV1 {
                binding: ordinal,
                summary: wire::ImportPhaseSummaryV1 {
                    phase: export_dependency_phase(summary.phase),
                    observed: summary.observed,
                },
            });
        }
        bindings.sort_unstable_by_key(|binding| binding.binding);
        if bindings.len() != expected_count as usize || bindings.iter().enumerate().any(|(index, binding)| binding.binding != index as u32) {
            return Err(referential("module import phase product does not cover the exact dense source-binding range"));
        }
        import_phase_products.push(wire::ModuleImportPhaseProductV1 {
            module: module_row.identity.clone(),
            bindings,
            site_binding_counts: wire_product_counts,
            coverage: match product.coverage {
                telos_modules::linker::PhaseEvidenceCoverage::Complete => wire::PhaseEvidenceCoverageV1::Full,
                telos_modules::linker::PhaseEvidenceCoverage::Incomplete => wire::PhaseEvidenceCoverageV1::Incomplete,
            },
        });
    }
    import_phase_products.sort_unstable_by(|left, right| left.module.cmp(&right.module));
    if import_phase_products.len() != snapshot.import_phase_products.iter().filter(|(module, _)| scope.owns_module(module)).count() {
        return Err(referential("import phase products contain modules outside the serialized module world"));
    }

    let runtime_requirements = export_runtime_dependency_requirements(runtime_requirements, identity)?;

    Ok(wire::ModuleExecutionAuthorityV1 {
        import_phase_products,
        runtime_requirements,
    })
}

/// Stops the writer before it emits an image whose importer would have to
/// fabricate or discard required compiler authority. As each omitted family
/// gains an owner-controlled wire adapter, remove its corresponding blocker.
fn validate_semantic_world_export_coverage(
    snapshot: &SemanticSnapshot,
    scope: &super::projection::ArtifactProjectionScope,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<(), ArtifactError> {
    for (callable, analysis) in snapshot.callable_analyses.iter().filter(|(id, _)| scope.owns_callable(id)) {
        let local_ids = CallableAnalysisOrdinalMap::new(callable, analysis, identity)?;
        if local_ids.owner != to_stable_callable_with_context(callable, identity) {
            return Err(referential("callable analysis ordinal owner is not canonical"));
        }
        let _local_counts = local_ids.local_counts();
    }
    for (owner, plan) in snapshot
        .conformance_witness_plans
        .iter()
        .filter(|(head_id, _)| scope.owns_impl(&head_id.source_impl))
    {
        if owner != &plan.head_id || owner.source_impl != plan.impl_id || plan.associated_type_plan.impl_id != plan.impl_id {
            return Err(referential("conformance witness plan identity disagrees with its owner"));
        }
        if plan.fingerprint != crate::impls::conformance_witness_plan_fingerprint(plan, &snapshot.store) {
            return Err(referential("conformance witness plan fingerprint is stale"));
        }
    }
    Ok(())
}

pub fn export_query_image(
    queries: &CanonicalSemanticQueryImage,
    dependency_fingerprints: &CanonicalDependencyFingerprints,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
    limits: &ValidationLimits,
) -> Result<QueryImageV2, ArtifactError> {
    require_durable_numbering(identity)?;
    let mut candidate_roots = Vec::new();

    for (key, entry) in queries.entries() {
        if matches!(key, crate::db::QueryKey::ParsedModule(_)) {
            continue;
        }
        let Some(kind) = portable_query_kind(key) else {
            continue;
        };
        if !crate::artifact::query_policy::query_root_is_reusable(crate::artifact::query_policy::query_kind_from_portable(kind)) {
            continue;
        }
        let stable_owner_key = portable_query_owner_key(key, identity)?;
        let portable_key = LegacyPortableQueryKeyV1 { kind, stable_owner_key };
        candidate_roots.push((key.clone(), portable_key, entry));
    }

    // Reverse pruning: only retain roots whose dependencies are ALL retained in candidate set!
    let mut retained_keys: BTreeSet<crate::db::QueryKey> = candidate_roots.iter().map(|(k, _, _)| k.clone()).collect();
    let mut changed = true;
    while changed {
        changed = false;
        let mut to_remove = Vec::new();
        for key in &retained_keys {
            if let Some(entry) = queries.entry(key) {
                if !entry.dependencies.iter().all(|dep| retained_keys.contains(&dep.dependency)) {
                    to_remove.push(key.clone());
                }
            } else {
                to_remove.push(key.clone());
            }
        }
        if !to_remove.is_empty() {
            changed = true;
            for key in to_remove {
                retained_keys.remove(&key);
            }
        }
    }

    let mut supported_roots = Vec::new();
    let mut key_to_final_index = BTreeMap::new();
    for (key, port_key, entry) in candidate_roots {
        if retained_keys.contains(&key) {
            let idx = supported_roots.len() as u32;
            key_to_final_index.insert(key, idx);
            supported_roots.push((port_key, entry));
        }
    }

    let mut roots = Vec::with_capacity(supported_roots.len());
    let mut product_rows = BTreeMap::<PortableQueryKindV1, u32>::new();
    for (port_key, entry) in supported_roots {
        let mut dependency_indices = Vec::new();
        for dep in entry.dependencies.iter() {
            if let Some(&dep_idx) = key_to_final_index.get(&dep.dependency) {
                dependency_indices.push(dep_idx);
            }
        }
        let row_index = product_rows.entry(port_key.kind).or_default();
        let product = QueryProductRefV2 {
            kind: port_key.kind,
            row_index: *row_index,
        };
        *row_index = row_index.checked_add(1).ok_or_else(|| referential("portable query row index overflow"))?;
        roots.push(QueryRootEntryV2 {
            key: port_key,
            product,
            input_fingerprint: entry.input_fingerprint.raw(),
            product_fingerprint: entry.product_fingerprint.raw(),
            dependency_indices,
        });
    }

    let mut dependency_evidence = Vec::new();
    for (key, product_fingerprint) in dependency_fingerprints.iter() {
        if matches!(key, crate::db::QueryKey::ParsedModule(_)) {
            continue;
        }
        let Some(kind) = portable_query_kind(key) else {
            continue;
        };
        let stable_owner_key = portable_query_owner_key(key, identity)?;
        let stable_aggregate_owner = stable_owner_key.clone();
        dependency_evidence.push(DependencyEvidenceEntryV2 {
            key: LegacyPortableQueryKeyV1 { kind, stable_owner_key },
            stable_aggregate_owner,
            product_fingerprint: product_fingerprint.raw(),
        });
    }

    let image = QueryImageV2 {
        supported_roots: roots,
        dependency_evidence,
    };
    image.validate(limits)?;
    let scratch_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
    let mut scratch_budget = AllocationBudget::new(scratch_limit);
    validate_query_image_closure_with_allocation_budget(&image, limits, &mut scratch_budget)?;
    Ok(image)
}

fn query_root_dependency_closure_failure(
    dependencies: &[crate::db::DependencyEdge],
    mut current_fingerprint: impl FnMut(&crate::db::QueryKey) -> Option<crate::db::ProductFingerprint>,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Option<String> {
    use crate::artifact::query_policy::query_dependency_is_admissible;

    for edge in dependencies {
        let dependency = &edge.dependency;
        let Some(current_fingerprint) = current_fingerprint(dependency) else {
            return Some(format!("dependency {dependency:?} has no current live fingerprint"));
        };
        if current_fingerprint != edge.observed_fingerprint {
            return Some(format!(
                "dependency {dependency:?} observed fingerprint {:?} does not match current live fingerprint {:?}",
                edge.observed_fingerprint, current_fingerprint
            ));
        }
        if portable_query_owner_v4(dependency, identity).is_err() {
            return Some(format!("dependency {dependency:?} has no representable portable owner"));
        }
        if !query_dependency_is_admissible(dependency.kind()) {
            return Some(format!("dependency {dependency:?} is outside canonical artifact dependency policy"));
        }
    }
    None
}

fn export_dependency_fingerprint(
    queries: &crate::canonical_image::CanonicalSemanticQueryImage,
    dependency_fingerprints: &crate::canonical_image::CanonicalDependencyFingerprints,
    key: &crate::db::QueryKey,
) -> Option<crate::db::ProductFingerprint> {
    queries
        .entry(key)
        .map(|entry| entry.product_fingerprint)
        .or_else(|| dependency_fingerprints.get(key).copied())
}

#[cfg(test)]
mod query_export_required_root_tests {
    use super::*;
    use crate::canonical_image::CanonicalDependencyFingerprints;
    use crate::db::{DependencyEdge, ProductFingerprint, QueryKey};
    use std::collections::BTreeMap;
    use telos_modules::ModuleId;

    #[test]
    fn required_root_dependency_closure_rejects_missing_and_stale_live_evidence() {
        let module = ModuleId::universe_root();
        let projects = telos_modules::ProjectUniverse::new();
        let identity = crate::metadata::stable_identity::StableIdentityContext::new(&projects);
        let dependent = QueryKey::UnlinkedInterface(module.clone());
        let dependency = QueryKey::ModuleStaticBindings(module);
        let observed = ProductFingerprint::new(0x51);
        let edge = DependencyEdge {
            dependent,
            dependency: dependency.clone(),
            observed_fingerprint: observed,
        };

        let missing = CanonicalDependencyFingerprints::Source(BTreeMap::new());
        assert!(
            query_root_dependency_closure_failure(std::slice::from_ref(&edge), |key| missing.get(key).copied(), &identity)
                .expect("missing dependency evidence must fail")
                .contains("no current live fingerprint")
        );

        let stale = CanonicalDependencyFingerprints::Source(BTreeMap::from([(dependency.clone(), ProductFingerprint::new(0x52))]));
        assert!(
            query_root_dependency_closure_failure(std::slice::from_ref(&edge), |key| stale.get(key).copied(), &identity)
                .expect("stale dependency evidence must fail")
                .contains("does not match current live fingerprint")
        );

        let current = CanonicalDependencyFingerprints::Source(BTreeMap::from([(dependency, observed)]));
        assert_eq!(
            query_root_dependency_closure_failure(std::slice::from_ref(&edge), |key| current.get(key).copied(), &identity),
            None
        );
    }

    #[test]
    fn portable_static_constant_owner_uses_stable_project_module_and_binding_identity() {
        use crate::static_constant::StaticConstantId;
        use telos_modules::identity::ModuleComponent;
        use telos_modules::{ModulePath, ProjectUniverse};
        use telos_type_meta::fingerprint::Fingerprint128;
        use telos_type_meta::identity::StableProjectRef;

        let projects = ProjectUniverse::new();
        let stable_project = StableProjectRef::Package {
            package: "tuplekeyprovider".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([0x71; 16]),
        };
        let project = telos_modules::stable_project_id(&stable_project).unwrap();
        let identity = crate::metadata::stable_identity::StableIdentityContext::publishing(&projects, project, &stable_project);
        let module = ModuleId::resolved(
            project,
            ModulePath::from_components(vec![
                ModuleComponent::from_identifier("tuplekeyprovider").unwrap(),
                ModuleComponent::from_identifier("main").unwrap(),
            ]),
        );
        let constant = StaticConstantId::new(module.clone(), "Key");

        let owner = portable_query_owner_v4(&QueryKey::StaticConstant(constant), &identity).unwrap();
        let telos_compiler_artifact::query::PortableQueryOwnerKeyV1::StaticConstant(owner) = owner else {
            panic!("static constant queries must use the exact static-constant owner variant");
        };

        assert_eq!(owner.module.project, stable_project);
        assert_eq!(
            owner.module.path.iter().map(|component| component.as_ref()).collect::<Vec<_>>(),
            vec!["tuplekeyprovider", "main"]
        );
        assert_eq!(owner.name.as_ref(), "Key");

        let other_binding = StaticConstantId::new(module, "Other");
        let other_owner = portable_query_owner_v4(&QueryKey::StaticConstant(other_binding), &identity).unwrap();
        assert_ne!(other_owner, telos_compiler_artifact::query::PortableQueryOwnerKeyV1::StaticConstant(owner));
    }

    #[test]
    fn required_callable_contract_closure_admits_exact_static_constant_dependency_evidence() {
        use crate::identity::{CallableId, DeclarationId, DispatchSide};
        use crate::static_constant::StaticConstantId;
        use telos_common::selector::Selector;
        use telos_modules::identity::ModuleComponent;
        use telos_modules::{ModulePath, ProjectUniverse};

        let callable_owner = DeclarationId::new(ModuleId::universe_root(), "Kernel".into());
        let callable = CallableId::method(callable_owner, Selector::method("read", []).unwrap(), DispatchSide::Class);
        let dependency = QueryKey::StaticConstant(StaticConstantId::new(
            ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("tuplekeyprovider").unwrap()])),
            "Key",
        ));
        let observed = ProductFingerprint::new(0x53);
        let edge = DependencyEdge {
            dependent: QueryKey::CallableDeclarationContract(callable),
            dependency: dependency.clone(),
            observed_fingerprint: observed,
        };
        let projects = ProjectUniverse::new();
        let identity = crate::metadata::stable_identity::StableIdentityContext::new(&projects);
        let stale = CanonicalDependencyFingerprints::Source(BTreeMap::from([(dependency.clone(), ProductFingerprint::new(0x54))]));
        assert!(
            query_root_dependency_closure_failure(std::slice::from_ref(&edge), |key| stale.get(key).copied(), &identity)
                .expect("static constant dependency must retain current fingerprint matching")
                .contains("does not match current live fingerprint")
        );

        let current = CanonicalDependencyFingerprints::Source(BTreeMap::from([(dependency, observed)]));
        assert_eq!(
            query_root_dependency_closure_failure(std::slice::from_ref(&edge), |key| current.get(key).copied(), &identity),
            None,
            "an exact static-constant fingerprint and stable owner may close a callable contract dependency"
        );
    }
}

/// Exports the canonical query closure using current project-qualified owners
/// and typed references into the V2/V4/V4 artifact sections.
pub fn export_query_image_v4(
    queries: &crate::canonical_image::CanonicalSemanticQueryImage,
    dependency_fingerprints: &crate::canonical_image::CanonicalDependencyFingerprints,
    modules: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    world: &telos_compiler_artifact::semantic::world::SemanticWorldV4,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
    limits: &ValidationLimits,
) -> Result<telos_compiler_artifact::query::QueryImageV4, ArtifactError> {
    export_query_image_v4_scoped(
        &super::projection::ArtifactProjectionScope::whole_image(),
        queries,
        dependency_fingerprints,
        modules,
        world,
        identity,
        limits,
    )
}

/// Exports the reusable query roots `scope` owns.
///
/// A retained local root may depend on a dependency-owned query: that edge is
/// preserved as dependency fingerprint evidence (resolved from
/// `dependency_fingerprints`, which must carry the immutable external
/// evidence) and the external query itself never becomes a local root.
/// `modules` and `world` must be the artifact's own scope-projected sections.
pub fn export_query_image_v4_scoped(
    scope: &super::projection::ArtifactProjectionScope,
    queries: &crate::canonical_image::CanonicalSemanticQueryImage,
    dependency_fingerprints: &crate::canonical_image::CanonicalDependencyFingerprints,
    modules: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    world: &telos_compiler_artifact::semantic::world::SemanticWorldV4,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
    limits: &ValidationLimits,
) -> Result<telos_compiler_artifact::query::QueryImageV4, ArtifactError> {
    use crate::artifact::query_policy::{
        CanonicalQueryRootRequirement, canonical_query_root_requirement, portable_query_kind, query_kind_from_portable, query_root_is_reusable,
    };
    use std::collections::{BTreeMap, BTreeSet};
    use telos_compiler_artifact::query::{DependencyEvidenceEntryV4, PortableQueryKeyV1, QueryImageV4, QueryRootEntryV4};

    require_durable_numbering(identity)?;
    let query_identity = identity.for_query_fingerprints();

    let required_source_root_count = queries
        .entries()
        .filter(|(key, _)| scope.owns_query(key))
        .filter(|(key, _)| canonical_query_root_requirement(key.kind()) == CanonicalQueryRootRequirement::Required)
        .count();

    let mut candidates = Vec::new();
    for (key, entry) in queries.entries().filter(|(key, _)| scope.owns_query(key)) {
        let requirement = canonical_query_root_requirement(key.kind());
        if requirement == CanonicalQueryRootRequirement::NotReusable {
            continue;
        }
        if !query_root_is_reusable(key.kind()) {
            return Err(referential(format!(
                "canonical query root profile disagrees with reusable-root policy for {:?}",
                key.kind()
            )));
        }
        let owner = match portable_query_owner_v4(key, &query_identity) {
            Ok(owner) => owner,
            Err(_) if requirement == CanonicalQueryRootRequirement::Optional => continue,
            Err(error) => return Err(error),
        };
        let kind = match portable_query_kind(key.kind()) {
            Some(kind) => kind,
            None if requirement == CanonicalQueryRootRequirement::Optional => continue,
            None => return Err(referential("required canonical query root has no portable query kind")),
        };
        let portable_key = PortableQueryKeyV1 { kind, owner };
        let product = match portable_query_product_ref(&portable_key, entry.product.as_ref(), modules, world, &query_identity) {
            Ok(product) => product,
            Err(_) if requirement == CanonicalQueryRootRequirement::Optional => continue,
            Err(error) => return Err(error),
        };
        candidates.push((key.clone(), portable_key, product, entry, requirement));
    }

    // Remove roots until every retained dependency has a stable owner, current
    // persistence disposition, a current live fingerprint, and an artifact
    // product that can be reconstructed with the semantic world.
    let mut retained = candidates.iter().map(|(key, ..)| key.clone()).collect::<BTreeSet<_>>();
    loop {
        let mut removed = Vec::new();
        for key in &retained {
            let Some((_, _, _, entry, requirement)) = candidates.iter().find(|(candidate, ..)| candidate == key) else {
                return Err(referential("retained canonical query root was lost from the export candidate set"));
            };
            if let Some(reason) = query_root_dependency_closure_failure(
                &entry.dependencies,
                |dependency| export_dependency_fingerprint(queries, dependency_fingerprints, dependency),
                &query_identity,
            ) {
                match requirement {
                    CanonicalQueryRootRequirement::Required => {
                        return Err(referential(format!("required canonical query root {key:?} is not export-closed: {reason}")));
                    }
                    CanonicalQueryRootRequirement::Optional => removed.push(key.clone()),
                    CanonicalQueryRootRequirement::NotReusable => unreachable!("non-reusable roots are never export candidates"),
                }
            }
        }
        if removed.is_empty() {
            break;
        }
        for key in removed {
            retained.remove(&key);
        }
    }

    let mut evidence_by_key = BTreeMap::<PortableQueryKeyV1, DependencyEvidenceEntryV4>::new();
    for (key, _, _, entry, _) in &candidates {
        if !retained.contains(key) {
            continue;
        }
        for edge in entry.dependencies.iter() {
            let dependency = &edge.dependency;
            let Some(fingerprint) = export_dependency_fingerprint(queries, dependency_fingerprints, dependency) else {
                return Err(referential("retained query dependency has no current live fingerprint"));
            };
            let portable = PortableQueryKeyV1 {
                kind: portable_query_kind(dependency.kind()).ok_or_else(|| referential("retained query dependency has no portable query kind"))?,
                owner: portable_query_owner_v4(dependency, &query_identity)?,
            };
            let evidence = DependencyEvidenceEntryV4 {
                key: portable.clone(),
                stable_aggregate_owner: portable.owner.clone(),
                product_fingerprint: fingerprint.raw(),
            };
            match evidence_by_key.get(&portable) {
                Some(previous) if previous.product_fingerprint != evidence.product_fingerprint => {
                    return Err(referential("one portable query dependency has conflicting live fingerprints"));
                }
                Some(_) => {}
                None => {
                    evidence_by_key.insert(portable, evidence);
                }
            }
        }
    }

    let dependency_evidence = evidence_by_key.into_values().collect::<Vec<_>>();
    let evidence_indices = dependency_evidence
        .iter()
        .enumerate()
        .map(|(index, evidence)| (evidence.key.clone(), u32::try_from(index)))
        .map(|(key, index)| index.map(|index| (key, index)).map_err(|_| referential("query evidence index exceeds u32")))
        .collect::<Result<BTreeMap<_, _>, _>>()?;

    let mut supported_roots = Vec::new();
    for (key, portable_key, product, entry, _) in candidates {
        if !retained.contains(&key) {
            continue;
        }
        let mut dependency_indices = Vec::new();
        for edge in entry.dependencies.iter() {
            let portable_dependency = PortableQueryKeyV1 {
                kind: portable_query_kind(edge.dependency.kind()).ok_or_else(|| referential("retained query dependency has no portable query kind"))?,
                owner: portable_query_owner_v4(&edge.dependency, &query_identity)?,
            };
            dependency_indices.push(
                *evidence_indices
                    .get(&portable_dependency)
                    .ok_or_else(|| referential("retained query dependency was omitted from portable evidence"))?,
            );
        }
        dependency_indices.sort_unstable();
        dependency_indices.dedup();
        supported_roots.push(QueryRootEntryV4 {
            key: portable_key,
            product,
            input_fingerprint: entry.input_fingerprint.raw(),
            product_fingerprint: entry.product_fingerprint.raw(),
            dependency_indices,
        });
    }
    supported_roots.sort_unstable_by(|left, right| left.key.cmp(&right.key));

    let exported_required_root_count = supported_roots
        .iter()
        .filter(|root| canonical_query_root_requirement(query_kind_from_portable(root.key.kind)) == CanonicalQueryRootRequirement::Required)
        .count();
    if exported_required_root_count != required_source_root_count {
        return Err(referential(format!(
            "required canonical query root count changed during export: source={required_source_root_count}, exported={exported_required_root_count}"
        )));
    }

    let mut image = QueryImageV4 {
        supported_roots,
        dependency_evidence,
    };
    image.validate(limits)?;
    image.validate_product_references(modules, world)?;
    image.refresh_portable_structural_fingerprints_v4(world)?;
    image.validate_portable_structural_fingerprints_v4(world)?;
    Ok(image)
}

fn portable_query_owner_v4(
    key: &crate::db::QueryKey,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<telos_compiler_artifact::query::PortableQueryOwnerKeyV1, ArtifactError> {
    use crate::db::QueryKey as Q;
    use telos_compiler_artifact::query::PortableQueryOwnerKeyV1 as Owner;

    Ok(match key {
        Q::ParsedModule(module)
        | Q::UnlinkedInterface(module)
        | Q::ResolvedImports(module)
        | Q::LinkedInterface(module)
        | Q::SemanticComponent(module)
        | Q::SourceStructure(module)
        | Q::AdvisoryModule(module)
        | Q::ModuleDiagnostics(module)
        | Q::ModuleMetadata(module)
        | Q::ModuleStaticBindingCatalog(module)
        | Q::ModuleStaticBindings(module) => Owner::Module(to_stable_module_with_context(module, identity)),
        Q::DeclarationShell(declaration)
        | Q::HierarchyEdge(declaration)
        | Q::DeclarationSurface(declaration)
        | Q::TraitHeader(declaration)
        | Q::TraitSurface(declaration)
        | Q::ConstructorInitialization(declaration)
        | Q::DataDeclaration(declaration)
        | Q::EnumDeclaration(declaration)
        | Q::EnumRequirements(declaration)
        | Q::AssociatedSurface(declaration)
        | Q::StaticDefinition(declaration)
        | Q::AttributePublication(declaration) => Owner::Declaration(to_stable_declaration_with_context(declaration, identity)),
        Q::CallableDefinition(callable)
        | Q::CallableDeclarationContract(callable)
        | Q::CallableSignature(callable)
        | Q::CallableBody(callable)
        | Q::CallableEffects(callable)
        | Q::CallableControl(callable)
        | Q::CallableTermination(callable)
        | Q::CallableContracts(callable)
        | Q::VerificationConditions(callable)
        | Q::SourceFormalAttachment(callable)
        | Q::AdvisoryCallable(callable) => Owner::Callable(to_stable_callable_with_context(callable, identity)),
        Q::FieldSignature(field) => Owner::Field(to_stable_field_with_context(field, identity)),
        Q::TypeMemberDeclaration(member) => Owner::TypeMember(telos_type_meta::identity::StableTypeMemberRef {
            owner: to_stable_declaration_with_context(&member.owner, identity),
            selector: match &member.selector {
                crate::types::type_member::TypeMemberSelector::Named(name) => name.clone(),
                crate::types::type_member::TypeMemberSelector::Subscript => "[]".into(),
            },
        }),
        Q::StaticConstant(constant) => Owner::StaticConstant(crate::metadata::stable_identity::to_stable_static_constant_with_context(constant, identity)),
        Q::ConformanceDispatch(head_id) => Owner::ConformanceHead(super::identity::to_stable_conformance_head_with_context(head_id, identity)),
        _ => return Err(referential("query kind has no project-qualified portable owner")),
    })
}

fn portable_query_product_ref(
    key: &telos_compiler_artifact::query::PortableQueryKeyV1,
    native_product: &crate::db::SemanticProduct,
    modules: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    world: &telos_compiler_artifact::semantic::world::SemanticWorldV4,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<telos_compiler_artifact::query::QueryProductRefV3, ArtifactError> {
    use telos_compiler_artifact::query::{
        PortableQueryKindV1 as K, PortableQueryOwnerKeyV1 as O, PortableQueryProductFamilyV1 as F, QueryProductRefV3, product_family_is_valid_for_query_kind,
    };

    fn unique_row<T>(rows: &[T], mut matches: impl FnMut(&T) -> bool, missing: &'static str) -> Result<u32, ArtifactError> {
        let mut found = None;
        for (index, row) in rows.iter().enumerate() {
            if matches(row) {
                if found.is_some() {
                    return Err(referential("portable query owner matches multiple semantic product rows"));
                }
                found = Some(index);
            }
        }
        u32::try_from(found.ok_or_else(|| referential(missing))?).map_err(|_| referential("query product row index exceeds u32"))
    }

    let (family, row_index) = match (key.kind, &key.owner) {
        (K::UnlinkedInterface | K::ResolvedImports | K::LinkedInterface, O::Module(owner)) => (
            F::Module,
            unique_row(&modules.modules, |row| &row.identity == owner, "module query owner has no MODULE_WORLD row")?,
        ),
        (K::DeclarationShell, O::Declaration(owner)) => {
            let shell = native_product
                .as_declaration_shell()
                .ok_or_else(|| referential("DeclarationShell query does not carry a native declaration-shell product"))?;
            let shell = shell.as_ref();
            if to_stable_declaration_with_context(shell.declaration(), identity) != *owner {
                return Err(referential("native declaration-shell product owner differs from query owner"));
            }
            match shell {
                crate::declarations::TypeDeclarationShell::Nominal(_) => (
                    F::NominalDeclarationShell,
                    unique_row(
                        &world.structural_contracts.declaration_shells,
                        |row| &row.declaration == owner,
                        "nominal declaration-shell query owner has no semantic row",
                    )?,
                ),
                crate::declarations::TypeDeclarationShell::Alias(_) => (
                    F::TypeAlias,
                    unique_row(
                        &world.structural_contracts.type_aliases,
                        |row| &row.declaration == owner,
                        "type-alias declaration-shell query owner has no semantic row",
                    )?,
                ),
            }
        }
        (K::CallableDefinition, O::Callable(owner)) => (
            F::CallableDefinition,
            unique_row(
                &world.callable_definitions,
                |row| &row.callable == owner,
                "callable-definition query owner has no semantic row",
            )?,
        ),
        (K::CallableDeclarationContract, O::Callable(owner)) => {
            let contract = native_product
                .as_callable_declaration_contract()
                .ok_or_else(|| referential("CallableDeclarationContract query does not carry a native declaration-contract product"))?;
            let stable_contract_owner = to_stable_callable_with_context(&contract.callable, identity);
            if stable_contract_owner != *owner {
                return Err(referential("native declaration-contract product owner differs from query owner"));
            }
            (
                F::CallableSignature,
                unique_row(
                    &world.callable_signatures,
                    |row| &row.callable == owner,
                    "callable-declaration-contract query owner has no callable-signature semantic row",
                )
                .map_err(|error| referential(format!("{error}; stable owner={owner:?}; native owner={:?}", contract.callable)))?,
            )
        }
        (K::CallableSignature, O::Callable(owner)) => (
            F::CallableSignature,
            unique_row(
                &world.callable_signatures,
                |row| &row.callable == owner,
                "callable-signature query owner has no semantic row",
            )?,
        ),
        (K::DeclarationSurface, O::Declaration(owner)) => (
            F::DispatchSurface,
            unique_row(
                &world.dispatch_surfaces,
                |row| &row.declaration == owner,
                "declaration-surface query owner has no semantic row",
            )?,
        ),
        (K::FieldSignature, O::Field(owner)) => (
            F::DispatchSurface,
            unique_row(
                &world.dispatch_surfaces,
                |row| {
                    row.declaration == owner.owner
                        && row
                            .fields
                            .iter()
                            .any(|field| field.name == owner.name && field.side == u8::from(owner.side == telos_type_meta::identity::StableDispatchSide::Class))
                },
                "field-signature query owner has no semantic row",
            )?,
        ),
        (K::AttributePublication, O::Declaration(owner)) => (
            F::NominalDeclarationShell,
            unique_row(
                &world.structural_contracts.declaration_shells,
                |row| &row.declaration == owner,
                "attribute-publication query owner has no semantic row",
            )?,
        ),
        (K::TraitHeader | K::TraitSurface, O::Declaration(owner)) => (
            F::TraitSurface,
            unique_row(&world.trait_surfaces, |row| &row.declaration == owner, "trait query owner has no semantic row")?,
        ),
        (K::DataDeclaration, O::Declaration(owner)) => (
            F::DataDeclaration,
            unique_row(
                &world.structural_contracts.data_contracts,
                |row| &row.owner == owner,
                "data query owner has no semantic row",
            )?,
        ),
        (K::EnumDeclaration, O::Declaration(owner)) => (
            F::EnumDeclaration,
            unique_row(
                &world.structural_contracts.enum_contracts,
                |row| &row.owner == owner,
                "enum query owner has no semantic row",
            )?,
        ),
        (K::AssociatedSurface, O::Declaration(owner)) => (
            F::AssociatedSurface,
            unique_row(
                &world.associated_surfaces,
                |row| &row.owner == owner,
                "associated-surface query owner has no semantic row",
            )?,
        ),
        (K::TypeMemberDeclaration, O::TypeMember(owner)) => (
            F::TypeMemberDeclaration,
            unique_row(
                &world.type_member_declarations,
                |row| {
                    row.owner == owner.owner
                        && match &row.selector {
                            telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Named { name } => name.as_str() == owner.selector.as_ref(),
                            telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Subscript => owner.selector.as_ref() == "[]",
                            telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Any => false,
                        }
                },
                "type-member query owner has no semantic row",
            )?,
        ),
        (K::ModuleStaticBindingCatalog | K::ModuleStaticBindings, O::Module(owner)) => (
            F::ModuleStaticBindings,
            unique_row(
                &world.module_static_bindings,
                |row| &row.module == owner,
                "module static-binding query owner has no semantic row",
            )?,
        ),
        _ => return Err(referential("query root has no exact typed semantic product reference")),
    };
    if !product_family_is_valid_for_query_kind(key.kind, family) {
        return Err(referential("query root has no compatible physical product family"));
    }
    Ok(QueryProductRefV3 { family, row_index })
}

#[cfg(test)]
mod callable_analysis_status_tests {
    use super::*;

    #[test]
    fn static_budget_dimensions_export_with_distinct_wire_kinds() {
        use crate::types::outcome::{BudgetKind, BudgetReport};
        use telos_compiler_artifact::semantic::world::CallableBudgetKindV1 as PortableKind;

        for (kind, portable_kind) in [
            (BudgetKind::StaticFuel, PortableKind::StaticFuel),
            (BudgetKind::StaticSemanticBytes, PortableKind::StaticSemanticBytes),
            (BudgetKind::StaticCallDepth, PortableKind::StaticCallDepth),
        ] {
            let report = BudgetReport::new(kind, 64, 65);
            let portable = export_binding_budget(&report);
            assert_eq!(portable.kind, portable_kind);
            assert_eq!((portable.limit, portable.used), (64, 65));
        }
    }

    #[test]
    fn module_phase_summary_covers_callable_observations_without_losing_runtime_joins() {
        use telos_compiler_artifact::semantic::world::{DependencyPhaseV1 as Phase, ImportPhaseSummaryV1};

        let runtime = ImportPhaseSummaryV1 {
            phase: Phase::Runtime,
            observed: true,
        };
        let interface = ImportPhaseSummaryV1 {
            phase: Phase::InterfaceOnly,
            observed: true,
        };
        let unused_runtime = ImportPhaseSummaryV1 {
            phase: Phase::Runtime,
            observed: false,
        };

        assert!(module_phase_covers_callable_observation(&runtime, &Phase::Runtime));
        assert!(module_phase_covers_callable_observation(&runtime, &Phase::InterfaceOnly));
        assert!(module_phase_covers_callable_observation(&interface, &Phase::InterfaceOnly));
        assert!(!module_phase_covers_callable_observation(&interface, &Phase::Runtime));
        assert!(!module_phase_covers_callable_observation(&unused_runtime, &Phase::Runtime));
    }

    #[test]
    fn callable_analysis_status_requires_exact_portable_disposition() {
        use crate::checker::analysis::CallableAnalysisStatus as Status;
        use telos_compiler_artifact::semantic::world::CallableAnalysisStatusV1 as PortableStatus;

        assert_eq!(export_callable_analysis_status(Status::Complete).unwrap(), PortableStatus::Complete);
        assert_eq!(export_callable_analysis_status(Status::Partial).unwrap(), PortableStatus::Partial);
        assert_eq!(export_callable_analysis_status(Status::Blocked).unwrap(), PortableStatus::Blocked);
        assert_eq!(export_callable_analysis_status(Status::Cancelled).unwrap(), PortableStatus::Cancelled);
        assert_eq!(export_callable_analysis_status(Status::BudgetExceeded).unwrap(), PortableStatus::BudgetExceeded);
        assert!(export_callable_analysis_status(Status::InternalFailure(crate::identity::InternalSemanticIncidentId(7))).is_err());
    }

    #[test]
    fn callable_analysis_record_preserves_status_termination_and_constructor_target() {
        use crate::checker::analysis::{BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, ConstructorSuperCallResolution, FlowStateSummary};
        use crate::identity::{CallableId, DispatchSide};
        use crate::signature::ReturnContractValidation;
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;
        use telos_compiler_artifact::semantic::world::{CallableAnalysisStatusV1 as PortableStatus, CallableExpressionStatusV1 as ExpressionStatus};

        let owner = crate::identity::DeclarationId::new(
            crate::identity::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
                telos_modules::ModuleComponent::from_identifier("artifact_callable").unwrap(),
            ])),
            "Owner".into(),
        );
        let callable = CallableId::method(owner.clone(), Selector::getter("factory").unwrap(), DispatchSide::Class);
        let initializer = CallableId::method(owner.clone(), Selector::getter("initialize").unwrap(), DispatchSide::Instance);
        let mut analysis = CallableAnalysis {
            type_tests: Default::default(),
            existential_coercions: Default::default(),
            unreachable_statements: Default::default(),
            proof_predicates: Default::default(),
            static_applications: Default::default(),
            callable: callable.clone(),
            body_source_owner: None,
            body_range: SourceRange::default(),
            expressions: Default::default(),
            bindings: Default::default(),
            binding_origins: Default::default(),
            for_iteration_lanes: std::sync::Arc::new(Default::default()),
            checked_case_result_bindings: std::sync::Arc::new(Default::default()),
            positional_expansions: std::sync::Arc::new(Default::default()),
            known_invalid_positional_expansions: std::sync::Arc::new(Default::default()),
            sequence_literals: std::sync::Arc::new(Default::default()),
            tuple_constructions: std::sync::Arc::new(Default::default()),
            associated_resolutions: std::sync::Arc::new(Default::default()),
            callable_reference_resolutions: std::sync::Arc::new(Default::default()),
            family_applications: std::sync::Arc::new(Default::default()),
            match_resolutions: std::sync::Arc::new(Default::default()),
            pattern_site_resolutions: std::sync::Arc::new(Default::default()),
            match_test_resolutions: std::sync::Arc::new(Default::default()),
            local_proof_graph: std::sync::Arc::new(Default::default()),
            flow_graph: std::sync::Arc::new(crate::checker::flow::graph::FlowGraph::default()),
            entry_flow: FlowStateSummary::default(),
            exits: BodyExitFacts {
                normal_returns: Vec::new(),
                throws: Vec::new(),
                unreachable: true,
            },
            return_validation: ReturnContractValidation::NotApplicable,
            diagnostics: std::sync::Arc::from([]),
            internal_incidents: std::sync::Arc::from([]),
            explanations: std::sync::Arc::new(crate::explain::ExplanationArena::default()),
            return_explanation: None,
            dependencies: std::sync::Arc::from([]),
            semantic_dependencies: std::sync::Arc::from([]),
            constructor_super_initializer: Some(ConstructorSuperCallResolution {
                call_range: SourceRange { start: 7, end: 9 },
                initializer: initializer.clone(),
            }),
            dependency_fingerprint: crate::db::ProductFingerprint::new(123),
            status: CallableAnalysisStatus::Blocked,
            observed_import_phases: std::sync::Arc::new(Default::default()),
        };
        analysis.body_source_owner = Some(crate::identity::SourceOwner::Module(callable.module().clone()));

        let expression_a = crate::identity::ExpressionId::new(crate::identity::BodyId(8), crate::identity::LocalExpressionId(7));
        let expression_b = crate::identity::ExpressionId::new(crate::identity::BodyId(8), crate::identity::LocalExpressionId(2));
        analysis
            .expressions
            .insert_source(
                expression_a,
                crate::checker::analysis::ExpressionAnalysis::ready(
                    expression_a,
                    SourceRange { start: 20, end: 21 },
                    crate::types::evidence::TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
                ),
            )
            .unwrap();
        analysis
            .expressions
            .insert_source(
                expression_b,
                crate::checker::analysis::ExpressionAnalysis::ready(
                    expression_b,
                    SourceRange { start: 20, end: 21 },
                    crate::types::evidence::TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
                ),
            )
            .unwrap();
        let binding = crate::identity::BindingId(19);
        analysis
            .bindings
            .insert_source(
                binding,
                crate::checker::analysis::BindingState::new(
                    binding,
                    "local",
                    SourceRange { start: 30, end: 35 },
                    None,
                    crate::types::evidence::TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
                    true,
                ),
            )
            .unwrap();
        analysis
            .binding_origins
            .insert_source(binding, crate::checker::analysis::CallableBindingOrigin::BodyLocal)
            .unwrap();
        let pattern_site_a = crate::match_semantics::PatternSiteKey::new(crate::match_semantics::PatternSiteKind::IfLet, SourceRange { start: 40, end: 45 });
        let pattern_site_b = crate::match_semantics::PatternSiteKey::new(crate::match_semantics::PatternSiteKind::IfLet, SourceRange { start: 50, end: 55 });
        let mut pattern_sites = crate::match_semantics::PatternSiteResolutionIndex::default();
        for (key, range) in [
            (pattern_site_b, SourceRange { start: 50, end: 55 }),
            (pattern_site_a, SourceRange { start: 40, end: 45 }),
        ] {
            pattern_sites
                .insert_source(
                    key,
                    crate::match_semantics::PatternSiteResolution {
                        kind: key.kind,
                        range,
                        subject: crate::types::evidence::TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
                        pattern: crate::match_semantics::PatternResolution::Wildcard,
                        bindings: Box::default(),
                        proof: Default::default(),
                        dynamic_checked_boundary: false,
                        negative_refinement: None,
                        usefulness: crate::match_semantics::PatternUsefulness::Useful,
                    },
                )
                .unwrap();
        }
        analysis.pattern_site_resolutions = std::sync::Arc::new(pattern_sites);

        let mut store = crate::types::store::TypeStore::new();
        let parameter = store.intern_type_parameter(crate::types::parameter::TypeParameterData::new(
            crate::types::parameter::TypeParameterOwner::Callable(callable.clone()),
            0,
            "T",
            crate::types::id::KindId::TYPE,
        ));
        let blocked_subject = store.nominal_type(crate::identity::DeclarationId::new(callable.module().clone(), "BlockedSubject".into()));
        let blocked_argument = store.nominal_type(crate::identity::DeclarationId::new(callable.module().clone(), "BlockedArgument".into()));
        let call_expression = analysis.expressions.get_source_mut(&expression_a).unwrap().unwrap();
        call_expression.callable = Some(callable.clone());
        call_expression.knowledge = crate::types::evidence::TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::ExplicitEscape);
        call_expression.binding_read = Some(binding);
        call_expression.binding_write = Some(binding);
        call_expression.binding_read_safety = Some(crate::checker::flow::BindingReadSafety::RuntimeCheckRequired);
        let conditional_impl = crate::identity::ImplId::new(callable.module().clone(), crate::identity::ImplLocalId(4));
        call_expression.conditional_dispatch = Some(crate::dispatch::ConditionalDispatchSelection {
            impl_id: conditional_impl.clone(),
            callable: callable.clone(),
            declaring_owner: owner.clone(),
            side: DispatchSide::Class,
        });
        call_expression.status = crate::checker::analysis::AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnavailableSemanticOwner(Box::new(
            crate::db::QueryKey::GenericConformance(crate::generic_evidence::GenericConformanceKey::new(
                crate::types::parameter::TypeTerm::Canonical(blocked_subject),
                crate::traits::TraitRef::new(
                    crate::identity::DeclarationId::new(callable.module().clone(), "BlockedTrait".into()),
                    vec![blocked_argument].into_boxed_slice(),
                ),
            )),
        )));
        call_expression.call_specialization = Some(crate::checker::analysis::CallSpecialization {
            callable: callable.clone(),
            bindings: Box::new([(parameter, crate::types::store::StaticArgument::DynamicType)]),
            conformances: Box::default(),
        });
        let artifact_identity_projects_2 = telos_modules::ProjectUniverse::new();
        let mut types = crate::types::store::artifact::TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_2),
        );
        super::super::roots::register_callable_analysis_roots(&mut types, &analysis, &store).unwrap();
        types.close_graph(&store, &ValidationLimits::default()).unwrap();
        let artifact_identity_projects_3 = telos_modules::ProjectUniverse::new();
        let mut parameter_only = crate::types::store::artifact::TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_3),
        );
        let parameter_only_lineage = parameter_only.expected_lineage();
        for (product_subkey, ty) in [(100, blocked_subject), (101, blocked_argument)] {
            parameter_only
                .register_type_root(
                    parameter_only_lineage,
                    telos_compiler_artifact::semantic::type_store::CanonicalTypeRootKey {
                        family_tag: telos_compiler_artifact::semantic::type_store::CanonicalRootFamilyTag::CallableAnalysis,
                        owner: telos_compiler_artifact::semantic::type_store::StableOwnerRef::Callable(to_stable_callable_with_context(
                            &callable,
                            parameter_only.identity_context(),
                        )),
                        product_subkey,
                    },
                    ty,
                )
                .unwrap();
        }
        parameter_only
            .register_parameter_root(
                parameter_only_lineage,
                telos_compiler_artifact::semantic::type_store::CanonicalTypeRootKey {
                    family_tag: telos_compiler_artifact::semantic::type_store::CanonicalRootFamilyTag::CallableAnalysis,
                    owner: telos_compiler_artifact::semantic::type_store::StableOwnerRef::Callable(to_stable_callable_with_context(
                        &callable,
                        parameter_only.identity_context(),
                    )),
                    product_subkey: 102,
                },
                parameter,
            )
            .unwrap();
        parameter_only.close_graph(&store, &ValidationLimits::default()).unwrap();
        assert_eq!(
            types.project_graph(&store, &ValidationLimits::default()).unwrap(),
            parameter_only.project_graph(&store, &ValidationLimits::default()).unwrap(),
            "the blocked query owner roots its types, while Dynamic adds no further proper-type root"
        );

        let ordinal_projects = telos_modules::ProjectUniverse::new();
        let ordinal_identity = crate::metadata::stable_identity::StableIdentityContext::new(&ordinal_projects);
        let ordinals = CallableAnalysisOrdinalMap::new(&callable, &analysis, &ordinal_identity).expect("well-formed body owner map");
        assert_eq!(ordinals.owner, to_stable_callable_with_context(&callable, &ordinal_identity));
        assert_eq!(ordinals.expressions.get(&expression_b), Some(&0));
        assert_eq!(ordinals.expressions.get(&expression_a), Some(&1));
        assert_eq!(ordinals.bindings.get(&binding), Some(&0));
        assert_eq!(ordinals.pattern_sites.get(&pattern_site_a), Some(&0));
        assert_eq!(ordinals.pattern_sites.get(&pattern_site_b), Some(&1));

        let mut allocation_history_permuted = analysis.clone();
        allocation_history_permuted.expressions = analysis.expressions.iter().rev().map(|(id, expression)| (*id, expression.clone())).collect();
        allocation_history_permuted.pattern_site_resolutions = std::sync::Arc::new(
            analysis
                .pattern_site_resolutions
                .iter()
                .rev()
                .map(|(key, resolution)| (*key, resolution.clone()))
                .collect(),
        );
        let permuted_ordinals = CallableAnalysisOrdinalMap::new(&callable, &allocation_history_permuted, &ordinal_identity)
            .expect("reordered insertion history keeps the same callable-local coordinate map");
        assert_eq!(permuted_ordinals.expressions, ordinals.expressions);
        assert_eq!(permuted_ordinals.bindings, ordinals.bindings);
        assert_eq!(permuted_ordinals.flow_nodes, ordinals.flow_nodes);
        assert_eq!(permuted_ordinals.flow_edges, ordinals.flow_edges);
        assert_eq!(permuted_ordinals.explanations, ordinals.explanations);
        assert_eq!(permuted_ordinals.diagnostic_causes, ordinals.diagnostic_causes);
        assert_eq!(permuted_ordinals.pattern_sites, ordinals.pattern_sites);

        let other_callable = CallableId::method(owner.clone(), Selector::getter("other").unwrap(), DispatchSide::Class);
        assert!(
            CallableAnalysisOrdinalMap::new(&other_callable, &analysis, &ordinal_identity).is_err(),
            "an owner cannot reuse another callable's ordinal context"
        );
        let mut other_analysis = analysis.clone();
        other_analysis.callable = other_callable.clone();
        let other_ordinals =
            CallableAnalysisOrdinalMap::new(&other_callable, &other_analysis, &ordinal_identity).expect("other callable has its own local coordinate space");
        assert_eq!(other_ordinals.expressions.get(&expression_b), Some(&0));
        assert_ne!(ordinals.owner, other_ordinals.owner);

        let mut unowned_call = analysis.clone();
        unowned_call.expressions.get_source_mut(&expression_a).unwrap().unwrap().call = Some(crate::identity::CallResolutionId(4));
        assert!(CallableAnalysisOrdinalMap::new(&callable, &unowned_call, &ordinal_identity).is_err());

        let mut unowned_predicate = analysis.clone();
        let mut flow = crate::checker::flow::graph::FlowGraph::new();
        let entry = flow.add_node(crate::checker::flow::graph::FlowNodeKind::Entry, SourceRange::default()).unwrap();
        let exit = flow.add_node(crate::checker::flow::graph::FlowNodeKind::Exit, SourceRange::default()).unwrap();
        flow.try_set_entry(Some(entry)).unwrap();
        flow.try_push_exit(exit).unwrap();
        flow.add_edge_with_kind(
            entry,
            exit,
            crate::checker::flow::graph::FlowEdgeKind::Normal,
            Some(crate::identity::PredicateId(4)),
        )
        .unwrap();
        unowned_predicate.flow_graph = std::sync::Arc::new(flow);
        assert!(CallableAnalysisOrdinalMap::new(&callable, &unowned_predicate, &ordinal_identity).is_err());

        let binding_source_authorities = std::collections::BTreeMap::from([(
            binding,
            CallableBindingSourceAuthority::Source {
                site: crate::identity::SourceSiteId {
                    owner: crate::identity::SourceOwner::Module(callable.module().clone()),
                    local: crate::identity::SourceSiteLocalId(3),
                },
                range: SourceRange { start: 30, end: 35 },
            },
        )]);
        let compiler_key = crate::generic_evidence::GenericConformanceKey::new(
            crate::types::parameter::TypeTerm::Canonical(blocked_subject),
            crate::traits::TraitRef::new(
                crate::identity::DeclarationId::new(callable.module().clone(), "CompilerTrait".into()),
                vec![blocked_argument].into_boxed_slice(),
            ),
        );
        let forwarded_callee_key = crate::generic_evidence::GenericConformanceKey::new(
            crate::types::parameter::TypeTerm::Canonical(blocked_argument),
            crate::traits::TraitRef::new(
                crate::identity::DeclarationId::new(callable.module().clone(), "ForwardedTrait".into()),
                Vec::new(),
            ),
        );
        let forwarded_caller_key = crate::generic_evidence::GenericConformanceKey::new(
            crate::types::parameter::TypeTerm::Canonical(blocked_subject),
            crate::traits::TraitRef::new(crate::identity::DeclarationId::new(callable.module().clone(), "CallerTrait".into()), Vec::new()),
        );
        let call = analysis
            .expressions
            .get_source_mut(&expression_a)
            .unwrap()
            .unwrap()
            .call_specialization
            .as_mut()
            .unwrap();
        call.conformances = vec![
            crate::checker::analysis::GenericCallConformanceBinding {
                callee_conformance: compiler_key.clone(),
                source: crate::checker::analysis::GenericCallConformanceSource::CompilerDerived {
                    evidence: std::sync::Arc::new(crate::generic_evidence::CompilerDerivedConformanceEvidence {
                        key: compiler_key,
                        kind: crate::generic_evidence::CompilerDerivedConformanceKind::OrderedProduct,
                        classification: crate::structural::StructuralClassification::OrderedProduct(crate::structural::OrderedProductForm::Unit),
                    }),
                },
            },
            crate::checker::analysis::GenericCallConformanceBinding {
                callee_conformance: forwarded_callee_key,
                source: crate::checker::analysis::GenericCallConformanceSource::Forwarded {
                    caller_conformance: forwarded_caller_key,
                },
            },
        ]
        .into_boxed_slice();
        let artifact_identity_projects_4 = telos_modules::ProjectUniverse::new();
        let mut types = crate::types::store::artifact::TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_4),
        );
        super::super::roots::register_callable_analysis_roots(&mut types, &analysis, &store).unwrap();
        types.close_graph(&store, &ValidationLimits::default()).unwrap();
        let identity = types.identity_context();
        let record = export_callable_analysis_record(
            &callable,
            &analysis,
            &binding_source_authorities,
            &types,
            &store,
            &DataSemanticTable::default(),
            &ValidationLimits::default(),
        )
        .unwrap();
        assert_eq!(record.status, PortableStatus::Blocked);
        assert_eq!(
            &record.body_source_owner,
            &Some(CallableAnalysisSourceOwnerV1::Module {
                module: to_stable_module_with_context(callable.module(), identity),
            })
        );
        assert!(record.exits_unreachable);
        let constructor_call = record.constructor_super_initializer.unwrap();
        assert_eq!(constructor_call.call_range.start, 7);
        assert_eq!(constructor_call.call_range.end, 9);
        assert_eq!(constructor_call.initializer, to_stable_callable_with_context(&initializer, identity));
        let binding_row = record.bindings.first().expect("portable binding row");
        assert_eq!(binding_row.name, "local");
        assert_eq!(binding_row.range.start, 30);
        assert_eq!(binding_row.range.end, 35);
        assert!(matches!(
            &binding_row.authority,
            CallableBindingAuthorityV1::BodyLocalSource {
                site_owner: CallableAnalysisSourceOwnerV1::Module { module },
                site_local: 3,
                declaration_range: telos_compiler_artifact::module_world::SpanV1 { start: 30, end: 35 },
            } if module == &to_stable_module_with_context(callable.module(), identity)
        ));
        assert_eq!(record.expressions.len(), 2);
        let expression_row = &record.expressions[ordinals.expressions[&expression_a] as usize];
        assert_eq!(expression_row.range.start, 20);
        assert_eq!(expression_row.range.end, 21);
        assert!(matches!(
            &expression_row.knowledge,
            telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Dynamic {
                reason: telos_compiler_artifact::semantic::aggregates::DynamicReasonV1::ExplicitEscape,
            }
        ));
        assert_eq!(expression_row.callable, Some(to_stable_callable_with_context(&callable, identity)));
        assert_eq!(
            expression_row.conditional_dispatch,
            Some(telos_compiler_artifact::semantic::world::ConditionalDispatchSelectionV1 {
                impl_id: to_stable_impl_with_context(&conditional_impl, identity),
                callable: to_stable_callable_with_context(&callable, identity),
                declaring_owner: to_stable_declaration_with_context(&owner, identity),
                side: 1,
            })
        );
        assert_eq!(
            expression_row.binding_read_safety,
            Some(telos_compiler_artifact::semantic::world::CallableBindingReadSafetyV1::RuntimeCheckRequired)
        );
        assert_eq!(expression_row.binding_read, Some(0));
        assert_eq!(expression_row.binding_write, Some(0));
        assert!(matches!(
            &expression_row.status,
            ExpressionStatus::Blocked {
                reason: CallableBlockReasonV1::UnavailableSemanticOwner {
                    owner: telos_compiler_artifact::semantic::world::CallableQueryOwnerV1::GenericConformance {
                        subject: telos_compiler_artifact::semantic::aggregates::TypeTermV1::Canonical { .. },
                        trait_ref: _,
                    }
                }
            }
        ));
        let call = expression_row
            .call_specialization
            .as_ref()
            .expect("expression row owns its call specialization");
        assert_eq!(call.bindings[0].parameter, types.parameter(parameter).unwrap());
        assert!(matches!(
            call.bindings[0].argument,
            telos_compiler_artifact::semantic::type_store::StaticArgumentV1::DynamicType
        ));
        assert_eq!(call.conformances.len(), 2, "conformance binding order and count are preserved");
        assert!(matches!(
            call.conformances[0].source,
            telos_compiler_artifact::semantic::world::CallableGenericCallConformanceSourceV1::CompilerDerived { evidence: 0 }
        ));
        assert!(matches!(
            call.conformances[1].source,
            telos_compiler_artifact::semantic::world::CallableGenericCallConformanceSourceV1::Forwarded { .. }
        ));
        assert_eq!(record.conformance_evidence.len(), 1);
        assert!(matches!(
            record.conformance_evidence[0],
            telos_compiler_artifact::semantic::world::CallableConformanceEvidenceNodeV1::CompilerDerived { .. }
        ));
        let wrong_key = other_callable;
        assert!(
            export_callable_analysis_record(
                &wrong_key,
                &analysis,
                &binding_source_authorities,
                &types,
                &store,
                &DataSemanticTable::default(),
                &ValidationLimits::default()
            )
            .is_err()
        );
    }

    pub(super) fn empty_callable_analysis(callable: crate::identity::CallableId) -> crate::checker::analysis::CallableAnalysis {
        use crate::checker::analysis::{BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, FlowStateSummary};
        use crate::signature::ReturnContractValidation;
        use std::sync::Arc;
        use telos_common::range::SourceRange;

        CallableAnalysis {
            type_tests: Default::default(),
            existential_coercions: Default::default(),
            unreachable_statements: Default::default(),
            proof_predicates: Default::default(),
            static_applications: Default::default(),
            callable,
            body_range: SourceRange::default(),
            body_source_owner: None,
            expressions: Default::default(),
            bindings: Default::default(),
            binding_origins: Default::default(),
            for_iteration_lanes: Arc::new(Default::default()),
            checked_case_result_bindings: Arc::new(Default::default()),
            positional_expansions: Arc::new(Default::default()),
            known_invalid_positional_expansions: Arc::new(Default::default()),
            sequence_literals: Arc::new(Default::default()),
            tuple_constructions: Arc::new(Default::default()),
            match_test_resolutions: Arc::new(Default::default()),
            associated_resolutions: Arc::new(Default::default()),
            callable_reference_resolutions: Arc::new(Default::default()),
            family_applications: Arc::new(Default::default()),
            match_resolutions: Arc::new(Default::default()),
            pattern_site_resolutions: Arc::new(Default::default()),
            local_proof_graph: Arc::new(Default::default()),
            flow_graph: Arc::new(crate::checker::flow::graph::FlowGraph::default()),
            entry_flow: FlowStateSummary::default(),
            exits: BodyExitFacts {
                normal_returns: Vec::new(),
                throws: Vec::new(),
                unreachable: false,
            },
            return_validation: ReturnContractValidation::NotApplicable,
            diagnostics: Arc::from([]),
            internal_incidents: Arc::from([]),
            explanations: Arc::new(crate::explain::ExplanationArena::default()),
            return_explanation: None,
            dependencies: Arc::from([]),
            semantic_dependencies: Arc::from([]),
            constructor_super_initializer: None,
            dependency_fingerprint: crate::db::ProductFingerprint::new(0),
            status: CallableAnalysisStatus::Complete,
            observed_import_phases: Arc::new(Default::default()),
        }
    }

    #[test]
    fn callable_export_rejects_complete_ready_unresolved_name_authority() {
        use crate::checker::analysis::ExpressionAnalysis;
        use crate::identity::{BodyId, DeclarationId, DispatchSide, ExpressionId, LocalExpressionId, ModuleId};
        use crate::types::evidence::{TypeKnowledge, UnknownReason};
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;

        let owner = DeclarationId::new(ModuleId::universe_root(), "F02ExportOwner".into());
        let callable = crate::identity::CallableId::method(owner, Selector::method("run", []).expect("run selector"), DispatchSide::Class);
        let mut analysis = empty_callable_analysis(callable.clone());
        let expression = ExpressionId::new(BodyId(91), LocalExpressionId(1));
        analysis
            .expressions
            .insert_source(
                expression,
                ExpressionAnalysis::ready(
                    expression,
                    SourceRange { start: 4, end: 11 },
                    TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into())),
                ),
            )
            .expect("source analysis is mutable");

        let store = TypeStore::new();
        let projects = telos_modules::ProjectUniverse::new();
        let types = TypeExportContext::new(&store, crate::metadata::stable_identity::StableIdentityContext::new(&projects));
        let result = export_callable_analysis_record(
            &callable,
            &analysis,
            &std::collections::BTreeMap::new(),
            &types,
            &store,
            &DataSemanticTable::default(),
            &ValidationLimits::default(),
        );
        assert!(result.is_err(), "complete export must reject ready unresolved authority");
    }

    #[test]
    fn callable_owner_graph_round_trips_with_local_relocation() {
        use crate::checker::analysis::{ExpressionAnalysis, SemanticDependency};
        use crate::diagnostic::{DiagnosticCode, ExplanationRef, SemanticDiagnostic};
        use crate::explain::node::{DerivationRule, EvidenceRef, ExplanationStep};
        use crate::identity::{BodyId, CallableId, DeclarationId, DiagnosticCauseId, DispatchSide, ExpressionId, LocalExpressionId, ModuleId};
        use std::sync::Arc;
        use telos_common::{range::SourceRange, selector::Selector};
        let limits = ValidationLimits::default();
        let owner = DeclarationId::new(
            ModuleId::universe(telos_modules::ModulePath::from_components(vec![
                telos_modules::ModuleComponent::from_identifier("owner_graph").unwrap(),
            ])),
            "Owner".into(),
        );
        let callable = CallableId::method(owner.clone(), Selector::getter("value").unwrap(), DispatchSide::Instance);
        let mut source = empty_callable_analysis(callable.clone());
        let mut store = crate::types::store::TypeStore::new();
        let ty = store.nominal_type(owner.clone());
        let expression = ExpressionId::new(BodyId(73), LocalExpressionId(19));
        source
            .expressions
            .insert_source(
                expression,
                ExpressionAnalysis::ready(expression, SourceRange::default(), TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)),
            )
            .unwrap();
        let mut arena = crate::explain::ExplanationArena::new();
        let cause = DiagnosticCauseId(91);
        let first = arena
            .alloc_full(
                ExplanationStep::Literal { expression, ty },
                DerivationRule::LiteralSynthesis,
                EvidenceStatus::Established,
                EvidenceOrigin::Syntax,
                vec![EvidenceRef::TypeId(ty), EvidenceRef::Suppressed { cause }],
                vec![],
            )
            .unwrap();
        let last = arena
            .alloc_full(
                ExplanationStep::ProductComponent {
                    source: first,
                    index: 3,
                    result: TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence),
                },
                DerivationRule::ProductDecomposition,
                EvidenceStatus::Assumed,
                EvidenceOrigin::PatternDecomposition,
                vec![],
                vec![first],
            )
            .unwrap();
        source.expressions.get_source_mut(&expression).unwrap().unwrap().explanation = Some(first);
        source.explanations = Arc::new(arena);
        source.return_explanation = Some(last);
        source.dependencies = Arc::from([callable.clone()]);
        source.semantic_dependencies = Arc::from([
            SemanticDependency::DeclarationShell(owner),
            SemanticDependency::CallableDeclarationContract(callable.clone()),
            SemanticDependency::CallableSignature(callable.clone()),
        ]);
        source.diagnostics = Arc::from([SemanticDiagnostic::error_in(
            callable.module().clone(),
            DiagnosticCode::TypeMismatch,
            "graph diagnostic",
            SourceRange::default(),
        )
        .with_root_cause(cause)
        .with_explanation(ExplanationRef::new(callable.clone(), first))]);
        let artifact_identity_projects_5 = telos_modules::ProjectUniverse::new();
        let mut types = TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_5),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut types, &source, &store).unwrap();
        types.close_graph(&store, &limits).unwrap();
        let portable_record =
            export_callable_analysis_record(&callable, &source, &BTreeMap::new(), &types, &store, &DataSemanticTable::default(), &limits).unwrap();
        assert_eq!(portable_record.diagnostic_cause_count, 1);
        assert_eq!(portable_record.diagnostics[0].root_cause, Some(0));
        let record =
            telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(portable_record.clone(), Vec::new());
        let graph = types.project_graph(&store, &limits).unwrap();
        let (imported_store, relocation) = crate::types::store::TypeStore::import_type_graph(&graph, &limits).unwrap();
        let mut budget = telos_type_meta::allocation::AllocationBudget::new(1 << 20);
        let (table, _) = crate::artifact::import::import_callable_analysis_records(
            std::slice::from_ref(&record),
            &relocation,
            &imported_store,
            &[],
            None,
            &BTreeMap::new(),
            None,
            &limits,
            &mut budget,
        )
        .unwrap();
        let imported = table.get(&callable).unwrap();
        assert!(imported.explanations.is_frozen());
        assert_eq!(imported.explanations.len(), 2);
        assert_eq!(imported.return_explanation, Some(crate::identity::ExplanationId(1)));
        assert_eq!(imported.diagnostics[0].root_cause, Some(DiagnosticCauseId(0)));
        assert_eq!(imported.dependencies, source.dependencies);
        assert_eq!(imported.semantic_dependencies, source.semantic_dependencies);
        assert_eq!(
            imported.dependency_fingerprint,
            crate::db::fingerprint::callable_body_product_fingerprint(imported, &store)
        );
        let artifact_identity_projects_6 = telos_modules::ProjectUniverse::new();
        let mut imported_types = TypeExportContext::new(
            &imported_store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_6),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut imported_types, imported, &imported_store).unwrap();
        imported_types.close_graph(&imported_store, &limits).unwrap();
        let reexported = export_callable_analysis_record(
            &callable,
            imported,
            &BTreeMap::new(),
            &imported_types,
            &store,
            &DataSemanticTable::default(),
            &limits,
        )
        .unwrap();
        assert_eq!(
            portable_record, reexported,
            "complete portable authority must survive fresh-store and local-ID relocation"
        );
    }

    #[test]
    fn callable_analysis_record_preserves_expression_denotations() {
        use crate::checker::analysis::ExpressionAnalysis;
        use crate::identity::{BodyId, CallableId, DeclarationId, DispatchSide, ExpressionId, LocalExpressionId, ModuleId};
        use crate::types::denotation::SemanticDenotation;
        use crate::types::evidence::{TypeKnowledge, UnknownReason};
        use crate::types::store::TypeStore;
        use crate::types::store::artifact::TypeExportContext;
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;

        let owner = DeclarationId::new(ModuleId::universe_root(), "DenotationOwner".into());
        let callable = CallableId::method(owner.clone(), Selector::getter("factory").unwrap(), DispatchSide::Class);
        let expression_id = ExpressionId::new(BodyId(11), LocalExpressionId(4));
        let mut source = empty_callable_analysis(callable.clone());
        source
            .expressions
            .insert_source(
                expression_id,
                ExpressionAnalysis::ready(
                    expression_id,
                    SourceRange { start: 9, end: 13 },
                    TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence),
                ),
            )
            .unwrap();
        let mut denoted = source.clone();
        let denotation_owner = DeclarationId::new(owner.module.clone(), "DenotationOnly".into());
        let mut store = TypeStore::new();
        let denotation_type = store.nominal_type(denotation_owner);
        denoted.expressions.get_source_mut(&expression_id).unwrap().unwrap().denotation = Some(SemanticDenotation::TypeForm(denotation_type));

        let artifact_identity_projects_7 = telos_modules::ProjectUniverse::new();
        let mut types = TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_7),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut types, &denoted, &store).unwrap();
        types.close_graph(&store, &ValidationLimits::default()).unwrap();
        let empty_record = export_callable_analysis_record(
            &callable,
            &source,
            &BTreeMap::new(),
            &types,
            &store,
            &DataSemanticTable::default(),
            &ValidationLimits::default(),
        )
        .unwrap();
        let denoted_record = export_callable_analysis_record(
            &callable,
            &denoted,
            &BTreeMap::new(),
            &types,
            &store,
            &DataSemanticTable::default(),
            &ValidationLimits::default(),
        )
        .unwrap();

        assert_ne!(
            empty_record, denoted_record,
            "a denotation is owned expression data and must be represented in the callable-analysis record"
        );
    }

    #[test]
    fn callable_analysis_record_preserves_static_and_dynamic_family_applications() {
        use crate::checker::analysis::ExpressionAnalysis;
        use crate::checker::associated::{FamilyApplicationCandidate, FamilyApplicationKind, FamilyApplicationResolution, FamilyApplicationSelection};
        use crate::identity::{BodyId, CallableId, DeclarationId, DispatchSide, ExpressionId, InvocationTargetId, LocalExpressionId, ModuleId};
        use crate::types::evidence::{TypeKnowledge, UnknownReason};
        use crate::types::family::FamilyOperationShape;
        use std::sync::Arc;
        use telos_common::selector::{Selector, SelectorSlot};

        let owner = DeclarationId::new(ModuleId::universe_root(), "FamilyApplicationOwner".into());
        let callable = CallableId::method(owner.clone(), Selector::getter("apply").unwrap(), DispatchSide::Instance);
        let mut source = empty_callable_analysis(callable.clone());
        let mut store = crate::types::store::TypeStore::new();
        let family_type = store.nominal_type(owner);
        let result_type = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "FamilyResult".into()));
        let target = InvocationTargetId::behavioral(callable.clone());
        let selections = [
            FamilyApplicationSelection::Static {
                operation: FamilyOperationShape::getter(),
                target: Some(target.clone()),
                callable_type: family_type,
                result_type,
            },
            FamilyApplicationSelection::Static {
                operation: FamilyOperationShape::setter(),
                target: None,
                callable_type: family_type,
                result_type,
            },
            FamilyApplicationSelection::Dynamic {
                candidates: vec![
                    FamilyApplicationCandidate {
                        operation: FamilyOperationShape::method(vec![SelectorSlot::Positional]),
                        target: None,
                        callable_type: family_type,
                    },
                    FamilyApplicationCandidate {
                        operation: FamilyOperationShape::getter(),
                        target: Some(target),
                        callable_type: result_type,
                    },
                ]
                .into_boxed_slice(),
                result_type: Some(result_type),
            },
            FamilyApplicationSelection::Dynamic {
                candidates: Box::default(),
                result_type: None,
            },
        ];
        let mut families = crate::checker::associated::FamilyApplicationResolutionIndex::new();
        for (index, selection) in selections.into_iter().enumerate() {
            let id = ExpressionId::new(BodyId(71), LocalExpressionId((index * 3 + 5) as u32));
            source
                .expressions
                .insert_source(
                    id,
                    ExpressionAnalysis::ready(
                        id,
                        telos_common::range::SourceRange { start: index, end: index + 1 },
                        TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence),
                    ),
                )
                .unwrap();
            families
                .insert_source(
                    id,
                    FamilyApplicationResolution {
                        family_type,
                        kind: if index % 2 == 0 {
                            FamilyApplicationKind::Associated
                        } else {
                            FamilyApplicationKind::Behavioral
                        },
                        selector: match index {
                            0 => Some(Selector::getter("apply").unwrap()),
                            1 => Some(Selector::setter("apply").unwrap()),
                            _ => None,
                        },
                        selection,
                    },
                )
                .unwrap();
        }
        source.family_applications = Arc::new(families);
        let artifact_identity_projects_8 = telos_modules::ProjectUniverse::new();
        let mut types = crate::types::store::artifact::TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_8),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut types, &source, &store).unwrap();
        types.close_graph(&store, &ValidationLimits::default()).unwrap();
        let record = telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(
            export_callable_analysis_record(
                &callable,
                &source,
                &BTreeMap::new(),
                &types,
                &store,
                &DataSemanticTable::default(),
                &ValidationLimits::default(),
            )
            .expect("checked family applications must have portable owner rows"),
            Vec::new(),
        );
        let graph = types.project_graph(&store, &ValidationLimits::default()).unwrap();
        let (_fresh_store, relocation) = crate::types::store::TypeStore::import_type_graph(&graph, &ValidationLimits::default()).unwrap();
        let mut budget = telos_type_meta::allocation::AllocationBudget::new(1 << 20);
        let restored = crate::artifact::import::import_callable_family_applications(&record, BodyId(0), &relocation, &mut budget).unwrap();
        assert!(restored.is_frozen());
        assert_eq!(restored.len(), source.family_applications.len());
        for (index, ((id, restored), source)) in restored.iter().zip(source.family_applications.values()).enumerate() {
            assert_eq!(*id, ExpressionId::new(BodyId(0), LocalExpressionId(index as u32)));
            assert_eq!(restored.family_type, relocation.ty(types.ty(source.family_type).unwrap()).unwrap());
            assert_eq!(restored.kind, source.kind);
            assert_eq!(restored.selector, source.selector);
            match (&restored.selection, &source.selection) {
                (
                    FamilyApplicationSelection::Static {
                        operation,
                        target,
                        callable_type,
                        result_type,
                    },
                    FamilyApplicationSelection::Static {
                        operation: expected_operation,
                        target: expected_target,
                        callable_type: expected_callable,
                        result_type: expected_result,
                    },
                ) => {
                    assert_eq!(operation, expected_operation);
                    assert_eq!(target, expected_target);
                    assert_eq!(*callable_type, relocation.ty(types.ty(*expected_callable).unwrap()).unwrap());
                    assert_eq!(*result_type, relocation.ty(types.ty(*expected_result).unwrap()).unwrap());
                }
                (
                    FamilyApplicationSelection::Dynamic { candidates, result_type },
                    FamilyApplicationSelection::Dynamic {
                        candidates: expected_candidates,
                        result_type: expected_result,
                    },
                ) => {
                    assert_eq!(*result_type, expected_result.map(|ty| relocation.ty(types.ty(ty).unwrap()).unwrap()));
                    assert_eq!(candidates.len(), expected_candidates.len());
                    for (candidate, expected) in candidates.iter().zip(expected_candidates.iter()) {
                        assert_eq!(candidate.operation, expected.operation);
                        assert_eq!(candidate.target, expected.target);
                        assert_eq!(candidate.callable_type, relocation.ty(types.ty(expected.callable_type).unwrap()).unwrap());
                    }
                }
                _ => panic!("family application changed selection kind"),
            }
        }
        let requested = budget.requested();
        for capacity in [requested, requested - 1] {
            let mut limited = telos_type_meta::allocation::AllocationBudget::new(capacity);
            let result = crate::artifact::import::import_callable_family_applications(&record, BodyId(0), &relocation, &mut limited);
            assert_eq!(result.is_ok(), capacity == requested);
            assert_eq!(limited.requested(), if capacity == requested { requested } else { 0 });
        }
        let mut malformed = record;
        malformed.family_applications.last_mut().unwrap().expression = u32::MAX;
        let mut rejected = telos_type_meta::allocation::AllocationBudget::new(1 << 20);
        assert!(crate::artifact::import::import_callable_family_applications(&malformed, BodyId(0), &relocation, &mut rejected).is_err());
        assert_eq!(rejected.requested(), 0);
    }

    #[test]
    fn callable_analysis_record_preserves_positional_expansion_authority() {
        use crate::checker::analysis::{
            ExpressionAnalysis, ForIterationRequirementResolution, KnownInvalidPositionalExpansion, PositionalExpansionIterationResolution,
        };
        use crate::identity::{BodyId, CallableId, DeclarationId, DispatchSide, ExpressionId, LocalExpressionId, ModuleId};
        use crate::types::evidence::{TypeKnowledge, UnknownReason};
        use std::sync::Arc;
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;

        let owner = DeclarationId::new(ModuleId::universe_root(), "ExpansionOwner".into());
        let callable = CallableId::method(owner.clone(), Selector::getter("expand").unwrap(), DispatchSide::Instance);
        let requirement = crate::traits::TraitRequirementId {
            owner: owner.clone(),
            selector: callable.selector.clone(),
            side: callable.side,
        };
        let signature = crate::signature::CallableSemanticSignature {
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
            callable: callable.clone(),
            owner: owner.clone(),
            side: callable.side,
            selector: callable.selector.clone(),
            generics: None,
            parameters: Box::default(),
            declared_return: crate::declaration_type::DeclaredTypeFact::unknown(UnknownReason::NoTypeEvidence),
            return_validation: crate::signature::ReturnContractValidation::NotApplicable,
            inferred_return: None,
            source: None,
            implementation: telos_common::modifier::ImplementationKind::Telos,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
        };
        let mut source = empty_callable_analysis(callable.clone());
        let mut store = crate::types::store::TypeStore::new();
        let source_type = store.nominal_type(owner);
        let item_type = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "ExpansionItem".into()));
        let iterator_type = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "ExpansionIterator".into()));
        let conformance = crate::generic_evidence::GenericConformanceKey::new(
            crate::types::parameter::TypeTerm::Canonical(iterator_type),
            crate::traits::TraitRef::new(requirement.owner.clone(), Box::default()),
        );
        let evidence =
            crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(Arc::new(crate::generic_evidence::CompilerDerivedConformanceEvidence {
                key: conformance.clone(),
                kind: crate::generic_evidence::CompilerDerivedConformanceKind::OrderedProduct,
                classification: crate::structural::StructuralClassification::OrderedProduct(crate::structural::OrderedProductForm::Tuple),
            }));
        let ids = [
            ExpressionId::new(BodyId(91), LocalExpressionId(7)),
            ExpressionId::new(BodyId(91), LocalExpressionId(13)),
        ];
        for (index, id) in ids.into_iter().enumerate() {
            source
                .expressions
                .insert_source(
                    id,
                    ExpressionAnalysis::ready(
                        id,
                        SourceRange { start: index, end: index + 1 },
                        TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence),
                    ),
                )
                .unwrap();
        }
        let mut expansions = crate::checker::analysis::PositionalExpansionIterationResolutionIndex::new();
        expansions
            .insert_source(
                ids[0],
                PositionalExpansionIterationResolution {
                    source_expression: ids[0],
                    source_range: SourceRange { start: 1, end: 4 },
                    source_type,
                    item_type,
                    iterator_type,
                    iterator: ForIterationRequirementResolution::AbstractRequirement {
                        requirement: requirement.clone(),
                        signature: signature.clone(),
                    },
                    next: ForIterationRequirementResolution::Evidence {
                        conformance,
                        evidence,
                        requirement,
                        signature,
                    },
                },
            )
            .unwrap();
        source.positional_expansions = Arc::new(expansions);
        let mut invalid = crate::checker::analysis::KnownInvalidPositionalExpansionIndex::new();
        invalid
            .insert_source(
                ids[1],
                KnownInvalidPositionalExpansion {
                    source_expression: ids[1],
                    source_range: SourceRange { start: 4, end: 7 },
                    source_type,
                },
            )
            .unwrap();
        source.known_invalid_positional_expansions = Arc::new(invalid);
        let artifact_identity_projects_9 = telos_modules::ProjectUniverse::new();
        let mut types = crate::types::store::artifact::TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_9),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut types, &source, &store).unwrap();
        types.close_graph(&store, &ValidationLimits::default()).unwrap();
        let mut record = telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(
            export_callable_analysis_record(
                &callable,
                &source,
                &BTreeMap::new(),
                &types,
                &store,
                &DataSemanticTable::default(),
                &ValidationLimits::default(),
            )
            .expect("both executable and known-invalid expansion authority must be transported"),
            Vec::new(),
        );
        let limits = ValidationLimits::default();
        let graph = types.project_graph(&store, &limits).unwrap();
        let (fresh_store, relocation) = crate::types::store::TypeStore::import_type_graph(&graph, &limits).unwrap();
        let mut budget = telos_type_meta::allocation::AllocationBudget::new(1 << 20);
        let restored =
            crate::artifact::import::import_callable_resolution_authority(&record, BodyId(0), &relocation, &fresh_store, &[], &limits, &mut budget).unwrap();
        assert!(restored.positional_expansions.is_frozen());
        assert!(restored.known_invalid_positional_expansions.is_frozen());
        let expansion = restored.positional_expansions.get(&ExpressionId::new(BodyId(0), LocalExpressionId(0))).unwrap();
        assert_eq!(expansion.source_expression, ExpressionId::new(BodyId(0), LocalExpressionId(0)));
        assert_eq!(expansion.source_range, SourceRange { start: 1, end: 4 });
        assert_eq!(expansion.source_type, relocation.ty(types.ty(source_type).unwrap()).unwrap());
        assert_eq!(expansion.item_type, relocation.ty(types.ty(item_type).unwrap()).unwrap());
        assert_eq!(expansion.iterator_type, relocation.ty(types.ty(iterator_type).unwrap()).unwrap());
        let expected = source.positional_expansions.get(&ids[0]).unwrap();
        assert_eq!(expansion.iterator, expected.iterator);
        let ForIterationRequirementResolution::Evidence {
            conformance,
            evidence,
            requirement,
            signature,
        } = &expansion.next
        else {
            panic!("expansion lost checked conformance evidence")
        };
        assert_eq!(conformance.subject, crate::types::parameter::TypeTerm::Canonical(expansion.iterator_type));
        assert_eq!(conformance.trait_ref.declaration, requirement.owner);
        assert_eq!(signature.callable, callable);
        let crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(evidence) = evidence else {
            panic!("expansion evidence changed kind")
        };
        assert_eq!(&evidence.key, conformance);
        let invalid = restored
            .known_invalid_positional_expansions
            .get(&ExpressionId::new(BodyId(0), LocalExpressionId(1)))
            .unwrap();
        assert_eq!(invalid.source_range, SourceRange { start: 4, end: 7 });
        assert_eq!(invalid.source_type, expansion.source_type);
        let requested = budget.requested();
        for capacity in [requested, requested - 1] {
            let mut limited = telos_type_meta::allocation::AllocationBudget::new(capacity);
            let result =
                crate::artifact::import::import_callable_resolution_authority(&record, BodyId(0), &relocation, &fresh_store, &[], &limits, &mut limited);
            assert_eq!(result.is_ok(), capacity == requested);
            assert_eq!(limited.requested(), if capacity == requested { requested } else { 0 });
        }
        record.known_invalid_positional_expansions[0].expression = u32::MAX;
        let mut rejected = telos_type_meta::allocation::AllocationBudget::new(1 << 20);
        assert!(
            crate::artifact::import::import_callable_resolution_authority(&record, BodyId(0), &relocation, &fresh_store, &[], &limits, &mut rejected,).is_err()
        );
        assert_eq!(rejected.requested(), 0);
    }

    #[test]
    fn callable_analysis_record_preserves_expression_dispatch_authority() {
        use crate::checker::analysis::{ExpressionAnalysis, GenericCallConformanceBinding, GenericCallConformanceSource};
        use crate::generic_evidence::{CompilerDerivedConformanceEvidence, CompilerDerivedConformanceKind, GenericConformanceEvidence, GenericConformanceKey};
        use crate::identity::{BodyId, CallableId, DeclarationId, DispatchSide, ExpressionId, ImplId, ImplLocalId, LocalExpressionId, ModuleId};
        use crate::trait_dispatch::{TraitDispatchSelection, TraitDispatchSite};
        use crate::types::evidence::{TypeKnowledge, UnknownReason};
        use crate::types::parameter::TypeTerm;
        use crate::types::store::TypeStore;
        use crate::types::store::artifact::TypeExportContext;
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;

        let owner = DeclarationId::new(ModuleId::universe_root(), "DispatchOwner".into());
        let trait_owner = DeclarationId::new(ModuleId::universe_root(), "DispatchTrait".into());
        let callable = CallableId::method(owner.clone(), Selector::getter("dispatch").unwrap(), DispatchSide::Class);
        let requirement = crate::traits::TraitRequirementId {
            owner: trait_owner.clone(),
            selector: callable.selector.clone(),
            side: DispatchSide::Class,
        };
        let expression_id = ExpressionId::new(BodyId(12), LocalExpressionId(4));
        let mut source = empty_callable_analysis(callable.clone());
        source
            .expressions
            .insert_source(
                expression_id,
                ExpressionAnalysis::ready(
                    expression_id,
                    SourceRange { start: 5, end: 8 },
                    TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence),
                ),
            )
            .unwrap();

        let mut store = TypeStore::new();
        let receiver = store.nominal_type(DeclarationId::new(owner.module.clone(), "Receiver".into()));
        let owner_view = store.nominal_type(owner.clone());
        let trait_argument = store.nominal_type(DeclarationId::new(owner.module.clone(), "TraitArgument".into()));
        let result_type = store.nominal_type(DeclarationId::new(owner.module.clone(), "Result".into()));
        let trait_ref = crate::traits::TraitRef::new(trait_owner, vec![trait_argument].into_boxed_slice());
        let evidence_key = GenericConformanceKey::new(TypeTerm::Canonical(receiver), trait_ref.clone());
        let evidence = GenericConformanceEvidence::CompilerDerived(std::sync::Arc::new(CompilerDerivedConformanceEvidence {
            key: evidence_key.clone(),
            kind: CompilerDerivedConformanceKind::OrderedProduct,
            classification: crate::structural::StructuralClassification::OrderedProduct(crate::structural::OrderedProductForm::Tuple),
        }));
        let impl_id = ImplId::new(owner.module.clone(), ImplLocalId(1));
        let signature = crate::signature::CallableSemanticSignature {
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
            callable: callable.clone(),
            owner: owner.clone(),
            side: DispatchSide::Class,
            selector: callable.selector.clone(),
            generics: None,
            parameters: Box::default(),
            declared_return: crate::declaration_type::DeclaredTypeFact::known(
                TypeTerm::Canonical(result_type),
                crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
            ),
            return_validation: crate::signature::ReturnContractValidation::NotApplicable,
            inferred_return: None,
            source: None,
            implementation: telos_common::modifier::ImplementationKind::Telos,
            native_id: None,
            effects: telos_native_meta::EffectSpec::Unknown,
            raises: telos_native_meta::RaisesSpec::Unknown,
            flow: telos_native_meta::ReturnFlowSpec::Value,
            lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
        };
        let selection = crate::dispatch::ConditionalDispatchSelection {
            impl_id: impl_id.clone(),
            callable: callable.clone(),
            declaring_owner: owner.clone(),
            side: DispatchSide::Class,
        };

        let mut enriched = source.clone();
        source.expressions.get_source_mut(&expression_id).unwrap().unwrap().conditional_dispatch = Some(selection.clone());
        let expression = enriched.expressions.get_source_mut(&expression_id).unwrap().unwrap();
        expression.conditional_dispatch = Some(selection.clone());
        expression.conditional_capability = Some(crate::dispatch::ConditionalSelectedCallCapability {
            selection,
            applicability: crate::impls::InherentImplSpecialization {
                impl_id: impl_id.clone(),
                receiver,
                owner_view,
                bindings: Default::default(),
                environment: Default::default(),
                conformance_provenance: Some(
                    vec![GenericCallConformanceBinding {
                        callee_conformance: evidence_key,
                        source: GenericCallConformanceSource::CompilerDerived {
                            evidence: match &evidence {
                                GenericConformanceEvidence::CompilerDerived(evidence) => evidence.clone(),
                                _ => unreachable!(),
                            },
                        },
                    }]
                    .into_boxed_slice(),
                ),
            },
        });
        expression.trait_dispatch = Some(TraitDispatchSite::Evidenced(TraitDispatchSelection {
            source_head: crate::identity::ConformanceHeadId::new(impl_id.clone(), 0),
            source_impl: impl_id,
            exact_target: receiver,
            exact_trait_ref: trait_ref,
            requirement: requirement.clone(),
            callable: Some(callable.clone()),
            signature,
            evidence_fingerprint: crate::db::fingerprint::generic_conformance_evidence_fingerprint(&evidence, &store),
            evidence,
            selection: crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable: callable.clone() },
            requirement_targets: Default::default(),
        }));

        let artifact_identity_projects_10 = telos_modules::ProjectUniverse::new();
        let mut types = TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_10),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut types, &enriched, &store).unwrap();
        types.close_graph(&store, &ValidationLimits::default()).unwrap();
        let source_record = telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(
            export_callable_analysis_record(
                &callable,
                &source,
                &BTreeMap::new(),
                &types,
                &store,
                &DataSemanticTable::default(),
                &ValidationLimits::default(),
            )
            .unwrap(),
            Vec::new(),
        );
        let enriched_record = telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(
            export_callable_analysis_record(
                &callable,
                &enriched,
                &BTreeMap::new(),
                &types,
                &store,
                &DataSemanticTable::default(),
                &ValidationLimits::default(),
            )
            .unwrap(),
            Vec::new(),
        );

        assert_ne!(
            source_record, enriched_record,
            "conditional execution capability and trait dispatch are owned expression authority"
        );

        let graph = types.project_graph(&store, &ValidationLimits::default()).unwrap();
        let (imported_store, relocation) = TypeStore::import_type_graph(&graph, &ValidationLimits::default()).unwrap();
        let mut allocations = telos_type_meta::allocation::AllocationBudget::new(1024 * 1024);
        let imported = crate::artifact::import::import_callable_expression_dispatch_authority(
            &enriched_record,
            crate::identity::BodyId(0),
            &relocation,
            &imported_store,
            &[],
            None,
            None,
            &mut allocations,
            ValidationLimits::default().max_recursion_depth,
        )
        .unwrap();
        let imported = &imported[0];
        let capability = imported.conditional_capability.as_ref().expect("conditional capability");
        assert_eq!(capability.selection.impl_id, capability.applicability.impl_id);
        assert_eq!(capability.applicability.receiver, relocation.ty(types.ty(receiver).unwrap()).unwrap());
        let crate::trait_dispatch::TraitDispatchSite::Evidenced(selection) = imported.trait_dispatch.as_ref().expect("trait dispatch") else {
            panic!("expected evidenced trait dispatch")
        };
        assert_eq!(selection.requirement, requirement);
        assert_eq!(
            selection.evidence_fingerprint,
            crate::db::fingerprint::generic_conformance_evidence_fingerprint(&selection.evidence, &store)
        );
    }
}

#[cfg(test)]
mod package_owned_identity_tests {
    use super::*;
    use crate::artifact::projection::{ArtifactProjectionScope, ArtifactSemanticProjection};
    use crate::canonical_image::{
        CanonicalDependencyFingerprints, CanonicalQueryEntries, CanonicalQueryEntry, CanonicalSemanticQueryImage, CanonicalSemanticWorldId,
        ExternalSemanticQueryCatalogue,
    };
    use crate::db::product::{CallableSignatureProduct, SemanticProduct};
    use crate::db::{ProductFingerprint, QueryKey};
    use crate::metadata::stable_identity::StableIdentityContext;
    use crate::static_value::StaticExportContext;
    use crate::types::store::artifact::TypeExportContext;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use telos_compiler_artifact::ValidationLimits;
    use telos_compiler_artifact::module_world::ArtifactModuleId;
    use telos_compiler_artifact::module_world_v5::ModuleWorldV5;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath, ProjectUniverse, ResolvedProjectId};
    use telos_type_meta::allocation::AllocationBudget;
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::identity::StableProjectRef;

    #[test]
    fn wide_enum_match_and_artifact_roots_do_not_exhaust_or_collide() {
        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("wide_enum_probe").unwrap()]));
        let mut source = String::from("export data Wide {\n");
        for i in 0..128 {
            source.push_str(&format!("  Case{i}\n"));
        }
        source.push_str("}\nexport fn ordinal(_ value: Wide) -> Int {\n  match value {\n");
        for i in 0..128 {
            source.push_str(&format!("    Wide::Case{i} => {i}\n"));
        }
        source.push_str("  }\n}\n");
        let source: Arc<str> = Arc::from(source);
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source, Arc::new(parsed)).unwrap().snapshot;
        assert!(snapshot.callable_analyses.iter().all(|(_, analysis)| analysis.diagnostics.is_empty()));
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &ValidationLimits::default()).unwrap();
    }

    #[test]
    fn initializer_local_source_authority_survives_scoped_semantic_export_and_import() {
        use crate::artifact::import::{ImportedCallableBindingSourceAuthority, import_callable_binding_rows, import_stable_callable_with_allocation_budget};

        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("initializer_probe").unwrap(),
        ]));
        let source: Arc<str> = Arc::from("class Probe { init Self(_ value) { let first = value } }\n");
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source.clone(), Arc::new(parsed)).unwrap().snapshot;
        let (callable, binding) = snapshot
            .callable_analyses
            .iter()
            .find_map(|(callable, analysis)| {
                analysis
                    .bindings
                    .values()
                    .find(|binding| binding.name == "first")
                    .map(|binding| (callable, binding))
            })
            .expect("initializer local exists");
        let source_site = snapshot
            .source_index
            .source_site_for_binding(callable, binding.binding)
            .expect("initializer local has exact source authority");
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits)
            .expect("initializer local must have source authority at export");
        let record = world
            .callable_analyses
            .iter()
            .find(|record| record.bindings.iter().any(|binding| binding.name == "first"))
            .expect("initializer analysis contains its local");
        let (_, relocation) = TypeStore::import_type_graph(&world.type_graph, &limits).unwrap();
        let rows = import_callable_binding_rows(record, &relocation, &mut AllocationBudget::new(1 << 20)).unwrap();
        let local = rows.iter().find(|row| row.state.name == "first").expect("imported local");
        let ImportedCallableBindingSourceAuthority::Source(imported_site) = &local.source_authority else {
            panic!("imported local must retain source authority");
        };
        assert_eq!(imported_site.local, source_site.id.local);
        let crate::identity::SourceOwner::Callable(source_owner) = &source_site.id.owner else {
            panic!("initializer local must belong to its source callable");
        };
        let stable_owner = crate::metadata::stable_identity::to_stable_callable_with_context(source_owner, &identity);
        let imported_owner = import_stable_callable_with_allocation_budget(&stable_owner, &mut AllocationBudget::new(1 << 20)).unwrap();
        assert_eq!(imported_site.owner, crate::identity::SourceOwner::Callable(imported_owner));
        let start = source.find("first").unwrap();
        assert_eq!(local.formal_range, Some((start..start + "first".len()).into()));
    }

    #[test]
    fn v57_callable_static_application_rows_round_trip_and_reject_mutations() {
        use telos_compiler_artifact::semantic::world::{CallableStaticApplicationArgumentV1, SEMANTIC_WORLD_SCHEMA_CURRENT, SemanticWorldV4};
        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("application_test").unwrap()]));
        let source: Arc<str> = Arc::from(
            r#"
type Key<N: Int>: Symbol = #token
class Keys {
    const Self.label(_ n: Int) -> Symbol { Key<n> }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        assert!(export_semantic_world_scoped(projection, &types, &statics, &limits).is_err());
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        let owner = world
            .callable_analyses
            .iter()
            .position(|record| !record.static_applications.0.is_empty())
            .expect("checked application owner");
        let program = world
            .static_callable_bodies
            .iter()
            .position(|record| !record.program.applications.rows.is_empty())
            .expect("executable application owner");
        let checked = &world.callable_analyses[owner].static_applications.0[0];
        assert_eq!(world.static_callable_bodies[program].program.applications.expressions, vec![checked.expression]);
        assert!(matches!(
            checked.arguments.as_slice(),
            [CallableStaticApplicationArgumentV1::Value { parameter_index: 0, .. }]
        ));
        let bytes = world.encode().unwrap();
        assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_CURRENT.to_le_bytes());
        let decoded = SemanticWorldV4::decode(&bytes, &limits).unwrap();
        assert_eq!(decoded, world);
        for mutation in 0..5 {
            let mut hostile = world.clone();
            match mutation {
                0 => hostile.callable_analyses[owner].static_applications.0[0].expression = u32::MAX,
                1 => {
                    let row = &mut hostile.callable_analyses[owner].static_applications.0[0];
                    row.arguments[0] = CallableStaticApplicationArgumentV1::Value {
                        parameter_index: 0,
                        expression: row.expression,
                    };
                }
                2 => hostile.static_callable_bodies[program].program.applications.rows[0].ordinal = 1,
                3 => hostile.static_callable_bodies[program].program.applications.expressions.clear(),
                4 => hostile.static_callable_bodies[program].program.applications.rows[0].target.path = vec!["Wrong".into()].into_boxed_slice(),
                _ => unreachable!(),
            }
            assert!(hostile.validate(&limits).is_err(), "accepted hostile V57 mutation {mutation}");
        }
        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap();
        let analysis = imported
            .snapshot
            .callable_analyses
            .values()
            .find(|analysis| !analysis.static_applications.is_empty())
            .unwrap();
        let (expression, site) = analysis.static_applications.iter().next().unwrap();
        assert!(analysis.expressions.contains_key(expression));
        let Some(crate::static_callable::StaticCallableLowering::Program(program)) = imported.snapshot.static_callable_programs.get(&analysis.callable) else {
            panic!("missing imported program")
        };
        assert_eq!(program.applications[0].expression, *expression);
        assert_eq!(program.applications[0].target, site.target);
        assert_eq!(program.applications[0].signature, site.signature);

        // Evaluate the imported operational callable and its application without
        // consulting the provider's parsed or checked source bodies.
        let definition = imported.snapshot.static_definitions.get(&site.target).unwrap();
        let canonical = definition.canonical_program.as_ref().unwrap();
        let mut values = imported.snapshot.static_values.as_ref().clone();
        let mut types = imported.snapshot.store.as_ref().clone();
        let root_argument = values.intern_int(0);
        let call_argument = values.intern_int(1);
        let receiver = values.intern_unit();
        let mut budget = crate::db::QueryBudget::default();
        let cancellation = crate::db::CancellationToken::new();
        let mut evaluator = crate::static_eval::StaticEvaluator::for_canonical_definition(
            &definition.definition,
            canonical,
            &mut values,
            &mut budget,
            &cancellation,
            &[crate::static_eval::StaticArgument::Value(root_argument)],
        )
        .with_callable_programs(imported.snapshot.static_callable_programs.as_ref())
        .with_static_definitions(imported.snapshot.static_definitions.as_ref())
        .with_static_constants(imported.snapshot.static_constants.as_ref())
        .with_hierarchy(imported.snapshot.hierarchy.as_ref())
        .with_semantic_tables_mut(&mut types, imported.snapshot.data_semantics.as_ref(), imported.snapshot.enum_semantics.as_ref())
        .with_root_call(crate::static_eval::StaticRootCall {
            callable: analysis.callable.clone(),
            receiver,
            arguments: vec![call_argument],
            type_bindings: vec![],
            evidence: vec![],
            range: site.source_range,
        });
        let outcome = evaluator.evaluate();
        drop(evaluator);
        let crate::static_eval::StaticEvalOutcome::Reduced(value) = outcome else {
            panic!("imported application execution failed: {outcome:?}");
        };
        let crate::static_value::StaticValueData::Symbol(symbol) = values.get(value).unwrap() else {
            panic!("expected Symbol");
        };
        assert_eq!(values.get_symbol(*symbol), Some("token"));
    }

    #[test]
    fn v70_actual_scalar_argument_candidates_round_trip_and_validate() {
        use telos_compiler_artifact::semantic::world::{SEMANTIC_WORLD_SCHEMA_CURRENT, SEMANTIC_WORLD_SCHEMA_V69, SEMANTIC_WORLD_SCHEMA_V70, SemanticWorldV4};
        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("scalar_argument_test").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            r#"
class Capture() {
    capture(_ head: Int, ***tail: Any) -> (***: Any) = tail
}
class Probe() {
    Self.run(_ flag: Bool) -> Unit {
        let result = Capture().capture(0, "text", ready: flag, name: #key)
    }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        let owner = world
            .callable_analyses
            .iter()
            .position(|a| !a.actual_scalar_arguments.0.is_empty())
            .expect("scalar call owner");
        let row = &world.callable_analyses[owner].actual_scalar_arguments.0[0];
        assert_eq!(row.contributions.len(), 4);
        assert_eq!(row.contributions[2].label.as_deref(), Some("ready"));
        assert!(row.contributions[2].ty.is_some());
        assert!(
            world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V69).is_err(),
            "legacy writer must not discard rows"
        );
        let bytes = world.encode().unwrap();
        assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_CURRENT.to_le_bytes());
        let v70 = world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V70).unwrap();
        assert_eq!(SemanticWorldV4::decode(&v70, &limits).unwrap(), world);
        let decoded = SemanticWorldV4::decode(&bytes, &limits).unwrap();
        assert_eq!(decoded, world);
        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap();
        let (analysis, call) = imported
            .snapshot
            .callable_analyses
            .values()
            .find_map(|a| a.expressions.values().find(|e| e.actual_scalar_arguments.is_some()).map(|e| (a, e)))
            .expect("relocated scalar call");
        let shape = call.actual_scalar_arguments.as_ref().unwrap();
        assert!(shape.matches_producers(call.id, call.range, &analysis.expressions));
        assert_eq!(shape.contributions[2].label.as_deref(), Some("ready"));
        assert_eq!(imported.snapshot.store.format_type(shape.contributions[2].ty.unwrap()), "Bool");
        assert!(call.call_boundary.is_none(), "relocated candidate does not grant executable authority");

        // V69 compatibility is meaningful only after explicitly removing new rows.
        let mut legacy = world.clone();
        for record in &mut legacy.callable_analyses {
            record.actual_scalar_arguments.0.clear();
        }
        let old_bytes = legacy.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V69).unwrap();
        assert_eq!(SemanticWorldV4::decode(&old_bytes, &limits).unwrap(), legacy);

        // Independent wire controls. Source ordering, type and label census
        // are necessary semantic conditions, not a substitute for bytecode proof.
        for mutation in 0..8 {
            let mut changed = world.clone();
            let wrong_target = changed.callable_analyses[owner].callable.clone();
            let rows = &mut changed.callable_analyses[owner].actual_scalar_arguments.0;
            if mutation == 7 {
                rows.push(rows[0].clone());
            } else {
                let row = &mut rows[0];
                match mutation {
                    0 => row.expression = u32::MAX,
                    1 => row.contributions[0].producer = row.expression,
                    2 => row.contributions[2].ty = row.contributions[1].ty,
                    3 => row.contributions.swap(0, 1),
                    4 => row.contributions[3].label = row.contributions[2].label.clone(),
                    5 => row.contributions[3].label = None,
                    6 => row.target = wrong_target,
                    _ => unreachable!(),
                }
            }
            assert!(changed.validate(&limits).is_err(), "mutation {mutation} admitted");
        }
    }

    #[test]
    fn v73_checked_pack_obligations_round_trip_and_validate() {
        use telos_compiler_artifact::semantic::world::{SEMANTIC_WORLD_SCHEMA_CURRENT, SEMANTIC_WORLD_SCHEMA_V72, SEMANTIC_WORLD_SCHEMA_V73, SemanticWorldV4};
        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("pack_argument_test").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            r#"
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
class Probe {
    Self.replay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> {
        return complete(***value)
    }
    Self.mixed(_ p: (Int, String), _ l: (name: Symbol, ready: Bool)) -> (Int, String, name: Symbol, ready: Bool) {
        return complete(*p, **l)
    }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        use crate::caller_contract::CheckedPackContributionKind as K;
        use telos_compiler_artifact::semantic::world::CallableCheckedPackContributionKindV1 as W;
        let owner = world
            .callable_analyses
            .iter()
            .position(|a| a.checked_pack_arguments.0.iter().any(|r| r.contributions.len() == 2))
            .expect("mixed pack obligation");
        let row = &world.callable_analyses[owner].checked_pack_arguments.0[0];
        assert_eq!(row.contributions.len(), 2);
        assert_eq!(row.contributions[0].kind, W::ExpandPositionals);
        assert_eq!(row.contributions[1].kind, W::ExpandLabels);
        const {
            assert!(SEMANTIC_WORLD_SCHEMA_CURRENT >= SEMANTIC_WORLD_SCHEMA_V73);
        }
        let bytes = world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V73).unwrap();
        assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_V73.to_le_bytes());
        assert_eq!(SemanticWorldV4::decode(&bytes, &limits).unwrap(), world);
        assert!(world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V72).is_err());
        let mut relabeled = bytes;
        relabeled[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V72.to_le_bytes());
        assert!(SemanticWorldV4::decode(&relabeled, &limits).is_err());
        let imported = crate::artifact::import::validate_and_import_semantic_world(world.clone(), &limits).unwrap();
        let calls = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|body| {
                body.expressions
                    .values()
                    .filter_map(move |e| e.checked_pack_arguments.as_ref().map(|shape| (body, e, shape)))
            })
            .collect::<Vec<_>>();
        assert_eq!(calls.len(), 2);
        for (body, e, shape) in &calls {
            assert!(shape.matches_producers(e.id, e.range, &body.expressions));
            assert_eq!(e.callable.as_ref(), Some(&shape.target));
        }
        assert!(
            calls
                .iter()
                .any(|(_, _, shape)| shape.contributions.len() == 1 && shape.contributions[0].kind == K::ExpandComplete)
        );
        let mut legacy = world.clone();
        for a in &mut legacy.callable_analyses {
            a.checked_pack_arguments.0.clear();
        }
        let old = legacy.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V72).unwrap();
        assert_eq!(SemanticWorldV4::decode(&old, &limits).unwrap(), legacy);
        for mutation in 0..7 {
            let mut changed = world.clone();
            let wrong_target = changed.callable_analyses[owner].callable.clone();
            let rows = &mut changed.callable_analyses[owner].checked_pack_arguments.0;
            match mutation {
                0 => rows[0].expression = u32::MAX,
                1 => rows[0].contributions[0].producer = rows[0].expression,
                2 => rows[0].contributions.swap(0, 1),
                3 => rows[0].target = wrong_target,
                4 => rows.push(rows[0].clone()),
                5 => {
                    for slot in &mut rows[0].contributions {
                        slot.kind = W::Positional;
                    }
                }
                6 => rows[0].contributions[1].producer = rows[0].contributions[0].producer,
                _ => unreachable!(),
            }
            assert!(changed.validate(&limits).is_err(), "mutation {mutation} admitted");
        }
    }

    #[test]
    fn v74_checked_pack_producer_evidence_round_trip() {
        use telos_compiler_artifact::semantic::world::{SEMANTIC_WORLD_SCHEMA_CURRENT, SEMANTIC_WORLD_SCHEMA_V73, SemanticWorldV4};
        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("pack_argument_test").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            r#"
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
class Probe {
    Self.replay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> {
        return complete(***value)
    }
    Self.alias(_ p: (Int, String)) -> (Int, String) {
        let saved = p
        return complete(*saved)
    }
    Self.mixed(_ p: (Int, String), _ l: (name: Symbol, ready: Bool)) -> (Int, Int, String, name: Symbol, ready: Bool) {
        return complete(7, *p.positionals, **l)
    }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module, crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple).module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        use telos_compiler_artifact::semantic::world::{CallableCheckedPackLiteralV1 as L, CallableCheckedPackProducerProofV1 as P};
        let owner = world
            .callable_analyses
            .iter()
            .position(|a| a.checked_pack_arguments.0.iter().any(|r| r.contributions.len() == 3))
            .expect("mixed pack obligation");
        let row = &world.callable_analyses[owner].checked_pack_arguments.0[0];
        assert!(matches!(&row.contributions[0].proof.0, Some(P::Literal { literal: L::Int { decimal } }) if decimal.as_ref() == "7"));
        assert!(matches!(&row.contributions[1].proof.0, Some(P::Projection { steps, .. }) if steps.len() == 1));
        let bytes = world.encode().unwrap();
        assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_CURRENT.to_le_bytes());
        assert_eq!(SemanticWorldV4::decode(&bytes, &limits).unwrap(), world);
        assert!(world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V73).is_err());
        let alias_owner = world
            .callable_analyses
            .iter()
            .position(|a| {
                a.checked_pack_arguments
                    .0
                    .iter()
                    .any(|r| r.contributions.iter().any(|c| matches!(c.proof.0, Some(P::LocalAlias { .. }))))
            })
            .expect("alias obligation");
        let alias_row = &world.callable_analyses[alias_owner].checked_pack_arguments.0[0];
        let Some(P::LocalAlias { initializer }) = &alias_row.contributions[0].proof.0 else {
            panic!("alias proof");
        };
        let relocated = crate::artifact::import::import_checked_pack_arguments(
            alias_row,
            crate::identity::BodyId(9876),
            &mut telos_type_meta::allocation::AllocationBudget::new(1 << 20),
        )
        .unwrap();
        assert!(
            matches!(&relocated.contributions[0].proof, Some(crate::caller_contract::CheckedPackProducerProof::LocalAlias { initializer: id })
            if id.owner == crate::identity::BodyId(9876) && id.local.0 == *initializer)
        );
        for forged in [u32::MAX, alias_row.contributions[0].producer] {
            let mut changed = world.clone();
            changed.callable_analyses[alias_owner].checked_pack_arguments.0[0].contributions[0].proof.0 = Some(P::LocalAlias { initializer: forged });
            assert!(changed.validate(&limits).is_err(), "forged alias initializer admitted");
        }
        // The isolated fixture includes synthetic intrinsic Tuple owners,
        // but no formal module world. Exercise row relocation independently;
        // full owner-catalog import belongs to the source-denied package test.
        let body = crate::identity::BodyId(12345);
        let relocated =
            crate::artifact::import::import_checked_pack_arguments(row, body, &mut telos_type_meta::allocation::AllocationBudget::new(1 << 20)).unwrap();
        use crate::caller_contract::{CheckedPackLiteral as SL, CheckedPackProducerProof as SP};
        assert!(matches!(&relocated.contributions[0].proof, Some(SP::Literal(SL::Int(decimal))) if decimal.as_ref() == "7"));
        let Some(P::Projection { root, steps }) = &row.contributions[1].proof.0 else {
            panic!("missing wire chain");
        };
        let Some(SP::Projection { root: leaf, steps: chain }) = &relocated.contributions[1].proof else {
            panic!("missing relocated chain");
        };
        assert_eq!(leaf.owner, body);
        assert_eq!(leaf.local.0, *root);
        assert_eq!(chain[0].expression.owner, body);
        assert_eq!(chain[0].expression.local.0, steps[0].expression);
        for mutation in 0..3 {
            let mut changed = world.clone();
            let row = &mut changed.callable_analyses[owner].checked_pack_arguments.0[0];
            match mutation {
                0 => {
                    row.contributions[0].proof.0 = Some(P::Literal {
                        literal: L::Int { decimal: "07".into() },
                    })
                }
                1 => {
                    if let Some(P::Projection { root, .. }) = &mut row.contributions[1].proof.0 {
                        *root = u32::MAX;
                    }
                }
                2 => {
                    if let Some(P::Projection { steps, .. }) = &mut row.contributions[1].proof.0 {
                        steps.clear();
                    }
                }
                _ => unreachable!(),
            }
            assert!(changed.validate(&limits).is_err(), "mutation {mutation} admitted");
        }
    }

    #[test]
    fn v60_callable_tuple_construction_rows_round_trip_and_reject_mutations() {
        use telos_compiler_artifact::semantic::world::{
            CallableTupleConstructionContributionV1, CallableTupleConstructionLabelV1, CallableTupleExpansionAdmissionV1, CallableTupleExpansionModeV1,
            SEMANTIC_WORLD_SCHEMA_V60, SemanticWorldV4,
        };

        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("tuple_construction_test").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            r#"
fn make() -> Unit {
    let value = (1, name: #altun)
}
fn make_dynamic(value: Dynamic) -> Dynamic {
    (payload: value, count: 1)
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        let owner = world
            .callable_analyses
            .iter()
            .position(|record| {
                record.tuple_constructions.0.iter().any(|row| {
                    row.contributions.iter().any(|contribution| {
                        matches!(
                            contribution, CallableTupleConstructionContributionV1::Labeled {
                                label: CallableTupleConstructionLabelV1::Exact { symbol, .. }, ..
                            } if symbol == "name"
                        )
                    })
                })
            })
            .expect("checked Tuple construction owner");
        let checked = &world.callable_analyses[owner].tuple_constructions.0[0];
        assert_eq!(checked.contributions.len(), 2);
        assert!(matches!(
            checked.contributions.as_slice(),
            [
                CallableTupleConstructionContributionV1::Positional { .. },
                CallableTupleConstructionContributionV1::Labeled {
                    label: CallableTupleConstructionLabelV1::Exact { symbol, key_expression: None },
                    ..
                }
            ] if symbol == "name"
        ));
        let dynamic_row = world
            .callable_analyses
            .iter()
            .flat_map(|record| &record.tuple_constructions.0)
            .find(|row| {
                row.contributions.iter().any(|contribution| {
                    matches!(contribution,
                        CallableTupleConstructionContributionV1::Labeled {
                            label: CallableTupleConstructionLabelV1::Exact { symbol, key_expression: None }, value_type: None, ..
                        } if symbol == "payload"
                    )
                })
            })
            .expect("Dynamic payload retains a literal Tuple label without a type claim");
        assert_eq!(dynamic_row.contributions.len(), 2);

        let bytes = world.encode_v60_without_tuple_at().unwrap();
        assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_V60.to_le_bytes());
        let decoded = SemanticWorldV4::decode(&bytes, &limits).unwrap();
        assert_eq!(decoded, world);

        let mut without_types = world.clone();
        let row = &mut without_types.callable_analyses[owner].tuple_constructions.0[0];
        row.result_type = None;
        for contribution in &mut row.contributions {
            match contribution {
                CallableTupleConstructionContributionV1::Positional { value_type, .. }
                | CallableTupleConstructionContributionV1::Labeled { value_type, .. } => *value_type = None,
                CallableTupleConstructionContributionV1::Expand { .. } => unreachable!(),
            }
        }
        without_types.validate(&limits).unwrap();
        let decoded_without_types = SemanticWorldV4::decode(&without_types.encode().unwrap(), &limits).unwrap();
        assert_eq!(decoded_without_types, without_types);
        let imported_without_types = crate::artifact::import::validate_and_import_semantic_world(decoded_without_types, &limits).unwrap();
        let imported_row = imported_without_types
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.tuple_constructions.values())
            .find(|row| {
                row.contributions.iter().any(|contribution| {
                    matches!(contribution,
                        crate::checker::analysis::TupleConstructionContribution::Labeled {
                            label: crate::checker::analysis::TupleConstructionLabelEvidence::Exact { symbol, .. }, ..
                        } if symbol.as_ref() == "name"
                    )
                })
            })
            .expect("imported untyped Tuple construction authority");
        assert_eq!(imported_row.result_type, None);
        assert!(imported_row.contributions.iter().all(|contribution| matches!(
            contribution,
            crate::checker::analysis::TupleConstructionContribution::Positional { value_type: None, .. }
                | crate::checker::analysis::TupleConstructionContribution::Labeled { value_type: None, .. }
        )));

        for mutation in 0..10 {
            let mut hostile = world.clone();
            let row = &mut hostile.callable_analyses[owner].tuple_constructions.0[0];
            match mutation {
                0 => row.expression = u32::MAX,
                1 => row.result_type = Some(telos_compiler_artifact::semantic::type_store::ArtifactTypeId(u32::MAX)),
                2 => match &mut row.contributions[0] {
                    CallableTupleConstructionContributionV1::Positional { value_expression, .. } => {
                        *value_expression = row.expression;
                    }
                    _ => unreachable!(),
                },
                3 => match &mut row.contributions[1] {
                    CallableTupleConstructionContributionV1::Labeled {
                        label: CallableTupleConstructionLabelV1::Exact { symbol, .. },
                        ..
                    } => symbol.clear(),
                    _ => unreachable!(),
                },
                4 => row.contributions.swap(0, 1),
                5 => {
                    let wrong_type = match &row.contributions[1] {
                        CallableTupleConstructionContributionV1::Labeled { value_type, .. } => *value_type,
                        _ => unreachable!(),
                    };
                    match &mut row.contributions[0] {
                        CallableTupleConstructionContributionV1::Positional { value_type, .. } => {
                            assert_ne!(*value_type, wrong_type);
                            *value_type = wrong_type;
                        }
                        _ => unreachable!(),
                    }
                }
                6 => match &mut row.contributions[0] {
                    CallableTupleConstructionContributionV1::Positional { value_type, .. } => {
                        *value_type = Some(telos_compiler_artifact::semantic::type_store::ArtifactTypeId(u32::MAX));
                    }
                    _ => unreachable!(),
                },
                7 => {
                    let wrong_type = match &row.contributions[0] {
                        CallableTupleConstructionContributionV1::Positional { value_type, .. } => *value_type,
                        _ => unreachable!(),
                    };
                    assert_ne!(row.result_type, wrong_type);
                    row.result_type = wrong_type;
                }
                8 => match &mut row.contributions[1] {
                    CallableTupleConstructionContributionV1::Labeled { label, .. } => {
                        *label = CallableTupleConstructionLabelV1::Runtime { key_expression: u32::MAX };
                    }
                    _ => unreachable!(),
                },
                9 => {
                    let CallableTupleConstructionContributionV1::Positional {
                        source,
                        value_expression,
                        value_type: Some(source_type),
                    } = &row.contributions[0]
                    else {
                        panic!("expected typed positional contribution");
                    };
                    row.contributions[0] = CallableTupleConstructionContributionV1::Expand {
                        source: source.clone(),
                        value_expression: *value_expression,
                        source_type: *source_type,
                        mode: CallableTupleExpansionModeV1::Positional,
                        admission: CallableTupleExpansionAdmissionV1::Record,
                    };
                }
                _ => unreachable!(),
            }
            assert!(hostile.validate(&limits).is_err(), "accepted hostile V60 Tuple mutation {mutation}");
        }

        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap();
        let dynamic_imported = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.tuple_constructions.values())
            .any(|row| {
                row.contributions.iter().any(|contribution| {
                    matches!(contribution,
                        crate::checker::analysis::TupleConstructionContribution::Labeled {
                            label: crate::checker::analysis::TupleConstructionLabelEvidence::Exact { symbol, key_expression: None },
                            value_type: None, ..
                        } if symbol.as_ref() == "payload"
                    )
                })
            });
        assert!(dynamic_imported, "Dynamic payload authority survives portable import");
        let analysis = imported
            .snapshot
            .callable_analyses
            .values()
            .find(|analysis| {
                analysis.tuple_constructions.values().any(|row| {
                    row.contributions.iter().any(|contribution| {
                        matches!(contribution,
                            crate::checker::analysis::TupleConstructionContribution::Labeled {
                                label: crate::checker::analysis::TupleConstructionLabelEvidence::Exact { symbol, .. }, ..
                            } if symbol.as_ref() == "name"
                        )
                    })
                })
            })
            .expect("imported Tuple construction authority");
        let (expression, construction) = analysis.tuple_constructions.iter().next().unwrap();
        assert_eq!(*expression, construction.source_expression);
        assert!(analysis.expressions.contains_key(expression));
        assert_eq!(construction.contributions.len(), 2);
        assert!(matches!(
            &construction.contributions[1],
            crate::checker::analysis::TupleConstructionContribution::Labeled {
                label: crate::checker::analysis::TupleConstructionLabelEvidence::Exact {
                    symbol,
                    key_expression: None,
                },
                ..
            } if symbol.as_ref() == "name"
        ));
    }

    #[test]
    fn v72_whole_range_constant_authority_roundtrip_and_reject_mutations() {
        use crate::core_surface::tuple_calls::TupleAtSourceKey;
        use telos_compiler_artifact::semantic::static_value::StaticRangeBoundV1;
        use telos_compiler_artifact::semantic::world::{CallableTupleAtKeyV1 as K, SEMANTIC_WORLD_SCHEMA_CURRENT, SEMANTIC_WORLD_SCHEMA_V71, SemanticWorldV4};

        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("tuple_range_v72_test").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            r#"
const bounds = 1.0..2
const alias = bounds
const other = 0..2
fn probe(_ row: (Int, String, Bool)) -> (String,) { row[alias] }
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        let (owner, index) = world
            .callable_analyses
            .iter()
            .enumerate()
            .find_map(|(owner, analysis)| {
                analysis
                    .tuple_at
                    .0
                    .iter()
                    .position(|row| matches!(row.key, K::RangeModuleConstant { .. }))
                    .map(|index| (owner, index))
            })
            .expect("whole-constant Range evidence");
        let row = &world.callable_analyses[owner].tuple_at.0[index];
        assert!(
            matches!(&row.key, K::RangeModuleConstant { symbol, lower: Some(StaticRangeBoundV1::Float { bits }), .. }
            if symbol.name.as_ref() == "alias" && *bits == 1.0f64.to_bits())
        );
        let bytes = world.encode().unwrap();
        assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_CURRENT.to_le_bytes());
        assert_eq!(SemanticWorldV4::decode(&bytes, &limits).unwrap(), world);
        assert!(world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V71).is_err());
        let mut mislabeled = bytes;
        mislabeled[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V71.to_le_bytes());
        assert!(SemanticWorldV4::decode(&mislabeled, &limits).is_err());
        let imported = crate::artifact::import::validate_and_import_semantic_world(world.clone(), &limits).unwrap();
        assert!(
            imported
                .snapshot
                .callable_analyses
                .values()
                .flat_map(|body| body.expressions.values())
                .filter_map(|expression| expression.tuple_at_source_observation.as_ref())
                .any(|observation| matches!(observation.key(), TupleAtSourceKey::RangeConstant { id, value, .. }
                if id.name() == "alias" && value.lower() == Some(&telos_type_meta::range_value::StaticRangeBound::FloatBits(1.0f64.to_bits()))))
        );
        for mutation in 0..5 {
            let mut hostile = world.clone();
            let K::RangeModuleConstant {
                symbol,
                lower,
                upper,
                inclusive,
                lower_term,
                ..
            } = &mut hostile.callable_analyses[owner].tuple_at.0[index].key
            else {
                unreachable!()
            };
            match mutation {
                0 => symbol.name = "other".into(),
                1 => *lower = Some(StaticRangeBoundV1::Int { decimal: "1".into() }),
                2 => *lower_term = None,
                3 => *inclusive = !*inclusive,
                4 => *upper = None,
                _ => unreachable!(),
            }
            assert!(hostile.encode().is_err(), "accepted hostile whole Range mutation {mutation}");
        }
    }

    #[test]
    fn v61_tuple_at_semantic_candidates_round_trip_and_reject_mutations() {
        use crate::core_surface::tuple_calls::{TupleAtEvidenceOrigin, TupleAtSourceKey};
        use crate::types::tuple_calculus::Observation;
        use telos_compiler_artifact::semantic::world::{
            CallableTupleAtKeyV1 as K, CallableTupleAtPresenceV1 as P, CallableTupleAtResultV1 as R, CallableTupleAtSlotV1 as S, SEMANTIC_WORLD_SCHEMA_CURRENT,
            SEMANTIC_WORLD_SCHEMA_V61, SemanticWorldV4,
        };

        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("tuple_at_v61_test").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            r#"
const key: Int = 1
fn probe(t: (Int, String, last: Bool), index: Int) -> Unit {
    let first = t.at(0)
    let last = t.at(-1)
    let miss = t.at(3)
    let huge = t.at(922337203685477580800)
    let runtime = t.at(index)
    let fromConstant = t.at(key)
}
fn dependent<N: Int>(_ t: (Int, String)) -> Unit {
    let value = t.at(N)
}
fn open<***Es>(_ t: Tuple<***Es>) -> Unit {
    let value = t.at(0)
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        let owner = world
            .callable_analyses
            .iter()
            .position(|record| record.tuple_at.0.len() == 6)
            .expect("ordinary callable lookup evidence");
        let rows = &world.callable_analyses[owner].tuple_at.0;
        assert_eq!(world.callable_analyses.iter().map(|record| record.tuple_at.0.len()).sum::<usize>(), 8);
        assert!(rows.iter().any(|row| matches!(row.key, K::ModuleConstant { .. })));
        assert!(rows.iter().any(|row| matches!(row.key, K::SignedLiteral { .. })));
        assert!(rows.iter().any(|row| matches!(row.key, K::Runtime)));
        assert!(rows.iter().any(|row| matches!(
            row.result,
            R::RequiredResolved {
                presence: P::Impossible,
                slot: None,
                ..
            }
        )));
        assert_eq!(
            world
                .callable_analyses
                .iter()
                .flat_map(|record| &record.tuple_at.0)
                .filter(|row| matches!(row.result, R::RequiredSymbolic { .. }))
                .count(),
            2
        );

        let bytes = world.encode().unwrap();
        assert_eq!(&bytes[..4], &SEMANTIC_WORLD_SCHEMA_CURRENT.to_le_bytes());
        // Current mandatory results cannot pass as V61 advisory candidates.
        let downgraded = world.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V61).unwrap();
        let err = SemanticWorldV4::decode(&downgraded, &limits).unwrap_err();
        assert!(format!("{err:?}").contains("mandatory Tuple at result"), "{err:?}");

        // Materialize the separate candidate-only compatibility fixture.
        let mut legacy = world.clone();
        for row in legacy.callable_analyses.iter_mut().flat_map(|record| &mut record.tuple_at.0) {
            row.result = match row.result.clone() {
                R::RequiredResolved {
                    payload,
                    result,
                    presence,
                    slot,
                } => R::Resolved {
                    payload,
                    result,
                    presence,
                    slot,
                },
                R::RequiredSymbolic { payload, result } => R::Symbolic { payload, result },
                other => other,
            };
        }
        let legacy_bytes = legacy.encode_for_legacy_schema_fixture(SEMANTIC_WORLD_SCHEMA_V61).unwrap();
        assert_eq!(SemanticWorldV4::decode(&legacy_bytes, &limits).unwrap(), legacy);
        let decoded = SemanticWorldV4::decode(&bytes, &limits).unwrap();
        assert_eq!(decoded, world);
        assert!(world.encode_v60_without_tuple_at().is_err(), "legacy writer must not discard evidence");
        assert!(export_semantic_world_scoped(projection, &types, &statics, &limits).is_err());

        // Rehydrate without provider source. Check the exact key and payload,
        // not just byte-level round-trip equality.
        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap();
        let imported_rows = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .filter_map(|expression| expression.tuple_at_source_observation.as_ref())
            .collect::<Vec<_>>();
        assert_eq!(imported_rows.len(), 8);
        assert!(
            imported_rows
                .iter()
                .all(|row| row.evidence_origin() == TupleAtEvidenceOrigin::RelocatedCandidate)
        );
        let imported_store = &imported.snapshot.store;
        for (key, payload) in [
            ("0", "Int"),
            ("-1", "Bool"),
            ("3", "Never"),
            ("922337203685477580800", "Never"),
            ("1", "String"),
        ] {
            let row = imported_rows
                .iter()
                .find(|row| {
                    matches!(row.key(), TupleAtSourceKey::Exact { value, .. } if value.to_string() == key)
                        && matches!(row.result(), Some(Observation::Resolved(_)))
                })
                .unwrap_or_else(|| panic!("missing exact key {key}"));
            assert_eq!(imported_store.exact_int_value(row.key_term().unwrap()).unwrap().to_string(), key);
            let Some(Observation::Resolved(candidate)) = row.result() else {
                unreachable!()
            };
            assert_eq!(imported_store.format_type(candidate.payload()), payload);
        }

        for fixture in [&legacy, &world] {
            for mutation in 0..10 {
                let mut hostile = fixture.clone();
                let row = &mut hostile.callable_analyses[owner].tuple_at.0[0];
                match mutation {
                    0 => row.expression = u32::MAX,
                    1 => row.receiver_expression = row.key_expression,
                    2 => row.callable.selector = "get(_)".into(),
                    3 => row.option_origin = Some(row.receiver),
                    4 => row.key = K::Literal { term: row.receiver },
                    5 => row.declaration_revision = telos_type_meta::fingerprint::Fingerprint128::ZERO,
                    6 => {
                        if let R::RequiredResolved { result, .. } | R::Resolved { result, .. } = &mut row.result {
                            *result = row.receiver;
                        } else {
                            panic!("expected resolved row")
                        }
                    }
                    7 => {
                        if let R::RequiredResolved { presence, slot, .. } | R::Resolved { presence, slot, .. } = &mut row.result {
                            *presence = P::Conditional;
                            *slot = Some(S::Positional { index: 0 });
                        } else {
                            panic!("expected resolved row")
                        }
                    }
                    8 => row.key = K::Runtime,
                    9 => row.receiver = row.option_origin.expect("safe lookup row has Option origin"),
                    _ => unreachable!(),
                }
                assert!(hostile.validate(&limits).is_err(), "accepted hostile V61 mutation {mutation}");
            }
        }
        // Shape-valid but mathematically incorrect payload/slot pair.
        let mut hostile = legacy;
        let rows = &mut hostile.callable_analyses[owner].tuple_at.0;
        let replacement = rows
            .iter()
            .find(|row| matches!(row.key, K::SignedLiteral { .. }))
            .expect("signed key row")
            .result
            .clone();
        rows[0].result = replacement;
        hostile.validate(&limits).unwrap();
        assert!(
            crate::artifact::import::validate_and_import_semantic_world(hostile, &limits).is_err(),
            "intrinsic replay must reject a coherent but incorrect lookup result"
        );
    }

    #[test]
    fn v58_v59_world_import_upgrades_mandatory_tuple_types() {
        use telos_compiler_artifact::semantic::world::{
            CallableTupleConstructionContributionV1, CallableTupleConstructionLabelV1, CallableTupleConstructionRowsV1, SEMANTIC_WORLD_SCHEMA_V57,
            SEMANTIC_WORLD_SCHEMA_V58, SEMANTIC_WORLD_SCHEMA_V59, SEMANTIC_WORLD_SCHEMA_V60, SemanticWorldV4, encode_legacy_tuple_construction_rows,
            encode_v60_tuple_construction_rows,
        };

        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("v58_v59_tuple_world_test").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            r#"
fn make() -> Unit {
    let base = (1, name: #altun)
    let computed = (*base, [#ok]: 2)
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::workspace::try_analyze_single_module_with_request(
            module.clone(),
            source,
            Arc::new(parsed),
            crate::request::SemanticProductRequest::canonical_compiler_image(),
        )
        .unwrap()
        .snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        let owner = world
            .callable_analyses
            .iter()
            .position(|record| {
                record.tuple_constructions.0.iter().any(|row| {
                    row.contributions.iter().any(|contribution| {
                        matches!(
                            contribution,
                            CallableTupleConstructionContributionV1::Labeled {
                                label: CallableTupleConstructionLabelV1::Exact { symbol, .. },
                                ..
                            } if symbol == "name"
                        )
                    })
                })
            })
            .expect("fully typed Tuple construction owner");

        let v60_bytes = world.encode_v60_without_tuple_at().unwrap();
        assert_eq!(&v60_bytes[..4], &SEMANTIC_WORLD_SCHEMA_V60.to_le_bytes());
        let v60_imported = crate::artifact::import::validate_and_import_semantic_world(SemanticWorldV4::decode(&v60_bytes, &limits).unwrap(), &limits).unwrap();

        let splice_legacy =
            |base_bytes: &[u8], schema: u32, original_rows: &CallableTupleConstructionRowsV1, replacement_rows: &CallableTupleConstructionRowsV1| -> Vec<u8> {
                let v60_rows = encode_v60_tuple_construction_rows(original_rows).unwrap();
                let legacy_rows = encode_legacy_tuple_construction_rows(replacement_rows, schema).unwrap();
                let matches: Vec<_> = base_bytes
                    .windows(v60_rows.len())
                    .enumerate()
                    .filter(|(_, w)| *w == v60_rows.as_slice())
                    .map(|(i, _)| i)
                    .collect();
                assert_eq!(matches.len(), 1, "expected unique Tuple row slice in encoded world");
                let at = matches[0];
                let mut out = Vec::with_capacity(base_bytes.len() - v60_rows.len() + legacy_rows.len());
                out.extend_from_slice(&base_bytes[..at]);
                out.extend_from_slice(&legacy_rows);
                out.extend_from_slice(&base_bytes[at + v60_rows.len()..]);
                out[..4].copy_from_slice(&schema.to_le_bytes());
                out
            };

        let owner_rows = &world.callable_analyses[owner].tuple_constructions;
        for schema in [SEMANTIC_WORLD_SCHEMA_V58, SEMANTIC_WORLD_SCHEMA_V59] {
            let legacy_bytes = splice_legacy(&v60_bytes, schema, owner_rows, owner_rows);
            let decoded = SemanticWorldV4::decode(&legacy_bytes, &limits).unwrap_or_else(|e| panic!("V{schema} world decode failed: {e}"));
            assert_eq!(decoded, world);
            let imported =
                crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap_or_else(|e| panic!("V{schema} world import failed: {e}"));
            let imported_tuples: Vec<_> = imported
                .snapshot
                .callable_analyses
                .iter()
                .map(|(id, a)| (id.clone(), a.tuple_constructions.clone()))
                .collect();
            let expected_tuples: Vec<_> = v60_imported
                .snapshot
                .callable_analyses
                .iter()
                .map(|(id, a)| (id.clone(), a.tuple_constructions.clone()))
                .collect();
            assert_eq!(imported_tuples, expected_tuples);
        }

        // Negative 1: V57 header carrying V58 Tuple row bytes must be rejected.
        let mut v57_bytes = splice_legacy(&v60_bytes, SEMANTIC_WORLD_SCHEMA_V58, owner_rows, owner_rows);
        v57_bytes[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V57.to_le_bytes());
        assert!(
            SemanticWorldV4::decode(&v57_bytes, &limits).is_err(),
            "V57 must reject non-empty V58 Tuple rows"
        );

        // Negative 2: legacy row with forged type ID fails decode validation.
        let mut forged_rows = owner_rows.clone();
        forged_rows.0[0].result_type = Some(telos_compiler_artifact::semantic::type_store::ArtifactTypeId(u32::MAX));
        let forged_bytes = splice_legacy(&v60_bytes, SEMANTIC_WORLD_SCHEMA_V58, owner_rows, &forged_rows);
        assert!(
            SemanticWorldV4::decode(&forged_bytes, &limits).is_err(),
            "legacy row with forged type ID must be rejected"
        );

        // Boundary: V59 accepts open kinded lanes while V58 rejects them.
        let mut open_kinded_world = world.clone();
        open_kinded_world
            .type_graph
            .scoped
            .push(telos_compiler_artifact::semantic::type_store::ScopedTypeV1::OpenTypePack {
                fixed: vec![],
                remainder: telos_compiler_artifact::semantic::type_store::ScopedRemainderV1::Unconstrained,
            });
        let ok_bytes = open_kinded_world.encode_v60_without_tuple_at().unwrap();
        let v59_ok_bytes = splice_legacy(&ok_bytes, SEMANTIC_WORLD_SCHEMA_V59, owner_rows, owner_rows);
        assert!(SemanticWorldV4::decode(&v59_ok_bytes, &limits).is_ok(), "V59 must accept open kinded lanes");
        let mut v58_ok_bytes = v59_ok_bytes;
        v58_ok_bytes[..4].copy_from_slice(&SEMANTIC_WORLD_SCHEMA_V58.to_le_bytes());
        assert!(SemanticWorldV4::decode(&v58_ok_bytes, &limits).is_err(), "V58 must reject open kinded lanes");
    }

    #[test]
    fn source_free_import_restores_case_trait_dispatch() {
        use telos_compiler_artifact::semantic::world::SemanticWorldV4;

        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("traits").unwrap()]));
        let source: Arc<str> = Arc::from(
            r#"
trait Eq { ==(_ other: Any) -> Bool }
trait EarlierOrder {
    <=(_ other: Self) -> Bool
    >=(_ other: Self) -> Bool
}
trait Marker { marked -> Bool }
trait OrdLike |= EarlierOrder {
    <(_ other: Self) -> Bool
    >(_ other: Self) -> Bool
}
data Comparison<Y> where Y |= Marker {
    Equal<X>(_ left: X, _ right: X) -> Comparison<Y>
        where X |= Eq
    NotEqual<X>(_ left: X, _ right: X) -> Comparison<Y>
    Greater<X>(_ left: X, _ right: X) -> Comparison<Y>
        where X |= Marker, X |= OrdLike, X |= OrdLike
}
fn equal<Y>(_ comparison: Comparison<Y>) -> Bool where Y |= Marker {
    match comparison {
        Comparison::Equal(left, right) => left == right
        Comparison::NotEqual(left, right) => left != right
        Comparison::Greater(_, _) => false
    }
}
fn greater<Y>(_ comparison: Comparison<Y>) -> Bool where Y |= Marker {
    match comparison {
        Comparison::Greater(left, right) => left > right
        Comparison::Equal(_, _) => false
        Comparison::NotEqual(_, _) => false
    }
}
fn less<Y>(_ comparison: Comparison<Y>) -> Bool where Y |= Marker {
    match comparison {
        Comparison::Greater(left, right) => left < right
        Comparison::Equal(_, _) => false
        Comparison::NotEqual(_, _) => false
    }
}
"#,
        );
        let not_equal_start = source.find("left != right").expect("fixture includes generic !=");
        let not_equal_range = (not_equal_start..not_equal_start + "left != right".len()).into();
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source.clone(), Arc::new(parsed)).unwrap().snapshot;
        assert!(!snapshot.has_errors(), "semantic diagnostics: {:#?}", snapshot.diagnostics);
        let native_case_dispatches = snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .filter(|expression| expression.case_trait_dispatch.is_some())
            .count();
        assert_eq!(native_case_dispatches, 3, "the fixture exercises Eq and two ordering requirement slots");
        let (native_equality_owner, native_equality_operation) = snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis
                    .expressions
                    .values()
                    .find(|expression| {
                        expression
                            .case_trait_dispatch
                            .as_deref()
                            .is_some_and(|dispatch| dispatch.operator == crate::checker::analysis::CaseTraitOperator::Equal)
                    })
                    .map(|expression| (analysis, expression))
            })
            .expect("the checker must issue exact case-local Eq authority for ==");
        let native_equality_dispatch = native_equality_operation.case_trait_dispatch.as_deref().unwrap();
        assert!(matches!(&native_equality_operation.status, crate::checker::analysis::AnalysisStatus::Ready));
        assert_eq!(native_equality_operation.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean);
        assert_eq!(native_equality_dispatch.operator, crate::checker::analysis::CaseTraitOperator::Equal);
        assert_ne!(native_equality_dispatch.left_expression, native_equality_dispatch.right_expression);
        for operand_id in [native_equality_dispatch.left_expression, native_equality_dispatch.right_expression] {
            let operand = snapshot
                .callable_analyses
                .values()
                .flat_map(|analysis| analysis.expressions.values())
                .find(|expression| expression.id == operand_id)
                .expect("checker records both exact Eq operands");
            assert!(matches!(&operand.status, crate::checker::analysis::AnalysisStatus::Ready));
            assert_eq!(operand.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean);
        }
        let native_not_equal_operation = snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .find(|expression| expression.range == not_equal_range)
            .expect("checker records the generic != expression");
        assert!(native_not_equal_operation.case_trait_dispatch.is_none(), "!= stays an ordinary Any.!= send");
        assert!(matches!(
            &native_not_equal_operation.status,
            crate::checker::analysis::AnalysisStatus::DynamicBoundary(_)
        ));
        assert_eq!(
            native_not_equal_operation.knowledge,
            crate::types::evidence::TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::RuntimeReflection)
        );
        let native_equality_parent = native_equality_owner
            .expressions
            .values()
            .find(|expression| expression.id == native_equality_dispatch.match_expression)
            .expect("native Equal case parent expression");
        assert!(
            matches!(&native_equality_parent.status, crate::checker::analysis::AnalysisStatus::DynamicBoundary(_)),
            "native Equal match parent should preserve its dynamic boundary: {native_equality_parent:#?}"
        );
        let native_operation = snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis.expressions.values().find(|expression| {
                    expression
                        .case_trait_dispatch
                        .as_deref()
                        .is_some_and(|dispatch| dispatch.operator == crate::checker::analysis::CaseTraitOperator::GreaterThan)
                })
            })
            .expect("the checker must issue one case-local operation certificate");
        let native_dispatch = native_operation.case_trait_dispatch.as_deref().unwrap();
        assert_eq!(native_dispatch.operator, crate::checker::analysis::CaseTraitOperator::GreaterThan);
        assert_eq!(
            native_equality_dispatch.trait_declaration,
            crate::identity::DeclarationId::new(crate::core_surface::identity::universe_module(&["traits"]), "Eq".into())
        );
        assert_eq!(native_equality_dispatch.requirement.selector, telos_common::selector::Selector::decode("==(_)"));

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        // The analysis is owned by a synthetic Universe module, so include
        // its canonical Any module in the same artifact scope. The ordinary
        // != send records Any as its selected declaration owner.
        let any_module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("any").unwrap()]));
        let scope = ArtifactProjectionScope::new([module, any_module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        world.validate(&limits).unwrap();
        let equality_record = world
            .callable_analyses
            .iter()
            .find(|record| {
                record
                    .case_trait_dispatches
                    .rows()
                    .iter()
                    .any(|certificate| certificate.operator == telos_compiler_artifact::semantic::world::CaseTraitOperatorV1::Equal)
            })
            .expect("portable Eq certificate owner");
        let equal_certificate = equality_record
            .case_trait_dispatches
            .rows()
            .iter()
            .find(|certificate| certificate.operator == telos_compiler_artifact::semantic::world::CaseTraitOperatorV1::Equal)
            .unwrap();
        assert!(matches!(
            &equality_record.expressions[equal_certificate.match_expression as usize].status,
            telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::DynamicBoundary { .. }
        ));
        // Compare every key and slot from the native layout with the very same
        // portable construction used by case-certificate validation. The
        // fixture includes an owner bound, duplicate constructor bounds, a
        // multi-member trait, and inherited requirements.
        let native_enum = snapshot.enum_semantics.enums.get(&native_dispatch.variant.owner).unwrap();
        let native_variant = snapshot.enum_semantics.variant_info(&native_dispatch.variant).unwrap();
        let native_owner_sig = native_enum.generic_signature.as_ref().unwrap();
        let native_ctor_sig = native_variant.constructor.as_ref().unwrap().generic_signature.as_ref().unwrap();
        let constraints: Vec<_> = native_owner_sig.constraints.iter().chain(native_ctor_sig.constraints.iter()).cloned().collect();
        let native_layout = crate::generic_evidence::GenericEvidenceLayout::build(&constraints, &snapshot.trait_surfaces).unwrap();
        let portable_variant = to_stable_variant_with_context(&native_dispatch.variant, &identity);
        let portable_enum = world
            .structural_contracts
            .enum_contracts
            .iter()
            .find(|row| row.owner == portable_variant.owner)
            .unwrap();
        let portable_ctor = world
            .structural_contracts
            .variant_contracts
            .iter()
            .find(|row| row.variant == portable_variant)
            .unwrap();
        let portable_layout = telos_compiler_artifact::semantic::world::case_evidence_layout_for_test(
            [
                portable_enum.generic_signature.as_ref().unwrap(),
                portable_ctor.constructor.as_ref().unwrap().generic_signature.as_ref().unwrap(),
            ],
            &world.trait_surfaces,
        );
        let native_keys: Vec<_> = native_layout
            .slots
            .iter()
            .map(|(key, slot)| {
                (
                    (
                        export_type_term(&key.conformance.subject, &types).unwrap(),
                        export_trait_ref_identity(&key.conformance.trait_ref, &types).unwrap(),
                        export_callable_requirement_identity(&key.requirement, &identity),
                    ),
                    *slot,
                )
            })
            .collect();
        let portable_keys: Vec<_> = portable_layout
            .into_iter()
            .enumerate()
            .map(|(slot, key)| (key, u16::try_from(slot).unwrap()))
            .collect();
        assert!(native_keys.len() >= 4, "fixture must exercise several evidence slots");
        assert_eq!(native_keys, portable_keys, "every native and portable evidence key and slot must agree");
        let callable_index = world
            .callable_analyses
            .iter()
            .position(|record| !record.case_trait_dispatches.is_empty())
            .expect("export one case-trait side-table row");
        let equality_callable_index = world
            .callable_analyses
            .iter()
            .position(|record| {
                record
                    .case_trait_dispatches
                    .rows()
                    .iter()
                    .any(|certificate| certificate.operator == telos_compiler_artifact::semantic::world::CaseTraitOperatorV1::Equal)
            })
            .expect("export the Eq case-trait certificate");
        let reject = |mutant: SemanticWorldV4| assert!(mutant.validate(&limits).is_err());
        for mutate in [
            Box::new(|certificate: &mut telos_compiler_artifact::semantic::world::CallableCaseTraitDispatchV1| certificate.expression = u32::MAX)
                as Box<dyn Fn(&mut telos_compiler_artifact::semantic::world::CallableCaseTraitDispatchV1)>,
            Box::new(|certificate| certificate.match_expression = u32::MAX),
            Box::new(|certificate| certificate.left_expression = u32::MAX),
            Box::new(|certificate| certificate.right_expression = u32::MAX),
            Box::new(|certificate| certificate.arm_index = u32::MAX),
            Box::new(|certificate| certificate.variant.selector = "Other(_)".into()),
            Box::new(|certificate| certificate.constructor_parameter = telos_compiler_artifact::semantic::type_store::ArtifactTypeParameterId(u32::MAX)),
            Box::new(|certificate| certificate.trait_declaration.path = vec!["Other".into()].into_boxed_slice()),
            Box::new(|certificate| certificate.requirement.selector = "<(_)".into()),
            Box::new(|certificate| certificate.requirement.side = 1),
            Box::new(|certificate| certificate.operator = telos_compiler_artifact::semantic::world::CaseTraitOperatorV1::LessThan),
            Box::new(|certificate| certificate.slot = certificate.slot.saturating_add(1)),
        ] {
            let mut mutant = world.clone();
            mutate(&mut mutant.callable_analyses[callable_index].case_trait_dispatches.rows_mut()[0]);
            reject(mutant);
        }
        let mut wrong_equality_trait = world.clone();
        wrong_equality_trait.callable_analyses[equality_callable_index].case_trait_dispatches.rows_mut()[0]
            .trait_declaration
            .path = vec!["Marker".into()].into_boxed_slice();
        reject(wrong_equality_trait);
        let mut wrong_equality_requirement_owner = world.clone();
        wrong_equality_requirement_owner.callable_analyses[equality_callable_index]
            .case_trait_dispatches
            .rows_mut()[0]
            .requirement
            .owner
            .path = vec!["Marker".into()].into_boxed_slice();
        reject(wrong_equality_requirement_owner);
        let mut wrong_equality_selector = world.clone();
        wrong_equality_selector.callable_analyses[equality_callable_index]
            .case_trait_dispatches
            .rows_mut()[0]
            .requirement
            .selector = "!=(_)".into();
        reject(wrong_equality_selector);
        let mut wrong_equality_result = world.clone();
        let equality_record = &mut wrong_equality_result.callable_analyses[equality_callable_index];
        let equality_expression = equality_record.case_trait_dispatches.rows()[0].expression;
        let expected_bool = match &equality_record.expressions[equality_expression as usize].knowledge {
            telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Known { ty, .. } => *ty,
            other => panic!("Eq operation should have a known Bool result, got {other:?}"),
        };
        let wrong_result = world
            .type_graph
            .types
            .iter()
            .enumerate()
            .find_map(|(index, entry)| match &entry.form {
                telos_compiler_artifact::semantic::type_store::TypeV1::Nominal { .. }
                    if telos_compiler_artifact::semantic::type_store::ArtifactTypeId(index as u32) != expected_bool =>
                {
                    Some(telos_compiler_artifact::semantic::type_store::ArtifactTypeId(index as u32))
                }
                _ => None,
            })
            .expect("fixture type graph contains a non-Bool nominal result");
        let telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Known { ty, .. } =
            &mut equality_record.expressions[equality_expression as usize].knowledge
        else {
            unreachable!("Eq operation was checked as Known above");
        };
        *ty = wrong_result;
        reject(wrong_equality_result);

        let false_clause = "Comparison::Greater(_, _) => false";
        let false_start = source.find(false_clause).expect("fixture has a ready Bool expression in another arm") + "Comparison::Greater(_, _) => ".len();
        let false_end = false_start + "false".len();
        let false_ordinal = world.callable_analyses[equality_callable_index]
            .expressions
            .iter()
            .find(|expression| expression.range.start == false_start as u64 && expression.range.end == false_end as u64)
            .map(|expression| expression.ordinal)
            .expect("portable callable row records the other arm's false expression");
        let false_expression = &world.callable_analyses[equality_callable_index].expressions[false_ordinal as usize];
        eprintln!(
            "hostile Eq retarget candidate ordinal={} status={:?} knowledge={:?}",
            false_ordinal, false_expression.status, false_expression.knowledge,
        );
        let mut retargeted_equality = world.clone();
        let equality_record = &mut retargeted_equality.callable_analyses[equality_callable_index];
        equality_record.case_trait_dispatches.rows_mut()[0].expression = false_ordinal;
        reject(retargeted_equality);
        let mut legacy_equality = world.clone();
        legacy_equality.callable_analyses[equality_callable_index].checked_case_operators.rows.clear();
        legacy_equality.callable_analyses[equality_callable_index].checked_case_operators.legacy = true;
        reject(legacy_equality);

        let mut wrong_equality_argument = world.clone();
        let equality_certificate = wrong_equality_argument.callable_analyses[equality_callable_index].case_trait_dispatches.rows()[0].clone();
        let wrong_argument = telos_compiler_artifact::semantic::aggregates::DeclaredTypeStateV1::Known {
            term: telos_compiler_artifact::semantic::aggregates::TypeTermV1::Canonical { ty: expected_bool },
        };
        let equality_callable = {
            let equality_surface = wrong_equality_argument
                .trait_surfaces
                .iter_mut()
                .find(|surface| surface.declaration == equality_certificate.trait_declaration)
                .expect("portable Eq trait surface");
            let equality_member = equality_surface
                .members
                .iter_mut()
                .find(|member| member.requirement == equality_certificate.requirement)
                .expect("canonical Eq requirement member");
            let parameter = &mut equality_member.signature.parameters[0];
            parameter.declared_type.state = wrong_argument.clone();
            let telos_compiler_artifact::semantic::world::ParameterContractV1::Fixed { fact } = &mut parameter.contract else {
                panic!("Eq requirement parameter has a fixed contract");
            };
            *fact = parameter.declared_type.clone();
            equality_member.callable.clone()
        };
        let equality_signature = wrong_equality_argument
            .callable_signatures
            .iter_mut()
            .find(|signature| signature.callable == equality_callable)
            .expect("canonical Eq callable signature");
        let parameter = &mut equality_signature.parameters[0];
        parameter.declared_type.state = wrong_argument.clone();
        let telos_compiler_artifact::semantic::world::ParameterContractV1::Fixed { fact } = &mut parameter.contract else {
            panic!("Eq callable parameter has a fixed contract");
        };
        *fact = parameter.declared_type.clone();
        for definition in &mut wrong_equality_argument.callable_definitions {
            if definition.callable == equality_callable {
                let parameter = &mut definition.signature.parameters[0];
                parameter.declared_type.state = wrong_argument.clone();
                let telos_compiler_artifact::semantic::world::ParameterContractV1::Fixed { fact } = &mut parameter.contract else {
                    panic!("Eq definition parameter has a fixed contract");
                };
                *fact = parameter.declared_type.clone();
            }
        }
        reject(wrong_equality_argument);

        let mut wrong_equality_signature_return = world.clone();
        let equality_certificate = wrong_equality_signature_return.callable_analyses[equality_callable_index]
            .case_trait_dispatches
            .rows()[0]
            .clone();
        let equality_expression = equality_certificate.expression;
        let equality_callable = {
            let equality_surface = wrong_equality_signature_return
                .trait_surfaces
                .iter_mut()
                .find(|surface| surface.declaration == equality_certificate.trait_declaration)
                .expect("portable Eq trait surface");
            let equality_member = equality_surface
                .members
                .iter_mut()
                .find(|member| member.requirement == equality_certificate.requirement)
                .expect("canonical Eq requirement member");
            equality_member.signature.declared_return.state = telos_compiler_artifact::semantic::aggregates::DeclaredTypeStateV1::Known {
                term: telos_compiler_artifact::semantic::aggregates::TypeTermV1::Canonical { ty: wrong_result },
            };
            equality_member.callable.clone()
        };
        let equality_signature = wrong_equality_signature_return
            .callable_signatures
            .iter_mut()
            .find(|signature| signature.callable == equality_callable)
            .expect("canonical Eq callable signature");
        equality_signature.declared_return.state = telos_compiler_artifact::semantic::aggregates::DeclaredTypeStateV1::Known {
            term: telos_compiler_artifact::semantic::aggregates::TypeTermV1::Canonical { ty: wrong_result },
        };
        for definition in &mut wrong_equality_signature_return.callable_definitions {
            if definition.callable == equality_callable {
                definition.signature.declared_return.state = telos_compiler_artifact::semantic::aggregates::DeclaredTypeStateV1::Known {
                    term: telos_compiler_artifact::semantic::aggregates::TypeTermV1::Canonical { ty: wrong_result },
                };
            }
        }
        let equality_record = &mut wrong_equality_signature_return.callable_analyses[equality_callable_index];
        let telos_compiler_artifact::semantic::world::TypeKnowledgeV1::Known { ty, .. } =
            &mut equality_record.expressions[equality_expression as usize].knowledge
        else {
            unreachable!("Eq operation was checked as Known above");
        };
        *ty = wrong_result;
        reject(wrong_equality_signature_return);
        let mut duplicate = world.clone();
        let certificate = duplicate.callable_analyses[callable_index].case_trait_dispatches.rows()[0].clone();
        duplicate.callable_analyses[callable_index].case_trait_dispatches.rows_mut().push(certificate);
        reject(duplicate);

        let mut missing_local_conformance = world.clone();
        let record = &mut missing_local_conformance.callable_analyses[callable_index];
        let match_expression = record.case_trait_dispatches.rows()[0].match_expression;
        let arm_index = record.case_trait_dispatches.rows()[0].arm_index;
        let resolution = record
            .match_resolutions
            .iter_mut()
            .find(|resolution| resolution.expression == match_expression)
            .unwrap();
        let arm = resolution.arms.iter_mut().find(|arm| arm.arm_index == arm_index).unwrap();
        let telos_compiler_artifact::semantic::world::CallablePatternV1::Variant { candidates, .. } = &mut arm.pattern else {
            panic!("fixture case is a top-level variant pattern");
        };
        candidates[0].case_instantiation.as_mut().unwrap().constraints.clear();
        reject(missing_local_conformance);

        let mut missing_case_instantiation = world.clone();
        let record = &mut missing_case_instantiation.callable_analyses[callable_index];
        let match_expression = record.case_trait_dispatches.rows()[0].match_expression;
        let arm_index = record.case_trait_dispatches.rows()[0].arm_index;
        let resolution = record
            .match_resolutions
            .iter_mut()
            .find(|resolution| resolution.expression == match_expression)
            .unwrap();
        let arm = resolution.arms.iter_mut().find(|arm| arm.arm_index == arm_index).unwrap();
        let telos_compiler_artifact::semantic::world::CallablePatternV1::Variant { candidates, .. } = &mut arm.pattern else {
            panic!("fixture case is a top-level variant pattern");
        };
        candidates[0].case_instantiation = None;
        reject(missing_case_instantiation);

        let mut wrong_rigid_binding = world.clone();
        let record = &mut wrong_rigid_binding.callable_analyses[callable_index];
        let match_expression = record.case_trait_dispatches.rows()[0].match_expression;
        let arm_index = record.case_trait_dispatches.rows()[0].arm_index;
        let resolution = record
            .match_resolutions
            .iter_mut()
            .find(|resolution| resolution.expression == match_expression)
            .unwrap();
        let arm = resolution.arms.iter_mut().find(|arm| arm.arm_index == arm_index).unwrap();
        let telos_compiler_artifact::semantic::world::CallablePatternV1::Variant { candidates, .. } = &mut arm.pattern else {
            panic!("fixture case is a top-level variant pattern");
        };
        candidates[0].case_instantiation.as_mut().unwrap().local_rigids[0].rigid = u32::MAX;
        reject(wrong_rigid_binding);

        let mut invalid_operand = world.clone();
        let record = &mut invalid_operand.callable_analyses[callable_index];
        let left_expression = record.case_trait_dispatches.rows()[0].left_expression;
        record.expressions[left_expression as usize].status = telos_compiler_artifact::semantic::world::CallableExpressionStatusV1::Invalid { cause: 0 };
        reject(invalid_operand);

        let mut invalid_operation = world.clone();
        let record = &mut invalid_operation.callable_analyses[callable_index];
        let expression = record.case_trait_dispatches.rows()[0].expression;
        record.expressions[expression as usize].causal_invalidity = telos_compiler_artifact::semantic::world::CallableCausalInvalidityV1::One { cause: 0 };
        reject(invalid_operation);

        let bytes = world.encode().unwrap();
        let decoded = SemanticWorldV4::decode_with_budget(&bytes, &limits, &mut u64::MAX.clone()).unwrap();
        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap();
        let imported_operation = imported
            .snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis.expressions.values().find(|expression| {
                    expression
                        .case_trait_dispatch
                        .as_deref()
                        .is_some_and(|dispatch| dispatch.operator == crate::checker::analysis::CaseTraitOperator::GreaterThan)
                })
            })
            .expect("source-free import must restore the checked case-local authority");
        let imported_dispatch = imported_operation.case_trait_dispatch.as_deref().unwrap();
        let imported_equality_operation = imported
            .snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis.expressions.values().find(|expression| {
                    expression
                        .case_trait_dispatch
                        .as_deref()
                        .is_some_and(|dispatch| dispatch.operator == crate::checker::analysis::CaseTraitOperator::Equal)
                })
            })
            .expect("source-free import restores exact case-local Eq authority");
        let imported_equality_dispatch = imported_equality_operation.case_trait_dispatch.as_deref().unwrap();
        let imported_equality_parent = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .find(|expression| expression.id == imported_equality_dispatch.match_expression)
            .expect("source-free import restores the DynamicBoundary match parent");
        assert!(
            matches!(&imported_equality_parent.status, crate::checker::analysis::AnalysisStatus::DynamicBoundary(_)),
            "source-free import must preserve the DynamicBoundary parent alongside exact Eq authority"
        );
        let imported_not_equal_operation = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .find(|expression| expression.range == not_equal_range)
            .expect("source-free import restores the generic != expression");
        assert!(imported_not_equal_operation.case_trait_dispatch.is_none(), "portable != remains uncertified");
        assert!(matches!(
            &imported_not_equal_operation.status,
            crate::checker::analysis::AnalysisStatus::DynamicBoundary(_)
        ));
        let imported_case_dispatches = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .filter(|expression| expression.case_trait_dispatch.is_some())
            .count();
        assert_eq!(imported_case_dispatches, 3, "source-free import must restore every certificate");
        assert_eq!(imported_operation.id.local, native_operation.id.local);
        assert_eq!(imported_equality_operation.id.local, native_equality_operation.id.local);
        assert_eq!(imported_equality_dispatch.operator, native_equality_dispatch.operator);
        assert_eq!(
            imported_equality_dispatch.match_expression.local,
            native_equality_dispatch.match_expression.local
        );
        assert_eq!(imported_equality_dispatch.arm_index, native_equality_dispatch.arm_index);
        assert_eq!(imported_equality_dispatch.variant, native_equality_dispatch.variant);
        let native_equality_parameter = snapshot.store.type_parameter(native_equality_dispatch.constructor_parameter);
        let imported_equality_parameter = imported.snapshot.store.type_parameter(imported_equality_dispatch.constructor_parameter);
        assert_eq!(imported_equality_parameter.owner, native_equality_parameter.owner);
        assert_eq!(imported_equality_parameter.index, native_equality_parameter.index);
        assert_eq!(imported_equality_dispatch.trait_declaration, native_equality_dispatch.trait_declaration);
        assert_eq!(imported_equality_dispatch.requirement, native_equality_dispatch.requirement);
        assert_eq!(imported_equality_dispatch.slot, native_equality_dispatch.slot);
        assert_eq!(imported_equality_dispatch.left_expression.local, native_equality_dispatch.left_expression.local);
        assert_eq!(
            imported_equality_dispatch.right_expression.local,
            native_equality_dispatch.right_expression.local
        );
        assert_eq!(imported_dispatch.operator, native_dispatch.operator);
        assert_eq!(imported_dispatch.match_expression.local, native_dispatch.match_expression.local);
        assert_eq!(imported_dispatch.arm_index, native_dispatch.arm_index);
        assert_eq!(imported_dispatch.variant, native_dispatch.variant);
        assert_eq!(imported_dispatch.trait_declaration, native_dispatch.trait_declaration);
        assert_eq!(imported_dispatch.requirement, native_dispatch.requirement);
        assert_eq!(imported_dispatch.slot, native_dispatch.slot);
        assert_eq!(imported_dispatch.left_expression.local, native_dispatch.left_expression.local);
        assert_eq!(imported_dispatch.right_expression.local, native_dispatch.right_expression.local);
        let native_match = snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| analysis.match_resolutions.get(&native_dispatch.match_expression))
            .expect("native match resolution belongs to the checked operation");
        let imported_match = imported
            .snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| analysis.match_resolutions.get(&imported_dispatch.match_expression))
            .expect("V50 import restores the exact match resolution");
        assert!(
            native_match.scrutinee_expression.is_some(),
            "checked match retains its exact scrutinee expression"
        );
        assert_eq!(
            imported_match.scrutinee_expression.map(|expression| expression.local),
            native_match.scrutinee_expression.map(|expression| expression.local),
            "V50 source-free import preserves the callable-local scrutinee identity"
        );
        let native_parameter = snapshot.store.type_parameter(native_dispatch.constructor_parameter);
        let imported_parameter = imported.snapshot.store.type_parameter(imported_dispatch.constructor_parameter);
        assert_eq!(imported_parameter.owner, native_parameter.owner);
        assert_eq!(imported_parameter.index, native_parameter.index);

        let native_less_operation = snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis.expressions.values().find(|expression| {
                    expression
                        .case_trait_dispatch
                        .as_deref()
                        .is_some_and(|dispatch| dispatch.operator == crate::checker::analysis::CaseTraitOperator::LessThan)
                })
            })
            .expect("checker records the second direct requirement");
        let native_less = native_less_operation.case_trait_dispatch.as_deref().unwrap();
        let imported_less_operation = imported
            .snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis.expressions.values().find(|expression| {
                    expression
                        .case_trait_dispatch
                        .as_deref()
                        .is_some_and(|dispatch| dispatch.operator == crate::checker::analysis::CaseTraitOperator::LessThan)
                })
            })
            .expect("source-free import restores the second direct requirement");
        let imported_less = imported_less_operation.case_trait_dispatch.as_deref().unwrap();
        assert_eq!(imported_less_operation.id.local, native_less_operation.id.local);
        assert_eq!(imported_less.operator, native_less.operator);
        assert_eq!(imported_less.match_expression.local, native_less.match_expression.local);
        assert_eq!(imported_less.arm_index, native_less.arm_index);
        assert_eq!(imported_less.variant, native_less.variant);
        assert_eq!(imported_less.trait_declaration, native_less.trait_declaration);
        assert_eq!(imported_less.requirement, native_less.requirement);
        assert_eq!(imported_less.slot, native_less.slot);
        assert_eq!(imported_less.left_expression.local, native_less.left_expression.local);
        assert_eq!(imported_less.right_expression.local, native_less.right_expression.local);
    }

    #[test]
    fn source_free_import_preserves_checked_case_result_binding_and_call_transfer() {
        use telos_compiler_artifact::semantic::world::SemanticWorldV4;

        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("carrier_probe").unwrap()]));
        let source: Arc<str> = Arc::from(
            r#"
trait OrderLike { >(_ other: Self) -> Bool }
data Carrier<T> { Value(_ value: T) -> Carrier<T> }
data Context { Current }
data Pair {
    Paired<T>(_ left: Carrier<T>, _ right: Carrier<T>) -> Pair where T |= OrderLike
}
fn project<T>(_ carrier: Carrier<T>, on context: Context) -> T {
    match carrier { Carrier::Value(value) => value }
}
class Compare {
    greater(_ pair: Pair) -> Bool {
        let context = Context::Current
        match pair { Pair::Paired(left, right) => {
            let first = project(left, on: context)
            first > project(right, on: context)
        } }
    }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source, Arc::new(parsed)).unwrap().snapshot;
        assert!(!snapshot.has_errors(), "semantic diagnostics: {:#?}", snapshot.diagnostics);
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();
        world.validate(&limits).unwrap();
        let owner = world
            .callable_analyses
            .iter()
            .position(|analysis| !analysis.checked_case_calls.0.is_empty())
            .expect("carrier fixture exports checked-call evidence");
        let result_owner = world
            .callable_analyses
            .iter()
            .position(|analysis| !analysis.checked_case_result_bindings.0.is_empty())
            .expect("immutable case result exports a V52 binding relation");
        let result_record = &world.callable_analyses[result_owner];
        assert_eq!(result_record.checked_case_result_bindings.0.len(), 1);
        let wire_result = &result_record.checked_case_result_bindings.0[0];
        assert!((wire_result.binding as usize) < result_record.bindings.len());
        assert!((wire_result.producer_expression as usize) < result_record.expressions.len());
        assert!((wire_result.match_expression as usize) < result_record.expressions.len());

        let native_analysis = snapshot
            .callable_analyses
            .values()
            .find(|analysis| !analysis.checked_case_result_bindings.is_empty())
            .expect("native analysis retains the immutable result relation");
        let native_result = native_analysis.checked_case_result_bindings.values().next().unwrap();
        let native_binding = native_analysis.bindings.get(&native_result.binding).expect("result binding exists");
        assert_eq!(native_binding.name.as_str(), "first");

        let mut missing_result_producer = world.clone();
        missing_result_producer.callable_analyses[result_owner].checked_case_calls.0.clear();
        assert!(
            missing_result_producer
                .validate(&limits)
                .unwrap_err()
                .to_string()
                .contains("absent checked producer")
        );
        let mut missing_result_consumer = world.clone();
        missing_result_consumer.callable_analyses[result_owner].case_trait_dispatches.rows_mut().clear();
        assert!(
            missing_result_consumer
                .validate(&limits)
                .unwrap_err()
                .to_string()
                .contains("exact case certificate dependency closure"),
            "the result producer must remain reachable through its exact case certificate"
        );
        for mutation in 0..13 {
            let mut hostile = world.clone();
            let analysis = &mut hostile.callable_analyses[owner];
            let transfer = &mut analysis.checked_case_calls.0[0];
            match mutation {
                0 => transfer.target.selector = "wrong(_)".into(),
                1 => transfer.binder.0 = u32::MAX,
                2 => transfer.constructor_parameter.0 = u32::MAX,
                3 => transfer.arguments[1].formal_index = transfer.arguments[0].formal_index,
                4 => transfer.carrier_argument_index = u32::MAX,
                5 => transfer.arguments[1].expression = transfer.arguments[0].expression,
                6 => transfer.arm_index = transfer.arm_index.wrapping_add(1),
                7 => transfer.match_expression = u32::MAX,
                8 => {
                    // Keep the exact target, binder, case certificate and
                    // specialization. Substitute the independently typed
                    // context's result knowledge for the checked call's
                    // case-relative return: the persisted relation must fail.
                    let call = transfer.expression as usize;
                    let context = transfer.arguments[1].expression as usize;
                    let wrong_result = analysis.expressions[context].knowledge.clone();
                    assert_ne!(analysis.expressions[call].knowledge, wrong_result);
                    analysis.expressions[call].knowledge = wrong_result;
                }
                9 => transfer.binder = transfer.constructor_parameter,
                10 => transfer.constructor_parameter = transfer.binder,
                11 => transfer.carrier_argument_index = 1,
                12 => {
                    // Swap formal coordinates alongside carrier_argument_index
                    // so the carrier points to the context expression even
                    // though its formal index matches the carrier formal.
                    transfer.arguments[0].formal_index = 1;
                    transfer.arguments[1].formal_index = 0;
                    transfer.carrier_argument_index = 1;
                }
                _ => unreachable!(),
            }
            let error = hostile
                .validate(&limits)
                .expect_err(&format!("hostile V52 transfer mutation {mutation} must be rejected"));
            let detail = error.to_string();
            let expected_fragment = match mutation {
                0 => "exact ready callable expression",
                1 => "binder is absent",
                2 | 10 => "disagree with its case parameter",
                3 | 5 => "argument mapping is not exact and unique",
                4 => "argument inventory or carrier is invalid",
                6 | 7 => "outside the exact case certificate dependency closure",
                8 => "disagree with its case parameter",
                9 => "exact proper-type callee parameter",
                11 => "does not map to the target's certified carrier formal",
                12 => "carrier actual type disagrees with the target's carrier formal",
                _ => unreachable!(),
            };
            assert!(
                detail.contains(expected_fragment),
                "hostile V52 transfer mutation {mutation} rejected for unexpected reason: {detail}"
            );
        }
        // Valid one-to-one semantic argument/formal permutations must remain
        // admissible in the semantic world (the narrower executable profile restricts order).
        {
            let mut permuted = world.clone();
            let transfer = &mut permuted.callable_analyses[owner].checked_case_calls.0[0];
            transfer.arguments.swap(0, 1);
            transfer.arguments[0].argument_index = 0;
            transfer.arguments[1].argument_index = 1;
            transfer.carrier_argument_index = 1;
            permuted.validate(&limits).expect("valid semantic argument permutation must remain admissible");
        }
        let bytes = world.encode().expect("V52 checked case result binding encodes");
        assert_eq!(
            bytes,
            world.clone().encode().expect("repeat V52 semantic-world encoding"),
            "serialization is deterministic"
        );
        let decoded = SemanticWorldV4::decode_with_budget(&bytes, &limits, &mut u64::MAX.clone()).unwrap();
        assert_eq!(
            decoded.callable_analyses[result_owner].checked_case_result_bindings,
            result_record.checked_case_result_bindings
        );
        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap();

        fn transfers(snapshot: &crate::SemanticSnapshot) -> Vec<(usize, &crate::checker::analysis::CheckedCaseCallTransfer)> {
            let mut transfers = snapshot
                .callable_analyses
                .values()
                .flat_map(|analysis| analysis.expressions.values())
                .filter_map(|expression| {
                    expression
                        .checked_case_call_transfer
                        .as_ref()
                        .map(|transfer| (expression.range.start, transfer))
                })
                .collect::<Vec<_>>();
            transfers.sort_by_key(|(start, _)| *start);
            transfers
        }
        let native = transfers(&snapshot);
        let restored = transfers(&imported.snapshot);
        assert_eq!(native.len(), 2, "both operands carry checked-call authority");
        assert_eq!(restored.len(), native.len());
        for ((native_start, native), (restored_start, restored)) in native.iter().zip(&restored) {
            assert_eq!(restored_start, native_start);
            assert_eq!(restored.target, native.target);
            assert_eq!(restored.match_expression.local, native.match_expression.local);
            assert_eq!(restored.arm_index, native.arm_index);
            assert_eq!(restored.variant, native.variant);
            let native_binder = snapshot.store.type_parameter(native.binder);
            let restored_binder = imported.snapshot.store.type_parameter(restored.binder);
            assert_eq!(
                (restored_binder.owner.clone(), restored_binder.index),
                (native_binder.owner.clone(), native_binder.index)
            );
            let native_subject = snapshot.store.type_parameter(native.constructor_parameter);
            let restored_subject = imported.snapshot.store.type_parameter(restored.constructor_parameter);
            assert_eq!(
                (restored_subject.owner.clone(), restored_subject.index),
                (native_subject.owner.clone(), native_subject.index)
            );
            assert_eq!(restored.argument_bindings.len(), 2);
            for (expected, actual) in native.argument_bindings.iter().zip(restored.argument_bindings.iter()) {
                assert_eq!(
                    (actual.argument_index, actual.formal_index, actual.argument_expression.local),
                    (expected.argument_index, expected.formal_index, expected.argument_expression.local)
                );
            }
            assert_eq!((restored.carrier.argument_index, restored.carrier.formal_index), (0, 0));
            assert_eq!(
                (restored.argument_bindings[1].argument_index, restored.argument_bindings[1].formal_index),
                (1, 1)
            );
            assert_eq!(restored.carrier.argument_expression.local, native.carrier.argument_expression.local);
        }

        let restored_analysis = imported
            .snapshot
            .callable_analyses
            .values()
            .find(|analysis| !analysis.checked_case_result_bindings.is_empty())
            .expect("source-free import restores the immutable result relation");
        let restored_binding = restored_analysis
            .bindings
            .values()
            .find(|binding| binding.name.as_str() == native_binding.name.as_str())
            .expect("imported result binding identity is present");
        let restored_result = restored_analysis
            .checked_case_result_bindings
            .get(&restored_binding.binding)
            .expect("imported result binding maps to its producer relation");
        assert_eq!(restored_result.binding, restored_binding.binding, "binding identity matches relocated binding");
        assert_eq!(restored_result.binding.0, wire_result.binding, "binding ordinal survives export/import");
        assert_eq!(
            restored_result.producer.local, native_result.producer.local,
            "producer expression identity survives export/import"
        );
        assert_eq!(restored_result.match_expression.local, native_result.match_expression.local);
        assert_eq!(restored_result.arm_index, native_result.arm_index);
        assert_eq!(restored_result.variant, native_result.variant);
        let restored_producer = restored_analysis
            .expressions
            .get(&restored_result.producer)
            .expect("imported producer expression identity resolves");
        let restored_transfer = restored_producer
            .checked_case_call_transfer
            .as_ref()
            .expect("imported producer retains its checked-call certificate");
        assert_eq!(restored_transfer.match_expression, restored_result.match_expression);
        assert_eq!(restored_transfer.arm_index, restored_result.arm_index);
        assert_eq!(restored_transfer.variant, restored_result.variant);
        assert_eq!(restored_transfer.constructor_parameter, restored_result.constructor_parameter);
        let restored_dispatch = restored_analysis
            .expressions
            .values()
            .find_map(|expression| expression.case_trait_dispatch.as_deref())
            .expect("source-free import restores the consuming case certificate");
        assert!(
            [restored_dispatch.left_expression, restored_dispatch.right_expression].iter().any(|operand| {
                restored_analysis
                    .expressions
                    .get(operand)
                    .is_some_and(|expression| expression.binding_read == Some(restored_result.binding))
            }),
            "the consuming case certificate still reads the imported result binding"
        );
        let native_parameter = snapshot.store.type_parameter(native_result.constructor_parameter);
        let restored_parameter = imported.snapshot.store.type_parameter(restored_result.constructor_parameter);
        assert_eq!(
            (&restored_parameter.owner, restored_parameter.index),
            (&native_parameter.owner, native_parameter.index)
        );
    }

    #[test]
    fn elaborated_supertrait_surfaces_round_trip_through_the_semantic_world() {
        use telos_compiler_artifact::semantic::world::{SemanticWorldV4, TraitRequirementOriginV1};

        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("supertrait_probe").unwrap()]));
        let source: Arc<str> = Arc::from(
            "trait Parent<T: Type> { accept(_ value: T) -> Int }\n\
             trait Marker {}\n\
             trait Child |= Parent<Int> + Parent<String> + Marker {}\n",
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source, Arc::new(parsed)).unwrap().snapshot;
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let world =
            export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).expect("an elaborated supertrait surface exports");

        let child = world
            .trait_surfaces
            .iter()
            .find(|surface| surface.declaration.path.last().map(AsRef::as_ref) == Some("Child"))
            .expect("Child surface is exported");
        assert_eq!(
            child.direct_supertraits.len(),
            3,
            "direct edges, including the memberless marker, are persisted"
        );
        assert_eq!(child.transitive_supertraits.len(), 3, "both Parent applications and Marker form the closure");
        let [inherited] = child.members.as_slice() else {
            panic!("one trait-owned requirement is inherited: {:?}", child.members);
        };
        let TraitRequirementOriginV1::Inherited { application, additional } = &inherited.origin else {
            panic!("the inherited member records its provenance");
        };
        assert_eq!(additional.len(), 1, "the second Parent application keeps its own contract");
        assert_ne!(application, &additional[0].application);
        assert_ne!(
            inherited.signature.parameters, additional[0].signature.parameters,
            "contracts are specialized per application"
        );

        let bytes = world.encode().expect("the elaborated world validates and encodes");
        let decoded = SemanticWorldV4::decode_with_budget(&bytes, &limits, &mut u64::MAX.clone()).expect("the elaborated world decodes");
        assert_eq!(
            decoded.trait_surfaces, world.trait_surfaces,
            "supertrait edges and inherited provenance survive the wire"
        );

        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).expect("the elaborated world imports");
        let child_decl = snapshot
            .trait_surfaces
            .iter()
            .find(|(_, s)| s.declaration.name.as_ref() == "Child")
            .unwrap()
            .0
            .clone();
        let imported_child = imported
            .snapshot
            .trait_surfaces
            .get(&child_decl)
            .expect("imported snapshot contains Child trait surface");
        assert_eq!(imported_child.direct_supertraits.len(), 3);
        assert_eq!(imported_child.transitive_supertraits.len(), 3);
        let orig_child = snapshot.trait_surfaces.get(&child_decl).unwrap();
        assert_eq!(
            crate::db::fingerprint::trait_surface_product_fingerprint(orig_child, &snapshot.store),
            crate::db::fingerprint::trait_surface_product_fingerprint(imported_child, &imported.snapshot.store),
            "re-imported trait surface product fingerprint matches the original"
        );
    }

    #[test]
    fn existential_alias_and_dispatch_site_round_trip_through_the_semantic_world() {
        use telos_compiler_artifact::semantic::type_store::TypeV1;
        use telos_compiler_artifact::semantic::world::{CallableTraitDispatchSiteV1, SemanticWorldV4};

        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("existential_probe").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(
            "trait Error { message -> String }\n\
             type AnyError = any Error\n\
             class Boom {}\n\
             impl Error for Boom {\n  message -> String { \"boom\" }\n}\n\
             class Probe {\n  Self.describe(_ error: AnyError) -> String { error.message }\n  Self.pack(_ boom: Boom) -> AnyError { boom }\n}\n",
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source, Arc::new(parsed)).unwrap().snapshot;
        assert!(
            snapshot.all_diagnostics().next().is_none(),
            "{:#?}",
            snapshot.all_diagnostics().collect::<Vec<_>>()
        );
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits)
            .expect("an existential alias and its dispatch site export");

        // The bodyless requirement is consumed by a conformance plan. It must
        // own an ordinary signature row for its declaration-contract query,
        // without acquiring a definition or a synthetic checked body.
        let error_trait = snapshot.trait_surfaces.iter().find(|(id, _)| id.name.as_ref() == "Error").unwrap().1;
        let (_, requirement) = error_trait.iter().next().unwrap();
        assert!(!requirement.default_present);
        let requirement_id = &requirement.callable;
        let contract = snapshot
            .callable_declaration_contracts
            .get(requirement_id)
            .expect("bodyless requirement contract");
        let signature = snapshot
            .callable_signatures
            .get(requirement_id)
            .expect("bodyless requirement canonical signature");
        assert_eq!(contract, &signature.declaration_contract());
        assert_eq!(signature.return_validation, requirement.signature.return_validation);
        assert!(signature.inferred_return.is_none());
        assert!(snapshot.callable_definitions.get(requirement_id).is_none());
        assert!(snapshot.callable_analyses.get(requirement_id).is_none());
        let stable_requirement = to_stable_callable_with_context(requirement_id, &identity);
        assert!(world.callable_signatures.iter().any(|row| row.callable == stable_requirement));

        assert!(
            world.type_graph.types.iter().any(
                |entry| matches!(&entry.form, TypeV1::Existential { trait_arguments, associated, .. } if trait_arguments.is_empty() && associated.is_empty())
            ),
            "the existential type is exported as TypeV1::Existential"
        );
        let sites: Vec<_> = world
            .callable_analyses
            .iter()
            .flat_map(|analysis| analysis.expressions.iter())
            .filter_map(|expression| expression.trait_dispatch.as_deref())
            .filter(|site| matches!(site, CallableTraitDispatchSiteV1::Existential { .. }))
            .collect();
        assert_eq!(sites.len(), 1, "the `error.message` send is recorded as an existential dispatch site");
        let coercions: Vec<_> = world
            .callable_analyses
            .iter()
            .flat_map(|analysis| analysis.existential_coercions.iter())
            .collect();
        assert_eq!(coercions.len(), 1, "returning a `Boom` as `AnyError` is recorded as one existential coercion");
        assert!(matches!(
            coercions[0].kind,
            telos_compiler_artifact::semantic::world::CallableExistentialCoercionKindV1::Pack
        ));

        let bytes = world.encode().expect("the existential world validates and encodes");
        let decoded = SemanticWorldV4::decode_with_budget(&bytes, &limits, &mut u64::MAX.clone()).expect("the existential world decodes");
        assert_eq!(decoded.type_graph, world.type_graph, "existential types survive the wire");
        assert_eq!(
            decoded.callable_analyses, world.callable_analyses,
            "existential dispatch sites survive the wire"
        );

        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).expect("the existential world imports");
        let imported_contract = imported
            .snapshot
            .callable_declaration_contracts
            .get(requirement_id)
            .expect("relocated requirement contract");
        assert_eq!(
            crate::db::fingerprint::callable_declaration_contract_product_fingerprint(imported_contract, &imported.snapshot.store),
            crate::db::fingerprint::callable_declaration_contract_product_fingerprint(contract, &snapshot.store),
        );
        assert!(imported.snapshot.callable_definitions.get(requirement_id).is_none());
        let imported_coercions: Vec<_> = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.existential_coercions.values().cloned())
            .collect();
        assert_eq!(imported_coercions.len(), 1, "re-imported snapshot retains the Pack coercion");
        assert_eq!(imported_coercions[0].kind, crate::checker::existential_coercion::ExistentialCoercionKind::Pack);
        let imported_sites: Vec<_> = imported
            .snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .filter_map(|expr| expr.trait_dispatch.as_ref())
            .filter(|site| matches!(site, crate::trait_dispatch::TraitDispatchSite::Existential(_)))
            .collect();
        assert_eq!(imported_sites.len(), 1, "re-imported snapshot retains the existential dispatch site");
    }

    #[test]
    fn callable_definition_export_preserves_canonical_effective_signature() {
        use crate::identity::{CallableId, DeclarationId, DispatchSide};
        use crate::signature::ReturnContractValidation;
        use crate::types::evidence::EvidenceStatus;
        use telos_compiler_artifact::semantic::world::SemanticWorldV4;

        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("callable_definition_probe").unwrap(),
        ]));
        // Primary declaration bodies do not populate the session\u0027s accepted
        // impl-definition table. Exercise the actual admitted definition path.
        let source: Arc<str> = Arc::from("class Api {}\nimpl Api { Self.value() -> Int { 1 } }\n");
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source, Arc::new(parsed)).unwrap().snapshot;
        assert!(!snapshot.has_errors());
        let callable = CallableId::new(
            DeclarationId::new(module.clone(), "Api".into()),
            telos_common::selector::Selector::method("value", []).unwrap(),
            DispatchSide::Class,
        );
        let signature = snapshot.callable_signatures.get(&callable).expect("canonical effective signature");
        let definition = snapshot.callable_definitions.get(&callable).expect("accepted inherent definition");
        assert!(matches!(&definition.origin, crate::impls::CallableDefinitionOrigin::InherentImpl(_)));
        assert!(
            snapshot.callable_analyses.get(&callable).is_some(),
            "admitted callable must have a checked body"
        );
        assert_eq!(signature.return_validation, ReturnContractValidation::Satisfied(EvidenceStatus::Established));
        assert_ne!(signature.return_validation, definition.contract.initial_return_validation());
        let original_fingerprint = crate::db::fingerprint::callable_definition_product_fingerprint(definition, &snapshot.store);

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();
        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).expect("certified callable definition exports");
        let stable = to_stable_callable_with_context(&callable, &identity);
        let row = world.callable_signatures.iter().find(|row| row.callable == stable).unwrap();
        let definition_row = world.callable_definitions.iter().find(|row| row.callable == stable).unwrap();
        assert_eq!(&definition_row.signature, row);
        assert_eq!(row.return_validation, export_return_validation(signature.return_validation));

        // A declaration contract appears both as a reusable root and as
        // dependency evidence. Both paths must hash the same portable row,
        // excluding body-derived effective signature fields.
        use telos_compiler_artifact::query::{
            DependencyEvidenceEntryV4, PortableQueryKeyV1, PortableQueryKindV1, PortableQueryOwnerKeyV1, PortableQueryProductFamilyV1, QueryImageV4,
            QueryProductRefV3, QueryRootEntryV4,
        };
        let owner = PortableQueryOwnerKeyV1::Callable(stable.clone());
        let key = PortableQueryKeyV1 {
            kind: PortableQueryKindV1::CallableDeclarationContract,
            owner: owner.clone(),
        };
        let row_index = world.callable_signatures.iter().position(|row| row.callable == stable).unwrap() as u32;
        let mut queries = QueryImageV4 {
            supported_roots: vec![QueryRootEntryV4 {
                key: key.clone(),
                product: QueryProductRefV3 {
                    family: PortableQueryProductFamilyV1::CallableSignature,
                    row_index,
                },
                input_fingerprint: 0,
                product_fingerprint: 0,
                dependency_indices: vec![],
            }],
            dependency_evidence: vec![DependencyEvidenceEntryV4 {
                key,
                stable_aggregate_owner: owner,
                product_fingerprint: 0,
            }],
        };
        queries
            .refresh_portable_structural_fingerprints_v4(&world)
            .expect("portable callable contract dependency evidence");
        let product = queries.supported_roots[0].product_fingerprint;
        assert_eq!(queries.dependency_evidence[0].product_fingerprint, product);
        queries.validate_portable_structural_fingerprints_v4(&world).unwrap();

        let v3 = world.to_v3_for_validation();
        let mut legacy = queries.clone();
        legacy.refresh_portable_structural_fingerprints(&v3).unwrap();
        assert_eq!(legacy, queries, "shared V3/V4 contract fingerprint projection");
        legacy.validate_portable_structural_fingerprints(&v3).unwrap();

        let mut changed_effective = world.clone();
        changed_effective.callable_signatures[row_index as usize].return_validation = export_return_validation(definition.contract.initial_return_validation());
        queries.validate_portable_structural_fingerprints_v4(&changed_effective).unwrap();

        let mut tampered = queries.clone();
        tampered.dependency_evidence[0].product_fingerprint ^= 1;
        assert!(tampered.validate_portable_structural_fingerprints_v4(&world).is_err());

        let mut missing = world.clone();
        missing.callable_signatures.remove(row_index as usize);
        assert!(telos_compiler_artifact::query::portable_structural_dependency_product_fingerprint_v4(&queries.dependency_evidence[0].key, &missing,).is_err());
        let mut duplicate = world.clone();
        duplicate.callable_signatures.push(row.clone());
        assert!(
            telos_compiler_artifact::query::portable_structural_dependency_product_fingerprint_v4(&queries.dependency_evidence[0].key, &duplicate,).is_err()
        );

        let bytes = world.encode().unwrap();
        let decoded = SemanticWorldV4::decode_with_budget(&bytes, &limits, &mut u64::MAX.clone()).unwrap();
        assert_eq!(decoded.callable_definitions, world.callable_definitions);
        assert_eq!(decoded.callable_signatures, world.callable_signatures);

        // Strict equality remains an integrity boundary even though the native
        // definition owns only the declaration contract.
        let mut malformed = decoded.clone();
        let bad = malformed.callable_definitions.iter_mut().find(|row| row.callable == stable).unwrap();
        bad.signature.return_validation = export_return_validation(definition.contract.initial_return_validation());
        let error = malformed.validate(&limits).expect_err("mismatched effective signature must be rejected");
        assert!(matches!(&error, ArtifactError::Validation(ValidationError::ReferentialIntegrity(_))));
        assert!(error.to_string().contains("return_validation"));

        let imported = crate::artifact::import::validate_and_import_semantic_world(decoded, &limits).unwrap();
        let imported_signature = imported.snapshot.callable_signatures.get(&callable).unwrap();
        let imported_definition = imported.snapshot.callable_definitions.get(&callable).unwrap();
        assert_eq!(imported_signature.return_validation, signature.return_validation);
        assert_eq!(imported_definition.contract, imported_signature.declaration_contract());
        assert_eq!(
            crate::db::fingerprint::callable_definition_product_fingerprint(imported_definition, &imported.snapshot.store),
            original_fingerprint,
        );
    }

    #[test]
    fn scoped_package_semantic_and_query_exports_use_publishing_identity() {
        let project = ResolvedProjectId::from_raw(721);
        let module = ModuleId::resolved(
            project,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("artifact_probe").unwrap()]),
        );
        let source: Arc<str> = Arc::from("class Probe { Self.run() -> Int = 1 }\n");
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source, Arc::new(parsed)).unwrap().snapshot;
        let callable = snapshot
            .callable_signatures
            .iter()
            .map(|(callable, _)| callable)
            .find(|callable| callable.module() == &module)
            .expect("fixture must publish a package-owned callable signature")
            .clone();
        let signature = snapshot.callable_signatures.get(&callable).unwrap().clone();

        let project_universe = ProjectUniverse::new();
        let package_identity = StableProjectRef::Package {
            package: "artifact-probe".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([0x71; 16]),
        };
        let identity = StableIdentityContext::publishing(&project_universe, project, &package_identity);
        let scope = ArtifactProjectionScope::new([module]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();

        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let semantic_world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();

        let key = QueryKey::CallableSignature(callable);
        let query_product_fingerprint = crate::db::fingerprint::callable_signature_product_fingerprint(&signature, &snapshot.store);
        let query_entry = CanonicalQueryEntry {
            input_fingerprint: crate::db::fingerprint::callable_signature_input_fingerprint(&signature, &snapshot.store),
            product_fingerprint: query_product_fingerprint,
            dependencies: Arc::from([]),
            product: Arc::new(SemanticProduct::CallableSignature(Arc::new(CallableSignatureProduct::new(
                Arc::new(signature),
                Arc::from([]),
            )))),
        };
        let mut allocations = AllocationBudget::new(usize::MAX);
        let entries = CanonicalQueryEntries::from_loaded_entries(vec![(key, query_entry)], &mut allocations).unwrap();
        let queries = CanonicalSemanticQueryImage::from_loaded_artifact_entries(
            CanonicalSemanticWorldId::for_source_world(1, Arc::new(BTreeMap::new())),
            entries,
            snapshot.store.clone(),
            snapshot.static_values.clone(),
            &mut allocations,
        )
        .unwrap();
        let query_image = export_query_image_v4_scoped(
            &scope,
            &queries,
            &CanonicalDependencyFingerprints::Source(BTreeMap::<QueryKey, ProductFingerprint>::new()),
            &module_world,
            &semantic_world,
            &identity,
            &limits,
        )
        .unwrap();

        // `Self.run` only; stateless classes without a primary header or explicit `init`
        // no longer synthesize an implicit default initializer or class-side `call()`.
        assert_eq!(semantic_world.callable_signatures.len(), 1);
        assert_eq!(query_image.supported_roots.len(), 1);
        let emitted = format!("{semantic_world:?}{query_image:?}");
        assert!(emitted.contains("Package"), "package-owned rows must use publishing identity");
        assert!(!emitted.contains("SourceArtifact"), "package exports must not leak source paths or provenance");
        assert!(!emitted.contains("Session"), "package export must not substitute a session identity");
    }

    #[test]
    fn module_function_route_dependencies_do_not_block_required_query_exports() {
        let project = ResolvedProjectId::from_raw(722);
        let module = ModuleId::resolved(
            project,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("artifact_functions").unwrap()]),
        );
        // Single-module interface extraction rejects module functions, so the
        // fixture is built through the workspace session, which publishes them.
        let source = "fn helper(_ value: Int) -> Int = value\nfn applyHelper(_ value: Int) -> Int = module.helper(value)\nfn pi -> Int = 1\n";
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let linked_module = telos_modules::linker::LinkedModule {
            interface: telos_modules::interface::LinkedModuleInterface {
                module: module.clone(),
                kind: telos_modules::source::ModuleKind::Module,
                routes: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
                metadata: telos_modules::metadata::ModuleMetadata::default(),
            },
            bindings: telos_modules::linker::ModuleBindingLayout::default(),
            linked_reads: Vec::new(),
            runtime_dependencies: Vec::new(),
        };
        let linked = Arc::new(telos_modules::linker::LinkedProgram {
            universe: Arc::new(ProjectUniverse::new()),
            modules: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(module.clone(), linked_module)])),
            graphs: telos_modules::graph::ModuleGraphs::default(),
            entry: module.clone(),
            initialization_order: vec![module.clone()],
        });
        let unit = Arc::new(crate::source::ParsedModuleUnit::new(
            module.clone(),
            telos_modules::source::ModuleKind::Module,
            None,
            Arc::from(source),
            Arc::new(parsed.program),
        ));
        // Module-function interface extraction is fail-closed, so the fixture
        // supplies an empty unlinked interface, as the advisory integration tests do.
        let empty_interface = telos_modules::interface::UnlinkedModuleInterface {
            id: module.clone(),
            kind: telos_modules::source::ModuleKind::Module,
            declarations: Default::default(),
            routes: Default::default(),
            route_patterns: Vec::new(),
            imports: Vec::new(),
            exposed_children: Default::default(),
            metadata: telos_modules::metadata::ModuleMetadata::default(),
        };
        let interfaces = BTreeMap::from([(module.clone(), empty_interface)]);
        let mut input = crate::workspace::SemanticWorkspaceInput::new(Arc::clone(&linked), BTreeMap::from([(module.clone(), unit)]), 1).with_interfaces(
            interfaces
                .clone()
                .into_iter()
                .map(|(module, interface)| (module, Arc::new(interface)))
                .collect(),
        );
        input.topology = Some(Arc::new(telos_modules::topology::ModuleTopology::from_parts(
            telos_modules::stabilization::ResolverGeneration(input.generation),
            &input.linked.universe,
            &interfaces,
            &BTreeMap::new(),
        )));
        let package_topology = Arc::clone(input.topology.as_ref().expect("fixture topology"));
        let mut session = crate::session::SemanticWorkspaceSession::new();
        let update = session.update(input).expect("module function fixture should analyze");
        let snapshot = &update.snapshot;
        let is_holder = |callable: &crate::identity::CallableId| crate::artifact::projection::is_module_behavior_callable(callable);
        assert!(
            snapshot.callable_signatures.iter().any(|(callable, _)| is_holder(callable)),
            "fixture must publish a module-function signature"
        );
        let expected_rows = snapshot.callable_signatures.iter().filter(|(callable, _)| callable.module() == &module).count();
        assert!(expected_rows >= 2, "fixture must keep module-function signatures exportable");

        let project_universe = ProjectUniverse::new();
        let package_identity = StableProjectRef::Package {
            package: "artifact-functions".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([0x72; 16]),
        };
        let identity = StableIdentityContext::publishing(&project_universe, project, &package_identity);
        let scope = ArtifactProjectionScope::new([module.clone()]);
        let projection = ArtifactSemanticProjection::new(snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        statics.close_graph(&snapshot.static_values, &types, &limits).unwrap();

        let module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let semantic_world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, &[], &limits).unwrap();

        // An exact same-module call is an expression/body dependency. It must
        // not become a dependency of the required, body-independent signature
        // root exported for the caller.
        let helper_selector = telos_common::selector::Selector::method("helper", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let caller_selector = telos_common::selector::Selector::method("applyHelper", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let behavior_owner = crate::identity::module_behavior_declaration(module.clone());
        let caller = crate::identity::CallableId::new(behavior_owner, caller_selector, crate::identity::DispatchSide::Instance);
        let route_key = QueryKey::ModuleBehaviorRoute(module.clone(), helper_selector);
        let body_key = QueryKey::CallableBody(caller.clone());
        let signature_key = QueryKey::CallableSignature(caller.clone());
        let body_edges = session
            .db()
            .index()
            .dependencies_of(&body_key)
            .expect("the module-function body has recorded dependencies");
        assert!(
            body_edges.iter().any(|edge| edge.dependency == route_key),
            "the exact internal route belongs to the caller body dependency graph"
        );
        let signature_edges = session.db().index().dependencies_of(&signature_key).unwrap_or(&[]);
        assert!(
            signature_edges.iter().all(|edge| edge.dependency != route_key),
            "a body-only route must not enter the required signature root closure"
        );

        let package_interfaces = telos_modules::authority::ModuleAuthorityMap::Source(
            interfaces
                .iter()
                .map(|(module, interface)| (module.clone(), Arc::new(interface.clone())))
                .collect::<BTreeMap<_, _>>(),
        );
        let package_modules =
            telos_modules::canonical_products::CanonicalExternalModuleWorld::from_parts(Arc::clone(&linked), package_interfaces, package_topology)
                .expect("package module authority is complete");

        let mut artifact_allocations = AllocationBudget::new(usize::MAX);
        let external_queries = ExternalSemanticQueryCatalogue::from_generations_with_allocation_budget(Vec::new(), &mut artifact_allocations)
            .expect("source-only package has an empty external query catalogue");

        let query_world =
            CanonicalSemanticWorldId::for_source_world(snapshot.generation, Arc::new(BTreeMap::from([(module.clone(), Arc::<str>::from(source))])));
        let canonical_queries =
            CanonicalSemanticQueryImage::freeze_scoped_with_db_fallback(session.db(), query_world, snapshot, &package_modules, &scope, &external_queries)
                .expect("source-backed package query roots are closed");
        assert!(
            canonical_queries.census().rejections.contains_key(&route_key),
            "internal route products remain process-local artifact evidence"
        );
        assert_eq!(
            canonical_queries.census().rejections.get(&route_key),
            Some(&crate::canonical_image::QueryFreezeRejection::UnsupportedQueryKind)
        );
        assert!(
            !canonical_queries.entries().any(|(key, _)| key == &body_key),
            "the expression body is not a reusable artifact query root"
        );
        assert_eq!(
            canonical_queries.census().rejections.get(&body_key),
            Some(&crate::canonical_image::QueryFreezeRejection::NegativeLocalCandidateSet)
        );
        let dependency_fingerprints = crate::canonical_image::aggregate_dependency_fingerprints_scoped_with_db_fallback(
            session.db(),
            snapshot,
            &canonical_queries,
            &scope,
            &external_queries,
        )
        .expect("package dependency fingerprints are source-free");
        let query_image = export_query_image_v4_scoped(
            &scope,
            &canonical_queries,
            &dependency_fingerprints,
            &module_world,
            &semantic_world,
            &identity,
            &limits,
        )
        .expect("required package signature roots remain export-closed");
        let stable_caller = crate::metadata::stable_identity::to_stable_callable_with_context(&caller, &identity.for_query_fingerprints());
        assert!(query_image.supported_roots.iter().any(|root| {
            root.key.kind == telos_compiler_artifact::query::PortableQueryKindV1::CallableSignature
                && root.key.owner == telos_compiler_artifact::query::PortableQueryOwnerKeyV1::Callable(stable_caller.clone())
        }));
        assert!(!query_image.supported_roots.iter().any(|root| {
            root.key.kind == telos_compiler_artifact::query::PortableQueryKindV1::CallableBody
                || root.key.kind == telos_compiler_artifact::query::PortableQueryKindV1::ModuleBehaviorRoute
        }));

        assert_eq!(semantic_world.callable_signatures.len(), expected_rows);
        let emitted = format!("{semantic_world:?}");
        assert!(emitted.contains("module-behavior"), "module-function signature rows must enter package exports");
    }
}

/// The durable boundary rejects universes that contain session-sequential
/// project ids and accepts package-identity numbering.
#[cfg(test)]
mod durable_numbering_tests {
    use super::*;
    use crate::canonical_image::{CanonicalDependencyFingerprints, CanonicalQueryEntries, CanonicalSemanticQueryImage, CanonicalSemanticWorldId};
    use crate::metadata::stable_identity::StableIdentityContext;
    use crate::types::store::artifact::TypeExportContext;
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::sync::Arc;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath, ProjectUniverse, ResolvedProjectRealization, ResolvedProjectSpec, package_project_id};
    use telos_type_meta::allocation::AllocationBudget;

    fn component(name: &str) -> ModuleComponent {
        ModuleComponent::from_identifier(name).expect("component")
    }

    fn package_tree(root: &Path, name: &str) -> std::path::PathBuf {
        let dir = root.join(name);
        std::fs::create_dir_all(dir.join("src")).expect("create src");
        std::fs::write(dir.join("src/.telos"), "").expect("write .telos");
        dir
    }

    fn spec(name: &str, dir: &Path) -> ResolvedProjectSpec {
        ResolvedProjectSpec {
            name: name.into(),
            version: "1.0.0".into(),
            namespace: component(name),
            realization: ResolvedProjectRealization::Source {
                root_dir: dir.to_path_buf(),
                source_root: dir.join("src"),
                entry: None,
            },
            dependencies: Vec::new(),
        }
    }

    /// A universe whose only project took the next sequential id.
    fn sequential_universe(root: &Path) -> ProjectUniverse {
        let dir = package_tree(root, "sequential");
        let mut universe = ProjectUniverse::new();
        universe.load_synthetic_root("sequential", dir.join("src"), "main").expect("synthetic root");
        assert!(!universe.is_durable_numbered());
        universe
    }

    /// A universe whose projects all took package-identity ids.
    fn package_universe(root: &Path, order: &[&str]) -> ProjectUniverse {
        let specs = order.iter().map(|name| spec(name, &package_tree(root, name))).collect::<Vec<_>>();
        let mut universe = ProjectUniverse::new();
        universe.register_resolved_project_graph(&specs).expect("register");
        for project in universe.projects().to_vec() {
            let stable = telos_type_meta::identity::StableProjectRef::Package {
                package: project.name.into(),
                version: "1.0.0".into(),
                artifact_fingerprint: telos_type_meta::fingerprint::Fingerprint128([1; 16]),
            };
            let receipt = telos_modules::ValidatedPackageAuthorityReceipt::from_trusted_resolver(
                stable.clone(),
                telos_compiler_artifact::digest::ArtifactDigest::ZERO,
                project.id,
            )
            .unwrap();
            universe.register_package_authority_receipt(&stable, receipt, None).unwrap();
        }
        assert!(universe.is_durable_numbered());
        universe
    }

    fn is_non_durable<T>(result: &Result<T, ArtifactError>) -> bool {
        matches!(result, Err(ArtifactError::Validation(ValidationError::NonDurableProjectNumbering(_))))
    }

    fn empty_query_image() -> CanonicalSemanticQueryImage {
        let mut allocations = AllocationBudget::new(usize::MAX);
        let entries = CanonicalQueryEntries::from_loaded_entries(Vec::new(), &mut allocations).unwrap();
        CanonicalSemanticQueryImage::from_loaded_artifact_entries(
            CanonicalSemanticWorldId::for_source_world(1, Arc::new(BTreeMap::new())),
            entries,
            Default::default(),
            Default::default(),
            &mut allocations,
        )
        .unwrap()
    }

    /// A module of the `alpha` package: the owner the exported probe class hangs from.
    fn probe_module() -> ModuleId {
        ModuleId::resolved(package_project_id("alpha", "1.0.0"), ModulePath::from_components(vec![component("probe")]))
    }

    fn export_semantic_world_with(projects: &ProjectUniverse) -> Result<telos_compiler_artifact::semantic::world::SemanticWorldV3, ArtifactError> {
        let module = probe_module();
        let source: Arc<str> = Arc::from("class Probe { Self.run() -> Int = 1 }\n");
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module, source, Arc::new(parsed)).unwrap().snapshot;
        let identity = StableIdentityContext::new(projects);
        let types = TypeExportContext::new(&snapshot.store, identity);
        let statics = StaticExportContext::new(&snapshot.static_values);
        export_semantic_world(&snapshot, &types, &statics, &ValidationLimits::default())
    }

    fn export_semantic_world_v4_with(
        projects: &ProjectUniverse,
        module_world: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    ) -> Result<telos_compiler_artifact::semantic::world::SemanticWorldV4, ArtifactError> {
        let module = probe_module();
        let source: Arc<str> = Arc::from("class Probe { Self.run() -> Int = 1 }\n");
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module, source, Arc::new(parsed)).unwrap().snapshot;
        let identity = StableIdentityContext::new(projects);
        let limits = ValidationLimits::default();
        let scope = crate::artifact::projection::ArtifactProjectionScope::new([probe_module()]);
        let projection = crate::artifact::projection::ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        crate::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics)?;
        types.close_graph(&snapshot.store, &limits)?;
        statics.close_graph(&snapshot.static_values, &types, &limits)?;
        export_semantic_world_v4_scoped(projection, &types, &statics, module_world, &[], &limits)
    }

    #[test]
    fn durable_numbering_requires_identity_authority_and_preserves_publishing() {
        use telos_modules::{ProjectIdentity, ResolvedProjectId};
        use telos_type_meta::{fingerprint::Fingerprint128, identity::StableProjectRef};
        let temp = tempfile::tempdir().unwrap();
        let mut projects = ProjectUniverse::new();
        let ids = projects
            .register_resolved_project_graph(&[spec("alpha", &package_tree(temp.path(), "alpha"))])
            .unwrap();
        let identity = StableIdentityContext::new(&projects);
        let fallback = crate::metadata::stable_identity::to_stable_project_with_context(&ProjectIdentity::Resolved(ids[0]), &identity);
        assert!(matches!(
            telos_modules::stable_project_id(&fallback),
            Err(telos_modules::StableProjectIdError::PhysicalLocation(_))
        ));
        assert!(require_durable_numbering(&identity).is_err());
        let package = StableProjectRef::Package {
            package: "alpha".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([1; 16]),
        };
        assert!(require_durable_numbering(&StableIdentityContext::publishing(&projects, ids[0], &package)).is_ok());
        // A stable-looking raw ID paired with a different serialized identity
        // must fail even when the caller supplies a publishing override.
        let forged = ResolvedProjectId::from_raw(ids[0].raw());
        let other = StableProjectRef::Package {
            package: "other".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([1; 16]),
        };
        let error = require_durable_numbering(&StableIdentityContext::publishing(&projects, forged, &other))
            .unwrap_err()
            .to_string();
        assert!(error.contains("does not match"), "{error}");
        projects.load_synthetic_root("local", temp.path().join("alpha/src"), "main").unwrap();
        assert!(require_durable_numbering(&StableIdentityContext::publishing(&projects, ids[0], &package)).is_err());
    }

    #[test]
    fn sequentially_numbered_universe_is_rejected_at_every_export_entry_point() {
        let temp = tempfile::tempdir().expect("tempdir");
        let sequential = sequential_universe(temp.path());
        let identity = StableIdentityContext::new(&sequential);
        let limits = ValidationLimits::default();

        let queries = empty_query_image();
        let fingerprints = CanonicalDependencyFingerprints::Source(BTreeMap::new());
        assert!(
            is_non_durable(&export_query_image(&queries, &fingerprints, &identity, &limits)),
            "V2 query image"
        );
        let module_world = telos_compiler_artifact::module_world_v5::ModuleWorldV5 {
            entry: telos_compiler_artifact::module_world::ArtifactModuleId(0),
            initialization_order: Vec::new(),
            modules: Vec::new(),
            semantic_rows: Vec::new(),
            external_projects: Vec::new(),
            external_modules: Vec::new(),
            topology_fingerprint: 0,
            availability_witnesses: Vec::new(),
            bootstrap_modules: Vec::new(),
            bootstrap_availability: Vec::new(),
        };
        let world = {
            let package = package_universe(temp.path(), &["alpha"]);
            export_semantic_world_v4_with(&package, &module_world).expect("a package-numbered universe exports its world")
        };
        assert!(
            is_non_durable(&export_query_image_v4(&queries, &fingerprints, &module_world, &world, &identity, &limits)),
            "V4 query image"
        );
        assert!(is_non_durable(&export_semantic_world_with(&sequential)), "semantic world");
    }

    #[test]
    fn the_guard_alone_separates_sequential_from_package_numbering() {
        let temp = tempfile::tempdir().expect("tempdir");
        let package = package_universe(temp.path(), &["alpha", "beta"]);
        let limits = ValidationLimits::default();
        let queries = empty_query_image();
        let fingerprints = CanonicalDependencyFingerprints::Source(BTreeMap::new());
        let identity = StableIdentityContext::new(&package);
        let accepted = export_query_image(&queries, &fingerprints, &identity, &limits);
        assert!(!is_non_durable(&accepted), "{accepted:?}");
        assert!(!is_non_durable(&export_semantic_world_with(&package)));
        assert!(require_durable_numbering(&identity).is_ok());
        assert!(
            require_durable_numbering(&StableIdentityContext::new(&ProjectUniverse::new())).is_ok(),
            "an empty universe is durable"
        );
    }

    #[test]
    fn rejection_names_the_sequential_projects() {
        let temp = tempfile::tempdir().expect("tempdir");
        let sequential = sequential_universe(temp.path());
        let message = require_durable_numbering(&StableIdentityContext::new(&sequential))
            .expect_err("sequential")
            .to_string();
        assert!(message.contains("sequential") && message.contains("proj#1"), "{message}");
    }

    #[test]
    fn package_numbered_universe_fingerprints_do_not_depend_on_registration_order() {
        let temp = tempfile::tempdir().expect("tempdir");
        let forward = package_universe(temp.path(), &["alpha", "beta"]);
        let reversed = package_universe(temp.path(), &["beta", "alpha"]);
        let entry = ModuleId::resolved(package_project_id("alpha", "1.0.0"), ModulePath::from_components(vec![component("alpha")]));
        let fingerprint =
            |universe: &ProjectUniverse| crate::db::fingerprint::semantic_component_input_fingerprint(&entry, universe, &BTreeMap::new(), &BTreeMap::new());
        assert_eq!(fingerprint(&forward), fingerprint(&reversed));
    }
}

pub(crate) fn portable_query_owner_key(
    key: &crate::db::QueryKey,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> Result<String, ArtifactError> {
    fn typed_json<T: serde::Serialize>(tag: &str, value: &T) -> Result<String, ArtifactError> {
        let encoded = serde_json::to_string(value).map_err(|error| referential(format!("cannot encode stable query owner: {error}")))?;
        Ok(format!("{tag}:{encoded}"))
    }

    match key {
        crate::db::QueryKey::UnlinkedInterface(m)
        | crate::db::QueryKey::ResolvedImports(m)
        | crate::db::QueryKey::LinkedInterface(m)
        | crate::db::QueryKey::SemanticComponent(m)
        | crate::db::QueryKey::SourceStructure(m)
        | crate::db::QueryKey::AdvisoryModule(m)
        | crate::db::QueryKey::ModuleDiagnostics(m)
        | crate::db::QueryKey::ModuleMetadata(m)
        | crate::db::QueryKey::ModuleStaticBindingCatalog(m)
        | crate::db::QueryKey::ModuleStaticBindings(m) => typed_json("module", &to_stable_module_with_context(m, identity)),
        crate::db::QueryKey::DeclarationShell(d)
        | crate::db::QueryKey::DeclarationSurface(d)
        | crate::db::QueryKey::TraitHeader(d)
        | crate::db::QueryKey::TraitSurface(d)
        | crate::db::QueryKey::HierarchyEdge(d)
        | crate::db::QueryKey::ConstructorInitialization(d)
        | crate::db::QueryKey::DataDeclaration(d)
        | crate::db::QueryKey::EnumDeclaration(d)
        | crate::db::QueryKey::EnumRequirements(d)
        | crate::db::QueryKey::AssociatedSurface(d)
        | crate::db::QueryKey::StaticDefinition(d)
        | crate::db::QueryKey::AttributePublication(d) => typed_json("declaration", &to_stable_declaration_with_context(d, identity)),
        crate::db::QueryKey::CallableDefinition(c)
        | crate::db::QueryKey::CallableDeclarationContract(c)
        | crate::db::QueryKey::CallableSignature(c)
        | crate::db::QueryKey::CallableBody(c)
        | crate::db::QueryKey::CallableEffects(c)
        | crate::db::QueryKey::CallableControl(c)
        | crate::db::QueryKey::CallableTermination(c)
        | crate::db::QueryKey::CallableContracts(c)
        | crate::db::QueryKey::VerificationConditions(c)
        | crate::db::QueryKey::SourceFormalAttachment(c)
        | crate::db::QueryKey::AdvisoryCallable(c) => typed_json("callable", &to_stable_callable_with_context(c, identity)),
        crate::db::QueryKey::FieldSignature(f) => typed_json("field", &to_stable_field_with_context(f, identity)),
        crate::db::QueryKey::TypeMemberDeclaration(id) => {
            let selector = match &id.selector {
                crate::types::type_member::TypeMemberSelector::Named(name) => (0_u8, name.as_ref()),
                crate::types::type_member::TypeMemberSelector::Subscript => (1_u8, ""),
            };
            typed_json("type-member", &(to_stable_declaration_with_context(&id.owner, identity), selector))
        }
        crate::db::QueryKey::ConformanceDispatch(head_id) => {
            typed_json("conformance-head", &super::identity::to_stable_conformance_head_with_context(head_id, identity))
        }
        _ => Err(referential("query kind has no portable stable owner-key encoding")),
    }
}

fn portable_query_kind(key: &crate::db::QueryKey) -> Option<PortableQueryKindV1> {
    match key {
        crate::db::QueryKey::ParsedModule(_) => Some(PortableQueryKindV1::ParsedModule),
        crate::db::QueryKey::UnlinkedInterface(_) => Some(PortableQueryKindV1::UnlinkedInterface),
        crate::db::QueryKey::ResolvedImports(_) => Some(PortableQueryKindV1::ResolvedImports),
        crate::db::QueryKey::LinkedInterface(_) => Some(PortableQueryKindV1::LinkedInterface),
        crate::db::QueryKey::DeclarationShell(_) => Some(PortableQueryKindV1::DeclarationShell),
        crate::db::QueryKey::HierarchyEdge(_) => Some(PortableQueryKindV1::HierarchyEdge),
        crate::db::QueryKey::CallableDefinition(_) => Some(PortableQueryKindV1::CallableDefinition),
        crate::db::QueryKey::CallableDeclarationContract(_) => Some(PortableQueryKindV1::CallableDeclarationContract),
        crate::db::QueryKey::CallableSignature(_) => Some(PortableQueryKindV1::CallableSignature),
        crate::db::QueryKey::FieldSignature(_) => Some(PortableQueryKindV1::FieldSignature),
        crate::db::QueryKey::DeclarationSurface(_) => Some(PortableQueryKindV1::DeclarationSurface),
        crate::db::QueryKey::TraitHeader(_) => Some(PortableQueryKindV1::TraitHeader),
        crate::db::QueryKey::TraitSurface(_) => Some(PortableQueryKindV1::TraitSurface),
        crate::db::QueryKey::DataDeclaration(_) => Some(PortableQueryKindV1::DataDeclaration),
        crate::db::QueryKey::EnumDeclaration(_) => Some(PortableQueryKindV1::EnumDeclaration),
        crate::db::QueryKey::AssociatedSurface(_) => Some(PortableQueryKindV1::AssociatedSurface),
        crate::db::QueryKey::TypeMemberDeclaration(_) => Some(PortableQueryKindV1::TypeMemberDeclaration),
        crate::db::QueryKey::ModuleStaticBindingCatalog(_) => Some(PortableQueryKindV1::ModuleStaticBindingCatalog),
        crate::db::QueryKey::ModuleStaticBindings(_) => Some(PortableQueryKindV1::ModuleStaticBindings),
        crate::db::QueryKey::AttributePublication(_) => Some(PortableQueryKindV1::AttributePublication),
        _ => None,
    }
}
