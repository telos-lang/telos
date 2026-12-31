//! Builds source-owned `TypeDescriptor` data from a [`DescriptorPlan`].
//!
//! This is the VM stage of the shared reifier; the Universe-free stage is
//! [`crate::typing::descriptor_plan`]. Method and route signature reification
//! call [`reify_published_slot`] for parameter and return types.
//!
//! Every value is a Universe `intrinsic data` instance constructed through the
//! registered data and variant declarations. No runtime class is created for a
//! generic application, and no argument is inferred from a runtime class.
//!
//! Limits, all reported as an explicit [`MaterializeError`] and never
//! approximated:
//!
//! * `TypeConstructor` handles are weakly interned across reflection calls and
//!   rebuilt only after the cached heap generation is collected;
//! * declaration modules resolve through the stable-module runtime index, with
//!   a Universe-path fallback for primordial bootstrap;
//! * a constructor that is reached again while its own bounds are being built
//!   (an F-bounded parameter) is [`MaterializeError::CyclicConstructor`].

use std::collections::{HashMap, HashSet};

use crate::error::RuntimeError;
use crate::heap::{ArrayObject, ClassId, Object, VectorObject};
use crate::method::RuntimeAccessOrigin;
use crate::primitive::route_reflection::{
    construct_variant, positional_pack, surface_descriptor_empty, surface_descriptor_for_class, surface_descriptor_for_meta_surface,
    surface_descriptor_for_runtime_surface, universe_declaration,
};
use crate::typing::descriptor_plan::{
    BinderPlan, BoundPlan, CallablePlan, CallableSignaturePlan, ConstructorPlan, DescriptorPlan, FormPlan, GenericParameterPlan, KindPlan, ParameterPlan,
    PresencePlan, RecordFieldPlan, ReifyBlock, RestContractPlan, RestKindPlan, RowTailPlan, SignatureParameterPlan, StaticValuePlan, TypeParameterPlan,
    UnsupportedForm, VariancePlan, is_full_record_key_domain, plan_callable_signature, plan_constructor, plan_published_slot,
};
use crate::typing::handle::{MetadataPoolId, RuntimeCallableParameterRef, RuntimeCallableSignatureRef, RuntimeTypeRef};
use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument, RuntimeSurfaceRow};
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::Selector;
use telos_semantic::identity::DeclarationId;
use telos_type_meta::bundle::SemanticMetadataBundle;
use telos_type_meta::declaration::PublishedTypeSlot;
use telos_type_meta::field_key::FieldKeyRef;
use telos_type_meta::identity::{StableDeclarationRef, StableProjectRef};
use telos_type_meta::scalar::StaticInt;
use telos_type_meta::static_value::StaticSequenceFamilyRef;
use telos_type_meta::type_node::{AnonymousRecordRemainderRef, StaticArgumentRef, StructuralMemberPresenceRef, SurfaceRowRef, TypeNode, TypeNodeId};

/// Why a published type could not become a `TypeDescriptor` value.
#[derive(Debug)]
pub enum MaterializeError {
    /// The published slot has no exact descriptor; see [`ReifyBlock`].
    Blocked(Box<ReifyBlock>),
    /// The metadata handle names a pool or record that is not loaded.
    MissingMetadata,
    /// The handle carries a receiver specialization, which is not applied to descriptors yet.
    SpecializedReceiver,
    /// A declaration's module has no live module object this stage can find.
    ModuleNotResolved(Box<StableDeclarationRef>),
    /// A constructor was reached while its own bounds were being built.
    CyclicConstructor(Box<StableDeclarationRef>),
    /// A singleton integer does not fit a runtime small integer.
    LargeSingleton,
    /// A field key kind that has no runtime value form here.
    UnsupportedFieldKey,
    /// A runtime type handle has no exact source-owned descriptor projection.
    UnsupportedRuntimeType(Box<str>),
    /// A Universe declaration or runtime operation failed.
    Runtime(RuntimeError),
}

