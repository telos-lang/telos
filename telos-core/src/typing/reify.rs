//! Lazy descriptor materialization and reification rules.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{ClassId, Heap, ObjRef, Object, TypingObject, TypingPayload};
use crate::typing::handle::{RuntimeKindRef, RuntimeSemanticHandle, RuntimeTypeRef};
use crate::typing::registry::RuntimeTypingRegistry;
use crate::value::Value;
use telos_type_meta::type_node::TypeNode;

/// Derives the runtime type from the value's retained specialization, when present.
pub fn runtime_type_of_value(vm: &mut crate::vm::VM, value: Value) -> RuntimeTypeRef {
    // The immediate empty product has canonical Unit type identity, not
    // the nominal implementation class used to dispatch its behavior.
    if value.is_unit() {
        return vm
            .runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Unit".into()));
    }
    if let Some(exact) = value.as_obj().and_then(|object| vm.heap.retained_runtime_type(object)) {
        return exact;
    }
    if let Some(specialization) = vm.runtime_sum_specialization_of(value)
        && let Some(metadata) = vm.adt_registry.specialization(specialization)
    {
        return metadata.exact_type;
    }
    if let Some(crate::heap::Object::Interception(object)) = value.as_obj().and_then(|id| vm.heap.try_get(id)) {
        let object = (**object).clone();
        return object.exact_type(&mut vm.runtime_typing_context);
    }
    let data_id = value
        .as_data_singleton()
        .or_else(|| value.as_obj().and_then(|id| vm.heap.as_data(id).map(|data| data.descriptor)));
    if let Some(descriptor) = data_id.and_then(|id| vm.data_registry.descriptor(id))
        && let Some(exact) = descriptor.exact_type
    {
        return exact;
    }
    if let Some(id) = value.as_obj()
        && vm.heap.is_tuple_like(id)
    {
        if let Some(exact) = retained_tuple_descriptor_type(vm, id).or_else(|| reconstruct_tuple_runtime_type(vm, id)) {
            vm.retain_value_runtime_type(value, exact);
            return exact;
        }
    }
    let class = value.class(vm);
    crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, class)
}

/// A checked construction descriptor already carries the instantiated closed
/// Tuple type. Reconstructing it from values can change its component types
/// (e.g. Bool to the singleton True) and break the compiler's generic bindings.
/// Views must project only their visible coordinates, never inherit the
/// complete backing type. Runtime-built roots without a recipe use the
/// ordinary value-derived reconstruction.
fn retained_tuple_descriptor_type(vm: &mut crate::vm::VM, id: ObjRef) -> Option<RuntimeTypeRef> {
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeTupleElement};
    let (root, visible) = match vm.heap.as_tuple_slice(id) {
        Some(slice) => (
            slice.root(),
            Some((
                slice.positional_start() as usize,
                slice.positional_len() as usize,
                slice.labeled_start() as usize,
                slice.labeled_len() as usize,
            )),
        ),
        None => (id, None),
    };
    let object = vm.heap.as_tuple(root)?;
    let descriptor = vm.anonymous_product_descriptors.get(object.descriptor())?;
    let exact = descriptor.exact_type?;
    let view = vm.tuple_view(root)?;
    let root_pos_len = view.positional_len();
    let root_len = view.len();
    // A closed recipe must match the physical lane census. Legacy/nonclosed
    // forms cannot supply visible component authority.
    let select = |len: usize| -> Option<Vec<usize>> {
        if len != root_len {
            return None;
        }
        let (ps, pn, ls, ln) = visible?;
        let pe = ps.checked_add(pn)?;
        let le = ls.checked_add(ln)?;
        if pe > root_pos_len || le > root_len.checked_sub(root_pos_len)? {
            return None;
        }
        Some((ps..pe).chain(root_pos_len + ls..root_pos_len + le).collect())
    };
    let elements = match exact {
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = vm.typing_registry.get_pool(pool)?;
            let TypeNode::Tuple(elements) = &loaded.bundle.types.get(node.0 as usize)?.form else {
                return None;
            };
            if elements.len() != root_len {
                return None;
            }
            if visible.is_none() {
                return Some(exact);
            }
            select(elements.len())?
                .into_iter()
                .map(|i| RuntimeTupleElement {
                    label: elements[i].label.clone(),
                    ty: RuntimeTypeRef::Base { pool, node: elements[i].ty },
                })
                .collect::<Vec<_>>()
        }
        RuntimeTypeRef::Overlay(node) => {
            let RuntimeOverlayTypeNode::Tuple(elements) = vm.runtime_typing_context.overlay.type_node(node)? else {
                return None;
            };
            if elements.len() != root_len {
                return None;
            }
            if visible.is_none() {
                return Some(exact);
            }
            select(elements.len())?.into_iter().map(|i| elements[i].clone()).collect::<Vec<_>>()
        }
    };
    Some(
        vm.runtime_typing_context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(elements.into_boxed_slice())),
    )
}

