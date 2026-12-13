//! Canonical associated-type projection normalization.

use super::evidence::UnknownReason;
use super::family::FamilyMemberType;
use super::id::{RecordRowId, TypeId};
use super::outcome::{BlockReason, BudgetReport, CancellationToken, DynamicBoundaryObligation, QueryBudget};
use super::row::RecordRowField;
use super::store::{
    AnonymousTupleRemainder, AssociatedTypeProjection, CallableParameterType, CallableType, StaticArgument, TupleType, TupleTypeElement, TypeData, TypeStore,
};
use crate::checker::analysis_map::AnalysisMap;
use crate::declarations::DeclarationTypeTable;
use crate::generic_evidence::{GenericConformanceKey, GenericEvidenceEnvironment};
use crate::identity::ImplId;
use crate::impls::{AssociatedTypeBindingValue, ConformanceAssociatedTypePlan, ConformanceIndex, ConformanceResolution};
use crate::traits::{TraitRef, TraitSurfaceTable};
use crate::types::parameter::TypeTerm;
use crate::types::type_member::{
    IntrinsicTypeOperation, IntrinsicTypeOwner, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector,
    canonical_structural_owner_declaration, derived_surface_operation, resolve_intrinsic_projection_operation,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Authority used to normalize canonical associated projections.
pub enum ProjectionNormalizationMode<'a> {
    /// A trait declaration is being formed. Projections remain symbolic.
    AbstractTrait { trait_ref: &'a TraitRef },
    /// A source conformance is being checked against its staged binding plan.
    SourceConformance {
        trait_ref: &'a TraitRef,
        target: TypeId,
        plan: &'a ConformanceAssociatedTypePlan,
    },
    /// An exact target and trait application consume published conformance evidence.
    Exact {
        conformance_index: &'a ConformanceIndex,
        witness_plans: &'a crate::impls::ConformanceWitnessPlans,
        trait_surfaces: &'a TraitSurfaceTable,
        derived_rules: Option<&'a crate::derived_conformance::DerivedConformanceRuleIndex>,
        declarations: &'a DeclarationTypeTable,
        hierarchy: &'a dyn crate::types::relation::TypeHierarchy,
    },
    /// A generic evidence environment supplies assumed conformance and equality/refinement facts.
    Generic {
        evidence: &'a GenericEvidenceEnvironment,
        conformance_index: Option<&'a ConformanceIndex>,
        witness_plans: Option<&'a crate::impls::ConformanceWitnessPlans>,
        trait_surfaces: &'a TraitSurfaceTable,
        derived_rules: Option<&'a crate::derived_conformance::DerivedConformanceRuleIndex>,
        declarations: &'a DeclarationTypeTable,
        hierarchy: &'a dyn crate::types::relation::TypeHierarchy,
    },
}

/// Bounded state carried through one recursive normalization query.
pub struct ProjectionNormalizationContext<'a> {
    pub mode: ProjectionNormalizationMode<'a>,
    pub budget: &'a mut QueryBudget,
    pub cancel: &'a CancellationToken,
    active: HashSet<AssociatedTypeProjection>,
    current_exact_evidence: Option<CurrentExactEvidence<'a>>,
    proven_conformances: Option<&'a BTreeMap<GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>>,
    used_proof_goals: Option<&'a mut BTreeSet<GenericConformanceKey>>,
    pending_proof_goals: BTreeSet<GenericConformanceKey>,
    normalization_depth: usize,
    inhabitance_resolver: Option<&'a dyn super::annotation::TypeResolver>,
    inhabitance_tables: Option<(&'a crate::data_semantics::DataSemanticTable, &'a crate::enum_semantics::EnumSemanticTable)>,
}

struct CurrentExactEvidence<'a> {
    target: TypeId,
    trait_ref: &'a TraitRef,
    associated_types: &'a AnalysisMap<crate::traits::AssociatedTypeRequirementId, crate::impls::ExactAssociatedTypeBinding>,
}

impl<'a> ProjectionNormalizationContext<'a> {
    pub fn new(mode: ProjectionNormalizationMode<'a>, budget: &'a mut QueryBudget, cancel: &'a CancellationToken) -> Self {
        Self {
            mode,
            budget,
            cancel,
            active: HashSet::new(),
            current_exact_evidence: None,
            proven_conformances: None,
            used_proof_goals: None,
            pending_proof_goals: BTreeSet::new(),
            normalization_depth: 0,
            inhabitance_resolver: None,
            inhabitance_tables: None,
        }
    }

    /// Immutable snapshot normalization, not an incremental owner. Callers
    /// publishing checked products must instead provide a tracking resolver.
    pub(crate) fn with_snapshot_inhabitance(
        mut self,
        data: &'a crate::data_semantics::DataSemanticTable,
        enums: &'a crate::enum_semantics::EnumSemanticTable,
    ) -> Self {
        self.inhabitance_tables = Some((data, enums));
        self
    }

    pub(crate) fn with_inhabitance_resolver(mut self, resolver: &'a dyn super::annotation::TypeResolver) -> Self {
        self.inhabitance_resolver = Some(resolver);
        self
    }

    /// Supplies the exact associated bindings currently being assembled for
    /// one conformance. This breaks the self-evidence construction cycle while
    /// keeping foreign projections on the normal exact-evidence path.
    pub fn with_current_exact_evidence(
        mut self,
        target: TypeId,
        trait_ref: &'a TraitRef,
        associated_types: &'a AnalysisMap<crate::traits::AssociatedTypeRequirementId, crate::impls::ExactAssociatedTypeBinding>,
    ) -> Self {
        self.current_exact_evidence = Some(CurrentExactEvidence {
            target,
            trait_ref,
            associated_types,
        });
        self
    }

    /// Supplies proof-session results already established in the active region.
    ///
    /// The map is internal evaluator state, not a portable assertion. Each
    /// witness is checked against the exact projection goal before use.
    pub(crate) fn with_proven_conformances(mut self, proofs: &'a BTreeMap<GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>) -> Self {
        self.proven_conformances = Some(proofs);
        self
    }

    /// Records condition proofs consumed by successful root normalization queries.
    ///
    /// Merely supplying a proof to `with_proven_conformances` does not make it a
    /// dependency. Nested projections contribute their own goals when consumed.
    pub(crate) fn with_used_proof_goals(mut self, used: &'a mut BTreeSet<GenericConformanceKey>) -> Self {
        self.used_proof_goals = Some(used);
        self
    }
}

/// Honest result of associated projection normalization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProjectionNormalizationResult {
    Normalized(TypeId),
    Symbolic(TypeId),
    Incomplete,
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Ambiguous(Box<[ImplId]>),
    Recursive,
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

/// Returns the exact row carried by a source-selected intrinsic `Record::Fields`
/// projection when its subject is already concrete or a canonical applied Record
/// family. Unresolved projections remain represented by their projection TypeId.
pub(crate) fn selected_record_fields_row(store: &mut TypeStore, declarations: Option<&DeclarationTypeTable>, form: TypeId) -> Option<RecordRowId> {
    let TypeData::TypeMemberProjection(projection) = store.get(form).clone() else {
        return None;
    };
    let result_kind = store.kind_of(form);
    let resolved = resolve_intrinsic_projection_operation(
        store,
        declarations,
        &projection.subject,
        &projection.selector,
        &projection.arguments,
        projection.source_declaration.as_ref(),
        result_kind,
    )
    .ok()?;
    if resolved.operation != IntrinsicTypeOperation::RecordFields || resolved.source_declaration.is_none() {
        return None;
    }
    let ProjectionSubject::Type(subject) = &projection.subject else {
        return None;
    };
    if let TypeData::Record(row) = store.get(*subject) {
        return Some(*row);
    }
    let expected_owner = canonical_structural_owner_declaration(resolved.owner)?;
    let (declaration, arguments) = store.applied_nominal_static_parts(*subject)?;
    if declaration != expected_owner {
        return None;
    }
    match arguments.as_slice() {
        [StaticArgument::RecordRow(row)] => Some(*row),
        _ => None,
    }
}

impl ProjectionNormalizationResult {
    pub fn type_id(&self) -> Option<TypeId> {
        match self {
            Self::Normalized(ty) | Self::Symbolic(ty) => Some(*ty),
            _ => None,
        }
    }

    fn is_symbolic(&self) -> bool {
        matches!(self, Self::Symbolic(_))
    }
}

pub fn normalize_type(store: &mut TypeStore, ty: TypeId, context: &mut ProjectionNormalizationContext<'_>) -> ProjectionNormalizationResult {
    let root_query = context.normalization_depth == 0;
    if root_query {
        context.pending_proof_goals.clear();
    }
    context.normalization_depth += 1;
    let result = normalize_type_inner(store, ty, context);
    context.normalization_depth -= 1;

    if root_query {
        if matches!(
            &result,
            ProjectionNormalizationResult::Normalized(_) | ProjectionNormalizationResult::Symbolic(_)
        ) && let Some(used) = context.used_proof_goals.as_mut()
        {
            used.extend(context.pending_proof_goals.iter().cloned());
        }
        context.pending_proof_goals.clear();
    }

    result
}

/// Selects a known selector pattern from a concrete protocol surface.
///
/// Acquisition already has a normalized pattern, so it can use this entry
/// point without encoding that pattern as a type-member argument. `None`
/// leaves selection unresolved, including for symbolic subjects and rest
/// routes that still require specialization.
pub fn pick_known_surface(store: &mut TypeStore, surface: TypeId, pattern: &telos_common::selector::SelectorPattern) -> Option<TypeId> {
    let TypeData::Surface(row) = store.get(surface) else {
        return None;
    };
    let row_id = *row;
    use crate::types::row::{EffectiveSurfaceRoute, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail, specialize_declared_rest_arm};
    use telos_common::selector::{Selector, SelectorKindPattern};
    if !pattern.has_gap
        && let SelectorKindPattern::Exact(kind) = &pattern.kind
    {
        let mut slots = pattern.prefix.to_vec();
        slots.extend_from_slice(&pattern.suffix);
        let selector = Selector::new(pattern.base.clone(), *kind, slots.into_boxed_slice()).ok()?;
        let row = store.surface_row(row_id);
        if let EffectiveSurfaceRoute::Declared(entry) = row.effective_route(&selector) {
            // A symbolic declaration on an open row does not exclude an
            // unknown exact override. Do not acquire confined authority.
            if row.tail != SurfaceRowTail::Closed || entry.optional || entry.arms.is_empty() || entry.arms.iter().any(|arm| !arm.routable) {
                return None;
            }
            let entry = entry.clone();
            let arms = entry
                .arms
                .iter()
                .map(|arm| specialize_declared_rest_arm(store, &entry.domain, *arm, &selector).ok())
                .collect::<Option<Vec<_>>>()?;
            return Some(
                store.surface(
                    SurfaceRowData::closed(vec![SurfaceRowEntry {
                        selector,
                        optional: false,
                        arms: arms.into_boxed_slice(),
                    }])
                    .ok()?,
                ),
            );
        }
    }
    let source = store.surface_row(row_id).clone();
    let selected = crate::types::row::pick_surface_fragment(store, &source, pattern)?;
    Some(store.surface(selected))
}

