use std::sync::Arc;

use phalcom_ast::parse;
use phalcom_common::selector::{Selector, SelectorSlot};
use phalcom_compiler_artifact::presentation::{DocumentationRetentionV1, PortableApiMemberKindV1, PortableApiSignatureElementV1, PortableApiSymbolKind};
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
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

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
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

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
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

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
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let doc_index = snapshot.documentation();

    // Check Outcome declaration doc
    let outcome_decl = DeclarationId::new(module_id.clone(), "Outcome".into());
    let outcome_doc = snapshot.editor().declaration_documentation(&outcome_decl).expect("Outcome doc attached");
    assert_eq!(outcome_doc.summary.as_deref(), Some("Represents a computation outcome."));

    // Check that there are docs in the index
    assert!(!doc_index.is_empty());
}

fn flat_text(elements: &[PortableApiSignatureElementV1]) -> String {
    elements
        .iter()
        .map(|element| match element {
            PortableApiSignatureElementV1::Token { text, .. } => text.as_ref(),
            PortableApiSignatureElementV1::Break { flat } => flat.as_ref(),
            _ => "",
        })
        .collect()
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
    assert_eq!(counter_sym.members[0].kind, PortableApiMemberKindV1::Method);
    assert!(counter_sym.members[0].signature_id.is_some());

    // Signatures exist
    let sig_id = counter_sym.signature_id.as_deref().unwrap();
    assert!(surface.signatures.iter().any(|s| s.id.as_ref() == sig_id));

    let member_sig_id = counter_sym.members[0].signature_id.as_deref().unwrap();
    assert!(surface.signatures.iter().any(|s| s.id.as_ref() == member_sig_id));

    // Coverage eligibility
    assert!(surface.total_eligible >= 4); // 3 decls + member
}

