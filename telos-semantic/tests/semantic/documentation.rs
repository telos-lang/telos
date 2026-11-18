use std::sync::Arc;

use telos_ast::parse;
use telos_common::selector::{Selector, SelectorSlot};
use telos_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiEntityRefV1, PortableApiMemberKindV1, PortableApiRelationshipKind, PortableApiSignatureElementV1,
    PortableApiSymbolKind,
};
use telos_modules::{DeclarationId, ModuleId};
use telos_semantic::analyze_single_module;
use telos_semantic::api_surface::build_api_surface;
use telos_semantic::documentation::{DocumentationOwnerId, ResolvedDocDirective};
use telos_semantic::identity::{CallableId, DispatchSide};
use telos_doc::DocDiagnosticCode;

fn signature_text(elements: &[PortableApiSignatureElementV1]) -> String {
    elements
        .iter()
        .map(|element| match element {
            PortableApiSignatureElementV1::Atom { text, .. } => text.as_ref(),
            PortableApiSignatureElementV1::Break { flat } => flat.as_ref(),
            PortableApiSignatureElementV1::GroupStart(_) | PortableApiSignatureElementV1::GroupEnd => "",
        })
        .collect()
}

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
    test(real_param: Int) -> Unit {}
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
    action() -> Unit
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe);
    let surface = build_api_surface(&snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true, &identity_context).expect("build API surface");

    let symbol_names: Vec<&str> = surface.symbols.iter().map(|s| s.name.as_ref()).collect();
    assert!(symbol_names.contains(&"Counter"), "must contain Counter: {symbol_names:?}");
    assert!(
        symbol_names.contains(&"UndocumentedHelper"),
        "must contain UndocumentedHelper: {symbol_names:?}"
    );
    assert!(symbol_names.contains(&"Doable"), "must contain Doable: {symbol_names:?}");

    let counter_sym = surface.symbols.iter().find(|s| s.name.as_ref() == "Counter").unwrap();
    assert_eq!(
        counter_sym.entity,
        PortableApiEntityRefV1::Declaration(telos_semantic::metadata::stable_identity::to_stable_declaration_with_context(
            &DeclarationId::new(ModuleId::universe_root(), "Counter".into()),
            &identity_context,
        )),
        "API entity identity must carry its stable project and module owner, not only the display route key",
    );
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
    assert!(surface.total_eligible >= 4); // Module + 3 decls + member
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
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let surface = build_api_surface(
        &snapshot,
        &[module_id],
        DocumentationRetentionV1::All,
        &|_, _| true,
        &telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe),
    )
    .expect("build API surface");

    let outcome = surface.symbols.iter().find(|s| s.name.as_ref() == "Outcome").expect("Outcome symbol");
    assert_eq!(outcome.kind, PortableApiSymbolKind::Data);
    assert!(matches!(
        outcome.shape,
        telos_compiler_artifact::presentation::PortableApiDeclarationShapeV1::DataSum
    ));

    let signature_text = |id: &str| -> String {
        let signature = surface.signatures.iter().find(|s| s.id.as_ref() == id).expect("signature present");
        signature_text(&signature.elements)
    };
    assert_eq!(signature_text(outcome.signature_id.as_deref().unwrap()), "data Outcome<T: Type, E: Type>");

    // Variants retain declaration order; payload fields follow as separately
    // addressable members whose identity is owned by their exact variant.
    let anchors: Vec<&str> = outcome.members.iter().map(|member| member.anchor.as_ref()).collect();
    assert_eq!(
        anchors,
        [
            "Success(_):variant",
            "Failure(_):variant",
            "Pending:variant",
            "Request(method,path):variant",
            "Failure(_):variant.err",
            "Request(method,path):variant.method",
            "Request(method,path):variant.path",
            "Success(_):variant.value",
        ]
    );
    assert!(
        outcome.members[..4]
            .iter()
            .all(|member| member.kind == PortableApiMemberKindV1::Variant && member.dispatch_side.is_none())
    );
    assert!(outcome.members[4..].iter().all(|member| {
        member.kind == PortableApiMemberKindV1::VariantField
            && matches!(member.entity, PortableApiEntityRefV1::VariantField(_))
            && matches!(member.parent, Some(PortableApiEntityRefV1::Variant(_)))
    }));

    let signatures: Vec<String> = outcome.members[..4]
        .iter()
        .map(|member| signature_text(member.signature_id.as_deref().expect("variant has a signature")))
        .collect();
    assert_eq!(
        signatures,
        ["Success(_ value: T)", "Failure(_ err: E)", "Pending", "Request { method: Int, path: String }"]
    );

    // Documentation attaches per variant; the undocumented variant is still listed.
    assert_eq!(outcome.members[0].summary.as_deref(), Some("Successful computation."));
    assert!(outcome.members[2].summary.is_none(), "undocumented variant must carry no summary");
}

