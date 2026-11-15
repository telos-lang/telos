//! Heap storage for the persistent immutable keyed collections `Set<T>` and `Map<K, V>`.
//!
//! Both collections share one representation:
//!
//! - `root` is the root of a persistent hash trie ([`crate::heap::PersistentHashNode`])
//!   keyed by canonical key equivalence. Each leaf payload is the entry object
//!   for its key class (see `primitive::persistent_keyed` for the entry layout).
//! - `order` is a persistent 32-way index trie over encounter ordinals. A slot
//!   holds the live entry object, or `nil` once that entry was removed.
//! - `order_depth` is the index trie height, `order_len` counts the ordinals
//!   ever issued, and `len` counts live entries.
//!
//! The object is immutable: every update allocates a new root set and leaves
//! older roots untouched.

use crate::heap::ObjRef;

/// Persistent keyed-collection representation shared by `Set` and `Map`.
#[derive(Clone, Debug, Default)]
pub struct PersistentKeyedObject {
    /// Root of the persistent hash trie, or `None` when no key was ever stored.
    root: Option<ObjRef>,
    /// Root of the encounter-order index trie, or `None` when no key was ever stored.
    order: Option<ObjRef>,
    /// Height of the order index trie; capacity is `32^(order_depth + 1)`.
    order_depth: u32,
    /// Number of encounter ordinals issued, including removed entries.
    order_len: usize,
    /// Number of live key-equivalence classes.
    len: usize,
}

impl PersistentKeyedObject {
    /// Builds the canonical empty collection.
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds a collection from its component roots and counts.
    pub fn with_parts(root: Option<ObjRef>, order: Option<ObjRef>, order_depth: u32, order_len: usize, len: usize) -> Self {
        Self {
            root,
            order,
            order_depth,
            order_len,
            len,
        }
    }

    /// Returns the persistent hash trie root, if any.
    pub fn root(&self) -> Option<ObjRef> {
        self.root
    }

    /// Returns the encounter-order index trie root, if any.
    pub fn order(&self) -> Option<ObjRef> {
        self.order
    }

    /// Returns the height of the encounter-order index trie.
    pub fn order_depth(&self) -> u32 {
        self.order_depth
    }

    /// Returns the number of encounter ordinals issued so far.
    pub fn order_len(&self) -> usize {
        self.order_len
    }

    /// Returns the number of live key-equivalence classes.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Reports whether no live key is stored.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}
