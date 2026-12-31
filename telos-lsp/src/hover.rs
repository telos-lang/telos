//! `textDocument/hover` (Stage 4, ADR-0056 §4, `docs/forge/units/U-LSP/plan.md`
//! "Stage 4").
//!
//! Three independent sources compose into one hover, per the plan:
//!
//! 1. **Keyword blurbs** ([`keyword_at_offset`] / [`keyword_blurb`]) — a
//!    closed static map covering every keyword [`telos_ast::token::Token`]
//!    variant plus the contextual `extends`/`on`/`catch`/`ensure`/`match`
//!    words that lex as [`telos_ast::token::Token::Identifier`] but are
//!    meaningful only in context. Ported (where present) verbatim from
//!    `tools/telos-vscode/src/hover.ts`'s `keywordDocs` — that file remains the
//!    source of truth for the prose and is deleted once this module is
//!    green (deferred to a follow-up, sequenced edit per the plan).
//! 2. **Selector signature + kind + defining class** — resolved by the
//!    caller (`crate::backend::Backend::hover_at`) from compiler-owned source
//!    metadata and advisory facts, then rendered by
//!    [`render_selector_hover`].
//! 3. **Documentation presentation** ([`render_doc_record`]) — compiler-owned
//!    documentation records attached to canonical semantic identities.
//!
//! A [`render_contract_view`] seam is kept — currently inert — so
//! U-ANNOT-CONTRACTS' `@requires`/`@ensures` rendering
//! (doc-comments-phaldoc.md §8) drops in later without reshaping this
//! module's composition path.

use std::collections::BTreeMap;
use std::ops::Range;

use telos_ast::lexer::Lexer;
use telos_ast::token::Token;

use telos_semantic::FormalPresentation;
use telos_semantic::advisory::{AdvisoryConfidence, AdvisoryFact};
use telos_semantic::documentation::{DocMemberSide, DocReferenceSyntax, DocumentationRecord, ResolvedDocDirective};
use telos_semantic::identity::DeclarationId;

/// The contextual (non-keyword-token) words that carry their own hover blurb
/// only by convention, not by reserved-word status: they lex as
/// [`Token::Identifier`], not a dedicated `Token` variant
/// (error-handling.md §4, iteration.md, object-model.md's Option/Result
/// eliminator). Existential `any` is handled separately because its hover
/// depends on the following same-line trait identifier.
const CONTEXTUAL_WORDS: &[&str] = &["on", "catch", "ensure", "match"];

