//! Snapshot tests for the parser.
//!
//! These capture the parser's output (a `Program` AST on success, or the
//! `SyntaxError` on failure) as a regression baseline. Both outcomes are
//! legitimate snapshots — the point is to detect *unintended* changes in
//! parsing behavior. To accept intentional changes:
//!
//! ```sh
//! INSTA_UPDATE=always cargo test -p telos-ast
//! ```
//!
//! Note on grammar coverage: the grammar accepts a program with *or without* a
//! trailing newline at end-of-input (see the `trailing_newline_*` tests — U0
//! fixed the prior panic on `\n`-terminated files). It does not yet accept
//! `fn`/`if`/`@`-annotations or a bare `class` declaration *without* a trailing
//! newline at top level. Fixtures below reflect that reality — the
//! `*_current_limitation` tests pin behavior we expect to change as the grammar
//! grows, so their snapshots act as executable TODOs.

use telos_ast::{
    ast::{
        AssociatedMemberSyntax, ClassMember, ClassifierSyntax, ExpansionMode, Expr, GenericArgumentSyntax, GenericConstraintSyntax,
        GenericParameterBoundSyntax, ImplementationKind, MemberBody, MetadataLiteral, Pattern, RecordLiteralEntry, ReturnStatement, SetLiteralEntry, Statement,
        StaticDefinitionBody, SymbolLiteralKind, TypeAnnotationExpr, TypeCallableItem, TypeMemberArgumentSyntax, TypeMemberParameterDomainSyntax,
        TypeMemberResultSyntax, TypeMemberSelectorSyntax, TypeTupleItem, VarianceSyntax,
    },
    error::SyntaxErrorKind,
    parse as parse_with_recovery, parse_source,
};

#[test]
fn character_literal_parses_as_an_expression() {
    let parsed = parse_source("'é'", 0).expect("character literal should parse");
    assert_eq!(parsed.statements.len(), 1);
    match &parsed.statements[0] {
        Statement::Expr { expr, .. } => match expr {
            Expr::Char { value, range } => {
                assert_eq!(*value, 'é');
                assert_eq!((range.start, range.end), (0, 4));
            }
            _ => panic!("expected Expr::Char, got {expr:?}"),
        },
        other => panic!("expected Statement::Expr, got {other:?}"),
    }
}

#[test]
fn imaginary_literal_parses_without_desugaring_to_a_name() {
    let parsed = parse_source("-2i + 3j", 0).expect("imaginary literals should parse");
    match &parsed.statements[0] {
        Statement::Expr {
            expr: Expr::Binary(binary), ..
        } => {
            assert!(matches!(binary.left.as_ref(), Expr::Unary(_)));
            assert!(matches!(
                binary.right.as_ref(),
                Expr::Imaginary {
                    axis: telos_ast::ast::ImaginaryAxis::J,
                    ..
                }
            ));
        }
        other => panic!("expected binary imaginary expression, got {other:?}"),
    }
}

#[test]
fn character_literal_parses_in_patterns() {
    use telos_ast::ast::Pattern;

    // Match expression pattern
    let parsed = parse_source("match c { 'a' => 1 _ => 2 }", 0).expect("match should parse");
    match &parsed.statements[0] {
        Statement::Expr {
            expr: Expr::Match(match_expr), ..
        } => {
            assert_eq!(match_expr.arms.len(), 2);
            assert!(matches!(match_expr.arms[0].pattern, Pattern::Char { value: 'a', .. }));
            assert!(matches!(match_expr.arms[1].pattern, Pattern::Wildcard { .. }));
        }
        other => panic!("expected match expr, got {other:?}"),
    }

    // if let pattern
    let parsed = parse_source("if let 'a' = c { 1 }", 0).expect("if let should parse");
    match &parsed.statements[0] {
        Statement::Expr { expr: Expr::IfLet(if_let), .. } => {
            assert!(matches!(if_let.pattern, Pattern::Char { value: 'a', .. }));
        }
        other => panic!("expected if let, got {other:?}"),
    }

    // Or-pattern with characters
    let parsed = parse_source("match c { 'a' | 'b' => 1 _ => 2 }", 0).expect("or-pattern should parse");
    match &parsed.statements[0] {
        Statement::Expr {
            expr: Expr::Match(match_expr), ..
        } => match &match_expr.arms[0].pattern {
            Pattern::Or { alternatives, .. } => {
                assert_eq!(alternatives.len(), 2);
                assert!(matches!(alternatives[0], Pattern::Char { value: 'a', .. }));
                assert!(matches!(alternatives[1], Pattern::Char { value: 'b', .. }));
            }
            other => panic!("expected or pattern, got {other:?}"),
        },
        other => panic!("expected match expr, got {other:?}"),
    }
}

fn source_slice(source: &str, range: telos_common::range::SourceRange) -> &str {
    &source[range.start..range.end]
}

/// Parse `src` and render the result deterministically for snapshotting.
fn parse(src: &str) -> String {
    match parse_source(src, 0) {
        Ok(program) => format!("{program:#?}"),
        Err(err) => format!("Err: {err:?}"),
    }
}

// --- Error recovery: one bad input yields many diagnostics ---

#[test]
fn recovers_across_multiple_broken_statements() {
    // The hand-written parser synchronises at statement boundaries, so a file
    // with several syntax errors reports each one instead of stopping at the
    // first. Snapshot the recovered messages to pin the recovery behaviour.
    //
    // Each line ends in a token that *can* end a statement (a number or a `)`)
    // so the separating newline survives D3's continuation rule
    // (`lexer::suppresses_following_newline`) and the statements stay distinct;
    // lines ending in an operator would legitimately be joined.
    let result = telos_ast::parse("let = 9\nreturn )\nlet = 9\n", 0);
    let rendered: Vec<String> = result.errors.iter().map(ToString::to_string).collect();
    assert!(result.errors.len() >= 3, "expected at least three recovered errors, got {rendered:?}");
    insta::assert_debug_snapshot!(rendered);
}

/// Parse `src` and render the *user-facing* `Display` of any error. This pins
/// F9: `SyntaxError`'s `Display` used to be `todo!()`, so any parse error
/// panicked instead of producing a diagnostic.
fn parse_display(src: &str) -> String {
    match parse_source(src, 0) {
        Ok(_) => "Ok".to_string(),
        Err(err) => err.to_string(),
    }
}

// --- Inputs that parse to an AST today ---

#[test]
fn class_inherits_with_is_compiles() {
    let result = parse_source("class Child is Parent {}\n", 0);
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn class_declaration_modifiers_parse_as_class_metadata() {
    let source = "export primitive abstract base sealed class Number {}\n";
    let program = parse_source(source, 0).expect("class modifiers parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class declaration");
    };
    assert!(class.is_abstract);
    assert!(class.is_sealed);
    assert!(class.is_primitive);
    assert_eq!(class.abstract_range.map(|range| source_slice(source, range)), Some("abstract"));
    assert_eq!(class.sealed_range.map(|range| source_slice(source, range)), Some("sealed"));
}

#[test]
fn class_only_modifiers_reject_non_class_targets() {
    for (source, modifier) in [
        ("abstract data Shape {}\n", "abstract"),
        ("class Shape {\nsealed member -> Int = 1\n}\n", "sealed"),
    ] {
        let error = parse_source(source, 0).expect_err("class-only modifier has a non-class target");
        assert!(matches!(
            &error.kind,
            SyntaxErrorKind::Message(message) if message.starts_with(&format!("{modifier}.illegal_target:"))
        ));
        let start = source.find(modifier).expect("modifier in source");
        assert_eq!(error.range, start..start + modifier.len());
    }
}

#[test]
fn class_inherits_from_qualified_static_symbol() {
    let result = parse_source("class Child is base.Shape {}\n", 0).expect("qualified superclass parses");
    let Statement::Class(class) = &result.statements[0] else {
        panic!("expected class statement")
    };
    let superclass = class.superclass.as_ref().expect("explicit superclass");
    let sym = superclass.origin_symbol_ref().expect("static symbol superclass");
    assert_eq!(sym.root, "base");
    assert_eq!(sym.members.iter().map(|segment| segment.name.as_str()).collect::<Vec<_>>(), vec!["Shape"]);
    assert!(!sym.is_bare());
}

#[test]
fn associated_data_parses_in_class_body_and_inherent_impl() {
    let program = parse_source(
        "class Parser { data State { Start Done } }\ndata Packet(bytes: ByteArray)\nimpl Packet { data State { Unread Parsed } }\n",
        0,
    )
    .expect("associated data declarations parse at their accepted sites");

    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class declaration")
    };
    assert_eq!(class.associated_type_data.len(), 1);
    assert_eq!(class.associated_type_data[0].name, "State");

    let Statement::Impl(implementation) = &program.statements[2] else {
        panic!("expected inherent implementation")
    };
    assert_eq!(implementation.associated_type_data.len(), 1);
    assert_eq!(implementation.associated_type_data[0].name, "State");

    let nested = parse_source("Parser::State::Done\n", 0).expect("nested associated static-case path parses");
    assert!(matches!(
        nested.statements.first(),
        Some(Statement::Expr {
            expr: Expr::AssociatedLookup(_),
            ..
        })
    ));
}

#[test]
fn associated_type_data_is_not_part_of_runtime_data_representation_body() {
    let error = parse_source("data Packet { data State { Unread } }\n", 0).expect_err("runtime data representation bodies reject nested data");
    assert!(error.to_string().contains("case name"), "unexpected parser diagnostic: {error}");
}

#[test]
fn class_inherits_with_extends_produces_syntax_error() {
    let result = parse_source("class Child extends Parent {}\n", 0);
    assert!(result.is_err(), "class with extends must produce a syntax error");
}

#[test]
fn let_binding() {
    insta::assert_snapshot!(parse("let x = 1 + 2"));
}

#[test]
fn assignment() {
    insta::assert_snapshot!(parse("x = 1"));
}

#[test]
fn member_access() {
    insta::assert_snapshot!(parse("x.y"));
}

#[test]
fn parser_retains_exact_written_member_target_ranges() {
    let source = "receiver.toString()\n";
    let program = parse_source(source, 0).expect("member call parses");
    let Statement::Expr {
        expr: Expr::MethodCall(call), ..
    } = &program.statements[0]
    else {
        panic!("expected method call");
    };
    assert_eq!(source_slice(source, call.method_range.expect("written method target")), "toString");

    let source = "receiver.rate\n";
    let program = parse_source(source, 0).expect("getter parses");
    let Statement::Expr {
        expr: Expr::GetProperty(get), ..
    } = &program.statements[0]
    else {
        panic!("expected getter access");
    };
    assert_eq!(source_slice(source, get.property_range.expect("written getter target")), "rate");

    let source = "receiver.rate = next\n";
    let program = parse_source(source, 0).expect("setter parses");
    let Statement::Expr {
        expr: Expr::SetProperty(set), ..
    } = &program.statements[0]
    else {
        panic!("expected setter access");
    };
    assert_eq!(source_slice(source, set.property_range.expect("written setter target")), "rate");
}

#[test]
fn parser_retains_exact_written_operator_and_subscript_ranges() {
    let source = "left + right\n";
    let program = parse_source(source, 0).expect("binary expression parses");
    let Statement::Expr {
        expr: Expr::Binary(binary), ..
    } = &program.statements[0]
    else {
        panic!("expected binary expression");
    };
    assert_eq!(source_slice(source, binary.op_range.expect("written operator")), "+");

    let source = "not value\n";
    let program = parse_source(source, 0).expect("unary expression parses");
    let Statement::Expr { expr: Expr::Unary(unary), .. } = &program.statements[0] else {
        panic!("expected unary expression");
    };
    assert_eq!(source_slice(source, unary.op_range.expect("written unary operator")), "not");

    let source = "items[index]\n";
    let program = parse_source(source, 0).expect("subscript read parses");
    let Statement::Expr { expr: Expr::Index(index), .. } = &program.statements[0] else {
        panic!("expected subscript read");
    };
    assert_eq!(source_slice(source, index.selector_range.expect("written subscript")), "[index]");

    let source = "items[index] = next\n";
    let program = parse_source(source, 0).expect("subscript write parses");
    let Statement::Expr {
        expr: Expr::SetIndex(index), ..
    } = &program.statements[0]
    else {
        panic!("expected subscript write");
    };
    assert_eq!(source_slice(source, index.selector_range.expect("written subscript")), "[index]");
}

#[test]
fn parser_retains_exact_written_binding_and_parameter_ranges() {
    let source = "for item in items { item }\n";
    let program = parse_source(source, 0).expect("for statement parses");
    let Statement::For(for_statement) = &program.statements[0] else {
        panic!("expected for statement");
    };
    assert_eq!(source_slice(source, for_statement.lanes[0].pattern.range()), "item");

    let source = "let mapper = |value| value\n";
    let program = parse_source(source, 0).expect("closure parses");
    let Statement::Let(binding) = &program.statements[0] else {
        panic!("expected let binding");
    };
    let Expr::Block(block) = binding.value.as_ref().expect("closure value") else {
        panic!("expected closure block");
    };
    assert_eq!(source_slice(source, block.params.fixed[0].range), "value");

    let source = "class Sample {\n  method(to value: Int) -> Int { value }\n}\n";
    let program = parse_source(source, 0).expect("class parses");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Method(method) = &class.members[0] else {
        panic!("expected method");
    };
    assert_eq!(source_slice(source, method.params[0].name_range.expect("authored local name")), "value");
    assert_eq!(source_slice(source, method.params[0].label_range.expect("external label")), "to");
}

#[test]
fn parser_retains_exact_written_declaration_and_method_reference_ranges() {
    let source = "class Sample {\n  _field\n}\n";
    let program = parse_source(source, 0).expect("field class parses");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Field(field) = &class.members[0] else {
        panic!("expected field");
    };
    assert_eq!(source_slice(source, field.name_range), "_field");

    let source = "receiver::method\n";
    let program = parse_source(source, 0).expect("associated lookup parses");
    let Statement::Expr {
        expr: Expr::AssociatedLookup(lookup),
        ..
    } = &program.statements[0]
    else {
        panic!("expected associated lookup");
    };
    let AssociatedMemberSyntax::Named(named) = &lookup.member else {
        panic!("expected named member");
    };
    assert_eq!(named.base, "method");

    let source = "data Shape {\n  Circle(radius: Float)\n}\n";
    let program = parse_source(source, 0).expect("variant enum parses");
    let Statement::Data(enum_def) = &program.statements[0] else {
        panic!("expected data");
    };
    let variant = &enum_def.cases().expect("cases")[0];
    assert_eq!(source_slice(source, variant.name_range), "Circle");
}

#[test]
fn associated_invoke_and_callable_reference_syntax() {
    let source = "receiver::method()\n";
    let program = parse_source(source, 0).expect("direct associated invoke parses");
    let Statement::Expr {
        expr: Expr::AssociatedInvoke(invoke),
        ..
    } = &program.statements[0]
    else {
        panic!("expected AssociatedInvoke");
    };
    assert_eq!(invoke.base, "method");
    assert!(invoke.args.is_empty());

    let source = "&receiver.method()\n";
    let program = parse_source(source, 0).expect("exact method reference parses");
    let Statement::Expr {
        expr: Expr::CallableReference(reference),
        ..
    } = &program.statements[0]
    else {
        panic!("expected CallableReference");
    };
    let telos_ast::ast::CallableReferenceTarget::Bound { member, .. } = &reference.target else {
        panic!("expected bound named target");
    };
    let telos_ast::ast::CallableReferenceMemberSyntax::Named { name, selector, .. } = member else {
        panic!("expected named member");
    };
    assert_eq!(name, "method");
    assert!(matches!(selector, telos_ast::ast::SelectorSpecSyntax::Exact(exact) if exact.slots.is_empty()));
}

#[test]
fn first_class_selector_pattern_is_distinct_from_exact_symbol() {
    let source = "let pattern = #name(...)\n";
    let program = parse_source(source, 0).expect("selector pattern parses");
    let Statement::Let(binding) = &program.statements[0] else {
        panic!("expected binding");
    };
    let Some(Expr::Symbol(symbol)) = &binding.value else {
        panic!("expected symbol expression");
    };
    assert!(matches!(symbol.kind, SymbolLiteralKind::Pattern(_)));
}

#[test]
fn unary_expression() {
    insta::assert_snapshot!(parse("not true"));
}

#[test]
fn return_statement() {
    insta::assert_snapshot!(parse("return 1"));
}

