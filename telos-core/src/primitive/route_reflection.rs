//! Native members of the route-reflection classes.
//!
//! Covers `packages/universe/src/reflect/routes.telos` and `dynamic_route.telos`:
//! the eight immutable count/index views, `DynamicMethod`, `DynamicRoute`,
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
//! # Placeholders
//!
//! Three facts are not available at runtime yet and are reported as explicit
//! "not implemented" errors or opaque values rather than guessed:
//!
//! * Semantic arm contracts (`RouteArmDescriptor.signature`) need data-based
//!   `CallableSignature` reification. A `DynamicRoute` acquired without a
//!   descriptor raises on `descriptor`.
//! * `TypeDescriptor.surface(viewedFrom:)` needs the same reification plus a
//!   semantic surface lookup.
//! * `GenericInstantiationDescriptor`, `GenericInferenceDescriptor` and
//!   `RouteMismatchDescriptor` are opaque `intrinsic type`s with no runtime
//!   class, so failure phases carry a bare `Object` payload.

use std::sync::Arc;

use crate::adt::RuntimeVariantId;
use crate::error::{PhResult, RuntimeError};
use crate::heap::{
    ClassId, DynamicRouteSnapshot, MethodTableSnapshot, ObjRef, Object, RouteReflectionObject, RouteReflectionPayload, RouteView,
};
use crate::method::RuntimeAccessOrigin;
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorSlot};
use telos_modules::identity::ModuleId;
use telos_semantic::identity::DeclarationId;
use telos_semantic::route_kernel::{Admission, LeastArm, select_least_arm};

/// Canonical Universe module of the route descriptor and view declarations.
const ROUTES_MODULE: &[&str] = &["reflect", "routes"];

fn universe_declaration(path: &[&str], name: &str) -> DeclarationId {
    let components = path
        .iter()
        .map(|component| telos_modules::ModuleComponent::from_identifier(component).expect("canonical Universe module component"))
        .collect::<Vec<_>>();
    DeclarationId::new(ModuleId::universe(telos_modules::ModulePath::from_components(components)), name.into())
}

fn routes_declaration(name: &str) -> DeclarationId {
    universe_declaration(ROUTES_MODULE, name)
}

// ---------------------------------------------------------------------------
// Source-owned data access
// ---------------------------------------------------------------------------

/// Resolves a variant of a source-owned sum, trying the payload-arity method
/// selector first and the getter form second (nullary variants).
fn variant_id(vm: &VM, owner: &DeclarationId, name: &str, arity: usize) -> Result<RuntimeVariantId, RuntimeError> {
    let method = Selector::method(name, vec![SelectorSlot::Positional; arity]);
    let getter = Selector::getter(name);
    for selector in [method, getter].into_iter().flatten() {
        let identity = telos_semantic::identity::VariantId::new(owner.clone(), selector);
        if let Some(variant) = vm.adt_registry.variant_by_semantic(&identity) {
            return Ok(variant);
        }
    }
    Err(RuntimeError::Internal(format!("canonical Universe variant {}::{name} is not registered", owner.name)))
}

