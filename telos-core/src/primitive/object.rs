//! Native primitives on `Object` — the tower root — plus the reflective-send
//! surface.
//!
//! The reflective-dispatch primitives ([`object_perform_shape`],
//! [`object_responds_to`],
//! [`object_does_not_understand`]) realize messages-and-selectors.md §5 and
//! method-lookup.md §2 over the shared [`VM::send_dynamic`] workhorse
//! (ADR-0012). A missed send is reified as the data-based `Message<A, R>`
//! (`docs/buildwork/ratified/typed-dispatch.md`); see `crate::vm::message`.

use crate::error::PhResult;
use crate::error::RuntimeError;
use crate::expect_value;
use crate::heap::InstanceObject;
use crate::heap::Object;
use crate::method::{ArgumentView, CallOutcome, SignatureKind, decode_selector};
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Object::name` — returns the receiver's class name as a string.
#[telos_native_macros::primitive(
    Object,
    "name",
    params = [],
    returns = String,
    types = "() -> String",
    effects = pure
)]
pub fn object_name(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let class_id = receiver.class(vm);
    let name = vm.heap.class(class_id).name.clone();
    Ok(vm.alloc_string_value(name))
}

/// Signature: `Any::class` — returns the receiver's behavior (REFL: `Any#class -> Behavior`).
#[telos_native_macros::primitive(
    Any,
    "class",
    params = [],
    returns = Behavior,
    types = "() -> Behavior",
    effects = pure
)]
pub fn object_class(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(receiver.class(vm)))
}

/// Signature: `Any::toString` — the default display string (U-CORE-4,
/// [ADR-0015](../../../docs/adr/accepted/0015-object-default-tostring.md)).
#[telos_native_macros::primitive(
    Any,
    "toString",
    params = [],
    returns = String,
    types = "() -> String",
    effects = pure
)]
pub fn object_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let own_name = receiver.as_obj().and_then(|id| vm.heap.as_class(id).map(|c| c.name.clone()));
    if let Some(name) = own_name {
        return Ok(vm.alloc_string_value(name)); // class receiver -> own name (fixes F4)
    }
    let class_id = receiver.class(vm);
    let name = vm.heap.class(class_id).name.clone();
    Ok(vm.alloc_string_value(format!("<{name}>")))
}

/// Signature: `Object::hash` — a stable identity digest of the heap handle.
#[telos_native_macros::primitive(
    Object,
    "hash",
    params = [],
    returns = Int,
    types = "() -> Int",
    effects = pure
)]
pub fn object_hash(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if let Some(did) = receiver.as_data_singleton() {
        return Ok(crate::primitive::hash_code(did.0 as u64));
    }
    if let Some((data_obj, descriptor, slots)) = receiver.as_obj().and_then(|id| {
        let data = vm.heap.as_data(id)?;
        let layout = vm.heap.product_layouts.get(data.storage.layout_id())?;
        let slots = layout.components.iter().map(|component| component.logical_index).collect::<Vec<_>>();
        Some((id, data.descriptor, slots))
    }) {
        use std::hash::{Hash, Hasher};
        let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
        descriptor.hash(&mut hasher);
        for slot in slots {
            let value = vm.drive_read_data_product_slot(data_obj, slot)?;
            crate::primitive::send_hash(vm, value)?.hash(&mut hasher);
        }
        return Ok(crate::primitive::hash_code(hasher.finish()));
    }
    if let Some((variant, values)) = receiver.as_obj().and_then(|id| adt_case_components(vm, id)).transpose()? {
        use std::hash::{Hash, Hasher};
        let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
        variant.hash(&mut hasher);
        for value in values {
            crate::primitive::send_hash(vm, value)?.hash(&mut hasher);
        }
        return Ok(crate::primitive::hash_code(hasher.finish()));
    }
    let bits = if let Some(id) = receiver.as_obj() {
        id.to_opaque_u64()
    } else if let Some(b) = receiver.as_bool() {
        u64::from(b)
    } else if let Some(n) = receiver.as_int() {
        n as u64
    } else if let Some(n) = receiver.as_float() {
        n.to_bits()
    } else if let Some(s) = receiver.symbol_value() {
        u64::from(s.0)
    } else {
        0
    };
    Ok(crate::primitive::hash_code(bits))
}

