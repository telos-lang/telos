//! Shared canonical signature formatting helpers for hover, completion, and signature help.
//!
//! This module is the single source of truth for turning a
//! [`CallableSemanticSignature`] into a display string plus UTF-16 parameter
//! ranges. It deliberately avoids epistemic decoration (`≈`, `Confidence:`,
//! `"Observed type"`).

use telos_ast::ast::RestMode;
use telos_semantic::{CallablePresentation, CallableSemanticSignature, TypePresenter, TypeStore};

/// One formatted parameter slot together with its UTF-16 span inside
/// [`FormattedSignature::signature`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormattedParam {
    /// `[start, end]` UTF-16 code-unit offsets inside [`FormattedSignature::signature`].
    pub utf16_range: [u32; 2],
    /// External argument label, if the parameter has one.
    pub external_label: Option<String>,
    /// Local binding name of the parameter.
    pub local_name: String,
    /// Rendered parameter type text.
    pub type_text: String,
}

/// Canonical formatted signature and derived UTF-16 parameter highlights.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormattedSignature {
    /// Full signature text, e.g. `compute(_ x: Int, label y: Int) -> Int`.
    pub signature: String,
    /// Parameter-list and return suffix, e.g. `(_ x: Int, label y: Int) -> Int`.
    pub detail_suffix: String,
    /// Formatted parameters in declaration order.
    pub params: Vec<FormattedParam>,
    /// Rendered return type text.
    pub return_type: String,
}

/// Truncates `text` to at most `max_len` Unicode scalar values on a valid UTF-8
/// boundary, appending an ellipsis (`…`) when truncation occurs.
pub fn truncate_type_text(text: &str, max_len: usize) -> String {
    if text.chars().count() <= max_len {
        return text.to_string();
    }
    if max_len == 0 {
        return String::new();
    }
    let keep = max_len.saturating_sub(1);
    let mut out = String::with_capacity(text.len().min(max_len + 3));
    for ch in text.chars().take(keep) {
        out.push(ch);
    }
    out.push('…');
    out
}

/// Formats one canonical [`CallableSemanticSignature`] into a display string
/// and UTF-16 parameter highlight ranges.
///
/// When `max_substitution_len` is `Some(max)`, long parameter and return type
/// strings are gently truncated on UTF-8 char boundaries.
pub fn format_callable_signature(sig: &CallableSemanticSignature, store: &TypeStore, max_substitution_len: Option<usize>) -> FormattedSignature {
    let presenter = TypePresenter::new(store);
    let presentation = CallablePresentation::from_signature(sig, None, &presenter);
    let head = match &sig.selector.base {
        telos_common::selector::SelectorBase::Named(name) => name.as_str(),
        telos_common::selector::SelectorBase::Subscript => "[]",
    };

    let mut signature = String::with_capacity(head.len() + 32);
    signature.push_str(head);
    signature.push('(');
    let detail_start_byte = head.len();
    let mut utf16_cursor = signature.encode_utf16().count() as u32;

    let mut params = Vec::with_capacity(presentation.parameters.len());
    for (index, parameter) in presentation.parameters.iter().enumerate() {
        if index > 0 {
            signature.push_str(", ");
            utf16_cursor += 2;
        }
        let raw_type = parameter.type_.text();
        let type_text = match max_substitution_len {
            Some(max) => truncate_type_text(&raw_type, max),
            None => raw_type.to_string(),
        };
        let rest = match parameter.rest {
            RestMode::None => "",
            RestMode::Positional => "*",
            RestMode::Labeled => "**",
            RestMode::Complete => "*",
        };
        let local_name = parameter.name.as_ref();
        let external_label = parameter.external_label.as_deref();
        let piece = match external_label {
            Some(label) if label == local_name => format!("{local_name}{rest}: {type_text}"),
            Some(label) => format!("{label} {local_name}{rest}: {type_text}"),
            None if local_name.is_empty() || local_name == "_" => format!("_{rest}: {type_text}"),
            None => format!("_ {local_name}{rest}: {type_text}"),
        };
        let start = utf16_cursor;
        let len = piece.encode_utf16().count() as u32;
        signature.push_str(&piece);
        utf16_cursor = start + len;
        params.push(FormattedParam {
            utf16_range: [start, start + len],
            external_label: external_label.map(str::to_owned),
            local_name: local_name.to_owned(),
            type_text,
        });
    }

    let raw_return = presentation.return_type.text();
    let return_type = match max_substitution_len {
        Some(max) => truncate_type_text(&raw_return, max),
        None => raw_return.to_string(),
    };
    signature.push_str(") -> ");
    signature.push_str(&return_type);
    let detail_suffix = signature[detail_start_byte..].to_string();

    FormattedSignature {
        signature,
        detail_suffix,
        params,
        return_type,
    }
}

