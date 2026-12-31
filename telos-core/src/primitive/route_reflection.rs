//! Native members of the route-reflection classes.
//!
//! Covers `packages/universe/src/reflect/routes.telos` and `dynamic_route.telos`:
//! the immutable count/index views, `DynamicMethod`, `DynamicRoute`,
//! `MethodTable`, and the native members of the source-owned data
//! `RouteSetDescriptor`, `SurfaceDescriptor` and `TypeDescriptor.surface`.
//!
//! # Authority of record
//!
//! Arm selection is never reimplemented here. `DynamicRoute.resolve` and
//! `resolveDynamic` call the I2 selection core
//! (`telos_semantic::route_kernel::select_least_arm`), the same function the
//! VM's `select_route_arm` calls; this module only supplies the admission
//! oracle for descriptor arguments.
//!
//! Generic arguments are fixed before selection by the shared Dynamic-`G`
//! kernel (`telos_semantic::route_kernel::{validate_generic_arguments,
//! infer_generic_arguments}`) through the runtime adapter in
//! `crate::typing::generic_inference`; argument descriptors reach it through
//! the exact projection in `crate::typing::descriptor_project`. Runtime route
//! checked and reflective admission consume instantiated semantic contracts;
//! ordinary dispatch retains its certified nominal fast path.
//!
//! # Explicitly unavailable surfaces
//!
//! Method and route arm contracts now use the source-owned descriptor reifier;
//! `DynamicRoute.descriptor` synthesizes exact route descriptors when a
//! producer did not cache one. `TypeDescriptor.surface(viewedFrom:)` and
//! `TypeDescriptor.isSubtype(of:viewedFrom:)` project viewer-scoped surfaces and
//! structural/nominal subtype checks. Remaining unavailable operations are kept
//! explicit rather than approximated:
//!
//! * `TypeDescriptor.of(_)` reifies retained metadata/runtime-overlay forms
//!   exactly and rejects runtime-only forms that have no source descriptor.
//! * generic resolution reports undecidable trait bounds, higher-kinded
//!   binders and descriptors without an exact runtime form as explicit errors.
//! * `DynamicMethod.invoke` of a generic arm still needs the selected type and
//!   conformance environments retained on the handle.
//! * `GenericInstantiationDescriptor`, `GenericInferenceDescriptor` and
//!   `RouteMismatchDescriptor` are opaque `intrinsic type`s with no runtime
//!   class, so failure phases carry a bare `Object` payload.

use std::collections::HashSet;
use std::sync::Arc;

use crate::adt::RuntimeVariantId;
use crate::error::{PhResult, RuntimeError};
use crate::heap::{ClassId, DynamicRouteSnapshot, ObjRef, Object, RouteReflectionObject, RouteReflectionPayload, RouteView, TypingObject, TypingPayload};
use crate::method::RuntimeAccessOrigin;
use crate::typing::arm_contract::{argument_contract, argument_templates, descriptor_contract_admits, project_argument_slots, value_contract_admits};
use crate::typing::context::TypingContextData;
use crate::typing::relation::RuntimeTypes;
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorSlot};
use telos_modules::identity::ModuleId;
use telos_semantic::identity::{DeclarationId, VariantId};
use telos_semantic::route_kernel::{Admission, LeastArm, select_least_arm};
use telos_semantic::surface::MemberVisibility;
use telos_semantic::types::id::TypeId;

/// Canonical Universe module of the route descriptor and view declarations.
const ROUTES_MODULE: &[&str] = &["reflect", "routes"];

pub(crate) fn universe_declaration(path: &[&str], name: &str) -> DeclarationId {
    let components = path
        .iter()
        .map(|component| telos_modules::ModuleComponent::from_identifier(component).expect("canonical Universe module component"))
        .collect::<Vec<_>>();
    DeclarationId::new(ModuleId::universe(telos_modules::ModulePath::from_components(components)), name.into())
}

fn routes_declaration(name: &str) -> DeclarationId {
    universe_declaration(ROUTES_MODULE, name)
}

fn dynamic_route_declaration(name: &str) -> DeclarationId {
    universe_declaration(&["reflect", "dynamic_route"], name)
}

fn attribute_declaration(name: &str) -> DeclarationId {
    universe_declaration(&["reflect", "attribute"], name)
}

// ---------------------------------------------------------------------------
// Source-owned data access
// ---------------------------------------------------------------------------

/// Resolves a variant of a source-owned sum, trying the payload-arity method
/// selector first and the getter form second (nullary variants). A variant
/// with labeled payload fields, such as `Class(inheritable: Bool)`, has label
/// slots, so it is found by name and payload arity among the sum's variants.
fn variant_id(vm: &VM, owner: &DeclarationId, name: &str, arity: usize) -> Result<RuntimeVariantId, RuntimeError> {
    let method = Selector::method(name, vec![SelectorSlot::Positional; arity]);
    let getter = Selector::getter(name);
    for selector in [method, getter].into_iter().flatten() {
        let identity = telos_semantic::identity::VariantId::new(owner.clone(), selector);
        if let Some(variant) = vm.adt_registry.variant_by_semantic(&identity) {
            return Ok(variant);
        }
    }
    if arity > 0
        && let Some(sum) = vm.adt_registry.enum_by_declaration(owner).and_then(|id| vm.adt_registry.enum_descriptor(id))
        && let Some(variant) = sum.variants.iter().copied().find(|&variant| {
            vm.adt_registry.variant_descriptor(variant).is_some_and(|descriptor| {
                let selector = &descriptor.semantic_id.selector;
                selector.name() == Some(name) && selector.slots.len() == arity
            })
        })
    {
        return Ok(variant);
    }
    Err(RuntimeError::Internal(format!(
        "canonical Universe variant {}::{name} is not registered",
        owner.name
    )))
}

pub(crate) fn construct_variant(vm: &mut VM, owner: &DeclarationId, name: &str, payload: Vec<Value>) -> Result<Value, RuntimeError> {
    let variant = variant_id(vm, owner, name, payload.len())?;
    vm.construct_variant_value(variant, payload)
}

/// Name of the variant `value` was built with, when it is a sum value.
fn variant_name(vm: &VM, value: Value) -> Option<String> {
    let variant = vm.runtime_variant_of(value)?;
    vm.adt_registry.variant_descriptor(variant)?.semantic_id.selector.name().map(str::to_owned)
}

/// Reads one named component of a source-owned data product.
fn data_component(vm: &VM, value: Value, owner: &DeclarationId, name: &str) -> Option<Value> {
    let declaration = vm.data_registry.declaration(owner)?;
    let data = value.as_obj().and_then(|id| vm.heap.as_data(id))?;
    let descriptor = vm.data_registry.descriptor(data.descriptor)?;
    if descriptor.semantic_owner != declaration.owner {
        return None;
    }
    let ordinal = declaration.components.iter().find(|candidate| candidate.local_name.as_ref() == name)?.id.index;
    vm.get_data_component(value, ordinal).ok()
}

// ---------------------------------------------------------------------------
// Object allocation (producers)
// ---------------------------------------------------------------------------

fn alloc_object(vm: &mut VM, class: ClassId, payload: RouteReflectionPayload) -> Value {
    Value::obj(vm.heap.alloc(Object::RouteReflection(Box::new(RouteReflectionObject { class, payload }))))
}

/// Allocates one of the source-declared count/index views over `elements`.
///
/// `class` selects the view class (for example
/// `vm.universe.classes.dynamic_method_view_class`). Elements must already be
/// filtered for the viewer that will receive the view.
#[allow(dead_code)]
pub(crate) fn alloc_view(vm: &mut VM, class: ClassId, elements: Vec<Value>) -> Value {
    let backing: Arc<[Value]> = elements.into();
    alloc_object(vm, class, RouteReflectionPayload::View(RouteView::new(backing)))
}

/// Allocates a `DynamicMethod` handle for a captured arm `method`.
fn alloc_dynamic_method(
    vm: &mut VM,
    method: ObjRef,
    route: Value,
    selector: crate::interner::Symbol,
    authority: (Option<ClassId>, RuntimeAccessOrigin),
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
) -> Value {
    let class = vm.universe.classes.dynamic_method_class;
    alloc_object(
        vm,
        class,
        RouteReflectionPayload::DynamicMethod {
            method,
            route,
            selector,
            authority,
            receiver_type,
        },
    )
}

/// Reifies one captured snapshot binding as an exact `DynamicMethod` handle.
///
/// `selector` is the exact selector requested from the family; the declaration
/// route remains the captured method's source route. The source behavior supplies
/// the holder bound, so later publication cannot widen or replace this handle.
pub(crate) fn alloc_snapshot_dynamic_method(
    vm: &mut VM,
    method: ObjRef,
    selector: crate::interner::Symbol,
    authority: (Option<ClassId>, RuntimeAccessOrigin),
    source_behavior: ClassId,
) -> PhResult<Value> {
    let route = dispatch_route_for_method(vm, method)?;
    let receiver_type = crate::typing::runtime_conformance::class_behavior_runtime_type(vm, source_behavior);
    let rooted = vm.stack.len();
    vm.stack.push(route);
    let handle = alloc_dynamic_method(vm, method, route, selector, authority, receiver_type);
    vm.stack.push(handle);
    vm.stack.truncate(rooted);
    Ok(handle)
}

/// Observes a captured logical arm set (canonical order, route head excluded).
/// The descriptor pack is built once; later queries allocate no handles.
#[allow(unused)]
pub(crate) fn alloc_dynamic_route(
    vm: &mut VM,
    selector: Value,
    descriptor: Option<Value>,
    methods: Vec<ObjRef>,
    declaration_route: Option<Value>,
    behavior: Option<ClassId>,
) -> PhResult<Value> {
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        vm.stack.push(selector);
        let mut descriptors = Vec::with_capacity(methods.len());
        for method in &methods {
            let descriptor = build_method_descriptor_for_behavior(vm, behavior, *method, None)?;
            vm.stack.push(descriptor);
            descriptors.push(descriptor);
        }
        let methods_view = positional_pack(vm, descriptors)?;
        vm.stack.push(methods_view);
        let snapshot = DynamicRouteSnapshot {
            selector,
            descriptor,
            methods: methods.into(),
            methods_view,
            declaration_route,
            world_version: vm.world_version,
            behavior,
        };
        let class = vm.universe.classes.dynamic_route_class;
        Ok(alloc_object(vm, class, RouteReflectionPayload::DynamicRoute(Box::new(snapshot))))
    })();
    vm.stack.truncate(rooted);
    result
}

pub(crate) fn positional_pack(vm: &mut VM, values: Vec<Value>) -> PhResult<Value> {
    let rooted = vm.stack.len();
    vm.stack.extend(values.iter().copied());
    let result = crate::product::finish_tuple_value(vm, values, Vec::new());
    vm.stack.truncate(rooted);
    result
}

fn pack_positionals(vm: &VM, value: Value, expected: &'static str) -> PhResult<Vec<Value>> {
    let view = vm.product_seq_view(value).ok_or_else(|| RuntimeError::Type {
        expected,
        found: value.type_name(),
    })?;
    if view.labeled_len() != 0 {
        return Err(RuntimeError::Message(format!("{expected} must not contain labeled values")).into());
    }
    Ok(view.positionals())
}

fn selector_value(vm: &mut VM, selector: &Selector) -> PhResult<Value> {
    Ok(vm.selector_data_value(selector)?)
}

/// Constructs the declaration route carried by a method handle. Rest
/// provenance comes from `RestLayout`; selector text is never parsed for `*`.
fn dispatch_route_for_method(vm: &mut VM, method: ObjRef) -> PhResult<Value> {
    if let Some(domain) = vm.heap.method(method).proxy_stub.as_ref().and_then(|spec| spec.rest_domain().cloned()) {
        return dispatch_route_for_domain(vm, &domain);
    }
    let signature = vm.heap.method(method).signature.clone();
    let selector_text = vm.resolve_symbol(signature.selector).to_owned();
    let route_owner = routes_declaration("DispatchRoute");
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        if let Some(rest) = signature.rest {
            let shape_owner = routes_declaration("ParameterShape");
            let lane_owner = routes_declaration("LaneTail");
            let (positional_open, labeled_open) = match rest.mode() {
                crate::method::RestMode::Positional { .. } => (true, false),
                crate::method::RestMode::Labeled { .. } => (false, true),
                crate::method::RestMode::Split { .. } | crate::method::RestMode::Complete { .. } => (true, true),
            };
            let positional_tail = construct_variant(vm, &lane_owner, if positional_open { "Open" } else { "Closed" }, Vec::new())?;
            vm.stack.push(positional_tail);
            let labeled_tail = construct_variant(vm, &lane_owner, if labeled_open { "Open" } else { "Closed" }, Vec::new())?;
            vm.stack.push(labeled_tail);
            let labels = rest.fixed_labels().iter().copied().map(Value::symbol).collect::<Vec<_>>();
            let labels = positional_pack(vm, labels)?;
            vm.stack.push(labels);
            let shape = vm.construct_registered_data_named(
                &shape_owner,
                [
                    ("positionalCount", Value::int(i64::from(rest.fixed_positionals()))),
                    ("positionalTail", positional_tail),
                    ("labels", labels),
                    ("labeledTail", labeled_tail),
                ],
            )?;
            vm.stack.push(shape);
            let (base, _, _) = crate::method::decode_selector(&selector_text);
            if base.is_empty() || base == "[]" || base == "[]=" {
                return Err(RuntimeError::Internal("rest method selector has no named base".into()).into());
            }
            let base = Value::symbol(vm.get_or_intern(&base));
            vm.stack.push(base);
            Ok(construct_variant(vm, &route_owner, "RestMethod", vec![base, shape])?)
        } else {
            let selector = Selector::try_decode_exact(&selector_text)
                .map_err(|_| RuntimeError::Internal(format!("method selector `{selector_text}` is not canonical")))?;
            let selector = selector_value(vm, &selector)?;
            vm.stack.push(selector);
            Ok(construct_variant(vm, &route_owner, "Exact", vec![selector])?)
        }
    })();
    vm.stack.truncate(rooted);
    result
}

/// Returns direct or effective method declarations in deterministic selector
/// and arm order, with visibility filtered at acquisition. Route heads never
/// appear as DynamicMethod entries; their executable arms do.
fn visible_methods(vm: &VM, behavior: ClassId, include_inherited: bool, authority: (Option<ClassId>, RuntimeAccessOrigin)) -> PhResult<Vec<ObjRef>> {
    let capture = vm.capture_dispatch_world();
    let mut exact_seen = HashSet::<String>::new();
    let mut rest_seen = HashSet::<String>::new();
    let mut captured = Vec::<(String, u16, ObjRef)>::new();
    let mut current = Some(behavior);

    while let Some(owner) = current {
        let superclass = vm.heap.class(owner).superclass;
        let mut exact = capture
            .world()
            .local_methods(owner)
            .map(|(selector, binding)| (vm.resolve_symbol(selector).to_owned(), binding))
            .collect::<Vec<_>>();
        exact.sort_by(|left, right| left.0.cmp(&right.0));
        for (selector_text, binding) in exact {
            if crate::modules::semantic_lowering::is_initializer_body_selector(&selector_text) {
                continue;
            }
            if include_inherited && !exact_seen.insert(selector_text.clone()) {
                continue;
            }
            if vm.heap.method(binding.head()).signature.rest.is_some() {
                continue;
            }
            let arms = match binding {
                crate::vm::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms
                    .iter()
                    .copied()
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| RuntimeError::Internal(format!("typed route `{selector_text}` has an uninstalled arm")))?,
                crate::vm::dispatch_world::WorldMethodBinding::Direct(method) => {
                    // Rest methods are also indexed in `local_methods` under their encoded
                    // rest selector; collect them exclusively from `local_rest_methods` below
                    // so every rest declaration appears once (MTH-REST-ONCE).
                    if vm.heap.method(method).signature.rest.is_some() {
                        continue;
                    }
                    vec![method]
                }
            };
            for method in arms {
                if vm.authorize_method_access_as(method, authority.0, authority.1).is_err() {
                    continue;
                }
                let rank = match vm.heap.method(method).route.as_deref() {
                    Some(crate::method::MethodRoute::Arm(route)) => route.rank,
                    _ => 0,
                };
                captured.push((selector_text.clone(), rank, method));
            }
        }

        let mut rest = capture
            .world()
            .local_rest_methods(owner)
            .map(|(base, binding)| (vm.resolve_symbol(base).to_owned(), binding))
            .collect::<Vec<_>>();
        rest.sort_by(|left, right| left.0.cmp(&right.0));
        for (base, binding) in rest {
            // `Any#send(_,***)` is the sealed root gateway (ROOT-SEALED), not a
            // user rest declaration.
            if owner == vm.universe.classes.any_class && base == "send" {
                continue;
            }
            if include_inherited && !rest_seen.insert(base.clone()) {
                continue;
            }
            let arms = match binding {
                crate::vm::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms
                    .iter()
                    .copied()
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| RuntimeError::Internal(format!("typed rest route {base} has an uninstalled arm")))?,
                crate::vm::dispatch_world::WorldMethodBinding::Direct(method) => vec![method],
            };
            for (rank, method) in arms.into_iter().enumerate() {
                if vm.authorize_method_access_as(method, authority.0, authority.1).is_ok() {
                    let encoded = vm.resolve_symbol(vm.heap.method(method).signature.selector).to_owned();
                    captured.push((encoded, rank as u16, method));
                }
            }
        }

        if !include_inherited {
            break;
        }
        current = superclass;
    }

    captured.sort_by(|left, right| (left.0.as_str(), left.1).cmp(&(right.0.as_str(), right.1)));
    Ok(captured.into_iter().map(|(_, _, method)| method).collect())
}

/// Observes logical arms visible to the lexical viewer in one captured world.
pub(crate) fn alloc_method_table(
    vm: &mut VM,
    behavior: ClassId,
    include_inherited: bool,
    authority: (Option<ClassId>, RuntimeAccessOrigin),
) -> PhResult<Value> {
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let methods = visible_methods(vm, behavior, include_inherited, authority)?;
        let mut descriptors = Vec::with_capacity(methods.len());
        for &method in &methods {
            let descriptor = build_method_descriptor_for_behavior(vm, Some(behavior), method, None)?;
            vm.stack.push(descriptor);
            descriptors.push(descriptor);
        }
        let entries = positional_pack(vm, descriptors)?;
        vm.stack.push(entries);
        let table = vm.construct_registered_data_named(&dynamic_route_declaration("MethodTable"), [("entries", entries)])?;
        let object = table.as_obj().ok_or_else(|| RuntimeError::Internal("MethodTable is not heap data".into()))?;
        vm.heap.retain_method_table_arms(object, behavior, methods.into_boxed_slice());
        Ok(table)
    })();
    vm.stack.truncate(rooted);
    result
}

// ---------------------------------------------------------------------------
// Receiver decoding
// ---------------------------------------------------------------------------

fn route_object<'a>(vm: &'a VM, receiver: &Value, expected: &'static str, class: ClassId) -> PhResult<&'a RouteReflectionObject> {
    if let Some(id) = receiver.as_obj() {
        if let Some(Object::RouteReflection(object)) = vm.heap.try_get(id) {
            if object.class == class {
                return Ok(object);
            }
        }
    }
    Err(RuntimeError::Type {
        expected,
        found: receiver.type_name(),
    }
    .into())
}

fn view_of(vm: &VM, receiver: &Value, expected: &'static str, class: ClassId) -> PhResult<RouteView> {
    match &route_object(vm, receiver, expected, class)?.payload {
        RouteReflectionPayload::View(view) => Ok(view.clone()),
        _ => Err(RuntimeError::Internal(format!("{expected} object does not carry a view payload")).into()),
    }
}

fn route_snapshot(vm: &VM, receiver: &Value) -> PhResult<DynamicRouteSnapshot> {
    let class = vm.universe.classes.dynamic_route_class;
    match &route_object(vm, receiver, "DynamicRoute", class)?.payload {
        RouteReflectionPayload::DynamicRoute(snapshot) => Ok((**snapshot).clone()),
        _ => Err(RuntimeError::Internal("DynamicRoute object does not carry a route payload".into()).into()),
    }
}

fn method_table_entries(vm: &VM, receiver: &Value) -> PhResult<Vec<Value>> {
    let owner = dynamic_route_declaration("MethodTable");
    let entries = data_component(vm, *receiver, &owner, "entries").ok_or_else(|| RuntimeError::Type {
        expected: "MethodTable",
        found: receiver.type_name(),
    })?;
    pack_positionals(vm, entries, "PositionalPack<MethodDescriptor>")
}

/// Return a structured, recoverable acquisition outcome.
fn acquisition_result(vm: &mut VM, acquired: Result<Value, &'static str>) -> PhResult<Value> {
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let (name, payload) = match acquired {
            Ok(handle) => ("Ok", handle),
            Err(error) => {
                let owner = universe_declaration(&["diagnostic", "method_acquisition_error"], "MethodAcquisitionError");
                ("Error", construct_variant(vm, &owner, error, vec![])?)
            }
        };
        vm.stack.push(payload);
        Ok(construct_variant(vm, &universe_declaration(&["result"], "Result"), name, vec![payload])?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Acquire only a current, authorized logical arm of the represented behavior.
/// A descriptor is not a grant; membership and access are rechecked here.
pub(crate) fn acquire_observed_method(vm: &mut VM, behavior: ClassId, descriptor: Value, requested: Option<Value>) -> PhResult<Value> {
    let authority = vm.current_native_caller_authority();
    let visible = visible_methods(vm, behavior, true, authority)?;
    let method = visible.into_iter().find(|method| {
        vm.reflection_cache.cached_method_descriptor_for_behavior(Some(behavior), *method) == Some(descriptor)
            || vm.reflection_cache.cached_method_descriptor(*method) == Some(descriptor)
    });
    let Some(method) = method else {
        return acquisition_result(vm, Err("Unavailable"));
    };
    let owner = routes_declaration("MethodDescriptor");
    let route = data_component(vm, descriptor, &owner, "route").ok_or_else(|| RuntimeError::Internal("observed method has no declaration route".into()))?;
    let exact = exact_route_selector(vm, route);
    let selector = match requested {
        Some(value) => vm.decode_selector_value(value).ok_or_else(|| RuntimeError::Type {
            expected: "Selector",
            found: value.type_name(),
        })?,
        None => match exact.clone() {
            Some(selector) => selector,
            None => return acquisition_result(vm, Err("ExactSelectorRequired")),
        },
    };
    let agrees = exact
        .map(|value| value == selector)
        .or_else(|| rest_route_accepts(vm, route, &selector))
        .unwrap_or(false);
    if !agrees {
        return acquisition_result(vm, Err("NoApplicableArm"));
    }
    let receiver_type = crate::typing::runtime_conformance::class_behavior_runtime_type(vm, behavior);
    let specialization_receiver = proxy_stub_receiver_type(vm, method).or(receiver_type);
    if crate::typing::runtime_conformance::specialize_callable_environment(vm, method, specialization_receiver, &[], false, "Behavior.acquire").is_err() {
        return acquisition_result(vm, Err("IncompatibleHolder"));
    }
    // Until native forwarding has distinct entry and ambient authority here,
    // do not delegate a non-public native/attribute-provided implementation.
    // Ordinary source closures execute with their own lexical body authority.
    let object = vm.heap.method(method);
    let is_public = object.visibility == crate::method::MemberVisibility::Public;
    if !is_public && (!matches!(object.kind, crate::method::MethodKind::Closure(_)) || object.attribute_chain.is_some()) {
        return acquisition_result(vm, Err("Unavailable"));
    }
    let selector = vm.get_or_intern(&selector.encode());
    let handle = alloc_dynamic_method(vm, method, route, selector, authority, receiver_type);
    acquisition_result(vm, Ok(handle))
}

/// Reads the captured method and declaration route from a `DynamicMethod`
/// receiver, preserving the public receiver type error for direct native calls.
fn dynamic_method_parts_checked(vm: &VM, receiver: &Value) -> PhResult<(ObjRef, Value)> {
    let class = vm.universe.classes.dynamic_method_class;
    match &route_object(vm, receiver, "DynamicMethod", class)?.payload {
        RouteReflectionPayload::DynamicMethod { method, route, .. } => Ok((*method, *route)),
        _ => Err(RuntimeError::Internal("DynamicMethod object does not carry a method payload".into()).into()),
    }
}

fn dynamic_method_receiver_type_checked(vm: &VM, receiver: &Value) -> PhResult<Option<crate::typing::RuntimeTypeRef>> {
    let class = vm.universe.classes.dynamic_method_class;
    match &route_object(vm, receiver, "DynamicMethod", class)?.payload {
        RouteReflectionPayload::DynamicMethod { receiver_type, .. } => Ok(*receiver_type),
        _ => Err(RuntimeError::Internal("DynamicMethod object does not carry a method payload".into()).into()),
    }
}

/// Exact semantic callable metadata attached to a live method object.
fn method_callable_signature_ref(vm: &VM, method: ObjRef) -> PhResult<crate::typing::handle::RuntimeCallableSignatureRef> {
    let method = vm.resolve_inherited_alias_leaf(method, "reflected inherited alias has no exact delegate")?;
    let callable = vm
        .typing_registry
        .method_semantics
        .get(method)
        .ok_or_else(|| RuntimeError::Message("method reflection requires retained semantic callable metadata".into()))?;
    Ok(crate::typing::handle::RuntimeCallableSignatureRef {
        pool: callable.pool,
        record: callable.record,
        specialization_receiver: None,
    })
}

/// Source receiver specialization carried by a nominal generated `ProxyStub`.
fn proxy_stub_receiver_type(vm: &mut VM, method: ObjRef) -> Option<crate::typing::RuntimeTypeRef> {
    vm.heap
        .method(method)
        .proxy_stub
        .as_ref()
        .filter(|spec| spec.exposed_arms.is_none())
        .map(|spec| vm.surface_receiver_type(spec.source_surface))
}

/// Materializes the source-owned callable signature for one exact method.
fn reify_method_signature(vm: &mut VM, method: ObjRef) -> PhResult<Value> {
    reify_method_signature_for_receiver(vm, method, None)
}

fn reify_method_signature_for_receiver(vm: &mut VM, method: ObjRef, specialization_receiver: Option<crate::typing::RuntimeTypeRef>) -> PhResult<Value> {
    if let Some(arms) = vm.heap.method(method).proxy_stub.as_ref().and_then(|spec| spec.exposed_arms.clone()) {
        let [arm] = arms.as_ref() else {
            return Err(RuntimeError::Message("an overloaded structural proxy route has no single callable signature; inspect its surface arms".into()).into());
        };
        return crate::typing::descriptor_materialize::reify_runtime_type_callable_signature(vm, arm.signature)
            .map_err(|error| RuntimeError::Message(format!("generated source method signature cannot be reified: {error:?}")).into());
    }
    let mut handle = method_callable_signature_ref(vm, method)?;
    handle.specialization_receiver = proxy_stub_receiver_type(vm, method).or(specialization_receiver);
    let result_override = vm.typing_registry.method_semantics.result_override(method);
    let is_proxy_stub = matches!(vm.heap.method(method).kind, crate::method::MethodKind::ProxyStub);
    crate::typing::descriptor_materialize::reify_callable_signature_with_result_override(vm, handle, result_override, is_proxy_stub).map_err(|error| {
        let selector = vm.resolve_symbol(vm.heap.method(method).signature.selector);
        RuntimeError::Message(format!("method signature for `{selector}` cannot be reified exactly: {error:?}")).into()
    })
}

/// Stable callable owner attached to one runtime method.
fn method_callable_owner(vm: &VM, method: ObjRef) -> PhResult<telos_type_meta::identity::StableCallableOwnerRef> {
    let handle = method_callable_signature_ref(vm, method)?;
    let loaded = vm
        .typing_registry
        .get_pool(handle.pool)
        .ok_or_else(|| RuntimeError::Message("method metadata pool is not loaded".into()))?;
    let record = loaded
        .bundle
        .callables
        .get(handle.record.0 as usize)
        .ok_or_else(|| RuntimeError::Message("method callable metadata record is missing".into()))?;
    Ok(record.callable.owner.clone())
}

/// Stable nominal declaration that owns one runtime method.
fn method_declaration_identity(vm: &VM, method: ObjRef) -> PhResult<telos_type_meta::identity::StableDeclarationRef> {
    use telos_type_meta::identity::StableCallableOwnerRef;
    let declaration = match method_callable_owner(vm, method)? {
        StableCallableOwnerRef::Declaration(owner) if !owner.is_synthetic_module_owner() => Some(owner),
        StableCallableOwnerRef::Variant(variant) if !variant.owner.is_synthetic_module_owner() => Some(variant.owner),
        StableCallableOwnerRef::Declaration(_) | StableCallableOwnerRef::Variant(_) | StableCallableOwnerRef::Conformance(_) => None,
    }
    .or_else(|| {
        vm.heap
            .method(method)
            .holder
            .and_then(|holder| vm.typing_registry.declaration_for_nominal(holder).cloned())
    })
    .ok_or_else(|| RuntimeError::Message("method declaring behavior has no reifiable nominal identity".into()))?;
    Ok(declaration)
}

/// Materializes the declaring nominal behavior for one method.
///
/// Callable ownership is the primary authority because a class-side method is
/// installed on a metaclass while still being declared by the instance
/// declaration. Runtime holder identity is only a fallback for generated
/// implementations that do not retain a declaration-shaped callable owner.
pub(crate) fn reify_method_holder(vm: &mut VM, method: ObjRef) -> PhResult<Value> {
    if vm.heap.method(method).proxy_stub.as_ref().is_some_and(|spec| spec.exposed_arms.is_some()) {
        let class = vm
            .heap
            .method(method)
            .holder
            .ok_or_else(|| RuntimeError::Internal("generated proxy method has no holder".into()))?;
        let ty = vm
            .runtime_typing_context
            .overlay
            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class });
        return crate::typing::descriptor_materialize::reify_runtime_type(vm, ty)
            .map_err(|error| RuntimeError::Message(format!("generated proxy holder cannot be reified: {error:?}")).into());
    }
    use telos_type_meta::identity::StableCallableOwnerRef;

    if let StableCallableOwnerRef::Declaration(owner) = method_callable_owner(vm, method)?
        && owner.is_synthetic_module_owner()
    {
        let module_id = vm
            .typing_registry
            .runtime_module_identity(&owner.module)
            .cloned()
            .ok_or_else(|| RuntimeError::Message("module method holder has no live module identity".into()))?;
        let module = vm
            .module_registry
            .get(&module_id)
            .ok_or_else(|| RuntimeError::Message("module method holder has no live module object".into()))?
            .object;
        let holder = vm
            .heap
            .method(method)
            .holder
            .ok_or_else(|| RuntimeError::Message("module method has no synthetic behavior holder".into()))?;
        return crate::typing::descriptor_materialize::reify_synthetic_module_behavior(vm, &owner, module, holder)
            .map_err(|error| RuntimeError::Message(format!("module method holder cannot be reified exactly: {error:?}")).into());
    }

    let declaration = method_declaration_identity(vm, method)?;
    crate::typing::descriptor_materialize::reify_declaration_type(vm, &declaration)
        .map_err(|error| RuntimeError::Message(format!("method holder cannot be reified exactly: {error:?}")).into())
}

