use std::sync::Arc;

use telos_ast::parse;
use telos_common::selector::Selector;
use telos_modules::identity::ModuleId;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::types::parameter::{SelfTypeTerm, TypeTerm};
use telos_semantic::types::store::TypeData;
use telos_semantic::{DeclaredTypeState, analyze_single_module};

#[test]
fn instance_method_can_return_its_nominal_self_value() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from("class Probe<T> { identity() -> Self { self } }\n");
    let parsed = parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);

    let analysis = analyze_single_module(module, source, Arc::new(parsed.program)).expect("semantic analysis should succeed");
    assert!(
        !analysis.snapshot.has_errors(),
        "an instance receiver is the current nominal Self type: {:#?}",
        analysis.snapshot.diagnostics
    );
}

#[test]
fn explicit_dynamic_return_is_checked_as_a_boundary() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from("class Probe { value() -> Dynamic { return 1 } }\n");
    let parsed = parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);

    let analysis = analyze_single_module(module, source, Arc::new(parsed.program)).expect("semantic analysis should succeed");
    assert!(
        !analysis.snapshot.has_errors(),
        "an explicit Dynamic result owns a boundary contract: {:#?}",
        analysis.snapshot.diagnostics
    );
}

#[test]
fn source_self_signature_records_owner_and_dispatch_side() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
base class Base {
    instance() -> Self { ... }

    Self.class_side() -> Self { ... }
}

class Derived is Base {}
"#,
    );
    let parsed = parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    assert!(!analysis.snapshot.has_errors(), "diagnostics: {:?}", analysis.snapshot.diagnostics);

    let owner = DeclarationId::new(module.clone(), "Base".into());
    let derived = DeclarationId::new(module, "Derived".into());
    for (name, side) in [("instance", DispatchSide::Instance), ("class_side", DispatchSide::Class)] {
        let callable = CallableId::new(owner.clone(), Selector::method(name, []).unwrap(), side);
        let signature = analysis.snapshot.callable_signatures.get(&callable).expect("source signature");
        let DeclaredTypeState::Known(term) = &signature.declared_return.state else {
            panic!("expected known Self return for {name}");
        };
        let TypeTerm::Canonical(ty) = term else {
            panic!("expected canonical Self type");
        };
        let TypeData::SelfType(SelfTypeTerm {
            owner: actual_owner,
            side: actual_side,
            ..
        }) = analysis.snapshot.store.get(*ty)
        else {
            panic!("expected Self type in {name} signature");
        };
        assert_eq!(actual_owner, &owner);
        assert_eq!(actual_side, &side);
    }

    let inherited = analysis.snapshot.dispatch.resolve_callable_id(
        &*analysis.snapshot.hierarchy,
        &derived,
        DispatchSide::Instance,
        &Selector::method("instance", []).unwrap(),
    );
    assert_eq!(
        inherited,
        Some(CallableId::new(owner, Selector::method("instance", []).unwrap(), DispatchSide::Instance))
    );
}

#[test]
fn declaration_generics_parameterize_class_side_templates() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Box<T> {
    init Self(value: T) {}

    value() -> T { ... }

    Self.class_value() -> T { ... }
}
"#,
    );
    let parsed = parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let owner = DeclarationId::new(module, "Box".into());
    let instance = analysis
        .snapshot
        .callable_signatures
        .get(&CallableId::new(owner.clone(), Selector::method("value", []).unwrap(), DispatchSide::Instance))
        .expect("instance signature");
    let DeclaredTypeState::Known(TypeTerm::Canonical(instance_ty)) = &instance.declared_return.state else {
        panic!("instance member should resolve ambient T");
    };
    assert!(matches!(analysis.snapshot.store.get(*instance_ty), TypeData::Parameter(_)));

    let class_side = analysis
        .snapshot
        .callable_signatures
        .get(&CallableId::new(
            owner.clone(),
            Selector::method("class_value", []).unwrap(),
            DispatchSide::Class,
        ))
        .expect("class-side signature");
    let DeclaredTypeState::Known(TypeTerm::Canonical(class_side_ty)) = &class_side.declared_return.state else {
        panic!("class-side template should retain ambient declaration generic parameter");
    };
    assert!(matches!(analysis.snapshot.store.get(*class_side_ty), TypeData::Parameter(_)));

    let constructor = analysis
        .snapshot
        .callable_signatures
        .iter()
        .map(|(_, signature)| signature)
        .find(|signature| {
            signature.owner == owner
                && signature.side == DispatchSide::Class
                && matches!(&signature.selector.base, telos_common::selector::SelectorBase::Named(name) if name == "call")
        })
        .expect("constructor signature");
    let DeclaredTypeState::Known(TypeTerm::Canonical(constructor_parameter_ty)) =
        &constructor.parameter_declared_type_at(0).expect("constructor parameter").state
    else {
        panic!("constructor should resolve owner generic parameter");
    };
    assert!(matches!(analysis.snapshot.store.get(*constructor_parameter_ty), TypeData::Parameter(_)));
    let DeclaredTypeState::Known(TypeTerm::Canonical(constructor_ty)) = &constructor.declared_return.state else {
        panic!("constructor should publish Self return");
    };
    assert!(matches!(analysis.snapshot.store.get(*constructor_ty), TypeData::SelfType(term) if term.owner == owner));
}
