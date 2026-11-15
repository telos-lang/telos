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
    /// Set once exhaustion has been observed; never cleared.
    done: bool,
}

impl KeyedIterObject {
    /// Builds a fresh cursor positioned before the first encounter ordinal.
    pub fn new(source: ObjRef) -> Self {
        Self {
            source,
            cursor: 0,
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

    /// Records progress to `cursor`.
    pub fn advance_to(&mut self, cursor: usize) {
        self.cursor = cursor;
    }

    /// Marks the cursor exhausted; later reads return `None` without rescanning.
    pub fn finish(&mut self) {
        self.done = true;
    }
}
