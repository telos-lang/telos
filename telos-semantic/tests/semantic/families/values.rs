use std::sync::Arc;

use telos_common::selector::{Selector, SelectorKind, SelectorSlot};
use telos_modules::identity::ModuleId;
use telos_semantic::AssociatedMemberId;
use telos_semantic::analyze_single_module;
use telos_semantic::checker::{AssociatedResolutionKind, CallableReferenceResolutionKind};
use telos_semantic::identity::{CallableId, DataComponentId, DeclarationId, DispatchSide, InvocationTargetId, VariantId};
use telos_semantic::types::denotation::{AssociatedValueDenotation, SemanticDenotation};

#[test]
fn captured_variant_family_preserves_exact_authorized_member_shapes() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}
class Probe {
  Self.run() -> Unit { let family = &Weird::Marker... }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let probe = DeclarationId::new(module.clone(), "Probe".into());
    let run = CallableId::new(probe, Selector::method("run", []).expect("run selector"), DispatchSide::Class);
    let callable = analysis.snapshot.callable_analyses.get(&run).expect("Probe.run analysis");
    let expression = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("&Weird::Marker..."))
        .expect("family capture expression");
    let reference = callable.callable_reference_resolutions.get(&expression.id).expect("family resolution");
    let CallableReferenceResolutionKind::Associated(resolution) = &reference.kind else {
        panic!("expected associated callable reference resolution, got {:?}", reference.kind);
    };

    let AssociatedResolutionKind::Family { members, .. } = &resolution.kind else {
        panic!("expected family resolution, got {:?}", resolution.kind);
    };
    assert_eq!(members.len(), 3);
    assert!(members.iter().any(|member| member.operation.kind == SelectorKind::Getter));
    assert!(
        members
            .iter()
            .any(|member| member.operation.kind == SelectorKind::Method && member.operation.slots.is_empty())
    );
    assert!(
        members
            .iter()
            .any(|member| member.operation.kind == SelectorKind::Method && member.operation.slots.as_ref() == [SelectorSlot::Positional])
    );

    let SemanticDenotation::AssociatedValue(denotation) = expression.denotation.as_ref().expect("captured denotation") else {
        panic!("expected captured family denotation, got {:?}", expression.denotation);
    };
    let AssociatedValueDenotation::Family { members: captured, .. } = &**denotation else {
        panic!("expected captured family denotation, got {:?}", expression.denotation);
    };
    assert_eq!(captured.len(), 3);
    assert!(
        captured
            .iter()
            .all(|member| matches!(member.member, AssociatedMemberId::Variant(VariantId { .. })))
    );
}

#[test]
fn bound_subscript_reference_publishes_subscript_family_member() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Table {
  [_ index: Int] -> Int { index }
  [_ index: Int]=(_ value: Int) { value }
}
class Probe {
  Self.run() -> Int {
    let table = Table()
    let family = &table[_]
    family[1]
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module, source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    assert!(!analysis.snapshot.has_errors(), "diagnostics: {:?}", analysis.snapshot.diagnostics);
}

#[test]
fn data_component_getter_references_resolve_to_behavioral_methods() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Version(major: Int, minor: Int, _build: String)
impl Version {
  sum -> Int { self._major + self.major + major }
  buildText -> String { self._build }
}
class Probe {
  Self.inspect(_ value: Version) -> Unit {
    let boundRef = &value.major
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    assert!(!analysis.snapshot.has_errors(), "unexpected errors: {:#?}", analysis.snapshot.diagnostics);
    let probe = DeclarationId::new(module.clone(), "Probe".into());
    let inspect = CallableId::new(
        probe,
        Selector::method("inspect", [SelectorSlot::Positional]).expect("inspect selector"),
        DispatchSide::Class,
    );
    let callable = analysis.snapshot.callable_analyses.get(&inspect).expect("Probe.inspect analysis");

    let bound_expr = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("&value.major"))
        .expect("bound component reference expression");
    let bound_res = callable.callable_reference_resolutions.get(&bound_expr.id).expect("bound resolution");