/// The variant and payload components of an ADT case object (a payload-carrying
/// sum variant), or `None` when `id` is not one.
fn adt_case_components(vm: &VM, id: crate::heap::ObjRef) -> Option<Result<(crate::adt::RuntimeVariantId, Vec<Value>), RuntimeError>> {
    let crate::heap::Object::AdtCase(case) = vm.heap.try_get(id)? else {
        return None;
    };
    let Some(layout) = vm.heap.product_layouts.get(case.storage.layout_id()) else {
        return Some(Err(RuntimeError::Internal("missing ADT case layout".into())));
    };
    Some(
        layout
            .components
            .iter()
            .map(|component| case.storage.load_component(layout, component.logical_index))
            .collect::<Result<Vec<_>, _>>()
            .map(|values| (case.variant, values))
            .map_err(|error| RuntimeError::Internal(error.into())),
    )
}

/// Structural equality of two ADT case objects: the same variant and
/// component-wise `==` payloads. `None` when neither operand is an ADT case.
fn adt_case_eq(vm: &mut VM, lhs: Value, rhs: Value) -> crate::error::VmDriveResult<Option<bool>> {
    let lhs_case = lhs.as_obj().and_then(|id| adt_case_components(vm, id)).transpose()?;
    let rhs_case = rhs.as_obj().and_then(|id| adt_case_components(vm, id)).transpose()?;
    match (lhs_case, rhs_case) {
        (None, None) => Ok(None),
        (Some((variant_a, values_a)), Some((variant_b, values_b))) => {
            if variant_a != variant_b || values_a.len() != values_b.len() {
                return Ok(Some(false));
            }
            for (va, vb) in values_a.into_iter().zip(values_b) {
                if !crate::primitive::send_eq(vm, va, vb)? {
                    return Ok(Some(false));
                }
            }
            Ok(Some(true))
        }
        _ => Ok(Some(false)),
    }
}