fn reconstruct_tuple_runtime_type(vm: &mut crate::vm::VM, id: ObjRef) -> Option<RuntimeTypeRef> {
    if let Some(meta) = vm.heap.as_metadata_tuple(id).cloned() {
        let decl = crate::primitive::route_reflection::universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor");
        let stable_decl = telos_semantic::metadata::stable_identity::to_stable_declaration(&decl);
        let elem_ty = vm.typing_registry.lookup_declaration_metadata(&stable_decl).and_then(|decl_meta| {
            let loaded = vm.typing_registry.get_pool(decl_meta.pool)?;
            let record = loaded.bundle.declarations.get(decl_meta.record.0 as usize)?;
            Some(RuntimeTypeRef::Base {
                pool: decl_meta.pool,
                node: record.form,
            })
        })?;
        let elements = (0..meta.len)
            .map(|_| crate::typing::overlay::RuntimeTupleElement { label: None, ty: elem_ty })
            .collect::<Box<[_]>>();
        return Some(
            vm.runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements)),
        );
    }
    let entries: Vec<(Option<Box<str>>, Value)> = {
        let view = vm.tuple_view(id)?;
        let pos_len = view.positional_len();
        let mut items = Vec::with_capacity(view.len());
        for i in 0..pos_len {
            items.push((None, view.get(i)?));
        }
        for (idx, label) in view.labels().iter().enumerate() {
            let name: Box<str> = vm.resolve_symbol(*label).into();
            items.push((Some(name), view.get(pos_len + idx)?));
        }
        items
    };
    let elements = entries
        .into_iter()
        .map(|(label, elem)| crate::typing::overlay::RuntimeTupleElement {
            label,
            ty: runtime_type_of_value(vm, elem),
        })
        .collect::<Box<[_]>>();
    Some(
        vm.runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements)),
    )
}

impl crate::vm::VM {
    /// Attaches exact type identity once, together with its heap-owned nominal roots.
    pub(crate) fn retain_value_runtime_type(&mut self, value: Value, exact_type: RuntimeTypeRef) {
        let Some(object) = value.as_obj() else { return };
        if self.heap.retained_runtime_type(object).is_some() {
            return;
        }
        let mut pending = vec![exact_type];
        let mut visited = std::collections::HashSet::new();
        let mut classes = std::collections::HashSet::new();
        while let Some(ty) = pending.pop() {
            if !visited.insert(ty) {
                continue;
            }
            if let Some(class) = crate::typing::inspect::nominal_class(&self.runtime_typing_context, &self.typing_registry, ty) {
                classes.insert(class);
            }
            if let Some(children) = crate::typing::inspect::children(&self.runtime_typing_context, &self.typing_registry, ty) {
                pending.extend(children);
            }
        }
        self.heap
            .retain_runtime_type(object, exact_type, classes.into_iter().collect::<Vec<_>>().into_boxed_slice());
    }