impl From<RuntimeError> for MaterializeError {
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

impl From<ReifyBlock> for MaterializeError {
    fn from(block: ReifyBlock) -> Self {
        Self::Blocked(Box::new(block))
    }
}

type Outcome<T> = Result<T, MaterializeError>;

/// Reifies one published slot of `bundle` into a `TypeDescriptor` value.
///
/// Intermediate values are rooted on the VM stack for the duration of the call.
pub fn reify_published_slot(vm: &mut VM, bundle: &SemanticMetadataBundle, slot: &PublishedTypeSlot) -> Outcome<Value> {
    let plan = plan_published_slot(bundle, slot)?;
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        pool: crate::typing::MetadataPoolId(0),
        bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .descriptor(&plan);
    vm.stack.truncate(rooted);
    result
}

/// Reifies the declared type of one callable parameter.
pub fn reify_callable_parameter_type(vm: &mut VM, handle: RuntimeCallableParameterRef) -> Outcome<Value> {
    let (loaded, slot) = {
        let callable = reject_specialization(handle.callable)?;
        let loaded = vm.typing_registry.get_pool(callable.pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
        let record = loaded
            .bundle
            .callables
            .get(callable.record.0 as usize)
            .ok_or(MaterializeError::MissingMetadata)?;
        let parameter = record.parameters.get(handle.index as usize).ok_or(MaterializeError::MissingMetadata)?;
        let slot = parameter.ty.clone();
        (loaded, slot)
    };
    reify_published_slot(vm, &loaded.bundle, &slot)
}

/// Reifies the return type of one callable signature.
pub fn reify_callable_return_type(vm: &mut VM, handle: RuntimeCallableSignatureRef) -> Outcome<Value> {
    let callable = reject_specialization(handle)?;
    let loaded = vm.typing_registry.get_pool(callable.pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
    let slot = loaded
        .bundle
        .callables
        .get(callable.record.0 as usize)
        .ok_or(MaterializeError::MissingMetadata)?
        .return_type
        .clone();
    reify_published_slot(vm, &loaded.bundle, &slot)
}

/// Reifies the complete declaration-owned signature of one callable.
///
/// Unlike the legacy typing reflection path, this retains canonical generic
/// binder identity, assigned-value roles, exact rest lanes/contracts, the
/// declared return contract, and declaration-owned `const` state.
pub fn reify_callable_signature(vm: &mut VM, handle: RuntimeCallableSignatureRef) -> Outcome<Value> {
    reify_callable_signature_with_result_override(vm, handle, None, false)
}

/// Reifies one callable signature, optionally replacing the return contract
/// with a generated stub's transformed result type (XFORM-SHAPE-EXPOSED) and
/// optionally clearing `is_const` for generated proxy stubs (PROXY-NOT-CONST).
pub fn reify_callable_signature_with_result_override(
    vm: &mut VM,
    handle: RuntimeCallableSignatureRef,
    result_override: Option<RuntimeTypeRef>,
    force_non_const: bool,
) -> Outcome<Value> {
    let loaded = vm.typing_registry.get_pool(handle.pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
    let record = loaded
        .bundle
        .callables
        .get(handle.record.0 as usize)
        .cloned()
        .ok_or(MaterializeError::MissingMetadata)?;
    let mut plan = if let Some(recv_ty) = handle.specialization_receiver {
        plan_specialized_callable_signature(vm, handle, &loaded.bundle, &record, recv_ty)?
    } else {
        plan_callable_signature(&loaded.bundle, &record)?
    };
    if force_non_const || result_override.is_some() {
        // Generated proxy stubs are never const-eligible (PROXY-NOT-CONST).
        plan.is_const = false;
    }
    if let Some(ret_ref) = result_override {
        let instantiated_ret = if let Some(recv_ty) = handle.specialization_receiver {
            let spec = crate::typing::runtime_conformance::specialize_callable_ref_environment(
                vm,
                handle.pool,
                handle.record,
                Some(recv_ty),
                &[],
                false,
                "callable signature result specialization",
            )
            .map_err(|err| MaterializeError::Runtime(crate::error::RuntimeError::Message(err.to_string())))?;
            crate::typing::environment::instantiate_type_preserving_unbound(ret_ref, &spec.type_env, &mut vm.runtime_typing_context, &vm.typing_registry)
                .unwrap_or(ret_ref)
        } else {
            ret_ref
        };
        let binder_owner = telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(record.callable.clone());
        if let Ok(rt_plan) = runtime_plan_with_binder(vm, instantiated_ret, Some(&binder_owner), 0)
            && let Ok(desc_plan) = runtime_plan_to_descriptor(rt_plan)
        {
            plan.result = desc_plan;
            let rooted = vm.stack.len();
            let result = Materializer {
                vm,
                pool: loaded.id,
                bundle: &loaded.bundle,
                constructors: HashMap::new(),
                in_progress: HashSet::new(),
            }
            .reflected_callable_signature_with_result(&plan, None);
            vm.stack.truncate(rooted);
            return result;
        }
        let rooted = vm.stack.len();
        let result = (|| -> Outcome<Value> {
            let value = reify_runtime_type(vm, instantiated_ret)?;
            vm.stack.push(value);
            Materializer {
                vm,
                pool: loaded.id,
                bundle: &loaded.bundle,
                constructors: HashMap::new(),
                in_progress: HashSet::new(),
            }
            .reflected_callable_signature_with_result(&plan, Some(value))
        })();
        vm.stack.truncate(rooted);
        return result;
    }
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        pool: loaded.id,
        bundle: &loaded.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .reflected_callable_signature_with_result(&plan, None);
    vm.stack.truncate(rooted);
    result
}

/// Reifies the canonical `TypeConstructor` handle of one declaration.
///
/// Constructor materialization is kept separate from application reification so
/// route origins and declaration reflection can name the declaration itself
/// without manufacturing a concrete application.
pub fn reify_type_constructor(vm: &mut VM, declaration: &StableDeclarationRef) -> Outcome<Value> {
    let loaded = if let Some(metadata) = vm.typing_registry.lookup_declaration_metadata(declaration) {
        vm.typing_registry.get_pool(metadata.pool).cloned().ok_or(MaterializeError::MissingMetadata)?
    } else {
        vm.typing_registry.pools().last().cloned().ok_or(MaterializeError::MissingMetadata)?
    };
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        pool: loaded.id,
        bundle: &loaded.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .constructor(declaration);
    vm.stack.truncate(rooted);
    result
}

/// Reifies the canonical synthetic behavior type of one live module.
///
/// Module functions use a declaration-shaped `<module-behavior>` owner for
/// callable identity, but that owner is intentionally absent from the nominal
/// declaration table. The runtime behavior class is nevertheless canonical and
/// is the holder required by method reflection and `unimplemented()`.
pub fn reify_synthetic_module_behavior(vm: &mut VM, owner: &StableDeclarationRef, module: crate::heap::ObjRef, holder: crate::heap::ClassId) -> Outcome<Value> {
    debug_assert!(owner.is_synthetic_module_owner());
    let rooted = vm.stack.len();
    let result = (|| -> Outcome<Value> {
        let constructor = if let Some(cached) = vm.typing_registry.type_constructor_handle(owner) {
            if vm.heap.try_get(cached).is_some() {
                Value::obj(cached)
            } else {
                vm.typing_registry.evict_type_constructor(owner);
                let display_name = vm.heap.class(holder).name.clone();
                let name = Value::symbol(vm.get_or_intern(&display_name));
                let form = construct_variant(vm, &descriptor_owner("DeclarationForm"), "Class", vec![Value::bool(false)])?;
                vm.stack.push(form);
                let parameters = positional_pack(vm, Vec::new())
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(format!("module behavior parameter pack failed: {error:?}"))))?;
                vm.stack.push(parameters);
                let constructor = vm.construct_registered_data_named(
                    &descriptor_owner("TypeConstructor"),
                    [("name", name), ("module", Value::obj(module)), ("form", form), ("parameters", parameters)],
                )?;
                vm.stack.push(constructor);
                if let Some(object) = constructor.as_obj() {
                    vm.typing_registry.cache_type_constructor(owner.clone(), object);
                }
                constructor
            }
        } else {
            let display_name = vm.heap.class(holder).name.clone();
            let name = Value::symbol(vm.get_or_intern(&display_name));
            let form = construct_variant(vm, &descriptor_owner("DeclarationForm"), "Class", vec![Value::bool(false)])?;
            vm.stack.push(form);
            let parameters = positional_pack(vm, Vec::new())
                .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(format!("module behavior parameter pack failed: {error:?}"))))?;
            vm.stack.push(parameters);
            let constructor = vm.construct_registered_data_named(
                &descriptor_owner("TypeConstructor"),
                [("name", name), ("module", Value::obj(module)), ("form", form), ("parameters", parameters)],
            )?;
            vm.stack.push(constructor);
            if let Some(object) = constructor.as_obj() {
                vm.typing_registry.cache_type_constructor(owner.clone(), object);
            }
            constructor
        };

        vm.stack.push(constructor);
        let arguments = positional_pack(vm, Vec::new())
            .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(format!("module behavior argument pack failed: {error:?}"))))?;
        vm.stack.push(arguments);
        Ok(construct_variant(
            vm,
            &descriptor_owner("TypeDescriptor"),
            "Applied",
            vec![constructor, arguments],
        )?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Reifies a declaration as the open nominal type seen from its own binder.
/// Generic parameters are represented by declaration-owned parameter identity;
/// no runtime class inspection is used to infer arguments.
pub fn reify_declaration_type(vm: &mut VM, declaration: &StableDeclarationRef) -> Outcome<Value> {
    let metadata = vm
        .typing_registry
        .lookup_declaration_metadata(declaration)
        .ok_or(MaterializeError::MissingMetadata)?;
    let loaded = vm.typing_registry.get_pool(metadata.pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
    let constructor = plan_constructor(&loaded.bundle, declaration)?;
    let arguments = (0..constructor.parameters.len())
        .map(|index| DescriptorPlan::Parameter {
            owner: declaration.clone(),
            index: index as u32,
        })
        .collect();
    let plan = DescriptorPlan::Applied {
        head: declaration.clone(),
        arguments,
    };
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        pool: loaded.id,
        bundle: &loaded.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .descriptor(&plan);
    vm.stack.truncate(rooted);
    result
}

/// Reifies one live runtime type handle into the source-owned
/// `TypeDescriptor` algebra.
///
/// Base handles use the durable metadata planner directly, with runtime
/// extensions for `Surface`, `RecursiveSurface`, `SurfaceOf`, and generated
/// proxy classes (`TypeDescriptor::Generated`). Unsupported forms fail closed
/// rather than falling back to display-name reconstruction.
fn runtime_type_pool(handle: RuntimeTypeRef) -> crate::typing::MetadataPoolId {
    match handle {
        RuntimeTypeRef::Base { pool, .. } => pool,
        RuntimeTypeRef::Overlay(_) => crate::typing::MetadataPoolId(0),
    }
}

pub fn reify_runtime_type(vm: &mut VM, handle: RuntimeTypeRef) -> Outcome<Value> {
    let plan = runtime_plan(vm, handle, 0)?;
    reify_runtime_plan(vm, runtime_type_pool(handle), &plan)
}

/// Reifies one closed or open declaration-scoped [`crate::typing::RuntimeTypeRecipe`]
/// into a `TypeDescriptor` value (preserving declaration type parameters).
pub(crate) fn reify_runtime_type_recipe(vm: &mut VM, recipe: crate::typing::RuntimeTypeRecipe) -> Outcome<Value> {
    let handle = match recipe {
        crate::typing::RuntimeTypeRecipe::Closed(handle) | crate::typing::RuntimeTypeRecipe::Template(handle) => handle,
    };
    if let RuntimeTypeRef::Base { pool, node } = handle {
        let loaded = vm.typing_registry.get_pool(pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
        let slot = PublishedTypeSlot::Known {
            form: node,
            authority: telos_type_meta::declaration::PublishedTypeAuthority::DeclaredAnnotation,
        };
        if let Ok(value) = reify_published_slot(vm, &loaded.bundle, &slot) {
            return Ok(value);
        }
    }
    reify_runtime_type(vm, handle)
}

/// Reifies one callable runtime type handle directly as a `CallableSignature`
/// value, preserving nested `Surface`/`Generated`/`SurfaceOf` parameter or
/// return descriptors.
pub(crate) fn reify_runtime_type_callable_signature(vm: &mut VM, handle: RuntimeTypeRef) -> Outcome<Value> {
    let plan = runtime_plan(vm, handle, 0)?;
    let pool = runtime_type_pool(handle);
    let bundle = vm
        .typing_registry
        .get_pool(pool)
        .or_else(|| vm.typing_registry.pools().first())
        .cloned()
        .ok_or(MaterializeError::MissingMetadata)?;
    let rooted = vm.stack.len();
    let result = {
        let mut materializer = Materializer {
            vm,
            pool: bundle.id,
            bundle: &bundle.bundle,
            constructors: HashMap::new(),
            in_progress: HashSet::new(),
        };
        match &plan {
            RuntimePlan::Descriptor(DescriptorPlan::Callable(callable)) => materializer.callable_signature(callable),
            RuntimePlan::Callable { parameters, result } => materializer.runtime_callable_signature(parameters, result),
            _ => Err(MaterializeError::UnsupportedRuntimeType("surface route arm signature is not a Callable".into())),
        }
    };
    vm.stack.truncate(rooted);
    result
}

/// Materializes one already-authoritative descriptor plan through the same
/// source-owned Universe data algebra used by metadata/runtime reification.
pub(crate) fn reify_descriptor_plan(vm: &mut VM, pool: crate::typing::MetadataPoolId, plan: &DescriptorPlan) -> Outcome<Value> {
    let bundle = vm
        .typing_registry
        .get_pool(pool)
        .or_else(|| vm.typing_registry.pools().first())
        .cloned()
        .ok_or(MaterializeError::MissingMetadata)?;
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        pool: bundle.id,
        bundle: &bundle.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .descriptor(plan);
    vm.stack.truncate(rooted);
    result
}

fn reify_runtime_plan(vm: &mut VM, pool: crate::typing::MetadataPoolId, plan: &RuntimePlan) -> Outcome<Value> {
    if let RuntimePlan::Descriptor(descriptor) = plan {
        return reify_descriptor_plan(vm, pool, descriptor);
    }
    let bundle = vm
        .typing_registry
        .get_pool(pool)
        .or_else(|| vm.typing_registry.pools().first())
        .cloned()
        .ok_or(MaterializeError::MissingMetadata)?;
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        pool: bundle.id,
        bundle: &bundle.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .runtime_descriptor(plan);
    vm.stack.truncate(rooted);
    result
}

static NEXT_METADATA_SEQUENCE_UID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Backing store for a lazy `MetadataTupleObject`, owned via `Arc` so GC reclaims
/// unused sequences automatically without unbounded VM vector growth.
#[derive(Clone)]
pub(crate) enum MetadataSequenceBacking {
    Descriptors(std::sync::Arc<[DescriptorPlan]>),
    Runtime(std::sync::Arc<[RuntimePlan]>),
}

/// Committed immutable metadata sequence owned by one or more `MetadataTupleObject`s.
#[derive(Clone)]
pub struct MetadataSequence {
    pub(crate) uid: u64,
    pub(crate) pool: crate::typing::MetadataPoolId,
    pub(crate) viewer_module: Option<crate::heap::ObjRef>,
    pub(crate) backing: MetadataSequenceBacking,
}

impl std::fmt::Debug for MetadataSequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MetadataSequence")
            .field("uid", &self.uid)
            .field("pool", &self.pool)
            .field("len", &self.len())
            .finish()
    }
}

impl MetadataSequence {
    pub(crate) fn new(pool: crate::typing::MetadataPoolId, viewer_module: Option<crate::heap::ObjRef>, backing: MetadataSequenceBacking) -> Self {
        let uid = NEXT_METADATA_SEQUENCE_UID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            uid,
            pool,
            viewer_module,
            backing,
        }
    }

    pub(crate) fn len(&self) -> usize {
        match &self.backing {
            MetadataSequenceBacking::Descriptors(plans) => plans.len(),
            MetadataSequenceBacking::Runtime(plans) => plans.len(),
        }
    }
}

/// Materializes one element of a committed [`MetadataSequence`] on demand,
/// consulting the ABA-safe GC-weak cache first and incrementing
/// `VM::metadata_element_reifications` on cache miss.
pub(crate) fn materialize_metadata_tuple_element(vm: &mut VM, sequence: &MetadataSequence, index: u32) -> crate::error::PhResult<Value> {
    if let Some(&cached) = vm.metadata_element_cache.get(&(sequence.uid, index)) {
        if cached.gc_obj_ref().is_none_or(|id| vm.heap.try_get(id).is_some()) {
            return Ok(cached);
        }
        vm.metadata_element_cache.remove(&(sequence.uid, index));
    }
    enum SelectedPlan {
        Descriptor(DescriptorPlan),
        Runtime(RuntimePlan),
    }
    let selected = match &sequence.backing {
        MetadataSequenceBacking::Descriptors(plans) => plans
            .get(index as usize)
            .cloned()
            .map(SelectedPlan::Descriptor)
            .ok_or_else(|| RuntimeError::Internal("metadata descriptor sequence index out of bounds".into()))?,
        MetadataSequenceBacking::Runtime(plans) => plans
            .get(index as usize)
            .cloned()
            .map(SelectedPlan::Runtime)
            .ok_or_else(|| RuntimeError::Internal("metadata descriptor sequence index out of bounds".into()))?,
    };
    crate::vm_counter!(vm, tuple.metadata_element_reifications);
    let outcome = match selected {
        SelectedPlan::Descriptor(plan) => reify_descriptor_plan(vm, sequence.pool, &plan),
        SelectedPlan::Runtime(plan) => reify_runtime_plan(vm, sequence.pool, &plan),
    };
    let value = outcome.map_err(|err| RuntimeError::Message(format!("metadata descriptor element materialization failed: {err:?}")))?;
    if vm.metadata_element_cache.len() >= 4096 {
        vm.metadata_element_cache.clear();
    }
    vm.metadata_element_cache.insert((sequence.uid, index), value);
    Ok(value)
}

/// Materializes all visible elements of a `MetadataTupleObject` into a rooted `Vec<Value>`.
pub(crate) fn materialize_metadata_tuple_all(vm: &mut VM, id: crate::heap::ObjRef) -> crate::error::PhResult<Vec<Value>> {
    let Some(meta) = vm.heap.as_metadata_tuple(id).cloned() else {
        return Err(RuntimeError::Internal("expected MetadataTupleObject".into()).into());
    };
    let mut out = Vec::with_capacity(meta.len as usize);
    let rooted = vm.stack.len();
    for offset in 0..meta.len {
        let val = match materialize_metadata_tuple_element(vm, &meta.sequence, meta.start + offset) {
            Ok(val) => val,
            Err(err) => {
                vm.stack.truncate(rooted);
                return Err(err);
            }
        };
        vm.stack.push(val);
        out.push(val);
    }
    vm.stack.truncate(rooted);
    Ok(out)
}

fn validate_descriptor_plan(
    vm: &VM,
    bundle: &SemanticMetadataBundle,
    plan: &DescriptorPlan,
    in_progress: &mut HashSet<StableDeclarationRef>,
) -> Result<(), ()> {
    match plan {
        DescriptorPlan::Top | DescriptorPlan::Bottom | DescriptorPlan::BinderParameter { .. } => Ok(()),
        DescriptorPlan::Parameter { owner, .. } => validate_constructor(vm, bundle, owner, in_progress),
        DescriptorPlan::Applied { head, arguments } | DescriptorPlan::Existential { head, arguments } => {
            validate_constructor(vm, bundle, head, in_progress)?;
            for arg in arguments {
                validate_descriptor_plan(vm, bundle, arg, in_progress)?;
            }
            Ok(())
        }
        DescriptorPlan::Variant { sum, selector } => {
            if Selector::try_decode_exact(selector).is_err() {
                return Err(());
            }
            validate_descriptor_plan(vm, bundle, sum, in_progress)
        }
        DescriptorPlan::Tuple(shape) => {
            for (_, ty) in &shape.elements {
                validate_descriptor_plan(vm, bundle, ty, in_progress)?;
            }
            for tail in [&shape.positional_tail, &shape.labeled_tail] {
                if let TupleTailPlan::Typed(ty) = tail {
                    validate_descriptor_plan(vm, bundle, ty, in_progress)?;
                }
            }
            Ok(())
        }
        DescriptorPlan::Record { fields, .. } => {
            for field in fields {
                validate_descriptor_plan(vm, bundle, &field.ty, in_progress)?;
            }
            Ok(())
        }
        DescriptorPlan::Callable(callable) => {
            for param in &callable.parameters {
                match param {
                    ParameterPlan::Positional(ty) | ParameterPlan::Labeled { ty, .. } => {
                        validate_descriptor_plan(vm, bundle, ty, in_progress)?;
                    }
                    ParameterPlan::Rest { contract, .. } => match contract {
                        RestContractPlan::Unconstrained => {}
                        RestContractPlan::Element(ty) | RestContractPlan::Lane(ty) => validate_descriptor_plan(vm, bundle, ty, in_progress)?,
                    },
                }
            }
            validate_descriptor_plan(vm, bundle, &callable.result, in_progress)
        }
        DescriptorPlan::Union(members) | DescriptorPlan::Intersection(members) => {
            for member in members {
                validate_descriptor_plan(vm, bundle, member, in_progress)?;
            }
            Ok(())
        }
        DescriptorPlan::Meta(inner) => validate_descriptor_plan(vm, bundle, inner, in_progress),
        DescriptorPlan::Singleton(value) => validate_static_value_plan(vm, bundle, value, in_progress),
    }
}

fn validate_static_value_plan(
    _vm: &VM,
    _bundle: &SemanticMetadataBundle,
    plan: &StaticValuePlan,
    _in_progress: &mut HashSet<StableDeclarationRef>,
) -> Result<(), ()> {
    match plan {
        StaticValuePlan::Bool(_)
        | StaticValuePlan::Int(_)
        | StaticValuePlan::FloatBits(_)
        | StaticValuePlan::String(_)
        | StaticValuePlan::Symbol(_)
        | StaticValuePlan::Char(_)
        | StaticValuePlan::Unit => Ok(()),
        StaticValuePlan::Tuple(items) => items.iter().try_for_each(|v| validate_static_value_plan(_vm, _bundle, v, _in_progress)),
        StaticValuePlan::LabeledTuple { positionals, labeled } | StaticValuePlan::Pack { positionals, labeled } => {
            positionals.iter().try_for_each(|v| validate_static_value_plan(_vm, _bundle, v, _in_progress))?;
            labeled.iter().try_for_each(|(_, v)| validate_static_value_plan(_vm, _bundle, v, _in_progress))
        }
        StaticValuePlan::Sequence { elements, .. } => elements.iter().try_for_each(|v| validate_static_value_plan(_vm, _bundle, v, _in_progress)),
        StaticValuePlan::Record(fields) => fields.iter().try_for_each(|(_, v)| validate_static_value_plan(_vm, _bundle, v, _in_progress)),
        StaticValuePlan::Variant { .. } | StaticValuePlan::SelectorPattern(_) => Err(()),
    }
}

fn validate_constructor(
    vm: &VM,
    bundle: &SemanticMetadataBundle,
    declaration: &StableDeclarationRef,
    in_progress: &mut HashSet<StableDeclarationRef>,
) -> Result<(), ()> {
    if !in_progress.insert(declaration.clone()) {
        return Err(());
    }
    let declaration_bundle = vm
        .typing_registry
        .lookup_declaration_metadata(declaration)
        .and_then(|metadata| vm.typing_registry.get_pool(metadata.pool).cloned());
    let active_bundle = declaration_bundle.as_ref().map(|loaded| &*loaded.bundle).unwrap_or(bundle);
    let plan = match plan_constructor(active_bundle, declaration) {
        Ok(plan) => plan,
        Err(_) => {
            in_progress.remove(declaration);
            return Err(());
        }
    };
    let Some(module_id) = vm.typing_registry.runtime_module_identity(&plan.declaration.module) else {
        in_progress.remove(declaration);
        return Err(());
    };
    let Some(obj_id) = vm.module_registry.get(module_id).map(|m| m.object) else {
        in_progress.remove(declaration);
        return Err(());
    };
    let Some(crate::heap::Object::Module(module)) = vm.heap.try_get(obj_id) else {
        in_progress.remove(declaration);
        return Err(());
    };
    if vm.typing_registry.declaration_identity(&module.id, &plan.name).is_none() {
        in_progress.remove(declaration);
        return Err(());
    }
    for param in &plan.parameters {
        for bound in &param.bounds {
            match bound {
                BoundPlan::Subtype(ty) => {
                    if validate_descriptor_plan(vm, active_bundle, ty, in_progress).is_err() {
                        in_progress.remove(declaration);
                        return Err(());
                    }
                }
                BoundPlan::Conforms { head, arguments } => {
                    if validate_constructor(vm, active_bundle, head, in_progress).is_err() {
                        in_progress.remove(declaration);
                        return Err(());
                    }
                    for arg in arguments {
                        if validate_descriptor_plan(vm, active_bundle, arg, in_progress).is_err() {
                            in_progress.remove(declaration);
                            return Err(());
                        }
                    }
                }
            }
        }
    }
    in_progress.remove(declaration);
    Ok(())
}

fn validate_runtime_plan(vm: &VM, bundle: &SemanticMetadataBundle, plan: &RuntimePlan, in_progress: &mut HashSet<StableDeclarationRef>) -> Result<(), ()> {
    match plan {
        RuntimePlan::Descriptor(descriptor) => validate_descriptor_plan(vm, bundle, descriptor, in_progress),
        RuntimePlan::Generated(_) | RuntimePlan::SurfaceOf(_) => Ok(()),
        RuntimePlan::MetaSurface { .. } | RuntimePlan::RuntimeSurface(_) => Err(()),
        RuntimePlan::Applied { head, arguments, .. } => {
            validate_constructor(vm, bundle, head, in_progress)?;
            arguments.iter().try_for_each(|a| validate_runtime_plan(vm, bundle, a, in_progress))
        }
        RuntimePlan::Variant { sum, selector } => {
            if Selector::try_decode_exact(selector).is_err() {
                return Err(());
            }
            validate_runtime_plan(vm, bundle, sum, in_progress)
        }
        RuntimePlan::Tuple(shape) => {
            for (_, ty) in &shape.elements {
                validate_runtime_plan(vm, bundle, ty, in_progress)?;
            }
            for tail in [&shape.positional_tail, &shape.labeled_tail] {
                if let TupleTailPlan::Typed(ty) = tail {
                    validate_runtime_plan(vm, bundle, ty, in_progress)?;
                }
            }
            Ok(())
        }
        RuntimePlan::Union(members) | RuntimePlan::Intersection(members) => members.iter().try_for_each(|m| validate_runtime_plan(vm, bundle, m, in_progress)),
        RuntimePlan::Record { fields, .. } => fields.iter().try_for_each(|(_, ty, _)| validate_runtime_plan(vm, bundle, ty, in_progress)),
        RuntimePlan::Callable { parameters, result } => {
            for param in parameters {
                match param {
                    ParameterPlan::Positional(ty) | ParameterPlan::Labeled { ty, .. } => validate_runtime_plan(vm, bundle, ty, in_progress)?,
                    ParameterPlan::Rest { contract, .. } => match contract {
                        RestContractPlan::Unconstrained => {}
                        RestContractPlan::Element(ty) | RestContractPlan::Lane(ty) => validate_runtime_plan(vm, bundle, ty, in_progress)?,
                    },
                }
            }
            validate_runtime_plan(vm, bundle, result, in_progress)
        }
        RuntimePlan::Meta(inner) => validate_runtime_plan(vm, bundle, inner, in_progress),
    }
}

/// Materializes one exact durable static value from an installed metadata pool.
pub(crate) fn materialize_runtime_static_value(vm: &mut VM, value: crate::typing::environment::RuntimeStaticValueRef) -> Outcome<Value> {
    let loaded = vm.typing_registry.get_pool(value.pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
    let plan = crate::typing::descriptor_plan::plan_static_value_node(&loaded.bundle, value.node)?;
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        pool: loaded.id,
        bundle: &loaded.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .static_value(&plan);
    vm.stack.truncate(rooted);
    result
}

/// Canonical top type used by erased/unparameterized reflection contracts.
pub(crate) fn reify_top_descriptor(vm: &mut VM) -> Outcome<Value> {
    reify_descriptor_plan(vm, crate::typing::MetadataPoolId(0), &DescriptorPlan::Top)
}

const MAX_RUNTIME_DESCRIPTOR_DEPTH: usize = 128;

use super::descriptor_plan::{TupleShapePlan, TupleTailPlan, plan_pack_tail};

#[derive(Clone)]
pub(crate) enum RuntimePlan {
    Descriptor(DescriptorPlan),
    Generated(ClassId),
    SurfaceOf(RuntimeTypeRef),
    RuntimeSurface(RuntimeSurfaceRow),
    MetaSurface {
        pool: MetadataPoolId,
        row: SurfaceRowRef,
    },
    Applied {
        head: StableDeclarationRef,
        is_trait: bool,
        arguments: Vec<RuntimePlan>,
    },
    Variant {
        sum: Box<RuntimePlan>,
        selector: Box<str>,
    },
    Tuple(TupleShapePlan<RuntimePlan>),
    Union(Vec<RuntimePlan>),
    Intersection(Vec<RuntimePlan>),
    Record {
        fields: Vec<(FieldKeyRef, RuntimePlan, PresencePlan)>,
        tail: RowTailPlan,
    },
    Callable {
        parameters: Vec<ParameterPlan<RuntimePlan>>,
        result: Box<RuntimePlan>,
    },
    Meta(Box<RuntimePlan>),
}

fn runtime_plan(vm: &VM, handle: RuntimeTypeRef, depth: usize) -> Outcome<RuntimePlan> {
    runtime_plan_with_binder(vm, handle, None, depth)
}

fn runtime_plan_with_binder(
    vm: &VM,
    handle: RuntimeTypeRef,
    binder_owner: Option<&telos_type_meta::generic::StableTypeParameterOwnerRef>,
    depth: usize,
) -> Outcome<RuntimePlan> {
    if depth > MAX_RUNTIME_DESCRIPTOR_DEPTH {
        return Err(MaterializeError::UnsupportedRuntimeType(
            "runtime type descriptor depth exceeds the reflection limit".into(),
        ));
    }
    let next = depth + 1;
    match handle {
        RuntimeTypeRef::Base { pool, node } => plan_runtime_base_node_with_binder(vm, pool, node, binder_owner, depth),
        RuntimeTypeRef::Overlay(id) => {
            let node = vm
                .runtime_typing_context
                .overlay
                .type_node(id)
                .cloned()
                .ok_or_else(|| MaterializeError::UnsupportedRuntimeType("runtime overlay type is absent".into()))?;
            match node {
                RuntimeOverlayTypeNode::Nominal { class } => {
                    if let Some(declaration) = vm.typing_registry.declaration_for_nominal(class).cloned() {
                        Ok(RuntimePlan::Descriptor(DescriptorPlan::Applied {
                            head: declaration,
                            arguments: Vec::new(),
                        }))
                    } else {
                        Ok(RuntimePlan::Generated(class))
                    }
                }
                RuntimeOverlayTypeNode::ExactCase { variant, enum_type } => Ok(RuntimePlan::Variant {
                    sum: Box::new(runtime_plan_with_binder(vm, enum_type, binder_owner, next)?),
                    selector: variant.selector.clone(),
                }),
                RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                    let origin = runtime_plan_with_binder(vm, origin, binder_owner, next)?;
                    let (head, is_trait, origin_arguments_empty) = match origin {
                        RuntimePlan::Descriptor(DescriptorPlan::Applied { head, arguments }) => (head, false, arguments.is_empty()),
                        RuntimePlan::Descriptor(DescriptorPlan::Existential { head, arguments }) => (head, true, arguments.is_empty()),
                        RuntimePlan::Applied { head, is_trait, arguments } => (head, is_trait, arguments.is_empty()),
                        _ => {
                            return Err(MaterializeError::UnsupportedRuntimeType(
                                "runtime applied type does not have a nominal origin".into(),
                            ));
                        }
                    };
                    if !origin_arguments_empty {
                        return Err(MaterializeError::UnsupportedRuntimeType(
                            "runtime applied type has a pre-specialized origin".into(),
                        ));
                    }
                    let mut planned = Vec::with_capacity(arguments.len());
                    for argument in arguments {
                        match argument {
                            RuntimeStaticArgument::Term(ty) => planned.push(runtime_plan_with_binder(vm, ty, binder_owner, next)?),
                            RuntimeStaticArgument::RecordRow(_) => {
                                return Err(MaterializeError::UnsupportedRuntimeType(
                                    "record-row static arguments are not proper TypeDescriptor arguments".into(),
                                ));
                            }
                            RuntimeStaticArgument::DynamicType => {
                                return Err(MaterializeError::UnsupportedRuntimeType(
                                    "Dynamic has no canonical source-owned TypeDescriptor form".into(),
                                ));
                            }
                            RuntimeStaticArgument::ValueParameter(_) => {
                                return Err(MaterializeError::UnsupportedRuntimeType(
                                    "unresolved static-value parameters have no closed TypeDescriptor form".into(),
                                ));
                            }
                            RuntimeStaticArgument::Value { pool, node } => {
                                let loaded = vm.typing_registry.get_pool(pool).ok_or(MaterializeError::MissingMetadata)?;
                                let value = crate::typing::descriptor_plan::plan_static_value_node(&loaded.bundle, node)?;
                                planned.push(RuntimePlan::Descriptor(DescriptorPlan::Singleton(value)));
                            }
                        }
                    }
                    Ok(RuntimePlan::Applied {
                        head,
                        is_trait,
                        arguments: planned,
                    })
                }
                RuntimeOverlayTypeNode::Union(members) => members
                    .iter()
                    .copied()
                    .map(|member| runtime_plan_with_binder(vm, member, binder_owner, next))
                    .collect::<Outcome<Vec<_>>>()
                    .map(RuntimePlan::Union),
                RuntimeOverlayTypeNode::Intersection(members) => members
                    .iter()
                    .copied()
                    .map(|member| runtime_plan_with_binder(vm, member, binder_owner, next))
                    .collect::<Outcome<Vec<_>>>()
                    .map(RuntimePlan::Intersection),
                RuntimeOverlayTypeNode::Tuple(elements) => {
                    let elements = elements
                        .iter()
                        .map(|element| Ok((element.label.clone(), runtime_plan_with_binder(vm, element.ty, binder_owner, next)?)))
                        .collect::<Outcome<Vec<_>>>()?;
                    Ok(RuntimePlan::Tuple(TupleShapePlan {
                        elements,
                        positional_tail: TupleTailPlan::Closed,
                        labeled_tail: TupleTailPlan::Closed,
                    }))
                }
                RuntimeOverlayTypeNode::Pack(elements) => {
                    let elements = elements
                        .iter()
                        .map(|entry| Ok((entry.label.clone(), runtime_plan_with_binder(vm, entry.ty, binder_owner, next)?)))
                        .collect::<Outcome<Vec<_>>>()?;
                    Ok(RuntimePlan::Tuple(TupleShapePlan {
                        elements,
                        positional_tail: TupleTailPlan::Closed,
                        labeled_tail: TupleTailPlan::Closed,
                    }))
                }
                RuntimeOverlayTypeNode::OpenPack {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    use crate::typing::overlay::RuntimePackRemainder;
                    let tail = |remainder| -> Outcome<TupleTailPlan<RuntimePlan>> {
                        Ok(match remainder {
                            RuntimePackRemainder::None => TupleTailPlan::Closed,
                            RuntimePackRemainder::Unconstrained => TupleTailPlan::Unconstrained,
                            RuntimePackRemainder::Typed(ty) => TupleTailPlan::Typed(Box::new(runtime_plan_with_binder(vm, ty, binder_owner, next)?)),
                        })
                    };
                    let elements = elements
                        .iter()
                        .map(|entry| Ok((entry.label.clone(), runtime_plan_with_binder(vm, entry.ty, binder_owner, next)?)))
                        .collect::<Outcome<Vec<_>>>()?;
                    Ok(RuntimePlan::Tuple(TupleShapePlan {
                        elements,
                        positional_tail: tail(positional_remainder)?,
                        labeled_tail: tail(labeled_remainder)?,
                    }))
                }
                RuntimeOverlayTypeNode::Record(fields) => {
                    let fields = fields
                        .iter()
                        .map(|field| {
                            let key = match &field.key {
                                telos_semantic::field_key::FieldKey::Symbol(value) => FieldKeyRef::Symbol(value.as_ref().into()),
                                telos_semantic::field_key::FieldKey::String(value) => FieldKeyRef::String(value.as_ref().into()),
                                telos_semantic::field_key::FieldKey::Int(value) => FieldKeyRef::Int(StaticInt::new(value.to_bigint())),
                                telos_semantic::field_key::FieldKey::Bool(value) => FieldKeyRef::Bool(*value),
                            };
                            Ok((key, runtime_plan_with_binder(vm, field.ty, binder_owner, next)?, PresencePlan::Required))
                        })
                        .collect::<Outcome<Vec<_>>>()?;
                    Ok(RuntimePlan::Record {
                        fields,
                        tail: RowTailPlan::Closed,
                    })
                }
                RuntimeOverlayTypeNode::Callable { parameters, return_type } => {
                    let mut planned = Vec::with_capacity(parameters.len());
                    for parameter in parameters {
                        let planned_parameter = if parameter.rest {
                            super::descriptor_plan::plan_structural_rest(parameter.exact_rest_mode(), parameter.rest_value, parameter.label.as_deref(), || {
                                runtime_plan_with_binder(vm, parameter.ty, binder_owner, next)
                            })?
                        } else {
                            let ty = runtime_plan_with_binder(vm, parameter.ty, binder_owner, next)?;
                            match parameter.label {
                                Some(label) => ParameterPlan::Labeled { label, ty },
                                None => ParameterPlan::Positional(ty),
                            }
                        };
                        planned.push(planned_parameter);
                    }
                    Ok(RuntimePlan::Callable {
                        parameters: planned,
                        result: Box::new(runtime_plan_with_binder(vm, return_type, binder_owner, next)?),
                    })
                }
                RuntimeOverlayTypeNode::TypePack(_) | RuntimeOverlayTypeNode::LabeledTypePack(_) | RuntimeOverlayTypeNode::CompleteTypePack { .. } => Err(
                    MaterializeError::UnsupportedRuntimeType("type-pack terms are higher-kinded and have no proper TypeDescriptor case".into()),
                ),
                RuntimeOverlayTypeNode::TypeLambda { .. } => Err(MaterializeError::UnsupportedRuntimeType(
                    "type-level lambdas have no canonical TypeDescriptor case".into(),
                )),
                RuntimeOverlayTypeNode::Special(name) => match name.as_ref() {
                    "Never" => Ok(RuntimePlan::Descriptor(DescriptorPlan::Bottom)),
                    "Unit" => Ok(RuntimePlan::Descriptor(DescriptorPlan::Tuple(TupleShapePlan {
                        elements: Vec::new(),
                        positional_tail: TupleTailPlan::Closed,
                        labeled_tail: TupleTailPlan::Closed,
                    }))),
                    "Any" => Ok(RuntimePlan::Descriptor(DescriptorPlan::Top)),
                    _ => Err(MaterializeError::UnsupportedRuntimeType(
                        format!("runtime special type `{name}` has no canonical TypeDescriptor case").into(),
                    )),
                },
                RuntimeOverlayTypeNode::SelfType(_) => Err(MaterializeError::UnsupportedRuntimeType(
                    "Self types require lexical source scope and cannot be reconstructed from a runtime value".into(),
                )),
                RuntimeOverlayTypeNode::CallKey(_) => Err(MaterializeError::UnsupportedRuntimeType(
                    "runtime call keys have no canonical TypeDescriptor case".into(),
                )),
                RuntimeOverlayTypeNode::SurfaceOf(inner) => Ok(RuntimePlan::SurfaceOf(inner)),
                RuntimeOverlayTypeNode::Surface(row) => Ok(RuntimePlan::RuntimeSurface(row)),
                RuntimeOverlayTypeNode::SurfaceSelf(_) => Err(MaterializeError::UnsupportedRuntimeType(
                    "recursive surface self reference has no canonical TypeDescriptor case".into(),
                )),
                RuntimeOverlayTypeNode::OpenTuple {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    use crate::typing::overlay::RuntimePackRemainder;
                    let tail = |remainder| -> Outcome<TupleTailPlan<RuntimePlan>> {
                        Ok(match remainder {
                            RuntimePackRemainder::None => TupleTailPlan::Closed,
                            RuntimePackRemainder::Unconstrained => TupleTailPlan::Unconstrained,
                            RuntimePackRemainder::Typed(ty) => TupleTailPlan::Typed(Box::new(runtime_plan_with_binder(vm, ty, binder_owner, next)?)),
                        })
                    };
                    let elements = elements
                        .iter()
                        .map(|entry| Ok((entry.label.clone(), runtime_plan_with_binder(vm, entry.ty, binder_owner, next)?)))
                        .collect::<Outcome<Vec<_>>>()?;
                    Ok(RuntimePlan::Tuple(TupleShapePlan {
                        elements,
                        positional_tail: tail(positional_remainder)?,
                        labeled_tail: tail(labeled_remainder)?,
                    }))
                }
                RuntimeOverlayTypeNode::AnonymousRecord { .. } => Err(MaterializeError::UnsupportedRuntimeType(
                    "open runtime record descriptors have no canonical TypeDescriptor case".into(),
                )),
            }
        }
    }
}

fn is_meta_declaration(declaration: &StableDeclarationRef) -> bool {
    matches!(&declaration.module.project, StableProjectRef::Builtin { namespace, .. } if namespace.as_ref() == "universe")
        && declaration.module.path.iter().map(AsRef::as_ref).eq(["type", "type"])
        && declaration.path.iter().map(AsRef::as_ref).eq(["Meta"])
}

fn plan_runtime_base_node_with_binder(
    vm: &VM,
    pool: MetadataPoolId,
    node: TypeNodeId,
    binder_owner: Option<&telos_type_meta::generic::StableTypeParameterOwnerRef>,
    depth: usize,
) -> Outcome<RuntimePlan> {
    if depth > MAX_RUNTIME_DESCRIPTOR_DEPTH {
        return Err(MaterializeError::UnsupportedRuntimeType(
            "runtime type descriptor depth exceeds the reflection limit".into(),
        ));
    }
    let loaded = vm.typing_registry.get_pool(pool).ok_or(MaterializeError::MissingMetadata)?;
    let form = &loaded.bundle.types.get(node.0 as usize).ok_or(ReifyBlock::DanglingNode(node))?.form;
    match form {
        TypeNode::Surface(row) | TypeNode::RecursiveSurface(row) => {
            return Ok(RuntimePlan::MetaSurface { pool, row: row.clone() });
        }
        TypeNode::SurfaceSelf(_) => {
            return Err(MaterializeError::UnsupportedRuntimeType(
                "recursive surface self reference has no canonical TypeDescriptor case".into(),
            ));
        }
        _ => {}
    }

    match crate::typing::descriptor_plan::plan_type_node_with_binder(&loaded.bundle, node, binder_owner) {
        Ok(plan) => Ok(RuntimePlan::Descriptor(plan)),
        Err(ReifyBlock::Unsupported(UnsupportedForm::Node("Surface" | "RecursiveSurface"))) => {
            let next = depth + 1;
            match form {
                TypeNode::Applied { origin, arguments } => {
                    let origin_form = &loaded.bundle.types.get(origin.0 as usize).ok_or(ReifyBlock::DanglingNode(*origin))?.form;
                    let TypeNode::Nominal { declaration } = origin_form else {
                        return Err(ReifyBlock::NonNominalHead(*origin).into());
                    };
                    if is_meta_declaration(declaration) {
                        return match arguments.as_ref() {
                            [StaticArgumentRef::Term(instance)] => Ok(RuntimePlan::Meta(Box::new(plan_runtime_base_node_with_binder(
                                vm,
                                pool,
                                *instance,
                                binder_owner,
                                next,
                            )?))),
                            _ => Err(ReifyBlock::MalformedMeta(node).into()),
                        };
                    }
                    let is_trait = loaded
                        .bundle
                        .declarations
                        .iter()
                        .find(|record| &record.declaration == declaration)
                        .is_some_and(|record| record.flags.is_trait);
                    let mut planned = Vec::with_capacity(arguments.len());
                    for argument in arguments.iter() {
                        match argument {
                            StaticArgumentRef::Term(term) => planned.push(plan_runtime_base_node_with_binder(vm, pool, *term, binder_owner, next)?),
                            StaticArgumentRef::DynamicType => return Err(ReifyBlock::DynamicArgument.into()),
                            StaticArgumentRef::RecordRow(row) => {
                                let tail = match (&row.tail, &row.remainder) {
                                    (None, None) => RowTailPlan::Closed,
                                    (None, Some(AnonymousRecordRemainderRef::Unconstrained)) => RowTailPlan::Open,
                                    (None, Some(AnonymousRecordRemainderRef::KeyedUnconstrained { key_type }))
                                        if is_full_record_key_domain(&loaded.bundle, *key_type) =>
                                    {
                                        RowTailPlan::Open
                                    }
                                    _ => return Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail).into()),
                                };
                                let fields = row
                                    .fields
                                    .iter()
                                    .map(|field| {
                                        Ok((
                                            field.key.clone(),
                                            plan_runtime_base_node_with_binder(vm, pool, field.ty, binder_owner, next + 1)?,
                                            match field.presence {
                                                StructuralMemberPresenceRef::Required => PresencePlan::Required,
                                                StructuralMemberPresenceRef::Optional => PresencePlan::Optional,
                                            },
                                        ))
                                    })
                                    .collect::<Outcome<Vec<_>>>()?;
                                planned.push(RuntimePlan::Record { fields, tail });
                            }
                            StaticArgumentRef::GeneralRecordRow(_) | StaticArgumentRef::Value(_) => {
                                return Err(ReifyBlock::Unsupported(UnsupportedForm::StaticValueArgument).into());
                            }
                        }
                    }
                    Ok(RuntimePlan::Applied {
                        head: declaration.clone(),
                        is_trait,
                        arguments: planned,
                    })
                }
                TypeNode::Union(members) => members
                    .iter()
                    .map(|member| plan_runtime_base_node_with_binder(vm, pool, *member, binder_owner, next))
                    .collect::<Outcome<Vec<_>>>()
                    .map(RuntimePlan::Union),
                TypeNode::Intersection(members) => members
                    .iter()
                    .map(|member| plan_runtime_base_node_with_binder(vm, pool, *member, binder_owner, next))
                    .collect::<Outcome<Vec<_>>>()
                    .map(RuntimePlan::Intersection),
                TypeNode::Tuple(elements) => {
                    let mut plans = Vec::with_capacity(elements.len());
                    for element in elements.iter() {
                        if element.presence != StructuralMemberPresenceRef::Required {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement).into());
                        }
                        plans.push((
                            element.label.clone(),
                            plan_runtime_base_node_with_binder(vm, pool, element.ty, binder_owner, next)?,
                        ));
                    }
                    Ok(RuntimePlan::Tuple(TupleShapePlan {
                        elements: plans,
                        positional_tail: TupleTailPlan::Closed,
                        labeled_tail: TupleTailPlan::Closed,
                    }))
                }
                TypeNode::OpenTuple(open) => {
                    let mut elements = Vec::with_capacity(open.elements.len());
                    for entry in &open.elements {
                        if entry.presence != StructuralMemberPresenceRef::Required {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement).into());
                        }
                        elements.push((entry.label.clone(), plan_runtime_base_node_with_binder(vm, pool, entry.ty, binder_owner, next)?));
                    }
                    Ok(RuntimePlan::Tuple(TupleShapePlan {
                        elements,
                        positional_tail: plan_pack_tail(open.positional_remainder, |id| {
                            plan_runtime_base_node_with_binder(vm, pool, id, binder_owner, next)
                        })?,
                        labeled_tail: plan_pack_tail(open.labeled_remainder, |id| {
                            plan_runtime_base_node_with_binder(vm, pool, id, binder_owner, next)
                        })?,
                    }))
                }
                TypeNode::Pack(pack) => {
                    let mut elements = Vec::with_capacity(pack.elements.len());
                    for entry in &pack.elements {
                        if entry.presence != StructuralMemberPresenceRef::Required {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement).into());
                        }
                        elements.push((entry.label.clone(), plan_runtime_base_node_with_binder(vm, pool, entry.ty, binder_owner, next)?));
                    }
                    Ok(RuntimePlan::Tuple(TupleShapePlan {
                        elements,
                        positional_tail: plan_pack_tail(pack.positional_remainder, |id| {
                            plan_runtime_base_node_with_binder(vm, pool, id, binder_owner, next)
                        })?,
                        labeled_tail: plan_pack_tail(pack.labeled_remainder, |id| {
                            plan_runtime_base_node_with_binder(vm, pool, id, binder_owner, next)
                        })?,
                    }))
                }
                TypeNode::Record(fields) => {
                    let fields = fields
                        .iter()
                        .map(|field| {
                            Ok((
                                field.key.clone(),
                                plan_runtime_base_node_with_binder(vm, pool, field.ty, binder_owner, next)?,
                                match field.presence {
                                    StructuralMemberPresenceRef::Required => PresencePlan::Required,
                                    StructuralMemberPresenceRef::Optional => PresencePlan::Optional,
                                },
                            ))
                        })
                        .collect::<Outcome<Vec<_>>>()?;
                    Ok(RuntimePlan::Record {
                        fields,
                        tail: RowTailPlan::Closed,
                    })
                }
                TypeNode::AnonymousRecord(record) => {
                    let tail = match record.remainder {
                        AnonymousRecordRemainderRef::Unconstrained => RowTailPlan::Open,
                        AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } if is_full_record_key_domain(&loaded.bundle, key_type) => {
                            RowTailPlan::Open
                        }
                        AnonymousRecordRemainderRef::Typed(_)
                        | AnonymousRecordRemainderRef::KeyedUnconstrained { .. }
                        | AnonymousRecordRemainderRef::KeyedTyped { .. } => {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail).into());
                        }
                    };
                    let fields = record
                        .fields
                        .iter()
                        .map(|field| {
                            Ok((
                                field.key.clone(),
                                plan_runtime_base_node_with_binder(vm, pool, field.ty, binder_owner, next)?,
                                match field.presence {
                                    StructuralMemberPresenceRef::Required => PresencePlan::Required,
                                    StructuralMemberPresenceRef::Optional => PresencePlan::Optional,
                                },
                            ))
                        })
                        .collect::<Outcome<Vec<_>>>()?;
                    Ok(RuntimePlan::Record { fields, tail })
                }
                TypeNode::Callable(callable) => {
                    let mut parameters = Vec::with_capacity(callable.parameters.len());
                    for parameter in callable.parameters.iter() {
                        let ty = || plan_runtime_base_node_with_binder(vm, pool, parameter.ty, binder_owner, next);
                        parameters.push(if parameter.rest {
                            super::descriptor_plan::plan_structural_rest(parameter.exact_rest_mode(), parameter.rest_value, parameter.label.as_deref(), ty)?
                        } else {
                            match &parameter.label {
                                Some(label) => ParameterPlan::Labeled {
                                    label: label.clone(),
                                    ty: ty()?,
                                },
                                None => ParameterPlan::Positional(ty()?),
                            }
                        });
                    }
                    Ok(RuntimePlan::Callable {
                        parameters,
                        result: Box::new(plan_runtime_base_node_with_binder(vm, pool, callable.return_type, binder_owner, next)?),
                    })
                }
                _ => Err(ReifyBlock::Unsupported(UnsupportedForm::Node("Surface")).into()),
            }
        }
        Err(block) => Err(block.into()),
    }
}

