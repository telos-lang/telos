//! Read-only signature-help recovery and presentation.
//!
//! Uses `telos_ast::lexer::Lexer` so strings, comments, generic brackets,
//! chained receivers (`foo().bar(`), subscript receivers (`arr[0].bar(`),
//! parenthesized receivers (`(a + b).bar(`), and `Type::Variant(` constructors
//! are handled without byte-scanning bugs.

use telos_ast::lexer::Lexer;
use telos_ast::token::Token;
use telos_common::range::SourceRange;
use telos_semantic::RouteDispatchStatus;
use tower_lsp::lsp_types::{Documentation, MarkupContent, MarkupKind, ParameterInformation, ParameterLabel, SignatureHelp, SignatureInformation};

/// One parsed argument slot inside an active call site.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypedArgSlot {
    /// External label if written (`label: expr` or `_: name`).
    pub label: Option<String>,
    /// True when the slot uses label punning (`_: name`).
    pub is_punned: bool,
    /// True when the slot contains a bare trailing identifier prefix that has
    /// not yet been followed by `:` (e.g. `move(10, to|)`).
    pub is_partial_label: bool,
}

/// Syntax-only call context recovered from the pinned editor text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallSite {
    /// Callee spelling without receiver.
    pub name: String,
    /// Byte range of callee spelling.
    pub name_range: SourceRange,
    /// Receiver expression range for a dotted send or `Type::Variant`.
    pub receiver_range: Option<SourceRange>,
    /// Byte offset of the opening `(` of this call.
    pub open_paren_offset: usize,
    /// Canonical selector candidate from written argument labels/arity.
    pub selector: String,
    /// Zero-based argument under the cursor.
    pub active_parameter: usize,
    /// Parsed argument slots before the cursor.
    pub typed_slots: Vec<TypedArgSlot>,
    /// Active external label when the current slot already has `label:`.
    pub active_label: Option<String>,
    /// Partial trailing identifier prefix inside the current slot (if any).
    pub partial_label: Option<String>,
    /// True when the callee is preceded by `::` (`Type::Variant(`).
    pub is_double_colon: bool,
}

/// One signature candidate supplied to [`render_signature_help_candidates`].
pub struct SignatureHelpCandidate<'a> {
    /// Canonical callable signature.
    pub signature: &'a telos_semantic::CallableSemanticSignature,
    /// Optional advisory summary for unknown formal positions.
    pub advisory: Option<&'a telos_semantic::AdvisoryCallableSummary>,
    /// Optional TelosDoc record.
    pub doc: Option<&'a telos_semantic::documentation::DocumentationRecord>,
    /// Optional route-arm index (1-based display computed from this).
    pub route_arm_index: Option<usize>,
    /// Total number of route arms when part of a multi-arm route.
    pub route_arm_count: Option<usize>,
    /// Dispatch status badge for overload/route-arm presentation.
    pub dispatch_status: Option<RouteDispatchStatus>,
}

/// Lexes `text[..offset]` while gracefully ignoring incomplete EOF errors.
fn lex_prefix(text: &str, offset: usize) -> Vec<(usize, Token, usize)> {
    let slice = &text[..offset.min(text.len())];
    let mut tokens = Vec::new();
    for (start, token, end) in Lexer::new(slice).flatten() {
        if matches!(token, Token::Eof) {
            break;
        }
        tokens.push((start, token, end));
    }
    tokens
}

