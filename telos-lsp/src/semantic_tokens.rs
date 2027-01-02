//! `textDocument/semanticTokens/full` (Stage 5, ADR-0056, `docs/forge/units/
//! U-LSP/plan.md` "Stage 5"): a flat, lexer-driven token-coloring pass.
//!
//! The base pass walks [`telos_ast::lexer::Lexer`] token-by-token and
//! classifies each [`Token`] in isolation, with no AST context — it cannot
//! by itself distinguish a class/method **definition** name from a
//! **reference** to one. What it already strictly improves on the TextMate
//! grammar it will eventually demote (DEC-VSP-C, not yet flipped): exact
//! string/comment boundaries and no false-positive keyword matches inside
//! string literals, because it is driven by the real lexer rather than
//! regexes. A second, AST-assisted pass (below) refines names whose role is
//! established by syntax, including declaration names and collection heads.
//!
//! Comments (including Phaldoc `///`/`//!`) are invisible to this token
//! source — `Lexer::skip_trivia` discards them before they ever reach the
//! `Iterator<Item = Spanned<Token, ..>>` stream — so comment coloring is out
//! of scope for this stage; the TextMate grammar still covers it.
//!
//! ## AST-assisted refinement
//!
//! On top of the flat lexer pass, [`tokens_for_request`] walks the parsed
//! [`telos_ast::ast::Program`] stored in the same document snapshot. It
//! refines declaration names and source categories from AST-owned spans,
//! including initializer names, explicit Map heads and bare keys, Record
//! labels, and the combined `#{` Set opener. Stored properties retain their
//! declaration and backing-field spans. Expression traversal follows nested
//! children, so collection syntax receives the same roles at a statement root
//! or inside a call, operator, or control-flow expression.
//!
//! This targeted refinement keys off AST-owned source ranges instead of
//! searching token text. A name may occur incidentally elsewhere in a
//! declaration, and a spelling such as `Map` may have different roles in a
//! Map head and an ordinary variable reference. If parsing produces no usable
//! [`Program`] (e.g. the document is empty), the flat pass's coloring remains
//! untouched; refinements apply only to exact AST-owned spans.

use telos_ast::ast::{BehaviorMember, ClassMember, Expr, Statement};
use telos_ast::lexer::Lexer;
use telos_ast::token::{StringSegment, Token};
use telos_common::range::SourceRange;
use tower_lsp::lsp_types::{Range, SemanticToken, SemanticTokenModifier, SemanticTokenType, SemanticTokensEdit, SemanticTokensLegend};

use crate::line_index::LineIndex;
use crate::request_context::{RequestContext, SourceMatch};

/// The semantic token types this server declares, in legend order.
///
/// The index of a [`SemanticTokenKind`] variant in this array *is* the
/// wire-format `token_type` index [`encode`] writes into each
/// [`SemanticToken`] — the two must stay in lock-step, which is why
/// [`SemanticTokenKind::legend_index`] is the only place that indexes into
/// it.
///
/// `"selector"` is a server-defined custom token type (legal per the LSP
/// spec — `SemanticTokensLegend.token_types` is server-declared, not
/// restricted to the standard set) for Telos's `#name`/`#sel(...)` symbol
/// literals, which have no natural fit among the standard LSP token types.
const TOKEN_TYPES: &[SemanticTokenType] = &[
    SemanticTokenType::KEYWORD,
    SemanticTokenType::VARIABLE,
    SemanticTokenType::STRING,
    SemanticTokenType::NUMBER,
    SemanticTokenType::new("selector"),
    SemanticTokenType::OPERATOR,
    SemanticTokenType::CLASS,
    SemanticTokenType::METHOD,
    SemanticTokenType::PARAMETER,
    SemanticTokenType::PROPERTY,
];

/// A classified token's semantic kind, corresponding 1:1 to a slot in
/// [`TOKEN_TYPES`].
///
/// No [`SemanticTokenModifier`](tower_lsp::lsp_types::SemanticTokenModifier)s
/// are emitted in this first cut (empty legend) — see the module-level
/// judgment call recorded in `docs/forge/DEFERRED.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SemanticTokenKind {
    /// A reserved keyword (`let`, `if`, `class`, `self`, `and`, …).
    Keyword,
    /// An [`Token::Identifier`] — a variable, field, class, or method name.
    /// The flat pass cannot yet distinguish these roles from each other.
    Variable,
    /// A string literal (whole [`Token::String`], or one literal run /
    /// delimiter span of a [`Token::StringInterp`]).
    String,
    /// A [`Token::Number`] literal.
    Number,
    /// A selector/symbol prefix (`Token::Hash`), quoted symbol, Map bare key,
    /// or Set opener (`#{`). The parser owns selector-spec components
    /// following a hash and gives them their own source ranges.
    Selector,
    /// A binary/unary/compound-assignment operator (`+`, `==`, `+=`, `??`,
    /// …). Structural punctuation (parens, braces, brackets, comma, dot,
    /// colon, arrows) is deliberately left uncolored — see the module's
    /// recorded judgment call.
    Operator,
    /// A `class` declaration's own name or an explicit Map literal head.
    Class,
    /// A method/getter/setter/initializer declaration's own name (the
    /// AST-assisted refinement pass's upgrade of the flat pass's
    /// [`Variable`](Self::Variable) at the declaration's own `name_range` —
    /// see the module doc's "AST-assisted refinement" section).
    Method,
    /// A parameter declaration or reference.
    Parameter,
    /// A field or property declaration or reference.
    Property,
}

impl SemanticTokenKind {
    /// The index of this kind's [`SemanticTokenType`] in [`TOKEN_TYPES`],
    /// i.e. the wire-format `token_type` [`encode`] writes.
    fn legend_index(self) -> u32 {
        match self {
            SemanticTokenKind::Keyword => 0,
            SemanticTokenKind::Variable => 1,
            SemanticTokenKind::String => 2,
            SemanticTokenKind::Number => 3,
            SemanticTokenKind::Selector => 4,
            SemanticTokenKind::Operator => 5,
            SemanticTokenKind::Class => 6,
            SemanticTokenKind::Method => 7,
            SemanticTokenKind::Parameter => 8,
            SemanticTokenKind::Property => 9,
        }
    }
}

/// The 7 semantic token modifiers this server declares, in legend bit order.
const TOKEN_MODIFIERS: &[SemanticTokenModifier] = &[
    SemanticTokenModifier::DECLARATION,
    SemanticTokenModifier::READONLY,
    SemanticTokenModifier::MODIFICATION,
    SemanticTokenModifier::DEPRECATED,
    SemanticTokenModifier::STATIC,
    SemanticTokenModifier::DEFAULT_LIBRARY,
    SemanticTokenModifier::ABSTRACT,
];

