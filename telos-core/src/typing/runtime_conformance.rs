//! Shared runtime declaration-owner specialization, receiver applicability,
//! associated-type reduction, and conformance-evidence materialization.
//!
//! All runtime consumers — dynamic dispatch, checked entry boundaries,
//! `Message#send(to:)`, `DynamicMethod`, `MethodTable`/`DynamicRoute`
//! reflection, interception, and Family gateways — share this single authority
//! rather than concatenating generic binders or reconstructing witnesses by name.

use std::collections::{BTreeMap, HashMap};

use telos_semantic::SemanticSnapshot;
use telos_semantic::generic_evidence::{
    ConformanceProofContext, GenericConformanceEvidence, GenericConformanceKey, GenericConformanceProof, GenericEvidenceEnvironment, GenericEvidenceSlotKey,
    GenericObligationProof, HeaderWitnessEntryPlan, HeaderWitnessLayout, HeaderWitnessMaterializationError, NestedGenericEvidence, prove_constraint,
};
use telos_semantic::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide};
use telos_semantic::impls::{CallableDefinitionOrigin, match_inherent_impl_owner_head};
use telos_semantic::traits::TraitRef;
use telos_semantic::types::environment::{TypeEnvironment, TypeView};
use telos_semantic::types::id::{TypeId, TypeParameterId};
use telos_semantic::types::outcome::{BudgetReport, CancellationToken, QueryBudget};
use telos_semantic::types::parameter::{GenericConstraint, TypeParameterOwner, TypeTerm};
use telos_semantic::types::projection::{ProjectionNormalizationContext, ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
use telos_semantic::types::specialization::{ReceiverSpecializationFailure, SpecializationControl, specialize_receiver_to_owner};
use telos_semantic::types::store::{TypeData, TypeStore};
use telos_semantic::types::substitution::{TypeSubstitution, specialize_self_generic_constraint};
use telos_type_meta::generic::{StableAssociatedTypeRequirementRef, StableTypeParameterRef};
use telos_type_meta::identity::{StableCallableOwnerRef, StableDeclarationRef, StableDispatchSide};

use crate::error::{PhResult, RuntimeError};
use crate::heap::{ClassId, Heap, ObjRef};
use crate::typing::conformance_environment::{
    RuntimeConformanceEntry, RuntimeConformanceEnvironment, RuntimeConformanceEnvironmentId, RuntimeConformanceSlot, RuntimeExistentialEvidence,
    RuntimeExistentialView,
};
use crate::typing::context::TypingContextData;
use crate::typing::environment::{RuntimeStaticValueRef, RuntimeTypeEnvironment, RuntimeTypeEnvironmentId};
use crate::typing::handle::RuntimeTypeRef;
use crate::typing::inspect;
use crate::typing::overlay::RuntimeTypeOverlaySink;
use crate::typing::registry::RuntimeTypingRegistry;
use crate::typing::relation::{RuntimeBehavioralHierarchy, RuntimeHierarchyView, RuntimeMetadataHierarchy, RuntimeTypes};
use crate::value::Value;
use crate::vm::VM;

struct UnlimitedSpecializationControl;

fn copy_ground_type_to_snapshot_store(
    from: &telos_semantic::TypeStore,
    alt_snapshot: &telos_semantic::SemanticSnapshot,
    to: &mut telos_semantic::TypeStore,
    ty: TypeId,
) -> Option<TypeId> {
    match from.get(ty).clone() {
        TypeData::Never => Some(to.never()),
        TypeData::Unit => Some(to.unit()),
        TypeData::Any => Some(to.any()),
        TypeData::Nominal { declaration } => Some(
            alt_snapshot
                .declarations
                .get(&declaration)
                .map(|info| info.form)
                .unwrap_or_else(|| to.nominal(declaration)),
        ),
        TypeData::ClassObject { declaration } => Some(to.class_object_type(declaration)),
        TypeData::Applied { origin, arguments } => {
            let new_origin = copy_ground_type_to_snapshot_store(from, alt_snapshot, to, origin)?;
            let mut type_args = Vec::with_capacity(arguments.len());
            for arg in arguments.iter() {
                match arg {
                    telos_semantic::types::store::StaticArgument::Term(t) => {
                        type_args.push(copy_ground_type_to_snapshot_store(from, alt_snapshot, to, *t)?);
                    }
                    _ => return None,
                }
            }
            to.apply_type_form(new_origin, &type_args).ok()
        }
        TypeData::Union(members) => {
            let copied: Option<Vec<TypeId>> = members.iter().map(|&m| copy_ground_type_to_snapshot_store(from, alt_snapshot, to, m)).collect();
            Some(to.union(&copied?))
        }
        TypeData::Intersection(members) => {
            let copied: Option<Vec<TypeId>> = members.iter().map(|&m| copy_ground_type_to_snapshot_store(from, alt_snapshot, to, m)).collect();
            Some(to.intersection(&copied?))
        }
        TypeData::AssociatedProjection(proj) => {
            let subject = copy_ground_type_to_snapshot_store(from, alt_snapshot, to, proj.subject)?;
            let args: Vec<TypeId> = proj
                .trait_ref
                .arguments
                .iter()
                .map(|&arg| copy_ground_type_to_snapshot_store(from, alt_snapshot, to, arg))
                .collect::<Option<_>>()?;
            Some(to.associated_projection(subject, TraitRef::new(proj.trait_ref.declaration.clone(), args), proj.requirement.clone()))
        }
        _ => None,
    }
}

/// Prefer the exact callable definition over a pool snapshot that only carries
/// its public signature. The metadata-only path remains available when no
/// installed snapshot contains either product.
fn callable_semantic_snapshot<'a>(
    registry: &'a RuntimeTypingRegistry,
    pool: crate::typing::handle::MetadataPoolId,
    callable: Option<&CallableId>,
) -> Option<&'a std::sync::Arc<SemanticSnapshot>> {
    let callable = callable?;
    let preferred = registry.snapshot_for_pool(pool);
    preferred
        .filter(|s| s.callable_definitions.contains_key(callable))
        .or_else(|| registry.semantic_snapshots().find(|s| s.callable_definitions.contains_key(callable)))
        .or_else(|| preferred.filter(|s| s.callable_signatures.get(callable).is_some()))
        .or_else(|| registry.semantic_snapshots().find(|s| s.callable_signatures.get(callable).is_some()))
}

impl SpecializationControl for UnlimitedSpecializationControl {
    fn is_cancelled(&self) -> bool {
        false
    }

    fn charge_step(&self) -> Result<(), BudgetReport> {
        Ok(())
    }
}

/// Returns the runtime receiver type of `value`, preserving class objects as
/// nominal declaration types rather than dereferencing them to metaclasses.
pub(crate) fn value_receiver_runtime_type(vm: &mut VM, value: Value) -> RuntimeTypeRef {
    let unwrapped = vm.unwrap_existential(value);
    if let Some(obj) = unwrapped.as_obj()
        && vm.heap.as_class(obj).is_some()
        && vm.typing_registry.declaration_for_nominal(obj).is_some()
    {
        return inspect::nominal_overlay(&mut vm.runtime_typing_context, obj);
    }
    // Sum specializations retain the enclosing applied type, while the
    // runtime case descriptor independently proves which exact case inhabits
    // it. Keep both when specializing a selected case-owned callable.
    if let Some(case) = vm.runtime_variant_of(unwrapped).and_then(|id| vm.adt_registry.variant_descriptor(id)).cloned()
        && let Some(sum) = vm.adt_registry.enum_descriptor(case.enum_id)
        && let Some(owner) = vm
            .typing_registry
            .declaration_identity(&case.semantic_id.owner.module, &case.semantic_id.owner.name)
            .or_else(|| vm.typing_registry.declaration_for_nominal(sum.root_class))
            .cloned()
    {
        let enum_type = vm
            .runtime_sum_specialization_of(unwrapped)
            .and_then(|id| vm.adt_registry.specialization(id))
            .filter(|spec| spec.enum_id == case.enum_id)
            .map(|spec| spec.exact_type)
            .unwrap_or_else(|| inspect::nominal_overlay(&mut vm.runtime_typing_context, sum.root_class));
        let variant = telos_type_meta::identity::StableVariantRef {
            owner,
            selector: case.semantic_id.selector.encode().into(),
        };
        return vm
            .runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::ExactCase { variant, enum_type });
    }
    crate::typing::reify::runtime_type_of_value(vm, unwrapped)
}

/// Returns the runtime type corresponding to a `Behavior` (`ClassId` or its
/// metaclass), if it corresponds to a declared nominal class.
pub(crate) fn class_behavior_runtime_type(vm: &mut VM, behavior: ClassId) -> Option<RuntimeTypeRef> {
    if vm.typing_registry.declaration_for_nominal(behavior).is_some() {
        return Some(inspect::nominal_overlay(&mut vm.runtime_typing_context, behavior));
    }
    let owner = vm
        .typing_registry
        .pools()
        .iter()
        .flat_map(|loaded| loaded.bundle.declarations.iter())
        .filter_map(|record| vm.typing_registry.resolve_nominal(&record.declaration))
        .find(|&class_id| vm.heap.class(class_id).class == behavior)?;
    Some(inspect::nominal_overlay(&mut vm.runtime_typing_context, owner))
}

/// Reduces a non-`CallKey` trait associated-type projection using certified
/// conformance and trait-surface authority from loaded semantic snapshots.
pub(crate) fn reduce_associated_projection_runtime(
    subject: RuntimeTypeRef,
    trait_declaration: &StableDeclarationRef,
    trait_arguments: &[RuntimeTypeRef],
    requirement: &StableAssociatedTypeRequirementRef,
    context: &mut TypingContextData,
    registry: &RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    let snapshot = registry
        .artifact_receiver_authority()
        .map(|authority| authority.composed_snapshot())
        .or_else(|| registry.semantic_snapshots().next())?
        .clone();
    let mut overlay = context.overlay.type_transaction();
    let reduced_id_opt = {
        let mut adapter = RuntimeTypes::from_snapshot(context, registry, Some(snapshot.as_ref()));
        let subject_id = adapter.ty(subject)?;
        let trait_decl_id = adapter.declaration(trait_declaration)?;
        let trait_arg_ids = trait_arguments.iter().map(|&arg| adapter.ty(arg)).collect::<Option<Vec<_>>>()?;
        let trait_ref = TraitRef::new(trait_decl_id, trait_arg_ids);
        let req_id = adapter.associated_type_requirement(requirement)?;
        let proj = adapter.store.associated_projection(subject_id, trait_ref, req_id);
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        let mut norm_ctx = ProjectionNormalizationContext::new(
            ProjectionNormalizationMode::Exact {
                conformance_index: &snapshot.conformance_index,
                witness_plans: &snapshot.conformance_witness_plans,
                trait_surfaces: &snapshot.trait_surfaces,
                derived_rules: Some(&snapshot.derived_conformance_rules),
                declarations: &snapshot.declarations,
                hierarchy: snapshot.hierarchy.as_ref(),
            },
            &mut budget,
            &cancel,
        );
        match normalize_type(&mut adapter.store, proj, &mut norm_ctx) {
            ProjectionNormalizationResult::Normalized(reduced) => adapter.to_runtime_type_ref(&mut overlay, reduced),
            _ => None,
        }
    };
    if reduced_id_opt.is_some() {
        let delta = overlay.finish();
        context.overlay.commit_type_delta(delta);
    }
    reduced_id_opt
}

/// Checks a ground trait conformance constraint against published semantic
/// snapshots. Returns `None` when the subject/trait remain symbolic or no
/// snapshot authority is loaded, `Some(true)` when proven, and `Some(false)`
/// when refuted/missing.
pub(crate) fn check_runtime_conformance_constraint(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    _heap: &Heap,
    subject: RuntimeTypeRef,
    trait_declaration: &StableDeclarationRef,
    trait_arguments: &[RuntimeTypeRef],
) -> Option<bool> {
    let mut refuted = false;
    for snapshot in conformance_authorities(registry) {
        let mut adapter = RuntimeTypes::from_snapshot(context, registry, Some(snapshot.as_ref()));
        let (Some(subject_id), Some(trait_decl_id), Some(trait_arg_ids)) = (
            adapter.ty(subject),
            adapter.declaration(trait_declaration),
            trait_arguments.iter().map(|&arg| adapter.ty(arg)).collect::<Option<Vec<_>>>(),
        ) else {
            continue;
        };
        if contains_unresolved_terms(&adapter.store, subject_id) || trait_arg_ids.iter().any(|&arg| contains_unresolved_terms(&adapter.store, arg)) {
            continue;
        }
        match runtime_conformance_proof(&snapshot, &mut adapter.store, subject_id, TraitRef::new(trait_decl_id, trait_arg_ids)) {
            GenericObligationProof::Conformance(GenericConformanceProof::Proven(_)) => return Some(true),
            GenericObligationProof::Conformance(GenericConformanceProof::Missing) => refuted = true,
            _ => {}
        }
    }
    refuted.then_some(false)
}

/// Snapshots that can decide a runtime conformance question, in search order.
/// A composed artifact snapshot covers every loaded module on its own.
fn conformance_authorities(registry: &RuntimeTypingRegistry) -> Vec<std::sync::Arc<SemanticSnapshot>> {
    match registry.artifact_receiver_authority() {
        Some(authority) => vec![authority.composed_snapshot().clone()],
        None => registry.semantic_snapshots().cloned().collect(),
    }
}

/// Whether `value` is a class object. Its reified type is its own nominal
/// type, which describes its instances and says nothing about the class.
pub(crate) fn is_class_object(vm: &VM, value: Value) -> bool {
    value.as_obj().is_some_and(|object| vm.heap.as_class(object).is_some())
}

/// Whether `value` cannot conform to any trait, whatever its reified type says.
/// A generated proxy answers for its promised surface only: it is not an
/// instance of the target and has none of the target's conformances.
pub(crate) fn lacks_nominal_conformance(vm: &VM, value: Value) -> bool {
    is_class_object(vm, value) || vm.generated_proxy_source_surface(value).is_some()
}

fn contains_unresolved_terms(store: &TypeStore, ty: TypeId) -> bool {
    store.contains_any_type_parameter(ty)
        || matches!(
            store.get(ty),
            TypeData::SelfType(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)
        )
}

#[derive(Clone, Debug)]
pub(crate) struct SpecializedCallableEnvironment {
    pub(crate) type_environment: RuntimeTypeEnvironmentId,
    pub(crate) type_env: RuntimeTypeEnvironment,
}

/// Computes the specialized [`RuntimeTypeEnvironment`] for `method` given an
/// optional `receiver_type` (covering direct generic classes, inherited
/// specialized ancestors, nested generic holders, `TraitDefault` owners,
/// covering/conditional inherent impls, and `Self`) and optional fixed
/// callable-level generic arguments.
pub(crate) fn specialize_callable_environment(
    vm: &mut VM,
    method: ObjRef,
    receiver_type: Option<RuntimeTypeRef>,
    callable_generics: &[RuntimeTypeRef],
    bind_callable_generics: bool,
    context_label: &str,
) -> PhResult<SpecializedCallableEnvironment> {
    let leaf = vm.resolve_inherited_alias_leaf(method, "inherited alias method has no delegate")?;
    vm.ensure_method_semantics(leaf)?;
    let Some(callable_ref) = vm.typing_registry.method_semantics.get(leaf) else {
        if bind_callable_generics && !callable_generics.is_empty() {
            return Err(RuntimeError::Message(format!(
                "{context_label}: monomorphic method without semantic metadata cannot accept fixed type arguments"
            ))
            .into());
        }
        return Ok(SpecializedCallableEnvironment {
            type_environment: RuntimeTypeEnvironmentId::EMPTY,
            type_env: RuntimeTypeEnvironment::new(Vec::new()),
        });
    };
    specialize_callable_ref_environment(
        vm,
        callable_ref.pool,
        callable_ref.record,
        receiver_type,
        callable_generics,
        bind_callable_generics,
        context_label,
    )
}

