//! Parse and lex diagnostics for the Telos front end.
//!
//! The parser ([`crate::parse_source`]) lowers a lexer-level
//! [`crate::token::LexicalError`] and its own grammar mismatches into a single
//! [`SyntaxError`] — a [`SyntaxErrorKind`] paired with the source byte
//! [`Range`] it covers. The range feeds the CLI's span-aware renderer
//! (`telos-core`'s `diagnostics::print_parse`), while [`SyntaxError`]'s
//! [`Display`] produces a compact, source-free one-liner for contexts that only
//! have the error value (for example anyhow's top-level `Error: {}`
//! formatting).
//!
//! Implements fix F9: [`SyntaxError`]'s [`Display`] renders a real spanned
//! diagnostic instead of panicking, so a parse error prints cleanly and the CLI
//! exits non-zero rather than aborting.

use std::fmt::{Display, Formatter};
use std::ops::Range;
use thiserror::Error;

/// A syntax error together with the source byte range it covers.
///
/// Produced by [`crate::parse_source`] from either a grammar-level parse error
/// or a lexer-level [`crate::token::LexicalError`]. The [`kind`](Self::kind)
/// carries the human-readable message (its `#[error(..)]` text) and
/// [`range`](Self::range) locates it in the original source so a caller can
/// render a spanned diagnostic.
#[derive(Debug, Error, Eq, PartialEq, Clone)]
pub struct SyntaxError {
    /// The specific category of syntax error and its display message.
    pub kind: SyntaxErrorKind,
    /// Half-open byte range `start..end` into the source that the error spans.
    ///
    /// A zero-width range (`start == end`) denotes a point location, such as
    /// end-of-file for [`SyntaxErrorKind::UnrecognizedEof`].
    pub range: Range<usize>,
}

impl Display for SyntaxError {
    /// Formats the error as `"<message> (at bytes <start>..<end>)"`.
    ///
    /// Renders the underlying [`SyntaxErrorKind`] message followed by the byte
    /// range, so the diagnostic still carries a span when printed without the
    /// surrounding source (e.g. anyhow's top-level `Error: {}`). Span-aware
    /// callers should prefer rendering [`kind`](Self::kind) against the source
    /// via `telos-core`'s `diagnostics::print_parse`.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (at bytes {}..{})", self.kind, self.range.start, self.range.end)
    }
}

/// Formats a set of expected tokens into a human-readable phrase.
///
/// Returns `"Expected <t>"` for a single token and
/// `"Expected one of <t1>, <t2>, …"` for several. Used by the `#[error(..)]`
/// messages of [`SyntaxErrorKind::UnrecognizedToken`] and
/// [`SyntaxErrorKind::UnrecognizedEof`].
pub fn format_expected(expected: &[String]) -> String {
    if expected.len() == 1 {
        format!("Expected {}", expected[0])
    } else {
        let mut s = String::from("Expected one of ");
        for (i, e) in expected.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
            }
            s.push_str(e);
        }
        s
    }
}

/// Structured declaration-time failures for method rest parameters.
///
/// Keeping these distinct from [`SyntaxErrorKind::Message`] gives tools a
/// stable category while preserving the existing human-facing wording.
#[derive(Debug, Clone, Copy, Error, Eq, PartialEq)]
pub enum RestParameterErrorKind {
    #[error("no parameter may follow **rest or ***rest")]
    AfterTerminal,
    #[error("*rest must precede labeled parameters")]
    PositionalAfterLabeled,
    #[error("at most one *rest parameter is allowed")]
    DuplicatePositional,
    #[error("at most one **rest parameter is allowed")]
    DuplicateLabeled,
    #[error("***rest cannot coexist with *rest or **rest")]
    CompleteConflict,
    #[error("positional parameters must precede labeled parameters and *rest")]
    PositionalAfterLabeledOrRest,
    #[error("rest parameters are not supported in subscript declarations")]
    UnsupportedInSubscript,
}

