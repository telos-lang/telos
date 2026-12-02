//! Shared Telos key lookup for mutable ordered hash collections.
//!
//! Map and Set use distinct heap variants and accessors but currently share
//! `MapObject` storage. Keep key hashing, collision equality, numeric
//! SameValueZero handling, and re-entrant callback locking in this one place.
//! No heap borrow may remain live while a key's Telos `hash` or `==` runs.

use crate::heap::ObjRef;
use crate::value::Value;
use crate::vm::VM;

use super::{send_eq, send_hash};

/// The heap arm whose ordered hash backing is being searched.
#[derive(Clone, Copy)]
pub(super) enum KeyedCollectionKind {
    MutMap,
    MutSet,
    MutableBag,
    IndexedDict,
    OrderedSet,
}

impl KeyedCollectionKind {
    fn enter_reentrant_send(self, vm: &mut VM, id: ObjRef) {
        match self {
            Self::MutMap => vm.heap.mut_map_mut(id).enter_reentrant_send(),
            Self::MutSet => vm.heap.mut_set_mut(id).enter_reentrant_send(),
            Self::MutableBag => vm.heap.mutable_bag_mut(id).enter_reentrant_send(),
            Self::IndexedDict => vm.heap.indexed_dict_mut(id).enter_reentrant_send(),
            Self::OrderedSet => vm.heap.ordered_set_mut(id).enter_reentrant_send(),
        }
    }

    fn exit_reentrant_send(self, vm: &mut VM, id: ObjRef) {
        match self {
            Self::MutMap => vm.heap.mut_map_mut(id).exit_reentrant_send(),
            Self::MutSet => vm.heap.mut_set_mut(id).exit_reentrant_send(),
            Self::MutableBag => vm.heap.mutable_bag_mut(id).exit_reentrant_send(),
            Self::IndexedDict => vm.heap.indexed_dict_mut(id).exit_reentrant_send(),
            Self::OrderedSet => vm.heap.ordered_set_mut(id).exit_reentrant_send(),
        }
    }

    fn candidate_key(self, vm: &VM, id: ObjRef, slot: usize) -> Option<Value> {
        match self {
            Self::MutMap => vm.heap.mut_map(id).entry_at(slot).map(|(key, _)| key),
            Self::MutSet => vm.heap.mut_set(id).key_at(slot),
            Self::MutableBag => vm.heap.mutable_bag(id).key_at(slot),
            Self::IndexedDict => vm.heap.indexed_dict(id).key_at(slot),
            Self::OrderedSet => vm.heap.ordered_set(id).value_at(slot),
        }
    }

    fn candidate_count(self, vm: &VM, id: ObjRef, bucket: i64) -> usize {
        match self {
            Self::MutMap => vm.heap.mut_map(id).bucket(bucket).len(),
            Self::MutSet => vm.heap.mut_set(id).bucket(bucket).len(),
            Self::MutableBag => vm.heap.mutable_bag(id).bucket(bucket).len(),
            Self::IndexedDict => vm.heap.indexed_dict(id).bucket(bucket).len(),
            Self::OrderedSet => vm.heap.ordered_set(id).bucket(bucket).len(),
        }
    }

    fn candidate_slot(self, vm: &VM, id: ObjRef, bucket: i64, index: usize) -> Option<usize> {
        match self {
            Self::MutMap => vm.heap.mut_map(id).bucket(bucket).get(index).copied(),
            Self::MutSet => vm.heap.mut_set(id).bucket(bucket).get(index).copied(),
            Self::MutableBag => vm.heap.mutable_bag(id).bucket(bucket).get(index).copied(),
            Self::IndexedDict => vm.heap.indexed_dict(id).bucket(bucket).get(index).copied(),
            Self::OrderedSet => vm.heap.ordered_set(id).bucket(bucket).get(index).copied(),
        }
    }
}

/// Sends a key callback while the target collection rejects re-entrant
/// structural mutation. The collection borrow ends before `send` executes,
/// and the lock is released before propagating either success or failure.
fn with_reentrant_send<T>(
    vm: &mut VM,
    id: ObjRef,
    kind: KeyedCollectionKind,
    send: impl FnOnce(&mut VM) -> crate::error::VmDriveResult<T>,
) -> crate::error::VmDriveResult<T> {
    kind.enter_reentrant_send(vm, id);
    let result = send(vm);
    kind.exit_reentrant_send(vm, id);
    result
}

pub(crate) fn is_numeric_key(vm: &VM, value: Value) -> bool {
    value.is_int() || value.is_float() || value.as_obj().is_some_and(|oid| vm.heap.as_large_int(oid).is_some())
}

/// Computes the canonical Telos hash code for a key.
pub(crate) fn hash_key(vm: &mut VM, value: Value) -> crate::error::VmDriveResult<i64> {
    send_hash(vm, value)
}

/// Compares two keys for equality under the canonical key relation:
/// numeric values compare via SameValueZero, while non-numeric values compare via Telos `==`.
#[allow(dead_code)]
pub(crate) fn keys_equal(vm: &mut VM, candidate: Value, query: Value) -> crate::error::VmDriveResult<bool> {
    if is_numeric_key(vm, candidate) || is_numeric_key(vm, query) {
        Ok(crate::value::same_value_zero(candidate, query, &vm.heap))
    } else {
        send_eq(vm, candidate, query)
    }
}

/// Locates `key`, returning its Telos hash bucket and matching ordered slot.
///
/// Hash and equality are Telos sends. Individual candidate slots and values are
/// copied out before each callback, so no heap borrow crosses a re-entrant VM
/// call. Hash collisions are disambiguated with Telos `==`; numeric values
/// retain the runtime's SameValueZero fast path.
pub(super) fn locate_key(vm: &mut VM, id: ObjRef, key: Value, kind: KeyedCollectionKind) -> crate::error::VmDriveResult<(i64, Option<usize>)> {
    let bucket = with_reentrant_send(vm, id, kind, |vm| hash_key(vm, key))?;
    let candidate_count = kind.candidate_count(vm, id, bucket);
    let numeric_key = is_numeric_key(vm, key);

    // Copy only one numeric slot out of the bucket at a time. Structural
    // mutation is forbidden while hash/== callbacks run, and no user code runs
    // between callbacks, so the bucket's shape is stable for this lookup.
    // This avoids allocating a Vec<usize> snapshot on every lookup.
    let mut candidate_index = 0usize;
    while candidate_index < candidate_count {
        let Some(slot) = kind.candidate_slot(vm, id, bucket, candidate_index) else {
            return Err(crate::error::RuntimeError::Internal("guarded hash bucket changed during lookup".into()).into());
        };
        candidate_index += 1;

        let Some(candidate_key) = kind.candidate_key(vm, id, slot) else {
            continue;
        };

        if numeric_key || is_numeric_key(vm, candidate_key) {
            if crate::value::same_value_zero(candidate_key, key, &vm.heap) {
                return Ok((bucket, Some(slot)));
            }
        } else if with_reentrant_send(vm, id, kind, |vm| send_eq(vm, candidate_key, key))? {
            return Ok((bucket, Some(slot)));
        }
    }

    Ok((bucket, None))
}
