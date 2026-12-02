//! Mechanical operations on private nominal bounded and frozen storage.
//!
//! BoundedStorage reuses BufferObject's initialized prefix; FrozenStorage
//! reuses VectorObject's immutable payload, not either public class identity.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{BufferCopyError, BufferMutationError, BufferObject, BufferThawError, ObjRef, Object, VectorObject};
use crate::value::Value;
use crate::vm::VM;

fn invalid_index() -> RuntimeError {
    RuntimeError::Type {
        expected: "an in-range nonnegative Int index",
        found: "an invalid storage index",
    }
}

fn index(value: Value) -> PhResult<usize> {
    value.as_int().and_then(|n| usize::try_from(n).ok()).ok_or_else(|| invalid_index().into())
}

fn capacity(value: Value) -> PhResult<usize> {
    value
        .as_int()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| RuntimeError::ResourceLimit.into())
}

fn bounded_id(vm: &VM, value: Value) -> PhResult<ObjRef> {
    value.as_obj().filter(|id| vm.heap.as_bounded_storage(*id).is_some()).ok_or_else(|| {
        RuntimeError::Type {
            expected: "BoundedStorage",
            found: value.type_name(),
        }
        .into()
    })
}

fn frozen_id(vm: &VM, value: Value) -> PhResult<ObjRef> {
    value.as_obj().filter(|id| vm.heap.as_frozen_storage(*id).is_some()).ok_or_else(|| {
        RuntimeError::Type {
            expected: "FrozenStorage",
            found: value.type_name(),
        }
        .into()
    })
}

fn mutation_error(error: BufferMutationError) -> RuntimeError {
    match error {
        BufferMutationError::OutOfBounds => invalid_index(),
        BufferMutationError::CapacityExceeded => RuntimeError::ResourceLimit,
    }
}

fn copy_error(error: BufferCopyError) -> RuntimeError {
    match error {
        BufferCopyError::OutOfBounds => invalid_index(),
        BufferCopyError::Reserve(_) => RuntimeError::ResourceLimit,
    }
}

fn thaw_error(error: BufferThawError) -> RuntimeError {
    match error {
        BufferThawError::CapacityTooSmall | BufferThawError::Reserve(_) => RuntimeError::ResourceLimit,
        BufferThawError::NotFrozen => RuntimeError::Internal("FrozenStorage payload is not immutable".into()),
    }
}

fn freeze_range(vm: &mut VM, id: ObjRef, start: usize, end: usize) -> PhResult<Value> {
    let elements = vm
        .heap
        .as_bounded_storage(id)
        .expect("validated builder")
        .try_copy_range(start, end)
        .map_err(copy_error)?;
    Ok(Value::obj(vm.heap.alloc(Object::FrozenStorage(VectorObject::new(elements.into_boxed_slice())))))
}

fn thaw(vm: &mut VM, id: ObjRef, capacity: usize) -> PhResult<Value> {
    let storage = BufferObject::try_from_slice(vm.heap.as_frozen_storage(id).expect("validated frozen storage").elements(), capacity).map_err(thaw_error)?;
    Ok(Value::obj(vm.heap.alloc(Object::BoundedStorage(storage))))
}

/// Allocates a fixed-capacity builder without exposing uninitialized slots.
#[telos_native_macros::primitive(BoundedStorage, "call(_)", side = class, visibility = internal, types = "(Int) -> Unknown")]
pub fn bounded_new(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let storage = BufferObject::try_new(capacity(args[0])?).map_err(|_| RuntimeError::ResourceLimit)?;
    Ok(Value::obj(vm.heap.alloc(Object::BoundedStorage(storage))))
}

/// Constructs an independent builder from an immutable source.
#[telos_native_macros::primitive(BoundedStorage, "copying(_,capacity)", side = class, visibility = internal, types = "(Unknown, capacity: Int) -> Unknown")]
pub fn bounded_copying(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    thaw(vm, frozen_id(vm, args[0])?, capacity(args[1])?)
}

