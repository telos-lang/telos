//! Architectural replacement for the `String.class::rawJoin(_)` primitive.
//!
//! The production primitive currently snapshots the List into a temporary
//! `Vec<Value>` and treats non-String elements inconsistently. The planned
//! source contract is `List<String>`, so this implementation performs two
//! callback-free immutable passes, validates every element, and allocates only
//! the final String.

use crate::error::{PhResult, RuntimeError};
use crate::primitive::expect_list;
use crate::value::Value;
use crate::vm::VM;

/// Joins a canonical `List<String>` into one String without an intermediate
/// element snapshot.
///
/// No user callback runs in either pass. The List cannot mutate reentrantly
/// because this primitive performs only heap reads until final String
/// allocation.
#[telos_native_macros::primitive(String, "rawJoin(_)", side = class, visibility = internal)]
pub fn string_class_raw_join(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let list = expect_list(vm, &args[0])?;

    let total_len = {
        let elements = vm.heap.list(list).elements();
        let mut total = 0usize;

        for element in elements {
            let Some(id) = element.as_obj() else {
                return Err(RuntimeError::Type {
                    expected: "String",
                    found: element.type_name(),
                }
                .into());
            };
            let Some(string) = vm.heap.as_string(id) else {
                return Err(RuntimeError::Type {
                    expected: "String",
                    found: element.type_name(),
                }
                .into());
            };
            total = total.checked_add(string.as_str().len()).ok_or(RuntimeError::ResourceLimit)?;
        }

        total
    };

    let mut output = String::with_capacity(total_len);
    {
        let elements = vm.heap.list(list).elements();
        for element in elements {
            // The first pass validated the exact same immutable List. Keep
            // this defensive check rather than relying on unchecked heap casts.
            let Some(id) = element.as_obj() else {
                return Err(RuntimeError::Internal("String.rawJoin input changed after validation".into()).into());
            };
            let Some(string) = vm.heap.as_string(id) else {
                return Err(RuntimeError::Internal("String.rawJoin input changed after validation".into()).into());
            };
            output.push_str(string.as_str());
        }
    }

    Ok(vm.alloc_string_value(output))
}
