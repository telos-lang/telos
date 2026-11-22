//! Native primitives backing the M-ATTR-ROOT attribute-retention mechanism
//! (`attribute-classes.md`): `Object#__attach`/`__attributes`/
//! `__freezeAttributes`. Registered once on `object_class` instance-side
//! (`universe/primitives.rs`) — covering class and method receiver kinds.

use crate::error::{PhResult, RuntimeError};
use crate::heap::Object;
use crate::value::Value;
use crate::vm::VM;

// TODO: Can these methods be inlined wherever possible? Why call them and load frames?
// TODO: Change mentions non-heap value, a different heap object to the specific type name of the found value

/// Signature: `Object#__attach(_)` — appends `args[0]` (an `Attribute`
#[telos_native_macros::primitive(
    Object,
    "attachAttribute(_)",
    params = [Object],
    returns = "()",
    types = "(Object) -> ()",
    visibility = internal
)]
pub fn attribute_attach(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let attr = args[0];
    let Some(id) = receiver.as_obj() else {
        return Err(RuntimeError::Type {
            expected: "Class or Method",
            found: "a non-heap value",
        }
        .into());
    };
    let attached = match vm.heap.get_mut(id) {
        Object::Class(c) => c.attach_attribute(attr),
        Object::Method(m) => m.attach_attribute(attr),
        _ => {
            return Err(RuntimeError::Type {
                expected: "Class or Method",
                found: "a different heap object",
            }
            .into());
        }
    };
    if !attached {
        return Err(RuntimeError::NotAllowed("attr.frozen: attribute store is frozen".to_string()).into());
    }
    Ok(vm.unit_value())
}

#[telos_native_macros::primitive(
    Object,
    "attachStorageMemberAttribute(_,_)",
    params = [Symbol, Object],
    returns = "()",
    types = "(Symbol, Object) -> ()",
    visibility = internal
)]
pub fn attribute_attach_storage_member(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if args.len() != 2 {
        return Err(RuntimeError::Arity {
            signature: "attachStorageMemberAttribute(_,_)",
            expected: 2,
            found: args.len(),
        }
        .into());
    }
    let key = args[0].symbol_value().ok_or_else(|| RuntimeError::Type {
        expected: "Symbol",
        found: args[0].type_name(),
    })?;
    let attr = args[1];
    let Some(id) = receiver.as_obj() else {
        return Err(RuntimeError::Type {
            expected: "Class",
            found: receiver.type_name(),
        }
        .into());
    };
    let attached = match vm.heap.get_mut(id) {
        Object::Class(c) => c.attach_storage_member_attribute(key, attr),
        Object::Module(m) => {
            if m.namespace_frozen {
                false
            } else {
                m.declaration_attributes.entry(key).or_default().push(attr);
                true
            }
        }
        _ => {
            return Err(RuntimeError::Type {
                expected: "Class or Module",
                found: receiver.type_name(),
            }
            .into());
        }
    };
    if !attached {
        return Err(RuntimeError::NotAllowed("attr.frozen: attribute store is frozen".to_string()).into());
    }
    Ok(vm.unit_value())
}

#[telos_native_macros::primitive(
    Object,
    "attachDataComponentAttribute(_,_)",
    params = [Symbol, Object],
    returns = "()",
    types = "(Symbol, Object) -> ()",
    visibility = internal
)]
pub fn attribute_attach_data_component(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if args.len() != 2 {
        return Err(RuntimeError::Arity {
            signature: "attachDataComponentAttribute(_,_)",
            expected: 2,
            found: args.len(),
        }
        .into());
    }
    let key = args[0].symbol_value().ok_or_else(|| RuntimeError::Type {
        expected: "Symbol",
        found: args[0].type_name(),
    })?;
    let attr = args[1];
    let Some(id) = receiver.as_obj() else {
        return Err(RuntimeError::Type {
            expected: "Class",
            found: receiver.type_name(),
        }
        .into());
    };
    let attached = match vm.heap.get_mut(id) {
        Object::Class(c) => c.attach_data_component_attribute(key, attr),
        _ => {
            return Err(RuntimeError::Type {
                expected: "Class",
                found: receiver.type_name(),
            }
            .into());
        }
    };
    if !attached {
        return Err(RuntimeError::NotAllowed("attr.frozen: attribute store is frozen".to_string()).into());
    }
    Ok(vm.unit_value())
}

/// Signature: `Object#__attributes` — reads the receiver's attribute-
#[telos_native_macros::primitive(
    Object,
    "rawAttributes",
    params = [],
    returns = "List<Any>",
    types = "() -> List<Any>",
    visibility = internal
)]
pub fn attribute_attributes(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let Some(id) = receiver.as_obj() else {
        return Err(RuntimeError::Type {
            expected: "Class or Method",
            found: "a non-heap value",
        }
        .into());
    };
    // TODO: is cloning here necessary? anything cheaper?
    let attrs: Vec<Value> = match vm.heap.get(id) {
        Object::Class(c) => c.attributes.clone(),
        Object::Method(m) => m.attributes.clone(),
        _ => {
            return Err(RuntimeError::Type {
                expected: "Class or Method",
                found: "a different heap object",
            }
            .into());
        }
    };
    // TODO: Should return an immutable view
    Ok(Value::obj(vm.heap.alloc(Object::List(crate::heap::ListObject::new(attrs)))))
}

#[telos_native_macros::primitive(Method, "rawAttributes", visibility = internal, anchor = hidden)]
pub fn method_attribute_attributes(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    attribute_attributes(vm, receiver, args)
}

/// Signature: `Object#__freezeAttributes` — marks the receiver's attribute
#[telos_native_macros::primitive(
    Object,
    "freezeAttributes()",
    params = [],
    returns = "()",
    types = "() -> ()",
    visibility = internal
)]
pub fn attribute_freeze(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let Some(id) = receiver.as_obj() else {
        return Err(RuntimeError::Type {
            expected: "Class or Method",
            found: "a non-heap value",
        }
        .into());
    };
    match vm.heap.get_mut(id) {
        Object::Class(c) => c.attributes_frozen = true,
        Object::Method(m) => m.attributes_frozen = true,
        _ => {
            return Err(RuntimeError::Type {
                expected: "Class or Method",
                found: "a different heap object",
            }
            .into());
        }
    }
    Ok(vm.unit_value())
}