/// Wraps a canonical Telos declaration/signature snippet in a fenced
/// `telos` Markdown code block.
pub fn fence_telos(code: &str) -> String {
    format!("```telos\n{code}\n```")
}

/// Formats a declaration header (`class`, `data`, `type data`, `trait`,
/// `type alias`, `intrinsic type`) with optional superclass, type parameters,
/// conformances, and deprecation tag.
pub fn format_declaration_signature(
    name: &str,
    kind: &str,
    superclass: Option<&str>,
    type_params: &[String],
    conformances: &[String],
    deprecated: bool,
    max_sub_len: Option<usize>,
) -> String {
    let mut out = String::new();
    if deprecated {
        out.push_str("@deprecated\n");
    }
    out.push_str(kind);
    out.push(' ');
    out.push_str(name);
    if !type_params.is_empty() {
        out.push('<');
        let joined = type_params.join(", ");
        out.push_str(&maybe_truncate(&joined, max_sub_len));
        out.push('>');
    }
    if let Some(superclass) = superclass {
        out.push_str(" is ");
        out.push_str(&maybe_truncate(superclass, max_sub_len));
    }
    if !conformances.is_empty() {
        out.push_str(": ");
        let joined = conformances.join(", ");
        out.push_str(&maybe_truncate(&joined, max_sub_len));
    }
    out
}

/// Formats a class field signature for fenced hover display.
pub fn format_field_signature(owner: &str, name: &str, type_text: Option<&str>, mutable: bool, max_sub_len: Option<usize>) -> String {
    let kw = if mutable { "var" } else { "let" };
    match type_text {
        Some(ty) => format!("{kw} {owner}.{name}: {}", maybe_truncate(ty, max_sub_len)),
        None => format!("{kw} {owner}.{name}"),
    }
}

/// Formats a data-component signature for fenced hover display.
pub fn format_component_signature(owner: &str, name: &str, type_text: Option<&str>, max_sub_len: Option<usize>) -> String {
    match type_text {
        Some(ty) => format!("{owner}.{name}: {}", maybe_truncate(ty, max_sub_len)),
        None => format!("{owner}.{name}"),
    }
}

/// Formats an enum variant signature for fenced hover display.
pub fn format_variant_signature(owner: &str, selector: &str, payload: Option<&str>, max_sub_len: Option<usize>) -> String {
    match payload {
        Some(payload) => format!("{owner}::{selector}: {}", maybe_truncate(payload, max_sub_len)),
        None => format!("{owner}::{selector}"),
    }
}

/// Formats a local/module binding signature for fenced hover display.
pub fn format_binding_signature(name: &str, kind: &str, type_text: Option<&str>, max_sub_len: Option<usize>) -> String {
    let prefix = match kind {
        "mutable binding" => "var",
        "static constant" => "const",
        "parameter" => "param",
        _ => "let",
    };
    match type_text {
        Some(ty) => format!("{prefix} {name}: {}", maybe_truncate(ty, max_sub_len)),
        None => format!("{prefix} {name}"),
    }
}

/// Formats a bounded preview of enum variants (at most `max_variants` items).
pub fn format_enum_preview(variants: &[String], max_variants: usize) -> String {
    format_bounded_preview(variants, max_variants)
}

/// Formats a bounded preview of struct/class fields (at most `max_fields` items).
pub fn format_field_preview(fields: &[String], max_fields: usize) -> String {
    format_bounded_preview(fields, max_fields)
}

fn format_bounded_preview(items: &[String], max_items: usize) -> String {
    if items.len() <= max_items {
        return items.join("\n");
    }
    let remaining = items.len() - max_items;
    let mut out = items[..max_items].join("\n");
    out.push_str(&format!("\n// ... +{remaining} more"));
    out
}

fn maybe_truncate(text: &str, max_len: Option<usize>) -> String {
    match max_len {
        Some(max) => truncate_type_text(text, max),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{format_enum_preview, truncate_type_text};

    #[test]
    fn truncate_type_text_preserves_utf8_boundaries() {
        assert_eq!(truncate_type_text("Int", 8), "Int");
        assert_eq!(truncate_type_text("Map<String, List<Int>>", 10), "Map<Strin…");
        assert_eq!(truncate_type_text("αβγδεζηθ", 4), "αβγ…");
        assert_eq!(truncate_type_text("Int", 0), "");
    }

    #[test]
    fn bounded_preview_truncates_with_count() {
        let items: Vec<String> = (1..=7).map(|i| format!("Case{i}")).collect();
        assert_eq!(format_enum_preview(&items, 5), "Case1\nCase2\nCase3\nCase4\nCase5\n// ... +2 more");
    }
}
