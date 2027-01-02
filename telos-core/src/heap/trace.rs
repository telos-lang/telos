//! Precise tracing: the outgoing-edge enumeration the collector marks through.
//!
//! Realises [memory-management.md §2.3](../../../docs/spec/v0.2/memory-management.md)
//! (normative) per [ADR-0050](../../../docs/adr/accepted/0050-non-moving-mark-sweep-collector.md)
//! §3. One exhaustive `match` over [`Object`] yields every child handle an object
//! stores; [`Heap::collect`](super::Heap::collect) drives it from a worklist.
//!
//! Two disciplines this module exists to enforce:
//!
//! 1. **Exhaustive match, no wildcard.** A new [`Object`] variant must fail to
//!    compile until it declares its edges. There is deliberately no `_ => {}` arm.
//! 2. **`Value` children only through [`Value::gc_obj_ref`].** Never match `Value`'s
//!    arms here — that accessor is the seam that keeps this file independent of a
//!    future NaN-boxed `Value` ([ADR-0010](../../../docs/adr/accepted/0010-tagged-value-enum.md)).
//!
//! **The known gap:** the exhaustive match catches a new *variant*, never a new
//! *field* on an existing variant. Five edges (`Class.attributes`,
//! `Method.attributes`, `Method.contracts`, `Module.attributes`, `Fiber.checking`)
//! reached HEAD unnoticed exactly that way — see forge finding F6. When adding a
//! handle-bearing field to any payload struct below, add it here **and** to
//! memory-management.md §2.3 in the same change.

use super::{ObjRef, Object, Upvalue};
use crate::frame::{CallContext, CallFrame};
use crate::method::MethodKind;
use crate::value::Value;

/// Calls `push` once for every handle `frame` stores.
///
/// Shared by [`trace_object`]'s `Fiber` arm (a parked fiber's saved frames) and
/// the VM's root enumeration (the running fiber's live `frames` mirror), so the
/// two can never disagree about a frame's edges
/// ([memory-management.md §2.1/§2.3](../../../docs/spec/v0.2/memory-management.md)).
///
/// `home_frame_token` is **not** an edge: a [`crate::frame::FrameToken`] is an
/// index plus a generation counter, not a handle.
pub fn trace_frame(frame: &CallFrame, push: &mut impl FnMut(ObjRef)) {
    push(frame.closure);
    if let Some(guard) = frame.foreign_receiver_guard {
        push(guard.layout_owner);
    }
    if let Some(boundary) = frame.checked_return {
        if let Some(module) = boundary.viewer_module {
            push(module);
        }
    }
    if let Some(boundary) = frame.callee_return_integrity {
        if let Some(module) = boundary.viewer_module {
            push(module);
        }
    }
    match frame.context {
        CallContext::Instance { instance } => push(instance),
        CallContext::Class { class } => push(class),
        CallContext::Module { module } => push(module),
        // An immediate receiver (`Bool`/`Number`/`Symbol`) carries no handle —
        // but it is still a `Value`, so it goes through the `as_obj` seam rather
        // than being assumed handle-free.
        CallContext::Immediate { value } => {
            if let Some(id) = value.gc_obj_ref() {
                push(id);
            }
        }
    }
}

/// Calls `push` once for every handle `value` points at (zero or one).
fn trace_value(value: Value, push: &mut impl FnMut(ObjRef)) {
    if let Some(id) = value.gc_obj_ref() {
        push(id);
    }
}