impl RestParameterErrorKind {
    /// Stable diagnostic code for tooling and golden diagnostics.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::AfterTerminal => "syntax.rest.after_terminal",
            Self::PositionalAfterLabeled => "syntax.rest.positional_after_labeled",
            Self::DuplicatePositional => "syntax.rest.duplicate_positional",
            Self::DuplicateLabeled => "syntax.rest.duplicate_labeled",
            Self::CompleteConflict => "syntax.rest.complete_conflict",
            Self::PositionalAfterLabeledOrRest => "syntax.rest.positional_after_rest_or_label",
            Self::UnsupportedInSubscript => "syntax.rest.unsupported_subscript",
        }
    }
}

/// The category of a [`SyntaxError`], carrying its display message.
///
/// Each variant's `#[error(..)]` attribute supplies the message rendered by
/// [`SyntaxError`]'s [`Display`]. Variants fall into three groups: grammar
/// mismatches ([`ExtraToken`](Self::ExtraToken),
/// [`UnrecognizedToken`](Self::UnrecognizedToken),
/// [`UnrecognizedEof`](Self::UnrecognizedEof)), lexer failures
/// ([`InvalidToken`](Self::InvalidToken),
/// [`InvalidInteger`](Self::InvalidInteger), the `Unterminated*` variants), and
/// semantic checks the compiler raises after parsing
/// ([`ReturnOutsideFunction`](Self::ReturnOutsideFunction),
/// [`SelfOutsideClass`](Self::SelfOutsideClass), and friends).
#[derive(Debug, Clone, Error, Eq, PartialEq)]
pub enum SyntaxErrorKind {
    /// Input remained after a complete program was parsed.
    #[error("Extraneous input: {token:?}")]
    ExtraToken {
        /// The unexpected trailing token's source text.
        token: String,
    },

    /// The lexer could not form a valid token at this position.
    #[error("Invalid token")]
    InvalidToken,

    /// A class initializer (`init`) attempted to return a value.
    #[error(r#"init() should not return a value"#)]
    ReturnInInitializer,

    /// A `return` statement appeared outside of any function or method body.
    #[error(r#""return" used outside function"#)]
    ReturnOutsideFunction,

    /// `super` was used outside of a class body.
    #[error(r#""super" used outside class"#)]
    SuperOutsideClass,

    /// `super` was used in a class that has no superclass.
    #[error(r#""super" used in class without a superclass"#)]
    SuperWithoutSuperclass,

    /// `self` was used outside of a class body.
    #[error(r#""self" used outside class"#)]
    SelfOutsideClass,

    /// A token appeared where no grammar rule could accept it.
    #[error("Unexpected input: {token:?}")]
    UnexpectedInput {
        /// The offending token's source text.
        token: String,
    },

    /// Input ended while the parser still expected more tokens.
    #[error("Unexpected end of file. {}", format_expected(expected))]
    UnrecognizedEof {
        /// The tokens that would have been accepted at end-of-file.
        expected: Vec<String>,
    },

    /// A token was found where a different set of tokens was expected.
    #[error("{}", format_expected(expected))]
    UnrecognizedToken {
        /// The offending token's source text.
        token: String,
        /// The tokens that would have been accepted in its place.
        expected: Vec<String>,
    },

    /// A numeric literal was malformed.
    #[error("numeric.literal")]
    NumericLiteral,

    /// An integer literal could not be parsed.
    #[error("Invalid integer")]
    InvalidInteger,

    /// A floating-point literal could not be parsed.
    #[error("Invalid integer")]
    InvalidFloat,

    /// A string literal was not closed before end-of-input.
    #[error("Unterminated string")]
    UnterminatedString,

    /// A character literal was not closed before end-of-input.
    #[error("Unterminated character literal")]
    UnterminatedCharacterLiteral,

    /// A character literal did not contain exactly one decoded Unicode scalar.
    #[error("Character literal must contain exactly one Unicode scalar")]
    InvalidCharacterLiteral,

