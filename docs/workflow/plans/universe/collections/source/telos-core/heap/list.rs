//! A native, heap-backed array of Telos [`Value`]s.
//!
//! Realizes [ADR-0020](../../../docs/adr/accepted/0020-kernel-list-native-array-protocol.md):
//! `List` is a dedicated [`crate::heap::Object::List`] heap variant — mirroring
//! [`crate::heap::StringObject`] — **not** an
//! [`crate::heap::InstanceObject`] built on U7's field-slot layout (U-LIST
//! has no technical dependency on U7). There is no `Rc`/`RefCell`: mutation
//! goes through `&mut Heap` like every other heap object
//! ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md)), so there is no
//! borrow-panic surface.

use crate::value::Value;

/// Maximum backing storage reserved by one explicit List capacity request.
///
/// The cap applies to the element buffer, not to the total objects retained by
/// a list. Keeping it in bytes makes the same policy apply on hosts with
/// different `Value` layouts.
pub const MAX_LIST_CAPACITY_BYTES: usize = 64 * 1024 * 1024;

/// Maximum element count that fits the shared explicit-reservation budget.
pub const MAX_LIST_CAPACITY: usize = MAX_LIST_CAPACITY_BYTES / std::mem::size_of::<Value>();

/// Why a requested List capacity could not be reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListCapacityError {
    /// The request exceeds the shared per-list backing-storage budget.
    PolicyLimit,
    /// The allocator or `Vec` capacity checks rejected an in-budget request.
    Allocation,
}

/// A native array-backed list.
///
/// The six VM-blessed floor primitives
/// ([ADR-0019](../../../docs/adr/accepted/0019-freeze-vm-blessed-primitive-floor.md),
/// `telos-core/src/primitive/list.rs`) operate directly on this buffer;
/// the surfaced `at(_:)`/`size`/`add(_:)`/`each(_:)` protocol is defined in
/// `.telos` over those primitives (ADR-0020).
#[derive(Debug, Clone, PartialEq)]
pub struct ListObject {
    /// The list's elements, in order.
    elements: Vec<Value>,
}

impl ListObject {
    /// Builds a list object from an owned element buffer.
    pub fn new(elements: Vec<Value>) -> Self {
        Self { elements }
    }

    /// Creates an empty list after checking and reserving the requested
    /// capacity under the shared List policy.
    pub fn try_with_capacity(capacity: usize) -> Result<Self, ListCapacityError> {
        if capacity > MAX_LIST_CAPACITY {
            return Err(ListCapacityError::PolicyLimit);
        }
        let mut elements = Vec::new();
        elements.try_reserve_exact(capacity).map_err(|_| ListCapacityError::Allocation)?;
        Ok(Self { elements })
    }

    /// Borrows the list's elements.
    pub fn elements(&self) -> &[Value] {
        &self.elements
    }

    /// Returns the element count.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Returns `true` if the list has no elements.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Best-effort, non-observable reservation used only by compiler/VM
    /// optimization paths.
    ///
    /// Unlike the source-visible `List.withCapacity` constructor, refusal is
    /// not an error: policy limits or allocator failure simply return `false`
    /// and leave this List usable with its ordinary incremental-growth
    /// semantics. `total_capacity` is the desired total element capacity, not
    /// an additional count.
    pub fn try_reserve_advisory_total(&mut self, total_capacity: usize) -> bool {
        if total_capacity > MAX_LIST_CAPACITY {
            return false;
        }
        if total_capacity <= self.elements.capacity() {
            return true;
        }

        let additional = total_capacity.saturating_sub(self.elements.len());
        self.elements.try_reserve_exact(additional).is_ok()
    }

    /// Returns the element at `index`, or `None` if `index` is out of range.
    ///
    /// The caller (the `at_` primitive) surfaces an out-of-range read as
    /// immediate `None`, never a panic — this method just reports
    /// range membership.
    pub fn get(&self, index: usize) -> Option<Value> {
        self.elements.get(index).copied()
    }

