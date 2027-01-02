//! Program-level compiler seam for closed linked module plans.

use super::artifact::ModuleMaterializationPlan;
use super::semantic_lowering::{AttributeForwardEvidence, AttributeForwardReceiver, AttributeForwardRecipe, CallEnvironmentSite};
use crate::compiler::attributes::CompileMode;
use crate::typing::{MetadataPoolId, RuntimeCallEnvironmentRecipe, RuntimeConformanceSlotRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_modules::layout::{MAIN_SOURCE_FILE, PACKAGE_ROOT_FILE};
use telos_modules::{
    EntryOwnership, ExecutableLinkedProgram, FilesystemSourceProvider, InterfaceBuilder, InterfaceError, LinkError, LinkedModule, LinkedReadSpec,
    ModuleComponent, ModuleId, ModuleKind, ModuleLinker, ModulePath, ModuleResolutionError, ModuleResolver, ProjectError, ProjectUniverse,
    RuntimeDependencyReason, RuntimeDependencyRequirement, RuntimeRequirementProducer, RuntimeRequirementProduct, RuntimeRequirementProvenance,
    RuntimeRequirementTarget, RuntimeRequirementTiming, SourceError, SourceId, SourceLocation, SourceProvider, SymbolId, UniverseSourceProvider,
    classify_entry_ownership,
};
use telos_semantic::SemanticDiagnostic;
use telos_semantic::checker::analysis::GenericCallConformanceSource;
use telos_semantic::generic_evidence::{GenericConformanceEvidence, GenericEvidenceEnvironment, GenericEvidenceSlotKey, NestedGenericEvidence};
use telos_semantic::identity::CallableId;
use telos_semantic::types::id::{TypeId, TypeParameterId};
use thiserror::Error;

type RuntimeTraitEnvironmentRootSpec = (
    ModuleId,
    CallEnvironmentSite,
    telos_semantic::identity::ConformanceHeadId,
    telos_semantic::traits::TraitRequirementId,
    telos_semantic::types::id::TypeParameterId,
    telos_semantic::types::id::TypeId,
    String,
);

type RuntimeCallRootSpec = (ModuleId, CallEnvironmentSite, CallableId, TypeParameterId, TypeId, String);

struct AttributeForwardProof {
    bindings: Vec<(TypeParameterId, TypeId)>,
    slots: Vec<(GenericEvidenceSlotKey, GenericConformanceEvidence)>,
    lexical_evidence: GenericEvidenceEnvironment,
    receiver: Option<AttributeForwardReceiverProof>,
}

struct AttributeForwardReceiverProof {
    declaration: telos_modules::DeclarationId,
    parameters: Box<[TypeParameterId]>,
    matches_initiating: bool,
    evidence: Box<[Option<AttributeForwardEvidence>]>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct AttributeForwardPublication {
    /// Runtime module that owns the installed executable chain and therefore
    /// owns every metadata root used by its forwarding recipes.
    module: ModuleId,
    /// Descendant receiver for an inherited class-wide publication. None
    /// identifies an ordinary declaration-owned chain.
    receiver: Option<telos_modules::DeclarationId>,
    /// Source callable whose declaration contract indexes the invocation.
    caller: CallableId,
}

type AttributeForwardProofs = BTreeMap<AttributeForwardPublication, BTreeMap<CallableId, Vec<AttributeForwardProof>>>;

fn attribute_forward_proofs(
    analyzed: &AnalyzedProgram,
    store: &mut telos_semantic::types::store::TypeStore,
) -> Result<AttributeForwardProofs, ProgramCompileError> {
    use crate::compiler::attribute_plan::MediationTier;
    use telos_semantic::types::parameter::GenericConstraint;

    let snapshot = analyzed.semantic.as_ref();
    let mut proofs = BTreeMap::new();
    for module in &analyzed.runtime_modules {
        let plans = crate::compiler::attribute_elaboration::elaborate_module(snapshot, module);
        let mut publications = BTreeSet::<AttributeForwardPublication>::new();
        for plan in plans.plans.values() {
            publications.extend(
                plan.chains()
                    .filter(|(_, chain)| chain.mediators.iter().any(|mediator| mediator.tier == MediationTier::Dynamic))
                    .map(|(caller, _)| AttributeForwardPublication {
                        module: module.clone(),
                        receiver: None,
                        caller: caller.clone(),
                    }),
            );

            // Inherited class-wide chains are descendant publications even
            // though their declaration contract belongs to the ancestor.
            if plan.class_wide_mediators().iter().any(|mediator| mediator.tier == MediationTier::Dynamic)
                && let Some(targets) = snapshot.class_wide_attribute_targets.get(plan.owner())
            {
                publications.extend(
                    targets
                        .iter()
                        .filter(|target| target.try_declaration_owner() != Some(plan.owner()))
                        .cloned()
                        .map(|caller| AttributeForwardPublication {
                            module: module.clone(),
                            receiver: Some(plan.owner().clone()),
                            caller,
                        }),
                );
            }
        }

        for publication in publications {
            let caller = &publication.caller;
            let caller_evidence = callable_generic_evidence(snapshot, caller)?;
            let candidates = snapshot.callable_signatures.iter().filter(|(target, signature)| {
                target.side == caller.side
                    && (target.selector == caller.selector
                        || (target.selector.kind == caller.selector.kind
                            && target.selector.base == caller.selector.base
                            && signature.parameters.iter().any(|parameter| parameter.rest != telos_ast::ast::RestMode::None)))
            });
            let mut edges = BTreeMap::new();
            for (target, signature) in candidates {
                let target_evidence = callable_generic_evidence(snapshot, target)?;
                let receiver_owner = target.try_declaration_owner().filter(|owner| {
                    target.side == telos_semantic::identity::DispatchSide::Instance
                        && snapshot
                            .declarations
                            .generic_signature(owner)
                            .is_some_and(|signature| !signature.parameters.is_empty())
                });
                let method_conformances = signature.generics.as_ref().is_some_and(|generics| {
                    generics
                        .constraints
                        .iter()
                        .any(|constraint| matches!(constraint, GenericConstraint::Conforms { .. }))
                });
                if !method_conformances && target_evidence.is_empty() && receiver_owner.is_none() {
                    continue;
                }
                let candidates = if let Some(owner) = receiver_owner {
                    prove_receiver_attribute_forwards(snapshot, store, caller, target, owner, &caller_evidence, &target_evidence)?
                } else {
                    prove_attribute_forward(snapshot, store, caller, target, &caller_evidence, &target_evidence, Vec::new())
                        .into_iter()
                        .collect()
                };
                edges.insert(target.clone(), candidates);
            }
            if !edges.is_empty() {
                proofs.insert(publication, edges);
            }
        }
    }
    Ok(proofs)
}

fn prove_receiver_attribute_forwards(
    snapshot: &telos_semantic::SemanticSnapshot,
    store: &mut telos_semantic::types::store::TypeStore,
    caller: &CallableId,
    target: &CallableId,
    owner: &telos_modules::DeclarationId,
    caller_evidence: &GenericEvidenceEnvironment,
    target_evidence: &GenericEvidenceEnvironment,
) -> Result<Vec<AttributeForwardProof>, ProgramCompileError> {
    use telos_semantic::checker::context::CheckerControl;
    use telos_semantic::types::parameter::{GenericConstraint, TypeTerm};
    use telos_semantic::types::relation::TypeHierarchy;
    use telos_semantic::types::specialization::specialize_receiver_to_owner;

    let layout_error = |error| ProgramCompileError::GenericEvidenceLayout(format!("{error:?}"));
    let declarations = snapshot
        .declarations
        .iter()
        .filter(|(id, info)| info.class_object_type.is_some() && (*id == owner || snapshot.hierarchy.is_subclass(id, owner)))
        .collect::<BTreeMap<_, _>>();
    let mut proofs = Vec::new();
    for (declaration, info) in declarations {
        let Ok(specialization) = specialize_receiver_to_owner(store, snapshot.hierarchy.as_ref(), info.form, owner, &CheckerControl::default()) else {
            continue;
        };
        let bindings = specialization.environment.bindings.iter().map(|(&param, &ty)| (param, ty)).collect::<Vec<_>>();
        let receiver_signature = info.generic_signature.as_ref();
        let parameters = receiver_signature.map_or(&[][..], |signature| &signature.parameters);
        let receiver_evidence = match receiver_signature {
            Some(signature) => GenericEvidenceEnvironment::try_from_constraints(&signature.constraints, signature.owner.clone(), &snapshot.trait_surfaces)
                .map_err(layout_error)?,
            None => GenericEvidenceEnvironment::empty(),
        };
        // Two values of the same generic declaration share parameter identities
        // but can have different arguments. Such initiating assumptions are
        // usable only with a runtime equality guard on both specializations.
        let mentions_receiver = |term: &TypeTerm| match term {
            TypeTerm::Canonical(ty) => parameters.iter().any(|parameter| store.contains_type_parameter(*ty, *parameter)),
            TypeTerm::SelfType(term) => &term.owner == declaration,
            TypeTerm::Infer(_) => true,
        };
        let independent = caller_evidence
            .constraints()
            .iter()
            .filter(|constraint| match constraint {
                GenericConstraint::Conforms { subject, trait_ref } => {
                    !mentions_receiver(subject) && !trait_ref.arguments.iter().any(|ty| mentions_receiver(&TypeTerm::Canonical(*ty)))
                }
                GenericConstraint::Equivalent { left, right } => !mentions_receiver(left) && !mentions_receiver(right),
                GenericConstraint::Subtype { lower, upper } => !mentions_receiver(lower) && !mentions_receiver(upper),
            })
            .cloned()
            .collect::<Vec<_>>();
        let independent_evidence = GenericEvidenceEnvironment::try_from_constraints(
            &independent,
            telos_semantic::types::parameter::TypeParameterOwner::Callable(caller.clone()),
            &snapshot.trait_surfaces,
        )
        .map_err(layout_error)?;
        let alternatives = [(false, &independent_evidence), (true, caller_evidence)];
        for (matches_initiating, lexical) in alternatives {
            if matches_initiating && independent.len() == caller_evidence.constraints().len() {
                continue;
            }
            let lexical = receiver_evidence.try_compose(lexical, &snapshot.trait_surfaces).map_err(layout_error)?;
            let Some(mut proof) = prove_attribute_forward(snapshot, store, caller, target, &lexical, target_evidence, bindings.clone()) else {
                continue;
            };
            let evidence = proof
                .lexical_evidence
                .layout()
                .slots
                .iter()
                .map(|(key, _)| {
                    let receiver = receiver_evidence.slot_for(key).map(AttributeForwardEvidence::Receiver);
                    let initiating =
                        super::semantic_lowering::caller_evidence_slot_for(caller_evidence, caller, key, snapshot).map(AttributeForwardEvidence::Initiating);
                    if matches_initiating {
                        initiating.or(receiver)
                    } else {
                        receiver.or(initiating)
                    }
                })
                .collect();
            proof.receiver = Some(AttributeForwardReceiverProof {
                declaration: declaration.clone(),
                parameters: parameters.into(),
                matches_initiating,
                evidence,
            });
            proofs.push(proof);
        }
    }
    Ok(proofs)
}

/// Discharge obligations under the exact receiver projection and the fixed
/// initiating method binder. The target layout supplies requirement identities.
fn prove_attribute_forward(
    snapshot: &telos_semantic::SemanticSnapshot,
    store: &mut telos_semantic::types::store::TypeStore,
    caller: &CallableId,
    target: &CallableId,
    lexical_evidence: &GenericEvidenceEnvironment,
    target_evidence: &GenericEvidenceEnvironment,
    mut bindings: Vec<(TypeParameterId, TypeId)>,
) -> Option<AttributeForwardProof> {
    use telos_semantic::generic_evidence::{ConformanceProofContext, GenericConformanceKey, GenericConformanceProof, GenericObligationProof, prove_constraint};
    use telos_semantic::types::{parameter::GenericConstraint, substitution::TypeSubstitution};

    let caller_signature = snapshot.callable_signatures.get(caller)?.generics.as_ref();
    let target_signature = snapshot.callable_signatures.get(target)?.generics.as_ref();
    let caller_parameters = caller_signature.map_or(&[][..], |sig| &sig.parameters);
    let target_parameters = target_signature.map_or(&[][..], |sig| &sig.parameters);
    if caller_parameters.len() != target_parameters.len() {
        return None;
    }
    for (&caller_parameter, &target_parameter) in caller_parameters.iter().zip(target_parameters) {
        bindings.push((target_parameter, store.find_parameter_form(caller_parameter)?));
    }
    let substitution = TypeSubstitution::from_bindings(bindings.iter().copied().collect());
    let mut context = ConformanceProofContext::new(
        Some(lexical_evidence),
        Some(&snapshot.conformance_index),
        Some(&snapshot.conformance_witness_plans),
        Some(&snapshot.trait_surfaces),
        Some(&snapshot.declarations),
        Some(snapshot.hierarchy.as_ref()),
        Some(store),
    )
    .with_derived_rules(Some(&snapshot.derived_conformance_rules));
    // Marker traits can impose a bound without allocating a runtime slot.
    let mut conformances = BTreeMap::new();
    for constraint in target_evidence.constraints() {
        let GenericConstraint::Conforms { subject, trait_ref } = constraint else {
            continue;
        };
        let GenericObligationProof::Conformance(GenericConformanceProof::Proven(proof)) = prove_constraint(constraint, &substitution, &mut context) else {
            return None;
        };
        conformances.insert(GenericConformanceKey::new(subject.clone(), trait_ref.clone()), proof);
    }
    let slots = target_evidence
        .layout()
        .slots
        .iter()
        .map(|(slot, _)| Some((slot.clone(), conformances.get(&slot.conformance)?.clone())))
        .collect::<Option<Vec<_>>>()?;
    Some(AttributeForwardProof {
        bindings,
        slots,
        lexical_evidence: lexical_evidence.clone(),
        receiver: None,
    })
}

fn visit_conformance_bindings(evidence: &GenericConformanceEvidence, path: &str, visit: &mut impl FnMut(TypeParameterId, TypeId, &str)) {
    match evidence {
        GenericConformanceEvidence::Exact(exact) => {
            for (&parameter, &ty) in exact.impl_environment.bindings.iter() {
                visit(parameter, ty, path);
            }
        }
        GenericConformanceEvidence::Derived(derived) => {
            for (&parameter, &ty) in derived.impl_bindings.bindings().iter() {
                visit(parameter, ty, path);
            }
            for (index, nested) in derived.nested.iter().enumerate() {
                if let NestedGenericEvidence::Conformance(nested) = nested {
                    visit_conformance_bindings(nested, &format!("{path}-{index}"), visit);
                }
            }
        }
        GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => {}
    }
}

fn collect_forwarded_slots(recipe: &RuntimeConformanceSlotRecipe, used: &mut BTreeSet<u16>) {
    match recipe {
        RuntimeConformanceSlotRecipe::Packed(_) => {}
        RuntimeConformanceSlotRecipe::Forwarded(slot) => {
            used.insert(*slot);
        }
        RuntimeConformanceSlotRecipe::Selection { nested_slots, .. } | RuntimeConformanceSlotRecipe::DerivedConditional { nested_slots, .. } => {
            for (_, nested) in nested_slots {
                collect_forwarded_slots(nested, used);
            }
        }
    }
}

fn checked_call_conformance(source: &GenericCallConformanceSource) -> Option<GenericConformanceEvidence> {
    match source {
        GenericCallConformanceSource::Exact { evidence } => Some(GenericConformanceEvidence::Exact(evidence.clone())),
        GenericCallConformanceSource::Derived { evidence } => Some(GenericConformanceEvidence::Derived(evidence.clone())),
        _ => None,
    }
}

/// A generated factory invokes its paired initializer with the same
/// lexical binders. Forwarding by position is valid only for this pair and
/// only when both the direct and the implied witness coordinates agree.
pub(crate) fn constructor_forwarding_len(
    snapshot: &telos_semantic::SemanticSnapshot,
    store: &mut telos_semantic::types::store::TypeStore,
    factory: &CallableId,
    initializer: &CallableId,
) -> Result<usize, ProgramCompileError> {
    if snapshot
        .constructor_initializations
        .get(factory)
        .is_none_or(|pair| &pair.initializer != initializer)
    {
        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
            "unpaired constructor initializer {initializer:?}"
        )));
    }
    let source = callable_generic_evidence(snapshot, factory)?;
    let destination = callable_generic_evidence(snapshot, initializer)?;
    let mut layout = |evidence: &GenericEvidenceEnvironment| {
        evidence
            .plan_header_witness_layout(
                store,
                &snapshot.trait_surfaces,
                &mut package_semantic_query_budget(),
                &telos_semantic::types::outcome::CancellationToken::new(),
            )
            .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("constructor {factory:?} header layout: {error:?}")))
    };
    let headers = layout(&source)?;
    if source.layout() != destination.layout() || headers != layout(&destination)? {
        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
            "initializer {initializer:?} has different evidence coordinates from {factory:?}"
        )));
    }
    Ok(headers.direct_len() + headers.slots().len())
}

/// Project the checked call into the same witness coordinates when emitting
/// an environment and when authenticating its portable form. Method bindings
/// alone omit the receiver and evidence selected by the call site.
pub(crate) fn checked_call_header_plan(
    snapshot: &telos_semantic::SemanticSnapshot,
    store: &mut telos_semantic::types::store::TypeStore,
    caller_callable: &CallableId,
    caller_evidence: &GenericEvidenceEnvironment,
    callee: &CallableId,
    callee_evidence: &GenericEvidenceEnvironment,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    specialization: Option<&telos_semantic::checker::analysis::CallSpecialization>,
    capability: Option<&telos_semantic::dispatch::ConditionalSelectedCallCapability>,
    mut header_budget: telos_semantic::db::QueryBudget,
) -> Result<
    (
        telos_semantic::types::instantiation::GenericInstantiation,
        telos_semantic::generic_evidence::HeaderWitnessEntryPlan,
    ),
    ProgramCompileError,
> {
    let mut callee_instantiation = telos_semantic::types::instantiation::GenericInstantiation::default();
    if let Some(specialization) = specialization {
        for &(parameter, argument) in specialization.bindings.iter() {
            bind_static_argument(&snapshot.store, &mut callee_instantiation, parameter, argument, &specialization.callable)?;
        }
    }
    if let Some(capability) = capability {
        for (&parameter, &ty) in &capability.applicability.bindings {
            callee_instantiation.bind_type(parameter, ty);
        }
    }
    // An evidenced trait selection instantiates the selected impl's
    // own parameters; method-level specialization binds only the
    // callable's generics.
    if let Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) = expression.trait_dispatch.as_ref()
        && let telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived) = &selection.evidence
    {
        for (&parameter, &ty) in derived.impl_bindings.bindings().iter() {
            if callee_instantiation.argument(parameter).is_none() {
                callee_instantiation.bind_type(parameter, ty);
            }
        }
    }
    if let Some(covering) = snapshot
        .callable_definitions
        .get(callee)
        .and_then(|definition| definition.inherent_body_context.as_ref())
        .and_then(|context| context.covering.as_ref())
    {
        for (&impl_parameter, &declaration_parameter) in &covering.impl_to_decl {
            match (
                callee_instantiation.argument(impl_parameter),
                callee_instantiation.argument(declaration_parameter),
            ) {
                (Some(impl_argument), Some(declaration_argument)) if impl_argument != declaration_argument => {
                    return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                        "conflicting covering-impl evidence bindings for {impl_parameter:?} and {declaration_parameter:?} at {callee:?}"
                    )));
                }
                (Some(argument), None) => {
                    bind_static_argument(&snapshot.store, &mut callee_instantiation, declaration_parameter, argument, callee)?;
                }
                (None, Some(argument)) => {
                    bind_static_argument(&snapshot.store, &mut callee_instantiation, impl_parameter, argument, callee)?;
                }
                _ => {}
            }
        }
    }
    // A receiver specialization substitutes the callee owner's
    // class parameters into the checked signature before the
    // where clauses are discharged, so the published binding keys
    // already name them concretely while the call specialization
    // binds only the callable's own generics. Recover each unbound
    // owner parameter from the unique binding key its slot
    // pattern matches.
    bind_receiver_owner_parameters_from_bindings(
        store,
        &mut callee_instantiation,
        callee,
        callee_evidence.layout().slots.iter().map(|(slot_key, _)| slot_key),
        specialization.into_iter().flat_map(|specialization| specialization.conformances.iter()),
    )?;
    // Header-implied witnesses are an authenticated suffix after
    // the canonical direct evidence prefix. The semantic planner
    // owns coordinate matching, exact proof materialization and
    // caller-slot authentication; executable lowering only
    // projects that completed plan into the existing dense runtime
    // conformance environment.
    let mut header_substitution = telos_semantic::types::substitution::TypeSubstitution::new();
    for (&parameter, &ty) in callee_instantiation.type_bindings() {
        header_substitution.bind(parameter, ty);
    }
    for (&parameter, &value) in callee_instantiation.value_bindings() {
        header_substitution.bind_value(parameter, value);
    }
    let mut header_source_evidence = BTreeMap::new();
    for binding in specialization.into_iter().flat_map(|specialization| specialization.conformances.iter()).chain(
        capability
            .into_iter()
            .flat_map(|capability| capability.applicability.conformance_provenance.iter().flatten()),
    ) {
        if let Some(evidence) = checked_call_conformance(&binding.source) {
            match header_source_evidence.entry(binding.callee_conformance.clone()) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(evidence);
                }
                std::collections::btree_map::Entry::Occupied(entry) if entry.get() == &evidence => {}
                std::collections::btree_map::Entry::Occupied(_) => {
                    return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                        "conflicting checked source evidence for header conformance {:?} at call to {callee:?}",
                        binding.callee_conformance
                    )));
                }
            }
        }
    }

    let self_binding_key = match expression.trait_dispatch.as_ref() {
        Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) => Some(selection.evidence.key()),
        _ => None,
    };
    let self_binding = self_binding_key.as_ref().map(|key| (&key.trait_ref.declaration, &key.subject));
    let header_cancellation = telos_semantic::types::outcome::CancellationToken::new();
    let header_plan = callee_evidence
        .plan_header_witness_entry_with_source_evidence_and_self(
            caller_evidence,
            &header_substitution,
            self_binding,
            &header_source_evidence,
            snapshot,
            store,
            &mut header_budget,
            &header_cancellation,
        )
        .map_err(|error| {
            ProgramCompileError::GenericEvidenceLayout(format!(
                "header witness entry planning failed at call to {callee:?} from {caller_callable:?}: {error:?}"
            ))
        })?;
    Ok((callee_instantiation, header_plan))
}

fn add_call_conformance_roots(
    roots: &mut Vec<RuntimeCallRootSpec>,
    module: &ModuleId,
    site: CallEnvironmentSite,
    callable: &CallableId,
    evidence: &GenericConformanceEvidence,
    proof_path: &str,
) {
    visit_conformance_bindings(evidence, proof_path, &mut |parameter, ty, path| {
        roots.push((
            module.clone(),
            site,
            callable.clone(),
            parameter,
            ty,
            format!("call-proof-{}-{}-{path}-{}", site.stable_label(), callable.selector, parameter.index()),
        ));
    });
}

pub(super) type CallProofTypeBinding = (telos_type_meta::StableTypeParameterRef, RuntimeTypeRecipe);

struct CallProofProjection<'a> {
    snapshot: &'a telos_semantic::SemanticSnapshot,
    caller: &'a CallableId,
    caller_evidence: &'a GenericEvidenceEnvironment,
    type_binding: &'a dyn Fn(TypeParameterId, TypeId) -> Option<CallProofTypeBinding>,
}

fn materialize_projected_antecedent_recipe(
    antecedent: &super::semantic_lowering::ProjectedAntecedentSlot,
    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    caller_callable: &telos_semantic::identity::CallableId,
    snapshot: &telos_semantic::SemanticSnapshot,
) -> Result<(u16, crate::typing::RuntimeConformanceSlotRecipe), ProgramCompileError> {
    match antecedent {
        super::semantic_lowering::ProjectedAntecedentSlot::Selection {
            slot,
            selection,
            selector,
            nested,
        } => {
            let callable = telos_semantic::trait_dispatch::selected_callable(selection).ok_or_else(|| {
                ProgramCompileError::GenericEvidenceLayout(format!("trait-default antecedent slot {slot} selects a non-callable runtime requirement"))
            })?;
            let nested_slots = nested
                .iter()
                .map(|child| materialize_projected_antecedent_recipe(child, caller_evidence, caller_callable, snapshot))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice();
            Ok((
                *slot,
                crate::typing::RuntimeConformanceSlotRecipe::Selection {
                    callable,
                    selector: selector.clone(),
                    nested_slots,
                },
            ))
        }
        super::semantic_lowering::ProjectedAntecedentSlot::Assumed {
            slot,
            conformance,
            requirement,
            ..
        } => {
            let caller_slot_key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone());
            let caller_slot =
                super::semantic_lowering::caller_evidence_slot_for(caller_evidence, caller_callable, &caller_slot_key, snapshot).ok_or_else(|| {
                    ProgramCompileError::GenericEvidenceLayout(format!(
                        "trait-default antecedent slot {slot} assumed conformance {conformance:?} has no caller slot for requirement {requirement:?}"
                    ))
                })?;
            Ok((*slot, crate::typing::RuntimeConformanceSlotRecipe::Forwarded(caller_slot)))
        }
    }
}

fn packed_slot(
    snapshot: &telos_semantic::SemanticSnapshot,
    proof: &telos_semantic::generic_evidence::GenericConformanceKey,
    requirement: &telos_semantic::traits::TraitRequirementId,
) -> Result<RuntimeConformanceSlotRecipe, ProgramCompileError> {
    super::semantic_lowering::packed_requirement(snapshot, &proof.trait_ref, requirement)
        .map(|spec| RuntimeConformanceSlotRecipe::Packed(Arc::new(spec)))
        .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("invalid packed requirement: {error}")))
}

