//! Standard LSP type-hint rendering over compiler-owned editor semantics.

use std::hash::{Hash, Hasher};

use telos_ast::ast::{Expr, Pattern, Program, Statement};
use telos_common::range::SourceRange;
use telos_semantic::{AdvisoryConfidence, AdvisoryPresenter, EditorTypeHint, EditorTypeHintKind, FormalPresentation, SemanticSnapshot, ValueShape};
use tower_lsp::lsp_types::{InlayHint, InlayHintKind, InlayHintLabel, InlayHintLabelPart, InlayHintTooltip, Location, MarkupContent, MarkupKind, Range};

use crate::line_index::LineIndex;
use crate::parity::CanonicalParityHarness;
use crate::request_context::RequestContext;

/// Policy for parameter-name inlay hints.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParameterNameHints {
    /// Never render parameter name hints.
    Off,
    /// Render parameter name hints only for literal arguments.
    Literals,
    /// Render parameter name hints for all positional arguments.
    All,
}

/// Full configuration for Wave 3 inlay hint rendering.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InlayHintConfig {
    /// Policy controlling which runtime-value hints are rendered.
    pub policy: HintPolicy,
    /// Suppress hints that merely repeat obvious syntax or literals.
    pub suppress_obvious: bool,
    /// Render inferred function and method return-type hints.
    pub return_types: bool,
    /// Policy for parameter-name hints at call sites.
    pub parameter_names: ParameterNameHints,
    /// Render intermediate types along fluent method chains.
    pub chaining_hints: bool,
    /// Render resolved route-arm hints for overloaded dispatches.
    pub route_arm: bool,
    /// Optional maximum label width in characters before truncation.
    pub max_length: Option<usize>,
    /// Suppress hints on named constructor invocations.
    pub hide_named_constructor: bool,
    /// Suppress parameter-name hints when the argument text matches the parameter name.
    pub suppress_when_arg_matches_name: bool,
    /// Suppress parameter-name hints when the argument type matches the parameter name.
    pub suppress_when_type_matches_name: bool,
}

impl Default for InlayHintConfig {
    fn default() -> Self {
        Self {
            policy: HintPolicy::Stable,
            suppress_obvious: true,
            return_types: false,
            parameter_names: ParameterNameHints::Literals,
            chaining_hints: false,
            route_arm: false,
            max_length: Some(25),
            hide_named_constructor: false,
            suppress_when_arg_matches_name: false,
            suppress_when_type_matches_name: false,
        }
    }
}

/// Compact payload attached to `InlayHint.data` for lazy `inlayHint/resolve`.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ResolveHintData {
    /// Pre-formatted canonical type string used by `inlayHint/resolve`.
    pub type_text: String,
    /// Whether this hint annotates a callable return type.
    pub is_return: bool,
}

/// Server policy for runtime-value inlay hints.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HintPolicy {
    /// Do not render hints.
    Off,
    /// Render stable facts and suppress heuristic facts.
    Stable,
    /// Render all known facts, including heuristic facts.
    All,
}

/// One UTF-8-safe byte edit delta derived from consecutive buffer snapshots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ByteEditDelta {
    /// Start byte offset in the pre-edit text.
    pub old_start: usize,
    /// End byte offset in the pre-edit text.
    pub old_end: usize,
    /// Byte length of the replacement slice in the post-edit text.
    pub new_len: usize,
    /// Start line (0-based) of the edited region in the pre-edit text.
    pub old_start_line: u32,
    /// End line (0-based) of the edited region in the pre-edit text.
    pub old_end_line: u32,
    /// Signed line-count delta introduced by this edit.
    pub line_delta: isize,
}