/// Computes the specialized [`RuntimeTypeEnvironment`] directly from a
/// callable metadata handle `(pool, record)` without requiring an executable
/// method object (used by signature descriptor reflection as well as dispatch).
pub(crate) fn specialize_callable_ref_environment(
    vm: &mut VM,
    pool: crate::typing::handle::MetadataPoolId,
    record_id: telos_type_meta::declaration::CallableRecordId,
    receiver_type: Option<RuntimeTypeRef>,
    callable_generics: &[RuntimeTypeRef],
    bind_callable_generics: bool,
    context_label: &str,
) -> PhResult<SpecializedCallableEnvironment> {
    let specialization_key = crate::typing::registry::RuntimeCallableSpecializationKey {
        pool,
        record: record_id,
        receiver: receiver_type,
        callable_generics: callable_generics.into(),
        bind_callable_generics,
    };
    crate::perf_counter!(telos_observability::PerfCounter::RuntimeSpecializationRequests, 1);

    if let Some(type_environment) = vm.typing_registry.callable_specialization_with_heap(&specialization_key, &vm.heap) {
        let type_env = vm
            .runtime_type_environments
            .get(type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: cached type environment is unavailable")))?;
        crate::perf_counter!(telos_observability::PerfCounter::RuntimeSpecializationCacheHits, 1);
        return Ok(SpecializedCallableEnvironment { type_environment, type_env });
    }
    crate::perf_counter!(telos_observability::PerfCounter::RuntimeSpecializationCacheMisses, 1);

    let (record, callable_params) = {
        let loaded = vm
            .typing_registry
            .get_pool(pool)
            .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: callable metadata pool is missing")))?;
        let record = loaded
            .bundle
            .callables
            .get(record_id.0 as usize)
            .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: callable metadata record is missing")))?
            .clone();
        let params = record
            .generic_signature
            .and_then(|sig_id| loaded.bundle.generic_signatures.get(sig_id.0 as usize))
            .map(|sig| sig.parameters.clone())
            .unwrap_or_default();
        (record, params)
    };

    let mut stable_bindings: Vec<(StableTypeParameterRef, RuntimeTypeRef)> = Vec::new();
    let mut stable_value_bindings: Vec<(StableTypeParameterRef, RuntimeStaticValueRef)> = Vec::new();
    if bind_callable_generics {
        if callable_params.len() != callable_generics.len() {
            return Err(RuntimeError::Message(format!("{context_label}: fixed type arguments do not match the selected arm binder")).into());
        }
        stable_bindings.extend(callable_params.iter().cloned().zip(callable_generics.iter().copied()));
    }

    let mut self_type_binding = receiver_type;
    let mut specialization_edges = Vec::new();

    // A non-generic nominal owner with no conditional inherent context has no
    // owner parameters or trait evidence to solve. Bypass whole-world
    // type-store/hierarchy reconstruction only when the actual receiver is also
    // proven to be an exact monomorphic nominal type; otherwise route through
    // full specialization so unsaturated generic subclasses cannot ground Self.
    if let Some(recv_ty) = receiver_type
        && callable_params.is_empty()
        && callable_generics.is_empty()
        && matches!(&record.callable.owner, StableCallableOwnerRef::Declaration(owner) if !owner.is_synthetic_module_owner())
        && !monomorphic_declaration_owner_needs_runtime_specialization(vm, pool, &record)
        && receiver_is_proven_monomorphic_exact(vm, pool, recv_ty)
    {
        let type_env = RuntimeTypeEnvironment::new(stable_bindings).with_self_type(Some(recv_ty));
        let type_environment = vm.runtime_type_environments.intern(type_env.clone());
        vm.typing_registry.cache_callable_specialization(specialization_key, type_environment);
        return Ok(SpecializedCallableEnvironment { type_environment, type_env });
    }

    if let Some(recv_ty) = receiver_type {
        let owner_decl_ref = match &record.callable.owner {
            StableCallableOwnerRef::Declaration(decl) if !decl.is_synthetic_module_owner() => Some(decl.clone()),
            StableCallableOwnerRef::Variant(var) => Some(var.owner.clone()),
            _ => None,
        };

        let callable_identity = RuntimeTypes::callable_identity(&vm.typing_registry, &record.callable);
        let snapshot_opt = callable_semantic_snapshot(&vm.typing_registry, pool, callable_identity.as_ref()).cloned();

        let artifact_authority = vm.typing_registry.artifact_receiver_authority();
        let mut overlay = vm.runtime_typing_context.overlay.type_transaction();
        let owner_result: PhResult<(
            Vec<(StableTypeParameterRef, RuntimeTypeRef)>,
            Vec<(StableTypeParameterRef, RuntimeStaticValueRef)>,
            Option<RuntimeTypeRef>,
        )> = {
            let metadata = snapshot_opt
                .is_none()
                .then(|| RuntimeMetadataHierarchy::get(&vm.runtime_typing_context, &vm.typing_registry));
            let adapter_snapshot = artifact_authority.map(|authority| authority.anchor.as_ref()).or(snapshot_opt.as_deref());
            let mut adapter = match metadata {
                Some(baseline) => RuntimeTypes::from_metadata_hierarchy(&vm.runtime_typing_context, &vm.typing_registry, baseline),
                None => RuntimeTypes::from_snapshot_for_specialization(&vm.runtime_typing_context, &vm.typing_registry, adapter_snapshot),
            };
            if let Some(owner) = owner_decl_ref.as_ref() {
                let owner_param_snapshot = artifact_authority
                    .and_then(|authority| {
                        let decl_id = RuntimeTypes::declaration_identity(&vm.typing_registry, owner)?;
                        authority.snapshot_for_module(&decl_id.module)
                    })
                    .or(snapshot_opt.as_deref());
                adapter
                    .intern_declaration_parameters(owner, owner_param_snapshot)
                    .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: owner generic parameter metadata is unavailable")))?;
            }
            // Snapshot hierarchy and store are one retained semantic world.
            // Metadata-only queries combine cached templates with live edges.
            let metadata_view = metadata.map(|baseline| RuntimeHierarchyView {
                metadata: &baseline.hierarchy,
                declarations: &baseline.declarations,
                registry: &vm.typing_registry,
                heap: &vm.heap,
                queried_edges: std::cell::RefCell::new(Vec::new()),
            });
            let hierarchy: &dyn telos_semantic::types::relation::TypeHierarchy = if let Some(authority) = artifact_authority {
                authority
            } else if let Some(snapshot) = snapshot_opt.as_ref() {
                snapshot.hierarchy.as_ref()
            } else {
                metadata_view.as_ref().expect("metadata hierarchy exists without snapshot")
            };

            let recv_id = adapter.ty(recv_ty);
            let mut extra_bindings: Vec<(StableTypeParameterRef, RuntimeTypeRef)> = Vec::new();
            let mut extra_value_bindings: Vec<(StableTypeParameterRef, RuntimeStaticValueRef)> = Vec::new();
            let mut type_id_bindings: HashMap<TypeParameterId, TypeId> = HashMap::new();
            let mut value_id_bindings = HashMap::new();

            if let (Some(recv_id), Some(owner_decl_ref)) = (recv_id, owner_decl_ref) {
                let target_decl_id = adapter
                    .declaration(&owner_decl_ref)
                    .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: unknown owner declaration")))?;
                let callable_id = adapter.callable(&record.callable);
                if let StableCallableOwnerRef::Variant(expected) = &record.callable.owner {
                    let actual = match adapter.store.get(recv_id) {
                        TypeData::ExactCase { variant, .. } => Some(adapter.store.variant_identity(*variant)),
                        _ => None,
                    };
                    if actual != adapter.variant(expected).as_ref() || actual.is_none() {
                        return Err(RuntimeError::Message(format!("{context_label}: receiver does not establish the exact variant owner")).into());
                    }
                }

                let owner_snapshot = match artifact_authority {
                    Some(authority) => authority.snapshot_for_module(&target_decl_id.module),
                    None => snapshot_opt.as_deref(),
                };
                let is_trait_owner =
                    owner_snapshot.is_some_and(|s| s.trait_surfaces.contains(&target_decl_id)) && record.callable.side == StableDispatchSide::Instance;

                let mut specialized_form_for_impl = recv_id;

                if is_trait_owner {
                    let trait_snapshot = artifact_authority
                        .map(|authority| authority.composed_snapshot().as_ref())
                        .or(snapshot_opt.as_deref());
                    if let Some(snapshot) = trait_snapshot {
                        if !snapshot.trait_surfaces.contains(&target_decl_id) {
                            return Err(RuntimeError::Message(format!(
                                "{context_label}: composed trait authority is unavailable for `{}`",
                                target_decl_id.name
                            ))
                            .into());
                        }
                        if let Err(primary_err) =
                            specialize_trait_owner_bindings(snapshot, &mut adapter.store, recv_id, &target_decl_id, &mut type_id_bindings, context_label)
                        {
                            let mut resolved_in_loaded_snapshot = false;
                            for alt_snapshot in vm.typing_registry.semantic_snapshots() {
                                let mut alt_adapter = RuntimeTypes::from_snapshot_for_specialization(
                                    &vm.runtime_typing_context,
                                    &vm.typing_registry,
                                    Some(alt_snapshot.as_ref()),
                                );
                                let Some(alt_target_decl_id) = alt_adapter.declaration(&owner_decl_ref) else {
                                    continue;
                                };
                                if !alt_snapshot.trait_surfaces.contains(&alt_target_decl_id) {
                                    continue;
                                }
                                let Some(alt_recv_id) = alt_adapter.ty(recv_ty) else {
                                    continue;
                                };
                                let mut alt_bindings = HashMap::new();
                                if specialize_trait_owner_bindings(
                                    alt_snapshot.as_ref(),
                                    &mut alt_adapter.store,
                                    alt_recv_id,
                                    &alt_target_decl_id,
                                    &mut alt_bindings,
                                    context_label,
                                )
                                .is_ok()
                                    && alt_bindings.is_empty()
                                {
                                    resolved_in_loaded_snapshot = true;
                                    break;
                                }
                            }
                            if !resolved_in_loaded_snapshot {
                                return Err(primary_err);
                            }
                        }
                    }
                } else {
                    let effective_recv_id = if matches!(adapter.store.get(recv_id), TypeData::Callable { .. }) {
                        vm.typing_registry
                            .declaration_for_nominal(vm.universe.classes.closure_class)
                            .and_then(|decl| adapter.declaration(decl))
                            .map(|decl_id| adapter.store.nominal(decl_id))
                            .unwrap_or(recv_id)
                    } else {
                        recv_id
                    };
                    let mut fallback_edges: Vec<(crate::heap::ClassId, Option<crate::heap::ClassId>)> = Vec::new();
                    match specialize_receiver_to_owner(
                        &mut adapter.store,
                        hierarchy,
                        effective_recv_id,
                        &target_decl_id,
                        &UnlimitedSpecializationControl,
                    ) {
                        Ok(spec) => {
                            if let Some(last_step) = spec.path.last() {
                                specialized_form_for_impl = last_step.specialized_form;
                            }
                            for (&param_id, &ty_id) in spec.environment.bindings.iter() {
                                if matches!(adapter.store.get(ty_id), TypeData::Parameter(p) if *p == param_id) {
                                    continue;
                                }
                                type_id_bindings.insert(param_id, ty_id);
                            }
                            for (&param_id, &value_id) in spec.environment.value_bindings.iter() {
                                value_id_bindings.insert(param_id, value_id);
                            }
                        }
                        Err(ReceiverSpecializationFailure::TargetNotReachable) if artifact_authority.is_none() && snapshot_opt.is_some() => {
                            // A downstream project class (e.g. a user subclass of a Universe
                            // generic base such as `Cursor<T>`) lives in a newer metadata pool
                            // than the callee's own snapshot (`snapshot_opt`). Consult the
                            // cross-pool `RuntimeMetadataHierarchy` + live heap view so
                            // cross-package superclass chains specialize canonically while
                            // retaining cache invalidation edges and fail-closed rejection.
                            let baseline = RuntimeMetadataHierarchy::get(&vm.runtime_typing_context, &vm.typing_registry);
                            let mut meta_adapter = RuntimeTypes::from_metadata_hierarchy(&vm.runtime_typing_context, &vm.typing_registry, baseline);
                            meta_adapter
                                .intern_declaration_parameters(&owner_decl_ref, None)
                                .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: owner generic parameter metadata is unavailable")))?;
                            let meta_view = RuntimeHierarchyView {
                                metadata: &baseline.hierarchy,
                                declarations: &baseline.declarations,
                                registry: &vm.typing_registry,
                                heap: &vm.heap,
                                queried_edges: std::cell::RefCell::new(Vec::new()),
                            };
                            let meta_recv_raw = meta_adapter.ty(recv_ty);
                            let meta_effective_recv = meta_recv_raw.map(|id| {
                                if matches!(meta_adapter.store.get(id), TypeData::Callable { .. }) {
                                    vm.typing_registry
                                        .declaration_for_nominal(vm.universe.classes.closure_class)
                                        .and_then(|decl| meta_adapter.declaration(decl))
                                        .map(|decl_id| meta_adapter.store.nominal(decl_id))
                                        .unwrap_or(id)
                                } else {
                                    id
                                }
                            });
                            let meta_target = meta_adapter.declaration(&owner_decl_ref);
                            let fallback_result = match (meta_effective_recv, meta_target) {
                                (Some(m_recv), Some(m_target)) => {
                                    specialize_receiver_to_owner(&mut meta_adapter.store, &meta_view, m_recv, &m_target, &UnlimitedSpecializationControl)
                                }
                                _ => Err(ReceiverSpecializationFailure::TargetNotReachable),
                            };
                            fallback_edges = meta_view.queried_edges.into_inner();
                            match fallback_result {
                                Ok(spec) => {
                                    if let Some(last_step) = spec.path.last()
                                        && let Some(form_ref) = meta_adapter.to_runtime_type_ref(&mut overlay, last_step.specialized_form)
                                        && let Some(adapted_form) = adapter.ty(form_ref)
                                    {
                                        specialized_form_for_impl = adapted_form;
                                    }
                                    for (&meta_param_id, &meta_ty_id) in spec.environment.bindings.iter() {
                                        if matches!(meta_adapter.store.get(meta_ty_id), TypeData::Parameter(p) if *p == meta_param_id) {
                                            continue;
                                        }
                                        let meta_param = meta_adapter.store.type_parameter(meta_param_id);
                                        let Some(target_param_id) = adapter.store.find_type_parameter_id(&meta_param.owner, meta_param.index) else {
                                            continue;
                                        };
                                        let Some(ty_ref) = meta_adapter.to_runtime_type_ref(&mut overlay, meta_ty_id) else {
                                            return Err(RuntimeError::Internal(format!(
                                                "{context_label}: cross-pool specialized owner parameter cannot be projected to a runtime type"
                                            ))
                                            .into());
                                        };
                                        let Some(adapted_ty) = adapter.ty(ty_ref) else {
                                            return Err(RuntimeError::Internal(format!(
                                                "{context_label}: cross-pool specialized owner parameter cannot be re-interned"
                                            ))
                                            .into());
                                        };
                                        type_id_bindings.insert(target_param_id, adapted_ty);
                                    }
                                    for (&meta_param_id, &meta_val_id) in spec.environment.value_bindings.iter() {
                                        if let Some(param_ref) = meta_adapter.stable_parameter(meta_param_id)
                                            && let Some((val_pool, val_node)) = meta_adapter.runtime_static_value_ref(meta_val_id)
                                        {
                                            extra_value_bindings.push((
                                                param_ref,
                                                RuntimeStaticValueRef {
                                                    pool: val_pool,
                                                    node: val_node,
                                                },
                                            ));
                                        }
                                    }
                                }
                                Err(reason @ (ReceiverSpecializationFailure::TargetNotReachable | ReceiverSpecializationFailure::UnsupportedReceiver)) => {
                                    return Err(RuntimeError::Message(format!(
                                        "{context_label}: receiver type does not apply to declaration owner `{}` (receiver: {}; form: {:?}; target: {:?}; reason: {reason:?})",
                                        owner_decl_ref.path.join("."), adapter.store.format_type(effective_recv_id), adapter.store.get(effective_recv_id), target_decl_id,
                                    ))
                                    .into());
                                }
                                Err(other) => {
                                    return Err(RuntimeError::Internal(format!("{context_label}: receiver owner specialization failed: {other:?}")).into());
                                }
                            }
                        }
                        Err(reason @ (ReceiverSpecializationFailure::TargetNotReachable | ReceiverSpecializationFailure::UnsupportedReceiver)) => {
                            return Err(RuntimeError::Message(format!(
                                "{context_label}: receiver type does not apply to declaration owner `{}` (receiver: {}; form: {:?}; target: {:?}; reason: {reason:?})",
                                owner_decl_ref.path.join("."), adapter.store.format_type(effective_recv_id), adapter.store.get(effective_recv_id), target_decl_id,
                            ))
                            .into());
                        }
                        Err(other) => {
                            return Err(RuntimeError::Internal(format!("{context_label}: receiver owner specialization failed: {other:?}")).into());
                        }
                    }
                    if !fallback_edges.is_empty() {
                        specialization_edges.extend(fallback_edges);
                    }

                    // Propagate inherited/specialized bindings into inherent impl bodies
                    // (covering impls map declaration <-> impl parameters; conditional/specialized
                    // inherent impls match against `source_target_head` and bind impl parameters).
                    if let Some(callable_id) = callable_id.as_ref()
                        && let Some(snapshot) = match artifact_authority {
                            Some(authority) => authority.snapshot_for_module(callable_id.module()),
                            None => snapshot_opt.as_deref(),
                        }
                        && let Some(definition) = snapshot.callable_definitions.get(callable_id)
                        && matches!(definition.origin, CallableDefinitionOrigin::InherentImpl(_))
                        && definition.inherent_body_context.is_none()
                    {
                        return Err(RuntimeError::Internal(format!("{context_label}: inherent callable body context is unavailable")).into());
                    }
                    if let Some(callable_id) = callable_id.as_ref()
                        && let Some(snapshot) = match artifact_authority {
                            Some(authority) => authority.snapshot_for_module(callable_id.module()),
                            None => snapshot_opt.as_deref(),
                        }
                        && let Some(def) = snapshot.callable_definitions.get(callable_id)
                        && let Some(ctx) = &def.inherent_body_context
                    {
                        if let Some(covering) = &ctx.covering {
                            for (&impl_param, &decl_param) in &covering.impl_to_decl {
                                let declaration_parameter = adapter.store.type_parameter(decl_param);
                                let published = snapshot
                                    .declarations
                                    .generic_signature(&target_decl_id)
                                    .and_then(|signature| signature.parameters.get(declaration_parameter.index as usize))
                                    .copied();
                                if declaration_parameter.owner != TypeParameterOwner::Declaration(target_decl_id.clone())
                                    || published != Some(decl_param)
                                    || adapter.store.find_type_parameter_id(&declaration_parameter.owner, declaration_parameter.index) != Some(decl_param)
                                {
                                    return Err(RuntimeError::Internal(format!(
                                        "{context_label}: covering impl declaration parameter disagrees with snapshot authority"
                                    ))
                                    .into());
                                }
                                if let Some(&bound) = type_id_bindings.get(&decl_param) {
                                    type_id_bindings.insert(impl_param, bound);
                                }
                                if let Some(&bound) = value_id_bindings.get(&decl_param) {
                                    value_id_bindings.insert(impl_param, bound);
                                }
                            }
                        } else if let CallableDefinitionOrigin::InherentImpl(source_impl) = &def.origin {
                            let is_bare_class_receiver = record.callable.side == StableDispatchSide::Class
                                && matches!(
                                    adapter.store.get(specialized_form_for_impl),
                                    TypeData::Nominal { declaration } | TypeData::ClassObject { declaration }
                                        if adapter.store.nominal_origin_declaration(ctx.source_target_head) == Some(declaration)
                                );
                            let effective_domain_head = match adapter.store.get(ctx.source_target_head) {
                                TypeData::ExactCase { enum_type, .. } => *enum_type,
                                _ => ctx.source_target_head,
                            };
                            let mut matched = HashMap::new();
                            if !is_bare_class_receiver
                                && !match_inherent_impl_owner_head(
                                    &mut adapter.store,
                                    effective_domain_head,
                                    specialized_form_for_impl,
                                    source_impl,
                                    &mut matched,
                                )
                            {
                                return Err(RuntimeError::Message(format!(
                                    "{context_label}: receiver specialization does not satisfy conditional inherent impl head"
                                ))
                                .into());
                            }
                            for (param_id, binding) in matched {
                                if matches!(adapter.store.get(binding), TypeData::Parameter(p) if *p == param_id) {
                                    continue;
                                }
                                // Inherent-head matching represents a value-classified
                                // argument as `TypeData::Exact(value)`. Preserve that
                                // category at the runtime boundary instead of projecting
                                // it through the ordinary type lane.
                                if adapter.store.type_parameter(param_id).value_classifier.is_some()
                                    && let TypeData::Exact(value) = adapter.store.get(binding)
                                {
                                    value_id_bindings.insert(param_id, *value);
                                } else {
                                    type_id_bindings.insert(param_id, binding);
                                }
                            }
                        }
                    }
                }

                for (param_id, ty_id) in type_id_bindings {
                    let param_ref = adapter
                        .stable_parameter(param_id)
                        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: type-bound owner parameter has no stable identity")))?;
                    let mut resolved_alt_ty_ref: Option<RuntimeTypeRef> = None;
                    let normalized_ty_id = if matches!(adapter.store.get(ty_id), TypeData::AssociatedProjection(_)) {
                        let norm_snapshot = artifact_authority
                            .map(|authority| authority.composed_snapshot().as_ref())
                            .or(snapshot_opt.as_deref());
                        let reduced_in_primary = if let Some(snapshot) = norm_snapshot {
                            let mut budget = QueryBudget::default();
                            let cancel = CancellationToken::new();
                            let mut norm_ctx = ProjectionNormalizationContext::new(
                                ProjectionNormalizationMode::Exact {
                                    conformance_index: &snapshot.conformance_index,
                                    witness_plans: &snapshot.conformance_witness_plans,
                                    trait_surfaces: &snapshot.trait_surfaces,
                                    derived_rules: Some(&snapshot.derived_conformance_rules),
                                    declarations: &snapshot.declarations,
                                    hierarchy: snapshot.hierarchy.as_ref(),
                                },
                                &mut budget,
                                &cancel,
                            );
                            match normalize_type(&mut adapter.store, ty_id, &mut norm_ctx) {
                                ProjectionNormalizationResult::Normalized(reduced) => reduced,
                                _ => ty_id,
                            }
                        } else {
                            ty_id
                        };
                        if matches!(adapter.store.get(reduced_in_primary), TypeData::AssociatedProjection(_)) && artifact_authority.is_none() {
                            for alt_snapshot in vm.typing_registry.semantic_snapshots() {
                                let mut alt_adapter = RuntimeTypes::from_snapshot_for_specialization(
                                    &vm.runtime_typing_context,
                                    &vm.typing_registry,
                                    Some(alt_snapshot.as_ref()),
                                );
                                let Some(alt_ty) = copy_ground_type_to_snapshot_store(&adapter.store, alt_snapshot, &mut alt_adapter.store, reduced_in_primary)
                                else {
                                    continue;
                                };
                                let mut budget = QueryBudget::default();
                                let cancel = CancellationToken::new();
                                let mut norm_ctx = ProjectionNormalizationContext::new(
                                    ProjectionNormalizationMode::Exact {
                                        conformance_index: &alt_snapshot.conformance_index,
                                        witness_plans: &alt_snapshot.conformance_witness_plans,
                                        trait_surfaces: &alt_snapshot.trait_surfaces,
                                        derived_rules: Some(&alt_snapshot.derived_conformance_rules),
                                        declarations: &alt_snapshot.declarations,
                                        hierarchy: alt_snapshot.hierarchy.as_ref(),
                                    },
                                    &mut budget,
                                    &cancel,
                                );
                                if let ProjectionNormalizationResult::Normalized(reduced) = normalize_type(&mut alt_adapter.store, alt_ty, &mut norm_ctx)
                                    && let Some(ty_ref) = alt_adapter.to_runtime_type_ref(&mut overlay, reduced)
                                {
                                    resolved_alt_ty_ref = Some(ty_ref);
                                    break;
                                }
                            }
                        }
                        reduced_in_primary
                    } else {
                        ty_id
                    };
                    let ty_ref = match resolved_alt_ty_ref {
                        Some(ty_ref) => ty_ref,
                        None => adapter.to_runtime_type_ref(&mut overlay, normalized_ty_id).ok_or_else(|| {
                            RuntimeError::Internal(format!(
                                "{context_label}: type-bound owner parameter {param_ref:?} cannot be projected to an exact runtime type"
                            ))
                        })?,
                    };
                    extra_bindings.push((param_ref, ty_ref));
                }
                for (param_id, value_id) in value_id_bindings {
                    let param_ref = adapter
                        .stable_parameter(param_id)
                        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: value-bound owner parameter has no stable identity")))?;
                    let (pool, node) = adapter
                        .runtime_static_value_ref(value_id)
                        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: value-bound owner parameter has no durable runtime value identity")))?;
                    extra_value_bindings.push((param_ref, RuntimeStaticValueRef { pool, node }));
                }
            }

            // Self belongs to the current activation receiver. A receiver
            // that still contains parameters, or a bare nominal/class-object
            // form for a generic declaration, is not an exact applied receiver
            // and therefore cannot ground Self. Use declaration metadata as
            // the authority for genericity rather than temporary TypeStore
            // parameter interning, which is representation-local.
            let receiver_is_unsaturated_generic = recv_id.is_some_and(|id| match adapter.store.get(id) {
                TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => {
                    let snapshot = artifact_authority
                        .and_then(|authority| authority.snapshot_for_module(&declaration.module))
                        .or(snapshot_opt.as_deref());
                    snapshot
                        .filter(|snapshot| snapshot.declarations.get(declaration).is_some())
                        .map(|snapshot| {
                            snapshot
                                .declarations
                                .generic_signature(declaration)
                                .is_some_and(|signature| !signature.parameters.is_empty())
                        })
                        .or_else(|| {
                            let stable = adapter.stable_declaration(declaration)?;
                            let metadata = vm.typing_registry.lookup_declaration_metadata(&stable)?;
                            let bundle = &vm.typing_registry.get_pool(metadata.pool)?.bundle;
                            let record = bundle.declarations.get(metadata.record.0 as usize)?;
                            match record.generic_signature {
                                Some(id) => Some(!bundle.generic_signatures.get(id.0 as usize)?.parameters.is_empty()),
                                None => Some(false),
                            }
                        })
                        .unwrap_or(true)
                }
                _ => false,
            });
            let next_self = match recv_id {
                Some(id) if !adapter.store.contains_any_type_parameter(id) && !receiver_is_unsaturated_generic => Some(recv_ty),
                _ => None,
            };
            // Guarded `impl<I> Trait for I` bodies have no nominal owner.
            // The same derived rule that owns their generic constraints
            // identifies the binder for the exact receiver. Its antecedents
            // are still checked by ordinary conformance resolution.
            if let Some(receiver) = next_self
                && let Some(CallableOwnerId::Conformance(source)) = callable_identity.as_ref().map(|id| &id.owner)
                && let Some(snapshot) = artifact_authority
                    .map(|authority| authority.composed_snapshot().as_ref())
                    .or(snapshot_opt.as_deref())
                && let Some(rule) = snapshot.derived_conformance_rules.iter().find(|rule| &rule.impl_id == source)
            {
                let stable = adapter
                    .stable_parameter(rule.target_parameter)
                    .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: derived impl receiver parameter has no stable identity")))?;
                extra_bindings.push((stable, receiver));
            }
            if let Some(view) = metadata_view {
                specialization_edges = view.queried_edges.into_inner();
            }
            Ok((extra_bindings, extra_value_bindings, next_self))
        };
        let (extra_bindings, extra_value_bindings, next_self) = owner_result?;
        let overlay_delta = overlay.finish();
        if !overlay_delta.is_empty() {
            vm.runtime_typing_context.overlay.commit_type_delta(overlay_delta);
        }
        self_type_binding = next_self;
        for (param_ref, ty_ref) in extra_bindings {
            if !stable_bindings.iter().any(|(existing, _)| existing == &param_ref) {
                stable_bindings.push((param_ref, ty_ref));
            }
        }
        for (param_ref, value_ref) in extra_value_bindings {
            if stable_bindings.iter().any(|(existing, _)| existing == &param_ref) {
                return Err(RuntimeError::Internal(format!("{context_label}: parameter has conflicting type and static-value runtime bindings")).into());
            }
            match stable_value_bindings.iter().find(|(existing, _)| existing == &param_ref) {
                Some((_, existing)) if !crate::typing::identity::equivalent_values(&vm.runtime_typing_context, &vm.typing_registry, *existing, value_ref) => {
                    return Err(RuntimeError::Internal(format!("{context_label}: parameter has conflicting static-value runtime bindings")).into());
                }
                Some(_) => {}
                None => stable_value_bindings.push((param_ref, value_ref)),
            }
        }
    }

    let mut type_env = RuntimeTypeEnvironment::new_with_values(stable_bindings, stable_value_bindings)
        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: runtime parameter has conflicting binding categories")))?;
    if let Some(self_ty) = self_type_binding {
        type_env = type_env.with_self_type(Some(self_ty));
    }
    let type_environment = vm.runtime_type_environments.intern(type_env.clone());
    vm.typing_registry
        .cache_callable_specialization_with_edges(specialization_key, type_environment, specialization_edges.into_boxed_slice());
    Ok(SpecializedCallableEnvironment { type_environment, type_env })
}

/// Preserve the checked receiver-conformance selection for a monomorphic
/// default activation. Nominal inheritance does not establish a new trait
/// conformance: the checked selection can authorize a default on a Base
/// receiver whose dynamic class is Sub, without asserting Sub |= Trait.
/// Re-index only the implicit lexical Self witnesses; other obligations
/// continue through the ordinary specialization and completion path.
pub(crate) fn prepare_selected_monomorphic_trait_default_environment(
    vm: &mut VM,
    method: ObjRef,
    receiver: Value,
    spec: &crate::chunk::ExecutableTraitInvocationSpec,
    type_environment: RuntimeTypeEnvironmentId,
    conformance_environment: RuntimeConformanceEnvironmentId,
) -> PhResult<Option<(RuntimeTypeEnvironmentId, RuntimeConformanceEnvironmentId)>> {
    use crate::chunk::ExecutableTraitSelectionTarget;
    if !spec.selection_is_trait_default {
        return Ok(None);
    }
    let ExecutableTraitSelectionTarget::Callable(selected) = &spec.selection else {
        return Err(RuntimeError::Internal("selected trait default is not a callable".into()).into());
    };
    let leaf = vm.resolve_inherited_alias_leaf(method, "selected trait default alias has no delegate")?;
    vm.ensure_method_semantics(leaf)?;
    let Some(call_ref) = vm.typing_registry.method_semantics.get(leaf) else {
        return Ok(None);
    };
    let actual = vm
        .typing_registry
        .get_pool(call_ref.pool)
        .and_then(|pool| pool.bundle.callables.get(call_ref.record.0 as usize))
        .and_then(|record| RuntimeTypes::callable_identity(&vm.typing_registry, &record.callable));
    if actual.as_ref() != Some(selected) || selected.side != DispatchSide::Instance {
        return Ok(None);
    }
    let Some(owner) = selected.owner.try_declaration() else {
        return Ok(None);
    };
    let Some(snapshot) = callable_semantic_snapshot(&vm.typing_registry, call_ref.pool, Some(selected)).cloned() else {
        return Ok(None);
    };
    let Some(surface) = snapshot.trait_surfaces.get(owner) else {
        return Ok(None);
    };
    let Some(signature) = snapshot.callable_signatures.get(selected) else {
        return Ok(None);
    };
    let nontrivial = |signature: &telos_semantic::types::parameter::GenericSignature| !signature.parameters.is_empty() || !signature.constraints.is_empty();
    if surface.generic_signature.as_ref().is_some_and(nontrivial)
        || signature.generics.as_ref().is_some_and(nontrivial)
        || !surface.associated_types.is_empty()
        || !surface.transitive_supertraits.is_empty()
    {
        return Ok(None);
    }
    let lexical = GenericEvidenceEnvironment::try_for_trait_default(surface, snapshot.store.as_ref(), &snapshot.trait_surfaces)
        .map_err(|error| RuntimeError::Internal(format!("selected default receiver layout: {error:?}")))?;
    let body = crate::modules::semantic_lowering::trait_default_body_evidence_layout(selected, &snapshot)
        .map_err(|error| RuntimeError::Internal(format!("selected default body layout: {error:?}")))?;
    if body.constraints() != lexical.constraints() || body.layout() != lexical.layout() {
        return Ok(None);
    }
    let receiver_ty = value_receiver_runtime_type(vm, receiver);
    if !receiver_is_proven_monomorphic_exact(vm, call_ref.pool, receiver_ty) {
        return Ok(None);
    }
    let projected = vm
        .runtime_conformance_environments
        .get(conformance_environment)
        .ok_or_else(|| RuntimeError::Internal("selected default conformance environment is unavailable".into()))?;
    let mut slots = projected.slots.to_vec();
    let prefix = body.layout().len();
    let mut selected_witnesses = BTreeMap::new();
    for (requirement, _) in surface.iter() {
        let raw = surface
            .requirement_slot(requirement)
            .ok_or_else(|| RuntimeError::Internal("selected default requirement lacks a canonical slot".into()))?;
        let expected = prefix
            .checked_add(raw as usize)
            .and_then(|index| u16::try_from(index).ok())
            .ok_or_else(|| RuntimeError::Internal("selected default requirement slot overflow".into()))?;
        let Some((_, actual)) = spec.requirement_slots.iter().find(|(candidate, _)| candidate == requirement) else {
            return Err(RuntimeError::Internal("selected default is missing a required witness coordinate".into()).into());
        };
        // Other projection forms may use a different prefix (e.g. a
        // specialized checked call). Do not reinterpret that layout.
        if *actual != expected {
            return Ok(None);
        }
        let target = spec
            .requirement_target(requirement)
            .ok_or_else(|| RuntimeError::Internal("selected default requirement has no certified target".into()))?;
        let witness = projected
            .slot(expected)
            .ok_or_else(|| RuntimeError::Internal("selected default requirement witness is absent".into()))?;
        if !witness
            .selection
            .as_ref()
            .is_some_and(|selection| &selection.target == target && selection.selector == requirement.selector)
        {
            return Err(RuntimeError::Internal("selected default requirement witness disagrees with certified target".into()).into());
        }
        selected_witnesses.insert(requirement.clone(), witness);
    }
    for (key, index) in body.layout().slots.iter() {
        let witness = selected_witnesses
            .get(&key.requirement)
            .ok_or_else(|| RuntimeError::Internal("selected default lexical witness is absent".into()))?;
        let index = usize::from(*index);
        if slots.len() <= index {
            slots.resize(index + 1, None);
        }
        if slots[index]
            .as_ref()
            .is_some_and(|existing| existing.method().is_none_or(|slot| slot.selection != witness.selection))
        {
            return Err(RuntimeError::Internal("selected default lexical witness conflicts with projected evidence".into()).into());
        }
        slots[index] = Some(witness.clone().into());
    }
    let projected_types = vm
        .runtime_type_environments
        .get(type_environment)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("selected default type environment is unavailable".into()))?;
    if projected_types
        .self_type
        .is_some_and(|ty| !crate::typing::identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, ty, receiver_ty))
    {
        return Err(RuntimeError::Internal("selected default projected Self conflicts with receiver".into()).into());
    }
    let types = vm.runtime_type_environments.intern(projected_types.with_self_type(Some(receiver_ty)));
    let conformances = vm.runtime_conformance_environments.intern(RuntimeConformanceEnvironment::from_entries(slots));
    Ok(Some((types, conformances)))
}