#[test]
fn api_surface_preserves_method_implementation_and_primitive_modifiers() {
    let source = r#"class Modifiers {
    native read() -> Int
    intrinsic evaluate() -> Int
    native primitive allocate() -> Int
}
"#;
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let snapshot = analysis.snapshot;
    let surface = build_api_surface(
        &snapshot,
        &[module_id],
        DocumentationRetentionV1::All,
        &|_, _| true,
        &telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe),
    )
    .expect("build API surface");
    let symbol = surface.symbols.iter().find(|symbol| symbol.name.as_ref() == "Modifiers").expect("class symbol");
    let text = |signature_id: &str| {
        signature_text(
            &surface
                .signatures
                .iter()
                .find(|signature| signature.id.as_ref() == signature_id)
                .expect("member signature")
                .elements,
        )
    };
    let signatures = symbol
        .members
        .iter()
        .map(|member| text(member.signature_id.as_deref().unwrap()))
        .collect::<Vec<_>>();
    assert!(signatures.iter().any(|signature| signature.starts_with("native read(")), "{signatures:?}");
    assert!(
        signatures.iter().any(|signature| signature.starts_with("intrinsic evaluate(")),
        "{signatures:?}"
    );
    assert!(
        signatures.iter().any(|signature| signature.starts_with("native primitive allocate(")),
        "{signatures:?}"
    );
}

#[test]
fn api_surface_headers_show_inheritance_links_and_where_clauses() {
    let source = r#"trait Functor<F: Type -> Type> {
    Self.map<A, B>(_ value: F<A>, _ transform: (A) -> B) -> F<B>
}

trait Applicative<F: Type -> Type>
    where Self |= Functor<F>
{
    Self.pure<A>(_ value: A) -> F<A>
}

base class Base {
    value() -> Int { 1 }
}

class Derived is Base {
    value() -> Int { 2 }
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");