/// Number of initialized values.
#[telos_native_macros::primitive(BoundedStorage, "size", visibility = internal, types = "() -> Int")]
pub fn bounded_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    Ok(Value::int(vm.heap.as_bounded_storage(id).expect("validated builder").len() as i64))
}

/// Fixed logical capacity.
#[telos_native_macros::primitive(BoundedStorage, "capacity", visibility = internal, types = "() -> Int")]
pub fn bounded_capacity(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    Ok(Value::int(vm.heap.as_bounded_storage(id).expect("validated builder").capacity() as i64))
}

/// Reads an initialized slot; negative indices are never normalized.
#[telos_native_macros::primitive(BoundedStorage, "rawAt(_)", visibility = internal, types = "(Int) -> Unknown")]
pub fn bounded_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    vm.heap
        .as_bounded_storage(id)
        .expect("validated builder")
        .get(index(args[0])?)
        .ok_or_else(|| invalid_index().into())
}

/// Replaces an initialized slot.
#[telos_native_macros::primitive(BoundedStorage, "rawSet(_,_)", visibility = internal, types = "(Int, Unknown) -> ()", effects = [mutation])]
pub fn bounded_set(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    vm.heap.bounded_storage_mut(id).set(index(args[0])?, args[1]).map_err(mutation_error)?;
    Ok(Value::unit())
}

/// Appends an element without exceeding logical capacity.
#[telos_native_macros::primitive(BoundedStorage, "rawPush(_)", visibility = internal, types = "(Unknown) -> ()", effects = [mutation])]
pub fn bounded_push(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    vm.heap.bounded_storage_mut(id).push(args[0]).map_err(mutation_error)?;
    Ok(Value::unit())
}

/// Inserts at a validated position; rejected edits leave the prefix intact.
#[telos_native_macros::primitive(BoundedStorage, "rawInsert(_,at)", visibility = internal, types = "(Unknown, at: Int) -> ()", effects = [mutation])]
pub fn bounded_insert(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    vm.heap.bounded_storage_mut(id).insert(index(args[1])?, args[0]).map_err(mutation_error)?;
    Ok(Value::unit())
}

/// Removes an initialized slot and releases its reference.
#[telos_native_macros::primitive(BoundedStorage, "rawRemove(at)", visibility = internal, types = "(at: Int) -> Unknown", effects = [mutation])]
pub fn bounded_remove(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    Ok(vm.heap.bounded_storage_mut(id).remove(index(args[0])?).map_err(mutation_error)?)
}

/// Publishes an independent immutable copy.
#[telos_native_macros::primitive(BoundedStorage, "freeze", visibility = internal, types = "() -> Unknown")]
pub fn bounded_freeze(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    let end = vm.heap.as_bounded_storage(id).expect("validated builder").len();
    freeze_range(vm, id, 0, end)
}

/// Publishes only the validated half-open initialized range.
#[telos_native_macros::primitive(BoundedStorage, "freezeSlice(_,_)", visibility = internal, types = "(Int, Int) -> Unknown")]
pub fn bounded_freeze_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = bounded_id(vm, *receiver)?;
    freeze_range(vm, id, index(args[0])?, index(args[1])?)
}

/// Constructs an empty immutable storage value; the applied type is retained
/// by the normal native-result specialization path.
#[telos_native_macros::primitive(FrozenStorage, "empty()", side = class, visibility = internal, types = "() -> Unknown")]
pub fn frozen_empty(vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(Value::obj(vm.heap.alloc(Object::FrozenStorage(VectorObject::new(Box::new([]))))))
}

/// Runtime extent of the immutable storage.
#[telos_native_macros::primitive(FrozenStorage, "size", visibility = internal, types = "() -> Int", effects = pure)]
pub fn frozen_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = frozen_id(vm, *receiver)?;
    Ok(Value::int(vm.heap.as_frozen_storage(id).expect("validated frozen storage").len() as i64))
}

/// Strict read of one initialized immutable slot.
#[telos_native_macros::primitive(FrozenStorage, "rawAt(_)", visibility = internal, types = "(Int) -> Unknown", effects = pure)]
pub fn frozen_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = frozen_id(vm, *receiver)?;
    vm.heap
        .as_frozen_storage(id)
        .expect("validated frozen storage")
        .get(index(args[0])?)
        .ok_or_else(|| invalid_index().into())
}