/// Descriptors of specialized handles need receiver substitution, which the
/// plan does not do; report it instead of returning the unspecialized type.
fn plan_specialized_callable_signature(
    vm: &mut VM,
    handle: RuntimeCallableSignatureRef,
    bundle: &SemanticMetadataBundle,
    record: &telos_type_meta::declaration::CallableSemanticRecord,
    receiver_type: RuntimeTypeRef,
) -> Outcome<CallableSignaturePlan> {
    use crate::typing::descriptor_plan::{
        BoundPlan, CallableSignaturePlan, GenericParameterPlan, RestContractPlan, RestKindPlan, SignatureParameterPlan, VariancePlan, plan_kind_node,
        plan_rest_lane_type_node_with_binder,
    };
    use crate::typing::environment::instantiate_type_preserving_unbound;
    use telos_type_meta::declaration::{CallableParameterRoleRef, RestContractRef, RestModeRef, StaticCallContractRef};
    use telos_type_meta::generic::{GenericConstraintRef, GenericParameterModeRef, StableTypeParameterOwnerRef, VarianceRef};

    let spec = crate::typing::runtime_conformance::specialize_callable_ref_environment(
        vm,
        handle.pool,
        handle.record,
        Some(receiver_type),
        &[],
        false,
        "callable signature specialization",
    )
    .map_err(|err| MaterializeError::Runtime(crate::error::RuntimeError::Message(err.to_string())))?;

    if spec.type_env.is_empty() {
        return plan_callable_signature(bundle, record).map_err(Into::into);
    }

    let binder_owner = StableTypeParameterOwnerRef::Callable(record.callable.clone());
    let plan_runtime_to_descriptor = |vm: &VM, ty_ref: RuntimeTypeRef| -> Outcome<DescriptorPlan> {
        let rt_plan = runtime_plan_with_binder(vm, ty_ref, Some(&binder_owner), 0)?;
        runtime_plan_to_descriptor(rt_plan)
    };
    let plan_slot_specialized = |vm: &mut VM, slot: &PublishedTypeSlot| -> Outcome<DescriptorPlan> {
        let PublishedTypeSlot::Known { form, .. } = slot else {
            return Err(ReifyBlock::Unsupported(UnsupportedForm::CallableContractUnavailable).into());
        };
        let raw = RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *form,
        };
        let instantiated = instantiate_type_preserving_unbound(raw, &spec.type_env, &mut vm.runtime_typing_context, &vm.typing_registry).unwrap_or(raw);
        plan_runtime_to_descriptor(vm, instantiated)
    };

    let mut generics = Vec::new();
    if let Some(signature_id) = record.generic_signature {
        let signature = bundle
            .generic_signatures
            .get(signature_id.0 as usize)
            .ok_or(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))?;
        if signature.owner != binder_owner {
            return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape).into());
        }
        for id in signature.parameters.iter() {
            let parameter = bundle
                .parameters
                .iter()
                .find(|candidate| &candidate.id == id)
                .ok_or_else(|| ReifyBlock::DanglingParameter(Box::new(id.clone())))?;
            if parameter.mode != GenericParameterModeRef::Single {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::PackParameter).into());
            }
            generics.push(GenericParameterPlan {
                index: parameter.id.index,
                kind: plan_kind_node(bundle, parameter.kind)?,
                variance: match parameter.variance {
                    VarianceRef::Covariant => VariancePlan::Covariant,
                    VarianceRef::Contravariant => VariancePlan::Contravariant,
                    VarianceRef::Invariant => VariancePlan::Invariant,
                },
                bounds: Vec::new(),
            });
        }
        for constraint in signature.constraints.iter() {
            let (subject, bound) = match constraint {
                GenericConstraintRef::Subtype { lower, upper } => {
                    let upper_raw = RuntimeTypeRef::Base {
                        pool: handle.pool,
                        node: *upper,
                    };
                    let upper_inst = instantiate_type_preserving_unbound(upper_raw, &spec.type_env, &mut vm.runtime_typing_context, &vm.typing_registry)
                        .unwrap_or(upper_raw);
                    (*lower, BoundPlan::Subtype(plan_runtime_to_descriptor(vm, upper_inst)?))
                }
                GenericConstraintRef::Conforms { subject, trait_application } => {
                    let mut planned_args = Vec::with_capacity(trait_application.arguments.len());
                    for &arg in trait_application.arguments.iter() {
                        let arg_raw = RuntimeTypeRef::Base { pool: handle.pool, node: arg };
                        let arg_inst = instantiate_type_preserving_unbound(arg_raw, &spec.type_env, &mut vm.runtime_typing_context, &vm.typing_registry)
                            .unwrap_or(arg_raw);
                        planned_args.push(plan_runtime_to_descriptor(vm, arg_inst)?);
                    }
                    (
                        *subject,
                        BoundPlan::Conforms {
                            head: trait_application.declaration.clone(),
                            arguments: planned_args,
                        },
                    )
                }
                GenericConstraintRef::Equivalent { .. } => {
                    return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape).into());
                }
            };
            let subject_form = &bundle.types.get(subject.0 as usize).ok_or(ReifyBlock::DanglingNode(subject))?.form;
            let TypeNode::Parameter(subject) = subject_form else {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape).into());
            };
            let slot = signature
                .parameters
                .iter()
                .position(|candidate| candidate == subject)
                .ok_or(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))?;
            generics[slot].bounds.push(bound);
        }
    }

    let mut parameters = Vec::with_capacity(record.parameters.len());
    for parameter in record.parameters.iter() {
        let role = parameter.role.as_ref().ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableParameterRole))?;
        let planned = match role {
            CallableParameterRoleRef::Positional => SignatureParameterPlan::Positional(plan_slot_specialized(vm, &parameter.ty)?),
            CallableParameterRoleRef::Labeled => {
                let label = parameter
                    .external_label
                    .clone()
                    .ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableParameterRole))?;
                SignatureParameterPlan::Labeled {
                    label,
                    ty: plan_slot_specialized(vm, &parameter.ty)?,
                }
            }
            CallableParameterRoleRef::Assigned => SignatureParameterPlan::Assigned(plan_slot_specialized(vm, &parameter.ty)?),
            CallableParameterRoleRef::Rest { mode, contract } => {
                let kind = match mode {
                    RestModeRef::Positional => RestKindPlan::Positional,
                    RestModeRef::Labeled => RestKindPlan::Labeled,
                    RestModeRef::Complete => RestKindPlan::Complete,
                    RestModeRef::None | RestModeRef::Anonymous | RestModeRef::Named => {
                        return Err(ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane).into());
                    }
                };
                let contract = match contract {
                    RestContractRef::Unconstrained => RestContractPlan::Unconstrained,
                    RestContractRef::Element(slot) => RestContractPlan::Element(plan_slot_specialized(vm, slot)?),
                    RestContractRef::Lane(node) => {
                        let raw = RuntimeTypeRef::Base {
                            pool: handle.pool,
                            node: *node,
                        };
                        let instantiated =
                            instantiate_type_preserving_unbound(raw, &spec.type_env, &mut vm.runtime_typing_context, &vm.typing_registry).unwrap_or(raw);
                        match instantiated {
                            RuntimeTypeRef::Base { pool, node } => {
                                let target_bundle = &vm.typing_registry.get_pool(pool).ok_or(MaterializeError::MissingMetadata)?.bundle;
                                RestContractPlan::Lane(plan_rest_lane_type_node_with_binder(target_bundle, node, Some(&binder_owner))?)
                            }
                            other => match runtime_plan_to_descriptor(vm_plan_helper(vm, other, Some(&binder_owner))?) {
                                Ok(DescriptorPlan::Tuple(tuple)) => RestContractPlan::Lane(DescriptorPlan::Tuple(tuple)),
                                _ => RestContractPlan::Lane(plan_rest_lane_type_node_with_binder(bundle, *node, Some(&binder_owner))?),
                            },
                        }
                    }
                    RestContractRef::Invalid => return Err(ReifyBlock::Unsupported(UnsupportedForm::InvalidRestContract).into()),
                };
                SignatureParameterPlan::Rest { kind, contract }
            }
        };
        parameters.push(planned);
    }

    let ret_slot = record
        .declared_return_type
        .as_ref()
        .ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableContractUnavailable))?;
    let result = plan_slot_specialized(vm, ret_slot)?;
    let is_const = match record
        .static_call_contract
        .ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableContractUnavailable))?
    {
        StaticCallContractRef::RuntimeOrdinary => false,
        StaticCallContractRef::DeclaredConst => true,
    };
    Ok(CallableSignaturePlan {
        generics,
        parameters,
        result,
        is_const,
    })
}

