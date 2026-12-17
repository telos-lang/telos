//! Telos front end: lexer, tokens, AST, and a hand-written parser.
//!
//! This crate turns Telos source text into an [`ast::Program`] for the
//! `telos-core` compiler:
//!
//! * [`lexer`] — a hand-written scanner producing a [`token::Token`] stream with
//!   precise byte spans.
//! * [`parser`] — a hand-written recursive-descent + Pratt parser (see
//!   ADR-0016) with panic-mode error recovery.
//! * [`ast`] — the abstract syntax tree the compiler consumes.
//! * [`error`] — [`error::SyntaxError`], the spanned diagnostic type.
//!
//! The primary entry points are re-exported at the crate root: [`parse_source`]
//! (first-error result, used by the compiler) and [`parse`] (full error
//! recovery, returning every recovered diagnostic).

pub mod ast;
pub mod derivation;
pub mod error;
mod expr_ref;
pub mod lexer;
pub mod parser;
pub mod selector;
pub mod structural_hash;
pub mod token;
pub mod util;

pub use ast::declaration_documentation_anchor;
pub use lexer::{CommentTrivia, CommentTriviaKind, Lexer, scan_comment_trivia};
pub use parser::{ModuleHeaderParse, Parse, ParserResult, parse, parse_module_header, parse_source, parse_type_fragment};
pub use selector::{comma_form, comma_form_from_labels, selector_from_member};
pub use structural_hash::{StructuralHash, hash_behavior_signature_structure, hash_member_signature_structure};
