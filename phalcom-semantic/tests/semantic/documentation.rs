use std::sync::Arc;

use phalcom_ast::parse;
use phalcom_common::selector::{Selector, SelectorSlot};
use phalcom_compiler_artifact::presentation::{DocumentationRetentionV1, PortableApiSymbolKind};
use phalcom_modules::{DeclarationId, ModuleId};
use phalcom_semantic::analyze_single_module;
use phalcom_semantic::api_surface::build_api_surface;
use phalcom_semantic::documentation::{DocumentationOwnerId, ResolvedDocDirective};
use phalcom_semantic::identity::{CallableId, DispatchSide};
use telos_doc::DocDiagnosticCode;

#[test]
fn class_and_method_doc_attachment_and_param_resolution() {
    let source = r#"//! Module documentation for test_doc.

/// Class documentation for Counter.
class Counter {
    /// Increments the counter by amount.
    ///
    /// @param amount Amount to increment by.
    increment(_ amount: Int) -> Int {
        amount
    }
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program))
        .expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let doc_index = snapshot.documentation();

    // 1. Module doc check
    let module_owner = DocumentationOwnerId::Module(module_id.clone());
    let module_doc = doc_index.get(&module_owner).expect("has module doc");
    assert_eq!(module_doc.summary.as_deref(), Some("Module documentation for test_doc."));

    // 2. Class doc check via EditorSemanticQuery
    let class_decl_id = DeclarationId::new(module_id.clone(), "Counter".into());
    let class_doc = snapshot.editor().declaration_documentation(&class_decl_id).expect("has class doc");
    assert_eq!(class_doc.summary.as_deref(), Some("Class documentation for Counter."));

    // 3. Method doc check via EditorSemanticQuery
    let inc_selector = Selector::method("increment", [SelectorSlot::Positional]).unwrap();
    let inc_callable = CallableId::new(class_decl_id.clone(), inc_selector, DispatchSide::Instance);
    let inc_doc = snapshot.editor().callable_documentation(&inc_callable).expect("has increment(_) doc");

    assert_eq!(inc_doc.summary.as_deref(), Some("Increments the counter by amount."));
    assert_eq!(inc_doc.directives.len(), 1);
    match &inc_doc.directives[0] {
        ResolvedDocDirective::Param(param_doc) => {
            assert_eq!(param_doc.authored_name.as_ref(), "amount");
            assert!(param_doc.parameter_id.is_some(), "parameter should be resolved to CallableParameterId");
            assert_eq!(param_doc.description.as_ref(), "Amount to increment by.");
        }
        other => panic!("expected Param directive, got {other:?}"),
    }
}

#[test]
fn detached_doc_produces_dangling_diagnostic() {
    let source = r#"/// Detached doc comment followed by blank line.

class DetachedExample {}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program))
        .expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let diags = snapshot.documentation().diagnostics_for_module(&module_id);
    assert!(
        diags.iter().any(|d| d.code == DocDiagnosticCode::Dangling),
        "expected dangling diagnostic, got: {diags:?}"
    );
}

#[test]
fn unknown_parameter_produces_diagnostic() {
    let source = r#"class Target {
    /// Bad param reference.
    ///
    /// @param non_existent This parameter does not exist!
    test(real_param: Int) {}
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program))
        .expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let diags = snapshot.documentation().diagnostics_for_module(&module_id);
    assert!(
        diags.iter().any(|d| d.code == DocDiagnosticCode::UnknownParameter),
        "expected unknown parameter diagnostic, got: {diags:?}"
    );
}

#[test]
fn data_declaration_and_variant_doc_attachment() {
    let source = r#"/// Represents a computation outcome.
///
/// @typeparam T Success payload type.
/// @typeparam E Error payload type.
data Outcome<T, E> {
    /// Successful computation.
    ///
    /// @param value The value computed.
    Success(_ value: T)

    /// Failed computation.
    ///
    /// @param err The error produced.
    Failure(_ err: E)
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program))
        .expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let doc_index = snapshot.documentation();

    // Check Outcome declaration doc
    let outcome_decl = DeclarationId::new(module_id.clone(), "Outcome".into());
    let outcome_doc = snapshot.editor().declaration_documentation(&outcome_decl).expect("Outcome doc attached");
    assert_eq!(outcome_doc.summary.as_deref(), Some("Represents a computation outcome."));

    // Check that there are docs in the index
    assert!(!doc_index.is_empty());
}

#[test]
fn api_surface_enumerates_all_declarations_including_undocumented() {
    let source = r#"/// Documented Counter.
class Counter {
    /// Increments by amount.
    increment(_ amount: Int) -> Int {
        amount
    }
}

class UndocumentedHelper {}

trait Doable {
    action()
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let surface = build_api_surface(&snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let symbol_names: Vec<&str> = surface.symbols.iter().map(|s| s.name.as_ref()).collect();
    assert!(symbol_names.contains(&"Counter"), "must contain Counter: {symbol_names:?}");
    assert!(
        symbol_names.contains(&"UndocumentedHelper"),
        "must contain UndocumentedHelper: {symbol_names:?}"
    );
    assert!(symbol_names.contains(&"Doable"), "must contain Doable: {symbol_names:?}");

    let counter_sym = surface.symbols.iter().find(|s| s.name.as_ref() == "Counter").unwrap();
    assert_eq!(counter_sym.kind, PortableApiSymbolKind::Class);
    assert!(counter_sym.documented);
    assert!(counter_sym.signature_id.is_some());

    let helper_sym = surface.symbols.iter().find(|s| s.name.as_ref() == "UndocumentedHelper").unwrap();
    assert_eq!(helper_sym.kind, PortableApiSymbolKind::Class);
    assert!(!helper_sym.documented, "UndocumentedHelper should not be marked documented");

    let doable_sym = surface.symbols.iter().find(|s| s.name.as_ref() == "Doable").unwrap();
    assert_eq!(doable_sym.kind, PortableApiSymbolKind::Trait);

    // Member check
    assert_eq!(counter_sym.members.len(), 1);
    assert_eq!(counter_sym.members[0].name.as_ref(), "increment");
    assert_eq!(counter_sym.members[0].kind, PortableApiSymbolKind::Method);
    assert!(counter_sym.members[0].signature_id.is_some());

    // Signatures exist
    let sig_id = counter_sym.signature_id.as_deref().unwrap();
    assert!(surface.signatures.iter().any(|s| s.id.as_ref() == sig_id));

    let member_sig_id = counter_sym.members[0].signature_id.as_deref().unwrap();
    assert!(surface.signatures.iter().any(|s| s.id.as_ref() == member_sig_id));

    // Coverage eligibility
    assert!(surface.total_eligible >= 4); // Module + 3 decls + member
}