impl ByteEditDelta {
    /// Computes the minimal UTF-8 char-boundary edit delta between `old_text`
    /// and `new_text`, or `None` if the two strings are identical.
    pub fn between(old_text: &str, new_text: &str) -> Option<Self> {
        if old_text == new_text {
            return None;
        }
        let mut prefix = 0usize;
        for (a, b) in old_text.chars().zip(new_text.chars()) {
            if a != b {
                break;
            }
            prefix += a.len_utf8();
        }
        let old_tail = &old_text[prefix..];
        let new_tail = &new_text[prefix..];
        let mut suffix = 0usize;
        for (a, b) in old_tail.chars().rev().zip(new_tail.chars().rev()) {
            if a != b {
                break;
            }
            suffix += a.len_utf8();
        }
        let old_end = old_text.len() - suffix;
        let new_end = new_text.len() - suffix;
        let old_start_line = old_text[..prefix].bytes().filter(|&b| b == b'\n').count() as u32;
        let old_slice_lines = old_text[prefix..old_end].bytes().filter(|&b| b == b'\n').count();
        let new_slice_lines = new_text[prefix..new_end].bytes().filter(|&b| b == b'\n').count();
        Some(Self {
            old_start: prefix,
            old_end,
            new_len: new_end - prefix,
            old_start_line,
            old_end_line: old_start_line + old_slice_lines as u32,
            line_delta: new_slice_lines as isize - old_slice_lines as isize,
        })
    }
}

/// A pre-rendered inlay hint anchored to its byte offset and original line.
#[derive(Clone, Debug)]
pub struct AnchoredInlayHint {
    /// Byte offset where the hint is inserted in the snapshot source.
    pub byte_offset: usize,
    /// Zero-based line number of the hint in the snapshot source.
    pub line: u32,
    /// Ready-to-publish LSP inlay hint.
    pub hint: InlayHint,
}

/// Per-URI cached inlay hints retained across stale revisions so unchanged
/// lines do not flicker empty while semantic analysis catches up.
#[derive(Clone, Debug)]
pub struct CachedHintState {
    /// Semantic snapshot generation that produced `hints`.
    pub snapshot_generation: u64,
    /// Document revision that matched `snapshot_generation`.
    pub snapshot_revision: telos_modules::SourceRevision,
    /// Byte-anchored hints computed from the exact snapshot.
    pub hints: Vec<AnchoredInlayHint>,
    /// Edit deltas accumulated since `snapshot_revision`.
    pub pending_deltas: Vec<ByteEditDelta>,
}

/// Computes inlay hints from one pinned request context.
pub fn hints_for_request(request: &RequestContext, visible: Range, policy: HintPolicy, suppress_obvious: bool) -> Vec<InlayHint> {
    hints_for_request_with_parity(request, visible, policy, suppress_obvious, None)
}

/// Computes inlay hints and records the formal/advisory comparisons made by
/// this production query when a parity handle is supplied.
pub fn hints_for_request_with_parity(
    request: &RequestContext,
    visible: Range,
    policy: HintPolicy,
    suppress_obvious: bool,
    parity: Option<&CanonicalParityHarness>,
) -> Vec<InlayHint> {
    anchored_hints_for_request_with_parity(request, visible, policy, suppress_obvious, parity)
        .into_iter()
        .map(|anchored| anchored.hint)
        .collect()
}

/// Computes byte-anchored inlay hints for caching across subsequent stale edits.
pub fn anchored_hints_for_request_with_parity(
    request: &RequestContext,
    visible: Range,
    policy: HintPolicy,
    suppress_obvious: bool,
    parity: Option<&CanonicalParityHarness>,
) -> Vec<AnchoredInlayHint> {
    let config = InlayHintConfig {
        policy,
        suppress_obvious,
        ..InlayHintConfig::default()
    };
    hints_for_request_with_config(request, visible, &config, parity)
}

/// Computes byte-anchored inlay hints using the full [`InlayHintConfig`].
pub fn hints_for_request_with_config(
    request: &RequestContext,
    visible: Range,
    config: &InlayHintConfig,
    parity: Option<&CanonicalParityHarness>,
) -> Vec<AnchoredInlayHint> {
    hints_for_request_with_config_and_mapper(request, visible, config, parity, |_| None)
}