    /// Recovers a declaration's exact application from the active construction environment.
    pub(crate) fn retain_class_runtime_type(
        &mut self,
        value: Value,
        class: ClassId,
        environment: crate::typing::RuntimeTypeEnvironmentId,
    ) -> Result<(), RuntimeError> {
        let Some((pool, declaration)) = crate::typing::inspect::declaration_record_for_class(&self.typing_registry, class) else {
            return Ok(());
        };
        let origin = RuntimeTypeRef::Base { pool, node: declaration.form };
        let Some(signature) = declaration.generic_signature else { return Ok(()) };
        let parameters = self
            .typing_registry
            .get_pool(pool)
            .and_then(|loaded| loaded.bundle.generic_signatures.get(signature.0 as usize))
            .ok_or_else(|| RuntimeError::Internal("generic construction signature is unavailable".into()))?
            .parameters
            .clone();
        if parameters.is_empty() {
            return Ok(());
        }
        let env = self
            .runtime_type_environments
            .get(environment)
            .ok_or_else(|| RuntimeError::Internal("generic construction environment is unavailable".into()))?;
        let arguments = parameters
            .iter()
            .map(|parameter| {
                if let Some(bound) = env.get(parameter) {
                    return Ok(crate::typing::overlay::RuntimeStaticArgument::Term(bound));
                }
                if let Some(value) = env.get_value(parameter) {
                    return Ok(crate::typing::overlay::RuntimeStaticArgument::Value {
                        pool: value.pool,
                        node: value.node,
                    });
                }
                Err(RuntimeError::Internal(format!("generic construction has no binding for {parameter:?}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let exact = self
            .runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Applied {
                origin,
                arguments: arguments.into_boxed_slice(),
            });
        self.retain_value_runtime_type(value, exact);
        Ok(())
    }

    /// Native collection factories retain the exact declared result after substitution.
    pub(crate) fn retain_native_result_runtime_type(
        &mut self,
        value: Value,
        method: ObjRef,
        environment: crate::typing::RuntimeTypeEnvironmentId,
    ) -> Result<(), RuntimeError> {
        let Some(object) = value.as_obj() else { return Ok(()) };
        if self.heap.retained_runtime_type(object).is_some() {
            return Ok(());
        }
        // Invocation and Proceed carry their exact applied type intrinsically
        // in their ground indices (INT-REIFIED); a native that returns one
        // (`Invocation.continuation`) has nothing to specialize.
        if matches!(self.heap.try_get(object), Some(crate::heap::Object::Interception(_))) {
            return Ok(());
        }
        let Some(callable) = self.typing_registry.method_semantics.get(method) else {
            return Ok(());
        };
        let Some(loaded) = self.typing_registry.get_pool(callable.pool) else {
            return Ok(());
        };
        let Some(record) = loaded.bundle.callables.get(callable.record.0 as usize) else {
            return Ok(());
        };
        let telos_type_meta::declaration::PublishedTypeSlot::Known { form, .. } = &record.return_type else {
            return Ok(());
        };
        let form = *form;
        if !matches!(
            loaded.bundle.types.get(form.0 as usize).map(|entry| &entry.form),
            Some(TypeNode::Applied { .. })
        ) {
            return Ok(());
        }
        let env = self
            .runtime_type_environments
            .get(environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("native result environment is unavailable".into()))?;
        let Some(exact) = crate::typing::instantiate_ground_type_recipe(
            crate::typing::RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: callable.pool,
                node: form,
            }),
            &env,
            &mut self.runtime_typing_context,
            &self.typing_registry,
        ) else {
            if environment == crate::typing::RuntimeTypeEnvironmentId::EMPTY {
                return Ok(());
            }
            return Err(RuntimeError::Internal("native result specialization is unavailable".into()));
        };
        if crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, exact) == Some(value.class(self)) {
            self.retain_value_runtime_type(value, exact);
        }
        Ok(())
    }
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
