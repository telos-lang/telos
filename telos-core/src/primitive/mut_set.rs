//! Native primitives for the mutable insertion-ordered hash set `MutSet<T>`.
//!
//! `MutSet` is the identity-bearing peer of the persistent `Set`. Membership
//! uses the same canonical `Hash` witness through
//! [`crate::primitive::ordered_hash`], but storage is updated in place. Every
//! structural change advances the backing store's mutation version, which the
//! Telos-side `MutSetIter` compares to fail fast.
//!
//! The public surface (`size`, `get`, `insert`, `remove`, `clear`, `clone`,
//! `freeze`) is bound directly to these primitives. `rawAt`, `mutationVersion`,
//! and `rawFromSet` remain internal bridges for iteration and conversion.

use crate::error::{MapMutationError, PhResult, RuntimeError, VmDriveResult};
use crate::heap::{MapObject, ObjRef};
use crate::primitive::ordered_hash::{self, KeyedCollectionKind};
use crate::primitive::persistent_keyed;
use crate::primitive::{expect_mut_set, expect_set, is_mutable_collection_key, mutable_key_error};
use crate::primitive::option::wrap_some;
use crate::value::Value;
use crate::vm::VM;

/// Converts a [`MapMutationError`] into the [`RuntimeError`] a `MutSet` primitive
/// surfaces. [`MapMutationError::Locked`] becomes the catchable
/// [`RuntimeError::ConcurrentMutation`]; [`MapMutationError::OutOfRange`] is an
/// internal invariant violation, since every caller derives its slot from a
/// fresh lookup.
fn set_mutation_error(err: MapMutationError, collection: &'static str) -> RuntimeError {
    match err {
        MapMutationError::Locked => RuntimeError::ConcurrentMutation { collection },
        MapMutationError::OutOfRange => RuntimeError::Internal(format!("{collection} slot from locate() was out of range (internal invariant violation)")),
    }
}

/// Locates `key` in the mutable set at `id`, running the re-entrant-safe
/// `hash`/`==` sends that [`ordered_hash::locate_key`] guards.
fn locate(vm: &mut VM, id: ObjRef, key: Value) -> VmDriveResult<(i64, Option<usize>)> {
    ordered_hash::locate_key(vm, id, key, KeyedCollectionKind::MutSet)
}

/// Reads an encounter index as a non-negative integer.
fn expect_index(value: &Value) -> PhResult<usize> {
    match value.as_int() {
        Some(n) if n >= 0 => Ok(n as usize),
        Some(_) => Err(RuntimeError::Type {
            expected: "a non-negative integer index",
            found: "int",
        }
        .into()),
        None => Err(RuntimeError::Type {
            expected: "a non-negative integer index",
            found: value.type_name(),
        }
        .into()),
    }
}

/// Signature: `MutSet.class::call()` — allocates a fresh empty mutable set.
#[telos_native_macros::primitive(MutSet, "call()", side = class, types = "() -> Self", flow = receiver)]
pub fn mut_set_class_new(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(vm.heap.alloc_mut_set()))
}

/// Signature: `MutSet::size` — the number of distinct key-equivalence classes.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutSet`.
#[telos_native_macros::primitive(MutSet, "size")]
pub fn mut_set_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    Ok(Value::int(vm.heap.mut_set(id).len() as i64))
}