/// Computes byte-anchored inlay hints with clickable [`InlayHintLabelPart`]
/// locations supplied by `resolve_decl_location`.
pub fn hints_for_request_with_config_and_mapper<F>(
    request: &RequestContext,
    visible: Range,
    config: &InlayHintConfig,
    parity: Option<&CanonicalParityHarness>,
    mut resolve_decl_location: F,
) -> Vec<AnchoredInlayHint>
where
    F: FnMut(&str) -> Option<Location>,
{
    if config.policy == HintPolicy::Off {
        return Vec::new();
    }
    let visible_start = request.document.line_index.offset(visible.start);
    let visible_end = request.document.line_index.offset(visible.end);
    let Some(module) = request.compiler_module() else { return Vec::new() };
    let Some(snapshot) = request.compiler.as_deref() else { return Vec::new() };
    if !matches!(request.source_match, crate::request_context::SourceMatch::Exact) {
        return Vec::new();
    }

    let mut hints = snapshot
        .editor()
        .type_hints(module, SourceRange::new(visible_start, visible_end))
        .into_iter()
        .filter_map(|hint| {
            if hint.kind == EditorTypeHintKind::Return && !config.return_types && hint.formal.is_none() {
                return None;
            }
            if config.suppress_obvious
                && hint.kind == EditorTypeHintKind::Binding
                && (obvious_initializer_ast(&request.document.parse.program, hint.source_range, config.hide_named_constructor)
                    || (!matches!(hint.formal.as_ref(), Some(FormalPresentation::Known(_) | FormalPresentation::Dynamic))
                        && obvious_initializer_text(&request.document.text, hint.source_range)))
            {
                return None;
            }
            if config.suppress_when_type_matches_name
                && hint.kind == EditorTypeHintKind::Binding
                && let Some(binding_name) = request.document.text.get(hint.source_range.start..hint.source_range.end)
                && let Some(FormalPresentation::Known(ref ty_text)) = hint.formal
                && binding_name.eq_ignore_ascii_case(ty_text.trim())
            {
                return None;
            }
            if let Some(parity) = parity {
                parity.observe_inlay_hint(module, hint.target.as_ref(), hint.formal.as_ref());
            }
            let byte_offset = hint.insertion_offset;
            let rendered = render_hint_with_config(&request.document.line_index, hint, config, &mut resolve_decl_location)?;
            Some(AnchoredInlayHint {
                byte_offset,
                line: rendered.position.line,
                hint: rendered,
            })
        })
        .collect::<Vec<_>>();
    hints.sort_by_key(|anchored| (anchored.hint.position.line, anchored.hint.position.character));
    hints
}

/// Deterministic FNV-1a fingerprint over rendered inlay hints for gating
/// `workspace/inlayHint/refresh` notifications.
pub fn hints_fingerprint(hints: &[AnchoredInlayHint]) -> u64 {
    struct Fnv1aHasher(u64);
    impl Hasher for Fnv1aHasher {
        fn finish(&self) -> u64 {
            self.0
        }
        fn write(&mut self, bytes: &[u8]) {
            for &byte in bytes {
                self.0 ^= u64::from(byte);
                self.0 = self.0.wrapping_mul(0x1000_0000_01b3);
            }
        }
    }
    let mut hasher = Fnv1aHasher(0xcbf2_9ce4_8422_2325);
    for anchored in hints {
        anchored.byte_offset.hash(&mut hasher);
        anchored.line.hash(&mut hasher);
        anchored.hint.position.character.hash(&mut hasher);
        match &anchored.hint.label {
            InlayHintLabel::String(s) => s.hash(&mut hasher),
            InlayHintLabel::LabelParts(parts) => {
                for part in parts {
                    part.value.hash(&mut hasher);
                }
            }
        }
    }
    hasher.finish()
}

/// Lazily enriches an `InlayHint` tooltip for `inlayHint/resolve`.
pub fn resolve_inlay_hint(_snapshot: &SemanticSnapshot, mut hint: InlayHint) -> InlayHint {
    if hint.tooltip.is_none()
        && let Some(data) = hint.data.as_ref().and_then(|v| serde_json::from_value::<ResolveHintData>(v.clone()).ok())
    {
        let role = if data.is_return { "return value" } else { "binding" };
        hint.tooltip = Some(InlayHintTooltip::MarkupContent(MarkupContent {
            kind: MarkupKind::Markdown,
            value: format!("Inferred {role} type: `{}`", data.type_text),
        }));
    }
    hint
}

