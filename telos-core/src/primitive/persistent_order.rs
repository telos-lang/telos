//! Persistent encounter-order index for keyed collections.
//!
//! The index is a 32-way path-copying trie of heap [`crate::heap::ArrayObject`]
//! nodes addressed by encounter ordinal. Leaf slots hold entry objects; a `nil`
//! slot is either not yet issued or a tombstone left by a removed entry.
//!
//! Nodes are never mutated after allocation. Each update copies only the path
//! from the root to the touched leaf, so older collection roots keep their
//! order intact.

use crate::heap::{Heap, ObjRef};
use crate::value::Value;

/// Bits of ordinal consumed per trie level.
const BITS: u32 = 5;
/// Children per node.
pub(crate) const WIDTH: usize = 1 << BITS;
/// Mask extracting one level's slot index from an ordinal.
const MASK: usize = WIDTH - 1;

/// Returns how many ordinals a trie of `depth` can address.
///
/// Depth `d` addresses `32^(d + 1)` ordinals. Saturates on overflow, which
/// cannot be reached before memory is exhausted.
pub(crate) fn capacity(depth: u32) -> usize {
    WIDTH.checked_pow(depth + 1).unwrap_or(usize::MAX)
}

/// Returns the immutable leaf array containing `index`.
///
/// One leaf covers 32 consecutive ordinals. Callers that traverse several
/// adjacent slots can retain this handle and avoid repeating the root-to-leaf
/// descent for every ordinal.
#[cfg(test)]
pub(crate) fn leaf_for_index(heap: &Heap, root: Option<ObjRef>, depth: u32, index: usize) -> Option<ObjRef> {
    leaf_or_next(heap, root, depth, index).ok()
}

/// Returns the leaf containing index, or the first ordinal beyond an absent
/// subtree. A missing branch can cover far more than one 32-slot leaf.
pub(crate) fn leaf_or_next(heap: &Heap, root: Option<ObjRef>, depth: u32, index: usize) -> Result<ObjRef, usize> {
    let Some(mut node) = root else { return Err(usize::MAX) };
    if index >= capacity(depth) {
        return Err(usize::MAX);
    }
    let mut level = depth;
    while level > 0 {
        let slot = (index >> (BITS * level)) & MASK;
        let Some(child) = heap.array(node).get(slot).and_then(|value| value.as_obj()) else {
            let span = capacity(level - 1);
            return Err((index / span).saturating_add(1).saturating_mul(span));
        };
        node = child;
        level -= 1;
    }
    Ok(node)
}

/// Reads the slot for `index`.
///
/// Returns `None` when `index` is outside the trie's capacity or the path is
/// absent. A present slot may hold `nil`, which marks a tombstone.
#[cfg(test)]
pub(crate) fn get(heap: &Heap, root: Option<ObjRef>, depth: u32, index: usize) -> Option<Value> {
    let leaf = leaf_for_index(heap, root, depth, index)?;
    heap.array(leaf).get(index & MASK)
}

/// Returns a new trie root with the slot for `index` set to `value`.
///
/// The caller guarantees `index < capacity(depth)`. `root` may be `None` for an
/// empty index, in which case the new path is built from nil nodes.
pub(crate) fn set(heap: &mut Heap, root: Option<ObjRef>, depth: u32, index: usize, value: Value) -> ObjRef {
    set_at(heap, root, depth, index, value)
}

/// Removes an issued live slot and prunes newly empty nodes, preserving the
/// original ordinal space and all historical roots.
pub(crate) fn remove(heap: &mut Heap, root: Option<ObjRef>, depth: u32, index: usize) -> Option<ObjRef> {
    let node = root?;
    let mut elements = heap.array(node).elements().to_vec();
    let slot = (index >> (BITS * depth)) & MASK;
    if depth == 0 {
        elements[slot] = Value::nil();
    } else {
        elements[slot] = remove(heap, elements[slot].as_obj(), depth - 1, index)
            .map(Value::obj)
            .unwrap_or_else(Value::nil);
    }
    if elements.iter().all(|value| value.same_bits(Value::nil())) {
        None
    } else {
        Some(heap.alloc_frozen_array(elements))
    }
}

/// Builds a dense order trie bottom-up, allocating each leaf and branch only
/// once. All values are existing live entry handles in encounter order.
pub(crate) fn from_dense_entries(heap: &mut Heap, entries: Vec<Value>) -> (Option<ObjRef>, u32) {
    if entries.is_empty() {
        return (None, 0);
    }
    let mut nodes = entries;
    let mut depth = 0;
    loop {
        let parents: Vec<_> = nodes
            .chunks(WIDTH)
            .map(|chunk| {
                let mut slots = Vec::with_capacity(WIDTH);
                slots.extend_from_slice(chunk);
                slots.resize(WIDTH, Value::nil());
                Value::obj(heap.alloc_frozen_array(slots))
            })
            .collect();
        if parents.len() == 1 {
            return (parents[0].as_obj(), depth);
        }
        nodes = parents;
        depth += 1;
    }
}

/// Appends `value` at ordinal `len`, growing the trie when it is full.
///
/// Returns the new root and its depth. `len` is the number of ordinals already
/// issued, so the new entry takes ordinal `len`.
pub(crate) fn push(heap: &mut Heap, root: Option<ObjRef>, depth: u32, len: usize, value: Value) -> (ObjRef, u32) {
    let (root, depth) = match root {
        Some(old) if len >= capacity(depth) => {
            let mut elements = vec![Value::nil(); WIDTH];
            elements[0] = Value::obj(old);
            (Some(heap.alloc_frozen_array(elements)), depth + 1)
        }
        other => (other, depth),
    };
    (set_at(heap, root, depth, len, value), depth)
}

/// Path-copies `node` at `level`, setting the leaf slot for `index` to `value`.
fn set_at(heap: &mut Heap, node: Option<ObjRef>, level: u32, index: usize, value: Value) -> ObjRef {
    let mut elements: Vec<Value> = match node {
        Some(id) => heap.array(id).elements().to_vec(),
        None => vec![Value::nil(); WIDTH],
    };
    let slot = (index >> (BITS * level)) & MASK;
    if level == 0 {
        elements[slot] = value;
    } else {
        let child = elements[slot].as_obj();
        elements[slot] = Value::obj(set_at(heap, child, level - 1, index, value));
    }
    heap.alloc_frozen_array(elements)
}
