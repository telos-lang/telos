use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorSlot};
use telos_modules::{ModuleId, ModulePath};
use telos_native_meta::UniverseKey;
use telos_semantic::identity::SourceOwner;
use telos_semantic::types::TypeTerm;
use telos_semantic::{CallableId, DeclarationId, DispatchSide, SemanticTargetId, ValueShape, analyze_single_module};

#[test]
fn constructor_factory_publishes_target_and_explicit_signature() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class CellNum {
  _raw: Int

  init Self(_ raw: Int) {
    _raw = raw
  }

  Self.of(_ raw: Int) -> CellNum {
    CellNum(raw)
  }

  value() -> Int {
    _raw
  }
}

const x: Int = CellNum.of(42)
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let snapshot = analysis.snapshot;

    let cell = DeclarationId::new(module.clone(), "CellNum".into());
    let cell_ty = snapshot.declarations.form(&cell).expect("CellNum type");
    let constructor = CallableId::new(
        cell.clone(),
        Selector::method("call", vec![SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let factory = CallableId::new(
        cell.clone(),
        Selector::method("of", vec![SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );

    let factory_analysis = snapshot.callable_analyses.get(&factory).expect("CellNum.of body analysis");
    let constructor_call = factory_analysis
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("CellNum(raw)"))
        .expect("constructor call expression in CellNum.of");
    assert_eq!(
        constructor_call.callable.as_ref(),
        Some(&constructor),
        "factory tail must resolve to the public class-side constructor identity: {constructor_call:#?}"
    );
    assert_eq!(
        constructor_call.knowledge.ty(),
        Some(cell_ty),
        "constructor call must formally produce CellNum: {constructor_call:#?}"
    );
    assert!(
        factory_analysis.exits.normal_returns.iter().any(|fact| fact.knowledge.ty() == Some(cell_ty)),
        "CellNum.of must publish the constructor result as a normal return: {factory_analysis:#?}"
    );

    let signature = snapshot.callable_signatures.get(&factory).expect("inferred CellNum.of signature");
    assert_eq!(
        signature.published_return_term(),
        Some(TypeTerm::Canonical(cell_ty)),
        "inferred factory signature must return CellNum"
    );

    let selector_offset = source.rfind("of(42)").expect("factory call") + 1;
    assert_eq!(
        snapshot.editor().target_at(&module, selector_offset),
        Some(SemanticTargetId::Callable(factory)),
        "top-level factory call must retain its exact canonical callable target"
    );
}

#[test]
fn empty_class_uses_generated_primary_call_instead_of_class_new() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Person() {}

const person = Person()
const personExplicit = Person.call()

class Probe {
  make() -> Person {
    Person()
  }

  makeThroughCall() -> Person {
    Person.call()
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let snapshot = analysis.snapshot;

    let person = DeclarationId::new(module.clone(), "Person".into());
    let person_ty = snapshot.declarations.form(&person).expect("Person type");
    let probe = DeclarationId::new(module.clone(), "Probe".into());
    let make = CallableId::new(probe, Selector::method("make", Vec::new()).unwrap(), DispatchSide::Instance);
    let make_through_call = CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("makeThroughCall", Vec::new()).unwrap(),
        DispatchSide::Instance,
    );
    let factory = CallableId::new(person.clone(), Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert_eq!(
        snapshot.constructor_initializations.get(&factory).map(|product| product.origin),
        Some(telos_semantic::ConstructorOrigin::PrimaryHeader),
        "primary-header classes receive a canonical zero-argument primary construction product"
    );
    let factory_signature = snapshot.callable_signatures.get(&factory).expect("canonical empty-class factory signature");
    assert!(factory_signature.is_constructor(), "generated primary factory retains constructor authority");
    let class_new = CallableId::new(
        telos_semantic::core_surface::universe_declaration(UniverseKey::Class),
        Selector::method("new", Vec::new()).unwrap(),
        DispatchSide::Instance,
    );
    assert!(
        snapshot.callable_signatures.get(&class_new).is_none(),
        "Class.new must not be published as universal construction authority"
    );

    let make_analysis = snapshot.callable_analyses.get(&make).expect("Probe.make body analysis");
    let constructor_call = make_analysis
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("Person()"))
        .expect("Person() expression");
    assert_eq!(
        constructor_call.callable.as_ref(),
        Some(&factory),
        "empty-class application must resolve to the generated primary call product: {constructor_call:#?}"
    );
    assert_eq!(
        constructor_call.knowledge.ty(),
        Some(person_ty),
        "primary call construction must produce the concrete class type: {constructor_call:#?}"
    );
    let explicit_call = snapshot.callable_analyses.get(&make_through_call).expect("Probe.makeThroughCall body analysis");
    let explicit_call = explicit_call
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("Person.call()"))
        .expect("Person.call() expression");
    assert_eq!(
        explicit_call.callable.as_ref(),
        Some(&factory),
        "Type(...) and Type.call(...) share the canonical primary factory"
    );
    assert_eq!(explicit_call.knowledge.ty(), Some(person_ty));

    let main = CallableId::new(
        DeclarationId::new(module.clone(), "<main>".into()),
        Selector::getter("<main>").unwrap(),
        DispatchSide::Instance,
    );
    let main_analysis = snapshot.callable_analyses.get(&main).expect("synthetic module body analysis");
    let top_level_call = main_analysis
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("Person()"))
        .expect("top-level Person() formal expression");
    assert_eq!(
        top_level_call.callable.as_ref(),
        Some(&factory),
        "top-level formal analysis must retain the canonical Person.call() target: {top_level_call:#?}"
    );
    assert_eq!(
        top_level_call.knowledge.ty(),
        Some(person_ty),
        "top-level formal call must retain Person result knowledge: {top_level_call:#?}"
    );
    let top_level_explicit_call = main_analysis
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("Person.call()"))
        .expect("top-level Person.call() formal expression");
    assert_eq!(
        top_level_explicit_call.callable.as_ref(),
        Some(&factory),
        "top-level explicit call must select the same canonical factory: {top_level_explicit_call:#?}"
    );
    assert_eq!(
        top_level_explicit_call.knowledge.ty(),
        Some(person_ty),
        "top-level explicit call must retain Person result knowledge: {top_level_explicit_call:#?}"
    );

    let static_person = snapshot
        .static_constant(&telos_semantic::static_constant::StaticConstantId::new(module.clone(), "person"))
        .expect("top-level person static constant");
    let checked_static_person = static_person.checked.as_ref().expect("checked static initializer");
    let static_constructor_call = checked_static_person
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("Person()"))
        .expect("static initializer Person() formal expression");
    assert_eq!(
        static_constructor_call.callable.as_ref(),
        Some(&factory),
        "static initializer must select the same canonical primary factory: {static_constructor_call:#?}"
    );
    assert_eq!(
        static_constructor_call.knowledge.ty(),
        Some(person_ty),
        "static initializer must retain the canonical Person result: {static_constructor_call:#?}"
    );
    let static_person_explicit = snapshot
        .static_constant(&telos_semantic::static_constant::StaticConstantId::new(module.clone(), "personExplicit"))
        .expect("top-level explicit-call static constant");
    let checked_static_person_explicit = static_person_explicit.checked.as_ref().expect("checked explicit-call static initializer");
    let static_explicit_call = checked_static_person_explicit
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("Person.call()"))
        .expect("static initializer Person.call() formal expression");
    assert_eq!(
        static_explicit_call.callable.as_ref(),
        Some(&factory),
        "explicit static call must select the same canonical primary factory: {static_explicit_call:#?}"
    );
    assert_eq!(
        static_explicit_call.knowledge.ty(),
        Some(person_ty),
        "explicit static call must retain the canonical Person result: {static_explicit_call:#?}"
    );

    let module_index = snapshot.source_index.module(&module).expect("source index");
    let top_level_call_site = module_index
        .expression_sites
        .iter()
        .find(|site| site.range == top_level_call.range && matches!(&site.id.owner, SourceOwner::Module(owner) if owner == &module))
        .expect("top-level module-owned Person() expression site");
    assert_eq!(
        snapshot.advisory().expression(&top_level_call_site.id).map(|fact| &fact.shape),
        Some(&ValueShape::Instance(person.clone())),
        "advisory expression projects the formal Person result"
    );
    let top_level_explicit_call_site = module_index
        .expression_sites
        .iter()
        .find(|site| site.range == top_level_explicit_call.range && matches!(&site.id.owner, SourceOwner::Module(owner) if owner == &module))
        .expect("top-level module-owned Person.call() expression site");
    assert_eq!(
        snapshot.advisory().expression(&top_level_explicit_call_site.id).map(|fact| &fact.shape),
        Some(&ValueShape::Instance(person.clone())),
        "explicit top-level advisory expression shares the formal Person result"
    );
    let person_binding = module_index
        .structure
        .bindings
        .values()
        .find(|binding| binding.name.as_ref() == "person")
        .expect("top-level person binding");
    assert_eq!(
        snapshot.advisory_fact(&person_binding.declaration_site).map(|fact| &fact.shape),
        Some(&ValueShape::Instance(person)),
        "known primary construction must project the concrete receiver into advisory binding shape"
    );
}