fn normalize_type_inner(store: &mut TypeStore, ty: TypeId, context: &mut ProjectionNormalizationContext<'_>) -> ProjectionNormalizationResult {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeNormalizationCalls, 1);
    if let Err(report) = context.budget.charge_step() {
        return ProjectionNormalizationResult::BudgetExceeded(report);
    }
    if context.cancel.is_cancelled() {
        return ProjectionNormalizationResult::Cancelled;
    }

    match store.get(ty).clone() {
        TypeData::AssociatedProjection(projection) => normalize_projection(store, ty, projection, context),
        TypeData::StaticApplication {
            definition,
            arguments,
            result_kind,
        } => {
            let mut symbolic = false;
            let mut normalized_arguments = Vec::with_capacity(arguments.len());
            for argument in arguments {
                match argument {
                    StaticArgument::Term(argument_ty) => {
                        let result = normalize_type(store, argument_ty, context);
                        symbolic |= result.is_symbolic();
                        match result {
                            ProjectionNormalizationResult::Normalized(t) | ProjectionNormalizationResult::Symbolic(t) => {
                                normalized_arguments.push(StaticArgument::Term(t));
                            }
                            ProjectionNormalizationResult::Dynamic(_) => {
                                normalized_arguments.push(StaticArgument::DynamicType);
                            }
                            other => return other,
                        }
                    }
                    StaticArgument::RecordRow(row) => {
                        normalized_arguments.push(StaticArgument::RecordRow(row));
                    }
                    StaticArgument::DynamicType => {
                        normalized_arguments.push(StaticArgument::DynamicType);
                    }
                    StaticArgument::Value(value) => {
                        normalized_arguments.push(StaticArgument::Value(value));
                    }
                }
            }
            let normalized = store.intern_with_kind(
                TypeData::StaticApplication {
                    definition,
                    arguments: normalized_arguments.into_boxed_slice(),
                    result_kind,
                },
                result_kind,
            );
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Applied { origin, arguments } => {
            let origin = match normalize_type(store, origin, context) {
                result @ (ProjectionNormalizationResult::Normalized(_) | ProjectionNormalizationResult::Symbolic(_)) => result,
                result => return result,
            };
            let mut symbolic = origin.is_symbolic();
            let origin = origin.type_id().expect("successful normalization has a type");
            let mut normalized_arguments = Vec::with_capacity(arguments.len());
            for argument in arguments {
                match argument {
                    StaticArgument::Term(argument_ty) => {
                        let result = normalize_type(store, argument_ty, context);
                        symbolic |= result.is_symbolic();
                        match result {
                            ProjectionNormalizationResult::Normalized(t) | ProjectionNormalizationResult::Symbolic(t) => {
                                normalized_arguments.push(StaticArgument::Term(t));
                            }
                            ProjectionNormalizationResult::Dynamic(_) => {
                                normalized_arguments.push(StaticArgument::DynamicType);
                            }
                            other => return other,
                        }
                    }
                    StaticArgument::RecordRow(row) => {
                        normalized_arguments.push(StaticArgument::RecordRow(row));
                    }
                    StaticArgument::DynamicType => {
                        normalized_arguments.push(StaticArgument::DynamicType);
                    }
                    StaticArgument::Value(value) => {
                        normalized_arguments.push(StaticArgument::Value(value));
                    }
                }
            }
            let normalized = store.apply_static_form(origin, &normalized_arguments).unwrap_or(ty);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::ExactCase { variant, enum_type } => {
            let result = normalize_type(store, enum_type, context);
            let symbolic = result.is_symbolic();
            let Some(enum_type) = result.type_id() else { return result };
            let variant_identity = store.variant_identity(variant).clone();
            let normalized = match store.exact_case_type(&variant_identity, enum_type) {
                Ok(normalized) => normalized,
                Err(error) => return ProjectionNormalizationResult::InternalFailure(format!("exact-case rebuilding failed: {error:?}").into_boxed_str()),
            };
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Union(members) => {
            let mut symbolic = false;
            let mut normalized_members = Vec::with_capacity(members.len());
            for member in members {
                let result = normalize_type(store, member, context);
                symbolic |= result.is_symbolic();
                let Some(member) = result.type_id() else { return result };
                normalized_members.push(member);
            }
            let normalized = store.union(&normalized_members);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Intersection(members) => {
            let mut symbolic = false;
            let mut normalized_members = Vec::with_capacity(members.len());
            for member in members {
                let result = normalize_type(store, member, context);
                symbolic |= result.is_symbolic();
                let Some(member) = result.type_id() else { return result };
                normalized_members.push(member);
            }
            let normalized = store.intersection(&normalized_members);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Tuple(tuple) => {
            let mut symbolic = false;
            let mut normalized_elements = Vec::with_capacity(tuple.elements.len());
            for element in tuple.elements.iter() {
                let result = normalize_type(store, element.ty, context);
                symbolic |= result.is_symbolic();
                let Some(ty) = result.type_id() else { return result };
                normalized_elements.push(TupleTypeElement {
                    label: element.label.clone(),
                    ty,
                });
            }
            let pos_rem = match tuple.positional_remainder {
                AnonymousTupleRemainder::Typed(t) => {
                    let result = normalize_type(store, t, context);
                    symbolic |= result.is_symbolic();
                    let Some(ty) = result.type_id() else { return result };
                    AnonymousTupleRemainder::Typed(ty)
                }
                rem => rem,
            };
            let lab_rem = match tuple.labeled_remainder {
                AnonymousTupleRemainder::Typed(t) => {
                    let result = normalize_type(store, t, context);
                    symbolic |= result.is_symbolic();
                    let Some(ty) = result.type_id() else { return result };
                    AnonymousTupleRemainder::Typed(ty)
                }
                rem => rem,
            };
            let normalized = store.open_tuple(normalized_elements.into_boxed_slice(), pos_rem, lab_rem);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Record(row_id) => {
            let row = store.record_row(row_id).clone();
            let mut symbolic = false;
            let mut fields = Vec::with_capacity(row.fields.len());
            for field in row.fields {
                let result = normalize_type(store, field.ty, context);
                symbolic |= result.is_symbolic();
                let Some(ty) = result.type_id() else { return result };
                fields.push(RecordRowField {
                    key: field.key,
                    ty,
                    presence: field.presence,
                });
            }
            let tail = match row.tail {
                crate::types::row::RecordRowTail::Projection(proj_ty) => {
                    let result = normalize_type(store, proj_ty, context);
                    symbolic |= result.is_symbolic();
                    let Some(norm_proj) = result.type_id() else { return result };
                    let declarations = mode_declarations(&context.mode);
                    if let Some(tail_row_id) = selected_record_fields_row(store, declarations, norm_proj) {
                        let tail_row = store.record_row(tail_row_id).clone();
                        let disjoint = tail_row
                            .fields
                            .iter()
                            .all(|tail_field| !fields.iter().any(|existing| existing.key == tail_field.key));
                        if disjoint {
                            for tail_field in tail_row.fields.iter() {
                                let field_res = normalize_type(store, tail_field.ty, context);
                                symbolic |= field_res.is_symbolic();
                                let Some(ty) = field_res.type_id() else { return field_res };
                                fields.push(RecordRowField {
                                    key: tail_field.key.clone(),
                                    ty,
                                    presence: tail_field.presence,
                                });
                            }
                            if !matches!(tail_row.tail, crate::types::row::RecordRowTail::Closed) {
                                symbolic = true;
                            }
                            tail_row.tail
                        } else {
                            symbolic = true;
                            crate::types::row::RecordRowTail::Projection(norm_proj)
                        }
                    } else {
                        symbolic = true;
                        crate::types::row::RecordRowTail::Projection(norm_proj)
                    }
                }
                other => other,
            };
            let normalized = match store.record_row_type_checked(fields, tail) {
                Ok(normalized) => normalized,
                Err(error) => return ProjectionNormalizationResult::InternalFailure(format!("record rebuilding failed: {error:?}").into_boxed_str()),
            };
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Callable(callable) => {
            let mut symbolic = false;
            let mut parameters = Vec::with_capacity(callable.parameters.len());
            for parameter in callable.parameters {
                let result = normalize_type(store, parameter.ty, context);
                symbolic |= result.is_symbolic();
                let Some(ty) = result.type_id() else { return result };
                parameters.push(CallableParameterType {
                    label: parameter.label,
                    ty,
                    rest: parameter.rest,
                    rest_value: parameter.rest_value,
                });
            }
            let result = normalize_type(store, callable.return_type, context);
            symbolic |= result.is_symbolic();
            let Some(return_type) = result.type_id() else { return result };
            let normalized = store.callable(CallableType {
                parameters: parameters.into_boxed_slice(),
                return_type,
            });
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Family(family_id) => {
            let family = store.get_family(family_id).clone();
            let mut symbolic = false;
            let mut members = Vec::with_capacity(family.members.len());
            for member in family.members {
                let result = normalize_type(store, member.ty, context);
                symbolic |= result.is_symbolic();
                let Some(ty) = result.type_id() else { return result };
                members.push(FamilyMemberType {
                    operation: member.operation,
                    member_kind: member.member_kind,
                    ty,
                });
            }
            let normalized = match store.family_type(members) {
                Ok(normalized) => normalized,
                Err(error) => return ProjectionNormalizationResult::InternalFailure(format!("family rebuilding failed: {error:?}").into_boxed_str()),
            };
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::TypePack(elements) => {
            let mut symbolic = false;
            let mut normalized_elements = Vec::with_capacity(elements.len());
            for &element in elements.iter() {
                let result = normalize_type(store, element, context);
                symbolic |= result.is_symbolic();
                let Some(element) = result.type_id() else { return result };
                normalized_elements.push(element);
            }
            let normalized = store.type_pack(normalized_elements.into_boxed_slice()).unwrap_or(ty);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::LabeledTypePack(elements) => {
            let mut symbolic = false;
            let mut normalized_elements = Vec::with_capacity(elements.len());
            for element in elements.iter() {
                let result = normalize_type(store, element.element, context);
                symbolic |= result.is_symbolic();
                let Some(el) = result.type_id() else { return result };
                normalized_elements.push(super::store::LabeledTypePackElement {
                    label: element.label.clone(),
                    element: el,
                });
            }
            let normalized = store.labeled_type_pack(normalized_elements.into_boxed_slice()).unwrap_or(ty);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::TupleFromPacks { positionals, labeled } => {
            let res_pos = normalize_type(store, positionals, context);
            let symbolic_pos = res_pos.is_symbolic();
            let Some(pos) = res_pos.type_id() else { return res_pos };
            let res_lab = normalize_type(store, labeled, context);
            let symbolic_lab = res_lab.is_symbolic();
            let Some(lab) = res_lab.type_id() else { return res_lab };
            let normalized = store.tuple_from_packs(pos, lab).unwrap_or(ty);
            if symbolic_pos || symbolic_lab {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            let res_pos = normalize_type(store, positionals, context);
            let symbolic_pos = res_pos.is_symbolic();
            let Some(pos) = res_pos.type_id() else { return res_pos };
            let res_lab = normalize_type(store, labeled, context);
            let symbolic_lab = res_lab.is_symbolic();
            let Some(lab) = res_lab.type_id() else { return res_lab };
            let res_ret = normalize_type(store, return_type, context);
            let symbolic_ret = res_ret.is_symbolic();
            let Some(ret) = res_ret.type_id() else { return res_ret };
            let normalized = store.callable_from_packs(pos, lab, ret).unwrap_or(ty);
            if symbolic_pos || symbolic_lab || symbolic_ret {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::CompleteTypePack { positionals, labeled } => {
            let positionals = match normalize_type(store, positionals, context) {
                result @ (ProjectionNormalizationResult::Normalized(_) | ProjectionNormalizationResult::Symbolic(_)) => result,
                result => return result,
            };
            let labeled = match normalize_type(store, labeled, context) {
                result @ (ProjectionNormalizationResult::Normalized(_) | ProjectionNormalizationResult::Symbolic(_)) => result,
                result => return result,
            };
            let symbolic = positionals.is_symbolic() || labeled.is_symbolic();
            let positionals = positionals.type_id().expect("successful normalization has a type");
            let labeled = labeled.type_id().expect("successful normalization has a type");
            match store.complete_type_pack(positionals, labeled) {
                Ok(normalized) if symbolic => ProjectionNormalizationResult::Symbolic(normalized),
                Ok(normalized) => ProjectionNormalizationResult::Normalized(normalized),
                Err(error) => ProjectionNormalizationResult::InternalFailure(format!("complete pack rebuilding failed: {error:?}").into_boxed_str()),
            }
        }
        TypeData::OpenTypePack { fixed, remainder } => {
            let mut symbolic = false;
            let mut normalized_fixed = Vec::with_capacity(fixed.len());
            for &element in fixed.iter() {
                let result = normalize_type(store, element, context);
                symbolic |= result.is_symbolic();
                let Some(element) = result.type_id() else { return result };
                normalized_fixed.push(element);
            }
            let normalized_rem = match remainder {
                AnonymousTupleRemainder::Typed(t) => {
                    let result = normalize_type(store, t, context);
                    symbolic |= result.is_symbolic();
                    let Some(ty) = result.type_id() else { return result };
                    AnonymousTupleRemainder::Typed(ty)
                }
                rem => rem,
            };
            let normalized = store.open_type_pack(normalized_fixed.into_boxed_slice(), normalized_rem).unwrap_or(ty);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            let mut symbolic = false;
            let mut normalized_fixed = Vec::with_capacity(fixed.len());
            for element in fixed.iter() {
                let result = normalize_type(store, element.element, context);
                symbolic |= result.is_symbolic();
                let Some(el) = result.type_id() else { return result };
                normalized_fixed.push(super::store::LabeledTypePackElement {
                    label: element.label.clone(),
                    element: el,
                });
            }
            let normalized_rem = match remainder {
                AnonymousTupleRemainder::Typed(t) => {
                    let result = normalize_type(store, t, context);
                    symbolic |= result.is_symbolic();
                    let Some(ty) = result.type_id() else { return result };
                    AnonymousTupleRemainder::Typed(ty)
                }
                rem => rem,
            };
            let normalized = store.open_labeled_type_pack(normalized_fixed.into_boxed_slice(), normalized_rem).unwrap_or(ty);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::Pack(pack) => {
            let mut symbolic = false;
            let mut normalized_elements = Vec::with_capacity(pack.elements.len());
            for element in pack.elements.iter() {
                let result = normalize_type(store, element.ty, context);
                symbolic |= result.is_symbolic();
                let Some(ty) = result.type_id() else { return result };
                normalized_elements.push(super::store::PackTypeElement {
                    label: element.label.clone(),
                    ty,
                });
            }
            let pos_rem = match pack.positional_remainder {
                AnonymousTupleRemainder::Typed(t) => {
                    let result = normalize_type(store, t, context);
                    symbolic |= result.is_symbolic();
                    let Some(ty) = result.type_id() else { return result };
                    AnonymousTupleRemainder::Typed(ty)
                }
                rem => rem,
            };
            let lab_rem = match pack.labeled_remainder {
                AnonymousTupleRemainder::Typed(t) => {
                    let result = normalize_type(store, t, context);
                    symbolic |= result.is_symbolic();
                    let Some(ty) = result.type_id() else { return result };
                    AnonymousTupleRemainder::Typed(ty)
                }
                rem => rem,
            };
            let normalized = store.open_pack(normalized_elements.into_boxed_slice(), pos_rem, lab_rem).unwrap_or(ty);
            if symbolic {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::PackFromPacks { positionals, labeled } => {
            let res_pos = normalize_type(store, positionals, context);
            let symbolic_pos = res_pos.is_symbolic();
            let Some(pos) = res_pos.type_id() else { return res_pos };
            let res_lab = normalize_type(store, labeled, context);
            let symbolic_lab = res_lab.is_symbolic();
            let Some(lab) = res_lab.type_id() else { return res_lab };
            let normalized = store.pack_from_packs(pos, lab).unwrap_or(ty);
            if symbolic_pos || symbolic_lab {
                ProjectionNormalizationResult::Symbolic(normalized)
            } else {
                ProjectionNormalizationResult::Normalized(normalized)
            }
        }
        TypeData::TypePackConcat(segments) => normalize_pack_concat(store, ty, &segments, true, context),
        TypeData::LabeledTypePackConcat(segments) => normalize_pack_concat(store, ty, &segments, false, context),
        TypeData::TypeMemberProjection(projection) => normalize_type_member_projection(store, ty, projection, context),
        _ => ProjectionNormalizationResult::Normalized(ty),
    }
}

fn normalize_pack_concat(
    store: &mut TypeStore,
    _original: TypeId,
    segments: &[TypeId],
    positional: bool,
    context: &mut ProjectionNormalizationContext<'_>,
) -> ProjectionNormalizationResult {
    let mut normalized_segments = Vec::with_capacity(segments.len());
    let mut symbolic = false;
    for &segment in segments {
        let result = match normalize_type(store, segment, context) {
            result @ (ProjectionNormalizationResult::Normalized(_) | ProjectionNormalizationResult::Symbolic(_)) => result,
            result => return result,
        };
        symbolic |= result.is_symbolic();
        normalized_segments.push(result.type_id().expect("successful normalization has a type"));
    }
    let normalized = if positional {
        store.type_pack_concat(&normalized_segments)
    } else {
        store.labeled_type_pack_concat(&normalized_segments)
    };
    match normalized {
        Ok(type_id) if symbolic => ProjectionNormalizationResult::Symbolic(type_id),
        Ok(type_id) => ProjectionNormalizationResult::Normalized(type_id),
        Err(error) => ProjectionNormalizationResult::InternalFailure(format!("pack concat rebuilding failed: {error:?}").into_boxed_str()),
    }
}

fn normalize_associated_binding(
    store: &mut TypeStore,
    binding: &AssociatedTypeBindingValue,
    context: &mut ProjectionNormalizationContext<'_>,
) -> ProjectionNormalizationResult {
    match binding {
        AssociatedTypeBindingValue::Type(ty) => normalize_type(store, *ty, context),
        AssociatedTypeBindingValue::Dynamic => ProjectionNormalizationResult::Dynamic(DynamicBoundaryObligation {
            reason: "associated type binding is dynamic".into(),
        }),
    }
}

fn normalize_projection(
    store: &mut TypeStore,
    _original: TypeId,
    projection: AssociatedTypeProjection,
    context: &mut ProjectionNormalizationContext<'_>,
) -> ProjectionNormalizationResult {
    let subject = match normalize_type(store, projection.subject, context) {
        result @ (ProjectionNormalizationResult::Normalized(_) | ProjectionNormalizationResult::Symbolic(_)) => result,
        result => return result,
    };
    let subject = subject.type_id().expect("successful normalization has a type");
    let mut arguments = Vec::with_capacity(projection.trait_ref.arguments.len());
    for argument in projection.trait_ref.arguments.iter().copied() {
        let result = normalize_type(store, argument, context);
        let Some(argument) = result.type_id() else { return result };
        arguments.push(argument);
    }
    let trait_ref = TraitRef::new(projection.trait_ref.declaration.clone(), arguments.into_boxed_slice());
    let rewritten = store.associated_projection(subject, trait_ref.clone(), projection.requirement.clone());

    // When a condition already proved this exact proposition, normalize with
    // that witness instead of re-running conformance selection. Abstract and
    // source-conformance modes retain their existing formation authority.
    if matches!(
        &context.mode,
        ProjectionNormalizationMode::Exact { .. } | ProjectionNormalizationMode::Generic { .. }
    ) {
        let key = GenericConformanceKey::new(TypeTerm::Canonical(subject), trait_ref.clone());
        let proof = context.proven_conformances.and_then(|proofs| proofs.get(&key)).cloned();
        if let Some(proof) = proof {
            use crate::generic_evidence::{DerivedConformanceOrigin, GenericConformanceEvidence};
            let value = match proof {
                GenericConformanceEvidence::Exact(exact) => {
                    if exact.exact_target != subject || exact.exact_trait_ref != trait_ref || exact.trait_header_conformance_proofs.is_none() {
                        return ProjectionNormalizationResult::InternalFailure("proof witness does not establish the projection goal".into());
                    }
                    exact.associated_types.get(&projection.requirement).map(|binding| binding.value.clone())
                }
                GenericConformanceEvidence::Derived(derived) => match &derived.origin {
                    DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                        if exact_source.exact_target != subject || exact_source.exact_trait_ref != trait_ref {
                            return ProjectionNormalizationResult::InternalFailure("derived witness does not establish the projection goal".into());
                        }
                        exact_source.associated_types.get(&projection.requirement).map(|binding| binding.value.clone())
                    }
                    DerivedConformanceOrigin::GuardedRule {
                        rule,
                        exact_subject,
                        exact_trait_ref,
                    } => {
                        if *exact_subject != subject || exact_trait_ref != &trait_ref {
                            return ProjectionNormalizationResult::InternalFailure("derived witness does not establish the projection goal".into());
                        }
                        rule.associated_type_plan
                            .bindings
                            .get(&projection.requirement)
                            .map(|binding| match &binding.value_template {
                                AssociatedTypeBindingValue::Type(ty) => AssociatedTypeBindingValue::Type(derived.impl_bindings.apply(store, *ty)),
                                AssociatedTypeBindingValue::Dynamic => AssociatedTypeBindingValue::Dynamic,
                            })
                    }
                },
                GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => {
                    return ProjectionNormalizationResult::InternalFailure("projection requires an exact proven witness".into());
                }
            };
            let Some(value) = value else {
                return ProjectionNormalizationResult::Incomplete;
            };
            if !context.active.insert(projection.clone()) {
                return ProjectionNormalizationResult::Recursive;
            }
            let result = normalize_associated_binding(store, &value, context);
            context.active.remove(&projection);
            if matches!(
                &result,
                ProjectionNormalizationResult::Normalized(_) | ProjectionNormalizationResult::Symbolic(_)
            ) {
                context.pending_proof_goals.insert(key);
            }
            return result;
        }
    }

    // Staged bindings retain their exact authority inside quantified method
    // signatures as well as fully concrete signatures.
    if matches!(
        &context.mode,
        ProjectionNormalizationMode::Exact { .. } | ProjectionNormalizationMode::Generic { .. }
    ) && let Some(current) = context.current_exact_evidence.as_ref()
        && current.target == subject
        && current.trait_ref == &trait_ref
    {
        let Some(binding) = current.associated_types.get(&projection.requirement) else {
            return ProjectionNormalizationResult::Incomplete;
        };
        if !context.active.insert(projection.clone()) {
            return ProjectionNormalizationResult::Recursive;
        }
        let result = normalize_associated_binding(store, &binding.value, context);
        context.active.remove(&projection);
        return result;
    }

    match &context.mode {
        ProjectionNormalizationMode::AbstractTrait { .. } => ProjectionNormalizationResult::Symbolic(rewritten),
        ProjectionNormalizationMode::SourceConformance {
            trait_ref: current,
            target,
            plan,
        } => {
            if &trait_ref != *current || subject != *target {
                return ProjectionNormalizationResult::Symbolic(rewritten);
            }
            let Some(binding) = plan.bindings.get(&projection.requirement) else {
                // During source-plan construction the later completeness pass
                // owns the Missing failure. Preserve the unresolved sibling as
                // a symbolic residual instead of making source order or the
                // builder's partial map observable.
                return ProjectionNormalizationResult::Symbolic(rewritten);
            };
            if !context.active.insert(projection.clone()) {
                return ProjectionNormalizationResult::Recursive;
            }
            let result = normalize_associated_binding(store, &binding.value_template, context);
            context.active.remove(&projection);
            result
        }
        ProjectionNormalizationMode::Exact {
            conformance_index,
            witness_plans,
            trait_surfaces,
            derived_rules,
            declarations,
            hierarchy,
        } => {
            if !trait_surfaces.contains(&trait_ref.declaration) {
                return ProjectionNormalizationResult::InternalFailure("trait surface is unavailable for projection normalization".into());
            }
            let resolution = crate::impls::resolve_conformance_evidence_with_surfaces(
                conformance_index,
                witness_plans,
                trait_surfaces,
                declarations,
                store,
                *hierarchy,
                subject,
                &trait_ref,
            );
            if std::env::var_os("TELOS_CONTRACT_TRACE").is_some() {
                eprintln!("projection {} as {} => {resolution:?}", store.format_type(subject), trait_ref.declaration.name);
            }
            match resolution {
                ConformanceResolution::Proven(evidence) => {
                    let Some(binding) = evidence.associated_types.get(&projection.requirement) else {
                        return ProjectionNormalizationResult::Incomplete;
                    };
                    if !context.active.insert(projection.clone()) {
                        return ProjectionNormalizationResult::Recursive;
                    }
                    let result = normalize_associated_binding(store, &binding.value, context);
                    context.active.remove(&projection);
                    result
                }
                ConformanceResolution::NotDeclared => {
                    if let Some(rules) = derived_rules {
                        let candidate_rules = rules.rules_for_trait(&trait_ref.declaration);
                        for rule in candidate_rules {
                            let mut impl_bindings = crate::types::substitution::TypeSubstitution::new();
                            impl_bindings.bind(rule.target_parameter, subject);

                            let instantiated_trait_ref = crate::generic_evidence::substitute_trait_ref(&rule.trait_ref, &impl_bindings, store);
                            if instantiated_trait_ref == trait_ref {
                                let mut proof_context = crate::generic_evidence::ConformanceProofContext::new(
                                    None,
                                    Some(conformance_index),
                                    Some(witness_plans),
                                    Some(trait_surfaces),
                                    Some(declarations),
                                    Some(*hierarchy),
                                    Some(store),
                                )
                                .with_derived_rules(Some(rules));

                                let mut all_constraints_satisfied = true;
                                for constraint in &rule.generic_signature.constraints {
                                    let proof = crate::generic_evidence::prove_constraint(constraint, &impl_bindings, &mut proof_context);
                                    if !proof.is_proven() {
                                        all_constraints_satisfied = false;
                                        break;
                                    }
                                }

                                if all_constraints_satisfied {
                                    if let Some(binding) = rule.associated_type_plan.bindings.get(&projection.requirement) {
                                        let AssociatedTypeBindingValue::Type(value_template) = &binding.value_template else {
                                            return ProjectionNormalizationResult::Dynamic(DynamicBoundaryObligation {
                                                reason: "associated type binding is dynamic".into(),
                                            });
                                        };
                                        let instantiated_val = impl_bindings.apply(store, *value_template);
                                        if !context.active.insert(projection.clone()) {
                                            return ProjectionNormalizationResult::Recursive;
                                        }
                                        let result = normalize_type(store, instantiated_val, context);
                                        context.active.remove(&projection);
                                        return result;
                                    } else {
                                        return ProjectionNormalizationResult::Incomplete;
                                    }
                                }
                            }
                        }
                    }
                    ProjectionNormalizationResult::Unknown(UnknownReason::UnderconstrainedTypeVariable)
                }
                ConformanceResolution::InvalidSource(_) | ConformanceResolution::Incomplete(_) => ProjectionNormalizationResult::Incomplete,
                ConformanceResolution::CoherenceConflict(candidates) => ProjectionNormalizationResult::Ambiguous(candidates),
                ConformanceResolution::Unknown(reason) => ProjectionNormalizationResult::Unknown(reason),
                ConformanceResolution::Blocked(reason) => ProjectionNormalizationResult::Blocked(reason),
                ConformanceResolution::Dynamic(obligation) => ProjectionNormalizationResult::Dynamic(obligation),
                ConformanceResolution::Cancelled => ProjectionNormalizationResult::Cancelled,
                ConformanceResolution::BudgetExceeded(report) => ProjectionNormalizationResult::BudgetExceeded(report),
                ConformanceResolution::InternalFailure(message) => ProjectionNormalizationResult::InternalFailure(message),
            }
        }
        ProjectionNormalizationMode::Generic {
            evidence,
            conformance_index,
            witness_plans,
            trait_surfaces,
            derived_rules,
            declarations,
            hierarchy,
        } => {
            // 1. Check assumed conformance for the subject (or any equivalent subject),
            // including supertraits implied by assumed conformances.
            let subject_term = TypeTerm::Canonical(subject);
            let key = GenericConformanceKey::new(subject_term.clone(), trait_ref.clone());
            let has_assumed = evidence.assumed_conformance(&key).is_some()
                || evidence.equivalent_terms(&subject_term).iter().any(|equiv| {
                    evidence
                        .assumed_conformance(&GenericConformanceKey::new(equiv.clone(), trait_ref.clone()))
                        .is_some()
                })
                || evidence.conformances().keys().any(|assumed_key| {
                    (assumed_key.subject == subject_term || evidence.are_equivalent(&assumed_key.subject, &subject_term).is_proven())
                        && crate::traits::instantiated_supertrait_closure(trait_surfaces, &assumed_key.trait_ref, store)
                            .is_some_and(|supertraits| supertraits.iter().any(|supertrait| supertrait == &trait_ref))
                });

            if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                eprintln!(
                    "projection subject={} trait={} requirement={:?} rewritten={} assumed={has_assumed}",
                    store.format_type(subject),
                    trait_ref.declaration.name,
                    projection.requirement,
                    store.format_type(rewritten),
                );
            }

            if has_assumed {
                // 2. Check if there is a unique lexical refinement for this projection
                let proj_term = TypeTerm::Canonical(rewritten);
                let refinement = evidence
                    .concrete_refinement(store, &proj_term)
                    .or_else(|| match evidence.unique_refinement(&proj_term) {
                        Some(TypeTerm::Canonical(ty)) => Some(*ty),
                        _ => None,
                    });
                if let Some(refinement_ty) = refinement {
                    if !context.active.insert(projection.clone()) {
                        return ProjectionNormalizationResult::Recursive;
                    }
                    let result = normalize_type(store, refinement_ty, context);
                    context.active.remove(&projection);
                    return result;
                }

                // A lexical assumption can survive substitution of its
                // subject with a canonical type that also has exact published
                // conformance evidence. In that case use the canonical
                // associated binding; otherwise the assumption alone still
                // leaves this projection symbolic.
                if let (Some(conformance_index), Some(witness_plans)) = (conformance_index, witness_plans) {
                    let resolution = crate::impls::resolve_conformance_evidence_with_surfaces(
                        conformance_index,
                        witness_plans,
                        trait_surfaces,
                        declarations,
                        store,
                        *hierarchy,
                        subject,
                        &trait_ref,
                    );
                    if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                        eprintln!("projection exact fallback resolution={resolution:?}");
                    }
                    if let ConformanceResolution::Proven(exact_evidence) = resolution {
                        let Some(binding) = exact_evidence.associated_types.get(&projection.requirement) else {
                            return ProjectionNormalizationResult::Incomplete;
                        };
                        if !context.active.insert(projection.clone()) {
                            return ProjectionNormalizationResult::Recursive;
                        }
                        let result = normalize_associated_binding(store, &binding.value, context);
                        context.active.remove(&projection);
                        return result;
                    }
                }

                // Assumed conformance without a lexical refinement or exact
                // canonical binding remains symbolic.
                return ProjectionNormalizationResult::Symbolic(rewritten);
            }

            // 1b. Check if assumed evidence or candidate rules entail conformance via a derived rule
            if let Some(rules) = derived_rules {
                let candidate_rules = rules.rules_for_trait(&trait_ref.declaration);
                if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                    eprintln!("projection derived candidates={} for {}", candidate_rules.len(), trait_ref.declaration.name);
                }
                for rule in candidate_rules {
                    let mut impl_bindings = crate::types::substitution::TypeSubstitution::new();
                    impl_bindings.bind(rule.target_parameter, subject);

                    let instantiated_trait_ref = crate::generic_evidence::substitute_trait_ref(&rule.trait_ref, &impl_bindings, store);
                    if instantiated_trait_ref == trait_ref {
                        let mut proof_context = crate::generic_evidence::ConformanceProofContext::new(
                            Some(evidence),
                            *conformance_index,
                            *witness_plans,
                            Some(trait_surfaces),
                            Some(declarations),
                            Some(*hierarchy),
                            Some(store),
                        )
                        .with_derived_rules(Some(rules));

                        let mut all_satisfied = true;
                        for constraint in &rule.generic_signature.constraints {
                            let proof = crate::generic_evidence::prove_constraint(constraint, &impl_bindings, &mut proof_context);
                            if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                                eprintln!("projection derived rule {:?} constraint {:?} proof={proof:?}", rule.trait_ref, constraint);
                            }
                            if !proof.is_proven() {
                                all_satisfied = false;
                                break;
                            }
                        }

                        if all_satisfied {
                            if let Some(binding) = rule.associated_type_plan.bindings.get(&projection.requirement) {
                                let AssociatedTypeBindingValue::Type(value_template) = &binding.value_template else {
                                    return ProjectionNormalizationResult::Dynamic(DynamicBoundaryObligation {
                                        reason: "associated type binding is dynamic".into(),
                                    });
                                };
                                let instantiated_val = impl_bindings.apply(store, *value_template);
                                if !context.active.insert(projection.clone()) {
                                    return ProjectionNormalizationResult::Recursive;
                                }
                                let result = normalize_type(store, instantiated_val, context);
                                context.active.remove(&projection);
                                return result;
                            } else {
                                return ProjectionNormalizationResult::Incomplete;
                            }
                        }
                    }
                }
            }

            // 3. Exact fallback for canonical types
            if let (Some(conformance_index), Some(witness_plans)) = (conformance_index, witness_plans) {
                if !trait_surfaces.contains(&trait_ref.declaration) {
                    return ProjectionNormalizationResult::InternalFailure("trait surface is unavailable for projection normalization".into());
                }
                let resolution = crate::impls::resolve_conformance_evidence_with_surfaces(
                    conformance_index,
                    witness_plans,
                    trait_surfaces,
                    declarations,
                    store,
                    *hierarchy,
                    subject,
                    &trait_ref,
                );
                if std::env::var_os("TELOS_INFERENCE_TRACE").is_some() {
                    let matches = conformance_index.query_exact(store, subject, &trait_ref);
                    eprintln!(
                        "projection canonical fallback subject={} trait={:?} resolution={resolution:?}",
                        store.format_type(subject),
                        trait_ref.declaration
                    );
                    eprintln!("projection canonical matches={matches:?}");
                    for (impl_id, contribution) in conformance_index
                        .iter()
                        .filter(|(_, contribution)| contribution.trait_ref.declaration == trait_ref.declaration)
                    {
                        eprintln!(
                            "projection candidate impl={impl_id:?} trait={:?} head={:?} target={:?} authorized={} eligible={}",
                            contribution.trait_ref, contribution.target_head, contribution.target, contribution.authorized, contribution.eligible
                        );
                    }
                }
                match resolution {
                    ConformanceResolution::Proven(exact_evidence) => {
                        let Some(binding) = exact_evidence.associated_types.get(&projection.requirement) else {
                            return ProjectionNormalizationResult::Incomplete;
                        };
                        if !context.active.insert(projection.clone()) {
                            return ProjectionNormalizationResult::Recursive;
                        }
                        let result = normalize_associated_binding(store, &binding.value, context);
                        context.active.remove(&projection);
                        result
                    }
                    ConformanceResolution::NotDeclared => {
                        if let Some(rules) = derived_rules {
                            let candidate_rules = rules.rules_for_trait(&trait_ref.declaration);
                            for rule in candidate_rules {
                                let mut impl_bindings = crate::types::substitution::TypeSubstitution::new();
                                impl_bindings.bind(rule.target_parameter, subject);

                                let instantiated_trait_ref = crate::generic_evidence::substitute_trait_ref(&rule.trait_ref, &impl_bindings, store);
                                if instantiated_trait_ref == trait_ref {
                                    let mut proof_context = crate::generic_evidence::ConformanceProofContext::new(
                                        None,
                                        Some(conformance_index),
                                        Some(witness_plans),
                                        Some(trait_surfaces),
                                        Some(declarations),
                                        Some(*hierarchy),
                                        Some(store),
                                    )
                                    .with_derived_rules(Some(rules));

                                    let mut all_constraints_satisfied = true;
                                    for constraint in &rule.generic_signature.constraints {
                                        let proof = crate::generic_evidence::prove_constraint(constraint, &impl_bindings, &mut proof_context);
                                        if !proof.is_proven() {
                                            all_constraints_satisfied = false;
                                            break;
                                        }
                                    }

                                    if all_constraints_satisfied {
                                        if let Some(binding) = rule.associated_type_plan.bindings.get(&projection.requirement) {
                                            let AssociatedTypeBindingValue::Type(value_template) = &binding.value_template else {
                                                return ProjectionNormalizationResult::Dynamic(DynamicBoundaryObligation {
                                                    reason: "associated type binding is dynamic".into(),
                                                });
                                            };
                                            let instantiated_val = impl_bindings.apply(store, *value_template);
                                            if !context.active.insert(projection.clone()) {
                                                return ProjectionNormalizationResult::Recursive;
                                            }
                                            let result = normalize_type(store, instantiated_val, context);
                                            context.active.remove(&projection);
                                            return result;
                                        } else {
                                            return ProjectionNormalizationResult::Incomplete;
                                        }
                                    }
                                }
                            }
                        }
                        ProjectionNormalizationResult::Symbolic(rewritten)
                    }
                    ConformanceResolution::InvalidSource(_) | ConformanceResolution::Incomplete(_) => ProjectionNormalizationResult::Incomplete,
                    ConformanceResolution::CoherenceConflict(candidates) => ProjectionNormalizationResult::Ambiguous(candidates),
                    ConformanceResolution::Unknown(reason) => ProjectionNormalizationResult::Unknown(reason),
                    ConformanceResolution::Blocked(reason) => ProjectionNormalizationResult::Blocked(reason),
                    ConformanceResolution::Dynamic(obligation) => ProjectionNormalizationResult::Dynamic(obligation),
                    ConformanceResolution::Cancelled => ProjectionNormalizationResult::Cancelled,
                    ConformanceResolution::BudgetExceeded(report) => ProjectionNormalizationResult::BudgetExceeded(report),
                    ConformanceResolution::InternalFailure(message) => ProjectionNormalizationResult::InternalFailure(message),
                }
            } else {
                ProjectionNormalizationResult::Symbolic(rewritten)
            }
        }
    }
}

fn normalize_type_member_projection(
    store: &mut TypeStore,
    original: TypeId,
    projection: TypeLevelProjection,
    context: &mut ProjectionNormalizationContext<'_>,
) -> ProjectionNormalizationResult {
    let (normalized_subject, subject_symbolic) = match &projection.subject {
        ProjectionSubject::Type(ty) => {
            let res = normalize_type(store, *ty, context);
            let symbolic = res.is_symbolic();
            let Some(norm_ty) = res.type_id() else { return res };
            (ProjectionSubject::Type(norm_ty), symbolic)
        }
        ProjectionSubject::RecordRow(r) => (ProjectionSubject::RecordRow(*r), false),
    };

    let mut normalized_arguments = Vec::with_capacity(projection.arguments.len());
    for arg in projection.arguments.iter() {
        match arg {
            TypeMemberArgument::Type(ty) => {
                let res = normalize_type(store, *ty, context);
                let Some(norm_ty) = res.type_id() else { return res };
                normalized_arguments.push(TypeMemberArgument::Type(norm_ty));
            }
            TypeMemberArgument::Const(super::type_member::ConstTerm::Int(value)) => {
                normalized_arguments.push(TypeMemberArgument::Type(store.exact_int(value.clone())));
            }
            TypeMemberArgument::Const(super::type_member::ConstTerm::SelectorPattern(pattern)) => {
                normalized_arguments.push(TypeMemberArgument::Const(super::type_member::ConstTerm::SelectorPattern(pattern.clone())));
            }
            TypeMemberArgument::RecordRow(r) => normalized_arguments.push(TypeMemberArgument::RecordRow(*r)),
        }
    }

    let orig_kind = store.kind_of(original);
    let rewritten_proj = TypeLevelProjection {
        subject: normalized_subject.clone(),
        selector: projection.selector.clone(),
        arguments: normalized_arguments.clone().into_boxed_slice(),
        source_declaration: projection.source_declaration.clone(),
        viewer: projection.viewer.clone(),
    };
    let rewritten = store.type_member_projection(rewritten_proj, orig_kind);

    // Try intrinsic normalization
    if let Some(res) = normalize_intrinsic_projection(
        store,
        &normalized_subject,
        subject_symbolic,
        &projection.selector,
        &normalized_arguments,
        projection.source_declaration.as_ref(),
        rewritten,
        context,
    ) {
        return res;
    }

    ProjectionNormalizationResult::Symbolic(rewritten)
}

fn mode_declarations<'a>(mode: &'a ProjectionNormalizationMode<'a>) -> Option<&'a DeclarationTypeTable> {
    match mode {
        ProjectionNormalizationMode::Exact { declarations, .. } | ProjectionNormalizationMode::Generic { declarations, .. } => Some(*declarations),
        ProjectionNormalizationMode::AbstractTrait { .. } | ProjectionNormalizationMode::SourceConformance { .. } => None,
    }
}

struct MappedPayload {
    ty: TypeId,
    symbolic: bool,
}

struct MappedRecordRow {
    row_id: RecordRowId,
    symbolic: bool,
}

struct MappedSurfaceArms {
    arms: Box<[crate::types::row::SurfaceRouteArm]>,
    symbolic: bool,
}

fn is_type_to_type_transform(store: &mut TypeStore, transform: TypeId) -> bool {
    let expected_kind = store.arrow_kind_from_kinds(&[crate::types::id::KindId::TYPE], crate::types::id::KindId::TYPE);
    store.kind_of(transform) == expected_kind
}

/// Maps every field payload and typed anonymous remainder of a record row,
/// preserving field keys, optionality, and closed/open semantics.
///
/// Returns `Ok(None)` when the transform is not `Type -> Type` or when the row
/// carries an open tail that cannot be reduced. Propagates terminal outcomes
/// and `TypeApplicationError` failures losslessly via `Err`.
fn map_record_row_data(
    store: &mut TypeStore,
    row_id: RecordRowId,
    transform_fn: TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Result<Option<MappedRecordRow>, ProjectionNormalizationResult> {
    if !is_type_to_type_transform(store, transform_fn) {
        return Ok(None);
    }
    let row = store.record_row(row_id).clone();
    let mut symbolic = false;
    // `MapRow({ fields | R }, F) = { map(fields, F) | MapRow(R, F) }`
    // (TDR-0087 §6). Only a closed or typed anonymous tail reduces;
    // any other tail keeps the whole projection symbolic rather than
    // leaving unknown fields untransformed.
    let tail = match row.tail {
        crate::types::row::RecordRowTail::Closed => crate::types::row::RecordRowTail::Closed,
        crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
            let mapped = map_structural_payload(store, transform_fn, value_type, context)?;
            symbolic |= mapped.symbolic;
            crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed {
                key_type,
                value_type: mapped.ty,
            })
        }
        crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { .. })
        | crate::types::row::RecordRowTail::Parameter(_)
        | crate::types::row::RecordRowTail::Projection(_) => return Ok(None),
    };
    let mut transformed_fields = Vec::with_capacity(row.fields.len());
    for field in row.fields.iter() {
        let mapped = map_structural_payload(store, transform_fn, field.ty, context)?;
        symbolic |= mapped.symbolic;
        transformed_fields.push(RecordRowField {
            key: field.key.clone(),
            ty: mapped.ty,
            presence: field.presence,
        });
    }
    let mapped_row_id = store
        .record_row_checked(transformed_fields, tail)
        .map_err(|error| ProjectionNormalizationResult::InternalFailure(format!("record rebuilding failed: {error:?}").into_boxed_str()))?;
    Ok(Some(MappedRecordRow {
        row_id: mapped_row_id,
        symbolic,
    }))
}

/// Applies a validated `Type -> Type` structural `Map` transform to one payload
/// type and normalizes the result without collapsing symbolic or terminal outcomes.
fn map_structural_payload(
    store: &mut TypeStore,
    transform: TypeId,
    payload: TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Result<MappedPayload, ProjectionNormalizationResult> {
    let applied = store
        .apply_type_form(transform, &[payload])
        .map_err(|error| ProjectionNormalizationResult::InternalFailure(error.to_string().into_boxed_str()))?;
    if store.kind_of(applied) != crate::types::id::KindId::TYPE {
        return Err(ProjectionNormalizationResult::InternalFailure(
            format!("structural map transform produced non-Type result kind {:?}", store.kind_of(applied)).into_boxed_str(),
        ));
    }
    match normalize_type(store, applied, context) {
        ProjectionNormalizationResult::Normalized(ty) => Ok(MappedPayload { ty, symbolic: false }),
        ProjectionNormalizationResult::Symbolic(ty) => Ok(MappedPayload { ty, symbolic: true }),
        terminal => Err(terminal),
    }
}

/// Transform the declared topology, including required bottom components.
fn map_tuple_shape(
    store: &mut TypeStore,
    tuple: TupleType,
    transform: TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Result<MappedPayload, ProjectionNormalizationResult> {
    let mut symbolic = false;
    let mut elements = Vec::with_capacity(tuple.elements.len());
    for elem in tuple.elements.iter() {
        let mapped = map_structural_payload(store, transform, elem.ty, context)?;
        symbolic |= mapped.symbolic;
        elements.push(TupleTypeElement {
            label: elem.label.clone(),
            ty: mapped.ty,
        });
    }
    let mut tails = [tuple.positional_remainder, tuple.labeled_remainder];
    for tail in &mut tails {
        let bound = match *tail {
            AnonymousTupleRemainder::None => continue,
            AnonymousTupleRemainder::Typed(ty) => ty,
            AnonymousTupleRemainder::Unconstrained => store.any(),
        };
        let mapped = map_structural_payload(store, transform, bound, context)?;
        symbolic |= mapped.symbolic;
        *tail = AnonymousTupleRemainder::Typed(mapped.ty);
    }
    let ty = store
        .try_open_tuple(elements.into_boxed_slice(), tails[0], tails[1])
        .map_err(|error| ProjectionNormalizationResult::InternalFailure(error.to_string().into_boxed_str()))?;
    Ok(MappedPayload { ty, symbolic })
}

fn normalize_intrinsic_projection(
    store: &mut TypeStore,
    subject: &ProjectionSubject,
    subject_symbolic: bool,
    selector: &TypeMemberSelector,
    arguments: &[TypeMemberArgument],
    source_declaration: Option<&TypeMemberDeclarationId>,
    symbolic_fallback: TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Option<ProjectionNormalizationResult> {
    let declarations = mode_declarations(&context.mode);
    let result_kind = store.kind_of(symbolic_fallback);
    let resolved = resolve_intrinsic_projection_operation(store, declarations, subject, selector, arguments, source_declaration, result_kind).ok()?;
    let intrinsic = resolved.operation;
    // Canonicalize symbolic chains before attempting concrete row reduction.
    // Requirements is innermost; the last tail operation wins. Never rewrite
    // a source-defined associated member merely because its name matches.
    if matches!(
        intrinsic,
        IntrinsicTypeOperation::ProtocolOpen | IntrinsicTypeOperation::ProtocolClosed | IntrinsicTypeOperation::ProtocolRequirements
    ) && let ProjectionSubject::Type(subject_ty) = subject
        && let TypeData::TypeMemberProjection(inner) = store.get(*subject_ty).clone()
        && inner.source_declaration.is_none()
        && inner.arguments.is_empty()
        && let Some(inner_operation) = derived_surface_operation(&inner.selector)
        && matches!(
            inner_operation,
            IntrinsicTypeOperation::ProtocolOpen | IntrinsicTypeOperation::ProtocolClosed | IntrinsicTypeOperation::ProtocolRequirements
        )
        && let TypeData::TypeMemberProjection(outer) = store.get(symbolic_fallback).clone()
    {
        if intrinsic == inner_operation {
            return Some(ProjectionNormalizationResult::Symbolic(*subject_ty));
        }
        if intrinsic != IntrinsicTypeOperation::ProtocolRequirements && inner_operation != IntrinsicTypeOperation::ProtocolRequirements {
            let mut outer = outer;
            outer.subject = inner.subject;
            let canonical = store.type_member_projection(outer, result_kind);
            return Some(normalize_type(store, canonical, context));
        }
        if intrinsic == IntrinsicTypeOperation::ProtocolRequirements {
            let mut requirements = outer;
            requirements.subject = inner.subject.clone();
            let requirements = store.type_member_projection(requirements, result_kind);
            let mut tail = inner;
            tail.subject = ProjectionSubject::Type(requirements);
            let canonical = store.type_member_projection(tail, result_kind);
            return Some(normalize_type(store, canonical, context));
        }
    }
    let subject_data = if matches!(
        intrinsic,
        IntrinsicTypeOperation::TuplePositionals
            | IntrinsicTypeOperation::TupleLabeled
            | IntrinsicTypeOperation::TupleEntries
            | IntrinsicTypeOperation::TupleElement
            | IntrinsicTypeOperation::TupleAt
            | IntrinsicTypeOperation::TupleMap
    ) {
        None
    } else {
        match subject {
            ProjectionSubject::Type(ty) => match store.get(*ty).clone() {
                TypeData::Tuple(tuple) => Some(TypeData::Tuple(tuple)),
                TypeData::TupleFromPacks { positionals, labeled } => match (store.get(positionals).clone(), store.get(labeled).clone()) {
                    (TypeData::TypePack(pos), TypeData::LabeledTypePack(lab)) => {
                        let mut elems = Vec::with_capacity(pos.len() + lab.len());
                        for p in pos.iter() {
                            elems.push(TupleTypeElement::unlabeled(*p));
                        }
                        for l in lab.iter() {
                            elems.push(TupleTypeElement::labeled(l.label.clone(), l.element));
                        }
                        Some(TypeData::Tuple(TupleType::closed(elems.into_boxed_slice())))
                    }
                    _ => Some(TypeData::TupleFromPacks { positionals, labeled }),
                },
                TypeData::Unit => Some(TypeData::Tuple(TupleType::closed(Box::new([])))),
                TypeData::Record(row_id) => Some(TypeData::Record(row_id)),
                TypeData::TypePack(elems) => Some(TypeData::TypePack(elems)),
                TypeData::LabeledTypePack(elems) => Some(TypeData::LabeledTypePack(elems)),
                TypeData::CompleteTypePack { positionals, labeled } => Some(TypeData::CompleteTypePack { positionals, labeled }),
                _ => None,
            },
            ProjectionSubject::RecordRow(_) => None,
        }
    };

    match intrinsic {
        IntrinsicTypeOperation::TuplePositionals | IntrinsicTypeOperation::TupleLabeled | IntrinsicTypeOperation::TupleEntries => {
            let ProjectionSubject::Type(receiver) = subject else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            // Canonical Tuple Self carries its shape through the declaration's
            // complete-pack binder. Reduce lane projections to the same
            // TupleFromPacks representation used by native type metadata.
            if intrinsic != IntrinsicTypeOperation::TupleEntries
                && let TypeData::SelfType(term) = store.get(*receiver).clone()
                && let Some(declarations) = mode_declarations(&context.mode)
                && let Some(signature) = declarations.generic_signature(&term.owner)
                && let [parameter] = signature.parameters.as_ref()
            {
                let data = store.type_parameter(*parameter);
                if data.kind == super::id::KindId::COMPLETE_TYPE_PACK && data.mode == crate::types::parameter::GenericParameterMode::CompletePack {
                    let complete = store.parameter_form(*parameter);
                    let projected = if intrinsic == IntrinsicTypeOperation::TuplePositionals {
                        store.project_positionals(complete)
                    } else {
                        store.project_labeled(complete)
                    };
                    if let Ok(projected) = projected {
                        let empty_positionals = match store.type_pack(Box::new([])) {
                            Ok(value) => value,
                            Err(error) => return Some(ProjectionNormalizationResult::InternalFailure(error.to_string().into_boxed_str())),
                        };
                        let empty_labeled = match store.labeled_type_pack(Box::new([])) {
                            Ok(value) => value,
                            Err(error) => return Some(ProjectionNormalizationResult::InternalFailure(error.to_string().into_boxed_str())),
                        };
                        let lanes = if intrinsic == IntrinsicTypeOperation::TuplePositionals {
                            store.tuple_from_packs(projected, empty_labeled)
                        } else {
                            store.tuple_from_packs(empty_positionals, projected)
                        };
                        return Some(match lanes {
                            Ok(value) => normalize_type(store, value, context),
                            Err(error) => ProjectionNormalizationResult::InternalFailure(error.to_string().into_boxed_str()),
                        });
                    }
                }
            }
            let members = match store.get(*receiver) {
                TypeData::Union(members) => members.to_vec(),
                _ => vec![*receiver],
            };
            let mut results = Vec::with_capacity(members.len());
            let mut control = super::tuple_calculus::CalculusControl {
                budget: context.budget,
                cancel: context.cancel,
                authority: None,
            };
            for member in members {
                if let Err(terminal) = control.step() {
                    return Some(terminal);
                }
                if intrinsic == IntrinsicTypeOperation::TupleEntries {
                    results.push(member);
                    continue;
                }
                let positional = intrinsic == IntrinsicTypeOperation::TuplePositionals;
                if let Some(shape) = store.tuple_shape(member) {
                    let (fixed, p, l) = if positional {
                        (shape.positional_fixed, shape.positional_tail, AnonymousTupleRemainder::None)
                    } else {
                        (shape.labeled_fixed, AnonymousTupleRemainder::None, shape.labeled_tail)
                    };
                    for _ in fixed {
                        if let Err(terminal) = control.step() {
                            return Some(terminal);
                        }
                    }
                    let fixed = fixed.to_vec().into_boxed_slice();
                    results.push(store.open_tuple(fixed, p, l));
                } else if let TypeData::TupleFromPacks { positionals, labeled } = store.get(member).clone() {
                    let empty_pos = store.type_pack(Box::new([])).expect("empty positional lane");
                    let empty_lab = store.labeled_type_pack(Box::new([])).expect("empty labeled lane");
                    let (p, l) = if positional { (positionals, empty_lab) } else { (empty_pos, labeled) };
                    match store.tuple_from_packs(p, l) {
                        Ok(ty) => results.push(ty),
                        Err(error) => return Some(ProjectionNormalizationResult::InternalFailure(error.to_string().into_boxed_str())),
                    }
                } else {
                    return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
                }
            }
            let result = store.union(&results);
            Some(normalize_type(store, result, context))
        }
        IntrinsicTypeOperation::TupleElement | IntrinsicTypeOperation::TupleAt => {
            use super::tuple_calculus::{self, CalculusControl, LookupKey, Observation};
            let ProjectionSubject::Type(receiver) = subject else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            let resolver = context.inhabitance_resolver;
            let enums = resolver.and_then(|r| r.enum_semantics_table());
            let data = resolver.and_then(|r| r.data_semantics_table());
            let hierarchy = resolver.and_then(|r| r.class_hierarchy());
            let empty_hierarchy = super::relation::MapTypeHierarchy::new();
            let observe = |owner: &crate::identity::DeclarationId, is_enum| {
                if let Some(resolver) = resolver {
                    resolver.observe_inhabitance_owner(owner, is_enum);
                }
            };
            let observe_missing = |owner: &crate::identity::DeclarationId| {
                if let Some(resolver) = resolver {
                    resolver.observe_missing_inhabitance_owner(owner);
                }
            };
            let mode_hierarchy = match &context.mode {
                ProjectionNormalizationMode::Exact { hierarchy, .. } | ProjectionNormalizationMode::Generic { hierarchy, .. } => Some(*hierarchy),
                _ => None,
            };
            let authority = (resolver.is_some() || context.inhabitance_tables.is_some())
                .then(|| mode_declarations(&context.mode))
                .flatten()
                .map(|declarations| tuple_calculus::InhabitanceAuthority {
                    declarations,
                    hierarchy: hierarchy
                        .as_deref()
                        .map(|h| h as &dyn super::relation::TypeHierarchy)
                        .or(mode_hierarchy)
                        .unwrap_or(&empty_hierarchy),
                    enums: enums.as_deref().or(context.inhabitance_tables.map(|(_, e)| e)),
                    data: data.as_deref().or(context.inhabitance_tables.map(|(d, _)| d)),
                    observe: &observe,
                    observe_missing: Some(&observe_missing),
                });
            let mut control = CalculusControl {
                budget: context.budget,
                cancel: context.cancel,
                authority,
            };
            let result = if intrinsic == IntrinsicTypeOperation::TupleAt {
                let Some(TypeMemberArgument::Type(arg)) = arguments.first() else {
                    return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
                };
                let Some(idx) = store.exact_int_value(*arg) else {
                    return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
                };
                tuple_calculus::lookup(store, *receiver, LookupKey::Integer(&idx.to_bigint()), &mut control).map(|outcome| match outcome {
                    Observation::Resolved(facts) => Observation::Resolved(facts.payload),
                    Observation::Uninhabited => Observation::Uninhabited,
                    Observation::Symbolic => Observation::Symbolic,
                })
            } else {
                tuple_calculus::element(store, *receiver, &mut control)
            };
            Some(match result {
                Ok(Observation::Resolved(ty)) => normalize_type(store, ty, context),
                Ok(Observation::Uninhabited) => ProjectionNormalizationResult::Normalized(store.never()),
                Ok(Observation::Symbolic) => ProjectionNormalizationResult::Symbolic(symbolic_fallback),
                Err(terminal) => terminal,
            })
        }
        IntrinsicTypeOperation::TupleMap => {
            let Some(TypeMemberArgument::Type(transform)) = arguments.first() else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            let transform = *transform;
            if !is_type_to_type_transform(store, transform) {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            }
            let ProjectionSubject::Type(receiver) = subject else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            let members = match store.get(*receiver) {
                TypeData::Union(members) => members.to_vec(),
                _ => vec![*receiver],
            };
            let mut symbolic = false;
            let mut outputs = Vec::with_capacity(members.len());
            for member in members {
                if let Err(report) = context.budget.charge_step() {
                    return Some(ProjectionNormalizationResult::BudgetExceeded(report));
                }
                if context.cancel.is_cancelled() {
                    return Some(ProjectionNormalizationResult::Cancelled);
                }
                let tuple = match store.get(member).clone() {
                    TypeData::Unit => TupleType::closed(Box::new([])),
                    TypeData::Tuple(tuple) => tuple,
                    _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
                };
                match map_tuple_shape(store, tuple, transform, context) {
                    Ok(mapped) => {
                        symbolic |= mapped.symbolic;
                        outputs.push(mapped.ty);
                    }
                    Err(early) => return Some(early),
                }
            }
            let mapped = store.union(&outputs);
            Some(if symbolic {
                ProjectionNormalizationResult::Symbolic(mapped)
            } else {
                ProjectionNormalizationResult::Normalized(mapped)
            })
        }
        IntrinsicTypeOperation::RecordMap => {
            let transform_fn = match arguments.first()? {
                TypeMemberArgument::Type(ty) => *ty,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            let row_id = match subject_data? {
                TypeData::Record(row_id) => row_id,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            let mapped_row = match map_record_row_data(store, row_id, transform_fn, context) {
                Ok(Some(row)) => row,
                Ok(None) => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
                Err(early) => return Some(early),
            };
            let mapped_record = store.record_type(mapped_row.row_id);
            Some(if mapped_row.symbolic {
                ProjectionNormalizationResult::Symbolic(mapped_record)
            } else {
                ProjectionNormalizationResult::Normalized(mapped_record)
            })
        }
        IntrinsicTypeOperation::TypePackMap => {
            let transform_fn = match arguments.first()? {
                TypeMemberArgument::Type(ty) => *ty,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            if !is_type_to_type_transform(store, transform_fn) {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            }
            let elems = match subject_data? {
                TypeData::TypePack(elems) => elems,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            Some(normalize_type_pack_lane(store, &elems, transform_fn, context))
        }
        IntrinsicTypeOperation::LabeledTypePackMap => {
            let transform_fn = match arguments.first()? {
                TypeMemberArgument::Type(ty) => *ty,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            if !is_type_to_type_transform(store, transform_fn) {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            }
            let elems = match subject_data? {
                TypeData::LabeledTypePack(elems) => elems,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            Some(normalize_labeled_type_pack_lane(store, &elems, transform_fn, context))
        }
        IntrinsicTypeOperation::RecordFields => {
            if source_declaration.is_none() {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            }
            let Some(row_id) = selected_record_fields_row(store, declarations, symbolic_fallback) else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            let ProjectionSubject::Type(subject_ty) = subject else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            match store.get(*subject_ty) {
                TypeData::Record(_) => {
                    if subject_symbolic {
                        Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback))
                    } else {
                        Some(ProjectionNormalizationResult::Normalized(symbolic_fallback))
                    }
                }
                TypeData::Applied { .. } => {
                    let record_ty = store.record_type(row_id);
                    let norm_record = normalize_type(store, record_ty, context);
                    let norm_symbolic = norm_record.is_symbolic();
                    let Some(norm_record_ty) = norm_record.type_id() else {
                        return Some(norm_record);
                    };
                    let carrier = store.type_member_projection(
                        TypeLevelProjection {
                            subject: ProjectionSubject::Type(norm_record_ty),
                            selector: selector.clone(),
                            arguments: Box::new([]),
                            source_declaration: source_declaration.cloned(),
                            viewer: None,
                        },
                        crate::types::id::KindId::RECORD_ROW,
                    );
                    if norm_symbolic || subject_symbolic {
                        Some(ProjectionNormalizationResult::Symbolic(carrier))
                    } else {
                        Some(ProjectionNormalizationResult::Normalized(carrier))
                    }
                }
                _ => Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            }
        }
        IntrinsicTypeOperation::RecordValue => {
            let row_id = match subject_data? {
                TypeData::Record(row_id) => row_id,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            let row = store.record_row(row_id).clone();
            if row.tail != crate::types::row::RecordRowTail::Closed {
                Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback))
            } else if row.fields.is_empty() {
                Some(ProjectionNormalizationResult::Normalized(store.never()))
            } else {
                let field_types: Vec<TypeId> = row.fields.iter().map(|f| f.ty).collect();
                let union_ty = store.union(&field_types);
                Some(ProjectionNormalizationResult::Normalized(union_ty))
            }
        }
        IntrinsicTypeOperation::RecordRowMap => {
            let transform_fn = match arguments.first()? {
                TypeMemberArgument::Type(ty) => *ty,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            let row_id = match subject {
                ProjectionSubject::RecordRow(row_id) => *row_id,
                ProjectionSubject::Type(subject_ty) => match selected_record_fields_row(store, declarations, *subject_ty) {
                    Some(row_id) => row_id,
                    None => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
                },
            };
            let mapped_row = match map_record_row_data(store, row_id, transform_fn, context) {
                Ok(Some(row)) => row,
                Ok(None) => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
                Err(early) => return Some(early),
            };
            let record_owner = mode_declarations(&context.mode)
                .and_then(|table| table.intrinsic_type_owner_declaration(IntrinsicTypeOwner::Record))
                .unwrap_or_else(|| crate::core_surface::StructuralDomainUniverseIds::canonical().record.clone());
            let fields_selector = TypeMemberSelector::named("Fields");
            let mapped_record = store.record_type(mapped_row.row_id);
            let mapped_fields = store.type_member_projection(
                TypeLevelProjection {
                    subject: ProjectionSubject::Type(mapped_record),
                    selector: fields_selector.clone(),
                    arguments: Box::new([]),
                    source_declaration: Some(TypeMemberDeclarationId::new(record_owner, fields_selector)),
                    viewer: None,
                },
                crate::types::id::KindId::RECORD_ROW,
            );
            Some(if mapped_row.symbolic {
                ProjectionNormalizationResult::Symbolic(mapped_fields)
            } else {
                ProjectionNormalizationResult::Normalized(mapped_fields)
            })
        }
        IntrinsicTypeOperation::CompleteTypePackPositionals => match subject_data? {
            TypeData::CompleteTypePack { positionals, .. } => Some(ProjectionNormalizationResult::Normalized(positionals)),
            _ => Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
        },
        IntrinsicTypeOperation::CompleteTypePackLabeled => match subject_data? {
            TypeData::CompleteTypePack { labeled, .. } => Some(ProjectionNormalizationResult::Normalized(labeled)),
            _ => Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
        },
        IntrinsicTypeOperation::CompleteTypePackMap => {
            let transform_fn = match arguments.first()? {
                TypeMemberArgument::Type(ty) => *ty,
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            if !is_type_to_type_transform(store, transform_fn) {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            }
            let (pos_ty, lab_ty) = match subject_data? {
                TypeData::CompleteTypePack { positionals, labeled } => (positionals, labeled),
                _ => return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
            };
            let (TypeData::TypePack(pos_elems), TypeData::LabeledTypePack(lab_elems)) = (store.get(pos_ty).clone(), store.get(lab_ty).clone()) else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            let pos_res = normalize_type_pack_lane(store, &pos_elems, transform_fn, context);
            let pos_symbolic = pos_res.is_symbolic();
            let Some(norm_pos) = pos_res.type_id() else {
                return Some(pos_res);
            };
            let lab_res = normalize_labeled_type_pack_lane(store, &lab_elems, transform_fn, context);
            let lab_symbolic = lab_res.is_symbolic();
            let Some(norm_lab) = lab_res.type_id() else {
                return Some(lab_res);
            };
            let symbolic = pos_symbolic || lab_symbolic;
            Some(match store.complete_type_pack(norm_pos, norm_lab) {
                Ok(normalized) if symbolic => ProjectionNormalizationResult::Symbolic(normalized),
                Ok(normalized) => ProjectionNormalizationResult::Normalized(normalized),
                Err(error) => ProjectionNormalizationResult::InternalFailure(format!("complete pack rebuilding failed: {error:?}").into_boxed_str()),
            })
        }
        IntrinsicTypeOperation::UnorderedShapeLookup | IntrinsicTypeOperation::UnorderedShapeView | IntrinsicTypeOperation::UnorderedShapeTail => None,
        IntrinsicTypeOperation::BehavioralSurface => {
            let ProjectionSubject::Type(subject_ty) = subject else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            // A protocol form is its own surface ("protocol form | itself"),
            // which also makes `T::Surface::Surface == T::Surface`.
            if is_protocol_form(store, *subject_ty) {
                Some(ProjectionNormalizationResult::Normalized(*subject_ty))
            } else {
                Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback))
            }
        }
        IntrinsicTypeOperation::ProtocolPick => {
            let ProjectionSubject::Type(subject_ty) = subject else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            let decoded_pattern: Option<telos_common::selector::SelectorPattern> = match arguments {
                [TypeMemberArgument::Const(super::type_member::ConstTerm::SelectorPattern(pattern))] => Some(pattern.clone()),
                [TypeMemberArgument::Type(ty)] => match store.get(*ty) {
                    TypeData::Exact(val_id) => match store.value_data(*val_id) {
                        Some(crate::static_value::StaticValueData::SelectorPattern(pattern)) => Some(pattern.clone()),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            };
            let Some(pattern) = decoded_pattern else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            // Nominal surface projection does not yet preserve every generic
            // and rest route. Only select an already canonical surface here.
            Some(match pick_known_surface(store, *subject_ty, &pattern) {
                Some(fragment) => ProjectionNormalizationResult::Normalized(fragment),
                None => ProjectionNormalizationResult::Symbolic(symbolic_fallback),
            })
        }
        IntrinsicTypeOperation::BehavioralAssociated
        | IntrinsicTypeOperation::ProtocolLookup
        | IntrinsicTypeOperation::ProtocolResolve
        | IntrinsicTypeOperation::ProtocolOmit
        | IntrinsicTypeOperation::ProtocolOptional => Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
        IntrinsicTypeOperation::ProtocolAllOptional
        | IntrinsicTypeOperation::ProtocolClosed
        | IntrinsicTypeOperation::ProtocolOpen
        | IntrinsicTypeOperation::ProtocolRequirements
        | IntrinsicTypeOperation::ProtocolMerge
        | IntrinsicTypeOperation::ProtocolOverride
        | IntrinsicTypeOperation::ProtocolMapResults
        | IntrinsicTypeOperation::ProtocolMapArguments => {
            let ProjectionSubject::Type(subject_ty) = subject else {
                return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
            };
            Some(
                match normalize_surface_operator(store, intrinsic, *subject_ty, subject_symbolic, arguments, context) {
                    Ok(Some(mapped)) if mapped.symbolic => ProjectionNormalizationResult::Symbolic(mapped.ty),
                    Ok(Some(mapped)) => ProjectionNormalizationResult::Normalized(mapped.ty),
                    Ok(None) => ProjectionNormalizationResult::Symbolic(symbolic_fallback),
                    Err(early) => early,
                },
            )
        }
    }
}

/// Whether `ty` is already a protocol form: a surface row type, or a symbolic
/// derived projection that returns one (SURF-OPS-CLOSED).
pub(crate) fn is_protocol_form(store: &TypeStore, ty: TypeId) -> bool {
    match store.get(ty) {
        TypeData::Surface(_) | TypeData::RecursiveSurface(_) => true,
        TypeData::TypeMemberProjection(projection) => is_protocol_form_selector(&projection.selector),
        _ => false,
    }
}

/// Whether `selector` names a derived Behavioral/Protocol projection whose result
/// is itself a protocol form (excluding member signature lookups).
pub(crate) fn is_protocol_form_selector(selector: &TypeMemberSelector) -> bool {
    matches!(
        derived_surface_operation(selector),
        Some(
            IntrinsicTypeOperation::BehavioralSurface
                | IntrinsicTypeOperation::BehavioralAssociated
                | IntrinsicTypeOperation::ProtocolPick
                | IntrinsicTypeOperation::ProtocolOmit
                | IntrinsicTypeOperation::ProtocolMerge
                | IntrinsicTypeOperation::ProtocolOverride
                | IntrinsicTypeOperation::ProtocolOptional
                | IntrinsicTypeOperation::ProtocolAllOptional
                | IntrinsicTypeOperation::ProtocolClosed
                | IntrinsicTypeOperation::ProtocolOpen
                | IntrinsicTypeOperation::ProtocolRequirements
                | IntrinsicTypeOperation::ProtocolMapResults
                | IntrinsicTypeOperation::ProtocolMapArguments
        )
    )
}

/// The `T::Surface` subject of a Behavioral surface projection.
pub(crate) fn behavioral_surface_subject(store: &TypeStore, ty: TypeId) -> Option<TypeId> {
    let TypeData::TypeMemberProjection(projection) = store.get(ty) else {
        return None;
    };
    match (&projection.subject, derived_surface_operation(&projection.selector)) {
        (ProjectionSubject::Type(subject), Some(IntrinsicTypeOperation::BehavioralSurface)) => Some(*subject),
        _ => None,
    }
}

/// Evaluates a row-preserving surface operator over a ground protocol row.
///
/// Returns `Ok(None)` when the subject (or argument) row is not yet a concrete
/// `Surface` with an `Open`/`Closed` tail, or when a route cannot reduce
/// structurally; the projection then stays symbolic (SURF-ASSUMED). Symbolic
/// rest clauses are carried, never enumerated (SURF-REST-OPERATORS).
fn normalize_surface_operator(
    store: &mut TypeStore,
    operation: IntrinsicTypeOperation,
    subject: TypeId,
    subject_symbolic: bool,
    arguments: &[TypeMemberArgument],
    context: &mut ProjectionNormalizationContext<'_>,
) -> Result<Option<MappedPayload>, ProjectionNormalizationResult> {
    use crate::types::row::{SurfaceRowData, SurfaceRowTail};
    let ground_row = |store: &TypeStore, ty: TypeId| -> Option<SurfaceRowData> {
        let TypeData::Surface(row_id) = store.get(ty) else {
            return None;
        };
        let row = store.surface_row(*row_id).clone();
        matches!(row.tail, SurfaceRowTail::Open | SurfaceRowTail::Closed).then_some(row)
    };
    let argument_type = |index: usize| match arguments.get(index) {
        Some(TypeMemberArgument::Type(ty)) => Some(*ty),
        _ => None,
    };
    if matches!(
        operation,
        IntrinsicTypeOperation::ProtocolMapResults | IntrinsicTypeOperation::ProtocolMapArguments
    ) {
        let Some(transform) = argument_type(0) else {
            return Ok(None);
        };
        if !is_type_to_type_transform(store, transform) {
            return Ok(None);
        }
        // TMAP-IDENTITY: an identity recipe maps every surface, including a
        // symbolic one, to itself.
        if is_identity_type_map(store, transform) {
            return Ok(Some(MappedPayload {
                ty: subject,
                symbolic: subject_symbolic,
            }));
        }
    }
    let subject = ground_behavioral_surface(store, subject, context).unwrap_or(subject);
    // Tail replacement and required-entry filtering are defined even on a
    // captured tail. Recursive references inside retained contracts are left
    // untouched: the projection is shallow, not a recursive type map.
    if matches!(
        operation,
        IntrinsicTypeOperation::ProtocolClosed | IntrinsicTypeOperation::ProtocolOpen | IntrinsicTypeOperation::ProtocolRequirements
    ) {
        let (row_id, recursive) = match store.get(subject) {
            TypeData::Surface(row) => (*row, false),
            TypeData::RecursiveSurface(row) => (*row, true),
            _ => return Ok(None),
        };
        let row = store.surface_row(row_id).clone();
        let requirements = operation == IntrinsicTypeOperation::ProtocolRequirements;
        let tail = match operation {
            IntrinsicTypeOperation::ProtocolClosed => SurfaceRowTail::Closed,
            IntrinsicTypeOperation::ProtocolOpen => SurfaceRowTail::Open,
            _ => row.tail,
        };
        let rebuilt = if requirements { row.requirements() } else { row.with_tail(tail) };
        if recursive {
            // A changed recursive root needs capture-avoiding unfolding of
            // SurfaceSelf references before rebuilding a shallow projection.
            // Until that is available, retain the symbolic operation rather
            // than silently changing nested callable contracts.
            return Ok((rebuilt == row).then_some(MappedPayload {
                ty: subject,
                symbolic: subject_symbolic,
            }));
        }
        let ty = store.surface(rebuilt);
        return Ok(Some(MappedPayload {
            ty,
            symbolic: subject_symbolic,
        }));
    }
    let Some(row) = ground_row(store, subject) else {
        return Ok(None);
    };
    let mut symbolic = false;
    let rebuilt = match operation {
        IntrinsicTypeOperation::ProtocolAllOptional => {
            let entries = row
                .entries
                .iter()
                .cloned()
                .map(|mut entry| {
                    entry.optional = true;
                    entry
                })
                .collect();
            let rest = row
                .rest_entries
                .iter()
                .cloned()
                .map(|mut entry| {
                    entry.optional = true;
                    entry
                })
                .collect();
            SurfaceRowData::new(entries, rest, row.tail)
                .map_err(|error| ProjectionNormalizationResult::InternalFailure(format!("surface rebuilding failed: {error:?}").into_boxed_str()))?
        }
        IntrinsicTypeOperation::ProtocolMerge | IntrinsicTypeOperation::ProtocolOverride => {
            let Some(other_ty) = argument_type(0) else {
                return Ok(None);
            };
            let Some(other) = ground_row(store, other_ty) else {
                return Ok(None);
            };
            let mut entries = row.entries.to_vec();
            for entry in other.entries.iter() {
                match entries.iter().position(|existing| existing.selector == entry.selector) {
                    // Merge: shared entries must agree exactly; otherwise the
                    // term stays stuck for the checker to reject.
                    Some(position) if operation == IntrinsicTypeOperation::ProtocolMerge => {
                        if entries[position] != *entry {
                            return Ok(None);
                        }
                    }
                    Some(position) => entries[position] = entry.clone(),
                    None => entries.push(entry.clone()),
                }
            }
            let mut rest = row.rest_entries.to_vec();
            rest.extend(other.rest_entries.iter().cloned());
            let tail = if row.tail == SurfaceRowTail::Closed && other.tail == SurfaceRowTail::Closed {
                SurfaceRowTail::Closed
            } else {
                SurfaceRowTail::Open
            };
            SurfaceRowData::new(entries, rest, tail)
                .map_err(|error| ProjectionNormalizationResult::InternalFailure(format!("surface rebuilding failed: {error:?}").into_boxed_str()))?
        }
        IntrinsicTypeOperation::ProtocolMapResults | IntrinsicTypeOperation::ProtocolMapArguments => {
            let Some(transform) = argument_type(0) else {
                return Ok(None);
            };
            let results = operation == IntrinsicTypeOperation::ProtocolMapResults;
            let mut entries = row.entries.to_vec();
            for entry in &mut entries {
                let Some(mapped_arms) = map_surface_arms(store, &entry.arms, transform, results, context)? else {
                    return Ok(None);
                };
                symbolic |= mapped_arms.symbolic;
                entry.arms = mapped_arms.arms;
            }
            let mut rest = row.rest_entries.to_vec();
            for entry in &mut rest {
                let Some(mapped_arms) = map_surface_arms(store, &entry.arms, transform, results, context)? else {
                    return Ok(None);
                };
                symbolic |= mapped_arms.symbolic;
                entry.arms = mapped_arms.arms;
            }
            SurfaceRowData::new(entries, rest, row.tail)
                .map_err(|error| ProjectionNormalizationResult::InternalFailure(format!("surface rebuilding failed: {error:?}").into_boxed_str()))?
        }
        _ => return Ok(None),
    };
    Ok(Some(MappedPayload {
        ty: store.surface(rebuilt),
        symbolic,
    }))
}

/// Whether `transform` is an identity type-map recipe (TMAP-IDENTITY): a
/// one-parameter `Type -> Type` form whose body is exactly its parameter.
pub fn is_identity_type_map(store: &TypeStore, transform: TypeId) -> bool {
    let TypeData::Lambda(lambda) = store.get(transform) else {
        return false;
    };
    let lambda = store.arena().get_lambda(*lambda);
    lambda.parameter_kinds.as_ref() == [crate::types::id::KindId::TYPE]
        && lambda.result_kind == crate::types::id::KindId::TYPE
        && matches!(
            store.arena().get_scoped(lambda.body),
            crate::types::type_lambda::ScopedTypeData::Bound { depth: 0, index: 0 }
        )
}

/// The ground `Surface` row of a nominal subject's behavioral surface
/// (`C::Surface`), so a surface operator applied to it can rebuild its
/// routes. `None` leaves the operator symbolic.
fn ground_behavioral_surface(store: &mut TypeStore, subject: TypeId, context: &ProjectionNormalizationContext<'_>) -> Option<TypeId> {
    let TypeData::TypeMemberProjection(projection) = store.get(subject) else {
        return None;
    };
    if derived_surface_operation(&projection.selector) != Some(IntrinsicTypeOperation::BehavioralSurface) {
        return None;
    }
    let ProjectionSubject::Type(nominal) = &projection.subject else {
        return None;
    };
    let nominal = *nominal;
    if !matches!(store.get(nominal), TypeData::Nominal { .. } | TypeData::Applied { .. }) {
        return None;
    }
    let hierarchy = match &context.mode {
        ProjectionNormalizationMode::Exact { hierarchy, .. } | ProjectionNormalizationMode::Generic { hierarchy, .. } => *hierarchy,
        _ => return None,
    };
    hierarchy.behavioral_surface(store, nominal)
}

/// Whether `ty` is a symbolic `MapResults`/`MapArguments` surface operator
/// whose subject chain ends at a nominal behavioral surface (`C::Surface`).
///
/// Declaration-time normalization cannot see member surfaces, so such a type
/// stays symbolic; a send against it is grounded later against a hierarchy
/// that can project `C::Surface`.
pub(crate) fn is_groundable_mapped_surface(store: &TypeStore, ty: TypeId) -> bool {
    let TypeData::TypeMemberProjection(projection) = store.get(ty) else {
        return false;
    };
    let ProjectionSubject::Type(subject) = &projection.subject else {
        return false;
    };
    match derived_surface_operation(&projection.selector) {
        Some(IntrinsicTypeOperation::ProtocolMapResults | IntrinsicTypeOperation::ProtocolMapArguments) => {
            behavioral_surface_subject(store, *subject).is_some() || is_groundable_mapped_surface(store, *subject)
        }
        _ => false,
    }
}

/// Rebuilds routable arms with `transform` applied to the result or to each
/// argument. Non-routable arms keep their routes; finality is no exception
/// (SURF-MAP-UNIFORM: "There is no finality exception").
fn map_surface_arms(
    store: &mut TypeStore,
    arms: &[crate::types::row::SurfaceRouteArm],
    transform: TypeId,
    results: bool,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Result<Option<MappedSurfaceArms>, ProjectionNormalizationResult> {
    let mut symbolic = false;
    let mut mapped = Vec::with_capacity(arms.len());
    for arm in arms {
        if !arm.routable {
            mapped.push(*arm);
            continue;
        }
        let signature = match store.get(arm.signature).clone() {
            TypeData::Callable(callable) => {
                let mut callable = callable;
                if results {
                    let mapped_ret = map_structural_payload(store, transform, callable.return_type, context)?;
                    symbolic |= mapped_ret.symbolic;
                    callable.return_type = mapped_ret.ty;
                } else {
                    let mut parameters = callable.parameters.to_vec();
                    for parameter in &mut parameters {
                        if parameter.rest != telos_ast::ast::RestMode::None {
                            return Ok(None);
                        }
                        let mapped_param = map_structural_payload(store, transform, parameter.ty, context)?;
                        symbolic |= mapped_param.symbolic;
                        parameter.ty = mapped_param.ty;
                    }
                    callable.parameters = parameters.into_boxed_slice();
                }
                store.callable(callable)
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } if results => {
                let mapped_ret = map_structural_payload(store, transform, return_type, context)?;
                symbolic |= mapped_ret.symbolic;
                store.callable_from_packs(positionals, labeled, mapped_ret.ty).map_err(|error| {
                    ProjectionNormalizationResult::InternalFailure(format!("callable-from-packs rebuilding failed: {error:?}").into_boxed_str())
                })?
            }
            _ => return Ok(None),
        };
        mapped.push(crate::types::row::SurfaceRouteArm { signature, ..*arm });
    }
    Ok(Some(MappedSurfaceArms {
        arms: mapped.into_boxed_slice(),
        symbolic,
    }))
}

/// Applies the canonical positional pack-map operation to a concrete lane.
/// Complete packs reuse this same authority instead of reimplementing mapping.
fn normalize_type_pack_lane(
    store: &mut TypeStore,
    elements: &[crate::types::id::TypeId],
    transform_fn: crate::types::id::TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> ProjectionNormalizationResult {
    let mut symbolic = false;
    let mut transformed = Vec::with_capacity(elements.len());
    for &element in elements {
        let mapped = match map_structural_payload(store, transform_fn, element, context) {
            Ok(mapped) => mapped,
            Err(early) => return early,
        };
        symbolic |= mapped.symbolic;
        transformed.push(mapped.ty);
    }
    match store.type_pack(transformed.into_boxed_slice()) {
        Ok(pack) if symbolic => ProjectionNormalizationResult::Symbolic(pack),
        Ok(pack) => ProjectionNormalizationResult::Normalized(pack),
        Err(error) => ProjectionNormalizationResult::InternalFailure(format!("type pack rebuilding failed: {error:?}").into_boxed_str()),
    }
}

/// Applies the canonical labeled pack-map operation to a concrete lane while
/// preserving each label and its position.
fn normalize_labeled_type_pack_lane(
    store: &mut TypeStore,
    elements: &[super::store::LabeledTypePackElement],
    transform_fn: crate::types::id::TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> ProjectionNormalizationResult {
    let mut symbolic = false;
    let mut transformed = Vec::with_capacity(elements.len());
    for element in elements {
        let mapped = match map_structural_payload(store, transform_fn, element.element, context) {
            Ok(mapped) => mapped,
            Err(early) => return early,
        };
        symbolic |= mapped.symbolic;
        transformed.push(super::store::LabeledTypePackElement {
            label: element.label.clone(),
            element: mapped.ty,
        });
    }
    match store.labeled_type_pack(transformed.into_boxed_slice()) {
        Ok(pack) if symbolic => ProjectionNormalizationResult::Symbolic(pack),
        Ok(pack) => ProjectionNormalizationResult::Normalized(pack),
        Err(error) => ProjectionNormalizationResult::InternalFailure(format!("labeled type pack rebuilding failed: {error:?}").into_boxed_str()),
    }
}

#[cfg(test)]
mod proven_condition_tests {
    use super::*;
    use crate::generic_evidence::{DerivedConformanceEvidence, DerivedConformanceOrigin, GenericConformanceEvidence};
    use crate::identity::{DeclarationId, ImplId, ImplLocalId};
    use crate::impls::{ConformanceEvidence, ExactAssociatedTypeBinding};
    use crate::types::environment::TypeEnvironment;
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::substitution::TypeSubstitution;
    use std::collections::BTreeSet;
    use std::sync::Arc;
    use telos_modules::identity::ModuleId;

    fn exact_witness(
        module: &ModuleId,
        subject: TypeId,
        trait_ref: TraitRef,
        requirement: crate::traits::AssociatedTypeRequirementId,
        value: AssociatedTypeBindingValue,
        implementation: ImplId,
    ) -> Arc<ConformanceEvidence> {
        let mut associated_types = AnalysisMap::new();
        associated_types
            .insert_source(
                requirement.clone(),
                ExactAssociatedTypeBinding {
                    requirement,
                    value,
                    source_impl: implementation.clone(),
                    source: crate::diagnostic::SemanticSourceSpan::new(module.clone(), Default::default()),
                },
            )
            .unwrap();
        Arc::new(ConformanceEvidence {
            source_head: crate::identity::ConformanceHeadId::new(implementation.clone(), 0),
            source_impl: implementation,
            exact_target: subject,
            exact_trait_ref: trait_ref,
            impl_environment: TypeEnvironment::new(),
            requirement_views: Default::default(),
            requirements: Default::default(),
            associated_types,
            trait_header_contract: Box::new([]),
            trait_header_conformance_proofs: Some(Default::default()),
            fingerprint: Default::default(),
        })
    }

    #[test]
    fn successful_normalization_reports_used_exact_and_derived_goals_only() {
        let module = ModuleId::universe_root();
        let declaration = |name: &str| DeclarationId::new(module.clone(), name.into());
        let mut store = TypeStore::new();
        let subject = store.nominal_type(declaration("Subject"));
        let output = store.nominal_type(declaration("Output"));
        let outer_owner = declaration("OuterTrait");
        let inner_owner = declaration("InnerTrait");
        let unused_owner = declaration("UnusedTrait");
        let outer_trait_ref = TraitRef::new(outer_owner.clone(), Vec::<TypeId>::new());
        let inner_trait_ref = TraitRef::new(inner_owner.clone(), Vec::<TypeId>::new());
        let unused_trait_ref = TraitRef::new(unused_owner.clone(), Vec::<TypeId>::new());
        let outer_requirement = crate::traits::AssociatedTypeRequirementId::new(outer_owner, 0);
        let inner_requirement = crate::traits::AssociatedTypeRequirementId::new(inner_owner, 0);
        let unused_requirement = crate::traits::AssociatedTypeRequirementId::new(unused_owner, 0);
        let inner_projection = store.associated_projection(subject, inner_trait_ref.clone(), inner_requirement.clone());
        let projection = store.associated_projection(subject, outer_trait_ref.clone(), outer_requirement.clone());

        let outer_witness = exact_witness(
            &module,
            subject,
            outer_trait_ref.clone(),
            outer_requirement,
            AssociatedTypeBindingValue::Type(inner_projection),
            ImplId::new(module.clone(), ImplLocalId(1)),
        );
        let inner_source = exact_witness(
            &module,
            subject,
            inner_trait_ref.clone(),
            inner_requirement,
            AssociatedTypeBindingValue::Type(output),
            ImplId::new(module.clone(), ImplLocalId(2)),
        );
        let inner_witness = Arc::new(DerivedConformanceEvidence {
            origin: DerivedConformanceOrigin::ConditionalSource { exact_source: inner_source },
            impl_bindings: TypeSubstitution::new(),
            nested: Vec::new().into_boxed_slice(),
        });
        let unrelated_witness = exact_witness(
            &module,
            subject,
            unused_trait_ref.clone(),
            unused_requirement,
            AssociatedTypeBindingValue::Type(output),
            ImplId::new(module.clone(), ImplLocalId(3)),
        );

        let outer_key = GenericConformanceKey::new(TypeTerm::Canonical(subject), outer_trait_ref);
        let inner_key = GenericConformanceKey::new(TypeTerm::Canonical(subject), inner_trait_ref);
        let unrelated_key = GenericConformanceKey::new(TypeTerm::Canonical(subject), unused_trait_ref);
        let proofs = BTreeMap::from([
            (outer_key.clone(), GenericConformanceEvidence::Exact(outer_witness)),
            (inner_key.clone(), GenericConformanceEvidence::Derived(inner_witness)),
            (unrelated_key.clone(), GenericConformanceEvidence::Exact(unrelated_witness)),
        ]);
        let evidence = GenericEvidenceEnvironment::empty();
        let surfaces = TraitSurfaceTable::new();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let cancel = CancellationToken::new();
        let mut budget = QueryBudget::default();
        let mut context = ProjectionNormalizationContext::new(
            ProjectionNormalizationMode::Generic {
                evidence: &evidence,
                conformance_index: None,
                witness_plans: None,
                trait_surfaces: &surfaces,
                derived_rules: None,
                declarations: &declarations,
                hierarchy: &hierarchy,
            },
            &mut budget,
            &cancel,
        );
        assert_eq!(
            normalize_type(&mut store, projection, &mut context),
            ProjectionNormalizationResult::Symbolic(projection)
        );
        let mut used = BTreeSet::new();
        let mut context = context.with_proven_conformances(&proofs).with_used_proof_goals(&mut used);
        assert_eq!(
            normalize_type(&mut store, projection, &mut context),
            ProjectionNormalizationResult::Normalized(output)
        );
        drop(context);

        assert_eq!(used, [outer_key, inner_key].into());
        assert!(!used.contains(&unrelated_key));
    }
}
