//! SC-2 owner-relative receiver specialization laws.

use crate::semantic::support::{Fixture, applied};
use telos_native_meta::UniverseKey;
use telos_semantic::checker::analysis::AnalysisStatus;
use telos_semantic::checker::context::CheckerControl;
use telos_semantic::core_surface::universe_declaration;
use telos_semantic::explain::ExplanationStep;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::instantiation::{GenericInstantiation, RowMaterializationMode, TypeMaterializationError, materialize_type};
use telos_semantic::types::parameter::TypeParameterOwner;
use telos_semantic::types::specialization::specialize_receiver_to_owner;
use telos_semantic::types::store::StaticArgument;

#[test]
fn canonical_any_receiver_preserves_typed_universal_members() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ value: Any) -> Unit {
    let behavior = value.class
    let name = value.class.name
    let text = value.toString
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let behavior_type = fixture
        .analysis
        .snapshot
        .declarations
        .form(&universe_declaration(UniverseKey::Behavior))
        .expect("Behavior type");
    assert_eq!(fixture.binding(run, "behavior").current.ty(), Some(behavior_type));
    assert_eq!(fixture.binding(run, "name").current.ty(), Some(fixture.ty("String")));
    assert_eq!(fixture.binding(run, "text").current.ty(), Some(fixture.ty("String")));
    fixture.assert_no_error_diagnostics();
}