#[test]
fn resolved_module_empty_class_publishes_its_own_primary_call_product() {
    let module = ModuleId::synthetic(telos_modules::SyntheticProjectIdAllocator.allocate(), ModulePath::root());
    let source: Arc<str> = Arc::from(
        r#"
class Person() {}

class Probe {
  make() -> Person {
    let person = Person()
    person
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let snapshot = analysis.snapshot;

    let person = DeclarationId::new(module.clone(), "Person".into());
    let person_ty = snapshot.declarations.form(&person).expect("Person type");
    let probe = DeclarationId::new(module.clone(), "Probe".into());
    let make = CallableId::new(probe, Selector::method("make", Vec::new()).unwrap(), DispatchSide::Instance);
    let default_call = CallableId::new(person.clone(), Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert_eq!(
        snapshot.constructor_initializations.get(&default_call).map(|product| product.origin),
        Some(telos_semantic::ConstructorOrigin::PrimaryHeader)
    );

    let make_analysis = snapshot.callable_analyses.get(&make).expect("Probe.make body analysis");
    let constructor_call = make_analysis
        .expressions
        .values()
        .find(|expression| source.get(expression.range.start..expression.range.end) == Some("Person()"))
        .expect("Person() expression");
    assert_eq!(
        constructor_call.callable.as_ref(),
        Some(&default_call),
        "resolved modules must publish their own default-only construction factory: {constructor_call:#?}"
    );
    assert_eq!(
        constructor_call.knowledge.ty(),
        Some(person_ty),
        "primary call construction must preserve the resolved module's class identity: {constructor_call:#?}"
    );

    let module_index = snapshot.source_index.module(&module).expect("source index");
    let person_binding = module_index
        .structure
        .bindings
        .values()
        .find(|binding| binding.name.as_ref() == "person")
        .expect("top-level person binding");
    assert_eq!(
        snapshot.advisory_fact(&person_binding.declaration_site).map(|fact| &fact.shape),
        Some(&ValueShape::Instance(person)),
        "advisory top-level binding must preserve the concrete class identity across module boundaries"
    );
}

#[test]
fn ordinary_method_named_new_has_no_constructor_product_or_privilege() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class LegacyFactory {
  Self.new(_ value: Int) -> Int { value }
}

const value = LegacyFactory.new(42)
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let snapshot = analysis.snapshot;
    let owner = DeclarationId::new(module, "LegacyFactory".into());
    let ordinary_new = CallableId::new(owner, Selector::method("new", vec![SelectorSlot::Positional]).unwrap(), DispatchSide::Class);
    assert!(
        snapshot.callable_signatures.get(&ordinary_new).is_some(),
        "the explicitly declared method remains callable"
    );
    assert!(
        snapshot.constructor_initializations.get(&ordinary_new).is_none(),
        "a method named new is not a constructor product"
    );
}

#[test]
fn receiver_query_falls_back_to_authoritative_binding_fact() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class CellNum {
  _raw: Int

  init Self(_ raw: Int) {
    _raw = raw
  }

  Self.of(_ raw: Int) -> CellNum {
    CellNum(raw)
  }

  value() -> Int {
    _raw
  }
}

const x: Int = CellNum.of(42)

class Probe {
  run() -> Int {
    x.value()
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let snapshot = analysis.snapshot;

    let cell = DeclarationId::new(module.clone(), "CellNum".into());
    let module_index = snapshot.source_index.module(&module).expect("source index");
    let binding = module_index
        .structure
        .bindings
        .values()
        .find(|binding| binding.name.as_ref() == "x")
        .expect("top-level x binding");
    assert_eq!(
        snapshot.advisory_fact(&binding.declaration_site).map(|fact| &fact.shape),
        Some(&ValueShape::Instance(cell.clone())),
        "factory result must remain the authoritative advisory binding shape despite the bad Int annotation"
    );

    let receiver_start = source.rfind("x.value()").expect("x receiver");
    let receiver = snapshot
        .editor()
        .resolve_receiver_at(
            &module,
            SourceRange {
                start: receiver_start,
                end: receiver_start + 1,
            },
        )
        .expect("binding receiver must resolve from compiler-owned facts");
    assert!(
        receiver
            .alternatives
            .iter()
            .any(|alternative| { alternative.declaration == cell && matches!(alternative.mode, telos_semantic::ReceiverMode::Instance) }),
        "receiver query must consult the binding declaration fact when the use-site expression has no usable fact: {receiver:#?}"
    );
}

#[test]
fn advisory_inherited_call_publishes_defining_callable_target() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
base class Animal {
  speak() -> Unit {}
}

class Dog() is Animal {}

const dog = Dog()
dog.speak()
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let snapshot = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program))
        .expect("semantic test analysis should succeed")
        .snapshot;

    let animal = DeclarationId::new(module.clone(), "Animal".into());
    let speak = CallableId::new(animal, Selector::method("speak", Vec::new()).unwrap(), DispatchSide::Instance);
    let selector_offset = source.rfind("speak()").expect("call-site speak") + 1;
    assert_eq!(
        snapshot.editor().target_at(&module, selector_offset),
        Some(SemanticTargetId::Callable(speak)),
        "advisory dispatch must publish the canonical defining callable at the selector occurrence"
    );
}

#[test]
fn partial_call_candidates_are_selected_by_canonical_receiver_surface() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Service {
  compute(_ x: Int, label y: Int) -> Int { x }
  run() -> Int { self.compute(1) }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let snapshot = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program))
        .expect("semantic test analysis should succeed")
        .snapshot;
    let service = DeclarationId::new(module.clone(), "Service".into());
    let compute = CallableId::new(
        service,
        Selector::method("compute", vec![SelectorSlot::Positional, SelectorSlot::Label("label".to_string())]).unwrap(),
        DispatchSide::Instance,
    );
    let receiver_start = source.find("self.compute").expect("self receiver");
    let receiver = snapshot
        .editor()
        .resolve_receiver_at(
            &module,
            SourceRange {
                start: receiver_start,
                end: receiver_start + "self".len(),
            },
        )
        .expect("self receiver");
    let access = snapshot.editor().access_context_at(&module, receiver_start);
    let prefix = Selector::method("compute", Vec::new()).unwrap();
    let candidates = snapshot
        .editor()
        .callable_candidates(&receiver, &telos_semantic::PartialCallPattern::from_selector_prefix(&prefix), &access);
    assert_eq!(
        candidates,
        vec![compute],
        "empty written slot prefix must select the receiver's compatible canonical method"
    );
}