    /// A character literal contained a malformed or unsupported escape.
    #[error("Invalid character escape")]
    InvalidCharacterEscape,

    /// A raw physical newline occurred inside a character literal.
    #[error("Raw newline is not allowed in a character literal")]
    RawNewlineInCharacterLiteral,

    /// A block comment was not closed before end-of-input.
    #[error("Unterminated comment")]
    UnterminatedComment,

    /// An invalid escape sequence was encountered in a string literal.
    #[error("Invalid string escape")]
    InvalidStringEscape,

    /// An interpolation `\(` was not closed before end-of-input.
    #[error("Unterminated string interpolation")]
    UnterminatedInterpolation,

    /// String interpolation contains no expression.
    #[error("String interpolation requires an expression")]
    EmptyInterpolation,

    /// String interpolation contains an invalid format specifier.
    #[error("invalid format specifier '{spec}' in string interpolation")]
    InvalidFormatSpec { spec: String },

    /// A unescaped physical newline occurred inside a double-quoted string.
    #[error("Raw newline is not allowed in a string literal")]
    RawNewlineInString,

    /// A multiline string literal was not closed before end-of-input.
    #[error("Unterminated multiline string")]
    UnterminatedMultilineString,

    /// A multiline string opening delimiter was not followed by a newline.
    #[error("Multiline string opening delimiter must be followed by a newline")]
    InvalidMultilineStringOpening,

    /// A multiline string line is indented less than the closing delimiter.
    #[error("Multiline string line is indented less than the closing delimiter")]
    InvalidMultilineStringIndentation,

    /// An invalid multiline string line ending was encountered.
    #[error("Invalid multiline string line ending")]
    InvalidMultilineStringLineEnding,

    /// An invalid structural rest-parameter declaration.
    #[error("{0}")]
    RestParameter(RestParameterErrorKind),

    /// The retired `@variant` marker appeared in a class body.
    #[error("`@variant` is retired for class declarations; declare cases inside a `data` declaration")]
    ClassVariantMarkerRetired,

    /// Rest parameters are unsupported in variant payloads.
    #[error("rest parameters are not supported in variant payloads")]
    VariantRestParameterUnsupported,

    /// Behavior or methods declared inside an enum declaration are unsupported.
    #[error("enum declarations may only contain variants; behavior must be declared in an `impl` block")]
    EnumBehaviorUnsupported,

    /// The legacy `@variant` marker is not part of `data` case syntax.
    #[error("`@variant` is not supported in `data` declarations; declare the case directly")]
    DataVariantMarkerRetired,

    /// An algebraic declaration body cannot mix product components and sum cases.
    #[error("data.mixed_body: algebraic declaration body cannot mix product components and sum cases")]
    MixedAlgebraicBody,

    /// The legacy `type data` declaration spelling, with the byte range to
    /// remove to recover the equivalent ordinary `data` declaration.
    #[error("`type data` is retired; delete the `type ` prefix and declare ordinary `data`")]
    RetiredTypeData {
        /// Source range covering the `type` token and following whitespace.
        fix_range: Range<usize>,
    },

    /// The retired strict type-test spelling `x is! T` (type-tests.md §3.5,
    /// §35.12). `is!` is not a semantic type-test operator; exact runtime
    /// class identity is written `x.class === C`.
    #[error("`is!` is not a type-test operator; use `value.class === C` for exact runtime class identity, or `is` for semantic type membership")]
    LegacyStrictTypeTest,

    /// A chained type test such as `a is B is C` (type-tests.md §3.3, §35.13).
    #[error("type tests do not chain: `is` yields a `Bool`; parenthesize or combine tests with `and`/`or`")]
    ChainedTypeTest,

    /// A floating-point literal or range endpoint in a pattern (`MC-LIT-06`).
    #[error("float literals are not supported in patterns; bind a name and compare in an `if` guard")]
    PatternFloatLiteralUnsupported,