/// Recovers the innermost call whose argument list contains `offset`.
pub fn call_site_at(text: &str, offset: usize) -> Option<CallSite> {
    let offset = offset.min(text.len());
    let tokens = lex_prefix(text, offset);
    let open_idx = find_call_open_token(&tokens)?;
    let open_paren_offset = tokens[open_idx].0;

    // Step backward across optional `<...>` generic arguments before `(`.
    let mut name_idx = open_idx.checked_sub(1)?;
    if matches!(tokens[name_idx].1, Token::Greater) {
        if let Some(before_generics) = skip_generic_args(&tokens, name_idx) {
            name_idx = before_generics;
        }
    }

    let (name_start, name_tok, name_end) = &tokens[name_idx];
    let name = match name_tok {
        Token::Identifier(id) => id.clone(),
        _ => {
            let raw = text.get(*name_start..*name_end)?;
            if raw.is_empty() || !raw.bytes().all(is_identifier_byte) {
                return None;
            }
            raw.to_string()
        }
    };

    // Determine optional receiver range for `.` or `::`.
    let mut is_double_colon = false;
    let receiver_range = if name_idx >= 2 && matches!(tokens[name_idx - 1].1, Token::Dot) {
        let recv_end_idx = name_idx - 2;
        let recv_start_idx = scan_receiver_start_tokens(&tokens, recv_end_idx);
        Some(SourceRange {
            start: tokens[recv_start_idx].0,
            end: tokens[recv_end_idx].2,
        })
    } else if name_idx >= 2 && matches!(tokens[name_idx - 1].1, Token::ColonColon) {
        is_double_colon = true;
        let recv_end_idx = name_idx - 2;
        let recv_start_idx = scan_receiver_start_tokens(&tokens, recv_end_idx);
        Some(SourceRange {
            start: tokens[recv_start_idx].0,
            end: tokens[recv_end_idx].2,
        })
    } else {
        None
    };

    let arg_tokens = &tokens[open_idx + 1..];
    let (typed_slots, active_parameter, active_label, partial_label) = parse_arg_slots(text, arg_tokens, open_paren_offset + 1, offset);
    let slot_names = typed_slots
        .iter()
        .filter(|s| !s.is_partial_label)
        .map(|s| s.label.as_deref().unwrap_or("_"))
        .collect::<Vec<_>>();

    Some(CallSite {
        name: name.clone(),
        name_range: SourceRange {
            start: *name_start,
            end: *name_end,
        },
        receiver_range,
        open_paren_offset,
        selector: format!("{}({})", name, slot_names.join(",")),
        active_parameter,
        typed_slots,
        active_label,
        partial_label,
        is_double_colon,
    })
}

/// Renders one canonical compiler callable into LSP signature help.
pub fn render_signature_help(
    signature: &telos_semantic::CallableSemanticSignature,
    store: &telos_semantic::TypeStore,
    advisory: Option<&telos_semantic::AdvisoryCallableSummary>,
    doc: Option<&telos_semantic::documentation::DocumentationRecord>,
    active_parameter: usize,
) -> SignatureHelp {
    render_signature_help_multi(&[(signature, advisory, doc)], store, active_parameter, Some(0))
}

/// Renders one or more candidate compiler callables into LSP signature help,
/// using UTF-16 `LabelOffsets` parameter highlights and Markdown documentation.
pub fn render_signature_help_multi<'a>(
    candidates: &[(
        &'a telos_semantic::CallableSemanticSignature,
        Option<&'a telos_semantic::AdvisoryCallableSummary>,
        Option<&'a telos_semantic::documentation::DocumentationRecord>,
    )],
    store: &telos_semantic::TypeStore,
    active_parameter: usize,
    active_signature: Option<usize>,
) -> SignatureHelp {
    let wrapped = candidates
        .iter()
        .map(|&(signature, advisory, doc)| SignatureHelpCandidate {
            signature,
            advisory,
            doc,
            route_arm_index: None,
            route_arm_count: None,
            dispatch_status: None,
        })
        .collect::<Vec<_>>();
    render_signature_help_candidates(&wrapped, store, active_parameter, None, active_signature)
}

