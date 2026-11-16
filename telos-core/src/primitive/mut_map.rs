//! Native primitives for the mutable insertion-ordered hash map `MutMap<K, V>`.
//!
//! `MutMap` is the identity-bearing peer of the persistent `Map`. Key equivalence
//! uses the canonical `Hash<K>` witness through [`crate::primitive::ordered_hash`],
//! and storage is updated in place. A structural change, or replacement of a
//! mapped value by one that is not identical to the previous value, advances
//! the mutation version that the Telos-side `MutMapIter` compares.
//!
//! The public surface (`size`, `get`, `insert`, `remove`, `clear`, `clone`,
//! `freeze`) is bound directly to these primitives. `rawEntryAt`,
//! `mutationVersion`, and `rawFromMap` remain internal bridges.

use crate::error::{MapMutationError, PhResult, RuntimeError, VmDriveResult};
use crate::heap::{MapObject, ObjRef};
use crate::primitive::ordered_hash::{self, KeyedCollectionKind};
use crate::primitive::persistent_keyed;
use crate::primitive::{expect_map, expect_mut_map, is_mutable_collection_key, mutable_key_error};
use crate::primitive::option::wrap_some;
use crate::product::finish_tuple_value;
use crate::value::Value;
use crate::vm::VM;

/// Converts a [`MapMutationError`] into the [`RuntimeError`] a `MutMap` primitive
/// surfaces. [`MapMutationError::Locked`] becomes the catchable
/// [`RuntimeError::ConcurrentMutation`]; [`MapMutationError::OutOfRange`] is an
/// internal invariant violation.
fn map_mutation_error(err: MapMutationError, collection: &'static str) -> RuntimeError {
    match err {
        MapMutationError::Locked => RuntimeError::ConcurrentMutation { collection },
        MapMutationError::OutOfRange => RuntimeError::Internal(format!("{collection} slot from locate() was out of range (internal invariant violation)")),
    }
}

/// Locates `key` in the mutable map at `id`, running the re-entrant-safe
/// `hash`/`==` sends that [`ordered_hash::locate_key`] guards.
fn locate(vm: &mut VM, id: ObjRef, key: Value) -> VmDriveResult<(i64, Option<usize>)> {
    ordered_hash::locate_key(vm, id, key, KeyedCollectionKind::MutMap)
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

/// Signature: `MutMap.class::call()` — allocates a fresh empty mutable map.
#[telos_native_macros::primitive(MutMap, "call()", side = class, types = "() -> Self", flow = receiver)]
pub fn mut_map_class_new(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(vm.heap.alloc_mut_map()))
}

/// Signature: `MutMap::size` — the number of distinct key-equivalence classes.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutMap`.
#[telos_native_macros::primitive(MutMap, "size")]
pub fn mut_map_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    Ok(Value::int(vm.heap.mut_map(id).len() as i64))
}

