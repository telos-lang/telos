use std::hash::Hasher;
use telos_type_meta::stable_hash::StableHasher;

use telos_ast::{
    StructuralHash,
    ast::{BehaviorMember, Expr, FunctionDef, ImplementationKind, MemberBody, Statement, selector_for_function},
    parse_source,
};
use telos_common::selector::{Selector, SelectorKind, SelectorKindPattern, SelectorSlot};

fn parse_function(source: &str) -> FunctionDef {
    let program = parse_source(source, 0).unwrap_or_else(|error| panic!("{source:?} should parse: {error:?}"));
    let [Statement::Function(function)] = program.statements.as_slice() else {
        panic!("expected one module function, got {:?}", program.statements);
    };
    function.clone()
}

fn structural_hash(value: &impl StructuralHash) -> u64 {
    let mut hasher = StableHasher::new();
    value.hash_structure(&mut hasher);
    hasher.finish()
}

#[test]
fn parse_top_level_function_reuses_method_signature_and_body() {
    let source = "fn clamp(_ value: Int, min: Int, max: Int) -> Int { value }\n";
    let function = parse_function(source);

    let BehaviorMember::Method(method) = &function.behavior else {
        panic!("expected Method behavior");
    };

    assert_eq!(method.name, "clamp");
    assert_eq!(
        selector_for_function(&function).unwrap(),
        Selector::method(
            "clamp",
            [
                SelectorSlot::Positional,
                SelectorSlot::Label("min".to_owned()),
                SelectorSlot::Label("max".to_owned()),
            ]
        )
        .unwrap()
    );
    assert_eq!(method.params.len(), 3);
    assert_eq!(method.params[0].label, None);
    assert_eq!(method.params[1].label.as_deref(), Some("min"));
    assert_eq!(method.implementation, ImplementationKind::Telos);
    assert!(matches!(method.body, MemberBody::Block(_)));
    assert_eq!(method.side, telos_ast::ast::MemberSideSyntax::Instance);
    assert!(!method.is_primitive);
    assert_eq!(&source[function.fn_range.start..function.fn_range.end], "fn");
}

#[test]
fn parse_generic_module_function() {
    let function = parse_function("fn identity<T>(_ value: T) -> T { value }\n");

    let BehaviorMember::Method(method) = &function.behavior else {
        panic!("expected Method behavior");
    };

    assert_eq!(method.generic_parameters.len(), 1);
    assert_eq!(method.generic_parameters[0].name, "T");
    assert_eq!(method.params.len(), 1);
    assert!(method.return_annotation.is_some());
}

#[test]
fn inline_export_modifier_parses_named_module_declarations() {
    let source = concat!(
        "export fn add(_ a: Int, _ b: Int) -> Int { a + b }\n",
        "export class Widget {}\n",
        "export data Signal()\n",
        "export trait Printable {}\n",
        "export type UserId = Int\n",
        "export let (left, right) = (1, 2)\n",
        "export const answer = 42\n",
    );
    let program = parse_source(source, 0).expect("inline exports parse on named top-level declarations");
    assert_eq!(program.statements.len(), 7);
    for statement in &program.statements {
        let export_range = match statement {
            Statement::Class(declaration) => declaration.export_range,
            Statement::Data(declaration) => declaration.export_range,
            Statement::Trait(declaration) => declaration.export_range,
            Statement::TypeDefinition(declaration) => declaration.export_range,
            Statement::Function(declaration) => declaration.export_range,
            Statement::Let(declaration) => declaration.export_range,
            other => panic!("unexpected statement: {other:?}"),
        };
        let export_range = export_range.expect("inline modifier range is retained");
        assert_eq!(&source[export_range.start..export_range.end], "export");
    }

    let const_function = parse_source("export const fn version -> Int { 1 }\n", 0).expect("export composes with function modifiers");
    let [Statement::Function(function)] = const_function.statements.as_slice() else {
        panic!("expected exported function, got {:?}", const_function.statements);
    };
    assert!(function.behavior.is_const());
    assert!(function.export_range.is_some());
}

#[test]
fn inline_export_modifier_keeps_legacy_exports_and_reexports_distinct() {
    let source = concat!(
        "export Remote from .dependency\n",
        "export fn local() -> Int { 1 }\n",
        "class Existing {}\n",
        "export Existing\n",
    );
    let program = parse_source(source, 0).expect("legacy export forms remain valid");
    assert_eq!(program.preamble.dependencies.len(), 1);
    assert!(matches!(
        program.preamble.dependencies.first(),
        Some(telos_ast::ast::DependencyDecl::ReExport(_))
    ));
    assert!(matches!(program.statements.last(), Some(Statement::Export(_))));
}

#[test]
fn inline_export_modifier_rejects_duplicate_and_non_declaration_targets() {
    for source in [
        "export export class Widget {}\n",
        "export impl T for U {}\n",
        "export 42\n",
        "export foo() {}\n",
        "class Widget { export fn hidden() -> Int { 1 } }\n",
    ] {
        assert!(parse_source(source, 0).is_err(), "{source:?} must be rejected");
    }
}