impl CallProofProjection<'_> {
    fn selected_slot(
        &self,
        store: &mut telos_semantic::types::store::TypeStore,
        evidence: &GenericConformanceEvidence,
        key: &GenericEvidenceSlotKey,
        mut nested_slots: Vec<(u16, RuntimeConformanceSlotRecipe)>,
        is_nested: bool,
    ) -> Result<RuntimeConformanceSlotRecipe, ProgramCompileError> {
        use telos_semantic::impls::RequirementSelectionTemplate;

        let (selection, bindings) = match evidence {
            GenericConformanceEvidence::Exact(exact) => {
                if is_nested && !super::semantic_lowering::exact_prerequisite_has_flat_runtime_environment(exact) {
                    let antecedents = super::semantic_lowering::project_antecedent_slots(evidence, self.snapshot).map_err(|error| {
                        ProgramCompileError::GenericEvidenceLayout(format!("failed to project recursive exact trait-header antecedent evidence: {error}"))
                    })?;
                    for antecedent in antecedents.iter() {
                        nested_slots.push(materialize_projected_antecedent_recipe(
                            antecedent,
                            self.caller_evidence,
                            self.caller,
                            self.snapshot,
                        )?);
                    }
                }
                (exact.requirements.get(&key.requirement), &exact.impl_environment.bindings)
            }
            GenericConformanceEvidence::Derived(derived) => (derived.requirements().get(&key.requirement), derived.impl_bindings.bindings()),
            GenericConformanceEvidence::Assumed(assumed) => {
                if matches!(assumed.origin, telos_semantic::generic_evidence::AssumedConformanceOrigin::Packed) && assumed.key.is_packed_self(store) {
                    return packed_slot(self.snapshot, &assumed.key, &key.requirement);
                }
                if !assumed.has_direct_runtime_authority() {
                    return Err(ProgramCompileError::GenericEvidenceLayout(
                        "assumed nested conformance has no direct transport authority".into(),
                    ));
                }
                let caller_key = GenericEvidenceSlotKey::new(assumed.key.clone(), key.requirement.clone());
                let slot =
                    super::semantic_lowering::caller_evidence_slot_for(self.caller_evidence, self.caller, &caller_key, self.snapshot).ok_or_else(|| {
                        ProgramCompileError::GenericEvidenceLayout(format!(
                            "assumed nested conformance {:?} has no caller slot for requirement {:?}",
                            assumed.key, key.requirement
                        ))
                    })?;
                return Ok(RuntimeConformanceSlotRecipe::Forwarded(slot));
            }
            GenericConformanceEvidence::CompilerDerived(_) => {
                return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                    "compiler-derived nested conformance has no runtime witness for requirement {:?}",
                    key.requirement
                )));
            }
        };

        let selection = selection.ok_or_else(|| {
            ProgramCompileError::GenericEvidenceLayout(format!("conformance {:?} lacks selected requirement {:?}", evidence.key(), key.requirement))
        })?;
        let callable = telos_semantic::trait_dispatch::selected_callable(selection).ok_or_else(|| {
            ProgramCompileError::GenericEvidenceLayout(format!(
                "conformance {:?} selects non-callable runtime requirement {:?}",
                evidence.key(),
                key.requirement
            ))
        })?;
        let selector = self
            .snapshot
            .trait_surfaces
            .get(&key.conformance.trait_ref.declaration)
            .and_then(|surface| surface.get(&key.requirement))
            .map(|member| member.requirement.selector.clone())
            .unwrap_or_else(|| key.requirement.selector.clone());

        // Receiver-dispatched witnesses (trait defaults and non-conditional
        // inherent methods) do not execute in the selected conformance impl's
        // generic environment, including when reached through a header suffix.
        // A trait default whose own trait header carries conformances still
        // retains its projected header antecedent slots.
        if matches!(
            selection,
            RequirementSelectionTemplate::TraitDefault { .. } | RequirementSelectionTemplate::InherentCallable { conditional_impl: None, .. }
        ) {
            let carried_nested = if matches!(selection, RequirementSelectionTemplate::TraitDefault { .. }) {
                nested_slots.into_boxed_slice()
            } else {
                Box::new([])
            };
            return Ok(RuntimeConformanceSlotRecipe::Selection {
                callable,
                selector,
                nested_slots: carried_nested,
            });
        }
        if is_nested {
            match selection {
                RequirementSelectionTemplate::ConditionalInherent { .. } | RequirementSelectionTemplate::InherentCallable { conditional_impl: Some(_), .. } => {
                    return Err(ProgramCompileError::GenericEvidenceLayout(
                        "conditional inherent selections in nested conformance slots are not supported without specialized runtime environment".into(),
                    ));
                }
                // Preserve the receiver-dispatched paths. These witnesses do
                // not execute in the selected conformance impl's environment.
                RequirementSelectionTemplate::InherentCallable { conditional_impl: None, .. } | RequirementSelectionTemplate::TraitDefault { .. } => {
                    return Ok(RuntimeConformanceSlotRecipe::Selection {
                        callable,
                        selector,
                        nested_slots: Box::new([]),
                    });
                }
                _ => {}
            }
        }

        let mut type_bindings = Vec::with_capacity(bindings.len());
        for (&parameter, &ty) in bindings.iter() {
            type_bindings.push((self.type_binding)(parameter, ty).ok_or_else(|| {
                ProgramCompileError::GenericEvidenceLayout(format!(
                    "conformance {:?} has no runtime type recipe for impl parameter {parameter:?}",
                    evidence.key()
                ))
            })?);
        }
        type_bindings.sort_by(|(left, _), (right, _)| left.cmp(right));

        if let GenericConformanceEvidence::Derived(derived) = evidence {
            self.derived_prerequisites(store, derived, &mut nested_slots)?;
        }
        nested_slots.sort_by_key(|(slot, _)| *slot);
        if let Some(pair) = nested_slots.windows(2).find(|pair| pair[0].0 == pair[1].0 && pair[0].1 != pair[1].1) {
            return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                "conflicting nested conformance recipes for slot {} at call to {callable:?}",
                pair[0].0
            )));
        }
        nested_slots.dedup_by(|(right, _), (left, _)| right == left);

        Ok(if type_bindings.is_empty() && matches!(evidence, GenericConformanceEvidence::Exact(_)) {
            RuntimeConformanceSlotRecipe::Selection {
                callable,
                selector,
                nested_slots: nested_slots.into_boxed_slice(),
            }
        } else {
            RuntimeConformanceSlotRecipe::DerivedConditional {
                callable,
                selector,
                type_bindings: type_bindings.into_boxed_slice(),
                nested_slots: nested_slots.into_boxed_slice(),
            }
        })
    }

    fn derived_prerequisites(
        &self,
        store: &mut telos_semantic::types::store::TypeStore,
        evidence: &telos_semantic::generic_evidence::DerivedConformanceEvidence,
        slots: &mut Vec<(u16, RuntimeConformanceSlotRecipe)>,
    ) -> Result<(), ProgramCompileError> {
        use telos_semantic::generic_evidence::{DerivedConformanceOrigin, GenericConformanceKey};
        use telos_semantic::types::parameter::GenericConstraint;

        let signature = match &evidence.origin {
            DerivedConformanceOrigin::ConditionalSource { exact_source } => self
                .snapshot
                .conformance_witness_plans
                .get(&exact_source.source_head)
                .and_then(|plan| plan.generic_signature.as_ref()),
            DerivedConformanceOrigin::GuardedRule { rule, .. } => Some(&rule.generic_signature),
        };
        let Some(signature) = signature else {
            return if evidence.nested.is_empty() {
                Ok(())
            } else {
                Err(ProgramCompileError::GenericEvidenceLayout(format!(
                    "derived conformance {:?} has nested proofs but no published generic signature",
                    evidence.origin
                )))
            };
        };
        if signature.constraints.len() != evidence.nested.len() {
            return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                "derived conformance nested proof count {} does not match source constraint count {}",
                evidence.nested.len(),
                signature.constraints.len()
            )));
        }
        let layout = GenericEvidenceEnvironment::try_from_constraints(&signature.constraints, signature.owner.clone(), &self.snapshot.trait_surfaces)
            .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("{error:?}")))?;
        // Non-conformance constraints retain their positions in the checked
        // proof. Runtime slots use the same canonical layout as the impl body.
        for (constraint, nested) in signature.constraints.iter().zip(evidence.nested.iter()) {
            match (constraint, nested) {
                (GenericConstraint::Conforms { subject, trait_ref }, NestedGenericEvidence::Conformance(proof)) => {
                    let conformance = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                    let arguments = trait_ref
                        .arguments
                        .iter()
                        .map(|&arg| evidence.impl_bindings.try_apply(store, arg))
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("derived nested trait instantiation failed: {error:?}")))?;
                    let expected_trait_ref = telos_semantic::traits::TraitRef::new(trait_ref.declaration.clone(), arguments);
                    let actual = proof.key().trait_ref;
                    if actual != expected_trait_ref {
                        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                            "derived nested proof trait {actual:?} does not match expected constraint trait {expected_trait_ref:?}",
                        )));
                    }
                    for (key, slot) in layout.layout().slots.iter().filter(|(key, _)| key.conformance == conformance) {
                        slots.push((*slot, self.selected_slot(store, proof, key, Vec::new(), true)?));
                    }
                }
                (GenericConstraint::Equivalent { .. }, NestedGenericEvidence::Equivalent)
                | (GenericConstraint::Subtype { .. }, NestedGenericEvidence::Subtype) => {}
                _ => {
                    return Err(ProgramCompileError::GenericEvidenceLayout(
                        "derived nested proof does not align with its source constraint".into(),
                    ));
                }
            }
        }
        // An impl body has the same checked one-hop suffix as an
        // ordinary generic callable. Its premises are the checked source
        // proofs for that suffix, not a trait default's own Self witnesses.
        let mut headers = evidence.impl_bindings.clone();
        for (&parameter, &ty) in evidence.impl_bindings.bindings() {
            if let telos_semantic::types::store::TypeData::ExactCase { enum_type, .. } = store.get(ty) {
                // Only the header owner is the enclosing sum. The method's
                // type bindings and the value retain the exact case.
                headers.bind(parameter, *enum_type);
            }
        }
        let sources = evidence
            .nested
            .iter()
            .filter_map(|nested| match nested {
                NestedGenericEvidence::Conformance(proof) => Some((proof.key(), proof.clone())),
                _ => None,
            })
            .collect();
        let plan = layout
            .plan_header_witness_entry_with_source_evidence(
                self.caller_evidence,
                &headers,
                &sources,
                self.snapshot,
                store,
                &mut package_semantic_query_budget(),
                &telos_semantic::types::outcome::CancellationToken::new(),
            )
            .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("conditional implementation header: {error:?}")))?;
        for entry in plan.entries() {
            // A nested impl recipe authenticates direct caller slots only.
            // Keep the direct forwarded source above and let checked method
            // entry instantiate its header against the actual bindings.
            // Only the top-level call can forward a caller header coordinate.
            if matches!(entry.source, telos_semantic::generic_evidence::HeaderWitnessEntrySource::Forwarded { .. }) {
                continue;
            }
            slots.push((entry.slot, self.header_slot(store, entry)?));
        }
        Ok(())
    }

    fn header_slot(
        &self,
        store: &mut telos_semantic::types::store::TypeStore,
        entry: &telos_semantic::generic_evidence::HeaderWitnessEntry,
    ) -> Result<RuntimeConformanceSlotRecipe, ProgramCompileError> {
        use telos_semantic::generic_evidence::HeaderWitnessEntrySource;
        let prerequisite = match &entry.source {
            HeaderWitnessEntrySource::Packed { view, constraint_index } => {
                let spec = super::semantic_lowering::packed_header_requirement(self.snapshot, view, *constraint_index, &entry.coordinate.requirement)
                    .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("invalid packed header: {error}")))?;
                return Ok(RuntimeConformanceSlotRecipe::Packed(Arc::new(spec)));
            }
            // The semantic planner authenticated this coordinate in its
            // original type arena. Preserve its exact caller slot.
            HeaderWitnessEntrySource::Forwarded { caller_slot, .. } => return Ok(RuntimeConformanceSlotRecipe::Forwarded(*caller_slot)),
            HeaderWitnessEntrySource::Exact(witness) => GenericConformanceEvidence::Exact(witness.prerequisite.clone()),
            HeaderWitnessEntrySource::Evidenced(witness) => witness.prerequisite.clone(),
        };
        let key = GenericEvidenceSlotKey::new(prerequisite.key(), entry.coordinate.requirement.clone());
        self.selected_slot(store, &prerequisite, &key, Vec::new(), false)
    }
}

/// Projects one already-checked conformance requirement into the same runtime
/// slot recipe used by ordinary generic calls.
///
/// Attribute installation calls this only after static hook execution retained
/// the exact proof. This performs no trait discovery and no name-based witness
/// lookup.
pub(super) fn project_checked_conformance_slot(
    snapshot: &telos_semantic::SemanticSnapshot,
    caller: &CallableId,
    caller_evidence: &GenericEvidenceEnvironment,
    evidence: &GenericConformanceEvidence,
    key: &GenericEvidenceSlotKey,
    type_binding: &dyn Fn(TypeParameterId, TypeId) -> Option<CallProofTypeBinding>,
) -> Result<RuntimeConformanceSlotRecipe, ProgramCompileError> {
    let mut store = (*snapshot.store).clone();
    CallProofProjection {
        snapshot,
        caller,
        caller_evidence,
        type_binding,
    }
    .selected_slot(&mut store, evidence, key, Vec::new(), false)
}

fn is_universe_conformance_source(path: &[&str]) -> bool {
    matches!(
        path.first().copied(),
        Some(
            "collection"
                | "text"
                | "iteration"
                | "tuple"
                | "pack"
                | "record"
                | "bool"
                | "char"
                | "float"
                | "int"
                | "nil"
                | "number"
                | "string"
                | "string_index"
                | "symbol"
                | "unit"
        )
    )
}

/// A constructor super-call is checked against the factory, whose local
/// binders remain canonical. Its executable recipe names the paired
/// initializer published by body analysis.
fn call_environment_target<'a>(
    analysis: &'a telos_semantic::checker::analysis::CallableAnalysis,
    range: telos_common::range::SourceRange,
    specialization: &'a telos_semantic::checker::analysis::CallSpecialization,
) -> &'a telos_semantic::identity::CallableId {
    analysis
        .constructor_super_initializer
        .as_ref()
        .filter(|resolution| resolution.call_range == range)
        .map_or(&specialization.callable, |resolution| &resolution.initializer)
}

/// A covering impl body uses impl-owned parameters while its public call
/// specialization uses declaration-owned parameters. Keep both coordinates in
/// the callee's executable environment without changing the semantic product.
fn close_covering_body_bindings(
    snapshot: &telos_semantic::SemanticSnapshot,
    callee: &telos_semantic::identity::CallableId,
    bindings: impl IntoIterator<Item = (telos_semantic::types::id::TypeParameterId, telos_semantic::types::id::TypeId)>,
) -> Result<BTreeMap<telos_semantic::types::id::TypeParameterId, telos_semantic::types::id::TypeId>, ProgramCompileError> {
    let mut closed = BTreeMap::new();
    for (parameter, ty) in bindings {
        if closed.insert(parameter, ty).is_some_and(|previous| previous != ty) {
            return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                "conflicting runtime call binding for {parameter:?} at {callee:?}"
            )));
        }
    }
    let Some(covering) = snapshot
        .callable_definitions
        .get(callee)
        .and_then(|definition| definition.inherent_body_context.as_ref())
        .and_then(|context| context.covering.as_ref())
    else {
        return Ok(closed);
    };
    for (&impl_parameter, &declaration_parameter) in &covering.impl_to_decl {
        match (closed.get(&impl_parameter), closed.get(&declaration_parameter)) {
            (Some(impl_type), Some(declaration_type)) if impl_type != declaration_type => {
                return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                    "conflicting covering-impl call bindings for {impl_parameter:?} and {declaration_parameter:?} at {callee:?}"
                )));
            }
            (Some(&ty), None) => {
                closed.insert(declaration_parameter, ty);
            }
            (None, Some(&ty)) => {
                closed.insert(impl_parameter, ty);
            }
            _ => {}
        }
    }
    Ok(closed)
}

fn static_argument_kind(
    store: &telos_semantic::types::store::TypeStore,
    argument: telos_semantic::types::store::StaticArgument,
) -> telos_semantic::types::id::KindId {
    use telos_semantic::types::{id::KindId, store::StaticArgument};

    match argument {
        StaticArgument::Term(ty) => store.kind_of(ty),
        StaticArgument::RecordRow(_) => KindId::RECORD_ROW,
        StaticArgument::DynamicType => KindId::TYPE,
        StaticArgument::Value(val) => match store.value_data(val) {
            Some(telos_semantic::static_value::StaticValueData::Type(ty)) => store.kind_of(*ty),
            _ => KindId::TYPE,
        },
    }
}

fn validate_static_argument_kind(
    store: &telos_semantic::types::store::TypeStore,
    parameter: telos_semantic::types::id::TypeParameterId,
    argument: telos_semantic::types::store::StaticArgument,
    callable: &telos_semantic::identity::CallableId,
) -> Result<telos_semantic::types::id::KindId, ProgramCompileError> {
    let expected = store.type_parameter(parameter).kind;
    let actual = static_argument_kind(store, argument);
    if actual != expected {
        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
            "runtime callable {callable:?} has static argument kind {actual:?} for parameter {parameter:?}, expected {expected:?}"
        )));
    }
    Ok(expected)
}

fn runtime_type_root_for_static_argument(
    store: &mut telos_semantic::types::store::TypeStore,
    parameter: telos_semantic::types::id::TypeParameterId,
    argument: telos_semantic::types::store::StaticArgument,
    callable: &telos_semantic::identity::CallableId,
) -> Result<Option<telos_semantic::types::id::TypeId>, ProgramCompileError> {
    use telos_semantic::types::{id::KindId, store::StaticArgument};

    let kind = validate_static_argument_kind(store, parameter, argument, callable)?;
    // Proper types, type constructors, first-class pack representations, and
    // value-classified parameters (e.g. `C: Currency`, `P: PermissionKind`)
    // retain runtime call-environment bindings. Rows and dynamic placeholders
    // have no runtime type-environment slot.
    let is_type_term_kind = kind == KindId::TYPE
        || matches!(
            store.get_kind(kind),
            telos_semantic::types::kind::KindData::Arrow { .. } | telos_semantic::types::kind::KindData::PackRepr { .. }
        );
    if !is_type_term_kind {
        return Ok(None);
    }
    match argument {
        StaticArgument::Term(ty) => Ok(Some(ty)),
        StaticArgument::Value(val) if store.type_parameter(parameter).value_classifier.is_some() => {
            Ok(Some(store.intern_with_kind(telos_semantic::types::store::TypeData::Exact(val), KindId::TYPE)))
        }
        StaticArgument::DynamicType | StaticArgument::Value(_) => Ok(None),
        StaticArgument::RecordRow(_) => unreachable!("record-row kind was validated against a type parameter"),
    }
}

fn bind_static_argument(
    store: &telos_semantic::types::store::TypeStore,
    instantiation: &mut telos_semantic::types::instantiation::GenericInstantiation,
    parameter: telos_semantic::types::id::TypeParameterId,
    argument: telos_semantic::types::store::StaticArgument,
    callable: &telos_semantic::identity::CallableId,
) -> Result<(), ProgramCompileError> {
    use telos_semantic::types::store::StaticArgument;

    validate_static_argument_kind(store, parameter, argument, callable)?;
    match argument {
        StaticArgument::Term(ty) => instantiation.bind_type(parameter, ty),
        StaticArgument::RecordRow(row) => instantiation.bind_row(parameter, row),
        StaticArgument::Value(value) => instantiation.bind_value(parameter, value),
        StaticArgument::DynamicType => instantiation.bind_dynamic(parameter),
    }
    Ok(())
}

/// Collects canonical owners referenced by a runtime metadata type root.
/// These are graph requirements rather than linked reads: metadata preserves
/// declaration identity, while runtime values are projected by their own
/// semantic requirements.
struct RuntimeMetadataTypeOwnerCollector<'a> {
    store: &'a telos_semantic::types::store::TypeStore,
    static_domain_constructors: &'a BTreeMap<telos_semantic::types::id::StaticDomainId, Box<[telos_semantic::types::id::AlgebraicStaticConstructorId]>>,
    associated_domain_constructors:
        &'a BTreeMap<telos_semantic::identity::AssociatedStaticDomainDeclarationId, Box<[telos_semantic::types::id::AlgebraicStaticConstructorId]>>,
    owners: BTreeSet<ModuleId>,
    seen_types: BTreeSet<telos_semantic::types::id::TypeId>,
    seen_rows: BTreeSet<telos_semantic::types::id::RecordRowId>,
    seen_lambdas: BTreeSet<telos_semantic::types::id::TypeLambdaId>,
    seen_scoped: BTreeSet<telos_semantic::types::id::ScopedTypeId>,
    seen_kinds: BTreeSet<telos_semantic::types::id::KindId>,
    seen_static_domains: BTreeSet<telos_semantic::types::id::StaticDomainId>,
    seen_static_constructors: BTreeSet<telos_semantic::types::id::AlgebraicStaticConstructorId>,
}

impl<'a> RuntimeMetadataTypeOwnerCollector<'a> {
    fn new(
        store: &'a telos_semantic::types::store::TypeStore,
        static_domain_constructors: &'a BTreeMap<telos_semantic::types::id::StaticDomainId, Box<[telos_semantic::types::id::AlgebraicStaticConstructorId]>>,
        associated_domain_constructors: &'a BTreeMap<
            telos_semantic::identity::AssociatedStaticDomainDeclarationId,
            Box<[telos_semantic::types::id::AlgebraicStaticConstructorId]>,
        >,
    ) -> Self {
        Self {
            store,
            static_domain_constructors,
            associated_domain_constructors,
            owners: BTreeSet::new(),
            seen_types: BTreeSet::new(),
            seen_rows: BTreeSet::new(),
            seen_lambdas: BTreeSet::new(),
            seen_scoped: BTreeSet::new(),
            seen_kinds: BTreeSet::new(),
            seen_static_domains: BTreeSet::new(),
            seen_static_constructors: BTreeSet::new(),
        }
    }

    fn add_declaration(&mut self, declaration: &telos_modules::DeclarationId) {
        self.owners.insert(declaration.module.clone());
    }

    fn add_parameter(&mut self, parameter: telos_semantic::types::id::TypeParameterId) {
        use telos_semantic::types::parameter::TypeParameterOwner;

        match &self.store.type_parameter(parameter).owner {
            TypeParameterOwner::Declaration(declaration) => self.add_declaration(declaration),
            TypeParameterOwner::Callable(callable) => {
                self.owners.insert(callable.module().clone());
            }
            TypeParameterOwner::Impl(implementation) => {
                self.owners.insert(implementation.module.clone());
            }
        }
    }

    fn add_static_domain(&mut self, domain: telos_semantic::types::id::StaticDomainId) {
        use telos_semantic::types::{parameter::TypeParameterOwner, store::StaticDomainData};

        if !self.seen_static_domains.insert(domain) {
            return;
        }
        let (owner, constructors) = match self.store.static_domain(domain).cloned() {
            Some(StaticDomainData::Nominal { declaration }) => {
                self.add_declaration(&declaration);
                (Some(declaration), self.static_domain_constructors.get(&domain).cloned())
            }
            Some(StaticDomainData::Associated { declaration, owner_arguments }) => {
                self.add_declaration(&declaration.owner);
                for argument in owner_arguments.iter().copied() {
                    self.add_static_argument(argument);
                }
                (Some(declaration.owner.clone()), self.associated_domain_constructors.get(&declaration).cloned())
            }
            Some(StaticDomainData::ConstInt) | None => (None, None),
        };

        if let Some(owner) = owner {
            let parameters = self.store.type_parameters_for_owner(&TypeParameterOwner::Declaration(owner));
            let kinds = parameters
                .into_iter()
                .map(|parameter| self.store.type_parameter(parameter).kind)
                .collect::<Vec<_>>();
            for kind in kinds {
                self.add_kind(kind);
            }
        }

        if let Some(constructors) = constructors {
            for constructor in constructors.iter().copied() {
                self.add_static_constructor(constructor);
            }
        }
    }

    fn add_static_constructor(&mut self, constructor: telos_semantic::types::id::AlgebraicStaticConstructorId) {
        if !self.seen_static_constructors.insert(constructor) {
            return;
        }
        let Some(constructor) = self.store.static_constructor(constructor) else {
            return;
        };
        let declaration = constructor.declaration.clone();
        let parameter_kinds = constructor.parameter_kinds.to_vec();
        self.add_declaration(&declaration);
        for kind in parameter_kinds {
            self.add_kind(kind);
        }
    }

    fn add_kind(&mut self, kind: telos_semantic::types::id::KindId) {
        use telos_semantic::types::kind::KindData;

        if !self.seen_kinds.insert(kind) {
            return;
        }
        match self.store.get_kind(kind) {
            KindData::Arrow { parameters, result } => {
                let (parameters, result) = (parameters.to_vec(), *result);
                for parameter in parameters {
                    self.add_type(parameter.element);
                }
                self.add_type(result);
            }
            KindData::Row { field } => {
                let field = *field;
                self.add_type(field);
            }
            KindData::PackRepr { element, .. } => {
                let element = *element;
                self.add_type(element);
            }
            KindData::StaticDomain(domain) => self.add_static_domain(*domain),
            KindData::Type | KindData::SelectorRow | KindData::Bound { .. } | KindData::Parameter(_) => {}
        }
    }

    fn add_static_argument(&mut self, argument: telos_semantic::types::store::StaticArgument) {
        use telos_semantic::types::store::StaticArgument;

        match argument {
            StaticArgument::Term(ty) => self.add_type(ty),
            StaticArgument::RecordRow(row) => self.add_row(row),
            StaticArgument::DynamicType | StaticArgument::Value(_) => {}
        }
    }

    fn add_tuple_remainder(&mut self, remainder: telos_semantic::types::store::AnonymousTupleRemainder) {
        if let telos_semantic::types::store::AnonymousTupleRemainder::Typed(ty) = remainder {
            self.add_type(ty);
        }
    }

    fn add_record_remainder(&mut self, remainder: telos_semantic::types::row::AnonymousRecordRemainder) {
        self.add_type(remainder.key_type());
        if let Some(value_type) = remainder.value_type() {
            self.add_type(value_type);
        }
    }

    fn add_row(&mut self, row_id: telos_semantic::types::id::RecordRowId) {
        use telos_semantic::types::row::RecordRowTail;

        if !self.seen_rows.insert(row_id) {
            return;
        }
        let row = self.store.record_row(row_id);
        for field in row.fields.iter() {
            self.add_type(field.ty);
        }
        match row.tail {
            RecordRowTail::Closed => {}
            RecordRowTail::Anonymous(remainder) => self.add_record_remainder(remainder),
            RecordRowTail::Parameter(parameter) => self.add_parameter(parameter),
            RecordRowTail::Projection(ty) => self.add_type(ty),
        }
    }

    fn add_type(&mut self, ty: telos_semantic::types::id::TypeId) {
        use telos_semantic::types::store::TypeData;
        use telos_semantic::types::type_member::{ProjectionSubject, TypeMemberArgument};

        if !self.seen_types.insert(ty) {
            return;
        }
        match self.store.get(ty) {
            TypeData::Any | TypeData::BoundType(_) | TypeData::Exact(_) => {}
            TypeData::TypeForm(kind) => self.add_kind(*kind),
            TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => self.add_declaration(declaration),
            TypeData::StaticDomainForm { domain } => self.add_static_domain(*domain),
            TypeData::Applied { origin, arguments } => {
                self.add_type(*origin);
                for argument in arguments.iter().copied() {
                    self.add_static_argument(argument);
                }
            }
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                self.add_declaration(definition);
                self.add_kind(*result_kind);
                for argument in arguments.iter().copied() {
                    self.add_static_argument(argument);
                }
            }
            TypeData::ExactCase { variant, enum_type } => {
                self.add_declaration(&self.store.variant_identity(*variant).owner);
                self.add_type(*enum_type);
            }
            TypeData::Union(members)
            | TypeData::Intersection(members)
            | TypeData::TypePack(members)
            | TypeData::TypePackConcat(members)
            | TypeData::LabeledTypePackConcat(members) => {
                for member in members.iter().copied() {
                    self.add_type(member);
                }
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                for member in fixed.iter().copied() {
                    self.add_type(member);
                }
                self.add_tuple_remainder(*remainder);
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                for member in fixed.iter() {
                    self.add_type(member.element);
                }
                self.add_tuple_remainder(*remainder);
            }
            TypeData::Tuple(tuple) => {
                for element in tuple.elements.iter() {
                    self.add_type(element.ty);
                }
                self.add_tuple_remainder(tuple.positional_remainder);
                self.add_tuple_remainder(tuple.labeled_remainder);
            }
            TypeData::Record(row) => self.add_row(*row),
            TypeData::Surface(row) | TypeData::SurfaceRow(row) | TypeData::RecursiveSurface(row) => {
                use telos_semantic::types::row::SurfaceRowTail;
                let row_data = self.store.surface_row(*row).clone();
                for entry in row_data.entries.iter() {
                    for arm in entry.arms.iter() {
                        self.add_type(arm.signature);
                    }
                }
                for entry in row_data.rest_entries.iter() {
                    for arm in entry.arms.iter() {
                        self.add_type(arm.signature);
                    }
                }
                match row_data.tail {
                    SurfaceRowTail::Closed | SurfaceRowTail::Open => {}
                    SurfaceRowTail::Parameter(parameter) => self.add_parameter(parameter),
                    SurfaceRowTail::Projection(ty) => self.add_type(ty),
                }
            }
            TypeData::SurfaceSelf(_) => {}
            TypeData::LabeledTypePack(elements) => {
                for element in elements.iter() {
                    self.add_type(element.element);
                }
            }
            TypeData::CompleteTypePack { positionals, labeled }
            | TypeData::TupleFromPacks { positionals, labeled }
            | TypeData::PackFromPacks { positionals, labeled } => {
                self.add_type(*positionals);
                self.add_type(*labeled);
            }
            TypeData::Pack(pack) => {
                for element in pack.elements.iter() {
                    self.add_type(element.ty);
                }
                self.add_tuple_remainder(pack.positional_remainder);
                self.add_tuple_remainder(pack.labeled_remainder);
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                self.add_type(*positionals);
                self.add_type(*labeled);
                self.add_type(*return_type);
            }
            TypeData::Callable(callable) => {
                for parameter in callable.parameters.iter() {
                    self.add_type(parameter.ty);
                }
                self.add_type(callable.return_type);
            }
            TypeData::Family(family) => {
                for member in self.store.get_family(*family).members.iter() {
                    self.add_type(member.ty);
                }
            }
            TypeData::Parameter(parameter) => self.add_parameter(*parameter),
            TypeData::Lambda(lambda) => self.add_lambda(*lambda),
            TypeData::SelfType(term) => self.add_declaration(&term.owner),
            TypeData::Existential { trait_ref, associated } => {
                self.add_declaration(&trait_ref.declaration);
                for argument in trait_ref.arguments.iter().copied() {
                    self.add_type(argument);
                }
                for (requirement, ty) in associated.iter() {
                    self.add_declaration(&requirement.owner);
                    self.add_type(*ty);
                }
            }
            TypeData::AssociatedProjection(projection) => {
                self.add_declaration(&projection.trait_ref.declaration);
                self.add_declaration(&projection.requirement.owner);
                self.add_type(projection.subject);
                for argument in projection.trait_ref.arguments.iter().copied() {
                    self.add_type(argument);
                }
            }
            TypeData::TypeMemberProjection(projection) => {
                if let Some(source) = &projection.source_declaration {
                    self.add_declaration(&source.owner);
                }
                match &projection.subject {
                    ProjectionSubject::Type(subject) => self.add_type(*subject),
                    ProjectionSubject::RecordRow(row) => self.add_row(*row),
                }
                for argument in projection.arguments.iter() {
                    match argument {
                        TypeMemberArgument::Type(argument) => self.add_type(*argument),
                        TypeMemberArgument::RecordRow(row) => self.add_row(*row),
                        TypeMemberArgument::Const(_) => {}
                    }
                }
            }
            TypeData::StaticData(term) => {
                self.add_static_domain(term.domain);
                if let Some(constructor) = self.store.static_constructor(term.constructor) {
                    self.add_declaration(&constructor.declaration);
                }
                for argument in term.arguments.iter().copied() {
                    self.add_static_argument(argument);
                }
            }
            TypeData::Never | TypeData::Unit | TypeData::ConstInt(_) => {}
        }
    }

    fn add_lambda(&mut self, lambda: telos_semantic::types::id::TypeLambdaId) {
        if self.seen_lambdas.insert(lambda) {
            let (parameter_kinds, result_kind, body) = {
                let lambda = self.store.arena().get_lambda(lambda);
                (lambda.parameter_kinds.to_vec(), lambda.result_kind, lambda.body)
            };
            for kind in parameter_kinds {
                self.add_kind(kind);
            }
            self.add_kind(result_kind);
            self.add_scoped_type(body);
        }
    }

    fn add_scoped_type(&mut self, scoped: telos_semantic::types::id::ScopedTypeId) {
        use telos_semantic::types::type_lambda::{ScopedRecordRowTail, ScopedRecordTail, ScopedTypeData};

        if !self.seen_scoped.insert(scoped) {
            return;
        }
        match self.store.arena().get_scoped(scoped) {
            ScopedTypeData::Bound { .. } => {}
            ScopedTypeData::Free(ty) => self.add_type(*ty),
            ScopedTypeData::Applied { origin, arguments } => {
                self.add_scoped_type(*origin);
                for argument in arguments.iter().copied() {
                    self.add_scoped_type(argument);
                }
            }
            ScopedTypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                self.add_declaration(definition);
                self.add_kind(*result_kind);
                for argument in arguments.iter().copied() {
                    match argument {
                        telos_semantic::types::type_lambda::ScopedStaticArgument::Term(ty) => self.add_scoped_type(ty),
                        telos_semantic::types::type_lambda::ScopedStaticArgument::RecordRow(row) => self.add_row(row),
                        telos_semantic::types::type_lambda::ScopedStaticArgument::DynamicType
                        | telos_semantic::types::type_lambda::ScopedStaticArgument::Value(_) => {}
                    }
                }
            }
            ScopedTypeData::Union(members)
            | ScopedTypeData::TypePack(members)
            | ScopedTypeData::TypePackConcat(members)
            | ScopedTypeData::LabeledTypePackConcat(members) => {
                for member in members.iter().copied() {
                    self.add_scoped_type(member);
                }
            }
            ScopedTypeData::OpenTypePack { fixed, remainder } => {
                for member in fixed.iter().copied() {
                    self.add_scoped_type(member);
                }
                if let telos_semantic::types::type_lambda::ScopedPackRemainder::Typed(ty) = remainder {
                    self.add_scoped_type(*ty);
                }
            }
            ScopedTypeData::OpenLabeledTypePack { fixed, remainder } => {
                for member in fixed.iter() {
                    self.add_scoped_type(member.element);
                }
                if let telos_semantic::types::type_lambda::ScopedPackRemainder::Typed(ty) = remainder {
                    self.add_scoped_type(*ty);
                }
            }
            ScopedTypeData::Tuple(elements) => {
                for element in elements.iter() {
                    self.add_scoped_type(element.ty);
                }
            }
            ScopedTypeData::Record(fields) => {
                for field in fields.iter() {
                    self.add_scoped_type(field.ty);
                }
            }
            ScopedTypeData::OpenRecord(record) => {
                for field in record.fields.iter() {
                    self.add_scoped_type(field.ty);
                }
                match record.tail {
                    ScopedRecordTail::Bound { .. } => {}
                    ScopedRecordTail::FreeParameter(parameter) => self.add_parameter(parameter),
                    ScopedRecordTail::Anonymous(remainder) => {
                        self.add_scoped_type(remainder.key_type());
                        if let Some(value_type) = remainder.value_type() {
                            self.add_scoped_type(value_type);
                        }
                    }
                }
            }
            ScopedTypeData::RecordRow(row) => {
                for field in row.fields.iter() {
                    self.add_scoped_type(field.ty);
                }
                match row.tail {
                    ScopedRecordRowTail::Closed | ScopedRecordRowTail::Bound { .. } => {}
                    ScopedRecordRowTail::FreeParameter(parameter) => self.add_parameter(parameter),
                    ScopedRecordRowTail::Anonymous(remainder) => {
                        self.add_scoped_type(remainder.key_type());
                        if let Some(value_type) = remainder.value_type() {
                            self.add_scoped_type(value_type);
                        }
                    }
                    ScopedRecordRowTail::Projection(ty) => self.add_type(ty),
                }
            }
            ScopedTypeData::Callable(callable) => {
                for parameter in callable.parameters.iter() {
                    self.add_scoped_type(parameter.ty);
                }
                self.add_scoped_type(callable.return_type);
            }
            ScopedTypeData::Pack(pack) | ScopedTypeData::OpenTuple(pack) => {
                for element in pack.elements.iter() {
                    self.add_scoped_type(element.ty);
                }
                if let telos_semantic::types::type_lambda::ScopedPackRemainder::Typed(ty) = pack.positional_remainder {
                    self.add_scoped_type(ty);
                }
                if let telos_semantic::types::type_lambda::ScopedPackRemainder::Typed(ty) = pack.labeled_remainder {
                    self.add_scoped_type(ty);
                }
            }
            ScopedTypeData::LabeledTypePack(elements) => {
                for element in elements.iter() {
                    self.add_scoped_type(element.element);
                }
            }
            ScopedTypeData::CompleteTypePack { positionals, labeled }
            | ScopedTypeData::TupleFromPacks { positionals, labeled }
            | ScopedTypeData::PackFromPacks { positionals, labeled } => {
                self.add_scoped_type(*positionals);
                self.add_scoped_type(*labeled);
            }
            ScopedTypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                self.add_scoped_type(*positionals);
                self.add_scoped_type(*labeled);
                self.add_scoped_type(*return_type);
            }
            ScopedTypeData::PackProjection { subject, .. } => self.add_scoped_type(*subject),
            ScopedTypeData::TypeMemberProjection(projection) => {
                use telos_semantic::types::type_lambda::{ScopedProjectionSubject, ScopedTypeMemberArgument};
                if let Some(source) = &projection.source_declaration {
                    self.add_declaration(&source.owner);
                }
                self.add_kind(projection.result_kind);
                match projection.subject {
                    ScopedProjectionSubject::Type(subject) | ScopedProjectionSubject::RecordRow(subject) => {
                        self.add_scoped_type(subject);
                    }
                }
                for argument in projection.arguments.iter() {
                    match argument {
                        ScopedTypeMemberArgument::Type(ty) | ScopedTypeMemberArgument::RecordRow(ty) => {
                            self.add_scoped_type(*ty);
                        }
                        ScopedTypeMemberArgument::Const(_) => {}
                    }
                }
            }
            ScopedTypeData::Surface(row) | ScopedTypeData::SurfaceRow(row) | ScopedTypeData::RecursiveSurface(row) => {
                use telos_semantic::types::type_lambda::ScopedSurfaceRowTail;
                for entry in row.entries.iter() {
                    for arm in entry.arms.iter() {
                        self.add_scoped_type(arm.signature);
                    }
                }
                for entry in row.rest_entries.iter() {
                    for arm in entry.arms.iter() {
                        self.add_scoped_type(arm.signature);
                    }
                }
                match row.tail {
                    ScopedSurfaceRowTail::Closed | ScopedSurfaceRowTail::Open | ScopedSurfaceRowTail::Bound { .. } => {}
                    ScopedSurfaceRowTail::FreeParameter(parameter) => self.add_parameter(parameter),
                    ScopedSurfaceRowTail::Projection(ty) => self.add_scoped_type(ty),
                }
            }
            ScopedTypeData::SurfaceSelf(_) => {}
            ScopedTypeData::ExactCase { enum_type, .. } => self.add_scoped_type(*enum_type),
            ScopedTypeData::Lambda(lambda) => self.add_lambda(*lambda),
        }
    }
}

