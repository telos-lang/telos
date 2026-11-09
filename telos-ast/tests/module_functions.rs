use std::hash::{DefaultHasher, Hasher};

use telos_ast::{
    StructuralHash, parse_source,
    ast::{Expr, FunctionDef, FunctionSelectorForm, ImplementationKind, MemberBody, Statement},
};

fn parse_function(source: &str) -> FunctionDef {
    let program = parse_source(source, 0).unwrap_or_else(|error| panic!("{source:?} should parse: {error:?}"));
    let [Statement::Function(function)] = program.statements.as_slice() else {
        panic!("expected one module function, got {:?}", program.statements);
    };
    function.clone()
}

fn structural_hash(value: &impl StructuralHash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash_structure(&mut hasher);
    hasher.finish()
}

#[test]
fn parse_top_level_function_reuses_method_signature_and_body() {
    let source = "fn clamp(_ value: Int, min: Int, max: Int) -> Int { value }\n";
    let function = parse_function(source);

    assert_eq!(function.method.name, "clamp");
    assert_eq!(function.selector_form, FunctionSelectorForm::Method);
    assert_eq!(function.method.params.len(), 3);
    assert_eq!(function.method.params[0].label, None);
    assert_eq!(function.method.params[1].label.as_deref(), Some("min"));
    assert_eq!(function.method.implementation, ImplementationKind::Telos);
    assert!(matches!(function.method.body, MemberBody::Block(_)));
    assert_eq!(function.method.side, telos_ast::ast::MemberSideSyntax::Instance);
    assert!(!function.method.is_primitive);
    assert_eq!(&source[function.fn_range.start..function.fn_range.end], "fn");
}

#[test]
fn parse_generic_module_function() {
    let function = parse_function("fn identity<T>(_ value: T) -> T { value }\n");

    assert_eq!(function.method.generic_parameters.len(), 1);
    assert_eq!(function.method.generic_parameters[0].name, "T");
    assert_eq!(function.method.params.len(), 1);
    assert!(function.method.return_annotation.is_some());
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
    assert!(function.method.is_const);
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
        "export foo()\n",
        "class Widget { export fn hidden() -> Int { 1 } }\n",
    ] {
        assert!(parse_source(source, 0).is_err(), "{source:?} must be rejected");
    }
}

#[test]
fn getter_and_zero_argument_method_functions_keep_distinct_selector_forms() {
    let getter = parse_function("fn pi -> Float { 3.14 }\n");
    let method = parse_function("fn pi() -> Float { 3.14 }\n");

    assert_eq!(getter.selector_form, FunctionSelectorForm::Getter);
    assert_eq!(method.selector_form, FunctionSelectorForm::Method);
    assert!(getter.method.params.is_empty());
    assert!(method.method.params.is_empty());
    assert_ne!(structural_hash(&getter), structural_hash(&method));
}

#[test]
fn const_and_implementation_modifiers_are_preserved_independently() {
    let const_function = parse_function("const fn cells(rows: Int, columns: Int) -> Int { rows * columns }\n");
    assert!(const_function.method.is_const);
    assert!(const_function.method.const_range.is_some());
    assert_eq!(const_function.method.implementation, ImplementationKind::Telos);
    assert_ne!(
        structural_hash(&const_function),
        structural_hash(&parse_function("fn cells(rows: Int, columns: Int) -> Int { rows * columns }\n"))
    );

    let native_getter = parse_function("native fn platformName -> String\n");
    assert!(!native_getter.method.is_const);
    assert_eq!(native_getter.method.implementation, ImplementationKind::Native);
    assert!(matches!(native_getter.method.body, MemberBody::Declaration));
    assert_eq!(native_getter.selector_form, FunctionSelectorForm::Getter);

    let const_native = parse_function("const native fn pageSize() -> Int\n");
    assert!(const_native.method.is_const);
    assert_eq!(const_native.method.implementation, ImplementationKind::Native);
    assert!(matches!(const_native.method.body, MemberBody::Declaration));

    let intrinsic = parse_function("intrinsic fn typeTag() -> Type\n");
    assert_eq!(intrinsic.method.implementation, ImplementationKind::Intrinsic);
    assert!(matches!(intrinsic.method.body, MemberBody::Declaration));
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
    let MemberBody::Block(body) = function.method.body else {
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
fn function_hash_ignores_source_ranges_but_includes_selector_form() {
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
    assert!(error.to_string().contains("declaration.fn-not-top-level"), "unexpected nested-function diagnostic: {error}");
}

#[test]
fn module_functions_require_typed_parameters_and_an_explicit_result() {
    for (source, expected) in [
        ("fn untyped(value) -> Int { value }\n", "module function parameters require explicit type annotations"),
        ("fn no_result(value: Int) { value }\n", "module functions require an explicit `-> Type` result annotation"),
        ("fn no_result() { 1 }\n", "module functions require an explicit `-> Type` result annotation"),
        ("fn no_result_getter { 1 }\n", "module function getters require an explicit `-> Type` result annotation"),
        ("native fn no_result()\n", "module functions require an explicit `-> Type` result annotation"),
        ("intrinsic fn no_result_getter\n", "module function getters require an explicit `-> Type` result annotation"),
    ] {
        let error = parse_source(source, 0).expect_err("signature rule must reject");
        assert!(error.to_string().contains(expected), "unexpected diagnostic for {source:?}: {error}");
    }
}