fn specialize_trait_owner_bindings(
    snapshot: &SemanticSnapshot,
    store: &mut TypeStore,
    recv_id: TypeId,
    trait_decl: &DeclarationId,
    out_bindings: &mut HashMap<TypeParameterId, TypeId>,
    context_label: &str,
) -> PhResult<()> {
    let Some(surface) = snapshot.trait_surfaces.get(trait_decl) else {
        return Ok(());
    };
    let params = surface.generic_signature.as_ref().map(|sig| sig.parameters.as_ref()).unwrap_or(&[]);
    if params.is_empty() {
        let constraint = GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(recv_id),
            trait_ref: TraitRef::new(trait_decl.clone(), Vec::new()),
        };
        let mut proof_ctx = ConformanceProofContext::new(
            None,
            Some(&snapshot.conformance_index),
            Some(&snapshot.conformance_witness_plans),
            Some(&snapshot.trait_surfaces),
            Some(&snapshot.declarations),
            Some(snapshot.hierarchy.as_ref()),
            Some(store),
        )
        .with_derived_rules(Some(&snapshot.derived_conformance_rules));
        if !matches!(
            prove_constraint(&constraint, &TypeSubstitution::new(), &mut proof_ctx),
            GenericObligationProof::Conformance(GenericConformanceProof::Proven(_))
        ) {
            return Err(RuntimeError::Message(format!("{context_label}: receiver does not conform to trait `{}`", trait_decl.name)).into());
        }
        return Ok(());
    }

    // For a generic trait default, find unique concrete trait arguments proven for `recv_id`.
    let mut proven_args: Option<Vec<TypeId>> = None;
    for contribution in snapshot.conformance_index.iter().map(|(_, c)| c) {
        if contribution.trait_ref.declaration != *trait_decl || contribution.generic_signature.is_some() {
            continue;
        }
        let constraint = GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(recv_id),
            trait_ref: contribution.trait_ref.clone(),
        };
        let mut proof_ctx = ConformanceProofContext::new(
            None,
            Some(&snapshot.conformance_index),
            Some(&snapshot.conformance_witness_plans),
            Some(&snapshot.trait_surfaces),
            Some(&snapshot.declarations),
            Some(snapshot.hierarchy.as_ref()),
            Some(store),
        )
        .with_derived_rules(Some(&snapshot.derived_conformance_rules));
        if matches!(
            prove_constraint(&constraint, &TypeSubstitution::new(), &mut proof_ctx),
            GenericObligationProof::Conformance(GenericConformanceProof::Proven(_))
        ) {
            if proven_args.is_some() {
                return Err(RuntimeError::Message(format!(
                    "{context_label}: ambiguous conformance to generic trait `{}` for receiver",
                    trait_decl.name
                ))
                .into());
            }
            proven_args = Some(contribution.trait_ref.arguments.to_vec());
        }
    }
    let Some(args) = proven_args else {
        return Err(RuntimeError::Message(format!(
            "{context_label}: receiver does not satisfy any conformance to generic trait `{}`",
            trait_decl.name
        ))
        .into());
    };
    if args.len() == params.len() {
        for (&param, arg) in params.iter().zip(args) {
            out_bindings.insert(param, arg);
        }
    }
    Ok(())
}

