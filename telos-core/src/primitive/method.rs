//! Native primitives on `Method` — the reflective callable-tower surface.
//!
//! `Method` is reified as an [`Object::Method`] heap object under `Object`.
//! It exposes reflection and explicit receiver application; it is not a
//! `Function` descendant and does not answer raw `call` while unbound.
//! This module adds the reflection surface that closes the gap: reifying
//! ([`crate::primitive::object::object_method_for`]), applying a reified
//! method to an explicit receiver ([`method_invoke_on_shape`]), closing one over a
//! receiver ([`method_bind`]), and reading its selector/holder
//! ([`method_selector`]/[`method_holder`]) — U-CORE-3,
//! [ADR-0028](../../docs/adr/accepted/0028-amend-floor-admit-method-reflection.md).

use crate::error::{PhResult, RuntimeError};
use crate::heap::{BoundMethodObject, Object};
use crate::method::{ArgumentView, CallOutcome};
use crate::primitive::expect_method;
use crate::value::Value;
use crate::vm::VM;

/// `Method.class::call(_)`
#[telos_native_macros::primitive(Method, "call(_)" , side = class, anchor = hidden)]
pub fn method_class_new(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(RuntimeError::NotAllowed("Method instances cannot be created directly".to_string()).into())
}

#[telos_native_macros::primitive(Method, "arity")]
pub fn method_arity(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    crate::primitive::block::block_arity(vm, receiver, args)
}

#[telos_native_macros::primitive(Method, "name")]
pub fn method_name(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    crate::primitive::block::block_name(vm, receiver, args)
}

/// Shape-aware `Method#invokeOn(_,***)` gateway. The explicit receiver is
/// validated before the stack window is rewritten; the remaining values then
/// enter the exact reified method directly, without selector redispatch or a
/// packed `List` intermediary.
#[telos_native_macros::primitive(Method, "invokeOn(_,***)", abi = shape, anchor = hidden)]
pub fn method_invoke_on_shape(vm: &mut VM, receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    let method_id = expect_method(vm, &receiver)?;
    let target = args.positional(vm, 0).ok_or_else(|| RuntimeError::Arity {
        signature: "invokeOn",
        expected: 1,
        found: args.positional_count(),
    })?;
    let (caller, origin) = args.caller_authority();
    vm.authorize_method_access_as(method_id, caller, origin)?;
    let labels = args.labels().to_vec();
    let residual_arity = args.physical_arity().checked_sub(1).ok_or_else(|| RuntimeError::Arity {
        signature: "invokeOn",
        expected: 1,
        found: args.physical_arity(),
    })?;
    let method_selector = vm.heap.method(method_id).signature.selector;
    let layout = vm.invocation_layout_for_selector(method_selector, residual_arity)?;
    if layout.labels() != labels.as_slice() {
        return Err(RuntimeError::Arity {
            signature: "invokeOn",
            expected: layout.physical_arity() + 1,
            found: args.physical_arity(),
        }
        .into());
    }
    vm.validate_captured_method_shape(method_id, &layout)?;

    let receiver_index = args.receiver_index();
    let residual = vm.stack[receiver_index + 2..].to_vec();
    vm.stack[receiver_index] = target;
    vm.stack.truncate(receiver_index + 1);
    vm.stack.extend_from_slice(&residual);
    let shaped = args.with_layout(layout);
    vm.activate_captured_method_as(target, method_id, shaped, telos_common::range::SourceRange::default())
}

/// Signature: `Method::bind(_)` — closes the reified method (`self`) over
/// `args[0]` as its receiver, returning an
/// [`Object::BoundMethod`] whose surface
/// class is `BoundMethod` and which responds to the shared Function gateway
/// (functions.md §3, U-CORE-3). Bound activation targets the stored method
/// directly; it does not redispatch by selector.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `self` is not a `Method`.
#[telos_native_macros::primitive(Method, "bind(_)")]
pub fn method_bind(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let method_id = expect_method(vm, receiver)?;
    let binding = crate::method::FrozenMethodBinding::capture(&vm.heap, method_id);
    let bound = BoundMethodObject::from_binding(&binding, args[0], crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
    Ok(Value::obj(vm.heap.alloc(Object::BoundMethod(Box::new(bound)))))
}

/// Signature: `Method::selector` — the interned selector
/// [`Symbol`](crate::interner::Symbol) exactly as it was resolved
/// (`MethodObject.signature.selector`; functions.md §3, U-CORE-3).
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `self` is not a `Method`.
#[telos_native_macros::primitive(Method, "selector", anchor = hidden)]
pub fn method_selector(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method_id = expect_method(vm, receiver)?;
    Ok(Value::symbol(vm.heap.method(method_id).signature.selector))
}

/// Signature: `Method::holder` — the source-owned `TypeDescriptor` of the
/// behavior that declares this implementation.
///
/// Runtime installation may place class-side methods on metaclasses, so the
/// descriptor is derived from retained semantic callable ownership rather than
/// exposing the raw heap holder class.
#[telos_native_macros::primitive(Method, "holder")]
pub fn method_holder(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method_id = expect_method(vm, receiver)?;
    crate::primitive::route_reflection::reify_method_holder(vm, method_id)
}

/// Signature: `Method::isNative` — returns true if the method is implemented natively.
#[telos_native_macros::primitive(
    Method,
    "isNative",
    anchor = hidden,
    params = [],
    returns = Bool,
    types = "() -> Bool",
    effects = pure
)]
pub fn method_is_native(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method_id = expect_method(vm, receiver)?;
    let is_native = vm
        .typing_registry
        .method_implementations
        .get(method_id)
        .map(|implementation| matches!(implementation.kind, telos_native_meta::ImplementationProvenance::NativePrimitive))
        .unwrap_or_else(|| matches!(vm.heap.method(method_id).kind, crate::method::MethodKind::Primitive(_)));
    Ok(Value::bool(is_native))
}

/// Signature: `Method::isIntrinsic` — returns true if the method has intrinsic compiler optimization.
#[telos_native_macros::primitive(
    Method,
    "isIntrinsic",
    anchor = hidden,
    params = [],
    returns = Bool,
    types = "() -> Bool",
    effects = pure
)]
pub fn method_is_intrinsic(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method_id = expect_method(vm, receiver)?;
    let side_table_intrinsic = vm.typing_registry.method_implementations.get(method_id).and_then(|i| i.intrinsic).is_some();
    let metadata_intrinsic = crate::primitive::route_reflection::reflected_method_is_intrinsic(vm, method_id).unwrap_or(false);
    Ok(Value::bool(side_table_intrinsic || metadata_intrinsic))
}

/// Signature: `Method::implementationKind` — returns `#native` or `#source`.
#[telos_native_macros::primitive(
    Method,
    "implementationKind",
    anchor = hidden,
    params = [],
    returns = Symbol,
    types = "() -> Symbol",
    effects = pure
)]
pub fn method_implementation_kind(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let method_id = expect_method(vm, receiver)?;
    let kind = vm
        .typing_registry
        .method_implementations
        .get(method_id)
        .map(|implementation| match implementation.kind {
            telos_native_meta::ImplementationProvenance::Source
            | telos_native_meta::ImplementationProvenance::Generated
            | telos_native_meta::ImplementationProvenance::Abstract => "telos",
            telos_native_meta::ImplementationProvenance::NativePrimitive => "native",
            telos_native_meta::ImplementationProvenance::External => "foreign",
        })
        .unwrap_or("telos");
    let kind_sym = vm.interner.intern(kind);
    Ok(Value::symbol(kind_sym))
}