#[test]
fn interpolated_string_parses() {
    let result = parse_source("return \"\\(value)\"", 0);
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn interpolated_string_synthetic_getters_use_outer_range() {
    fn collect_sites(
        expr: &Expr,
        getters: &mut Vec<telos_common::range::SourceRange>,
        interpolation_sites: &mut Vec<telos_ast::ast::InterpolationSiteId>,
        source_properties: &mut Vec<(String, telos_common::range::SourceRange)>,
    ) {
        match expr {
            Expr::Binary(binary) => {
                collect_sites(&binary.left, getters, interpolation_sites, source_properties);
                collect_sites(&binary.right, getters, interpolation_sites, source_properties);
            }
            Expr::GetProperty(property) => {
                if property.property == "toString" {
                    assert_eq!(property.property_range, None);
                    getters.push(property.range);
                    interpolation_sites.push(property.interpolation_site.expect("synthetic getter has a syntax site"));
                } else if let Some(property_range) = property.property_range {
                    source_properties.push((property.property.name().unwrap().to_owned(), property_range));
                }
                collect_sites(&property.object, getters, interpolation_sites, source_properties);
            }
            _ => {}
        }
    }

    let source = "let value = \"prefix \\(pair.first): \\(other.second)\"\n";
    let program = parse_source(source, 0).expect("interpolated binding parses");
    let Statement::Let(binding) = &program.statements[0] else {
        panic!("expected binding");
    };
    let value = binding.value.as_ref().expect("interpolated initializer");
    let Expr::Binary(outer) = value else {
        panic!("expected concatenation expression");
    };
    let outer_range = outer.range;
    let mut getters = Vec::new();
    let mut interpolation_sites = Vec::new();
    let mut source_properties = Vec::new();
    collect_sites(value, &mut getters, &mut interpolation_sites, &mut source_properties);

    assert_eq!(getters.len(), 2);
    assert!(getters.iter().all(|range| *range == outer_range));
    assert_ne!(interpolation_sites[0], interpolation_sites[1]);
    assert_eq!(
        source.get(outer_range.start..outer_range.end),
        Some("\"prefix \\(pair.first): \\(other.second)\"")
    );

    assert_eq!(source_properties.len(), 2);
    let mut properties = source_properties
        .iter()
        .map(|(property, range)| (property.as_str(), source.get(range.start..range.end).expect("property range is source-backed")))
        .collect::<Vec<_>>();
    properties.sort_unstable();
    assert_eq!(properties, [("first", "first"), ("second", "second")]);
}

#[test]
fn symbol_name_literal_parses() {
    // selectors.md §2: `#move` parses to `Expr::Symbol(SymbolLiteralKind::Name)`.
    insta::assert_snapshot!(parse("let s = #move"));
}

#[test]
fn symbol_name_requires_hash_adjacency() {
    assert!(parse_source("let s = # move\n", 0).is_err());
}

#[test]
fn symbol_selector_literal_parses() {
    // `#move(_,to,duration)` parses to `Expr::Symbol(SymbolLiteralKind::Selector)`
    // carrying the ordered labels.
    insta::assert_snapshot!(parse("let s = #move(_,to,duration)"));
}

#[test]
fn symbol_selector_rejects_interior_positional() {
    assert!(parse_source("let s = #move(to,_)\n", 0).is_err());
}

#[test]
fn symbol_operator_forms_preserve_exact_spelling_and_explicit_shape() {
    for (source, expected) in [
        ("#+", SymbolLiteralKind::Name("+".into())),
        (
            "#+()",
            SymbolLiteralKind::Selector {
                name: "+".into(),
                labels: vec![],
            },
        ),
        (
            "#+(_) ",
            SymbolLiteralKind::Selector {
                name: "+".into(),
                labels: vec![None],
            },
        ),
        ("#*", SymbolLiteralKind::Name("*".into())),
        ("#**", SymbolLiteralKind::Name("**".into())),
        ("#***", SymbolLiteralKind::Name("***".into())),
    ] {
        let source = format!("let s = {source}\n");
        let program = parse_source(&source, 0).expect("symbol should parse");
        let Statement::Let(binding) = &program.statements[0] else {
            panic!("expected let")
        };
        let Some(Expr::Symbol(symbol)) = &binding.value else {
            panic!("expected symbol")
        };
        assert_eq!(format!("{:#?}", symbol.kind), format!("{expected:#?}"), "{source:?}");
    }
}

#[test]
fn symbol_operator_patterns_and_whitespace_are_structural() {
    for source in ["#+...", "#+(...)", "#+(_, ...)", "#method (_, _)", "#+ ()"] {
        let source = format!("let s = {source}\n");
        parse_source(&source, 0).expect("selector symbol should parse");
    }
    let program = parse_source("let s = #method(_, _)()\n", 0).expect("postfix call should parse");
    let Statement::Let(binding) = &program.statements[0] else {
        panic!("expected let")
    };
    let Some(Expr::MethodCall(call)) = &binding.value else {
        panic!("expected call")
    };
    assert_eq!(call.method, "call");
    assert!(matches!(call.object, Expr::Symbol(_)));
}

#[test]
fn symbol_punctuation_bang_rest_and_bracket_forms_parse() {
    for source in [
        "#!", "#?", "#?.", "#??", "#...", "#try!", "#try!(_)", "#a!", "#a!(_) ", "#*args", "#**args", "#***args", "#[_]", "#[_,_]", "#[x,y]", "#[...]",
    ] {
        let source = format!("let s = {source}\n");
        parse_source(&source, 0).expect("symbol form should parse");
    }
    parse_source("let s = #[...]=(_)\n", 0).expect("subscript pattern setter should parse");
    parse_source("let s = #\"!\"\n", 0).expect("quoted symbol should parse");
}

#[test]
fn multiple_statements() {
    insta::assert_snapshot!(parse("let x = 1\nlet y = 2"));
}

#[test]
fn multiple_statements_semicolon_separated() {
    // Companion to `multiple_statements`: the corpus also exercises
    // semicolon-separated statements on one line
    // (`tests/lang/lexical/lexical_multi_statement_semicolon.telos`).
    insta::assert_snapshot!(parse("writer.write(1); writer.write(2)"));
}

#[test]
fn comparison_operators_parse() {
    // Current-behavior snapshot for `< > <= >=` as parsed binary expressions
    // (the lexer-level tokenization is already pinned by
    // `comparison_operators` in `tests/lexer.rs`).
    insta::assert_snapshot!(parse("a < b\na > b\na <= b\na >= b"));
}

// --- Trailing newline / EOF handling (U0 / F10) ---

#[test]
fn trailing_newline_parses() {
    // A single statement followed by a trailing `\n` (the shape of virtually
    // every real `.telos` file) used to panic; it now parses to an AST.
    insta::assert_snapshot!(parse("let x = 1\n"));
}

#[test]
fn trailing_blank_lines_and_whitespace_parse() {
    // Leading/trailing blank lines and trailing spaces around a statement all
    // parse cleanly to the same single-statement program.
    insta::assert_snapshot!(parse("\n\nlet x = 1\n  \n"));
}

#[test]
fn empty_input_parses() {
    insta::assert_snapshot!(parse(""));
}

#[test]
fn whitespace_only_input_parses() {
    insta::assert_snapshot!(parse("\n  \n"));
}

#[test]
fn class_declaration_with_trailing_newline_parses() {
    // Companion to `class_declaration_current_limitation`: with a terminating
    // newline the compound `class` statement parses (the bare, newline-less
    // form remains a separate grammar gap).
    insta::assert_snapshot!(parse("class Point {}\n"));
}

#[test]
fn class_side_declarations_use_self_and_class_attribute_is_retired() {
    use telos_ast::ast::{ClassMember, MemberSideSyntax, PropertyBackingSyntax};

    let program = parse_source("class Counter {\n  Self.shared: Int = 0\n  Self.make() -> Counter = Counter()\n}\n", 0)
        .expect("Self-prefixed class-side declarations parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class declaration");
    };
    assert!(matches!(
        &class.members[0],
        ClassMember::StoredProperty(property)
            if property.side == MemberSideSyntax::Class
                && matches!(&property.backing, PropertyBackingSyntax::Implicit)
    ));
    assert!(matches!(
        &class.members[1],
        ClassMember::Method(method) if method.side == MemberSideSyntax::Class
    ));

    // `class` is a keyword, not an attribute name: the retired marker is an
    // ordinary parse error with no dedicated migration diagnostic.
    let error = parse_source("class Counter {\n  @class make() -> Counter { Counter() }\n}\n", 0).expect_err("the retired @class marker must be rejected");
    assert!(!error.to_string().contains("attr.retired"), "no migration diagnostic expected: {error}");
}

#[test]
fn record_literals_accept_trailing_commas() {
    let cases = [
        ("{ a: 1, }", false),
        ("{ **source, }", true),
        ("{\n  a: 1,\n}", false),
        ("{\n  **source,\n}", true),
    ];

    for (source, is_expansion) in cases {
        let program = parse_source(source, 0).unwrap_or_else(|err| panic!("{source:?} should parse: {err:?}"));
        let Statement::Expr {
            expr: Expr::RecordLiteral(record),
            ..
        } = &program.statements[0]
        else {
            panic!("{source:?} should produce a Record literal expression");
        };
        assert_eq!(record.entries.len(), 1, "{source:?} should keep one entry");
        assert_eq!(
            matches!(&record.entries[0], RecordLiteralEntry::Expansion { .. }),
            is_expansion,
            "{source:?} parsed wrong entry kind",
        );
    }
}