/// Validates declared generic/conformance constraints for `method` under
/// `type_environment` and materializes its [`RuntimeConformanceEnvironmentId`].
///
/// Missing conformance evidence always fails explicitly; witnesses are never
/// fabricated from names or nominal resemblance.
pub(crate) fn resolve_runtime_conformance_environment(
    vm: &mut VM,
    method: ObjRef,
    receiver: Option<Value>,
    type_environment_id: RuntimeTypeEnvironmentId,
    caller_conformance_env_id: RuntimeConformanceEnvironmentId,
    context_label: &str,
) -> PhResult<RuntimeConformanceEnvironmentId> {
    resolve_runtime_conformance_environment_impl(
        vm,
        method,
        receiver,
        type_environment_id,
        RuntimeConformanceEnvironmentId::EMPTY,
        caller_conformance_env_id,
        true,
        context_label,
    )
}

/// Completes callee evidence after receiver and compiler-projected type
/// bindings have been composed. Projected slots are already in the callee
/// coordinate system; caller and receiver slots are distinct proof sources.
pub(crate) fn complete_runtime_conformance_environment(
    vm: &mut VM,
    method: ObjRef,
    receiver: Option<Value>,
    type_environment_id: RuntimeTypeEnvironmentId,
    projected_conformance_env_id: RuntimeConformanceEnvironmentId,
    caller_conformance_env_id: RuntimeConformanceEnvironmentId,
    context_label: &str,
) -> PhResult<RuntimeConformanceEnvironmentId> {
    resolve_runtime_conformance_environment_impl(
        vm,
        method,
        receiver,
        type_environment_id,
        projected_conformance_env_id,
        caller_conformance_env_id,
        false,
        context_label,
    )
}

/// Planned witness slot. Planning borrows the typing world; materialization
/// then mutates the VM.
#[derive(Clone)]
enum SlotNode {
    Ready(RuntimeConformanceEntry),
    Materialize {
        callable: CallableId,
        selector: telos_common::selector::Selector,
        type_bindings: Vec<(StableTypeParameterRef, RuntimeTypeRef)>,
        nested_slots: Vec<(u16, SlotNode)>,
    },
}

#[allow(clippy::too_many_arguments)]
fn build_slot_node<S: RuntimeTypeOverlaySink>(
    adapter: &RuntimeTypes<'_>,
    snapshot: &SemanticSnapshot,
    overlay: &mut S,
    evidence: &GenericConformanceEvidence,
    key: &GenericEvidenceSlotKey,
    caller_conformance_slots: &[Option<RuntimeConformanceEntry>],
    receiver_evidence_slots: &[Option<RuntimeConformanceEntry>],
    populate_trait_default_nested: bool,
    context_label: &str,
) -> PhResult<SlotNode> {
    let (selection, bindings) = match evidence {
        GenericConformanceEvidence::Exact(exact) => (exact.requirements.get(&key.requirement), &exact.impl_environment.bindings),
        GenericConformanceEvidence::Derived(derived) => (derived.requirements().get(&key.requirement), derived.impl_bindings.bindings()),
        GenericConformanceEvidence::Assumed(assumed) => {
            if matches!(assumed.origin, telos_semantic::generic_evidence::AssumedConformanceOrigin::Packed) && assumed.key.is_packed_self(&adapter.store) {
                let spec = crate::modules::semantic_lowering::packed_requirement(snapshot, &assumed.key.trait_ref, &key.requirement)
                    .map_err(|error| RuntimeError::Internal(format!("{context_label}: invalid packed requirement: {error}")))?;
                return Ok(SlotNode::Ready(RuntimeConformanceEntry::Packed(std::sync::Arc::new(spec))));
            }
            if !assumed.has_direct_runtime_authority() {
                return Err(RuntimeError::Message(format!("{context_label}: assumed conformance lacks direct runtime transport authority")).into());
            }
            // Assumed conformance can only reuse a pre-existing polymorphic slot from enclosing caller or constructor.
            if let Some(slot) = caller_conformance_slots.iter().chain(receiver_evidence_slots.iter()).flatten().next() {
                return Ok(SlotNode::Ready(slot.clone()));
            }
            return Err(RuntimeError::Message(format!(
                "{context_label}: assumed conformance for `{}` has no active caller or constructor witness",
                key.conformance.trait_ref.declaration.name
            ))
            .into());
        }
        GenericConformanceEvidence::CompilerDerived(_) => {
            return Err(RuntimeError::Message(format!(
                "{context_label}: compiler-derived conformance for `{}` has no runtime witness",
                key.conformance.trait_ref.declaration.name
            ))
            .into());
        }
    };

    let selection = selection.ok_or_else(|| {
        RuntimeError::Message(format!(
            "{context_label}: conformance to `{}` lacks selected requirement `{}`",
            key.conformance.trait_ref.declaration.name, key.requirement.selector
        ))
    })?;
    let callable = telos_semantic::trait_dispatch::selected_callable(selection).ok_or_else(|| {
        RuntimeError::Message(format!(
            "{context_label}: conformance to `{}` selects non-callable requirement `{}`",
            key.conformance.trait_ref.declaration.name, key.requirement.selector
        ))
    })?;
    let selector = snapshot
        .trait_surfaces
        .get(&key.conformance.trait_ref.declaration)
        .and_then(|surface| surface.get(&key.requirement))
        .map(|member| member.requirement.selector.clone())
        .unwrap_or_else(|| key.requirement.selector.clone());

    let is_default = matches!(selection, telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. });
    let mut type_bindings = Vec::with_capacity(bindings.len());
    if !is_default {
        for (&param_id, &ty_id) in bindings.iter() {
            let param_ref = adapter
                .stable_parameter(param_id)
                .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: unmapped conformance impl parameter {param_id:?}")))?;
            let ty_ref = adapter
                .to_runtime_type_ref(overlay, ty_id)
                .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: unrepresentable conformance impl binding type for {param_id:?}")))?;
            type_bindings.push((param_ref, ty_ref));
        }
    }

    let mut nested_slots = Vec::new();
    if populate_trait_default_nested && is_default {
        let default_evidence = crate::modules::semantic_lowering::trait_default_body_evidence_layout(&callable, snapshot)
            .map_err(|error| RuntimeError::Internal(format!("{context_label}: trait-default evidence layout failed: {error}")))?;
        let evidence_prefix = crate::modules::semantic_lowering::evidence_prefix_with_header_suffix(&default_evidence, snapshot)
            .map_err(|error| RuntimeError::Internal(format!("{context_label}: trait-default evidence prefix failed: {error}")))?;
        let evidence_prefix = u16::try_from(evidence_prefix)
            .map_err(|_| RuntimeError::Internal(format!("{context_label}: trait-default evidence layout exceeds executable slot capacity")))?;
        let default_trait_declaration = callable.owner.try_declaration().unwrap_or(&key.conformance.trait_ref.declaration);
        let surface = snapshot
            .trait_surfaces
            .get(default_trait_declaration)
            .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing trait surface for trait default")))?;
        for (raw_slot_usize, (requirement, _)) in surface.iter().enumerate() {
            let raw_slot =
                u16::try_from(raw_slot_usize).map_err(|_| RuntimeError::Internal(format!("{context_label}: trait-default requirement slot overflows u16")))?;
            let slot = evidence_prefix
                .checked_add(raw_slot)
                .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: trait-default requirement slot overflows u16")))?;
            let sibling = GenericEvidenceSlotKey::new(evidence.key(), requirement.clone());
            let node = build_slot_node(
                adapter,
                snapshot,
                overlay,
                evidence,
                &sibling,
                caller_conformance_slots,
                receiver_evidence_slots,
                false,
                context_label,
            )?;
            nested_slots.push((slot, node));
        }
        // A trait default body sees only the trait's own header contract,
        // never a concrete/derived impl's own `where` antecedents.
        let trait_has_header_conformances = snapshot
            .trait_headers
            .get(default_trait_declaration)
            .and_then(|header| header.generic_signature.as_ref())
            .or_else(|| surface.generic_signature.as_ref())
            .is_some_and(|sig| {
                sig.constraints
                    .iter()
                    .any(|constraint| matches!(constraint, telos_semantic::types::parameter::GenericConstraint::Conforms { .. }))
            });
        if trait_has_header_conformances && matches!(evidence, GenericConformanceEvidence::Exact(_)) {
            fn materialize_projected_slot_node(
                antecedent: &crate::modules::semantic_lowering::ProjectedAntecedentSlot,
                context_label: &str,
            ) -> Result<(u16, SlotNode), RuntimeError> {
                match antecedent {
                    crate::modules::semantic_lowering::ProjectedAntecedentSlot::Selection {
                        slot,
                        selection,
                        selector,
                        nested,
                    } => {
                        let selected_callable = telos_semantic::trait_dispatch::selected_callable(selection)
                            .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: trait-default antecedent selects non-callable requirement")))?;
                        let nested_slots = nested
                            .iter()
                            .map(|child| materialize_projected_slot_node(child, context_label))
                            .collect::<Result<Vec<_>, _>>()?;
                        Ok((
                            *slot,
                            SlotNode::Materialize {
                                callable: selected_callable,
                                selector: selector.clone(),
                                type_bindings: Vec::new(),
                                nested_slots,
                            },
                        ))
                    }
                    crate::modules::semantic_lowering::ProjectedAntecedentSlot::Assumed { .. } => Err(RuntimeError::Internal(format!(
                        "{context_label}: trait-default antecedent requires an unresolved assumed caller slot"
                    ))),
                }
            }
            let antecedents = crate::modules::semantic_lowering::project_antecedent_slots(evidence, snapshot)
                .map_err(|error| RuntimeError::Internal(format!("{context_label}: trait-default antecedent evidence failed: {error}")))?;
            for antecedent in antecedents.iter() {
                nested_slots.push(materialize_projected_slot_node(antecedent, context_label)?);
            }
            let mut header_store = (*snapshot.store).clone();
            if let Ok(header_layout) = default_evidence.plan_header_witness_layout(
                &mut header_store,
                &snapshot.trait_surfaces,
                &mut telos_semantic::types::outcome::QueryBudget::default(),
                &telos_semantic::types::outcome::CancellationToken::new(),
            ) {
                for (coordinate, header_slot) in header_layout.slots() {
                    let key = GenericEvidenceSlotKey::new(coordinate.header.instantiated.clone(), coordinate.requirement.clone());
                    if let Some(direct_slot) = default_evidence.slot_for(&key)
                        && let Some((_, node)) = nested_slots.iter().find(|(s, _)| *s == direct_slot).cloned()
                    {
                        nested_slots.push((*header_slot, node));
                    }
                }
            }
        }
    }
    if !is_default && let GenericConformanceEvidence::Derived(derived) = evidence {
        let signature = match &derived.origin {
            telos_semantic::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => snapshot
                .conformance_witness_plans
                .get(&exact_source.source_head)
                .and_then(|plan| plan.generic_signature.as_ref()),
            telos_semantic::generic_evidence::DerivedConformanceOrigin::GuardedRule { rule, .. } => Some(&rule.generic_signature),
        };
        if let Some(signature) = signature {
            if signature.constraints.len() != derived.nested.len() {
                return Err(RuntimeError::Internal(format!("{context_label}: derived conformance prerequisite count mismatch")).into());
            }
            let nested_layout = GenericEvidenceEnvironment::try_from_constraints(&signature.constraints, signature.owner.clone(), &snapshot.trait_surfaces)
                .map_err(|e| RuntimeError::Internal(format!("{context_label}: nested conformance layout failed: {e:?}")))?;
            for (constraint, nested) in signature.constraints.iter().zip(derived.nested.iter()) {
                if let (GenericConstraint::Conforms { subject, trait_ref }, NestedGenericEvidence::Conformance(proof)) = (constraint, nested) {
                    let conformance = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                    for (nested_key, nested_slot) in nested_layout.layout().slots.iter().filter(|(k, _)| k.conformance == conformance) {
                        let child = build_slot_node(
                            adapter,
                            snapshot,
                            overlay,
                            proof,
                            nested_key,
                            caller_conformance_slots,
                            receiver_evidence_slots,
                            false,
                            context_label,
                        )?;
                        nested_slots.push((*nested_slot, child));
                    }
                }
            }
        }
    }
    nested_slots.sort_by_key(|(slot, _)| *slot);
    nested_slots.dedup_by(|right, left| right.0 == left.0);

    Ok(SlotNode::Materialize {
        callable,
        selector,
        type_bindings,
        nested_slots,
    })
}

fn materialize_slot_node(vm: &mut VM, node: SlotNode, capture: &crate::vm::send::DispatchWorldCapture) -> PhResult<RuntimeConformanceEntry> {
    match node {
        SlotNode::Ready(slot) => Ok(slot),
        SlotNode::Materialize {
            callable,
            selector,
            type_bindings,
            nested_slots,
        } => {
            let binding = vm.resolve_selected_conformance_method_in_world(&callable, &selector, capture)?;
            let type_environment = if type_bindings.is_empty() {
                RuntimeTypeEnvironmentId::EMPTY
            } else {
                vm.runtime_type_environments.intern(RuntimeTypeEnvironment::new(type_bindings))
            };
            let conformance_environment = if nested_slots.is_empty() {
                RuntimeConformanceEnvironmentId::EMPTY
            } else {
                let len = nested_slots.iter().map(|(s, _)| *s as usize + 1).max().unwrap_or(0);
                let mut slots = vec![None; len];
                for (idx, child) in nested_slots {
                    slots[idx as usize] = Some(materialize_slot_node(vm, child, capture)?);
                }
                vm.runtime_conformance_environments.intern(RuntimeConformanceEnvironment::from_entries(slots))
            };
            Ok(RuntimeConformanceSlot::from_binding(&binding, type_environment, conformance_environment)
                .with_selection(crate::chunk::ExecutableTraitSelectionTarget::Callable(callable), selector)
                .into())
        }
    }
}

/// Asks the published conformance authority whether `subject` conforms to
/// `trait_ref`. Both must already be expressed in `store`.
fn runtime_conformance_proof(snapshot: &SemanticSnapshot, store: &mut TypeStore, subject: TypeId, trait_ref: TraitRef) -> GenericObligationProof {
    let constraint = GenericConstraint::Conforms {
        subject: TypeTerm::Canonical(subject),
        trait_ref,
    };
    let mut context = ConformanceProofContext::new(
        None,
        Some(&snapshot.conformance_index),
        Some(&snapshot.conformance_witness_plans),
        Some(&snapshot.trait_surfaces),
        Some(&snapshot.declarations),
        Some(snapshot.hierarchy.as_ref()),
        Some(store),
    )
    .with_derived_rules(Some(&snapshot.derived_conformance_rules));
    prove_constraint(&constraint, &TypeSubstitution::new(), &mut context)
}