type RuntimeMetadataTypeRoot = (ModuleId, SourceRange, telos_semantic::types::id::TypeId);

fn add_conformance_type_roots(
    module: &ModuleId,
    range: SourceRange,
    evidence: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    roots: &mut Vec<RuntimeMetadataTypeRoot>,
) {
    visit_conformance_bindings(evidence, "", &mut |_, ty, _| roots.push((module.clone(), range, ty)));
}

fn add_realization_selection_type_roots(
    module: &ModuleId,
    range: SourceRange,
    selection: &telos_semantic::checker::analysis::RealizationCapabilitySelection,
    roots: &mut Vec<RuntimeMetadataTypeRoot>,
) {
    let telos_semantic::checker::analysis::RealizationCapabilitySelection::Evidenced(selection) = selection else {
        return;
    };
    add_conformance_type_roots(module, range, &selection.evidence, roots);
}

/// Projects the canonical class reads a module's typed route arms need for
/// their runtime nominal predicates. Each foreign predicate class becomes a
/// compiler-generated binding read so the finalized link can materialize it.
fn route_predicate_read_requirements(snapshot: &telos_semantic::SemanticSnapshot, module: &ModuleId) -> Vec<RuntimeDependencyRequirement> {
    use telos_semantic::routes::{EffectiveRouteArmBinding, RouteSlotPredicate};
    let mut routes = Vec::new();
    for (declaration, surface) in snapshot.surfaces.iter() {
        if &declaration.module != module {
            continue;
        }
        let class_wide_targets = snapshot.class_wide_attribute_targets.get(declaration);
        for side in [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class] {
            routes.extend(
                surface
                    .surface(side)
                    .callable_signatures
                    .values()
                    .filter_map(|signature| signature.route.as_ref())
                    .filter(|route| route.entry.module() == module)
                    .cloned(),
            );
            for effective in snapshot.dispatch.effective_routes_for(declaration, side) {
                let has_local_arm = effective.arms.iter().any(|arm| matches!(arm.binding, EffectiveRouteArmBinding::Local { .. }));
                let has_class_wide_mediation =
                    class_wide_targets.is_some_and(|targets| effective.arms.iter().any(|arm| targets.contains(&arm.arm.source_callable)));
                if has_local_arm || has_class_wide_mediation {
                    routes.push(effective.surface_route());
                }
            }
        }
    }
    routes.extend(
        snapshot
            .module_routes
            .iter()
            .filter(|(entry, _)| entry.module() == module)
            .map(|(_, route)| route.clone()),
    );
    let mut seen = BTreeSet::new();
    let mut requirements = Vec::new();
    for route in &routes {
        for arm in route.arms.iter() {
            // Admission tests every runtime-tested slot (shared fixed slots
            // included), so the link must read the predicate classes of the
            // same `expected_slots` set that lowering emits, not only the
            // discriminating subset.
            for expected_slot in route.expected_slots.iter() {
                let Some(RouteSlotPredicate::NominalAncestry { first, rest }) = arm.predicates.get(usize::from(expected_slot.slot)) else {
                    continue;
                };
                for class in std::iter::once(first).chain(rest.iter()) {
                    if &class.module == module || !seen.insert(class.clone()) {
                        continue;
                    }
                    // Exact primordial Universe classes are emitted as
                    // declaration-qualified class constants. They are native
                    // floor objects, not linked binding reads, so publishing a
                    // runtime-read requirement here would create a P7 slot that
                    // the executable never consumes.
                    if class.module.project.is_universe()
                        && telos_native_meta::UNIVERSE_BINDINGS
                            .iter()
                            .any(|binding| telos_semantic::core_surface::universe_declaration(binding.key) == *class)
                    {
                        continue;
                    }
                    let target = RuntimeRequirementTarget::Binding {
                        module: class.module.clone(),
                        name: class.name.clone(),
                    };
                    let product = target.conservative_product();
                    requirements.push(RuntimeDependencyRequirement {
                        importer: module.clone(),
                        dependency: class.module.clone(),
                        range: SourceRange::default(),
                        reason: RuntimeDependencyReason::RuntimeDeclarationReference,
                        read_target: Some(LinkedReadSpec::Binding(SymbolId {
                            module: class.module.clone(),
                            name: class.name.clone(),
                        })),
                        provenance: RuntimeRequirementProvenance {
                            consumer: module.clone(),
                            producer: RuntimeRequirementProducer::CompilerGeneratedRead,
                            product,
                            target,
                            timing: RuntimeRequirementTiming::DuringModuleInitializer,
                        },
                    });
                }
            }
        }
    }
    requirements
}

fn contextual_receiver_read_requirement(
    importer: &ModuleId,
    target_type: telos_semantic::types::id::TypeId,
    range: SourceRange,
    store: &telos_semantic::types::store::TypeStore,
) -> Option<RuntimeDependencyRequirement> {
    let declaration = store.nominal_origin_declaration(target_type)?;
    (&declaration.module != importer).then(|| {
        let target = RuntimeRequirementTarget::Binding {
            module: declaration.module.clone(),
            name: declaration.name.clone(),
        };
        RuntimeDependencyRequirement {
            importer: importer.clone(),
            dependency: declaration.module.clone(),
            range,
            reason: RuntimeDependencyReason::RuntimeDeclarationReference,
            read_target: Some(LinkedReadSpec::Binding(SymbolId {
                module: declaration.module.clone(),
                name: declaration.name.clone(),
            })),
            provenance: RuntimeRequirementProvenance {
                consumer: importer.clone(),
                producer: RuntimeRequirementProducer::ContextualReceiverRead,
                product: target.conservative_product(),
                target,
                timing: RuntimeRequirementTiming::DuringModuleInitializer,
            },
        }
    })
}

/// Projects the same runtime reification/type roots consumed by metadata
/// export into graph-only owner requirements before executable finalization.
pub(super) fn runtime_metadata_type_requirements(
    snapshot: &telos_semantic::SemanticSnapshot,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    runtime_modules: &BTreeSet<ModuleId>,
    existing_requirements: &[RuntimeDependencyRequirement],
) -> Vec<RuntimeDependencyRequirement> {
    use telos_semantic::checker::analysis::{ContextualRealizationOperation, RealizationCapabilitySelection, RealizationCoefficientSource};
    use telos_semantic::generic_evidence::GenericConformanceEvidence;

    let mut roots = Vec::<RuntimeMetadataTypeRoot>::new();
    let mut contextual_receiver_requirements = Vec::new();
    for module in runtime_modules {
        contextual_receiver_requirements.extend(route_predicate_read_requirements(snapshot, module));
    }
    for module in runtime_modules {
        if let Some(source) = sources.get(module) {
            roots.extend(
                super::semantic_lowering::anonymous_product_type_roots(module, snapshot, &source.program)
                    .into_iter()
                    .chain(super::semantic_lowering::block_literal_type_roots(module, snapshot, &source.program))
                    .map(|(range, ty)| (module.clone(), range, ty)),
            );
        }
        for (callable, analysis) in snapshot.executable_analyses().filter(|(callable, _)| callable.owner.module() == module) {
            let _ = callable;
            for expression in analysis.expressions.values() {
                let range = expression.range;
                if let Some(specialization) = expression.call_specialization.as_ref() {
                    roots.extend(
                        specialization
                            .bindings
                            .iter()
                            .filter_map(|(_, argument)| argument.as_type_id())
                            .map(|ty| (module.clone(), range, ty)),
                    );
                    for conformance in specialization.conformances.iter() {
                        if let Some(evidence) = checked_call_conformance(&conformance.source) {
                            add_conformance_type_roots(module, range, &evidence, &mut roots);
                        }
                    }
                }
                for capability in expression
                    .conditional_capability
                    .iter()
                    .chain(expression.alternate_conditional_capability.iter())
                {
                    roots.extend(capability.applicability.bindings.values().copied().map(|ty| (module.clone(), range, ty)));
                    for conformance in capability.applicability.conformance_provenance.iter().flatten() {
                        if let Some(evidence) = checked_call_conformance(&conformance.source) {
                            add_conformance_type_roots(module, range, &evidence, &mut roots);
                        }
                    }
                }
                if let Some(realization) = expression.contextual_realization.as_ref() {
                    add_realization_selection_type_roots(module, realization.source_range, &realization.realization, &mut roots);
                    if let RealizationCapabilitySelection::Evidenced(selection) = &realization.realization
                        && let Some(requirement) =
                            contextual_receiver_read_requirement(module, selection.exact_target, realization.source_range, snapshot.store())
                    {
                        contextual_receiver_requirements.push(requirement);
                    }
                    if let ContextualRealizationOperation::Basis { basis_type, coefficient, .. } = &realization.operation {
                        // The basis constructor is materialized from its canonical
                        // declaration and runtime type metadata, not a GetLinked
                        // class read. Keep its owner in the graph/type lane.
                        roots.push((module.clone(), realization.source_range, *basis_type));
                        if let RealizationCoefficientSource::One { one, .. } = coefficient {
                            add_realization_selection_type_roots(module, realization.source_range, one, &mut roots);
                            if let RealizationCapabilitySelection::Evidenced(selection) = one
                                && let Some(requirement) =
                                    contextual_receiver_read_requirement(module, selection.exact_target, realization.source_range, snapshot.store())
                            {
                                contextual_receiver_requirements.push(requirement);
                            }
                        }
                    }
                }
                if let Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) = expression.trait_dispatch.as_ref() {
                    add_conformance_type_roots(module, range, &selection.evidence, &mut roots);
                    if let Some(evidence) = snapshot.conformance_evidence_for(selection.exact_target, &selection.exact_trait_ref) {
                        roots.extend(evidence.impl_environment.bindings.values().copied().map(|ty| (module.clone(), range, ty)));
                    }
                }
            }
            for (id, resolution) in analysis.match_resolutions.iter() {
                if let Some(expression) = analysis.expressions.get(id) {
                    let mut targets = BTreeSet::new();
                    for arm in &resolution.arms {
                        super::semantic_lowering::collect_product_pattern_type_roots(&snapshot.store, &arm.pattern, &mut targets);
                    }
                    roots.extend(targets.into_iter().map(|ty| (module.clone(), expression.range, ty)));
                }
            }
            for (site, resolution) in analysis.pattern_site_resolutions.iter() {
                let mut targets = BTreeSet::new();
                super::semantic_lowering::collect_product_pattern_type_roots(&snapshot.store, &resolution.pattern, &mut targets);
                roots.extend(targets.into_iter().map(|ty| (module.clone(), site.range, ty)));
            }
            roots.extend(
                super::semantic_lowering::collect_checked_existential_roots(analysis, snapshot, callable).map(|(range, ty)| (module.clone(), range, ty)),
            );
            for test in analysis.type_tests.values() {
                for target in super::semantic_lowering::collect_type_test_runtime_roots(&snapshot.store, test) {
                    roots.push((module.clone(), test.source_range, target));
                }
            }
            for expression in analysis.expressions.values() {
                let mut carrier_roots = BTreeSet::new();
                super::semantic_lowering::collect_runtime_test_carrier_roots(&snapshot.store, expression, &mut carrier_roots);
                super::semantic_lowering::collect_tuple_at_literal_roots(&snapshot.store, analysis, expression, &mut carrier_roots);
                super::semantic_lowering::collect_actual_scalar_argument_roots(analysis, expression, &mut carrier_roots);
                roots.extend(carrier_roots.into_iter().map(|ty| (module.clone(), expression.range, ty)));
            }
            for literal in analysis.sequence_literals.values() {
                if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, literal.result_type) {
                    roots.push((module.clone(), literal.source_range, literal.result_type));
                }
            }
            for (expression_id, resolution) in analysis.callable_reference_resolutions.iter() {
                let Some(range) = analysis.expressions.get(expression_id).map(|expression| expression.range) else {
                    continue;
                };
                if let telos_semantic::checker::associated::CallableReferenceResolutionKind::BoundFamily { members, .. }
                | telos_semantic::checker::associated::CallableReferenceResolutionKind::UnboundFamily { members, .. } = &resolution.kind
                {
                    for selection in members.iter().filter_map(|member| match member.trait_dispatch.as_ref() {
                        Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) => Some(selection),
                        _ => None,
                    }) {
                        add_conformance_type_roots(module, range, &selection.evidence, &mut roots);
                        if let Some(evidence) = snapshot.conformance_evidence_for(selection.exact_target, &selection.exact_trait_ref) {
                            roots.extend(evidence.impl_environment.bindings.values().copied().map(|ty| (module.clone(), range, ty)));
                        }
                    }
                    for capability in members.iter().filter_map(|member| member.conditional_capability.as_ref()) {
                        roots.extend(capability.applicability.bindings.values().copied().map(|ty| (module.clone(), range, ty)));
                        for conformance in capability.applicability.conformance_provenance.iter().flatten() {
                            if let Some(evidence) = checked_call_conformance(&conformance.source) {
                                add_conformance_type_roots(module, range, &evidence, &mut roots);
                            }
                        }
                    }
                }
            }
            for lane in analysis.for_iteration_lanes.values() {
                for resolution in [&lane.iterator, &lane.next] {
                    if let telos_semantic::checker::ForIterationRequirementResolution::Evidence { evidence, .. } = resolution {
                        if matches!(evidence, GenericConformanceEvidence::Exact(_) | GenericConformanceEvidence::Derived(_)) {
                            add_conformance_type_roots(module, lane.source_range, evidence, &mut roots);
                        }
                    }
                }
            }
        }
    }

    let mut static_domain_constructors = BTreeMap::new();
    for info in snapshot.data_semantics.data_decls.values() {
        if let Some(static_data) = &info.static_data {
            static_domain_constructors.insert(static_data.domain, static_data.constructors.clone());
        }
    }
    for info in snapshot.enum_semantics.enums.values() {
        if let Some(static_data) = &info.static_data {
            static_domain_constructors.insert(static_data.domain, static_data.constructors.clone());
        }
    }
    let associated_domain_constructors = snapshot
        .associated_static_domains
        .values()
        .map(|product| (product.id.clone(), product.constructors.clone()))
        .collect::<BTreeMap<_, _>>();

    let mut seen = BTreeSet::new();
    let mut metadata_type_requirements = Vec::new();
    for (importer, range, ty) in roots {
        let mut owners = RuntimeMetadataTypeOwnerCollector::new(snapshot.store(), &static_domain_constructors, &associated_domain_constructors);
        owners.add_type(ty);
        for dependency in owners.owners {
            if dependency == importer || !seen.insert((importer.clone(), dependency.clone(), range)) {
                continue;
            }
            metadata_type_requirements.push(RuntimeDependencyRequirement {
                importer: importer.clone(),
                dependency: dependency.clone(),
                range,
                reason: RuntimeDependencyReason::RuntimeDeclarationReference,
                read_target: None,
                provenance: RuntimeRequirementProvenance {
                    consumer: importer.clone(),
                    producer: RuntimeRequirementProducer::MetadataTypeOwner,
                    target: RuntimeRequirementTarget::Module(dependency.clone()),
                    product: RuntimeRequirementProduct::CanonicalIdentity,
                    timing: RuntimeRequirementTiming::BeforeSourceExecution,
                },
            });
        }
    }
    let metadata_type_requirements = retain_unowned_metadata_requirements(existing_requirements, metadata_type_requirements);
    // Route predicate reads can restate a generated read of the same class.
    let contextual_receiver_requirements = retain_unowned_metadata_requirements(existing_requirements, contextual_receiver_requirements);
    let mut requirements = contextual_receiver_requirements;
    requirements.extend(metadata_type_requirements);
    requirements
}

fn retain_unowned_metadata_requirements(
    existing_requirements: &[RuntimeDependencyRequirement],
    metadata_requirements: Vec<RuntimeDependencyRequirement>,
) -> Vec<RuntimeDependencyRequirement> {
    let mut existing_obligations = existing_requirements
        .iter()
        .map(RuntimeDependencyRequirement::obligation_key)
        .collect::<Vec<_>>();
    existing_obligations.sort_unstable();
    metadata_requirements
        .into_iter()
        .filter(|requirement| existing_obligations.binary_search(&requirement.obligation_key()).is_err())
        .collect()
}

fn add_runtime_trait_environment_roots(
    roots: &mut Vec<RuntimeTraitEnvironmentRootSpec>,
    seen: &mut BTreeSet<(
        ModuleId,
        CallEnvironmentSite,
        telos_semantic::identity::ConformanceHeadId,
        telos_semantic::traits::TraitRequirementId,
        telos_semantic::types::id::TypeParameterId,
    )>,
    module: &ModuleId,
    site: CallEnvironmentSite,
    source_head: &telos_semantic::identity::ConformanceHeadId,
    requirement: &telos_semantic::traits::TraitRequirementId,
    bindings: impl IntoIterator<Item = (telos_semantic::types::id::TypeParameterId, telos_semantic::types::id::TypeId)>,
) {
    for (parameter, ty) in bindings {
        let identity = (module.clone(), site, source_head.clone(), requirement.clone(), parameter);
        if !seen.insert(identity) {
            continue;
        }
        let key = format!(
            "trait-environment-{}-{}-{}-{}-{}",
            site.stable_label(),
            source_head.source_impl.local.0,
            source_head.index,
            requirement.selector.encode(),
            parameter.index(),
        );
        roots.push((module.clone(), site, source_head.clone(), requirement.clone(), parameter, ty, key));
    }
}

fn add_contextual_realization_trait_roots(
    roots: &mut Vec<RuntimeTraitEnvironmentRootSpec>,
    seen: &mut BTreeSet<(
        ModuleId,
        CallEnvironmentSite,
        telos_semantic::identity::ConformanceHeadId,
        telos_semantic::traits::TraitRequirementId,
        telos_semantic::types::id::TypeParameterId,
    )>,
    module: &ModuleId,
    realization: &telos_semantic::checker::analysis::ContextualRealization,
) {
    use telos_semantic::checker::analysis::{ContextualRealizationOperation, RealizationCapabilitySelection, RealizationCoefficientSource};

    let mut add_selection = |selection: &RealizationCapabilitySelection| {
        let RealizationCapabilitySelection::Evidenced(selection) = selection else {
            return;
        };
        let bindings = match &selection.evidence {
            telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(evidence) => evidence
                .impl_environment
                .bindings
                .iter()
                .map(|(&parameter, &ty)| (parameter, ty))
                .collect::<Vec<_>>(),
            telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(evidence) => {
                evidence.impl_bindings.bindings().iter().map(|(&parameter, &ty)| (parameter, ty)).collect()
            }
            telos_semantic::generic_evidence::GenericConformanceEvidence::Assumed(_)
            | telos_semantic::generic_evidence::GenericConformanceEvidence::CompilerDerived(_) => Vec::new(),
        };
        add_runtime_trait_environment_roots(
            roots,
            seen,
            module,
            CallEnvironmentSite::source_range(realization.source_range),
            &selection.source_head,
            &selection.requirement,
            bindings,
        );
    };

    add_selection(&realization.realization);
    if let ContextualRealizationOperation::Basis {
        coefficient: RealizationCoefficientSource::One { one, .. },
        ..
    } = &realization.operation
    {
        add_selection(one);
    }
}

fn inherent_impl_domain_for_callable<'a>(
    snapshot: &'a telos_semantic::SemanticSnapshot,
    callable: &telos_semantic::identity::CallableId,
    expected_impl: Option<&telos_semantic::identity::ImplId>,
) -> Option<&'a telos_semantic::impls::InherentImplDomain> {
    // Body-bearing callables retain their defining impl. Native declarations
    // intentionally have no EffectiveCallableDefinition; their admitted
    // declaration contract and exact conditional member are the authority.
    let source_impl = match snapshot.callable_definitions.get(callable) {
        Some(definition) => match &definition.origin {
            telos_semantic::impls::CallableDefinitionOrigin::InherentImpl(implementation) => Some(implementation),
            _ => return None,
        },
        None => {
            let signature = snapshot.callable_signatures.get(callable)?;
            if signature.implementation != telos_common::modifier::ImplementationKind::Native {
                return None;
            }
            None
        }
    };
    if let (Some(expected), Some(source)) = (expected_impl, source_impl)
        && expected != source
    {
        return None;
    }
    let mut members = snapshot
        .dispatch
        .conditional_members()
        .values()
        .flat_map(|members| members.members.iter())
        .filter(|member| {
            &member.callable == callable
                && source_impl.is_none_or(|source| &member.impl_id == source)
                && expected_impl.is_none_or(|expected| &member.impl_id == expected)
                && (source_impl.is_some() || member.signature_template.implementation == telos_common::modifier::ImplementationKind::Native)
        });
    let member = members.next()?;
    if members.next().is_some() {
        return None;
    }
    Some(member.domain.as_ref())
}

/// Builds ONLY the method-level generic evidence layout for a trait requirement
/// invoked through an assumed or abstract requirement dispatch site. The witness
/// owner/impl environment is already carried by the requirement slot.
pub(crate) fn callable_method_generic_evidence(
    snapshot: &telos_semantic::SemanticSnapshot,
    callable: &telos_semantic::identity::CallableId,
) -> Result<telos_semantic::generic_evidence::GenericEvidenceEnvironment, ProgramCompileError> {
    // An abstract trait requirement keeps its method generics (and bounds such
    // as `P |= Source`) on the trait surface member, not in the ordinary
    // callable signature table.
    let surface_generics = || {
        snapshot
            .trait_surfaces
            .get(callable.declaration_owner())
            .and_then(|surface| surface.iter().map(|(_, member)| member).find(|member| &member.callable == callable))
            .and_then(|member| member.signature.generics.as_ref())
    };
    let Some(generics) = snapshot
        .callable_signatures
        .get(callable)
        .and_then(|signature| signature.generics.as_ref())
        .or_else(surface_generics)
    else {
        return Ok(telos_semantic::generic_evidence::GenericEvidenceEnvironment::empty());
    };
    telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), &snapshot.trait_surfaces)
        .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("{error:?}")))
}

/// Builds the canonical runtime evidence layout for one callable's lexical context.
///
/// This is shared by callable body lowering, call-site recipe construction, and
/// caller-slot forwarding so the same exact constraints produce the same
/// deterministic slot identities in each product.
pub(crate) fn callable_generic_evidence(
    snapshot: &telos_semantic::SemanticSnapshot,
    callable: &telos_semantic::identity::CallableId,
) -> Result<telos_semantic::generic_evidence::GenericEvidenceEnvironment, ProgramCompileError> {
    let caller_owner_sig = match &callable.owner {
        telos_semantic::identity::CallableOwnerId::Declaration(decl) => {
            if callable.side == telos_semantic::identity::DispatchSide::Instance {
                snapshot
                    .declarations
                    .generic_signature(decl)
                    .or_else(|| snapshot.trait_headers.get(decl).and_then(|h| h.generic_signature.as_ref()))
            } else {
                snapshot.declarations.generic_signature(decl).or_else(|| {
                    snapshot
                        .callable_definitions
                        .get(callable)
                        .and_then(|def| def.inherent_body_context.as_ref())
                        .and_then(|ctx| ctx.generic_signature.as_ref())
                })
            }
        }
        telos_semantic::identity::CallableOwnerId::Variant(var) => snapshot.declarations.generic_signature(&var.owner),
        telos_semantic::identity::CallableOwnerId::Conformance(impl_id) => snapshot
            .conformance_witness_plans
            .values()
            .find(|plan| &plan.impl_id == impl_id)
            .and_then(|plan| plan.generic_signature.as_ref())
            .or_else(|| {
                snapshot
                    .derived_conformance_rules
                    .iter()
                    .find(|r| &r.impl_id == impl_id)
                    .map(|r| &r.generic_signature)
            }),
    };
    let receiver = if callable.side == telos_semantic::identity::DispatchSide::Instance
        && let telos_semantic::identity::CallableOwnerId::Declaration(declaration) = &callable.owner
        && let Some(surface) = snapshot.trait_surfaces.get(declaration)
    {
        Some(
            telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_for_trait_default(surface, snapshot.store.as_ref(), &snapshot.trait_surfaces)
                .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("{error:?}")))?,
        )
    } else {
        None
    };
    let domain = if let Some(impl_domain) = inherent_impl_domain_for_callable(snapshot, callable, None) {
        if let Some(impl_signature) = impl_domain.generic_signature.as_ref() {
            Some((impl_domain.constraints.as_ref(), impl_signature.owner.clone()))
        } else if !impl_domain.constraints.is_empty() {
            return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                "source impl of callable {callable:?} has constraints but no generic signature"
            )));
        } else {
            None
        }
    } else {
        None
    };
    let callable_generics = snapshot
        .callable_signatures
        .get(callable)
        .and_then(|signature| signature.generics.as_ref())
        .or_else(|| {
            let telos_semantic::identity::CallableOwnerId::Variant(variant) = &callable.owner else {
                return None;
            };
            if *callable != telos_semantic::identity::CallableId::variant_constructor(variant.clone()) {
                return None;
            }
            snapshot.enum_semantics.variant_info(variant)?.constructor.as_ref()?.generic_signature.as_ref()
        })
        .or_else(|| {
            // An initializer body is analyzed against its paired class-side
            // factory signature, which owns the initializer-local binders.
            // The initializer's executable signature intentionally omits
            // those binders, so recover the canonical owner through the
            // constructor product when building its lexical evidence layout.
            let factory = snapshot
                .constructor_initializations
                .iter()
                .find(|(_, product)| product.initializer == *callable)
                .map(|(factory, _)| factory)?;
            snapshot.callable_signatures.get(factory)?.generics.as_ref()
        });
    telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_for_callable_parts(
        caller_owner_sig,
        receiver,
        domain,
        callable_generics,
        &snapshot.trait_surfaces,
    )
    .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("{error:?}")))
}

/// Entry selection for a program compilation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EntrySelection {
    /// Compile an already linked module ID.
    ModuleId(ModuleId),
    /// Compile a project world: an `Archon.toml`, a package root holding one,
    /// or a declared development world directory.
    Project(PathBuf),
    /// Compile a package directory containing `.telos` and `main.telos`.
    Package(PathBuf),
    /// Compile a single module file path.
    Module(PathBuf),
    /// Compile standalone inline source text.
    Inline(Arc<str>),
}

