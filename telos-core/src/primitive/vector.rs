//! Minimal immutable Vector storage primitives.

use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;

/// Returns the immutable Vector payload length.
#[inline]
pub(crate) fn vector_raw_length_kernel(vm: &VM, receiver: Value) -> Option<Value> {
    receiver
        .as_obj()
        .and_then(|id| vm.heap.as_vector(id))
        .map(|v| v.len())
        .map(|len| Value::int(len as i64))
}

#[telos_native_macros::primitive(Vector, "rawLength", params = [], returns = Int, types = "() -> Int", visibility = internal, effects = pure, runtime_intrinsic = VectorLength)]
pub fn vector_raw_length(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vector_raw_length_kernel(vm, *receiver).ok_or_else(|| {
        RuntimeError::Type {
            expected: "Vector",
            found: receiver.type_name(),
        }
        .into()
    })
}

#[inline]
pub(crate) fn vector_raw_at_immediate_kernel(vm: &VM, id: crate::heap::ObjRef, index_val: i64) -> PhResult<Value> {
    match super::index::normalize_immediate_element_index(index_val, vm.heap.vector(id).len()) {
        super::index::NormalizedIndex::Valid(index) => vm
            .heap
            .vector(id)
            .get(index)
            .ok_or_else(|| RuntimeError::Internal("normalized Vector index is outside storage".into()).into()),
        super::index::NormalizedIndex::OutOfRange => Err(RuntimeError::Type {
            expected: "an in-range index",
            found: "an out-of-range Number",
        }
        .into()),
    }
}

/// Reads one existing element. Out-of-range access fails rather than returning
/// an absence sentinel as a value of the generic element type.
#[telos_native_macros::primitive(Vector, "rawAt(_)", params = [Int], types = "(Int) -> Unknown", visibility = internal, effects = pure, runtime_intrinsic = VectorRawAt)]
pub fn vector_raw_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().filter(|id| vm.heap.as_vector(*id).is_some()).ok_or(RuntimeError::Type {
        expected: "Vector",
        found: receiver.type_name(),
    })?;
    match super::index::normalize_element_index(&vm.heap, &args[0], vm.heap.vector(id).len())? {
        super::index::NormalizedIndex::Valid(index) => vm
            .heap
            .vector(id)
            .get(index)
            .ok_or_else(|| RuntimeError::Internal("normalized Vector index is outside storage".into()).into()),
        super::index::NormalizedIndex::OutOfRange => Err(RuntimeError::Type {
            expected: "an in-range index",
            found: "an out-of-range Number",
        }
        .into()),
    }
}

/// Creates a zero-copy Slice from normalized range bounds.
#[telos_native_macros::primitive(Vector, "rawSlice(_,_)" , types = "(Int, Int) -> Unknown", visibility = internal)]
pub fn vector_raw_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if receiver.as_obj().filter(|id| vm.heap.as_vector(*id).is_some()).is_none() {
        return Err(RuntimeError::Type {
            expected: "Vector",
            found: receiver.type_name(),
        }
        .into());
    }
    super::slice::make_slice(vm, receiver, args)
}