/// Signature: `MutMap::get(_)` — the mapped value for the key class containing
/// `query`, or `None`.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutMap`; propagates
/// a `hash`/`==` callback failure.
#[telos_native_macros::primitive(MutMap, "get(_)")]
pub fn mut_map_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    let (_, slot) = locate(vm, id, args[0])?;
    match slot {
        Some(index) => {
            let value = vm.heap.mut_map(id).entry_at(index).expect("slot from locate() is live").1;
            Ok(wrap_some(vm, value)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Signature: `MutMap::insert(_,for)` — associates `value` with `key`.
///
/// Returns the previously mapped value, or `None` when a new key class was
/// inserted. Equivalent keys keep their first representative and ordinal.
///
/// # Errors
///
/// Returns a catchable `Error` if `key` is a mutable collection; propagates a
/// `hash`/`==` callback failure or a re-entrant mutation rejection.
#[telos_native_macros::primitive(MutMap, "insert(_,for)")]
pub fn mut_map_insert(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    let value = args[0];
    let key = args[1];
    if is_mutable_collection_key(vm, &key) {
        return Err(mutable_key_error(vm, "MutMap").into());
    }
    let (bucket, slot) = locate(vm, id, key)?;
    match slot {
        Some(index) => {
            let previous = vm.heap.mut_map(id).entry_at(index).expect("slot from locate() is live").1;
            vm.heap.mut_map_mut(id).set_value_at(index, value);
            Ok(wrap_some(vm, previous)?)
        }
        None => {
            vm.heap
                .mut_map_mut(id)
                .insert_new(bucket, key, value)
                .map_err(|err| map_mutation_error(err, "MutMap"))?;
            Ok(vm.none_value())
        }
    }
}

/// Signature: `MutMap::remove(_)` — removes the association whose key is
/// equivalent to `key`, returning the removed value or `None`.
///
/// # Errors
///
/// Propagates a `hash`/`==` callback failure or a re-entrant mutation rejection.
#[telos_native_macros::primitive(MutMap, "remove(_)")]
pub fn mut_map_remove(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    let (_, slot) = locate(vm, id, args[0])?;
    match slot {
        Some(index) => {
            let (_, removed) = vm.heap.mut_map_mut(id).remove_at(index).map_err(|err| map_mutation_error(err, "MutMap"))?;
            Ok(wrap_some(vm, removed)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Signature: `MutMap::clear` — removes every association.
///
/// Clearing an already-empty map is a no-op and does not advance the version.
///
/// # Errors
///
/// Returns a catchable `ConcurrentMutation` if a key's `hash`/`==` is in flight.
#[telos_native_macros::primitive(MutMap, "clear")]
pub fn mut_map_clear(vm: &mut VM, receiver: &Value, _args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    if vm.heap.mut_map(id).is_locked() {
        return Err(map_mutation_error(MapMutationError::Locked, "MutMap").into());
    }
    vm.heap.mut_map_mut(id).clear();
    Ok(vm.unit_value())
}

/// Signature: `MutMap::clone` — an independent mutable copy that preserves
/// representatives, encounter order, and cached key hashes.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutMap`.
#[telos_native_macros::primitive(MutMap, "clone")]
pub fn mut_map_clone(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    let copy = vm.heap.mut_map(id).clone();
    Ok(Value::obj(vm.heap.alloc_mut_map_with(copy)))
}

/// Signature: `MutMap::freeze` — the persistent `Map` with the same representatives,
/// values, and encounter order, built from cached key hashes without re-running
/// any key callback.
///
/// # Errors
///
/// Propagates an internal invariant failure from the persistent trie.
#[telos_native_macros::primitive(MutMap, "freeze")]
pub fn mut_map_to_map(vm: &mut VM, receiver: &Value, _args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    let entries: Vec<(Value, i64, Value)> = vm.heap.mut_map(id).hashed_entries().map(|(key, value, hash)| (key, hash, value)).collect();
    let keyed = persistent_keyed::from_hashed_entries(vm, entries)?;
    Ok(Value::obj(vm.heap.alloc_map_with(keyed)))
}

/// Signature: `MutMap::rawEntryAt(_)` — the `(key:, value:)` entry at encounter
/// index `index`.
///
/// Internal bridge for `MutMapIter`. The caller establishes bounds.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutMap` or the index
/// is not a non-negative integer; [`RuntimeError::Internal`] if it is out of range.
#[telos_native_macros::primitive(MutMap, "rawEntryAt(_)", visibility = internal)]
pub fn mut_map_raw_entry_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    let index = expect_index(&args[0])?;
    let Some((key, value)) = vm.heap.mut_map(id).entry_at(index) else {
        return Err(RuntimeError::Internal(format!("MutMap encounter index {index} out of range (internal invariant violation)")).into());
    };
    let key_label = vm.get_or_intern("key");
    let value_label = vm.get_or_intern("value");
    finish_tuple_value(vm, Vec::new(), vec![(key_label, key), (value_label, value)])
}

/// Signature: `MutMap::mutationVersion` — the monotonic structural-mutation version.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MutMap`.
#[telos_native_macros::primitive(MutMap, "mutationVersion", visibility = internal)]
pub fn mut_map_mutation_version(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    Ok(Value::int(vm.heap.mut_map(id).version() as i64))
}

/// Signature: `MutMap.class::rawFromMap(_)` — a mutable copy of a persistent
/// `Map`, rebuilt from its cached key hashes without re-running key callbacks.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `source` is not a `Map`.
#[telos_native_macros::primitive(MutMap, "rawFromMap(_)", side = class, visibility = internal)]
pub fn mut_map_raw_from_map(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let source = expect_map(vm, &args[0])?;
    let base = vm.heap.map(source).clone();
    let mut backing = MapObject::new();
    for entry in persistent_keyed::live_entries(&vm.heap, &base) {
        let key = persistent_keyed::entry_key(&vm.heap, entry);
        let value = persistent_keyed::entry_value(&vm.heap, entry);
        let hash = persistent_keyed::entry_hash(&vm.heap, entry);
        backing
            .insert_new(hash, key, value)
            .map_err(|err| map_mutation_error(err, "MutMap"))?;
    }
    Ok(Value::obj(vm.heap.alloc_mut_map_with(backing)))
}

/// Signature: `MutMap::rawAssertVersion(_)` — fails fast when the structural
/// mutation version no longer equals `expected`.
///
/// Internal guard for `MutMapIter`, mirroring `MutSet::rawAssertVersion`.
///
/// # Errors
///
/// Returns a catchable `ConcurrentMutation` when the version has changed, or
/// [`RuntimeError::Type`] if the receiver is not a `MutMap`.
#[telos_native_macros::primitive(MutMap, "rawAssertVersion(_)", visibility = internal)]
pub fn mut_map_assert_version(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_mut_map(vm, receiver)?;
    if vm.heap.mut_map(id).version() as i64 != args[0].as_int().unwrap_or(-1) {
        return Err(RuntimeError::ConcurrentMutation { collection: "MutMap" }.into());
    }
    Ok(vm.unit_value())
}