#[test]
fn api_surface_lists_every_enum_variant_as_an_anchored_member() {
    let source = r#"/// A computation outcome.
data Outcome<T, E> {
    /// Successful computation.
    ///
    /// @param value The value computed.
    Success(_ value: T)

    Failure(_ err: E)

    Pending

    Request { method: Int, path: String }
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let outcome_decl = DeclarationId::new(module_id.clone(), "Outcome".into());
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let surface = build_api_surface(&snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let outcome = surface.symbols.iter().find(|s| s.name.as_ref() == "Outcome").expect("Outcome symbol");
    assert_eq!(outcome.kind, PortableApiSymbolKind::Data);
    assert!(matches!(
        outcome.shape,
        phalcom_compiler_artifact::presentation::PortableApiDeclarationShapeV1::DataSum
    ));

    let signature_text = |id: &str| -> String {
        let signature = surface.signatures.iter().find(|s| s.id.as_ref() == id).expect("signature present");
        flat_text(&signature.elements)
    };
    let declaration = signature_text(outcome.signature_id.as_deref().unwrap());
    assert!(
        declaration.starts_with("data Outcome<T: Type, E: Type>\n{"),
        "complete data declaration: {declaration}"
    );
    assert!(declaration.contains("Success(_ value: T)"), "variant is retained in declaration: {declaration}");
    assert!(
        declaration.contains("Request { method: Int, path: String }"),
        "record payload is retained in declaration: {declaration}"
    );

    // Declaration order, one anchor per variant. Anchors carry the full selector, so overloads cannot collide.
    let variants: Vec<_> = outcome
        .members
        .iter()
        .filter(|member| member.kind == PortableApiMemberKindV1::Variant)
        .collect();
    let anchors: Vec<&str> = variants.iter().map(|member| member.anchor.as_ref()).collect();
    assert_eq!(
        anchors,
        ["Success(_):variant", "Failure(_):variant", "Pending:variant", "Request(method,path):variant"]
    );
    assert!(variants.iter().all(|member| member.dispatch_side.is_none()));

    // Payload fields are members of their variant: Success(1) + Failure(1) + Request(2).
    let fields: Vec<_> = outcome
        .members
        .iter()
        .filter(|member| member.kind == PortableApiMemberKindV1::VariantField)
        .collect();
    assert_eq!(fields.len(), 4);
    assert!(fields.iter().all(|field| field.parent.is_some()));
    let signatures: Vec<String> = variants
        .iter()
        .map(|member| signature_text(member.signature_id.as_deref().expect("variant has a signature")))
        .collect();
    assert_eq!(
        signatures,
        ["Success(_ value: T)", "Failure(_ err: E)", "Pending", "Request { method: Int, path: String }"]
    );

    // Documentation attaches per variant; the undocumented variant is still listed.
    assert_eq!(variants[0].summary.as_deref(), Some("Successful computation."));
    assert!(variants[2].summary.is_none(), "undocumented variant must carry no summary");
    let success_id = snapshot.enum_semantics.enum_info(&outcome_decl).unwrap().variants[0].clone();
    let success_doc = snapshot.documentation.get(&DocumentationOwnerId::Variant(success_id)).expect("variant docs attach");
    assert!(success_doc.directives.iter().any(|directive| matches!(directive, ResolvedDocDirective::Param(param) if param.authored_name.as_ref() == "value")));
}

#[test]
fn api_surface_preserves_modifiers_pack_modes_and_alias_definitions() {
    let source = r#"native data Result<T, E> {
    Ok(_ value: T)
    Error(_ error: E)
}

intrinsic data Pack<***Es>(***Es)

type PositionalPack<T> = Pack<*:T>

data PositionalPackView<T> {
    Empty
    Entry(_ value: T, _ rest: PositionalPack<T>)
}

intrinsic data Record<**Fs> {
    **Fs
}

type FieldKey = Symbol | String | Int | Bool

class ModifierMethods {
    native primitive raw() -> Int
    intrinsic computed() -> Int
}
"#;
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);
    let signature = |name: &str| {
        let symbol = surface
            .symbols
            .iter()
            .find(|symbol| symbol.name.as_ref() == name)
            .unwrap_or_else(|| panic!("{name} symbol"));
        let signature = surface
            .signatures
            .iter()
            .find(|signature| signature.id.as_ref() == symbol.signature_id.as_deref().unwrap())
            .expect("signature exists");
        flat_text(&signature.elements)
    };

    let result = signature("Result");
    assert!(
        result.starts_with("native data Result<T: Type, E: Type>\n{"),
        "modifier and full data declaration: {result}"
    );
    assert!(result.contains("Ok(_ value: T)"), "parameter names are retained: {result}");

    let pack = signature("Pack");
    assert!(pack.starts_with("intrinsic data Pack<***Es>(***Es)"), "complete pack binder and shape: {pack}");

    let positional_view = signature("PositionalPackView");
    assert!(positional_view.contains("Entry(_ value: T, _ rest: PositionalPack<T>)"), "source alias spelling is retained: {positional_view}");
    let record = signature("Record");
    assert!(record.contains("intrinsic data Record<**Fs>\n{\n**Fs\n}"), "record expansion is source-shaped: {record}");

    let alias = signature("FieldKey");
    assert_eq!(alias, "type FieldKey = Symbol | String | Int | Bool", "alias definition and source ordering are retained");

    let methods = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "ModifierMethods").unwrap();
    for (name, expected, primitive) in [
        ("raw", "native primitive raw() -> Int", true),
        ("computed", "intrinsic computed() -> Int", false),
    ] {
        let member = methods.members.iter().find(|member| member.name.as_ref() == name).unwrap();
        let signature_id = member.signature_id.as_deref().unwrap();
        let signature = surface.signatures.iter().find(|signature| signature.id.as_ref() == signature_id).unwrap();
        assert_eq!(flat_text(&signature.elements), expected);
        assert_eq!(member.flags.is_primitive, primitive);
    }
}

#[test]
fn api_surface_headers_show_inheritance_links_and_where_clauses() {
    let source = r#"trait Functor<F: Type -> Type> {
    @class map<A, B>(_ value: F<A>, _ transform: (A) -> B) -> F<B>
}

trait Applicative<F: Type -> Type>
    where Self |= Functor<F>
{
    @class pure<A>(_ value: A) -> F<A>
}

class Base {}