fn data_eq(vm: &mut VM, lhs: Value, rhs: Value) -> crate::error::VmDriveResult<Option<bool>> {
    // `Some(a) == Some(b)` must agree with `a == b`: compare the payloads
    // through a semantic `==` send, not the low-level `value_eq` shortcut.
    if vm.is_some_value(lhs) || vm.is_some_value(rhs) {
        let mut a = lhs;
        let mut b = rhs;
        loop {
            let a_some = vm.is_some_value(a);
            let b_some = vm.is_some_value(b);
            if a_some && b_some {
                if a.is_some() && b.is_some() {
                    let da = a.option_depth();
                    let db = b.option_depth();
                    let common = da.min(db);
                    let rem_a = da - common;
                    let rem_b = db - common;
                    a = if rem_a == 0 { a.without_some_wrappers() } else { a.with_some_depth(rem_a) };
                    b = if rem_b == 0 { b.without_some_wrappers() } else { b.with_some_depth(rem_b) };
                    continue;
                }
                a = vm.unwrap_some_value(a).expect("checked is_some_value");
                b = vm.unwrap_some_value(b).expect("checked is_some_value");
                continue;
            }
            if a_some || b_some {
                return Ok(Some(false));
            }
            return Ok(Some(crate::primitive::send_eq(vm, a, b)?));
        }
    }
    if let Some(eq) = adt_case_eq(vm, lhs, rhs)? {
        return Ok(Some(eq));
    }
    let lhs_singleton = lhs.as_data_singleton();
    let rhs_singleton = rhs.as_data_singleton();
    let lhs_obj = lhs.as_obj();
    let rhs_obj = rhs.as_obj();

    let lhs_is_data = lhs_singleton.is_some() || lhs_obj.is_some_and(|id| vm.heap.as_data(id).is_some());
    let rhs_is_data = rhs_singleton.is_some() || rhs_obj.is_some_and(|id| vm.heap.as_data(id).is_some());

    if !lhs_is_data && !rhs_is_data {
        return Ok(None);
    }
    if !lhs_is_data || !rhs_is_data {
        return Ok(Some(false));
    }

    if let (Some(da), Some(db)) = (lhs_singleton, rhs_singleton) {
        return Ok(Some(da == db));
    }

    if let (Some(did), Some(ob)) = (lhs_singleton, rhs_obj) {
        if let Some(db) = vm.heap.as_data(ob) {
            return Ok(Some(did == db.descriptor));
        }
        return Ok(Some(false));
    }

    if let (Some(oa), Some(did)) = (lhs_obj, rhs_singleton) {
        if let Some(da) = vm.heap.as_data(oa) {
            return Ok(Some(did == da.descriptor));
        }
        return Ok(Some(false));
    }

    if let (Some(oa), Some(ob)) = (lhs_obj, rhs_obj) {
        if let (Some(da), Some(db)) = (vm.heap.as_data(oa), vm.heap.as_data(ob)) {
            if da.descriptor != db.descriptor {
                return Ok(Some(false));
            }
            let layout_id = da.storage.layout_id();
            let layout = vm
                .heap
                .product_layouts
                .get(layout_id)
                .ok_or_else(|| RuntimeError::Internal("missing data layout".into()))?;
            let slots: Vec<u32> = layout.components.iter().map(|component| component.logical_index).collect();
            for slot in slots {
                let va = vm.drive_read_data_product_slot(oa, slot)?;
                let vb = vm.drive_read_data_product_slot(ob, slot)?;
                if !crate::primitive::send_eq(vm, va, vb)? {
                    return Ok(Some(false));
                }
            }
            return Ok(Some(true));
        }
    }

    Ok(Some(false))
}

/// Signature: `Any::==(_)` — the base equality send (U5, control-flow.md
#[telos_native_macros::primitive(
    Any,
    "==(_)",
    params = [Any],
    returns = Bool,
    types = "(Any) -> Bool",
    effects = pure
)]
pub fn object_eq(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if let Some(eq) = data_eq(vm, *receiver, args[0])? {
        return Ok(Value::bool(eq));
    }
    Ok(Value::bool(receiver.value_eq(&args[0], &vm.heap)))
}

/// Helper for exact representation/identity sameness (now intrinsic Bytecode::Same).
pub fn object_same(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    Ok(Value::bool(vm.semantic_same(*receiver, args[0])?))
}

/// Default value-pattern relation. The RHS is the receiver at the lowered
/// call site, so ordinary objects behave as equality patterns.
#[telos_native_macros::primitive(
    Any,
    "matches(_)",
    params = [Any],
    returns = Bool,
    types = "(Any) -> Bool",
    effects = pure
)]
pub fn object_matches(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if let Some(eq) = data_eq(vm, *receiver, args[0])? {
        return Ok(Value::bool(eq));
    }
    Ok(Value::bool(receiver.value_eq(&args[0], &vm.heap)))
}