/// Renders signature-help candidates with label-aware active-parameter
/// matching, variadic clamping, isolated `@param` docs, and route-arm badges.
pub fn render_signature_help_candidates(
    candidates: &[SignatureHelpCandidate<'_>],
    store: &telos_semantic::TypeStore,
    active_parameter: usize,
    active_label: Option<&str>,
    active_signature: Option<usize>,
) -> SignatureHelp {
    let presenter = telos_semantic::TypePresenter::new(store);
    let mut signatures = Vec::with_capacity(candidates.len());

    for candidate in candidates {
        let formatted = crate::format::format_callable_signature(candidate.signature, store, Some(32));
        let presentation = telos_semantic::CallablePresentation::from_signature(candidate.signature, None, &presenter);
        let mut parameters = Vec::with_capacity(presentation.parameters.len());
        let has_rest = presentation.parameters.iter().any(|p| p.rest != telos_ast::ast::RestMode::None);

        let matched_param_idx = resolve_active_param_index(&presentation.parameters, active_parameter, active_label, has_rest);

        for (parameter, formatted_param) in presentation.parameters.iter().zip(formatted.params.iter()) {
            let param_doc = candidate.doc.and_then(|d| {
                d.directives.iter().find_map(|dir| match dir {
                    telos_semantic::documentation::ResolvedDocDirective::Param(p) => {
                        if p.authored_name.as_ref() == parameter.name.as_ref() {
                            if p.description.is_empty() { None } else { Some(p.description.to_string()) }
                        } else {
                            None
                        }
                    }
                    _ => None,
                })
            });
            let advisory_doc = matches!(&parameter.type_, telos_semantic::FormalPresentation::Unknown)
                .then(|| {
                    candidate.advisory.and_then(|summary| {
                        summary
                            .parameters
                            .iter()
                            .find(|(slot, _)| slot.index == parameter.index)
                            .filter(|(_, fact)| !matches!(fact.shape, telos_semantic::ValueShape::Unknown))
                            .map(|(_, fact)| format!("Inferred from local flow: `{}`", telos_semantic::AdvisoryPresenter::present_shape(&fact.shape)))
                    })
                })
                .flatten();
            let documentation = match (param_doc, advisory_doc) {
                (Some(doc_text), Some(adv_text)) => Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: format!("{doc_text}\n\n{adv_text}"),
                })),
                (Some(doc_text), None) => Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: doc_text,
                })),
                (None, Some(adv_text)) => Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: adv_text,
                })),
                (None, None) => None,
            };
            parameters.push(ParameterInformation {
                label: ParameterLabel::LabelOffsets(formatted_param.utf16_range),
                documentation,
            });
        }

        // Signature-level documentation intentionally excludes `@param` lines so
        // only the active parameter's documentation renders on its slot.
        let mut doc_parts = Vec::new();
        if let (Some(idx), Some(count)) = (candidate.route_arm_index, candidate.route_arm_count) {
            let status_note = match candidate.dispatch_status {
                Some(RouteDispatchStatus::Selected) => "*(statically selected)*",
                Some(RouteDispatchStatus::CandidateResidual) => "*(candidate arm — residual dispatch)*",
                Some(RouteDispatchStatus::Eliminated) => "*(eliminated by current argument types)*",
                None => "",
            };
            if status_note.is_empty() {
                doc_parts.push(format!("**Route arm {} of {count}**", idx + 1));
            } else {
                doc_parts.push(format!("**Route arm {} of {count}** {status_note}", idx + 1));
            }
        }
        if let Some(doc) = candidate.doc {
            if let Some(summary) = &doc.summary {
                if !summary.is_empty() {
                    doc_parts.push(summary.to_string());
                }
            }
            let body = doc.body_markdown.trim();
            if !body.is_empty() {
                doc_parts.push(body.to_string());
            }
            for dir in doc.directives.iter() {
                if let telos_semantic::documentation::ResolvedDocDirective::Returns(r) = dir {
                    doc_parts.push(format!("**@returns** {}", r.description));
                }
            }
        }
        if matches!(presentation.return_type, telos_semantic::FormalPresentation::Unknown)
            && let Some(fact) = candidate
                .advisory
                .map(|summary| &summary.return_fact)
                .filter(|fact| !matches!(fact.shape, telos_semantic::ValueShape::Unknown))
        {
            doc_parts.push(format!(
                "Inferred from call sites: `{}`",
                telos_semantic::AdvisoryPresenter::present_shape(&fact.shape)
            ));
        }
        let documentation = if doc_parts.is_empty() {
            None
        } else {
            Some(Documentation::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: doc_parts.join("\n\n"),
            }))
        };
        signatures.push(SignatureInformation {
            label: formatted.signature,
            documentation,
            parameters: Some(parameters),
            active_parameter: matched_param_idx.map(|i| i as u32),
        });
    }

    let resolved_active_signature = active_signature
        .filter(|&idx| idx < signatures.len())
        .or_else(|| (!signatures.is_empty()).then_some(0));
    let resolved_active_parameter = resolved_active_signature.and_then(|idx| signatures[idx].active_parameter);

    SignatureHelp {
        signatures,
        active_signature: resolved_active_signature.map(|idx| idx as u32),
        active_parameter: resolved_active_parameter,
    }
}

