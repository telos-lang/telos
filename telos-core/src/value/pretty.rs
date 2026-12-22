//! Native pretty-printer engine (`pprint`, `epprint`, `pformat`, and width-aware `dbg`).
//!
//! Implements structured `PrettyDoc` construction with:
//! - Ancestor-stack cycle detection (`<cycle #d>`) while preserving DAG sharing
//! - UTF-8 scalar-boundary `max_string_length` truncation
//! - `depth` and `max_items` truncation (`... (+K more)`)
//! - `sort_keys`, `compact`, and `expand` (where `expand` takes precedence over `compact`)
//! - 16-color ANSI SGR syntax highlighting with ratified precedence:
//!   `color:` > `NO_COLOR` > `CLICOLOR_FORCE` > `TERM == "dumb"` > `is_tty()`.

use crate::heap::{ObjRef, Object};
use crate::value::Value;
use crate::vm::VM;
use crate::vm::console_intrinsic::{ExecutableColorMode, ExecutablePrettyConfig, format_float_display};

/// Semantic token role for ANSI syntax highlighting.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DebugToken {
    TypeName,
    FieldName,
    String,
    Number,
    Bool,
    None,
    Keyword,
    Punctuation,
    Ellipsis,
    CycleRef,
    Plain,
}

impl DebugToken {
    /// Returns the 16-color ANSI SGR prefix for this token role.
    pub const fn sgr_prefix(self) -> Option<&'static str> {
        match self {
            Self::TypeName => Some("\x1b[1;36m"),  // bold cyan
            Self::FieldName => Some("\x1b[34m"),   // blue
            Self::String => Some("\x1b[32m"),      // green
            Self::Number => Some("\x1b[33m"),      // yellow
            Self::Bool => Some("\x1b[35m"),        // magenta
            Self::None => Some("\x1b[2;37m"),      // dim white
            Self::Keyword => Some("\x1b[2;36m"),   // dim cyan
            Self::Punctuation => None,
            Self::Ellipsis => Some("\x1b[2;33m"),  // dim yellow
            Self::CycleRef => Some("\x1b[1;31m"),  // bold red
            Self::Plain => None,
        }
    }
}

/// Resolves whether ANSI color sequences should be emitted for a given
/// `ExecutableColorMode` and sink TTY flag.
///
/// Precedence:
/// 1. Explicit `Always` / `Never`
/// 2. `NO_COLOR` (set and non-empty)
/// 3. `CLICOLOR_FORCE` (set and non-zero)
/// 4. `TERM == "dumb"`
/// 5. `sink_is_tty`
pub fn should_use_color(mode: ExecutableColorMode, sink_is_tty: bool) -> bool {
    match mode {
        ExecutableColorMode::Always => return true,
        ExecutableColorMode::Never => return false,
        ExecutableColorMode::Auto => {}
    }
    if std::env::var("NO_COLOR").is_ok_and(|v| !v.is_empty()) {
        return false;
    }
    if std::env::var("CLICOLOR_FORCE").is_ok_and(|v| !v.is_empty() && v != "0") {
        return true;
    }
    if std::env::var("TERM").is_ok_and(|v| v == "dumb") {
        return false;
    }
    sink_is_tty
}

