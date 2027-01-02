//! LSP code actions and quick fixes backed by canonical compiler diagnostics
//! and targeted source assists.

use std::collections::HashMap;

use telos_common::range::SourceRange;
use telos_semantic::documentation::DocDiagnosticCode;
use telos_semantic::{DiagnosticCode, SemanticSnapshot, TypePresenter};
use tower_lsp::lsp_types::{CodeAction, CodeActionKind, CodeActionOrCommand, Range, TextEdit, Url, WorkspaceEdit};

use crate::line_index::LineIndex;
use crate::request_context::{RequestContext, SourceMatch};

/// Computes all code actions overlapping `range` for the pinned request.
pub fn code_actions_for_request(request: &RequestContext, uri: &Url, range: Range) -> Vec<CodeActionOrCommand> {
    if !matches!(request.source_match, SourceMatch::Exact) {
        return Vec::new();
    }
    let Some(compiler) = request.compiler.as_deref() else {
        return Vec::new();
    };
    let Some(module) = request.compiler_module() else {
        return Vec::new();
    };

    let req_start = request.document.line_index.offset(range.start);
    let req_end = request.document.line_index.offset(range.end);
    let req_range = SourceRange::new(req_start, req_end.max(req_start));
    let mut actions = Vec::new();

    // Phase 1: compiler diagnostic fixes & guidance.
    if let Some(diags) = compiler.diagnostics.get(module) {
        for diag in diags.iter() {
            if !ranges_overlap(diag.primary_range, req_range) {
                continue;
            }
            let single_fix = diag.fixes.iter().filter(|f| f.replacement.is_some()).count() == 1;
            for fix in &diag.fixes {
                if let Some((fix_range, replacement)) = &fix.replacement {
                    let edit = single_file_edit(uri, &request.document.line_index, *fix_range, replacement.clone());
                    actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                        title: fix.message.clone(),
                        kind: Some(CodeActionKind::QUICKFIX),
                        edit: Some(edit),
                        is_preferred: Some(single_fix),
                        ..CodeAction::default()
                    }));
                }
            }
            for guidance in &diag.guidance {
                if let telos_semantic::DiagnosticGuidance::ChangeAnnotation { range: ann_range, ty } = guidance {
                    let ty_text = TypePresenter::new(&compiler.store).present_type(*ty);
                    let edit = single_file_edit(uri, &request.document.line_index, *ann_range, ty_text.clone());
                    actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                        title: format!("Change annotation to `{ty_text}`"),
                        kind: Some(CodeActionKind::QUICKFIX),
                        edit: Some(edit),
                        is_preferred: Some(diag.fixes.is_empty()),
                        ..CodeAction::default()
                    }));
                }
            }

            // Phase 2: semantic-backed AST assists triggered by diagnostic code.
            match diag.code {
                DiagnosticCode::MatchNonExhaustive => {
                    if let Some(action) =
                        fill_missing_match_arms_action(uri, &request.document.text, &request.document.line_index, diag.primary_range, &diag.message)
                    {
                        actions.push(CodeActionOrCommand::CodeAction(action));
                    }
                }
                DiagnosticCode::NameUnresolved | DiagnosticCode::AnnotationUnresolved => {
                    if let Some(symbol) = request.document.text.get(diag.primary_range.start..diag.primary_range.end)
                        && let Some(action) = auto_import_action(compiler, module, uri, &request.document.text, &request.document.line_index, symbol)
                    {
                        actions.push(CodeActionOrCommand::CodeAction(action));
                    }
                }
                _ => {}
            }
        }
    }

    // Phase 2: cursor-local source assists (label punning, fill selector labels, add let annotation).
    if let Some(action) = toggle_label_punning_action(uri, &request.document.text, &request.document.line_index, req_start) {
        actions.push(CodeActionOrCommand::CodeAction(action));
    }
    if let Some(action) = fill_selector_labels_action(compiler, module, uri, &request.document.text, &request.document.line_index, req_start) {
        actions.push(CodeActionOrCommand::CodeAction(action));
    }
    if let Some(action) = add_let_type_annotation_action(compiler, module, uri, &request.document.text, &request.document.line_index, req_start) {
        actions.push(CodeActionOrCommand::CodeAction(action));
    }

    // Suppress unused warning cleanly when DocDiagnosticCode is inspected by callers.
    let _ = DocDiagnosticCode::MissingSummary;

    actions
}

fn ranges_overlap(a: SourceRange, b: SourceRange) -> bool {
    a.start <= b.end && b.start <= a.end
}

fn single_file_edit(uri: &Url, line_index: &LineIndex, range: SourceRange, new_text: String) -> WorkspaceEdit {
    let mut changes = HashMap::new();
    changes.insert(
        uri.clone(),
        vec![TextEdit {
            range: line_index.range(range.start..range.end),
            new_text,
        }],
    );
    WorkspaceEdit {
        changes: Some(changes),
        ..WorkspaceEdit::default()
    }
}