/// Calls `push` once for every handle `obj` stores — its outgoing edges.
///
/// Normative edge set: [memory-management.md §2.3](../../../docs/spec/v0.2/memory-management.md).
/// `push` may be called with the same handle more than once; the caller
/// de-duplicates via the mark set.
///
/// Tracing a **currently-running** fiber's `FiberObject` is harmless but
/// pointless: its `stack`/`frames`/`open_upvalues`/`checking` buffers are empty
/// while the VM mirror holds the authoritative state (§2.3). The VM roots the
/// mirror.
pub fn trace_object(obj: &Object, layouts: &crate::product::ProductLayoutRegistry, push: &mut impl FnMut(ObjRef)) {
    match obj {
        Object::Instance(inst) => {
            push(inst.class);
            for slot in inst.slots.iter() {
                trace_value(*slot, push);
            }
            if let Some(state) = inst.proxy_state.as_ref() {
                state.trace_handles(push);
            }
        }
        Object::Class(class) => {
            push(class.class);
            if let Some(sup) = class.superclass {
                push(sup);
            }
            // Methods are heap objects; the map's keys are `Symbol`s (non-roots).
            for method in class.methods.values() {
                push(*method);
            }
            for method in class.rest_methods.values() {
                push(*method);
            }
            for slot in class.static_slots.iter() {
                trace_value(*slot, push);
            }
            // Retained `@attribute` instances (M-ATTR-ROOT). `name` is a Rust
            // `String`, `field_slots`/`base_names` hold only `Symbol`s — none are edges.
            for attr in &class.attributes {
                trace_value(*attr, push);
            }
            for attrs in class.storage_member_attributes.values() {
                for attr in attrs {
                    trace_value(*attr, push);
                }
            }
            for attrs in class.data_component_attributes.values() {
                for attr in attrs {
                    trace_value(*attr, push);
                }
            }
        }
        Object::Method(method) => {
            // A primitive holds a Rust fn pointer — no Telos handle. A bytecode
            // method's constants live in its `ClosureObject`, not here.
            match method.kind {
                MethodKind::Closure(closure) => push(closure),
                MethodKind::Primitive(_) => {}
                MethodKind::ModuleProjection(projection) => match projection {
                    crate::method::ModuleProjection::BindingGet(binding) | crate::method::ModuleProjection::BindingSet(binding) => push(binding.module),
                    crate::method::ModuleProjection::StaticConstantGet(reference) => push(reference.module),
                    crate::method::ModuleProjection::ModuleGet(module) => push(module),
                    crate::method::ModuleProjection::ForwardMethod { target_method, receiver } => {
                        push(target_method);
                        push(receiver);
                    }
                },
                MethodKind::RouteHead | MethodKind::ProxyStub | MethodKind::AttributeProvided | MethodKind::InheritedAlias => {}
            }
            if let Some(delegate) = method.inherited_alias.as_ref().and_then(|alias| alias.delegate) {
                push(delegate);
            }
            match method.route.as_deref() {
                Some(crate::method::MethodRoute::Head { arms }) => {
                    for arm in arms.iter().flatten() {
                        push(*arm);
                    }
                }
                Some(crate::method::MethodRoute::Arm(arm)) => {
                    for (_, classes) in &arm.slots {
                        for class in classes.iter() {
                            push(*class);
                        }
                    }
                }
                None => {}
            }
            if let Some(holder) = method.holder {
                push(holder);
            }
            if let Some(access_owner) = method.access_owner {
                push(access_owner);
            }
            // `@requires`/`@ensures`/`@invariant` metadata (U-ANNOT-CONTRACTS):
            // the `.0` is a `Symbol`, the `.1` is the predicate `Value`.
            if let Some(contracts) = &method.contracts {
                for (_sym, value) in contracts {
                    trace_value(*value, push);
                }
            }
            for attr in &method.attributes {
                trace_value(*attr, push);
            }
            if let Some(crate::method::MethodAttributeChain::Ready(chain)) = &method.attribute_chain {
                for mediator in chain.mediators.iter() {
                    trace_value(mediator.value, push);
                }
                if let crate::method::RuntimeAttributeChainBody::Provided { value, .. } = &chain.body {
                    trace_value(*value, push);
                }
            }
            if let Some(plan) = &method.resolved_activation_plan {
                push(plan.body_method);
                for mediator in plan.mediators.iter() {
                    trace_value(mediator.value, push);
                }
                if let crate::method::RuntimeAttributeChainBody::Provided { value, .. } = &plan.body {
                    trace_value(*value, push);
                }
            }
        }
        Object::Module(module) => {
            if let Some(behavior_class) = module.behavior_class {
                push(behavior_class);
            }
            if let Some(closure) = module.closure {
                push(closure);
            }
            if let Some(pkg) = module.package {
                push(pkg);
            }
            if let Some(root_pkg) = module.root_package {
                push(root_pkg);
            }
            for global in &module.globals {
                trace_value(*global, push);
            }
            for constant in module.static_constants.values().chain(module.static_family_allocations.values()) {
                trace_value(*constant, push);
            }
            for registration in &module.attribute_registrations {
                trace_value(registration.key, push);
                trace_value(registration.metadata, push);
            }
            for attrs in module.declaration_attributes.values() {
                for attr in attrs {
                    trace_value(*attr, push);
                }
            }
            for export in module.exports.values() {
                match export {
                    crate::heap::RuntimeExportRef::Binding(b) => push(b.module),
                    crate::heap::RuntimeExportRef::StaticConstant(reference) => push(reference.module),
                    crate::heap::RuntimeExportRef::Module(obj) => push(*obj),
                }
            }
            for read in &module.linked_reads {
                match read {
                    crate::modules::RuntimeLinkedRead::Binding(b) => push(b.module),
                    crate::modules::RuntimeLinkedRead::StaticConstant(reference) => push(reference.module),
                    crate::modules::RuntimeLinkedRead::Module(obj) => push(*obj),
                }
            }
        }
        Object::Closure(closure) => {
            push(closure.module);
            if let Some(context) = closure.intrinsic_context {
                trace_value(context.receiver, push);
            }
            if let Some(lexical_class) = closure.lexical_class {
                push(lexical_class);
            }
            if let Some(super_anchor) = closure.super_anchor {
                push(super_anchor);
            }
            if let Some(guard) = closure.foreign_receiver_guard {
                push(guard.layout_owner);
            }
            for upvalue in &closure.upvalues {
                push(*upvalue);
            }
            // The constant pool holds string literals and selector symbols.
            for constant in &closure.callable.chunk.constants {
                trace_value(*constant, push);
            }
        }
        // A leaf: `value: String` + `hash: u32`, no handles.
        Object::Str(_) => {}
        Object::Block(block) => {
            // The block *is* the only retainer of its closure once passed around.
            // `home_frame_token` is an index+generation, not a handle.
            push(block.closure);
        }
        Object::BoundMethod(bound) => {
            push(bound.method);
            if let Some(arms) = &bound.route_arms {
                for arm in arms.iter().flatten().copied() {
                    push(arm);
                }
            }
            trace_value(bound.receiver, push);
        }
        Object::Upvalue(upvalue) => match upvalue {
            // NOT merely a stack index: the aliased slot lives on `fiber`'s stack,
            // which is the VM mirror only while that fiber is *current* — otherwise
            // it is parked inside the `FiberObject`, reachable only via this handle.
            Upvalue::Open { fiber, slot: _ } => push(*fiber),
            Upvalue::Closed(value) => trace_value(*value, push),
        },
        Object::List(list) => {
            for element in list.elements() {
                trace_value(*element, push);
            }
        }
        Object::Buffer(buffer) | Object::BoundedStorage(buffer) => {
            for element in buffer.elements() {
                trace_value(*element, push);
            }
        }
        Object::Slice(slice) => push(slice.owner()),
        Object::Array(array) => {
            for element in array.elements() {
                trace_value(*element, push);
            }
        }
        Object::Vector(vector) | Object::FrozenStorage(vector) => {
            for element in vector.elements() {
                trace_value(*element, push);
            }
        }
        Object::ArrayLiteralBuilder(builder) => {
            for element in builder.elements() {
                trace_value(*element, push);
            }
        }
        Object::Fiber(fiber) => {
            for value in &fiber.stack {
                trace_value(*value, push);
            }
            for frame in &fiber.frames {
                trace_frame(frame, push);
            }
            for cell in fiber.open_upvalues.values() {
                push(*cell);
            }
            if let Some(consumer) = fiber.consumer {
                push(consumer.fiber);
            }
            if let Some(observer) = fiber.completion_observer {
                push(observer);
            }
            trace_value(fiber.result, push);
            if let Some(occurrence) = &fiber.occurrence {
                occurrence.trace_roots(push);
            }
            if let Some(entry) = fiber.entry {
                push(entry);
            }
            // Receivers under `@invariant` re-entrancy checking (U-ANNOT-CONTRACTS).
            for receiver in &fiber.checking {
                push(*receiver);
            }
            fiber.control_stack.trace_roots(push);
            if let Some(lease) = &fiber.bilateral_dispatch_world {
                lease.trace_handles(push);
            }
        }
        // `Set` shares `MapObject`; its `.1` slots are always `Value::Nil`, which
        // `gc_obj_ref` filters out — so one arm body is correct for both.
        Object::MutMap(map) | Object::MutSet(map) => {
            for (key, value) in map.entries() {
                trace_value(key, push);
                trace_value(value, push);
            }
        }
        Object::MutableBag(bag) => {
            for (key, _) in bag.entries() {
                trace_value(key, push);
            }
        }
        Object::IndexedDict(dict) => {
            for (key, value) in dict.entries() {
                trace_value(key, push);
                trace_value(value, push);
            }
        }
        Object::OrderedSet(set) => {
            for value in set.entries() {
                trace_value(value, push);
            }
        }
        Object::PersistentHashNode(node) => match &**node {
            crate::heap::PersistentHashNode::Leaf { key, payload, .. } => {
                trace_value(*key, push);
                trace_value(*payload, push);
            }
            crate::heap::PersistentHashNode::Collision { entries, .. } => {
                for (key, payload) in entries.iter() {
                    trace_value(*key, push);
                    trace_value(*payload, push);
                }
            }
            crate::heap::PersistentHashNode::Branch { children, .. } => {
                for &child in children.iter() {
                    push(child);
                }
            }
        },
        Object::Bag(bag) => {
            if let Some(root) = bag.root() {
                push(root);
            }
        }
        Object::Set(keyed) | Object::Map(keyed) => {
            if let Some(root) = keyed.root() {
                push(root);
            }
            if let Some(order) = keyed.order() {
                push(order);
            }
        }
        Object::SetIter(cursor) | Object::MapIter(cursor) => {
            push(cursor.source());
            if let Some(leaf) = cursor.cached_leaf().1 {
                push(leaf);
            }
        }
        Object::Bijection(b) => {
            if let Some(root) = b.forward_root() {
                push(root);
            }
            if let Some(root) = b.reverse_root() {
                push(root);
            }
        }
        // `Bytes` holds raw octets, never a `Value` — nothing to visit. An
        // explicit arm (not a `_` wildcard) so the match stays exhaustive and
        // the next variant's author is forced to decide (impl/bytes.md §2.3).
        Object::Bytes(_) => {}
        Object::Tuple(tuple) => {
            if let Some(layout) = layouts.get(tuple.storage().layout_id()) {
                for &offset in layout.value_slot_offsets() {
                    let offset = offset as usize;
                    trace_value(
                        Value::from_raw_words(tuple.storage().words()[offset], tuple.storage().words()[offset + 1]),
                        push,
                    );
                }
            }
        }
        Object::TupleSlice(slice) => {
            push(slice.root());
        }
        Object::MetadataTuple(meta) => {
            if let Some(module) = meta.sequence.viewer_module {
                push(module);
            }
        }
        Object::Record(record) => {
            if let Some(layout) = layouts.get(record.storage().layout_id()) {
                for &offset in layout.value_slot_offsets() {
                    let offset = offset as usize;
                    trace_value(
                        Value::from_raw_words(record.storage().words()[offset], record.storage().words()[offset + 1]),
                        push,
                    );
                }
            }
        }
        Object::Range(range) => {
            if let Some(lower) = range.lower() {
                trace_value(lower, push);
            }
            if let Some(upper) = range.upper() {
                trace_value(upper, push);
            }
        }
        Object::Family(family) => {
            trace_value(family.receiver, push);
            if let super::object::FamilySpec::Pattern(pattern) = family.spec {
                push(pattern);
            }
            if let Some(authority) = family.exact_authority {
                for handle in [authority.access, authority.origin.module, authority.origin.package].into_iter().flatten() {
                    push(handle);
                }
            }
            if let Some(authority) = &family.pattern_authority {
                for handle in [authority.access, authority.origin.module, authority.origin.package].into_iter().flatten() {
                    push(handle);
                }
            }
            for entry in family.conditional.iter() {
                push(entry.declaring_class);
                push(entry.fallback_method);
            }
            // Exact and pattern-member trait dispatch entries hold no direct
            // `ObjRef`s. Captured conformance environments are rooted via
            // `VM::runtime_conformance_environments` and detached callables
            // via `VM::detached_method_objects`.
        }
        Object::UnboundFamily(family) => {
            if let super::object::FamilySpec::Pattern(pattern) = family.spec {
                push(pattern);
            }
            if let Some(authority) = family.exact_authority {
                for handle in [authority.access, authority.origin.module, authority.origin.package].into_iter().flatten() {
                    push(handle);
                }
            }
            if let Some(authority) = &family.pattern_authority {
                for handle in [authority.access, authority.origin.module, authority.origin.package].into_iter().flatten() {
                    push(handle);
                }
            }
            for entry in family.conditional.iter() {
                push(entry.declaring_class);
                push(entry.fallback_method);
            }
        }
        Object::SelectorPattern(_) => {}
        Object::MethodFamily(family) => {
            push(family.source_behavior);
            push(family.pattern);
            for binding in family.exact_methods.values() {
                binding.trace_handles(push);
            }
            for binding in &family.rest_candidates {
                binding.trace_handles(push);
            }
        }
        Object::BoundMethodFamily(family) => {
            push(family.family);
            trace_value(family.receiver, push);
        }
        // `LargeInt` holds an arbitrary-precision integer, no `Value` handles.
        Object::LargeInt(_) => {}
        Object::PackBuilder(builder) => {
            if let Some(source) = builder.complete_tuple_source() {
                trace_value(source.value, push);
            }
            for value in builder.positionals().iter().chain(builder.labeled_values()) {
                trace_value(*value, push);
            }
        }
        Object::RecordLiteralBuilder(builder) => {
            for (_, value) in builder.entries() {
                trace_value(*value, push);
            }
        }
        Object::Project(proj) => {
            trace_value(proj.manifest, push);
            push(proj.root_package);
            trace_value(proj.dependencies, push);
            if let Some(entry) = proj.development_entry {
                push(entry);
            }
            push(proj.identity);
        }
        Object::ExportTable(table) => {
            push(table.module);
            trace_value(table.names_tuple, push);
            for descriptor in table.descriptors.values() {
                trace_value(*descriptor, push);
            }
        }
        Object::ChildModuleTable(table) => {
            push(table.package);
            trace_value(table.names_tuple, push);
            for child in table.children.values() {
                push(*child);
            }
        }
        Object::DebugFormatter(fmt) => {
            if let Ok(state) = fmt.state.try_borrow() {
                for &ancestor in &state.ancestors {
                    push(ancestor);
                }
            }
        }
        Object::DebugBuilder(builder) => {
            push(builder.formatter);
        }
        Object::ModuleIdentity(_) => {}
        Object::PackageIdentity(_) => {}
        Object::ProjectIdentity(_) => {}
        Object::Typing(t) => {
            push(t.class);
            match &t.payload {
                super::TypingPayload::Context(_) => {
                    // Weak cache entries are intentionally NOT traced!
                }
                super::TypingPayload::Descriptor { context, .. } => {
                    push(*context);
                }
                super::TypingPayload::RuntimeDescriptor { .. } => {}
            }
        }
        Object::AttributeInvocation(object) => object.trace_handles(push),
        Object::AttributeLayoutSlot(object) => {
            push(object.class);
            if let Some(resolved) = object.resolved.get() {
                push(resolved.declaring_class);
            }
        }
        Object::StorageCell(object) => object.trace_handles(push),
        Object::Raised(occurrence) => occurrence.trace_roots(push),
        Object::Interception(object) => {
            push(object.class);
            let call = match &object.payload {
                super::InterceptionPayload::Invocation { call, message } => {
                    if let Some(message) = message {
                        trace_value(*message, push);
                    }
                    call
                }
                super::InterceptionPayload::Proceed { call, .. } => call,
            };
            trace_value(call.target, push);
            push(call.arm);
            for value in &call.arguments {
                trace_value(*value, push);
            }
            if let Some(class) = call.access_class {
                push(class);
            }
            if let Some(module) = call.site_viewer_module {
                push(module);
            }
            if let Some(module) = call.access_origin.module {
                push(module);
            }
            if let Some(package) = call.access_origin.package {
                push(package);
            }
        }
        Object::RouteReflection(object) => {
            push(object.class);
            match &object.payload {
                super::RouteReflectionPayload::View(view) => {
                    for value in view.iter() {
                        trace_value(value, push);
                    }
                }
                super::RouteReflectionPayload::DynamicMethod { method, route, authority, .. } => {
                    push(*method);
                    trace_value(*route, push);
                    for handle in [authority.0, authority.1.module, authority.1.package].into_iter().flatten() {
                        push(handle);
                    }
                }
                super::RouteReflectionPayload::DynamicRoute(route) => {
                    trace_value(route.selector, push);
                    if let Some(descriptor) = route.descriptor {
                        trace_value(descriptor, push);
                    }
                    for method in route.methods.iter() {
                        push(*method);
                    }
                    trace_value(route.methods_view, push);
                    if let Some(declaration) = route.declaration_route {
                        trace_value(declaration, push);
                    }
                    if let Some(behavior) = route.behavior {
                        push(behavior);
                    }
                }
            }
        }
        Object::AdtCase(_) | Object::Data(_) => {
            let storage = match obj {
                Object::AdtCase(case) => &case.storage,
                Object::Data(data) => &data.storage,
                _ => unreachable!(),
            };
            if let Some(layout) = layouts.get(storage.layout_id()) {
                for &offset in layout.value_slot_offsets() {
                    let off = offset as usize;
                    let payload = storage.words()[off];
                    let meta = storage.words()[off + 1];
                    let val = Value::from_raw_words(payload, meta);
                    trace_value(val, push);
                }
            }
        }
        Object::AssociatedFamily(family) => {
            if let Some(owner) = family.bound_owner {
                trace_value(owner, push);
            }
        }
        Object::OptionSome(option_some) => {
            trace_value(option_some.payload, push);
        }
        Object::Existential(carrier) => {
            trace_value(carrier.underlying, push);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{CalleeReturnIntegrityBoundary, CheckedReturnBoundary};
    use crate::heap::Heap;
    use crate::value::Value;

    #[test]
    fn trace_frame_roots_return_boundary_viewer_modules_independently() {
        let mut heap = Heap::new();
        let closure = heap.alloc_string("closure".into());
        let checked_viewer = heap.alloc_string("checked viewer".into());
        let callee_viewer = heap.alloc_string("callee viewer".into());

        let mut frame = CallFrame::new(closure, CallContext::Immediate { value: Value::nil() }, 0, 0, None);
        frame.checked_return = Some(CheckedReturnBoundary {
            selector: crate::interner::Symbol(0),
            expected: crate::typing::RuntimeTypeRef::Overlay(crate::typing::RuntimeOverlayTypeId(0)),
            viewer_module: Some(checked_viewer),
        });
        frame.callee_return_integrity = Some(CalleeReturnIntegrityBoundary {
            selector: crate::interner::Symbol(1),
            expected_template: crate::typing::RuntimeTypeRef::Overlay(crate::typing::RuntimeOverlayTypeId(1)),
            viewer_module: Some(callee_viewer),
        });

        let mut traced = Vec::new();
        trace_frame(&frame, &mut |object| traced.push(object));

        assert_eq!(traced, vec![closure, checked_viewer, callee_viewer]);
    }
}