fn construct_variant(vm: &mut VM, owner: &DeclarationId, name: &str, payload: Vec<Value>) -> Result<Value, RuntimeError> {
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

/// Allocates one of the eight count/index views over `elements`.
///
/// `class` selects the view class (for example
/// `vm.universe.classes.route_arm_view_class`). Elements must already be
/// filtered for the viewer that will receive the view.
pub(crate) fn alloc_view(vm: &mut VM, class: ClassId, elements: Vec<Value>) -> Value {
    let backing: Arc<[Value]> = elements.into();
    alloc_object(vm, class, RouteReflectionPayload::View(RouteView::new(backing)))
}

/// Allocates a `DynamicMethod` handle for a captured arm `method`.
pub(crate) fn alloc_dynamic_method(vm: &mut VM, method: ObjRef, declaration_route: Option<Value>) -> Value {
    let class = vm.universe.classes.dynamic_method_class;
    alloc_object(vm, class, RouteReflectionPayload::DynamicMethod { method, declaration_route })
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
) -> Value {
    let rooted = vm.stack.len();
    vm.stack.push(selector);
    let mut handles = Vec::with_capacity(methods.len());
    for method in &methods {
        let handle = alloc_dynamic_method(vm, *method, declaration_route);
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
    let route = alloc_object(vm, class, RouteReflectionPayload::DynamicRoute(Box::new(snapshot)));
    vm.stack.truncate(rooted);
    route
}

/// Acquires a `MethodTable` over `behavior`'s effective methods for one viewer.
pub(crate) fn alloc_method_table(vm: &mut VM, behavior: ClassId, authority: (Option<ClassId>, RuntimeAccessOrigin)) -> Value {
    let table = MethodTableSnapshot {
        behavior,
        authority,
        world_version: vm.world_version,
    };
    let class = vm.universe.classes.method_table_class;
    alloc_object(vm, class, RouteReflectionPayload::MethodTable(table))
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

fn table_snapshot(vm: &VM, receiver: &Value) -> PhResult<MethodTableSnapshot> {
    let class = vm.universe.classes.method_table_class;
    match &route_object(vm, receiver, "MethodTable", class)?.payload {
        RouteReflectionPayload::MethodTable(table) => Ok(table.clone()),
        _ => Err(RuntimeError::Internal("MethodTable object does not carry a table payload".into()).into()),
    }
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

/// Number of admitted route arms in canonical order.
#[telos_native_macros::primitive(RouteArmView, "count")]
pub fn route_arm_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "RouteArmView", vm.universe.classes.route_arm_view_class)
}

/// Returns one route arm descriptor by canonical index.
#[telos_native_macros::primitive(RouteArmView, "at(_)")]
pub fn route_arm_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "RouteArmView", vm.universe.classes.route_arm_view_class)
}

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

/// Number of callable signatures in the view.
#[telos_native_macros::primitive(CallableSignatureView, "count")]
pub fn callable_signature_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "CallableSignatureView", vm.universe.classes.callable_signature_view_class)
}

/// Returns one callable signature by route-arm index.
#[telos_native_macros::primitive(CallableSignatureView, "at(_)")]
pub fn callable_signature_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "CallableSignatureView", vm.universe.classes.callable_signature_view_class)
}

/// Number of exact surface entries visible to the viewer.
#[telos_native_macros::primitive(SurfaceEntryView, "count")]
pub fn surface_entry_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "SurfaceEntryView", vm.universe.classes.surface_entry_view_class)
}

/// Returns one exact surface entry by canonical index.
#[telos_native_macros::primitive(SurfaceEntryView, "at(_)")]
pub fn surface_entry_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "SurfaceEntryView", vm.universe.classes.surface_entry_view_class)
}

/// Number of symbolic rest declarations visible to the viewer.
#[telos_native_macros::primitive(RestSurfaceEntryView, "count")]
pub fn rest_surface_entry_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "RestSurfaceEntryView", vm.universe.classes.rest_surface_entry_view_class)
}

/// Returns one symbolic rest entry by dispatch precedence index.
#[telos_native_macros::primitive(RestSurfaceEntryView, "at(_)")]
pub fn rest_surface_entry_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "RestSurfaceEntryView", vm.universe.classes.rest_surface_entry_view_class)
}

/// Number of origin slots, aligned with the route arm count.
#[telos_native_macros::primitive(RouteOriginView, "count")]
pub fn route_origin_view_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    view_count(vm, receiver, "RouteOriginView", vm.universe.classes.route_origin_view_class)
}

/// Returns the visible origin for one arm, or `None` when it is hidden.
#[telos_native_macros::primitive(RouteOriginView, "at(_)")]
pub fn route_origin_view_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    view_at(vm, receiver, args, "RouteOriginView", vm.universe.classes.route_origin_view_class)
}

// ---------------------------------------------------------------------------
// RouteSetDescriptor
// ---------------------------------------------------------------------------