/// Plans a callee's header witnesses against another loaded module's authority.
///
/// Type ids are local to one snapshot, so the callee's obligations are rebuilt
/// in the candidate and only ground types cross over. The candidate must agree
/// on which requirement each slot holds; otherwise its plan would fill the
/// callee's environment with the wrong witnesses.
fn plan_header_witnesses_in_loaded_snapshot(
    registry: &RuntimeTypingRegistry,
    callable: &CallableId,
    layout: &HeaderWitnessLayout,
    substitution: &TypeSubstitution,
    self_type: Option<(&DeclarationId, TypeId)>,
    store: &TypeStore,
) -> Option<(std::sync::Arc<SemanticSnapshot>, TypeStore, HeaderWitnessEntryPlan)> {
    if !substitution.value_bindings().is_empty() {
        return None;
    }
    let slot_requirements = |layout: &HeaderWitnessLayout| {
        layout
            .slots()
            .iter()
            .map(|(coordinate, slot)| (*slot, coordinate.requirement.clone()))
            .collect::<BTreeMap<_, _>>()
    };
    let expected = slot_requirements(layout);
    conformance_authorities(registry).into_iter().find_map(|authority| {
        let evidence = crate::modules::compile::callable_generic_evidence(&authority, callable).ok()?;
        let mut target = authority.store.as_ref().clone();
        let mut bindings = HashMap::new();
        for (&parameter, &ty) in substitution.bindings() {
            bindings.insert(parameter, copy_ground_type_to_snapshot_store(store, &authority, &mut target, ty)?);
        }
        let self_term = match self_type {
            Some((_, ty)) => Some(TypeTerm::Canonical(copy_ground_type_to_snapshot_store(store, &authority, &mut target, ty)?)),
            None => None,
        };
        let plan = evidence
            .plan_header_witness_entry_with_source_evidence_and_self(
                &GenericEvidenceEnvironment::empty(),
                &TypeSubstitution::from_bindings(bindings),
                self_type.map(|(owner, _)| owner).zip(self_term.as_ref()),
                &BTreeMap::new(),
                &authority,
                &mut target,
                &mut QueryBudget::default(),
                &CancellationToken::new(),
            )
            .ok()?;
        (slot_requirements(plan.layout()) == expected).then_some((authority, target, plan))
    })
}

/// Proves the concrete receiver `value` against `trait_ref` and materializes
/// the witness of every view an `any Tr` carrier holds.
///
/// Returns `Ok(None)` when an authority decided that the receiver does not
/// conform. A receiver no authority can decide is an internal error: treating
/// it as either outcome would invent evidence or blame the value.
pub(crate) fn prove_runtime_existential_evidence(
    vm: &mut VM,
    value: Value,
    trait_ref: &TraitRef,
    context_label: &str,
) -> PhResult<Option<RuntimeExistentialEvidence>> {
    if lacks_nominal_conformance(vm, value) {
        return Ok(None);
    }
    let subject = value_receiver_runtime_type(vm, value);
    let snapshots = conformance_authorities(&vm.typing_registry);

    let mut overlay = vm.runtime_typing_context.overlay.type_transaction();
    let mut refuted = false;
    let mut planned: Option<Vec<(TraitRef, Vec<Option<SlotNode>>)>> = None;
    'authorities: for snapshot in &snapshots {
        let Some(view_refs) = crate::modules::semantic_lowering::existential_view_trait_refs(trait_ref, snapshot) else {
            continue;
        };
        let mut adapter = RuntimeTypes::from_snapshot_for_specialization(&vm.runtime_typing_context, &vm.typing_registry, Some(snapshot.as_ref()));
        let Some(subject_id) = adapter.ty(subject) else { continue };
        if contains_unresolved_terms(&adapter.store, subject_id) {
            continue;
        }
        let mut views = Vec::with_capacity(view_refs.len());
        for view_ref in view_refs {
            // A sum case keeps its exact runtime payload, while a conformance
            // declared on its enclosing sum owns the checked header contract.
            let preferred_subject = conforming_receiver(&vm.typing_registry, snapshot, &adapter.store, subject_id, &view_ref.declaration);
            let (view_subject_id, evidence) = match runtime_conformance_proof(snapshot, &mut adapter.store, preferred_subject, view_ref.clone()) {
                GenericObligationProof::Conformance(GenericConformanceProof::Proven(evidence)) => (preferred_subject, evidence),
                GenericObligationProof::Conformance(GenericConformanceProof::Missing) if preferred_subject != subject_id => {
                    match runtime_conformance_proof(snapshot, &mut adapter.store, subject_id, view_ref.clone()) {
                        GenericObligationProof::Conformance(GenericConformanceProof::Proven(evidence)) => (subject_id, evidence),
                        GenericObligationProof::Conformance(GenericConformanceProof::Missing) => {
                            refuted = true;
                            continue 'authorities;
                        }
                        _ => continue 'authorities,
                    }
                }
                GenericObligationProof::Conformance(GenericConformanceProof::Missing) => {
                    refuted = true;
                    continue 'authorities;
                }
                _ => continue 'authorities,
            };
            let surface = snapshot
                .trait_surfaces
                .get(&view_ref.declaration)
                .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing surface for `{}`", view_ref.declaration.name)))?;
            let conformance = GenericConformanceKey::new(TypeTerm::Canonical(view_subject_id), view_ref.clone());
            let mut slots = vec![None; surface.requirement_layout.ordered_requirements().len()];
            for (requirement, _) in surface.iter() {
                let Some(slot) = surface.requirement_slot(requirement).map(|slot| slot as usize).filter(|slot| *slot < slots.len()) else {
                    continue;
                };
                slots[slot] = Some(build_slot_node(
                    &adapter,
                    snapshot,
                    &mut overlay,
                    &evidence,
                    &GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone()),
                    &[],
                    &[],
                    true,
                    context_label,
                )?);
            }
            if let Some(plan) = crate::modules::semantic_lowering::packed_header_plan(
                snapshot,
                &mut adapter.store,
                view_subject_id,
                &view_ref,
                &GenericEvidenceEnvironment::empty(),
                Some(evidence),
            )
            .map_err(|error| RuntimeError::Internal(format!("{context_label}: {error}")))?
            {
                use telos_semantic::generic_evidence::HeaderWitnessEntrySource;
                for entry in plan.entries() {
                    let prerequisite = match &entry.source {
                        HeaderWitnessEntrySource::Exact(witness) => GenericConformanceEvidence::Exact(witness.prerequisite.clone()),
                        HeaderWitnessEntrySource::Evidenced(witness) => witness.prerequisite.clone(),
                        _ => return Err(RuntimeError::Internal(format!("{context_label}: missing concrete packed prerequisite")).into()),
                    };
                    let key = GenericEvidenceSlotKey::new(prerequisite.key(), entry.coordinate.requirement.clone());
                    slots.push(Some(build_slot_node(
                        &adapter,
                        snapshot,
                        &mut overlay,
                        &prerequisite,
                        &key,
                        &[],
                        &[],
                        true,
                        context_label,
                    )?));
                }
            }
            views.push((view_ref, slots));
        }
        planned = Some(views);
        break;
    }
    let overlay_delta = overlay.finish();
    if !overlay_delta.is_empty() {
        vm.runtime_typing_context.overlay.commit_type_delta(overlay_delta);
    }

    let Some(planned) = planned else {
        if refuted {
            return Ok(None);
        }
        return Err(RuntimeError::Internal(format!("{context_label}: no conformance authority can decide `{}`", trait_ref.declaration.name)).into());
    };
    let capture = vm.capture_dispatch_world();
    let mut views = Vec::with_capacity(planned.len());
    for (view_ref, nodes) in planned {
        let mut slots = Vec::with_capacity(nodes.len());
        for node in nodes {
            slots.push(node.map(|node| materialize_slot_node(vm, node, &capture)?.into_method()).transpose()?);
        }
        views.push(RuntimeExistentialView::new(view_ref, slots));
    }
    Ok(Some(RuntimeExistentialEvidence::new(views)))
}

/// Selects the type a trait default's `Self` denotes for a sum-case receiver.
///
/// A case reaches a default either through its own conformance or through the
/// one declared on its enclosing sum. Only the first makes the case itself the
/// conforming type; in the second, `Self` is the sum. Coherence rejects a
/// program that declares both.
fn conforming_receiver(
    registry: &RuntimeTypingRegistry,
    snapshot: &SemanticSnapshot,
    store: &TypeStore,
    receiver: TypeId,
    trait_decl: &DeclarationId,
) -> TypeId {
    let TypeData::ExactCase { variant, enum_type } = store.get(receiver) else {
        return receiver;
    };
    let variant = store.variant_identity(*variant);
    let declared_on_case = std::iter::once(snapshot)
        .chain(registry.semantic_snapshots().map(|loaded| loaded.as_ref()))
        .any(|authority| {
            authority.conformance_index.iter().any(|(_, contribution)| {
                &contribution.trait_ref.declaration == trait_decl
                    && matches!(
                        authority.store.get(contribution.target_head),
                        TypeData::ExactCase { variant: head, .. } if authority.store.variant_identity(*head) == variant
                    )
            })
        });
    if declared_on_case { receiver } else { *enum_type }
}

/// Binds every `Self` of a trait-owned constraint to one conforming sum case.
/// Owner-relative specialization does not apply: a case is not an instance
/// form of any declaration.
fn bind_constraint_self(store: &mut TypeStore, receiver: TypeId, constraint: &GenericConstraint) -> GenericConstraint {
    let mut environment = TypeEnvironment::new();
    environment.bind_self(receiver).expect("new type environment is mutable");
    let bind = |store: &mut TypeStore, ty: TypeId| TypeView::new(ty, environment.clone()).materialize(store);
    let term = |store: &mut TypeStore, term: &TypeTerm| match term {
        TypeTerm::Canonical(ty) => TypeTerm::Canonical(bind(store, *ty)),
        TypeTerm::SelfType(_) => TypeTerm::Canonical(receiver),
        TypeTerm::Infer(_) => term.clone(),
    };
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => GenericConstraint::Conforms {
            subject: term(store, subject),
            trait_ref: TraitRef::new(
                trait_ref.declaration.clone(),
                trait_ref.arguments.iter().map(|&argument| bind(store, argument)).collect::<Vec<_>>(),
            ),
        },
        GenericConstraint::Subtype { lower, upper } => GenericConstraint::Subtype {
            lower: term(store, lower),
            upper: term(store, upper),
        },
        GenericConstraint::Equivalent { left, right } => GenericConstraint::Equivalent {
            left: term(store, left),
            right: term(store, right),
        },
    }
}