/// Reports whether exact selector lookup would succeed, including an
/// accepting rest-family method. This intentionally bypasses DNU and never
/// invokes the selected method.
#[telos_native_macros::primitive(
    Any,
    "understands(_)",
    params = [Symbol],
    returns = Bool,
    types = "(Symbol) -> Bool",
    effects = pure
)]
pub fn object_understands(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let rhs = args.first().copied().ok_or(RuntimeError::Type {
        expected: "Symbol",
        found: "missing",
    })?;
    let receiver_class = receiver.class(vm);
    if let Some(id) = rhs.as_obj()
        && let Some(pattern_obj) = vm.heap.as_selector_pattern(id)
    {
        let mut class = Some(receiver_class);
        while let Some(c) = class {
            let class_obj = vm.heap.class(c);
            for &sel_sym in class_obj.methods.keys() {
                if let Ok(sel) = telos_common::selector::Selector::try_decode_exact(vm.resolve_symbol(sel_sym))
                    && pattern_obj.runtime.matches_selector(&sel, &vm.interner)
                {
                    return Ok(Value::bool(true));
                }
            }
            class = class_obj.superclass;
        }
        return Ok(Value::bool(false));
    }
    let selector = rhs
        .symbol_value()
        .or_else(|| vm.selector_value_symbol(rhs))
        .ok_or_else(|| RuntimeError::Type {
            expected: "Symbol",
            found: rhs.type_name(),
        })?;
    let capture = vm.capture_dispatch_world();
    if capture.world().lookup_method(&vm.heap, receiver_class, selector).is_some() {
        return Ok(Value::bool(true));
    }
    let (name, slots, kind) = decode_selector(vm.resolve_symbol(selector));
    let positional_count = slots.iter().filter(|slot| slot.is_none()).count();
    let labels = slots
        .iter()
        .filter_map(|slot| slot.as_ref())
        .map(|label| vm.interner.intern(label))
        .collect::<Vec<_>>();
    let base = vm.interner.intern(&name);
    let accepts_rest = matches!(kind, SignatureKind::Method(_))
        && capture.world().lookup_rest_method(&vm.heap, receiver_class, base).is_some_and(|binding| {
            crate::method::InvocationLayout::validate_signature_shape(&vm.heap.method(binding.head()).signature, positional_count, &labels, false).is_ok()
        });
    Ok(Value::bool(accepts_rest))
}

/// Signature: `Any::!=(_)` — the base inequality send; the logical
#[telos_native_macros::primitive(
    Any,
    "!=(_)",
    params = [Any],
    returns = Bool,
    types = "(Any) -> Bool",
    effects = pure
)]
pub fn object_neq(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if let Some(eq) = data_eq(vm, *receiver, args[0])? {
        return Ok(Value::bool(!eq));
    }
    Ok(Value::bool(!receiver.value_eq(&args[0], &vm.heap)))
}

/// Typed `Any#send(message)`: sends the complete `Message` to this receiver.
///
/// Delegates to `Message#send(to:)` so both entry points share one send path,
/// including its `DSP-RESULT-EXPECTS` note: the result is not yet checked
/// against the reified `R`.
#[telos_native_macros::primitive(
    Any,
    "send(message)",
    types = "<TSel, A, R>(message: Message<TSel, A, R>) -> R where TSel <: Selector, A <: (*: Any, **: Any)"
)]
pub fn object_send_message(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let message = *args.first().ok_or(RuntimeError::Arity {
        signature: "Any.send(message)",
        found: args.len(),
        expected: 1,
    })?;
    crate::primitive::message::message_send_to(vm, &message, &[*receiver])
}

/// Shape-aware `Any#send(_,***)` gateway. The first positional value is
/// the complete selector; all remaining values retain their canonical
/// positional/labeled lanes and enter ordinary dispatch directly.
#[telos_native_macros::primitive(Any, "send(_,***)", abi = shape)]
pub fn object_perform_shape(vm: &mut VM, receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    let selector_value = args.positional(vm, 0).ok_or_else(|| RuntimeError::Arity {
        signature: "send",
        expected: 1,
        found: args.positional_count(),
    })?;
    let selector = if let Some(sym) = selector_value.symbol_value() {
        sym
    } else if let Some(sym) = vm.selector_value_symbol(selector_value) {
        sym
    } else {
        return Err(RuntimeError::Type {
            expected: "Symbol or Selector",
            found: selector_value.type_name(),
        }
        .into());
    };
    let residual_arity = args.physical_arity().checked_sub(1).ok_or_else(|| RuntimeError::Arity {
        signature: "perform",
        expected: 1,
        found: args.physical_arity(),
    })?;
    let receiver_index = args.receiver_index();
    let layout = vm.invocation_layout_for_selector(selector, residual_arity)?;
    let residual = vm.stack[receiver_index + 2..].to_vec();
    vm.stack[receiver_index] = receiver;
    vm.stack.truncate(receiver_index + 1);
    vm.stack.extend_from_slice(&residual);
    vm.dispatch_selector_window_as(
        receiver_index,
        selector,
        layout,
        telos_common::range::SourceRange::default(),
        args.caller_authority(),
    )
}

