//! Lazy descriptor materialization and reification rules.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{ClassId, Heap, ObjRef, Object, TypingObject, TypingPayload};
use crate::typing::handle::{RuntimeKindRef, RuntimeSemanticHandle, RuntimeTypeRef};
use crate::typing::registry::RuntimeTypingRegistry;
use crate::value::Value;
use telos_type_meta::type_node::TypeNode;

/// Derives the runtime type from the value's retained specialization, when present.
pub fn runtime_type_of_value(vm: &mut crate::vm::VM, value: Value) -> RuntimeTypeRef {
    if let Some(specialization) = vm.runtime_sum_specialization_of(value)
        && let Some(metadata) = vm.adt_registry.specialization(specialization)
    {
        return metadata.exact_type;
    }
    if let Some(crate::heap::Object::Interception(object)) = value.as_obj().and_then(|id| vm.heap.try_get(id)) {
        let object = (**object).clone();
        return object.exact_type(&mut vm.runtime_typing_context);
    }
    let data_id = value.as_data_singleton().or_else(|| {
        value.as_obj().and_then(|id| vm.heap.as_data(id).map(|data| data.descriptor))
    });
    if let Some(descriptor) = data_id.and_then(|id| vm.data_registry.descriptor(id))
        && let Some(exact) = descriptor.exact_type
    {
        return exact;
    }
    let class = value.class(vm);
    crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, class)
}

/// Reifies a type owned by the VM's runtime typing context and its weak cache.
pub fn reify_runtime_type_form(
    context: &mut crate::typing::TypingContextData,
    handle: RuntimeTypeRef,
    registry: &RuntimeTypingRegistry,
    heap: &mut Heap,
    descriptor_class: ClassId,
) -> PhResult<Value> {
    if let RuntimeTypeRef::Overlay(id) = handle
        && let Some(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class }) = context.overlay.type_node(id)
    {
        return Ok(Value::obj(*class));
    }
    if let RuntimeTypeRef::Base { pool, node } = handle
        && let Some(loaded) = registry.get_pool(pool)
        && let Some(entry) = loaded.bundle.types.get(node.0 as usize)
        && let TypeNode::Nominal { ref declaration } = entry.form
        && let Some(class) = registry.resolve_nominal(declaration)
    {
        return Ok(Value::obj(class));
    }
    let semantic_handle = RuntimeSemanticHandle::Type(handle);
    if let Some(&cached) = context.descriptor_cache.get(&semantic_handle)
        && let Some(Object::Typing(object)) = heap.try_get(cached)
        && object.class == descriptor_class
        && matches!(object.payload, TypingPayload::RuntimeDescriptor { handle } if handle == semantic_handle)
    {
        return Ok(Value::obj(cached));
    }
    let descriptor = heap.alloc(Object::Typing(Box::new(TypingObject {
        class: descriptor_class,
        payload: TypingPayload::RuntimeDescriptor { handle: semantic_handle },
    })));
    context.descriptor_cache.insert(semantic_handle, descriptor);
    Ok(Value::obj(descriptor))
}

/// Reifies a runtime semantic type handle into a `Value`.
///
/// Follows Spec 02 invariant:
/// 1. Nominal forms resolve to the existing runtime `ClassObject` (`reify(Int) === Int`).
/// 2. Synthetic forms create or reuse a weakly cached descriptor object (`Object::Typing`).
pub fn reify_type_form(
    context_ref: ObjRef,
    handle: RuntimeTypeRef,
    registry: &RuntimeTypingRegistry,
    heap: &mut Heap,
    descriptor_class: ClassId,
) -> PhResult<Value> {
    // 1. Check if this is a nominal type form in a loaded base pool
    if let RuntimeTypeRef::Base { pool, node } = handle {
        if let Some(loaded) = registry.get_pool(pool) {
            if let Some(entry) = loaded.bundle.types.get(node.0 as usize) {
                if let TypeNode::Nominal { ref declaration } = entry.form {
                    if let Some(class_id) = registry.resolve_nominal(declaration) {
                        return Ok(Value::obj(class_id));
                    }
                }
            }
        }
    }

    let sem_handle = RuntimeSemanticHandle::Type(handle);

    // 2. Probe weak descriptor cache on context using Heap::try_get (NON-PANICKING)
    let context_obj = heap
        .as_typing_object(context_ref)
        .ok_or_else(|| RuntimeError::Internal(format!("ObjRef {context_ref:?} is not a TypingObject")))?;

    if let TypingPayload::Context(ref ctx_data) = context_obj.payload {
        if let Some(&cached_ref) = ctx_data.descriptor_cache.get(&sem_handle) {
            if let Some(Object::Typing(t)) = heap.try_get(cached_ref) {
                if let TypingPayload::Descriptor { context, handle: h } = t.payload {
                    if t.class == descriptor_class && context == context_ref && h == sem_handle {
                        return Ok(Value::obj(cached_ref));
                    }
                }
            }
        }
    }

    // 3. Allocate fresh descriptor
    let descriptor = TypingObject {
        class: descriptor_class,
        payload: TypingPayload::Descriptor {
            context: context_ref,
            handle: sem_handle,
        },
    };
    let desc_ref = heap.alloc(Object::Typing(Box::new(descriptor)));

    // 4. Update weak cache in context
    let context_obj_mut = heap
        .as_typing_object_mut(context_ref)
        .ok_or_else(|| RuntimeError::Internal(format!("ObjRef {context_ref:?} is not a TypingObject")))?;
    if let TypingPayload::Context(ref mut ctx_data) = context_obj_mut.payload {
        ctx_data.descriptor_cache.insert(sem_handle, desc_ref);
    }

    Ok(Value::obj(desc_ref))
}