/// Returns `true` when `param_name` and `arg_text` match (ignoring case and
/// leading `_`), used for `suppress_when_arg_matches_name`.
pub fn arg_matches_param_name(param_name: &str, arg_text: &str) -> bool {
    let p = param_name.trim().trim_start_matches('_');
    let a = arg_text.trim().trim_start_matches('_');
    !p.is_empty() && p.eq_ignore_ascii_case(a)
}

/// Truncates `label` to `max_length` UTF-8 characters with `…` if exceeded.
pub fn truncate_hint_label(label: &str, max_length: Option<usize>) -> String {
    let Some(max_len) = max_length else {
        return label.to_string();
    };
    if label.chars().count() <= max_len {
        return label.to_string();
    }
    let truncated: String = label.chars().take(max_len.saturating_sub(1)).collect();
    format!("{truncated}…")
}

/// AST-backed check for obvious `let` initializers (literals, constructors
/// matching the binding type shape, `Option::Some` / `Result::Ok` wrappers,
/// and `as Type` casts).
pub fn obvious_initializer_ast(program: &Program, binding_range: SourceRange, hide_named_constructor: bool) -> bool {
    for stmt in &program.statements {
        if let Statement::Let(binding) = stmt
            && let Pattern::Name { range, .. } = &binding.pattern
            && *range == binding_range
            && let Some(value) = &binding.value
        {
            return is_obvious_expr(value, hide_named_constructor);
        }
    }
    false
}

fn is_obvious_expr(expr: &Expr, hide_named_constructor: bool) -> bool {
    match expr {
        Expr::Int { .. } | Expr::Float { .. } | Expr::Imaginary { .. } | Expr::String { .. } | Expr::Char { .. } | Expr::Boolean { .. } => true,
        Expr::UnqualifiedCall(call) if hide_named_constructor => call.name.chars().next().is_some_and(|c| c.is_ascii_uppercase()),
        Expr::AssociatedInvoke(invoke) => matches!(invoke.base.as_str(), "Ok" | "Error" | "Some"),
        _ => false,
    }
}

/// Shifts cached hints through `state.pending_deltas`, dropping any hint whose
/// byte offset or line was touched by an edit, and filters to `visible`.
pub fn shift_cached_hints(state: &CachedHintState, line_index: &LineIndex, visible: Range) -> Vec<InlayHint> {
    let mut out = Vec::new();
    'hints: for anchored in &state.hints {
        let mut byte_offset = anchored.byte_offset;
        let mut line = anchored.line as isize;
        for delta in &state.pending_deltas {
            if (byte_offset >= delta.old_start && byte_offset <= delta.old_end)
                || (line >= delta.old_start_line as isize && line <= delta.old_end_line as isize)
            {
                continue 'hints;
            }
            if byte_offset > delta.old_end {
                let byte_delta = delta.new_len as isize - (delta.old_end - delta.old_start) as isize;
                byte_offset = (byte_offset as isize + byte_delta).max(0) as usize;
                line += delta.line_delta;
            }
        }
        let mut hint = anchored.hint.clone();
        hint.position = line_index.position(byte_offset);
        let in_visible = (hint.position.line, hint.position.character) >= (visible.start.line, visible.start.character)
            && (hint.position.line, hint.position.character) <= (visible.end.line, visible.end.character);
        if in_visible {
            out.push(hint);
        }
    }
    out.sort_by_key(|hint| (hint.position.line, hint.position.character));
    out
}

fn obvious_initializer_text(text: &str, range: SourceRange) -> bool {
    let Some(after_range) = text.get(range.end..) else { return false };
    let line_end = after_range.find('\n').map_or(text.len(), |offset| range.end + offset);
    let Some(tail) = text.get(range.end..line_end) else { return false };
    let Some(equal) = tail.find('=') else { return false };
    let Some(after_equal) = tail.get(equal + 1..) else { return false };
    let value = after_equal.trim_start();
    value.starts_with('"')
        || value.starts_with('\'')
        || value.chars().next().is_some_and(|character| character.is_ascii_digit() || character == '-')
        || value.starts_with("true")
        || value.starts_with("false")
}