/// Builds the declaration origin carried by a reflected route arm.
fn reify_method_origin(vm: &mut VM, method: ObjRef) -> PhResult<Option<Value>> {
    if vm.heap.method(method).proxy_stub.as_ref().is_some_and(|spec| spec.exposed_arms.is_some()) {
        return Ok(None);
    }
    use telos_type_meta::identity::StableCallableOwnerRef;

    let owner = method_callable_owner(vm, method)?;
    match owner {
        StableCallableOwnerRef::Declaration(declaration) if declaration.is_synthetic_module_owner() => {
            let module = vm
                .typing_registry
                .runtime_module_identity(&declaration.module)
                .cloned()
                .ok_or_else(|| RuntimeError::Message("module-function route origin has no live module identity".into()))?;
            let identity = crate::modules::reflection_cache::ReflectionCache::get_or_create_module_identity(vm, &module);
            let value = construct_variant(vm, &routes_declaration("BehaviorOrigin"), "Module", vec![Value::obj(identity)])?;
            Ok(Some(value))
        }
        StableCallableOwnerRef::Declaration(declaration) => {
            let constructor = crate::typing::descriptor_materialize::reify_type_constructor(vm, &declaration)
                .map_err(|error| RuntimeError::Message(format!("route origin cannot be reified exactly: {error:?}")))?;
            let rooted = vm.stack.len();
            vm.stack.push(constructor);
            let result = construct_variant(vm, &routes_declaration("BehaviorOrigin"), "Type", vec![constructor]);
            vm.stack.truncate(rooted);
            Ok(Some(result?))
        }
        StableCallableOwnerRef::Variant(variant) => {
            let constructor = crate::typing::descriptor_materialize::reify_type_constructor(vm, &variant.owner)
                .map_err(|error| RuntimeError::Message(format!("variant route origin cannot be reified exactly: {error:?}")))?;
            let rooted = vm.stack.len();
            vm.stack.push(constructor);
            let result = construct_variant(vm, &routes_declaration("BehaviorOrigin"), "Type", vec![constructor]);
            vm.stack.truncate(rooted);
            Ok(Some(result?))
        }
        // Protocol/conformance-local forms intentionally have no declaration
        // origin in RouteDescriptor. Their executable identity remains on the
        // DynamicMethod handle.
        StableCallableOwnerRef::Conformance(_) => Ok(None),
    }
}

/// Reifies the canonical route-set contract of captured arm methods.
fn reify_route_set_descriptor(vm: &mut VM, methods: &[ObjRef]) -> PhResult<Value> {
    if methods.is_empty() {
        return Err(RuntimeError::Internal("a DynamicRoute must contain at least one executable arm".into()).into());
    }

    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let mut arms = Vec::with_capacity(methods.len());
        for method in methods {
            let signature = reify_method_signature(vm, *method)?;
            vm.stack.push(signature);
            let origin = match reify_method_origin(vm, *method)? {
                Some(origin) => {
                    vm.stack.push(origin);
                    origin.wrap_some()?
                }
                None => vm.none_value(),
            };
            vm.stack.push(origin);
            let arm = vm.construct_registered_data_named(&routes_declaration("RouteDescriptor"), [("signature", signature), ("origin", origin)])?;
            vm.stack.push(arm);
            arms.push(arm);
        }
        let arms = positional_pack(vm, arms)?;
        vm.stack.push(arms);
        Ok(vm.construct_registered_data_named(&routes_declaration("RouteSetDescriptor"), [("arms", arms)])?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Reads declaration-owned constness from retained callable metadata.
fn reflected_method_is_const(vm: &VM, method: ObjRef) -> PhResult<bool> {
    if matches!(vm.heap.method(method).kind, crate::method::MethodKind::ProxyStub) {
        return Ok(false);
    }
    let handle = method_callable_signature_ref(vm, method)?;
    let loaded = vm
        .typing_registry
        .get_pool(handle.pool)
        .ok_or_else(|| RuntimeError::Message("method metadata pool is not loaded".into()))?;
    let record = loaded
        .bundle
        .callables
        .get(handle.record.0 as usize)
        .ok_or_else(|| RuntimeError::Message("method callable metadata record is missing".into()))?;
    match record.static_call_contract {
        Some(telos_type_meta::declaration::StaticCallContractRef::RuntimeOrdinary) => Ok(false),
        Some(telos_type_meta::declaration::StaticCallContractRef::DeclaredConst) => Ok(true),
        None => Err(RuntimeError::Message("method constness is unavailable in pre-schema-18 metadata".into()).into()),
    }
}

/// Reads compiler-owned intrinsic declaration state from retained metadata.
pub(crate) fn reflected_method_is_intrinsic(vm: &VM, method: ObjRef) -> PhResult<bool> {
    if matches!(vm.heap.method(method).kind, crate::method::MethodKind::ProxyStub) {
        return Ok(false);
    }
    let handle = method_callable_signature_ref(vm, method)?;
    let loaded = vm
        .typing_registry
        .get_pool(handle.pool)
        .ok_or_else(|| RuntimeError::Message("method metadata pool is not loaded".into()))?;
    let record = loaded
        .bundle
        .callables
        .get(handle.record.0 as usize)
        .ok_or_else(|| RuntimeError::Message("method callable metadata record is missing".into()))?;
    record
        .is_intrinsic
        .ok_or_else(|| RuntimeError::Message("method intrinsic provenance is unavailable in pre-schema-18 metadata".into()).into())
}

pub(crate) use crate::typing::membership::{ReflectedMembership, reflected_value_membership};

/// Filters the exact retained attributes of one method by the active native
/// generic parameter `T`.
fn reflected_method_attributes_typed(vm: &mut VM, method: ObjRef) -> PhResult<Value> {
    let target = vm
        .current_native_generic_type(0)
        .ok_or_else(|| RuntimeError::Message("typed attribute reflection has no reified generic argument for T".into()))?;
    let attributes = vm.heap.method(method).attributes.clone();
    let mut selected = Vec::new();
    for attribute in attributes {
        match reflected_value_membership(vm, attribute, target) {
            ReflectedMembership::Member => selected.push(attribute),
            ReflectedMembership::NotMember => {}
            ReflectedMembership::Unavailable => {
                return Err(
                    RuntimeError::Message("typed attribute reflection requires runtime membership evidence for the requested generic type".into()).into(),
                );
            }
        }
    }
    positional_pack(vm, selected)
}

/// Reads declaration-owned finality from retained callable metadata.
pub(crate) fn reflected_method_is_final(vm: &VM, method: ObjRef) -> PhResult<bool> {
    if let Some(arms) = vm.heap.method(method).proxy_stub.as_ref().and_then(|spec| spec.exposed_arms.as_ref()) {
        return Ok(!arms.is_empty() && arms.iter().all(|arm| arm.is_final));
    }
    let handle = method_callable_signature_ref(vm, method)?;
    let loaded = vm
        .typing_registry
        .get_pool(handle.pool)
        .ok_or_else(|| RuntimeError::Message("method metadata pool is not loaded".into()))?;
    let record = loaded
        .bundle
        .callables
        .get(handle.record.0 as usize)
        .ok_or_else(|| RuntimeError::Message("method callable metadata record is missing".into()))?;
    record
        .is_final
        .ok_or_else(|| RuntimeError::Message("method finality is unavailable in pre-schema-18 metadata".into()).into())
}

fn implementation_kind_value(vm: &mut VM, method: ObjRef) -> PhResult<Value> {
    use telos_native_meta::ImplementationProvenance as Provenance;
    let method = inherited_alias_leaf(vm, method).ok_or_else(|| RuntimeError::Internal("inherited publication has no source method".into()))?;
    match vm.heap.method(method).kind {
        crate::method::MethodKind::ModuleProjection(projection) => {
            let projection_kind = match projection {
                crate::method::ModuleProjection::BindingGet(_) => "BindingGetter",
                crate::method::ModuleProjection::BindingSet(_) => "BindingSetter",
                crate::method::ModuleProjection::StaticConstantGet(_) => "StaticConstantGetter",
                crate::method::ModuleProjection::ModuleGet(_) => "ChildModuleGetter",
                crate::method::ModuleProjection::ForwardMethod { .. } => "RouteAlias",
            };
            let rooted = vm.stack.len();
            let result = (|| -> PhResult<Value> {
                let projection_kind = construct_variant(vm, &routes_declaration("ModuleProjectionKind"), projection_kind, Vec::new())?;
                vm.stack.push(projection_kind);
                Ok(construct_variant(
                    vm,
                    &routes_declaration("ImplementationKind"),
                    "ModuleProjection",
                    vec![projection_kind],
                )?)
            })();
            vm.stack.truncate(rooted);
            return result;
        }
        crate::method::MethodKind::RouteHead => {
            return Err(RuntimeError::Internal("route heads have no DynamicMethod implementation kind".into()).into());
        }
        crate::method::MethodKind::ProxyStub => {
            return Ok(construct_variant(vm, &routes_declaration("ImplementationKind"), "ProxyStub", Vec::new())?);
        }
        crate::method::MethodKind::InheritedAlias => unreachable!("inherited_alias_leaf returned an alias"),
        crate::method::MethodKind::Primitive(_) | crate::method::MethodKind::Closure(_) | crate::method::MethodKind::AttributeProvided => {}
    }
    let implementation = vm.typing_registry.method_implementations.get(method);
    let metadata_intrinsic = reflected_method_is_intrinsic(vm, method).unwrap_or(false);
    let variant = match implementation {
        Some(implementation) if implementation.intrinsic.is_some() || metadata_intrinsic => "Intrinsic",
        Some(implementation) => match implementation.kind {
            Provenance::Source | Provenance::Generated | Provenance::Abstract => "Source",
            Provenance::NativePrimitive | Provenance::External => "Native",
        },
        None if metadata_intrinsic => "Intrinsic",
        None => match vm.heap.method(method).kind {
            crate::method::MethodKind::Primitive(_) => "Primitive",
            _ => "Source",
        },
    };
    Ok(construct_variant(vm, &routes_declaration("ImplementationKind"), variant, Vec::new())?)
}

fn exact_route_selector(vm: &VM, route: Value) -> Option<Selector> {
    if variant_name(vm, route).as_deref() != Some("Exact") {
        return None;
    }
    vm.case_payload_at(route, 0).ok().and_then(|value| vm.decode_selector_value(value))
}

fn view_count(vm: &VM, receiver: &Value, expected: &'static str, class: ClassId) -> PhResult<Value> {
    Ok(Value::int(view_of(vm, receiver, expected, class)?.count() as i64))
}

fn view_at(vm: &VM, receiver: &Value, args: &[Value], expected: &'static str, class: ClassId) -> PhResult<Value> {
    let view = view_of(vm, receiver, expected, class)?;
    let argument = args.first().ok_or(RuntimeError::Arity {
        signature: "at(_)",
        expected: 1,
        found: 0,
    })?;
    let index = argument.as_int().ok_or_else(|| RuntimeError::Type {
        expected: "Int",
        found: argument.type_name(),
    })?;
    usize::try_from(index)
        .ok()
        .and_then(|index| view.get(index))
        .ok_or_else(|| RuntimeError::Message(format!("{expected} index {index} is out of range for count {}", view.count())).into())
}

fn selector_argument(vm: &VM, args: &[Value], signature: &'static str) -> PhResult<Selector> {
    let argument = args.first().ok_or(RuntimeError::Arity {
        signature,
        expected: 1,
        found: 0,
    })?;
    vm.decode_selector_value(*argument).ok_or_else(|| {
        RuntimeError::Type {
            expected: "Selector",
            found: argument.type_name(),
        }
        .into()
    })
}

// ---------------------------------------------------------------------------
// Views
// ---------------------------------------------------------------------------

/// Number of executable arm methods in the captured route.
#[telos_native_macros::primitive(DynamicMethodView, "count")]
pub fn dynamic_method_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "DynamicMethodView", vm.universe.classes.dynamic_method_view_class)
}

/// Returns one executable method by route-arm index.
#[telos_native_macros::primitive(DynamicMethodView, "at(_)")]
pub fn dynamic_method_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "DynamicMethodView", vm.universe.classes.dynamic_method_view_class)
}

/// Number of fixed type arguments.
#[telos_native_macros::primitive(TypeArgumentView, "count")]
pub fn type_argument_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "TypeArgumentView", vm.universe.classes.type_argument_view_class)
}

/// Returns one fixed type argument by declaration order.
#[telos_native_macros::primitive(TypeArgumentView, "at(_)")]
pub fn type_argument_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "TypeArgumentView", vm.universe.classes.type_argument_view_class)
}

/// Number of type descriptors in the view.
#[telos_native_macros::primitive(TypeDescriptorView, "count")]
pub fn type_descriptor_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "TypeDescriptorView", vm.universe.classes.type_descriptor_view_class)
}

/// Returns one type descriptor by argument order.
#[telos_native_macros::primitive(TypeDescriptorView, "at(_)")]
pub fn type_descriptor_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "TypeDescriptorView", vm.universe.classes.type_descriptor_view_class)
}

// ---------------------------------------------------------------------------
// RouteSetDescriptor
// ---------------------------------------------------------------------------

fn route_set_arms(vm: &VM, receiver: &Value) -> PhResult<Vec<Value>> {
    let owner = routes_declaration("RouteSetDescriptor");
    let arms = data_component(vm, *receiver, &owner, "arms").ok_or_else(|| RuntimeError::Type {
        expected: "RouteSetDescriptor",
        found: receiver.type_name(),
    })?;
    pack_positionals(vm, arms, "PositionalPack<RouteDescriptor>")
}

/// Number of admitted route arms.
#[telos_native_macros::primitive(RouteSetDescriptor, "count")]
pub fn route_set_descriptor_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::int(route_set_arms(vm, receiver)?.len() as i64))
}

/// Callable type for a one-arm route or route-set type for multiple arms.
///
/// One arm is `TypeDescriptor.Callable(signature)`; two or more arms are
/// `TypeDescriptor.Routes(signatures)`, in canonical arm order.
#[telos_native_macros::primitive(RouteSetDescriptor, "callableType")]
pub fn route_set_descriptor_callable_type(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let arms = route_set_arms(vm, receiver)?;
    let route_owner = routes_declaration("RouteDescriptor");
    let mut signatures = Vec::with_capacity(arms.len());
    for arm in arms {
        let signature = data_component(vm, arm, &route_owner, "signature").ok_or_else(|| RuntimeError::Type {
            expected: "RouteDescriptor",
            found: arm.type_name(),
        })?;
        signatures.push(signature);
    }
    let descriptor = universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor");
    let rooted = vm.stack.len();
    vm.stack.extend(signatures.iter().copied());
    let result = match signatures.as_slice() {
        [] => Err(RuntimeError::Internal("a route set descriptor must have at least one arm".into())),
        [only] => construct_variant(vm, &descriptor, "Callable", vec![*only]),
        _ => crate::product::finish_tuple_value(vm, signatures.clone(), Vec::new())
            .map_err(|error| RuntimeError::Message(format!("route set callable type pack failed: {error:?}")))
            .and_then(|pack| {
                vm.stack.push(pack);
                construct_variant(vm, &descriptor, "Routes", vec![pack])
            }),
    };
    vm.stack.truncate(rooted);
    Ok(result?)
}

// ---------------------------------------------------------------------------
// SurfaceDescriptor
// ---------------------------------------------------------------------------

fn surface_entries(vm: &VM, receiver: &Value) -> PhResult<(Vec<Value>, Vec<Value>)> {
    let owner = routes_declaration("SurfaceDescriptor");
    let component = |name: &str| {
        data_component(vm, *receiver, &owner, name).ok_or_else(|| RuntimeError::Type {
            expected: "SurfaceDescriptor",
            found: receiver.type_name(),
        })
    };
    let entries = pack_positionals(vm, component("entries")?, "PositionalPack<SurfaceEntry>")?;
    let rest = pack_positionals(vm, component("restEntries")?, "PositionalPack<RestSurfaceEntry>")?;
    Ok((entries, rest))
}

fn find_exact_entry(vm: &VM, entries: &[Value], selector: &Selector) -> Option<Value> {
    let owner = routes_declaration("SurfaceEntry");
    entries.iter().copied().find(|entry| {
        data_component(vm, *entry, &owner, "selector")
            .and_then(|candidate| vm.decode_selector_value(candidate))
            .is_some_and(|candidate| candidate == *selector)
    })
}

/// Whether a `DispatchRoute.RestMethod(base, shape)` accepts `selector`.
///
/// Mirrors `RestLayout::accepts`: a closed positional tail needs the exact
/// fixed count, an open one at least that many; labels are the fixed labels,
/// optionally followed by extra labels when the labeled tail is open.
fn rest_route_accepts(vm: &VM, route: Value, selector: &Selector) -> Option<bool> {
    if variant_name(vm, route)? != "RestMethod" {
        return Some(false);
    }
    Some(crate::typing::descriptor_project::rest_route_domain(vm, route).ok()?.contains(selector))
}

/// Looks up an exact selector entry without considering rest declarations.
#[telos_native_macros::primitive(SurfaceDescriptor, "lookup(_)")]
pub fn surface_descriptor_lookup(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = selector_argument(vm, args, "lookup(_)")?;
    let (entries, _) = surface_entries(vm, receiver)?;
    match find_exact_entry(vm, &entries, &selector) {
        Some(entry) => Ok(entry.wrap_some()?),
        None => Ok(vm.none_value()),
    }
}

/// Resolves an exact selector first, then a compatible rest declaration.
///
/// An exact hit resolves with `DispatchRoute.Exact(selector)`. A rest hit is
/// specialized to the requested selector: all compatible arms of one
/// declaration domain, with the original `RestMethod` route retained
/// as `declarationRoute`. No pseudo-selector is manufactured.
#[telos_native_macros::primitive(SurfaceDescriptor, "resolve(_)")]
pub fn surface_descriptor_resolve(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = selector_argument(vm, args, "resolve(_)")?;
    let (entries, rest_entries) = surface_entries(vm, receiver)?;
    let resolution = routes_declaration("SurfaceResolution");
    let rooted = vm.stack.len();
    let outcome = (|| -> Result<Value, RuntimeError> {
        let requested = args[0];
        if let Some(entry) = find_exact_entry(vm, &entries, &selector) {
            vm.stack.push(entry);
            let route = construct_variant(vm, &routes_declaration("DispatchRoute"), "Exact", vec![requested])?;
            vm.stack.push(route);
            let resolved = vm.construct_registered_data_named(&resolution, [("entry", entry), ("declarationRoute", route)])?;
            return resolved.wrap_some();
        }
        let rest_owner = routes_declaration("RestSurfaceEntry");
        let route_owner = routes_declaration("RouteDescriptor");
        let mut matched_domain = None;
        let mut resolved_route = None;
        let mut resolved_presence = None;
        let mut routes = Vec::new();
        let mut all_final = true;
        let mut all_routable = true;
        for rest in rest_entries.iter().copied() {
            let field =
                |name: &str| data_component(vm, rest, &rest_owner, name).ok_or_else(|| RuntimeError::Internal(format!("RestSurfaceEntry lost its {name}")));
            let route = field("route")?;
            let domain = crate::typing::descriptor_project::rest_route_domain(vm, route).map_err(|err| RuntimeError::NotAllowed(err.to_string()))?;
            if !domain.contains(&selector) {
                continue;
            }
            if matched_domain.as_ref().is_some_and(|previous| previous != &domain) {
                return Ok(vm.none_value());
            }
            matched_domain = Some(domain.clone());
            let presence = field("presence")?;
            if resolved_presence.is_some_and(|previous| !structural_value_eq(vm, previous, presence)) {
                return Ok(vm.none_value());
            }
            resolved_presence = Some(presence);
            resolved_route = Some(route);
            let declaration = field("declaration")?;
            let is_final = field("isFinal")?.as_bool().ok_or_else(|| RuntimeError::Internal("invalid finality".into()))?;
            let routable = field("routable")?
                .as_bool()
                .ok_or_else(|| RuntimeError::Internal("invalid routability".into()))?;
            let signature =
                data_component(vm, declaration, &route_owner, "signature").ok_or_else(|| RuntimeError::Internal("missing rest signature".into()))?;
            let origin = data_component(vm, declaration, &route_owner, "origin").ok_or_else(|| RuntimeError::Internal("missing rest origin".into()))?;
            let signature = crate::typing::descriptor_project::callable(vm, signature, 0).map_err(|err| RuntimeError::NotAllowed(err.to_string()))?;
            let domain = telos_common::selector::SurfaceRestDomain::declared(domain).map_err(|err| RuntimeError::NotAllowed(err.to_string()))?;
            let arm = crate::typing::overlay::RuntimeSurfaceRouteArm { signature, is_final, routable };
            let specialized = match crate::typing::rest_specialization::specialize_runtime_rest_arm(
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
                &domain,
                arm,
                &selector,
            ) {
                Ok(arm) => arm,
                Err(crate::typing::rest_specialization::RuntimeRestSpecializationError::IncompatibleCapture) => continue,
                Err(err) => return Err(RuntimeError::NotAllowed(format!("rest signature cannot be specialized: {err:?}"))),
            };
            let sig = crate::typing::descriptor_materialize::reify_runtime_type_callable_signature(vm, specialized.signature)
                .map_err(|err| RuntimeError::NotAllowed(format!("specialized rest signature cannot be reified: {err:?}")))?;
            vm.stack.push(sig);
            let declaration = vm.construct_registered_data_named(&route_owner, [("signature", sig), ("origin", origin)])?;
            vm.stack.push(declaration);
            routes.push(declaration);
            all_final &= is_final;
            all_routable &= routable;
        }
        if let (Some(route), Some(presence)) = (resolved_route, resolved_presence) {
            if !routes.is_empty() {
                vm.stack.extend([route, presence]);
                let routes = positional_pack(vm, routes).map_err(|error| RuntimeError::Message(format!("surface route pack failed: {error:?}")))?;
                vm.stack.push(routes);
                let specialized = vm.construct_registered_data_named(
                    &routes_declaration("SurfaceEntry"),
                    [
                        ("selector", requested),
                        ("presence", presence),
                        ("routes", routes),
                        ("routable", Value::bool(all_routable)),
                        ("isFinal", Value::bool(all_final)),
                    ],
                )?;
                vm.stack.push(specialized);
                let resolved = vm.construct_registered_data_named(&resolution, [("entry", specialized), ("declarationRoute", route)])?;
                return resolved.wrap_some();
            }
        }
        Ok(vm.none_value())
    })();
    vm.stack.truncate(rooted);
    Ok(outcome?)
}