class Derived is Base {}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let surface = build_api_surface(&snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let signature = |id: &str| {
        surface
            .signatures
            .iter()
            .find(|s| s.id.as_ref() == id)
            .expect("signature present")
            .elements
            .clone()
    };

    // `class Derived is Base`: both names are linked to reference-table entries for their declarations.
    let derived = surface.symbols.iter().find(|s| s.name.as_ref() == "Derived").expect("Derived symbol");
    let derived_elements = signature(derived.signature_id.as_deref().unwrap());
    assert_eq!(flat_text(&derived_elements), "class Derived is Base");
    let linked: Vec<(&str, &str)> = derived_elements
        .iter()
        .filter_map(|element| match element {
            PortableApiSignatureElementV1::Token {
                text, reference: Some(index), ..
            } => Some((text.as_ref(), surface.references[*index as usize].display_name.as_ref())),
            _ => None,
        })
        .collect();
    assert_eq!(linked, [("Derived", "Derived"), ("Base", "Base")]);

    // Trait headers carry their `where` clauses and parameter bounds.
    let applicative = surface.symbols.iter().find(|s| s.name.as_ref() == "Applicative").expect("Applicative symbol");
    assert_eq!(
        flat_text(&signature(applicative.signature_id.as_deref().unwrap())),
        "trait Applicative<F: Type -> Type> where Self |= Functor<F>"
    );
    let pure = applicative.members.iter().find(|m| m.name.as_ref() == "pure").expect("pure member");
    assert_eq!(flat_text(&signature(pure.signature_id.as_deref().unwrap())), "pure<A: Type>(_: A) -> F<A>");
    assert!(surface.report.is_clean(), "header presentation must not fall back: {:?}", surface.report);
}

#[test]
fn public_api_surface_omits_nonpublic_members() {
    let source = r#"class Entity {
    _id: Int
    private _secret: Int
    module _module_value: Int
    package _package_value: Int
    internal _internal_value: Int

    run -> Int { 1 }
    private helper -> Int { 2 }
    module moduleOnly -> Int { 3 }
    package packageOnly -> Int { 4 }
    internal internalOnly -> Int { 5 }
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    assert!(!analysis.snapshot.has_errors(), "semantic errors: {:?}", analysis.snapshot.diagnostics);
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::Public, &|_, _| true);
    let entity = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Entity").expect("Entity symbol");
    let member_names = entity.members.iter().map(|member| member.name.as_ref()).collect::<Vec<_>>();

    assert!(member_names.contains(&"run"));
    assert!(member_names.contains(&"_id"));
    assert!(!member_names.contains(&"moduleOnly"));
    assert!(!member_names.contains(&"packageOnly"));
    assert!(!member_names.contains(&"internalOnly"));
    assert!(!member_names.contains(&"helper"));
    assert!(!member_names.contains(&"_secret"));
    assert!(!member_names.contains(&"_module_value"));
    assert!(!member_names.contains(&"_package_value"));
    assert!(!member_names.contains(&"_internal_value"));
}

#[test]
fn overloaded_callable_members_have_distinct_anchors_and_signatures() {
    let source = r#"trait Visitor {
    visit(_ value: Int)
    visit(item value: String)
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);
    let visitor = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Visitor").expect("Visitor symbol");
    let visits = visitor.members.iter().filter(|member| member.name.as_ref() == "visit").collect::<Vec<_>>();

    assert_eq!(visits.len(), 2);
    assert_ne!(visits[0].anchor, visits[1].anchor);
    assert_ne!(visits[0].signature_id, visits[1].signature_id);
    let signature_ids = surface
        .signatures
        .iter()
        .map(|signature| signature.id.as_ref())
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        visits
            .iter()
            .all(|member| signature_ids.contains(member.signature_id.as_deref().expect("signature id")))
    );
}

#[test]
fn api_surface_publishes_structural_relationships_and_survives_wire_validation() {
    use phalcom_compiler_artifact::limits::ValidationLimits;
    use phalcom_compiler_artifact::presentation::{DocumentationCoverageV1, PortableApiRelationshipKind as Kind, PortableApiTargetV1, PresentationSectionV1};

    let source = r#"trait Named {
    name() -> String
}

trait Greeter
    where Self |= Named
{
    greet() -> String
}

class Base {
    describe() -> String { "base" }
}

class Derived is Base {
    describe() -> String { "derived" }
}

