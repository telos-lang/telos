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
const WIDTH: usize = 1 << BITS;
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
pub(crate) fn leaf_for_index(heap: &Heap, root: Option<ObjRef>, depth: u32, index: usize) -> Option<ObjRef> {
    let mut node = root?;
    if index >= capacity(depth) {
        return None;
    }
    let mut level = depth;
    while level > 0 {
        let slot = (index >> (BITS * level)) & MASK;
        node = heap.array(node).get(slot)?.as_obj()?;
        level -= 1;
    }
    Some(node)
}

/// Reads the slot for `index`.
///
/// Returns `None` when `index` is outside the trie's capacity or the path is
/// absent. A present slot may hold `nil`, which marks a tombstone.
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

/// Appends `value` at ordinal `len`, growing the trie when it is full.
///
/// Returns the new root and its depth. `len` is the number of ordinals already
/// issued, so the new entry takes ordinal `len`.
pub(crate) fn push(heap: &mut Heap, root: Option<ObjRef>, depth: u32, len: usize, value: Value) -> (ObjRef, u32) {
    let (root, depth) = match root {
        Some(old) if len >= capacity(depth) => {
            let mut elements = vec![Value::nil(); WIDTH];
            elements[0] = Value::obj(old);
            (heap.alloc_array(elements), depth + 1)
        }
        other => (other.unwrap_or_else(|| heap.alloc_array(vec![Value::nil(); WIDTH])), depth),
    };
    (set_at(heap, Some(root), depth, len, value), depth)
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
    heap.alloc_array(elements)
}
