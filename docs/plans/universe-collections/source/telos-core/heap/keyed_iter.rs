//! Heap storage for native traversal cursors over persistent keyed collections.
//!
//! `SetIter` and `MapIter` own only traversal state: a strong reference to the
//! immutable source collection and an encounter-ordinal cursor. They never
//! materialize an array snapshot of the collection.

use crate::heap::ObjRef;

/// Native cursor over a persistent `Set` or `Map` in encounter order.
#[derive(Clone, Debug)]
pub struct KeyedIterObject {
    /// The immutable collection being traversed.
    source: ObjRef,
    /// Next encounter ordinal to examine.
    cursor: usize,
    /// Start ordinal of the cached 32-slot order leaf.
    cached_leaf_start: usize,
    /// Current immutable order-index leaf. It remains reachable through
    /// `source`; tracing it directly is still recommended in production.
    cached_leaf: Option<ObjRef>,
    /// Set once exhaustion has been observed; never cleared.
    done: bool,
}

impl KeyedIterObject {
    /// Builds a fresh cursor positioned before the first encounter ordinal.
    pub fn new(source: ObjRef) -> Self {
        Self {
            source,
            cursor: 0,
            cached_leaf_start: 0,
            cached_leaf: None,
            done: false,
        }
    }

    /// Returns the immutable collection being traversed.
    pub fn source(&self) -> ObjRef {
        self.source
    }

    /// Returns the next encounter ordinal to examine.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Reports whether exhaustion has been observed.
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Returns the cached encounter-order leaf and its block start.
    pub fn cached_leaf(&self) -> (usize, Option<ObjRef>) {
        (self.cached_leaf_start, self.cached_leaf)
    }

    /// Installs the immutable order leaf covering `start..start+32`.
    pub fn cache_leaf(&mut self, start: usize, leaf: Option<ObjRef>) {
        self.cached_leaf_start = start;
        self.cached_leaf = leaf;
    }

    /// Records progress to `cursor`.
    pub fn advance_to(&mut self, cursor: usize) {
        self.cursor = cursor;
    }

    /// Marks the cursor exhausted; later reads return `None` without rescanning.
    pub fn finish(&mut self) {
        self.done = true;
        self.cached_leaf = None;
    }
}