impl Named for Derived {
    name() -> String { "derived" }
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let count = |kind: Kind| surface.relationships.iter().filter(|r| r.kind == kind).count();
    assert_eq!(count(Kind::Refines), 1, "Greeter refines Named");
    assert_eq!(count(Kind::Requires), 2, "one per trait requirement");
    assert_eq!(count(Kind::Overrides), 1, "Derived.describe overrides Base.describe");
    assert_eq!(count(Kind::Implements), 1, "Derived.name implements Named.name");
    assert!(count(Kind::Contains) >= 6);
    assert!(
        surface
            .relationships
            .iter()
            .filter(|r| r.kind == Kind::MetaclassOf)
            .all(|r| matches!(r.target, PortableApiTargetV1::Metaclass(_)))
    );

    // The wire decoder enforces that every edge endpoint is defined or referenced.
    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::All,
        DocumentationCoverageV1 {
            documented_symbols: 0,
            total_symbols: surface.symbols.len() as u32,
        },
        surface.references.clone(),
        surface.symbols.clone(),
        surface.signatures.clone(),
        surface.relationships.clone(),
        Vec::new(),
    );
    let bytes = section.encode().expect("encode");
    let mut budget = phalcom_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
    PresentationSectionV1::decode_with_allocation_budget(&bytes, &ValidationLimits::default(), &mut budget).expect("referentially valid section");
}

#[test]
fn exported_presentation_section_roundtrips_and_is_deterministic() {
    use phalcom_compiler_artifact::limits::ValidationLimits;
    use phalcom_compiler_artifact::presentation::{DocumentationCoverageV1, PresentationSectionV1};

    let source = r#"trait Named {
    name() -> String
}

data Shape { Circle(Int), Square(Int) }

class Base {
    describe() -> String { "base" }
}

class Derived is Base {
    describe() -> String { "derived" }
}

impl Named for Derived {
    name() -> String { "derived" }
}
"#;

    let export = |permute: bool| {
        let parsed = parse(source, 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let module_id = ModuleId::universe_root();
        let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
        let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);
        let (references, mut symbols, mut signatures, mut relationships) = (
            surface.references.clone(),
            surface.symbols.clone(),
            surface.signatures.clone(),
            surface.relationships.clone(),
        );
        if permute {
            // The reference table is producer-canonical (its indices are carried by signatures);
            // symbol, signature, and relationship order must not leak into bytes.
            relationships.reverse();
            signatures.reverse();
            symbols.reverse();
        }
        let section = PresentationSectionV1::with_api_surface(
            DocumentationRetentionV1::All,
            DocumentationCoverageV1 {
                documented_symbols: 0,
                total_symbols: surface.total_eligible as u32,
            },
            references,
            symbols,
            signatures,
            relationships,
            Vec::new(),
        );
        section.encode().expect("encode")
    };

    let first = export(false);
    assert_eq!(first, export(false), "AT-DET-1: repeated export is byte-equal");
    assert_eq!(first, export(true), "AT-DET-2: input order does not reach the wire");

    let mut budget = phalcom_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
    let decoded = PresentationSectionV1::decode_with_allocation_budget(&first, &ValidationLimits::default(), &mut budget).expect("decode");
    assert_eq!(
        decoded.encode().expect("re-encode"),
        first,
        "AT-PRES-3: encode -> decode -> encode is byte-identical"
    );
    assert!(decoded.symbols.iter().any(|s| s.kind == PortableApiSymbolKind::Class && &*s.name == "Derived"));
}

#[test]
fn stored_callable_signatures_carry_no_dispatch_side_syntax() {
    let source = r#"class Factory {
    /// Builds a default factory.
    @class
    make() -> Factory { Factory() }

    /// Builds a sized factory.
    @class
    make(_ size: Int) -> Factory { Factory() }

    size() -> Int { 0 }
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let factory = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Factory").expect("Factory symbol");
    let makes = factory.members.iter().filter(|member| member.name.as_ref() == "make").collect::<Vec<_>>();
    assert_eq!(makes.len(), 2, "both class-side overloads are members");

    for signature in &surface.signatures {
        let text = flat_text(&signature.elements);
        assert!(!text.contains("@class"), "signature {} leaks @class: {text}", signature.id);
        assert!(!text.contains("Self."), "signature {} leaks Self.: {text}", signature.id);
    }
}