    /// An interpolated string literal in a pattern (`literals-and-ranges.md` §1).
    #[error("interpolated strings are not supported in patterns; bind a name and compare in an `if` guard")]
    PatternInterpolatedString,

    /// A range pattern whose endpoints belong to incompatible discrete domains.
    #[error("range pattern endpoints must share the same discrete domain (`Int` or `Char`)")]
    PatternRangeDomainMismatch,

    /// A chained type test inside a pattern (`x is A is B`; use `(x is A) is B`).
    #[error("type-test patterns do not chain directly; parenthesize as `(P is A) is B`")]
    PatternChainedTypeTest,

    /// A negated type test inside a pattern (`is not T` / `P is not T`).
    #[error("negated type tests (`is not T`) are not allowed in patterns; use `match` or `if x is not T`")]
    PatternNegatedTypeTest,

    /// An unparenthesized union type following a type-test pattern before `|`.
    #[error("parenthesize union type targets in type-test patterns: write `is (A | B)` or `is A | is B`")]
    PatternTypeUnionParens,

    /// A chained `matches` / `not matches` expression.
    #[error("`matches` does not chain with `matches`, `is`, or comparison operators; parenthesize or combine with `and`/`or`")]
    MatchesChained,

    /// `matches not P` instead of `not matches P`.
    #[error("write `x not matches P` instead of `x matches not P`")]
    MatchesNegationOrder,

    /// A derivation requested more than once in one `deriving` clause
    /// (ATTR-DERIVATION-SET: the clause is an unordered duplicate-free set).
    #[error("attr.deriving.duplicate: `{name}` is requested more than once in this `deriving` clause")]
    DuplicateDerivation {
        /// The duplicated derivation path as written.
        name: String,
    },

    /// An unparenthesized multi-derivation list such as `deriving Eq, Hash`.
    #[error("attr.deriving.unparenthesized-list: two or more derivations use the parenthesized form `deriving (A, B)`")]
    UnparenthesizedDerivationList,

    /// More than one `deriving` clause on one declaration.
    #[error("attr.deriving.repeated-clause: a declaration has at most one `deriving` clause; merge the requests into one `deriving (...)` list")]
    RepeatedDerivingClause,

    /// A `deriving` entry naming no compiler derivation (only `Init`, `Enum`,
    /// `Eq` and `Hash` are derivable).
    #[error("attr.deriving.unknown: `{name}` is not a compiler derivation; derivable names are `Init`, `Enum`, `Eq` and `Hash`")]
    UnknownDerivation {
        /// The requested derivation's leaf name.
        name: String,
    },

    /// A known derivation requested on a declaration it cannot apply to.
    #[error("attr.deriving.inapplicable: cannot derive `{name}` here: {reason}")]
    DerivationInapplicable {
        /// The requested derivation's leaf name.
        name: String,
        /// Why the request is rejected.
        reason: String,
    },

    /// An attribute prefix written before a data-product expansion
    /// (`@bits(3) *Base`); attributes attach only to declared components.
    #[error("attr.component.expansion-target: attributes attach to declared data components, not to `*`/`**`/`***` expansions")]
    AttributeOnExpansion,

    /// A labeled or expanded argument passed to a compiler-builtin attribute
    /// whose contract is positional-only.
    #[error("attr.builtin.positional-only: `@{name}` accepts positional arguments only")]
    BuiltinAttributePositionalOnly {
        /// The builtin attribute name.
        name: String,
    },

    /// A syntax error with no more specific classification.
    #[error("Unknown error")]
    Unknown,

    /// A pre-formatted, free-form diagnostic message.
    #[error("{0}")]
    Message(String),
}