fn resolve_runtime_conformance_environment_impl(
    vm: &mut VM,
    method: ObjRef,
    receiver: Option<Value>,
    type_environment_id: RuntimeTypeEnvironmentId,
    projected_conformance_env_id: RuntimeConformanceEnvironmentId,
    caller_conformance_env_id: RuntimeConformanceEnvironmentId,
    allow_legacy_forwarding: bool,
    context_label: &str,
) -> PhResult<RuntimeConformanceEnvironmentId> {
    if vm.runtime_conformance_environments.get(projected_conformance_env_id).is_none() {
        return Err(RuntimeError::Internal(format!("{context_label}: missing projected callee conformance environment")).into());
    }
    if vm.runtime_type_environments.get(type_environment_id).is_none() {
        return Err(RuntimeError::Internal(format!("{context_label}: missing final runtime type environment")).into());
    }
    let has_projected = projected_conformance_env_id != RuntimeConformanceEnvironmentId::EMPTY;
    let leaf = vm.resolve_inherited_alias_leaf(method, "inherited alias method has no delegate")?;
    vm.ensure_method_semantics(leaf)?;
    let Some(callable_ref) = vm.typing_registry.method_semantics.get(leaf) else {
        return Ok(projected_conformance_env_id);
    };

    let (snapshot, callable_id, callee_evidence) = match vm
        .typing_registry
        .cached_callee_evidence(callable_ref.pool, callable_ref.record)
    {
        Some(crate::typing::registry::CachedCalleeEvidence::Empty) => {
            return Ok(projected_conformance_env_id);
        }
        Some(crate::typing::registry::CachedCalleeEvidence::Present {
            snapshot,
            callable_id,
            evidence,
        }) => (snapshot.clone(), callable_id.clone(), evidence.clone()),
        None => {
            let (stable_callable, has_callable_constraints, has_decl_conforms_hint) = {
                let loaded = vm
                    .typing_registry
                    .get_pool(callable_ref.pool)
                    .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing metadata pool")))?;
                let record = loaded
                    .bundle
                    .callables
                    .get(callable_ref.record.0 as usize)
                    .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing callable record")))?;
                let has_callable = record
                    .generic_signature
                    .and_then(|id| loaded.bundle.generic_signatures.get(id.0 as usize))
                    .is_some_and(|sig| !sig.constraints.is_empty());
                let owner_has_sig = match &record.callable.owner {
                    StableCallableOwnerRef::Declaration(decl) if !decl.is_synthetic_module_owner() => vm
                        .typing_registry
                        .lookup_declaration_metadata(decl)
                        .and_then(|meta| {
                            let pool = vm.typing_registry.get_pool(meta.pool)?;
                            let rec = pool.bundle.declarations.get(meta.record.0 as usize)?;
                            rec.generic_signature
                                .and_then(|id| pool.bundle.generic_signatures.get(id.0 as usize))
                                .map(|sig| !sig.constraints.is_empty())
                        })
                        .unwrap_or(false),
                    _ => false,
                };
                (record.callable.clone(), has_callable, owner_has_sig)
            };

            let callable_identity = RuntimeTypes::callable_identity(&vm.typing_registry, &stable_callable);
            let snapshot_opt = vm
                .typing_registry
                .artifact_receiver_authority()
                .map(|authority| authority.composed_snapshot().clone())
                .or_else(|| callable_semantic_snapshot(&vm.typing_registry, callable_ref.pool, callable_identity.as_ref()).cloned());

            let Some(snapshot) = snapshot_opt else {
                // Metadata-only execution cannot reconstruct the callee's evidence
                // layout. Preserve its already checked projection; never concatenate
                // caller or receiver coordinates into that layout by numeric index.
                if has_projected {
                    return Ok(projected_conformance_env_id);
                }
                if has_callable_constraints || has_decl_conforms_hint {
                    // A nonempty caller/receiver environment does not identify the
                    // callee's constraints. In particular, marker obligations have
                    // no executable slot whose provenance could authenticate them.
                    // Without the layout/proof authority, unprojected activation
                    // must fail closed rather than transfer an unrelated environment.
                    return Err(RuntimeError::Message(format!(
                        "{context_label}: required conformance authority is unavailable for bounded callable `{}`",
                        stable_callable.selector
                    ))
                    .into());
                }
                return Ok(RuntimeConformanceEnvironmentId::EMPTY);
            };

            // Inspect the canonical callable layout before cloning the snapshot's type
            // and static-value stores. Ordinary calls without generic obligations or
            // trait-default receiver evidence need no query-local adapter at all.
            // Snapshot selection only borrows the identity. Require it here so
            // metadata-only calls can still return their checked projection above.
            let callable_id = callable_identity.ok_or_else(|| RuntimeError::Internal(format!("{context_label}: could not convert callable identity")))?;
            let callee_evidence = crate::modules::compile::callable_generic_evidence(&snapshot, &callable_id)
                .map_err(|e| RuntimeError::Internal(format!("{context_label}: conformance layout failed: {e}")))?;
            let has_trait_default = callable_id.side == DispatchSide::Instance
                && matches!(&callable_id.owner, CallableOwnerId::Declaration(trait_decl) if snapshot.trait_surfaces.get(trait_decl).is_some());
            if callee_evidence.constraints().is_empty() && !has_trait_default {
                vm.typing_registry.cache_callee_evidence(
                    callable_ref.pool,
                    callable_ref.record,
                    crate::typing::registry::CachedCalleeEvidence::Empty,
                );
                return Ok(projected_conformance_env_id);
            }
            let evidence = std::sync::Arc::new(callee_evidence);
            vm.typing_registry.cache_callee_evidence(
                callable_ref.pool,
                callable_ref.record,
                crate::typing::registry::CachedCalleeEvidence::Present {
                    snapshot: snapshot.clone(),
                    callable_id: callable_id.clone(),
                    evidence: evidence.clone(),
                },
            );
            (snapshot, callable_id, evidence)
        }
    };

    let receiver_evidence_id = receiver
        .and_then(|val| vm.unwrap_existential(val).as_obj())
        .and_then(|obj| vm.heap.constructor_evidence(obj))
        .unwrap_or(RuntimeConformanceEnvironmentId::EMPTY);

    let type_env = vm
        .runtime_type_environments
        .get(type_environment_id)
        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing runtime type environment")))?;

    let trait_default_surface = if callable_id.side == DispatchSide::Instance
        && let CallableOwnerId::Declaration(trait_decl) = &callable_id.owner
    {
        snapshot.trait_surfaces.get(trait_decl).map(|s| (trait_decl.clone(), s))
    } else {
        None
    };

    let mut overlay = vm.runtime_typing_context.overlay.type_transaction();

    // Evidence environments are immutable while we prepare slot nodes. Borrow
    // their slices; clone only individual slots retained by the resulting plan.
    // The borrows end before executable witness materialization mutates the VM.
    let projected_slots = vm
        .runtime_conformance_environments
        .get(projected_conformance_env_id)
        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing projected callee conformance environment")))?
        .slots
        .as_ref();
    let caller_slots = vm
        .runtime_conformance_environments
        .get(caller_conformance_env_id)
        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing lexical caller conformance environment")))?
        .slots
        .as_ref();
    let receiver_slots = vm
        .runtime_conformance_environments
        .get(receiver_evidence_id)
        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: missing receiver conformance environment")))?
        .slots
        .as_ref();

    // Only the legacy resolver may use its historical anonymous forwarding
    // fallback. The checked lane needs explicit callee-coordinate authority,
    // even if the incoming projected conformance environment is empty.
    let (caller_slots, receiver_slots) = if allow_legacy_forwarding {
        (caller_slots, receiver_slots)
    } else {
        (&[][..], &[][..])
    };

    let slot_nodes: Vec<Option<SlotNode>> = {
        let mut adapter = RuntimeTypes::from_snapshot_for_specialization(&vm.runtime_typing_context, &vm.typing_registry, Some(snapshot.as_ref()));
        let mut subst_entries: Vec<(TypeParameterId, TypeId)> = Vec::new();
        for (param_ref, ty_ref) in type_env.bindings.iter() {
            if let (Some(param_id), Some(ty_id)) = (adapter.intern_parameter(param_ref), adapter.ty(*ty_ref)) {
                subst_entries.push((param_id, ty_id));
            }
        }
        let mut substitution = TypeSubstitution::from_bindings(subst_entries.into_iter().collect());
        for (param_ref, value_ref) in type_env.value_bindings.iter() {
            let parameter = adapter
                .intern_parameter(param_ref)
                .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: runtime value parameter {param_ref:?} has no semantic identity")))?;
            let Some(telos_semantic::types::store::StaticArgument::Value(value)) = adapter.static_value_argument(value_ref.pool, value_ref.node) else {
                return Err(RuntimeError::Internal(format!(
                    "{context_label}: runtime value binding {param_ref:?} cannot be imported into the semantic proof store"
                ))
                .into());
            };
            if substitution.bindings().contains_key(&parameter) {
                return Err(RuntimeError::Internal(format!(
                    "{context_label}: semantic substitution aliases type and value bindings for {param_ref:?}"
                ))
                .into());
            }
            substitution.bind_value(parameter, value);
        }
        let mut self_ty_id = type_env.self_type.and_then(|ty_ref| adapter.ty(ty_ref));
        // `Self` in a trait default is the type that conforms to the trait.
        if let (Some(receiver), Some((trait_decl, _))) = (self_ty_id, trait_default_surface.as_ref()) {
            self_ty_id = Some(conforming_receiver(&vm.typing_registry, &snapshot, &adapter.store, receiver, trait_decl));
        }

        let mut proven_conformances: BTreeMap<GenericConformanceKey, GenericConformanceEvidence> = BTreeMap::new();
        let mut alt_proven_conformances: BTreeMap<
            GenericConformanceKey,
            (
                std::sync::Arc<telos_semantic::SemanticSnapshot>,
                telos_semantic::TypeStore,
                GenericConformanceEvidence,
            ),
        > = BTreeMap::new();
        let mut fallback_slots: BTreeMap<GenericConformanceKey, bool> = BTreeMap::new();
        let behavioral_hierarchy = RuntimeBehavioralHierarchy {
            map: snapshot.hierarchy.as_ref(),
            decl_to_class: Default::default(),
            context: &vm.runtime_typing_context,
            registry: &vm.typing_registry,
            heap: &vm.heap,
            dispatch_world: &vm.dispatch_world,
            interner: &vm.interner,
            any_class: vm.universe.classes.any_class,
            object_class: vm.universe.classes.object_class,
            viewer_origin: crate::method::RuntimeAccessOrigin::none(),
            parameter_records: adapter.parameter_records,
            static_domains: adapter.static_domains,
        };

        for constraint in callee_evidence.constraints().iter() {
            // Checked call lowering already projected conformance witnesses into
            // the callee's canonical evidence coordinates. Those slots are
            // compiler-certified authority, not hints for a second runtime
            // proof search. Prefer a complete projected conformance here so a
            // valid generic witness is neither rediscovered as `Missing` nor
            // forced back through the narrower concrete RuntimeTypeRef
            // conversion used by the legacy reconstruction path.
            if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
                let key = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                let mut required_slots = callee_evidence
                    .layout()
                    .slots
                    .iter()
                    .filter(|(slot_key, _)| slot_key.conformance == key)
                    .peekable();
                let has_runtime_slots = required_slots.peek().is_some();
                if !has_runtime_slots && !allow_legacy_forwarding {
                    // In the compiler-projected completion lane, semantic
                    // analysis has already admitted this conformance and there
                    // is no executable witness slot to materialize. The legacy
                    // / dynamic resolver has no such proof authority: even an
                    // empty/marker trait is still a semantic constraint and
                    // must fall through to prove_constraint below.
                    continue;
                }
                if has_runtime_slots && required_slots.all(|(_, slot)| projected_slots.get(*slot as usize).and_then(|entry| entry.as_ref()).is_some()) {
                    fallback_slots.insert(key, true);
                    continue;
                }
            }

            let specialized_constraint = match self_ty_id {
                Some(self_id) if trait_default_surface.is_some() && matches!(adapter.store.get(self_id), TypeData::ExactCase { .. }) => {
                    bind_constraint_self(&mut adapter.store, self_id, constraint)
                }
                Some(self_id) => specialize_self_generic_constraint(&mut adapter.store, &snapshot.declarations, self_id, constraint),
                None => constraint.clone(),
            };

            let obligation = {
                let mut proof_ctx = ConformanceProofContext::new(
                    None,
                    Some(&snapshot.conformance_index),
                    Some(&snapshot.conformance_witness_plans),
                    Some(&snapshot.trait_surfaces),
                    Some(&snapshot.declarations),
                    Some(&behavioral_hierarchy),
                    Some(&mut adapter.store),
                )
                .with_derived_rules(Some(&snapshot.derived_conformance_rules));
                prove_constraint(&specialized_constraint, &substitution, &mut proof_ctx)
            };

            match (constraint, &specialized_constraint, obligation) {
                (GenericConstraint::Conforms { subject, trait_ref }, _, GenericObligationProof::Conformance(GenericConformanceProof::Proven(proof))) => {
                    proven_conformances.insert(GenericConformanceKey::new(subject.clone(), trait_ref.clone()), proof);
                }
                (
                    GenericConstraint::Conforms { subject, trait_ref },
                    GenericConstraint::Conforms {
                        subject: spec_subject,
                        trait_ref: spec_trait,
                    },
                    GenericObligationProof::Conformance(GenericConformanceProof::Missing),
                ) => {
                    let subst_subject = match spec_subject {
                        TypeTerm::Canonical(ty) => TypeTerm::Canonical(substitution.apply(&mut adapter.store, *ty)),
                        other => other.clone(),
                    };
                    let subst_args: Vec<TypeId> = spec_trait.arguments.iter().map(|&arg| substitution.apply(&mut adapter.store, arg)).collect();
                    let is_polymorphic = match subst_subject {
                        TypeTerm::Canonical(ty) => contains_unresolved_terms(&adapter.store, ty),
                        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => true,
                    } || subst_args.iter().any(|&arg| contains_unresolved_terms(&adapter.store, arg));
                    let key = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                    let has_runtime_slots = callee_evidence.layout().slots.iter().any(|(slot_key, _)| slot_key.conformance == key);
                    // A missing marker conformance cannot be discharged by
                    // the presence of unrelated evidence: there is no slot to
                    // authenticate. Checked zero-slot obligations were handled
                    // above; the dynamic lane must establish the proof.
                    let proven_in_loaded_snapshot = if !is_polymorphic && let TypeTerm::Canonical(sub_ty) = subst_subject {
                        vm.typing_registry.semantic_snapshots().find_map(|alt_snapshot| {
                            if !alt_snapshot.trait_surfaces.contains(&spec_trait.declaration) {
                                return None;
                            }
                            let mut alt_store = alt_snapshot.store.as_ref().clone();
                            let alt_recv = copy_ground_type_to_snapshot_store(&adapter.store, alt_snapshot, &mut alt_store, sub_ty)?;
                            let alt_args: Vec<TypeId> = subst_args
                                .iter()
                                .map(|&arg| copy_ground_type_to_snapshot_store(&adapter.store, alt_snapshot, &mut alt_store, arg))
                                .collect::<Option<_>>()?;
                            let alt_constraint = GenericConstraint::Conforms {
                                subject: TypeTerm::Canonical(alt_recv),
                                trait_ref: TraitRef::new(spec_trait.declaration.clone(), alt_args),
                            };
                            let mut alt_ctx = ConformanceProofContext::new(
                                None,
                                Some(&alt_snapshot.conformance_index),
                                Some(&alt_snapshot.conformance_witness_plans),
                                Some(&alt_snapshot.trait_surfaces),
                                Some(&alt_snapshot.declarations),
                                Some(alt_snapshot.hierarchy.as_ref()),
                                Some(&mut alt_store),
                            )
                            .with_derived_rules(Some(&alt_snapshot.derived_conformance_rules));
                            match prove_constraint(&alt_constraint, &TypeSubstitution::new(), &mut alt_ctx) {
                                GenericObligationProof::Conformance(GenericConformanceProof::Proven(alt_proof)) => {
                                    Some((std::sync::Arc::clone(alt_snapshot), alt_store, alt_proof))
                                }
                                _ => None,
                            }
                        })
                    } else {
                        None
                    };
                    if let Some((alt_snap, alt_store, alt_proof)) = proven_in_loaded_snapshot {
                        if has_runtime_slots {
                            alt_proven_conformances.insert(key, (alt_snap, alt_store, alt_proof));
                        }
                    } else if is_polymorphic && has_runtime_slots && (has_projected || !caller_slots.is_empty() || !receiver_slots.is_empty()) {
                        fallback_slots.insert(key, true);
                    } else {
                        let rendered_subject = match subst_subject {
                            TypeTerm::Canonical(ty) => adapter.store.format_type(ty),
                            _ => "<unresolved>".to_string(),
                        };
                        return Err(RuntimeError::Message(format!(
                            "{context_label}: type `{rendered_subject}` does not conform to `{}`",
                            spec_trait.declaration.name
                        ))
                        .into());
                    }
                }
                (GenericConstraint::Conforms { trait_ref, .. }, _, GenericObligationProof::Conformance(other)) => {
                    return Err(RuntimeError::Message(format!(
                        "{context_label}: conformance constraint for `{}` was not satisfied ({other:?})",
                        trait_ref.declaration.name
                    ))
                    .into());
                }
                (GenericConstraint::Subtype { .. }, _, GenericObligationProof::Subtype(outcome)) if outcome.is_proven() => {}
                (
                    GenericConstraint::Subtype { lower, upper },
                    GenericConstraint::Subtype {
                        lower: spec_lower,
                        upper: spec_upper,
                    },
                    GenericObligationProof::Subtype(other),
                ) => {
                    let mut term_is_polymorphic = |term: &TypeTerm| match term {
                        TypeTerm::Canonical(ty) => {
                            let applied = substitution.apply(&mut adapter.store, *ty);
                            contains_unresolved_terms(&adapter.store, applied)
                        }
                        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => true,
                    };
                    if !allow_legacy_forwarding && (term_is_polymorphic(spec_lower) || term_is_polymorphic(spec_upper)) {
                        // This lane is entered only by
                        // complete_runtime_conformance_environment after a
                        // compiler-projected call specialization has already
                        // discharged the symbolic relation. Runtime can
                        // re-check grounded obligations, but it must not turn
                        // an unresolved polymorphic relation into success on
                        // the legacy/dynamic resolver path.
                        continue;
                    }
                    return Err(RuntimeError::Message(format!(
                        "{context_label}: subtype constraint `{lower:?} <: {upper:?}` was not satisfied ({other:?})"
                    ))
                    .into());
                }
                (GenericConstraint::Equivalent { .. }, _, GenericObligationProof::Equivalent(outcome)) if outcome.is_proven() => {}
                (
                    GenericConstraint::Equivalent { left, right },
                    GenericConstraint::Equivalent {
                        left: spec_left,
                        right: spec_right,
                    },
                    GenericObligationProof::Equivalent(other),
                ) => {
                    let mut term_is_polymorphic = |term: &TypeTerm| match term {
                        TypeTerm::Canonical(ty) => {
                            let applied = substitution.apply(&mut adapter.store, *ty);
                            contains_unresolved_terms(&adapter.store, applied)
                        }
                        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => true,
                    };
                    if !allow_legacy_forwarding && (term_is_polymorphic(spec_left) || term_is_polymorphic(spec_right)) {
                        // As above, preserve only compiler-certified residual
                        // symbolic equivalence. Dynamic/legacy activation must
                        // prove the relation at runtime or fail closed.
                        continue;
                    }
                    return Err(RuntimeError::Message(format!(
                        "{context_label}: type equivalence constraint `{left:?} == {right:?}` was not satisfied ({other:?})"
                    ))
                    .into());
                }
                _ => {
                    return Err(RuntimeError::Internal(format!("{context_label}: mismatched proof result for generic constraint")).into());
                }
            }
        }

        let evidence_prefix = crate::modules::semantic_lowering::evidence_prefix_with_header_suffix(&callee_evidence, &snapshot)
            .map_err(|error| RuntimeError::Internal(format!("{context_label}: trait-default evidence prefix failed: {error}")))?;
        let trait_req_count = trait_default_surface.as_ref().map_or(0, |(_, s)| s.members.len());
        let mut nodes: Vec<Option<SlotNode>> = (0..evidence_prefix + trait_req_count).map(|_| None).collect();

        for (slot_key, slot_idx) in callee_evidence.layout().slots.iter() {
            let idx = *slot_idx as usize;
            if let Some(projected) = projected_slots.get(idx).and_then(|slot| slot.clone()) {
                // The projected environment was built from the exact semantic
                // call proof and is already expressed in this callee layout.
                // Do not rebuild it from runtime proof search: doing so loses
                // symbolic impl bindings and can select different authority.
                nodes[idx] = Some(SlotNode::Ready(projected));
            } else if let Some(evidence) = proven_conformances.get(&slot_key.conformance) {
                nodes[idx] = Some(build_slot_node(
                    &adapter,
                    &snapshot,
                    &mut overlay,
                    evidence,
                    slot_key,
                    caller_slots,
                    receiver_slots,
                    true,
                    context_label,
                )?);
            } else if let Some((alt_snap, alt_store, alt_evidence)) = alt_proven_conformances.get(&slot_key.conformance) {
                let mut alt_adapter = RuntimeTypes::from_snapshot_for_specialization(&vm.runtime_typing_context, &vm.typing_registry, Some(alt_snap.as_ref()));
                alt_adapter.store = alt_store.clone();
                nodes[idx] = Some(build_slot_node(
                    &alt_adapter,
                    alt_snap,
                    &mut overlay,
                    alt_evidence,
                    slot_key,
                    caller_slots,
                    receiver_slots,
                    true,
                    context_label,
                )?);
            } else if fallback_slots.contains_key(&slot_key.conformance) {
                // A projected slot is already in the exact callee coordinate
                // system. Raw caller/receiver indices are not in general
                // interchangeable with callee indices. Keep the old fallback
                // only for the legacy unprojected resolver lane.
                let existing = projected_slots.get(idx).and_then(|s| s.clone()).or_else(|| {
                    if !allow_legacy_forwarding {
                        None
                    } else {
                        receiver_slots
                            .get(idx)
                            .and_then(|s| s.clone())
                            .or_else(|| caller_slots.get(idx).and_then(|s| s.clone()))
                    }
                });
                if let Some(existing) = existing {
                    nodes[idx] = Some(SlotNode::Ready(existing));
                } else {
                    return Err(RuntimeError::Message(format!(
                        "{context_label}: missing polymorphic conformance witness slot {idx} for `{}`",
                        slot_key.conformance.trait_ref.declaration.name
                    ))
                    .into());
                }
            } else {
                return Err(RuntimeError::Message(format!(
                    "{context_label}: missing conformance proof for `{}`",
                    slot_key.conformance.trait_ref.declaration.name
                ))
                .into());
            }
        }

        if let Ok(header_layout) = callee_evidence.plan_header_witness_layout(
            &mut adapter.store,
            &snapshot.trait_surfaces,
            &mut telos_semantic::types::outcome::QueryBudget::default(),
            &telos_semantic::types::outcome::CancellationToken::new(),
        ) {
            let mut missing_header_slot = false;
            for (coordinate, header_slot) in header_layout.slots() {
                let h_idx = *header_slot as usize;
                if h_idx >= nodes.len() {
                    nodes.resize(h_idx + 1, None);
                }
                if nodes[h_idx].is_some() {
                    continue;
                }
                if let Some(projected) = projected_slots.get(h_idx).and_then(|slot| slot.clone()) {
                    nodes[h_idx] = Some(SlotNode::Ready(projected));
                    continue;
                }
                let key = GenericEvidenceSlotKey::new(coordinate.header.instantiated.clone(), coordinate.requirement.clone());
                if let Some(direct_slot) = callee_evidence.slot_for(&key)
                    && let Some(node) = nodes.get(direct_slot as usize).and_then(|n| n.clone())
                {
                    nodes[h_idx] = Some(node);
                } else {
                    missing_header_slot = true;
                }
            }
            if missing_header_slot {
                let caller_empty = GenericEvidenceEnvironment::empty();
                let mut budget = telos_semantic::types::outcome::QueryBudget::default();
                let cancel = telos_semantic::types::outcome::CancellationToken::new();
                // Header slots must use the same exact subject as the
                // corresponding checked conformance and its source evidence.
                let header_source_evidence: BTreeMap<GenericConformanceKey, GenericConformanceEvidence> =
                    proven_conformances.values().map(|evidence| (evidence.key(), evidence.clone())).collect();
                // A trait default's header obligations are about `Self`. Its
                // activation names the receiver only through `self_type`, so
                // the coordinates stay unresolved unless it is bound here.
                let self_term = self_ty_id.map(TypeTerm::Canonical);
                let self_binding = trait_default_surface.as_ref().map(|(trait_decl, _)| trait_decl).zip(self_term.as_ref());
                let planned = callee_evidence.plan_header_witness_entry_with_source_evidence_and_self(
                    &caller_empty,
                    &substitution,
                    self_binding,
                    &header_source_evidence,
                    &snapshot,
                    &mut adapter.store,
                    &mut budget,
                    &cancel,
                );
                // The callee's own module may not know the conformance at all:
                // a library default can run for a type declared downstream.
                let (header_plan, foreign_authority) = match planned {
                    Ok(plan) => (plan, None),
                    Err(HeaderWitnessMaterializationError::SourceProof(GenericConformanceProof::Missing)) => plan_header_witnesses_in_loaded_snapshot(
                        &vm.typing_registry,
                        &callable_id,
                        &header_layout,
                        &substitution,
                        trait_default_surface.as_ref().map(|(trait_decl, _)| trait_decl).zip(self_ty_id),
                        &adapter.store,
                    )
                    .map(|(authority, store, plan)| (plan, Some((authority, store))))
                    .ok_or_else(|| {
                        RuntimeError::Message(format!(
                            "{context_label}: no loaded module proves the header obligations of `{}`",
                            callable_id.selector
                        ))
                    })?,
                    Err(err) => {
                        return Err(RuntimeError::Internal(format!(
                            "{context_label}: header witness entry planning failed for `{}`: {err:?}",
                            callable_id.selector,
                        ))
                        .into());
                    }
                };
                let foreign_adapter = foreign_authority.map(|(authority, store)| {
                    let mut foreign = RuntimeTypes::from_snapshot_for_specialization(&vm.runtime_typing_context, &vm.typing_registry, Some(authority.as_ref()));
                    foreign.store = store;
                    (foreign, authority)
                });
                let (plan_adapter, plan_snapshot) = match &foreign_adapter {
                    Some((foreign, authority)) => (foreign, authority),
                    None => (&adapter, &snapshot),
                };
                for entry in header_plan.entries() {
                    let h_idx = entry.slot as usize;
                    if h_idx < nodes.len() && nodes[h_idx].is_some() {
                        continue;
                    }
                    if h_idx >= nodes.len() {
                        nodes.resize(h_idx + 1, None);
                    }
                    let (prerequisite, req_key) = match &entry.source {
                        telos_semantic::generic_evidence::HeaderWitnessEntrySource::Exact(witness) => (
                            GenericConformanceEvidence::Exact(witness.prerequisite.clone()),
                            GenericEvidenceSlotKey::new(
                                GenericConformanceKey::new(
                                    entry.coordinate.header.instantiated.subject.clone(),
                                    entry.coordinate.header.instantiated.trait_ref.clone(),
                                ),
                                witness.requirement.clone(),
                            ),
                        ),
                        telos_semantic::generic_evidence::HeaderWitnessEntrySource::Evidenced(witness) => (
                            witness.prerequisite.clone(),
                            GenericEvidenceSlotKey::new(
                                GenericConformanceKey::new(
                                    entry.coordinate.header.instantiated.subject.clone(),
                                    entry.coordinate.header.instantiated.trait_ref.clone(),
                                ),
                                witness.requirement.clone(),
                            ),
                        ),
                        telos_semantic::generic_evidence::HeaderWitnessEntrySource::Packed { view, constraint_index } => {
                            let spec = crate::modules::semantic_lowering::packed_header_requirement(
                                plan_snapshot,
                                view,
                                *constraint_index,
                                &entry.coordinate.requirement,
                            )
                            .map_err(|error| RuntimeError::Internal(format!("{context_label}: {error}")))?;
                            nodes[h_idx] = Some(SlotNode::Ready(RuntimeConformanceEntry::Packed(std::sync::Arc::new(spec))));
                            continue;
                        }
                        telos_semantic::generic_evidence::HeaderWitnessEntrySource::Forwarded { .. } => continue,
                    };
                    nodes[h_idx] = Some(build_slot_node(
                        plan_adapter,
                        plan_snapshot,
                        &mut overlay,
                        &prerequisite,
                        &req_key,
                        caller_slots,
                        receiver_slots,
                        true,
                        context_label,
                    )?);
                }
            }
        }

        if let Some((trait_decl, surface)) = trait_default_surface {
            let recv_id =
                self_ty_id.ok_or_else(|| RuntimeError::Message(format!("{context_label}: TraitDefault execution requires a concrete receiver type")))?;
            let trait_params = surface.generic_signature.as_ref().map(|sig| sig.parameters.as_ref()).unwrap_or(&[]);
            let mut trait_args = Vec::with_capacity(trait_params.len());
            for param in trait_params {
                let bound = substitution
                    .bindings()
                    .get(param)
                    .copied()
                    .ok_or_else(|| RuntimeError::Message(format!("{context_label}: unbound trait parameter in TraitDefault receiver")))?;
                trait_args.push(bound);
            }
            let trait_ref = TraitRef::new(trait_decl.clone(), trait_args);
            let constraint = GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(recv_id),
                trait_ref: trait_ref.clone(),
            };
            let mut proof_ctx = ConformanceProofContext::new(
                None,
                Some(&snapshot.conformance_index),
                Some(&snapshot.conformance_witness_plans),
                Some(&snapshot.trait_surfaces),
                Some(&snapshot.declarations),
                Some(snapshot.hierarchy.as_ref()),
                Some(&mut adapter.store),
            )
            .with_derived_rules(Some(&snapshot.derived_conformance_rules));
            match prove_constraint(&constraint, &TypeSubstitution::new(), &mut proof_ctx) {
                GenericObligationProof::Conformance(GenericConformanceProof::Proven(trait_proof)) => {
                    let conf_key = GenericConformanceKey::new(TypeTerm::Canonical(recv_id), trait_ref);
                    for (offset, (requirement, _)) in surface.iter().enumerate() {
                        let index = evidence_prefix + offset;
                        if let Some(projected) = projected_slots.get(index).and_then(|slot| slot.clone()) {
                            // Preserve the compiler-projected slot verbatim;
                            // rebuilding from runtime proof search can drop
                            // nested/symbolic bindings and diverge from the
                            // projected layout.
                            nodes[index] = Some(SlotNode::Ready(projected));
                            continue;
                        }
                        let slot_key = GenericEvidenceSlotKey::new(conf_key.clone(), requirement.clone());
                        nodes[index] = Some(build_slot_node(
                            &adapter,
                            &snapshot,
                            &mut overlay,
                            &trait_proof,
                            &slot_key,
                            caller_slots,
                            receiver_slots,
                            false,
                            context_label,
                        )?);
                    }
                }
                _ => {
                    let mut resolved_alt = false;
                    for alt_snapshot in vm.typing_registry.semantic_snapshots() {
                        if !alt_snapshot.trait_surfaces.contains(&trait_decl) {
                            continue;
                        }
                        let mut alt_adapter =
                            RuntimeTypes::from_snapshot_for_specialization(&vm.runtime_typing_context, &vm.typing_registry, Some(alt_snapshot.as_ref()));
                        let Some(alt_recv_id) = copy_ground_type_to_snapshot_store(&adapter.store, alt_snapshot, &mut alt_adapter.store, recv_id) else {
                            continue;
                        };
                        let Some(alt_trait_args) = trait_ref
                            .arguments
                            .iter()
                            .map(|&arg| copy_ground_type_to_snapshot_store(&adapter.store, alt_snapshot, &mut alt_adapter.store, arg))
                            .collect::<Option<Vec<_>>>()
                        else {
                            continue;
                        };
                        let alt_trait_ref = TraitRef::new(trait_decl.clone(), alt_trait_args);
                        let alt_constraint = GenericConstraint::Conforms {
                            subject: TypeTerm::Canonical(alt_recv_id),
                            trait_ref: alt_trait_ref.clone(),
                        };
                        let mut alt_proof_ctx = ConformanceProofContext::new(
                            None,
                            Some(&alt_snapshot.conformance_index),
                            Some(&alt_snapshot.conformance_witness_plans),
                            Some(&alt_snapshot.trait_surfaces),
                            Some(&alt_snapshot.declarations),
                            Some(alt_snapshot.hierarchy.as_ref()),
                            Some(&mut alt_adapter.store),
                        )
                        .with_derived_rules(Some(&alt_snapshot.derived_conformance_rules));
                        if let GenericObligationProof::Conformance(GenericConformanceProof::Proven(alt_trait_proof)) =
                            prove_constraint(&alt_constraint, &TypeSubstitution::new(), &mut alt_proof_ctx)
                        {
                            let alt_conf_key = GenericConformanceKey::new(TypeTerm::Canonical(alt_recv_id), alt_trait_ref);
                            for (offset, (requirement, _)) in surface.iter().enumerate() {
                                let index = evidence_prefix + offset;
                                if let Some(projected) = projected_slots.get(index).and_then(|slot| slot.clone()) {
                                    nodes[index] = Some(SlotNode::Ready(projected));
                                    continue;
                                }
                                let alt_slot_key = GenericEvidenceSlotKey::new(alt_conf_key.clone(), requirement.clone());
                                nodes[index] = Some(build_slot_node(
                                    &alt_adapter,
                                    alt_snapshot,
                                    &mut overlay,
                                    &alt_trait_proof,
                                    &alt_slot_key,
                                    caller_slots,
                                    receiver_slots,
                                    false,
                                    context_label,
                                )?);
                            }
                            resolved_alt = true;
                            break;
                        }
                    }
                    if !resolved_alt {
                        return Err(RuntimeError::Message(format!(
                            "{context_label}: receiver does not satisfy trait `{}` for default method",
                            trait_decl.name
                        ))
                        .into());
                    }
                }
            }
        }

        nodes
    };

    let overlay_delta = overlay.finish();
    if !overlay_delta.is_empty() {
        vm.runtime_typing_context.overlay.commit_type_delta(overlay_delta);
    }

    if slot_nodes.is_empty() {
        return Ok(projected_conformance_env_id);
    }

    let capture = vm.capture_dispatch_world();
    let mut final_slots = Vec::with_capacity(slot_nodes.len());
    for node_opt in slot_nodes {
        final_slots.push(match node_opt {
            Some(node) => Some(materialize_slot_node(vm, node, &capture)?),
            None => None,
        });
    }
    let supplemental = RuntimeConformanceEnvironment::from_entries(final_slots);
    let projected = vm
        .runtime_conformance_environments
        .get(projected_conformance_env_id)
        .ok_or_else(|| RuntimeError::Internal(format!("{context_label}: projected callee conformance environment disappeared")))?;
    let merged = projected.merge_runtime_completion_checked(&supplemental).ok_or_else(|| {
        let conflict = projected
            .slots
            .iter()
            .zip(supplemental.slots.iter())
            .position(|(left, right)| matches!((left, right), (Some(left), Some(right)) if left != right));
        RuntimeError::Internal(match conflict {
            Some(index) => format!("{context_label}: compiler-projected and runtime-completed conformance evidence conflict at slot {index}"),
            None => format!("{context_label}: compiler-projected and runtime-completed conformance evidence conflict"),
        })
    })?;
    Ok(vm.runtime_conformance_environments.intern(merged))
}

