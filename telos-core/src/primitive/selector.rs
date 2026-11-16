//! Native members of the data-based `Selector`.
//!
//! A `Selector` is ordinary source-owned data (`base`, `kind`, `slots`;
//! `docs/buildwork/ratified/selectors.md`). These natives cover only what data
//! cannot derive: text parsing and rendering, checked formation, the canonical
//! dictionary symbol, and the positional and label views. Equality and hashing
//! are derived from the data fields (SEL-DERIVED-EQ).

use crate::adt::RuntimeVariantId;
use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorSlot, is_selector_pattern_syntax};

fn string_argument(vm: &VM, arg: &Value) -> PhResult<String> {
    arg.as_obj()
        .and_then(|id| vm.heap.as_string(id))
        .map(|string| string.value())
        .ok_or_else(|| {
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

/// Resolves a one-payload `Result` variant (`Ok(_)` or `Error(_)`); payload
/// variants are keyed by their method selector, not a getter.
fn result_variant(vm: &VM, name: &str) -> Result<RuntimeVariantId, RuntimeError> {
    crate::modules::reflection_cache::ReflectionCache::universe_variant_id_with_arity(vm, telos_native_meta::UniverseKey::Result, name, 1)
}

/// Signature: `Selector.parse(_)`
///
/// Parse failures raise; the typed `SelectorSyntaxError` payload is not built natively yet.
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
        return Err(RuntimeError::Message("Cannot parse a selector pattern as a Selector. Use SelectorPattern.parse.".into()).into());
    }
    let selector = Selector::try_decode_exact(&text).map_err(|error| RuntimeError::Message(format!("Invalid selector syntax: {error}")))?;
    let value = vm.selector_data_value(&selector)?;
    vm.stack.push(value);
    let ok = result_variant(vm, "Ok").and_then(|variant| vm.construct_variant_value(variant, vec![value]));
    vm.stack.pop();
    Ok(ok?)
}

/// Signature: `Selector.make(base:kind:slots:)`
///
/// Formation failures raise; the typed `SelectorFormationError` payload is not built natively yet.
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
    let selector = vm
        .decode_selector_parts(*base, *kind, *slots)
        .ok_or_else(|| RuntimeError::Message("selector components do not form a valid exact selector".into()))?;
    let value = vm.selector_data_value(&selector)?;
    vm.stack.push(value);
    let ok = result_variant(vm, "Ok").and_then(|variant| vm.construct_variant_value(variant, vec![value]));
    vm.stack.pop();
    Ok(ok?)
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
    Ok(crate::product::finish_pack_value(vm, labels, Vec::new())?)
}
