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
use crate::heap::ClassId;
use crate::method::RuntimeAccessOrigin;
use crate::primitive::route_reflection::{
    construct_variant, positional_pack, surface_descriptor_empty, surface_descriptor_for_class, surface_descriptor_for_meta_surface,
    surface_descriptor_for_runtime_surface, universe_declaration,
};
use crate::typing::descriptor_plan::{
    BinderPlan, BoundPlan, CallablePlan, CallableSignaturePlan, ConstructorPlan, DescriptorPlan, FormPlan, GenericParameterPlan, KindPlan, ParameterPlan,
    PresencePlan, RecordFieldPlan, ReifyBlock, RestContractPlan, RestKindPlan, RowTailPlan, SignatureParameterPlan, TypeParameterPlan, UnsupportedForm,
    VariancePlan, is_full_record_key_domain, plan_callable_signature, plan_constructor, plan_published_slot, plan_type_node,
};
use crate::typing::handle::{MetadataPoolId, RuntimeCallableParameterRef, RuntimeCallableSignatureRef, RuntimeTypeRef};
use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument, RuntimeSurfaceRow};
use crate::value::Value;
use crate::vm::VM;
use telos_semantic::identity::DeclarationId;
use telos_type_meta::bundle::SemanticMetadataBundle;
use telos_type_meta::declaration::PublishedTypeSlot;
use telos_type_meta::field_key::FieldKeyRef;
use telos_type_meta::identity::{StableDeclarationRef, StableProjectRef};
use telos_type_meta::scalar::StaticInt;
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
    let callable = reject_specialization(handle)?;
    let loaded = vm.typing_registry.get_pool(callable.pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
    let record = loaded
        .bundle
        .callables
        .get(callable.record.0 as usize)
        .cloned()
        .ok_or(MaterializeError::MissingMetadata)?;
    let mut plan = plan_callable_signature(&loaded.bundle, &record)?;
    if force_non_const || result_override.is_some() {
        // Generated proxy stubs are never const-eligible (PROXY-NOT-CONST).
        plan.is_const = false;
    }
    let rooted = vm.stack.len();
    let result = (|| -> Outcome<Value> {
        let override_value = match result_override {
            Some(ret_ref) => {
                let value = reify_runtime_type(vm, ret_ref)?;
                vm.stack.push(value);
                Some(value)
            }
            None => None,
        };
        Materializer {
            vm,
            bundle: &loaded.bundle,
            constructors: HashMap::new(),
            in_progress: HashSet::new(),
        }
        .reflected_callable_signature_with_result(&plan, override_value)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Reifies the canonical `TypeConstructor` handle of one declaration.
///
/// Constructor materialization is kept separate from application reification so
/// route origins and declaration reflection can name the declaration itself
/// without manufacturing a concrete application.
pub fn reify_type_constructor(vm: &mut VM, declaration: &StableDeclarationRef) -> Outcome<Value> {
    let metadata = vm
        .typing_registry
        .lookup_declaration_metadata(declaration)
        .ok_or(MaterializeError::MissingMetadata)?;
    let loaded = vm.typing_registry.get_pool(metadata.pool).cloned().ok_or(MaterializeError::MissingMetadata)?;
    // Validate/plan before entering the VM-owning materializer so unsupported
    // trait heads, malformed bounds, and other exactness failures stay explicit.
    plan_constructor(&loaded.bundle, declaration)?;
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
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
pub fn reify_runtime_type(vm: &mut VM, handle: RuntimeTypeRef) -> Outcome<Value> {
    let plan = runtime_plan(vm, handle, 0)?;
    reify_runtime_plan(vm, &plan)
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
    let bundle = vm.typing_registry.pools().first().cloned().ok_or(MaterializeError::MissingMetadata)?;
    let rooted = vm.stack.len();
    let result = {
        let mut materializer = Materializer {
            vm,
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
pub(crate) fn reify_descriptor_plan(vm: &mut VM, plan: &DescriptorPlan) -> Outcome<Value> {
    let bundle = vm.typing_registry.pools().first().cloned().ok_or(MaterializeError::MissingMetadata)?;
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        bundle: &bundle.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .descriptor(plan);
    vm.stack.truncate(rooted);
    result
}

fn reify_runtime_plan(vm: &mut VM, plan: &RuntimePlan) -> Outcome<Value> {
    if let RuntimePlan::Descriptor(descriptor) = plan {
        return reify_descriptor_plan(vm, descriptor);
    }
    let bundle = vm.typing_registry.pools().first().cloned().ok_or(MaterializeError::MissingMetadata)?;
    let rooted = vm.stack.len();
    let result = Materializer {
        vm,
        bundle: &bundle.bundle,
        constructors: HashMap::new(),
        in_progress: HashSet::new(),
    }
    .runtime_descriptor(plan);
    vm.stack.truncate(rooted);
    result
}

/// Canonical top type used by erased/unparameterized reflection contracts.
pub(crate) fn reify_top_descriptor(vm: &mut VM) -> Outcome<Value> {
    reify_descriptor_plan(vm, &DescriptorPlan::Top)
}

const MAX_RUNTIME_DESCRIPTOR_DEPTH: usize = 128;

enum RuntimePlan {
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
    Tuple(Vec<RuntimePlan>),
    Union(Vec<RuntimePlan>),
    Record {
        fields: Vec<(FieldKeyRef, RuntimePlan, PresencePlan)>,
        tail: RowTailPlan,
    },
    Callable {
        parameters: Vec<(Option<Box<str>>, RuntimePlan)>,
        result: Box<RuntimePlan>,
    },
    Meta(Box<RuntimePlan>),
}

fn runtime_plan(vm: &VM, handle: RuntimeTypeRef, depth: usize) -> Outcome<RuntimePlan> {
    if depth > MAX_RUNTIME_DESCRIPTOR_DEPTH {
        return Err(MaterializeError::UnsupportedRuntimeType(
            "runtime type descriptor depth exceeds the reflection limit".into(),
        ));
    }
    let next = depth + 1;
    match handle {
        RuntimeTypeRef::Base { pool, node } => plan_runtime_base_node(vm, pool, node, depth),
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
                RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                    let origin = runtime_plan(vm, origin, next)?;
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
                            RuntimeStaticArgument::Term(ty) => planned.push(runtime_plan(vm, ty, next)?),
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
                            RuntimeStaticArgument::Value { .. } => {
                                return Err(MaterializeError::UnsupportedRuntimeType(
                                    "general static-value type arguments are not reifiable as TypeDescriptor values".into(),
                                ));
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
                    .map(|member| runtime_plan(vm, member, next))
                    .collect::<Outcome<Vec<_>>>()
                    .map(RuntimePlan::Union),
                RuntimeOverlayTypeNode::Tuple(elements) => {
                    if elements.iter().any(|element| element.label.is_some()) {
                        return Err(MaterializeError::UnsupportedRuntimeType(
                            "labeled runtime tuple descriptors are not represented by TypeDescriptor.Tuple".into(),
                        ));
                    }
                    elements
                        .iter()
                        .map(|element| runtime_plan(vm, element.ty, next))
                        .collect::<Outcome<Vec<_>>>()
                        .map(RuntimePlan::Tuple)
                }
                RuntimeOverlayTypeNode::Pack(_) | RuntimeOverlayTypeNode::OpenPack { .. } => Err(MaterializeError::UnsupportedRuntimeType(
                    "argument packs have no canonical TypeDescriptor case".into(),
                )),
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
                            Ok((key, runtime_plan(vm, field.ty, next)?, PresencePlan::Required))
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
                        if parameter.rest {
                            return Err(MaterializeError::UnsupportedRuntimeType(
                                "runtime callable rest parameters do not retain an exact RestKind contract".into(),
                            ));
                        }
                        planned.push((parameter.label, runtime_plan(vm, parameter.ty, next)?));
                    }
                    Ok(RuntimePlan::Callable {
                        parameters: planned,
                        result: Box::new(runtime_plan(vm, return_type, next)?),
                    })
                }
                RuntimeOverlayTypeNode::TypeLambda { .. } => Err(MaterializeError::UnsupportedRuntimeType(
                    "type-level lambdas have no canonical TypeDescriptor case".into(),
                )),
                RuntimeOverlayTypeNode::Special(name) => Err(MaterializeError::UnsupportedRuntimeType(
                    format!("runtime special type `{name}` has no canonical TypeDescriptor case").into(),
                )),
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
            }
        }
    }
}

fn is_meta_declaration(declaration: &StableDeclarationRef) -> bool {
    matches!(&declaration.module.project, StableProjectRef::Builtin { namespace, .. } if namespace.as_ref() == "universe")
        && declaration.module.path.iter().map(AsRef::as_ref).eq(["type", "type"])
        && declaration.path.iter().map(AsRef::as_ref).eq(["Meta"])
}

fn plan_runtime_base_node(vm: &VM, pool: MetadataPoolId, node: TypeNodeId, depth: usize) -> Outcome<RuntimePlan> {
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

    match plan_type_node(&loaded.bundle, node) {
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
                            [StaticArgumentRef::Term(instance)] => Ok(RuntimePlan::Meta(Box::new(plan_runtime_base_node(vm, pool, *instance, next)?))),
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
                            StaticArgumentRef::Term(term) => planned.push(plan_runtime_base_node(vm, pool, *term, next)?),
                            StaticArgumentRef::DynamicType => return Err(ReifyBlock::DynamicArgument.into()),
                            StaticArgumentRef::RecordRow(row) => {
                                let tail = match (&row.tail, &row.remainder) {
                                    (None, None) => RowTailPlan::Closed,
                                    (None, Some(AnonymousRecordRemainderRef::Unconstrained)) => RowTailPlan::Open,
                                    (None, Some(AnonymousRecordRemainderRef::KeyedUnconstrained { key_type })) if is_full_record_key_domain(&loaded.bundle, *key_type) => RowTailPlan::Open,
                                    _ => return Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail).into()),
                                };
                                let fields = row
                                    .fields
                                    .iter()
                                    .map(|field| {
                                        Ok((
                                            field.key.clone(),
                                            plan_runtime_base_node(vm, pool, field.ty, next + 1)?,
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
                    .map(|member| plan_runtime_base_node(vm, pool, *member, next))
                    .collect::<Outcome<Vec<_>>>()
                    .map(RuntimePlan::Union),
                TypeNode::Tuple(elements) => {
                    let mut plans = Vec::with_capacity(elements.len());
                    for element in elements.iter() {
                        if element.label.is_some() {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::LabeledTupleElement).into());
                        }
                        if element.presence != StructuralMemberPresenceRef::Required {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement).into());
                        }
                        plans.push(plan_runtime_base_node(vm, pool, element.ty, next)?);
                    }
                    Ok(RuntimePlan::Tuple(plans))
                }
                TypeNode::Record(fields) => {
                    let fields = fields
                        .iter()
                        .map(|field| {
                            Ok((
                                field.key.clone(),
                                plan_runtime_base_node(vm, pool, field.ty, next)?,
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
                        AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } if is_full_record_key_domain(&loaded.bundle, key_type) => RowTailPlan::Open,
                        AnonymousRecordRemainderRef::Typed(_) | AnonymousRecordRemainderRef::KeyedUnconstrained { .. } | AnonymousRecordRemainderRef::KeyedTyped { .. } => {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail).into());
                        }
                    };
                    let fields = record
                        .fields
                        .iter()
                        .map(|field| {
                            Ok((
                                field.key.clone(),
                                plan_runtime_base_node(vm, pool, field.ty, next)?,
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
                        if parameter.rest {
                            return Err(ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane).into());
                        }
                        parameters.push((parameter.label.clone(), plan_runtime_base_node(vm, pool, parameter.ty, next)?));
                    }
                    Ok(RuntimePlan::Callable {
                        parameters,
                        result: Box::new(plan_runtime_base_node(vm, pool, callable.return_type, next)?),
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
fn reject_specialization(handle: RuntimeCallableSignatureRef) -> Outcome<RuntimeCallableSignatureRef> {
    if handle.specialization_receiver.is_some() {
        Err(MaterializeError::SpecializedReceiver)
    } else {
        Ok(handle)
    }
}

struct Materializer<'a> {
    vm: &'a mut VM,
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
        let pack = positional_pack(self.vm, values)
            .map_err(|error| MaterializeError::Runtime(RuntimeError::Message(format!("pack construction failed: {error:?}"))))?;
        Ok(self.root(pack))
    }

    fn descriptors(&mut self, plans: &[DescriptorPlan]) -> Outcome<Value> {
        let values = plans.iter().map(|plan| self.descriptor(plan)).collect::<Outcome<Vec<_>>>()?;
        self.pack(values)
    }

    fn runtime_descriptors(&mut self, plans: &[RuntimePlan]) -> Outcome<Value> {
        let values = plans.iter().map(|plan| self.runtime_descriptor(plan)).collect::<Outcome<Vec<_>>>()?;
        self.pack(values)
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
            RuntimePlan::Tuple(elements) => {
                let elements = self.runtime_descriptors(elements)?;
                self.variant(owner, "Tuple", vec![elements])
            }
            RuntimePlan::Union(members) => {
                let members = self.runtime_descriptors(members)?;
                self.variant(owner, "Union", vec![members])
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

    fn runtime_callable_signature(&mut self, parameters: &[(Option<Box<str>>, RuntimePlan)], result: &RuntimePlan) -> Outcome<Value> {
        let owner = descriptor_owner("ParameterDescriptor");
        let mut built = Vec::with_capacity(parameters.len());
        for (label, ty) in parameters {
            let ty = self.runtime_descriptor(ty)?;
            built.push(match label {
                Some(label) => {
                    let label = Value::symbol(self.vm.get_or_intern(label));
                    self.variant(owner.clone(), "Labeled", vec![label, ty])?
                }
                None => self.variant(owner.clone(), "Positional", vec![ty])?,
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
            DescriptorPlan::Tuple(elements) => {
                let elements = self.descriptors(elements)?;
                self.variant(owner, "Tuple", vec![elements])
            }
            DescriptorPlan::Union(members) => {
                let members = self.descriptors(members)?;
                self.variant(owner, "Union", vec![members])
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
                let StaticInt::Small(small) = value else {
                    return Err(MaterializeError::LargeSingleton);
                };
                self.variant(owner, "Singleton", vec![Value::int(*small)])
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
            SignatureParameterPlan::Rest { kind, contract } => {
                let rest_kind = self.variant(
                    descriptor_owner("RestKind"),
                    match kind {
                        RestKindPlan::Positional => "Positional",
                        RestKindPlan::Labeled => "Labeled",
                        RestKindPlan::Complete => "Complete",
                    },
                    vec![],
                )?;
                let contract_owner = descriptor_owner("RestContractDescriptor");
                let contract = match contract {
                    RestContractPlan::Unconstrained => self.variant(contract_owner, "Unconstrained", vec![])?,
                    RestContractPlan::Element(descriptor) => {
                        let descriptor = self.descriptor(descriptor)?;
                        self.variant(contract_owner, "Element", vec![descriptor])?
                    }
                    RestContractPlan::Lane(descriptor) => {
                        let descriptor = self.descriptor(descriptor)?;
                        self.variant(contract_owner, "Lane", vec![descriptor])?
                    }
                };
                self.variant(owner, "Rest", vec![rest_kind, contract])
            }
        }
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
        let plan = plan_constructor(bundle, declaration)?;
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

    /// Finds the live module object of the declaration that owns this constructor.
    ///
    /// Loaded source/package modules resolve through the stable-module reverse
    /// index populated when their declaration identities are registered. The
    /// Universe fallback remains for early bootstrap, before every primordial
    /// declaration has necessarily passed through that registration path.
    fn module_of(&mut self, plan: &ConstructorPlan) -> Outcome<Value> {
        let unresolved = || MaterializeError::ModuleNotResolved(Box::new(plan.declaration.clone()));
        let module = &plan.declaration.module;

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