/// One-line blurbs for every keyword [`Token`] variant and contextual marker,
/// keyed by their exact surface spelling. Existential `any` is looked up only
/// when [`crate::contextual::contextual_any_ranges`] recognizes its syntax.
///
/// Entries already present in `tools/telos-vscode/src/hover.ts`'s `keywordDocs`
/// (`class`, `extends`, `super`, `self`, `static`, `try`, `catch`, `on`,
/// `ensure`, `throw`, `break`, `continue`, `match`, `return`, `while`, `for`,
/// `var`) are ported **verbatim** — that file is the source of truth for
/// this prose. The remaining keyword variants (`let`, `fn`, `final`, `true`, `false`,
/// `if`, `else`, `import`, `in`, `as`, `is`, `and`, `or`, `not`, `construct`)
/// have no `hover.ts` entry and are authored here, grounded in
/// `docs/spec/v0.2/lexical-structure.md`, `control-flow.md`, `classes.md`,
/// `modules.md`, and the U-IS/U-NEG units.
const KEYWORD_DOCS: &[(&str, &str)] = &[
    (
        "class",
        "Declares a class: a name, an optional superclass via `is` (e.g. `class Sub is Super`), fields, methods, and initializers such as `init Self(...)`. `deriving Init` requests the compiler-provided default initializer.",
    ),
    (
        "super",
        "Refers to the receiver viewed through its superclass's method dictionary — used for `super.foo(...)` sends and `super(...)` initializer delegation.",
    ),
    (
        "self",
        "The current receiver inside a method or initializer body — the object the message was sent to.",
    ),
    (
        "static",
        "Retired class-side member syntax. Write class-side members with a `Self.` declaration head, such as `Self.make(...)`.",
    ),
    (
        "try",
        "Starts a block-handler statement that is pure sugar over `Block` sends (`on(_)(_)`, `ensure(_)`, `attempt()`) — not a generic try/catch, it carries no semantics the desugaring lacks (lexical-structure.md §13).",
    ),
    (
        "catch",
        "Catch-all clause of a `try` statement, sugar for `.on(Error){ e => ... }`; a contextual keyword, reserved only inside `try`-clauses.",
    ),
    (
        "on",
        "Typed handler clause of a `try` statement (`on T e { ... }`), sugar for `.on(T){ e => ... }`; a contextual keyword, reserved only inside `try`-clauses.",
    ),
    (
        "ensure",
        "Cleanup clause of a `try` statement, sugar for `.ensure{ ... }`, always runs; a contextual keyword, reserved only inside `try`-clauses.",
    ),
    ("throw", "Prefix statement/expression that raises an `Error` value — sugar for `expr.raise()`."),
    (
        "break",
        "Loop-control keyword: leaves the enclosing `for`/`while` loop immediately (lowers to a direct jump, not a block send).",
    ),
    (
        "continue",
        "Loop-control keyword: skips to the next iteration step of the enclosing `for`/`while` loop (advances the stateful iterator).",
    ),
    (
        "match",
        "Names the Option/Result eliminator selector (`match(some,none)` / `match(ok,err)`) that leaves Option/Result-world with a value; reserved as a keyword for pattern-matching surface syntax.",
    ),
    ("return", "Returns a value from the enclosing method/initializer/block explicitly."),
    (
        "while",
        "Loops while its condition evaluates truthy; direct-jump loop control with `break`/`continue`.",
    ),
    (
        "for",
        "Iterates an Iterable value via a stateful Iterator: `for x in coll { ... }`, preserving `break`/`continue` as direct-jump loop control.",
    ),
    (
        "let",
        "Introduces an immutable runtime binding and requires an initializer. Use `let mut` for a mutable binding.",
    ),
    (
        "const",
        "Introduces a compile-time static constant. It is distinct from an immutable runtime `let` binding.",
    ),
    (
        "mut",
        "Contextual modifier for a mutable runtime binding, field, trait property, or read/write delegation.",
    ),
    (
        "fn",
        "Reserved for a future function-literal form; not yet consumed by the parser — closures are written today as `{ ... }` block literals.",
    ),
    ("true", "The boolean literal `true`."),
    ("false", "The boolean literal `false`."),
    (
        "if",
        "Starts a conditional statement — keyword sugar for `c.ifTrue { ... }.ifNone { ... }`; compiles to the same opcodes as the message-send form (control-flow.md §1).",
    ),
    (
        "else",
        "The alternative clause of an `if` statement — part of the same `ifTrue`/`ifFalse` sugar (control-flow.md §1).",
    ),
    (
        "import",
        "Imports a logical module into scope, optionally under an alias: `import .path as Name` (modules.md).",
    ),
    (
        "in",
        "Membership test (`x in y` calls `y.contains(x)`) and loop keyword (`for (x in coll) { ... }`).",
    ),
    (
        "then",
        "Introduces the body of a brace-less `if`, `while`, `for`, or `let` form: `let x = v then x + 1` (`if c then a else b`).",
    ),
    ("as", "Binds an import under an alias: `import .path as Name` (modules.md)."),
    (
        "is",
        "Class inheritance header keyword (`class Sub is Super`), type-test operator (`x is Type`, `x is not Type`), and type-membership test (`x is in Types`).",
    ),
    (
        "and",
        "Short-circuiting conjunction — sugar for `a.and { b }` (selector `and(_)`); the right-hand side is a block so it is evaluated lazily (control-flow.md §2).",
    ),
    (
        "or",
        "Short-circuiting disjunction — sugar for `a.or { b }` (selector `or(_)`); the right-hand side is a block so it is evaluated lazily (control-flow.md §2).",
    ),
    (
        "not",
        "Boolean negation (`not b`), inequality particle (`x not in y`), and type-negation particle (`x is not Type`).",
    ),
    (
        "construct",
        "Initializers are declared inside a class with `init Self(...)` or a named form such as `init Self.zero()`. A class can request a compiler-provided default initializer with `deriving Init`.",
    ),
    (
        "native",
        "Marks a declaration as implemented by the native runtime while retaining its source-level visibility and canonical signature.",
    ),
    (
        "primitive",
        "Classifies a native class or callable as part of the canonical Universe runtime foundation; it does not install a native implementation.",
    ),
    (
        "foreign",
        "Marks a legal declaration whose implementation is supplied by a foreign backend; this repository reports an explicit unsupported-binding diagnostic until one exists.",
    ),
    ("private", "Restricts a member to its exact declaring class."),
    ("protected", "Restricts a member to its declaring class and subclasses."),
    ("module", "Restricts a member to its exact declaring module."),
    ("package", "Restricts a member to declarations in its exact owning package."),
    ("internal", "Restricts a member to declarations in its exact owning project."),
    (
        "final",
        "Marks a class or trait member as non-overridable. It applies to methods, getters, setters, and index accessors.",
    ),
    (
        "any",
        "Introduces a dispatchable existential trait type in a type position, for example `any Error`. Outside that form, `any` remains an ordinary identifier.",
    ),
];

