//! Native members of the data-based `Selector`.
//!
//! A `Selector` is ordinary source-owned data (`base`, `kind`, `slots`;
//! `docs/buildwork/ratified/selectors.md`). These natives cover only what data
//! cannot derive: text parsing and rendering, checked formation, the canonical
//! dictionary symbol, and the positional and label views. Equality and hashing
//! are derived from the data fields (SEL-DERIVED-EQ).

use super::error::{returned_failure, returned_result};
use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorSlot, is_selector_pattern_syntax};
use telos_semantic::core_surface::CoreDeclarationIds;

fn string_argument(vm: &VM, arg: &Value) -> PhResult<String> {
    arg.as_obj().and_then(|id| vm.heap.as_string(id)).map(|string| string.value()).ok_or_else(|| {
        RuntimeError::Type {
            expected: "String",
            found: arg.type_name(),
        }
        .into()
    })
}

fn receiver_selector(vm: &VM, receiver: &Value) -> PhResult<Selector> {
    vm.decode_selector_value(*receiver).ok_or_else(|| {
        RuntimeError::Type {
            expected: "Selector",
            found: receiver.type_name(),
        }
        .into()
    })
}

/// Parse exact selectors without echoing rejected input in the diagnostic.
#[telos_native_macros::primitive(Selector, "parse(_)", side = class)]
pub fn selector_parse(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let Some(arg) = args.first() else {
        return Err(RuntimeError::Arity {
            signature: "Selector.parse(_)",
            found: 0,
            expected: 1,
        }
        .into());
    };
    let text = string_argument(vm, arg)?;
    if is_selector_pattern_syntax(&text) || text.contains("...") {
        return returned_failure(
            vm,
            &CoreDeclarationIds::default().selector_syntax_error,
            "expected an exact selector, found a pattern",
            &[],
        );
    }
    let Ok(selector) = Selector::try_decode_exact(&text) else {
        return returned_failure(vm, &CoreDeclarationIds::default().selector_syntax_error, "invalid selector syntax", &[]);
    };
    let value = vm.selector_data_value(&selector)?;
    returned_result(vm, Ok(value))
}

/// A malformed arrangement of the supplied components is a returned failure.
#[telos_native_macros::primitive(Selector, "make(base,kind,slots)", side = class)]
pub fn selector_make(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [base, kind, slots] = args else {
        return Err(RuntimeError::Arity {
            signature: "Selector.make(base:kind:slots:)",
            found: args.len(),
            expected: 3,
        }
        .into());
    };
    let Some(selector) = vm.decode_selector_parts(*base, *kind, *slots) else {
        return returned_failure(
            vm,
            &CoreDeclarationIds::default().selector_formation_error,
            "invalid selector component combination",
            &[],
        );
    };
    let value = vm.selector_data_value(&selector)?;
    returned_result(vm, Ok(value))
}

/// Signature: `Selector.toString`
#[telos_native_macros::primitive(Selector, "toString")]
pub fn selector_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let selector = receiver_selector(vm, receiver)?;
    Ok(vm.alloc_string_value(selector.encode()))
}

/// Signature: `Selector.symbol`
#[telos_native_macros::primitive(Selector, "symbol")]
pub fn selector_symbol(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let symbol = vm.selector_value_symbol(*receiver).ok_or_else(|| RuntimeError::Type {
        expected: "Selector",
        found: receiver.type_name(),
    })?;
    Ok(Value::symbol(symbol))
}

/// Signature: `Selector.positionalCount`
#[telos_native_macros::primitive(Selector, "positionalCount")]
pub fn selector_positional_count(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let selector = receiver_selector(vm, receiver)?;
    let count = selector.slots.iter().filter(|slot| matches!(slot, SelectorSlot::Positional)).count();
    Ok(Value::int(count as i64))
}

/// Signature: `Selector.labels`
#[telos_native_macros::primitive(Selector, "labels")]
pub fn selector_labels(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let selector = receiver_selector(vm, receiver)?;
    let labels = selector
        .slots
        .iter()
        .filter_map(|slot| match slot {
            SelectorSlot::Label(label) => Some(label.clone()),
            SelectorSlot::Positional => None,
        })
        .map(|label| Value::symbol(vm.get_or_intern(&label)))
        .collect::<Vec<_>>();
    crate::product::finish_pack_value(vm, labels, Vec::new())
}
