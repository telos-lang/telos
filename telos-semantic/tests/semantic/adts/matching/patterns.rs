use std::sync::Arc;

use super::super::support::analyze_adt;
use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::analyze_single_module;
use telos_semantic::match_semantics::PatternResolution;

fn test_module() -> ModuleId {
    ModuleId::resolved(ResolvedProjectId::from_raw(42), ModulePath::root())
}

#[test]
fn type_pattern_runtime_membership_binds_narrowed_target_type() {
    use telos_semantic::checker::type_test::TypeTestClassification;
    let case = analyze_adt("class Test { run(_ value: Any) -> Int { match value { n is Int => n _ => 0 } } }\n");
    case.assert_no_diagnostics();
    let handle = case.only_match();
    let arm = handle.arm(0);
    let PatternResolution::TypeTest(pattern) = &arm.resolution().pattern else {
        panic!("expected checked type pattern: {:#?}", arm.resolution().pattern);
    };
    assert!(matches!(pattern.classification, Ok(TypeTestClassification::Runtime(_))));
    arm.assert_binding_type("n", case.declaration("Int").form);
    handle.assert_exhaustive();
}

#[test]
fn type_pattern_proven_true_is_irrefutable_for_coverage() {
    use telos_semantic::checker::type_test::TypeTestClassification;
    use telos_semantic::diagnostic::DiagnosticCode;
    let case = analyze_adt("class Test { run(_ value: Int) -> Int { match value { n is Int => n } } }\n");
    let diagnostics: Vec<_> = case.diagnostics().collect();
    assert_eq!(diagnostics.len(), 1, "unexpected diagnostics: {:?}", diagnostics);
    assert_eq!(diagnostics[0].code, DiagnosticCode::PatternTypeTestAlwaysTrue);
    assert_eq!(diagnostics[0].severity, telos_semantic::diagnostic::DiagnosticSeverity::Warning);
    let handle = case.only_match();
    let arm = handle.arm(0);
    let PatternResolution::TypeTest(pattern) = &arm.resolution().pattern else {
        panic!("expected checked type pattern");
    };
    assert!(matches!(pattern.classification, Ok(TypeTestClassification::ProvenTrue)));
    arm.assert_binding_type("n", case.declaration("Int").form);
    handle.assert_exhaustive();
}

#[test]
fn type_pattern_proven_false_is_impossible_for_coverage() {
    use telos_semantic::checker::type_test::TypeTestClassification;
    let case = analyze_adt("class Test { run(_ value: String) -> Int { match value { n is Int => n _ => 0 } } }\n");
    let handle = case.only_match();
    let arm = handle.arm(0);
    let PatternResolution::TypeTest(pattern) = &arm.resolution().pattern else {
        panic!("expected checked type pattern");
    };
    assert!(matches!(pattern.classification, Ok(TypeTestClassification::ProvenFalse)));
    arm.assert_usefulness(telos_semantic::match_semantics::PatternUsefulness::Impossible);
    handle.assert_exhaustive();
}

#[test]
fn type_patterns_cover_closed_union_domain_without_wildcard() {
    let case = analyze_adt("class Test { run(_ value: Int | String) -> Int { match value { n is Int => 1 s is String => 2 } } }\n");
    case.assert_no_diagnostics();
    let handle = case.only_match();
    assert_eq!(handle.resolution().arms.len(), 2);
    handle.assert_exhaustive();
    for index in 0..2 {
        handle.arm(index).assert_usefulness(telos_semantic::match_semantics::PatternUsefulness::Useful);
    }
}

#[test]
fn type_pattern_blocked_membership_is_not_refutation() {
    use telos_semantic::match_semantics::PatternUsefulness;
    use telos_semantic::types::evidence::TypeKnowledge;
    let case = analyze_adt(
        "class Test { run(_ value: Any) -> Int { match value { n is MissingType => 1 _ => 0 } } }
",
    );
    assert!(case.diagnostics().next().is_some());
    let handle = case.only_match();
    let arm = handle.arm(0);
    let PatternResolution::TypeTest(pattern) = &arm.resolution().pattern else {
        panic!("expected blocked type pattern");
    };
    assert!(pattern.classification.is_err());
    assert!(matches!(pattern.narrowed_subject, TypeKnowledge::Unknown(_)));
    assert_ne!(arm.resolution().usefulness, PatternUsefulness::Impossible);
}

#[test]
fn type_pattern_open_domain_is_not_exhausted_by_unrelated_nominal_targets() {
    use telos_semantic::diagnostic::DiagnosticCode;
    let case = analyze_adt(
        "class Test { run(_ value: Any) -> Int { match value { n is Int => 1 s is String => 2 } } }
",
    );
    assert!(case.diagnostics().any(|diagnostic| diagnostic.code == DiagnosticCode::MatchNonExhaustive));
}

