//! Independent logical-token oracle. Physical trivia is intentionally not
//! part of Rust's iterator; the native lossless store is compared after its
//! logical-trivia projection.

use telos_ast::{Lexer, token::Token};

fn kind(token: &Token) -> String {
    match token {
        Token::Int { .. } => "Integer".into(),
        Token::String(_) => "StringLiteral".into(),
        Token::StringInterp(_) => "InterpolatedString".into(),
        Token::Char(_) => "Character".into(),
        Token::DotDotDot => "Ellipsis".into(),
        Token::CoalesceQuestion => "Coalesce".into(),
        Token::QuestionDot => "OptionalDot".into(),
        Token::Power => "DoubleAsterisk".into(),
        Token::Identifier(_) => "Identifier".into(),
        Token::FieldIdentifier(_) => "FieldIdentifier".into(),
        Token::Float(_) => "Float".into(),
        Token::Imaginary { .. } => "Imaginary".into(),
        Token::NumericSuffix { .. } => "NumericSuffix".into(),
        Token::QuotedSymbol(_) => "QuotedSymbol".into(),
        other => format!("{other:?}"),
    }
}

fn main() {
    for (ordinal, path) in std::env::args().skip(1).enumerate() {
        let source = std::fs::read_to_string(&path).expect("lexical fixture");
        for token in Lexer::new(&source) {
            let (start, token, end) = token.unwrap_or_else(|error| panic!("{path}: {error:?}"));
            if token == Token::Eof {
                // Rust's EOF precedes trailing trivia; native EOF is the
                // physical document endpoint. Compare cardinality, not span.
                println!("{ordinal}\tEof\t-1\t-1");
            } else {
                println!("{ordinal}\t{}\t{start}\t{end}", kind(&token));
            }
        }
    }
}