fn vm_plan_helper(vm: &VM, handle: RuntimeTypeRef, binder_owner: Option<&telos_type_meta::generic::StableTypeParameterOwnerRef>) -> Outcome<RuntimePlan> {
    runtime_plan_with_binder(vm, handle, binder_owner, 0)
}

fn runtime_shape_to_descriptor(shape: TupleShapePlan<RuntimePlan>) -> Outcome<TupleShapePlan<DescriptorPlan>> {
    let tail = |t: TupleTailPlan<RuntimePlan>| -> Outcome<TupleTailPlan<DescriptorPlan>> {
        Ok(match t {
            TupleTailPlan::Closed => TupleTailPlan::Closed,
            TupleTailPlan::Unconstrained => TupleTailPlan::Unconstrained,
            TupleTailPlan::Typed(inner) => TupleTailPlan::Typed(Box::new(runtime_plan_to_descriptor(*inner)?)),
        })
    };
    Ok(TupleShapePlan {
        elements: shape
            .elements
            .into_iter()
            .map(|(label, ty)| Ok((label, runtime_plan_to_descriptor(ty)?)))
            .collect::<Outcome<Vec<_>>>()?,
        positional_tail: tail(shape.positional_tail)?,
        labeled_tail: tail(shape.labeled_tail)?,
    })
}