#[test]
fn explicit_object_superclass_is_distinguished_from_implicit() {
    use phalcom_compiler_artifact::presentation::{PortableApiDeclarationShapeV1, PortableApiSuperclassOriginV1};

    let source = r#"class Implicit {}

class ExplicitObject is Object {}

class Child is Implicit {}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let origin = |name: &str| match &surface.symbols.iter().find(|symbol| symbol.name.as_ref() == name).expect("symbol").shape {
        PortableApiDeclarationShapeV1::Class { superclass_origin, .. } => *superclass_origin,
        other => panic!("{name} is not a class: {other:?}"),
    };
    assert_eq!(origin("Implicit"), PortableApiSuperclassOriginV1::ImplicitObject);
    assert_eq!(origin("ExplicitObject"), PortableApiSuperclassOriginV1::Explicit);
    assert_eq!(origin("Child"), PortableApiSuperclassOriginV1::Explicit);
}

#[test]
fn stored_field_members_carry_mutability_and_render_mut_prefix() {
    use phalcom_compiler_artifact::presentation::PortableApiMutabilityV1;

    let source = r#"class Mapper {
    mut _upstream: Int
    mut _done: Bool
    _label: String
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);
    let mapper = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Mapper").expect("Mapper symbol");

    let row = |name: &str| {
        let member = mapper
            .members
            .iter()
            .find(|member| member.name.as_ref() == name)
            .unwrap_or_else(|| panic!("member {name}"));
        let signature = surface
            .signatures
            .iter()
            .find(|signature| Some(signature.id.as_ref()) == member.signature_id.as_deref())
            .expect("signature");
        (member.mutability, flat_text(&signature.elements))
    };
    assert_eq!(row("_upstream"), (Some(PortableApiMutabilityV1::Mutable), "mut _upstream: Int".to_string()));
    assert_eq!(row("_done"), (Some(PortableApiMutabilityV1::Mutable), "mut _done: Bool".to_string()));
    assert_eq!(row("_label"), (Some(PortableApiMutabilityV1::Immutable), "_label: String".to_string()));
}

#[test]
fn trait_associated_types_are_projected_as_anchored_members() {
    use phalcom_compiler_artifact::presentation::PortableApiTargetV1;

    let source = r#"trait Source {
    /// Element produced by the source.
    type Item

    next() -> Int
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);
    let source_trait = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Source").expect("Source symbol");

    let item = source_trait
        .members
        .iter()
        .find(|member| member.kind == PortableApiMemberKindV1::AssociatedType)
        .expect("Item member");
    assert_eq!(item.name.as_ref(), "Item");
    assert_eq!(item.anchor.as_ref(), "Item:assoc");
    assert!(matches!(&item.id, PortableApiTargetV1::AssociatedType { name, .. } if name.as_ref() == "Item"));
    assert!(item.dispatch_side.is_none());
    let signature = surface
        .signatures
        .iter()
        .find(|signature| Some(signature.id.as_ref()) == item.signature_id.as_deref())
        .expect("signature");
    assert_eq!(flat_text(&signature.elements), "type Item");
    assert!(item.summary.is_some(), "doc attaches to the associated type");

    use phalcom_compiler_artifact::limits::ValidationLimits;
    use phalcom_compiler_artifact::presentation::{DocumentationCoverageV1, PresentationSectionV1};
    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::All,
        DocumentationCoverageV1 {
            documented_symbols: 0,
            total_symbols: surface.symbols.len() as u32,
        },
        surface.references.clone(),
        surface.symbols.clone(),
        surface.signatures.clone(),
        surface.relationships.clone(),
        Vec::new(),
    );
    let bytes = section.encode().expect("encode");
    let mut budget = phalcom_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
    PresentationSectionV1::decode_with_allocation_budget(&bytes, &ValidationLimits::default(), &mut budget).expect("referentially valid section");
}

fn associated_projection_surface() -> phalcom_semantic::api_surface::ApiSurfaceProjection {
    let source = r#"trait Source {
    type Item
}

trait Other {
    type Item
}

trait Sink {
    take<I>(_ source: I) -> <I as Source>::Item
        where I |= Source
    other<J>(_ source: J) -> <J as Other>::Item
        where J |= Other
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true)
}

fn sink_signature<'a>(surface: &'a phalcom_semantic::api_surface::ApiSurfaceProjection, member: &str) -> &'a [PortableApiSignatureElementV1] {
    let sink = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Sink").expect("Sink symbol");
    let member = sink.members.iter().find(|candidate| candidate.name.as_ref() == member).expect("member");
    let id = member.signature_id.as_deref().expect("signature id");
    &surface
        .signatures
        .iter()
        .find(|signature| signature.id.as_ref() == id)
        .expect("signature")
        .elements
}

