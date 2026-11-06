use telos_ast::parse_source;

#[test]
fn method_results_are_required_in_all_declaration_contexts() {
    for source in [
        "class Untyped { value() { 1 } }",
        "class Leaf { Self.value() { 1 } }",
        "class Probe { Self.explicit() { return 42 } }",
        "class Probe { Self.binding() { const x = 42 } }",
        "class Probe { Self.abrupt() { throw 42 } }",
        "class Probe { Self.loop() { Probe.loop() } }",
        "class Probe { Self.f() { g() } Self.g() { f() } }",
        "class Factory { Self.make(_ flag: Bool) { if flag { 1 } else { 2 } } }",
        "trait Tagged { tag() { \"default\" } }",
        "trait Contract { self_value() { self } }",
        "impl User { value() { 1 } }",
    ] {
        let error = parse_source(source, 0).expect_err("method without result annotation must be rejected");
        assert!(
            error.to_string().contains("methods require an explicit `-> Type` result annotation"),
            "unexpected diagnostic for {source:?}: {error}"
        );
    }
}

#[test]
fn constructors_are_rejected_inside_implementations() {
    assert!(parse_source("impl User { init Self() {} }", 0).is_err());
}
