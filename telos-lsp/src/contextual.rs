use std::collections::BTreeSet;

use telos_ast::lexer::Lexer;
use telos_ast::token::Token;

/// Finds contextual `mut` markers without treating every identifier spelled
/// `mut` as a keyword. The recognized token shapes mirror the parser's
/// `let mut`, mutable-field, mutable-trait-property, and read/write-delegation
/// prefixes.
pub(crate) fn contextual_mut_ranges(text: &str) -> BTreeSet<(usize, usize)> {
    let tokens = Lexer::new(text).filter_map(Result::ok).collect::<Vec<_>>();
    let mut ranges = BTreeSet::new();

    for (index, (start, token, end)) in tokens.iter().enumerate() {
        if !matches!(token, Token::Identifier(name) if name == "mut") {
            continue;
        }
        let previous = index.checked_sub(1).map(|previous| &tokens[previous].1);
        let next = tokens.get(index + 1).map(|next| &next.1);
        let after_next = tokens.get(index + 2).map(|next| &next.1);

        let let_binding = matches!(previous, Some(Token::Let)) && !matches!(next, Some(Token::Equal | Token::Colon));
        let mutable_field = matches!(next, Some(Token::FieldIdentifier(_)))
            && matches!(
                after_next,
                None | Some(Token::Newline | Token::RBrace | Token::Eof | Token::Equal | Token::Colon)
            );
        let mutable_trait_property = matches!(next, Some(Token::Identifier(_))) && matches!(after_next, Some(Token::Colon));
        let read_write_delegation = matches!(next, Some(Token::Identifier(_))) && matches!(after_next, Some(Token::Identifier(word)) if word == "via");

        if let_binding || mutable_field || mutable_trait_property || read_write_delegation {
            ranges.insert((*start, *end));
        }
    }

    ranges
}

/// Finds the contextual `any` marker when it introduces an existential type.
/// The parser treats `any` as contextual syntax only when a trait identifier
/// follows on the same line; ordinary identifiers named `any` stay ordinary.
pub(crate) fn contextual_any_ranges(text: &str) -> BTreeSet<(usize, usize)> {
    let tokens = Lexer::new(text).filter_map(Result::ok).collect::<Vec<_>>();
    let mut ranges = BTreeSet::new();

    for (index, (start, token, end)) in tokens.iter().enumerate() {
        if !matches!(token, Token::Identifier(name) if name == "any") {
            continue;
        }
        let Some((next_start, Token::Identifier(_), _)) = tokens.get(index + 1) else {
            continue;
        };
        let Some(gap) = text.get(*end..*next_start) else {
            continue;
        };
        if !gap.bytes().any(|byte| matches!(byte, b'\n' | b'\r')) {
            ranges.insert((*start, *end));
        }
    }

    ranges
}

#[cfg(test)]
mod tests {
    use super::contextual_any_ranges;

    #[test]
    fn any_is_contextual_only_before_a_same_line_identifier() {
        let text = "let value: any Error\nlet any = 1\nlet other = any\nlet split: any\nError";
        let ranges = contextual_any_ranges(text);
        let existential_start = text.find("any Error").expect("existential prefix");
        assert!(ranges.contains(&(existential_start, existential_start + 3)));
        assert_eq!(ranges.len(), 1);
    }
}
