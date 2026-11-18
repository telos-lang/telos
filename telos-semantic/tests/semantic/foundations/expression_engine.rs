use telos_ast::parse_source;
use telos_modules::identity::ModuleId;
use telos_native_meta::UniverseKey;
use telos_semantic::DeclarationId;
use telos_semantic::checker::check_program;
use telos_semantic::declarations::{DeclarationTypeTable, bootstrap_universe_declarations};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::types::annotation::SimpleTypeResolver;
use telos_semantic::types::relation::MapTypeHierarchy;
use telos_semantic::types::store::TypeStore;

fn setup_phase2_env() -> (TypeStore, MapTypeHierarchy, SimpleTypeResolver, DeclarationTypeTable, ModuleId) {
    let mut store = TypeStore::new();
    let mut hierarchy = MapTypeHierarchy::new();
    let mut resolver = SimpleTypeResolver::new();
    let module = ModuleId::universe_root();

    let declarations = bootstrap_universe_declarations(&mut store, &telos_semantic::core_surface::universe_declaration);
    if let Some(builtins) = telos_semantic::typing_builtins::TypingBuiltins::shared() {
        resolver.insert("Dynamic", builtins.dynamic.clone());
    }

    let int_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Int);
    let float_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Float);
    let string_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::String);
    let bool_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Bool);
    let list_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::List);
    let map_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Map);
    let set_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Set);
    let symbol_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Symbol);
    let obj_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Object);
    let num_decl = telos_semantic::core_surface::universe_declaration(UniverseKey::Number);

    hierarchy.insert(num_decl.clone(), obj_decl.clone());
    hierarchy.insert(int_decl.clone(), num_decl.clone());
    hierarchy.insert(float_decl.clone(), num_decl.clone());
    hierarchy.insert(string_decl.clone(), obj_decl.clone());
    hierarchy.insert(bool_decl.clone(), obj_decl.clone());
    hierarchy.insert(list_decl.clone(), obj_decl.clone());
    hierarchy.insert(map_decl.clone(), obj_decl.clone());
    hierarchy.insert(set_decl.clone(), obj_decl.clone());
    hierarchy.insert(symbol_decl.clone(), obj_decl.clone());

    resolver.insert("Int", int_decl);
    resolver.insert("Float", float_decl);
    resolver.insert("String", string_decl);
    resolver.insert("Bool", bool_decl);
    resolver.insert("List", list_decl);
    resolver.insert("Map", map_decl);
    resolver.insert("Set", set_decl);
    resolver.insert("Symbol", symbol_decl);
    resolver.insert("Object", obj_decl);
    resolver.insert("Number", num_decl);
    resolver.insert("Nil", telos_semantic::core_surface::universe_declaration(UniverseKey::Nil));

    (store, hierarchy, resolver, declarations, module)
}

#[test]
fn test_literal_and_collection_typing() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
const a = 42
const b = 3.14
const c = "telos"
const d = true
const e = #test
let f: List<Int> = [1, 2, 3]
const g = Map { key: 100 }
const i = (1, "two")
const j = { name: "Alice", age: 30 }
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "expected no errors, got: {:?}", report.diagnostics);
}

#[test]
fn test_block_and_control_flow_typing() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class Calculator {
  compute -> Int {
    10 + 20
  }
  emptyBlock -> Nil {
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "expected no errors, got: {:?}", report.diagnostics);
}

#[test]
fn test_binary_and_unary_as_message_sends() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class Arith {
  calc -> Int {
    1 + 2 * 3
  }
  negate -> Int {
    -42
  }
  check -> Bool {
    not (1 < 2)
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "expected no errors, got: {:?}", report.diagnostics);
}

#[test]
fn test_keyword_and_positional_callable_matching() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class Navigator {
  move(from a: Int, to b: Int) -> Int {
    a + b
  }
  navigate -> Int {
    self.move(from: 10, to: 20)
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "expected no errors, got: {:?}", report.diagnostics);
}

#[test]
fn test_keyword_argument_mismatch_detected() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class Navigator {
  move(from a: Int, to b: Int) -> Int {
    a + b
  }
  navigate -> Int {
    self.move(from: "invalid", to: 20)
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(report.has_errors(), "expected error on keyword argument mismatch");
    assert_eq!(report.diagnostics[0].code, DiagnosticCode::ArgumentMismatch);
}

#[test]
fn test_mixed_positional_and_keyword_argument_mismatches_detected() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class Navigator {
  move(_ value: Int, to target: Int) -> Int {
    value + target
  }
  navigate -> Int {
    self.move("invalid", to: "also invalid")
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    let mismatches = report
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::ArgumentMismatch)
        .count();
    assert_eq!(mismatches, 2, "both positional and keyword arguments must use shared assignability");
}

#[test]
fn test_member_and_subscript_typing() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class Buffer {
  _capacity: Int = 1024

  capacity -> Int {
    _capacity
  }

  testAccess -> Int {
    self.capacity
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "expected no errors, got: {:?}", report.diagnostics);
}

#[test]
fn test_local_constraint_inference() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class CollectionUser {
  process -> Dynamic {
    let xs: List<Int> = []
    xs.add(42)
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "expected no errors, got: {:?}", report.diagnostics);
}

#[test]
fn test_dynamic_resilience() {
    let (mut store, hier, resolver, decls, module) = setup_phase2_env();
    let source = r#"
class DynamicHandler {
  handle(rawEvent: Dynamic) -> Dynamic {
    rawEvent.trigger(1, 2, 3)
    rawEvent.payload[0]
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(!report.has_errors(), "dynamic message sends must not produce false errors");
}

#[test]
fn test_for_loop_protocol_custom_iterable() {
    let (mut store, hier, mut resolver, decls, module) = setup_phase2_env();
    let stream_decl = DeclarationId::new(module.clone(), "MyCustomStream".into());
    resolver.insert("MyCustomStream", stream_decl);
    let source = r#"
class MyCustomStream {
  iteratorValue -> String {
    "item"
  }
}

class StreamUser {
  process(stream: MyCustomStream) -> Dynamic {
    for item in stream {
      const s: String = item
    }
  }
}
"#;
    let program = parse_source(source, 0).expect("valid parse");
    let report = check_program(&mut store, &hier, &resolver, &decls, module, &program);
    assert!(
        !report.has_errors(),
        "protocol-derived for loop typing should succeed for custom iterable, got: {:?}",
        report.diagnostics
    );
}