/// Maps a keyword [`Token`] variant to its exact surface spelling, or `None`
/// if `token` is not a keyword (or is a contextual word lexed as
/// [`Token::Identifier`] — handled separately by [`keyword_at_offset`]).
fn keyword_spelling(token: &Token) -> Option<&'static str> {
    match token {
        Token::Let => Some("let"),
        Token::Const => Some("const"),
        Token::Fn => Some("fn"),
        Token::Class => Some("class"),
        Token::Return => Some("return"),
        Token::True => Some("true"),
        Token::False => Some("false"),
        Token::If => Some("if"),
        Token::Else => Some("else"),
        Token::While => Some("while"),
        Token::For => Some("for"),
        Token::Break => Some("break"),
        Token::Continue => Some("continue"),
        Token::Import => Some("import"),
        Token::SelfKw => Some("self"),
        Token::Super => Some("super"),
        Token::In => Some("in"),
        Token::Then => Some("then"),
        Token::As => Some("as"),
        Token::Is => Some("is"),
        Token::And => Some("and"),
        Token::Or => Some("or"),
        Token::Not => Some("not"),
        Token::Static => Some("static"),
        Token::Construct => Some("construct"),
        Token::Native => Some("native"),
        Token::Primitive => Some("primitive"),
        Token::Foreign => Some("foreign"),
        Token::Private => Some("private"),
        Token::Protected => Some("protected"),
        Token::Module => Some("module"),
        Token::Package => Some("package"),
        Token::Internal => Some("internal"),
        Token::Throw => Some("throw"),
        Token::Try => Some("try"),
        Token::Final => Some("final"),
        Token::Identifier(name) => CONTEXTUAL_WORDS.iter().find(|word| **word == name.as_str()).copied(),
        _ => None,
    }
}

/// Returns the one-line blurb for keyword/contextual-word spelling `word`,
/// or `None` if `word` is not in the closed keyword-doc table.
pub fn keyword_blurb(word: &str) -> Option<&'static str> {
    KEYWORD_DOCS.iter().find(|(name, _)| *name == word).map(|(_, blurb)| *blurb)
}