pub fn reify_kind_form(
    context_ref: ObjRef,
    handle: RuntimeKindRef,
    registry: &RuntimeTypingRegistry,
    heap: &mut Heap,
    type_class: ClassId,
    function_kind_class: ClassId,
) -> PhResult<Value> {
    let is_type = match handle {
        RuntimeKindRef::Overlay(id) => heap
            .as_typing_object(context_ref)
            .and_then(|object| match &object.payload {
                TypingPayload::Context(data) => data
                    .overlay
                    .kind_node(id)
                    .map(|node| matches!(node, crate::typing::overlay::RuntimeOverlayKindNode::Type)),
                TypingPayload::Descriptor { .. } | TypingPayload::RuntimeDescriptor { .. } => None,
            })
            .unwrap_or(false),
        RuntimeKindRef::Base { pool, node } => registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.kinds.get(node.0 as usize))
            .is_some_and(|entry| matches!(entry.node, telos_type_meta::kind::KindNode::Type)),
    };
    if is_type {
        return Ok(Value::obj(type_class));
    }
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::Kind(handle), heap, function_kind_class)
}

/// Reifies any semantic handle into a weakly cached `Object::Typing` descriptor.
pub fn reify_semantic_handle(context_ref: ObjRef, handle: RuntimeSemanticHandle, heap: &mut Heap, descriptor_class: ClassId) -> PhResult<Value> {
    let context_obj = heap
        .as_typing_object(context_ref)
        .ok_or_else(|| RuntimeError::Internal(format!("ObjRef {context_ref:?} is not a TypingObject")))?;

    if let TypingPayload::Context(ref ctx_data) = context_obj.payload {
        if let Some(&cached_ref) = ctx_data.descriptor_cache.get(&handle) {
            if let Some(Object::Typing(t)) = heap.try_get(cached_ref) {
                if let TypingPayload::Descriptor { context, handle: h } = t.payload {
                    if t.class == descriptor_class && context == context_ref && h == handle {
                        return Ok(Value::obj(cached_ref));
                    }
                }
            }
        }
    }

    let descriptor = TypingObject {
        class: descriptor_class,
        payload: TypingPayload::Descriptor { context: context_ref, handle },
    };
    let desc_ref = heap.alloc(Object::Typing(Box::new(descriptor)));

    let context_obj_mut = heap
        .as_typing_object_mut(context_ref)
        .ok_or_else(|| RuntimeError::Internal(format!("ObjRef {context_ref:?} is not a TypingObject")))?;
    if let TypingPayload::Context(ref mut ctx_data) = context_obj_mut.payload {
        ctx_data.descriptor_cache.insert(handle, desc_ref);
    }

    Ok(Value::obj(desc_ref))
}

pub fn reify_type_parameter(
    context_ref: ObjRef,
    handle: crate::typing::handle::RuntimeTypeParameterRef,
    heap: &mut Heap,
    class_id: ClassId,
) -> PhResult<Value> {
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::TypeParameter(handle), heap, class_id)
}

pub fn reify_generic_signature(
    context_ref: ObjRef,
    handle: crate::typing::handle::RuntimeGenericSignatureRef,
    heap: &mut Heap,
    class_id: ClassId,
) -> PhResult<Value> {
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::GenericSignature(handle), heap, class_id)
}

pub fn reify_generic_constraint(
    context_ref: ObjRef,
    handle: crate::typing::handle::RuntimeGenericConstraintRef,
    heap: &mut Heap,
    class_id: ClassId,
) -> PhResult<Value> {
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::GenericConstraint(handle), heap, class_id)
}

pub fn reify_callable_signature(
    context_ref: ObjRef,
    handle: crate::typing::handle::RuntimeCallableSignatureRef,
    heap: &mut Heap,
    class_id: ClassId,
) -> PhResult<Value> {
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::CallableSignature(handle), heap, class_id)
}

pub fn reify_callable_parameter(
    context_ref: ObjRef,
    handle: crate::typing::handle::RuntimeCallableParameterRef,
    heap: &mut Heap,
    class_id: ClassId,
) -> PhResult<Value> {
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::CallableParameter(handle), heap, class_id)
}

pub fn reify_field_signature(
    context_ref: ObjRef,
    handle: crate::typing::handle::RuntimeFieldSignatureRef,
    heap: &mut Heap,
    class_id: ClassId,
) -> PhResult<Value> {
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::FieldSignature(handle), heap, class_id)
}

pub fn reify_type_use(context_ref: ObjRef, handle: crate::typing::handle::RuntimeTypeUseRef, heap: &mut Heap, class_id: ClassId) -> PhResult<Value> {
    reify_semantic_handle(context_ref, RuntimeSemanticHandle::TypeUse(handle), heap, class_id)
}
