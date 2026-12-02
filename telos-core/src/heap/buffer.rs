//! Bounded, owned storage for initialized Telos values.

use crate::value::Value;

/// Failure from copying an initialized range into independent storage.
#[derive(Debug)]
pub enum BufferCopyError {
    /// The requested half-open range is not within the initialized prefix.
    OutOfBounds,
    /// The destination allocation could not be reserved.
    Reserve(std::collections::TryReserveError),
}

/// Failure from thawing immutable initialized storage into a bounded builder.
#[derive(Debug)]
pub enum BufferThawError {
    /// The requested capacity cannot hold the initialized prefix.
    CapacityTooSmall,
    /// The source Array was not frozen.
    NotFrozen,
    /// The destination allocation could not be reserved.
    Reserve(std::collections::TryReserveError),
}

/// Failure from mutating a bounded [`BufferObject`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferMutationError {
    /// The logical capacity has already been reached.
    CapacityExceeded,
    /// The requested index is outside the initialized prefix.
    OutOfBounds,
}

/// Owned mutable storage whose logical capacity never changes.
///
/// `elements` contains exactly the initialized prefix. Its allocator capacity
/// is an implementation detail and is never used as the Telos capacity.
#[derive(Debug, PartialEq)]
pub struct BufferObject {
    logical_capacity: usize,
    elements: Vec<Value>,
}

// Vec::clone reserves only the current length. Preserve the fixed-capacity
// reservation when cloning this host representation.
impl Clone for BufferObject {
    fn clone(&self) -> Self {
        let mut elements = Vec::with_capacity(self.logical_capacity);
        elements.extend_from_slice(&self.elements);
        Self {
            logical_capacity: self.logical_capacity,
            elements,
        }
    }
}

impl BufferObject {
    /// Creates an empty buffer after reserving storage for its logical capacity.
    ///
    /// # Errors
    ///
    /// Returns the host reservation error without publishing a partial buffer.
    pub fn try_new(logical_capacity: usize) -> Result<Self, std::collections::TryReserveError> {
        let mut elements = Vec::new();
        elements.try_reserve_exact(logical_capacity)?;
        Ok(Self { logical_capacity, elements })
    }

    /// Copies an initialized slice into independently reserved bounded storage.
    pub fn try_from_slice(elements: &[Value], capacity: usize) -> Result<Self, BufferThawError> {
        if elements.len() > capacity {
            return Err(BufferThawError::CapacityTooSmall);
        }
        let mut result = Self::try_new(capacity).map_err(BufferThawError::Reserve)?;
        result.elements.extend_from_slice(elements);
        Ok(result)
    }

    /// Returns the count of initialized values.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Returns whether no values have been initialized.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Returns the Telos-visible logical capacity.
    pub fn capacity(&self) -> usize {
        self.logical_capacity
    }

    /// Returns whether the initialized prefix has reached logical capacity.
    pub fn is_full(&self) -> bool {
        self.elements.len() >= self.logical_capacity
    }

    /// Reads one initialized value.
    pub fn get(&self, index: usize) -> Option<Value> {
        self.elements.get(index).copied()
    }

    /// Replaces one initialized value without changing size or capacity.
    pub fn set(&mut self, index: usize, value: Value) -> Result<(), BufferMutationError> {
        let slot = self.elements.get_mut(index).ok_or(BufferMutationError::OutOfBounds)?;
        *slot = value;
        Ok(())
    }

    /// Appends a value if logical capacity remains.
    ///
    /// A full buffer is left unchanged. Construction reserves enough backing
    /// storage for every successful append, so this cannot grow beyond the
    /// already reserved allocation.
    pub fn push(&mut self, value: Value) -> Result<(), BufferMutationError> {
        if self.is_full() {
            return Err(BufferMutationError::CapacityExceeded);
        }
        self.elements.push(value);
        Ok(())
    }

    /// Inserts one value into the initialized prefix of private bounded storage.
    ///
    /// Both bounds and capacity are checked before editing. This is a host
    /// storage operation, not a public Buffer selector: shifting a Buffer
    /// with live Slice aliases requires a separate semantic decision.
    pub fn insert(&mut self, index: usize, value: Value) -> Result<(), BufferMutationError> {
        if index > self.len() {
            return Err(BufferMutationError::OutOfBounds);
        }
        if self.is_full() {
            return Err(BufferMutationError::CapacityExceeded);
        }
        self.elements.insert(index, value);
        Ok(())
    }