const MOD_DECLARATION: u32 = 1 << 0;
#[allow(dead_code)]
const MOD_READONLY: u32 = 1 << 1;
const MOD_MODIFICATION: u32 = 1 << 2;
const MOD_DEPRECATED: u32 = 1 << 3;
const MOD_STATIC: u32 = 1 << 4;
const MOD_DEFAULT_LIBRARY: u32 = 1 << 5;
#[allow(dead_code)]
const MOD_ABSTRACT: u32 = 1 << 6;

/// Builds the [`SemanticTokensLegend`] this server advertises at
/// `initialize` time (`capabilities.semantic_tokens_provider.legend`).
pub fn legend() -> SemanticTokensLegend {
    SemanticTokensLegend {
        token_types: TOKEN_TYPES.to_vec(),
        token_modifiers: TOKEN_MODIFIERS.to_vec(),
    }
}

/// Classifies one non-string [`Token`], returning its [`SemanticTokenKind`]
/// or `None` if the token is deliberately left uncolored (structural
/// punctuation, [`Token::Newline`], [`Token::Eof`]).
///
/// [`Token::String`] and [`Token::StringInterp`] are **not** handled here —
/// callers must intercept them before reaching this function, since
/// [`Token::StringInterp`] expands to more than one emitted range (see
/// [`push_string_interp`]).
fn classify(token: &Token) -> Option<SemanticTokenKind> {
    use SemanticTokenKind::{Keyword, Number, Operator, Selector, Variable};
    match token {
        Token::Let
        | Token::Const
        | Token::Fn
        | Token::Class
        | Token::Abstract
        | Token::Sealed
        | Token::Data
        | Token::Trait
        | Token::Match
        | Token::Where
        | Token::TypeKw
        | Token::Return
        | Token::True
        | Token::False
        | Token::If
        | Token::Else
        | Token::While
        | Token::For
        | Token::Break
        | Token::Continue
        | Token::Impl
        | Token::Import
        | Token::From
        | Token::Export
        | Token::Expose
        | Token::SelfKw
        | Token::Super
        | Token::In
        | Token::Then
        | Token::As
        | Token::Is
        | Token::And
        | Token::Or
        | Token::Not
        | Token::Static
        | Token::Construct
        | Token::Throw
        | Token::Try
        | Token::Native
        | Token::Internal
        | Token::Private
        | Token::Protected
        | Token::Module
        | Token::Package
        | Token::Foreign
        | Token::Intrinsic
        | Token::Final
        | Token::Primitive => Some(Keyword),

        Token::Identifier(_) | Token::FieldIdentifier(_) => Some(Variable),

        Token::Int { .. } | Token::Float(_) | Token::Imaginary { .. } | Token::NumericSuffix { .. } => Some(Number),

        Token::Hash | Token::QuotedSymbol(_) => Some(Selector),

        Token::Equal
        | Token::EqualEqual
        | Token::TripleEqual
        | Token::BangEqual
        | Token::Less
        | Token::LessEqual
        | Token::Greater
        | Token::GreaterEqual
        | Token::Subtype
        | Token::TypeLambdaArrow
        | Token::FatArrow
        | Token::Spaceship
        | Token::PlusEqual
        | Token::MinusEqual
        | Token::AsteriskEqual
        | Token::SlashEqual
        | Token::PercentEqual
        | Token::CoalesceQuestion
        | Token::QuestionDot
        | Token::Bang
        | Token::Plus
        | Token::Minus
        | Token::Asterisk
        | Token::DoubleAsterisk
        | Token::TripleAsterisk
        | Token::Slash
        | Token::Percent
        | Token::Power
        | Token::SlashTilde
        | Token::ShiftLeft
        | Token::ShiftRight
        | Token::Ampersand
        | Token::Pipe
        | Token::Conforms
        | Token::Caret
        | Token::Tilde => Some(Operator),

        // `#{` is a single lexer token. Keep the complete AST-visible Set
        // opener highlighted as a selector-like collection marker rather
        // than pretending the lexer emitted a standalone `#` span.
        Token::SetLBrace => Some(Selector),

        // Structural punctuation, left uncolored (judgment call — see
        // `docs/forge/DEFERRED.md`).
        Token::LParen
        | Token::RParen
        | Token::LBrace
        | Token::RBrace
        | Token::LBracket
        | Token::RBracket
        | Token::Semicolon
        | Token::Newline
        | Token::Colon
        | Token::ColonColon
        | Token::Comma
        | Token::Dot
        | Token::DotDot
        | Token::DotDotEqual
        | Token::DotDotDot
        | Token::Arrow
        | Token::Question
        | Token::At
        | Token::AtBang
        | Token::Underscore
        | Token::Eof => None,

        // Handled by the caller before `classify` is reached.
        Token::String(_) | Token::StringInterp(_) | Token::Char(_) => None,
    }
}

/// One classified token, in absolute byte-offset coordinates into the
/// top-level document text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RawToken {
    /// Half-open byte-range start, absolute into the document text.
    start: usize,
    /// Half-open byte-range end, absolute into the document text.
    end: usize,
    /// The classified kind.
    kind: SemanticTokenKind,
    /// Bitset matching [`TOKEN_MODIFIERS`].
    modifiers: u32,
}

/// Lexes `text` and appends every classified [`RawToken`] to `out`, in
/// ascending source order.
///
/// `offset` is added to every byte position the lexer reports, so this can
/// be called recursively on a `\(expr)` interpolation body (whose own
/// [`Lexer`] runs over just `expr`'s source, position 0) and still produce
/// absolute offsets into the original document.
fn collect_tokens(text: &str, offset: usize, out: &mut Vec<RawToken>) {
    let lexed = Lexer::new(text).filter_map(Result::ok).collect::<Vec<_>>();
    collect_tokens_from_lexed(&lexed, offset, out);
}

fn collect_tokens_from_lexed(lexed: &[(usize, Token, usize)], offset: usize, out: &mut Vec<RawToken>) {
    let mut attribute_marker = false;
    for (start, token, end) in lexed {
        match token {
            Token::StringInterp(segments) => {
                push_string_interp(segments, offset, offset + start, offset + end, out);
            }
            Token::String(_) | Token::Char(_) => out.push(RawToken {
                start: offset + start,
                end: offset + end,
                kind: SemanticTokenKind::String,
                modifiers: 0,
            }),
            other => {
                let kind = if attribute_marker && is_builtin_attribute_name(other) {
                    Some(SemanticTokenKind::Keyword)
                } else {
                    classify(other)
                };
                attribute_marker = matches!(other, Token::At);
                if let Some(kind) = kind {
                    out.push(RawToken {
                        start: offset + start,
                        end: offset + end,
                        kind,
                        modifiers: 0,
                    });
                }
            }
        }
    }
}

