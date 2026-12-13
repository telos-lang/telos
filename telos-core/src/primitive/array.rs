//! Native primitives on `Array`.
//!
//! Implements the minimal primitive floor for `Array` (rawLength, rawAt, rawSet)
//! under COLL006.C1.P2.

use crate::error::{PhResult, RuntimeError};
use crate::heap::ObjRef;
use crate::primitive::expect_array;
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Array::rawLength` — the array's fixed element count.
#[inline]
pub(crate) fn array_raw_length_kernel(vm: &VM, receiver: Value) -> Option<Value> {
    receiver
        .as_obj()
        .and_then(|id| vm.heap.as_array(id))
        .map(|v| v.len())
        .map(|len| Value::int(len as i64))
}

#[telos_native_macros::primitive(Array, "rawLength", params = [], returns = Int, types = "() -> Int", visibility = internal, effects = pure, runtime_intrinsic = ArrayLength)]
pub fn array_raw_length(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    array_raw_length_kernel(vm, *receiver).ok_or_else(|| {
        RuntimeError::Type {
            expected: "Array",
            found: receiver.type_name(),
        }
        .into()
    })
}

#[inline]
pub(crate) fn array_raw_at_immediate_kernel(vm: &VM, id: ObjRef, index_val: i64) -> Value {
    let len = vm.heap.array(id).len();
    match super::index::normalize_immediate_element_index(index_val, len) {
        super::index::NormalizedIndex::Valid(idx) => match vm.heap.array(id).get(idx) {
            Some(value) => value,
            None => vm.none_value(),
        },
        super::index::NormalizedIndex::OutOfRange => vm.none_value(),
    }
}

/// Signature: `Array::rawAt(_)` — raw indexed read.
/// Returns None on out of range.
#[telos_native_macros::primitive(Array, "rawAt(_)", visibility = internal, effects = pure, runtime_intrinsic = ArrayRawAt)]
pub fn array_raw_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id: ObjRef = expect_array(vm, receiver)?;
    let len = vm.heap.array(id).len();
    match super::index::normalize_element_index(&vm.heap, &args[0], len)? {
        super::index::NormalizedIndex::Valid(idx) => match vm.heap.array(id).get(idx) {
            Some(value) => Ok(value),
            None => Ok(vm.none_value()),
        },
        super::index::NormalizedIndex::OutOfRange => Ok(vm.none_value()),
    }
}

/// Signature: `Array::rawSet(_,_)` — raw indexed write.
#[telos_native_macros::primitive(Array, "rawSet(_,_)", visibility = internal)]
pub fn array_raw_set(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id: ObjRef = expect_array(vm, receiver)?;
    let len = vm.heap.array(id).len();
    let index = match super::index::normalize_element_index(&vm.heap, &args[0], len)? {
        super::index::NormalizedIndex::Valid(idx) => idx,
        super::index::NormalizedIndex::OutOfRange => {
            return Err(RuntimeError::Type {
                expected: "an in-range index",
                found: "an out-of-range Number",
            }
            .into());
        }
    };
    match vm.heap.array_mut(id).set(index, args[1]) {
        Ok(()) => Ok(Value::unit()),
        Err(crate::heap::ArrayMutationError::Frozen) => Err(RuntimeError::FrozenMutation { collection: "Array" }.into()),
        Err(crate::heap::ArrayMutationError::OutOfBounds) => Err(RuntimeError::Type {
            expected: "an in-range index",
            found: "an out-of-range Number",
        }
        .into()),
    }
}

/// Creates a zero-copy Slice from normalized range bounds.
#[telos_native_macros::primitive(Array, "rawSlice(_,_)" , types = "(Int, Int) -> Unknown", visibility = internal)]
pub fn array_raw_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    expect_array(vm, receiver)?;
    super::slice::make_slice(vm, receiver, args)
}

/// Signature: `Array::toString` — renders the array.
#[telos_native_macros::primitive(Array, "toString")]
pub fn array_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let id: ObjRef = expect_array(vm, receiver)?;
    let elements = vm.heap.array(id).elements().to_vec();
    let mut parts: Vec<String> = Vec::with_capacity(elements.len());
    for elem in elements {
        parts.push(elem.to_display_string(vm)?);
    }
    let rendered = format!("Array([{}])", parts.join(", "));
    Ok(vm.alloc_string_value(rendered))
}