fn runtime_plan_to_descriptor(plan: RuntimePlan) -> Outcome<DescriptorPlan> {
    match plan {
        RuntimePlan::Descriptor(d) => Ok(d),
        RuntimePlan::Applied { head, is_trait, arguments } => {
            let arguments = arguments.into_iter().map(runtime_plan_to_descriptor).collect::<Outcome<Vec<_>>>()?;
            if is_trait {
                Ok(DescriptorPlan::Existential { head, arguments })
            } else {
                Ok(DescriptorPlan::Applied { head, arguments })
            }
        }
        RuntimePlan::Variant { sum, selector } => Ok(DescriptorPlan::Variant {
            sum: Box::new(runtime_plan_to_descriptor(*sum)?),
            selector,
        }),
        RuntimePlan::Tuple(shape) => Ok(DescriptorPlan::Tuple(runtime_shape_to_descriptor(shape)?)),
        RuntimePlan::Union(items) => Ok(DescriptorPlan::Union(
            items.into_iter().map(runtime_plan_to_descriptor).collect::<Outcome<Vec<_>>>()?,
        )),
        RuntimePlan::Intersection(items) => Ok(DescriptorPlan::Intersection(
            items.into_iter().map(runtime_plan_to_descriptor).collect::<Outcome<Vec<_>>>()?,
        )),
        RuntimePlan::Record { fields, tail } => Ok(DescriptorPlan::Record {
            fields: fields
                .into_iter()
                .map(|(key, ty, presence)| {
                    Ok(crate::typing::descriptor_plan::RecordFieldPlan {
                        key,
                        ty: runtime_plan_to_descriptor(ty)?,
                        presence,
                    })
                })
                .collect::<Outcome<Vec<_>>>()?,
            tail,
        }),
        RuntimePlan::Callable { parameters, result } => Ok(DescriptorPlan::Callable(crate::typing::descriptor_plan::CallablePlan {
            parameters: parameters
                .into_iter()
                .map(|parameter| {
                    Ok(match parameter {
                        ParameterPlan::Positional(ty) => ParameterPlan::Positional(runtime_plan_to_descriptor(ty)?),
                        ParameterPlan::Labeled { label, ty } => ParameterPlan::Labeled {
                            label,
                            ty: runtime_plan_to_descriptor(ty)?,
                        },
                        ParameterPlan::Rest { kind, contract } => ParameterPlan::Rest {
                            kind,
                            contract: match contract {
                                RestContractPlan::Unconstrained => RestContractPlan::Unconstrained,
                                RestContractPlan::Element(ty) => RestContractPlan::Element(runtime_plan_to_descriptor(ty)?),
                                RestContractPlan::Lane(ty) => RestContractPlan::Lane(runtime_plan_to_descriptor(ty)?),
                            },
                        },
                    })
                })
                .collect::<Outcome<Vec<_>>>()?,
            result: Box::new(runtime_plan_to_descriptor(*result)?),
        })),
        RuntimePlan::Meta(inner) => Ok(DescriptorPlan::Meta(Box::new(runtime_plan_to_descriptor(*inner)?))),
        RuntimePlan::Generated(_) | RuntimePlan::SurfaceOf(_) | RuntimePlan::MetaSurface { .. } | RuntimePlan::RuntimeSurface(_) => {
            Err(MaterializeError::SpecializedReceiver)
        }
    }
}

fn reject_specialization(handle: RuntimeCallableSignatureRef) -> Outcome<RuntimeCallableSignatureRef> {
    if handle.specialization_receiver.is_some() {
        Err(MaterializeError::SpecializedReceiver)
    } else {
        Ok(handle)
    }
}

struct Materializer<'a> {
    vm: &'a mut VM,
    pool: crate::typing::MetadataPoolId,
    bundle: &'a SemanticMetadataBundle,
    constructors: HashMap<StableDeclarationRef, Value>,
    in_progress: HashSet<StableDeclarationRef>,
}

fn descriptor_owner(name: &str) -> DeclarationId {
    universe_declaration(&["reflect", "type_descriptor"], name)
}