fn fill_missing_match_arms_action(uri: &Url, text: &str, line_index: &LineIndex, diag_range: SourceRange, diag_message: &str) -> Option<CodeAction> {
    let after = text.get(diag_range.start..)?;
    let open = after.find('{')?;
    let mut depth = 0usize;
    let mut close = None;
    for (idx, ch) in after[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    close = Some(diag_range.start + open + idx);
                    break;
                }
            }
            _ => {}
        }
    }
    let insert_at = close?;
    let arms_text = if let Some(rest) = diag_message.split("missing cases:").nth(1) {
        let rendered: Vec<String> = split_top_level_witnesses(rest)
            .into_iter()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|pat| format!("  {pat} => todo()\n"))
            .collect();
        if rendered.is_empty() {
            "  _ => todo()\n".to_string()
        } else {
            rendered.join("")
        }
    } else {
        "  _ => todo()\n".to_string()
    };
    let edit = single_file_edit(uri, line_index, SourceRange::new(insert_at, insert_at), arms_text);
    Some(CodeAction {
        title: "Fill missing match arms".to_string(),
        kind: Some(CodeActionKind::QUICKFIX),
        edit: Some(edit),
        is_preferred: Some(false),
        ..CodeAction::default()
    })
}

/// Splits a comma-separated list of formatted coverage witnesses without
/// breaking inside nested tuples, records, sequences, variants, or literals.
fn split_top_level_witnesses(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut paren = 0usize;
    let mut brace = 0usize;
    let mut bracket = 0usize;
    let mut in_string = false;
    let mut in_char = false;
    let mut escaped = false;

    for (idx, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_string {
            match ch {
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        if in_char {
            match ch {
                '\\' => escaped = true,
                '\'' => in_char = false,
                _ => {}
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '\'' => in_char = true,
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '{' => brace += 1,
            '}' => brace = brace.saturating_sub(1),
            '[' => bracket += 1,
            ']' => bracket = bracket.saturating_sub(1),
            ',' if paren == 0 && brace == 0 && bracket == 0 => {
                parts.push(&text[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    if start <= text.len() {
        parts.push(&text[start..]);
    }
    parts
}

fn auto_import_action(
    compiler: &SemanticSnapshot,
    current_module: &telos_modules::ModuleId,
    uri: &Url,
    _text: &str,
    line_index: &LineIndex,
    symbol: &str,
) -> Option<CodeAction> {
    let symbol = symbol.trim();
    if symbol.is_empty() || !symbol.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let mut matches = Vec::new();
    for (module, table) in compiler.module_function_tables.iter() {
        if module == current_module {
            continue;
        }
        if table.iter().any(|(sel, _)| sel.name() == Some(symbol)) {
            matches.push(module.clone());
        }
    }
    if matches.len() != 1 {
        return None;
    }
    let target = &matches[0];
    let import_path = target.path.to_string();
    if import_path.is_empty() {
        return None;
    }
    let edit = single_file_edit(uri, line_index, SourceRange::new(0, 0), format!("import {import_path} {{ {symbol} }}\n"));
    Some(CodeAction {
        title: format!("Import `{symbol}` from `{import_path}`"),
        kind: Some(CodeActionKind::QUICKFIX),
        edit: Some(edit),
        is_preferred: Some(true),
        ..CodeAction::default()
    })
}

fn toggle_label_punning_action(uri: &Url, text: &str, line_index: &LineIndex, offset: usize) -> Option<CodeAction> {
    let line_start = text[..offset.min(text.len())].rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[offset.min(text.len())..].find('\n').map_or(text.len(), |i| offset.min(text.len()) + i);
    let line = text.get(line_start..line_end)?;
    let rel = offset.saturating_sub(line_start);

    // Detect `_: ident` -> `ident: ident`
    if let Some(pos) = line.find("_: ") {
        let after = &line[pos + 3..];
        let ident_len = after.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').count();
        let ident = &after[..ident_len];
        let span_start = line_start + pos;
        let span_end = span_start + 3 + ident_len;
        if !ident.is_empty() && rel >= pos && rel <= pos + 3 + ident_len {
            let edit = single_file_edit(uri, line_index, SourceRange::new(span_start, span_end), format!("{ident}: {ident}"));
            return Some(CodeAction {
                title: format!("Expand label punning to `{ident}: {ident}`"),
                kind: Some(CodeActionKind::REFACTOR),
                edit: Some(edit),
                ..CodeAction::default()
            });
        }
    }

    // Detect `ident: ident` -> `_: ident`
    if let Some(colon) = line.find(": ") {
        let left = line[..colon].rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
        let right = line[colon + 2..].split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
        if !left.is_empty() && left == right {
            let start = colon - left.len();
            let end = colon + 2 + right.len();
            if rel >= start && rel <= end {
                let edit = single_file_edit(uri, line_index, SourceRange::new(line_start + start, line_start + end), format!("_: {right}"));
                return Some(CodeAction {
                    title: format!("Use label punning `_: {right}`"),
                    kind: Some(CodeActionKind::REFACTOR),
                    edit: Some(edit),
                    ..CodeAction::default()
                });
            }
        }
    }
    None
}

fn fill_selector_labels_action(
    compiler: &SemanticSnapshot,
    module: &telos_modules::ModuleId,
    uri: &Url,
    text: &str,
    line_index: &LineIndex,
    offset: usize,
) -> Option<CodeAction> {
    let site = crate::signature_help::call_site_at(text, offset)?;
    let receiver_range = site.receiver_range?;
    let receiver = compiler.editor().resolve_receiver_at(module, receiver_range)?;
    let access = compiler.editor().access_context_at(module, site.name_range.start);
    let candidates = compiler
        .editor()
        .signature_candidates_for_call(module, Some(&receiver), &site.name, &[], &access);
    let first = candidates.first()?;
    let sig = compiler.callable_signatures().get(&first.callable)?;
    if sig.parameters.is_empty() {
        return None;
    }
    let open = text[site.name_range.end..].find('(').map(|i| site.name_range.end + i)?;
    let close = text[open + 1..].find(')').map(|i| open + 1 + i)?;
    if !text[open + 1..close].trim().is_empty() {
        return None;
    }
    let args = sig
        .parameters
        .iter()
        .map(|param| match param.external_label.as_deref() {
            Some(label) => format!("{label}: todo()"),
            None => "todo()".to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let edit = single_file_edit(uri, line_index, SourceRange::new(open + 1, close), args);
    Some(CodeAction {
        title: "Fill selector labels".to_string(),
        kind: Some(CodeActionKind::QUICKFIX),
        edit: Some(edit),
        ..CodeAction::default()
    })
}

fn add_let_type_annotation_action(
    compiler: &SemanticSnapshot,
    module: &telos_modules::ModuleId,
    uri: &Url,
    text: &str,
    line_index: &LineIndex,
    offset: usize,
) -> Option<CodeAction> {
    let source = compiler.source_index().module(module)?;
    let occurrence = compiler.occurrence_at(module, offset)?;
    let telos_semantic::SemanticTargetId::Binding(binding) = occurrence.target.as_ref()? else {
        return None;
    };
    let info = source.structure.bindings.get(binding)?;
    if !matches!(
        info.kind,
        telos_semantic::SourceBindingKind::LocalLet
            | telos_semantic::SourceBindingKind::LocalLetMut
            | telos_semantic::SourceBindingKind::TopLevelLet
            | telos_semantic::SourceBindingKind::TopLevelLetMut
    ) {
        return None;
    }
    // Skip if already annotated (`let name: Type = ...`).
    let after = text.get(info.declaration_range.end..)?;
    if after.trim_start().starts_with(':') {
        return None;
    }
    let formal = compiler.formal_binding_at(binding)?;
    let ty_text = match TypePresenter::new(&compiler.store).present_knowledge(&formal.current) {
        telos_semantic::FormalPresentation::Known(text) => text,
        _ => return None,
    };
    let insert_at = info.declaration_range.end;
    let edit = single_file_edit(uri, line_index, SourceRange::new(insert_at, insert_at), format!(": {ty_text}"));
    Some(CodeAction {
        title: format!("Add explicit type annotation `: {ty_text}`"),
        kind: Some(CodeActionKind::REFACTOR),
        edit: Some(edit),
        ..CodeAction::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_top_level_witnesses_preserves_nested_patterns_and_literals() {
        let raw = " (1, 2), { a: _, b: \", \" }, Pair(_, _), [_, _], ',', is (Int | String)";
        let parts: Vec<&str> = split_top_level_witnesses(raw).into_iter().map(str::trim).collect();
        assert_eq!(
            parts,
            vec!["(1, 2)", "{ a: _, b: \", \" }", "Pair(_, _)", "[_, _]", "','", "is (Int | String)"]
        );
    }

    #[test]
    fn fill_missing_match_arms_generates_parseable_nested_witness_arms() {
        let src = "match x {\n  (0, 0) => 1\n}";
        let line_index = LineIndex::new(src);
        let uri = Url::parse("file:///test.telos").unwrap();
        let action = fill_missing_match_arms_action(
            &uri,
            src,
            &line_index,
            SourceRange::new(0, src.len()),
            "non-exhaustive match; missing cases: (1, 2), { a: _, b: _ }, Pair(_, _), [_, _]",
        )
        .expect("quick fix action");
        let changes = action.edit.unwrap().changes.unwrap();
        let inserted = &changes[&uri][0].new_text;
        assert_eq!(
            inserted,
            "  (1, 2) => todo()\n  { a: _, b: _ } => todo()\n  Pair(_, _) => todo()\n  [_, _] => todo()\n"
        );
        let updated = format!("{}{inserted}}}", &src[..src.len() - 1]);
        let parsed = telos_ast::parse(&updated, 0);
        assert!(parsed.errors.is_empty(), "generated match failed to parse: {:?}", parsed.errors);
    }
}