/// Upgrades operator spellings immediately following a contiguous `#` to
/// selector tokens. The lexer intentionally emits the hash and operator as
/// separate tokens; the parser decides whether their adjacency forms a
/// symbol, so this pass mirrors that same source-boundary rule for editor
/// coloring. Whitespace-separated `# +` remains unchanged and is not a valid
/// parser symbol.
fn apply_symbol_operator_overrides(text: &str, raw: &mut Vec<RawToken>) {
    let operator_spellings = [
        "***", "**", "~/", "<<", ">>", "==", "!=", "<=", ">=", "?.", "??", "...", "+", "-", "*", "/", "%", "&", "|", "^", "~", "<", ">", "!", "?",
    ];
    let hash_ranges = raw
        .iter()
        .filter(|token| token.kind == SemanticTokenKind::Selector && text.as_bytes().get(token.start) == Some(&b'#'))
        .map(|token| (token.start, token.end))
        .collect::<Vec<_>>();
    for (_, hash_end) in hash_ranges {
        let Some(rest) = text.get(hash_end..) else { continue };
        let Some(spelling) = operator_spellings.iter().find(|spelling| rest.starts_with(**spelling)) else {
            continue;
        };
        let end = hash_end + spelling.len();
        let boundary = text
            .as_bytes()
            .get(end)
            .copied()
            .is_none_or(|byte| byte.is_ascii_whitespace() || matches!(byte, b'(' | b'[' | b'=' | b'.' | b',' | b')' | b']'));
        if !boundary {
            continue;
        }
        if let Some(token) = raw.iter_mut().find(|token| token.start == hash_end && token.end == end) {
            token.kind = SemanticTokenKind::Selector;
        } else {
            raw.push(RawToken {
                start: hash_end,
                end,
                kind: SemanticTokenKind::Selector,
                modifiers: 0,
            });
        }
    }
    raw.sort_by_key(|token| (token.start, token.end));
}

fn is_builtin_attribute_name(token: &Token) -> bool {
    match token {
        Token::Construct | Token::Class => true,
        Token::Identifier(name) => matches!(
            name.as_str(),
            "constructor"
                | "get"
                | "set"
                | "data"
                | "sealed"
                | "variant"
                | "invariant"
                | "requires"
                | "ensures"
                | "native"
                | "ignore"
                | "private"
                | "protected"
                | "On"
        ),
        _ => false,
    }
}

/// Expands one [`Token::StringInterp`] into its constituent ranges:
/// alternating `string`-colored literal/delimiter runs and recursively
/// classified `\(expr)` bodies.
///
/// [`StringSegment::Literal`] runs don't carry their own byte span (escape
/// decoding changes their length relative to the source), so the literal
/// **gaps** between consecutive [`StringSegment::Expr`] sub-ranges (and
/// between the string's opening/closing quotes and the first/last
/// interpolation) are colored `string` instead; each `Expr` body is
/// recursed into via [`collect_tokens`] so its own tokens classify as their
/// own kinds (e.g. `"a \(x + 1) b"` yields `string`, `x`, `+`, `1`,
/// `string` — not one giant `string` token).
fn push_string_interp(segments: &[StringSegment], input_offset: usize, token_start: usize, token_end: usize, out: &mut Vec<RawToken>) {
    let mut cursor = token_start;
    for segment in segments {
        let StringSegment::Expr { source, range } = segment else {
            continue;
        };
        // `range.start` is the byte offset of the expression body within the lexer input;
        // the `\(` opener itself is 2 bytes before it.
        let expr_open = input_offset + range.start;
        let backslash_paren = expr_open.saturating_sub(2);
        if backslash_paren > cursor {
            out.push(RawToken {
                start: cursor,
                end: backslash_paren,
                kind: SemanticTokenKind::String,
                modifiers: 0,
            });
        }
        collect_tokens(source, expr_open, out);
        // Past the expression body and its closing `)`.
        cursor = input_offset + range.end + 1;
    }
    if token_end > cursor {
        out.push(RawToken {
            start: cursor,
            end: token_end,
            kind: SemanticTokenKind::String,
            modifiers: 0,
        });
    }
}

/// Splits any [`RawToken`] spanning multiple lines into line-local fragments,
/// excluding line terminators (LF and CRLF) and skipping zero-length fragments.
fn line_localize(text: &str, raw: &[RawToken]) -> Vec<RawToken> {
    let mut out = Vec::with_capacity(raw.len());
    let bytes = text.as_bytes();
    for token in raw {
        if token.start >= token.end || token.start >= bytes.len() {
            continue;
        }
        let mut frag_start = token.start;
        let mut p = token.start;
        let limit = token.end.min(bytes.len());
        while p < limit {
            if bytes[p] == b'\n' || bytes[p] == b'\r' {
                if p > frag_start {
                    out.push(RawToken {
                        start: frag_start,
                        end: p,
                        kind: token.kind,
                        modifiers: token.modifiers,
                    });
                }
                if bytes[p] == b'\r' && p + 1 < limit && bytes[p + 1] == b'\n' {
                    p += 2;
                } else {
                    p += 1;
                }
                frag_start = p;
            } else {
                p += 1;
            }
        }
        if limit > frag_start {
            out.push(RawToken {
                start: frag_start,
                end: limit,
                kind: token.kind,
                modifiers: token.modifiers,
            });
        }
    }
    out
}