/// One VM-independent compiled module.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledModule {
    /// Module identity.
    pub id: ModuleId,
    /// Source kind from the linked interface.
    pub kind: ModuleKind,
    /// Source location is attached by a source-backed compiler facade when
    /// available; the VM-independent linker itself only knows logical identity.
    pub source: Option<SourceLocation>,
    /// Source text retained for compilation.
    pub source_text: Option<Arc<str>>,
    /// Linked source interface.
    pub interface: Arc<telos_modules::LinkedModuleInterface>,
    /// Materialization/initializer artifact.
    pub plan: ModuleMaterializationPlan,
    /// Symbolic reads retained for compiler/runtime lowering.
    pub linked_reads: Vec<telos_modules::LinkedReadSpec>,
    /// Lowering semantics projected from formal analysis.
    pub lowering: Arc<super::semantic_lowering::ModuleLoweringSemantics>,
}

/// Closed compiled program passed to runtime materialization.
#[derive(Clone, Debug)]
pub struct CompiledProgram {
    /// Guard mode used to finalize this program's immutable runtime requirements.
    pub(crate) compile_mode: CompileMode,
    /// Resolved project universe shared by every linked module.
    pub project_universe: Arc<ProjectUniverse>,
    /// Original linked program plan.
    pub linked: Arc<ExecutableLinkedProgram>,
    /// Compiled modules keyed by semantic identity.
    pub modules: BTreeMap<ModuleId, CompiledModule>,
    /// Program entry module.
    pub entry: ModuleId,
    /// Precomputed initialization order.
    pub initialization_order: Vec<ModuleId>,
    /// Immutable semantic metadata bundle, if retained by build profile.
    pub semantic_metadata: Option<Arc<telos_type_meta::SemanticMetadataBundle>>,
    /// Immutable semantic snapshot carrying conformance and trait authority.
    pub semantic_snapshot: Option<Arc<telos_semantic::SemanticSnapshot>>,
    /// Test-only opt-in expectation observation flag.
    pub(crate) observe_expectations: bool,
}

impl CompiledProgram {
    /// Guard mode required when lowering or executing this finalized program.
    pub fn compile_mode(&self) -> CompileMode {
        self.compile_mode
    }
}

/// Semantic diagnostics grouped by module.
#[derive(Clone, Default)]
pub struct ProgramSemanticDiagnostics {
    pub by_module: BTreeMap<ModuleId, Vec<SemanticDiagnostic>>,
    pub snapshot: Option<Arc<telos_semantic::SemanticSnapshot>>,
}

impl std::fmt::Display for ProgramSemanticDiagnostics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for (module, diags) in &self.by_module {
            for diag in diags {
                if !first {
                    writeln!(f)?;
                }
                first = false;
                writeln!(
                    f,
                    "{}: {:?} {}: {} at {:?}",
                    module,
                    diag.severity,
                    diag.code.as_str(),
                    diag.message,
                    diag.primary_range
                )?;
                for label in &diag.labels {
                    writeln!(f, "  --> label: {} at {:?}", label.message, label.span.range)?;
                }
            }
        }
        Ok(())
    }
}

impl std::fmt::Debug for ProgramSemanticDiagnostics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ProgramSemanticDiagnostics(\n{}\n)", self)
    }
}

