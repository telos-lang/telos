//! Shared machinery for the persistent keyed collections `Set` and `Map`.
//!
//! Each key class is stored as one immutable heap array, its *entry*:
//!
//! | slot | content |
//! |------|---------|
//! | [`ENTRY_KEY`] | the stored representative of the key class |
//! | [`ENTRY_VALUE`] | the mapped value (`nil` for `Set`) |
//! | [`ENTRY_ORDINAL`] | the encounter ordinal, as an `Int` |
//! | [`ENTRY_HASH`] | the canonical key hash, as an `Int` |
//!
//! The entry is the HAMT leaf payload (so lookups return the representative and
//! value) and also the element of the encounter-order index. Caching the hash
//! lets conversions to and from the mutable collections run without re-sending
//! `hash` to user code.

use crate::error::{RuntimeError, VmDriveResult};
use crate::heap::{Heap, ObjRef, PersistentKeyedObject};
use crate::primitive::persistent_hash;
use crate::primitive::persistent_order;
use crate::value::Value;
use crate::vm::VM;

/// Entry slot holding the representative key.
pub(crate) const ENTRY_KEY: usize = 0;
/// Entry slot holding the mapped value (`nil` for `Set`).
pub(crate) const ENTRY_VALUE: usize = 1;
/// Entry slot holding the encounter ordinal.
pub(crate) const ENTRY_ORDINAL: usize = 2;
/// Entry slot holding the cached canonical key hash.
pub(crate) const ENTRY_HASH: usize = 3;

/// Reads one slot of an entry, yielding `nil` for a malformed entry.
fn entry_slot(heap: &Heap, entry: ObjRef, slot: usize) -> Value {
    heap.array(entry).get(slot).unwrap_or_else(Value::nil)
}

/// Returns the representative key stored in `entry`.
pub(crate) fn entry_key(heap: &Heap, entry: ObjRef) -> Value {
    entry_slot(heap, entry, ENTRY_KEY)
}

/// Returns the mapped value stored in `entry`.
pub(crate) fn entry_value(heap: &Heap, entry: ObjRef) -> Value {
    entry_slot(heap, entry, ENTRY_VALUE)
}

/// Returns the encounter ordinal stored in `entry`.
pub(crate) fn entry_ordinal(heap: &Heap, entry: ObjRef) -> usize {
    entry_slot(heap, entry, ENTRY_ORDINAL).as_int().unwrap_or(0).max(0) as usize
}

/// Returns the cached canonical key hash stored in `entry`.
pub(crate) fn entry_hash(heap: &Heap, entry: ObjRef) -> i64 {
    entry_slot(heap, entry, ENTRY_HASH).as_int().unwrap_or(0)
}

/// Builds the internal-invariant error raised when an entry slot is malformed.
fn malformed_entry() -> RuntimeError {
    RuntimeError::Internal("persistent keyed collection holds a malformed entry".to_string())
}

/// Finds the live entry whose key class contains `key`.
///
/// Runs the canonical `hash` and `==` sends through the persistent hash trie.
///
/// # Errors
///
/// Propagates any failure raised by a user `hash` or `==` callback.
pub(crate) fn find(vm: &mut VM, collection: &PersistentKeyedObject, key: Value) -> VmDriveResult<Option<ObjRef>> {
    Ok(persistent_hash::lookup(vm, collection.root(), key)?.and_then(|payload| payload.as_obj()))
}

/// Outcome of inserting or replacing one key class.
pub(crate) enum Upsert {
    /// The class was already present and the update kept the collection as it was.
    Unchanged,
    /// The collection after the update.
    Updated(PersistentKeyedObject),
}

