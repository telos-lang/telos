use std::sync::Arc;
use telos_semantic::checker::AssociatedResolutionKind;
use telos_semantic::types::store::TupleLane;

fn analyze(source: &str) -> Arc<telos_semantic::SemanticSnapshot> {
    let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("tuple_projection_test").unwrap(),
    ]));
    let parsed = telos_ast::parse_source(source, 0).unwrap();
    telos_semantic::workspace::try_analyze_single_module_with_request(
        module, source.into(), Arc::new(parsed), telos_semantic::request::SemanticProductRequest::canonical_compiler_image(),
    ).unwrap().snapshot
}

#[test]
fn stable_tuple_g5_projection() {
    let snapshot = analyze(r#"
class Probe {
    Self.first(_ t: (Int, ready: Bool)) -> Int { t.0 }
    Self.second(_ t: (Int, ready: Bool)) -> Bool { t.1 }
    Self.label(_ t: (Int, *: String, ready: Bool)) -> Bool { t.ready }
}
"#);
    assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
    let mut slots = Vec::new();
    for (_, analysis) in snapshot.executable_analyses() {
        for (id, resolution) in analysis.associated_resolutions.iter() {
            if let AssociatedResolutionKind::TupleProjection { receiver, slot, value_type, .. } = &resolution.kind {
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
        let snapshot = analyze(&format!("class Probe {{\n Self.read(_ t: (Int, *: String, ready: Bool)) -> Any {{ {source} }}\n}}\n"));
        assert!(snapshot.has_errors(), "{source}");
    }
}

#[test]
fn stable_tuple_g5_union_requires_common_coordinate() {
    let common = analyze(r#"
class Probe {
    Self.first(_ t: (Int, Bool) | (String, Bool)) -> Int | String { t.0 }
    Self.ready(_ t: (Int, ready: Bool) | (String, ready: Bool)) -> Bool { t.ready }
}
"#);
    assert!(!common.has_errors(), "{:?}", common.diagnostics);
    let slots: Vec<_> = common.executable_analyses().flat_map(|(_, body)| body.associated_resolutions.iter())
        .filter_map(|(_, row)| match &row.kind {
            AssociatedResolutionKind::TupleProjection { slot, .. } => Some(*slot),
            _ => None,
        }).collect();
    assert_eq!(slots.len(), 2);
    assert!(slots.iter().any(|slot| slot.lane == TupleLane::Positional && slot.index == 0));
    assert!(slots.iter().any(|slot| slot.lane == TupleLane::Labeled && slot.index == 0));
    let reordered = analyze(r#"
class Probe {
    Self.ready(_ t: (ready: Bool, value: Int) | (value: Int, ready: Bool)) -> Bool { t.ready }
}
"#);
    assert!(reordered.has_errors());
    assert!(!reordered.executable_analyses().any(|(_, body)| body.associated_resolutions.iter()
        .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. }))));
}
