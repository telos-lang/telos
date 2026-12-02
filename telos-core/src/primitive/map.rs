//! Native primitives for the persistent immutable hash map `Map<K, V>`.
//!
//! Key equivalence uses the canonical `Hash<K>` witness through the shared
//! persistent hash trie ([`crate::primitive::persistent_keyed`]). Encounter order
//! is kept in a persistent order index. Every update returns a new map and
//! leaves the receiver unchanged.
//!
//! The public surface (`size`, `get`, `setting`, `removing`, and the conditional
//! `hash`) is bound directly to these primitives; no `raw*` forwarder sits
//! between them.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::{ObjRef, Object};
use crate::primitive::option::wrap_some;
use crate::primitive::ordered_hash::hash_key;
use crate::primitive::persistent_keyed::{self, Upsert};
use crate::primitive::{expect_map, is_mutable_collection_key, mutable_key_error};
use crate::product::finish_tuple_value;
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Map.class::call()` — allocates the canonical empty map.
#[telos_native_macros::primitive(Map, "call()", side = class, types = "() -> Self", flow = receiver)]
pub fn map_class_new(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(vm.heap.alloc_map()))
}

/// Signature: `Map::size` — the number of distinct key-equivalence classes.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Map`.
#[telos_native_macros::primitive(Map, "size")]
pub fn map_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_map(vm, receiver)?;
    Ok(Value::int(vm.heap.map(id).len() as i64))
}

/// Signature: `Map::get(_)` — the mapped value for the key class containing
/// `query`, or `None`.
///
/// `query` is intentionally `Any`: the `Hash` witness decides whether it belongs
/// to `K`'s key domain. Values outside that domain simply miss.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Map`, or propagates
/// a `hash`/`==` callback failure.
#[telos_native_macros::primitive(Map, "get(_)")]
pub fn map_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_map(vm, receiver)?;
    let base = vm.heap.map(id).clone();
    match persistent_keyed::find(vm, &base, args[0])? {
        Some(entry) => {
            let value = persistent_keyed::entry_value(&vm.heap, entry);
            Ok(wrap_some(vm, value)?)
        }
        None => Ok(vm.none_value()),
    }
}

/// Signature: `Map::setting(_,for)` — the map with `key` associated to `value`.
///
/// An existing equivalent key keeps its representative and encounter position
/// and takes the new value.
///
/// # Errors
///
/// Returns a catchable `Error` if `key` is a mutable collection; propagates a
/// `hash`/`==` callback failure.
#[telos_native_macros::primitive(Map, "setting(_,for)")]
pub fn map_setting(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_map(vm, receiver)?;
    let value = args[0];
    let key = args[1];
    if is_mutable_collection_key(vm, &key) {
        return Err(mutable_key_error(vm, "Map").into());
    }
    let base = vm.heap.map(id).clone();
    match persistent_keyed::upsert(vm, &base, key, value, false)? {
        Upsert::Updated(next) => Ok(Value::obj(vm.heap.alloc_map_with(next))),
        Upsert::Unchanged => Ok(*receiver),
    }
}

/// Signature: `Map::removing(_)` — the map without the association whose key is
/// equivalent to `key`. An absent key returns the receiver itself.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Map`; propagates a
/// `hash`/`==` callback failure.
#[telos_native_macros::primitive(Map, "removing(_)")]
pub fn map_removing(vm: &mut VM, receiver: &Value, args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_map(vm, receiver)?;
    let base = vm.heap.map(id).clone();
    match persistent_keyed::remove(vm, &base, args[0])? {
        Some((next, _)) => Ok(Value::obj(vm.heap.alloc_map_with(next))),
        None => Ok(*receiver),
    }
}

/// Signature: `Map::hash` — the order-independent extensional hash.
///
/// Available only when `V |= Hash`. Each entry contributes its cached key hash
/// combined with the value's `Hash` witness, so equal maps hash equally
/// regardless of encounter order.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `Map`; propagates a
/// `hash` callback failure from a mapped value.
#[telos_native_macros::primitive(Map, "hash")]
pub fn map_hash(vm: &mut VM, receiver: &Value, _args: &[Value]) -> VmDriveResult<Value> {
    let id = expect_map(vm, receiver)?;
    let base = vm.heap.map(id).clone();
    // Keep the source rooted across user value-hash callbacks, including
    // direct native callers. The order tree and cached leaf are immutable.
    let depth = vm.temp_root_depth();
    vm.push_temp_root(*receiver);
    let result = (|| -> VmDriveResult<Value> {
        let mut digest = 0i64;
        let mut cursor = 0;
        let mut leaf_start = 0;
        let mut leaf = None;
        while let Some((entry, next, start, cached)) = persistent_keyed::next_live_cached(&vm.heap, &base, cursor, leaf_start, leaf) {
            let key_hash = persistent_keyed::entry_hash(&vm.heap, entry);
            let value = persistent_keyed::entry_value(&vm.heap, entry);
            cursor = next;
            leaf_start = start;
            leaf = cached;
            let value_hash = hash_key(vm, value)?;
            digest = digest.wrapping_add(persistent_keyed::entry_digest(key_hash, value_hash));
        }
        Ok(Value::int(digest))
    })();
    vm.truncate_temp_roots(depth);
    result
}