// ---------------------------------------------------------------------------
// TypeDescriptor.surface, of, reflect, isSubtype
// ---------------------------------------------------------------------------

fn viewer_origin_from_arg(vm: &VM, arg: Value) -> PhResult<RuntimeAccessOrigin> {
    let Some(id) = arg.as_obj() else {
        return Err(RuntimeError::Type {
            expected: "Module",
            found: arg.type_name(),
        }
        .into());
    };
    if !matches!(vm.heap.try_get(id), Some(Object::Module(_))) {
        return Err(RuntimeError::Type {
            expected: "Module",
            found: arg.type_name(),
        }
        .into());
    }
    Ok(vm.access_origin_for_module(id))
}

fn is_routable_selector(vm: &VM, owner: ClassId, selector_text: &str) -> bool {
    let is_root_owner = owner == vm.universe.classes.any_class || owner == vm.universe.classes.object_class || owner == vm.universe.classes.value_class;
    let is_reserved = crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS.contains(&selector_text);
    !(is_root_owner || is_reserved)
}

fn construct_surface_descriptor(vm: &mut VM, entries: Vec<Value>, rest_entries: Vec<Value>, closed: bool) -> PhResult<Value> {
    let rooted = vm.stack.len();
    vm.stack.extend(entries.iter().copied());
    vm.stack.extend(rest_entries.iter().copied());
    let result = (|| -> PhResult<Value> {
        let entries = positional_pack(vm, entries)?;
        vm.stack.push(entries);
        let rest_entries = positional_pack(vm, rest_entries)?;
        vm.stack.push(rest_entries);
        let tail_owner = universe_declaration(&["reflect", "type_descriptor"], "RowTail");
        let tail = construct_variant(vm, &tail_owner, if closed { "Closed" } else { "Open" }, Vec::new())?;
        vm.stack.push(tail);
        vm.construct_registered_data_named(
            &routes_declaration("SurfaceDescriptor"),
            [("entries", entries), ("restEntries", rest_entries), ("tail", tail)],
        )
        .map_err(Into::into)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Empty closed `SurfaceDescriptor` (used for `Never` / `TypeDescriptor.Bottom`).
pub(crate) fn surface_descriptor_empty(vm: &mut VM) -> PhResult<Value> {
    construct_surface_descriptor(vm, Vec::new(), Vec::new(), true)
}

fn dispatch_route_for_domain(vm: &mut VM, domain: &telos_common::selector::SelectorDomain) -> PhResult<Value> {
    let SelectorBase::Named(name) = &domain.fixed().base else {
        return Err(RuntimeError::Internal("rest surface pattern has no named base".into()).into());
    };
    let route_owner = routes_declaration("DispatchRoute");
    let shape_owner = routes_declaration("ParameterShape");
    let lane_owner = routes_declaration("LaneTail");
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let positional_count = domain.fixed().slots.iter().filter(|slot| matches!(slot, SelectorSlot::Positional)).count();
        let label_values = domain
            .fixed()
            .slots
            .iter()
            .filter_map(|slot| match slot {
                SelectorSlot::Label(label) => Some(Value::symbol(vm.get_or_intern(label))),
                SelectorSlot::Positional => None,
            })
            .collect::<Vec<_>>();
        let positional_open = domain.positional_rest();
        let labeled_open = domain.labeled_rest();

        let positional_tail = construct_variant(vm, &lane_owner, if positional_open { "Open" } else { "Closed" }, Vec::new())?;
        vm.stack.push(positional_tail);
        let labeled_tail = construct_variant(vm, &lane_owner, if labeled_open { "Open" } else { "Closed" }, Vec::new())?;
        vm.stack.push(labeled_tail);
        let labels = positional_pack(vm, label_values)?;
        vm.stack.push(labels);
        let shape = vm.construct_registered_data_named(
            &shape_owner,
            [
                ("positionalCount", Value::int(positional_count as i64)),
                ("positionalTail", positional_tail),
                ("labels", labels),
                ("labeledTail", labeled_tail),
            ],
        )?;
        vm.stack.push(shape);
        let base = Value::symbol(vm.get_or_intern(name));
        vm.stack.push(base);
        Ok(construct_variant(vm, &route_owner, "RestMethod", vec![base, shape])?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Converts a runtime structural surface row into a `SurfaceDescriptor` value.
pub(crate) fn surface_descriptor_for_runtime_surface(vm: &mut VM, row: &crate::typing::overlay::RuntimeSurfaceRow) -> PhResult<Value> {
    let presence_owner = universe_declaration(&["reflect", "structural"], "Presence");
    let route_owner = routes_declaration("RouteDescriptor");
    let entry_owner = routes_declaration("SurfaceEntry");
    let rest_owner = routes_declaration("RestSurfaceEntry");
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let mut keyed_entries: Vec<(Selector, Value)> = Vec::with_capacity(row.entries.len());
        for entry in row.entries.iter() {
            let selector = Selector::try_decode_exact(&entry.selector)
                .map_err(|_| RuntimeError::Internal(format!("surface entry selector `{}` is not canonical", entry.selector)))?;
            let selector_val = selector_value(vm, &selector)?;
            vm.stack.push(selector_val);
            let presence = construct_variant(vm, &presence_owner, if entry.optional { "Optional" } else { "Required" }, Vec::new())?;
            vm.stack.push(presence);
            let mut routes = Vec::with_capacity(entry.arms.len());
            for arm in entry.arms.iter() {
                let signature = crate::typing::descriptor_materialize::reify_runtime_type_callable_signature(vm, arm.signature)
                    .map_err(|error| RuntimeError::Message(format!("surface entry signature cannot be reified: {error:?}")))?;
                vm.stack.push(signature);
                let origin = vm.none_value();
                let route_desc = vm.construct_registered_data_named(&route_owner, [("signature", signature), ("origin", origin)])?;
                vm.stack.push(route_desc);
                routes.push(route_desc);
            }
            let routes_pack = positional_pack(vm, routes)?;
            vm.stack.push(routes_pack);
            let routable = entry.arms.first().is_none_or(|arm| arm.routable);
            let is_final = !entry.arms.is_empty() && entry.arms.iter().all(|arm| arm.is_final);
            let entry_val = vm.construct_registered_data_named(
                &entry_owner,
                [
                    ("selector", selector_val),
                    ("presence", presence),
                    ("routes", routes_pack),
                    ("routable", Value::bool(routable)),
                    ("isFinal", Value::bool(is_final)),
                ],
            )?;
            vm.stack.push(entry_val);
            keyed_entries.push((selector, entry_val));
        }
        keyed_entries.sort_by(|left, right| left.0.cmp(&right.0));
        let exact_vals = keyed_entries.into_iter().map(|(_, value)| value).collect::<Vec<_>>();

        let mut rest_vals = Vec::with_capacity(row.rest_entries.len());
        for rest in row.rest_entries.iter() {
            let telos_common::selector::SurfaceRestDomain::Declared(domain) = &rest.domain else {
                return Err(RuntimeError::NotAllowed("legacy rest pattern has no exact declaration descriptor".into()).into());
            };
            let route = dispatch_route_for_domain(vm, domain)?;
            vm.stack.push(route);
            let presence = construct_variant(vm, &presence_owner, if rest.optional { "Optional" } else { "Required" }, Vec::new())?;
            vm.stack.push(presence);
            if rest.arms.is_empty() {
                return Err(RuntimeError::Internal("surface rest entry has no route arm".into()).into());
            }
            for arm in rest.arms.iter() {
                let signature = crate::typing::descriptor_materialize::reify_runtime_type_callable_signature(vm, arm.signature)
                    .map_err(|error| RuntimeError::Message(format!("surface rest entry signature cannot be reified: {error:?}")))?;
                vm.stack.push(signature);
                let origin = vm.none_value();
                let declaration = vm.construct_registered_data_named(&route_owner, [("signature", signature), ("origin", origin)])?;
                vm.stack.push(declaration);
                let rest_val = vm.construct_registered_data_named(
                    &rest_owner,
                    [
                        ("route", route),
                        ("presence", presence),
                        ("declaration", declaration),
                        ("routable", Value::bool(arm.routable)),
                        ("isFinal", Value::bool(arm.is_final)),
                    ],
                )?;
                vm.stack.push(rest_val);
                rest_vals.push(rest_val);
            }
        }

        construct_surface_descriptor(vm, exact_vals, rest_vals, row.closed)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Converts a metadata structural surface row into a `SurfaceDescriptor` value.
pub(crate) fn surface_descriptor_for_meta_surface(
    vm: &mut VM,
    pool: crate::typing::handle::MetadataPoolId,
    row: &telos_type_meta::type_node::SurfaceRowRef,
) -> PhResult<Value> {
    use crate::typing::handle::RuntimeTypeRef;
    use crate::typing::overlay::{RuntimeSurfaceEntry, RuntimeSurfaceRestEntry, RuntimeSurfaceRouteArm, RuntimeSurfaceRow};
    use telos_type_meta::type_node::SurfaceRowTailRef;

    let closed = match &row.tail {
        SurfaceRowTailRef::Closed => true,
        SurfaceRowTailRef::Open => false,
        SurfaceRowTailRef::Parameter(_) | SurfaceRowTailRef::Projection(_) => {
            return Err(RuntimeError::Message("surface row with symbolic tail has no closed/open SurfaceDescriptor".into()).into());
        }
    };
    let entries = row
        .entries
        .iter()
        .map(|entry| RuntimeSurfaceEntry {
            selector: entry.selector.clone(),
            optional: entry.optional,
            arms: entry
                .arms
                .iter()
                .map(|arm| RuntimeSurfaceRouteArm {
                    signature: RuntimeTypeRef::Base { pool, node: arm.signature },
                    is_final: arm.is_final,
                    routable: arm.routable,
                })
                .collect(),
        })
        .collect();
    let rest_entries = row
        .rest_entries
        .iter()
        .map(|rest| {
            Ok(RuntimeSurfaceRestEntry {
                domain: telos_common::selector::SurfaceRestDomain::try_decode(&rest.pattern).map_err(|error| RuntimeError::Internal(error.to_string()))?,
                optional: rest.optional,
                arms: rest
                    .arms
                    .iter()
                    .map(|arm| RuntimeSurfaceRouteArm {
                        signature: RuntimeTypeRef::Base { pool, node: arm.signature },
                        is_final: arm.is_final,
                        routable: arm.routable,
                    })
                    .collect(),
            })
        })
        .collect::<PhResult<_>>()?;
    surface_descriptor_for_runtime_surface(
        vm,
        &RuntimeSurfaceRow {
            is_recursive: false,
            entries,
            rest_entries,
            closed,
        },
    )
}

/// Builds a viewer-scoped `SurfaceDescriptor` from `class`'s semantic
/// declarations and effective executable methods.
///
/// Abstract / bodyless declarations (such as `base class Shape { area -> Int }`)
/// are recovered from canonical declaration metadata even when no executable
/// `MethodObject` is installed on `class`. Missing callable metadata on a
/// non-root class fails explicitly rather than silently fabricating absence.
pub(crate) fn surface_descriptor_for_class(vm: &mut VM, class: ClassId, viewer: RuntimeAccessOrigin) -> PhResult<Value> {
    let roots = [vm.universe.classes.any_class, vm.universe.classes.object_class, vm.universe.classes.value_class];
    let mut exact_collected: Vec<(ClassId, String, Vec<ObjRef>)> = Vec::new();
    let mut abstract_exact_collected: Vec<(
        ClassId,
        String,
        crate::typing::handle::RuntimeCallableSignatureRef,
        bool,
        telos_type_meta::identity::StableDeclarationRef,
    )> = Vec::new();
    let mut rest_collected: Vec<(ClassId, ObjRef)> = Vec::new();
    {
        let capture = vm.capture_dispatch_world();
        let mut exact_seen = HashSet::<String>::new();
        let mut rest_seen = HashSet::<String>::new();
        let mut current = Some(class);

        while let Some(owner) = current {
            let superclass = vm.heap.class(owner).superclass;

            let mut exact = capture
                .world()
                .local_methods(owner)
                .map(|(selector, binding)| (vm.resolve_symbol(selector).to_owned(), binding))
                .collect::<Vec<_>>();
            exact.sort_by(|left, right| left.0.cmp(&right.0));
            for (selector_text, binding) in exact {
                if crate::modules::semantic_lowering::is_initializer_body_selector(&selector_text) {
                    continue;
                }
                if vm.heap.method(binding.head()).signature.rest.is_some() {
                    continue;
                }
                let arms = match binding {
                    crate::vm::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms
                        .iter()
                        .copied()
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| RuntimeError::Internal(format!("typed route `{selector_text}` has an uninstalled arm")))?,
                    crate::vm::dispatch_world::WorldMethodBinding::Direct(method) => {
                        // Rest declarations are reflected via `local_rest_methods` below.
                        if vm.heap.method(method).signature.rest.is_some() {
                            continue;
                        }
                        vec![method]
                    }
                };
                if !exact_seen.insert(selector_text.clone()) {
                    continue;
                }
                let mut visible_arms = Vec::new();
                for method in arms {
                    if vm.authorize_method_access_as(method, None, viewer).is_ok() {
                        let rank = match vm.heap.method(method).route.as_deref() {
                            Some(crate::method::MethodRoute::Arm(route)) => route.rank,
                            _ => 0,
                        };
                        visible_arms.push((rank, method));
                    }
                }
                if !visible_arms.is_empty() {
                    visible_arms.sort_by_key(|(rank, _)| *rank);
                    exact_collected.push((owner, selector_text, visible_arms.into_iter().map(|(_, m)| m).collect()));
                }
            }

            let mut rest = capture
                .world()
                .local_rest_methods(owner)
                .map(|(base, binding)| (vm.resolve_symbol(base).to_owned(), binding))
                .collect::<Vec<_>>();
            rest.sort_by(|left, right| left.0.cmp(&right.0));
            for (base, binding) in rest {
                if owner == vm.universe.classes.any_class && base == "send" {
                    continue;
                }
                if !rest_seen.insert(base.clone()) {
                    continue;
                }
                let arms = match binding {
                    crate::vm::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms
                        .iter()
                        .copied()
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| RuntimeError::Internal(format!("typed rest route {base} has an uninstalled arm")))?,
                    crate::vm::dispatch_world::WorldMethodBinding::Direct(method) => vec![method],
                };
                for method in arms {
                    if vm.authorize_method_access_as(method, None, viewer).is_ok() {
                        rest_collected.push((owner, method));
                    }
                }
            }

            // Include bodyless/abstract semantic declarations published on `owner`
            // (for example `base class Shape { area -> Int }`) that have no
            // executable `MethodObject` in `local_methods`.
            if !roots.contains(&owner)
                && let Some((pool_id, declaration)) = crate::typing::inspect::declaration_record_for_class(&vm.typing_registry, owner)
                && let Some(loaded) = vm.typing_registry.get_pool(pool_id)
            {
                let decl_ref = declaration.declaration.clone();
                let mut declared = declaration.instance_callables.to_vec();
                declared.sort_by(|left, right| left.selector.cmp(&right.selector));
                for callable_ref in declared {
                    let selector_text = callable_ref.selector.to_string();
                    if crate::modules::semantic_lowering::is_initializer_body_selector(&selector_text) {
                        continue;
                    }
                    let Some((record_idx, record)) = loaded
                        .bundle
                        .callables
                        .iter()
                        .enumerate()
                        .find(|(_, candidate)| candidate.callable == callable_ref)
                    else {
                        continue;
                    };
                    let is_rest = record
                        .parameters
                        .iter()
                        .any(|param| !matches!(param.rest, telos_type_meta::declaration::RestModeRef::None));
                    if is_rest {
                        continue;
                    }
                    if !exact_seen.insert(selector_text.clone()) {
                        continue;
                    }
                    abstract_exact_collected.push((
                        owner,
                        selector_text,
                        crate::typing::handle::RuntimeCallableSignatureRef {
                            pool: pool_id,
                            record: telos_type_meta::declaration::CallableRecordId(record_idx as u32),
                            specialization_receiver: None,
                        },
                        record.is_final.unwrap_or(false),
                        decl_ref.clone(),
                    ));
                }
            }

            current = superclass;
        }
    }

    let presence_owner = universe_declaration(&["reflect", "structural"], "Presence");
    let route_owner = routes_declaration("RouteDescriptor");
    let entry_owner = routes_declaration("SurfaceEntry");
    let rest_owner = routes_declaration("RestSurfaceEntry");
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let mut keyed_entries: Vec<(Selector, Value)> = Vec::with_capacity(exact_collected.len() + abstract_exact_collected.len());
        for (owner, selector_text, arms) in exact_collected {
            let Ok(selector) = Selector::try_decode_exact(&selector_text) else {
                continue;
            };
            let is_root = roots.contains(&owner);
            let routable = is_routable_selector(vm, owner, &selector_text);
            let mut routes = Vec::with_capacity(arms.len());
            let mut all_final = true;
            for method in arms {
                // Generated structural routes publish the source surface's
                // arm set. Their hidden target is not a declaration origin.
                let source_arms = vm.heap.method(method).proxy_stub.as_ref().and_then(|spec| spec.exposed_arms.clone());
                if let Some(source_arms) = source_arms {
                    for arm in source_arms.iter() {
                        let signature = crate::typing::descriptor_materialize::reify_runtime_type_callable_signature(vm, arm.signature)
                            .map_err(|error| RuntimeError::Message(format!("generated source route signature cannot be reified: {error:?}")))?;
                        vm.stack.push(signature);
                        let origin = vm.none_value();
                        let route_desc = vm.construct_registered_data_named(&route_owner, [("signature", signature), ("origin", origin)])?;
                        vm.stack.push(route_desc);
                        all_final &= arm.is_final;
                        routes.push(route_desc);
                    }
                    continue;
                }
                vm.ensure_method_semantics(method)?;
                let signature = match reify_method_signature(vm, method) {
                    Ok(signature) => signature,
                    Err(_) if is_root => continue,
                    Err(error) => return Err(error),
                };
                vm.stack.push(signature);
                let origin = match reify_method_origin(vm, method) {
                    Ok(Some(origin)) => {
                        vm.stack.push(origin);
                        origin.wrap_some()?
                    }
                    _ => vm.none_value(),
                };
                vm.stack.push(origin);
                let route_desc = vm.construct_registered_data_named(&route_owner, [("signature", signature), ("origin", origin)])?;
                vm.stack.push(route_desc);
                if !reflected_method_is_final(vm, method).unwrap_or(false) {
                    all_final = false;
                }
                routes.push(route_desc);
            }
            if routes.is_empty() {
                continue;
            }
            let routes_pack = positional_pack(vm, routes)?;
            vm.stack.push(routes_pack);
            let selector_val = selector_value(vm, &selector)?;
            vm.stack.push(selector_val);
            let presence = construct_variant(vm, &presence_owner, "Required", Vec::new())?;
            vm.stack.push(presence);
            let entry_val = vm.construct_registered_data_named(
                &entry_owner,
                [
                    ("selector", selector_val),
                    ("presence", presence),
                    ("routes", routes_pack),
                    ("routable", Value::bool(routable)),
                    ("isFinal", Value::bool(all_final)),
                ],
            )?;
            vm.stack.push(entry_val);
            keyed_entries.push((selector, entry_val));
        }

        for (owner, selector_text, sig_ref, is_final, decl_ref) in abstract_exact_collected {
            let Ok(selector) = Selector::try_decode_exact(&selector_text) else {
                continue;
            };
            let routable = is_routable_selector(vm, owner, &selector_text);
            let signature = crate::typing::descriptor_materialize::reify_callable_signature(vm, sig_ref)
                .map_err(|error| RuntimeError::Message(format!("declared surface entry `{selector_text}` signature cannot be reified: {error:?}")))?;
            vm.stack.push(signature);
            let constructor = crate::typing::descriptor_materialize::reify_type_constructor(vm, &decl_ref)
                .map_err(|error| RuntimeError::Message(format!("declared surface entry origin cannot be reified: {error:?}")))?;
            vm.stack.push(constructor);
            let origin_inner = construct_variant(vm, &routes_declaration("BehaviorOrigin"), "Type", vec![constructor])?;
            vm.stack.push(origin_inner);
            let origin = origin_inner.wrap_some()?;
            vm.stack.push(origin);
            let route_desc = vm.construct_registered_data_named(&route_owner, [("signature", signature), ("origin", origin)])?;
            vm.stack.push(route_desc);
            let routes_pack = positional_pack(vm, vec![route_desc])?;
            vm.stack.push(routes_pack);
            let selector_val = selector_value(vm, &selector)?;
            vm.stack.push(selector_val);
            let presence = construct_variant(vm, &presence_owner, "Required", Vec::new())?;
            vm.stack.push(presence);
            let entry_val = vm.construct_registered_data_named(
                &entry_owner,
                [
                    ("selector", selector_val),
                    ("presence", presence),
                    ("routes", routes_pack),
                    ("routable", Value::bool(routable)),
                    ("isFinal", Value::bool(is_final)),
                ],
            )?;
            vm.stack.push(entry_val);
            keyed_entries.push((selector, entry_val));
        }

        keyed_entries.sort_by(|left, right| left.0.cmp(&right.0));
        let exact_vals = keyed_entries.into_iter().map(|(_, value)| value).collect::<Vec<_>>();

        let mut rest_vals = Vec::with_capacity(rest_collected.len());
        for (owner, method) in rest_collected {
            if let Some((domain, arms)) = vm
                .heap
                .method(method)
                .proxy_stub
                .as_ref()
                .and_then(|spec| Some((spec.rest_domain()?.clone(), spec.exposed_arms.clone()?)))
            {
                if arms.is_empty() {
                    return Err(RuntimeError::Internal("generated rest route has no source arms".into()).into());
                }
                let route = dispatch_route_for_domain(vm, &domain)?;
                vm.stack.push(route);
                let presence = construct_variant(vm, &presence_owner, "Required", Vec::new())?;
                vm.stack.push(presence);
                for arm in arms.iter() {
                    let signature = crate::typing::descriptor_materialize::reify_runtime_type_callable_signature(vm, arm.signature)
                        .map_err(|error| RuntimeError::Message(format!("generated rest source signature cannot be reified: {error:?}")))?;
                    vm.stack.push(signature);
                    let origin = vm.none_value();
                    let declaration = vm.construct_registered_data_named(&route_owner, [("signature", signature), ("origin", origin)])?;
                    vm.stack.push(declaration);
                    let rest_val = vm.construct_registered_data_named(
                        &rest_owner,
                        [
                            ("route", route),
                            ("presence", presence),
                            ("declaration", declaration),
                            ("routable", Value::bool(arm.routable)),
                            ("isFinal", Value::bool(arm.is_final)),
                        ],
                    )?;
                    vm.stack.push(rest_val);
                    rest_vals.push(rest_val);
                }
                continue;
            }
            let is_root = roots.contains(&owner);
            vm.ensure_method_semantics(method)?;
            let signature = match reify_method_signature(vm, method) {
                Ok(signature) => signature,
                Err(_) if is_root => continue,
                Err(error) => return Err(error),
            };
            vm.stack.push(signature);
            let route = dispatch_route_for_method(vm, method)?;
            vm.stack.push(route);
            let origin = match reify_method_origin(vm, method) {
                Ok(Some(origin)) => {
                    vm.stack.push(origin);
                    origin.wrap_some()?
                }
                _ => vm.none_value(),
            };
            vm.stack.push(origin);
            let declaration = vm.construct_registered_data_named(&route_owner, [("signature", signature), ("origin", origin)])?;
            vm.stack.push(declaration);
            let presence = construct_variant(vm, &presence_owner, "Required", Vec::new())?;
            vm.stack.push(presence);
            let selector_text = vm.resolve_symbol(vm.heap.method(method).signature.selector).to_owned();
            let routable = is_routable_selector(vm, owner, &selector_text);
            let is_final = reflected_method_is_final(vm, method).unwrap_or(false);
            let rest_val = vm.construct_registered_data_named(
                &rest_owner,
                [
                    ("route", route),
                    ("presence", presence),
                    ("declaration", declaration),
                    ("routable", Value::bool(routable)),
                    ("isFinal", Value::bool(is_final)),
                ],
            )?;
            vm.stack.push(rest_val);
            rest_vals.push(rest_val);
        }

        construct_surface_descriptor(vm, exact_vals, rest_vals, true)
    })();
    vm.stack.truncate(rooted);
    result
}

fn type_constructor_class(vm: &VM, head: Value) -> Option<ClassId> {
    let owner = universe_declaration(&["reflect", "type_descriptor"], "TypeConstructor");
    let name = data_component(vm, head, &owner, "name")?.symbol_value()?;
    let module = data_component(vm, head, &owner, "module")?.as_obj()?;
    if let Some(Object::Module(module_obj)) = vm.heap.try_get(module) {
        let name_str = vm.resolve_symbol(name);
        if let Some(declaration) = vm.typing_registry.declaration_identity(&module_obj.id, name_str)
            && let Some(class) = vm.typing_registry.resolve_nominal(declaration)
        {
            return Some(class);
        }
        if let Some(class) = module_obj
            .get(name)
            .and_then(|value| value.as_obj())
            .filter(|&id| matches!(vm.heap.try_get(id), Some(Object::Class(_))))
        {
            return Some(class);
        }
        if let Some(behavior_class) = module_obj.behavior_class
            && vm.heap.class(behavior_class).name == name_str
        {
            return Some(behavior_class);
        }
    }
    None
}

fn type_descriptor_surface_class(vm: &mut VM, descriptor: Value) -> PhResult<Option<ClassId>> {
    let type_desc_owner = universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor");
    let Some(case) = variant_name(vm, descriptor) else {
        return Err(RuntimeError::Type {
            expected: "TypeDescriptor",
            found: descriptor.type_name(),
        }
        .into());
    };
    if vm
        .runtime_variant_of(descriptor)
        .and_then(|v| vm.adt_registry.variant_descriptor(v))
        .map(|d| &d.semantic_id.owner)
        != Some(&type_desc_owner)
    {
        return Err(RuntimeError::Type {
            expected: "TypeDescriptor",
            found: descriptor.type_name(),
        }
        .into());
    }
    match case.as_str() {
        "Bottom" => Ok(None),
        "Top" => Ok(Some(vm.universe.classes.any_class)),
        "Tuple" => Ok(Some(vm.universe.classes.tuple_class)),
        "Record" => Ok(Some(vm.universe.classes.record_class)),
        "Callable" | "Routes" => Ok(Some(vm.universe.classes.function_class)),
        "Singleton" => Ok(Some(vm.case_payload_at(descriptor, 0)?.class(vm))),
        "Meta" => {
            let instance = vm.case_payload_at(descriptor, 0)?;
            let instance_class = type_descriptor_surface_class(vm, instance)?.unwrap_or(vm.universe.classes.any_class);
            Ok(Some(vm.heap.class(instance_class).class))
        }
        "Applied" | "Existential" => {
            if let Ok(projected) = crate::typing::descriptor_project::project_type_descriptor(vm, descriptor)
                && let Some(class) = crate::typing::inspect::surface_origin_class(&vm.runtime_typing_context, &vm.typing_registry, projected)
            {
                return Ok(Some(class));
            }
            let head = vm.case_payload_at(descriptor, 0)?;
            let head_owner = universe_declaration(&["reflect", "type_descriptor"], "TypeConstructor");
            if let Some(name) = data_component(vm, head, &head_owner, "name").and_then(|v| v.symbol_value())
                && vm.resolve_symbol(name) == "Meta"
                && let Ok(args_val) = vm.case_payload_at(descriptor, 1)
                && let Ok(args) = pack_positionals(vm, args_val, "PositionalPack<TypeDescriptor>")
                && args.len() == 1
            {
                let instance_class = type_descriptor_surface_class(vm, args[0])?.unwrap_or(vm.universe.classes.any_class);
                return Ok(Some(vm.heap.class(instance_class).class));
            }
            type_constructor_class(vm, head)
                .map(Some)
                .ok_or_else(|| RuntimeError::Message("TypeDescriptor nominal constructor has no live behavior class".into()).into())
        }
        "Variant" => {
            let sum = vm.case_payload_at(descriptor, 0)?;
            type_descriptor_surface_class(vm, sum)
        }
        "Union" => {
            let members_val = vm.case_payload_at(descriptor, 0)?;
            let members = pack_positionals(vm, members_val, "PositionalPack<TypeDescriptor>")?;
            if members.is_empty() {
                return Ok(None);
            }
            let mut common: Option<ClassId> = None;
            for member in members {
                let Some(cls) = type_descriptor_surface_class(vm, member)? else {
                    continue;
                };
                common = Some(match common {
                    None => cls,
                    Some(prev) => {
                        let mut cur = Some(prev);
                        while let Some(candidate) = cur {
                            if class_in_ancestry(vm, cls, candidate) {
                                break;
                            }
                            cur = vm.heap.class(candidate).superclass;
                        }
                        cur.unwrap_or(vm.universe.classes.any_class)
                    }
                });
            }
            Ok(Some(common.unwrap_or(vm.universe.classes.any_class)))
        }
        "Intersection" | "Parameter" => Ok(Some(vm.universe.classes.any_class)),
        _ => Err(RuntimeError::Internal(format!("unexpected TypeDescriptor variant `{case}`")).into()),
    }
}

fn type_descriptor_surface_for_origin(vm: &mut VM, descriptor: Value, viewer: RuntimeAccessOrigin) -> PhResult<Value> {
    let type_desc_owner = universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor");
    let valid_variant = vm
        .runtime_variant_of(descriptor)
        .and_then(|v| vm.adt_registry.variant_descriptor(v))
        .is_some_and(|d| d.semantic_id.owner == type_desc_owner);
    if !valid_variant {
        return Err(RuntimeError::Type {
            expected: "TypeDescriptor",
            found: descriptor.type_name(),
        }
        .into());
    }
    match variant_name(vm, descriptor).as_deref() {
        Some("Surface") => Ok(vm.case_payload_at(descriptor, 0)?),
        Some("Generated") => Ok(vm.case_payload_at(descriptor, 1)?),
        Some(_) => match type_descriptor_surface_class(vm, descriptor)? {
            Some(class) => surface_descriptor_for_class(vm, class, viewer),
            None => surface_descriptor_empty(vm),
        },
        None => Err(RuntimeError::Type {
            expected: "TypeDescriptor",
            found: descriptor.type_name(),
        }
        .into()),
    }
}

/// Behavioral surface of a type descriptor visible to `viewer`.
#[telos_native_macros::primitive(TypeDescriptor, "surface(viewedFrom)")]
pub fn type_descriptor_surface(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let viewer_arg = *args.first().ok_or(RuntimeError::Arity {
        signature: "TypeDescriptor#surface(viewedFrom:)",
        expected: 1,
        found: args.len(),
    })?;
    let viewer = viewer_origin_from_arg(vm, viewer_arg)?;
    type_descriptor_surface_for_origin(vm, *receiver, viewer)
}

fn structural_viewer_module(vm: &VM, viewer: RuntimeAccessOrigin) -> Option<ModuleId> {
    let module = viewer.module?;
    let Object::Module(object) = vm.heap.try_get(module)? else {
        return None;
    };
    Some(object.id.clone())
}

fn structural_visibility_visible(vm: &VM, visibility: MemberVisibility, owner: &ModuleId, viewer: RuntimeAccessOrigin) -> bool {
    match visibility {
        MemberVisibility::Public => true,
        MemberVisibility::Module => structural_viewer_module(vm, viewer).as_ref() == Some(owner),
        MemberVisibility::Package | MemberVisibility::Internal => viewer.project.as_ref() == Some(&owner.project),
        MemberVisibility::Private | MemberVisibility::Protected => false,
    }
}

fn structural_snapshot_for_owner(vm: &VM, owner: &DeclarationId) -> Option<Arc<telos_semantic::SemanticSnapshot>> {
    vm.typing_registry
        .semantic_snapshots()
        .find(|snapshot| snapshot.enum_semantics.enum_info(owner).is_some() || snapshot.data_semantics.data_info(owner).is_some())
        .cloned()
}

fn structural_owner_for_descriptor(vm: &mut VM, descriptor: Value) -> PhResult<Option<(DeclarationId, Option<Selector>)>> {
    let exact_selector = if variant_name(vm, descriptor).as_deref() == Some("Variant") {
        let selector = vm
            .decode_selector_value(vm.case_payload_at(descriptor, 1)?)
            .ok_or_else(|| RuntimeError::Message("TypeDescriptor.Variant has an invalid selector".into()))?;
        Some(selector)
    } else {
        None
    };
    let root = if exact_selector.is_some() {
        vm.case_payload_at(descriptor, 0)?
    } else {
        descriptor
    };
    let Some(class) = type_descriptor_surface_class(vm, root)? else {
        return Ok(None);
    };
    let Some(stable) = vm.typing_registry.declaration_for_nominal(class).cloned() else {
        return Ok(None);
    };
    let Some(module) = vm.typing_registry.runtime_module_identity(&stable.module).cloned() else {
        return Ok(None);
    };
    let [name] = stable.path.as_ref() else {
        return Err(RuntimeError::Internal("structural reflection declaration path is not singular".into()).into());
    };
    Ok(Some((DeclarationId::new(module, name.clone()), exact_selector)))
}

fn structural_type_values(
    vm: &mut VM,
    snapshot: &telos_semantic::SemanticSnapshot,
    ids: impl IntoIterator<Item = TypeId>,
) -> PhResult<std::collections::HashMap<TypeId, Value>> {
    let mut unique = ids.into_iter().collect::<Vec<_>>();
    unique.sort_unstable();
    unique.dedup();
    if unique.is_empty() {
        return Ok(std::collections::HashMap::new());
    }

    let mut overlay = vm.runtime_typing_context.overlay.clone();
    let handles = {
        let adapter = RuntimeTypes::from_snapshot(&vm.runtime_typing_context, &vm.typing_registry, Some(snapshot));
        unique
            .iter()
            .map(|id| {
                adapter
                    .to_runtime_type_ref(&mut overlay, *id)
                    .ok_or_else(|| RuntimeError::Message(format!("structural reflection cannot reify symbolic type {id:?}")))
            })
            .collect::<Result<Vec<_>, _>>()?
    };
    vm.runtime_typing_context.overlay = overlay.clone();

    let context_class = vm
        .universe
        .typing_classes
        .get("TypingContext")
        .ok_or_else(|| RuntimeError::Internal("TypingContext class is not bootstrapped".into()))?;
    let descriptor_class = vm
        .universe
        .typing_classes
        .get("TypeDescriptor")
        .ok_or_else(|| RuntimeError::Internal("TypeDescriptor typing class is not bootstrapped".into()))?;
    let mut context_data: TypingContextData = vm.runtime_typing_context.clone();
    context_data.overlay = overlay;
    let context = vm.heap.alloc(Object::Typing(Box::new(TypingObject {
        class: context_class,
        payload: TypingPayload::Context(context_data),
    })));
    let rooted = vm.stack.len();
    vm.stack.push(Value::obj(context));
    let result = (|| -> PhResult<std::collections::HashMap<TypeId, Value>> {
        let mut values = std::collections::HashMap::with_capacity(unique.len());
        for (id, handle) in unique.into_iter().zip(handles) {
            let value = crate::typing::reify::reify_type_form(context, handle, &vm.typing_registry, &mut vm.heap, descriptor_class)?;
            vm.stack.push(value);
            values.insert(id, value);
        }
        Ok(values)
    })();
    vm.stack.truncate(rooted);
    result
}

fn structural_closed_tail(vm: &mut VM) -> PhResult<Value> {
    construct_variant(vm, &universe_declaration(&["reflect", "structural"], "OrderedTail"), "Closed", Vec::new()).map_err(Into::into)
}

fn structural_ordered_shape(
    vm: &mut VM,
    fields: impl IntoIterator<Item = (Option<Box<str>>, TypeId)>,
    types: &std::collections::HashMap<TypeId, Value>,
) -> PhResult<Value> {
    let fields = fields.into_iter().collect::<Vec<_>>();
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for (label, ty) in fields {
            let value = *types
                .get(&ty)
                .ok_or_else(|| RuntimeError::Internal("structural reflected type was not pre-reified".into()))?;
            vm.stack.push(value);
            match label {
                Some(label) => labeled.push((vm.get_or_intern(&label), value)),
                None => positionals.push(value),
            }
        }
        let entries = crate::product::finish_tuple_value(vm, positionals, labeled)?;
        vm.stack.push(entries);
        let positional_tail = structural_closed_tail(vm)?;
        vm.stack.push(positional_tail);
        let labeled_tail = structural_closed_tail(vm)?;
        vm.stack.push(labeled_tail);
        let ordered = vm.construct_registered_data_named(
            &universe_declaration(&["reflect", "structural"], "OrderedShape"),
            [("entries", entries), ("positionalTail", positional_tail), ("labeledTail", labeled_tail)],
        )?;
        vm.stack.push(ordered);
        Ok(construct_variant(
            vm,
            &universe_declaration(&["reflect", "structural"], "ProductShape"),
            "Ordered",
            vec![ordered],
        )?)
    })();
    vm.stack.truncate(rooted);
    result
}