    let CallableReferenceResolutionKind::BoundFamily { members, .. } = &bound_res.kind else {
        panic!("expected bound family resolution, got {:?}", bound_res.kind);
    };
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].operation, telos_semantic::types::family::FamilyOperationShape::getter());
    let getter = CallableId::new(
        DeclarationId::new(module.clone(), "Version".into()),
        Selector::getter("major").expect("generated getter selector"),
        DispatchSide::Instance,
    );
    assert_eq!(members[0].target, InvocationTargetId::Behavioral(getter.clone()));
    let signature = analysis
        .snapshot
        .callable_signatures
        .get(&getter)
        .expect("generated getter is a canonical callable");
    assert!(signature.is_final, "generated component getters are final");
    let definition = analysis.snapshot.callable_definitions.get(&getter).expect("generated getter definition");
    assert!(matches!(
        &definition.body_provenance,
        telos_semantic::impls::CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { component }
            if component == &DataComponentId::new(DeclarationId::new(module.clone(), "Version".into()), 0)
    ));

    let sum = CallableId::new(
        DeclarationId::new(module.clone(), "Version".into()),
        Selector::getter("sum").expect("sum getter selector"),
        DispatchSide::Instance,
    );
    let sum_body = analysis.snapshot.callable_analyses.get(&sum).expect("Version.sum analysis");
    let backing_read = sum_body
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("self._major"))
        .expect("direct backing-slot expression");
    assert!(matches!(
        sum_body.associated_resolutions.get(&backing_read.id).map(|resolution| &resolution.kind),
        Some(AssociatedResolutionKind::ExactValue {
            member: AssociatedMemberId::DataComponent(component),
            ..
        }) if component == &DataComponentId::new(DeclarationId::new(module.clone(), "Version".into()), 0)
    ));
    for read in ["self.major", "major"] {
        let expression = sum_body
            .expressions
            .values()
            .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some(read))
            .unwrap_or_else(|| panic!("missing getter read {read}"));
        assert_eq!(expression.callable.as_ref(), Some(&getter), "{read} must use the generated getter Method");
    }
    let build_text = CallableId::new(
        DeclarationId::new(module.clone(), "Version".into()),
        Selector::getter("buildText").expect("buildText getter selector"),
        DispatchSide::Instance,
    );
    let build_body = analysis.snapshot.callable_analyses.get(&build_text).expect("Version.buildText analysis");
    assert!(
        build_body
            .expressions
            .values()
            .any(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("self._build")),
        "underscored logical storage remains directly readable in the owning impl"
    );

    let version = DeclarationId::new(module, "Version".into());
    let component_info = analysis.snapshot.data_semantics.data_info(&version).expect("Version components");
    assert_eq!(component_info.components[2].local_name.as_ref(), "_build");
    for name in ["_build", "build"] {
        assert!(
            analysis
                .snapshot
                .callable_signatures
                .get(&CallableId::new(
                    version.clone(),
                    Selector::getter(name).expect("underscored component selector"),
                    DispatchSide::Instance,
                ))
                .is_none(),
            "an explicitly underscored component has no synthesized `{name}` getter"
        );
    }
}

#[test]
fn data_components_do_not_enter_the_associated_callable_namespace() {
    let source: Arc<str> = Arc::from(
        r#"
data Version(major: Int)
class Probe {
  Self.lookup() -> Unit { let missing = Version::major }
  Self.reference() -> Unit { let missing = &Version::major }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(ModuleId::universe_root(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");

    let missing = analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::AssociatedFamilyMissing)
        .collect::<Vec<_>>();
    assert_eq!(missing.len(), 2, "both associated lookup forms must reject data components: {missing:#?}");
    for expression in ["Version::major", "&Version::major"] {
        let expression_start = source.find(expression).expect("source expression");
        let expression_end = expression_start + expression.len();
        assert!(
            missing
                .iter()
                .any(|diagnostic| { diagnostic.primary_range.start >= expression_start && diagnostic.primary_range.end <= expression_end }),
            "expected an associated-member diagnostic for {expression}"
        );
    }
}

#[test]
fn colliding_data_component_backing_names_are_rejected() {
    let source: Arc<str> = Arc::from(
        r#"
data TupleCollision(major: Int, _major: Int)
data RecordCollision {
  major: Int,
  _major: Int,
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(ModuleId::universe_root(), source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let duplicate = analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::DataDuplicateComponent)
        .collect::<Vec<_>>();
    let backing_collisions = duplicate
        .iter()
        .filter(|diagnostic| diagnostic.message.contains("share logical backing name `_major`"))
        .count();
    assert_eq!(backing_collisions, 2, "both product shapes collide on logical slot `_major`: {duplicate:#?}");
}

#[test]
fn tuple_bound_lookup_contextually_erases_to_broad_callable() {
    use telos_semantic::types::store::TypeData;
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
type Row = (Int, String, name: Symbol, ready: Bool)
fn invoke(_ reader: (Int) -> Option<Int | String | Symbol | Bool>) -> Option<Int | String | Symbol | Bool> {
    reader.call(0)
}
class Probe {
    Self.run(_ row: Row) -> Option<Int | String | Symbol | Bool> { invoke(&row.at(_)) }
    Self.capture(_ row: Row) -> Unit { let family = &row.at(_) }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "{:#?}", parsed.errors);
    let snapshot = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program))
        .unwrap()
        .snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    let owner = DeclarationId::new(module, "Probe".into());
    for (name, erased) in [("run", true), ("capture", false)] {
        let callable = CallableId::new(owner.clone(), Selector::method(name, [SelectorSlot::Positional]).unwrap(), DispatchSide::Class);
        let analysis = snapshot.callable_analyses.get(&callable).unwrap();
        let (id, reference) = analysis.callable_reference_resolutions.iter().next().unwrap();
        let CallableReferenceResolutionKind::BoundFamily { family_type, members, .. } = &reference.kind else {
            panic!("expected retained exact acquisition");
        };
        assert_eq!(members.len(), 1);
        let ty = analysis.expressions.get(id).unwrap().knowledge.ty().unwrap();
        if erased {
            let TypeData::Callable(callable) = snapshot.store.get(ty) else {
                panic!("expected erased callable, got {}", snapshot.store.format_type(ty));
            };
            assert_eq!(snapshot.store.format_type(callable.parameters[0].ty), "Int");
            let (_, args) = snapshot.store.applied_nominal_static_parts(callable.return_type).expect("Option");
            let payload = args[0].as_type_id().unwrap();
            let TypeData::Union(types) = snapshot.store.get(payload) else {
                panic!("expected broad union, got {}", snapshot.store.format_type(payload));
            };
            assert_eq!(types.len(), 4);
        } else {
            assert_eq!(ty, *family_type);
        }
    }
}