    /// Overwrites the element at `index`.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of range. Callers (the `set_` primitive)
    /// must bounds-check first and surface a catchable [`crate::error::RuntimeError`]
    /// instead of reaching this panic.
    pub fn set(&mut self, index: usize, value: Value) {
        self.elements[index] = value;
    }

    /// Appends `value` to the end of the list.
    ///
    /// Growth is `Vec`'s ordinary amortized doubling — this is the "grow"
    /// floor primitive from ADR-0020 §3, folded into push rather than
    /// exposed as a separate primitive (see the U-LIST return contract).
    pub fn push(&mut self, value: Value) {
        self.elements.push(value);
    }

    /// Replaces a validated half-open span with no elements.
    ///
    /// This is the optimized representation path for the common source-level
    /// `remove`/`pop`/`clear` shapes. Callers have already established
    /// `start <= end <= len`.
    pub fn replace_slice_empty(&mut self, start: usize, end: usize) {
        match end - start {
            0 => {}
            1 => {
                self.elements.remove(start);
            }
            _ if end == self.elements.len() => {
                self.elements.truncate(start);
            }
            _ => {
                self.elements.drain(start..end);
            }
        }
    }

    /// Replaces a validated half-open span with exactly one element.
    ///
    /// Insert and one-for-one replacement avoid constructing a replacement
    /// Vec. Larger removed spans still use `Vec::splice` but the replacement
    /// iterator itself remains allocation-free.
    pub fn replace_slice_one(&mut self, start: usize, end: usize, value: Value) {
        match end - start {
            0 => self.elements.insert(start, value),
            1 => self.elements[start] = value,
            _ => {
                self.elements.splice(start..end, std::iter::once(value));
            }
        }
    }

    /// Replaces a validated half-open span with owned replacement elements.
    ///
    /// General multi-element replacement stays on the ordinary `Vec::splice`
    /// path. Self-splice callers snapshot before obtaining the mutable List.
    pub fn replace_slice(&mut self, start: usize, end: usize, replacements: Vec<Value>) {
        self.elements.splice(start..end, replacements);
    }
}

#[cfg(test)]
mod tests {
    use super::{ListObject, MAX_LIST_CAPACITY};
    use crate::value::Value;

    #[test]
    fn advisory_reserve_is_best_effort_and_preserves_contents() {
        let mut list = ListObject::new(vec![Value::int(7), Value::int(9)]);
        assert!(list.try_reserve_advisory_total(64));
        assert!(list.elements.capacity() >= 64);
        assert_eq!(list.elements, vec![Value::int(7), Value::int(9)]);
    }

    #[test]
    fn advisory_reserve_refuses_policy_excess_without_mutation() {
        let mut list = ListObject::new(vec![Value::int(1)]);
        let before_capacity = list.elements.capacity();
        assert!(!list.try_reserve_advisory_total(MAX_LIST_CAPACITY + 1));
        assert_eq!(list.elements, vec![Value::int(1)]);
        assert_eq!(list.elements.capacity(), before_capacity);
    }

    #[test]
    fn empty_replacement_specializes_remove_and_truncate() {
        let mut list = ListObject::new(vec![Value::int(1), Value::int(2), Value::int(3), Value::int(4)]);
        list.replace_slice_empty(1, 2);
        assert_eq!(list.elements, vec![Value::int(1), Value::int(3), Value::int(4)]);

        list.replace_slice_empty(1, 3);
        assert_eq!(list.elements, vec![Value::int(1)]);
    }

    #[test]
    fn singleton_replacement_specializes_insert_set_and_splice() {
        let mut list = ListObject::new(vec![Value::int(1), Value::int(3), Value::int(4)]);

        list.replace_slice_one(1, 1, Value::int(2));
        assert_eq!(list.elements, vec![Value::int(1), Value::int(2), Value::int(3), Value::int(4)]);

        list.replace_slice_one(2, 3, Value::int(30));
        assert_eq!(list.elements, vec![Value::int(1), Value::int(2), Value::int(30), Value::int(4)]);

        list.replace_slice_one(1, 3, Value::int(8));
        assert_eq!(list.elements, vec![Value::int(1), Value::int(8), Value::int(4)]);
    }
}
