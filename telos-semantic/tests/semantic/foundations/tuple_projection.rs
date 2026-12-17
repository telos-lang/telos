use std::sync::Arc;
use telos_semantic::checker::AssociatedResolutionKind;
use telos_semantic::types::store::TupleLane;

fn analyze(source: &str) -> Arc<telos_semantic::SemanticSnapshot> {
    let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("tuple_projection_test").unwrap(),
    ]));
    let parsed = telos_ast::parse_source(source, 0).unwrap();
    telos_semantic::workspace::try_analyze_single_module_with_request(
        module,
        source.into(),
        Arc::new(parsed),
        telos_semantic::request::SemanticProductRequest::canonical_compiler_image(),
    )
    .unwrap()
    .snapshot
}

#[test]
fn stable_tuple_g5_projection() {
    let snapshot = analyze(
        r#"
class Probe {
    Self.first(_ t: (Int, ready: Bool)) -> Int { t.0 }
    Self.second(_ t: (Int, ready: Bool)) -> Bool { t.1 }
    Self.label(_ t: (Int, *: String, ready: Bool)) -> Bool { t.ready }
}
"#,
    );
    assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
    let mut slots = Vec::new();
    for (_, analysis) in snapshot.executable_analyses() {
        for (id, resolution) in analysis.associated_resolutions.iter() {
            if let AssociatedResolutionKind::TupleProjection {
                receiver, slot, value_type, ..
            } = &resolution.kind
            {
                assert_eq!(analysis.expressions.get(id).unwrap().knowledge.ty(), Some(*value_type));
                assert_eq!(analysis.expressions.get(receiver).unwrap().knowledge.ty(), Some(resolution.owner_form));
                slots.push((slot.lane == TupleLane::Labeled, slot.index));
            }
        }
    }
    slots.sort_unstable();
    assert_eq!(slots, [(false, 0), (true, 0), (true, 0)]);
}

#[test]
fn stable_tuple_g5_prohibits_unstable_ordinal() {
    for source in ["t.1", "t.4294967296", "t.18446744073709551616"] {
        let snapshot = analyze(&format!(
            "class Probe {{\n Self.read(_ t: (Int, *: String, ready: Bool)) -> Any {{ {source} }}\n}}\n"
        ));
        assert!(snapshot.has_errors(), "{source}");
    }
}

#[test]
fn stable_tuple_g5_conditional_getter_surface_blocks_named_structural_fallback() {
    let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("tuple").unwrap(),
    ]));
    let source = r#"
intrinsic type data TypePack
intrinsic type data LabeledTypePack
intrinsic type data CompleteTypePack
intrinsic data Tuple<***Es>(***Es)
trait Gate {}
impl<***Es> Tuple<***Es> where Tuple<***Es> |= Gate {
    ready -> Bool { false }
}
class Probe {
    Self.read(_ t: (Int, ready: Bool)) -> Bool { t.ready }
}
"#;
    let parsed = telos_ast::parse_source(source, 0).unwrap();
    let snapshot = telos_semantic::workspace::try_analyze_single_module_with_request(
        module,
        source.into(),
        Arc::new(parsed),
        telos_semantic::request::SemanticProductRequest::canonical_compiler_image(),
    )
    .unwrap()
    .snapshot;

    assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
    let (_, body) = snapshot
        .executable_analyses()
        .find(|(id, _)| id.selector.encode() == "read(_)")
        .expect("Probe.read analysis");
    assert!(
        !body
            .associated_resolutions
            .iter()
            .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. })),
        "a conditional getter surface without authenticated definitive absence must block structural Tuple fallback"
    );
}

#[test]
fn stable_tuple_g5_union_requires_common_coordinate() {
    let common = analyze(
        r#"
class Probe {
    Self.first(_ t: (Int, Bool) | (String, Bool)) -> Int | String { t.0 }
    Self.ready(_ t: (Int, ready: Bool) | (String, ready: Bool)) -> Bool { t.ready }
}
"#,
    );
    assert!(!common.has_errors(), "{:?}", common.diagnostics);
    let slots: Vec<_> = common
        .executable_analyses()
        .flat_map(|(_, body)| body.associated_resolutions.iter())
        .filter_map(|(_, row)| match &row.kind {
            AssociatedResolutionKind::TupleProjection { slot, .. } => Some(*slot),
            _ => None,
        })
        .collect();
    assert_eq!(slots.len(), 2);
    assert!(slots.iter().any(|slot| slot.lane == TupleLane::Positional && slot.index == 0));
    assert!(slots.iter().any(|slot| slot.lane == TupleLane::Labeled && slot.index == 0));
    let reordered = analyze(
        r#"
class Probe {
    Self.ready(_ t: (ready: Bool, value: Int) | (value: Int, ready: Bool)) -> Bool { t.ready }
}
"#,
    );
    assert!(reordered.has_errors());
    assert!(!reordered.executable_analyses().any(|(_, body)| {
        body.associated_resolutions
            .iter()
            .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. }))
    }));
}