#[test]
fn class_object_method_family_uses_canonical_dispatch_owner_chain() {
    let module = ModuleId::synthetic(telos_modules::SyntheticProjectIdAllocator.allocate(), ModulePath::root());
    let source: Arc<str> = Arc::from(
        r#"
base class Base {
  Self.build() -> Int { 1 }
}
class Person is Base {}
class Probe {
  capture() -> Dynamic {
    let family = &Person.build...
    family
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let snapshot = analysis.snapshot;

    let base_build = CallableId::new(
        DeclarationId::new(module.clone(), "Base".into()),
        Selector::method("build", Vec::new()).unwrap(),
        DispatchSide::Class,
    );
    let module_index = snapshot.source_index.module(&module).expect("source index");
    let family_binding = module_index
        .structure
        .bindings
        .values()
        .find(|binding| binding.name.as_ref() == "family")
        .expect("family binding");
    let fact = snapshot.advisory_fact(&family_binding.declaration_site).expect("family advisory fact");
    let ValueShape::MethodFamily(family) = &fact.shape else {
        panic!("expected captured method family, got {fact:#?}");
    };
    assert!(
        family.exact.iter().any(|(_, callable)| callable == &base_build),
        "class-object family capture must retain the canonical inherited class-side callable: {family:#?}"
    );
}

fn builtin_annotation_snapshot() -> (ModuleId, Arc<str>, Arc<telos_semantic::SemanticSnapshot>, SemanticTargetId) {
    let module = ModuleId::synthetic(telos_modules::SyntheticProjectIdAllocator.allocate(), ModulePath::root());
    let source: Arc<str> = Arc::from("const x: Int = 42\n");
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let target = SemanticTargetId::Declaration(telos_semantic::core_surface::universe_declaration(UniverseKey::Int));
    (module, source, analysis.snapshot, target)
}

#[test]
fn builtin_type_annotation_has_canonical_target() {
    let (module, source, snapshot, target) = builtin_annotation_snapshot();
    let annotation_offset = source.find("Int").expect("Int annotation") + 1;
    assert_eq!(
        snapshot.editor().target_at(&module, annotation_offset),
        Some(target),
        "type annotation token must retain the exact canonical declaration target"
    );
}

#[test]
fn builtin_declaration_has_canonical_definition_site() {
    let (_, _, snapshot, target) = builtin_annotation_snapshot();
    let sites = snapshot.editor().definition_sites(&target);
    assert_eq!(
        sites.len(),
        1,
        "builtin declaration must publish exactly one canonical definition site: {sites:#?}"
    );
    let site = snapshot.source_site(&sites[0]).expect("builtin declaration source site");
    assert!(
        matches!(&site.id.owner, telos_semantic::SourceOwner::Module(owner) if owner == &telos_semantic::core_surface::universe_declaration(UniverseKey::Int).module),
        "builtin definition site must belong to Int's canonical Universe source module: {site:#?}"
    );
}

#[test]
fn native_callable_presentation_is_compiler_owned() {
    let snapshot = analyze_single_module(
        ModuleId::universe_root(),
        Arc::from("class Probe {}\n"),
        Arc::new(telos_ast::parse("class Probe {}\n", 0).program),
    )
    .expect("semantic test analysis should succeed")
    .snapshot;
    let callable = CallableId::new(
        telos_semantic::core_surface::universe_declaration(UniverseKey::Bool),
        Selector::getter("not").expect("Bool.not selector"),
        DispatchSide::Instance,
    );
    let native = snapshot.editor().native_callable_presentation(&callable).expect("native presentation metadata");
    assert!(
        native
            .documentation
            .is_some_and(|documentation| documentation.contains("sacred logical negation")),
        "unexpected native documentation: {native:#?}"
    );
}
