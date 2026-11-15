//! Phase 3 semantic classification tests for ground and mixed runtime type tests.

use crate::semantic::support::Fixture;
use telos_semantic::checker::type_test::{TypeTestClassification, TypeTestRuntimeEvidence};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;

#[test]
fn ground_applied_structural_pack_unit_and_mixed_unions_route_to_reified() {
    let f = Fixture::new(
        r#"
from universe.pack import Pack

class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}

protocol HasBalance {
    balance -> Int
    ...
}

class Probe {
    Self.checkApplied(_ x: Any) -> Bool { x is Box<Int> }
    Self.checkTuple(_ x: Any) -> Bool { x is (Int, String) }
    Self.checkRecord(_ x: Any) -> Bool { x is { name: String, count: Int } }
    Self.checkCallable(_ x: Any) -> Bool { x is (Int) -> String }
    Self.checkPack(_ x: Any) -> Bool { x is Pack<Int, String> }
    Self.checkUnit(_ x: Any) -> Bool { x is Unit }
    Self.checkMixedNominalApplied(_ x: Any) -> Bool { x is (Int | Box<Int>) }
    Self.checkMixedStructuralSurface(_ x: Any) -> Bool { x is ((Int, String) | HasBalance) }
}
"#,
    );
    f.assert_no_error_diagnostics();

    for method in [
        "checkApplied",
        "checkTuple",
        "checkRecord",
        "checkCallable",
        "checkPack",
        "checkUnit",
        "checkMixedNominalApplied",
        "checkMixedStructuralSurface",
    ] {
        let analysis = f.callable("Probe", method, DispatchSide::Class);
        assert_eq!(analysis.type_tests.len(), 1, "expected 1 type test in {method}");
        let test = analysis.type_tests.values().next().unwrap();
        assert!(
            matches!(
                &test.classification,
                TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Reified { target, .. }) if *target == test.target_type
            ),
            "expected Reified runtime evidence in {method}, got {:?}",
            test.classification
        );
    }
}

#[test]
fn non_ground_and_untestable_targets_report_exact_unavailable_diagnostics() {
    let missing_witness = Fixture::new(
        r#"
class Probe {
    Self.badSurface<T>(_ x: Any) -> Bool {
        x is protocol { get -> T }
    }
}
"#,
    );
    missing_witness.assert_diagnostic(DiagnosticCode::TypeTestMissingTypeWitness, 1);

    let erased_spec = Fixture::new(
        r#"
class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}
class Probe {
    Self.badApplied(_ x: Any) -> Bool {
        x is Box<Self>
    }
}
"#,
    );
    erased_spec.assert_diagnostic(DiagnosticCode::TypeTestErasedSpecialization, 1);

    let structural = Fixture::new(
        r#"
class Probe {
    Self.badTuple(_ x: Any) -> Bool {
        x is (Self, Int)
    }
}
"#,
    );
    structural.assert_diagnostic(DiagnosticCode::TypeTestStructuralTestUnavailable, 1);

    let other_trait = Fixture::new(
        r#"
trait BoxLike<T> {
    get -> T
}
class Probe {
    Self.badExistential(_ x: Any) -> Bool {
        x is any BoxLike<Int>
    }
}
"#,
    );
    other_trait.assert_diagnostic(DiagnosticCode::TypeTestRuntimeTestUnavailable, 1);
}