#[test]
fn stable_tuple_g5_inaccessible_getter_blocks_named_projection() {
    let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("tuple").unwrap(),
    ]));
    let source = r#"
intrinsic type data TypePack
intrinsic type data LabeledTypePack
intrinsic type data CompleteTypePack
intrinsic data Tuple<***Es>(***Es)
impl<***Es> Tuple<***Es> {
    private ready -> Bool { false }
}
class Probe {
    Self.named(_ t: (Int, ready: Bool)) -> Bool { t.ready }
    Self.ordinal(_ t: (Int, ready: Bool)) -> Bool { t.1 }
}
"#;
    let parsed = telos_ast::parse_source(source, 0).unwrap();
    let snapshot = telos_semantic::workspace::try_analyze_single_module_with_request(
        module,
        source.into(),
        Arc::new(parsed),
        telos_semantic::request::SemanticProductRequest::canonical_compiler_image(),
    )
    .unwrap()
    .snapshot;

    assert!(
        snapshot.has_errors(),
        "private Tuple.ready getter must cause an accessibility error, not fall back to structural projection"
    );
    let (_, named) = snapshot
        .executable_analyses()
        .find(|(id, _)| id.selector.encode() == "named(_)")
        .expect("Probe.named");
    assert!(
        !named
            .associated_resolutions
            .iter()
            .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. })),
        "inaccessible getter must block named structural projection"
    );
    let (_, ordinal) = snapshot
        .executable_analyses()
        .find(|(id, _)| id.selector.encode() == "ordinal(_)")
        .expect("Probe.ordinal");
    assert!(
        ordinal
            .associated_resolutions
            .iter()
            .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. })),
        "ordinal projection must remain unaffected by named getter"
    );
}

#[test]
fn stable_tuple_g5_ambiguous_getter_blocks_named_projection() {
    use crate::semantic::support::Fixture;
    let fixture = Fixture::new(
        r#"
from universe.tuple import Tuple, CompleteTypePack
trait Left { ready -> Bool { true } }
trait Right { ready -> Bool { false } }
impl<***Es> Left for Tuple<***Es> {}
impl<***Es> Right for Tuple<***Es> {}
class Probe {
    Self.named(_ t: (Int, ready: Bool)) -> Bool { t.ready }
    Self.ordinal(_ t: (Int, ready: Bool)) -> Bool { t.1 }
}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let (_, named) = snapshot
        .executable_analyses()
        .find(|(id, _)| id.selector.encode() == "named(_)")
        .expect("Probe.named");
    assert!(
        snapshot.has_errors(),
        "ambiguous Tuple.ready getters must error instead of falling back to structural projection; named.associated_resolutions={:?}",
        named.associated_resolutions
    );
    assert!(
        !named
            .associated_resolutions
            .iter()
            .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. })),
        "ambiguous getters must block named structural projection"
    );
    let (_, ordinal) = snapshot
        .executable_analyses()
        .find(|(id, _)| id.selector.encode() == "ordinal(_)")
        .expect("Probe.ordinal");
    assert!(
        ordinal
            .associated_resolutions
            .iter()
            .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. })),
        "ordinal projection must remain unaffected by ambiguous named getters"
    );
}

#[test]
fn stable_tuple_g5_validate_projection_prefix_rejects_shadowing_and_conditional_getters() {
    use crate::semantic::incremental::support::single_module_input;
    use telos_semantic::SemanticWorkspaceSession;
    use telos_semantic::core_surface::tuple_projection::validate_projection_prefix;
    use telos_semantic::types::outcome::{CancellationToken, QueryBudget};

    let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("tuple").unwrap(),
    ]));
    let base = r#"
intrinsic type data TypePack
intrinsic type data LabeledTypePack
intrinsic type data CompleteTypePack
intrinsic data Tuple<***Es>(***Es)
class Probe {
    Self.named(_ t: (Int, ready: Bool)) -> Bool { t.ready }
}
"#;
    let ordinal_only = r#"