fn stable_callable_id_without_type_adapter(vm: &VM, callable: &telos_type_meta::identity::StableCallableRef) -> Option<CallableId> {
    let StableCallableOwnerRef::Declaration(decl) = &callable.owner else {
        return None;
    };
    if decl.is_synthetic_module_owner() {
        return None;
    }
    RuntimeTypes::callable_identity(&vm.typing_registry, callable)
}

fn receiver_is_proven_monomorphic_exact(vm: &VM, pool: crate::typing::handle::MetadataPoolId, recv_ty: RuntimeTypeRef) -> bool {
    let stable_decl = match recv_ty {
        RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id) {
            Some(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class }) => vm.typing_registry.declaration_for_nominal(*class),
            _ => None,
        },
        RuntimeTypeRef::Base { pool: ty_pool, node } => vm
            .typing_registry
            .get_pool(ty_pool)
            .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
            .and_then(|entry| match &entry.form {
                telos_type_meta::type_node::TypeNode::Nominal { declaration } => Some(declaration),
                _ => None,
            }),
    };
    let Some(stable_decl) = stable_decl else {
        return false;
    };
    if let Some(decl_id) = RuntimeTypes::declaration_identity(&vm.typing_registry, stable_decl) {
        let snapshot = vm
            .typing_registry
            .artifact_receiver_authority()
            .and_then(|authority| authority.snapshot_for_module(&decl_id.module))
            .or_else(|| vm.typing_registry.snapshot_for_pool(pool).map(|s| s.as_ref()))
            .or_else(|| {
                vm.typing_registry
                    .semantic_snapshots()
                    .find(|s| s.declarations.get(&decl_id).is_some())
                    .map(|s| s.as_ref())
            });
        if let Some(snapshot) = snapshot.filter(|s| s.declarations.get(&decl_id).is_some()) {
            return !snapshot
                .declarations
                .generic_signature(&decl_id)
                .is_some_and(|signature| !signature.parameters.is_empty());
        }
    }
    let Some(metadata) = vm.typing_registry.lookup_declaration_metadata(stable_decl) else {
        return false;
    };
    let Some(bundle) = vm.typing_registry.get_pool(metadata.pool).map(|loaded| &loaded.bundle) else {
        return false;
    };
    let Some(record) = bundle.declarations.get(metadata.record.0 as usize) else {
        return false;
    };
    match record.generic_signature {
        Some(id) => bundle.generic_signatures.get(id.0 as usize).is_some_and(|sig| sig.parameters.is_empty()),
        None => true,
    }
}

fn monomorphic_declaration_owner_needs_runtime_specialization(
    vm: &VM,
    pool: crate::typing::handle::MetadataPoolId,
    record: &telos_type_meta::declaration::CallableSemanticRecord,
) -> bool {
    let StableCallableOwnerRef::Declaration(owner) = &record.callable.owner else {
        return true;
    };
    if owner.is_synthetic_module_owner() {
        return false;
    }
    let Some(metadata) = vm.typing_registry.lookup_declaration_metadata(owner) else {
        return true;
    };
    let Some(loaded) = vm.typing_registry.get_pool(metadata.pool) else {
        return true;
    };
    let Some(declaration) = loaded.bundle.declarations.get(metadata.record.0 as usize) else {
        return true;
    };
    if declaration.generic_signature.is_some() || declaration.flags.is_trait {
        return true;
    }

    let Some(callable) = stable_callable_id_without_type_adapter(vm, &record.callable) else {
        return true;
    };
    let snapshot = callable_semantic_snapshot(&vm.typing_registry, pool, Some(&callable));
    snapshot
        .and_then(|snapshot| snapshot.callable_definitions.get(&callable))
        .and_then(|definition| definition.inherent_body_context.as_ref())
        .is_some()
}

/// Returns whether `leaf_method`'s own callable generic signature requires a
/// runtime type or conformance environment.
///
/// Mirrors `compile.rs::runtime_type_root_for_static_argument`: row
/// parameters (`KindNode::RecordRow`, `KindNode::Row`) carry no runtime
/// type-environment slot, so an unconstrained row-polymorphic callable does
/// not need runtime generic inference when invoked without a static recipe.
pub(crate) fn callable_signature_requires_runtime_environment(vm: &VM, leaf_method: ObjRef) -> bool {
    let Some(callable_ref) = vm.typing_registry.method_semantics.get(leaf_method) else {
        return false;
    };
    let Some(loaded) = vm.typing_registry.get_pool(callable_ref.pool) else {
        return false;
    };
    let Some(record) = loaded.bundle.callables.get(callable_ref.record.0 as usize) else {
        return false;
    };
    let Some(sig_id) = record.generic_signature else {
        return false;
    };
    let Some(sig) = loaded.bundle.generic_signatures.get(sig_id.0 as usize) else {
        return true;
    };
    if !sig.constraints.is_empty() {
        return true;
    }
    sig.parameters.iter().any(|param_id| {
        loaded
            .bundle
            .parameters
            .iter()
            .find(|candidate| &candidate.id == param_id)
            .and_then(|candidate| loaded.bundle.kinds.get(candidate.kind.0 as usize))
            .is_none_or(|kind| {
                !matches!(
                    kind.node,
                    telos_type_meta::kind::KindNode::RecordRow | telos_type_meta::kind::KindNode::Row { .. }
                )
            })
    })
}