fn render_hint_with_config<F>(line_index: &LineIndex, hint: EditorTypeHint, config: &InlayHintConfig, resolve_decl_location: &mut F) -> Option<InlayHint>
where
    F: FnMut(&str) -> Option<Location>,
{
    let return_hint = hint.kind == EditorTypeHintKind::Return;
    let formal_text = hint.formal.as_ref().and_then(|presentation| match presentation {
        FormalPresentation::Known(_) | FormalPresentation::Dynamic => Some(presentation.text()),
        _ => None,
    });

    let (raw_type_text, raw_label, tooltip) = if let Some(text) = formal_text {
        let label = crate::presentation::inlay_type_label(&text, return_hint);
        (text, label, None)
    } else {
        if hint.formal.is_some() && !matches!(hint.formal.as_ref(), Some(FormalPresentation::Unknown)) {
            return None;
        }
        let fact = hint.advisory.as_ref()?;
        if matches!(fact.shape, ValueShape::Unknown) || (config.policy == HintPolicy::Stable && matches!(fact.confidence, AdvisoryConfidence::Heuristic)) {
            return None;
        }
        let rendered = AdvisoryPresenter::present_shape(&fact.shape);
        (
            rendered.clone(),
            crate::presentation::inlay_type_label(&rendered, return_hint),
            Some(crate::presentation::advisory_tooltip(
                &rendered,
                if return_hint { "return value" } else { "runtime value" },
            )),
        )
    };

    let display_label = truncate_hint_label(&raw_label, config.max_length);
    let label = build_clickable_label(&display_label, resolve_decl_location);
    let data = serde_json::to_value(ResolveHintData {
        type_text: raw_type_text,
        is_return: return_hint,
    })
    .ok();

    Some(InlayHint {
        position: line_index.position(hint.insertion_offset),
        label,
        kind: Some(InlayHintKind::TYPE),
        text_edits: None,
        tooltip: tooltip.map(|value| {
            InlayHintTooltip::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value,
            })
        }),
        padding_left: Some(true),
        padding_right: None,
        data,
    })
}

