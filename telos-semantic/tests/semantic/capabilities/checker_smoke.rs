use crate::semantic::support::Fixture;
use telos_ast::parse_source;
use telos_modules::identity::ModuleId;
use telos_native_meta::UniverseKey;
use telos_semantic::checker::check_program;
use telos_semantic::declarations::{DeclarationTypeTable, bootstrap_universe_declarations};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::types::annotation::SimpleTypeResolver;
use telos_semantic::types::relation::MapTypeHierarchy;
use telos_semantic::types::store::TypeStore;

pub fn setup_test_env() -> (TypeStore, MapTypeHierarchy, SimpleTypeResolver, DeclarationTypeTable, ModuleId) {
    let mut store = TypeStore::new();
    let mut hierarchy = MapTypeHierarchy::new();
    let mut resolver = SimpleTypeResolver::new();
    let module = ModuleId::universe_root();

    let declarations = bootstrap_universe_declarations(&mut store, &telos_semantic::core_surface::universe_declaration);

    let int_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Int);
    let string_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::String);
    let bool_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Bool);
    let obj_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Object);
    let num_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Number);

    hierarchy.insert(num_decl.clone(), obj_decl.clone());
    hierarchy.insert(int_decl.clone(), num_decl.clone());
    hierarchy.insert(string_decl.clone(), obj_decl.clone());
    hierarchy.insert(bool_decl.clone(), obj_decl.clone());

    resolver.insert("Int", int_decl);
    resolver.insert("String", string_decl);
    resolver.insert("Bool", bool_decl);
    resolver.insert("Object", obj_decl);
    resolver.insert("Number", num_decl);
    if let Some(builtins) = telos_semantic::typing_builtins::TypingBuiltins::shared() {
        resolver.insert("Dynamic", builtins.dynamic.clone());
    }

    (store, hierarchy, resolver, declarations, module)
}

#[test]
fn checks_valid_const_and_let_bindings() {
    let (mut store, hier, resolver, decls, module) = setup_test_env();
    let source = "const count: Int = 1\nlet name: String = \"telos\"\n";
    let program = parse_source(source, 0).expect("valid parse");

    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "expected no errors, got: {:?}", report.diagnostics);
}

#[test]
fn detects_binding_initializer_mismatch() {
    let (mut store, hier, resolver, decls, module) = setup_test_env();
    let source = "const count: String = 1\n";
    let program = parse_source(source, 0).expect("valid parse");

    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(report.has_errors(), "expected binding mismatch error");
    assert_eq!(report.diagnostics[0].code, DiagnosticCode::BindingInitializerMismatch);
}

#[test]
fn detects_method_return_mismatch() {
    let source = "class Port {\n  number -> Int {\n    \"8080\"\n  }\n}\n";
    let fixture = Fixture::new(source);
    assert_eq!(fixture.diagnostics(DiagnosticCode::ReturnMismatch).len(), 1, "expected return mismatch error");
}

#[test]
fn detects_field_default_mismatch() {
    let (mut store, hier, resolver, decls, module) = setup_test_env();
    let source = "class Config {\n  _port: Int = \"invalid\"\n}\n";
    let program = parse_source(source, 0).expect("valid parse");

    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(report.has_errors(), "expected field default mismatch error");
    assert_eq!(report.diagnostics[0].code, DiagnosticCode::FieldMismatch);
}

#[test]
fn unannotated_dynamic_code_has_no_false_errors() {
    let (mut store, hier, resolver, decls, module) = setup_test_env();
    let source = "const x = 1\nlet y = \"hello\"\nclass DynamicClass {\n  compute(_ a: Dynamic, _ b: Dynamic) -> Dynamic {\n    a + b\n  }\n}\n";
    let program = parse_source(source, 0).expect("valid parse");

    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(
        !report.has_errors(),
        "dynamic unannotated code should have no errors: {:#?}",
        report.diagnostics
    );
}