#[test]
fn type_pattern_missing_union_member_has_a_nonempty_witness() {
    use telos_semantic::match_semantics::{CoverageWitness, ExhaustivenessResult};
    let case = analyze_adt("class Test { run(_ value: Int | String) -> Int { match value { n is Int => 1 } } }");
    let handle = case.only_match();
    let ExhaustivenessResult::Missing(witnesses) = &handle.resolution().exhaustiveness else {
        panic!("expected an uncovered union member");
    };
    assert_eq!(witnesses.as_ref(), &[CoverageWitness::Opaque(case.declaration("String").form)]);
}

#[test]
fn type_pattern_prior_total_membership_makes_later_pattern_redundant() {
    use telos_semantic::match_semantics::PatternUsefulness;
    let case = analyze_adt(
        "class Test { run(_ value: Any) -> Int { match value { n is Any => 1 s is Int => 2 } } }
",
    );
    let handle = case.only_match();
    handle.assert_exhaustive();
    handle.arm(1).assert_usefulness(PatternUsefulness::Redundant);
}

#[test]
fn type_pattern_duplicate_binding_is_rejected_in_the_same_alternative() {
    use telos_semantic::diagnostic::DiagnosticCode;
    for pattern in ["(x, x is Int)", "(x is Int, x is Int)", "(x is Int, x)"] {
        let source = format!("class Test {{ run(_ value: (Any, Any)) -> Int {{ match value {{ {pattern} => 1 _ => 0 }} }} }}");
        let case = analyze_adt(&source);
        assert_eq!(
            case.diagnostics()
                .filter(|diagnostic| diagnostic.code == DiagnosticCode::MatchPatternDuplicateBinding)
                .count(),
            1,
            "{pattern}",
        );
    }
}

#[test]
fn type_pattern_or_alternatives_join_shared_binding_and_cover_union() {
    let case = analyze_adt("class Test { run(_ value: Int | String) -> Int | String { match value { n is Int | n is String => n } } }");
    case.assert_no_diagnostics();
    let handle = case.only_match();
    handle.assert_exhaustive();
    let arm = handle.arm(0);
    arm.assert_unique_binding_ids();
    arm.assert_binding_union_members("n", &[case.declaration("Int").form, case.declaration("String").form]);
}

#[test]
fn type_pattern_union_target_is_redundant_when_earlier_rows_cover_every_member() {
    use telos_semantic::match_semantics::PatternUsefulness;
    let case = analyze_adt("class Test { run(_ value: Any) -> Int { match value { i is Int => 1 s is String => 2 n is (Int | String) => 3 _ => 0 } } }");
    let handle = case.only_match();
    handle.arm(2).assert_usefulness(PatternUsefulness::Redundant);
    handle.assert_exhaustive();
}