/// Encodes classified, absolute-offset [`RawToken`]s into the LSP
/// delta-encoded [`SemanticToken`] wire format.
///
/// Each token's `delta_line`/`delta_start` are relative to the **previous**
/// token in `raw` (zero for the first), per the LSP spec; `raw` must already
/// be in ascending source order ([`collect_tokens`] preserves this — it
/// never reorders the lexer's own output, including its recursive
/// interpolation expansion).
fn encode(text: &str, line_index: &LineIndex, raw: &[RawToken]) -> Vec<SemanticToken> {
    let mut localized = line_localize(text, raw);
    localized.sort_by_key(|token| (token.start, token.end));
    localized.dedup_by(|a, b| a.start == b.start && a.end == b.end);

    let mut result = Vec::with_capacity(localized.len());
    let mut prev_line = 0u32;
    let mut prev_start = 0u32;
    let mut prev_end_char = 0u32;
    for token in &localized {
        if token.start >= token.end || token.end > text.len() || !text.is_char_boundary(token.start) || !text.is_char_boundary(token.end) {
            continue;
        }
        let start_pos = line_index.position(token.start);
        let length: u32 = text[token.start..token.end].chars().map(|c| c.len_utf16() as u32).sum();
        if length == 0 {
            continue;
        }
        if !result.is_empty() && (start_pos.line < prev_line || (start_pos.line == prev_line && start_pos.character < prev_end_char)) {
            continue;
        }

        let delta_line = start_pos.line - prev_line;
        let delta_start = if delta_line == 0 {
            start_pos.character - prev_start
        } else {
            start_pos.character
        };

        result.push(SemanticToken {
            delta_line,
            delta_start,
            length,
            token_type: token.kind.legend_index(),
            token_modifiers_bitset: token.modifiers,
        });

        prev_line = start_pos.line;
        prev_start = start_pos.character;
        prev_end_char = start_pos.character + length;
    }
    result
}

/// Computes a minimal LSP `SemanticTokensDelta` edit list between `previous`
/// and `next` using a canonical 5-`u32` prefix/suffix diff.
///
/// Returns an empty `Vec` when the two token streams are identical.
pub fn compute_token_delta(previous: &[SemanticToken], next: &[SemanticToken]) -> Vec<SemanticTokensEdit> {
    if previous == next {
        return Vec::new();
    }
    let common_prefix = previous.iter().zip(next.iter()).take_while(|(a, b)| a == b).count();
    let prev_tail = &previous[common_prefix..];
    let next_tail = &next[common_prefix..];
    let common_suffix = prev_tail.iter().rev().zip(next_tail.iter().rev()).take_while(|(a, b)| a == b).count();

    let delete_tokens = prev_tail.len() - common_suffix;
    let insert_end = next_tail.len() - common_suffix;
    let data = if insert_end > 0 { Some(next_tail[..insert_end].to_vec()) } else { None };

    vec![SemanticTokensEdit {
        start: (common_prefix * 5) as u32,
        delete_count: (delete_tokens * 5) as u32,
        data,
    }]
}

/// Filters a delta-encoded semantic token slice to `range` (inclusive of
/// `range.start.line..=range.end.line`), re-anchoring relative deltas from
/// the first emitted token.
pub fn tokens_for_range(tokens: &[SemanticToken], range: Range) -> Vec<SemanticToken> {
    let mut abs_line = 0u32;
    let mut abs_start = 0u32;
    let mut out = Vec::new();
    let mut prev_line = 0u32;
    let mut prev_start = 0u32;

    for token in tokens {
        abs_line += token.delta_line;
        abs_start = if token.delta_line == 0 {
            abs_start + token.delta_start
        } else {
            token.delta_start
        };
        if abs_line < range.start.line {
            continue;
        }
        if abs_line > range.end.line {
            break;
        }
        let delta_line = abs_line - prev_line;
        let delta_start = if delta_line == 0 { abs_start - prev_start } else { abs_start };
        out.push(SemanticToken {
            delta_line,
            delta_start,
            length: token.length,
            token_type: token.token_type,
            token_modifiers_bitset: token.token_modifiers_bitset,
        });
        prev_line = abs_line;
        prev_start = abs_start;
    }
    out
}

/// Computes semantic tokens from one coherent document/generation pair,
/// lexing the buffer only once (`P2-2`).
pub fn tokens_for_request(request: &RequestContext) -> Vec<SemanticToken> {
    let text = &request.document.text;
    let lexed = Lexer::new(text).filter_map(Result::ok).collect::<Vec<_>>();
    let mut raw = Vec::new();
    collect_tokens_from_lexed(&lexed, 0, &mut raw);
    apply_contextual_mut_overrides_from_tokens(&lexed, &mut raw);
    apply_contextual_any_overrides_from_tokens(text, &lexed, &mut raw);
    apply_symbol_operator_overrides(text, &mut raw);
    if matches!(request.source_match, SourceMatch::Exact)
        && let (Some(compiler), Some(module)) = (request.compiler.as_deref(), request.compiler_module())
        && let Some(source) = compiler.source_index.module(module)
    {
        apply_compiler_occurrence_overrides(compiler, source, &mut raw);
        apply_decl_name_overrides_program(&request.document.parse.program, &mut raw);
    } else {
        // The parse is owned by DocumentSnapshot. Never reparse live text in
        // this fallback: declaration ranges must come from the same source
        // revision as the line index and lexer input.
        apply_decl_name_overrides_program(&request.document.parse.program, &mut raw);
    }
    encode(text, &request.document.line_index, &raw)
}

fn apply_contextual_mut_overrides_from_tokens(tokens: &[(usize, Token, usize)], raw: &mut [RawToken]) {
    let ranges = crate::contextual::contextual_mut_ranges_from_tokens(tokens);
    for token in raw {
        if ranges.contains(&(token.start, token.end)) {
            token.kind = SemanticTokenKind::Keyword;
        }
    }
}

fn apply_contextual_any_overrides_from_tokens(text: &str, tokens: &[(usize, Token, usize)], raw: &mut [RawToken]) {
    let ranges = crate::contextual::contextual_any_ranges_from_tokens(text, tokens);
    for token in raw {
        if ranges.contains(&(token.start, token.end)) {
            token.kind = SemanticTokenKind::Keyword;
        }
    }
}

#[cfg(test)]
fn apply_contextual_any_overrides(text: &str, raw: &mut [RawToken]) {
    let ranges = crate::contextual::contextual_any_ranges(text);
    for token in raw {
        if ranges.contains(&(token.start, token.end)) {
            token.kind = SemanticTokenKind::Keyword;
        }
    }
}

