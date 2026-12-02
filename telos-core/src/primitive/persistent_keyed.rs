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
            // Only exact representation equality: no additional user Eq
            // callback or assumption about the retained key witness.
            if keep_existing || entry_value(&vm.heap, old_entry).same_bits(value) {
                return Ok(Upsert::Unchanged);
            }
            let ordinal = entry_ordinal(&vm.heap, old_entry);
            let representative = entry_key(&vm.heap, old_entry);
            let hash = entry_hash(&vm.heap, old_entry);
            let entry = vm
                .heap
                .alloc_frozen_array(vec![representative, value, Value::int(ordinal as i64), Value::int(hash)]);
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
            let entry = vm.heap.alloc_frozen_array(vec![key, value, Value::int(ordinal as i64), Value::int(plan.hash)]);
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
    // The last removal needs no tombstone or path copy. Publish the canonical
    // empty representation while older versions continue to own their roots.
    if base.len() == 1 {
        return Ok(Some((PersistentKeyedObject::new(), entry)));
    }
    let ordinal = entry_ordinal(&vm.heap, entry);
    let (root, _) = persistent_hash::commit_remove(&mut vm.heap, plan);
    let order = persistent_order::remove(&mut vm.heap, base.order(), base.order_depth(), ordinal);
    let next = PersistentKeyedObject::with_parts(root, order, base.order_depth(), base.order_len(), base.len() - 1);
    Ok(Some((next, entry)))
}