#[test]
fn type_pattern_nested_union_members_cover_tuple_column() {
    let case = analyze_adt(
        r#"
class Test {
    run(_ value: (Int | String, Int)) -> Int {
        match value {
            (n is Int, _) => 1
            (s is String, _) => 2
        }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    case.only_match().assert_exhaustive();
}

#[test]
fn resolve_exact_and_labeled_variant_patterns() {
    let source = r#"
data Result<T, E> {
    Ok(_ value: T) -> Result<T, E>
    Error(_ code: Int, reason: E) -> Result<T, E>
}

class Test {
    check(_ res: Result<Int, String>) -> Dynamic {
        match res {
            Result::Ok(x) => x
            Result::Error(_, reason: msg) => 0
        }
    }
}
"#;
    let module = test_module();
    let parsed = telos_ast::parse_source(source, 0).expect("should parse cleanly");
    let analysis = analyze_single_module(module, Arc::from(source), Arc::new(parsed)).expect("semantic test analysis should succeed");

    assert!(analysis.snapshot.diagnostics.values().all(|d| d.is_empty()), "no semantic errors");
}

#[test]
fn resolve_family_and_gap_patterns() {
    let source = r#"
data Animal {
    Dog(_ name: String) -> Animal
    Dog(_ name: String, age: Int) -> Animal
    Dog(_ name: String, age: Int, breed: String) -> Animal
    Cat -> Animal
}

class Test {
    check(_ a: Animal) -> Dynamic {
        match a {
            Animal::Dog(name, ..., breed: b) => 1
            Animal::Dog* => 2
            Animal::Cat => 3
        }
    }
}
"#;
    let module = test_module();
    let parsed = telos_ast::parse_source(source, 0).expect("should parse cleanly");
    let analysis = analyze_single_module(module, Arc::from(source), Arc::new(parsed)).expect("semantic test analysis should succeed");
    assert!(analysis.snapshot.diagnostics.values().all(|d| d.is_empty()), "no semantic errors");
}

#[test]
fn match_pat_01_wildcard_payload_publishes_no_binding() {
    let case = analyze_adt(
        "data Option<T> { Some(_ value: T) -> Option<T> None -> Option<T> }\nclass Test { run(_ value: Option<Int>) -> Dynamic { match value { Option::Some(_) => 1 _ => 0 } } }\n",
    );
    assert!(case.only_match().arm(0).resolution().bindings.is_empty());
}

#[test]
fn match_pat_02_nested_adt_resolution_is_recursive() {
    let case = analyze_adt(
        "data Result<T, E> { Ok(_ value: T) -> Result<T, E> Error(_ value: E) -> Result<T, E> }\ndata Option<T> { Some(_ value: T) -> Option<T> None -> Option<T> }\nclass Test { run(_ value: Option<Result<Int, String>>) -> Dynamic { match value { Some(Ok(x)) => x _ => 0 } } }\n",
    );
    let handle = case.only_match();
    let arm = handle.arm(0);
    let telos_semantic::match_semantics::PatternResolution::Variant(parent) = &arm.resolution().pattern else {
        panic!("expected outer variant pattern");
    };
    assert!(matches!(
        parent.candidates[0].fields[0].child.as_ref(),
        telos_semantic::match_semantics::PatternResolution::Variant(_)
    ));
}

#[test]
fn match_pat_03_tuple_pattern_is_published_as_recursive_product() {
    let case = analyze_adt(
        "data Color { Red Green }\nclass Test { run(_ value: (Color, Color)) -> Dynamic { match value { (Color::Red, Color::Green) => 1 _ => 0 } } }\n",
    );
    let handle = case.only_match();
    assert!(matches!(
        handle.arm(0).resolution().pattern,
        telos_semantic::match_semantics::PatternResolution::Tuple(_)
    ));
}

#[test]
fn match_pat_04_adt_payload_tuple_keeps_child_pattern() {
    let case = analyze_adt(
        "data Pair { Pair(_ values: (Int, String)) }\nclass Test { run(_ value: Pair) -> Dynamic { match value { Pair::Pair((x, y)) => x _ => 0 } } }\n",
    );
    let handle = case.only_match();
    assert_eq!(handle.arm(0).resolution().bindings.len(), 2);
}

#[test]
fn match_pat_05_nested_or_pattern_remains_one_resolved_or_node() {
    let case = analyze_adt(
        "data Result { Ok(_ value: Int) Cached(_ value: Int) Error }\ndata Option<T> { Some(_ value: T) -> Option<T> None -> Option<T> }\nclass Test { run(_ value: Option<Result>) -> Dynamic { match value { Some(Ok(x) | Cached(x)) => x _ => 0 } } }\n",
    );
    let handle = case.only_match();
    let arm = handle.arm(0);
    let telos_semantic::match_semantics::PatternResolution::Variant(parent) = &arm.resolution().pattern else {
        panic!("expected outer variant pattern");
    };
    assert!(matches!(
        parent.candidates[0].fields[0].child.as_ref(),
        telos_semantic::match_semantics::PatternResolution::Or(_)
    ));
}

#[test]
fn match_pat_06_family_pattern_joins_candidate_specific_field_projections() {
    let case = analyze_adt(
        "data Animal { Dog(_ name: String) Dog(_ name: String, age: Int) }\nclass Test { run(_ value: Animal) -> Dynamic { match value { Dog(name, ...) => name _ => \"unknown\" } } }\n",
    );
    let handle = case.only_match();
    let arm = handle.arm(0);
    let pattern = &arm.resolution().pattern;
    assert!(matches!(pattern, telos_semantic::match_semantics::PatternResolution::Variant(_)));
}

#[test]
fn match_pat_08_r1_t03_selector_gap_suffix_position() {
    use telos_semantic::match_semantics::PatternResolution;
    let case = analyze_adt(
        r#"
data Left { A }
data Middle { M }
data Right { B Other }

data E {
    V(_ first: Left, _ middle: Middle, last: Right)
}

class Test {
    run(_ value: E) -> Dynamic {
        match value {
            E::V(Left::A, ..., last: Right::B) => 1
            E::V(Left::A, ..., last: Right::Other) => 2
            _ => 3
        }
    }
}
"#,
    );
    let handle = case.only_match();
    let arm0 = handle.arm(0);
    let PatternResolution::Variant(pat0) = &arm0.resolution().pattern else {
        panic!("expected variant pattern")
    };
    let cand0 = pat0.candidates.first().expect("cand0");
    // Check that field identities correspond to index 0 and index 2
    assert_eq!(cand0.fields.len(), 2);
    assert_eq!(cand0.fields[0].field.index, 0);
    assert_eq!(cand0.fields[1].field.index, 2);

    arm0.assert_usefulness(telos_semantic::match_semantics::PatternUsefulness::Useful);
    handle.arm(1).assert_usefulness(telos_semantic::match_semantics::PatternUsefulness::Useful);
    handle.arm(2).assert_usefulness(telos_semantic::match_semantics::PatternUsefulness::Redundant);
}

#[test]
fn match_pat_09_r1_t04_candidate_specific_family_layouts() {
    let case = analyze_adt(
        r#"
data Animal {
    Dog(_ name: String)
    Dog(_ name: String, _ breed: String, age: Int)
}

class Test {
    run(_ value: Animal) -> Dynamic {
        match value {
            Dog(name, ...) => name
            _ => "unknown"
        }
    }
}
"#,
    );
    let handle = case.only_match();
    let arm0 = handle.arm(0);
    let PatternResolution::Variant(pat0) = &arm0.resolution().pattern else {
        panic!("expected variant pattern")
    };
    assert_eq!(pat0.candidates.len(), 2, "family pattern should resolve 2 candidates");
    arm0.assert_usefulness(telos_semantic::match_semantics::PatternUsefulness::Useful);
    handle.arm(1).assert_usefulness(telos_semantic::match_semantics::PatternUsefulness::Redundant);
}

#[test]
fn review_c4_01_record_pattern_is_not_silently_converted_to_wildcard() {
    let case = analyze_adt("class Test { run(_ value: Object) -> Dynamic { match value { {name: value} => value _ => 0 } } }\n");
    assert!(!matches!(
        case.only_match().arm(0).resolution().pattern,
        telos_semantic::match_semantics::PatternResolution::Wildcard
    ));
}

#[test]
fn review_c4_02_map_pattern_is_not_silently_converted_to_wildcard() {
    let case = analyze_adt("class Test { run(_ value: Object) -> Dynamic { match value { {#name: value} => value _ => 0 } } }\n");
    assert!(!matches!(
        case.only_match().arm(0).resolution().pattern,
        telos_semantic::match_semantics::PatternResolution::Wildcard
    ));
}

#[test]
fn review_c4_03_unsupported_record_does_not_make_match_exhaustive() {
    let case = analyze_adt("class Test { run(_ value: Object) -> Dynamic { match value { {name: value} => value } } }\n");
    case.only_match().assert_not_exhaustive();
}

#[test]
fn review_c4_04_unsupported_map_does_not_make_later_arm_redundant() {
    let case = analyze_adt("class Test { run(_ value: Object) -> Dynamic { match value { {#name: value} => value _ => 0 } } }\n");
    assert_ne!(
        case.only_match().arm(1).resolution().usefulness,
        telos_semantic::match_semantics::PatternUsefulness::Redundant
    );
}

#[test]
fn review_c4_05_resolver_has_no_catch_all_wildcard_fallback() {
    let case = analyze_adt("class Test { run(_ value: Object) -> Dynamic { match value { {name: value} => value _ => 0 } } }\n");
    assert!(!matches!(
        case.only_match().arm(0).resolution().pattern,
        telos_semantic::match_semantics::PatternResolution::Wildcard
    ));
}

#[test]
fn slot_only_variant_patterns_project_only_visible_fields() {
    use telos_common::selector::{Selector, SelectorSlot};
    let case = analyze_adt(
        r#"
data Secret {
    Item(_ value: Int, _ _secret: Int)
}
class Test {
    run(_ value: Secret) -> Int {
        match value { Secret::Item(x) => x }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    let arm = handle.arm(0);
    let PatternResolution::Variant(pattern) = &arm.resolution().pattern else {
        panic!("variant pattern");
    };
    assert_eq!(pattern.candidates.len(), 1);
    let candidate = &pattern.candidates[0];
    assert_eq!(
        candidate.variant.selector,
        Selector::method("Item", vec![SelectorSlot::Positional, SelectorSlot::Positional]).unwrap()
    );
    assert_eq!(candidate.fields.len(), 1);
    assert_eq!(candidate.fields[0].field.index, 0);
    assert_eq!(arm.resolution().bindings.len(), 1);
}

#[test]
fn slot_only_variant_patterns_reject_hidden_binding() {
    use telos_semantic::diagnostic::DiagnosticCode;
    let case = analyze_adt(
        r#"
data Secret { Item(_ value: Int, _secret: Int) }
class Test {
    run(_ value: Secret) -> Int {
        match value { Secret::Item(x, secret: hidden) => hidden _ => 0 }
    }
}
"#,
    );
    assert!(case.diagnostics().any(|diagnostic| matches!(
        diagnostic.code,
        DiagnosticCode::MatchPatternArityMismatch | DiagnosticCode::MatchPatternFieldMismatch | DiagnosticCode::MatchPatternUnresolved
    )));
}

#[test]
fn projected_overloads_keep_distinct_constructor_identities() {
    let case = analyze_adt(
        r#"
data Event {
    Created(_ id: Int, _secret: String)
    Created(_ id: Int, _timestamp: Int)
}
class Test {
    run(_ value: Event) -> Int {
        match value { Event::Created(id) => id }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    let arm = handle.arm(0);
    let PatternResolution::Variant(pattern) = &arm.resolution().pattern else {
        panic!("variant pattern");
    };
    assert_eq!(pattern.candidates.len(), 2);
    assert_ne!(pattern.candidates[0].variant, pattern.candidates[1].variant);
    assert!(
        pattern
            .candidates
            .iter()
            .all(|candidate| candidate.fields.len() == 1 && candidate.fields[0].field.index == 0)
    );
    assert_eq!(arm.resolution().bindings.len(), 1);
}

#[test]
fn variant_projection_requires_declared_label_lane() {
    for pattern in ["Item(x)", "Item(value: x)"] {
        let case = analyze_adt(&format!(
            r#"
data Secret {{ Item(label value: Int, _secret: Int) }}
class Test {{
    run(_ value: Secret) -> Int {{
        match value {{ Secret::{pattern} => x _ => 0 }}
    }}
}}
"#
        ));
        assert!(case.diagnostics().any(|diagnostic| matches!(
            diagnostic.code,
            telos_semantic::diagnostic::DiagnosticCode::MatchPatternFieldMismatch | telos_semantic::diagnostic::DiagnosticCode::MatchPatternUnresolved
        )));
    }
}

#[test]
fn all_hidden_variant_constructor_has_empty_projection() {
    let case = analyze_adt(
        r#"
data Secret {
    Item(_ _secret: Int)
    Empty
}
class Test {
    run(_ value: Secret) -> Int {
        match value { Secret::Item() => 1 Secret::Empty => 0 }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    let arm = handle.arm(0);
    let PatternResolution::Variant(pattern) = &arm.resolution().pattern else {
        panic!("variant pattern");
    };
    assert_eq!(pattern.candidates.len(), 1);
    assert_eq!(pattern.candidates[0].variant.selector.parameter_count(), 1);
    assert!(pattern.candidates[0].fields.is_empty());
}

#[test]
fn exact_case_slot_reads_retain_canonical_field_identity() {
    use telos_semantic::checker::associated::AssociatedResolutionKind;
    let case = analyze_adt(
        r#"
data Secret {
    Item(_ value: Int, _secret: Int)
}
impl Secret::Item(_, secret: _) {
    reveal -> Int = _secret
    visible -> Int = _value
}
"#,
    );
    case.assert_no_diagnostics();
    let reads = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|analysis| analysis.associated_resolutions.values())
        .filter_map(|resolution| match &resolution.kind {
            AssociatedResolutionKind::VariantSlotRead { field, .. } => Some(field),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(reads.len(), 2);
    assert_eq!(reads[0].variant, reads[1].variant);
    assert_ne!(reads[0].index, reads[1].index);
}

#[test]
fn sibling_variant_cannot_read_another_cases_slot() {
    let case = analyze_adt(
        r#"
data Secret {
    Item(_secret: Int)
    Empty
}
impl Secret::Empty {
    reveal -> Int = _secret
}
"#,
    );
    assert!(
        case.diagnostics()
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::FieldNotDeclared)
    );
}

#[test]
fn unconditional_exact_case_calls_do_not_request_detached_conditional_methods() {
    let case = analyze_adt(
        r#"
data Secret {
    Item(_ value: Int, _secret: Int)
}
impl Secret::Item(_, secret: _) {
    reveal -> Int = _secret
}
class Test {
    run() -> Int {
        let item: Secret::Item(_, secret: _) = Secret::Item(7, secret: 1000)
        item.reveal
    }
    inline() -> Int {
        Secret::Item(7, secret: 1000).reveal
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let calls = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|analysis| analysis.expressions.values())
        .filter(|expression| {
            expression.callable.as_ref().is_some_and(|callable| {
                matches!(&callable.owner, telos_semantic::identity::CallableOwnerId::Variant(_)) && callable.selector.encode() == "reveal"
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 2);
    assert!(
        calls
            .iter()
            .all(|call| call.conditional_dispatch.is_none() && call.conditional_capability.is_none())
    );
}

#[test]
fn unannotated_variant_binding_widens_and_hides_exact_case_only_members() {
    let case = analyze_adt(
        r#"
data Secret {
    Item(_ value: Int, _secret: Int)
    Empty
}
impl Secret::Item(_, secret: _) {
    reveal -> Int = _secret
}
class Test {
    run() -> Int {
        let item = Secret::Item(7, secret: 1000)
        item.reveal
    }
}
"#,
    );
    let item_binding = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|a| a.bindings.values())
        .find(|b| b.name == "item")
        .expect("item binding");
    let store = case.analysis.snapshot.store.as_ref();
    assert_eq!(store.format_type(item_binding.contract.as_ref().expect("contract").ty), "Secret");
    assert_eq!(store.format_type(item_binding.current.ty().expect("current")), "Secret");
    let calls_variant_reveal = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|analysis| analysis.expressions.values())
        .any(|expression| {
            expression.callable.as_ref().is_some_and(|callable| {
                matches!(&callable.owner, telos_semantic::identity::CallableOwnerId::Variant(_)) && callable.selector.encode() == "reveal"
            })
        });
    assert!(
        !calls_variant_reveal,
        "unannotated binding widened to Secret must not dispatch directly to Secret::Item::reveal"
    );
}

#[test]
fn contextual_nominal_product_patterns_keep_component_identity_and_coverage() {
    use telos_semantic::match_semantics::PatternResolution;
    let case = analyze_adt(
        r#"
data Pair<T>(_ first: T, second: Int, _secret: String)
class Test {
    run(_ value: Pair<Char>) -> Int {
        match value {
            ('x', second: n) => n
            (_, second: n) => n
        }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    handle.assert_exhaustive();
    let arm = handle.arm(0);
    let PatternResolution::Product(product) = &arm.resolution().pattern else {
        panic!("nominal product must retain its own pattern identity");
    };
    assert_eq!(product.owner.name.as_ref(), "Pair");
    assert_eq!(product.fields.len(), 2);
    assert_eq!(product.fields[0].component.index, 0);
    assert_eq!(product.fields[1].component.index, 1);
    assert_eq!(
        case.analysis.snapshot.store.nominal_origin_declaration(product.fields[0].ty),
        Some(&telos_semantic::core_surface::CoreDeclarationIds::default().char_)
    );
    assert_eq!(product.fields[1].ty, case.declaration("Int").form);
    assert!(product.blocked.is_none());
}

#[test]
fn contextual_nominal_record_pattern_preserves_noncontiguous_component_identity() {
    use telos_semantic::match_semantics::PatternResolution;
    let case = analyze_adt(
        r#"
data Account { _credential: String, id: Int, name: String }
class Test {
    run(_ value: Account) -> Int {
        match value { {name, id} => id }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    handle.assert_exhaustive();
    let arm = handle.arm(0);
    let PatternResolution::Product(product) = &arm.resolution().pattern else {
        panic!("nominal record must retain Product resolution");
    };
    assert_eq!(product.fields[0].component.index, 2);
    assert_eq!(product.fields[1].component.index, 1);
}

#[test]
fn nominal_product_pattern_rejects_hidden_coordinate() {
    let case = analyze_adt(
        r#"
data Account { _credential: String, id: Int }
class Test {
    run(_ value: Account) -> Int {
        match value { {credential: secret, id} => id _ => 0 }
    }
}
"#,
    );
    assert!(
        !case
            .diagnostics_for(telos_semantic::diagnostic::DiagnosticCode::MatchPatternFieldMismatch)
            .is_empty()
    );
}

#[test]
fn qualified_nominal_product_and_all_hidden_product_are_distinct_from_cases() {
    use telos_semantic::match_semantics::PatternResolution;
    let case = analyze_adt(
        r#"
data Point(_ x: Int, _ y: Int)
data State(_ _hidden: Int)
class Test {
    read(_ value: Point | State) -> Int {
        match value {
            Point(x, y) => x + y
            State() => 0
        }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    handle.assert_exhaustive();
    let arm = handle.arm(1);
    let PatternResolution::Product(product) = &arm.resolution().pattern else {
        panic!("all-hidden product is not a variant");
    };
    assert!(product.fields.is_empty());
}

#[test]
fn explicit_applied_and_braced_products_retain_exact_targets() {
    let case = analyze_adt(
        r#"
data Pair<T>(_ first: T, second: Int)
data Account { _credential: Int, id: Int }
data Hidden { _secret: Int }
class Test {
    run(_ value: Pair<Int> | Pair<Char> | Account | Hidden) -> Int {
        match value {
            Pair<Int>(x, second: y) => x + y
            Pair<Char>(_, second: n) => n
            Account {id} => id
            Hidden {} => 0
        }
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    handle.assert_exhaustive();
    let a = handle.arm(0);
    let b = handle.arm(1);
    let (PatternResolution::Product(a), PatternResolution::Product(b)) = (&a.resolution().pattern, &b.resolution().pattern) else {
        panic!("distinct Product evidence");
    };
    assert_eq!(a.owner, b.owner);
    assert_ne!(a.ty, b.ty);
    assert_ne!(a.fields[0].ty, b.fields[0].ty);
    let record = handle.arm(2);
    let PatternResolution::Product(record) = &record.resolution().pattern else {
        panic!("record Product");
    };
    assert_eq!(record.fields[0].component.index, 1);
    let hidden = handle.arm(3);
    let PatternResolution::Product(hidden) = &hidden.resolution().pattern else {
        panic!("empty Product");
    };
    assert!(hidden.fields.is_empty());
}

#[test]
fn nominal_product_declaration_requires_irrefutability_and_preserves_binding_types() {
    use telos_semantic::match_semantics::PatternSiteKind;
    let case = analyze_adt(
        r#"
data Point(_ x: Int, _ y: Int, _ _hidden: String)
data Account { _credential: Int, id: Int }
class Test {
    read(_ point: Point, account: Account) -> Int {
        let (x, y) = point
        let Account {id} = account
        let mut Point(a, b) = point
        a = a + b
        x + y + id + a
    }
}
"#,
    );
    case.assert_no_diagnostics();
    let sites = case
        .analysis
        .snapshot
        .executable_analyses()
        .flat_map(|(_, analysis)| analysis.pattern_site_resolutions.values())
        .filter(|site| site.kind == PatternSiteKind::Declaration)
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    assert!(
        sites
            .iter()
            .all(|site| matches!(&site.pattern, PatternResolution::Product(product) if product.blocked.is_none()))
    );
    assert_eq!(sites.iter().map(|site| site.bindings.len()).sum::<usize>(), 5);
    assert!(
        sites
            .iter()
            .flat_map(|site| &site.bindings)
            .all(|binding| binding.knowledge.ty() == Some(case.declaration("Int").form))
    );
}

#[test]
fn nominal_product_declaration_rejects_refutable_target_and_child() {
    let case = analyze_adt(
        r#"
data Pair<T>(_ first: T, _ second: Int)
class Test {
    badTarget(_ value: Pair<Int> | Pair<Char>) -> Int {
        let Pair<Int>(x, y) = value
        0
    }
    badChild(_ value: Pair<Char>) -> Int {
        let ('x', n) = value
        0
    }
}
"#,
    );
    assert_eq!(
        case.diagnostics_for(telos_semantic::diagnostic::DiagnosticCode::DeclarationPatternRefutable)
            .len(),
        2
    );
}

#[test]
fn vector_sequence_pattern_remainder_stages_tuple_construction() {
    let case = analyze_adt(
        r#"
fn headAndTailVec(_ v: Vector<Int, 3>) -> (Int, Vector<Int, 2>) {
  match v {
    [head, *tail] => (head, tail)
  }
}
"#,
    );
    case.assert_no_diagnostics();
    let tuple_count: usize = case
        .analysis
        .snapshot
        .executable_analyses()
        .map(|(_, analysis)| analysis.tuple_constructions.len())
        .sum();
    assert_eq!(tuple_count, 1, "expected checked Tuple construction for (head, tail)");
}

#[test]
fn record_pattern_with_nested_type_tests_on_any_scrutinee() {
    let case = analyze_adt(
        r#"
fn inspect(_ value: Any) -> String {
  match value {
    { a: x is Int, b: is String } => "record"
    _ => "other"
  }
}
"#,
    );
    case.assert_no_diagnostics();
    let handle = case.only_match();
    let arm0 = handle.arm(0);
    let PatternResolution::Record(rec) = &arm0.resolution().pattern else {
        panic!("expected Record pattern, got {:?}", arm0.resolution().pattern);
    };
    assert_eq!(rec.fields.len(), 2);
    for field in rec.fields.iter() {
        let PatternResolution::TypeTest(tt) = field.child.as_ref() else {
            panic!("expected TypeTest for field {:?}, got {:?}", field.key, field.child);
        };
        assert!(
            matches!(tt.classification, Ok(telos_semantic::checker::type_test::TypeTestClassification::Runtime(_))),
            "expected Runtime classification for field {:?}, got {:?}",
            field.key,
            tt.classification
        );
    }
}

#[test]
fn understands_rejects_non_selector_rhs_and_accepts_selector_and_symbol() {
    let bad = analyze_adt(
        r#"
fn bad(_ x: Any) -> Bool {
  x understands 42
}
"#,
    );
    assert!(
        !bad.diagnostics_for(telos_semantic::diagnostic::DiagnosticCode::TypeMismatch).is_empty(),
        "expected TypeMismatch for non-selector RHS of `understands`, got {:?}",
        bad.analysis.snapshot.diagnostics
    );

    let good = analyze_adt(
        r#"
fn good(_ x: Any) -> Bool {
  (x understands #size) and (x understands #write(_))
}
"#,
    );
    good.assert_no_diagnostics();
}

#[test]
fn let_destructuring_labeled_tuple_and_rest_binds_all_lanes() {
    let case = analyze_adt(
        r#"
fn splitLabeled(_ t: (Int, a: Bool, b: String)) -> String {
  let (n, a: flag, b: label) = t
  if flag { label } else { "\(n)" }
}
"#,
    );
    case.assert_no_diagnostics();
}

#[test]
fn stress_thirty_optional_record_fields_polynomial_coverage_and_55_arms() {
    // MC-PROD-04: 30 optional Record fields must stay polynomial (no 2^30 blowup).
    let fields = (0..30).map(|i| format!("f{i}?: Int")).collect::<Vec<_>>().join(", ");
    let arms = (0..55).map(|i| format!("    {i} => {i}")).collect::<Vec<_>>().join("\n");
    let source = format!(
        r#"
fn wideRecord(_ r: {{ {fields} }}) -> Int {{
  match r {{
    {{ f0, f1, ... }} => f0 + f1
    {{ f0, ... }} => f0
    {{ ... }} => 0
  }}
}}

fn manyArms(_ n: Int) -> Int {{
  match n {{
{arms}
    _ => -1
  }}
}}
"#
    );
    let start = std::time::Instant::now();
    let case = analyze_adt(&source);
    case.assert_no_diagnostics();
    assert!(
        start.elapsed().as_secs() < 15,
        "30-optional-field record + 55-arm match took too long: {:?}",
        start.elapsed()
    );
}

#[test]
fn if_let_and_while_let_activate_gadt_branch_proofs() {
    let case = analyze_adt(
        r#"
data Expr<T> {
  IntLit(_ value: Int) -> Expr<Int>
  BoolLit(_ flag: Bool) -> Expr<Bool>
}

fn evalIfLet<T>(_ expr: Expr<T>, _ fallback: T) -> T {
  if let Expr::IntLit(n) = expr {
    return n + 1
  }
  fallback
}

fn evalWhileLet<T>(_ expr: Expr<T>, _ fallback: T) -> T {
  while let Expr::IntLit(n) = expr {
    return n + 1
  }
  fallback
}
"#,
    );
    case.assert_no_diagnostics();
}

#[test]
fn irrefutable_if_let_without_else_returning_does_not_require_trailing_return() {
    let case = analyze_adt(
        r#"
fn alwaysReturns(_ x: Int) -> Int {
  if let n = x {
    return n + 1
  }
}
"#,
    );
    let errors: Vec<_> = case
        .diagnostics()
        .filter(|d| d.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
        .collect();
    assert!(errors.is_empty(), "expected no errors for irrefutable returning if-let, got: {errors:#?}");
}

#[test]
fn nominal_product_witness_omits_slot_only_field_and_ellipsis() {
    let case = analyze_adt(
        r#"
data Account {
  active: Bool
  _passwordHash: String
}

fn check(_ acc: Account) -> Int {
  match acc {
    Account { active: true } => 1
  }
}
"#,
    );
    let diag = case
        .diagnostics()
        .find(|d| d.code == telos_semantic::diagnostic::DiagnosticCode::MatchNonExhaustive)
        .expect("expected non-exhaustive match diagnostic");
    assert!(
        diag.message.contains("Account { active: False }") || diag.message.contains("Account { active: false }"),
        "expected clean projected witness, got: {}",
        diag.message
    );
    assert!(
        !diag.message.contains("_passwordHash") && !diag.message.contains("..."),
        "DATA-DIAG-NO-LEAK violation: {}",
        diag.message
    );
}
