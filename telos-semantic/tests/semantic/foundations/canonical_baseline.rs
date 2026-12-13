#[test]
fn canonical_universe_semantic_baseline_builds() {
    let baseline = telos_semantic::CanonicalUniverseSemanticBaseline::build();
    assert!(!baseline.linked_program().modules.is_empty(), "canonical baseline must retain Universe modules");
}

#[test]
fn canonical_tuple_subscript_route_retains_all_source_callable_arms() {
    use telos_common::selector::SelectorKind;
    use telos_native_meta::UniverseKey;

    let baseline = telos_semantic::CanonicalUniverseSemanticBaseline::build();
    let tuple = telos_semantic::core_surface::universe_declaration(UniverseKey::Tuple);
    let mut rows = baseline
        .callable_signatures()
        .iter_declaration_owner(&tuple)
        .filter(|(callable, _)| callable.selector.kind == SelectorKind::SubscriptGet && callable.selector.slots.len() == 1)
        .map(|(callable, signature)| {
            (
                callable.local.0,
                signature.parameters.first().and_then(|parameter| parameter.declared_type.canonical_type()),
                signature.declared_return.canonical_type(),
                signature.native_id,
            )
        })
        .collect::<Vec<_>>();
    rows.sort_unstable_by_key(|row| row.0);

    assert_eq!(rows.len(), 3, "Tuple [_] must retain primary, Int and Symbol source-callable rows: {rows:?}");
    assert_eq!(rows.iter().map(|row| row.0).collect::<Vec<_>>(), vec![0, 1, 2]);
    assert!(rows[1].3.is_some(), "typed Int arm must retain native identity");
    assert!(rows[2].3.is_some(), "typed Symbol arm must retain native identity");
}