impl SyntaxErrorKind {
    /// Returns the stable diagnostic code for this error category.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::ExtraToken { .. } => "syntax.extra_token",
            Self::InvalidToken => "syntax.invalid_token",
            Self::ReturnInInitializer => "syntax.block.return_in_initializer",
            Self::ReturnOutsideFunction => "syntax.block.return_outside_function",
            Self::SuperOutsideClass => "syntax.class.super_outside_class",
            Self::SuperWithoutSuperclass => "syntax.class.super_without_superclass",
            Self::SelfOutsideClass => "syntax.class.self_outside_class",
            Self::UnexpectedInput { .. } => "syntax.unexpected_input",
            Self::UnrecognizedEof { .. } => "syntax.unrecognized_eof",
            Self::UnrecognizedToken { .. } => "syntax.unrecognized_token",
            Self::NumericLiteral => "syntax.numeric_literal",
            Self::InvalidInteger => "number.invalid_integer",
            Self::InvalidFloat => "number.invalid_float",
            Self::UnterminatedString => "string.unterminated",
            Self::UnterminatedCharacterLiteral => "character.unterminated",
            Self::InvalidCharacterLiteral => "character.invalid_literal",
            Self::InvalidCharacterEscape => "character.invalid_escape",
            Self::RawNewlineInCharacterLiteral => "character.raw_newline",
            Self::UnterminatedComment => "comment.unterminated",
            Self::InvalidStringEscape => "string.invalid_escape",
            Self::UnterminatedInterpolation => "string.interpolation.unterminated",
            Self::EmptyInterpolation => "string.interpolation.empty",
            Self::InvalidFormatSpec { .. } => "syntax.invalid_format_spec",
            Self::RawNewlineInString => "string.raw_newline",
            Self::UnterminatedMultilineString => "string.multiline.unterminated",
            Self::InvalidMultilineStringOpening => "string.multiline.opening_newline",
            Self::InvalidMultilineStringIndentation => "string.multiline.indentation",
            Self::InvalidMultilineStringLineEnding => "string.multiline.invalid_line_ending",
            Self::RestParameter(kind) => kind.code(),
            Self::ClassVariantMarkerRetired => "syntax.class.variant_marker_retired",
            Self::VariantRestParameterUnsupported => "syntax.enum.variant_rest_unsupported",
            Self::EnumBehaviorUnsupported => "syntax.enum.behavior_unsupported",
            Self::DataVariantMarkerRetired => "syntax.data.variant_marker_retired",
            Self::MixedAlgebraicBody => "syntax.algebraic.mixed_body",
            Self::RetiredTypeData { .. } => "data.retired-type-data",
            Self::LegacyStrictTypeTest => "type-test.legacy-is-bang",
            Self::ChainedTypeTest => "type-test.chained",
            Self::PatternFloatLiteralUnsupported => "pattern.float-literal-unsupported",
            Self::PatternInterpolatedString => "pattern.interpolated-string",
            Self::PatternRangeDomainMismatch => "pattern.range-domain-mismatch",
            Self::PatternChainedTypeTest => "pattern.chained-type-test",
            Self::PatternNegatedTypeTest => "pattern.negated-type-test",
            Self::PatternTypeUnionParens => "pattern.type-union-parens",
            Self::MatchesChained => "matches.chained",
            Self::MatchesNegationOrder => "matches.negation-order",
            Self::DuplicateDerivation { .. } => "attr.deriving.duplicate",
            Self::UnparenthesizedDerivationList => "attr.deriving.unparenthesized-list",
            Self::RepeatedDerivingClause => "attr.deriving.repeated-clause",
            Self::AttributeOnExpansion => "attr.component.expansion-target",
            Self::UnknownDerivation { .. } => "attr.deriving.unknown",
            Self::DerivationInapplicable { .. } => "attr.deriving.inapplicable",
            Self::BuiltinAttributePositionalOnly { .. } => "attr.builtin.positional-only",
            Self::Unknown => "syntax.unknown",
            Self::Message(_) => "syntax.message",
        }
    }
}

impl SyntaxError {
    /// Returns the stable diagnostic code for this syntax error.
    pub const fn code(&self) -> &'static str {
        self.kind.code()
    }
}
