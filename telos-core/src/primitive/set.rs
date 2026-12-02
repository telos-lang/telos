//! Native primitives for the persistent immutable hash set `Set<T>`.
//!
//! Membership and duplicate detection use the canonical `Hash` witness through
//! the shared persistent hash trie ([`crate::primitive::persistent_keyed`]).
//! Encounter order is kept in a persistent order index. Every update returns a
//! new set and leaves the receiver unchanged.
//!
//! The public surface (`size`, `get`, `adding`, `removing`, `hash`) is bound
//! directly to these primitives; no `raw*` forwarder sits between them.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::{ObjRef, Object};
use crate::primitive::option::wrap_some;
use crate::primitive::persistent_keyed::{self, Upsert};
use crate::primitive::{expect_set, is_mutable_collection_key, mutable_key_error};
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Set.class::call()` — allocates the canonical empty set.
#[telos_native_macros::primitive(Set, "call()", side = class, types = "() -> Self", flow = receiver)]
pub fn set_class_new(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(vm.heap.alloc_set()))
}

/// Signature: `Set::size` — the number of distinct key-equivalence classes.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Set`.
#[telos_native_macros::primitive(Set, "size")]
pub fn set_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_set(vm, receiver)?;
    Ok(Value::int(vm.heap.set(id).len() as i64))
}

/// Signature: `Set::get(_)` — the stored representative equivalent to `query`,
/// or `None`.
///
/// `query` is intentionally `Any`: the `Hash` witness first decides whether it
/// belongs to `T`'s key domain. Values outside that domain simply miss.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Set`, or propagates
/// a `hash`/`==` callback failure.
#[telos_native_macros::primitive(Set, "get(_)")]
pub fn set_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_set(vm, receiver)?;
    let base = vm.heap.set(id).clone();
    match persistent_keyed::find(vm, &base, args[0])? {
        Some(entry) => {
            let representative = persistent_keyed::entry_key(&vm.heap, entry);
            Ok(wrap_some(vm, representative)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Signature: `Set::adding(_)` — the set with `value` present.
///
/// An equivalent member is a semantic no-op: the receiver is returned and the
/// existing representative and encounter position are preserved.
///
/// # Errors
///
/// Returns a catchable `Error` if `value` is a mutable collection; propagates a
/// `hash`/`==` callback failure.
#[telos_native_macros::primitive(Set, "adding(_)")]
pub fn set_adding(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_set(vm, receiver)?;
    let key = args[0];
    if is_mutable_collection_key(vm, &key) {
        return Err(mutable_key_error(vm, "Set").into());
    }
    let base = vm.heap.set(id).clone();
    match persistent_keyed::upsert(vm, &base, key, Value::nil(), true)? {
        Upsert::Unchanged => Ok(*receiver),
        Upsert::Updated(next) => Ok(Value::obj(vm.heap.alloc_set_with(next))),
    }
}

/// Signature: `Set::removing(_)` — the set without the member equivalent to
/// `value`. An absent member returns the receiver itself.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Set`; propagates a
/// `hash`/`==` callback failure.
#[telos_native_macros::primitive(Set, "removing(_)")]
pub fn set_removing(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_set(vm, receiver)?;
    let base = vm.heap.set(id).clone();
    match persistent_keyed::remove(vm, &base, args[0])? {
        Some((next, _)) => Ok(Value::obj(vm.heap.alloc_set_with(next))),
        None => Ok(*receiver),
    }
}

/// Signature: `Set::hash` — the cached, order-independent extensional hash.
///
/// Equal sets hash equally regardless of encounter order or the representative
/// kept for each key-equivalence class.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Set`.
#[telos_native_macros::primitive(Set, "hash")]
pub fn set_hash(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_set(vm, receiver)?;
    let base = vm.heap.set(id).clone();
    Ok(Value::int(persistent_keyed::key_hash_digest(&vm.heap, &base)))
}

/// Adds one set-literal element to the persistent set `set`, returning the new
/// set. Duplicate elements are idempotent, as with `adding(_)`.
///
/// # Errors
///
/// Returns a catchable `Error` if `key` is a mutable collection; propagates a
/// `hash`/`==` callback failure.
pub(crate) fn set_literal_add(vm: &mut VM, set: Value, key: Value) -> VmDriveResult<Value> {
    let id = expect_set(vm, &set)?;
    if is_mutable_collection_key(vm, &key) {
        return Err(mutable_key_error(vm, "Set").into());
    }
    let base = vm.heap.set(id).clone();
    match persistent_keyed::upsert(vm, &base, key, Value::nil(), true)? {
        Upsert::Unchanged => Ok(set),
        Upsert::Updated(next) => Ok(Value::obj(vm.heap.alloc_set_with(next))),
    }
}

/// Extracts a `SetIter` handle from a receiver value.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `value` is not a `SetIter`.
fn expect_set_iter(vm: &VM, value: &Value) -> PhResult<ObjRef> {
    if let Some(id) = value.as_obj() {
        if matches!(vm.heap.get(id), Object::SetIter(_)) {
            return Ok(id);
        }
    }
    Err(RuntimeError::Type {
        expected: "SetIter",
        found: value.type_name(),
    }
    .into())
}

/// Signature: `SetIter.class::call(_)` — a fresh cursor over `source`.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `source` is not a `Set`.
#[telos_native_macros::primitive(SetIter, "call(_)", side = class, types = "(Set) -> SetIter", flow = receiver)]
pub fn set_iter_class_new(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let source = expect_set(vm, &args[0])?;
    Ok(Value::obj(vm.heap.alloc_set_iter(source)))
}

/// Signature: `SetIter::next` — the next member in encounter order, or `None`.
///
/// Once `None` is returned, every later call returns `None`.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `SetIter`.
#[telos_native_macros::primitive(SetIter, "next")]
pub fn set_iter_next(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let iter = expect_set_iter(vm, receiver)?;
    let (source, cursor, cached_leaf_start, cached_leaf, done) = {
        let state = vm.heap.set_iter_mut(iter);
        let (cached_leaf_start, cached_leaf) = state.cached_leaf();
        (state.source(), state.cursor(), cached_leaf_start, cached_leaf, state.is_done())
    };
    if done {
        return Ok(vm.none_value());
    }
    let base = vm.heap.set(source).clone();
    match persistent_keyed::next_live_cached(&vm.heap, &base, cursor, cached_leaf_start, cached_leaf) {
        Some((entry, next, leaf_start, leaf)) => {
            let representative = persistent_keyed::entry_key(&vm.heap, entry);
            let state = vm.heap.set_iter_mut(iter);
            state.cache_leaf(leaf_start, leaf);
            state.advance_to(next);
            Ok(wrap_some(vm, representative)?)
        }
        None => {
            vm.heap.set_iter_mut(iter).finish();
            Ok(vm.none_value())
        }
    }
}