#[test]
fn canonical_any_ancestor_preserves_typed_members_and_actual_self() {
    let fixture = Fixture::new(
        r#"
class Child {}
class Probe {
  Self.run(_ child: Child) -> Unit {
    let behavior = child.class
    let name = child.class.name
    let text = child.toString
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let behavior_type = fixture
        .analysis
        .snapshot
        .declarations
        .form(&universe_declaration(UniverseKey::Behavior))
        .expect("Behavior type");
    assert_eq!(fixture.binding(run, "behavior").current.ty(), Some(behavior_type));
    assert_eq!(fixture.binding(run, "name").current.ty(), Some(fixture.ty("String")));
    assert_eq!(fixture.binding(run, "text").current.ty(), Some(fixture.ty("String")));

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let any_owner = universe_declaration(UniverseKey::Any);
    for receiver in [store.any(), fixture.ty("Child")] {
        let specialization = specialize_receiver_to_owner(
            &mut store,
            &*fixture.analysis.snapshot.hierarchy,
            receiver,
            &any_owner,
            &CheckerControl::default(),
        )
        .expect("canonical Any owner is reachable");
        assert_eq!(specialization.receiver, receiver);
        assert_eq!(specialization.environment.get_self(), Some(receiver));
        let ancestor = specialization.path.last().expect("Any specialization path");
        assert_eq!(ancestor.owner, any_owner);
        assert_eq!(ancestor.specialized_form, store.any());
    }
    fixture.assert_no_error_diagnostics();
}

#[test]
fn value_binding_is_not_dynamic_and_survives_nested_type_application() {
    let fixture = Fixture::new("data Packet<N: Int>(bytes: Int)\n");
    let owner = fixture.decl("Packet");
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let parameter = store
        .find_type_parameter_id(&TypeParameterOwner::Declaration(owner.clone()), 0)
        .expect("Packet value parameter");
    let parameter_form = store.parameter_form(parameter);
    let result_template = fixture
        .analysis
        .snapshot
        .data_semantics
        .data_info(&owner)
        .expect("Packet data semantics")
        .constructor
        .result_type_template;
    let StaticArgument::Value(value) = store.int_argument(3_i64) else {
        unreachable!("int_argument produces a value argument");
    };

    let mut value_instantiation = GenericInstantiation::default();
    value_instantiation.bind_value(parameter, value);
    assert_eq!(
        materialize_type(
            &mut store,
            parameter_form,
            &value_instantiation,
            RowMaterializationMode::PreserveUnboundStableTail,
        ),
        Err(TypeMaterializationError::ValueAsType(parameter))
    );
    let value_result = materialize_type(
        &mut store,
        result_template,
        &value_instantiation,
        RowMaterializationMode::PreserveUnboundStableTail,
    )
    .expect("value arguments remain materializable inside applied types");
    assert_eq!(
        store.applied_nominal_static_parts(value_result).expect("specialized Packet").1,
        vec![StaticArgument::Value(value)]
    );

    let mut dynamic_instantiation = GenericInstantiation::default();
    dynamic_instantiation.bind_dynamic(parameter);
    assert_eq!(
        materialize_type(
            &mut store,
            parameter_form,
            &dynamic_instantiation,
            RowMaterializationMode::PreserveUnboundStableTail,
        ),
        Err(TypeMaterializationError::DynamicBoundary(parameter))
    );
    let dynamic_result = materialize_type(
        &mut store,
        result_template,
        &dynamic_instantiation,
        RowMaterializationMode::PreserveUnboundStableTail,
    )
    .expect("Dynamic remains materializable inside applied types");
    assert_eq!(
        store.applied_nominal_static_parts(dynamic_result).expect("Packet<Dynamic>").1,
        vec![StaticArgument::DynamicType]
    );
}

#[test]
fn value_classified_parameter_is_checked_as_its_classifier_in_module_call() {
    let fixture = Fixture::new(
        r#"
const data PermissionKind { Read, Write }
fn permits(_ permission: PermissionKind) -> Bool { true }
data Permission<P: PermissionKind>()
impl<P: PermissionKind> Permission<P> {
  Self.issue() -> Bool { permits(P) }
}
"#,
    );
    let issue = fixture.callable("Permission", "issue", DispatchSide::Class);
    let parameter = fixture.expression(issue, "P");
    assert_eq!(parameter.knowledge.ty(), Some(fixture.ty("PermissionKind")));
    let call = fixture.expression(issue, "permits(P)");
    assert!(matches!(call.status, AnalysisStatus::Ready), "call status: {:?}", call.status);
    assert!(call.callable.as_ref().is_some_and(|target| target.is_module_function()));
    fixture.assert_no_error_diagnostics();
}

#[test]
fn direct_generic_receiver_specializes_member_contract() {
    let fixture = Fixture::new(
        r#"
class Box<T> {
  value(_ value: T) -> T { value }
}

class Probe {
  Self.run(_ box: Box<Int>) -> Unit {
    let result = box.value(1)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(fixture.binding(run, "result").current.ty(), Some(fixture.ty("Int")));
    assert_eq!(fixture.binding(run, "result").current.status(), Some(telos_semantic::EvidenceStatus::Assumed));
}

#[test]
fn transformed_single_hop_receiver_projects_owner_argument() {
    let fixture = Fixture::new(
        r#"
base class Parent<T> {
  value() -> T { 1 }
}

class Child<T> is Parent<List<T>> {}

class Probe {
  Self.run(_ child: Child<Int>) -> Unit {
    let result = child.value()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let result = fixture.binding(run, "result");
    fixture.assert_type(result.current.ty().expect("projected result"), applied("List", [fixture.ty("Int").into()]));
    fixture.assert_trace_has(run, fixture.expression(run, "child.value()"), |step| {
        matches!(
            step,
            ExplanationStep::CallableSelection {
                declaring_owner,
                specialization_path,
                ..
            } if declaring_owner.name.as_ref() == "Parent"
                && specialization_path.len() == 2
                && specialization_path[0].name.as_ref() == "Child"
                && specialization_path[1].name.as_ref() == "Parent"
        )
    });
}

#[test]
fn class_and_method_generics_specialize_together() {
    let fixture = Fixture::new(
        r#"
class Pairer<T> {
  pair<U>(_ value: U) -> (T, U) { (1, value) }
}

class Probe {
  Self.run(_ pairer: Pairer<Int>) -> Unit {
    let result = pairer.pair("text")
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    fixture.assert_tuple_types(
        fixture.binding(run, "result").current.ty().expect("generic pair result"),
        &[fixture.ty("Int"), fixture.ty("String")],
    );
}

#[test]
fn multi_hop_receiver_projects_each_generic_supertype_template() {
    let fixture = Fixture::new(
        r#"
base class Base<T> {
  value() -> T { 1 }
}

base class Middle<T> is Base<Option<T>> {}
class Leaf<T> is Middle<T> {}

class Probe {
  Self.run(_ leaf: Leaf<Int>) -> Unit {
    let result = leaf.value()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let result = fixture.binding(run, "result");
    fixture.assert_type(result.current.ty().expect("projected result"), applied("Option", [fixture.ty("Int").into()]));
}

#[test]
fn receiver_specialization_carries_method_generic_constraints() {
    let fixture = Fixture::new(
        r#"
base class Animal {}
class Cat is Animal { init Self() {} }

class Holder<T> {
  convert<U>(_ value: U) -> U where U <: T { value }
}

class Probe {
  Self.run(_ holder: Holder<Animal>, _ cat: Cat) -> Unit {
    let result = holder.convert(cat)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let result = fixture.binding(run, "result");
    assert_eq!(result.current.ty(), Some(fixture.ty("Cat")), "{result:#?}");
    assert!(matches!(fixture.expression(run, "holder.convert(cat)").status, AnalysisStatus::Ready));
}

#[test]
fn self_inherited_member_uses_actual_receiver_type() {
    let fixture = Fixture::new(
        r#"
class Box<T> {}
base class Parent {
  wrap() -> Box<Self> { 1 }
}
class Child is Parent {}

class Probe {
  Self.run(_ child: Child) -> Unit {
    let result = child.wrap()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let result = fixture.binding(run, "result");
    fixture.assert_type(result.current.ty().expect("projected result"), applied("Box", [fixture.ty("Child").into()]));
}

#[test]
fn explicit_dynamic_owner_argument_is_preserved_by_receiver_specialization() {
    fn owner_argument(source_type: &str, dynamic: bool) -> (Fixture, telos_semantic::types::environment::TypeEnvironment) {
        let fixture = Fixture::new_allowing_internal_incidents(&format!(
            "class Box<T> {{ ping() -> Box<T> {{ self }} }}\n\
             class Probe {{ Self.run(_ box: Box<{source_type}>) -> Dynamic {{ box.ping() }} }}\n"
        ));
        let run = fixture.callable("Probe", "run", DispatchSide::Class);
        let call = fixture.expression(run, "box.ping()");
        let selected = fixture.callable_id("Box", "ping", DispatchSide::Instance);
        assert_eq!(call.callable.as_ref(), Some(&selected), "receiver must select Box.ping");

        let receiver = fixture.binding(run, "box").current.ty().expect("annotated receiver type");
        let owner = fixture.decl("Box");
        let (_, arguments) = fixture
            .analysis
            .snapshot
            .store
            .applied_nominal_static_parts(receiver)
            .expect("applied Box receiver");
        assert_eq!(
            arguments.as_slice(),
            &[if dynamic {
                StaticArgument::DynamicType
            } else {
                StaticArgument::Term(fixture.ty("Int"))
            }]
        );

        let parameter = fixture
            .analysis
            .snapshot
            .store
            .find_type_parameter_id(&TypeParameterOwner::Declaration(owner.clone()), 0)
            .expect("Box owner parameter");
        let parameter_data = fixture.analysis.snapshot.store.type_parameter(parameter);
        assert_eq!(parameter_data.owner, TypeParameterOwner::Declaration(owner.clone()));
        assert_eq!(parameter_data.index, 0);
        assert_eq!(parameter_data.kind, telos_semantic::types::id::KindId::TYPE);

        let mut store = (*fixture.analysis.snapshot.store).clone();
        let specialization = specialize_receiver_to_owner(&mut store, &*fixture.analysis.snapshot.hierarchy, receiver, &owner, &CheckerControl::default())
            .expect("exact Box receiver specialization");
        let environment = specialization.environment;
        assert_eq!(environment.get_param(parameter), (!dynamic).then_some(fixture.ty("Int")));
        assert_eq!(environment.is_dynamic(parameter), dynamic);
        assert_eq!(environment.get_row(parameter), None);
        (fixture, environment)
    }

    let (dynamic_fixture, _) = owner_argument("Dynamic", true);
    dynamic_fixture.assert_no_internal_incidents();
    let run = dynamic_fixture.callable("Probe", "run", DispatchSide::Class);
    let call = dynamic_fixture.expression(run, "box.ping()");
    let parameter = dynamic_fixture
        .analysis
        .snapshot
        .store
        .find_type_parameter_id(&TypeParameterOwner::Declaration(dynamic_fixture.decl("Box")), 0)
        .expect("Box owner parameter");
    assert_eq!(
        call.call_specialization
            .as_ref()
            .and_then(|value| value.bindings.iter().find(|(id, _)| *id == parameter).map(|(_, arg)| *arg)),
        Some(StaticArgument::DynamicType)
    );
    let mut store = (*dynamic_fixture.analysis.snapshot.store).clone();
    let box_decl = dynamic_fixture.decl("Box");
    let box_parameter = store
        .find_type_parameter_id(&TypeParameterOwner::Declaration(box_decl.clone()), 0)
        .expect("Box<T> owner parameter");
    let parameter_form = store.parameter_form(box_parameter);
    let ping = dynamic_fixture.callable_id("Box", "ping", DispatchSide::Instance);
    let nested_parameter = dynamic_fixture
        .analysis
        .snapshot
        .callable_signatures
        .get(&ping)
        .expect("Box.ping signature")
        .declared_return
        .canonical_type()
        .expect("proper nested Box<T> return type");
    let mut instantiation = telos_semantic::types::instantiation::GenericInstantiation::default();
    instantiation.bind_dynamic(box_parameter);
    assert_eq!(
        telos_semantic::types::instantiation::materialize_type(
            &mut store,
            parameter_form,
            &instantiation,
            telos_semantic::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
        ),
        Err(telos_semantic::types::instantiation::TypeMaterializationError::DynamicBoundary(box_parameter))
    );
    let nested = telos_semantic::types::instantiation::materialize_type(
        &mut store,
        nested_parameter,
        &instantiation,
        telos_semantic::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
    )
    .expect("nested type application can carry Dynamic");
    assert_eq!(
        store.applied_nominal_static_parts(nested).expect("materialized Box<Dynamic>").1,
        vec![StaticArgument::DynamicType]
    );

    let (int_fixture, _) = owner_argument("Int", false);
    int_fixture.assert_no_internal_incidents();
    let run = int_fixture.callable("Probe", "run", DispatchSide::Class);
    let call = int_fixture.expression(run, "box.ping()");
    let parameter = int_fixture
        .analysis
        .snapshot
        .store
        .find_type_parameter_id(&TypeParameterOwner::Declaration(int_fixture.decl("Box")), 0)
        .expect("Box owner parameter");
    assert_eq!(
        call.call_specialization
            .as_ref()
            .and_then(|value| value.bindings.iter().find(|(id, _)| *id == parameter).map(|(_, arg)| *arg)),
        Some(StaticArgument::Term(int_fixture.ty("Int")))
    );
}

#[test]
fn class_side_owner_specialization_supports_unsaturated_and_dynamic_receivers_without_incidents() {
    let source = r#"
class Box<T> {
    init Self.make(_ value: T) {}
}

class Probe {
    unsaturated() -> Box<Int> {
        Box.make(42)
    }

    dynamicApplied() -> Box<Dynamic> {
        Box<Dynamic>.make(42)
    }
}
"#;
    let fixture = Fixture::new(source);
    fixture.assert_no_error_diagnostics();
    fixture.assert_no_internal_incidents();

    let box_parameter = fixture
        .analysis
        .snapshot
        .store
        .find_type_parameter_id(&TypeParameterOwner::Declaration(fixture.decl("Box")), 0)
        .expect("Box owner parameter");

    let unsaturated = fixture.callable("Probe", "unsaturated", DispatchSide::Instance);
    let unsaturated_call = fixture.expression(unsaturated, "Box.make(42)");
    assert_eq!(
        unsaturated_call
            .call_specialization
            .as_ref()
            .and_then(|value| value.bindings.iter().find(|(id, _)| *id == box_parameter).map(|(_, arg)| *arg)),
        Some(StaticArgument::Term(fixture.ty("Int")))
    );

    let dynamic_applied = fixture.callable("Probe", "dynamicApplied", DispatchSide::Instance);
    let dynamic_call = fixture.expression(dynamic_applied, "Box<Dynamic>.make(42)");
    assert!(matches!(
        dynamic_call.status,
        telos_semantic::checker::analysis::AnalysisStatus::DynamicBoundary(_)
    ));
}