fn structural_unordered_shape(
    vm: &mut VM,
    fields: impl IntoIterator<Item = (Box<str>, TypeId)>,
    types: &std::collections::HashMap<TypeId, Value>,
) -> PhResult<Value> {
    let fields = fields.into_iter().collect::<Vec<_>>();
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let presence_owner = universe_declaration(&["reflect", "structural"], "Presence");
        let field_info_owner = universe_declaration(&["reflect", "structural"], "FieldInfo");
        let mut fixed = Vec::with_capacity(fields.len());
        for (name, ty) in fields {
            let value_type = *types
                .get(&ty)
                .ok_or_else(|| RuntimeError::Internal("structural reflected type was not pre-reified".into()))?;
            vm.stack.push(value_type);
            let required = construct_variant(vm, &presence_owner, "Required", Vec::new())?;
            vm.stack.push(required);
            let info = vm.construct_registered_data_named(&field_info_owner, [("valueType", value_type), ("presence", required)])?;
            vm.stack.push(info);
            fixed.push((telos_semantic::FieldKey::symbol(name.as_ref()), info));
        }
        let fixed_fields = crate::product::finish_record(vm, fixed).map_err(|error| crate::product::runtime_error(vm, "Structural field", error))?;
        vm.stack.push(fixed_fields);
        let tail = construct_variant(vm, &universe_declaration(&["reflect", "structural"], "UnorderedTail"), "Closed", Vec::new())?;
        vm.stack.push(tail);
        let unordered = vm.construct_registered_data_named(
            &universe_declaration(&["reflect", "structural"], "UnorderedShape"),
            [("fields", fixed_fields), ("tail", tail)],
        )?;
        vm.stack.push(unordered);
        Ok(construct_variant(
            vm,
            &universe_declaration(&["reflect", "structural"], "ProductShape"),
            "Unordered",
            vec![unordered],
        )?)
    })();
    vm.stack.truncate(rooted);
    result
}

fn structural_product_observation(vm: &mut VM, shape: Value, ordered: bool) -> PhResult<Value> {
    let rooted = vm.stack.len();
    vm.stack.push(shape);
    let result = (|| -> PhResult<Value> {
        let kind = construct_variant(
            vm,
            &universe_declaration(&["reflect", "structural"], "ProductKind"),
            if ordered { "Ordered" } else { "Unordered" },
            Vec::new(),
        )?;
        vm.stack.push(kind);
        Ok(construct_variant(
            vm,
            &universe_declaration(&["reflect", "structural"], "StructuralObservation"),
            "Product",
            vec![kind, shape],
        )?)
    })();
    vm.stack.truncate(rooted);
    result
}

fn structural_non_structural(vm: &mut VM) -> PhResult<Value> {
    construct_variant(
        vm,
        &universe_declaration(&["reflect", "structural"], "StructuralObservation"),
        "NonStructural",
        Vec::new(),
    )
    .map_err(Into::into)
}

/// Viewer-scoped one-level structural product/sum observation.
#[telos_native_macros::primitive(TypeDescriptor, "structural(viewedFrom)")]
pub fn type_descriptor_structural(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let viewer_arg = *args.first().ok_or(RuntimeError::Arity {
        signature: "TypeDescriptor#structural(viewedFrom:)",
        expected: 1,
        found: args.len(),
    })?;
    let viewer = viewer_origin_from_arg(vm, viewer_arg)?;
    let Some((owner, exact_selector)) = structural_owner_for_descriptor(vm, *receiver)? else {
        return structural_non_structural(vm);
    };
    let Some(snapshot) = structural_snapshot_for_owner(vm, &owner) else {
        return structural_non_structural(vm);
    };

    if let Some(info) = snapshot.enum_semantics.enum_info(&owner) {
        if let Some(selector) = exact_selector {
            let variant_id = VariantId::new(owner.clone(), selector);
            let Some(case) = snapshot.enum_semantics.variant_info(&variant_id) else {
                return structural_non_structural(vm);
            };
            if !structural_visibility_visible(vm, case.visibility.name, &owner.module, viewer)
                || !structural_visibility_visible(vm, case.visibility.payload, &owner.module, viewer)
            {
                return structural_non_structural(vm);
            }
            let fields = case
                .projected_fields()
                .map(|(_, field)| {
                    field
                        .declared_type
                        .canonical_type()
                        .map(|ty| (field.external_label.clone(), ty))
                        .ok_or_else(|| RuntimeError::Message("structural variant field type is not reifiable".into()))
                })
                .collect::<Result<Vec<_>, RuntimeError>>()?;
            let type_values = structural_type_values(vm, &snapshot, fields.iter().map(|(_, ty)| *ty))?;
            let rooted = vm.stack.len();
            vm.stack.extend(type_values.values().copied());
            let shape = structural_ordered_shape(vm, fields, &type_values)?;
            let result = structural_product_observation(vm, shape, true);
            vm.stack.truncate(rooted);
            return result;
        }

        let visible_variants = info
            .variants
            .iter()
            .filter_map(|variant| snapshot.enum_semantics.variant_info(variant))
            .filter(|variant| structural_visibility_visible(vm, variant.visibility.name, &owner.module, viewer))
            .cloned()
            .collect::<Vec<_>>();
        let requirements = snapshot
            .enum_requirements
            .requirements
            .get(&owner)
            .map(|rows| rows.as_ref())
            .unwrap_or(&[])
            .iter()
            .filter(|requirement| requirement.id.selector.kind == SelectorKind::Getter)
            .cloned()
            .collect::<Vec<_>>();

        let mut type_ids = Vec::new();
        for requirement in &requirements {
            type_ids.push(
                requirement
                    .signature
                    .declared_return
                    .canonical_type()
                    .ok_or_else(|| RuntimeError::Message("structural requirement type is not reifiable".into()))?,
            );
        }
        for variant in &visible_variants {
            if structural_visibility_visible(vm, variant.visibility.payload, &owner.module, viewer) {
                for (_, field) in variant.projected_fields() {
                    type_ids.push(
                        field
                            .declared_type
                            .canonical_type()
                            .ok_or_else(|| RuntimeError::Message("structural variant field type is not reifiable".into()))?,
                    );
                }
            }
        }
        let type_values = structural_type_values(vm, &snapshot, type_ids)?;
        let rooted = vm.stack.len();
        vm.stack.extend(type_values.values().copied());
        let result = (|| -> PhResult<Value> {
            let requirement_owner = universe_declaration(&["reflect", "structural"], "StructuralRequirement");
            let mut requirement_values = Vec::with_capacity(requirements.len());
            for requirement in &requirements {
                let ty = requirement.signature.declared_return.canonical_type().expect("prevalidated requirement type");
                let name = requirement
                    .id
                    .selector
                    .name()
                    .ok_or_else(|| RuntimeError::Internal("getter requirement has no name".into()))?;
                let name = Value::symbol(vm.get_or_intern(name));
                let value = vm.construct_registered_data_named(
                    &requirement_owner,
                    [("name", name), ("valueType", *type_values.get(&ty).expect("pre-reified requirement type"))],
                )?;
                vm.stack.push(value);
                requirement_values.push(value);
            }
            let requirement_pack = positional_pack(vm, requirement_values)?;
            vm.stack.push(requirement_pack);

            let variant_owner = universe_declaration(&["reflect", "structural"], "Variant");
            let mut variant_values = Vec::with_capacity(visible_variants.len());
            for variant in &visible_variants {
                let shape = if structural_visibility_visible(vm, variant.visibility.payload, &owner.module, viewer) {
                    let fields = variant
                        .projected_fields()
                        .map(|(_, field)| {
                            (
                                field.external_label.clone(),
                                field.declared_type.canonical_type().expect("prevalidated variant field type"),
                            )
                        })
                        .collect::<Vec<_>>();
                    structural_ordered_shape(vm, fields, &type_values)?
                } else {
                    structural_ordered_shape(vm, std::iter::empty(), &type_values)?
                };
                vm.stack.push(shape);
                let name = variant
                    .id
                    .selector
                    .name()
                    .ok_or_else(|| RuntimeError::Internal("variant selector has no name".into()))?;
                let name = Value::symbol(vm.get_or_intern(name));
                let value = vm.construct_registered_data_named(&variant_owner, [("name", name), ("shape", shape)])?;
                vm.stack.push(value);
                variant_values.push(value);
            }
            let variants_pack = positional_pack(vm, variant_values)?;
            vm.stack.push(variants_pack);
            Ok(construct_variant(
                vm,
                &universe_declaration(&["reflect", "structural"], "StructuralObservation"),
                "Sum",
                vec![requirement_pack, variants_pack],
            )?)
        })();
        vm.stack.truncate(rooted);
        return result;
    }

    if let Some(info) = snapshot.data_semantics.data_info(&owner) {
        let components = info
            .components
            .iter()
            .filter(|field| field.is_projectable())
            .map(|field| {
                field
                    .declared_type
                    .canonical_type()
                    .map(|ty| (field.local_name.clone(), field.external_label.clone(), ty))
                    .ok_or_else(|| RuntimeError::Message("structural data component type is not reifiable".into()))
            })
            .collect::<Result<Vec<_>, RuntimeError>>()?;
        let type_values = structural_type_values(vm, &snapshot, components.iter().map(|(_, _, ty)| *ty))?;
        let rooted = vm.stack.len();
        vm.stack.extend(type_values.values().copied());
        let result = match info.shape {
            telos_semantic::data_semantics::DataShape::Tuple => {
                let fields = components.into_iter().map(|(_, label, ty)| (label, ty));
                let shape = structural_ordered_shape(vm, fields, &type_values)?;
                structural_product_observation(vm, shape, true)
            }
            telos_semantic::data_semantics::DataShape::Record => {
                let fields = components.into_iter().map(|(name, _, ty)| (name, ty));
                let shape = structural_unordered_shape(vm, fields, &type_values)?;
                structural_product_observation(vm, shape, false)
            }
        };
        vm.stack.truncate(rooted);
        return result;
    }

    structural_non_structural(vm)
}

/// Exact reified semantic type retained by a live value.
///
/// Values with stable nominal identity or an exact retained specialization use
/// the shared source-owned descriptor reifier. Runtime-only/generated forms
/// fail explicitly rather than being reconstructed from display names.
#[telos_native_macros::primitive(TypeDescriptor, "call(of)", side = class)]
pub fn type_descriptor_of(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let value = *args.first().ok_or(RuntimeError::Arity {
        signature: "TypeDescriptor.of(_)",
        expected: 1,
        found: args.len(),
    })?;
    if let Some(runtime_variant) = vm.runtime_variant_of(value)
        && let Some(variant_desc) = vm.adt_registry.variant_descriptor(runtime_variant).cloned()
        && let Some(enum_desc) = vm.adt_registry.enum_descriptor(variant_desc.enum_id).cloned()
        && !matches!(enum_desc.representation, crate::adt::RuntimeAdtRepresentation::NativeBool)
    {
        let sum_handle = if let Some(specialization) = vm.runtime_sum_specialization_of(value)
            && let Some(metadata) = vm.adt_registry.specialization(specialization)
        {
            metadata.exact_type
        } else {
            crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, enum_desc.root_class)
        };
        // A construction recipe may already retain the exact case rather than
        // the enclosing sum. The public Variant descriptor wraps the sum once.
        let sum_handle = match sum_handle {
            crate::typing::RuntimeTypeRef::Base { pool, node } => {
                match vm.typing_registry.get_pool(pool).and_then(|loaded| loaded.bundle.types.get(node.0 as usize)) {
                    Some(entry) => match &entry.form {
                        telos_type_meta::type_node::TypeNode::ExactCase { enum_type, .. } => crate::typing::RuntimeTypeRef::Base { pool, node: *enum_type },
                        _ => sum_handle,
                    },
                    None => sum_handle,
                }
            }
            crate::typing::RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id) {
                Some(crate::typing::overlay::RuntimeOverlayTypeNode::ExactCase { enum_type, .. }) => *enum_type,
                _ => sum_handle,
            },
        };
        let rooted = vm.stack.len();
        let result = (|| -> PhResult<Value> {
            let sum_desc = crate::typing::descriptor_materialize::reify_runtime_type(vm, sum_handle)
                .map_err(|error| RuntimeError::Message(format!("runtime variant sum type cannot be reified exactly: {error:?}")))?;
            vm.stack.push(sum_desc);
            let sel_val = selector_value(vm, &variant_desc.semantic_id.selector)?;
            vm.stack.push(sel_val);
            let owner = universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor");
            Ok(construct_variant(vm, &owner, "Variant", vec![sum_desc, sel_val])?)
        })();
        vm.stack.truncate(rooted);
        return result;
    }
    let handle = crate::typing::reify::runtime_type_of_value(vm, value);
    crate::typing::descriptor_materialize::reify_runtime_type(vm, handle)
        .map_err(|error| RuntimeError::Message(format!("runtime value type cannot be reified exactly: {error:?}")).into())
}

/// Descriptor of a type in scope, including the active generic substitution.
///
/// Native activation retains the exact call-edge type environment, so this
/// reads T by stable generic-parameter identity and uses the same descriptor
/// reifier as metadata and value reflection.
#[telos_native_macros::primitive(TypeDescriptor, "reflect()", side = class)]
pub fn type_descriptor_reflect(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let handle = vm
        .current_native_generic_type(0)
        .ok_or_else(|| RuntimeError::Message("TypeDescriptor.reflect<T>() has no active reified binding for T".into()))?;
    crate::typing::descriptor_materialize::reify_runtime_type(vm, handle)
        .map_err(|error| RuntimeError::Message(format!("generic type T cannot be reified exactly: {error:?}")).into())
}

/// Structural hash of a type descriptor.
///
/// Descriptors are intrinsic data compared structurally by `Any#==`, so the
/// hash reuses the shared data structural-hash primitive behind `Object#hash`,
/// which digests the variant identity and every component hash. Equal
/// descriptors therefore hash equally (HASH-AGREE).
#[telos_native_macros::primitive(TypeDescriptor, "structuralHash")]
pub fn type_descriptor_hash(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    crate::primitive::object::object_hash(vm, receiver, args)
}

fn structural_value_eq(vm: &VM, left: Value, right: Value) -> bool {
    if left.value_eq(&right, &vm.heap) {
        return true;
    }
    if let (Some(left_variant), Some(right_variant)) = (vm.runtime_variant_of(left), vm.runtime_variant_of(right)) {
        if left_variant != right_variant {
            return false;
        }
        let Some(len) = vm.case_payload_len(left) else {
            return false;
        };
        if vm.case_payload_len(right) != Some(len) {
            return false;
        }
        return (0..len).all(|index| {
            let (Ok(lv), Ok(rv)) = (vm.case_payload_at(left, index), vm.case_payload_at(right, index)) else {
                return false;
            };
            structural_value_eq(vm, lv, rv)
        });
    }
    if let (Some(left_pack), Some(right_pack)) = (vm.product_seq_view(left), vm.product_seq_view(right)) {
        let lp = left_pack.positionals();
        let rp = right_pack.positionals();
        if lp.len() != rp.len() || left_pack.labeled_len() != right_pack.labeled_len() {
            return false;
        }
        if !lp.into_iter().zip(rp).all(|(l, r)| structural_value_eq(vm, l, r)) {
            return false;
        }
        let ll = left_pack.labeled_entries();
        let rl = right_pack.labeled_entries();
        return ll.into_iter().zip(rl).all(|((lk, lv), (rk, rv))| lk == rk && structural_value_eq(vm, lv, rv));
    }
    if let (Some(lo), Some(ro)) = (left.as_obj(), right.as_obj())
        && let (Some(ld), Some(rd)) = (vm.heap.as_data(lo), vm.heap.as_data(ro))
    {
        if ld.descriptor != rd.descriptor {
            return false;
        }
        let Some(layout) = vm.heap.product_layouts.get(ld.storage.layout_id()) else {
            return false;
        };
        return layout.components.iter().all(|component| {
            let (Ok(lv), Ok(rv)) = (
                ld.storage.load_component(layout, component.logical_index),
                rd.storage.load_component(layout, component.logical_index),
            ) else {
                return false;
            };
            structural_value_eq(vm, lv, rv)
        });
    }
    false
}