fn resolve_active_param_index(
    parameters: &[telos_semantic::ParameterPresentation],
    positional_index: usize,
    active_label: Option<&str>,
    has_rest: bool,
) -> Option<usize> {
    if parameters.is_empty() {
        return None;
    }
    if let Some(label) = active_label {
        if let Some(idx) = parameters.iter().position(|p| p.external_label.as_deref() == Some(label)) {
            return Some(idx);
        }
    }
    if positional_index < parameters.len() {
        Some(positional_index)
    } else if has_rest {
        Some(parameters.len() - 1)
    } else {
        None
    }
}

fn find_call_open_token(tokens: &[(usize, Token, usize)]) -> Option<usize> {
    let mut closers = Vec::new();
    for (idx, (_, token, _)) in tokens.iter().enumerate().rev() {
        match token {
            Token::RParen => closers.push(Token::LParen),
            Token::RBracket => closers.push(Token::LBracket),
            Token::RBrace => closers.push(Token::LBrace),
            Token::LParen | Token::LBracket | Token::LBrace => {
                if closers.last() == Some(token) {
                    closers.pop();
                } else if matches!(token, Token::LParen) && closers.is_empty() {
                    return Some(idx);
                }
            }
            _ => {}
        }
    }
    None
}

fn skip_generic_args(tokens: &[(usize, Token, usize)], close_idx: usize) -> Option<usize> {
    let mut depth = 0isize;
    for idx in (0..=close_idx).rev() {
        match &tokens[idx].1 {
            Token::Greater => depth += 1,
            Token::Less => {
                depth -= 1;
                if depth <= 0 {
                    return idx.checked_sub(1);
                }
            }
            Token::LParen | Token::LBrace | Token::Semicolon | Token::Equal => return None,
            _ => {}
        }
    }
    None
}

fn scan_receiver_start_tokens(tokens: &[(usize, Token, usize)], mut idx: usize) -> usize {
    loop {
        match &tokens[idx].1 {
            Token::RParen => {
                let mut depth = 1usize;
                let mut cursor = idx;
                while cursor > 0 && depth > 0 {
                    cursor -= 1;
                    match &tokens[cursor].1 {
                        Token::RParen => depth += 1,
                        Token::LParen => depth -= 1,
                        _ => {}
                    }
                }
                idx = cursor;
            }
            Token::RBracket => {
                let mut depth = 1usize;
                let mut cursor = idx;
                while cursor > 0 && depth > 0 {
                    cursor -= 1;
                    match &tokens[cursor].1 {
                        Token::RBracket => depth += 1,
                        Token::LBracket => depth -= 1,
                        _ => {}
                    }
                }
                idx = cursor;
            }
            _ => {}
        }
        if idx >= 1 && matches!(tokens[idx - 1].1, Token::Dot | Token::ColonColon | Token::Identifier(_)) {
            if matches!(tokens[idx - 1].1, Token::Dot | Token::ColonColon) && idx >= 2 {
                idx -= 2;
                continue;
            }
            if matches!(tokens[idx].1, Token::LParen | Token::LBracket) && matches!(tokens[idx - 1].1, Token::Identifier(_)) {
                idx -= 1;
                continue;
            }
        }
        break;
    }
    idx
}