fn route_set_arms(vm: &VM, receiver: &Value) -> PhResult<RouteView> {
    let owner = routes_declaration("RouteSetDescriptor");
    let arms = data_component(vm, *receiver, &owner, "arms").ok_or_else(|| RuntimeError::Type {
        expected: "RouteSetDescriptor",
        found: receiver.type_name(),
    })?;
    view_of(vm, &arms, "RouteArmView", vm.universe.classes.route_arm_view_class)
}

/// Number of admitted route arms.
#[telos_native_macros::primitive(RouteSetDescriptor, "count")]
pub fn route_set_descriptor_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::int(route_set_arms(vm, receiver)?.count() as i64))
}

/// Callable type for a one-arm route or route-set type for multiple arms.
///
/// One arm is `TypeDescriptor.Callable(signature)`; two or more arms are
/// `TypeDescriptor.Routes(signatures)`, in canonical arm order.
#[telos_native_macros::primitive(RouteSetDescriptor, "callableType")]
pub fn route_set_descriptor_callable_type(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let arms = route_set_arms(vm, receiver)?;
    let arm_owner = routes_declaration("RouteArmDescriptor");
    let mut signatures = Vec::with_capacity(arms.count());
    for arm in arms.iter() {
        let signature = data_component(vm, arm, &arm_owner, "signature").ok_or_else(|| RuntimeError::Type {
            expected: "RouteArmDescriptor",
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

fn surface_entries(vm: &VM, receiver: &Value) -> PhResult<(RouteView, RouteView)> {
    let owner = routes_declaration("SurfaceDescriptor");
    let component = |name: &str| {
        data_component(vm, *receiver, &owner, name).ok_or_else(|| RuntimeError::Type {
            expected: "SurfaceDescriptor",
            found: receiver.type_name(),
        })
    };
    let entries = view_of(vm, &component("entries")?, "SurfaceEntryView", vm.universe.classes.surface_entry_view_class)?;
    let rest = view_of(vm, &component("restEntries")?, "RestSurfaceEntryView", vm.universe.classes.rest_surface_entry_view_class)?;
    Ok((entries, rest))
}

fn find_exact_entry(vm: &VM, entries: &RouteView, selector: &Selector) -> Option<Value> {
    let owner = routes_declaration("SurfaceEntry");
    entries.iter().find(|entry| {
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
    let labels_ok = if labeled_open { labels.starts_with(&fixed_labels) } else { labels == fixed_labels };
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
        for rest in rest_entries.iter() {
            let component = |name: &str| data_component(vm, rest, &rest_owner, name);
            let route = component("route").ok_or_else(|| RuntimeError::Internal("RestSurfaceEntry lost its route".into()))?;
            if rest_route_accepts(vm, route, &selector) != Some(true) {
                continue;
            }
            let field = |name: &str| component(name).ok_or_else(|| RuntimeError::Internal(format!("RestSurfaceEntry lost its {name}")));
            let (presence, declaration, origin, routable, is_final) =
                (field("presence")?, field("declaration")?, field("origin")?, field("routable")?, field("isFinal")?);
            vm.stack.extend([route, presence, declaration, origin]);
            let arm_view_class = vm.universe.classes.route_arm_view_class;
            let arms = alloc_view(vm, arm_view_class, vec![declaration]);
            vm.stack.push(arms);
            let origin_view_class = vm.universe.classes.route_origin_view_class;
            let origins = alloc_view(vm, origin_view_class, vec![origin]);
            vm.stack.push(origins);
            let route_set = vm.construct_registered_data_named(&routes_declaration("RouteSetDescriptor"), [("arms", arms)])?;
            vm.stack.push(route_set);
            let specialized = vm.construct_registered_data_named(
                &routes_declaration("SurfaceEntry"),
                [
                    ("selector", requested),
                    ("presence", presence),
                    ("route", route_set),
                    ("origins", origins),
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
// TypeDescriptor.surface
// ---------------------------------------------------------------------------

/// Behavioral surface of a type descriptor visible to `viewer`.
///
/// Placeholder: building a `SurfaceDescriptor` needs semantic surface lookup
/// and data-based `CallableSignature` reification, which the runtime does not
/// provide yet.
#[telos_native_macros::primitive(TypeDescriptor, "surface(viewedFrom)")]
pub fn type_descriptor_surface(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "TypeDescriptor#surface(viewedFrom:)",
        "data-based CallableSignature reification and a viewer-scoped semantic surface lookup",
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
    route_snapshot(vm, receiver)?
        .descriptor
        .ok_or_else(|| not_implemented("DynamicRoute#descriptor", "data-based CallableSignature reification of the arm contracts"))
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

/// Outcome of selecting an arm of a frozen route for descriptor arguments.
enum ArmChoice {
    /// The arm with this canonical rank was selected.
    Selected(usize),
    /// Every arm was rejected at the frontier slot.
    NoAdmittingArm,
}

/// Selects the least admitting captured arm for `arguments` through the I2
/// selection core. The captured arm rank indexes `methods` directly.
fn choose_arm(vm: &VM, snapshot: &DynamicRouteSnapshot, arguments: &RouteView) -> Result<ArmChoice, RuntimeError> {
    let mut runtimes = Vec::with_capacity(snapshot.methods.len());
    for method in snapshot.methods.iter() {
        match vm.heap.method(*method).route.as_deref() {
            Some(crate::method::MethodRoute::Arm(runtime)) => runtimes.push(runtime),
            // A plain method is a one-arm route with nothing to discriminate.
            _ if snapshot.methods.len() == 1 => return Ok(ArmChoice::Selected(0)),
            _ => return Err(RuntimeError::Internal("captured route arm lost its predicate table".into())),
        }
    }
    let mut slots = runtimes.first().map(|runtime| runtime.slots.iter().map(|(slot, _)| *slot).collect::<Vec<_>>()).unwrap_or_default();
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
                    if std::iter::once(first).chain(rest.iter()).any(|candidate| class_in_ancestry(vm, class, *candidate)) {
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
/// arm rank indexes the captured methods directly. Live routes have no
/// binders, so any supplied type argument is an instantiation failure.
#[telos_native_macros::primitive(DynamicRoute, "resolve(typeArguments,for)")]
pub fn dynamic_route_resolve(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let snapshot = route_snapshot(vm, receiver)?;
    let type_arguments = type_view_argument(vm, args, 0, "resolve(typeArguments:for:)", vm.universe.classes.type_argument_view_class, "TypeArgumentView")?;
    let arguments = type_view_argument(vm, args, 1, "resolve(typeArguments:for:)", vm.universe.classes.type_descriptor_view_class, "TypeDescriptorView")?;
    let owner = routes_declaration("RouteMethodSelection");
    if type_arguments.count() != 0 {
        let failure = opaque_failure(vm);
        return Ok(construct_variant(vm, &owner, "GenericInstantiationFailure", vec![failure])?);
    }
    match choose_arm(vm, &snapshot, &arguments)? {
        ArmChoice::Selected(rank) => {
            let method = alloc_dynamic_method(vm, snapshot.methods[rank], snapshot.declaration_route);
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
/// no-arm result. Live routes have no binders, so the inferred argument list is
/// empty and inference cannot fail.
#[telos_native_macros::primitive(DynamicRoute, "resolveDynamic(for)")]
pub fn dynamic_route_resolve_dynamic(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let snapshot = route_snapshot(vm, receiver)?;
    let arguments = type_view_argument(vm, args, 0, "resolveDynamic(for:)", vm.universe.classes.type_descriptor_view_class, "TypeDescriptorView")?;
    let owner = routes_declaration("DynamicRouteResolution");
    match choose_arm(vm, &snapshot, &arguments)? {
        ArmChoice::Selected(rank) => {
            let rooted = vm.stack.len();
            let method = alloc_dynamic_method(vm, snapshot.methods[rank], snapshot.declaration_route);
            vm.stack.push(method);
            let view_class = vm.universe.classes.type_argument_view_class;
            let inferred = alloc_view(vm, view_class, Vec::new());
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

// ---------------------------------------------------------------------------
// MethodTable
// ---------------------------------------------------------------------------

/// Acquires the frozen route for one exact selector symbol of `table`.
///
/// Walks the behavior hierarchy for the first exact declaration that the
/// table's authority may observe. A typed route head contributes its arm
/// methods in rank order (the head itself is never a method); a plain method
/// is a one-arm route.
fn acquire_exact_route(vm: &mut VM, table: &MethodTableSnapshot, selector: &Selector, selector_value: Value) -> PhResult<Option<Value>> {
    let symbol = vm.get_or_intern(&selector.encode());
    let Some(declared) = crate::heap::lookup_method_in_hierarchy(&vm.heap, table.behavior, symbol) else {
        return Ok(None);
    };
    if vm.heap.method(declared).signature.rest.is_some() || vm.authorize_method_access_as(declared, table.authority.0, table.authority.1).is_err() {
        return Ok(None);
    }
    let methods = match vm.heap.method(declared).route.as_deref() {
        Some(crate::method::MethodRoute::Head { arms }) => arms
            .iter()
            .copied()
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| RuntimeError::Internal("typed route arm is not installed".into()))?,
        _ => vec![declared],
    };
    Ok(Some(alloc_dynamic_route(vm, selector_value, None, methods, None)))
}

/// Acquires the frozen route for the first rest declaration compatible with
/// `selector`, recording the requested exact selector (never a pseudo-selector).
fn acquire_rest_route(vm: &mut VM, table: &MethodTableSnapshot, selector: &Selector, selector_value: Value) -> PhResult<Option<Value>> {
    let SelectorBase::Named(base) = &selector.base else {
        return Ok(None);
    };
    if selector.kind != SelectorKind::Method {
        return Ok(None);
    }
    let base = vm.get_or_intern(base);
    let positional = selector.slots.iter().filter(|slot| matches!(slot, SelectorSlot::Positional)).count();
    let labels = selector
        .slots
        .iter()
        .filter_map(|slot| match slot {
            SelectorSlot::Label(label) => Some(vm.get_or_intern(label)),
            SelectorSlot::Positional => None,
        })
        .collect::<Vec<_>>();
    let mut class = Some(table.behavior);
    while let Some(candidate) = class {
        if let Some(method) = vm.heap.class(candidate).get_rest_method(base)
            && vm.authorize_method_access_as(method, table.authority.0, table.authority.1).is_ok()
            && crate::method::InvocationLayout::validate_signature_shape(&vm.heap.method(method).signature, positional, &labels, false).is_ok()
        {
            return Ok(Some(alloc_dynamic_route(vm, selector_value, None, vec![method], None)));
        }
        class = vm.heap.class(candidate).superclass;
    }
    Ok(None)
}

/// Looks up an exact selector only.
#[telos_native_macros::primitive(MethodTable, "lookup(_)")]
pub fn method_table_lookup(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let table = table_snapshot(vm, receiver)?;
    let selector = selector_argument(vm, args, "lookup(_)")?;
    match acquire_exact_route(vm, &table, &selector, args[0])? {
        Some(route) => Ok(route.wrap_some()?),
        None => Ok(vm.none_value()),
    }
}

/// Looks up an exact selector first, then a compatible rest declaration.
#[telos_native_macros::primitive(MethodTable, "resolve(_)")]
pub fn method_table_resolve(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let table = table_snapshot(vm, receiver)?;
    let selector = selector_argument(vm, args, "resolve(_)")?;
    if let Some(route) = acquire_exact_route(vm, &table, &selector, args[0])? {
        return Ok(route.wrap_some()?);
    }
    match acquire_rest_route(vm, &table, &selector, args[0])? {
        Some(route) => Ok(route.wrap_some()?),
        None => Ok(vm.none_value()),
    }
}
