//! Receiver-aware completion backed by live semantic facts.
//!
//! Recovery stays deliberately syntax-light so a dangling dot or incomplete
//! chained send remains useful while the editor buffer is not parseable.

use telos_ast::ast::{GenericParameterSyntax, Pattern, Program, Statement};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorKind};
use tower_lsp::lsp_types::{CompletionItem, CompletionItemKind, CompletionItemLabelDetails, CompletionItemTag, Documentation, InsertTextFormat, Position};

use crate::documents::{Document, DocumentSnapshot};

/// Controls how callable completion items insert parameter lists.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CallableSnippetMode {
    /// Insert labeled snippet placeholders for each parameter (default).
    #[default]
    FillArguments,
    /// Insert `()` (or `($0)` when parameters exist).
    AddParenthesis,
    /// Insert the bare name with no snippet placeholders.
    None,
}

/// Compact `CompletionItem.data` payload resolved lazily via
/// `completionItem/resolve`.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CompletionResolveData {
    /// Schema version (always `1`).
    pub v: u32,
    /// Semantic snapshot generation that emitted this item.
    pub generation: u64,
    /// Module path/display name owning the target.
    pub module: String,
    /// Encoded selector or member name.
    pub symbol: String,
    /// Owner declaration name, if applicable.
    pub owner: Option<String>,
    /// Distinguishes `type_alias` from nominal `declaration` and other target kinds.
    pub kind: String,
}

/// Inputs for compiler-owned completion presentation.
pub(crate) struct CompilerCompletionContext<'a> {
    pub resolved: Option<&'a telos_semantic::ResolvedReceiver>,
    pub module_receiver: Option<&'a telos_modules::ModuleId>,
    pub lexical_class: Option<&'a telos_semantic::DeclarationId>,
    pub privileged: bool,
    pub show_operators: bool,
    pub module: &'a telos_modules::ModuleId,
    pub text: &'a str,
    pub offset: usize,
    pub type_kind_position: bool,
    pub snippet_mode: CallableSnippetMode,
    pub excluded_modules: &'a [String],
    pub client_commands: &'a [String],
    pub expected_type: Option<telos_semantic::TypeId>,
    pub generation: u64,
}

/// Recovered member-completion target from an incomplete editor buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionTarget {
    /// Receiver expression range, excluding member dot.
    pub receiver_range: SourceRange,
    /// Member text already typed after dot.
    pub partial_member: String,
}

/// Recovered `Type::` associated/variant completion target from an editor buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DoubleColonTarget {
    /// Owner type expression range, excluding `::` and trailing generic args.
    pub receiver_range: SourceRange,
    /// Variant or associated member text already typed after `::`.
    pub partial_member: String,
}

/// Recovers a member target at an LSP position with delimiter-balanced scans.
pub fn target_at(doc: &Document, position: Position) -> Option<CompletionTarget> {
    target_at_offset(&doc.text, doc.line_index.offset(position))
}

/// Recovers a completion target from an owned document snapshot.
pub(crate) fn target_at_snapshot(doc: &DocumentSnapshot, position: Position) -> Option<CompletionTarget> {
    target_at_offset(&doc.text, doc.line_index.offset(position))
}

/// Recovers a `Type::` target at a byte offset.
pub(crate) fn double_colon_target_at(text: &str, offset: usize) -> Option<DoubleColonTarget> {
    let end = offset.min(text.len());
    let bytes = text.as_bytes();
    let mut partial_start = end;
    while partial_start > 0 && is_identifier_byte(bytes[partial_start - 1]) {
        partial_start -= 1;
    }
    let colon_end = trim_left(text, partial_start);
    if colon_end < 2 || &bytes[colon_end - 2..colon_end] != b"::" {
        return None;
    }
    let mut receiver_end = trim_left(text, colon_end - 2);
    if receiver_end == 0 {
        return None;
    }
    // Skip trailing generic arguments like `Option<Int>::`
    if bytes[receiver_end - 1] == b'>' {
        let mut depth = 0usize;
        let mut idx = receiver_end - 1;
        loop {
            match bytes[idx] {
                b'>' => depth += 1,
                b'<' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        receiver_end = trim_left(text, idx);
                        break;
                    }
                }
                _ => {}
            }
            if idx == 0 {
                return None;
            }
            idx -= 1;
        }
    }
    if receiver_end == 0 || !is_identifier_byte(bytes[receiver_end - 1]) {
        return None;
    }
    let receiver_start = scan_expression_start(text, receiver_end)?;
    (receiver_start < receiver_end).then_some(DoubleColonTarget {
        receiver_range: SourceRange {
            start: receiver_start,
            end: receiver_end,
        },
        partial_member: text[partial_start..end].to_string(),
    })
}

fn target_at_offset(text: &str, offset: usize) -> Option<CompletionTarget> {
    let end = offset.min(text.len());
    let bytes = text.as_bytes();
    let mut partial_start = end;
    while partial_start > 0 && is_identifier_byte(bytes[partial_start - 1]) {
        partial_start -= 1;
    }
    let dot = trim_left(text, partial_start);
    if dot == 0 || bytes[dot - 1] != b'.' {
        return None;
    }
    let receiver_end = dot - 1;
    let receiver_start = scan_expression_start(text, receiver_end)?;
    (receiver_start < receiver_end).then_some(CompletionTarget {
        receiver_range: SourceRange {
            start: receiver_start,
            end: receiver_end,
        },
        partial_member: text[partial_start..end].to_string(),
    })
}

fn scan_expression_start(text: &str, end: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let end = trim_left(text, end);
    if end == 0 {
        return None;
    }
    let mut start = match bytes[end - 1] {
        b')' | b']' | b'}' => {
            let open = matching_open(bytes, end - 1)?;
            let before = trim_left(text, open);
            if before > 0 && is_identifier_byte(bytes[before - 1]) {
                scan_identifier_start(bytes, before)
            } else {
                open
            }
        }
        byte if is_identifier_byte(byte) => scan_identifier_start(bytes, end),
        b'"' | b'\'' => scan_quoted_start(bytes, end)?,
        _ => return None,
    };
    loop {
        let before = trim_left(text, start);
        if before == 0 || bytes[before - 1] != b'.' {
            return Some(start);
        }
        start = scan_expression_start(text, before - 1)?;
    }
}