    /// Removes an initialized value, shifting the suffix and releasing the slot.
    ///
    /// Only private bounded storage without live positional aliases may use
    /// this operation. Invalid indexes leave the prefix unchanged.
    pub fn remove(&mut self, index: usize) -> Result<Value, BufferMutationError> {
        if index >= self.len() {
            return Err(BufferMutationError::OutOfBounds);
        }
        Ok(self.elements.remove(index))
    }

    /// Copies a validated half-open initialized range into independent storage.
    ///
    /// The caller owns publication into a nominal immutable heap object.
    /// No mutation, callbacks, or uninitialized slots are involved.
    pub fn try_copy_range(&self, start: usize, end: usize) -> Result<Vec<Value>, BufferCopyError> {
        let source = self.elements.get(start..end).ok_or(BufferCopyError::OutOfBounds)?;
        let mut copied = Vec::new();
        copied.try_reserve_exact(source.len()).map_err(BufferCopyError::Reserve)?;
        copied.extend_from_slice(source);
        Ok(copied)
    }

    /// Borrows exactly the initialized prefix.
    pub fn elements(&self) -> &[Value] {
        &self.elements
    }
}

#[cfg(test)]
mod tests {
    use super::{BufferCopyError, BufferMutationError, BufferObject, BufferThawError};
    use crate::value::Value;

    #[test]
    fn zero_capacity_buffer_is_empty_and_cannot_grow() {
        let mut buffer = BufferObject::try_new(0).expect("zero-capacity reservation");
        assert_eq!(buffer.len(), 0);
        assert_eq!(buffer.capacity(), 0);
        assert!(buffer.is_empty());
        assert!(buffer.is_full());
        assert_eq!(buffer.push(Value::int(1)), Err(BufferMutationError::CapacityExceeded));
        assert!(buffer.elements().is_empty());
    }

    #[test]
    fn push_stops_at_logical_capacity_and_preserves_the_initialized_prefix() {
        let mut buffer = BufferObject::try_new(2).expect("two-value reservation");
        buffer.push(Value::int(10)).expect("first append");
        buffer.push(Value::int(20)).expect("second append");
        assert!(buffer.is_full());
        assert_eq!(buffer.elements(), &[Value::int(10), Value::int(20)]);

        for _ in 0..2 {
            assert_eq!(buffer.push(Value::int(30)), Err(BufferMutationError::CapacityExceeded));
            assert_eq!(buffer.elements(), &[Value::int(10), Value::int(20)]);
        }
    }

    #[test]
    fn successful_pushes_reuse_the_initial_reservation() {
        let mut buffer = BufferObject::try_new(64).expect("bounded reservation");
        let allocation = buffer.elements.as_ptr();
        let reserved = buffer.elements.capacity();
        assert!(reserved >= buffer.capacity());
        for index in 0..64 {
            buffer.push(Value::int(index)).expect("in-capacity append");
            assert_eq!(buffer.elements.as_ptr(), allocation, "push retains backing allocation");
            assert_eq!(buffer.elements.capacity(), reserved, "push does not reserve again");
        }
    }

    #[test]
    fn set_replaces_only_initialized_values() {
        let mut buffer = BufferObject::try_new(3).expect("three-value reservation");
        buffer.push(Value::int(1)).expect("first append");
        buffer.push(Value::int(2)).expect("second append");

        buffer.set(1, Value::int(8)).expect("replace initialized value");
        assert_eq!(buffer.elements(), &[Value::int(1), Value::int(8)]);
        assert_eq!(buffer.len(), 2);
        assert_eq!(buffer.capacity(), 3);
        assert_eq!(buffer.set(2, Value::int(9)), Err(BufferMutationError::OutOfBounds));
        assert_eq!(buffer.elements(), &[Value::int(1), Value::int(8)]);
    }