impl ProgramSemanticDiagnostics {
    pub fn from_snapshot(snapshot: &telos_semantic::SemanticSnapshot) -> Self {
        let by_module = snapshot
            .diagnostics
            .iter()
            .map(|(module, diagnostics)| (module.clone(), diagnostics.to_vec()))
            .collect();
        Self {
            by_module,
            snapshot: Some(Arc::new(snapshot.clone())),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.by_module.values().all(|v| v.is_empty())
    }

    pub fn has_errors(&self) -> bool {
        self.by_module
            .values()
            .any(|v| v.iter().any(|d| d.severity == telos_semantic::DiagnosticSeverity::Error))
    }

    pub fn for_module(&self, module: &ModuleId) -> &[SemanticDiagnostic] {
        self.by_module.get(module).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn iter(&self) -> impl Iterator<Item = (&ModuleId, &[SemanticDiagnostic])> {
        self.by_module.iter().map(|(m, v)| (m, v.as_slice()))
    }
}

/// Program-level compile errors remain structured by phase.
#[derive(Debug, Error, Clone)]
pub enum ProgramCompileError {
    /// Static linking failed.
    #[error(transparent)]
    Link(#[from] LinkError),
    /// Parser error.
    #[error(transparent)]
    Parse(#[from] telos_ast::error::SyntaxError),
    /// Interface error.
    #[error(transparent)]
    Interface(#[from] InterfaceError),
    /// Requested entry is not part of the linked plan.
    #[error("entry module {0} is not present in linked program")]
    MissingEntry(ModuleId),
    /// Project is not executable.
    #[error("project manifest at '{0}' is not executable (no entry declared)")]
    ProjectNotExecutable(String),
    /// Package is not executable.
    #[error("package at '{0}' is not executable (missing main.telos)")]
    PackageNotExecutable(String),
    /// Project resolution failure.
    #[error("project error: {0}")]
    Project(#[from] ProjectError),
    /// Module resolution failure.
    #[error("resolution error: {0}")]
    Resolution(#[from] ModuleResolutionError),
    /// Module interface/load failure.
    #[error("module load error: {0}")]
    ModuleLoad(#[from] telos_modules::ModuleLoadError),
    /// Source I/O failure.
    #[error("source error: {0}")]
    Source(#[from] SourceError),
    /// Standalone module cannot import arbitrary sibling or project modules.
    #[error(
        "standalone module execution cannot resolve import '{import_name}' (standalone modules only support builtin 'universe' roots; sibling modules require a Project or Package)"
    )]
    StandaloneImportRequiresPackageContext { import_name: Box<str> },
    /// Context-free REPL cannot import modules without project context.
    #[error("context-free inline/REPL execution does not support module import '{import_name}' (requires project context)")]
    ReplImportRequiresProjectContext { import_name: Box<str> },
    /// Semantic type checking errors.
    #[error("semantic error:\n{0}")]
    Semantic(ProgramSemanticDiagnostics),
    /// Semantic update failed without publishing a current executable snapshot.
    #[error(transparent)]
    SemanticUpdate(#[from] telos_semantic::SemanticUpdateFailure),
    /// Immutable artifact generations could not be composed into one semantic
    /// authority for this source compilation.
    #[error("external artifact semantic authority error: {0}")]
    ExternalSemanticAuthority(String),
    /// Generic I/O error.
    #[error("io error: {0}")]
    Io(String),
    /// Canonical generic evidence could not be represented for lowering.
    #[error("generic evidence layout error: {0}")]
    GenericEvidenceLayout(String),
    /// Canonical availability proofs could not be established.
    #[error("canonical availability contract error: {0}")]
    AvailabilityContract(String),
}

/// Fully analyzed program snapshot ready for code generation.
#[derive(Clone, Debug)]
pub struct AnalyzedProgram {
    /// Guard mode used during semantic runtime-requirement projection.
    pub(crate) compile_mode: CompileMode,
    pub project_universe: Arc<ProjectUniverse>,
    pub linked: Arc<ExecutableLinkedProgram>,
    pub semantic: Arc<telos_semantic::SemanticSnapshot>,
    pub sources: BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    /// Modules that this program owns at runtime. Semantic support modules may
    /// be present in `linked` and `sources` without being rematerialized into
    /// an already-bootstrapped Universe VM.
    pub runtime_modules: BTreeSet<ModuleId>,
    pub entry: ModuleId,
}

/// Analyzer that coordinates discovery, linking, and whole-workspace semantic analysis.
pub struct ProgramAnalyzer;

pub(crate) struct DiscoveredProgramClosure {
    pub(crate) interfaces: BTreeMap<ModuleId, telos_modules::UnlinkedModuleInterface>,
    pub(crate) sources: BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    pub(crate) resolved: BTreeMap<(ModuleId, String), ModuleId>,
}

/// Controls whether discovery expands every exposed child of the root package
/// (required for package publication) or only ancestors and genuine imports
/// of the selected entry module (required for independent module tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DiscoveryPurpose {
    PublishPackage,
    VerifyIndependentModule { entry: ModuleId },
}

pub(crate) fn discover_reachable_dependencies<P: SourceProvider>(
    resolver: &mut ModuleResolver<'_, P>,
    universe: &ProjectUniverse,
    interfaces: BTreeMap<ModuleId, telos_modules::UnlinkedModuleInterface>,
    sources: BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    resolved: BTreeMap<(ModuleId, String), ModuleId>,
    pending: impl IntoIterator<Item = ModuleId>,
    standalone_entry: Option<&ModuleId>,
) -> Result<DiscoveredProgramClosure, ProgramCompileError> {
    discover_reachable_dependencies_with_purpose(
        resolver,
        universe,
        interfaces,
        sources,
        resolved,
        pending,
        standalone_entry,
        DiscoveryPurpose::PublishPackage,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn discover_reachable_dependencies_with_purpose<P: SourceProvider>(
    resolver: &mut ModuleResolver<'_, P>,
    universe: &ProjectUniverse,
    mut interfaces: BTreeMap<ModuleId, telos_modules::UnlinkedModuleInterface>,
    mut sources: BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    mut resolved: BTreeMap<(ModuleId, String), ModuleId>,
    pending: impl IntoIterator<Item = ModuleId>,
    standalone_entry: Option<&ModuleId>,
    purpose: DiscoveryPurpose,
) -> Result<DiscoveredProgramClosure, ProgramCompileError> {
    let mut visited = interfaces.keys().cloned().collect::<HashSet<_>>();
    let mut pending = pending.into_iter().collect::<Vec<_>>();
    for module in &pending {
        visited.insert(module.clone());
    }
    // The program's own package is discovered whole: every child its
    // packages `expose` belongs to its public surface even when no module of
    // the program imports it, so a published artifact carries all of them.
    let root_project = pending.first().map(|module| module.project);

    while let Some(current_id) = pending.pop() {
        let interface = if let Some(interface) = interfaces.get(&current_id) {
            interface.clone()
        } else {
            let parsed = resolver.load_parsed(&current_id)?;
            let interface = resolver.load_interface(&current_id)?;
            sources.insert(current_id.clone(), parsed);
            interfaces.insert(current_id.clone(), interface.clone());
            interface
        };

        if let Some(project_id) = current_id.project.as_resolved() {
            if universe.get_project(project_id).is_some() {
                let mut curr_parent = current_id.path.parent();
                while let Some(parent) = curr_parent {
                    let pkg_id = ModuleId::resolved(project_id, parent.clone());
                    if visited.insert(pkg_id.clone()) {
                        pending.push(pkg_id);
                    }
                    curr_parent = parent.parent();
                }
            }
        }

        if matches!(purpose, DiscoveryPurpose::PublishPackage)
            && root_project.as_ref() == Some(&current_id.project)
            && !resolver.has_external_authority(&current_id)
        {
            for component in interface.exposed_children.iter() {
                let child = ModuleId {
                    project: current_id.project,
                    path: current_id.path.join(component.clone()),
                };
                if visited.insert(child.clone()) {
                    pending.push(child);
                }
            }
        }

        for import_surface in &interface.imports {
            let import_path = match import_surface {
                telos_modules::ImportSurface::Module(m) => &m.path,
                telos_modules::ImportSurface::Selective(s) => &s.path,
                telos_modules::ImportSurface::ReExport(r) => &r.path,
            };

            if standalone_entry.is_some_and(|entry| entry == &current_id) {
                match &import_path.root {
                    telos_ast::ast::ImportRoot::Absolute(root) if root.name == "universe" => {}
                    _ => {
                        return Err(ProgramCompileError::StandaloneImportRequiresPackageContext {
                            import_name: import_path.to_string().into(),
                        });
                    }
                }
            }

            let target_unit = resolver.resolve_import(&current_id, import_path)?;
            resolved.insert((current_id.clone(), import_path.to_string()), target_unit.id.clone());
            let is_external = resolver.has_external_authority(&target_unit.id);
            if visited.insert(target_unit.id.clone()) && !is_external {
                pending.push(target_unit.id);
            }
        }
    }

    Ok(DiscoveredProgramClosure { interfaces, sources, resolved })
}

/// Runs semantic analysis between symbolic linking and executable finalization.
/// The semantic import identities stay available during analysis; only the
/// finalized projection is returned to compiler consumers.
struct SemanticAnalysisSettings<'session> {
    generation: u64,
    compile_mode: CompileMode,
    session: Option<&'session mut telos_semantic::SemanticWorkspaceSession>,
}

fn link_analyze_finalize(
    linker: &ModuleLinker,
    entry: ModuleId,
    resolved: &BTreeMap<(ModuleId, String), ModuleId>,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    runtime_modules: &BTreeSet<ModuleId>,
    settings: SemanticAnalysisSettings<'_>,
    availability: Option<&telos_modules::AvailabilityContract>,
) -> Result<(Arc<ExecutableLinkedProgram>, Arc<telos_semantic::SemanticSnapshot>), ProgramCompileError> {
    link_analyze_finalize_in_session(linker, entry, resolved, sources, runtime_modules, settings, availability)
}

pub(super) fn link_analyze_finalize_for_package_image(
    linker: &ModuleLinker,
    entry: ModuleId,
    resolved: &BTreeMap<(ModuleId, String), ModuleId>,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    runtime_modules: &BTreeSet<ModuleId>,
    semantic_session: &mut telos_semantic::SemanticWorkspaceSession,
    availability: &telos_modules::AvailabilityContract,
    compile_mode: CompileMode,
) -> Result<(Arc<ExecutableLinkedProgram>, Arc<telos_semantic::SemanticSnapshot>), ProgramCompileError> {
    link_analyze_finalize_in_session(
        linker,
        entry,
        resolved,
        sources,
        runtime_modules,
        SemanticAnalysisSettings {
            generation: 0,
            compile_mode,
            session: Some(semantic_session),
        },
        Some(availability),
    )
}

pub(super) fn link_and_analyze_for_verification(
    linker: &ModuleLinker,
    entry: ModuleId,
    resolved: &BTreeMap<(ModuleId, String), ModuleId>,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    semantic_session: &mut telos_semantic::SemanticWorkspaceSession,
    compile_mode: CompileMode,
) -> Result<(Arc<telos_modules::SemanticLinkedProgram>, Arc<telos_semantic::SemanticSnapshot>), ProgramCompileError> {
    link_and_analyze_in_session(
        linker,
        entry,
        resolved,
        sources,
        SemanticAnalysisSettings {
            generation: 0,
            compile_mode,
            session: Some(semantic_session),
        },
    )
}

/// Default semantic query step budget for package-level compilation, owned by
/// `telos_semantic::types::outcome::DEFAULT_QUERY_MAX_STEPS`.
pub const DEFAULT_PACKAGE_SEMANTIC_BUDGET: u64 = telos_semantic::types::outcome::DEFAULT_QUERY_MAX_STEPS;

static PACKAGE_SEMANTIC_BUDGET_OVERRIDE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Sets an explicit process-wide semantic query step budget override for
/// package compilation (for example, from `archon --semantic-budget <N>`).
pub fn set_package_semantic_budget_override(max_steps: u64) {
    PACKAGE_SEMANTIC_BUDGET_OVERRIDE.store(max_steps, std::sync::atomic::Ordering::Relaxed);
}

/// Resolves the semantic query step budget for package-level compilation.
/// Precedence: explicit CLI override (`set_package_semantic_budget_override`),
/// `TELOS_SEMANTIC_BUDGET` environment variable, then `DEFAULT_PACKAGE_SEMANTIC_BUDGET`.
pub fn package_semantic_query_budget() -> telos_semantic::db::QueryBudget {
    let override_steps = PACKAGE_SEMANTIC_BUDGET_OVERRIDE.load(std::sync::atomic::Ordering::Relaxed);
    let max_steps = if override_steps > 0 {
        override_steps
    } else if let Ok(raw) = std::env::var("TELOS_SEMANTIC_BUDGET") {
        raw.trim().parse::<u64>().ok().filter(|v| *v > 0).unwrap_or(DEFAULT_PACKAGE_SEMANTIC_BUDGET)
    } else {
        DEFAULT_PACKAGE_SEMANTIC_BUDGET
    };
    telos_semantic::db::QueryBudget::compiler_default().with_max_steps(max_steps)
}

fn link_and_analyze_in_session(
    linker: &ModuleLinker,
    entry: ModuleId,
    resolved: &BTreeMap<(ModuleId, String), ModuleId>,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    settings: SemanticAnalysisSettings<'_>,
) -> Result<(Arc<telos_modules::SemanticLinkedProgram>, Arc<telos_semantic::SemanticSnapshot>), ProgramCompileError> {
    let SemanticAnalysisSettings {
        generation,
        compile_mode,
        session: semantic_session,
    } = settings;
    let semantic = Arc::new(crate::perf_span_result!(
        telos_observability::PerfPhase::Link,
        || linker.link_semantic(entry.clone(), resolved),
        |_| telos_observability::PerfOutcome::LinkError,
    )?);
    let attribute_execution_mode = semantic_attribute_execution_mode(compile_mode);
    let precomputed_interfaces = linker
        .interfaces()
        .iter()
        .map(|(id, iface)| (id.clone(), Arc::new(iface.clone())))
        .collect::<BTreeMap<_, _>>();
    let semantic_input = telos_semantic::SemanticWorkspaceInput::new(semantic.to_unfinalized_program(), sources.clone(), generation)
        .with_semantic_linked(semantic.clone())
        .with_interfaces(precomputed_interfaces)
        .with_attribute_execution_mode(attribute_execution_mode);

    let mut owned_semantic_session;
    let semantic_session = match semantic_session {
        Some(semantic_session) => semantic_session,
        None => {
            owned_semantic_session = telos_semantic::SemanticWorkspaceSession::new();
            &mut owned_semantic_session
        }
    };
    let snapshot = crate::perf_span_result!(
        telos_observability::PerfPhase::SemanticUpdate,
        || {
            semantic_session
                .update_with_budget_and_cancel(semantic_input, package_semantic_query_budget(), &telos_semantic::db::CancellationToken::new())
                .map_err(telos_semantic::SemanticUpdateFailure::from)
        },
        |_| telos_observability::PerfOutcome::SemanticError,
    )?
    .snapshot;
    Ok((semantic, snapshot))
}

fn link_analyze_finalize_in_session(
    linker: &ModuleLinker,
    entry: ModuleId,
    resolved: &BTreeMap<(ModuleId, String), ModuleId>,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    runtime_modules: &BTreeSet<ModuleId>,
    settings: SemanticAnalysisSettings<'_>,
    availability: Option<&telos_modules::AvailabilityContract>,
) -> Result<(Arc<ExecutableLinkedProgram>, Arc<telos_semantic::SemanticSnapshot>), ProgramCompileError> {
    let (semantic, snapshot) = link_and_analyze_in_session(linker, entry, resolved, sources, settings)?;

    let executable = crate::perf_span_result!(
        telos_observability::PerfPhase::PackageExecutableFinalize,
        || finalize_analyzed_link_with_availability(linker, semantic.as_ref(), &snapshot, sources, runtime_modules, availability),
        |_| telos_observability::PerfOutcome::OtherFailure,
    )?;
    Ok((executable, snapshot))
}

/// Shares the executable requirement projection between fresh entry analysis
/// and retained fixture analysis. All read slots are fixed before lowering.
pub(super) fn finalize_analyzed_link(
    linker: &ModuleLinker,
    semantic: &telos_modules::SemanticLinkedProgram,
    snapshot: &telos_semantic::SemanticSnapshot,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    runtime_modules: &BTreeSet<ModuleId>,
) -> Result<Arc<ExecutableLinkedProgram>, ProgramCompileError> {
    finalize_analyzed_link_with_availability(linker, semantic, snapshot, sources, runtime_modules, None)
}

fn semantic_node_owner(node: &telos_modules::graph::SemanticNodeId) -> &ModuleId {
    match node {
        telos_modules::graph::SemanticNodeId::Module(module) | telos_modules::graph::SemanticNodeId::Declaration { module, .. } => module,
    }
}

/// Projects the source-backed semantic support closure to the exact local
/// executable closure. Canonical Universe modules remain valid external
/// reference/read targets, but they are already initialized by the VM and must
/// not become local linked modules, semantic ownership rows, or runtime nodes.
fn executable_semantic_projection(
    semantic: &telos_modules::SemanticLinkedProgram,
    runtime_modules: &BTreeSet<ModuleId>,
) -> telos_modules::SemanticLinkedProgram {
    let modules = semantic
        .modules
        .iter()
        .filter(|(module, _)| runtime_modules.contains(*module))
        .map(|(module, linked)| (module.clone(), linked.clone()))
        .collect::<BTreeMap<_, _>>();

    // Reference edges describe authored source references. Preserve external
    // targets while dropping rows owned by source-seeded Universe support.
    let mut references = telos_modules::graph::ReferenceGraph::default();
    for module in runtime_modules {
        if semantic.modules.contains_key(module) {
            references.replace(module.clone(), semantic.references.edges_from(module).to_vec());
        }
    }

    // Semantic ownership belongs to the local executable closure. Imported
    // canonical Universe semantics are supplied by the external image, so
    // source-backed support rows and edges to those external nodes do not
    // participate in the executable program's semantic topology.
    let mut semantics = telos_modules::graph::SemanticGraph::default();
    for node in semantic.semantics.nodes() {
        if !runtime_modules.contains(semantic_node_owner(&node)) {
            continue;
        }
        let edges = semantic
            .semantics
            .edges_from(&node)
            .iter()
            .filter(|edge| runtime_modules.contains(semantic_node_owner(&edge.to)))
            .cloned()
            .collect::<Vec<_>>();
        semantics.replace(node, edges);
    }

    telos_modules::SemanticLinkedProgram {
        universe: semantic.universe.clone(),
        modules,
        references,
        semantics,
        entry: semantic.entry.clone(),
    }
}

pub(super) fn finalize_analyzed_link_with_availability(
    linker: &ModuleLinker,
    semantic: &telos_modules::SemanticLinkedProgram,
    snapshot: &telos_semantic::SemanticSnapshot,
    sources: &BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    runtime_modules: &BTreeSet<ModuleId>,
    availability: Option<&telos_modules::AvailabilityContract>,
) -> Result<Arc<ExecutableLinkedProgram>, ProgramCompileError> {
    // Semantic snapshots also cover source-backed Universe support modules.
    // Those modules are already initialized by the VM and are not part of this
    // program's materialization closure, so only generated requirements owned
    // by modules we compile can contribute this program's runtime DAG/read
    // layout. Requirements from a user module that target a preinitialized
    // Universe declaration remain in the projection.
    let mut generated_requirements = snapshot
        .generated_runtime_requirements
        .iter()
        .filter(|requirement| runtime_modules.contains(&requirement.importer))
        .cloned()
        .collect::<Vec<_>>();
    let metadata_requirements = runtime_metadata_type_requirements(snapshot, sources, runtime_modules, &generated_requirements);
    generated_requirements.extend(metadata_requirements);

    let canonical_availability = if let Some(availability) = availability {
        availability
    } else {
        crate::modules::canonical_universe_program()
            .map_err(|error| ProgramCompileError::AvailabilityContract(error.to_string()))?
            .availability_after_bootstrap()
    };
    let executable_semantic = executable_semantic_projection(semantic, runtime_modules);
    let executable = linker.finalize_executable_with_availability(
        executable_semantic,
        &snapshot.import_phase_products,
        &generated_requirements,
        canonical_availability,
    )?;
    Ok(Arc::new(executable))
}

pub(super) fn semantic_attribute_execution_mode(mode: CompileMode) -> telos_semantic::attribute_analysis::AttributeExecutionMode {
    match mode {
        CompileMode::Debug => telos_semantic::attribute_analysis::AttributeExecutionMode::Debug,
        CompileMode::Release => telos_semantic::attribute_analysis::AttributeExecutionMode::Release,
        CompileMode::Unchecked => telos_semantic::attribute_analysis::AttributeExecutionMode::Unchecked,
    }
}

impl ProgramAnalyzer {
    /// Analyzes an entry selection into an [`AnalyzedProgram`].
    pub fn analyze_entry_selection(entry: EntrySelection) -> Result<AnalyzedProgram, ProgramCompileError> {
        Self::analyze_entry_selection_with_mode(entry, CompileMode::Debug)
    }

    /// Analyzes an entry selection using the runtime guard mode that the VM
    /// will use when the resulting program is compiled and executed.
    pub fn analyze_entry_selection_with_mode(entry: EntrySelection, compile_mode: CompileMode) -> Result<AnalyzedProgram, ProgramCompileError> {
        Self::analyze_entry_selection_inner(entry, compile_mode, None)
    }

    /// Analyzes an entry selection using a caller-configured semantic session.
    ///
    /// This supports embeddings and tests that need to control the canonical
    /// semantic source provider while exercising the same link/analyze/finalize
    /// pipeline used by [`Self::analyze_entry_selection`]. The session is
    /// consumed by this one analysis so its workspace generation remains local
    /// to the resulting program.
    pub fn analyze_entry_selection_with_session(
        entry: EntrySelection,
        mut semantic_session: telos_semantic::SemanticWorkspaceSession,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        Self::analyze_entry_selection_inner(entry, CompileMode::Debug, Some(&mut semantic_session))
    }

    /// Analyzes an entry selection with both a caller-configured semantic
    /// session and an explicit runtime guard mode.
    pub fn analyze_entry_selection_with_session_and_mode(
        entry: EntrySelection,
        mut semantic_session: telos_semantic::SemanticWorkspaceSession,
        compile_mode: CompileMode,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        Self::analyze_entry_selection_inner(entry, compile_mode, Some(&mut semantic_session))
    }

    fn analyze_entry_selection_inner(
        entry: EntrySelection,
        compile_mode: CompileMode,
        mut semantic_session: Option<&mut telos_semantic::SemanticWorkspaceSession>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        match entry {
            EntrySelection::ModuleId(entry_id) => Err(ProgramCompileError::Io(format!(
                "EntrySelection::ModuleId({entry_id}) cannot be analyzed without an existing linked project universe"
            ))),
            EntrySelection::Project(root_dir) => {
                let manifest_path = root_dir;
                let mut universe = ProjectUniverse::new();
                let root_id = universe.load_root(&manifest_path)?;
                let project = universe
                    .get_project(root_id)
                    .ok_or_else(|| ProgramCompileError::Io(format!("project {root_id:?} not found")))?;
                let entry_path = project
                    .entry
                    .clone()
                    .ok_or_else(|| ProgramCompileError::ProjectNotExecutable(manifest_path.display().to_string()))?;
                let entry_id = ModuleId {
                    project: root_id.into(),
                    path: entry_path,
                };
                let provider = FilesystemSourceProvider::new();
                Self::discover_and_analyze(Arc::new(universe), provider, entry_id, compile_mode, semantic_session.as_deref_mut())
            }
            EntrySelection::Package(pkg_dir) => {
                let canonical_pkg = pkg_dir
                    .canonicalize()
                    .map_err(|e| ProgramCompileError::Io(format!("{}: {e}", pkg_dir.display())))?;
                let pkg_file = canonical_pkg.join(PACKAGE_ROOT_FILE);
                if !pkg_file.is_file() {
                    return Err(ProgramCompileError::Project(ProjectError::MissingRootPackage(canonical_pkg)));
                }
                let main_file = canonical_pkg.join(MAIN_SOURCE_FILE);
                if !main_file.is_file() {
                    return Err(ProgramCompileError::PackageNotExecutable(canonical_pkg.display().to_string()));
                }
                let mut universe = ProjectUniverse::new();
                let root_id = universe.load_standalone_package(&canonical_pkg, Some("main"))?;
                let entry_id = ModuleId {
                    project: root_id.into(),
                    path: ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("main").map_err(|e| ProgramCompileError::Io(e.to_string()))?,
                    ]),
                };
                let provider = FilesystemSourceProvider::new();
                Self::discover_and_analyze(Arc::new(universe), provider, entry_id, compile_mode, semantic_session.as_deref_mut())
            }
            EntrySelection::Module(file_path) => {
                let canonical = file_path
                    .canonicalize()
                    .map_err(|e| ProgramCompileError::Io(format!("{}: {}", file_path.display(), e)))?;
                let mut universe = ProjectUniverse::new();
                let ownership = classify_entry_ownership(&canonical, &mut universe)?;
                match ownership {
                    EntryOwnership::ProjectOwned { project: root_id } => {
                        let project = universe.get_project(root_id).unwrap();
                        let rel_path = canonical.strip_prefix(&project.source_root).map_err(|_| {
                            ProgramCompileError::Io(format!("file {} not under source root {}", file_path.display(), project.source_root.display()))
                        })?;
                        let module_path = relative_path_to_module_path(rel_path)?;
                        let entry_id = ModuleId {
                            project: root_id.into(),
                            path: module_path,
                        };
                        let provider = FilesystemSourceProvider::new();
                        Self::discover_and_analyze(Arc::new(universe), provider, entry_id, compile_mode, semantic_session.as_deref_mut())
                    }
                    EntryOwnership::StandalonePackageOwned { package_root } => {
                        let root_id = universe.load_standalone_package(&package_root, None)?;
                        let project = universe.get_project(root_id).unwrap();
                        let rel_path = canonical.strip_prefix(&project.source_root).map_err(|_| {
                            ProgramCompileError::Io(format!("file {} not under package root {}", file_path.display(), project.source_root.display()))
                        })?;
                        let module_path = relative_path_to_module_path(rel_path)?;
                        let entry_id = ModuleId {
                            project: root_id.into(),
                            path: module_path,
                        };
                        let provider = FilesystemSourceProvider::new();
                        Self::discover_and_analyze(Arc::new(universe), provider, entry_id, compile_mode, semantic_session.as_deref_mut())
                    }
                    EntryOwnership::StandaloneModule { file } => Self::analyze_standalone_module(file, compile_mode, semantic_session.as_deref_mut()),
                    EntryOwnership::Inline { .. } => Self::analyze_standalone_module(file_path, compile_mode, semantic_session.as_deref_mut()),
                }
            }
            EntrySelection::Inline(source_text) => {
                let parsed = telos_ast::parse(&source_text, 0);
                if let Some(error) = parsed.errors.first() {
                    return Err(ProgramCompileError::Parse(error.clone()));
                }
                if !parsed.program.preamble.dependencies.is_empty() {
                    let dep = &parsed.program.preamble.dependencies[0];
                    let import_name = match dep {
                        telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(m)) => m.path.to_string(),
                        telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(s)) => s.path.to_string(),
                        telos_ast::ast::DependencyDecl::ReExport(r) => r.path.to_string(),
                        telos_ast::ast::DependencyDecl::Expose(e) => e.child.name.clone(),
                    };
                    return Err(ProgramCompileError::ReplImportRequiresProjectContext {
                        import_name: import_name.into(),
                    });
                }
                let mut ids = telos_modules::SyntheticProjectIdAllocator;
                let entry_id = ModuleId::synthetic(ids.allocate(), ModulePath::root());
                let universe = Arc::new(ProjectUniverse::new());
                let (interface, _) = build_entry_interface(&entry_id, &parsed.program, SourceId("inline".into()), &source_text)?;
                let mut interfaces = BTreeMap::new();
                interfaces.insert(entry_id.clone(), interface);

                let parsed_unit = Arc::new(telos_modules::source::ParsedModuleUnit::new(
                    entry_id.clone(),
                    ModuleKind::Module,
                    None,
                    source_text,
                    Arc::new(parsed.program),
                ));
                let mut sources = BTreeMap::new();
                sources.insert(entry_id.clone(), parsed_unit);

                // Inline evaluation has an implicit Universe runtime. Its semantic
                // workspace must therefore include the same source-authored
                // conformance declarations, rather than treating native member
                // surfaces as a substitute for canonical trait evidence.
                let provider = UniverseSourceProvider::new();
                let filesystem = FilesystemSourceProvider::new();
                let mut resolver = ModuleResolver::new(&universe, &filesystem);
                for node in provider.nodes().iter().filter(|node| is_universe_conformance_source(node.path)) {
                    let path = ModulePath::from_components(
                        node.path
                            .iter()
                            .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                            .collect::<Vec<_>>(),
                    );
                    let module = ModuleId::universe(path);
                    interfaces.insert(module.clone(), provider.load_interface(&module)?);
                    sources.insert(module.clone(), provider.load_parsed(&module)?);
                }
                // The seed set names conformance roots, not their full import
                // closure. Resolve and discover dependencies through the same
                // graph walk used by standalone source compilation.
                let pending = std::iter::once(entry_id.clone())
                    .chain(interfaces.keys().filter(|module| module.project.is_universe()).cloned())
                    .collect::<Vec<_>>();
                let discovered = discover_reachable_dependencies(&mut resolver, &universe, interfaces, sources, BTreeMap::new(), pending, Some(&entry_id))?;
                let linker = ModuleLinker::new(universe.clone(), discovered.interfaces);
                let runtime_modules = BTreeSet::from([entry_id.clone()]);
                let (linked, semantic) = link_analyze_finalize(
                    &linker,
                    entry_id.clone(),
                    &discovered.resolved,
                    &discovered.sources,
                    &runtime_modules,
                    SemanticAnalysisSettings {
                        generation: 0,
                        compile_mode,
                        session: semantic_session,
                    },
                    None,
                )?;

                Ok(AnalyzedProgram {
                    compile_mode,
                    project_universe: universe,
                    linked,
                    semantic,
                    sources: discovered.sources,
                    runtime_modules,
                    entry: entry_id,
                })
            }
        }
    }

    fn analyze_standalone_module(
        file_path: PathBuf,
        compile_mode: CompileMode,
        semantic_session: Option<&mut telos_semantic::SemanticWorkspaceSession>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        let canonical = file_path
            .canonicalize()
            .map_err(|e| ProgramCompileError::Io(format!("{}: {e}", file_path.display())))?;
        if !canonical.is_file() {
            return Err(ProgramCompileError::Io(format!("{} is not a module file", canonical.display())));
        }
        let source_text: Arc<str> =
            Arc::from(std::fs::read_to_string(&canonical).map_err(|e| ProgramCompileError::Io(format!("{}: {e}", canonical.display())))?);
        let parsed = telos_ast::parse(&source_text, 0);
        if let Some(error) = parsed.errors.first() {
            return Err(ProgramCompileError::Parse(error.clone()));
        }
        let mut ids = telos_modules::SyntheticProjectIdAllocator;
        let entry_id = ModuleId::synthetic(ids.allocate(), ModulePath::root());
        let universe = Arc::new(ProjectUniverse::new());
        let (interface, header_compile_mode) = build_entry_interface(&entry_id, &parsed.program, SourceId(canonical.to_string_lossy().into()), &source_text)?;
        let effective_compile_mode = if compile_mode == CompileMode::Debug {
            header_compile_mode.unwrap_or(compile_mode)
        } else {
            compile_mode
        };
        let mut interfaces = BTreeMap::from([(entry_id.clone(), interface)]);

        let mut sources = BTreeMap::new();
        let parsed_unit = Arc::new(telos_modules::source::ParsedModuleUnit::new(
            entry_id.clone(),
            ModuleKind::Module,
            Some(SourceLocation {
                source_id: SourceId(canonical.to_string_lossy().into()),
                display_path: canonical.clone(),
            }),
            source_text,
            Arc::new(parsed.program.clone()),
        ));
        sources.insert(entry_id.clone(), parsed_unit);

        // Standalone execution has the same implicit Universe runtime as inline
        // evaluation. Include source-authored collection, scalar, structural,
        // iteration, and text conformance modules so semantic products such as
        // canonical `for` lowering come from their declared contracts.
        let universe_provider = UniverseSourceProvider::new();
        let mut seeded_universe_modules = Vec::new();
        for node in universe_provider.nodes().iter().filter(|node| is_universe_conformance_source(node.path)) {
            let path = ModulePath::from_components(
                node.path
                    .iter()
                    .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                    .collect::<Vec<_>>(),
            );
            let module = ModuleId::universe(path);
            interfaces.insert(module.clone(), universe_provider.load_interface(&module)?);
            sources.insert(module.clone(), universe_provider.load_parsed(&module)?);
            seeded_universe_modules.push(module);
        }

        for dependency in &parsed.program.preamble.dependencies {
            let path = match dependency {
                telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(decl)) => &decl.path,
                telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(decl)) => &decl.path,
                telos_ast::ast::DependencyDecl::ReExport(decl) => &decl.path,
                telos_ast::ast::DependencyDecl::Expose(decl) => {
                    return Err(ProgramCompileError::StandaloneImportRequiresPackageContext {
                        import_name: decl.child.name.clone().into(),
                    });
                }
            };

            if !matches!(&path.root, telos_ast::ast::ImportRoot::Absolute(root) if root.name == "universe") {
                return Err(ProgramCompileError::StandaloneImportRequiresPackageContext {
                    import_name: path.to_string().into(),
                });
            }
        }

        let provider = FilesystemSourceProvider::new();
        let mut resolver = ModuleResolver::new(&universe, &provider);
        let mut pending = vec![entry_id.clone()];
        pending.extend(seeded_universe_modules);
        let discovered = discover_reachable_dependencies(&mut resolver, &universe, interfaces, sources, BTreeMap::new(), pending, Some(&entry_id))?;

        let runtime_modules = BTreeSet::from([entry_id.clone()]);
        let linker = ModuleLinker::new(universe.clone(), discovered.interfaces);
        let (linked, semantic) = link_analyze_finalize(
            &linker,
            entry_id.clone(),
            &discovered.resolved,
            &discovered.sources,
            &runtime_modules,
            SemanticAnalysisSettings {
                generation: 0,
                compile_mode: effective_compile_mode,
                session: semantic_session,
            },
            None,
        )?;

        Ok(AnalyzedProgram {
            compile_mode: effective_compile_mode,
            project_universe: universe,
            linked,
            semantic,
            sources: discovered.sources,
            runtime_modules,
            entry: entry_id,
        })
    }

    fn discover_and_analyze(
        universe: Arc<ProjectUniverse>,
        source_provider: FilesystemSourceProvider,
        entry: ModuleId,
        compile_mode: CompileMode,
        semantic_session: Option<&mut telos_semantic::SemanticWorkspaceSession>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        let mut resolver = ModuleResolver::new(&universe, &source_provider);
        let mut interfaces = BTreeMap::new();
        let mut sources = BTreeMap::new();
        let resolved = BTreeMap::new();
        let mut pending = vec![entry.clone()];
        if let Some(project_id) = entry.project.as_resolved() {
            let root_id = ModuleId::resolved(project_id, ModulePath::root());
            pending.push(root_id);
        }

        // Package compilation has the same implicit Universe runtime as inline
        // and standalone execution. Include source-authored collection, scalar,
        // structural, iteration, and text conformance modules even when the
        // entry module does not import the canonical conformance owner.
        let universe_provider = UniverseSourceProvider::new();
        let mut seeded_universe_modules = Vec::new();
        for node in universe_provider.nodes().iter().filter(|node| is_universe_conformance_source(node.path)) {
            let path = ModulePath::from_components(
                node.path
                    .iter()
                    .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                    .collect::<Vec<_>>(),
            );
            let module = ModuleId::universe(path);
            interfaces.insert(module.clone(), universe_provider.load_interface(&module)?);
            sources.insert(module.clone(), universe_provider.load_parsed(&module)?);
            seeded_universe_modules.push(module);
        }

        // Process seeded Universe modules after the entry and project root so
        // their imports join the same transitive interface closure.
        pending.extend(seeded_universe_modules);
        let discovered = discover_reachable_dependencies(&mut resolver, &universe, interfaces, sources, resolved, pending, None)?;

        let runtime_modules = discovered
            .interfaces
            .keys()
            .filter(|id| !id.project.is_universe())
            .cloned()
            .collect::<BTreeSet<_>>();
        let linker = ModuleLinker::new(universe.clone(), discovered.interfaces);
        let (linked, semantic) = link_analyze_finalize(
            &linker,
            entry.clone(),
            &discovered.resolved,
            &discovered.sources,
            &runtime_modules,
            SemanticAnalysisSettings {
                generation: 0,
                compile_mode,
                session: semantic_session,
            },
            None,
        )?;

        Ok(AnalyzedProgram {
            compile_mode,
            project_universe: universe,
            // Universe support modules are already canonical, bootstrapped
            // runtime state. Keep them in the linked/semantic closure, but do
            // not rematerialize their project-specific artifacts over that
            // state when an ordinary package is run in a full VM.
            runtime_modules,
            linked,
            semantic,
            sources: discovered.sources,
            entry,
        })
    }

    /// Analyzes an entry using an already loaded canonical compiler image.
    /// This path never asks the source-backed canonical Universe provider for
    /// interfaces or semantic products.
    pub fn analyze_entry_selection_with_image(
        entry: EntrySelection,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        Self::analyze_entry_selection_with_image_and_availability(entry, image, Arc::new(telos_modules::AvailabilityContract::default()))
    }

    pub(crate) fn analyze_entry_selection_with_image_and_availability(
        entry: EntrySelection,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
        availability: Arc<telos_modules::AvailabilityContract>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        match entry {
            EntrySelection::ModuleId(entry_id) => Err(ProgramCompileError::Io(format!(
                "EntrySelection::ModuleId({entry_id}) cannot be analyzed without an existing linked project universe"
            ))),
            EntrySelection::Project(root_dir) => {
                let manifest_path = root_dir;
                let mut universe = ProjectUniverse::new();
                let root_id = universe.load_root(&manifest_path)?;
                let project = universe
                    .get_project(root_id)
                    .ok_or_else(|| ProgramCompileError::Io(format!("project {root_id:?} not found")))?;
                let entry_path = project
                    .entry
                    .clone()
                    .ok_or_else(|| ProgramCompileError::ProjectNotExecutable(manifest_path.display().to_string()))?;
                let entry_id = ModuleId {
                    project: root_id.into(),
                    path: entry_path,
                };
                Self::discover_and_analyze_with_image(Arc::new(universe), entry_id, image, availability)
            }
            EntrySelection::Package(pkg_dir) => {
                let canonical_pkg = pkg_dir
                    .canonicalize()
                    .map_err(|error| ProgramCompileError::Io(format!("{}: {error}", pkg_dir.display())))?;
                if !canonical_pkg.join(PACKAGE_ROOT_FILE).is_file() {
                    return Err(ProgramCompileError::Project(ProjectError::MissingRootPackage(canonical_pkg)));
                }
                if !canonical_pkg.join(MAIN_SOURCE_FILE).is_file() {
                    return Err(ProgramCompileError::PackageNotExecutable(canonical_pkg.display().to_string()));
                }
                let mut universe = ProjectUniverse::new();
                let root_id = universe.load_standalone_package(&canonical_pkg, Some("main"))?;
                let entry_id = ModuleId {
                    project: root_id.into(),
                    path: ModulePath::from_components(vec![
                        ModuleComponent::from_identifier("main").map_err(|error| ProgramCompileError::Io(error.to_string()))?,
                    ]),
                };
                Self::discover_and_analyze_with_image(Arc::new(universe), entry_id, image, availability)
            }
            EntrySelection::Module(file_path) => {
                let canonical = file_path
                    .canonicalize()
                    .map_err(|error| ProgramCompileError::Io(format!("{}: {error}", file_path.display())))?;
                let mut universe = ProjectUniverse::new();
                match classify_entry_ownership(&canonical, &mut universe)? {
                    EntryOwnership::ProjectOwned { project: root_id } => {
                        let project = universe.get_project(root_id).expect("classified project remains registered");
                        let rel_path = canonical.strip_prefix(&project.source_root).map_err(|_| {
                            ProgramCompileError::Io(format!("file {} not under source root {}", file_path.display(), project.source_root.display()))
                        })?;
                        let entry_id = ModuleId {
                            project: root_id.into(),
                            path: relative_path_to_module_path(rel_path)?,
                        };
                        Self::discover_and_analyze_with_image(Arc::new(universe), entry_id, image, availability)
                    }
                    EntryOwnership::StandalonePackageOwned { package_root } => {
                        let root_id = universe.load_standalone_package(&package_root, None)?;
                        let project = universe.get_project(root_id).expect("loaded package remains registered");
                        let rel_path = canonical.strip_prefix(&project.source_root).map_err(|_| {
                            ProgramCompileError::Io(format!("file {} not under package root {}", file_path.display(), project.source_root.display()))
                        })?;
                        let entry_id = ModuleId {
                            project: root_id.into(),
                            path: relative_path_to_module_path(rel_path)?,
                        };
                        Self::discover_and_analyze_with_image(Arc::new(universe), entry_id, image, availability)
                    }
                    EntryOwnership::StandaloneModule { file } => Self::analyze_standalone_module_with_image(file, image, availability),
                    EntryOwnership::Inline { .. } => Self::analyze_standalone_module_with_image(file_path, image, availability),
                }
            }
            EntrySelection::Inline(source_text) => Self::analyze_inline_with_image(source_text, image, availability),
        }
    }

    fn discover_and_analyze_with_image(
        universe: Arc<ProjectUniverse>,
        entry: ModuleId,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
        availability: Arc<telos_modules::AvailabilityContract>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        let mut pending = vec![entry.clone()];
        if let Some(project_id) = entry.project.as_resolved() {
            pending.push(ModuleId::resolved(project_id, ModulePath::root()));
        }
        Self::discover_image_closure(
            universe,
            entry,
            image,
            availability,
            BTreeMap::new(),
            BTreeMap::new(),
            BTreeMap::new(),
            pending,
            None,
        )
    }

    fn analyze_standalone_module_with_image(
        file_path: PathBuf,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
        availability: Arc<telos_modules::AvailabilityContract>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        let canonical = file_path
            .canonicalize()
            .map_err(|error| ProgramCompileError::Io(format!("{}: {error}", file_path.display())))?;
        if !canonical.is_file() {
            return Err(ProgramCompileError::Io(format!("{} is not a module file", canonical.display())));
        }
        let source_text: Arc<str> =
            Arc::from(std::fs::read_to_string(&canonical).map_err(|error| ProgramCompileError::Io(format!("{}: {error}", canonical.display())))?);
        let parsed = telos_ast::parse(&source_text, 0);
        if let Some(error) = parsed.errors.first() {
            return Err(ProgramCompileError::Parse(error.clone()));
        }
        validate_standalone_image_imports(&parsed.program)?;

        let mut ids = telos_modules::SyntheticProjectIdAllocator;
        let entry = ModuleId::synthetic(ids.allocate(), ModulePath::root());
        let universe = Arc::new(ProjectUniverse::new());
        let (interface, _) = build_entry_interface(&entry, &parsed.program, SourceId(canonical.to_string_lossy().into()), &source_text)?;
        let parsed_unit = Arc::new(telos_modules::source::ParsedModuleUnit::new(
            entry.clone(),
            ModuleKind::Module,
            Some(SourceLocation {
                source_id: SourceId(canonical.to_string_lossy().into()),
                display_path: canonical,
            }),
            source_text,
            Arc::new(parsed.program),
        ));
        Self::discover_image_closure(
            universe,
            entry.clone(),
            image,
            availability,
            BTreeMap::from([(entry.clone(), interface)]),
            BTreeMap::from([(entry.clone(), parsed_unit)]),
            BTreeMap::new(),
            [entry.clone()],
            Some(entry),
        )
    }

    fn analyze_inline_with_image(
        source_text: Arc<str>,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
        availability: Arc<telos_modules::AvailabilityContract>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        let parsed = telos_ast::parse(&source_text, 0);
        if let Some(error) = parsed.errors.first() {
            return Err(ProgramCompileError::Parse(error.clone()));
        }
        if let Some(dependency) = parsed.program.preamble.dependencies.first() {
            let import_name = match dependency {
                telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(module)) => module.path.to_string(),
                telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(selective)) => selective.path.to_string(),
                telos_ast::ast::DependencyDecl::ReExport(reexport) => reexport.path.to_string(),
                telos_ast::ast::DependencyDecl::Expose(expose) => expose.child.name.clone(),
            };
            return Err(ProgramCompileError::ReplImportRequiresProjectContext {
                import_name: import_name.into(),
            });
        }
        let mut ids = telos_modules::SyntheticProjectIdAllocator;
        let entry = ModuleId::synthetic(ids.allocate(), ModulePath::root());
        let universe = Arc::new(ProjectUniverse::new());
        let (interface, _) = build_entry_interface(&entry, &parsed.program, SourceId("inline".into()), &source_text)?;
        let parsed_unit = Arc::new(telos_modules::source::ParsedModuleUnit::new(
            entry.clone(),
            ModuleKind::Module,
            None,
            source_text,
            Arc::new(parsed.program),
        ));
        Self::discover_image_closure(
            universe,
            entry.clone(),
            image,
            availability,
            BTreeMap::from([(entry.clone(), interface)]),
            BTreeMap::from([(entry.clone(), parsed_unit)]),
            BTreeMap::new(),
            [entry],
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn discover_image_closure(
        universe: Arc<ProjectUniverse>,
        entry: ModuleId,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
        availability: Arc<telos_modules::AvailabilityContract>,
        interfaces: BTreeMap<ModuleId, telos_modules::UnlinkedModuleInterface>,
        sources: BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
        resolved: BTreeMap<(ModuleId, String), ModuleId>,
        pending: impl IntoIterator<Item = ModuleId>,
        standalone_entry: Option<ModuleId>,
    ) -> Result<AnalyzedProgram, ProgramCompileError> {
        let provider = FilesystemSourceProvider::new();
        let mut resolver = ModuleResolver::with_external_modules(&universe, &provider, image.modules().clone());
        let discovered = discover_reachable_dependencies(&mut resolver, &universe, interfaces, sources, resolved, pending, standalone_entry.as_ref())?;
        let runtime_modules = discovered
            .interfaces
            .keys()
            .filter(|module| !module.project.is_universe())
            .cloned()
            .collect::<BTreeSet<_>>();
        let linker = ModuleLinker::new(universe.clone(), discovered.interfaces.clone()).with_external_modules(image.modules().clone());
        let mut semantic_session = telos_semantic::SemanticWorkspaceSession::from_image(telos_semantic::identity::WorkspaceId(1), image)
            .with_query_budget(package_semantic_query_budget());
        if standalone_entry.is_some() {
            semantic_session.module_session_mut().set_admit_testing_headers(true);
        }
        let (linked, semantic) = link_analyze_finalize(
            &linker,
            entry.clone(),
            &discovered.resolved,
            &discovered.sources,
            &runtime_modules,
            SemanticAnalysisSettings {
                generation: 0,
                compile_mode: CompileMode::Debug,
                session: Some(&mut semantic_session),
            },
            Some(&availability),
        )?;
        Ok(AnalyzedProgram {
            compile_mode: CompileMode::Debug,
            project_universe: universe,
            linked,
            semantic,
            sources: discovered.sources,
            runtime_modules,
            entry,
        })
    }
}

/// Compiler facade over an analyzed semantic program.
pub struct ProgramCompiler;

/// Cache of projected `ModuleLoweringSemantics` keyed by `ModuleId` and input fingerprint.
#[derive(Clone, Debug, Default)]
pub struct ModuleLoweringCache {
    entries: BTreeMap<ModuleId, ([u8; 32], Arc<super::semantic_lowering::ModuleLoweringSemantics>)>,
}

impl ModuleLoweringCache {
    /// Creates an empty module lowering cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears all cached module lowering entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

struct Blake3FmtWriter(blake3::Hasher);

impl std::fmt::Write for Blake3FmtWriter {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.update(s.as_bytes());
        Ok(())
    }
}

/// Runtime metadata retention, independent of semantic publication products.
#[derive(Clone, Debug)]
pub struct ProgramCompilationOptions {
    /// Requested retention profile for the emitted metadata bundle.
    pub metadata_profile: telos_type_meta::header::MetadataProfile,
    /// Whether certified source-wrapper intrinsics (`opt.runtime.source-wrapper-intrinsics`) may be emitted
    /// when authenticated Universe wrapper authority is available.
    pub enable_certified_wrapper_intrinsics: bool,
    /// Opt-in test-only expectation instrumentation (`Bytecode::ObserveSite`).
    /// Must remain `false` for ordinary compilation and `.telosc` artifacts.
    pub observe_expectations: bool,
    pub(crate) certified_wrappers: BTreeMap<CallableId, super::semantic_lowering::CertifiedWrapperLoweringEntry>,
}

impl Default for ProgramCompilationOptions {
    fn default() -> Self {
        Self {
            metadata_profile: telos_type_meta::header::MetadataProfile::RuntimePublic,
            enable_certified_wrapper_intrinsics: true,
            observe_expectations: false,
            certified_wrappers: BTreeMap::new(),
        }
    }
}

impl ProgramCompilationOptions {
    pub(crate) fn with_universe_wrapper_authority(&self, authority: crate::artifact::validate::AuthenticatedWrapperAuthority<'_>) -> Self {
        let mut updated = self.clone();
        if !updated.enable_certified_wrapper_intrinsics {
            return updated;
        }
        for (certificate, shape) in authority.certificates() {
            let Ok(wrapper) = crate::artifact::semantic_materialize::materialize_runtime_intrinsic_callable(&certificate.callable) else {
                continue;
            };
            let Ok(delegated_callable) = crate::artifact::semantic_materialize::materialize_runtime_intrinsic_callable(&certificate.delegated_callable) else {
                continue;
            };
            updated.certified_wrappers.insert(
                wrapper,
                super::semantic_lowering::CertifiedWrapperLoweringEntry {
                    certificate,
                    delegated_callable,
                    shape,
                },
            );
        }
        updated
    }
}

impl ProgramCompiler {
    /// Compiles an analyzed program into a fully linked `CompiledProgram`.
    pub fn compile_analyzed(analyzed: &AnalyzedProgram) -> Result<CompiledProgram, ProgramCompileError> {
        Self::compile_analyzed_with_options(analyzed, &ProgramCompilationOptions::default())
    }

    /// Compiles an analyzed program while reusing cached `ModuleLoweringSemantics`
    /// for modules whose lowering inputs are unchanged.
    pub fn compile_analyzed_with_cache(analyzed: &AnalyzedProgram, cache: &mut ModuleLoweringCache) -> Result<CompiledProgram, ProgramCompileError> {
        let mut options = ProgramCompilationOptions::default();
        if let Some(universe) = super::universe_artifact_store::configured_universe_artifact()
            && let Some(exec) = universe.executable()
        {
            options = options.with_universe_wrapper_authority(exec.wrapper_authority());
        }
        Self::compile_analyzed_with_cache_and_options(analyzed, cache, &options)
    }

    /// Compiles with an explicit lowering cache and compilation options.
    pub fn compile_analyzed_with_cache_and_options(
        analyzed: &AnalyzedProgram,
        cache: &mut ModuleLoweringCache,
        options: &ProgramCompilationOptions,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        if analyzed.semantic.has_errors() {
            return Err(ProgramCompileError::Semantic(ProgramSemanticDiagnostics::from_snapshot(&analyzed.semantic)));
        }
        Self::project_analyzed_with_projection_and_cache(analyzed, options, None, Some(cache))
    }

    /// Compiles with an explicit metadata profile while retaining the analysis's
    /// independently selected semantic products.
    pub fn compile_analyzed_with_options(analyzed: &AnalyzedProgram, options: &ProgramCompilationOptions) -> Result<CompiledProgram, ProgramCompileError> {
        if analyzed.semantic.has_errors() {
            return Err(ProgramCompileError::Semantic(ProgramSemanticDiagnostics::from_snapshot(&analyzed.semantic)));
        }
        if options.enable_certified_wrapper_intrinsics
            && options.certified_wrappers.is_empty()
            && let Some(universe) = super::universe_artifact_store::configured_universe_artifact()
            && let Some(exec) = universe.executable()
        {
            let populated = options.with_universe_wrapper_authority(exec.wrapper_authority());
            return Self::project_analyzed(analyzed, &populated);
        }
        Self::project_analyzed(analyzed, options)
    }

    /// Compiles the canonical source-complete Universe projection.
    ///
    /// Canonical bootstrap intentionally projects its reviewed source surface
    /// even when semantic diagnostics change. Ordinary user/project compilation
    /// continues to reject semantic errors through [`Self::compile_analyzed`].
    pub(crate) fn compile_analyzed_for_canonical_bootstrap(analyzed: &AnalyzedProgram) -> Result<CompiledProgram, ProgramCompileError> {
        let options = ProgramCompilationOptions {
            enable_certified_wrapper_intrinsics: false,
            ..ProgramCompilationOptions::default()
        };
        Self::project_analyzed(analyzed, &options)
    }

    fn project_analyzed(analyzed: &AnalyzedProgram, options: &ProgramCompilationOptions) -> Result<CompiledProgram, ProgramCompileError> {
        Self::project_analyzed_with_projection_and_cache(analyzed, options, None, None)
    }

    pub(super) fn project_analyzed_for_package_image(
        analyzed: &AnalyzedProgram,
        options: &ProgramCompilationOptions,
        scope: &telos_semantic::artifact::projection::ArtifactProjectionScope,
        identity_context: telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
        source_fingerprint: telos_type_meta::fingerprint::Fingerprint128,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        // Lowering builds its own metadata exporters from the bare project
        // universe (for example the interception handler `Site`/`Arm` roles of
        // proxy creation sites). Bind the publishing identity ambiently so those
        // exports agree with the explicit package context; otherwise they name
        // the package by its source-artifact identity, and runtime role keys no
        // longer match the published generic binders.
        let _publishing = identity_context.publishing_override().map(|(project, identity)| {
            telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope::enter(
                analyzed.project_universe.as_ref(),
                Some((project, identity.clone())),
            )
        });
        Self::project_analyzed_with_projection_and_cache(analyzed, options, Some((scope, identity_context, source_fingerprint)), None)
    }

    fn project_analyzed_with_projection_and_cache(
        analyzed: &AnalyzedProgram,
        options: &ProgramCompilationOptions,
        package_projection: Option<(
            &telos_semantic::artifact::projection::ArtifactProjectionScope,
            telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
            telos_type_meta::fingerprint::Fingerprint128,
        )>,
        mut lowering_cache: Option<&mut ModuleLoweringCache>,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        let mut runtime_root_specs = Vec::<(ModuleId, SourceRange, telos_semantic::types::id::TypeId, String)>::new();
        let mut runtime_data_root_specs = Vec::<(ModuleId, telos_semantic::types::id::TypeId, String)>::new();
        let mut runtime_route_root_specs = Vec::<(ModuleId, telos_semantic::types::id::TypeId, String)>::new();
        let mut unordered_runtime_route_roots = Vec::<(ModuleId, &'static str, BTreeSet<TypeId>)>::new();
        let mut runtime_call_root_specs = Vec::<RuntimeCallRootSpec>::new();
        let mut runtime_trait_root_specs = Vec::<RuntimeTraitEnvironmentRootSpec>::new();
        let mut runtime_trait_root_seen = BTreeSet::new();
        let mut forward_type_store = (*analyzed.semantic.store).clone();
        let forward_proofs = attribute_forward_proofs(analyzed, &mut forward_type_store)?;
        let mut forward_types = BTreeSet::new();
        for (publication, candidates) in &forward_proofs {
            let module = &publication.module;
            for proof in candidates.values().flatten() {
                forward_types.extend(proof.bindings.iter().map(|(_, ty)| (module.clone(), *ty)));
                for (_, evidence) in &proof.slots {
                    visit_conformance_bindings(evidence, "", &mut |_, ty, _| {
                        forward_types.insert((module.clone(), ty));
                    });
                }
            }
        }
        let forward_roots = forward_types
            .into_iter()
            .enumerate()
            .map(|(index, key)| (key, format!("attribute-forward-type-{index}")))
            .collect::<BTreeMap<_, _>>();
        let mut analyses_by_module = BTreeMap::<ModuleId, Vec<(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)>>::new();
        for (callable, analysis) in analyzed.semantic.executable_analyses() {
            analyses_by_module
                .entry(callable.owner.module().clone())
                .or_default()
                .push((callable, analysis));
        }
        for id in analyzed.linked.modules.keys() {
            if !analyzed.runtime_modules.contains(id) {
                continue;
            }
            let module_analyses = analyses_by_module.get(id).map(Vec::as_slice).unwrap_or(&[]);
            if let Some(source) = analyzed.sources.get(id) {
                for (range, ty) in super::semantic_lowering::anonymous_product_type_roots_for_analyses(id, &analyzed.semantic, &source.program, module_analyses)
                {
                    runtime_root_specs.push((id.clone(), range, ty, format!("anonymous-product-{}-{}", range.start, range.end)));
                }
            }
            // Family restriction authority is compiler-certified at the call
            // site. Runtime Q is retained only as type/reification evidence:
            // export both the specialized result identity and Q itself so a
            // generic restriction site can instantiate its certified symbolic
            // scope without reacquiring receiver behavior.
            for &(_, analysis) in module_analyses {
                for expression in analysis.expressions.values() {
                    if let Some(specialization) = expression.call_specialization.as_ref()
                        && telos_semantic::core_surface::family_restriction_protocol_parameter(&specialization.callable).is_some()
                        && let Some(ty) = expression.knowledge.ty()
                    {
                        runtime_root_specs.push((
                            id.clone(),
                            expression.range,
                            ty,
                            format!("family-restriction-result-{}-{}", expression.range.start, expression.range.end),
                        ));
                        if let Some(requested) = super::semantic_lowering::family_restriction_requested_type(specialization, &analyzed.semantic.store) {
                            runtime_data_root_specs.push((
                                id.clone(),
                                requested,
                                format!("family-restriction-scope-{}-{}", expression.range.start, expression.range.end),
                            ));
                        }
                    }
                }
            }
            for (ordinal, ty) in super::semantic_lowering::data_construction_type_roots(id, &analyzed.semantic)
                .map_err(|error| ProgramCompileError::Io(format!("data-construction root projection error in {id}: {error}")))?
                .into_iter()
                .enumerate()
            {
                runtime_data_root_specs.push((id.clone(), ty, super::semantic_lowering::data_construction_runtime_root_key(ordinal)));
            }
            // Static constants carry their own census and key namespace: it is the only
            // Data census a source-free load can recompute and rebind.
            for (ordinal, ty) in super::semantic_lowering::static_data_construction_type_roots(id, &analyzed.semantic)
                .map_err(|error| ProgramCompileError::Io(format!("static data-construction root projection error in {id}: {error}")))?
                .into_iter()
                .enumerate()
            {
                runtime_data_root_specs.push((id.clone(), ty, super::semantic_lowering::static_data_construction_runtime_root_key(ordinal)));
            }
            for (ordinal, ty) in super::semantic_lowering::attribute_data_construction_type_roots(id, &analyzed.semantic)
                .map_err(|error| ProgramCompileError::Io(format!("attribute Data type-root projection error in {id}: {error}")))?
                .into_iter()
                .enumerate()
            {
                runtime_data_root_specs.push((id.clone(), ty, format!("attribute-data-construction-{ordinal}")));
            }
            for (ordinal, ty) in super::semantic_lowering::declaration_reflection_type_roots(id, &analyzed.semantic)
                .into_iter()
                .enumerate()
            {
                runtime_data_root_specs.push((id.clone(), ty, format!("declaration-reflection-{ordinal}")));
            }
            for (ordinal, ty) in super::semantic_lowering::route_expected_type_roots(id, &analyzed.semantic)
                .into_iter()
                .enumerate()
            {
                runtime_route_root_specs.push((id.clone(), ty, super::semantic_lowering::route_expected_runtime_root_key(ordinal)));
            }
            // Keep the source-only effective census separate from the
            // declaration census reconstructed by executable artifact loads.
            for (ordinal, ty) in super::semantic_lowering::effective_route_expected_type_roots(id, &analyzed.semantic)
                .into_iter()
                .enumerate()
            {
                runtime_route_root_specs.push((id.clone(), ty, format!("effective-route-expected-{ordinal}")));
            }
            let mut type_test_targets = BTreeSet::new();
            let mut caller_surfaces = BTreeSet::new();
            for &(callable, analysis) in module_analyses {
                for resolution in analysis.match_resolutions.values() {
                    for arm in &resolution.arms {
                        super::semantic_lowering::collect_product_pattern_type_roots(&analyzed.semantic.store, &arm.pattern, &mut type_test_targets);
                    }
                }
                for resolution in analysis.pattern_site_resolutions.values() {
                    super::semantic_lowering::collect_product_pattern_type_roots(&analyzed.semantic.store, &resolution.pattern, &mut type_test_targets);
                }
                type_test_targets.extend(super::semantic_lowering::collect_checked_existential_roots(analysis, &analyzed.semantic, callable).map(|(_, ty)| ty));
                for test in analysis.type_tests.values() {
                    type_test_targets.extend(super::semantic_lowering::collect_type_test_runtime_roots(&analyzed.semantic.store, test));
                }
                for literal in analysis.sequence_literals.values() {
                    if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&analyzed.semantic.store, literal.result_type) {
                        type_test_targets.insert(literal.result_type);
                    }
                }
                // A transforming proxy's closed result map `FR` is creation
                // evidence: the generated proxy grounds the canonical
                // mapped-result law with it, so its runtime form must exist
                // on the send.
                for expression in analysis.expressions.values() {
                    if let Some(surface) = expression.caller_surface
                        && telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&analyzed.semantic.store, surface)
                    {
                        caller_surfaces.insert(surface);
                    }
                    if let Some(transform) = expression
                        .call_specialization
                        .as_ref()
                        .and_then(|specialization| super::semantic_lowering::proxy_transform_argument(&analyzed.semantic.store, specialization))
                    {
                        type_test_targets.insert(transform);
                    }
                    super::semantic_lowering::collect_runtime_test_carrier_roots(&analyzed.semantic.store, expression, &mut type_test_targets);
                    super::semantic_lowering::collect_tuple_at_literal_roots(&analyzed.semantic.store, analysis, expression, &mut type_test_targets);
                    super::semantic_lowering::collect_actual_scalar_argument_roots(analysis, expression, &mut type_test_targets);
                }
            }
            if let Some(source) = analyzed.sources.get(id) {
                for (_, ty) in super::semantic_lowering::block_literal_type_roots_for_analyses(&analyzed.semantic, &source.program, module_analyses) {
                    type_test_targets.insert(ty);
                }
            }
            unordered_runtime_route_roots.push((id.clone(), "caller-surface", caller_surfaces));
            unordered_runtime_route_roots.push((id.clone(), "type-test-target", type_test_targets));
            for &(callable, analysis) in module_analyses {
                for expression in analysis.expressions.values() {
                    if let Some(realization) = expression.contextual_realization.as_ref() {
                        add_contextual_realization_trait_roots(&mut runtime_trait_root_specs, &mut runtime_trait_root_seen, id, realization);
                    }
                    let specialization = expression.call_specialization.as_ref();
                    let capability = expression.conditional_capability.as_ref();
                    let alternate_capability = expression.alternate_conditional_capability.as_ref();
                    let call_site = CallEnvironmentSite::for_expression(expression);
                    // An evidenced trait dispatch needs its impl environment even when the
                    // send carries no generic call specialization (a concrete receiver).
                    let evidenced_trait_dispatch = matches!(
                        expression.trait_dispatch.as_ref(),
                        Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(_))
                    );
                    if specialization.is_none() && capability.is_none() && alternate_capability.is_none() && !evidenced_trait_dispatch {
                        continue;
                    }
                    if let Some(specialization) = specialization {
                        let callee = call_environment_target(analysis, expression.range, specialization);
                        let mut type_bindings = Vec::new();
                        for &(parameter, argument) in specialization.bindings.iter() {
                            // Some proxy-creation parameters are creation-site-only
                            // evidence (attenuation P; transforming S/FA). Ordinary
                            // Proxy's selected S is deliberately retained as a
                            // runtime generic because rawSynthesize reifies it.
                            if super::semantic_lowering::is_static_only_proxy_surface(&analyzed.semantic.store, &specialization.callable, parameter, &argument)
                            {
                                continue;
                            }
                            if let Some(ty) = runtime_type_root_for_static_argument(&mut forward_type_store, parameter, argument, &specialization.callable)? {
                                type_bindings.push((parameter, ty));
                            }
                        }
                        for (parameter, ty) in close_covering_body_bindings(&analyzed.semantic, callee, type_bindings)? {
                            runtime_call_root_specs.push((
                                id.clone(),
                                call_site,
                                callee.clone(),
                                parameter,
                                ty,
                                format!("call-environment-{}-{}-{}", call_site.stable_label(), callee.selector, parameter.index()),
                            ));
                        }
                        for (index, conformance) in specialization.conformances.iter().enumerate() {
                            if let Some(evidence) = checked_call_conformance(&conformance.source) {
                                add_call_conformance_roots(&mut runtime_call_root_specs, id, call_site, callee, &evidence, &format!("generic-{index}"));
                            }
                        }
                    }
                    // A bilateral site's alternate orientation is its own
                    // conditional call edge with its own environment roots.
                    for (capability_index, capability) in capability.into_iter().chain(alternate_capability).enumerate() {
                        for (parameter, ty) in close_covering_body_bindings(
                            &analyzed.semantic,
                            &capability.selection.callable,
                            capability.applicability.bindings.iter().map(|(&parameter, &ty)| (parameter, ty)),
                        )? {
                            runtime_call_root_specs.push((
                                id.clone(),
                                call_site,
                                capability.selection.callable.clone(),
                                parameter,
                                ty,
                                format!(
                                    "call-environment-conditional-{}-{}-{}",
                                    call_site.stable_label(),
                                    capability.selection.callable.selector,
                                    parameter.index()
                                ),
                            ));
                        }
                        for (index, conformance) in capability.applicability.conformance_provenance.iter().flatten().enumerate() {
                            if let Some(evidence) = checked_call_conformance(&conformance.source) {
                                add_call_conformance_roots(
                                    &mut runtime_call_root_specs,
                                    id,
                                    call_site,
                                    &capability.selection.callable,
                                    &evidence,
                                    &format!("conditional-{capability_index}-{index}"),
                                );
                            }
                        }
                    }
                    if let Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) = expression.trait_dispatch.as_ref() {
                        if let Some(selected) = telos_semantic::trait_dispatch::selected_callable(&selection.selection) {
                            let callee = specialization.map_or(&selected, |specialization| &specialization.callable);
                            add_call_conformance_roots(&mut runtime_call_root_specs, id, call_site, callee, &selection.evidence, "selected");
                        }
                        if let Some(evidence) = analyzed.semantic.conformance_evidence_for(selection.exact_target, &selection.exact_trait_ref) {
                            add_runtime_trait_environment_roots(
                                &mut runtime_trait_root_specs,
                                &mut runtime_trait_root_seen,
                                id,
                                call_site,
                                &selection.source_head,
                                &selection.requirement,
                                evidence.impl_environment.bindings.iter().map(|(&parameter, &ty)| (parameter, ty)),
                            );
                        }
                    }
                    let _ = callable;
                }
                for (expr_id, resolution) in analysis.callable_reference_resolutions.iter() {
                    let Some(expression) = analysis.expressions.get(expr_id) else {
                        continue;
                    };
                    let call_site = CallEnvironmentSite::for_expression(expression);
                    let (telos_semantic::checker::associated::CallableReferenceResolutionKind::BoundFamily { members, .. }
                    | telos_semantic::checker::associated::CallableReferenceResolutionKind::UnboundFamily { members, .. }) = &resolution.kind
                    else {
                        continue;
                    };
                    for selection in members.iter().filter_map(|member| match member.trait_dispatch.as_ref() {
                        Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) => Some(selection),
                        _ => None,
                    }) {
                        if let Some(evidence) = analyzed.semantic.conformance_evidence_for(selection.exact_target, &selection.exact_trait_ref) {
                            add_runtime_trait_environment_roots(
                                &mut runtime_trait_root_specs,
                                &mut runtime_trait_root_seen,
                                id,
                                call_site,
                                &selection.source_head,
                                &selection.requirement,
                                evidence.impl_environment.bindings.iter().map(|(&parameter, &ty)| (parameter, ty)),
                            );
                        }
                    }
                    for (member_index, capability) in members.iter().filter_map(|member| member.conditional_capability.as_ref()).enumerate() {
                        for (parameter, ty) in close_covering_body_bindings(
                            &analyzed.semantic,
                            &capability.selection.callable,
                            capability.applicability.bindings.iter().map(|(&parameter, &ty)| (parameter, ty)),
                        )? {
                            runtime_call_root_specs.push((
                                id.clone(),
                                call_site,
                                capability.selection.callable.clone(),
                                parameter,
                                ty,
                                format!(
                                    "call-environment-conditional-{}-{}-{}",
                                    call_site.stable_label(),
                                    capability.selection.callable.selector,
                                    parameter.index()
                                ),
                            ));
                        }
                        for (index, conformance) in capability.applicability.conformance_provenance.iter().flatten().enumerate() {
                            if let Some(evidence) = checked_call_conformance(&conformance.source) {
                                add_call_conformance_roots(
                                    &mut runtime_call_root_specs,
                                    id,
                                    call_site,
                                    &capability.selection.callable,
                                    &evidence,
                                    &format!("reference-{member_index}-{index}"),
                                );
                            }
                        }
                    }
                }
                for lane in analysis.for_iteration_lanes.values() {
                    for requirement_resolution in [&lane.iterator, &lane.next] {
                        let telos_semantic::checker::ForIterationRequirementResolution::Evidence { evidence, requirement, .. } = requirement_resolution else {
                            continue;
                        };
                        match evidence {
                            telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(exact) => {
                                add_runtime_trait_environment_roots(
                                    &mut runtime_trait_root_specs,
                                    &mut runtime_trait_root_seen,
                                    id,
                                    CallEnvironmentSite::source_range(lane.source_range),
                                    &exact.source_head,
                                    requirement,
                                    exact.impl_environment.bindings.iter().map(|(&parameter, &ty)| (parameter, ty)),
                                );
                            }
                            telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived) => match &derived.origin {
                                telos_semantic::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                                    add_runtime_trait_environment_roots(
                                        &mut runtime_trait_root_specs,
                                        &mut runtime_trait_root_seen,
                                        id,
                                        CallEnvironmentSite::source_range(lane.source_range),
                                        &exact_source.source_head,
                                        requirement,
                                        exact_source.impl_environment.bindings.iter().map(|(&parameter, &ty)| (parameter, ty)),
                                    );
                                }
                                telos_semantic::generic_evidence::DerivedConformanceOrigin::GuardedRule { rule, .. } => {
                                    add_runtime_trait_environment_roots(
                                        &mut runtime_trait_root_specs,
                                        &mut runtime_trait_root_seen,
                                        id,
                                        CallEnvironmentSite::source_range(lane.source_range),
                                        &rule.head_id,
                                        requirement,
                                        derived.impl_bindings.bindings().iter().map(|(&parameter, &ty)| (parameter, ty)),
                                    );
                                }
                            },
                            telos_semantic::generic_evidence::GenericConformanceEvidence::Assumed(_)
                            | telos_semantic::generic_evidence::GenericConformanceEvidence::CompilerDerived(_) => {}
                        }
                    }
                }
            }
        }
        // Source initializers are emitted as a generated factory that invokes
        // a paired instance initializer. The initializer body is checked with
        // the factory's generic binders, so this synthetic edge must forward
        // both those type bindings and the factory's conformance slots.
        let mut constructor_initializer_forwardings = Vec::new();
        for (module, source) in &analyzed.sources {
            if !analyzed.runtime_modules.contains(module) {
                continue;
            }
            for statement in &source.program.statements {
                let telos_ast::ast::Statement::Class(class) = statement else {
                    continue;
                };
                let owner = telos_modules::DeclarationId::new(module.clone(), class.name.clone().into());
                for member in &class.members {
                    let telos_ast::ast::ClassMember::Initializer(initializer) = member else {
                        continue;
                    };
                    let factory_name = match &initializer.factory {
                        telos_ast::ast::InitializerFactorySyntax::Primary { .. } => "call",
                        telos_ast::ast::InitializerFactorySyntax::Named { name, .. } => name,
                    };
                    let slots = initializer
                        .params
                        .iter()
                        .filter(|parameter| parameter.rest_mode == telos_ast::ast::RestMode::None)
                        .map(|parameter| {
                            parameter
                                .label
                                .as_ref()
                                .filter(|label| label.as_str() != "_")
                                .map_or(telos_common::selector::SelectorSlot::Positional, |label| {
                                    telos_common::selector::SelectorSlot::Label(label.clone())
                                })
                        })
                        .collect::<Vec<_>>();
                    let selector = telos_common::selector::Selector::method(factory_name, slots)
                        .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("invalid initializer factory selector: {error}")))?;
                    let factory = telos_semantic::identity::CallableId::new(owner.clone(), selector, telos_semantic::identity::DispatchSide::Class);
                    let Some(product) = analyzed.semantic.constructor_initializations.get(&factory) else {
                        continue;
                    };
                    let Some(factory_signature) = analyzed.semantic.callable_signatures.get(&factory) else {
                        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                            "constructor factory {factory:?} has no canonical signature"
                        )));
                    };
                    let initializer_callable = product.initializer.clone();
                    let call_site = CallEnvironmentSite::source_range(initializer.range);
                    let mut forwarded_parameters = BTreeSet::new();
                    if let Some(owner_signature) = analyzed.semantic.declarations.generic_signature(&owner) {
                        forwarded_parameters.extend(owner_signature.parameters.iter().copied());
                    }
                    if let Some(generics) = factory_signature.generics.as_ref() {
                        forwarded_parameters.extend(generics.parameters.iter().copied());
                    }
                    for parameter in forwarded_parameters {
                        let ty = analyzed.semantic.store().find_parameter_form(parameter).ok_or_else(|| {
                            ProgramCompileError::GenericEvidenceLayout(format!(
                                "constructor initializer {initializer_callable:?} has no runtime type form for {parameter:?}"
                            ))
                        })?;
                        runtime_call_root_specs.push((
                            module.clone(),
                            call_site,
                            initializer_callable.clone(),
                            parameter,
                            ty,
                            format!(
                                "call-environment-constructor-forward-{}-{}-{}",
                                call_site.stable_label(),
                                initializer_callable.selector,
                                parameter.index()
                            ),
                        ));
                    }
                    constructor_initializer_forwardings.push((module.clone(), call_site, factory, initializer_callable));
                }
            }
        }
        let identity_context = package_projection.map_or_else(
            || telos_semantic::metadata::stable_identity::StableIdentityContext::new(&analyzed.project_universe),
            |(_, context, _)| context,
        );
        // These two root censuses are sets, not source-position sequences.
        // Order their ordinals by portable type meaning before the real
        // metadata exporter allocates any pool entries. Keep the scratch
        // fingerprint exporter separate so its traversal cannot affect pool ids.
        {
            let mut order = telos_semantic::metadata::MetadataExporter::new(
                &forward_type_store,
                Some(analyzed.semantic.declarations()),
                Some(analyzed.semantic.callable_signatures().as_ref()),
                None,
                options.metadata_profile,
            )
            .with_identity_context(identity_context)
            .with_algebraic_semantics(&analyzed.semantic.data_semantics, &analyzed.semantic.enum_semantics)
            .with_associated_static_domains(analyzed.semantic.associated_static_domains.as_ref())
            .with_aliases(analyzed.semantic.type_aliases.as_ref())
            .with_class_instantiation(&analyzed.semantic.class_instantiation)
            .with_static_definitions(analyzed.semantic.static_definitions());
            for (module, family, roots) in unordered_runtime_route_roots {
                let mut keyed = roots
                    .into_iter()
                    .map(|ty| {
                        let fingerprint = order
                            .type_fingerprint(ty)
                            .map_err(|error| ProgramCompileError::Io(format!("metadata root ordering error in {module}: {error}")))?;
                        Ok((fingerprint, ty))
                    })
                    .collect::<Result<Vec<_>, ProgramCompileError>>()?;
                keyed.sort_unstable_by_key(|(fingerprint, _)| *fingerprint);
                for (ordinal, (_, ty)) in keyed.into_iter().enumerate() {
                    runtime_route_root_specs.push((module.clone(), ty, format!("{family}-{ordinal}")));
                }
            }
        }
        let mut conditional_call_keys = BTreeSet::<(ModuleId, CallEnvironmentSite, telos_semantic::identity::CallableId)>::new();
        // Keys of bilateral alternate orientations. Their recipes are keyed by
        // callable only, so they never replace the selected site recipe.
        let mut alternate_call_keys = BTreeSet::<(ModuleId, CallEnvironmentSite, telos_semantic::identity::CallableId)>::new();
        // Header proofs can introduce impl bindings absent from the direct
        // call proofs. Plan once in the metadata arena before freezing roots.
        let mut planned_calls = Vec::new();
        for (callable, analysis) in analyzed.semantic.executable_analyses() {
            if !analyzed.runtime_modules.contains(callable.owner.module()) {
                continue;
            }
            let caller_callable = callable;
            let caller_evidence = callable_generic_evidence(&analyzed.semantic, caller_callable)?;

            let mut calls = Vec::new();
            let mut conditional_applications = Vec::new();
            for expression in analysis.expressions.values() {
                let call_site = CallEnvironmentSite::for_expression(expression);
                let mut capabilities = Vec::new();
                if let Some(capability) = expression.conditional_capability.as_ref() {
                    capabilities.push(capability);
                }
                for (reference_id, resolution) in analysis.callable_reference_resolutions.iter() {
                    if analysis
                        .expressions
                        .get(reference_id)
                        .is_none_or(|reference| reference.range != expression.range)
                    {
                        continue;
                    }
                    if let telos_semantic::checker::associated::CallableReferenceResolutionKind::BoundFamily { members, .. }
                    | telos_semantic::checker::associated::CallableReferenceResolutionKind::UnboundFamily { members, .. } = &resolution.kind
                    {
                        for capability in members.iter().filter_map(|member| member.conditional_capability.as_ref()) {
                            if !capabilities
                                .iter()
                                .any(|existing: &&telos_semantic::dispatch::ConditionalSelectedCallCapability| existing.selection == capability.selection)
                            {
                                capabilities.push(capability);
                            }
                        }
                    }
                }
                let specialization = expression.call_specialization.as_ref();
                if capabilities.is_empty() {
                    if specialization.is_some() {
                        conditional_applications.push((expression, specialization, None));
                    }
                } else {
                    for capability in capabilities {
                        conditional_call_keys.insert((callable.owner.module().clone(), call_site, capability.selection.callable.clone()));
                        conditional_applications.push((expression, specialization, Some(capability)));
                    }
                }
                // The alternate bilateral orientation never shares the
                // selected orientation's call specialization.
                if let Some(capability) = expression.alternate_conditional_capability.as_ref() {
                    conditional_call_keys.insert((callable.owner.module().clone(), call_site, capability.selection.callable.clone()));
                    alternate_call_keys.insert((callable.owner.module().clone(), call_site, capability.selection.callable.clone()));
                    conditional_applications.push((expression, None, Some(capability)));
                }
            }
            for (expression, specialization, capability) in conditional_applications {
                let call_site = CallEnvironmentSite::for_expression(expression);
                let callee = specialization
                    .map(|specialization| call_environment_target(analysis, expression.range, specialization))
                    .or_else(|| capability.map(|capability| &capability.selection.callable))
                    .expect("a specialization or conditional capability was checked above");
                let is_trait_requirement_call = capability.is_none()
                    && (matches!(
                        expression.trait_dispatch.as_ref(),
                        Some(
                            telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                                | telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                                | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. }
                        )
                    ) || (analysis.family_applications.contains_key(&expression.id)
                        && callee
                            .try_declaration_owner()
                            .is_some_and(|owner| analyzed.semantic.trait_surfaces.get(owner).is_some())));
                let callee_evidence = if is_trait_requirement_call {
                    callable_method_generic_evidence(&analyzed.semantic, callee)?
                } else {
                    callable_generic_evidence(&analyzed.semantic, callee)?
                };
                if let Some(capability) = capability {
                    let provenance = capability.applicability.conformance_provenance.as_deref().ok_or_else(|| {
                        ProgramCompileError::GenericEvidenceLayout(format!(
                            "selected conditional impl {:?} has no published proof provenance",
                            capability.selection.impl_id
                        ))
                    })?;
                    let impl_domain = inherent_impl_domain_for_callable(&analyzed.semantic, callee, Some(&capability.selection.impl_id)).ok_or_else(|| {
                        ProgramCompileError::GenericEvidenceLayout(format!(
                            "selected conditional impl {:?} does not match the source impl of callable {:?}",
                            capability.selection.impl_id, callee
                        ))
                    })?;
                    let signature_obligations = impl_domain
                        .constraints
                        .iter()
                        .filter(|constraint| matches!(constraint, telos_semantic::types::parameter::GenericConstraint::Conforms { .. }))
                        .count();
                    if signature_obligations != provenance.len() {
                        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                            "selected conditional impl {:?} publishes {} proof sources for {} conformance slots",
                            capability.selection.impl_id,
                            provenance.len(),
                            signature_obligations
                        )));
                    }
                }
                let (callee_instantiation, header_plan) = checked_call_header_plan(
                    &analyzed.semantic,
                    &mut forward_type_store,
                    caller_callable,
                    &caller_evidence,
                    callee,
                    &callee_evidence,
                    expression,
                    specialization,
                    capability,
                    package_semantic_query_budget(),
                )?;
                for (ordinal, entry) in header_plan.entries().iter().enumerate() {
                    use telos_semantic::generic_evidence::HeaderWitnessEntrySource;
                    let exact;
                    let prerequisite = match &entry.source {
                        HeaderWitnessEntrySource::Forwarded { .. } | HeaderWitnessEntrySource::Packed { .. } => continue,
                        HeaderWitnessEntrySource::Exact(witness) => {
                            exact = GenericConformanceEvidence::Exact(witness.prerequisite.clone());
                            &exact
                        }
                        HeaderWitnessEntrySource::Evidenced(witness) => &witness.prerequisite,
                    };
                    add_call_conformance_roots(
                        &mut runtime_call_root_specs,
                        callable.owner.module(),
                        call_site,
                        callee,
                        prerequisite,
                        &format!("header-{ordinal}"),
                    );
                }
                calls.push((
                    expression,
                    specialization,
                    capability,
                    callee,
                    callee_evidence,
                    callee_instantiation,
                    header_plan,
                ));
            }
            planned_calls.push((caller_callable, caller_evidence, calls));
        }

        // Canonicalize producers before any metadata pool allocation. Positional
        // root references and their runtime recipes must share this exact order.
        use telos_semantic::metadata::stable_identity::{
            to_stable_callable_with_context, to_stable_declaration_with_context, to_stable_dispatch_side, to_stable_impl_with_context,
            to_stable_module_with_context,
        };
        let stable_module = |module: &ModuleId| to_stable_module_with_context(module, &identity_context);
        let stable_parameter = |parameter| {
            use telos_semantic::types::parameter::TypeParameterOwner;
            use telos_type_meta::{StableTypeParameterOwnerRef, StableTypeParameterRef};
            let data = analyzed.semantic.store().type_parameter(parameter);
            let owner = match &data.owner {
                TypeParameterOwner::Declaration(owner) => {
                    StableTypeParameterOwnerRef::Declaration(to_stable_declaration_with_context(owner, &identity_context))
                }
                TypeParameterOwner::Callable(owner) => StableTypeParameterOwnerRef::Callable(to_stable_callable_with_context(owner, &identity_context)),
                TypeParameterOwner::Impl(owner) => StableTypeParameterOwnerRef::Impl(to_stable_impl_with_context(owner, &identity_context)),
            };
            StableTypeParameterRef { owner, index: data.index }
        };
        let stable_binding_key = |key: &str, parameter| {
            let prefix = key.rsplit_once('-').map_or(key, |(prefix, _)| prefix);
            let mut digest = telos_compiler_artifact::digest::ArtifactHasher::new_domain("telos:runtime-binding-root:v1");
            digest.write(format!("{:?}", stable_parameter(parameter)).as_bytes());
            format!("{prefix}-{}", digest.finalize())
        };
        for (_, _, _, parameter, _, key) in &mut runtime_call_root_specs {
            *key = stable_binding_key(key, *parameter);
        }
        for (_, _, _, _, parameter, _, key) in &mut runtime_trait_root_specs {
            *key = stable_binding_key(key, *parameter);
        }
        runtime_root_specs.sort_by_cached_key(|(module, range, _, key)| (stable_module(module), range.start, range.end, key.clone()));
        runtime_data_root_specs.sort_by_cached_key(|(module, _, key)| (stable_module(module), key.clone()));
        runtime_route_root_specs.sort_by_cached_key(|(module, _, key)| (stable_module(module), key.clone()));
        runtime_call_root_specs.sort_by_cached_key(|(module, site, callable, parameter, _, key)| {
            (
                stable_module(module),
                *site,
                to_stable_callable_with_context(callable, &identity_context),
                stable_parameter(*parameter),
                key.clone(),
            )
        });
        runtime_trait_root_specs.sort_by_cached_key(|(module, site, source_impl, requirement, parameter, _, key)| {
            (
                stable_module(module),
                *site,
                to_stable_impl_with_context(&source_impl.source_impl, &identity_context),
                source_impl.index,
                to_stable_declaration_with_context(&requirement.owner, &identity_context),
                to_stable_dispatch_side(requirement.side),
                requirement.selector.clone(),
                stable_parameter(*parameter),
                key.clone(),
            )
        });
        let runtime_root_refs = runtime_root_specs
            .iter()
            .map(|(module, _, ty, key)| (module, key.as_str(), *ty))
            .chain(runtime_data_root_specs.iter().map(|(module, ty, key)| (module, key.as_str(), *ty)))
            .chain(runtime_route_root_specs.iter().map(|(module, ty, key)| (module, key.as_str(), *ty)))
            .chain(runtime_call_root_specs.iter().map(|(module, _, _, _, ty, key)| (module, key.as_str(), *ty)))
            .chain(runtime_trait_root_specs.iter().map(|(module, _, _, _, _, ty, key)| (module, key.as_str(), *ty)))
            .chain(forward_roots.iter().map(|((module, ty), key)| (module, key.as_str(), *ty)))
            .collect::<Vec<_>>();
        let exporter = telos_semantic::metadata::MetadataExporter::new(
            &forward_type_store,
            Some(analyzed.semantic.declarations()),
            Some(analyzed.semantic.callable_signatures().as_ref()),
            None,
            options.metadata_profile,
        )
        .with_algebraic_semantics(&analyzed.semantic.data_semantics, &analyzed.semantic.enum_semantics)
        .with_associated_static_domains(analyzed.semantic.associated_static_domains.as_ref())
        .with_aliases(analyzed.semantic.type_aliases.as_ref())
        .with_class_instantiation(&analyzed.semantic.class_instantiation)
        .with_static_definitions(analyzed.semantic.static_definitions());
        let mut exporter = if let Some((scope, _, source_fingerprint)) = package_projection {
            exporter
                .with_identity_context(identity_context)
                .with_package_projection(scope.clone(), source_fingerprint)
        } else {
            exporter.with_project_universe(&analyzed.project_universe)
        };
        let mut stable_call_root_specs = Vec::with_capacity(runtime_call_root_specs.len());
        for (module, site, callable, parameter, ty, key) in &runtime_call_root_specs {
            // Name the construct instead of failing later on an opaque TypeId.
            if !telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&forward_type_store, *ty) {
                let store = &forward_type_store;
                return Err(ProgramCompileError::Io(format!(
                    "metadata export error in {module}: generic argument `{}` of `{}` is `{}`, which has no portable runtime type form",
                    store.type_parameter(*parameter).name,
                    callable.selector,
                    store.format_type(*ty),
                )));
            }
            stable_call_root_specs.push((
                module.clone(),
                *site,
                callable.clone(),
                telos_semantic::metadata::stable_identity::to_stable_callable_with_context(callable, &identity_context),
                *parameter,
                exporter
                    .export_type_parameter(*parameter)
                    .map_err(|e| ProgramCompileError::Io(format!("metadata export error: {e}")))?,
                *ty,
                key.clone(),
            ));
        }
        let mut stable_trait_root_specs = Vec::with_capacity(runtime_trait_root_specs.len());
        for (module, site, source_impl, requirement, parameter, ty, key) in &runtime_trait_root_specs {
            stable_trait_root_specs.push((
                module.clone(),
                *site,
                source_impl.clone(),
                requirement.clone(),
                exporter
                    .export_type_parameter(*parameter)
                    .map_err(|e| ProgramCompileError::Io(format!("metadata export error: {e}")))?,
                *ty,
                key.clone(),
            ));
        }
        let metadata_bundle = Arc::new(
            exporter
                .build_bundle(&runtime_root_refs)
                .map_err(|e| ProgramCompileError::Io(format!("metadata export error: {e}")))?,
        );
        // Package projection can omit roots from modules outside the package
        // scope. Associate each remaining root by its stable module and
        // compiler-owned local key instead of zipping filtered roots against
        // the unfiltered source-spec lists.
        let mut runtime_root_forms = BTreeMap::<telos_type_meta::identity::StableModuleRef, BTreeMap<Box<str>, telos_type_meta::type_node::TypeNodeId>>::new();
        for root in metadata_bundle.runtime_roots.iter() {
            let roots = runtime_root_forms.entry(root.module.clone()).or_default();
            match roots.get(root.local_key.0.as_ref()) {
                Some(existing) if *existing != root.form => {
                    return Err(ProgramCompileError::Io(format!(
                        "metadata runtime root key `{}` for {:?} resolves to conflicting type forms",
                        root.local_key.0, root.module
                    )));
                }
                Some(_) => {}
                None => {
                    roots.insert(root.local_key.0.clone(), root.form);
                }
            }
        }
        let runtime_root_ref = |module: &ModuleId, key: &str| -> Result<RuntimeTypeRef, ProgramCompileError> {
            let stable = stable_module(module);
            let node = runtime_root_forms
                .get(&stable)
                .and_then(|roots| roots.get(key))
                .copied()
                .ok_or_else(|| ProgramCompileError::Io(format!("metadata runtime root `{key}` for module {module} is absent after projection")))?;
            Ok(RuntimeTypeRef::Base { pool: MetadataPoolId(0), node })
        };
        let mut runtime_type_roots = BTreeMap::<ModuleId, BTreeMap<SourceRange, RuntimeTypeRef>>::new();
        for (module, range, _, key) in &runtime_root_specs {
            runtime_type_roots
                .entry(module.clone())
                .or_default()
                .insert(*range, runtime_root_ref(module, key)?);
        }
        let mut runtime_data_type_roots = BTreeMap::<ModuleId, BTreeMap<telos_semantic::types::id::TypeId, RuntimeTypeRef>>::new();
        // Every runtime module gets a (possibly empty) census map, so a missing entry during
        // lowering means an inconsistent census rather than "no Data constructions".
        for id in analyzed.linked.modules.keys().filter(|id| analyzed.runtime_modules.contains(*id)) {
            runtime_data_type_roots.entry(id.clone()).or_default();
        }
        for (module, ty, key) in runtime_data_root_specs.iter().chain(&runtime_route_root_specs) {
            runtime_data_type_roots
                .entry(module.clone())
                .or_default()
                .insert(*ty, runtime_root_ref(module, key)?);
        }
        let mut runtime_call_environment_recipes = BTreeMap::<ModuleId, BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>>::new();
        let mut conditional_call_environment_recipes =
            BTreeMap::<ModuleId, BTreeMap<(CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<RuntimeCallEnvironmentRecipe>>>::new();
        let mut call_bindings = BTreeMap::<
            (ModuleId, CallEnvironmentSite, telos_semantic::identity::CallableId),
            Vec<(telos_type_meta::StableTypeParameterRef, RuntimeTypeRecipe)>,
        >::new();
        // A proof tree can select the same impl at multiple types. The source
        // parameter is only half of a binding key, even at one call site.
        let mut call_type_recipes = BTreeMap::<(ModuleId, CallEnvironmentSite, CallableId, TypeParameterId, TypeId), _>::new();
        for (module, site, callable, stable_callable, parameter, stable_parameter, ty, key) in &stable_call_root_specs {
            let root = runtime_root_ref(module, key)?;
            let recipe = if telos_semantic::checker::associated::contains_type_parameter_through_projections(&forward_type_store, *ty) {
                RuntimeTypeRecipe::Template(root)
            } else {
                RuntimeTypeRecipe::Closed(root)
            };
            call_type_recipes.insert((module.clone(), *site, callable.clone(), *parameter, *ty), (stable_parameter.clone(), recipe));
            if key.starts_with("call-environment-") {
                call_bindings
                    .entry((module.clone(), *site, callable.clone()))
                    .or_default()
                    .push((stable_parameter.clone(), recipe));
            }
            let _ = stable_callable;
        }
        let mut runtime_trait_environment_bindings = BTreeMap::<ModuleId, super::semantic_lowering::RuntimeTraitEnvironmentBindings>::new();
        for (module, site, source_impl, requirement, stable_parameter, ty, key) in &stable_trait_root_specs {
            let root = runtime_root_ref(module, key)?;
            let recipe = if telos_semantic::checker::associated::contains_type_parameter_through_projections(&analyzed.semantic.store, *ty) {
                RuntimeTypeRecipe::Template(root)
            } else {
                RuntimeTypeRecipe::Closed(root)
            };
            let bindings = runtime_trait_environment_bindings
                .entry(module.clone())
                .or_default()
                .entry((*site, source_impl.clone(), requirement.clone()))
                .or_insert_with(|| Box::new([]));
            let mut updated = bindings.to_vec();
            updated.push((stable_parameter.clone(), recipe));
            updated.sort_by(|(left, _), (right, _)| left.cmp(right));
            *bindings = updated.into_boxed_slice();
        }
        let mut call_conformance_slots =
            BTreeMap::<(ModuleId, CallEnvironmentSite, telos_semantic::identity::CallableId), Vec<crate::typing::RuntimeConformanceSlotRecipe>>::new();

        let populate_trait_default_nested_slots = |callable: &telos_semantic::identity::CallableId,
                                                   trait_declaration: &telos_modules::DeclarationId,
                                                   evidence: &telos_semantic::generic_evidence::GenericConformanceEvidence,
                                                   caller_callable: &telos_semantic::identity::CallableId,
                                                   caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
                                                   projection: &CallProofProjection<'_>,
                                                   store: &mut telos_semantic::types::store::TypeStore|
         -> Result<Box<[(u16, crate::typing::RuntimeConformanceSlotRecipe)]>, ProgramCompileError> {
            let default_evidence = super::semantic_lowering::trait_default_body_evidence_layout(callable, &analyzed.semantic)
                .map_err(|error| ProgramCompileError::GenericEvidenceLayout(error.to_string()))?;
            let evidence_prefix_usize = super::semantic_lowering::evidence_prefix_with_header_suffix(&default_evidence, &analyzed.semantic)
                .map_err(|error| ProgramCompileError::GenericEvidenceLayout(error.to_string()))?;
            let evidence_prefix = u16::try_from(evidence_prefix_usize).map_err(|_| {
                ProgramCompileError::GenericEvidenceLayout(format!(
                    "trait-default evidence layout exceeds executable slot capacity: {evidence_prefix_usize}"
                ))
            })?;
            let default_trait_declaration = callable.owner.try_declaration().unwrap_or(trait_declaration);
            let surface = analyzed
                .semantic
                .trait_surfaces
                .get(default_trait_declaration)
                .ok_or_else(|| ProgramCompileError::GenericEvidenceLayout(format!("missing trait surface for {default_trait_declaration:?}")))?;
            let trait_req_count = u16::try_from(surface.members.len()).map_err(|_| {
                ProgramCompileError::GenericEvidenceLayout(format!("trait requirement count exceeds executable slot capacity: {}", surface.members.len()))
            })?;
            let total_capacity = evidence_prefix
                .checked_add(trait_req_count)
                .ok_or_else(|| ProgramCompileError::GenericEvidenceLayout(format!("trait-default capacity overflows u16 for {callable:?}")))?;

            let mut nested_slots = Vec::new();
            for (raw_slot_usize, (requirement, _)) in surface.iter().enumerate() {
                let raw_slot = u16::try_from(raw_slot_usize)
                    .map_err(|_| ProgramCompileError::GenericEvidenceLayout(format!("trait-default requirement slot overflows u16: {raw_slot_usize}")))?;
                let selected = match evidence {
                    telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(exact) => exact.requirements.get(requirement),
                    telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived) => derived.requirements().get(requirement),
                    _ => None,
                }
                .ok_or_else(|| ProgramCompileError::GenericEvidenceLayout(format!("conformance lacks selected default requirement {requirement:?}")))?;
                let callable = telos_semantic::trait_dispatch::selected_callable(selected).ok_or_else(|| {
                    ProgramCompileError::GenericEvidenceLayout(format!("conformance selects non-callable runtime requirement {requirement:?}"))
                })?;
                let slot = evidence_prefix.checked_add(raw_slot).ok_or_else(|| {
                    ProgramCompileError::GenericEvidenceLayout(format!(
                        "trait-default requirement slot overflows executable capacity: prefix={evidence_prefix}, raw={raw_slot}"
                    ))
                })?;
                if matches!(evidence, GenericConformanceEvidence::Derived(_)) {
                    let key = GenericEvidenceSlotKey::new(evidence.key(), requirement.clone());
                    nested_slots.push((slot, projection.selected_slot(store, evidence, &key, Vec::new(), false)?));
                    continue;
                }
                let selector = surface
                    .get(requirement)
                    .map(|member| member.requirement.selector.clone())
                    .unwrap_or_else(|| callable.selector.clone());
                nested_slots.push((
                    slot,
                    crate::typing::RuntimeConformanceSlotRecipe::Selection {
                        callable,
                        selector,
                        nested_slots: Box::new([]),
                    },
                ));
            }

            // A trait default body sees only the trait's own header contract,
            // never a concrete/derived impl's own `where` antecedents.
            let trait_has_header_conformances = analyzed
                .semantic
                .trait_headers
                .get(default_trait_declaration)
                .and_then(|header| header.generic_signature.as_ref())
                .or_else(|| surface.generic_signature.as_ref())
                .is_some_and(|sig| {
                    sig.constraints
                        .iter()
                        .any(|constraint| matches!(constraint, telos_semantic::types::parameter::GenericConstraint::Conforms { .. }))
                });
            // For a conditional source, method entry plans the default's
            // header against Self. Derived premises belong to the impl.
            if trait_has_header_conformances && matches!(evidence, GenericConformanceEvidence::Exact(_)) {
                fn materialize_projected_antecedent_recipe(
                    antecedent: &super::semantic_lowering::ProjectedAntecedentSlot,
                    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
                    caller_callable: &telos_semantic::identity::CallableId,
                    snapshot: &telos_semantic::SemanticSnapshot,
                ) -> Result<(u16, crate::typing::RuntimeConformanceSlotRecipe), ProgramCompileError> {
                    match antecedent {
                        super::semantic_lowering::ProjectedAntecedentSlot::Selection {
                            slot,
                            selection,
                            selector,
                            nested,
                        } => {
                            let callable = telos_semantic::trait_dispatch::selected_callable(selection).ok_or_else(|| {
                                ProgramCompileError::GenericEvidenceLayout(format!(
                                    "trait-default antecedent slot {slot} selects a non-callable runtime requirement"
                                ))
                            })?;
                            let nested_slots = nested
                                .iter()
                                .map(|child| materialize_projected_antecedent_recipe(child, caller_evidence, caller_callable, snapshot))
                                .collect::<Result<Vec<_>, _>>()?
                                .into_boxed_slice();
                            Ok((
                                *slot,
                                crate::typing::RuntimeConformanceSlotRecipe::Selection {
                                    callable,
                                    selector: selector.clone(),
                                    nested_slots,
                                },
                            ))
                        }
                        super::semantic_lowering::ProjectedAntecedentSlot::Assumed {
                            slot,
                            conformance,
                            requirement,
                            ..
                        } => {
                            let caller_slot_key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone());
                            let caller_slot = super::semantic_lowering::caller_evidence_slot_for(
                                caller_evidence,
                                caller_callable,
                                &caller_slot_key,
                                snapshot,
                            )
                            .ok_or_else(|| {
                                ProgramCompileError::GenericEvidenceLayout(format!(
                                    "trait-default antecedent slot {slot} assumed conformance {conformance:?} has no caller slot for requirement {requirement:?}"
                                ))
                            })?;
                            Ok((*slot, crate::typing::RuntimeConformanceSlotRecipe::Forwarded(caller_slot)))
                        }
                    }
                }
                let antecedents = super::semantic_lowering::project_antecedent_slots(evidence, &analyzed.semantic).map_err(|error| {
                    ProgramCompileError::GenericEvidenceLayout(format!("failed to materialize trait-default antecedent evidence for {callable:?}: {error}"))
                })?;
                for antecedent in antecedents.iter() {
                    nested_slots.push(materialize_projected_antecedent_recipe(
                        antecedent,
                        caller_evidence,
                        caller_callable,
                        &analyzed.semantic,
                    )?);
                }
                let mut header_store = (*analyzed.semantic.store).clone();
                let mut header_budget = package_semantic_query_budget();
                let header_layout = default_evidence
                    .plan_header_witness_layout(
                        &mut header_store,
                        &analyzed.semantic.trait_surfaces,
                        &mut header_budget,
                        &telos_semantic::types::outcome::CancellationToken::new(),
                    )
                    .map_err(|error| {
                        ProgramCompileError::GenericEvidenceLayout(format!("failed to plan trait-default header witness layout for {callable:?}: {error:?}"))
                    })?;
                for (coordinate, header_slot) in header_layout.slots() {
                    let key =
                        telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(coordinate.header.instantiated.clone(), coordinate.requirement.clone());
                    if let Some(direct_slot) = default_evidence.slot_for(&key)
                        && let Some((_, recipe)) = nested_slots.iter().find(|(s, _)| *s == direct_slot).cloned()
                    {
                        nested_slots.push((*header_slot, recipe));
                    }
                }
            }

            let mut seen_slots = std::collections::BTreeMap::new();
            for (slot, recipe) in nested_slots.iter() {
                if let Some(existing) = seen_slots.insert(*slot, recipe) {
                    if existing != recipe {
                        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                            "conflicting runtime conformance slot recipe for slot {slot} in trait-default {callable:?}"
                        )));
                    }
                }
            }
            for (slot, _) in nested_slots.iter() {
                if *slot >= total_capacity {
                    return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                        "trait-default callee {callable:?} slot index {slot} out of range (capacity {total_capacity})"
                    )));
                }
            }

            // Requirement and antecedent projections may reach one slot with
            // the same recipe; publish each slot once.
            nested_slots.sort_by_key(|(slot, _)| *slot);
            nested_slots.dedup_by(|(right, _), (left, _)| right == left);
            Ok(nested_slots.into_boxed_slice())
        };

        let mut forward_type_recipes = BTreeMap::new();
        for ((module, ty), root) in &forward_roots {
            let root = runtime_root_ref(module, root)?;
            let recipe = if telos_semantic::checker::associated::contains_type_parameter_through_projections(&forward_type_store, *ty) {
                RuntimeTypeRecipe::Template(root)
            } else {
                RuntimeTypeRecipe::Closed(root)
            };
            forward_type_recipes.insert((module.clone(), *ty), recipe);
        }
        let mut forward_recipes = BTreeMap::new();
        for (publication, candidates) in forward_proofs {
            let caller = &publication.caller;
            let publication_module = &publication.module;
            let type_binding = |parameter, ty| {
                forward_type_recipes
                    .get(&(publication_module.clone(), ty))
                    .copied()
                    .map(|recipe| (stable_parameter(parameter), recipe))
            };
            let mut entries = BTreeMap::new();
            for (target, proofs) in candidates {
                let callable = to_stable_callable_with_context(&target, &identity_context);
                let recipes = proofs
                    .into_iter()
                    .filter_map(|proof| {
                        let projection = CallProofProjection {
                            snapshot: &analyzed.semantic,
                            caller,
                            caller_evidence: &proof.lexical_evidence,
                            type_binding: &type_binding,
                        };
                        let bindings = proof
                            .bindings
                            .into_iter()
                            .map(|(parameter, ty)| type_binding(parameter, ty))
                            .collect::<Option<Box<[_]>>>()?;
                        let mut conformance_slots = Vec::with_capacity(proof.slots.len());
                        for (key, evidence) in proof.slots {
                            let selection = match &evidence {
                                GenericConformanceEvidence::Exact(exact) => exact.requirements.get(&key.requirement),
                                GenericConformanceEvidence::Derived(derived) => derived.requirements().get(&key.requirement),
                                _ => None,
                            };
                            let nested_slots = match selection {
                                Some(telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { callable }) => populate_trait_default_nested_slots(
                                    callable,
                                    &key.conformance.trait_ref.declaration,
                                    &evidence,
                                    caller,
                                    &proof.lexical_evidence,
                                    &projection,
                                    &mut forward_type_store,
                                )
                                .ok()?
                                .into_vec(),
                                _ => Vec::new(),
                            };
                            conformance_slots.push(projection.selected_slot(&mut forward_type_store, &evidence, &key, nested_slots, false).ok()?);
                        }
                        let receiver = if let Some(receiver) = proof.receiver {
                            let mut used = BTreeSet::new();
                            for slot in &conformance_slots {
                                collect_forwarded_slots(slot, &mut used);
                            }
                            let mut evidence = vec![None; used.last().map_or(0, |slot| usize::from(*slot) + 1)];
                            for slot in used.into_iter().map(usize::from) {
                                evidence[slot] = Some(receiver.evidence.get(slot).copied().flatten()?);
                            }
                            Some(AttributeForwardReceiver {
                                declaration: to_stable_declaration_with_context(&receiver.declaration, &identity_context),
                                parameters: receiver.parameters.iter().copied().map(stable_parameter).collect(),
                                matches_initiating: receiver.matches_initiating,
                                evidence: evidence.into_boxed_slice(),
                            })
                        } else {
                            None
                        };
                        Some(AttributeForwardRecipe {
                            environment: Arc::new(RuntimeCallEnvironmentRecipe {
                                callable: callable.clone(),
                                bindings,
                                conformance_slots: conformance_slots.into_boxed_slice(),
                            }),
                            receiver,
                        })
                    })
                    .collect::<Box<[_]>>();
                entries.insert(callable, recipes);
            }
            forward_recipes.insert(publication, Arc::new(entries));
        }

        for (callable, caller_evidence, calls) in planned_calls {
            let caller_callable = callable;
            for (expression, specialization, capability, callee, callee_evidence, callee_instantiation, header_plan) in calls {
                let call_site = CallEnvironmentSite::for_expression(expression);
                let layout_len = callee_evidence.layout().len();
                let mut slots: Vec<Option<crate::typing::RuntimeConformanceSlotRecipe>> = vec![None; layout_len];
                let selection_kind = |selection: Option<&telos_semantic::impls::RequirementSelectionTemplate>| match selection {
                    Some(telos_semantic::impls::RequirementSelectionTemplate::ConformanceCallable { .. }) => "conformance-callable",
                    Some(telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. }) => "trait-default",
                    Some(telos_semantic::impls::RequirementSelectionTemplate::InherentCallable { .. }) => "inherent-callable",
                    Some(telos_semantic::impls::RequirementSelectionTemplate::ConditionalInherent { .. }) => "conditional-inherent",
                    Some(telos_semantic::impls::RequirementSelectionTemplate::DataComponent { .. }) => "data-component",
                    None => "missing",
                };
                for (slot_key, slot_idx) in callee_evidence.layout().slots.iter() {
                    let idx = *slot_idx as usize;
                    let instantiated_subject = match &slot_key.conformance.subject {
                        telos_semantic::types::parameter::TypeTerm::Canonical(ty) => telos_semantic::types::instantiation::materialize_type(
                            &mut forward_type_store,
                            *ty,
                            &callee_instantiation,
                            telos_semantic::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                        )
                        .map(telos_semantic::types::parameter::TypeTerm::Canonical)
                        .map_err(|error| ProgramCompileError::GenericEvidenceLayout(format!("conformance subject instantiation failed: {error:?}")))?,
                        _ => slot_key.conformance.subject.clone(),
                    };
                    let instantiated_trait_ref = telos_semantic::traits::TraitRef::new(
                        slot_key.conformance.trait_ref.declaration.clone(),
                        slot_key
                            .conformance
                            .trait_ref
                            .arguments
                            .iter()
                            .map(|&arg| {
                                telos_semantic::types::instantiation::materialize_type(
                                    &mut forward_type_store,
                                    arg,
                                    &callee_instantiation,
                                    telos_semantic::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                                )
                                .map_err(|error| {
                                    ProgramCompileError::GenericEvidenceLayout(format!("conformance trait argument instantiation failed: {error:?}"))
                                })
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                    );
                    let instantiated_conformance = telos_semantic::generic_evidence::GenericConformanceKey::new(instantiated_subject, instantiated_trait_ref);
                    // A call selected through evidenced trait dispatch discharges
                    // the impl's own `where` antecedents with the selection's
                    // nested proofs; the call specialization carries only the
                    // method-level bindings.
                    let selection_binding = match expression.trait_dispatch.as_ref() {
                        Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) => {
                            evidenced_selection_binding(selection, &instantiated_conformance)
                        }
                        _ => None,
                    };
                    let header_plan_binding = header_plan.entries().iter().find_map(|entry| {
                        use telos_semantic::checker::analysis::{GenericCallConformanceBinding, GenericCallConformanceSource};
                        use telos_semantic::generic_evidence::HeaderWitnessEntrySource;
                        let evidence = match &entry.source {
                            HeaderWitnessEntrySource::Forwarded { .. } | HeaderWitnessEntrySource::Packed { .. } => return None,
                            HeaderWitnessEntrySource::Exact(witness) => GenericConformanceEvidence::Exact(witness.prerequisite.clone()),
                            HeaderWitnessEntrySource::Evidenced(witness) => witness.prerequisite.clone(),
                        };
                        if entry.coordinate.header.instantiated != instantiated_conformance && evidence.key() != instantiated_conformance {
                            return None;
                        }
                        if entry.coordinate.requirement != slot_key.requirement {
                            return None;
                        }
                        let source = match evidence {
                            GenericConformanceEvidence::Exact(evidence) => GenericCallConformanceSource::Exact { evidence },
                            GenericConformanceEvidence::Derived(evidence) => GenericCallConformanceSource::Derived { evidence },
                            GenericConformanceEvidence::CompilerDerived(evidence) => GenericCallConformanceSource::CompilerDerived { evidence },
                            GenericConformanceEvidence::Assumed(assumed) if assumed.has_direct_runtime_authority() => GenericCallConformanceSource::Forwarded {
                                caller_conformance: assumed.key,
                            },
                            GenericConformanceEvidence::Assumed(_) => return None,
                        };
                        Some(GenericCallConformanceBinding {
                            callee_conformance: instantiated_conformance.clone(),
                            source,
                        })
                    });
                    let binding = specialization
                        .into_iter()
                        .flat_map(|specialization| specialization.conformances.iter())
                        .find(|binding| binding.callee_conformance == instantiated_conformance)
                        .or_else(|| {
                            capability
                                .into_iter()
                                .flat_map(|capability| capability.applicability.conformance_provenance.iter().flatten())
                                .find(|binding| binding.callee_conformance == instantiated_conformance)
                        })
                        .or(selection_binding.as_ref())
                        .or(header_plan_binding.as_ref());
                    if let Some(binding) = binding {
                        match &binding.source {
                            source @ (GenericCallConformanceSource::Exact { .. } | GenericCallConformanceSource::Derived { .. }) => {
                                let evidence = checked_call_conformance(source).expect("checked call conformance");
                                let selected = match &evidence {
                                    GenericConformanceEvidence::Exact(exact) => exact.requirements.get(&slot_key.requirement),
                                    GenericConformanceEvidence::Derived(derived) => derived.requirements().get(&slot_key.requirement),
                                    _ => unreachable!(),
                                };
                                let projection = CallProofProjection {
                                    snapshot: &analyzed.semantic,
                                    caller: caller_callable,
                                    caller_evidence: &caller_evidence,
                                    type_binding: &|parameter, ty| {
                                        call_type_recipes
                                            .get(&(caller_callable.owner.module().clone(), call_site, callee.clone(), parameter, ty))
                                            .cloned()
                                    },
                                };
                                let nested_slots = if let Some(telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { callable }) = selected {
                                    populate_trait_default_nested_slots(
                                        callable,
                                        &slot_key.conformance.trait_ref.declaration,
                                        &evidence,
                                        caller_callable,
                                        &caller_evidence,
                                        &projection,
                                        &mut forward_type_store,
                                    )?
                                    .into_vec()
                                } else {
                                    Vec::new()
                                };
                                slots[idx] = Some(projection.selected_slot(&mut forward_type_store, &evidence, slot_key, nested_slots, false)?);
                            }
                            GenericCallConformanceSource::Forwarded { caller_conformance }
                                if caller_conformance == &instantiated_conformance && caller_conformance.is_packed_self(&forward_type_store) =>
                            {
                                slots[idx] = Some(packed_slot(&analyzed.semantic, caller_conformance, &slot_key.requirement)?);
                            }
                            GenericCallConformanceSource::Forwarded { caller_conformance } => {
                                let caller_slot_key =
                                    telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(caller_conformance.clone(), slot_key.requirement.clone());
                                if let Some(caller_slot) =
                                    super::semantic_lowering::caller_evidence_slot_for(&caller_evidence, caller_callable, &caller_slot_key, &analyzed.semantic)
                                {
                                    if idx < slots.len() {
                                        slots[idx] = Some(crate::typing::RuntimeConformanceSlotRecipe::Forwarded(caller_slot));
                                    }
                                }
                            }
                            telos_semantic::checker::analysis::GenericCallConformanceSource::CompilerDerived { .. } => {}
                        }
                    }
                    if slots[idx].is_none() {
                        let source_detail = match binding.map(|binding| &binding.source) {
                            None => {
                                let binding_source_kind = |binding: &telos_semantic::checker::analysis::GenericCallConformanceBinding| match &binding.source {
                                    telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { .. } => "Exact",
                                    telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { .. } => "Forwarded",
                                    telos_semantic::checker::analysis::GenericCallConformanceSource::Derived { .. } => "Derived",
                                    telos_semantic::checker::analysis::GenericCallConformanceSource::CompilerDerived { .. } => "CompilerDerived",
                                };
                                let specialization_bindings = specialization
                                    .into_iter()
                                    .flat_map(|specialization| specialization.conformances.iter())
                                    .map(|binding| format!("{:?} ({})", binding.callee_conformance, binding_source_kind(binding)))
                                    .collect::<Vec<_>>();
                                let capability_bindings = capability
                                    .into_iter()
                                    .flat_map(|capability| capability.applicability.conformance_provenance.iter().flatten())
                                    .map(|binding| format!("{:?} ({})", binding.callee_conformance, binding_source_kind(binding)))
                                    .collect::<Vec<_>>();
                                format!(
                                    "no matching semantic conformance binding; specialization_present={}; specialization_bindings={specialization_bindings:?}; capability_bindings={capability_bindings:?}",
                                    specialization.is_some()
                                )
                            }
                            Some(telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { evidence }) => format!(
                                "source=Exact; requirement_selection={}",
                                selection_kind(evidence.requirements.get(&slot_key.requirement))
                            ),
                            Some(telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { caller_conformance }) => {
                                let caller_slot_key =
                                    telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(caller_conformance.clone(), slot_key.requirement.clone());
                                format!(
                                    "source=Forwarded; caller_slot_key={caller_slot_key:?}; caller_slot={:?}",
                                    super::semantic_lowering::caller_evidence_slot_for(&caller_evidence, caller_callable, &caller_slot_key, &analyzed.semantic)
                                )
                            }
                            Some(telos_semantic::checker::analysis::GenericCallConformanceSource::Derived { evidence }) => format!(
                                "source=Derived; requirement_selection={}",
                                selection_kind(evidence.requirements().get(&slot_key.requirement))
                            ),
                            Some(telos_semantic::checker::analysis::GenericCallConformanceSource::CompilerDerived { evidence }) => {
                                format!("source=CompilerDerived; kind={:?}", evidence.kind)
                            }
                        };
                        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                            "missing runtime conformance recipe for semantic slot {idx} (key={slot_key:?}; {source_detail}) at call to {callee:?} from {callable:?} at {call_site:?}"
                        )));
                    }
                }
                let mut resolved_slots = slots
                    .into_iter()
                    .enumerate()
                    .map(|(slot, recipe)| {
                        recipe.ok_or_else(|| {
                            ProgramCompileError::GenericEvidenceLayout(format!(
                                "missing runtime conformance recipe for semantic slot {slot} at call to {callee:?}"
                            ))
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?;

                if header_plan.layout().direct_len() != resolved_slots.len() {
                    return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                        "header witness direct prefix mismatch at call to {callee:?}: semantic prefix {}, executable prefix {}",
                        header_plan.layout().direct_len(),
                        resolved_slots.len()
                    )));
                }
                for (ordinal, entry) in header_plan.entries().iter().enumerate() {
                    let expected_slot = header_plan
                        .layout()
                        .direct_len()
                        .checked_add(ordinal)
                        .ok_or_else(|| ProgramCompileError::GenericEvidenceLayout("header witness executable slot index overflow".into()))?;
                    if usize::from(entry.slot) != expected_slot {
                        return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                            "header witness suffix is not dense at call to {callee:?}: expected slot {expected_slot}, planned {}",
                            entry.slot
                        )));
                    }
                    let projection = CallProofProjection {
                        snapshot: &analyzed.semantic,
                        caller: caller_callable,
                        caller_evidence: &caller_evidence,
                        type_binding: &|parameter, ty| {
                            call_type_recipes
                                .get(&(caller_callable.owner.module().clone(), call_site, callee.clone(), parameter, ty))
                                .cloned()
                        },
                    };
                    let recipe = projection.header_slot(&mut forward_type_store, entry)?;
                    resolved_slots.push(recipe);
                }
                call_conformance_slots.insert((callable.owner.module().clone(), call_site, callee.clone()), resolved_slots);
            }
        }

        for (module, site, factory, initializer) in &constructor_initializer_forwardings {
            let count = constructor_forwarding_len(&analyzed.semantic, &mut forward_type_store, factory, initializer)?;
            let forwarded_slots = (0..count)
                .map(|slot| {
                    let slot = u16::try_from(slot).map_err(|_| {
                        ProgramCompileError::GenericEvidenceLayout(format!("constructor factory {factory:?} evidence layout exceeds executable slot capacity"))
                    })?;
                    Ok(crate::typing::RuntimeConformanceSlotRecipe::Forwarded(slot))
                })
                .collect::<Result<Vec<_>, ProgramCompileError>>()?;
            call_conformance_slots.insert((module.clone(), *site, initializer.clone()), forwarded_slots);
        }

        let mut all_call_keys = std::collections::BTreeSet::new();
        for key in call_bindings.keys() {
            all_call_keys.insert(key.clone());
        }
        for key in call_conformance_slots.keys() {
            all_call_keys.insert(key.clone());
        }

        for (module, site, callee_id) in all_call_keys {
            let mut bindings = call_bindings.remove(&(module.clone(), site, callee_id.clone())).unwrap_or_default();
            bindings.sort_by(|(left, _), (right, _)| left.cmp(right));
            let stable_callable = telos_semantic::metadata::stable_identity::to_stable_callable_with_context(&callee_id, &identity_context);
            let conformance_slots = call_conformance_slots
                .remove(&(module.clone(), site, callee_id.clone()))
                .unwrap_or_default()
                .into_boxed_slice();
            let recipe = Arc::new(RuntimeCallEnvironmentRecipe {
                callable: stable_callable,
                bindings: bindings.into_boxed_slice(),
                conformance_slots,
            });
            if conditional_call_keys.contains(&(module.clone(), site, callee_id.clone())) {
                conditional_call_environment_recipes
                    .entry(module.clone())
                    .or_default()
                    .insert((site, callee_id.clone()), recipe.clone());
            }
            if alternate_call_keys.contains(&(module.clone(), site, callee_id.clone())) {
                continue;
            }
            runtime_call_environment_recipes.entry(module).or_default().insert(site, recipe);
        }
        let mut modules = BTreeMap::new();
        for (id, linked_module) in &analyzed.linked.modules {
            if !analyzed.runtime_modules.contains(id) {
                continue;
            }
            let (source, source_text) = if let Some(parsed_unit) = analyzed.sources.get(id) {
                (parsed_unit.source.clone(), Some(parsed_unit.text.clone()))
            } else {
                (None, None)
            };
            let module_analyses = analyses_by_module.get(id).map(Vec::as_slice).unwrap_or(&[]);
            let input_fingerprint = if lowering_cache.is_some() {
                use std::fmt::Write as _;
                let mut hasher = Blake3FmtWriter(blake3::Hasher::new());
                let _ = write!(hasher, "{id:?}");
                if let Some(text) = source_text.as_deref() {
                    hasher.0.update(text.as_bytes());
                }
                for (callable, analysis) in module_analyses {
                    let _ = write!(hasher, "|{callable:?}:{analysis:?}");
                }
                let _ = write!(
                    hasher,
                    "|{:?}|{:?}|{:?}|{:?}|{:?}",
                    runtime_type_roots.get(id),
                    runtime_data_type_roots.get(id),
                    runtime_call_environment_recipes.get(id),
                    conditional_call_environment_recipes.get(id),
                    runtime_trait_environment_bindings.get(id),
                );
                for (publication, recipes) in &forward_recipes {
                    if &publication.module == id {
                        let _ = write!(hasher, "|{publication:?}:{recipes:?}");
                    }
                }
                let _ = write!(
                    hasher,
                    "|wrapper_intrinsics={}:{:?}",
                    options.enable_certified_wrapper_intrinsics, options.certified_wrappers
                );
                Some(*hasher.0.finalize().as_bytes())
            } else {
                None
            };
            let lowering = if let (Some(cache), Some(fp)) = (lowering_cache.as_deref(), input_fingerprint)
                && let Some((cached_fp, cached_lowering)) = cache.entries.get(id)
                && *cached_fp == fp
            {
                crate::perf_counter!(telos_observability::PerfCounter::CompilerModulesReused, 1);
                Arc::clone(cached_lowering)
            } else {
                let empty_wrappers = BTreeMap::new();
                let mut lowering = super::semantic_lowering::project_module_lowering_with_source_analyses_and_wrappers(
                    id,
                    &analyzed.semantic,
                    &analyzed.project_universe,
                    runtime_type_roots.get(id).unwrap_or(&BTreeMap::new()),
                    runtime_data_type_roots
                        .get(id)
                        .ok_or_else(|| ProgramCompileError::Io(format!("internal consistency error: no Data-construction root map for runtime module {id}")))?,
                    runtime_call_environment_recipes.get(id).unwrap_or(&BTreeMap::new()),
                    conditional_call_environment_recipes.get(id).unwrap_or(&BTreeMap::new()),
                    analyzed.sources.get(id).map(|source| source.program.as_ref()),
                    module_analyses,
                    if options.enable_certified_wrapper_intrinsics {
                        &options.certified_wrappers
                    } else {
                        &empty_wrappers
                    },
                )
                .map_err(|e| ProgramCompileError::Io(format!("lowering projection error in {id}: {e}")))?;
                if let Some(environments) = runtime_trait_environment_bindings.get(id) {
                    super::semantic_lowering::attach_runtime_trait_environments(&mut lowering, environments);
                }
                for (callable, chain) in &mut lowering.attribute_chains {
                    let publication = AttributeForwardPublication {
                        module: id.clone(),
                        receiver: None,
                        caller: callable.clone(),
                    };
                    if let Some(recipes) = forward_recipes.get(&publication) {
                        chain.forward_recipes = Arc::clone(recipes);
                    }
                }
                for ((receiver, source_callable), chain) in &mut lowering.attribute_publication_chains {
                    let publication = AttributeForwardPublication {
                        module: id.clone(),
                        receiver: Some(receiver.clone()),
                        caller: source_callable.clone(),
                    };
                    if let Some(recipes) = forward_recipes.get(&publication) {
                        chain.forward_recipes = Arc::clone(recipes);
                    }
                }
                let lowering = Arc::new(lowering);
                if let (Some(cache), Some(fp)) = (lowering_cache.as_deref_mut(), input_fingerprint) {
                    cache.entries.insert(id.clone(), (fp, Arc::clone(&lowering)));
                }
                lowering
            };
            modules.insert(id.clone(), compile_module(id.clone(), linked_module, source, source_text, lowering));
        }

        Ok(CompiledProgram {
            compile_mode: analyzed.compile_mode,
            project_universe: analyzed.project_universe.clone(),
            linked: analyzed.linked.clone(),
            modules,
            entry: analyzed.entry.clone(),
            initialization_order: analyzed
                .linked
                .initialization_order
                .iter()
                .filter(|id| analyzed.runtime_modules.contains(*id))
                .cloned()
                .collect(),
            semantic_metadata: Some(metadata_bundle),
            semantic_snapshot: Some(Arc::clone(&analyzed.semantic)),
            observe_expectations: options.observe_expectations,
        })
    }

    /// Compiles an entry selection by analyzing it first and compiling the analyzed result.
    pub fn compile_entry_selection(entry: EntrySelection) -> Result<CompiledProgram, ProgramCompileError> {
        Self::compile_entry_selection_with_mode(entry, CompileMode::Debug)
    }

    /// Compiles an entry selection while projecting runtime requirements for
    /// the selected contract guard mode.
    pub fn compile_entry_selection_with_mode(entry: EntrySelection, compile_mode: CompileMode) -> Result<CompiledProgram, ProgramCompileError> {
        // Debug user compiles use one canonical Universe authority regardless
        // of whether it was loaded from disk or constructed from source.
        // The latter must not re-check a partial conformance-source closure in
        // an ordinary user semantic context.
        if compile_mode == CompileMode::Debug {
            if let Some(artifact) = crate::modules::universe_artifact_store::configured_universe_artifact() {
                return artifact.compile_user_entry(entry);
            }
            let canonical = crate::modules::canonical_universe_program().map_err(|error| ProgramCompileError::AvailabilityContract(error.to_string()))?;
            return Self::compile_entry_selection_with_options_image_and_availability(
                entry,
                canonical.shared_formal_image(),
                Arc::new(canonical.availability_after_bootstrap().clone()),
                &ProgramCompilationOptions::default(),
            );
        }
        let analyzed = ProgramAnalyzer::analyze_entry_selection_with_mode(entry, compile_mode)?;
        Self::compile_analyzed(&analyzed)
    }

    /// Compiles an entry against an explicit loaded canonical image without
    /// acquiring canonical Universe source (`P7.T12`).
    pub fn compile_entry_selection_with_image(
        entry: EntrySelection,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        Self::compile_entry_selection_with_options_and_image(entry, image, &ProgramCompilationOptions::default())
    }

    /// Compiles an entry against a loaded canonical image with explicit
    /// runtime metadata retention options.
    pub fn compile_entry_selection_with_options_and_image(
        entry: EntrySelection,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
        options: &ProgramCompilationOptions,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        telos_semantic::prelude::PreludeTypeMap::initialize_from_snapshot(image.snapshot());
        let analyzed = ProgramAnalyzer::analyze_entry_selection_with_image(entry, image)?;
        Self::compile_analyzed_with_options(&analyzed, options)
    }

    pub(crate) fn compile_entry_selection_with_options_image_and_availability(
        entry: EntrySelection,
        image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
        availability: Arc<telos_modules::AvailabilityContract>,
        options: &ProgramCompilationOptions,
    ) -> Result<CompiledProgram, ProgramCompileError> {
        telos_semantic::prelude::PreludeTypeMap::initialize_from_snapshot(image.snapshot());
        let analyzed = ProgramAnalyzer::analyze_entry_selection_with_image_and_availability(entry, image, availability)?;
        Self::compile_analyzed_with_options(&analyzed, options)
    }
}