#[test]
fn associated_projection_renders_qualified_form_without_indices() {
    let surface = associated_projection_surface();
    let take = flat_text(sink_signature(&surface, "take"));
    assert!(take.contains("<I as Source>::Item"), "AT-ASSOC-1: {take}");
    assert!(!take.contains("::0"), "no raw requirement index: {take}");
    assert_eq!(surface.report.fallback_placeholders, 0);
}

#[test]
fn associated_projection_tokens_carry_typed_references() {
    use phalcom_compiler_artifact::presentation::{PortableApiTargetV1, PortableApiTokenRoleV1};

    let surface = associated_projection_surface();
    let elements = sink_signature(&surface, "take");
    let target_of = |text: &str, role: PortableApiTokenRoleV1| {
        elements.iter().find_map(|element| match element {
            PortableApiSignatureElementV1::Token { role: r, text: t, reference } if t.as_ref() == text && *r == role => {
                reference.map(|index| &surface.references[index as usize].target)
            }
            _ => None,
        })
    };
    assert!(matches!(target_of("Item", PortableApiTokenRoleV1::Member), Some(PortableApiTargetV1::AssociatedType { name, .. }) if name.as_ref() == "Item"));
    assert!(matches!(
        target_of("I", PortableApiTokenRoleV1::TypeParameter),
        Some(PortableApiTargetV1::TypeParameter { .. })
    ));
    assert!(matches!(
        target_of("Source", PortableApiTokenRoleV1::NominalType),
        Some(PortableApiTargetV1::Declaration(_))
    ));
}

#[test]
fn same_named_associated_types_of_distinct_traits_have_distinct_targets() {
    use phalcom_compiler_artifact::presentation::PortableApiTargetV1;

    let surface = associated_projection_surface();
    let item_owner = |trait_name: &str| {
        let symbol = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == trait_name).expect("trait");
        let member = symbol.members.iter().find(|member| member.name.as_ref() == "Item").expect("Item");
        member.id.clone()
    };
    let (source, other) = (item_owner("Source"), item_owner("Other"));
    assert!(matches!(source, PortableApiTargetV1::AssociatedType { .. }));
    assert_ne!(source, other);
    let anchors: Vec<_> = ["Source", "Other"]
        .iter()
        .map(|name| surface.symbols.iter().find(|s| s.name.as_ref() == *name).unwrap().members[0].anchor.clone())
        .collect();
    assert_eq!(anchors[0], anchors[1], "anchors are per-owner, targets differ");
}

#[test]
fn every_class_has_a_derived_metaclass_with_parallel_inheritance() {
    use phalcom_compiler_artifact::limits::ValidationLimits;
    use phalcom_compiler_artifact::presentation::{
        DocumentationCoverageV1, PortableApiRelationshipKind as Kind, PortableApiSymbolKind, PortableApiTargetV1, PresentationSectionV1,
    };

    let source = r#"class Base {}

class Derived is Base {}

trait Named {}

data Pair(_ left: Int, _ right: Int)
"#;
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let name_of = |target: &PortableApiTargetV1| match target {
        PortableApiTargetV1::Declaration(d) => d.path.join("."),
        PortableApiTargetV1::Metaclass(d) => format!("{} class", d.path.join(".")),
        PortableApiTargetV1::Foundation(f) => format!("{f:?}"),
        other => panic!("unexpected endpoint {other:?}"),
    };
    let edges = |kind: Kind| -> Vec<(String, String)> {
        surface
            .relationships
            .iter()
            .filter(|r| r.kind == kind)
            .map(|r| (name_of(&r.source), name_of(&r.target)))
            .collect()
    };
    let inherits = edges(Kind::Inherits);

    // AT-GRAPH-1: X -> Y, X class -> Y class, and X -> X class [MetaclassOf].
    assert!(inherits.contains(&("Derived".into(), "Base".into())));
    assert!(inherits.contains(&("Derived class".into(), "Base class".into())));
    assert!(inherits.contains(&("Base class".into(), "Object class".into())));
    assert!(edges(Kind::MetaclassOf).contains(&("Derived".into(), "Derived class".into())));

    // Every metaclass is an instance of `Metaclass`.
    let instance_of = edges(Kind::InstanceOf);
    for class in ["Base", "Derived"] {
        assert!(
            instance_of.contains(&(format!("{class} class"), "Metaclass".into())),
            "{class}: {instance_of:?}"
        );
    }

    // Only classes have class objects (OQ-5), and a metaclass symbol carries no members (AT-GRAPH-7, wire half).
    let metaclasses: Vec<&str> = surface
        .symbols
        .iter()
        .filter(|s| s.kind == PortableApiSymbolKind::Metaclass)
        .map(|s| s.name.as_ref())
        .collect();
    assert_eq!(metaclasses, ["Base class", "Derived class"]);
    assert!(
        surface
            .symbols
            .iter()
            .filter(|s| s.kind == PortableApiSymbolKind::Metaclass)
            .all(|s| s.members.is_empty())
    );

    // The section is referentially valid on the wire.
    let section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::All,
        DocumentationCoverageV1 {
            documented_symbols: 0,
            total_symbols: surface.symbols.len() as u32,
        },
        surface.references.clone(),
        surface.symbols.clone(),
        surface.signatures.clone(),
        surface.relationships.clone(),
        Vec::new(),
    );
    let bytes = section.encode().expect("encode");
    let mut budget = phalcom_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
    PresentationSectionV1::decode_with_allocation_budget(&bytes, &ValidationLimits::default(), &mut budget).expect("valid section");
}