/// Lexes `text` fresh and finds the keyword (or contextual word) token whose
/// span contains byte offset `offset`, returning its canonical spelling and
/// byte range.
///
/// Keywords are not represented in the AST as such (the parser consumes them
/// as grammar, not as a node), so this is a raw [`Lexer`] scan rather than a
/// walk of a cached [`Program`] — the same class of lookup
/// Compiler-owned source metadata handles semantic selector resolution; this
/// helper only handles syntax-level keyword spelling.
/// Returns `None` if the token containing `offset` is not a keyword/
/// contextual word (e.g. an ordinary identifier, a literal, or punctuation).
pub fn keyword_at_offset(text: &str, offset: usize) -> Option<(&'static str, std::ops::Range<usize>)> {
    let contextual_mut = crate::contextual::contextual_mut_ranges(text);
    let contextual_any = crate::contextual::contextual_any_ranges(text);
    for item in Lexer::new(text) {
        let Ok((start, token, end)) = item else {
            continue;
        };
        if start <= offset && offset < end {
            if contextual_mut.contains(&(start, end)) {
                return Some(("mut", start..end));
            }
            if contextual_any.contains(&(start, end)) {
                return Some(("any", start..end));
            }
            return keyword_spelling(&token).map(|spelling| (spelling, start..end));
        }
    }
    None
}

#[cfg(test)]
mod contextual_keyword_tests {
    use super::{keyword_at_offset, keyword_blurb};

    #[test]
    fn final_and_existential_any_have_contextual_hover_docs() {
        let text = "final run -> Int\nlet value: any Error\nlet any = 1";
        let final_start = text.find("final").expect("final keyword");
        assert_eq!(keyword_at_offset(text, final_start), Some(("final", final_start..final_start + 5)));
        assert!(keyword_blurb("final").is_some());

        let any_start = text.find("any Error").expect("existential prefix");
        assert_eq!(keyword_at_offset(text, any_start), Some(("any", any_start..any_start + 3)));
        assert!(keyword_blurb("any").is_some());

        let identifier_start = text.rfind("any").expect("ordinary identifier");
        assert_eq!(keyword_at_offset(text, identifier_start), None);
    }
}

/// Returns the ordinary identifier token containing `offset`.
pub fn identifier_at_offset(text: &str, offset: usize) -> Option<(String, Range<usize>)> {
    for item in Lexer::new(text) {
        let Ok((start, token, end)) = item else {
            continue;
        };
        if start <= offset && offset < end && matches!(token, Token::Identifier(_)) {
            return Some((text.get(start..end)?.to_string(), start..end));
        }
    }
    None
}