/// Creates an independent mutable builder with the requested capacity.
#[telos_native_macros::primitive(FrozenStorage, "thaw(_)", visibility = internal, types = "(Int) -> Unknown")]
pub fn frozen_thaw(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    thaw(vm, frozen_id(vm, *receiver)?, capacity(args[0])?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_storage_reuses_payloads_without_aliasing_public_collections() {
        let mut vm = VM::new_native();
        let unit = Value::unit();
        let builder = bounded_new(&mut vm, &unit, &[Value::int(3)]).unwrap();
        assert_eq!(builder.class(&vm), vm.universe.classes.bounded_storage_class);
        assert!(vm.heap.as_buffer(builder.as_obj().unwrap()).is_none());
        bounded_push(&mut vm, &builder, &[Value::int(1)]).unwrap();
        bounded_push(&mut vm, &builder, &[Value::int(3)]).unwrap();
        bounded_insert(&mut vm, &builder, &[Value::int(2), Value::int(1)]).unwrap();
        assert!(bounded_push(&mut vm, &builder, &[Value::int(4)]).is_err());
        assert!(bounded_at(&mut vm, &builder, &[Value::int(-1)]).is_err());
        assert!(bounded_freeze_slice(&mut vm, &builder, &[Value::int(2), Value::int(1)]).is_err());
        let frozen = bounded_freeze(&mut vm, &builder, &[]).unwrap();
        assert_eq!(frozen.class(&vm), vm.universe.classes.frozen_storage_class);
        assert!(vm.heap.as_vector(frozen.as_obj().unwrap()).is_none());
        assert!(vm.heap.as_array(frozen.as_obj().unwrap()).is_none());
        assert!(frozen_thaw(&mut vm, &frozen, &[Value::int(2)]).is_err());
        let copy = frozen_thaw(&mut vm, &frozen, &[Value::int(4)]).unwrap();
        bounded_set(&mut vm, &copy, &[Value::int(1), Value::int(9)]).unwrap();
        assert_eq!(bounded_remove(&mut vm, &builder, &[Value::int(1)]).unwrap(), Value::int(2));
        assert_eq!(frozen_at(&mut vm, &frozen, &[Value::int(1)]).unwrap(), Value::int(2));
        assert_eq!(bounded_at(&mut vm, &copy, &[Value::int(1)]).unwrap(), Value::int(9));
        assert_eq!(bounded_size(&mut vm, &builder, &[]).unwrap(), Value::int(2));
        assert_eq!(frozen_size(&mut vm, &frozen, &[]).unwrap(), Value::int(3));
        assert_eq!(bounded_capacity(&mut vm, &copy, &[]).unwrap(), Value::int(4));
        assert!(bounded_at(&mut vm, &frozen, &[Value::int(0)]).is_err());
        assert!(frozen_at(&mut vm, &builder, &[Value::int(0)]).is_err());
    }

    #[test]
    fn frozen_exact_sameness_requires_same_applied_type_and_contents() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument};

        let mut vm = VM::new_native();
        let unit = Value::unit();
        let builder = bounded_new(&mut vm, &unit, &[Value::int(1)]).unwrap();
        bounded_push(&mut vm, &builder, &[Value::int(17)]).unwrap();
        let a = bounded_freeze(&mut vm, &builder, &[]).unwrap();
        let b = bounded_freeze(&mut vm, &builder, &[]).unwrap();
        let c = bounded_freeze(&mut vm, &builder, &[]).unwrap();
        bounded_set(&mut vm, &builder, &[Value::int(0), Value::int(19)]).unwrap();
        let d = bounded_freeze(&mut vm, &builder, &[]).unwrap();
        assert!(!vm.semantic_same(a, b).unwrap(), "untyped native allocations do not prove exact type");
        let origin = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.frozen_storage_class);
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let any = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.any_class);
        let int_storage = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: Box::new([RuntimeStaticArgument::Term(int)]),
        });
        let any_storage = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: Box::new([RuntimeStaticArgument::Term(any)]),
        });
        for value in [a, b, d] {
            vm.retain_value_runtime_type(value, int_storage);
        }
        vm.retain_value_runtime_type(c, any_storage);
        assert!(vm.semantic_same(a, b).unwrap());
        assert!(!vm.semantic_same(a, c).unwrap());
        assert!(!vm.semantic_same(a, d).unwrap());
        assert!(!vm.semantic_same(a, builder).unwrap());
    }

    #[test]
    fn bounded_storage_matches_initialized_prefix_model() {
        let mut vm = VM::new_native();
        let mut state = 0x1234_5678_u64;
        for capacity in [0_i64, 1, 2, 3, 32, 33] {
            let builder = bounded_new(&mut vm, &Value::unit(), &[Value::int(capacity)]).unwrap();
            let mut model = Vec::new();
            for step in 0..512_i64 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let index = (state % (capacity as u64 + 2)) as i64 - 1;
                let at = Value::int(index);
                let value = Value::int(step);
                let valid = index >= 0 && (index as usize) < model.len();
                match (state >> 32) % 6 {
                    0 => {
                        let result = bounded_push(&mut vm, &builder, &[value]);
                        let fits = model.len() < capacity as usize;
                        assert_eq!(result.is_ok(), fits);
                        if fits {
                            model.push(value);
                        }
                    }
                    1 => {
                        let result = bounded_insert(&mut vm, &builder, &[value, at]);
                        let fits = index >= 0 && (index as usize) <= model.len() && model.len() < capacity as usize;
                        assert_eq!(result.is_ok(), fits);
                        if fits {
                            model.insert(index as usize, value);
                        }
                    }
                    2 => {
                        let result = bounded_set(&mut vm, &builder, &[at, value]);
                        assert_eq!(result.is_ok(), valid);
                        if valid {
                            model[index as usize] = value;
                        }
                    }
                    3 => {
                        let result = bounded_remove(&mut vm, &builder, &[at]);
                        assert_eq!(result.ok(), if valid { Some(model.remove(index as usize)) } else { None });
                    }
                    4 => {
                        let result = bounded_at(&mut vm, &builder, &[at]);
                        assert_eq!(result.ok(), if valid { Some(model[index as usize]) } else { None });
                    }
                    _ => {
                        let snapshot = bounded_freeze(&mut vm, &builder, &[]).unwrap();
                        let copied = frozen_thaw(&mut vm, &snapshot, &[Value::int(capacity)]).unwrap();
                        assert_eq!(vm.heap.as_bounded_storage(copied.as_obj().unwrap()).unwrap().elements(), model.as_slice());
                        assert_eq!(vm.heap.as_frozen_storage(snapshot.as_obj().unwrap()).unwrap().elements(), model.as_slice());
                    }
                }
                assert_eq!(vm.heap.as_bounded_storage(builder.as_obj().unwrap()).unwrap().elements(), model.as_slice());
            }
        }
    }

    #[test]
    fn frozen_slice_traces_only_selected_payloads() {
        let mut vm = VM::new_native();
        let builder = bounded_new(&mut vm, &Value::unit(), &[Value::int(2)]).unwrap();
        let keep = vm.heap.alloc_vector(vec![Value::int(1)]);
        let drop = vm.heap.alloc_vector(vec![Value::int(2)]);
        bounded_push(&mut vm, &builder, &[Value::obj(keep)]).unwrap();
        bounded_push(&mut vm, &builder, &[Value::obj(drop)]).unwrap();
        let frozen = bounded_freeze_slice(&mut vm, &builder, &[Value::int(0), Value::int(1)]).unwrap();
        vm.heap.collect(&[frozen.as_obj().unwrap()]);
        assert!(vm.heap.try_get(keep).is_some());
        assert!(vm.heap.try_get(drop).is_none());
        assert_eq!(frozen_at(&mut vm, &frozen, &[Value::int(0)]).unwrap(), Value::obj(keep));
    }
}