/// Signature: `MutSet::get(_)` — the stored representative equivalent to
/// `query`, or `None`.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutSet`; propagates
/// a `hash`/`==` callback failure.
#[telos_native_macros::primitive(MutSet, "get(_)")]
pub fn mut_set_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    let (_, slot) = locate(vm, id, args[0])?;
    match slot {
        Some(index) => {
            let representative = vm.heap.mut_set(id).key_at(index).expect("slot from locate() is live");
            Ok(wrap_some(vm, representative)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Signature: `MutSet::insert(_)` — inserts `value` if its key class is absent.
///
/// Returns `true` iff membership changed. An existing equivalent member keeps its
/// representative and ordinal and does not advance the mutation version.
///
/// # Errors
///
/// Returns a catchable `Error` if `value` is a mutable collection; propagates a
/// `hash`/`==` callback failure or a re-entrant mutation rejection.
#[telos_native_macros::primitive(MutSet, "insert(_)")]
pub fn mut_set_insert(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    let key = args[0];
    if is_mutable_collection_key(vm, &key) {
        return Err(mutable_key_error(vm, "MutSet").into());
    }
    let (bucket, slot) = locate(vm, id, key)?;
    if slot.is_some() {
        return Ok(Value::bool(false));
    }
    vm.heap
        .mut_set_mut(id)
        .insert_new(bucket, key, Value::nil())
        .map_err(|err| set_mutation_error(err, "MutSet"))?;
    Ok(Value::bool(true))
}

/// Signature: `MutSet::remove(_)` — removes the member equivalent to `value`.
///
/// Returns `true` iff membership changed. An absent value is a no-op.
///
/// # Errors
///
/// Propagates a `hash`/`==` callback failure or a re-entrant mutation rejection.
#[telos_native_macros::primitive(MutSet, "remove(_)")]
pub fn mut_set_remove(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    let (_, slot) = locate(vm, id, args[0])?;
    match slot {
        Some(index) => {
            vm.heap
                .mut_set_mut(id)
                .remove_at(index)
                .map_err(|err| set_mutation_error(err, "MutSet"))?;
            Ok(Value::bool(true))
        }
        None => Ok(Value::bool(false)),
    }
}

/// Signature: `MutSet::clear` — removes every member.
///
/// Clearing an already-empty set is a no-op and does not advance the version.
///
/// # Errors
///
/// Returns a catchable `ConcurrentMutation` if a key's `hash`/`==` is in flight.
#[telos_native_macros::primitive(MutSet, "clear")]
pub fn mut_set_clear(vm: &mut VM, receiver: &Value, _args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    if vm.heap.mut_set(id).is_locked() {
        return Err(set_mutation_error(MapMutationError::Locked, "MutSet").into());
    }
    vm.heap.mut_set_mut(id).clear();
    Ok(vm.unit_value())
}

/// Signature: `MutSet::clone` — an independent mutable copy that preserves
/// representatives, encounter order, and cached key hashes, without re-running
/// key callbacks.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutSet`.
#[telos_native_macros::primitive(MutSet, "clone")]
pub fn mut_set_clone(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    let copy = vm.heap.mut_set(id).clone();
    Ok(Value::obj(vm.heap.alloc_mut_set_with(copy)))
}

/// Signature: `MutSet::freeze` — the persistent `Set` with the same representatives
/// and encounter order, built from the cached key hashes without re-running any
/// key callback.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutSet`.
#[telos_native_macros::primitive(MutSet, "freeze")]
pub fn mut_set_to_set(vm: &mut VM, receiver: &Value, _args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    let entries: Vec<(Value, i64, Value)> = vm.heap.mut_set(id).hashed_entries().map(|(key, _, hash)| (key, hash, Value::nil())).collect();
    let keyed = persistent_keyed::from_hashed_entries(vm, entries)?;
    Ok(Value::obj(vm.heap.alloc_set_with(keyed)))
}

/// Signature: `MutSet::rawAt(_)` — the member at encounter index `index`.
///
/// Internal bridge for `MutSetIter`. The caller establishes bounds; an
/// out-of-range index is an implementation invariant violation.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutSet` or the index
/// is not a non-negative integer; [`RuntimeError::Internal`] if it is out of range.
#[telos_native_macros::primitive(MutSet, "rawAt(_)", visibility = internal)]
pub fn mut_set_raw_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    let index = expect_index(&args[0])?;
    match vm.heap.mut_set(id).key_at(index) {
        Some(key) => Ok(key),
        None => Err(RuntimeError::Internal(format!("MutSet encounter index {index} out of range (internal invariant violation)")).into()),
    }
}

/// Signature: `MutSet::mutationVersion` — the monotonic structural-mutation version.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutSet`.
#[telos_native_macros::primitive(MutSet, "mutationVersion", visibility = internal)]
pub fn mut_set_mutation_version(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    Ok(Value::int(vm.heap.mut_set(id).version() as i64))
}

/// Signature: `MutSet.class::rawFromSet(_)` — a mutable copy of a persistent
/// `Set`, rebuilt from its cached key hashes without re-running key callbacks.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `source` is not a `Set`.
#[telos_native_macros::primitive(MutSet, "rawFromSet(_)", side = class, visibility = internal)]
pub fn mut_set_raw_from_set(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let source = expect_set(vm, &args[0])?;
    let base = vm.heap.set(source).clone();
    let mut backing = MapObject::new();
    for entry in persistent_keyed::live_entries(&vm.heap, &base) {
        let key = persistent_keyed::entry_key(&vm.heap, entry);
        let hash = persistent_keyed::entry_hash(&vm.heap, entry);
        backing
            .insert_new(hash, key, Value::nil())
            .map_err(|err| set_mutation_error(err, "MutSet"))?;
    }
    Ok(Value::obj(vm.heap.alloc_mut_set_with(backing)))
}

/// Signature: `MutSet::rawAssertVersion(_)` — fails fast when the structural
/// mutation version no longer equals `expected`.
///
/// Internal guard for `MutSetIter`: an iterator captures the version when it is
/// created and rejects any later structural change.
///
/// # Errors
///
/// Returns a catchable `ConcurrentMutation` when the version has changed, or
/// [`RuntimeError::Type`] if the receiver is not a `MutSet`.
#[telos_native_macros::primitive(MutSet, "rawAssertVersion(_)", visibility = internal)]
pub fn mut_set_assert_version(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_set(vm, receiver)?;
    if vm.heap.mut_set(id).version() as i64 != args[0].as_int().unwrap_or(-1) {
        return Err(RuntimeError::ConcurrentMutation { collection: "MutSet" }.into());
    }
    Ok(vm.unit_value())
}
