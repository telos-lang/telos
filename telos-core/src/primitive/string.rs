//! Native primitives on `String`.

use crate::error::{PhResult, RuntimeError};
use crate::primitive::int::expect_int_big;
use crate::value::Value;
use crate::vm::VM;
use num_traits::ToPrimitive;

#[inline]
pub(crate) fn string_byte_count_kernel(vm: &VM, receiver: Value) -> Option<Value> {
    receiver
        .as_obj()
        .and_then(|id| vm.heap.as_string(id))
        .map(|s| Value::int(s.as_str().len() as i64))
}

#[inline]
pub(crate) fn string_hash_kernel(vm: &VM, receiver: Value) -> Option<Value> {
    receiver
        .as_obj()
        .and_then(|id| vm.heap.as_string(id))
        .map(|s| crate::primitive::hash_code(u64::from(s.hash())))
}

#[inline]
pub(crate) fn string_byte_at_index(s: &str, index: Option<usize>) -> Value {
    index
        .and_then(|idx| s.as_bytes().get(idx))
        .map_or_else(Value::none, |byte| Value::int(i64::from(*byte)).wrap_some().expect("octet can be wrapped"))
}

#[inline]
pub(crate) fn string_is_char_boundary_index(s: &str, index: Option<usize>) -> Value {
    Value::bool(index.is_some_and(|offset| s.is_char_boundary(offset)))
}

/// Signature: `String::hash` — the cached djb2 content hash.
#[telos_native_macros::primitive(
    String,
    "hash",
    params = [],
    returns = Int,
    types = "() -> Int",
    effects = pure,
    runtime_intrinsic = StringHash
)]
pub fn string_hash(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    string_hash_kernel(vm, *receiver).ok_or_else(|| {
        RuntimeError::Type {
            expected: "String",
            found: receiver.type_name(),
        }
        .into()
    })
}

/// Signature: `String::+(_)` — concatenates two strings.
#[telos_native_macros::primitive(
    String,
    "+(_)",
    params = [String],
    returns = String,
    types = "(String) -> String",
    effects = pure
)]
pub fn string_add(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let out = {
        let first = crate::primitive::expect_str(&vm.heap, receiver)?;
        let second = crate::primitive::expect_str(&vm.heap, &args[0])?;
        crate::vm_counter!(vm, string.borrowed_reads, 2);
        crate::vm_counter!(vm, string.input_bytes_copied, first.len() + second.len());
        let mut out = String::with_capacity(first.len() + second.len());
        out.push_str(first);
        out.push_str(second);
        out
    };
    Ok(vm.alloc_string_value(out))
}

/// Signature: `String.class::call(_)` — builds a string from its argument.
#[telos_native_macros::primitive(
    String,
    "call(_)",
    params = [Any],
    returns = String,
    types = "(Any) -> String",
    side = class
)]
pub fn string_class_new(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    match args.first() {
        Some(arg) => {
            let text = arg.to_string(vm);
            Ok(vm.alloc_string_value(text))
        }
        None => Ok(vm.alloc_string_value(String::new())),
    }
}

#[telos_native_macros::primitive(String, "call()", side = class)]
pub fn string_class_new_default(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    string_class_new(vm, receiver, &[])
}

/// Signature: `String::rawByteCount` — the byte length of the underlying UTF-8 buffer.
#[telos_native_macros::primitive(
    String,
    "rawByteCount",
    params = [],
    returns = Int,
    types = "() -> Int",
    effects = pure,
    visibility = internal,
    runtime_intrinsic = StringByteCount
)]
pub fn string_raw_byte_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    string_byte_count_kernel(vm, *receiver).ok_or_else(|| {
        RuntimeError::Type {
            expected: "String",
            found: receiver.type_name(),
        }
        .into()
    })
}

/// Signature: `String::size` — the byte length of the UTF-8 encoding.
#[telos_native_macros::primitive(String, "size", params = [], returns = Int, types = "() -> Int", effects = pure, runtime_intrinsic = StringByteCount)]
pub fn string_size(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    string_raw_byte_count(vm, receiver, args)
}