/// Extracts a `MapIter` handle from a receiver value.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `value` is not a `MapIter`.
fn expect_map_iter(vm: &VM, value: &Value) -> PhResult<ObjRef> {
    if let Some(id) = value.as_obj() {
        if matches!(vm.heap.get(id), Object::MapIter(_)) {
            return Ok(id);
        }
    }
    Err(RuntimeError::Type {
        expected: "MapIter",
        found: value.type_name(),
    }
    .into())
}

/// Signature: `MapIter.class::call(_)` — a fresh cursor over `source`.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if `source` is not a `Map`.
#[telos_native_macros::primitive(MapIter, "call(_)", side = class, types = "(Map) -> MapIter", flow = receiver)]
pub fn map_iter_class_new(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let source = expect_map(vm, &args[0])?;
    Ok(Value::obj(vm.heap.alloc_map_iter(source)))
}

/// Signature: `MapIter::next` — the next `(key:, value:)` entry in encounter
/// order, or `None`.
///
/// Once `None` is returned, every later call returns `None`.
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not a `MapIter`.
#[telos_native_macros::primitive(MapIter, "next")]
pub fn map_iter_next(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let iter = expect_map_iter(vm, receiver)?;
    let (source, cursor, cached_leaf_start, cached_leaf, done) = {
        let state = vm.heap.map_iter_mut(iter);
        let (cached_leaf_start, cached_leaf) = state.cached_leaf();
        (state.source(), state.cursor(), cached_leaf_start, cached_leaf, state.is_done())
    };
    if done {
        return Ok(vm.none_value());
    }
    let base = vm.heap.map(source).clone();
    match persistent_keyed::next_live_cached(&vm.heap, &base, cursor, cached_leaf_start, cached_leaf) {
        Some((entry, next, leaf_start, leaf)) => {
            let key = persistent_keyed::entry_key(&vm.heap, entry);
            let value = persistent_keyed::entry_value(&vm.heap, entry);
            let state = vm.heap.map_iter_mut(iter);
            state.cache_leaf(leaf_start, leaf);
            state.advance_to(next);
            let key_label = vm.get_or_intern("key");
            let value_label = vm.get_or_intern("value");
            let pair = finish_tuple_value(vm, Vec::new(), vec![(key_label, key), (value_label, value)])?;
            Ok(wrap_some(vm, pair)?)
        }
        None => {
            vm.heap.map_iter_mut(iter).finish();
            Ok(vm.none_value())
        }
    }
}

/// Adds one map-literal entry to the persistent map `map`, returning the new
/// map. Duplicate keys are rejected by the literal lowering, not here.
///
/// # Errors
///
/// Returns a catchable `Error` if `key` is a mutable collection; propagates a
/// `hash`/`==` callback failure.
pub(crate) fn map_literal_insert_unique(vm: &mut VM, map: Value, key: Value, value: Value) -> VmDriveResult<Value> {
    let id = expect_map(vm, &map)?;
    if is_mutable_collection_key(vm, &key) {
        return Err(mutable_key_error(vm, "Map").into());
    }
    let base = vm.heap.map(id).clone();
    if persistent_keyed::find(vm, &base, key)?.is_some() {
        return Err(duplicate_key_error(vm).into());
    }
    match persistent_keyed::upsert(vm, &base, key, value, false)? {
        Upsert::Updated(next) => Ok(Value::obj(vm.heap.alloc_map_with(next))),
        Upsert::Unchanged => Ok(map),
    }
}

/// Builds the catchable `DuplicateKeyError` raised by a repeated map-literal key.
///
/// The class is defined in `core.telos`, so it is resolved from the loaded prelude
/// rather than widening the Rust-installed class floor.
fn duplicate_key_error(vm: &mut VM) -> RuntimeError {
    let rendered = "duplicate Map literal key".to_string();
    let class_name = vm.interner.intern("DuplicateKeyError");
    let binding = vm
        .prelude_bindings
        .get(&class_name)
        .copied()
        .expect("DuplicateKeyError is defined by the Universe sources");
    let class_value = vm
        .heap
        .module(binding.module)
        .get_by_slot(binding.slot as usize)
        .expect("DuplicateKeyError prelude binding is initialized");
    let class_id = crate::primitive::expect_class(vm, &class_value).expect("DuplicateKeyError global is a class");
    let field_count = vm.heap.class(class_id).field_count;
    let mut instance = crate::heap::InstanceObject::new(class_id, field_count);
    instance.slots[0] = vm.alloc_string_value(rendered.clone());
    let error = Value::obj(vm.heap.alloc(crate::heap::Object::Instance(instance)));
    RuntimeError::Raise {
        error,
        rendered,
        traceback: None,
        help: None,
    }
}