#[test]
fn subtypes_edges_are_the_covering_lattice_with_any_on_top_and_never_below() {
    use phalcom_compiler_artifact::presentation::{PortableApiRelationshipKind as Kind, PortableApiTargetV1};

    let source = r#"class Base {}

class Derived is Base {}

trait Named {}

data Pair(_ left: Int, _ right: Int)
"#;
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);

    let name_of = |target: &PortableApiTargetV1| match target {
        PortableApiTargetV1::Declaration(d) => d.path.join("."),
        PortableApiTargetV1::Foundation(f) => format!("{f:?}"),
        other => panic!("unexpected endpoint {other:?}"),
    };
    let subtypes: Vec<(String, String)> = surface
        .relationships
        .iter()
        .filter(|r| r.kind == Kind::Subtypes)
        .map(|r| (name_of(&r.source), name_of(&r.target)))
        .collect();
    let has = |a: &str, b: &str| subtypes.contains(&(a.to_owned(), b.to_owned()));

    // Class inheritance is a cover; conformance is not an edge; roots sit under `Any`.
    assert!(has("Derived", "Base"), "{subtypes:?}");
    assert!(!has("Derived", "Any"), "transitive edge published: {subtypes:?}");
    assert!(has("Named", "Any") && has("Pair", "Any"), "{subtypes:?}");
    // Only maximal-depth nodes sit over `Never`.
    assert!(has("Never", "Derived") && has("Never", "Named") && has("Never", "Pair"), "{subtypes:?}");
    assert!(!has("Never", "Base"), "{subtypes:?}");
    // `Dynamic` is outside the lattice (AT-GRAPH-4, compiler half).
    assert!(subtypes.iter().all(|(a, b)| a != "Dynamic" && b != "Dynamic"));
}

#[test]
fn a_field_with_no_known_type_omits_the_annotation_and_never_fabricates_any() {
    use phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1;

    // AT-STOR-4 (compiler half) and AT-STOR-5.
    let source = r#"class Holder {
    mut _mapper
    mut _done: Bool
}
"#;
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true);
    let holder = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Holder").expect("Holder symbol");
    let row = |name: &str| {
        let member = holder
            .members
            .iter()
            .find(|member| member.name.as_ref() == name)
            .unwrap_or_else(|| panic!("member {name}"));
        let signature = surface
            .signatures
            .iter()
            .find(|signature| Some(signature.id.as_ref()) == member.signature_id.as_deref())
            .expect("signature");
        (member.type_provenance, flat_text(&signature.elements))
    };
    let (provenance, text) = row("_mapper");
    assert_eq!(text, "mut _mapper", "no `: Any` may be invented");
    assert_eq!(provenance, Some(PortableApiTypeProvenanceV1::Unknown));
    assert_eq!(row("_done"), (Some(PortableApiTypeProvenanceV1::Declared), "mut _done: Bool".to_string()));
}