fn apply_compiler_occurrence_overrides(
    compiler: &telos_semantic::SemanticSnapshot,
    source: &telos_semantic::source_index::ModuleSourceIndex,
    raw: &mut [RawToken],
) {
    let mut occurrences_map = std::collections::BTreeMap::new();
    for occurrence in source.occurrences.all() {
        let mut mods = 0u32;
        if occurrence.role == telos_semantic::source_index::OccurrenceRole::Declaration {
            mods |= MOD_DECLARATION;
        } else if occurrence.role == telos_semantic::source_index::OccurrenceRole::Write {
            mods |= MOD_MODIFICATION;
        }
        if let Some(target) = compiler.source_index.target_for(&occurrence.site) {
            match target {
                telos_semantic::SemanticTargetId::Callable(callable) => {
                    if callable.side == telos_semantic::DispatchSide::Class {
                        mods |= MOD_STATIC;
                    }
                    if compiler.deprecations.callable(callable).is_some() {
                        mods |= MOD_DEPRECATED;
                    }
                    if callable.owner.module().project == telos_modules::ProjectIdentity::Universe {
                        mods |= MOD_DEFAULT_LIBRARY;
                    }
                }
                telos_semantic::SemanticTargetId::Declaration(decl) if decl.module.project == telos_modules::ProjectIdentity::Universe => {
                    mods |= MOD_DEFAULT_LIBRARY;
                }
                _ => {}
            }
        }
        occurrences_map.insert((occurrence.range.start, occurrence.range.end), (occurrence.kind, mods));
    }
    for token in raw.iter_mut() {
        if let Some((kind, mods)) = occurrences_map.get(&(token.start, token.end)) {
            token.kind = match kind {
                telos_semantic::source_index::OccurrenceKind::Parameter => SemanticTokenKind::Parameter,
                telos_semantic::source_index::OccurrenceKind::Binding => SemanticTokenKind::Variable,
                telos_semantic::source_index::OccurrenceKind::Field => SemanticTokenKind::Property,
                telos_semantic::source_index::OccurrenceKind::Member => SemanticTokenKind::Method,
                telos_semantic::source_index::OccurrenceKind::Declaration => SemanticTokenKind::Class,
                telos_semantic::source_index::OccurrenceKind::Module => SemanticTokenKind::Variable,
                telos_semantic::source_index::OccurrenceKind::Operator => SemanticTokenKind::Operator,
            };
            token.modifiers |= *mods;
        }
    }
}

/// Upgrades every flat-pass token in `raw` whose byte range exactly matches a
/// `class`/method/getter/setter/initializer declaration's own name span to
/// [`SemanticTokenKind::Class`]/[`SemanticTokenKind::Method`] — the
/// AST-assisted refinement pass described in the module doc.
///
/// Uses the parsed program from the matching document snapshot to collect
/// declaration-name and collection-syntax spans; the flat lexer pass in
/// `raw` is left as-is for every span this walk does not find. `raw` must
/// already be in the ascending
/// source order [`collect_tokens`] produces; synthetic index-bracket tokens
/// are appended and the final sequence is resorted by source range.
fn apply_decl_name_overrides_program(program: &telos_ast::ast::Program, raw: &mut Vec<RawToken>) {
    let mut decls = Vec::new();
    collect_decl_names(&program.statements, &mut decls);
    if decls.is_empty() {
        return;
    }
    // `decls` is small in practice (one entry per declaration in the file),
    // so a linear scan per raw token is simplest and fast enough; no need
    // for a `HashMap` keyed on `(start, end)`.
    for token in raw.iter_mut() {
        if let Some(decl) = decls.iter().find(|decl| decl.range.start == token.start && decl.range.end == token.end) {
            token.kind = decl.kind;
        }
    }

    // Index declarations use their brackets as their complete name range;
    // the flat lexer intentionally leaves ordinary brackets uncolored. Emit
    // only those declaration brackets so subscript methods still have a
    // visible method token without recoloring ordinary indexing expressions.
    for decl in decls.iter().filter(|decl| decl.is_index) {
        if decl.range.end.saturating_sub(decl.range.start) >= 2 {
            raw.push(RawToken {
                start: decl.range.start,
                end: decl.range.start + 1,
                kind: decl.kind,
                modifiers: 0,
            });
            raw.push(RawToken {
                start: decl.range.end - 1,
                end: decl.range.end,
                kind: decl.kind,
                modifiers: 0,
            });
        }
    }
    raw.sort_by_key(|token| (token.start, token.end));
}

#[derive(Clone, Copy)]
struct DeclNameOverride {
    range: SourceRange,
    kind: SemanticTokenKind,
    is_index: bool,
}

