//! Architectural draft for C02 reusable dense storage.
//!
//! This file is intentionally outside telos-core/src. It is complete enough to
//! review and rustfmt, but integration requires Object variants, accessors,
//! class bootstrap, tracing, and primitive registration described in the plan.

use crate::value::Value;

/// Mechanical storage failures. No collection policy belongs here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenseStorageError {
    CapacityExceeded,
    OutOfBounds,
    InvalidRange,
}

/// Immutable runtime-sized dense Value storage.
#[derive(Debug, Clone, PartialEq)]
pub struct FrozenStorageObject {
    elements: Box<[Value]>,
}

impl FrozenStorageObject {
    pub fn empty() -> Self {
        Self { elements: Box::new([]) }
    }

    pub fn new(elements: Box<[Value]>) -> Self {
        Self { elements }
    }

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<Value> {
        self.elements.get(index).copied()
    }

    pub fn elements(&self) -> &[Value] {
        &self.elements
    }
}

/// Fixed-capacity mutable storage with one initialized prefix.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedStorageObject {
    logical_capacity: usize,
    elements: Vec<Value>,
}

impl BoundedStorageObject {
    pub fn try_new(logical_capacity: usize) -> Result<Self, std::collections::TryReserveError> {
        let mut elements = Vec::new();
        elements.try_reserve_exact(logical_capacity)?;
        Ok(Self { logical_capacity, elements })
    }

    pub fn from_frozen(source: &FrozenStorageObject, logical_capacity: usize) -> Result<Self, DenseStorageError> {
        if logical_capacity < source.len() {
            return Err(DenseStorageError::CapacityExceeded);
        }

        let mut result = Self::try_new(logical_capacity).map_err(|_| DenseStorageError::CapacityExceeded)?;
        result.elements.extend_from_slice(source.elements());
        Ok(result)
    }

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn capacity(&self) -> usize {
        self.logical_capacity
    }

    pub fn is_full(&self) -> bool {
        self.len() >= self.logical_capacity
    }

    pub fn get(&self, index: usize) -> Option<Value> {
        self.elements.get(index).copied()
    }

    pub fn elements(&self) -> &[Value] {
        &self.elements
    }

    pub fn set(&mut self, index: usize, value: Value) -> Result<(), DenseStorageError> {
        let Some(slot) = self.elements.get_mut(index) else {
            return Err(DenseStorageError::OutOfBounds);
        };
        *slot = value;
        Ok(())
    }

    pub fn push(&mut self, value: Value) -> Result<(), DenseStorageError> {
        if self.is_full() {
            return Err(DenseStorageError::CapacityExceeded);
        }
        self.elements.push(value);
        Ok(())
    }

    /// Inserts one initialized value and shifts the suffix right.
    ///
    /// All validation precedes mutation, so failure is atomic.
    pub fn insert(&mut self, index: usize, value: Value) -> Result<(), DenseStorageError> {
        if index > self.len() {
            return Err(DenseStorageError::OutOfBounds);
        }
        if self.is_full() {
            return Err(DenseStorageError::CapacityExceeded);
        }
        self.elements.insert(index, value);
        Ok(())
    }

    /// Removes one initialized value and shifts the suffix left.
    pub fn remove(&mut self, index: usize) -> Result<Value, DenseStorageError> {
        if index >= self.len() {
            return Err(DenseStorageError::OutOfBounds);
        }
        Ok(self.elements.remove(index))
    }

    /// Copy-freezing is deliberately *not* attempted in the baseline.
    pub fn freeze_copy(&self) -> FrozenStorageObject {
        FrozenStorageObject::new(self.elements.clone().into_boxed_slice())
    }

    pub fn freeze_slice(&self, start: usize, end: usize) -> Result<FrozenStorageObject, DenseStorageError> {
        if start > end || end > self.len() {
            return Err(DenseStorageError::InvalidRange);
        }
        Ok(FrozenStorageObject::new(self.elements[start..end].to_vec().into_boxed_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::{BoundedStorageObject, DenseStorageError};
    use crate::value::Value;

    #[test]
    fn insert_remove_and_freeze_are_independent() {
        let mut storage = BoundedStorageObject::try_new(4).expect("reservation");
        storage.push(Value::int(10)).unwrap();
        storage.push(Value::int(30)).unwrap();
        storage.insert(1, Value::int(20)).unwrap();

        let frozen = storage.freeze_copy();
        assert_eq!(frozen.elements(), &[Value::int(10), Value::int(20), Value::int(30)]);

        assert_eq!(storage.remove(1), Ok(Value::int(20)));
        assert_eq!(storage.elements(), &[Value::int(10), Value::int(30)]);
        assert_eq!(frozen.elements(), &[Value::int(10), Value::int(20), Value::int(30)]);
    }

    #[test]
    fn failure_does_not_mutate() {
        let mut storage = BoundedStorageObject::try_new(1).expect("reservation");
        storage.push(Value::int(1)).unwrap();

        assert_eq!(storage.insert(0, Value::int(2)), Err(DenseStorageError::CapacityExceeded));
        assert_eq!(storage.elements(), &[Value::int(1)]);
    }

    #[test]
    fn slice_freeze_checks_range() {
        let mut storage = BoundedStorageObject::try_new(3).expect("reservation");
        storage.push(Value::int(1)).unwrap();
        storage.push(Value::int(2)).unwrap();
        storage.push(Value::int(3)).unwrap();

        assert_eq!(storage.freeze_slice(2, 1), Err(DenseStorageError::InvalidRange));
        assert_eq!(storage.freeze_slice(0, 4), Err(DenseStorageError::InvalidRange));
        assert_eq!(storage.freeze_slice(1, 3).unwrap().elements(), &[Value::int(2), Value::int(3)]);
    }
}