#[test]
fn getter_and_zero_argument_method_functions_keep_distinct_selector_forms() {
    let getter = parse_function("fn pi -> Float { 3.14 }\n");
    let method = parse_function("fn pi() -> Float { 3.14 }\n");

    assert_eq!(selector_for_function(&getter).unwrap(), Selector::getter("pi").unwrap());
    assert_eq!(selector_for_function(&method).unwrap(), Selector::method("pi", []).unwrap());
    assert_ne!(structural_hash(&getter), structural_hash(&method));
}

#[test]
fn setter_and_index_and_operator_module_functions_parse() {
    let setter = parse_function("fn mode=(_ value: Mode) -> Unit { }\n");
    assert_eq!(selector_for_function(&setter).unwrap(), Selector::setter("mode").unwrap());
    assert!(matches!(setter.behavior, BehaviorMember::Setter(_)));

    let index_get = parse_function("fn [_ key: Symbol] -> Option<Value> { Option.None }\n");
    assert_eq!(
        selector_for_function(&index_get).unwrap(),
        Selector::subscript_get([SelectorSlot::Positional]).unwrap()
    );
    assert!(matches!(index_get.behavior, BehaviorMember::Index(_)));

    let index_set = parse_function("fn [_ key: Symbol]=(_ value: Value) -> Unit { }\n");
    assert_eq!(
        selector_for_function(&index_set).unwrap(),
        Selector::subscript_set([SelectorSlot::Positional]).unwrap()
    );
    assert!(matches!(index_set.behavior, BehaviorMember::Index(_)));

    let operator = parse_function("fn +(_ offset: Offset) -> Offset { offset }\n");
    assert_eq!(
        selector_for_function(&operator).unwrap(),
        Selector::method("+", [SelectorSlot::Positional]).unwrap()
    );
    assert!(matches!(operator.behavior, BehaviorMember::Method(_)));
}

#[test]
fn const_and_implementation_modifiers_are_preserved_independently() {
    let const_function = parse_function("const fn cells(rows: Int, columns: Int) -> Int { rows * columns }\n");
    assert!(const_function.behavior.is_const());
    assert!(const_function.behavior.const_range().is_some());
    assert_eq!(const_function.behavior.implementation(), ImplementationKind::Telos);
    assert_ne!(
        structural_hash(&const_function),
        structural_hash(&parse_function("fn cells(rows: Int, columns: Int) -> Int { rows * columns }\n"))
    );

    let native_getter = parse_function("native fn platformName -> String\n");
    assert!(!native_getter.behavior.is_const());
    assert_eq!(native_getter.behavior.implementation(), ImplementationKind::Native);
    assert!(matches!(native_getter.behavior.body(), MemberBody::Declaration));
    assert_eq!(selector_for_function(&native_getter).unwrap(), Selector::getter("platformName").unwrap());

    let const_native = parse_function("const native fn pageSize() -> Int\n");
    assert!(const_native.behavior.is_const());
    assert_eq!(const_native.behavior.implementation(), ImplementationKind::Native);
    assert!(matches!(const_native.behavior.body(), MemberBody::Declaration));

    let intrinsic = parse_function("intrinsic fn typeTag() -> Type\n");
    assert_eq!(intrinsic.behavior.implementation(), ImplementationKind::Intrinsic);
    assert!(matches!(intrinsic.behavior.body(), MemberBody::Declaration));
}

#[test]
fn module_expression_has_a_distinct_ast_node() {
    let program = parse_source("module\n", 0).expect("module expression parses at top level");
    assert!(matches!(
        &program.statements[0],
        Statement::Expr {
            expr: Expr::CurrentModule { .. },
            ..
        }
    ));

    let function = parse_function("fn owner() -> Module { module }\n");
    let MemberBody::Block(body) = function.behavior.body() else {
        panic!("expected function body");
    };
    assert!(matches!(
        &body[0],
        Statement::Expr {
            expr: Expr::CurrentModule { .. },
            ..
        }
    ));
}

#[test]
fn function_hash_ignores_source_ranges_but_includes_behavior() {
    let compact = parse_function("fn pi() -> Float { 3.14 }\n");
    let shifted = parse_function("\nfn pi() -> Float { 3.14 }\n");
    let getter = parse_function("fn pi -> Float { 3.14 }\n");

    assert_eq!(structural_hash(&compact), structural_hash(&shifted));
    assert_ne!(structural_hash(&compact), structural_hash(&getter));
}

#[test]
fn module_expression_hash_ignores_its_source_range() {
    let compact = parse_source("module\n", 0).expect("module expression parses");
    let shifted = parse_source("\nmodule\n", 0).expect("module expression parses after a blank line");
    assert_eq!(structural_hash(&compact), structural_hash(&shifted));
}