fn build_entry_interface(
    entry_id: &ModuleId,
    program: &telos_ast::ast::Program,
    source_id: SourceId,
    source_text: &Arc<str>,
) -> Result<(telos_modules::UnlinkedModuleInterface, Option<CompileMode>), ProgramCompileError> {
    let has_testing_header = program
        .preamble
        .metadata
        .iter()
        .any(|attr| telos_modules::testing_header::is_recognized_testing_attribute(&attr.name));
    let mut header_compile_mode = None;
    if has_testing_header {
        let rev = telos_modules::session::SourceRevision(0);
        let recovered =
            telos_modules::testing_header::RecoveredModuleTestPolicyRequest::recover(entry_id.clone(), source_id.clone(), rev, Arc::clone(source_text))
                .map_err(|err| {
                    ProgramCompileError::Interface(telos_modules::InterfaceError::InvalidModuleMetadata {
                        name: "test".into(),
                        reason: err.reason.into(),
                        range: err.range,
                    })
                })?;
        let policy = crate::modules::testing_policy_authority::authenticate_module_test_policy(&recovered, entry_id, &source_id, rev, source_text, true)
            .map_err(|err| {
                ProgramCompileError::Interface(telos_modules::InterfaceError::InvalidModuleMetadata {
                    name: "test".into(),
                    reason: err.to_string(),
                    range: Default::default(),
                })
            })?;
        header_compile_mode = Some(policy.compile_mode);
    }
    let interface = InterfaceBuilder::build_with_testing_admission(entry_id.clone(), ModuleKind::Module, program, has_testing_header)?;
    Ok((interface, header_compile_mode))
}