/// Intermediate layout tree produced by `build_doc`.
#[derive(Clone, Debug)]
pub enum PrettyDoc {
    Token { text: String, kind: DebugToken },
    Group {
        open: &'static str,
        prefix: Option<(String, DebugToken)>,
        items: Vec<PrettyEntry>,
        close: &'static str,
        truncated_count: Option<usize>,
        non_exhaustive: bool,
    },
    Ellipsis(&'static str),
    CycleRef(usize),
}

#[derive(Clone, Debug)]
pub enum PrettyEntry {
    Value(PrettyDoc),
    KeyValue { key: PrettyDoc, value: PrettyDoc },
}

/// Formats `value` according to `config` using the VM's stdout TTY status.
pub fn format_value_pretty(vm: &VM, value: Value, config: &ExecutablePrettyConfig) -> String {
    format_value_pretty_for_sink(vm, value, config, vm.io.stdout.is_tty(), vm.io.stdout.terminal_width())
}

/// Formats `value` according to `config` with explicit sink TTY and terminal width metadata.
pub fn format_value_pretty_for_sink(
    vm: &VM,
    value: Value,
    config: &ExecutablePrettyConfig,
    sink_is_tty: bool,
    term_width: Option<usize>,
) -> String {
    let use_color = should_use_color(config.color, sink_is_tty);
    let target_width = config.width.map(|w| w as usize).or(term_width).unwrap_or(80);
    let mut ancestors = Vec::with_capacity(16);
    let doc = build_doc(vm, value, config, 0, &mut ancestors);
    let mut out = String::new();
    render_doc(&doc, config, target_width, 0, 0, use_color, &mut out);
    out
}

/// Formats `value` according to `config`, dispatching `Debug::debugFormat(_)`
/// witnesses through the native VM-backed `DebugFormatter` when available.
pub fn format_value_pretty_with_dispatch(
    vm: &mut VM,
    value: Value,
    config: &ExecutablePrettyConfig,
    sink_is_tty: bool,
    term_width: Option<usize>,
) -> crate::error::PhResult<String> {
    let use_color = should_use_color(config.color, sink_is_tty);
    let target_width = config.width.map(|w| w as usize).or(term_width).unwrap_or(80);
    let mut ancestors = Vec::with_capacity(16);
    let doc = build_doc_with_dispatch(vm, value, config, 0, &mut ancestors)?;
    let mut out = String::new();
    render_doc(&doc, config, target_width, 0, 0, use_color, &mut out);
    Ok(out)
}

/// Builds a `PrettyDoc` for `value`, trying `Debug::debugFormat(_)` witnesses first
/// before falling back to structural inspection in [`build_doc`].
pub fn build_doc_with_dispatch(
    vm: &mut VM,
    value: Value,
    config: &ExecutablePrettyConfig,
    depth: usize,
    ancestors: &mut Vec<ObjRef>,
) -> crate::error::PhResult<PrettyDoc> {
    if let Some(obj) = value.as_obj() {
        if let Some(pos) = ancestors.iter().rposition(|&a| a == obj) {
            return Ok(PrettyDoc::CycleRef(ancestors.len() - pos));
        }
        if matches!(
            vm.heap.get(obj),
            Object::Instance(_) | Object::Data(_) | Object::AdtCase(_)
        ) {
            if let Some(doc) = crate::vm::console_intrinsic::try_debug_format_doc(vm, value, config, depth, ancestors)? {
                return Ok(doc);
            }
        }
        if let Object::List(list) = vm.heap.get(obj) {
            let elements: Vec<Value> = list.elements().to_vec();
            if config.max_items.is_some_and(|m| m == 0) && !elements.is_empty() {
                return Ok(PrettyDoc::Group {
                    open: "[",
                    prefix: None,
                    items: Vec::new(),
                    close: "]",
                    truncated_count: Some(elements.len()),
                    non_exhaustive: false,
                });
            }
            if config.depth.is_some_and(|max| depth >= max as usize) && !elements.is_empty() {
                return Ok(PrettyDoc::Ellipsis("[...]"));
            }
            ancestors.push(obj);
            let limit = config.max_items.map(|m| m as usize).unwrap_or(elements.len());
            let take = limit.min(elements.len());
            let mut items = Vec::with_capacity(take);
            for &elem in &elements[..take] {
                items.push(PrettyEntry::Value(build_doc_with_dispatch(vm, elem, config, depth + 1, ancestors)?));
            }
            ancestors.pop();
            let truncated_count = (elements.len() > take).then_some(elements.len() - take);
            return Ok(PrettyDoc::Group {
                open: "[",
                prefix: None,
                items,
                close: "]",
                truncated_count,
                non_exhaustive: false,
            });
        }
        if let Object::Array(arr) = vm.heap.get(obj) {
            let elements: Vec<Value> = arr.elements().to_vec();
            if config.max_items.is_some_and(|m| m == 0) && !elements.is_empty() {
                return Ok(PrettyDoc::Group {
                    open: "[",
                    prefix: None,
                    items: Vec::new(),
                    close: "]",
                    truncated_count: Some(elements.len()),
                    non_exhaustive: false,
                });
            }
            if config.depth.is_some_and(|max| depth >= max as usize) && !elements.is_empty() {
                return Ok(PrettyDoc::Ellipsis("[...]"));
            }
            ancestors.push(obj);
            let limit = config.max_items.map(|m| m as usize).unwrap_or(elements.len());
            let take = limit.min(elements.len());
            let mut items = Vec::with_capacity(take);
            for &elem in &elements[..take] {
                items.push(PrettyEntry::Value(build_doc_with_dispatch(vm, elem, config, depth + 1, ancestors)?));
            }
            ancestors.pop();
            let truncated_count = (elements.len() > take).then_some(elements.len() - take);
            return Ok(PrettyDoc::Group {
                open: "[",
                prefix: None,
                items,
                close: "]",
                truncated_count,
                non_exhaustive: false,
            });
        }
    }
    Ok(build_doc(vm, value, config, depth, ancestors))
}

/// Builds a `PrettyDoc` for `value` with cycle detection and truncation.
pub fn build_doc(
    vm: &VM,
    value: Value,
    config: &ExecutablePrettyConfig,
    depth: usize,
    ancestors: &mut Vec<ObjRef>,
) -> PrettyDoc {
    if let Some(n) = value.as_int() {
        return PrettyDoc::Token { text: n.to_string(), kind: DebugToken::Number };
    }
    if let Some(f) = value.as_float() {
        return PrettyDoc::Token { text: format_float_display(f), kind: DebugToken::Number };
    }
    if let Some(b) = value.as_bool() {
        return PrettyDoc::Token {
            text: if b { "true" } else { "false" }.to_string(),
            kind: DebugToken::Bool,
        };
    }
    if let Some(c) = value.as_char() {
        return PrettyDoc::Token { text: escape_debug_char(c), kind: DebugToken::String };
    }
    let Some(obj) = value.as_obj() else {
        return PrettyDoc::Token { text: value.to_string(vm), kind: DebugToken::Plain };
    };

    if let Some(pos) = ancestors.iter().rposition(|&a| a == obj) {
        let distance = ancestors.len() - pos;
        return PrettyDoc::CycleRef(distance);
    }

    match vm.heap.get(obj) {
        Object::Str(s) => PrettyDoc::Token {
            text: escape_debug_string(s.as_str(), config.max_string_length.map(|m| m as usize)),
            kind: DebugToken::String,
        },
        Object::List(list) => {
            let elements = list.elements();
            if config.max_items.is_some_and(|m| m == 0) && !elements.is_empty() {
                return PrettyDoc::Group {
                    open: "[",
                    prefix: None,
                    items: Vec::new(),
                    close: "]",
                    truncated_count: Some(elements.len()),
                    non_exhaustive: false,
                };
            }
            if config.depth.is_some_and(|max| depth >= max as usize) && !elements.is_empty() {
                return PrettyDoc::Ellipsis("[...]");
            }
            ancestors.push(obj);
            let limit = config.max_items.map(|m| m as usize).unwrap_or(elements.len());
            let take = limit.min(elements.len());
            let mut items = Vec::with_capacity(take);
            for &elem in &elements[..take] {
                items.push(PrettyEntry::Value(build_doc(vm, elem, config, depth + 1, ancestors)));
            }
            ancestors.pop();
            let truncated_count = (elements.len() > take).then_some(elements.len() - take);
            PrettyDoc::Group {
                open: "[",
                prefix: None,
                items,
                close: "]",
                truncated_count,
                non_exhaustive: false,
            }
        }
        Object::Tuple(_) => {
            let elements = vm
                .tuple_view(obj)
                .map(|view| view.positionals())
                .unwrap_or_default();
            if config.depth.is_some_and(|max| depth >= max as usize) && !elements.is_empty() {
                return PrettyDoc::Ellipsis("(...)");
            }
            ancestors.push(obj);
            let mut items = Vec::with_capacity(elements.len());
            for elem in elements {
                items.push(PrettyEntry::Value(build_doc(vm, elem, config, depth + 1, ancestors)));
            }
            ancestors.pop();
            let len = items.len();
            PrettyDoc::Group {
                open: "(",
                prefix: None,
                items,
                close: if len == 1 { ",)" } else { ")" },
                truncated_count: None,
                non_exhaustive: false,
            }
        }
        Object::Array(arr) => {
            let elements = arr.elements();
            if config.max_items.is_some_and(|m| m == 0) && !elements.is_empty() {
                return PrettyDoc::Group {
                    open: "[",
                    prefix: Some(("Array".to_string(), DebugToken::TypeName)),
                    items: Vec::new(),
                    close: "]",
                    truncated_count: Some(elements.len()),
                    non_exhaustive: false,
                };
            }
            if config.depth.is_some_and(|max| depth >= max as usize) && !elements.is_empty() {
                return PrettyDoc::Ellipsis("Array[...]");
            }
            ancestors.push(obj);
            let limit = config.max_items.map(|m| m as usize).unwrap_or(elements.len());
            let take = limit.min(elements.len());
            let mut items = Vec::with_capacity(take);
            for &elem in &elements[..take] {
                items.push(PrettyEntry::Value(build_doc(vm, elem, config, depth + 1, ancestors)));
            }
            ancestors.pop();
            let truncated_count = (elements.len() > take).then_some(elements.len() - take);
            PrettyDoc::Group {
                open: "[",
                prefix: Some(("Array".to_string(), DebugToken::TypeName)),
                items,
                close: "]",
                truncated_count,
                non_exhaustive: false,
            }
        }
        Object::Map(map) => {
            if map.is_empty() {
                return PrettyDoc::Group {
                    open: "{",
                    prefix: None,
                    items: Vec::new(),
                    close: "}",
                    truncated_count: None,
                    non_exhaustive: false,
                };
            }
            if config.depth.is_some_and(|max| depth >= max as usize) {
                return PrettyDoc::Ellipsis("{...}");
            }
            let entries = crate::primitive::persistent_keyed::live_entries(&vm.heap, map);
            let total = entries.len();
            let limit = config.max_items.map(|m| m as usize).unwrap_or(total);
            let take = limit.min(total);
            ancestors.push(obj);
            let mut items: Vec<PrettyEntry> = entries
                .into_iter()
                .take(take)
                .map(|entry| {
                    let k = crate::primitive::persistent_keyed::entry_key(&vm.heap, entry);
                    let v = crate::primitive::persistent_keyed::entry_value(&vm.heap, entry);
                    PrettyEntry::KeyValue {
                        key: build_doc(vm, k, config, depth + 1, ancestors),
                        value: build_doc(vm, v, config, depth + 1, ancestors),
                    }
                })
                .collect();
            ancestors.pop();
            if config.sort_keys {
                items.sort_by_key(|entry| match entry {
                    PrettyEntry::KeyValue { key, .. } => {
                        let mut rendered = String::new();
                        render_doc(key, config, usize::MAX, 0, 0, false, &mut rendered);
                        rendered
                    }
                    _ => String::new(),
                });
            }
            let truncated_count = (total > take).then_some(total - take);
            PrettyDoc::Group {
                open: "{",
                prefix: None,
                items,
                close: "}",
                truncated_count,
                non_exhaustive: false,
            }
        }
        Object::Set(set) => {
            if set.is_empty() {
                return PrettyDoc::Group {
                    open: "(",
                    prefix: Some(("Set".to_string(), DebugToken::TypeName)),
                    items: Vec::new(),
                    close: ")",
                    truncated_count: None,
                    non_exhaustive: false,
                };
            }
            if config.depth.is_some_and(|max| depth >= max as usize) {
                return PrettyDoc::Ellipsis("Set(...)");
            }
            let entries = crate::primitive::persistent_keyed::live_entries(&vm.heap, set);
            let total = entries.len();
            let limit = config.max_items.map(|m| m as usize).unwrap_or(total);
            let take = limit.min(total);
            ancestors.push(obj);
            let items = entries
                .into_iter()
                .take(take)
                .map(|entry| {
                    let v = crate::primitive::persistent_keyed::entry_key(&vm.heap, entry);
                    PrettyEntry::Value(build_doc(vm, v, config, depth + 1, ancestors))
                })
                .collect();
            ancestors.pop();
            let truncated_count = (total > take).then_some(total - take);
            PrettyDoc::Group {
                open: "(",
                prefix: Some(("Set".to_string(), DebugToken::TypeName)),
                items,
                close: ")",
                truncated_count,
                non_exhaustive: false,
            }
        }
        Object::Record(_) => {
            let Some(view) = vm.record_view(obj) else {
                return PrettyDoc::Token {
                    text: "<record>".to_string(),
                    kind: DebugToken::Keyword,
                };
            };
            let values = view.values();
            if config.depth.is_some_and(|max| depth >= max as usize) && !values.is_empty() {
                return PrettyDoc::Ellipsis("{...}");
            }
            ancestors.push(obj);
            let mut items: Vec<PrettyEntry> = values
                .iter()
                .enumerate()
                .map(|(idx, &v)| {
                    let name = view
                        .presentation_key(idx)
                        .map(|k| format!("{k:?}"))
                        .unwrap_or_else(|| format!("_{idx}"));
                    PrettyEntry::KeyValue {
                        key: PrettyDoc::Token {
                            text: name,
                            kind: DebugToken::FieldName,
                        },
                        value: build_doc(vm, v, config, depth + 1, ancestors),
                    }
                })
                .collect();
            ancestors.pop();
            if config.sort_keys {
                items.sort_by_key(|entry| match entry {
                    PrettyEntry::KeyValue {
                        key: PrettyDoc::Token { text, .. },
                        ..
                    } => text.clone(),
                    _ => String::new(),
                });
            }
            PrettyDoc::Group {
                open: "{",
                prefix: None,
                items,
                close: "}",
                truncated_count: None,
                non_exhaustive: false,
            }
        }
        Object::Instance(inst) => {
            let cls = vm.heap.class(inst.class);
            let class_name = cls.name.clone();
            if config.depth.is_some_and(|max| depth >= max as usize) && !inst.slots.is_empty() {
                return PrettyDoc::Token {
                    text: format!("{class_name}(...)"),
                    kind: DebugToken::TypeName,
                };
            }
            let mut slot_names = vec![None::<String>; inst.slots.len()];
            for (&sym, &slot) in &cls.field_slots {
                if let Some(entry) = slot_names.get_mut(slot as usize) {
                    *entry = Some(vm.resolve_symbol(sym).to_string());
                }
            }
            ancestors.push(obj);
            let items = inst
                .slots
                .iter()
                .enumerate()
                .map(|(idx, &v)| {
                    let field_name = slot_names
                        .get(idx)
                        .and_then(|n| n.clone())
                        .unwrap_or_else(|| format!("_{idx}"));
                    PrettyEntry::KeyValue {
                        key: PrettyDoc::Token {
                            text: field_name,
                            kind: DebugToken::FieldName,
                        },
                        value: build_doc(vm, v, config, depth + 1, ancestors),
                    }
                })
                .collect();
            ancestors.pop();
            PrettyDoc::Group {
                open: "(",
                prefix: Some((class_name, DebugToken::TypeName)),
                items,
                close: ")",
                truncated_count: None,
                non_exhaustive: false,
            }
        }
        Object::MutMap(map) => {
            if map.is_empty() {
                return PrettyDoc::Group {
                    open: "{",
                    prefix: None,
                    items: Vec::new(),
                    close: "}",
                    truncated_count: None,
                    non_exhaustive: false,
                };
            }
            if config.depth.is_some_and(|max| depth >= max as usize) {
                return PrettyDoc::Ellipsis("{...}");
            }
            let entries: Vec<(Value, Value)> = map.entries().collect();
            let total = entries.len();
            let limit = config.max_items.map(|m| m as usize).unwrap_or(total);
            let take = limit.min(total);
            ancestors.push(obj);
            let mut items: Vec<PrettyEntry> = entries
                .into_iter()
                .take(take)
                .map(|(k, v)| PrettyEntry::KeyValue {
                    key: build_doc(vm, k, config, depth + 1, ancestors),
                    value: build_doc(vm, v, config, depth + 1, ancestors),
                })
                .collect();
            ancestors.pop();
            if config.sort_keys {
                items.sort_by_key(|entry| match entry {
                    PrettyEntry::KeyValue { key, .. } => {
                        let mut rendered = String::new();
                        render_doc(key, config, usize::MAX, 0, 0, false, &mut rendered);
                        rendered
                    }
                    _ => String::new(),
                });
            }
            let truncated_count = (total > take).then_some(total - take);
            PrettyDoc::Group {
                open: "{",
                prefix: None,
                items,
                close: "}",
                truncated_count,
                non_exhaustive: false,
            }
        }
        Object::Data(data) => {
            let Some(descriptor) = vm.data_registry.descriptor(data.descriptor) else {
                return PrettyDoc::Token {
                    text: format!("<data {:?}>", data.descriptor),
                    kind: DebugToken::TypeName,
                };
            };
            let name = descriptor.semantic_owner.name.to_string();
            let Some(layout) = vm.heap.product_layouts.get(descriptor.layout) else {
                return PrettyDoc::Token {
                    text: format!("<data {name}>"),
                    kind: DebugToken::TypeName,
                };
            };
            let arity = descriptor
                .component_slots
                .as_ref()
                .map(|s| s.len())
                .unwrap_or_else(|| (0u32..).take_while(|&i| layout.component(i).is_some()).count());
            if config.depth.is_some_and(|max| depth >= max as usize) && arity > 0 {
                return PrettyDoc::Token {
                    text: format!("{name}(...)"),
                    kind: DebugToken::TypeName,
                };
            }
            let decl_components = vm
                .data_registry
                .declaration(&descriptor.semantic_owner)
                .map(|decl| &decl.components);
            let cls = vm.heap.class(descriptor.behavior_class);
            let mut slot_names = vec![None::<String>; arity];
            for (&sym, &slot) in &cls.field_slots {
                if let Some(entry) = slot_names.get_mut(slot as usize) {
                    *entry = Some(vm.resolve_symbol(sym).to_string());
                }
            }
            ancestors.push(obj);
            let mut items = Vec::with_capacity(arity);
            for idx in 0..arity {
                let slot = descriptor
                    .component_slots
                    .as_ref()
                    .and_then(|slots| slots.get(idx).copied())
                    .unwrap_or(idx as u32);
                let Ok(v) = data.storage.load_component(layout, slot) else {
                    continue;
                };
                let doc = build_doc(vm, v, config, depth + 1, ancestors);
                let field_name = decl_components
                    .and_then(|comps| comps.get(idx))
                    .map(|c| c.local_name.to_string())
                    .or_else(|| slot_names.get(slot as usize).and_then(|n| n.clone()));
                if let Some(field_name) = field_name {
                    items.push(PrettyEntry::KeyValue {
                        key: PrettyDoc::Token {
                            text: field_name,
                            kind: DebugToken::FieldName,
                        },
                        value: doc,
                    });
                } else {
                    items.push(PrettyEntry::Value(doc));
                }
            }
            ancestors.pop();
            PrettyDoc::Group {
                open: "(",
                prefix: Some((name, DebugToken::TypeName)),
                items,
                close: ")",
                truncated_count: None,
                non_exhaustive: false,
            }
        }
        Object::AdtCase(case) => {
            let Some(desc) = vm.adt_registry.variant_descriptor(case.variant) else {
                return PrettyDoc::Token {
                    text: "<case>".to_string(),
                    kind: DebugToken::TypeName,
                };
            };
            let name = match &desc.semantic_id.selector.base {
                telos_common::selector::SelectorBase::Named(n) => n.to_string(),
                telos_common::selector::SelectorBase::Subscript => "subscript".to_string(),
            };
            let arity = desc.payload_arity as usize;
            if arity == 0 {
                return PrettyDoc::Token {
                    text: name,
                    kind: DebugToken::TypeName,
                };
            }
            let Some(layout_id) = desc.layout else {
                return PrettyDoc::Token {
                    text: name,
                    kind: DebugToken::TypeName,
                };
            };
            let Some(layout) = vm.heap.product_layouts.get(layout_id) else {
                return PrettyDoc::Token {
                    text: name,
                    kind: DebugToken::TypeName,
                };
            };
            if config.depth.is_some_and(|max| depth >= max as usize) {
                return PrettyDoc::Token {
                    text: format!("{name}(...)"),
                    kind: DebugToken::TypeName,
                };
            }
            ancestors.push(obj);
            let mut items = Vec::with_capacity(arity);
            for idx in 0..arity {
                let Ok(v) = case.storage.load_component(layout, idx as u32) else {
                    continue;
                };
                items.push(PrettyEntry::Value(build_doc(vm, v, config, depth + 1, ancestors)));
            }
            ancestors.pop();
            PrettyDoc::Group {
                open: "(",
                prefix: Some((name, DebugToken::TypeName)),
                items,
                close: ")",
                truncated_count: None,
                non_exhaustive: false,
            }
        }
        _ => PrettyDoc::Token {
            text: value.to_string(vm),
            kind: DebugToken::Plain,
        },
    }
}

/// Escapes a `Char` using Telos `Debug` rules (`'\n'`, `'\''`, `\u{XXXX}`).
pub fn escape_debug_char(c: char) -> String {
    let mut out = String::with_capacity(6);
    out.push('\'');
    match c {
        '\'' => out.push_str("\\'"),
        '\\' => out.push_str("\\\\"),
        '\0' => out.push_str("\\0"),
        '\t' => out.push_str("\\t"),
        '\r' => out.push_str("\\r"),
        '\n' => out.push_str("\\n"),
        c if c.is_control() => out.push_str(&format!("\\u{{{:04X}}}", c as u32)),
        c => out.push(c),
    }
    out.push('\'');
    out
}

/// Escapes a `String` using Telos `Debug` rules with UTF-8 scalar-boundary
/// truncation when `max_chars` is `Some`.
pub fn escape_debug_string(s: &str, max_chars: Option<usize>) -> String {
    let total_chars = s.chars().count();
    let limit = max_chars.unwrap_or(total_chars).min(total_chars);
    let mut out = String::with_capacity(limit + 2);
    out.push('"');
    for c in s.chars().take(limit) {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\0' => out.push_str("\\0"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:04X}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    if total_chars > limit {
        out.push_str(&format!("... (+{} chars)", total_chars - limit));
    }
    out
}

fn flat_width(doc: &PrettyDoc) -> usize {
    match doc {
        PrettyDoc::Token { text, .. } => text.chars().count(),
        PrettyDoc::Ellipsis(s) => s.len(),
        PrettyDoc::CycleRef(d) => format!("<cycle #{d}>").len(),
        PrettyDoc::Group { open, prefix, items, close, truncated_count, non_exhaustive } => {
            let mut w = open.len() + close.len();
            if let Some((p, _)) = prefix {
                w += p.chars().count();
            }
            for (i, entry) in items.iter().enumerate() {
                if i > 0 {
                    w += 2;
                }
                match entry {
                    PrettyEntry::Value(v) => w += flat_width(v),
                    PrettyEntry::KeyValue { key, value } => w += flat_width(key) + 2 + flat_width(value),
                }
            }
            if let Some(k) = truncated_count {
                if !items.is_empty() {
                    w += 2;
                }
                w += format!("... (+{k} more)").len();
            }
            if *non_exhaustive {
                if !items.is_empty() || truncated_count.is_some() {
                    w += 2;
                }
                w += 2;
            }
            w
        }
    }
}

fn emit_token(out: &mut String, text: &str, kind: DebugToken, use_color: bool) {
    if use_color
        && let Some(sgr) = kind.sgr_prefix()
    {
        out.push_str(sgr);
        out.push_str(text);
        out.push_str("\x1b[0m");
    } else {
        out.push_str(text);
    }
}

fn render_doc(
    doc: &PrettyDoc,
    config: &ExecutablePrettyConfig,
    target_width: usize,
    indent_level: usize,
    col: usize,
    use_color: bool,
    out: &mut String,
) {
    match doc {
        PrettyDoc::Token { text, kind } => emit_token(out, text, *kind, use_color),
        PrettyDoc::Ellipsis(s) => emit_token(out, s, DebugToken::Ellipsis, use_color),
        PrettyDoc::CycleRef(d) => emit_token(out, &format!("<cycle #{d}>"), DebugToken::CycleRef, use_color),
        PrettyDoc::Group { open, prefix, items, close, truncated_count, non_exhaustive } => {
            if let Some((p, kind)) = prefix {
                emit_token(out, p, *kind, use_color);
            }
            if items.is_empty() && truncated_count.is_none() && !*non_exhaustive {
                emit_token(out, open, DebugToken::Punctuation, use_color);
                emit_token(out, close, DebugToken::Punctuation, use_color);
                return;
            }
            let fits_one_line = !config.expand && (config.compact || col + flat_width(doc) <= target_width);
            if fits_one_line {
                emit_token(out, open, DebugToken::Punctuation, use_color);
                for (i, entry) in items.iter().enumerate() {
                    if i > 0 {
                        emit_token(out, ", ", DebugToken::Punctuation, use_color);
                    }
                    render_entry(entry, config, target_width, indent_level, col, use_color, out);
                }
                if let Some(k) = truncated_count {
                    if !items.is_empty() {
                        emit_token(out, ", ", DebugToken::Punctuation, use_color);
                    }
                    emit_token(out, &format!("... (+{k} more)"), DebugToken::Ellipsis, use_color);
                }
                if *non_exhaustive {
                    if !items.is_empty() || truncated_count.is_some() {
                        emit_token(out, ", ", DebugToken::Punctuation, use_color);
                    }
                    emit_token(out, "..", DebugToken::Ellipsis, use_color);
                }
                emit_token(out, close, DebugToken::Punctuation, use_color);
                return;
            }

            // Multi-line layout (`expand` forces trailing comma and one item per line).
            let step = config.indent as usize;
            let next_indent = indent_level + step;
            emit_token(out, open, DebugToken::Punctuation, use_color);
            out.push('\n');
            if config.compact && !config.expand {
                let mut line_col = next_indent;
                out.extend(std::iter::repeat_n(' ', next_indent));
                for (i, entry) in items.iter().enumerate() {
                    let entry_w = match entry {
                        PrettyEntry::Value(v) => flat_width(v),
                        PrettyEntry::KeyValue { key, value } => flat_width(key) + 2 + flat_width(value),
                    };
                    if i > 0 {
                        if line_col + 2 + entry_w > target_width {
                            emit_token(out, ",\n", DebugToken::Punctuation, use_color);
                            out.extend(std::iter::repeat_n(' ', next_indent));
                            line_col = next_indent;
                        } else {
                            emit_token(out, ", ", DebugToken::Punctuation, use_color);
                            line_col += 2;
                        }
                    }
                    render_entry(entry, config, target_width, next_indent, line_col, use_color, out);
                    line_col += entry_w;
                }
                if let Some(k) = truncated_count {
                    if !items.is_empty() {
                        emit_token(out, ",\n", DebugToken::Punctuation, use_color);
                        out.extend(std::iter::repeat_n(' ', next_indent));
                    }
                    emit_token(out, &format!("... (+{k} more)"), DebugToken::Ellipsis, use_color);
                }
                out.push('\n');
            } else {
                for entry in items {
                    out.extend(std::iter::repeat_n(' ', next_indent));
                    render_entry(entry, config, target_width, next_indent, next_indent, use_color, out);
                    emit_token(out, ",\n", DebugToken::Punctuation, use_color);
                }
                if let Some(k) = truncated_count {
                    out.extend(std::iter::repeat_n(' ', next_indent));
                    emit_token(out, &format!("... (+{k} more)"), DebugToken::Ellipsis, use_color);
                    out.push('\n');
                }
                if *non_exhaustive {
                    out.extend(std::iter::repeat_n(' ', next_indent));
                    emit_token(out, "..", DebugToken::Ellipsis, use_color);
                    out.push('\n');
                }
            }
            out.extend(std::iter::repeat_n(' ', indent_level));
            emit_token(out, close, DebugToken::Punctuation, use_color);
        }
    }
}

fn render_entry(
    entry: &PrettyEntry,
    config: &ExecutablePrettyConfig,
    target_width: usize,
    indent_level: usize,
    col: usize,
    use_color: bool,
    out: &mut String,
) {
    match entry {
        PrettyEntry::Value(v) => render_doc(v, config, target_width, indent_level, col, use_color, out),
        PrettyEntry::KeyValue { key, value } => {
            render_doc(key, config, target_width, indent_level, col, use_color, out);
            emit_token(out, ": ", DebugToken::Punctuation, use_color);
            let k_w = flat_width(key) + 2;
            render_doc(value, config, target_width, indent_level, col + k_w, use_color, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::BufferedOutput;

    #[test]
    fn escapes_debug_chars_and_truncates_utf8_safely() {
        assert_eq!(escape_debug_char('\n'), "'\\n'");
        assert_eq!(escape_debug_char('\''), "'\\''");
        assert_eq!(escape_debug_char('\x07'), "'\\u{0007}'");
        assert_eq!(escape_debug_string("a\"b\n", None), "\"a\\\"b\\n\"");
        assert_eq!(escape_debug_string("héllo", Some(2)), "\"hé\"... (+3 chars)");
    }

    #[test]
    fn cyclic_list_emits_cycle_ref_and_dag_does_not() {
        let mut vm = VM::new_kernel_with_io(Box::new(BufferedOutput::new()), Box::new(BufferedOutput::new()));
        let list_obj = vm.heap.alloc_list(vec![]);
        vm.heap.list_mut(list_obj).push(Value::obj(list_obj));
        let rendered = format_value_pretty(&vm, Value::obj(list_obj), &ExecutablePrettyConfig::default());
        assert_eq!(rendered, "[<cycle #1>]");

        // Shared DAG sibling must render both times (not a cycle).
        let shared = vm.heap.alloc_list(vec![Value::int(1)]);
        let outer = vm.heap.alloc_list(vec![Value::obj(shared), Value::obj(shared)]);
        let dag_rendered = format_value_pretty(&vm, Value::obj(outer), &ExecutablePrettyConfig::default());
        assert_eq!(dag_rendered, "[[1], [1]]");
    }

    #[test]
    fn expand_overrides_compact_and_color_modes_respect_explicit_flag() {
        let mut vm = VM::new_kernel_with_io(Box::new(BufferedOutput::new()), Box::new(BufferedOutput::new()));
        let list = vm.heap.alloc_list(vec![Value::int(1), Value::int(2)]);
        let cfg = ExecutablePrettyConfig {
            compact: true,
            expand: true,
            color: ExecutableColorMode::Never,
            ..Default::default()
        };
        assert_eq!(format_value_pretty(&vm, Value::obj(list), &cfg), "[\n  1,\n  2,\n]");
        assert!(!should_use_color(ExecutableColorMode::Never, true));
        assert!(should_use_color(ExecutableColorMode::Always, false));
    }

    #[test]
    fn max_items_and_depth_truncate_cleanly() {
        let mut vm = VM::new_kernel_with_io(Box::new(BufferedOutput::new()), Box::new(BufferedOutput::new()));
        let list = vm.heap.alloc_list(vec![Value::int(1), Value::int(2), Value::int(3), Value::int(4)]);
        let cfg = ExecutablePrettyConfig {
            max_items: Some(2),
            ..Default::default()
        };
        assert_eq!(format_value_pretty(&vm, Value::obj(list), &cfg), "[1, 2, ... (+2 more)]");

        let nested = vm.heap.alloc_list(vec![Value::obj(list)]);
        let depth_cfg = ExecutablePrettyConfig {
            depth: Some(1),
            ..Default::default()
        };
        assert_eq!(format_value_pretty(&vm, Value::obj(nested), &depth_cfg), "[[...]]");
    }
}