/// Signature: `String::byteCount` - the byte length of the UTF-8 encoding.
#[telos_native_macros::primitive(String, "byteCount", params = [], returns = Int, types = "() -> Int", effects = pure, runtime_intrinsic = StringByteCount)]
pub fn string_byte_count(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    string_raw_byte_count(vm, receiver, args)
}

/// Signature: `String::toString` — the string itself.
#[telos_native_macros::primitive(String, "toString", params = [], returns = String, types = "() -> String", effects = pure)]
pub fn string_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    crate::primitive::expect_str(&vm.heap, receiver)?;
    crate::vm_counter!(vm, string.borrowed_reads);
    Ok(*receiver)
}

/// Signature: `String::rawByteAt(_)` — read a single raw byte from the buffer.
#[telos_native_macros::primitive(
    String,
    "rawByteAt(_)",
    params = [Int],
    returns = "Option<Int>",
    types = "(Int) -> Option<Int>",
    effects = pure,
    visibility = internal,
    runtime_intrinsic = StringByteAt
)]
pub fn string_raw_byte_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let _ = crate::primitive::expect_str(&vm.heap, receiver)?;
    let int_val = expect_int_big(&args[0], vm)?;
    let s = crate::primitive::expect_str(&vm.heap, receiver)?;
    crate::vm_counter!(vm, string.borrowed_reads);
    Ok(string_byte_at_index(s, int_val.to_usize()))
}

/// Signature: `String::byte(at:)` - read a single encoded UTF-8 byte.
#[telos_native_macros::primitive(String, "byte(at)", params = [at: Int], returns = "Option<Int>", types = "(at: Int) -> Option<Int>", effects = pure, runtime_intrinsic = StringByteAt)]
pub fn string_byte_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    string_raw_byte_at(vm, receiver, args)
}

/// Signature: `String::rawSlice(_,_)` — extract a substring by byte range `[start, end)`.
#[telos_native_macros::primitive(
    String,
    "rawSlice(_,_)",
    params = [Int, Int],
    returns = String,
    types = "(Int, Int) -> String",
    effects = pure,
    visibility = internal
)]
pub fn string_raw_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let _ = crate::primitive::expect_str(&vm.heap, receiver)?;
    let start_big = expect_int_big(&args[0], vm)?;
    let end_big = expect_int_big(&args[1], vm)?;
    let sliced = {
        let s = crate::primitive::expect_str(&vm.heap, receiver)?;
        crate::vm_counter!(vm, string.borrowed_reads);

        let Some(start) = start_big.to_usize() else {
            return Err(RuntimeError::Type {
                expected: "valid slice range",
                found: "out of bounds",
            }
            .into());
        };

        let Some(end) = end_big.to_usize() else {
            return Err(RuntimeError::Type {
                expected: "valid slice range",
                found: "out of bounds",
            }
            .into());
        };

        // Validate bounds and char boundaries
        if start > s.len() || end > s.len() || start > end {
            return Err(RuntimeError::Type {
                expected: "valid slice range",
                found: "out of bounds",
            }
            .into());
        }

        if !s.is_char_boundary(start) || !s.is_char_boundary(end) {
            return Err(RuntimeError::Type {
                expected: "char boundary",
                found: "mid-sequence offset",
            }
            .into());
        }

        crate::vm_counter!(vm, string.input_bytes_copied, end - start);
        s[start..end].to_owned()
    };
    Ok(vm.alloc_string_value(sliced))
}

/// Signature: `String::byteSlice(_,_)` - extract a scalar-aligned UTF-8 byte range.
#[telos_native_macros::primitive(
    String,
    "byteSlice(_,_)",
    params = [Int, Int],
    returns = String,
    types = "(Int, Int) -> String",
    effects = pure
)]
pub fn string_byte_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    string_raw_slice(vm, receiver, args)
}