/// Recursively collects declaration-name and collection-syntax token
/// overrides reachable from `statements`, appending them to `out`.
///
/// Expression traversal follows child expressions so collection literals
/// receive the same syntax roles whether they appear at statement roots or
/// nested under calls, operators, and control-flow expressions.
#[allow(deprecated)]
fn collect_decl_names(statements: &[Statement], out: &mut Vec<DeclNameOverride>) {
    for statement in statements {
        match statement {
            Statement::Class(class_def) => {
                out.push(DeclNameOverride {
                    range: class_def.name_range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
                if let Some(range) = class_def.deriving_range {
                    out.push(DeclNameOverride {
                        range,
                        kind: SemanticTokenKind::Keyword,
                        is_index: false,
                    });
                }
                for derivation in &class_def.derivations {
                    out.push(DeclNameOverride {
                        range: derivation.target.root_range,
                        kind: SemanticTokenKind::Class,
                        is_index: false,
                    });
                }
                for member in &class_def.members {
                    collect_member_decl_name(member, out);
                }
            }
            Statement::Function(function) => {
                out.push(DeclNameOverride {
                    range: function.behavior.name_range(),
                    kind: SemanticTokenKind::Method,
                    is_index: matches!(function.behavior, BehaviorMember::Index(_)),
                });
                collect_member_body_names(function.behavior.body(), out);
            }
            Statement::TypeAlias(alias) | Statement::TypeDefinition(alias) => {
                out.push(DeclNameOverride {
                    range: alias.name_range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            Statement::Data(data_def) => {
                out.push(DeclNameOverride {
                    range: data_def.name_range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
                if let Some(range) = data_def.deriving_range {
                    out.push(DeclNameOverride {
                        range,
                        kind: SemanticTokenKind::Keyword,
                        is_index: false,
                    });
                }
                for derivation in &data_def.derivations {
                    out.push(DeclNameOverride {
                        range: derivation.target.root_range,
                        kind: SemanticTokenKind::Class,
                        is_index: false,
                    });
                }
            }
            Statement::Trait(trait_def) => {
                out.push(DeclNameOverride {
                    range: trait_def.name_range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
                for member in &trait_def.members {
                    if let Some(member) = member.behavior() {
                        collect_behavior_decl_name(member, out);
                    }
                }
            }
            Statement::Protocol(protocol_def) => {
                out.push(DeclNameOverride {
                    range: protocol_def.name_range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            Statement::Impl(impl_def) => {
                for member in &impl_def.members {
                    if let Some(member) = member.behavior() {
                        collect_behavior_decl_name(member, out);
                    }
                }
            }
            Statement::For(for_stmt) => collect_decl_names_in_expr(&for_stmt.body, out),
            Statement::Let(binding) => {
                if let Some(value) = &binding.value {
                    collect_decl_names_in_expr(value, out);
                }
            }
            Statement::Return(return_stmt) => {
                if let Some(value) = &return_stmt.value {
                    collect_decl_names_in_expr(value, out);
                }
            }
            Statement::Throw { expr, .. } => collect_decl_names_in_expr(expr, out),
            Statement::Expr { expr, .. } => collect_decl_names_in_expr(expr, out),
            Statement::Break { .. } | Statement::Continue { .. } | Statement::Semicolon { .. } | Statement::Export(_) => {}
        }
    }
}

fn collect_behavior_decl_name(member: &BehaviorMember, out: &mut Vec<DeclNameOverride>) {
    match member {
        BehaviorMember::Method(method_def) => {
            if let Some(range) = method_def.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: method_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: false,
            });
            collect_member_body_names(&method_def.body, out);
        }
        BehaviorMember::Getter(getter_def) => {
            if let Some(range) = getter_def.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: getter_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: false,
            });
            collect_member_body_names(&getter_def.body, out);
        }
        BehaviorMember::Setter(setter_def) => {
            if let Some(range) = setter_def.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: setter_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: false,
            });
            collect_member_body_names(&setter_def.body, out);
        }
        BehaviorMember::Index(index_def) => {
            out.push(DeclNameOverride {
                range: index_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: true,
            });
            collect_member_body_names(&index_def.body, out);
        }
    }
}

/// Pushes `member`'s own name-span override (if it has one — a
/// [`ClassMember::Field`] does not) and recurses
/// into its body, mirroring [`collect_decl_names`]'s class-body traversal.
fn collect_member_decl_name(member: &ClassMember, out: &mut Vec<DeclNameOverride>) {
    match member {
        ClassMember::Method(method_def) => {
            if let Some(range) = method_def.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: method_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: false,
            });
            collect_member_body_names(&method_def.body, out);
        }
        ClassMember::Initializer(initializer) => {
            out.push(DeclNameOverride {
                range: initializer.init_range,
                kind: SemanticTokenKind::Keyword,
                is_index: false,
            });
            out.push(DeclNameOverride {
                range: initializer.factory.class_side_range(),
                kind: SemanticTokenKind::Class,
                is_index: false,
            });
            let (range, kind) = match &initializer.factory {
                telos_ast::ast::InitializerFactorySyntax::Primary { self_range } => (*self_range, SemanticTokenKind::Class),
                telos_ast::ast::InitializerFactorySyntax::Named { name_range, .. } => (*name_range, SemanticTokenKind::Method),
            };
            out.push(DeclNameOverride { range, kind, is_index: false });
            collect_member_body_names(&initializer.body, out);
        }
        ClassMember::Getter(getter_def) => {
            if let Some(range) = getter_def.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: getter_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: false,
            });
            collect_member_body_names(&getter_def.body, out);
        }
        ClassMember::Setter(setter_def) => {
            if let Some(range) = setter_def.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: setter_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: false,
            });
            collect_member_body_names(&setter_def.body, out);
        }
        ClassMember::Field(field_def) => {
            if let Some(range) = field_def.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: field_def.name_range,
                kind: SemanticTokenKind::Property,
                is_index: false,
            });
            if let Some(default) = &field_def.default {
                collect_decl_names_in_expr(default, out);
            }
        }
        ClassMember::StoredProperty(property) => {
            if let Some(range) = property.class_side_range {
                out.push(DeclNameOverride {
                    range,
                    kind: SemanticTokenKind::Class,
                    is_index: false,
                });
            }
            out.push(DeclNameOverride {
                range: property.name_range,
                kind: SemanticTokenKind::Property,
                is_index: false,
            });
            match &property.backing {
                telos_ast::ast::PropertyBackingSyntax::Existing { field_range, .. } | telos_ast::ast::PropertyBackingSyntax::Fused { field_range, .. } => out
                    .push(DeclNameOverride {
                        range: *field_range,
                        kind: SemanticTokenKind::Property,
                        is_index: false,
                    }),
                telos_ast::ast::PropertyBackingSyntax::Implicit => {}
            }
            if let Some(default) = &property.default {
                collect_decl_names_in_expr(default, out);
            }
        }
        ClassMember::Delegation(delegation) => {
            out.push(DeclNameOverride {
                range: delegation.name_range,
                kind: SemanticTokenKind::Property,
                is_index: false,
            });
        }
        ClassMember::Index(index_def) => {
            out.push(DeclNameOverride {
                range: index_def.name_range,
                kind: SemanticTokenKind::Method,
                is_index: true,
            });
            collect_member_body_names(&index_def.body, out);
        }
        ClassMember::TypeMember(type_member_def) => {
            let (name_range, is_index) = match &type_member_def.selector {
                telos_ast::ast::TypeMemberSelectorSyntax::Named { range, .. } => (*range, false),
                telos_ast::ast::TypeMemberSelectorSyntax::Subscript { range } => (*range, true),
            };
            out.push(DeclNameOverride {
                range: name_range,
                kind: SemanticTokenKind::Property,
                is_index,
            });
        }
    }
}

fn collect_member_body_names(body: &telos_ast::ast::MemberBody, out: &mut Vec<DeclNameOverride>) {
    match body {
        telos_ast::ast::MemberBody::Declaration => {}
        telos_ast::ast::MemberBody::Expression(expr) => collect_decl_names_in_expr(expr, out),
        telos_ast::ast::MemberBody::Block(statements) => collect_decl_names(statements, out),
    }
}