/// Returns the first live entry at or after encounter ordinal `cursor`, together
/// with the ordinal to resume from.
#[cfg(test)]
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
const ORDER_LEAF_WIDTH: usize = persistent_order::WIDTH;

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
            match persistent_order::leaf_or_next(heap, base.order(), base.order_depth(), index) {
                Ok(found) => leaf = Some(found),
                Err(next) => {
                    leaf = None;
                    index = next.min(base.order_len());
                    continue;
                }
            }
        }

        let block_end = block_start.saturating_add(ORDER_LEAF_WIDTH).min(base.order_len());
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
    let mut leaf_start = 0;
    let mut leaf = None;
    while let Some((entry, next, start, cached)) = next_live_cached(heap, base, cursor, leaf_start, leaf) {
        entries.push(entry);
        cursor = next;
        leaf_start = start;
        leaf = cached;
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
    let mut cursor = 0;
    let mut leaf_start = 0;
    let mut leaf = None;
    while let Some((entry, next, start, cached)) = next_live_cached(heap, base, cursor, leaf_start, leaf) {
        digest = digest.wrapping_add(mix(entry_hash(heap, entry)));
        cursor = next;
        leaf_start = start;
        leaf = cached;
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
/// Accepts only the heap, so reentrant guest dispatch is impossible.
pub(crate) fn from_hashed_entries(heap: &mut Heap, entries: Vec<(Value, i64, Value)>) -> PersistentKeyedObject {
    let len = entries.len();
    let mut order_entries = Vec::with_capacity(len);
    let mut hashed_entries = Vec::with_capacity(len);
    for (ordinal, (key, hash, value)) in entries.into_iter().enumerate() {
        let entry = Value::obj(heap.alloc_frozen_array(vec![key, value, Value::int(ordinal as i64), Value::int(hash)]));
        hashed_entries.push((key, hash, entry));
        order_entries.push(entry);
    }
    let root = persistent_hash::build_distinct(heap, hashed_entries);
    let (order, depth) = persistent_order::from_dense_entries(heap, order_entries);
    PersistentKeyedObject::with_parts(root, order, depth, len, len)
}

/// Returns every live `(key, value)` pair in encounter order.
pub(crate) fn entry_pairs(heap: &Heap, base: &PersistentKeyedObject) -> Vec<(Value, Value)> {
    live_entries(heap, base)
        .into_iter()
        .map(|entry| (entry_key(heap, entry), entry_value(heap, entry)))
        .collect()
}

#[cfg(test)]
mod order_cursor_tests {
    use super::*;
    use crate::heap::KeyedIterObject;

    #[test]
    fn exact_bit_map_update_reuses_native_receiver() {
        use crate::primitive::map::{map_get, map_setting};
        let mut vm = VM::new_native();
        let empty = Value::obj(vm.heap.alloc_map());
        let original = map_setting(&mut vm, &empty, &[Value::int(10), Value::int(1)]).unwrap();
        let unchanged = map_setting(&mut vm, &original, &[Value::int(10), Value::int(1)]).unwrap();
        assert!(original.same_bits(unchanged));
        let changed = map_setting(&mut vm, &original, &[Value::int(11), Value::int(1)]).unwrap();
        assert!(!original.same_bits(changed));
        assert_eq!(map_get(&mut vm, &original, &[Value::int(1)]).unwrap().unwrap_some(), Some(Value::int(10)));
        assert_eq!(map_get(&mut vm, &changed, &[Value::int(1)]).unwrap().unwrap_some(), Some(Value::int(11)));
    }

    #[test]
    fn removing_last_entry_releases_current_order_history() {
        let mut vm = VM::new_native();
        let mut base = PersistentKeyedObject::new();
        for i in 0..70 {
            let Upsert::Updated(updated) = upsert(&mut vm, &base, Value::int(i), Value::int(i * 10), false).unwrap() else {
                panic!("distinct key must update");
            };
            base = updated;
        }
        let historical = vm.heap.alloc_map_with(base.clone());
        for i in 0..69 {
            base = remove(&mut vm, &base, Value::int(i)).unwrap().unwrap().0;
        }
        assert_eq!(base.order_len(), 70);
        let singleton = vm.heap.alloc_map_with(base.clone());
        let (empty, removed) = remove(&mut vm, &base, Value::int(69)).unwrap().unwrap();
        assert_eq!(entry_value(&vm.heap, removed), Value::int(690));
        assert!(empty.is_empty());
        assert_eq!(empty.order_len(), 0);
        assert_eq!(empty.order_depth(), 0);
        assert!(empty.root().is_none());
        assert!(empty.order().is_none());

        let Upsert::Updated(reinserted) = upsert(&mut vm, &empty, Value::int(99), Value::int(42), false).unwrap() else {
            panic!("inserting into empty collection must update");
        };
        assert_eq!(reinserted.order_len(), 1);
        let newest = vm.heap.alloc_map_with(reinserted.clone());
        vm.heap.collect(&[historical, singleton, newest]);
        assert_eq!(live_entries(&vm.heap, &base).len(), 1);
        assert_eq!(entry_pairs(&vm.heap, &reinserted), vec![(Value::int(99), Value::int(42))]);
        assert_eq!(vm.heap.map(historical).len(), 70);
    }

    #[test]
    fn bulk_hamt_matches_incremental_with_signed_deep_and_collision_hashes() {
        let mut vm = VM::new_native();
        // Diverge at the final four hash bits, and preserve order within
        // several full-hash collision groups.
        let triples: Vec<_> = (0..257)
            .map(|i| {
                let hash = match i % 7 {
                    0 => 17,
                    1 => 17 | (1_i64 << 60),
                    2 => 17 | i64::MIN,
                    3 => -1,
                    4 => 0,
                    5 => i * 31,
                    _ => -i * 17,
                };
                (Value::int(i), hash, Value::int(i * 3))
            })
            .collect();
        let mut incremental = None;
        for &(key, hash, value) in &triples {
            let plan = persistent_hash::prepare_insert_distinct(&mut vm, incremental, key, hash, value).unwrap();
            incremental = Some(persistent_hash::commit_insert(&mut vm.heap, plan).0);
        }
        let before = vm.heap.live_count();
        let bulk = persistent_hash::build_distinct(&mut vm.heap, triples);
        let allocated = vm.heap.live_count() - before;
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        persistent_hash::collect_entries(&vm.heap, incremental, &mut expected);
        persistent_hash::collect_entries(&vm.heap, bulk, &mut actual);
        assert_eq!(actual, expected, "trie traversal and collision order agree");
        let mut roots = vec![incremental.unwrap(), bulk.unwrap()];
        vm.heap.collect(&roots);
        let mut after_gc = Vec::new();
        persistent_hash::collect_entries(&vm.heap, bulk, &mut after_gc);
        assert_eq!(after_gc, expected);
        roots.remove(0);
        vm.heap.collect(&roots);
        assert_eq!(vm.heap.live_count(), allocated, "bulk build allocates only retained nodes");
    }

    #[test]
    #[ignore = "exploratory bulk HAMT construction timing; run explicitly"]
    fn p17_bulk_hamt_construction_probe() {
        use std::time::Instant;

        for count in [128_i64, 1024, 4096] {
            for collision in [false, true] {
                let triples: Vec<_> = (0..count)
                    .map(|i| {
                        let hash = if collision { 17 } else { mix(i) };
                        (Value::int(i), hash, Value::int(i * 3))
                    })
                    .collect();
                let mut vm = VM::new_native();
                let before = vm.heap.refresh_live_estimated_bytes();
                let start = Instant::now();
                let mut incremental = None;
                for &(key, hash, value) in &triples {
                    let plan = persistent_hash::prepare_insert_distinct(&mut vm, incremental, key, hash, value).unwrap();
                    incremental = Some(persistent_hash::commit_insert(&mut vm.heap, plan).0);
                }
                let incremental_ns = start.elapsed().as_nanos();
                let incremental_bytes = vm.heap.refresh_live_estimated_bytes() - before;
                let before = vm.heap.refresh_live_estimated_bytes();
                let start = Instant::now();
                let bulk = persistent_hash::build_distinct(&mut vm.heap, triples);
                let bulk_ns = start.elapsed().as_nanos();
                let bulk_bytes = vm.heap.refresh_live_estimated_bytes() - before;
                let mut expected = Vec::new();
                let mut actual = Vec::new();
                persistent_hash::collect_entries(&vm.heap, incremental, &mut expected);
                persistent_hash::collect_entries(&vm.heap, bulk, &mut actual);
                assert_eq!(expected, actual);
                assert_eq!(actual.len(), count as usize);
                println!(
                    "count={count} collision={collision} incremental_ns={incremental_ns} bulk_ns={bulk_ns} incremental_bytes={incremental_bytes} bulk_bytes={bulk_bytes}"
                );
            }
        }
    }

    #[test]
    fn cached_hash_rebuild_preserves_full_collision_entries() {
        let mut vm = VM::new_native();
        let triples: Vec<_> = (0..96).map(|i| (Value::int(i), 17, Value::int(i * 3))).collect();
        let built = from_hashed_entries(&mut vm.heap, triples.clone());
        let mut trie_entries = Vec::new();
        persistent_hash::collect_entries(&vm.heap, built.root(), &mut trie_entries);
        assert_eq!(trie_entries.len(), triples.len());
        assert_eq!(built.len(), triples.len());
        for (ordinal, entry) in live_entries(&vm.heap, &built).into_iter().enumerate() {
            let (key, hash, value) = triples[ordinal];
            assert_eq!(entry_key(&vm.heap, entry), key);
            assert_eq!(entry_hash(&vm.heap, entry), hash);
            assert_eq!(entry_value(&vm.heap, entry), value);
            assert_eq!(entry_ordinal(&vm.heap, entry), ordinal);
            assert!(trie_entries.contains(&(key, Value::obj(entry))));
        }
    }

    // Native-only exploratory P18 probe. No production threshold is selected;
    // source dispatch, value hashing and end-to-end GC are separate gates.
    #[test]
    #[ignore = "exploratory native churn timing; run explicitly"]
    fn p18_churn_rebuild_probe() {
        use std::hint::black_box;
        use std::time::Instant;

        const N: i64 = 128;
        const REPEATS: usize = 100;
        for ratio in [1, 2, 4, 8, 32] {
            let mut vm = VM::new_native();
            let mut base = PersistentKeyedObject::new();
            let root_depth = vm.temp_root_depth();
            let mut history = Vec::new();
            for i in 0..N * ratio {
                if i >= N {
                    let depth = vm.temp_root_depth();
                    if let Some(order) = base.order() {
                        vm.push_temp_root(Value::obj(order));
                    }
                    base = remove(&mut vm, &base, Value::int(i - N)).unwrap().unwrap().0;
                    vm.truncate_temp_roots(depth);
                }
                let depth = vm.temp_root_depth();
                if let Some(order) = base.order() {
                    vm.push_temp_root(Value::obj(order));
                }
                let Upsert::Updated(updated) = upsert(&mut vm, &base, Value::int(i), Value::int(i * 3), false).unwrap() else {
                    panic!("distinct key must update");
                };
                base = updated;
                vm.truncate_temp_roots(depth);
                if i % 100 == 99 {
                    let version = vm.heap.alloc_map_with(base.clone());
                    vm.push_temp_root(Value::obj(version));
                    history.push((version, i));
                }
            }
            assert_eq!(base.len(), N as usize);
            assert_eq!(base.order_len(), (N * ratio) as usize);
            let expected = entry_pairs(&vm.heap, &base);
            let digest = key_hash_digest(&vm.heap, &base);
            let time_scan = |heap: &Heap, collection: &PersistentKeyedObject| {
                let start = Instant::now();
                for _ in 0..REPEATS {
                    black_box(key_hash_digest(heap, black_box(collection)));
                }
                start.elapsed().as_nanos() / (REPEATS * collection.len()) as u128
            };
            let sparse_ns = time_scan(&vm.heap, &base);
            let before = vm.heap.refresh_live_estimated_bytes();
            let start = Instant::now();
            let triples = live_entries(&vm.heap, &base)
                .into_iter()
                .map(|entry| (entry_key(&vm.heap, entry), entry_hash(&vm.heap, entry), entry_value(&vm.heap, entry)))
                .collect();
            let dense = from_hashed_entries(&mut vm.heap, triples);
            let rebuild_ns = start.elapsed().as_nanos();
            let allocated_bytes = vm.heap.refresh_live_estimated_bytes().saturating_sub(before);
            assert_eq!(dense.order_len(), N as usize);
            assert_eq!(entry_pairs(&vm.heap, &dense), expected);
            assert_eq!(key_hash_digest(&vm.heap, &dense), digest);
            assert_eq!(entry_pairs(&vm.heap, &base), expected);
            let dense_ns = time_scan(&vm.heap, &dense);
            let sparse_owner = vm.heap.alloc_map_with(base.clone());
            let dense_owner = vm.heap.alloc_map_with(dense.clone());
            let mut roots: Vec<_> = history.iter().map(|&(version, _)| version).collect();
            roots.extend([sparse_owner, dense_owner]);
            vm.heap.collect(&roots);
            for (version, last_key) in history {
                let oldest = (last_key + 1 - N).max(0);
                let historical: Vec<_> = (oldest..=last_key).map(|key| (Value::int(key), Value::int(key * 3))).collect();
                assert_eq!(entry_pairs(&vm.heap, vm.heap.map(version)), historical);
            }
            assert_eq!(entry_pairs(&vm.heap, &base), expected);
            assert_eq!(entry_pairs(&vm.heap, &dense), expected);
            println!(
                "ratio={ratio} live={N} historical={} sparse_ns_per_entry={sparse_ns} dense_ns_per_entry={dense_ns} rebuild_ns={rebuild_ns} rebuild_heap_delta_bytes={allocated_bytes}",
                base.order_len()
            );
            vm.truncate_temp_roots(root_depth);
        }
    }

    // Compare post-GC retained memory with the same historical roots in both
    // arms. Baseline VM allocations and historical sharing are counted once.
    #[test]
    #[ignore = "exploratory retained-memory probe; run explicitly"]
    fn p18_retained_memory_probe() {
        const N: i64 = 128;
        for retain_history in [false, true] {
            for ratio in [1, 2, 4, 8, 32] {
                let mut vm = VM::new_native();
                vm.force_gc();
                let baseline = vm.heap.refresh_live_estimated_bytes();
                let mut base = PersistentKeyedObject::new();
                let root_depth = vm.temp_root_depth();
                let mut history = Vec::new();
                for i in 0..N * ratio {
                    // Root the previous immutable collection across user hash
                    // and equality dispatch, even if this probe uses Int keys.
                    let depth = vm.temp_root_depth();
                    let owner = vm.heap.alloc_map_with(base.clone());
                    vm.push_temp_root(Value::obj(owner));
                    if i >= N {
                        base = remove(&mut vm, &base, Value::int(i - N)).unwrap().unwrap().0;
                    }
                    let intermediate = vm.heap.alloc_map_with(base.clone());
                    vm.push_temp_root(Value::obj(intermediate));
                    let Upsert::Updated(updated) = upsert(&mut vm, &base, Value::int(i), Value::int(i * 3), false).unwrap() else {
                        panic!("distinct key must update");
                    };
                    base = updated;
                    vm.truncate_temp_roots(depth);
                    if retain_history && i % 100 == 99 {
                        let version = vm.heap.alloc_map_with(base.clone());
                        vm.push_temp_root(Value::obj(version));
                        history.push((version, i));
                    }
                }
                let history_depth = vm.temp_root_depth();
                let sparse_owner = vm.heap.alloc_map_with(base.clone());
                vm.push_temp_root(Value::obj(sparse_owner));
                vm.force_gc();
                let sparse_bytes = vm.heap.refresh_live_estimated_bytes().saturating_sub(baseline);
                let expected = entry_pairs(&vm.heap, &base);
                let triples = live_entries(&vm.heap, &base)
                    .into_iter()
                    .map(|entry| (entry_key(&vm.heap, entry), entry_hash(&vm.heap, entry), entry_value(&vm.heap, entry)))
                    .collect();
                let dense = from_hashed_entries(&mut vm.heap, triples);
                let dense_owner = vm.heap.alloc_map_with(dense.clone());
                // Drop the sparse newest version only; retain the same history.
                vm.truncate_temp_roots(history_depth);
                vm.push_temp_root(Value::obj(dense_owner));
                vm.force_gc();
                let dense_bytes = vm.heap.refresh_live_estimated_bytes().saturating_sub(baseline);
                assert_eq!(entry_pairs(&vm.heap, &dense), expected);
                for &(version, last_key) in &history {
                    let oldest = (last_key + 1 - N).max(0);
                    let historical: Vec<_> = (oldest..=last_key).map(|key| (Value::int(key), Value::int(key * 3))).collect();
                    assert_eq!(entry_pairs(&vm.heap, vm.heap.map(version)), historical);
                }
                vm.truncate_temp_roots(history_depth);
                vm.force_gc();
                let history_bytes = vm.heap.refresh_live_estimated_bytes().saturating_sub(baseline);
                println!(
                    "ratio={ratio} retained_versions={} sparse_bytes={sparse_bytes} dense_bytes={dense_bytes} history_only_bytes={history_bytes}",
                    history.len()
                );
                vm.truncate_temp_roots(root_depth);
            }
        }
    }

    #[test]
    fn pruned_order_subtrees_preserve_ordinals_and_historical_roots() {
        let mut heap = Heap::new();
        let entries: Vec<_> = (0..1025).map(|i| heap.alloc_frozen_array(vec![Value::int(i)])).collect();
        let (old_root, depth) = persistent_order::from_dense_entries(&mut heap, entries.iter().copied().map(Value::obj).collect());
        assert_eq!(depth, 2);
        let historical = PersistentKeyedObject::with_parts(None, old_root, depth, entries.len(), entries.len());
        let mut root = old_root;
        for i in 0..1024 {
            root = persistent_order::remove(&mut heap, root, depth, i);
        }
        assert_eq!(persistent_order::leaf_or_next(&heap, root, depth, 0), Err(1024));
        assert_eq!(persistent_order::leaf_or_next(&heap, root, depth, 1000), Err(1024));
        let sparse = PersistentKeyedObject::with_parts(None, root, depth, 1025, 1);
        assert_eq!(live_entries(&heap, &sparse), vec![entries[1024]]);
        let (grown, grown_depth) = persistent_order::push(&mut heap, root, depth, 1025, Value::obj(entries[0]));
        let latest = PersistentKeyedObject::with_parts(None, Some(grown), grown_depth, 1026, 2);
        let old_owner = heap.alloc_map_with(historical.clone());
        let new_owner = heap.alloc_map_with(latest.clone());
        heap.collect(&[old_owner, new_owner]);
        assert_eq!(live_entries(&heap, &historical), entries);
        assert_eq!(live_entries(&heap, &latest), vec![entries[1024], entries[0]]);
    }

    #[test]
    fn bulk_order_construction_matches_incremental_at_radix_boundaries() {
        for n in [0, 1, 31, 32, 33, 1023, 1024, 1025] {
            let mut heap = Heap::new();
            let entries: Vec<_> = (0..n).map(|i| Value::obj(heap.alloc_frozen_array(vec![Value::int(i)]))).collect();
            let (bulk, bulk_depth) = persistent_order::from_dense_entries(&mut heap, entries.clone());
            let mut incremental = None;
            let mut depth = 0;
            for (i, value) in entries.iter().copied().enumerate() {
                let (root, next_depth) = persistent_order::push(&mut heap, incremental, depth, i, value);
                incremental = Some(root);
                depth = next_depth;
            }
            assert_eq!(bulk_depth, depth);
            for (i, value) in entries.into_iter().enumerate() {
                assert_eq!(persistent_order::get(&heap, bulk, depth, i), Some(value));
                assert_eq!(persistent_order::get(&heap, incremental, depth, i), Some(value));
            }
        }
    }

    #[test]
    fn cached_order_scan_matches_uncached_across_sparse_blocks_and_gc() {
        let mut heap = Heap::new();
        let mut root = None;
        let depth = 1;
        let ordinals = [0usize, 1, 31, 32, 95, 96, 127];
        let mut entries = Vec::new();
        for ordinal in ordinals {
            let entry = heap.alloc_frozen_array(vec![Value::int(ordinal as i64)]);
            root = Some(persistent_order::set(&mut heap, root, depth, ordinal, Value::obj(entry)));
            entries.push(entry);
        }
        let base = PersistentKeyedObject::with_parts(None, root, depth, 130, entries.len());
        let owner = heap.alloc_map_with(base.clone());
        let iter = heap.alloc_map_iter(owner);
        let mut expected_cursor = 0;
        let mut state = KeyedIterObject::new(owner);
        for entry in entries {
            let (start, leaf) = state.cached_leaf();
            let (found, next, block, cached) = next_live_cached(&heap, &base, state.cursor(), start, leaf).unwrap();
            assert_eq!((found, next), next_live(&heap, &base, expected_cursor).unwrap());
            assert_eq!(found, entry);
            assert!(heap.array(cached.unwrap()).is_frozen());
            state.cache_leaf(block, cached);
            state.advance_to(next);
            expected_cursor = next;
            *heap.map_iter_mut(iter) = state.clone();
            heap.collect(&[iter]);
            assert!(heap.try_get(found).is_some());
        }
        let (start, leaf) = state.cached_leaf();
        assert!(next_live_cached(&heap, &base, state.cursor(), start, leaf).is_none());
        state.finish();
        assert!(state.is_done());
        assert_eq!(state.cached_leaf().1, None);
    }
}
