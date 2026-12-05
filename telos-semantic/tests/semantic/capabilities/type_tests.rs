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
    Self.checkNone(_ x: Any) -> Bool { x is None }
    Self.checkNoneUnion(_ x: Any) -> Bool { x is (None | Int) }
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
        "checkNone",
        "checkNoneUnion",
        "checkMixedNominalApplied",
        "checkMixedStructuralSurface",
    ] {
        let analysis = f.callable("Probe", method, DispatchSide::Class);
        assert_eq!(analysis.type_tests.len(), 1, "expected 1 type test in {method}");
        let test = analysis.type_tests.values().next().unwrap();
        assert!(
            matches!(
                &test.classification,
                TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Reified { target, .. }) if test.static_target_type() == Some(*target)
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

#[test]
fn runtime_rhs_binding_never_falls_back_to_a_shadowed_type() {
    let f = Fixture::new(
        r#"
class Target {}
class Probe {
    Self.check(_ value: Any, _ Target: Int) -> Bool { value is Target }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::TypeTestInvalidTargetKind, 1);
    assert!(f.callable("Probe", "check", DispatchSide::Class).type_tests.is_empty());
}

#[test]
fn runtime_plain_values_cannot_be_membership_targets() {
    let f = Fixture::new(
        r#"
class Probe {
    Self.plain(_ value: Any, _ target: Int) -> Bool { value is target }
    Self.dynamicTarget(_ value: Any, _ target: Dynamic) -> Bool { value is not target }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::TypeTestInvalidTargetKind, 2);
    for method in ["plain", "dynamicTarget"] {
        assert!(f.callable("Probe", method, DispatchSide::Class).type_tests.is_empty());
    }
}

#[test]
fn runtime_selected_type_patterns_cover_match_if_let_while_let_bounded_coverage_and_non_shadowing() {
    use std::sync::Arc;
    use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
    use telos_semantic::canonical_image::canonical_universe_formal_image;
    use telos_semantic::match_semantics::{ExhaustivenessResult, PatternResolution, PatternSiteKind, PatternUsefulness};
    use telos_semantic::session::SemanticWorkspaceSession;

    let image = canonical_universe_formal_image().expect("canonical Universe image");
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let path = root.path().join("main.telos");
    let source_loc = SourceLocation {
        source_id: SourceId(path.to_string_lossy().into()),
        display_path: path,
    };
    let snap = SemanticWorkspaceSession::from_image(telos_semantic::identity::WorkspaceId::from_raw(1), image.clone())
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: source_loc,
            text: Arc::from(
                r#"
from universe.type import TestOf, Meta

class ProbeOk {
    Self.matchBound(_ value: Int | String, _ target: TestOf<Int>) -> Int {
        match value {
            n is target => n
            _ => 0
        }
    }

    Self.selfShadow(_ value: Int | String, _ target: TestOf<Int>) -> Int {
        match value {
            target is target => target
            _ => 0
        }
    }

    Self.ifAndWhile(_ value: Int | String, _ target: Meta<Int>) -> Int {
        if let n is target = value {
            return n
        }
        while let m is target = value {
            return m
        }
        0
    }

    Self.twoBounded(_ value: Int | String, _ first: TestOf<Int>, _ second: TestOf<Int>) -> Int {
        match value {
            n is first => n
            m is second => m
            _ => 0
        }
    }
}

class ProbeNonExhaustive {
    Self.missingWildcard(_ value: Int | String, _ target: TestOf<Int>) -> Int {
        match value {
            n is target => n
        }
    }
}

class ProbeImpossible {
    Self.disjoint(_ value: String, _ target: TestOf<Int>) -> Int {
        match value {
            n is target => n
            _ => 0
        }
    }
}

class ProbeRedundant {
    Self.covered(_ value: Int | String, _ target: TestOf<Int>) -> Int {
        match value {
            n is Int => n
            m is target => m
            _ => 0
        }
    }
}
"#,
            ),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .unwrap()
        .snapshot;

    fn find_callable<'a>(snapshot: &'a telos_semantic::snapshot::SemanticSnapshot, owner: &str, method: &str) -> &'a telos_semantic::checker::CallableAnalysis {
        snapshot
            .callable_analyses
            .values()
            .find(|a| &*a.callable.declaration_owner().name == owner && a.callable.selector.encode().starts_with(method))
            .unwrap_or_else(|| panic!("missing callable `{owner}.{method}`"))
    }
    fn count_code(snapshot: &telos_semantic::snapshot::SemanticSnapshot, code: DiagnosticCode) -> usize {
        snapshot.all_diagnostics().filter(|d| d.code == code).count()
    }

    for (method, expected_match) in [("matchBound", true), ("selfShadow", true), ("twoBounded", true)] {
        let analysis = find_callable(&snap, "ProbeOk", method);
        assert!(
            analysis.diagnostics.is_empty(),
            "unexpected diagnostics in ProbeOk.{method}: {:#?}",
            analysis.diagnostics
        );
        if expected_match {
            let m = analysis.match_resolutions.values().next().expect("match resolution");
            assert_eq!(m.exhaustiveness, ExhaustivenessResult::Proven);
            assert_eq!(m.arms[0].usefulness, PatternUsefulness::Useful);
            assert_eq!(m.arms[1].usefulness, PatternUsefulness::Useful);
            assert!(matches!(
                &m.arms[0].pattern,
                PatternResolution::TypeTest(pattern)
                    if matches!(pattern.classification, Ok(TypeTestClassification::Runtime(TypeTestRuntimeEvidence::RuntimeCarrier { .. })))
            ));
        }
    }

    let if_and_while = find_callable(&snap, "ProbeOk", "ifAndWhile");
    assert!(
        if_and_while.diagnostics.is_empty(),
        "unexpected diagnostics in ifAndWhile: {:#?}",
        if_and_while.diagnostics
    );
    let sites = if_and_while.pattern_site_resolutions.values().collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().any(|site| site.kind == PatternSiteKind::IfLet));
    assert!(sites.iter().any(|site| site.kind == PatternSiteKind::WhileLet));
    assert!(sites.iter().all(|site| matches!(
        &site.pattern,
        PatternResolution::TypeTest(pattern)
            if matches!(pattern.classification, Ok(TypeTestClassification::Runtime(TypeTestRuntimeEvidence::RuntimeCarrier { .. })))
    )));

    assert_eq!(count_code(&snap, DiagnosticCode::MatchNonExhaustive), 1);
    assert_eq!(count_code(&snap, DiagnosticCode::MatchPatternImpossible), 1);
    assert_eq!(count_code(&snap, DiagnosticCode::MatchArmRedundant), 1);
}