/// Adds syntax-role refinements from collection AST nodes and descends into
/// nested collection values or block bodies. This deliberately uses parser
/// ranges rather than token-text searches: a `MapLiteral` owns its explicit
/// head, a Record owns its field labels, and a Set owns the combined `#{`
/// opener.
fn collect_decl_names_in_expr(expr: &Expr, out: &mut Vec<DeclNameOverride>) {
    match expr {
        Expr::Block(block_expr) => collect_decl_names(&block_expr.body, out),
        Expr::LexicalBlock(block) => collect_decl_names(&block.body, out),
        Expr::Let(let_expr) => {
            collect_decl_names_in_expr(&let_expr.initializer, out);
            collect_decl_names_in_expr(&let_expr.body, out);
        }
        Expr::Assignment(assignment) => {
            collect_decl_names_in_expr(&assignment.name, out);
            collect_decl_names_in_expr(&assignment.value, out);
        }
        Expr::Range(range) => {
            if let Some(lower) = &range.lower {
                collect_decl_names_in_expr(lower, out);
            }
            if let Some(upper) = &range.upper {
                collect_decl_names_in_expr(upper, out);
            }
        }
        Expr::Unary(unary) => collect_decl_names_in_expr(&unary.expr, out),
        Expr::Binary(binary) => {
            collect_decl_names_in_expr(&binary.left, out);
            collect_decl_names_in_expr(&binary.right, out);
        }
        Expr::ComparisonChain(chain) => {
            for operand in &chain.operands {
                collect_decl_names_in_expr(operand, out);
            }
        }
        Expr::IfLet(if_let) => {
            collect_decl_names_in_expr(&if_let.value, out);
            collect_decl_names_in_expr(&if_let.then_branch, out);
            if let Some(else_branch) = &if_let.else_branch {
                collect_decl_names_in_expr(else_branch, out);
            }
        }
        Expr::WhileLet(while_let) => {
            collect_decl_names_in_expr(&while_let.value, out);
            collect_decl_names_in_expr(&while_let.body, out);
        }
        Expr::If(if_expr) => {
            collect_decl_names_in_expr(&if_expr.condition, out);
            collect_decl_names_in_expr(&if_expr.then_branch, out);
            if let Some(else_branch) = &if_expr.else_branch {
                collect_decl_names_in_expr(else_branch, out);
            }
        }
        Expr::While(while_expr) => {
            collect_decl_names_in_expr(&while_expr.condition, out);
            collect_decl_names_in_expr(&while_expr.body, out);
        }
        Expr::UnqualifiedCall(call) => collect_pack_item_overrides(&call.args, out),
        Expr::MethodCall(call) => {
            collect_decl_names_in_expr(&call.object, out);
            collect_pack_item_overrides(&call.args, out);
        }
        Expr::GetProperty(property) => collect_decl_names_in_expr(&property.object, out),
        Expr::SetProperty(property) => {
            collect_decl_names_in_expr(&property.object, out);
            collect_decl_names_in_expr(&property.value, out);
        }
        Expr::Index(index) => {
            collect_decl_names_in_expr(&index.object, out);
            collect_pack_item_overrides(&index.args, out);
        }
        Expr::SetIndex(index) => {
            collect_decl_names_in_expr(&index.object, out);
            collect_pack_item_overrides(&index.args, out);
            collect_decl_names_in_expr(&index.value, out);
        }
        Expr::AssociatedLookup(lookup) => collect_decl_names_in_expr(&lookup.receiver, out),
        Expr::AssociatedInvoke(invoke) => {
            collect_decl_names_in_expr(&invoke.receiver, out);
            collect_pack_item_overrides(&invoke.args, out);
        }
        Expr::CallableReference(reference) => match &reference.target {
            telos_ast::ast::CallableReferenceTarget::Bound { receiver, .. }
            | telos_ast::ast::CallableReferenceTarget::Unbound { receiver, .. }
            | telos_ast::ast::CallableReferenceTarget::Associated { receiver, .. }
            | telos_ast::ast::CallableReferenceTarget::PrimaryDataConstructor { receiver, .. } => collect_decl_names_in_expr(receiver, out),
        },
        Expr::RecordConstruction(construction) => {
            for entry in &construction.entries {
                collect_decl_names_in_expr(&entry.value, out);
            }
        }
        Expr::MapLiteral(map) => {
            out.push(DeclNameOverride {
                range: map.head.root_range,
                kind: SemanticTokenKind::Class,
                is_index: false,
            });
            for entry in &map.entries {
                match entry {
                    telos_ast::ast::MapLiteralEntry::Association { key, value, .. } => {
                        match key {
                            telos_ast::ast::MapLiteralKey::BareSymbol { range, .. } => out.push(DeclNameOverride {
                                range: *range,
                                kind: SemanticTokenKind::Selector,
                                is_index: false,
                            }),
                            telos_ast::ast::MapLiteralKey::Computed { expr, .. } => collect_decl_names_in_expr(expr, out),
                        }
                        collect_decl_names_in_expr(value, out);
                    }
                    telos_ast::ast::MapLiteralEntry::Expansion { expr, .. } => collect_decl_names_in_expr(expr, out),
                }
            }
        }
        Expr::RecordLiteral(record) => {
            for entry in &record.entries {
                match entry {
                    telos_ast::ast::RecordLiteralEntry::Field(field) => {
                        if let telos_ast::ast::ProductLabel::Static {
                            symbol: telos_ast::ast::SymbolLiteralKind::Name(name),
                            syntax: telos_ast::ast::ProductLabelSyntax::Bare,
                            range,
                        } = &field.label
                        {
                            out.push(DeclNameOverride {
                                range: (range.start..range.start + name.len()).into(),
                                kind: SemanticTokenKind::Property,
                                is_index: false,
                            });
                        } else if let telos_ast::ast::ProductLabel::Computed { expr, .. } = &field.label {
                            collect_decl_names_in_expr(expr, out);
                        }
                        collect_decl_names_in_expr(&field.value, out);
                    }
                    telos_ast::ast::RecordLiteralEntry::Expansion { expr, .. } => collect_decl_names_in_expr(expr, out),
                }
            }
        }
        Expr::SetLiteral(set) => {
            out.push(DeclNameOverride {
                range: (set.range.start..set.range.start + 2).into(),
                kind: SemanticTokenKind::Selector,
                is_index: false,
            });
            for entry in &set.entries {
                match entry {
                    telos_ast::ast::SetLiteralEntry::Element { expr, .. } | telos_ast::ast::SetLiteralEntry::Expansion { expr, .. } => {
                        collect_decl_names_in_expr(expr, out)
                    }
                }
            }
        }
        Expr::TupleLiteral(tuple) => {
            for entry in &tuple.entries {
                match entry {
                    telos_ast::ast::TupleLiteralEntry::Positional { expr, .. } | telos_ast::ast::TupleLiteralEntry::Expand { expr, .. } => {
                        collect_decl_names_in_expr(expr, out)
                    }
                    telos_ast::ast::TupleLiteralEntry::Labeled { label, value, .. } => {
                        if let telos_ast::ast::ProductLabel::Computed { expr, .. } = label {
                            collect_decl_names_in_expr(expr, out);
                        }
                        collect_decl_names_in_expr(value, out);
                    }
                }
            }
        }
        Expr::BracketLiteral(list) => {
            for element in &list.elements {
                match element {
                    telos_ast::ast::BracketLiteralElement::Element { expr, .. } | telos_ast::ast::BracketLiteralElement::Expansion { expr, .. } => {
                        collect_decl_names_in_expr(expr, out)
                    }
                }
            }
        }
        Expr::Membership(membership) => {
            collect_decl_names_in_expr(&membership.left, out);
            collect_decl_names_in_expr(&membership.right, out);
        }
        Expr::IsMembership(membership) => {
            collect_decl_names_in_expr(&membership.left, out);
            collect_decl_names_in_expr(&membership.candidates, out);
        }
        Expr::TypeTest(test) => collect_decl_names_in_expr(&test.subject, out),
        Expr::MatchTest(test) => collect_decl_names_in_expr(&test.subject, out),
        Expr::Match(match_expr) => {
            collect_decl_names_in_expr(&match_expr.value, out);
            for arm in &match_expr.arms {
                match &arm.branch {
                    telos_ast::ast::MatchArmBody::Expression(expr) => collect_decl_names_in_expr(expr, out),
                    telos_ast::ast::MatchArmBody::Block(block) => collect_decl_names(&block.body, out),
                }
            }
        }
        Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::Imaginary { .. }
        | Expr::String { .. }
        | Expr::Char { .. }
        | Expr::Boolean { .. }
        | Expr::Var { .. }
        | Expr::Field { .. }
        | Expr::SelfVar { .. }
        | Expr::SelfClass { .. }
        | Expr::CurrentModule { .. }
        | Expr::CatchAllTarget { .. }
        | Expr::SuperVar { .. }
        | Expr::Ellipsis { .. }
        | Expr::Symbol(_)
        | Expr::TypeForm(_) => {}
    }
}