fn matching_open(bytes: &[u8], close: usize) -> Option<usize> {
    let (open, close_byte) = match bytes.get(close)? {
        b')' => (b'(', b')'),
        b']' => (b'[', b']'),
        b'}' => (b'{', b'}'),
        _ => return None,
    };
    let mut depth = 0;
    for index in (0..=close).rev() {
        match bytes[index] {
            byte if byte == close_byte => depth += 1,
            byte if byte == open => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn scan_identifier_start(bytes: &[u8], end: usize) -> usize {
    let mut start = end;
    while start > 0 && is_identifier_byte(bytes[start - 1]) {
        start -= 1;
    }
    start
}

fn scan_quoted_start(bytes: &[u8], end: usize) -> Option<usize> {
    let quote = *bytes.get(end - 1)?;
    (0..end - 1)
        .rev()
        .find(|&index| bytes[index] == quote && (index == 0 || bytes[index - 1] != b'\\'))
}

fn trim_left(text: &str, mut offset: usize) -> usize {
    while offset > 0 && text.as_bytes()[offset - 1].is_ascii_whitespace() {
        offset -= 1;
    }
    offset
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn is_operator_selector(selector: &Selector) -> bool {
    match &selector.base {
        SelectorBase::Subscript => true,
        SelectorBase::Named(name) => name.bytes().next().is_some_and(|b| !b.is_ascii_alphabetic() && b != b'_'),
    }
}

/// Builds completion items from one pinned compiler snapshot.
///
/// Receiver completion never reconstructs a source module surface or asks the
/// legacy LSP semantic database to infer a class. Unknown receiver targets
/// therefore produce no fabricated member surface. Non-member completion is
/// deliberately bounded to names visible in the current compiler source shard.
pub(crate) fn compiler_contextual_completions(db: &telos_semantic::SemanticSnapshot, context: CompilerCompletionContext<'_>) -> Vec<CompletionItem> {
    let mut items = if context.type_kind_position {
        compiler_type_kind_completions(db, context.module, context.offset)
    } else if let Some(dc) = double_colon_target_at(context.text, context.offset) {
        compiler_double_colon_completions(db, context.module, context.text, &dc)
    } else if let Some(target) = target_at_offset(context.text, context.offset) {
        let partial_is_operator = target.partial_member.bytes().next().is_some_and(|b| !b.is_ascii_alphabetic() && b != b'_');
        let include_operators = context.show_operators || partial_is_operator;
        let is_module_object = context
            .resolved
            .is_some_and(|r| r.alternatives.len() == 1 && r.alternatives[0].declaration.name.as_ref() == "Module");
        if is_module_object && let Some(target_module) = context.module_receiver {
            compiler_module_completions(db, target_module)
        } else {
            match context.resolved {
                Some(resolved) if resolved.alternatives.len() > 1 => {
                    compiler_union_completions(db, resolved, context.lexical_class, context.privileged, include_operators)
                }
                Some(resolved) if !resolved.alternatives.is_empty() => resolved
                    .alternatives
                    .first()
                    .map(|alternative| {
                        compiler_class_completions_with_options(
                            db,
                            alternative,
                            context.lexical_class,
                            context.privileged,
                            include_operators,
                            context.expected_type,
                            context.snippet_mode,
                            context.client_commands,
                            context.generation,
                        )
                    })
                    .unwrap_or_default(),
                _ => match context.module_receiver {
                    Some(target_module) => compiler_module_completions(db, target_module),
                    None => Vec::new(),
                },
            }
        }
    } else {
        let mut out = compiler_value_completions(db, context.module, context.offset);
        if let Some(site) = crate::signature_help::call_site_at(context.text, context.offset) {
            let label_items = compiler_labeled_arg_completions(db, context.module, &site);
            out.extend(label_items);
        }
        out
    };
    if !context.excluded_modules.is_empty() {
        items.retain(|item| {
            let owner_mod = item.data.as_ref().and_then(|d| d.get("module")).and_then(serde_json::Value::as_str);
            let Some(owner_mod) = owner_mod else {
                return true;
            };
            !is_module_excluded(owner_mod, context.excluded_modules)
        });
    }
    items.sort_by(|left, right| {
        (left.sort_text.as_deref().unwrap_or(&left.label), &left.label).cmp(&(right.sort_text.as_deref().unwrap_or(&right.label), &right.label))
    });
    let mut seen = std::collections::HashSet::new();
    items.retain(|item| seen.insert(item.label.clone()));
    items
}

/// Returns true when `offset` sits immediately after a single `:` that opens a
/// type annotation (`let x: |`, `-> |`) rather than a value argument label.
pub fn is_type_annotation_position(text: &str, offset: usize) -> bool {
    let before = text.get(..offset.min(text.len())).unwrap_or_default();
    let line = before.rsplit('\n').next().unwrap_or_default();
    let trimmed = line.trim_end();
    if trimmed.ends_with("::") || !trimmed.ends_with(':') {
        return false;
    }
    let before_colon = trimmed[..trimmed.len() - 1].trim_end();
    before_colon.starts_with("let ") || before_colon.starts_with("var ") || before_colon.starts_with("const ") || before_colon.contains("->")
}

fn is_module_excluded(module_path: &str, rules: &[String]) -> bool {
    let mut excluded = false;
    for rule in rules {
        if let Some(opt_out) = rule.strip_prefix("--") {
            if !opt_out.is_empty() && module_path.contains(opt_out) {
                excluded = false;
            }
        } else if !rule.is_empty() && module_path.contains(rule.as_str()) {
            excluded = true;
        }
    }
    excluded
}

fn compiler_labeled_arg_completions(
    db: &telos_semantic::SemanticSnapshot,
    module: &telos_modules::ModuleId,
    site: &crate::signature_help::CallSite,
) -> Vec<CompletionItem> {
    let Some(receiver_range) = site.receiver_range else {
        return Vec::new();
    };
    let Some(receiver) = db.editor().resolve_receiver_at(module, receiver_range) else {
        return Vec::new();
    };
    let access = db.editor().access_context_at(module, site.name_range.start);
    let written_labels: Vec<Option<&str>> = site.typed_slots.iter().filter(|s| !s.is_partial_label).map(|s| s.label.as_deref()).collect();
    let used: std::collections::HashSet<&str> = written_labels.iter().filter_map(|l| *l).collect();
    let candidates = db
        .editor()
        .signature_candidates_for_call(module, Some(&receiver), &site.name, &written_labels, &access);
    let mut labels = std::collections::BTreeSet::<String>::new();
    for candidate in candidates {
        if let Some(sig) = db.callable_signatures().get(&candidate.callable) {
            for param in sig.parameters.iter() {
                if let Some(ext) = param.external_label.as_deref() {
                    if !used.contains(ext) {
                        labels.insert(ext.to_string());
                    }
                }
            }
        }
    }
    labels
        .into_iter()
        .map(|label| CompletionItem {
            label: format!("{label}: "),
            kind: Some(CompletionItemKind::PROPERTY),
            sort_text: Some(format!("00_{label}")),
            filter_text: Some(label.clone()),
            insert_text: Some(format!("{label}: $0")),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            detail: Some("argument label".to_string()),
            ..CompletionItem::default()
        })
        .collect()
}

fn resolve_double_colon_owner(
    db: &telos_semantic::SemanticSnapshot,
    module: &telos_modules::ModuleId,
    text: &str,
    range: SourceRange,
) -> Option<telos_semantic::DeclarationId> {
    for probe in [range.start, range.end.saturating_sub(1)] {
        if let Some(telos_semantic::SemanticTargetId::Declaration(decl)) = db.editor().target_at(module, probe) {
            return Some(decl);
        }
    }
    let raw = text.get(range.start..range.end)?.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some(dot) = raw.rfind('.') {
        let mod_range = SourceRange {
            start: range.start,
            end: range.start + dot,
        };
        let type_name = raw[dot + 1..].trim();
        if let Some(target_module) = db.editor().resolve_module_receiver_at(module, mod_range) {
            let candidate = telos_semantic::DeclarationId::new(target_module, type_name.into());
            if db.enum_semantics.enum_info(&candidate).is_some() || db.source_index().declaration_source(&candidate).is_some() {
                return Some(candidate);
            }
        }
    }
    for symbol in db.editor().visible_symbols_at(module, range.start) {
        if symbol.name.as_ref() != raw {
            continue;
        }
        if let Some(decl) = symbol_declaration(db, &symbol.target) {
            return Some(decl);
        }
    }
    telos_semantic::prelude::PreludeTypeMap::shared_canonical_universe().get(raw).cloned()
}

fn compiler_double_colon_completions(
    db: &telos_semantic::SemanticSnapshot,
    module: &telos_modules::ModuleId,
    text: &str,
    dc: &DoubleColonTarget,
) -> Vec<CompletionItem> {
    let Some(owner) = resolve_double_colon_owner(db, module, text, dc.receiver_range) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    let is_same_module = owner.module == *module;
    let is_same_package = owner.module.project == module.project;
    let vis_accessible = |vis: telos_semantic::surface::MemberVisibility| match vis {
        telos_semantic::surface::MemberVisibility::Public => true,
        telos_semantic::surface::MemberVisibility::Package | telos_semantic::surface::MemberVisibility::Internal => is_same_package,
        telos_semantic::surface::MemberVisibility::Module
        | telos_semantic::surface::MemberVisibility::Protected
        | telos_semantic::surface::MemberVisibility::Private => is_same_module,
    };
    if let Some(enum_info) = db.enum_semantics.enum_info(&owner) {
        for variant_id in enum_info.variants.iter() {
            let variant_info = db.enum_semantics.variant_info(variant_id);
            if !is_same_module {
                let Some(info) = variant_info else {
                    continue;
                };
                if !vis_accessible(info.visibility.name) {
                    continue;
                }
            }
            let public_payload = is_same_module || variant_info.is_some_and(|info| vis_accessible(info.visibility.payload));
            let base_name = selector_base_text(&variant_id.selector.base).to_string();
            let (label, insert_text, insert_text_format) = match variant_info {
                Some(info) if info.is_singleton() => (base_name.clone(), base_name.clone(), InsertTextFormat::PLAIN_TEXT),
                Some(info) if public_payload => {
                    let selector = if is_same_module {
                        variant_id.selector.clone()
                    } else {
                        info.projected_selector().unwrap_or_else(|_| variant_id.selector.clone())
                    };
                    let label = selector.encode();
                    let (insert, fmt) = match &info.constructor {
                        Some(ctor) => (variant_snippet(&base_name, ctor), InsertTextFormat::SNIPPET),
                        None => (method_snippet(&label), InsertTextFormat::SNIPPET),
                    };
                    (label, insert, fmt)
                }
                // DATA-DIAG-NO-LEAK: never fall back to raw canonical `variant_id.selector`
                // when payload visibility is restricted; expose only `base_name(...)`.
                Some(_) => (format!("{base_name}(...)"), format!("{base_name}(...)"), InsertTextFormat::PLAIN_TEXT),
                None => {
                    let label = variant_id.selector.encode();
                    (label.clone(), method_snippet(&label), InsertTextFormat::SNIPPET)
                }
            };
            let documentation = db
                .editor()
                .target_documentation(&telos_semantic::SemanticTargetId::Variant(variant_id.clone()))
                .and_then(|doc| doc.summary.as_ref())
                .map(|s| Documentation::String(s.to_string()));
            items.push(CompletionItem {
                label: label.clone(),
                label_details: Some(CompletionItemLabelDetails {
                    detail: Some(format!(" -> {}", owner.name)),
                    description: Some(owner.name.to_string()),
                }),
                kind: Some(CompletionItemKind::ENUM_MEMBER),
                detail: Some(owner.name.to_string()),
                documentation,
                sort_text: Some(format!("00_{label}")),
                filter_text: Some(base_name),
                insert_text: Some(insert_text),
                insert_text_format: Some(insert_text_format),
                ..CompletionItem::default()
            });
        }
    }
    let static_domain = telos_semantic::identity::StaticDomainDeclarationId::Nominal(owner.clone());
    if let Some(catalog) = db.static_case_catalogs.get(&static_domain) {
        for case in catalog.cases.iter() {
            let label = case.id.selector.encode();
            let base_name = selector_base_text(&case.id.selector.base).to_string();
            let (insert_text, insert_text_format) = match case.shape {
                telos_semantic::static_case::StaticCaseShape::Singleton => (base_name.clone(), InsertTextFormat::PLAIN_TEXT),
                _ => (method_snippet(&label), InsertTextFormat::SNIPPET),
            };
            items.push(CompletionItem {
                label: label.clone(),
                label_details: Some(CompletionItemLabelDetails {
                    detail: Some(format!(" :: {}", owner.name)),
                    description: Some(owner.name.to_string()),
                }),
                kind: Some(CompletionItemKind::ENUM_MEMBER),
                detail: Some(owner.name.to_string()),
                sort_text: Some(format!("00_{label}")),
                filter_text: Some(base_name),
                insert_text: Some(insert_text),
                insert_text_format: Some(insert_text_format),
                ..CompletionItem::default()
            });
        }
    }
    items
}

fn variant_snippet(base_name: &str, ctor: &telos_semantic::enum_semantics::VariantConstructorSignature) -> String {
    if ctor.parameters.is_empty() {
        return format!("{base_name}()");
    }
    let slots = ctor
        .parameters
        .iter()
        .enumerate()
        .map(|(index, param)| {
            let number = index + 1;
            let placeholder = if param.local_name.is_empty() || param.local_name.as_ref() == "_" {
                "_"
            } else {
                param.local_name.as_ref()
            };
            match &param.external_label {
                Some(label) => format!("{label}: ${{{number}:{placeholder}}}"),
                None => format!("${{{number}:{placeholder}}}"),
            }
        })
        .collect::<Vec<_>>();
    format!("{base_name}({})", slots.join(", "))
}

fn compiler_module_completions(db: &telos_semantic::SemanticSnapshot, target_module: &telos_modules::ModuleId) -> Vec<CompletionItem> {
    let presenter = telos_semantic::TypePresenter::new(&db.store);
    let module_desc = target_module.path.to_string();
    let mut items = Vec::new();
    if let Some(table) = db.module_function_tables.get(target_module) {
        for (selector, route) in table.iter() {
            match &route.target {
                telos_semantic::module_functions::ModuleBehaviorTarget::Callable(callable) => {
                    let label = selector.encode();
                    let signature = db.callable_signatures.get(callable);
                    let (kind, insert_text, insert_text_format) = match selector.kind {
                        SelectorKind::Getter => (CompletionItemKind::PROPERTY, label.clone(), InsertTextFormat::PLAIN_TEXT),
                        _ => (
                            CompletionItemKind::FUNCTION,
                            method_snippet_from_signature(selector, signature),
                            InsertTextFormat::SNIPPET,
                        ),
                    };
                    let documentation = db
                        .editor()
                        .callable_documentation(callable)
                        .and_then(|doc| doc.summary.as_ref())
                        .map(|s| Documentation::String(s.to_string()));
                    let deprecated = db.deprecations.callable(callable).is_some();
                    let tags = deprecated.then(|| vec![CompletionItemTag::DEPRECATED]);
                    let tier = if deprecated { "90" } else { "20" };
                    let detail_suffix = format_callable_detail(signature, &presenter, route.arm_count as usize);
                    items.push(CompletionItem {
                        label: label.clone(),
                        label_details: Some(CompletionItemLabelDetails {
                            detail: detail_suffix,
                            description: Some(module_desc.clone()),
                        }),
                        kind: Some(kind),
                        detail: Some(module_desc.clone()),
                        documentation,
                        tags,
                        sort_text: Some(format!("{tier}_{label}")),
                        insert_text: Some(insert_text),
                        insert_text_format: Some(insert_text_format),
                        ..CompletionItem::default()
                    });
                }
                telos_semantic::module_functions::ModuleBehaviorTarget::DeclarationGetter { declaration, .. } => {
                    let label = declaration.name.to_string();
                    let kind = declaration_completion_kind(db, declaration);
                    let documentation = db
                        .editor()
                        .target_documentation(&telos_semantic::SemanticTargetId::Declaration(declaration.clone()))
                        .and_then(|doc| doc.summary.as_ref())
                        .map(|s| Documentation::String(s.to_string()));
                    let deprecated = db.deprecations.declaration(declaration).is_some();
                    let tags = deprecated.then(|| vec![CompletionItemTag::DEPRECATED]);
                    let tier = if deprecated { "90" } else { "15" };
                    items.push(CompletionItem {
                        label: label.clone(),
                        label_details: Some(CompletionItemLabelDetails {
                            detail: None,
                            description: Some(module_desc.clone()),
                        }),
                        kind: Some(kind),
                        detail: Some(module_desc.clone()),
                        documentation,
                        tags,
                        sort_text: Some(format!("{tier}_{label}")),
                        insert_text: Some(label),
                        insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                        ..CompletionItem::default()
                    });
                }
                telos_semantic::module_functions::ModuleBehaviorTarget::BindingGetter { symbol } => {
                    let label = symbol.name.to_string();
                    items.push(CompletionItem {
                        label: label.clone(),
                        label_details: Some(CompletionItemLabelDetails {
                            detail: None,
                            description: Some(module_desc.clone()),
                        }),
                        kind: Some(CompletionItemKind::VARIABLE),
                        detail: Some(module_desc.clone()),
                        sort_text: Some(format!("10_{label}")),
                        insert_text: Some(label),
                        insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                        ..CompletionItem::default()
                    });
                }
                telos_semantic::module_functions::ModuleBehaviorTarget::StaticConstantGetter { id } => {
                    let label = id.name().to_string();
                    items.push(CompletionItem {
                        label: label.clone(),
                        label_details: Some(CompletionItemLabelDetails {
                            detail: None,
                            description: Some(module_desc.clone()),
                        }),
                        kind: Some(CompletionItemKind::CONSTANT),
                        detail: Some(module_desc.clone()),
                        sort_text: Some(format!("10_{label}")),
                        insert_text: Some(label),
                        insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                        ..CompletionItem::default()
                    });
                }
                telos_semantic::module_functions::ModuleBehaviorTarget::BindingSetter { .. } => {}
            }
        }
    } else if let Some(mod_index) = db.source_index().module(target_module) {
        for declaration in mod_index.structure.declaration_sources.keys() {
            let label = declaration.name.to_string();
            let kind = declaration_completion_kind(db, declaration);
            let deprecated = db.deprecations.declaration(declaration).is_some();
            let tags = deprecated.then(|| vec![CompletionItemTag::DEPRECATED]);
            let tier = if deprecated { "90" } else { "15" };
            items.push(CompletionItem {
                label: label.clone(),
                label_details: Some(CompletionItemLabelDetails {
                    detail: None,
                    description: Some(module_desc.clone()),
                }),
                kind: Some(kind),
                detail: Some(module_desc.clone()),
                tags,
                sort_text: Some(format!("{tier}_{label}")),
                insert_text: Some(label),
                insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                ..CompletionItem::default()
            });
        }
    }
    items
}

fn compiler_type_kind_completions(db: &telos_semantic::SemanticSnapshot, module: &telos_modules::ModuleId, offset: usize) -> Vec<CompletionItem> {
    let visible = db.editor().visible_symbols_at(module, offset);
    visible
        .into_iter()
        .filter(|symbol| is_type_data_symbol(db, symbol))
        .map(|symbol| {
            let documentation = db
                .editor()
                .target_documentation(&symbol.target)
                .and_then(|doc| doc.summary.as_ref())
                .map(|s| Documentation::String(s.to_string()));
            let tags = is_deprecated_target(db, &symbol.target).then(|| vec![CompletionItemTag::DEPRECATED]);
            CompletionItem {
                label: symbol.name.to_string(),
                kind: Some(CompletionItemKind::TYPE_PARAMETER),
                insert_text: Some(symbol.name.to_string()),
                insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                documentation,
                tags,
                ..CompletionItem::default()
            }
        })
        .collect()
}

fn compiler_value_completions(db: &telos_semantic::SemanticSnapshot, module: &telos_modules::ModuleId, offset: usize) -> Vec<CompletionItem> {
    db.editor()
        .visible_symbols_at(module, offset)
        .into_iter()
        .filter(|symbol| !is_type_data_symbol(db, symbol))
        .map(|symbol| {
            let documentation = db
                .editor()
                .target_documentation(&symbol.target)
                .and_then(|doc| doc.summary.as_ref())
                .map(|s| Documentation::String(s.to_string()));
            let deprecated = is_deprecated_target(db, &symbol.target);
            let tags = deprecated.then(|| vec![CompletionItemTag::DEPRECATED]);
            let kind = visible_symbol_completion_kind(db, &symbol.target);
            let sort_text = deprecated.then(|| format!("90_{}", symbol.name));
            CompletionItem {
                label: symbol.name.to_string(),
                kind: Some(kind),
                insert_text: Some(symbol.name.to_string()),
                insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                documentation,
                tags,
                sort_text,
                ..CompletionItem::default()
            }
        })
        .collect()
}

fn declaration_completion_kind(db: &telos_semantic::SemanticSnapshot, decl: &telos_semantic::DeclarationId) -> CompletionItemKind {
    match db.source_index().declaration_source(decl).map(|s| s.kind) {
        Some(telos_semantic::source_index::SourceDeclarationKind::Class) => CompletionItemKind::CLASS,
        Some(telos_semantic::source_index::SourceDeclarationKind::Data) => CompletionItemKind::STRUCT,
        Some(telos_semantic::source_index::SourceDeclarationKind::Trait) => CompletionItemKind::INTERFACE,
        Some(
            telos_semantic::source_index::SourceDeclarationKind::TypeAlias
            | telos_semantic::source_index::SourceDeclarationKind::TypeData
            | telos_semantic::source_index::SourceDeclarationKind::IntrinsicType,
        ) => CompletionItemKind::TYPE_PARAMETER,
        None => CompletionItemKind::CLASS,
    }
}

fn visible_symbol_completion_kind(db: &telos_semantic::SemanticSnapshot, target: &telos_semantic::SemanticTargetId) -> CompletionItemKind {
    match target {
        telos_semantic::SemanticTargetId::Declaration(decl) => declaration_completion_kind(db, decl),
        telos_semantic::SemanticTargetId::Callable(_) => CompletionItemKind::FUNCTION,
        telos_semantic::SemanticTargetId::Module(_) => CompletionItemKind::MODULE,
        telos_semantic::SemanticTargetId::Variant(_) => CompletionItemKind::ENUM_MEMBER,
        telos_semantic::SemanticTargetId::Field(_) | telos_semantic::SemanticTargetId::DataComponent(_) => CompletionItemKind::FIELD,
        telos_semantic::SemanticTargetId::Binding(site) => {
            if let Some(mod_index) = db.source_index().module_for_site(site) {
                if let Some(origin) = mod_index.structure.import_origin(site) {
                    return match &origin.remote_target {
                        telos_semantic::SemanticTargetId::Declaration(decl) => declaration_completion_kind(db, decl),
                        telos_semantic::SemanticTargetId::Callable(_) => CompletionItemKind::FUNCTION,
                        telos_semantic::SemanticTargetId::Module(_) => CompletionItemKind::MODULE,
                        _ => CompletionItemKind::VARIABLE,
                    };
                }
                if let Some(info) = mod_index.structure.bindings.get(site) {
                    return match info.kind {
                        telos_semantic::SourceBindingKind::TopLevelConst | telos_semantic::SourceBindingKind::LocalConst => CompletionItemKind::CONSTANT,
                        _ => CompletionItemKind::VARIABLE,
                    };
                }
            }
            CompletionItemKind::VARIABLE
        }
        _ => CompletionItemKind::VARIABLE,
    }
}

fn is_deprecated_target(db: &telos_semantic::SemanticSnapshot, target: &telos_semantic::SemanticTargetId) -> bool {
    match target {
        telos_semantic::SemanticTargetId::Declaration(decl) => db.deprecations.declaration(decl).is_some(),
        telos_semantic::SemanticTargetId::Callable(callable) => db.deprecations.callable(callable).is_some(),
        telos_semantic::SemanticTargetId::Field(field) => db.deprecations.field(field).is_some(),
        telos_semantic::SemanticTargetId::DataComponent(component) => db.deprecations.data_component(component).is_some(),
        _ => false,
    }
}

fn symbol_declaration(db: &telos_semantic::SemanticSnapshot, target: &telos_semantic::SemanticTargetId) -> Option<telos_semantic::DeclarationId> {
    match target {
        telos_semantic::SemanticTargetId::Declaration(declaration) => Some(declaration.clone()),
        telos_semantic::SemanticTargetId::Binding(site) => db
            .source_index()
            .module_for_site(site)
            .and_then(|module| module.structure.import_origin(site))
            .and_then(|origin| match &origin.remote_target {
                telos_semantic::SemanticTargetId::Declaration(declaration) => Some(declaration.clone()),
                telos_semantic::SemanticTargetId::ModuleBinding(symbol) => Some(telos_semantic::DeclarationId::new(symbol.module.clone(), symbol.name.clone())),
                _ => None,
            }),
        _ => None,
    }
}

fn is_type_data_symbol(db: &telos_semantic::SemanticSnapshot, symbol: &telos_semantic::VisibleSymbol) -> bool {
    let Some(declaration) = symbol_declaration(db, &symbol.target) else {
        return false;
    };
    let Some(source) = db.source_index().declaration_source(&declaration) else {
        return false;
    };
    source.kind == telos_semantic::source_index::SourceDeclarationKind::TypeData
}

/// Detects an AST-authored generic kind position so completion can stay in the
/// type-level namespace rather than mixing in runtime lexical values.
#[allow(deprecated)]
pub(crate) fn is_generic_kind_position(program: &Program, offset: usize) -> bool {
    fn parameters_match(parameters: &[GenericParameterSyntax], offset: usize) -> bool {
        parameters.iter().filter_map(|parameter| parameter.kind.as_ref()).any(|kind| {
            let range = kind.range();
            range.start <= offset && offset <= range.end
        })
    }

    fn behavior_matches(behavior: &telos_ast::ast::BehaviorMember, offset: usize) -> bool {
        match behavior {
            telos_ast::ast::BehaviorMember::Method(method) => parameters_match(&method.generic_parameters, offset),
            telos_ast::ast::BehaviorMember::Getter(getter) => parameters_match(&getter.generic_parameters, offset),
            telos_ast::ast::BehaviorMember::Setter(setter) => parameters_match(&setter.generic_parameters, offset),
            telos_ast::ast::BehaviorMember::Index(index) => parameters_match(&index.generic_parameters, offset),
        }
    }

    program.statements.iter().any(|statement| match statement {
        Statement::Class(class) => {
            parameters_match(&class.generic_parameters, offset)
                || class.members.iter().any(|member| match member {
                    telos_ast::ast::ClassMember::Method(method) => parameters_match(&method.generic_parameters, offset),
                    telos_ast::ast::ClassMember::Initializer(initializer) => parameters_match(&initializer.generic_parameters, offset),
                    telos_ast::ast::ClassMember::Index(index) => parameters_match(&index.generic_parameters, offset),
                    _ => false,
                })
        }
        Statement::Function(function) => parameters_match(function.behavior.generic_parameters(), offset),
        Statement::Data(data) => {
            parameters_match(&data.generic_parameters, offset)
                || data
                    .cases()
                    .unwrap_or_default()
                    .iter()
                    .any(|case| parameters_match(&case.generic_parameters, offset))
        }
        Statement::Trait(trait_def) => {
            parameters_match(&trait_def.generic_parameters, offset)
                || trait_def
                    .members
                    .iter()
                    .any(|member| member.behavior().is_some_and(|behavior| behavior_matches(behavior, offset)))
        }
        Statement::TypeAlias(alias) | Statement::TypeDefinition(alias) => parameters_match(&alias.generic_parameters(), offset),
        Statement::Impl(impl_def) => {
            parameters_match(&impl_def.generic_parameters, offset)
                || impl_def.members.iter().any(|member| match member {
                    telos_ast::ast::ImplMember::Behavior(behavior) => behavior_matches(behavior, offset),
                    _ => false,
                })
        }
        _ => false,
    })
}

fn compiler_union_completions(
    db: &telos_semantic::SemanticSnapshot,
    resolved: &telos_semantic::ResolvedReceiver,
    lexical_class: Option<&telos_semantic::DeclarationId>,
    privileged: bool,
    include_operators: bool,
) -> Vec<CompletionItem> {
    let mut by_label = std::collections::BTreeMap::<String, (CompletionItem, usize)>::new();
    for alternative in resolved.alternatives.iter() {
        for item in compiler_class_completions(db, alternative, lexical_class, privileged, include_operators) {
            by_label
                .entry(item.label.clone())
                .and_modify(|(_, coverage)| *coverage += 1)
                .or_insert((item, 1));
        }
    }
    let total = resolved.alternatives.len();
    by_label
        .into_values()
        .map(|(mut item, coverage)| {
            let owner = item.detail.take().unwrap_or_else(|| "semantic receiver".to_string());
            let base_sort = item.sort_text.unwrap_or_else(|| item.label.clone());
            item.detail = Some(format!("{owner} — available on {coverage}/{total} candidates"));
            item.sort_text = Some(format!("{:02}_{base_sort}", total.saturating_sub(coverage)));
            item
        })
        .collect()
}

fn member_tier(
    receiver_owner: &telos_semantic::DeclarationId,
    member_owner: &telos_semantic::DeclarationId,
    is_field_or_getter: bool,
    is_operator: bool,
    is_deprecated: bool,
) -> &'static str {
    if is_deprecated {
        "90"
    } else if is_operator {
        "50"
    } else if matches!(member_owner.name.as_ref(), "Object" | "Any") && !matches!(receiver_owner.name.as_ref(), "Object" | "Any") {
        "40"
    } else if member_owner != receiver_owner {
        "30"
    } else if is_field_or_getter {
        "10"
    } else {
        "20"
    }
}

fn format_callable_detail(
    signature: Option<&telos_semantic::CallableSemanticSignature>,
    presenter: &telos_semantic::TypePresenter<'_>,
    route_count: usize,
) -> Option<String> {
    let ret = signature.and_then(|sig| match presenter.present_knowledge(&sig.published_return_knowledge()) {
        telos_semantic::FormalPresentation::Known(text) => Some(text),
        telos_semantic::FormalPresentation::Dynamic => Some("Dynamic".to_string()),
        _ => None,
    });
    match (ret, route_count > 1) {
        (Some(ret), true) => Some(format!(" -> {ret} ({route_count} routes)")),
        (Some(ret), false) => Some(format!(" -> {ret}")),
        (None, true) => Some(format!(" ({route_count} routes)")),
        (None, false) => None,
    }
}

fn compiler_class_completions(
    db: &telos_semantic::SemanticSnapshot,
    alternative: &telos_semantic::ReceiverAlternative,
    lexical_class: Option<&telos_semantic::DeclarationId>,
    privileged: bool,
    include_operators: bool,
) -> Vec<CompletionItem> {
    compiler_class_completions_with_options(
        db,
        alternative,
        lexical_class,
        privileged,
        include_operators,
        None,
        CallableSnippetMode::FillArguments,
        &[],
        db.generation,
    )
}

#[allow(clippy::too_many_arguments)]
fn compiler_class_completions_with_options(
    db: &telos_semantic::SemanticSnapshot,
    alternative: &telos_semantic::ReceiverAlternative,
    lexical_class: Option<&telos_semantic::DeclarationId>,
    _privileged: bool,
    include_operators: bool,
    expected_type: Option<telos_semantic::TypeId>,
    snippet_mode: CallableSnippetMode,
    client_commands: &[String],
    generation: u64,
) -> Vec<CompletionItem> {
    let allow_param_hints = client_commands.iter().any(|c| c == "editor.action.triggerParameterHints");
    let receiver = telos_semantic::ResolvedReceiver {
        alternatives: std::sync::Arc::from([telos_semantic::ReceiverAlternative {
            declaration: alternative.declaration.clone(),
            mode: alternative.mode,
            receiver_type: alternative.receiver_type,
        }]),
    };
    let access = telos_semantic::AccessContext::new(lexical_class.cloned(), None);
    let presenter = telos_semantic::TypePresenter::new(&db.store);
    let mut items = Vec::new();
    let mut callable_counts = std::collections::BTreeMap::<String, usize>::new();
    let members = db.editor().members_for_receiver(&receiver, &access);
    for member in &members {
        if let telos_semantic::EditorMemberTarget::Callable(callable) = &member.target {
            *callable_counts.entry(callable.selector.encode()).or_insert(0) += 1;
        }
    }
    for member in members {
        match member.target {
            telos_semantic::EditorMemberTarget::Field(field) => {
                let documentation = db
                    .editor()
                    .field_documentation(&field)
                    .and_then(|doc| doc.summary.as_ref())
                    .map(|s| Documentation::String(s.to_string()));
                let deprecated = db.deprecations.field(&field).is_some();
                let tags = deprecated.then(|| vec![CompletionItemTag::DEPRECATED]);
                let tier = member_tier(&alternative.declaration, &member.owner, true, false, deprecated);
                let label = field.name.to_string();
                let ty_detail = db
                    .field_signatures
                    .get(&field)
                    .and_then(|sig| sig.declared_type.canonical_type())
                    .map(|ty| format!(": {}", presenter.present_type(ty)));
                items.push(CompletionItem {
                    label: label.clone(),
                    label_details: Some(CompletionItemLabelDetails {
                        detail: ty_detail,
                        description: Some(member.owner.name.to_string()),
                    }),
                    kind: Some(CompletionItemKind::FIELD),
                    insert_text: Some(label.clone()),
                    insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                    detail: Some(member.owner.name.to_string()),
                    documentation,
                    tags,
                    sort_text: Some(format!("{tier}_{label}")),
                    ..CompletionItem::default()
                });
            }
            telos_semantic::EditorMemberTarget::DataComponent(component) => {
                let Some(info) = db.data_semantics.get(&component.owner) else {
                    continue;
                };
                let Some(component) = info.components.iter().find(|candidate| candidate.id == component) else {
                    continue;
                };
                let label = component.external_label.as_deref().unwrap_or(component.local_name.as_ref()).to_string();
                let documentation = db
                    .editor()
                    .documentation(&telos_semantic::documentation::DocumentationOwnerId::DataComponent(component.id.clone()))
                    .and_then(|doc| doc.summary.as_ref())
                    .map(|s| Documentation::String(s.to_string()));
                let deprecated = db.deprecations.data_component(&component.id).is_some();
                let tags = deprecated.then(|| vec![CompletionItemTag::DEPRECATED]);
                let tier = member_tier(&alternative.declaration, &member.owner, true, false, deprecated);
                let ty_detail = component.declared_type.canonical_type().map(|ty| format!(": {}", presenter.present_type(ty)));
                items.push(CompletionItem {
                    label: label.clone(),
                    label_details: Some(CompletionItemLabelDetails {
                        detail: ty_detail,
                        description: Some(member.owner.name.to_string()),
                    }),
                    kind: Some(CompletionItemKind::FIELD),
                    insert_text: Some(label.clone()),
                    insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                    detail: Some(member.owner.name.to_string()),
                    documentation,
                    tags,
                    sort_text: Some(format!("{tier}_{label}")),
                    ..CompletionItem::default()
                });
            }
            telos_semantic::EditorMemberTarget::Callable(callable) => {
                let is_op = is_operator_selector(&callable.selector);
                if is_op && !include_operators {
                    continue;
                }
                let label = callable.selector.encode();
                let signature = db.callable_signatures.get(&callable);
                let (kind, insert_text, insert_text_format) = match (callable.selector.kind, snippet_mode) {
                    (SelectorKind::Getter, _) => (CompletionItemKind::PROPERTY, label.clone(), InsertTextFormat::PLAIN_TEXT),
                    (SelectorKind::Setter, CallableSnippetMode::None) => (CompletionItemKind::PROPERTY, label.clone(), InsertTextFormat::PLAIN_TEXT),
                    (SelectorKind::Setter, CallableSnippetMode::AddParenthesis) => (
                        CompletionItemKind::PROPERTY,
                        format!("{}=($0)", selector_base_text(&callable.selector.base)),
                        InsertTextFormat::SNIPPET,
                    ),
                    (SelectorKind::Setter, CallableSnippetMode::FillArguments) => {
                        (CompletionItemKind::PROPERTY, setter_snippet(&callable.selector), InsertTextFormat::SNIPPET)
                    }
                    (SelectorKind::Method | SelectorKind::SubscriptGet | SelectorKind::SubscriptSet, CallableSnippetMode::None) => (
                        CompletionItemKind::METHOD,
                        selector_base_text(&callable.selector.base).to_string(),
                        InsertTextFormat::PLAIN_TEXT,
                    ),
                    (SelectorKind::Method | SelectorKind::SubscriptGet | SelectorKind::SubscriptSet, CallableSnippetMode::AddParenthesis) => {
                        let base = selector_base_text(&callable.selector.base);
                        let snippet = if signature.is_some_and(|s| s.parameters.is_empty()) {
                            format!("{base}()")
                        } else {
                            format!("{base}($0)")
                        };
                        (CompletionItemKind::METHOD, snippet, InsertTextFormat::SNIPPET)
                    }
                    (SelectorKind::Method | SelectorKind::SubscriptGet | SelectorKind::SubscriptSet, CallableSnippetMode::FillArguments) => (
                        CompletionItemKind::METHOD,
                        method_snippet_from_signature(&callable.selector, signature),
                        InsertTextFormat::SNIPPET,
                    ),
                };
                let documentation = db
                    .editor()
                    .callable_documentation(&callable)
                    .and_then(|doc| doc.summary.as_ref())
                    .map(|s| Documentation::String(s.to_string()));
                let deprecated = db.deprecations.callable(&callable).is_some();
                let tags = deprecated.then(|| vec![CompletionItemTag::DEPRECATED]);
                let is_getter = callable.selector.kind == SelectorKind::Getter;
                let matches_expected = expected_type.is_some()
                    && is_getter
                    && member.owner == alternative.declaration
                    && signature.and_then(|s| s.declared_return.canonical_type()) == expected_type;
                let tier = if matches_expected && !deprecated {
                    "05"
                } else {
                    member_tier(&alternative.declaration, &member.owner, is_getter, is_op, deprecated)
                };
                let route_count = callable_counts.get(&label).copied().unwrap_or(1);
                let detail_suffix = format_callable_detail(signature, &presenter, route_count);
                let command = (allow_param_hints && insert_text.contains('(') && insert_text.contains('$')).then(|| tower_lsp::lsp_types::Command {
                    title: "Trigger Parameter Hints".to_string(),
                    command: "editor.action.triggerParameterHints".to_string(),
                    arguments: None,
                });
                let resolve_data = serde_json::to_value(CompletionResolveData {
                    v: 1,
                    generation,
                    module: member.owner.module.path.to_string(),
                    symbol: label.clone(),
                    owner: Some(member.owner.name.to_string()),
                    kind: "callable".to_string(),
                })
                .ok();
                items.push(CompletionItem {
                    label: label.clone(),
                    label_details: Some(CompletionItemLabelDetails {
                        detail: detail_suffix,
                        description: Some(member.owner.name.to_string()),
                    }),
                    kind: Some(kind),
                    insert_text: Some(insert_text),
                    insert_text_format: Some(insert_text_format),
                    detail: Some(member.owner.name.to_string()),
                    documentation,
                    tags,
                    sort_text: Some(format!("{tier}_{label}")),
                    command,
                    data: resolve_data,
                    ..CompletionItem::default()
                });
            }
        }
    }
    items.sort_by(|left, right| {
        (left.sort_text.as_deref().unwrap_or(&left.label), &left.label).cmp(&(right.sort_text.as_deref().unwrap_or(&right.label), &right.label))
    });
    let mut seen = std::collections::HashSet::new();
    items.retain(|item| seen.insert(item.label.clone()));
    items
}

/// Returns syntax-only names while the pinned compiler publication is stale or
/// has not mapped the document yet. This deliberately never infers a receiver
/// class or reconstructs a member surface.
pub(crate) fn syntax_visible_completions(program: &Program, text: &str, offset: usize) -> Vec<CompletionItem> {
    if target_at_offset(text, offset).is_some() || double_colon_target_at(text, offset).is_some() {
        return Vec::new();
    }

    let mut names = Vec::new();
    for dependency in &program.preamble.dependencies {
        match dependency {
            telos_ast::ast::DependencyDecl::Import(import) => match import {
                telos_ast::ast::ImportDecl::Module(import) => {
                    if let Some(alias) = &import.alias {
                        names.push(alias.name.clone());
                    } else if let Some(segment) = import.path.segments.last() {
                        names.push(segment.name.clone());
                    }
                }
                telos_ast::ast::ImportDecl::Selective(import) => {
                    names.extend(
                        import
                            .items
                            .iter()
                            .map(|item| item.alias.as_ref().map_or_else(|| item.name.clone(), |alias| alias.name.clone())),
                    );
                }
            },
            telos_ast::ast::DependencyDecl::ReExport(reexport) => {
                names.extend(reexport.items.iter().map(|item| item.local_or_remote_name.clone()));
            }
            telos_ast::ast::DependencyDecl::Expose(_) => {}
        }
    }
    for statement in &program.statements {
        match statement {
            Statement::Class(class) => names.push(class.name.clone()),
            Statement::Let(binding) if binding.range.start < offset => collect_pattern_names(&binding.pattern, &mut names),
            Statement::For(for_statement) if for_statement.range.contains(offset) => {
                for lane in &for_statement.lanes {
                    collect_pattern_names(&lane.pattern, &mut names);
                    if let Some(index) = &lane.index {
                        names.push(index.name.clone());
                    }
                }
            }
            _ => {}
        }
    }
    names.sort();
    names.dedup();
    names
        .into_iter()
        .map(|name| CompletionItem {
            label: name.clone(),
            kind: Some(CompletionItemKind::VARIABLE),
            insert_text: Some(name),
            insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
            ..CompletionItem::default()
        })
        .collect()
}

fn collect_pattern_names(pattern: &Pattern, out: &mut Vec<String>) {
    match pattern {
        Pattern::Name { name, .. } => out.push(name.clone()),
        Pattern::TypeTest { inner, .. } => collect_pattern_names(inner, out),
        Pattern::QualifiedProduct { shape, .. } => collect_pattern_names(shape, out),
        Pattern::Tuple {
            positionals,
            positional_rest,
            labeled,
            labeled_rest,
            complete_rest,
            ..
        } => {
            positionals.iter().for_each(|pattern| collect_pattern_names(pattern, out));
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = positional_rest {
                collect_pattern_names(pattern, out);
            }
            labeled.iter().for_each(|entry| collect_pattern_names(&entry.pattern, out));
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = labeled_rest {
                collect_pattern_names(pattern, out);
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = complete_rest {
                collect_pattern_names(pattern, out);
            }
        }
        Pattern::List { elements, rest, .. } => {
            elements.iter().for_each(|element| collect_pattern_names(element, out));
            if let Some(telos_ast::ast::SequencePatternRest::Capture { pattern, .. }) = rest {
                collect_pattern_names(pattern, out);
            }
        }
        Pattern::Variant(variant_pat) => match &variant_pat.mode {
            telos_ast::ast::VariantPatternMode::ExactCall { arguments } => {
                arguments.iter().for_each(|arg| collect_pattern_names(&arg.pattern, out));
            }
            telos_ast::ast::VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                prefix.iter().for_each(|arg| collect_pattern_names(&arg.pattern, out));
                suffix.iter().for_each(|arg| collect_pattern_names(&arg.pattern, out));
            }
            _ => {}
        },
        Pattern::Or { alternatives, .. } => alternatives.iter().for_each(|pat| collect_pattern_names(pat, out)),
        Pattern::Wildcard { .. }
        | Pattern::Char { .. }
        | Pattern::Bool { .. }
        | Pattern::Int { .. }
        | Pattern::String { .. }
        | Pattern::Symbol { .. }
        | Pattern::Selector { .. }
        | Pattern::Range { .. } => {}
        Pattern::Record { entries, rest, .. } => {
            entries.iter().for_each(|entry| collect_pattern_names(&entry.pattern, out));
            if let Some(telos_ast::ast::RecordPatternRest::Capture { pattern, .. }) = rest {
                collect_pattern_names(pattern, out);
            }
        }
        Pattern::Map { entries, .. } => entries.iter().for_each(|entry| collect_pattern_names(&entry.pattern, out)),
    }
}

fn selector_base_text(base: &telos_common::selector::SelectorBase) -> &str {
    match base {
        telos_common::selector::SelectorBase::Named(name) => name.as_str(),
        telos_common::selector::SelectorBase::Subscript => "[]",
    }
}

fn method_snippet_from_signature(selector: &Selector, signature: Option<&telos_semantic::CallableSemanticSignature>) -> String {
    let Some(sig) = signature else {
        return method_snippet(&selector.encode());
    };
    let name = selector_base_text(&selector.base);
    if sig.parameters.is_empty() {
        return format!("{name}()");
    }
    let slots = sig
        .parameters
        .iter()
        .enumerate()
        .map(|(index, param)| {
            let number = index + 1;
            let placeholder = if param.local_name.is_empty() || param.local_name.as_ref() == "_" {
                "_"
            } else {
                param.local_name.as_ref()
            };
            match &param.external_label {
                Some(label) => format!("{label}: ${{{number}:{placeholder}}}"),
                None => format!("${{{number}:{placeholder}}}"),
            }
        })
        .collect::<Vec<_>>();
    format!("{name}({})", slots.join(", "))
}

fn method_snippet(selector: &str) -> String {
    let Some(open) = selector.find('(') else { return selector.to_string() };
    let name = &selector[..open];
    let inner = selector[open + 1..].strip_suffix(')').unwrap_or(&selector[open + 1..]);
    if inner.is_empty() {
        return format!("{name}()");
    }
    let slots = inner
        .split(',')
        .enumerate()
        .map(|(index, slot)| {
            let number = index + 1;
            if slot == "_" {
                format!("${{{number}:_}}")
            } else {
                format!("{slot}: ${{{number}:_}}")
            }
        })
        .collect::<Vec<_>>();
    format!("{name}({})", slots.join(", "))
}

fn setter_snippet(selector: &Selector) -> String {
    match &selector.base {
        SelectorBase::Named(name) => format!("{name} = ${{1:value}}"),
        SelectorBase::Subscript => selector.encode(),
    }
}

pub(crate) fn cli_attributes(line: &str) -> Option<Vec<CompletionItem>> {
    Some(
        telos_cli_tooling::lsp::attribute_completions(line)?
            .map(|name| CompletionItem {
                label: name.to_owned(),
                kind: Some(CompletionItemKind::PROPERTY),
                detail: Some("CLI attribute".into()),
                ..Default::default()
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_recovery_handles_chained_and_balanced_receivers() {
        for (source, receiver) in [("p.", "p"), ("factory.make().", "factory.make()"), ("users[0].", "users[0]")] {
            let target = target_at_offset(source, source.len()).unwrap();
            assert_eq!(&source[target.receiver_range.start..target.receiver_range.end], receiver);
        }
    }

    #[test]
    fn double_colon_target_recovery_handles_plain_generic_and_qualified_owners() {
        for (source, owner, partial) in [
            ("Option::", "Option", ""),
            ("Result::Ok", "Result", "Ok"),
            ("Option<Int>::So", "Option", "So"),
            ("mod.Color::Re", "mod.Color", "Re"),
        ] {
            let target = double_colon_target_at(source, source.len()).expect("double colon target");
            assert_eq!(&source[target.receiver_range.start..target.receiver_range.end], owner);
            assert_eq!(target.partial_member, partial);
        }
    }

    #[test]
    fn collects_bindings_from_type_tests_and_qualified_products() {
        use telos_ast::ast::Expr;

        let program = telos_ast::parse_source("match subject { geometry.Pair<Int>(left, right is Int) => left }", 0).expect("qualified product pattern");
        let Statement::Expr {
            expr: Expr::Match(expression), ..
        } = &program.statements[0]
        else {
            panic!("expected match expression");
        };
        let mut names = Vec::new();
        collect_pattern_names(&expression.arms[0].pattern, &mut names);
        assert_eq!(names, ["left", "right"]);
    }

    #[test]
    fn snippets_preserve_selector_shape() {
        assert_eq!(method_snippet("move(_,to,duration)"), "move(${1:_}, to: ${2:_}, duration: ${3:_})");
        assert_eq!(setter_snippet(&Selector::setter("x").unwrap()), "x = ${1:value}");
    }
}