/// Returns the dotted identifier path containing `offset`, such as
/// `Provider.User`, together with the range of the identifier under the
/// cursor. Compiler-owned semantic metadata decides whether the path is a
/// class.
pub fn qualified_identifier_at_offset(text: &str, offset: usize) -> Option<(String, Range<usize>)> {
    let (identifier, range) = identifier_at_offset(text, offset)?;
    let mut path_start = range.start;
    let mut cursor = range.start;
    loop {
        let before_dot = text[..cursor].trim_end().len();
        if before_dot == 0 || text.as_bytes().get(before_dot - 1) != Some(&b'.') {
            break;
        }
        let before_identifier = text[..before_dot - 1].trim_end().len();
        let mut start = before_identifier;
        while start > 0 && is_identifier_byte(text.as_bytes()[start - 1]) {
            start -= 1;
        }
        if start == before_identifier {
            break;
        }
        path_start = start;
        cursor = start;
    }
    let path = text.get(path_start..range.end)?.to_string();
    if path.is_empty() { Some((identifier, range)) } else { Some((path, range)) }
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

pub(crate) fn format_doc_reference(reference: &DocReferenceSyntax) -> String {
    match reference {
        DocReferenceSyntax::LexicalDeclaration { path, .. } => path.to_string(),
        DocReferenceSyntax::Member { owner, side, selector, .. } => {
            let sep = match side {
                DocMemberSide::Instance => "#",
                DocMemberSide::Class => "::",
            };
            match owner {
                Some(owner) => format!("{owner}{sep}{selector}"),
                None => format!("{sep}{selector}"),
            }
        }
        DocReferenceSyntax::ExternalUrl { label, url, .. } => format!("[{label}]({url})"),
    }
}

/// Formats a compiler-owned documentation record into markdown sections in
/// canonical TelosDoc order: summary, `body_markdown`, `@typeparam`, `@param`,
/// `@returns`, `@raises`, `@requires`/`@ensures` seam, fenced `@example`, `@see`.
pub fn render_doc_record(doc: &DocumentationRecord) -> Vec<String> {
    render_doc_record_with_links(doc, |_| None)
}

/// Formats a compiler-owned documentation record while resolving doc references
/// through `resolve_link` into clickable Markdown links when available.
pub fn render_doc_record_with_links<F>(doc: &DocumentationRecord, mut resolve_link: F) -> Vec<String>
where
    F: FnMut(&DocReferenceSyntax) -> Option<String>,
{
    let mut sections = Vec::new();
    let trimmed_summary = doc.summary.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if let Some(summary) = trimmed_summary {
        sections.push(summary.to_string());
    }
    let body = doc.body_markdown.trim();
    let body_rest = if let Some(summary) = trimmed_summary {
        body.strip_prefix(summary).map(str::trim).unwrap_or(body)
    } else {
        body
    };
    if !body_rest.is_empty() {
        sections.push(body_rest.to_string());
    }

    let mut typeparams = Vec::new();
    let mut params = Vec::new();
    let mut returns = Vec::new();
    let mut raises = Vec::new();
    let mut see = Vec::new();

    for dir in doc.directives.iter() {
        match dir {
            ResolvedDocDirective::TypeParam(tp) => {
                if tp.description.is_empty() {
                    typeparams.push(format!("- **@typeparam** `{}`", tp.authored_name));
                } else {
                    typeparams.push(format!("- **@typeparam** `{}` {}", tp.authored_name, tp.description));
                }
            }
            ResolvedDocDirective::Param(p) => {
                if p.description.is_empty() {
                    params.push(format!("- **@param** `{}`", p.authored_name));
                } else {
                    params.push(format!("- **@param** `{}` {}", p.authored_name, p.description));
                }
            }
            ResolvedDocDirective::Returns(r) => {
                returns.push(format!("- **@returns** {}", r.description));
            }
            ResolvedDocDirective::Raises(r) => {
                let target_text = format_doc_reference(&r.target);
                let link = resolve_link(&r.target)
                    .map(|href| format!("[`{target_text}`]({href})"))
                    .unwrap_or_else(|| format!("`{target_text}`"));
                if r.description.is_empty() {
                    raises.push(format!("- **@raises** {link}"));
                } else {
                    raises.push(format!("- **@raises** {link} {}", r.description));
                }
            }
            ResolvedDocDirective::See(s) => {
                let targets = s
                    .targets
                    .iter()
                    .map(|t| {
                        let text = format_doc_reference(t);
                        resolve_link(t).map(|href| format!("[`{text}`]({href})")).unwrap_or_else(|| format!("`{text}`"))
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                see.push(format!("- **@see** {targets}"));
            }
        }
    }

    for group in [typeparams, params, returns, raises] {
        if !group.is_empty() {
            sections.push(group.join("\n"));
        }
    }
    for example in doc.examples.iter() {
        let lang = if example.language.is_empty() { "telos" } else { &example.language };
        sections.push(format!("```{lang}\n{}\n```", example.source));
    }
    if !see.is_empty() {
        sections.push(see.join("\n"));
    }
    sections
}

/// Renders a canonical [`telos_semantic::RouteHoverView`] per D4: concise badge
/// plus up to `max_arms` arms by default, or full table + `discriminating_slots`
/// when `verbose` is true.
pub fn render_route_hover(route: &telos_semantic::RouteHoverView, max_arms: usize, verbose: bool) -> String {
    let badge = match route.dispatch {
        telos_semantic::RouteDispatchView::Static => "statically selected",
        telos_semantic::RouteDispatchView::Residual => "residual runtime dispatch",
        telos_semantic::RouteDispatchView::DeclarationArm => "declaration arm",
        telos_semantic::RouteDispatchView::SelectorOverloads => "selector overloads",
    };
    let mut sections = vec![format!(
        "**Typed route** `{}.{}` — {} arm(s) *({badge})*",
        route.domain_name,
        route.selector_encoded,
        route.arms.len()
    )];
    if verbose && !route.discriminating_slots.is_empty() {
        let slots = route.discriminating_slots.iter().map(|s| format!("#{s}")).collect::<Vec<_>>().join(", ");
        sections.push(format!("Discriminating slots: {slots}"));
    }
    let limit = if verbose { route.arms.len() } else { max_arms.min(route.arms.len()) };
    let mut lines = Vec::with_capacity(limit + 1);
    for arm in route.arms.iter().take(limit) {
        let preds = if arm.predicates.is_empty() {
            String::new()
        } else {
            format!(" [{}]", arm.predicates.join(", "))
        };
        lines.push(format!("- `{}`{preds}", arm.signature_text));
    }
    if route.arms.len() > limit {
        lines.push(format!("- *… +{} more arm(s)*", route.arms.len() - limit));
    }
    sections.push(lines.join("\n"));
    if !route.sibling_selectors.is_empty() {
        let siblings = route.sibling_selectors.iter().map(|s| format!("`{s}`")).collect::<Vec<_>>().join(", ");
        sections.push(format!("Sibling selectors: {siblings}"));
    }
    sections.join("\n\n")
}

/// Renders a compact HoverAction footer (`Go to Type | Implementations | References`).
pub fn render_hover_actions(actions: &[(&str, &str)]) -> String {
    actions
        .iter()
        .map(|(label, command_uri)| format!("[{label}]({command_uri})"))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The contract-view seam (plan's explicit "must not preclude").
///
/// Currently **inert** — always returns `None` — so U-ANNOT-CONTRACTS'
/// `@requires`/`@ensures` rendering (doc-comments-phaldoc.md §8 harvest
/// order) can drop in later by giving this a real body, without reshaping
/// [`render_selector_hover`]'s composition path. Do not implement contract
/// rendering here; U-ANNOT-CONTRACTS is a separate, already-in-progress
/// unit.
pub fn render_contract_view(selector: &str) -> Option<String> {
    let _ = selector;
    None
}

/// Renders a keyword/contextual-word hover: the bolded spelling, tagged
/// `_(keyword)_`, followed by its blurb — mirrors `hover.ts`'s
/// `provideHover` keyword branch.
pub fn render_keyword_hover(word: &str, blurb: &str) -> String {
    format!("**{word}** _(keyword)_\n\n{blurb}")
}

/// Renders a class declaration/reference and its declaration-identity docs.
pub fn render_class_hover(class: &DeclarationId, superclass: Option<&DeclarationId>, doc: Option<&DocumentationRecord>) -> String {
    let header = match superclass {
        Some(superclass) => format!("`{}` — class, is {}", class.name, superclass.name),
        None => format!("`{}` — class", class.name),
    };
    let mut sections = vec![header];
    if let Some(doc) = doc {
        sections.extend(render_doc_record(doc));
    }
    sections.join("\n\n---\n\n")
}

/// Renders implementation/documentation details supplied by the compiler for
/// one native callable. The semantic layer chooses the metadata; the LSP owns
/// the Markdown presentation.
pub fn render_native_callable_details(documentation: Option<&str>) -> String {
    let mut sections = vec!["native primitive".to_string()];
    if let Some(documentation) = documentation.filter(|text| !text.trim().is_empty()) {
        sections.push(documentation.to_string());
    }
    sections.join("\n\n---\n\n")
}

/// Renders one lexical binding or parameter with formal type knowledge or advisory value.
/// One place a selector is declared/known, as [`render_selector_hover`]
/// needs it: the class it is declared on and its dispatch kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorSite {
    /// Module-qualified class that declares the member.
    pub owner: DeclarationId,
    /// Runtime receiver candidate used for a receiver-qualified hover.
    pub receiver: Option<DeclarationId>,
    /// The member's dispatch kind (method/getter/setter/initializer/...).
    pub kind: MemberKind,
    /// Canonical declaration visibility supplied by the semantic surface.
    pub visibility: telos_common::modifier::Visibility,
    /// Canonical implementation origin used for user-facing metadata.
    pub implementation: &'static str,
}

/// Protocol-facing member kind derived from canonical source metadata.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum MemberKind {
    /// Instance getter.
    Getter,
    /// Instance setter.
    Setter,
    /// Instance method.
    Method,
    /// Static method.
    StaticMethod,
    /// Initializer.
    Initializer,
    /// Field accessor.
    Field,
}

/// Renders a member kind as the lowercase word `render_selector_hover` shows
/// (`"method"`, `"getter"`, `"setter"`, `"class method"`, `"initializer"`, `"field"`).
fn kind_word(kind: MemberKind) -> &'static str {
    use MemberKind;
    match kind {
        MemberKind::Getter => "getter",
        MemberKind::Setter => "setter",
        MemberKind::Method => "method",
        MemberKind::StaticMethod => "class method",
        MemberKind::Initializer => "initializer",
        MemberKind::Field => "field",
    }
}

/// Composes the selector-hover markdown from whichever of its independent
/// sources are present: `sites` (the classes/kinds `selector` is declared or
/// listed on — compiler-owned source members or builtin members, whichever the
/// caller resolved),
/// compiler-owned `doc` summary/directives/examples, and the (currently inert)
/// [`render_contract_view`] seam.
///
/// Returns `None` if `sites` is empty and `doc` is `None` — the "nothing
/// to show" case (mirrors `hover.ts`'s `matches.length === 0 && !summary`
/// guard), so the caller degrades to no hover rather than an empty one.
pub fn render_selector_hover(selector: &str, sites: &[SelectorSite], doc: Option<&DocumentationRecord>) -> Option<String> {
    render_selector_hover_with_value(selector, sites, doc, None)
}

/// Renders selector hover with a shared semantic return/value section.
pub fn render_selector_hover_with_value(
    selector: &str,
    sites: &[SelectorSite],
    doc: Option<&DocumentationRecord>,
    inferred: Option<&AdvisoryFact>,
) -> Option<String> {
    render_selector_hover_with_formal_value(selector, sites, doc, None, inferred)
}

/// Renders selector hover with compiler-owned formal return state and optional advisory evidence.
pub fn render_selector_hover_with_formal_value(
    selector: &str,
    sites: &[SelectorSite],
    doc: Option<&DocumentationRecord>,
    formal: Option<&FormalPresentation>,
    inferred: Option<&AdvisoryFact>,
) -> Option<String> {
    if sites.is_empty() && doc.is_none() {
        return None;
    }

    let mut sections = Vec::new();

    let is_field = sites.iter().any(|site| site.kind == MemberKind::Field);

    if sites.is_empty() {
        // A purely local, doc-only hover still gets a label so it never
        // renders as an unlabelled floating paragraph (mirrors `hover.ts`).
        sections.push(format!("**{selector}**"));
    } else {
        let mut owners = BTreeMap::new();
        for site in sites {
            owners.entry(site.owner.clone()).or_insert(site.kind);
        }
        let mut name_counts = BTreeMap::<String, usize>::new();
        for owner in owners.keys() {
            *name_counts.entry(owner.name.to_string()).or_default() += 1;
        }
        let classes = owners
            .keys()
            .map(|owner| {
                if name_counts[owner.name.as_ref()] == 1 {
                    owner.name.to_string()
                } else {
                    let module_display = owner.module.to_string();
                    let module = module_display.rsplit('/').next().unwrap_or(&module_display);
                    format!("{} ({module})", owner.name)
                }
            })
            .collect::<Vec<_>>();

        let kind = kind_word(*owners.values().next().unwrap_or(&sites[0].kind));
        sections.push(format!("`{selector}` — {kind} on {}", classes.join(", ")));
        let site = &sites[0];
        sections.push(format!("visibility: `{}`\nimplementation: `{}`", site.visibility, site.implementation));
    }

    if let Some(doc) = doc {
        sections.extend(render_doc_record(doc));
    }

    if let Some(formal) = formal {
        sections.push(format!("Return type: `{}`", formal.text()));
        if matches!(formal, FormalPresentation::Unknown)
            && let Some(value) =
                inferred.filter(|value| !matches!(value.shape, telos_semantic::ValueShape::Unknown) && value.confidence != AdvisoryConfidence::Heuristic)
        {
            let subject = if is_field { "runtime value" } else { "return value" };
            sections.push(crate::presentation::advisory_hover(
                subject,
                &telos_semantic::AdvisoryPresenter::present_shape(&value.shape),
            ));
        }
    } else if let Some(value) =
        inferred.filter(|value| !matches!(value.shape, telos_semantic::ValueShape::Unknown) && value.confidence != AdvisoryConfidence::Heuristic)
    {
        let subject = if is_field { "runtime value" } else { "return value" };
        sections.push(crate::presentation::advisory_hover(
            subject,
            &telos_semantic::AdvisoryPresenter::present_shape(&value.shape),
        ));
    }

    if let Some(contract_view) = render_contract_view(selector) {
        sections.push(contract_view);
    }

    Some(sections.join("\n\n---\n\n"))
}

pub(crate) fn cli_hover(snapshot: &telos_semantic::SemanticSnapshot, module: &telos_modules::ModuleId, offset: usize) -> Option<(String, Range<usize>)> {
    use telos_semantic::cli_derive_plan::{CliCommandShapePlan, CliSubcommandKind};
    for plan in snapshot.cli_derivation_plans.values().filter(|p| p.valid && &p.module == module) {
        let mut command = &plan.root;
        let mut span = plan.derivation_range;
        if let CliCommandShapePlan::Group { subcommands } = &command.shape
            && let Some(case) = subcommands.iter().find(|s| (s.case_range.start..s.case_range.end).contains(&offset))
        {
            span = case.case_range;
            if let CliSubcommandKind::Inline(inner) = &case.kind {
                command = inner;
            } else {
                let schema = telos_semantic::cli_schema::project_plan_v2(plan, &snapshot.cli_derivation_plans);
                let node = schema.commands.iter().find(|c| c.parent == Some(schema.root_command) && c.name == case.name)?;
                return Some((telos_cli_tooling::lsp::hover(node, None)?, span.start..span.end));
            }
        }
        let mut field = None;
        if let CliCommandShapePlan::Leaf { fields, .. } = &command.shape
            && let Some(f) = fields.iter().find(|f| (f.name_range.start..f.name_range.end).contains(&offset))
        {
            span = f.name_range;
            field = Some(f.local_name.as_str());
        }
        if !(span.start..span.end).contains(&offset) {
            continue;
        }
        let schema = telos_semantic::cli_schema::project_plan_v2(plan, &snapshot.cli_derivation_plans);
        let node = schema
            .commands
            .iter()
            .find(|c| c.name == command.name && (c.parent.is_none() == std::ptr::eq(command, &plan.root)))?;
        return Some((telos_cli_tooling::lsp::hover(node, field)?, span.start..span.end));
    }
    None
}