/// Signature: `String::isCharBoundary(_)` — returns whether `byteOffset` is a valid UTF-8 boundary.
#[telos_native_macros::primitive(
    String,
    "isCharBoundary(_)",
    params = [Int],
    returns = Bool,
    types = "(Int) -> Bool",
    effects = pure,
    runtime_intrinsic = StringIsCharBoundary
)]
pub fn string_is_char_boundary(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let _ = crate::primitive::expect_str(&vm.heap, receiver)?;
    let int_val = expect_int_big(&args[0], vm)?;
    let s = crate::primitive::expect_str(&vm.heap, receiver)?;
    crate::vm_counter!(vm, string.borrowed_reads);
    Ok(string_is_char_boundary_index(s, int_val.to_usize()))
}

/// Signature: `String::decodeCharAt(_)` — decodes the Unicode scalar at byte offset `byteOffset`.
#[telos_native_macros::primitive(
    String,
    "decodeCharAt(_)",
    params = [Int],
    returns = "Option<Char>",
    types = "(Int) -> Option<Char>",
    effects = pure
)]
pub fn string_decode_char_at(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let _ = crate::primitive::expect_str(&vm.heap, receiver)?;
    let int_val = expect_int_big(&args[0], vm)?;
    let s = crate::primitive::expect_str(&vm.heap, receiver)?;
    crate::vm_counter!(vm, string.borrowed_reads);
    let Some(offset) = int_val.to_usize() else {
        return Ok(Value::none());
    };
    if offset >= s.len() || !s.is_char_boundary(offset) {
        return Ok(Value::none());
    }
    let ch = s[offset..].chars().next().expect("valid non-EOF char boundary");
    Ok(Value::char(ch).wrap_some().unwrap())
}

/// Signature: `String::lowercase()` — converts the string to lowercase using default Unicode case mapping.
#[telos_native_macros::primitive(
    String,
    "lowercase()",
    params = [],
    returns = String,
    types = "() -> String",
    effects = pure
)]
pub fn string_lowercase(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let lowered = {
        let s = crate::primitive::expect_str(&vm.heap, receiver)?;
        crate::vm_counter!(vm, string.borrowed_reads);
        s.to_lowercase()
    };
    Ok(vm.alloc_string_value(lowered))
}

/// Signature: `String::uppercase()` — converts the string to uppercase using default Unicode case mapping.
#[telos_native_macros::primitive(
    String,
    "uppercase()",
    params = [],
    returns = String,
    types = "() -> String",
    effects = pure
)]
pub fn string_uppercase(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let uppered = {
        let s = crate::primitive::expect_str(&vm.heap, receiver)?;
        crate::vm_counter!(vm, string.borrowed_reads);
        s.to_uppercase()
    };
    Ok(vm.alloc_string_value(uppered))
}

/// Signature: `String::==(_)` — content equality; a `Substring` operand
/// delegates to `other == self`.
///
/// The static evaluator implements the `String` operand case through the
/// shared `const native` registry; no static value is ever a `Substring`.
#[telos_native_macros::primitive(
    String,
    "==(_)",
    params = [Any],
    returns = Bool,
    types = "(Any) -> Bool",
    effects = pure
)]
pub fn string_eq(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let other = args[0];
    let is_string = other.as_obj().is_some_and(|id| vm.heap.as_string(id).is_some());
    if !is_string && is_substring_instance(vm, other) {
        return Ok(Value::bool(crate::primitive::send_eq(vm, other, *receiver)?));
    }
    Ok(Value::bool(receiver.value_eq(&other, &vm.heap)))
}

/// `Substring.hasInstance(value)`: walks the class chain of `value` against the
/// canonical Universe `Substring` class, when that module has been loaded.
fn is_substring_instance(vm: &VM, value: Value) -> bool {
    let Some(substring) = vm.universe_global(&["text", "substring"], "Substring").and_then(|class| class.as_obj()) else {
        return false;
    };
    let mut class = Some(value.class(vm));
    while let Some(current) = class {
        if current == substring {
            return true;
        }
        class = vm.heap.class(current).superclass;
    }
    false
}

/// Signature: `String::rawEquals(_)` — tests string content equality.
#[telos_native_macros::primitive(
    String,
    "rawEquals(_)",
    params = [Any],
    returns = Bool,
    types = "(Any) -> Bool",
    effects = pure,
    visibility = internal,
    runtime_intrinsic = StringRawEquals
)]
pub fn string_raw_equals(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(Value::bool(receiver.value_eq(&args[0], &vm.heap)))
}