/// Fast-path predicate telling dynamic/unchecked dispatch whether `leaf_method`
/// may need runtime owner specialization or conformance environment construction
/// when invoked without a static `RuntimeCallEnvironmentRecipe`.
pub(crate) fn method_requires_runtime_environment(vm: &VM, receiver: Value, leaf_method: ObjRef) -> bool {
    let Some(callable_ref) = vm.typing_registry.method_semantics.get(leaf_method) else {
        return false;
    };
    let Some(loaded) = vm.typing_registry.get_pool(callable_ref.pool) else {
        return false;
    };
    let Some(record) = loaded.bundle.callables.get(callable_ref.record.0 as usize) else {
        return false;
    };
    if callable_signature_requires_runtime_environment(vm, leaf_method) {
        return true;
    }
    match &record.callable.owner {
        StableCallableOwnerRef::Declaration(decl) if !decl.is_synthetic_module_owner() => {
            if let Some(meta) = vm.typing_registry.lookup_declaration_metadata(decl)
                && let Some(pool) = vm.typing_registry.get_pool(meta.pool)
                && let Some(decl_rec) = pool.bundle.declarations.get(meta.record.0 as usize)
                && decl_rec.generic_signature.is_some()
            {
                return true;
            }
            if let Some(obj) = vm.unwrap_existential(receiver).as_obj() {
                if vm.heap.retained_runtime_type(obj).is_some()
                    || vm.heap.constructor_evidence(obj).is_some_and(|e| e != RuntimeConformanceEnvironmentId::EMPTY)
                {
                    return true;
                }
            }
            let callable_identity = stable_callable_id_without_type_adapter(vm, &record.callable);
            if let Some(snapshot) = callable_semantic_snapshot(&vm.typing_registry, callable_ref.pool, callable_identity.as_ref()) {
                // Only an identity lookup is needed here. Constructing a full
                // runtime type adapter interns metadata for every installed
                // package, turning ordinary method calls into whole-world work.
                if let Some(cid) = callable_identity {
                    if snapshot
                        .callable_definitions
                        .get(&cid)
                        .and_then(|def| def.inherent_body_context.as_ref())
                        .is_some()
                    {
                        return true;
                    }
                    if cid.side == DispatchSide::Instance
                        && let CallableOwnerId::Declaration(trait_decl) = &cid.owner
                        && snapshot.trait_surfaces.contains(trait_decl)
                    {
                        return true;
                    }
                }
            }
            false
        }
        StableCallableOwnerRef::Variant(_) | StableCallableOwnerRef::Conformance(_) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::compile::{EntrySelection, ProgramCompiler};
    use std::sync::Arc;
    use telos_semantic::metadata::stable_identity::to_stable_callable;

    #[test]
    fn runtime_goal_and_existential_pack_use_the_value_case_and_the_applied_owner() {
        use telos_semantic::metadata::stable_identity::to_stable_declaration;

        let source = r#"
trait CaseTag { tag -> Int }
trait PacketTag { label -> Int }
data Packet<T> {
  Value(_ item: T)
  Empty
}
impl CaseTag for Packet<Int>::Value(_) { tag -> Int { 1 } }
impl<T> PacketTag for Packet<T> { label -> Int { 2 } }
let item = Packet<Int>::Value(7)
let empty = Packet<Int>::Empty
let other = Packet<String>::Value("seven")
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("case and sum witnesses");
        let snapshot = program.semantic_snapshot.as_ref().expect("semantic authority");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("packet values");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        for (name, case_matches) in [("item", true), ("empty", false), ("other", false)] {
            let symbol = vm.interner.find(name).expect("fixture symbol");
            let value = vm.heap.module(module).get(symbol).expect("fixture binding");
            let subject = value_receiver_runtime_type(&mut vm, value);
            for (tag, expected) in [("CaseTag", case_matches), ("PacketTag", true)] {
                let (declaration, _) = snapshot.trait_surfaces.iter().find(|(id, _)| id.name.as_ref() == tag).expect("fixture trait");
                let stable = to_stable_declaration(declaration);
                assert_eq!(
                    check_runtime_conformance_constraint(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, subject, &stable, &[]),
                    Some(expected),
                    "{name} |= {tag}"
                );
                let goal = TraitRef::new(declaration.clone(), []);
                let evidence = prove_runtime_existential_evidence(&mut vm, value, &goal, "packet pack").expect("runtime conformance query");
                assert_eq!(evidence.is_some(), expected, "pack {name} as any {tag}");
            }
        }
    }

    /// Marker traits have no executable witness slots. A dynamic activation
    /// must nevertheless prove them, including when the subject is unresolved.
    #[test]
    fn zero_slot_conformance_requires_runtime_proof() {
        let source = r#"
trait Marker {}
class Granted() {}
impl Marker for Granted {}
class Denied() {}
class Checker() {
    check<T>(_ value: T) -> Int where T |= Marker { 7 }
}
let granted = Granted()
let denied = Denied()
let checker = Checker()
let checked = checker.check(granted)
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("marker trait fixture compiles");
        let snapshot = program.semantic_snapshot.as_ref().expect("semantic authority");
        let callable = snapshot
            .callable_signatures()
            .iter()
            .map(|(id, _)| to_stable_callable(id))
            .find(|id| id.selector.as_ref() == "check(_)")
            .expect("marker-bound callable");
        let metadata = program.semantic_metadata.as_ref().expect("runtime metadata").clone();
        let record = metadata
            .callables
            .iter()
            .position(|record| record.callable == callable)
            .expect("marker-bound callable record");
        let signature = metadata.callables[record].generic_signature.expect("generic signature");
        let parameter = metadata.generic_signatures[signature.0 as usize].parameters[0].clone();

        let mut vm = VM::new();
        vm.run_compiled(&program).expect("compiler-projected marker call executes");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let get = |vm: &VM, name: &str| {
            let symbol = vm.interner.find(name).expect("fixture symbol");
            vm.heap.module(module).get(symbol).expect("fixture binding")
        };
        assert_eq!(get(&vm, "checked").as_int(), Some(7));
        let checker = get(&vm, "checker");
        let selector = vm.get_or_intern("check(_)");
        let method = vm.heap.class(checker.class(&vm)).get_method(selector).expect("checker method");
        let granted = get(&vm, "granted");
        let denied = get(&vm, "denied");
        let granted_type = value_receiver_runtime_type(&mut vm, granted);
        let denied_type = value_receiver_runtime_type(&mut vm, denied);
        let granted_env = vm
            .runtime_type_environments
            .intern(RuntimeTypeEnvironment::new(vec![(parameter.clone(), granted_type)]));
        let denied_env = vm.runtime_type_environments.intern(RuntimeTypeEnvironment::new(vec![(parameter, denied_type)]));
        let empty = RuntimeConformanceEnvironmentId::EMPTY;
        assert_eq!(
            resolve_runtime_conformance_environment(&mut vm, method, Some(checker), granted_env, empty, "marker positive")
                .expect("dynamic activation proves the marker obligation"),
            empty,
        );
        assert!(resolve_runtime_conformance_environment(&mut vm, method, Some(checker), denied_env, empty, "marker negative").is_err());
        let unrelated = vm
            .runtime_conformance_environments
            .intern(RuntimeConformanceEnvironment::new(vec![Some(RuntimeConformanceSlot::direct(
                method,
                RuntimeTypeEnvironmentId::EMPTY,
                empty,
            ))]));
        assert!(
            resolve_runtime_conformance_environment(&mut vm, method, Some(checker), RuntimeTypeEnvironmentId::EMPTY, unrelated, "unresolved marker").is_err(),
            "unrelated caller evidence must not discharge a zero-slot obligation"
        );

        // Exercise the metadata-only branch independently. No semantic
        // snapshot is installed; the caller's unrelated slot is not evidence
        // of the bounded callable's marker obligation.
        let (mut vm, method, unrelated) = marker_method(metadata, record);
        assert!(vm.typing_registry.semantic_snapshots().next().is_none());
        assert!(
            resolve_runtime_conformance_environment(&mut vm, method, None, RuntimeTypeEnvironmentId::EMPTY, unrelated, "metadata-only marker").is_err(),
            "metadata-only dynamic activation must not transfer an unrelated environment"
        );
    }

    fn marker_method(metadata: Arc<telos_type_meta::bundle::SemanticMetadataBundle>, record: usize) -> (VM, ObjRef, RuntimeConformanceEnvironmentId) {
        let empty = RuntimeConformanceEnvironmentId::EMPTY;
        let mut vm = VM::new_kernel();
        let pool = vm.typing_registry.register_pool(crate::typing::loader::LoadedSemanticMetadata::new(
            crate::typing::handle::MetadataPoolId(0),
            metadata,
        ));
        let selector = vm.get_or_intern("check(_)");
        let method = vm
            .heap
            .alloc(crate::heap::Object::Method(Box::new(crate::method::MethodObject::new_single_positional(
                selector,
                crate::method::SignatureKind::Method(1),
                crate::method::MethodKind::RouteHead,
            ))));
        vm.typing_registry.method_semantics.insert(
            method,
            crate::typing::side_table::RuntimeCallableRef {
                pool,
                record: telos_type_meta::declaration::CallableRecordId(record as u32),
            },
        );
        let unrelated = vm
            .runtime_conformance_environments
            .intern(RuntimeConformanceEnvironment::new(vec![Some(RuntimeConformanceSlot::direct(
                method,
                RuntimeTypeEnvironmentId::EMPTY,
                empty,
            ))]));
        (vm, method, unrelated)
    }

    #[test]
    fn missing_callable_identity_is_an_error_only_when_layout_is_needed() {
        use crate::error::PhError;
        use crate::typing::handle::MetadataPoolId;
        use crate::typing::loader::LoadedSemanticMetadata;
        use crate::typing::registry::ArtifactReceiverAuthority;

        let source = "trait Marker {}\nclass Subject() { check<T>(_ x: T) -> Int where T |= Marker { 1 } }";
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile bounded method");
        let snapshot = program.semantic_snapshot.as_ref().expect("source snapshot");
        let mut metadata = program.semantic_metadata.as_ref().expect("metadata").clone();
        let record = metadata
            .callables
            .iter()
            .position(|r| r.callable.selector.as_ref() == "check(_)")
            .expect("method");
        let original = metadata.clone();
        // Model an unprojectable identity without changing the constraint.
        Arc::make_mut(&mut metadata).callables[record].callable.selector = "".into();
        let (mut vm, method, projected) = marker_method(metadata, record);
        let valid = &original.callables[record].callable;
        let StableCallableOwnerRef::Declaration(owner) = &valid.owner else {
            panic!("expected a declaration method");
        };
        vm.typing_registry.register_module_identity(program.entry.clone(), owner.module.clone());
        assert!(RuntimeTypes::callable_identity(&vm.typing_registry, valid).is_some());
        let empty = RuntimeConformanceEnvironmentId::EMPTY;
        let types = RuntimeTypeEnvironmentId::EMPTY;
        let complete = |vm: &mut VM, types, evidence| complete_runtime_conformance_environment(vm, method, None, types, evidence, empty, "identity");

        // Without a usable snapshot, checked projections survive. Unprojected
        // bounded calls still need proof, even for zero-slot marker traits.
        assert_eq!(complete(&mut vm, types, projected).unwrap(), projected);
        assert!(matches!(
            complete(&mut vm, types, empty),
            Err(PhError::Runtime(RuntimeError::Message(message))) if message.contains("required conformance authority is unavailable")
        ));

        vm.typing_registry
            .register_pool(LoadedSemanticMetadata::new(MetadataPoolId(1), original).with_semantic_snapshot(Some(snapshot.clone())));
        vm.typing_registry
            .publish_artifact_receiver_authority(ArtifactReceiverAuthority {
                anchor: snapshot.clone(),
                owners: Default::default(),
                generations: Box::new([snapshot.clone()]),
                composed: Default::default(),
            })
            .expect("installed authority");
        assert!(matches!(
            complete(&mut vm, RuntimeTypeEnvironmentId(u32::MAX), projected),
            Err(PhError::Runtime(RuntimeError::Internal(message))) if message == "identity: missing final runtime type environment"
        ));
        assert!(matches!(
            complete(&mut vm, types, projected),
            Err(PhError::Runtime(RuntimeError::Internal(message))) if message == "identity: could not convert callable identity"
        ));
    }

    #[test]
    fn callable_identity_selects_the_defining_pool_over_a_local_signature() {
        use crate::typing::handle::MetadataPoolId;
        use crate::typing::loader::LoadedSemanticMetadata;

        // An admitted inherent impl contributes both a definition and a signature.
        let source = "class Subject {}\nimpl Subject { Self.probe() -> Int { 1 } }";
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile method");
        let definition = program.semantic_snapshot.as_ref().expect("source snapshot");
        let metadata = program.semantic_metadata.as_ref().expect("metadata");
        let stable = &metadata
            .callables
            .iter()
            .find(|r| r.callable.selector.as_ref() == "probe()")
            .expect("method")
            .callable;
        let signature = Arc::new(definition.as_ref().clone().with_callable_definitions(Default::default()));
        let mut registry = RuntimeTypingRegistry::new();
        let StableCallableOwnerRef::Declaration(owner) = &stable.owner else {
            panic!("expected a declaration method");
        };
        registry.register_module_identity(program.entry.clone(), owner.module.clone());
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), metadata.clone()).with_semantic_snapshot(Some(definition.clone())));
        let preferred =
            registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(1), metadata.clone()).with_semantic_snapshot(Some(signature.clone())));
        let identity = RuntimeTypes::callable_identity(&registry, stable).expect("projected identity");
        assert!(definition.callable_definitions.contains_key(&identity));
        assert!(signature.callable_signatures.get(&identity).is_some());
        let selected = callable_semantic_snapshot(&registry, preferred, Some(&identity)).expect("authority");
        assert!(Arc::ptr_eq(selected, definition));
        assert!(crate::modules::compile::callable_generic_evidence(selected, &identity).is_ok());
    }

    #[test]
    fn receiver_self_specialization_preserves_only_exact_receivers() {
        let source = r#"
class ReceiverBox<T> {
    init Self() {}
    boxSelfProbe() -> Int { 1 }
}
class ReceiverPlain {
    init Self() {}
    plainSelfProbe() -> Int { 2 }
}
base class ReceiverBase {
    init Self() {}
    baseSelfProbe() -> Int { 3 }
}
class ReceiverChild<T> is ReceiverBase {
    init Self() { super() }
}
let appliedReceiver = ReceiverBox<Int>()
let plainReceiver = ReceiverPlain()
let appliedChildReceiver = ReceiverChild<Int>()
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("receiver Self fixture compiles");
        let snapshot = program.semantic_snapshot.as_ref().expect("fixture retains semantic authority");
        let find_callable = |selector: &str| {
            snapshot
                .callable_signatures()
                .iter()
                .map(|(id, _)| to_stable_callable(id))
                .find(|callable| callable.selector.as_ref().split('\u{1f}').next() == Some(selector))
                .expect("fixture callable has canonical identity")
        };
        let generic_callable = find_callable("boxSelfProbe()");
        let plain_callable = find_callable("plainSelfProbe()");
        let base_callable = find_callable("baseSelfProbe()");
        let StableCallableOwnerRef::Declaration(base_owner) = &base_callable.owner else {
            panic!("inherited probe must retain its declaration owner");
        };
        assert_eq!(base_owner.path.last().map(|name| name.as_ref()), Some("ReceiverBase"));
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("materialize receiver Self fixture");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let get = |vm: &VM, name: &str| {
            let symbol = vm.interner.find(name).expect("fixture symbol");
            vm.heap.module(module).get(symbol).expect("fixture binding")
        };
        let applied_value = get(&vm, "appliedReceiver");
        let plain_value = get(&vm, "plainReceiver");
        let applied_child_value = get(&vm, "appliedChildReceiver");
        let box_class = get(&vm, "ReceiverBox").as_obj().expect("generic declaration object");
        let child_class = get(&vm, "ReceiverChild").as_obj().expect("generic subclass declaration object");
        let applied = value_receiver_runtime_type(&mut vm, applied_value);
        let bare = inspect::nominal_overlay(&mut vm.runtime_typing_context, box_class);
        let plain = value_receiver_runtime_type(&mut vm, plain_value);
        let applied_child = value_receiver_runtime_type(&mut vm, applied_child_value);
        let bare_child = inspect::nominal_overlay(&mut vm.runtime_typing_context, child_class);
        assert!(!crate::typing::identity::equivalent(
            &vm.runtime_typing_context,
            &vm.typing_registry,
            applied,
            bare
        ));
        assert!(
            !crate::typing::identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, applied_child, bare_child),
            "generic subclass construction must preserve its applied runtime type"
        );

        let generic = vm
            .typing_registry
            .lookup_callable_metadata(&generic_callable)
            .expect("generic callable metadata");
        let monomorphic = vm
            .typing_registry
            .lookup_callable_metadata(&plain_callable)
            .expect("monomorphic callable metadata");
        for (metadata, receiver, expected) in [
            (generic, applied, Some(applied)),
            (generic, bare, None),
            (monomorphic, plain, Some(plain)),
            // Repeat to exercise the specialization cache as well as its producer.
            (generic, applied, Some(applied)),
            (generic, bare, None),
        ] {
            let specialized =
                specialize_callable_ref_environment(&mut vm, metadata.pool, metadata.record, Some(receiver), &[], true, "receiver Self regression")
                    .expect("receiver owner specialization");
            assert_eq!(specialized.type_env.self_type, expected);
        }

        let inherited = vm.typing_registry.lookup_callable_metadata(&base_callable).expect("base callable metadata");
        for (receiver, expected) in [(applied_child, Some(applied_child)), (bare_child, None)] {
            let specialized = specialize_callable_ref_environment(
                &mut vm,
                inherited.pool,
                inherited.record,
                Some(receiver),
                &[],
                true,
                "inherited receiver Self regression",
            )
            .expect("inherited owner specialization");
            assert_eq!(
                specialized.type_env.self_type, expected,
                "a monomorphic base method must preserve Self only for an exact applied generic subclass receiver"
            );
        }
    }
}