    let snapshot = analysis.snapshot;
    let surface = build_api_surface(
        &snapshot,
        &[module_id],
        DocumentationRetentionV1::All,
        &|_, _| true,
        &telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe),
    )
    .expect("build API surface");

    let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe);
    let limits = telos_compiler_artifact::limits::ValidationLimits::default();
    let projected =
        telos_semantic::api_surface::build_api_declaration_type_graph(&snapshot, &[ModuleId::universe_root()], &surface.symbols, &identity, &limits)
            .expect("project declaration signature graph");
    use telos_compiler_artifact::presentation::{DocumentationCoverageV1, PresentationSectionV1, SignatureRootRoleV1};
    let roots = &projected.roots;
    assert!(roots.iter().any(|root| root.role == SignatureRootRoleV1::Superclass));
    assert!(roots.iter().any(|root| root.role == SignatureRootRoleV1::GenericParameter));
    assert!(roots.iter().any(|root| root.role == SignatureRootRoleV1::GenericKind));
    assert!(roots.iter().any(|root| root.role == SignatureRootRoleV1::ParameterDeclared));
    assert!(roots.iter().any(|root| root.role == SignatureRootRoleV1::ReturnDeclared));
    use telos_compiler_artifact::presentation::SignatureConstraintKindV1;
    assert!(
        projected
            .constraints
            .iter()
            .any(|constraint| matches!(&constraint.kind, SignatureConstraintKindV1::Conforms { arguments, .. } if !arguments.is_empty())),
        "generic conformance keeps trait arguments"
    );
    use telos_compiler_artifact::presentation::{
        SignatureDeclaredBasisV1, SignatureFactKnowledgeV1, SignatureParameterContractV1, SignatureRestModeV1, SignatureTypeStateV1,
    };
    let value_parameter = projected
        .parameters
        .iter()
        .find(|parameter| parameter.local_name == "value")
        .expect("value parameter");
    assert_eq!(value_parameter.external_label, None);
    assert_eq!(value_parameter.rest, SignatureRestModeV1::None);
    assert_eq!(value_parameter.contract, SignatureParameterContractV1::Fixed);
    assert!(projected.facts.iter().any(|fact| fact.owner == value_parameter.owner
        && fact.ordinal == value_parameter.ordinal
        && fact.role == SignatureRootRoleV1::ParameterDeclared
        && matches!(
            fact.knowledge,
            SignatureFactKnowledgeV1::Declared {
                state: SignatureTypeStateV1::Canonical,
                basis: SignatureDeclaredBasisV1::SourceAnnotation
            }
        )));
    let mut section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::All,
        DocumentationCoverageV1::default(),
        surface.symbols.clone(),
        surface.signatures.clone(),
        surface.relationships.clone(),
        vec![],
    )
    .with_references(surface.references.clone());
    section.type_graph = projected.graph;
    section.type_roots = projected.roots;
    section.type_facts = projected.facts;
    section.parameters = projected.parameters;
    section.constraints = projected.constraints;
    let mut budget = telos_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
    PresentationSectionV1::decode_with_allocation_budget(&section.encode().unwrap(), &limits, &mut budget).expect("source-free presentation graph round-trip");

    let signature = |id: &str| {
        surface
            .signatures
            .iter()
            .find(|s| s.id.as_ref() == id)
            .expect("signature present")
            .elements
            .clone()
    };
    let text = |elements: &[PortableApiSignatureElementV1]| -> String { signature_text(elements) };

    // `class Derived is Base`: both names are linked to their declarations.
    let derived = surface.symbols.iter().find(|s| s.name.as_ref() == "Derived").expect("Derived symbol");
    let derived_tokens = signature(derived.signature_id.as_deref().unwrap());
    assert_eq!(text(&derived_tokens), "class Derived is Base");
    let linked: Vec<(&str, &PortableApiEntityRefV1)> = derived_tokens
        .iter()
        .filter_map(|element| match element {
            PortableApiSignatureElementV1::Atom {
                text, reference: Some(index), ..
            } => Some((text.as_ref(), &surface.references[*index as usize].target)),
            _ => None,
        })
        .collect();
    let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe);
    for (index, name) in ["Derived", "Base"].iter().enumerate() {
        let declaration = DeclarationId::new(ModuleId::universe_root(), (*name).into());
        let expected = PortableApiEntityRefV1::Declaration(telos_semantic::metadata::stable_identity::to_stable_declaration_with_context(
            &declaration,
            &identity_context,
        ));
        assert_eq!(linked.get(index), Some(&(*name, &expected)));
    }
    assert_eq!(linked.len(), 2);

    // Trait headers and method declarations carry their `where` clauses and parameter bounds.
    let applicative = surface.symbols.iter().find(|s| s.name.as_ref() == "Applicative").expect("Applicative symbol");
    assert_eq!(
        text(&signature(applicative.signature_id.as_deref().unwrap())),
        "trait Applicative<F: Type -> Type> where Self |= Functor<F>"
    );
    let pure = applicative.members.iter().find(|m| m.name.as_ref() == "pure").expect("pure member");
    assert_eq!(text(&signature(pure.signature_id.as_deref().unwrap())), "pure<A: Type>(_ value: A) -> F<A>");
    assert_eq!(pure.dispatch_side, Some(telos_type_meta::identity::StableDispatchSide::Class));

    let override_edge = surface
        .relationships
        .iter()
        .find(|relationship| relationship.kind == PortableApiRelationshipKind::Overrides)
        .expect("Derived.value has an override edge");
    assert_eq!(override_edge.source.as_ref(), "Derived#value():instance");
    assert_eq!(override_edge.target.as_ref(), "Base#value():instance");
    assert!(surface.symbols.iter().any(|symbol| {
        symbol.id.as_ref() == override_edge.source.split('#').next().unwrap_or_default()
            && symbol
                .members
                .iter()
                .any(|member| member.anchor.as_ref() == "value():instance" && member.entity == override_edge.source_entity)
    }));
    assert!(surface.symbols.iter().any(|symbol| {
        symbol.id.as_ref() == override_edge.target.split('#').next().unwrap_or_default()
            && symbol
                .members
                .iter()
                .any(|member| member.anchor.as_ref() == "value():instance" && member.entity == override_edge.target_entity)
    }));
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
    let surface = build_api_surface(
        &analysis.snapshot,
        &[module_id],
        DocumentationRetentionV1::Public,
        &|_, _| true,
        &telos_semantic::metadata::stable_identity::StableIdentityContext::new(&analysis.snapshot.module_products.universe),
    )
    .expect("build API surface");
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
    visit(_ value: Int) -> Unit
    visit(item value: String) -> Unit
}
"#;

    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module_id = ModuleId::universe_root();
    let analysis = analyze_single_module(module_id.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let surface = build_api_surface(
        &analysis.snapshot,
        &[module_id],
        DocumentationRetentionV1::All,
        &|_, _| true,
        &telos_semantic::metadata::stable_identity::StableIdentityContext::new(&analysis.snapshot.module_products.universe),
    )
    .expect("build API surface");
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
    let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&analysis.snapshot.module_products.universe);
    let projection = telos_semantic::api_surface::build_api_declaration_type_graph(
        &analysis.snapshot,
        &[ModuleId::universe_root()],
        &surface.symbols,
        &identity,
        &telos_compiler_artifact::limits::ValidationLimits::default(),
    )
    .expect("project callable parameters");
    let labels = projection
        .parameters
        .iter()
        .filter(|parameter| parameter.local_name == "value")
        .map(|parameter| parameter.external_label.as_deref())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(labels, [None, Some("item")].into_iter().collect());
}

