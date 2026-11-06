//! Visibility scenarios are kept separate from family identity tests.

#[test]
fn visibility_scenarios_require_cross_module_fixture_support() {
    let source = "data Public { Ready }\nclass Test { run() -> Dynamic { Public::Ready } }\n";
    let parsed = telos_ast::parse_source(source, 0).expect("visibility baseline should parse");
    assert!(!parsed.statements.is_empty(), "gated visibility test must retain an executable source fixture");
}