fn relative_path_to_module_path(rel_path: &Path) -> Result<ModulePath, ProgramCompileError> {
    let mut components = Vec::new();
    if let Some(parent) = rel_path.parent() {
        for comp in parent.components() {
            if let Component::Normal(os_str) = comp {
                let s = os_str.to_str().unwrap_or_default();
                if !s.is_empty() {
                    components.push(ModuleComponent::from_physical(s).map_err(|e| ProgramCompileError::Io(e.to_string()))?);
                }
            }
        }
    }
    let file_stem = rel_path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    if file_stem != "package" && !file_stem.is_empty() {
        components.push(ModuleComponent::from_physical(file_stem).map_err(|e| ProgramCompileError::Io(e.to_string()))?);
    }
    Ok(ModulePath::from_components(components))
}

fn validate_standalone_image_imports(program: &telos_ast::ast::Program) -> Result<(), ProgramCompileError> {
    for dependency in &program.preamble.dependencies {
        let path = match dependency {
            telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(module)) => &module.path,
            telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(selective)) => &selective.path,
            telos_ast::ast::DependencyDecl::ReExport(reexport) => &reexport.path,
            telos_ast::ast::DependencyDecl::Expose(expose) => {
                return Err(ProgramCompileError::StandaloneImportRequiresPackageContext {
                    import_name: expose.child.name.clone().into(),
                });
            }
        };
        if !matches!(&path.root, telos_ast::ast::ImportRoot::Absolute(root) if root.name == "universe") {
            return Err(ProgramCompileError::StandaloneImportRequiresPackageContext {
                import_name: path.to_string().into(),
            });
        }
    }
    Ok(())
}