#[test]
fn signature_projection_retains_rest_lane_contract_and_labels() {
    use telos_compiler_artifact::presentation::{SignatureParameterContractV1, SignatureRestModeV1, SignatureRootRoleV1};
    let source = "class Service {\n  Self.f<*P>(*args: *P) -> Unit {}\n}\n";
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module = ModuleId::universe_root();
    let analysis = analyze_single_module(module.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let snapshot = analysis.snapshot;
    let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe);
    let surface =
        build_api_surface(&snapshot, std::slice::from_ref(&module), DocumentationRetentionV1::All, &|_, _| true, &identity).expect("build API surface");
    let display = surface
        .signatures
        .iter()
        .map(|signature| signature_text(&signature.elements))
        .collect::<Vec<_>>();
    assert!(
        display.iter().any(|text| text.contains("*args")),
        "rest syntax must use the Telos declaration spelling: {display:?}"
    );
    let projection = telos_semantic::api_surface::build_api_declaration_type_graph(
        &snapshot,
        &[module],
        &surface.symbols,
        &identity,
        &telos_compiler_artifact::limits::ValidationLimits::default(),
    )
    .expect("project signatures");
    let parameter = projection.parameters.iter().find(|p| p.local_name == "args").expect("rest parameter");
    assert_eq!(parameter.rest, SignatureRestModeV1::Positional);
    assert_eq!(parameter.contract, SignatureParameterContractV1::Lane);
    assert!(
        projection
            .roots
            .iter()
            .any(|root| root.owner == parameter.owner && root.ordinal == parameter.ordinal && root.role == SignatureRootRoleV1::ParameterContract)
    );
    let mut section = telos_compiler_artifact::presentation::PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::All,
        Default::default(),
        surface.symbols,
        surface.signatures,
        surface.relationships,
        vec![],
    )
    .with_references(surface.references);
    section.type_graph = projection.graph;
    section.type_roots = projection.roots;
    section.type_facts = projection.facts;
    section.parameters = projection.parameters;
    section.constraints = projection.constraints;
    let mut budget = telos_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
    telos_compiler_artifact::presentation::PresentationSectionV1::decode_with_allocation_budget(
        &section.encode().unwrap(),
        &telos_compiler_artifact::limits::ValidationLimits::default(),
        &mut budget,
    )
    .expect("rest lane survives presentation decoding");
}

