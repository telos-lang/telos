//! Native VM-backed primitives for `DebugFormatter`, `DebugStruct`, `DebugTuple`,
//! `DebugList`, `DebugMap`, and `DebugSet`.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{DebugBuilderKind, DebugBuilderObject, ObjRef, Object};
use crate::value::pretty::{DebugToken, PrettyDoc, PrettyEntry, build_doc_with_dispatch};
use crate::value::Value;
use crate::vm::VM;

fn expect_formatter(receiver: &Value) -> PhResult<ObjRef> {
    receiver.as_obj().ok_or_else(|| {
        RuntimeError::Type {
            expected: "DebugFormatter",
            found: receiver.type_name(),
        }
        .into()
    })
}

fn expect_builder(vm: &VM, receiver: &Value, expected_kind: DebugBuilderKind, expected_name: &'static str) -> PhResult<ObjRef> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: expected_name,
        found: receiver.type_name(),
    })?;
    if vm.heap.debug_builder(id).kind != expected_kind {
        return Err(RuntimeError::Type {
            expected: expected_name,
            found: receiver.type_name(),
        }
        .into());
    }
    Ok(id)
}

/// Decodes a `universe.text.format::DebugToken` singleton ADT value.
pub(crate) fn decode_debug_token(vm: &VM, value: Value) -> DebugToken {
    let Some(rid) = value.as_adt_singleton() else {
        return DebugToken::Plain;
    };
    let Some(desc) = vm.adt_registry.variant_descriptor(rid) else {
        return DebugToken::Plain;
    };
    match desc.semantic_id.selector.encode().as_str() {
        "TypeName" => DebugToken::TypeName,
        "FieldName" => DebugToken::FieldName,
        "String" => DebugToken::String,
        "Number" => DebugToken::Number,
        "Bool" => DebugToken::Bool,
        "None" => DebugToken::None,
        "Keyword" => DebugToken::Keyword,
        "Punctuation" => DebugToken::Punctuation,
        "Ellipsis" => DebugToken::Ellipsis,
        "CycleRef" => DebugToken::CycleRef,
        _ => DebugToken::Plain,
    }
}

fn alloc_builder(
    vm: &mut VM,
    formatter: ObjRef,
    kind: DebugBuilderKind,
    open: &'static str,
    close: &'static str,
    prefix: Option<(String, DebugToken)>,
) -> Value {
    let id = vm.heap.alloc(Object::DebugBuilder(Box::new(DebugBuilderObject {
        kind,
        formatter,
        open,
        close,
        prefix,
        items: Vec::new(),
        non_exhaustive: false,
        finished: false,
    })));
    Value::obj(id)
}

fn format_child_doc(vm: &mut VM, formatter: ObjRef, value: Value) -> PhResult<PrettyDoc> {
    let (config, depth, mut ancestors) = {
        let state_rc = vm.heap.debug_formatter(formatter).state.clone();
        let state = state_rc.borrow();
        (state.config.clone(), state.depth + 1, state.ancestors.clone())
    };
    build_doc_with_dispatch(vm, value, &config, depth, &mut ancestors)
}

fn finish_builder(vm: &mut VM, builder_id: ObjRef, non_exhaustive: bool) -> PhResult<Value> {
    let (formatter_id, doc) = {
        let builder = vm.heap.debug_builder_mut(builder_id);
        if builder.finished {
            return Ok(vm.unit_value());
        }
        builder.finished = true;
        builder.non_exhaustive |= non_exhaustive;
        let items = std::mem::take(&mut builder.items);
        let prefix = builder.prefix.take();
        let doc = PrettyDoc::Group {
            open: builder.open,
            prefix,
            items,
            close: builder.close,
            truncated_count: None,
            non_exhaustive: builder.non_exhaustive,
        };
        (builder.formatter, doc)
    };
    let state_rc = vm.heap.debug_formatter(formatter_id).state.clone();
    state_rc.borrow_mut().output = Some(doc);
    Ok(vm.unit_value())
}

// ==========================================
// DebugFormatter Primitives
// ==========================================

#[telos_native_macros::primitive(DebugFormatter, "writeToken(_,_)")]
pub fn debug_formatter_write_token(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    let text = args[0].to_string(vm);
    let kind = decode_debug_token(vm, args[1]);
    let state_rc = vm.heap.debug_formatter(fmt_id).state.clone();
    state_rc.borrow_mut().output = Some(PrettyDoc::Token { text, kind });
    Ok(vm.unit_value())
}

#[telos_native_macros::primitive(DebugFormatter, "struct(_)")]
pub fn debug_formatter_struct(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    let name = args[0].to_string(vm);
    Ok(alloc_builder(
        vm,
        fmt_id,
        DebugBuilderKind::Struct,
        "(",
        ")",
        Some((name, DebugToken::TypeName)),
    ))
}

#[telos_native_macros::primitive(DebugFormatter, "tuple(_)")]
pub fn debug_formatter_tuple(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    let name = args[0].to_string(vm);
    Ok(alloc_builder(
        vm,
        fmt_id,
        DebugBuilderKind::Tuple,
        "(",
        ")",
        Some((name, DebugToken::TypeName)),
    ))
}

#[telos_native_macros::primitive(DebugFormatter, "list()")]
pub fn debug_formatter_list(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    Ok(alloc_builder(vm, fmt_id, DebugBuilderKind::List, "[", "]", None))
}

#[telos_native_macros::primitive(DebugFormatter, "map()")]
pub fn debug_formatter_map(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    Ok(alloc_builder(vm, fmt_id, DebugBuilderKind::Map, "{", "}", None))
}