fn require_type_descriptor_case(vm: &VM, value: Value) -> PhResult<String> {
    let type_desc_owner = universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor");
    let Some(variant) = vm.runtime_variant_of(value) else {
        return Err(RuntimeError::Type {
            expected: "TypeDescriptor",
            found: value.type_name(),
        }
        .into());
    };
    let Some(desc) = vm.adt_registry.variant_descriptor(variant) else {
        return Err(RuntimeError::Type {
            expected: "TypeDescriptor",
            found: value.type_name(),
        }
        .into());
    };
    if desc.semantic_id.owner != type_desc_owner {
        return Err(RuntimeError::Type {
            expected: "TypeDescriptor",
            found: value.type_name(),
        }
        .into());
    }
    desc.semantic_id
        .selector
        .name()
        .map(str::to_owned)
        .ok_or_else(|| RuntimeError::Internal("TypeDescriptor variant has no name".into()).into())
}

const MAX_DESCRIPTOR_SUBTYPE_DEPTH: usize = 128;

fn is_callable_descriptor_subtype(vm: &mut VM, sub_sig: Value, sup_sig: Value, viewer: RuntimeAccessOrigin, depth: usize) -> PhResult<bool> {
    let sig_owner = universe_declaration(&["reflect", "type_descriptor"], "CallableSignature");
    let sub_const = data_component(vm, sub_sig, &sig_owner, "isConst")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| RuntimeError::Internal("CallableSignature.isConst is missing".into()))?;
    let sup_const = data_component(vm, sup_sig, &sig_owner, "isConst")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| RuntimeError::Internal("CallableSignature.isConst is missing".into()))?;
    if !sub_const && sup_const {
        return Ok(false);
    }
    let sub_generics_pack =
        data_component(vm, sub_sig, &sig_owner, "generics").ok_or_else(|| RuntimeError::Internal("CallableSignature.generics is missing".into()))?;
    let sup_generics_pack =
        data_component(vm, sup_sig, &sig_owner, "generics").ok_or_else(|| RuntimeError::Internal("CallableSignature.generics is missing".into()))?;
    let sub_generics = pack_positionals(vm, sub_generics_pack, "PositionalPack<GenericParameterDescriptor>")?;
    let sup_generics = pack_positionals(vm, sup_generics_pack, "PositionalPack<GenericParameterDescriptor>")?;
    if sub_generics.len() != sup_generics.len() {
        return Ok(false);
    }
    if !sub_generics.is_empty() && !structural_value_eq(vm, sub_generics_pack, sup_generics_pack) {
        return Ok(false);
    }
    let sub_params = pack_positionals(
        vm,
        data_component(vm, sub_sig, &sig_owner, "parameters").ok_or_else(|| RuntimeError::Internal("CallableSignature.parameters is missing".into()))?,
        "PositionalPack<ParameterDescriptor>",
    )?;
    let sup_params = pack_positionals(
        vm,
        data_component(vm, sup_sig, &sig_owner, "parameters").ok_or_else(|| RuntimeError::Internal("CallableSignature.parameters is missing".into()))?,
        "PositionalPack<ParameterDescriptor>",
    )?;
    if sub_params.len() != sup_params.len() {
        return Ok(false);
    }
    for (sp, rp) in sub_params.into_iter().zip(sup_params) {
        let s_case = variant_name(vm, sp).ok_or_else(|| RuntimeError::Internal("invalid ParameterDescriptor".into()))?;
        let r_case = variant_name(vm, rp).ok_or_else(|| RuntimeError::Internal("invalid ParameterDescriptor".into()))?;
        match (s_case.as_str(), r_case.as_str()) {
            ("Positional", "Positional") | ("Assigned", "Assigned") => {
                let st = vm.case_payload_at(sp, 0)?;
                let rt = vm.case_payload_at(rp, 0)?;
                if !is_descriptor_subtype(vm, rt, st, viewer, depth + 1)? {
                    return Ok(false);
                }
            }
            ("Labeled", "Labeled") => {
                let sl = vm.case_payload_at(sp, 0)?;
                let st = vm.case_payload_at(sp, 1)?;
                let rl = vm.case_payload_at(rp, 0)?;
                let rt = vm.case_payload_at(rp, 1)?;
                if sl != rl || !is_descriptor_subtype(vm, rt, st, viewer, depth + 1)? {
                    return Ok(false);
                }
            }
            ("Rest", "Rest") => {
                let sk = vm.case_payload_at(sp, 0)?;
                let sc = vm.case_payload_at(sp, 1)?;
                let rk = vm.case_payload_at(rp, 0)?;
                let rc = vm.case_payload_at(rp, 1)?;
                if variant_name(vm, sk) != variant_name(vm, rk) {
                    return Ok(false);
                }
                match (variant_name(vm, sc).as_deref(), variant_name(vm, rc).as_deref()) {
                    (Some("Unconstrained"), _) => {}
                    (_, Some("Unconstrained")) => return Ok(false),
                    (Some("Element"), Some("Element")) | (Some("Lane"), Some("Lane")) => {
                        let st = vm.case_payload_at(sc, 0)?;
                        let rt = vm.case_payload_at(rc, 0)?;
                        if !is_descriptor_subtype(vm, rt, st, viewer, depth + 1)? {
                            return Ok(false);
                        }
                    }
                    _ => return Ok(false),
                }
            }
            _ => return Ok(false),
        }
    }
    let sub_result = data_component(vm, sub_sig, &sig_owner, "result").ok_or_else(|| RuntimeError::Internal("CallableSignature.result is missing".into()))?;
    let sup_result = data_component(vm, sup_sig, &sig_owner, "result").ok_or_else(|| RuntimeError::Internal("CallableSignature.result is missing".into()))?;
    is_descriptor_subtype(vm, sub_result, sup_result, viewer, depth + 1)
}

fn is_surface_descriptor_subtype(vm: &mut VM, cand_surf: Value, req_surf: Value, viewer: RuntimeAccessOrigin, depth: usize) -> PhResult<bool> {
    let rooted = vm.stack.len();
    vm.stack.push(cand_surf);
    vm.stack.push(req_surf);
    let result = (|| -> PhResult<bool> {
        let (cand_entries, cand_rest) = surface_entries(vm, &cand_surf)?;
        let (req_entries, req_rest) = surface_entries(vm, &req_surf)?;
        if !cand_rest.is_empty() || !req_rest.is_empty() {
            let (Ok(left), Ok(right)) = (
                crate::typing::descriptor_project::surface(vm, cand_surf, depth + 1),
                crate::typing::descriptor_project::surface(vm, req_surf, depth + 1),
            ) else {
                return Ok(false);
            };
            return Ok(crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right).unwrap_or(false));
        }
        let entry_owner = routes_declaration("SurfaceEntry");
        let route_owner = routes_declaration("RouteDescriptor");

        for req_entry in req_entries {
            let sel_val =
                data_component(vm, req_entry, &entry_owner, "selector").ok_or_else(|| RuntimeError::Internal("SurfaceEntry.selector is missing".into()))?;
            let selector = vm
                .decode_selector_value(sel_val)
                .ok_or_else(|| RuntimeError::Internal("SurfaceEntry.selector is not a Selector".into()))?;
            let req_presence = data_component(vm, req_entry, &entry_owner, "presence").and_then(|v| variant_name(vm, v));
            let Some(cand_entry) = find_exact_entry(vm, &cand_entries, &selector) else {
                if req_presence.as_deref() == Some("Required") {
                    return Ok(false);
                }
                continue;
            };
            let cand_presence = data_component(vm, cand_entry, &entry_owner, "presence").and_then(|v| variant_name(vm, v));
            if cand_presence.as_deref() == Some("Optional") && req_presence.as_deref() == Some("Required") {
                return Ok(false);
            }
            let req_final = data_component(vm, req_entry, &entry_owner, "isFinal")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let cand_final = data_component(vm, cand_entry, &entry_owner, "isFinal")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if req_final && !cand_final {
                return Ok(false);
            }
            let req_routes = pack_positionals(
                vm,
                data_component(vm, req_entry, &entry_owner, "routes").ok_or_else(|| RuntimeError::Internal("SurfaceEntry.routes is missing".into()))?,
                "PositionalPack<RouteDescriptor>",
            )?;
            let cand_routes = pack_positionals(
                vm,
                data_component(vm, cand_entry, &entry_owner, "routes").ok_or_else(|| RuntimeError::Internal("SurfaceEntry.routes is missing".into()))?,
                "PositionalPack<RouteDescriptor>",
            )?;
            for req_route in req_routes {
                let req_sig = data_component(vm, req_route, &route_owner, "signature")
                    .ok_or_else(|| RuntimeError::Internal("RouteDescriptor.signature is missing".into()))?;
                let mut covered = false;
                for &cand_route in &cand_routes {
                    let cand_sig = data_component(vm, cand_route, &route_owner, "signature")
                        .ok_or_else(|| RuntimeError::Internal("RouteDescriptor.signature is missing".into()))?;
                    if is_callable_descriptor_subtype(vm, cand_sig, req_sig, viewer, depth + 1)? {
                        covered = true;
                        break;
                    }
                }
                if !covered {
                    return Ok(false);
                }
            }
        }

        Ok(true)
    })();
    vm.stack.truncate(rooted);
    result
}