fn collect_pack_item_overrides(items: &[telos_ast::ast::PackItem], out: &mut Vec<DeclNameOverride>) {
    for item in items {
        match item {
            telos_ast::ast::PackItem::Positional { expr, .. }
            | telos_ast::ast::PackItem::Labeled { value: expr, .. }
            | telos_ast::ast::PackItem::Expand { expr, .. } => collect_decl_names_in_expr(expr, out),
        }
    }
}

#[cfg(test)]
mod contextual_tests {
    use super::{RawToken, SemanticTokenKind, apply_contextual_any_overrides, collect_tokens};

    #[test]
    fn existential_any_is_a_keyword_but_an_ordinary_any_is_a_variable() {
        let source = "let value: any Error\nlet any = 1";
        let mut tokens = Vec::<RawToken>::new();
        collect_tokens(source, 0, &mut tokens);
        apply_contextual_any_overrides(source, &mut tokens);

        let existential = source.find("any Error").expect("existential prefix");
        let ordinary = source.rfind("any").expect("ordinary identifier");
        assert_eq!(
            tokens.iter().find(|token| token.start == existential).map(|token| token.kind),
            Some(SemanticTokenKind::Keyword)
        );
        assert_eq!(
            tokens.iter().find(|token| token.start == ordinary).map(|token| token.kind),
            Some(SemanticTokenKind::Variable)
        );
    }

    #[test]
    fn legend_declares_all_seven_modifiers() {
        let leg = super::legend();
        assert_eq!(leg.token_modifiers.len(), 7);
    }

    #[test]
    fn compute_token_delta_handles_identical_replace_insert_and_delete() {
        use tower_lsp::lsp_types::SemanticToken;
        let tok = |dl, ds, l, t| SemanticToken {
            delta_line: dl,
            delta_start: ds,
            length: l,
            token_type: t,
            token_modifiers_bitset: 0,
        };
        let a = vec![tok(0, 0, 3, 0), tok(0, 4, 1, 1), tok(0, 2, 1, 5)];
        assert!(super::compute_token_delta(&a, &a).is_empty());

        let mut b = a.clone();
        b[1] = tok(0, 4, 5, 1);
        let edits = super::compute_token_delta(&a, &b);
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].start, 5);
        assert_eq!(edits[0].delete_count, 5);
        assert_eq!(edits[0].data.as_ref().map(|d| d.len()), Some(1));

        let mut c = a.clone();
        c.insert(1, tok(0, 4, 2, 0));
        let ins_edits = super::compute_token_delta(&a, &c);
        assert_eq!(ins_edits[0].start, 5);
        assert_eq!(ins_edits[0].delete_count, 0);
        assert_eq!(ins_edits[0].data.as_ref().map(|d| d.len()), Some(1));

        let mut d = a.clone();
        d.remove(1);
        let del_edits = super::compute_token_delta(&a, &d);
        assert_eq!(del_edits[0].start, 5);
        assert_eq!(del_edits[0].delete_count, 5);
        assert!(del_edits[0].data.is_none());
    }

    #[test]
    fn tokens_for_range_reanchors_deltas_accurately() {
        use tower_lsp::lsp_types::{Position, Range, SemanticToken};
        let tok = |dl, ds, l, t| SemanticToken {
            delta_line: dl,
            delta_start: ds,
            length: l,
            token_type: t,
            token_modifiers_bitset: 0,
        };
        let all = vec![tok(0, 0, 3, 0), tok(2, 4, 5, 1), tok(0, 6, 2, 3), tok(1, 0, 1, 0)];
        let slice = super::tokens_for_range(
            &all,
            Range {
                start: Position { line: 2, character: 0 },
                end: Position { line: 2, character: 100 },
            },
        );
        assert_eq!(slice.len(), 2);
        assert_eq!((slice[0].delta_line, slice[0].delta_start, slice[0].length), (2, 4, 5));
        assert_eq!((slice[1].delta_line, slice[1].delta_start, slice[1].length), (0, 6, 2));
    }

    #[test]
    fn encode_skips_zero_length_and_overlapping_tokens() {
        let text = "abc def\n";
        let idx = crate::line_index::LineIndex::new(text);
        let raw = vec![
            RawToken {
                start: 0,
                end: 0,
                kind: SemanticTokenKind::Keyword,
                modifiers: 0,
            },
            RawToken {
                start: 0,
                end: 3,
                kind: SemanticTokenKind::Keyword,
                modifiers: 0,
            },
            RawToken {
                start: 1,
                end: 4,
                kind: SemanticTokenKind::Variable,
                modifiers: 0,
            },
            RawToken {
                start: 4,
                end: 7,
                kind: SemanticTokenKind::Variable,
                modifiers: 0,
            },
        ];
        let encoded = super::encode(text, &idx, &raw);
        assert_eq!(encoded.len(), 2);
        assert_eq!((encoded[0].delta_line, encoded[0].delta_start, encoded[0].length), (0, 0, 3));
        assert_eq!((encoded[1].delta_line, encoded[1].delta_start, encoded[1].length), (0, 4, 3));
    }
}