#[telos_native_macros::primitive(DebugFormatter, "set()")]
pub fn debug_formatter_set(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    Ok(alloc_builder(
        vm,
        fmt_id,
        DebugBuilderKind::Set,
        "(",
        ")",
        Some(("Set".to_string(), DebugToken::TypeName)),
    ))
}

#[telos_native_macros::primitive(DebugFormatter, "isPretty")]
pub fn debug_formatter_is_pretty(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    let is_pretty = vm.heap.debug_formatter(fmt_id).state.borrow().is_pretty;
    Ok(Value::bool(is_pretty))
}

#[telos_native_macros::primitive(DebugFormatter, "currentDepth")]
pub fn debug_formatter_current_depth(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    let depth = vm.heap.debug_formatter(fmt_id).state.borrow().depth as i64;
    Ok(Value::int(depth))
}

#[telos_native_macros::primitive(DebugFormatter, "maxDepth")]
pub fn debug_formatter_max_depth(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let fmt_id = expect_formatter(receiver)?;
    let max_depth = vm.heap.debug_formatter(fmt_id).state.borrow().config.depth;
    match max_depth {
        Some(d) => Ok(crate::primitive::option::wrap_some(vm, Value::int(d as i64))?),
        None => Ok(vm.none_value()),
    }
}

// ==========================================
// DebugStruct Primitives
// ==========================================

#[telos_native_macros::primitive(DebugStruct, "field(_,_)")]
pub fn debug_struct_field(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Struct, "DebugStruct")?;
    let name = args[0].to_string(vm);
    let formatter = vm.heap.debug_builder(id).formatter;
    let doc = format_child_doc(vm, formatter, args[1])?;
    vm.heap.debug_builder_mut(id).items.push(PrettyEntry::KeyValue {
        key: PrettyDoc::Token {
            text: name,
            kind: DebugToken::FieldName,
        },
        value: doc,
    });
    Ok(*receiver)
}

#[telos_native_macros::primitive(DebugStruct, "fieldToken(_,_,_)")]
pub fn debug_struct_field_token(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Struct, "DebugStruct")?;
    let name = args[0].to_string(vm);
    let text = args[1].to_string(vm);
    let kind = decode_debug_token(vm, args[2]);
    vm.heap.debug_builder_mut(id).items.push(PrettyEntry::KeyValue {
        key: PrettyDoc::Token {
            text: name,
            kind: DebugToken::FieldName,
        },
        value: PrettyDoc::Token { text, kind },
    });
    Ok(*receiver)
}

#[telos_native_macros::primitive(DebugStruct, "finish()")]
pub fn debug_struct_finish(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Struct, "DebugStruct")?;
    finish_builder(vm, id, false)
}

#[telos_native_macros::primitive(DebugStruct, "finishNonExhaustive()")]
pub fn debug_struct_finish_non_exhaustive(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Struct, "DebugStruct")?;
    finish_builder(vm, id, true)
}

// ==========================================
// DebugTuple Primitives
// ==========================================

#[telos_native_macros::primitive(DebugTuple, "field(_)")]
pub fn debug_tuple_field(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Tuple, "DebugTuple")?;
    let formatter = vm.heap.debug_builder(id).formatter;
    let doc = format_child_doc(vm, formatter, args[0])?;
    vm.heap.debug_builder_mut(id).items.push(PrettyEntry::Value(doc));
    Ok(*receiver)
}

#[telos_native_macros::primitive(DebugTuple, "finish()")]
pub fn debug_tuple_finish(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Tuple, "DebugTuple")?;
    finish_builder(vm, id, false)
}

// ==========================================
// DebugList Primitives
// ==========================================

#[telos_native_macros::primitive(DebugList, "entry(_)")]
pub fn debug_list_entry(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::List, "DebugList")?;
    let formatter = vm.heap.debug_builder(id).formatter;
    let doc = format_child_doc(vm, formatter, args[0])?;
    vm.heap.debug_builder_mut(id).items.push(PrettyEntry::Value(doc));
    Ok(*receiver)
}

#[telos_native_macros::primitive(DebugList, "finish()")]
pub fn debug_list_finish(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::List, "DebugList")?;
    finish_builder(vm, id, false)
}

// ==========================================
// DebugMap Primitives
// ==========================================

#[telos_native_macros::primitive(DebugMap, "entry(_,_)")]
pub fn debug_map_entry(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Map, "DebugMap")?;
    let formatter = vm.heap.debug_builder(id).formatter;
    let key_doc = format_child_doc(vm, formatter, args[0])?;
    let val_doc = format_child_doc(vm, formatter, args[1])?;
    vm.heap.debug_builder_mut(id).items.push(PrettyEntry::KeyValue {
        key: key_doc,
        value: val_doc,
    });
    Ok(*receiver)
}

#[telos_native_macros::primitive(DebugMap, "finish()")]
pub fn debug_map_finish(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Map, "DebugMap")?;
    finish_builder(vm, id, false)
}

// ==========================================
// DebugSet Primitives
// ==========================================

#[telos_native_macros::primitive(DebugSet, "entry(_)")]
pub fn debug_set_entry(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Set, "DebugSet")?;
    let formatter = vm.heap.debug_builder(id).formatter;
    let doc = format_child_doc(vm, formatter, args[0])?;
    vm.heap.debug_builder_mut(id).items.push(PrettyEntry::Value(doc));
    Ok(*receiver)
}

#[telos_native_macros::primitive(DebugSet, "finish()")]
pub fn debug_set_finish(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = expect_builder(vm, receiver, DebugBuilderKind::Set, "DebugSet")?;
    finish_builder(vm, id, false)
}
