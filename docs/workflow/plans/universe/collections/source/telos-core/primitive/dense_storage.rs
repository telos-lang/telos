//! Architectural primitive draft for C02 dense storage.
//!
//! Integration assumes Object::FrozenStorage / Object::BoundedStorage plus
//! matching Heap allocation/accessor methods. Selectors mirror the Telos draft.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{BoundedStorageObject, ObjRef};
use crate::value::Value;
use crate::vm::VM;

fn expect_nonnegative_usize(value: &Value, what: &'static str) -> PhResult<usize> {
    let Some(raw) = value.as_int() else {
        return Err(RuntimeError::Type {
            expected: what,
            found: value.type_name(),
        }
        .into());
    };
    usize::try_from(raw).map_err(|_| RuntimeError::ResourceLimit.into())
}

fn expect_bounded(vm: &VM, value: &Value) -> PhResult<ObjRef> {
    value.as_obj().filter(|id| vm.heap.as_bounded_storage(*id).is_some()).ok_or_else(|| {
        RuntimeError::Type {
            expected: "BoundedStorage",
            found: value.type_name(),
        }
        .into()
    })
}

fn expect_frozen(vm: &VM, value: &Value) -> PhResult<ObjRef> {
    value.as_obj().filter(|id| vm.heap.as_frozen_storage(*id).is_some()).ok_or_else(|| {
        RuntimeError::Type {
            expected: "FrozenStorage",
            found: value.type_name(),
        }
        .into()
    })
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "call(_)",
    side = class,
    types = "(Int) -> Unknown"
)]
pub fn bounded_new(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let capacity = expect_nonnegative_usize(&args[0], "a non-negative Int capacity")?;
    let storage = BoundedStorageObject::try_new(capacity).map_err(|_| RuntimeError::ResourceLimit)?;
    Ok(Value::obj(vm.heap.alloc_bounded_storage(storage)))
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "size",
    visibility = internal,
    types = "() -> Int",
    effects = pure
)]
pub fn bounded_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    Ok(Value::int(vm.heap.bounded_storage(id).len() as i64))
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "capacity",
    visibility = internal,
    types = "() -> Int",
    effects = pure
)]
pub fn bounded_capacity(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    Ok(Value::int(vm.heap.bounded_storage(id).capacity() as i64))
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "rawAt(_)",
    visibility = internal,
    types = "(Int) -> Unknown",
    effects = pure
)]
pub fn bounded_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    let index = expect_nonnegative_usize(&args[0], "an in-range Int index")?;
    vm.heap
        .bounded_storage(id)
        .get(index)
        .ok_or_else(|| RuntimeError::Internal("BoundedStorage index out of range".into()).into())
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "rawSet(_,_)",
    visibility = internal,
    types = "(Int, Unknown) -> ()",
    effects = [mutation]
)]
pub fn bounded_set(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    let index = expect_nonnegative_usize(&args[0], "an in-range Int index")?;
    vm.heap
        .bounded_storage_mut(id)
        .set(index, args[1])
        .map_err(|_| RuntimeError::Internal("BoundedStorage set out of range".into()))?;
    Ok(Value::unit())
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "rawPush(_)",
    visibility = internal,
    types = "(Unknown) -> ()",
    effects = [mutation]
)]
pub fn bounded_push(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    vm.heap.bounded_storage_mut(id).push(args[0]).map_err(|_| RuntimeError::ResourceLimit)?;
    Ok(Value::unit())
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "rawInsert(_,at:_)",
    visibility = internal,
    types = "(Unknown, Int) -> ()",
    effects = [mutation]
)]
pub fn bounded_insert(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    let index = expect_nonnegative_usize(&args[1], "an insertion Int index")?;
    vm.heap
        .bounded_storage_mut(id)
        .insert(index, args[0])
        .map_err(|_| RuntimeError::Internal("BoundedStorage insert rejected".into()))?;
    Ok(Value::unit())
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "rawRemove(at:_)",
    visibility = internal,
    types = "(Int) -> Unknown",
    effects = [mutation]
)]
pub fn bounded_remove(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    let index = expect_nonnegative_usize(&args[0], "a removal Int index")?;
    vm.heap
        .bounded_storage_mut(id)
        .remove(index)
        .map_err(|_| RuntimeError::Internal("BoundedStorage removal rejected".into()).into())
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "freeze",
    visibility = internal,
    types = "() -> Unknown",
    effects = pure
)]
pub fn bounded_freeze(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    let frozen = vm.heap.bounded_storage(id).freeze_copy();
    Ok(Value::obj(vm.heap.alloc_frozen_storage(frozen)))
}

#[telos_native_macros::primitive(
    BoundedStorage,
    "freezeSlice(_,_)",
    visibility = internal,
    types = "(Int, Int) -> Unknown",
    effects = pure
)]
pub fn bounded_freeze_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_bounded(vm, receiver)?;
    let start = expect_nonnegative_usize(&args[0], "a non-negative Int start")?;
    let end = expect_nonnegative_usize(&args[1], "a non-negative Int end")?;
    let frozen = vm
        .heap
        .bounded_storage(id)
        .freeze_slice(start, end)
        .map_err(|_| RuntimeError::Internal("BoundedStorage freezeSlice rejected".into()))?;
    Ok(Value::obj(vm.heap.alloc_frozen_storage(frozen)))
}

#[telos_native_macros::primitive(
    FrozenStorage,
    "empty",
    side = class,
    visibility = internal,
    types = "() -> Unknown",
    effects = pure
)]
pub fn frozen_empty(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(vm.heap.alloc_frozen_storage(crate::heap::FrozenStorageObject::empty())))
}

#[telos_native_macros::primitive(
    FrozenStorage,
    "size",
    visibility = internal,
    types = "() -> Int",
    effects = pure
)]
pub fn frozen_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_frozen(vm, receiver)?;
    Ok(Value::int(vm.heap.frozen_storage(id).len() as i64))
}

#[telos_native_macros::primitive(
    FrozenStorage,
    "rawAt(_)",
    visibility = internal,
    types = "(Int) -> Unknown",
    effects = pure
)]
pub fn frozen_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_frozen(vm, receiver)?;
    let index = expect_nonnegative_usize(&args[0], "an in-range Int index")?;
    vm.heap
        .frozen_storage(id)
        .get(index)
        .ok_or_else(|| RuntimeError::Internal("FrozenStorage index out of range".into()).into())
}