#[test]
fn module_functions_reject_unsupported_modifiers_and_body_forms() {
    for source in [
        "private fn hidden() -> Int {}\n",
        "protected fn hidden() -> Int {}\n",
        "module fn hidden() -> Int {}\n",
        "package fn hidden() -> Int {}\n",
        "internal fn hidden() -> Int {}\n",
        "foreign fn external() -> Int\n",
        "primitive fn raw() -> Int\n",
        "fn missing_body() -> Int\n",
        "native fn has_body() -> Int {}\n",
        "intrinsic fn has_body() -> Int {}\n",
    ] {
        assert!(parse_source(source, 0).is_err(), "expected function rejection: {source:?}");
    }
}

#[test]
fn functions_are_rejected_outside_module_scope() {
    for source in [
        "fn outer() -> Unit {\n  fn inner() -> Unit {}\n}\n",
        "class C {\n  fn method() -> Unit {}\n}\n",
        "impl C {\n  fn method() -> Unit {}\n}\n",
        "data D {\n  fn method() -> Unit\n}\n",
    ] {
        assert!(parse_source(source, 0).is_err(), "function outside module scope should fail: {source:?}");
    }

    let error = parse_source("fn outer() -> Unit {\n  fn inner() -> Unit {}\n}\n", 0).expect_err("nested function must fail");
    assert!(
        error.to_string().contains("declaration.fn-not-top-level"),
        "unexpected nested-function diagnostic: {error}"
    );
}

#[test]
fn module_functions_require_typed_parameters_and_an_explicit_result() {
    for (source, expected) in [
        (
            "fn untyped(value) -> Int { value }\n",
            "module function parameters require explicit type annotations",
        ),
        (
            "fn no_result(value: Int) { value }\n",
            "module functions require an explicit `-> Type` result annotation",
        ),
        ("fn no_result() { 1 }\n", "module functions require an explicit `-> Type` result annotation"),
        (
            "fn no_result_getter { 1 }\n",
            "module function getters require an explicit `-> Type` result annotation",
        ),
        ("native fn no_result()\n", "module functions require an explicit `-> Type` result annotation"),
        (
            "intrinsic fn no_result_getter\n",
            "module function getters require an explicit `-> Type` result annotation",
        ),
        (
            "fn mode=(_ value: Mode) { }\n",
            "module functions require an explicit `-> Type` result annotation",
        ),
        (
            "fn mode=(_ value) -> Unit { }\n",
            "module function parameters require explicit type annotations",
        ),
        ("fn [key] -> Int { 1 }\n", "parameters require explicit type annotations"),
        (
            "fn [_ key: Symbol] { Option.None }\n",
            "index getters require an explicit `-> Type` result annotation",
        ),
        (
            "fn [_ key: Symbol]=(_ value) -> Unit { }\n",
            "module function parameters require explicit type annotations",
        ),
    ] {
        let error = parse_source(source, 0).expect_err("signature rule must reject");
        assert!(error.to_string().contains(expected), "unexpected diagnostic for {source:?}: {error}");
    }
}

#[test]
fn import_and_export_items_preserve_exact_selectors_and_patterns() {
    let source = concat!(
        "from math import getValue, putValue=(_), parse(...), field=\n",
        "export getValue, putValue=(_), parse(...) as decode, field=\n",
        "export all...\n",
        "let after = true\n",
    );
    let program = parse_source(source, 0).expect("selector-aware import and export items parse");

    let telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(import)) = &program.preamble.dependencies[0] else {
        panic!("expected selective import");
    };
    assert_eq!(
        import.items[0].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Exact(Selector::getter("getValue").unwrap())
    );
    assert_eq!(
        import.items[1].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Exact(Selector::setter("putValue").unwrap())
    );
    assert!(matches!(
        import.items[2].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)
            if pattern.kind == SelectorKindPattern::Exact(SelectorKind::Method)
    ));
    assert!(matches!(
        import.items[3].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)
            if pattern.kind == SelectorKindPattern::NamedAccessors
    ));

    let [Statement::Export(export), Statement::Export(family_export), Statement::Let(_)] = &program.statements[..] else {
        panic!("expected explicit exports followed by a binding");
    };
    assert_eq!(
        export.items[0].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Exact(Selector::getter("getValue").unwrap())
    );
    assert_eq!(
        export.items[1].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Exact(Selector::setter("putValue").unwrap())
    );
    assert!(matches!(
        export.items[2].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)
            if pattern.kind == SelectorKindPattern::Exact(SelectorKind::Method)
    ));
    assert_eq!(export.items[2].alias.as_ref().unwrap().name, "decode");
    assert!(matches!(
        export.items[3].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)
            if pattern.kind == SelectorKindPattern::NamedAccessors
    ));
    assert!(matches!(
        family_export.items[0].selector.normalize().unwrap(),
        telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)
            if pattern.kind == SelectorKindPattern::AnyNamed
    ));
}