fn parse_arg_slots(
    text: &str,
    arg_tokens: &[(usize, Token, usize)],
    args_start: usize,
    offset: usize,
) -> (Vec<TypedArgSlot>, usize, Option<String>, Option<String>) {
    let mut depth = 0usize;
    let mut segments: Vec<Vec<(usize, &Token, usize)>> = Vec::new();
    let mut current = Vec::new();
    let mut comma_count = 0usize;

    for (start, tok, end) in arg_tokens {
        match tok {
            Token::LParen | Token::LBracket | Token::LBrace => {
                depth += 1;
                current.push((*start, tok, *end));
            }
            Token::RParen | Token::RBracket | Token::RBrace => {
                depth = depth.saturating_sub(1);
                current.push((*start, tok, *end));
            }
            Token::Comma if depth == 0 => {
                comma_count += 1;
                segments.push(std::mem::take(&mut current));
            }
            _ => current.push((*start, tok, *end)),
        }
    }
    // Check last segment right before cursor.
    let trailing_slice = text.get(args_start..offset).unwrap_or_default();
    let _ = trailing_slice;
    segments.push(current);

    let mut typed_slots = Vec::new();
    let mut active_label = None;
    let mut partial_label = None;
    let last_idx = segments.len().saturating_sub(1);

    for (seg_idx, seg) in segments.into_iter().enumerate() {
        let is_last = seg_idx == last_idx;
        if seg.is_empty() {
            continue;
        }
        // Check `label: ...` or `_: ident` punning at top level inside this segment.
        let mut inner_depth = 0usize;
        let mut colon_pos = None;
        for (i, (_, tok, _)) in seg.iter().enumerate() {
            match tok {
                Token::LParen | Token::LBracket | Token::LBrace => inner_depth += 1,
                Token::RParen | Token::RBracket | Token::RBrace => inner_depth = inner_depth.saturating_sub(1),
                Token::Colon if inner_depth == 0 => {
                    colon_pos = Some(i);
                    break;
                }
                _ => {}
            }
        }
        if let Some(cpos) = colon_pos {
            if cpos == 1 {
                match seg[0].1 {
                    Token::Identifier(label) => {
                        if is_last {
                            active_label = Some(label.clone());
                        }
                        typed_slots.push(TypedArgSlot {
                            label: Some(label.clone()),
                            is_punned: false,
                            is_partial_label: false,
                        });
                        continue;
                    }
                    Token::Underscore => {
                        if let Some((_, Token::Identifier(name), _)) = seg.get(2) {
                            if is_last {
                                active_label = Some(name.clone());
                            }
                            typed_slots.push(TypedArgSlot {
                                label: Some(name.clone()),
                                is_punned: true,
                                is_partial_label: false,
                            });
                            continue;
                        }
                    }
                    _ => {}
                }
            }
            typed_slots.push(TypedArgSlot {
                label: None,
                is_punned: false,
                is_partial_label: false,
            });
        } else if is_last && seg.len() == 1 {
            if let Token::Identifier(ident) = seg[0].1 {
                partial_label = Some(ident.clone());
                typed_slots.push(TypedArgSlot {
                    label: None,
                    is_punned: false,
                    is_partial_label: true,
                });
            } else {
                typed_slots.push(TypedArgSlot {
                    label: None,
                    is_punned: false,
                    is_partial_label: false,
                });
            }
        } else {
            typed_slots.push(TypedArgSlot {
                label: None,
                is_punned: false,
                is_partial_label: false,
            });
        }
    }

    (typed_slots, comma_count, active_label, partial_label)
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_site_tracks_receiver_labels_and_active_parameter() {
        let source = "service.compute(1, label: value";
        let site = call_site_at(source, source.len()).expect("call site");
        assert_eq!(site.name, "compute");
        assert_eq!(site.name_range, SourceRange { start: 8, end: 15 });
        assert_eq!(site.receiver_range, Some(SourceRange { start: 0, end: 7 }));
        assert_eq!(site.selector, "compute(_,label)");
        assert_eq!(site.active_parameter, 1);
        assert_eq!(site.active_label.as_deref(), Some("label"));
    }

    #[test]
    fn call_site_handles_incomplete_unqualified_call() {
        let source = "compute(";
        let site = call_site_at(source, source.len()).expect("call site");
        assert_eq!(site.name, "compute");
        assert_eq!(site.selector, "compute()");
        assert_eq!(site.active_parameter, 0);
    }

    #[test]
    fn call_site_ignores_commas_and_colons_inside_strings() {
        let source = r#"service.compute("a, b: c", to: "#;
        let site = call_site_at(source, source.len()).expect("call site");
        assert_eq!(site.active_parameter, 1);
        assert_eq!(site.active_label.as_deref(), Some("to"));
    }

    #[test]
    fn call_site_recovers_chained_receiver_and_partial_label() {
        let source = "foo().bar(10, to";
        let site = call_site_at(source, source.len()).expect("call site");
        assert_eq!(site.name, "bar");
        assert_eq!(site.receiver_range, Some(SourceRange { start: 0, end: 5 }));
        assert_eq!(site.partial_label.as_deref(), Some("to"));
        assert_eq!(site.active_parameter, 1);
    }
}