    #[test]
    fn bounded_edits_validate_before_shifting_and_reuse_reservation() {
        let mut buffer = BufferObject::try_new(3).unwrap();
        let ptr = buffer.elements.as_ptr();
        assert_eq!(buffer.insert(1, Value::int(9)), Err(BufferMutationError::OutOfBounds));
        buffer.insert(0, Value::int(2)).unwrap();
        buffer.insert(0, Value::int(1)).unwrap();
        buffer.insert(2, Value::int(3)).unwrap();
        let full = [Value::int(1), Value::int(2), Value::int(3)];
        assert_eq!(buffer.elements(), &full);
        assert_eq!(buffer.insert(1, Value::int(4)), Err(BufferMutationError::CapacityExceeded));
        assert_eq!(buffer.remove(3), Err(BufferMutationError::OutOfBounds));
        assert_eq!(buffer.elements(), &full);
        assert_eq!(buffer.remove(1), Ok(Value::int(2)));
        assert_eq!(buffer.remove(1), Ok(Value::int(3)));
        assert_eq!(buffer.remove(0), Ok(Value::int(1)));
        assert_eq!(buffer.remove(0), Err(BufferMutationError::OutOfBounds));
        assert_eq!(buffer.elements.as_ptr(), ptr);
        assert_eq!(buffer.capacity(), 3);
    }

    #[test]
    fn initialized_range_copy_is_independent_and_bounds_checked() {
        let mut buffer = BufferObject::try_new(4).unwrap();
        for n in 1..=3 {
            buffer.push(Value::int(n)).unwrap();
        }
        let copy = buffer.try_copy_range(1, 3).unwrap();
        buffer.set(1, Value::int(99)).unwrap();
        buffer.remove(2).unwrap();
        assert_eq!(copy, vec![Value::int(2), Value::int(3)]);
        assert!(buffer.try_copy_range(2, 2).unwrap().is_empty());
        for (start, end) in [(0, 3), (2, 1), (3, 3), (usize::MAX, usize::MAX)] {
            assert!(matches!(buffer.try_copy_range(start, end), Err(BufferCopyError::OutOfBounds)));
        }
    }

    #[test]
    fn cloned_partial_buffer_retains_capacity_reservation() {
        let mut original = BufferObject::try_new(4).unwrap();
        original.push(Value::int(1)).unwrap();
        let mut cloned = original.clone();
        let ptr = cloned.elements.as_ptr();
        for n in 2..=4 {
            cloned.insert(cloned.len(), Value::int(n)).unwrap();
        }
        assert_eq!(cloned.elements.as_ptr(), ptr);
        assert_eq!(original.elements(), &[Value::int(1)]);
    }

    #[test]
    fn private_copy_freeze_and_thaw_are_independent_and_gc_traced() {
        use crate::heap::{ArrayMutationError, Heap};

        let mut heap = Heap::new();
        let kept = heap.alloc_string("kept".into());
        let excluded = heap.alloc_string("excluded".into());
        let source = heap.alloc_buffer(BufferObject::try_from_slice(&[Value::obj(kept), Value::obj(excluded)], 4).unwrap());
        let frozen = heap.freeze_buffer_range(source, 0, 1).unwrap();
        assert!(heap.array(frozen).is_frozen());
        assert_eq!(heap.array_mut(frozen).set(0, Value::int(0)), Err(ArrayMutationError::Frozen));
        assert!(matches!(heap.freeze_buffer_range(source, 0, 3), Err(BufferCopyError::OutOfBounds)));
        let empty = heap.freeze_buffer_range(source, 2, 2).unwrap();
        assert!(heap.array(empty).is_empty());
        assert!(matches!(heap.thaw_frozen_array(frozen, 0), Err(BufferThawError::CapacityTooSmall)));
        let ordinary = heap.alloc_array(vec![Value::int(1)]);
        assert!(matches!(heap.thaw_frozen_array(ordinary, 1), Err(BufferThawError::NotFrozen)));

        let thawed = heap.thaw_frozen_array(frozen, 3).unwrap();
        heap.buffer_mut(source).set(0, Value::int(1)).unwrap();
        heap.buffer_mut(thawed).set(0, Value::int(2)).unwrap();
        heap.buffer_mut(thawed).push(Value::int(3)).unwrap();
        assert_eq!(heap.array(frozen).elements(), &[Value::obj(kept)]);
        assert_eq!(heap.buffer(thawed).elements(), &[Value::int(2), Value::int(3)]);

        // Only the snapshot remains rooted; its copied initialized values
        // survive while the original Buffer and omitted value are collected.
        heap.collect(&[frozen]);
        assert!(heap.try_get(kept).is_some());
        assert!(heap.try_get(excluded).is_none());
        assert!(heap.try_get(source).is_none());
        assert!(heap.try_get(thawed).is_none());
        heap.collect(&[]);
        assert!(heap.try_get(kept).is_none());
    }

    #[test]
    fn unrepresentable_reservation_fails_without_a_buffer() {
        assert!(BufferObject::try_new(usize::MAX).is_err());
    }
}