/// Signature: `Any::respondsTo(_)` — returns whether the receiver's class
#[telos_native_macros::primitive(
    Any,
    "respondsTo(_)",
    params = [Symbol],
    returns = Bool,
    types = "(Symbol) -> Bool",
    effects = pure
)]
pub fn object_responds_to(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = expect_value!(&args[0], Symbol);
    let receiver_class = receiver.class(vm);
    let capture = vm.capture_dispatch_world();
    let responds = capture
        .world()
        .lookup_method(&vm.heap, receiver_class, selector)
        .is_some_and(|binding| vm.authorize_method_access(binding.head()).is_ok());
    Ok(Value::bool(responds))
}

/// Observes one logical arm in the receiver's current behavior. The selector
/// determines an entry before access is checked; a route head is never a Method
/// descriptor, and a multi-arm route requires argument-aware reflection.
///
/// Authority belongs to the caller, not to this native root implementation.
#[telos_native_macros::primitive(
    Any,
    "methodFor(_)",
    types = "(Selector) -> Option<MethodDescriptor>",
    effects = [reflection]
)]
pub fn object_method_for(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let argument = *args.first().ok_or(RuntimeError::Arity {
        signature: "methodFor(_)",
        expected: 1,
        found: 0,
    })?;
    let selector = vm.decode_selector_value(argument).ok_or(RuntimeError::Type {
        expected: "Selector",
        found: argument.type_name(),
    })?;
    let selector_symbol = vm.get_or_intern(&selector.encode());
    let authority = vm.current_native_caller_authority();
    let capture = vm.capture_dispatch_world();

    // Share exact-then-compatible-rest lookup with live Family acquisition.
    // Observation never falls through to doesNotUnderstand.
    let binding = vm.lookup_exact_family_binding(*receiver, selector_symbol, &capture);
    let Some(binding) = binding else {
        return Ok(vm.none_value());
    };
    let method = match binding {
        crate::method::FrozenMethodBinding::Direct(method) => method,
        crate::method::FrozenMethodBinding::Route { arms, .. } => match arms.as_ref() {
            [Some(method)] => *method,
            _ => return Ok(vm.none_value()),
        },
    };
    if vm.authorize_method_access_as(method, authority.0, authority.1).is_err() {
        return Ok(vm.none_value());
    }
    // A conditional arm is not established solely by selector identity.
    if vm.typing_registry.method_is_conditional(method) {
        return Ok(vm.none_value());
    }

    let descriptor = super::route_reflection::build_method_descriptor(vm, method, None)?;
    Ok(descriptor.wrap_some()?)
}

/// Signature: `Any::doesNotUnderstand(_)` — the *default* miss handler
///
/// The source declaration in `universe.any` publishes the canonical generic
/// form `doesNotUnderstand<A, R>(_ message: Message<A, R>) -> R where A <: Pack<***: Any>`.
/// The native runtime boundary stays ABI-erased on `Object`.
#[telos_native_macros::primitive(
    Any,
    "doesNotUnderstand(_)",
    params = [Object],
    returns = Object,
    types = "(Object) -> Object",
    signature = abi_erased,
    raises = [MessageNotUnderstood],
    flow = never,
    abi = shape
)]
pub fn object_does_not_understand_shape(vm: &mut VM, receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    let message = args.positional(vm, 0).ok_or_else(|| RuntimeError::Arity {
        signature: "doesNotUnderstand(_)",
        expected: 1,
        found: args.positional_count(),
    })?;
    object_does_not_understand(vm, &receiver, &[message])
        .map(CallOutcome::Returned)
        .map_err(Into::into)
}