impl Materializer<'_> {
    /// Roots `value` until the entry point returns.
    fn root(&mut self, value: Value) -> Value {
        self.vm.stack.push(value);
        value
    }

    fn variant(&mut self, owner: DeclarationId, name: &str, payload: Vec<Value>) -> Outcome<Value> {
        let value = construct_variant(self.vm, &owner, name, payload)?;
        Ok(self.root(value))
    }

    fn data(&mut self, name: &str, fields: Vec<(&str, Value)>) -> Outcome<Value> {
        let value = self.vm.construct_registered_data_named(&descriptor_owner(name), fields)?;
        Ok(self.root(value))
    }

    fn pack(&mut self, values: Vec<Value>) -> Outcome<Value> {
        let tuple = crate::product::finish_tuple(self.vm, values, Vec::new())
            .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(format!("tuple construction failed: {error:?}"))))?;
        Ok(self.root(tuple))
    }

    fn descriptors(&mut self, plans: &[DescriptorPlan]) -> Outcome<Value> {
        if plans.is_empty() {
            return Ok(Value::unit());
        }
        let mut in_progress = self.in_progress.clone();
        for plan in plans {
            if validate_descriptor_plan(self.vm, self.bundle, plan, &mut in_progress).is_err() {
                let values = plans.iter().map(|plan| self.descriptor(plan)).collect::<Outcome<Vec<_>>>()?;
                return self.pack(values);
            }
        }
        let Ok(len) = u32::try_from(plans.len()) else {
            return Err(MaterializeError::Runtime(RuntimeError::Message("metadata sequence exceeds u32".into())));
        };
        let sequence = std::sync::Arc::new(MetadataSequence::new(
            self.pool,
            None,
            MetadataSequenceBacking::Descriptors(std::sync::Arc::from(plans)),
        ));
        let value = Value::obj(self.vm.heap.alloc_metadata_tuple(sequence, 0, len));
        Ok(self.root(value))
    }

    fn runtime_descriptors(&mut self, plans: &[RuntimePlan]) -> Outcome<Value> {
        if plans.is_empty() {
            return Ok(Value::unit());
        }
        let mut in_progress = self.in_progress.clone();
        for plan in plans {
            if validate_runtime_plan(self.vm, self.bundle, plan, &mut in_progress).is_err() {
                let values = plans.iter().map(|plan| self.runtime_descriptor(plan)).collect::<Outcome<Vec<_>>>()?;
                return self.pack(values);
            }
        }
        let Ok(len) = u32::try_from(plans.len()) else {
            return Err(MaterializeError::Runtime(RuntimeError::Message("metadata sequence exceeds u32".into())));
        };
        let sequence = std::sync::Arc::new(MetadataSequence::new(self.pool, None, MetadataSequenceBacking::Runtime(plans.to_vec().into())));
        let value = Value::obj(self.vm.heap.alloc_metadata_tuple(sequence, 0, len));
        Ok(self.root(value))
    }

    /// Materialize the same source algebra for portable and overlay tuples/packs.
    fn shape_descriptor<T>(
        &mut self,
        elem_owner_name: &str,
        tail_owner_name: &str,
        shape_owner_name: &str,
        shape: &TupleShapePlan<T>,
        build: fn(&mut Self, &T) -> Outcome<Value>,
    ) -> Outcome<Value> {
        let mut elements = Vec::with_capacity(shape.elements.len());
        for (label, ty) in &shape.elements {
            let ty = build(self, ty)?;
            let entry = match label {
                Some(label) => {
                    let label = Value::symbol(self.vm.get_or_intern(label));
                    self.variant(descriptor_owner(elem_owner_name), "Labeled", vec![label, ty])?
                }
                None => self.variant(descriptor_owner(elem_owner_name), "Positional", vec![ty])?,
            };
            elements.push(entry);
        }
        let elements = self.pack(elements)?;
        let mut tail = |tail: &TupleTailPlan<T>| -> Outcome<Value> {
            let (case, payload) = match tail {
                TupleTailPlan::Closed => ("Closed", vec![]),
                TupleTailPlan::Unconstrained => ("Unconstrained", vec![]),
                TupleTailPlan::Typed(ty) => ("Typed", vec![build(self, ty)?]),
            };
            self.variant(descriptor_owner(tail_owner_name), case, payload)
        };
        let positional = tail(&shape.positional_tail)?;
        let labeled = tail(&shape.labeled_tail)?;
        self.data(
            shape_owner_name,
            vec![("elements", elements), ("positionalTail", positional), ("labeledTail", labeled)],
        )
    }

    fn tuple_shape<T>(&mut self, shape: &TupleShapePlan<T>, build: fn(&mut Self, &T) -> Outcome<Value>) -> Outcome<Value> {
        self.shape_descriptor("TupleElementDescriptor", "TupleTailDescriptor", "TupleShapeDescriptor", shape, build)
    }

    fn runtime_descriptor(&mut self, plan: &RuntimePlan) -> Outcome<Value> {
        let owner = descriptor_owner("TypeDescriptor");
        match plan {
            RuntimePlan::Descriptor(descriptor) => self.descriptor(descriptor),
            RuntimePlan::Generated(class) => {
                let identity = self.data("GeneratedTypeIdentity", Vec::new())?;
                let surface = surface_descriptor_for_class(self.vm, *class, RuntimeAccessOrigin::none())
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(error.to_string())))?;
                let surface = self.root(surface);
                self.variant(owner, "Generated", vec![identity, surface])
            }
            RuntimePlan::SurfaceOf(inner) => {
                let surface = self.surface_of(*inner)?;
                let surface = self.root(surface);
                self.variant(owner, "Surface", vec![surface])
            }
            RuntimePlan::RuntimeSurface(row) => {
                let surface = surface_descriptor_for_runtime_surface(self.vm, row)
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(error.to_string())))?;
                let surface = self.root(surface);
                self.variant(owner, "Surface", vec![surface])
            }
            RuntimePlan::MetaSurface { pool, row } => {
                let surface = surface_descriptor_for_meta_surface(self.vm, *pool, row)
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(error.to_string())))?;
                let surface = self.root(surface);
                self.variant(owner, "Surface", vec![surface])
            }
            RuntimePlan::Applied { head, is_trait, arguments } => {
                let constructor = self.constructor(head)?;
                let arguments = self.runtime_descriptors(arguments)?;
                let case_name = if *is_trait { "Existential" } else { "Applied" };
                self.variant(owner, case_name, vec![constructor, arguments])
            }
            RuntimePlan::Variant { sum, selector } => {
                let sum = self.runtime_descriptor(sum)?;
                let selector = Selector::try_decode_exact(selector)
                    .map_err(|error| MaterializeError::UnsupportedRuntimeType(format!("invalid exact-case selector in runtime metadata: {error}").into()))?;
                let selector = self.vm.selector_data_value(&selector)?;
                let selector = self.root(selector);
                self.variant(owner, "Variant", vec![sum, selector])
            }
            RuntimePlan::Tuple(shape) => {
                let shape = self.tuple_shape(shape, Self::runtime_descriptor)?;
                self.variant(owner, "Tuple", vec![shape])
            }
            RuntimePlan::Union(members) => {
                let members = self.runtime_descriptors(members)?;
                self.variant(owner, "Union", vec![members])
            }
            RuntimePlan::Intersection(members) => {
                let members = self.runtime_descriptors(members)?;
                self.variant(owner, "Intersection", vec![members])
            }
            RuntimePlan::Record { fields, tail } => {
                let row = self.runtime_record_row(fields, *tail)?;
                self.variant(owner, "Record", vec![row])
            }
            RuntimePlan::Callable { parameters, result } => {
                let signature = self.runtime_callable_signature(parameters, result)?;
                self.variant(owner, "Callable", vec![signature])
            }
            RuntimePlan::Meta(instance) => {
                let instance = self.runtime_descriptor(instance)?;
                self.variant(owner, "Meta", vec![instance])
            }
        }
    }

    fn surface_of(&mut self, inner: RuntimeTypeRef) -> Outcome<Value> {
        if let Some(class) = crate::typing::inspect::surface_origin_class(&self.vm.runtime_typing_context, &self.vm.typing_registry, inner) {
            return surface_descriptor_for_class(self.vm, class, RuntimeAccessOrigin::none())
                .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(error.to_string())));
        }
        let map_err = |error: crate::error::PhError| MaterializeError::Runtime(RuntimeError::Message(error.to_string()));
        match inner {
            RuntimeTypeRef::Overlay(id) => {
                let node = self
                    .vm
                    .runtime_typing_context
                    .overlay
                    .type_node(id)
                    .cloned()
                    .ok_or_else(|| MaterializeError::UnsupportedRuntimeType("runtime overlay type is absent".into()))?;
                match node {
                    RuntimeOverlayTypeNode::Surface(row) => surface_descriptor_for_runtime_surface(self.vm, &row).map_err(map_err),
                    RuntimeOverlayTypeNode::SurfaceOf(nested) => self.surface_of(nested),
                    RuntimeOverlayTypeNode::Tuple(_) => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.tuple_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    RuntimeOverlayTypeNode::Record(_) => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.record_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    RuntimeOverlayTypeNode::Callable { .. } => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.function_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    RuntimeOverlayTypeNode::Special(ref name) if &**name == "Any" => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.any_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    RuntimeOverlayTypeNode::Special(ref name) if &**name == "Unit" => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.tuple_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    RuntimeOverlayTypeNode::Special(ref name) if &**name == "Never" => surface_descriptor_empty(self.vm).map_err(map_err),
                    _ => Err(MaterializeError::UnsupportedRuntimeType(
                        "SurfaceOf target has no runtime surface representation".into(),
                    )),
                }
            }
            RuntimeTypeRef::Base { pool, node } => {
                let loaded = self.vm.typing_registry.get_pool(pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
                let form = loaded
                    .bundle
                    .types
                    .get(node.0 as usize)
                    .map(|entry| &entry.form)
                    .ok_or(ReifyBlock::DanglingNode(node))?;
                match form {
                    TypeNode::Surface(row) | TypeNode::RecursiveSurface(row) => surface_descriptor_for_meta_surface(self.vm, pool, row).map_err(map_err),
                    TypeNode::Any => surface_descriptor_for_class(self.vm, self.vm.universe.classes.any_class, RuntimeAccessOrigin::none()).map_err(map_err),
                    TypeNode::Never => surface_descriptor_empty(self.vm).map_err(map_err),
                    TypeNode::Unit | TypeNode::Tuple(_) => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.tuple_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    TypeNode::Record(_) | TypeNode::AnonymousRecord(_) => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.record_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    TypeNode::Callable(_) => {
                        surface_descriptor_for_class(self.vm, self.vm.universe.classes.function_class, RuntimeAccessOrigin::none()).map_err(map_err)
                    }
                    _ => Err(MaterializeError::UnsupportedRuntimeType(
                        "SurfaceOf target has no runtime surface representation".into(),
                    )),
                }
            }
        }
    }

    fn runtime_record_row(&mut self, fields: &[(FieldKeyRef, RuntimePlan, PresencePlan)], tail: RowTailPlan) -> Outcome<Value> {
        let mut values = Vec::with_capacity(fields.len());
        for (key, ty, presence) in fields {
            let key = self.field_key(key)?;
            let ty = self.runtime_descriptor(ty)?;
            let presence_name = match presence {
                PresencePlan::Required => "Required",
                PresencePlan::Optional => "Optional",
            };
            let presence = self.variant(universe_declaration(&["reflect", "structural"], "Presence"), presence_name, vec![])?;
            values.push(self.data("RecordFieldDescriptor", vec![("key", key), ("type", ty), ("presence", presence)])?);
        }
        let fields = self.pack(values)?;
        let tail = self.variant(descriptor_owner("RowTail"), if tail == RowTailPlan::Open { "Open" } else { "Closed" }, vec![])?;
        self.data("RecordRowDescriptor", vec![("fields", fields), ("tail", tail)])
    }

    fn runtime_callable_signature(&mut self, parameters: &[ParameterPlan<RuntimePlan>], result: &RuntimePlan) -> Outcome<Value> {
        let owner = descriptor_owner("ParameterDescriptor");
        let mut built = Vec::with_capacity(parameters.len());
        for parameter in parameters {
            built.push(match parameter {
                ParameterPlan::Positional(ty) => {
                    let ty = self.runtime_descriptor(ty)?;
                    self.variant(owner.clone(), "Positional", vec![ty])?
                }
                ParameterPlan::Labeled { label, ty } => {
                    let label = Value::symbol(self.vm.get_or_intern(label));
                    let ty = self.runtime_descriptor(ty)?;
                    self.variant(owner.clone(), "Labeled", vec![label, ty])?
                }
                ParameterPlan::Rest { kind, contract } => self.rest_parameter(*kind, contract, Self::runtime_descriptor)?,
            });
        }
        let parameters = self.pack(built)?;
        let generics = self.pack(Vec::new())?;
        let result = self.runtime_descriptor(result)?;
        self.data(
            "CallableSignature",
            vec![
                ("generics", generics),
                ("parameters", parameters),
                ("result", result),
                ("isConst", Value::bool(false)),
            ],
        )
    }

    fn runtime_declaration(&self, declaration: &StableDeclarationRef) -> Outcome<DeclarationId> {
        let [name] = declaration.path.as_ref() else {
            return Err(MaterializeError::UnsupportedRuntimeType(
                "stable declaration path must contain one component".into(),
            ));
        };
        let module = self
            .vm
            .typing_registry
            .runtime_module_identity(&declaration.module)
            .cloned()
            .or_else(|| telos_semantic::metadata::stable_identity::from_stable_module(&declaration.module).ok())
            .ok_or(MaterializeError::MissingMetadata)?;
        Ok(DeclarationId::new(module, name.clone()))
    }

    fn static_value(&mut self, plan: &StaticValuePlan) -> Outcome<Value> {
        let value = match plan {
            StaticValuePlan::Unit => Value::unit(),
            StaticValuePlan::Bool(value) => Value::bool(*value),
            StaticValuePlan::Char(value) => Value::char(*value),
            StaticValuePlan::Int(StaticInt::Small(value)) => Value::int(*value),
            StaticValuePlan::Int(StaticInt::Large(value)) => Value::obj(self.vm.heap.alloc(Object::LargeInt(value.as_ref().clone()))),
            StaticValuePlan::FloatBits(bits) => Value::float(f64::from_bits(*bits)),
            StaticValuePlan::String(value) => self.vm.alloc_string_value(value.to_string()),
            StaticValuePlan::Symbol(value) => Value::symbol(self.vm.get_or_intern(value)),
            StaticValuePlan::Tuple(elements) => {
                let values = elements.iter().map(|value| self.static_value(value)).collect::<Outcome<Vec<_>>>()?;
                crate::product::finish_tuple(self.vm, values, Vec::new())
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Internal(format!("static tuple materialization failed: {error:?}"))))?
            }
            StaticValuePlan::LabeledTuple { positionals, labeled } => {
                let positionals = positionals.iter().map(|value| self.static_value(value)).collect::<Outcome<Vec<_>>>()?;
                let labeled = labeled
                    .iter()
                    .map(|(label, value)| Ok((self.vm.get_or_intern(label), self.static_value(value)?)))
                    .collect::<Outcome<Vec<_>>>()?;
                crate::product::finish_tuple(self.vm, positionals, labeled)
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Internal(format!("static labeled Tuple materialization failed: {error:?}"))))?
            }
            StaticValuePlan::Sequence { family, elements } => {
                let values = elements.iter().map(|value| self.static_value(value)).collect::<Outcome<Vec<_>>>()?;
                let object = match family {
                    StaticSequenceFamilyRef::Array => Object::Array(ArrayObject::from_vec_frozen(values)),
                    StaticSequenceFamilyRef::Vector => Object::Vector(VectorObject::new(values.into_boxed_slice())),
                };
                Value::obj(self.vm.heap.alloc(object))
            }
            StaticValuePlan::Record(fields) => {
                let values = fields
                    .iter()
                    .map(|(key, value)| Ok((telos_semantic::metadata::stable_identity::from_field_key_ref(key), self.static_value(value)?)))
                    .collect::<Outcome<Vec<_>>>()?;
                crate::product::finish_record(self.vm, values)
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Internal(format!("static record materialization failed: {error:?}"))))?
            }
            StaticValuePlan::Pack { positionals, labeled } => {
                let positionals = positionals.iter().map(|value| self.static_value(value)).collect::<Outcome<Vec<_>>>()?;
                let labeled = labeled
                    .iter()
                    .map(|(label, value)| Ok((self.vm.get_or_intern(label), self.static_value(value)?)))
                    .collect::<Outcome<Vec<_>>>()?;
                crate::product::finish_pack(self.vm, positionals, labeled)
                    .map_err(|error| MaterializeError::Runtime(RuntimeError::Internal(format!("static pack materialization failed: {error:?}"))))?
            }
            StaticValuePlan::Variant { variant, fields } => {
                let owner = self.runtime_declaration(&variant.owner)?;
                let selector = Selector::try_decode_exact(&variant.selector)
                    .map_err(|error| MaterializeError::UnsupportedRuntimeType(format!("invalid static variant selector: {error}").into()))?;
                let semantic = telos_semantic::identity::VariantId::new(owner, selector);
                let runtime = self
                    .vm
                    .adt_registry
                    .variant_by_semantic(&semantic)
                    .ok_or_else(|| MaterializeError::UnsupportedRuntimeType("static variant is not registered".into()))?;
                let mut ordered = fields.clone();
                ordered.sort_by_key(|(index, _)| *index);
                let payload = ordered.iter().map(|(_, value)| self.static_value(value)).collect::<Outcome<Vec<_>>>()?;
                self.vm.construct_variant_value(runtime, payload)?
            }
            StaticValuePlan::SelectorPattern(encoded) => {
                let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(encoded)
                    .map_err(|error| MaterializeError::UnsupportedRuntimeType(format!("invalid static selector pattern: {error}").into()))?;
                Value::obj(self.vm.alloc_selector_pattern(pattern))
            }
        };
        Ok(self.root(value))
    }

    fn descriptor(&mut self, plan: &DescriptorPlan) -> Outcome<Value> {
        let owner = descriptor_owner("TypeDescriptor");
        match plan {
            DescriptorPlan::Top => self.variant(owner, "Top", vec![]),
            DescriptorPlan::Bottom => self.variant(owner, "Bottom", vec![]),
            DescriptorPlan::Applied { head, arguments } => {
                let constructor = self.constructor(head)?;
                let arguments = self.descriptors(arguments)?;
                self.variant(owner, "Applied", vec![constructor, arguments])
            }
            DescriptorPlan::Existential { head, arguments } => {
                let constructor = self.constructor(head)?;
                let arguments = self.descriptors(arguments)?;
                self.variant(owner, "Existential", vec![constructor, arguments])
            }
            DescriptorPlan::Variant { sum, selector } => {
                let sum = self.descriptor(sum)?;
                let selector = Selector::try_decode_exact(selector)
                    .map_err(|error| MaterializeError::UnsupportedRuntimeType(format!("invalid exact-case selector in metadata: {error}").into()))?;
                let selector = self.vm.selector_data_value(&selector)?;
                let selector = self.root(selector);
                self.variant(owner, "Variant", vec![sum, selector])
            }
            DescriptorPlan::Tuple(shape) => {
                let shape = self.tuple_shape(shape, Self::descriptor)?;
                self.variant(owner, "Tuple", vec![shape])
            }
            DescriptorPlan::Union(members) => {
                let members = self.descriptors(members)?;
                self.variant(owner, "Union", vec![members])
            }
            DescriptorPlan::Intersection(members) => {
                let members = self.descriptors(members)?;
                self.variant(owner, "Intersection", vec![members])
            }
            DescriptorPlan::Record { fields, tail } => {
                let row = self.record_row(fields, *tail)?;
                self.variant(owner, "Record", vec![row])
            }
            DescriptorPlan::Callable(callable) => {
                let signature = self.callable_signature(callable)?;
                self.variant(owner, "Callable", vec![signature])
            }
            DescriptorPlan::Singleton(value) => {
                let value = self.static_value(value)?;
                self.variant(owner, "Singleton", vec![value])
            }
            DescriptorPlan::Meta(instance) => {
                let instance = self.descriptor(instance)?;
                self.variant(owner, "Meta", vec![instance])
            }
            DescriptorPlan::Parameter { owner: declaration, index } => {
                let constructor = self.constructor(declaration)?;
                let identity = self.variant(
                    descriptor_owner("ParameterIdentity"),
                    "Declaration",
                    vec![constructor, Value::int(i64::from(*index))],
                )?;
                self.variant(owner, "Parameter", vec![identity])
            }
            DescriptorPlan::BinderParameter { depth, index } => {
                let identity = self.variant(
                    descriptor_owner("ParameterIdentity"),
                    "Binder",
                    vec![Value::int(i64::from(*depth)), Value::int(i64::from(*index))],
                )?;
                self.variant(owner, "Parameter", vec![identity])
            }
        }
    }

    fn field_key(&mut self, key: &FieldKeyRef) -> Outcome<Value> {
        Ok(match key {
            FieldKeyRef::Symbol(name) => Value::symbol(self.vm.get_or_intern(name)),
            FieldKeyRef::String(text) => {
                let value = self.vm.alloc_string_value(text.to_string());
                self.root(value)
            }
            FieldKeyRef::Int(StaticInt::Small(small)) => Value::int(*small),
            FieldKeyRef::Bool(flag) => Value::bool(*flag),
            FieldKeyRef::Int(_) => return Err(MaterializeError::UnsupportedFieldKey),
        })
    }

    fn record_row(&mut self, fields: &[RecordFieldPlan], tail: RowTailPlan) -> Outcome<Value> {
        let mut values = Vec::with_capacity(fields.len());
        for field in fields {
            let key = self.field_key(&field.key)?;
            let ty = self.descriptor(&field.ty)?;
            let presence_name = match field.presence {
                PresencePlan::Required => "Required",
                PresencePlan::Optional => "Optional",
            };
            let presence = self.variant(universe_declaration(&["reflect", "structural"], "Presence"), presence_name, vec![])?;
            values.push(self.data("RecordFieldDescriptor", vec![("key", key), ("type", ty), ("presence", presence)])?);
        }
        let fields = self.pack(values)?;
        let tail = self.variant(descriptor_owner("RowTail"), if tail == RowTailPlan::Open { "Open" } else { "Closed" }, vec![])?;
        self.data("RecordRowDescriptor", vec![("fields", fields), ("tail", tail)])
    }

    fn callable_signature(&mut self, callable: &CallablePlan) -> Outcome<Value> {
        let owner = descriptor_owner("ParameterDescriptor");
        let mut parameters = Vec::with_capacity(callable.parameters.len());
        for parameter in &callable.parameters {
            parameters.push(match parameter {
                ParameterPlan::Positional(ty) => {
                    let ty = self.descriptor(ty)?;
                    self.variant(owner.clone(), "Positional", vec![ty])?
                }
                ParameterPlan::Labeled { label, ty } => {
                    let label = Value::symbol(self.vm.get_or_intern(label));
                    let ty = self.descriptor(ty)?;
                    self.variant(owner.clone(), "Labeled", vec![label, ty])?
                }
                ParameterPlan::Rest { kind, contract } => self.rest_parameter(*kind, contract, Self::descriptor)?,
            });
        }
        let parameters = self.pack(parameters)?;
        let generics = self.pack(Vec::new())?;
        let result = self.descriptor(&callable.result)?;
        self.data(
            "CallableSignature",
            vec![
                ("generics", generics),
                ("parameters", parameters),
                ("result", result),
                ("isConst", Value::bool(false)),
            ],
        )
    }

    #[allow(dead_code)]
    fn reflected_callable_signature(&mut self, callable: &CallableSignaturePlan) -> Outcome<Value> {
        self.reflected_callable_signature_with_result(callable, None)
    }

    fn reflected_callable_signature_with_result(&mut self, callable: &CallableSignaturePlan, result_override: Option<Value>) -> Outcome<Value> {
        let generics = callable
            .generics
            .iter()
            .map(|parameter| self.generic_parameter(parameter))
            .collect::<Outcome<Vec<_>>>()?;
        let generics = self.pack(generics)?;

        let parameters = callable
            .parameters
            .iter()
            .map(|parameter| self.signature_parameter(parameter))
            .collect::<Outcome<Vec<_>>>()?;
        let parameters = self.pack(parameters)?;
        let result = match result_override {
            Some(value) => value,
            None => self.descriptor(&callable.result)?,
        };
        self.data(
            "CallableSignature",
            vec![
                ("generics", generics),
                ("parameters", parameters),
                ("result", result),
                ("isConst", Value::bool(callable.is_const)),
            ],
        )
    }

    fn generic_parameter(&mut self, parameter: &GenericParameterPlan) -> Outcome<Value> {
        let kind = self.kind(&parameter.kind)?;
        let variance_name = match parameter.variance {
            VariancePlan::Covariant => "Covariant",
            VariancePlan::Contravariant => "Contravariant",
            VariancePlan::Invariant => "Invariant",
        };
        let variance = self.variant(universe_declaration(&["reflect", "type_parameter"], "Variance"), variance_name, vec![])?;
        let bounds = parameter.bounds.iter().map(|bound| self.bound(bound)).collect::<Outcome<Vec<_>>>()?;
        let bounds = self.pack(bounds)?;
        self.data(
            "GenericParameterDescriptor",
            vec![
                ("index", Value::int(i64::from(parameter.index))),
                ("kind", kind),
                ("variance", variance),
                ("bounds", bounds),
            ],
        )
    }

    fn signature_parameter(&mut self, parameter: &SignatureParameterPlan) -> Outcome<Value> {
        let owner = descriptor_owner("ParameterDescriptor");
        match parameter {
            SignatureParameterPlan::Positional(ty) => {
                let ty = self.descriptor(ty)?;
                self.variant(owner, "Positional", vec![ty])
            }
            SignatureParameterPlan::Labeled { label, ty } => {
                let label = Value::symbol(self.vm.get_or_intern(label));
                let ty = self.descriptor(ty)?;
                self.variant(owner, "Labeled", vec![label, ty])
            }
            SignatureParameterPlan::Assigned(ty) => {
                let ty = self.descriptor(ty)?;
                self.variant(owner, "Assigned", vec![ty])
            }
            SignatureParameterPlan::Rest { kind, contract } => self.rest_parameter(*kind, contract, Self::descriptor),
        }
    }

    fn rest_parameter<T>(
        &mut self,
        kind: RestKindPlan,
        contract: &RestContractPlan<T>,
        describe: impl FnOnce(&mut Self, &T) -> Outcome<Value>,
    ) -> Outcome<Value> {
        let rest_kind = self.variant(
            descriptor_owner("RestKind"),
            match kind {
                RestKindPlan::Positional => "Positional",
                RestKindPlan::Labeled => "Labeled",
                RestKindPlan::Complete => "Complete",
            },
            vec![],
        )?;
        let owner = descriptor_owner("RestContractDescriptor");
        let contract = match contract {
            RestContractPlan::Unconstrained => self.variant(owner, "Unconstrained", vec![])?,
            RestContractPlan::Element(ty) => {
                let descriptor = describe(self, ty)?;
                self.variant(owner, "Element", vec![descriptor])?
            }
            RestContractPlan::Lane(ty) => {
                let descriptor = describe(self, ty)?;
                self.variant(owner, "Lane", vec![descriptor])?
            }
        };
        self.variant(descriptor_owner("ParameterDescriptor"), "Rest", vec![rest_kind, contract])
    }

    /// Resolves an interned `TypeConstructor` of `declaration`.
    ///
    /// The per-materialization map protects intermediate sharing and recursion.
    /// The VM registry additionally keeps a weak declaration cache: a live
    /// constructor is reused across independent reflection calls, while a
    /// collected handle is evicted lazily and rebuilt.
    fn constructor(&mut self, declaration: &StableDeclarationRef) -> Outcome<Value> {
        if let Some(cached) = self.constructors.get(declaration) {
            return Ok(*cached);
        }

        if let Some(cached) = self.vm.typing_registry.type_constructor_handle(declaration) {
            if self.vm.heap.try_get(cached).is_some() {
                let value = Value::obj(cached);
                self.constructors.insert(declaration.clone(), value);
                return Ok(value);
            }
            self.vm.typing_registry.evict_type_constructor(declaration);
        }

        if !self.in_progress.insert(declaration.clone()) {
            return Err(MaterializeError::CyclicConstructor(Box::new(declaration.clone())));
        }
        let built = self.build_constructor(declaration);
        self.in_progress.remove(declaration);
        let value = built?;
        self.constructors.insert(declaration.clone(), value);
        if let Some(object) = value.as_obj() {
            self.vm.typing_registry.cache_type_constructor(declaration.clone(), object);
        }
        Ok(value)
    }

    fn build_constructor(&mut self, declaration: &StableDeclarationRef) -> Outcome<Value> {
        // A type node may refer to a declaration owned by another loaded
        // metadata pool. Constructor identity follows the stable declaration,
        // not the bundle currently being walked.
        let declaration_bundle = self
            .vm
            .typing_registry
            .lookup_declaration_metadata(declaration)
            .and_then(|metadata| self.vm.typing_registry.get_pool(metadata.pool).cloned());
        let bundle = declaration_bundle.as_ref().map(|loaded| &*loaded.bundle).unwrap_or(self.bundle);
        let plan = match plan_constructor(bundle, declaration) {
            Ok(plan) => plan,
            Err(block @ (ReifyBlock::UndeclaredHead(_) | ReifyBlock::Unsupported(UnsupportedForm::TraitHead))) => {
                if let Some(value) = self.build_trait_constructor(declaration)? {
                    return Ok(value);
                }
                return Err(MaterializeError::Blocked(Box::new(block)));
            }
            Err(block) => return Err(MaterializeError::Blocked(Box::new(block))),
        };
        let module = self.module_of(&plan)?;
        if let Some(module_id) = module.as_obj().and_then(|object| self.vm.heap.try_get(object)).and_then(|object| match object {
            crate::heap::Object::Module(module) => Some(module.id.clone()),
            _ => None,
        }) {
            if self.vm.typing_registry.declaration_identity(&module_id, &plan.name).is_none() {
                return Err(MaterializeError::UnsupportedRuntimeType(
                    format!("TypeConstructor `{}` has no stable declaration registered in this VM for its module", plan.name).into(),
                ));
            }
        }
        let name = Value::symbol(self.vm.get_or_intern(&plan.name));
        let form = match plan.form {
            FormPlan::Class { inheritable } => self.variant(descriptor_owner("DeclarationForm"), "Class", vec![Value::bool(inheritable)])?,
            FormPlan::Data => self.variant(descriptor_owner("DeclarationForm"), "Data", vec![])?,
        };
        let parameters = plan
            .parameters
            .iter()
            .map(|parameter| self.type_parameter(parameter))
            .collect::<Outcome<Vec<_>>>()?;
        let parameters = self.pack(parameters)?;
        self.data(
            "TypeConstructor",
            vec![("name", name), ("module", module), ("form", form), ("parameters", parameters)],
        )
    }

    /// Materializes a trait `TypeConstructor` from loaded semantic snapshot
    /// `TraitSurface` / `TraitHeader` authority when the declaration is a trait
    /// absent from the nominal declaration table.
    fn build_trait_constructor(&mut self, declaration: &StableDeclarationRef) -> Outcome<Option<Value>> {
        let [name] = declaration.path.as_ref() else {
            return Ok(None);
        };
        let Some(module_id) = self
            .vm
            .typing_registry
            .runtime_module_identity(&declaration.module)
            .cloned()
            .or_else(|| telos_semantic::metadata::stable_identity::from_stable_module(&declaration.module).ok())
        else {
            return Ok(None);
        };
        let decl_id = telos_semantic::identity::DeclarationId::new(module_id.clone(), name.clone());
        let found = self.vm.typing_registry.semantic_snapshots().find_map(|snapshot| {
            let surface = snapshot.trait_surfaces.get(&decl_id).cloned();
            let header = snapshot.trait_headers.get(&decl_id).cloned();
            if surface.is_some() || header.is_some() {
                Some((snapshot.clone(), surface, header))
            } else {
                None
            }
        });
        let Some((snapshot, surface, header)) = found else {
            return Ok(None);
        };

        let module = self.module_of_declaration(declaration)?;
        if self.vm.typing_registry.declaration_identity(&module_id, name).is_none() {
            return Err(MaterializeError::UnsupportedRuntimeType(
                format!("TypeConstructor `{name}` has no stable declaration registered in this VM for its module").into(),
            ));
        }

        let stable_decl_for = |vm: &VM, target: &telos_semantic::identity::DeclarationId| -> StableDeclarationRef {
            if let Some(existing) = vm.typing_registry.declaration_identity(&target.module, &target.name) {
                return existing.clone();
            }
            let stable_module = vm
                .typing_registry
                .stable_module_identity(&target.module)
                .cloned()
                .unwrap_or_else(|| telos_semantic::metadata::stable_identity::to_stable_module(&target.module));
            StableDeclarationRef {
                module: stable_module,
                path: Box::new([target.name.clone()]),
            }
        };

        let mut overlay = self.vm.runtime_typing_context.overlay.type_transaction();

        let mut supertrait_specs: Vec<(StableDeclarationRef, Vec<RuntimeTypeRef>)> = Vec::new();
        let mut param_specs: Vec<(
            Box<str>,
            KindPlan,
            VariancePlan,
            Vec<(bool, Option<RuntimeTypeRef>, Option<(StableDeclarationRef, Vec<RuntimeTypeRef>)>)>,
        )> = Vec::new();

        {
            let adapter =
                crate::typing::relation::RuntimeTypes::from_snapshot(&self.vm.runtime_typing_context, &self.vm.typing_registry, Some(snapshot.as_ref()));

            if let Some(surface) = surface.as_ref() {
                for supertrait in surface.direct_supertraits.iter() {
                    let st_decl = stable_decl_for(self.vm, &supertrait.declaration);
                    let mut st_args = Vec::with_capacity(supertrait.arguments.len());
                    for &arg_id in supertrait.arguments.iter() {
                        let Some(arg_ref) = adapter.to_runtime_type_ref(&mut overlay, arg_id) else {
                            return Err(MaterializeError::Blocked(Box::new(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))));
                        };

                        st_args.push(arg_ref);
                    }
                    supertrait_specs.push((st_decl, st_args));
                }
            }

            let generic_sig = surface
                .as_ref()
                .and_then(|s| s.generic_signature.as_ref())
                .or_else(|| header.as_ref().and_then(|h| h.generic_signature.as_ref()));

            if let Some(sig) = generic_sig {
                for &param_id in sig.parameters.iter() {
                    let param = snapshot.store.type_parameter(param_id);
                    if param.mode != telos_semantic::types::parameter::GenericParameterMode::Single {
                        return Err(MaterializeError::Blocked(Box::new(ReifyBlock::Unsupported(UnsupportedForm::PackParameter))));
                    }
                    let kind = match snapshot.store.get_kind(param.kind) {
                        telos_semantic::types::kind::KindData::Type => KindPlan::Type,
                        _ => return Err(MaterializeError::Blocked(Box::new(ReifyBlock::Unsupported(UnsupportedForm::KindShape)))),
                    };
                    let variance = match param.variance {
                        telos_semantic::types::variance::Variance::Covariant => VariancePlan::Covariant,
                        telos_semantic::types::variance::Variance::Contravariant => VariancePlan::Contravariant,
                        telos_semantic::types::variance::Variance::Invariant => VariancePlan::Invariant,
                    };
                    let mut bounds = Vec::new();
                    for constraint in sig.constraints.iter() {
                        match constraint {
                            telos_semantic::types::parameter::GenericConstraint::Subtype { lower, upper } => {
                                if let telos_semantic::types::parameter::TypeTerm::Canonical(lower_id) = lower
                                    && matches!(snapshot.store.get(*lower_id), telos_semantic::types::store::TypeData::Parameter(p) if *p == param_id)
                                    && let telos_semantic::types::parameter::TypeTerm::Canonical(upper_id) = upper
                                {
                                    let Some(upper_ref) = adapter.to_runtime_type_ref(&mut overlay, *upper_id) else {
                                        return Err(MaterializeError::Blocked(Box::new(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))));
                                    };

                                    bounds.push((false, Some(upper_ref), None));
                                }
                            }
                            telos_semantic::types::parameter::GenericConstraint::Conforms { subject, trait_ref } => {
                                if let telos_semantic::types::parameter::TypeTerm::Canonical(subject_id) = subject
                                    && matches!(snapshot.store.get(*subject_id), telos_semantic::types::store::TypeData::Parameter(p) if *p == param_id)
                                {
                                    let bound_decl = stable_decl_for(self.vm, &trait_ref.declaration);
                                    let mut bound_args = Vec::with_capacity(trait_ref.arguments.len());
                                    for &arg_id in trait_ref.arguments.iter() {
                                        let Some(arg_ref) = adapter.to_runtime_type_ref(&mut overlay, arg_id) else {
                                            return Err(MaterializeError::Blocked(Box::new(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))));
                                        };

                                        bound_args.push(arg_ref);
                                    }
                                    bounds.push((true, None, Some((bound_decl, bound_args))));
                                }
                            }
                            telos_semantic::types::parameter::GenericConstraint::Equivalent { .. } => {}
                        }
                    }
                    param_specs.push((param.name.clone(), kind, variance, bounds));
                }
            }
        }

        let delta = overlay.finish();
        self.vm.runtime_typing_context.overlay.commit_type_delta(delta);

        let mut supertrait_values = Vec::with_capacity(supertrait_specs.len());
        for (st_decl, st_args) in supertrait_specs {
            let head = self.constructor(&st_decl)?;
            let mut arg_values = Vec::with_capacity(st_args.len());
            for arg_ref in st_args {
                let arg_plan = runtime_plan_with_binder(self.vm, arg_ref, None, 0)?;
                arg_values.push(self.runtime_descriptor(&arg_plan)?);
            }
            let args_pack = self.pack(arg_values)?;
            let applied = self.variant(descriptor_owner("TypeDescriptor"), "Applied", vec![head, args_pack])?;
            supertrait_values.push(applied);
        }
        let supertraits_pack = self.pack(supertrait_values)?;
        let form = self.variant(descriptor_owner("DeclarationForm"), "Trait", vec![supertraits_pack])?;

        let mut parameter_plans = Vec::with_capacity(param_specs.len());
        for (param_name, kind, variance, raw_bounds) in param_specs {
            let mut bounds = Vec::with_capacity(raw_bounds.len());
            for (is_conforms, upper_ref, conforms_spec) in raw_bounds {
                if is_conforms {
                    if let Some((head, arg_refs)) = conforms_spec {
                        let arguments = arg_refs
                            .into_iter()
                            .map(|arg_ref| runtime_plan_with_binder(self.vm, arg_ref, None, 0).and_then(runtime_plan_to_descriptor))
                            .collect::<Outcome<Vec<_>>>()?;
                        bounds.push(BoundPlan::Conforms { head, arguments });
                    }
                } else if let Some(upper_ref) = upper_ref {
                    let plan = runtime_plan_with_binder(self.vm, upper_ref, None, 0).and_then(runtime_plan_to_descriptor)?;
                    bounds.push(BoundPlan::Subtype(plan));
                }
            }
            parameter_plans.push(TypeParameterPlan {
                name: param_name,
                kind,
                variance,
                bounds,
            });
        }

        let name_val = Value::symbol(self.vm.get_or_intern(name));
        let parameters = parameter_plans
            .iter()
            .map(|parameter| self.type_parameter(parameter))
            .collect::<Outcome<Vec<_>>>()?;
        let parameters = self.pack(parameters)?;
        let ctor = self.data(
            "TypeConstructor",
            vec![("name", name_val), ("module", module), ("form", form), ("parameters", parameters)],
        )?;
        Ok(Some(ctor))
    }

    /// Finds the live module object of the declaration that owns this constructor.
    ///
    /// Loaded source/package modules resolve through the stable-module reverse
    /// index populated when their declaration identities are registered. The
    /// Universe fallback remains for early bootstrap, before every primordial
    /// declaration has necessarily passed through that registration path.
    fn module_of(&mut self, plan: &ConstructorPlan) -> Outcome<Value> {
        self.module_of_declaration(&plan.declaration)
    }

    fn module_of_declaration(&mut self, declaration: &StableDeclarationRef) -> Outcome<Value> {
        let unresolved = || MaterializeError::ModuleNotResolved(Box::new(declaration.clone()));
        let module = &declaration.module;

        if let Some(id) = self.vm.typing_registry.runtime_module_identity(module) {
            let object = self.vm.module_registry.get(id).ok_or_else(unresolved)?.object;
            return Ok(Value::obj(object));
        }

        let StableProjectRef::Builtin { namespace, .. } = &module.project else {
            return Err(unresolved());
        };
        if namespace.as_ref() != "universe" {
            return Err(unresolved());
        }
        let components = module
            .path
            .iter()
            .map(|component| telos_modules::ModuleComponent::from_identifier(component).map_err(|_| unresolved()))
            .collect::<Result<Vec<_>, _>>()?;
        let id = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(components));
        let object = self.vm.module_registry.get(&id).ok_or_else(unresolved)?.object;
        Ok(Value::obj(object))
    }

    fn type_parameter(&mut self, parameter: &TypeParameterPlan) -> Outcome<Value> {
        let name = Value::symbol(self.vm.get_or_intern(&parameter.name));
        let kind = self.kind(&parameter.kind)?;
        let variance_name = match parameter.variance {
            VariancePlan::Covariant => "Covariant",
            VariancePlan::Contravariant => "Contravariant",
            VariancePlan::Invariant => "Invariant",
        };
        let variance = self.variant(universe_declaration(&["reflect", "type_parameter"], "Variance"), variance_name, vec![])?;
        let bounds = parameter.bounds.iter().map(|bound| self.bound(bound)).collect::<Outcome<Vec<_>>>()?;
        let bounds = self.pack(bounds)?;
        self.data(
            "TypeParameterDescriptor",
            vec![("name", name), ("kind", kind), ("variance", variance), ("bounds", bounds)],
        )
    }

    fn bound(&mut self, bound: &BoundPlan) -> Outcome<Value> {
        let owner = descriptor_owner("BoundDescriptor");
        match bound {
            BoundPlan::Conforms { head, arguments } => {
                let constructor = self.constructor(head)?;
                let arguments = self.descriptors(arguments)?;
                self.variant(owner, "Conforms", vec![constructor, arguments])
            }
            BoundPlan::Subtype(upper) => {
                let upper = self.descriptor(upper)?;
                self.variant(owner, "Subtype", vec![upper])
            }
        }
    }

    fn kind(&mut self, kind: &KindPlan) -> Outcome<Value> {
        let owner = universe_declaration(&["type", "domain"], "Kind");
        match kind {
            KindPlan::Type => self.variant(owner, "Type", vec![]),
            KindPlan::Bound(level) => self.variant(owner, "Bound", vec![Value::int(i64::from(*level))]),
            KindPlan::Row(field) => {
                let field = self.kind(field)?;
                self.variant(owner, "Row", vec![field])
            }
            KindPlan::Arrow { parameters, result } => {
                let mut values = Vec::with_capacity(parameters.len());
                for (mode, element) in parameters {
                    let mode_name = match mode {
                        BinderPlan::Single => "Single",
                        BinderPlan::Positional => "Positional",
                        BinderPlan::Labeled => "Labeled",
                        BinderPlan::Complete => "Complete",
                        BinderPlan::Fields => "Fields",
                    };
                    let mode = self.variant(universe_declaration(&["type", "domain"], "BinderMode"), mode_name, vec![])?;
                    let element = self.kind(element)?;
                    let parameter = self.vm.construct_registered_data_named(
                        &universe_declaration(&["type", "domain"], "Parameter"),
                        vec![("mode", mode), ("element", element)],
                    )?;
                    values.push(self.root(parameter));
                }
                let parameters = self.pack(values)?;
                let result = self.kind(result)?;
                self.variant(owner, "Arrow", vec![parameters, result])
            }
        }
    }
}

