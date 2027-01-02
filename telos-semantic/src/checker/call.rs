//! Message send and callable argument verification (Spec 04.5 / E5).

use super::context::{CallCapture, CheckingContext};
use super::expected::{ExpectationOrigin, ExpectedType};
use super::inference::{ConstraintOrigin, InferenceLabeledTypePackElement, InferenceRelation, InferenceSession, InferenceSupport, InferenceTerm};
use super::row_inference::{CombinedInferenceFailure, GenericApplicationSession, term_has_row_variables};
use crate::checker::analysis::AnalysisStatus;
use crate::checker::causal::CausalInvalidity;
use crate::checker::incident::{InternalSemanticIncidentDetails, InternalSemanticIncidentKind};
use crate::checker::typed_expr::TypedExpression;
use crate::data_semantics::{DataConstructorParameterContribution, DataConstructorTemplate, DataShape};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::dispatch::{
    CallableParameter, CallableParameterContract, CallableSemanticKind, CallableSignature, DispatchSignatureSpecialization, RestValueContractKnowledge,
};
use crate::identity::{CallableId, CallableLocalId, DispatchEntryId, DispatchSide, ExplanationId};
use crate::types::evidence::DynamicReason;
use crate::types::evidence::{EvidenceOrigin, EvidenceStatus, TypeKnowledge, UnknownReason, join_type_knowledge};
use crate::types::id::{KindId, RecordRowId, ScopedTypeId, StaticDomainId, TypeId, TypeLambdaId, TypeParameterId};
use crate::types::instantiation::TypeMaterializationError;
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeParameterOwner, TypeTerm};
use crate::types::rigid::LocalType;
use crate::types::row::{RecordRowFormationError, RecordRowTail, SurfaceRouteArm};
use crate::types::store::{StaticArgument, StaticDomainData, TypeData, TypeStore};
use telos_ast::ast::{ExpansionMode, Expr, PackItem, PackLabel, RestMode};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorSlot};

fn retain_terminal_inference_prefix_failure(
    ctx: &mut CheckingContext<'_>,
    context: crate::checker::inference::InferenceContextId,
    first_failure: &mut Option<crate::checker::inference::InferenceOutcome>,
) {
    if first_failure.is_some() {
        return;
    }
    let Some(session) = ctx.inference_session(context) else {
        return;
    };
    let Err(outcome) = ctx.propagate_inference(&mut session.borrow_mut()) else {
        return;
    };

    // Prefix propagation is provisional: later arguments can add the row or
    // type information that clears a Blocked state. Only monotonic terminal
    // outcomes may short-circuit the final solve. Conflicts cannot be repaired
    // by adding constraints; cancellation, budget exhaustion and internal
    // failures are terminal for the current query as well.
    if matches!(
        outcome.as_ref(),
        crate::checker::inference::InferenceOutcome::Conflicting(_)
            | crate::checker::inference::InferenceOutcome::Cancelled
            | crate::checker::inference::InferenceOutcome::BudgetExceeded(_)
            | crate::checker::inference::InferenceOutcome::InternalFailure(_)
    ) {
        *first_failure = Some(*outcome);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CallTargetAuthority {
    ExactDispatch,
    AbstractContract,
    CallableValue(EvidenceStatus),
    StructuralBuiltin,
}

#[derive(Clone, Debug)]
pub(crate) struct CallableApplicationTarget {
    pub signature: CallableSignature,
    pub callable: Option<CallableId>,
    pub target: Option<crate::identity::InvocationTargetId>,
    pub authority: CallTargetAuthority,
    pub specialization: Option<DispatchSignatureSpecialization>,
    pub fixed_generics: Vec<(TypeParameterId, StaticArgument)>,
    /// Declaration-owned generic domain needed by constructor/variant
    /// application. It is intentionally kept separate from the callable's
    /// canonical local signature.
    pub declaration_generics: Option<GenericSignature>,
    /// Shape-aware application contract for a product data constructor.
    /// Fixed formals remain in `signature.parameters`; expansion operands are
    /// consumed by the shared inference coordinator through this adapter.
    pub data_constructor_shape: Option<DataConstructorShapeAdapter>,
    pub access_denied: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct DataConstructorShapeAdapter {
    shape: DataShape,
    template: DataConstructorTemplate,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum DataConstructorArgumentRole {
    Fixed {
        parameter_index: usize,
    },
    PositionalPack {
        parameter: TypeParameterId,
    },
    LabeledPack {
        parameter: TypeParameterId,
        label: Box<str>,
    },
    RecordField {
        parameter: TypeParameterId,
        label: Box<str>,
    },
    Expansion {
        parameter: TypeParameterId,
        mode: telos_ast::ast::ExpansionMode,
    },
}

#[derive(Default)]
struct DataConstructorExpansionTerms {
    parameter: Option<TypeParameterId>,
    complete: bool,
    positional: Vec<InferenceTerm>,
    labeled: Vec<crate::checker::inference::InferenceLabeledTypePackElement>,
    fields: Vec<crate::checker::row_inference::InferenceRecordField>,
    premises: Vec<DataConstructorExpansionPremise>,
}

struct DataConstructorExpansionPremise {
    parameter: TypeParameterId,
    argument: SourceRange,
    knowledge: TypeKnowledge,
    explanation: Option<ExplanationId>,
    record_field: bool,
    proof_term: Option<InferenceTerm>,
}

impl DataConstructorShapeAdapter {
    pub(crate) fn new(shape: DataShape, template: DataConstructorTemplate) -> Self {
        Self { shape, template }
    }

    fn expansion(&self) -> Option<&crate::data_semantics::DataProductExpansionSemantic> {
        let mut expansions = self.template.parameters.iter().filter_map(|contribution| match contribution {
            DataConstructorParameterContribution::Expansion(expansion) => Some(expansion),
            DataConstructorParameterContribution::Parameter(_) => None,
        });
        let expansion = expansions.next()?;
        expansions.next().is_none().then_some(expansion)
    }

    fn fixed_record_field_names(&self) -> Vec<crate::field_key::FieldKey> {
        self.template
            .parameters
            .iter()
            .filter_map(|contribution| match contribution {
                DataConstructorParameterContribution::Parameter(parameter) if self.shape == DataShape::Record => Some(crate::field_key::FieldKey::symbol(
                    parameter.external_label.as_ref().unwrap_or(&parameter.local_name).clone(),
                )),
                _ => None,
            })
            .collect()
    }

    fn bind_arguments(
        &self,
        arguments: &[ApplicationArgument<'_>],
        fixed_parameter_count: usize,
        store: &TypeStore,
    ) -> Result<Vec<Option<DataConstructorArgumentRole>>, Vec<ArgumentShapeFailure>> {
        let expansions = self
            .template
            .parameters
            .iter()
            .filter_map(|contribution| match contribution {
                DataConstructorParameterContribution::Expansion(expansion) => Some(expansion),
                DataConstructorParameterContribution::Parameter(_) => None,
            })
            .collect::<Vec<_>>();
        if expansions.len() != 1 {
            return Err(vec![ArgumentShapeFailure::DynamicShape]);
        }
        let expansion = expansions[0];
        let Some(expansion_parameter) = data_expansion_parameter(expansion, self.shape, store) else {
            return Err(vec![ArgumentShapeFailure::DynamicShape]);
        };

        let fixed = self
            .template
            .parameters
            .iter()
            .filter_map(|contribution| match contribution {
                DataConstructorParameterContribution::Parameter(parameter) => Some(parameter),
                DataConstructorParameterContribution::Expansion(_) => None,
            })
            .collect::<Vec<_>>();
        if fixed.len() != fixed_parameter_count {
            return Err(vec![ArgumentShapeFailure::DynamicShape]);
        }

        let mut roles = vec![None; arguments.len()];
        let mut fixed_by_label = std::collections::HashMap::<String, usize>::new();
        for (parameter_index, parameter) in fixed.iter().enumerate() {
            let label = parameter
                .external_label
                .as_deref()
                .or_else(|| (self.shape == DataShape::Record).then_some(parameter.local_name.as_ref()));
            if let Some(label) = label {
                fixed_by_label.insert(label.to_string(), parameter_index);
            }
        }
        let mut bound_fixed = vec![false; fixed.len()];
        let mut failures = Vec::new();

        let mut positional_arguments = Vec::new();
        for (argument_index, argument) in arguments.iter().copied().enumerate() {
            match argument {
                ApplicationArgument::Positional { .. } | ApplicationArgument::PreAnalyzed { label: None, .. } => {
                    if self.shape == DataShape::Record {
                        failures.push(ArgumentShapeFailure::UnexpectedPositional { argument_index });
                    } else {
                        positional_arguments.push(argument_index);
                    }
                }
                ApplicationArgument::Labeled { label, .. } | ApplicationArgument::PreAnalyzed { label: Some(label), .. } => {
                    if let Some(&parameter_index) = fixed_by_label.get(label) {
                        if std::mem::replace(&mut bound_fixed[parameter_index], true) {
                            failures.push(ArgumentShapeFailure::DuplicateParameterBinding { parameter_index });
                        } else {
                            roles[argument_index] = Some(DataConstructorArgumentRole::Fixed { parameter_index });
                        }
                    } else {
                        let role = if self.shape == DataShape::Record {
                            Some(DataConstructorArgumentRole::RecordField {
                                parameter: expansion_parameter,
                                label: label.into(),
                            })
                        } else if matches!(expansion.mode, telos_ast::ast::ExpansionMode::Labeled | telos_ast::ast::ExpansionMode::Complete) {
                            Some(DataConstructorArgumentRole::LabeledPack {
                                parameter: expansion_parameter,
                                label: label.into(),
                            })
                        } else {
                            None
                        };
                        if let Some(role) = role {
                            roles[argument_index] = Some(role);
                        } else {
                            failures.push(ArgumentShapeFailure::UnknownLabel {
                                argument_index,
                                label: label.to_string(),
                            });
                        }
                    }
                }
                ApplicationArgument::DynamicLabel { .. } => {
                    failures.push(ArgumentShapeFailure::DynamicShape);
                }
                ApplicationArgument::Expansion { mode, .. } => {
                    let has_fixed_positional = self
                        .template
                        .parameters
                        .iter()
                        .any(|c| matches!(c, DataConstructorParameterContribution::Parameter(p) if p.external_label.is_none()));
                    let mode_compatible = match (self.shape, expansion.mode, mode) {
                        (DataShape::Record, _, telos_ast::ast::ExpansionMode::Positional) => false,
                        (DataShape::Record, _, _) => true,
                        (DataShape::Tuple, telos_ast::ast::ExpansionMode::Complete, _) => true,
                        (DataShape::Tuple, telos_ast::ast::ExpansionMode::Positional, telos_ast::ast::ExpansionMode::Positional) => true,
                        (DataShape::Tuple, telos_ast::ast::ExpansionMode::Labeled, telos_ast::ast::ExpansionMode::Labeled) => true,
                        _ => false,
                    };
                    if mode_compatible && !has_fixed_positional {
                        roles[argument_index] = Some(DataConstructorArgumentRole::Expansion {
                            parameter: expansion_parameter,
                            mode,
                        });
                    } else if self.shape == DataShape::Record && mode == telos_ast::ast::ExpansionMode::Positional {
                        failures.push(ArgumentShapeFailure::UnexpectedPositional { argument_index });
                    } else {
                        failures.push(ArgumentShapeFailure::DynamicShape);
                    }
                }
            }
        }

        if self.shape == DataShape::Tuple {
            let expansion_contribution = self
                .template
                .parameters
                .iter()
                .position(|contribution| matches!(contribution, DataConstructorParameterContribution::Expansion(_)))
                .unwrap_or(0);
            let positional_prefix = self
                .template
                .parameters
                .iter()
                .take(expansion_contribution)
                .filter_map(|contribution| match contribution {
                    DataConstructorParameterContribution::Parameter(parameter) if parameter.external_label.is_none() => {
                        fixed.iter().position(|candidate| candidate.component == parameter.component)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            let positional_suffix = self
                .template
                .parameters
                .iter()
                .skip(expansion_contribution + 1)
                .filter_map(|contribution| match contribution {
                    DataConstructorParameterContribution::Parameter(parameter) if parameter.external_label.is_none() => {
                        fixed.iter().position(|candidate| candidate.component == parameter.component)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            let accepts_positionals = matches!(
                expansion.mode,
                telos_ast::ast::ExpansionMode::Positional | telos_ast::ast::ExpansionMode::Complete
            );
            let unbound = |indices: &[usize], bound: &[bool]| indices.iter().copied().filter(|index| !bound[*index]).collect::<Vec<_>>();
            let prefix = unbound(&positional_prefix, &bound_fixed);
            let suffix = unbound(&positional_suffix, &bound_fixed);

            if accepts_positionals {
                if positional_arguments.len() >= prefix.len() + suffix.len() {
                    for (&argument_index, &parameter_index) in positional_arguments.iter().zip(prefix.iter()) {
                        bound_fixed[parameter_index] = true;
                        roles[argument_index] = Some(DataConstructorArgumentRole::Fixed { parameter_index });
                    }
                    let suffix_start = positional_arguments.len() - suffix.len();
                    for (&argument_index, &parameter_index) in positional_arguments[suffix_start..].iter().zip(suffix.iter()) {
                        bound_fixed[parameter_index] = true;
                        roles[argument_index] = Some(DataConstructorArgumentRole::Fixed { parameter_index });
                    }
                    for &argument_index in &positional_arguments[prefix.len()..suffix_start] {
                        roles[argument_index] = Some(DataConstructorArgumentRole::PositionalPack {
                            parameter: expansion_parameter,
                        });
                    }
                } else {
                    let fixed_order = prefix.into_iter().chain(suffix).collect::<Vec<_>>();
                    for (&argument_index, &parameter_index) in positional_arguments.iter().zip(fixed_order.iter()) {
                        bound_fixed[parameter_index] = true;
                        roles[argument_index] = Some(DataConstructorArgumentRole::Fixed { parameter_index });
                    }
                }
            } else {
                let fixed_order = positional_prefix
                    .into_iter()
                    .chain(positional_suffix)
                    .filter(|index| !bound_fixed[*index])
                    .collect::<Vec<_>>();
                let mut available = fixed_order.into_iter();
                for &argument_index in &positional_arguments {
                    if let Some(parameter_index) = available.next() {
                        bound_fixed[parameter_index] = true;
                        roles[argument_index] = Some(DataConstructorArgumentRole::Fixed { parameter_index });
                    } else {
                        failures.push(ArgumentShapeFailure::UnexpectedPositional { argument_index });
                    }
                }
            }
        }

        for (parameter_index, bound) in bound_fixed.into_iter().enumerate() {
            if !bound {
                failures.push(ArgumentShapeFailure::MissingRequiredParameter { parameter_index });
            }
        }

        // Duplicate labels in expanded lanes are invalid pack/row shapes.
        let mut expanded_labels = std::collections::HashSet::<(TypeParameterId, Box<str>)>::new();
        for (argument_index, role) in roles.iter().enumerate() {
            let Some(DataConstructorArgumentRole::LabeledPack { parameter, label } | DataConstructorArgumentRole::RecordField { parameter, label }) = role
            else {
                continue;
            };
            if !expanded_labels.insert((*parameter, label.clone())) {
                failures.push(ArgumentShapeFailure::DuplicateLabel {
                    argument_index,
                    label: label.to_string(),
                });
            }
        }

        if failures.is_empty() { Ok(roles) } else { Err(failures) }
    }

    pub(crate) fn argument_to_components(
        &self,
        arguments: &[ApplicationArgument<'_>],
        store: &TypeStore,
        shape: &crate::data_semantics::DataProductShapeMaterialization,
    ) -> Option<Box<[u32]>> {
        if shape.state != crate::data_semantics::DataProductShapeState::Concrete {
            return None;
        }
        let fixed = self
            .template
            .parameters
            .iter()
            .filter_map(|contribution| match contribution {
                DataConstructorParameterContribution::Parameter(parameter) => Some(parameter),
                DataConstructorParameterContribution::Expansion(_) => None,
            })
            .collect::<Vec<_>>();
        // Mapping is defined against the declaration template's fixed
        // parameters, not against a fully-specialized callable signature that
        // may materialize expansion-generated fields as ordinary call slots.
        let roles = self.bind_arguments(arguments, fixed.len(), store).ok()?;
        let expansion = self.expansion()?;
        let mut positional_components = shape.components.iter().enumerate().filter_map(|(index, component)| {
            (component.component.is_none() && component.label.is_none() && component.expansion_source == expansion.source).then_some(index as u32)
        });
        let mut mapping = Vec::with_capacity(arguments.len());
        let mut seen = std::collections::HashSet::new();
        for role in roles {
            let role = role?;
            let component_index = match role {
                DataConstructorArgumentRole::Fixed { parameter_index } => {
                    let component = &fixed.get(parameter_index)?.component;
                    shape.components.iter().position(|candidate| candidate.component.as_ref() == Some(component))? as u32
                }
                DataConstructorArgumentRole::PositionalPack { .. } => positional_components.next()?,
                DataConstructorArgumentRole::LabeledPack { label, .. } | DataConstructorArgumentRole::RecordField { label, .. } => {
                    shape.components.iter().position(|candidate| {
                        candidate.component.is_none() && candidate.label.as_deref() == Some(label.as_ref()) && candidate.expansion_source == expansion.source
                    })? as u32
                }
                DataConstructorArgumentRole::Expansion { .. } => return None,
            };
            if !seen.insert(component_index) {
                return None;
            }
            mapping.push(component_index);
        }
        Some(mapping.into_boxed_slice())
    }
}

fn data_expansion_parameter(expansion: &crate::data_semantics::DataProductExpansionSemantic, shape: DataShape, store: &TypeStore) -> Option<TypeParameterId> {
    let operand = expansion.operand.canonical_type()?;
    match (shape, store.get(operand)) {
        (DataShape::Tuple, TypeData::Parameter(parameter)) => Some(*parameter),
        (DataShape::Record, TypeData::Record(row)) => match store.record_row(*row).tail {
            crate::types::row::RecordRowTail::Parameter(parameter) => Some(parameter),
            _ => None,
        },
        _ => None,
    }
}

fn extract_pack_expansion_elements(store: &TypeStore, ty: TypeId) -> Option<(Vec<TypeId>, Vec<(Box<str>, TypeId)>)> {
    match store.get(ty) {
        TypeData::Pack(pack) if pack.is_closed() => {
            let mut positionals = Vec::new();
            let mut labeled = Vec::new();
            for element in pack.elements.iter() {
                if let Some(label) = &element.label {
                    labeled.push((label.clone(), element.ty));
                } else {
                    positionals.push(element.ty);
                }
            }
            Some((positionals, labeled))
        }
        TypeData::Tuple(tuple) if tuple.is_closed() => {
            let mut positionals = Vec::new();
            let mut labeled = Vec::new();
            for element in tuple.elements.iter() {
                if let Some(label) = &element.label {
                    labeled.push((label.clone(), element.ty));
                } else {
                    positionals.push(element.ty);
                }
            }
            Some((positionals, labeled))
        }
        TypeData::Record(row_id) => {
            let row = store.record_row(*row_id);
            if !matches!(row.tail, RecordRowTail::Closed) {
                return None;
            }
            let mut labeled = Vec::new();
            for field in row.fields.iter() {
                if let crate::field_key::FieldKey::Symbol(name) = &field.key {
                    labeled.push((name.as_ref().into(), field.ty));
                }
            }
            Some((Vec::new(), labeled))
        }
        TypeData::TypePack(elements) => Some((elements.to_vec(), Vec::new())),
        TypeData::LabeledTypePack(elements) => {
            let labeled = elements.iter().map(|e| (e.label.clone(), e.element)).collect();
            Some((Vec::new(), labeled))
        }
        TypeData::CompleteTypePack { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled }
        | TypeData::TupleFromPacks { positionals, labeled } => {
            let (pos, _) = extract_pack_expansion_elements(store, *positionals)?;
            let (_, lab) = extract_pack_expansion_elements(store, *labeled)?;
            Some((pos, lab))
        }
        TypeData::Unit => Some((Vec::new(), Vec::new())),
        _ => None,
    }
}

/// Dispatch result for one canonical member of a union receiver.
#[derive(Clone, Debug)]
pub(crate) enum UnionCallArm {
    Found {
        receiver: TypeId,
        target: Box<CallableApplicationTarget>,
    },
    Missing {
        receiver: TypeId,
        visited_owners: Box<[crate::identity::DeclarationId]>,
    },
    Ambiguous {
        receiver: TypeId,
    },
    Dynamic {
        receiver: TypeId,
        reason: DynamicReason,
    },
    TraitTerminal {
        receiver: TypeId,
        terminal: crate::trait_dispatch::TraitDispatchTerminal,
    },
}

impl CallableApplicationTarget {
    pub(crate) fn exact(callable: CallableId, signature: CallableSignature) -> Self {
        Self {
            signature,
            callable: Some(callable.clone()),
            target: Some(crate::identity::InvocationTargetId::Behavioral(callable)),
            authority: CallTargetAuthority::ExactDispatch,
            specialization: None,
            fixed_generics: Vec::new(),
            declaration_generics: None,
            data_constructor_shape: None,
            access_denied: false,
        }
    }

    pub(crate) fn variant_constructor(variant: crate::identity::VariantId, signature: CallableSignature) -> Self {
        Self {
            signature,
            callable: None,
            target: Some(crate::identity::InvocationTargetId::variant_constructor(variant)),
            authority: CallTargetAuthority::ExactDispatch,
            specialization: None,
            fixed_generics: Vec::new(),
            declaration_generics: None,
            data_constructor_shape: None,
            access_denied: false,
        }
    }

    pub(crate) fn data_constructor(data_constructor: crate::identity::DataConstructorId, signature: CallableSignature) -> Self {
        Self {
            signature,
            callable: None,
            target: Some(crate::identity::InvocationTargetId::DataConstructor(data_constructor)),
            authority: CallTargetAuthority::ExactDispatch,
            specialization: None,
            fixed_generics: Vec::new(),
            declaration_generics: None,
            data_constructor_shape: None,
            access_denied: false,
        }
    }

    pub(crate) fn with_fixed_generics(mut self, fixed_generics: Vec<(TypeParameterId, TypeId)>) -> Self {
        self.fixed_generics = fixed_generics.into_iter().map(|(id, ty)| (id, StaticArgument::Term(ty))).collect();
        self
    }

    pub(crate) fn with_declaration_generics(mut self, declaration_generics: GenericSignature) -> Self {
        self.declaration_generics = Some(declaration_generics);
        self
    }

    pub(crate) fn with_data_constructor_shape(mut self, adapter: DataConstructorShapeAdapter) -> Self {
        self.data_constructor_shape = Some(adapter);
        self
    }

    pub(crate) fn from_dispatch(resolved: Box<crate::dispatch::ResolvedDispatch>) -> Self {
        let mut target = if resolved.abstract_contract {
            Self::abstract_contract(resolved.callable, resolved.signature)
        } else {
            Self::exact(resolved.callable, resolved.signature)
        };
        target.specialization = resolved.specialization;
        target.access_denied = resolved.access_denied;
        target
    }

    pub(crate) fn callable_value(signature: CallableSignature, status: EvidenceStatus) -> Self {
        Self {
            signature,
            callable: None,
            target: None,
            authority: CallTargetAuthority::CallableValue(status),
            specialization: None,
            fixed_generics: Vec::new(),
            declaration_generics: None,
            data_constructor_shape: None,
            access_denied: false,
        }
    }

    pub(crate) fn abstract_contract(callable: CallableId, signature: CallableSignature) -> Self {
        Self {
            signature,
            callable: Some(callable),
            target: None,
            authority: CallTargetAuthority::AbstractContract,
            specialization: None,
            fixed_generics: Vec::new(),
            declaration_generics: None,
            data_constructor_shape: None,
            access_denied: false,
        }
    }

    pub(crate) fn structural(signature: CallableSignature) -> Self {
        Self {
            signature,
            callable: None,
            target: None,
            authority: CallTargetAuthority::StructuralBuiltin,
            specialization: None,
            fixed_generics: Vec::new(),
            declaration_generics: None,
            data_constructor_shape: None,
            access_denied: false,
        }
    }
}

/// Builds the canonical application target for a structural callable value.
///
/// Both direct invocation and explicit `.call()` invocation use this target so
/// argument binding, generic proof, status propagation, and return publication
/// remain identical.
fn structural_formal_parameter(store: &TypeStore, parameter: &crate::types::store::CallableParameterType) -> Option<CallableParameter> {
    structural_formal_parameter_with_knowledge(store, parameter, TypeKnowledge::assumed(parameter.ty, EvidenceOrigin::CallableSignature))
}

pub(super) fn structural_formal_parameter_with_knowledge(
    store: &TypeStore,
    parameter: &crate::types::store::CallableParameterType,
    knowledge: TypeKnowledge,
) -> Option<CallableParameter> {
    use telos_type_meta::declaration::RestValueKindRef as R;
    if knowledge.ty() != Some(parameter.ty) {
        return None;
    }
    let formal = CallableParameter::new("argument", knowledge.clone());
    if parameter.rest == RestMode::None {
        return parameter.rest_value.is_none().then_some(formal);
    }
    let contract = match parameter.rest_value? {
        R::Unconstrained if parameter.ty == store.any() => RestValueContractKnowledge::Unconstrained,
        R::Unconstrained => return None,
        R::Element => RestValueContractKnowledge::Element(knowledge),
        R::Lane if store.is_structural_rest_lane_operand(parameter.ty) => RestValueContractKnowledge::Lane(parameter.ty),
        R::Lane => return None,
    };
    Some(formal.with_contract(CallableParameterContract::Rest {
        mode: parameter.rest,
        contract,
    }))
}

fn callable_type_signature_for_selector(store: &TypeStore, callable_ty: TypeId, selector: &Selector) -> Option<CallableSignature> {
    let TypeData::Callable(callable) = store.get(callable_ty) else {
        return None;
    };

    let mut parameters = Vec::with_capacity(callable.parameters.len());
    for parameter in callable.parameters.iter() {
        let mut formal = structural_formal_parameter(store, parameter)?;
        if let Some(label) = &parameter.label {
            formal = formal.with_label(label.to_string());
        }
        parameters.push(formal);
    }

    Some(CallableSignature::new(
        selector.clone(),
        parameters,
        TypeKnowledge::assumed(callable.return_type, EvidenceOrigin::CallableSignature),
    ))
}

/// Reifies a structural multi-arm surface entry into the same certified route
/// product used by ordinary dispatch. The synthetic source-callable identities
/// are semantic scaffolding only: CallableValue authority prevents them from
/// becoming execution provenance or dependencies.
pub(crate) fn structural_route_target(
    ctx: &mut CheckingContext<'_>,
    selector: &Selector,
    arms: &[SurfaceRouteArm],
    authority: EvidenceStatus,
) -> Option<CallableApplicationTarget> {
    if arms.len() < 2 || arms.iter().any(|arm| !arm.routable) {
        return None;
    }

    let owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Family);
    let entry = DispatchEntryId::new(owner, selector.clone(), DispatchSide::Instance);
    let mut candidates = Vec::with_capacity(arms.len());
    for (index, arm) in arms.iter().enumerate() {
        let local = u32::try_from(index).ok().map(CallableLocalId)?;
        let signature = callable_type_signature_for_selector(ctx.store, arm.signature, selector)?;
        candidates.push(crate::routes::RouteCandidate {
            callable: entry.source_callable(local),
            signature,
            is_final: arm.is_final,
            is_intrinsic: false,
            declared_result: true,
            range: None,
        });
    }

    let route = {
        let mut env = crate::routes::RouteRelationEnv {
            store: ctx.store,
            hierarchy: &ctx.hierarchy,
        };
        crate::routes::form_declared_route_set(&mut env, entry, &candidates).ok()?
    };
    let route = std::sync::Arc::new(route);
    let signature = crate::routes::route_entry_signature(ctx.store, &route);
    Some(CallableApplicationTarget::callable_value(signature, authority))
}

pub(crate) fn callable_value_target(store: &TypeStore, callable_ty: TypeId, authority: EvidenceStatus) -> Option<CallableApplicationTarget> {
    let TypeData::Callable(callable) = store.get(callable_ty) else {
        return None;
    };

    let mut parameters = Vec::with_capacity(callable.parameters.len());
    let mut slots = Vec::with_capacity(callable.parameters.len());
    for parameter in callable.parameters.iter() {
        let mut formal = structural_formal_parameter(store, parameter)?;
        if let Some(label) = &parameter.label {
            formal = formal.with_label(label.to_string());
            if parameter.rest == RestMode::None {
                slots.push(SelectorSlot::Label(label.to_string()));
            }
        } else if parameter.rest == RestMode::None {
            slots.push(SelectorSlot::Positional);
        }
        parameters.push(formal);
    }

    let signature = CallableSignature::new(
        Selector::method("call", slots).ok()?,
        parameters,
        TypeKnowledge::assumed(callable.return_type, EvidenceOrigin::CallableSignature),
    );
    Some(CallableApplicationTarget::callable_value(signature, authority))
}

#[derive(Clone, Debug)]
pub(crate) struct CallPremise {
    pub expression: Option<crate::identity::ExpressionId>,
    pub knowledge: TypeKnowledge,
    pub status: AnalysisStatus,
    pub causal_invalidity: CausalInvalidity,
    pub explanation: Option<ExplanationId>,
}

impl CallPremise {
    pub(crate) fn from_typed(ctx: &CheckingContext<'_>, expression: &crate::checker::typed_expr::TypedExpression) -> Self {
        Self {
            expression: expression.expression_id,
            knowledge: expression.knowledge.clone(),
            status: expression.status.clone(),
            causal_invalidity: expression.causal_invalidity,
            explanation: expression.expression_id.and_then(|id| ctx.explanation_for_expression(id)),
        }
    }

    pub(crate) fn established(knowledge: TypeKnowledge) -> Self {
        Self {
            expression: None,
            knowledge,
            status: AnalysisStatus::Ready,
            causal_invalidity: CausalInvalidity::Clean,
            explanation: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ApplicationArgument<'a> {
    Positional {
        expression: &'a Expr,
        range: SourceRange,
    },
    Labeled {
        label: &'a str,
        expression: &'a Expr,
        range: SourceRange,
    },
    DynamicLabel {
        expression: &'a Expr,
        range: SourceRange,
    },
    Expansion {
        expression: &'a Expr,
        mode: ExpansionMode,
        range: SourceRange,
    },
    /// Source operand analyzed before target selection because bilateral
    /// dispatch needs both operand facts. Canonical application records the
    /// existing child product in its call frame instead of traversing it again.
    PreAnalyzed {
        label: Option<&'a str>,
        typed: &'a TypedExpression,
        /// Original syntax only for observing an already checked operand.
        /// The ordinary expression() accessor still returns None.
        source_expression: Option<&'a Expr>,
        range: SourceRange,
    },
}

impl<'a> ApplicationArgument<'a> {
    pub(crate) fn label(&self) -> Option<&'a str> {
        match self {
            Self::Labeled { label, .. } => Some(label),
            Self::PreAnalyzed { label, .. } => *label,
            _ => None,
        }
    }

    pub(crate) fn expression(self) -> Option<&'a Expr> {
        match self {
            Self::Positional { expression, .. }
            | Self::Labeled { expression, .. }
            | Self::DynamicLabel { expression, .. }
            | Self::Expansion { expression, .. } => Some(expression),
            Self::PreAnalyzed { .. } => None,
        }
    }

    pub(crate) fn checked_source_expression(self) -> Option<&'a Expr> {
        match self {
            Self::PreAnalyzed { source_expression, .. } => source_expression,
            _ => self.expression(),
        }
    }

    pub(crate) fn range(self) -> SourceRange {
        match self {
            Self::Positional { range, .. }
            | Self::Labeled { range, .. }
            | Self::DynamicLabel { range, .. }
            | Self::Expansion { range, .. }
            | Self::PreAnalyzed { range, .. } => range,
        }
    }
}

fn analyze_application_argument(ctx: &mut CheckingContext<'_>, argument: ApplicationArgument<'_>, expected: &ExpectedType) -> TypedExpression {
    analyze_application_argument_owned(ctx, argument, expected, None, false)
}

fn analyze_application_argument_owned(
    ctx: &mut CheckingContext<'_>,
    argument: ApplicationArgument<'_>,
    expected: &ExpectedType,
    owner: Option<super::sequence_publication::PublicationOwner>,
    row_constraint_owned_by_application: bool,
) -> TypedExpression {
    let mut dependencies = if owner.is_some() { ctx.sequence_dependencies() } else { Default::default() };
    dependencies.extend(owner);
    let mut typed = match argument {
        ApplicationArgument::PreAnalyzed { typed, .. } => {
            ctx.record_call_dependency(typed.causal_invalidity, typed.expression_id.and_then(|id| ctx.explanation_for_expression(id)));
            (*typed).clone()
        }
        _ => super::expression::analyze_expression_with_publication_for_argument(
            ctx,
            argument.expression().expect("ordinary application argument has an expression"),
            expected,
            dependencies,
            row_constraint_owned_by_application,
        ),
    };
    ctx.record_sequence_dependencies(&typed.publication_dependencies);
    // Solver-local expectations are still inside the generic application
    // boundary. Preserve their local rigid evidence for inference and defer
    // escape checking until the resulting call crosses a concrete boundary.
    let concrete_expectation = !matches!(expected, ExpectedType::Inference { .. });
    if concrete_expectation {
        if let (Some(ty), Some(local_type)) = (typed.knowledge.ty(), typed.local_type.clone()) {
            ctx.record_call_local_type(ty, local_type);
            if !ctx.check_local_type_escape(typed.local_type.as_ref(), expected.ty(), &[], argument.range()) {
                typed.knowledge = TypeKnowledge::Unknown(UnknownReason::ExistentialEscape);
                typed.local_type = None;
            }
        }
    } else if let (Some(ty), Some(local_type)) = (typed.knowledge.ty(), typed.local_type.clone()) {
        ctx.record_call_local_type(ty, local_type);
    }
    if let ApplicationArgument::Expansion { mode, range, .. } = argument
        && matches!(mode, ExpansionMode::Labeled | ExpansionMode::Complete)
        && let Some(key) = crate::checker::composition::known_non_symbol_record_key(ctx.store, &typed.knowledge)
    {
        let diagnostic = SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::RecordSpreadNonSymbolCallKey,
            format!("Record key `{key}` cannot enter a Symbol-only ordered labeled lane"),
            range,
        );
        ctx.emit_diagnostic(diagnostic);
    }
    if let ApplicationArgument::Expansion {
        mode: ExpansionMode::Positional,
        range,
        ..
    } = argument
    {
        if let TypeKnowledge::Known(evidence) = &typed.knowledge
            && !matches!(ctx.store.get(evidence.ty()), TypeData::Unit | TypeData::Tuple(_) | TypeData::Pack(_))
        {
            let (resolution, _) = crate::checker::iteration::resolve_positional_expansion(ctx, typed.expression_id, evidence.ty(), range);
            if let Some(resolution) = resolution {
                ctx.positional_expansions
                    .insert_source(resolution.source_expression, resolution)
                    .expect("checking context positional expansions are source mutable");
            } else {
                crate::checker::iteration::record_known_invalid_positional_expansion(ctx, typed.expression_id, evidence.ty(), range);
            }
        }
    }
    typed
}

pub(crate) fn application_arguments(args: &[PackItem]) -> Vec<ApplicationArgument<'_>> {
    args.iter()
        .map(|item| match item {
            PackItem::Positional { expr, range } => ApplicationArgument::Positional {
                expression: expr,
                range: *range,
            },
            PackItem::Labeled {
                label: PackLabel::Static { text, .. },
                value,
                range,
            } => ApplicationArgument::Labeled {
                label: text.as_str(),
                expression: value,
                range: *range,
            },
            PackItem::Labeled { value, range, .. } => ApplicationArgument::DynamicLabel {
                expression: value,
                range: *range,
            },
            PackItem::Expand { expr, mode, range } => ApplicationArgument::Expansion {
                expression: expr,
                mode: *mode,
                range: *range,
            },
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum StaticCallShape {
    Exact(Vec<SelectorSlot>),
    Dynamic(DynamicReason),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ArgumentBinding {
    pub argument_index: usize,
    pub parameter_index: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ArgumentBindingPlan {
    pub bindings: Vec<ArgumentBinding>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ArgumentShapeFailure {
    MissingRequiredParameter { parameter_index: usize },
    UnexpectedPositional { argument_index: usize },
    UnknownLabel { argument_index: usize, label: String },
    DuplicateParameterBinding { parameter_index: usize },
    DuplicateLabel { argument_index: usize, label: String },
    DynamicShape,
}

pub(crate) fn static_call_shape(arguments: &[ApplicationArgument<'_>]) -> StaticCallShape {
    let mut slots = Vec::with_capacity(arguments.len());
    for argument in arguments {
        match argument {
            ApplicationArgument::Positional { .. } => slots.push(SelectorSlot::Positional),
            ApplicationArgument::Labeled { label, .. } => slots.push(SelectorSlot::Label((*label).to_string())),
            ApplicationArgument::PreAnalyzed { label: Some(label), .. } => slots.push(SelectorSlot::Label((*label).to_string())),
            ApplicationArgument::PreAnalyzed { label: None, .. } => slots.push(SelectorSlot::Positional),
            ApplicationArgument::DynamicLabel { .. } | ApplicationArgument::Expansion { .. } => {
                return StaticCallShape::Dynamic(DynamicReason::DynamicRestPack);
            }
        }
    }
    StaticCallShape::Exact(slots)
}

pub(crate) fn rest_expansion_candidate_slots(arguments: &[ApplicationArgument<'_>]) -> Option<Vec<SelectorSlot>> {
    if !arguments.iter().any(|arg| matches!(arg, ApplicationArgument::Expansion { .. })) {
        return None;
    }
    let mut slots = Vec::with_capacity(arguments.len());
    for argument in arguments {
        match argument {
            ApplicationArgument::Positional { .. } | ApplicationArgument::PreAnalyzed { label: None, .. } => slots.push(SelectorSlot::Positional),
            ApplicationArgument::Labeled { label, .. } | ApplicationArgument::PreAnalyzed { label: Some(label), .. } => {
                slots.push(SelectorSlot::Label((*label).to_string()))
            }
            ApplicationArgument::Expansion { .. } => {}
            ApplicationArgument::DynamicLabel { .. } => return None,
        }
    }
    Some(slots)
}

fn can_bind_expansion(mode: ExpansionMode, parameters: &[CallableParameter], bound: &[bool]) -> Option<usize> {
    let rest_idx = match mode {
        ExpansionMode::Positional => {
            let fixed_bound = parameters
                .iter()
                .enumerate()
                .all(|(i, p)| p.rest != RestMode::None || p.external_label.is_some() || bound[i]);
            fixed_bound
                .then(|| parameters.iter().position(|p| matches!(p.rest, RestMode::Positional | RestMode::Complete)))
                .flatten()
        }
        ExpansionMode::Labeled => {
            let fixed_bound = parameters
                .iter()
                .enumerate()
                .all(|(i, p)| p.rest != RestMode::None || p.external_label.is_none() || bound[i]);
            fixed_bound
                .then(|| parameters.iter().position(|p| matches!(p.rest, RestMode::Labeled | RestMode::Complete)))
                .flatten()
        }
        ExpansionMode::Complete => {
            let fixed_bound = parameters.iter().enumerate().all(|(i, p)| p.rest != RestMode::None || bound[i]);
            fixed_bound.then(|| parameters.iter().position(|p| p.rest == RestMode::Complete)).flatten()
        }
    }?;
    match &parameters[rest_idx].contract {
        CallableParameterContract::Rest {
            contract: RestValueContractKnowledge::Lane(_),
            ..
        } => Some(rest_idx),
        CallableParameterContract::Rest {
            mode: RestMode::Complete,
            contract: RestValueContractKnowledge::Element(_),
        } if mode == ExpansionMode::Complete => Some(rest_idx),
        _ => None,
    }
}

pub(crate) fn bind_static_arguments(
    arguments: &[ApplicationArgument<'_>],
    parameters: &[CallableParameter],
) -> Result<ArgumentBindingPlan, Vec<ArgumentShapeFailure>> {
    if arguments.iter().any(|argument| matches!(argument, ApplicationArgument::DynamicLabel { .. })) {
        return Err(vec![ArgumentShapeFailure::DynamicShape]);
    }

    let mut bindings = Vec::new();
    let mut bound = vec![false; parameters.len()];
    let mut failures = Vec::new();
    let mut positional_cursor = 0;

    let positional_rest_idx = parameters
        .iter()
        .position(|parameter| matches!(parameter.rest, RestMode::Positional | RestMode::Complete));
    let labeled_rest_idx = parameters
        .iter()
        .position(|parameter| matches!(parameter.rest, RestMode::Labeled | RestMode::Complete));

    for (argument_index, argument) in arguments.iter().enumerate() {
        match argument {
            ApplicationArgument::Positional { .. } | ApplicationArgument::PreAnalyzed { label: None, .. } => {
                let mut found_fixed = None;
                while positional_cursor < parameters.len() {
                    let index = positional_cursor;
                    positional_cursor += 1;
                    if parameters[index].rest == RestMode::None && parameters[index].external_label.is_none() && !bound[index] {
                        found_fixed = Some(index);
                        break;
                    }
                }

                if let Some(parameter_index) = found_fixed {
                    bound[parameter_index] = true;
                    bindings.push(ArgumentBinding {
                        argument_index,
                        parameter_index,
                    });
                } else if let Some(rest_idx) = positional_rest_idx {
                    bound[rest_idx] = true;
                    bindings.push(ArgumentBinding {
                        argument_index,
                        parameter_index: rest_idx,
                    });
                } else {
                    failures.push(ArgumentShapeFailure::UnexpectedPositional { argument_index });
                }
            }
            ApplicationArgument::Labeled { label, .. } | ApplicationArgument::PreAnalyzed { label: Some(label), .. } => {
                let found_fixed = parameters
                    .iter()
                    .enumerate()
                    .find(|(_, parameter)| parameter.rest == RestMode::None && parameter.external_label.as_deref() == Some(*label));

                if let Some((parameter_index, _)) = found_fixed {
                    if bound[parameter_index] {
                        failures.push(ArgumentShapeFailure::DuplicateParameterBinding { parameter_index });
                    } else {
                        bound[parameter_index] = true;
                        bindings.push(ArgumentBinding {
                            argument_index,
                            parameter_index,
                        });
                    }
                } else if let Some(rest_idx) = labeled_rest_idx {
                    bound[rest_idx] = true;
                    bindings.push(ArgumentBinding {
                        argument_index,
                        parameter_index: rest_idx,
                    });
                } else {
                    failures.push(ArgumentShapeFailure::UnknownLabel {
                        argument_index,
                        label: (*label).to_string(),
                    });
                }
            }
            ApplicationArgument::DynamicLabel { .. } => {
                failures.push(ArgumentShapeFailure::DynamicShape);
            }
            ApplicationArgument::Expansion { mode, .. } => {
                if let Some(rest_idx) = can_bind_expansion(*mode, parameters, &bound) {
                    bound[rest_idx] = true;
                    bindings.push(ArgumentBinding {
                        argument_index,
                        parameter_index: rest_idx,
                    });
                } else {
                    failures.push(ArgumentShapeFailure::DynamicShape);
                }
            }
        }
    }

    for (parameter_index, parameter) in parameters.iter().enumerate() {
        if parameter.rest == RestMode::None && !bound[parameter_index] {
            failures.push(ArgumentShapeFailure::MissingRequiredParameter { parameter_index });
        }
    }

    if failures.is_empty() {
        Ok(ArgumentBindingPlan { bindings })
    } else {
        Err(failures)
    }
}

/// Base strength of the selected target, not the final result proof.
/// Receiver and relevant return/inference premises can weaken this authority.
///
/// Architecture: `docs/spec/arch/semantic/foundations/type-knowledge-and-evidence.md`.
fn target_base_authority(target: &CallableApplicationTarget) -> EvidenceStatus {
    match target.authority {
        CallTargetAuthority::ExactDispatch | CallTargetAuthority::AbstractContract | CallTargetAuthority::StructuralBuiltin => EvidenceStatus::Established,
        CallTargetAuthority::CallableValue(status) => status,
    }
}

fn target_fixed_return_origin(target: &CallableApplicationTarget) -> EvidenceOrigin {
    match target.authority {
        CallTargetAuthority::ExactDispatch | CallTargetAuthority::AbstractContract => match target.signature.kind {
            CallableSemanticKind::Ordinary => EvidenceOrigin::CallableSignature,
            CallableSemanticKind::Constructor => EvidenceOrigin::ConstructorSemantics,
            CallableSemanticKind::Native => EvidenceOrigin::NativeSignature,
        },
        // A structural callable value is executable flow, not a nominal
        // declaration surface. Its result is therefore published as a flow
        // fact while retaining the callable's authority cap.
        CallTargetAuthority::CallableValue(_) => EvidenceOrigin::Flow,
        CallTargetAuthority::StructuralBuiltin => EvidenceOrigin::DeclarationSemantics,
    }
}

/// Caps Known strength using meet; unavailable/dynamic knowledge is not
/// manufactured into a concrete type.
fn weaken_known_to_status(knowledge: TypeKnowledge, maximum: EvidenceStatus, origin: EvidenceOrigin, range: SourceRange) -> TypeKnowledge {
    match knowledge {
        TypeKnowledge::Known(evidence) => {
            let status = evidence.status().meet(maximum);
            TypeKnowledge::Known(evidence).with_status_and_origin(status, origin, range)
        }
        other => other.with_range(range),
    }
}

fn derive_fixed_return(target: &CallableApplicationTarget, premise: &CallPremise, range: SourceRange) -> TypeKnowledge {
    let Some(premise_status) = premise.knowledge.status() else {
        return premise.knowledge.clone();
    };
    let authority = match target.authority {
        CallTargetAuthority::ExactDispatch | CallTargetAuthority::AbstractContract => {
            let return_status = target.signature.return_type.status().unwrap_or(EvidenceStatus::Assumed);
            target_base_authority(target).meet(premise_status).meet(return_status)
        }
        CallTargetAuthority::CallableValue(status) => status.meet(premise_status),
        CallTargetAuthority::StructuralBuiltin => target_base_authority(target).meet(premise_status),
    };
    let origin = target_fixed_return_origin(target);
    let return_type = match &target.signature.return_type {
        TypeKnowledge::Known(evidence) => TypeKnowledge::established(evidence.ty(), origin),
        other => other.clone(),
    };
    weaken_known_to_status(return_type, authority, origin, range)
}

/// Returns `parameters` with associated projections in their types
/// normalized, borrowing the originals when none mention a projection.
fn normalized_parameters<'a>(ctx: &mut CheckingContext<'_>, parameters: &'a [CallableParameter]) -> std::borrow::Cow<'a, [CallableParameter]> {
    if !parameters
        .iter()
        .any(|parameter| parameter.ty.ty().is_some_and(|ty| mentions_associated_projection(ctx.store, ty)))
    {
        return std::borrow::Cow::Borrowed(parameters);
    }
    let mut normalized = parameters.to_vec();
    for parameter in &mut normalized {
        if let Some(ty) = parameter.ty.ty()
            && mentions_associated_projection(ctx.store, ty)
            && let Some(resolved) = crate::checker::iteration::normalize_projection(ctx, ty).type_id()
        {
            parameter.ty = parameter.ty.map_type(|_| resolved);
        }
    }
    std::borrow::Cow::Owned(normalized)
}

/// A complete spread into a homogeneous rest contributes both lanes. Check
/// its source once against the open product, preserving the original scalar
/// contract for all other contributions and the independent kinded lane path.
fn parameter_for_contribution<'a>(
    ctx: &mut CheckingContext<'_>,
    parameter: &'a CallableParameter,
    argument: ApplicationArgument<'_>,
) -> std::borrow::Cow<'a, CallableParameter> {
    use crate::types::store::AnonymousTupleRemainder::Typed;
    if let ApplicationArgument::Expansion {
        mode: ExpansionMode::Complete, ..
    } = argument
        && let CallableParameterContract::Rest {
            mode: RestMode::Complete,
            contract: RestValueContractKnowledge::Element(_),
        } = &parameter.contract
    {
        let mut expanded = parameter.clone();
        expanded.ty = parameter.ty.map_type(|ty| ctx.store.open_tuple(Box::new([]), Typed(ty), Typed(ty)));
        return std::borrow::Cow::Owned(expanded);
    }
    std::borrow::Cow::Borrowed(parameter)
}

fn parameter_for_argument<'a>(plan: &ArgumentBindingPlan, argument_index: usize, parameters: &'a [CallableParameter]) -> Option<&'a CallableParameter> {
    let parameter_index = plan.bindings.iter().find(|binding| binding.argument_index == argument_index)?.parameter_index;
    parameters.get(parameter_index)
}

fn shape_failure_message(failure: &ArgumentShapeFailure) -> Option<String> {
    match failure {
        ArgumentShapeFailure::MissingRequiredParameter { parameter_index } => Some(format!("missing required parameter at position {}", parameter_index + 1)),
        ArgumentShapeFailure::UnexpectedPositional { argument_index } => Some(format!("unexpected positional argument at position {}", argument_index + 1)),
        ArgumentShapeFailure::UnknownLabel { label, .. } => Some(format!("unknown argument label `{label}:`")),
        ArgumentShapeFailure::DuplicateLabel { label, .. } => Some(format!("duplicate expanded label `{label}:`")),
        ArgumentShapeFailure::DuplicateParameterBinding { parameter_index } => {
            Some(format!("parameter at position {} is bound more than once", parameter_index + 1))
        }
        ArgumentShapeFailure::DynamicShape => None,
    }
}

fn emit_shape_failures(
    ctx: &mut CheckingContext<'_>,
    failures: &[ArgumentShapeFailure],
    range: SourceRange,
    callable: Option<CallableId>,
    parameters: &[CallableParameter],
) {
    let structured = failures
        .iter()
        .filter_map(|failure| match failure {
            ArgumentShapeFailure::MissingRequiredParameter { parameter_index } => Some(crate::explain::CallShapeExplanation::MissingRequired {
                parameter_index: *parameter_index as u16,
                label: parameters.get(*parameter_index).and_then(|parameter| parameter.external_label.clone()),
            }),
            ArgumentShapeFailure::UnexpectedPositional { argument_index } => Some(crate::explain::CallShapeExplanation::UnexpectedPositional {
                argument_index: *argument_index as u16,
            }),
            ArgumentShapeFailure::UnknownLabel { label, .. } => Some(crate::explain::CallShapeExplanation::UnknownLabel { label: label.clone() }),
            ArgumentShapeFailure::DuplicateLabel { label, .. } => Some(crate::explain::CallShapeExplanation::DuplicateLabel { label: label.clone() }),
            ArgumentShapeFailure::DuplicateParameterBinding { parameter_index } => Some(crate::explain::CallShapeExplanation::DuplicateParameter {
                parameter_index: *parameter_index as u16,
            }),
            ArgumentShapeFailure::DynamicShape => None,
        })
        .collect::<Vec<_>>();
    let explanation = (!structured.is_empty()).then(|| {
        ctx.record_derivation(
            crate::explain::ExplanationStep::CallShape {
                callable: callable.clone(),
                failures: structured.into_boxed_slice(),
            },
            crate::explain::DerivationRule::CallShape,
            EvidenceStatus::Established,
            EvidenceOrigin::DeclarationSemantics,
            vec![crate::explain::EvidenceRef::SourceSpan(range)],
            Vec::new(),
        )
    });
    for failure in failures {
        let Some(message) = shape_failure_message(failure) else {
            continue;
        };
        let mut diagnostic = SemanticDiagnostic::error_in(ctx.current_module.clone(), DiagnosticCode::CallShapeMismatch, message, range);
        if let (Some(owner), Some(explanation)) = (ctx.current_callable.clone(), explanation) {
            diagnostic = diagnostic.with_explanation(crate::diagnostic::ExplanationRef::new(owner, explanation));
        }
        if let Some(callable) = callable.clone() {
            diagnostic = diagnostic.with_guidance(crate::diagnostic::DiagnosticGuidance::UseCallableShape { callable });
        }
        if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
            ctx.record_call_status(AnalysisStatus::Invalid(cause));
        }
    }
}

fn argument_relation_message(argument_index: usize, argument: ApplicationArgument<'_>, parameter: &CallableParameter) -> String {
    match argument {
        ApplicationArgument::Labeled { label, .. } => format!(
            "argument for label `{label}:` does not match expected parameter type `{}`",
            parameter.local_name
        ),
        _ => format!(
            "argument at position {} does not match expected parameter type `{}`",
            argument_index + 1,
            parameter.local_name
        ),
    }
}

fn debug_assert_call_result_coherent(result: &CallCheckResult) {
    if let AnalysisStatus::Invalid(cause) = result.status {
        debug_assert!(result.causal_invalidity.contains(cause));
    }
    if matches!(result.status, AnalysisStatus::Suppressed(_)) {
        debug_assert!(!matches!(result.causal_invalidity, CausalInvalidity::Clean));
    }
}

fn lane_kind(mode: RestMode) -> KindId {
    match mode {
        RestMode::Positional => KindId::TYPE_PACK,
        RestMode::Labeled => KindId::LABELED_TYPE_PACK,
        RestMode::Complete => KindId::COMPLETE_TYPE_PACK,
        RestMode::None => KindId::TYPE,
    }
}

fn lane_argument_term(
    ctx: &mut CheckingContext<'_>,
    typed: &TypedExpression,
    context: crate::checker::inference::InferenceContextId,
    session: &std::rc::Rc<std::cell::RefCell<crate::checker::inference::InferenceCoordinator>>,
) -> Option<InferenceTerm> {
    if let Some(result) = typed.symbolic_result.as_ref().filter(|result| result.context == context) {
        return Some(session.borrow().term_for_expected(&result.term));
    }
    if let Some(ty) = typed.knowledge.ty() {
        let root = session.borrow_mut().root_frame();
        return Some(session.borrow_mut().type_id_to_inference_for_argument(
            ty,
            root,
            &std::collections::HashMap::new(),
            &|param, decl| ctx.is_declaration_type_parameter_in_scope(param, decl),
            ctx.store,
        ));
    }
    match &typed.knowledge {
        TypeKnowledge::Unknown(reason) => {
            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())));
        }
        TypeKnowledge::Dynamic(reason) => ctx.record_call_status(AnalysisStatus::DynamicBoundary(reason.clone())),
        TypeKnowledge::Known(_) => ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(
            UnknownReason::InferenceBlocked,
        ))),
    }
    None
}

fn apply_structural_lane_conformance<'a>(
    ctx: &mut CheckingContext<'_>,
    lane_args: &[(usize, ApplicationArgument<'a>, TypedExpression)],
    expected: &InferenceTerm,
    mode: RestMode,
    call_range: SourceRange,
    origin: ConstraintOrigin,
    context: crate::checker::inference::InferenceContextId,
    session: &std::rc::Rc<std::cell::RefCell<crate::checker::inference::InferenceCoordinator>>,
) {
    let (positionals, labeled) = match (mode, expected) {
        (RestMode::Positional, InferenceTerm::TypePack(elements)) => (Some(elements.as_ref()), None),
        (RestMode::Labeled, InferenceTerm::LabeledTypePack(elements)) => (None, Some(elements.as_ref())),
        (RestMode::Complete, InferenceTerm::CompleteTypePack { positionals, labeled }) => {
            let (InferenceTerm::TypePack(pos), InferenceTerm::LabeledTypePack(lab)) = (&**positionals, &**labeled) else {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
                return;
            };
            if lane_args.iter().filter(|(_, arg, _)| arg.label().is_none()).count() != pos.len()
                || lane_args.iter().filter(|(_, arg, _)| arg.label().is_some()).count() != lab.len()
            {
                let diagnostic = SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::CallShapeMismatch,
                    "complete rest lane shape mismatch",
                    call_range,
                );
                if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                    ctx.record_call_status(AnalysisStatus::Invalid(cause));
                }
                return;
            }
            apply_structural_lane_conformance(
                ctx,
                &lane_args.iter().filter(|(_, arg, _)| arg.label().is_none()).cloned().collect::<Vec<_>>(),
                &InferenceTerm::TypePack(pos.clone()),
                RestMode::Positional,
                call_range,
                origin.clone(),
                context,
                session,
            );
            apply_structural_lane_conformance(
                ctx,
                &lane_args.iter().filter(|(_, arg, _)| arg.label().is_some()).cloned().collect::<Vec<_>>(),
                &InferenceTerm::LabeledTypePack(lab.clone()),
                RestMode::Labeled,
                call_range,
                origin,
                context,
                session,
            );
            return;
        }
        _ => {
            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
            return;
        }
    };

    if positionals.is_some_and(|expected| expected.len() != lane_args.len()) || labeled.is_some_and(|expected| expected.len() != lane_args.len()) {
        let diagnostic = SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::CallShapeMismatch,
            "rest lane arity mismatch",
            call_range,
        );
        if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
            ctx.record_call_status(AnalysisStatus::Invalid(cause));
        }
        return;
    }
    for (index, (_, argument, typed)) in lane_args.iter().enumerate() {
        let expected_term = if let Some(expected) = positionals {
            expected[index].clone()
        } else {
            let expected = &labeled.expect("labeled lane selected")[index];
            if argument.label() != Some(expected.label.as_ref()) {
                let diagnostic = SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::CallShapeMismatch,
                    format!("labeled rest lane expected `{}`, found `{}`", expected.label, argument.label().unwrap_or("_")),
                    call_range,
                );
                if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                    ctx.record_call_status(AnalysisStatus::Invalid(cause));
                }
                continue;
            }
            expected.term.clone()
        };
        if let Some(actual_term) = lane_argument_term(ctx, typed, context, session) {
            session
                .borrow_mut()
                .add_constraint(InferenceRelation::Subtype(actual_term, expected_term), origin.clone(), None);
        }
    }
}

/// Projects a concrete whole-pack lane to a closed lane of exact entries.
/// Abstract operands and open remainders (`Pack<***: Any>`) stay whole-pack
/// lanes and are related by subtyping instead.
fn project_lane(store: &mut crate::types::store::TypeStore, lane: TypeId, mode: RestMode) -> Result<TypeId, ()> {
    match store.get(lane) {
        TypeData::Pack(pack) if !pack.is_closed() => return Err(()),
        TypeData::Tuple(tuple) if !tuple.is_closed() => return Err(()),
        _ => {}
    }
    let projected = match mode {
        RestMode::Positional => store.project_positionals(lane),
        RestMode::Labeled => store.project_labeled(lane),
        RestMode::Complete | RestMode::None => store.project_complete(lane),
    }
    .map_err(|_| ())?;
    let closed = |store: &crate::types::store::TypeStore, ty: TypeId| matches!(store.get(ty), TypeData::TypePack(_) | TypeData::LabeledTypePack(_));
    let is_closed = match store.get(projected) {
        TypeData::CompleteTypePack { positionals, labeled } => closed(store, *positionals) && closed(store, *labeled),
        _ => closed(store, projected),
    };
    if is_closed { Ok(projected) } else { Err(()) }
}

/// The single expansion argument that forwards a whole pack into a whole-pack
/// lane, as in `target(***arguments)`.
fn whole_pack_forwarded_argument<'a, 'b>(lane_args: &'b [(usize, ApplicationArgument<'a>, TypedExpression)], mode: RestMode) -> Option<&'b TypedExpression> {
    let [(_, ApplicationArgument::Expansion { mode: expansion, .. }, typed)] = lane_args else {
        return None;
    };
    let matches = matches!(
        (mode, expansion),
        (RestMode::Positional, ExpansionMode::Positional) | (RestMode::Labeled, ExpansionMode::Labeled) | (RestMode::Complete, ExpansionMode::Complete)
    );
    matches.then_some(typed)
}

/// Infer a kinded variadic lane from checked expansion producers. A single
/// whole-lane forward preserves a symbolic pack; multiple contributions must
/// have closed, ordered shapes before concatenation. Never count an expansion
/// operand as one scalar slot.
fn expanded_kinded_lane_term(
    ctx: &mut CheckingContext<'_>,
    lane_args: &[(usize, ApplicationArgument<'_>, TypedExpression)],
    mode: RestMode,
    context: crate::checker::inference::InferenceContextId,
    session: &std::rc::Rc<std::cell::RefCell<crate::checker::inference::InferenceCoordinator>>,
) -> Option<InferenceTerm> {
    if let Some(typed) = whole_pack_forwarded_argument(lane_args, mode) {
        let ty = typed.knowledge.ty()?;
        let lane = match mode {
            RestMode::Positional => ctx.store.project_positionals(ty),
            RestMode::Labeled => ctx.store.project_labeled(ty),
            RestMode::Complete => ctx.store.project_complete(ty),
            RestMode::None => return None,
        }
        .ok()?;
        return Some(session.borrow().type_id_to_inference(lane, &std::collections::HashMap::new(), ctx.store));
    }
    let mut positionals = Vec::new();
    let mut labeled = Vec::new();
    let mut labels = std::collections::BTreeSet::new();
    for (_, argument, typed) in lane_args {
        match argument {
            ApplicationArgument::Expansion { mode: expansion, .. } => {
                let (pos, lab) = extract_pack_expansion_elements(ctx.store, typed.knowledge.ty()?)?;
                if matches!(expansion, ExpansionMode::Positional | ExpansionMode::Complete) {
                    for ty in pos {
                        positionals.push(session.borrow().type_id_to_inference(ty, &std::collections::HashMap::new(), ctx.store));
                    }
                }
                if matches!(expansion, ExpansionMode::Labeled | ExpansionMode::Complete) {
                    for (label, ty) in lab {
                        if !labels.insert(label.clone()) {
                            return None;
                        }
                        let term = session.borrow().type_id_to_inference(ty, &std::collections::HashMap::new(), ctx.store);
                        labeled.push(InferenceLabeledTypePackElement { label, term });
                    }
                }
            }
            ApplicationArgument::DynamicLabel { .. } => return None,
            _ => {
                let term = lane_argument_term(ctx, typed, context, session)?;
                if let Some(label) = argument.label() {
                    let label: Box<str> = label.into();
                    if !labels.insert(label.clone()) {
                        return None;
                    }
                    labeled.push(InferenceLabeledTypePackElement { label, term });
                } else {
                    positionals.push(term);
                }
            }
        }
    }
    match mode {
        RestMode::Positional if labeled.is_empty() => Some(InferenceTerm::TypePack(positionals.into_boxed_slice())),
        RestMode::Labeled if positionals.is_empty() => Some(InferenceTerm::LabeledTypePack(labeled.into_boxed_slice())),
        RestMode::Complete => Some(InferenceTerm::CompleteTypePack {
            positionals: Box::new(InferenceTerm::TypePack(positionals.into_boxed_slice())),
            labeled: Box::new(InferenceTerm::LabeledTypePack(labeled.into_boxed_slice())),
        }),
        _ => None,
    }
}

/// Relates the arguments captured by an abstract whole-pack rest lane to its
/// proper Pack type: a forwarded `***pack` contributes its own type, and
/// individual arguments contribute `Pack<positionals..., label: labeled...>`.
fn apply_whole_pack_lane<'a>(
    ctx: &mut CheckingContext<'_>,
    lane_args: &[(usize, ApplicationArgument<'a>, TypedExpression)],
    pack_term: InferenceTerm,
    mode: RestMode,
    origin: ConstraintOrigin,
    context: crate::checker::inference::InferenceContextId,
    session: &std::rc::Rc<std::cell::RefCell<crate::checker::inference::InferenceCoordinator>>,
) {
    let captured = if let Some(typed) = whole_pack_forwarded_argument(lane_args, mode) {
        let Some(term) = lane_argument_term(ctx, typed, context, session) else {
            return;
        };
        term
    } else {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for (_, argument, typed) in lane_args {
            if matches!(argument, ApplicationArgument::Expansion { .. } | ApplicationArgument::DynamicLabel { .. }) {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(
                    UnknownReason::InferenceBlocked,
                )));
                return;
            }
            let Some(term) = lane_argument_term(ctx, typed, context, session) else {
                return;
            };
            match argument.label() {
                Some(label) => labeled.push(InferenceLabeledTypePackElement { label: label.into(), term }),
                None => positionals.push(term),
            }
        }
        ground_pack_term(ctx.store, &positionals, &labeled).unwrap_or_else(|| InferenceTerm::PackFromPacks {
            positionals: Box::new(InferenceTerm::TypePack(positionals.into_boxed_slice())),
            labeled: Box::new(InferenceTerm::LabeledTypePack(labeled.into_boxed_slice())),
        })
    };
    let mut session = session.borrow_mut();
    if lane_args.is_empty() {
        if let Ok(empty_pack) = ctx.store.pack(Box::new([])) {
            session.record_required_premise(
                &pack_term,
                origin.clone(),
                &TypeKnowledge::established(empty_pack, EvidenceOrigin::GenericInference),
                None,
            );
        }
    } else {
        for (_, _, typed) in lane_args {
            let explanation = typed.expression_id.and_then(|id| ctx.explanation_for_expression(id));
            session.record_required_premise(&pack_term, origin.clone(), &typed.knowledge, explanation);
        }
    }
    let relation = if matches!(pack_term, InferenceTerm::Var(_)) {
        InferenceRelation::Equivalent(captured, pack_term)
    } else {
        InferenceRelation::Subtype(captured, pack_term)
    };
    session.add_constraint(relation, origin, None);
}

/// The canonical Pack type for captured lane terms that are all ground; the
/// solver relates canonical Pack types, not symbolic `PackFromPacks` terms.
fn ground_pack_term(
    store: &mut crate::types::store::TypeStore,
    positionals: &[InferenceTerm],
    labeled: &[InferenceLabeledTypePackElement],
) -> Option<InferenceTerm> {
    let positionals = positionals
        .iter()
        .map(|term| match term {
            InferenceTerm::Canonical(ty) => Some(*ty),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let labeled = labeled
        .iter()
        .map(|element| match &element.term {
            InferenceTerm::Canonical(ty) => Some(crate::types::store::LabeledTypePackElement {
                label: element.label.clone(),
                element: *ty,
            }),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let pos = store.type_pack(positionals.into_boxed_slice()).ok()?;
    let lab = store.labeled_type_pack(labeled.into_boxed_slice()).ok()?;
    store.pack_from_packs(pos, lab).ok().map(InferenceTerm::Canonical)
}

/// Non-generic counterpart of [`apply_whole_pack_lane`]: the lane is a rigid
/// proper Pack type, so the captured Pack type must be assignable to it.
fn check_whole_pack_lane_non_generic<'a>(
    ctx: &mut CheckingContext<'_>,
    lane_args: &[(usize, ApplicationArgument<'a>, TypedExpression)],
    lane: TypeId,
    mode: RestMode,
    call_range: SourceRange,
) {
    let captured = if let Some(typed) = whole_pack_forwarded_argument(lane_args, mode) {
        typed.knowledge.clone()
    } else {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for (_, argument, typed) in lane_args {
            if matches!(argument, ApplicationArgument::Expansion { .. } | ApplicationArgument::DynamicLabel { .. }) {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(
                    UnknownReason::InferenceBlocked,
                )));
                return;
            }
            let Some(ty) = typed.knowledge.ty() else {
                return;
            };
            match argument.label() {
                Some(label) => labeled.push(crate::types::store::LabeledTypePackElement {
                    label: label.into(),
                    element: ty,
                }),
                None => positionals.push(ty),
            }
        }
        let built = ctx
            .store
            .type_pack(positionals.into_boxed_slice())
            .and_then(|pos| ctx.store.labeled_type_pack(labeled.into_boxed_slice()).map(|lab| (pos, lab)))
            .and_then(|(pos, lab)| match ctx.store.get(lane) {
                TypeData::Unit | TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } => ctx.store.tuple_from_packs(pos, lab),
                _ => ctx.store.pack_from_packs(pos, lab),
            });
        let Ok(ty) = built else {
            return;
        };
        TypeKnowledge::established(ty, EvidenceOrigin::DeclarationSemantics)
    };
    ctx.apply_assignability(
        &captured,
        &TypeKnowledge::established(lane, EvidenceOrigin::DeveloperAnnotation),
        DiagnosticCode::ArgumentMismatch,
        "rest arguments do not match the parameter's Pack type".to_string(),
        call_range,
    );
}

fn check_concrete_lane_conformance_non_generic<'a>(
    ctx: &mut CheckingContext<'_>,
    lane_args: &[(usize, ApplicationArgument<'a>, TypedExpression)],
    lane_id: TypeId,
    mode: RestMode,
    call_range: SourceRange,
) {
    match mode {
        RestMode::Positional => {
            let Ok(expected_pos) = ctx.store.project_positionals(lane_id) else {
                return;
            };
            let TypeData::TypePack(expected_elems) = ctx.store.get(expected_pos).clone() else {
                return;
            };
            if lane_args.len() != expected_elems.len() {
                let diagnostic = SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::CallShapeMismatch,
                    format!("rest lane expects {} arguments, found {}", expected_elems.len(), lane_args.len()),
                    call_range,
                );
                if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                    ctx.record_call_status(AnalysisStatus::Invalid(cause));
                }
                return;
            }
            for (idx, (_, arg, typed)) in lane_args.iter().enumerate() {
                let expected_elem = expected_elems[idx];
                ctx.apply_assignability(
                    &typed.knowledge,
                    &TypeKnowledge::established(expected_elem, EvidenceOrigin::DeveloperAnnotation),
                    DiagnosticCode::ArgumentMismatch,
                    format!("argument at lane position {} does not match expected element type", idx + 1),
                    arg.range(),
                );
            }
        }
        RestMode::Labeled => {
            let Ok(expected_lab) = ctx.store.project_labeled(lane_id) else {
                return;
            };
            let TypeData::LabeledTypePack(expected_elems) = ctx.store.get(expected_lab).clone() else {
                return;
            };
            if lane_args.len() != expected_elems.len() {
                let diagnostic = SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::CallShapeMismatch,
                    format!("labeled rest lane expects {} arguments, found {}", expected_elems.len(), lane_args.len()),
                    call_range,
                );
                if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                    ctx.record_call_status(AnalysisStatus::Invalid(cause));
                }
                return;
            }
            for (idx, (_, arg, typed)) in lane_args.iter().enumerate() {
                let expected = &expected_elems[idx];
                if arg.label() != Some(expected.label.as_ref()) {
                    let diagnostic = SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::CallShapeMismatch,
                        format!("labeled rest lane expected `{}`, found `{}`", expected.label, arg.label().unwrap_or("_")),
                        call_range,
                    );
                    if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                        ctx.record_call_status(AnalysisStatus::Invalid(cause));
                    }
                    continue;
                }
                ctx.apply_assignability(
                    &typed.knowledge,
                    &TypeKnowledge::established(expected.element, EvidenceOrigin::DeveloperAnnotation),
                    DiagnosticCode::ArgumentMismatch,
                    format!("argument for labeled lane `{}` does not match expected element type", expected.label),
                    arg.range(),
                );
            }
        }
        RestMode::Complete => {
            let Ok(expected_pos) = ctx.store.project_positionals(lane_id) else {
                return;
            };
            let Ok(expected_lab) = ctx.store.project_labeled(lane_id) else {
                return;
            };
            let TypeData::TypePack(pos_elems) = ctx.store.get(expected_pos).clone() else {
                return;
            };
            let TypeData::LabeledTypePack(lab_elems) = ctx.store.get(expected_lab).clone() else {
                return;
            };

            let pos_args: Vec<_> = lane_args.iter().filter(|(_, arg, _)| arg.label().is_none()).cloned().collect();
            let lab_args: Vec<_> = lane_args.iter().filter(|(_, arg, _)| arg.label().is_some()).cloned().collect();

            if pos_args.len() != pos_elems.len() || lab_args.len() != lab_elems.len() {
                let diagnostic = SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::CallShapeMismatch,
                    format!(
                        "complete rest lane shape mismatch: expected {} positionals and {} labeled, found {} and {}",
                        pos_elems.len(),
                        lab_elems.len(),
                        pos_args.len(),
                        lab_args.len()
                    ),
                    call_range,
                );
                if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                    ctx.record_call_status(AnalysisStatus::Invalid(cause));
                }
                return;
            }
            for (idx, (_, arg, typed)) in pos_args.iter().enumerate() {
                let expected_elem = pos_elems[idx];
                ctx.apply_assignability(
                    &typed.knowledge,
                    &TypeKnowledge::established(expected_elem, EvidenceOrigin::DeveloperAnnotation),
                    DiagnosticCode::ArgumentMismatch,
                    format!("argument at positional lane position {} does not match expected element type", idx + 1),
                    arg.range(),
                );
            }
            for (idx, (_, arg, typed)) in lab_args.iter().enumerate() {
                let expected = &lab_elems[idx];
                if arg.label() != Some(expected.label.as_ref()) {
                    let diagnostic = SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::CallShapeMismatch,
                        format!(
                            "complete rest labeled mismatch: expected `{}`, found `{}`",
                            expected.label,
                            arg.label().unwrap_or("_")
                        ),
                        call_range,
                    );
                    if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                        ctx.record_call_status(AnalysisStatus::Invalid(cause));
                    }
                    continue;
                }
                ctx.apply_assignability(
                    &typed.knowledge,
                    &TypeKnowledge::established(expected.element, EvidenceOrigin::DeveloperAnnotation),
                    DiagnosticCode::ArgumentMismatch,
                    format!("argument for labeled lane `{}` does not match expected element type", expected.label),
                    arg.range(),
                );
            }
        }
        RestMode::None => unreachable!(),
    }
}

fn cap_result_to_premise_authority(target: &CallableApplicationTarget, premise: &CallPremise, result: TypeKnowledge, range: SourceRange) -> TypeKnowledge {
    let Some(premise_status) = premise.knowledge.status() else {
        return result;
    };
    let maximum = target_base_authority(target).meet(premise_status);
    let origin = result.origin().unwrap_or(EvidenceOrigin::GenericInference);
    weaken_known_to_status(result, maximum, origin, range)
}

/// A canonical Tuple key has a fixed, non-inferred formal. Check it once
/// before the solver constrains the return. Both application paths consume
/// the same child product and still perform ordinary argument checking.
fn prepare_tuple_application(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
) -> Option<(TypedExpression, Option<crate::core_surface::tuple_calls::TupleOperationObservation>)> {
    use crate::core_surface::tuple_calls;
    let [argument] = arguments else { return None };
    let callable = target.callable.as_ref()?;
    if target.authority != CallTargetAuthority::ExactDispatch
        || target.specialization.is_none()
        || target.access_denied
        || !premise.status.is_ready()
        || premise.causal_invalidity != CausalInvalidity::Clean
        || ctx.owning_cause_for_current_expression().is_some()
    {
        return None;
    }
    let semantic_signature = ctx.resolve_callable_signature(callable)?;
    let contract = tuple_calls::tuple_callable_contract(ctx.store, callable, semantic_signature)?;
    let plan = bind_static_arguments(arguments, &target.signature.parameters).ok()?;
    let [binding] = plan.bindings.as_slice() else {
        return None;
    };
    if binding.argument_index != 0 || binding.parameter_index != contract.key_formal() {
        return None;
    }
    let formal = target.signature.parameters.get(binding.parameter_index)?.ty.ty()?;
    let typed = match argument {
        ApplicationArgument::PreAnalyzed { typed, .. } => (*typed).clone(),
        _ => analyze_application_argument(ctx, *argument, &ExpectedType::proper_from(formal, ExpectationOrigin::CallableSignature)),
    };
    let mut observation = None;
    if typed.status.is_ready()
        && typed.causal_invalidity == CausalInvalidity::Clean
        && typed.knowledge.ty() == Some(formal)
        && ctx.owning_cause_for_current_expression().is_none()
    {
        match super::static_key_read::observe_tuple_at_key(ctx, target, premise, *argument, &typed, contract) {
            Ok(Some(mut row)) => {
                row.requires_executable_result = tuple_calls::mandatory_tuple_at_result(ctx, &row).is_some();
                observation = Some(row);
            }
            Ok(None) => {}
            Err(status) => ctx.record_call_status(status),
        }
    }
    Some((typed, observation))
}

// Proxy creation captures creator authority. Neither a Dynamic argument nor
// an explicit Dynamic target specialization supplies a static send contract.
fn reject_dynamic_proxy_target(ctx: &mut CheckingContext<'_>, callable: Option<&CallableId>, parameter_index: usize, call_range: SourceRange) -> bool {
    if parameter_index != 0 || !callable.is_some_and(crate::core_surface::is_proxy_creation_callable) {
        return false;
    }
    let diagnostic = SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::ProxyTargetDynamic,
        "proxy target is statically Dynamic: narrow it to a static type before creating the proxy",
        call_range,
    );
    if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
        ctx.record_call_status(AnalysisStatus::Invalid(cause));
    }
    true
}

fn apply_non_generic_callable(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    call_range: SourceRange,
) -> TypeKnowledge {
    if let Some(explicit) = ctx.explicit_method_type_arguments.get(&call_range)
        && explicit.len() > target.signature.phantom_generic_arity
    {
        let (supplied, accepted) = (explicit.len(), target.signature.phantom_generic_arity);
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!("method takes {accepted} type argument(s), but {supplied} were supplied"),
            call_range,
        ));
    }
    let plan = match bind_static_arguments(arguments, &target.signature.parameters) {
        Ok(plan) => Some(plan),
        Err(failures) => {
            emit_shape_failures(ctx, &failures, call_range, target.callable.clone(), &target.signature.parameters);
            None
        }
    };

    let mut analyzed_arguments = Vec::with_capacity(arguments.len());
    // Receiver specialization can leave a formal such as
    // `Quantity<<Temperature as PointKind>::Difference, N>`; check arguments
    // against its normalized form.
    let parameters = normalized_parameters(ctx, &target.signature.parameters);

    for (argument_index, argument) in arguments.iter().copied().enumerate() {
        let binding = plan
            .as_ref()
            .and_then(|plan| plan.bindings.iter().find(|binding| binding.argument_index == argument_index));
        let contribution = binding
            .and_then(|binding| parameters.get(binding.parameter_index))
            .map(|parameter| parameter_for_contribution(ctx, parameter, argument));
        let parameter = contribution.as_deref();
        let expected = parameter
            .and_then(|parameter| parameter.ty.ty())
            .map(|ty| ExpectedType::proper_from(ty, ExpectationOrigin::CallableSignature))
            .unwrap_or_default();
        let typed = analyze_application_argument(ctx, argument, &expected);
        analyzed_arguments.push((argument_index, argument, typed.clone()));
        if !typed.status.is_ready() {
            ctx.record_call_status(typed.status.clone());
        }
        if let (Some(binding), Some(parameter)) = (binding, parameter) {
            if (matches!(typed.knowledge, TypeKnowledge::Dynamic(_)) || matches!(parameter.ty, TypeKnowledge::Dynamic(_)))
                && reject_dynamic_proxy_target(ctx, target.callable.as_ref(), binding.parameter_index, call_range)
            {
                continue;
            }
            // An omitted formal is analyzed without an expectation, just as
            // in generic application. Its absence is not an unknown contract
            // that should block a Ready argument; preserve the formal as
            // unknown and do not manufacture a relation from the argument.
            // Other unknown reasons represent unresolved contracts and retain
            // the normal assignability check below.
            if matches!(&parameter.ty, TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)) {
                continue;
            }
            let relation = ctx.apply_assignability(
                &typed.knowledge,
                &parameter.ty,
                DiagnosticCode::ArgumentMismatch,
                argument_relation_message(argument_index, argument, parameter),
                argument.range(),
            );
            if let (Some(call), Some(argument_id), Some(expected_ty)) = (ctx.current_expression_id(), typed.expression_id, parameter.ty.ty()) {
                let mut parents = Vec::new();
                if let Some(argument_explanation) = ctx.explanation_for_expression(argument_id) {
                    parents.push(argument_explanation);
                }
                if let Some(relation_explanation) = relation.explanation {
                    parents.push(relation_explanation);
                }
                let explanation = ctx.record_derivation(
                    crate::explain::ExplanationStep::ArgumentCheck {
                        call,
                        argument: argument_id,
                        parameter_index: plan
                            .as_ref()
                            .and_then(|plan| plan.bindings.iter().find(|binding| binding.argument_index == argument_index))
                            .map(|binding| binding.parameter_index as u16)
                            .unwrap_or(argument_index as u16),
                        actual: typed.knowledge.clone(),
                        expected: expected_ty,
                    },
                    crate::explain::DerivationRule::ArgumentChecking,
                    typed.knowledge.status().unwrap_or(EvidenceStatus::Assumed),
                    typed.knowledge.origin().unwrap_or(EvidenceOrigin::Flow),
                    vec![
                        crate::explain::EvidenceRef::SourceSpan(argument.range()),
                        crate::explain::EvidenceRef::TypeId(expected_ty),
                    ],
                    parents,
                );
                if let Some(cause) = relation.cause {
                    ctx.attach_explanation_to_cause(cause, explanation);
                }
                ctx.record_call_dependency(CausalInvalidity::Clean, Some(explanation));
            }
        }
    }

    if let Some(plan) = &plan {
        for (param_idx, parameter) in target.signature.parameters.iter().enumerate() {
            if let CallableParameterContract::Rest {
                mode,
                contract: RestValueContractKnowledge::Lane(lane_id),
            } = &parameter.contract
            {
                let lane_args: Vec<_> = analyzed_arguments
                    .iter()
                    .filter(|(arg_idx, _, _)| {
                        plan.bindings
                            .iter()
                            .find(|b| b.argument_index == *arg_idx)
                            .is_some_and(|b| b.parameter_index == param_idx)
                    })
                    .cloned()
                    .collect();
                if ctx.store.is_whole_pack_lane(*lane_id)
                    && (project_lane(ctx.store, *lane_id, *mode).is_err() || whole_pack_forwarded_argument(&lane_args, *mode).is_some())
                {
                    check_whole_pack_lane_non_generic(ctx, &lane_args, *lane_id, *mode, call_range);
                } else {
                    check_concrete_lane_conformance_non_generic(ctx, &lane_args, *lane_id, *mode, call_range);
                }
            }
        }
    }

    if plan.is_some() {
        stage_scalar_rest_arguments(ctx, target, &analyzed_arguments);
    }

    derive_fixed_return(target, premise, call_range)
}

fn stage_scalar_rest_arguments(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    analyzed_arguments: &[(usize, ApplicationArgument<'_>, TypedExpression)],
) {
    // Record only directly resolved ordinary scalar rest applications. The
    // publication boundary verifies successful call and exact producer facts.
    // PreAnalyzed operands can denote synthesized expansion projections or
    // union-arm replay, so they cannot establish this source contribution map.
    if matches!(target.authority, CallTargetAuthority::ExactDispatch)
        && target.signature.parameters.iter().any(|p| p.rest != RestMode::None)
        && let Some(callable) = target.callable.clone()
    {
        use crate::caller_contract::{ActualScalarArgument, ActualScalarArguments};
        let contributions = analyzed_arguments
            .iter()
            .map(|(_, arg, typed)| {
                let label = match arg {
                    ApplicationArgument::Positional { .. } => None,
                    ApplicationArgument::Labeled { label, .. } => Some(Box::from(*label)),
                    _ => return None,
                };
                if !typed.status.is_ready() || typed.causal_invalidity != CausalInvalidity::Clean {
                    return None;
                }
                let ty = typed.knowledge.ty().filter(|ty| {
                    typed.local_type.is_none()
                        && typed.symbolic_result.is_none()
                        && ctx.store.is_proper_type(*ty)
                        && crate::metadata::export::MetadataExporter::is_type_form_exportable(ctx.store, *ty)
                });
                Some(ActualScalarArgument {
                    producer: typed.expression_id?,
                    label,
                    ty,
                })
            })
            .collect::<Option<Vec<_>>>();
        if let Some(contributions) = contributions {
            ctx.stage_actual_scalar_arguments(ActualScalarArguments {
                target: callable,
                contributions: contributions.into_boxed_slice(),
            });
        }
    }
}

/// Transitional semantic fallback.
/// Delete when canonical universe dispatch surfaces publish this indexer.
/// This helper may construct a target only; it must never construct the
/// final subscript expression result.
pub(crate) fn structural_list_index_get_target(ctx: &mut CheckingContext<'_>, receiver_ty: TypeId) -> Option<CallableApplicationTarget> {
    let TypeData::Applied { origin, arguments } = ctx.store.get(receiver_ty).clone() else {
        return None;
    };
    let TypeData::Nominal { declaration } = ctx.store.get(origin) else {
        return None;
    };
    if declaration != &ctx.core_ids.list || arguments.len() != 1 {
        return None;
    }
    let int_ty = ctx.core_type(&ctx.core_ids.int.clone())?;
    let selector = Selector::subscript_get(vec![SelectorSlot::Positional]).ok()?;
    let signature = CallableSignature::new(
        selector,
        vec![CallableParameter::new(
            "index",
            TypeKnowledge::established(int_ty, EvidenceOrigin::DeclarationSemantics),
        )],
        TypeKnowledge::established(arguments[0].as_type_id()?, EvidenceOrigin::DeclarationSemantics),
    );
    Some(CallableApplicationTarget::structural(signature))
}

/// Transitional semantic fallback for the current structural Map indexer.
/// This helper may construct a target only; it must never construct the final
/// subscript expression result.
pub(crate) fn structural_map_index_get_target(ctx: &mut CheckingContext<'_>, receiver_ty: TypeId) -> Option<CallableApplicationTarget> {
    let TypeData::Applied { origin, arguments } = ctx.store.get(receiver_ty).clone() else {
        return None;
    };
    let TypeData::Nominal { declaration } = ctx.store.get(origin) else {
        return None;
    };
    if declaration != &ctx.core_ids.map || arguments.len() != 2 {
        return None;
    }
    let selector = Selector::subscript_get(vec![SelectorSlot::Positional]).ok()?;
    let signature = CallableSignature::new(
        selector,
        vec![CallableParameter::new(
            "key",
            TypeKnowledge::established(arguments[0].as_type_id()?, EvidenceOrigin::DeclarationSemantics),
        )],
        TypeKnowledge::established(arguments[1].as_type_id()?, EvidenceOrigin::DeclarationSemantics),
    );
    Some(CallableApplicationTarget::structural(signature))
}

/// Transitional semantic fallback for List subscript assignment.
/// This helper may construct a target only; it must never construct the final
/// assignment expression result.
pub(crate) fn structural_list_index_set_target(ctx: &mut CheckingContext<'_>, receiver_ty: TypeId) -> Option<CallableApplicationTarget> {
    let TypeData::Applied { origin, arguments } = ctx.store.get(receiver_ty).clone() else {
        return None;
    };
    let TypeData::Nominal { declaration } = ctx.store.get(origin) else {
        return None;
    };
    if declaration != &ctx.core_ids.list || arguments.len() != 1 {
        return None;
    }
    let int_ty = ctx.core_type(&ctx.core_ids.int.clone())?;
    let element_ty = arguments[0];
    let selector = Selector::subscript_set(vec![SelectorSlot::Positional]).ok()?;
    let signature = CallableSignature::new(
        selector,
        vec![
            CallableParameter::new("index", TypeKnowledge::established(int_ty, EvidenceOrigin::DeclarationSemantics)),
            CallableParameter::new(
                "value",
                TypeKnowledge::established(element_ty.as_type_id()?, EvidenceOrigin::DeclarationSemantics),
            ),
        ],
        TypeKnowledge::established(element_ty.as_type_id()?, EvidenceOrigin::DeclarationSemantics),
    );
    Some(CallableApplicationTarget::structural(signature))
}

pub(crate) fn assignment_result_from_call(
    ctx: &mut CheckingContext<'_>,
    operation: CallCheckResult,
    range: SourceRange,
) -> crate::checker::typed_expr::TypedExpression {
    let mut typed = crate::checker::typed_expr::TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, range);
    typed.status = operation.status;
    typed.causal_invalidity = operation.causal_invalidity;
    typed.callable = operation.callable;
    typed.explanation_parents = operation.explanation_parents;
    typed.debug_assert_coherent();
    typed
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallCheckResult {
    pub knowledge: TypeKnowledge,
    pub status: AnalysisStatus,
    pub causal_invalidity: crate::checker::causal::CausalInvalidity,
    pub explanation_parents: Vec<crate::identity::ExplanationId>,
    pub callable: Option<crate::identity::CallableId>,
    pub(crate) local_type: Option<crate::types::rigid::LocalType>,
    pub(crate) symbolic_result: Option<crate::checker::typed_expr::SymbolicInferenceResult>,
    pub(crate) tuple_at_source_observation: Option<std::sync::Arc<crate::core_surface::tuple_calls::TupleAtSourceObservation>>,
}

fn local_type_from_arguments(
    ctx: &CheckingContext<'_>,
    result_ty: Option<TypeId>,
    local_types: &[(TypeId, crate::types::rigid::LocalType)],
) -> Option<crate::types::rigid::LocalType> {
    let result_ty = result_ty?;
    let replacements = local_types.iter().cloned().collect::<std::collections::HashMap<_, _>>();
    (!replacements.is_empty()).then(|| crate::types::rigid::LocalType::from_canonical_types(ctx.store, result_ty, &replacements))
}

/// For a checked unary call through invariant `F<T> -> T`, transport the opened argument
/// through the declared binder position. A reverse map from the erased
/// result TypeId (often Object) cannot distinguish independent rigids.
fn opened_nominal_argument_result(
    ctx: &CheckingContext<'_>,
    signature: &CallableSignature,
    arguments: &[ApplicationArgument<'_>],
    local_types: &[(TypeId, crate::types::rigid::LocalType)],
) -> Option<crate::types::rigid::LocalType> {
    use crate::types::rigid::LocalType;
    use crate::types::store::TypeData;

    // Expansion/rest matching does not retain a one-to-one formal carrier, so
    // only transport a local rigid through ordinary fixed arguments.
    if arguments.iter().any(|argument| matches!(argument, ApplicationArgument::Expansion { .. })) {
        return None;
    }

    let TypeData::Parameter(binder) = ctx.store.get(signature.return_type.ty()?) else {
        return None;
    };
    if !signature.generics.as_ref()?.parameters.contains(binder) {
        return None;
    }

    // A result binder may be carried by one invariant nominal parameter even
    // when the callable has additional unrelated parameters, e.g.
    // `evaluate<T>(OrderExpr<T>, on: Order) -> T`. The old unary-only shape
    // discarded the opened GADT rigid at exactly these calls.
    let mut opened = None;
    for formal_parameter in &signature.parameters {
        if formal_parameter.is_rest() {
            continue;
        }
        let Some(formal_ty) = formal_parameter.ty.ty() else { continue };
        let TypeData::Applied {
            origin: formal_origin,
            arguments: formal_arguments,
        } = ctx.store.get(formal_ty)
        else {
            continue;
        };
        let [formal] = formal_arguments.as_ref() else { continue };
        if !matches!(formal.as_type_id(), Some(formal) if matches!(ctx.store.get(formal), TypeData::Parameter(parameter) if parameter == binder)) {
            continue;
        }

        let TypeData::Nominal { declaration } = ctx.store.get(*formal_origin) else {
            continue;
        };
        let [coordinate] = ctx.declarations.generic_signature(declaration)?.parameters.as_ref() else {
            continue;
        };
        if ctx.store.type_parameter(*coordinate).variance != crate::types::variance::Variance::Invariant {
            continue;
        }

        for (actual, local_type) in local_types {
            let LocalType::Applied {
                origin: local_origin,
                arguments: local_arguments,
            } = local_type
            else {
                continue;
            };
            let [LocalType::Rigid(rigid)] = local_arguments.as_ref() else { continue };
            let TypeData::Applied { origin: actual_origin, .. } = ctx.store.get(*actual) else {
                continue;
            };
            if actual_origin != formal_origin || local_origin.as_ref() != &LocalType::Canonical(*formal_origin) {
                continue;
            }
            match opened {
                Some(existing) if existing != *rigid => return None,
                Some(_) => {}
                None => opened = Some(*rigid),
            }
        }
    }

    opened.map(LocalType::Rigid)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CheckedCaseCallCarrierShape {
    Direct,
    AppliedInvariantNominal { origin: TypeId },
}

/// Publishes only a transfer whose actual argument/formal relation proves that
/// the call returns the active case's exact opened rigid. The opened-nominal
/// result helper is used only as a consistency check after the exact argument
/// has been selected; it never establishes the case relation by itself.
fn checked_case_call_transfer(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    arguments: &[ApplicationArgument<'_>],
    result_knowledge: &TypeKnowledge,
    result_status: &AnalysisStatus,
    causal_invalidity: CausalInvalidity,
    result_local_type: Option<&LocalType>,
    local_types: &[(TypeId, LocalType)],
) -> Option<(crate::checker::analysis::CheckedCaseCallTransfer, LocalType)> {
    use crate::checker::analysis::CheckedCaseCallTransfer;
    use crate::types::store::{StaticArgument, TypeData};

    let call_expression = ctx.current_expression_id()?;
    let facts = ctx.take_checked_case_call_arguments(call_expression)?;
    if !result_status.is_ready()
        || causal_invalidity != CausalInvalidity::Clean
        || target.authority != CallTargetAuthority::ExactDispatch
        || target.access_denied
        || target.data_constructor_shape.is_some()
        || target.signature.route.is_some()
        || target.signature.phantom_generic_arity != 0
        || arguments.is_empty()
        || arguments
            .iter()
            .any(|argument| matches!(argument, ApplicationArgument::DynamicLabel { .. } | ApplicationArgument::Expansion { .. }))
        || target
            .signature
            .parameters
            .iter()
            .any(|parameter| parameter.rest != telos_ast::ast::RestMode::None)
    {
        return None;
    }

    let callable = target.callable.as_ref()?;
    let generics = target.signature.generics.as_ref()?;
    if target.signature.return_type.ty().is_none() || generics.parameters.is_empty() || target.signature.parameters.is_empty() {
        return None;
    }

    let TypeData::Parameter(binder) = ctx.store.get(target.signature.return_type.ty()?) else {
        return None;
    };
    if !generics.parameters.contains(binder)
        || generics.parameters.iter().filter(|parameter| **parameter == *binder).count() != 1
        || ctx.store.type_parameter(*binder).kind != crate::types::id::KindId::TYPE
        || !matches!(&ctx.store.type_parameter(*binder).owner, TypeParameterOwner::Callable(owner) if owner == callable)
    {
        return None;
    }

    let specialization = ctx.peek_call_specialization(call_expression)?;
    if specialization.callable != *callable {
        return None;
    }
    let mut specialization_bindings = specialization.bindings.iter().filter(|(parameter, _)| *parameter == *binder);
    let (_, specialization_argument) = specialization_bindings.next()?;
    if specialization_bindings.next().is_some() {
        return None;
    }
    let StaticArgument::Term(specialized_type) = specialization_argument else {
        return None;
    };
    if ctx.store.kind_of(*specialized_type) != crate::types::id::KindId::TYPE || !ctx.store.is_proper_type(*specialized_type) {
        return None;
    }

    let mut carrier_formal = None;
    for (formal_index, formal) in target.signature.parameters.iter().enumerate() {
        let formal_type = formal.ty.ty()?;
        let shape = match ctx.store.get(formal_type) {
            TypeData::Parameter(parameter) if parameter == binder => Some(CheckedCaseCallCarrierShape::Direct),
            TypeData::Applied {
                origin,
                arguments: applied_arguments,
            } => {
                let [StaticArgument::Term(argument_type)] = applied_arguments.as_ref() else {
                    if ctx.store.contains_type_parameter(formal_type, *binder) {
                        return None;
                    }
                    continue;
                };
                if !matches!(ctx.store.get(*argument_type), TypeData::Parameter(parameter) if parameter == binder) {
                    if ctx.store.contains_type_parameter(formal_type, *binder) {
                        return None;
                    }
                    continue;
                }
                let TypeData::Nominal { declaration } = ctx.store.get(*origin) else {
                    return None;
                };
                let nominal_generics = ctx.declaration_generic_signature(declaration)?;
                let [nominal_parameter] = nominal_generics.parameters.as_ref() else {
                    return None;
                };
                if ctx.store.type_parameter(*nominal_parameter).kind != crate::types::id::KindId::TYPE
                    || ctx.store.type_parameter(*nominal_parameter).variance != crate::types::variance::Variance::Invariant
                {
                    return None;
                }
                Some(CheckedCaseCallCarrierShape::AppliedInvariantNominal { origin: *origin })
            }
            _ => {
                if ctx.store.contains_type_parameter(formal_type, *binder) {
                    return None;
                }
                None
            }
        };
        if let Some(shape) = shape {
            if carrier_formal.replace((formal_index, shape)).is_some() {
                return None;
            }
        }
    }
    let (carrier_formal_index, carrier_shape) = carrier_formal?;

    let plan = bind_static_arguments(arguments, &target.signature.parameters).ok()?;
    if plan.bindings.len() != arguments.len() || facts.len() != arguments.len() {
        return None;
    }
    let mut argument_bindings = Vec::with_capacity(facts.len());
    let mut seen_expressions = std::collections::BTreeSet::new();
    for (argument_index, (binding, fact)) in plan.bindings.iter().zip(&facts).enumerate() {
        if binding.argument_index != argument_index
            || binding.parameter_index >= target.signature.parameters.len()
            || fact.binding.argument_index != argument_index
            || fact.binding.formal_index != binding.parameter_index
            || fact.binding.argument_expression.owner != call_expression.owner
            || !seen_expressions.insert(fact.binding.argument_expression)
            || !fact.status.is_ready()
            || fact.causal_invalidity != CausalInvalidity::Clean
        {
            return None;
        }
        argument_bindings.push(fact.binding);
    }
    let carrier_facts = facts
        .iter()
        .filter(|fact| fact.binding.formal_index == carrier_formal_index)
        .collect::<Vec<_>>();
    let [carrier_fact] = carrier_facts.as_slice() else {
        return None;
    };
    carrier_fact.binding_read?;

    let actual_type = carrier_fact.knowledge.ty()?;
    let case_witness = ctx.active_case_witness.as_ref()?;
    if !case_witness.allows_call_transfer(call_expression, ctx.closure_capture_depth()) {
        return None;
    }
    let (match_expression, arm_index, case) = case_witness.transfer_subject(ctx.closure_capture_depth())?;
    if match_expression.owner != call_expression.owner {
        return None;
    }
    let rigid = match (carrier_shape, carrier_fact.local_type.as_ref()) {
        (CheckedCaseCallCarrierShape::Direct, Some(LocalType::Rigid(rigid))) => *rigid,
        (
            CheckedCaseCallCarrierShape::AppliedInvariantNominal { origin },
            Some(LocalType::Applied {
                origin: local_origin,
                arguments: local_arguments,
            }),
        ) if local_origin.as_ref() == &LocalType::Canonical(origin) => {
            let [LocalType::Rigid(rigid)] = local_arguments.as_ref() else {
                return None;
            };
            *rigid
        }
        _ => return None,
    };

    let (constructor_parameter, case_rigid) = case
        .local_rigids
        .iter()
        .find(|(_, case_rigid)| **case_rigid == rigid)
        .map(|(parameter, rigid)| (*parameter, *rigid))?;
    if case_rigid != rigid || ctx.store.type_parameter(constructor_parameter).kind != crate::types::id::KindId::TYPE {
        return None;
    }

    match (carrier_shape, ctx.store.get(actual_type), carrier_fact.local_type.as_ref()) {
        (CheckedCaseCallCarrierShape::Direct, TypeData::Parameter(actual_parameter), Some(LocalType::Rigid(actual_rigid))) => {
            if *actual_parameter != constructor_parameter || *actual_rigid != rigid || actual_type != *specialized_type {
                return None;
            }
        }
        (
            CheckedCaseCallCarrierShape::AppliedInvariantNominal { origin },
            TypeData::Applied {
                origin: actual_origin,
                arguments: actual_arguments,
            },
            Some(LocalType::Applied {
                arguments: local_arguments, ..
            }),
        ) if *actual_origin == origin => {
            let [StaticArgument::Term(actual_argument)] = actual_arguments.as_ref() else {
                return None;
            };
            let TypeData::Parameter(actual_parameter) = ctx.store.get(*actual_argument) else {
                return None;
            };
            let [LocalType::Rigid(actual_rigid)] = local_arguments.as_ref() else {
                return None;
            };
            if *actual_parameter != constructor_parameter || *actual_rigid != rigid || *actual_argument != *specialized_type {
                return None;
            }
        }
        _ => return None,
    }

    let expected_result_local_type = LocalType::Rigid(rigid);
    let inferred_result_local_type = opened_nominal_argument_result(ctx, &target.signature, arguments, local_types)
        .or_else(|| local_type_from_arguments(ctx, result_knowledge.ty(), local_types));
    if result_knowledge.ty() != Some(*specialized_type)
        || inferred_result_local_type.as_ref() != Some(&expected_result_local_type)
        || result_local_type != Some(&expected_result_local_type)
    {
        return None;
    }

    let transfer = CheckedCaseCallTransfer {
        target: callable.clone(),
        binder: *binder,
        match_expression,
        arm_index,
        variant: case.variant.clone(),
        constructor_parameter,
        argument_bindings: argument_bindings.into_boxed_slice(),
        carrier: carrier_fact.binding,
    };
    Some((transfer, expected_result_local_type))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ExactReturnOrigin {
    CallableSignature,
    ConstructorSemantics,
    NativeSignature,
    GenericInference,
}

fn exact_return_origin(kind: CallableSemanticKind) -> ExactReturnOrigin {
    match kind {
        CallableSemanticKind::Ordinary => ExactReturnOrigin::CallableSignature,
        CallableSemanticKind::Constructor => ExactReturnOrigin::ConstructorSemantics,
        CallableSemanticKind::Native => ExactReturnOrigin::NativeSignature,
    }
}

/// Promotes a complete callable return contract to call-site knowledge.
/// Unknown and dynamic contracts remain unknown/dynamic; only a concrete
/// exact-dispatch return receives established call-site status.
fn promote_exact_return(return_type: &TypeKnowledge, origin: ExactReturnOrigin, range: SourceRange) -> TypeKnowledge {
    match return_type {
        TypeKnowledge::Known(evidence) => TypeKnowledge::established(
            evidence.ty(),
            match origin {
                ExactReturnOrigin::CallableSignature => EvidenceOrigin::CallableSignature,
                ExactReturnOrigin::ConstructorSemantics => EvidenceOrigin::ConstructorSemantics,
                ExactReturnOrigin::NativeSignature => EvidenceOrigin::NativeSignature,
                ExactReturnOrigin::GenericInference => EvidenceOrigin::GenericInference,
            },
        )
        .with_range(range),
        other => other.clone().with_range(range),
    }
}

struct GenericApplicationDomains<'a> {
    declaration: Option<&'a GenericSignature>,
    callable: Option<&'a GenericSignature>,
}

impl<'a> GenericApplicationDomains<'a> {
    fn signatures(&self) -> impl Iterator<Item = &'a GenericSignature> + '_ {
        self.declaration.into_iter().chain(self.callable)
    }

    fn has_parameters(&self) -> bool {
        self.signatures().any(|signature| !signature.parameters.is_empty())
    }

    #[allow(dead_code)]
    fn has_record_row_parameters(&self, ctx: &CheckingContext<'_>) -> bool {
        self.signatures()
            .flat_map(|signature| signature.parameters.iter())
            .any(|parameter| ctx.store.type_parameter(*parameter).kind == crate::types::id::KindId::RECORD_ROW)
    }

    fn instantiate(
        &self,
        session: &mut InferenceSession,
        store: &TypeStore,
        frame: crate::checker::inference::InferenceFrameId,
        fixed_arguments: &std::collections::BTreeMap<TypeParameterId, crate::types::store::StaticArgument>,
    ) -> std::collections::HashMap<TypeParameterId, InferenceTerm> {
        let fixed = fixed_arguments.keys().copied().collect::<std::collections::HashSet<_>>();
        let mut result = std::collections::HashMap::new();
        for signature in self.signatures() {
            let instantiated = session.instantiate_generic_signature_in_frame_excluding(signature, store, frame, &fixed);
            result.extend(instantiated);
        }
        result
    }
}

fn apply_generic_callable_inner(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    signature: &CallableSignature,
    premise: &CallPremise,
    domains: GenericApplicationDomains<'_>,
    fixed_arguments: &std::collections::BTreeMap<TypeParameterId, crate::types::store::StaticArgument>,
    args: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
) -> TypeKnowledge {
    if !domains.has_parameters() {
        return promote_exact_return(&signature.return_type, exact_return_origin(signature.kind), call_range);
    }

    let (context, root_frame, owns_context) = match expected {
        ExpectedType::Inference { context, .. } => {
            let Some(parent) = ctx.current_inference_frame(*context) else {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
                return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
            };
            let Some(frame) = ctx.begin_inference_frame(*context, parent) else {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
                return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
            };
            (*context, frame, false)
        }
        _ => {
            let (context, frame) = ctx.create_inference_context();
            (context, frame, true)
        }
    };
    let owner = super::sequence_publication::PublicationOwner(context, root_frame);
    if let Some(expression) = ctx.current_expression_id() {
        ctx.call_publication_owners.entry(expression).or_default().push((owner, owns_context));
        ctx.record_sequence_dependencies(&[owner].into_iter().collect());
    }
    ctx.push_inference_frame(context, root_frame);
    let result = apply_generic_callable_in_context(
        ctx,
        target,
        signature,
        premise,
        domains,
        fixed_arguments,
        args,
        expected,
        call_range,
        context,
        root_frame,
    );
    ctx.pop_inference_frame(context, root_frame);
    if let Some(session) = ctx.inference_session(context) {
        session.borrow_mut().close_frame(root_frame);
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn apply_generic_callable_in_context(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    signature: &CallableSignature,
    premise: &CallPremise,
    domains: GenericApplicationDomains<'_>,
    fixed_arguments: &std::collections::BTreeMap<TypeParameterId, crate::types::store::StaticArgument>,
    args: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
    context: crate::checker::inference::InferenceContextId,
    frame: crate::checker::inference::InferenceFrameId,
) -> TypeKnowledge {
    let Some(session_handle) = ctx.inference_session(context) else {
        ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
        return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
    };

    let callable = target.callable.clone();
    let publication_owner = super::sequence_publication::PublicationOwner(context, frame);
    let has_unfixed_row_generics = domains
        .signatures()
        .flat_map(|signature| signature.parameters.iter().copied())
        .any(|parameter| ctx.store.type_parameter(parameter).kind == KindId::RECORD_ROW && !fixed_arguments.contains_key(&parameter));
    let has_row_generics = has_unfixed_row_generics || !session_handle.borrow().row_parameter_terms_for_frame(frame).is_empty();
    let domain_signatures = domains.signatures().collect::<Vec<_>>();
    let mut var_map = domains.instantiate(&mut session_handle.borrow_mut(), ctx.store, frame, fixed_arguments);
    let mut signature_var_map = var_map.clone();
    for (&parameter, &argument) in fixed_arguments {
        if let crate::types::store::StaticArgument::Term(ty) = argument {
            var_map.insert(parameter, InferenceTerm::Canonical(ty));
            // Parameters already substituted into `signature` by receiver
            // specialization or explicit callable type arguments must not be
            // substituted a second time when lifting `signature`: any remaining
            // occurrence of the same TypeParameterId belongs to an enclosing
            // caller scope (e.g. calling a method on `Rule<S, Pair<T, U>>`
            // inside `Rule<S, T>`).
            let already_specialized_in_signature = target
                .specialization
                .as_ref()
                .is_some_and(|specialization| specialization.environment.argument(parameter).is_some())
                || domains.callable.is_some_and(|generics| generics.parameters.contains(&parameter));
            if !already_specialized_in_signature {
                signature_var_map.insert(parameter, InferenceTerm::Canonical(ty));
            }
        }
    }
    let mut row_session = has_row_generics
        .then(|| GenericApplicationSession::new_for_query_context(&domain_signatures, ctx.store, session_handle.clone(), frame, &var_map, fixed_arguments));
    if let Some(rows) = row_session.as_mut() {
        for parameter in signature.parameters.iter() {
            if let Some(ty) = parameter.ty.ty() {
                if let Err(failure) = rows.constrain_signature_type_lacks(ty, ctx.store) {
                    record_row_constraint_failure(ctx, failure, call_range);
                }
            }
        }
        if let Some(ty) = signature.return_type.ty() {
            if let Err(failure) = rows.constrain_signature_type_lacks(ty, ctx.store) {
                record_row_constraint_failure(ctx, failure, call_range);
            }
        }
    }
    let Some(call_id) = ctx.current_expression_id() else {
        ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
        return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
    };
    let capture_case_call_arguments = target.authority == CallTargetAuthority::ExactDispatch
        && target.callable.is_some()
        && target.data_constructor_shape.is_none()
        && ctx
            .active_case_witness
            .as_ref()
            .is_some_and(|case| case.allows_call_transfer(call_id, ctx.closure_capture_depth()));
    let mut checked_case_call_argument_facts = Vec::new();
    let return_term = signature.return_type.ty().map(|return_type| {
        row_session.as_ref().map_or_else(
            || session_handle.borrow().type_id_to_inference(return_type, &signature_var_map, ctx.store),
            |rows| {
                session_handle
                    .borrow()
                    .type_id_to_inference_with_rows(return_type, &signature_var_map, &rows.row_terms(), ctx.store)
            },
        )
    });
    let fixed_return = return_term.as_ref().and_then(|term| {
        (!session_handle.borrow().term_has_variables(term)
            && !term_has_row_variables(term)
            && signature.return_type.ty().is_some_and(|ty| ctx.store.is_proper_type(ty)))
        .then(|| promote_exact_return(&signature.return_type, ExactReturnOrigin::GenericInference, call_range))
    });

    // Seed contextual result evidence before checking data-constructor
    // arguments. A generic variant's result parameters are invariant: the
    // expected result must select those parameters before payload arguments
    // contribute lower bounds (for example, `Result<Unit, Base> =
    // Result::Error(Derived())`). The same early ordering is needed when
    // the selected result parameter is callable, so an unannotated closure
    // receives its parameter and return expectations before it is analyzed.
    // An unannotated block argument needs the same ordering even when the
    // result carries no callable payload (`Rule<Text, T>(|cursor| ...)`):
    // otherwise its parameters bind untyped, and sends through them lose the
    // conformance evidence their callees' `where` clauses require.
    // A bracket literal needs it when the result names a sequence family:
    // TDR-0091 lets an expected family select the literal's family, and without
    // the seed `keep([1])` against `List<Int>` defaults to Array and conflicts.
    let expected_result_seeded = if row_session.is_none() {
        let is_variant_constructor = target
            .target
            .as_ref()
            .is_some_and(|target| matches!(target, crate::identity::InvocationTargetId::VariantConstructor(_)));
        if let (Some(return_term), Some(expected_ty)) = (return_term.as_ref(), expected.ty())
            && (is_variant_constructor
                || target.data_constructor_shape.is_some()
                || expected_type_contains_callable_payload(ctx.store, expected_ty)
                || arguments_contain_contextual_block(args)
                || (arguments_contain_contextual_sequence(args) && ctx.is_sequence_family_type(expected_ty)))
        {
            let lexically_equivalent = session_handle.borrow().materialize(return_term, ctx.store).ok().is_some_and(|return_ty| {
                ctx.effective_generic_evidence()
                    .are_types_equivalent(ctx.store, return_ty, expected_ty)
                    .is_proven()
            });
            if !lexically_equivalent {
                let expected_term = InferenceTerm::Canonical(expected_ty);
                let term_to_constrain = session_handle.borrow().term_for_expected(return_term);
                session_handle.borrow_mut().add_constraint(
                    InferenceRelation::Subtype(term_to_constrain, expected_term),
                    ConstraintOrigin::ExpectedResult { expression: call_id },
                    None,
                );
                let _ = ctx
                    .inference_session(context)
                    .map(|session| ctx.solve_inference_in_frame(&mut session.borrow_mut(), frame));
            }
            true
        } else {
            false
        }
    } else {
        false
    };

    let argument_roles = match target.data_constructor_shape.as_ref() {
        Some(adapter) => adapter.bind_arguments(args, signature.parameters.len(), ctx.store),
        None => bind_static_arguments(args, &signature.parameters).map(|plan| {
            let mut roles = vec![None; args.len()];
            for binding in plan.bindings {
                roles[binding.argument_index] = Some(DataConstructorArgumentRole::Fixed {
                    parameter_index: binding.parameter_index,
                });
            }
            roles
        }),
    };
    let argument_roles = match argument_roles {
        Ok(roles) => roles,
        Err(failures) => {
            emit_shape_failures(ctx, &failures, call_range, None, &signature.parameters);
            for argument in args.iter().copied() {
                let typed = analyze_application_argument(ctx, argument, &ExpectedType::None);
                record_generic_argument_capture(ctx, &typed);
            }
            return fixed_return.unwrap_or(TypeKnowledge::Unknown(UnknownReason::InferenceBlocked));
        }
    };
    let mut expansion_terms = DataConstructorExpansionTerms {
        complete: true,
        ..DataConstructorExpansionTerms::default()
    };
    if let Some(adapter) = target.data_constructor_shape.as_ref() {
        if let Some(expansion) = adapter.expansion() {
            expansion_terms.parameter = data_expansion_parameter(expansion, adapter.shape, ctx.store);
            expansion_terms.complete = expansion_terms.parameter.is_some();
        } else {
            expansion_terms.complete = false;
        }
    }

    let mandatory_start = session_handle.borrow().constraint_count();
    for generic_sig in domains.signatures() {
        let generic_callable = match &generic_sig.owner {
            TypeParameterOwner::Callable(callable) => callable.clone(),
            TypeParameterOwner::Declaration(declaration) => crate::identity::CallableId::new(declaration.clone(), signature.selector.clone(), ctx.current_side),
            TypeParameterOwner::Impl(impl_id) => {
                let dummy_decl = crate::identity::DeclarationId::new(impl_id.module.clone(), "_".into());
                crate::identity::CallableId::new(dummy_decl, signature.selector.clone(), ctx.current_side)
            }
        };
        for (constraint_index, constraint) in generic_sig.constraints.iter().enumerate() {
            let relation = match constraint {
                GenericConstraint::Subtype { lower, upper } => {
                    let lower = session_handle.borrow().type_term_to_inference(lower, &var_map, ctx.store);
                    let upper = session_handle.borrow().type_term_to_inference(upper, &var_map, ctx.store);
                    match (lower, upper) {
                        (Ok(lower), Ok(upper)) => InferenceRelation::Subtype(lower, upper),
                        _ => {
                            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
                            return fixed_return.unwrap_or(TypeKnowledge::Unknown(UnknownReason::InferenceBlocked));
                        }
                    }
                }
                GenericConstraint::Equivalent { left, right } => {
                    let left = session_handle.borrow().type_term_to_inference(left, &var_map, ctx.store);
                    let right = session_handle.borrow().type_term_to_inference(right, &var_map, ctx.store);
                    match (left, right) {
                        (Ok(left), Ok(right)) => InferenceRelation::Equivalent(left, right),
                        _ => {
                            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
                            return fixed_return.unwrap_or(TypeKnowledge::Unknown(UnknownReason::InferenceBlocked));
                        }
                    }
                }
                GenericConstraint::Conforms { .. } => {
                    continue;
                }
            };
            session_handle.borrow_mut().add_constraint(
                relation,
                ConstraintOrigin::GenericWhere {
                    callable: generic_callable.clone(),
                    constraint_index: constraint_index as u16,
                },
                None,
            );
        }
    }

    // PROXY-S-SELECT-ONCE: ordinary Proxy creation selects its source
    // protocol before argument lower bounds or handler conformances can affect
    // inference. Explicit S is already fixed in `var_map`; otherwise a
    // concrete contextual protocol selects S, and synthesis mode defaults to
    // the creator-view `T::Surface`. The subsequent `T <: S` and
    // `I |= Intercept<S>` obligations only validate that frozen choice.
    if row_session.is_none()
        && let Some(proxy_callable) = target.callable.as_ref()
        && let Some(source_index) = crate::core_surface::proxy_of_surface_parameter(proxy_callable)
        && let Some(target_index) = crate::core_surface::proxy_of_target_parameter(proxy_callable)
    {
        let source_parameter = var_map.keys().copied().find(|parameter| {
            let data = ctx.store.type_parameter(*parameter);
            data.index == source_index && matches!(&data.owner, TypeParameterOwner::Callable(owner) if owner == proxy_callable)
        });
        let target_parameter = var_map.keys().copied().find(|parameter| {
            let data = ctx.store.type_parameter(*parameter);
            data.index == target_index && matches!(&data.owner, TypeParameterOwner::Callable(owner) if owner == proxy_callable)
        });
        if let (Some(source_parameter), Some(target_parameter)) = (source_parameter, target_parameter)
            && !fixed_arguments.contains_key(&source_parameter)
        {
            let contextual_surface = expected.ty().filter(|ty| {
                if crate::types::projection::is_protocol_form(ctx.store, *ty) {
                    return true;
                }
                // A rigid generic expected type is also a protocol context when
                // lexical evidence proves it conforms to the canonical
                // Protocol capability. This is the generic-wrapper form of
                // PROXY-S-INFERENCE-ORDER: a return S with S |= Protocol must
                // select S before target inference can default to T::Surface.
                let expected_term = TypeTerm::Canonical(*ty);
                let protocol = crate::core_surface::DispatchUniverseIds::new().protocol;
                let evidence = ctx.effective_generic_evidence();
                evidence.conformances().keys().any(|key| {
                    key.trait_ref.declaration == protocol && (key.subject == expected_term || evidence.are_equivalent(&key.subject, &expected_term).is_proven())
                })
            });
            let (selected_surface, origin) = if let Some(expected_ty) = contextual_surface {
                (InferenceTerm::Canonical(expected_ty), ConstraintOrigin::ExpectedResult { expression: call_id })
            } else {
                let target_form = ctx.store.parameter_form(target_parameter);
                let default_surface = ctx.store.type_member_projection(
                    crate::types::type_member::TypeLevelProjection {
                        subject: crate::types::type_member::ProjectionSubject::Type(target_form),
                        selector: crate::types::type_member::TypeMemberSelector::named("Surface"),
                        arguments: Box::new([]),
                        source_declaration: None,
                        viewer: Some(ctx.current_module.clone()),
                    },
                    KindId::TYPE,
                );
                (
                    session_handle.borrow().type_id_to_inference(default_surface, &var_map, ctx.store),
                    ConstraintOrigin::Explicit,
                )
            };
            if let Some(source_term) = var_map.get(&source_parameter).cloned() {
                session_handle
                    .borrow_mut()
                    .add_constraint(InferenceRelation::Equivalent(source_term, selected_surface), origin, None);
            }
        }
    }

    let mandatory_constraints = mandatory_start..session_handle.borrow().constraint_count();
    let mut lane_args_by_param: Vec<Vec<(usize, ApplicationArgument<'_>, TypedExpression)>> = vec![Vec::new(); signature.parameters.len()];
    let mut propagation_failure = None;
    let mut coercion_candidates = Vec::new();

    for (argument_index, argument) in args.iter().copied().enumerate() {
        let Some(role) = argument_roles.get(argument_index).cloned().flatten() else {
            continue;
        };
        let parameter_index = match role.clone() {
            DataConstructorArgumentRole::Fixed { parameter_index } => parameter_index,
            _ => {
                let argument_typed = analyze_application_argument(ctx, argument, &ExpectedType::None);
                record_generic_argument_capture(ctx, &argument_typed);
                let (expansion_parameter, record_field) = match &role {
                    DataConstructorArgumentRole::PositionalPack { parameter } | DataConstructorArgumentRole::LabeledPack { parameter, .. } => {
                        (Some(*parameter), false)
                    }
                    DataConstructorArgumentRole::RecordField { parameter, .. } => (Some(*parameter), true),
                    DataConstructorArgumentRole::Expansion { parameter, .. } => (
                        Some(*parameter),
                        target.data_constructor_shape.as_ref().is_some_and(|a| a.shape == DataShape::Record),
                    ),
                    DataConstructorArgumentRole::Fixed { .. } => (None, false),
                };
                if record_field
                    && let Some(parameter) = expansion_parameter
                    && let Some(rows) = row_session.as_mut()
                {
                    rows.record_record_row_expansion_premise(parameter, &argument_typed.knowledge);
                }
                let expansion_premise_index = if let Some(parameter) = expansion_parameter {
                    expansion_terms.premises.push(DataConstructorExpansionPremise {
                        parameter,
                        argument: argument.range(),
                        knowledge: argument_typed.knowledge.clone(),
                        explanation: argument_typed.expression_id.and_then(|id| ctx.explanation_for_expression(id)),
                        record_field,
                        proof_term: None,
                    });
                    Some(expansion_terms.premises.len() - 1)
                } else {
                    None
                };
                let symbolic_argument = argument_typed
                    .symbolic_result
                    .as_ref()
                    .filter(|result| result.context == context)
                    .map(|result| session_handle.borrow().term_for_expected(&result.term));
                let inferred_term = symbolic_argument.or_else(|| {
                    let ty = argument_typed.knowledge.ty()?;
                    let in_scope = |param, decl: &crate::identity::DeclarationId| ctx.is_declaration_type_parameter_in_scope(param, decl);
                    Some(row_session.as_ref().map_or_else(
                        || {
                            session_handle
                                .borrow_mut()
                                .type_id_to_inference_for_argument(ty, frame, &std::collections::HashMap::new(), &in_scope, ctx.store)
                        },
                        |rows| {
                            session_handle.borrow_mut().type_id_to_inference_for_argument_with_rows(
                                ty,
                                frame,
                                &std::collections::HashMap::new(),
                                &rows.row_terms(),
                                &in_scope,
                                ctx.store,
                            )
                        },
                    ))
                });
                if let DataConstructorArgumentRole::Expansion { parameter, mode } = role {
                    let extracted = argument_typed.knowledge.ty().and_then(|ty| extract_pack_expansion_elements(ctx.store, ty));
                    if let Some((pos_types, lab_types)) = extracted {
                        if let Some(index) = expansion_premise_index {
                            expansion_terms.premises[index].proof_term = inferred_term;
                        }
                        expansion_terms.parameter = Some(parameter);
                        let include_pos = matches!(mode, telos_ast::ast::ExpansionMode::Positional | telos_ast::ast::ExpansionMode::Complete);
                        let include_lab = matches!(mode, telos_ast::ast::ExpansionMode::Labeled | telos_ast::ast::ExpansionMode::Complete);
                        if include_pos {
                            for pos_ty in pos_types {
                                let in_scope = |param, decl: &crate::identity::DeclarationId| ctx.is_declaration_type_parameter_in_scope(param, decl);
                                let term = row_session.as_ref().map_or_else(
                                    || {
                                        session_handle.borrow_mut().type_id_to_inference_for_argument(
                                            pos_ty,
                                            frame,
                                            &std::collections::HashMap::new(),
                                            &in_scope,
                                            ctx.store,
                                        )
                                    },
                                    |rows| {
                                        session_handle.borrow_mut().type_id_to_inference_for_argument_with_rows(
                                            pos_ty,
                                            frame,
                                            &std::collections::HashMap::new(),
                                            &rows.row_terms(),
                                            &in_scope,
                                            ctx.store,
                                        )
                                    },
                                );
                                expansion_terms.positional.push(term);
                            }
                        }
                        if include_lab {
                            for (label, lab_ty) in lab_types {
                                let in_scope = |param, decl: &crate::identity::DeclarationId| ctx.is_declaration_type_parameter_in_scope(param, decl);
                                let term = row_session.as_ref().map_or_else(
                                    || {
                                        session_handle.borrow_mut().type_id_to_inference_for_argument(
                                            lab_ty,
                                            frame,
                                            &std::collections::HashMap::new(),
                                            &in_scope,
                                            ctx.store,
                                        )
                                    },
                                    |rows| {
                                        session_handle.borrow_mut().type_id_to_inference_for_argument_with_rows(
                                            lab_ty,
                                            frame,
                                            &std::collections::HashMap::new(),
                                            &rows.row_terms(),
                                            &in_scope,
                                            ctx.store,
                                        )
                                    },
                                );
                                if record_field {
                                    expansion_terms.fields.push(crate::checker::row_inference::InferenceRecordField {
                                        key: crate::field_key::FieldKey::symbol(label),
                                        term,
                                    });
                                } else {
                                    expansion_terms
                                        .labeled
                                        .push(crate::checker::inference::InferenceLabeledTypePackElement { label, term });
                                }
                            }
                        }
                    } else {
                        expansion_terms.complete = false;
                        match &argument_typed.knowledge {
                            TypeKnowledge::Unknown(reason) if argument_typed.symbolic_result.is_none() => {
                                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())));
                            }
                            TypeKnowledge::Dynamic(reason) => ctx.record_call_status(AnalysisStatus::DynamicBoundary(reason.clone())),
                            _ => {}
                        }
                    }
                    if argument_index + 1 < args.len() {
                        retain_terminal_inference_prefix_failure(ctx, context, &mut propagation_failure);
                    }
                    continue;
                }
                if let Some(term) = inferred_term {
                    if let Some(index) = expansion_premise_index {
                        expansion_terms.premises[index].proof_term = Some(term.clone());
                    }
                    match role {
                        DataConstructorArgumentRole::PositionalPack { parameter } => {
                            expansion_terms.parameter = Some(parameter);
                            expansion_terms.positional.push(term);
                        }
                        DataConstructorArgumentRole::LabeledPack { parameter, label } => {
                            expansion_terms.parameter = Some(parameter);
                            expansion_terms
                                .labeled
                                .push(crate::checker::inference::InferenceLabeledTypePackElement { label, term });
                        }
                        DataConstructorArgumentRole::RecordField { parameter, label } => {
                            expansion_terms.parameter = Some(parameter);
                            expansion_terms.fields.push(crate::checker::row_inference::InferenceRecordField {
                                key: crate::field_key::FieldKey::symbol(label),
                                term,
                            });
                        }
                        DataConstructorArgumentRole::Fixed { .. } | DataConstructorArgumentRole::Expansion { .. } => unreachable!(),
                    }
                } else {
                    expansion_terms.complete = false;
                    match &argument_typed.knowledge {
                        TypeKnowledge::Unknown(reason) if argument_typed.symbolic_result.is_none() => {
                            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())));
                        }
                        TypeKnowledge::Dynamic(reason) => ctx.record_call_status(AnalysisStatus::DynamicBoundary(reason.clone())),
                        TypeKnowledge::Known(_) | TypeKnowledge::Unknown(_) => {}
                    }
                }

                if argument_index + 1 < args.len() {
                    retain_terminal_inference_prefix_failure(ctx, context, &mut propagation_failure);
                }
                continue;
            }
        };
        let contribution = parameter_for_contribution(ctx, &signature.parameters[parameter_index], argument);
        let parameter = contribution.as_ref();
        if target.data_constructor_shape.is_none() {
            if let CallableParameterContract::Rest { mode: _, contract } = &parameter.contract {
                match contract {
                    RestValueContractKnowledge::Lane(_) => {
                        let typed = analyze_application_argument(ctx, argument, &ExpectedType::None);
                        record_generic_argument_capture(ctx, &typed);
                        lane_args_by_param[parameter_index].push((argument_index, argument, typed));
                        if argument_index + 1 < args.len() {
                            retain_terminal_inference_prefix_failure(ctx, context, &mut propagation_failure);
                        }
                        continue;
                    }
                    RestValueContractKnowledge::Unconstrained => {
                        let typed = analyze_application_argument(ctx, argument, &ExpectedType::None);
                        record_generic_argument_capture(ctx, &typed);
                        if argument_index + 1 < args.len() {
                            retain_terminal_inference_prefix_failure(ctx, context, &mut propagation_failure);
                        }
                        continue;
                    }
                    RestValueContractKnowledge::Element(_) => {}
                    RestValueContractKnowledge::Invalid(reason) => {
                        let typed = analyze_application_argument(ctx, argument, &ExpectedType::None);
                        record_generic_argument_capture(ctx, &typed);
                        ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())));
                        continue;
                    }
                }
            }
        }
        let Some(parameter_ty) = parameter.ty.ty() else {
            let typed = analyze_application_argument(ctx, argument, &ExpectedType::None);
            record_generic_argument_capture(ctx, &typed);
            if matches!(typed.knowledge, TypeKnowledge::Dynamic(_)) || matches!(parameter.ty, TypeKnowledge::Dynamic(_)) {
                reject_dynamic_proxy_target(ctx, callable.as_ref(), parameter_index, call_range);
            }
            // An untyped formal contributes no static constraint. The argument
            // is still analyzed without an expectation, and its own status is
            // preserved by `record_generic_argument_capture` above.
            continue;
        };
        let parameter_term = row_session.as_ref().map_or_else(
            || session_handle.borrow().type_id_to_inference(parameter_ty, &signature_var_map, ctx.store),
            |rows| {
                session_handle
                    .borrow()
                    .type_id_to_inference_with_rows(parameter_ty, &signature_var_map, &rows.row_terms(), ctx.store)
            },
        );
        let expected_term = session_handle.borrow().term_for_expected(&parameter_term);
        let argument_expected = session_handle.borrow().materialize_for_expected(&expected_term, ctx.store).map_or_else(
            || ExpectedType::inference_from(context, expected_term, ExpectationOrigin::GenericArgument),
            |ty| ExpectedType::proper_from(ty, ExpectationOrigin::GenericArgument),
        );
        let row_constraint_owned_by_application = row_session.is_some()
            && matches!(&parameter_term, InferenceTerm::Record(record)
                if matches!(record.tail, super::row_inference::InferenceRecordTail::Var(_)));
        let argument_typed =
            analyze_application_argument_owned(ctx, argument, &argument_expected, Some(publication_owner), row_constraint_owned_by_application);
        record_generic_argument_capture(ctx, &argument_typed);
        if capture_case_call_arguments && let Some(argument_expression) = argument_typed.expression_id {
            checked_case_call_argument_facts.push(super::context::CheckedCaseCallArgumentFact {
                binding: crate::checker::analysis::CheckedCaseCallArgumentBinding {
                    argument_expression,
                    argument_index,
                    formal_index: parameter_index,
                },
                knowledge: argument_typed.knowledge.clone(),
                local_type: argument_typed.local_type.clone(),
                status: argument_typed.status.clone(),
                causal_invalidity: argument_typed.causal_invalidity,
                binding_read: argument_typed.binding_read,
            });
        }
        let explanation = argument_typed.expression_id.and_then(|id| ctx.explanation_for_expression(id));
        let origin = argument_typed
            .expression_id
            .map(|argument_id| ConstraintOrigin::Argument {
                call: call_id,
                argument: argument_id,
                parameter_index: parameter_index as u16,
            })
            .unwrap_or(ConstraintOrigin::Explicit);
        let symbolic_argument = argument_typed
            .symbolic_result
            .as_ref()
            .filter(|result| result.context == context)
            .map(|result| result.term.clone());
        if symbolic_argument.is_none() {
            session_handle
                .borrow_mut()
                .record_required_premise(&parameter_term, origin.clone(), &argument_typed.knowledge, explanation);
        }
        let mut stable_constraint_explanation = explanation;
        if let Some(argument_ty) = argument_typed.knowledge.ty() {
            for parameter in session_handle.borrow().projected_parameters_for_term(ctx.store, &parameter_term, &var_map) {
                let constraint = ctx.record_derivation(
                    crate::explain::ExplanationStep::GenericConstraint {
                        parameter,
                        origin: crate::explain::GenericConstraintOrigin::Argument {
                            parameter_index: parameter_index as u16,
                        },
                        relation: crate::explain::GenericConstraintRelation::SupertypeOf(argument_ty),
                    },
                    crate::explain::DerivationRule::GenericConstraint,
                    argument_typed.knowledge.status().unwrap_or(EvidenceStatus::Assumed),
                    argument_typed.knowledge.origin().unwrap_or(EvidenceOrigin::GenericInference),
                    vec![crate::explain::EvidenceRef::TypeId(argument_ty)],
                    explanation.into_iter().collect(),
                );
                stable_constraint_explanation = Some(constraint);
                ctx.record_call_dependency(CausalInvalidity::Clean, Some(constraint));
            }
        }
        if let Some(symbolic_argument) = symbolic_argument {
            let symbolic_argument = session_handle.borrow().term_for_expected(&symbolic_argument);
            session_handle.borrow_mut().add_constraint_with_support(
                InferenceRelation::Subtype(symbolic_argument, parameter_term.clone()),
                origin.clone(),
                stable_constraint_explanation,
                InferenceSupport::Assumed,
            );
        }
        let mut row_argument_constrained = false;
        match &argument_typed.knowledge {
            TypeKnowledge::Known(evidence) => {
                if let Some(support) = inference_support(&argument_typed.knowledge) {
                    // Actual argument types belong to caller scope. Keep their
                    // canonical generic parameters rigid; only the callable's
                    // signature terms use this invocation's fresh variables.
                    if let (Some(rows), InferenceTerm::Record(formal_record)) = (row_session.as_mut(), &parameter_term) {
                        match rows.constrain_known_record_argument(evidence.ty(), formal_record, ctx.store) {
                            Ok(Some(field_constraints)) => {
                                row_argument_constrained = true;
                                rows.record_known_record_argument_premise(formal_record, &argument_typed.knowledge);
                                for (actual_field, formal_field) in field_constraints {
                                    session_handle.borrow_mut().add_constraint_with_support(
                                        InferenceRelation::Subtype(actual_field, formal_field),
                                        origin.clone(),
                                        stable_constraint_explanation,
                                        support,
                                    );
                                }
                            }
                            Ok(None) => {}
                            Err(failure) => {
                                row_argument_constrained = true;
                                record_row_constraint_failure(ctx, failure, call_range);
                            }
                        }
                    }
                    if !row_argument_constrained {
                        let in_scope = |param, decl: &crate::identity::DeclarationId| ctx.is_declaration_type_parameter_in_scope(param, decl);
                        let row_terms = row_session.as_ref().map(|rows| rows.row_terms());
                        let argument_term = row_terms.as_ref().map_or_else(
                            || {
                                session_handle.borrow_mut().type_id_to_inference_for_argument(
                                    evidence.ty(),
                                    frame,
                                    &std::collections::HashMap::new(),
                                    &in_scope,
                                    ctx.store,
                                )
                            },
                            |row_terms| {
                                session_handle.borrow_mut().type_id_to_inference_for_argument_with_rows(
                                    evidence.ty(),
                                    frame,
                                    &std::collections::HashMap::new(),
                                    row_terms,
                                    &in_scope,
                                    ctx.store,
                                )
                            },
                        );
                        let argument_term =
                            if argument_typed.fresh_exact_case && !super::typed_expr::expected_preserves_exact_case(ctx.store, &argument_expected) {
                                match argument_term {
                                    InferenceTerm::ExactCase { enum_type, .. } => *enum_type,
                                    InferenceTerm::Canonical(ty) => InferenceTerm::Canonical(super::typed_expr::widen_exact_case_type(ctx.store, ty)),
                                    other => other,
                                }
                            } else {
                                argument_term
                            };
                        // A generic formal can become an existential only once
                        // the call is solved. Keep the argument's own span for
                        // lowering, excluding synthetic arguments without a site.
                        if let Some(source) = argument.checked_source_expression()
                            && (matches!(parameter_term, InferenceTerm::Var(_))
                                || matches!(parameter_term, InferenceTerm::Canonical(ty) if matches!(ctx.store.get(ty), TypeData::Existential { .. })))
                        {
                            coercion_candidates.push((evidence.ty(), parameter_term.clone(), source.range()));
                        }
                        session_handle.borrow_mut().add_constraint_with_support(
                            InferenceRelation::Subtype(argument_term, parameter_term),
                            origin,
                            stable_constraint_explanation,
                            support,
                        );
                    }
                }
            }
            TypeKnowledge::Unknown(reason) => {
                if argument_typed.symbolic_result.is_none() {
                    ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())));
                }
            }
            TypeKnowledge::Dynamic(_) if reject_dynamic_proxy_target(ctx, callable.as_ref(), parameter_index, call_range) => {}
            TypeKnowledge::Dynamic(reason) => {
                let has_conformance_bound = domains
                    .signatures()
                    .any(|sig| sig.constraints.iter().any(|c| matches!(c, GenericConstraint::Conforms { .. })));
                if has_conformance_bound {
                    let diagnostic = SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::GenericConstraintUnsatisfied,
                        "generic constraint unsatisfied: dynamic value does not satisfy static trait conformance bound",
                        call_range,
                    );
                    if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                        ctx.record_call_status(AnalysisStatus::Invalid(cause));
                    }
                } else {
                    ctx.record_call_status(AnalysisStatus::DynamicBoundary(reason.clone()));
                }
            }
        }

        // Solve the prefix before analyzing the next argument. The single
        // session is retained; only its established substitutions are exposed
        // as contextual expectations to later arguments such as closures.
        if argument_index + 1 < args.len() {
            retain_terminal_inference_prefix_failure(ctx, context, &mut propagation_failure);
        }
    }

    if target.data_constructor_shape.is_none() {
        for (param_idx, parameter) in signature.parameters.iter().enumerate() {
            if let CallableParameterContract::Rest {
                mode,
                contract: RestValueContractKnowledge::Lane(lane_id),
            } = &parameter.contract
            {
                let lane_args = &lane_args_by_param[param_idx];
                let origin = ConstraintOrigin::RestLane {
                    call: call_id,
                    parameter_index: param_idx as u16,
                };
                // A whole-pack lane (`***xs: ***A`, `A` a proper Pack-typed term) that is
                // concrete after receiver specialization projects to an ordinary lane.
                // An abstract one relates the captured Pack type to `A` directly.
                let lane_id = if ctx.store.is_whole_pack_lane(*lane_id) {
                    if whole_pack_forwarded_argument(lane_args, *mode).is_some() {
                        let pack_term = session_handle.borrow().type_id_to_inference(*lane_id, &signature_var_map, ctx.store);
                        apply_whole_pack_lane(ctx, lane_args, pack_term, *mode, origin, context, &session_handle);
                        continue;
                    }
                    match project_lane(ctx.store, *lane_id, *mode) {
                        Ok(projected) => projected,
                        Err(_) => {
                            let pack_term = session_handle.borrow().type_id_to_inference(*lane_id, &signature_var_map, ctx.store);
                            apply_whole_pack_lane(ctx, lane_args, pack_term, *mode, origin, context, &session_handle);
                            continue;
                        }
                    }
                } else {
                    *lane_id
                };
                let lane_id = &lane_id;
                let lane_param_term = session_handle.borrow().type_id_to_inference(*lane_id, &signature_var_map, ctx.store);
                let whole_lane_variable =
                    matches!(&lane_param_term, InferenceTerm::Var(variable) if session_handle.borrow().variable_has_kind(*variable, lane_kind(*mode)));
                if whole_lane_variable {
                    let has_expansion = lane_args
                        .iter()
                        .any(|(_, argument, _)| matches!(argument, ApplicationArgument::Expansion { .. }));
                    let captured_lane_term = if has_expansion {
                        let captured = expanded_kinded_lane_term(ctx, lane_args, *mode, context, &session_handle);
                        if captured.is_none() {
                            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(
                                UnknownReason::InferenceBlocked,
                            )));
                        }
                        captured
                    } else {
                        match mode {
                            RestMode::Positional => {
                                let mut pos_terms = Vec::with_capacity(lane_args.len());
                                let mut ready = true;
                                for (_, _, typed) in lane_args {
                                    if let Some(term) = lane_argument_term(ctx, typed, context, &session_handle) {
                                        pos_terms.push(term);
                                    } else {
                                        ready = false;
                                    }
                                }
                                ready.then(|| InferenceTerm::TypePack(pos_terms.into_boxed_slice()))
                            }
                            RestMode::Labeled => {
                                let mut lab_terms = Vec::with_capacity(lane_args.len());
                                let mut ready = true;
                                for (_, arg, typed) in lane_args {
                                    if let Some(term) = lane_argument_term(ctx, typed, context, &session_handle) {
                                        let label = arg.label().unwrap_or("").into();
                                        lab_terms.push(InferenceLabeledTypePackElement { label, term });
                                    } else {
                                        ready = false;
                                    }
                                }
                                ready.then(|| InferenceTerm::LabeledTypePack(lab_terms.into_boxed_slice()))
                            }
                            RestMode::Complete => {
                                let mut pos_terms = Vec::new();
                                let mut lab_terms = Vec::new();
                                let mut ready = true;
                                for (_, arg, typed) in lane_args {
                                    if let Some(term) = lane_argument_term(ctx, typed, context, &session_handle) {
                                        if let Some(label) = arg.label() {
                                            lab_terms.push(InferenceLabeledTypePackElement { label: label.into(), term });
                                        } else {
                                            pos_terms.push(term);
                                        }
                                    } else {
                                        ready = false;
                                    }
                                }
                                ready.then(|| InferenceTerm::CompleteTypePack {
                                    positionals: Box::new(InferenceTerm::TypePack(pos_terms.into_boxed_slice())),
                                    labeled: Box::new(InferenceTerm::LabeledTypePack(lab_terms.into_boxed_slice())),
                                })
                            }
                            RestMode::None => unreachable!(),
                        }
                    };
                    let Some(captured_lane_term) = captured_lane_term else {
                        continue;
                    };
                    let mut session = session_handle.borrow_mut();
                    if lane_args.is_empty() {
                        let empty_lane_ty = match mode {
                            RestMode::Positional => ctx.store.type_pack(Box::default()).unwrap(),
                            RestMode::Labeled => ctx.store.labeled_type_pack(Box::default()).unwrap(),
                            RestMode::Complete => {
                                let p = ctx.store.type_pack(Box::default()).unwrap();
                                let l = ctx.store.labeled_type_pack(Box::default()).unwrap();
                                ctx.store.complete_type_pack(p, l).unwrap()
                            }
                            RestMode::None => unreachable!(),
                        };
                        session.record_required_premise(
                            &lane_param_term,
                            origin.clone(),
                            &TypeKnowledge::established(empty_lane_ty, EvidenceOrigin::GenericInference),
                            None,
                        );
                    } else {
                        for (_, _, typed) in lane_args {
                            let explanation = typed.expression_id.and_then(|id| ctx.explanation_for_expression(id));
                            session.record_required_premise(&lane_param_term, origin.clone(), &typed.knowledge, explanation);
                        }
                    }
                    session.add_constraint(InferenceRelation::Equivalent(captured_lane_term, lane_param_term), origin, None);
                } else {
                    let expected = lane_param_term.clone();
                    apply_structural_lane_conformance(ctx, lane_args, &expected, *mode, call_range, origin, context, &session_handle);
                }
            }
        }
    }

    if expansion_terms.complete
        && let Some(parameter) = expansion_terms.parameter
        && let Some(adapter) = target.data_constructor_shape.as_ref()
        && let Some(expansion) = adapter.expansion()
    {
        let parameter_data = ctx.store.type_parameter(parameter);
        let mode_matches = match expansion.mode {
            telos_ast::ast::ExpansionMode::Positional => {
                parameter_data.mode == crate::types::parameter::GenericParameterMode::PositionalPack
                    && parameter_data.kind == crate::types::id::KindId::TYPE_PACK
            }
            telos_ast::ast::ExpansionMode::Labeled if adapter.shape == DataShape::Record => {
                parameter_data.mode == crate::types::parameter::GenericParameterMode::LabeledPack && parameter_data.kind == crate::types::id::KindId::RECORD_ROW
            }
            telos_ast::ast::ExpansionMode::Labeled => {
                parameter_data.mode == crate::types::parameter::GenericParameterMode::LabeledPack
                    && parameter_data.kind == crate::types::id::KindId::LABELED_TYPE_PACK
            }
            telos_ast::ast::ExpansionMode::Complete => {
                parameter_data.mode == crate::types::parameter::GenericParameterMode::CompletePack
                    && parameter_data.kind == crate::types::id::KindId::COMPLETE_TYPE_PACK
            }
        };
        if !mode_matches {
            let diagnostic = SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::KindExpectedType,
                "data product expansion binder mode and kind do not match",
                expansion.source.as_ref().map_or(call_range, |source| source.range),
            );
            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                ctx.record_call_status(AnalysisStatus::Invalid(cause));
            }
        } else if adapter.shape == DataShape::Record {
            if let Some(rows) = row_session.as_mut() {
                for premise in expansion_terms
                    .premises
                    .iter()
                    .filter(|premise| premise.parameter == parameter && premise.record_field)
                {
                    if let Some(term) = premise.proof_term.as_ref() {
                        session_handle.borrow_mut().record_required_premise(
                            term,
                            ConstraintOrigin::DataExpansionArgument {
                                call: call_id,
                                argument: premise.argument,
                                parameter,
                            },
                            &premise.knowledge,
                            premise.explanation,
                        );
                    }
                }
                if let Err(failure) =
                    rows.constrain_record_row_expansion(parameter, std::mem::take(&mut expansion_terms.fields), adapter.fixed_record_field_names())
                {
                    record_row_constraint_failure(ctx, failure, call_range);
                }
            } else {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
            }
        } else {
            let exact_empty_complete_pack = expansion.mode == telos_ast::ast::ExpansionMode::Complete
                && parameter_data.kind == crate::types::id::KindId::COMPLETE_TYPE_PACK
                && expansion_terms.premises.is_empty()
                && expansion_terms.positional.is_empty()
                && expansion_terms.labeled.is_empty();
            let pack_term = match parameter_data.kind {
                crate::types::id::KindId::TYPE_PACK => InferenceTerm::TypePack(expansion_terms.positional.into_boxed_slice()),
                crate::types::id::KindId::LABELED_TYPE_PACK => InferenceTerm::LabeledTypePack(expansion_terms.labeled.into_boxed_slice()),
                crate::types::id::KindId::COMPLETE_TYPE_PACK => InferenceTerm::CompleteTypePack {
                    positionals: Box::new(InferenceTerm::TypePack(expansion_terms.positional.into_boxed_slice())),
                    labeled: Box::new(InferenceTerm::LabeledTypePack(expansion_terms.labeled.into_boxed_slice())),
                },
                _ => unreachable!("data constructor pack kind was validated above"),
            };
            if let Some(variable) = var_map.get(&parameter).cloned() {
                let mut session = session_handle.borrow_mut();
                for premise in expansion_terms.premises.iter().filter(|premise| premise.parameter == parameter) {
                    session.record_required_premise(
                        &variable,
                        ConstraintOrigin::DataExpansionArgument {
                            call: call_id,
                            argument: premise.argument,
                            parameter,
                        },
                        &premise.knowledge,
                        premise.explanation,
                    );
                }
                if exact_empty_complete_pack {
                    let empty_positionals = ctx.store.type_pack(Box::default());
                    let empty_labeled = ctx.store.labeled_type_pack(Box::default());
                    if let (Ok(empty_positionals), Ok(empty_labeled)) = (empty_positionals, empty_labeled)
                        && let Ok(empty_complete) = ctx.store.complete_type_pack(empty_positionals, empty_labeled)
                    {
                        session.record_required_premise(
                            &variable,
                            ConstraintOrigin::Explicit,
                            &TypeKnowledge::established(empty_complete, EvidenceOrigin::ConstructorSemantics),
                            None,
                        );
                    }
                }
                session.add_constraint(InferenceRelation::Equivalent(variable, pack_term), ConstraintOrigin::Explicit, None);
            } else {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
            }
        }
    }

    let argument_outcome = propagation_failure.unwrap_or_else(|| {
        ctx.inference_session(context)
            .map(|session| ctx.solve_inference_in_frame(&mut session.borrow_mut(), frame))
            .unwrap_or(crate::checker::inference::InferenceOutcome::Blocked(
                crate::types::outcome::BlockReason::RecursiveFixpoint,
            ))
    });
    let mut row_outcome = row_session
        .as_mut()
        .map(|rows| ctx.control.relation(|budget, cancellation| rows.solve_rows_for_query(budget, cancellation)));
    let previously_unsolved_rows = match row_outcome.as_ref() {
        Some(crate::types::row_solver::RecordRowSolveResult::Underconstrained(value)) => value.variables.to_vec(),
        _ => Vec::new(),
    };
    let mut row_pending_ancestor = match (row_session.as_ref(), row_outcome.as_ref()) {
        (Some(rows), Some(crate::types::row_solver::RecordRowSolveResult::Solved(solution))) => return_term
            .as_ref()
            .is_some_and(|term| rows.has_pending_ancestor_row_dependency(solution, term)),
        _ => false,
    };
    let argument_underconstrained = match &argument_outcome {
        crate::checker::inference::InferenceOutcome::Underconstrained(value) => Some(value.clone()),
        _ => None,
    };
    let pre_context_result = match &argument_outcome {
        crate::checker::inference::InferenceOutcome::Solved(solution) => Some(publish_generic_return_with_rows(
            ctx,
            &session_handle.borrow(),
            &var_map,
            row_session.as_mut(),
            row_outcome.as_ref(),
            row_pending_ancestor,
            Some(solution),
            GenericReturnPublication {
                return_term: return_term.as_ref(),
                signature_return: &signature.return_type,
                call_range,
            },
        )),
        _ => None,
    };

    let mut outcome = if matches!(
        &argument_outcome,
        crate::checker::inference::InferenceOutcome::Solved(_) | crate::checker::inference::InferenceOutcome::Underconstrained(_)
    ) && !expected.is_none()
    {
        if let Some(return_term) = return_term.as_ref() {
            let expected_term = expected.ty().map(InferenceTerm::Canonical).or_else(|| match expected {
                ExpectedType::Inference {
                    context: expected_context,
                    term,
                    ..
                } if *expected_context == context => Some(term.clone()),
                _ => None,
            });
            if let Some(expected_term) = expected_term {
                let mut row_expected_constrained = false;
                if let (Some(rows), InferenceTerm::Record(return_record)) = (row_session.as_mut(), return_term) {
                    if let Some(expected_ty) = expected.ty() {
                        match rows.constrain_known_record_argument(expected_ty, return_record, ctx.store) {
                            Ok(Some(field_constraints)) => {
                                row_expected_constrained = true;
                                for (expected_field, return_field) in field_constraints {
                                    session_handle.borrow_mut().add_constraint(
                                        InferenceRelation::Subtype(expected_field, return_field),
                                        ConstraintOrigin::ExpectedResult { expression: call_id },
                                        None,
                                    );
                                }
                            }
                            Ok(None) => {}
                            Err(failure) => {
                                row_expected_constrained = true;
                                record_row_constraint_failure(ctx, failure, call_range);
                            }
                        }
                    }
                }
                if !row_expected_constrained && !expected_result_seeded {
                    let canonicalized_return_term = if let (Some(rows), Some(crate::types::row_solver::RecordRowSolveResult::Solved(row_solution))) =
                        (row_session.as_ref(), row_outcome.as_ref())
                    {
                        if term_has_row_variables(return_term) {
                            if let Ok(instantiation) =
                                rows.build_instantiation_from_active_terms_in_query(&session_handle.borrow(), &var_map, row_solution, ctx.store)
                            {
                                if let Some(ret_ty) = signature.return_type.ty() {
                                    crate::types::materialize_type(ctx.store, ret_ty, &instantiation, crate::types::RowMaterializationMode::RequireSolvedTail)
                                        .ok()
                                        .map(InferenceTerm::Canonical)
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    let term_to_constrain = canonicalized_return_term.as_ref().unwrap_or(return_term);
                    let lexically_equivalent = expected.ty().is_some_and(|expected_ty| {
                        let expected_ty = ctx.normalize_static_type_applications_deep(expected_ty);
                        let mat = session_handle.borrow().materialize(term_to_constrain, ctx.store);
                        mat.ok().is_some_and(|return_ty| {
                            let norm_return = ctx.normalize_static_type_applications_deep(return_ty);
                            let norm_return = crate::checker::iteration::normalize_projection(ctx, norm_return)
                                .type_id()
                                .unwrap_or(norm_return);
                            ctx.effective_generic_evidence()
                                .are_types_equivalent(ctx.store, norm_return, expected_ty)
                                .is_proven()
                        })
                    });
                    if !lexically_equivalent {
                        let term_to_constrain = session_handle.borrow().term_for_expected(term_to_constrain);
                        session_handle.borrow_mut().add_constraint(
                            InferenceRelation::Subtype(term_to_constrain, expected_term),
                            ConstraintOrigin::ExpectedResult { expression: call_id },
                            None,
                        );
                    }
                }
                session_handle.borrow_mut().record_context_selection(return_term);
                if let Some(expected_ty) = expected.ty() {
                    for parameter in session_handle.borrow().projected_parameters_for_term(ctx.store, return_term, &var_map) {
                        let explanation = ctx.record_derivation(
                            crate::explain::ExplanationStep::GenericConstraint {
                                parameter,
                                origin: crate::explain::GenericConstraintOrigin::ExpectedResult,
                                relation: crate::explain::GenericConstraintRelation::SupertypeOf(expected_ty),
                            },
                            crate::explain::DerivationRule::GenericConstraint,
                            EvidenceStatus::Assumed,
                            EvidenceOrigin::ContextualDerivation,
                            vec![crate::explain::EvidenceRef::TypeId(expected_ty)],
                            Vec::new(),
                        );
                        ctx.record_call_dependency(CausalInvalidity::Clean, Some(explanation));
                    }
                }
            }
        }
        let result = ctx
            .inference_session(context)
            .map(|session| ctx.solve_inference_in_frame(&mut session.borrow_mut(), frame))
            .unwrap_or(crate::checker::inference::InferenceOutcome::Blocked(
                crate::types::outcome::BlockReason::RecursiveFixpoint,
            ));
        if let Some(rows) = row_session.as_mut() {
            row_outcome = Some(ctx.control.relation(|budget, cancellation| rows.solve_rows_for_query(budget, cancellation)));
            if matches!(&result, crate::checker::inference::InferenceOutcome::Solved(_))
                && let Some(crate::types::row_solver::RecordRowSolveResult::Solved(solution)) = row_outcome.as_ref()
                && let Some(return_term) = return_term.as_ref()
            {
                rows.record_expected_result_row_selection(return_term, &previously_unsolved_rows, solution);
            }
        }
        row_pending_ancestor = match (row_session.as_ref(), row_outcome.as_ref()) {
            (Some(rows), Some(crate::types::row_solver::RecordRowSolveResult::Solved(solution))) => return_term
                .as_ref()
                .is_some_and(|term| rows.has_pending_ancestor_row_dependency(solution, term)),
            _ => false,
        };
        result
    } else {
        argument_outcome
    };
    if matches!(&outcome, crate::checker::inference::InferenceOutcome::Underconstrained(_))
        && seed_conformance_inferred_generics(ctx, &domains, &var_map, &session_handle)
    {
        outcome = ctx
            .inference_session(context)
            .map(|session| ctx.solve_inference_in_frame(&mut session.borrow_mut(), frame))
            .unwrap_or(outcome);
    }
    if let Some(row_outcome) = row_outcome.as_ref() {
        record_row_solve_outcome(ctx, row_outcome, call_range);
    }
    let proven_lexical_equalities = match (&outcome, callable.as_ref()) {
        (crate::checker::inference::InferenceOutcome::Underconstrained(underconstrained), Some(callable))
            if underconstrained.unsolved_vars.is_empty() && !ctx.call_status_is_recorded() && !matches!(expected, ExpectedType::Inference { .. }) =>
        {
            let session = session_handle.borrow();
            let residuals = session.residual_obligations();
            if residuals.is_empty() || !var_map.values().all(|term| session.materialize(term, ctx.store).is_ok()) {
                None
            } else {
                residuals
                    .iter()
                    .map(|obligation| {
                        if !matches!(
                            &obligation.origin,
                            ConstraintOrigin::GenericWhere { callable: owner, .. } if owner == callable
                        ) {
                            return None;
                        }
                        let InferenceRelation::Equivalent(left, right) = &obligation.relation else {
                            return None;
                        };
                        if !matches!(left, InferenceTerm::AssociatedProjection { .. }) && !matches!(right, InferenceTerm::AssociatedProjection { .. }) {
                            return None;
                        }
                        let (Ok(left_ty), Ok(right_ty)) = (session.materialize(left, ctx.store), session.materialize(right, ctx.store)) else {
                            return None;
                        };
                        let left_term = crate::types::parameter::TypeTerm::Canonical(left_ty);
                        let right_term = crate::types::parameter::TypeTerm::Canonical(right_ty);
                        let proof = ctx.effective_generic_evidence().are_equivalent(&left_term, &right_term);
                        let proof = if proof.is_proven() {
                            if !ctx.flow.proofs.positive.is_empty() && !ctx.generic_evidence.are_equivalent(&left_term, &right_term).is_proven() {
                                if let Some(deps) = ctx.generic_evidence.branch_equivalence_dependencies(&ctx.flow.proofs, &left_term, &right_term) {
                                    ctx.record_proof_dependencies(deps.positive);
                                }
                            }
                            proof
                        } else {
                            let proof = ctx.effective_generic_evidence().are_types_equivalent(ctx.store, left_ty, right_ty);
                            if proof.is_proven()
                                && !ctx.flow.proofs.positive.is_empty()
                                && !ctx.generic_evidence.are_types_equivalent(ctx.store, left_ty, right_ty).is_proven()
                            {
                                if let Some(deps) = ctx.generic_evidence.branch_equivalence_dependencies(&ctx.flow.proofs, &left_term, &right_term) {
                                    ctx.record_proof_dependencies(deps.positive);
                                } else {
                                    for fact in &ctx.flow.proofs.positive {
                                        ctx.record_proof_dependency(fact.clone());
                                    }
                                }
                            }
                            proof
                        };
                        proof.is_proven().then(|| (obligation.constraint_index, obligation.relation.clone(), proof))
                    })
                    .collect::<Option<Vec<_>>>()
                    .filter(|proofs| !proofs.is_empty())
            }
        }
        _ => None,
    };
    if let Some(proven_equalities) = proven_lexical_equalities {
        let mut session = session_handle.borrow_mut();
        let all_discharged = proven_equalities
            .into_iter()
            .all(|(index, relation, proof)| session.discharge_residual_equivalence_with_lexical_proof(index, &relation, proof));
        if all_discharged {
            outcome = session.finish_frame(frame);
        }
    }

    let context_resolved = match (&argument_underconstrained, &outcome) {
        (Some(initial), crate::checker::inference::InferenceOutcome::Solved(solution)) => {
            initial.unsolved_vars.iter().all(|variable| solution.substitutions.contains_key(variable))
        }
        _ => false,
    };
    let underconstrained = if context_resolved {
        None
    } else {
        argument_underconstrained.as_ref().or(match &outcome {
            crate::checker::inference::InferenceOutcome::Underconstrained(value) => Some(value),
            _ => None,
        })
    };

    if let Some(underconstrained) = underconstrained
        && !ctx.call_status_is_recorded()
        && !matches!(expected, ExpectedType::Inference { .. })
    {
        // Once every inference variable has a concrete binding, a refuted
        // declaration-owned where-clause is a constraint failure, not missing
        // value evidence. Keep genuinely symbolic residuals underconstrained:
        // only a fully grounded subtype relation is classified here.
        let unproved_declared_constraint = underconstrained.unsolved_vars.is_empty() && {
            let session = session_handle.borrow();
            let evidence = ctx.effective_generic_evidence().into_owned();
            let store = &mut *ctx.store;
            var_map.values().all(|term| session.materialize(term, store).is_ok())
                && session.residual_obligations().iter().any(|obligation| {
                    if !matches!(&obligation.origin, ConstraintOrigin::GenericWhere { callable: owner, .. } if Some(owner) == callable.as_ref()) {
                        return false;
                    }
                    match &obligation.relation {
                        InferenceRelation::Equivalent(left, right) => {
                            let (Ok(left_ty), Ok(right_ty)) = (session.materialize(left, store), session.materialize(right, store)) else {
                                return false;
                            };
                            let left_term = crate::types::parameter::TypeTerm::Canonical(left_ty);
                            let right_term = crate::types::parameter::TypeTerm::Canonical(right_ty);
                            !evidence.are_equivalent(&left_term, &right_term).is_proven()
                                && !evidence.are_types_equivalent(store, left_ty, right_ty).is_proven()
                        }
                        InferenceRelation::Subtype(_, _) => {
                            // A residual subtype relation in an
                            // Underconstrained outcome is not a negative proof.
                            // Definitive grounded subtype conflicts are emitted
                            // by inference propagation and retained above; do
                            // not re-run a boolean relation query here and
                            // collapse Blocked/BudgetExceeded/etc. into
                            // "constraint unsatisfied".
                            false
                        }
                    }
                })
        };
        let parameter = underconstrained
            .unsolved_vars
            .iter()
            .find_map(|variable| session_handle.borrow().parameter_for_variable(*variable, &var_map));
        let constraint_roots = session_handle.borrow().all_constraint_explanation_roots();
        let explanation = ctx.record_derivation(
            crate::explain::ExplanationStep::UnknownBoundary {
                reason: UnknownReason::UnderconstrainedTypeVariable,
                source: Some(call_range),
            },
            crate::explain::DerivationRule::UnknownPropagation,
            EvidenceStatus::Assumed,
            EvidenceOrigin::GenericInference,
            vec![crate::explain::EvidenceRef::SourceSpan(call_range)],
            constraint_roots,
        );
        let mut diagnostic = SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            if unproved_declared_constraint {
                DiagnosticCode::GenericConstraintUnsatisfied
            } else {
                DiagnosticCode::GenericInferenceUnderconstrained
            },
            if unproved_declared_constraint {
                "generic constraint unsatisfied: declared generic relation cannot be proven"
            } else {
                "generic inference has insufficient value-producing evidence"
            },
            call_range,
        );
        if let Some(owner) = ctx.current_callable.clone() {
            diagnostic = diagnostic.with_explanation(crate::diagnostic::ExplanationRef::new(owner, explanation));
        }
        if let Some(parameter) = parameter {
            diagnostic = diagnostic.with_guidance(crate::diagnostic::DiagnosticGuidance::ResolveGenericParameter { parameter });
        }
        ctx.diagnostics.push(diagnostic);
        ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
    }

    // Structural variant construction has no behavioral send target, but
    // its constructor still owns the checked generic bindings and proofs.
    let specialization_owner = callable.or_else(|| match &target.target {
        Some(crate::identity::InvocationTargetId::VariantConstructor(constructor)) => Some(CallableId::variant_constructor(constructor.variant.clone())),
        _ => None,
    });
    if let crate::checker::inference::InferenceOutcome::Solved(_) = &outcome {
        // The solved argument subtyping constraint supplies the same proof
        // as ordinary assignability. Publish its pack or upcast once.
        for (actual, formal, range) in coercion_candidates {
            if let Ok(expected) = session_handle.borrow().materialize(&formal, ctx.store) {
                ctx.record_existential_coercion(actual, expected, range);
            }
        }
        for parameter in domains.signatures().flat_map(|signature| signature.parameters.iter()).copied() {
            let projected_solution = {
                let mut session = session_handle.borrow_mut();
                session.projected_solution(parameter, &var_map, ctx.store)
            };
            if let Some(ty) = projected_solution {
                let status = var_map
                    .get(&parameter)
                    .and_then(|term| session_handle.borrow().term_support(term))
                    .map(|support| match support {
                        InferenceSupport::Established => EvidenceStatus::Established,
                        InferenceSupport::Assumed => EvidenceStatus::Assumed,
                    })
                    .unwrap_or(EvidenceStatus::Assumed);
                let explanation = ctx.record_derivation(
                    crate::explain::ExplanationStep::GenericSolution { parameter, ty, status },
                    crate::explain::DerivationRule::GenericSolution,
                    status,
                    EvidenceOrigin::GenericInference,
                    vec![crate::explain::EvidenceRef::TypeId(ty)],
                    Vec::new(),
                );
                ctx.record_call_dependency(CausalInvalidity::Clean, Some(explanation));
            }
        }
        publish_call_specialization(
            ctx,
            specialization_owner.clone(),
            &domains,
            fixed_arguments,
            &var_map,
            &session_handle,
            call_range,
        );
    }

    match &outcome {
        crate::checker::inference::InferenceOutcome::Underconstrained(_) => {}
        crate::checker::inference::InferenceOutcome::Ambiguous(ambiguity) => {
            let mut diagnostic = SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::GenericInferenceAmbiguous,
                format!("generic inference has {} admissible solutions", ambiguity.candidates.len()),
                call_range,
            );
            let explanation = if ctx.current_callable.is_some() {
                let constraint_roots = session_handle.borrow().all_constraint_explanation_roots();
                let explanation = ctx.record_derivation(
                    crate::explain::ExplanationStep::UnknownBoundary {
                        reason: UnknownReason::InferenceAmbiguous,
                        source: Some(call_range),
                    },
                    crate::explain::DerivationRule::UnknownPropagation,
                    EvidenceStatus::Assumed,
                    EvidenceOrigin::GenericInference,
                    vec![crate::explain::EvidenceRef::SourceSpan(call_range)],
                    constraint_roots,
                );
                if let Some(owner) = ctx.current_callable.clone() {
                    diagnostic = diagnostic.with_explanation(crate::diagnostic::ExplanationRef::new(owner, explanation));
                }
                Some(explanation)
            } else {
                None
            };
            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                if let Some(explanation) = explanation {
                    ctx.record_call_dependency(CausalInvalidity::One(cause), Some(explanation));
                }
                ctx.record_call_status(AnalysisStatus::Invalid(cause));
            }
        }
        crate::checker::inference::InferenceOutcome::Conflicting(conflict) => {
            let session = session_handle.borrow();
            let range = conflict_source_range(ctx, &session, conflict, call_range);
            let parameter = match &conflict.failure {
                crate::checker::inference::InferenceFailureReason::ConflictingBounds { var, .. }
                | crate::checker::inference::InferenceFailureReason::OccursCheck { var }
                | crate::checker::inference::InferenceFailureReason::KindMismatch { var, .. }
                | crate::checker::inference::InferenceFailureReason::MissingVariableMetadata { var } => session.parameter_for_variable(*var, &var_map),
                crate::checker::inference::InferenceFailureReason::StructuralMismatch { .. }
                | crate::checker::inference::InferenceFailureReason::RowRejected(_)
                | crate::checker::inference::InferenceFailureReason::UnresolvedSelf
                | crate::checker::inference::InferenceFailureReason::InternalRowSolverFailure { .. }
                | crate::checker::inference::InferenceFailureReason::InternalRelationFailure { .. } => None,
            };
            let mut parents = session.constraint_explanation_roots(&conflict.constraint_indices);
            parents.extend(ctx.current_call_explanations());
            parents.sort_by_key(|id| id.0);
            parents.dedup();
            let explanation = ctx.record_derivation(
                crate::explain::ExplanationStep::GenericConflict {
                    parameter,
                    constraints: parents.clone().into_boxed_slice(),
                },
                crate::explain::DerivationRule::GenericConflict,
                EvidenceStatus::Established,
                EvidenceOrigin::GenericInference,
                vec![crate::explain::EvidenceRef::SourceSpan(range)],
                parents,
            );
            let (code, message) = match &conflict.failure {
                crate::checker::inference::InferenceFailureReason::RowRejected(failure) => row_failure_diagnostic(ctx.store, failure),
                _ => {
                    let violates_declared_constraint = matches!(conflict.origin, Some(ConstraintOrigin::GenericWhere { .. }))
                        || conflict
                            .constraint_indices
                            .iter()
                            .any(|index| matches!(session.constraint_origin(*index), Some(ConstraintOrigin::GenericWhere { .. })));
                    let code = if violates_declared_constraint {
                        DiagnosticCode::GenericConstraintUnsatisfied
                    } else {
                        DiagnosticCode::GenericInferenceConflict
                    };
                    (code, generic_conflict_message(conflict))
                }
            };
            let mut diagnostic = SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range);
            if let Some(owner) = ctx.current_callable.clone() {
                diagnostic = diagnostic.with_explanation(crate::diagnostic::ExplanationRef::new(owner, explanation));
            }
            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                ctx.record_call_dependency(CausalInvalidity::One(cause), Some(explanation));
                ctx.record_call_status(AnalysisStatus::Invalid(cause));
            }
        }
        crate::checker::inference::InferenceOutcome::Blocked(reason) => {
            ctx.record_call_status(AnalysisStatus::Blocked(reason.clone()));
        }
        crate::checker::inference::InferenceOutcome::Cancelled => ctx.record_call_status(AnalysisStatus::Cancelled),
        crate::checker::inference::InferenceOutcome::BudgetExceeded(report) => {
            ctx.record_call_status(AnalysisStatus::BudgetExceeded(report.clone()));
        }
        crate::checker::inference::InferenceOutcome::InternalFailure(failure) => {
            let incident = ctx.record_internal_incident(
                InternalSemanticIncidentKind::InferenceInvariantViolation,
                InternalSemanticIncidentDetails::Message {
                    message: format!("generic inference invariant failure: {failure:?}").into_boxed_str(),
                },
                Some(call_range),
            );
            ctx.record_call_status(AnalysisStatus::InternalFailure(incident));
        }
        crate::checker::inference::InferenceOutcome::Solved(_) => {}
    }

    if row_pending_ancestor || matches!(outcome, crate::checker::inference::InferenceOutcome::Underconstrained(_)) {
        if let Some(return_term) = return_term.as_ref() {
            if row_pending_ancestor || !term_has_row_variables(return_term) {
                ctx.publish_symbolic_inference_result(
                    call_id,
                    crate::checker::typed_expr::SymbolicInferenceResult {
                        context,
                        term: return_term.clone(),
                    },
                );
            }
        }
    }

    if outcome.is_solved()
        && !row_pending_ancestor
        && target.callable.as_ref().is_some_and(|id| id.is_module_function())
        && let [lane] = lane_args_by_param.as_slice()
        && !lane.is_empty()
        && lane.len() == args.len()
    {
        stage_scalar_rest_arguments(ctx, target, lane);
    }

    let deferred = row_pending_ancestor || matches!(outcome, crate::checker::inference::InferenceOutcome::Underconstrained(_));
    if outcome.is_solved() || (deferred && session_handle.borrow().frame_parent(frame).is_some()) {
        ctx.deferred_applications.insert(
            publication_owner,
            super::sequence_publication::DeferredApplicationRequirements {
                owner: publication_owner,
                expression: call_id,
                range: call_range,
                terms: var_map.clone(),
                return_term: return_term.clone(),
                signature_return: signature.return_type.clone(),
                rows: row_session.as_ref().and_then(GenericApplicationSession::query_requirements),
                mandatory_constraints,
                deferred: deferred.then(|| {
                    Box::new(DeferredCall {
                        target: target.clone(),
                        owner: specialization_owner,
                        premise: premise.clone(),
                        declaration: domains.declaration.cloned(),
                        fixed: fixed_arguments.clone(),
                    })
                }),
            },
        );
    }

    let result = match &outcome {
        crate::checker::inference::InferenceOutcome::Solved(_) if row_pending_ancestor => TypeKnowledge::Unknown(UnknownReason::InferenceBlocked),
        crate::checker::inference::InferenceOutcome::Solved(solution) => publish_generic_return_with_rows(
            ctx,
            &session_handle.borrow(),
            &var_map,
            row_session.as_mut(),
            row_outcome.as_ref(),
            false,
            Some(solution),
            GenericReturnPublication {
                return_term: return_term.as_ref(),
                signature_return: &signature.return_type,
                call_range,
            },
        ),
        crate::checker::inference::InferenceOutcome::Ambiguous(_) => terminal_generic_return(&outcome, fixed_return),
        crate::checker::inference::InferenceOutcome::Conflicting(_)
        | crate::checker::inference::InferenceOutcome::Blocked(_)
        | crate::checker::inference::InferenceOutcome::Cancelled
        | crate::checker::inference::InferenceOutcome::BudgetExceeded(_)
        | crate::checker::inference::InferenceOutcome::InternalFailure(_) => terminal_generic_return_with_fallback(&outcome, pre_context_result, fixed_return),
        crate::checker::inference::InferenceOutcome::Underconstrained(_) => {
            if let Some(pre_context) = pre_context_result {
                pre_context
            } else {
                incomplete_generic_return(&session_handle.borrow(), return_term.as_ref(), &outcome, fixed_return)
            }
        }
    };
    if capture_case_call_arguments && checked_case_call_argument_facts.len() == args.len() {
        ctx.stage_checked_case_call_arguments(call_id, checked_case_call_argument_facts);
    }
    result
}

/// Whether any argument is a block literal with an unannotated parameter.
///
/// Such a block takes its parameter types from the callee's expectation, so
/// the expected result must reach inference before the block is analyzed.
pub(crate) fn arguments_contain_contextual_block(arguments: &[ApplicationArgument<'_>]) -> bool {
    arguments.iter().any(|argument| match argument.expression() {
        Some(Expr::Block(block)) => {
            block.params.fixed.iter().any(|parameter| parameter.annotation.is_none())
                || block.params.positional_rest.as_ref().is_some_and(|parameter| parameter.annotation.is_none())
        }
        _ => false,
    })
}

fn arguments_contain_contextual_sequence(arguments: &[ApplicationArgument<'_>]) -> bool {
    arguments
        .iter()
        .any(|argument| matches!(argument.expression(), Some(Expr::BracketLiteral(literal)) if literal.head.is_none()))
}

fn expected_type_contains_callable_payload(store: &TypeStore, ty: TypeId) -> bool {
    match store.get(ty) {
        TypeData::Callable(_) => true,
        TypeData::Applied { arguments, .. } => arguments.iter().any(|argument| {
            argument
                .as_type_id()
                .is_some_and(|argument| expected_type_contains_callable_payload(store, argument))
        }),
        TypeData::ExactCase { enum_type, .. } => expected_type_contains_callable_payload(store, *enum_type),
        _ => false,
    }
}

fn incomplete_generic_return(
    session: &InferenceSession,
    return_term: Option<&InferenceTerm>,
    outcome: &crate::checker::inference::InferenceOutcome,
    fixed_return: Option<TypeKnowledge>,
) -> TypeKnowledge {
    if let Some(return_term) = return_term {
        match session.proof_state_for_term(return_term) {
            crate::checker::inference::InferenceProofState::Unknown(reason) => return TypeKnowledge::Unknown(reason),
            crate::checker::inference::InferenceProofState::Dynamic(reason) => return TypeKnowledge::Dynamic(reason),
            crate::checker::inference::InferenceProofState::Established | crate::checker::inference::InferenceProofState::Assumed => {}
        }
    }
    terminal_generic_return(outcome, fixed_return)
}

fn record_generic_argument_capture(ctx: &mut CheckingContext<'_>, typed: &TypedExpression) {
    let explanation = typed.expression_id.and_then(|id| ctx.explanation_for_expression(id));
    ctx.record_call_dependency(typed.causal_invalidity, explanation);
    if !typed.status.is_ready() {
        ctx.record_call_status(typed.status.clone());
    }
}

fn publish_generic_return(
    ctx: &mut CheckingContext<'_>,
    session: &InferenceSession,
    return_term: Option<&InferenceTerm>,
    signature_return: &TypeKnowledge,
    call_range: SourceRange,
) -> TypeKnowledge {
    let Some(return_term) = return_term else {
        return promote_exact_return(signature_return, exact_return_origin(CallableSemanticKind::Ordinary), call_range);
    };
    if !session.term_has_variables(return_term) {
        return promote_exact_return(signature_return, ExactReturnOrigin::GenericInference, call_range);
    }
    let proof = session.proof_state_for_term(return_term);
    match proof {
        crate::checker::inference::InferenceProofState::Unknown(reason) => TypeKnowledge::Unknown(reason),
        crate::checker::inference::InferenceProofState::Dynamic(reason) => TypeKnowledge::Dynamic(reason),
        crate::checker::inference::InferenceProofState::Established | crate::checker::inference::InferenceProofState::Assumed => {
            let Ok(ty) = session.materialize(return_term, ctx.store) else {
                let incident = ctx.record_internal_incident(
                    InternalSemanticIncidentKind::InferenceInvariantViolation,
                    InternalSemanticIncidentDetails::Message {
                        message: "solved generic return could not be materialized".into(),
                    },
                    Some(call_range),
                );
                ctx.record_call_status(AnalysisStatus::InternalFailure(incident));
                return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
            };
            materialized_generic_return(ctx, ty, proof, call_range)
        }
    }
}

/// Both eager and deferred calls publish the proof strength of the solved
/// return term. A completed substitution alone cannot establish the result.
fn materialized_generic_return(ctx: &mut CheckingContext<'_>, ty: TypeId, proof: super::inference::InferenceProofState, range: SourceRange) -> TypeKnowledge {
    use super::inference::InferenceProofState;
    let ty = ctx.normalize_static_type_applications_deep(ty);
    match proof {
        InferenceProofState::Established => TypeKnowledge::established(ty, EvidenceOrigin::GenericInference).with_range(range),
        InferenceProofState::Assumed => TypeKnowledge::assumed(ty, EvidenceOrigin::GenericInference).with_range(range),
        InferenceProofState::Unknown(reason) => TypeKnowledge::Unknown(reason),
        InferenceProofState::Dynamic(reason) => TypeKnowledge::Dynamic(reason),
    }
}

struct GenericReturnPublication<'a> {
    return_term: Option<&'a InferenceTerm>,
    signature_return: &'a TypeKnowledge,
    call_range: SourceRange,
}

fn publish_generic_return_with_rows(
    ctx: &mut CheckingContext<'_>,
    session: &InferenceSession,
    type_terms: &std::collections::HashMap<TypeParameterId, InferenceTerm>,
    row_session: Option<&mut GenericApplicationSession>,
    row_outcome: Option<&crate::types::row_solver::RecordRowSolveResult<InferenceTerm>>,
    pending_ancestor_row_dependency: bool,
    _type_solution: Option<&crate::checker::inference::InferenceSolution>,
    publication: GenericReturnPublication<'_>,
) -> TypeKnowledge {
    let GenericReturnPublication {
        return_term,
        signature_return,
        call_range,
    } = publication;
    let Some(rows) = row_session else {
        return publish_generic_return(ctx, session, return_term, signature_return, call_range);
    };
    if pending_ancestor_row_dependency {
        return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
    }
    let Some(return_term) = return_term else {
        return promote_exact_return(signature_return, ExactReturnOrigin::GenericInference, call_range);
    };
    if !session.term_has_variables(return_term) && !term_has_row_variables(return_term) {
        return promote_exact_return(signature_return, ExactReturnOrigin::GenericInference, call_range);
    }
    let row_solution = match row_outcome {
        Some(crate::types::row_solver::RecordRowSolveResult::Solved(solution)) => Some(solution),
        _ => None,
    };
    let proof = rows.proof_state_for_term(session, return_term, row_solution);
    match proof {
        crate::checker::inference::InferenceProofState::Unknown(reason) => TypeKnowledge::Unknown(reason),
        crate::checker::inference::InferenceProofState::Dynamic(reason) => TypeKnowledge::Dynamic(reason),
        crate::checker::inference::InferenceProofState::Established | crate::checker::inference::InferenceProofState::Assumed => {
            let Some(row_solution) = row_solution else {
                return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
            };
            let instantiation = match rows.build_instantiation_from_active_terms_in_query(session, type_terms, row_solution, ctx.store) {
                Ok(instantiation) => instantiation,
                Err(failure) => {
                    record_row_constraint_failure(ctx, failure, call_range);
                    return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
                }
            };
            let Some(return_type) = signature_return.ty() else {
                return promote_exact_return(signature_return, ExactReturnOrigin::GenericInference, call_range);
            };
            let ty = match crate::types::materialize_type(ctx.store, return_type, &instantiation, crate::types::RowMaterializationMode::RequireSolvedTail) {
                Ok(ty) => ty,
                Err(error) => return record_generic_return_materialization_failure(ctx, error, call_range),
            };
            // A return such as `Quantity<<K as ProductKind<R>>::Output, N>`
            // is concrete once `K` and `R` are; publish the normalized type so
            // later dispatch and conformance proofs see `Quantity<Length, N>`.
            let ty = crate::checker::iteration::normalize_projection(ctx, ty).type_id().unwrap_or(ty);
            materialized_generic_return(ctx, ty, proof, call_range)
        }
    }
}

fn record_row_constraint_failure<V>(ctx: &mut CheckingContext<'_>, failure: CombinedInferenceFailure<V>, range: SourceRange) {
    if ctx.call_status_is_recorded() {
        return;
    }
    let failure = match failure {
        CombinedInferenceFailure::RowZonk { parameter, error } => {
            match error {
                crate::types::row_solver::RecordRowZonkError::Unsolved(_) => {
                    record_blocked_row_diagnostic(
                        ctx,
                        DiagnosticCode::RecordRowInferenceUnderconstrained,
                        format!(
                            "record row parameter `{}` is still unresolved while materializing the generic return",
                            ctx.store.type_parameter(parameter).name
                        ),
                        range,
                    );
                }
                crate::types::row_solver::RecordRowZonkError::Recursive(_) => {
                    record_invalid_row_diagnostic(
                        ctx,
                        DiagnosticCode::RecordRowOccursCheck,
                        format!(
                            "record row parameter `{}` would require a recursive row substitution",
                            ctx.store.type_parameter(parameter).name
                        ),
                        range,
                    );
                }
                crate::types::row_solver::RecordRowZonkError::Formation(error) => record_row_formation_failure(ctx, error, range),
            }
            return;
        }
        failure => failure,
    };
    let (code, message) = match failure {
        CombinedInferenceFailure::RowZonk { .. } => unreachable!("row-zonk failures are handled before ordinary row failures"),
        CombinedInferenceFailure::RowRejected(failure) => row_failure_diagnostic(ctx.store, &failure),
        CombinedInferenceFailure::UnderconstrainedType(_) => (
            DiagnosticCode::GenericInferenceUnderconstrained,
            "generic type inference is underconstrained".into(),
        ),
        CombinedInferenceFailure::UnderconstrainedRow(parameter) => (
            DiagnosticCode::RecordRowInferenceUnderconstrained,
            format!("record row parameter `{}` is underconstrained", ctx.store.type_parameter(parameter).name),
        ),
        CombinedInferenceFailure::Blocked(reason) => {
            ctx.record_call_status(AnalysisStatus::Blocked(reason));
            return;
        }
        CombinedInferenceFailure::Cancelled => {
            ctx.record_call_status(AnalysisStatus::Cancelled);
            return;
        }
        CombinedInferenceFailure::BudgetExceeded(report) => {
            ctx.record_call_status(AnalysisStatus::BudgetExceeded(report));
            return;
        }
    };
    let diagnostic = SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range);
    if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
        ctx.record_call_status(AnalysisStatus::Invalid(cause));
    } else {
        ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
    }
}

fn record_generic_return_materialization_failure(ctx: &mut CheckingContext<'_>, error: TypeMaterializationError, range: SourceRange) -> TypeKnowledge {
    if ctx.call_status_is_recorded() {
        return TypeKnowledge::Unknown(UnknownReason::InferenceBlocked);
    }
    match error {
        TypeMaterializationError::DynamicBoundary(_) => {
            let reason = DynamicReason::ExplicitEscape;
            ctx.record_call_status(AnalysisStatus::DynamicBoundary(reason.clone()));
            return TypeKnowledge::Dynamic(reason);
        }
        TypeMaterializationError::ValueAsType(parameter) => record_internal_row_failure(
            ctx,
            "generic return type could not be materialized after inference",
            format!(
                "value-bound parameter `{}` appeared in a proper-type position during generic return materialization",
                ctx.store.type_parameter(parameter).name
            ),
            range,
        ),
        TypeMaterializationError::UnresolvedRowParameter(parameter) => record_blocked_row_diagnostic(
            ctx,
            DiagnosticCode::RecordRowInferenceUnderconstrained,
            format!(
                "record row parameter `{}` is still unresolved while materializing the generic return",
                ctx.store.type_parameter(parameter).name
            ),
            range,
        ),
        TypeMaterializationError::RecursiveRowSubstitution(parameter) => record_invalid_row_diagnostic(
            ctx,
            DiagnosticCode::RecordRowOccursCheck,
            format!(
                "record row parameter `{}` would require a recursive row substitution",
                ctx.store.type_parameter(parameter).name
            ),
            range,
        ),
        TypeMaterializationError::RecordRow(error) => record_row_formation_failure(ctx, error, range),
        TypeMaterializationError::TypeApplication => record_internal_row_failure(
            ctx,
            "generic return type could not be materialized after inference",
            "generic return materialization failed with an invalid type application".into(),
            range,
        ),
        TypeMaterializationError::Pack(error) => record_internal_row_failure(
            ctx,
            "generic return type could not be materialized after inference",
            format!("generic return materialization produced an invalid pack: {error}"),
            range,
        ),
    }
    TypeKnowledge::Unknown(UnknownReason::InferenceBlocked)
}

fn record_row_formation_failure(ctx: &mut CheckingContext<'_>, error: RecordRowFormationError, range: SourceRange) {
    match error {
        RecordRowFormationError::DuplicateField(field) => record_invalid_row_diagnostic(
            ctx,
            DiagnosticCode::RecordDuplicateField,
            format!("generic return materialization would contain duplicate record field `{field}`"),
            range,
        ),
        RecordRowFormationError::TailParameterWrongKind { parameter, .. } => record_invalid_row_diagnostic(
            ctx,
            DiagnosticCode::RecordRowTailKindMismatch,
            format!(
                "record row tail parameter `{}` has the wrong kind during generic return materialization",
                ctx.store.type_parameter(parameter).name
            ),
            range,
        ),
        RecordRowFormationError::TailParameterMissing(_) => record_internal_row_failure(
            ctx,
            "generic return type could not be materialized because its record row contract is invalid",
            "generic return materialization referred to a missing record row parameter".into(),
            range,
        ),
        RecordRowFormationError::FieldNotProperType { field, .. } => record_internal_row_failure(
            ctx,
            "generic return type contains an invalid record field type after inference",
            format!("generic return materialization found a non-proper type in record field `{field}`"),
            range,
        ),
        RecordRowFormationError::TailKeyDomainInvalid(ty) | RecordRowFormationError::TailValueNotProperType(ty) => record_internal_row_failure(
            ctx,
            "generic return type contains an invalid Record tail after inference",
            format!("generic return materialization found a non-proper tail type `{}`", ctx.store.format_type(ty)),
            range,
        ),
    }
}

fn record_invalid_row_diagnostic(ctx: &mut CheckingContext<'_>, code: DiagnosticCode, message: String, range: SourceRange) {
    let diagnostic = SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range);
    if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
        ctx.record_call_status(AnalysisStatus::Invalid(cause));
    } else {
        ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
    }
}

fn record_blocked_row_diagnostic(ctx: &mut CheckingContext<'_>, code: DiagnosticCode, message: String, range: SourceRange) {
    ctx.emit_diagnostic(SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range));
    ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
}

fn record_internal_row_failure(ctx: &mut CheckingContext<'_>, safe_message: &'static str, details: String, range: SourceRange) {
    let incident = ctx.record_internal_incident(
        InternalSemanticIncidentKind::InferenceInvariantViolation,
        InternalSemanticIncidentDetails::Message {
            message: details.into_boxed_str(),
        },
        Some(range),
    );
    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::AnalysisInternalFailure,
        safe_message,
        range,
    ));
    ctx.record_call_status(AnalysisStatus::InternalFailure(incident));
}

fn row_failure_diagnostic<V>(store: &TypeStore, failure: &crate::types::row_solver::RecordRowFailure<V>) -> (DiagnosticCode, String) {
    match failure {
        crate::types::row_solver::RecordRowFailure::LacksViolation { field, .. } => (
            DiagnosticCode::RecordRowLacksViolation,
            format!("record row cannot contain forbidden field `{field}`"),
        ),
        crate::types::row_solver::RecordRowFailure::OccursCheckFailed { .. } => {
            (DiagnosticCode::RecordRowOccursCheck, "record row inference would be recursive".into())
        }
        crate::types::row_solver::RecordRowFailure::IncompatibleFields { field, expected, actual } => (
            DiagnosticCode::RecordRowInferenceConflict,
            format!(
                "record field `{field}` has incompatible types `{}` and `{}`",
                store.format_type(*expected),
                store.format_type(*actual)
            ),
        ),
        crate::types::row_solver::RecordRowFailure::MissingField { field } => (
            DiagnosticCode::RecordRowInferenceConflict,
            format!("record argument is missing required field `{field}`"),
        ),
        crate::types::row_solver::RecordRowFailure::ExtraField { field } => (
            DiagnosticCode::RecordRowInferenceConflict,
            format!("record row cannot accept extra field `{field}`"),
        ),
        crate::types::row_solver::RecordRowFailure::DuplicateField(field) => {
            (DiagnosticCode::RecordDuplicateField, format!("record row contains duplicate field `{field}`"))
        }
        crate::types::row_solver::RecordRowFailure::RigidTailMismatch { .. } => {
            (DiagnosticCode::RecordRowInferenceConflict, "record row tails conflict".into())
        }
        crate::types::row_solver::RecordRowFailure::KindMismatch => (DiagnosticCode::RecordRowInferenceConflict, "record row kinds conflict".into()),
    }
}

fn record_row_solve_outcome<V: Clone>(ctx: &mut CheckingContext<'_>, outcome: &crate::types::row_solver::RecordRowSolveResult<V>, range: SourceRange) {
    match outcome {
        crate::types::row_solver::RecordRowSolveResult::Solved(_) => {}
        crate::types::row_solver::RecordRowSolveResult::Underconstrained(_) => {
            if !ctx.call_status_is_recorded() {
                let diagnostic = SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::RecordRowInferenceUnderconstrained,
                    "record row inference has insufficient constraints",
                    range,
                );
                ctx.diagnostics.push(diagnostic);
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
            } else {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
            }
        }
        crate::types::row_solver::RecordRowSolveResult::Rejected(failure) => {
            if !ctx.call_status_is_recorded() {
                record_row_constraint_failure(ctx, CombinedInferenceFailure::RowRejected(failure.clone()), range);
            }
        }
        crate::types::row_solver::RecordRowSolveResult::Blocked(_) => {
            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
        }
        crate::types::row_solver::RecordRowSolveResult::Cancelled => ctx.record_call_status(AnalysisStatus::Cancelled),
        crate::types::row_solver::RecordRowSolveResult::BudgetExceeded(report) => {
            ctx.record_call_status(AnalysisStatus::BudgetExceeded(report.clone()));
        }
        crate::types::row_solver::RecordRowSolveResult::InternalFailure(_) => {
            let incident = ctx.record_internal_incident(
                InternalSemanticIncidentKind::InferenceInvariantViolation,
                InternalSemanticIncidentDetails::Message {
                    message: "record row solver reported an internal failure".into(),
                },
                Some(range),
            );
            ctx.record_call_status(AnalysisStatus::InternalFailure(incident));
        }
    }
}

fn conflict_source_range(
    ctx: &CheckingContext<'_>,
    session: &InferenceSession,
    conflict: &crate::checker::inference::InferenceConflict,
    fallback: SourceRange,
) -> SourceRange {
    let range = match conflict.origin.as_ref() {
        Some(ConstraintOrigin::Argument { argument, .. }) => ctx.expressions.get(argument).map(|analysis| analysis.range),
        _ => conflict.constraint_indices.iter().find_map(|index| match session.constraint_origin(*index) {
            Some(ConstraintOrigin::Argument { argument, .. }) => ctx.expressions.get(argument).map(|analysis| analysis.range),
            _ => None,
        }),
    };
    range
        .or_else(|| {
            let ty = match &conflict.failure {
                crate::checker::inference::InferenceFailureReason::StructuralMismatch { left, right } => {
                    [left.as_ref(), right.as_ref()].into_iter().find_map(|term| match term {
                        crate::checker::inference::InferenceTerm::Canonical(ty) => Some(*ty),
                        _ => None,
                    })
                }
                crate::checker::inference::InferenceFailureReason::ConflictingBounds { lower, .. } => Some(*lower),
                _ => None,
            }?;
            ctx.expressions
                .values()
                .filter(|expression| expression.range.start >= fallback.start && expression.range.end <= fallback.end)
                .filter(|expression| expression.knowledge.ty() == Some(ty))
                .min_by_key(|expression| (expression.range.end - expression.range.start, expression.range.start))
                .map(|expression| expression.range)
        })
        .unwrap_or(fallback)
}

fn generic_conflict_message(conflict: &crate::checker::inference::InferenceConflict) -> String {
    if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
        eprintln!("generic conflict: {conflict:?}");
    }
    match &conflict.failure {
        crate::checker::inference::InferenceFailureReason::ConflictingBounds { .. } => "generic argument does not satisfy type constraints".into(),
        crate::checker::inference::InferenceFailureReason::StructuralMismatch { .. } => "generic argument constraints conflict".into(),
        failure => format!("generic inference failed: {failure:?}"),
    }
}

fn type_contains_any_parameter(store: &TypeStore, ty: TypeId, parameters: &[TypeParameterId]) -> bool {
    ParameterUseWalker::new(store, parameters).visit_type(ty)
}

/// Finds declaration-owned parameters anywhere in a canonical semantic form,
/// including non-Type arguments and associated static-domain owner environments.
struct ParameterUseWalker<'a> {
    store: &'a TypeStore,
    parameters: &'a [TypeParameterId],
    seen_types: std::collections::HashSet<TypeId>,
    seen_rows: std::collections::HashSet<RecordRowId>,
    seen_domains: std::collections::HashSet<StaticDomainId>,
    seen_lambdas: std::collections::HashSet<TypeLambdaId>,
    seen_scoped_types: std::collections::HashSet<ScopedTypeId>,
}

impl<'a> ParameterUseWalker<'a> {
    fn new(store: &'a TypeStore, parameters: &'a [TypeParameterId]) -> Self {
        Self {
            store,
            parameters,
            seen_types: std::collections::HashSet::new(),
            seen_rows: std::collections::HashSet::new(),
            seen_domains: std::collections::HashSet::new(),
            seen_lambdas: std::collections::HashSet::new(),
            seen_scoped_types: std::collections::HashSet::new(),
        }
    }

    fn visit_type(&mut self, ty: TypeId) -> bool {
        if !self.seen_types.insert(ty) {
            return false;
        }
        match self.store.get(ty).clone() {
            TypeData::Parameter(parameter) => self.parameters.contains(&parameter),
            TypeData::Applied { origin, arguments } => {
                self.visit_type(origin) || arguments.iter().copied().any(|argument| self.visit_static_argument(argument))
            }
            TypeData::StaticApplication { arguments, .. } => arguments.iter().copied().any(|argument| self.visit_static_argument(argument)),
            TypeData::StaticDomainForm { domain } => self.visit_static_domain(domain),
            TypeData::StaticData(term) => {
                self.visit_static_domain(term.domain) || term.arguments.iter().copied().any(|argument| self.visit_static_argument(argument))
            }
            TypeData::Union(members) | TypeData::Intersection(members) => members.iter().copied().any(|member| self.visit_type(member)),
            TypeData::Tuple(elements) => elements.elements.iter().any(|element| self.visit_type(element.ty)),
            TypeData::Pack(pack) => pack.elements.iter().any(|element| self.visit_type(element.ty)),
            TypeData::Record(row) => self.visit_row(row),
            TypeData::Surface(row_id) | TypeData::SurfaceRow(row_id) | TypeData::RecursiveSurface(row_id) => {
                let row = self.store.surface_row(row_id).clone();
                row.entries
                    .iter()
                    .flat_map(|e| e.arms.iter().map(|arm| arm.signature))
                    .chain(row.rest_entries.iter().flat_map(|e| e.arms.iter().map(|arm| arm.signature)))
                    .any(|sig| self.visit_type(sig))
                    || match row.tail {
                        crate::types::row::SurfaceRowTail::Closed | crate::types::row::SurfaceRowTail::Open => false,
                        crate::types::row::SurfaceRowTail::Parameter(parameter) => self.parameters.contains(&parameter),
                        crate::types::row::SurfaceRowTail::Projection(ty) => self.visit_type(ty),
                    }
            }
            TypeData::SurfaceSelf(_) => false,
            TypeData::TypePack(elements) | TypeData::TypePackConcat(elements) | TypeData::LabeledTypePackConcat(elements) => {
                elements.iter().copied().any(|element| self.visit_type(element))
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                fixed.iter().copied().any(|element| self.visit_type(element))
                    || matches!(remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if self.visit_type(ty))
            }
            TypeData::LabeledTypePack(elements) => elements.iter().any(|element| self.visit_type(element.element)),
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|element| self.visit_type(element.element))
                    || matches!(remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if self.visit_type(ty))
            }
            TypeData::CompleteTypePack { positionals, labeled }
            | TypeData::TupleFromPacks { positionals, labeled }
            | TypeData::PackFromPacks { positionals, labeled } => self.visit_type(positionals) || self.visit_type(labeled),
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => self.visit_type(positionals) || self.visit_type(labeled) || self.visit_type(return_type),
            TypeData::Callable(callable) => callable.parameters.iter().any(|parameter| self.visit_type(parameter.ty)) || self.visit_type(callable.return_type),
            TypeData::Family(family_id) => self.store.get_family(family_id).members.iter().any(|member| self.visit_type(member.ty)),
            TypeData::ExactCase { enum_type, .. } => self.visit_type(enum_type),
            TypeData::AssociatedProjection(projection) => {
                self.visit_type(projection.subject) || projection.trait_ref.arguments.iter().copied().any(|arg| self.visit_type(arg))
            }
            TypeData::TypeMemberProjection(projection) => {
                use crate::types::type_member::{ProjectionSubject, TypeMemberArgument};
                let subject_contains = match projection.subject {
                    ProjectionSubject::Type(subject) => self.visit_type(subject),
                    ProjectionSubject::RecordRow(row) => self.visit_row(row),
                };
                subject_contains
                    || projection.arguments.iter().any(|argument| match argument {
                        TypeMemberArgument::Type(ty) => self.visit_type(*ty),
                        TypeMemberArgument::RecordRow(row) => self.visit_row(*row),
                        TypeMemberArgument::Const(_) => false,
                    })
            }
            TypeData::Lambda(lambda) => self.visit_lambda(lambda),
            TypeData::Existential { trait_ref, associated } => {
                trait_ref.arguments.iter().copied().any(|argument| self.visit_type(argument)) || associated.iter().any(|(_, ty)| self.visit_type(*ty))
            }
            TypeData::Never
            | TypeData::Unit
            | TypeData::Any
            | TypeData::ClassObject { .. }
            | TypeData::Nominal { .. }
            | TypeData::SelfType(_)
            | TypeData::ConstInt(_)
            | TypeData::Exact(_)
            | TypeData::TypeForm(_)
            | TypeData::BoundType(_) => false,
        }
    }

    fn visit_static_argument(&mut self, argument: StaticArgument) -> bool {
        match argument {
            StaticArgument::Term(ty) => self.visit_type(ty),
            StaticArgument::RecordRow(row) => self.visit_row(row),
            StaticArgument::DynamicType | StaticArgument::Value(_) => false,
        }
    }

    fn visit_static_domain(&mut self, domain: StaticDomainId) -> bool {
        if !self.seen_domains.insert(domain) {
            return false;
        }
        let Some(StaticDomainData::Associated { owner_arguments, .. }) = self.store.static_domain(domain).cloned() else {
            return false;
        };
        owner_arguments.iter().copied().any(|argument| self.visit_static_argument(argument))
    }

    fn visit_row(&mut self, row_id: RecordRowId) -> bool {
        use crate::types::row::RecordRowTail;

        if !self.seen_rows.insert(row_id) {
            return false;
        }
        let row = self.store.record_row(row_id).clone();
        row.fields.iter().any(|field| self.visit_type(field.ty))
            || match row.tail {
                RecordRowTail::Closed => false,
                RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type }) => self.visit_type(key_type),
                RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                    self.visit_type(key_type) || self.visit_type(value_type)
                }
                RecordRowTail::Parameter(parameter) => self.parameters.contains(&parameter),
                RecordRowTail::Projection(projection) => self.visit_type(projection),
            }
    }

    fn visit_lambda(&mut self, lambda: TypeLambdaId) -> bool {
        if !self.seen_lambdas.insert(lambda) {
            return false;
        }
        let body = self.store.arena().get_lambda(lambda).body;
        self.visit_scoped_type(body)
    }

    fn visit_scoped_type(&mut self, scoped: ScopedTypeId) -> bool {
        use crate::types::type_lambda::{ScopedPackRemainder, ScopedRecordRowTail, ScopedRecordTail, ScopedTypeData};

        if !self.seen_scoped_types.insert(scoped) {
            return false;
        }
        match self.store.arena().get_scoped(scoped).clone() {
            ScopedTypeData::Bound { .. } => false,
            ScopedTypeData::Free(ty) => self.visit_type(ty),
            ScopedTypeData::Applied { origin, arguments } => {
                self.visit_scoped_type(origin) || arguments.iter().copied().any(|argument| self.visit_scoped_type(argument))
            }
            ScopedTypeData::StaticApplication { arguments, .. } => arguments.iter().copied().any(|argument| match argument {
                crate::types::type_lambda::ScopedStaticArgument::Term(ty) => self.visit_scoped_type(ty),
                crate::types::type_lambda::ScopedStaticArgument::RecordRow(row) => self.visit_row(row),
                crate::types::type_lambda::ScopedStaticArgument::DynamicType | crate::types::type_lambda::ScopedStaticArgument::Value(_) => false,
            }),
            ScopedTypeData::Union(members) | ScopedTypeData::TypePack(members) | ScopedTypeData::LabeledTypePackConcat(members) => {
                members.iter().copied().any(|member| self.visit_scoped_type(member))
            }
            ScopedTypeData::Tuple(elements) => elements.iter().any(|element| self.visit_scoped_type(element.ty)),
            ScopedTypeData::Record(fields) => fields.iter().any(|field| self.visit_scoped_type(field.ty)),
            ScopedTypeData::OpenRecord(record) => {
                record.fields.iter().any(|field| self.visit_scoped_type(field.ty))
                    || match record.tail {
                        ScopedRecordTail::FreeParameter(parameter) => self.parameters.contains(&parameter),
                        ScopedRecordTail::Bound { .. } => false,
                        ScopedRecordTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Unconstrained { key_type }) => {
                            self.visit_scoped_type(key_type)
                        }
                        ScopedRecordTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Typed { key_type, value_type }) => {
                            self.visit_scoped_type(key_type) || self.visit_scoped_type(value_type)
                        }
                    }
            }
            ScopedTypeData::RecordRow(row) => {
                row.fields.iter().any(|field| self.visit_scoped_type(field.ty))
                    || match row.tail {
                        ScopedRecordRowTail::Closed | ScopedRecordRowTail::Bound { .. } => false,
                        ScopedRecordRowTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Unconstrained { key_type }) => {
                            self.visit_scoped_type(key_type)
                        }
                        ScopedRecordRowTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Typed { key_type, value_type }) => {
                            self.visit_scoped_type(key_type) || self.visit_scoped_type(value_type)
                        }
                        ScopedRecordRowTail::FreeParameter(parameter) => self.parameters.contains(&parameter),
                        ScopedRecordRowTail::Projection(projection) => self.visit_type(projection),
                    }
            }
            ScopedTypeData::Callable(callable) => {
                callable.parameters.iter().any(|parameter| self.visit_scoped_type(parameter.ty)) || self.visit_scoped_type(callable.return_type)
            }
            ScopedTypeData::Pack(pack) | ScopedTypeData::OpenTuple(pack) => {
                pack.elements.iter().any(|element| self.visit_scoped_type(element.ty))
                    || match pack.positional_remainder {
                        ScopedPackRemainder::Typed(ty) => self.visit_scoped_type(ty),
                        ScopedPackRemainder::None | ScopedPackRemainder::Unconstrained => false,
                    }
                    || match pack.labeled_remainder {
                        ScopedPackRemainder::Typed(ty) => self.visit_scoped_type(ty),
                        ScopedPackRemainder::None | ScopedPackRemainder::Unconstrained => false,
                    }
            }
            ScopedTypeData::OpenTypePack { fixed, remainder } => {
                fixed.iter().copied().any(|element| self.visit_scoped_type(element))
                    || matches!(remainder, ScopedPackRemainder::Typed(ty) if self.visit_scoped_type(ty))
            }
            ScopedTypeData::LabeledTypePack(elements) => elements.iter().any(|element| self.visit_scoped_type(element.element)),
            ScopedTypeData::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|element| self.visit_scoped_type(element.element))
                    || matches!(remainder, ScopedPackRemainder::Typed(ty) if self.visit_scoped_type(ty))
            }
            ScopedTypeData::CompleteTypePack { positionals, labeled }
            | ScopedTypeData::TupleFromPacks { positionals, labeled }
            | ScopedTypeData::PackFromPacks { positionals, labeled } => self.visit_scoped_type(positionals) || self.visit_scoped_type(labeled),
            ScopedTypeData::TypePackConcat(segments) => segments.iter().copied().any(|segment| self.visit_scoped_type(segment)),
            ScopedTypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => self.visit_scoped_type(positionals) || self.visit_scoped_type(labeled) || self.visit_scoped_type(return_type),
            ScopedTypeData::PackProjection { subject, .. } => self.visit_scoped_type(subject),
            ScopedTypeData::TypeMemberProjection(proj) => {
                let subj = match proj.subject {
                    crate::types::type_lambda::ScopedProjectionSubject::Type(ty) | crate::types::type_lambda::ScopedProjectionSubject::RecordRow(ty) => ty,
                };
                self.visit_scoped_type(subj)
                    || proj.arguments.iter().any(|arg| match arg {
                        crate::types::type_lambda::ScopedTypeMemberArgument::Type(ty) | crate::types::type_lambda::ScopedTypeMemberArgument::RecordRow(ty) => {
                            self.visit_scoped_type(*ty)
                        }
                        crate::types::type_lambda::ScopedTypeMemberArgument::Const(_) => false,
                    })
            }
            ScopedTypeData::Surface(row) | ScopedTypeData::SurfaceRow(row) | ScopedTypeData::RecursiveSurface(row) => {
                row.entries.iter().any(|e| e.arms.iter().any(|a| self.visit_scoped_type(a.signature)))
                    || row.rest_entries.iter().any(|e| e.arms.iter().any(|a| self.visit_scoped_type(a.signature)))
                    || match row.tail {
                        crate::types::type_lambda::ScopedSurfaceRowTail::FreeParameter(p) => self.parameters.contains(&p),
                        crate::types::type_lambda::ScopedSurfaceRowTail::Projection(ty) => self.visit_scoped_type(ty),
                        crate::types::type_lambda::ScopedSurfaceRowTail::Closed
                        | crate::types::type_lambda::ScopedSurfaceRowTail::Open
                        | crate::types::type_lambda::ScopedSurfaceRowTail::Bound { .. } => false,
                    }
            }
            ScopedTypeData::SurfaceSelf(_) => false,
            ScopedTypeData::ExactCase { enum_type, .. } => self.visit_scoped_type(enum_type),
            ScopedTypeData::Lambda(lambda) => self.visit_lambda(lambda),
        }
    }
}

fn type_term_contains_any_parameter(store: &TypeStore, term: &TypeTerm, parameters: &[TypeParameterId]) -> bool {
    matches!(term, TypeTerm::Canonical(ty) if type_contains_any_parameter(store, *ty, parameters))
}

fn callable_signature_mentions_parameters(ctx: &CheckingContext<'_>, target: &CallableApplicationTarget, parameters: &[TypeParameterId]) -> bool {
    target.signature.parameters.iter().any(|parameter| match &parameter.contract {
        CallableParameterContract::Fixed(ty) => ty.ty().is_some_and(|ty| type_contains_any_parameter(ctx.store, ty, parameters)),
        CallableParameterContract::Rest { contract, .. } => match contract {
            RestValueContractKnowledge::Element(ty) => ty.ty().is_some_and(|ty| type_contains_any_parameter(ctx.store, ty, parameters)),
            RestValueContractKnowledge::Lane(lane_id) => type_contains_any_parameter(ctx.store, *lane_id, parameters),
            RestValueContractKnowledge::Unconstrained => false,
            RestValueContractKnowledge::Invalid(_) => false,
        },
    }) || target
        .signature
        .return_type
        .ty()
        .is_some_and(|ty| type_contains_any_parameter(ctx.store, ty, parameters))
        || target.signature.generics.as_ref().is_some_and(|signature| {
            signature.constraints.iter().any(|constraint| match constraint {
                GenericConstraint::Subtype { lower, upper } => {
                    type_term_contains_any_parameter(ctx.store, lower, parameters) || type_term_contains_any_parameter(ctx.store, upper, parameters)
                }
                GenericConstraint::Equivalent { left, right } => {
                    type_term_contains_any_parameter(ctx.store, left, parameters) || type_term_contains_any_parameter(ctx.store, right, parameters)
                }
                GenericConstraint::Conforms { subject, trait_ref } => {
                    type_term_contains_any_parameter(ctx.store, subject, parameters)
                        || trait_ref.arguments.iter().any(|&arg| type_contains_any_parameter(ctx.store, arg, parameters))
                }
            })
        })
}

fn effective_declaration_generics(ctx: &CheckingContext<'_>, target: &CallableApplicationTarget) -> Option<GenericSignature> {
    let declaration_generics = target.declaration_generics.clone().or_else(|| {
        (target.signature.kind == CallableSemanticKind::Constructor)
            .then(|| target.callable.as_ref().map(|callable| callable.declaration_owner().clone()))
            .flatten()
            .and_then(|owner| ctx.declaration_generic_signature(&owner))
    })?;
    if target
        .callable
        .as_ref()
        .is_some_and(|callable| callable.side == crate::identity::DispatchSide::Class)
        && target.specialization.as_ref().is_some_and(|dispatch| {
            !dispatch.receiver_parameters_unsaturated
                && declaration_generics
                    .parameters
                    .iter()
                    .all(|parameter| dispatch.environment.argument(*parameter).is_some())
        })
    {
        return None;
    }
    let used_by_signature = callable_signature_mentions_parameters(ctx, target, &declaration_generics.parameters);
    let fixed_by_receiver = target
        .fixed_generics
        .iter()
        .any(|(parameter, _)| declaration_generics.parameters.contains(parameter));
    (used_by_signature || fixed_by_receiver).then_some(declaration_generics)
}

/// Rewrites a callable signature's return and parameter types under
/// `instantiation`, leaving a type unchanged when it cannot be materialized.
fn substitute_signature_types(
    ctx: &mut CheckingContext<'_>,
    signature: &mut CallableSignature,
    instantiation: &crate::types::instantiation::GenericInstantiation,
) {
    fn substitute(
        store: &mut crate::types::store::TypeStore,
        knowledge: &TypeKnowledge,
        instantiation: &crate::types::instantiation::GenericInstantiation,
    ) -> TypeKnowledge {
        knowledge.map_type(|ty| crate::types::materialize_type(store, ty, instantiation, crate::types::RowMaterializationMode::RequireSolvedTail).unwrap_or(ty))
    }
    signature.return_type = substitute(ctx.store, &signature.return_type, instantiation);
    for parameter in &mut signature.parameters {
        parameter.ty = substitute(ctx.store, &parameter.ty, instantiation);
        parameter.contract = match &parameter.contract {
            CallableParameterContract::Fixed(ty) => CallableParameterContract::Fixed(substitute(ctx.store, ty, instantiation)),
            CallableParameterContract::Rest { mode, contract } => CallableParameterContract::Rest {
                mode: *mode,
                contract: match contract {
                    RestValueContractKnowledge::Element(ty) => RestValueContractKnowledge::Element(substitute(ctx.store, ty, instantiation)),
                    RestValueContractKnowledge::Lane(ty) => RestValueContractKnowledge::Lane(
                        crate::types::materialize_type(ctx.store, *ty, instantiation, crate::types::RowMaterializationMode::RequireSolvedTail).unwrap_or(*ty),
                    ),
                    other => other.clone(),
                },
            },
        };
    }
}

fn resolve_explicit_callable_generic_bindings(
    ctx: &mut CheckingContext<'_>,
    generics: &GenericSignature,
    arguments: &[telos_ast::ast::GenericArgumentSyntax],
    call_range: SourceRange,
) -> Option<Vec<(TypeParameterId, crate::types::store::StaticArgument)>> {
    use crate::types::parameter::GenericParameterMode;
    use crate::types::store::StaticArgument;
    use telos_ast::ast::GenericArgumentSyntax;

    let fixed_count = generics
        .parameter_modes
        .iter()
        .take_while(|mode| **mode == GenericParameterMode::Single)
        .count();
    let has_trailing_variadic = fixed_count < generics.parameters.len();
    let max_slots = fixed_count + usize::from(has_trailing_variadic);
    if arguments.len() < fixed_count || arguments.len() > max_slots {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!(
                "method generic application requires {} fixed slot(s){}; {} were supplied",
                fixed_count,
                if has_trailing_variadic {
                    " plus at most one trailing variadic contribution"
                } else {
                    ""
                },
                arguments.len()
            ),
            call_range,
        ));
        return None;
    }

    let resolver = ctx.resolver.clone();
    let mut bindings = Vec::new();
    for (index, argument) in arguments.iter().enumerate() {
        if matches!(argument, GenericArgumentSyntax::InferenceHole { .. }) {
            continue;
        }
        let parameter = *generics.parameters.get(index)?;
        let parameter_data = ctx.store.type_parameter(parameter).clone();
        let kind = generics.parameter_kinds.get(index).copied().unwrap_or(parameter_data.kind);
        let mode = generics.parameter_modes.get(index).copied().unwrap_or(GenericParameterMode::Single);

        let static_argument = match (mode, kind, argument) {
            (GenericParameterMode::Single, _, GenericArgumentSyntax::Single(annotation)) => {
                let (knowledge, _) = ctx.resolve_type_argument_annotation(resolver.inner(), annotation);
                let (static_argument, actual_kind) = match knowledge {
                    TypeKnowledge::Dynamic(_) => (StaticArgument::DynamicType, KindId::TYPE),
                    _ => {
                        let ty = knowledge.ty()?;
                        (StaticArgument::Term(ty), ctx.store.kind_of(ty))
                    }
                };
                if actual_kind != kind {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AnnotationUnsaturatedConstructor,
                        format!(
                            "generic argument has kind `{}`, but this method parameter expects `{}`",
                            ctx.store.format_kind(actual_kind),
                            ctx.store.format_kind(kind)
                        ),
                        argument.range(),
                    ));
                    return None;
                }
                if let Some(classifier) = parameter_data.value_classifier {
                    if matches!(
                        crate::types::fits::argument_fits(ctx.store, ctx.hierarchy.inner(), static_argument, classifier),
                        crate::types::fits::Fit::No(_)
                    ) {
                        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ApplicationArgumentKindMismatch,
                            format!("generic argument does not inhabit classifier `{}`", ctx.store.format_type(classifier)),
                            argument.range(),
                        ));
                        return None;
                    }
                }
                static_argument
            }
            (GenericParameterMode::Single, _, GenericArgumentSyntax::Value(expression)) => {
                let mut diagnostics = Vec::new();
                let classifier = parameter_data.value_classifier.map(crate::types::kind::ParameterClassifier::single);
                let outcome = crate::types::annotation::resolve_static_generic_value_argument(
                    ctx.store,
                    classifier,
                    kind,
                    expression,
                    argument.range(),
                    &mut diagnostics,
                    &ctx.current_module,
                );
                let Some(static_argument) = outcome.into_ready() else {
                    for diagnostic in diagnostics {
                        ctx.emit_diagnostic(diagnostic);
                    }
                    return None;
                };
                if let Some(classifier) = parameter_data.value_classifier {
                    match crate::types::fits::argument_fits(ctx.store, ctx.hierarchy.inner(), static_argument, classifier) {
                        crate::types::fits::Fit::Yes | crate::types::fits::Fit::Unknown => {}
                        crate::types::fits::Fit::No(_) => {
                            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::ApplicationArgumentKindMismatch,
                                format!("static generic argument does not inhabit classifier `{}`", ctx.store.format_type(classifier)),
                                argument.range(),
                            ));
                            return None;
                        }
                    }
                }
                static_argument
            }
            (GenericParameterMode::PositionalPack, KindId::POSITIONAL_TYPE_PACK, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Positional =>
            {
                let (knowledge, _) = ctx.resolve_type_argument_annotation(resolver.inner(), &expansion.operand);
                StaticArgument::Term(ctx.store.project_positionals(knowledge.ty()?).ok()?)
            }
            (GenericParameterMode::LabeledPack, KindId::LABELED_TYPE_PACK, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Labeled =>
            {
                let (knowledge, _) = ctx.resolve_type_argument_annotation(resolver.inner(), &expansion.operand);
                StaticArgument::Term(ctx.store.project_labeled(knowledge.ty()?).ok()?)
            }
            (GenericParameterMode::CompletePack, KindId::COMPLETE_TYPE_PACK, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Complete =>
            {
                let (knowledge, _) = ctx.resolve_type_argument_annotation(resolver.inner(), &expansion.operand);
                StaticArgument::Term(ctx.store.project_complete(knowledge.ty()?).ok()?)
            }
            (GenericParameterMode::LabeledPack, KindId::RECORD_ROW, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Labeled =>
            {
                let (knowledge, _) = ctx.resolve_type_argument_annotation(resolver.inner(), &expansion.operand);
                let ty = knowledge.ty()?;
                let TypeData::Record(row) = ctx.store.get(ty) else {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        "RecordFields method arguments require a labeled record-row expansion",
                        argument.range(),
                    ));
                    return None;
                };
                StaticArgument::RecordRow(*row)
            }
            _ => {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "explicit method generic argument is incompatible with the selected binder; use the matching pack expansion or `_`",
                    argument.range(),
                ));
                return None;
            }
        };
        bindings.push((parameter, static_argument));
    }

    if has_trailing_variadic && arguments.len() == fixed_count {
        let index = fixed_count;
        let parameter = generics.parameters[index];
        let mode = generics.parameter_modes[index];
        let kind = generics.parameter_kinds[index];
        let empty = match (mode, kind) {
            (GenericParameterMode::PositionalPack, KindId::POSITIONAL_TYPE_PACK) => StaticArgument::Term(ctx.store.type_pack(Box::new([])).ok()?),
            (GenericParameterMode::LabeledPack, KindId::LABELED_TYPE_PACK) => StaticArgument::Term(ctx.store.labeled_type_pack(Box::new([])).ok()?),
            (GenericParameterMode::CompletePack, KindId::COMPLETE_TYPE_PACK) => {
                let positionals = ctx.store.type_pack(Box::new([])).ok()?;
                let labeled = ctx.store.labeled_type_pack(Box::new([])).ok()?;
                StaticArgument::Term(ctx.store.complete_type_pack(positionals, labeled).ok()?)
            }
            (GenericParameterMode::LabeledPack, KindId::RECORD_ROW) => {
                let row = ctx.store.record_row_checked(Vec::new(), RecordRowTail::Closed).ok()?;
                StaticArgument::RecordRow(row)
            }
            _ => return None,
        };
        bindings.push((parameter, empty));
    }

    Some(bindings)
}

fn apply_generic_callable(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
) -> TypeKnowledge {
    let declaration_generics = effective_declaration_generics(ctx, target);
    let domains = GenericApplicationDomains {
        declaration: declaration_generics.as_ref(),
        callable: target.signature.generics.as_ref(),
    };
    let mut fixed_arguments = fixed_generics_with_impl_parameters(ctx, target)
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut explicit_target: Option<CallableApplicationTarget> = None;
    if let Some(explicit) = ctx.explicit_method_type_arguments.get(&call_range).cloned()
        && let Some(generics) = target.signature.generics.as_ref()
    {
        let Some(explicit_bindings) = resolve_explicit_callable_generic_bindings(ctx, generics, &explicit, call_range) else {
            return TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause);
        };
        let mut instantiation = crate::types::instantiation::GenericInstantiation::default();
        for (parameter, argument) in explicit_bindings {
            if fixed_arguments.contains_key(&parameter) {
                continue;
            }
            fixed_arguments.insert(parameter, argument);
            instantiation.bind_argument(parameter, argument);
        }
        // Fixed parameters are excluded from inference, so the signature's
        // own types must already mention the explicit arguments.
        let mut substituted = target.clone();
        substitute_signature_types(ctx, &mut substituted.signature, &instantiation);
        explicit_target = Some(substituted);
    }
    let target = explicit_target.as_ref().unwrap_or(target);
    apply_generic_callable_inner(
        ctx,
        target,
        &target.signature,
        premise,
        domains,
        &fixed_arguments,
        arguments,
        expected,
        call_range,
    )
}

fn discharge_generic_conformance_obligations(
    ctx: &mut CheckingContext<'_>,
    domains: &GenericApplicationDomains<'_>,
    bindings: &std::collections::BTreeMap<TypeParameterId, crate::types::store::StaticArgument>,
    call_range: SourceRange,
) -> Option<Box<[crate::checker::analysis::GenericCallConformanceBinding]>> {
    let mut instantiation = crate::types::instantiation::GenericInstantiation::default();
    for (&param, &argument) in bindings {
        instantiation.bind_argument(param, argument);
    }

    discharge_generic_obligations_with_instantiation(ctx, domains, &instantiation, call_range)
}

fn discharge_generic_obligations_with_instantiation(
    ctx: &mut CheckingContext<'_>,
    domains: &GenericApplicationDomains<'_>,
    instantiation: &crate::types::instantiation::GenericInstantiation,
    call_range: SourceRange,
) -> Option<Box<[crate::checker::analysis::GenericCallConformanceBinding]>> {
    let evidence = ctx.effective_generic_evidence().into_owned();
    let mut conformances = Vec::new();
    let mut failed = false;

    for signature in domains.signatures() {
        for constraint in signature.constraints.iter() {
            if generic_constraint_depends_on_dynamic(ctx.store, constraint, instantiation) {
                failed = true;
                let diagnostic = SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::GenericConstraintUnsatisfied,
                    "generic constraint cannot be proven for an explicit Dynamic argument",
                    call_range,
                );
                if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                    ctx.record_call_status(AnalysisStatus::Invalid(cause));
                }
                continue;
            }
            match constraint {
                GenericConstraint::Conforms { subject, trait_ref } => {
                    let instantiated_subject = match subject {
                        TypeTerm::Canonical(ty) => {
                            match crate::types::instantiation::materialize_type(
                                ctx.store,
                                *ty,
                                instantiation,
                                crate::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                            ) {
                                Ok(m_ty) => TypeTerm::Canonical(m_ty),
                                Err(error) => {
                                    ctx.publish_analysis_incident(format!("conformance subject instantiation failed: {error:?}"));
                                    return None;
                                }
                            }
                        }
                        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => subject.clone(),
                    };

                    let mut instantiated_args = Vec::with_capacity(trait_ref.arguments.len());
                    let mut proof_args = Vec::with_capacity(trait_ref.arguments.len());
                    for &arg in trait_ref.arguments.iter() {
                        match crate::types::instantiation::materialize_type(
                            ctx.store,
                            arg,
                            instantiation,
                            crate::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                        ) {
                            Ok(m_arg) => {
                                // The binding key keeps the raw instantiated
                                // argument that evidence-layout lowering forms;
                                // only the proof sees the normalized argument.
                                instantiated_args.push(m_arg);
                                let norm = ctx.normalize_static_type_applications_deep(m_arg);
                                // Collapse idempotent `S::Surface::Surface` but keep
                                // symbolic surface operators such as
                                // `S::Surface::MapResults<F>` intact: conformance
                                // heads are written over those projections, so
                                // expanding them into a concrete row here would
                                // defeat head matching.
                                let norm = crate::impls::collapse_idempotent_behavioral_surface(ctx.store, norm);
                                let norm = if mentions_associated_projection(ctx.store, norm) {
                                    crate::checker::iteration::normalize_projection(ctx, norm).type_id().unwrap_or(norm)
                                } else {
                                    norm
                                };
                                proof_args.push(norm);
                            }
                            Err(error) => {
                                ctx.publish_analysis_incident(format!("conformance trait argument instantiation failed: {error:?}"));
                                return None;
                            }
                        }
                    }
                    let instantiated_trait_ref = crate::traits::TraitRef::new(trait_ref.declaration.clone(), instantiated_args);
                    let proof_trait_ref = crate::traits::TraitRef::new(trait_ref.declaration.clone(), proof_args);

                    let structural_ctx = match (ctx.data_table, ctx.enum_table) {
                        (Some(data), Some(enums)) => {
                            static IDS: std::sync::OnceLock<crate::core_surface::identity::StructuralUniverseIds> = std::sync::OnceLock::new();
                            let ids = IDS.get_or_init(crate::core_surface::identity::StructuralUniverseIds::new);
                            Some(crate::generic_evidence::StructuralConformanceContext {
                                classifier: crate::structural::StructuralClassifier::new(data, enums),
                                ids,
                            })
                        }
                        _ => None,
                    };

                    // An instantiated associated output such as
                    // `<Velocity as ProductKind<ElapsedTime>>::Output` is proven
                    // against its selected binding; the binding key keeps the
                    // instantiated projection that runtime recipe lookup forms.
                    let proof_subject = match &instantiated_subject {
                        TypeTerm::Canonical(ty) if matches!(ctx.store.get(*ty), TypeData::AssociatedProjection(_)) => {
                            TypeTerm::Canonical(crate::checker::iteration::normalize_projection(ctx, *ty).type_id().unwrap_or(*ty))
                        }
                        TypeTerm::Canonical(ty) => {
                            let norm = ctx.normalize_static_type_applications_deep(*ty);
                            TypeTerm::Canonical(norm)
                        }
                        _ => instantiated_subject.clone(),
                    };
                    let normalized_proof = crate::generic_evidence::query_generic_conformance_proof_with_structural(
                        &proof_subject,
                        &proof_trait_ref,
                        Some(&evidence),
                        ctx.conformance_semantics.map(|cs| cs.conformance_index),
                        ctx.conformance_semantics.map(|cs| cs.witness_plans),
                        ctx.conformance_semantics.map(|cs| cs.trait_surfaces),
                        ctx.conformance_semantics.map(|cs| cs.derived_conformance_rules),
                        Some(ctx.declarations),
                        Some(ctx.hierarchy.inner()),
                        Some(&mut ctx.store),
                        structural_ctx,
                    );
                    // Generic assumptions are keyed by the instantiated source
                    // contract. Projection normalization can change that key,
                    // so recover only an explicit generic-parameter assumption
                    // against the original instantiated proposition. Keep all
                    // other normalized proof outcomes authoritative.
                    let proof = if matches!(&normalized_proof, crate::generic_evidence::GenericConformanceProof::Missing) {
                        let source_contract_proof = ctx.query_generic_conformance_proof_cached(
                            &instantiated_subject,
                            &instantiated_trait_ref,
                            Some(&evidence),
                            ctx.conformance_semantics.map(|cs| cs.conformance_index),
                            ctx.conformance_semantics.map(|cs| cs.witness_plans),
                            ctx.conformance_semantics.map(|cs| cs.trait_surfaces),
                            ctx.conformance_semantics.map(|cs| cs.derived_conformance_rules),
                        );
                        match &source_contract_proof {
                            crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::Assumed(assumed))
                                if matches!(&assumed.origin, crate::generic_evidence::AssumedConformanceOrigin::GenericParameter { .. }) =>
                            {
                                source_contract_proof
                            }
                            _ => normalized_proof,
                        }
                    } else {
                        normalized_proof
                    };
                    let conformance_key = crate::generic_evidence::GenericConformanceKey::new(instantiated_subject.clone(), instantiated_trait_ref.clone());
                    let proof_key = crate::generic_evidence::GenericConformanceKey::new(proof_subject, proof_trait_ref);
                    // Record the exact normalized proposition that was proved
                    // globally; projection normalization above already recorded
                    // the projection's own conformance dependencies.
                    ctx.record_exact_conformance_query_dependency(&proof_key, &proof);

                    match proof {
                        crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::Exact(ev)) => {
                            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(ev.source_head.clone()));
                            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                                instantiated_trait_ref.declaration.clone(),
                            ));
                            conformances.push(crate::checker::analysis::GenericCallConformanceBinding {
                                callee_conformance: conformance_key.clone(),
                                source: crate::checker::analysis::GenericCallConformanceSource::Exact { evidence: ev },
                            });
                        }
                        crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::Assumed(assumed)) => {
                            match assumed.origin {
                                crate::generic_evidence::AssumedConformanceOrigin::Packed
                                | crate::generic_evidence::AssumedConformanceOrigin::GenericParameter { .. } => {
                                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                                        instantiated_trait_ref.declaration.clone(),
                                    ));
                                    conformances.push(crate::checker::analysis::GenericCallConformanceBinding {
                                        callee_conformance: conformance_key.clone(),
                                        source: crate::checker::analysis::GenericCallConformanceSource::Forwarded {
                                            caller_conformance: assumed.key,
                                        },
                                    });
                                }
                                crate::generic_evidence::AssumedConformanceOrigin::ProofCondition { .. }
                                | crate::generic_evidence::AssumedConformanceOrigin::Header { .. } => {
                                    failed = true;
                                    reject_unforwardable_conformance_assumption(ctx, &instantiated_trait_ref, call_range);
                                }
                            }
                        }
                        crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::Derived(derived)) => {
                            if derived_contains_untransported_assumption(&derived) {
                                failed = true;
                                reject_unforwardable_conformance_assumption(ctx, &instantiated_trait_ref, call_range);
                                continue;
                            }
                            match &derived.origin {
                                crate::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(
                                        exact_source.source_head.clone(),
                                    ));
                                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                                        exact_source.exact_trait_ref.declaration.clone(),
                                    ));
                                }
                                crate::generic_evidence::DerivedConformanceOrigin::GuardedRule { rule, exact_trait_ref, .. } => {
                                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(rule.head_id.clone()));
                                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                                        exact_trait_ref.declaration.clone(),
                                    ));
                                }
                            }
                            for nested in derived.nested.iter() {
                                if let crate::generic_evidence::NestedGenericEvidence::Conformance(
                                    crate::generic_evidence::GenericConformanceEvidence::Exact(ev),
                                ) = nested
                                {
                                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(ev.source_head.clone()));
                                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                                        ev.exact_trait_ref.declaration.clone(),
                                    ));
                                }
                            }
                            conformances.push(crate::checker::analysis::GenericCallConformanceBinding {
                                callee_conformance: conformance_key.clone(),
                                source: crate::checker::analysis::GenericCallConformanceSource::Derived { evidence: derived },
                            });
                        }
                        crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(ev)) => {
                            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                                instantiated_trait_ref.declaration.clone(),
                            ));
                            conformances.push(crate::checker::analysis::GenericCallConformanceBinding {
                                callee_conformance: conformance_key.clone(),
                                source: crate::checker::analysis::GenericCallConformanceSource::CompilerDerived { evidence: ev },
                            });
                        }
                        _ => {
                            failed = true;
                            let message = format!(
                                "generic constraint unsatisfied: type does not conform to trait `{}`",
                                instantiated_trait_ref.declaration.name
                            );
                            let diagnostic =
                                SemanticDiagnostic::error_in(ctx.current_module.clone(), DiagnosticCode::GenericConstraintUnsatisfied, message, call_range);
                            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                                ctx.record_call_status(AnalysisStatus::Invalid(cause));
                            }
                        }
                    }
                }
                GenericConstraint::Equivalent { left, right } => {
                    let instantiated_left = match left {
                        TypeTerm::Canonical(ty) => match crate::types::instantiation::materialize_type(
                            ctx.store,
                            *ty,
                            instantiation,
                            crate::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                        ) {
                            Ok(m_ty) => m_ty,
                            Err(error) => {
                                ctx.publish_analysis_incident(format!("equivalent left instantiation failed: {error:?}"));
                                return None;
                            }
                        },
                        _ => continue,
                    };
                    let instantiated_right = match right {
                        TypeTerm::Canonical(ty) => match crate::types::instantiation::materialize_type(
                            ctx.store,
                            *ty,
                            instantiation,
                            crate::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                        ) {
                            Ok(m_ty) => m_ty,
                            Err(error) => {
                                ctx.publish_analysis_incident(format!("equivalent right instantiation failed: {error:?}"));
                                return None;
                            }
                        },
                        _ => continue,
                    };

                    let instantiated_left = ctx.normalize_static_type_applications_deep(instantiated_left);
                    let instantiated_right = ctx.normalize_static_type_applications_deep(instantiated_right);
                    let left_term = TypeTerm::Canonical(instantiated_left);
                    let right_term = TypeTerm::Canonical(instantiated_right);

                    let mut used_goals = std::collections::BTreeSet::new();
                    let satisfied = if instantiated_left == instantiated_right || evidence.are_equivalent(&left_term, &right_term).is_proven() {
                        if !ctx.flow.proofs.positive.is_empty() && !ctx.generic_evidence.are_equivalent(&left_term, &right_term).is_proven() {
                            if let Some(deps) = ctx.generic_evidence.branch_equivalence_dependencies(&ctx.flow.proofs, &left_term, &right_term) {
                                ctx.record_proof_dependencies(deps.positive);
                            }
                        }
                        true
                    } else {
                        let mut consulted = std::collections::BTreeSet::new();
                        let (norm_left_res, norm_right_res) = {
                            let empty_surfaces = crate::traits::TraitSurfaceTable::new();
                            let mut budget = ctx.control.budget.borrow_mut();
                            let mut norm_context = crate::types::ProjectionNormalizationContext::new(
                                crate::types::ProjectionNormalizationMode::Generic {
                                    evidence: &evidence,
                                    conformance_index: ctx.conformance_semantics.map(|cs| cs.conformance_index),
                                    witness_plans: ctx.conformance_semantics.map(|cs| cs.witness_plans),
                                    trait_surfaces: ctx.conformance_semantics.map(|cs| cs.trait_surfaces).unwrap_or(&empty_surfaces),
                                    derived_rules: ctx.conformance_semantics.map(|cs| cs.derived_conformance_rules),
                                    declarations: ctx.declarations,
                                    hierarchy: ctx.hierarchy.inner(),
                                },
                                &mut budget,
                                &ctx.control.cancellation,
                            )
                            .with_inhabitance_resolver(&ctx.resolver)
                            .with_used_proof_goals(&mut used_goals)
                            .with_consulted_conformances(&mut consulted);
                            let left = crate::types::normalize_type(ctx.store, instantiated_left, &mut norm_context);
                            let right = crate::types::normalize_type(ctx.store, instantiated_right, &mut norm_context);
                            (left, right)
                        };
                        ctx.record_consulted_conformances(consulted);
                        let mut operational_stop = false;
                        for res in [&norm_left_res, &norm_right_res] {
                            match res {
                                crate::types::projection::ProjectionNormalizationResult::Cancelled => {
                                    ctx.record_call_status(AnalysisStatus::Cancelled);
                                    operational_stop = true;
                                }
                                crate::types::projection::ProjectionNormalizationResult::BudgetExceeded(report) => {
                                    ctx.record_call_status(AnalysisStatus::BudgetExceeded(report.clone()));
                                    operational_stop = true;
                                }
                                _ => {}
                            }
                        }
                        if operational_stop {
                            for key in used_goals {
                                ctx.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key });
                            }
                            failed = true;
                            continue;
                        }
                        let norm_left = norm_left_res.type_id().unwrap_or(instantiated_left);
                        let norm_right = norm_right_res.type_id().unwrap_or(instantiated_right);
                        let norm_left_term = TypeTerm::Canonical(norm_left);
                        let norm_right_term = TypeTerm::Canonical(norm_right);
                        let is_equiv = norm_left == norm_right
                            || evidence.are_equivalent(&norm_left_term, &norm_right_term).is_proven()
                            || evidence.are_types_equivalent(ctx.store, norm_left, norm_right).is_proven();
                        if is_equiv && !ctx.flow.proofs.positive.is_empty() {
                            if let Some(deps) = ctx
                                .generic_evidence
                                .branch_equivalence_dependencies(&ctx.flow.proofs, &norm_left_term, &norm_right_term)
                            {
                                ctx.record_proof_dependencies(deps.positive);
                            }
                        }
                        is_equiv
                    };
                    for key in used_goals {
                        ctx.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key });
                    }

                    if !satisfied {
                        failed = true;
                        let diagnostic = SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::GenericConstraintUnsatisfied,
                            "generic constraint unsatisfied: associated type equality cannot be proven",
                            call_range,
                        );
                        if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                            ctx.record_call_status(AnalysisStatus::Invalid(cause));
                        }
                    }
                }
                GenericConstraint::Subtype { lower, upper } => {
                    let materialize = |ctx: &mut CheckingContext<'_>, term: &TypeTerm| -> Option<TypeId> {
                        let TypeTerm::Canonical(ty) = term else {
                            ctx.publish_analysis_incident("subtype generic obligation retained a non-canonical term after inference");
                            return None;
                        };
                        match crate::types::instantiation::materialize_type(
                            ctx.store,
                            *ty,
                            instantiation,
                            crate::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                        ) {
                            Ok(ty) => Some(ctx.normalize_static_type_applications_deep(ty)),
                            Err(error) => {
                                ctx.publish_analysis_incident(format!("subtype generic obligation instantiation failed: {error:?}"));
                                None
                            }
                        }
                    };
                    let Some(lower) = materialize(ctx, lower) else {
                        failed = true;
                        continue;
                    };
                    let Some(upper) = materialize(ctx, upper) else {
                        failed = true;
                        continue;
                    };

                    // An explicitly declared lexical subtype assumption is
                    // already a proof of this exact instantiated proposition.
                    // Do not lose it by normalizing its two projections
                    // independently and comparing against unnormalized bounds.
                    // Only unconditional lexical assumptions qualify here;
                    // branch-local proof dependencies still use the usual path.
                    let lower_term = TypeTerm::Canonical(lower);
                    let upper_term = TypeTerm::Canonical(upper);
                    if ctx.generic_evidence.constraints().iter().any(|constraint| {
                        matches!(constraint, GenericConstraint::Subtype { lower: assumed_lower, upper: assumed_upper }
                            if ctx.generic_evidence.are_equivalent(assumed_lower, &lower_term).is_proven()
                                && ctx.generic_evidence.are_equivalent(assumed_upper, &upper_term).is_proven())
                    }) {
                        continue;
                    }
                    // Resolve instantiated projections with the current module's member surfaces.
                    // The relation can then prove nominal behavioral surfaces without losing
                    // the proof dependencies needed by call specialization.
                    let mut used_goals = std::collections::BTreeSet::new();
                    let mut consulted = std::collections::BTreeSet::new();
                    let (norm_lower_res, norm_upper_res) = {
                        let empty_surfaces = crate::traits::TraitSurfaceTable::new();
                        let mut budget = ctx.control.budget.borrow_mut();
                        let mut norm_context = crate::types::ProjectionNormalizationContext::new(
                            crate::types::ProjectionNormalizationMode::Generic {
                                evidence: &evidence,
                                conformance_index: ctx.conformance_semantics.map(|cs| cs.conformance_index),
                                witness_plans: ctx.conformance_semantics.map(|cs| cs.witness_plans),
                                trait_surfaces: ctx.conformance_semantics.map(|cs| cs.trait_surfaces).unwrap_or(&empty_surfaces),
                                derived_rules: ctx.conformance_semantics.map(|cs| cs.derived_conformance_rules),
                                declarations: ctx.declarations,
                                hierarchy: &ctx.hierarchy,
                            },
                            &mut budget,
                            &ctx.control.cancellation,
                        )
                        .with_inhabitance_resolver(&ctx.resolver)
                        .with_used_proof_goals(&mut used_goals)
                        .with_consulted_conformances(&mut consulted);
                        let norm_lower = crate::types::normalize_type(ctx.store, lower, &mut norm_context);
                        let norm_upper = crate::types::normalize_type(ctx.store, upper, &mut norm_context);
                        (norm_lower, norm_upper)
                    };
                    ctx.record_consulted_conformances(consulted);
                    for key in used_goals {
                        ctx.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key });
                    }
                    let mut operational_stop = false;
                    for res in [&norm_lower_res, &norm_upper_res] {
                        match res {
                            crate::types::projection::ProjectionNormalizationResult::Cancelled => {
                                ctx.record_call_status(AnalysisStatus::Cancelled);
                                operational_stop = true;
                            }
                            crate::types::projection::ProjectionNormalizationResult::BudgetExceeded(report) => {
                                ctx.record_call_status(AnalysisStatus::BudgetExceeded(report.clone()));
                                operational_stop = true;
                            }
                            _ => {}
                        }
                    }
                    if operational_stop {
                        failed = true;
                        continue;
                    }
                    let lower = norm_lower_res.type_id().unwrap_or(lower);
                    let upper = norm_upper_res.type_id().unwrap_or(upper);

                    let outcome = ctx.check_subtype_with_generic_evidence(lower, upper);
                    match outcome {
                        crate::types::outcome::RelationOutcome::Proven { .. } => {}
                        crate::types::outcome::RelationOutcome::Refuted(_) => {
                            failed = true;
                            let diagnostic = SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::GenericConstraintUnsatisfied,
                                format!(
                                    "generic subtype constraint unsatisfied: `{}` is not a subtype of `{}`",
                                    ctx.store.format_type(lower),
                                    ctx.store.format_type(upper),
                                ),
                                call_range,
                            );
                            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                                ctx.record_call_status(AnalysisStatus::Invalid(cause));
                            }
                        }
                        crate::types::outcome::RelationOutcome::Blocked(reason) => {
                            failed = true;
                            ctx.record_call_status(AnalysisStatus::Blocked(reason));
                        }
                        crate::types::outcome::RelationOutcome::DynamicBoundary(_) => {
                            failed = true;
                            ctx.record_call_status(AnalysisStatus::DynamicBoundary(DynamicReason::RuntimeReflection));
                        }
                        crate::types::outcome::RelationOutcome::Cancelled => {
                            failed = true;
                            ctx.record_call_status(AnalysisStatus::Cancelled);
                        }
                        crate::types::outcome::RelationOutcome::BudgetExceeded(report) => {
                            failed = true;
                            ctx.record_call_status(AnalysisStatus::BudgetExceeded(report));
                        }
                        crate::types::outcome::RelationOutcome::InternalFailure(message) => {
                            failed = true;
                            let incident = ctx.record_internal_incident(
                                InternalSemanticIncidentKind::RelationInvariantViolation,
                                InternalSemanticIncidentDetails::Message {
                                    message: message.into_boxed_str(),
                                },
                                Some(call_range),
                            );
                            ctx.record_call_status(AnalysisStatus::InternalFailure(incident));
                        }
                    }
                }
            }
        }
    }

    if failed { None } else { Some(conformances.into_boxed_slice()) }
}

fn generic_constraint_depends_on_dynamic(
    store: &TypeStore,
    constraint: &GenericConstraint,
    instantiation: &crate::types::instantiation::GenericInstantiation,
) -> bool {
    let term_depends = |term: &TypeTerm| match term {
        TypeTerm::Canonical(ty) => instantiation.dynamic_bindings().any(|parameter| store.contains_type_parameter(*ty, parameter)),
        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => false,
    };
    let type_depends = |ty| instantiation.dynamic_bindings().any(|parameter| store.contains_type_parameter(ty, parameter));
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => term_depends(subject) || trait_ref.arguments.iter().copied().any(type_depends),
        GenericConstraint::Equivalent { left, right } | GenericConstraint::Subtype { lower: left, upper: right } => term_depends(left) || term_depends(right),
    }
}

fn reject_unforwardable_conformance_assumption(ctx: &mut CheckingContext<'_>, trait_ref: &crate::traits::TraitRef, range: SourceRange) {
    let diagnostic = SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::GenericConstraintUnsatisfied,
        format!(
            "generic constraint for `{}` has no transported runtime evidence slot for this assumption",
            trait_ref.declaration.name,
        ),
        range,
    );
    if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
        ctx.record_call_status(AnalysisStatus::Invalid(cause));
    }
}

fn derived_contains_untransported_assumption(derived: &crate::generic_evidence::DerivedConformanceEvidence) -> bool {
    let mut pending = derived
        .nested
        .iter()
        .filter_map(|nested| match nested {
            crate::generic_evidence::NestedGenericEvidence::Conformance(evidence) => Some(evidence),
            crate::generic_evidence::NestedGenericEvidence::Equivalent | crate::generic_evidence::NestedGenericEvidence::Subtype => None,
        })
        .collect::<Vec<_>>();
    while let Some(evidence) = pending.pop() {
        match evidence {
            crate::generic_evidence::GenericConformanceEvidence::Assumed(assumed) if !assumed.has_direct_runtime_authority() => {
                return true;
            }
            crate::generic_evidence::GenericConformanceEvidence::Derived(nested) => {
                pending.extend(nested.nested.iter().filter_map(|nested| match nested {
                    crate::generic_evidence::NestedGenericEvidence::Conformance(evidence) => Some(evidence),
                    crate::generic_evidence::NestedGenericEvidence::Equivalent | crate::generic_evidence::NestedGenericEvidence::Subtype => None,
                }));
            }
            crate::generic_evidence::GenericConformanceEvidence::Exact(_)
            | crate::generic_evidence::GenericConformanceEvidence::Assumed(_)
            | crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(_) => {}
        }
    }
    false
}

/// Query-local inputs needed to finish a child after its parent solves.
/// A concrete argument is not a second substitution: only the solver's
/// parameter bindings can authorize a witness for the call.
#[derive(Clone)]
pub(crate) struct DeferredCall {
    premise: CallPremise,
    target: CallableApplicationTarget,
    owner: Option<CallableId>,
    declaration: Option<GenericSignature>,
    fixed: std::collections::BTreeMap<TypeParameterId, StaticArgument>,
}

impl DeferredCall {
    pub(super) fn result_knowledge(
        &self,
        ctx: &mut CheckingContext<'_>,
        ty: TypeId,
        proof: super::inference::InferenceProofState,
        range: SourceRange,
    ) -> TypeKnowledge {
        let result = materialized_generic_return(ctx, ty, proof, range);
        cap_result_to_premise_authority(&self.target, &self.premise, result, range)
    }

    pub(super) fn complete(
        &self,
        ctx: &mut CheckingContext<'_>,
        expression: crate::identity::ExpressionId,
        instantiation: &crate::types::instantiation::GenericInstantiation,
        range: SourceRange,
    ) -> Result<Option<super::analysis::CallSpecialization>, AnalysisStatus> {
        let domains = GenericApplicationDomains {
            declaration: self.declaration.as_ref(),
            callable: self.target.signature.generics.as_ref(),
        };
        let mut bindings = self.fixed.clone();
        for parameter in domains.signatures().flat_map(|signature| signature.parameters.iter().copied()) {
            if let std::collections::btree_map::Entry::Vacant(entry) = bindings.entry(parameter) {
                let argument = instantiation
                    .argument(parameter)
                    .ok_or(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint))?;
                entry.insert(argument);
            }
        }

        // The child's expression has already been recorded. Capture its own
        // status and stage its specialization until all siblings validate.
        ctx.push_expression_owner(expression);
        ctx.begin_call_causal_capture();
        if let Some(callable) = &self.owner {
            publish_materialized_specialization(ctx, expression, callable.clone(), &domains, bindings, range);
            finalize_owner_call_specialization(ctx, &self.target, range);
        } else {
            discharge_generic_conformance_obligations(ctx, &domains, &bindings, range);
        }
        let (_, _, status, _) = ctx.end_call_causal_capture();
        let cause = ctx.pop_expression_owner(expression);
        let specialization = ctx.take_call_specialization(expression);
        if let Some(status) = status.or_else(|| cause.map(AnalysisStatus::Invalid)) {
            return Err(status);
        }
        if self.owner.is_some() && specialization.is_none() {
            return Err(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint));
        }
        Ok(specialization)
    }
}

fn publish_call_specialization(
    ctx: &mut CheckingContext<'_>,
    callable: Option<CallableId>,
    domains: &GenericApplicationDomains<'_>,
    fixed_arguments: &std::collections::BTreeMap<TypeParameterId, crate::types::store::StaticArgument>,
    type_terms: &std::collections::HashMap<TypeParameterId, InferenceTerm>,
    session_handle: &std::rc::Rc<std::cell::RefCell<crate::checker::inference::InferenceCoordinator>>,
    call_range: SourceRange,
) {
    let Some(callable) = callable else {
        return;
    };
    let Some(expression) = ctx.current_expression_id() else {
        return;
    };
    let mut bindings = fixed_arguments.clone();
    for parameter in domains.signatures().flat_map(|signature| signature.parameters.iter()).copied() {
        if bindings.contains_key(&parameter) {
            continue;
        }
        if ctx.store.type_parameter(parameter).kind == crate::types::id::KindId::RECORD_ROW {
            return;
        }
        let argument = session_handle.borrow().projected_static_argument(parameter, type_terms, ctx.store);
        let Some(argument) = argument else {
            if std::env::var_os("TELOS_DEBUG_TY").is_some() {
                eprintln!(
                    "[SPEC] no projected argument for {} at {call_range:?}",
                    ctx.store.type_parameter(parameter).name
                );
            }
            return;
        };
        bindings.insert(parameter, argument);
    }
    publish_materialized_specialization(ctx, expression, callable, domains, bindings, call_range);
}

fn publish_materialized_specialization(
    ctx: &mut CheckingContext<'_>,
    expression: crate::identity::ExpressionId,
    callable: CallableId,
    domains: &GenericApplicationDomains<'_>,
    mut bindings: std::collections::BTreeMap<TypeParameterId, StaticArgument>,
    call_range: SourceRange,
) {
    if let Some(index) = crate::core_surface::proxy_argument_map_parameter(&callable) {
        let argument_map = bindings
            .iter()
            .find(|(parameter, _)| ctx.store.type_parameter(**parameter).index == index)
            .map(|(_, argument)| *argument);
        let identity = matches!(
            argument_map,
            Some(crate::types::store::StaticArgument::Term(ty))
                if crate::types::projection::is_identity_type_map(ctx.store, ty)
        );
        if !identity {
            // The public transformation algebra can describe argument maps,
            // but generated proxy stubs do not yet synthesize mapped argument
            // signatures or invert mapped arguments for target dispatch.
            // Reject that unsupported contract while the exact FA binding is
            // still static; runtime rejection would make a type-checked call
            // fail only when the proxy is activated.
            let found = match argument_map {
                Some(crate::types::store::StaticArgument::Term(ty)) => ctx.store.format_type(ty),
                Some(crate::types::store::StaticArgument::DynamicType) => "Dynamic".to_string(),
                Some(other) => format!("{other:?}"),
                None => "<unbound>".to_string(),
            };
            let diagnostic = SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::GenericConstraintUnsatisfied,
                format!("Proxy.transforming currently requires an identity argument map (such as Same); `{found}` is not supported"),
                call_range,
            );
            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                ctx.record_call_status(AnalysisStatus::Invalid(cause));
            }
            return;
        }
    }

    if let Some(index) = crate::core_surface::attenuation_surface_parameter(&callable)
        && let Some((_, surface)) = bindings.iter().find(|(parameter, _)| ctx.store.type_parameter(**parameter).index == index)
    {
        // CAP-CLOSED: the stub set is fixed at the creating call site. A
        // surface that is a wrapper's type parameter, or a row left open,
        // has no selector set to certify; the wrapper must not forward it.
        let ground = match surface {
            crate::types::store::StaticArgument::Term(ty) => crate::core_surface::ground_capability_attenuation_surface(ctx.store, *ty).is_some(),
            _ => false,
        };
        if !ground {
            let found = match surface {
                crate::types::store::StaticArgument::Term(ty) => ctx.store.format_type(*ty),
                crate::types::store::StaticArgument::DynamicType => "Dynamic".to_string(),
                other => format!("{other:?}"),
            };
            let diagnostic = SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ProxyAttenuationSurfaceNotGround,
                format!(
                    "Capability.attenuate needs a concrete, confineable protocol surface for `S`, found `{found}`: name the protocol at this call; a generic wrapper cannot forward `S`"
                ),
                call_range,
            );
            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                ctx.record_call_status(AnalysisStatus::Invalid(cause));
            }
            return;
        }
    }

    let Some(conformances) = discharge_generic_conformance_obligations(ctx, domains, &bindings, call_range) else {
        if std::env::var_os("TELOS_DEBUG_TY").is_some() {
            eprintln!("[SPEC] discharge failed at {call_range:?}");
        }
        return;
    };

    // Application checks the trait requirement's contract, whose method-local
    // binders differ from the selected witness's source binders. Witness
    // compatibility has already established their positional alpha-equivalence.
    // Publish executable bindings in the selected callable's domain; the exact
    // conformance proofs above are already instantiated and remain unchanged.
    if let Some(required) = domains.callable
        && required.owner != crate::types::parameter::TypeParameterOwner::Callable(callable.clone())
    {
        let Some(selected) = ctx.resolve_callable_signature(&callable).and_then(|signature| signature.generics.as_ref()) else {
            ctx.publish_analysis_incident("selected generic witness has no canonical method signature");
            return;
        };
        if required.parameters.len() != selected.parameters.len() {
            ctx.publish_analysis_incident("selected witness generic arity differs from its checked requirement");
            return;
        }
        let renamed = required
            .parameters
            .iter()
            .zip(selected.parameters.iter())
            .filter_map(|(&source, &target)| bindings.get(&source).copied().map(|argument| (source, target, argument)))
            .collect::<Vec<_>>();
        for (source, _, _) in &renamed {
            bindings.remove(source);
        }
        for (_, target, ty) in renamed {
            bindings.insert(target, ty);
        }
    }

    let bindings = bindings
        .into_iter()
        .filter(|(parameter, _)| !matches!(ctx.store.type_parameter(*parameter).owner, crate::types::parameter::TypeParameterOwner::Impl(_)))
        .collect::<Vec<_>>()
        .into_boxed_slice();
    ctx.publish_call_specialization(
        expression,
        crate::checker::analysis::CallSpecialization {
            callable,
            bindings,
            conformances,
        },
    );
}

fn canonical_callable_generics(ctx: &CheckingContext<'_>, callable: &CallableId) -> Option<crate::types::parameter::GenericSignature> {
    if let Some(generics) = ctx.resolve_callable_signature(callable).and_then(|signature| signature.generics.clone()) {
        return Some(generics);
    }
    let owner = callable.try_declaration_owner()?;
    let surface = ctx.dispatch.get().surfaces().get(owner)?;
    surface
        .get_callable(callable.side, &callable.selector)
        .and_then(|signature| signature.generics.clone())
}

pub(crate) fn target_has_generic_domains(ctx: &CheckingContext<'_>, target: &CallableApplicationTarget) -> bool {
    effective_declaration_generics(ctx, target).is_some_and(|signature| !signature.parameters.is_empty())
        || target.signature.generics.as_ref().is_some_and(|signature| !signature.parameters.is_empty())
}

/// Maps impl-block parameters mentioned by a method's `where` clauses to the
/// owner declaration parameters they stand for.
///
/// `impl<K, N> Quantity<K, N> { m() where N |= T }` records `N` as an
/// impl-owned parameter, while receiver dispatch binds the declaration's own
/// parameters. An impl parameter corresponds to the owner parameter at the
/// same position with the same name; anything else stays unmapped so the
/// obligation fails closed rather than being guessed.
fn impl_parameters_for_owner(
    ctx: &CheckingContext<'_>,
    target: &CallableApplicationTarget,
    owner: &GenericSignature,
) -> Vec<(TypeParameterId, TypeParameterId)> {
    let Some(callable) = target.signature.generics.as_ref() else {
        return Vec::new();
    };
    let direct_parameter = |term: &TypeTerm| match term {
        TypeTerm::Canonical(ty) => match ctx.store.get(*ty) {
            crate::types::store::TypeData::Parameter(parameter) => Some(*parameter),
            _ => None,
        },
        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => None,
    };
    let mut impl_owners = Vec::new();
    for constraint in callable.constraints.iter() {
        let terms: [Option<&TypeTerm>; 2] = match constraint {
            GenericConstraint::Conforms { subject, .. } => [Some(subject), None],
            GenericConstraint::Equivalent { left, right } => [Some(left), Some(right)],
            GenericConstraint::Subtype { lower, upper } => [Some(lower), Some(upper)],
        };
        for parameter in terms.into_iter().flatten().filter_map(direct_parameter) {
            let data_owner = &ctx.store.type_parameter(parameter).owner;
            if matches!(data_owner, crate::types::parameter::TypeParameterOwner::Impl(_)) && !impl_owners.contains(data_owner) {
                impl_owners.push(data_owner.clone());
            }
        }
    }
    let mut mapping = Vec::new();
    for impl_owner in impl_owners {
        for parameter in ctx.store.type_parameters_for_owner(&impl_owner) {
            let data = ctx.store.type_parameter(parameter);
            let Some(&owner_parameter) = owner.parameters.get(data.index as usize) else {
                continue;
            };
            if ctx.store.type_parameter(owner_parameter).name == data.name {
                mapping.push((parameter, owner_parameter));
            }
        }
    }
    mapping
}

/// Binds impl-block parameters to the receiver bindings of their owner parameters.
fn bind_impl_parameters_to_owner(
    ctx: &CheckingContext<'_>,
    target: &CallableApplicationTarget,
    owner: &GenericSignature,
    bindings: &mut std::collections::BTreeMap<TypeParameterId, crate::types::store::StaticArgument>,
) {
    for (parameter, owner_parameter) in impl_parameters_for_owner(ctx, target, owner) {
        if !bindings.contains_key(&parameter)
            && let Some(&argument) = bindings.get(&owner_parameter)
        {
            bindings.insert(parameter, argument);
        }
    }
}

/// Receiver-fixed generics extended with the impl-block parameters they determine.
fn fixed_generics_with_impl_parameters(ctx: &CheckingContext<'_>, target: &CallableApplicationTarget) -> Vec<(TypeParameterId, StaticArgument)> {
    let mut fixed = target.fixed_generics.clone();
    let owner = target
        .callable
        .as_ref()
        .and_then(|callable| callable.try_declaration_owner())
        .and_then(|owner| ctx.declaration_generic_signature(owner));
    if let Some(owner) = owner {
        // A specialized receiver can remove its declaration parameters from
        // the visible signature while its where-clauses still refer to them.
        // Preserve dispatch-established owner arguments before inference and
        // obligation publication; never infer fresh owner arguments for a
        // saturated receiver.
        if target.authority == CallTargetAuthority::ExactDispatch
            && let Some(dispatch) = target.specialization.as_ref()
            && !dispatch.receiver_parameters_unsaturated
        {
            for &parameter in owner.parameters.iter() {
                if !fixed.iter().any(|(existing, _)| *existing == parameter)
                    && let Some(crate::types::store::StaticArgument::Term(ty)) = dispatch.environment.argument(parameter)
                {
                    fixed.push((parameter, StaticArgument::Term(ty)));
                }
            }
        }
        for (parameter, owner_parameter) in impl_parameters_for_owner(ctx, target, &owner) {
            if fixed.iter().any(|(fixed_parameter, _)| *fixed_parameter == parameter) {
                continue;
            }
            let receiver = fixed
                .iter()
                .find(|(fixed_parameter, _)| *fixed_parameter == owner_parameter)
                .and_then(|&(_, arg)| match arg {
                    StaticArgument::Term(ty) => Some(ty),
                    _ => None,
                })
                .or_else(|| {
                    match target
                        .specialization
                        .as_ref()
                        .and_then(|dispatch| dispatch.environment.argument(owner_parameter))
                    {
                        Some(crate::types::store::StaticArgument::Term(ty)) => Some(ty),
                        _ => None,
                    }
                });
            if let Some(ty) = receiver {
                fixed.push((parameter, StaticArgument::Term(ty)));
            }
        }
    }
    fixed
}

/// Complete the callee's lexical evidence contract without adding receiver-owned
/// parameters to method-local inference. Dispatch has already solved those bindings.
fn finalize_owner_call_specialization(ctx: &mut CheckingContext<'_>, target: &CallableApplicationTarget, call_range: SourceRange) {
    if target.authority != CallTargetAuthority::ExactDispatch {
        return;
    }
    let (Some(callable), Some(expression)) = (target.callable.as_ref(), ctx.current_expression_id()) else {
        return;
    };
    // Trait requirements own trait-header dependencies, not nominal declaration
    // shells. Only nominal owners contribute receiver-owned generic evidence.
    let Some(owner_id) = callable.try_declaration_owner().filter(|owner| ctx.declarations.get(owner).is_some()) else {
        return;
    };
    let Some(owner) = ctx.declaration_generic_signature(owner_id) else {
        return;
    };
    if callable.side == crate::identity::DispatchSide::Class && target.specialization.as_ref().is_none_or(|dispatch| dispatch.receiver_parameters_unsaturated) {
        return;
    }
    // The canonical TypeForm equality/hash natives are kind-polymorphic but
    // their callable contracts do not mention the owner parameter K. Their
    // exact receiver descriptor is the semantic authority for K, and the
    // native kernel consumes that descriptor directly. Do not manufacture a
    // value-level Kind binding merely to populate call-specialization metadata.
    //
    // This exemption is keyed by exact CallableId through the canonical native
    // registry, never by selector spelling. First-class/bound activation still
    // requires explicit Kind reification and is handled by that workstream.
    if matches!(
        crate::const_native::ConstNativeRegistry::canonical().operation(callable),
        Some(crate::const_native::ConstNativeOperation::TypeFormEqual | crate::const_native::ConstNativeOperation::TypeFormHash)
    ) {
        return;
    }
    if owner.parameters.is_empty()
        && !owner
            .constraints
            .iter()
            .any(|constraint| matches!(constraint, GenericConstraint::Conforms { .. }))
    {
        return;
    }
    let existing = ctx.take_call_specialization(expression);
    let callable_has_generic_domains = target.signature.generics.as_ref().is_some_and(|signature| !signature.parameters.is_empty());
    if ctx.call_status_blocks_specialization() || (callable_has_generic_domains && existing.is_none()) {
        if std::env::var_os("TELOS_DEBUG_TY").is_some() {
            eprintln!(
                "[OWNERSPEC] {} skipped status_recorded={} at {call_range:?}",
                callable.selector.encode(),
                ctx.call_status_is_recorded()
            );
        }
        return;
    }
    let mut bindings = existing
        .map(|specialization| specialization.bindings.into_vec().into_iter().collect::<std::collections::BTreeMap<_, _>>())
        .unwrap_or_default();
    for &parameter in owner.parameters.iter() {
        let Some(argument) = target.specialization.as_ref().and_then(|dispatch| dispatch.environment.argument(parameter)) else {
            ctx.publish_analysis_incident("receiver specialization is missing a required owner binding");
            return;
        };
        let parameter_data = ctx.store.type_parameter(parameter).clone();
        let parameter_classifier = parameter_data
            .value_classifier
            .unwrap_or_else(|| ctx.store.classifier_of_kind(parameter_data.kind));
        let category_matches = !matches!(
            crate::types::fits::argument_fits(ctx.store, ctx.hierarchy.inner(), argument, parameter_classifier),
            crate::types::fits::Fit::No(_)
        );
        if !category_matches {
            ctx.publish_analysis_incident("receiver specialization argument category does not match its owner parameter kind");
            return;
        }
        if bindings.insert(parameter, argument).is_some_and(|previous| previous != argument) {
            ctx.publish_analysis_incident("receiver and callable specialization disagree on an owner binding");
            return;
        }
    }
    // Impl-block bindings only discharge `where` obligations; the published
    // specialization stays in the owner and callable domains.
    let mut obligation_bindings = bindings.clone();
    bind_impl_parameters_to_owner(ctx, target, &owner, &mut obligation_bindings);
    let domains = GenericApplicationDomains {
        declaration: Some(&owner),
        callable: target.signature.generics.as_ref(),
    };
    let Some(conformances) = discharge_generic_conformance_obligations(ctx, &domains, &obligation_bindings, call_range) else {
        if std::env::var_os("TELOS_DEBUG_TY").is_some() {
            eprintln!("[OWNERSPEC] {} discharge failed at {call_range:?}", callable.selector.encode());
        }
        return;
    };
    ctx.publish_call_specialization(
        expression,
        crate::checker::analysis::CallSpecialization {
            callable: callable.clone(),
            bindings: bindings.into_iter().collect::<Vec<_>>().into_boxed_slice(),
            conformances,
        },
    );
}

pub(crate) fn apply_resolved_callable(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
) -> CallCheckResult {
    if let Some(expression) = ctx.current_expression_id() {
        ctx.begin_checked_case_call_argument_capture(expression);
    }
    let mut result = apply_resolved_callable_unnormalized(ctx, target, premise, arguments, expected, call_range);
    if std::env::var_os("TELOS_DEBUG_TY").is_some() && target.signature.selector.encode().starts_with('*') {
        eprintln!(
            "[APPLY *] {:?} {:?}",
            result.knowledge.ty().map(|t| (ctx.store.format_type(t), ctx.store.get(t).clone())),
            result.knowledge
        );
    }
    // A result such as `Quantity<<K as ProductKind<R>>::Output, N>` is
    // concrete once its projection subjects are; publish the normalized
    // type so later dispatch and conformance proofs see `Quantity<Length, N>`.
    if let Some(ty) = result.knowledge.ty()
        && mentions_associated_projection(ctx.store, ty)
        && let Some(normalized) = {
            let normalized = crate::checker::iteration::normalize_projection(ctx, ty);
            if std::env::var_os("TELOS_DEBUG_TY").is_some() {
                eprintln!("[NORM] {} -> {:?}", ctx.store.format_type(ty), normalized);
            }
            match normalized {
                crate::types::projection::ProjectionNormalizationResult::BudgetExceeded(report) => {
                    ctx.record_terminal_status(AnalysisStatus::BudgetExceeded(report));
                    None
                }
                crate::types::projection::ProjectionNormalizationResult::Cancelled => {
                    ctx.record_terminal_status(AnalysisStatus::Cancelled);
                    None
                }
                _ => normalized.type_id(),
            }
        }
        && normalized != ty
    {
        result.knowledge = result.knowledge.map_type(|_| normalized);
    }
    if let Some(ty) = result.knowledge.ty() {
        let normalized = ctx.normalize_static_type_applications_deep(ty);
        if normalized != ty {
            result.knowledge = result.knowledge.map_type(|_| normalized);
        }
    }
    if let Some(expression) = ctx.current_expression_id()
        && ctx.peek_checked_case_call_transfer(expression).is_some()
        && !checked_case_call_result_remains_exact(ctx, expression, &result)
    {
        ctx.discard_checked_case_call_transfer(expression);
        result.local_type = None;
    }
    result
}

fn checked_case_call_result_remains_exact(ctx: &CheckingContext<'_>, expression: crate::identity::ExpressionId, result: &CallCheckResult) -> bool {
    use crate::types::rigid::LocalType;
    use crate::types::store::StaticArgument;

    if !result.status.is_ready() || result.causal_invalidity != CausalInvalidity::Clean {
        return false;
    }
    let Some(transfer) = ctx.peek_checked_case_call_transfer(expression) else {
        return false;
    };
    if result.callable.as_ref() != Some(&transfer.target) {
        return false;
    }
    let Some(specialization) = ctx.peek_call_specialization(expression) else {
        return false;
    };
    if specialization.callable != transfer.target {
        return false;
    }
    let Some(StaticArgument::Term(specialized_type)) = specialization
        .bindings
        .iter()
        .find_map(|(parameter, argument)| (*parameter == transfer.binder).then_some(argument))
    else {
        return false;
    };
    if result.knowledge.ty() != Some(*specialized_type) {
        return false;
    }
    let Some(LocalType::Rigid(result_rigid)) = result.local_type.as_ref() else {
        return false;
    };
    let Some(case_witness) = ctx.active_case_witness.as_ref() else {
        return false;
    };
    if !case_witness.allows_call_transfer(expression, ctx.closure_capture_depth()) {
        return false;
    }
    let Some((match_expression, arm_index, case)) = case_witness.transfer_subject(ctx.closure_capture_depth()) else {
        return false;
    };
    match_expression == transfer.match_expression
        && match_expression.owner == expression.owner
        && arm_index == transfer.arm_index
        && case.variant == transfer.variant
        && case.rigid_for(transfer.constructor_parameter) == Some(*result_rigid)
}

/// Reports whether `ty` is, or structurally contains, an associated projection
/// that normalization may resolve.
pub(super) fn mentions_associated_projection(store: &crate::types::store::TypeStore, ty: TypeId) -> bool {
    use crate::types::store::AnonymousTupleRemainder;
    match store.get(ty) {
        crate::types::TypeData::AssociatedProjection(_) | crate::types::TypeData::TypeMemberProjection(_) => true,
        crate::types::TypeData::Applied { arguments, .. } => arguments.iter().any(|argument| match argument {
            crate::types::store::StaticArgument::Term(argument_ty) => mentions_associated_projection(store, *argument_ty),
            _ => false,
        }),
        crate::types::TypeData::Tuple(tuple) => {
            tuple.elements.iter().any(|element| mentions_associated_projection(store, element.ty))
                || matches!(tuple.positional_remainder, AnonymousTupleRemainder::Typed(rem) if mentions_associated_projection(store, rem))
                || matches!(tuple.labeled_remainder, AnonymousTupleRemainder::Typed(rem) if mentions_associated_projection(store, rem))
        }
        crate::types::TypeData::Pack(pack) => {
            pack.elements.iter().any(|element| mentions_associated_projection(store, element.ty))
                || matches!(pack.positional_remainder, AnonymousTupleRemainder::Typed(rem) if mentions_associated_projection(store, rem))
                || matches!(pack.labeled_remainder, AnonymousTupleRemainder::Typed(rem) if mentions_associated_projection(store, rem))
        }
        crate::types::TypeData::TupleFromPacks { positionals, labeled }
        | crate::types::TypeData::PackFromPacks { positionals, labeled }
        | crate::types::TypeData::CompleteTypePack { positionals, labeled } => {
            mentions_associated_projection(store, *positionals) || mentions_associated_projection(store, *labeled)
        }
        crate::types::TypeData::TypePack(elements) => elements.iter().any(|&element| mentions_associated_projection(store, element)),
        crate::types::TypeData::LabeledTypePack(elements) => elements.iter().any(|element| mentions_associated_projection(store, element.element)),
        crate::types::TypeData::OpenTypePack { fixed, remainder } => {
            fixed.iter().any(|&element| mentions_associated_projection(store, element))
                || matches!(remainder, AnonymousTupleRemainder::Typed(rem) if mentions_associated_projection(store, *rem))
        }
        crate::types::TypeData::OpenLabeledTypePack { fixed, remainder } => {
            fixed.iter().any(|element| mentions_associated_projection(store, element.element))
                || matches!(remainder, AnonymousTupleRemainder::Typed(rem) if mentions_associated_projection(store, *rem))
        }
        crate::types::TypeData::TypePackConcat(segments) | crate::types::TypeData::LabeledTypePackConcat(segments) => {
            segments.iter().any(|&segment| mentions_associated_projection(store, segment))
        }
        crate::types::TypeData::Record(row_id) => {
            let row = store.record_row(*row_id);
            row.fields.iter().any(|field| mentions_associated_projection(store, field.ty))
        }
        crate::types::TypeData::Union(members) | crate::types::TypeData::Intersection(members) => {
            members.iter().any(|&member| mentions_associated_projection(store, member))
        }
        crate::types::TypeData::Callable(callable) => {
            callable.parameters.iter().any(|parameter| mentions_associated_projection(store, parameter.ty))
                || mentions_associated_projection(store, callable.return_type)
        }
        _ => false,
    }
}

/// Applies a send whose surface row is a certified multi-arm typed route.
///
/// Arguments are analyzed exactly once. The route layer then decides, from
/// argument types only (never the expected result), whether one arm is
/// selected for every admitted runtime state. A static arm is checked exactly
/// like an ordinary call to that arm; otherwise the send is a residual runtime
/// selection whose result is the union of least-covering arm results.
fn apply_route_call(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    route: &std::sync::Arc<crate::routes::DeclaredRouteSet>,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
) -> CallCheckResult {
    use crate::routes::{RouteApplication, RouteApplicationError, RouteArgument, RouteRelationEnv};

    let mut entry_target = target.clone();
    entry_target.signature.route = None;

    // A Dynamic primary declaration may coexist with a certified typed route
    // as its open runtime fallback. It is not itself a route arm: static typed
    // arguments select the certified arms, while dynamic or uncovered inputs
    // retain the primary callable's declared behavior.
    let fallback_target = target.callable.as_ref().and_then(|callable| {
        if !callable.local.is_primary() {
            return None;
        }
        let semantic = ctx.resolve_callable_signature(callable)?.clone();
        if !semantic.declared_return.is_dynamic()
            || semantic.parameters.is_empty()
            || !semantic.parameters.iter().all(|parameter| parameter.declared_type.is_dynamic())
        {
            return None;
        }
        let mut signature = super::declaration_signature::project_semantic_signature(&semantic);
        signature.route = None;
        if let Some(specialization) = target.specialization.as_ref() {
            signature = ctx
                .specialize_dispatch_signature(specialization.receiver, &specialization.declaring_owner, signature)
                .map(|(signature, _)| signature)
                .unwrap_or_else(|_| super::declaration_signature::project_semantic_signature(&semantic));
            signature.route = None;
        }
        let mut fallback = target.clone();
        fallback.signature = signature;
        fallback.callable = Some(callable.clone());
        fallback.target = Some(crate::identity::InvocationTargetId::Behavioral(callable.clone()));
        Some(fallback)
    });

    let parameters = route.arms[0].signature.parameters.clone();
    // Arms are stored as declared. Read each through the same receiver
    // specialization the entry projection received, so `Self` and owner
    // generics in an arm denote the receiver's types.
    let arm_signatures = route
        .arms
        .iter()
        .map(|arm| match target.specialization.as_ref() {
            Some(specialization) => ctx
                .specialize_dispatch_signature(specialization.receiver, &specialization.declaring_owner, arm.signature.clone())
                .map_or_else(|_| arm.signature.clone(), |(signature, _)| signature),
            None => arm.signature.clone(),
        })
        .collect::<Vec<_>>();
    let Ok(plan) = bind_static_arguments(arguments, &parameters) else {
        // Shape failures are diagnosed against the entry projection: every arm
        // shares the selector-fixed shape.
        return apply_resolved_callable_unnormalized_inner(ctx, &entry_target, premise, arguments, expected, call_range, false, false);
    };

    let mut typed_arguments = Vec::with_capacity(arguments.len());
    for (index, argument) in arguments.iter().copied().enumerate() {
        let slot = plan
            .bindings
            .iter()
            .find(|binding| binding.argument_index == index)
            .map(|binding| binding.parameter_index);
        // A shared slot type is a sound contextual expectation; a
        // discriminating slot synthesizes so the route can select.
        let common = slot.and_then(|slot| {
            let first = route.arms[0].signature.parameters.get(slot)?.ty.ty()?;
            route
                .arms
                .iter()
                .all(|arm| arm.signature.parameters.get(slot).and_then(|parameter| parameter.ty.ty()) == Some(first))
                .then_some(first)
        });
        let argument_expected = common
            .map(|ty| ExpectedType::proper_from(ty, ExpectationOrigin::CallableSignature))
            .unwrap_or_default();
        typed_arguments.push(analyze_application_argument(ctx, argument, &argument_expected));
    }
    let pre_analyzed = arguments
        .iter()
        .enumerate()
        .map(|(index, argument)| ApplicationArgument::PreAnalyzed {
            label: argument.label(),
            typed: &typed_arguments[index],
            source_expression: argument.checked_source_expression(),
            range: argument.range(),
        })
        .collect::<Vec<_>>();

    let mut route_arguments = vec![RouteArgument::Ignored; parameters.len()];
    let mut incomplete = false;
    for binding in &plan.bindings {
        let typed = &typed_arguments[binding.argument_index];
        route_arguments[binding.parameter_index] = match &typed.knowledge {
            TypeKnowledge::Known(evidence) => {
                // A `Self` argument is an instance of its owner: select and
                // prove coverage through that upper bound.
                let ty = evidence.ty();
                let owner = match ctx.store.get(ty) {
                    crate::types::TypeData::SelfType(term) if term.role == crate::types::parameter::SelfRole::InstanceType => Some(term.owner.clone()),
                    _ => None,
                };
                RouteArgument::Static(owner.map_or(ty, |owner| ctx.store.nominal(owner)))
            }
            TypeKnowledge::Dynamic(_) => RouteArgument::Dynamic,
            TypeKnowledge::Unknown(_) => {
                incomplete = true;
                RouteArgument::Ignored
            }
        };
    }
    if incomplete
        || typed_arguments
            .iter()
            .any(|typed| !typed.status.is_ready() && !matches!(typed.status, AnalysisStatus::DynamicBoundary(_)))
    {
        // An unresolved argument already carries its own cause; do not add
        // route diagnostics on top of it.
        return analyze_unresolved_application(ctx, premise, &pre_analyzed, UnresolvedApplicationReason::PremiseUnknown);
    }
    if route_arguments.iter().any(|argument| matches!(argument, RouteArgument::Dynamic))
        && let Some(fallback) = fallback_target.as_ref()
    {
        return apply_resolved_callable_unnormalized_inner(ctx, fallback, premise, &pre_analyzed, expected, call_range, false, false);
    }

    let application = {
        let mut env = RouteRelationEnv {
            store: ctx.store,
            hierarchy: &ctx.hierarchy,
        };
        crate::routes::apply_route(&mut env, route, &route_arguments)
    };
    if matches!(&application, Err(RouteApplicationError::NoArm | RouteApplicationError::Uncovered { .. }))
        && let Some(fallback) = fallback_target.as_ref()
    {
        return apply_resolved_callable_unnormalized_inner(ctx, fallback, premise, &pre_analyzed, expected, call_range, false, false);
    }
    match application {
        Ok(RouteApplication::Static { arm }) => {
            let signature = arm_signatures[arm].clone();
            let selected_arm = &route.arms[arm];
            let retain_dispatch_provenance = matches!(target.authority, CallTargetAuthority::ExactDispatch);
            if retain_dispatch_provenance {
                ctx.dependencies.insert(selected_arm.source_callable.clone());
                ctx.record_consumed_callable_signature(&selected_arm.source_callable, &signature);
            }
            let mut arm_target = entry_target.clone();
            if retain_dispatch_provenance {
                arm_target.callable = Some(selected_arm.source_callable.clone());
                arm_target.target = Some(crate::identity::InvocationTargetId::Behavioral(selected_arm.source_callable.clone()));
            } else {
                arm_target.callable = None;
                arm_target.target = None;
            }
            arm_target.signature = signature;
            arm_target.signature.route = None;

            let mut route_tuple_observation = None;
            if retain_dispatch_provenance
                && pre_analyzed.len() == 1
                && typed_arguments[0].status.is_ready()
                && typed_arguments[0].causal_invalidity == CausalInvalidity::Clean
                && ctx.owning_cause_for_current_expression().is_none()
                && let Some(entry_signature) = ctx.resolve_callable_signature(&selected_arm.source_callable)
            {
                let contract = crate::core_surface::tuple_calls::tuple_selected_route_contract(
                    ctx.store,
                    &selected_arm.source_callable,
                    entry_signature,
                    &selected_arm.signature,
                );
                if let Some(contract) = contract {
                    match super::static_key_read::observe_tuple_at_key(ctx, &arm_target, premise, pre_analyzed[0], &typed_arguments[0], contract) {
                        Ok(Some(mut row)) => {
                            row.requires_executable_result = crate::core_surface::tuple_calls::mandatory_tuple_at_result(ctx, &row).is_some();
                            if let Some((_, result)) = row.recipe_types() {
                                arm_target.signature.return_type = arm_target.signature.return_type.map_type(|_| result);
                            } else if row.contract().operation() == crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice
                                && row.is_uninhabited()
                            {
                                let never = ctx.store.never();
                                arm_target.signature.return_type = arm_target.signature.return_type.map_type(|_| never);
                            } else {
                                match super::static_key_read::normalize_runtime_tuple_subscript_result(ctx, &row) {
                                    Ok(Some(result)) => {
                                        arm_target.signature.return_type = arm_target.signature.return_type.map_type(|_| result);
                                    }
                                    Ok(None) => {}
                                    Err(status) => ctx.record_call_status(status),
                                }
                            }
                            route_tuple_observation = Some(std::sync::Arc::new(row));
                        }
                        Ok(None) => {}
                        Err(status) => ctx.record_call_status(status),
                    }
                }
            }

            let mut call_result = apply_resolved_callable_unnormalized_inner(
                ctx,
                &arm_target,
                premise,
                &pre_analyzed,
                expected,
                call_range,
                false,
                route_tuple_observation.is_some(),
            );
            if call_result.status.is_ready() && call_result.causal_invalidity == CausalInvalidity::Clean && route_tuple_observation.is_some() {
                call_result.tuple_at_source_observation = route_tuple_observation;
            }
            if arm_signatures.len() > 1 {
                // Static arm selection narrows the call's checked return knowledge
                // to the selected arm, while `Site` must still reflect every
                // non-generic arm admitted by the route entry (`CheckSuperSite`).
                let site_arm_indices = arm_signatures
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, sig)| (idx == arm || sig.generics.is_none()).then_some(idx))
                    .collect::<Vec<_>>();
                let mut route_site = proven_send_contract_for_target(ctx, &arm_target, &call_result.knowledge);
                let joined_sig = join_route_arm_signature(ctx, &arm_signatures, &site_arm_indices, &site_arm_indices);
                let mut site_target = entry_target;
                site_target.callable = arm_target.callable.clone();
                site_target.target = arm_target.target.clone();
                let site_knowledge = joined_sig.return_type.clone();
                site_target.signature = joined_sig;
                let joined_contract = proven_send_contract_for_target(ctx, &site_target, &site_knowledge);
                if joined_contract.arguments.is_some() {
                    route_site.arguments = joined_contract.arguments;
                }
                if joined_contract.result.is_some() {
                    route_site.result = joined_contract.result;
                }
                ctx.stage_proven_call(route_site);
            }
            call_result
        }
        Ok(RouteApplication::Residual { candidates, results, .. }) => {
            // Residual contract: each slot admits the union of candidate slot
            // types (coverage is already proven), and the caller sees the union
            // of least-covering results (TD-RESULT).
            let residual = join_route_arm_signature(ctx, &arm_signatures, &candidates, &results);
            let mut residual_target = entry_target;
            if matches!(target.authority, CallTargetAuthority::ExactDispatch) {
                let entry = route.entry.primary_callable();
                residual_target.callable = Some(entry.clone());
                residual_target.target = Some(crate::identity::InvocationTargetId::Behavioral(entry));
            } else {
                residual_target.callable = None;
                residual_target.target = None;
            }
            residual_target.signature = residual;
            residual_target.signature.route = None;
            apply_resolved_callable_unnormalized_inner(ctx, &residual_target, premise, &pre_analyzed, expected, call_range, false, false)
        }
        Err(error) => {
            let selector = route.entry.selector.encode();
            let describe = |store: &TypeStore, types: &[TypeId]| types.iter().map(|&ty| store.format_type(ty)).collect::<Vec<_>>().join(", ");
            let arguments_text = describe(
                ctx.store,
                &route_arguments
                    .iter()
                    .filter_map(|argument| match argument {
                        RouteArgument::Static(ty) => Some(*ty),
                        _ => None,
                    })
                    .collect::<Vec<_>>(),
            );
            let (code, message) = match error {
                RouteApplicationError::NoArm => (
                    DiagnosticCode::RouteNoApplicableArm,
                    format!("no typed arm of `{selector}` accepts arguments ({arguments_text})"),
                ),
                RouteApplicationError::Uncovered { atom } => (
                    DiagnosticCode::RouteUncovered,
                    format!(
                        "typed arms of `{selector}` do not cover argument state ({}) of ({arguments_text})",
                        describe(ctx.store, &atom)
                    ),
                ),
                RouteApplicationError::AtomLimit => (
                    DiagnosticCode::RouteUncovered,
                    format!("coverage of `{selector}` for arguments ({arguments_text}) exceeds the route coverage budget"),
                ),
                RouteApplicationError::Undecided => (
                    DiagnosticCode::RouteUncovered,
                    format!("typed arm selection of `{selector}` for arguments ({arguments_text}) could not be decided"),
                ),
            };
            let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, call_range));
            let mut result = analyze_unresolved_application(ctx, premise, &pre_analyzed, UnresolvedApplicationReason::DispatchMissing);
            if let Some(cause) = cause {
                result.status = AnalysisStatus::Invalid(cause);
                result.causal_invalidity = result.causal_invalidity.join(CausalInvalidity::One(cause));
            }
            result
        }
    }
}

fn join_route_arm_signature(ctx: &mut CheckingContext<'_>, arm_signatures: &[CallableSignature], candidates: &[usize], results: &[usize]) -> CallableSignature {
    let mut joined = arm_signatures[candidates[0]].clone();
    for (slot, parameter) in joined.parameters.iter_mut().enumerate() {
        if parameter.rest != RestMode::None {
            continue;
        }
        let types = candidates
            .iter()
            .filter_map(|&arm| arm_signatures[arm].parameters.get(slot).and_then(|parameter| parameter.ty.ty()))
            .collect::<Vec<_>>();
        let ty = ctx.store.union(&types);
        *parameter = CallableParameter {
            ty: TypeKnowledge::assumed(ty, EvidenceOrigin::CallableSignature),
            contract: crate::dispatch::CallableParameterContract::Fixed(TypeKnowledge::assumed(ty, EvidenceOrigin::CallableSignature)),
            ..parameter.clone()
        };
    }
    let result_types = results.iter().filter_map(|&arm| arm_signatures[arm].return_type.ty()).collect::<Vec<_>>();
    joined.return_type = if result_types.len() == results.len() && !result_types.is_empty() {
        TypeKnowledge::assumed(ctx.store.union(&result_types), EvidenceOrigin::CallableSignature)
    } else {
        TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)
    };
    joined
}

fn proven_send_contract_for_target(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    result_knowledge: &TypeKnowledge,
) -> crate::caller_contract::ProvenSendContract {
    proven_send_contract_for_target_with_specialization(ctx, target, result_knowledge, true)
}

pub(crate) fn proven_send_contract_for_target_with_specialization(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    result_knowledge: &TypeKnowledge,
    apply_specialization: bool,
) -> crate::caller_contract::ProvenSendContract {
    let instantiation = if apply_specialization {
        ctx.current_expression_id().and_then(|id| ctx.peek_call_specialization(id)).map(|spec| {
            let mut inst = crate::types::instantiation::GenericInstantiation::default();
            for (param, arg) in spec.bindings.iter() {
                match *arg {
                    crate::types::store::StaticArgument::Term(ty) => inst.bind_type(*param, ty),
                    crate::types::store::StaticArgument::RecordRow(row) => inst.bind_row(*param, row),
                    crate::types::store::StaticArgument::Value(value) => inst.bind_value(*param, value),
                    crate::types::store::StaticArgument::DynamicType => inst.bind_dynamic(*param),
                }
            }
            inst
        })
    } else {
        None
    };
    let materialize_exportable = |ctx: &mut CheckingContext<'_>, ty: Option<TypeId>| -> Option<TypeId> {
        let ty = ty?;
        let ty = if let Some(inst) = instantiation.as_ref() {
            crate::types::instantiation::materialize_type(
                ctx.store,
                ty,
                inst,
                crate::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
            )
            .unwrap_or(ty)
        } else {
            ty
        };
        let ty = ctx.normalize_static_type_applications_deep(ty);
        (ctx.store.is_proper_type(ty) && crate::metadata::export::MetadataExporter::is_type_form_exportable(ctx.store, ty)).then_some(ty)
    };
    let any = ctx.store.any();
    let mut positionals = Vec::new();
    let mut labeled = Vec::new();
    let mut positional_remainder = crate::types::store::AnonymousTupleRemainder::None;
    let mut labeled_remainder = crate::types::store::AnonymousTupleRemainder::None;
    let mut complete_rest: Option<TypeId> = None;

    for parameter in &target.signature.parameters {
        let ty = materialize_exportable(ctx, parameter.ty.ty()).unwrap_or(any);
        match parameter.rest {
            RestMode::None => {
                let elem = crate::types::store::PackTypeElement {
                    label: parameter.external_label.as_deref().map(Box::from),
                    ty,
                };
                if parameter.external_label.is_some() {
                    labeled.push(elem);
                } else {
                    positionals.push(elem);
                }
            }
            RestMode::Positional => {
                positional_remainder = crate::types::store::AnonymousTupleRemainder::Typed(ty);
            }
            RestMode::Labeled => {
                labeled_remainder = crate::types::store::AnonymousTupleRemainder::Typed(ty);
            }
            RestMode::Complete => {
                complete_rest = Some(ty);
            }
        }
    }

    let arguments = if positionals.is_empty() && labeled.is_empty() && complete_rest.is_some() {
        complete_rest
    } else if complete_rest.is_some() {
        Some(ctx.store.classifier_of_kind(KindId::COMPLETE_TYPE_PACK))
    } else {
        positionals.extend(labeled);
        ctx.store
            .open_pack(positionals.into_boxed_slice(), positional_remainder, labeled_remainder)
            .ok()
    };

    let result = materialize_exportable(ctx, result_knowledge.ty().or_else(|| target.signature.return_type.ty()));
    crate::caller_contract::ProvenSendContract { arguments, result }
}

fn apply_resolved_callable_unnormalized(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
) -> CallCheckResult {
    apply_resolved_callable_unnormalized_inner(ctx, target, premise, arguments, expected, call_range, true, false)
}

#[allow(clippy::too_many_arguments)]
fn apply_resolved_callable_unnormalized_inner(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
    allow_route_dispatch: bool,
    skip_tuple_preparation: bool,
) -> CallCheckResult {
    if allow_route_dispatch {
        if let Some(route) = target.signature.route.clone()
            && !target.access_denied
        {
            return apply_route_call(ctx, target, &route, premise, arguments, expected, call_range);
        }
        if let Some(callable) = target.callable.as_ref()
            && callable.local.is_primary()
            && matches!(target.authority, CallTargetAuthority::ExactDispatch)
        {
            let effective_route = target
                .specialization
                .as_ref()
                .and_then(|specialization| ctx.store.nominal_origin_declaration(specialization.receiver).cloned())
                .or_else(|| callable.try_declaration_owner().cloned())
                .and_then(|receiver| {
                    ctx.dispatch_ref()
                        .effective_route(&receiver, callable.side, &callable.selector)
                        .map(|route| route.surface_route())
                });
            if let Some(route) = effective_route {
                return apply_route_call(ctx, target, &route, premise, arguments, expected, call_range);
            }
            if let Some(route) = ctx.module_route_for(callable) {
                return apply_route_call(ctx, target, &route, premise, arguments, expected, call_range);
            }
        }
    }
    if target.access_denied {
        let mut result = analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchInaccessible);
        let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::MemberInaccessible,
            format!("member `{}` is not accessible from this declaration", target.signature.selector.encode()),
            call_range,
        ));
        if let Some(cause) = cause {
            result.status = AnalysisStatus::Invalid(cause);
            result.causal_invalidity = result.causal_invalidity.join(CausalInvalidity::One(cause));
        }
        return result;
    }
    if let Some(callable) = target.callable.as_ref() {
        ctx.dependencies.insert(callable.clone());
    }
    ctx.begin_call_causal_capture();
    if let (Some(callable), Some(call_id), Some(specialization)) = (target.callable.clone(), ctx.current_expression_id(), target.specialization.as_ref()) {
        let selection = ctx.record_derivation(
            crate::explain::ExplanationStep::CallableSelection {
                callable: callable.clone(),
                receiver: specialization.receiver,
                declaring_owner: specialization.declaring_owner.clone(),
                specialization_path: specialization.path.iter().map(|step| step.owner.clone()).collect(),
            },
            crate::explain::DerivationRule::CallableSelection,
            EvidenceStatus::Established,
            EvidenceOrigin::DeclarationSemantics,
            vec![crate::explain::EvidenceRef::TypeId(specialization.receiver)],
            premise.explanation.into_iter().collect(),
        );
        let kind = ctx.record_derivation(
            crate::explain::ExplanationStep::CallableKind {
                callable: callable.clone(),
                kind: target.signature.kind,
            },
            crate::explain::DerivationRule::CallableSelection,
            EvidenceStatus::Established,
            target_fixed_return_origin(target),
            Vec::new(),
            vec![selection],
        );
        let mut root = kind;
        if let Some(unspecialized_ty) = specialization.unspecialized_return.ty() {
            let declared_return = ctx.record_derivation(
                crate::explain::ExplanationStep::CallableReturn {
                    callable: callable.clone(),
                    ty: unspecialized_ty,
                },
                crate::explain::DerivationRule::CallableReturn,
                specialization.unspecialized_return.status().unwrap_or(EvidenceStatus::Assumed),
                specialization.unspecialized_return.origin().unwrap_or(EvidenceOrigin::CallableSignature),
                vec![crate::explain::EvidenceRef::TypeId(unspecialized_ty)],
                vec![kind],
            );
            root = declared_return;
            if let Some(resolved_ty) = target.signature.return_type.ty() {
                if resolved_ty != unspecialized_ty {
                    root = ctx.record_derivation(
                        crate::explain::ExplanationStep::SelfTypeSpecialization {
                            self_ty: unspecialized_ty,
                            receiver: specialization.receiver,
                            resolved: resolved_ty,
                        },
                        crate::explain::DerivationRule::SelfSpecialization,
                        target.signature.return_type.status().unwrap_or(EvidenceStatus::Established),
                        target_fixed_return_origin(target),
                        vec![
                            crate::explain::EvidenceRef::TypeId(unspecialized_ty),
                            crate::explain::EvidenceRef::TypeId(resolved_ty),
                        ],
                        vec![declared_return],
                    );
                }
            }
        }
        let _ = call_id;
        ctx.record_call_dependency(CausalInvalidity::Clean, Some(root));
    }
    let mut restored_target = None;
    if target.signature.generics.is_none()
        && target.signature.phantom_generic_arity > 0
        && ctx
            .explicit_method_type_arguments
            .get(&call_range)
            .is_some_and(|explicit| !explicit.is_empty() && explicit.len() <= target.signature.phantom_generic_arity)
        && let Some(callable) = target.callable.as_ref()
        && let Some(generics) = canonical_callable_generics(ctx, callable)
    {
        let mut updated = target.clone();
        updated.signature.phantom_generic_arity = 0;
        updated.signature.generics = Some(generics);
        restored_target = Some(updated);
    }
    let target = restored_target.as_ref().unwrap_or(target);
    let prepared = if skip_tuple_preparation {
        None
    } else {
        prepare_tuple_application(ctx, target, premise, arguments)
    };
    let pre_analyzed;
    let mut refined;
    let mut tuple_at_source_observation = None;
    let (target, arguments) = if let Some((ref typed, observation)) = prepared {
        let argument = arguments[0];
        pre_analyzed = [ApplicationArgument::PreAnalyzed {
            label: argument.label(),
            typed,
            source_expression: argument.checked_source_expression(),
            range: argument.range(),
        }];
        refined = target.clone();
        if let Some(row) = observation {
            if (row.requires_executable_result() || ctx.phase != crate::checker::context::EvaluationPhase::Runtime)
                && let Some((_, result)) = row.recipe_types()
            {
                refined.signature.return_type = refined.signature.return_type.map_type(|_| result);
            }
            tuple_at_source_observation = Some(std::sync::Arc::new(row));
        }
        (&refined, pre_analyzed.as_slice())
    } else {
        (target, arguments)
    };
    let has_gens = target_has_generic_domains(ctx, target);
    let (knowledge, symbolic_result) = if has_gens {
        let result = apply_generic_callable(ctx, target, premise, arguments, expected, call_range);
        let symbolic_result = ctx
            .current_expression_id()
            .and_then(|expression| ctx.take_symbolic_inference_result(expression));
        (cap_result_to_premise_authority(target, premise, result, call_range), symbolic_result)
    } else {
        (apply_non_generic_callable(ctx, target, premise, arguments, call_range), None)
    };
    // Intrinsic construction preserves structural type identity. Keep inference's
    // nominal binder template private and publish the canonical proper Pack.
    let knowledge = if let Some(crate::identity::InvocationTargetId::DataConstructor(constructor)) = &target.target
        && ctx.declarations.intrinsic_runtime_owner(&constructor.owner) == Some(crate::declarations::IntrinsicRuntimeOwner::Pack)
    {
        knowledge.map_type(|ty| {
            let Some((_, arguments)) = ctx.store.applied_nominal_static_parts(ty) else {
                return ty;
            };
            let [crate::types::store::StaticArgument::Term(complete)] = arguments.as_slice() else {
                return ty;
            };
            let complete = *complete;
            let Ok(positionals) = ctx.store.project_positionals(complete) else {
                return ty;
            };
            let Ok(labeled) = ctx.store.project_labeled(complete) else { return ty };
            ctx.store.pack_from_packs(positionals, labeled).unwrap_or(ty)
        })
    } else {
        knowledge
    };
    if premise.status.is_ready() {
        finalize_owner_call_specialization(ctx, target, call_range);
    }
    let (captured_causal_invalidity, mut explanation_parents, captured_status, local_types) = ctx.end_call_causal_capture();
    let owning_cause = ctx.owning_cause_for_current_expression();
    let mut causal_invalidity = premise.causal_invalidity.join(captured_causal_invalidity);
    if let AnalysisStatus::Invalid(cause) = &premise.status {
        causal_invalidity = causal_invalidity.join(CausalInvalidity::One(*cause));
    }
    if let Some(AnalysisStatus::Invalid(cause)) = &captured_status {
        causal_invalidity = causal_invalidity.join(CausalInvalidity::One(*cause));
    }
    if let Some(cause) = owning_cause {
        causal_invalidity = causal_invalidity.join(CausalInvalidity::One(cause));
    }
    if let Some(explanation) = premise.explanation {
        if !explanation_parents.contains(&explanation) {
            explanation_parents.push(explanation);
        }
    }
    let status = owning_cause
        .map(AnalysisStatus::Invalid)
        .or(captured_status)
        .or_else(|| (!premise.status.is_ready()).then(|| premise.status.clone()))
        .unwrap_or_else(|| match &knowledge {
            TypeKnowledge::Dynamic(reason) => AnalysisStatus::DynamicBoundary(reason.clone()),
            _ => AnalysisStatus::Ready,
        });
    let mut status = status;
    ctx.finish_call_sequence_publication(&mut status, causal_invalidity);
    if let AnalysisStatus::Invalid(cause) = status {
        causal_invalidity = causal_invalidity.join(CausalInvalidity::One(cause));
    }
    let current_expression = ctx.current_expression_id();
    let case_call_transfer_context_active = ctx.active_case_witness.as_ref().is_some_and(|case| case.has_case_transfer_context());
    let can_transfer_case_result = current_expression.is_some_and(|expression| {
        ctx.active_case_witness
            .as_ref()
            .is_some_and(|case| case.allows_call_transfer(expression, ctx.closure_capture_depth()))
    });
    let local_type = if case_call_transfer_context_active && can_transfer_case_result && has_gens {
        let inferred_local_type = if status.is_ready() && causal_invalidity == CausalInvalidity::Clean && knowledge.ty().is_some() {
            opened_nominal_argument_result(ctx, &target.signature, arguments, &local_types)
                .or_else(|| local_type_from_arguments(ctx, knowledge.ty(), &local_types))
        } else {
            None
        };
        let call_transfer = checked_case_call_transfer(
            ctx,
            target,
            arguments,
            &knowledge,
            &status,
            causal_invalidity,
            inferred_local_type.as_ref(),
            &local_types,
        );
        if let (Some(expression), Some((transfer, local_type))) = (ctx.current_expression_id(), call_transfer) {
            ctx.publish_checked_case_call_transfer(expression, transfer);
            Some(local_type)
        } else {
            None
        }
    } else if case_call_transfer_context_active {
        // Only a checked generic call transfer can carry a case rigid out of
        // a call. Do not infer it from argument coincidences for other calls.
        None
    } else {
        local_type_from_arguments(ctx, knowledge.ty(), &local_types)
    };
    let proven_contract = proven_send_contract_for_target(ctx, target, &knowledge);
    ctx.stage_proven_call(proven_contract);
    let tuple_at_source_observation = if status.is_ready() && causal_invalidity == CausalInvalidity::Clean {
        tuple_at_source_observation
    } else {
        None
    };
    let result = CallCheckResult {
        knowledge,
        status,
        causal_invalidity,
        explanation_parents,
        callable: target.callable.clone(),
        local_type,
        symbolic_result,
        tuple_at_source_observation,
    };
    if !matches!(
        target.target,
        Some(crate::identity::InvocationTargetId::VariantConstructor(_) | crate::identity::InvocationTargetId::DataConstructor(_))
    ) {
        ctx.flow.invalidate_opaque_calls();
    }
    debug_assert_call_result_coherent(&result);
    result
}

fn meet_union_status(status: &mut Option<AnalysisStatus>, candidate: AnalysisStatus) {
    if candidate.is_ready() {
        return;
    }
    if status.as_ref().is_none_or(|current| candidate.precedence() > current.precedence()) {
        *status = Some(candidate);
    }
}

fn union_publication_knowledge(knowledge: TypeKnowledge, status: &AnalysisStatus) -> TypeKnowledge {
    if status.is_ready() {
        return knowledge;
    }
    match knowledge {
        TypeKnowledge::Dynamic(reason) => TypeKnowledge::Dynamic(reason),
        TypeKnowledge::Known(_) | TypeKnowledge::Unknown(_) => match status {
            AnalysisStatus::Blocked(_) | AnalysisStatus::BudgetExceeded(_) | AnalysisStatus::Cancelled => {
                TypeKnowledge::Unknown(UnknownReason::InferenceBlocked)
            }
            _ => TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause),
        },
    }
}

fn record_union_arm_explanation(
    ctx: &mut CheckingContext<'_>,
    receiver: TypeId,
    callable: Option<CallableId>,
    outcome: crate::explain::UnionArmOutcome,
    parents: Vec<ExplanationId>,
) -> ExplanationId {
    let (status, origin) = match &outcome {
        crate::explain::UnionArmOutcome::Dynamic { .. } => (EvidenceStatus::Assumed, EvidenceOrigin::DeclarationSemantics),
        crate::explain::UnionArmOutcome::Resolved => (EvidenceStatus::Established, EvidenceOrigin::DeclarationSemantics),
        _ => (EvidenceStatus::Assumed, EvidenceOrigin::DeclarationSemantics),
    };
    ctx.record_derivation(
        crate::explain::ExplanationStep::UnionArm { receiver, callable, outcome },
        crate::explain::DerivationRule::UnionArm,
        status,
        origin,
        vec![crate::explain::EvidenceRef::TypeId(receiver)],
        parents,
    )
}

fn emit_union_dispatch_failure(ctx: &mut CheckingContext<'_>, message: String, range: SourceRange) -> (AnalysisStatus, CausalInvalidity) {
    let cause = ctx
        .emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeMismatch,
            message,
            range,
        ))
        .unwrap_or_else(|| ctx.alloc_diagnostic_cause());
    (AnalysisStatus::Invalid(cause), CausalInvalidity::One(cause))
}

struct UnionGenericInferenceScope {
    context: crate::checker::inference::InferenceContextId,
    root: crate::checker::inference::InferenceFrameId,
    owns_context: bool,
    probe_frame: crate::checker::inference::InferenceFrameId,
    typed_arguments: Vec<TypedExpression>,
    expected_for_arms: ExpectedType,
}

impl UnionGenericInferenceScope {
    fn finish(self, ctx: &mut CheckingContext<'_>, status: &mut AnalysisStatus, causal: CausalInvalidity, all_found: bool) {
        let probe = super::sequence_publication::PublicationOwner(self.context, self.probe_frame);
        let root = super::sequence_publication::PublicationOwner(self.context, self.root);
        if all_found && status.is_ready() && matches!(causal, CausalInvalidity::Clean) {
            if let Err(failure) = ctx.accept_sequence_owner(probe) {
                *status = failure;
            }
            if self.owns_context && status.is_ready() {
                if let Err(failure) = ctx.accept_sequence_owner(root) {
                    *status = failure;
                }
            }
        } else {
            ctx.reject_sequence_owner(probe);
            if self.owns_context {
                ctx.reject_sequence_owner(root);
            }
        }
        if self.owns_context {
            ctx.pop_inference_frame(self.context, self.root);
            if let Some(session) = ctx.inference_session(self.context) {
                session.borrow_mut().close_frame(self.root);
            }
            ctx.finish_inference_context(self.context);
        }
    }
}

/// Pre-analyzes union arguments against one representative generic signature.
///
/// Generic receiver arms have distinct declaration-owned parameter ids even
/// when their callable shapes are equivalent. Comparing those ids as proper
/// types would reject compatible contextual closures before arm inference can
/// specialize them. Keep one symbolic argument product in one live context;
/// each arm then relates that product to its own fresh application variables.
fn prepare_union_generic_inference(
    ctx: &mut CheckingContext<'_>,
    arms: &[UnionCallArm],
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
) -> Option<UnionGenericInferenceScope> {
    if !arguments
        .iter()
        .any(|argument| argument.expression().is_some_and(|expression| matches!(expression, Expr::Block(_))))
    {
        return None;
    }
    let target = arms.iter().find_map(|arm| match arm {
        UnionCallArm::Found { target, .. } if target.signature.generics.as_ref().is_some_and(|generics| !generics.parameters.is_empty()) => Some(target),
        _ => None,
    })?;
    let generic_sig = target.signature.generics.as_ref()?.clone();
    let (context, root, owns_context) = match expected {
        ExpectedType::Inference { context, .. } => {
            let parent = ctx.current_inference_frame(*context)?;
            (*context, parent, false)
        }
        ExpectedType::Proper { ty, .. } => {
            let (context, root) = ctx.create_inference_context();
            ctx.push_inference_frame(context, root);
            let expected_for_arms = ExpectedType::inference_from(context, InferenceTerm::Canonical(*ty), ExpectationOrigin::GenericResult);
            return prepare_union_generic_inference_in_context(ctx, target, arguments, generic_sig, context, root, true, expected_for_arms);
        }
        ExpectedType::None => return None,
    };

    let expected_for_arms = expected.clone();
    prepare_union_generic_inference_in_context(ctx, target, arguments, generic_sig, context, root, owns_context, expected_for_arms)
}

#[allow(clippy::too_many_arguments)]
fn prepare_union_generic_inference_in_context(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    arguments: &[ApplicationArgument<'_>],
    generic_sig: crate::types::parameter::GenericSignature,
    context: crate::checker::inference::InferenceContextId,
    root: crate::checker::inference::InferenceFrameId,
    owns_context: bool,
    expected_for_arms: ExpectedType,
) -> Option<UnionGenericInferenceScope> {
    let Some(session_handle) = ctx.inference_session(context) else {
        if owns_context {
            ctx.pop_inference_frame(context, root);
            ctx.finish_inference_context(context);
        }
        return None;
    };
    let Some(probe_frame) = ctx.begin_inference_frame(context, root) else {
        if owns_context {
            ctx.pop_inference_frame(context, root);
            ctx.finish_inference_context(context);
        }
        return None;
    };
    ctx.push_inference_frame(context, probe_frame);
    let var_map = session_handle
        .borrow_mut()
        .instantiate_generic_signature_in_frame(&generic_sig, ctx.store, probe_frame);
    let binding_plan = match bind_static_arguments(arguments, &target.signature.parameters) {
        Ok(plan) => plan,
        Err(_) => {
            ctx.reject_sequence_owner(super::sequence_publication::PublicationOwner(context, probe_frame));
            ctx.pop_inference_frame(context, probe_frame);
            session_handle.borrow_mut().close_frame(probe_frame);
            if owns_context {
                ctx.pop_inference_frame(context, root);
                ctx.finish_inference_context(context);
            }
            return None;
        }
    };
    let call_id = ctx.current_expression_id();
    let mut typed_arguments = Vec::with_capacity(arguments.len());
    for (argument_index, argument) in arguments.iter().copied().enumerate() {
        let Some(binding) = binding_plan.bindings.iter().find(|binding| binding.argument_index == argument_index) else {
            continue;
        };
        let parameter = &target.signature.parameters[binding.parameter_index];
        let Some(parameter_ty) = parameter.ty.ty() else {
            ctx.reject_sequence_owner(super::sequence_publication::PublicationOwner(context, probe_frame));
            ctx.pop_inference_frame(context, probe_frame);
            session_handle.borrow_mut().close_frame(probe_frame);
            if owns_context {
                ctx.pop_inference_frame(context, root);
                ctx.finish_inference_context(context);
            }
            return None;
        };
        let parameter_term = session_handle.borrow().type_id_to_inference(parameter_ty, &var_map, ctx.store);
        let expected_term = session_handle.borrow().term_for_expected(&parameter_term);
        let argument_expected = session_handle.borrow().materialize_for_expected(&expected_term, ctx.store).map_or_else(
            || ExpectedType::inference_from(context, expected_term, ExpectationOrigin::GenericArgument),
            |ty| ExpectedType::proper_from(ty, ExpectationOrigin::GenericArgument),
        );
        let typed = analyze_application_argument_owned(
            ctx,
            argument,
            &argument_expected,
            Some(super::sequence_publication::PublicationOwner(context, probe_frame)),
            false,
        );
        record_generic_argument_capture(ctx, &typed);
        let explanation = typed.expression_id.and_then(|id| ctx.explanation_for_expression(id));
        let origin = match (call_id, typed.expression_id) {
            (Some(call), Some(argument_id)) => ConstraintOrigin::Argument {
                call,
                argument: argument_id,
                parameter_index: binding.parameter_index as u16,
            },
            _ => ConstraintOrigin::Explicit,
        };
        let symbolic_argument = typed
            .symbolic_result
            .as_ref()
            .filter(|result| result.context == context)
            .map(|result| result.term.clone());
        if let Some(symbolic_argument) = symbolic_argument {
            let symbolic_argument = session_handle.borrow().term_for_expected(&symbolic_argument);
            session_handle.borrow_mut().add_constraint_with_support(
                InferenceRelation::Subtype(symbolic_argument, parameter_term.clone()),
                origin.clone(),
                explanation,
                InferenceSupport::Assumed,
            );
        } else {
            session_handle
                .borrow_mut()
                .record_required_premise(&parameter_term, origin.clone(), &typed.knowledge, explanation);
            if let TypeKnowledge::Known(evidence) = &typed.knowledge {
                if let Some(support) = inference_support(&typed.knowledge) {
                    let argument_term = session_handle.borrow_mut().type_id_to_inference_for_argument(
                        evidence.ty(),
                        probe_frame,
                        &std::collections::HashMap::new(),
                        &|param, decl| ctx.is_declaration_type_parameter_in_scope(param, decl),
                        ctx.store,
                    );
                    session_handle.borrow_mut().add_constraint_with_support(
                        InferenceRelation::Subtype(argument_term, parameter_term),
                        origin,
                        explanation,
                        support,
                    );
                }
            } else if let TypeKnowledge::Unknown(reason) = &typed.knowledge {
                ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())));
            } else if let TypeKnowledge::Dynamic(reason) = &typed.knowledge {
                ctx.record_call_status(AnalysisStatus::DynamicBoundary(reason.clone()));
            }
        }
        typed_arguments.push(typed);
        if argument_index + 1 < arguments.len() {
            let _ = ctx.inference_session(context).map(|session| ctx.solve_inference(&mut session.borrow_mut()));
        }
    }
    let _ = ctx.inference_session(context).map(|session| ctx.solve_inference(&mut session.borrow_mut()));
    ctx.pop_inference_frame(context, probe_frame);
    session_handle.borrow_mut().close_frame(probe_frame);
    Some(UnionGenericInferenceScope {
        context,
        root,
        owns_context,
        probe_frame,
        typed_arguments,
        expected_for_arms,
    })
}

/// Applies one source call to every statically reachable union receiver arm.
/// Receiver dispatch is resolved before this function, while argument ASTs are
/// analyzed once and reused through `PreAnalyzed` application arguments.
pub(crate) fn apply_union_resolved_call(
    ctx: &mut CheckingContext<'_>,
    premise: &CallPremise,
    arms: &[UnionCallArm],
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    call_range: SourceRange,
    selector: &Selector,
) -> CallCheckResult {
    ctx.begin_call_causal_capture();

    let shared_scope = prepare_union_generic_inference(ctx, arms, arguments, expected);
    // A scalar key leaf has no sequence/tuple construction product to stage.
    // Do not manufacture an inference owner for it: exact Tuple lookup
    // observations require checked operands independent of pending owners.
    // Keep the ordinary publication gate for all other union applications,
    // including contextual/generic arguments and inherited pending owners.
    let canonical_scalar_key =
        shared_scope.is_none() && ctx.sequence_dependencies().is_empty() && !arms.is_empty() && arms.iter().all(|arm| {
            matches!(arm,
                UnionCallArm::Found { receiver, target }
                    if target.authority == CallTargetAuthority::ExactDispatch
                        && !target.access_denied
                        && target.callable.as_ref().is_some_and(|callable| {
                            callable.selector == *selector && ctx.resolve_callable_signature(callable).is_some_and(|signature| {
                                crate::core_surface::tuple_calls::tuple_callable_contract(ctx.store, callable, signature)
                                    .is_some_and(|contract| contract.operation() != crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice)
                            })
                        })
                        && target.specialization.as_ref().is_some_and(|s| s.receiver == *receiver)
            )
        }) && matches!(arguments, [ApplicationArgument::Positional { expression, .. }] if match expression {
            Expr::Int { .. } | Expr::Symbol(_) => true,
            Expr::Unary(unary) => matches!(unary.op, telos_ast::ast::UnaryOp::Plus | telos_ast::ast::UnaryOp::Minus)
                && matches!(&unary.expr, Expr::Int { .. }),
            Expr::Var { value, .. } => ctx.lookup_binding_info(value).is_some_and(|info| ctx.is_static_binding(info.id)),
            _ => false,
        });
    let argument_owner = (shared_scope.is_none() && !canonical_scalar_key).then(|| {
        let (context, frame) = ctx.create_inference_context();
        super::sequence_publication::PublicationOwner(context, frame)
    });
    let mut contextual_conflicts = Vec::new();
    let mut common_expectations = vec![None; arguments.len()];
    let mut expectation_counts = vec![0usize; arguments.len()];
    let mut found_counts = vec![0usize; arguments.len()];
    let mut expectation_conflicts = vec![false; arguments.len()];
    let typed_arguments = if let Some(scope) = shared_scope.as_ref() {
        scope.typed_arguments.clone()
    } else {
        for arm in arms {
            let UnionCallArm::Found { target, .. } = arm else {
                continue;
            };
            let Ok(plan) = bind_static_arguments(arguments, &target.signature.parameters) else {
                continue;
            };
            for argument_index in 0..arguments.len() {
                let Some(parameter) = parameter_for_argument(&plan, argument_index, &target.signature.parameters) else {
                    continue;
                };
                found_counts[argument_index] += 1;
                let Some(parameter_ty) = parameter.ty.ty() else {
                    continue;
                };
                expectation_counts[argument_index] += 1;
                match common_expectations[argument_index] {
                    None => common_expectations[argument_index] = Some(parameter_ty),
                    Some(common) if common != parameter_ty => expectation_conflicts[argument_index] = true,
                    Some(_) => {}
                }
            }
        }
        contextual_conflicts = arguments
            .iter()
            .enumerate()
            .filter_map(|(index, argument)| {
                (expectation_conflicts[index]
                    && found_counts[index] > 0
                    && expectation_counts[index] == found_counts[index]
                    && argument.expression().is_some_and(|expression| matches!(expression, Expr::Block(_))))
                .then_some(index)
            })
            .collect();

        let mut typed_arguments = Vec::with_capacity(arguments.len());
        for (index, argument) in arguments.iter().copied().enumerate() {
            let argument_expected = if contextual_conflicts.contains(&index) {
                ExpectedType::None
            } else if !expectation_conflicts[index] && expectation_counts[index] == found_counts[index] {
                common_expectations[index]
                    .map(|ty| ExpectedType::proper_from(ty, ExpectationOrigin::CallableSignature))
                    .unwrap_or_default()
            } else {
                ExpectedType::None
            };
            let typed = analyze_application_argument_owned(ctx, argument, &argument_expected, argument_owner, false);
            record_generic_argument_capture(ctx, &typed);
            typed_arguments.push(typed);
        }
        typed_arguments
    };
    let arm_expected = shared_scope
        .as_ref()
        .map(|scope| scope.expected_for_arms.clone())
        .unwrap_or_else(|| expected.clone());
    let pre_analyzed = arguments
        .iter()
        .enumerate()
        .map(|(index, argument)| {
            let label = match argument {
                ApplicationArgument::Labeled { label, .. } => Some(*label),
                _ => None,
            };
            ApplicationArgument::PreAnalyzed {
                label,
                typed: &typed_arguments[index],
                source_expression: argument.checked_source_expression(),
                range: argument.range(),
            }
        })
        .collect::<Vec<_>>();

    let context_cause = if contextual_conflicts.is_empty() {
        None
    } else {
        let positions = contextual_conflicts.iter().map(|index| (index + 1).to_string()).collect::<Vec<_>>().join(", ");
        let (status, causal) = emit_union_dispatch_failure(
            ctx,
            format!("union receiver arms require incompatible contextual closure expectations for argument position(s) {positions}"),
            call_range,
        );
        let cause = match status {
            AnalysisStatus::Invalid(cause) => cause,
            _ => unreachable!("union contextual conflict emits an error"),
        };
        ctx.record_call_dependency(causal, None);
        Some(cause)
    };

    let mut status = None;
    if !premise.status.is_ready() {
        meet_union_status(&mut status, premise.status.clone());
    }
    let mut causal_invalidity = premise.causal_invalidity;
    let mut explanation_parents = Vec::new();
    let mut publication_inputs = Vec::with_capacity(arms.len() + 1);
    let mut tuple_arm_observations = Vec::new();
    let mut first_callable = None;
    let mut have_callable = false;
    let mut callable_consistent = true;
    let mut first_specialization: Option<Option<crate::checker::analysis::CallSpecialization>> = None;
    let mut specialization_consistent = true;
    let mut all_found = true;
    let current_expression = ctx.current_expression_id();

    if !premise.status.is_ready() {
        publication_inputs.push(union_publication_knowledge(premise.knowledge.clone(), &premise.status));
    }

    for arm in arms {
        match arm {
            UnionCallArm::Found { receiver, target } => {
                if let Some(cause) = context_cause {
                    let arm_status = AnalysisStatus::Invalid(cause);
                    let arm_explanation = record_union_arm_explanation(
                        ctx,
                        *receiver,
                        target.callable.clone(),
                        crate::explain::UnionArmOutcome::ContextConflict,
                        Vec::new(),
                    );
                    explanation_parents.push(arm_explanation);
                    meet_union_status(&mut status, arm_status.clone());
                    causal_invalidity = causal_invalidity.join(CausalInvalidity::One(cause));
                    ctx.record_call_dependency(CausalInvalidity::One(cause), Some(arm_explanation));
                    publication_inputs.push(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause));
                    all_found = false;
                    continue;
                }

                if let Some(expression) = current_expression {
                    let _ = ctx.take_call_specialization(expression);
                }
                let arm_premise = CallPremise {
                    expression: premise.expression,
                    knowledge: premise.knowledge.map_type(|_| *receiver),
                    status: premise.status.clone(),
                    causal_invalidity: premise.causal_invalidity,
                    explanation: premise.explanation,
                };
                let result = apply_resolved_callable(ctx, target, &arm_premise, &pre_analyzed, &arm_expected, call_range);
                let arm_specialization = current_expression.and_then(|expression| ctx.take_call_specialization(expression));
                if result.status.is_ready() {
                    match &first_specialization {
                        None => first_specialization = Some(arm_specialization),
                        Some(existing) if existing != &arm_specialization => specialization_consistent = false,
                        Some(_) => {}
                    }
                } else {
                    specialization_consistent = false;
                }
                let outcome = if result.status.is_ready() {
                    crate::explain::UnionArmOutcome::Resolved
                } else {
                    crate::explain::UnionArmOutcome::Invalid
                };
                let arm_explanation = record_union_arm_explanation(ctx, *receiver, target.callable.clone(), outcome, result.explanation_parents.clone());
                explanation_parents.push(arm_explanation);
                for parent in result.explanation_parents.iter().copied() {
                    ctx.record_call_dependency(CausalInvalidity::Clean, Some(parent));
                }
                ctx.record_call_dependency(result.causal_invalidity, Some(arm_explanation));
                causal_invalidity = causal_invalidity.join(result.causal_invalidity);
                meet_union_status(&mut status, result.status.clone());
                if result.status.is_ready()
                    && result.causal_invalidity == CausalInvalidity::Clean
                    && let Some(row) = result.tuple_at_source_observation.as_ref()
                {
                    tuple_arm_observations.push((*receiver, row.clone()));
                }
                publication_inputs.push(union_publication_knowledge(result.knowledge, &result.status));
                if result.status.is_ready() {
                    if !have_callable {
                        first_callable = Some(result.callable);
                        have_callable = true;
                    } else if first_callable.as_ref().and_then(|callable| callable.as_ref()) != result.callable.as_ref() {
                        callable_consistent = false;
                    }
                } else {
                    all_found = false;
                }
            }
            UnionCallArm::Missing { receiver, visited_owners } => {
                let (arm_status, arm_causal) = emit_union_dispatch_failure(
                    ctx,
                    format!(
                        "union receiver arm `{}` does not support selector `{selector}`",
                        ctx.store.format_type(*receiver)
                    ),
                    call_range,
                );
                let cause = match arm_status {
                    AnalysisStatus::Invalid(cause) => cause,
                    _ => unreachable!("union missing arm emits an error"),
                };
                let arm_explanation = record_union_arm_explanation(
                    ctx,
                    *receiver,
                    None,
                    crate::explain::UnionArmOutcome::Missing {
                        visited_owners: visited_owners.clone(),
                    },
                    Vec::new(),
                );
                explanation_parents.push(arm_explanation);
                ctx.record_call_dependency(arm_causal, Some(arm_explanation));
                causal_invalidity = causal_invalidity.join(arm_causal);
                meet_union_status(&mut status, AnalysisStatus::Invalid(cause));
                publication_inputs.push(TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend));
                all_found = false;
            }
            UnionCallArm::Ambiguous { receiver } => {
                let (arm_status, arm_causal) = emit_union_dispatch_failure(
                    ctx,
                    format!("union receiver arm `{}` has ambiguous selector `{selector}`", ctx.store.format_type(*receiver)),
                    call_range,
                );
                let cause = match arm_status {
                    AnalysisStatus::Invalid(cause) => cause,
                    _ => unreachable!("union ambiguous arm emits an error"),
                };
                let arm_explanation = record_union_arm_explanation(ctx, *receiver, None, crate::explain::UnionArmOutcome::Ambiguous, Vec::new());
                explanation_parents.push(arm_explanation);
                ctx.record_call_dependency(arm_causal, Some(arm_explanation));
                causal_invalidity = causal_invalidity.join(arm_causal);
                meet_union_status(&mut status, AnalysisStatus::Invalid(cause));
                publication_inputs.push(TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend));
                all_found = false;
            }
            UnionCallArm::Dynamic { receiver, reason } => {
                let arm_explanation = record_union_arm_explanation(
                    ctx,
                    *receiver,
                    None,
                    crate::explain::UnionArmOutcome::Dynamic { reason: reason.clone() },
                    Vec::new(),
                );
                explanation_parents.push(arm_explanation);
                ctx.record_call_dependency(CausalInvalidity::Clean, Some(arm_explanation));
                meet_union_status(&mut status, AnalysisStatus::DynamicBoundary(reason.clone()));
                publication_inputs.push(TypeKnowledge::Dynamic(reason.clone()));
                all_found = false;
            }
            UnionCallArm::TraitTerminal { receiver, terminal } => {
                let knowledge = match terminal {
                    crate::trait_dispatch::TraitDispatchTerminal::Unknown(reason) => TypeKnowledge::Unknown(reason.clone()),
                    crate::trait_dispatch::TraitDispatchTerminal::Dynamic(_) => TypeKnowledge::Dynamic(DynamicReason::RuntimeReflection),
                    crate::trait_dispatch::TraitDispatchTerminal::Cancelled => TypeKnowledge::Unknown(UnknownReason::InferenceCancelled),
                    crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBudgetExceeded),
                    crate::trait_dispatch::TraitDispatchTerminal::Blocked(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBlocked),
                    crate::trait_dispatch::TraitDispatchTerminal::Incomplete(_)
                    | crate::trait_dispatch::TraitDispatchTerminal::CoherenceConflict(_)
                    | crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(_) => TypeKnowledge::Unknown(UnknownReason::UncheckedExpression),
                };
                let arm_status = match terminal {
                    crate::trait_dispatch::TraitDispatchTerminal::Blocked(reason) => Some(AnalysisStatus::Blocked(reason.clone())),
                    crate::trait_dispatch::TraitDispatchTerminal::Dynamic(_) => Some(AnalysisStatus::DynamicBoundary(DynamicReason::RuntimeReflection)),
                    crate::trait_dispatch::TraitDispatchTerminal::Cancelled => Some(AnalysisStatus::Cancelled),
                    crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(report) => Some(AnalysisStatus::BudgetExceeded(report.clone())),
                    crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(message) => {
                        let incident = ctx.record_internal_incident(
                            InternalSemanticIncidentKind::DatabaseInvariantViolation,
                            InternalSemanticIncidentDetails::Message { message: message.clone() },
                            Some(call_range),
                        );
                        Some(AnalysisStatus::InternalFailure(incident))
                    }
                    crate::trait_dispatch::TraitDispatchTerminal::Incomplete(_)
                    | crate::trait_dispatch::TraitDispatchTerminal::CoherenceConflict(_)
                    | crate::trait_dispatch::TraitDispatchTerminal::Unknown(_) => None,
                };
                if let Some(arm_status) = arm_status {
                    meet_union_status(&mut status, arm_status);
                }
                let arm_explanation = record_union_arm_explanation(ctx, *receiver, None, crate::explain::UnionArmOutcome::Invalid, Vec::new());
                explanation_parents.push(arm_explanation);
                publication_inputs.push(knowledge);
                all_found = false;
            }
        }
    }

    let aggregate_tuple = if all_found && callable_consistent && tuple_arm_observations.len() == arms.len() {
        match super::static_key_read::aggregate_tuple_lookup(ctx, premise, &tuple_arm_observations) {
            Ok(row) => row,
            Err(status) => {
                ctx.record_call_status(status);
                None
            }
        }
    } else {
        None
    };
    let (captured_causal, captured_explanations, captured_status, local_types) = ctx.end_call_causal_capture();
    causal_invalidity = causal_invalidity.join(captured_causal);
    explanation_parents.extend(captured_explanations);
    if let Some(captured_status) = captured_status {
        meet_union_status(&mut status, captured_status);
    }
    if let Some(premise_explanation) = premise.explanation {
        if !explanation_parents.contains(&premise_explanation) {
            explanation_parents.push(premise_explanation);
        }
    }
    let mut knowledge = join_type_knowledge(ctx.store, publication_inputs);
    let status = status.unwrap_or_else(|| match &knowledge {
        TypeKnowledge::Dynamic(reason) => AnalysisStatus::DynamicBoundary(reason.clone()),
        _ => AnalysisStatus::Ready,
    });
    let mut status = status;
    if let Some(scope) = shared_scope {
        scope.finish(ctx, &mut status, causal_invalidity, all_found);
    }
    if let Some(owner) = argument_owner {
        if all_found && status.allows_sequence_publication() && matches!(causal_invalidity, CausalInvalidity::Clean) {
            if let Err(failure) = ctx.accept_sequence_owner(owner) {
                status = failure;
            }
        } else {
            ctx.reject_sequence_owner(owner);
        }
        ctx.finish_inference_context(owner.0);
    }
    if let AnalysisStatus::Invalid(cause) = status {
        causal_invalidity = causal_invalidity.join(CausalInvalidity::One(cause));
    }
    // Safe Option results are constructed against the aggregate recipe, not
    // an invariant union of per-arm Option instances. Retain ordinary union
    // knowledge unless the exact canonical aggregate has executable authority.
    let tuple_at_source_observation = aggregate_tuple.and_then(|row| {
        let (_, result) = row.recipe_types()?;
        if !all_found || !status.is_ready() || causal_invalidity != CausalInvalidity::Clean || knowledge.ty().is_none() {
            return None;
        }
        if row.requires_executable_result() || ctx.phase != crate::checker::context::EvaluationPhase::Runtime {
            knowledge = knowledge.clone().map_type(|_| result);
        }
        (knowledge.ty() == Some(result)).then(|| std::sync::Arc::new(row))
    });
    let local_type = if ctx.active_case_witness.as_ref().is_some_and(|witness| witness.has_case_transfer_context()) {
        // A union dispatch has no single checked callable transfer. Do not
        // reconstruct a case rigid from an arbitrary matching argument.
        None
    } else {
        local_type_from_arguments(ctx, knowledge.ty(), &local_types)
    };
    if all_found {
        let mut arm_packs = Vec::new();
        let mut all_have_packs = true;
        for arm in arms {
            if let UnionCallArm::Found { target, .. } = arm {
                let arm_contract = proven_send_contract_for_target(ctx, target, &TypeKnowledge::Unknown(UnknownReason::UncheckedExpression));
                if let Some(pack) = arm_contract.arguments {
                    arm_packs.push(pack);
                } else {
                    all_have_packs = false;
                    break;
                }
            }
        }
        let arguments = if all_have_packs && !arm_packs.is_empty() {
            let joined = if arm_packs.len() == 1 { arm_packs[0] } else { ctx.store.union(&arm_packs) };
            (ctx.store.is_proper_type(joined) && crate::metadata::export::MetadataExporter::is_type_form_exportable(ctx.store, joined)).then_some(joined)
        } else {
            None
        };
        let result = knowledge
            .ty()
            .filter(|&ty| ctx.store.is_proper_type(ty) && crate::metadata::export::MetadataExporter::is_type_form_exportable(ctx.store, ty));
        ctx.stage_proven_call(crate::caller_contract::ProvenSendContract { arguments, result });
    } else {
        let mut caller_arguments = crate::caller_contract::CallerArgumentSlots::default();
        for (argument, typed) in arguments.iter().copied().zip(&typed_arguments) {
            push_caller_argument_slot(&mut caller_arguments, argument, typed.knowledge.ty());
        }
        ctx.stage_caller_arguments(caller_arguments);
    }
    if let Some(expression) = current_expression {
        if all_found
            && specialization_consistent
            && let Some(Some(specialization)) = first_specialization
        {
            ctx.publish_call_specialization(expression, specialization);
        } else {
            let _ = ctx.take_call_specialization(expression);
        }
    }
    let result = CallCheckResult {
        knowledge,
        status,
        causal_invalidity,
        explanation_parents,
        callable: (all_found && callable_consistent).then_some(first_callable).flatten().flatten(),
        local_type,
        symbolic_result: None,
        tuple_at_source_observation,
    };
    ctx.flow.invalidate_opaque_calls();
    debug_assert_call_result_coherent(&result);
    result
}

fn push_caller_argument_slot(caller_arguments: &mut crate::caller_contract::CallerArgumentSlots, argument: ApplicationArgument<'_>, ty: Option<TypeId>) {
    match argument {
        ApplicationArgument::Positional { .. } => caller_arguments.push(None, ty),
        ApplicationArgument::Labeled { label, .. } => caller_arguments.push(Some(label), ty),
        ApplicationArgument::PreAnalyzed { label, .. } => caller_arguments.push(label, ty),
        ApplicationArgument::DynamicLabel { .. } | ApplicationArgument::Expansion { .. } => caller_arguments.mark_dynamic_shape(),
    }
}

fn analyze_unbound_arguments(ctx: &mut CheckingContext<'_>, arguments: &[ApplicationArgument<'_>]) -> CallCapture {
    ctx.begin_call_causal_capture();
    // An unbound application is the only send that can reach the Dynamic
    // boundary, so its argument facts are staged as the caller pack `A`.
    let mut caller_arguments = crate::caller_contract::CallerArgumentSlots::default();
    for argument in arguments.iter().copied() {
        let typed = analyze_application_argument(ctx, argument, &ExpectedType::None);
        push_caller_argument_slot(&mut caller_arguments, argument, typed.knowledge.ty());
        if !typed.status.is_ready() {
            ctx.record_call_status(typed.status);
        }
    }
    ctx.stage_caller_arguments(caller_arguments);
    ctx.end_call_causal_capture()
}

#[derive(Clone, Debug)]
pub(crate) enum UnresolvedApplicationReason {
    TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal),
    PremiseUnknown,
    PremiseInvalidUnavailable,
    PremiseDynamic(DynamicReason),
    DispatchMissing,
    DispatchInaccessible,
    DispatchAmbiguous(SourceRange),
    DynamicShape(DynamicReason),
}

pub(crate) fn analyze_unresolved_application(
    ctx: &mut CheckingContext<'_>,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    reason: UnresolvedApplicationReason,
) -> CallCheckResult {
    let (argument_invalidity, mut explanation_parents, argument_status, local_types) = analyze_unbound_arguments(ctx, arguments);
    if let Some(explanation) = premise.explanation {
        if !explanation_parents.contains(&explanation) {
            explanation_parents.push(explanation);
        }
    }
    let mut causal_invalidity = premise.causal_invalidity.join(argument_invalidity);
    let knowledge = match &reason {
        UnresolvedApplicationReason::PremiseUnknown => premise.knowledge.clone(),
        UnresolvedApplicationReason::PremiseInvalidUnavailable => TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause),
        UnresolvedApplicationReason::PremiseDynamic(reason) | UnresolvedApplicationReason::DynamicShape(reason) => TypeKnowledge::Dynamic(reason.clone()),
        UnresolvedApplicationReason::DispatchMissing
        | UnresolvedApplicationReason::DispatchInaccessible
        | UnresolvedApplicationReason::DispatchAmbiguous(_) => TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend),
        UnresolvedApplicationReason::TraitTerminal(terminal) => match terminal {
            crate::trait_dispatch::TraitDispatchTerminal::Unknown(reason) => TypeKnowledge::Unknown(reason.clone()),
            crate::trait_dispatch::TraitDispatchTerminal::Dynamic(_) => TypeKnowledge::Dynamic(DynamicReason::RuntimeReflection),
            crate::trait_dispatch::TraitDispatchTerminal::Cancelled => TypeKnowledge::Unknown(UnknownReason::InferenceCancelled),
            crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBudgetExceeded),
            crate::trait_dispatch::TraitDispatchTerminal::Blocked(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBlocked),
            crate::trait_dispatch::TraitDispatchTerminal::Incomplete(_)
            | crate::trait_dispatch::TraitDispatchTerminal::CoherenceConflict(_)
            | crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(_) => TypeKnowledge::Unknown(UnknownReason::UncheckedExpression),
        },
    };
    let terminal_status = match &reason {
        UnresolvedApplicationReason::TraitTerminal(terminal) => match terminal {
            crate::trait_dispatch::TraitDispatchTerminal::Blocked(reason) => Some(AnalysisStatus::Blocked(reason.clone())),
            crate::trait_dispatch::TraitDispatchTerminal::Dynamic(_) => Some(AnalysisStatus::DynamicBoundary(DynamicReason::RuntimeReflection)),
            crate::trait_dispatch::TraitDispatchTerminal::Cancelled => Some(AnalysisStatus::Cancelled),
            crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(report) => Some(AnalysisStatus::BudgetExceeded(report.clone())),
            crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(message) => {
                let incident = ctx.record_internal_incident(
                    InternalSemanticIncidentKind::DatabaseInvariantViolation,
                    InternalSemanticIncidentDetails::Message { message: message.clone() },
                    None,
                );
                Some(AnalysisStatus::InternalFailure(incident))
            }
            crate::trait_dispatch::TraitDispatchTerminal::Incomplete(_)
            | crate::trait_dispatch::TraitDispatchTerminal::CoherenceConflict(_)
            | crate::trait_dispatch::TraitDispatchTerminal::Unknown(_) => None,
        },
        _ => None,
    };
    let ambiguity_cause = match reason {
        UnresolvedApplicationReason::DispatchAmbiguous(range) => emit_trait_dispatch_ambiguity(ctx, range),
        _ => None,
    };
    if let Some(cause) = ambiguity_cause {
        causal_invalidity = causal_invalidity.join(CausalInvalidity::One(cause));
    }
    let status = argument_status
        .or(terminal_status)
        .or_else(|| ambiguity_cause.map(AnalysisStatus::Invalid))
        .unwrap_or_else(|| match &reason {
            UnresolvedApplicationReason::PremiseInvalidUnavailable => premise
                .causal_invalidity
                .suppression_cause()
                .map(AnalysisStatus::Suppressed)
                .unwrap_or(AnalysisStatus::Ready),
            UnresolvedApplicationReason::PremiseDynamic(reason) | UnresolvedApplicationReason::DynamicShape(reason) => {
                AnalysisStatus::DynamicBoundary(reason.clone())
            }
            _ => AnalysisStatus::Ready,
        });
    let local_type = if ctx.active_case_witness.as_ref().is_some_and(|witness| witness.has_case_transfer_context()) {
        None
    } else {
        local_type_from_arguments(ctx, knowledge.ty(), &local_types)
    };
    let result = CallCheckResult {
        knowledge,
        status,
        causal_invalidity,
        explanation_parents,
        callable: None,
        local_type,
        symbolic_result: None,
        tuple_at_source_observation: None,
    };
    ctx.flow.invalidate_opaque_calls();
    debug_assert_call_result_coherent(&result);
    result
}

fn emit_trait_dispatch_ambiguity(ctx: &mut CheckingContext<'_>, range: SourceRange) -> Option<crate::identity::DiagnosticCauseId> {
    let Some(candidates) = ctx
        .trait_dispatch_candidates_for_current_expression()
        .filter(|candidates| !candidates.is_empty())
    else {
        // A send through generic bounds or abstract `Self` has no exact
        // evidence, but its ambiguity is just as invalid.
        let requirements = ctx.ambiguous_trait_requirements_for_current_expression()?.to_vec();
        let mut diagnostic = SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TraitDispatchAmbiguous,
            "trait dispatch is ambiguous; several trait requirements or supertrait applications provide this member",
            range,
        );
        for (index, requirement) in requirements.iter().enumerate() {
            diagnostic = diagnostic.with_note(format!(
                "candidate {}: requirement `{}` declared by trait `{}`",
                index + 1,
                requirement.selector.encode(),
                requirement.owner.name
            ));
        }
        return ctx.emit_diagnostic(diagnostic);
    };

    let mut diagnostic = SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::TraitDispatchAmbiguous,
        "trait dispatch is ambiguous; multiple proven conformance witnesses provide this member",
        range,
    );
    let mut labels = Vec::new();
    for (index, candidate) in candidates.iter().enumerate() {
        diagnostic = diagnostic.with_note(format!(
            "candidate {}: exact target {:?}, trait {:?}, selector {:?}, requirement {:?}, source impl {:?}, selection {:?}",
            index + 1,
            candidate.exact_target,
            candidate.exact_trait_ref,
            candidate.requirement.selector,
            candidate.requirement,
            candidate.source_impl,
            candidate.selection,
        ));
        if let Some(source) = ctx.conformance_semantics.and_then(|view| view.conformance_index.get(&candidate.source_head)) {
            labels.push((
                source.source.module.clone(),
                source.source.range,
                format!("candidate {} conformance", index + 1),
            ));
        }
    }
    for (module, label_range, message) in labels {
        diagnostic = diagnostic.with_label_in(module, label_range, message);
    }
    ctx.emit_diagnostic(diagnostic)
}

pub(crate) fn analyze_non_callable_invocation(
    ctx: &mut CheckingContext<'_>,
    premise: &CallPremise,
    args: &[PackItem],
    call_range: SourceRange,
) -> CallCheckResult {
    let mut result = analyze_unresolved_application(ctx, premise, &application_arguments(args), UnresolvedApplicationReason::DispatchMissing);
    let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::NotCallable,
        "value is not callable",
        call_range,
    ));
    if let Some(cause) = cause {
        result.status = AnalysisStatus::Invalid(cause);
        result.causal_invalidity = result.causal_invalidity.join(CausalInvalidity::One(cause));
    }
    debug_assert_call_result_coherent(&result);
    result
}

fn terminal_generic_return(outcome: &crate::checker::inference::InferenceOutcome, fixed_return: Option<TypeKnowledge>) -> TypeKnowledge {
    if let Some(fixed_return) = fixed_return {
        return fixed_return;
    }
    match outcome {
        crate::checker::inference::InferenceOutcome::Underconstrained(_) => TypeKnowledge::Unknown(UnknownReason::UnderconstrainedTypeVariable),
        crate::checker::inference::InferenceOutcome::Ambiguous(_) => TypeKnowledge::Unknown(UnknownReason::InferenceAmbiguous),
        crate::checker::inference::InferenceOutcome::Conflicting(_) => TypeKnowledge::Unknown(UnknownReason::InferenceConflict),
        crate::checker::inference::InferenceOutcome::Blocked(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBlocked),
        crate::checker::inference::InferenceOutcome::Cancelled => TypeKnowledge::Unknown(UnknownReason::InferenceCancelled),
        crate::checker::inference::InferenceOutcome::BudgetExceeded(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBudgetExceeded),
        crate::checker::inference::InferenceOutcome::InternalFailure(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBlocked),
        crate::checker::inference::InferenceOutcome::Solved(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBlocked),
    }
}

fn terminal_generic_return_with_fallback(
    outcome: &crate::checker::inference::InferenceOutcome,
    complete_pre_context: Option<TypeKnowledge>,
    fixed_return: Option<TypeKnowledge>,
) -> TypeKnowledge {
    if matches!(outcome, crate::checker::inference::InferenceOutcome::Conflicting(_)) {
        return terminal_generic_return(outcome, fixed_return);
    }
    complete_pre_context.unwrap_or_else(|| terminal_generic_return(outcome, fixed_return))
}

fn inference_support(knowledge: &TypeKnowledge) -> Option<InferenceSupport> {
    match knowledge.status() {
        Some(EvidenceStatus::Established) => Some(InferenceSupport::Established),
        Some(EvidenceStatus::Assumed) => Some(InferenceSupport::Assumed),
        None => None,
    }
}

fn seed_conformance_inferred_generics(
    ctx: &mut CheckingContext<'_>,
    domains: &GenericApplicationDomains<'_>,
    var_map: &std::collections::HashMap<TypeParameterId, InferenceTerm>,
    session_handle: &std::rc::Rc<std::cell::RefCell<crate::checker::inference::InferenceCoordinator>>,
) -> bool {
    let Some(conformance_index) = ctx.conformance_semantics.map(|cs| cs.conformance_index) else {
        return false;
    };
    let mut solved_subst = crate::TypeSubstitution::new();
    let mut unsolved_params = std::collections::HashSet::new();
    {
        let session = session_handle.borrow();
        for (&param, term) in var_map {
            if let Ok(ty) = session.materialize(term, ctx.store) {
                solved_subst.bind(param, ty);
            } else {
                unsolved_params.insert(param);
            }
        }
    }
    if unsolved_params.is_empty() {
        return false;
    }

    let mut seeded = false;
    let constraints: Vec<(TypeTerm, crate::traits::TraitRef)> = domains
        .signatures()
        .flat_map(|sig| sig.constraints.iter())
        .filter_map(|constraint| match constraint {
            GenericConstraint::Conforms { subject, trait_ref } => Some((subject.clone(), trait_ref.clone())),
            _ => None,
        })
        .collect();

    for (subject, trait_ref) in constraints {
        let TypeTerm::Canonical(subject_ty) = subject else {
            continue;
        };
        let (resolved_subject, subject_proof) = {
            let session = session_handle.borrow();
            let term = session.type_id_to_inference(subject_ty, var_map, ctx.store);
            let Ok(ty) = session.materialize(&term, ctx.store) else {
                continue;
            };
            (ty, session.proof_state_for_term(&term))
        };
        let resolved_subject = ctx.normalize_static_type_applications_deep(resolved_subject);
        let resolved_subject = crate::checker::iteration::normalize_projection(ctx, resolved_subject)
            .type_id()
            .unwrap_or(resolved_subject);

        let template_args: Vec<TypeId> = trait_ref
            .arguments
            .iter()
            .map(|&arg| {
                let sub = ctx.substitute_type(&solved_subst, arg);
                let norm = ctx.normalize_static_type_applications_deep(sub);
                crate::impls::collapse_idempotent_behavioral_surface(ctx.store, norm)
            })
            .collect();
        let unsolved_slice: Vec<TypeParameterId> = unsolved_params.iter().copied().collect();
        let has_unsolved_arg = template_args.iter().any(|&arg| type_contains_any_parameter(ctx.store, arg, &unsolved_slice));
        if !has_unsolved_arg {
            continue;
        }

        let mut candidates: Vec<std::collections::HashMap<TypeParameterId, TypeId>> = Vec::new();
        for (_, contribution) in conformance_index.iter().filter(|(_, c)| c.is_lookup_eligible()) {
            if contribution.trait_ref.declaration != trait_ref.declaration || contribution.trait_ref.arguments.len() != template_args.len() {
                continue;
            }
            let mut impl_bindings = std::collections::HashMap::new();
            if !crate::impls::match_impl_domain_head(ctx.store, contribution.target_head, resolved_subject, &contribution.impl_id, &mut impl_bindings) {
                continue;
            }
            let mut concrete_ok = true;
            for (&head_arg, &tmpl_arg) in contribution.trait_ref.arguments.iter().zip(template_args.iter()) {
                if !type_contains_any_parameter(ctx.store, tmpl_arg, &unsolved_slice)
                    && !crate::impls::match_impl_domain_head(ctx.store, head_arg, tmpl_arg, &contribution.impl_id, &mut impl_bindings)
                {
                    concrete_ok = false;
                    break;
                }
            }
            if !concrete_ok {
                continue;
            }
            let impl_subst = impl_bindings.iter().fold(crate::TypeSubstitution::new(), |mut subst, (&param, &ty)| {
                subst.bind(param, ty);
                subst
            });
            let mut inferred = std::collections::HashMap::new();
            let mut template_ok = true;
            for (&head_arg, &tmpl_arg) in contribution.trait_ref.arguments.iter().zip(template_args.iter()) {
                if !type_contains_any_parameter(ctx.store, tmpl_arg, &unsolved_slice) {
                    continue;
                }
                let concrete_impl_arg = ctx.substitute_type(&impl_subst, head_arg);
                let concrete_impl_arg = crate::impls::collapse_idempotent_behavioral_surface(ctx.store, concrete_impl_arg);
                if !match_unsolved_template_against_concrete(ctx.store, tmpl_arg, concrete_impl_arg, &unsolved_params, &mut inferred) {
                    template_ok = false;
                    break;
                }
            }
            if template_ok && !inferred.is_empty() {
                candidates.push(inferred);
            }
        }

        if candidates.len() == 1 {
            let inferred = candidates.pop().unwrap();
            let mut session = session_handle.borrow_mut();
            for (param, ty) in inferred {
                if let Some(var_term) = var_map.get(&param) {
                    // The binding is the unique solution admitted by the
                    // coherent conformance index for this subject, so it is
                    // exactly as strong as the subject's own evidence; the
                    // where-clause discharge still proves the full
                    // conformance afterwards.
                    let support = match subject_proof {
                        crate::checker::inference::InferenceProofState::Established => InferenceSupport::Established,
                        _ => InferenceSupport::Assumed,
                    };
                    session.add_constraint_with_support(
                        InferenceRelation::Equivalent(var_term.clone(), InferenceTerm::Canonical(ty)),
                        ConstraintOrigin::Explicit,
                        None,
                        support,
                    );
                    session.record_derived_selection(var_term, subject_proof.clone());
                    seeded = true;
                }
            }
        }
    }

    seeded
}

fn match_unsolved_template_against_concrete(
    store: &mut crate::types::store::TypeStore,
    template: TypeId,
    concrete: TypeId,
    unsolved: &std::collections::HashSet<TypeParameterId>,
    inferred: &mut std::collections::HashMap<TypeParameterId, TypeId>,
) -> bool {
    if template == concrete {
        return true;
    }
    if let TypeData::Parameter(param) = store.get(template)
        && unsolved.contains(param)
    {
        if store.kind_of(template) != store.kind_of(concrete) {
            return false;
        }
        if let Some(&existing) = inferred.get(param) {
            return existing == concrete;
        }
        inferred.insert(*param, concrete);
        return true;
    }
    match (store.get(template).clone(), store.get(concrete).clone()) {
        (
            TypeData::Applied {
                origin: left_origin,
                arguments: left_args,
            },
            TypeData::Applied {
                origin: right_origin,
                arguments: right_args,
            },
        ) => {
            left_args.len() == right_args.len()
                && match_unsolved_template_against_concrete(store, left_origin, right_origin, unsolved, inferred)
                && left_args
                    .iter()
                    .zip(right_args.iter())
                    .all(|(la, ra)| match (la.as_type_id(), ra.as_type_id()) {
                        (Some(lt), Some(rt)) => match_unsolved_template_against_concrete(store, lt, rt, unsolved, inferred),
                        (None, None) => la == ra,
                        _ => false,
                    })
        }
        (TypeData::TypeMemberProjection(left_proj), TypeData::TypeMemberProjection(right_proj)) => {
            if left_proj.selector == right_proj.selector && left_proj.arguments.len() == right_proj.arguments.len() {
                let mut saved = inferred.clone();
                let subject_ok = match (&left_proj.subject, &right_proj.subject) {
                    (crate::types::type_member::ProjectionSubject::Type(ls), crate::types::type_member::ProjectionSubject::Type(rs)) => {
                        match_unsolved_template_against_concrete(store, *ls, *rs, unsolved, &mut saved)
                    }
                    (ls, rs) => ls == rs,
                };
                if subject_ok
                    && left_proj.arguments.iter().zip(right_proj.arguments.iter()).all(|(la, ra)| match (la, ra) {
                        (crate::types::type_member::TypeMemberArgument::Type(lt), crate::types::type_member::TypeMemberArgument::Type(rt)) => {
                            match_unsolved_template_against_concrete(store, *lt, *rt, unsolved, &mut saved)
                        }
                        (la, ra) => la == ra,
                    })
                {
                    *inferred = saved;
                    return true;
                }
            }
            if let Some(left_sub) = crate::impls::behavioral_surface_subject(&left_proj)
                && crate::types::projection::is_protocol_form(store, concrete)
            {
                return match_unsolved_template_against_concrete(store, left_sub, concrete, unsolved, inferred);
            }
            if let Some(right_sub) = crate::impls::behavioral_surface_subject(&right_proj)
                && crate::types::projection::is_protocol_form(store, template)
            {
                return match_unsolved_template_against_concrete(store, template, right_sub, unsolved, inferred);
            }
            false
        }
        (TypeData::Tuple(left), TypeData::Tuple(right)) => {
            left.elements.len() == right.elements.len()
                && left
                    .elements
                    .iter()
                    .zip(right.elements.iter())
                    .all(|(le, re)| le.label == re.label && match_unsolved_template_against_concrete(store, le.ty, re.ty, unsolved, inferred))
        }
        (TypeData::Callable(left), TypeData::Callable(right)) => {
            left.parameters.len() == right.parameters.len()
                && left.parameters.iter().zip(right.parameters.iter()).all(|(lp, rp)| {
                    lp.label == rp.label
                        && lp.rest == rp.rest
                        && lp.rest_value == rp.rest_value
                        && match_unsolved_template_against_concrete(store, lp.ty, rp.ty, unsolved, inferred)
                })
                && match_unsolved_template_against_concrete(store, left.return_type, right.return_type, unsolved, inferred)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn structural_rest_roles_survive_declaration_projection_and_call_reconstruction() {
        use super::*;
        use crate::types::relation::{MapTypeHierarchy, is_subtype};
        use crate::types::store::{CallableParameterType, CallableType, PackTypeElement};
        use telos_type_meta::declaration::RestValueKindRef as R;
        let mut store = TypeStore::new();
        let any = store.any();
        let pack = store.pack(Box::new([PackTypeElement::unlabeled(any)])).unwrap();
        let declared = |contract| {
            CallableParameter::new("xs", TypeKnowledge::assumed(pack, EvidenceOrigin::CallableSignature)).with_contract(CallableParameterContract::Rest {
                mode: RestMode::Complete,
                contract,
            })
        };
        let elem = declared(RestValueContractKnowledge::Element(TypeKnowledge::assumed(
            pack,
            EvidenceOrigin::CallableSignature,
        )))
        .structural_type(&mut store)
        .unwrap();
        let lane = declared(RestValueContractKnowledge::Lane(pack)).structural_type(&mut store).unwrap();
        assert_eq!(elem.ty, lane.ty);
        assert_eq!(elem.rest_value, Some(R::Element));
        assert_eq!(lane.rest_value, Some(R::Lane));
        assert!(matches!(
            structural_formal_parameter(&store, &elem).unwrap().contract,
            CallableParameterContract::Rest {
                contract: RestValueContractKnowledge::Element(_),
                ..
            }
        ));
        assert!(
            matches!(structural_formal_parameter(&store, &lane).unwrap().contract, CallableParameterContract::Rest { contract: RestValueContractKnowledge::Lane(ty), .. } if ty == pack)
        );
        let un = declared(RestValueContractKnowledge::Unconstrained).structural_type(&mut store).unwrap();
        assert_eq!(un.ty, any);
        assert_eq!(un.rest_value, Some(R::Unconstrained));
        assert!(matches!(
            structural_formal_parameter(&store, &un).unwrap().contract,
            CallableParameterContract::Rest {
                contract: RestValueContractKnowledge::Unconstrained,
                ..
            }
        ));
        let invalid = declared(RestValueContractKnowledge::Invalid(UnknownReason::NoTypeEvidence));
        assert!(invalid.structural_type(&mut store).is_none());
        let unknown = CallableParameterType {
            rest_value: None,
            ..lane.clone()
        };
        assert!(structural_formal_parameter(&store, &unknown).is_none());
        for invalid_operand in [any, store.unit()] {
            let malformed = CallableParameterType {
                ty: invalid_operand,
                ..lane.clone()
            };
            assert!(structural_formal_parameter(&store, &malformed).is_none());
            assert!(
                declared(RestValueContractKnowledge::Lane(invalid_operand))
                    .structural_type(&mut store)
                    .is_none()
            );
        }
        let element_ty = store.callable(CallableType {
            parameters: Box::new([elem]),
            return_type: any,
        });
        let lane_ty = store.callable(CallableType {
            parameters: Box::new([lane]),
            return_type: any,
        });
        assert_ne!(element_ty, lane_ty);
        let hierarchy = MapTypeHierarchy::default();
        assert!(!is_subtype(&mut store, &hierarchy, element_ty, lane_ty));
        assert!(!is_subtype(&mut store, &hierarchy, lane_ty, element_ty));
        let open_ty = store.callable(CallableType {
            parameters: Box::new([un]),
            return_type: any,
        });
        assert!(
            is_subtype(&mut store, &hierarchy, open_ty, lane_ty),
            "unconstrained implementation admits the finite lane"
        );
        assert!(
            !is_subtype(&mut store, &hierarchy, lane_ty, open_ty),
            "finite lane does not cover the open capture domain"
        );
        let target = callable_value_target(&store, lane_ty, EvidenceStatus::Established).unwrap();
        assert!(
            matches!(target.signature.parameters[0].contract, CallableParameterContract::Rest { contract: RestValueContractKnowledge::Lane(ty), .. } if ty == pack)
        );
    }

    use super::{
        ApplicationArgument, ArgumentBindingPlan, ArgumentShapeFailure, StaticCallShape, application_arguments, bind_static_arguments, static_call_shape,
        terminal_generic_return,
    };
    use crate::checker::inference::{InferenceConflict, InferenceFailureReason, InferenceOutcome, InferenceTerm, UnderconstrainedInference};
    use crate::dispatch::CallableParameter;
    use crate::types::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
    use crate::types::id::TypeId;
    use crate::types::outcome::{BlockReason, BudgetKind, BudgetReport};
    use telos_ast::ast::{Expr, RestMode, Statement};
    use telos_ast::parse_source;
    use telos_common::range::SourceRange;

    fn terminal_outcomes() -> [(InferenceOutcome, UnknownReason); 5] {
        [
            (
                InferenceOutcome::Underconstrained(UnderconstrainedInference { unsolved_vars: Vec::new() }),
                UnknownReason::UnderconstrainedTypeVariable,
            ),
            (
                InferenceOutcome::Conflicting(InferenceConflict {
                    constraint_indices: Box::from([2]),
                    constraint_index: Some(2),
                    origin: None,
                    failure: InferenceFailureReason::StructuralMismatch {
                        left: Box::new(InferenceTerm::Canonical(TypeId(1))),
                        right: Box::new(InferenceTerm::Canonical(TypeId(2))),
                    },
                }),
                UnknownReason::InferenceConflict,
            ),
            (InferenceOutcome::Blocked(BlockReason::RecursiveFixpoint), UnknownReason::InferenceBlocked),
            (InferenceOutcome::Cancelled, UnknownReason::InferenceCancelled),
            (
                InferenceOutcome::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 0, 1)),
                UnknownReason::InferenceBudgetExceeded,
            ),
        ]
    }

    #[test]
    fn every_generic_terminal_outcome_keeps_its_reason_without_fixed_return() {
        for (outcome, reason) in terminal_outcomes() {
            assert_eq!(terminal_generic_return(&outcome, None), TypeKnowledge::Unknown(reason));
        }
    }

    #[test]
    fn every_generic_terminal_outcome_preserves_only_independent_fixed_return() {
        let fixed = TypeKnowledge::established(TypeId(99), EvidenceOrigin::CallableSignature);
        for (outcome, _) in terminal_outcomes() {
            assert_eq!(terminal_generic_return(&outcome, Some(fixed.clone())), fixed);
        }
    }

    #[test]
    fn static_shape_preserves_positional_and_labeled_slots() {
        let parsed = parse_source("call(1, named: 2)", 0).expect("valid call");
        let Expr::UnqualifiedCall(call) = (match &parsed.statements[0] {
            Statement::Expr { expr, .. } => expr,
            _ => panic!("expected expression"),
        }) else {
            panic!("expected unqualified call");
        };
        let arguments = application_arguments(&call.args);
        assert_eq!(
            static_call_shape(&arguments),
            StaticCallShape::Exact(vec![
                telos_common::selector::SelectorSlot::Positional,
                telos_common::selector::SelectorSlot::Label("named".into()),
            ])
        );
    }

    #[test]
    fn static_shape_rejects_expansion_and_dynamic_label() {
        let expr = Expr::Ellipsis { range: SourceRange::default() };
        let expansion = [ApplicationArgument::Expansion {
            expression: &expr,
            mode: telos_ast::ast::ExpansionMode::Labeled,
            range: SourceRange::default(),
        }];
        assert_eq!(
            static_call_shape(&expansion),
            StaticCallShape::Dynamic(crate::types::evidence::DynamicReason::DynamicRestPack)
        );

        let dynamic_label = [ApplicationArgument::DynamicLabel {
            expression: &expr,
            range: SourceRange::default(),
        }];
        assert_eq!(
            static_call_shape(&dynamic_label),
            StaticCallShape::Dynamic(crate::types::evidence::DynamicReason::DynamicRestPack)
        );
    }

    #[test]
    fn static_binding_reports_shape_failures_and_exact_bindings() {
        let expr = Expr::Ellipsis { range: SourceRange::default() };
        let range = SourceRange::default();
        let arguments = vec![
            ApplicationArgument::Positional { expression: &expr, range },
            ApplicationArgument::Labeled {
                label: "named",
                expression: &expr,
                range,
            },
        ];
        let parameters = vec![
            CallableParameter::new("first", TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)),
            CallableParameter::new("second", TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)).with_label("named"),
        ];
        let plan = bind_static_arguments(&arguments, &parameters).expect("arguments bind");
        assert_eq!(
            plan.bindings,
            vec![
                super::ArgumentBinding {
                    argument_index: 0,
                    parameter_index: 0,
                },
                super::ArgumentBinding {
                    argument_index: 1,
                    parameter_index: 1,
                },
            ]
        );

        let missing = bind_static_arguments(&arguments[..1], &parameters).expect_err("missing parameter");
        assert!(missing.contains(&ArgumentShapeFailure::MissingRequiredParameter { parameter_index: 1 }));

        let extra_args = vec![arguments[0], arguments[0], arguments[1]];
        let extra = bind_static_arguments(&extra_args, &parameters).expect_err("duplicate/extra argument");
        assert!(extra.iter().any(|failure| matches!(failure, ArgumentShapeFailure::UnexpectedPositional { .. })));

        let unknown_label = [ApplicationArgument::Labeled {
            label: "other",
            expression: &expr,
            range,
        }];
        let unknown = bind_static_arguments(&unknown_label, &parameters).expect_err("unknown label");
        assert!(unknown.contains(&ArgumentShapeFailure::UnknownLabel {
            argument_index: 0,
            label: "other".into(),
        }));

        let duplicate = [arguments[1], arguments[1]];
        let duplicate = bind_static_arguments(&duplicate, &parameters).expect_err("duplicate label");
        assert!(duplicate.contains(&ArgumentShapeFailure::DuplicateParameterBinding { parameter_index: 1 }));

        let rest_pos = [CallableParameter::new("rest", TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)).with_rest(RestMode::Positional)];
        assert_eq!(bind_static_arguments(&[], &rest_pos), Ok(ArgumentBindingPlan { bindings: vec![] }));

        let positional_args = [
            ApplicationArgument::Positional { expression: &expr, range },
            ApplicationArgument::Positional { expression: &expr, range },
        ];
        let plan = bind_static_arguments(&positional_args, &rest_pos).expect("positional rest binds multiple arguments");
        assert_eq!(plan.bindings.len(), 2);
        assert_eq!(plan.bindings[0].parameter_index, 0);
        assert_eq!(plan.bindings[1].parameter_index, 0);

        let rest_labeled = [CallableParameter::new("rest", TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)).with_rest(RestMode::Labeled)];
        let labeled_args = [
            ApplicationArgument::Labeled {
                label: "foo",
                expression: &expr,
                range,
            },
            ApplicationArgument::Labeled {
                label: "bar",
                expression: &expr,
                range,
            },
        ];
        let plan_lab = bind_static_arguments(&labeled_args, &rest_labeled).expect("labeled rest binds multiple labeled arguments");
        assert_eq!(plan_lab.bindings.len(), 2);
        assert_eq!(plan_lab.bindings[0].parameter_index, 0);
        assert_eq!(plan_lab.bindings[1].parameter_index, 0);

        let rest_complete = [CallableParameter::new("rest", TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)).with_rest(RestMode::Complete)];
        let mixed_args = [
            ApplicationArgument::Positional { expression: &expr, range },
            ApplicationArgument::Labeled {
                label: "extra",
                expression: &expr,
                range,
            },
        ];
        let plan_comp = bind_static_arguments(&mixed_args, &rest_complete).expect("complete rest binds both positional and labeled arguments");
        assert_eq!(plan_comp.bindings.len(), 2);
        assert_eq!(plan_comp.bindings[0].parameter_index, 0);
        assert_eq!(plan_comp.bindings[1].parameter_index, 0);
    }
}

#[cfg(test)]
mod parameter_use_tests {
    use super::{CallableApplicationTarget, effective_declaration_generics, type_contains_any_parameter};
    use crate::checker::context::CheckingContext;
    use crate::declarations::DeclarationTypeTable;
    use crate::dispatch::{CallableParameter, CallableSignature};
    use crate::identity::{AssociatedStaticDomainDeclarationId, CallableId, DeclarationId, DispatchSide, ModuleId};
    use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
    use crate::types::id::{KindId, TypeParameterId};
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::row::RecordRowTail;
    use crate::types::store::{StaticArgument, TypeData, TypeStore};

    fn owner(name: &str) -> DeclarationId {
        DeclarationId::new(ModuleId::universe_root(), name.into())
    }

    fn row_parameter(store: &mut TypeStore) -> TypeParameterId {
        store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(owner("RowCarrier")),
            0,
            "R",
            KindId::RECORD_ROW,
        ))
    }

    fn open_row(store: &mut TypeStore, parameter: TypeParameterId) -> crate::types::id::RecordRowId {
        store
            .record_row_checked(Vec::new(), RecordRowTail::Parameter(parameter))
            .expect("valid open row")
    }

    #[test]
    fn parameter_use_walk_reaches_a_record_rows_parameter_only_in_its_tail() {
        let mut store = TypeStore::new();
        let parameter = row_parameter(&mut store);
        let row = open_row(&mut store, parameter);
        let ty = store.record_type(row);

        assert!(type_contains_any_parameter(&store, ty, &[parameter]));
    }

    #[test]
    fn row_tail_only_declaration_parameter_keeps_call_inference_domain_active() {
        let mut store = TypeStore::new();
        let owner = owner("RowCarrier");
        let parameter_owner = TypeParameterOwner::Declaration(owner.clone());
        let parameter = store.intern_type_parameter(TypeParameterData::new(parameter_owner.clone(), 0, "R", KindId::RECORD_ROW));
        let row_type = store
            .record_row_type_checked(Vec::new(), RecordRowTail::Parameter(parameter))
            .expect("open row type");
        let selector = telos_common::selector::Selector::getter("value").expect("getter selector");
        let signature = CallableSignature::new(
            selector.clone(),
            vec![CallableParameter::new(
                "value",
                TypeKnowledge::established(row_type, EvidenceOrigin::CallableSignature),
            )],
            TypeKnowledge::established(row_type, EvidenceOrigin::CallableSignature),
        );
        let target = CallableApplicationTarget::exact(CallableId::new(owner.clone(), selector, DispatchSide::Instance), signature)
            .with_declaration_generics(crate::types::parameter::GenericSignature::new(parameter_owner, Box::new([parameter])));
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let resolver = crate::types::annotation::SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());

        assert!(effective_declaration_generics(&ctx, &target).is_some());
    }

    #[test]
    fn parameter_use_walk_reaches_record_row_arguments_in_applied_and_static_data() {
        let mut store = TypeStore::new();
        let parameter = row_parameter(&mut store);
        let row = open_row(&mut store, parameter);
        let origin = store.nominal_type(owner("Applied"));
        let applied = store.intern_with_kind(
            TypeData::Applied {
                origin,
                arguments: vec![StaticArgument::RecordRow(row)].into_boxed_slice(),
            },
            KindId::TYPE,
        );
        assert!(type_contains_any_parameter(&store, applied, &[parameter]));

        let domain = store.nominal_static_domain(owner("Shape"));
        let constructor = store.intern_static_constructor(domain, owner("Shape"), "Row", vec![KindId::RECORD_ROW].into_boxed_slice());
        let static_data = store
            .static_data(domain, constructor, vec![StaticArgument::RecordRow(row)].into_boxed_slice())
            .expect("valid row-valued static argument");
        assert!(type_contains_any_parameter(&store, static_data, &[parameter]));
    }

    #[test]
    fn parameter_use_walk_reaches_associated_static_domain_owner_arguments() {
        let mut store = TypeStore::new();
        let parameter = row_parameter(&mut store);
        let row = open_row(&mut store, parameter);
        let owner = owner("Container");
        let declaration = AssociatedStaticDomainDeclarationId::new(owner.clone(), "State");
        let domain = store.associated_static_domain(declaration, vec![StaticArgument::RecordRow(row)].into_boxed_slice());
        let domain_form = store.associated_static_domain_form(domain);
        assert!(type_contains_any_parameter(&store, domain_form, &[parameter]));

        let constructor = store.intern_static_constructor(domain, owner, "Ready", Box::new([]));
        let static_data = store.static_data(domain, constructor, Box::new([])).expect("valid associated case");
        assert!(type_contains_any_parameter(&store, static_data, &[parameter]));
    }

    #[test]
    fn finalize_owner_call_specialization_rejects_genuine_owner_binding_conflict() {
        use super::{SourceRange, finalize_owner_call_specialization};
        use crate::declarations::{DeclarationTypeBinding, DeclarationTypeInfo};
        use crate::types::Variance;
        use crate::types::parameter::GenericParameterMode;

        let mut store = TypeStore::new();
        let owner = owner("Box");
        let parameter_owner = TypeParameterOwner::Declaration(owner.clone());
        let parameter = store.intern_type_parameter(TypeParameterData {
            owner: parameter_owner.clone(),
            index: 0,
            name: "T".into(),
            kind: KindId::TYPE,
            variance: Variance::Invariant,
            mode: GenericParameterMode::Single,
            source: None,
            value_classifier: None,
        });
        let int_ty = store.nominal_type(self::owner("Int"));
        let bool_ty = store.nominal_type(self::owner("Bool"));
        let box_form = store.nominal_type(owner.clone());
        let applied_int = store.intern_with_kind(
            TypeData::Applied {
                origin: box_form,
                arguments: Box::new([StaticArgument::Term(int_ty)]),
            },
            KindId::TYPE,
        );
        let mut env = crate::types::environment::TypeEnvironment::new();
        env.bind_param(parameter, int_ty).unwrap();

        let selector = telos_common::selector::Selector::method("make", vec![telos_common::selector::SelectorSlot::Positional]).unwrap();
        let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Class);
        let signature = CallableSignature::new(
            selector,
            vec![CallableParameter::new(
                "value",
                TypeKnowledge::established(int_ty, EvidenceOrigin::CallableSignature),
            )],
            TypeKnowledge::established(applied_int, EvidenceOrigin::CallableSignature),
        );
        let mut target = CallableApplicationTarget::exact(callable.clone(), signature);
        target.specialization = Some(crate::dispatch::DispatchSignatureSpecialization {
            receiver: applied_int,
            declaring_owner: owner.clone(),
            environment: env,
            path: Box::new([]),
            unspecialized_return: TypeKnowledge::established(applied_int, EvidenceOrigin::CallableSignature),
            receiver_parameters_unsaturated: false,
        });

        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let resolver = crate::types::annotation::SimpleTypeResolver::new();
        let mut declarations = DeclarationTypeTable::new();
        declarations.insert(DeclarationTypeInfo {
            declaration: owner.clone(),
            form: box_form,
            class_object_type: None,
            kind: KindId::TYPE,
            binding: DeclarationTypeBinding::ordinary(),
            generic_binder_header: None,
            generic_signature: Some(crate::types::parameter::GenericSignature::new(parameter_owner, Box::new([parameter]))),
            supertype_template: None,
        });
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());
        let expr_id = ctx.alloc_expression_id();
        ctx.push_expression_owner(expr_id);
        ctx.publish_call_specialization(
            expr_id,
            crate::checker::analysis::CallSpecialization {
                callable,
                bindings: Box::new([(parameter, StaticArgument::Term(bool_ty))]),
                conformances: Box::new([]),
            },
        );
        finalize_owner_call_specialization(&mut ctx, &target, SourceRange::new(0, 1));
        assert!(
            !ctx.analysis_incidents.is_empty(),
            "genuine owner binding conflict must still publish an incident"
        );
    }
}