intrinsic type data TypePack
intrinsic type data LabeledTypePack
intrinsic type data CompleteTypePack
intrinsic data Tuple<***Es>(***Es)
class Probe {
    Self.ordinal(_ t: (Int, ready: Bool)) -> Bool { t.1 }
}
"#;
    let applicable_getter = format!("{base}\nimpl<***Es> Tuple<***Es> {{ ready -> Bool {{ false }} }}\n");
    let conditional_getter = format!("{base}\ntrait Gate {{}}\nimpl<***Es> Tuple<***Es> where Tuple<***Es> |= Gate {{ ready -> Bool {{ false }} }}\n");

    let mut session = SemanticWorkspaceSession::new();
    let local_named = session.update(single_module_input(module.clone(), base, 1)).unwrap().snapshot;
    let local_ordinal = session.update(single_module_input(module.clone(), ordinal_only, 2)).unwrap().snapshot;
    let prefix_applicable = session.update(single_module_input(module.clone(), &applicable_getter, 3)).unwrap().snapshot;
    let prefix_conditional = session.update(single_module_input(module.clone(), &conditional_getter, 4)).unwrap().snapshot;
    let prefix_clean = session.update(single_module_input(module, base, 5)).unwrap().snapshot;

    let cancel = CancellationToken::new();
    assert!(validate_projection_prefix(&local_named, &prefix_clean, &mut QueryBudget::new(100_000), &cancel).is_ok());
    let err_applicable = validate_projection_prefix(&local_named, &prefix_applicable, &mut QueryBudget::new(100_000), &cancel)
        .expect_err("applicable getter in prefix must reject imported named projection");
    assert!(err_applicable.contains("shadows"), "{err_applicable}");

    let err_conditional = validate_projection_prefix(&local_named, &prefix_conditional, &mut QueryBudget::new(100_000), &cancel)
        .expect_err("conditional getter in prefix must reject imported named projection");
    assert!(err_conditional.contains("authenticated"), "{err_conditional}");

    // Ordinal projection remains valid even when `ready` getter is added to the prefix.
    assert!(validate_projection_prefix(&local_ordinal, &prefix_applicable, &mut QueryBudget::new(100_000), &cancel).is_ok());
}

#[test]
fn structural_tuple_self_preserves_receiver_for_generic_argument_inference() {
    let snapshot = analyze(r#"
class Probe {
    Self.pair<C>(_ a: C, _ b: C) -> (C, C) { (a, b) }
    Self.first<C>(_ a: C) -> C { a }
    Self.nominal(_ t: (Float, Float)) -> (Float, Float) { Probe.pair(t[0], t[1]) }
    Self.rigid<T>(_ t: (T, T)) -> (T, T) { Probe.pair(t[0], t[1]) }
    Self.nested<T>(_ t: (Option<T>, Option<T>)) -> Option<T> { Probe.first(t[0]) }
    Self.runtimeKey(_ t: (Int, Bool), _ i: Int) -> Int | Bool { Probe.first(t[i]) }
    Self.hetero(_ t: (Int, Bool)) -> Int { Probe.first(t[0]) }
}
"#);
    assert!(!snapshot.has_errors(), "tuple receiver specialization diagnostics: {:#?}", snapshot.diagnostics);
    let store = &snapshot.store;
    let mut checked = 0;
    for (id, body) in snapshot.executable_analyses() {
        if matches!(id.selector.encode().as_str(), "nominal(_)" | "rigid(_)" | "nested(_)" | "runtimeKey(_,_)" | "hetero(_)") {
            checked += 1;
            let indexes: Vec<_> = body.expressions.values().filter(|row| row.callable.as_ref().is_some_and(|id| id.selector.encode() == "[_]")).collect();
            assert!(!indexes.is_empty(), "missing checked Tuple indexing in {id:?}");
            for row in indexes {
                let ty = row.knowledge.ty().expect("specialized Tuple result");
                assert!(!matches!(store.get(ty), telos_semantic::types::store::TypeData::TypeMemberProjection(_)), "unspecialized Tuple result in {id:?}");
                assert!(row.status.is_ready());
                if id.selector.encode() == "hetero(_)" {
                    let observation = row.tuple_at_source_observation.as_ref().expect("accepted owner publishes exact lookup");
                    assert!(observation.requires_executable_result());
                    assert_eq!(observation.recipe_types().unwrap().1, ty);
                }
            }
        }
    }
    assert_eq!(checked, 5);
    let rejected = analyze(r#"
class Probe {
    Self.same<C>(_ a: C, _ b: C) -> C { a }
    Self.bad(_ t: (Int, Bool)) -> String { Probe.same(t[0], true) }
}
"#);
    assert!(rejected.has_errors(), "incompatible enclosing result must be rejected");
    let (_, body) = rejected.executable_analyses().find(|(id, _)| id.selector.encode() == "bad(_)").unwrap();
    assert!(body.expressions.values().all(|row| row.tuple_at_source_observation.is_none()),
        "rejected inference owner must not publish exact lookup authority");
}