/// Signature: `String::rawFindSlice(_,_,_)` — searches for substring within byte bounds.
#[telos_native_macros::primitive(
    String,
    "rawFindSlice(_,_,_)",
    params = [String, Int, Int],
    returns = "Option<Int>",
    types = "(String, Int, Int) -> Option<Int>",
    effects = pure,
    visibility = internal
)]
pub fn string_raw_find_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let _ = crate::primitive::expect_str(&vm.heap, receiver)?;
    let _ = crate::primitive::expect_str(&vm.heap, &args[0])?;
    let start_big = expect_int_big(&args[1], vm)?;
    let end_big = expect_int_big(&args[2], vm)?;
    let s = crate::primitive::expect_str(&vm.heap, receiver)?;
    let needle = crate::primitive::expect_str(&vm.heap, &args[0])?;
    crate::vm_counter!(vm, string.borrowed_reads, 2);
    let Some(start) = start_big.to_usize() else {
        return Ok(Value::none());
    };
    let Some(end) = end_big.to_usize() else {
        return Ok(Value::none());
    };
    if start > end || end > s.len() {
        return Ok(Value::none());
    }
    if !s.is_char_boundary(start) || !s.is_char_boundary(end) {
        return Ok(Value::none());
    }
    let slice = &s[start..end];
    match slice.find(needle) {
        Some(offset) => Ok(Value::int(offset as i64).wrap_some().unwrap()),
        None => Ok(Value::none()),
    }
}

/// Signature: `String.class::rawJoin(_)` — joins a list of strings into one without intermediate allocations.
#[telos_native_macros::primitive(String, "rawJoin(_)", side = class, visibility = internal)]
pub fn string_class_raw_join(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let res = {
        let list = args[0].as_obj().and_then(|r| vm.heap.as_list(r)).ok_or_else(|| RuntimeError::Type {
            expected: "List",
            found: args[0].type_name(),
        })?;
        let elements = list.elements();
        let mut total_len = 0usize;
        for elem in elements {
            let s = crate::primitive::expect_str(&vm.heap, elem)?;
            total_len = total_len.saturating_add(s.len());
        }
        crate::vm_counter!(vm, string.borrowed_reads, elements.len() as u64);
        crate::vm_counter!(vm, string.join_list_borrows);
        crate::vm_counter!(vm, string.input_bytes_copied, total_len);
        let mut res = String::with_capacity(total_len);
        for elem in elements {
            let s = crate::primitive::expect_str(&vm.heap, elem)?;
            res.push_str(s);
        }
        res
    };
    Ok(vm.alloc_string_value(res))
}

/// Signature: `String::rawRFindSlice(_,_,_)` — searches backwards for substring within byte bounds.
#[telos_native_macros::primitive(
    String,
    "rawRFindSlice(_,_,_)",
    params = [String, Int, Int],
    returns = "Option<Int>",
    types = "(String, Int, Int) -> Option<Int>",
    effects = pure,
    visibility = internal
)]
pub fn string_raw_rfind_slice(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let _ = crate::primitive::expect_str(&vm.heap, receiver)?;
    let _ = crate::primitive::expect_str(&vm.heap, &args[0])?;
    let start_big = expect_int_big(&args[1], vm)?;
    let end_big = expect_int_big(&args[2], vm)?;
    let s = crate::primitive::expect_str(&vm.heap, receiver)?;
    let needle = crate::primitive::expect_str(&vm.heap, &args[0])?;
    crate::vm_counter!(vm, string.borrowed_reads, 2);
    let Some(start) = start_big.to_usize() else {
        return Ok(Value::none());
    };
    let Some(end) = end_big.to_usize() else {
        return Ok(Value::none());
    };
    if start > end || end > s.len() {
        return Ok(Value::none());
    }
    if !s.is_char_boundary(start) || !s.is_char_boundary(end) {
        return Ok(Value::none());
    }
    let slice = &s[start..end];
    match slice.rfind(needle) {
        Some(offset) => Ok(Value::int(offset as i64).wrap_some().unwrap()),
        None => Ok(Value::none()),
    }
}