#[test]
fn signature_projection_preserves_unknown_declared_state() {
    use telos_compiler_artifact::presentation::{SignatureFactKnowledgeV1, SignatureRootRoleV1, SignatureTypeStateV1};
    let source = "trait Visitor {\n  visit(_ value)\n}\n";
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let module = ModuleId::universe_root();
    let analysis = analyze_single_module(module.clone(), Arc::from(source), Arc::new(parsed.program)).expect("analysis succeeds");
    let snapshot = analysis.snapshot;
    let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe);
    let surface =
        build_api_surface(&snapshot, std::slice::from_ref(&module), DocumentationRetentionV1::All, &|_, _| true, &identity).expect("build API surface");
    let projection = telos_semantic::api_surface::build_api_declaration_type_graph(
        &snapshot,
        &[module],
        &surface.symbols,
        &identity,
        &telos_compiler_artifact::limits::ValidationLimits::default(),
    )
    .expect("project signatures");
    let parameter = projection.parameters.iter().find(|p| p.local_name == "value").expect("value parameter");
    let fact = projection
        .facts
        .iter()
        .find(|f| f.owner == parameter.owner && f.ordinal == parameter.ordinal && f.role == SignatureRootRoleV1::ParameterDeclared)
        .expect("declared fact");
    assert!(matches!(
        fact.knowledge,
        SignatureFactKnowledgeV1::Declared {
            state: SignatureTypeStateV1::Unknown { .. },
            ..
        }
    ));
    assert!(
        !projection
            .roots
            .iter()
            .any(|root| root.owner == parameter.owner && root.ordinal == parameter.ordinal && root.role == SignatureRootRoleV1::ParameterDeclared)
    );
}

#[test]
fn api_surface_projects_module_functions_and_constants() {
    let source = r#"
const answer: Int = 42

/// Adds two integers.
fn add(_ x: Int, _ y: Int) -> Int {
    x + y
}
"#;
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    let module = ModuleId::universe_root();
    let analysis = analyze_single_module(module.clone(), Arc::from(source), Arc::new(parsed.program))
        .expect("analysis succeeds");
    let snapshot = analysis.snapshot;
    let identity =
        telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe);
    let surface = build_api_surface(
        &snapshot,
        std::slice::from_ref(&module),
        DocumentationRetentionV1::All,
        &|_, _| true,
        &identity,
    )
    .expect("build api surface");

    let answer_sym = surface
        .symbols
        .iter()
        .find(|sym| sym.name.as_ref() == "answer")
        .expect("expected static constant `answer` in api surface");
    assert_eq!(answer_sym.kind, PortableApiSymbolKind::Constant);
    assert!(matches!(
        answer_sym.entity,
        PortableApiEntityRefV1::ModuleBinding { .. }
    ));

    let add_sym = surface
        .symbols
        .iter()
        .find(|sym| sym.name.as_ref() == "add")
        .expect("expected module function `add` in api surface");
    assert_eq!(add_sym.kind, PortableApiSymbolKind::Function);
    assert!(matches!(add_sym.entity, PortableApiEntityRefV1::Callable(_)));
    let sig_id = add_sym
        .signature_id
        .as_deref()
        .expect("expected signature_id on `add`");
    let add_sig = surface
        .signatures
        .iter()
        .find(|sig| sig.id.as_ref() == sig_id)
        .expect("expected signature entry for `add`");
    let sig_debug = format!("{:?}", add_sig.elements);
    assert!(
        sig_debug.contains("add") && sig_debug.contains("Int"),
        "unexpected function signature elements: {sig_debug}"
    );
}