/// Raises the default `MessageNotUnderstood` error for `receiver`.
pub fn object_does_not_understand(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let selector = vm.message_selector_symbol(args[0]);
    Err(message_not_understood(vm, receiver, selector, args[0]).into())
}

/// Builds the default `MessageNotUnderstood` raise for `receiver`.
///
/// `message` is the reified `Message<A, R>`, or `nil` when the miss happened
/// before any message type was registered. `selector` is `None` only when
/// `message` is not a reified message at all.
pub(crate) fn message_not_understood(vm: &mut VM, receiver: &Value, selector: Option<crate::interner::Symbol>, message: Value) -> RuntimeError {
    let selector = match selector {
        Some(sym) => vm.resolve_symbol(sym).to_string(),
        None => "<unknown>".to_string(),
    };
    let mut receiver_name = receiver.to_string(vm);
    if receiver_name.chars().count() > 40 {
        receiver_name = receiver_name.chars().take(40).collect::<String>();
    }
    let rendered = format!("{receiver_name} does not understand '{selector}'");

    // Only the first binding in the captured world can be called. A hidden
    // override must also hide the corresponding ancestor from suggestions.
    let (caller, origin) = vm.current_native_caller_authority();
    let mut seen = std::collections::HashSet::new();
    let capture = vm.capture_dispatch_world();
    let mut cand_strings = Vec::new();
    let mut current_class_id = Some(receiver.class(vm));
    while let Some(cls_id) = current_class_id {
        for (sym, binding) in capture.world().local_methods(cls_id) {
            if !seen.insert(sym) || vm.authorize_method_access_as(binding.head(), caller, origin).is_err() {
                continue;
            }
            let name = vm.resolve_symbol(sym);
            if !crate::modules::semantic_lowering::is_initializer_body_selector(name) {
                cand_strings.push(name.to_owned());
            }
        }
        current_class_id = vm.heap.class(cls_id).superclass;
    }
    cand_strings.sort();
    cand_strings.dedup();

    let help = crate::diagnostics::suggest::suggest_selector(&selector, cand_strings.into_iter());

    // The sent message follows all inherited metadata, including _kind.
    let mnu_class = vm.universe.classes.message_not_understood_class;
    let reified = vm.get_or_intern("_reifiedMessage");
    let layout = vm.heap.class(mnu_class);
    let slot = usize::from(layout.field_slots[&reified]);
    let mut inst = InstanceObject::new(mnu_class, layout.field_count);
    inst.slots[0] = vm.alloc_string_value(rendered.clone());
    inst.slots[slot] = message;
    let mnu = Value::obj(vm.heap.alloc(Object::Instance(inst)));

    // Raise it through the unified unwind (NOT the retired native
    // RuntimeError::MessageNotUnderstood variant).
    RuntimeError::Raise {
        error: mnu,
        rendered,
        traceback: None,
        help,
    }
}

/// Signature: `Object::__invariantEnter()` — the entry half of the
#[telos_native_macros::primitive(
    Object,
    "invariantEnter()",
    params = [],
    returns = Bool,
    types = "() -> Bool",
    visibility = internal
)]
pub fn object_invariant_enter(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let Some(id) = receiver.as_obj() else {
        return Ok(Value::bool(true));
    };
    let is_owner = vm.checking.insert(id);
    Ok(Value::bool(is_owner))
}

/// Signature: `Object::__invariantExit()` — the exit half of the `@invariant`
#[telos_native_macros::primitive(
    Object,
    "invariantExit()",
    params = [],
    returns = "()",
    types = "() -> ()",
    visibility = internal
)]
pub fn object_invariant_exit(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    if let Some(id) = receiver.as_obj() {
        vm.checking.remove(&id);
    }
    Ok(vm.unit_value())
}