/// Splits a rendered hint label into clickable [`InlayHintLabelPart`]s when
/// `resolve_decl_location` resolves one or more nominal identifier segments.
fn build_clickable_label<F>(label: &str, resolve_decl_location: &mut F) -> InlayHintLabel
where
    F: FnMut(&str) -> Option<Location>,
{
    let mut parts = Vec::new();
    let mut any_linked = false;
    let mut cursor = 0usize;
    let bytes = label.as_bytes();
    while cursor < bytes.len() {
        let ch = label[cursor..].chars().next().unwrap();
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = cursor;
            cursor += ch.len_utf8();
            while cursor < bytes.len() {
                let next = label[cursor..].chars().next().unwrap();
                if next.is_ascii_alphanumeric() || next == '_' {
                    cursor += next.len_utf8();
                } else {
                    break;
                }
            }
            let ident = &label[start..cursor];
            let location = resolve_decl_location(ident);
            any_linked |= location.is_some();
            parts.push(InlayHintLabelPart {
                value: ident.to_string(),
                tooltip: None,
                location,
                command: None,
            });
        } else {
            let start = cursor;
            cursor += ch.len_utf8();
            while cursor < bytes.len() {
                let next = label[cursor..].chars().next().unwrap();
                if next.is_ascii_alphabetic() || next == '_' {
                    break;
                }
                cursor += next.len_utf8();
            }
            parts.push(InlayHintLabelPart {
                value: label[start..cursor].to_string(),
                tooltip: None,
                location: None,
                command: None,
            });
        }
    }
    if any_linked {
        InlayHintLabel::LabelParts(parts)
    } else {
        InlayHintLabel::String(label.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::obvious_initializer_text;
    use telos_common::range::SourceRange;

    #[test]
    fn review_m1_01_ascii_initializer_is_detected_after_range() {
        assert!(obvious_initializer_text("let count = 42\n", SourceRange::new(0, 9)));
    }

    #[test]
    fn review_m1_02_utf8_before_initializer_keeps_byte_range_safe() {
        assert!(obvious_initializer_text("let café = 42\n", SourceRange::new(0, 10)));
    }

    #[test]
    fn review_m1_03_interior_utf8_offset_never_panics() {
        let result = std::panic::catch_unwind(|| obvious_initializer_text("let café = 42\n", SourceRange::new(0, 9)));
        assert!(result.is_ok(), "initializer suppression must not panic on an invalid UTF-8 boundary");
    }

    #[test]
    fn review_m1_04_out_of_bounds_range_is_safe() {
        let result = std::panic::catch_unwind(|| obvious_initializer_text("let value = 1", SourceRange::new(0, 100)));
        assert!(result.is_ok());
        assert!(!result.expect("closure result"));
    }

    #[test]
    fn review_m1_05_non_literal_initializer_is_not_obvious() {
        assert!(!obvious_initializer_text("let value = other\n", SourceRange::new(0, 10)));
    }

    #[test]
    fn ast_obvious_initializer_handles_literals_and_constructors() {
        let src = "let a = 42\nlet p = Point(1, 2)\nlet x = foo()\n";
        let parsed = telos_ast::parser::parse(src, 0);
        let a_start = src.find('a').unwrap();
        let p_start = src.find("p =").unwrap();
        let x_start = src.find("x =").unwrap();
        assert!(super::obvious_initializer_ast(&parsed.program, SourceRange::new(a_start, a_start + 1), false));
        assert!(!super::obvious_initializer_ast(&parsed.program, SourceRange::new(p_start, p_start + 1), false));
        assert!(super::obvious_initializer_ast(&parsed.program, SourceRange::new(p_start, p_start + 1), true));
        assert!(!super::obvious_initializer_ast(&parsed.program, SourceRange::new(x_start, x_start + 1), true));
    }

    #[test]
    fn truncation_and_arg_name_matching_work() {
        assert_eq!(super::truncate_hint_label(": Map<String, List<Int>>", Some(10)), ": Map<Str…");
        assert_eq!(super::truncate_hint_label(": Int", Some(25)), ": Int");
        assert!(super::arg_matches_param_name("count", "count"));
        assert!(super::arg_matches_param_name("_count", "Count"));
        assert!(!super::arg_matches_param_name("count", "other"));
    }

    #[test]
    fn clickable_label_parts_link_resolved_nominal_types() {
        use tower_lsp::lsp_types::{InlayHintLabel, Location, Position, Range, Url};
        let label = ": Result<Bool, CliError>";
        let out = super::build_clickable_label(label, &mut |name| {
            matches!(name, "Result" | "Bool").then(|| Location {
                uri: Url::parse("file:///universe/core.telos").unwrap(),
                range: Range::new(Position::new(0, 0), Position::new(0, 1)),
            })
        });
        let InlayHintLabel::LabelParts(parts) = out else {
            panic!("expected LabelParts");
        };
        assert_eq!(parts.iter().filter(|p| p.location.is_some()).count(), 2);
    }

    #[test]
    fn hints_fingerprint_changes_on_label_change() {
        use tower_lsp::lsp_types::{InlayHint, InlayHintLabel, Position};
        let mk = |s: &str| {
            vec![super::AnchoredInlayHint {
                byte_offset: 5,
                line: 0,
                hint: InlayHint {
                    position: Position::new(0, 5),
                    label: InlayHintLabel::String(s.to_string()),
                    kind: None,
                    text_edits: None,
                    tooltip: None,
                    padding_left: None,
                    padding_right: None,
                    data: None,
                },
            }]
        };
        let fp1 = super::hints_fingerprint(&mk(": Int"));
        assert_eq!(fp1, super::hints_fingerprint(&mk(": Int")));
        assert_ne!(fp1, super::hints_fingerprint(&mk(": String")));
    }
}