/// Inserts `value` under the key class of `key`, or updates the existing class.
///
/// With `keep_existing` set, an already-present class leaves the collection
/// unchanged (`Set` semantics: the stored representative and ordinal win).
/// Otherwise the existing representative keeps its ordinal and takes `value`
/// (`Map` semantics).
///
/// # Errors
///
/// Propagates a user `hash` or `==` failure, or an internal invariant violation.
pub(crate) fn upsert(vm: &mut VM, base: &PersistentKeyedObject, key: Value, value: Value, keep_existing: bool) -> VmDriveResult<Upsert> {
    let mut plan = persistent_hash::prepare_insert(vm, base.root(), key, Value::nil())?;
    match plan.old_payload {
        Some(old) => {
            let old_entry = old.as_obj().ok_or_else(malformed_entry)?;
            if keep_existing || entry_value(&vm.heap, old_entry).same_bits(value) {
                return Ok(Upsert::Unchanged);
            }
            let ordinal = entry_ordinal(&vm.heap, old_entry);
            let representative = entry_key(&vm.heap, old_entry);
            let hash = entry_hash(&vm.heap, old_entry);
            let entry = vm.heap.alloc_array(vec![representative, value, Value::int(ordinal as i64), Value::int(hash)]);
            plan.payload = Value::obj(entry);
            let (root, _) = persistent_hash::commit_insert(&mut vm.heap, plan);
            let order = persistent_order::set(&mut vm.heap, base.order(), base.order_depth(), ordinal, Value::obj(entry));
            Ok(Upsert::Updated(PersistentKeyedObject::with_parts(
                Some(root),
                Some(order),
                base.order_depth(),
                base.order_len(),
                base.len(),
            )))
        }
        None => {
            let ordinal = base.order_len();
            let entry = vm.heap.alloc_array(vec![key, value, Value::int(ordinal as i64), Value::int(plan.hash)]);
            plan.payload = Value::obj(entry);
            let (root, _) = persistent_hash::commit_insert(&mut vm.heap, plan);
            let (order, depth) = persistent_order::push(&mut vm.heap, base.order(), base.order_depth(), ordinal, Value::obj(entry));
            Ok(Upsert::Updated(PersistentKeyedObject::with_parts(
                Some(root),
                Some(order),
                depth,
                ordinal + 1,
                base.len() + 1,
            )))
        }
    }
}

/// Removes the key class of `key`.
///
/// Returns the collection without that class together with the removed entry,
/// or `None` when no class matches.
///
/// # Errors
///
/// Propagates a user `hash` or `==` failure, or an internal invariant violation.
pub(crate) fn remove(vm: &mut VM, base: &PersistentKeyedObject, key: Value) -> VmDriveResult<Option<(PersistentKeyedObject, ObjRef)>> {
    let plan = persistent_hash::prepare_remove(vm, base.root(), key)?;
    let Some(removed) = plan.removed_payload else {
        return Ok(None);
    };
    let entry = removed.as_obj().ok_or_else(malformed_entry)?;
    let ordinal = entry_ordinal(&vm.heap, entry);
    let (root, _) = persistent_hash::commit_remove(&mut vm.heap, plan);
    let order = persistent_order::set(&mut vm.heap, base.order(), base.order_depth(), ordinal, Value::nil());
    let next = PersistentKeyedObject::with_parts(root, Some(order), base.order_depth(), base.order_len(), base.len() - 1);
    Ok(Some((next, entry)))
}

/// Returns the first live entry at or after encounter ordinal `cursor`, together
/// with the ordinal to resume from.
pub(crate) fn next_live(heap: &Heap, base: &PersistentKeyedObject, cursor: usize) -> Option<(ObjRef, usize)> {
    let mut index = cursor;
    while index < base.order_len() {
        if let Some(entry) = persistent_order::get(heap, base.order(), base.order_depth(), index).and_then(|slot| slot.as_obj()) {
            return Some((entry, index + 1));
        }
        index += 1;
    }
    None
}

/// Width of one persistent encounter-order leaf.
const ORDER_LEAF_WIDTH: usize = 32;

