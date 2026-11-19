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
//! predicates are certified G-erased nominal sets, so the selected arm is the
//! one ordinary dispatch selects.
//!
//! # Explicitly unavailable surfaces
//!
//! Method and route arm contracts now use the source-owned descriptor reifier;
//! `DynamicRoute.descriptor` synthesizes exact route descriptors when a
//! producer did not cache one. Remaining unavailable operations are kept
//! explicit rather than approximated:
//!
//! * `TypeDescriptor.surface(viewedFrom:)` and viewer-relative subtype checks
//!   still need an authority-filtered semantic surface query.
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
use crate::heap::{ClassId, DynamicRouteSnapshot, ObjRef, Object, RouteReflectionObject, RouteReflectionPayload, RouteView};
use crate::method::RuntimeAccessOrigin;
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorSlot};
use telos_modules::identity::ModuleId;
use telos_semantic::identity::DeclarationId;
use telos_semantic::route_kernel::{Admission, LeastArm, select_least_arm};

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
    vm.get_data_component(value, ordinal as u32).ok()
}

fn not_implemented(signature: &str, needs: &str) -> crate::error::PhError {
    RuntimeError::Message(format!("{signature} is not implemented yet: it needs {needs}")).into()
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
pub(crate) fn alloc_view(vm: &mut VM, class: ClassId, elements: Vec<Value>) -> Value {
    let backing: Arc<[Value]> = elements.into();
    alloc_object(vm, class, RouteReflectionPayload::View(RouteView::new(backing)))
}

/// Allocates a `DynamicMethod` handle for a captured arm `method`.
pub(crate) fn alloc_dynamic_method(vm: &mut VM, method: ObjRef, route: Value) -> Value {
    let class = vm.universe.classes.dynamic_method_class;
    alloc_object(vm, class, RouteReflectionPayload::DynamicMethod { method, route })
}

/// Acquires a frozen `DynamicRoute` over captured arm `methods` (canonical arm
/// order, route head excluded).
///
/// The `DynamicMethodView` is built here once so later `methods` queries do not
/// allocate. `descriptor` is the table-scoped `RouteSetDescriptor` when the
/// producer could reify one.
pub(crate) fn alloc_dynamic_route(
    vm: &mut VM,
    selector: Value,
    descriptor: Option<Value>,
    methods: Vec<ObjRef>,
    declaration_route: Option<Value>,
) -> PhResult<Value> {
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        vm.stack.push(selector);
        let mut handles = Vec::with_capacity(methods.len());
        for method in &methods {
            let method_route = match declaration_route {
                Some(route) => route,
                None => dispatch_route_for_method(vm, *method)?,
            };
            vm.stack.push(method_route);
            let handle = alloc_dynamic_method(vm, *method, method_route);
            vm.stack.push(handle);
            handles.push(handle);
        }
        let view_class = vm.universe.classes.dynamic_method_view_class;
        let methods_view = alloc_view(vm, view_class, handles);
        vm.stack.push(methods_view);
        let snapshot = DynamicRouteSnapshot {
            selector,
            descriptor,
            methods: methods.into(),
            methods_view,
            declaration_route,
            world_version: vm.world_version,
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
    let result = crate::product::finish_pack_value(vm, values, Vec::new());
    vm.stack.truncate(rooted);
    result
}

fn pack_positionals(vm: &VM, value: Value, expected: &'static str) -> PhResult<Vec<Value>> {
    let view = vm.pack_view_value(value).ok_or_else(|| RuntimeError::Type {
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
            if include_inherited && !exact_seen.insert(selector_text.clone()) {
                continue;
            }
            let arms = match binding {
                crate::vm::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms
                    .iter()
                    .copied()
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| RuntimeError::Internal(format!("typed route `{selector_text}` has an uninstalled arm")))?,
                crate::vm::dispatch_world::WorldMethodBinding::Direct(method) => vec![method],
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
            .map(|(base, binding)| (vm.resolve_symbol(base).to_owned(), binding.head()))
            .collect::<Vec<_>>();
        rest.sort_by(|left, right| left.0.cmp(&right.0));
        for (base, method) in rest {
            if include_inherited && !rest_seen.insert(base.clone()) {
                continue;
            }
            if vm.authorize_method_access_as(method, authority.0, authority.1).is_ok() {
                let encoded = vm.resolve_symbol(vm.heap.method(method).signature.selector).to_owned();
                captured.push((encoded, u16::MAX, method));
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

/// Acquires a pack-backed `MethodTable` over methods visible to `authority`.
pub(crate) fn alloc_method_table(
    vm: &mut VM,
    behavior: ClassId,
    include_inherited: bool,
    authority: (Option<ClassId>, RuntimeAccessOrigin),
) -> PhResult<Value> {
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        let methods = visible_methods(vm, behavior, include_inherited, authority)?;
        let mut handles = Vec::with_capacity(methods.len());
        for method in methods {
            let route = dispatch_route_for_method(vm, method)?;
            vm.stack.push(route);
            let handle = alloc_dynamic_method(vm, method, route);
            vm.stack.push(handle);
            handles.push(handle);
        }
        let entries = positional_pack(vm, handles)?;
        vm.stack.push(entries);
        vm.construct_registered_data_named(&dynamic_route_declaration("MethodTable"), [("entries", entries)])
            .map_err(Into::into)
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
    pack_positionals(vm, entries, "PositionalPack<DynamicMethod>")
}

fn dynamic_method_parts(vm: &VM, value: Value) -> Option<(ObjRef, Value)> {
    let id = value.as_obj()?;
    let object = vm.heap.try_get(id)?;
    let Object::RouteReflection(object) = object else { return None };
    if object.class != vm.universe.classes.dynamic_method_class {
        return None;
    }
    match &object.payload {
        RouteReflectionPayload::DynamicMethod { method, route } => Some((*method, *route)),
        _ => None,
    }
}

/// Reads the captured method and declaration route from a `DynamicMethod`
/// receiver, preserving the public receiver type error for direct native calls.
fn dynamic_method_parts_checked(vm: &VM, receiver: &Value) -> PhResult<(ObjRef, Value)> {
    let class = vm.universe.classes.dynamic_method_class;
    match &route_object(vm, receiver, "DynamicMethod", class)?.payload {
        RouteReflectionPayload::DynamicMethod { method, route } => Ok((*method, *route)),
        _ => Err(RuntimeError::Internal("DynamicMethod object does not carry a method payload".into()).into()),
    }
}

/// Exact semantic callable metadata attached to a live method object.
fn method_callable_signature_ref(vm: &VM, method: ObjRef) -> PhResult<crate::typing::handle::RuntimeCallableSignatureRef> {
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

/// Materializes the source-owned callable signature for one exact method.
fn reify_method_signature(vm: &mut VM, method: ObjRef) -> PhResult<Value> {
    let handle = method_callable_signature_ref(vm, method)?;
    crate::typing::descriptor_materialize::reify_callable_signature(vm, handle)
        .map_err(|error| RuntimeError::Message(format!("method signature cannot be reified exactly: {error:?}")).into())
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
        crate::method::MethodKind::Primitive(_) | crate::method::MethodKind::Closure(_) => {}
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
        _ => crate::product::finish_pack_value(vm, signatures.clone(), Vec::new())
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
    let base = vm.case_payload_at(route, 0).ok()?.symbol_value()?;
    let shape = vm.case_payload_at(route, 1).ok()?;
    let shape_owner = routes_declaration("ParameterShape");
    let count = data_component(vm, shape, &shape_owner, "positionalCount")?.as_int()?;
    let positional_open = variant_name(vm, data_component(vm, shape, &shape_owner, "positionalTail")?)? == "Open";
    let labeled_open = variant_name(vm, data_component(vm, shape, &shape_owner, "labeledTail")?)? == "Open";
    let fixed_labels = vm
        .pack_view_value(data_component(vm, shape, &shape_owner, "labels")?)?
        .positionals()
        .into_iter()
        .map(|label| label.symbol_value().map(|symbol| vm.resolve_symbol(symbol).to_string()))
        .collect::<Option<Vec<_>>>()?;
    if !matches!(&selector.base, SelectorBase::Named(name) if *name == vm.resolve_symbol(base)) || selector.kind != SelectorKind::Method {
        return Some(false);
    }
    let positional = selector.slots.iter().filter(|slot| matches!(slot, SelectorSlot::Positional)).count() as i64;
    let labels = selector
        .slots
        .iter()
        .filter_map(|slot| match slot {
            SelectorSlot::Label(label) => Some(label.clone()),
            SelectorSlot::Positional => None,
        })
        .collect::<Vec<_>>();
    let positional_ok = if positional_open { positional >= count } else { positional == count };
    let labels_ok = if labeled_open {
        labels.starts_with(&fixed_labels)
    } else {
        labels == fixed_labels
    };
    Some(positional_ok && labels_ok)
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
/// specialized to the requested selector: a one-arm `SurfaceEntry` whose route
/// is the declaration contract, with the original `RestMethod` route retained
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
        for rest in rest_entries.iter().copied() {
            let component = |name: &str| data_component(vm, rest, &rest_owner, name);
            let route = component("route").ok_or_else(|| RuntimeError::Internal("RestSurfaceEntry lost its route".into()))?;
            if rest_route_accepts(vm, route, &selector) != Some(true) {
                continue;
            }
            let field = |name: &str| component(name).ok_or_else(|| RuntimeError::Internal(format!("RestSurfaceEntry lost its {name}")));
            let (presence, declaration, routable, is_final) = (field("presence")?, field("declaration")?, field("routable")?, field("isFinal")?);
            vm.stack.extend([route, presence, declaration]);
            let routes = positional_pack(vm, vec![declaration]).map_err(|error| RuntimeError::Message(format!("surface route pack failed: {error:?}")))?;
            vm.stack.push(routes);
            let specialized = vm.construct_registered_data_named(
                &routes_declaration("SurfaceEntry"),
                [
                    ("selector", requested),
                    ("presence", presence),
                    ("routes", routes),
                    ("routable", routable),
                    ("isFinal", is_final),
                ],
            )?;
            vm.stack.push(specialized);
            let resolved = vm.construct_registered_data_named(&resolution, [("entry", specialized), ("declarationRoute", route)])?;
            return resolved.wrap_some();
        }
        Ok(vm.none_value())
    })();
    vm.stack.truncate(rooted);
    Ok(outcome?)
}

// ---------------------------------------------------------------------------
// TypeDescriptor.surface, of, reflect, isSubtype
// ---------------------------------------------------------------------------

/// Behavioral surface of a type descriptor visible to `viewer`.
///
/// Callable signatures are reifiable; the remaining blocker is the
/// authority-filtered semantic surface lookup for the requested viewer.
#[telos_native_macros::primitive(TypeDescriptor, "surface(viewedFrom)")]
pub fn type_descriptor_surface(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "TypeDescriptor#surface(viewedFrom:)",
        "data-based CallableSignature reification and a viewer-scoped semantic surface lookup",
    ))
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

/// Viewer-relative subtype relation through the public surface.
///
/// Placeholder: viewer-scoped subtype checking requires a semantic surface
/// lookup with authority filtering, not yet available at runtime.
#[telos_native_macros::primitive(TypeDescriptor, "isSubtype(of,viewedFrom)")]
pub fn type_descriptor_is_subtype(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "TypeDescriptor#isSubtype(of:viewedFrom:)",
        "viewer-scoped semantic surface lookup for subtype checking",
    ))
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
    reify_method_signature(vm, method)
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

/// Fixes the captured arm's own `G` for one checked invocation and returns the
/// interned type environment to activate it under.
///
/// A non-empty `message.typeArguments` is carried fixed-`G` and is validated,
/// never re-inferred; otherwise `G` is inferred once from the exact runtime
/// types of the argument values through the shared Dynamic-`G` kernel
/// (DSP-DYNAMIC-INFER-SHARED). Each non-rest argument is then checked against
/// its declared parameter type with `G` substituted (DSP-DYNAMIC-ENTRY-CHECKED);
/// missing membership evidence is an explicit error, never an admission.
/// Monomorphic arms keep the empty environment.
fn captured_generic_environment(vm: &mut VM, method: ObjRef, _message: Value, arguments: &[Value]) -> PhResult<crate::typing::RuntimeTypeEnvironmentId> {
    const CONTEXT: &str = "DynamicMethod#invoke(_:on:)";
    method_generic_environment(vm, method, None, arguments, CONTEXT)
}

/// Fixes one method's generic environment using the shared inference kernel.
/// Supplying an empty vector is an explicit monomorphic instantiation.
pub(crate) fn method_generic_environment(
    vm: &mut VM,
    method: ObjRef,
    supplied: Option<Vec<crate::typing::RuntimeTypeRef>>,
    arguments: &[Value],
    context: &str,
) -> PhResult<crate::typing::RuntimeTypeEnvironmentId> {
    let generics = fix_route_generics(vm, &[method], supplied, arguments, context)?;
    Ok(instantiate_route_arm(vm, &[method], method, &generics, arguments, context)?.environment)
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
    arguments: &[Value],
    context: &str,
) -> PhResult<Box<[crate::typing::RuntimeTypeRef]>> {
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
    match solve_route_generics(vm, candidates, binder, supplied, &actuals, context)? {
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

/// Instantiates `arm` (one of `candidates`) under fixed `generics` and checks
/// every evaluated argument against its instantiated parameter type.
pub(crate) fn instantiate_route_arm(
    vm: &mut VM,
    candidates: &[ObjRef],
    arm: ObjRef,
    generics: &[crate::typing::RuntimeTypeRef],
    arguments: &[Value],
    context: &str,
) -> PhResult<InstantiatedArm> {
    // An arm reached during its declaring module's initializer may not have
    // its callable metadata bound yet; its templates come from that metadata.
    vm.ensure_method_semantics(arm)?;
    let binder = candidate_binder(vm, candidates)?;
    let position = candidates
        .iter()
        .position(|candidate| *candidate == arm)
        .ok_or_else(|| RuntimeError::Internal(format!("{context}: selected arm is not a route candidate")))?;
    let environment = if binder.signature.is_none() {
        crate::typing::RuntimeTypeEnvironment::new(Vec::new())
    } else {
        let parameters = binder.arm_binders.get(position).cloned().unwrap_or_default();
        if parameters.len() != generics.len() {
            return Err(RuntimeError::Message(format!("{context}: fixed type arguments do not match the selected arm binder")).into());
        }
        crate::typing::RuntimeTypeEnvironment::new(parameters.into_iter().zip(generics.iter().copied()).collect())
    };
    let mut argument_types = vec![None; arguments.len()];
    for (slot, template) in arm_templates(vm, arm) {
        let Some(argument) = arguments.get(slot).copied() else {
            continue;
        };
        let declared = crate::typing::instantiate_type_recipe(
            crate::typing::RuntimeTypeRecipe::Template(template),
            &environment,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
        .ok_or_else(|| {
            RuntimeError::Message(format!(
                "{context}: parameter {slot} type cannot be instantiated under the fixed generic arguments"
            ))
        })?;
        match reflected_value_membership(vm, argument, declared) {
            ReflectedMembership::Member => {}
            ReflectedMembership::NotMember => {
                return Err(RuntimeError::Message(format!("{context}: argument {slot} does not satisfy its declared parameter type")).into());
            }
            ReflectedMembership::Unavailable => {
                return Err(RuntimeError::Message(format!(
                    "{context}: argument {slot} entry check requires runtime membership evidence for its instantiated parameter type"
                ))
                .into());
            }
        }
        argument_types[slot] = Some(declared);
    }
    let result_type = match arm_result_template(vm, arm) {
        Some(template) => Some(
            crate::typing::instantiate_type_recipe(
                crate::typing::RuntimeTypeRecipe::Template(template),
                &environment,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            )
            .ok_or_else(|| RuntimeError::Message(format!("{context}: result type cannot be instantiated under the fixed generic arguments")))?,
        ),
        None => None,
    };
    Ok(InstantiatedArm {
        environment: vm.runtime_type_environments.intern(environment),
        argument_types: argument_types.into_boxed_slice(),
        result_type,
    })
}

/// Declared contract of one route arm under fixed `generics`, without any
/// argument values.
///
/// Returns the instantiated parameter types by selector slot (`None` for a
/// rest lane or an unpublished slot) and the instantiated declared result
/// (`None` when unpublished). Unlike [`instantiate_route_arm`] it checks no
/// evaluated argument, so it describes arms that were not selected.
pub(crate) fn instantiate_route_arm_contract(
    vm: &mut VM,
    candidates: &[ObjRef],
    arm: ObjRef,
    generics: &[crate::typing::RuntimeTypeRef],
    arity: usize,
    context: &str,
) -> PhResult<(Box<[Option<crate::typing::RuntimeTypeRef>]>, Option<crate::typing::RuntimeTypeRef>)> {
    vm.ensure_method_semantics(arm)?;
    let binder = candidate_binder(vm, candidates)?;
    let position = candidates
        .iter()
        .position(|candidate| *candidate == arm)
        .ok_or_else(|| RuntimeError::Internal(format!("{context}: arm is not a route candidate")))?;
    let environment = if binder.signature.is_none() {
        crate::typing::RuntimeTypeEnvironment::new(Vec::new())
    } else {
        let parameters = binder.arm_binders.get(position).cloned().unwrap_or_default();
        if parameters.len() != generics.len() {
            return Err(RuntimeError::Message(format!("{context}: fixed type arguments do not match the arm binder")).into());
        }
        crate::typing::RuntimeTypeEnvironment::new(parameters.into_iter().zip(generics.iter().copied()).collect())
    };
    let mut argument_types = vec![None; arity];
    for (slot, template) in arm_templates(vm, arm) {
        if slot >= arity {
            continue;
        }
        argument_types[slot] = crate::typing::instantiate_type_recipe(
            crate::typing::RuntimeTypeRecipe::Template(template),
            &environment,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        );
    }
    let result_type = arm_result_template(vm, arm).and_then(|template| {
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
    if binder.signature.is_none() {
        return None;
    }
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
#[telos_native_macros::primitive(DynamicMethod, "invoke(_,on)", types = "<TSel, A, R>(Message<TSel, A, R>, on: Any) -> R where TSel <: Selector, A <: Pack<***: Any>", effects = [reflection])]
pub fn dynamic_method_invoke(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if args.len() != 2 {
        return Err(RuntimeError::Arity {
            signature: "DynamicMethod#invoke(_:on:)",
            expected: 2,
            found: args.len(),
        }
        .into());
    }
    let (method, declaration_route) = dynamic_method_parts_checked(vm, receiver).map_err(crate::error::VmDriveError::classify)?;
    let message = args[0];
    let target = args[1];

    if vm.typing_registry.method_is_conditional(method) {
        return Err(RuntimeError::Message(
            "DynamicMethod#invoke cannot execute a detached conditional member without its receiver-applicability environment".into(),
        )
        .into());
    }
    if !vm.method_receiver_nominally_compatible(method, target) {
        return Err(RuntimeError::Message("DynamicMethod receiver does not satisfy the captured holder bound".into()).into());
    }

    let expected_result = vm.message_runtime_type_arguments(message)?.map(|(_, _, result)| result);
    let (selector_symbol, physical_arguments) = vm.message_physical_invocation(message)?;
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
    if !captured_method_admits_values(vm, method, &physical_arguments)? {
        return Err(RuntimeError::Message("DynamicMethod captured arm does not admit the Message argument values".into()).into());
    }
    let type_environment = captured_generic_environment(vm, method, message, &physical_arguments).map_err(crate::error::VmDriveError::classify)?;

    let viewer_module = vm.current_viewer_module();
    let result = vm.invoke_captured_method_with_selector(
        method,
        target,
        selector_symbol,
        &physical_arguments,
        type_environment,
        crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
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

/// Exact executable arm methods, aligned with the descriptor arm order.
#[telos_native_macros::primitive(DynamicRoute, "methods")]
pub fn dynamic_route_methods(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(route_snapshot(vm, receiver)?.methods_view)
}

/// Class a `TypeDescriptor` argument denotes for nominal admission, when it is
/// a ground nominal type (`Applied`), a singleton value, or `Top`.
fn descriptor_class(vm: &VM, descriptor: Value) -> Option<ClassId> {
    match variant_name(vm, descriptor)?.as_str() {
        "Applied" => {
            let head = vm.case_payload_at(descriptor, 0).ok()?;
            let owner = universe_declaration(&["reflect", "type_descriptor"], "TypeConstructor");
            let name = data_component(vm, head, &owner, "name")?.symbol_value()?;
            let module = data_component(vm, head, &owner, "module")?.as_obj()?;
            vm.heap.module(module).get(name)?.as_obj()
        }
        "Singleton" => Some(vm.case_payload_at(descriptor, 0).ok()?.class(vm)),
        "Top" => Some(vm.universe.classes.any_class),
        _ => None,
    }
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

/// Checks the already-captured method's own typed-arm predicates against
/// runtime values without selecting a sibling arm.
fn captured_method_admits_values(vm: &VM, method: ObjRef, arguments: &[Value]) -> Result<bool, RuntimeError> {
    match vm.heap.method(method).route.as_deref() {
        None => Ok(true),
        Some(crate::method::MethodRoute::Arm(runtime)) => {
            if !runtime.is_complete() {
                return Err(RuntimeError::Internal("captured typed route arm predicates are not initialized".into()));
            }
            for (slot, predicate) in &runtime.slots {
                let value = *arguments
                    .get(usize::from(*slot))
                    .ok_or_else(|| RuntimeError::Internal("captured typed route predicate slot exceeds message arity".into()))?;
                let admits = match predicate {
                    crate::method::RuntimeRoutePredicate::Always => true,
                    crate::method::RuntimeRoutePredicate::NominalAnyOf { first, rest } => std::iter::once(first)
                        .chain(rest.iter())
                        .any(|class| crate::typing::membership::value_in_class_ancestry(vm, value, *class)),
                };
                if !admits {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Some(crate::method::MethodRoute::Head { .. }) => Err(RuntimeError::Internal("DynamicMethod cannot directly wrap a route head".into())),
    }
}

/// Outcome of selecting an arm of a frozen route for descriptor arguments.
enum ArmChoice {
    /// The arm with this canonical rank was selected.
    Selected(usize),
    /// Every arm was rejected at the frontier slot.
    NoAdmittingArm,
}

/// Selects the least admitting captured arm for `arguments` through the I2
/// selection core. The captured arm rank indexes `methods` directly.
fn choose_methods(vm: &VM, methods: &[ObjRef], arguments: &RouteView) -> Result<ArmChoice, RuntimeError> {
    let mut runtimes = Vec::with_capacity(methods.len());
    for method in methods {
        match vm.heap.method(*method).route.as_deref() {
            Some(crate::method::MethodRoute::Arm(runtime)) => runtimes.push(runtime),
            // A plain method is a one-arm route with nothing to discriminate.
            _ if methods.len() == 1 => return Ok(ArmChoice::Selected(0)),
            _ => return Err(RuntimeError::Internal("captured route arm lost its predicate table".into())),
        }
    }
    let mut slots = runtimes
        .first()
        .map(|runtime| runtime.slots.iter().map(|(slot, _)| *slot).collect::<Vec<_>>())
        .unwrap_or_default();
    slots.sort_unstable();
    let classes = arguments.iter().map(|argument| descriptor_class(vm, argument)).collect::<Vec<_>>();
    let mut oracle = |rank: u16, slot: u16| {
        let Some((_, predicate)) = runtimes[usize::from(rank)].slots.iter().find(|(candidate, _)| *candidate == slot) else {
            return Admission::Undecided;
        };
        match predicate {
            crate::method::RuntimeRoutePredicate::Always => Admission::Admits,
            crate::method::RuntimeRoutePredicate::NominalAnyOf { first, rest } => match classes.get(usize::from(slot)).copied().flatten() {
                None => Admission::Undecided,
                Some(class) => {
                    if std::iter::once(first)
                        .chain(rest.iter())
                        .any(|candidate| class_in_ancestry(vm, class, *candidate))
                    {
                        Admission::Admits
                    } else {
                        Admission::Rejects
                    }
                }
            },
        }
    };
    match select_least_arm(runtimes.len(), &slots, &mut oracle) {
        LeastArm::Selected(rank) => Ok(ArmChoice::Selected(usize::from(rank))),
        LeastArm::Miss(_) => Ok(ArmChoice::NoAdmittingArm),
        LeastArm::Undecided { .. } => Err(RuntimeError::Message(
            "route arm admission is undecidable for these argument descriptors: only ground nominal descriptors are supported".into(),
        )),
        LeastArm::Invalid(_) => Err(RuntimeError::Internal("captured route has an unselectable shape".into())),
    }
}

/// Selects the least admitting arm of one frozen DynamicRoute.
fn choose_arm(vm: &VM, snapshot: &DynamicRouteSnapshot, arguments: &RouteView) -> Result<ArmChoice, RuntimeError> {
    choose_methods(vm, &snapshot.methods, arguments)
}

/// Returns the already-captured `DynamicMethod` handle aligned with an arm.
fn snapshot_method_handle(vm: &VM, snapshot: &DynamicRouteSnapshot, rank: usize) -> PhResult<Value> {
    let class = vm.universe.classes.dynamic_method_view_class;
    let view = view_of(vm, &snapshot.methods_view, "DynamicMethodView", class)?;
    view.get(rank)
        .ok_or_else(|| RuntimeError::Internal(format!("captured DynamicMethodView has no handle for arm rank {rank}")).into())
}

/// Bare `Object` instance standing in for an opaque failure descriptor.
fn opaque_failure(vm: &mut VM) -> Value {
    let class = vm.universe.classes.object_class;
    Value::obj(vm.allocate_class_instance(class))
}

fn type_view_argument(vm: &VM, args: &[Value], index: usize, signature: &'static str, class: ClassId, expected: &'static str) -> PhResult<RouteView> {
    let argument = args.get(index).ok_or(RuntimeError::Arity {
        signature,
        expected: index + 1,
        found: args.len(),
    })?;
    view_of(vm, argument, expected, class)
}

/// Resolves with already-fixed generic arguments using the shared route kernel.
///
/// Phases are disjoint and ordered: a supplied generic argument list is
/// validated first (`GenericInstantiationFailure`), then the I2 selection core
/// picks the least admitting arm (`NoAdmittingArm` when none), and the selected
/// arm rank indexes the captured methods directly. The supplied `G` is
/// validated against the arms' uniform binder by the shared kernel.
#[telos_native_macros::primitive(DynamicRoute, "resolve(typeArguments,for)")]
pub fn dynamic_route_resolve(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let snapshot = route_snapshot(vm, receiver)?;
    let type_arguments = type_view_argument(
        vm,
        args,
        0,
        "resolve(typeArguments:for:)",
        vm.universe.classes.type_argument_view_class,
        "TypeArgumentView",
    )?;
    let arguments = type_view_argument(
        vm,
        args,
        1,
        "resolve(typeArguments:for:)",
        vm.universe.classes.type_descriptor_view_class,
        "TypeDescriptorView",
    )?;
    let owner = routes_declaration("RouteMethodSelection");
    let fixed = type_arguments.iter().collect::<Vec<Value>>();
    let descriptors = arguments.iter().collect::<Vec<Value>>();
    match fix_descriptor_route_generics(vm, &snapshot.methods, Some(&fixed), &descriptors, "DynamicRoute#resolve(typeArguments:for:)")? {
        GenericPhase::Fixed(_) => {}
        GenericPhase::Instantiation(_) | GenericPhase::Inference(_) => {
            let failure = opaque_failure(vm);
            return Ok(construct_variant(vm, &owner, "GenericInstantiationFailure", vec![failure])?);
        }
    }
    match choose_arm(vm, &snapshot, &arguments)? {
        ArmChoice::Selected(rank) => {
            let method = snapshot_method_handle(vm, &snapshot, rank)?;
            vm.stack.push(method);
            let selected = construct_variant(vm, &owner, "Selected", vec![method]);
            vm.stack.pop();
            Ok(selected?)
        }
        ArmChoice::NoAdmittingArm => {
            let failure = opaque_failure(vm);
            Ok(construct_variant(vm, &owner, "NoAdmittingArm", vec![failure])?)
        }
    }
}

/// Infers Dynamic generic arguments, then resolves through the shared kernel.
///
/// Inference precedes arm selection and never retries another `G` after a
/// no-arm result. The inferred `G` is returned with the selected arm.
#[telos_native_macros::primitive(DynamicRoute, "resolveDynamic(for)")]
pub fn dynamic_route_resolve_dynamic(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let snapshot = route_snapshot(vm, receiver)?;
    let arguments = type_view_argument(
        vm,
        args,
        0,
        "resolveDynamic(for:)",
        vm.universe.classes.type_descriptor_view_class,
        "TypeDescriptorView",
    )?;
    let owner = routes_declaration("DynamicRouteResolution");
    let descriptors = arguments.iter().collect::<Vec<Value>>();
    let generics = match fix_descriptor_route_generics(vm, &snapshot.methods, None, &descriptors, "DynamicRoute#resolveDynamic(for:)")? {
        GenericPhase::Fixed(generics) => generics,
        GenericPhase::Inference(_) | GenericPhase::Instantiation(_) => {
            let failure = opaque_failure(vm);
            return Ok(construct_variant(vm, &owner, "GenericInferenceFailure", vec![failure])?);
        }
    };
    match choose_arm(vm, &snapshot, &arguments)? {
        ArmChoice::Selected(rank) => {
            let rooted = vm.stack.len();
            let method = snapshot_method_handle(vm, &snapshot, rank)?;
            vm.stack.push(method);
            let reified = match reify_generics(vm, &generics, "DynamicRoute#resolveDynamic(for:)") {
                Ok(reified) => reified,
                Err(error) => {
                    vm.stack.truncate(rooted);
                    return Err(error.into());
                }
            };
            let view_class = vm.universe.classes.type_argument_view_class;
            let inferred = alloc_view(vm, view_class, reified);
            vm.stack.push(inferred);
            let selected = construct_variant(vm, &owner, "Selected", vec![method, inferred]);
            vm.stack.truncate(rooted);
            Ok(selected?)
        }
        ArmChoice::NoAdmittingArm => {
            let failure = opaque_failure(vm);
            Ok(construct_variant(vm, &owner, "NoAdmittingArm", vec![failure])?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{alloc_dynamic_method, dispatch_route_for_method, dynamic_method_kind, dynamic_method_route, variant_name};
    use crate::heap::{Object, lookup_method_in_hierarchy};
    use crate::value::Value;
    use crate::vm::VM;

    #[test]
    fn dynamic_method_reflects_its_captured_route_and_kind() {
        let mut vm = VM::new();
        let selector = vm.get_or_intern("toString");
        let method = lookup_method_in_hierarchy(&vm.heap, vm.universe.classes.object_class, selector).expect("Object#toString is installed");
        let route = dispatch_route_for_method(&mut vm, method).expect("route descriptor is constructible");
        let dynamic_method = alloc_dynamic_method(&mut vm, method, route);

        assert_eq!(dynamic_method_route(&mut vm, &dynamic_method, &[]).expect("route getter"), route);
        let kind = dynamic_method_kind(&mut vm, &dynamic_method, &[]).expect("kind getter");
        assert_eq!(variant_name(&vm, kind).as_deref(), Some("Primitive"));

        let wrong_receiver = Value::int(1);
        let error = dynamic_method_route(&mut vm, &wrong_receiver, &[]).expect_err("receiver is not a DynamicMethod");
        assert!(error.to_string().contains("expected DynamicMethod"));

        let module = vm.create_module("route_reflection", "module_projection_kind");
        let projection_selector = vm.get_or_intern("child");
        let projection_method = crate::method::MethodObject::new(
            crate::method::Signature::positional(projection_selector, crate::method::SignatureKind::Getter),
            crate::method::MethodKind::ModuleProjection(crate::method::ModuleProjection::ModuleGet(module)),
            Some(vm.universe.classes.object_class),
        );
        let projection_method = vm.heap.alloc(Object::Method(Box::new(projection_method)));
        let projection_method = alloc_dynamic_method(&mut vm, projection_method, route);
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

fn method_generic_signature(vm: &VM, method: ObjRef) -> Option<crate::typing::handle::RuntimeGenericSignatureRef> {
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

/// Uninstantiated parameter templates of one arm, by selector slot, up to its
/// first rest lane (rest slots never observe).
fn arm_templates(vm: &VM, method: ObjRef) -> Vec<(usize, crate::typing::RuntimeTypeRef)> {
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
    solve_route_generics(vm, methods, binder, supplied, &actuals, context)
}

/// Shared generic phase over exact runtime types: validates `supplied` when
/// present, otherwise infers `G` once from `actuals` (one type per selector
/// slot) against every candidate arm's templates.
fn solve_route_generics(
    vm: &mut VM,
    methods: &[ObjRef],
    binder: CandidateBinder,
    supplied: Option<Vec<crate::typing::RuntimeTypeRef>>,
    actuals: &[crate::typing::RuntimeTypeRef],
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
            for (slot, template) in arm_templates(vm, *method) {
                if let Some(actual) = actuals.get(slot) {
                    pairs.push((template, *actual));
                }
            }
        }
    }
    let algebra = crate::typing::generic_inference::RuntimeGenericAlgebra::new(
        &mut vm.runtime_typing_context,
        &vm.typing_registry,
        &vm.heap,
        &vm.universe,
        binder.signature,
    )
    .map_err(|error| RuntimeError::Message(format!("{context}: generic binder has no exact runtime algebra: {error:?}")))?;
    let mut algebra = algebra.with_arm_binders(binder.arm_binders);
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

fn exact_methods(entries: &[Value], vm: &VM, selector: &Selector) -> Vec<(Value, ObjRef)> {
    entries
        .iter()
        .copied()
        .filter_map(|handle| {
            let (method, route) = dynamic_method_parts(vm, handle)?;
            (exact_route_selector(vm, route).as_ref() == Some(selector)).then_some((handle, method))
        })
        .collect()
}

fn rest_methods(entries: &[Value], vm: &VM, selector: &Selector) -> Vec<(Value, ObjRef)> {
    entries
        .iter()
        .copied()
        .filter_map(|handle| {
            let (method, route) = dynamic_method_parts(vm, handle)?;
            (rest_route_accepts(vm, route, selector) == Some(true)).then_some((handle, method))
        })
        .collect()
}

/// Returns the exact executable arms captured for `selector`.
#[telos_native_macros::primitive(MethodTable, "lookup(_)", types = "(Selector) -> Unknown", effects = pure)]
pub fn method_table_lookup(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = selector_argument(vm, args, "lookup(_)")?;
    let entries = method_table_entries(vm, receiver)?;
    let handles = exact_methods(&entries, vm, &selector).into_iter().map(|(handle, _)| handle).collect();
    positional_pack(vm, handles)
}

/// Resolves a fixed-generic route over the table's captured method handles.
#[telos_native_macros::primitive(MethodTable, "resolve(_,typeArguments,for)", types = "(Selector, typeArguments: Unknown, for: Unknown) -> Unknown", effects = [reflection])]
pub fn method_table_resolve(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = selector_argument(vm, args, "resolve(_,typeArguments:for:)")?;
    let type_arguments = pack_positionals(
        vm,
        *args.get(1).ok_or(RuntimeError::Arity {
            signature: "resolve(_,typeArguments:for:)",
            expected: 3,
            found: args.len(),
        })?,
        "PositionalPack<TypeDescriptor>",
    )?;
    let arguments = pack_positionals(
        vm,
        *args.get(2).ok_or(RuntimeError::Arity {
            signature: "resolve(_,typeArguments:for:)",
            expected: 3,
            found: args.len(),
        })?,
        "PositionalPack<TypeDescriptor>",
    )?;
    let entries = method_table_entries(vm, receiver)?;
    let exact = exact_methods(&entries, vm, &selector);
    let candidates = if exact.is_empty() { rest_methods(&entries, vm, &selector) } else { exact };
    if candidates.is_empty() {
        return Ok(vm.none_value());
    }
    let methods = candidates.iter().map(|(_, method)| *method).collect::<Vec<_>>();
    // Fixed-G: the supplied instantiation is validated against the uniform
    // binder before any arm is tested; route predicates are G-erased
    // certified nominal sets, so selection itself is the dispatch selection.
    match fix_descriptor_route_generics(vm, &methods, Some(&type_arguments), &arguments, "MethodTable#resolve(_:typeArguments:for:)")? {
        GenericPhase::Fixed(_) => {}
        GenericPhase::Instantiation(failure) => {
            return Err(RuntimeError::Message(format!(
                "MethodTable#resolve(_:typeArguments:for:): generic arguments do not instantiate the route: {failure:?}"
            ))
            .into());
        }
        GenericPhase::Inference(failure) => {
            return Err(RuntimeError::Internal(format!("fixed-G resolution reported an inference failure: {failure:?}")).into());
        }
    }
    let argument_view = RouteView::new(arguments.into());
    let selected = match choose_methods(vm, &methods, &argument_view)? {
        ArmChoice::Selected(rank) => candidates[rank].0,
        ArmChoice::NoAdmittingArm => return Ok(vm.none_value()),
    };
    let rooted = vm.stack.len();
    vm.stack.push(selected);
    let result = selected.wrap_some();
    vm.stack.truncate(rooted);
    Ok(result?)
}

/// Infers `G` once through the shared Dynamic-`G` kernel, then resolves with
/// the inferred arguments and returns them with the selected method.
#[telos_native_macros::primitive(MethodTable, "resolveDynamic(_,for)", types = "(Selector, for: Unknown) -> Unknown", effects = [reflection])]
pub fn method_table_resolve_dynamic(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = selector_argument(vm, args, "resolveDynamic(_:for:)")?;
    let arguments = pack_positionals(
        vm,
        *args.get(1).ok_or(RuntimeError::Arity {
            signature: "resolveDynamic(_:for:)",
            expected: 2,
            found: args.len(),
        })?,
        "PositionalPack<TypeDescriptor>",
    )?;
    let entries = method_table_entries(vm, receiver)?;
    let exact = exact_methods(&entries, vm, &selector);
    let candidates = if exact.is_empty() { rest_methods(&entries, vm, &selector) } else { exact };
    if candidates.is_empty() {
        return Ok(vm.none_value());
    }
    let methods = candidates.iter().map(|(_, method)| *method).collect::<Vec<_>>();
    // Dynamic-G: one inference over the whole candidate set through the
    // shared kernel, before arm selection and never retried (DYN-G-NO-BACKTRACK).
    let generics = match fix_descriptor_route_generics(vm, &methods, None, &arguments, "MethodTable#resolveDynamic(_:for:)")? {
        GenericPhase::Fixed(generics) => generics,
        GenericPhase::Inference(failure) => {
            return Err(RuntimeError::Message(format!("MethodTable#resolveDynamic(_:for:): generic arguments cannot be inferred: {failure:?}")).into());
        }
        GenericPhase::Instantiation(failure) => {
            return Err(RuntimeError::Message(format!(
                "MethodTable#resolveDynamic(_:for:): generic arguments do not instantiate the route: {failure:?}"
            ))
            .into());
        }
    };
    let argument_view = RouteView::new(arguments.into());
    let selected = match choose_methods(vm, &methods, &argument_view)? {
        ArmChoice::Selected(rank) => candidates[rank].0,
        ArmChoice::NoAdmittingArm => return Ok(vm.none_value()),
    };
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        vm.stack.push(selected);
        let reified = reify_generics(vm, &generics, "MethodTable#resolveDynamic(_:for:)")?;
        let type_arguments = positional_pack(vm, reified)?;
        vm.stack.push(type_arguments);
        let resolution = vm.construct_registered_data_named(
            &dynamic_route_declaration("MethodResolution"),
            [("selector", args[0]), ("method", selected), ("typeArguments", type_arguments)],
        )?;
        vm.stack.push(resolution);
        Ok(resolution.wrap_some()?)
    })();
    vm.stack.truncate(rooted);
    result
}