fn is_descriptor_subtype(vm: &mut VM, sub_desc: Value, sup_desc: Value, viewer: RuntimeAccessOrigin, depth: usize) -> PhResult<bool> {
    if depth > MAX_DESCRIPTOR_SUBTYPE_DEPTH {
        return Err(RuntimeError::Message("TypeDescriptor#isSubtype(of:viewedFrom:) recursion limit exceeded".into()).into());
    }
    let sub_case = require_type_descriptor_case(vm, sub_desc)?;
    let sup_case = require_type_descriptor_case(vm, sup_desc)?;
    if sub_case == "Bottom" || sup_case == "Top" {
        return Ok(true);
    }

    if sup_case == "Surface" || sup_case == "Generated" {
        let req_surf = if sup_case == "Surface" {
            vm.case_payload_at(sup_desc, 0)?
        } else {
            vm.case_payload_at(sup_desc, 1)?
        };
        let rooted = vm.stack.len();
        vm.stack.push(req_surf);
        let res = (|| -> PhResult<bool> {
            let cand_surf = type_descriptor_surface_for_origin(vm, sub_desc, viewer)?;
            is_surface_descriptor_subtype(vm, cand_surf, req_surf, viewer, depth + 1)
        })();
        vm.stack.truncate(rooted);
        return res;
    }

    if sub_case == "Surface" || sub_case == "Generated" {
        if sup_case == "Union" {
            let members = pack_positionals(vm, vm.case_payload_at(sup_desc, 0)?, "PositionalPack<TypeDescriptor>")?;
            for member in members {
                if is_descriptor_subtype(vm, sub_desc, member, viewer, depth + 1)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        if sup_case == "Intersection" {
            let members = pack_positionals(vm, vm.case_payload_at(sup_desc, 0)?, "PositionalPack<TypeDescriptor>")?;
            for member in members {
                if !is_descriptor_subtype(vm, sub_desc, member, viewer, depth + 1)? {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        return Ok(false);
    }

    if let (Ok(left), Ok(right)) = (
        crate::typing::descriptor_project::project_type_descriptor(vm, sub_desc),
        crate::typing::descriptor_project::project_type_descriptor(vm, sup_desc),
    ) {
        if let Some(outcome) = crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right) {
            return Ok(outcome);
        }
        return Ok(crate::typing::inspect::subtype(
            &vm.runtime_typing_context,
            &vm.typing_registry,
            &vm.heap,
            left,
            right,
        ));
    }

    if sub_case == "Union" {
        let members = pack_positionals(vm, vm.case_payload_at(sub_desc, 0)?, "PositionalPack<TypeDescriptor>")?;
        for member in members {
            if !is_descriptor_subtype(vm, member, sup_desc, viewer, depth + 1)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    if sup_case == "Union" {
        let members = pack_positionals(vm, vm.case_payload_at(sup_desc, 0)?, "PositionalPack<TypeDescriptor>")?;
        for member in members {
            if is_descriptor_subtype(vm, sub_desc, member, viewer, depth + 1)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if sub_case == "Intersection" {
        let members = pack_positionals(vm, vm.case_payload_at(sub_desc, 0)?, "PositionalPack<TypeDescriptor>")?;
        for member in members {
            if is_descriptor_subtype(vm, member, sup_desc, viewer, depth + 1)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if sup_case == "Intersection" {
        let members = pack_positionals(vm, vm.case_payload_at(sup_desc, 0)?, "PositionalPack<TypeDescriptor>")?;
        for member in members {
            if !is_descriptor_subtype(vm, sub_desc, member, viewer, depth + 1)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }

    match (sub_case.as_str(), sup_case.as_str()) {
        ("Callable", "Callable") => {
            let sub_sig = vm.case_payload_at(sub_desc, 0)?;
            let sup_sig = vm.case_payload_at(sup_desc, 0)?;
            is_callable_descriptor_subtype(vm, sub_sig, sup_sig, viewer, depth + 1)
        }
        ("Routes", "Callable") => {
            let sub_arms = pack_positionals(vm, vm.case_payload_at(sub_desc, 0)?, "PositionalPack<CallableSignature>")?;
            let sup_sig = vm.case_payload_at(sup_desc, 0)?;
            for sub_sig in sub_arms {
                if is_callable_descriptor_subtype(vm, sub_sig, sup_sig, viewer, depth + 1)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        ("Callable", "Routes") => {
            let sub_sig = vm.case_payload_at(sub_desc, 0)?;
            let sup_arms = pack_positionals(vm, vm.case_payload_at(sup_desc, 0)?, "PositionalPack<CallableSignature>")?;
            for sup_sig in sup_arms {
                if !is_callable_descriptor_subtype(vm, sub_sig, sup_sig, viewer, depth + 1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        ("Routes", "Routes") => {
            let sub_arms = pack_positionals(vm, vm.case_payload_at(sub_desc, 0)?, "PositionalPack<CallableSignature>")?;
            let sup_arms = pack_positionals(vm, vm.case_payload_at(sup_desc, 0)?, "PositionalPack<CallableSignature>")?;
            for sup_sig in sup_arms {
                let mut covered = false;
                for &sub_sig in &sub_arms {
                    if is_callable_descriptor_subtype(vm, sub_sig, sup_sig, viewer, depth + 1)? {
                        covered = true;
                        break;
                    }
                }
                if !covered {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        ("Tuple", "Tuple") => {
            let Ok(sub_ty) = crate::typing::descriptor_project::project_type_descriptor(vm, sub_desc) else {
                return Ok(false);
            };
            let Ok(sup_ty) = crate::typing::descriptor_project::project_type_descriptor(vm, sup_desc) else {
                return Ok(false);
            };
            Ok(crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, sub_ty, sup_ty).unwrap_or(false))
        }
        ("Meta", "Meta") => {
            let sub_inner = vm.case_payload_at(sub_desc, 0)?;
            let sup_inner = vm.case_payload_at(sup_desc, 0)?;
            is_descriptor_subtype(vm, sub_inner, sup_inner, viewer, depth + 1)
        }
        ("Variant", "Variant") => {
            let sub_sum = vm.case_payload_at(sub_desc, 0)?;
            let sup_sum = vm.case_payload_at(sup_desc, 0)?;
            let sub_sel = vm.case_payload_at(sub_desc, 1)?;
            let sup_sel = vm.case_payload_at(sup_desc, 1)?;
            Ok(structural_value_eq(vm, sub_sel, sup_sel) && is_descriptor_subtype(vm, sub_sum, sup_sum, viewer, depth + 1)?)
        }
        ("Variant", _) => {
            let sub_sum = vm.case_payload_at(sub_desc, 0)?;
            is_descriptor_subtype(vm, sub_sum, sup_desc, viewer, depth + 1)
        }
        ("Applied", "Applied") | ("Existential", "Existential") => {
            let sub_head = vm.case_payload_at(sub_desc, 0)?;
            let sup_head = vm.case_payload_at(sup_desc, 0)?;
            let sub_args = pack_positionals(vm, vm.case_payload_at(sub_desc, 1)?, "PositionalPack<TypeDescriptor>")?;
            let sup_args = pack_positionals(vm, vm.case_payload_at(sup_desc, 1)?, "PositionalPack<TypeDescriptor>")?;
            if structural_value_eq(vm, sub_head, sup_head) && sub_args.len() == sup_args.len() {
                let ctor_owner = universe_declaration(&["reflect", "type_descriptor"], "TypeConstructor");
                let param_owner = universe_declaration(&["reflect", "type_descriptor"], "TypeParameterDescriptor");
                let params = pack_positionals(
                    vm,
                    data_component(vm, sub_head, &ctor_owner, "parameters")
                        .ok_or_else(|| RuntimeError::Internal("TypeConstructor.parameters is missing".into()))?,
                    "PositionalPack<TypeParameterDescriptor>",
                )?;
                for (index, (sub_arg, sup_arg)) in sub_args.into_iter().zip(sup_args).enumerate() {
                    let variance = params
                        .get(index)
                        .and_then(|param| data_component(vm, *param, &param_owner, "variance"))
                        .and_then(|v| variant_name(vm, v));
                    let ok = match variance.as_deref() {
                        Some("Covariant") => is_descriptor_subtype(vm, sub_arg, sup_arg, viewer, depth + 1)?,
                        Some("Contravariant") => is_descriptor_subtype(vm, sup_arg, sub_arg, viewer, depth + 1)?,
                        _ => is_descriptor_subtype(vm, sub_arg, sup_arg, viewer, depth + 1)? && is_descriptor_subtype(vm, sup_arg, sub_arg, viewer, depth + 1)?,
                    };
                    if !ok {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            if sup_args.is_empty()
                && let (Some(sub_class), Some(sup_class)) = (type_constructor_class(vm, sub_head), type_constructor_class(vm, sup_head))
            {
                return Ok(class_in_ancestry(vm, sub_class, sup_class));
            }
            Ok(false)
        }
        _ => Ok(structural_value_eq(vm, sub_desc, sup_desc)),
    }
}

/// Viewer-relative subtype relation through the public surface.
#[telos_native_macros::primitive(TypeDescriptor, "isSubtype(of,viewedFrom)")]
pub fn type_descriptor_is_subtype(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if args.len() != 2 {
        return Err(RuntimeError::Arity {
            signature: "TypeDescriptor#isSubtype(of:viewedFrom:)",
            expected: 2,
            found: args.len(),
        }
        .into());
    }
    let other = args[0];
    let viewer = viewer_origin_from_arg(vm, args[1])?;
    let outcome = is_descriptor_subtype(vm, *receiver, other, viewer, 0)?;
    Ok(Value::bool(outcome))
}

// ---------------------------------------------------------------------------
// DynamicMethod, DynamicRoute
// ---------------------------------------------------------------------------

/// Exact selector represented by this frozen route.
#[telos_native_macros::primitive(DynamicRoute, "selector")]
pub fn dynamic_route_selector(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(route_snapshot(vm, receiver)?.selector)
}

/// Canonical semantic route contract represented by the snapshot.
///
/// Raises while the snapshot was acquired without a reified descriptor.
#[telos_native_macros::primitive(DynamicRoute, "descriptor")]
pub fn dynamic_route_descriptor(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (descriptor, methods) = {
        let snapshot = route_snapshot(vm, receiver)?;
        (snapshot.descriptor, snapshot.methods.to_vec())
    };
    match descriptor {
        Some(descriptor) => Ok(descriptor),
        None => reify_route_set_descriptor(vm, &methods),
    }
}

/// Declaration route captured with this executable method handle.
#[telos_native_macros::primitive(DynamicMethod, "route", types = "() -> DispatchRoute", effects = pure)]
pub fn dynamic_method_route(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (_, route) = dynamic_method_parts_checked(vm, receiver)?;
    Ok(route)
}

/// Behavior that declares the exact implementation behind this handle.
#[telos_native_macros::primitive(DynamicMethod, "holder", types = "() -> TypeDescriptor", effects = pure)]
pub fn dynamic_method_holder(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (method, _) = dynamic_method_parts_checked(vm, receiver)?;
    reify_method_holder(vm, method)
}

/// Source declaration signature of the exact implementation behind this handle.
#[telos_native_macros::primitive(DynamicMethod, "signature", types = "() -> Unknown", effects = pure)]
pub fn dynamic_method_signature(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (method, _) = dynamic_method_parts_checked(vm, receiver)?;
    let receiver_type = dynamic_method_receiver_type_checked(vm, receiver)?;
    reify_method_signature_for_receiver(vm, method, receiver_type)
}

/// Whether the exact arm behind this handle is guarded per receiver type.
#[telos_native_macros::primitive(DynamicMethod, "isConditional", types = "() -> Bool", effects = pure)]
pub fn dynamic_method_is_conditional(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (method, _) = dynamic_method_parts_checked(vm, receiver)?;
    Ok(Value::bool(vm.typing_registry.method_is_conditional(method)))
}

/// Typed attribute query for the declaration behind this handle.
#[telos_native_macros::primitive(DynamicMethod, "attributes()", types = "<T>() -> Unknown", effects = pure)]
pub fn dynamic_method_attributes(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (method, _) = dynamic_method_parts_checked(vm, receiver)?;
    reflected_method_attributes_typed(vm, method)
}

/// Fix and check the exact acquired implementation under the Message's G.
fn captured_generic_environment_with_receiver(
    vm: &mut VM,
    method: ObjRef,
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
    message: Value,
    selector: &Selector,
    arguments: &[Value],
    origin: RuntimeAccessOrigin,
) -> PhResult<crate::typing::RuntimeTypeEnvironmentId> {
    const CONTEXT: &str = "DynamicMethod#invoke(_:on:)";
    vm.ensure_method_semantics(method)?;
    let fixed = vm.message_fixed_generics(message)?;
    let generics = fix_route_generics_with_receiver(vm, &[method], fixed, receiver_type, selector, arguments, CONTEXT)?;
    let environment = route_arm_environment_with_receiver(vm, &[method], method, &generics, receiver_type, CONTEXT)?;
    let arm = checked_route_arm_as(vm, method, environment, selector, arguments, CONTEXT, origin)?
        .ok_or_else(|| RuntimeError::Message("DynamicMethod captured arm does not admit the Message argument values".into()))?;
    Ok(arm.environment)
}

/// Route generic arguments fixed before any arm is selected.
///
/// `candidates` is the whole arm set of one route (or one exact method). The
/// arms share a uniform binder, so the returned arguments are the call's single
/// `G`, aligned with the canonical binder. An empty slice is monomorphic.
pub(crate) fn fix_route_generics(
    vm: &mut VM,
    candidates: &[ObjRef],
    supplied: Option<Vec<crate::typing::RuntimeTypeRef>>,
    selector: &Selector,
    arguments: &[Value],
    context: &str,
) -> PhResult<Box<[crate::typing::RuntimeTypeRef]>> {
    fix_route_generics_with_evidence(vm, candidates, supplied, selector, arguments, None, context)
}

pub(crate) fn fix_route_generics_with_receiver(
    vm: &mut VM,
    candidates: &[ObjRef],
    supplied: Option<Vec<crate::typing::RuntimeTypeRef>>,
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
    selector: &Selector,
    arguments: &[Value],
    context: &str,
) -> PhResult<Box<[crate::typing::RuntimeTypeRef]>> {
    if let (Some(recv_ty), Some(&first)) = (receiver_type, candidates.first()) {
        if let Ok(spec) = crate::typing::runtime_conformance::specialize_callable_environment(vm, first, Some(recv_ty), &[], false, context)
            && !spec.type_env.is_empty()
        {
            return fix_route_generics_with_evidence(vm, candidates, supplied, selector, arguments, Some(spec.type_environment), context);
        }
    }
    fix_route_generics_with_evidence(vm, candidates, supplied, selector, arguments, None, context)
}

pub(crate) fn fix_route_generics_with_evidence(
    vm: &mut VM,
    candidates: &[ObjRef],
    supplied: Option<Vec<crate::typing::RuntimeTypeRef>>,
    selector: &Selector,
    arguments: &[Value],
    certified_environment: Option<crate::typing::RuntimeTypeEnvironmentId>,
    context: &str,
) -> PhResult<Box<[crate::typing::RuntimeTypeRef]>> {
    for &candidate in candidates {
        vm.ensure_method_semantics(candidate)?;
    }
    let binder = candidate_binder(vm, candidates)?;
    if binder.signature.is_none() {
        if supplied.as_ref().is_some_and(|arguments| !arguments.is_empty()) {
            return Err(RuntimeError::Message(format!("{context}: monomorphic method received type arguments")).into());
        }
        return Ok(Box::default());
    }
    let actuals = if supplied.is_none() {
        arguments
            .iter()
            .map(|argument| crate::typing::reify::runtime_type_of_value(vm, *argument))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    match solve_route_generics(vm, candidates, binder, supplied, selector, &actuals, certified_environment, context)? {
        GenericPhase::Fixed(generics) => Ok(generics),
        GenericPhase::Instantiation(failure) => {
            Err(RuntimeError::Message(format!("{context}: supplied type arguments do not instantiate the route: {failure:?}")).into())
        }
        GenericPhase::Inference(failure) => {
            Err(RuntimeError::Message(format!("{context}: generic arguments cannot be inferred for the route: {failure:?}")).into())
        }
    }
}

/// One selected arm instantiated under the route's already-fixed `G`.
pub(crate) struct InstantiatedArm {
    /// Environment binding the arm's own callable-owned binder to `G`.
    pub(crate) environment: crate::typing::RuntimeTypeEnvironmentId,
    /// Instantiated parameter types by physical selector slot; `None` for a
    /// rest lane or an unpublished slot, which ordinary entry still checks.
    pub(crate) argument_types: Box<[Option<crate::typing::RuntimeTypeRef>]>,
    /// Instantiated declared result (`Arm::Result`), when published.
    pub(crate) result_type: Option<crate::typing::RuntimeTypeRef>,
}

/// Resolve the arm's own binder under a route-wide fixed G.
pub(crate) fn route_arm_environment(
    vm: &mut VM,
    candidates: &[ObjRef],
    arm: ObjRef,
    generics: &[crate::typing::RuntimeTypeRef],
    context: &str,
) -> PhResult<crate::typing::RuntimeTypeEnvironmentId> {
    route_arm_environment_with_receiver(vm, candidates, arm, generics, None, context)
}

pub(crate) fn route_arm_environment_with_receiver(
    vm: &mut VM,
    candidates: &[ObjRef],
    arm: ObjRef,
    generics: &[crate::typing::RuntimeTypeRef],
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
    context: &str,
) -> PhResult<crate::typing::RuntimeTypeEnvironmentId> {
    let receiver_type = proxy_stub_receiver_type(vm, arm).or(receiver_type);
    // An arm reached during its declaring module's initializer may not have
    // its callable metadata bound yet; its templates come from that metadata.
    vm.ensure_method_semantics(arm)?;
    let binder = candidate_binder(vm, candidates)?;
    let position = candidates
        .iter()
        .position(|candidate| *candidate == arm)
        .ok_or_else(|| RuntimeError::Internal(format!("{context}: selected arm is not a route candidate")))?;
    if binder.signature.is_none() {
        if !generics.is_empty() {
            return Err(RuntimeError::Message(format!("{context}: monomorphic arm cannot accept fixed type arguments")).into());
        }
        return crate::typing::runtime_conformance::specialize_callable_environment(vm, arm, receiver_type, &[], false, context)
            .map(|spec| spec.type_environment);
    }
    let parameters = binder.arm_binders.get(position).cloned().unwrap_or_default();
    if parameters.len() != generics.len() {
        return Err(RuntimeError::Message(format!("{context}: fixed type arguments do not match the selected arm binder")).into());
    }
    let spec = crate::typing::runtime_conformance::specialize_callable_environment(vm, arm, receiver_type, &[], false, context)?;
    let mut combined = spec.type_env;
    for (param, &ty) in parameters.into_iter().zip(generics.iter()) {
        combined = combined
            .with_binding_checked(param, ty)
            .ok_or_else(|| RuntimeError::Message(format!("{context}: fixed generic type argument conflicts with receiver owner specialization")))?;
    }
    Ok(vm.runtime_type_environments.intern(combined))
}

/// The result-only publication dependency must not depend on physical
/// argument projection (a replacement may not have been installed yet).
pub(crate) fn instantiate_route_arm_result_with_environment(
    vm: &mut VM,
    arm: ObjRef,
    environment_id: crate::typing::RuntimeTypeEnvironmentId,
    context: &str,
) -> PhResult<Option<crate::typing::RuntimeTypeRef>> {
    let environment = vm
        .runtime_type_environments
        .get(environment_id)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal(format!("{context}: missing result environment")))?;
    let result_template = route_arm_result_template(vm, arm);
    Ok(result_template.and_then(|template| {
        crate::typing::instantiate_type_recipe(
            crate::typing::RuntimeTypeRecipe::Template(template),
            &environment,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
    }))
}

pub(crate) fn instantiate_route_arm_result(
    vm: &mut VM,
    arm: ObjRef,
    generics: &[crate::typing::RuntimeTypeRef],
    context: &str,
) -> PhResult<Option<crate::typing::RuntimeTypeRef>> {
    let environment = route_arm_environment(vm, &[arm], arm, generics, context)?;
    instantiate_route_arm_result_with_environment(vm, arm, environment, context)
}

/// Declared contract of one route arm under fixed `generics`, without any
/// argument values.
///
/// Returns the instantiated parameter types by selector slot (`None` for a
/// rest lane or an unpublished slot) and the instantiated declared result
/// (`None` when unpublished). Unlike [`instantiate_route_arm`] it checks no
/// evaluated argument, so it describes arms that were not selected.
#[allow(dead_code)]
pub(crate) fn instantiate_route_arm_contract(
    vm: &mut VM,
    candidates: &[ObjRef],
    arm: ObjRef,
    generics: &[crate::typing::RuntimeTypeRef],
    selector: &Selector,
    arity: usize,
    context: &str,
) -> PhResult<(Box<[Option<crate::typing::RuntimeTypeRef>]>, Option<crate::typing::RuntimeTypeRef>)> {
    instantiate_route_arm_contract_with_receiver(vm, candidates, arm, generics, None, selector, arity, context)
}

pub(crate) fn instantiate_route_arm_contract_with_receiver(
    vm: &mut VM,
    candidates: &[ObjRef],
    arm: ObjRef,
    generics: &[crate::typing::RuntimeTypeRef],
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
    selector: &Selector,
    arity: usize,
    context: &str,
) -> PhResult<(Box<[Option<crate::typing::RuntimeTypeRef>]>, Option<crate::typing::RuntimeTypeRef>)> {
    if let Some(arms) = vm.structural_proxy_stub_arms(arm, selector)? {
        if !generics.is_empty() {
            return Err(RuntimeError::NotAllowed("structural proxy route has no reified generic binder".into()).into());
        }
        let (lanes, result) = vm.structural_proxy_site_contract(selector, &arms, arity)?;
        return Ok((lanes.into_iter().map(Some).collect(), Some(result)));
    }
    let environment_id = route_arm_environment_with_receiver(vm, candidates, arm, generics, receiver_type, context)?;
    let environment = vm
        .runtime_type_environments
        .get(environment_id)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal(format!("{context}: missing arm contract environment")))?;
    let contract = argument_contract(vm, arm, &environment, selector, arity, false)?
        .ok_or_else(|| RuntimeError::Message(format!("{context}: declared arm does not match the exact selector")))?;
    let argument_types = project_argument_slots(vm, &contract, selector);
    let result_template = route_arm_result_template(vm, arm);
    let result_type = result_template.and_then(|template| {
        crate::typing::instantiate_type_recipe(
            crate::typing::RuntimeTypeRecipe::Template(template),
            &environment,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
    });
    Ok((argument_types.into_boxed_slice(), result_type))
}

/// The route generic arguments `G` already fixed in `environment` for one of
/// `candidates`.
///
/// A statically bound generic send materializes its callee's binder in the
/// environment it hands to the activated method. When every parameter of one
/// candidate arm's binder is bound there, those bindings are the caller's
/// fixed `G` in binder order (INT-G-PRESERVED). `None` means the environment
/// fixes no complete binder, so `G` must still be inferred.
pub(crate) fn fixed_route_generics_in_environment(
    vm: &VM,
    candidates: &[ObjRef],
    environment: crate::typing::RuntimeTypeEnvironmentId,
) -> Option<Vec<crate::typing::RuntimeTypeRef>> {
    let binder = candidate_binder(vm, candidates).ok()?;
    binder.signature?;
    let environment = vm.runtime_type_environments.get(environment)?;
    binder.arm_binders.iter().find_map(|parameters| {
        if parameters.is_empty() {
            return None;
        }
        parameters.iter().map(|parameter| environment.get(parameter)).collect::<Option<Vec<_>>>()
    })
}

/// Checked erased invocation of the exact implementation behind this handle.
///
/// This is an exact-entry operation: selector validation, holder validation and
/// typed-arm admission are checks only. No lookup or sibling-arm selection is
/// performed after the DynamicMethod has been acquired.
#[telos_native_macros::primitive(DynamicMethod, "invoke(_,on)", types = "<TSel, A, R>(Message<TSel, A, R>, on: Any) -> R where TSel <: Selector, A <: (*: Any, **: Any)", effects = [reflection])]
pub fn dynamic_method_invoke(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if args.len() != 2 {
        return Err(RuntimeError::Arity {
            signature: "DynamicMethod#invoke(_:on:)",
            expected: 2,
            found: args.len(),
        }
        .into());
    }
    let (method, declaration_route, acquired_selector, acquired_authority, captured_receiver_type) =
        match &route_object(vm, receiver, "DynamicMethod", vm.universe.classes.dynamic_method_class)
            .map_err(crate::error::VmDriveError::classify)?
            .payload
        {
            RouteReflectionPayload::DynamicMethod {
                method,
                route,
                selector,
                authority,
                receiver_type,
            } => (*method, *route, *selector, *authority, *receiver_type),
            _ => return Err(RuntimeError::Internal("DynamicMethod has no acquisition payload".into()).into()),
        };
    let message = args[0];
    let target = args[1];
    let (selector_symbol, physical_arguments) = vm.message_physical_invocation(message)?;
    if selector_symbol != acquired_selector {
        return Err(RuntimeError::Message("message selector is outside the acquired exact Method scope".into()).into());
    }
    vm.authorize_method_access_as(method, acquired_authority.0, acquired_authority.1)?;

    let target_ty = crate::typing::runtime_conformance::value_receiver_runtime_type(vm, target);
    if let Some(expected_holder) = captured_receiver_type
        && crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, target_ty, expected_holder) != Some(true)
    {
        return Err(RuntimeError::Message("DynamicMethod receiver does not satisfy the captured holder bound".into()).into());
    }
    if !vm.method_receiver_nominally_compatible(method, target) {
        return Err(RuntimeError::Message("DynamicMethod receiver does not satisfy the captured holder bound".into()).into());
    }

    let expected_result = vm.message_runtime_type_arguments(message)?.map(|(_, _, result)| result);
    let selector = Selector::decode(vm.resolve_symbol(selector_symbol));
    let route_accepts = exact_route_selector(vm, declaration_route)
        .map(|exact| exact == selector)
        .or_else(|| rest_route_accepts(vm, declaration_route, &selector))
        .unwrap_or(false);
    if !route_accepts {
        return Err(RuntimeError::Message(format!(
            "DynamicMethod declaration route does not accept message selector {}",
            selector.encode()
        ))
        .into());
    }
    // Argument admission and activation must use the same authority. Public
    // methods do not lend their acquisition viewer to an unrelated invoker.
    let authority = if vm.heap.method(method).visibility == crate::method::MemberVisibility::Public {
        vm.current_native_caller_authority()
    } else {
        acquired_authority
    };
    let specialization_receiver = proxy_stub_receiver_type(vm, method).unwrap_or(target_ty);
    let type_environment =
        captured_generic_environment_with_receiver(vm, method, Some(specialization_receiver), message, &selector, &physical_arguments, authority.1)
            .map_err(crate::error::VmDriveError::classify)?;
    let conformance_environment = crate::typing::runtime_conformance::resolve_runtime_conformance_environment(
        vm,
        method,
        Some(target),
        type_environment,
        crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        "DynamicMethod#invoke(_:on:)",
    )
    .map_err(crate::error::VmDriveError::classify)?;

    let viewer_module = vm.current_viewer_module();
    let result = vm.invoke_captured_method_with_selector_as(
        method,
        target,
        selector_symbol,
        &physical_arguments,
        type_environment,
        conformance_environment,
        authority,
    )?;

    if let Some(expected) = expected_result {
        return Ok(vm.check_result_boundary(selector_symbol, result, expected, viewer_module, "DynamicMethod result validation")?);
    }
    Ok(result)
}

// ---------------------------------------------------------------------------
// Method declaration reflection
// ---------------------------------------------------------------------------

/// Exact declaration route of a reified method, preserving rest provenance.
#[telos_native_macros::primitive(Method, "declarationRoute")]
pub fn method_declaration_route(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method = crate::primitive::expect_method(vm, receiver)?;
    dispatch_route_for_method(vm, method)
}

/// Implementation classification of a reified method as `ImplementationKind`.
#[telos_native_macros::primitive(Method, "kind")]
pub fn method_kind(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method = crate::primitive::expect_method(vm, receiver)?;
    implementation_kind_value(vm, method)
}

/// Implementation classification of the exact arm represented by this handle.
#[telos_native_macros::primitive(DynamicMethod, "kind", types = "() -> ImplementationKind", effects = pure)]
pub fn dynamic_method_kind(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (method, _) = dynamic_method_parts_checked(vm, receiver)?;
    implementation_kind_value(vm, method)
}

/// Whether a reified method is final.
#[telos_native_macros::primitive(Method, "isFinal")]
pub fn method_is_final(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method = crate::primitive::expect_method(vm, receiver)?;
    Ok(Value::bool(reflected_method_is_final(vm, method)?))
}

/// Whether a reified method is declared constant.
#[telos_native_macros::primitive(Method, "isConst")]
pub fn method_is_const(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method = crate::primitive::expect_method(vm, receiver)?;
    Ok(Value::bool(reflected_method_is_const(vm, method)?))
}

/// Source declaration signature of a reified method.
#[telos_native_macros::primitive(Method, "signature")]
pub fn method_signature(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method = crate::primitive::expect_method(vm, receiver)?;
    reify_method_signature(vm, method)
}

/// Typed attribute query for a reified method declaration.
#[telos_native_macros::primitive(Method, "attributes()", types = "<T>() -> Unknown", effects = pure)]
pub fn method_attributes(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method = crate::primitive::expect_method(vm, receiver)?;
    reflected_method_attributes_typed(vm, method)
}

fn method_raw_attributes(vm: &VM, method: ObjRef) -> Vec<Value> {
    let leaf = inherited_alias_leaf(vm, method).unwrap_or(method);
    let direct = vm.heap.method(leaf).attributes.clone();
    if !direct.is_empty() {
        return direct;
    }
    if let Some(holder) = vm.heap.method(leaf).holder {
        let selector_sym = vm.heap.method(leaf).signature.selector;
        if let Some(stored) = vm.heap.class(holder).storage_member_attributes.get(&selector_sym) {
            return stored.clone();
        }
    }
    direct
}

fn method_callable_reflection_apps(vm: &VM, method: ObjRef) -> Box<[crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec]> {
    let leaf = inherited_alias_leaf(vm, method).unwrap_or(method);
    let Some(callable_ref) = vm.typing_registry.method_semantics.get(leaf) else {
        return Box::from([]);
    };
    reflection_apps_for_callable_ref(vm, callable_ref)
}

fn reflection_apps_for_callable_ref(
    vm: &VM,
    callable_ref: crate::typing::side_table::RuntimeCallableRef,
) -> Box<[crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec]> {
    let Some(loaded) = vm.typing_registry.get_pool(callable_ref.pool) else {
        return Box::from([]);
    };
    let Some(record) = loaded.bundle.callables.get(callable_ref.record.0 as usize) else {
        return Box::from([]);
    };
    let stable = &record.callable;
    let owner_decl = match &stable.owner {
        telos_type_meta::identity::StableCallableOwnerRef::Declaration(d) => d,
        telos_type_meta::identity::StableCallableOwnerRef::Variant(v) => &v.owner,
        telos_type_meta::identity::StableCallableOwnerRef::Conformance(_) => return Box::from([]),
    };
    let [decl_name] = owner_decl.path.as_ref() else {
        return Box::from([]);
    };
    let Some(module_id) = vm.typing_registry.runtime_module_identity(&owner_decl.module).cloned() else {
        return Box::from([]);
    };
    let Some(module_record) = vm.module_registry.get(&module_id) else {
        return Box::from([]);
    };
    let decl_id = DeclarationId::new(module_id.clone(), decl_name.clone());
    let Some(spec) = vm
        .heap
        .module(module_record.object)
        .lowering
        .as_ref()
        .and_then(|l| l.declaration_reflections.get(&decl_id))
    else {
        return Box::from([]);
    };
    let Some((selector_text, local_id)) = telos_semantic::identity::split_source_callable_selector(&stable.selector) else {
        return Box::from([]);
    };
    let Ok(selector) = Selector::try_decode_exact(selector_text) else {
        return Box::from([]);
    };
    let selector_name = selector.name().map(String::from);
    let side = match stable.side {
        telos_type_meta::identity::StableDispatchSide::Instance => telos_semantic::identity::DispatchSide::Instance,
        telos_type_meta::identity::StableDispatchSide::Class => telos_semantic::identity::DispatchSide::Class,
    };
    let callable_owner = match &stable.owner {
        telos_type_meta::identity::StableCallableOwnerRef::Declaration(_) => telos_semantic::identity::CallableOwnerId::Declaration(decl_id),
        telos_type_meta::identity::StableCallableOwnerRef::Variant(v) => {
            let Ok(v_sel) = Selector::try_decode_exact(&v.selector) else {
                return Box::from([]);
            };
            telos_semantic::identity::CallableOwnerId::Variant(telos_semantic::identity::VariantId::new(decl_id, v_sel))
        }
        telos_type_meta::identity::StableCallableOwnerRef::Conformance(_) => return Box::from([]),
    };
    let callable_id = telos_semantic::identity::CallableId::new(callable_owner, selector, side).with_local(local_id);
    if let Some(apps) = spec.callable_applications.get(&callable_id) {
        return apps.clone();
    }
    if side == telos_semantic::identity::DispatchSide::Instance {
        for member in spec.storage_members.iter() {
            if member.is_property && selector_name.as_deref().or(Some(selector_text)) == Some(member.name.as_ref()) {
                return member.applications.clone();
            }
        }
    }
    Box::from([])
}

pub(crate) fn build_method_descriptor(vm: &mut VM, method: ObjRef, precomputed_route: Option<Value>) -> PhResult<Value> {
    build_method_descriptor_for_behavior(vm, None, method, precomputed_route)
}

pub(crate) fn build_method_descriptor_for_behavior(
    vm: &mut VM,
    behavior: Option<ClassId>,
    method: ObjRef,
    precomputed_route: Option<Value>,
) -> PhResult<Value> {
    if precomputed_route.is_none()
        && let Some(cached) = vm.reflection_cache.cached_method_descriptor_for_behavior(behavior, method)
    {
        return Ok(cached);
    }
    vm.ensure_method_semantics(method)?;
    let specialization_receiver =
        proxy_stub_receiver_type(vm, method).or_else(|| behavior.and_then(|cls| crate::typing::runtime_conformance::class_behavior_runtime_type(vm, cls)));
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let route = match precomputed_route {
            Some(route) => route,
            None => dispatch_route_for_method(vm, method)?,
        };
        vm.stack.push(route);
        let selector = if variant_name(vm, route).as_deref() == Some("Exact") {
            let sel = vm.case_payload_at(route, 0)?;
            vm.stack.push(sel);
            sel.wrap_some()?
        } else {
            vm.none_value()
        };
        vm.stack.push(selector);
        let holder = reify_method_holder(vm, method)?;
        vm.stack.push(holder);
        let signature = reify_method_signature_for_receiver(vm, method, specialization_receiver)?;
        vm.stack.push(signature);
        let kind = implementation_kind_value(vm, method)?;
        vm.stack.push(kind);
        let is_conditional = vm.typing_registry.method_is_conditional(method);
        let is_final = reflected_method_is_final(vm, method).unwrap_or(false);
        let is_const = reflected_method_is_const(vm, method).unwrap_or(false);
        let raw_attrs = method_raw_attributes(vm, method);
        let attributes = positional_pack(vm, raw_attrs)?;
        vm.stack.push(attributes);
        let descriptor = vm.construct_registered_data_named(
            &routes_declaration("MethodDescriptor"),
            [
                ("route", route),
                ("selector", selector),
                ("holder", holder),
                ("signature", signature),
                ("kind", kind),
                ("isConditional", Value::bool(is_conditional)),
                ("isFinal", Value::bool(is_final)),
                ("isConst", Value::bool(is_const)),
                ("attributes", attributes),
            ],
        )?;
        vm.stack.push(descriptor);
        if let Some(callable) = vm.typing_registry.method_semantics.get(method) {
            vm.reflection_cache.cache_method_descriptor_callable(descriptor, callable);
        }
        if precomputed_route.is_none() {
            vm.reflection_cache.cache_method_descriptor_for_behavior(behavior, method, descriptor);
        }
        Ok(descriptor)
    })();
    vm.stack.truncate(rooted);
    result
}

fn construct_attribute_application_descriptors(
    vm: &mut VM,
    target: Value,
    raw_values: &[Value],
    specs: Option<&[crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec]>,
) -> PhResult<Value> {
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        vm.stack.push(target);
        let stage_owner = attribute_declaration("AttributeStage");
        let effect_owner = attribute_declaration("AttributeEffectDescriptor");
        let app_owner = attribute_declaration("AttributeApplicationDescriptor");
        let mut descriptors = Vec::new();
        if let Some(specs) = specs {
            if specs.len() != raw_values.len() {
                return Err(RuntimeError::Internal(format!(
                    "attribute reflection provenance count ({}) disagrees with runtime retained attribute count ({})",
                    specs.len(),
                    raw_values.len()
                ))
                .into());
            }
            for (idx, spec) in specs.iter().enumerate() {
                let value = raw_values[idx];
                vm.stack.push(value);
                let stage = if let Some(cached) = vm.reflection_cache.cached_attribute_stage(spec.stage) {
                    cached
                } else {
                    let stage_variant = match spec.stage {
                        telos_semantic::attribute_publication::AttributeStageKind::Static => "Static",
                        telos_semantic::attribute_publication::AttributeStageKind::RuntimeRetained => "RuntimeRetained",
                    };
                    let built = construct_variant(vm, &stage_owner, stage_variant, Vec::new())?;
                    vm.reflection_cache.cache_attribute_stage(spec.stage, built);
                    built
                };
                vm.stack.push(stage);
                let mut effect_vals = Vec::with_capacity(spec.effects.len());
                for eff in spec.effects.iter() {
                    let eff_val = if let Some(cached) = vm.reflection_cache.cached_attribute_effect(*eff) {
                        cached
                    } else {
                        let eff_variant = match eff {
                            telos_semantic::attribute_publication::AttributeEffectKind::HiddenState => "HiddenState",
                            telos_semantic::attribute_publication::AttributeEffectKind::StorageRepresentation => "StorageRepresentation",
                            telos_semantic::attribute_publication::AttributeEffectKind::ImplementationTransform => "ImplementationTransform",
                            telos_semantic::attribute_publication::AttributeEffectKind::ImplementationProvider => "ImplementationProvider",
                            telos_semantic::attribute_publication::AttributeEffectKind::Registration => "Registration",
                            telos_semantic::attribute_publication::AttributeEffectKind::RuntimeMediation => "RuntimeMediation",
                        };
                        let built = construct_variant(vm, &effect_owner, eff_variant, Vec::new())?;
                        vm.reflection_cache.cache_attribute_effect(*eff, built);
                        built
                    };
                    vm.stack.push(eff_val);
                    effect_vals.push(eff_val);
                }
                let effects = positional_pack(vm, effect_vals)?;
                vm.stack.push(effects);
                let app_desc = vm.construct_registered_data_named(
                    &app_owner,
                    [
                        ("sourceOrdinal", Value::int(i64::from(spec.source_ordinal))),
                        ("value", value),
                        ("stage", stage),
                        ("target", target),
                        ("effects", effects),
                    ],
                )?;
                vm.stack.push(app_desc);
                descriptors.push(app_desc);
            }
        } else if !raw_values.is_empty() {
            return Err(RuntimeError::Internal("missing authoritative attribute reflection provenance for attribute-bearing target".into()).into());
        }
        positional_pack(vm, descriptors)
    })();
    vm.stack.truncate(rooted);
    result
}

fn resolve_method_descriptor_reflection_apps(
    vm: &VM,
    descriptor: Value,
    holder: Value,
    selector_opt: Value,
) -> Option<Box<[crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec]>> {
    if let Some(callable_ref) = vm.reflection_cache.method_descriptor_callable(descriptor) {
        return Some(reflection_apps_for_callable_ref(vm, callable_ref));
    }
    let selector_sym = if variant_name(vm, selector_opt).as_deref() == Some("Some") {
        vm.case_payload_at(selector_opt, 0).ok()?.as_symbol().ok()?
    } else {
        return None;
    };
    let selector_text = vm.resolve_symbol(selector_sym);
    let selector_name = Selector::try_decode_exact(selector_text)
        .ok()
        .and_then(|selector| selector.name().map(String::from));
    let holder_variant = variant_name(vm, holder)?;
    let applied_module_id = if holder_variant == "Applied" {
        let head = vm.case_payload_at(holder, 0).ok()?;
        let owner = universe_declaration(&["reflect", "type_descriptor"], "TypeConstructor");
        let module = data_component(vm, head, &owner, "module")?.as_obj()?;
        Some(vm.heap.module(module).id.clone())
    } else {
        None
    };
    let stable_decl = match holder_variant.as_str() {
        "Nominal" | "Singleton" => {
            let ctor = vm.case_payload_at(holder, 0).ok()?;
            crate::typing::descriptor_project::project_type_constructor_declaration(vm, ctor).ok()?
        }
        "Applied" => {
            let head = vm.case_payload_at(holder, 0).ok()?;
            crate::typing::descriptor_project::project_type_constructor_declaration(vm, head).ok()?
        }
        _ => return None,
    };
    let [decl_name] = stable_decl.path.as_ref() else {
        return None;
    };
    let module_id = vm.typing_registry.runtime_module_identity(&stable_decl.module).cloned().or(applied_module_id)?;
    let module_record = vm.module_registry.get(&module_id)?;
    let decl_id = DeclarationId::new(module_id, decl_name.clone());
    let spec = vm
        .heap
        .module(module_record.object)
        .lowering
        .as_ref()
        .and_then(|l| l.declaration_reflections.get(&decl_id))?;
    let mut matched: Option<&Box<[crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec]>> = None;
    for (callable_id, apps) in &spec.callable_applications {
        if callable_id.selector.encode() == selector_text {
            if matched.is_some() {
                return None;
            }
            matched = Some(apps);
        }
    }
    if let Some(apps) = matched {
        return Some(apps.clone());
    }
    for member in spec.storage_members.iter() {
        if member.is_property && selector_name.as_deref().or(Some(selector_text)) == Some(member.name.as_ref()) {
            return Some(member.applications.clone());
        }
    }
    None
}

/// Canonical observational descriptor for a reified method declaration.
#[telos_native_macros::primitive(Method, "descriptor")]
pub fn method_descriptor(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method = crate::primitive::expect_method(vm, receiver)?;
    build_method_descriptor(vm, method, None)
}

/// Canonical observational descriptor for this logical method arm.
#[telos_native_macros::primitive(DynamicMethod, "descriptor", types = "() -> MethodDescriptor", effects = pure)]
pub fn dynamic_method_descriptor(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (method, _) = dynamic_method_parts_checked(vm, receiver)?;
    build_method_descriptor(vm, method, None)
}

/// Frozen attribute applications and effect provenance attached to this arm.
#[telos_native_macros::primitive(MethodDescriptor, "attributeApplications")]
pub fn method_descriptor_attribute_applications(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let md_owner = routes_declaration("MethodDescriptor");
    let attributes_pack = data_component(vm, *receiver, &md_owner, "attributes").ok_or_else(|| RuntimeError::Type {
        expected: "MethodDescriptor",
        found: receiver.type_name(),
    })?;
    let holder = data_component(vm, *receiver, &md_owner, "holder").ok_or_else(|| RuntimeError::Type {
        expected: "MethodDescriptor",
        found: receiver.type_name(),
    })?;
    let selector_opt = data_component(vm, *receiver, &md_owner, "selector").ok_or_else(|| RuntimeError::Type {
        expected: "MethodDescriptor",
        found: receiver.type_name(),
    })?;
    let raw_attrs = pack_positionals(vm, attributes_pack, "PositionalPack<Any>")?;
    let apps = resolve_method_descriptor_reflection_apps(vm, *receiver, holder, selector_opt);
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let target = construct_variant(vm, &attribute_declaration("AttributeTargetDescriptor"), "Method", vec![*receiver])?;
        vm.stack.push(target);
        construct_attribute_application_descriptors(vm, target, &raw_attrs, apps.as_deref())
    })();
    vm.stack.truncate(rooted);
    result
}

/// Frozen attribute applications and effect provenance attached to this arm.
#[telos_native_macros::primitive(DynamicMethod, "attributeApplications", effects = pure)]
pub fn dynamic_method_attribute_applications(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (method, route) = dynamic_method_parts_checked(vm, receiver)?;
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let descriptor = build_method_descriptor(vm, method, Some(route))?;
        vm.stack.push(descriptor);
        let md_owner = routes_declaration("MethodDescriptor");
        let attributes_pack =
            data_component(vm, descriptor, &md_owner, "attributes").ok_or_else(|| RuntimeError::Internal("missing attributes on MethodDescriptor".into()))?;
        let raw_attrs = pack_positionals(vm, attributes_pack, "PositionalPack<Any>")?;
        let apps = method_callable_reflection_apps(vm, method);
        let target = construct_variant(vm, &attribute_declaration("AttributeTargetDescriptor"), "Method", vec![descriptor])?;
        vm.stack.push(target);
        construct_attribute_application_descriptors(vm, target, &raw_attrs, Some(&apps))
    })();
    vm.stack.truncate(rooted);
    result
}

fn storage_member_visible_to(
    vm: &VM,
    visibility: telos_common::modifier::Visibility,
    owner_class: Option<ClassId>,
    owner_origin: RuntimeAccessOrigin,
    viewer_origin: RuntimeAccessOrigin,
    caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
) -> bool {
    let origin_allowed = |candidate_class: Option<ClassId>, candidate_origin: RuntimeAccessOrigin| match visibility {
        telos_common::modifier::Visibility::Public => true,
        telos_common::modifier::Visibility::Private => {
            (owner_class.is_some() && candidate_class == owner_class) || (candidate_origin.module.is_some() && candidate_origin.module == owner_origin.module)
        }
        telos_common::modifier::Visibility::Protected => {
            (owner_class.is_some() && candidate_class.is_some_and(|c| class_in_ancestry(vm, c, owner_class.unwrap())))
                || (candidate_origin.module.is_some() && candidate_origin.module == owner_origin.module)
        }
        telos_common::modifier::Visibility::Module => candidate_origin.module.is_some() && candidate_origin.module == owner_origin.module,
        telos_common::modifier::Visibility::Package => candidate_origin.package.is_some() && candidate_origin.package == owner_origin.package,
        telos_common::modifier::Visibility::Internal => candidate_origin.project.is_some() && candidate_origin.project == owner_origin.project,
    };
    origin_allowed(None, viewer_origin) && origin_allowed(caller_authority.0, caller_authority.1)
}

/// Slot-only components have no behavioral projection. Their declaration
/// metadata is descriptive private state, subject to the same two-authority
/// intersection as private storage metadata. The original component index
/// is retained for authorized attribute identity, not renumbered.
fn data_component_metadata_visible_to(
    vm: &VM,
    component: &crate::modules::semantic_lowering::DataComponentReflectionLoweringSpec,
    owner_class: Option<ClassId>,
    owner_origin: RuntimeAccessOrigin,
    viewer_origin: RuntimeAccessOrigin,
    caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
) -> bool {
    !component.name.as_deref().is_some_and(|name| name.starts_with('_'))
        || storage_member_visible_to(
            vm,
            telos_common::modifier::Visibility::Private,
            owner_class,
            owner_origin,
            viewer_origin,
            caller_authority,
        )
}

fn reify_declared_logical_type(vm: &mut VM, recipe: Option<crate::typing::RuntimeTypeRecipe>) -> PhResult<Value> {
    let Some(recipe) = recipe else {
        return Ok(construct_variant(
            vm,
            &universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor"),
            "Top",
            Vec::new(),
        )?);
    };
    crate::typing::descriptor_materialize::reify_runtime_type_recipe(vm, recipe)
        .map_err(|err| RuntimeError::Internal(format!("failed to reify declared logical type: {err:?}")).into())
}

pub(crate) fn build_declaration_metadata_for_constructor(
    vm: &mut VM,
    constructor: Value,
    viewer_origin: RuntimeAccessOrigin,
    caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
) -> PhResult<Value> {
    let stable_decl = crate::typing::descriptor_project::project_type_constructor_declaration(vm, constructor).map_err(|_| RuntimeError::Type {
        expected: "TypeConstructor",
        found: constructor.type_name(),
    })?;
    let [decl_name] = stable_decl.path.as_ref() else {
        return Err(RuntimeError::Message("TypeConstructor path must have one component".into()).into());
    };
    let module_id = vm
        .typing_registry
        .runtime_module_identity(&stable_decl.module)
        .cloned()
        .or_else(|| {
            let ctor_owner = universe_declaration(&["reflect", "type_descriptor"], "TypeConstructor");
            let mod_obj = data_component(vm, constructor, &ctor_owner, "module")?.as_obj()?;
            if let Some(Object::Module(m)) = vm.heap.try_get(mod_obj) {
                Some(m.id.clone())
            } else {
                None
            }
        })
        .ok_or_else(|| RuntimeError::Message("TypeConstructor module is not loaded".into()))?;
    let module_obj = vm
        .module_registry
        .get(&module_id)
        .map(|r| r.object)
        .ok_or_else(|| RuntimeError::Message("TypeConstructor module object is missing".into()))?;
    let owner_origin = vm.access_origin_for_module(module_obj);
    let owner_class = vm
        .typing_registry
        .resolve_nominal(&stable_decl)
        .or_else(|| type_constructor_class(vm, constructor));
    let decl_id = DeclarationId::new(module_id, decl_name.clone());
    let spec = vm
        .heap
        .module(module_obj)
        .lowering
        .as_ref()
        .and_then(|l| l.declaration_reflections.get(&decl_id))
        .cloned();

    let decl_name_sym = vm.get_or_intern(decl_name);
    let raw_decl_attrs = if let Some(cls) = owner_class {
        vm.heap.class(cls).attributes.clone()
    } else {
        vm.heap
            .module(module_obj)
            .declaration_attributes
            .get(&decl_name_sym)
            .cloned()
            .unwrap_or_default()
    };

    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        vm.stack.push(constructor);
        let decl_attrs_pack = positional_pack(vm, raw_decl_attrs.clone())?;
        vm.stack.push(decl_attrs_pack);
        let decl_target = construct_variant(vm, &attribute_declaration("AttributeTargetDescriptor"), "Declaration", vec![constructor])?;
        vm.stack.push(decl_target);
        let decl_app_specs = spec.as_ref().map(|s| s.applications.as_ref());
        let decl_apps_pack = construct_attribute_application_descriptors(vm, decl_target, &raw_decl_attrs, decl_app_specs)?;
        vm.stack.push(decl_apps_pack);

        let mut storage_member_vals = Vec::new();
        if let Some(spec) = &spec {
            let kind_owner = attribute_declaration("StorageMemberKind");
            let member_owner = attribute_declaration("StorageMemberDescriptor");
            let target_owner = attribute_declaration("AttributeTargetDescriptor");
            for member in spec.storage_members.iter() {
                if !storage_member_visible_to(vm, member.visibility, owner_class, owner_origin, viewer_origin, caller_authority) {
                    continue;
                }
                let member_sym = vm.get_or_intern(&member.name);
                let raw_member_attrs = owner_class
                    .and_then(|cls| vm.heap.class(cls).storage_member_attributes.get(&member_sym).cloned())
                    .unwrap_or_default();
                let member_attrs_pack = positional_pack(vm, raw_member_attrs.clone())?;
                vm.stack.push(member_attrs_pack);
                let member_target = construct_variant(
                    vm,
                    &target_owner,
                    "StorageMember",
                    vec![constructor, Value::int(i64::from(member.source_index))],
                )?;
                vm.stack.push(member_target);
                let member_apps_pack = construct_attribute_application_descriptors(vm, member_target, &raw_member_attrs, Some(&member.applications))?;
                vm.stack.push(member_apps_pack);
                let kind_val = construct_variant(vm, &kind_owner, if member.is_property { "Property" } else { "Field" }, Vec::new())?;
                vm.stack.push(kind_val);
                let logical_type = reify_declared_logical_type(vm, member.logical_type)?;
                vm.stack.push(logical_type);
                let desc = vm.construct_registered_data_named(
                    &member_owner,
                    [
                        ("owner", constructor),
                        ("sourceIndex", Value::int(i64::from(member.source_index))),
                        ("name", Value::symbol(member_sym)),
                        ("kind", kind_val),
                        ("logicalType", logical_type),
                        ("isMutable", Value::bool(member.is_mutable)),
                        ("attributes", member_attrs_pack),
                        ("applications", member_apps_pack),
                    ],
                )?;
                vm.stack.push(desc);
                storage_member_vals.push(desc);
            }
        }
        let storage_members_pack = positional_pack(vm, storage_member_vals)?;
        vm.stack.push(storage_members_pack);

        let mut component_vals = Vec::new();
        if let Some(spec) = &spec {
            let comp_owner = attribute_declaration("DataComponentDescriptor");
            let target_owner = attribute_declaration("AttributeTargetDescriptor");
            let none_val = vm.none_value();
            for comp in spec.components.iter() {
                if !data_component_metadata_visible_to(vm, comp, owner_class, owner_origin, viewer_origin, caller_authority) {
                    continue;
                }
                let comp_key = vm.get_or_intern(&format!("c:{}", comp.source_index));
                let raw_comp_attrs = owner_class
                    .and_then(|cls| vm.heap.class(cls).data_component_attributes.get(&comp_key).cloned())
                    .unwrap_or_default();
                let comp_attrs_pack = positional_pack(vm, raw_comp_attrs.clone())?;
                vm.stack.push(comp_attrs_pack);
                let comp_target = construct_variant(
                    vm,
                    &target_owner,
                    "DataComponent",
                    vec![constructor, none_val, Value::int(i64::from(comp.source_index))],
                )?;
                vm.stack.push(comp_target);
                let comp_apps_pack = construct_attribute_application_descriptors(vm, comp_target, &raw_comp_attrs, Some(&comp.applications))?;
                vm.stack.push(comp_apps_pack);
                let name_opt = match &comp.name {
                    Some(name) => Value::symbol(vm.get_or_intern(name)).wrap_some()?,
                    None => none_val,
                };
                vm.stack.push(name_opt);
                let logical_type = reify_declared_logical_type(vm, comp.logical_type)?;
                vm.stack.push(logical_type);
                let desc = vm.construct_registered_data_named(
                    &comp_owner,
                    [
                        ("owner", constructor),
                        ("variant", none_val),
                        ("sourceIndex", Value::int(i64::from(comp.source_index))),
                        ("name", name_opt),
                        ("logicalType", logical_type),
                        ("attributes", comp_attrs_pack),
                        ("applications", comp_apps_pack),
                    ],
                )?;
                vm.stack.push(desc);
                component_vals.push(desc);
            }
        }
        let components_pack = positional_pack(vm, component_vals)?;
        vm.stack.push(components_pack);

        let mut variant_vals = Vec::new();
        if let Some(spec) = &spec {
            let comp_owner = attribute_declaration("DataComponentDescriptor");
            let var_owner = attribute_declaration("DataVariantDescriptor");
            let target_owner = attribute_declaration("AttributeTargetDescriptor");
            for variant in spec.variants.iter() {
                let var_sym = vm.get_or_intern(&variant.name);
                let var_sym_opt = Value::symbol(var_sym).wrap_some()?;
                vm.stack.push(var_sym_opt);
                let var_key = vm.get_or_intern(&format!("v:{}", variant.source_index));
                let raw_var_attrs = owner_class
                    .and_then(|cls| vm.heap.class(cls).data_component_attributes.get(&var_key).cloned())
                    .unwrap_or_default();
                let var_attrs_pack = positional_pack(vm, raw_var_attrs.clone())?;
                vm.stack.push(var_attrs_pack);
                let var_target = construct_variant(vm, &target_owner, "DataVariant", vec![constructor, Value::int(i64::from(variant.source_index))])?;
                vm.stack.push(var_target);
                let var_apps_pack = construct_attribute_application_descriptors(vm, var_target, &raw_var_attrs, Some(&variant.applications))?;
                vm.stack.push(var_apps_pack);

                let mut var_comp_vals = Vec::with_capacity(variant.components.len());
                for comp in variant.components.iter() {
                    if !data_component_metadata_visible_to(vm, comp, owner_class, owner_origin, viewer_origin, caller_authority) {
                        continue;
                    }
                    let comp_attrs_pack = positional_pack(vm, Vec::new())?;
                    vm.stack.push(comp_attrs_pack);
                    let comp_apps_pack = positional_pack(vm, Vec::new())?;
                    vm.stack.push(comp_apps_pack);
                    let name_opt = match &comp.name {
                        Some(name) => Value::symbol(vm.get_or_intern(name)).wrap_some()?,
                        None => vm.none_value(),
                    };
                    vm.stack.push(name_opt);
                    let logical_type = reify_declared_logical_type(vm, comp.logical_type)?;
                    vm.stack.push(logical_type);
                    let c_desc = vm.construct_registered_data_named(
                        &comp_owner,
                        [
                            ("owner", constructor),
                            ("variant", var_sym_opt),
                            ("sourceIndex", Value::int(i64::from(comp.source_index))),
                            ("name", name_opt),
                            ("logicalType", logical_type),
                            ("attributes", comp_attrs_pack),
                            ("applications", comp_apps_pack),
                        ],
                    )?;
                    vm.stack.push(c_desc);
                    var_comp_vals.push(c_desc);
                }
                let var_comps_pack = positional_pack(vm, var_comp_vals)?;
                vm.stack.push(var_comps_pack);

                let v_desc = vm.construct_registered_data_named(
                    &var_owner,
                    [
                        ("owner", constructor),
                        ("sourceIndex", Value::int(i64::from(variant.source_index))),
                        ("name", Value::symbol(var_sym)),
                        ("attributes", var_attrs_pack),
                        ("applications", var_apps_pack),
                        ("components", var_comps_pack),
                    ],
                )?;
                vm.stack.push(v_desc);
                variant_vals.push(v_desc);
            }
        }
        let variants_pack = positional_pack(vm, variant_vals)?;
        vm.stack.push(variants_pack);

        Ok(vm.construct_registered_data_named(
            &attribute_declaration("DeclarationMetadata"),
            [
                ("declaration", constructor),
                ("attributes", decl_attrs_pack),
                ("applications", decl_apps_pack),
                ("storageMembers", storage_members_pack),
                ("components", components_pack),
                ("variants", variants_pack),
            ],
        )?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Viewer-scoped descriptive attribute, storage, component, and variant metadata.
#[telos_native_macros::primitive(TypeConstructor, "declarationMetadata(viewedFrom)")]
pub fn type_constructor_declaration_metadata(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let viewer_arg = *args.first().ok_or(RuntimeError::Arity {
        signature: "TypeConstructor#declarationMetadata(viewedFrom:)",
        expected: 1,
        found: args.len(),
    })?;
    let viewer = viewer_origin_from_arg(vm, viewer_arg)?;
    let caller_authority = vm.current_native_caller_authority();
    build_declaration_metadata_for_constructor(vm, *receiver, viewer, caller_authority)
}

/// Logical method descriptors, aligned with the route descriptor arm order.
#[telos_native_macros::primitive(DynamicRoute, "methods")]
pub fn dynamic_route_methods(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(route_snapshot(vm, receiver)?.methods_view)
}

fn class_in_ancestry(vm: &VM, class: ClassId, ancestor: ClassId) -> bool {
    let mut current = Some(class);
    while let Some(candidate) = current {
        if candidate == ancestor {
            return true;
        }
        current = vm.heap.class(candidate).superclass;
    }
    false
}

/// Resolve only the snapshot's observed arms. No execution handle is allocated.
#[telos_native_macros::primitive(DynamicRoute, "resolve(typeArguments,for)")]
pub fn dynamic_route_resolve(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let snapshot = route_snapshot(vm, receiver)?;
    let [fixed, arguments] = args else {
        return Err(RuntimeError::Arity {
            signature: "DynamicRoute#resolve(typeArguments:for:)",
            expected: 2,
            found: args.len(),
        }
        .into());
    };
    let fixed = pack_positionals(vm, *fixed, "PositionalPack<TypeDescriptor>")?;
    let arguments = pack_positionals(vm, *arguments, "PositionalPack<TypeDescriptor>")?;
    let descriptors = pack_positionals(vm, snapshot.methods_view, "PositionalPack<MethodDescriptor>")?;
    let candidates = descriptors.into_iter().zip(snapshot.methods.iter().copied()).collect::<Vec<_>>();
    resolve_observed_methods(vm, snapshot.selector, snapshot.behavior, &candidates, Some(&fixed), &arguments)
}

/// Infers G once for the same captured logical arms, returning only metadata.
#[telos_native_macros::primitive(DynamicRoute, "resolveDynamic(for)")]
pub fn dynamic_route_resolve_dynamic(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let snapshot = route_snapshot(vm, receiver)?;
    let [arguments] = args else {
        return Err(RuntimeError::Arity {
            signature: "DynamicRoute#resolveDynamic(for:)",
            expected: 1,
            found: args.len(),
        }
        .into());
    };
    let arguments = pack_positionals(vm, *arguments, "PositionalPack<TypeDescriptor>")?;
    let descriptors = pack_positionals(vm, snapshot.methods_view, "PositionalPack<MethodDescriptor>")?;
    let candidates = descriptors.into_iter().zip(snapshot.methods.iter().copied()).collect::<Vec<_>>();
    resolve_observed_methods(vm, snapshot.selector, snapshot.behavior, &candidates, None, &arguments)
}

#[cfg(test)]
mod tests {
    use super::{alloc_dynamic_method, dispatch_route_for_method, dynamic_method_kind, dynamic_method_route, variant_name};
    use crate::heap::{Object, lookup_method_in_hierarchy};
    use crate::value::Value;
    use crate::vm::VM;

    #[test]
    fn slot_only_component_metadata_requires_both_viewer_and_caller_authority() {
        use crate::method::RuntimeAccessOrigin;
        use crate::modules::semantic_lowering::DataComponentReflectionLoweringSpec;

        let mut vm = VM::new_native();
        let owner = vm.create_module("owner", "owner");
        let foreign = vm.create_module("foreign", "foreign");
        let local = RuntimeAccessOrigin {
            module: Some(owner),
            ..RuntimeAccessOrigin::none()
        };
        let other = RuntimeAccessOrigin {
            module: Some(foreign),
            ..RuntimeAccessOrigin::none()
        };
        let mut component = DataComponentReflectionLoweringSpec {
            source_index: 1,
            name: Some("_secret".into()),
            logical_type: None,
            applications: Box::new([]),
        };
        let visible = |component: &DataComponentReflectionLoweringSpec, viewer, caller| {
            super::data_component_metadata_visible_to(&vm, component, None, local, viewer, (None, caller))
        };
        assert!(visible(&component, local, local));
        assert!(!visible(&component, other, local));
        assert!(!visible(&component, local, other));
        assert!(!visible(&component, other, other));
        component.name = Some("visible".into());
        assert!(visible(&component, other, other));
    }

    #[test]
    fn dynamic_method_reflects_its_captured_route_and_kind() {
        let mut vm = VM::new();
        let selector = vm.get_or_intern("toString");
        let method = lookup_method_in_hierarchy(&vm.heap, vm.universe.classes.object_class, selector).expect("Object#toString is installed");
        let route = dispatch_route_for_method(&mut vm, method).expect("route descriptor is constructible");
        let dynamic_method = alloc_dynamic_method(&mut vm, method, route, selector, (None, crate::method::RuntimeAccessOrigin::none()), None);

        assert_eq!(dynamic_method_route(&mut vm, &dynamic_method, &[]).expect("route getter"), route);
        let kind = dynamic_method_kind(&mut vm, &dynamic_method, &[]).expect("kind getter");
        assert_eq!(variant_name(&vm, kind).as_deref(), Some("Native"));

        let wrong_receiver = Value::int(1);
        let error = dynamic_method_route(&mut vm, &wrong_receiver, &[]).expect_err("receiver is not a DynamicMethod");
        assert!(error.to_string().contains("Expected DynamicMethod"));

        let module = vm.create_module("route_reflection", "module_projection_kind");
        let projection_selector = vm.get_or_intern("child");
        let projection_method = crate::method::MethodObject::new(
            crate::method::Signature::positional(projection_selector, crate::method::SignatureKind::Getter),
            crate::method::MethodKind::ModuleProjection(crate::method::ModuleProjection::ModuleGet(module)),
            Some(vm.universe.classes.object_class),
        );
        let projection_method = vm.heap.alloc(Object::Method(Box::new(projection_method)));
        let projection_method = alloc_dynamic_method(
            &mut vm,
            projection_method,
            route,
            projection_selector,
            (None, crate::method::RuntimeAccessOrigin::none()),
            None,
        );
        let kind = dynamic_method_kind(&mut vm, &projection_method, &[]).expect("module-projection kind getter");
        assert_eq!(variant_name(&vm, kind).as_deref(), Some("ModuleProjection"));
        let projection_kind = vm.case_payload_at(kind, 0).expect("module-projection kind payload");
        assert_eq!(variant_name(&vm, projection_kind).as_deref(), Some("ChildModuleGetter"));
    }
}

// ---------------------------------------------------------------------------
// Shared generic phase (fixed G validation / Dynamic G inference)
// ---------------------------------------------------------------------------

/// Uniform generic binder of a set of candidate route arms.
struct CandidateBinder {
    /// Canonical binder used for arity, kinds and bounds (the first arm's).
    signature: Option<crate::typing::handle::RuntimeGenericSignatureRef>,
    /// Every arm's own callable-owned binder, aligned by position.
    arm_binders: Vec<Vec<telos_type_meta::StableTypeParameterRef>>,
}

/// Outcome of fixing a route's generic arguments before arm selection.
enum GenericPhase {
    /// `G` is fixed: supplied and validated, or inferred once.
    Fixed(Box<[crate::typing::RuntimeTypeRef]>),
    /// Supplied `G` failed validation; no arm was tested.
    Instantiation(telos_semantic::route_kernel::GenericInstantiationFailure),
    /// Dynamic `G` could not be inferred; no arm was tested.
    Inference(telos_semantic::route_kernel::GenericInferenceFailure),
}

fn inherited_alias_leaf(vm: &VM, mut method: ObjRef) -> Option<ObjRef> {
    let mut depth = 0usize;
    while matches!(vm.heap.method(method).kind, crate::method::MethodKind::InheritedAlias) {
        method = vm.heap.method(method).inherited_alias.as_ref().and_then(|alias| alias.delegate)?;
        depth += 1;
        if depth > 1024 {
            return None;
        }
    }
    Some(method)
}

fn method_generic_signature(vm: &VM, method: ObjRef) -> Option<crate::typing::handle::RuntimeGenericSignatureRef> {
    let method = inherited_alias_leaf(vm, method)?;
    let callable = vm.typing_registry.method_semantics.get(method)?;
    let record = vm.typing_registry.get_pool(callable.pool)?.bundle.callables.get(callable.record.0 as usize)?;
    Some(crate::typing::handle::RuntimeGenericSignatureRef {
        pool: callable.pool,
        id: record.generic_signature?,
    })
}

/// Stable identities of the generic parameters `method`'s own callable binds,
/// in binder order. `None` when the method is monomorphic or publishes no
/// callable metadata.
pub(crate) fn method_binder_parameters(vm: &VM, method: ObjRef) -> Option<Vec<telos_type_meta::StableTypeParameterRef>> {
    let signature = method_generic_signature(vm, method)?;
    vm.typing_registry
        .get_pool(signature.pool)
        .and_then(|pool| pool.bundle.generic_signatures.get(signature.id.0 as usize))
        .map(|record| record.parameters.to_vec())
}

/// Reads the uniform binder of `methods` (ROUTE-GENERIC-UNIFORM). Arms that
/// disagree on genericity or arity are reported, never realigned.
fn candidate_binder(vm: &VM, methods: &[ObjRef]) -> Result<CandidateBinder, RuntimeError> {
    let signatures = methods.iter().map(|method| method_generic_signature(vm, *method)).collect::<Vec<_>>();
    let mut arm_binders = Vec::with_capacity(signatures.len());
    for signature in signatures.iter().flatten() {
        let parameters = vm
            .typing_registry
            .get_pool(signature.pool)
            .and_then(|pool| pool.bundle.generic_signatures.get(signature.id.0 as usize))
            .map(|record| record.parameters.to_vec())
            .ok_or_else(|| RuntimeError::Internal("route arm generic signature metadata is missing".into()))?;
        arm_binders.push(parameters);
    }
    let generic = signatures.iter().filter(|signature| signature.is_some()).count();
    if generic != 0 && (generic != signatures.len() || arm_binders.windows(2).any(|pair| pair[0].len() != pair[1].len())) {
        return Err(RuntimeError::Message("route arms do not share one uniform generic binder".into()));
    }
    Ok(CandidateBinder {
        signature: signatures.first().copied().flatten(),
        arm_binders,
    })
}

/// Uninstantiated declared result template of one arm. The declaration-owned
/// requirement (schema 18) wins; older bundles fall back to the published
/// result, which is never wider than the declared one.
pub(crate) fn arm_result_template(vm: &VM, method: ObjRef) -> Option<crate::typing::RuntimeTypeRef> {
    let method = inherited_alias_leaf(vm, method)?;
    if let Some(arms) = vm.heap.method(method).proxy_stub.as_ref().and_then(|spec| spec.exposed_arms.as_ref()) {
        let [arm] = arms.as_ref() else { return None };
        return crate::typing::environment::runtime_surface_callable_parts(arm.signature, &vm.runtime_typing_context, &vm.typing_registry)
            .map(|(_, result)| result);
    }
    if let Some(override_ret) = vm.typing_registry.method_semantics.result_override(method) {
        return Some(override_ret);
    }
    let callable = vm.typing_registry.method_semantics.get(method)?;
    let record = vm.typing_registry.get_pool(callable.pool)?.bundle.callables.get(callable.record.0 as usize)?;
    let slot = record.declared_return_type.as_ref().unwrap_or(&record.return_type);
    match slot {
        telos_type_meta::declaration::PublishedTypeSlot::Known { form, .. } => Some(crate::typing::RuntimeTypeRef::Base {
            pool: callable.pool,
            node: *form,
        }),
        _ => None,
    }
}

/// Result template of a route arm that is about to run or be compared.
///
/// A generated proxy stub's own override wins over its source method. An arm
/// declared `-> Dynamic` publishes no type form, yet it does publish a
/// contract: any value may come back. Routes state that as `Any`, the bound
/// that call sites without a projected result already use. An unknown or
/// unavailable result stays `None`, so callers keep failing closed.
///
/// Reflection must use [`arm_result_template`], which never turns `Dynamic`
/// into a type.
fn route_arm_result_template(vm: &mut VM, arm: ObjRef) -> Option<crate::typing::RuntimeTypeRef> {
    if matches!(vm.heap.method(arm).kind, crate::method::MethodKind::ProxyStub)
        && let Some(result) = vm.typing_registry.method_semantics.result_override(arm)
    {
        return Some(result);
    }
    arm_result_template(vm, arm).or_else(|| {
        declares_dynamic_result(vm, arm).then(|| {
            vm.runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Any".into()))
        })
    })
}

/// Whether the arm's published declaration states a `Dynamic` result.
///
/// False for a structural proxy stub, whose arms carry their own signature.
fn declares_dynamic_result(vm: &VM, method: ObjRef) -> bool {
    let Some(method) = inherited_alias_leaf(vm, method) else {
        return false;
    };
    if vm.heap.method(method).proxy_stub.as_ref().is_some_and(|spec| spec.exposed_arms.is_some()) {
        return false;
    }
    vm.typing_registry
        .method_semantics
        .get(method)
        .and_then(|callable| vm.typing_registry.get_pool(callable.pool)?.bundle.callables.get(callable.record.0 as usize))
        .is_some_and(|record| {
            matches!(
                record.declared_return_type.as_ref().unwrap_or(&record.return_type),
                telos_type_meta::declaration::PublishedTypeSlot::Dynamic { .. }
            )
        })
}

/// Uninstantiated parameter templates of one arm, by selector slot, up to its
/// first rest lane (rest slots never observe).
pub(crate) fn arm_templates(vm: &VM, method: ObjRef) -> Vec<(usize, crate::typing::RuntimeTypeRef)> {
    let Some(method) = inherited_alias_leaf(vm, method) else {
        return Vec::new();
    };
    let Some(callable) = vm.typing_registry.method_semantics.get(method) else {
        return Vec::new();
    };
    let Some(record) = vm
        .typing_registry
        .get_pool(callable.pool)
        .and_then(|pool| pool.bundle.callables.get(callable.record.0 as usize))
    else {
        return Vec::new();
    };
    let mut templates = Vec::new();
    for (slot, parameter) in record.parameters.iter().enumerate() {
        if parameter.rest != telos_type_meta::declaration::RestModeRef::None {
            break;
        }
        if let telos_type_meta::declaration::PublishedTypeSlot::Known { form, .. } = &parameter.ty {
            templates.push((
                slot,
                crate::typing::RuntimeTypeRef::Base {
                    pool: callable.pool,
                    node: *form,
                },
            ));
        }
    }
    templates
}

fn project_descriptors(vm: &mut VM, descriptors: &[Value], context: &str) -> Result<Vec<crate::typing::RuntimeTypeRef>, RuntimeError> {
    descriptors
        .iter()
        .map(|descriptor| {
            crate::typing::descriptor_project::project_type_descriptor(vm, *descriptor)
                .map_err(|error| RuntimeError::Message(format!("{context}: descriptor cannot be projected to an exact runtime type: {error}")))
        })
        .collect()
}

/// Fixes the route's `G` through the shared kernel for descriptor inputs:
/// validates `fixed` when supplied (fixed-`G`), otherwise infers once from the
/// argument descriptors (Dynamic-`G`). Descriptors are projected only when the
/// route is generic, so monomorphic resolution never depends on projection.
fn fix_descriptor_route_generics(
    vm: &mut VM,
    methods: &[ObjRef],
    fixed: Option<&[Value]>,
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
    selector: &Selector,
    arguments: &[Value],
    context: &str,
) -> Result<GenericPhase, RuntimeError> {
    let binder = candidate_binder(vm, methods)?;
    if binder.signature.is_none() {
        return Ok(match fixed {
            Some(fixed) if !fixed.is_empty() => GenericPhase::Instantiation(telos_semantic::route_kernel::GenericInstantiationFailure::Arity {
                expected: 0,
                actual: fixed.len(),
            }),
            _ => GenericPhase::Fixed(Box::default()),
        });
    }
    let supplied = fixed.map(|fixed| project_descriptors(vm, fixed, context)).transpose()?;
    let actuals = if supplied.is_none() {
        project_descriptors(vm, arguments, context)?
    } else {
        Vec::new()
    };
    let certified_environment = if let (Some(recv_ty), Some(&first)) = (receiver_type, methods.first()) {
        match crate::typing::runtime_conformance::specialize_callable_environment(vm, first, Some(recv_ty), &[], false, context) {
            Ok(spec) if !spec.type_env.is_empty() => Some(spec.type_environment),
            _ => None,
        }
    } else {
        None
    };
    solve_route_generics(vm, methods, binder, supplied, selector, &actuals, certified_environment, context)
}

/// Shared generic phase over exact runtime types: validates `supplied` when
/// present, otherwise infers `G` once from `actuals` (one type per selector
/// slot) against every candidate arm's templates.
fn solve_route_generics(
    vm: &mut VM,
    methods: &[ObjRef],
    binder: CandidateBinder,
    supplied: Option<Vec<crate::typing::RuntimeTypeRef>>,
    selector: &Selector,
    actuals: &[crate::typing::RuntimeTypeRef],
    certified_environment: Option<crate::typing::RuntimeTypeEnvironmentId>,
    context: &str,
) -> Result<GenericPhase, RuntimeError> {
    use telos_semantic::route_kernel::{GenericInstantiationFailure, infer_generic_arguments, validate_generic_arguments};
    if binder.signature.is_none() {
        return Ok(match supplied {
            Some(supplied) if !supplied.is_empty() => GenericPhase::Instantiation(GenericInstantiationFailure::Arity {
                expected: 0,
                actual: supplied.len(),
            }),
            _ => GenericPhase::Fixed(Box::default()),
        });
    }
    let mut pairs = Vec::new();
    if supplied.is_none() {
        for method in methods {
            let Some(templates) = argument_templates(vm, *method, selector, actuals.len(), false)? else {
                return Err(RuntimeError::Message(format!("{context}: generic route does not match the exact selector")));
            };
            for (template, actual) in templates.fixed.into_iter().zip(actuals.iter().copied()) {
                if let Some(template) = template {
                    pairs.push((template, actual));
                }
            }
        }
    }
    let certified_environment = certified_environment
        .map(|id| {
            vm.runtime_type_environments
                .get(id)
                .ok_or_else(|| RuntimeError::Internal("missing certified route type environment".into()))
        })
        .transpose()?;
    let algebra = crate::typing::generic_inference::RuntimeGenericAlgebra::new(
        &mut vm.runtime_typing_context,
        &vm.typing_registry,
        &vm.heap,
        &vm.universe,
        binder.signature,
    )
    .map_err(|error| RuntimeError::Message(format!("{context}: generic binder has no exact runtime algebra: {error:?}")))?;
    let mut algebra = algebra.with_arm_binders(binder.arm_binders).with_certified_environment(certified_environment);
    Ok(match supplied {
        Some(supplied) => match validate_generic_arguments(&mut algebra, &supplied) {
            Ok(()) => GenericPhase::Fixed(supplied.into_boxed_slice()),
            Err(failure) => GenericPhase::Instantiation(failure),
        },
        None => match infer_generic_arguments(&mut algebra, pairs) {
            Ok(inferred) => GenericPhase::Fixed(inferred),
            Err(failure) => GenericPhase::Inference(failure),
        },
    })
}

/// Reifies fixed `G` as source-owned descriptors. Each descriptor is rooted on
/// the VM stack; the caller truncates the stack after consuming them.
fn reify_generics(vm: &mut VM, generics: &[crate::typing::RuntimeTypeRef], context: &str) -> Result<Vec<Value>, RuntimeError> {
    let mut values = Vec::with_capacity(generics.len());
    for handle in generics {
        let value = crate::typing::descriptor_materialize::reify_runtime_type(vm, *handle)
            .map_err(|error| RuntimeError::Message(format!("{context}: generic argument cannot be reified exactly: {error:?}")))?;
        vm.stack.push(value);
        values.push(value);
    }
    Ok(values)
}

// ---------------------------------------------------------------------------
// MethodTable
// ---------------------------------------------------------------------------

/// Match declaration routes using descriptive data. Selection backing is
/// VM-private and is consulted only after the descriptor was enumerated.
fn table_candidates(vm: &VM, entries: &[Value], methods: &[ObjRef], selector: &Selector, rest: bool) -> PhResult<Vec<(Value, ObjRef)>> {
    if entries.len() != methods.len() {
        return Err(RuntimeError::Internal("MethodTable selection backing is not aligned with its entries".into()).into());
    }
    let owner = routes_declaration("MethodDescriptor");
    let mut candidates = Vec::new();
    for (descriptor, method) in entries.iter().copied().zip(methods.iter().copied()) {
        let route =
            data_component(vm, descriptor, &owner, "route").ok_or_else(|| RuntimeError::Internal("MethodTable entry is not a MethodDescriptor".into()))?;
        let matches = if rest {
            rest_route_accepts(vm, route, selector) == Some(true)
        } else {
            exact_route_selector(vm, route).as_ref() == Some(selector)
        };
        if matches {
            candidates.push((descriptor, method));
        }
    }
    Ok(candidates)
}

fn table_selection_arms<'a>(vm: &'a VM, table: &Value) -> PhResult<&'a [ObjRef]> {
    table
        .as_obj()
        .and_then(|id| vm.heap.method_table_arms(id))
        .ok_or_else(|| RuntimeError::Internal("MethodTable has no captured selection metadata".into()).into())
}

fn table_selection_behavior(vm: &VM, table: &Value) -> Option<ClassId> {
    table.as_obj().and_then(|id| vm.heap.method_table_behavior(id))
}

/// Materialize a signature under the selected arm's own fixed binder and
/// observed receiver-behavior specialization.
fn instantiated_selection_signature(
    vm: &mut VM,
    candidates: &[ObjRef],
    method: ObjRef,
    descriptor: Value,
    generics: &[crate::typing::RuntimeTypeRef],
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
) -> PhResult<Value> {
    use crate::typing::{RuntimeTypeRecipe, RuntimeTypeRef};
    use telos_type_meta::declaration::{CallableParameterRoleRef, PublishedTypeSlot, RestContractRef, RestModeRef};
    let declared = data_component(vm, descriptor, &routes_declaration("MethodDescriptor"), "signature")
        .ok_or_else(|| RuntimeError::Internal("observed arm lacks a signature".into()))?;
    if generics.is_empty() {
        return Ok(declared);
    }
    let leaf = inherited_alias_leaf(vm, method).ok_or_else(|| RuntimeError::Internal("observed arm lost its declaration".into()))?;
    let handle = method_callable_signature_ref(vm, leaf)?;
    let record = vm
        .typing_registry
        .get_pool(handle.pool)
        .and_then(|pool| pool.bundle.callables.get(handle.record.0 as usize))
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("observed arm lost its signature metadata".into()))?;
    let environment_id = route_arm_environment_with_receiver(vm, candidates, method, generics, receiver_type, "reflected route resolution")?;
    let environment = vm
        .runtime_type_environments
        .get(environment_id)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("selected signature environment is missing".into()))?;
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let instantiate = |vm: &mut VM, ty: RuntimeTypeRef| -> PhResult<Value> {
            let ty = crate::typing::instantiate_ground_type_recipe(
                RuntimeTypeRecipe::Template(ty),
                &environment,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            )
            .ok_or_else(|| RuntimeError::Message("selected signature cannot be grounded under fixed generic arguments".into()))?;
            let value = crate::typing::descriptor_materialize::reify_runtime_type(vm, ty)
                .map_err(|error| RuntimeError::Message(format!("selected signature cannot be reified: {error:?}")))?;
            vm.stack.push(value);
            Ok(value)
        };
        let slot_type = |slot: &PublishedTypeSlot| -> Result<RuntimeTypeRef, RuntimeError> {
            match slot {
                PublishedTypeSlot::Known { form, .. } => Ok(RuntimeTypeRef::Base {
                    pool: handle.pool,
                    node: *form,
                }),
                _ => Err(RuntimeError::Message("selected signature has an unpublished type".into())),
            }
        };
        let parameter_owner = universe_declaration(&["reflect", "type_descriptor"], "ParameterDescriptor");
        let mut descriptors = Vec::with_capacity(record.parameters.len());
        for parameter in &record.parameters {
            let (variant, payload) = match parameter.role.as_ref() {
                Some(CallableParameterRoleRef::Positional) => ("Positional", vec![instantiate(vm, slot_type(&parameter.ty)?)?]),
                Some(CallableParameterRoleRef::Labeled) => {
                    let label = parameter
                        .external_label
                        .as_ref()
                        .ok_or_else(|| RuntimeError::Internal("labeled parameter has no label".into()))?;
                    let label = Value::symbol(vm.get_or_intern(label));
                    ("Labeled", vec![label, instantiate(vm, slot_type(&parameter.ty)?)?])
                }
                Some(CallableParameterRoleRef::Assigned) => ("Assigned", vec![instantiate(vm, slot_type(&parameter.ty)?)?]),
                Some(CallableParameterRoleRef::Rest { mode, contract }) => {
                    let kind = match mode {
                        RestModeRef::Positional => "Positional",
                        RestModeRef::Labeled => "Labeled",
                        RestModeRef::Complete => "Complete",
                        _ => return Err(RuntimeError::Message("selected signature has a legacy rest mode".into()).into()),
                    };
                    let kind = construct_variant(vm, &universe_declaration(&["reflect", "type_descriptor"], "RestKind"), kind, vec![])?;
                    vm.stack.push(kind);
                    let (variant, payload) = match contract {
                        RestContractRef::Unconstrained => ("Unconstrained", vec![]),
                        RestContractRef::Element(slot) => ("Element", vec![instantiate(vm, slot_type(slot)?)?]),
                        RestContractRef::Lane(node) => {
                            let lane = crate::typing::arm_contract::instantiate_lane(
                                vm,
                                &environment,
                                RuntimeTypeRef::Base {
                                    pool: handle.pool,
                                    node: *node,
                                },
                            )?;
                            ("Lane", vec![instantiate(vm, lane)?])
                        }
                        RestContractRef::Invalid => return Err(RuntimeError::Message("selected signature has an invalid rest contract".into()).into()),
                    };
                    let contract = construct_variant(
                        vm,
                        &universe_declaration(&["reflect", "type_descriptor"], "RestContractDescriptor"),
                        variant,
                        payload,
                    )?;
                    vm.stack.push(contract);
                    ("Rest", vec![kind, contract])
                }
                None => return Err(RuntimeError::Message("selected signature lacks canonical parameter roles".into()).into()),
            };
            let value = construct_variant(vm, &parameter_owner, variant, payload)?;
            vm.stack.push(value);
            descriptors.push(value);
        }
        let parameters = positional_pack(vm, descriptors)?;
        vm.stack.push(parameters);
        let result_type = vm
            .typing_registry
            .method_semantics
            .result_override(method)
            .or_else(|| arm_result_template(vm, method))
            .ok_or_else(|| RuntimeError::Message("selected signature lacks a result type".into()))?;
        let result = instantiate(vm, result_type)?;
        let owner = universe_declaration(&["reflect", "type_descriptor"], "CallableSignature");
        let is_const =
            data_component(vm, declared, &owner, "isConst").ok_or_else(|| RuntimeError::Internal("selected signature lacks const metadata".into()))?;
        Ok(vm.construct_registered_data_named(
            &owner,
            [
                ("generics", Value::empty_pack()),
                ("parameters", parameters),
                ("result", result),
                ("isConst", is_const),
            ],
        )?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Check an exact selector against one instantiated arm without constructing
/// reflection descriptors. The returned contract is suitable for activation.
pub(crate) fn checked_route_arm_as(
    vm: &mut VM,
    arm: ObjRef,
    environment_id: crate::typing::RuntimeTypeEnvironmentId,
    selector: &Selector,
    arguments: &[Value],
    context: &str,
    origin: RuntimeAccessOrigin,
) -> PhResult<Option<InstantiatedArm>> {
    if let Some(arms) = vm.structural_proxy_stub_arms(arm, selector)? {
        if arms.is_empty() && vm.heap.method(arm).proxy_stub.as_ref().is_some_and(|spec| spec.rest.is_some()) {
            return Ok(None);
        }
        return Ok(vm
            .select_structural_proxy_arms(selector, &arms, arguments, origin)?
            .map(|selected| InstantiatedArm {
                environment: environment_id,
                argument_types: selected.selected_arguments.into_iter().map(Some).collect(),
                result_type: Some(selected.selected_result),
            }));
    }
    vm.ensure_method_semantics(arm)?;
    let environment = vm
        .runtime_type_environments
        .get(environment_id)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("checked arm environment is missing".into()))?;
    let leaf = inherited_alias_leaf(vm, arm).unwrap_or(arm);
    let Some(contract) = argument_contract(vm, leaf, &environment, selector, arguments.len(), false)? else {
        return Ok(None);
    };
    let viewer = vm.membership_viewer_for_origin(origin)?;
    if !value_contract_admits(vm, &contract, selector, arguments, viewer.as_ref())? {
        return Ok(None);
    }
    let result_type = match route_arm_result_template(vm, arm) {
        Some(template) => Some(
            crate::typing::instantiate_type_recipe(
                crate::typing::RuntimeTypeRecipe::Template(template),
                &environment,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            )
            .ok_or_else(|| RuntimeError::Message(format!("{context}: result type cannot be instantiated")))?,
        ),
        None => None,
    };
    Ok(Some(InstantiatedArm {
        environment: environment_id,
        argument_types: project_argument_slots(vm, &contract, selector).into_boxed_slice(),
        result_type,
    }))
}

/// Select the least admitting arm under fixed G, with the same physical
/// argument contract used by reflective observation.
pub(crate) fn select_instantiated_route_arm_with_receiver(
    vm: &mut VM,
    candidates: &[ObjRef],
    generics: &[crate::typing::RuntimeTypeRef],
    receiver_type: Option<crate::typing::RuntimeTypeRef>,
    selector: &Selector,
    arguments: &[Value],
    context: &str,
    origin: RuntimeAccessOrigin,
) -> PhResult<Option<(ObjRef, InstantiatedArm)>> {
    let mut contracts = Vec::with_capacity(candidates.len());
    for &arm in candidates {
        let environment = route_arm_environment_with_receiver(vm, candidates, arm, generics, receiver_type, context)?;
        contracts.push(checked_route_arm_as(vm, arm, environment, selector, arguments, context, origin)?);
    }
    match select_least_arm(candidates.len(), &[0], &mut |rank: u16, _: u16| {
        if contracts[usize::from(rank)].is_some() {
            Admission::Admits
        } else {
            Admission::Rejects
        }
    }) {
        LeastArm::Selected(rank) => {
            let rank = usize::from(rank);
            Ok(Some((candidates[rank], contracts[rank].take().expect("selected admitted arm"))))
        }
        LeastArm::Miss(_) => Ok(None),
        _ => Err(RuntimeError::Internal("instantiated route has an invalid canonical arm set".into()).into()),
    }
}

/// Shared observational selection for MethodTable and DynamicRoute. The
/// captured arm set determines the selection domain, never the current receiver.
fn resolve_observed_methods(
    vm: &mut VM,
    selector: Value,
    behavior: Option<ClassId>,
    candidates: &[(Value, ObjRef)],
    fixed: Option<&[Value]>,
    arguments: &[Value],
) -> PhResult<Value> {
    if candidates.is_empty() {
        return Ok(vm.none_value());
    }
    let methods = candidates.iter().map(|(_, method)| *method).collect::<Vec<_>>();
    let exact_selector = vm.decode_selector_value(selector).ok_or_else(|| RuntimeError::Type {
        expected: "Selector",
        found: selector.type_name(),
    })?;
    let receiver_type = methods
        .first()
        .and_then(|&method| proxy_stub_receiver_type(vm, method))
        .or_else(|| behavior.and_then(|class| crate::typing::runtime_conformance::class_behavior_runtime_type(vm, class)));
    let generics = match fix_descriptor_route_generics(vm, &methods, fixed, receiver_type, &exact_selector, arguments, "reflected route resolution")? {
        GenericPhase::Fixed(generics) => generics,
        GenericPhase::Instantiation(_) | GenericPhase::Inference(_) => return Ok(vm.none_value()),
    };
    let actuals = project_descriptors(vm, arguments, "reflected route resolution")?;
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        vm.stack.push(selector);
        // Instantiate each arm under the one fixed G before any admission
        // tests. The least-arm kernel retains canonical order; a single
        // aggregate contract predicate is sufficient for an Option result.
        let mut admissions = Vec::with_capacity(candidates.len());
        for &(_, method) in candidates {
            let Ok(environment_id) = route_arm_environment_with_receiver(vm, &methods, method, &generics, receiver_type, "reflected route resolution") else {
                admissions.push(false);
                continue;
            };
            let environment = vm
                .runtime_type_environments
                .get(environment_id)
                .cloned()
                .ok_or_else(|| RuntimeError::Internal("observed arm environment is missing".into()))?;
            let leaf = inherited_alias_leaf(vm, method).unwrap_or(method);
            let contract = argument_contract(vm, leaf, &environment, &exact_selector, actuals.len(), true)?;
            let mut admitted = match contract {
                Some(contract) => descriptor_contract_admits(vm, &contract, &exact_selector, &actuals)?,
                None => false,
            };
            if admitted {
                admitted = crate::typing::runtime_conformance::resolve_runtime_conformance_environment(
                    vm,
                    method,
                    None,
                    environment_id,
                    crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                    "reflected route resolution",
                )
                .is_ok();
            }
            admissions.push(admitted);
        }
        let rank = match select_least_arm(candidates.len(), &[0], &mut |rank: u16, _: u16| {
            if admissions[usize::from(rank)] {
                Admission::Admits
            } else {
                Admission::Rejects
            }
        }) {
            LeastArm::Selected(rank) => usize::from(rank),
            LeastArm::Miss(_) => return Ok(vm.none_value()),
            _ => return Err(RuntimeError::Internal("observed route has an invalid canonical arm set".into()).into()),
        };
        let method_descriptor = candidates[rank].0;
        let signature = instantiated_selection_signature(vm, &methods, methods[rank], method_descriptor, &generics, receiver_type)?;
        vm.stack.push(signature);
        vm.stack.push(method_descriptor);
        let reified = reify_generics(vm, &generics, "reflected route resolution")?;
        let type_arguments = positional_pack(vm, reified)?;
        vm.stack.push(type_arguments);
        let selection = vm.construct_registered_data_named(
            &dynamic_route_declaration("MethodSelectionDescriptor"),
            [
                ("method", method_descriptor),
                ("selector", selector),
                ("typeArguments", type_arguments),
                ("signature", signature),
            ],
        )?;
        vm.stack.push(selection);
        if fixed.is_some() {
            return Ok(selection.wrap_some()?);
        }
        let resolution = vm.construct_registered_data_named(
            &dynamic_route_declaration("MethodResolution"),
            [("selection", selection), ("inferredTypeArguments", type_arguments)],
        )?;
        vm.stack.push(resolution);
        Ok(resolution.wrap_some()?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Observes exact declared arms; symbolic rest declarations are not expanded.
#[telos_native_macros::primitive(MethodTable, "lookup(_)", types = "(Selector) -> Unknown", effects = [reflection])]
pub fn method_table_lookup(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = selector_argument(vm, args, "lookup(_)")?;
    let entries = method_table_entries(vm, receiver)?;
    let candidates = table_candidates(vm, &entries, table_selection_arms(vm, receiver)?, &selector, false)?;
    positional_pack(vm, candidates.into_iter().map(|(descriptor, _)| descriptor).collect())
}

fn resolve_method_table(vm: &mut VM, receiver: &Value, selector_value: Value, fixed: Option<&[Value]>, arguments: &[Value]) -> PhResult<Value> {
    let selector = vm.decode_selector_value(selector_value).ok_or_else(|| RuntimeError::Type {
        expected: "Selector",
        found: selector_value.type_name(),
    })?;
    let entries = method_table_entries(vm, receiver)?;
    let methods = table_selection_arms(vm, receiver)?;
    let behavior = table_selection_behavior(vm, receiver);
    let mut candidates = table_candidates(vm, &entries, methods, &selector, false)?;
    if candidates.is_empty() {
        candidates = table_candidates(vm, &entries, methods, &selector, true)?;
    }
    resolve_observed_methods(vm, selector_value, behavior, &candidates, fixed, arguments)
}

#[telos_native_macros::primitive(MethodTable, "resolve(_,typeArguments,for)", types = "(Selector, typeArguments: Unknown, for: Unknown) -> Unknown", effects = [reflection])]
pub fn method_table_resolve(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [selector, fixed, arguments] = args else {
        return Err(RuntimeError::Arity {
            signature: "MethodTable#resolve(_:typeArguments:for:)",
            expected: 3,
            found: args.len(),
        }
        .into());
    };
    let fixed = pack_positionals(vm, *fixed, "PositionalPack<TypeDescriptor>")?;
    let arguments = pack_positionals(vm, *arguments, "PositionalPack<TypeDescriptor>")?;
    resolve_method_table(vm, receiver, *selector, Some(&fixed), &arguments)
}

#[telos_native_macros::primitive(MethodTable, "resolveDynamic(_,for)", types = "(Selector, for: Unknown) -> Unknown", effects = [reflection])]
pub fn method_table_resolve_dynamic(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [selector, arguments] = args else {
        return Err(RuntimeError::Arity {
            signature: "MethodTable#resolveDynamic(_:for:)",
            expected: 2,
            found: args.len(),
        }
        .into());
    };
    let arguments = pack_positionals(vm, *arguments, "PositionalPack<TypeDescriptor>")?;
    resolve_method_table(vm, receiver, *selector, None, &arguments)
}