/// Returns the first live entry at or after `cursor`, retaining the current
/// 32-slot order leaf across calls.
///
/// The returned tuple is:
///
/// ```text
/// (entry, next_cursor, cached_leaf_start, cached_leaf)
/// ```
///
/// Full traversal performs one root-to-leaf descent per 32 encounter ordinals
/// rather than one descent per ordinal.
pub(crate) fn next_live_cached(
    heap: &Heap,
    base: &PersistentKeyedObject,
    cursor: usize,
    cached_leaf_start: usize,
    cached_leaf: Option<ObjRef>,
) -> Option<(ObjRef, usize, usize, Option<ObjRef>)> {
    let mut index = cursor;
    let mut leaf_start = cached_leaf_start;
    let mut leaf = cached_leaf;

    while index < base.order_len() {
        let block_start = index & !(ORDER_LEAF_WIDTH - 1);
        if leaf.is_none() || leaf_start != block_start {
            leaf_start = block_start;
            leaf = persistent_order::leaf_for_index(&heap, base.order(), base.order_depth(), index);
        }

        let block_end = (block_start + ORDER_LEAF_WIDTH).min(base.order_len());
        if let Some(leaf_id) = leaf {
            while index < block_end {
                let slot = index - block_start;
                if let Some(entry) = heap.array(leaf_id).get(slot).and_then(|value| value.as_obj()) {
                    return Some((entry, index + 1, leaf_start, leaf));
                }
                index += 1;
            }
        } else {
            index = block_end;
        }
    }

    None
}

/// Returns every live entry in encounter order.
pub(crate) fn live_entries(heap: &Heap, base: &PersistentKeyedObject) -> Vec<ObjRef> {
    let mut entries = Vec::with_capacity(base.len());
    let mut cursor = 0;
    while let Some((entry, next)) = next_live(heap, base, cursor) {
        entries.push(entry);
        cursor = next;
    }
    entries
}

/// Mixes one key hash into a well-distributed 64-bit value.
fn mix(hash: i64) -> i64 {
    let mut z = (hash as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) as i64
}

/// Order-independent extensional hash over the stored key hashes.
///
/// Equal collections hash equally regardless of encounter order or the
/// representative kept for an equivalent key class.
pub(crate) fn key_hash_digest(heap: &Heap, base: &PersistentKeyedObject) -> i64 {
    let mut digest = 0i64;
    let mut cursor = 0usize;
    while let Some((entry, next)) = next_live(heap, base, cursor) {
        digest = digest.wrapping_add(mix(entry_hash(heap, entry)));
        cursor = next;
    }
    digest
}

/// Combines a key's canonical hash with its mapped value's hash into one
/// order-independent contribution to a map digest.
pub(crate) fn entry_digest(key_hash: i64, value_hash: i64) -> i64 {
    mix(mix(key_hash) ^ value_hash)
}

/// Builds a persistent collection from `(key, hash, value)` triples that are
/// already distinct and in encounter order.
///
/// Runs no user callback: each key's canonical hash is taken from the triple.
/// This is the callback-free bridge from a mutable collection's cached hashes.
///
/// # Errors
///
/// Returns an internal invariant error only if the trie refuses an update.
pub(crate) fn from_hashed_entries(vm: &mut VM, entries: Vec<(Value, i64, Value)>) -> VmDriveResult<PersistentKeyedObject> {
    let mut acc = PersistentKeyedObject::new();
    for (key, hash, value) in entries {
        let ordinal = acc.order_len();
        let entry = vm.heap.alloc_array(vec![key, value, Value::int(ordinal as i64), Value::int(hash)]);
        let plan = persistent_hash::prepare_insert_distinct(vm, acc.root(), key, hash, Value::obj(entry))?;
        let (root, _) = persistent_hash::commit_insert(&mut vm.heap, plan);
        let (order, depth) = persistent_order::push(&mut vm.heap, acc.order(), acc.order_depth(), ordinal, Value::obj(entry));
        acc = PersistentKeyedObject::with_parts(Some(root), Some(order), depth, ordinal + 1, acc.len() + 1);
    }
    Ok(acc)
}

/// Returns every live `(key, value)` pair in encounter order.
pub(crate) fn entry_pairs(heap: &Heap, base: &PersistentKeyedObject) -> Vec<(Value, Value)> {
    live_entries(heap, base)
        .into_iter()
        .map(|entry| (entry_key(heap, entry), entry_value(heap, entry)))
        .collect()
}