pub(crate) fn compile_module(
    id: ModuleId,
    module: &LinkedModule,
    source: Option<SourceLocation>,
    source_text: Option<Arc<str>>,
    lowering: Arc<super::semantic_lowering::ModuleLoweringSemantics>,
) -> CompiledModule {
    let plan = ModuleMaterializationPlan::empty(module);
    CompiledModule {
        id,
        kind: module.interface.kind,
        source,
        source_text,
        interface: Arc::new(module.interface.clone()),
        linked_reads: module.linked_reads.clone(),
        plan,
        lowering,
    }
}

/// Recovers receiver-owner class parameters for evidence-layout materialization.
///
/// Each slot conformance pattern is matched structurally against the checked
/// binding keys with the same trait and subject. Only unbound type parameters
/// owned by the callee's declaring owner are pattern variables; everything else
/// must be identical. A parameter is bound only when every matching key agrees,
/// and conflicting evidence is rejected rather than guessed.
fn bind_receiver_owner_parameters_from_bindings<'k>(
    store: &mut telos_semantic::types::store::TypeStore,
    instantiation: &mut telos_semantic::types::instantiation::GenericInstantiation,
    callee: &telos_semantic::identity::CallableId,
    slot_keys: impl Iterator<Item = &'k telos_semantic::generic_evidence::GenericEvidenceSlotKey>,
    bindings: impl Iterator<Item = &'k telos_semantic::checker::analysis::GenericCallConformanceBinding> + Clone,
) -> Result<(), ProgramCompileError> {
    use std::collections::HashMap;
    use telos_semantic::types::parameter::{TypeParameterOwner, TypeTerm};
    use telos_semantic::types::store::TypeData;
    use telos_semantic::types::type_member::{ProjectionSubject, TypeMemberArgument};
    fn matches(
        store: &telos_semantic::types::store::TypeStore,
        owner: &TypeParameterOwner,
        instantiation: &telos_semantic::types::instantiation::GenericInstantiation,
        pattern: telos_semantic::types::id::TypeId,
        concrete: telos_semantic::types::id::TypeId,
        found: &mut HashMap<telos_semantic::types::id::TypeParameterId, telos_semantic::types::id::TypeId>,
    ) -> bool {
        if pattern == concrete {
            return true;
        }
        match (store.get(pattern), store.get(concrete)) {
            (TypeData::Parameter(parameter), _) if &store.type_parameter(*parameter).owner == owner && instantiation.argument(*parameter).is_none() => {
                *found.entry(*parameter).or_insert(concrete) == concrete
            }
            (TypeData::TypeMemberProjection(left), TypeData::TypeMemberProjection(right)) => {
                left.selector == right.selector
                    && left.arguments.len() == right.arguments.len()
                    && match (&left.subject, &right.subject) {
                        (ProjectionSubject::Type(left), ProjectionSubject::Type(right)) => matches(store, owner, instantiation, *left, *right, found),
                        (left, right) => left == right,
                    }
                    && left.arguments.iter().zip(right.arguments.iter()).all(|pair| match pair {
                        (TypeMemberArgument::Type(left), TypeMemberArgument::Type(right)) => matches(store, owner, instantiation, *left, *right, found),
                        (left, right) => left == right,
                    })
            }
            (
                TypeData::Applied {
                    origin: left_origin,
                    arguments: left,
                },
                TypeData::Applied {
                    origin: right_origin,
                    arguments: right,
                },
            ) => {
                left_origin == right_origin
                    && left.len() == right.len()
                    && left
                        .iter()
                        .zip(right.iter())
                        .all(|(left, right)| match (left.as_type_id(), right.as_type_id()) {
                            (Some(left), Some(right)) => matches(store, owner, instantiation, left, right, found),
                            _ => left == right,
                        })
            }
            _ => false,
        }
    }
    let owner = match &callee.owner {
        telos_semantic::identity::CallableOwnerId::Declaration(decl) => TypeParameterOwner::Declaration(decl.clone()),
        telos_semantic::identity::CallableOwnerId::Variant(var) => TypeParameterOwner::Declaration(var.owner.clone()),
        telos_semantic::identity::CallableOwnerId::Conformance(impl_id) => TypeParameterOwner::Impl(impl_id.clone()),
    };
    let mut recovered: HashMap<telos_semantic::types::id::TypeParameterId, telos_semantic::types::id::TypeId> = HashMap::new();
    for slot_key in slot_keys {
        let conformance = &slot_key.conformance;
        for binding in bindings.clone() {
            let key = &binding.callee_conformance;
            if key.trait_ref.declaration != conformance.trait_ref.declaration || key.trait_ref.arguments.len() != conformance.trait_ref.arguments.len() {
                continue;
            }
            let mut found = HashMap::new();
            let subject_ok = match (&conformance.subject, &key.subject) {
                (TypeTerm::Canonical(pattern), TypeTerm::Canonical(concrete)) => {
                    let pattern = telos_semantic::types::instantiation::materialize_type(
                        store,
                        *pattern,
                        instantiation,
                        telos_semantic::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
                    )
                    .unwrap_or(*pattern);
                    matches(store, &owner, instantiation, pattern, *concrete, &mut found)
                }
                (left, right) => left == right,
            };
            if !subject_ok
                || !conformance
                    .trait_ref
                    .arguments
                    .iter()
                    .zip(key.trait_ref.arguments.iter())
                    .all(|(&pattern, &concrete)| matches(store, &owner, instantiation, pattern, concrete, &mut found))
            {
                continue;
            }
            for (parameter, ty) in found {
                if let Some(existing) = recovered.insert(parameter, ty)
                    && existing != ty
                {
                    return Err(ProgramCompileError::GenericEvidenceLayout(format!(
                        "conflicting receiver-owner bindings for {parameter:?} at call to {callee:?}"
                    )));
                }
            }
        }
    }
    for (parameter, ty) in recovered {
        instantiation.bind_type(parameter, ty);
    }
    Ok(())
}

/// Finds the nested proof of an evidenced trait selection that discharges
/// `wanted` and republishes it as a call conformance binding.
fn evidenced_selection_binding(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    wanted: &telos_semantic::generic_evidence::GenericConformanceKey,
) -> Option<telos_semantic::checker::analysis::GenericCallConformanceBinding> {
    use telos_semantic::checker::analysis::{GenericCallConformanceBinding, GenericCallConformanceSource};
    use telos_semantic::generic_evidence::{GenericConformanceEvidence, NestedGenericEvidence};
    use telos_semantic::types::parameter::TypeTerm;
    let evidence_to_source = |proof: &GenericConformanceEvidence| {
        Some(match proof {
            GenericConformanceEvidence::Exact(evidence) => GenericCallConformanceSource::Exact { evidence: evidence.clone() },
            GenericConformanceEvidence::Derived(evidence) => GenericCallConformanceSource::Derived { evidence: evidence.clone() },
            GenericConformanceEvidence::CompilerDerived(evidence) => GenericCallConformanceSource::CompilerDerived { evidence: evidence.clone() },
            GenericConformanceEvidence::Assumed(assumed) if assumed.has_direct_runtime_authority() => GenericCallConformanceSource::Forwarded {
                caller_conformance: assumed.key.clone(),
            },
            GenericConformanceEvidence::Assumed(_) => return None,
        })
    };
    if matches!(&wanted.subject, TypeTerm::SelfType(term) if term.owner == selection.exact_trait_ref.declaration)
        && wanted.trait_ref == selection.exact_trait_ref
    {
        return Some(GenericCallConformanceBinding {
            callee_conformance: wanted.clone(),
            source: evidence_to_source(&selection.evidence)?,
        });
    }
    let GenericConformanceEvidence::Derived(derived) = &selection.evidence else {
        return None;
    };
    derived.nested.iter().find_map(|nested| {
        let NestedGenericEvidence::Conformance(proof) = nested else {
            return None;
        };
        if &proof.key() != wanted {
            return None;
        }
        Some(GenericCallConformanceBinding {
            callee_conformance: wanted.clone(),
            source: evidence_to_source(proof)?,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{
        ProgramCompileError, RuntimeMetadataTypeOwnerCollector, SourceRange, contextual_receiver_read_requirement, retain_unowned_metadata_requirements,
        semantic_attribute_execution_mode,
    };
    use crate::compiler::attributes::CompileMode;
    use crate::modules::semantic_lowering::CallEnvironmentSite;
    use crate::typing::RuntimeTypeRecipe;
    use std::collections::{BTreeMap, BTreeSet};
    use telos_modules::{
        LinkedReadSpec, ModuleComponent, ModuleId, ModulePath, RuntimeDependencyReason, RuntimeDependencyRequirement, RuntimeRequirementProducer,
        RuntimeRequirementProduct, RuntimeRequirementProvenance, RuntimeRequirementTarget, RuntimeRequirementTiming, SymbolId,
    };
    use telos_semantic::identity::DeclarationId;
    use telos_semantic::types::id::StaticDomainId;
    use telos_semantic::types::kind::KindData;
    use telos_semantic::types::store::{TupleTypeElement, TypeStore};
    use telos_semantic::types::type_lambda::ScopedTypeData;

    #[test]
    fn runtime_compile_modes_map_to_semantic_attribute_projection_modes() {
        assert_eq!(
            semantic_attribute_execution_mode(CompileMode::Debug),
            telos_semantic::attribute_analysis::AttributeExecutionMode::Debug
        );
        assert_eq!(
            semantic_attribute_execution_mode(CompileMode::Release),
            telos_semantic::attribute_analysis::AttributeExecutionMode::Release
        );
        assert_eq!(
            semantic_attribute_execution_mode(CompileMode::Unchecked),
            telos_semantic::attribute_analysis::AttributeExecutionMode::Unchecked
        );
    }

    #[test]
    fn compiler_error_keeps_semantic_publication_failure_typed() {
        let error: ProgramCompileError = telos_semantic::SemanticUpdateFailure::Failed("injected update failure".into()).into();
        assert!(
            matches!(error, ProgramCompileError::SemanticUpdate(telos_semantic::SemanticUpdateFailure::Failed(message)) if message == "injected update failure")
        );
    }

    #[test]
    fn metadata_projection_defers_only_to_an_exact_existing_runtime_obligation() {
        let importer = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("collection").expect("valid module component"),
            ModuleComponent::from_identifier("range").expect("valid module component"),
        ]));
        let dependency = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("number").expect("valid module component"),
        ]));
        let range = SourceRange { start: 5348, end: 5361 };
        let make_requirement = |producer, product, timing| RuntimeDependencyRequirement {
            importer: importer.clone(),
            dependency: dependency.clone(),
            range,
            reason: RuntimeDependencyReason::RuntimeDeclarationReference,
            read_target: None,
            provenance: RuntimeRequirementProvenance {
                consumer: importer.clone(),
                producer,
                target: RuntimeRequirementTarget::Module(dependency.clone()),
                product,
                timing,
            },
        };
        let callable_owner = make_requirement(
            RuntimeRequirementProducer::CallableOwner,
            RuntimeRequirementProduct::CanonicalIdentity,
            RuntimeRequirementTiming::BeforeSourceExecution,
        );
        let exact_metadata_observation = make_requirement(
            RuntimeRequirementProducer::MetadataTypeOwner,
            RuntimeRequirementProduct::CanonicalIdentity,
            RuntimeRequirementTiming::BeforeSourceExecution,
        );
        let distinct_product = make_requirement(
            RuntimeRequirementProducer::MetadataTypeOwner,
            RuntimeRequirementProduct::MetadataDescriptor,
            RuntimeRequirementTiming::BeforeSourceExecution,
        );
        let distinct_timing = make_requirement(
            RuntimeRequirementProducer::MetadataTypeOwner,
            RuntimeRequirementProduct::CanonicalIdentity,
            RuntimeRequirementTiming::AfterBootstrap,
        );

        let retained = retain_unowned_metadata_requirements(
            std::slice::from_ref(&callable_owner),
            vec![exact_metadata_observation, distinct_product.clone(), distinct_timing.clone()],
        );

        assert_eq!(retained, vec![distinct_product, distinct_timing]);
    }

    #[test]
    fn canonical_range_lower_option_closes_number_at_is_none_call_edge() {
        let canonical = crate::modules::canonical_universe_program().expect("canonical Universe should build");
        let range_id = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("collection").expect("collections component"),
            ModuleComponent::from_identifier("range").expect("range component"),
        ]));
        let source = canonical
            .source_index()
            .unit(&range_id)
            .map(|module| module.text.clone())
            .expect("canonical Range source text");
        let source = source.as_ref();
        let lower_offset = source.find("lowerOpt = _range.rawLower").expect("RangeIter lower binding");
        let is_none_offset = source[lower_offset..]
            .find("lowerOpt.isNone")
            .map(|offset| lower_offset + offset)
            .expect("RangeIter lower isNone observation");
        let is_none_end = is_none_offset + "lowerOpt.isNone".len();
        let module = canonical.program().modules.get(&range_id).expect("canonical Range module artifact");
        let (range, recipe) = module
            .lowering
            .call_environment_recipes
            .iter()
            .find_map(|(site, recipe)| match site {
                CallEnvironmentSite::SourceRange(range)
                    if range.start >= is_none_offset && range.end <= is_none_end && recipe.callable.selector.as_ref() == "isNone" =>
                {
                    Some((*range, recipe))
                }
                _ => None,
            })
            .expect("RangeIter lowerOpt.isNone call recipe");
        // `Option::isNone` is declared directly on `Option<T>`, so the call edge closes its single type parameter `T`.
        assert!(
            matches!(recipe.bindings.as_ref(), [(_, RuntimeTypeRecipe::Closed(_))]),
            "RangeIter lowerOpt.isNone must close Option's type parameter at {range:?}, got {recipe:?}"
        );
    }

    #[test]
    fn runtime_metadata_type_roots_retain_nested_nominal_owners() {
        let owner = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(77),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("types").expect("valid module name")]),
        );
        let declaration = DeclarationId::new(owner.clone(), "External".into());
        let mut store = TypeStore::new();
        let external = store.nominal_type(declaration);
        let tuple = store.tuple(Box::new([TupleTypeElement::unlabeled(external)]));
        let static_domain_constructors = BTreeMap::new();
        let associated_domain_constructors = BTreeMap::new();

        let mut collector = RuntimeMetadataTypeOwnerCollector::new(&store, &static_domain_constructors, &associated_domain_constructors);
        collector.add_type(tuple);

        assert_eq!(collector.owners, BTreeSet::from([owner]));
    }

    #[test]
    fn runtime_metadata_type_roots_follow_lambda_kinds_and_current_domain_products() {
        let domain_owner = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(78),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("domain").expect("valid module name")]),
        );
        let payload_owner = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(79),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("payload").expect("valid module name")]),
        );
        let domain_declaration = DeclarationId::new(domain_owner.clone(), "Domain".into());
        let payload_declaration = DeclarationId::new(payload_owner.clone(), "Payload".into());
        let mut store = TypeStore::new();
        let domain = store.nominal_static_domain(domain_declaration);
        let payload_domain = store.nominal_static_domain(payload_declaration);
        let domain_kind = store.static_domain_kind(domain);
        let payload_kind = store.static_domain_kind(payload_domain);
        let constructor = store.intern_static_constructor(
            domain,
            DeclarationId::new(domain_owner.clone(), "Domain".into()),
            "Some",
            Box::new([payload_kind]),
        );
        let lambda_kind = store.arrow_kind(Box::new([domain_kind]), domain_kind);
        let body_type = store.unit();
        let body = store.arena_mut().intern_scoped(ScopedTypeData::Free(body_type));
        let lambda = store.lambda(Box::new([lambda_kind]), body, lambda_kind);
        let static_domain_constructors = BTreeMap::from([(domain, vec![constructor].into_boxed_slice())]);
        let associated_domain_constructors = BTreeMap::new();

        let mut collector = RuntimeMetadataTypeOwnerCollector::new(&store, &static_domain_constructors, &associated_domain_constructors);
        collector.add_type(lambda);

        assert_eq!(collector.owners, BTreeSet::from([domain_owner, payload_owner]));
        assert!(matches!(store.get_kind(lambda_kind), KindData::Arrow { .. }));
    }

    #[test]
    fn runtime_metadata_type_roots_ignore_stale_store_constructors() {
        let domain_owner = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(80),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("current").expect("valid module name")]),
        );
        let stale_owner = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(81),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("stale").expect("valid module name")]),
        );
        let declaration = DeclarationId::new(domain_owner.clone(), "Current".into());
        let mut store = TypeStore::new();
        let domain: StaticDomainId = store.nominal_static_domain(declaration);
        let stale_payload = store.nominal_type(DeclarationId::new(stale_owner, "HistoricalPayload".into()));
        let stale_kind = store.kind_of(stale_payload);
        store.intern_static_constructor(
            domain,
            DeclarationId::new(domain_owner.clone(), "Current".into()),
            "OldCase",
            Box::new([stale_kind]),
        );
        let root = store.associated_static_domain_form(domain);
        let static_domain_constructors = BTreeMap::new();
        let associated_domain_constructors = BTreeMap::new();

        let mut collector = RuntimeMetadataTypeOwnerCollector::new(&store, &static_domain_constructors, &associated_domain_constructors);
        collector.add_type(root);

        assert_eq!(collector.owners, BTreeSet::from([domain_owner]));
    }

    #[test]
    fn contextual_realization_receiver_projects_canonical_runtime_read() {
        let importer = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(82),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("consumer").expect("valid module name")]),
        );
        let owner = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(83),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("number").expect("valid module name")]),
        );
        let declaration = DeclarationId::new(owner.clone(), "Scalar".into());
        let mut store = TypeStore::new();
        let target = store.nominal_type(declaration);

        let requirement = contextual_receiver_read_requirement(&importer, target, SourceRange::default(), &store)
            .expect("external contextual receiver must produce a runtime read");

        assert_eq!(
            requirement,
            RuntimeDependencyRequirement {
                importer: importer.clone(),
                dependency: owner.clone(),
                range: SourceRange::default(),
                reason: RuntimeDependencyReason::RuntimeDeclarationReference,
                read_target: Some(LinkedReadSpec::Binding(SymbolId {
                    module: owner.clone(),
                    name: "Scalar".into(),
                })),
                provenance: RuntimeRequirementProvenance {
                    consumer: importer.clone(),
                    producer: RuntimeRequirementProducer::ContextualReceiverRead,
                    target: RuntimeRequirementTarget::Binding {
                        module: owner.clone(),
                        name: "Scalar".into(),
                    },
                    // A cross-module declaration binding is materialized by
                    // source initialization, not guaranteed at the native floor.
                    product: RuntimeRequirementProduct::SourceInitializedValue,
                    timing: RuntimeRequirementTiming::DuringModuleInitializer,
                },
            }
        );
        assert!(
            contextual_receiver_read_requirement(&owner, target, SourceRange::default(), &store).is_none(),
            "a local contextual receiver uses its own module global"
        );
    }
}