#[test]
fn bare_braces_are_records_across_expression_type_and_pattern_positions() {
    let source = r#"
const empty = {}
const record = { field: value }
const mapping = Map { field: value }
Person { field: value }
type Row = { field: Int }
match subject {
  { field: captured } => captured
  Map { #field: mapped } => mapped
}
"#;
    let program = parse_source(source, 0).expect("Record and explicit Map forms parse");

    let Statement::Let(empty) = &program.statements[0] else {
        panic!("expected an empty-record binding");
    };
    assert!(matches!(empty.value.as_ref(), Some(Expr::RecordLiteral(record)) if record.entries.is_empty()));

    let Statement::Let(record) = &program.statements[1] else {
        panic!("expected a record binding");
    };
    assert!(matches!(record.value.as_ref(), Some(Expr::RecordLiteral(_))));

    let Statement::Let(mapping) = &program.statements[2] else {
        panic!("expected a Map binding");
    };
    assert!(matches!(mapping.value.as_ref(), Some(Expr::MapLiteral(_))));

    let Statement::Expr {
        expr: Expr::RecordConstruction(construction),
        ..
    } = &program.statements[3]
    else {
        panic!("nominal `Person {{ ... }}` remains record construction");
    };
    assert_eq!(construction.target.root, "Person");

    let Statement::TypeDefinition(alias) = &program.statements[4] else {
        panic!("expected a structural type alias");
    };
    assert!(matches!(&alias.type_form_body().unwrap().expr, TypeAnnotationExpr::Record { .. }));

    let Statement::Expr {
        expr: Expr::Match(match_expr), ..
    } = &program.statements[5]
    else {
        panic!("expected a match expression");
    };
    assert!(matches!(&match_expr.arms[0].pattern, telos_ast::ast::Pattern::Record { .. }));
    assert!(matches!(&match_expr.arms[1].pattern, telos_ast::ast::Pattern::Map { .. }));
}

#[test]
fn record_pattern_remainder_is_terminal_and_map_patterns_are_explicit() {
    use telos_ast::ast::Pattern;

    let source = r#"
let { name, **rest } = person
let { name, **_ } = person
let { #name: value } = record
let Map { #name: value } = mapping
"#;
    let program = parse_source(source, 0).expect("Record remainder and explicit Map patterns parse");
    assert_eq!(program.statements.len(), 4);

    let Statement::Let(rest_binding) = &program.statements[0] else {
        panic!("expected a Record remainder binding");
    };
    assert!(matches!(
        &rest_binding.pattern,
        Pattern::Record { entries, rest: Some(rest), .. }
            if entries.len() == 1
                && entries[0].label() == Some("name")
                && matches!(
                    rest,
                    telos_ast::ast::RecordPatternRest::Capture { pattern, .. }
                        if matches!(pattern.as_ref(), Pattern::Name { name, .. } if name == "rest")
                )
    ));

    let Statement::Let(discard_binding) = &program.statements[1] else {
        panic!("expected a discarded Record remainder binding");
    };
    assert!(matches!(
        &discard_binding.pattern,
        Pattern::Record { rest: Some(rest), .. }
            if matches!(
                rest,
                telos_ast::ast::RecordPatternRest::Capture { pattern, .. }
                    if matches!(pattern.as_ref(), Pattern::Wildcard { .. })
            )
    ));

    let Statement::Let(bare_hash_binding) = &program.statements[2] else {
        panic!("expected a bare-brace Record pattern");
    };
    assert!(matches!(&bare_hash_binding.pattern, Pattern::Record { .. }));

    let Statement::Let(explicit_map_binding) = &program.statements[3] else {
        panic!("expected an explicit Map pattern");
    };
    assert!(matches!(&explicit_map_binding.pattern, Pattern::Map { .. }));

    for invalid in ["let { name, **rest, age } = person", "let { name, **rest, **other } = person"] {
        assert!(parse_source(invalid, 0).is_err(), "invalid remainder form should be rejected: {invalid}");
    }
}

#[test]
fn set_opener_parses_empty_and_populated_set_literals() {
    let source = "#{}\n#{1}\n#{1, 2, 3}\n#{*source}\n{}\n";
    let program = parse_source(source, 0).expect("Set and Record literal syntax parses");
    assert_eq!(program.statements.len(), 5);

    for (index, expected_entries) in [(0, 0), (1, 1), (2, 3)] {
        let Statement::Expr {
            expr: Expr::SetLiteral(set), ..
        } = &program.statements[index]
        else {
            panic!("statement {index} should be a Set literal");
        };
        assert_eq!(set.entries.len(), expected_entries);
        assert!(set.entries.iter().all(|entry| matches!(entry, SetLiteralEntry::Element { .. })));
    }

    let Statement::Expr {
        expr: Expr::SetLiteral(set), ..
    } = &program.statements[3]
    else {
        panic!("Set spread syntax remains represented for its targeted compiler rejection");
    };
    assert!(matches!(set.entries.as_slice(), [SetLiteralEntry::Expansion { .. }]));

    let Statement::Expr {
        expr: Expr::RecordLiteral(record),
        ..
    } = &program.statements[4]
    else {
        panic!("bare braces remain Record syntax");
    };
    assert!(record.entries.is_empty());
}

#[test]
fn old_braced_record_set_spelling_gets_targeted_migration_message() {
    let error = parse_display("#{name: value}\n");
    assert!(error.contains("structural Records use `{name: value}`"), "unexpected diagnostic: {error}");
    assert!(error.contains("`#{...}` is Set syntax"), "unexpected diagnostic: {error}");
}

#[test]
fn self_class_send_in_method_body_targets_class_object() {
    let program = parse_source("class Counter {\n  bump() -> Unit {\n    Self.bump()\n  }\n}\n", 0).expect("method body containing `Self.bump()` should parse");

    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class declaration");
    };
    let ClassMember::Method(method) = &class.members[0] else {
        panic!("expected method declaration");
    };
    let MemberBody::Block(stmts) = &method.body else {
        panic!("expected block body");
    };
    let Statement::Expr {
        expr: Expr::MethodCall(send), ..
    } = &stmts[0]
    else {
        panic!("expected `Self.bump()` send");
    };

    assert_eq!(send.method, "bump");
    assert!(matches!(send.object, Expr::SelfClass { .. }));
}

#[test]
fn class_keyword_at_module_level_is_a_bare_variable() {
    let program = parse_source("class.class\n", 0).expect("module-level `class.class` should parse");
    let Statement::Expr {
        expr: Expr::GetProperty(property),
        ..
    } = &program.statements[0]
    else {
        panic!("expected `class.class` property expression");
    };

    assert_eq!(property.property, "class");
    let Expr::Var { value, .. } = &property.object else {
        panic!("expected module-level `class` to remain a bare variable");
    };
    assert_eq!(value, "class");
}

// --- F9: parse errors render via `Display` instead of panicking ---

#[test]
fn error_display_is_not_a_panic() {
    // Exercises `SyntaxError`'s `Display` impl directly: a malformed program
    // must produce a readable one-line diagnostic (with a span), never `todo!()`.
    insta::assert_snapshot!(parse_display("let = "));
}

#[test]
fn error_display_trailing_garbage() {
    insta::assert_snapshot!(parse_display("1 + )"));
}

// --- Documented current limitations (expected to change; snapshots are TODOs) ---

#[test]
fn class_declaration_current_limitation() {
    // Full `class` declarations do not yet parse as a complete program: the
    // class rule wants a trailing newline while the program rule then expects a
    // further statement. When the grammar is fixed, this snapshot will flip to
    // an AST and should be renamed.
    insta::assert_snapshot!(parse("class Point {}"));
}

// --- Genuine syntax errors (pin the error shape) ---

#[test]
fn error_missing_expression() {
    insta::assert_snapshot!(parse("let x = "));
}

#[test]
fn error_unexpected_token() {
    insta::assert_snapshot!(parse("let = )"));
}

// --- Retired closure syntax diagnostics ---

#[test]
fn bare_brace_block_is_a_lexical_block_expression() {
    let program = parse_source("{ writer.write(\"hi\") }", 0).expect("bare braced block should parse");
    let Statement::Expr {
        expr: Expr::LexicalBlock(block),
        ..
    } = &program.statements[0]
    else {
        panic!("expected bare braced block to be a lexical block expression")
    };
    assert_eq!(block.body.len(), 1);
}

#[test]
fn braced_parameter_closure_is_rejected() {
    assert!(parse_source("{ x => x + 1 }", 0).is_err());
}

#[test]
fn arrow_closure_is_rejected() {
    assert!(parse_source("x => x + 1", 0).is_err());
}

#[test]
fn trailing_brace_closure_is_rejected() {
    assert!(parse_source("numbers.map { n => n * 2 }", 0).is_err());
}

#[test]
fn postfix_call_preserves_unqualified_call() {
    insta::assert_snapshot!(parse("f(1, 2)"));
}

// --- Iteration surface (U-ITER, ADR-0035 §2/§3) ---

#[test]
fn for_loop_over_list() {
    insta::assert_snapshot!(parse("for x in xs { writer.write(x) }"));
}

#[test]
fn for_loop_binding_and_iter_expression() {
    insta::assert_snapshot!(parse("for item in makeList(3) { total = total + item }"));
}

#[test]
fn for_parentheses_group_patterns_instead_of_wrapping_the_header() {
    let unwrapped = parse_source("for item in items {}", 0).expect("bare binding pattern should parse");
    let Statement::For(for_statement) = &unwrapped.statements[0] else {
        panic!("expected a for statement");
    };
    assert!(matches!(for_statement.lanes[0].pattern, Pattern::Name { .. }));

    let grouped = parse_source("for (item) in items {}", 0).expect("grouped binding pattern should parse");
    let Statement::For(for_statement) = &grouped.statements[0] else {
        panic!("expected a for statement");
    };
    assert!(matches!(for_statement.lanes[0].pattern, Pattern::Name { .. }));

    let tuple = parse_source("for (key, value) in entries {}", 0).expect("tuple pattern should parse");
    let Statement::For(for_statement) = &tuple.statements[0] else {
        panic!("expected a for statement");
    };
    assert!(matches!(for_statement.lanes[0].pattern, Pattern::Tuple { .. }));

    assert!(
        parse_source("for (item in items) {}", 0).is_err(),
        "parentheses cannot wrap an entire for header"
    );
}

#[test]
fn break_statement_parses() {
    insta::assert_snapshot!(parse("for x in xs { break }"));
}

#[test]
fn continue_statement_parses() {
    insta::assert_snapshot!(parse("for x in xs { continue }"));
}

#[test]
fn for_missing_in_is_error() {
    insta::assert_snapshot!(parse("for x xs { }"));
}

// --- `@` attributes (U-ANNOT-CONTRACTS, annotations-legality-grammar.md) ---

#[test]
fn requires_attribute_attaches_to_following_method() {
    // `@requires(...)` binds to the method immediately following it —
    // `MethodDef::attributes` carries the parsed `Attribute`, not yet
    // expanded (expansion is `telos-core`'s job, not the parser's).
    insta::assert_snapshot!(parse("class Point {\n  @requires(x > 0)\n  set(x: Int) -> Unit {\n    self.x = x\n  }\n}\n"));
}

#[test]
fn ensures_attribute_on_getter() {
    insta::assert_snapshot!(parse("class Point {\n  @ensures(__result >= 0)\n  magnitude -> Int {\n    return 1\n  }\n}\n"));
}

#[test]
fn bare_attribute_with_no_args_parses() {
    insta::assert_snapshot!(parse("class Point {\n  @pure\n  x -> Int {\n    return 1\n  }\n}\n"));
}

#[test]
fn multiple_attributes_attach_to_same_member_in_order() {
    insta::assert_snapshot!(parse(
        "class Point {\n  @requires(x > 0)\n  @requires(x < 100)\n  set(x: Int) -> Unit {\n    self.x = x\n  }\n}\n"
    ));
}

#[test]
fn standalone_invariant_diverts_to_class_invariants() {
    // DEC-ANNOT-B: `@invariant` alone has no following member — it lands in
    // `ClassDef::invariants`, not in any member's `attributes`.
    insta::assert_snapshot!(parse("class Point {\n  @invariant(x >= 0)\n\n  value -> Int {\n    return x\n  }\n}\n"));
}

#[test]
fn dangling_attribute_at_end_of_class_is_error() {
    // `@requires(...)` with nothing following it before `}` is `attr.dangling`.
    insta::assert_snapshot!(parse("class Point {\n  @requires(x > 0)\n}\n"));
}

// --- Declaration Grammar & Parameter Parser Verification ---

#[test]
fn parse_param_underscore_label_and_shorthand() {
    // 1. Position-only underscore value parameter
    let res = parse_source("class Foo {\n  bar(_ val: Int) -> Unit {}\n}\n", 0);
    assert!(res.is_ok(), "failed to parse `_ val`: {:?}", res.err());

    // 2. Labeled parameter `label value`
    let res = parse_source("class Foo {\n  move(to dest: Int, duration d: Int) -> Unit {}\n}\n", 0);
    assert!(res.is_ok(), "failed to parse `to dest`: {:?}", res.err());

    // 3. Labeled shorthand `label` (external name == local name)
    let res = parse_source("class Foo {\n  move(to: Int, duration: Int) -> Unit {}\n}\n", 0);
    assert!(res.is_ok(), "failed to parse label shorthand: {:?}", res.err());
}

#[test]
fn parse_setter_name_value() {
    let res = parse_source("class Foo {\n  width=(_ val) {\n    self.width = val\n  }\n}\n", 0);
    assert!(res.is_ok(), "failed to parse `width=(_ val)`: {:?}", res.err());
}

#[test]
fn parse_subscript_getter_and_setter() {
    // Getter: [_ index]
    let res = parse_source("class Foo {\n  [_ index: Int] -> Int {\n    return self.items[index]\n  }\n}\n", 0);
    assert!(res.is_ok(), "failed to parse subscript getter `[_ index]`: {:?}", res.err());

    // Setter: [_ index]=(_ value)
    let res = parse_source("class Foo {\n  [_ index: Int]=(_ val: Int) -> Unit {\n    self.items[index] = val\n  }\n}\n", 0);
    assert!(res.is_ok(), "failed to parse subscript setter `[_ index]=(_ val)`: {:?}", res.err());
}

#[test]
fn expression_bodies_allow_a_newline_after_where_clauses() {
    let source = r#"
class LinearUnit<K> {}
impl<K> LinearUnit<K> {
  const *<U>(_ other: U) -> UnitExpr where U |= UnitLike
    = other
}
"#;
    let program = parse_source(source, 0).expect("expression body after a where clause parses");
    let Statement::Impl(implementation) = &program.statements[1] else {
        panic!("expected impl");
    };
    assert!(
        matches!(implementation.members[0].behavior(), Some(telos_ast::ast::BehaviorMember::Method(method)) if matches!(method.body, MemberBody::Expression(_)))
    );
}

#[test]
fn index_accessors_accept_expression_bodies() {
    let source = r#"
class Foo {
  [_ index: Int] -> Int = index
  [_ index: Int]=(_ value: Dynamic) -> Dynamic = value
}
"#;
    let program = parse_source(source, 0).expect("index getter and setter expression bodies parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };

    assert!(matches!(&class.members[0], ClassMember::Index(index) if matches!(index.body, MemberBody::Expression(_))));
    assert!(matches!(&class.members[1], ClassMember::Index(index) if matches!(index.body, MemberBody::Expression(_))));
}

#[test]
fn bodyless_class_subscript_remains_rejected() {
    let res = parse_source("class Foo {\n  [_ index]\n}\n", 0);
    assert!(res.is_err(), "class/impl index members still require executable bodies");
}

#[test]
fn parse_rejects_legacy_label_colon_syntax() {
    let res = parse_source("class Foo {\n  move(to: Point) -> Unit {}\n}\n", 0);
    assert!(res.is_ok(), "to: Point should parse as typed parameter: {:?}", res.err());
}

#[test]
fn parse_rejects_positional_after_labeled_parameter() {
    let err = parse_display("class Foo {\n  move(to dest, _ other) {}\n}\n");
    assert!(
        err.contains("positional parameters must precede labeled parameters"),
        "unexpected error message: {err}"
    );
}

#[test]
fn parse_reserved_word_as_external_label_in_definition_and_call() {
    let res = parse_source("class Map {\n  insert(_ value: Int, for key: String) -> Unit {}\n}\n", 0);
    assert!(res.is_ok(), "failed to parse reserved external label `for key`: {:?}", res.err());

    let res = parse_source("Map().insert(1, for: 2)", 0);
    assert!(res.is_ok(), "failed to parse reserved call label `for:`: {:?}", res.err());
}

#[test]
fn parse_from_keyword_as_method_selector() {
    let res = parse_source("class Map {\n  from(_ record: Record) -> Record { record }\n}\nMap.from({})\n", 0);
    assert!(res.is_ok(), "`from` must remain usable as a method selector: {:?}", res.err());
}

#[test]
fn parse_in_keyword_as_method_selector() {
    let src = "class Q {\n  in(_ unit: Int) -> Int { unit }\n  observe<U>(_ unit: U) -> U { unit }\n}\nQ().in(3)\n";
    let program = parse_source(src, 0).expect("`in` must parse as a declared method name and after `.`");
    let Statement::Expr {
        expr: Expr::MethodCall(call), ..
    } = program.statements.last().expect("statement")
    else {
        panic!("expected a method call statement, got {:#?}", program.statements.last());
    };
    assert_eq!(call.method, "in");
}

#[test]
fn parse_in_keyword_as_generic_method_selector() {
    let res = parse_source("class Q {\n  in<U>(_ unit: U) -> U { unit }\n}\n", 0);
    assert!(res.is_ok(), "generic `in<U>(...)` method must parse: {:?}", res.err());
}

#[test]
fn parse_member_return_arrow_may_start_the_next_line() {
    for src in [
        "class A {\n  foo(_ x: Int)\n    -> Int { x }\n}\n",
        "class A {\n  *(_ x: Int)\n    -> Int { x }\n}\n",
        "class A {\n  *<R>(_ x: Int)\n    -> Int\n    where\n      R |= Foo\n  { x }\n}\n",
        "impl A {\n  foo(_ x: Int)\n    -> Int { x }\n}\n",
    ] {
        let program = parse_source(src, 0).unwrap_or_else(|err| panic!("continuation `->` must parse in {src:?}: {err:?}"));
        assert_eq!(program.statements.len(), 1, "member must not split into two statements: {src:?}");
    }
}

#[test]
fn parse_leading_arrow_still_cannot_start_a_member() {
    let err = parse_display("class A {\n  foo(_ x: Int) { x }\n    -> Int\n}\n");
    assert_ne!(err, "Ok", "a `->` after a complete member body must stay a syntax error");
}

#[test]
fn parse_in_keyword_selector_does_not_disturb_membership() {
    let res = parse_source("for x in xs { x }\n1 in xs\n1 not in xs\n", 0);
    assert!(res.is_ok(), "`in` as loop/membership operator must keep parsing: {:?}", res.err());
}

#[test]
fn parse_rejects_field_spelling_as_method_name() {
    let err = parse_display("class Foo {\n  _helper(_ value) { value }\n}\n");
    assert!(err.contains("method name"), "unexpected error message: {err}");
}

#[test]
fn parse_multiline_string_literal_into_ast() {
    let src = "return \"\"\"\n    first\n    second\n    \"\"\"\n";
    let program = parse_source(src, 0).expect("should parse");
    let Statement::Return(ReturnStatement {
        value: Some(Expr::String { value: s, .. }),
        ..
    }) = &program.statements[0]
    else {
        panic!("expected Expr::String, got {:#?}", program.statements[0]);
    };
    assert_eq!(s, "first\nsecond");
}

#[test]
fn parse_multiline_string_interpolation_into_ast() {
    let src = "return \"\"\"\n    hello \\(name)\n    \"\"\"\n";
    let program = parse_source(src, 0).expect("should parse");
    // Should lower to String concatenation
    match &program.statements[0] {
        Statement::Return(ReturnStatement {
            value: Some(Expr::Binary(..)), ..
        }) => {}
        other => panic!("expected lowered binary Expr for interpolation, got {other:#?}"),
    }
}

// --- Modules v1 Syntax and Metadata Tests ---

#[test]
fn parse_whole_module_imports() {
    let src = "import geometry.point\nimport geometry.point as point_module\nimport .point\nimport ..units as units\n";
    let program = parse_source(src, 0).expect("whole-module imports should parse");
    assert_eq!(program.preamble.dependencies.len(), 4);
    assert_eq!(program.statements.len(), 0);
}

#[test]
fn parse_selective_imports() {
    let src = "from geometry.point import Point, distance\nfrom geometry.point import Point as P, distance as dist\nfrom geometry.point import (\n    Point,\n    distance,\n    origin as default_origin,\n)\n";
    let program = parse_source(src, 0).expect("selective imports should parse");
    assert_eq!(program.preamble.dependencies.len(), 3);
}

#[test]
fn parse_exports_and_reexports() {
    let src = "export Point from .point\nexport cartesian_point as Point from .cartesian\nexport (\n    Point,\n    origin,\n    distance as point_distance,\n) from .point\n\nclass LocalClass {}\nexport LocalClass\nexport (LocalClass,)\n";
    let program = parse_source(src, 0).expect("exports and reexports should parse");
    assert_eq!(program.preamble.dependencies.len(), 3);
    assert_eq!(program.statements.len(), 3); // Class + 2 local Export statements
}

#[test]
fn parse_expose_declarations() {
    let src = "expose .point\nexpose .shapes\n";
    let program = parse_source(src, 0).expect("expose declarations should parse");
    assert_eq!(program.preamble.dependencies.len(), 2);
}

#[test]
fn parse_module_metadata_header() {
    let src = "@! documentation(\"Parser implementation\")\n@! stability(#experimental)\n@! tags((\"parser\", \"internal\"))\n@! config(mode: \"strict\", version: 1)\n\nimport .tokens\n";
    let program = parse_source(src, 0).expect("metadata header should parse");
    assert_eq!(program.preamble.metadata.len(), 4);
    assert_eq!(program.preamble.metadata[0].name, "documentation");
    assert_eq!(program.preamble.metadata[1].name, "stability");
    assert_eq!(program.preamble.dependencies.len(), 1);
}

#[test]
fn braced_module_metadata_literals_remain_records() {
    let program = parse_source("@! schema({ fields: { name: \"Ada\" }, empty: {} })\n", 0).expect("braced metadata records parse");
    let arguments = &program.preamble.metadata[0].arguments;
    let [MetadataLiteral::Record(fields)] = arguments.as_slice() else {
        panic!("braced metadata argument should be a Record: {arguments:#?}");
    };
    assert_eq!(fields.len(), 2);
    assert!(matches!(fields[0].1, MetadataLiteral::Record(_)));
    assert!(matches!(fields[1].1, MetadataLiteral::Record(ref empty) if empty.is_empty()));
}

#[test]
fn parse_rejects_physical_string_import() {
    let err = parse_display("import \"geometry/point\" as Point\n");
    assert!(err.contains("physical string imports `import \"...\"` have been retired"), "unexpected: {err}");
}

#[test]
fn parse_rejects_import_outside_preamble() {
    let err = parse_display("const x = 1\nimport .config\n");
    assert!(
        err.contains("static `import` declarations must appear in the module dependency preamble"),
        "unexpected: {err}"
    );
}

#[test]
fn parse_rejects_atbang_outside_header() {
    let err = parse_display("import .config\n@! stability(#stable)\n");
    assert!(
        err.contains("@! attributes must appear at the top of the file before imports"),
        "unexpected: {err}"
    );
}

#[test]
fn parse_rejects_invalid_expose_syntax() {
    let err1 = parse_display("expose ..foo\n");
    assert!(err1.contains("expose operand cannot ascend"), "unexpected: {err1}");

    let err2 = parse_display("expose .shapes.circle\n");
    assert!(err2.contains("must be a single immediate child segment"), "unexpected: {err2}");
}

#[test]
fn parse_membership_operators() {
    // 1. in
    let p1 = parse_source("x in y\n", 0).expect("x in y should parse");
    match &p1.statements[0] {
        Statement::Expr { expr: Expr::Membership(m), .. } => {
            assert!(!m.negated);
            assert!(matches!(m.left, Expr::Var { .. }));
            assert!(matches!(m.right, Expr::Var { .. }));
        }
        other => panic!("expected Membership, got {other:?}"),
    }

    // 2. not in
    let p2 = parse_source("x not in y\n", 0).expect("x not in y should parse");
    match &p2.statements[0] {
        Statement::Expr { expr: Expr::Membership(m), .. } => {
            assert!(m.negated);
            assert!(matches!(m.left, Expr::Var { .. }));
            assert!(matches!(m.right, Expr::Var { .. }));
        }
        other => panic!("expected Membership negated, got {other:?}"),
    }

    // 3. is in
    let p3 = parse_source("x is in ys\n", 0).expect("x is in ys should parse");
    match &p3.statements[0] {
        Statement::Expr {
            expr: Expr::IsMembership(m), ..
        } => {
            assert!(!m.strict);
            assert!(!m.negated);
        }
        other => panic!("expected IsMembership, got {other:?}"),
    }

    // 4. is! in
    let p4 = parse_source("x is! in ys\n", 0).expect("x is! in ys should parse");
    match &p4.statements[0] {
        Statement::Expr {
            expr: Expr::IsMembership(m), ..
        } => {
            assert!(m.strict);
            assert!(!m.negated);
        }
        other => panic!("expected IsMembership strict, got {other:?}"),
    }

    // 5. is not in
    let p5 = parse_source("x is not in ys\n", 0).expect("x is not in ys should parse");
    match &p5.statements[0] {
        Statement::Expr {
            expr: Expr::IsMembership(m), ..
        } => {
            assert!(!m.strict);
            assert!(m.negated);
        }
        other => panic!("expected IsMembership negated, got {other:?}"),
    }

    // 6. is! not in
    let p6 = parse_source("x is! not in ys\n", 0).expect("x is! not in ys should parse");
    match &p6.statements[0] {
        Statement::Expr {
            expr: Expr::IsMembership(m), ..
        } => {
            assert!(m.strict);
            assert!(m.negated);
        }
        other => panic!("expected IsMembership strict negated, got {other:?}"),
    }
}

#[test]
fn parse_membership_precedence() {
    let p = parse_source("a + b in c * d\n", 0).expect("should parse");
    match &p.statements[0] {
        Statement::Expr { expr: Expr::Membership(m), .. } => {
            assert!(matches!(m.left, Expr::Binary(..)));
            assert!(matches!(m.right, Expr::Binary(..)));
        }
        other => panic!("expected Membership with binary operands, got {other:?}"),
    }
}

#[test]
fn parse_membership_errors_and_non_chaining() {
    let err1 = parse_display("x in not y\n");
    assert!(err1.contains("did you mean `not in`?"), "unexpected: {err1}");

    let err2 = parse_display("x is in not y\n");
    assert!(err2.contains("did you mean `is not in` or `is! not in`?"), "unexpected: {err2}");

    let err3 = parse_display("a in b in c\n");
    assert!(err3.contains("chained"), "unexpected: {err3}");

    let err4 = parse_display("a is in xs is in ys\n");
    assert!(err4.contains("chained"), "unexpected: {err4}");
}

#[test]
fn parse_operator_property_on_number() {
    let p1 = parse_source("5.-\n", 0).expect("5.- should parse");
    match &p1.statements[0] {
        Statement::Expr {
            expr: Expr::GetProperty(g), ..
        } => {
            assert_eq!(g.property, "-");
            assert!(matches!(g.object, Expr::Int { .. }));
        }
        other => panic!("expected GetProperty, got {other:?}"),
    }

    let p2 = parse_source("5.-()\n", 0).expect("5.-() should parse");
    match &p2.statements[0] {
        Statement::Expr { expr: Expr::MethodCall(m), .. } => {
            assert_eq!(m.method, "-");
            assert!(m.args.is_empty());
            assert!(matches!(m.object, Expr::Int { .. }));
        }
        other => panic!("expected MethodCall, got {other:?}"),
    }

    let p3 = parse_source("5.+()\n", 0).expect("5.+() should parse");
    match &p3.statements[0] {
        Statement::Expr { expr: Expr::MethodCall(m), .. } => {
            assert_eq!(m.method, "+");
            assert!(m.args.is_empty());
            assert!(matches!(m.object, Expr::Int { .. }));
        }
        other => panic!("expected MethodCall, got {other:?}"),
    }
}

#[test]
fn parse_membership_range_precedence() {
    let p1 = parse_source("5 in 1..=5\n", 0).expect("5 in 1..=5 should parse");
    match &p1.statements[0] {
        Statement::Expr { expr: Expr::Membership(m), .. } => {
            assert!(matches!(m.left, Expr::Int { .. }));
            match &m.right {
                Expr::Range(r) => {
                    assert!(r.upper_inclusive);
                    assert!(matches!(r.lower.as_ref().unwrap(), Expr::Int { .. }));
                    assert!(matches!(r.upper.as_ref().unwrap(), Expr::Int { .. }));
                }
                other => panic!("expected Range on RHS of in, got {other:?}"),
            }
        }
        other => panic!("expected Membership, got {other:?}"),
    }

    let p2 = parse_source("5 in 1..5\n", 0).expect("5 in 1..5 should parse");
    match &p2.statements[0] {
        Statement::Expr { expr: Expr::Membership(m), .. } => {
            assert!(matches!(m.left, Expr::Int { .. }));
            match &m.right {
                Expr::Range(r) => {
                    assert!(!r.upper_inclusive);
                }
                other => panic!("expected Range on RHS of in, got {other:?}"),
            }
        }
        other => panic!("expected Membership, got {other:?}"),
    }
}

#[test]
fn parse_type_syntax_generic_class_and_token_fission() {
    let p = parse_source("class Container<+T> is Super<List<T>> where T <: Object {}\n", 0).expect("generic class with >> token fission should parse");
    let Statement::Class(class) = &p.statements[0] else { panic!() };
    assert_eq!(class.name, "Container");
    assert_eq!(class.generic_parameters.len(), 1);
    assert_eq!(class.generic_parameters[0].name, "T");
    assert_eq!(class.generic_parameters[0].variance, VarianceSyntax::Covariant);

    let superclass = class.superclass.as_ref().expect("superclass");
    match &superclass.expr {
        TypeAnnotationExpr::Application { origin, arguments, .. } => {
            let sym = origin.origin_symbol_ref().expect("symbol");
            assert_eq!(sym.root, "Super");
            assert_eq!(arguments.len(), 1);
            match &arguments[0].as_single().expect("ordinary generic argument").expr {
                TypeAnnotationExpr::Application {
                    origin: inner_orig,
                    arguments: inner_args,
                    ..
                } => {
                    let inner_sym = inner_orig.origin_symbol_ref().expect("symbol");
                    assert_eq!(inner_sym.root, "List");
                    assert_eq!(inner_args.len(), 1);
                }
                other => panic!("expected nested application, got {other:?}"),
            }
        }
        other => panic!("expected Application, got {other:?}"),
    }

    let where_clause = class.where_clause.as_ref().expect("where clause");
    assert_eq!(where_clause.constraints.len(), 1);
    match &where_clause.constraints[0] {
        GenericConstraintSyntax::Subtype { lower, upper, .. } => {
            assert_eq!(lower.origin_symbol_ref().unwrap().root, "T");
            assert_eq!(upper.origin_symbol_ref().unwrap().root, "Object");
        }
        other => panic!("expected subtype constraint, got {other:?}"),
    }
}

#[test]
fn parse_type_pack_syntax_is_lane_aware() {
    let source = r#"
class Positional<*Ts> {}
class Labeled<**Ls> {}
class Complete<***P> {}
type AddHead<*Ts> = (Int, *Ts)
type Fn<*Ps> = (*Ps,) -> Bool
"#;

    let program = parse_source(source, 0).expect("variadic generic binders and type pack expansions should parse");

    for (statement, (expected_mode, expected_operator)) in program.statements[..3].iter().zip([
        (ExpansionMode::Positional, "*"),
        (ExpansionMode::Labeled, "**"),
        (ExpansionMode::Complete, "***"),
    ]) {
        let Statement::Class(class) = statement else {
            panic!("expected class declaration")
        };
        let parameter = &class.generic_parameters[0];
        assert_eq!(parameter.mode, Some(expected_mode));
        assert_eq!(source_slice(source, parameter.mode_range.expect("operator range")), expected_operator);
    }

    let Statement::TypeDefinition(add_head) = &program.statements[3] else {
        panic!("expected AddHead alias")
    };
    let TypeAnnotationExpr::Tuple { elements, .. } = &add_head.type_form_body().unwrap().expr else {
        panic!("expected tuple alias body")
    };
    assert!(matches!(elements[1], TypeTupleItem::Expansion(ref expansion) if expansion.mode == ExpansionMode::Positional));

    let Statement::TypeDefinition(callable) = &program.statements[4] else {
        panic!("expected Fn alias")
    };
    let TypeAnnotationExpr::Callable { parameters, .. } = &callable.type_form_body().unwrap().expr else {
        panic!("expected callable alias body")
    };
    assert!(matches!(parameters[0], TypeCallableItem::Expansion(ref expansion) if expansion.mode == ExpansionMode::Positional));

    let application = parse_source("type Applied<P> = Target<*P>\n", 0).expect("generic expansion parses");
    let Statement::TypeDefinition(alias) = &application.statements[0] else {
        panic!("expected type alias")
    };
    let TypeAnnotationExpr::Application { arguments, .. } = &alias.type_form_body().unwrap().expr else {
        panic!("expected generic application")
    };
    assert!(matches!(arguments[0], GenericArgumentSyntax::Expansion(ref expansion) if expansion.mode == ExpansionMode::Positional));
}

#[test]
fn parse_compact_type_lambda_as_generic_argument() {
    let program = parse_source("type M<E> = Monad<<X> =>> Either<E, X>>\n", 0).expect("compact type-lambda generic argument should parse");
    let Statement::TypeDefinition(alias) = &program.statements[0] else {
        panic!("expected type alias");
    };

    let TypeAnnotationExpr::Application { arguments, .. } = &alias.type_form_body().unwrap().expr else {
        panic!("expected outer type application");
    };
    assert_eq!(arguments.len(), 1);

    let TypeAnnotationExpr::TypeLambda { parameters, body, .. } = &arguments[0].as_single().expect("ordinary generic argument").expr else {
        panic!("expected type-lambda argument");
    };
    assert_eq!(parameters.len(), 1);
    assert_eq!(parameters[0].name, "X");
    assert!(matches!(body.expr, TypeAnnotationExpr::Application { .. }));
}

#[test]
fn parse_compact_type_lambda_as_value_type_application() {
    let program = parse_source("let m = Monad<<X> =>> Either<E, X>>\n", 0).expect("compact value-space type application should parse");
    let Statement::Let(binding) = &program.statements[0] else {
        panic!("expected let binding");
    };
    let Some(Expr::TypeForm(application)) = binding.value.as_ref() else {
        panic!("expected type-form value");
    };
    let TypeAnnotationExpr::Application { arguments, .. } = &application.expr else {
        panic!("expected outer type application");
    };
    assert!(matches!(
        arguments[0].as_single().expect("ordinary generic argument").expr,
        TypeAnnotationExpr::TypeLambda { .. }
    ));
}

#[test]
fn compact_shift_tokens_remain_binary_operators_outside_type_application() {
    let program = parse_source("let left = 8<<1\nlet right = 8>>1\nlet chain = 8<<1>>2\n", 0).expect("compact shift operators should parse");

    let Statement::Let(left) = &program.statements[0] else {
        panic!("expected left-shift binding");
    };
    let Some(Expr::Binary(left_binary)) = left.value.as_ref() else {
        panic!("expected left-shift expression");
    };
    assert!(matches!(left_binary.op, telos_ast::ast::BinaryOp::ShiftLeft));

    let Statement::Let(right) = &program.statements[1] else {
        panic!("expected right-shift binding");
    };
    let Some(Expr::Binary(right_binary)) = right.value.as_ref() else {
        panic!("expected right-shift expression");
    };
    assert!(matches!(right_binary.op, telos_ast::ast::BinaryOp::ShiftRight));

    let Statement::Let(chain) = &program.statements[2] else {
        panic!("expected shift chain binding");
    };
    let Some(Expr::Binary(chain_binary)) = chain.value.as_ref() else {
        panic!("expected shift chain expression");
    };
    assert!(matches!(chain_binary.left, Expr::Binary(_)));
    assert!(matches!(chain_binary.op, telos_ast::ast::BinaryOp::ShiftRight));
}

#[test]
fn parse_type_alias_and_type_precedence() {
    let p = parse_source("type Callback<T> = (T) -> String | None\n", 0).expect("type alias with callable and union should parse");
    let Statement::TypeDefinition(alias) = &p.statements[0] else { panic!() };
    assert_eq!(alias.name, "Callback");
    assert_eq!(alias.parameters.len(), 1);
    match &alias.type_form_body().unwrap().expr {
        TypeAnnotationExpr::Callable { parameters, result, .. } => {
            assert_eq!(parameters.len(), 1);
            match &result.expr {
                TypeAnnotationExpr::Union { members, .. } => {
                    assert_eq!(members.len(), 2);
                }
                other => panic!("expected Union on RHS of callable, got {other:?}"),
            }
        }
        other => panic!("expected Callable, got {other:?}"),
    }
}

#[test]
fn parse_static_alias_result_domain() {
    let p = parse_source("type DefaultShape: Shape = Shape\n", 0).expect("static alias result domain should parse");
    let Statement::TypeDefinition(alias) = &p.statements[0] else { panic!() };
    assert!(
        matches!(alias.result_kind(), Some(ClassifierSyntax::Form(ref form)) if matches!(&form.expr, TypeAnnotationExpr::Reference(reference) if reference.leaf_name() == "Shape"))
    );
}

#[test]
fn parse_structural_record_types() {
    let p = parse_source("type UserRow<**R> = { name: String, age: Int, **R }\n", 0).expect("structural record type with row tail should parse");
    let Statement::TypeDefinition(alias) = &p.statements[0] else { panic!() };
    match &alias.type_form_body().unwrap().expr {
        TypeAnnotationExpr::Record { fields, tail, .. } => {
            assert_eq!(fields.len(), 2);
            assert_eq!(fields[0].name(), Some("name"));
            assert_eq!(fields[1].name(), Some("age"));
            assert!(matches!(tail.as_ref().unwrap(), telos_ast::ast::RecordRowTailSyntax::Captured(tail) if tail.name == "R"));
        }
        other => panic!("expected Record, got {other:?}"),
    }

    let p2 = parse_source("type OptRecord = { name: String, age?: Int, ... }\n", 0).expect("optional field and anonymous unconstrained remainder should parse");
    let Statement::TypeDefinition(alias2) = &p2.statements[0] else { panic!() };
    match &alias2.type_form_body().unwrap().expr {
        TypeAnnotationExpr::Record { fields, tail, .. } => {
            assert_eq!(fields.len(), 2);
            assert_eq!(fields[0].name(), Some("name"));
            assert!(!fields[0].optional);
            assert_eq!(fields[1].name(), Some("age"));
            assert!(fields[1].optional);
            assert!(matches!(
                tail.as_ref().unwrap(),
                telos_ast::ast::RecordRowTailSyntax::Anonymous(telos_ast::ast::AnonymousRecordRemainderSyntax::Unconstrained(_))
            ));
        }
        other => panic!("expected Record, got {other:?}"),
    }

    let p3 = parse_source("type TypedRemRecord = { name: String, **: Int }\n", 0).expect("typed record remainder should parse");
    let Statement::TypeDefinition(alias3) = &p3.statements[0] else { panic!() };
    match &alias3.type_form_body().unwrap().expr {
        TypeAnnotationExpr::Record { fields, tail, .. } => {
            assert_eq!(fields.len(), 1);
            assert!(matches!(
                tail.as_ref().unwrap(),
                telos_ast::ast::RecordRowTailSyntax::Anonymous(telos_ast::ast::AnonymousRecordRemainderSyntax::TypedValue { .. })
            ));
        }
        other => panic!("expected Record, got {other:?}"),
    }

    let p4 = parse_source("type RemTuple = (Int, *: Float, opt: String, **: Bool)\n", 0).expect("tuple with remainders should parse");
    let Statement::TypeDefinition(alias4) = &p4.statements[0] else { panic!() };
    match &alias4.type_form_body().unwrap().expr {
        TypeAnnotationExpr::Tuple { elements, .. } => {
            assert_eq!(elements.len(), 4);
            assert!(matches!(&elements[0], telos_ast::ast::TypeTupleItem::Element(el) if el.label.is_none()));
            assert!(matches!(&elements[1], telos_ast::ast::TypeTupleItem::Remainder(rem) if rem.mode == telos_ast::ast::RemainderLaneMode::Positional));
            assert!(matches!(&elements[2], telos_ast::ast::TypeTupleItem::Element(el) if el.label.as_deref() == Some("opt")));
            assert!(matches!(&elements[3], telos_ast::ast::TypeTupleItem::Remainder(rem) if rem.mode == telos_ast::ast::RemainderLaneMode::Labeled));
        }
        other => panic!("expected Tuple, got {other:?}"),
    }

    assert!(parse_source("type BadTuple = (opt?: String)\n", 0).is_err());
    assert!(parse_source("type BadTuple = (Int?)\n", 0).is_err());
}

#[test]
fn parse_kind_expressions_and_higher_kinded_binders() {
    let p = parse_source("type Functor<F: Type -> Type> = F\n", 0).expect("kind annotation on generic parameter should parse");
    let Statement::TypeDefinition(alias) = &p.statements[0] else { panic!() };
    let generic_params = alias.generic_parameters();
    let param = &generic_params[0];
    assert_eq!(param.name, "F");
    match param.kind.as_ref().expect("kind") {
        ClassifierSyntax::Arrow { parameters, result, .. } => {
            assert_eq!(parameters.len(), 1);
            assert_eq!(parameters[0].classifier.bare_name(), Some("Type"));
            assert_eq!(result.bare_name(), Some("Type"));
        }
        other => panic!("expected Arrow kind, got {other:?}"),
    }
}

#[test]
fn parse_expansion_binders_with_explicit_semantic_kinds_and_defaulted_modes() {
    let source = "type Packs<*Ts, **Fs, **Ls: LabeledTypePack, **Rs: RecordFields, ***Es: CompleteTypePack> = Type\n";
    let p = parse_source(source, 0).expect("pack binders should parse");
    let Statement::TypeDefinition(alias) = &p.statements[0] else { panic!() };
    let generic_params = alias.generic_parameters();
    assert_eq!(generic_params.len(), 5);
    assert_eq!(generic_params[0].mode, Some(ExpansionMode::Positional));
    assert_eq!(generic_params[1].mode, Some(ExpansionMode::Labeled));
    assert_eq!(generic_params[1].kind, None);
    assert!(generic_params[2].kind.as_ref().and_then(|kind| kind.bare_name()) == Some("LabeledTypePack"));
    assert!(generic_params[3].kind.as_ref().and_then(|kind| kind.bare_name()) == Some("RecordFields"));
    assert_eq!(generic_params[4].mode, Some(ExpansionMode::Complete));
    assert!(generic_params[4].kind.as_ref().and_then(|kind| kind.bare_name()) == Some("CompleteTypePack"));
}

#[test]
fn record_row_type_tail_requires_explicit_double_asterisk() {
    let old_tail = parse_display("type Old<R> = { name: String, | R }\n");
    assert!(old_tail.contains("record row tails use `**R`"), "unexpected diagnostic: {old_tail}");
    assert!(parse_source("type Current<**R> = { name: String, **R }\n", 0).is_ok());
    // Note: labeled generic arguments (`Record<name: String>`, `Product<Int, String, flag: Bool>`)
    // parse context-free in `parse_generic_argument` (supporting `Pack<...>` entries) and are
    // validated in semantic analysis rather than at parse time.
}

#[test]
fn parse_explicit_pack_application_forms() {
    let source = concat!(
        "type Positional = Foo<*(Int, String)>\n",
        "type Labeled = Foo<**{ name: String }>\n",
        "type Complete = Foo<***(Int, String, flag: Bool)>\n",
        "type BoundPositional<*Ts> = Foo<*Ts>\n",
        "type BoundLabeled<**Fs> = Foo<**Fs>\n",
        "type BoundComplete<***Es> = Foo<***Es>\n",
    );
    parse_source(source, 0).expect("all explicit pack-application forms should parse");
}

#[test]
fn pack_type_remainder() {
    let source = concat!(
        "type P1 = Pack<*: Int>\n",
        "type P2 = Pack<**: String>\n",
        "type P3 = Pack<***: Bool>\n",
        "type P4 = Pack<*: ...>\n",
        "type P5 = Pack<**: ...>\n",
        "type P6 = Pack<***: ...>\n",
    );
    let p = parse_source(source, 0).expect("all typed and unconstrained pack remainder forms should parse");
    assert_eq!(p.statements.len(), 6);
}

#[test]
fn parse_named_static_domain_binder_kind() {
    let p = parse_source("data Tensor<T: Type, S: Shape>()\n", 0).expect("named static-domain binder should parse");
    let Statement::Data(data) = &p.statements[0] else { panic!() };
    assert!(
        matches!(data.generic_parameters[1].kind.as_ref(), Some(ClassifierSyntax::Form(form)) if matches!(&form.expr, TypeAnnotationExpr::Reference(reference) if reference.leaf_name() == "Shape"))
    );
}

#[test]
fn data_tuple_shape_accepts_a_defaulted_value_property_body() {
    let source = "data Version(major: Int) { other: Int = 10 }\n";
    let program = parse_source(source, 0).expect("data declaration with a defaulted value property should parse");
    let [Statement::Data(data)] = program.statements.as_slice() else {
        panic!("expected one data declaration, got {:?}", program.statements);
    };

    assert_eq!(data.name, "Version");
    let declaration = &source[data.range.start..data.range.end];
    assert!(
        declaration.contains("other: Int = 10"),
        "the declaration range should include its value property body: {declaration:?}"
    );
}

#[test]
fn parse_associated_static_domain_kind_as_type_form() {
    let p = parse_source("data Holder<T: Container<Int>::State>()\n", 0).expect("associated static-domain kind should use an ordinary type form");
    let Statement::Data(data) = &p.statements[0] else { panic!() };
    let Some(ClassifierSyntax::Form(form)) = data.generic_parameters[0].kind.as_ref() else {
        panic!("expected a static-domain kind form");
    };
    assert!(matches!(form.expr, TypeAnnotationExpr::ExactEnumCase { ref variant_name, .. } if variant_name == "State"));
}

#[test]
fn parse_type_lambda_expression() {
    let p = parse_source("let t = <T> =>> List<T>\n", 0).expect("type lambda expression should parse");
    let Statement::Let(let_stmt) = &p.statements[0] else { panic!() };
    match let_stmt.value.as_ref().unwrap() {
        Expr::TypeForm(ann) => match &ann.expr {
            TypeAnnotationExpr::TypeLambda { parameters, body, .. } => {
                assert_eq!(parameters.len(), 1);
                assert_eq!(parameters[0].name, "T");
                assert!(matches!(body.expr, TypeAnnotationExpr::Application { .. }));
            }
            other => panic!("expected TypeLambda, got {other:?}"),
        },
        other => panic!("expected Expr::TypeForm, got {other:?}"),
    }
}

#[test]
fn parse_type_syntax_diagnostics_and_recovery() {
    // 1. Variance on method binder is rejected
    let res1 = parse_with_recovery("class Foo { bar<+T>() {} }\n", 0);
    assert!(res1.errors.iter().any(|e| match &e.kind {
        SyntaxErrorKind::Message(msg) => msg.contains("variance marker '+' only permitted on nominal"),
        _ => false,
    }));

    // 2. Inline subtype and conformance bounds are accepted as binder sugar.
    let parsed = parse_source("class Foo<T <: Int, U |= Eq + Hash> {}\n", 0).expect("inline bounds should parse");
    let Statement::Class(class) = &parsed.statements[0] else {
        panic!("expected class");
    };
    assert!(matches!(
        class.generic_parameters[0].bounds.as_slice(),
        [GenericParameterBoundSyntax::Subtype { .. }]
    ));
    assert!(matches!(
        class.generic_parameters[1].bounds.as_slice(),
        [GenericParameterBoundSyntax::Conforms { bounds, .. }] if bounds.len() == 2
    ));

    // 3. Finite set constraint is rejected
    let res3 = parse_with_recovery("class Foo<T> where T in (A, B) {}\n", 0);
    assert!(res3.errors.iter().any(|e| match &e.kind {
        SyntaxErrorKind::Message(msg) => msg.contains("finite exact-set constraint"),
        _ => false,
    }));
}

#[test]
fn impl_generic_method_accepts_where_on_line_after_nested_return_type() {
    let source = r#"
impl<T, E> Result<T, E> {
    transpose<U>() -> Option<Result<U, E>>
        where T == Option<U>
    {
    }
}
"#;

    let program = parse_source(source, 0).expect("generic impl method with multiline where clause should parse");

    let Statement::Impl(result) = &program.statements[0] else {
        panic!("expected impl");
    };

    assert_eq!(result.members.len(), 1);

    let telos_ast::ast::ImplMember::Behavior(telos_ast::ast::BehaviorMember::Method(method)) = &result.members[0] else {
        panic!("expected impl method");
    };

    assert_eq!(method.name, "transpose");
    assert_eq!(method.generic_parameters.len(), 1);

    let where_clause = method.where_clause.as_ref().expect("expected method where clause");

    assert_eq!(where_clause.constraints.len(), 1);

    assert!(
        matches!(&where_clause.constraints[0], GenericConstraintSyntax::Equivalent { .. }),
        "expected equivalence constraint"
    );

    assert!(matches!(&method.body, MemberBody::Block(_)), "expected braced method body");
}

#[test]
fn newline_after_nested_return_type_still_terminates_declaration_only_method() {
    let source = r#"
class Example {
    first<T>() -> Option<Result<T, Error>>
    second() -> Int {
        1
    }
}
"#;

    let program = parse_source(source, 0).expect("declaration-only method followed by method should parse");

    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };

    assert_eq!(class.members.len(), 2);

    let ClassMember::Method(first) = &class.members[0] else {
        panic!("expected first method");
    };

    let ClassMember::Method(second) = &class.members[1] else {
        panic!("expected second method");
    };

    assert!(matches!(first.body, MemberBody::Declaration));
    assert!(matches!(second.body, MemberBody::Block(_)));
}

#[test]
fn method_body_may_follow_nested_return_type_on_next_line() {
    let source = r#"
class Example {
    compute() -> Option<Result<Int, Error>>
    {
        1
    }
}
"#;

    let program = parse_source(source, 0).expect("body after nested generic return type should parse");

    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };

    let ClassMember::Method(method) = &class.members[0] else {
        panic!("expected method");
    };

    assert!(matches!(method.body, MemberBody::Block(_)));
}

#[test]
fn generic_class_getter_accepts_where_clause() {
    let source = r#"
class Box {
    value<T> -> T
        where T <: Number
    {
    }
}
"#;
    let program = parse_source(source, 0).expect("generic getter with where clause should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Getter(getter) = &class.members[0] else {
        panic!("expected getter");
    };
    assert_eq!(getter.name, "value");
    assert_eq!(getter.generic_parameters.len(), 1);
    assert!(getter.where_clause.is_some());
}

#[test]
fn generic_impl_getter_accepts_callable_local_binder() {
    let source = "impl Box { value<T> -> T {} }\n";
    let program = parse_source(source, 0).expect("generic impl getter should parse");
    let Statement::Impl(impl_def) = &program.statements[0] else {
        panic!("expected impl");
    };
    let telos_ast::ast::ImplMember::Behavior(telos_ast::ast::BehaviorMember::Getter(getter)) = &impl_def.members[0] else {
        panic!("expected impl getter");
    };
    assert_eq!(getter.generic_parameters.len(), 1);
    assert!(getter.where_clause.is_none());
}

#[test]
fn generic_setter_accepts_callable_local_binder_and_where_clause() {
    let source = r#"
class Box {
    value<T>=(_ newValue: T)
        where T <: Number
    {
    }
}
"#;
    let program = parse_source(source, 0).expect("generic setter should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Setter(setter) = &class.members[0] else {
        panic!("expected setter");
    };
    assert_eq!(setter.generic_parameters.len(), 1);
    assert_eq!(setter.generic_parameters[0].name, "T");
    assert!(setter.where_clause.is_some());
    assert!(setter.param.annotation.is_some());
}

#[test]
fn class_setter_with_typed_local_parameter_is_not_parsed_as_a_property() {
    let source = "class Box { value=(_ newValue: Dynamic) -> Dynamic }\n";
    let program = parse_source(source, 0).expect("typed setter declaration should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Setter(setter) = &class.members[0] else {
        panic!("expected setter");
    };
    assert_eq!(setter.name, "value");
    assert_eq!(setter.param.name, "newValue");
    assert!(setter.param.annotation.is_some());
}

#[test]
fn generic_index_getter_and_setter_preserve_index_shape() {
    let source = r#"
class Store {
    [_ key: Int]<U> -> U {}
    [_ key: Int]<U>=(_ value: U) -> Unit where U <: Object {}
}
"#;
    let program = parse_source(source, 0).expect("generic index members should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Index(getter) = &class.members[0] else {
        panic!("expected index getter");
    };
    assert_eq!(getter.params.len(), 1);
    assert_eq!(getter.generic_parameters.len(), 1);
    assert!(matches!(getter.accessor, telos_ast::ast::IndexAccessor::Get));
    let ClassMember::Index(setter) = &class.members[1] else {
        panic!("expected index setter");
    };
    assert_eq!(setter.params.len(), 1);
    assert_eq!(setter.generic_parameters.len(), 1);
    assert!(setter.where_clause.is_some());
    assert!(matches!(setter.accessor, telos_ast::ast::IndexAccessor::Set { .. }));
}

#[test]
fn generic_getter_rejects_callable_variance_marker() {
    let result = parse_with_recovery("class Box { value<+T> -> T {} }\n", 0);
    assert!(
        result.errors.iter().any(|error| match &error.kind {
            SyntaxErrorKind::Message(message) => message.contains("variance marker '+' only permitted on nominal declaration parameters"),
            _ => false,
        }),
        "expected callable getter variance rejection: {:?}",
        result.errors
    );
}

#[test]
fn multiline_where_layout_is_independent_of_return_type_nesting_depth() {
    let return_types = [
        "T",
        "Option<T>",
        "Result<T, E>",
        "Option<Result<T, E>>",
        "Option<Result<List<T>, E>>",
        "Outer<Option<Result<List<T>, E>>>",
    ];

    for return_type in return_types {
        let source = format!(
            r#"
class Example<T, E> {{
    method<U>() -> {return_type}
        where U == Option<T>
    {{
    }}
}}
"#
        );

        parse_source(&source, 0).unwrap_or_else(|error| panic!("return type `{return_type}` changed multiline method-header parsing: {error:?}"));
    }
}

#[test]
fn method_body_may_follow_nested_where_constraint_on_next_line() {
    let source = r#"
class Example<T, E> {
    method<U>() -> U
        where T == Option<Result<U, E>>
    {
    }
}
"#;

    parse_source(source, 0).expect("nested where constraint may precede body on separate line");
}

#[test]
fn class_and_enum_declaration_headers_support_multiline_where_and_brace() {
    let source = r#"
class Base<T> {}

class Foo<T> is Base<Option<Result<T, Error>>>
    where T <: Object
{
}

data Bar<T>
    where T <: Object
{
    A
}

type Baz<T>
    where T <: Object
    = Option<Result<T, Error>>
"#;

    parse_source(source, 0).expect("class, enum, and type alias headers with multiline where and body should parse");
}

fn assert_generic_typed_fields(source: &str) {
    let program = parse_source(source, 0).expect("generic typed fields should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    assert_eq!(class.members.len(), 2);

    let expected = [("_name", "String"), ("_age", "Int")];
    for (member, (field_name, argument_name)) in class.members.iter().zip(expected) {
        let ClassMember::Field(field) = member else {
            panic!("expected field member, got {member:?}");
        };
        assert_eq!(field.name, field_name);
        let Some(annotation) = &field.annotation else {
            panic!("expected annotation for {field_name}");
        };
        let TypeAnnotationExpr::Application { origin, arguments, .. } = &annotation.expr else {
            panic!("expected generic application for {field_name}: {annotation:?}");
        };
        assert_eq!(origin.origin_symbol_ref().expect("generic origin").root, "Option");
        assert_eq!(arguments.len(), 1);
        assert_eq!(
            arguments[0]
                .as_single()
                .expect("ordinary generic argument")
                .origin_symbol_ref()
                .expect("generic argument")
                .root,
            argument_name
        );
    }
}

#[test]
fn generic_typed_fields_are_separated_by_physical_newlines() {
    assert_generic_typed_fields(
        r#"
class User {
    _name: Option<String>
    _age: Option<Int>
}
"#,
    );
}

#[test]
fn data_generic_typed_fields_are_separated_by_physical_newlines() {
    assert_generic_typed_fields(
        r#"
@data
class User {
    _name: Option<String>
    _age: Option<Int>
}
"#,
    );
}

#[test]
fn class_body_brace_is_layout_insensitive() {
    for source in ["class X {\n}\n", "class X\n{\n}\n", "class X\n\n{\n}\n", "class X\n\n    {\n}\n"] {
        parse_source(source, 0).unwrap_or_else(|error| panic!("source failed:\n{source}\nerrors: {error:?}"));
    }
}

#[test]
fn generic_class_header_is_layout_insensitive() {
    for source in [
        "class X<T> {\n}\n",
        "class X<T>\n{\n}\n",
        "class X\n\n<T>\n{\n}\n",
        "class X<\n    T\n>\n{\n}\n",
        "class X<\n    A,\n    B\n>\n\n{\n}\n",
        "class X<T>\n\n    is\n\nBase<T>\n\nwhere\n\nT == Y\n\n{\n}\n",
    ] {
        parse_source(source, 0).unwrap_or_else(|error| panic!("source failed:\n{source}\nerrors: {error:?}"));
    }
}

#[test]
fn enum_header_is_layout_insensitive() {
    let source = "data Result\n\n<T>\n\nwhere\n\nT == Y\n\n{\n    Ok\n}\n";
    let program = parse_source(source, 0).expect("multiline enum header should parse");
    let Statement::Data(enumeration) = &program.statements[0] else {
        panic!("expected data");
    };
    assert_eq!(enumeration.generic_parameters.len(), 1);
    assert_eq!(enumeration.where_clause.as_ref().expect("where clause").constraints.len(), 1);
}

#[test]
fn type_alias_header_and_body_are_layout_insensitive() {
    let source = "type Maybe\n\n<T>\n\nwhere\n\nT == Y\n\n=\n\nOption<\n    T\n>\n";
    let program = parse_source(source, 0).expect("multiline type alias should parse");
    let Statement::TypeDefinition(alias) = &program.statements[0] else {
        panic!("expected type alias");
    };
    assert_eq!(alias.parameters.len(), 1);
    assert_eq!(alias.where_clause.as_ref().expect("where clause").constraints.len(), 1);
    assert!(matches!(alias.type_form_body().unwrap().expr, TypeAnnotationExpr::Application { .. }));
}

#[test]
fn callable_declaration_header_is_layout_insensitive() {
    let source = r#"
class Box {
    value

    <T>

    ->

    T

    where

    T == Number

    {
    }
}
"#;
    let program = parse_source(source, 0).expect("multiline generic callable header should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Getter(getter) = &class.members[0] else {
        panic!("expected generic getter");
    };
    assert_eq!(getter.generic_parameters.len(), 1);
    assert!(getter.where_clause.is_some());
    assert!(matches!(getter.body, MemberBody::Block(_)));
}

#[test]
fn formatting_does_not_expand_syntax_ranges() {
    let source = "class X<\n    T\n>\nwhere\n    T == Y\n{\n    _value: Option<\n        Int\n    >\n}\n";
    let program = parse_source(source, 0).expect("formatted class should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    assert_eq!(source_slice(source, class.name_range), "X");
    assert_eq!(source_slice(source, class.generic_parameters[0].name_range), "T");
    let where_clause = class.where_clause.as_ref().expect("where clause");
    assert_eq!(source_slice(source, where_clause.constraints[0].range()), "T == Y");
    let ClassMember::Field(field) = &class.members[0] else {
        panic!("expected field");
    };
    assert_eq!(source_slice(source, field.name_range), "_value");
    assert_eq!(
        source_slice(source, field.annotation.as_ref().expect("field annotation").range),
        "Option<\n        Int\n    >"
    );
}

#[test]
fn incomplete_headers_still_report_eof_diagnostics() {
    for source in ["class X", "const result = left >"] {
        let parsed = parse_with_recovery(source, 0);
        assert!(
            parsed.errors.iter().any(|error| matches!(error.kind, SyntaxErrorKind::UnrecognizedEof { .. })),
            "expected EOF diagnostic for {source:?}, got {:?}",
            parsed.errors
        );
    }
}

#[test]
fn malformed_header_recovers_at_the_next_declaration() {
    let source = "class Broken<T>\n    where T ==\n\nclass Good {\n}\n";
    let parsed = parse_with_recovery(source, 0);
    assert!(!parsed.errors.is_empty(), "broken header should diagnose");
    assert!(
        parsed
            .program
            .statements
            .iter()
            .any(|statement| matches!(statement, Statement::Class(class) if class.name == "Good")),
        "errors: {:?}; statements: {:?}",
        parsed.errors,
        parsed.program.statements
    );
}

#[test]
fn generic_type_arguments_are_layout_insensitive_in_value_positions() {
    let source = "const value = Option<\n    String\n>\n";
    let program = parse_source(source, 0).expect("multiline value type application should parse");
    let Statement::Let(binding) = &program.statements[0] else {
        panic!("expected const binding");
    };
    assert!(matches!(binding.value, Some(Expr::TypeForm(_))), "expected type application: {binding:?}");
}

#[test]
fn where_clause_layout_is_flexible_but_commas_remain_required() {
    for source in [
        "class X<T>\n    where T == Y\n{\n}\n",
        "class X<T>\n\nwhere T == Y\n\n{\n}\n",
        "class X<T>\nwhere\n    T == Y\n{\n}\n",
        "class User<Name, Age>\n    where Name == String,\n        Age == Int\n{\n}\n",
        "class User<\n    Name,\n    Age\n>\n\nwhere\n\n    Name == String,\n\n\n    Age == Int\n\n{\n}\n",
    ] {
        parse_source(source, 0).unwrap_or_else(|error| panic!("source failed:\n{source}\nerrors: {error:?}"));
    }

    for source in [
        "class User<Name, Age>\n    where Name == String\n        Age == Int\n{\n}\n",
        "class X<A B> {\n}\n",
        "class X<\n    A\n    B\n> {\n}\n",
        "class Map<\n    String\n    Int\n> {\n}\n",
    ] {
        assert!(parse_source(source, 0).is_err(), "missing punctuation was accepted:\n{source}");
    }
}

#[test]
fn comparison_greater_allows_rhs_on_following_lines() {
    for source in ["const result = left >\n    right\n", "const result = left >\n\n\n    right\n"] {
        let program = parse_source(source, 0).unwrap_or_else(|error| panic!("source failed:\n{source}\nerrors: {error:?}"));
        assert_eq!(program.statements.len(), 1);
        let Statement::Let(binding) = &program.statements[0] else {
            panic!("expected const binding");
        };
        let Some(Expr::Binary(binary)) = &binding.value else {
            panic!("expected comparison expression: {binding:?}");
        };
        assert_eq!(source_slice(source, binary.op_range.expect("comparison operator range")), ">");
    }
}

#[test]
fn value_terminated_newline_remains_a_statement_boundary() {
    let program = parse_source("left\nright\n", 0).expect("separate expressions should parse");
    assert_eq!(program.statements.len(), 2);
}

#[test]
fn parses_direct_trait_conformance_constraint() {
    let source = "class Box<T> where T |= Printable {\n}\n";
    let program = parse_source(source, 0).expect("direct conformance constraint should parse");
    assert_eq!(program.statements.len(), 1);
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let where_clause = class.where_clause.as_ref().expect("expected where clause");
    assert_eq!(where_clause.constraints.len(), 1);
    match &where_clause.constraints[0] {
        GenericConstraintSyntax::Conforms { subject, bounds, .. } => {
            assert_eq!(bounds.len(), 1);
            let subject_expr = format!("{:?}", subject.expr);
            assert!(!subject_expr.contains("Printable"));
        }
        other => panic!("expected Conforms constraint, got {other:?}"),
    }
}

#[test]
fn parses_same_subject_trait_conjunction() {
    let source = "class Container<T> where T |= Printable + Serializable + Displayable {\n}\n";
    let program = parse_source(source, 0).expect("conjunction constraint should parse");
    assert_eq!(program.statements.len(), 1);
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class");
    };
    let where_clause = class.where_clause.as_ref().expect("expected where clause");
    assert_eq!(where_clause.constraints.len(), 1);
    match &where_clause.constraints[0] {
        GenericConstraintSyntax::Conforms { bounds, .. } => {
            assert_eq!(bounds.len(), 3);
        }
        other => panic!("expected Conforms constraint with 3 bounds, got {other:?}"),
    }
}

#[test]
fn parses_type_pack_and_labeled_type_pack_kinds() {
    let source = "type PackAlias<P: TypePack, L: LabeledTypePack> = P\n";
    let program = parse_source(source, 0).expect("type pack kinds should parse");
    let Statement::TypeDefinition(alias) = &program.statements[0] else {
        panic!("expected type alias");
    };
    let generic_params = alias.generic_parameters();
    assert_eq!(generic_params.len(), 2);
    assert!(generic_params[0].kind.as_ref().unwrap().bare_name() == Some("TypePack"));
    assert!(generic_params[1].kind.as_ref().unwrap().bare_name() == Some("LabeledTypePack"));
}

#[test]
fn parses_type_member_projections() {
    let source = "type Mapped = (Int, String)::Map<Option>\ntype AtPos = (Int, String)::At<1>\ntype AtNeg = (Int, String)::At<-1>\ntype Sub = (Int, String)[1]\ntype RowPos = { x: Int, y: String }::Positionals\n";
    let program = parse_source(source, 0).expect("type member projections should parse");
    assert_eq!(program.statements.len(), 5);

    // 0: Map<Option>
    let Statement::TypeDefinition(alias0) = &program.statements[0] else {
        panic!()
    };
    match &alias0.type_form_body().unwrap().expr {
        TypeAnnotationExpr::TypeMemberProjection { selector, arguments, .. } => {
            assert!(matches!(selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "Map"));
            assert_eq!(arguments.len(), 1);
            assert!(matches!(&arguments[0], TypeMemberArgumentSyntax::TypeForm(_)));
        }
        other => panic!("expected TypeMemberProjection, got {other:?}"),
    }

    // 1: At<1>
    let Statement::TypeDefinition(alias1) = &program.statements[1] else {
        panic!()
    };
    match &alias1.type_form_body().unwrap().expr {
        TypeAnnotationExpr::TypeMemberProjection { selector, arguments, .. } => {
            assert!(matches!(selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "At"));
            assert_eq!(arguments.len(), 1);
            assert!(matches!(&arguments[0], TypeMemberArgumentSyntax::IntLiteral { value: 1, .. }));
        }
        other => panic!("expected TypeMemberProjection, got {other:?}"),
    }

    // 2: At<-1>
    let Statement::TypeDefinition(alias2) = &program.statements[2] else {
        panic!()
    };
    match &alias2.type_form_body().unwrap().expr {
        TypeAnnotationExpr::TypeMemberProjection { selector, arguments, .. } => {
            assert!(matches!(selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "At"));
            assert_eq!(arguments.len(), 1);
            assert!(matches!(&arguments[0], TypeMemberArgumentSyntax::IntLiteral { value: -1, .. }));
        }
        other => panic!("expected TypeMemberProjection, got {other:?}"),
    }

    // 3: [1]
    let Statement::TypeDefinition(alias3) = &program.statements[3] else {
        panic!()
    };
    match &alias3.type_form_body().unwrap().expr {
        TypeAnnotationExpr::TypeMemberProjection { selector, arguments, .. } => {
            assert!(matches!(selector, TypeMemberSelectorSyntax::Subscript { .. }));
            assert_eq!(arguments.len(), 1);
            assert!(matches!(&arguments[0], TypeMemberArgumentSyntax::IntLiteral { value: 1, .. }));
        }
        other => panic!("expected TypeMemberProjection, got {other:?}"),
    }

    // 4: Positionals
    let Statement::TypeDefinition(alias4) = &program.statements[4] else {
        panic!()
    };
    match &alias4.type_form_body().unwrap().expr {
        TypeAnnotationExpr::TypeMemberProjection { selector, arguments, .. } => {
            assert!(matches!(selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "Positionals"));
            assert!(arguments.is_empty());
        }
        other => panic!("expected TypeMemberProjection, got {other:?}"),
    }
}

#[test]
fn type_member_selector_arguments_preserve_shape_and_structural_hash() {
    use std::hash::Hasher;
    use telos_ast::StructuralHash;
    use telos_common::selector::{SelectorKind, SelectorKindPattern, SelectorSlot};
    use telos_type_meta::stable_hash::StableHasher;

    fn projection_argument(source: &str) -> (TypeMemberArgumentSyntax, u64) {
        let program = parse_source(source, 0).expect("selector-valued type-member projection should parse");
        let Statement::TypeDefinition(alias) = &program.statements[0] else {
            panic!("expected type alias");
        };
        let body = alias.type_form_body().expect("projection type form");
        let TypeAnnotationExpr::TypeMemberProjection { selector, arguments, .. } = &body.expr else {
            panic!("expected type-member projection, got {:?}", body.expr);
        };
        assert!(matches!(selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "Pick"));
        assert_eq!(arguments.len(), 1);

        let mut hasher = StableHasher::new();
        body.hash_structure(&mut hasher);
        (arguments[0].clone(), hasher.finish())
    }

    let exact_source = "type Picked = S::Pick<#render(_)>\n";
    let (exact_argument, exact_hash) = projection_argument(exact_source);
    let TypeMemberArgumentSyntax::Selector { selector, range } = exact_argument else {
        panic!("expected selector-valued type-member argument");
    };
    assert_eq!(&exact_source[range.start..range.end], "#render(_)");
    assert!(matches!(
        selector,
        telos_ast::ast::SelectorSpecSyntax::Exact(exact)
            if exact.kind == SelectorKind::Method
                && exact.base == "render"
                && exact.slots.iter().map(|slot| slot.slot.clone()).collect::<Vec<_>>() == [SelectorSlot::Positional]
    ));

    let broad_source = "type Broad = S::Pick<#render(...)>\n";
    let (broad_argument, broad_hash) = projection_argument(broad_source);
    let TypeMemberArgumentSyntax::Selector { selector, range } = broad_argument else {
        panic!("expected selector-valued type-member argument");
    };
    assert_eq!(&broad_source[range.start..range.end], "#render(...)");
    assert!(matches!(
        selector,
        telos_ast::ast::SelectorSpecSyntax::Pattern(pattern)
            if pattern.kind == SelectorKindPattern::Exact(SelectorKind::Method)
                && pattern.base == telos_ast::ast::SelectorPatternBaseSyntax::Named("render".to_string())
                && pattern.prefix.is_empty()
                && pattern.suffix.is_empty()
    ));
    assert_ne!(
        exact_hash, broad_hash,
        "an exact selector and its broad pattern have distinct structural hashes"
    );

    let shifted_source = "\ntype Picked = S::Pick<#render(_)>\n";
    let (_, shifted_hash) = projection_argument(shifted_source);
    assert_eq!(exact_hash, shifted_hash, "source ranges do not affect the projection's structural hash");
}

#[test]
fn parses_intrinsic_declarations() {
    let source = r#"
intrinsic class Tuple {
    intrinsic type Positionals: TypePack
    intrinsic type Labeled: LabeledTypePack
    intrinsic type At<I: Int>: Type
    intrinsic type Map<F>: Type where F: Type -> Type
    intrinsic type [I: Int]: Type
}

intrinsic data Point(x: Int, y: Int)

intrinsic type MyType = Map<Symbol, UserInfo>
"#;
    let program = parse_source(source, 0).expect("intrinsic declarations should parse");
    assert_eq!(program.statements.len(), 3);

    // 0: intrinsic class Tuple
    let Statement::Class(class) = &program.statements[0] else { panic!() };
    assert_eq!(class.name, "Tuple");
    assert_eq!(class.implementation, ImplementationKind::Intrinsic);
    assert_eq!(class.members.len(), 5);

    let ClassMember::TypeMember(m0) = &class.members[0] else { panic!() };
    assert_eq!(m0.implementation, ImplementationKind::Intrinsic);
    assert!(matches!(&m0.selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "Positionals"));
    assert!(m0.parameters.is_empty());
    assert!(matches!(&m0.result, TypeMemberResultSyntax::Kind(kind) if kind.bare_name() == Some("TypePack")));

    let ClassMember::TypeMember(m1) = &class.members[1] else { panic!() };
    assert_eq!(m1.implementation, ImplementationKind::Intrinsic);
    assert!(matches!(&m1.selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "Labeled"));
    assert!(m1.parameters.is_empty());
    assert!(matches!(&m1.result, TypeMemberResultSyntax::Kind(kind) if kind.bare_name() == Some("LabeledTypePack")));

    let ClassMember::TypeMember(m2) = &class.members[2] else { panic!() };
    assert_eq!(m2.implementation, ImplementationKind::Intrinsic);
    assert!(matches!(&m2.selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "At"));
    assert_eq!(m2.parameters.len(), 1);
    assert_eq!(m2.parameters[0].name, "I");
    assert!(
        matches!(&m2.parameters[0].domain, TypeMemberParameterDomainSyntax::ConstType(ty) if matches!(&ty.expr, TypeAnnotationExpr::Reference(r) if r.root == "Int"))
    );
    assert!(matches!(&m2.result, TypeMemberResultSyntax::Kind(kind) if kind.bare_name() == Some("Type")));

    let ClassMember::TypeMember(m3) = &class.members[3] else { panic!() };
    assert_eq!(m3.implementation, ImplementationKind::Intrinsic);
    assert!(matches!(&m3.selector, TypeMemberSelectorSyntax::Named { name, .. } if name == "Map"));
    assert_eq!(m3.parameters.len(), 1);
    assert_eq!(m3.parameters[0].name, "F");
    assert!(matches!(&m3.result, TypeMemberResultSyntax::Kind(kind) if kind.bare_name() == Some("Type")));
    assert!(m3.where_clause.is_some());

    let ClassMember::TypeMember(m4) = &class.members[4] else { panic!() };
    assert_eq!(m4.implementation, ImplementationKind::Intrinsic);
    assert!(matches!(&m4.selector, TypeMemberSelectorSyntax::Subscript { .. }));
    assert_eq!(m4.parameters.len(), 1);
    assert_eq!(m4.parameters[0].name, "I");

    // 1: intrinsic data Point
    let Statement::Data(data) = &program.statements[1] else { panic!() };
    assert_eq!(data.name, "Point");
    assert_eq!(data.implementation, ImplementationKind::Intrinsic);

    // 2: intrinsic type MyType
    let Statement::TypeDefinition(alias) = &program.statements[2] else { panic!() };
    assert_eq!(alias.name, "MyType");
    assert_eq!(alias.implementation, ImplementationKind::Intrinsic);
}

#[test]
fn parses_intrinsic_fields_and_methods() {
    let source = r#"
class BuiltinBox {
    intrinsic mut _handle: Int
    intrinsic _id: Int

    intrinsic Self.create(id: Int) -> BuiltinBox

    intrinsic get() -> Int
}
"#;
    let program = parse_source(source, 0).expect("intrinsic fields and methods should parse");
    let Statement::Class(class) = &program.statements[0] else { panic!() };
    assert_eq!(class.members.len(), 4);

    let ClassMember::Field(f0) = &class.members[0] else { panic!() };
    assert_eq!(f0.name, "_handle");
    assert_eq!(f0.implementation, ImplementationKind::Intrinsic);
    assert!(f0.mutable);

    let ClassMember::Field(f1) = &class.members[1] else { panic!() };
    assert_eq!(f1.name, "_id");
    assert_eq!(f1.implementation, ImplementationKind::Intrinsic);
    assert!(!f1.mutable);

    let ClassMember::Method(m0) = &class.members[2] else { panic!() };
    assert_eq!(m0.name, "create");
    assert_eq!(m0.implementation, ImplementationKind::Intrinsic);
    assert_eq!(m0.side, telos_ast::ast::MemberSideSyntax::Class);

    let ClassMember::Method(m1) = &class.members[3] else { panic!() };
    assert_eq!(m1.name, "get");
    assert_eq!(m1.implementation, ImplementationKind::Intrinsic);
    assert_eq!(m1.side, telos_ast::ast::MemberSideSyntax::Instance);
}

#[test]
fn intrinsic_attribute_is_not_builtin() {
    assert_eq!(telos_ast::ast::BuiltinAttr::parse("intrinsic"), None);
    assert!(!telos_ast::ast::BuiltinAttr::ALL.iter().any(|b| b.name() == "intrinsic"));
}

#[test]
fn record_literal_parser_regressions() {
    // 1. Explicit record field
    let p = parse_source("const r = { x: 1 }\n", 0).expect("explicit field should parse");
    assert_eq!(p.statements.len(), 1);

    // 2. Shorthand record field
    let p = parse_source("const r = { x }\n", 0).expect("shorthand field should parse");
    assert_eq!(p.statements.len(), 1);

    // 3. Multiple fields (explicit & mixed)
    let p = parse_source("const r = { x: 1, y: 2 }\n", 0).expect("multiple fields should parse");
    assert_eq!(p.statements.len(), 1);

    // 4. Nested record
    let p = parse_source("const r = { nested: { x: 1 } }\n", 0).expect("nested record should parse");
    assert_eq!(p.statements.len(), 1);

    // 5. Record in expression position (call arg)
    let p = parse_source("foo({ x: 1 })\n", 0).expect("record in call expression position should parse");
    assert_eq!(p.statements.len(), 1);

    // 6. Record after return
    let p = parse_source("return { x: 1 }\n", 0).expect("record after return should parse");
    assert_eq!(p.statements.len(), 1);

    // 7. Statement-level record literal expression statement
    let p = parse_source("{\n    x: 1\n}\n", 0).expect("statement-level record literal should parse");
    assert_eq!(p.statements.len(), 1);
    assert!(matches!(
        &p.statements[0],
        Statement::Expr {
            expr: Expr::RecordLiteral(_),
            ..
        }
    ));
}

#[test]
fn c4_static_definition_legacy_alias() {
    let p = parse_source("type Optional<T> = T | None\n", 0).expect("legacy type alias should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else {
        panic!("expected TypeDefinition")
    };
    assert_eq!(def.name, "Optional");
    assert_eq!(def.parameters.len(), 1);
    assert_eq!(def.parameters[0].name, "T");
    assert!(def.parameters[0].domain.is_none());
    assert!(def.result_domain.is_none());
    assert!(matches!(&def.body, StaticDefinitionBody::Expression(e) if matches!(&**e, Expr::TypeForm(_))));
}

#[test]
fn qualified_projection_is_a_type_form_expression_in_if_and_return() {
    let source = "type Select<T: Type>: Type = if 1 < 2 { <T as Trait>::Item } else { T }\n\
                  type ReturnProjection<T: Type>: Type { if true { return <T as Trait>::Item }; T }\n";
    let program = parse_source(source, 0).expect("qualified projections parse as type-valued expressions");
    assert_eq!(program.statements.len(), 2);

    let Statement::TypeDefinition(select) = &program.statements[0] else {
        panic!("expected type definition")
    };
    let StaticDefinitionBody::Expression(body) = &select.body else {
        panic!("expected expression body")
    };
    let Expr::If(if_expr) = body.as_ref() else { panic!("expected if expression") };
    let Expr::Binary(condition) = &if_expr.condition else {
        panic!("expected comparison condition")
    };
    assert!(matches!(condition.op, telos_ast::ast::BinaryOp::LessThan));
    let Expr::LexicalBlock(then_block) = &if_expr.then_branch else {
        panic!("expected braced then branch to be a lexical block")
    };
    let Statement::Expr {
        expr: Expr::TypeForm(projection),
        ..
    } = &then_block.body[0]
    else {
        panic!("expected projection TypeForm in then branch")
    };
    assert!(matches!(&projection.expr, TypeAnnotationExpr::QualifiedAssociatedTypeProjection { .. }));

    let Statement::TypeDefinition(return_projection) = &program.statements[1] else {
        panic!("expected type definition")
    };
    let StaticDefinitionBody::Block(body) = &return_projection.body else {
        panic!("expected block body")
    };
    let Statement::Expr { expr: Expr::If(if_expr), .. } = &body.body[0] else {
        panic!("expected if statement")
    };
    let Expr::LexicalBlock(then_block) = &if_expr.then_branch else {
        panic!("expected braced then branch to be a lexical block")
    };
    let Statement::Return(return_statement) = &then_block.body[0] else {
        panic!("expected return statement")
    };
    let Some(Expr::TypeForm(projection)) = &return_statement.value else {
        panic!("expected projection TypeForm as return value")
    };
    assert!(matches!(&projection.expr, TypeAnnotationExpr::QualifiedAssociatedTypeProjection { .. }));
}

#[test]
fn type_lambda_expression_still_parses_after_projection_primary() {
    let program = parse_source("let t = <T> =>> List<T>\n", 0).expect("type lambda expression should parse");
    let Statement::Let(binding) = &program.statements[0] else {
        panic!("expected let binding")
    };
    let Some(Expr::TypeForm(form)) = &binding.value else {
        panic!("expected type-form expression")
    };
    assert!(matches!(&form.expr, TypeAnnotationExpr::TypeLambda { .. }));
}

#[test]
fn bodyless_intrinsic_type_is_distinct_from_static_definitions() {
    let program = parse_source("intrinsic type Never\nintrinsic type Form<T: Type>: Type\n", 0).expect("bodyless intrinsic type declarations should parse");
    let Statement::TypeDefinition(never) = &program.statements[0] else {
        panic!("expected type declaration")
    };
    assert!(matches!(&never.body, StaticDefinitionBody::Intrinsic { .. }));
    let Statement::TypeDefinition(form) = &program.statements[1] else {
        panic!("expected type declaration")
    };
    assert_eq!(form.parameters.len(), 1);
    assert!(form.result_domain.is_some());
    assert!(matches!(&form.body, StaticDefinitionBody::Intrinsic { .. }));

    assert!(parse_source("type MissingBody\n", 0).is_err());
    assert!(parse_source("native type MissingBody\n", 0).is_err());

    let expression = parse_source("intrinsic type Unit = Tuple<>\n", 0).expect("existing intrinsic static definitions remain valid");
    let Statement::TypeDefinition(unit) = &expression.statements[0] else {
        panic!("expected type declaration")
    };
    assert!(matches!(&unit.body, StaticDefinitionBody::Expression(_)));
}

#[test]
fn final_and_intrinsic_native_modifier_model() {
    let program = parse_source(
        "class A {\n    final ping() -> Int = 1\n    final const intrinsic native >>(other: Any) -> Any\n}\n\
         trait B {\n    final native raise() -> Never\n}\n",
        0,
    )
    .expect("valid final and intrinsic native members should parse");
    assert_eq!(program.statements.len(), 2);

    // Rejections
    // 1. Duplicate final
    assert!(parse_source("class A { final final ping() -> Int = 1 }\n", 0).is_err());
    // 2. Order violation: native before final
    assert!(parse_source("class A { native final ping() -> Int }\n", 0).is_err());
    // 3. Illegal target: final class
    assert!(parse_source("final class A {}\n", 0).is_err());
    // 4. Illegal target: final top-level fn
    assert!(parse_source("final fn foo() -> Int = 1\n", 0).is_err());
    // 5. Missing body: final method in class without native or body
    assert!(parse_source("class A { final ping() -> Int }\n", 0).is_err());
    // 6. Missing body: final method in trait without native or body
    assert!(parse_source("trait B { final ping() -> Int }\n", 0).is_err());
}

#[test]
fn final_is_preserved_on_all_behavior_members_and_dispatch_sides() {
    let program = parse_source(
        "class A {\n\
             final make() -> Int = 1\n\
             final value -> Int = 1\n\
             final value=(_ next: Int) {}\n\
             final [_ index: Int] -> Int = index\n\
             final [_ index: Int]=(_ value: Int) {}\n\
             final Self.make() -> Int = 1\n\
             final Self.value -> Int = 1\n\
             final Self.value=(_ next: Int) {}\n\
             final Self [_ index: Int] -> Int = index\n\
             final Self [_ index: Int]=(_ value: Int) {}\n\
         }\n\
         trait Contract {\n\
             final make() -> Int = 1\n\
             final value -> Int = 1\n\
             final value=(_ next: Int) {}\n\
             final [_ index: Int] -> Int = index\n\
             final [_ index: Int]=(_ value: Int) {}\n\
         }\n\
         class Impl {}\n\
         impl Impl {\n\
             final make() -> Int = 1\n\
             final value -> Int = 1\n\
             final value=(_ next: Int) {}\n\
             final [_ index: Int] -> Int = index\n\
             final [_ index: Int]=(_ value: Int) {}\n\
         }\n\
         impl Contract for Impl {\n\
             final make() -> Int = 1\n\
             final value -> Int = 1\n\
             final value=(_ next: Int) {}\n\
             final [_ index: Int] -> Int = index\n\
             final [_ index: Int]=(_ value: Int) {}\n\
         }\n",
        0,
    )
    .expect("final methods, accessors, and indexers are legal behavior members");

    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class")
    };
    assert_eq!(class.members.len(), 10);
    assert!(class.members.iter().all(ClassMember::is_final));
    assert_eq!(class.members.iter().filter(|member| member.is_static()).count(), 5);
    assert!(matches!(&class.members[8], ClassMember::Index(index) if index.side == telos_ast::ast::MemberSideSyntax::Class));

    let Statement::Trait(trait_def) = &program.statements[1] else {
        panic!("expected trait")
    };
    assert_eq!(trait_def.members.len(), 5);
    assert!(
        trait_def
            .members
            .iter()
            .all(|member| matches!(member, telos_ast::ast::TraitMember::Behavior(behavior) if behavior.is_final()))
    );

    let Statement::Impl(inherent_impl) = &program.statements[3] else {
        panic!("expected inherent impl")
    };
    assert_eq!(inherent_impl.members.len(), 5);
    assert!(
        inherent_impl
            .members
            .iter()
            .all(|member| matches!(member, telos_ast::ast::ImplMember::Behavior(behavior) if behavior.is_final()))
    );

    let Statement::Impl(conformance_impl) = &program.statements[4] else {
        panic!("expected conformance impl")
    };
    assert_eq!(conformance_impl.members.len(), 5);
    assert!(
        conformance_impl
            .members
            .iter()
            .all(|member| matches!(member, telos_ast::ast::ImplMember::Behavior(behavior) if behavior.is_final()))
    );
}

#[test]
fn supertrait_syntax_parses_single_and_multiple() {
    let program = parse_source(
        "trait Error {}\n\
         trait NetworkError |= Error {}\n\
         trait Combined |= A + B + C {}\n\
         trait Generic<T> |= Parent<T> where T |= Foo {}\n",
        0,
    )
    .expect("valid supertrait declarations should parse");
    assert_eq!(program.statements.len(), 4);

    let Statement::Trait(t0) = &program.statements[0] else { panic!() };
    assert!(t0.supertraits.is_empty());

    let Statement::Trait(t1) = &program.statements[1] else { panic!() };
    assert_eq!(t1.supertraits.len(), 1);

    let Statement::Trait(t2) = &program.statements[2] else { panic!() };
    assert_eq!(t2.supertraits.len(), 3);

    let Statement::Trait(t3) = &program.statements[3] else { panic!() };
    assert_eq!(t3.supertraits.len(), 1);
    assert!(t3.where_clause.is_some());

    // Rejections
    // 1. Bare |= without trait name
    assert!(parse_source("trait A |= {}\n", 0).is_err());
    // 2. Trailing + after |=
    assert!(parse_source("trait A |= B + {}\n", 0).is_err());
}

#[test]
fn c4_static_definition_canonical_order_and_domains() {
    // N: Int
    let p = parse_source("type IsZero<N: Int>: Bool = N == 0\n", 0).expect("IsZero should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    assert_eq!(def.name, "IsZero");
    assert_eq!(def.parameters.len(), 1);
    assert_eq!(def.parameters[0].name, "N");
    let p_domain = def.parameters[0].domain.as_ref().unwrap();
    assert!(p_domain.bare_name() == Some("Int"));
    let r_domain = def.result_domain.as_ref().unwrap();
    assert!(r_domain.bare_name() == Some("Bool"));
    assert!(matches!(&def.body, StaticDefinitionBody::Expression(e) if matches!(&**e, Expr::Binary(_))));

    // T: Type
    let p = parse_source("type Id<T: Type>: Type = T\n", 0).expect("Id should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    assert_eq!(def.name, "Id");
    assert!(def.parameters[0].domain.as_ref().unwrap().bare_name() == Some("Type"));
    assert!(def.result_domain.as_ref().unwrap().bare_name() == Some("Type"));

    // S: Shape
    let p = parse_source("type ShapeDef<S: Shape>: Shape = S\n", 0).expect("ShapeDef should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    assert_eq!(def.name, "ShapeDef");
    assert!(def.parameters[0].domain.as_ref().unwrap().bare_name() == Some("Shape"));
    assert!(def.result_domain.as_ref().unwrap().bare_name() == Some("Shape"));

    // Mixed domains
    let p = parse_source("type Mixed<N: Int, T: Type, S: Shape>: Bool = true\n", 0).expect("Mixed should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    assert_eq!(def.parameters.len(), 3);
    assert_eq!(def.parameters[0].name, "N");
    assert_eq!(def.parameters[1].name, "T");
    assert_eq!(def.parameters[2].name, "S");
    assert!(matches!(&def.body, StaticDefinitionBody::Expression(e) if matches!(&**e, Expr::Boolean { value: true, .. })));
}

#[test]
fn c4_static_definition_block_body() {
    let src = "type Count<T>: Int {\n    let mut n = 0\n    n = n + 1\n    n\n}\n";
    let p = parse_source(src, 0).expect("Count with block body should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    assert_eq!(def.name, "Count");
    match &def.body {
        StaticDefinitionBody::Block(block) => {
            assert_eq!(block.body.len(), 3);
            assert!(matches!(&block.body[0], Statement::Let(_)));
            assert!(matches!(&block.body[1], Statement::Expr { expr: Expr::Assignment(_), .. }));
            assert!(matches!(&block.body[2], Statement::Expr { expr: Expr::Var { .. }, .. }));
        }
        _ => panic!("expected Block body"),
    }
}

#[test]
fn c4_static_definition_stale_equals_brace_policy() {
    let src = "type Foo: Int = {\n    let mut n = 0\n    n\n}\n";
    let err = parse_source(src, 0).expect_err("stale '= {' should be rejected");
    assert!(err.to_string().contains("stale '= {' syntax"));
}

#[test]
fn c4_static_definition_where_clause_placement() {
    let src = "type Constrained<T: Type, N: Int>: Bool where T == Int = N == 0\n";
    let p = parse_source(src, 0).expect("Constrained with where clause should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    assert!(def.where_clause.is_some());
    assert_eq!(def.where_clause.as_ref().unwrap().constraints.len(), 1);
    assert_eq!(def.parameters.len(), 2);
    assert!(def.result_domain.is_some());
}

#[test]
fn c4_static_arguments_carrier() {
    // 3 (int literal)
    let p = parse_source("type A = IsZero<3>\n", 0).expect("IsZero<3> should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    let app = def.type_form_body().unwrap();
    let TypeAnnotationExpr::Application { arguments, .. } = &app.expr else {
        panic!()
    };
    assert_eq!(arguments.len(), 1);
    assert!(matches!(&arguments[0], GenericArgumentSyntax::Value(e) if matches!(&**e, Expr::Int { digits, .. } if digits == "3")));

    // true, Int, String (bool literal, types)
    let p = parse_source("type B = Choose<true, Int, String>\n", 0).expect("Choose<true, Int, String> should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    let app = def.type_form_body().unwrap();
    let TypeAnnotationExpr::Application { arguments, .. } = &app.expr else {
        panic!()
    };
    assert_eq!(arguments.len(), 3);
    assert!(matches!(&arguments[0], GenericArgumentSyntax::Value(e) if matches!(&**e, Expr::Boolean { value: true, .. })));
    assert!(matches!(&arguments[1], GenericArgumentSyntax::Single(_)));
    assert!(matches!(&arguments[2], GenericArgumentSyntax::Single(_)));

    // String literal
    let p = parse_source("type C = Tag<\"production\">\n", 0).expect("Tag<\"production\"> should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    let app = def.type_form_body().unwrap();
    let TypeAnnotationExpr::Application { arguments, .. } = &app.expr else {
        panic!()
    };
    assert!(matches!(&arguments[0], GenericArgumentSyntax::Value(e) if matches!(&**e, Expr::String { value, .. } if value == "production")));

    // Symbol literal
    let p = parse_source("type D = Named<#user>\n", 0).expect("Named<#user> should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    let app = def.type_form_body().unwrap();
    let TypeAnnotationExpr::Application { arguments, .. } = &app.expr else {
        panic!()
    };
    assert!(matches!(&arguments[0], GenericArgumentSyntax::Value(e) if matches!(&**e, Expr::Symbol(_))));

    // Negative int literal
    let p = parse_source("type E = Neg<-42>\n", 0).expect("Neg<-42> should parse");
    let Statement::TypeDefinition(def) = &p.statements[0] else { panic!() };
    let app = def.type_form_body().unwrap();
    let TypeAnnotationExpr::Application { arguments, .. } = &app.expr else {
        panic!()
    };
    assert!(matches!(&arguments[0], GenericArgumentSyntax::Value(e) if matches!(&**e, Expr::Unary(_))));
}

#[test]
fn rest_lane_annotations_parse_contextually_on_parameters() {
    use telos_ast::ast::{ClassMember, ExpansionMode, ParameterAnnotationSyntax, RestMode, Statement};

    let src = r#"class C {
    Self.f1<*P, **K>(*a: *P, **b: **K) -> Unit {}
    Self.f2<***C>(***c: ***C) -> Unit {}
    Self.f3(*d: Int) -> Unit {}
    Self.f4<P>(*e: P) -> Unit {}
}
"#;
    let prog = parse_source(src, 0).expect("source should parse");
    let Statement::Class(c) = &prog.statements[0] else {
        panic!("expected class");
    };
    let ClassMember::Method(m1) = &c.members[0] else {
        panic!("expected method");
    };
    let ClassMember::Method(m2) = &c.members[1] else {
        panic!("expected method");
    };
    let ClassMember::Method(m3) = &c.members[2] else {
        panic!("expected method");
    };
    let ClassMember::Method(m4) = &c.members[3] else {
        panic!("expected method");
    };

    assert_eq!(m1.params.len(), 2);
    assert_eq!(m2.params.len(), 1);
    assert_eq!(m3.params.len(), 1);
    assert_eq!(m4.params.len(), 1);

    // *a: *P
    assert_eq!(m1.params[0].rest_mode, RestMode::Positional);
    match &m1.params[0].annotation {
        Some(ParameterAnnotationSyntax::RestLane(lane)) => {
            assert_eq!(lane.mode, ExpansionMode::Positional);
            assert_eq!(lane.operand.origin_symbol_ref().unwrap().root, "P");
        }
        other => panic!("expected RestLane, got {other:?}"),
    }

    // **b: **K
    assert_eq!(m1.params[1].rest_mode, RestMode::Labeled);
    match &m1.params[1].annotation {
        Some(ParameterAnnotationSyntax::RestLane(lane)) => {
            assert_eq!(lane.mode, ExpansionMode::Labeled);
            assert_eq!(lane.operand.origin_symbol_ref().unwrap().root, "K");
        }
        other => panic!("expected RestLane, got {other:?}"),
    }

    // ***c: ***C
    assert_eq!(m2.params[0].rest_mode, RestMode::Complete);
    match &m2.params[0].annotation {
        Some(ParameterAnnotationSyntax::RestLane(lane)) => {
            assert_eq!(lane.mode, ExpansionMode::Complete);
            assert_eq!(lane.operand.origin_symbol_ref().unwrap().root, "C");
        }
        other => panic!("expected RestLane, got {other:?}"),
    }

    // *d: Int (remains element type)
    assert_eq!(m3.params[0].rest_mode, RestMode::Positional);
    match &m3.params[0].annotation {
        Some(ParameterAnnotationSyntax::Type(ty)) => {
            assert_eq!(ty.origin_symbol_ref().unwrap().root, "Int");
        }
        other => panic!("expected Type, got {other:?}"),
    }

    // *e: P (remains plain type reference, not rewritten by parser)
    assert_eq!(m4.params[0].rest_mode, RestMode::Positional);
    match &m4.params[0].annotation {
        Some(ParameterAnnotationSyntax::Type(ty)) => {
            assert_eq!(ty.origin_symbol_ref().unwrap().root, "P");
        }
        other => panic!("expected Type, got {other:?}"),
    }
}

#[test]
fn general_type_positions_do_not_parse_bare_lane_expansions() {
    let src1 = "class C { Self.run() -> Unit { let x: *P = 1 } }\n";
    assert!(parse_source(src1, 0).is_err());

    let src2 = "class C { Self.f() -> *P {} }\n";
    assert!(parse_source(src2, 0).is_err());
}

fn single_type_test(src: &str) -> telos_ast::ast::TypeTestExpr {
    let program = parse_source(src, 0).unwrap_or_else(|error| panic!("{src:?} should parse: {error}"));
    match program.statements.into_iter().next() {
        Some(Statement::Expr {
            expr: Expr::TypeTest(test), ..
        }) => *test,
        other => panic!("expected TypeTest for {src:?}, got {other:?}"),
    }
}

#[test]
fn type_test_parses_to_dedicated_node_with_type_form_target() {
    let test = single_type_test("x is Dog\n");
    assert!(!test.negated);
    assert!(matches!(test.subject, Expr::Var { .. }));
    assert!(matches!(test.target.expr, TypeAnnotationExpr::Reference(_)));

    let applied = single_type_test("x is List<Int>\n");
    assert!(matches!(applied.target.expr, TypeAnnotationExpr::Application { .. }));
}

#[test]
fn type_test_negation_is_a_flag_not_a_unary_not() {
    let test = single_type_test("x is not Dog\n");
    assert!(test.negated);
    assert!(matches!(test.target.expr, TypeAnnotationExpr::Reference(_)));
}

#[test]
fn type_test_rejects_legacy_strict_form() {
    let error = parse_source("x is! Dog\n", 0).expect_err("`is!` is not a type-test operator");
    assert_eq!(error.kind, SyntaxErrorKind::LegacyStrictTypeTest);
    assert_eq!(error.kind.code(), "type-test.legacy-is-bang");
}

#[test]
fn type_test_rejects_chaining() {
    let error = parse_source("a is B is C\n", 0).expect_err("type tests do not chain");
    assert_eq!(error.kind, SyntaxErrorKind::ChainedTypeTest);
    assert_eq!(error.kind.code(), "type-test.chained");
}

#[test]
fn type_test_target_does_not_swallow_if_block() {
    let program = parse_source("if x is Dog { 1 } else { 2 }\n", 0).expect("type test in if condition should parse");
    match &program.statements[0] {
        Statement::Expr { expr: Expr::If(if_expr), .. } => {
            assert!(matches!(if_expr.condition, Expr::TypeTest(_)));
            assert!(if_expr.else_branch.is_some());
        }
        other => panic!("expected If, got {other:?}"),
    }
}

#[test]
fn explicit_is_method_call_stays_ordinary_dispatch() {
    let program = parse_source("x.is(Dog)\n", 0).expect("explicit `.is(_)` send should parse");
    match &program.statements[0] {
        Statement::Expr {
            expr: Expr::MethodCall(call), ..
        } => assert_eq!(call.method, "is"),
        other => panic!("expected MethodCall, got {other:?}"),
    }
}

#[test]
fn classifier_single_tuple_remainder_preserves_each_lane_without_a_comma() {
    for lane in ["*", "**", "***"] {
        let source = format!("data Holder<G: ({lane}: Type)>()");
        let program = parse_source(&source, 0).expect("single remainder classifier");
        let Statement::Data(data) = &program.statements[0] else { panic!() };
        let Some(ClassifierSyntax::Form(form)) = &data.generic_parameters[0].kind else {
            panic!()
        };
        assert!(matches!(form.expr, TypeAnnotationExpr::Tuple { .. }));
    }
}

#[test]
fn classifier_arrow_parameter_list_carries_pack_modes() {
    let p = parse_source("data Holder<F: (*Type, Int) -> Type>()\n", 0).expect("classifier arrow with modes should parse");
    let Statement::Data(data) = &p.statements[0] else { panic!() };
    let generic_params = &data.generic_parameters;
    let Some(ClassifierSyntax::Arrow { parameters, result, .. }) = generic_params[0].kind.as_ref() else {
        panic!("expected a classifier arrow, got {:?}", generic_params[0].kind);
    };
    assert_eq!(parameters.len(), 2);
    assert_eq!(parameters[0].mode, Some(ExpansionMode::Positional));
    assert_eq!(parameters[0].classifier.bare_name(), Some("Type"));
    assert_eq!(parameters[1].mode, None);
    assert_eq!(parameters[1].classifier.bare_name(), Some("Int"));
    assert_eq!(result.bare_name(), Some("Type"));
}

#[test]
fn classifier_arrow_is_right_associative() {
    let p = parse_source("data Holder<F: Type -> Type -> Type>()\n", 0).expect("curried classifier should parse");
    let Statement::Data(data) = &p.statements[0] else { panic!() };
    let generic_params = &data.generic_parameters;
    let Some(ClassifierSyntax::Arrow { result, .. }) = generic_params[0].kind.as_ref() else {
        panic!("expected a classifier arrow");
    };
    assert!(matches!(**result, ClassifierSyntax::Arrow { .. }));
}

#[test]
fn classifier_pack_prefix_outside_arrow_parameters_is_invalid() {
    let p = parse_source("data Holder<F: *Type>()\n", 0);
    assert!(p.is_err() || p.is_ok_and(|program| matches!(&program.statements[0], Statement::Data(data) if matches!(data.generic_parameters[0].kind, Some(ClassifierSyntax::Invalid { .. })))));
}

#[test]
fn expression_bodied_members_parse_as_single_expression_blocks() {
    let source = "trait Named {\n  name -> String\n  Self.canonical -> Self\n}\n\
                  impl Named for Unit {\n  name -> String = \"unit\"\n  Self.canonical -> Unit { Unit() }\n}\n";
    let program = parse_source(source, 0).expect("`-> T = expr` member bodies parse");
    let Statement::Impl(implementation) = &program.statements[1] else {
        panic!("expected impl")
    };
    let printed = format!("{implementation:?}");
    assert!(printed.contains("Block([Expr"), "expression body lowers to a one-statement block: {printed}");
    assert!(!printed.contains("Declaration"), "expression body is not a bare declaration");
}

#[test]
fn intrinsic_type_data_keeps_the_separator_before_the_next_top_level_item() {
    let source = "intrinsic type data RecordFields\n\ntype FieldKey = Symbol | String\n";
    let program = parse_source(source, 0).expect("intrinsic facade and following type definition parse");

    assert!(matches!(program.statements.as_slice(), [Statement::Data(_), Statement::TypeDefinition(_)]));
}

#[test]
fn selector_specs_parse_in_import_export_and_reexport_items() {
    let source = "from .codec import (parse(_), value=(_), access=)\nexport parse(_) as decode from .codec\nlet value = 1\nexport parse(...), value=(_)\n";
    let program = parse_source(source, 0).expect("selector-aware import/export items should parse");
    assert_eq!(program.preamble.dependencies.len(), 2);
    assert_eq!(program.statements.len(), 2);

    let telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(import)) = &program.preamble.dependencies[0] else {
        panic!("expected selective import")
    };
    assert!(matches!(
        &import.items[0].selector,
        telos_ast::ast::SelectorSpecSyntax::Exact(selector)
            if selector.normalize().unwrap() == telos_common::selector::Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap()
    ));
    assert!(matches!(
        &import.items[1].selector,
        telos_ast::ast::SelectorSpecSyntax::Exact(selector)
            if selector.kind == telos_common::selector::SelectorKind::Setter
    ));
    assert!(matches!(
        &import.items[2].selector,
        telos_ast::ast::SelectorSpecSyntax::Pattern(selector)
            if matches!(selector.kind, telos_common::selector::SelectorKindPattern::NamedAccessors)
    ));

    let telos_ast::ast::DependencyDecl::ReExport(reexport) = &program.preamble.dependencies[1] else {
        panic!("expected selector-aware re-export")
    };
    assert!(matches!(
        &reexport.items[0].selector,
        telos_ast::ast::SelectorSpecSyntax::Exact(selector)
            if selector.kind == telos_common::selector::SelectorKind::Method
    ));

    let Statement::Export(local_export) = &program.statements[1] else {
        panic!("expected selector-aware local export")
    };
    assert!(matches!(
        &local_export.items[0].selector,
        telos_ast::ast::SelectorSpecSyntax::Pattern(selector)
            if matches!(selector.kind, telos_common::selector::SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Method))
    ));
}

// --- Brace-less `then` forms and keyword-selector boundaries ---

#[test]
fn let_then_parses_as_let_expression() {
    let program = parse_source("let x = 1 then x + 1", 0).expect("let-then should parse");
    let Statement::Expr { expr: Expr::Let(let_expr), .. } = &program.statements[0] else {
        panic!("expected let expression statement")
    };
    assert!(matches!(let_expr.body, Expr::Binary(_)));
}

#[test]
fn if_then_else_parses_brace_less_branches() {
    let program = parse_source("if c then 1 else 2", 0).expect("if-then-else should parse");
    let Statement::Expr { expr: Expr::If(if_expr), .. } = &program.statements[0] else {
        panic!("expected if expression statement")
    };
    assert!(if_expr.else_branch.is_some());
}

#[test]
fn if_let_then_else_parses_brace_less_branches() {
    let program = parse_source("if let Some(n) = v then n else 0", 0).expect("if-let-then should parse");
    let Statement::Expr { expr: Expr::IfLet(if_let), .. } = &program.statements[0] else {
        panic!("expected if-let expression statement")
    };
    assert!(if_let.else_branch.is_some());
}

#[test]
fn loop_then_forms_parse_with_brace_less_bodies() {
    parse_source("while c then f()", 0).expect("while-then should parse");
    parse_source("for x in xs then f(x)", 0).expect("for-then should parse");
    parse_source("while let Some(v) = q then f(v)", 0).expect("while-let-then should parse");
}

#[test]
fn braced_then_body_is_lexical_block() {
    let program = parse_source("while c then { f() }", 0).expect("while-then braced should parse");
    let Statement::Expr {
        expr: Expr::While(while_expr), ..
    } = &program.statements[0]
    else {
        panic!("expected while expression statement")
    };
    assert!(matches!(while_expr.body, Expr::LexicalBlock(_)));
}

#[test]
fn in_and_then_are_reserved_as_binding_names() {
    for src in ["let in = 1", "let then = 1"] {
        assert!(parse_source(src, 0).is_err(), "expected `{src}` to be rejected");
    }
}

#[test]
fn in_is_reserved_as_parameter_name() {
    assert!(parse_source("fn f(_ in: Int) -> Int { 1 }", 0).is_err());
}

#[test]
fn dangling_then_forms_are_rejected() {
    for src in ["let x = value then", "let x = then body", "if condition then"] {
        assert!(parse_source(src, 0).is_err(), "expected `{src}` to be rejected");
    }
}

#[test]
fn then_and_in_are_selectors_after_dot() {
    parse_source("Pipeline().then(1)", 0).expect("then selector should parse");
    parse_source("Bag().in(1)", 0).expect("in selector should parse");
}

#[test]
fn empty_braces_stay_record_literal_in_expression_position() {
    parse_source("Map.from({})", 0).expect("empty braces should stay a literal argument");
}

// --- `primitive` implies `native` ---

#[test]
fn primitive_class_implies_native_without_explicit_native() {
    let program = parse_source("primitive class Number {}\n", 0).expect("bare primitive class should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class statement")
    };
    assert!(class.is_primitive);
    assert_eq!(class.implementation, telos_common::modifier::ImplementationKind::Native);
}

#[test]
fn native_primitive_class_is_still_accepted() {
    let program = parse_source("native primitive class Number {}\n", 0).expect("redundant native primitive should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class statement")
    };
    assert!(class.is_primitive);
    assert_eq!(class.implementation, telos_common::modifier::ImplementationKind::Native);
}

#[test]
fn primitive_member_implies_native() {
    let program = parse_source("class C {\n  primitive raw() -> Int\n}\n", 0).expect("primitive member should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class statement")
    };
    let ClassMember::Method(method) = &class.members[0] else {
        panic!("expected method member")
    };
    assert!(method.is_primitive);
    assert_eq!(method.implementation, telos_common::modifier::ImplementationKind::Native);
}

#[test]
fn primitive_rejects_foreign_in_either_order() {
    for src in ["primitive foreign class Number {}\n", "foreign primitive class Number {}\n"] {
        assert!(parse_source(src, 0).is_err(), "expected `{src}` to be rejected");
    }
}

#[test]
fn primitive_native_order_is_rejected() {
    let result = parse_with_recovery("primitive native class Number {}\n", 0);
    assert!(
        result
            .errors
            .iter()
            .any(|e| matches!(&e.kind, SyntaxErrorKind::Message(msg) if msg.contains("modifier.order"))),
        "{:?}",
        result.errors
    );
}

#[test]
fn intrinsic_primitive_is_accepted_and_primitive_intrinsic_is_rejected() {
    let program = parse_source("intrinsic primitive class Number {}\n", 0).expect("intrinsic primitive should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class statement")
    };
    assert!(class.is_primitive);
    assert_eq!(class.implementation, telos_common::modifier::ImplementationKind::Native);
    let result = parse_with_recovery("primitive intrinsic class Number {}\n", 0);
    assert!(
        result
            .errors
            .iter()
            .any(|e| matches!(&e.kind, SyntaxErrorKind::Message(msg) if msg.contains("modifier.order"))),
        "{:?}",
        result.errors
    );
}

// --- Class-only modifiers follow the implementation modifier ---

#[test]
fn class_only_modifiers_follow_implementation_and_precede_class() {
    let source = "export primitive abstract base class Function is Object {}\n";
    let program = parse_source(source, 0).expect("canonical class modifier order should parse");
    let Statement::Class(class) = &program.statements[0] else {
        panic!("expected class declaration")
    };
    assert!(class.is_primitive);
    assert_eq!(class.implementation, telos_common::modifier::ImplementationKind::Native);
    assert!(class.is_abstract);
    assert!(class.is_base);
    assert_eq!(class.abstract_range.map(|range| source_slice(source, range)), Some("abstract"));
    assert_eq!(class.base_range.map(|range| source_slice(source, range)), Some("base"));
}

#[test]
fn class_only_modifiers_before_implementation_are_rejected() {
    for source in [
        "abstract primitive class Number {}\n",
        "base native class Resource {}\n",
        "sealed base primitive class Number {}\n",
    ] {
        let result = parse_with_recovery(source, 0);
        assert!(
            result
                .errors
                .iter()
                .any(|e| matches!(&e.kind, SyntaxErrorKind::Message(msg) if msg.contains("modifier.order"))),
            "expected modifier.order for {source:?}, got {:?}",
            result.errors
        );
    }
}
