//! Hand-written recursive-descent + Pratt parser for Telos.
//!
//! This module replaces the previous LALRPOP-generated parser (see ADR-0016).
//! It is a two-stage front end:
//!
//! * **Scanning.** The whole source is tokenised up front via
//!   [`crate::lexer::Lexer`] into a flat vector of `(token, start, end)` triples
//!   (with any caller `offset` folded into every span). Lexer-level failures are
//!   collected as [`SyntaxError`]s rather than aborting.
//! * **Parsing.** Statements and declarations are parsed by straightforward
//!   recursive descent (`parse_program`, `parse_class`, ...), while expressions
//!   and message sends use precedence climbing (`parse_binary`) over a fixed
//!   operator-precedence table, with prefix handling for unary operators and
//!   postfix handling for `.property` member access / method calls.
//!
//! The grammar accepted here is kept at strict parity with what the old LALRPOP
//! grammar accepted (statements, `let`/`return`/expression statements, `class`
//! declarations with methods / getters / setters, and the full expression
//! grammar), plus the F10 fix: a source ending in a trailing newline (or an
//! empty / whitespace-only file) parses cleanly.
//!
//! ## Source spans
//!
//! Every AST node carries a [`SourceRange`].
//! A production spans from the start byte of its first token to the end byte of
//! its last consumed token, reproducing LALRPOP's `@L`/`@R` location semantics
//! so existing AST snapshots stay stable.
//!
//! ## Error recovery
//!
//! [`parse`] never aborts on the first error. When a top-level statement fails
//! to parse, the error is recorded and the parser *synchronises* — it skips
//! tokens up to the next statement boundary (a newline, `;`, `}`, or a
//! statement-introducing keyword) — then resumes. This lets a single call
//! surface multiple diagnostics. [`parse_source`] preserves the historical
//! single-error contract by returning the first collected error.
//!
//! See `docs/spec/lexical-structure.md` and `docs/spec/classes.md` for the
//! surface syntax realized here.

use crate::ast::*;
use crate::error::{RestParameterErrorKind, SyntaxError, SyntaxErrorKind};
use crate::lexer::Lexer;
use crate::token::{LexicalError, StringSegment, Token};
use std::ops::Range;
use telos_common::range::SourceRange;
use telos_common::selector::{SelectorKind, SelectorSlot};

/// The three pieces [`Parser::parse_class_body`] assembles a [`ClassDef`]
/// from: its members, its (currently always-empty, see that field's doc)
/// class-level attributes, and its standalone `@invariant(...)` predicates
/// (DEC-ANNOT-B).
type ClassBodyParts = (Vec<ClassMember>, Vec<Attribute>, Vec<(Expr, SourceRange)>, Vec<AlgebraicDef>);
type SelectorSpecSlots = (Vec<SelectorSlotSyntax>, Vec<SelectorSlotSyntax>, Option<SourceRange>, usize);

enum ProductLabelStart {
    Computed,
    ExplicitSymbol,
    Inferred,
    BareName(String),
    BareSelector(String),
}

/// Whether a closure parser entry point accepts expression bodies or requires
/// braces. Parenthesized closures accept any body. Trailing closures accept
/// braced blocks or single-expression bodies bounded by newlines.
#[derive(Clone, Copy)]
enum ClosureBodyRequirement {
    Any,
    #[allow(dead_code)]
    Braced,
    TrailingAny,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrailingTarget {
    None,
    MemberSend,
}

/// Context controlling whether variance markers (+/-) are permitted on generic binders (Spec 04 §6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenericBinderContext {
    NominalDeclaration,
    Callable,
    Alias,
    TypeLambda,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BehaviorDeclarationContext {
    ClassOrImpl { allow_index_declaration: bool },
    ModuleFunction,
}

/// Result of parsing a Telos source string with error recovery.
///
/// Carries the [`Program`] built from every statement that parsed successfully,
/// alongside the list of [`errors`](Parse::errors) recovered during parsing. An
/// empty `errors` vector means the source parsed cleanly.
#[derive(Debug)]
pub struct Parse {
    /// The parsed program. Statements that failed to parse are omitted; on a
    /// clean parse this is the complete program.
    pub program: Program,
    /// Every syntax error recovered during parsing, in the order discovered.
    pub errors: Vec<SyntaxError>,
}

/// The historical single-error parse result: `Ok(program)` or the first
/// [`SyntaxError`].
pub type ParserResult<T> = Result<T, SyntaxError>;

/// Parses `source` into a [`Program`], returning the first syntax error if any.
///
/// `offset` is added to every source span, so a snippet parsed out of a larger
/// file reports absolute byte positions. This is the entry point used by the
/// compiler and preserves the original contract: it returns `Ok` only when the
/// source parses with no errors, otherwise the first recovered error.
///
/// # Errors
///
/// Returns the first [`SyntaxError`] encountered (a lexer failure or a grammar
/// mismatch). Use [`parse`] to obtain the full list of recovered errors.
pub fn parse_source(source: &str, offset: usize) -> ParserResult<Program> {
    let result = parse(source, offset);
    match result.errors.into_iter().next() {
        Some(err) => Err(err),
        None => Ok(result.program),
    }
}

/// Parses `source` into a [`Parse`], recovering from errors to collect as many
/// diagnostics as possible.
///
/// `offset` is added to every source span. Unlike [`parse_source`], this always
/// returns a [`Parse`] whose [`program`](Parse::program) holds the
/// successfully-parsed statements and whose [`errors`](Parse::errors) lists
/// every recovered [`SyntaxError`].
pub fn parse(source: &str, offset: usize) -> Parse {
    let mut parser = Parser::new(source, offset);
    let mut program = parser.parse_program();
    crate::derivation::expand_trait_derivations(&mut program, &mut parser.errors);
    Parse {
        program,
        errors: parser.errors,
    }
}

/// Parses a standalone type expression fragment, requiring complete consumption to EOF.
pub fn parse_type_fragment(source: &str) -> ParserResult<TypeAnnotation> {
    let mut parser = Parser::new(source, 0);
    parser.skip_newlines();
    let ty = parser.parse_type_annotation()?;
    parser.skip_newlines();
    if let Some(err) = parser.errors.first().cloned() {
        return Err(err);
    }
    if !matches!(parser.peek(), Token::Eof) {
        let lexeme = &parser.tokens[parser.pos];
        return Err(SyntaxError {
            kind: SyntaxErrorKind::ExtraToken { token: parser.cur_text() },
            range: lexeme.start..lexeme.end,
        });
    }
    Ok(ty)
}

/// A source header recovered without parsing or tokenizing the remaining body.
#[derive(Debug)]
pub struct ModuleHeaderParse {
    pub metadata: Vec<ModuleMetadataAttribute>,
    /// Leading inner documentation comments, with caller-offset-adjusted spans.
    pub documentation: Vec<crate::lexer::CommentTrivia>,
    /// First non-header token (or lexical failure / end of input).
    pub body_start: usize,
    /// Header-only syntax diagnostics. Body failures are left to the full parser.
    pub errors: Vec<SyntaxError>,
}

/// Parse the existing module metadata grammar on a bounded lexical prefix.
/// The scanner below only determines the envelope; the ordinary header parser
/// remains the authority on argument syntax. Never search past a body token
/// or lexical failure for another registration.
pub fn parse_module_header(source: &str, offset: usize) -> ModuleHeaderParse {
    #[derive(Clone, Copy)]
    enum Envelope {
        Boundary,
        Name,
        AfterName,
        AfterCall,
        Arguments(usize),
    }

    let mut lexer = Lexer::with_comment_capture(source);
    let mut tokens = Vec::new();
    let mut errors = Vec::new();
    let mut state = Envelope::Boundary;
    let mut first_attribute = None;
    let mut body_start = source.len() + offset;
    for item in lexer.by_ref() {
        let (start, token, end) = match item {
            Ok((start, token, end)) => (start + offset, token, end + offset),
            Err(error) => {
                let mut lowered = Vec::new();
                push_lex_error(&mut lowered, error, offset);
                body_start = lowered.first().map_or(body_start, |error| error.range.start);
                let inside = matches!(state, Envelope::Name | Envelope::Arguments(_))
                    || (matches!(state, Envelope::AfterName | Envelope::AfterCall)
                        && tokens.last().is_some_and(|previous: &Lexeme| previous.end == body_start));
                if inside {
                    errors.extend(lowered);
                }
                break;
            }
        };
        if matches!(token, Token::Eof) {
            // A complete header may be followed only by comments or spaces.
            // The lexer EOF span is at the last real token, not necessarily
            // the end of the source. Preserve leading doc-only modules.
            if matches!(state, Envelope::Boundary | Envelope::AfterName | Envelope::AfterCall) {
                body_start = source.len() + offset;
            } else {
                body_start = start;
            }
            break;
        }
        state = match state {
            Envelope::Boundary | Envelope::AfterName | Envelope::AfterCall => match token {
                Token::Newline => Envelope::Boundary,
                Token::AtBang => {
                    first_attribute.get_or_insert(start);
                    Envelope::Name
                }
                Token::LParen if matches!(state, Envelope::AfterName) => Envelope::Arguments(1),
                Token::Dot if matches!(state, Envelope::AfterName) => Envelope::Name,
                Token::ColonColon if matches!(state, Envelope::AfterName | Envelope::AfterCall) => {
                    // Variant syntax is not getter syntax.
                    tokens.push(Lexeme { token, start, end });
                    body_start = end;
                    break;
                }
                Token::Float(_)
                    if matches!(state, Envelope::AfterName | Envelope::AfterCall)
                        && tokens.last().is_some_and(|previous: &Lexeme| previous.end == start)
                        && source[start - offset..end - offset].starts_with('.') =>
                {
                    // The ordinary lexer recognizes .123 as a float. Attached
                    // to a header path it is a malformed member, not a body.
                    tokens.push(Lexeme { token, start, end });
                    body_start = end;
                    break;
                }
                Token::Dot | Token::LParen if matches!(state, Envelope::AfterCall) => {
                    // This restricted grammar permits only a terminal call.
                    tokens.push(Lexeme { token, start, end });
                    body_start = end;
                    break;
                }
                _ => {
                    body_start = start;
                    break;
                }
            },
            Envelope::Name => {
                if !matches!(token, Token::Identifier(_)) {
                    // Retain the offending token for the shared parser.
                    tokens.push(Lexeme { token, start, end });
                    body_start = end;
                    break;
                }
                Envelope::AfterName
            }
            Envelope::Arguments(depth) => match token {
                Token::LParen => Envelope::Arguments(depth + 1),
                Token::RParen if depth == 1 => Envelope::AfterCall,
                Token::RParen => Envelope::Arguments(depth - 1),
                _ => Envelope::Arguments(depth),
            },
        };
        tokens.push(Lexeme { token, start, end });
    }
    tokens.push(Lexeme {
        token: Token::Eof,
        start: body_start,
        end: body_start,
    });
    let doc_end = first_attribute.unwrap_or(body_start);
    let documentation = lexer
        .into_comments()
        .unwrap_or_default()
        .into_iter()
        .filter(|comment| comment.kind.is_inner_doc() && comment.range.end + offset <= doc_end)
        .map(|mut comment| {
            comment.range = (comment.range.start + offset..comment.range.end + offset).into();
            comment.content_range = (comment.content_range.start + offset..comment.content_range.end + offset).into();
            comment
        })
        .collect();
    let mut parser = Parser::from_tokens(source, offset, tokens, errors);
    let metadata = match parser.parse_module_metadata_header() {
        Ok(metadata) => metadata,
        Err(error) => {
            parser.errors.push(error);
            Vec::new()
        }
    };
    // A header with any lexical or syntactic failure must never publish a
    // partly accepted registration.
    let metadata = if parser.errors.is_empty() { metadata } else { Vec::new() };
    ModuleHeaderParse {
        metadata,
        documentation,
        body_start,
        errors: parser.errors,
    }
}

/// The set of terminals that may begin an expression, in the order LALRPOP
/// reported them.
///
/// Used verbatim as the `expected` list when a primary expression is required
/// but missing, keeping error snapshots stable.
fn primary_expected() -> Vec<String> {
    [
        "\"true\"",
        "\"false\"",
        "\"nil\"",
        "\"module\"",
        "\"self\"",
        "\"super\"",
        "identifier",
        "string",
        "number",
        "\"(\"",
        "\"not\"",
        "\"-\"",
        "\"|\"",
        "\"{\"",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// Converts a slice of `&str` labels into an owned `expected` list.
fn strs(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|s| (*s).to_string()).collect()
}

/// Lowers a lexer-level [`LexicalError`] into a [`SyntaxError`], applying
/// `offset` to any carried span.
fn lex_error_to_syntax(err: LexicalError, offset: usize) -> SyntaxError {
    match err {
        LexicalError::NumericLiteral(span) => SyntaxError {
            kind: SyntaxErrorKind::NumericLiteral,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::InvalidInteger(_) => SyntaxError {
            kind: SyntaxErrorKind::InvalidInteger,
            range: 0..0,
        },
        LexicalError::InvalidFloat(_) => SyntaxError {
            kind: SyntaxErrorKind::InvalidFloat,
            range: 0..0,
        },
        LexicalError::InvalidToken(span) => SyntaxError {
            kind: SyntaxErrorKind::InvalidToken,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::UnterminatedString(span) => SyntaxError {
            kind: SyntaxErrorKind::UnterminatedString,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::UnterminatedCharacterLiteral(span) => SyntaxError {
            kind: SyntaxErrorKind::UnterminatedCharacterLiteral,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::InvalidCharacterLiteral(span) => SyntaxError {
            kind: SyntaxErrorKind::InvalidCharacterLiteral,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::InvalidCharacterEscape(span) => SyntaxError {
            kind: SyntaxErrorKind::InvalidCharacterEscape,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::RawNewlineInCharacterLiteral(span) => SyntaxError {
            kind: SyntaxErrorKind::RawNewlineInCharacterLiteral,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::UnterminatedBlockComment(span) => SyntaxError {
            kind: SyntaxErrorKind::UnterminatedComment,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::InvalidEscape(span) => SyntaxError {
            kind: SyntaxErrorKind::InvalidStringEscape,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::UnterminatedInterpolation(span) => SyntaxError {
            kind: SyntaxErrorKind::UnterminatedInterpolation,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::RawNewlineInString(span) => SyntaxError {
            kind: SyntaxErrorKind::RawNewlineInString,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::UnterminatedMultilineString(span) => SyntaxError {
            kind: SyntaxErrorKind::UnterminatedMultilineString,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::InvalidMultilineStringOpening(span) => SyntaxError {
            kind: SyntaxErrorKind::InvalidMultilineStringOpening,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::InvalidMultilineStringIndentation(span) => SyntaxError {
            kind: SyntaxErrorKind::InvalidMultilineStringIndentation,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::InvalidMultilineStringLineEnding(span) => SyntaxError {
            kind: SyntaxErrorKind::InvalidMultilineStringLineEnding,
            range: (span.start + offset)..(span.end + offset),
        },
        LexicalError::Invalid => SyntaxError {
            kind: SyntaxErrorKind::InvalidToken,
            range: 0..0,
        },
    }
}

/// Lowers a [`LexicalError`] into the parser's diagnostic list, co-emitting
/// [`SyntaxErrorKind::UnrecognizedEof`] when input ended inside an open lexer mode.
///
/// Most lexical errors lower to exactly one [`SyntaxError`]. An *unterminated*
/// construct is different: it means the author has not finished typing, which is a
/// continuable state — but the grammar cannot see it. A bare `/* …` produces an
/// empty statement list, which is a **grammatically complete parse**, so the parser
/// never wants another token and never emits `UnrecognizedEof` on its own.
///
/// Co-emitting one here is what lets a consumer's completeness rule stay a single
/// question about the parser ("did any error say `UnrecognizedEof`?") instead of
/// growing a second, drifting model of the grammar. The REPL's validator is
/// unchanged by this
/// ([PDR-0006](../../docs/decisions/0006-repl-completeness-is-a-parser-signal.md) §1–2).
///
/// The obligation is over *modes*, not over today's two cases: **any** future
/// heredoc, raw string, or nested-interpolation mode must co-emit here too, or it
/// silently stops continuing in the REPL (PDR-0006 §3).
fn push_lex_error(errors: &mut Vec<SyntaxError>, err: LexicalError, offset: usize) {
    let expected_closer = match &err {
        LexicalError::UnterminatedBlockComment(_) => Some("`*/`"),
        LexicalError::UnterminatedString(_) => Some("`\"`"),
        LexicalError::UnterminatedCharacterLiteral(_) => Some("`'`"),
        LexicalError::UnterminatedInterpolation(_) => Some("`)`"),
        LexicalError::UnterminatedMultilineString(_) => Some("`\"\"\"`"),
        _ => None,
    };

    let lowered = lex_error_to_syntax(err, offset);
    // End-of-input is a point, not a span — the convention `SyntaxError::range`
    // documents for `UnrecognizedEof`.
    let eof_point = lowered.range.end..lowered.range.end;
    errors.push(lowered);

    if let Some(closer) = expected_closer {
        errors.push(SyntaxError {
            kind: SyntaxErrorKind::UnrecognizedEof {
                expected: vec![closer.to_string()],
            },
            range: eof_point,
        });
    }
}

/// A single scanned lexeme: a token plus its half-open byte span.
struct Lexeme {
    /// The token value.
    token: Token,
    /// Inclusive start byte offset (already offset-adjusted).
    start: usize,
    /// Exclusive end byte offset (already offset-adjusted).
    end: usize,
}

/// A recursive-descent + precedence-climbing parser over a pre-tokenised source.
///
/// Constructed by [`parse`] / [`parse_source`]; not part of the public API. The
/// token vector always ends in a single [`Token::Eof`] sentinel, so lookahead
/// never indexes out of bounds.
struct Parser<'source> {
    /// The original source, for slicing offending token text into diagnostics.
    source: &'source str,
    /// Byte offset folded into every span (see [`parse_source`]).
    offset: usize,
    /// Next parser-local identity for a synthetic interpolated-string getter.
    /// Nested interpolation parsers inherit and return this counter so IDs are
    /// unique across the complete parsed program without depending on ranges.
    next_interpolation_site_id: u64,
    /// The scanned tokens, terminated by an [`Token::Eof`] sentinel.
    tokens: Vec<Lexeme>,
    /// Index of the current lookahead token in [`Parser::tokens`].
    pos: usize,
    /// End byte offset of the most recently consumed token (LALRPOP `@R`).
    prev_end: usize,
    /// Whether expressions are being parsed inside a class declaration body.
    ///
    /// `class` is an implicit `self.class` variable only in this context. At
    /// module level it remains a bare name, which the compiler/runtime can
    /// reject as an undefined variable instead of silently binding it to
    /// `self.class`.
    in_class_body: bool,
    /// Ranges whose expression was explicitly wrapped in parentheses. The
    /// AST intentionally keeps ordinary grouping transparent, but a small
    /// amount of syntax context is needed to distinguish `(a <=> b) === c`
    /// from the forbidden unparenthesized `a <=> b === c` chain.
    parenthesized_ranges: Vec<(usize, usize)>,
    /// Disabled while parsing a refutable-header scrutinee so its following
    /// body brace cannot be consumed as a trailing closure argument.
    trailing_closures_enabled: bool,
    /// True while parsing a header expression that accepts `then` (`if`, `if let`, `while`, `while let`).
    in_then_capable_header: bool,
    /// When true, any newline terminates expression parsing (used for expression-body
    /// trailing closures so that subsequent method calls on the next line belong to the outer call chain).
    newline_terminates_expr: bool,
    /// Syntax errors recovered so far, in discovery order.
    errors: Vec<SyntaxError>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedModifiers {
    pub export_range: Option<SourceRange>,
    pub visibility: Visibility,
    pub visibility_range: Option<SourceRange>,
    pub is_final: bool,
    pub final_range: Option<SourceRange>,
    pub is_const: bool,
    pub const_range: Option<SourceRange>,
    pub implementation: ImplementationKind,
    pub implementation_range: Option<SourceRange>,
    pub is_intrinsic: bool,
    pub intrinsic_range: Option<SourceRange>,
    pub is_primitive: bool,
    pub primitive_range: Option<SourceRange>,
    pub is_abstract: bool,
    pub abstract_range: Option<SourceRange>,
    pub is_base: bool,
    pub base_range: Option<SourceRange>,
    pub is_sealed: bool,
    pub sealed_range: Option<SourceRange>,
}

impl Default for ParsedModifiers {
    fn default() -> Self {
        Self {
            export_range: None,
            visibility: Visibility::Public,
            visibility_range: None,
            is_final: false,
            final_range: None,
            is_const: false,
            const_range: None,
            implementation: ImplementationKind::Telos,
            implementation_range: None,
            is_intrinsic: false,
            intrinsic_range: None,
            is_primitive: false,
            primitive_range: None,
            is_abstract: false,
            abstract_range: None,
            is_base: false,
            base_range: None,
            is_sealed: false,
            sealed_range: None,
        }
    }
}

#[derive(Clone, Copy)]
struct ParserCheckpoint {
    pos: usize,
    prev_end: usize,
    errors_len: usize,
    parenthesized_ranges_len: usize,
}

impl<'source> Parser<'source> {
    /// Scans `source` and builds a parser positioned at the first token.
    ///
    /// Lexer errors are recorded into [`Parser::errors`] up front; a defensive
    /// [`Token::Eof`] sentinel is appended if the scanner did not already
    /// produce one.
    fn new(source: &'source str, offset: usize) -> Self {
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        for item in Lexer::new(source) {
            match item {
                Ok((start, token, end)) => tokens.push(Lexeme {
                    token,
                    start: start + offset,
                    end: end + offset,
                }),
                Err(err) => push_lex_error(&mut errors, err, offset),
            }
        }
        if !matches!(tokens.last(), Some(Lexeme { token: Token::Eof, .. })) {
            let end = tokens.last().map_or(offset, |l| l.end);
            tokens.push(Lexeme {
                token: Token::Eof,
                start: end,
                end,
            });
        }
        Self::from_tokens(source, offset, tokens, errors)
    }

    fn from_tokens(source: &'source str, offset: usize, tokens: Vec<Lexeme>, errors: Vec<SyntaxError>) -> Self {
        Self {
            source,
            offset,
            next_interpolation_site_id: 0,
            tokens,
            pos: 0,
            prev_end: offset,
            in_class_body: false,
            parenthesized_ranges: Vec::new(),
            trailing_closures_enabled: true,
            in_then_capable_header: false,
            newline_terminates_expr: false,
            errors,
        }
    }

    fn save_parser_checkpoint(&self) -> ParserCheckpoint {
        ParserCheckpoint {
            pos: self.pos,
            prev_end: self.prev_end,
            errors_len: self.errors.len(),
            parenthesized_ranges_len: self.parenthesized_ranges.len(),
        }
    }

    fn restore_parser_checkpoint(&mut self, cp: ParserCheckpoint) {
        self.pos = cp.pos;
        self.prev_end = cp.prev_end;
        self.errors.truncate(cp.errors_len);
        self.parenthesized_ranges.truncate(cp.parenthesized_ranges_len);
    }

    // ── Token cursor ────────────────────────────────────────────────────────

    /// Consumes a run of newline tokens only when the next non-newline token is
    /// `expected`.
    ///
    /// This is used at declaration-header continuation points where a newline is
    /// normally significant, but a specific following token proves that the
    /// declaration continues.
    ///
    /// For example:
    ///
    /// ```text
    /// method<T>() -> Option<Result<T, E>>
    ///     where T == Option<U>
    /// {
    ///     ...
    /// }
    /// ```
    ///
    /// A newline before an unrelated token is left untouched so it can continue to
    /// serve as a declaration/member terminator.
    fn skip_newlines_if_followed_by(&mut self, expected: &Token) -> bool {
        if !matches!(self.peek(), Token::Newline) {
            return false;
        }

        let mut lookahead = self.pos;

        while matches!(self.tokens.get(lookahead).map(|lexeme| &lexeme.token), Some(Token::Newline)) {
            lookahead += 1;
        }

        let followed_by_expected = self.tokens.get(lookahead).is_some_and(|lexeme| &lexeme.token == expected);

        if followed_by_expected {
            self.skip_newlines();
            true
        } else {
            false
        }
    }

    /// Returns whether the current token can begin a new top-level item. A
    /// malformed header must stop before these tokens even when an earlier
    /// operator caused the lexer to suppress the separating newline.
    fn at_top_level_item_boundary(&self) -> bool {
        matches!(
            self.peek(),
            Token::At
                | Token::Class
                | Token::Data
                | Token::Trait
                | Token::Impl
                | Token::TypeKw
                | Token::Let
                | Token::Const
                | Token::Fn
                | Token::Native
                | Token::Foreign
                | Token::Intrinsic
                | Token::Private
                | Token::Protected
                | Token::Package
                | Token::Internal
                | Token::Primitive
                | Token::Final
                | Token::Abstract
                | Token::Sealed
                | Token::Return
        )
    }

    /// Returns the current lookahead token without consuming it.
    fn peek(&self) -> &Token {
        &self.tokens[self.pos].token
    }

    /// Returns the token immediately following the current lookahead token without consuming it.
    fn peek_next(&self) -> &Token {
        if self.pos + 1 < self.tokens.len() {
            &self.tokens[self.pos + 1].token
        } else {
            &Token::Eof
        }
    }

    /// Returns a token at a relative lookahead position without consuming it.
    fn peek_at(&self, lookahead: usize) -> &Token {
        self.tokens.get(self.pos + lookahead).map_or(&Token::Eof, |lexeme| &lexeme.token)
    }

    /// Returns the start byte offset of the current lookahead token.
    fn cur_start(&self) -> usize {
        self.tokens[self.pos].start
    }

    /// Returns the end byte offset of the current lookahead token.
    fn cur_end(&self) -> usize {
        self.tokens[self.pos].end
    }

    /// Returns the source text of the current lookahead token (empty for
    /// [`Token::Eof`]).
    fn cur_text(&self) -> String {
        let lexeme = &self.tokens[self.pos];
        self.source[(lexeme.start - self.offset)..(lexeme.end - self.offset)].to_string()
    }

    /// Consumes the current token and advances the cursor without cloning.
    ///
    /// The cursor never advances past the [`Token::Eof`] sentinel;
    /// [`Parser::prev_end`] is updated to the consumed token's end.
    #[inline]
    fn bump(&mut self) {
        self.prev_end = self.tokens[self.pos].end;
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
    }

    /// Consumes the current token if it equals `token`, reporting `true` on a
    /// match.
    fn eat(&mut self, token: &Token) -> bool {
        if self.peek() == token {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Requires the current token to equal `token`, consuming it.
    ///
    /// # Errors
    ///
    /// Returns an [`SyntaxErrorKind::UnrecognizedToken`] carrying `expected` if
    /// the lookahead token does not match.
    fn expect(&mut self, token: &Token, expected: &[&str]) -> ParserResult<()> {
        if self.peek() == token {
            self.bump();
            Ok(())
        } else {
            Err(self.error_here(strs(expected)))
        }
    }

    /// Builds the syntax error for the current token, carrying `expected`.
    ///
    /// At [`Token::Eof`] this is [`SyntaxErrorKind::UnrecognizedEof`]; at any
    /// other token it is [`SyntaxErrorKind::UnrecognizedToken`].
    ///
    /// Routing the two apart is what makes "the input is truncated" a named,
    /// testable signal instead of a check for an empty token text (U-REPL §D7).
    /// It also reads better: `class Foo {` reported `Expected "}"`, which says
    /// nothing about *where* the parser ran out; it now reports `Unexpected end
    /// of file. Expected "}"`.
    fn error_here(&self, expected: Vec<String>) -> SyntaxError {
        let lexeme = &self.tokens[self.pos];
        let kind = if matches!(self.peek(), Token::Eof) {
            SyntaxErrorKind::UnrecognizedEof { expected }
        } else {
            SyntaxErrorKind::UnrecognizedToken {
                token: self.cur_text(),
                expected,
            }
        };
        SyntaxError {
            kind,
            range: lexeme.start..lexeme.end,
        }
    }

    /// Consumes a `<` token, fissioning a compact `<<` opener when it starts a
    /// type application whose first argument is a type lambda. The lexer keeps
    /// maximal munch so ordinary shift expressions retain `Token::ShiftLeft`.
    fn eat_less(&mut self) -> bool {
        if matches!(self.peek(), Token::Less) {
            self.bump();
            true
        } else if matches!(self.peek(), Token::ShiftLeft) {
            let lex = &mut self.tokens[self.pos];
            let start = lex.start;
            let mid = start + 1;
            lex.start = mid;
            lex.token = Token::Less;
            self.prev_end = mid;
            true
        } else {
            false
        }
    }

    /// Consumes a `>` token, handling nested `>>` token fission when needed (Spec 04 §15.5).
    fn eat_greater(&mut self) -> bool {
        if matches!(self.peek(), Token::Greater) {
            self.bump();
            true
        } else if matches!(self.peek(), Token::ShiftRight) {
            let lex = &mut self.tokens[self.pos];
            let start = lex.start;
            let mid = start + 1;
            lex.start = mid;
            lex.token = Token::Greater;
            self.prev_end = mid;
            true
        } else if matches!(self.peek(), Token::GreaterEqual) {
            // A generic setter header may close its binders immediately
            // before `=` (`value<T>=(_ next: T)`). Split maximal-munch
            // `>=` exactly as nested `>>` is split above.
            let lex = &mut self.tokens[self.pos];
            let start = lex.start;
            let mid = start + 1;
            lex.start = mid;
            lex.token = Token::Equal;
            self.prev_end = mid;
            true
        } else {
            false
        }
    }

    /// Requires the current token to be `>`, consuming it (with `>>` fission support).
    fn expect_greater(&mut self) -> ParserResult<()> {
        if self.eat_greater() {
            Ok(())
        } else {
            Err(self.error_here(vec!["\">\"".to_string()]))
        }
    }

    /// Checks if a type lambda `<...>` followed by `=>>` is immediately ahead.
    fn is_type_lambda_ahead(&self) -> bool {
        if self.peek() != &Token::Less {
            return false;
        }
        let mut depth: i32 = 0;
        let mut i = self.pos;
        while i < self.tokens.len() {
            match &self.tokens[i].token {
                Token::Less => depth += 1,
                Token::Greater => {
                    depth -= 1;
                    if depth == 0 {
                        let next = self.skip_newlines_at(i + 1);
                        return self.tokens.get(next).is_some_and(|lexeme| matches!(lexeme.token, Token::TypeLambdaArrow));
                    }
                }
                Token::ShiftRight => {
                    depth -= 2;
                    if depth <= 0 {
                        let next = self.skip_newlines_at(i + 1);
                        return self.tokens.get(next).is_some_and(|lexeme| matches!(lexeme.token, Token::TypeLambdaArrow));
                    }
                }
                Token::Newline => {}
                Token::Semicolon | Token::Eof | Token::LBrace | Token::RBrace => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// Checks if an explicit bracket literal head `<...>` followed by `[` is immediately ahead.
    fn is_bracket_literal_head_ahead(&self) -> bool {
        if self.peek() != &Token::Less {
            return false;
        }
        let mut depth: i32 = 0;
        let mut i = self.pos;
        while i < self.tokens.len() {
            match &self.tokens[i].token {
                Token::Less => depth += 1,
                Token::ShiftLeft => depth += 2,
                Token::Greater => {
                    depth -= 1;
                    if depth == 0 {
                        let next = self.skip_newlines_at(i + 1);
                        return self.tokens.get(next).is_some_and(|lexeme| matches!(lexeme.token, Token::LBracket));
                    } else if depth < 0 {
                        return false;
                    }
                }
                Token::ShiftRight => {
                    depth -= 2;
                    if depth == 0 {
                        let next = self.skip_newlines_at(i + 1);
                        return self.tokens.get(next).is_some_and(|lexeme| matches!(lexeme.token, Token::LBracket));
                    } else if depth < 0 {
                        return false;
                    }
                }
                Token::Newline => {}
                Token::Semicolon | Token::Eof | Token::LBrace | Token::RBrace => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// Whether `<...>` method type arguments immediately follow the selector
    /// `name` and end in a call's `(`.
    ///
    /// Requires an adjacent `<`, a lowercase-initial selector, a balanced
    /// type-argument list, and `(` right after the closing `>`.
    fn method_type_arguments_follow(&self, name: &str) -> bool {
        if !matches!(self.peek(), Token::Less | Token::ShiftLeft) || self.cur_start() != self.prev_end {
            return false;
        }
        if !name.chars().next().is_some_and(|c| c.is_lowercase() || c == '_') {
            return false;
        }
        let mut depth: i32 = 0;
        let mut record_depth: i32 = 0;
        let mut i = self.pos;
        while let Some(lexeme) = self.tokens.get(i) {
            match &lexeme.token {
                Token::Less => depth += 1,
                Token::ShiftLeft => depth += 2,
                Token::Greater => depth -= 1,
                Token::ShiftRight => depth -= 2,
                Token::LBrace => record_depth += 1,
                Token::RBrace if record_depth > 0 => record_depth -= 1,
                Token::RBrace | Token::Semicolon | Token::Eof => return false,
                _ => {}
            }
            if depth <= 0 {
                return record_depth == 0 && matches!(self.tokens.get(i + 1).map(|lexeme| &lexeme.token), Some(Token::LParen));
            }
            i += 1;
        }
        false
    }

    /// Parses `<T, U>` explicit method type arguments (cursor on `<`).
    fn parse_method_type_arguments(&mut self) -> ParserResult<Vec<GenericArgumentSyntax>> {
        self.eat_less();
        self.skip_newlines();
        let mut arguments = Vec::new();
        while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
            arguments.push(self.parse_generic_argument()?);
            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.skip_newlines();
        self.expect_greater()?;
        Ok(arguments)
    }

    /// Checks if a balanced angle bracket list `<...>` is ahead.
    fn is_type_arguments_ahead(&self) -> bool {
        let compact_opener = matches!(self.peek(), Token::ShiftLeft);
        if !matches!(self.peek(), Token::Less | Token::ShiftLeft) {
            return false;
        }
        let mut depth: i32 = 0;
        let mut record_depth: i32 = 0;
        let mut saw_compact_inner = false;
        let mut i = self.pos;
        while i < self.tokens.len() {
            match &self.tokens[i].token {
                Token::Less => depth += 1,
                Token::ShiftLeft => depth += 2,
                Token::Greater => {
                    depth -= 1;
                    if compact_opener && !saw_compact_inner && depth == 1 {
                        let next = self.skip_newlines_at(i + 1);
                        if !self
                            .tokens
                            .get(next)
                            .is_some_and(|lexeme| matches!(lexeme.token, Token::TypeLambdaArrow | Token::ColonColon))
                        {
                            return false;
                        }
                        saw_compact_inner = true;
                    }
                    if depth == 0 {
                        return record_depth == 0 && (!compact_opener || saw_compact_inner);
                    }
                }
                Token::ShiftRight => {
                    depth -= 2;
                    if depth <= 0 {
                        return record_depth == 0 && (!compact_opener || saw_compact_inner);
                    }
                }
                Token::LBrace => record_depth += 1,
                Token::RBrace if record_depth > 0 => record_depth -= 1,
                Token::Newline => {}
                Token::Semicolon | Token::Eof | Token::RBrace => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// Checks if a qualified projection `<... as ...>` is immediately ahead.
    fn is_qualified_projection_ahead(&self) -> bool {
        if !matches!(self.peek(), Token::Less | Token::ShiftLeft) {
            return false;
        }
        let mut depth: i32 = 0;
        let mut i = self.pos;
        while i < self.tokens.len() {
            match &self.tokens[i].token {
                Token::Less => depth += 1,
                Token::ShiftLeft => depth += 2,
                Token::Greater => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                Token::ShiftRight => {
                    depth -= 2;
                    if depth <= 0 {
                        return false;
                    }
                }
                Token::As if depth == 1 => return true,
                Token::Newline => {}
                Token::Semicolon | Token::Eof | Token::LBrace | Token::RBrace => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// Skips any run of [`Token::Newline`] tokens (blank lines).
    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Token::Newline) {
            self.bump();
        }
    }

    /// Returns whether a named selector pattern's final `=` or `...` is
    /// followed by a physical line break that the lexer suppressed as an
    /// expression continuation.
    fn has_suppressed_selector_item_line_break(&self) -> bool {
        let previous = self.pos.checked_sub(1).and_then(|index| self.tokens.get(index));
        if !previous.is_some_and(|token| matches!(token.token, Token::Equal | Token::DotDotDot)) {
            return false;
        }
        let Some(start) = self.prev_end.checked_sub(self.offset) else {
            return false;
        };
        let Some(end) = self.cur_start().checked_sub(self.offset) else {
            return false;
        };
        self.source.get(start..end).is_some_and(|gap| gap.contains('\n') || gap.contains('\r'))
    }

    // ── Program / statements ─────────────────────────────────────────────────

    /// Parses a whole program in three distinct structural phases:
    /// 1. Module/package header attributes (`@!`)
    /// 2. Dependency preamble (`import`, `from ... import`, direct `export ... from`, `expose`)
    /// 3. Ordinary module body statements (including local `export Name`)
    fn parse_program(&mut self) -> Program {
        let mut preamble = ModulePreamble::default();

        // 1. Consume module/package header attributes (@!)
        let header_start = self.cur_start();
        match self.parse_module_metadata_header() {
            Ok(metadata) => {
                preamble.metadata = metadata;
            }
            Err(err) => {
                self.errors.push(err);
                self.synchronize();
            }
        }

        // 2. Consume dependency preamble (import, from, direct export ... from, expose)
        match self.parse_module_preamble_deps() {
            Ok(deps) => {
                preamble.dependencies = deps;
            }
            Err(err) => {
                self.errors.push(err);
                self.synchronize();
            }
        }
        preamble.range = (header_start..self.prev_end).into();

        // 3. Parse ordinary module body statements
        let mut statements = Vec::new();
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::Eof) {
                break;
            }
            let before = self.pos;
            if let Err(err) = self.parse_top_item(&mut statements) {
                self.errors.push(err);
                self.synchronize();
                // Guarantee forward progress so recovery cannot loop forever.
                if self.pos == before && !matches!(self.peek(), Token::Eof) {
                    self.bump();
                }
            }
        }

        Program { preamble, statements }
    }

    /// Consumes leading `@!` module/package header attributes.
    fn parse_module_metadata_header(&mut self) -> ParserResult<Vec<ModuleMetadataAttribute>> {
        let mut metadata = Vec::new();
        loop {
            self.skip_newlines();
            if !matches!(self.peek(), Token::AtBang) {
                break;
            }
            let start = self.cur_start();
            self.bump(); // consume '@!'
            let root_start = self.cur_start();
            let name = self.expect_identifier(&["attribute name"])?;
            let root = PathSegment {
                name: name.clone(),
                range: (root_start..self.prev_end).into(),
            };
            let members = self.parse_header_members()?;
            let (arguments, construction) = if members.is_empty() {
                if self.eat(&Token::LParen) {
                    // Try the existing inert grammar first. Only a complete
                    // inert parse is publishable as legacy metadata.
                    let checkpoint = self.save_parser_checkpoint();
                    match self.parse_metadata_argument_list().and_then(|args| {
                        self.expect(&Token::RParen, &["\")\""])?;
                        Ok(args)
                    }) {
                        Ok(args) => (args, None),
                        Err(_) => {
                            self.restore_parser_checkpoint(checkpoint);
                            let args = self.parse_header_construction_arguments(0)?;
                            (
                                Vec::new(),
                                Some(ModuleHeaderConstruction {
                                    root,
                                    members,
                                    arguments: Some(args),
                                }),
                            )
                        }
                    }
                } else {
                    (Vec::new(), None)
                }
            } else {
                let args = if self.eat(&Token::LParen) {
                    Some(self.parse_header_construction_arguments(0)?)
                } else {
                    None
                };
                (
                    Vec::new(),
                    Some(ModuleHeaderConstruction {
                        root,
                        members,
                        arguments: args,
                    }),
                )
            };
            if matches!(self.peek(), Token::Dot | Token::ColonColon | Token::LParen)
                || (matches!(self.peek(), Token::Float(_)) && self.cur_start() == self.prev_end && self.cur_text().starts_with('.'))
            {
                return Err(self.error_here(strs(&["module header boundary"])));
            }
            let range = (start..self.prev_end).into();
            metadata.push(ModuleMetadataAttribute {
                name,
                arguments,
                construction,
                range,
            });
            self.skip_newlines();
        }
        Ok(metadata)
    }

    fn parse_header_members(&mut self) -> ParserResult<Vec<PathSegment>> {
        let mut members = Vec::new();
        while self.eat(&Token::Dot) {
            let start = self.cur_start();
            let name = self.expect_identifier(&["attribute member name"])?;
            members.push(PathSegment {
                name,
                range: (start..self.prev_end).into(),
            });
        }
        if matches!(self.peek(), Token::ColonColon) {
            return Err(self.error_here(strs(&["header getter or call"])));
        }
        Ok(members)
    }

    /// Restricted source syntax, not an evaluator. Calls remain unresolved,
    /// and only an authenticated policy consumer can admit their meaning.
    fn parse_header_construction_arguments(&mut self, depth: usize) -> ParserResult<Vec<ModuleHeaderArgument>> {
        if depth >= 32 {
            return Err(self.error_here(strs(&["header argument nesting within limit"])));
        }
        let mut arguments = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek(), Token::RParen) {
            let start = self.cur_start();
            let argument = match self.peek().clone() {
                Token::Int { digits, radix } => {
                    self.bump();
                    ModuleHeaderArgument::Integer {
                        digits,
                        radix,
                        range: (start..self.prev_end).into(),
                    }
                }
                Token::NumericSuffix { coefficient, suffix } => {
                    self.bump();
                    let end = self.prev_end;
                    let split = end - suffix.len();
                    ModuleHeaderArgument::NumericSuffix {
                        coefficient,
                        coefficient_range: (start..split).into(),
                        suffix: PathSegment {
                            name: suffix,
                            range: (split..end).into(),
                        },
                        range: (start..end).into(),
                    }
                }
                Token::Identifier(_) => {
                    let name = self.expect_identifier(&["header argument factory"])?;
                    let root = PathSegment {
                        name,
                        range: (start..self.prev_end).into(),
                    };
                    let members = self.parse_header_members()?;
                    self.expect(&Token::LParen, &["\"(\""])?;
                    let args = self.parse_header_construction_arguments(depth + 1)?;
                    ModuleHeaderArgument::Call {
                        construction: Box::new(ModuleHeaderConstruction {
                            root,
                            members,
                            arguments: Some(args),
                        }),
                        range: (start..self.prev_end).into(),
                    }
                }
                _ => {
                    let value = self.parse_metadata_literal()?;
                    ModuleHeaderArgument::Literal {
                        value,
                        range: (start..self.prev_end).into(),
                    }
                }
            };
            arguments.push(argument);
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            self.skip_newlines();
        }
        self.expect(&Token::RParen, &["\")\""])?;
        Ok(arguments)
    }

    /// Parses a parenthesized list of metadata literal arguments.
    /// If named arguments like `key: val` are present, parses them as a record argument `MetadataLiteral::Record`.
    fn parse_metadata_argument_list(&mut self) -> ParserResult<Vec<MetadataLiteral>> {
        self.skip_newlines();
        if matches!(self.peek(), Token::RParen) {
            return Ok(Vec::new());
        }
        // If first token is `ident:` (named record args for the attribute):
        if matches!(self.peek(), Token::Identifier(_)) && matches!(self.peek_next(), Token::Colon) {
            let mut fields = Vec::new();
            loop {
                self.skip_newlines();
                let key = self.expect_identifier(&["record field key"])?;
                self.expect(&Token::Colon, &["\":\""])?;
                self.skip_newlines();
                let val = self.parse_metadata_literal()?;
                fields.push((key, val));
                self.skip_newlines();
                if !self.eat(&Token::Comma) {
                    break;
                }
                if matches!(self.peek(), Token::RParen) {
                    break;
                }
            }
            return Ok(vec![MetadataLiteral::Record(fields)]);
        }

        let mut args = Vec::new();
        loop {
            self.skip_newlines();
            args.push(self.parse_metadata_literal()?);
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            if matches!(self.peek(), Token::RParen) {
                break;
            }
        }
        Ok(args)
    }

    /// Parses an inert metadata literal (unit, bool, int, float, string, symbol, tuple, record).
    fn parse_metadata_literal(&mut self) -> ParserResult<MetadataLiteral> {
        self.skip_newlines();
        match self.peek().clone() {
            Token::True => {
                self.bump();
                Ok(MetadataLiteral::Bool(true))
            }
            Token::False => {
                self.bump();
                Ok(MetadataLiteral::Bool(false))
            }
            Token::Int { digits, radix: _ } => {
                self.bump();
                Ok(MetadataLiteral::Int(digits))
            }
            Token::Float(f) => {
                self.bump();
                Ok(MetadataLiteral::Float(f))
            }
            Token::String(s) => {
                self.bump();
                Ok(MetadataLiteral::String(s))
            }
            Token::Hash => {
                self.bump(); // '#'
                let sym = self.expect_identifier(&["symbol name"])?;
                Ok(MetadataLiteral::Symbol(sym))
            }
            Token::QuotedSymbol(s) => {
                self.bump();
                Ok(MetadataLiteral::Symbol(s))
            }
            Token::LParen => {
                self.bump(); // '('
                self.skip_newlines();
                if self.eat(&Token::RParen) {
                    return Ok(MetadataLiteral::Unit);
                }
                // Could be a tuple `(a, b)` or `(key: val, ...)`
                // Check if first element is a record field `ident:`
                if matches!(self.peek(), Token::Identifier(_)) && matches!(self.peek_next(), Token::Colon) {
                    let mut fields = Vec::new();
                    loop {
                        self.skip_newlines();
                        let key = self.expect_identifier(&["record field key"])?;
                        self.expect(&Token::Colon, &["\":\""])?;
                        self.skip_newlines();
                        let val = self.parse_metadata_literal()?;
                        fields.push((key, val));
                        self.skip_newlines();
                        if !self.eat(&Token::Comma) {
                            break;
                        }
                        if matches!(self.peek(), Token::RParen) {
                            break; // trailing comma
                        }
                    }
                    self.expect(&Token::RParen, &["\")\""])?;
                    Ok(MetadataLiteral::Record(fields))
                } else {
                    let mut elements = Vec::new();
                    loop {
                        self.skip_newlines();
                        elements.push(self.parse_metadata_literal()?);
                        self.skip_newlines();
                        if !self.eat(&Token::Comma) {
                            break;
                        }
                        if matches!(self.peek(), Token::RParen) {
                            break; // trailing comma
                        }
                    }
                    self.expect(&Token::RParen, &["\")\""])?;
                    Ok(MetadataLiteral::Tuple(elements))
                }
            }
            Token::LBrace => {
                self.bump(); // '{'
                let mut fields = Vec::new();
                loop {
                    self.skip_newlines();
                    if matches!(self.peek(), Token::RBrace) {
                        break;
                    }
                    let key = self.expect_identifier(&["record field key"])?;
                    self.expect(&Token::Colon, &["\":\""])?;
                    self.skip_newlines();
                    let val = self.parse_metadata_literal()?;
                    fields.push((key, val));
                    self.skip_newlines();
                    if !self.eat(&Token::Comma) {
                        break;
                    }
                }
                self.expect(&Token::RBrace, &["\"}\""])?;
                Ok(MetadataLiteral::Record(fields))
            }
            _ => Err(self.error_here(strs(&["metadata literal (bool, number, string, symbol, tuple, record)"]))),
        }
    }

    /// Consumes preamble dependency declarations (`import`, `from`, `export ... from`, `expose`).
    fn parse_module_preamble_deps(&mut self) -> ParserResult<Vec<DependencyDecl>> {
        let mut deps = Vec::new();
        loop {
            self.skip_newlines();
            match self.peek() {
                Token::Import => {
                    let decl = self.parse_module_import()?;
                    deps.push(DependencyDecl::Import(decl));
                }
                Token::From => {
                    let decl = self.parse_selective_import()?;
                    deps.push(DependencyDecl::Import(decl));
                }
                Token::Expose => {
                    let decl = self.parse_expose_decl()?;
                    deps.push(DependencyDecl::Expose(decl));
                }
                Token::Export => {
                    // Check if direct re-export: `export ... from .path` vs local export: `export Name`
                    // We lookahead: if after items there is `from`, it is ReExport.
                    // If not, this terminates preamble and begins body.
                    if self.is_direct_reexport_ahead() {
                        let decl = self.parse_reexport_decl()?;
                        deps.push(DependencyDecl::ReExport(decl));
                    } else {
                        break;
                    }
                }
                Token::AtBang => {
                    let start = self.cur_start();
                    self.bump();
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(
                            "module.attribute_outside_header: @! attributes must appear at the top of the file before imports".to_string(),
                        ),
                        range: start..self.prev_end,
                    });
                }
                _ => break,
            }
            // Consume terminating newline or semicolon after preamble declaration
            match self.peek() {
                Token::Newline | Token::Semicolon => {
                    self.bump();
                }
                Token::Eof => break,
                _ if self.has_suppressed_selector_item_line_break() => {}
                _ => return Err(self.error_here(strs(&["newline", "\";\""]))),
            }
        }
        Ok(deps)
    }

    /// Lookahead helper to distinguish `export Item from .path` (preamble) from `export Item` (body).
    fn is_direct_reexport_ahead(&self) -> bool {
        let mut p = self.pos + 1; // skip Token::Export
        // Skip over ( items... ) or single/multiple items up to newline/semicolon/EOF
        let mut paren_depth = 0;
        while p < self.tokens.len() {
            let tok = &self.tokens[p].token;
            match tok {
                Token::LParen => paren_depth += 1,
                Token::RParen => {
                    if paren_depth > 0 {
                        paren_depth -= 1;
                    }
                }
                Token::From if paren_depth == 0 => return true,
                Token::Newline | Token::Semicolon | Token::Eof if paren_depth == 0 => return false,
                _ => {}
            }
            p += 1;
        }
        false
    }

    /// Parses an import path: absolute `geometry.point` or relative `.point`, `..units`.
    fn parse_import_path(&mut self) -> ParserResult<ImportPath> {
        let start = self.cur_start();
        let root = if matches!(self.peek(), Token::Dot | Token::DotDot | Token::DotDotDot) {
            let dots_start = self.cur_start();
            let mut dots: u16 = 0;
            while matches!(self.peek(), Token::Dot | Token::DotDot | Token::DotDotDot) {
                match self.peek() {
                    Token::Dot => {
                        dots += 1;
                        self.bump();
                    }
                    Token::DotDot => {
                        dots += 2;
                        self.bump();
                    }
                    Token::DotDotDot => {
                        dots += 3;
                        self.bump();
                    }
                    _ => unreachable!(),
                }
            }
            let dots_range = (dots_start..self.prev_end).into();
            ImportRoot::Relative { dots, range: dots_range }
        } else {
            let seg_start = self.cur_start();
            let name = self.expect_component_identifier(&["module path root"])?;
            let seg_range = (seg_start..self.prev_end).into();
            ImportRoot::Absolute(PathSegment { name, range: seg_range })
        };

        let mut segments = Vec::new();
        // If relative with 1 or more dots, the next identifier is the first segment (if present)
        if matches!(root, ImportRoot::Relative { .. }) && Self::label_name(self.peek()).is_some() {
            let seg_start = self.cur_start();
            let name = self.expect_component_identifier(&["path segment"])?;
            let seg_range = (seg_start..self.prev_end).into();
            segments.push(PathSegment { name, range: seg_range });
        }

        while self.eat(&Token::Dot) {
            let seg_start = self.cur_start();
            let name = self.expect_component_identifier(&["path segment"])?;
            let seg_range = (seg_start..self.prev_end).into();
            segments.push(PathSegment { name, range: seg_range });
        }

        let range = (start..self.prev_end).into();
        Ok(ImportPath { root, segments, range })
    }

    /// Parses whole-module import: `import path (as Alias)?`.
    fn parse_module_import(&mut self) -> ParserResult<ImportDecl> {
        let start = self.cur_start();
        self.bump(); // consume 'import'
        if matches!(self.peek(), Token::String(_)) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "physical string imports `import \"...\"` have been retired; use logical imports like `import geometry.point`".to_string(),
                ),
                range: start..self.tokens[self.pos].end,
            });
        }
        let path = self.parse_import_path()?;
        let alias = if self.eat(&Token::As) {
            let alias_start = self.cur_start();
            let name = self.expect_identifier(&["import alias"])?;
            let range = (alias_start..self.prev_end).into();
            Some(ImportAlias { name, range })
        } else {
            None
        };
        let range = (start..self.prev_end).into();
        Ok(ImportDecl::Module(ModuleImportDecl { path, alias, range }))
    }

    /// Parses selective import: `from path import (Item, ...) | Item, ...`.
    fn parse_selective_import(&mut self) -> ParserResult<ImportDecl> {
        let start = self.cur_start();
        self.bump(); // consume 'from'
        let path = self.parse_import_path()?;
        self.expect(&Token::Import, &["\"import\""])?;
        let items = self.parse_import_items()?;
        let range = (start..self.prev_end).into();
        Ok(ImportDecl::Selective(SelectiveImportDecl { path, items, range }))
    }

    /// Parses import items list: flat or grouped `( ... )`.
    fn parse_import_items(&mut self) -> ParserResult<Vec<ImportItem>> {
        let mut items = Vec::new();
        if self.eat(&Token::LParen) {
            self.skip_newlines();
            while !matches!(self.peek(), Token::RParen | Token::Eof) {
                let item_start = self.cur_start();
                let name_start = self.cur_start();
                let name = self.expect_identifier(&["imported item name"])?;
                let name_range = (name_start..self.prev_end).into();
                let selector = self.parse_named_selector_spec(name.clone(), name_range)?;
                let alias = if self.eat(&Token::As) {
                    let alias_start = self.cur_start();
                    let alias_name = self.expect_identifier(&["import alias"])?;
                    let alias_range = (alias_start..self.prev_end).into();
                    Some(ImportAlias {
                        name: alias_name,
                        range: alias_range,
                    })
                } else {
                    None
                };
                let item_range = (item_start..self.prev_end).into();
                items.push(ImportItem {
                    name,
                    name_range,
                    selector,
                    alias,
                    range: item_range,
                });
                self.skip_newlines();
                if !self.eat(&Token::Comma) {
                    break;
                }
                self.skip_newlines();
            }
            self.skip_newlines();
            self.expect(&Token::RParen, &["\")\""])?;
        } else {
            loop {
                let item_start = self.cur_start();
                let name_start = self.cur_start();
                let name = self.expect_identifier(&["imported item name"])?;
                let name_range = (name_start..self.prev_end).into();
                let selector = self.parse_named_selector_spec(name.clone(), name_range)?;
                let alias = if self.eat(&Token::As) {
                    let alias_start = self.cur_start();
                    let alias_name = self.expect_identifier(&["import alias"])?;
                    let alias_range = (alias_start..self.prev_end).into();
                    Some(ImportAlias {
                        name: alias_name,
                        range: alias_range,
                    })
                } else {
                    None
                };
                let item_range = (item_start..self.prev_end).into();
                items.push(ImportItem {
                    name,
                    name_range,
                    selector,
                    alias,
                    range: item_range,
                });
                if !self.eat(&Token::Comma) {
                    break;
                }
            }
        }
        Ok(items)
    }

    /// Parses direct re-export: `export Item, ... from path`.
    fn parse_reexport_decl(&mut self) -> ParserResult<ReExportDecl> {
        let start = self.cur_start();
        self.bump(); // consume 'export'
        let items = self.parse_export_items()?;
        self.expect(&Token::From, &["\"from\""])?;
        let path = self.parse_import_path()?;
        let range = (start..self.prev_end).into();
        Ok(ReExportDecl { path, items, range })
    }

    /// Parses local export declaration in body: `export Item, ...`.
    fn parse_export_decl(&mut self) -> ParserResult<ExportDecl> {
        let start = self.cur_start();
        self.bump(); // consume 'export'
        let items = self.parse_export_items()?;
        let range = (start..self.prev_end).into();
        Ok(ExportDecl { items, range })
    }

    /// Parses export items list: flat or grouped `( ... )`.
    fn parse_export_items(&mut self) -> ParserResult<Vec<ExportItem>> {
        let mut items = Vec::new();
        if self.eat(&Token::LParen) {
            self.skip_newlines();
            while !matches!(self.peek(), Token::RParen | Token::Eof) {
                let item_start = self.cur_start();
                let name_start = self.cur_start();
                let local_or_remote_name = self.expect_identifier(&["exported item name"])?;
                let name_range = (name_start..self.prev_end).into();
                let selector = self.parse_named_selector_spec(local_or_remote_name.clone(), name_range)?;
                let alias = if self.eat(&Token::As) {
                    let alias_start = self.cur_start();
                    let alias_name = self.expect_identifier(&["export alias"])?;
                    let alias_range = (alias_start..self.prev_end).into();
                    Some(ExportAlias {
                        name: alias_name,
                        range: alias_range,
                    })
                } else {
                    None
                };
                let item_range = (item_start..self.prev_end).into();
                items.push(ExportItem {
                    local_or_remote_name,
                    name_range,
                    selector,
                    alias,
                    range: item_range,
                });
                self.skip_newlines();
                if !self.eat(&Token::Comma) {
                    break;
                }
                self.skip_newlines();
            }
            self.skip_newlines();
            self.expect(&Token::RParen, &["\")\""])?;
        } else {
            loop {
                let item_start = self.cur_start();
                let name_start = self.cur_start();
                let local_or_remote_name = self.expect_identifier(&["exported item name"])?;
                let name_range = (name_start..self.prev_end).into();
                let selector = self.parse_named_selector_spec(local_or_remote_name.clone(), name_range)?;
                let alias = if self.eat(&Token::As) {
                    let alias_start = self.cur_start();
                    let alias_name = self.expect_identifier(&["export alias"])?;
                    let alias_range = (alias_start..self.prev_end).into();
                    Some(ExportAlias {
                        name: alias_name,
                        range: alias_range,
                    })
                } else {
                    None
                };
                let item_range = (item_start..self.prev_end).into();
                items.push(ExportItem {
                    local_or_remote_name,
                    name_range,
                    selector,
                    alias,
                    range: item_range,
                });
                if !self.eat(&Token::Comma) {
                    break;
                }
            }
        }
        Ok(items)
    }

    /// Parses path exposure declaration: `expose .child` (.telos only).
    fn parse_expose_decl(&mut self) -> ParserResult<ExposeDecl> {
        let start = self.cur_start();
        self.bump(); // consume 'expose'

        // Operand must be a single dot followed by single immediate child identifier
        if matches!(self.peek(), Token::DotDot | Token::DotDotDot) {
            let err_start = self.cur_start();
            self.bump();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("expose operand cannot ascend with `..`; must be immediate child `.child`".to_string()),
                range: err_start..self.prev_end,
            });
        }

        if !self.eat(&Token::Dot) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("expose operand must be an immediate child starting with `.`, e.g. `expose .child`".to_string()),
                range: start..self.tokens[self.pos].end,
            });
        }

        let child_start = self.cur_start();
        let name = self.expect_component_identifier(&["immediate child name"])?;
        let child_range = (child_start..self.prev_end).into();

        if matches!(self.peek(), Token::Dot) {
            self.bump();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("expose operand must be a single immediate child segment (cannot be multi-segment like `.a.b`)".to_string()),
                range: child_start..self.tokens[self.pos].end,
            });
        }

        let child = PathSegment { name, range: child_range };
        let range = (start..self.prev_end).into();
        Ok(ExposeDecl { child, range })
    }

    /// Parses one top-level item into `out`.
    ///
    /// A `class` declaration (optionally preceded by header attributes,
    /// U-ANNOT-LAYOUT §3.3 — `Token::At` also dispatches here, since nothing
    /// else in top-level position starts with `@`) is a compound statement
    /// that must be followed by a newline terminator (never end-of-file);
    /// anything else is a run of small statements separated by `;` and
    /// terminated by a newline or end-of-file.
    ///
    /// # Errors
    ///
    /// Returns a [`SyntaxError`] if the item or its terminator is malformed.
    fn parse_top_item(&mut self, out: &mut Vec<Statement>) -> ParserResult<()> {
        let mut header_attrs = Vec::new();
        while matches!(self.peek(), Token::At) {
            self.parse_attribute_into(&mut header_attrs)?;
            self.skip_newlines();
        }
        let export_range = self.inline_export_modifier_ahead()?;
        if export_range.is_none() && matches!(self.peek(), Token::Export) && matches!(self.peek_next(), Token::Impl) {
            let start = self.cur_start();
            let end = self.tokens[self.pos + 1].end;
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("export.illegal_target: `impl` declarations cannot be exported inline".to_string()),
                range: start..end,
            });
        }
        let modifiers = if let Some(range) = export_range {
            self.bump();
            let binding_start = matches!(self.peek(), Token::Let)
                || (matches!(self.peek(), Token::Const) && !self.is_module_function_start() && !self.is_data_declaration_start());
            if binding_start {
                let kind = if matches!(self.peek(), Token::Const) {
                    BindingKind::Const
                } else {
                    BindingKind::Let
                };
                out.push(self.parse_binding(kind, Some(range))?);
                return self.finish_exported_binding_tail(out);
            }

            // Other declaration modifiers, such as `const` or `native`, may
            // follow `export`. Continue through the ordinary declaration path
            // so its placement and implementation checks remain shared.
            let mut modifiers =
                if self.is_module_function_start() || self.is_data_declaration_start() || (self.is_modifier_start() && !self.module_expression_starts_here()) {
                    self.parse_declaration_modifiers()?
                } else {
                    ParsedModifiers::default()
                };
            modifiers.export_range = Some(range);
            modifiers
        } else if self.is_module_function_start() || self.is_data_declaration_start() || (self.is_modifier_start() && !self.module_expression_starts_here()) {
            self.parse_declaration_modifiers()?
        } else {
            ParsedModifiers::default()
        };
        if matches!(self.peek(), Token::Fn)
            || (modifiers.implementation != ImplementationKind::Telos
                && matches!(self.peek(), Token::Identifier(_))
                && matches!(self.peek_next(), Token::LParen | Token::Arrow))
        {
            let function = self.parse_module_function(header_attrs, modifiers)?;
            out.push(function);
            // Module functions follow other compound declarations and require
            // the same explicit newline boundary at module scope, unless at EOF.
            if matches!(self.peek(), Token::Newline) {
                self.bump();
            } else if !matches!(self.peek(), Token::Eof) {
                return Err(self.error_here(strs(&["newline"])));
            }
            return Ok(());
        }
        if !matches!(self.peek(), Token::Class) {
            if let Some(range) = modifiers.abstract_range {
                return Err(self.class_only_modifier_error("abstract", range));
            }
            if let Some(range) = modifiers.base_range {
                return Err(self.class_only_modifier_error("base", range));
            }
            if let Some(range) = modifiers.sealed_range {
                return Err(self.class_only_modifier_error("sealed", range));
            }
        }
        if !header_attrs.is_empty()
            || modifiers.export_range.is_some()
            || modifiers.implementation_range.is_some()
            || modifiers.visibility_range.is_some()
            || modifiers.final_range.is_some()
            || modifiers.primitive_range.is_some()
            || ((matches!(self.peek(), Token::Class | Token::Data | Token::Trait) && matches!(self.peek_next(), Token::Identifier(_)))
                || self.is_protocol_declaration_ahead()
                || matches!(self.peek(), Token::Impl)
                || (matches!(self.peek(), Token::TypeKw) && matches!(self.peek_next(), Token::Data)))
        {
            if modifiers.is_final {
                let range = modifiers.final_range.expect("final modifier has a source range");
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("final.illegal_target: 'final' is only supported on class and trait methods".to_string()),
                    range: range.start..range.end,
                });
            }
            if modifiers.is_primitive && !matches!(self.peek(), Token::Class) {
                let range = modifiers.primitive_range.expect("primitive modifier has a source range");
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("primitive.illegal_target: 'primitive' is supported only on classes and callable declarations".to_string()),
                    range: range.start..range.end,
                });
            }
            if let Some(range) = modifiers.visibility_range {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "modifier.illegal_target: top-level declarations cannot have visibility modifiers; use module exports (e.g. 'export')".to_string(),
                    ),
                    range: range.start..range.end,
                });
            }
            if modifiers.implementation == ImplementationKind::Foreign {
                let range = modifiers.implementation_range.map(|r| r.start..r.end).unwrap_or(0..0);
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("foreign.illegal_target: 'foreign' modifier is only supported on callables".to_string()),
                    range,
                });
            }
            let stmt = if matches!(self.peek(), Token::Data) {
                if modifiers.implementation == ImplementationKind::Foreign {
                    let k = modifiers.implementation.as_str();
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(format!("{k}.illegal_target: 'data' declarations cannot be marked '{k}'")),
                        range: modifiers.implementation_range.map(|r| r.start..r.end).unwrap_or(0..0),
                    });
                }
                self.parse_data(header_attrs, modifiers)?
            } else if matches!(self.peek(), Token::TypeKw) {
                if matches!(self.peek_next(), Token::Data) {
                    if modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign {
                        let k = modifiers.implementation.as_str();
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message(format!("{k}.illegal_target: 'type data' declarations cannot be marked '{k}'")),
                            range: modifiers.implementation_range.map(|r| r.start..r.end).unwrap_or(0..0),
                        });
                    }
                    self.parse_retired_type_data(header_attrs, modifiers)?
                } else {
                    if modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign {
                        let k = modifiers.implementation.as_str();
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message(format!("{k}.illegal_target: 'type' declarations cannot be marked '{k}'")),
                            range: modifiers.implementation_range.map(|r| r.start..r.end).unwrap_or(0..0),
                        });
                    }
                    self.parse_type_definition_with_modifiers(modifiers)?
                }
            } else if matches!(self.peek(), Token::Impl) {
                if let Some(range) = modifiers.implementation_range {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("native.illegal_target: 'impl' declarations cannot be marked 'native'".to_string()),
                        range: range.start..range.end,
                    });
                }
                self.parse_impl(header_attrs)?
            } else if matches!(self.peek(), Token::Trait) {
                if let Some(range) = modifiers.implementation_range {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("native.illegal_target: 'trait' declarations cannot be marked 'native'".to_string()),
                        range: range.start..range.end,
                    });
                }
                self.parse_trait(header_attrs, modifiers.export_range)?
            } else if self.is_protocol_declaration_ahead() {
                if let Some(range) = modifiers.implementation_range {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("native.illegal_target: 'protocol' declarations cannot be marked 'native'".to_string()),
                        range: range.start..range.end,
                    });
                }
                self.parse_protocol(header_attrs, modifiers.export_range)?
            } else if matches!(self.peek(), Token::Class) {
                self.parse_class(header_attrs, modifiers)?
            } else {
                return Err(self.error_here(strs(&["\"class\"", "\"data\"", "\"trait\"", "\"impl\"", "\"type\""])));
            };
            out.push(stmt);
            // A compound statement requires a NEWLINE terminator, unless at EOF.
            if matches!(self.peek(), Token::Newline) {
                self.bump();
            } else if !matches!(self.peek(), Token::Eof) {
                return Err(self.error_here(strs(&["newline"])));
            }
            Ok(())
        } else {
            let last_statement_is_export = loop {
                let stmt = self.parse_small_statement()?;
                let is_export = matches!(stmt, Statement::Export(_));
                out.push(stmt);
                if matches!(self.peek(), Token::Semicolon) {
                    self.bump();
                    if matches!(self.peek(), Token::Newline | Token::Eof) {
                        break is_export; // trailing ';'
                    }
                } else {
                    break is_export;
                }
            };
            match self.peek() {
                Token::Newline => {
                    self.bump();
                    Ok(())
                }
                Token::Eof => Ok(()),
                _ if last_statement_is_export && self.has_suppressed_selector_item_line_break() => Ok(()),
                _ => Err(self.error_here(strs(&["\";\"", "newline"]))),
            }
        }
    }

    fn finish_exported_binding_tail(&mut self, out: &mut Vec<Statement>) -> ParserResult<()> {
        loop {
            if !self.eat(&Token::Semicolon) {
                break;
            }
            if matches!(self.peek(), Token::Newline | Token::Eof) {
                break;
            }
            out.push(self.parse_small_statement()?);
        }
        match self.peek() {
            Token::Newline => {
                self.bump();
                Ok(())
            }
            Token::Eof => Ok(()),
            _ => Err(self.error_here(strs(&["\";\"", "newline"]))),
        }
    }

    fn inline_export_modifier_ahead(&self) -> ParserResult<Option<SourceRange>> {
        if !matches!(self.peek(), Token::Export) {
            return Ok(None);
        }
        let mut export_count = 0;
        while matches!(self.peek_at(export_count), Token::Export) {
            export_count += 1;
        }
        let mut offset = export_count;
        while Self::is_declaration_modifier_token(self.peek_at(offset)) || self.is_class_base_modifier_at(offset) {
            if matches!(self.peek_at(offset), Token::Const) {
                let mut lookahead = offset + 1;
                while Self::is_declaration_modifier_token(self.peek_at(lookahead)) {
                    lookahead += 1;
                }
                if !matches!(self.peek_at(lookahead), Token::Fn) {
                    break;
                }
            }
            offset += 1;
        }
        let target = self.peek_at(offset);
        let is_target = matches!(target, Token::Fn | Token::Class | Token::Data | Token::Trait | Token::Let | Token::Const)
            || self.is_protocol_declaration_at(offset)
            || (matches!(target, Token::TypeKw) && (offset > export_count || !matches!(self.peek_at(offset + 1), Token::Data)))
            || (offset > export_count && matches!(target, Token::Identifier(_)) && matches!(self.peek_at(offset + 1), Token::LParen | Token::Arrow));
        if !is_target {
            return Ok(None);
        }
        if export_count > 1 {
            let duplicate = &self.tokens[self.pos + 1];
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("export.duplicate_modifier: duplicate `export` modifier".to_string()),
                range: duplicate.start..duplicate.end,
            });
        }
        let token = &self.tokens[self.pos];
        Ok(Some((token.start..token.end).into()))
    }

    /// Skips tokens until the next plausible statement boundary.
    ///
    /// Consumes a terminating newline or `;` (so the next statement starts
    /// fresh) and stops — without consuming — at a `}`, end-of-file, or a
    /// statement-introducing keyword (`class`, `data`, `let`, `return`).
    fn synchronize(&mut self) {
        loop {
            match self.peek() {
                Token::Eof | Token::RBrace => return,
                Token::Newline | Token::Semicolon => {
                    self.bump();
                    return;
                }
                Token::Class | Token::Data | Token::Impl | Token::TypeKw | Token::Let | Token::Const | Token::Return | Token::Import | Token::Export => return,
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// Parses a small (single-line) statement: `let`, `return`, `export`, or an
    /// expression statement.
    ///
    /// # Errors
    ///
    /// Propagates any error from the underlying statement parser.
    fn parse_small_statement(&mut self) -> ParserResult<Statement> {
        if self.is_module_function_start() {
            return Err(self.function_not_top_level_error());
        }
        match self.peek() {
            Token::TypeKw => {
                if matches!(self.peek_next(), Token::Data) {
                    self.parse_retired_type_data(Vec::new(), ParsedModifiers::default())
                } else {
                    self.parse_type_definition()
                }
            }
            Token::Data => self.parse_data(Vec::new(), ParsedModifiers::default()),
            Token::Let => self.parse_binding(BindingKind::Let, None),
            Token::Const => self.parse_binding(BindingKind::Const, None),
            Token::Return => self.parse_return(),
            Token::For => self.parse_for(),
            Token::Throw => self.parse_throw(),
            Token::Try => self.parse_try(),
            Token::Export => {
                let export_decl = self.parse_export_decl()?;
                Ok(Statement::Export(export_decl))
            }
            Token::Import | Token::From | Token::Expose => {
                let start = self.cur_start();
                let tok_name = match self.peek() {
                    Token::Import => "import",
                    Token::From => "from ... import",
                    Token::Expose => "expose",
                    _ => unreachable!(),
                };
                self.bump();
                Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(format!(
                        "import.outside_preamble: static `{}` declarations must appear in the module dependency preamble at the top of the file",
                        tok_name
                    )),
                    range: start..self.prev_end,
                })
            }
            Token::AtBang => {
                let start = self.cur_start();
                self.bump();
                Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "module.attribute_outside_header: @! attributes must appear at the top of the file before imports".to_string(),
                    ),
                    range: start..self.prev_end,
                })
            }
            Token::Break => {
                let start = self.cur_start();
                self.bump(); // 'break'
                Ok(Statement::Break {
                    range: (start..self.prev_end).into(),
                })
            }
            Token::Continue => {
                let start = self.cur_start();
                self.bump(); // 'continue'
                Ok(Statement::Continue {
                    range: (start..self.prev_end).into(),
                })
            }
            _ => self.parse_expr_statement(),
        }
    }

    fn validate_module_function_modifiers(&self, modifiers: &ParsedModifiers) -> ParserResult<()> {
        if let Some(range) = modifiers.abstract_range {
            return Err(self.class_only_modifier_error("abstract", range));
        }
        if let Some(range) = modifiers.base_range {
            return Err(self.class_only_modifier_error("base", range));
        }
        if let Some(range) = modifiers.sealed_range {
            return Err(self.class_only_modifier_error("sealed", range));
        }
        if let Some(range) = modifiers.visibility_range {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("modifier.illegal_target: module functions do not admit declaration visibility modifiers".to_string()),
                range: range.start..range.end,
            });
        }
        if let Some(range) = modifiers.primitive_range {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("primitive.illegal_target: module functions cannot be marked 'primitive'".to_string()),
                range: range.start..range.end,
            });
        }
        if modifiers.implementation == ImplementationKind::Foreign {
            let range = modifiers
                .implementation_range
                .unwrap_or_else(|| (self.cur_start()..self.tokens[self.pos].end).into());
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("declaration.function-implementation-not-supported: module functions do not support 'foreign'".to_string()),
                range: range.start..range.end,
            });
        }
        if modifiers.is_final {
            let range = modifiers.final_range.unwrap_or_else(|| (self.cur_start()..self.tokens[self.pos].end).into());
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("final.illegal_target: 'final' is only supported on class and trait methods".to_string()),
                range: range.start..range.end,
            });
        }
        Ok(())
    }

    fn class_only_modifier_error(&self, modifier: &str, range: SourceRange) -> SyntaxError {
        SyntaxError {
            kind: SyntaxErrorKind::Message(format!("{modifier}.illegal_target: '{modifier}' is supported only on class declarations")),
            range: range.start..range.end,
        }
    }

    fn parse_module_function(&mut self, attributes: Vec<Attribute>, modifiers: ParsedModifiers) -> ParserResult<Statement> {
        let declaration_start = modifiers
            .export_range
            .or(modifiers.visibility_range)
            .or(modifiers.const_range)
            .or(modifiers.implementation_range)
            .or(modifiers.primitive_range)
            .map(|range| range.start)
            .unwrap_or_else(|| self.cur_start());

        self.validate_module_function_modifiers(&modifiers)?;

        let fn_start = self.cur_start();
        let fn_range: SourceRange = if self.eat(&Token::Fn) {
            (fn_start..self.prev_end).into()
        } else {
            (declaration_start..declaration_start).into()
        };

        let mut member_modifiers = modifiers;
        member_modifiers.visibility = Visibility::Public;
        member_modifiers.visibility_range = None;
        member_modifiers.is_final = false;
        member_modifiers.final_range = None;
        member_modifiers.is_primitive = false;
        member_modifiers.primitive_range = None;

        let behavior = self.parse_behavior_after_head(
            BehaviorDeclarationContext::ModuleFunction,
            attributes,
            member_modifiers,
            declaration_start,
            crate::ast::MemberSideSyntax::Instance,
            None,
        )?;

        if behavior.return_annotation().is_none() {
            let message = match &behavior {
                BehaviorMember::Getter(_) => "module function getters require an explicit `-> Type` result annotation",
                _ => "module functions require an explicit `-> Type` result annotation",
            };
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(message.to_string()),
                range: behavior.name_range().start..behavior.name_range().end,
            });
        }

        match (modifiers.implementation, behavior.body()) {
            (ImplementationKind::Telos, MemberBody::Declaration) => {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("declaration.function-body-required: a Telos function must have a body".to_string()),
                    range: fn_range.start..fn_range.end,
                });
            }
            (ImplementationKind::Native | ImplementationKind::Intrinsic, MemberBody::Expression(_) | MemberBody::Block(_)) => {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "declaration.implementation-body-forbidden: native and intrinsic functions cannot have a Telos body".to_string(),
                    ),
                    range: declaration_start..self.prev_end,
                });
            }
            _ => {}
        }

        Ok(Statement::Function(FunctionDef {
            behavior,
            fn_range,
            export_range: modifiers.export_range,
        }))
    }

    /// Parses a static definition declaration (Spec 04 §7.5, §13, C4):
    /// `type Name<T>: Result where ... = Body` or
    /// `type Name<T>: Result where ... { statements }`
    fn parse_type_definition(&mut self) -> ParserResult<Statement> {
        self.parse_type_definition_with_modifiers(ParsedModifiers::default())
    }

    #[deprecated(note = "use parse_type_definition")]
    #[allow(dead_code)]
    fn parse_type_alias(&mut self) -> ParserResult<Statement> {
        self.parse_type_definition()
    }

    fn parse_type_definition_with_modifiers(&mut self, modifiers: ParsedModifiers) -> ParserResult<Statement> {
        let start = modifiers
            .export_range
            .or(modifiers.implementation_range)
            .map(|r| r.start)
            .unwrap_or_else(|| self.cur_start());
        self.expect(&Token::TypeKw, &["\"type\""])?;
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["type definition name"])?;
        let name_range = (name_start..self.prev_end).into();

        let parameters = self.parse_optional_static_parameters()?;
        let result_domain = if self.eat(&Token::Colon) { Some(self.parse_static_domain()?) } else { None };

        self.skip_newlines_if_followed_by(&Token::Where);
        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        let body = if matches!(self.peek(), Token::LBrace) {
            StaticDefinitionBody::Block(self.parse_lexical_block()?)
        } else {
            self.skip_newlines_if_followed_by(&Token::Equal);
            if self.eat(&Token::Equal) {
                let expr = self.parse_static_definition_expression_body(result_domain.is_some())?;
                StaticDefinitionBody::Expression(Box::new(expr))
            } else if modifiers.implementation == ImplementationKind::Intrinsic {
                StaticDefinitionBody::Intrinsic {
                    range: modifiers.implementation_range.unwrap_or(name_range),
                }
            } else {
                return Err(self.error_here(vec!["\"=\"".to_string(), "\"{\"".to_string()]));
            }
        };

        let range: SourceRange = (start..self.prev_end).into();
        Ok(Statement::TypeDefinition(TypeDefinitionDef {
            name,
            export_range: modifiers.export_range,
            name_range,
            parameters,
            result_domain,
            where_clause,
            body,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            range,
        }))
    }

    #[deprecated(note = "use parse_type_definition_with_modifiers")]
    #[allow(dead_code)]
    fn parse_type_alias_with_modifiers(&mut self, modifiers: ParsedModifiers) -> ParserResult<Statement> {
        self.parse_type_definition_with_modifiers(modifiers)
    }

    fn parse_static_definition_expression_body(&mut self, has_result_domain: bool) -> ParserResult<Expr> {
        if matches!(self.peek(), Token::LBrace) {
            let next_tok = self.tokens.get(self.pos + 1).map(|l| &l.token);
            if matches!(next_tok, Some(Token::Let | Token::Const | Token::Return | Token::While | Token::For)) {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("stale '= {' syntax: static definition block bodies do not use '='".to_string()),
                    range: self.cur_start()..self.tokens.get(self.pos + 1).map_or(self.prev_end, |l| l.end),
                });
            }
        }

        if matches!(
            self.peek(),
            Token::True
                | Token::False
                | Token::Int { .. }
                | Token::Float(_)
                | Token::String(_)
                | Token::Char(_)
                | Token::StringInterp(_)
                | Token::Hash
                | Token::If
                | Token::While
                | Token::For
                | Token::Not
                | Token::Minus
        ) {
            return self.parse_expr();
        }

        let checkpoint = self.save_parser_checkpoint();
        match self.parse_type_form() {
            Ok(form) if self.errors.len() == checkpoint.errors_len && !matches!(form.expr, TypeAnnotationExpr::Invalid { .. }) => {
                if matches!(self.peek(), Token::Newline | Token::Semicolon | Token::Eof | Token::RBrace) {
                    Ok(Expr::TypeForm(Box::new(form)))
                } else if !has_result_domain {
                    self.restore_parser_checkpoint(checkpoint);
                    let form = self.parse_type_form()?;
                    Ok(Expr::TypeForm(Box::new(form)))
                } else {
                    self.restore_parser_checkpoint(checkpoint);
                    self.parse_expr()
                }
            }
            Ok(_) | Err(_) => {
                if !has_result_domain {
                    self.restore_parser_checkpoint(checkpoint);
                    let form = self.parse_type_form()?;
                    return Ok(Expr::TypeForm(Box::new(form)));
                }
                self.restore_parser_checkpoint(checkpoint);
                self.parse_expr()
            }
        }
    }

    /// Parses `for pattern [at index] in iter, ... { body }` into a
    /// [`Statement::For`]. Parentheses are handled by the pattern grammar, so
    /// `(x, y)` is a tuple pattern rather than a header wrapper.
    /// (ADR-0035 §2, iteration.md §2, U-ITER specification §1.1).
    fn parse_for(&mut self) -> ParserResult<Statement> {
        let start = self.cur_start();
        self.bump(); // 'for'
        let mut lanes = Vec::new();
        loop {
            let lane_start = self.cur_start();
            let pattern = self.parse_pattern()?;
            let index = if matches!(self.peek(), Token::Identifier(name) if name == "at") {
                self.bump();
                let index_start = self.cur_start();
                let name = self.expect_identifier(&["iteration index name"])?;
                Some(ForIndexBinding {
                    name,
                    range: (index_start..self.prev_end).into(),
                })
            } else {
                None
            };
            self.expect(&Token::In, &["\"in\""])?;
            // The loop body starts with `{`, which must remain outside the
            // iterable expression. In particular, member-call parsing can
            // otherwise attach it as a trailing closure to `iter`.
            let iter = self.parse_expr_without_trailing_closures()?;
            lanes.push(ForLane {
                pattern,
                index,
                iter,
                range: (lane_start..self.prev_end).into(),
            });
            if !self.eat(&Token::Comma) {
                break;
            }
        }
        let body = self.parse_loop_body()?;
        let range = (start..self.prev_end).into();
        Ok(Statement::For(ForStatement { lanes, body, range }))
    }

    /// Parses `throw expr` — surface sugar for `expr.raise()`
    fn parse_throw(&mut self) -> ParserResult<Statement> {
        let start = self.cur_start();
        self.bump(); // 'throw'
        let expr = self.parse_expr()?;
        let range = (start..self.prev_end).into();
        Ok(Statement::Throw { expr, range })
    }

    /// Parses `try { P } (on T e { … })* (catch e { … })? (ensure { … })?`
    /// straight into the ADR-0031 §3 **nested re-wrapping** desugar over the
    /// `Block` catch protocol (error-handling.md §2):
    ///
    /// ```telos
    /// { { { P }.on(A) { a => HA } }.on(B) { b => HB } }.ensure { C }
    /// ```
    ///
    /// `on`/`ensure` run their receiver block **eagerly**, so a flat
    /// left-associative chain (`{P}.on(A){}.on(B){}`) would send `on(B)` to the
    /// *value* `on(A)` returns rather than a block — each successive clause
    /// must instead wrap the accumulated expression in a fresh block literal.
    /// `catch e { … }` uses a dedicated catch-all target. A lexical binding
    /// named `Error` cannot redirect it. This mirrors `if`/`while`'s parser-level desugar
    /// to sends (U5) rather than carrying its own `Statement` variant — the
    /// result is an ordinary [`Statement::Expr`].
    ///
    /// `on`/`catch`/`ensure` are **contextual keywords**: recognised as
    /// ordinary [`Token::Identifier`]s solely while parsing this tail
    /// (error-handling.md §2, ADR-0031 §4), so `.on()`/`.ensure()` selectors and
    /// the `Fiber>>try` message keep working everywhere else. `try` itself is a
    /// genuine reserved keyword ([`Token::Try`]); [`Self::parse_property_name`]
    /// additionally accepts it so `fiber.try(...)` still parses.
    ///
    /// # Errors
    ///
    /// Returns an error if any clause is malformed, or if the statement has
    /// neither an `on`/`catch` handler nor an `ensure` block (an empty handler
    /// set is rejected, error-handling.md §2).
    fn parse_try(&mut self) -> ParserResult<Statement> {
        let start = self.cur_start();
        self.bump(); // 'try'
        let mut acc = self.parse_try_block()?;
        let mut has_handler = false;
        let mut has_ensure = false;
        // The very first clause's receiver is the protected block literal
        // itself — already a fresh `Expr::Block`, so it needs no wrapping.
        // Every clause *after* that sends to the **value** the previous
        // eager `.on(_)(_)`/`.ensure(_)` send just produced, not a block —
        // `on`/`ensure` run their receiver immediately, so a flat chain
        // (`{P}.on(A){}.on(B){}`) would send `on(B)` to `on(A)`'s *result*.
        // Each subsequent clause must therefore re-wrap the accumulated
        // expression in a fresh 0-param block first (ADR-0031 §3's nested
        // re-wrapping desugar — see this fn's own doc for the worked
        // example).
        let mut needs_wrap = false;

        while self.at_try_clause() {
            let is_on = matches!(self.peek(), Token::Identifier(kw) if kw == "on");
            let is_catch = matches!(self.peek(), Token::Identifier(kw) if kw == "catch");
            if is_on {
                let clause_start = self.cur_start();
                self.bump(); // 'on'
                let keyword = (clause_start..self.prev_end).into();
                let target = self.parse_type_annotation()?;
                let handler = self.parse_handler_block(Some(target.clone()))?;
                if needs_wrap {
                    acc = Self::wrap_expr_as_block(acc);
                }
                acc = self.wrap_on(acc, Expr::TypeForm(Box::new(target)), handler, start, keyword);
                has_handler = true;
                needs_wrap = true;
            } else if is_catch {
                let start_of_catch = self.cur_start();
                self.bump(); // 'catch'
                let class_range = (start_of_catch..self.prev_end).into();
                let handler = self.parse_handler_block(None)?;
                if needs_wrap {
                    acc = Self::wrap_expr_as_block(acc);
                }
                acc = self.wrap_on(acc, Expr::CatchAllTarget { range: class_range }, handler, start, class_range);
                if self.at_try_clause() && matches!(self.peek(), Token::Identifier(kw) if kw == "catch" || kw == "on") {
                    return Err(self.error_here(strs(&["ensure or end of try after catch (nest another try to handle the handler)"])));
                }
                has_handler = true;
                needs_wrap = true;
            } else {
                break;
            }
        }

        if matches!(self.peek(), Token::Identifier(kw) if kw == "ensure") {
            let clause_start = self.cur_start();
            self.bump(); // 'ensure'
            let keyword = (clause_start..self.prev_end).into();
            let cleanup = self.parse_try_block()?;
            if self.at_try_clause() {
                return Err(self.error_here(strs(&["end of try after ensure (nest another try to protect the cleanup)"])));
            }
            let cleanup_range = cleanup.range();
            if needs_wrap {
                acc = Self::wrap_expr_as_block(acc);
            }
            let range = (start..self.prev_end).into();
            acc = Expr::MethodCall(Box::new(MethodCallExpr {
                object: acc,
                method: "ensure".to_string(),
                method_range: Some(keyword),
                args: vec![PackItem::Positional {
                    expr: cleanup,
                    range: cleanup_range,
                }],
                type_arguments: None,
                invocation_authority: Default::default(),
                range,
            }));
            has_ensure = true;
        }

        if !has_handler && !has_ensure {
            return Err(self.error_here(strs(&["\"on\"", "\"catch\"", "\"ensure\""])));
        }

        let range = (start..self.prev_end).into();
        Ok(Statement::Expr { expr: acc, range })
    }

    /// Protected and cleanup bodies use the block calling convention, but
    /// their braces do not introduce a source-level return target.
    fn parse_try_block(&mut self) -> ParserResult<Expr> {
        let mut expr = self.parse_brace_block()?;
        if let Expr::Block(block) = &mut expr {
            block.is_try_clause = true;
        }
        Ok(expr)
    }

    /// Cross a statement boundary only for a clause head. A following
    /// ordinary call such as `catch()` starts a separate statement.
    fn at_try_clause(&mut self) -> bool {
        let offset = self.skip_newlines_at(self.pos) - self.pos;
        let Token::Identifier(keyword) = self.peek_at(offset) else { return false };
        let is_clause = match keyword.as_str() {
            "on" | "catch" => offset == 0 || matches!(self.peek_at(offset + 1), Token::Identifier(_)),
            "ensure" => offset == 0 || matches!(self.peek_at(offset + 1), Token::LBrace),
            _ => false,
        };
        if is_clause {
            self.skip_newlines();
        }
        is_clause
    }

    /// Wraps `protected` in the `.on(class, handler)` send that one `try`
    /// clause desugars to (`Self::parse_try`), spanning `start..prev_end`.
    fn wrap_on(&self, protected: Expr, class: Expr, handler: Expr, start: usize, keyword: SourceRange) -> Expr {
        let class_range = class.range();
        let handler_range = handler.range();
        let range = (start..self.prev_end).into();
        Expr::MethodCall(Box::new(MethodCallExpr {
            object: protected,
            method: "on".to_string(),
            method_range: Some(keyword),
            args: vec![
                PackItem::Positional {
                    expr: class,
                    range: class_range,
                },
                PackItem::Positional {
                    expr: handler,
                    range: handler_range,
                },
            ],
            type_arguments: None,
            invocation_authority: Default::default(),
            range,
        }))
    }

    /// Keep both identifier ranges distinct from the clause and target.
    /// The second name is contextual, independent of a lexical `Raised`.
    fn parse_handler_block(&mut self, target: Option<TypeAnnotation>) -> ParserResult<Expr> {
        let mut fixed = Vec::with_capacity(2);
        let mut annotation = target;
        loop {
            let start = self.cur_start();
            let name = self.expect_identifier(&["handler parameter"])?;
            fixed.push(ClosureParameter {
                name,
                range: (start..self.prev_end).into(),
                annotation: annotation.take(),
            });
            if fixed.len() == 2 || !self.eat(&Token::Comma) {
                break;
            }
        }
        let start = self.cur_start();
        self.expect(&Token::LBrace, &["\"{\""])?;
        let body = self.parse_block_statements()?;
        self.expect(&Token::RBrace, &["\"}\""])?;
        Ok(Expr::Block(Box::new(BlockExpr {
            params: ClosureParameters { fixed, positional_rest: None },
            body,
            expr_body: false,
            is_try_clause: true,
            range: (start..self.prev_end).into(),
        })))
    }

    /// Parses a complete type annotation / type form (Spec 04 §5).
    pub fn parse_type_annotation(&mut self) -> ParserResult<TypeAnnotation> {
        self.parse_type_form()
    }

    /// Parses the required type following `->`. The arrow proves that the
    /// header continues, so physical newlines before the type are formatting.
    fn parse_type_after_arrow(&mut self) -> ParserResult<TypeAnnotation> {
        self.skip_newlines();
        self.parse_type_annotation()
    }

    /// Parses a type form: type lambda or union type (Spec 04 §5.1).
    pub fn parse_type_form(&mut self) -> ParserResult<TypeAnnotation> {
        if matches!(self.peek(), Token::Less) && self.is_type_lambda_ahead() {
            self.parse_type_lambda()
        } else {
            self.parse_union_type()
        }
    }

    /// Parses a type lambda: `<T, ...> =>> Body` (Spec 04 §9).
    pub fn parse_type_lambda(&mut self) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        self.expect(&Token::Less, &["\"<\""])?;
        self.skip_newlines();
        let mut parameters = Vec::new();
        while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
            let param_start = self.cur_start();
            if matches!(self.peek(), Token::Plus | Token::Minus) {
                self.bump();
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("variance not allowed on type-lambda binder".to_string()),
                    range: param_start..self.prev_end,
                });
            }
            let name_start = self.cur_start();
            let name = self.expect_identifier(&["type lambda parameter name"])?;
            let name_range = (name_start..self.prev_end).into();
            let kind = if self.eat(&Token::ColonColon) {
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("legacy kind ascription '::' is deprecated; use ':' for kind annotations".to_string()),
                    range: param_start..self.prev_end,
                });
                Some(self.parse_classifier_expression()?)
            } else if self.eat(&Token::Colon) {
                Some(self.parse_classifier_expression()?)
            } else {
                None
            };
            let range = (param_start..self.prev_end).into();
            parameters.push(TypeLambdaParameter { name, name_range, kind, range });
            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.skip_newlines();
        self.expect_greater()?;
        self.skip_newlines();
        self.expect(&Token::TypeLambdaArrow, &["\"=>>\""])?;
        let body = self.parse_type_form()?;
        let range = (start..self.prev_end).into();
        Ok(TypeAnnotation {
            expr: TypeAnnotationExpr::TypeLambda {
                parameters,
                body: Box::new(body),
                range,
            },
            range,
        })
    }

    /// Parses a union type `A | B | C` (Spec 04 §5.5).
    pub fn parse_union_type(&mut self) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        let first = self.parse_callable_type()?;
        if matches!(self.peek(), Token::Pipe) && !self.pipe_closes_closure_parameter() {
            let mut members = vec![first];
            while matches!(self.peek(), Token::Pipe) && !self.pipe_closes_closure_parameter() {
                self.bump();
                members.push(self.parse_callable_type()?);
            }
            let range = (start..self.prev_end).into();
            Ok(TypeAnnotation {
                expr: TypeAnnotationExpr::Union { members, range },
                range,
            })
        } else {
            Ok(first)
        }
    }

    fn pipe_closes_closure_parameter(&self) -> bool {
        if !matches!(self.peek(), Token::Pipe) {
            return false;
        }
        let next = self.skip_newlines_at(self.pos + 1);
        matches!(self.tokens.get(next).map(|token| &token.token), Some(Token::LBrace))
    }

    /// Parses a callable type or postfix type (Spec 04 §5.6).
    pub fn parse_callable_type(&mut self) -> ParserResult<TypeAnnotation> {
        self.parse_callable_type_impl(true)
    }

    /// Parses a callable type or postfix type whose top-level return type does
    /// not consume `|` (used as `PatternTypeTarget` in `P is T | Q`).
    pub fn parse_callable_type_no_union(&mut self) -> ParserResult<TypeAnnotation> {
        self.parse_callable_type_impl(false)
    }

    fn parse_callable_type_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        let atom = self.parse_postfix_type_impl(allow_union_return)?;
        if self.eat(&Token::Arrow) {
            let result = if allow_union_return {
                self.parse_type_after_arrow()?
            } else {
                self.skip_newlines();
                self.parse_callable_type_no_union()?
            };
            let range = (start..self.prev_end).into();
            let param = TypeCallableParameter {
                label: None,
                ty: atom.clone(),
                optional: false,
                rest: false,
                range: atom.range,
            };
            Ok(TypeAnnotation {
                expr: TypeAnnotationExpr::Callable {
                    parameters: vec![TypeCallableItem::Parameter(param)],
                    result: Box::new(result),
                    range,
                },
                range,
            })
        } else {
            Ok(atom)
        }
    }

    fn parse_paren_type_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        self.expect(&Token::LParen, &["\"(\""])?;
        if self.eat(&Token::RParen) {
            let unit_range = (start..self.prev_end).into();
            if self.eat(&Token::Arrow) {
                let result = if allow_union_return {
                    self.parse_type_after_arrow()?
                } else {
                    self.skip_newlines();
                    self.parse_callable_type_no_union()?
                };
                let range = (start..self.prev_end).into();
                return Ok(TypeAnnotation {
                    expr: TypeAnnotationExpr::Callable {
                        parameters: Vec::new(),
                        result: Box::new(result),
                        range,
                    },
                    range,
                });
            } else {
                return Ok(TypeAnnotation {
                    expr: TypeAnnotationExpr::Unit { range: unit_range },
                    range: unit_range,
                });
            }
        }

        let mut items = Vec::new();
        let mut trailing_comma = false;
        while !matches!(self.peek(), Token::RParen | Token::Eof) {
            self.skip_newlines();
            let item_start = self.cur_start();

            // Check for lane remainder: `*: ...`, `*: Type`, `**: ...`, `**: Type`, `***: ...`, `***: Type`
            let is_asterisk_token = matches!(self.peek(), Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk);
            if is_asterisk_token && matches!(self.peek_next(), Token::Colon) {
                let lane_mode = match self.peek() {
                    Token::Asterisk => RemainderLaneMode::Positional,
                    Token::DoubleAsterisk => RemainderLaneMode::Labeled,
                    Token::TripleAsterisk => RemainderLaneMode::Complete,
                    _ => unreachable!(),
                };
                self.bump(); // '*' / '**' / '***'
                self.bump(); // ':'
                self.skip_newlines();
                let rem_start = self.cur_start();
                let remainder = if self.eat(&Token::DotDotDot) {
                    AnonymousRemainderSyntax::Unconstrained((rem_start..self.prev_end).into())
                } else {
                    let constraint = self.parse_type_form()?;
                    AnonymousRemainderSyntax::Typed {
                        constraint: Box::new(constraint),
                        range: (rem_start..self.prev_end).into(),
                    }
                };
                let item_range = (item_start..self.prev_end).into();
                items.push(TypeCallableItem::Remainder(TupleRemainderSyntax {
                    mode: lane_mode,
                    remainder,
                    range: item_range,
                }));

                if self.eat(&Token::Comma) {
                    if matches!(self.peek(), Token::RParen) {
                        trailing_comma = true;
                        break;
                    }
                } else {
                    break;
                }
                continue;
            }

            // Check for unconstrained complete remainder `...` when not followed by a type for callable rest
            if matches!(self.peek(), Token::DotDotDot) && matches!(self.peek_next(), Token::Comma | Token::RParen) {
                self.bump(); // '...'
                let item_range = (item_start..self.prev_end).into();
                items.push(TypeCallableItem::Remainder(TupleRemainderSyntax {
                    mode: RemainderLaneMode::Complete,
                    remainder: AnonymousRemainderSyntax::Unconstrained(item_range),
                    range: item_range,
                }));
                if self.eat(&Token::Comma) {
                    if matches!(self.peek(), Token::RParen) {
                        trailing_comma = true;
                        break;
                    }
                } else {
                    break;
                }
                continue;
            }

            if let Some(mode) = self.expansion_mode_at_cursor() {
                let operator_range = (item_start..self.tokens[self.pos].end).into();
                self.bump();
                let operand = self.parse_type_form()?;
                let range = (item_start..self.prev_end).into();
                items.push(TypeCallableItem::Expansion(TypePackExpansionSyntax {
                    mode,
                    operator_range,
                    operand,
                    range,
                }));
                if self.eat(&Token::Comma) {
                    if matches!(self.peek(), Token::RParen) {
                        trailing_comma = true;
                        break;
                    }
                } else {
                    break;
                }
                continue;
            }

            let rest = self.eat(&Token::DotDotDot);
            let mut label = None;

            if matches!(self.peek(), Token::Identifier(_)) {
                if matches!(self.peek_next(), Token::Colon) {
                    let lbl = self.expect_identifier(&["label"])?;
                    self.bump(); // ':'
                    label = Some(lbl);
                } else if matches!(self.peek_next(), Token::Question) {
                    let _lbl = self.expect_identifier(&["label"])?;
                    self.bump(); // '?'
                    // label?: is invalid in tuple types — optional fields belong in Record types
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(
                            "optional labeled members are not permitted in tuple types; use a record type `{ label?: Type }` instead".to_string(),
                        ),
                        range: item_start..self.prev_end,
                    });
                }
            }

            let ty = self.parse_type_form()?;

            // Check if trailing `?` follows a positional type
            if label.is_none() && matches!(self.peek(), Token::Question) {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("optional positional members are not permitted in tuple types".to_string()),
                    range: item_start..self.cur_start() + 1,
                });
            }

            let item_range = (item_start..self.prev_end).into();
            items.push(TypeCallableItem::Parameter(TypeCallableParameter {
                label,
                ty,
                optional: false,
                rest,
                range: item_range,
            }));

            if self.eat(&Token::Comma) {
                if matches!(self.peek(), Token::RParen) {
                    trailing_comma = true;
                    break;
                }
            } else {
                break;
            }
        }
        self.expect(&Token::RParen, &["\")\""])?;

        if self.eat(&Token::Arrow) {
            let result = if allow_union_return {
                self.parse_type_after_arrow()?
            } else {
                self.skip_newlines();
                self.parse_callable_type_no_union()?
            };
            let range = (start..self.prev_end).into();
            for item in &items {
                if matches!(item, TypeCallableItem::Remainder(_)) {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("structural remainder is not permitted in callable parameter list".to_string()),
                        range: item.range().start..item.range().end,
                    });
                }
            }
            Ok(TypeAnnotation {
                expr: TypeAnnotationExpr::Callable {
                    parameters: items,
                    result: Box::new(result),
                    range,
                },
                range,
            })
        } else {
            let range = (start..self.prev_end).into();
            if items
                .iter()
                .any(|item| matches!(item, TypeCallableItem::Parameter(parameter) if parameter.rest))
            {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("rest parameter '...' only permitted in callable parameter list".to_string()),
                    range: start..self.prev_end,
                });
            }
            if items.len() == 1
                && !trailing_comma
                && matches!(&items[0], TypeCallableItem::Parameter(parameter) if parameter.label.is_none() && !parameter.optional)
            {
                let TypeCallableItem::Parameter(parameter) = items.remove(0) else {
                    unreachable!()
                };
                Ok(parameter.ty)
            } else {
                let mut seen_labeled = false;
                let mut seen_pos_rem = false;
                let mut seen_lab_rem = false;
                let mut seen_complete_rem = false;

                for item in &items {
                    match item {
                        TypeCallableItem::Parameter(p) => {
                            if p.label.is_some() {
                                seen_labeled = true;
                                if seen_lab_rem || seen_complete_rem {
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::Message("labeled tuple elements must precede labeled remainder".to_string()),
                                        range: p.range.start..p.range.end,
                                    });
                                }
                            } else {
                                if seen_labeled {
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::Message("positional tuple elements must precede labeled elements".to_string()),
                                        range: p.range.start..p.range.end,
                                    });
                                }
                                if seen_pos_rem || seen_complete_rem {
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::Message("positional tuple elements must precede positional remainder".to_string()),
                                        range: p.range.start..p.range.end,
                                    });
                                }
                            }
                        }
                        TypeCallableItem::Expansion(e) => {
                            if e.mode == ExpansionMode::Labeled && (seen_lab_rem || seen_complete_rem) {
                                return Err(SyntaxError {
                                    kind: SyntaxErrorKind::Message("labeled expansion must precede labeled remainder".to_string()),
                                    range: e.range.start..e.range.end,
                                });
                            }
                        }
                        TypeCallableItem::Remainder(r) => match r.mode {
                            RemainderLaneMode::Positional => {
                                if seen_labeled {
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::Message("positional remainder must precede labeled lane".to_string()),
                                        range: r.range.start..r.range.end,
                                    });
                                }
                                if seen_pos_rem || seen_complete_rem {
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::Message("duplicate positional remainder in tuple type".to_string()),
                                        range: r.range.start..r.range.end,
                                    });
                                }
                                seen_pos_rem = true;
                            }
                            RemainderLaneMode::Labeled => {
                                if seen_lab_rem || seen_complete_rem {
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::Message("duplicate labeled remainder in tuple type".to_string()),
                                        range: r.range.start..r.range.end,
                                    });
                                }
                                seen_lab_rem = true;
                                seen_labeled = true;
                            }
                            RemainderLaneMode::Complete => {
                                if seen_pos_rem || seen_lab_rem || seen_complete_rem {
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::Message("duplicate remainder in tuple type".to_string()),
                                        range: r.range.start..r.range.end,
                                    });
                                }
                                seen_complete_rem = true;
                                seen_pos_rem = true;
                                seen_lab_rem = true;
                                seen_labeled = true;
                            }
                        },
                    }
                }

                let elements = items
                    .into_iter()
                    .map(|item| match item {
                        TypeCallableItem::Parameter(parameter) => TypeTupleItem::Element(TypeTupleElement {
                            label: parameter.label,
                            ty: parameter.ty,
                            range: parameter.range,
                        }),
                        TypeCallableItem::Expansion(expansion) => TypeTupleItem::Expansion(expansion),
                        TypeCallableItem::Remainder(remainder) => TypeTupleItem::Remainder(remainder),
                    })
                    .collect();
                Ok(TypeAnnotation {
                    expr: TypeAnnotationExpr::Tuple { elements, range },
                    range,
                })
            }
        }
    }

    fn is_value_generic_argument_ahead(&self) -> bool {
        match self.peek() {
            Token::True | Token::False | Token::If | Token::Match | Token::Not => true,
            Token::Int { .. } | Token::Float(..) | Token::String(..) | Token::Char(..) | Token::Hash | Token::QuotedSymbol(..) => true,
            Token::Minus => {
                if let Some(next) = self.tokens.get(self.pos + 1) {
                    matches!(next.token, Token::Int { .. } | Token::Float(..))
                } else {
                    false
                }
            }
            // Rule 1: `A::B::...::Z(` — qualified static data constructor call,
            // or `ident <arith-op> ...` — computed value expression such as `N + 1`.
            Token::Identifier(_) => {
                if self
                    .tokens
                    .get(self.pos + 1)
                    .is_some_and(|t| matches!(t.token, Token::Plus | Token::Minus | Token::Slash | Token::SlashTilde | Token::Percent))
                {
                    return true;
                }
                let mut offset = 1;
                let mut has_path = false;
                while let Some(tok) = self.tokens.get(self.pos + offset) {
                    if tok.token == Token::ColonColon {
                        offset += 1;
                        if let Some(next) = self.tokens.get(self.pos + offset) {
                            if matches!(next.token, Token::Identifier(_)) {
                                offset += 1;
                                has_path = true;
                                continue;
                            }
                        }
                        return false;
                    }
                    break;
                }
                // Only accept if there is a qualified path followed by `(`
                has_path && self.tokens.get(self.pos + offset).is_some_and(|t| t.token == Token::LParen)
            }
            // Rule 3: `(` followed by a literal, unary `-`, or arithmetic value expression
            Token::LParen => {
                if let Some(next) = self.tokens.get(self.pos + 1) {
                    matches!(
                        next.token,
                        Token::Int { .. }
                            | Token::Float(..)
                            | Token::String(..)
                            | Token::Char(..)
                            | Token::True
                            | Token::False
                            | Token::Hash
                            | Token::QuotedSymbol(..)
                            | Token::Not
                            | Token::If
                            | Token::Match
                    ) || (next.token == Token::Minus
                        && self
                            .tokens
                            .get(self.pos + 2)
                            .is_some_and(|t| matches!(t.token, Token::Int { .. } | Token::Float(..))))
                        || (matches!(next.token, Token::Identifier(_))
                            && self
                                .tokens
                                .get(self.pos + 2)
                                .is_some_and(|t| matches!(t.token, Token::Plus | Token::Minus | Token::Slash | Token::SlashTilde | Token::Percent)))
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    fn parse_generic_value_argument(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        let mut left = self.parse_binary(6)?;
        loop {
            let op = match self.peek() {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Subtract,
                _ => break,
            };
            let op_start = self.cur_start();
            self.bump();
            let op_range = Some((op_start..self.prev_end).into());
            self.skip_newlines();
            let right = self.parse_binary(6)?;
            let range = (start..self.prev_end).into();
            left = Expr::Binary(Box::new(BinaryExpr {
                op,
                op_range,
                left,
                right,
                range,
            }));
        }
        Ok(left)
    }

    pub fn parse_generic_argument(&mut self) -> ParserResult<GenericArgumentSyntax> {
        let is_asterisk_token = matches!(self.peek(), Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk);
        if is_asterisk_token && matches!(self.peek_next(), Token::Colon) {
            let start = self.cur_start();
            let mode = match self.peek() {
                Token::Asterisk => ExpansionMode::Positional,
                Token::DoubleAsterisk => ExpansionMode::Labeled,
                Token::TripleAsterisk => ExpansionMode::Complete,
                _ => unreachable!(),
            };
            self.bump(); // '*' / '**' / '***'
            self.bump(); // ':'
            self.skip_newlines();
            let rem_start = self.cur_start();
            let remainder = if self.eat(&Token::DotDotDot) {
                AnonymousRemainderSyntax::Unconstrained((rem_start..self.prev_end).into())
            } else {
                let constraint = self.parse_type_form()?;
                AnonymousRemainderSyntax::Typed {
                    constraint: Box::new(constraint),
                    range: (rem_start..self.prev_end).into(),
                }
            };
            let range = (start..self.prev_end).into();
            Ok(GenericArgumentSyntax::Remainder(TypePackRemainderSyntax { mode, remainder, range }))
        } else if let Some(mode) = self.expansion_mode_at_cursor() {
            let operator_start = self.cur_start();
            let operator_range = (operator_start..self.tokens[self.pos].end).into();
            self.bump();
            let operand = self.parse_type_form()?;
            let range = (operator_start..self.prev_end).into();
            Ok(GenericArgumentSyntax::Expansion(TypePackExpansionSyntax {
                mode,
                operator_range,
                operand,
                range,
            }))
        } else if matches!(self.peek(), Token::Identifier(_)) && matches!(self.peek_next(), Token::Colon) {
            let label_start = self.cur_start();
            let label = self.expect_identifier(&["pack entry label"])?;
            let label_range = (label_start..self.prev_end).into();
            self.bump(); // ':'
            self.skip_newlines();
            let ty = self.parse_type_form()?;
            Ok(GenericArgumentSyntax::Labeled { label, label_range, ty })
        } else if matches!(self.peek(), Token::Underscore) {
            let start = self.cur_start();
            self.bump();
            let range = (start..self.prev_end).into();
            Ok(GenericArgumentSyntax::InferenceHole { range })
        } else if self.is_value_generic_argument_ahead() {
            let expr = self.parse_generic_value_argument()?;
            Ok(GenericArgumentSyntax::Value(Box::new(expr)))
        } else {
            Ok(GenericArgumentSyntax::Single(self.parse_type_form()?))
        }
    }

    fn parse_postfix_type_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation> {
        let mut atom = self.parse_type_atom_impl(allow_union_return)?;
        loop {
            if matches!(self.peek(), Token::Less | Token::ShiftLeft) {
                let start = atom.range.start;
                self.eat_less();
                self.skip_newlines();
                let mut arguments = Vec::new();
                while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
                    arguments.push(self.parse_generic_argument()?);
                    if self.eat(&Token::Comma) {
                        self.skip_newlines();
                    } else {
                        break;
                    }
                }
                self.skip_newlines();
                self.expect_greater()?;
                let range = (start..self.prev_end).into();
                atom = TypeAnnotation {
                    expr: TypeAnnotationExpr::Application {
                        origin: Box::new(atom),
                        arguments,
                        range,
                    },
                    range,
                };
            } else if self.eat(&Token::LBracket) {
                let start = atom.range.start;
                let subscript_start = self.tokens[self.pos - 1].start;
                self.skip_newlines();
                let mut arguments = Vec::new();
                while !matches!(self.peek(), Token::RBracket | Token::Eof) {
                    arguments.push(self.parse_type_member_argument()?);
                    if self.eat(&Token::Comma) {
                        self.skip_newlines();
                    } else {
                        break;
                    }
                }
                self.expect(&Token::RBracket, &["\"]\""])?;
                let selector_range = (subscript_start..self.prev_end).into();
                let range = (start..self.prev_end).into();
                atom = TypeAnnotation {
                    expr: TypeAnnotationExpr::TypeMemberProjection {
                        subject: Box::new(atom),
                        selector: TypeMemberSelectorSyntax::Subscript { range: selector_range },
                        arguments,
                        range,
                    },
                    range,
                };
            } else if self.eat(&Token::ColonColon) {
                let start = atom.range.start;
                let v_start = self.cur_start();
                let variant_name = self.expect_identifier(&["variant name"])?;
                let variant_name_range = (v_start..self.prev_end).into();

                if matches!(atom.expr, TypeAnnotationExpr::SelfType { .. }) {
                    let range = (start..self.prev_end).into();
                    atom = TypeAnnotation {
                        expr: TypeAnnotationExpr::AssociatedTypeProjection {
                            subject: Box::new(atom),
                            name: variant_name,
                            name_range: variant_name_range,
                            range,
                        },
                        range,
                    };
                    continue;
                }

                if matches!(self.peek(), Token::Less | Token::ShiftLeft) {
                    self.eat_less();
                    self.skip_newlines();
                    let mut arguments = Vec::new();
                    while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
                        arguments.push(self.parse_type_member_argument()?);
                        if self.eat(&Token::Comma) {
                            self.skip_newlines();
                        } else {
                            break;
                        }
                    }
                    self.skip_newlines();
                    self.expect_greater()?;

                    if matches!(self.peek(), Token::LParen) {
                        let p_start = self.cur_start();
                        self.bump(); // '('
                        self.skip_newlines();
                        let mut parameters = Vec::new();
                        if !matches!(self.peek(), Token::RParen) {
                            loop {
                                self.skip_newlines();
                                let param_start = self.cur_start();
                                if self.eat(&Token::Underscore) {
                                    let range = (param_start..self.prev_end).into();
                                    parameters.push(ExactCaseParameterSyntax {
                                        label: None,
                                        label_range: None,
                                        range,
                                    });
                                } else if matches!(self.peek(), Token::Identifier(_)) {
                                    let label_start = self.cur_start();
                                    let label_name = self.expect_identifier(&["parameter label or placeholder"])?;
                                    let label_range = (label_start..self.prev_end).into();
                                    if self.eat(&Token::Colon) {
                                        self.skip_newlines();
                                        self.eat(&Token::Underscore); // eat optional '_' after label:
                                        let range = (param_start..self.prev_end).into();
                                        parameters.push(ExactCaseParameterSyntax {
                                            label: Some(label_name),
                                            label_range: Some(label_range),
                                            range,
                                        });
                                    } else {
                                        let range = (param_start..self.prev_end).into();
                                        parameters.push(ExactCaseParameterSyntax {
                                            label: Some(label_name),
                                            label_range: Some(label_range),
                                            range,
                                        });
                                    }
                                } else {
                                    break;
                                }
                                if self.eat(&Token::Comma) {
                                    self.skip_newlines();
                                } else {
                                    break;
                                }
                            }
                        }
                        self.expect(&Token::RParen, &["\")\""])?;
                        let p_range = (p_start..self.prev_end).into();
                        let payload_shape = Some(ExactCasePayloadSyntax { parameters, range: p_range });
                        let range = (start..self.prev_end).into();

                        let generic_arguments = arguments
                            .into_iter()
                            .map(|arg| match arg {
                                TypeMemberArgumentSyntax::TypeForm(t) => t,
                                TypeMemberArgumentSyntax::Name { name, range } => TypeAnnotation {
                                    expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
                                        root: name,
                                        root_range: range,
                                        members: Vec::new(),
                                        range,
                                    }),
                                    range,
                                },
                                TypeMemberArgumentSyntax::IntLiteral { value, range } => TypeAnnotation {
                                    expr: TypeAnnotationExpr::Invalid {
                                        message: format!("unexpected integer literal `{}` in enum generic arguments", value),
                                        range,
                                    },
                                    range,
                                },
                                TypeMemberArgumentSyntax::Selector { range, .. } => TypeAnnotation {
                                    expr: TypeAnnotationExpr::Invalid {
                                        message: "unexpected selector in enum generic arguments".to_string(),
                                        range,
                                    },
                                    range,
                                },
                            })
                            .collect();

                        atom = TypeAnnotation {
                            expr: TypeAnnotationExpr::ExactEnumCase {
                                enum_target: Box::new(atom),
                                variant_name,
                                variant_name_range,
                                generic_arguments,
                                payload_shape,
                                range,
                            },
                            range,
                        };
                    } else {
                        let range = (start..self.prev_end).into();
                        atom = TypeAnnotation {
                            expr: TypeAnnotationExpr::TypeMemberProjection {
                                subject: Box::new(atom),
                                selector: TypeMemberSelectorSyntax::Named {
                                    name: variant_name,
                                    range: variant_name_range,
                                },
                                arguments,
                                range,
                            },
                            range,
                        };
                    }
                } else if matches!(self.peek(), Token::LParen) {
                    let p_start = self.cur_start();
                    self.bump(); // '('
                    self.skip_newlines();
                    let mut parameters = Vec::new();
                    if !matches!(self.peek(), Token::RParen) {
                        loop {
                            self.skip_newlines();
                            let param_start = self.cur_start();
                            if self.eat(&Token::Underscore) {
                                let range = (param_start..self.prev_end).into();
                                parameters.push(ExactCaseParameterSyntax {
                                    label: None,
                                    label_range: None,
                                    range,
                                });
                            } else if matches!(self.peek(), Token::Identifier(_)) {
                                let label_start = self.cur_start();
                                let label_name = self.expect_identifier(&["parameter label or placeholder"])?;
                                let label_range = (label_start..self.prev_end).into();
                                if self.eat(&Token::Colon) {
                                    self.skip_newlines();
                                    self.eat(&Token::Underscore); // eat optional '_' after label:
                                    let range = (param_start..self.prev_end).into();
                                    parameters.push(ExactCaseParameterSyntax {
                                        label: Some(label_name),
                                        label_range: Some(label_range),
                                        range,
                                    });
                                } else {
                                    let range = (param_start..self.prev_end).into();
                                    parameters.push(ExactCaseParameterSyntax {
                                        label: Some(label_name),
                                        label_range: Some(label_range),
                                        range,
                                    });
                                }
                            } else {
                                break;
                            }
                            if self.eat(&Token::Comma) {
                                self.skip_newlines();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(&Token::RParen, &["\")\""])?;
                    let p_range = (p_start..self.prev_end).into();
                    let payload_shape = Some(ExactCasePayloadSyntax { parameters, range: p_range });
                    let range = (start..self.prev_end).into();
                    atom = TypeAnnotation {
                        expr: TypeAnnotationExpr::ExactEnumCase {
                            enum_target: Box::new(atom),
                            variant_name,
                            variant_name_range,
                            generic_arguments: Vec::new(),
                            payload_shape,
                            range,
                        },
                        range,
                    };
                } else {
                    let range = (start..self.prev_end).into();
                    // If atom is a structural/compound form (Tuple, Record, Unit, Callable, Union, TypeLambda, TypeMemberProjection),
                    // treat it as TypeMemberProjection directly. Otherwise use ExactEnumCase with empty generic_arguments
                    // and None payload_shape for backward compatibility with existing nominal/enum resolution.
                    match &atom.expr {
                        TypeAnnotationExpr::Tuple { .. }
                        | TypeAnnotationExpr::Record { .. }
                        | TypeAnnotationExpr::Unit { .. }
                        | TypeAnnotationExpr::Callable { .. }
                        | TypeAnnotationExpr::Union { .. }
                        | TypeAnnotationExpr::TypeLambda { .. }
                        | TypeAnnotationExpr::Protocol { .. }
                        | TypeAnnotationExpr::TypeMemberProjection { .. } => {
                            atom = TypeAnnotation {
                                expr: TypeAnnotationExpr::TypeMemberProjection {
                                    subject: Box::new(atom),
                                    selector: TypeMemberSelectorSyntax::Named {
                                        name: variant_name,
                                        range: variant_name_range,
                                    },
                                    arguments: Vec::new(),
                                    range,
                                },
                                range,
                            };
                        }
                        _ => {
                            atom = TypeAnnotation {
                                expr: TypeAnnotationExpr::ExactEnumCase {
                                    enum_target: Box::new(atom),
                                    variant_name,
                                    variant_name_range,
                                    generic_arguments: Vec::new(),
                                    payload_shape: None,
                                    range,
                                },
                                range,
                            };
                        }
                    }
                }
            } else {
                break;
            }
        }
        Ok(atom)
    }

    fn parse_type_member_argument(&mut self) -> ParserResult<TypeMemberArgumentSyntax> {
        self.skip_newlines();
        let start = self.cur_start();
        if matches!(self.peek(), Token::Hash) {
            let selector = self.parse_selector_spec_after_hash()?;
            return Ok(TypeMemberArgumentSyntax::Selector {
                selector,
                range: (start..self.prev_end).into(),
            });
        }
        if self.eat(&Token::Minus) {
            if let Token::Int { digits, radix } = self.peek() {
                let parsed = i64::from_str_radix(digits, *radix);
                self.bump();
                let value = parsed.map_err(|e| SyntaxError {
                    kind: SyntaxErrorKind::Message(format!("invalid integer literal: {}", e)),
                    range: start..self.prev_end,
                })?;
                let range = (start..self.prev_end).into();
                return Ok(TypeMemberArgumentSyntax::IntLiteral { value: -value, range });
            } else {
                return Err(self.error_here(vec!["integer literal after '-'".to_string()]));
            }
        }
        if let Token::Int { digits, radix } = self.peek() {
            let parsed = i64::from_str_radix(digits, *radix);
            self.bump();
            let value = parsed.map_err(|e| SyntaxError {
                kind: SyntaxErrorKind::Message(format!("invalid integer literal: {}", e)),
                range: start..self.prev_end,
            })?;
            let range = (start..self.prev_end).into();
            return Ok(TypeMemberArgumentSyntax::IntLiteral { value, range });
        }

        if self.eat(&Token::Colon) {
            let start = self.tokens[self.pos - 1].start;
            let name = self.expect_identifier(&["name literal"])?;
            return Ok(TypeMemberArgumentSyntax::Name {
                name,
                range: (start..self.prev_end).into(),
            });
        }

        let ty = self.parse_type_form()?;
        Ok(TypeMemberArgumentSyntax::TypeForm(ty))
    }

    /// Parses a structural record type `{ ... }`.
    fn parse_record_key_syntax(&mut self) -> ParserResult<RecordKeySyntax> {
        let start = self.cur_start();
        if self.eat(&Token::LBracket) {
            self.skip_newlines();
            let expr = self.parse_expr()?;
            self.expect(&Token::RBracket, &["]"])?;
            Ok(RecordKeySyntax::Computed {
                expr: Box::new(expr),
                range: (start..self.prev_end).into(),
            })
        } else if let Token::Identifier(name) = self.peek().clone() {
            self.bump();
            Ok(RecordKeySyntax::Symbol {
                name,
                range: (start..self.prev_end).into(),
            })
        } else if let Token::QuotedSymbol(name) = self.peek().clone() {
            self.bump();
            Ok(RecordKeySyntax::Symbol {
                name,
                range: (start..self.prev_end).into(),
            })
        } else if matches!(self.peek(), Token::Hash) {
            // parse_hash_symbol consumes '#' itself and checks adjacency.
            let sym = self.parse_hash_symbol()?;
            let name = exact_product_label_text(&sym, (start..self.prev_end).into())?;
            Ok(RecordKeySyntax::Symbol {
                name,
                range: (start..self.prev_end).into(),
            })
        } else {
            Err(self.error_here(strs(&["field name", "\"[\""])))
        }
    }

    pub fn parse_record_type(&mut self) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        self.expect(&Token::LBrace, &["\"{\""])?;
        let mut fields = Vec::new();
        let mut tail = None;

        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            self.skip_newlines();
            if matches!(self.peek(), Token::Pipe) {
                return Err(self.error_message_here("record row tails use `**R`; replace the old `| R` spelling"));
            }
            if self.eat(&Token::DotDotDot) {
                let tail_range = (self.tokens[self.pos - 1].start..self.prev_end).into();
                if tail.is_some() {
                    return Err(self.error_message_here("duplicate record remainder or row tail"));
                }
                tail = Some(RecordRowTailSyntax::Anonymous(AnonymousRecordRemainderSyntax::Unconstrained(tail_range)));
                self.skip_newlines();
                self.eat(&Token::Comma);
                self.skip_newlines();
                if !matches!(self.peek(), Token::RBrace) {
                    return Err(self.error_message_here("record remainder must be the last entry in record type"));
                }
                break;
            }
            if matches!(self.peek(), Token::DoubleAsterisk) {
                let tail_start = self.cur_start();
                self.bump(); // '**'
                if tail.is_some() {
                    return Err(self.error_message_here("duplicate record remainder or row tail"));
                }
                if self.eat(&Token::Colon) {
                    self.skip_newlines();
                    let rem = if self.eat(&Token::DotDotDot) {
                        AnonymousRecordRemainderSyntax::Unconstrained((tail_start..self.prev_end).into())
                    } else {
                        let constraint = self.parse_type_form()?;
                        AnonymousRecordRemainderSyntax::TypedValue {
                            value_type: Box::new(constraint),
                            range: (tail_start..self.prev_end).into(),
                        }
                    };
                    tail = Some(RecordRowTailSyntax::Anonymous(rem));
                } else if self.eat(&Token::LBracket) {
                    self.skip_newlines();
                    let key_type = self.parse_type_form()?;
                    self.expect(&Token::RBracket, &["]"])?;
                    self.skip_newlines();
                    self.expect(&Token::Colon, &["\":\""])?;
                    self.skip_newlines();
                    let rem = if self.eat(&Token::DotDotDot) {
                        AnonymousRecordRemainderSyntax::TypedKey {
                            key_type: Box::new(key_type),
                            range: (tail_start..self.prev_end).into(),
                        }
                    } else {
                        let value_type = self.parse_type_form()?;
                        AnonymousRecordRemainderSyntax::Typed {
                            key_type: Box::new(key_type),
                            value_type: Box::new(value_type),
                            range: (tail_start..self.prev_end).into(),
                        }
                    };
                    tail = Some(RecordRowTailSyntax::Anonymous(rem));
                } else {
                    let tail_name = self.expect_identifier(&["record row tail name"])?;
                    tail = Some(RecordRowTailSyntax::Captured(RecordRowTail {
                        name: tail_name,
                        range: (tail_start..self.prev_end).into(),
                    }));
                }
                self.skip_newlines();
                self.eat(&Token::Comma);
                self.skip_newlines();
                if !matches!(self.peek(), Token::RBrace) {
                    return Err(self.error_message_here("record row tail or remainder must be the last entry in record type"));
                }
                break;
            }

            let field_start = self.cur_start();
            let key = self.parse_record_key_syntax()?;
            self.skip_newlines();
            let optional = self.eat(&Token::Question);
            self.skip_newlines();
            self.expect(&Token::Colon, &["\":\""])?;
            self.skip_newlines();
            let ty = self.parse_type_form()?;
            let field_range = (field_start..self.prev_end).into();
            fields.push(RecordTypeField {
                key,
                ty,
                optional,
                range: field_range,
            });

            self.skip_newlines();
            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.skip_newlines();
        if matches!(self.peek(), Token::Pipe) {
            return Err(self.error_message_here("record row tails use `**R`; replace the old `| R` spelling"));
        }
        self.expect(&Token::RBrace, &["\"}\""])?;
        let range = (start..self.prev_end).into();
        Ok(TypeAnnotation {
            expr: TypeAnnotationExpr::Record { fields, tail, range },
            range,
        })
    }

    /// Parses a kind expression (Spec 04 §3.3): `Type`, `RecordFields`, `TypePack`, `LabeledTypePack`, `CompleteTypePack`, `Kind -> Kind`, `(Kind)`.
    pub fn parse_classifier_expression(&mut self) -> ParserResult<ClassifierSyntax> {
        let start = self.cur_start();
        if matches!(self.peek(), Token::LParen)
            && !self.kind_static_domain_form_ahead()
            && (self.arrow_follows_matching_paren() || !self.tuple_type_form_ahead())
        {
            if self.arrow_follows_matching_paren() {
                self.bump(); // '('
                let mut parameters = Vec::new();
                loop {
                    self.skip_newlines();
                    if matches!(self.peek(), Token::RParen) {
                        break;
                    }
                    let parameter_start = self.cur_start();
                    let mode = match self.peek() {
                        Token::Asterisk => Some(ExpansionMode::Positional),
                        Token::DoubleAsterisk => Some(ExpansionMode::Labeled),
                        Token::TripleAsterisk => Some(ExpansionMode::Complete),
                        _ => None,
                    };
                    if mode.is_some() {
                        self.bump();
                    }
                    let classifier = self.parse_classifier_expression()?;
                    parameters.push(ClassifierParameterSyntax {
                        mode,
                        classifier,
                        range: (parameter_start..self.prev_end).into(),
                    });
                    self.skip_newlines();
                    if !self.eat(&Token::Comma) {
                        break;
                    }
                }
                self.skip_newlines();
                self.expect(&Token::RParen, &["\")\""])?;
                self.expect(&Token::Arrow, &["\"->\""])?;
                self.skip_newlines();
                let result = self.parse_classifier_expression()?;
                return Ok(ClassifierSyntax::Arrow {
                    parameters,
                    result: Box::new(result),
                    range: (start..self.prev_end).into(),
                });
            }
            self.bump(); // '('
            let inner = self.parse_classifier_expression()?;
            self.expect(&Token::RParen, &["\")\""])?;
            return Ok(ClassifierSyntax::Grouped {
                inner: Box::new(inner),
                range: (start..self.prev_end).into(),
            });
        }

        if !matches!(self.peek(), Token::Identifier(_) | Token::LParen | Token::LBrace) {
            let err = self.error_here(vec!["classifier".to_string()]);
            self.bump();
            return Ok(ClassifierSyntax::Invalid {
                message: format!("{:?}", err.kind),
                range: (start..self.prev_end).into(),
            });
        }
        let form = self.parse_type_form()?;
        let atom = ClassifierSyntax::from_form(&form);
        if self.eat(&Token::Arrow) {
            self.skip_newlines();
            let result = self.parse_classifier_expression()?;
            let range: SourceRange = (start..self.prev_end).into();
            let parameter_range = atom.range();
            Ok(ClassifierSyntax::Arrow {
                parameters: vec![ClassifierParameterSyntax {
                    mode: None,
                    classifier: atom,
                    range: parameter_range,
                }],
                result: Box::new(result),
                range,
            })
        } else {
            Ok(atom)
        }
    }

    /// Reports whether the parenthesis at the cursor closes immediately before `->`.
    fn arrow_follows_matching_paren(&self) -> bool {
        let mut depth = 0usize;
        for (offset, lexeme) in self.tokens.iter().enumerate().skip(self.pos) {
            match &lexeme.token {
                Token::LParen => depth += 1,
                Token::RParen => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return self.tokens[offset + 1..]
                            .iter()
                            .find(|next| !matches!(next.token, Token::Newline))
                            .is_some_and(|next| matches!(next.token, Token::Arrow));
                    }
                }
                Token::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// Distinguishes a parenthesized type-form owner such as `(Int, R)::State`
    /// from a parenthesized kind such as `(Type) -> Type`.
    fn kind_static_domain_form_ahead(&self) -> bool {
        let mut depth = 0usize;
        for (offset, lexeme) in self.tokens.iter().enumerate().skip(self.pos) {
            match &lexeme.token {
                Token::LParen => depth += 1,
                Token::RParen => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return self.tokens.get(offset + 1).is_some_and(|next| matches!(next.token, Token::ColonColon));
                    }
                }
                Token::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// Reports whether the parenthesis at the cursor encloses a Tuple type
    /// such as `(Int, Int)`, `(Int,)` or `()`, which is a type form and not a
    /// grouped classifier.
    fn tuple_type_form_ahead(&self) -> bool {
        // A single remainder such as (*: Type) needs no trailing comma.
        let mut inner = self.tokens[self.pos + 1..]
            .iter()
            .map(|lexeme| &lexeme.token)
            .filter(|token| !matches!(token, Token::Newline));
        if matches!(inner.next(), Some(Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk)) && matches!(inner.next(), Some(Token::Colon)) {
            return true;
        }
        let mut depth = 0usize;
        let mut saw_comma = false;
        let mut empty = true;
        for (offset, lexeme) in self.tokens.iter().enumerate().skip(self.pos) {
            match &lexeme.token {
                Token::LParen => {
                    if depth > 0 {
                        empty = false;
                    }
                    depth += 1;
                }
                Token::RParen => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return saw_comma || (empty && offset > self.pos);
                    }
                    empty = false;
                }
                Token::Comma if depth == 1 => {
                    saw_comma = true;
                    empty = false;
                }
                Token::Newline => {}
                Token::Eof => return false,
                _ => empty = false,
            }
        }
        false
    }

    /// Parses optional generic parameters after a declaration name.
    ///
    /// A newline before `<` is formatting only when the following token proves
    /// that the declaration continues with its generic binder. Otherwise the
    /// newline remains available to terminate an otherwise complete member.
    fn parse_optional_generic_parameters(&mut self, context: GenericBinderContext) -> ParserResult<Vec<GenericParameterSyntax>> {
        self.skip_newlines_if_followed_by(&Token::Less);
        let parameters = if matches!(self.peek(), Token::Less) {
            self.parse_generic_parameters(context)?
        } else {
            Vec::new()
        };

        if context == GenericBinderContext::Callable {
            // Callable headers may continue with a setter marker, parameter
            // list, return type, where clause, or body. Each token proves that
            // a newline here belongs to this member rather than terminating
            // it, so keep the decision centralized with generic parsing.
            for expected in [Token::Equal, Token::LParen, Token::Arrow, Token::Where, Token::LBrace] {
                self.skip_newlines_if_followed_by(&expected);
            }
        }

        Ok(parameters)
    }

    /// Parses generic parameter binders with contextual variance checks (Spec 04 §6).
    pub fn parse_generic_parameters(&mut self, context: GenericBinderContext) -> ParserResult<Vec<GenericParameterSyntax>> {
        self.expect(&Token::Less, &["\"<\""])?;
        self.skip_newlines();
        let mut params = Vec::new();
        while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
            let param_start = self.cur_start();
            let variance = if self.eat(&Token::Plus) {
                if context != GenericBinderContext::NominalDeclaration {
                    self.errors.push(SyntaxError {
                        kind: SyntaxErrorKind::Message("variance marker '+' only permitted on nominal declaration parameters".to_string()),
                        range: param_start..self.prev_end,
                    });
                }
                VarianceSyntax::Covariant
            } else if self.eat(&Token::Minus) {
                if context != GenericBinderContext::NominalDeclaration {
                    self.errors.push(SyntaxError {
                        kind: SyntaxErrorKind::Message("variance marker '-' only permitted on nominal declaration parameters".to_string()),
                        range: param_start..self.prev_end,
                    });
                }
                VarianceSyntax::Contravariant
            } else {
                VarianceSyntax::Invariant
            };

            let mode_start = self.cur_start();
            let mode = self.expansion_mode_at_cursor();
            let mode_range = mode.map(|_| {
                let range = (mode_start..self.tokens[self.pos].end).into();
                self.bump();
                range
            });

            if matches!(self.peek(), Token::Underscore) {
                let u_start = self.cur_start();
                self.bump();
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("placeholder generic syntax 'F<_>' is rejected; declare explicit kind like 'F: Type -> Type'".to_string()),
                    range: u_start..self.prev_end,
                });
            }

            let name_start = self.cur_start();
            let name = self.expect_identifier(&["type parameter name"])?;
            let name_range = (name_start..self.prev_end).into();

            let mut bounds = Vec::new();
            let kind = if self.eat(&Token::ColonColon) {
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("legacy kind ascription '::' is deprecated; use ':' for kind annotations".to_string()),
                    range: param_start..self.prev_end,
                });
                Some(self.parse_classifier_expression()?)
            } else if self.eat(&Token::Colon) {
                Some(self.parse_classifier_expression()?)
            } else if self.eat(&Token::Subtype) {
                let upper = self.parse_type_form()?;
                let range = (name_start..self.prev_end).into();
                bounds.push(GenericParameterBoundSyntax::Subtype { upper, range });
                None
            } else if self.eat(&Token::Conforms) {
                let mut requirements = vec![self.parse_trait_requirement()?];
                while self.eat(&Token::Plus) {
                    self.skip_newlines();
                    requirements.push(self.parse_trait_requirement()?);
                }
                let range = (name_start..self.prev_end).into();
                bounds.push(GenericParameterBoundSyntax::Conforms { bounds: requirements, range });
                None
            } else {
                None
            };

            let range = (param_start..self.prev_end).into();
            params.push(GenericParameterSyntax {
                mode,
                mode_range,
                variance,
                name,
                name_range,
                kind,
                bounds,
                range,
            });

            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.skip_newlines();
        self.expect_greater()?;
        Ok(params)
    }

    /// Parses a static domain annotation carrier (`: Type`, `: Int`, `: (Type) -> Type`) as a classifier.
    pub fn parse_static_domain(&mut self) -> ParserResult<ClassifierSyntax> {
        self.parse_classifier_expression()
    }

    /// Parses optional static parameters for a static definition: `<N: Int, T: Type>`.
    fn parse_optional_static_parameters(&mut self) -> ParserResult<Vec<StaticParameterSyntax>> {
        self.skip_newlines_if_followed_by(&Token::Less);
        if matches!(self.peek(), Token::Less) {
            self.parse_static_parameters()
        } else {
            Ok(Vec::new())
        }
    }

    /// Parses static parameters with expansion mode, variance, and optional domain.
    pub fn parse_static_parameters(&mut self) -> ParserResult<Vec<StaticParameterSyntax>> {
        self.expect(&Token::Less, &["\"<\""])?;
        self.skip_newlines();
        let mut params = Vec::new();
        while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
            let param_start = self.cur_start();
            let variance = if self.eat(&Token::Plus) {
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("variance marker '+' only permitted on nominal declaration parameters".to_string()),
                    range: param_start..self.prev_end,
                });
                VarianceSyntax::Covariant
            } else if self.eat(&Token::Minus) {
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("variance marker '-' only permitted on nominal declaration parameters".to_string()),
                    range: param_start..self.prev_end,
                });
                VarianceSyntax::Contravariant
            } else {
                VarianceSyntax::Invariant
            };

            let mode_start = self.cur_start();
            let mode = self.expansion_mode_at_cursor();
            let mode_range = mode.map(|_| {
                let range = (mode_start..self.tokens[self.pos].end).into();
                self.bump();
                range
            });

            if matches!(self.peek(), Token::Underscore) {
                let u_start = self.cur_start();
                self.bump();
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("placeholder generic syntax 'F<_>' is rejected; declare explicit domain like 'F: Type -> Type'".to_string()),
                    range: u_start..self.prev_end,
                });
            }

            let name_start = self.cur_start();
            let name = self.expect_identifier(&["static parameter name"])?;
            let name_range = (name_start..self.prev_end).into();

            let mut bounds = Vec::new();
            let domain = if self.eat(&Token::ColonColon) {
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("legacy domain ascription '::' is deprecated; use ':' for domain annotations".to_string()),
                    range: param_start..self.prev_end,
                });
                Some(self.parse_static_domain()?)
            } else if self.eat(&Token::Colon) {
                Some(self.parse_static_domain()?)
            } else if self.eat(&Token::Subtype) {
                let upper = self.parse_type_form()?;
                let range = (name_start..self.prev_end).into();
                bounds.push(GenericParameterBoundSyntax::Subtype { upper, range });
                None
            } else if self.eat(&Token::Conforms) {
                let mut requirements = vec![self.parse_trait_requirement()?];
                while self.eat(&Token::Plus) {
                    self.skip_newlines();
                    requirements.push(self.parse_trait_requirement()?);
                }
                let range = (name_start..self.prev_end).into();
                bounds.push(GenericParameterBoundSyntax::Conforms { bounds: requirements, range });
                None
            } else {
                None
            };

            let range = (param_start..self.prev_end).into();
            params.push(StaticParameterSyntax {
                mode,
                mode_range,
                variance,
                name,
                name_range,
                domain,
                bounds,
                range,
            });

            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.skip_newlines();
        self.expect_greater()?;
        Ok(params)
    }

    /// Parses an atomic type form (Spec 04 §5.1).
    pub fn parse_type_atom(&mut self) -> ParserResult<TypeAnnotation> {
        self.parse_type_atom_impl(true)
    }

    fn parse_type_atom_impl(&mut self, allow_union_return: bool) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        if self.is_qualified_projection_ahead() {
            return self.parse_qualified_projection();
        }
        if self.is_existential_type_ahead() {
            return self.parse_existential_type();
        }
        if self.is_protocol_type_ahead() {
            return self.parse_protocol_type();
        }
        match self.peek() {
            Token::LParen => self.parse_paren_type_impl(allow_union_return),
            Token::LBrace => self.parse_record_type(),
            Token::Identifier(s) => {
                let name = s.clone();
                let root_start = self.cur_start();
                self.bump();
                let root_range = (root_start..self.prev_end).into();
                let mut members = Vec::new();
                while self.eat(&Token::Dot) {
                    let m_start = self.cur_start();
                    let m_name = self.expect_identifier(&["qualified type name"])?;
                    members.push(PathSegment {
                        name: m_name,
                        range: (m_start..self.prev_end).into(),
                    });
                }
                let range = (start..self.prev_end).into();
                if members.is_empty() {
                    match name.as_str() {
                        "Self" => {
                            return Ok(TypeAnnotation {
                                expr: TypeAnnotationExpr::SelfType { range },
                                range,
                            });
                        }
                        "Unknown" => {
                            self.errors.push(SyntaxError {
                                kind: SyntaxErrorKind::Message("Unknown is an analysis state, not a source type; use Dynamic or omit annotation".to_string()),
                                range: start..self.prev_end,
                            });
                        }
                        _ => {}
                    }
                }
                let sym_ref = StaticSymbolRef {
                    root: name,
                    root_range,
                    members,
                    range,
                };
                Ok(TypeAnnotation {
                    expr: TypeAnnotationExpr::Reference(sym_ref),
                    range,
                })
            }
            _ => {
                let err = self.error_here(vec!["type name".to_string(), "\"(\"".to_string(), "\"{\"".to_string()]);
                self.bump();
                let range = (start..self.prev_end).into();
                Ok(TypeAnnotation {
                    expr: TypeAnnotationExpr::Invalid {
                        message: format!("{:?}", err.kind),
                        range,
                    },
                    range,
                })
            }
        }
    }

    /// Returns whether the cursor is at the contextual `any` keyword of an
    /// existential trait type: `any` immediately followed, on the same line,
    /// by an identifier that starts the trait reference.
    fn is_existential_type_ahead(&self) -> bool {
        matches!(self.peek(), Token::Identifier(name) if name == "any") && matches!(self.tokens.get(self.pos + 1).map(|t| &t.token), Some(Token::Identifier(_)))
    }

    /// Parses `any TraitRef` as a dispatchable existential trait type.
    fn parse_existential_type(&mut self) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        self.bump();
        let trait_ref = self.parse_trait_requirement()?;
        let range = (start..self.prev_end).into();
        Ok(TypeAnnotation {
            expr: TypeAnnotationExpr::Existential {
                trait_ref: Box::new(trait_ref),
                range,
            },
            range,
        })
    }

    /// Parses a qualified associated-type projection: `<Subject as TraitRef>::Item` (LANG005.C6.P2 Task 2).
    pub fn parse_qualified_projection(&mut self) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        if !self.eat_less() {
            return Err(self.error_here(strs(&["\"<\""])));
        }
        self.skip_newlines();
        let subject = self.parse_type_form()?;
        self.skip_newlines();
        self.expect(&Token::As, &["\"as\""])?;
        self.skip_newlines();
        let trait_req = self.parse_trait_requirement()?;
        self.skip_newlines();
        self.expect_greater()?;
        self.skip_newlines();
        self.expect(&Token::ColonColon, &["\"::\""])?;
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["associated type name"])?;
        let name_range = (name_start..self.prev_end).into();
        let range = (start..self.prev_end).into();
        Ok(TypeAnnotation {
            expr: TypeAnnotationExpr::QualifiedAssociatedTypeProjection {
                subject: Box::new(subject),
                trait_ref: Box::new(trait_req),
                name,
                name_range,
                range,
            },
            range,
        })
    }

    /// Parses a single structured trait requirement, e.g. `Iterator<Item = A>` or `Converts<A, B, Error = E>`.
    pub fn parse_trait_requirement(&mut self) -> ParserResult<TraitRequirementSyntax> {
        let start = self.cur_start();
        let mut atom = self.parse_type_atom()?;
        let mut associated_specializations = Vec::new();

        while matches!(self.peek(), Token::Less | Token::ShiftLeft) {
            let app_start = atom.range.start;
            self.eat_less();
            self.skip_newlines();
            let mut arguments = Vec::new();
            let mut seen_named = false;
            let mut seen_names = std::collections::HashSet::new();

            while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
                let is_named = if matches!(self.peek(), Token::Identifier(_)) {
                    let next = self.skip_newlines_at(self.pos + 1);
                    matches!(self.tokens.get(next).map(|t| &t.token), Some(Token::Equal))
                } else {
                    false
                };

                if is_named {
                    seen_named = true;
                    let n_start = self.cur_start();
                    let name = self.expect_identifier(&["associated type name"])?;
                    let name_range = (n_start..self.prev_end).into();
                    self.expect(&Token::Equal, &["\"=\""])?;
                    self.skip_newlines();
                    let val = self.parse_type_form()?;
                    let spec_range: SourceRange = (n_start..self.prev_end).into();

                    if seen_names.contains(&name) {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message(format!("duplicate associated type specialization '{}'", name)),
                            range: spec_range.start..spec_range.end,
                        });
                    } else {
                        seen_names.insert(name.clone());
                    }

                    associated_specializations.push(AssociatedSpecializationSyntax {
                        name,
                        name_range,
                        value: val,
                        range: spec_range,
                    });
                } else {
                    if seen_named {
                        let pos_start = self.cur_start();
                        let val = self.parse_type_form()?;
                        let pos_range: SourceRange = (pos_start..self.prev_end).into();
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("positional type arguments cannot follow associated type specializations".to_string()),
                            range: pos_range.start..pos_range.end,
                        });
                        arguments.push(GenericArgumentSyntax::Single(val));
                    } else {
                        arguments.push(self.parse_generic_argument()?);
                    }
                }

                if self.eat(&Token::Comma) {
                    self.skip_newlines();
                } else {
                    break;
                }
            }
            self.skip_newlines();
            self.expect_greater()?;
            let app_range = (app_start..self.prev_end).into();
            if !arguments.is_empty() {
                atom = TypeAnnotation {
                    expr: TypeAnnotationExpr::Application {
                        origin: Box::new(atom),
                        arguments,
                        range: app_range,
                    },
                    range: app_range,
                };
            }
        }

        let range = (start..self.prev_end).into();
        Ok(TraitRequirementSyntax {
            trait_type: atom,
            associated_specializations,
            range,
        })
    }

    /// Parses a generic `where` clause (Spec 04 §8).
    pub fn parse_where_clause(&mut self) -> ParserResult<WhereClauseSyntax> {
        let start = self.cur_start();
        self.expect(&Token::Where, &["\"where\""])?;
        self.skip_newlines();
        let mut constraints = Vec::new();
        let mut range_end = self.prev_end;
        while !matches!(self.peek(), Token::LBrace | Token::Equal | Token::Newline | Token::Eof) {
            if self.at_top_level_item_boundary() {
                return Err(self.error_here(strs(&["generic constraint"])));
            }
            let c_start = self.cur_start();
            let left = self.parse_type_form()?;
            if self.eat(&Token::Colon) {
                if let TypeAnnotationExpr::Reference(ref sym_ref) = left.expr {
                    if sym_ref.members.is_empty() {
                        let kind = self.parse_classifier_expression()?;
                        let range = (c_start..self.prev_end).into();
                        constraints.push(GenericConstraintSyntax::KindFact {
                            subject: sym_ref.root.clone(),
                            subject_range: sym_ref.root_range,
                            kind,
                            range,
                        });
                    } else {
                        let range = (c_start..self.prev_end).into();
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("kind fact subject must be a bare type parameter name".to_string()),
                            range: c_start..self.prev_end,
                        });
                        constraints.push(GenericConstraintSyntax::Invalid {
                            message: "invalid kind fact subject".to_string(),
                            range,
                        });
                    }
                } else {
                    let range = (c_start..self.prev_end).into();
                    self.errors.push(SyntaxError {
                        kind: SyntaxErrorKind::Message("kind fact subject must be a bare type parameter name".to_string()),
                        range: c_start..self.prev_end,
                    });
                    constraints.push(GenericConstraintSyntax::Invalid {
                        message: "invalid kind fact subject".to_string(),
                        range,
                    });
                }
            } else if self.eat(&Token::Subtype) {
                if self.at_top_level_item_boundary() {
                    return Err(self.error_here(strs(&["type name"])));
                }
                let right = self.parse_type_form()?;
                let range = (c_start..self.prev_end).into();
                constraints.push(GenericConstraintSyntax::Subtype {
                    lower: left,
                    upper: right,
                    range,
                });
            } else if self.eat(&Token::EqualEqual) {
                if self.at_top_level_item_boundary() {
                    return Err(self.error_here(strs(&["type name"])));
                }
                let right = self.parse_type_form()?;
                let range = (c_start..self.prev_end).into();
                constraints.push(GenericConstraintSyntax::Equivalent { left, right, range });
            } else if self.eat(&Token::Conforms) {
                if self.at_top_level_item_boundary() {
                    return Err(self.error_here(strs(&["trait name"])));
                }
                let first_bound = self.parse_trait_requirement()?;
                let mut bounds = vec![first_bound];
                while self.eat(&Token::Plus) {
                    if self.at_top_level_item_boundary() {
                        return Err(self.error_here(strs(&["trait name"])));
                    }
                    bounds.push(self.parse_trait_requirement()?);
                }
                let range = (c_start..self.prev_end).into();
                constraints.push(GenericConstraintSyntax::Conforms { subject: left, bounds, range });
            } else if self.eat(&Token::In) {
                let in_start = self.cur_start();
                if self.eat(&Token::LParen) {
                    while !matches!(self.peek(), Token::RParen | Token::Eof) {
                        let _ = self.parse_type_form()?;
                        if !self.eat(&Token::Comma) {
                            break;
                        }
                    }
                    self.expect(&Token::RParen, &["\")\""])?;
                }
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("finite exact-set constraint 'in (...)' is not supported in generic calculus".to_string()),
                    range: in_start..self.prev_end,
                });
                let range = (c_start..self.prev_end).into();
                constraints.push(GenericConstraintSyntax::Invalid {
                    message: "unsupported finite-set constraint".to_string(),
                    range,
                });
            } else {
                let range = (c_start..self.prev_end).into();
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message("expected '<:', '==', or '|=' in generic constraint".to_string()),
                    range: c_start..self.prev_end,
                });
                constraints.push(GenericConstraintSyntax::Invalid {
                    message: "expected constraint operator".to_string(),
                    range,
                });
                break;
            }

            range_end = self.prev_end;
            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else {
                break;
            }
        }
        let range = (start..range_end).into();
        Ok(WhereClauseSyntax { constraints, range })
    }

    /// Parses a `let`/`var` binding: `<kw> pattern (: Type)? (= expr)?`.
    ///
    /// `kind` records whether the `let` or `var` keyword was consumed
    /// (ADR-0014); the caller has already confirmed the current token matches.
    /// The left-hand side is a [`Pattern`] (U14, open-questions.md Q7) — a
    /// bare name or a destructuring tuple/list pattern (see
    /// [`Self::parse_pattern`]). Mutability and missing-initializer rules are
    /// enforced later by the compiler, not here.
    ///
    /// # Errors
    ///
    /// Returns an error if the pattern or the initialiser expression is
    /// malformed.
    fn parse_binding(&mut self, kind: BindingKind, export_range: Option<SourceRange>) -> ParserResult<Statement> {
        let start = export_range.map(|range| range.start).unwrap_or_else(|| self.cur_start());
        self.bump(); // 'let' or 'var'
        let kind = if kind == BindingKind::Let
            && self.at_contextual_word("mut")
            && !matches!(
                self.peek_at(1),
                Token::Equal | Token::Colon | Token::Newline | Token::Semicolon | Token::Eof | Token::RBrace
            ) {
            self.bump();
            BindingKind::LetMut
        } else {
            kind
        };
        let pattern = self.parse_pattern()?;
        let annotation = if self.eat(&Token::Colon) { Some(self.parse_type_annotation()?) } else { None };
        let value = if self.eat(&Token::Equal) {
            self.skip_newlines();
            Some(self.parse_expr()?)
        } else {
            None
        };
        // `let P = E then body` at statement position is the expression form:
        // the initializer ends at the `then` delimiter, which is never a
        // statement start, so it may also begin the following line.
        if self.skip_newlines_if_followed_by(&Token::Then) || matches!(self.peek(), Token::Then) {
            return self.finish_statement_let_expression(start, kind, export_range, pattern, annotation, value);
        }
        let range = (start..self.prev_end).into();
        Ok(Statement::Let(LetBinding {
            kind,
            pattern,
            annotation,
            value,
            export_range,
            range,
        }))
    }

    /// Completes `let P [: T] = E then body` once the binding head has been
    /// parsed at statement position. The result is an expression statement, so
    /// it shares the expression form's scope, typing and lowering.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic if the binding is not a plain `let`, has no
    /// initializer, or lacks a body after `then`.
    fn finish_statement_let_expression(
        &mut self,
        start: usize,
        kind: BindingKind,
        export_range: Option<SourceRange>,
        pattern: Pattern,
        annotation: Option<TypeAnnotation>,
        value: Option<Expr>,
    ) -> ParserResult<Statement> {
        if kind != BindingKind::Let || export_range.is_some() {
            return Err(self.error_message_here("only a plain `let` can be a `let ... then` expression"));
        }
        let Some(initializer) = value else {
            return Err(self.error_message_here("`let ... then` needs an initializer: write `let P = E then body`"));
        };
        self.bump(); // 'then'
        self.skip_newlines();
        let body = self.parse_expr()?;
        let range: SourceRange = (start..self.prev_end).into();
        Ok(Statement::Expr {
            expr: Expr::Let(Box::new(LetExpr {
                pattern,
                annotation,
                initializer,
                body,
                range,
            })),
            range,
        })
    }

    /// Parses `let P [: T] = E1 then E2` at expression position. The
    /// initializer ends at the structural `then` delimiter, never at an
    /// operator, and bindings are visible only in the body.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic for a malformed pattern, a missing `=`, a missing
    /// `then`, or a missing body.
    fn parse_let_expression(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.bump(); // 'let'
        let pattern = self.parse_pattern()?;
        let annotation = if self.eat(&Token::Colon) { Some(self.parse_type_annotation()?) } else { None };
        self.expect(&Token::Equal, &["\"=\""])?;
        self.skip_newlines();
        let initializer = self.parse_expr()?;
        self.skip_newlines_if_followed_by(&Token::Then);
        self.expect(&Token::Then, &["\"then\""])?;
        self.skip_newlines();
        let body = self.parse_expr()?;
        let range = (start..self.prev_end).into();
        Ok(Expr::Let(Box::new(LetExpr {
            pattern,
            annotation,
            initializer,
            body,
            range,
        })))
    }

    /// Parses a `let`/`var` binding's left-hand side [`Pattern`] (U14,
    /// open-questions.md Q7,
    /// [ADR-0046](../../../docs/adr/accepted/0046-destructuring-bindings.md)): a bare
    /// name, a tuple pattern `(p1, …, pn)`, or a list pattern
    /// `[p1, …, pn]`/`[p1, …, pn, *rest]`. Patterns nest recursively, so
    /// `(…)`/`[…]` sub-patterns are parsed by re-entering this function.
    ///
    /// This is a distinct grammar path from the RHS tuple/list *literal*
    /// parsers ([`Self::parse_paren_or_tuple`], [`Self::parse_list_literal`])
    /// — reached only in binding-target position — so `(a, b)` never parses
    /// ambiguously between "pattern" and "literal".
    ///
    /// # Errors
    ///
    /// Returns a [`SyntaxErrorKind::Message`] diagnostic if a rest
    /// sub-pattern is not a list pattern's last element, or if the current
    /// token cannot begin a pattern.
    /// Parses a pattern, supporting Char literals, or-patterns (`p1 | p2`),
    /// wildcards (`_`), tuples `(p1, ...)`, lists `[p1, ...]`, records `{...}`, maps `Map {...}`,
    /// qualified/contextual variants (`Animal::Dog*`, `Dog(...)`, `Dog(x, ..., named: y)`),
    /// and name bindings (`x`).
    fn parse_pattern(&mut self) -> ParserResult<Pattern> {
        self.parse_or_pattern()
    }

    fn parse_or_pattern(&mut self) -> ParserResult<Pattern> {
        let first = self.parse_type_test_pattern()?;
        if matches!(self.peek(), Token::Pipe) {
            let mut alternatives = vec![first];
            while self.eat(&Token::Pipe) {
                self.skip_newlines();
                let prev_is_type_test = matches!(alternatives.last(), Some(Pattern::TypeTest { .. }));
                if prev_is_type_test && self.at_unmistakable_type_only_after_or_pipe() {
                    let err_start = self.cur_start();
                    let _ = self.parse_callable_type_no_union();
                    let err_end = self.prev_end.max(err_start);
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::PatternTypeUnionParens,
                        range: err_start..err_end,
                    });
                }
                alternatives.push(self.parse_type_test_pattern()?);
            }
            let start = alternatives.first().unwrap().range().start;
            let end = alternatives.last().unwrap().range().end;
            Ok(Pattern::Or {
                alternatives,
                range: (start..end).into(),
            })
        } else {
            Ok(first)
        }
    }

    /// Detects syntactically unmistakable type-only forms immediately following
    /// `TypeTest |` (e.g. `any Display`, `protocol { ... }`, `Self`,
    /// `List<String>` without trailing `::`/`(`/`, or `(Int) -> String`).
    /// Bare identifiers are left neutral for semantic analysis (`pattern.type-union-parens`).
    fn at_unmistakable_type_only_after_or_pipe(&self) -> bool {
        if self.is_existential_type_ahead() || self.is_protocol_type_ahead() {
            return true;
        }
        let token_at = |idx: usize| self.tokens.get(idx).map(|t| &t.token);
        match self.peek() {
            Token::Identifier(s) if s == "Self" => {
                let next = self.skip_newlines_at(self.pos + 1);
                !matches!(token_at(next), Some(Token::ColonColon | Token::LParen | Token::LBrace))
            }
            Token::Identifier(_) => {
                let mut idx = self.pos + 1;
                while matches!(token_at(idx), Some(Token::Dot)) {
                    idx += 1;
                    if matches!(token_at(idx), Some(Token::Identifier(_))) {
                        idx += 1;
                    } else {
                        return false;
                    }
                }
                if !matches!(token_at(idx), Some(Token::Less)) {
                    return false;
                }
                // Check if balanced `<...>` is followed by `::`, `(`, or `{` (which would be a pattern).
                let mut depth = 0usize;
                let mut j = idx;
                while let Some(tok) = token_at(j) {
                    match tok {
                        Token::Less => depth += 1,
                        Token::Greater => {
                            depth = depth.saturating_sub(1);
                            if depth == 0 {
                                let after = self.skip_newlines_at(j + 1);
                                return !matches!(token_at(after), Some(Token::ColonColon | Token::LParen | Token::LBrace));
                            }
                        }
                        Token::ShiftRight => {
                            depth = depth.saturating_sub(2);
                            if depth == 0 {
                                let after = self.skip_newlines_at(j + 1);
                                return !matches!(token_at(after), Some(Token::ColonColon | Token::LParen | Token::LBrace));
                            }
                        }
                        Token::LParen | Token::LBrace | Token::Semicolon | Token::Eof => return false,
                        _ => {}
                    }
                    j += 1;
                }
                false
            }
            Token::LParen => {
                let mut depth = 0usize;
                let mut j = self.pos;
                while let Some(tok) = token_at(j) {
                    match tok {
                        Token::LParen => depth += 1,
                        Token::RParen => {
                            depth = depth.saturating_sub(1);
                            if depth == 0 {
                                let after = self.skip_newlines_at(j + 1);
                                return matches!(token_at(after), Some(Token::Arrow));
                            }
                        }
                        Token::Eof => return false,
                        _ => {}
                    }
                    j += 1;
                }
                false
            }
            _ => false,
        }
    }

    fn parse_type_test_pattern(&mut self) -> ParserResult<Pattern> {
        let start = self.cur_start();
        if matches!(self.peek(), Token::Is) {
            let op_start = self.cur_start();
            self.bump(); // `is`
            let op_range: SourceRange = (op_start..self.prev_end).into();
            if matches!(self.peek(), Token::Not) {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::PatternNegatedTypeTest,
                    range: op_start..self.cur_end(),
                });
            }
            let target = self.parse_callable_type_no_union()?;
            if matches!(self.peek(), Token::Is) {
                let chained = self.cur_start();
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::PatternChainedTypeTest,
                    range: chained..self.cur_end(),
                });
            }
            let range = (start..self.prev_end).into();
            return Ok(Pattern::TypeTest {
                inner: Box::new(Pattern::Wildcard { range: op_range }),
                implicit_wildcard: true,
                target,
                op_range,
                range,
            });
        }

        let atom = self.parse_pattern_atom()?;
        if matches!(self.peek(), Token::Is) {
            let op_start = self.cur_start();
            self.bump(); // `is`
            let op_range: SourceRange = (op_start..self.prev_end).into();
            if matches!(self.peek(), Token::Not) {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::PatternNegatedTypeTest,
                    range: op_start..self.cur_end(),
                });
            }
            let target = self.parse_callable_type_no_union()?;
            if matches!(self.peek(), Token::Is) {
                let chained = self.cur_start();
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::PatternChainedTypeTest,
                    range: chained..self.cur_end(),
                });
            }
            let range = (start..self.prev_end).into();
            return Ok(Pattern::TypeTest {
                inner: Box::new(atom),
                implicit_wildcard: false,
                target,
                op_range,
                range,
            });
        }
        Ok(atom)
    }

    fn parse_pattern_atom(&mut self) -> ParserResult<Pattern> {
        match self.peek() {
            Token::DotDot | Token::DotDotEqual => self.parse_prefix_range_pattern(),
            Token::Char(_) | Token::Int { .. } | Token::Minus | Token::Float(_) => self.parse_range_or_scalar_pattern(),
            Token::True => {
                let start = self.cur_start();
                self.bump();
                Ok(Pattern::Bool {
                    value: true,
                    range: (start..self.prev_end).into(),
                })
            }
            Token::False => {
                let start = self.cur_start();
                self.bump();
                Ok(Pattern::Bool {
                    value: false,
                    range: (start..self.prev_end).into(),
                })
            }
            Token::String(value) => {
                let start = self.cur_start();
                let value = value.clone();
                self.bump();
                Ok(Pattern::String {
                    value,
                    range: (start..self.prev_end).into(),
                })
            }
            Token::StringInterp(_) => {
                let start = self.cur_start();
                let end = self.cur_end();
                self.bump();
                Err(SyntaxError {
                    kind: SyntaxErrorKind::PatternInterpolatedString,
                    range: start..end,
                })
            }
            Token::QuotedSymbol(value) => {
                let start = self.cur_start();
                let value = value.clone();
                self.bump();
                Ok(Pattern::Symbol {
                    value,
                    range: (start..self.prev_end).into(),
                })
            }
            Token::Hash => {
                let start = self.cur_start();
                self.bump(); // `#`
                let spec = self.parse_selector_spec_body()?;
                let range = (start..self.prev_end).into();
                Ok(Pattern::Selector { spec, range })
            }
            Token::Underscore => {
                let start = self.cur_start();
                self.bump();
                let range = (start..self.prev_end).into();
                Ok(Pattern::Wildcard { range })
            }
            Token::LParen => self.parse_tuple_pattern(),
            Token::LBracket => self.parse_list_pattern(),
            Token::LBrace => self.parse_record_pattern(),
            Token::Identifier(_) => self.parse_identifier_or_variant_pattern(),
            _ => {
                let start = self.cur_start();
                let name = self.expect_identifier(&["identifier", "literal", "\"(\"", "\"[\"", "\"_\""])?;
                let range = (start..self.prev_end).into();
                Ok(Pattern::Name { name, range })
            }
        }
    }

    fn parse_pattern_range_endpoint(&mut self) -> ParserResult<PatternRangeEndpoint> {
        let start = self.cur_start();
        match self.peek().clone() {
            Token::Char(value) => {
                self.bump();
                Ok(PatternRangeEndpoint::Char {
                    value,
                    range: (start..self.prev_end).into(),
                })
            }
            Token::Int { digits, radix } => {
                self.bump();
                Ok(PatternRangeEndpoint::Int {
                    digits,
                    radix,
                    negative: false,
                    range: (start..self.prev_end).into(),
                })
            }
            Token::Minus => {
                self.bump();
                match self.peek().clone() {
                    Token::Int { digits, radix } => {
                        self.bump();
                        Ok(PatternRangeEndpoint::Int {
                            digits,
                            radix,
                            negative: true,
                            range: (start..self.prev_end).into(),
                        })
                    }
                    Token::Float(_) => {
                        let end = self.cur_end();
                        self.bump();
                        Err(SyntaxError {
                            kind: SyntaxErrorKind::PatternFloatLiteralUnsupported,
                            range: start..end,
                        })
                    }
                    _ => Err(self.error_here(strs(&["integer literal after `-` in pattern"]))),
                }
            }
            Token::Float(_) => {
                let end = self.cur_end();
                self.bump();
                Err(SyntaxError {
                    kind: SyntaxErrorKind::PatternFloatLiteralUnsupported,
                    range: start..end,
                })
            }
            _ => Err(self.error_here(strs(&["discrete `Int` or `Char` range endpoint"]))),
        }
    }

    fn parse_prefix_range_pattern(&mut self) -> ParserResult<Pattern> {
        let start = self.cur_start();
        let inclusive = matches!(self.peek(), Token::DotDotEqual);
        self.bump(); // `..` or `..=`
        let op_range: SourceRange = (start..self.prev_end).into();
        let upper = self.parse_pattern_range_endpoint()?;
        let range = (start..self.prev_end).into();
        Ok(Pattern::Range {
            lower: None,
            upper: Some(upper),
            inclusive,
            op_range,
            range,
        })
    }

    fn parse_range_or_scalar_pattern(&mut self) -> ParserResult<Pattern> {
        let start = self.cur_start();
        let lower = self.parse_pattern_range_endpoint()?;
        if matches!(self.peek(), Token::DotDot | Token::DotDotEqual) {
            let op_start = self.cur_start();
            let inclusive = matches!(self.peek(), Token::DotDotEqual);
            self.bump();
            let op_range: SourceRange = (op_start..self.prev_end).into();
            let upper = match self.peek() {
                Token::Char(_) | Token::Int { .. } | Token::Minus | Token::Float(_) => {
                    let ep = self.parse_pattern_range_endpoint()?;
                    let same_domain = matches!(
                        (&lower, &ep),
                        (PatternRangeEndpoint::Int { .. }, PatternRangeEndpoint::Int { .. })
                            | (PatternRangeEndpoint::Char { .. }, PatternRangeEndpoint::Char { .. })
                    );
                    if !same_domain {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::PatternRangeDomainMismatch,
                            range: start..self.prev_end,
                        });
                    }
                    Some(ep)
                }
                _ => {
                    if inclusive {
                        return Err(self.error_here(strs(&["upper bound after `..=` in pattern"])));
                    }
                    None
                }
            };
            let range = (start..self.prev_end).into();
            return Ok(Pattern::Range {
                lower: Some(lower),
                upper,
                inclusive,
                op_range,
                range,
            });
        }
        Ok(match lower {
            PatternRangeEndpoint::Char { value, range } => Pattern::Char { value, range },
            PatternRangeEndpoint::Int {
                digits,
                radix,
                negative,
                range,
            } => Pattern::Int {
                digits,
                radix,
                negative,
                range,
            },
        })
    }

    fn parse_identifier_or_variant_pattern(&mut self) -> ParserResult<Pattern> {
        let start = self.cur_start();
        let name = self.expect_identifier(&["identifier", "pattern"])?;
        let root_range = (start..self.prev_end).into();

        let mut members = Vec::new();
        while self.eat(&Token::Dot) {
            let m_start = self.cur_start();
            let m_name = self.expect_identifier(&["qualified name"])?;
            members.push(PathSegment {
                name: m_name,
                range: (m_start..self.prev_end).into(),
            });
        }

        let path_range = (start..self.prev_end).into();
        let mut target_type = TypeAnnotation {
            expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
                root: name.clone(),
                root_range,
                members: members.clone(),
                range: path_range,
            }),
            range: path_range,
        };
        let mut has_type_args = false;
        if matches!(self.peek(), Token::Less | Token::ShiftLeft) && self.is_type_arguments_ahead() {
            let arguments = self.parse_method_type_arguments()?;
            let range = (start..self.prev_end).into();
            target_type = TypeAnnotation {
                expr: TypeAnnotationExpr::Application {
                    origin: Box::new(target_type),
                    arguments,
                    range,
                },
                range,
            };
            has_type_args = true;
        }

        if self.eat(&Token::ColonColon) {
            let base_start = self.cur_start();
            let base = self.expect_identifier(&["variant constructor"])?;
            let base_range = (base_start..self.prev_end).into();
            return self.parse_variant_pattern_suffix(start, Some(target_type), base, base_range);
        }

        if !has_type_args && members.is_empty() && name == "Map" && matches!(self.peek(), Token::LBrace) && self.brace_pattern_allowed_in_header() {
            return self.parse_map_pattern(start);
        }

        if (matches!(self.peek(), Token::LBrace) && self.brace_pattern_allowed_in_header())
            || (has_type_args && matches!(self.peek(), Token::LParen))
            || (!members.is_empty() && matches!(self.peek(), Token::LParen))
        {
            let shape = if matches!(self.peek(), Token::LBrace) {
                self.parse_record_pattern()?
            } else if matches!(self.peek(), Token::LParen) {
                self.parse_nominal_tuple_pattern()?
            } else {
                return Err(self.error_message_here("expected parenthesized or braced product pattern"));
            };
            return Ok(Pattern::QualifiedProduct {
                target: target_type,
                shape: Box::new(shape),
                range: (start..self.prev_end).into(),
            });
        }

        if has_type_args {
            return Err(self.error_message_here("expected `::`, `(`, or `{` after generic type in pattern"));
        }

        if !members.is_empty() {
            let range = (start..self.prev_end).into();
            self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::Message("unexpected qualified path in pattern without `::`".to_string()),
                range: start..self.prev_end,
            });
            return Ok(Pattern::Name { name, range });
        }

        if matches!(self.peek(), Token::LParen) && self.paren_pattern_uses_tuple_rest() {
            let shape = self.parse_nominal_tuple_pattern()?;
            return Ok(Pattern::QualifiedProduct {
                target: target_type,
                shape: Box::new(shape),
                range: (start..self.prev_end).into(),
            });
        }

        if matches!(self.peek(), Token::Asterisk | Token::LParen) {
            self.parse_variant_pattern_suffix(start, None, name, root_range)
        } else {
            Ok(Pattern::Name { name, range: root_range })
        }
    }

    /// Lookahead: whether a `(...)` immediately after a bare `Name` contains
    /// top-level `*`, `**`, or `***` rest syntax (which routes to
    /// `Pattern::QualifiedProduct` rather than `Pattern::Variant`).
    fn paren_pattern_uses_tuple_rest(&self) -> bool {
        if !matches!(self.peek(), Token::LParen) {
            return false;
        }
        let mut depth = 0usize;
        let mut i = self.pos;
        while let Some(tok) = self.tokens.get(i).map(|t| &t.token) {
            match tok {
                Token::LParen | Token::LBracket | Token::LBrace => depth += 1,
                Token::RParen | Token::RBracket | Token::RBrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return false;
                    }
                }
                Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk if depth == 1 => return true,
                Token::Eof => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    fn parse_variant_pattern_suffix(&mut self, start: usize, owner: Option<TypeAnnotation>, base: String, base_range: SourceRange) -> ParserResult<Pattern> {
        if self.eat(&Token::Asterisk) {
            let star_range = (self.prev_end - 1..self.prev_end).into();
            let range = (start..self.prev_end).into();
            Ok(Pattern::Variant(VariantPattern {
                owner,
                base,
                base_range,
                mode: VariantPatternMode::WholeFamily { star_range },
                range,
            }))
        } else if self.eat(&Token::LParen) {
            let (prefix, suffix, gap_range) = self.with_delimited_pattern_context(|this| {
                this.skip_newlines();
                let mut prefix = Vec::new();
                let mut suffix = Vec::new();
                let mut gap_range: Option<SourceRange> = None;

                if !matches!(this.peek(), Token::RParen) {
                    loop {
                        this.skip_newlines();
                        if this.peek() == &Token::DotDotDot {
                            let dot_start = this.cur_start();
                            this.bump();
                            let d_range: SourceRange = (dot_start..this.prev_end).into();
                            if gap_range.is_some() {
                                this.errors.push(SyntaxError {
                                    kind: SyntaxErrorKind::Message("multiple `...` selector gaps in pattern".to_string()),
                                    range: dot_start..this.prev_end,
                                });
                            } else {
                                gap_range = Some(d_range);
                            }
                        } else {
                            let arg = this.parse_variant_pattern_argument()?;
                            if gap_range.is_some() {
                                suffix.push(arg);
                            } else {
                                prefix.push(arg);
                            }
                        }
                        this.skip_newlines();
                        if !this.eat(&Token::Comma) {
                            break;
                        }
                        this.skip_newlines();
                        if matches!(this.peek(), Token::RParen) {
                            break;
                        }
                    }
                }
                this.expect(&Token::RParen, &["\")\""])?;
                Ok((prefix, suffix, gap_range))
            })?;
            let range = (start..self.prev_end).into();
            let mode = if let Some(gap_range) = gap_range {
                VariantPatternMode::CallablePattern { prefix, gap_range, suffix }
            } else {
                VariantPatternMode::ExactCall { arguments: prefix }
            };
            Ok(Pattern::Variant(VariantPattern {
                owner,
                base,
                base_range,
                mode,
                range,
            }))
        } else {
            let range = (start..self.prev_end).into();
            Ok(Pattern::Variant(VariantPattern {
                owner,
                base,
                base_range,
                mode: VariantPatternMode::Singleton,
                range,
            }))
        }
    }

    fn parse_variant_pattern_argument(&mut self) -> ParserResult<VariantPatternArgument> {
        let start = self.cur_start();
        if matches!(self.peek(), Token::Underscore) && self.tuple_pattern_labeled_entry_ahead() {
            self.bump(); // `_`
            self.skip_newlines();
            self.expect(&Token::Colon, &["\":\""])?;
            self.skip_newlines();
            let name_start = self.cur_start();
            let name = self.expect_identifier(&["identifier after label punning marker"])?;
            let name_range: SourceRange = (name_start..self.prev_end).into();
            let range = (start..self.prev_end).into();
            return Ok(VariantPatternArgument {
                label: Some(name.clone()),
                label_range: Some(name_range),
                pattern: Pattern::Name { name, range: name_range },
                punned: true,
                range,
            });
        }
        if self.tuple_pattern_labeled_entry_ahead() {
            let label_start = self.cur_start();
            let label_str = self.parse_pattern_label()?;
            let label_range = (label_start..self.prev_end).into();
            self.skip_newlines();
            self.expect(&Token::Colon, &["\":\""])?;
            self.skip_newlines();
            let pattern = self.parse_pattern()?;
            let range = (start..self.prev_end).into();
            Ok(VariantPatternArgument {
                label: Some(label_str),
                label_range: Some(label_range),
                pattern,
                punned: false,
                range,
            })
        } else {
            let pattern = self.parse_pattern()?;
            let range = pattern.range();
            Ok(VariantPatternArgument {
                label: None,
                label_range: None,
                pattern,
                punned: false,
                range,
            })
        }
    }

    fn parse_pattern_label(&mut self) -> ParserResult<String> {
        match self.peek().clone() {
            Token::Identifier(name) => {
                self.bump();
                Ok(name)
            }
            Token::QuotedSymbol(name) => {
                self.bump();
                Ok(name)
            }
            Token::Hash => {
                self.bump();
                match self.peek().clone() {
                    Token::Identifier(name) => {
                        self.bump();
                        Ok(name)
                    }
                    Token::QuotedSymbol(name) => {
                        self.bump();
                        Ok(name)
                    }
                    _ => Err(self.error_here(strs(&["a static pattern key"]))),
                }
            }
            _ => Err(self.error_here(strs(&["a static pattern key"]))),
        }
    }

    /// Parses a closed or open record pattern `{field: pattern, ..., ... | **rest}`.
    fn parse_record_pattern(&mut self) -> ParserResult<Pattern> {
        let start = self.cur_start();
        self.expect(&Token::LBrace, &["\"{\""])?;
        let (entries, rest) = self.with_delimited_pattern_context(|this| {
            let mut entries = Vec::new();
            let mut rest = None;
            this.skip_newlines();
            if !matches!(this.peek(), Token::RBrace) {
                loop {
                    this.skip_newlines();
                    if this.eat(&Token::DotDotDot) {
                        let dot_start = this.tokens[this.pos.saturating_sub(1)].start;
                        if rest.is_some() {
                            return Err(this.error_message_here("only one remainder (`...` or `**rest`) is allowed in a record pattern"));
                        }
                        rest = Some(RecordPatternRest::Discard {
                            range: (dot_start..this.prev_end).into(),
                        });
                        this.skip_newlines();
                        this.eat(&Token::Comma);
                        this.skip_newlines();
                        if !matches!(this.peek(), Token::RBrace) {
                            return Err(this.error_message_here("record pattern remainder `...` must be the last entry"));
                        }
                        break;
                    }
                    if this.eat(&Token::DoubleAsterisk) {
                        let op_start = this.tokens[this.pos.saturating_sub(1)].start;
                        let op_range: SourceRange = (op_start..this.prev_end).into();
                        if rest.is_some() {
                            return Err(this.error_message_here("only one remainder (`...` or `**rest`) is allowed in a record pattern"));
                        }
                        let rest_pat = this.parse_pattern()?;
                        let rest_end = rest_pat.range().end;
                        rest = Some(RecordPatternRest::Capture {
                            pattern: Box::new(rest_pat),
                            op_range,
                            range: (op_start..rest_end).into(),
                        });
                        this.skip_newlines();
                        this.eat(&Token::Comma);
                        this.skip_newlines();
                        if !matches!(this.peek(), Token::RBrace) {
                            return Err(this.error_message_here("record pattern remainder `**rest` must be the last entry"));
                        }
                        break;
                    }
                    let entry_start = this.cur_start();
                    let key = this.parse_record_key_syntax()?;
                    this.skip_newlines();
                    let (pattern, shorthand) = if this.eat(&Token::Colon) {
                        this.skip_newlines();
                        (this.parse_pattern()?, false)
                    } else {
                        match &key {
                            RecordKeySyntax::Symbol { name, .. } => (
                                Pattern::Name {
                                    name: name.clone(),
                                    range: (entry_start..this.prev_end).into(),
                                },
                                true,
                            ),
                            RecordKeySyntax::Computed { .. } => {
                                return Err(this.error_message_here("computed record pattern key requires explicit `: pattern`"));
                            }
                        }
                    };
                    entries.push(RecordPatternEntry {
                        key,
                        pattern,
                        shorthand,
                        range: (entry_start..this.prev_end).into(),
                    });
                    this.skip_newlines();
                    if !this.eat(&Token::Comma) {
                        break;
                    }
                    this.skip_newlines();
                    if matches!(this.peek(), Token::RBrace) {
                        break;
                    }
                }
            }
            this.skip_newlines();
            this.expect(&Token::RBrace, &["\"}\""])?;
            Ok((entries, rest))
        })?;
        Ok(Pattern::Record {
            entries,
            rest,
            range: (start..self.prev_end).into(),
        })
    }

    /// Parses a `Map` pattern: `Map {}` (empty map), `Map { ... }` (any map), or
    /// `Map { key: pattern, ..., ... }` (required-key subset).
    fn parse_map_pattern(&mut self, start: usize) -> ParserResult<Pattern> {
        self.bump(); // `{`
        let (entries, rest_range) = self.with_delimited_pattern_context(|this| {
            let mut entries = Vec::new();
            let mut rest_range: Option<SourceRange> = None;
            this.skip_newlines();
            if !matches!(this.peek(), Token::RBrace) {
                loop {
                    this.skip_newlines();
                    if this.eat(&Token::DotDotDot) {
                        let dot_start = this.tokens[this.pos.saturating_sub(1)].start;
                        rest_range = Some((dot_start..this.prev_end).into());
                        this.skip_newlines();
                        this.eat(&Token::Comma);
                        this.skip_newlines();
                        if !matches!(this.peek(), Token::RBrace) {
                            return Err(this.error_message_here("`...` in a `Map` pattern must be the last entry"));
                        }
                        break;
                    }
                    let entry_start = this.cur_start();
                    let key = match this.peek().clone() {
                        Token::Hash => MapPatternKey::Symbol(this.parse_pattern_label()?),
                        Token::QuotedSymbol(name) => {
                            this.bump();
                            MapPatternKey::Symbol(name)
                        }
                        Token::String(value) => {
                            this.bump();
                            MapPatternKey::String(value)
                        }
                        Token::StringInterp(_) => {
                            let end = this.cur_end();
                            this.bump();
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::PatternInterpolatedString,
                                range: entry_start..end,
                            });
                        }
                        Token::Int { digits, radix } => {
                            this.bump();
                            MapPatternKey::Int {
                                digits,
                                radix,
                                negative: false,
                            }
                        }
                        Token::Minus => {
                            this.bump();
                            match this.peek().clone() {
                                Token::Int { digits, radix } => {
                                    this.bump();
                                    MapPatternKey::Int { digits, radix, negative: true }
                                }
                                Token::Float(_) => {
                                    let end = this.cur_end();
                                    this.bump();
                                    return Err(SyntaxError {
                                        kind: SyntaxErrorKind::PatternFloatLiteralUnsupported,
                                        range: entry_start..end,
                                    });
                                }
                                _ => return Err(this.error_here(strs(&["integer literal key after `-` in map pattern"]))),
                            }
                        }
                        Token::Float(_) => {
                            let end = this.cur_end();
                            this.bump();
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::PatternFloatLiteralUnsupported,
                                range: entry_start..end,
                            });
                        }
                        Token::True => {
                            this.bump();
                            MapPatternKey::Bool(true)
                        }
                        Token::False => {
                            this.bump();
                            MapPatternKey::Bool(false)
                        }
                        _ => return Err(this.error_here(strs(&["a static map pattern key"]))),
                    };
                    this.skip_newlines();
                    this.expect(&Token::Colon, &["\":\""])?;
                    this.skip_newlines();
                    let pattern = this.parse_pattern()?;
                    entries.push(MapPatternEntry {
                        key,
                        pattern,
                        range: (entry_start..this.prev_end).into(),
                    });
                    this.skip_newlines();
                    if !this.eat(&Token::Comma) {
                        break;
                    }
                    this.skip_newlines();
                    if matches!(this.peek(), Token::RBrace) {
                        break;
                    }
                }
            }
            this.skip_newlines();
            this.expect(&Token::RBrace, &["\"}\""])?;
            Ok((entries, rest_range))
        })?;
        Ok(Pattern::Map {
            entries,
            rest_range,
            range: (start..self.prev_end).into(),
        })
    }

    fn parse_tuple_pattern(&mut self) -> ParserResult<Pattern> {
        self.parse_tuple_pattern_inner(true)
    }

    fn parse_nominal_tuple_pattern(&mut self) -> ParserResult<Pattern> {
        self.parse_tuple_pattern_inner(false)
    }

    fn parse_tuple_pattern_inner(&mut self, allow_grouping_unwrap: bool) -> ParserResult<Pattern> {
        let start = self.cur_start();
        self.bump(); // '('
        self.with_delimited_pattern_context(|this| {
            this.skip_newlines();
            if this.eat(&Token::RParen) {
                return Ok(Pattern::Tuple {
                    positionals: Vec::new(),
                    positional_rest: None,
                    labeled: Vec::new(),
                    labeled_rest: None,
                    complete_rest: None,
                    range: (start..this.prev_end).into(),
                });
            }

            let mut positionals: Vec<Pattern> = Vec::new();
            let mut positional_rest: Option<TuplePatternRest> = None;
            let mut labeled: Vec<TupleLabeledPatternEntry> = Vec::new();
            let mut labeled_rest: Option<TuplePatternRest> = None;
            let mut complete_rest: Option<TuplePatternRest> = None;
            let mut seen_labeled = false;
            let mut had_trailing_comma = false;
            let mut first_was_sole_ellipsis = false;
            let mut entry_count = 0usize;

            loop {
                this.skip_newlines();
                if matches!(this.peek(), Token::RParen | Token::Eof) {
                    break;
                }
                if complete_rest.is_some() {
                    return Err(this.error_message_here("nothing may follow a complete tuple rest (`***rest` or `(...)`)"));
                }
                if labeled_rest.is_some() {
                    return Err(this.error_message_here("nothing may follow a labeled tuple rest (`**rest` or `...`)"));
                }
                let item_start = this.cur_start();
                entry_count += 1;

                if this.eat(&Token::TripleAsterisk) {
                    let op_range: SourceRange = (item_start..this.prev_end).into();
                    if !positionals.is_empty() || !labeled.is_empty() || positional_rest.is_some() || labeled_rest.is_some() {
                        return Err(this.error_message_here("complete tuple rest `***rest` cannot be combined with other entries or rests"));
                    }
                    let pattern = this.parse_pattern()?;
                    let range = (item_start..pattern.range().end).into();
                    complete_rest = Some(TuplePatternRest::Capture {
                        pattern: Box::new(pattern),
                        op_range,
                        range,
                    });
                } else if this.eat(&Token::DoubleAsterisk) {
                    let op_range: SourceRange = (item_start..this.prev_end).into();
                    let pattern = this.parse_pattern()?;
                    let range = (item_start..pattern.range().end).into();
                    labeled_rest = Some(TuplePatternRest::Capture {
                        pattern: Box::new(pattern),
                        op_range,
                        range,
                    });
                    seen_labeled = true;
                } else if this.eat(&Token::Asterisk) {
                    let op_range: SourceRange = (item_start..this.prev_end).into();
                    if seen_labeled {
                        return Err(this.error_message_here("positional tuple rest `*rest` must precede labeled entries"));
                    }
                    if positional_rest.is_some() {
                        return Err(this.error_message_here("at most one positional tuple rest `*rest` is allowed"));
                    }
                    let pattern = this.parse_pattern()?;
                    let range = (item_start..pattern.range().end).into();
                    positional_rest = Some(TuplePatternRest::Capture {
                        pattern: Box::new(pattern),
                        op_range,
                        range,
                    });
                } else if this.eat(&Token::DotDotDot) {
                    let dot_range: SourceRange = (item_start..this.prev_end).into();
                    if seen_labeled {
                        labeled_rest = Some(TuplePatternRest::Discard { range: dot_range });
                    } else if entry_count == 1 {
                        first_was_sole_ellipsis = true;
                        positional_rest = Some(TuplePatternRest::Discard { range: dot_range });
                    } else {
                        if positional_rest.is_some() {
                            return Err(this.error_message_here("at most one positional tuple rest is allowed"));
                        }
                        positional_rest = Some(TuplePatternRest::Discard { range: dot_range });
                    }
                } else if this.tuple_pattern_labeled_entry_ahead() {
                    let entry = this.parse_tuple_labeled_pattern_entry()?;
                    labeled.push(entry);
                    seen_labeled = true;
                } else {
                    if seen_labeled {
                        return Err(this.error_message_here("positional tuple entries must precede labeled entries"));
                    }
                    if positional_rest.is_some() {
                        return Err(this.error_message_here("positional tuple entries cannot follow a positional rest"));
                    }
                    positionals.push(this.parse_pattern()?);
                }

                this.skip_newlines();
                if this.eat(&Token::Comma) {
                    this.skip_newlines();
                    if matches!(this.peek(), Token::RParen) {
                        had_trailing_comma = true;
                        break;
                    }
                } else {
                    break;
                }
            }

            this.expect(&Token::RParen, &["\")\""])?;
            let range: SourceRange = (start..this.prev_end).into();

            // `(...)` (sole ellipsis with no labeled entries) is a complete discard rest.
            if first_was_sole_ellipsis && entry_count == 1 && labeled.is_empty() && labeled_rest.is_none() {
                complete_rest = positional_rest.take();
            }

            if allow_grouping_unwrap
                && positionals.len() == 1
                && !had_trailing_comma
                && labeled.is_empty()
                && positional_rest.is_none()
                && labeled_rest.is_none()
                && complete_rest.is_none()
            {
                return Ok(positionals.pop().unwrap());
            }

            Ok(Pattern::Tuple {
                positionals,
                positional_rest,
                labeled,
                labeled_rest,
                complete_rest,
                range,
            })
        })
    }

    fn tuple_pattern_labeled_entry_ahead(&self) -> bool {
        if matches!(self.peek(), Token::Underscore) {
            let mut index = self.pos + 1;
            while matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Newline)) {
                index += 1;
            }
            return matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Colon));
        }
        let mut index = self.pos;
        match self.peek() {
            Token::Identifier(_) | Token::QuotedSymbol(_) => index += 1,
            Token::Hash => {
                index += 1;
                while matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Newline)) {
                    index += 1;
                }
                if matches!(
                    self.tokens.get(index).map(|token| &token.token),
                    Some(Token::Identifier(_) | Token::QuotedSymbol(_))
                ) {
                    index += 1;
                } else {
                    return false;
                }
            }
            _ => return false,
        }
        while matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Newline)) {
            index += 1;
        }
        matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Colon))
    }

    fn parse_tuple_labeled_pattern_entry(&mut self) -> ParserResult<TupleLabeledPatternEntry> {
        let start = self.cur_start();
        if matches!(self.peek(), Token::Underscore) && self.tuple_pattern_labeled_entry_ahead() {
            self.bump();
            self.skip_newlines();
            self.expect(&Token::Colon, &["\":\""])?;
            self.skip_newlines();
            let name_start = self.cur_start();
            let name = self.expect_identifier(&["identifier after label punning marker"])?;
            let name_range: SourceRange = (name_start..self.prev_end).into();
            let pattern = Pattern::Name {
                name: name.clone(),
                range: name_range,
            };
            return Ok(TupleLabeledPatternEntry {
                label: name,
                label_range: name_range,
                pattern,
                punned: true,
                range: (start..self.prev_end).into(),
            });
        }
        let label_start = self.cur_start();
        let label = self.parse_pattern_label()?;
        let label_range: SourceRange = (label_start..self.prev_end).into();
        self.skip_newlines();
        self.expect(&Token::Colon, &["\":\""])?;
        self.skip_newlines();
        let pattern = self.parse_pattern()?;
        Ok(TupleLabeledPatternEntry {
            label,
            label_range,
            pattern,
            punned: false,
            range: (start..self.prev_end).into(),
        })
    }

    /// Parses a sequence pattern `[p1, ..., pn]`, `[p1, ..., *rest]`, or `[p1, ..., ...]`.
    fn parse_list_pattern(&mut self) -> ParserResult<Pattern> {
        let start = self.cur_start();
        self.bump(); // '['
        let (elements, rest) = self.with_delimited_pattern_context(|this| {
            let mut elements: Vec<Pattern> = Vec::new();
            let mut rest: Option<SequencePatternRest> = None;
            this.skip_newlines();
            if !matches!(this.peek(), Token::RBracket) {
                loop {
                    this.skip_newlines();
                    let elem_start = this.cur_start();
                    if rest.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("a rest pattern (`*rest` or `...`) must be the last element of a sequence pattern".to_string()),
                            range: elem_start..elem_start,
                        });
                    }
                    if this.eat(&Token::DotDotDot) {
                        rest = Some(SequencePatternRest::Discard {
                            range: (elem_start..this.prev_end).into(),
                        });
                    } else if this.eat(&Token::Asterisk) {
                        let op_range: SourceRange = (elem_start..this.prev_end).into();
                        let pattern = this.parse_pattern()?;
                        let rest_end = pattern.range().end;
                        rest = Some(SequencePatternRest::Capture {
                            pattern: Box::new(pattern),
                            op_range,
                            range: (elem_start..rest_end).into(),
                        });
                    } else {
                        elements.push(this.parse_pattern()?);
                    }
                    this.skip_newlines();
                    if !this.eat(&Token::Comma) {
                        break;
                    }
                    this.skip_newlines();
                    if matches!(this.peek(), Token::RBracket) {
                        break;
                    }
                }
            }
            this.skip_newlines();
            this.expect(&Token::RBracket, &["\"]\""])?;
            Ok((elements, rest))
        })?;
        let range: SourceRange = (start..self.prev_end).into();
        Ok(Pattern::List { elements, rest, range })
    }

    /// Parses a `return expr?` statement.
    ///
    /// # Errors
    ///
    /// Returns an error if a present return expression is malformed.
    fn parse_return(&mut self) -> ParserResult<Statement> {
        let start = self.cur_start();
        self.bump(); // 'return'
        let value = if self.at_expr_start() { Some(self.parse_expr()?) } else { None };
        let range = (start..self.prev_end).into();
        Ok(Statement::Return(ReturnStatement { value, range }))
    }

    /// Parses a bare expression used as a statement.
    ///
    /// # Errors
    ///
    /// Propagates any error from expression parsing.
    fn parse_expr_statement(&mut self) -> ParserResult<Statement> {
        let start = self.cur_start();
        let expr = self.parse_expr()?;
        let range = (start..self.prev_end).into();
        Ok(Statement::Expr { expr, range })
    }

    /// Returns `true` if the current token can begin an expression.
    fn at_expr_start(&self) -> bool {
        if self.is_qualified_projection_ahead() {
            return true;
        }
        matches!(
            self.peek(),
            Token::Int { .. }
                | Token::Float(_)
                | Token::String(_)
                | Token::Char(_)
                | Token::StringInterp(_)
                | Token::True
                | Token::False
                | Token::Identifier(_)
                | Token::FieldIdentifier(_)
                | Token::Hash
                | Token::SelfKw
                | Token::Super
                | Token::Module
                | Token::LParen
                | Token::LBracket
                | Token::Not
                | Token::Minus
                | Token::Ampersand
                | Token::LBrace
                | Token::Pipe
                | Token::Match
                | Token::If
                | Token::While
                | Token::Let
                // Range endpoints may be omitted; accept `..` / `..=` as
                // expression starts so constructs like `return ..` parse
                // as a Range expression with an omitted lower bound.
                | Token::DotDot
                | Token::DotDotEqual
        )
    }

    /// Consumes an identifier token, returning its name.
    ///
    /// # Errors
    /// Returns an error carrying `expected` if the current token is not an
    /// identifier.
    fn expect_identifier(&mut self, expected: &[&str]) -> ParserResult<String> {
        if let Token::Identifier(name) = self.peek() {
            let name = name.clone();
            self.bump();
            Ok(name)
        } else {
            Err(self.error_here(strs(expected)))
        }
    }

    /// Consumes an identifier or keyword suitable as a module path component or expose operand.
    fn expect_component_identifier(&mut self, expected: &[&str]) -> ParserResult<String> {
        if let Some(name) = Self::label_name(self.peek()) {
            let s = name.to_string();
            self.bump();
            Ok(s)
        } else {
            Err(self.error_here(strs(expected)))
        }
    }

    fn data_component_name(token: &Token) -> Option<&str> {
        match token {
            Token::FieldIdentifier(name) => Some(name),
            _ => Self::label_name(token),
        }
    }

    fn expect_data_component_name(&mut self) -> ParserResult<String> {
        let name = match self.peek() {
            Token::Identifier(name) | Token::FieldIdentifier(name) => name.clone(),
            _ => return Err(self.error_here(strs(&["component name"]))),
        };
        self.bump();
        Ok(name)
    }

    /// Returns source text for an identifier or reserved keyword when that
    /// token occurs in a colon-marked label position. This does not admit a
    /// keyword as an ordinary variable or expression identifier.
    fn label_name(token: &Token) -> Option<&str> {
        Some(match token {
            Token::Identifier(name) => return Some(name),
            Token::Let => "let",
            Token::Const => "const",
            Token::Fn => "fn",
            Token::Class => "class",
            Token::Data => "data",
            Token::Trait => "trait",
            Token::Impl => "impl",
            Token::Match => "match",
            Token::Return => "return",
            Token::True => "true",
            Token::False => "false",
            Token::If => "if",
            Token::Else => "else",
            Token::While => "while",
            Token::For => "for",
            Token::Break => "break",
            Token::Continue => "continue",
            Token::Import => "import",
            Token::From => "from",
            Token::Export => "export",
            Token::Expose => "expose",
            Token::SelfKw => "self",
            Token::Super => "super",
            Token::In => "in",
            Token::Then => "then",
            Token::As => "as",
            Token::Is => "is",
            Token::And => "and",
            Token::Or => "or",
            Token::Not => "not",
            Token::Static => "static",
            Token::Construct => "construct",
            Token::Throw => "throw",
            Token::Try => "try",
            Token::Where => "where",
            Token::TypeKw => "type",
            Token::Native => "native",
            Token::Internal => "internal",
            Token::Private => "private",
            Token::Protected => "protected",
            Token::Module => "module",
            Token::Package => "package",
            Token::Foreign => "foreign",
            Token::Intrinsic => "intrinsic",
            Token::Primitive => "primitive",
            Token::Final => "final",
            Token::Abstract => "abstract",
            Token::Sealed => "sealed",
            _ => return None,
        })
    }

    // ── Class declarations ───────────────────────────────────────────────────

    fn is_member_name_lookahead(&self) -> bool {
        matches!(self.peek_next(), Token::Arrow | Token::LParen | Token::Colon | Token::Equal | Token::LBrace)
    }

    fn is_modifier_start(&self) -> bool {
        matches!(
            self.peek(),
            Token::Final
                | Token::Abstract
                | Token::Sealed
                | Token::Native
                | Token::Foreign
                | Token::Intrinsic
                | Token::Primitive
                | Token::Private
                | Token::Protected
                | Token::Module
                | Token::Package
                | Token::Internal
        ) || self.is_class_base_modifier_at(0)
    }

    /// Recognizes contextual `base` only when it participates in a class
    /// declaration prefix. This leaves ordinary identifiers and qualified
    /// module roots such as `base.Shape` unchanged.
    fn is_class_base_modifier_at(&self, offset: usize) -> bool {
        if !matches!(self.peek_at(offset), Token::Identifier(name) if name == "base") {
            return false;
        }
        let mut lookahead = offset + 1;
        while Self::is_declaration_modifier_token(self.peek_at(lookahead)) {
            lookahead += 1;
        }
        matches!(self.peek_at(lookahead), Token::Class)
    }

    /// Recognizes a `const` that opens a member callable declaration (Static
    /// Evaluation §15.4). `const _field` and `const mut _field` keep the retired
    /// field form, which the member parsers still reject.
    fn is_member_const_modifier_start(&self) -> bool {
        matches!(self.peek(), Token::Const) && !matches!(self.peek_at(1), Token::FieldIdentifier(_)) && !self.at_contextual_word_at(1, "mut")
    }

    /// Recognizes a field or storage declaration at the start of an `impl` or
    /// `trait` body member. A `const` that opens a callable is not storage.
    fn is_field_or_storage_start(&self) -> bool {
        matches!(self.peek(), Token::Let | Token::FieldIdentifier(_)) || (matches!(self.peek(), Token::Const) && !self.is_member_const_modifier_start())
    }

    fn is_declaration_modifier_token(token: &Token) -> bool {
        matches!(
            token,
            Token::Final
                | Token::Abstract
                | Token::Sealed
                | Token::Const
                | Token::Native
                | Token::Foreign
                | Token::Intrinsic
                | Token::Primitive
                | Token::Private
                | Token::Protected
                | Token::Module
                | Token::Package
                | Token::Internal
        )
    }

    /// Recognizes a module-function declaration prefix without consuming it.
    /// `const` is included here rather than in `is_modifier_start`, since a
    /// plain `const name = value` remains a binding declaration.
    fn is_module_function_start(&self) -> bool {
        let mut lookahead = 0;
        loop {
            match self.peek_at(lookahead) {
                Token::Fn => return true,
                token if Self::is_declaration_modifier_token(token) => lookahead += 1,
                _ => return false,
            }
        }
    }

    /// Recognizes an ordinary or modified `data` declaration without
    /// consuming it. This disambiguates `const data Name` from a
    /// `const name = value` binding.
    fn is_data_declaration_start(&self) -> bool {
        let mut lookahead = 0;
        loop {
            match self.peek_at(lookahead) {
                Token::Data => return true,
                token if Self::is_declaration_modifier_token(token) => lookahead += 1,
                _ => return false,
            }
        }
    }

    fn function_not_top_level_error(&self) -> SyntaxError {
        let mut lookahead = 0;
        while Self::is_declaration_modifier_token(self.peek_at(lookahead)) {
            lookahead += 1;
        }
        let keyword = if matches!(self.peek_at(lookahead), Token::Fn) {
            &self.tokens[self.pos + lookahead]
        } else {
            &self.tokens[self.pos]
        };
        SyntaxError {
            kind: SyntaxErrorKind::Message("declaration.fn-not-top-level: function declarations are only allowed at module top level".to_string()),
            range: keyword.start..keyword.end,
        }
    }

    /// `module` is both a visibility modifier in declaration prefixes and the
    /// current-module expression. At top level, treat it as an expression
    /// unless the following modifier sequence ends in a declaration keyword.
    fn module_expression_starts_here(&self) -> bool {
        if !matches!(self.peek(), Token::Module) {
            return false;
        }
        let mut lookahead = 0;
        while Self::is_declaration_modifier_token(self.peek_at(lookahead)) || self.is_class_base_modifier_at(lookahead) {
            lookahead += 1;
        }
        !matches!(
            self.peek_at(lookahead),
            Token::Class | Token::Data | Token::Trait | Token::Impl | Token::TypeKw | Token::Fn
        )
    }

    fn parse_declaration_modifiers(&mut self) -> ParserResult<ParsedModifiers> {
        let mut modifiers = ParsedModifiers::default();
        loop {
            if self.is_member_name_lookahead() {
                break;
            }
            match self.peek() {
                Token::Private => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.visibility_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_visibility: multiple visibility modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.final_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'final'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.const_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'const'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.implementation_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message(
                                "modifier.order: visibility modifier must precede implementation modifier (e.g. 'private native')".to_string(),
                            ),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.visibility = Visibility::Private;
                    modifiers.visibility_range = Some(range);
                }
                Token::Protected => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.visibility_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_visibility: multiple visibility modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.final_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'final'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.const_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'const'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.implementation_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message(
                                "modifier.order: visibility modifier must precede implementation modifier (e.g. 'protected native')".to_string(),
                            ),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.visibility = Visibility::Protected;
                    modifiers.visibility_range = Some(range);
                }
                Token::Module => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.visibility_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_visibility: multiple visibility modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.final_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'final'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.const_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'const'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.implementation_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message(
                                "modifier.order: visibility modifier must precede implementation modifier (e.g. 'module native')".to_string(),
                            ),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.visibility = Visibility::Module;
                    modifiers.visibility_range = Some(range);
                }
                Token::Package => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.visibility_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_visibility: multiple visibility modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.final_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'final'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.const_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'const'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.implementation_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message(
                                "modifier.order: visibility modifier must precede implementation modifier (e.g. 'package native')".to_string(),
                            ),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.visibility = Visibility::Package;
                    modifiers.visibility_range = Some(range);
                }
                Token::Internal => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.visibility_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_visibility: multiple visibility modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.final_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'final'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.const_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'const'".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.implementation_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message(
                                "modifier.order: visibility modifier must precede implementation modifier (e.g. 'internal native')".to_string(),
                            ),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.visibility = Visibility::Internal;
                    modifiers.visibility_range = Some(range);
                }
                Token::Final => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.final_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_final: duplicate 'final' modifier".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.const_range.is_some() || modifiers.implementation_range.is_some() || modifiers.primitive_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: 'final' must precede 'const', implementation, and primitive modifiers".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.is_final = true;
                    modifiers.final_range = Some(range);
                }
                Token::Abstract => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.abstract_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_abstract: duplicate 'abstract' modifier".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.is_abstract = true;
                    modifiers.abstract_range = Some(range);
                }
                Token::Sealed => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.sealed_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_sealed: duplicate 'sealed' modifier".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.is_sealed = true;
                    modifiers.sealed_range = Some(range);
                }
                Token::Identifier(name) if name == "base" && self.is_class_base_modifier_at(0) => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.base_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_base: duplicate 'base' modifier".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.is_base = true;
                    modifiers.base_range = Some(range);
                }
                Token::Const => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.const_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_const: duplicate 'const' modifier".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    if modifiers.implementation_range.is_some() || modifiers.primitive_range.is_some() {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: 'const' must precede implementation and primitive modifiers".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.is_const = true;
                    modifiers.const_range = Some(range);
                }
                Token::Native => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.primitive_range.is_some() {
                        // `primitive` already implies `native`; an explicit `native` may only precede it.
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: 'native' must precede 'primitive', which already implies it".to_string()),
                            range: start..self.prev_end,
                        });
                        continue;
                    }
                    if modifiers.implementation == ImplementationKind::Intrinsic {
                        // FIN-INTRINSIC-NATIVE: `intrinsic native` combination is legal.
                        modifiers.implementation = ImplementationKind::Native;
                        modifiers.implementation_range = Some(range);
                    } else if modifiers.implementation_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_implementation: multiple implementation modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    } else {
                        modifiers.implementation = ImplementationKind::Native;
                        modifiers.implementation_range = Some(range);
                    }
                }
                Token::Foreign => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.implementation_range.is_some() || modifiers.is_intrinsic {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_implementation: multiple implementation modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.implementation = ImplementationKind::Foreign;
                    modifiers.implementation_range = Some(range);
                }
                Token::Intrinsic => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.implementation == ImplementationKind::Native {
                        self.errors.push(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.order: 'intrinsic' must precede 'native'".to_string()),
                            range: start..self.prev_end,
                        });
                    } else if modifiers.intrinsic_range.is_some() || modifiers.implementation_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_implementation: multiple implementation modifiers are not allowed".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.is_intrinsic = true;
                    modifiers.intrinsic_range = Some(range);
                    if modifiers.implementation != ImplementationKind::Native {
                        modifiers.implementation = ImplementationKind::Intrinsic;
                        modifiers.implementation_range = Some(range);
                    }
                }
                Token::Primitive => {
                    let start = self.cur_start();
                    self.bump();
                    let range = (start..self.prev_end).into();
                    if modifiers.primitive_range.is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("modifier.duplicate_primitive: duplicate 'primitive' modifier".to_string()),
                            range: start..self.prev_end,
                        });
                    }
                    modifiers.is_primitive = true;
                    modifiers.primitive_range = Some(range);
                    // `primitive` implies `native`, so it fills the implementation slot.
                    match modifiers.implementation {
                        ImplementationKind::Telos | ImplementationKind::Intrinsic => {
                            modifiers.implementation = ImplementationKind::Native;
                            modifiers.implementation_range = Some(range);
                        }
                        // An explicit `native primitive` is redundant but accepted.
                        ImplementationKind::Native => {}
                        ImplementationKind::Foreign => {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message(
                                    "modifier.duplicate_implementation: 'primitive' implies 'native' and cannot combine with 'foreign'".to_string(),
                                ),
                                range: start..self.prev_end,
                            });
                        }
                    }
                }
                _ => break,
            }
        }
        // Canonical order: visibility, final, const, intrinsic, implementation,
        // then class-only modifiers (abstract, base, sealed), then `class`.
        for (class_only, name) in [
            (modifiers.abstract_range, "abstract"),
            (modifiers.base_range, "base"),
            (modifiers.sealed_range, "sealed"),
        ] {
            let Some(class_only) = class_only else {
                continue;
            };
            let misplaced = [
                modifiers.visibility_range,
                modifiers.final_range,
                modifiers.const_range,
                modifiers.intrinsic_range,
                modifiers.implementation_range,
                modifiers.primitive_range,
            ]
            .into_iter()
            .flatten()
            .any(|earlier| earlier.start > class_only.start);
            if misplaced {
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::Message(format!(
                        "modifier.order: '{name}' must follow visibility, final, const, intrinsic, and implementation modifiers"
                    )),
                    range: class_only.start..class_only.end,
                });
            }
        }
        if let (Some(visibility), Some(is_final)) = (modifiers.visibility_range, modifiers.final_range)
            && is_final.start < visibility.start
        {
            self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'final'".to_string()),
                range: is_final.start..is_final.end,
            });
        }
        if let (Some(is_final), Some(is_const)) = (modifiers.final_range, modifiers.const_range)
            && is_const.start < is_final.start
        {
            self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::Message("modifier.order: 'final' must precede 'const'".to_string()),
                range: is_const.start..is_const.end,
            });
        }
        if let (Some(visibility), Some(is_const)) = (modifiers.visibility_range, modifiers.const_range)
            && is_const.start < visibility.start
        {
            self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::Message("modifier.order: visibility modifier must precede 'const'".to_string()),
                range: is_const.start..is_const.end,
            });
        }
        Ok(modifiers)
    }

    /// Parses the optional trailing contextual `deriving` clause that follows a
    /// declaration body on the same line.
    ///
    /// `deriving` is trailing-only (`docs/spec/next/attributes/syntax-and-migration.md`
    /// "Derivation clause position"): `data p(x: Int) deriving (Eq, Hash)`,
    /// `class C { ... } deriving Init`. The retired header position is not
    /// accepted at all; it surfaces as an ordinary parse error. The clause must
    /// begin on the line that closes the body, so a following statement is
    /// never captured.
    ///
    /// A single derivation may be bare (`deriving Eq`); two or more must be
    /// parenthesized. The parenthesized list is an unordered duplicate-free set
    /// (ATTR-DERIVATION-SET): a syntactically repeated path is reported as
    /// `attr.deriving.duplicate` (recoverable; the duplicate is dropped).
    /// A second trailing clause is `attr.deriving.repeated-clause`.
    ///
    /// # Errors
    ///
    /// Returns an error for a malformed derivation path, a missing `)`, or a
    /// bare comma-separated list (`attr.deriving.unparenthesized-list`).
    fn parse_optional_deriving_clause(&mut self) -> ParserResult<(Vec<crate::ast::DerivationSyntax>, Option<SourceRange>)> {
        if !self.at_contextual_word("deriving") {
            return Ok((Vec::new(), None));
        }
        let deriving_range: SourceRange = (self.cur_start()..self.tokens[self.pos].end).into();
        self.bump();
        self.skip_newlines();
        let parenthesized = self.eat(&Token::LParen);
        let mut derivations = Vec::new();
        loop {
            self.skip_newlines();
            let start = self.cur_start();
            let root = self.expect_identifier(&["derivation name"])?;
            let root_range: SourceRange = (start..self.prev_end).into();
            let mut members = Vec::new();
            let mut end = self.prev_end;
            while self.eat(&Token::Dot) {
                let member_start = self.cur_start();
                let name = self.expect_identifier(&["derivation path segment"])?;
                end = self.prev_end;
                members.push(crate::ast::PathSegment {
                    name,
                    range: (member_start..self.prev_end).into(),
                });
            }
            let range: SourceRange = (start..end).into();
            let derivation = crate::ast::DerivationSyntax {
                target: crate::ast::StaticSymbolRef {
                    root,
                    root_range,
                    members,
                    range,
                },
                range,
            };
            if derivations
                .iter()
                .any(|existing: &crate::ast::DerivationSyntax| same_derivation_path(&existing.target, &derivation.target))
            {
                self.errors.push(SyntaxError {
                    kind: SyntaxErrorKind::DuplicateDerivation {
                        name: derivation_path_text(&derivation.target),
                    },
                    range: range.start..range.end,
                });
            } else {
                derivations.push(derivation);
            }
            if !parenthesized {
                if matches!(self.peek(), Token::Comma) {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::UnparenthesizedDerivationList,
                        range: deriving_range.start..self.tokens[self.pos].end,
                    });
                }
                break;
            }
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            // Trailing comma before `)`, as other parenthesized lists allow.
            self.skip_newlines();
            if matches!(self.peek(), Token::RParen) {
                break;
            }
        }
        if parenthesized {
            self.skip_newlines();
            self.expect(&Token::RParen, &["\")\""])?;
        }
        if self.at_contextual_word("deriving") {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::RepeatedDerivingClause,
                range: self.cur_start()..self.tokens[self.pos].end,
            });
        }
        Ok((derivations, Some(deriving_range)))
    }

    /// Parses an optional run of class-header attributes, then the class
    /// declaration itself.
    ///
    /// This is the class-header decorator position `ClassDef::attributes`'s
    /// own doc calls "reserved for a future class-level decorator" — U-ANNOT-
    /// LAYOUT is that future. A header attribute binds to the whole class,
    /// distinct from a class-*body* member attribute
    /// ([`Self::parse_class_body`]'s `pending_attrs` loop), and from the
    /// standalone `@invariant(...)` carve-out (DEC-ANNOT-B), which is
    /// body-position only. Newlines between a header attribute and the
    /// following `class` keyword (or a subsequent header attribute) are
    /// tolerated, mirroring the body-position attribute loop's own
    /// newline-tolerance.
    ///
    /// # Errors
    ///
    /// Returns an error if a header attribute, the class name, braces, or any
    /// member is malformed, or the trailing `deriving` clause is malformed.
    fn parse_class(&mut self, mut header_attrs: Vec<Attribute>, modifiers: ParsedModifiers) -> ParserResult<Statement> {
        if modifiers.is_sealed && !modifiers.is_base {
            let range = modifiers.sealed_range.unwrap_or_else(|| (self.cur_start()..self.tokens[self.pos].end).into());
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("modifier.sealed_requires_base: 'sealed' is only valid with 'base'".to_string()),
                range: range.start..range.end,
            });
        }
        if modifiers.is_abstract && !modifiers.is_base {
            let range = modifiers.abstract_range.unwrap_or_else(|| (self.cur_start()..self.tokens[self.pos].end).into());
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("modifier.abstract_requires_base: 'abstract' is only valid with 'base'".to_string()),
                range: range.start..range.end,
            });
        }
        while matches!(self.peek(), Token::At) {
            self.parse_attribute_into(&mut header_attrs)?;
            self.skip_newlines();
        }
        let start = [
            modifiers.export_range,
            modifiers.abstract_range,
            modifiers.base_range,
            modifiers.sealed_range,
            modifiers.implementation_range,
            modifiers.primitive_range,
        ]
        .into_iter()
        .flatten()
        .map(|range| range.start)
        .min()
        .unwrap_or_else(|| self.cur_start());
        self.expect(&Token::Class, &["\"class\""])?;
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["identifier"])?;
        let name_range = (name_start..self.prev_end).into();

        // The class body is mandatory unless a primary header is present, so
        // once the declaration name has been consumed, newlines before the next
        // header component are formatting.
        self.skip_newlines();
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::NominalDeclaration)?;

        self.skip_newlines();
        let primary_header = self.parse_optional_class_primary_header(&modifiers)?;

        // Save position right after the primary header so a bodyless class
        // does not swallow the statement-terminating newline before the next
        // top-level declaration.
        let after_header_pos = self.pos;
        let after_header_prev_end = self.prev_end;

        // Superclass clause: `is` is Token::Is keyword (PDR-0030).
        // Grammar: `class` IDENT GENERIC_PARAMS? PRIMARY_HEADER? (`is` TYPE_FORM (`.` IDENT)? `(` ARGS `)`)? WHERE_CLAUSE? (`{` … `}`)?
        self.skip_newlines();
        let (superclass, superclass_delegation) = if matches!(self.peek(), Token::Is) {
            self.bump(); // 'is'
            self.skip_newlines();
            let ty = self.parse_type_annotation()?;
            let delegation = if matches!(self.peek(), Token::Dot | Token::LParen) {
                if primary_header.is_none() {
                    let err_start = self.cur_start();
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(
                            "class.header_super_required: superclass constructor arguments `is Parent(...)` are only allowed on primary-header classes"
                                .to_string(),
                        ),
                        range: err_start..self.tokens[self.pos].end,
                    });
                }
                Some(self.parse_superclass_delegation()?)
            } else {
                None
            };
            (Some(ty), delegation)
        } else {
            self.pos = after_header_pos;
            self.prev_end = after_header_prev_end;
            (None, None)
        };

        let before_where_pos = self.pos;
        let before_where_prev_end = self.prev_end;
        self.skip_newlines();

        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            self.pos = before_where_pos;
            self.prev_end = before_where_prev_end;
            None
        };

        let before_body_pos = self.pos;
        let before_body_prev_end = self.prev_end;
        self.skip_newlines();

        let (members, body_attrs, invariants, associated_type_data, has_body) = if primary_header.is_some() && !matches!(self.peek(), Token::LBrace) {
            self.pos = before_body_pos;
            self.prev_end = before_body_prev_end;
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), false)
        } else {
            self.expect(&Token::LBrace, &["\"{\""])?;
            let previous_class_context = self.in_class_body;
            self.in_class_body = true;
            let body = self.parse_class_body();
            self.in_class_body = previous_class_context;
            let (members, body_attrs, invariants, associated_type_data) = body?;
            self.expect(&Token::RBrace, &["\"}\""])?;
            (members, body_attrs, invariants, associated_type_data, true)
        };
        let (derivations, deriving_range) = self.parse_optional_deriving_clause()?;

        if primary_header.is_some() {
            if let Some(init_deriving) = derivations.iter().find(|d| d.target.leaf_name() == "Init") {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "class.header_conflicts_with_init: 'deriving Init' cannot be combined with a primary class header".to_string(),
                    ),
                    range: init_deriving.range.start..init_deriving.range.end,
                });
            }
            if let Some(conflict) = members.iter().find(|member| {
                matches!(
                    member,
                    ClassMember::Initializer(init)
                        if matches!(&init.factory, InitializerFactorySyntax::Primary { .. })
                )
            }) {
                let r = conflict.range();
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "class.header_conflicts_with_init: explicit `init Self(...)` cannot be combined with a primary class header".to_string(),
                    ),
                    range: r.start..r.end,
                });
            }
        }

        let range = (start..self.prev_end).into();
        // `body_attrs` is always empty today (`parse_class_body`'s own doc:
        // no body-position grammar produces a class-level attribute); header
        // attributes are the sole real source of `ClassDef::attributes`.
        // Concatenating rather than overwriting keeps this call site correct
        // if a body-position source is ever added later.
        header_attrs.extend(body_attrs);
        Ok(Statement::Class(ClassDef {
            name,
            export_range: modifiers.export_range,
            generic_parameters,
            superclass,
            primary_header,
            superclass_delegation,
            has_body,
            derivations,
            deriving_range,
            where_clause,
            associated_type_data,
            members,
            attributes: header_attrs,
            invariants,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            is_primitive: modifiers.is_primitive,
            is_abstract: modifiers.is_abstract,
            abstract_range: modifiers.abstract_range,
            is_base: modifiers.is_base,
            base_range: modifiers.base_range,
            is_sealed: modifiers.is_sealed,
            sealed_range: modifiers.sealed_range,
            range,
            name_range,
        }))
    }

    fn parse_optional_class_primary_header(&mut self, modifiers: &ParsedModifiers) -> ParserResult<Option<ClassPrimaryHeaderSyntax>> {
        let vis_start = self.cur_start();
        let (constructor_visibility, constructor_visibility_range) = match self.peek() {
            Token::Private => {
                self.bump();
                (Visibility::Private, Some((vis_start..self.prev_end).into()))
            }
            Token::Protected => {
                self.bump();
                (Visibility::Protected, Some((vis_start..self.prev_end).into()))
            }
            Token::Module => {
                self.bump();
                (Visibility::Module, Some((vis_start..self.prev_end).into()))
            }
            Token::Package => {
                self.bump();
                (Visibility::Package, Some((vis_start..self.prev_end).into()))
            }
            Token::Internal => {
                self.bump();
                (Visibility::Internal, Some((vis_start..self.prev_end).into()))
            }
            Token::LParen => (Visibility::Public, None),
            _ => return Ok(None),
        };

        self.skip_newlines();
        if matches!(
            self.peek(),
            Token::Private | Token::Protected | Token::Module | Token::Package | Token::Internal
        ) {
            let dup_start = self.cur_start();
            self.bump();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "class.constructor_visibility.duplicate: multiple primary-constructor visibility modifiers are not allowed".to_string(),
                ),
                range: dup_start..self.prev_end,
            });
        }
        if !matches!(self.peek(), Token::LParen) {
            return Err(self.error_here(strs(&["\"(\""])));
        }

        if constructor_visibility == Visibility::Protected && !modifiers.is_base {
            let r: SourceRange = constructor_visibility_range.unwrap_or_else(|| (vis_start..self.prev_end).into());
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "visibility.protected_requires_base: 'protected' primary constructor is only valid on 'base' classes".to_string(),
                ),
                range: r.start..r.end,
            });
        }
        if modifiers.is_abstract && matches!(constructor_visibility, Visibility::Public | Visibility::Private) {
            let r = constructor_visibility_range.unwrap_or_else(|| (self.cur_start()..self.tokens[self.pos].end).into());
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "class.abstract_constructor_visibility: primary constructor on 'abstract base' class must be 'protected', 'module', 'package', or 'internal'".to_string(),
                ),
                range: r.start..r.end,
            });
        }

        let header_start = constructor_visibility_range.map_or_else(|| self.cur_start(), |r| r.start);
        self.expect(&Token::LParen, &["\"(\""])?;
        self.skip_newlines();
        let mut entries = Vec::new();
        if !self.eat(&Token::RParen) {
            loop {
                self.skip_newlines();
                let mut attrs = Vec::new();
                while matches!(self.peek(), Token::At) {
                    self.parse_attribute_into(&mut attrs)?;
                    self.skip_newlines();
                }
                let entry_start = self.cur_start();

                if matches!(self.peek(), Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk) {
                    if let Some(first) = attrs.first() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::AttributeOnExpansion,
                            range: first.range.start..self.tokens[self.pos].end,
                        });
                    }
                    let mode = if self.eat(&Token::TripleAsterisk) {
                        ExpansionMode::Complete
                    } else if self.eat(&Token::DoubleAsterisk) {
                        ExpansionMode::Labeled
                    } else {
                        self.bump();
                        ExpansionMode::Positional
                    };
                    self.skip_newlines();
                    if matches!(self.peek(), Token::Super) {
                        self.bump();
                        let entry_range = (entry_start..self.prev_end).into();
                        entries.push(ClassHeaderEntrySyntax::SuperForward { mode, range: entry_range });
                    } else {
                        let source = self.parse_type_annotation()?;
                        let entry_range = (entry_start..self.prev_end).into();
                        entries.push(ClassHeaderEntrySyntax::ShapeExpansion {
                            mode,
                            source,
                            range: entry_range,
                        });
                    }
                } else {
                    // Optional visibility modifier
                    let mut entry_vis: Option<(Visibility, SourceRange)> = None;
                    let vs = self.cur_start();
                    let v = match self.peek() {
                        Token::Private => Some(Visibility::Private),
                        Token::Protected => Some(Visibility::Protected),
                        Token::Module => Some(Visibility::Module),
                        Token::Package => Some(Visibility::Package),
                        Token::Internal => Some(Visibility::Internal),
                        _ => None,
                    };
                    if let Some(vis) = v {
                        self.bump();
                        entry_vis = Some((vis, (vs..self.prev_end).into()));
                        self.skip_newlines();
                    }

                    // Optional `let` non-stored constructor parameter
                    let is_let = self.eat(&Token::Let);
                    if is_let {
                        self.skip_newlines();
                        if entry_vis.is_some() {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message(
                                    "class.header_let_modifier_invalid: 'let' header parameter cannot carry a visibility modifier".to_string(),
                                ),
                                range: entry_start..self.prev_end,
                            });
                        }
                    }

                    // Optional contextual `mut`
                    let is_mut = if matches!(self.peek(), Token::Identifier(s) if s == "mut")
                        && !matches!(self.peek_at(1), Token::Colon | Token::Comma | Token::RParen | Token::Equal)
                    {
                        self.bump();
                        self.skip_newlines();
                        if is_let {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("class.header_let_modifier_invalid: 'let' header parameter cannot be 'mut'".to_string()),
                                range: entry_start..self.prev_end,
                            });
                        }
                        true
                    } else {
                        false
                    };

                    // Optional positional marker `_`
                    let is_positional = self.eat(&Token::Underscore);
                    if is_positional {
                        self.skip_newlines();
                    }

                    let name_start = self.cur_start();
                    let name = match self.peek().clone() {
                        Token::Identifier(n) | Token::FieldIdentifier(n) => {
                            self.bump();
                            n
                        }
                        _ => return Err(self.error_here(strs(&["parameter name"]))),
                    };
                    let name_range: SourceRange = (name_start..self.prev_end).into();
                    self.skip_newlines();

                    // Optional `via _backing`
                    let via_backing = if matches!(self.peek(), Token::Identifier(s) if s == "via") {
                        let via_start = self.cur_start();
                        self.bump();
                        self.skip_newlines();
                        if is_let {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("class.header_let_modifier_invalid: 'let' header parameter cannot carry 'via'".to_string()),
                                range: via_start..self.prev_end,
                            });
                        }
                        let backing_start = self.cur_start();
                        let backing = match self.peek().clone() {
                            Token::Identifier(n) | Token::FieldIdentifier(n) => {
                                self.bump();
                                n
                            }
                            Token::Underscore => {
                                self.bump();
                                "_".to_string()
                            }
                            _ => return Err(self.error_here(strs(&["backing field name"]))),
                        };
                        let backing_range = (backing_start..self.prev_end).into();
                        self.skip_newlines();
                        Some((backing, backing_range))
                    } else {
                        None
                    };

                    self.expect(&Token::Colon, &["\":\""])?;
                    self.skip_newlines();
                    let ty = self.parse_type_annotation()?;
                    self.skip_newlines();
                    let default = if self.eat(&Token::Equal) {
                        self.skip_newlines();
                        Some(self.parse_expr()?)
                    } else {
                        None
                    };
                    let entry_range = (entry_start..self.prev_end).into();

                    if is_let {
                        entries.push(ClassHeaderEntrySyntax::LetParam {
                            is_positional,
                            name,
                            name_range,
                            ty,
                            default,
                            attributes: attrs,
                            range: entry_range,
                        });
                    } else if name.starts_with('_') && name.len() > 1 && entry_vis.is_none() && via_backing.is_none() {
                        entries.push(ClassHeaderEntrySyntax::RawField {
                            is_mut,
                            is_positional,
                            name,
                            name_range,
                            ty,
                            default,
                            attributes: attrs,
                            range: entry_range,
                        });
                    } else {
                        let vis = entry_vis.map_or(Visibility::Public, |(v, _)| v);
                        if vis == Visibility::Protected && !modifiers.is_base {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("visibility.protected_requires_base: 'protected' header property requires 'base'".to_string()),
                                range: entry_range.start..entry_range.end,
                            });
                        }
                        entries.push(ClassHeaderEntrySyntax::StoredProperty {
                            visibility: vis,
                            is_mut,
                            is_positional,
                            name,
                            name_range,
                            via_backing,
                            ty,
                            default,
                            attributes: attrs,
                            range: entry_range,
                        });
                    }
                }

                self.skip_newlines();
                if self.eat(&Token::Comma) {
                    self.skip_newlines();
                    if self.eat(&Token::RParen) {
                        break;
                    }
                    continue;
                }
                self.expect(&Token::RParen, &["\")\"", "\",\""])?;
                break;
            }
        }

        let range = (header_start..self.prev_end).into();
        Ok(Some(ClassPrimaryHeaderSyntax {
            constructor_visibility,
            constructor_visibility_range,
            entries,
            range,
        }))
    }

    fn parse_superclass_delegation(&mut self) -> ParserResult<SuperclassDelegationSyntax> {
        let start = self.cur_start();
        let named_initializer = if self.eat(&Token::Dot) {
            self.skip_newlines();
            let ns = self.cur_start();
            let name = self.expect_identifier(&["initializer name"])?;
            Some((name, (ns..self.prev_end).into()))
        } else {
            None
        };
        self.skip_newlines();
        self.expect(&Token::LParen, &["\"(\""])?;
        self.skip_newlines();
        let mut arguments = Vec::new();
        if !self.eat(&Token::RParen) {
            loop {
                self.skip_newlines();
                let arg_start = self.cur_start();
                if matches!(self.peek(), Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk) {
                    let mode = if self.eat(&Token::TripleAsterisk) {
                        ExpansionMode::Complete
                    } else if self.eat(&Token::DoubleAsterisk) {
                        ExpansionMode::Labeled
                    } else {
                        self.bump();
                        ExpansionMode::Positional
                    };
                    self.skip_newlines();
                    self.expect(&Token::Super, &["\"super\""])?;
                    arguments.push(SuperclassDelegationArg::SuperForward {
                        mode,
                        range: (arg_start..self.prev_end).into(),
                    });
                } else if matches!(self.peek(), Token::Underscore) && matches!(self.peek_at(1), Token::Comma | Token::RParen | Token::Newline) {
                    self.bump();
                    arguments.push(SuperclassDelegationArg::ExplicitDefault((arg_start..self.prev_end).into()));
                } else {
                    let arg = if let Token::Identifier(label) = self.peek().clone()
                        && matches!(self.peek_at(1), Token::Colon)
                    {
                        let label_start = self.cur_start();
                        self.bump();
                        let label_range: SourceRange = (label_start..self.prev_end).into();
                        self.bump(); // ':'
                        self.skip_newlines();
                        let value = self.parse_expr()?;
                        let range = (label_start..self.prev_end).into();
                        PackItem::Labeled {
                            label: PackLabel::Static {
                                text: label,
                                range: label_range,
                            },
                            value,
                            range,
                        }
                    } else {
                        let expr = self.parse_expr()?;
                        let range = (arg_start..self.prev_end).into();
                        PackItem::Positional { expr, range }
                    };
                    arguments.push(SuperclassDelegationArg::Argument(arg));
                }
                self.skip_newlines();
                if self.eat(&Token::Comma) {
                    self.skip_newlines();
                    if self.eat(&Token::RParen) {
                        break;
                    }
                    continue;
                }
                self.expect(&Token::RParen, &["\")\"", "\",\""])?;
                break;
            }
        }
        Ok(SuperclassDelegationSyntax {
            named_initializer,
            arguments,
            range: (start..self.prev_end).into(),
        })
    }

    /// Parses the members of a class body up to the closing `}`.
    ///
    /// Blank lines are ignored; each member is a method, getter, setter, or
    /// constructor. A member may be preceded by zero or more `@name(args…)`
    /// attributes, which are collected and attached to the member that
    /// immediately follows them (`annotations-legality-grammar.md`'s
    /// `class-member := attribute* [static] member-decl`) — except a
    /// standalone `@invariant(...)`, a one-off parse-time carve-out
    /// (DEC-ANNOT-B) that is diverted straight into the returned
    /// `invariants` list instead of binding to any member. This class-level
    /// `attributes`/`invariants` split mirrors [`ClassDef`]'s own fields; the
    /// caller assembles the final `ClassDef` from all three return values.
    ///
    /// # Errors
    ///
    /// Returns an error on a malformed member, a malformed attribute, an
    /// attribute with nothing following it to attach to (`attr.dangling`), or
    /// if end-of-file is reached before the closing brace.
    fn parse_class_body(&mut self) -> ParserResult<ClassBodyParts> {
        let mut members = Vec::new();
        let mut associated_type_data = Vec::new();
        // No surface grammar attaches an attribute to the class header
        // itself yet (only to a following member, or `@invariant`'s
        // standalone carve-out below) — this is always empty today, reserved
        // for a future class-level decorator (`ClassDef::attributes`'s own
        // doc).
        let class_attributes: Vec<Attribute> = Vec::new();
        let mut class_invariants = Vec::new();
        let mut pending_attrs: Vec<Attribute> = Vec::new();
        loop {
            self.skip_newlines();
            if let Some(variant_attr) = pending_attrs.iter().find(|a| a.name == "variant") {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::ClassVariantMarkerRetired,
                    range: variant_attr.range.start..variant_attr.range.end,
                });
            }
            match self.peek() {
                Token::RBrace if pending_attrs.is_empty() => break,
                Token::RBrace => return Err(self.dangling_attribute_error(&pending_attrs)),
                Token::Eof if !pending_attrs.is_empty() => return Err(self.dangling_attribute_error(&pending_attrs)),
                Token::At => {
                    let attr = self.parse_attribute()?;
                    self.skip_newlines();
                    let Some(attr) = attr else {
                        continue;
                    };
                    // DEC-ANNOT-B (annotations-legality-grammar.md,
                    // U-ANNOT-CONTRACTS plan §3.1): `@invariant` alone has no
                    // following member to bind to — it stands as its own
                    // class-body item. This `if` is the *only* place any
                    // attribute skips the ordinary "binds to the next member"
                    // rule; do not generalize it to other attribute names.
                    if attr.name == "invariant" {
                        if attr.args.len() != 1 {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("@invariant expects exactly one predicate argument".to_string()),
                                range: attr.range.start..attr.range.end,
                            });
                        }
                        let predicate = attr.args.into_iter().next().unwrap();
                        class_invariants.push((predicate, attr.range));
                        continue;
                    }
                    pending_attrs.push(attr);
                    continue;
                }
                Token::Eof => return Err(self.error_here(strs(&["\"}\""]))),
                _ => {}
            }
            if self.is_data_declaration_start() || (matches!(self.peek(), Token::TypeKw) && matches!(self.peek_next(), Token::Data)) {
                let attrs = std::mem::take(&mut pending_attrs);
                let modifiers = if self.is_data_declaration_start() {
                    self.parse_declaration_modifiers()?
                } else {
                    ParsedModifiers::default()
                };
                let statement = if matches!(self.peek(), Token::Data) {
                    self.parse_data(attrs, modifiers)?
                } else {
                    self.parse_retired_type_data(attrs, modifiers)?
                };
                let Statement::Data(declaration) = statement else {
                    unreachable!("data parsing always returns a data declaration")
                };
                associated_type_data.push(declaration);
                continue;
            }
            let mut member = self.parse_class_member()?;
            if !pending_attrs.is_empty() {
                self.attach_attrs(&mut member, std::mem::take(&mut pending_attrs))?;
            }
            self.check_class_member_const_placement(&member);
            members.push(member);
        }
        Ok((members, class_attributes, class_invariants, associated_type_data))
    }

    /// Parses a retired `type data` declaration as ordinary `data`, reporting `data.retired-type-data` at the `type` keyword.
    ///
    /// A bodiless `intrinsic type data` is the pack and row domain facade (`TypePack`, `RecordFields`, ...). Its
    /// replacement is owned by the classifier plan (P1 T10), so it parses without the retirement diagnostic and is
    /// marked [`AlgebraicDef::domain_facade`] until that plan deletes the facades.
    fn parse_retired_type_data(&mut self, mut header_attrs: Vec<Attribute>, modifiers: ParsedModifiers) -> ParserResult<Statement> {
        while matches!(self.peek(), Token::At) {
            self.parse_attribute_into(&mut header_attrs)?;
            self.skip_newlines();
        }
        let kw_start = self.cur_start();
        self.expect(&Token::TypeKw, &["\"type\""])?;
        let type_range = kw_start..self.prev_end;
        self.skip_newlines();
        let mut fix_end = type_range.end;
        let gap_start = type_range.end.saturating_sub(self.offset);
        let gap_end = self.cur_start().saturating_sub(self.offset);
        if let Some(gap) = self.source.get(gap_start..gap_end) {
            for (relative_start, ch) in gap.char_indices() {
                if matches!(ch, ' ' | '\t') {
                    fix_end = type_range.end + relative_start + ch.len_utf8();
                } else {
                    break;
                }
            }
        }
        let fix_range = kw_start..fix_end;
        let mut statement = self.parse_data_inner(header_attrs, modifiers, kw_start)?;
        match &mut statement {
            Statement::Data(definition) if matches!(definition.shape, AlgebraicShapeSyntax::IntrinsicFacade(_)) => {
                definition.domain_facade = true;
            }
            _ => self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::RetiredTypeData { fix_range },
                range: type_range,
            }),
        }
        Ok(statement)
    }

    fn parse_data(&mut self, mut header_attrs: Vec<Attribute>, modifiers: ParsedModifiers) -> ParserResult<Statement> {
        while matches!(self.peek(), Token::At) {
            self.parse_attribute_into(&mut header_attrs)?;
            self.skip_newlines();
        }
        let kw_start = self.cur_start();
        self.parse_data_inner(header_attrs, modifiers, kw_start)
    }

    fn parse_data_inner(&mut self, header_attrs: Vec<Attribute>, modifiers: ParsedModifiers, kw_start: usize) -> ParserResult<Statement> {
        let start = [modifiers.export_range, modifiers.const_range, modifiers.implementation_range]
            .into_iter()
            .flatten()
            .map(|range| range.start)
            .min()
            .unwrap_or(kw_start);
        self.expect(&Token::Data, &["\"data\""])?;
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["identifier"])?;
        let name_range = (name_start..self.prev_end).into();

        self.skip_newlines_if_followed_by(&Token::Less);
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::NominalDeclaration)?;

        let _ = self.skip_newlines_if_followed_by(&Token::Private)
            || self.skip_newlines_if_followed_by(&Token::Module)
            || self.skip_newlines_if_followed_by(&Token::Package)
            || self.skip_newlines_if_followed_by(&Token::Internal);
        let (constructor_visibility, constructor_visibility_range) = self.parse_data_constructor_visibility()?;

        self.skip_newlines_if_followed_by(&Token::Where);
        let mut where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        self.skip_newlines_if_followed_by(&Token::LParen);
        self.skip_newlines_if_followed_by(&Token::LBrace);

        let shape = if matches!(self.peek(), Token::LParen) {
            let shape = self.parse_data_tuple_shape(constructor_visibility, constructor_visibility_range)?;
            self.skip_newlines_if_followed_by(&Token::Where);
            if where_clause.is_none() && matches!(self.peek(), Token::Where) {
                where_clause = Some(self.parse_where_clause()?);
            }
            shape
        } else if matches!(self.peek(), Token::LBrace) {
            let shape = self.parse_algebraic_braced_body(constructor_visibility, constructor_visibility_range)?;
            self.skip_newlines_if_followed_by(&Token::Where);
            if where_clause.is_none() && matches!(self.peek(), Token::Where) {
                where_clause = Some(self.parse_where_clause()?);
            }
            shape
        } else if modifiers.implementation == ImplementationKind::Intrinsic {
            AlgebraicShapeSyntax::IntrinsicFacade((name_start..self.prev_end).into())
        } else {
            return Err(self.error_here(strs(&["\"(\"", "\"{\""])));
        };

        let (derivations, deriving_range) = self.parse_optional_deriving_clause()?;

        let range = (start..self.prev_end).into();

        Ok(Statement::Data(AlgebraicDef {
            name,
            export_range: modifiers.export_range,
            name_range,
            is_const: modifiers.is_const,
            const_range: modifiers.const_range,
            domain_facade: false,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            generic_parameters,
            derivations,
            deriving_range,
            where_clause,
            shape,
            attributes: header_attrs,
            range,
        }))
    }

    fn parse_data_constructor_visibility(&mut self) -> ParserResult<(Visibility, Option<SourceRange>)> {
        let start = self.cur_start();
        let visibility = match self.peek() {
            Token::Private => Visibility::Private,
            Token::Module => Visibility::Module,
            Token::Package => Visibility::Package,
            Token::Internal => Visibility::Internal,
            Token::Protected => {
                self.bump();
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "data.constructor_visibility.protected: protected primary constructors are not allowed on non-inheritable data declarations"
                            .to_string(),
                    ),
                    range: start..self.prev_end,
                });
            }
            _ => return Ok((Visibility::Public, None)),
        };

        self.bump();
        let range = (start..self.prev_end).into();
        self.skip_newlines();
        if matches!(
            self.peek(),
            Token::Private | Token::Protected | Token::Module | Token::Package | Token::Internal
        ) {
            let duplicate_start = self.cur_start();
            self.bump();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "data.constructor_visibility.duplicate: multiple primary-constructor visibility modifiers are not allowed".to_string(),
                ),
                range: duplicate_start..self.prev_end,
            });
        }
        Ok((visibility, Some(range)))
    }

    fn parse_impl(&mut self, mut header_attrs: Vec<Attribute>) -> ParserResult<Statement> {
        while matches!(self.peek(), Token::At) {
            self.parse_attribute_into(&mut header_attrs)?;
            self.skip_newlines();
        }
        let start = self.cur_start();
        self.expect(&Token::Impl, &["\"impl\""])?;
        self.skip_newlines();
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::NominalDeclaration)?;
        self.skip_newlines();
        let target_start = self.cur_start();
        let first_head = self.parse_type_annotation()?;
        let mut trait_refs = vec![first_head.clone()];
        while self.eat(&Token::Plus) {
            if matches!(self.peek(), Token::For | Token::LBrace | Token::Eof) || self.at_top_level_item_boundary() {
                return Err(self.error_here(strs(&["trait reference"])));
            }
            trait_refs.push(self.parse_type_annotation()?);
        }
        let (kind, target, target_range) = if self.peek() == &Token::For {
            let for_start = self.cur_start();
            self.bump();
            let for_range = (for_start..self.prev_end).into();
            self.skip_newlines();
            let target_start = self.cur_start();
            let target = self.parse_type_annotation()?;
            let target_range = (target_start..self.prev_end).into();
            (ImplKind::Conformance { trait_refs, for_range }, target, target_range)
        } else if trait_refs.len() > 1 {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("combined conformance heads require `for` and a target type".to_string()),
                range: target_start..self.prev_end,
            });
        } else {
            let target_range = first_head.range;
            (ImplKind::Inherent, first_head, target_range)
        };

        self.skip_newlines_if_followed_by(&Token::Where);
        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        self.skip_newlines_if_followed_by(&Token::LBrace);
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();

        let mut members = Vec::new();
        let mut associated_type_data = Vec::new();
        let mut pending_attrs = Vec::new();

        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            if matches!(self.peek(), Token::At) {
                self.parse_attribute_into(&mut pending_attrs)?;
                self.skip_newlines();
                continue;
            }
            if self.is_field_or_storage_start() {
                let start = self.tokens[self.pos].start;
                let end = self.tokens[self.pos].end;
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("fields and storage are not allowed in `impl` blocks".to_string()),
                    range: start..end,
                });
            }
            if self.is_data_declaration_start() || (matches!(self.peek(), Token::TypeKw) && matches!(self.peek_next(), Token::Data)) {
                let attrs = std::mem::take(&mut pending_attrs);
                let modifiers = if self.is_data_declaration_start() {
                    self.parse_declaration_modifiers()?
                } else {
                    ParsedModifiers::default()
                };
                let statement = if matches!(self.peek(), Token::Data) {
                    self.parse_data(attrs, modifiers)?
                } else {
                    self.parse_retired_type_data(attrs, modifiers)?
                };
                let Statement::Data(declaration) = statement else {
                    unreachable!("data parsing always returns a data declaration")
                };
                associated_type_data.push(declaration);
                self.skip_newlines();
                continue;
            }
            let member = self.parse_impl_member(std::mem::take(&mut pending_attrs), matches!(&kind, ImplKind::Inherent))?;
            members.push(member);
            self.skip_newlines();
        }

        if !pending_attrs.is_empty() {
            return Err(self.dangling_attribute_error(&pending_attrs));
        }

        self.expect(&Token::RBrace, &["\"}\""])?;
        let range = (start..self.prev_end).into();

        Ok(Statement::Impl(ImplDef {
            generic_parameters,
            kind,
            target,
            where_clause,
            associated_type_data,
            members,
            range,
            target_range,
        }))
    }

    /// Parses a first-class trait declaration. Trait members use the shared
    /// behavior grammar, with declaration-only index bodies enabled by the
    /// common `MemberBody` representation.
    fn parse_trait(&mut self, mut header_attrs: Vec<Attribute>, export_range: Option<SourceRange>) -> ParserResult<Statement> {
        while matches!(self.peek(), Token::At) {
            self.parse_attribute_into(&mut header_attrs)?;
            self.skip_newlines();
        }
        if let Some(attribute) = header_attrs
            .iter()
            .find(|attribute| matches!(attribute.name.as_str(), "class" | "constructor" | "invariant"))
        {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(format!("`@{}` is not allowed on trait declarations", attribute.name)),
                range: attribute.range.start..attribute.range.end,
            });
        }
        let start = export_range.map(|range| range.start).unwrap_or_else(|| self.cur_start());
        self.expect(&Token::Trait, &["\"trait\""])?;
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["identifier"])?;
        let name_range = (name_start..self.prev_end).into();

        self.skip_newlines();
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::NominalDeclaration)?;

        self.skip_newlines();
        let supertraits = if self.eat(&Token::Conforms) {
            if self.at_top_level_item_boundary() {
                return Err(self.error_here(strs(&["trait name"])));
            }
            let first_bound = self.parse_trait_requirement()?;
            let mut bounds = vec![first_bound];
            while self.eat(&Token::Plus) {
                if self.at_top_level_item_boundary() {
                    return Err(self.error_here(strs(&["trait name"])));
                }
                bounds.push(self.parse_trait_requirement()?);
            }
            bounds
        } else {
            Vec::new()
        };

        self.skip_newlines_if_followed_by(&Token::Where);
        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        self.skip_newlines_if_followed_by(&Token::LBrace);
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();
        let mut members = Vec::new();
        let mut pending_attrs = Vec::new();
        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            if matches!(self.peek(), Token::At) {
                self.parse_attribute_into(&mut pending_attrs)?;
                self.skip_newlines();
                continue;
            }
            if self.is_field_or_storage_start() {
                let start = self.tokens[self.pos].start;
                let end = self.tokens[self.pos].end;
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("fields and storage are not allowed in `trait` declarations".to_string()),
                    range: start..end,
                });
            }
            if let Some(attribute) = pending_attrs
                .iter()
                .find(|attribute| matches!(attribute.name.as_str(), "constructor" | "invariant"))
            {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(format!("`@{}` is not allowed on trait members", attribute.name)),
                    range: attribute.range.start..attribute.range.end,
                });
            }
            members.push(self.parse_trait_member(std::mem::take(&mut pending_attrs))?);
            self.eat(&Token::Semicolon);
            self.skip_newlines();
        }
        if !pending_attrs.is_empty() {
            return Err(self.dangling_attribute_error(&pending_attrs));
        }
        self.expect(&Token::RBrace, &["\"}\""])?;
        let range = (start..self.prev_end).into();
        Ok(Statement::Trait(TraitDef {
            name,
            export_range,
            name_range,
            generic_parameters,
            supertraits,
            where_clause,
            members,
            attributes: header_attrs,
            range,
        }))
    }

    fn is_protocol_declaration_ahead(&self) -> bool {
        self.is_protocol_declaration_at(0)
    }

    fn is_protocol_declaration_at(&self, offset: usize) -> bool {
        self.at_contextual_word_at(offset, "protocol") && matches!(self.peek_at(offset + 1), Token::Identifier(_))
    }

    fn is_protocol_type_ahead(&self) -> bool {
        self.at_contextual_word("protocol") && matches!(self.peek_next(), Token::LBrace)
    }

    /// Parses `protocol Name [<Generics>] [is Super + ...] [where ...] { ... }`.
    fn parse_protocol(&mut self, mut header_attrs: Vec<Attribute>, export_range: Option<SourceRange>) -> ParserResult<Statement> {
        while matches!(self.peek(), Token::At) {
            self.parse_attribute_into(&mut header_attrs)?;
            self.skip_newlines();
        }
        let start = export_range.map(|range| range.start).unwrap_or_else(|| self.cur_start());
        if !self.at_contextual_word("protocol") {
            return Err(self.error_here(strs(&["\"protocol\""])));
        }
        self.bump();
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["protocol name"])?;
        let name_range = (name_start..self.prev_end).into();

        self.skip_newlines();
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::NominalDeclaration)?;

        self.skip_newlines();
        let super_protocols = if self.eat(&Token::Conforms) || self.eat(&Token::Is) {
            if self.at_top_level_item_boundary() {
                return Err(self.error_here(strs(&["protocol type"])));
            }
            let first = self.parse_type_form()?;
            let mut supers = vec![first];
            while self.eat(&Token::Plus) {
                if self.at_top_level_item_boundary() {
                    return Err(self.error_here(strs(&["protocol type"])));
                }
                supers.push(self.parse_type_form()?);
            }
            supers
        } else {
            Vec::new()
        };

        self.skip_newlines_if_followed_by(&Token::Where);
        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        let (members, tail) = self.parse_protocol_body()?;
        let range = (start..self.prev_end).into();
        Ok(Statement::Protocol(ProtocolDef {
            name,
            export_range,
            name_range,
            generic_parameters,
            super_protocols,
            where_clause,
            members,
            tail,
            attributes: header_attrs,
            range,
        }))
    }

    fn parse_protocol_type(&mut self) -> ParserResult<TypeAnnotation> {
        let start = self.cur_start();
        if !self.at_contextual_word("protocol") {
            return Err(self.error_here(strs(&["\"protocol\""])));
        }
        self.bump();
        let (members, tail) = self.parse_protocol_body()?;
        let range = (start..self.prev_end).into();
        Ok(TypeAnnotation {
            expr: TypeAnnotationExpr::Protocol {
                super_protocols: Vec::new(),
                members,
                tail,
                range,
            },
            range,
        })
    }

    fn parse_protocol_body(&mut self) -> ParserResult<(Vec<ProtocolMember>, ProtocolTail)> {
        self.skip_newlines_if_followed_by(&Token::LBrace);
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();
        let mut members = Vec::new();
        let mut tail = ProtocolTail::Closed;
        let mut pending_attrs = Vec::new();
        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            if matches!(self.peek(), Token::At) {
                self.parse_attribute_into(&mut pending_attrs)?;
                self.skip_newlines();
                continue;
            }
            if matches!(self.peek(), Token::DotDotDot) {
                if !pending_attrs.is_empty() {
                    return Err(self.dangling_attribute_error(&pending_attrs));
                }
                if !matches!(tail, ProtocolTail::Closed) {
                    return Err(self.error_message_here("duplicate row tail in protocol body"));
                }
                let tail_start = self.cur_start();
                self.bump();
                let tail_range = (tail_start..self.prev_end).into();
                tail = ProtocolTail::Open(tail_range);
                self.eat(&Token::Semicolon);
                self.skip_newlines();
                if !matches!(self.peek(), Token::RBrace | Token::Eof) {
                    return Err(self.error_message_here("protocol row tail `...` must be the final entry in the protocol body"));
                }
                continue;
            }
            if matches!(self.peek(), Token::DoubleAsterisk | Token::TripleAsterisk) {
                if !pending_attrs.is_empty() {
                    return Err(self.dangling_attribute_error(&pending_attrs));
                }
                if !matches!(tail, ProtocolTail::Closed) {
                    return Err(self.error_message_here("duplicate row tail in protocol body"));
                }
                let tail_start = self.cur_start();
                self.bump();
                let tail_ty = self.parse_type_form()?;
                let tail_range = (tail_start..self.prev_end).into();
                tail = ProtocolTail::Variable {
                    ty: Box::new(tail_ty),
                    range: tail_range,
                };
                self.eat(&Token::Semicolon);
                self.skip_newlines();
                if !matches!(self.peek(), Token::RBrace | Token::Eof) {
                    return Err(self.error_message_here("protocol row tail must be the final entry in the protocol body"));
                }
                continue;
            }
            if self.is_field_or_storage_start() {
                let start = self.tokens[self.pos].start;
                let end = self.tokens[self.pos].end;
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("fields and storage are not allowed in `protocol` declarations".to_string()),
                    range: start..end,
                });
            }
            members.push(self.parse_protocol_member(std::mem::take(&mut pending_attrs))?);
            self.eat(&Token::Semicolon);
            self.skip_newlines();
        }
        if !pending_attrs.is_empty() {
            return Err(self.dangling_attribute_error(&pending_attrs));
        }
        self.expect(&Token::RBrace, &["\"}\""])?;
        Ok((members, tail))
    }

    fn parse_protocol_member(&mut self, pending_attrs: Vec<Attribute>) -> ParserResult<ProtocolMember> {
        if let Some(first_attr) = pending_attrs.first() {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("protocol members cannot carry attributes".to_string()),
                range: first_attr.range.start..first_attr.range.end,
            });
        }
        let member_start = self.cur_start();
        let optional_range = if self.at_contextual_word("optional")
            && !matches!(
                self.peek_next(),
                Token::Colon | Token::Arrow | Token::LParen | Token::LBracket | Token::Newline | Token::RBrace | Token::Semicolon
            ) {
            let opt_start = self.cur_start();
            self.bump();
            Some((opt_start..self.prev_end).into())
        } else {
            None
        };
        let optional = optional_range.is_some();

        let property_name_lookahead = if self.at_contextual_word("mut") { 1 } else { 0 };
        if (matches!(self.peek(), Token::Identifier(_)) && matches!(self.peek_next(), Token::Colon))
            || (self.at_contextual_word("mut") && matches!(self.peek_at(1), Token::Identifier(_)) && matches!(self.peek_at(2), Token::Colon))
        {
            let mut_range = if property_name_lookahead == 1 {
                self.bump();
                true
            } else {
                false
            };
            let name_start = self.cur_start();
            let name = self.expect_identifier(&["property name"])?;
            let name_range = (name_start..self.prev_end).into();
            self.expect(&Token::Colon, &["\":\""])?;
            self.skip_newlines();
            let annotation = self.parse_type_form()?;
            let range = (member_start..self.prev_end).into();
            return Ok(ProtocolMember {
                optional,
                optional_range,
                is_final: false,
                final_range: None,
                kind: ProtocolMemberKind::Property {
                    name,
                    name_range,
                    annotation,
                    mutable: mut_range,
                },
                range,
            });
        }

        let behavior = self.parse_behavior_member(pending_attrs, true)?;
        let (is_final, final_range, range, kind) = match behavior {
            BehaviorMember::Getter(g) => {
                if !g.body.is_declaration() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("protocol members cannot declare executable bodies".to_string()),
                        range: g.range.start..g.range.end,
                    });
                }
                (
                    g.is_final,
                    g.final_range,
                    (member_start..g.range.end).into(),
                    ProtocolMemberKind::Getter {
                        name: g.name,
                        name_range: g.name_range,
                        return_annotation: g.return_annotation,
                    },
                )
            }
            BehaviorMember::Setter(s) => {
                if !s.body.is_declaration() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("protocol members cannot declare executable bodies".to_string()),
                        range: s.range.start..s.range.end,
                    });
                }
                (
                    s.is_final,
                    s.final_range,
                    (member_start..s.range.end).into(),
                    ProtocolMemberKind::Setter {
                        name: s.name,
                        name_range: s.name_range,
                        param: s.param,
                        return_annotation: s.return_annotation,
                    },
                )
            }
            BehaviorMember::Method(m) => {
                if !m.body.is_declaration() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("protocol members cannot declare executable bodies".to_string()),
                        range: m.range.start..m.range.end,
                    });
                }
                (
                    m.is_final,
                    m.final_range,
                    (member_start..m.range.end).into(),
                    ProtocolMemberKind::Method {
                        name: m.name,
                        name_range: m.name_range,
                        generic_parameters: m.generic_parameters,
                        params: m.params,
                        return_annotation: m.return_annotation,
                        where_clause: m.where_clause,
                    },
                )
            }
            BehaviorMember::Index(i) => {
                if !i.body.is_declaration() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("protocol members cannot declare executable bodies".to_string()),
                        range: i.range.start..i.range.end,
                    });
                }
                let kind = match i.accessor {
                    IndexAccessor::Get => ProtocolMemberKind::IndexGet {
                        name_range: i.name_range,
                        generic_parameters: i.generic_parameters,
                        params: i.params,
                        return_annotation: i.return_annotation,
                        where_clause: i.where_clause,
                    },
                    IndexAccessor::Set { value } => ProtocolMemberKind::IndexSet {
                        name_range: i.name_range,
                        generic_parameters: i.generic_parameters,
                        params: i.params,
                        value: *value,
                        return_annotation: i.return_annotation,
                        where_clause: i.where_clause,
                    },
                };
                (i.is_final, i.final_range, (member_start..i.range.end).into(), kind)
            }
        };
        Ok(ProtocolMember {
            optional,
            optional_range,
            is_final,
            final_range,
            kind,
            range,
        })
    }

    fn parse_data_tuple_shape(
        &mut self,
        constructor_visibility: Visibility,
        constructor_visibility_range: Option<SourceRange>,
    ) -> ParserResult<AlgebraicShapeSyntax> {
        let start = self.cur_start();
        self.expect(&Token::LParen, &["\"(\""])?;
        self.skip_newlines();
        let mut contributions = Vec::new();
        if self.eat(&Token::RParen) {
            return Ok(AlgebraicShapeSyntax::Product(ProductShapeSyntax::Tuple {
                constructor_visibility,
                constructor_visibility_range,
                contributions,
                range: (start..self.prev_end).into(),
            }));
        }

        let mut seen_complete = false;
        let mut seen_labeled = false;

        loop {
            self.skip_newlines();
            let mut component_attrs: Vec<Attribute> = Vec::new();
            while matches!(self.peek(), Token::At) {
                self.parse_attribute_into(&mut component_attrs)?;
                self.skip_newlines();
            }
            let comp_start = self.cur_start();
            if matches!(self.peek(), Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk) {
                if let Some(first) = component_attrs.first() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::AttributeOnExpansion,
                        range: first.range.start..self.tokens[self.pos].end,
                    });
                }
                let mode = if self.eat(&Token::TripleAsterisk) {
                    ExpansionMode::Complete
                } else if self.eat(&Token::DoubleAsterisk) {
                    ExpansionMode::Labeled
                } else if self.eat(&Token::Asterisk) {
                    ExpansionMode::Positional
                } else {
                    unreachable!()
                };

                match mode {
                    ExpansionMode::Positional => {
                        if seen_complete || seen_labeled {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("positional expansion cannot follow labeled or complete expansion in tuple shape".to_string()),
                                range: comp_start..self.tokens[self.pos].end,
                            });
                        }
                    }
                    ExpansionMode::Labeled => {
                        if seen_complete {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("labeled expansion cannot follow complete expansion in tuple shape".to_string()),
                                range: comp_start..self.tokens[self.pos].end,
                            });
                        }
                        seen_labeled = true;
                    }
                    ExpansionMode::Complete => {
                        if seen_complete || seen_labeled {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("complete expansion cannot follow labeled or complete expansion in tuple shape".to_string()),
                                range: comp_start..self.tokens[self.pos].end,
                            });
                        }
                        seen_complete = true;
                    }
                }

                self.skip_newlines();
                let operand = self.parse_type_annotation()?;
                let exp_range = (comp_start..self.prev_end).into();
                contributions.push(DataProductContributionSyntax::Expansion(DataProductExpansionSyntax {
                    mode,
                    operand,
                    range: exp_range,
                }));
            } else {
                let (local_name, external_label, name_range) = if self.eat(&Token::Underscore) {
                    let name_start = self.cur_start();
                    let name = self.expect_data_component_name()?;
                    let name_range: SourceRange = (name_start..self.prev_end).into();
                    (name, None, name_range)
                } else {
                    let first_ident = if let Some(name) = Self::data_component_name(self.peek()) {
                        let name = name.to_string();
                        let start_label = self.cur_start();
                        self.bump();
                        (name, (start_label..self.prev_end).into())
                    } else {
                        return Err(self.error_here(strs(&["component name", "_", "*", "**", "***"])));
                    };
                    if matches!(self.peek(), Token::Identifier(_) | Token::FieldIdentifier(_)) {
                        let name_start = self.cur_start();
                        let local_ident = self.expect_data_component_name()?;
                        let name_range: SourceRange = (name_start..self.prev_end).into();
                        (local_ident, Some(first_ident.0), name_range)
                    } else {
                        let label = first_ident.0.strip_prefix('_').unwrap_or(&first_ident.0).to_string();
                        (first_ident.0, Some(label), first_ident.1)
                    }
                };

                let is_labeled = external_label.is_some();
                if is_labeled {
                    if seen_complete {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("labeled component cannot follow complete expansion in tuple shape".to_string()),
                            range: comp_start..self.prev_end,
                        });
                    }
                    seen_labeled = true;
                } else {
                    if seen_complete || seen_labeled {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("positional component cannot follow labeled or complete expansion in tuple shape".to_string()),
                            range: comp_start..self.prev_end,
                        });
                    }
                }

                self.skip_newlines();
                if !self.eat(&Token::Colon) {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(format!("component `{local_name}` requires an explicit type annotation")),
                        range: comp_start..self.prev_end,
                    });
                }
                self.skip_newlines();
                let annotation = self.parse_type_annotation()?;
                let comp_range = (comp_start..self.prev_end).into();

                contributions.push(DataProductContributionSyntax::Component(DataComponentSyntax {
                    local_name,
                    external_label,
                    annotation,
                    name_range,
                    range: comp_range,
                    attributes: component_attrs,
                }));
            }

            self.skip_newlines();
            if self.eat(&Token::Comma) {
                self.skip_newlines();
                if self.eat(&Token::RParen) {
                    break;
                }
            } else {
                self.expect(&Token::RParen, &["\",\"", "\")\""])?;
                break;
            }
        }
        let range = (start..self.prev_end).into();
        Ok(AlgebraicShapeSyntax::Product(ProductShapeSyntax::Tuple {
            constructor_visibility,
            constructor_visibility_range,
            contributions,
            range,
        }))
    }

    fn is_record_field_start(&self) -> bool {
        let mut i = 0;
        while matches!(self.peek_at(i), Token::Newline) {
            i += 1;
        }
        match self.peek_at(i) {
            Token::Identifier(_) | Token::FieldIdentifier(_) => {
                let mut j = i + 1;
                while matches!(self.peek_at(j), Token::Newline) {
                    j += 1;
                }
                if matches!(self.peek_at(j), Token::Colon) {
                    return true;
                }
                if matches!(self.peek_at(j), Token::Identifier(_) | Token::FieldIdentifier(_)) {
                    let mut k = j + 1;
                    while matches!(self.peek_at(k), Token::Newline) {
                        k += 1;
                    }
                    if matches!(self.peek_at(k), Token::Colon) {
                        return true;
                    }
                }
                false
            }
            Token::Underscore => {
                let mut j = i + 1;
                while matches!(self.peek_at(j), Token::Newline) {
                    j += 1;
                }
                if matches!(self.peek_at(j), Token::Identifier(_) | Token::FieldIdentifier(_)) {
                    let mut k = j + 1;
                    while matches!(self.peek_at(k), Token::Newline) {
                        k += 1;
                    }
                    if matches!(self.peek_at(k), Token::Colon) {
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    fn parse_record_field(
        &mut self,
        field_labels: &mut std::collections::HashMap<String, SourceRange>,
        pending_attrs: Vec<Attribute>,
    ) -> ParserResult<DataComponentSyntax> {
        let comp_start = self.cur_start();
        if matches!(self.peek(), Token::Fn | Token::Static | Token::Construct) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("data declarations cannot contain methods or behavior members".to_string()),
                range: comp_start..self.tokens[self.pos].end,
            });
        }

        let (local_name, external_label, name_range) = if self.eat(&Token::Underscore) {
            let name_start = self.cur_start();
            let name = self.expect_data_component_name()?;
            let name_range: SourceRange = (name_start..self.prev_end).into();
            (name, None, name_range)
        } else {
            let first_ident = if let Some(name) = Self::data_component_name(self.peek()) {
                let name = name.to_string();
                let start_label = self.cur_start();
                self.bump();
                (name, (start_label..self.prev_end).into())
            } else {
                return Err(self.error_here(strs(&["component name", "_"])));
            };
            if matches!(self.peek(), Token::Identifier(_) | Token::FieldIdentifier(_)) {
                let name_start = self.cur_start();
                let local_ident = self.expect_data_component_name()?;
                let name_range: SourceRange = (name_start..self.prev_end).into();
                (local_ident, Some(first_ident.0), name_range)
            } else {
                let label = first_ident.0.strip_prefix('_').unwrap_or(&first_ident.0).to_string();
                (first_ident.0, Some(label), first_ident.1)
            }
        };

        if let Some(_prev) = field_labels.insert(local_name.clone(), name_range) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(format!("duplicate component `{local_name}` in data declaration")),
                range: name_range.start..name_range.end,
            });
        }

        self.skip_newlines();
        if matches!(self.peek(), Token::LParen) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("data declarations cannot contain methods".to_string()),
                range: comp_start..self.prev_end,
            });
        }

        if !self.eat(&Token::Colon) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(format!("component `{local_name}` requires an explicit type annotation")),
                range: comp_start..self.prev_end,
            });
        }
        self.skip_newlines();
        let annotation = self.parse_type_annotation()?;
        let comp_range = (comp_start..self.prev_end).into();

        Ok(DataComponentSyntax {
            local_name,
            external_label,
            annotation,
            name_range,
            range: comp_range,
            attributes: pending_attrs,
        })
    }

    fn parse_sum_case(&mut self, pending_attrs: Vec<Attribute>) -> ParserResult<AlgebraicCaseSyntax> {
        let start = pending_attrs.first().map(|a| a.range.start).unwrap_or_else(|| self.cur_start());
        let case_attrs = pending_attrs;

        let name_start = self.cur_start();
        let name = self.expect_identifier(&["case name"])?;
        let name_range = (name_start..self.prev_end).into();

        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::Callable)?;

        let payload = if matches!(self.peek(), Token::LParen) {
            let p_start = self.cur_start();
            self.bump(); // '('
            let (parameters, explicit_empty) = if matches!(self.peek(), Token::RParen) {
                (Vec::new(), true)
            } else {
                let params = self.parse_selector_params_with_components(Token::RParen, true)?;
                (params, false)
            };
            self.expect(&Token::RParen, &["\")\""])?;
            let p_range = (p_start..self.prev_end).into();

            for param in &parameters {
                if param.rest_mode != RestMode::None {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::VariantRestParameterUnsupported,
                        range: param.range.start..param.range.end,
                    });
                }
            }

            CasePayloadSyntax::Tuple {
                parameters,
                explicit_empty,
                range: p_range,
            }
        } else if matches!(self.peek(), Token::LBrace) {
            let r_start = self.cur_start();
            self.bump(); // '{'
            self.skip_newlines();
            let mut components = Vec::new();
            let mut labels = std::collections::HashMap::<String, SourceRange>::new();
            loop {
                self.skip_newlines();
                if self.eat(&Token::RBrace) {
                    break;
                }
                let comp_start = self.cur_start();
                let (local_name, external_label, name_range) = if self.eat(&Token::Underscore) {
                    let name_start = self.cur_start();
                    let name = self.expect_data_component_name()?;
                    let name_range: SourceRange = (name_start..self.prev_end).into();
                    (name, None, name_range)
                } else {
                    let first_ident = if let Some(name) = Self::data_component_name(self.peek()) {
                        let name = name.to_string();
                        let start_label = self.cur_start();
                        self.bump();
                        (name, (start_label..self.prev_end).into())
                    } else {
                        return Err(self.error_here(strs(&["component name", "_"])));
                    };
                    if matches!(self.peek(), Token::Identifier(_) | Token::FieldIdentifier(_)) {
                        let name_start = self.cur_start();
                        let local_ident = self.expect_data_component_name()?;
                        let name_range: SourceRange = (name_start..self.prev_end).into();
                        (local_ident, Some(first_ident.0), name_range)
                    } else {
                        let label = first_ident.0.strip_prefix('_').unwrap_or(&first_ident.0).to_string();
                        (first_ident.0, Some(label), first_ident.1)
                    }
                };

                if let Some(_prev) = labels.insert(local_name.clone(), name_range) {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(format!("duplicate component `{local_name}` in record case payload")),
                        range: name_range.start..name_range.end,
                    });
                }

                self.skip_newlines();
                if !self.eat(&Token::Colon) {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(format!("component `{local_name}` requires an explicit type annotation")),
                        range: comp_start..self.prev_end,
                    });
                }
                self.skip_newlines();
                let annotation = self.parse_type_annotation()?;
                let comp_range = (comp_start..self.prev_end).into();

                components.push(DataComponentSyntax {
                    local_name,
                    external_label,
                    annotation,
                    name_range,
                    range: comp_range,
                    attributes: Vec::new(),
                });

                self.skip_newlines();
                if self.eat(&Token::Comma) || self.eat(&Token::Semicolon) {
                    self.skip_newlines();
                }
            }
            let r_range = (r_start..self.prev_end).into();
            CasePayloadSyntax::Record { components, range: r_range }
        } else {
            CasePayloadSyntax::Singleton
        };

        let result_annotation = if matches!(self.peek(), Token::Arrow) {
            self.bump(); // '->'
            Some(self.parse_type_after_arrow()?)
        } else {
            None
        };

        self.skip_newlines_if_followed_by(&Token::Where);

        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        self.skip_newlines_if_followed_by(&Token::LBrace);
        if matches!(self.peek(), Token::LBrace) {
            let b_start = self.cur_start();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::EnumBehaviorUnsupported,
                range: b_start..b_start + 1,
            });
        }

        let range = (start..self.prev_end).into();
        Ok(AlgebraicCaseSyntax {
            name,
            name_range,
            generic_parameters,
            where_clause,
            payload,
            result_annotation,
            attributes: case_attrs,
            range,
        })
    }

    fn parse_algebraic_braced_body(
        &mut self,
        constructor_visibility: Visibility,
        constructor_visibility_range: Option<SourceRange>,
    ) -> ParserResult<AlgebraicShapeSyntax> {
        let start = self.cur_start();
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();

        let mut contributions: Vec<DataProductContributionSyntax> = Vec::new();
        let mut field_labels = std::collections::HashMap::<String, SourceRange>::new();
        let mut cases: Vec<AlgebraicCaseSyntax> = Vec::new();
        let mut pending_attrs: Vec<Attribute> = Vec::new();
        let mut seen_expansion = false;

        loop {
            self.skip_newlines();
            match self.peek() {
                Token::RBrace if pending_attrs.is_empty() => break,
                Token::RBrace => return Err(self.dangling_attribute_error(&pending_attrs)),
                Token::Eof if !pending_attrs.is_empty() => return Err(self.dangling_attribute_error(&pending_attrs)),
                Token::Eof => return Err(self.error_here(strs(&["\"}\""]))),
                Token::At => {
                    let attr = self.parse_attribute()?;
                    let Some(attr) = attr else {
                        self.skip_newlines();
                        continue;
                    };
                    if attr.name == "variant" {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::DataVariantMarkerRetired,
                            range: attr.range.start..attr.range.end,
                        });
                    }
                    self.skip_newlines();
                    pending_attrs.push(attr);
                    continue;
                }
                _ => {}
            }

            if pending_attrs.iter().any(|a| a.name == "static")
                || matches!(self.peek(), Token::LBracket | Token::Fn | Token::Construct | Token::Static | Token::Class)
            {
                let err_start = pending_attrs.first().map(|a| a.range.start).unwrap_or_else(|| self.cur_start());
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::EnumBehaviorUnsupported,
                    range: err_start..self.cur_start() + 1,
                });
            }

            if matches!(self.peek(), Token::Asterisk | Token::TripleAsterisk) {
                let start_token = self.cur_start();
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("only labeled `**` expansion is permitted in record product bodies".to_string()),
                    range: start_token..start_token + 1,
                });
            }

            if matches!(self.peek(), Token::DoubleAsterisk) {
                if let Some(first) = pending_attrs.first() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::AttributeOnExpansion,
                        range: first.range.start..self.tokens[self.pos].end,
                    });
                }
                let exp_start = self.cur_start();
                self.bump();
                if seen_expansion {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("at most one labeled expansion tail is permitted in a record product body".to_string()),
                        range: exp_start..self.prev_end,
                    });
                }
                seen_expansion = true;
                self.skip_newlines();
                let operand = self.parse_type_annotation()?;
                let range = (exp_start..self.prev_end).into();
                contributions.push(DataProductContributionSyntax::Expansion(DataProductExpansionSyntax {
                    mode: ExpansionMode::Labeled,
                    operand,
                    range,
                }));
            } else {
                let is_case = !self.is_record_field_start();

                if is_case {
                    let case = self.parse_sum_case(std::mem::take(&mut pending_attrs))?;
                    cases.push(case);
                } else {
                    let field = self.parse_record_field(&mut field_labels, std::mem::take(&mut pending_attrs))?;
                    contributions.push(DataProductContributionSyntax::Component(field));
                }
            }

            self.skip_newlines();
            if self.eat(&Token::Comma) || self.eat(&Token::Semicolon) {
                self.skip_newlines();
            }
        }
        self.expect(&Token::RBrace, &["\"}\""])?;
        let body_range = (start..self.prev_end).into();

        if !contributions.is_empty() && !cases.is_empty() {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::MixedAlgebraicBody,
                range: start..self.prev_end,
            });
        }

        if !contributions.is_empty() {
            Ok(AlgebraicShapeSyntax::Product(ProductShapeSyntax::Record {
                constructor_visibility,
                constructor_visibility_range,
                contributions,
                range: body_range,
            }))
        } else {
            if let Some(range) = constructor_visibility_range {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "data.constructor_visibility.sum: primary constructor visibility modifiers are not supported on sum declarations".to_string(),
                    ),
                    range: range.start..range.end,
                });
            }
            Ok(AlgebraicShapeSyntax::Sum(SumShapeSyntax { cases, range: body_range }))
        }
    }

    /// Returns whether the current token is the contextual word `word`.
    fn at_contextual_word(&self, word: &str) -> bool {
        matches!(self.peek(), Token::Identifier(name) if name == word)
    }

    fn setter_head_ahead(&self) -> bool {
        self.setter_head_ahead_at(self.pos)
    }

    fn setter_head_ahead_at(&self, equal_index: usize) -> bool {
        if !matches!(self.tokens.get(equal_index).map(|token| &token.token), Some(Token::Equal)) {
            return false;
        }
        let mut index = equal_index + 1;
        while matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Newline)) {
            index += 1;
        }
        if !matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::LParen)) {
            return false;
        }
        index += 1;
        while matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Newline)) {
            index += 1;
        }
        if !matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Underscore)) {
            return false;
        }
        index += 1;
        while matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Newline)) {
            index += 1;
        }
        if matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Identifier(_))) {
            index += 1;
            while matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Newline)) {
                index += 1;
            }
        }
        if matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::RParen)) {
            return true;
        }
        if !matches!(self.tokens.get(index).map(|token| &token.token), Some(Token::Colon)) {
            return false;
        }

        // Setter parameters may annotate their optional local name. Walk the
        // annotation without consuming it so nested callable/tuple types do
        // not make their closing parenthesis look like the setter's close.
        index += 1;
        let mut nested_parens = 0usize;
        let mut has_annotation = false;
        loop {
            match self.tokens.get(index).map(|token| &token.token) {
                Some(Token::LParen) => {
                    nested_parens += 1;
                    has_annotation = true;
                }
                Some(Token::RParen) if nested_parens == 0 => return has_annotation,
                Some(Token::RParen) => nested_parens -= 1,
                Some(Token::Eof) | None => return false,
                Some(_) => has_annotation = true,
            }
            index += 1;
        }
    }

    fn require_typed_method_params(&self, params: &[ParameterDef]) -> ParserResult<()> {
        for param in params {
            if param.annotation.is_none() {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("method parameters require explicit type annotations".to_string()),
                    range: param.range.start..param.range.end,
                });
            }
        }
        Ok(())
    }

    fn require_typed_function_params(&self, params: &[ParameterDef]) -> ParserResult<()> {
        for param in params {
            if param.annotation.is_none() {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("module function parameters require explicit type annotations".to_string()),
                    range: param.range.start..param.range.end,
                });
            }
        }
        Ok(())
    }

    /// Consumes a contextual word such as `mut` or `via`.
    fn eat_contextual_word(&mut self, word: &str) -> bool {
        if self.at_contextual_word(word) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Finishes a declaration-only member and consumes its optional newline.
    fn finish_member_declaration(&mut self, start: usize) -> ParserResult<SourceRange> {
        let range = (start..self.prev_end).into();
        match self.peek() {
            Token::Newline | Token::Semicolon => {
                self.bump();
            }
            Token::RBrace | Token::Eof => {}
            _ => return Err(self.error_here(strs(&["newline", "\";\"", "\"}\""]))),
        }
        Ok(range)
    }

    /// Parses a trait-owned associated type declaration (`type Item` or `type Shape: ProductShape`).
    fn parse_associated_type_declaration(&mut self, pending_attrs: Vec<Attribute>) -> ParserResult<TraitMember> {
        let start = self.cur_start();
        self.expect(&Token::TypeKw, &["\"type\""])?;
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["associated type name"])?;
        let name_range = (name_start..self.prev_end).into();
        let result_domain = if self.eat(&Token::Colon) { Some(self.parse_static_domain()?) } else { None };
        if self.eat(&Token::Equal) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("associated type declarations cannot have defaults in P1".to_string()),
                range: self.tokens[self.pos.saturating_sub(1)].start..self.prev_end,
            });
        }
        let range = self.finish_member_declaration(start)?;
        Ok(TraitMember::AssociatedType(crate::ast::AssociatedTypeDeclaration {
            name,
            name_range,
            result_domain,
            attributes: pending_attrs,
            range,
        }))
    }

    /// Parses an associated type binding (`type Item = T`) in an impl block.
    fn parse_associated_type_binding(&mut self, pending_attrs: Vec<Attribute>) -> ParserResult<ImplMember> {
        let start = self.cur_start();
        self.expect(&Token::TypeKw, &["\"type\""])?;
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["associated type name"])?;
        let name_range = (name_start..self.prev_end).into();
        self.expect(&Token::Equal, &["\"=\" in associated type binding"])?;
        let value = self.parse_type_annotation()?;
        let range = self.finish_member_declaration(start)?;
        Ok(ImplMember::AssociatedTypeBinding(crate::ast::AssociatedTypeBinding {
            name,
            name_range,
            value,
            attributes: pending_attrs,
            range,
        }))
    }

    /// Parses a trait property requirement (`[mut] [Self.]name: Type`).
    fn parse_trait_property(&mut self, pending_attrs: Vec<Attribute>) -> ParserResult<TraitMember> {
        let start = self.cur_start();
        let mutable = self.eat_contextual_word("mut");
        let side = if matches!(self.peek(), Token::Identifier(name) if name == "Self") && matches!(self.peek_at(1), Token::Dot) {
            self.bump();
            self.bump();
            crate::ast::MemberSideSyntax::Class
        } else {
            crate::ast::MemberSideSyntax::Instance
        };
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["property name"])?;
        let name_range = (name_start..self.prev_end).into();
        self.expect(&Token::Colon, &["\":\" after property name"])?;
        let annotation = self.parse_type_annotation()?;
        let range = self.finish_member_declaration(start)?;
        Ok(TraitMember::Property(crate::ast::TraitPropertyRequirement {
            name,
            name_range,
            annotation,
            side,
            mutable,
            attributes: pending_attrs,
            range,
        }))
    }

    /// Returns whether the current token sequence begins a contextual `mut`
    /// field declaration or a read/write delegation.
    fn starts_mut_member(&self) -> bool {
        if !self.at_contextual_word("mut") {
            return false;
        }
        match self.peek_at(1) {
            Token::FieldIdentifier(_) => {
                matches!(self.peek_at(2), Token::Newline | Token::RBrace | Token::Eof | Token::Equal | Token::Colon)
            }
            Token::Identifier(_) => self.at_contextual_word_at(2, "via"),
            _ => false,
        }
    }

    /// Returns whether a token at relative lookahead is a contextual word.
    fn at_contextual_word_at(&self, lookahead: usize, word: &str) -> bool {
        matches!(self.peek_at(lookahead), Token::Identifier(name) if name == word)
    }

    /// Returns whether the current member is a direct-field delegation.
    fn starts_delegation(&self) -> bool {
        let name_offset = if self.starts_mut_member() && matches!(self.peek_at(1), Token::Identifier(_)) {
            1
        } else {
            0
        };
        if !matches!(self.peek_at(name_offset), Token::Identifier(_)) {
            return false;
        }
        if self.at_contextual_word_at(name_offset + 1, "via") {
            return true;
        }
        matches!(self.peek_at(name_offset + 1), Token::Equal)
            && matches!(self.peek_at(name_offset + 2), Token::LParen)
            && matches!(self.peek_at(name_offset + 3), Token::Underscore)
            && matches!(self.peek_at(name_offset + 4), Token::RParen)
            && self.at_contextual_word_at(name_offset + 5, "via")
    }

    /// Parses a direct-field delegation and rejects arbitrary place
    /// expressions by requiring one field token as its target.
    fn parse_delegation(&mut self, pending_attrs: Vec<Attribute>) -> ParserResult<crate::ast::DelegatedAccessorDef> {
        let start = self.cur_start();
        let read_write = self.eat_contextual_word("mut");
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["delegated property name"])?;
        let name_range = (name_start..self.prev_end).into();
        let kind = if read_write {
            self.expect_contextual_word("via")?;
            crate::ast::DelegatedAccessorKind::ReadWrite
        } else if self.eat(&Token::Equal) {
            self.expect(&Token::LParen, &["\"(\" in delegated setter"])?;
            self.expect(&Token::Underscore, &["\"_\" in delegated setter"])?;
            self.expect(&Token::RParen, &["\")\" in delegated setter"])?;
            self.expect_contextual_word("via")?;
            crate::ast::DelegatedAccessorKind::Setter
        } else {
            self.expect_contextual_word("via")?;
            crate::ast::DelegatedAccessorKind::Getter
        };

        let target_start = self.cur_start();
        let target_field = match self.peek().clone() {
            Token::FieldIdentifier(name) => {
                self.bump();
                name
            }
            _ => return Err(self.error_here(strs(&["direct field identifier after `via`"]))),
        };
        let target_range = (target_start..self.prev_end).into();
        let range = self.finish_member_declaration(start)?;
        Ok(crate::ast::DelegatedAccessorDef {
            name,
            name_range,
            kind,
            target_field,
            target_range,
            attributes: pending_attrs,
            range,
        })
    }

    /// Requires a contextual word and consumes it.
    fn expect_contextual_word(&mut self, word: &str) -> ParserResult<()> {
        if self.eat_contextual_word(word) {
            Ok(())
        } else {
            Err(self.error_here(strs(&[&format!("`{word}`")])))
        }
    }

    /// Parses an impl member, preserving non-behavior categories for later
    /// semantic elaboration while retaining the existing behavior grammar.
    fn parse_impl_member(&mut self, pending_attrs: Vec<Attribute>, is_inherent: bool) -> ParserResult<ImplMember> {
        if matches!(self.peek(), Token::Intrinsic) && matches!(self.peek_next(), Token::TypeKw) {
            let modifiers = self.parse_declaration_modifiers()?;
            let start = modifiers
                .final_range
                .or(modifiers.implementation_range)
                .map_or_else(|| self.cur_start(), |range| range.start);
            if !is_inherent {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("intrinsic type members are only allowed in inherent impls".to_string()),
                    range: start..self.prev_end,
                });
            }
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            self.expect(&Token::TypeKw, &["\"type\""])?;
            let ClassMember::TypeMember(mut member) = self.parse_type_member_decl(start, modifiers)? else {
                unreachable!("type-member parser returns ClassMember::TypeMember")
            };
            member.attributes = pending_attrs;
            return Ok(ImplMember::TypeMember(member));
        }
        if matches!(self.peek(), Token::TypeKw) {
            return self.parse_associated_type_binding(pending_attrs);
        }
        if is_inherent {
            let start = self.cur_start();
            let mut writable = false;
            let class_head_offset = if self.at_contextual_word("mut")
                && matches!(self.peek_at(1), Token::Identifier(name) if name == "Self")
                && matches!(self.peek_at(2), Token::Dot)
            {
                writable = true;
                1
            } else {
                0
            };
            if matches!(self.peek_at(class_head_offset), Token::Identifier(name) if name == "Self")
                && matches!(self.peek_at(class_head_offset + 1), Token::Dot)
                && matches!(self.peek_at(class_head_offset + 2), Token::Identifier(_))
                && self.at_contextual_word_at(class_head_offset + 3, "via")
            {
                if writable {
                    self.bump();
                }
                self.bump(); // Self
                self.bump(); // .
                return self.parse_impl_via_property(start, crate::ast::MemberSideSyntax::Class, writable, pending_attrs);
            }
            if (class_head_offset > 0 || matches!(self.peek_at(0), Token::Identifier(name) if name == "Self"))
                && matches!(self.peek_at(class_head_offset + 1), Token::Dot)
                && matches!(self.peek_at(class_head_offset + 2), Token::Identifier(_))
                && (matches!(self.peek_at(class_head_offset + 3), Token::Colon)
                    || (matches!(self.peek_at(class_head_offset + 3), Token::Equal) && !self.setter_head_ahead_at(self.pos + class_head_offset + 3)))
            {
                return Err(self.error_message_here("impl declarations cannot introduce stored-property backing storage"));
            }
        }
        if is_inherent
            && !self.starts_delegation()
            && ((self.at_contextual_word("mut") && matches!(self.peek_at(1), Token::Identifier(_)))
                || (matches!(self.peek(), Token::Identifier(_)) && matches!(self.peek_next(), Token::Colon))
                || (matches!(self.peek(), Token::Identifier(_)) && matches!(self.peek_next(), Token::Equal) && !self.setter_head_ahead_at(self.pos + 1)))
        {
            return Err(self.error_message_here("impl declarations cannot introduce stored-property backing storage"));
        }
        if self.starts_delegation() {
            if !is_inherent {
                return Ok(ImplMember::Delegation(self.parse_delegation(pending_attrs)?));
            }
            let start = self.cur_start();
            let writable = self.eat_contextual_word("mut");
            return self.parse_impl_via_property(start, crate::ast::MemberSideSyntax::Instance, writable, pending_attrs);
        }
        Ok(ImplMember::Behavior(self.parse_behavior_member(pending_attrs, false)?))
    }

    fn parse_impl_via_property(
        &mut self,
        start: usize,
        side: crate::ast::MemberSideSyntax,
        writable: bool,
        attributes: Vec<Attribute>,
    ) -> ParserResult<ImplMember> {
        let mut property = match self.parse_stored_property(start, side, None, writable, ParsedModifiers::default())? {
            ClassMember::StoredProperty(property) => property,
            _ => unreachable!(),
        };
        property.attributes = attributes;
        if !matches!(property.backing, crate::ast::PropertyBackingSyntax::Existing { .. }) || property.annotation.is_some() || property.default.is_some() {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("impl properties may only expose existing storage via a field".to_string()),
                range: property.range.start..property.range.end,
            });
        }
        Ok(ImplMember::StoredProperty(property))
    }

    /// Parses a trait member, distinguishing behavior from property and
    /// associated-type declarations without altering top-level aliases.
    fn parse_trait_member(&mut self, pending_attrs: Vec<Attribute>) -> ParserResult<TraitMember> {
        if matches!(self.peek(), Token::TypeKw) {
            return self.parse_associated_type_declaration(pending_attrs);
        }
        if self.at_contextual_word("mut") && matches!(self.peek_at(1), Token::Identifier(_)) && self.at_contextual_word_at(2, "via") {
            return Err(self.error_here(strs(&["trait property type annotation"])));
        }
        let property_name_lookahead = if self.at_contextual_word("mut") { 1 } else { 0 };
        let class_property_start = matches!(self.peek_at(property_name_lookahead), Token::Identifier(name) if name == "Self")
            && matches!(self.peek_at(property_name_lookahead + 1), Token::Dot)
            && matches!(self.peek_at(property_name_lookahead + 2), Token::Identifier(_))
            && matches!(self.peek_at(property_name_lookahead + 3), Token::Colon);
        if (matches!(self.peek(), Token::Identifier(_)) && matches!(self.peek_next(), Token::Colon))
            || (self.at_contextual_word("mut") && matches!(self.peek_at(1), Token::Identifier(_)) && matches!(self.peek_at(2), Token::Colon))
            || class_property_start
        {
            return self.parse_trait_property(pending_attrs);
        }
        Ok(TraitMember::Behavior(self.parse_behavior_member(pending_attrs, true)?))
    }

    /// Parses one impl/trait behavior member. Index declaration-only bodies
    /// are admitted only for trait-like abstract contexts; ordinary impl
    /// parsing keeps the historical body-required rule.
    fn parse_behavior_member(&mut self, pending_attrs: Vec<Attribute>, allow_index_declaration: bool) -> ParserResult<BehaviorMember> {
        if self.is_module_function_start() {
            return Err(self.function_not_top_level_error());
        }
        let modifiers = if self.is_modifier_start() || self.is_member_const_modifier_start() {
            self.parse_declaration_modifiers()?
        } else {
            ParsedModifiers::default()
        };
        if let Some(range) = modifiers.abstract_range {
            return Err(self.class_only_modifier_error("abstract", range));
        }
        if let Some(range) = modifiers.base_range {
            return Err(self.class_only_modifier_error("base", range));
        }
        if let Some(range) = modifiers.sealed_range {
            return Err(self.class_only_modifier_error("sealed", range));
        }
        let start = modifiers
            .visibility_range
            .or(modifiers.final_range)
            .or(modifiers.const_range)
            .or(modifiers.intrinsic_range)
            .or(modifiers.implementation_range)
            .or(modifiers.primitive_range)
            .map(|r| r.start)
            .unwrap_or_else(|| self.cur_start());
        let mut side = crate::ast::MemberSideSyntax::Instance;
        let mut class_side_range = None;
        if matches!(self.peek(), Token::Identifier(name) if name == "Self") && matches!(self.peek_at(1), Token::Dot | Token::LBracket) {
            let self_start = self.cur_start();
            self.bump();
            class_side_range = Some((self_start..self.prev_end).into());
            side = crate::ast::MemberSideSyntax::Class;
            if self.eat(&Token::Dot) {
                // `Self.name` is the class-side declaration head.
            }
        }
        if allow_index_declaration {
            if modifiers.visibility == Visibility::Module || modifiers.visibility == Visibility::Package {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(
                        "visibility.trait_unsupported: 'module' and 'package' visibility are not supported on trait members".to_string(),
                    ),
                    range: modifiers.visibility_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
                });
            }
            if modifiers.implementation != ImplementationKind::Telos && !(modifiers.is_final && modifiers.implementation == ImplementationKind::Native) {
                let k = if modifiers.implementation == ImplementationKind::Native {
                    "native"
                } else {
                    "foreign"
                };
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(format!("{k}.illegal_target: trait requirements cannot be marked '{k}'")),
                    range: modifiers.implementation_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
                });
            }
            if let Some(range) = modifiers.const_range {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("const.illegal_target: trait requirements cannot be marked 'const'".to_string()),
                    range: range.start..range.end,
                });
            }
        }
        self.parse_behavior_after_head(
            BehaviorDeclarationContext::ClassOrImpl { allow_index_declaration },
            pending_attrs,
            modifiers,
            start,
            side,
            class_side_range,
        )
    }

    fn parse_behavior_after_head(
        &mut self,
        context: BehaviorDeclarationContext,
        pending_attrs: Vec<Attribute>,
        modifiers: ParsedModifiers,
        start: usize,
        side: crate::ast::MemberSideSyntax,
        class_side_range: Option<SourceRange>,
    ) -> ParserResult<BehaviorMember> {
        if matches!(self.peek(), Token::LBracket) {
            let allow_index_declaration = match context {
                BehaviorDeclarationContext::ClassOrImpl { allow_index_declaration } => allow_index_declaration,
                BehaviorDeclarationContext::ModuleFunction => modifiers.implementation != ImplementationKind::Telos,
            };
            let class_member = self.parse_index_member(start, allow_index_declaration, modifiers)?;
            if let ClassMember::Index(mut idx) = class_member {
                idx.side = side;
                idx.attributes = pending_attrs;
                if context == BehaviorDeclarationContext::ModuleFunction {
                    self.require_typed_function_params(&idx.params)?;
                    if let IndexAccessor::Set { value } = &idx.accessor {
                        self.require_typed_function_params(std::slice::from_ref(value))?;
                    }
                }
                return Ok(BehaviorMember::Index(idx));
            } else {
                unreachable!()
            }
        }
        let name_start = self.cur_start();
        let mut side = side;
        let name = if context != BehaviorDeclarationContext::ModuleFunction && self.eat(&Token::SelfKw) {
            "call".to_string()
        } else if context != BehaviorDeclarationContext::ModuleFunction && matches!(self.peek(), Token::Identifier(name) if name == "Self") {
            self.bump();
            side = crate::ast::MemberSideSyntax::Class;
            "call".to_string()
        } else {
            self.parse_method_name()?
        };
        let name_range = (name_start..self.prev_end).into();
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::Callable)?;
        let has_equal = self.setter_head_ahead();
        if has_equal {
            self.bump();
        }
        if has_equal {
            self.skip_newlines();
            self.expect(&Token::LParen, &["\"(\""])?;
            let start_value = self.cur_start();
            self.expect(&Token::Underscore, &["\"_\""])?;
            let (local_name, local_range) = if let Token::Identifier(local_name) = self.peek().clone() {
                let local_start = self.cur_start();
                self.bump();
                (local_name, Some((local_start..self.prev_end).into()))
            } else if matches!(self.peek(), Token::RParen) {
                ("value".to_string(), None)
            } else {
                return Err(self.error_here(strs(&["parameter name", "\")\""])));
            };
            let annotation = if self.eat(&Token::Colon) {
                Some(self.parse_parameter_annotation()?)
            } else {
                None
            };
            self.expect(&Token::RParen, &["\")\""])?;
            let param = ParameterDef {
                attributes: Vec::new(),
                name: local_name,
                name_range: local_range,
                label: None,
                label_range: None,
                rest_mode: RestMode::None,
                annotation,
                range: (start_value..self.prev_end).into(),
            };
            if context == BehaviorDeclarationContext::ModuleFunction {
                self.require_typed_function_params(std::slice::from_ref(&param))?;
            }
            // A member signature may continue its return type on the next line.
            self.skip_newlines_if_followed_by(&Token::Arrow);
            let return_annotation = if self.eat(&Token::Arrow) {
                Some(self.parse_type_after_arrow()?)
            } else {
                None
            };
            self.skip_newlines_if_followed_by(&Token::Where);
            let where_clause = if matches!(self.peek(), Token::Where) {
                Some(self.parse_where_clause()?)
            } else {
                None
            };
            self.skip_newlines_if_followed_by(&Token::Equal);
            self.skip_newlines_if_followed_by(&Token::LBrace);
            let body = self.parse_member_body()?;
            if (modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign) && body.is_executable() {
                let k = if modifiers.implementation == ImplementationKind::Native {
                    "native"
                } else {
                    "foreign"
                };
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(format!("{k}.body_forbidden: {k} declarations cannot have a body")),
                    range: start..self.prev_end,
                });
            }
            if modifiers.is_final
                && matches!(body, MemberBody::Declaration)
                && modifiers.implementation != ImplementationKind::Native
                && !modifiers.is_intrinsic
            {
                let allow_index_declaration = match context {
                    BehaviorDeclarationContext::ClassOrImpl { allow_index_declaration } => allow_index_declaration,
                    BehaviorDeclarationContext::ModuleFunction => false,
                };
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(if allow_index_declaration {
                        "final.requires_body: final trait members must have a provided body or be marked native".to_string()
                    } else {
                        "final.requires_body: final members must have a body".to_string()
                    }),
                    range: modifiers.final_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
                });
            }
            let range = (start..self.prev_end).into();
            return Ok(BehaviorMember::Setter(SetterDef {
                name,
                generic_parameters,
                param,
                visibility: modifiers.visibility,
                visibility_range: modifiers.visibility_range,
                implementation: modifiers.implementation,
                implementation_range: modifiers.implementation_range,
                is_const: modifiers.is_const,
                const_range: modifiers.const_range,
                is_primitive: modifiers.is_primitive,
                is_final: modifiers.is_final,
                final_range: modifiers.final_range,
                is_intrinsic: modifiers.is_intrinsic,
                intrinsic_range: modifiers.intrinsic_range,
                return_annotation,
                where_clause,
                body,
                side,
                class_side_range,
                attributes: pending_attrs,
                range,
                name_range,
            }));
        }
        let params = if self.eat(&Token::LParen) {
            let list = self.parse_selector_params(Token::RParen)?;
            self.expect(&Token::RParen, &["\")\""])?;
            if context == BehaviorDeclarationContext::ModuleFunction {
                self.require_typed_function_params(&list)?;
            } else {
                self.require_typed_method_params(&list)?;
            }
            Some(list)
        } else {
            None
        };
        // A member signature may continue its return type on the next line.
        self.skip_newlines_if_followed_by(&Token::Arrow);
        let return_annotation = if self.eat(&Token::Arrow) {
            Some(self.parse_type_after_arrow()?)
        } else {
            None
        };
        if return_annotation.is_none() && context != BehaviorDeclarationContext::ModuleFunction {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(if params.is_some() {
                    "methods require an explicit `-> Type` result annotation".to_string()
                } else {
                    "getters require an explicit `-> Type` result annotation".to_string()
                }),
                range: name_range.start..name_range.end,
            });
        }

        self.skip_newlines_if_followed_by(&Token::Where);

        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        self.skip_newlines_if_followed_by(&Token::Equal);
        self.skip_newlines_if_followed_by(&Token::LBrace);

        let body = self.parse_member_body()?;
        if (modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign) && body.is_executable() {
            let k = if modifiers.implementation == ImplementationKind::Native {
                "native"
            } else {
                "foreign"
            };
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(format!("{k}.body_forbidden: {k} declarations cannot have a body")),
                range: start..self.prev_end,
            });
        }
        if modifiers.is_final && matches!(body, MemberBody::Declaration) && modifiers.implementation != ImplementationKind::Native && !modifiers.is_intrinsic {
            let allow_index_declaration = match context {
                BehaviorDeclarationContext::ClassOrImpl { allow_index_declaration } => allow_index_declaration,
                BehaviorDeclarationContext::ModuleFunction => false,
            };
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(if allow_index_declaration {
                    "final.requires_body: final trait members must have a provided body or be marked native".to_string()
                } else {
                    "final.requires_body: final members must have a body".to_string()
                }),
                range: modifiers.final_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
            });
        }
        let range = (start..self.prev_end).into();
        if let Some(params) = params {
            Ok(BehaviorMember::Method(MethodDef {
                name,
                generic_parameters,
                params,
                visibility: modifiers.visibility,
                visibility_range: modifiers.visibility_range,
                implementation: modifiers.implementation,
                implementation_range: modifiers.implementation_range,
                is_const: modifiers.is_const,
                const_range: modifiers.const_range,
                is_primitive: modifiers.is_primitive,
                is_final: modifiers.is_final,
                final_range: modifiers.final_range,
                is_intrinsic: modifiers.is_intrinsic,
                intrinsic_range: modifiers.intrinsic_range,
                return_annotation,
                where_clause,
                body,
                side,
                class_side_range,
                attributes: pending_attrs,
                range,
                name_range,
            }))
        } else {
            Ok(BehaviorMember::Getter(GetterDef {
                name,
                generic_parameters,
                visibility: modifiers.visibility,
                visibility_range: modifiers.visibility_range,
                implementation: modifiers.implementation,
                implementation_range: modifiers.implementation_range,
                is_const: modifiers.is_const,
                const_range: modifiers.const_range,
                is_primitive: modifiers.is_primitive,
                is_final: modifiers.is_final,
                final_range: modifiers.final_range,
                is_intrinsic: modifiers.is_intrinsic,
                intrinsic_range: modifiers.intrinsic_range,
                return_annotation,
                where_clause,
                body,
                side,
                class_side_range,
                attributes: pending_attrs,
                range,
                name_range,
            }))
        }
    }

    /// Parses a single `@name` or `@name(args…)` attribute.
    ///
    /// The parenthesized argument list, if present, is the ordinary Telos
    /// call-argument Pack grammar ([`Self::parse_arg_list`], ATTR-ARGS-CALL-PACK):
    /// positional, labeled (`@retry(every: 13s, maximum: 5)`) and expansion
    /// items, with ordinary line breaking and a trailing comma. Builtin
    /// attributes are positional-only and report
    /// `attr.builtin.positional-only` for any other item.
    ///
    /// Retired spellings get no dedicated migration diagnostic: `@construct`
    /// and `@class` are keywords, not attribute names, and fail as ordinary
    /// parse errors.
    ///
    /// # Errors
    ///
    /// Returns an error if the `@` is not followed by an attribute name, or the
    /// argument list is malformed.
    fn parse_attribute(&mut self) -> ParserResult<Option<Attribute>> {
        let start = self.cur_start();
        self.bump(); // '@'
        let root_start = self.cur_start();
        let mut name = if self.eat(&Token::Data) {
            "data".to_string()
        } else if self.eat(&Token::Native) {
            "native".to_string()
        } else if self.eat(&Token::Internal) {
            "internal".to_string()
        } else if self.eat(&Token::Private) {
            "private".to_string()
        } else if self.eat(&Token::Protected) {
            "protected".to_string()
        } else if self.eat(&Token::Module) {
            "module".to_string()
        } else if self.eat(&Token::Package) {
            "package".to_string()
        } else if self.eat(&Token::Foreign) {
            "foreign".to_string()
        } else if self.eat(&Token::Intrinsic) {
            "intrinsic".to_string()
        } else {
            self.expect_identifier(&["attribute name"])?
        };
        let root = PathSegment {
            name: name.clone(),
            range: (root_start..self.prev_end).into(),
        };
        let mut members = Vec::new();
        while self.eat(&Token::Dot) {
            let member_start = self.cur_start();
            let member = self.expect_identifier(&["attribute member name"])?;
            name.push('.');
            name.push_str(&member);
            members.push(PathSegment {
                name: member,
                range: (member_start..self.prev_end).into(),
            });
        }
        let argument_start = self.cur_start();
        let call = self.eat(&Token::LParen);
        let arguments = if call {
            let arguments = self.parse_arg_list()?;
            self.expect(&Token::RParen, &["\")\""])?;
            arguments
        } else {
            Vec::new()
        };
        let range: SourceRange = (start..self.prev_end).into();
        let kind = if members.is_empty() {
            match BuiltinAttr::parse(&name) {
                Some(b) => AttrKind::Builtin(b),
                None => AttrKind::User(name.clone()),
            }
        } else {
            AttrKind::UserMember {
                name: name.clone(),
                root,
                members,
                call,
            }
        };
        if matches!(kind, AttrKind::Builtin(_))
            && let Some(item) = arguments.iter().find(|item| !matches!(item, PackItem::Positional { .. }))
        {
            let item_range = item.range();
            self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::BuiltinAttributePositionalOnly { name: name.clone() },
                range: item_range.start..item_range.end,
            });
        }
        let args = arguments
            .iter()
            .filter_map(|item| match item {
                PackItem::Positional { expr, .. } => Some(expr.clone()),
                _ => None,
            })
            .collect();
        Ok(Some(Attribute {
            argument_list_range: call.then(|| (argument_start..self.prev_end).into()),
            kind,
            name,
            args,
            arguments,
            range,
        }))
    }

    fn parse_attribute_into(&mut self, attributes: &mut Vec<Attribute>) -> ParserResult<()> {
        if let Some(attribute) = self.parse_attribute()? {
            attributes.push(attribute);
        }
        Ok(())
    }

    /// Attaches `attrs` to `member`'s `attributes` field.
    ///
    /// Attributes attach to the syntax-owned member category before semantic
    /// formation and lowering consume them.
    /// [`ClassMember::Field`] carries an attribute list too (U-ANNOT-LAYOUT
    /// §3.1), for the not-yet-implemented `@get`/`@set` derive tier.
    fn attach_attrs(&mut self, member: &mut ClassMember, attrs: Vec<Attribute>) -> ParserResult<()> {
        match member {
            ClassMember::Method(m) => m.attributes = attrs,
            ClassMember::Initializer(i) => i.attributes = attrs,
            ClassMember::Getter(g) => g.attributes = attrs,
            ClassMember::Setter(s) => s.attributes = attrs,
            ClassMember::Delegation(d) => d.attributes = attrs,
            ClassMember::Field(f) => f.attributes = attrs,
            ClassMember::StoredProperty(p) => p.attributes = attrs,
            ClassMember::Index(ix) => ix.attributes = attrs,
            ClassMember::TypeMember(t) => t.attributes = attrs,
        }
        Ok(())
    }

    /// Reports `const.no-static-receiver` for a `const` instance member of a class.
    ///
    /// Runs after attribute attachment, because a class-side member carries its
    /// side in a `Self.` declaration head. A `const` class-side
    /// method, getter, setter, or index member is legal (Static Evaluation §15.4).
    /// A `const native` member is governed by the native row of that table
    /// (Universe only, with a registered static implementation), which the
    /// semantic checker enforces.
    fn check_class_member_const_placement(&mut self, member: &ClassMember) {
        let (const_range, side, implementation) = match member {
            ClassMember::Method(method) => (method.const_range, method.side, method.implementation),
            ClassMember::Getter(getter) => (getter.const_range, getter.side, getter.implementation),
            ClassMember::Setter(setter) => (setter.const_range, setter.side, setter.implementation),
            ClassMember::Index(index) => (index.const_range, index.side, index.implementation),
            _ => return,
        };
        let Some(range) = const_range else {
            return;
        };
        if implementation == ImplementationKind::Native || implementation == ImplementationKind::Intrinsic {
            return;
        }
        let is_class_side = side == crate::ast::MemberSideSyntax::Class;
        if !is_class_side {
            self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "const.no-static-receiver: an instance member of a class cannot be declared 'const'; use a `Self.` declaration head".to_string(),
                ),
                range: range.start..range.end,
            });
        }
    }

    /// Builds the `attr.dangling` diagnostic for one or more attributes with
    /// no following class member to bind to (end-of-file or a closing `}`
    /// reached while attributes are still pending).
    fn dangling_attribute_error(&self, pending: &[Attribute]) -> SyntaxError {
        let first = pending.first().expect("dangling_attribute_error called with no pending attributes");
        SyntaxError {
            kind: SyntaxErrorKind::Message(format!(
                "attr.dangling: `@{}` has no following method, getter, or setter to attach to",
                first.name
            )),
            range: first.range.start..first.range.end,
        }
    }

    /// Parses a field declaration: bare fields are immutable and `mut`
    /// fields are mutable. `mutable` records whether the caller consumed the
    /// contextual `mut` prefix before entering this parser.
    ///
    /// Field eligibility is structural: lexer emits `FieldIdentifier`.
    /// Prefixes do not carry semantics.
    ///
    /// # Errors
    ///
    /// Returns an error if the field name is missing, the initializer
    /// expression is malformed, or the
    /// declaration is not followed by a newline, `}`, or end-of-file.
    fn parse_field_decl(
        &mut self,
        start: usize,
        mutable: bool,
        side: crate::ast::MemberSideSyntax,
        class_side_range: Option<SourceRange>,
        modifiers: ParsedModifiers,
    ) -> ParserResult<ClassMember> {
        if let Some(range) = modifiers.const_range {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("const.illegal_target: fields cannot be marked 'const'".to_string()),
                range: range.start..range.end,
            });
        }
        if modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign {
            let k = modifiers.implementation.as_str();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(format!("{k}.illegal_target: fields cannot be marked '{k}'")),
                range: modifiers.implementation_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
            });
        }
        let name_start = self.cur_start();
        let name = match self.peek().clone() {
            Token::FieldIdentifier(n) => {
                self.bump();
                n
            }
            _ => return Err(self.error_here(strs(&["field name"]))),
        };
        let name_range = (name_start..self.prev_end).into();
        let annotation = if self.eat(&Token::Colon) { Some(self.parse_type_annotation()?) } else { None };
        let default = if self.eat(&Token::Equal) { Some(self.parse_expr()?) } else { None };
        let range = (start..self.prev_end).into();
        match self.peek() {
            Token::Newline | Token::Semicolon => {
                self.bump();
            }
            Token::RBrace | Token::Eof => {}
            _ => return Err(self.error_here(strs(&["newline", "\";\"", "\"}\""]))),
        }
        Ok(ClassMember::Field(FieldDef {
            name,
            name_range,
            mutable,
            side,
            class_side_range,
            visibility: modifiers.visibility,
            visibility_range: modifiers.visibility_range,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            annotation,
            default,
            attributes: Vec::new(),
            range,
        }))
    }

    fn parse_stored_property(
        &mut self,
        start: usize,
        side: crate::ast::MemberSideSyntax,
        class_side_range: Option<SourceRange>,
        writable: bool,
        modifiers: ParsedModifiers,
    ) -> ParserResult<ClassMember> {
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["stored property name"])?;
        let name_range = (name_start..self.prev_end).into();
        let mut annotation = None;
        let mut default = None;
        let mut writable = writable;
        if self.setter_head_ahead() {
            self.bump();
            self.expect(&Token::LParen, &["\"(\""])?;
            self.expect(&Token::Underscore, &["\"_\""])?;
            self.expect(&Token::RParen, &["\")\""])?;
            writable = true;
        }
        let backing = if self.eat_contextual_word("via") {
            let backing_mutable = self.eat_contextual_word("mut");
            let field_start = self.cur_start();
            let field = match self.peek().clone() {
                Token::FieldIdentifier(field) => {
                    self.bump();
                    field
                }
                _ => return Err(self.error_here(strs(&["direct field identifier after via"]))),
            };
            let field_range: SourceRange = (field_start..self.prev_end).into();
            if self.eat(&Token::Colon) {
                annotation = Some(self.parse_type_annotation()?);
                if self.eat(&Token::Equal) {
                    default = Some(self.parse_expr()?);
                }
                crate::ast::PropertyBackingSyntax::Fused {
                    field,
                    field_range,
                    mutable: backing_mutable || writable,
                }
            } else {
                crate::ast::PropertyBackingSyntax::Existing {
                    field,
                    field_range,
                    require_mutable: backing_mutable || writable,
                }
            }
        } else {
            if self.eat(&Token::Colon) {
                annotation = Some(self.parse_type_annotation()?);
            }
            if self.eat(&Token::Equal) {
                default = Some(self.parse_expr()?);
            }
            crate::ast::PropertyBackingSyntax::Implicit
        };
        if annotation.is_none() && default.is_none() && matches!(&backing, crate::ast::PropertyBackingSyntax::Implicit) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("stored properties without an explicit type require an initializer".to_string()),
                range: start..self.prev_end,
            });
        }
        let range = self.finish_member_declaration(start)?;
        Ok(ClassMember::StoredProperty(crate::ast::StoredPropertyDef {
            side,
            class_side_range,
            name,
            name_range,
            writable,
            annotation,
            default,
            backing,
            visibility: modifiers.visibility,
            visibility_range: modifiers.visibility_range,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            attributes: Vec::new(),
            range,
        }))
    }

    fn primitive_illegal_member_target(&self, modifiers: ParsedModifiers) -> SyntaxError {
        let range = modifiers.primitive_range.expect("primitive modifier has a source range");
        SyntaxError {
            kind: SyntaxErrorKind::Message("primitive.illegal_target: 'primitive' is supported only on callable declarations".to_string()),
            range: range.start..range.end,
        }
    }

    fn final_illegal_member_target(&self, modifiers: &ParsedModifiers) -> SyntaxError {
        let range = modifiers.final_range.map(|r| r.start..r.end).unwrap_or(0..0);
        SyntaxError {
            kind: SyntaxErrorKind::Message("final.illegal_target: 'final' is only supported on methods, getters, setters, and index accessors".to_string()),
            range,
        }
    }

    fn parse_initializer_member(&mut self, start: usize, modifiers: ParsedModifiers) -> ParserResult<ClassMember> {
        if modifiers.is_final {
            return Err(self.final_illegal_member_target(&modifiers));
        }
        let init_start = self.cur_start();
        self.expect_identifier(&["`init`"])?;
        let init_range = (init_start..self.prev_end).into();
        let self_start = self.cur_start();
        self.expect_identifier(&["`Self`"])?;
        let self_range = (self_start..self.prev_end).into();
        let factory = if self.eat(&Token::Dot) {
            let name_start = self.cur_start();
            let name = self.parse_method_name()?;
            crate::ast::InitializerFactorySyntax::Named {
                name,
                name_range: (name_start..self.prev_end).into(),
                self_range,
            }
        } else {
            crate::ast::InitializerFactorySyntax::Primary { self_range }
        };
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::Callable)?;
        self.expect(&Token::LParen, &["\"(\""])?;
        let params = self.parse_selector_params(Token::RParen)?;
        self.expect(&Token::RParen, &["\")\""])?;
        self.skip_newlines_if_followed_by(&Token::Where);
        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };
        if modifiers.implementation != ImplementationKind::Telos {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("initializers must have Telos block bodies".to_string()),
                range: start..self.prev_end,
            });
        }
        self.skip_newlines_if_followed_by(&Token::LBrace);
        let body = crate::ast::MemberBody::Block(self.parse_method_block()?);
        let range = (start..self.prev_end).into();
        Ok(ClassMember::Initializer(crate::ast::InitializerDef {
            init_range,
            factory,
            generic_parameters,
            params,
            where_clause,
            visibility: modifiers.visibility,
            visibility_range: modifiers.visibility_range,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            body,
            attributes: Vec::new(),
            range,
        }))
    }

    /// Parses a single class member: a method, getter, setter, or subscript.
    ///
    /// A trailing `=` after the name marks a setter with one distinguished
    /// positional value lane; an explicit parameter list marks a method. A
    /// getter has neither and requires an explicit `-> T`; property forms are
    /// classified before this behavior-member parser.
    ///
    /// # Errors
    ///
    /// Returns an error if the member name, parameter list, or body is
    /// malformed.
    fn parse_class_member(&mut self) -> ParserResult<ClassMember> {
        if self.is_module_function_start() {
            return Err(self.function_not_top_level_error());
        }
        let modifiers = if self.is_modifier_start() || self.is_member_const_modifier_start() {
            self.parse_declaration_modifiers()?
        } else {
            ParsedModifiers::default()
        };
        if let Some(range) = modifiers.abstract_range {
            return Err(self.class_only_modifier_error("abstract", range));
        }
        if let Some(range) = modifiers.base_range {
            return Err(self.class_only_modifier_error("base", range));
        }
        if let Some(range) = modifiers.sealed_range {
            return Err(self.class_only_modifier_error("sealed", range));
        }
        let start = modifiers
            .visibility_range
            .or(modifiers.final_range)
            .or(modifiers.const_range)
            .or(modifiers.intrinsic_range)
            .or(modifiers.implementation_range)
            .or(modifiers.primitive_range)
            .map(|r| r.start)
            .unwrap_or_else(|| self.cur_start());
        if matches!(self.peek(), Token::Identifier(name) if name == "init") && matches!(self.peek_at(1), Token::Identifier(name) if name == "Self") {
            return self.parse_initializer_member(start, modifiers);
        }
        let mut side = crate::ast::MemberSideSyntax::Instance;
        let mut class_side_range = None;
        let mut class_member_mut = false;
        if self.at_contextual_word("mut") && matches!(self.peek_at(1), Token::Identifier(name) if name == "Self") && matches!(self.peek_at(2), Token::Dot) {
            self.bump();
            let self_start = self.cur_start();
            self.bump();
            class_side_range = Some((self_start..self.prev_end).into());
            self.bump();
            class_member_mut = true;
            side = crate::ast::MemberSideSyntax::Class;
        } else if matches!(self.peek(), Token::Identifier(name) if name == "Self") && matches!(self.peek_at(1), Token::Dot | Token::LBracket) {
            let self_start = self.cur_start();
            self.bump();
            class_side_range = Some((self_start..self.prev_end).into());
            side = crate::ast::MemberSideSyntax::Class;
            self.eat(&Token::Dot);
        }
        // Field grammar: bare declarations are immutable, while the
        // contextual `mut` prefix explicitly requests mutable storage. Field
        // tokens in method-shaped positions fall through and are rejected as
        // non-selector names below.
        if matches!(self.peek(), Token::Const) {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            let const_start = self.cur_start();
            self.bump();
            self.errors.push(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "`const` is not field syntax; use `_field` for an immutable field or `mut _field` for a mutable field".to_string(),
                ),
                range: const_start..self.prev_end,
            });
            // Keep parsing this recognizable legacy declaration as an
            // immutable field so the class remains a recovery boundary. The
            // recorded migration diagnostic makes parse_source reject it,
            // while parse() avoids cascading at the remaining field tokens
            // and the class's closing brace.
            return self.parse_field_decl(start, false, side, class_side_range, modifiers);
        }
        if matches!(self.peek(), Token::Let) {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            self.bump();
            let range = start..self.prev_end;
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(
                    "`let` is not field syntax; use `_field` for an immutable field or `mut _field` for a mutable field".to_string(),
                ),
                range,
            });
        }
        if self.at_contextual_word("mut") && matches!(self.peek_at(1), Token::Identifier(_)) {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            self.bump();
            return self.parse_stored_property(start, side, class_side_range, true, modifiers);
        }
        if class_member_mut && matches!(self.peek(), Token::Identifier(_)) {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            return self.parse_stored_property(start, side, class_side_range, true, modifiers);
        }
        if matches!(self.peek(), Token::Identifier(_))
            && (matches!(self.peek_next(), Token::Colon) || (matches!(self.peek_next(), Token::Equal) && !self.setter_head_ahead_at(self.pos + 1)))
        {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            return self.parse_stored_property(start, side, class_side_range, false, modifiers);
        }
        if self.starts_mut_member() && matches!(self.peek_at(1), Token::FieldIdentifier(_)) {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            self.bump();
            return self.parse_field_decl(start, true, side, class_side_range, modifiers);
        }
        if class_member_mut && matches!(self.peek(), Token::FieldIdentifier(_)) {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            return self.parse_field_decl(start, true, side, class_side_range, modifiers);
        }
        if matches!(self.peek(), Token::Class) && matches!(self.peek_next(), Token::Identifier(_)) {
            let range = start..self.cur_start() + 5;
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("help: `class foo()` is legacy syntax; use `Self.foo()`".to_string()),
                range,
            });
        }
        if matches!(self.peek(), Token::FieldIdentifier(_))
            && matches!(self.peek_next(), Token::Newline | Token::RBrace | Token::Eof | Token::Equal | Token::Colon)
        {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            return self.parse_field_decl(start, false, side, class_side_range, modifiers);
        }
        // U-INDEX (ADR-0060): a bracket subscript method (`[_ idx] { ... }` /
        // `[_ idx]=(_ value) { ... }`) is a distinct grammar production, not
        // routed through `parse_method_name` — there is no separate name
        // token at all, the brackets themselves are the whole of this
        // member's identity. Must be checked before the `Construct`/name
        // branches below, which never expect a leading `[`.
        if matches!(self.peek(), Token::LBracket) {
            let member = self.parse_index_member(start, false, modifiers)?;
            if let ClassMember::Index(mut index) = member {
                index.side = side;
                return Ok(ClassMember::Index(index));
            }
            unreachable!();
        }
        if matches!(self.peek(), Token::TypeKw) {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            self.bump();
            return self.parse_type_member_decl(start, modifiers);
        }
        if self.starts_delegation() {
            if modifiers.is_final {
                return Err(self.final_illegal_member_target(&modifiers));
            }
            if modifiers.is_primitive {
                return Err(self.primitive_illegal_member_target(modifiers));
            }
            return self.parse_stored_property(start, side, class_side_range, false, modifiers);
        }
        if matches!(self.peek(), Token::Construct) {
            let construct_start = self.cur_start();
            self.bump(); // consume `construct`
            let construct_end = self.prev_end;
            let range = construct_start..construct_end;

            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("`construct` is reserved; use `init Self(...)` or `init Self.name(...)`".to_string()),
                range,
            });
        }
        if self.eat(&Token::Static) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("`static` member syntax is retired; use a `Self.` declaration head".to_string()),
                range: start..self.prev_end,
            });
        }
        let name_start = self.cur_start();
        let name = if self.eat(&Token::SelfKw) {
            "call".to_string()
        } else if matches!(self.peek(), Token::Identifier(name) if name == "Self") {
            self.bump();
            side = crate::ast::MemberSideSyntax::Class;
            "call".to_string()
        } else {
            self.parse_method_name()?
        };
        let name_range = (name_start..self.prev_end).into();
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::Callable)?;
        let has_equal = self.setter_head_ahead();
        if has_equal {
            self.bump();
        }
        if has_equal {
            self.skip_newlines();
            self.expect(&Token::LParen, &["\"(\""])?;
            let start_value = self.cur_start();
            self.expect(&Token::Underscore, &["\"_\""])?;
            let (local_name, local_range) = if let Token::Identifier(local_name) = self.peek().clone() {
                let local_start = self.cur_start();
                self.bump();
                (local_name, Some((local_start..self.prev_end).into()))
            } else if matches!(self.peek(), Token::RParen) {
                ("value".to_string(), None)
            } else {
                return Err(self.error_here(strs(&["parameter name", "\")\""])));
            };
            let annotation = if self.eat(&Token::Colon) {
                Some(self.parse_parameter_annotation()?)
            } else {
                None
            };
            self.expect(&Token::RParen, &["\")\""])?;
            let param = ParameterDef {
                attributes: Vec::new(),
                name: local_name,
                name_range: local_range,
                label: None,
                label_range: None,
                rest_mode: RestMode::None,
                annotation,
                range: (start_value..self.prev_end).into(),
            };
            // A member signature may continue its return type on the next line.
            self.skip_newlines_if_followed_by(&Token::Arrow);
            let return_annotation = if self.eat(&Token::Arrow) {
                Some(self.parse_type_after_arrow()?)
            } else {
                None
            };
            self.skip_newlines_if_followed_by(&Token::Where);
            let where_clause = if matches!(self.peek(), Token::Where) {
                Some(self.parse_where_clause()?)
            } else {
                None
            };
            self.skip_newlines_if_followed_by(&Token::Equal);
            self.skip_newlines_if_followed_by(&Token::LBrace);
            let body = self.parse_member_body()?;
            if (modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign) && body.is_executable() {
                let k = if modifiers.implementation == ImplementationKind::Native {
                    "native"
                } else {
                    "foreign"
                };
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(format!("{k}.body_forbidden: {k} declarations cannot have a body")),
                    range: start..self.prev_end,
                });
            }
            if modifiers.is_final
                && matches!(body, MemberBody::Declaration)
                && modifiers.implementation != ImplementationKind::Native
                && !modifiers.is_intrinsic
            {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("final.requires_body: final members must have a body".to_string()),
                    range: modifiers.final_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
                });
            }
            let range = (start..self.prev_end).into();
            return Ok(ClassMember::Setter(SetterDef {
                name,
                generic_parameters,
                param,
                visibility: modifiers.visibility,
                visibility_range: modifiers.visibility_range,
                implementation: modifiers.implementation,
                implementation_range: modifiers.implementation_range,
                is_const: modifiers.is_const,
                const_range: modifiers.const_range,
                is_primitive: modifiers.is_primitive,
                is_final: modifiers.is_final,
                final_range: modifiers.final_range,
                is_intrinsic: modifiers.is_intrinsic,
                intrinsic_range: modifiers.intrinsic_range,
                return_annotation,
                where_clause,
                body,
                side,
                class_side_range,
                attributes: Vec::new(),
                range,
                name_range,
            }));
        }
        let params = if self.eat(&Token::LParen) {
            let list = self.parse_selector_params(Token::RParen)?;
            self.expect(&Token::RParen, &["\")\""])?;
            self.require_typed_method_params(&list)?;
            Some(list)
        } else {
            None
        };
        // A member signature may continue its return type on the next line.
        self.skip_newlines_if_followed_by(&Token::Arrow);
        let return_annotation = if self.eat(&Token::Arrow) {
            Some(self.parse_type_after_arrow()?)
        } else {
            None
        };
        if return_annotation.is_none() {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(if params.is_some() {
                    "methods require an explicit `-> Type` result annotation".to_string()
                } else {
                    "getters require an explicit `-> Type` result annotation".to_string()
                }),
                range: name_range.start..name_range.end,
            });
        }

        self.skip_newlines_if_followed_by(&Token::Where);

        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };

        self.skip_newlines_if_followed_by(&Token::Equal);
        self.skip_newlines_if_followed_by(&Token::LBrace);

        let body = self.parse_member_body()?;
        if (modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign) && body.is_executable() {
            let k = if modifiers.implementation == ImplementationKind::Native {
                "native"
            } else {
                "foreign"
            };
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(format!("{k}.body_forbidden: {k} declarations cannot have a body")),
                range: start..self.prev_end,
            });
        }
        if modifiers.is_final && matches!(body, MemberBody::Declaration) && modifiers.implementation != ImplementationKind::Native && !modifiers.is_intrinsic {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("final.requires_body: final members must have a body".to_string()),
                range: modifiers.final_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
            });
        }
        let range = (start..self.prev_end).into();
        if let Some(params) = params {
            Ok(ClassMember::Method(MethodDef {
                name,
                generic_parameters,
                params,
                visibility: modifiers.visibility,
                visibility_range: modifiers.visibility_range,
                implementation: modifiers.implementation,
                implementation_range: modifiers.implementation_range,
                is_const: modifiers.is_const,
                const_range: modifiers.const_range,
                is_primitive: modifiers.is_primitive,
                is_final: modifiers.is_final,
                final_range: modifiers.final_range,
                is_intrinsic: modifiers.is_intrinsic,
                intrinsic_range: modifiers.intrinsic_range,
                return_annotation,
                where_clause,
                body,
                side,
                class_side_range,
                attributes: Vec::new(),
                range,
                name_range,
            }))
        } else {
            Ok(ClassMember::Getter(GetterDef {
                name,
                generic_parameters,
                visibility: modifiers.visibility,
                visibility_range: modifiers.visibility_range,
                implementation: modifiers.implementation,
                implementation_range: modifiers.implementation_range,
                is_const: modifiers.is_const,
                const_range: modifiers.const_range,
                is_primitive: modifiers.is_primitive,
                is_final: modifiers.is_final,
                final_range: modifiers.final_range,
                is_intrinsic: modifiers.is_intrinsic,
                intrinsic_range: modifiers.intrinsic_range,
                return_annotation,
                where_clause,
                body,
                side,
                class_side_range,
                attributes: Vec::new(),
                range,
                name_range,
            }))
        }
    }

    /// Parses a bracket subscript method — `[_ idx] { ... }` /
    /// `[_ idx]=(_ value) { ... }` / `[] { ... }` / `[]=(_ value) { ... }` (U-INDEX,
    /// [ADR-0060](../../docs/adr/accepted/0060-index-operator-as-real-selector.md)).
    fn parse_index_member(&mut self, start: usize, allow_declaration: bool, modifiers: ParsedModifiers) -> ParserResult<ClassMember> {
        let name_start = self.cur_start();
        self.expect(&Token::LBracket, &["\"[\""])?;
        let params = self.parse_selector_params(Token::RBracket)?;
        if let Some(rest) = params.iter().find(|param| param.is_rest()) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::RestParameter(RestParameterErrorKind::UnsupportedInSubscript),
                range: rest.range.start..rest.range.end,
            });
        }
        self.expect(&Token::RBracket, &["\"]\""])?;
        self.require_typed_method_params(&params)?;
        let name_range: SourceRange = (name_start..self.prev_end).into();
        let generic_parameters = self.parse_optional_generic_parameters(GenericBinderContext::Callable)?;
        let accessor = if self.eat(&Token::Equal) {
            self.skip_newlines();
            self.expect(&Token::LParen, &["\"(\""])?;
            let start_value = self.cur_start();
            self.expect(&Token::Underscore, &["\"_\""])?;
            let (local_name, local_range) = if let Token::Identifier(local_name) = self.peek().clone() {
                let local_start = self.cur_start();
                self.bump();
                (local_name, Some((local_start..self.prev_end).into()))
            } else if matches!(self.peek(), Token::RParen) {
                ("value".to_string(), None)
            } else {
                return Err(self.error_here(strs(&["parameter name", "\")\""])));
            };
            let annotation = if self.eat(&Token::Colon) {
                Some(self.parse_parameter_annotation()?)
            } else {
                None
            };
            self.expect(&Token::RParen, &["\")\""])?;
            let value = ParameterDef {
                attributes: Vec::new(),
                name: local_name,
                name_range: local_range,
                label: None,
                label_range: None,
                rest_mode: RestMode::None,
                annotation,
                range: (start_value..self.prev_end).into(),
            };
            IndexAccessor::Set { value: Box::new(value) }
        } else {
            IndexAccessor::Get
        };
        // A member signature may continue its return type on the next line.
        self.skip_newlines_if_followed_by(&Token::Arrow);
        let return_annotation = if self.eat(&Token::Arrow) {
            Some(self.parse_type_after_arrow()?)
        } else {
            None
        };
        if matches!(&accessor, IndexAccessor::Get) && return_annotation.is_none() {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("index getters require an explicit `-> Type` result annotation".to_string()),
                range: name_range.start..name_range.end,
            });
        }
        self.skip_newlines_if_followed_by(&Token::Where);
        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };
        self.skip_newlines_if_followed_by(&Token::Equal);
        self.skip_newlines_if_followed_by(&Token::LBrace);
        let body = if allow_declaration || modifiers.implementation != ImplementationKind::Telos || matches!(self.peek(), Token::Equal) {
            self.parse_member_body()?
        } else {
            crate::ast::MemberBody::Block(self.parse_method_block()?)
        };
        if (modifiers.implementation == ImplementationKind::Native || modifiers.implementation == ImplementationKind::Foreign) && body.is_executable() {
            let k = if modifiers.implementation == ImplementationKind::Native {
                "native"
            } else {
                "foreign"
            };
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(format!("{k}.body_forbidden: {k} declarations cannot have a body")),
                range: start..self.prev_end,
            });
        }
        if modifiers.is_final && matches!(body, MemberBody::Declaration) && modifiers.implementation != ImplementationKind::Native && !modifiers.is_intrinsic {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message(if allow_declaration {
                    "final.requires_body: final trait members must have a provided body or be marked native".to_string()
                } else {
                    "final.requires_body: final members must have a body".to_string()
                }),
                range: modifiers.final_range.map(|r| r.start..r.end).unwrap_or(start..self.prev_end),
            });
        }
        let range = (start..self.prev_end).into();
        Ok(ClassMember::Index(IndexMethodDef {
            params,
            generic_parameters,
            accessor,
            side: crate::ast::MemberSideSyntax::Instance,
            visibility: modifiers.visibility,
            visibility_range: modifiers.visibility_range,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            is_const: modifiers.is_const,
            const_range: modifiers.const_range,
            is_primitive: modifiers.is_primitive,
            is_final: modifiers.is_final,
            final_range: modifiers.final_range,
            is_intrinsic: modifiers.is_intrinsic,
            intrinsic_range: modifiers.intrinsic_range,
            return_annotation,
            where_clause,
            body,
            attributes: Vec::new(),
            range,
            name_range,
        }))
    }

    fn looks_like_kind_expression(&self) -> bool {
        match self.peek() {
            Token::LParen => true,
            Token::Identifier(s) => s == "Type" || s == "RecordFields" || s == "TypePack" || s == "LabeledTypePack" || s == "CompleteTypePack",
            _ => false,
        }
    }

    fn parse_type_member_decl(&mut self, start: usize, modifiers: ParsedModifiers) -> ParserResult<ClassMember> {
        self.skip_newlines();
        let (selector, parameters) = if self.eat(&Token::LBracket) {
            let sel_start = self.tokens[self.pos - 1].start;
            let mut params = Vec::new();
            while !matches!(self.peek(), Token::RBracket | Token::Eof) {
                self.skip_newlines();
                let param_start = self.cur_start();
                let p_name_start = self.cur_start();
                let p_name = self.expect_identifier(&["parameter name"])?;
                let p_name_range = (p_name_start..self.prev_end).into();
                self.expect(&Token::Colon, &["\":\""])?;
                let domain = self.parse_type_member_parameter_domain()?;
                let p_range = (param_start..self.prev_end).into();
                params.push(TypeMemberParameterSyntax {
                    name: p_name,
                    name_range: p_name_range,
                    domain,
                    range: p_range,
                });
                if self.eat(&Token::Comma) {
                    self.skip_newlines();
                } else {
                    break;
                }
            }
            self.expect(&Token::RBracket, &["\"]\""])?;
            let sel_range = (sel_start..self.prev_end).into();
            (TypeMemberSelectorSyntax::Subscript { range: sel_range }, params)
        } else {
            let name_start = self.cur_start();
            let name = self.expect_identifier(&["type member name"])?;
            let name_range = (name_start..self.prev_end).into();
            let selector = TypeMemberSelectorSyntax::Named { name, range: name_range };
            let mut params = Vec::new();
            if matches!(self.peek(), Token::Less | Token::ShiftLeft) {
                self.eat_less();
                self.skip_newlines();
                while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
                    self.skip_newlines();
                    let param_start = self.cur_start();
                    let p_name_start = self.cur_start();
                    let p_name = self.expect_identifier(&["parameter name"])?;
                    let p_name_range = (p_name_start..self.prev_end).into();
                    let domain = if self.eat(&Token::Colon) {
                        self.parse_type_member_parameter_domain()?
                    } else {
                        TypeMemberParameterDomainSyntax::Kind(ClassifierSyntax::named("Type", p_name_range))
                    };
                    let p_range = (param_start..self.prev_end).into();
                    params.push(TypeMemberParameterSyntax {
                        name: p_name,
                        name_range: p_name_range,
                        domain,
                        range: p_range,
                    });
                    if self.eat(&Token::Comma) {
                        self.skip_newlines();
                    } else {
                        break;
                    }
                }
                self.skip_newlines();
                self.expect_greater()?;
            }
            (selector, params)
        };

        self.expect(&Token::Colon, &["\":\""])?;
        self.skip_newlines();
        let result = self.parse_type_member_result()?;
        self.skip_newlines_if_followed_by(&Token::Where);
        let where_clause = if matches!(self.peek(), Token::Where) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };
        let range = (start..self.prev_end).into();

        Ok(ClassMember::TypeMember(TypeMemberDef {
            selector,
            parameters,
            result,
            where_clause,
            implementation: modifiers.implementation,
            implementation_range: modifiers.implementation_range,
            attributes: Vec::new(),
            range,
        }))
    }

    fn parse_type_member_parameter_domain(&mut self) -> ParserResult<TypeMemberParameterDomainSyntax> {
        self.skip_newlines();
        if self.looks_like_kind_expression() {
            let kind = self.parse_classifier_expression()?;
            Ok(TypeMemberParameterDomainSyntax::Kind(kind))
        } else {
            let ty = self.parse_type_form()?;
            Ok(TypeMemberParameterDomainSyntax::ConstType(ty))
        }
    }

    fn parse_type_member_result(&mut self) -> ParserResult<TypeMemberResultSyntax> {
        self.skip_newlines();
        if self.looks_like_kind_expression() {
            let kind = self.parse_classifier_expression()?;
            Ok(TypeMemberResultSyntax::Kind(kind))
        } else {
            let ty = self.parse_type_form()?;
            Ok(TypeMemberResultSyntax::Type(ty))
        }
    }

    /// Parses a method name: an identifier or an overloadable operator token.
    ///
    /// # Errors
    ///
    /// Returns an error if the current token is neither an identifier nor an
    /// operator usable as a selector.
    fn parse_method_name(&mut self) -> ParserResult<String> {
        let name = match self.peek() {
            Token::FieldIdentifier(_) => {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("a field identifier cannot be used as a method name".to_string()),
                    range: self.tokens[self.pos].start..self.tokens[self.pos].end,
                });
            }
            Token::Identifier(n) => n.clone(),
            Token::Plus => "+".to_string(),
            Token::Minus => "-".to_string(),
            Token::Asterisk => "*".to_string(),
            Token::DoubleAsterisk | Token::Power => "**".to_string(),
            Token::TripleAsterisk => "***".to_string(),
            Token::Slash => "/".to_string(),
            Token::SlashTilde => "~/".to_string(),
            Token::Percent => "%".to_string(),
            Token::ShiftLeft => "<<".to_string(),
            Token::ShiftRight => ">>".to_string(),
            Token::Ampersand => "&".to_string(),
            Token::Pipe => "|".to_string(),
            Token::Caret => "^".to_string(),
            Token::Tilde => "~".to_string(),
            Token::EqualEqual => "==".to_string(),
            Token::TripleEqual => "===".to_string(),
            Token::BangEqual => "!=".to_string(),
            Token::Less => "<".to_string(),
            Token::LessEqual => "<=".to_string(),
            Token::Greater => ">".to_string(),
            Token::GreaterEqual => ">=".to_string(),
            Token::Spaceship => "<=>".to_string(),
            Token::And => "and".to_string(),
            Token::Or => "or".to_string(),
            Token::Not => "not".to_string(),
            Token::Is => "is".to_string(),
            // `class` is a declaration keyword elsewhere, but is also the
            // canonical Object class getter/setter selector.
            Token::Class => "class".to_string(),
            // `try` is a statement keyword elsewhere, but remains the
            // canonical Fiber resume selector.
            Token::Try => "try".to_string(),
            // `from` is a module-syntax keyword, but remains valid as a
            // selector for existing APIs such as `Map.from(...)`.
            Token::From => "from".to_string(),
            Token::Match => "match".to_string(),
            // `in` is the membership/iteration keyword elsewhere, but is also
            // the natural unit-observation selector (`quantity.in(unit)`).
            Token::In => "in".to_string(),
            Token::Then => "then".to_string(),
            Token::Native => "native".to_string(),
            Token::Internal => "internal".to_string(),
            Token::Private => "private".to_string(),
            Token::Protected => "protected".to_string(),
            Token::Module => "module".to_string(),
            Token::Package => "package".to_string(),
            Token::Foreign => "foreign".to_string(),
            _ => return Err(self.error_here(strs(&["identifier", "operator"]))),
        };
        self.bump();
        Ok(self.extend_selector_name(name))
    }

    fn parse_parameter_annotation(&mut self) -> ParserResult<ParameterAnnotationSyntax> {
        if let Some(mode) = self.expansion_mode_at_cursor() {
            let op_start = self.cur_start();
            self.bump();
            let operator_range = (op_start..self.prev_end).into();
            let operand = self.parse_type_annotation()?;
            let range = (op_start..self.prev_end).into();
            Ok(ParameterAnnotationSyntax::RestLane(TypePackExpansionSyntax {
                mode,
                operator_range,
                operand,
                range,
            }))
        } else {
            Ok(ParameterAnnotationSyntax::Type(self.parse_type_annotation()?))
        }
    }

    /// Parses a parenthesized parameter list. Declaration labels use the
    /// no-colon `external local` form (or just `external` when both names
    /// match). The parser preserves all three rest modes; compiler scope
    /// validation decides which member kinds may use them.
    ///
    /// Shared by method and constructor parameter lists, and — since
    /// U-INDEX/ADR-0060 substitutes `[`/`]` for `(`/`)` — bracket subscript
    /// method parameter lists too (block-literal parameters are parsed by a
    /// separate ad hoc scanner in [`Parser::parse_primary`] and never reach
    /// this function, so no block-literal guard is needed here).
    ///
    /// # Errors
    ///
    /// Returns a structured rest-parameter diagnostic (not a panic) for an
    /// invalid lane ordering or combination. `*rest` is allowed before fixed
    /// labeled parameters and may be followed by one terminal `**rest`;
    /// `**rest` is terminal; `***rest` is terminal and exclusive.
    fn parse_selector_params(&mut self, end: Token) -> ParserResult<Vec<ParameterDef>> {
        self.parse_selector_params_with_components(end, false)
    }

    fn parse_selector_params_with_components(&mut self, end: Token, data_components: bool) -> ParserResult<Vec<ParameterDef>> {
        self.skip_newlines();
        if self.peek() == &end {
            return Ok(Vec::new());
        }
        let mut params: Vec<ParameterDef> = Vec::new();
        let mut any_labeled = false;
        let mut positional_rest = false;
        let mut labeled_rest = false;
        let mut complete_rest = false;
        let mut labels = std::collections::HashMap::<String, SourceRange>::new();
        loop {
            self.skip_newlines();
            if self.peek() == &end {
                break;
            }
            let start = self.cur_start();
            let mut param_attributes = Vec::new();
            while matches!(self.peek(), Token::At) {
                self.parse_attribute_into(&mut param_attributes)?;
                self.skip_newlines();
            }
            if labeled_rest || complete_rest {
                let kind = if labeled_rest && matches!(self.peek(), Token::DoubleAsterisk) {
                    RestParameterErrorKind::DuplicateLabeled
                } else {
                    RestParameterErrorKind::AfterTerminal
                };
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::RestParameter(kind),
                    range: start..start,
                });
            }
            let rest_mode = if self.eat(&Token::TripleAsterisk) {
                Some(RestMode::Complete)
            } else if self.eat(&Token::DoubleAsterisk) {
                Some(RestMode::Labeled)
            } else if self.eat(&Token::Asterisk) {
                Some(RestMode::Positional)
            } else {
                None
            };
            if let Some(rest_mode) = rest_mode {
                let name_start = self.cur_start();
                let name = if self.eat(&Token::Underscore) {
                    "_".to_string()
                } else {
                    self.expect_identifier(&["parameter name", "\"_\""])?
                };
                let name_range = (name_start..self.prev_end).into();
                if rest_mode == RestMode::Positional && any_labeled {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::RestParameter(RestParameterErrorKind::PositionalAfterLabeled),
                        range: start..self.prev_end,
                    });
                }
                let annotation = if self.eat(&Token::Colon) {
                    Some(self.parse_parameter_annotation()?)
                } else {
                    None
                };
                let range: SourceRange = (start..self.prev_end).into();
                match rest_mode {
                    RestMode::Positional if positional_rest || complete_rest => {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::RestParameter(RestParameterErrorKind::DuplicatePositional),
                            range: range.start..range.end,
                        });
                    }
                    RestMode::Labeled if labeled_rest || complete_rest => {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::RestParameter(RestParameterErrorKind::DuplicateLabeled),
                            range: range.start..range.end,
                        });
                    }
                    RestMode::Complete if complete_rest || positional_rest || labeled_rest => {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::RestParameter(RestParameterErrorKind::CompleteConflict),
                            range: range.start..range.end,
                        });
                    }
                    _ => {}
                }
                positional_rest |= rest_mode == RestMode::Positional;
                labeled_rest |= rest_mode == RestMode::Labeled;
                complete_rest |= rest_mode == RestMode::Complete;
                params.push(ParameterDef {
                    attributes: param_attributes,
                    name,
                    name_range: Some(name_range),
                    label: None,
                    label_range: None,
                    rest_mode,
                    annotation,
                    range,
                });
            } else if self.eat(&Token::Underscore) {
                let name_start = self.cur_start();
                let name = if data_components {
                    self.expect_data_component_name()?
                } else {
                    self.expect_identifier(&["parameter name"])?
                };
                let name_range = (name_start..self.prev_end).into();
                if any_labeled || positional_rest {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::RestParameter(RestParameterErrorKind::PositionalAfterLabeledOrRest),
                        range: start..self.prev_end,
                    });
                }
                let annotation = if self.eat(&Token::Colon) {
                    Some(self.parse_parameter_annotation()?)
                } else {
                    None
                };
                let range = (start..self.prev_end).into();
                params.push(ParameterDef {
                    attributes: param_attributes,
                    name,
                    name_range: Some(name_range),
                    label: None,
                    label_range: None,
                    rest_mode: RestMode::None,
                    annotation,
                    range,
                });
            } else {
                // Reserved words remain illegal local names, but are valid
                // external labels when followed by an ordinary local name
                // (`for key`). Calls already accept the same contextual label
                // vocabulary through `label_name`.
                let first_is_identifier = matches!(self.peek(), Token::Identifier(_)) || (data_components && matches!(self.peek(), Token::FieldIdentifier(_)));
                let label_start = self.cur_start();
                let first_ident = if let Some(name) = if data_components {
                    Self::data_component_name(self.peek())
                } else {
                    Self::label_name(self.peek())
                } {
                    let name = name.to_string();
                    self.bump();
                    name
                } else {
                    return Err(self.error_here(strs(&["parameter name", "_", "*"])));
                };
                let label_range = (label_start..self.prev_end).into();
                if matches!(self.peek(), Token::Identifier(_)) || (data_components && matches!(self.peek(), Token::FieldIdentifier(_))) {
                    let name_start = self.cur_start();
                    let local_ident = if data_components {
                        self.expect_data_component_name()?
                    } else {
                        self.expect_identifier(&["parameter name"])?
                    };
                    let name_range = (name_start..self.prev_end).into();
                    let label = first_ident;
                    any_labeled = true;
                    if labels.insert(label.clone(), label_range).is_some() {
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::Message("duplicate parameter label in selector declaration".to_string()),
                            range: label_range.start..label_range.end,
                        });
                    }
                    let annotation = if self.eat(&Token::Colon) {
                        Some(self.parse_parameter_annotation()?)
                    } else {
                        None
                    };
                    params.push(ParameterDef {
                        attributes: param_attributes,
                        name: local_ident,
                        name_range: Some(name_range),
                        label: Some(label),
                        label_range: Some(label_range),
                        rest_mode: RestMode::None,
                        annotation,
                        range: (start..self.prev_end).into(),
                    });
                    self.skip_newlines();
                    if !self.eat(&Token::Comma) {
                        break;
                    }
                    continue;
                }
                if !first_is_identifier {
                    return Err(self.error_here(strs(&["local parameter name after reserved label"])));
                }
                let annotation = if self.eat(&Token::Colon) {
                    Some(self.parse_parameter_annotation()?)
                } else {
                    None
                };
                any_labeled = true;
                let external = if data_components {
                    first_ident.strip_prefix('_').unwrap_or(&first_ident).to_string()
                } else {
                    first_ident.clone()
                };
                let label = Some(external.clone());
                if labels.insert(external, label_range).is_some() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("duplicate parameter label in selector declaration".to_string()),
                        range: label_range.start..label_range.end,
                    });
                }
                params.push(ParameterDef {
                    attributes: param_attributes,
                    name: first_ident,
                    name_range: Some(label_range),
                    label,
                    label_range: Some(label_range),
                    rest_mode: RestMode::None,
                    annotation,
                    range: (start..self.prev_end).into(),
                });
            }
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
        }
        self.skip_newlines();
        Ok(params)
    }

    /// Parses `|params| expression` or `|params| { statements }` into the
    /// existing block AST node. This is shared by ordinary primary expressions
    /// and structurally-confirmed trailing closure arguments.
    fn parse_closure_literal(&mut self, body_requirement: ClosureBodyRequirement) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.expect(&Token::Pipe, &["\"|\""])?;
        self.skip_newlines();

        let mut fixed = Vec::new();
        let mut positional_rest = None;
        if !self.eat(&Token::Pipe) {
            loop {
                if self.eat(&Token::Asterisk) {
                    if positional_rest.is_some() {
                        return Err(self.error_here(strs(&["only one terminal positional rest parameter is allowed in a closure"])));
                    }
                    let rest_start = self.cur_start();
                    let rest = if self.eat(&Token::Underscore) {
                        "_".to_string()
                    } else {
                        self.expect_identifier(&["positional rest parameter name after `*`"])?
                    };
                    let annotation = if self.eat(&Token::Colon) { Some(self.parse_type_annotation()?) } else { None };
                    positional_rest = Some(ClosureParameter {
                        name: rest,
                        range: (rest_start..self.prev_end).into(),
                        annotation,
                    });
                    self.skip_newlines();
                    if !self.eat(&Token::Pipe) {
                        return Err(self.error_here(strs(&["closure positional rest parameter must be terminal"])));
                    }
                    break;
                }
                if matches!(self.peek(), Token::DoubleAsterisk | Token::TripleAsterisk) {
                    return Err(self.error_here(strs(&["closures support only positional rest parameters written `*name`"])));
                }
                let param_start = self.cur_start();
                let param = if self.eat(&Token::Underscore) {
                    "_".to_string()
                } else {
                    self.expect_identifier(&["closure positional parameter name"])?
                };
                let annotation = if self.eat(&Token::Colon) { Some(self.parse_type_annotation()?) } else { None };
                fixed.push(ClosureParameter {
                    name: param,
                    range: (param_start..self.prev_end).into(),
                    annotation,
                });
                self.skip_newlines();
                if self.eat(&Token::Pipe) {
                    break;
                }
                self.expect(&Token::Comma, &["\",\"", "\"|\""])?;
                self.skip_newlines();
            }
        }
        self.skip_newlines();

        let (body, expr_body) = if self.eat(&Token::LBrace) {
            let body = self.parse_block_statements()?;
            self.expect(&Token::RBrace, &["\"}\""])?;
            (body, false)
        } else if matches!(body_requirement, ClosureBodyRequirement::TrailingAny) {
            let expr = self.parse_expr_newline_terminated()?;
            let range = expr.range();
            (vec![Statement::Expr { expr, range }], true)
        } else if matches!(body_requirement, ClosureBodyRequirement::Any) {
            let expr = self.parse_expr()?;
            let range = expr.range();
            (vec![Statement::Expr { expr, range }], true)
        } else {
            return Err(self.error_here(strs(&["\"{\" (trailing closures require a braced body)"])));
        };

        Ok(Expr::Block(Box::new(BlockExpr {
            params: ClosureParameters { fixed, positional_rest },
            body,
            expr_body,
            is_try_clause: false,
            range: (start..self.prev_end).into(),
        })))
    }

    /// Parses an expression shorthand, braced block, or declaration-only member body.
    fn parse_member_body(&mut self) -> ParserResult<crate::ast::MemberBody> {
        match self.peek() {
            // LANG009 expression bodies are represented directly in the AST.
            Token::Equal => {
                self.bump();
                self.skip_newlines();
                Ok(crate::ast::MemberBody::Expression(self.parse_expr()?))
            }
            Token::LBrace => {
                self.bump();
                let stmts = self.parse_block_statements()?;
                self.expect(&Token::RBrace, &["\"}\""])?;
                Ok(crate::ast::MemberBody::Block(stmts))
            }
            Token::Newline | Token::RBrace | Token::Eof | Token::Semicolon => Ok(crate::ast::MemberBody::Declaration),
            _ => Err(self.error_here(strs(&["\"{\"", "newline or member terminator"]))),
        }
    }

    /// # Errors
    ///
    /// Returns an error if neither body form is present or the body is
    /// malformed.
    fn parse_method_block(&mut self) -> ParserResult<Vec<Statement>> {
        match self.peek() {
            Token::LBrace => {
                self.bump();
                let stmts = self.parse_block_statements()?;
                self.expect(&Token::RBrace, &["\"}\""])?;
                Ok(stmts)
            }
            _ => Err(self.error_here(strs(&["\"{\" (method bodies must be braced)"]))),
        }
    }

    /// Parses the statements inside a `{ }` block up to the closing `}`.
    ///
    /// Small statements are separated by `;` and each group is terminated by a
    /// newline (matching the LALRPOP `BlockStatements` rule); blank lines are
    /// ignored. Class declarations are module top-level only (PDR-0001
    /// ruling 5, U-CLASSCLOSE §6) — a nested `class` still *parses* (so the
    /// error carries a real span and the surrounding block otherwise reads
    /// normally) but is rejected right after with `class.nested_declaration`.
    ///
    /// # Errors
    ///
    /// Returns an error on a malformed statement, a missing terminating
    /// newline, or a nested `class` declaration.
    fn parse_block_statements(&mut self) -> ParserResult<Vec<Statement>> {
        let mut stmts = Vec::new();
        let mut last_trailing_semi: Option<SourceRange> = None;
        loop {
            self.skip_newlines();
            if self.is_module_function_start() {
                return Err(self.function_not_top_level_error());
            }
            match self.peek() {
                Token::RBrace | Token::Eof => break,
                // `Token::At` also dispatches here — a nested class may carry
                // header attributes too (U-ANNOT-LAYOUT §3.3), same dispatch
                // shape as the top-level `parse_top_item`, but nesting itself
                // is rejected below rather than accepted.
                //
                // A declaration starts `class Name`; `class.` is an expression
                // spelling for `self.class` and must continue through small
                // statement parsing below. `@` keeps its existing decorated
                // class-declaration path.
                Token::At | Token::Class | Token::Data | Token::Const | Token::Trait | Token::Impl | Token::TypeKw | Token::Identifier(_)
                    if matches!(self.peek(), Token::At)
                        || self.is_data_declaration_start()
                        || (matches!(self.peek(), Token::Class | Token::Data | Token::Trait) && matches!(self.peek_next(), Token::Identifier(_)))
                        || matches!(self.peek(), Token::Impl)
                        || (matches!(self.peek(), Token::TypeKw) && matches!(self.peek_next(), Token::Data))
                        || self.is_protocol_declaration_ahead() =>
                {
                    let mut header_attrs = Vec::new();
                    while matches!(self.peek(), Token::At) {
                        self.parse_attribute_into(&mut header_attrs)?;
                        self.skip_newlines();
                    }
                    if self.is_module_function_start() {
                        return Err(self.function_not_top_level_error());
                    }
                    let data_start = self.is_data_declaration_start();
                    let data_modifiers = if data_start {
                        self.parse_declaration_modifiers()?
                    } else {
                        ParsedModifiers::default()
                    };
                    let is_data = matches!(self.peek(), Token::Data);
                    let is_type_data = matches!(self.peek(), Token::TypeKw) && matches!(self.peek_next(), Token::Data);
                    let is_trait = matches!(self.peek(), Token::Trait);
                    let is_protocol = self.is_protocol_declaration_ahead();
                    let is_impl = matches!(self.peek(), Token::Impl);
                    let stmt = if is_type_data {
                        self.parse_retired_type_data(header_attrs, ParsedModifiers::default())?
                    } else if is_data {
                        self.parse_data(header_attrs, data_modifiers)?
                    } else if is_impl {
                        self.parse_impl(header_attrs)?
                    } else if is_trait {
                        self.parse_trait(header_attrs, None)?
                    } else if is_protocol {
                        self.parse_protocol(header_attrs, None)?
                    } else {
                        self.parse_class(header_attrs, ParsedModifiers::default())?
                    };
                    let (keyword_start, kw_len, decl_kind) = match &stmt {
                        Statement::Class(class_def) => (class_def.range.start, "class".len(), "class"),
                        Statement::Data(data_def) => (data_def.range.start, if is_type_data { "type data".len() } else { "data".len() }, "data"),
                        Statement::Trait(trait_def) => (trait_def.range.start, "trait".len(), "trait"),
                        Statement::Protocol(protocol_def) => (protocol_def.range.start, "protocol".len(), "protocol"),
                        Statement::Impl(impl_def) => (impl_def.range.start, "impl".len(), "impl"),
                        _ => unreachable!(),
                    };
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message(format!(
                            "{decl_kind}.nested_declaration: {decl_kind} declarations are only allowed at a module's top level, not nested inside a block"
                        )),
                        range: keyword_start..keyword_start + kw_len,
                    });
                }
                _ => {
                    loop {
                        stmts.push(self.parse_small_statement()?);
                        if matches!(self.peek(), Token::Semicolon) {
                            let semi_start = self.cur_start();
                            self.bump();
                            let semi_range = (semi_start..self.prev_end).into();
                            if matches!(self.peek(), Token::Newline | Token::RBrace | Token::Eof) {
                                last_trailing_semi = Some(semi_range);
                                break;
                            }
                        } else {
                            last_trailing_semi = None;
                            break;
                        }
                    }
                    match self.peek() {
                        Token::Newline => {
                            self.bump();
                        }
                        Token::RBrace | Token::Eof => {}
                        _ => return Err(self.error_here(strs(&["\";\"", "newline"]))),
                    }
                }
            }
        }
        if let Some(range) = last_trailing_semi
            && matches!(stmts.last(), Some(Statement::Expr { .. }))
        {
            stmts.push(Statement::Semicolon { range });
        }
        Ok(stmts)
    }

    // ── Expressions (precedence climbing) ────────────────────────────────────

    /// Parses a full expression (lowest precedence: assignment).
    ///
    /// # Errors
    ///
    /// Propagates any error from the expression grammar.
    fn parse_expr(&mut self) -> ParserResult<Expr> {
        self.parse_assignment()
    }

    /// Parses a control-header expression without allowing a following brace
    /// to attach as a trailing closure. The brace belongs to the control
    /// construct's body, even when the condition ends in a member getter or
    /// method call.
    fn parse_expr_without_trailing_closures(&mut self) -> ParserResult<Expr> {
        let previous = self.trailing_closures_enabled;
        let prev_header = self.in_then_capable_header;
        self.trailing_closures_enabled = false;
        self.in_then_capable_header = false;
        let result = self.parse_expr();
        self.trailing_closures_enabled = previous;
        self.in_then_capable_header = prev_header;
        result
    }

    fn parse_expr_in_then_capable_header(&mut self) -> ParserResult<Expr> {
        let previous = self.trailing_closures_enabled;
        let prev_header = self.in_then_capable_header;
        self.trailing_closures_enabled = false;
        self.in_then_capable_header = true;
        let result = self.parse_expr();
        self.trailing_closures_enabled = previous;
        self.in_then_capable_header = prev_header;
        result
    }

    fn with_delimited_pattern_context<T>(&mut self, f: impl FnOnce(&mut Self) -> ParserResult<T>) -> ParserResult<T> {
        let prev_tc = self.trailing_closures_enabled;
        let prev_header = self.in_then_capable_header;
        self.trailing_closures_enabled = true;
        self.in_then_capable_header = false;
        let result = f(self);
        self.trailing_closures_enabled = prev_tc;
        self.in_then_capable_header = prev_header;
        result
    }

    /// Determines whether `{` after a type/variant path or `Map` inside a pattern
    /// opens a record/map pattern rather than the body block of a control header.
    fn brace_pattern_allowed_in_header(&self) -> bool {
        if self.trailing_closures_enabled {
            return true;
        }
        if !self.in_then_capable_header {
            return false;
        }
        let token_at = |index: usize| self.tokens.get(index).map(|t| &t.token);
        if !matches!(token_at(self.pos), Some(Token::LBrace)) {
            return false;
        }
        let mut depth = 0usize;
        let mut index = self.pos;
        while let Some(tok) = token_at(index) {
            match tok {
                Token::LBrace => depth += 1,
                Token::RBrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        index += 1;
                        break;
                    }
                }
                Token::Eof => return false,
                _ => {}
            }
            index += 1;
        }
        if depth != 0 {
            return false;
        }
        let mut paren_depth = 0usize;
        let mut bracket_depth = 0usize;
        let mut brace_depth = 0usize;
        while let Some(tok) = token_at(index) {
            if paren_depth == 0 && bracket_depth == 0 && brace_depth == 0 {
                match tok {
                    Token::Then => return true,
                    Token::Else | Token::Semicolon | Token::RBrace | Token::Eof => return false,
                    Token::Newline => {
                        let next = self.skip_newlines_at(index + 1);
                        if matches!(token_at(next), Some(Token::Then | Token::Pipe | Token::And | Token::Or)) {
                            index = next;
                            continue;
                        }
                        return false;
                    }
                    _ => {}
                }
            }
            match tok {
                Token::LParen => paren_depth += 1,
                Token::RParen => paren_depth = paren_depth.saturating_sub(1),
                Token::LBracket => bracket_depth += 1,
                Token::RBracket => bracket_depth = bracket_depth.saturating_sub(1),
                Token::LBrace => brace_depth += 1,
                Token::RBrace => brace_depth = brace_depth.saturating_sub(1),
                Token::Eof => return false,
                _ => {}
            }
            index += 1;
        }
        false
    }

    /// Parses an expression for an expression-body trailing closure.
    /// Newlines immediately terminate expression parsing (so chained method calls on
    /// the following line belong to the outer call chain), and trailing closures are
    /// disabled within the body expression.
    fn parse_expr_newline_terminated(&mut self) -> ParserResult<Expr> {
        let prev_nl = self.newline_terminates_expr;
        let prev_tc = self.trailing_closures_enabled;
        self.newline_terminates_expr = true;
        self.trailing_closures_enabled = false;
        let result = self.parse_expr();
        self.newline_terminates_expr = prev_nl;
        self.trailing_closures_enabled = prev_tc;
        result
    }

    /// Parses assignments and compound assignments (right-associative).
    ///
    /// A simple `=` produces an [`Expr::Assignment`], or an [`Expr::SetProperty`]
    /// when the target is a `.property` access. A compound assignment (`+=`,
    /// `-=`, ...) desugars to an assignment of a binary operation, exactly as
    /// the LALRPOP grammar did.
    ///
    /// # Errors
    ///
    /// Propagates any error from the operand expressions.
    fn parse_assignment(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        let left = self.parse_coalesce()?;

        if (compound_op(self.peek()).is_some() || matches!(self.peek(), Token::Equal))
            && matches!(&left, Expr::GetProperty(get) if get.property.name().is_none())
        {
            return Err(self.error_here(strs(&["an immutable Tuple ordinal cannot be assigned"])));
        }
        if let Some(op) = compound_op(self.peek()) {
            let op_start = self.cur_start();
            self.bump();
            let op_range = Some((op_start..self.prev_end).into());
            let value = self.parse_assignment()?;
            let range = (start..self.prev_end).into();
            let binary = Expr::Binary(Box::new(BinaryExpr {
                op,
                op_range,
                left: left.clone(),
                right: value,
                range,
            }));
            return Ok(Expr::Assignment(Box::new(AssignmentExpr {
                name: Box::new(left),
                value: binary,
                range,
            })));
        }

        if matches!(self.peek(), Token::Equal) {
            self.bump();
            let value = self.parse_assignment()?;
            let range = (start..self.prev_end).into();
            return Ok(match left {
                Expr::GetProperty(get) => Expr::SetProperty(Box::new(SetPropertyExpr {
                    object: get.object,
                    property: get.property.name().expect("named assignment").to_owned(),
                    property_range: get.property_range,
                    value,
                    range,
                })),
                Expr::Index(ix) => Expr::SetIndex(Box::new(SetIndexExpr {
                    object: ix.object,
                    args: ix.args,
                    selector_range: ix.selector_range,
                    value,
                    range,
                })),
                other => Expr::Assignment(Box::new(AssignmentExpr {
                    name: Box::new(other),
                    value,
                    range,
                })),
            });
        }

        Ok(left)
    }

    /// Parses the non-associative Range tier between comparison and additive expressions.
    fn parse_range(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        let lower = if matches!(self.peek(), Token::DotDot | Token::DotDotEqual) {
            None
        } else {
            Some(self.parse_binary(5)?)
        };

        let upper_inclusive = match self.peek() {
            Token::DotDot => false,
            Token::DotDotEqual => true,
            _ => return Ok(lower.expect("range parser reaches this branch only after parsing an expression")),
        };
        self.bump();
        let upper = self.starts_expression().then(|| self.parse_binary(5)).transpose()?;
        if upper_inclusive && upper.is_none() {
            return Err(self.error_here(strs(&["an upper bound after `..=`"])));
        }
        if matches!(self.peek(), Token::DotDot | Token::DotDotEqual) {
            return Err(self.error_here(strs(&["end of Range expression (Range operators are non-associative)"])));
        }
        Ok(Expr::Range(Box::new(RangeExpr {
            lower,
            upper,
            upper_inclusive,
            range: (start..self.prev_end).into(),
        })))
    }

    pub(crate) fn token_starts_expression(token: &Token) -> bool {
        matches!(
            token,
            Token::If
                | Token::While
                | Token::True
                | Token::False
                | Token::Int { .. }
                | Token::Float(_)
                | Token::String(_)
                | Token::Char(_)
                | Token::StringInterp(_)
                | Token::Hash
                | Token::QuotedSymbol(_)
                | Token::Identifier(_)
                | Token::SelfKw
                | Token::Class
                | Token::Super
                | Token::LBracket
                | Token::LParen
                | Token::SetLBrace
                | Token::Pipe
                | Token::Plus
                | Token::Minus
                | Token::Not
                | Token::Tilde
                | Token::Ampersand
                | Token::DotDotDot
                | Token::LBrace
        )
    }

    /// Determines endpoint presence from grammar, not whitespace.
    fn starts_expression(&self) -> bool {
        Self::token_starts_expression(self.peek())
    }

    /// Parses a `??` null-coalescing chain (right-associative), desugaring to
    /// `Option` sends.
    ///
    /// `??` binds looser than every arithmetic/comparison operator but tighter
    /// than assignment ([lexical-structure §9](../../docs/spec/lexical-structure.md)).
    /// It is **right-associative**, so `a ?? b ?? c` groups as `a ?? (b ?? c)`,
    /// and its right operand is short-circuiting. Per ADR-0007 / values-and-absence
    /// §3.4, `a ?? b` desugars directly to the message send `a.orElse { b }`
    /// (an [`Expr::MethodCall`] whose sole argument is a zero-parameter
    /// [`Expr::Block`] wrapping `b`), so no dedicated AST node is needed.
    ///
    /// # Errors
    ///
    /// Propagates any error from the operand expressions.
    fn parse_coalesce(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        let left = self.parse_binary(1)?;
        if matches!(self.peek(), Token::CoalesceQuestion) {
            self.bump(); // '??'
            // Right-associative: recurse so `a ?? b ?? c` is `a ?? (b ?? c)`.
            let right = self.parse_coalesce()?;
            let range = (start..self.prev_end).into();
            let block = self.wrap_block_thunk(right, range);
            return Ok(Expr::MethodCall(Box::new(MethodCallExpr {
                object: left,
                method: "orElse".to_string(),
                method_range: None,
                args: vec![PackItem::Positional { expr: block, range }],
                type_arguments: None,
                invocation_authority: Default::default(),
                range,
            })));
        }
        Ok(left)
    }

    /// Desugars an interpolated string literal (ADR-0022) into a `+`-chain of
    /// stringified segments.
    ///
    /// Each [`StringSegment::Literal`] becomes an [`Expr::String`]; each
    /// [`StringSegment::Expr`] is re-parsed from its source slice and wrapped
    /// in a `toString` getter (`Expr::GetProperty`). The parts are folded left
    /// with binary `+` ([`BinaryOp::Add`]). If the first segment is an expression,
    /// an empty string accumulator `""` is seeded. For example, `"a \(x) b"` lowers to
    /// `("a " + x.toString) + " b"`.
    ///
    /// # Errors
    ///
    /// Returns a [`SyntaxError`] if any interpolated expression fails to parse,
    /// or if an interpolation body is empty (no expression).
    fn desugar_string_interp(&mut self, segments: Vec<StringSegment>, outer_range: SourceRange) -> ParserResult<Expr> {
        let starts_with_expr = matches!(segments.first(), Some(StringSegment::Expr { .. }));

        let mut acc = if starts_with_expr {
            Some(Expr::String {
                value: String::new(),
                range: outer_range,
            })
        } else {
            None
        };

        for segment in segments {
            let part = match segment {
                StringSegment::Literal(value) => Expr::String { value, range: outer_range },
                StringSegment::Expr { source, range } => {
                    // The getter reports the whole string range, as required
                    // by TDR-0073. A parser-local site identity keeps semantic
                    // call facts distinct for sibling holes that share that
                    // range.
                    self.next_interpolation_site_id = self
                        .next_interpolation_site_id
                        .checked_add(1)
                        .expect("interpolated-string syntax site identity overflow");
                    let interpolation_site = InterpolationSiteId(
                        std::num::NonZeroU64::new(self.next_interpolation_site_id).expect("interpolated-string syntax site identity is nonzero"),
                    );
                    let (expr_source, spec_part) = split_interpolation_format_spec(&source);
                    let expr_len = expr_source.len();
                    let expr_range = range.start..(range.start + expr_len);
                    if let Some((spec, spec_offset)) = spec_part {
                        if !is_valid_interpolation_format_spec(spec) {
                            let start = self.offset + range.start + spec_offset;
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::InvalidFormatSpec { spec: spec.to_string() },
                                range: start..(start + spec.len()),
                            });
                        }
                    }
                    let inner = self.parse_interp_expr(expr_source, expr_range)?;
                    let format_method = match spec_part.map(|(s, _)| s) {
                        Some("?") | Some("#?") => "toDebug",
                        _ => "toString",
                    };
                    Expr::GetProperty(Box::new(GetPropertyExpr {
                        object: inner,
                        property: format_method.to_string().into(),
                        property_range: None,
                        interpolation_site: Some(interpolation_site),
                        format_spec: spec_part.map(|(s, _)| s.to_string().into_boxed_str()),
                        range: outer_range,
                    }))
                }
            };

            acc = Some(match acc {
                None => part,
                Some(left) => Expr::Binary(Box::new(BinaryExpr {
                    op: BinaryOp::Add,
                    op_range: None,
                    left,
                    right: part,
                    range: outer_range,
                })),
            });
        }

        Ok(acc.unwrap_or(Expr::String {
            value: String::new(),
            range: outer_range,
        }))
    }

    /// Re-parses a single interpolated-expression source slice into an [`Expr`].
    ///
    /// Requires exactly one expression followed by optional trivia/newlines and EOF.
    fn parse_interp_expr(&mut self, source: &str, body_range: Range<usize>) -> ParserResult<Expr> {
        let absolute_start = self.offset + body_range.start;
        let absolute_range = (self.offset + body_range.start)..(self.offset + body_range.end);

        let mut parser = Parser::new(source, absolute_start);
        parser.next_interpolation_site_id = self.next_interpolation_site_id;

        if let Some(err) = parser.errors.first().cloned() {
            return Err(err);
        }

        parser.skip_newlines();

        if matches!(parser.peek(), Token::Eof) {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::EmptyInterpolation,
                range: absolute_range,
            });
        }

        let expr = parser.parse_expr()?;
        self.next_interpolation_site_id = parser.next_interpolation_site_id;

        parser.skip_newlines();

        if !matches!(parser.peek(), Token::Eof) {
            return Err(parser.error_here(vec!["end of interpolation".to_string()]));
        }

        Ok(expr)
    }

    /// Wraps `expr` in a zero-parameter block literal `{ expr }`, used to build
    /// the thunk operand of a `??` desugar (`a.orElse { b }`).
    ///
    /// The block has [`BlockExpr::expr_body`] set so `expr` becomes its result
    /// value; `range` spans the desugared construct.
    fn wrap_block_thunk(&self, expr: Expr, range: SourceRange) -> Expr {
        Expr::Block(Box::new(BlockExpr {
            params: ClosureParameters::default(),
            body: vec![Statement::Expr { expr, range }],
            expr_body: true,
            is_try_clause: false,
            range,
        }))
    }

    /// Wraps `body` in a single-parameter block literal `{ <param> => body }`,
    /// used to build the mapper operand of a `?.` desugar
    /// (`opt.map { x => x.m(..) }`).
    ///
    /// `param` is the synthetic receiver name that `body` references; it is not
    /// user-writable so it can never capture or shadow a source variable.
    /// `range` spans the desugared construct.
    fn wrap_block_mapper(&self, param: String, body: Expr, range: SourceRange) -> Expr {
        Expr::Block(Box::new(BlockExpr {
            params: ClosureParameters::fixed(vec![param]),
            body: vec![Statement::Expr { expr: body, range }],
            expr_body: true,
            is_try_clause: false,
            range,
        }))
    }

    /// Parses a binary-operator expression at or above precedence `min_prec`,
    /// using precedence climbing.
    ///
    /// All binary operators here are left-associative; the recursive call uses
    /// `prec + 1` to enforce that. The resulting node's span starts at the first
    /// operand and ends at the last, reproducing LALRPOP's location semantics.
    ///
    /// # Errors
    ///
    /// Propagates any error from the operand expressions.
    fn parse_binary(&mut self, min_prec: u8) -> ParserResult<Expr> {
        let start = self.cur_start();
        let mut left = if min_prec <= 4 { self.parse_range()? } else { self.parse_unary()? };
        let mut chain_operands: Option<Vec<Expr>> = None;
        let mut chain_operators: Vec<(RelationOp, SourceRange)> = Vec::new();
        loop {
            // `is`/`is!`/`is not`/`is! not`/`is in`/`is! in`/`is not in`/`is! not in`
            // sit at the equality tier (prec 3) but are not a `binary_op` entry.
            // Gated to `min_prec <= 3` so a nested RHS (`parse_binary(4)`)
            // never re-enters these arms, keeping operators from chaining through recursion.
            if min_prec <= 3 && matches!(self.peek(), Token::Is) {
                left = self.parse_is(left, start)?;
                continue;
            }
            if min_prec <= 3 && matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::In) {
                left = self.parse_not_in(left, start)?;
                continue;
            }
            if min_prec <= 3 && matches!(self.peek(), Token::In) {
                left = self.parse_in(left, start)?;
                continue;
            }
            if min_prec <= 3
                && (matches!(self.peek(), Token::Identifier(s) if s == "matches")
                    || (matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::Identifier(s) if s == "matches")))
            {
                let negated = matches!(self.peek(), Token::Not);
                let op_start = self.cur_start();
                if chain_operands.is_some()
                    || (!self.was_parenthesized(&left)
                        && matches!(
                            &left,
                            Expr::TypeTest(_) | Expr::Membership(_) | Expr::IsMembership(_) | Expr::MatchTest(_) | Expr::ComparisonChain(_)
                        ))
                    || (!self.was_parenthesized(&left)
                        && matches!(
                            &left,
                            Expr::Binary(b)
                                if matches!(
                                    b.op,
                                    BinaryOp::Equal
                                        | BinaryOp::Same
                                        | BinaryOp::NotEqual
                                        | BinaryOp::LessThan
                                        | BinaryOp::LessThanOrEqual
                                        | BinaryOp::GreaterThan
                                        | BinaryOp::GreaterThanOrEqual
                                        | BinaryOp::Compare
                                )
                        ))
                {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::MatchesChained,
                        range: op_start..self.cur_end(),
                    });
                }
                if negated {
                    self.bump(); // `not`
                }
                self.bump(); // `matches`
                let op_range: SourceRange = (op_start..self.prev_end).into();
                self.skip_newlines();
                if matches!(self.peek(), Token::Not) {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::MatchesNegationOrder,
                        range: self.cur_start()..self.cur_end(),
                    });
                }
                let pattern = self.parse_pattern()?;
                let range: SourceRange = (start..self.prev_end).into();
                if matches!(self.peek(), Token::Identifier(s) if s == "matches" || s == "understands")
                    || (matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::Identifier(s) if s == "matches"))
                    || matches!(
                        self.peek(),
                        Token::In
                            | Token::EqualEqual
                            | Token::TripleEqual
                            | Token::BangEqual
                            | Token::Less
                            | Token::LessEqual
                            | Token::Greater
                            | Token::GreaterEqual
                            | Token::Spaceship
                    )
                    || (matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::In))
                {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::MatchesChained,
                        range: self.cur_start()..self.cur_end(),
                    });
                }
                left = Expr::MatchTest(Box::new(MatchTestExpr {
                    subject: left,
                    negated,
                    pattern,
                    op_range,
                    range,
                }));
                continue;
            }
            let (prec, op) = if let Some((prec, op)) = binary_op(self.peek()) {
                (prec, RelationOp::Binary(op))
            } else if min_prec <= 4 {
                let Some(op) = contextual_relation_op(self.peek()) else {
                    if let Some(operands) = chain_operands.take() {
                        left = finish_chain(operands, std::mem::take(&mut chain_operators), (start..self.prev_end).into());
                    }
                    break;
                };
                (4, op)
            } else {
                break;
            };
            if prec < min_prec {
                break;
            }
            let left_end = self.prev_end;
            let op_start = self.cur_start();
            self.bump();
            let op_range: SourceRange = (op_start..self.prev_end).into();
            // Once an infix operator has been recognized and consumed, its
            // right-hand side is mandatory. Any intervening physical newlines
            // are therefore formatting, regardless of which operator was
            // used. Newlines are not skipped before operator recognition, so
            // completed expressions still retain their statement boundaries.
            self.skip_newlines();
            let right = self.parse_binary(prec + 1)?;
            let range = (start..self.prev_end).into();
            if let RelationOp::Binary(binary) = op.clone()
                && is_chain_relation(&binary)
            {
                if matches!(&left, Expr::Binary(expr) if matches!(&expr.op, BinaryOp::Compare)) && !self.was_parenthesized(&left) {
                    return Err(self.error_here(strs(&["parenthesize `<=>` before chaining another relation"])));
                }
                if let Some(operands) = &mut chain_operands {
                    operands.push(right);
                } else {
                    chain_operands = Some(vec![left.clone(), right]);
                }
                chain_operators.push((RelationOp::Binary(binary), op_range));
            } else if matches!(op, RelationOp::Understands) {
                if let Some(operands) = &mut chain_operands {
                    operands.push(right);
                } else {
                    chain_operands = Some(vec![left.clone(), right]);
                }
                chain_operators.push((op, op_range));
            } else {
                // An open relation chain ends before this operator; its span
                // must not reach into this operator's right operand.
                if let Some(operands) = chain_operands.take() {
                    left = finish_chain(operands, std::mem::take(&mut chain_operators), (start..left_end).into());
                }
                let RelationOp::Binary(binary) = op else {
                    unreachable!("non-chain contextual relation handled above")
                };
                left = Expr::Binary(Box::new(BinaryExpr {
                    op: binary,
                    op_range: Some(op_range),
                    left,
                    right,
                    range,
                }));
            }
        }
        if let Some(operands) = chain_operands {
            left = finish_chain(operands, chain_operators, (start..self.prev_end).into());
        }
        Ok(left)
    }

    fn was_parenthesized(&self, expr: &Expr) -> bool {
        let range = expr.range();
        self.parenthesized_ranges.contains(&(range.start, range.end))
    }

    /// Parses `x in y`.
    fn parse_in(&mut self, left: Expr, start: usize) -> ParserResult<Expr> {
        let op_start = self.cur_start();
        self.bump(); // consume `in`
        let op_range: SourceRange = (op_start..self.prev_end).into();
        if matches!(self.peek(), Token::Not) {
            return Err(self.error_here(strs(&["an expression (did you mean `not in`? Write `x not in y`)"])));
        }
        let right = self.parse_binary(4)?;
        let range = (start..self.prev_end).into();
        if matches!(self.peek(), Token::Is) {
            return Err(self.error_here(strs(&["an expression (chained `is` is not allowed — the result of `in` is a `Bool`)"])));
        }
        if matches!(self.peek(), Token::In) || (matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::In)) {
            return Err(self.error_here(strs(&["an expression (chained membership test is not allowed — the result is a `Bool`)"])));
        }
        Ok(Expr::Membership(Box::new(MembershipExpr {
            left,
            right,
            negated: false,
            op_range: Some(op_range),
            range,
        })))
    }

    /// Parses `x not in y`.
    fn parse_not_in(&mut self, left: Expr, start: usize) -> ParserResult<Expr> {
        let op_start = self.cur_start();
        self.bump(); // consume `not`
        self.bump(); // consume `in`
        let op_range: SourceRange = (op_start..self.prev_end).into();
        if matches!(self.peek(), Token::Not) {
            return Err(self.error_here(strs(&["an expression (did you mean `not in`? Write `x not in y`)"])));
        }
        let right = self.parse_binary(4)?;
        let range = (start..self.prev_end).into();
        if matches!(self.peek(), Token::Is) {
            return Err(self.error_here(strs(&["an expression (chained `is` is not allowed — the result of `not in` is a `Bool`)"])));
        }
        if matches!(self.peek(), Token::In) || (matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::In)) {
            return Err(self.error_here(strs(&["an expression (chained membership test is not allowed — the result is a `Bool`)"])));
        }
        Ok(Expr::Membership(Box::new(MembershipExpr {
            left,
            right,
            negated: true,
            op_range: Some(op_range),
            range,
        })))
    }

    /// Parses the `is` operator suite following `left`: the semantic type
    /// test `is T` / `is not T` (`docs/spec/lang/typing/type-tests.md` §3), and
    /// the separately owned candidate-membership forms `is in`, `is! in`,
    /// `is not in`, `is! not in`.
    ///
    /// The type-test right operand is a type form, never a runtime
    /// expression, and the test is a dedicated [`Expr::TypeTest`] node rather
    /// than a message send. The retired strict spelling `is! T` is rejected
    /// with [`SyntaxErrorKind::LegacyStrictTypeTest`].
    fn parse_is(&mut self, left: Expr, start: usize) -> ParserResult<Expr> {
        let op_start = self.cur_start();
        self.bump(); // consume `is`
        let is_end = self.prev_end;

        // Strict suffix: `!` contiguous with `is` (no whitespace). A `!`
        // preceded by whitespace is not strict, and — post-U-NEG — a bare
        // `!` elsewhere in expression position is itself a parse error, so
        // this adjacency check is unambiguous.
        let strict = matches!(self.peek(), Token::Bang) && self.cur_start() == is_end;
        if strict {
            self.bump(); // consume `!`
        }

        // `not` particle: greedy, always the negation particle here — never
        // a prefix on the RHS.
        let negate = self.eat(&Token::Not);

        if matches!(self.peek(), Token::In) {
            self.bump(); // consume `in`
            let op_range: SourceRange = (op_start..self.prev_end).into();
            if matches!(self.peek(), Token::Not) {
                return Err(self.error_here(strs(&["an expression (did you mean `is not in` or `is! not in`?)"])));
            }
            let candidates = self.parse_binary(4)?;
            let range = (start..self.prev_end).into();
            if matches!(self.peek(), Token::Is) {
                return Err(self.error_here(strs(&["an expression (chained `is` is not allowed — the result of `is in` is a `Bool`)"])));
            }
            if matches!(self.peek(), Token::In) || (matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::In)) {
                return Err(self.error_here(strs(&["an expression (chained membership test is not allowed — the result is a `Bool`)"])));
            }
            return Ok(Expr::IsMembership(Box::new(IsMembershipExpr {
                left,
                candidates,
                strict,
                negated: negate,
                op_range: Some(op_range),
                range,
            })));
        }

        let op_range: SourceRange = (op_start..self.prev_end).into();
        if strict {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::LegacyStrictTypeTest,
                range: op_range.start..op_range.end,
            });
        }

        let target = self.parse_type_form()?;
        let range = (start..self.prev_end).into();

        if matches!(self.peek(), Token::Is) {
            let chained = self.cur_start();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::ChainedTypeTest,
                range: chained..chained + 2,
            });
        }
        if matches!(self.peek(), Token::In) || (matches!(self.peek(), Token::Not) && matches!(self.peek_next(), Token::In)) {
            return Err(self.error_here(strs(&["an expression (chained membership test is not allowed — the result is a `Bool`)"])));
        }

        Ok(Expr::TypeTest(Box::new(TypeTestExpr {
            subject: left,
            target,
            negated: negate,
            op_range,
            range,
        })))
    }

    /// Parses a prefix unary expression (`+x`, `-x`, `not x`, `~x`), or
    /// delegates to [`Parser::parse_call`].
    ///
    /// All four operators lower to bare getter sends (`+`, `-`, `not`, `~`).
    /// `not` is the sole boolean-negation prefix (`syntax/grammar.md`'s
    /// `unary := ( "+" | "-" | "not" | "~" ) unary`,
    /// `syntax/expressions.md` precedence table row 9). U-NEG retires prefix
    /// `!` (`Token::Bang`) as an expression operator — `Token::Bang` now
    /// survives only inside the lexer's `!=` (`Token::BangEqual`)
    /// disambiguation; a bare `!` in expression position is a parse error.
    ///
    /// # Errors
    ///
    /// Propagates any error from the operand expression.
    fn parse_unary(&mut self) -> ParserResult<Expr> {
        if matches!(self.peek(), Token::Ampersand) {
            return self.parse_callable_reference();
        }
        let op = match self.peek() {
            Token::Plus => UnaryOp::Plus,
            Token::Minus => UnaryOp::Minus,
            Token::Not => UnaryOp::Not,
            Token::Tilde => UnaryOp::BitNot,
            _ => return self.parse_power(),
        };
        let start = self.cur_start();
        self.bump();
        let op_range: SourceRange = (start..self.prev_end).into();
        let expr = self.parse_unary()?;
        let range = (start..self.prev_end).into();
        Ok(Expr::Unary(Box::new(UnaryExpr {
            op,
            op_range: Some(op_range),
            expr,
            range,
        })))
    }

    /// Parses power expression: `power := postfix [ "**" unary ]`
    fn parse_power(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        let left = self.parse_call()?;
        if matches!(self.peek(), Token::DoubleAsterisk | Token::Power) {
            let op_start = self.cur_start();
            self.bump(); // consume `**`
            let op_range: SourceRange = (op_start..self.prev_end).into();
            let right = self.parse_unary()?;
            let range = (start..self.prev_end).into();
            return Ok(Expr::Binary(Box::new(BinaryExpr {
                op: BinaryOp::Power,
                op_range: Some(op_range),
                left,
                right,
                range,
            })));
        }
        Ok(left)
    }

    /// Parses postfix `.property` accesses and `.method(args)` calls over a
    /// primary expression.
    ///
    /// Member access left-associates; a following `(` turns an access into a
    /// method call.
    ///
    /// # Errors
    ///
    /// Propagates any error from the primary expression, property name, or
    /// argument list.
    fn parse_call(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        let mut expr = self.parse_primary()?;
        let mut trailing_target = TrailingTarget::None;
        loop {
            if matches!(self.peek(), Token::Newline) {
                if self.newline_terminates_expr {
                    break;
                }
                let mut next = self.pos;
                while matches!(self.tokens.get(next).map(|lexeme| &lexeme.token), Some(Token::Newline)) {
                    next += 1;
                }
                let continues_postfix = matches!(
                    self.tokens.get(next).map(|lexeme| &lexeme.token),
                    Some(Token::Dot | Token::QuestionDot | Token::ColonColon | Token::Hash)
                );
                let continues_labelled_closure = trailing_target == TrailingTarget::MemberSend
                    && (self.starts_labelled_braced_closure_literal(next) || self.starts_labelled_expression_closure_literal(next));
                if continues_postfix || continues_labelled_closure {
                    while self.pos < next {
                        self.bump();
                    }
                } else {
                    break;
                }
            }

            if trailing_target == TrailingTarget::MemberSend {
                if self.trailing_closures_enabled
                    && matches!(self.peek(), Token::LBrace)
                    && !(matches!(expr, Expr::TypeForm(_)) && self.starts_record_construction())
                {
                    let end_before = self.cur_start();
                    let closure = self.parse_brace_block()?;
                    expr = self.attach_trailing_arguments(
                        expr,
                        vec![PackItem::Positional {
                            expr: closure,
                            range: (end_before..self.prev_end).into(),
                        }],
                        self.prev_end,
                    )?;
                    // Keep eligibility for a following labelled closure on
                    // the same member send, including when it starts after a
                    // newline (`send { ... }\n  label: { ... }`).
                    trailing_target = TrailingTarget::MemberSend;
                    continue;
                }
                if self.trailing_closures_enabled
                    && let Some((args, end)) = self.parse_trailing_closure_arguments()?
                {
                    expr = self.attach_trailing_arguments(expr, args, end)?;
                    // Keep member-send eligibility for a following labeled
                    // trailing closure (`send || {} label: || {}`).
                    trailing_target = TrailingTarget::MemberSend;
                    continue;
                }
            }

            // An adjacent lowercase callable head followed by a balanced
            // generic list and '(' is a call, not a generic type value.
            // Use the same disambiguation as an explicit receiver send.
            if let Expr::Var { value, range: name_range } = &expr
                && self.method_type_arguments_follow(value)
            {
                let name = value.clone();
                let name_range = *name_range;
                let type_arguments = Some(self.parse_method_type_arguments()?);
                self.expect(&Token::LParen, &["\"(\""])?;
                let args = self.parse_arg_list()?;
                self.expect(&Token::RParen, &["\")\""])?;
                expr = Expr::UnqualifiedCall(Box::new(UnqualifiedCallExpr {
                    name,
                    name_range: Some(name_range),
                    type_arguments,
                    args,
                    range: (start..self.prev_end).into(),
                }));
                trailing_target = TrailingTarget::MemberSend;
                continue;
            }

            if matches!(self.peek(), Token::Less | Token::ShiftLeft) && self.cur_start() == self.prev_end && self.is_type_arguments_ahead() {
                if let Some(origin) = Self::expr_to_type_annotation(&expr) {
                    self.eat_less();
                    self.skip_newlines();
                    let mut arguments = Vec::new();
                    while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
                        arguments.push(self.parse_generic_argument()?);
                        if self.eat(&Token::Comma) {
                            self.skip_newlines();
                        } else {
                            break;
                        }
                    }
                    self.skip_newlines();
                    self.expect_greater()?;
                    let range = (start..self.prev_end).into();
                    expr = Expr::TypeForm(Box::new(TypeAnnotation {
                        expr: TypeAnnotationExpr::Application {
                            origin: Box::new(origin),
                            arguments,
                            range,
                        },
                        range,
                    }));
                    trailing_target = TrailingTarget::MemberSend;
                    continue;
                }
            }

            if self.trailing_closures_enabled && matches!(self.peek(), Token::LBrace) && self.starts_record_construction() {
                if let Some((target, generic_arguments)) = Self::extract_record_construction_target(&expr) {
                    if target.root == "Map" && target.members.is_empty() {
                        let type_args = match &generic_arguments {
                            None => None,
                            Some(arguments) => {
                                let Some(arguments) = arguments.iter().map(|argument| argument.as_single().cloned()).collect::<Option<Vec<_>>>() else {
                                    break;
                                };
                                Some(arguments)
                            }
                        };
                        expr = self.parse_map_literal(start, target, type_args)?;
                        trailing_target = TrailingTarget::None;
                        continue;
                    }
                    let entries = self.parse_record_construction_entries()?;
                    let range = (start..self.prev_end).into();
                    expr = Expr::RecordConstruction(Box::new(RecordConstructionExpr {
                        target,
                        generic_arguments,
                        entries,
                        range,
                    }));
                    trailing_target = TrailingTarget::None;
                    continue;
                }
            }

            if !matches!(
                self.peek(),
                Token::Dot | Token::QuestionDot | Token::LParen | Token::ColonColon | Token::LBracket
            ) {
                break;
            }
            if self.eat(&Token::QuestionDot) {
                expr = self.parse_optional_send(expr, start)?;
                trailing_target = TrailingTarget::None;
            } else if self.eat(&Token::ColonColon) {
                expr = self.parse_associated_suffix(expr, start)?;
                trailing_target = TrailingTarget::None;
            } else if self.eat(&Token::Dot) {
                if let Token::Int { digits, radix: 10 } = self.peek()
                    && self.cur_start() == self.prev_end
                {
                    let property = PropertyKey::Ordinal(digits.clone());
                    let digit_start = self.cur_start();
                    self.bump();
                    if matches!(self.peek(), Token::LParen) || self.method_type_arguments_follow("ordinal") {
                        return Err(self.error_here(strs(&["an ordinal projection without method arguments"])));
                    }
                    expr = Expr::GetProperty(Box::new(GetPropertyExpr {
                        object: expr,
                        property,
                        property_range: Some((digit_start..self.prev_end).into()),
                        interpolation_site: None,
                        format_spec: None,
                        range: (start..self.prev_end).into(),
                    }));
                    trailing_target = TrailingTarget::None;
                    continue;
                }
                let is_method_call = matches!(self.peek_next(), Token::LParen);
                let field_kind = if is_method_call {
                    None
                } else {
                    match self.peek() {
                        Token::FieldIdentifier(_) => Some(FieldKind::Source),
                        _ => None,
                    }
                };
                if let Some(kind) = field_kind {
                    if !matches!(expr, Expr::SelfVar { .. }) {
                        return Err(self.error_here(strs(&["a field on `self` (fields are direct receiver state; only `self._field` is valid)"])));
                    }
                    let value = self.parse_property_name()?;
                    let range = (start..self.prev_end).into();
                    expr = Expr::Field { value, kind, range };
                    trailing_target = TrailingTarget::None;
                    continue;
                }
                let property_start = self.cur_start();
                let property = self.parse_property_name()?;
                let property_range = Some((property_start..self.prev_end).into());
                // `value.method<T>(...)`: explicit method type arguments. Only a
                // lowercase selector qualifies, so `Module.Type<T>(...)` keeps
                // parsing as a qualified generic type application.
                let type_arguments = if self.method_type_arguments_follow(&property) {
                    Some(self.parse_method_type_arguments()?)
                } else {
                    None
                };
                if self.eat(&Token::LParen) {
                    let args = self.parse_arg_list()?;
                    self.expect(&Token::RParen, &["\")\""])?;
                    let range = (start..self.prev_end).into();
                    expr = Expr::MethodCall(Box::new(MethodCallExpr {
                        object: expr,
                        method: property,
                        method_range: property_range,
                        args,
                        type_arguments,
                        invocation_authority: Default::default(),
                        range,
                    }));
                } else {
                    let range = (start..self.prev_end).into();
                    expr = Expr::GetProperty(Box::new(GetPropertyExpr {
                        object: expr,
                        property: property.into(),
                        property_range,
                        interpolation_site: None,
                        format_spec: None,
                        range,
                    }));
                }
                trailing_target = TrailingTarget::MemberSend;
            } else if self.eat(&Token::LParen) {
                let args = self.parse_arg_list()?;
                self.expect(&Token::RParen, &["\")\""])?;
                let range = (start..self.prev_end).into();
                expr = match expr {
                    Expr::Var { value, range: name_range } => Expr::UnqualifiedCall(Box::new(UnqualifiedCallExpr {
                        name: value,
                        name_range: Some(name_range),
                        type_arguments: None,
                        args,
                        range,
                    })),
                    expr => Expr::MethodCall(Box::new(MethodCallExpr {
                        object: expr,
                        method: "call".to_string(),
                        method_range: None,
                        args,
                        type_arguments: None,
                        invocation_authority: Default::default(),
                        range,
                    })),
                };
                trailing_target = TrailingTarget::MemberSend;
            } else if self.eat(&Token::LBracket) {
                // U-INDEX (ADR-0060): the bracket's contents are a full
                // call-shaped argument list — positional + `label:`,
                // identical grammar to `(...)` call args (`xs[i, j]`,
                // `cache[key, default: fallback]`), not a single expression.
                // Reuses `parse_arg_list` verbatim, which already
                // short-circuits on an immediately-closing delimiter
                // (`xs[]`, zero-arity).
                let selector_start = self.tokens[self.pos.saturating_sub(1)].start;
                let args = self.parse_arg_list()?;
                self.expect(&Token::RBracket, &["\"]\""])?;
                let selector_range = (selector_start..self.prev_end).into();
                let range = (start..self.prev_end).into();
                expr = Expr::Index(Box::new(IndexExpr {
                    object: expr,
                    args,
                    selector_range: Some(selector_range),
                    range,
                }));
                trailing_target = TrailingTarget::None;
            }
        }
        Ok(expr)
    }

    fn extract_record_construction_target(expr: &Expr) -> Option<(StaticSymbolRef, Option<Vec<GenericArgumentSyntax>>)> {
        match expr {
            Expr::Var { value, range } if value.chars().next().is_some_and(|c| c.is_uppercase()) => Some((
                StaticSymbolRef {
                    root: value.clone(),
                    root_range: *range,
                    members: Vec::new(),
                    range: *range,
                },
                None,
            )),
            Expr::TypeForm(ann) => match &ann.expr {
                TypeAnnotationExpr::Reference(sym) => Some((sym.clone(), None)),
                TypeAnnotationExpr::Application { origin, arguments, .. } => {
                    if let TypeAnnotationExpr::Reference(sym) = &origin.expr {
                        Some((sym.clone(), Some(arguments.clone())))
                    } else {
                        None
                    }
                }
                _ => None,
            },
            Expr::GetProperty(gp) => {
                let (mut sym, args) = Self::extract_record_construction_target(&gp.object)?;
                if args.is_some() {
                    return None;
                }
                sym.members.push(PathSegment {
                    name: gp.property.name()?.to_owned(),
                    range: gp.property_range.unwrap_or(gp.range),
                });
                sym.range = (sym.range.start..gp.range.end).into();
                Some((sym, None))
            }
            _ => None,
        }
    }

    fn starts_record_construction(&self) -> bool {
        if !matches!(self.peek(), Token::LBrace) {
            return false;
        }
        let mut next = self.pos + 1;
        while next < self.tokens.len() && matches!(self.tokens[next].token, Token::Newline) {
            next += 1;
        }
        if next < self.tokens.len() {
            match &self.tokens[next].token {
                Token::RBrace | Token::Power | Token::DoubleAsterisk | Token::LBracket => true,
                _ if Self::data_component_name(&self.tokens[next].token).is_some() => {
                    let mut after_ident = next + 1;
                    while after_ident < self.tokens.len() && matches!(self.tokens[after_ident].token, Token::Newline) {
                        after_ident += 1;
                    }
                    after_ident < self.tokens.len() && matches!(self.tokens[after_ident].token, Token::Colon)
                }
                _ => false,
            }
        } else {
            false
        }
    }

    fn parse_record_construction_entries(&mut self) -> ParserResult<Vec<RecordConstructionEntry>> {
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();
        let mut entries = Vec::new();
        let mut labels = std::collections::HashMap::<String, SourceRange>::new();
        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            self.skip_newlines();
            if matches!(self.peek(), Token::RBrace) {
                break;
            }
            let entry_start = self.cur_start();
            let label_start = self.cur_start();
            let bare_identifier = matches!(self.peek(), Token::Identifier(_));
            let label = if let Some(name) = Self::data_component_name(self.peek()) {
                let name = name.to_string();
                self.bump();
                name
            } else {
                return Err(self.error_here(strs(&["entry label"])));
            };
            let label_range: SourceRange = (label_start..self.prev_end).into();

            if let Some(_prev) = labels.insert(label.clone(), label_range) {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message(format!("duplicate entry label `{label}` in record construction")),
                    range: label_range.start..label_range.end,
                });
            }

            self.skip_newlines();
            let value = if self.eat(&Token::Colon) {
                self.skip_newlines();
                self.parse_expr()?
            } else if bare_identifier && matches!(self.peek(), Token::Comma | Token::RBrace) {
                Expr::Var {
                    value: label.clone(),
                    range: label_range,
                }
            } else {
                return Err(self.error_here(strs(&["\":\"", "record entry separator"])));
            };
            let entry_range = (entry_start..self.prev_end).into();

            entries.push(RecordConstructionEntry {
                label,
                label_range,
                value,
                range: entry_range,
            });

            self.skip_newlines();
            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else if !matches!(self.peek(), Token::RBrace) {
                break;
            }
        }
        self.expect(&Token::RBrace, &["\"}\""])?;
        Ok(entries)
    }

    /// Parses the prefix `&` callable-reference production. The receiver is
    /// parsed with a small postfix loop so the final `.`/`::` and its selector
    /// specification remain syntax owned by the reference rather than being
    /// interpreted as an ordinary call.
    fn parse_callable_reference(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.bump(); // `&`
        let ampersand_range: SourceRange = (start..self.prev_end).into();
        let mut receiver = self.parse_primary()?;

        loop {
            let receiver_start = receiver.range().start;
            if matches!(self.peek(), Token::Newline) {
                let next = self.skip_newlines_at(self.pos);
                let continues = matches!(
                    self.tokens.get(next).map(|lexeme| &lexeme.token),
                    Some(Token::Dot | Token::QuestionDot | Token::ColonColon)
                );
                if continues {
                    while self.pos < next {
                        self.bump();
                    }
                } else {
                    break;
                }
            }

            if matches!(self.peek(), Token::Less | Token::ShiftLeft) && self.cur_start() == self.prev_end && self.is_type_arguments_ahead() {
                if let Some(origin) = Self::expr_to_type_annotation(&receiver) {
                    self.eat_less();
                    self.skip_newlines();
                    let mut arguments = Vec::new();
                    while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
                        arguments.push(self.parse_generic_argument()?);
                        if self.eat(&Token::Comma) {
                            self.skip_newlines();
                        } else {
                            break;
                        }
                    }
                    self.skip_newlines();
                    self.expect_greater()?;
                    let range = (receiver_start..self.prev_end).into();
                    receiver = Expr::TypeForm(Box::new(TypeAnnotation {
                        expr: TypeAnnotationExpr::Application {
                            origin: Box::new(origin),
                            arguments,
                            range,
                        },
                        range,
                    }));
                    continue;
                }
            }

            match self.peek() {
                Token::Hash => {
                    let separator_start = self.cur_start();
                    let selector = self.parse_selector_spec_after_hash()?;
                    let member = match &selector {
                        SelectorSpecSyntax::Exact(exact) if exact.is_subscript => CallableReferenceMemberSyntax::Subscript(selector),
                        SelectorSpecSyntax::Pattern(pattern) if matches!(pattern.base, SelectorPatternBaseSyntax::Subscript) => {
                            CallableReferenceMemberSyntax::Subscript(selector)
                        }
                        SelectorSpecSyntax::Exact(exact) => CallableReferenceMemberSyntax::Named {
                            name: exact.base.clone(),
                            name_range: exact.base_range,
                            selector: selector.clone(),
                        },
                        SelectorSpecSyntax::Pattern(pattern) => CallableReferenceMemberSyntax::Named {
                            name: match &pattern.base {
                                SelectorPatternBaseSyntax::Named(name) => name.clone(),
                                SelectorPatternBaseSyntax::Subscript => "[]".to_string(),
                                SelectorPatternBaseSyntax::Wildcard => "_".to_string(),
                            },
                            name_range: pattern.base_range,
                            selector: selector.clone(),
                        },
                    };
                    let range = (start..self.prev_end).into();
                    return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                        ampersand_range,
                        target: CallableReferenceTarget::Unbound {
                            receiver: Box::new(receiver),
                            member,
                            separator_range: (separator_start..separator_start + 1).into(),
                        },
                        range,
                    })));
                }
                Token::Dot => {
                    let is_target = !self.has_reference_separator_after(self.pos + 1);
                    let separator_start = self.cur_start();
                    self.bump();
                    let name_start = self.cur_start();
                    if matches!(
                        self.peek(),
                        Token::Plus
                            | Token::Minus
                            | Token::Asterisk
                            | Token::DoubleAsterisk
                            | Token::Power
                            | Token::TripleAsterisk
                            | Token::Slash
                            | Token::SlashTilde
                            | Token::Percent
                            | Token::ShiftLeft
                            | Token::ShiftRight
                            | Token::Ampersand
                            | Token::Pipe
                            | Token::Caret
                            | Token::Tilde
                            | Token::EqualEqual
                            | Token::TripleEqual
                            | Token::BangEqual
                            | Token::Less
                            | Token::LessEqual
                            | Token::Greater
                            | Token::GreaterEqual
                            | Token::Spaceship
                    ) {
                        let name = self.parse_method_name()?;
                        let name_range = (name_start..self.prev_end).into();
                        if is_target {
                            let selector = self.parse_named_selector_spec(name, name_range)?;
                            let range = (start..self.prev_end).into();
                            return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                                ampersand_range,
                                target: CallableReferenceTarget::Bound {
                                    receiver: Box::new(receiver),
                                    member: CallableReferenceMemberSyntax::Operator(selector),
                                    separator_range: (separator_start..separator_start + 1).into(),
                                },
                                range,
                            })));
                        }
                    }
                    let name = self.parse_property_name()?;
                    let name_range = (name_start..self.prev_end).into();
                    if is_target {
                        let selector = self.parse_named_selector_spec(name.clone(), name_range)?;
                        let member = CallableReferenceMemberSyntax::Named { name, name_range, selector };
                        let range = (start..self.prev_end).into();
                        return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                            ampersand_range,
                            target: CallableReferenceTarget::Bound {
                                receiver: Box::new(receiver),
                                member,
                                separator_range: (separator_start..separator_start + 1).into(),
                            },
                            range,
                        })));
                    }

                    if self.eat(&Token::LParen) {
                        let args = self.parse_arg_list()?;
                        self.expect(&Token::RParen, &["\")\""])?;
                        let range = (receiver_start..self.prev_end).into();
                        receiver = Expr::MethodCall(Box::new(MethodCallExpr {
                            object: receiver,
                            method: name,
                            method_range: Some(name_range),
                            args,
                            type_arguments: None,
                            invocation_authority: Default::default(),
                            range,
                        }));
                    } else {
                        let range = (receiver_start..self.prev_end).into();
                        receiver = Expr::GetProperty(Box::new(GetPropertyExpr {
                            object: receiver,
                            property: name.into(),
                            property_range: Some(name_range),
                            interpolation_site: None,
                            format_spec: None,
                            range,
                        }));
                    }
                }
                Token::ColonColon => {
                    let is_target = !self.has_reference_separator_after(self.pos + 1);
                    let separator_start = self.cur_start();
                    self.bump();
                    let separator_range = (separator_start..self.prev_end).into();
                    if is_target && matches!(self.peek(), Token::LBracket) {
                        let selector = self.parse_callable_reference_subscript()?;
                        let range = (start..self.prev_end).into();
                        return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                            ampersand_range,
                            target: CallableReferenceTarget::Associated {
                                receiver: Box::new(receiver),
                                separator_range,
                                member: CallableReferenceMemberSyntax::Subscript(selector),
                            },
                            range,
                        })));
                    }
                    let name_start = self.cur_start();
                    if matches!(
                        self.peek(),
                        Token::Plus
                            | Token::Minus
                            | Token::Asterisk
                            | Token::DoubleAsterisk
                            | Token::Power
                            | Token::TripleAsterisk
                            | Token::Slash
                            | Token::SlashTilde
                            | Token::Percent
                            | Token::ShiftLeft
                            | Token::ShiftRight
                            | Token::Ampersand
                            | Token::Pipe
                            | Token::Caret
                            | Token::Tilde
                            | Token::EqualEqual
                            | Token::TripleEqual
                            | Token::BangEqual
                            | Token::Less
                            | Token::LessEqual
                            | Token::Greater
                            | Token::GreaterEqual
                            | Token::Spaceship
                    ) {
                        let name = self.parse_method_name()?;
                        let name_range = (name_start..self.prev_end).into();
                        if is_target {
                            let selector = self.parse_named_selector_spec(name, name_range)?;
                            let range = (start..self.prev_end).into();
                            return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                                ampersand_range,
                                target: CallableReferenceTarget::Associated {
                                    receiver: Box::new(receiver),
                                    separator_range,
                                    member: CallableReferenceMemberSyntax::Operator(selector),
                                },
                                range,
                            })));
                        }
                    }
                    let name = self.parse_property_name()?;
                    let name_range = (name_start..self.prev_end).into();
                    if is_target {
                        let selector = self.parse_named_selector_spec(name.clone(), name_range)?;
                        let member = CallableReferenceMemberSyntax::Named { name, name_range, selector };
                        let range = (start..self.prev_end).into();
                        return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                            ampersand_range,
                            target: CallableReferenceTarget::Associated {
                                receiver: Box::new(receiver),
                                separator_range,
                                member,
                            },
                            range,
                        })));
                    }
                    receiver = self.parse_associated_suffix(receiver, receiver_start)?;
                }
                Token::QuestionDot => {
                    self.bump();
                    receiver = self.parse_optional_send(receiver, receiver_start)?;
                }
                Token::LParen => {
                    let is_primary_data_constructor = matches!(&receiver, Expr::TypeForm(_))
                        || matches!(
                            &receiver,
                            Expr::Var { value, .. } if value.chars().next().is_some_and(char::is_uppercase)
                        );
                    if is_primary_data_constructor {
                        let selector_start = self.cur_start();
                        self.bump();
                        let (prefix, suffix, gap_range, end) = self.parse_selector_spec_slots(Token::RParen)?;
                        if gap_range.is_some() {
                            return Err(SyntaxError {
                                kind: SyntaxErrorKind::Message("primary data-constructor references require an exact selector".to_string()),
                                range: selector_start..end,
                            });
                        }
                        let mut slots = prefix;
                        slots.extend(suffix);
                        let receiver = match receiver {
                            receiver @ Expr::TypeForm(_) => receiver,
                            receiver => Expr::TypeForm(Box::new(
                                Self::expr_to_type_annotation(&receiver).expect("uppercase primary constructor head is a type reference"),
                            )),
                        };
                        let range = (start..end).into();
                        return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                            ampersand_range,
                            target: CallableReferenceTarget::PrimaryDataConstructor {
                                receiver: Box::new(receiver),
                                slots,
                                selector_range: (selector_start..end).into(),
                            },
                            range,
                        })));
                    }
                    self.bump();
                    let args = self.parse_arg_list()?;
                    self.expect(&Token::RParen, &["\")\""])?;
                    let range = (receiver_start..self.prev_end).into();
                    receiver = match receiver {
                        Expr::Var { value, range: name_range } => Expr::UnqualifiedCall(Box::new(UnqualifiedCallExpr {
                            name: value,
                            name_range: Some(name_range),
                            type_arguments: None,
                            args,
                            range,
                        })),
                        object => Expr::MethodCall(Box::new(MethodCallExpr {
                            object,
                            method: "call".to_string(),
                            method_range: None,
                            args,
                            type_arguments: None,
                            invocation_authority: Default::default(),
                            range,
                        })),
                    };
                }
                Token::LBracket => {
                    let selector = self.parse_callable_reference_subscript()?;
                    let range = (start..self.prev_end).into();
                    return Ok(Expr::CallableReference(Box::new(CallableReferenceExpr {
                        ampersand_range,
                        target: CallableReferenceTarget::Bound {
                            receiver: Box::new(receiver),
                            member: CallableReferenceMemberSyntax::Subscript(selector),
                            separator_range: (receiver_start..receiver_start).into(),
                        },
                        range,
                    })));
                }
                _ => break,
            }
        }

        Err(self.error_here(strs(&["`.`, `#`, or `::` after `&` receiver"])))
    }

    /// Returns whether a later member separator belongs to the receiver
    /// postfix chain. Delimited selector/call arguments are skipped, while a
    /// binary operator or statement boundary ends the chain.
    fn has_reference_separator_after(&self, mut index: usize) -> bool {
        let mut parens = 0usize;
        let mut brackets = 0usize;
        let mut braces = 0usize;
        while let Some(lexeme) = self.tokens.get(index) {
            match &lexeme.token {
                Token::LParen => parens += 1,
                Token::RParen => {
                    if parens == 0 {
                        return false;
                    }
                    parens -= 1;
                }
                Token::LBracket => brackets += 1,
                Token::RBracket => {
                    if brackets == 0 {
                        return false;
                    }
                    brackets -= 1;
                }
                Token::LBrace => braces += 1,
                Token::RBrace => {
                    if braces == 0 {
                        return false;
                    }
                    braces -= 1;
                }
                Token::Dot | Token::QuestionDot | Token::ColonColon | Token::Hash if parens == 0 && brackets == 0 && braces == 0 => return true,
                Token::Newline if parens == 0 && brackets == 0 && braces == 0 => {
                    let next = self.skip_newlines_at(index);
                    if !matches!(
                        self.tokens.get(next).map(|token| &token.token),
                        Some(Token::Dot | Token::QuestionDot | Token::ColonColon | Token::Hash)
                    ) {
                        return false;
                    }
                    index = next;
                    continue;
                }
                Token::Comma | Token::Semicolon | Token::Eof | Token::Equal if parens == 0 && brackets == 0 && braces == 0 => return false,
                token
                    if parens == 0
                        && brackets == 0
                        && braces == 0
                        && (binary_op(token).is_some() || matches!(token, Token::And | Token::Or | Token::In | Token::Is)) =>
                {
                    return false;
                }
                _ => {}
            }
            index += 1;
        }
        false
    }

    /// Parses the optional selector signature/pattern after a named reference
    /// base. The selector text remains a [`SelectorSpecSyntax`] node and is
    /// never lowered as an invocation argument pack.
    fn parse_named_selector_spec(&mut self, base: String, base_range: SourceRange) -> ParserResult<SelectorSpecSyntax> {
        let base_start = base_range.start;
        let selector = if self.eat(&Token::LParen) {
            let (prefix, suffix, gap_range, end) = self.parse_selector_spec_slots(Token::RParen)?;
            let range = (base_start..end).into();
            if let Some(gap_range) = gap_range {
                SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Named(base),
                    kind: telos_common::selector::SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Method),
                    prefix,
                    suffix,
                    gap_range: Some(gap_range),
                    base_range,
                    range,
                })
            } else {
                let mut slots = prefix;
                slots.extend(suffix);
                SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                    base,
                    kind: telos_common::selector::SelectorKind::Method,
                    slots,
                    is_subscript: false,
                    base_range,
                    range,
                })
            }
        } else if self.eat(&Token::Equal) {
            let _marker_start = self.tokens[self.pos.saturating_sub(1)].start;
            if self.eat(&Token::LParen) {
                self.expect(&Token::Underscore, &["\"_\""])?;
                self.expect(&Token::RParen, &["\")\""])?;
                let range = (base_start..self.prev_end).into();
                SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                    base,
                    kind: telos_common::selector::SelectorKind::Setter,
                    slots: Vec::new(),
                    is_subscript: false,
                    base_range,
                    range,
                })
            } else {
                let range = (base_start..self.prev_end).into();
                SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Named(base),
                    kind: telos_common::selector::SelectorKindPattern::NamedAccessors,
                    prefix: Vec::new(),
                    suffix: Vec::new(),
                    gap_range: None,
                    base_range,
                    range,
                })
            }
        } else if self.eat(&Token::DotDotDot) {
            let gap_range = (self.tokens[self.pos.saturating_sub(1)].start..self.prev_end).into();
            let range = (base_start..self.prev_end).into();
            SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                base: SelectorPatternBaseSyntax::Named(base),
                kind: telos_common::selector::SelectorKindPattern::AnyNamed,
                prefix: Vec::new(),
                suffix: Vec::new(),
                gap_range: Some(gap_range),
                base_range,
                range,
            })
        } else {
            let range = (base_start..self.prev_end).into();
            SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                base,
                kind: telos_common::selector::SelectorKind::Getter,
                slots: Vec::new(),
                is_subscript: false,
                base_range,
                range,
            })
        };

        if matches!(self.peek(), Token::ColonColon) {
            return Err(self.error_message_here("callable references use one `.` or `::`; the second separator is obsolete"));
        }
        Ok(selector)
    }

    fn parse_callable_reference_subscript(&mut self) -> ParserResult<SelectorSpecSyntax> {
        let bracket_start = self.cur_start();
        self.expect(&Token::LBracket, &["\"[\""])?;
        let (prefix, suffix, gap_range, mut end) = self.parse_selector_spec_slots(Token::RBracket)?;
        let setter = if self.eat(&Token::Equal) {
            if self.eat(&Token::LParen) {
                self.expect(&Token::Underscore, &["\"_\""])?;
                self.expect(&Token::RParen, &["\")\""])?;
                end = self.prev_end;
                Some(true)
            } else {
                Some(false)
            }
        } else {
            None
        };
        let base_range = (bracket_start..bracket_start + 1).into();
        let range = (bracket_start..end).into();
        let mut slots = prefix.clone();
        slots.extend(suffix.clone());
        let kind = match setter {
            Some(true) => telos_common::selector::SelectorKind::SubscriptSet,
            _ => telos_common::selector::SelectorKind::SubscriptGet,
        };
        if let Some(gap_range) = gap_range {
            return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                base: SelectorPatternBaseSyntax::Subscript,
                kind: if matches!(setter, Some(false)) {
                    telos_common::selector::SelectorKindPattern::AnySubscript
                } else {
                    telos_common::selector::SelectorKindPattern::Exact(kind)
                },
                prefix,
                suffix,
                gap_range: Some(gap_range),
                base_range,
                range,
            }));
        }
        Ok(SelectorSpecSyntax::Exact(ExactSelectorSyntax {
            base: String::new(),
            kind,
            slots,
            is_subscript: true,
            base_range,
            range,
        }))
    }

    fn parse_associated_suffix(&mut self, receiver: Expr, start: usize) -> ParserResult<Expr> {
        let first_separator_range: SourceRange = (self.tokens[self.pos.saturating_sub(1)].start..self.prev_end).into();

        if matches!(self.peek(), Token::Hash) {
            let h_start = self.cur_start();
            self.bump();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("associated member syntax does not use `#` after `::`".to_string()),
                range: h_start..self.prev_end,
            });
        }

        if matches!(self.peek(), Token::DotDotDot) {
            let dot_start = self.cur_start();
            self.bump();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("associated family capture uses `&receiver::name`, not a bare ellipsis".to_string()),
                range: dot_start..self.prev_end,
            });
        }

        if matches!(self.peek(), Token::LBracket) {
            let bracket_start = self.cur_start();
            self.bump(); // consume '['
            let (prefix, suffix, gap_range, mut end) = self.parse_selector_spec_slots(Token::RBracket)?;
            if gap_range.is_some() {
                return Err(SyntaxError {
                    kind: SyntaxErrorKind::Message("associated selector lookup does not accept family ellipses; use `&receiver::name...`".to_string()),
                    range: bracket_start..end,
                });
            }
            let setter = if self.eat(&Token::Equal) {
                self.expect(&Token::LParen, &["\"(_)\""])?;
                self.expect(&Token::Underscore, &["\"_\""])?;
                self.expect(&Token::RParen, &["\")\""])?;
                end = self.prev_end;
                true
            } else {
                false
            };
            let base_range = (bracket_start..bracket_start + 1).into();
            let range = (bracket_start..end).into();
            let mut slots = prefix;
            slots.extend(suffix);
            let exact = ExactSelectorSyntax {
                base: String::new(),
                kind: if setter {
                    telos_common::selector::SelectorKind::SubscriptSet
                } else {
                    telos_common::selector::SelectorKind::SubscriptGet
                },
                slots,
                is_subscript: true,
                base_range,
                range,
            };
            let whole_range = (start..end).into();
            return Ok(Expr::AssociatedLookup(Box::new(AssociatedLookupExpr {
                receiver,
                first_separator_range,
                member: AssociatedMemberSyntax::Subscript(exact),
                range: whole_range,
            })));
        }

        if matches!(
            self.peek(),
            Token::Plus
                | Token::Minus
                | Token::Asterisk
                | Token::DoubleAsterisk
                | Token::Power
                | Token::TripleAsterisk
                | Token::Slash
                | Token::SlashTilde
                | Token::Percent
                | Token::ShiftLeft
                | Token::ShiftRight
                | Token::Ampersand
                | Token::Pipe
                | Token::Caret
                | Token::Tilde
                | Token::EqualEqual
                | Token::TripleEqual
                | Token::BangEqual
                | Token::Less
                | Token::LessEqual
                | Token::Greater
                | Token::GreaterEqual
                | Token::Spaceship
        ) {
            let base_start = self.cur_start();
            let op_name = self.parse_method_name()?;
            let base_range = (base_start..self.prev_end).into();
            let slots = if self.eat(&Token::LParen) {
                let (prefix, suffix, gap_range, _end) = self.parse_selector_spec_slots(Token::RParen)?;
                if gap_range.is_some() {
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::Message("associated selector lookup does not accept family ellipses; use `&receiver::name...`".to_string()),
                        range: base_start..self.prev_end,
                    });
                }
                let mut slots = prefix;
                slots.extend(suffix);
                slots
            } else if matches!(op_name.as_str(), "not" | "~") {
                Vec::new()
            } else {
                vec![SelectorSlotSyntax {
                    slot: SelectorSlot::Positional,
                    range: base_range,
                }]
            };
            let range = (base_start..self.prev_end).into();
            let exact = ExactSelectorSyntax {
                base: op_name,
                kind: SelectorKind::Method,
                slots,
                is_subscript: false,
                base_range,
                range,
            };
            let whole_range = (start..self.prev_end).into();
            return Ok(Expr::AssociatedLookup(Box::new(AssociatedLookupExpr {
                receiver,
                first_separator_range,
                member: AssociatedMemberSyntax::Operator(SelectorSpecSyntax::Exact(exact)),
                range: whole_range,
            })));
        }

        let base_start = self.cur_start();
        let base = self.parse_property_name()?;
        let base_range = (base_start..self.prev_end).into();

        if matches!(self.peek(), Token::LParen) {
            self.bump(); // consume '('
            let args = self.parse_arg_list()?;
            self.expect(&Token::RParen, &["\")\""])?;
            let range = (start..self.prev_end).into();
            return Ok(Expr::AssociatedInvoke(Box::new(AssociatedInvokeExpr {
                receiver,
                first_separator_range,
                base,
                base_range,
                args,
                range,
            })));
        }

        if self.eat(&Token::ColonColon) {
            let first_lookup = Expr::AssociatedLookup(Box::new(AssociatedLookupExpr {
                receiver,
                first_separator_range,
                member: AssociatedMemberSyntax::Named(AssociatedNamedMemberSyntax {
                    base,
                    base_range,
                    mode: AssociatedNamedMode::Getter,
                    range: (base_start..self.prev_end).into(),
                }),
                range: (start..self.prev_end).into(),
            }));
            return self.parse_associated_suffix(first_lookup, start);
        }

        if matches!(self.peek(), Token::DotDotDot) {
            let dot_start = self.cur_start();
            self.bump();
            return Err(SyntaxError {
                kind: SyntaxErrorKind::Message("associated family capture uses `&receiver::name`, not a bare ellipsis".to_string()),
                range: dot_start..self.prev_end,
            });
        }

        // Implicit getter: `owner::name`
        let member_range = (base_start..self.prev_end).into();
        let whole_range = (start..self.prev_end).into();
        Ok(Expr::AssociatedLookup(Box::new(AssociatedLookupExpr {
            receiver,
            first_separator_range,
            member: AssociatedMemberSyntax::Named(AssociatedNamedMemberSyntax {
                base,
                base_range,
                mode: AssociatedNamedMode::Getter,
                range: member_range,
            }),
            range: whole_range,
        })))
    }

    fn skip_newlines_at(&self, mut pos: usize) -> usize {
        while matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Newline)) {
            pos += 1;
        }
        pos
    }

    fn find_closure_closing_pipe(&self, pos: usize) -> Option<usize> {
        let mut pos = pos;
        if !matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Pipe)) {
            return None;
        }
        pos = self.skip_newlines_at(pos + 1);
        if matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Pipe)) {
            return Some(pos);
        }
        loop {
            if matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Asterisk)) {
                pos = self.skip_newlines_at(pos + 1);
                if !matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Identifier(_) | Token::Underscore)) {
                    return None;
                }
                pos = self.skip_newlines_at(pos + 1);
                if matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Colon)) {
                    pos = self.skip_newlines_at(pos + 1);
                    pos = self.skip_type_annotation_at(pos);
                }
                return if matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Pipe)) {
                    Some(pos)
                } else {
                    None
                };
            }
            if !matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Identifier(_) | Token::Underscore)) {
                return None;
            }
            pos = self.skip_newlines_at(pos + 1);
            if matches!(self.tokens.get(pos).map(|lexeme| &lexeme.token), Some(Token::Colon)) {
                pos = self.skip_newlines_at(pos + 1);
                pos = self.skip_type_annotation_at(pos);
            }
            match self.tokens.get(pos).map(|lexeme| &lexeme.token) {
                Some(Token::Pipe) => return Some(pos),
                Some(Token::Comma) => pos = self.skip_newlines_at(pos + 1),
                _ => return None,
            }
        }
    }

    fn skip_type_annotation_at(&self, mut pos: usize) -> usize {
        let mut depth: usize = 0;
        while let Some(lexeme) = self.tokens.get(pos) {
            match &lexeme.token {
                Token::Newline => {
                    pos += 1;
                }
                Token::LParen | Token::LBracket | Token::Less => {
                    depth += 1;
                    pos += 1;
                }
                Token::RParen | Token::RBracket | Token::Greater => {
                    depth = depth.saturating_sub(1);
                    pos += 1;
                }
                Token::Comma | Token::Pipe if depth == 0 => {
                    break;
                }
                Token::Eof => break,
                _ => {
                    pos += 1;
                }
            }
        }
        pos
    }

    /// Non-consuming recognizer for exactly the closure grammar accepted by
    /// `parse_closure_literal(Braced)`.
    fn starts_braced_closure_literal(&self, pos: usize) -> bool {
        let closing_pipe_pos = match self.find_closure_closing_pipe(pos) {
            Some(p) => p,
            None => return false,
        };
        let after = self.skip_newlines_at(closing_pipe_pos + 1);
        matches!(self.tokens.get(after).map(|lexeme| &lexeme.token), Some(Token::LBrace))
    }

    /// Non-consuming recognizer for single-expression trailing closure bodies
    /// (`|params| expr` without braces).
    fn starts_expression_closure_literal(&self, pos: usize) -> bool {
        let closing_pipe_pos = match self.find_closure_closing_pipe(pos) {
            Some(p) => p,
            None => return false,
        };
        let after = self.skip_newlines_at(closing_pipe_pos + 1);
        match self.tokens.get(after).map(|lexeme| &lexeme.token) {
            Some(Token::LBrace) | None => false,
            Some(token) => Self::token_starts_expression(token),
        }
    }

    fn starts_labelled_braced_closure_literal(&self, pos: usize) -> bool {
        self.tokens.get(pos).is_some_and(|lexeme| Self::label_name(&lexeme.token).is_some())
            && matches!(self.tokens.get(pos + 1).map(|lexeme| &lexeme.token), Some(Token::Colon))
            && (self.starts_braced_closure_literal(pos + 2)
            // A bare brace is contextual zero-argument trailing-closure
            // sugar, valid here because the label already establishes a
            // member-send argument position.
            || matches!(self.tokens.get(pos + 2).map(|lexeme| &lexeme.token), Some(Token::LBrace)))
    }

    fn starts_labelled_expression_closure_literal(&self, pos: usize) -> bool {
        self.tokens.get(pos).is_some_and(|lexeme| Self::label_name(&lexeme.token).is_some())
            && matches!(self.tokens.get(pos + 1).map(|lexeme| &lexeme.token), Some(Token::Colon))
            && self.starts_expression_closure_literal(pos + 2)
    }

    /// Parses the closure-only, unparenthesized arguments attached to an
    /// explicit member send. A positional clause may be followed by labeled
    /// clauses; subsequent positional clauses are deliberately unsupported.
    fn parse_trailing_closure_arguments(&mut self) -> ParserResult<Option<(Vec<PackItem>, usize)>> {
        let mut args = Vec::new();
        let positional = self.starts_braced_closure_literal(self.pos) || self.starts_expression_closure_literal(self.pos);
        let labelled = self.starts_labelled_braced_closure_literal(self.pos) || self.starts_labelled_expression_closure_literal(self.pos);
        if !positional && !labelled {
            return Ok(None);
        }

        let mut parse_one = |parser: &mut Self, labelled: bool| -> ParserResult<()> {
            let start = parser.cur_start();
            let label = if labelled {
                let label = Self::label_name(parser.peek()).expect("validated trailing label").to_string();
                let label_start = parser.cur_start();
                parser.bump();
                parser.expect(&Token::Colon, &["\":\""])?;
                Some(PackLabel::Static {
                    text: label,
                    range: (label_start..parser.prev_end).into(),
                })
            } else {
                None
            };
            let expr = if matches!(parser.peek(), Token::LBrace) {
                parser.parse_brace_block()?
            } else {
                parser.parse_closure_literal(ClosureBodyRequirement::TrailingAny)?
            };
            let range = (start..parser.prev_end).into();
            args.push(match label {
                Some(label) => PackItem::Labeled { label, value: expr, range },
                None => PackItem::Positional { expr, range },
            });
            Ok(())
        };

        parse_one(self, labelled)?;
        while self.eat(&Token::Comma) {
            self.skip_newlines();
            if !self.starts_labelled_braced_closure_literal(self.pos) && !self.starts_labelled_expression_closure_literal(self.pos) {
                return Err(self.error_here(strs(&["labeled trailing closure after `,`"])));
            }
            parse_one(self, true)?;
        }
        Ok(Some((args, self.prev_end)))
    }

    fn attach_trailing_arguments(&self, expr: Expr, args: Vec<PackItem>, end: usize) -> ParserResult<Expr> {
        match expr {
            Expr::GetProperty(get) => Ok(Expr::MethodCall(Box::new(MethodCallExpr {
                object: get.object,
                method: get.property.name().ok_or_else(|| self.error_here(strs(&["a named method"])))?.to_owned(),
                method_range: get.property_range,
                args,
                type_arguments: None,
                invocation_authority: Default::default(),
                range: (get.range.start..end).into(),
            }))),
            Expr::MethodCall(mut call) => {
                call.args.extend(args);
                call.range.end = end;
                Ok(Expr::MethodCall(call))
            }
            Expr::UnqualifiedCall(mut call) => {
                call.args.extend(args);
                call.range.end = end;
                Ok(Expr::UnqualifiedCall(call))
            }
            Expr::TypeForm(_) => {
                let range = (expr.range().start..end).into();
                Ok(Expr::MethodCall(Box::new(MethodCallExpr {
                    object: expr,
                    method: "call".to_string(),
                    method_range: None,
                    args,
                    type_arguments: None,
                    invocation_authority: Default::default(),
                    range,
                })))
            }
            _ => Err(SyntaxError {
                kind: SyntaxErrorKind::Message("internal parser error: trailing closure target is not a member send".to_string()),
                range: end..end,
            }),
        }
    }

    /// Desugars a `?.` optional send over `object`, given the enclosing
    /// expression's `start` offset.
    ///
    /// Per ADR-0007 / values-and-absence §3.4, `opt?.foo` desugars to
    /// `opt.map { x => x.foo }` and `opt?.bar(a)` to `opt.map { x => x.bar(a) }`.
    /// The mapper block's parameter is a synthetic, non-user-writable receiver
    /// name, so the inner send can never capture a source variable. Chained
    /// `?.` left-associates through [`Parser::parse_call`], so the first `None`
    /// short-circuits the rest.
    ///
    /// # Errors
    ///
    /// Propagates any error from the property name or argument list.
    fn parse_optional_send(&mut self, object: Expr, start: usize) -> ParserResult<Expr> {
        // A synthetic receiver name. The leading space is not lexable as an
        // identifier, so it cannot collide with any user-written variable.
        let recv_name = " recv".to_string();
        let property = self.parse_property_name()?;
        let inner = if self.eat(&Token::LParen) {
            let args = self.parse_arg_list()?;
            self.expect(&Token::RParen, &["\")\""])?;
            let range = (start..self.prev_end).into();
            Expr::MethodCall(Box::new(MethodCallExpr {
                object: Expr::Var {
                    value: recv_name.clone(),
                    range,
                },
                method: property,
                method_range: None,
                args,
                type_arguments: None,
                invocation_authority: Default::default(),
                range,
            }))
        } else {
            let range = (start..self.prev_end).into();
            Expr::GetProperty(Box::new(GetPropertyExpr {
                object: Expr::Var {
                    value: recv_name.clone(),
                    range,
                },
                property: property.into(),
                property_range: None,
                interpolation_site: None,
                format_spec: None,
                range,
            }))
        };
        let range = (start..self.prev_end).into();
        let mapper = self.wrap_block_mapper(recv_name, inner, range);
        Ok(Expr::MethodCall(Box::new(MethodCallExpr {
            object,
            method: "map".to_string(),
            method_range: None,
            args: vec![PackItem::Positional { expr: mapper, range }],
            type_arguments: None,
            invocation_authority: Default::default(),
            range,
        })))
    }

    /// Parses a property name after `.`: an identifier, the `class` keyword,
    /// or an overloadable operator token.
    ///
    /// The operator arms mirror [`Parser::parse_method_name`]'s set exactly
    /// (U-ERR-FIX SUPER-OP-SYNTAX) so a `super.<operator>(...)` send parses
    /// wherever an ordinary `.<operator>(...)` send already does — e.g.
    /// `super.+(other)` super-calling an overridden `+` — closing the gap
    /// where operator methods were overridable but not super-callable.
    ///
    /// # Errors
    ///
    /// Returns an error if the token following `.` is none of the above.
    fn parse_property_name(&mut self) -> ParserResult<String> {
        let name = match self.peek().clone() {
            Token::Identifier(name) | Token::FieldIdentifier(name) => name,
            Token::Class => "class".to_string(),
            // `try` is a genuine reserved keyword (statement-leading, ADR-0031
            // §4) but must still resolve as an ordinary selector in message
            // position — `fiber.try(...)`/`fiber.try` (`Fiber#try`, ADR-0030)
            // predates this unit and must keep parsing.
            Token::Try => "try".to_string(),
            // `from` is reserved in module preambles but remains valid in
            // message-send position (`Map.from(...)`).
            Token::From => "from".to_string(),
            Token::Match => "match".to_string(),
            // `in` stays a keyword in expression position (`x in xs`) but is a
            // valid selector after `.` (`quantity.in(unit)`).
            Token::In => "in".to_string(),
            // `then` is a grammar delimiter in conditionals and `let` bodies,
            // but a valid selector after `.` (`pipeline.then(step)`).
            Token::Then => "then".to_string(),
            // `type` is a declaration keyword but a valid selector after `.`
            // (`field.type`).
            Token::TypeKw => "type".to_string(),
            Token::Plus => "+".to_string(),
            Token::Minus => "-".to_string(),
            Token::Asterisk => "*".to_string(),
            Token::Power | Token::DoubleAsterisk => "**".to_string(),
            Token::TripleAsterisk => "***".to_string(),
            Token::Slash => "/".to_string(),
            Token::SlashTilde => "~/".to_string(),
            Token::Percent => "%".to_string(),
            Token::ShiftLeft => "<<".to_string(),
            Token::ShiftRight => ">>".to_string(),
            Token::Ampersand => "&".to_string(),
            Token::Pipe => "|".to_string(),
            Token::Caret => "^".to_string(),
            Token::Tilde => "~".to_string(),
            Token::EqualEqual => "==".to_string(),
            Token::TripleEqual => "===".to_string(),
            Token::BangEqual => "!=".to_string(),
            Token::Less => "<".to_string(),
            Token::LessEqual => "<=".to_string(),
            Token::Greater => ">".to_string(),
            Token::GreaterEqual => ">=".to_string(),
            Token::Spaceship => "<=>".to_string(),
            Token::And => "and".to_string(),
            Token::Or => "or".to_string(),
            Token::Not => "not".to_string(),
            Token::Is => "is".to_string(),
            Token::Native => "native".to_string(),
            Token::Internal => "internal".to_string(),
            Token::Private => "private".to_string(),
            Token::Protected => "protected".to_string(),
            Token::Module => "module".to_string(),
            Token::Package => "package".to_string(),
            Token::Foreign => "foreign".to_string(),
            _ => return Err(self.error_here(strs(&["identifier", "\"class\"", "operator"]))),
        };
        self.bump();
        Ok(self.extend_selector_name(name))
    }

    /// Extends a selector base with syntax that is lexed as separate punctuation
    /// while preserving adjacency. This keeps `try!` and `*args` ordinary names
    /// without making those spellings expression-level identifiers.
    fn extend_selector_name(&mut self, mut name: String) -> String {
        if let Some(next) = self.tokens.get(self.pos)
            && next.start == self.prev_end
            && matches!(next.token, Token::Bang)
        {
            self.bump();
            name.push('!');
        }
        if matches!(name.as_str(), "*" | "**" | "***")
            && let Some(next) = self.tokens.get(self.pos)
            && next.start == self.prev_end
            && let Token::Identifier(suffix) = &next.token
        {
            name.push_str(suffix);
            self.bump();
        }
        name
    }

    /// Parses an explicit brace-delimited Closure expression.
    ///
    /// # Errors
    ///
    /// Returns an error if the braces or the enclosed statements are
    /// malformed.
    fn parse_brace_block(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.expect(&Token::LBrace, &["\"{\""])?;
        let body = self.parse_block_statements()?;
        self.expect(&Token::RBrace, &["\"}\""])?;
        let range = (start..self.prev_end).into();
        Ok(Expr::Block(Box::new(BlockExpr {
            params: ClosureParameters::default(),
            body,
            expr_body: false,
            is_try_clause: false,
            range,
        })))
    }

    /// Parses a brace-delimited lexical body for control flow. Unlike
    /// `parse_brace_block`, this does not create an `Expr::Block` Closure.
    fn parse_lexical_block(&mut self) -> ParserResult<LexicalBlock> {
        let start = self.cur_start();
        self.expect(&Token::LBrace, &["\"{\""])?;
        let body = self.parse_block_statements()?;
        self.expect(&Token::RBrace, &["\"}\""])?;
        Ok(LexicalBlock {
            body,
            range: (start..self.prev_end).into(),
        })
    }

    /// Wraps a preceding handler send for the next clause of the same `try`.
    fn wrap_expr_as_block(expr: Expr) -> Expr {
        let range = expr.range();
        Expr::Block(Box::new(BlockExpr {
            params: ClosureParameters::default(),
            body: vec![Statement::Expr { expr, range }],
            expr_body: true,
            is_try_clause: true,
            range,
        }))
    }

    /// Parses source `if` as lexical control flow, not as Closure-valued sends.
    ///
    /// # Errors
    ///
    /// Returns an error if the condition, parentheses, or either arm's body
    /// is malformed.
    fn parse_if(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.bump(); // 'if'
        if self.eat(&Token::Let) {
            let pattern = self.parse_pattern()?;
            let annotation = if self.eat(&Token::Colon) { Some(self.parse_type_annotation()?) } else { None };
            self.expect(&Token::Equal, &["\"=\""])?;
            let value = self.parse_expr_in_then_capable_header()?;
            let then_branch = self.parse_conditional_consequent()?;
            let else_branch = self.parse_conditional_alternative()?;
            let range = (start..self.prev_end).into();
            return Ok(Expr::IfLet(Box::new(IfLetExpr {
                pattern,
                annotation,
                value,
                then_branch,
                else_branch,
                range,
            })));
        }
        let condition = self.parse_expr_in_then_capable_header()?;
        let then_branch = self.parse_conditional_consequent()?;
        let else_branch = self.parse_conditional_alternative()?;
        let range = (start..self.prev_end).into();
        Ok(Expr::If(Box::new(IfExpr {
            condition,
            then_branch,
            else_branch,
            range,
        })))
    }

    /// Parses the consequent of a conditional: `then E`, or the legacy braced
    /// form `{ ... }` when no `then` follows the head.
    ///
    /// # Errors
    ///
    /// Returns an error if the consequent is malformed, or if the braced form
    /// lacks its `{`.
    fn parse_conditional_consequent(&mut self) -> ParserResult<Expr> {
        if self.eat_past_newlines(&Token::Then) {
            self.skip_newlines();
            self.parse_conditional_branch()
        } else {
            Ok(Expr::LexicalBlock(Box::new(self.parse_lexical_block()?)))
        }
    }

    /// Parses an optional `else` alternative. `else if` chains through the
    /// ordinary `if` parser, so `else` binds to the nearest unmatched
    /// conditional. An `else` may begin the following line.
    ///
    /// # Errors
    ///
    /// Returns an error if the alternative is malformed.
    fn parse_conditional_alternative(&mut self) -> ParserResult<Option<Expr>> {
        if !self.eat_past_newlines(&Token::Else) {
            return Ok(None);
        }
        self.skip_newlines();
        if matches!(self.peek(), Token::If) {
            return self.parse_if().map(Some);
        }
        self.parse_conditional_branch().map(Some)
    }

    /// Parses a branch or loop body that follows `then`, `else`, or a braced
    /// head. A braced body that is not a labelled record is a lexical block;
    /// any other form is an ordinary expression, so block-valued branches
    /// compose through expression grammar rather than a mixed production.
    ///
    /// # Errors
    ///
    /// Returns an error if the branch expression is malformed.
    fn parse_conditional_branch(&mut self) -> ParserResult<Expr> {
        if matches!(self.peek(), Token::LBrace) && !self.brace_opens_labelled_record() {
            return Ok(Expr::LexicalBlock(Box::new(self.parse_lexical_block()?)));
        }
        if matches!(self.peek(), Token::Throw | Token::Return) {
            let start = self.cur_start();
            let stmt = match self.peek() {
                Token::Throw => self.parse_throw()?,
                Token::Return => self.parse_return()?,
                _ => unreachable!(),
            };
            let range = (start..self.prev_end).into();
            return Ok(Expr::LexicalBlock(Box::new(crate::ast::LexicalBlock { body: vec![stmt], range })));
        }
        self.parse_expr()
    }

    /// Parses a loop body: `then E` (brace-less) or the braced lexical block.
    ///
    /// # Errors
    ///
    /// Returns an error if the body is malformed or a braced body lacks `{`.
    fn parse_loop_body(&mut self) -> ParserResult<Expr> {
        if self.eat_past_newlines(&Token::Then) {
            self.skip_newlines();
            self.parse_conditional_branch()
        } else {
            Ok(Expr::LexicalBlock(Box::new(self.parse_lexical_block()?)))
        }
    }

    /// Consumes `token` at the cursor, first skipping newlines when the next
    /// non-newline token is `token`. Newlines are kept when it is absent.
    fn eat_past_newlines(&mut self, token: &Token) -> bool {
        self.skip_newlines_if_followed_by(token);
        self.eat(token)
    }

    /// Returns `true` when the `{` at the cursor opens a labelled record
    /// literal rather than a lexical block: an explicit `**` expansion, a
    /// label (`name:`, `_:`, `"name":`) or a bracketed computed label, or a
    /// shorthand list (`name, ...`). A bare name, a statement, and `{}` are
    /// not labelled records here.
    fn brace_opens_labelled_record(&self) -> bool {
        let token_at = |index: usize| self.tokens.get(index).map(|lexeme| &lexeme.token);
        let first = self.skip_newlines_at(self.pos + 1);
        match token_at(first) {
            Some(Token::DoubleAsterisk | Token::Power) => true,
            Some(Token::Underscore | Token::QuotedSymbol(_)) => matches!(token_at(first + 1), Some(Token::Colon)),
            Some(Token::LBracket) => {
                let mut depth = 0usize;
                let mut index = first;
                while let Some(token) = token_at(index) {
                    match token {
                        Token::LBracket => depth += 1,
                        Token::RBracket => {
                            depth -= 1;
                            if depth == 0 {
                                return matches!(token_at(index + 1), Some(Token::Colon));
                            }
                        }
                        Token::Eof => break,
                        _ => {}
                    }
                    index += 1;
                }
                false
            }
            Some(token) if Self::label_name(token).is_some() => {
                matches!(token_at(first + 1), Some(Token::Colon | Token::Comma))
            }
            _ => false,
        }
    }

    /// Returns `true` when a bare `{` in expression position is a record
    /// literal: the empty record `{}` (existing `Map.from({})` spelling) or a
    /// labelled record. Any other braced form is a lexical block expression.
    fn brace_opens_empty_or_labelled_record(&self) -> bool {
        let first = self.skip_newlines_at(self.pos + 1);
        matches!(self.tokens.get(first).map(|lexeme| &lexeme.token), Some(Token::RBrace)) || self.brace_opens_labelled_record()
    }

    /// Parses a braced lexical block in expression position, e.g. the
    /// `{ ... }` of `if c then { ... } else ...`.
    ///
    /// # Errors
    ///
    /// Returns an error if the block's statements are malformed.
    fn parse_bare_lexical_block(&mut self) -> ParserResult<Expr> {
        Ok(Expr::LexicalBlock(Box::new(self.parse_lexical_block()?)))
    }

    /// Parses plain `while` as explicit lexical control flow. An explicit
    /// `.whileTrue(...)` call remains an ordinary method-call expression.
    ///
    /// # Errors
    ///
    /// Returns an error if the condition, parentheses, or body is malformed.
    fn parse_while(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.bump(); // 'while'
        if self.eat(&Token::Let) {
            let pattern = self.parse_pattern()?;
            let annotation = if self.eat(&Token::Colon) { Some(self.parse_type_annotation()?) } else { None };
            self.expect(&Token::Equal, &["\"=\""])?;
            let value = self.parse_expr_in_then_capable_header()?;
            let body = self.parse_loop_body()?;
            let range = (start..self.prev_end).into();
            return Ok(Expr::WhileLet(Box::new(WhileLetExpr {
                pattern,
                annotation,
                value,
                body,
                range,
            })));
        }
        let condition = self.parse_expr_in_then_capable_header()?;
        let body = self.parse_loop_body()?;
        let range = (start..self.prev_end).into();
        Ok(Expr::While(Box::new(WhileExpr { condition, body, range })))
    }

    /// Parses a `match value { (pattern => branch)* }` pattern elimination expression.
    fn parse_match_expression(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.bump(); // 'match'
        let value = Box::new(self.parse_expr_without_trailing_closures()?);
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();
        let mut arms = Vec::new();
        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            let arm_start = self.cur_start();
            let pattern = self.parse_pattern()?;
            let guard = if self.eat_past_newlines(&Token::If) {
                let if_start = self.tokens[self.pos.saturating_sub(1)].start;
                let if_range: SourceRange = (if_start..self.prev_end).into();
                self.skip_newlines();
                let condition = Box::new(self.parse_expr()?);
                let guard_range: SourceRange = (if_start..self.prev_end).into();
                Some(MatchGuard {
                    if_range,
                    condition,
                    range: guard_range,
                })
            } else {
                None
            };
            self.skip_newlines_if_followed_by(&Token::FatArrow);
            let arrow_start = self.cur_start();
            self.expect(&Token::FatArrow, &["\"=>\""])?;
            let arrow_range = (arrow_start..self.prev_end).into();
            self.skip_newlines();
            let branch = self.parse_match_arm_branch()?;
            let arm_range = (arm_start..self.prev_end).into();
            arms.push(MatchArm {
                pattern,
                guard,
                branch,
                arrow_range,
                range: arm_range,
            });
            self.skip_newlines();
            self.eat(&Token::Semicolon);
            self.skip_newlines();
        }
        self.expect(&Token::RBrace, &["\"}\""])?;
        let range = (start..self.prev_end).into();
        Ok(Expr::Match(MatchExpr { value, arms, range }))
    }

    fn parse_match_arm_branch(&mut self) -> ParserResult<MatchArmBody> {
        if matches!(self.peek(), Token::LBrace) {
            let next_is_map = (matches!(self.peek_next(), Token::Identifier(_) | Token::String(_) | Token::QuotedSymbol(_))
                && self.tokens.get(self.pos + 2).is_some_and(|t| matches!(t.token, Token::Colon)))
                || matches!(
                    self.peek_next(),
                    Token::LBracket | Token::Asterisk | Token::DoubleAsterisk | Token::TripleAsterisk | Token::Power
                );
            if !next_is_map {
                return self.parse_lexical_block().map(MatchArmBody::Block);
            }
        }
        if matches!(self.peek(), Token::Throw | Token::Return) {
            let start = self.cur_start();
            let stmt = match self.peek() {
                Token::Throw => self.parse_throw()?,
                Token::Return => self.parse_return()?,
                _ => unreachable!(),
            };
            let range = (start..self.prev_end).into();
            return Ok(MatchArmBody::Block(crate::ast::LexicalBlock { body: vec![stmt], range }));
        }
        self.parse_expr().map(|expr| MatchArmBody::Expression(Box::new(expr)))
    }

    fn is_match_expression(&self) -> bool {
        if self.peek() != &Token::Match {
            return false;
        }
        if self.peek_next() != &Token::LParen {
            return true;
        }
        let mut depth = 0;
        let mut has_colon = false;
        let mut i = self.pos + 1;
        while i < self.tokens.len() {
            match &self.tokens[i].token {
                Token::LParen => depth += 1,
                Token::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        let mut next = i + 1;
                        while next < self.tokens.len() && matches!(self.tokens[next].token, Token::Newline) {
                            next += 1;
                        }
                        if next < self.tokens.len() && self.tokens[next].token == Token::LBrace {
                            if !has_colon {
                                return true;
                            }
                            // Distinguish labeled-tuple `match (1, k: 4) { p => ... }` from
                            // a call with named arg + trailing closure `match(k: 4) { body }`.
                            let mut brace_depth: usize = 0;
                            let mut paren_depth: usize = 0;
                            let mut j = next;
                            while j < self.tokens.len() {
                                match &self.tokens[j].token {
                                    Token::LBrace => brace_depth += 1,
                                    Token::RBrace => {
                                        brace_depth -= 1;
                                        if brace_depth == 0 {
                                            return false;
                                        }
                                    }
                                    Token::LParen => paren_depth += 1,
                                    Token::RParen => paren_depth = paren_depth.saturating_sub(1),
                                    Token::FatArrow if brace_depth == 1 && paren_depth == 0 => return true,
                                    Token::Eof => return false,
                                    _ => {}
                                }
                                j += 1;
                            }
                        }
                        return false;
                    }
                }
                Token::Colon if depth == 1 => has_colon = true,
                Token::Eof => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// Parses a primary expression: a literal, variable/field, `self`/`super`,
    /// or a parenthesised expression.
    ///
    /// A parenthesised expression yields its inner expression unchanged (the
    /// parentheses do not widen the span), matching the LALRPOP grammar.
    ///
    /// # Errors
    ///
    /// Returns an [`SyntaxErrorKind::UnrecognizedToken`] listing the expression
    /// starters if the current token cannot begin a primary expression.
    fn parse_primary(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        let end = self.tokens[self.pos].end;
        let range = (start..end).into();
        match self.peek().clone() {
            Token::Match => {
                if self.is_match_expression() {
                    self.parse_match_expression()
                } else {
                    self.bump();
                    Ok(Expr::Var {
                        value: "match".to_string(),
                        range,
                    })
                }
            }
            Token::If => self.parse_if(),
            Token::While => self.parse_while(),
            Token::Let => self.parse_let_expression(),
            Token::True => {
                self.bump();
                Ok(Expr::Boolean { value: true, range })
            }
            Token::False => {
                self.bump();
                Ok(Expr::Boolean { value: false, range })
            }
            Token::DotDotDot => {
                self.bump();
                Ok(Expr::Ellipsis { range })
            }
            Token::Int { digits, radix } => {
                self.bump();
                Ok(Expr::Int { digits, radix, range })
            }
            Token::Float(value) => {
                self.bump();
                Ok(Expr::Float { value, range })
            }
            Token::Imaginary { coefficient, axis } => {
                self.bump();
                Ok(Expr::Imaginary { coefficient, axis, range })
            }
            Token::NumericSuffix { coefficient, suffix } => {
                self.bump();
                let split = range.end.saturating_sub(suffix.len());
                let (coeff_range, name_range) = if split > range.start {
                    ((range.start..split).into(), (split..range.end).into())
                } else {
                    (range, range)
                };
                let literal = match coefficient {
                    crate::token::ImaginaryCoefficient::Int { digits, radix } => Expr::Int {
                        digits,
                        radix,
                        range: coeff_range,
                    },
                    crate::token::ImaginaryCoefficient::Float(value) => Expr::Float { value, range: coeff_range },
                };
                Ok(Expr::UnqualifiedCall(Box::new(UnqualifiedCallExpr {
                    name: suffix,
                    name_range: Some(name_range),
                    type_arguments: None,
                    args: vec![PackItem::Positional {
                        expr: literal,
                        range: coeff_range,
                    }],
                    range,
                })))
            }
            Token::Char(value) => {
                self.bump();
                Ok(Expr::Char { value, range })
            }
            Token::String(value) => {
                self.bump();
                Ok(Expr::String { value, range })
            }
            Token::StringInterp(segments) => {
                self.bump();
                self.desugar_string_interp(segments, range)
            }
            Token::Hash => {
                let spec = self.parse_selector_spec_after_hash()?;
                let kind = match spec {
                    SelectorSpecSyntax::Exact(exact) => exact_symbol_kind(exact),
                    SelectorSpecSyntax::Pattern(pattern) => SymbolLiteralKind::Pattern(SelectorPatternSyntax { ..pattern }),
                };
                Ok(Expr::Symbol(Box::new(SymbolExpr {
                    kind,
                    range: (start..self.prev_end).into(),
                })))
            }
            Token::QuotedSymbol(value) => {
                self.bump();
                Ok(Expr::Symbol(Box::new(SymbolExpr {
                    kind: SymbolLiteralKind::Name(value),
                    range,
                })))
            }
            Token::FieldIdentifier(value) => {
                self.bump();
                Ok(Expr::Field {
                    value,
                    kind: FieldKind::Source,
                    range,
                })
            }
            Token::Underscore => {
                self.bump();
                Ok(Expr::Var { value: "_".to_string(), range })
            }
            Token::Identifier(value) => {
                self.bump();
                if value == "Self" {
                    Ok(Expr::SelfClass { range })
                } else {
                    Ok(Expr::Var { value, range })
                }
            }
            Token::SelfKw => {
                self.bump();
                Ok(Expr::SelfVar { range })
            }
            Token::Module => {
                self.bump();
                Ok(Expr::CurrentModule { range })
            }
            Token::Class => {
                self.bump();
                if self.in_class_body {
                    Ok(Expr::GetProperty(Box::new(GetPropertyExpr {
                        object: Expr::SelfVar { range },
                        property: "class".to_string().into(),
                        property_range: None,
                        interpolation_site: None,
                        format_spec: None,
                        range,
                    })))
                } else {
                    Ok(Expr::Var {
                        value: "class".to_string(),
                        range,
                    })
                }
            }
            Token::Super => {
                self.bump();
                Ok(Expr::SuperVar { range })
            }
            Token::LBracket => self.parse_bracket_literal(None),
            Token::LParen => self.parse_paren_or_tuple(),
            Token::SetLBrace => self.parse_set_literal(),
            Token::Pipe => self.parse_closure_literal(ClosureBodyRequirement::Any),
            // A bare `{` is a record literal only when it is `{}` or opens a
            // labelled entry; any other braced form is a lexical block
            // expression whose value is its tail statement.
            Token::LBrace if self.brace_opens_empty_or_labelled_record() => self.parse_record_literal(),
            Token::LBrace => self.parse_bare_lexical_block(),
            Token::Less if self.is_type_lambda_ahead() => {
                let lambda = self.parse_type_lambda()?;
                Ok(Expr::TypeForm(Box::new(lambda)))
            }
            Token::Less if self.is_qualified_projection_ahead() => {
                let projection = self.parse_type_form()?;
                Ok(Expr::TypeForm(Box::new(projection)))
            }
            Token::Less if self.is_bracket_literal_head_ahead() => {
                let head = self.parse_bracket_literal_head()?;
                self.skip_newlines();
                self.parse_bracket_literal(Some(head))
            }
            _ => Err(self.error_here(primary_expected())),
        }
    }

    /// Converts an expression representing a type origin into a TypeAnnotation if eligible.
    fn expr_to_type_annotation(expr: &Expr) -> Option<TypeAnnotation> {
        match expr {
            Expr::Var { value, range } => Some(TypeAnnotation {
                expr: TypeAnnotationExpr::Reference(StaticSymbolRef {
                    root: value.clone(),
                    root_range: *range,
                    members: Vec::new(),
                    range: *range,
                }),
                range: *range,
            }),
            Expr::GetProperty(gp) => {
                let parent_ann = Self::expr_to_type_annotation(&gp.object)?;
                if let TypeAnnotationExpr::Reference(mut sym) = parent_ann.expr {
                    sym.members.push(PathSegment {
                        name: gp.property.name()?.to_owned(),
                        range: gp.property_range.unwrap_or(gp.range),
                    });
                    let range = (parent_ann.range.start..gp.range.end).into();
                    sym.range = range;
                    Some(TypeAnnotation {
                        expr: TypeAnnotationExpr::Reference(sym),
                        range,
                    })
                } else {
                    None
                }
            }
            Expr::TypeForm(ann) => Some((**ann).clone()),
            _ => None,
        }
    }

    /// Parses an explicit generic/static argument head `<T>` or `<T, N>` preceding a bracket literal.
    fn parse_bracket_literal_head(&mut self) -> ParserResult<BracketLiteralHeadSyntax> {
        let start = self.cur_start();
        self.eat_less();
        self.skip_newlines();
        let mut arguments = Vec::new();
        while !matches!(self.peek(), Token::Greater | Token::ShiftRight | Token::Eof) {
            arguments.push(self.parse_generic_argument()?);
            self.skip_newlines();
            if self.eat(&Token::Comma) {
                self.skip_newlines();
            } else {
                break;
            }
        }
        if arguments.is_empty() {
            return Err(self.error_message_here("explicit bracket literal head requires at least one generic or static argument"));
        }
        self.expect_greater()?;
        let range: SourceRange = (start..self.prev_end).into();
        Ok(BracketLiteralHeadSyntax { arguments, range })
    }

    /// Parses a List literal into its explicit AST representation and preserves
    /// positional `*` expansion entries for compiler lowering. Ordinary Lists
    /// compile directly through `BuildList`; spread-containing Lists use the
    /// compiler-owned incremental construction path. No public mutation-chain
    /// desugaring is involved.
    ///
    /// # Errors
    ///
    /// Propagates any [`SyntaxError`] from an element expression, or from a
    /// missing closing `]`.
    fn parse_bracket_literal(&mut self, head: Option<BracketLiteralHeadSyntax>) -> ParserResult<Expr> {
        let start = head.as_ref().map(|h| h.range.start).unwrap_or_else(|| self.cur_start());
        self.bump(); // '['
        self.skip_newlines();
        let mut elements = Vec::new();
        if matches!(self.peek(), Token::RBracket) {
            self.bump();
            let range: SourceRange = (start..self.prev_end).into();
            return Ok(Expr::BracketLiteral(Box::new(BracketLiteralExpr { head, elements, range })));
        }

        loop {
            elements.push(self.parse_bracket_literal_element()?);
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            self.skip_newlines();
            if matches!(self.peek(), Token::RBracket) {
                break;
            }
        }
        self.expect(&Token::RBracket, &["\"]\""])?;
        let range: SourceRange = (start..self.prev_end).into();
        Ok(Expr::BracketLiteral(Box::new(BracketLiteralExpr { head, elements, range })))
    }

    fn parse_bracket_literal_element(&mut self) -> ParserResult<BracketLiteralElement> {
        let start = self.cur_start();
        match self.peek() {
            Token::Asterisk => {
                self.bump();
                let expr = self.parse_expr()?;
                Ok(BracketLiteralElement::Expansion {
                    expr,
                    range: (start..self.prev_end).into(),
                })
            }
            Token::DoubleAsterisk | Token::Power => {
                Err(self.error_message_here("`**` is not valid in a List literal; List has only a positional lane, use `*`"))
            }
            Token::TripleAsterisk => Err(self.error_message_here(
                "`***` is not valid in a List literal; complete expansion requires positional and labeled lanes, but List has only a positional lane",
            )),
            _ => {
                let expr = self.parse_expr()?;
                let range = expr.range();
                Ok(BracketLiteralElement::Element { expr, range })
            }
        }
    }

    fn bare_product_label_name(token: &Token) -> Option<&'static str> {
        Some(match token {
            Token::Plus => "+",
            Token::Minus => "-",
            Token::Asterisk => "*",
            Token::DoubleAsterisk | Token::Power => "**",
            Token::TripleAsterisk => "***",
            Token::Slash => "/",
            Token::SlashTilde => "~/",
            Token::Percent => "%",
            Token::ShiftLeft => "<<",
            Token::ShiftRight => ">>",
            Token::Ampersand => "&",
            Token::Pipe => "|",
            Token::Caret => "^",
            Token::Tilde => "~",
            Token::EqualEqual => "==",
            Token::TripleEqual => "===",
            Token::BangEqual => "!=",
            Token::Less => "<",
            Token::LessEqual => "<=",
            Token::Greater => ">",
            Token::GreaterEqual => ">=",
            Token::Spaceship => "<=>",
            Token::And => "and",
            Token::Or => "or",
            Token::Not => "not",
            Token::Is => "is",
            Token::Question => "?",
            _ => return None,
        })
    }

    fn looks_like_delimited_label(&self, open: &Token, close: &Token) -> bool {
        if std::mem::discriminant(self.peek()) != std::mem::discriminant(open) {
            return false;
        }
        let mut depth = 0usize;
        let mut idx = self.pos;
        while let Some(spanned) = self.tokens.get(idx) {
            let token = &spanned.token;
            if std::mem::discriminant(token) == std::mem::discriminant(open) {
                depth += 1;
            } else if std::mem::discriminant(token) == std::mem::discriminant(close) {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
                if depth == 0 {
                    return matches!(self.tokens.get(idx + 1).map(|t| &t.token), Some(Token::Colon));
                }
            } else if matches!(token, Token::LParen | Token::LBracket | Token::LBrace) {
                depth += 1;
            } else if matches!(token, Token::RParen | Token::RBracket | Token::RBrace) {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            idx += 1;
        }
        false
    }

    fn product_label_start(&self) -> Option<ProductLabelStart> {
        match self.peek() {
            Token::Underscore if matches!(self.peek_next(), Token::Colon) => Some(ProductLabelStart::Inferred),
            Token::LBracket if self.looks_like_delimited_label(&Token::LBracket, &Token::RBracket) => Some(ProductLabelStart::Computed),
            Token::Hash if self.hash_symbol_has_label_colon() => Some(ProductLabelStart::ExplicitSymbol),
            Token::QuotedSymbol(_) if matches!(self.peek_next(), Token::Colon) => Some(ProductLabelStart::ExplicitSymbol),
            Token::Identifier(name) if matches!(self.peek_next(), Token::Colon) => Some(ProductLabelStart::BareName(name.clone())),
            Token::FieldIdentifier(name) if matches!(self.peek_next(), Token::Colon) => Some(ProductLabelStart::BareName(name.clone())),
            Token::Identifier(name)
                if matches!(self.peek_next(), Token::Question) && matches!(self.tokens.get(self.pos + 2).map(|t| &t.token), Some(Token::Colon)) =>
            {
                Some(ProductLabelStart::BareName(format!("{name}?")))
            }
            Token::Identifier(name) if matches!(self.peek_next(), Token::LParen) && self.looks_like_delimited_label(&Token::LParen, &Token::RParen) => {
                Some(ProductLabelStart::BareSelector(name.clone()))
            }
            token if Self::label_name(token).is_some() && matches!(self.peek_next(), Token::Colon) => {
                Some(ProductLabelStart::BareName(Self::label_name(token).unwrap().to_string()))
            }
            token if Self::bare_product_label_name(token).is_some() && matches!(self.peek_next(), Token::Colon) => {
                Some(ProductLabelStart::BareName(Self::bare_product_label_name(token).unwrap().to_string()))
            }
            token
                if Self::bare_product_label_name(token).is_some()
                    && matches!(self.peek_next(), Token::LParen)
                    && self.looks_like_delimited_label(&Token::LParen, &Token::RParen) =>
            {
                Some(ProductLabelStart::BareSelector(Self::bare_product_label_name(token).unwrap().to_string()))
            }
            _ => None,
        }
    }

    fn parse_selector_label_slots(&mut self) -> ParserResult<Vec<Option<String>>> {
        let mut labels = Vec::new();
        let mut seen_label = false;
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::RParen) {
                self.bump();
                break;
            }
            let positional = matches!(self.peek(), Token::Underscore);
            let slot = if positional {
                self.bump();
                "_".to_string()
            } else {
                self.expect_component_identifier(&["label slot"])?
            };
            if positional {
                if seen_label {
                    let range = self.tokens[self.pos.saturating_sub(1)].start..self.prev_end;
                    return Err(SyntaxError {
                        kind: SyntaxErrorKind::InvalidToken,
                        range,
                    });
                }
                labels.push(None);
            } else {
                seen_label = true;
                labels.push(Some(slot));
            }

            self.skip_newlines();
            match self.peek() {
                Token::Comma => {
                    self.bump();
                }
                Token::RParen => {
                    self.bump();
                    break;
                }
                _ => return Err(self.error_here(strs(&["\",\"", "\")\""]))),
            }
        }
        Ok(labels)
    }

    fn parse_hash_symbol(&mut self) -> ParserResult<SymbolLiteralKind> {
        match self.parse_selector_spec_after_hash()? {
            SelectorSpecSyntax::Exact(exact) => Ok(exact_symbol_kind(exact)),
            SelectorSpecSyntax::Pattern(pattern) => Ok(SymbolLiteralKind::Pattern(pattern)),
        }
    }

    fn parse_selector_spec_after_hash(&mut self) -> ParserResult<SelectorSpecSyntax> {
        self.expect(&Token::Hash, &["\"#\""])?;
        if self.prev_end != self.cur_start() {
            return Err(SyntaxError {
                kind: SyntaxErrorKind::InvalidToken,
                range: self.prev_end.saturating_sub(1)..self.prev_end,
            });
        }
        self.parse_selector_spec_body()
    }

    fn parse_selector_spec_body(&mut self) -> ParserResult<SelectorSpecSyntax> {
        let base_start = self.cur_start();

        // Bracket selectors have no named base. Keep them structural all the
        // way through normalization so `#[_]`, `#[...]`, `#[...]=` use the same
        // common selector model as ordinary index sends.
        if self.eat(&Token::LBracket) {
            let bracket_start = self.tokens[self.pos.saturating_sub(1)].start;
            let (prefix, suffix, gap_range, mut end) = self.parse_selector_spec_slots(Token::RBracket)?;
            let kind_and_setter = if self.eat(&Token::Equal) {
                if self.eat(&Token::LParen) {
                    self.expect(&Token::Underscore, &["\"_\""])?;
                    self.expect(&Token::RParen, &["\")\""])?;
                    end = self.prev_end;
                    (true, false) // SubscriptSet
                } else {
                    end = self.prev_end;
                    (false, true) // AnySubscript: #[...]=
                }
            } else {
                (false, false) // SubscriptGet
            };
            let base_range = (bracket_start..bracket_start + 1).into();
            let range = (base_start..end).into();
            if kind_and_setter.1 {
                let Some(gap_range) = gap_range else {
                    return Err(self.error_message_here("subscript accessor pattern `#[...]=` requires a `...` gap"));
                };
                return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Subscript,
                    kind: telos_common::selector::SelectorKindPattern::AnySubscript,
                    prefix,
                    suffix,
                    gap_range: Some(gap_range),
                    base_range,
                    range,
                }));
            }
            if let Some(gap_range) = gap_range {
                return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Subscript,
                    kind: telos_common::selector::SelectorKindPattern::Exact(if kind_and_setter.0 {
                        telos_common::selector::SelectorKind::SubscriptSet
                    } else {
                        telos_common::selector::SelectorKind::SubscriptGet
                    }),
                    prefix,
                    suffix,
                    gap_range: Some(gap_range),
                    base_range,
                    range,
                }));
            }
            let mut slots = prefix;
            slots.extend(suffix);
            return Ok(SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                base: String::new(),
                kind: if kind_and_setter.0 {
                    telos_common::selector::SelectorKind::SubscriptSet
                } else {
                    telos_common::selector::SelectorKind::SubscriptGet
                },
                slots,
                is_subscript: true,
                base_range,
                range,
            }));
        }

        // Universal selector pattern `#...` (checked before standalone punctuation).
        if matches!(self.peek(), Token::DotDotDot) {
            let dot_start = self.cur_start();
            self.bump();
            let dot_range: SourceRange = (dot_start..self.prev_end).into();
            return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                base: SelectorPatternBaseSyntax::Wildcard,
                kind: telos_common::selector::SelectorKindPattern::Any,
                prefix: Vec::new(),
                suffix: Vec::new(),
                gap_range: Some(dot_range),
                base_range: dot_range,
                range: dot_range,
            }));
        }

        // Wildcard-base selector patterns: `#_`, `#_=(_)`, `#_=`, `#_()`, `#_(_)`, `#_(...)`, `#_...`.
        if matches!(self.peek(), Token::Underscore) {
            let under_start = self.cur_start();
            self.bump();
            let base_range: SourceRange = (under_start..self.prev_end).into();
            if self.eat(&Token::LParen) {
                let (prefix, suffix, gap_range, end) = self.parse_selector_spec_slots(Token::RParen)?;
                return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Wildcard,
                    kind: telos_common::selector::SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Method),
                    prefix,
                    suffix,
                    gap_range,
                    base_range,
                    range: (under_start..end).into(),
                }));
            }
            if self.prev_end == self.cur_start() && self.eat(&Token::Equal) {
                if self.eat(&Token::LParen) {
                    self.expect(&Token::Underscore, &["\"_\""])?;
                    self.expect(&Token::RParen, &["\")\""])?;
                    return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                        base: SelectorPatternBaseSyntax::Wildcard,
                        kind: telos_common::selector::SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Setter),
                        prefix: Vec::new(),
                        suffix: Vec::new(),
                        gap_range: None,
                        base_range,
                        range: (under_start..self.prev_end).into(),
                    }));
                }
                return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Wildcard,
                    kind: telos_common::selector::SelectorKindPattern::NamedAccessors,
                    prefix: Vec::new(),
                    suffix: Vec::new(),
                    gap_range: None,
                    base_range,
                    range: (under_start..self.prev_end).into(),
                }));
            }
            if self.prev_end == self.cur_start() && self.eat(&Token::DotDotDot) {
                let gap_range: SourceRange = (self.tokens[self.pos.saturating_sub(1)].start..self.prev_end).into();
                return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Wildcard,
                    kind: telos_common::selector::SelectorKindPattern::AnyNamed,
                    prefix: Vec::new(),
                    suffix: Vec::new(),
                    gap_range: Some(gap_range),
                    base_range,
                    range: (under_start..self.prev_end).into(),
                }));
            }
            return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                base: SelectorPatternBaseSyntax::Wildcard,
                kind: telos_common::selector::SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Getter),
                prefix: Vec::new(),
                suffix: Vec::new(),
                gap_range: None,
                base_range,
                range: base_range,
            }));
        }

        // Punctuation spellings are valid bare symbols even where the same
        // token has no expression-level meaning.
        if let Some(base) = self.parse_standalone_symbol_punctuation() {
            let range = (base_start..self.prev_end).into();
            let base_range = range;
            return Ok(SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                base,
                kind: telos_common::selector::SelectorKind::Getter,
                slots: Vec::new(),
                is_subscript: false,
                base_range,
                range,
            }));
        }

        let base = self.parse_property_name()?;
        let base_range = (base_start..self.prev_end).into();

        if matches!(self.peek(), Token::LParen) {
            self.bump();
            let (prefix, suffix, gap_range, end) = self.parse_selector_spec_slots(Token::RParen)?;
            let range = (base_start..end).into();
            if let Some(gap_range) = gap_range {
                return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                    base: SelectorPatternBaseSyntax::Named(base),
                    kind: telos_common::selector::SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Method),
                    prefix,
                    suffix,
                    gap_range: Some(gap_range),
                    base_range,
                    range,
                }));
            }
            let mut slots = prefix;
            slots.extend(suffix);
            return Ok(SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                base,
                kind: telos_common::selector::SelectorKind::Method,
                slots,
                is_subscript: false,
                base_range,
                range,
            }));
        }

        if self.prev_end == self.cur_start() && base.chars().any(|c| c.is_alphanumeric() || c == '_') && self.eat(&Token::Equal) {
            if self.eat(&Token::DotDotDot) {
                return Err(
                    self.error_message_here("retired setter pattern `#name=...`; use `#name=(_)` for the exact setter or `#name=` for getter/setter accessors")
                );
            }
            if self.eat(&Token::LParen) {
                self.expect(&Token::Underscore, &["\"_\""])?;
                self.expect(&Token::RParen, &["\")\""])?;
                let range = (base_start..self.prev_end).into();
                return Ok(SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                    base,
                    kind: telos_common::selector::SelectorKind::Setter,
                    slots: Vec::new(),
                    is_subscript: false,
                    base_range,
                    range,
                }));
            }
            let range = (base_start..self.prev_end).into();
            return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                base: SelectorPatternBaseSyntax::Named(base),
                kind: telos_common::selector::SelectorKindPattern::NamedAccessors,
                prefix: Vec::new(),
                suffix: Vec::new(),
                gap_range: None,
                base_range,
                range,
            }));
        }

        if self.eat(&Token::DotDotDot) {
            let gap_range = (self.tokens[self.pos.saturating_sub(1)].start..self.prev_end).into();
            let range = (base_start..self.prev_end).into();
            return Ok(SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                base: SelectorPatternBaseSyntax::Named(base),
                kind: telos_common::selector::SelectorKindPattern::AnyNamed,
                prefix: Vec::new(),
                suffix: Vec::new(),
                gap_range: Some(gap_range),
                base_range,
                range,
            }));
        }

        let range = (base_start..self.prev_end).into();
        Ok(SelectorSpecSyntax::Exact(ExactSelectorSyntax {
            base,
            kind: telos_common::selector::SelectorKind::Getter,
            slots: Vec::new(),
            is_subscript: false,
            base_range,
            range,
        }))
    }

    fn parse_selector_spec_slots(&mut self, end: Token) -> ParserResult<SelectorSpecSlots> {
        let mut prefix = Vec::new();
        let mut suffix = Vec::new();
        let mut gap_range = None;
        let mut after_gap = false;
        let mut seen_label = false;
        loop {
            self.skip_newlines();
            if self.eat(&end) {
                return Ok((prefix, suffix, gap_range, self.prev_end));
            }
            let slot_start = self.cur_start();
            if self.eat(&Token::DotDotDot) {
                if gap_range.is_some() {
                    return Err(self.error_here(strs(&["one selector gap"])));
                }
                gap_range = Some((slot_start..self.prev_end).into());
                after_gap = true;
            } else {
                let slot = if self.eat(&Token::Underscore) {
                    if seen_label {
                        let range = self.tokens[self.pos.saturating_sub(1)].start..self.prev_end;
                        return Err(SyntaxError {
                            kind: SyntaxErrorKind::InvalidToken,
                            range,
                        });
                    }
                    telos_common::selector::SelectorSlot::Positional
                } else {
                    seen_label = true;
                    let label = self.expect_component_identifier(&["label slot"])?;
                    if self.eat(&Token::Colon) {
                        self.expect(&Token::Underscore, &["\"_\""])?;
                    }
                    telos_common::selector::SelectorSlot::Label(label)
                };
                let target = if after_gap { &mut suffix } else { &mut prefix };
                target.push(SelectorSlotSyntax {
                    slot,
                    range: (slot_start..self.prev_end).into(),
                });
            }
            self.skip_newlines();
            if self.eat(&Token::Comma) {
                continue;
            }
            if self.eat(&end) {
                return Ok((prefix, suffix, gap_range, self.prev_end));
            }
            return Err(self.error_here(strs(&["\",\"", "closing selector delimiter"])));
        }
    }

    fn parse_standalone_symbol_punctuation(&mut self) -> Option<String> {
        let name = match self.peek() {
            Token::Bang => "!",
            Token::Question => "?",
            Token::QuestionDot => "?.",
            Token::CoalesceQuestion => "??",
            _ => return None,
        };
        self.bump();
        Some(name.to_string())
    }

    /// Returns whether a component-token hash symbol ends immediately before
    /// a product-label colon. This lookahead keeps `#name: value` distinct
    /// from an ordinary hash expression followed by another token.
    fn hash_symbol_has_label_colon(&self) -> bool {
        if !matches!(self.peek(), Token::Hash) {
            return false;
        }
        let Some(hash) = self.tokens.get(self.pos) else { return false };
        let Some(base) = self.tokens.get(self.pos + 1) else { return false };
        if hash.end != base.start {
            return false;
        }

        let mut next = self.pos + 2;
        if matches!(&base.token, Token::Identifier(_) | Token::FieldIdentifier(_) | Token::Underscore) {
            if let Some(open) = self.tokens.get(next) {
                if matches!(open.token, Token::LParen) && base.end == open.start {
                    let mut depth = 0usize;
                    while let Some(lexeme) = self.tokens.get(next) {
                        match &lexeme.token {
                            Token::LParen => depth += 1,
                            Token::RParen => {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    next += 1;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        next += 1;
                    }
                }
            }
        } else {
            next = self.pos + 2;
        }
        matches!(self.tokens.get(next).map(|lexeme| &lexeme.token), Some(Token::Colon))
    }

    fn parse_product_label(&mut self) -> ParserResult<Option<ProductLabel>> {
        let Some(start_kind) = self.product_label_start() else {
            return Ok(None);
        };
        let start = self.cur_start();
        let label = match start_kind {
            ProductLabelStart::Computed => {
                self.bump();
                let expr = self.parse_expr()?;
                self.expect(&Token::RBracket, &["]"])?;
                self.expect(&Token::Colon, &["\":\""])?;
                ProductLabel::Computed {
                    expr: Box::new(expr),
                    range: (start..self.prev_end).into(),
                }
            }
            ProductLabelStart::ExplicitSymbol => {
                let symbol = match self.peek().clone() {
                    Token::Hash => self.parse_hash_symbol()?,
                    Token::QuotedSymbol(value) => {
                        self.bump();
                        SymbolLiteralKind::Name(value)
                    }
                    _ => unreachable!("explicit symbol label start must be a symbol token"),
                };
                self.expect(&Token::Colon, &["\":\""])?;
                ProductLabel::Static {
                    symbol,
                    syntax: ProductLabelSyntax::ExplicitSymbol,
                    range: (start..self.prev_end).into(),
                }
            }
            ProductLabelStart::Inferred => {
                return Err(self.error_message_here("label punning requires a value identifier"));
            }
            ProductLabelStart::BareName(name) => {
                self.bump();
                if matches!(self.peek(), Token::Question) {
                    self.bump();
                }
                self.expect(&Token::Colon, &["\":\""])?;
                ProductLabel::Static {
                    symbol: SymbolLiteralKind::Name(name),
                    syntax: ProductLabelSyntax::Bare,
                    range: (start..self.prev_end).into(),
                }
            }
            ProductLabelStart::BareSelector(name) => {
                self.bump();
                self.expect(&Token::LParen, &["("])?;
                let labels = self.parse_selector_label_slots()?;
                self.expect(&Token::Colon, &["\":\""])?;
                ProductLabel::Static {
                    symbol: SymbolLiteralKind::Selector { name, labels },
                    syntax: ProductLabelSyntax::Bare,
                    range: (start..self.prev_end).into(),
                }
            }
        };
        Ok(Some(label))
    }

    fn parse_punned_label_value(&mut self) -> ParserResult<Option<(ProductLabel, Expr)>> {
        if !matches!(self.peek(), Token::Underscore) || !matches!(self.peek_next(), Token::Colon) {
            return Ok(None);
        }
        let start = self.cur_start();
        self.bump();
        self.bump();
        let name_start = self.cur_start();
        let name = self.expect_identifier(&["identifier after label punning marker"])?;
        let end = self.prev_end;
        let range: SourceRange = (start..end).into();
        let label = ProductLabel::Static {
            symbol: SymbolLiteralKind::Name(name.clone()),
            syntax: ProductLabelSyntax::Inferred,
            range,
        };
        let value = Expr::Var {
            value: name,
            range: (name_start..end).into(),
        };
        Ok(Some((label, value)))
    }

    fn expansion_mode_at_cursor(&self) -> Option<ExpansionMode> {
        match self.peek() {
            Token::Asterisk => Some(ExpansionMode::Positional),
            Token::DoubleAsterisk => Some(ExpansionMode::Labeled),
            Token::TripleAsterisk => Some(ExpansionMode::Complete),
            _ => None,
        }
    }

    /// Parses one already-unambiguous Tuple contribution. `**` and labels
    /// start the labeled source phase; `***` remains positional-phase legal.
    fn parse_tuple_entry(&mut self, labeled_phase: &mut bool) -> ParserResult<TupleLiteralEntry> {
        let start = self.cur_start();
        if let Some((label, value)) = self.parse_punned_label_value()? {
            *labeled_phase = true;
            return Ok(TupleLiteralEntry::Labeled {
                label,
                value,
                range: (start..self.prev_end).into(),
            });
        }
        if let Some(label) = self.parse_product_label()? {
            let value = self.parse_expr()?;
            *labeled_phase = true;
            return Ok(TupleLiteralEntry::Labeled {
                label,
                value,
                range: (start..self.prev_end).into(),
            });
        }

        if let Some(mode) = self.expansion_mode_at_cursor() {
            if *labeled_phase && !matches!(mode, ExpansionMode::Labeled) {
                return Err(self.error_message_here("positional expansion cannot follow a labeled Tuple entry"));
            }
            self.bump();
            let expr = self.parse_expr()?;
            if matches!(mode, ExpansionMode::Labeled) {
                *labeled_phase = true;
            }
            return Ok(TupleLiteralEntry::Expand {
                mode,
                expr,
                range: (start..self.prev_end).into(),
            });
        }

        if *labeled_phase {
            return Err(self.error_message_here("positional Tuple entries cannot follow labeled entries"));
        }
        let expr = self.parse_expr()?;
        let range = expr.range();
        Ok(TupleLiteralEntry::Positional { expr, range })
    }

    fn parse_paren_or_tuple(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.bump(); // '('
        self.skip_newlines();
        if matches!(self.peek(), Token::RParen) {
            self.bump();
            return Ok(Expr::TupleLiteral(Box::new(TupleLiteralExpr {
                entries: Vec::new(),
                range: (start..self.prev_end).into(),
            })));
        }

        let first_is_unambiguous_tuple = self.product_label_start().is_some() || self.expansion_mode_at_cursor().is_some();
        let mut entries = Vec::new();
        let mut labeled_phase = false;
        if first_is_unambiguous_tuple {
            entries.push(self.parse_tuple_entry(&mut labeled_phase)?);
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                self.expect(&Token::RParen, &[")"])?;
                return Ok(Expr::TupleLiteral(Box::new(TupleLiteralExpr {
                    entries,
                    range: (start..self.prev_end).into(),
                })));
            }
        } else {
            let expr = self.parse_expr()?;
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                self.skip_newlines();
                self.expect(&Token::RParen, &[")"])?;
                let expr_range = expr.range();
                self.parenthesized_ranges.push((expr_range.start, expr_range.end));
                return Ok(expr);
            }
            let range = expr.range();
            entries.push(TupleLiteralEntry::Positional { expr, range });
        }

        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::RParen) {
                break;
            }
            entries.push(self.parse_tuple_entry(&mut labeled_phase)?);

            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            self.skip_newlines();
            if matches!(self.peek(), Token::RParen) {
                break;
            }
        }

        self.skip_newlines();
        self.expect(&Token::RParen, &[")"])?;
        Ok(Expr::TupleLiteral(Box::new(TupleLiteralExpr {
            entries,
            range: (start..self.prev_end).into(),
        })))
    }

    fn parse_record_literal(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();
        if self.eat(&Token::RBrace) {
            return Ok(Expr::RecordLiteral(Box::new(RecordLiteralExpr {
                entries: Vec::new(),
                range: (start..self.prev_end).into(),
            })));
        }

        let mut entries = Vec::new();
        loop {
            self.skip_newlines();
            let entry_start = self.cur_start();
            let entry = match self.peek() {
                Token::Asterisk if !matches!(self.peek_next(), Token::Colon) => {
                    return Err(self.error_message_here("`*` is not valid in a Record literal; Record expansion uses the labeled lane with `**`"));
                }
                Token::TripleAsterisk if !matches!(self.peek_next(), Token::Colon) => {
                    return Err(
                        self.error_message_here("`***` is not valid in a Record literal; Record has no positional lane, use `**` for labeled expansion")
                    );
                }
                Token::DoubleAsterisk | Token::Power if !matches!(self.peek_next(), Token::Colon) => {
                    self.bump();
                    let expr = self.parse_expr()?;
                    RecordLiteralEntry::Expansion {
                        expr,
                        range: (entry_start..self.prev_end).into(),
                    }
                }
                _ => {
                    let (label, value) = if let Some(label) = self.parse_product_label()? {
                        self.skip_newlines();
                        let value = self.parse_expr()?;
                        (label, value)
                    } else if let Token::Identifier(var_name) = self.peek().clone() {
                        let label_start = self.cur_start();
                        self.bump();
                        let label_range = (label_start..self.prev_end).into();
                        let label = ProductLabel::Static {
                            symbol: SymbolLiteralKind::Name(var_name.clone()),
                            syntax: ProductLabelSyntax::Bare,
                            range: label_range,
                        };
                        let value = Expr::Var {
                            value: var_name,
                            range: label_range,
                        };
                        (label, value)
                    } else {
                        return Err(self.error_here(strs(&["label"])));
                    };
                    let label_range = label.range();
                    RecordLiteralEntry::Field(RecordLiteralField {
                        label,
                        value,
                        range: (label_range.start..self.prev_end).into(),
                    })
                }
            };
            entries.push(entry);

            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            self.skip_newlines();
            if matches!(self.peek(), Token::RBrace) {
                break;
            }
        }

        self.expect(&Token::RBrace, &["\"}\""])?;
        Ok(Expr::RecordLiteral(Box::new(RecordLiteralExpr {
            entries,
            range: (start..self.prev_end).into(),
        })))
    }

    fn parse_set_literal(&mut self) -> ParserResult<Expr> {
        let start = self.cur_start();
        self.bump(); // `#{`
        self.skip_newlines();
        if self.eat(&Token::RBrace) {
            return Ok(Expr::SetLiteral(Box::new(SetLiteralExpr {
                entries: Vec::new(),
                range: (start..self.prev_end).into(),
            })));
        }

        let mut entries = Vec::new();
        loop {
            self.skip_newlines();
            let entry_start = self.cur_start();
            if self.eat(&Token::DoubleAsterisk) || self.eat(&Token::Power) || self.eat(&Token::Asterisk) {
                let expr = self.parse_expr()?;
                entries.push(SetLiteralEntry::Expansion {
                    expr,
                    range: (entry_start..self.prev_end).into(),
                });
            } else {
                let expr = self.parse_expr()?;
                if matches!(self.peek(), Token::Colon) {
                    return Err(self.error_message_here("structural Records use `{name: value}`; `#{...}` is Set syntax"));
                }
                entries.push(SetLiteralEntry::Element {
                    expr,
                    range: (entry_start..self.prev_end).into(),
                });
            }

            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            self.skip_newlines();
            if matches!(self.peek(), Token::RBrace) {
                break;
            }
        }

        self.expect(&Token::RBrace, &["\"}\""])?;
        Ok(Expr::SetLiteral(Box::new(SetLiteralExpr {
            entries,
            range: (start..self.prev_end).into(),
        })))
    }

    fn parse_map_literal(&mut self, start: usize, head: StaticSymbolRef, type_arguments: Option<Vec<TypeAnnotation>>) -> ParserResult<Expr> {
        self.expect(&Token::LBrace, &["\"{\""])?;
        self.skip_newlines();
        if self.eat(&Token::RBrace) {
            return Ok(Expr::MapLiteral(Box::new(MapLiteralExpr {
                head,
                type_arguments,
                entries: Vec::new(),
                range: (start..self.prev_end).into(),
            })));
        }
        let mut entries = Vec::new();
        loop {
            self.skip_newlines();
            let key_start = self.cur_start();
            if matches!(self.peek(), Token::Asterisk) {
                return Err(self.error_message_here("`*` is not valid in a Map literal; Map expansion uses the labeled lane with `**`"));
            }
            if matches!(self.peek(), Token::TripleAsterisk) {
                return Err(self.error_message_here("`***` is not valid in a Map literal; Map has no positional lane, use `**` for labeled expansion"));
            }
            if matches!(self.peek(), Token::DoubleAsterisk | Token::Power) {
                self.bump();
                let expr = self.parse_expr()?;
                entries.push(MapLiteralEntry::Expansion {
                    expr,
                    range: (key_start..self.prev_end).into(),
                });
                self.skip_newlines();
                if !self.eat(&Token::Comma) {
                    break;
                }
                self.skip_newlines();
                if matches!(self.peek(), Token::RBrace) {
                    break;
                }
                continue;
            }
            let key = if self.eat(&Token::LBracket) {
                let expr = self.parse_expr()?;
                self.expect(&Token::RBracket, &["\"]\""])?;
                MapLiteralKey::Computed {
                    expr,
                    range: (key_start..self.prev_end).into(),
                }
            } else {
                let name = self.expect_identifier(&["map key"])?;
                MapLiteralKey::BareSymbol {
                    name,
                    range: (key_start..self.prev_end).into(),
                }
            };
            self.expect(&Token::Colon, &["\":\""])?;
            self.skip_newlines();
            let value = self.parse_expr()?;
            entries.push(MapLiteralEntry::Association {
                key,
                value,
                range: (key_start..self.prev_end).into(),
            });
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            self.skip_newlines();
            if matches!(self.peek(), Token::RBrace) {
                break;
            }
        }
        self.skip_newlines();
        self.expect(&Token::RBrace, &["\"}\""])?;
        Ok(Expr::MapLiteral(Box::new(MapLiteralExpr {
            head,
            type_arguments,
            entries,
            range: (start..self.prev_end).into(),
        })))
    }

    /// Builds a free-form [`SyntaxErrorKind::Message`] diagnostic anchored at
    /// the current token's span.
    fn error_message_here(&self, msg: &str) -> SyntaxError {
        let lexeme = &self.tokens[self.pos];
        SyntaxError {
            kind: SyntaxErrorKind::Message(msg.to_string()),
            range: lexeme.start..lexeme.end,
        }
    }

    /// Parses a comma-separated, optionally `label:`-prefixed argument list.
    ///
    /// Shared by every call-shaped grammar: `(...)` call args and — since
    /// U-INDEX/ADR-0060 reuses this verbatim — `[...]` subscript args too.
    /// The short-circuit below checks for either closing delimiter so a
    /// zero-arg list (`f()`, `xs[]`) parses to an empty `Vec` regardless of
    /// which one the caller is about to [`Parser::expect`].
    fn parse_arg_list(&mut self) -> ParserResult<Vec<PackItem>> {
        self.skip_newlines();
        if matches!(self.peek(), Token::RParen | Token::RBracket) {
            return Ok(Vec::new());
        }
        let mut args = Vec::new();
        let mut labeled_phase = false;
        loop {
            self.skip_newlines();
            let start = self.cur_start();
            let item = if let Some(mode) = match self.peek() {
                Token::Asterisk => Some(ExpansionMode::Positional),
                Token::DoubleAsterisk => Some(ExpansionMode::Labeled),
                Token::TripleAsterisk => Some(ExpansionMode::Complete),
                _ => None,
            } {
                if labeled_phase && mode != ExpansionMode::Labeled {
                    return Err(self.error_message_here(match mode {
                        ExpansionMode::Positional => "positional expansion cannot follow a labeled argument",
                        ExpansionMode::Complete => "complete expansion cannot follow a labeled argument",
                        ExpansionMode::Labeled => unreachable!(),
                    }));
                }
                self.bump();
                let expr = self.parse_expr()?;
                if mode == ExpansionMode::Labeled {
                    labeled_phase = true;
                }
                PackItem::Expand {
                    mode,
                    expr,
                    range: (start..self.prev_end).into(),
                }
            } else {
                if let Some((label, value)) = self.parse_punned_label_value()? {
                    labeled_phase = true;
                    let label = match label {
                        ProductLabel::Static { symbol, range, .. } => PackLabel::Static {
                            text: exact_product_label_text(&symbol, range)?,
                            range,
                        },
                        ProductLabel::Computed { expr, range } => PackLabel::Computed { expr, range },
                    };
                    PackItem::Labeled {
                        label,
                        value,
                        range: (start..self.prev_end).into(),
                    }
                } else {
                    let label = self.parse_product_label()?;
                    if let Some(label) = label {
                        labeled_phase = true;
                        let label = match label {
                            ProductLabel::Static { symbol, range, .. } => PackLabel::Static {
                                text: exact_product_label_text(&symbol, range)?,
                                range,
                            },
                            ProductLabel::Computed { expr, range } => PackLabel::Computed { expr, range },
                        };
                        let value = self.parse_expr()?;
                        PackItem::Labeled {
                            label,
                            value,
                            range: (start..self.prev_end).into(),
                        }
                    } else {
                        if labeled_phase {
                            return Err(self.error_message_here("positional argument cannot follow a labeled argument"));
                        }
                        let expr = self.parse_expr()?;
                        PackItem::Positional {
                            expr,
                            range: (start..self.prev_end).into(),
                        }
                    }
                }
            };
            args.push(item);
            self.skip_newlines();
            if !self.eat(&Token::Comma) {
                break;
            }
            // Trailing comma: allow before the closing delimiter, as
            // declaration lists do.
            self.skip_newlines();
            if matches!(self.peek(), Token::RParen | Token::RBracket) {
                break;
            }
        }
        self.skip_newlines();
        Ok(args)
    }
}

fn exact_product_label_text(symbol: &SymbolLiteralKind, range: SourceRange) -> ParserResult<String> {
    crate::selector::exact_symbol_spelling(symbol).map_err(|error| SyntaxError {
        kind: SyntaxErrorKind::Message(error.to_string()),
        range: range.start..range.end,
    })
}

fn exact_symbol_kind(spec: ExactSelectorSyntax) -> SymbolLiteralKind {
    if spec.is_subscript {
        return SymbolLiteralKind::Subscript {
            labels: spec
                .slots
                .into_iter()
                .map(|slot| match slot.slot {
                    telos_common::selector::SelectorSlot::Positional => None,
                    telos_common::selector::SelectorSlot::Label(label) => Some(label),
                })
                .collect(),
            setter: matches!(spec.kind, telos_common::selector::SelectorKind::SubscriptSet),
        };
    }
    match spec.kind {
        telos_common::selector::SelectorKind::Getter => SymbolLiteralKind::Name(spec.base),
        telos_common::selector::SelectorKind::Setter => SymbolLiteralKind::Selector {
            name: format!("{}=", spec.base),
            labels: vec![None],
        },
        _ => SymbolLiteralKind::Selector {
            name: spec.base,
            labels: spec
                .slots
                .into_iter()
                .map(|slot| match slot.slot {
                    telos_common::selector::SelectorSlot::Positional => None,
                    telos_common::selector::SelectorSlot::Label(label) => Some(label),
                })
                .collect(),
        },
    }
}

/// Maps a token to its binary-operator precedence and [`BinaryOp`], or `None`.
///
/// Higher numbers bind tighter: `or` (1), `and` (2), equality (3), comparison
/// (4), additive (5), multiplicative (6).
fn binary_op(token: &Token) -> Option<(u8, BinaryOp)> {
    Some(match token {
        Token::Or => (1, BinaryOp::Or),
        Token::And => (2, BinaryOp::And),
        Token::EqualEqual => (3, BinaryOp::Equal),
        Token::TripleEqual => (3, BinaryOp::Same),
        Token::BangEqual => (3, BinaryOp::NotEqual),
        Token::Less => (4, BinaryOp::LessThan),
        Token::LessEqual => (4, BinaryOp::LessThanOrEqual),
        Token::Greater => (4, BinaryOp::GreaterThan),
        Token::GreaterEqual => (4, BinaryOp::GreaterThanOrEqual),
        Token::Spaceship => (4, BinaryOp::Compare),
        Token::Plus => (5, BinaryOp::Add),
        Token::Minus => (5, BinaryOp::Subtract),
        Token::Asterisk => (6, BinaryOp::Multiply),
        Token::DoubleAsterisk | Token::Power => (6, BinaryOp::Power),
        Token::Slash => (6, BinaryOp::Divide),
        Token::SlashTilde => (6, BinaryOp::IntegerDivide),
        Token::Percent => (6, BinaryOp::Modulo),
        Token::ShiftLeft => (5, BinaryOp::ShiftLeft),
        Token::ShiftRight => (5, BinaryOp::ShiftRight),
        Token::Ampersand => (4, BinaryOp::BitAnd),
        Token::Caret => (3, BinaryOp::BitXor),
        Token::Pipe => (2, BinaryOp::BitOr),
        _ => return None,
    })
}

fn contextual_relation_op(token: &Token) -> Option<RelationOp> {
    match token {
        Token::Identifier(name) if name == "understands" => Some(RelationOp::Understands),
        _ => None,
    }
}

fn finish_chain(operands: Vec<Expr>, mut operators: Vec<(RelationOp, SourceRange)>, range: SourceRange) -> Expr {
    if operands.len() == 2 && operators.len() == 1 {
        let (op, op_range) = operators.remove(0);
        if let RelationOp::Binary(binary) = op {
            let mut it = operands.into_iter();
            let left = it.next().unwrap();
            let right = it.next().unwrap();
            return Expr::Binary(Box::new(BinaryExpr {
                op: binary,
                op_range: Some(op_range),
                left,
                right,
                range,
            }));
        }
        operators.push((op, op_range));
    }
    Expr::ComparisonChain(Box::new(ComparisonChainExpr {
        operands,
        operators: operators.into_iter().map(|(op, _)| op).collect(),
        range,
    }))
}

fn is_chain_relation(op: &BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Equal
            | BinaryOp::Same
            | BinaryOp::NotEqual
            | BinaryOp::LessThan
            | BinaryOp::LessThanOrEqual
            | BinaryOp::GreaterThan
            | BinaryOp::GreaterThanOrEqual
    )
}

/// Maps a compound-assignment token (`+=`, `-=`, ...) to the [`BinaryOp`] it
/// desugars to, or `None`.
fn compound_op(token: &Token) -> Option<BinaryOp> {
    Some(match token {
        Token::PlusEqual => BinaryOp::Add,
        Token::MinusEqual => BinaryOp::Subtract,
        Token::AsteriskEqual => BinaryOp::Multiply,
        Token::SlashEqual => BinaryOp::Divide,
        Token::PercentEqual => BinaryOp::Modulo,
        _ => return None,
    })
}

/// Whether two derivation paths are spelled identically (root and members).
///
/// This is the syntactic half of ATTR-DERIVATION-SET; resolved-target
/// duplicates through aliases are rejected after resolution.
fn same_derivation_path(left: &crate::ast::StaticSymbolRef, right: &crate::ast::StaticSymbolRef) -> bool {
    left.root == right.root && left.members.len() == right.members.len() && left.members.iter().zip(&right.members).all(|(l, r)| l.name == r.name)
}

/// Renders a derivation path as written (`Eq`, `traits.Hash`).
fn derivation_path_text(path: &crate::ast::StaticSymbolRef) -> String {
    let mut text = path.root.clone();
    for member in &path.members {
        text.push('.');
        text.push_str(&member.name);
    }
    text
}

/// Splits an interpolation hole body `expr[:format_spec]` at the first single
/// `:` at delimiter depth 0, ignoring `::` path separators, strings, and chars.
fn split_interpolation_format_spec(source: &str) -> (&str, Option<(&str, usize)>) {
    let bytes = source.as_bytes();
    let mut i = 0usize;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;
    let mut in_string = false;
    let mut in_char = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if in_char {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_char = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'\'' => in_char = true,
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b'{' => brace += 1,
            b'}' => brace = brace.saturating_sub(1),
            b':' if paren == 0 && bracket == 0 && brace == 0 => {
                if bytes.get(i + 1) == Some(&b':') {
                    i += 2;
                    continue;
                }
                return (&source[..i], Some((&source[i + 1..], i + 1)));
            }
            _ => {}
        }
        i += 1;
    }
    (source, None)
}

/// Validates `[[fill]align][sign][#][0][width][.precision][type]` syntax.
fn is_valid_interpolation_format_spec(spec: &str) -> bool {
    if spec.is_empty() {
        return true;
    }
    if spec.chars().any(char::is_whitespace) {
        return false;
    }
    let chars: Vec<char> = spec.chars().collect();
    let mut i = 0usize;

    // Optional [fill]align
    if i + 1 < chars.len() && matches!(chars[i + 1], '<' | '^' | '>') {
        if matches!(chars[i], ')' | '\n' | '\r') {
            return false;
        }
        i += 2;
    } else if i < chars.len() && matches!(chars[i], '<' | '^' | '>') {
        i += 1;
    }

    // Optional sign
    if i < chars.len() && matches!(chars[i], '+' | '-') {
        i += 1;
    }

    // Optional alternate '#'
    let mut alt = false;
    if i < chars.len() && chars[i] == '#' {
        alt = true;
        i += 1;
    }

    // Optional zero-pad '0'
    if i < chars.len() && chars[i] == '0' {
        i += 1;
    }

    // Optional width ([1-9][0-9]*)
    if i < chars.len() && ('1'..='9').contains(&chars[i]) {
        i += 1;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
    }

    // Optional .precision (.[0-9]+)
    if i < chars.len() && chars[i] == '.' {
        i += 1;
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }

    // Optional fmt_type
    let mut fmt_type = None;
    if i < chars.len() {
        let ch = chars[i];
        if !matches!(ch, '?' | 'x' | 'X' | 'b' | 'o' | 'e' | 'E') {
            return false;
        }
        fmt_type = Some(ch);
        i += 1;
    }

    if i != chars.len() {
        return false;
    }

    // '#' is only legal with '?', 'x', 'X', 'b', 'o'.
    if alt && !matches!(fmt_type, Some('?' | 'x' | 'X' | 'b' | 'o')) {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_source_parses_to_empty_program() {
        let result = parse("", 0);
        assert!(result.errors.is_empty());
        assert!(result.program.statements.is_empty());
    }

    #[test]
    fn trailing_newline_is_accepted() {
        // F10: a file ending in a newline must parse cleanly.
        assert!(parse_source("let x = 1\n", 0).is_ok());
    }

    #[test]
    fn class_keyword_is_valid_selector_in_class_members() {
        let source = "native class Object {\n  native class -> Dynamic\n  native class=(_ value: Dynamic) -> Dynamic\n  native try() -> Dynamic\n}\n";
        let program = parse_source(source, 0).expect("class selectors must parse");
        let Statement::Class(class) = program.statements.into_iter().next().expect("class statement") else {
            panic!("expected class declaration");
        };
        assert!(matches!(&class.members[0], ClassMember::Getter(getter) if getter.name == "class"));
        assert!(matches!(&class.members[1], ClassMember::Setter(setter) if setter.name == "class"));
        assert!(matches!(&class.members[2], ClassMember::Method(method) if method.name == "try"));
    }

    #[test]
    fn generic_return_declaration_accepts_next_member_attribute() {
        let source = "class Holder {\n  value -> Option<Int>\n  native next -> Int\n}\n";
        let program = parse_source(source, 0).expect("generic declaration must terminate before next attribute");
        let Statement::Class(class) = program.statements.into_iter().next().expect("class statement") else {
            panic!("expected class declaration");
        };
        assert_eq!(class.members.len(), 2);
    }

    #[test]
    fn recovers_and_reports_multiple_errors() {
        // Two broken top-level statements must both be reported, not just the
        // first — error recovery synchronises between them. Each line must end
        // in a token that *can* end a statement (a number here) so the
        // separating newline is preserved after a value; a line ending in an
        // operator is joined by the lexer/parser continuation rules.
        let result = parse("let = 9\nlet = 9\n", 0);
        assert!(result.errors.len() >= 2, "expected at least two recovered errors, got {:?}", result.errors);
    }

    #[test]
    fn offset_is_applied_to_spans() {
        let result = parse("x", 100);
        let stmt = &result.program.statements[0];
        let Statement::Expr { range, .. } = stmt else {
            panic!("expected an expression statement");
        };
        assert_eq!(range.start, 100);
        assert_eq!(range.end, 101);
    }

    #[test]
    fn parse_error_exits_with_first_error() {
        let err = parse_source("let = )", 0).unwrap_err();
        assert_eq!(err.range, 4..5);
    }

    #[test]
    fn try_handler_rejects_clauses_after_catch() {
        for tail in ["on Problem problem {}", "catch other {}"] {
            let prefix = "try {} catch failure {} ";
            let error = parse_source(&format!("{prefix}{tail}"), 0).unwrap_err();
            assert_eq!(error.range.start, prefix.len());
            assert!(error.to_string().contains("nest another try"));
        }
        only_statement("try { try {} catch inner {} } on Problem outer {} ensure {}");
    }

    #[test]
    fn try_handler_requires_a_clause_and_final_cleanup() {
        for bad in ["try {}", "try {} catch {}", "try {} catch a,b,c {}", "try {} on E a,b,c {}"] {
            assert!(parse_source(bad, 0).is_err(), "{bad}");
        }
        for tail in ["on E e {}", "catch e {}", "ensure {}"] {
            let prefix = "try {} ensure {}\n";
            let error = parse_source(&format!("{prefix}{tail}"), 0).unwrap_err();
            assert_eq!(error.range.start, prefix.len());
            assert!(error.to_string().contains("after ensure"));
        }
        let Statement::Expr {
            expr: Expr::MethodCall(call), ..
        } = only_statement("try {} ensure {}")
        else {
            panic!("expected cleanup")
        };
        assert_eq!(call.method, "ensure");
        assert!(matches!(&call.object, Expr::Block(body) if !body.expr_body));
        for name in ["on", "catch", "ensure"] {
            let program = parse_source(&format!("try {{}} ensure {{}}\n{name}()"), 0).unwrap();
            assert_eq!(program.statements.len(), 2);
            let Statement::Expr {
                expr: Expr::MethodCall(call), ..
            } = only_statement(&format!("client.{name}()"))
            else {
                panic!("expected ordinary send")
            };
            assert_eq!(call.method, name);
            assert!(call.args.is_empty());
        }
    }

    #[test]
    fn try_handler_multiline_chain_preserves_eager_boundaries() {
        let source = "try { work() }\n on Frame<Int> e { retry(e) }\n on IndexingError::Key(key: _) e, r { r.rethrow() }\n catch last { log(last) }\n ensure { close() }";
        let Statement::Expr { expr, range } = only_statement(source) else {
            panic!("expected tail expression")
        };
        assert_eq!(range.start..range.end, 0..source.len());
        let mut current = &expr;
        for (keyword, target, binders, body) in [
            ("ensure", "", "", "{ close() }"),
            ("catch", "catch", "last", "{ log(last) }"),
            ("on", "IndexingError::Key(key: _)", "e, r", "{ r.rethrow() }"),
            ("on", "Frame<Int>", "e", "{ retry(e) }"),
        ] {
            let Expr::MethodCall(call) = current else { panic!("expected {keyword} send") };
            let span = call.method_range.unwrap();
            assert_eq!(&source[span.start..span.end], keyword);
            assert_eq!(call.range.start..call.range.end, 0..source.find(body).unwrap() + body.len());
            let callback = positional_pack_expr(call.args.last().unwrap());
            let Expr::Block(block) = callback else { panic!("expected callback") };
            assert!(block.is_try_clause, "{keyword} must preserve its source return target");
            assert_eq!(&source[block.range.start..block.range.end], body);
            if keyword != "ensure" {
                assert_eq!(call.method, "on");
                let argument = positional_pack_expr(&call.args[0]);
                assert_eq!(matches!(argument, Expr::CatchAllTarget { .. }), keyword == "catch");
                let span = argument.range();
                assert_eq!(&source[span.start..span.end], target);
                let names = block.params.fixed.iter().map(|p| &source[p.range.start..p.range.end]).collect::<Vec<_>>();
                assert_eq!(names.join(", "), binders);
            }
            let Expr::Block(receiver) = &call.object else {
                panic!("expected protected block")
            };
            assert!(receiver.is_try_clause);
            assert!(receiver.params.fixed.is_empty());
            if target == "Frame<Int>" {
                assert!(!receiver.expr_body);
                assert_eq!(&source[receiver.range.start..receiver.range.end], "{ work() }");
            } else {
                assert!(receiver.expr_body);
                let [Statement::Expr { expr, range }] = receiver.body.as_slice() else {
                    panic!("expected previous send")
                };
                assert_eq!(*range, receiver.range);
                current = expr;
            }
        }
    }

    #[test]
    fn try_handler_does_not_mark_nested_closures_as_clauses() {
        let Statement::Expr {
            expr: Expr::MethodCall(call), ..
        } = only_statement("try { work() } catch e { || { return 1 } }")
        else {
            panic!("expected handler send")
        };
        let Expr::Block(handler) = positional_pack_expr(call.args.last().unwrap()) else {
            panic!("expected handler")
        };
        let [Statement::Expr { expr: Expr::Block(inner), .. }] = handler.body.as_slice() else {
            panic!("expected a nested closure literal")
        };
        assert!(handler.is_try_clause);
        assert!(!inner.is_try_clause);
    }

    #[test]
    fn try_handler_keeps_selector_and_occurrence_ranges() {
        for (head, target) in [
            ("on Failure<Int>::Bad(_)", "Failure<Int>::Bad(_)"),
            ("on any Group", "any Group"),
            ("catch", "catch"),
        ] {
            let source = format!("try {{}} {head} problem, raised {{}}");
            let Statement::Expr {
                expr: Expr::MethodCall(call), ..
            } = only_statement(&source)
            else {
                panic!("handler")
            };
            let keyword = call.method_range.unwrap();
            assert_eq!(&source[keyword.start..keyword.end], head.split_whitespace().next().unwrap());
            let target_range = positional_pack_expr(&call.args[0]).range();
            assert_eq!(&source[target_range.start..target_range.end], target);
            let Expr::Block(handler) = positional_pack_expr(&call.args[1]) else {
                panic!("callback")
            };
            let [first, second] = handler.params.fixed.as_slice() else {
                panic!("two binders")
            };
            assert_eq!(&source[first.range.start..first.range.end], "problem");
            assert_eq!(&source[second.range.start..second.range.end], "raised");
        }
    }

    #[test]
    fn try_handler_parameters_preserve_exact_identifier_ranges() {
        let source = "try {} on Problem e {} catch e {}";
        let Statement::Expr {
            expr: Expr::MethodCall(catch_call),
            ..
        } = only_statement(source)
        else {
            panic!("expected desugared catch call");
        };
        let Expr::Block(catch_handler) = positional_pack_expr(&catch_call.args[1]) else {
            panic!("expected catch handler block");
        };
        let catch_parameter = &catch_handler.params.fixed[0];

        let Expr::Block(rewrapped) = &catch_call.object else {
            panic!("expected nested on expression to be rewrapped");
        };
        let [
            Statement::Expr {
                expr: Expr::MethodCall(on_call),
                ..
            },
        ] = rewrapped.body.as_slice()
        else {
            panic!("expected the inner on call");
        };
        let Expr::Block(on_handler) = positional_pack_expr(&on_call.args[1]) else {
            panic!("expected on handler block");
        };
        let on_parameter = &on_handler.params.fixed[0];
        let Expr::CatchAllTarget { range } = positional_pack_expr(&catch_call.args[0]) else {
            panic!("expected a hygienic catch-all target");
        };
        assert_eq!(&source[range.start..range.end], "catch");
        assert_eq!(on_parameter.annotation.as_ref().unwrap().origin_symbol_ref().unwrap().root, "Problem");

        assert_ne!(on_parameter.range, catch_parameter.range);
        assert_eq!(&source[on_parameter.range.start..on_parameter.range.end], "e");
        assert_eq!(&source[catch_parameter.range.start..catch_parameter.range.end], "e");
    }

    #[test]
    fn a_relation_closed_by_a_looser_operator_keeps_its_own_span() {
        let source = "a === b or c === d";
        let Statement::Expr { expr: Expr::Binary(or), .. } = only_statement(source) else {
            panic!("expected `or` binary expression");
        };
        assert!(matches!(or.op, BinaryOp::Or));
        assert_eq!(&source[or.range.start..or.range.end], source);
        assert_eq!(&source[or.left.range().start..or.left.range().end], "a === b");
        assert_eq!(&source[or.right.range().start..or.right.range().end], "c === d");
    }

    #[test]
    fn new_operators_and_expression_ellipsis_parse() {
        let Statement::Expr {
            expr: Expr::Binary(binary), ..
        } = only_statement("1 === 1")
        else {
            panic!("expected exact-sameness binary expression");
        };
        assert!(matches!(binary.op, BinaryOp::Same));

        let Statement::Expr {
            expr: Expr::Binary(binary), ..
        } = only_statement("a <=> b")
        else {
            panic!("expected spaceship binary expression");
        };
        assert!(matches!(binary.op, BinaryOp::Compare));

        let Statement::Expr {
            expr: Expr::Ellipsis { .. }, ..
        } = only_statement("...")
        else {
            panic!("expected expression ellipsis");
        };
    }

    #[test]
    fn control_headers_accept_grouped_and_unwrapped_conditions() {
        assert!(parse("if value { value }", 0).errors.is_empty());
        assert!(parse("if (value or other) { value }", 0).errors.is_empty());
        assert!(parse("if value.isEmpty { value }", 0).errors.is_empty());
        assert!(parse("while value { break }", 0).errors.is_empty());
        assert!(parse("while (value and other) { break }", 0).errors.is_empty());
        assert!(parse("while value.isEmpty { break }", 0).errors.is_empty());
    }

    #[test]
    fn for_lanes_preserve_tuple_patterns_and_contextual_at() {
        let Statement::For(for_statement) = only_statement("for (x, y) at i in pairs, z in values { x }") else {
            panic!("expected for statement");
        };
        assert_eq!(for_statement.lanes.len(), 2);
        assert!(matches!(for_statement.lanes[0].pattern, Pattern::Tuple { .. }));
        assert_eq!(for_statement.lanes[0].index.as_ref().map(|index| index.name.as_str()), Some("i"));
        assert!(matches!(&for_statement.lanes[1].pattern, Pattern::Name { name, .. } if name == "z"));
    }

    #[test]
    fn contextual_relations_form_explicit_comparison_chains() {
        let Statement::Expr {
            expr: Expr::ComparisonChain(chain),
            ..
        } = only_statement("a < b <= c understands target")
        else {
            panic!("expected comparison chain");
        };
        assert_eq!(chain.operands.len(), 4);
        assert!(matches!(chain.operators[0], RelationOp::Binary(BinaryOp::LessThan)));
        assert!(matches!(chain.operators[1], RelationOp::Binary(BinaryOp::LessThanOrEqual)));
        assert!(matches!(chain.operators[2], RelationOp::Understands));
    }

    #[test]
    fn if_let_and_while_let_are_explicit_nodes() {
        let Statement::Expr { expr: Expr::IfLet(if_let), .. } = only_statement("if let Some(value) = option { value } else { None }") else {
            panic!("expected if let expression");
        };
        assert!(matches!(if_let.pattern, Pattern::Variant(VariantPattern { ref base, .. }) if base == "Some"));

        let Statement::Expr {
            expr: Expr::WhileLet(while_let),
            ..
        } = only_statement("while let Some(value) = next() { value }")
        else {
            panic!("expected while let expression");
        };
        assert!(matches!(while_let.pattern, Pattern::Variant(VariantPattern { ref base, .. }) if base == "Some"));
    }

    #[test]
    fn plain_while_is_explicit_and_while_true_remains_a_send() {
        let Statement::Expr {
            expr: Expr::While(while_expr), ..
        } = only_statement("while ready { break }")
        else {
            panic!("expected explicit while expression");
        };
        assert!(matches!(while_expr.condition, Expr::Var { ref value, .. } if value == "ready"));
        let Expr::LexicalBlock(body) = &while_expr.body else {
            panic!("expected braced body to be a lexical block");
        };
        assert!(matches!(body.body.as_slice(), [Statement::Break { .. }]));

        let Statement::Expr {
            expr: Expr::MethodCall(call), ..
        } = only_statement("|| { true }.whileTrue || { false }")
        else {
            panic!("expected explicit whileTrue method send");
        };
        assert_eq!(call.method, "whileTrue");
        assert!(matches!(&call.object, Expr::Block(_)));
    }

    /// Returns the single statement of a program that must parse cleanly.
    fn only_statement(src: &str) -> Statement {
        let result = parse(src, 0);
        assert!(result.errors.is_empty(), "unexpected errors: {:?}", result.errors);
        assert_eq!(result.program.statements.len(), 1);
        result.program.statements.into_iter().next().unwrap()
    }

    fn positional_pack_expr(item: &PackItem) -> &Expr {
        match item {
            PackItem::Positional { expr, .. } => expr,
            other => panic!("expected positional pack item, got {other:?}"),
        }
    }

    fn static_pack_label(item: &PackItem) -> Option<&str> {
        match item {
            PackItem::Positional { .. } => None,
            PackItem::Labeled {
                label: PackLabel::Static { text, .. },
                ..
            } => Some(text),
            other => panic!("expected static pack item, got {other:?}"),
        }
    }

    fn pack_item_range(item: &PackItem) -> SourceRange {
        match item {
            PackItem::Positional { range, .. } | PackItem::Labeled { range, .. } | PackItem::Expand { range, .. } => *range,
        }
    }

    #[test]
    fn let_binding_records_immutable_kind() {
        let Statement::Let(binding) = only_statement("let x = 1") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding.kind, BindingKind::Let);
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "x"));
        assert!(binding.value.is_some());
    }

    #[test]
    fn const_binding_records_immutable_kind() {
        let Statement::Let(binding) = only_statement("const x = 1") else {
            panic!("expected a const binding");
        };
        assert_eq!(binding.kind, BindingKind::Const);
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "x"));
        assert!(binding.value.is_some());
    }

    #[test]
    fn parse_let_is_runtime_immutable_kind() {
        let Statement::Let(binding) = only_statement("let x = 1") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding.kind, BindingKind::Let);
        assert_eq!(binding.kind.phase(), crate::ast::BindingPhase::Runtime);
        assert_eq!(binding.kind.runtime_mutability(), Some(crate::ast::RuntimeMutability::Immutable));
        assert!(!binding.kind.is_mutable());
        assert!(!binding.kind.is_static());
        assert!(binding.kind.requires_initializer());
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "x"));
        assert!(binding.value.is_some());
    }

    #[test]
    fn parse_let_mut_is_distinct_binding_kind() {
        let Statement::Let(binding) = only_statement("let mut x = 1") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding.kind, BindingKind::LetMut);
        assert_eq!(binding.kind.phase(), crate::ast::BindingPhase::Runtime);
        assert_eq!(binding.kind.runtime_mutability(), Some(crate::ast::RuntimeMutability::Mutable));
        assert!(binding.kind.is_mutable());
        assert!(!binding.kind.is_static());
        assert!(!binding.kind.requires_initializer());
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "x"));
        assert!(binding.value.is_some());
    }

    #[test]
    fn parse_initializerless_let_mut_name() {
        let Statement::Let(binding) = only_statement("let mut x") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding.kind, BindingKind::LetMut);
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "x"));
        assert!(binding.value.is_none());

        let Statement::Let(binding_typed) = only_statement("let mut y: Int") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding_typed.kind, BindingKind::LetMut);
        assert!(matches!(&binding_typed.pattern, Pattern::Name { name, .. } if name == "y"));
        assert!(binding_typed.annotation.is_some());
        assert!(binding_typed.value.is_none());
    }

    #[test]
    fn parse_contextual_mut_binding_named_mut() {
        // `let mut = 1` binds variable named `mut` as runtime immutable `let`
        let Statement::Let(binding) = only_statement("let mut = 1") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding.kind, BindingKind::Let);
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "mut"));
        assert!(binding.value.is_some());

        // `let mut mut = 1` binds variable named `mut` as runtime mutable `let mut`
        let Statement::Let(binding2) = only_statement("let mut mut = 1") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding2.kind, BindingKind::LetMut);
        assert!(matches!(&binding2.pattern, Pattern::Name { name, .. } if name == "mut"));
        assert!(binding2.value.is_some());
    }

    #[test]
    fn contextual_mut_does_not_become_global_keyword() {
        let Statement::Let(binding) = only_statement("let mut_var = 1") else {
            panic!("expected a let binding");
        };
        assert_eq!(binding.kind, BindingKind::Let);
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "mut_var"));
    }

    #[test]
    fn parse_contextual_mut_field() {
        let Statement::Class(class_def) = only_statement("class C {\n  mut _x: Int\n}\n") else {
            panic!("expected class def");
        };
        let ClassMember::Field(field) = &class_def.members[0] else {
            panic!("expected field def");
        };
        assert_eq!(field.name, "_x");
        assert!(field.mutable);
    }

    #[test]
    fn parse_bare_field_as_immutable_target_form() {
        let Statement::Class(class_def) = only_statement("class C {\n  _x: Int\n}\n") else {
            panic!("expected class def");
        };
        let ClassMember::Field(field) = &class_def.members[0] else {
            panic!("expected field def");
        };
        assert_eq!(field.name, "_x");
        assert!(!field.mutable);
    }

    #[test]
    fn legacy_const_field_spelling_is_rejected_with_migration_guidance() {
        let parsed = parse("class C {\n  const _x: Int\n}\n", 0);
        assert_eq!(parsed.errors.len(), 1);
        assert!(parsed.errors[0].to_string().contains("`const` is not field syntax"));
        assert!(parsed.errors[0].to_string().contains("`mut _field`"));
    }

    #[test]
    fn tuple_pattern_parses_two_element_binding() {
        // U14, open-questions.md Q7: `let (a, b) = point` — a tuple pattern.
        let Statement::Let(binding) = only_statement("let (a, b) = point") else {
            panic!("expected a let binding");
        };
        let Pattern::Tuple { positionals, labeled, .. } = &binding.pattern else {
            panic!("expected a tuple pattern, got {:?}", binding.pattern);
        };
        assert_eq!(positionals.len(), 2);
        assert!(labeled.is_empty());
        assert!(matches!(&positionals[0], Pattern::Name { name, .. } if name == "a"));
        assert!(matches!(&positionals[1], Pattern::Name { name, .. } if name == "b"));
    }

    #[test]
    fn paren_pattern_with_no_comma_is_grouping_not_a_one_tuple() {
        // Mirrors the RHS literal's grouping-vs-tuple rule: `(x)` is `x`.
        let Statement::Let(binding) = only_statement("let (x) = point") else {
            panic!("expected a let binding");
        };
        assert!(matches!(&binding.pattern, Pattern::Name { name, .. } if name == "x"));
    }

    #[test]
    fn list_pattern_with_rest_parses() {
        // U14: `let [first, *rest] = list`.
        let Statement::Let(binding) = only_statement("let [first, *rest] = list") else {
            panic!("expected a let binding");
        };
        let Pattern::List { elements, rest, .. } = &binding.pattern else {
            panic!("expected a list pattern, got {:?}", binding.pattern);
        };
        assert_eq!(elements.len(), 1);
        assert!(matches!(&elements[0], Pattern::Name { name, .. } if name == "first"));
        let Some(SequencePatternRest::Capture { pattern: rest, .. }) = rest.as_ref() else {
            panic!("expected a capture rest sub-pattern, got {rest:?}");
        };
        assert!(matches!(rest.as_ref(), Pattern::Name { name, .. } if name == "rest"));
    }

    #[test]
    fn list_literal_parses_positional_expansion() {
        let Statement::Expr { expr, .. } = only_statement("[first, *middle, last,]") else {
            panic!("expected a List literal expression");
        };
        let Expr::BracketLiteral(list) = expr else {
            panic!("expected Bracket literal, got {expr:?}");
        };
        assert_eq!(list.elements.len(), 3);
        assert!(matches!(&list.elements[0], BracketLiteralElement::Element { .. }));
        assert!(matches!(&list.elements[1], BracketLiteralElement::Expansion { .. }));
        assert!(matches!(&list.elements[2], BracketLiteralElement::Element { .. }));
    }

    #[test]
    fn list_literal_rejects_labeled_expansion_operators() {
        for (source, range, message) in [
            (
                "[**source]",
                1..3,
                "`**` is not valid in a List literal; List has only a positional lane, use `*`",
            ),
            (
                "[***source]",
                1..4,
                "`***` is not valid in a List literal; complete expansion requires positional and labeled lanes, but List has only a positional lane",
            ),
        ] {
            let error = parse_source(source, 0).expect_err("invalid List expansion should fail during parsing");
            assert_eq!(error.range, range);
            assert!(error.to_string().contains(message), "unexpected diagnostic: {error}");
        }
    }

    #[test]
    fn unqualified_call_preserves_explicit_generic_arguments() {
        for (source, expected) in [
            ("staticAt<0>(row)", Some(1)),
            ("staticAt<-1>(row)", Some(1)),
            ("identity<Int>(1)", Some(1)),
            ("identity<>()", Some(0)),
            ("identity(1)", None),
        ] {
            let Statement::Expr {
                expr: Expr::UnqualifiedCall(call),
                ..
            } = only_statement(source)
            else {
                panic!("expected an unqualified call: {source}");
            };
            assert_eq!(call.type_arguments.as_ref().map(Vec::len), expected, "{source}");
        }
        let Statement::Expr {
            expr: Expr::ComparisonChain(_),
            ..
        } = only_statement("value < other > (third)")
        else {
            panic!("spaced comparisons must not become calls");
        };
        let Statement::Expr {
            expr: Expr::MethodCall(call), ..
        } = only_statement("Box<Int>(1)")
        else {
            panic!("uppercase generic construction must remain a type-form call");
        };
        assert!(matches!(call.object, Expr::TypeForm(_)));
    }

    #[test]
    fn method_call_preserves_omitted_empty_and_explicit_generic_applications() {
        let Statement::Expr { expr, .. } = only_statement("Probe.make<Int>()") else {
            panic!()
        };
        let Expr::MethodCall(call) = expr else { panic!("expected a method call") };
        let arguments = call.type_arguments.as_ref().expect("explicit generic application");
        assert_eq!(arguments.len(), 1);
        assert!(matches!(&arguments[0], GenericArgumentSyntax::Single(_)));

        let Statement::Expr { expr, .. } = only_statement("value.convert<Int, String>(1)") else {
            panic!()
        };
        let Expr::MethodCall(call) = expr else { panic!("expected a method call") };
        assert_eq!(call.type_arguments.as_ref().expect("explicit generic application").len(), 2);

        let Statement::Expr { expr, .. } = only_statement("value.convert<>()") else {
            panic!()
        };
        let Expr::MethodCall(call) = expr else { panic!("expected a method call") };
        assert!(call.type_arguments.as_ref().is_some_and(Vec::is_empty), "explicit <> must remain present");

        let Statement::Expr { expr, .. } = only_statement("value.convert()") else {
            panic!()
        };
        let Expr::MethodCall(call) = expr else { panic!("expected a method call") };
        assert!(call.type_arguments.is_none(), "omitted generics must remain distinct from explicit <>");
    }

    #[test]
    fn method_type_arguments_accept_record_forms_without_confusing_comparisons() {
        for source in ["Probe.accept<{ x: Int }>({ x: 1 })", "Probe.accept<List<{ x: { y: Int } }>>(value)"] {
            let Statement::Expr {
                expr: Expr::MethodCall(call), ..
            } = only_statement(source)
            else {
                panic!("expected a method call: {source}");
            };
            assert_eq!(call.type_arguments.as_ref().expect("explicit generic application").len(), 1, "{source}");
        }

        let Statement::Expr {
            expr: Expr::ComparisonChain(_),
            ..
        } = only_statement("value.method < { x: Int } > (other)")
        else {
            panic!("spaced comparisons must remain comparisons");
        };
    }

    #[test]
    fn qualified_type_application_call_is_not_a_method_type_argument_list() {
        let Statement::Expr { expr, .. } = only_statement("Mod.Type<Int>(1)") else {
            panic!()
        };
        let Expr::MethodCall(call) = expr else { return };
        assert!(call.type_arguments.is_none(), "an uppercase member keeps type-application meaning");
    }

    #[test]
    fn generic_arguments_accept_labeled_pack_entries() {
        let Statement::Expr { expr, .. } = only_statement("Probe.send<Pack<String, amount: Int>, Int>()") else {
            panic!()
        };
        let Expr::MethodCall(call) = expr else { panic!("expected a method call") };
        let call_arguments = call.type_arguments.as_ref().expect("explicit generic application");
        assert_eq!(call_arguments.len(), 2);
        let GenericArgumentSyntax::Single(annotation) = &call_arguments[0] else {
            panic!()
        };
        let TypeAnnotationExpr::Application { arguments, .. } = &annotation.expr else {
            panic!()
        };
        assert!(matches!(&arguments[0], GenericArgumentSyntax::Single(_)));
        assert!(matches!(&arguments[1], GenericArgumentSyntax::Labeled { label, .. } if label == "amount"));
    }

    #[test]
    fn bracket_literal_parses_explicit_heads_and_inference_holes() {
        let Statement::Expr { expr, .. } = only_statement("<Int>[1, 2]") else {
            panic!()
        };
        let Expr::BracketLiteral(bracket) = expr else { panic!() };
        let head = bracket.head.as_ref().expect("expected head");
        assert_eq!(head.arguments.len(), 1);
        assert!(matches!(&head.arguments[0], GenericArgumentSyntax::Single(_)));
        assert_eq!(bracket.elements.len(), 2);

        let Statement::Expr { expr, .. } = only_statement("<_>[1, 2]") else {
            panic!()
        };
        let Expr::BracketLiteral(bracket) = expr else { panic!() };
        let head = bracket.head.as_ref().expect("expected head");
        assert_eq!(head.arguments.len(), 1);
        assert!(matches!(&head.arguments[0], GenericArgumentSyntax::InferenceHole { .. }));

        let Statement::Expr { expr, .. } = only_statement("<Int, 3>[1, 2, 3]") else {
            panic!()
        };
        let Expr::BracketLiteral(bracket) = expr else { panic!() };
        let head = bracket.head.as_ref().expect("expected head");
        assert_eq!(head.arguments.len(), 2);
        assert!(matches!(&head.arguments[0], GenericArgumentSyntax::Single(_)));
        assert!(matches!(&head.arguments[1], GenericArgumentSyntax::Value(_)));

        let Statement::Expr { expr, .. } = only_statement("<_, _>[1, 2, 3]") else {
            panic!()
        };
        let Expr::BracketLiteral(bracket) = expr else { panic!() };
        let head = bracket.head.as_ref().expect("expected head");
        assert_eq!(head.arguments.len(), 2);
        assert!(matches!(&head.arguments[0], GenericArgumentSyntax::InferenceHole { .. }));
        assert!(matches!(&head.arguments[1], GenericArgumentSyntax::InferenceHole { .. }));

        let Statement::Expr { expr, .. } = only_statement("<List<Int>>[]") else {
            panic!()
        };
        let Expr::BracketLiteral(bracket) = expr else { panic!() };
        assert!(bracket.head.is_some());

        let Statement::Expr { expr, .. } = only_statement("<\n  Int,\n  3\n>[\n  1, 2, 3\n]") else {
            panic!()
        };
        let Expr::BracketLiteral(bracket) = expr else { panic!() };
        assert_eq!(bracket.head.as_ref().unwrap().arguments.len(), 2);
        assert_eq!(bracket.elements.len(), 3);
    }

    #[test]
    fn nested_tuple_pattern_parses() {
        // U14: `let ((a, b), c) = …` — patterns nest recursively.
        let Statement::Let(binding) = only_statement("let ((a, b), c) = pair") else {
            panic!("expected a let binding");
        };
        let Pattern::Tuple { positionals, labeled, .. } = &binding.pattern else {
            panic!("expected a tuple pattern, got {:?}", binding.pattern);
        };
        assert_eq!(positionals.len(), 2);
        assert!(labeled.is_empty());
        assert!(matches!(
            &positionals[0],
            Pattern::Tuple { positionals: inner, .. } if inner.len() == 2
        ));
        assert!(matches!(&positionals[1], Pattern::Name { name, .. } if name == "c"));
    }

    #[test]
    fn interior_rest_pattern_is_a_parse_error() {
        // `*rest` must be the list pattern's last element.
        let result = parse("let [*rest, last] = xs", 0);
        assert!(!result.errors.is_empty(), "expected a parse error for an interior rest pattern");
    }

    #[test]
    fn surface_nil_parses_as_a_plain_variable() {
        // ADR-0007: `nil` is no longer a keyword/literal — it lexes as an
        // ordinary identifier, which the compiler later rejects as undefined.
        let Statement::Expr { expr, .. } = only_statement("nil") else {
            panic!("expected an expression statement");
        };
        let Expr::Var { value, .. } = expr else {
            panic!("expected `nil` to parse as a variable reference, got {expr:?}");
        };
        assert_eq!(value, "nil");
    }

    #[test]
    fn coalesce_desugars_to_or_else_over_a_block() {
        // `a ?? b` ≡ `a.orElse { b }` (ADR-0007, values-and-absence §3.4).
        let Statement::Expr { expr, .. } = only_statement("a ?? b") else {
            panic!("expected an expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected a method call, got {expr:?}");
        };
        assert_eq!(call.method, "orElse");
        assert!(matches!(call.object, Expr::Var { .. }));
        assert_eq!(call.args.len(), 1);
        let Expr::Block(block) = positional_pack_expr(&call.args[0]) else {
            panic!("expected a block thunk argument");
        };
        assert!(block.params.fixed.is_empty());
        assert!(block.params.positional_rest.is_none());
        assert!(block.expr_body);
    }

    #[test]
    fn coalesce_is_right_associative() {
        // `a ?? b ?? c` ≡ `a ?? (b ?? c)`: the block thunk holds another
        // `orElse` send.
        let Statement::Expr { expr, .. } = only_statement("a ?? b ?? c") else {
            panic!("expected an expression statement");
        };
        let Expr::MethodCall(outer) = expr else {
            panic!("expected an outer method call");
        };
        assert_eq!(outer.method, "orElse");
        let Expr::Block(thunk) = positional_pack_expr(&outer.args[0]) else {
            panic!("expected a block thunk");
        };
        let Statement::Expr { expr: inner, .. } = &thunk.body[0] else {
            panic!("expected an expression in the thunk body");
        };
        let Expr::MethodCall(inner_call) = inner else {
            panic!("expected the thunk to hold a nested orElse send, got {inner:?}");
        };
        assert_eq!(inner_call.method, "orElse");
    }

    #[test]
    fn optional_property_desugars_to_map_over_a_getter() {
        // `opt?.foo` ≡ `opt.map { <recv> => <recv>.foo }` (values-and-absence §3.4).
        let Statement::Expr { expr, .. } = only_statement("opt?.foo") else {
            panic!("expected an expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected a map send, got {expr:?}");
        };
        assert_eq!(call.method, "map");
        let Expr::Block(block) = positional_pack_expr(&call.args[0]) else {
            panic!("expected a mapper block");
        };
        assert_eq!(block.params.fixed.len(), 1);
        let Statement::Expr { expr: body, .. } = &block.body[0] else {
            panic!("expected an expression body");
        };
        let Expr::GetProperty(get) = body else {
            panic!("expected a property access in the mapper, got {body:?}");
        };
        assert_eq!(get.property, "foo");
        // The mapper's receiver is the synthetic block parameter, not a source
        // variable, so it cannot collide with user code.
        let Expr::Var { value, .. } = &get.object else {
            panic!("expected the synthetic receiver variable");
        };
        assert_eq!(value, &block.params.fixed[0].name);
    }

    #[test]
    fn optional_call_desugars_to_map_over_a_send() {
        // `opt?.bar(baz)` ≡ `opt.map { <recv> => <recv>.bar(baz) }`.
        let Statement::Expr { expr, .. } = only_statement("opt?.bar(baz)") else {
            panic!("expected an expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected a map send");
        };
        assert_eq!(call.method, "map");
        let Expr::Block(block) = positional_pack_expr(&call.args[0]) else {
            panic!("expected a mapper block");
        };
        let Statement::Expr { expr: body, .. } = &block.body[0] else {
            panic!("expected an expression body");
        };
        let Expr::MethodCall(inner) = body else {
            panic!("expected an inner send, got {body:?}");
        };
        assert_eq!(inner.method, "bar");
        assert_eq!(inner.args.len(), 1);
    }

    #[test]
    fn optional_chain_left_associates() {
        // `a?.b?.c` ≡ `(a?.b)?.c`: the outer map's receiver is itself a map send.
        let Statement::Expr { expr, .. } = only_statement("a?.b?.c") else {
            panic!("expected an expression statement");
        };
        let Expr::MethodCall(outer) = expr else {
            panic!("expected an outer map send");
        };
        assert_eq!(outer.method, "map");
        let Expr::MethodCall(receiver) = &outer.object else {
            panic!("expected the receiver to be a nested map send, got {:?}", outer.object);
        };
        assert_eq!(receiver.method, "map");
    }

    #[test]
    fn power_associativity_and_precedence() {
        // `2 ** 3 ** 2` parses as `2 ** (3 ** 2)` (right-associative)
        let Statement::Expr { expr, .. } = only_statement("2 ** 3 ** 2") else {
            panic!()
        };
        let Expr::Binary(b1) = expr else { panic!() };
        assert!(matches!(b1.op, BinaryOp::Power));
        let Expr::Binary(ref b2) = b1.right else { panic!() };
        assert!(matches!(b2.op, BinaryOp::Power));

        // `-2 ** 2` parses as `-(2 ** 2)` (unary prefix `-` has lower precedence than `**`)
        let Statement::Expr { expr: e2, .. } = only_statement("-2 ** 2") else {
            panic!()
        };
        let Expr::Unary(u1) = e2 else { panic!() };
        assert!(matches!(u1.expr, Expr::Binary(_)));

        // `2 ** -2` parses as `2 ** (-2)`
        let Statement::Expr { expr: e3, .. } = only_statement("2 ** -2") else {
            panic!()
        };
        let Expr::Binary(b3) = e3 else { panic!() };
        assert!(matches!(b3.right, Expr::Unary(_)));
    }

    #[test]
    fn map_expansion_parses_into_reserved_entry() {
        let Statement::Expr { expr, .. } = only_statement("Map { **mapping, name: value }") else {
            panic!("expected an expression statement");
        };
        let Expr::MapLiteral(map) = expr else {
            panic!("expected a Map literal, got {expr:?}");
        };
        assert_eq!(map.entries.len(), 2);
        assert!(matches!(map.entries[0], MapLiteralEntry::Expansion { .. }));
        assert!(matches!(map.entries[1], MapLiteralEntry::Association { .. }));
    }

    #[test]
    fn explicit_map_heads_preserve_source_identity_and_type_arguments() {
        let Statement::Expr { expr, .. } = only_statement("Map<String, Int> { key: 1 }") else {
            panic!("expected an expression statement");
        };
        let Expr::MapLiteral(map) = expr else {
            panic!("expected a Map literal, got {expr:?}");
        };
        assert_eq!(map.head.root, "Map");
        assert!(map.head.members.is_empty());
        assert_eq!(map.head.range.start, 0);
        assert_eq!(map.type_arguments.as_ref().map(Vec::len), Some(2));

        let Statement::Expr { expr, .. } = only_statement("Map { key: 1 }") else {
            panic!("expected an expression statement");
        };
        let Expr::MapLiteral(map) = expr else {
            panic!("expected a Map literal, got {expr:?}");
        };
        assert_eq!(map.head.root, "Map");
        assert!(map.type_arguments.is_none());
    }

    #[test]
    fn pipe_closures_preserve_existing_block_ast_shape() {
        let Statement::Let(binding) = only_statement("const f = |x, y| x + y") else {
            panic!("expected binding");
        };
        let Expr::Block(block) = binding.value.expect("expected value") else {
            panic!("expected closure block");
        };
        assert_eq!(block.params.fixed.iter().map(|param| param.name.as_str()).collect::<Vec<_>>(), ["x", "y"]);
        assert!(block.params.positional_rest.is_none());
        assert!(block.expr_body);
        assert_eq!(block.body.len(), 1);

        let Statement::Let(binding) = only_statement("const f = || {\n  1\n}") else {
            panic!("expected binding");
        };
        let Expr::Block(block) = binding.value.expect("expected value") else {
            panic!("expected closure block");
        };
        assert!(block.params.fixed.is_empty());
        assert!(block.params.positional_rest.is_none());
        assert!(!block.expr_body);
    }

    #[test]
    fn closure_positional_rest_is_structured_and_terminal() {
        let Statement::Let(binding) = only_statement("const f = |head, *tail| tail") else {
            panic!("expected binding");
        };
        let Expr::Block(block) = binding.value.expect("expected closure") else {
            panic!("expected closure block");
        };
        assert_eq!(block.params.fixed.iter().map(|param| param.name.as_str()).collect::<Vec<_>>(), ["head"]);
        assert_eq!(block.params.positional_rest.as_ref().map(|param| param.name.as_str()), Some("tail"));

        for source in ["|**labels| labels", "|*rest, next| rest", "|*rest, *other| rest"] {
            assert!(!parse(source, 0).errors.is_empty(), "invalid closure rest accepted: {source}");
        }
    }

    #[test]
    fn bare_brace_trailing_closure_is_synthesized_only_for_member_sends() {
        let Statement::Expr { expr, .. } = only_statement("items.map { value }") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected method call");
        };
        assert!(matches!(&call.args[0], PackItem::Positional { expr: Expr::Block(_), .. }));

        assert!(!parse("items[0] { value }", 0).errors.is_empty());
        assert!(!parse("items::map { value }", 0).errors.is_empty());
        assert!(parse("items.map({ key: value })", 0).errors.is_empty());
    }

    #[test]
    fn bare_labelled_trailing_closure_can_follow_bare_closure() {
        let Statement::Expr { expr, .. } = only_statement("self.ifTrue { \"true\" } ifFalse: { \"false\" }") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected method call");
        };
        assert_eq!(call.method, "ifTrue");
        assert_eq!(call.args.iter().map(static_pack_label).collect::<Vec<_>>(), [None, Some("ifFalse")]);
        assert!(matches!(&call.args[0], PackItem::Positional { expr: Expr::Block(_), .. }));
        assert!(matches!(&call.args[1], PackItem::Labeled { value: Expr::Block(_), .. }));
    }

    #[test]
    fn trailing_closures_attach_as_ordinary_method_arguments() {
        let Statement::Expr { expr, .. } = only_statement("items.any where: |item| {\n  item.valid\n}") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected method call");
        };
        assert_eq!(call.method, "any");
        assert_eq!(call.args.len(), 1);
        assert_eq!(static_pack_label(&call.args[0]), Some("where"));
        assert!(matches!(&call.args[0], PackItem::Labeled { value: Expr::Block(_), .. }));

        let Statement::Expr { expr, .. } = only_statement("result.match\n  ok: |v| { v },\n  err: |e| { e }") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected method call");
        };
        assert_eq!(call.method, "match");
        assert_eq!(call.args.iter().map(static_pack_label).collect::<Vec<_>>(), [Some("ok"), Some("err")]);
    }

    #[test]
    fn labelled_trailing_closure_can_follow_bare_closure_on_newline() {
        let parsed = parse("const x = 5.ifTrue { \"a\" }\n  ifFalse: || { \"b\" }", 0);
        assert!(parsed.errors.is_empty(), "unexpected parse errors: {:?}", parsed.errors);
    }

    #[test]
    fn trailing_closure_chains_across_newlines_without_capturing_bitwise_or() {
        let Statement::Expr { expr, .. } = only_statement("numbers\n  .map |value| { value * 2 }\n  .filter |value| { value > 10 }") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(filter) = expr else {
            panic!("expected filter call");
        };
        assert_eq!(filter.method, "filter");
        assert!(matches!(filter.object, Expr::MethodCall(_)));

        // Under Option 1 (closure precedence), `(obj.flags)` must be parenthesized
        // to express bitwise OR immediately after a member send.
        let Statement::Expr { expr, .. } = only_statement("(obj.flags) | mask | other") else {
            panic!("expected expression statement");
        };
        let Expr::Binary(binary) = expr else {
            panic!("expected bitwise binary expression");
        };
        assert!(matches!(binary.op, BinaryOp::BitOr));
        assert!(matches!(binary.left, Expr::Binary(_)));

        // Non-member sends remain unaffected ordinary bitwise operations.
        let Statement::Expr { expr, .. } = only_statement("flags | mask | other") else {
            panic!("expected expression statement");
        };
        let Expr::Binary(binary) = expr else {
            panic!("expected bitwise binary expression");
        };
        assert!(matches!(binary.op, BinaryOp::BitOr));

        // Unparenthesized `obj.flags | mask | other` binds as a trailing closure to `obj.flags`.
        let Statement::Expr { expr, .. } = only_statement("obj.flags | mask | other") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected trailing closure call under closure precedence");
        };
        assert_eq!(call.method, "flags");
        assert_eq!(call.args.len(), 1);
    }

    #[test]
    fn trailing_closures_attach_to_parenthesized_and_generic_calls() {
        let Statement::Expr { expr, .. } = only_statement("UnfoldIter<Option<T>, T>(Option::Some(value)) |state| { state }") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected call expression");
        };
        assert_eq!(call.method, "call");
        assert_eq!(call.args.len(), 2);
        assert!(matches!(&call.args[1], PackItem::Positional { expr: Expr::Block(_), .. }));

        let Statement::Expr { expr, .. } = only_statement("unfold(0) |state| { state }") else {
            panic!("expected expression statement");
        };
        let Expr::UnqualifiedCall(call) = expr else {
            panic!("expected unqualified call expression");
        };
        assert_eq!(call.name, "unfold");
        assert_eq!(call.args.len(), 2);
        assert!(matches!(&call.args[1], PackItem::Positional { expr: Expr::Block(_), .. }));

        let Statement::Expr { expr, .. } = only_statement("make<Int>(1) { 2 }") else {
            panic!("expected expression statement");
        };
        let Expr::UnqualifiedCall(call) = expr else {
            panic!("expected generic unqualified call expression");
        };
        assert_eq!(call.name, "make");
        assert_eq!(call.args.len(), 2);
        assert!(matches!(&call.args[1], PackItem::Positional { expr: Expr::Block(_), .. }));

        // Generic type applications also accept trailing closures, desugaring to `.call(...)`.
        let Statement::Expr { expr, .. } = only_statement("Generator<Int, ()> |out| { out.yieldAll([1, 2, 3]) }") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected call expression");
        };
        assert!(matches!(call.object, Expr::TypeForm(_)));
        assert_eq!(call.method, "call");
        assert_eq!(call.args.len(), 1);
        assert!(matches!(&call.args[0], PackItem::Positional { expr: Expr::Block(_), .. }));

        let Statement::Expr { expr, .. } = only_statement("Generator<Int, ()> |out| out.yieldAll([1, 2, 3])") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected call expression");
        };
        assert!(matches!(call.object, Expr::TypeForm(_)));
        assert_eq!(call.method, "call");
        assert_eq!(call.args.len(), 1);
        assert!(matches!(&call.args[0], PackItem::Positional { expr: Expr::Block(_), .. }));

        // Generic record/map constructions retain precedence over bare `{ ... }` trailing closures.
        let Statement::Expr { expr, .. } = only_statement("Box<Int> { value: 1 }") else {
            panic!("expected expression statement");
        };
        assert!(matches!(expr, Expr::RecordConstruction(_)));

        let Statement::Expr { expr, .. } = only_statement("Map<String, Int> {}") else {
            panic!("expected expression statement");
        };
        assert!(matches!(expr, Expr::MapLiteral(_)));

        // Control-flow headers still disable trailing closures so `{ ... }` starts the branch body.
        let parsed = parse("if ready(x) { 1 }", 0);
        assert!(parsed.errors.is_empty(), "unexpected parse errors: {:?}", parsed.errors);
    }

    #[test]
    fn compact_angle_brackets_parse_nested_qualified_projections_without_spaces() {
        for source in [
            "class A<I>() is Cursor<<I as Iter>::Item>() where I |= Iter { next -> Option<<I as Iter>::Item> { None } }",
            "class B<I>() is Cursor<<<I as Iter>::Item as Iterate>::Item>() where I |= Iter, <I as Iter>::Item |= Iterate { next -> Option<<<I as Iter>::Item as Iterate>::Item> { None } }",
            "impl<I> Iter for B<I> where I |= Iter, <I as Iter>::Item |= Iterate { type Item = <<I as Iter>::Item as Iterate>::Item }",
            "fn f<I>() -> List<<I as Iterate>::Item> { List<<I as Iterate>::Item>() }",
            "fn g<I>() -> List<<<I as Iter>::Item as Iterate>::Item> { List<<<I as Iter>::Item as Iterate>::Item>() }",
            "fn h<I>(_ x: Int) -> Int { helper<<I as Iter>::Item>(x) }",
        ] {
            let parsed = parse(source, 0);
            assert!(parsed.errors.is_empty(), "unexpected parse errors for `{source}`: {:?}", parsed.errors);
        }

        // Ordinary shift + comparison remains unaffected even without spaces.
        let Statement::Expr { expr, .. } = only_statement("x<<y>z") else {
            panic!("expected expression statement");
        };
        let Expr::Binary(outer) = expr else {
            panic!("expected binary comparison");
        };
        assert!(matches!(outer.op, BinaryOp::GreaterThan));
        assert!(matches!(outer.left, Expr::Binary(ref inner) if matches!(inner.op, BinaryOp::ShiftLeft)));
    }

    #[test]
    fn expression_body_trailing_closures() {
        // Simple single-line positional expression trailing closure
        let Statement::Expr { expr, .. } = only_statement("items.map |x| x + 1") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "map");
        assert_eq!(call.args.len(), 1);
        let PackItem::Positional { expr: Expr::Block(block), .. } = &call.args[0] else {
            panic!("expected positional block");
        };
        assert!(block.expr_body);
        assert_eq!(block.params.fixed.len(), 1);
        assert_eq!(block.params.fixed[0].name, "x");

        // Single-line concise closure on member access
        let Statement::Expr { expr, .. } = only_statement("users.map |user| user.fullName") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "map");
        assert_eq!(call.args.len(), 1);

        // Single-line with comparison operator
        let Statement::Expr { expr, .. } = only_statement("users.filter |user| user.followers > 1_000_000") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "filter");
        let PackItem::Positional { expr: Expr::Block(block), .. } = &call.args[0] else {
            panic!("expected positional block");
        };
        assert!(block.expr_body);
        let [
            Statement::Expr {
                expr: Expr::Binary(binary), ..
            },
        ] = block.body.as_slice()
        else {
            panic!("expected binary expression in block body");
        };
        assert!(matches!(binary.op, BinaryOp::GreaterThan));

        // Single-line labeled trailing expr closure
        let Statement::Expr { expr, .. } = only_statement("users.group by: |user| user.role") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "group");
        assert_eq!(call.args.len(), 1);
        assert_eq!(static_pack_label(&call.args[0]), Some("by"));
        assert!(matches!(&call.args[0], PackItem::Labeled { value: Expr::Block(b), .. } if b.expr_body));

        // Single-line call with receiver args + labeled trailing expr closure
        let Statement::Expr { expr, .. } = only_statement("items.fold(0) using: |x, y| x + y") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "fold");
        assert_eq!(call.args.len(), 2);
        assert!(matches!(&call.args[0], PackItem::Positional { expr: Expr::Int { .. }, .. }));
        assert_eq!(static_pack_label(&call.args[1]), Some("using"));
        let PackItem::Labeled { value: Expr::Block(block), .. } = &call.args[1] else {
            panic!("expected labeled block");
        };
        assert!(block.expr_body);
        assert_eq!(block.params.fixed.len(), 2);

        // Single-line trailing closure with inner parenthesized closure
        let Statement::Expr { expr, .. } = only_statement("groups.map |group| group.members.filter(|m| m.active)") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "map");

        // Single-line nested closure guard: inside expr body, trailing closures are disabled,
        // so `|` parses as Bitwise OR.
        let Statement::Expr { expr, .. } = only_statement("a.map |x| x.b | y") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "map");
        let PackItem::Positional { expr: Expr::Block(block), .. } = &call.args[0] else {
            panic!("expected positional block");
        };
        assert!(block.expr_body);
        let [
            Statement::Expr {
                expr: Expr::Binary(binary), ..
            },
        ] = block.body.as_slice()
        else {
            panic!("expected binary BitOr expression in block body");
        };
        assert!(matches!(binary.op, BinaryOp::BitOr));

        // Critical newline chaining guard: `.h` attaches to outer chain, NOT closure body
        let Statement::Expr { expr, .. } = only_statement("a.f |x| x.g\n  .h |y| y") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(h_call) = expr else { panic!("expected outer h call") };
        assert_eq!(h_call.method, "h");
        let Expr::MethodCall(f_call) = h_call.object else {
            panic!("expected f call as object of h call");
        };
        assert_eq!(f_call.method, "f");
        assert_eq!(f_call.args.len(), 1);

        // Labeled continuation across newline
        let Statement::Expr { expr, .. } = only_statement("a.f |x| x\n  label: |y| y") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else { panic!("expected method call") };
        assert_eq!(call.method, "f");
        assert_eq!(call.args.len(), 2);
        assert_eq!(static_pack_label(&call.args[1]), Some("label"));

        // Semicolon terminates expression body and statement
        let parsed = parse("users.map |u| u.name; other", 0);
        assert!(parsed.errors.is_empty(), "unexpected errors: {:?}", parsed.errors);
        assert_eq!(parsed.program.statements.len(), 2);
        assert!(matches!(parsed.program.statements[0], Statement::Expr { expr: Expr::MethodCall(_), .. }));
        assert!(matches!(parsed.program.statements[1], Statement::Expr { expr: Expr::Var { .. }, .. }));
    }

    #[test]
    fn tuple_entries_share_one_pack_aware_parser_in_every_position() {
        let Statement::Expr { expr, .. } = only_statement("(1, *xs, ***pack, label: 2, **tail)") else {
            panic!("expected tuple expression")
        };
        let Expr::TupleLiteral(tuple) = expr else { panic!("expected tuple literal") };
        assert!(matches!(
            tuple.entries.as_slice(),
            [
                TupleLiteralEntry::Positional { .. },
                TupleLiteralEntry::Expand {
                    mode: ExpansionMode::Positional,
                    ..
                },
                TupleLiteralEntry::Expand {
                    mode: ExpansionMode::Complete,
                    ..
                },
                TupleLiteralEntry::Labeled { .. },
                TupleLiteralEntry::Expand {
                    mode: ExpansionMode::Labeled,
                    ..
                },
            ]
        ));

        let Statement::Expr { expr, .. } = only_statement("(***first, x, ***second, label: y)") else {
            panic!("expected tuple expression")
        };
        let Expr::TupleLiteral(tuple) = expr else { panic!("expected tuple literal") };
        assert_eq!(tuple.entries.len(), 4, "*** must not start the labeled phase");
    }

    #[test]
    fn tuple_pack_entries_accept_trailing_commas_without_consuming_the_closer_twice() {
        for source in ["(*xs,)", "(**labels,)", "(tag: 1,)"] {
            let result = parse(source, 0);
            assert!(result.errors.is_empty(), "{source} must parse: {:?}", result.errors);
        }
    }

    #[test]
    fn pure_tuple_expansions_are_tuples_with_or_without_trailing_commas() {
        for (source, mode) in [
            ("(*args)", ExpansionMode::Positional),
            ("(*args,)", ExpansionMode::Positional),
            ("(**args)", ExpansionMode::Labeled),
            ("(**args,)", ExpansionMode::Labeled),
            ("(***args)", ExpansionMode::Complete),
            ("(***args,)", ExpansionMode::Complete),
        ] {
            let Statement::Expr {
                expr: Expr::TupleLiteral(tuple),
                ..
            } = only_statement(source)
            else {
                panic!("{source} must produce a Tuple literal");
            };
            assert!(matches!(
                tuple.entries.as_slice(),
                [TupleLiteralEntry::Expand { mode: actual, .. }] if *actual == mode
            ));
        }

        let Statement::Expr { expr, .. } = only_statement("(value)") else {
            panic!("expected grouped expression");
        };
        assert!(matches!(expr, Expr::Var { value, .. } if value == "value"));

        let Statement::Expr {
            expr: Expr::TupleLiteral(tuple),
            ..
        } = only_statement("(value,)")
        else {
            panic!("expected singleton Tuple literal");
        };
        assert!(matches!(
            tuple.entries.as_slice(),
            [TupleLiteralEntry::Positional {
                expr: Expr::Var { value, .. }, ..
            }] if value == "value"
        ));
    }

    #[test]
    fn tuple_pack_source_phase_rejects_positionals_after_labels() {
        for source in ["(label: 1, 2)", "(**labels, *xs)", "(label: 1, ***pack)"] {
            let result = parse(source, 0);
            assert!(!result.errors.is_empty(), "{source} must be rejected after labeled phase begins");
        }
    }

    #[test]
    fn declaration_labels_and_subscript_rest_are_rejected() {
        assert!(!parse("class C { f(x first: Int, x second: Int) -> Unit {} }", 0).errors.is_empty());
        for source in [
            "class C { [*indices: Int] -> Int {} }",
            "class C { [**labels: Dynamic] -> Int {} }",
            "class C { [***pack: Dynamic] -> Int {} }",
        ] {
            assert!(!parse(source, 0).errors.is_empty(), "{source} must reject subscript rest");
        }
    }

    #[test]
    fn trailing_closure_ranges_and_mixed_labels_match_parenthesized_calls() {
        let source = "predicate\n  .ifTrue || { 1 }\n  ifFalse: || { 2 }";
        let Statement::Expr { expr, .. } = only_statement(source) else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected method call");
        };
        assert_eq!(call.method, "ifTrue");
        assert_eq!(call.args.iter().map(static_pack_label).collect::<Vec<_>>(), [None, Some("ifFalse")]);
        assert_eq!(pack_item_range(&call.args[1]).start, source.find("ifFalse").unwrap());
        assert_eq!(call.range.end, source.len());

        let Statement::Expr { expr, .. } = only_statement("items.map(|x| x + 1)") else {
            panic!("expected expression statement");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected method call");
        };
        assert_eq!(call.method, "map");
        assert!(matches!(positional_pack_expr(&call.args[0]), Expr::Block(block) if block.expr_body));

        let Statement::Return(return_statement) = only_statement("return || { 1 }.on(Error) |e| { e }") else {
            panic!("expected return statement");
        };
        let Some(expr) = return_statement.value else {
            panic!("expected return value");
        };
        let Expr::MethodCall(call) = expr else {
            panic!("expected method call");
        };
        assert_eq!(call.method, "on");
        assert_eq!(call.args.len(), 2);
        assert!(matches!(positional_pack_expr(&call.args[1]), Expr::Block(_)));
    }

    #[test]
    fn lang006_declaration_modifiers_and_ast_storage() {
        let source = r#"
native class NativeClass is Object {
    private foo() -> Unit {}
    protected bar() -> Unit {}
    module baz() -> Unit {}
    package qux() -> Unit {}
    internal quux() -> Unit {}
    native corge() -> Int
    private native grault() -> Int
    module native garply() -> Int
    package native waldo() -> Int
    internal native fred() -> Int
    foreign plugh() -> Int
    private _field: Int = 42
    internal _immutable_field: Int = 100
}
native data NativeEnum {
    A
    B
}
"#;
        let program = parse_source(source, 0).expect("valid modifier declarations must parse");
        assert_eq!(program.statements.len(), 2);
        let Statement::Class(cls) = &program.statements[0] else {
            panic!("expected class statement");
        };
        assert_eq!(cls.implementation, ImplementationKind::Native);
        assert!(cls.implementation_range.is_some());

        // Check members
        assert_eq!(cls.members[0].visibility(), Visibility::Private);
        assert_eq!(cls.members[0].implementation(), ImplementationKind::Telos);

        assert_eq!(cls.members[1].visibility(), Visibility::Protected);
        assert_eq!(cls.members[1].implementation(), ImplementationKind::Telos);

        assert_eq!(cls.members[2].visibility(), Visibility::Module);
        assert_eq!(cls.members[2].implementation(), ImplementationKind::Telos);

        assert_eq!(cls.members[3].visibility(), Visibility::Package);
        assert_eq!(cls.members[3].implementation(), ImplementationKind::Telos);

        assert_eq!(cls.members[4].visibility(), Visibility::Internal);
        assert_eq!(cls.members[4].implementation(), ImplementationKind::Telos);

        assert_eq!(cls.members[5].visibility(), Visibility::Public);
        assert_eq!(cls.members[5].implementation(), ImplementationKind::Native);

        assert_eq!(cls.members[6].visibility(), Visibility::Private);
        assert_eq!(cls.members[6].implementation(), ImplementationKind::Native);

        assert_eq!(cls.members[7].visibility(), Visibility::Module);
        assert_eq!(cls.members[7].implementation(), ImplementationKind::Native);

        assert_eq!(cls.members[8].visibility(), Visibility::Package);
        assert_eq!(cls.members[8].implementation(), ImplementationKind::Native);

        assert_eq!(cls.members[9].visibility(), Visibility::Internal);
        assert_eq!(cls.members[9].implementation(), ImplementationKind::Native);

        assert_eq!(cls.members[10].visibility(), Visibility::Public);
        assert_eq!(cls.members[10].implementation(), ImplementationKind::Foreign);

        assert_eq!(cls.members[11].visibility(), Visibility::Private);
        assert_eq!(cls.members[12].visibility(), Visibility::Internal);

        let Statement::Data(enm) = &program.statements[1] else {
            panic!("expected data statement");
        };
        assert_eq!(enm.implementation, ImplementationKind::Native);
        assert!(enm.implementation_range.is_some());
    }

    #[test]
    fn lang006_visibility_modifier_is_stored_on_subscript_members() {
        let program =
            parse_source("class SecretList {\n  private [_ index: Int] -> Int { return index }\n}\n", 0).expect("explicit subscript visibility must parse");
        let Statement::Class(class) = &program.statements[0] else {
            panic!("expected class statement");
        };
        assert_eq!(class.members.len(), 1);
        assert_eq!(class.members[0].visibility(), Visibility::Private);
        assert!(matches!(class.members[0], ClassMember::Index(_)));
    }

    #[test]
    fn lang006_modifier_negative_diagnostics() {
        // Noncanonical modifier order
        let res = parse("class C { native internal foo() -> Int }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("modifier.order"),
                _ => false,
            }),
            "expected modifier.order error, got {:?}",
            res.errors
        );

        // Multiple visibility modifiers
        let res = parse("class C { private protected foo() -> Unit {} }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("modifier.duplicate_visibility"),
                _ => false,
            }),
            "expected modifier.duplicate_visibility error, got {:?}",
            res.errors
        );

        // Multiple implementation modifiers
        let res = parse("class C { native foreign foo() -> Int }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("modifier.duplicate_implementation"),
                _ => false,
            }),
            "expected modifier.duplicate_implementation error, got {:?}",
            res.errors
        );

        // Native body forbidden
        let res = parse("class C { native foo() -> Int { return 1 } }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("native.body_forbidden"),
                _ => false,
            }),
            "expected native.body_forbidden error, got {:?}",
            res.errors
        );

        // Foreign body forbidden
        let res = parse("class C { foreign foo() -> Int { return 1 } }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("foreign.body_forbidden"),
                _ => false,
            }),
            "expected foreign.body_forbidden error, got {:?}",
            res.errors
        );

        // Foreign class rejected
        let res = parse("foreign class C {}", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("foreign.illegal_target"),
                _ => false,
            }),
            "expected foreign.illegal_target error, got {:?}",
            res.errors
        );

        // Top-level visibility rejected
        let res = parse("internal class C {}", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("modifier.illegal_target"),
                _ => false,
            }),
            "expected modifier.illegal_target error, got {:?}",
            res.errors
        );

        // Field native rejected
        let res = parse("class C { native _x = 1 }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("native.illegal_target"),
                _ => false,
            }),
            "expected native.illegal_target error, got {:?}",
            res.errors
        );

        // Trait unsupported module/package visibility
        let res = parse("trait T { module foo() -> Int }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("visibility.trait_unsupported"),
                _ => false,
            }),
            "expected visibility.trait_unsupported error, got {:?}",
            res.errors
        );

        // Trait native rejected
        let res = parse("trait T { native foo() -> Int }", 0);
        assert!(
            res.errors.iter().any(|e| match &e.kind {
                SyntaxErrorKind::Message(msg) => msg.contains("native.illegal_target"),
                _ => false,
            }),
            "expected native.illegal_target error, got {:?}",
            res.errors
        );
    }

    #[test]
    fn interpolation_format_spec_splitting_and_validation() {
        assert_eq!(
            split_interpolation_format_spec(r#"User(id: 1, name: "Ada")"#),
            (r#"User(id: 1, name: "Ada")"#, None)
        );
        assert_eq!(split_interpolation_format_spec("{a: 1}"), ("{a: 1}", None));
        assert_eq!(split_interpolation_format_spec("Option::None"), ("Option::None", None));
        assert_eq!(split_interpolation_format_spec("ColorMode::Auto:?"), ("ColorMode::Auto", Some(("?", 16))));
        assert_eq!(split_interpolation_format_spec("pi:.2"), ("pi", Some((".2", 3))));
        assert_eq!(split_interpolation_format_spec("id:#06x"), ("id", Some(("#06x", 3))));

        for valid in ["?", "#?", ".2", "#06x", "X", "b", "o", "e", "E", ">10", "<10", "^4", "0>4", "+05", "-.3e", ""] {
            assert!(is_valid_interpolation_format_spec(valid), "expected valid spec: {valid:?}");
        }
        for invalid in ["z", "#.2", "#e", "010x!", "a b"] {
            assert!(!is_valid_interpolation_format_spec(invalid), "expected invalid spec: {invalid:?}");
        }
    }

    #[test]
    fn trailing_semicolon_emits_unit_tail_only_after_expr() {
        let parsed = parse("fn f() -> Unit { 1 + 2; }", 0);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let Statement::Function(func) = &parsed.program.statements[0] else {
            panic!("expected function");
        };
        let MemberBody::Block(stmts) = func.behavior.body() else {
            panic!("expected block body");
        };
        assert_eq!(stmts.len(), 2);
        assert!(matches!(stmts[0], Statement::Expr { .. }));
        assert!(matches!(stmts[1], Statement::Semicolon { .. }));

        // `{ return 1; }` keeps its return without a trailing Semicolon marker.
        let parsed = parse("fn g() -> Int { return 1; }", 0);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let Statement::Function(func) = &parsed.program.statements[0] else {
            panic!("expected function");
        };
        let MemberBody::Block(stmts) = func.behavior.body() else {
            panic!("expected block body");
        };
        assert_eq!(stmts.len(), 1);
        assert!(matches!(stmts[0], Statement::Return(_)));

        // `;` before a newline followed by another statement is just a separator.
        let parsed = parse("fn h() -> Int {\n  1;\n  2\n}", 0);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let Statement::Function(func) = &parsed.program.statements[0] else {
            panic!("expected function");
        };
        let MemberBody::Block(stmts) = func.behavior.body() else {
            panic!("expected block body");
        };
        assert_eq!(stmts.len(), 2);
        assert!(matches!(stmts[0], Statement::Expr { .. }));
        assert!(matches!(stmts[1], Statement::Expr { .. }));
    }
}