#[cfg(test)]
mod labeled_tuple_materialization_tests {
    use super::*;
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::header::*;

    #[test]
    fn static_labeled_tuple_materializes_both_ordered_lanes() {
        let bundle = SemanticMetadataBundle {
            header: SemanticMetadataHeader {
                schema_version: TYPE_METADATA_SCHEMA_VERSION,
                semantic_model_version: SEMANTIC_MODEL_VERSION,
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
            aliases: Box::new([]),
            callables: Box::new([]),
            fields: Box::new([]),
            module_roots: Box::new([]),
            runtime_roots: Box::new([]),
            occurrences: Box::new([]),
            static_values: Box::new([]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            extensions: Box::new([]),
        };
        let mut vm = VM::new_kernel();
        let integer = |n| StaticValuePlan::Int(StaticInt::Small(n));
        let plan = StaticValuePlan::LabeledTuple {
            positionals: vec![integer(1), integer(2)],
            labeled: vec![("x".into(), integer(3)), ("y".into(), integer(4))],
        };
        let value = Materializer {
            vm: &mut vm,
            pool: crate::typing::MetadataPoolId(0),
            bundle: &bundle,
            constructors: HashMap::new(),
            in_progress: HashSet::new(),
        }
        .static_value(&plan)
        .unwrap();
        let view = vm.tuple_view_value(value).expect("materialized Tuple");
        assert_eq!(view.positionals(), vec![Value::int(1), Value::int(2)]);
        let labeled = view.labeled_entries();
        assert_eq!(
            labeled.iter().map(|(key, value)| (vm.interner.lookup(*key), *value)).collect::<Vec<_>>(),
            vec![("x", Value::int(3)), ("y", Value::int(4))]
        );
        assert!(vm.pack_view_value(value).is_none());
    }
}
