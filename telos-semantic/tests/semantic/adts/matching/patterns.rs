use std::sync::Arc;

use super::super::support::analyze_adt;
use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::analyze_single_module;
use telos_semantic::match_semantics::PatternResolution;

fn test_module() -> ModuleId {
    ModuleId::resolved(ResolvedProjectId::from_raw(42), ModulePath::root())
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
