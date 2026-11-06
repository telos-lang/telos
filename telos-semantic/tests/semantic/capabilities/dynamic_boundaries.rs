//! Dynamic and reflective boundary capability probes.

use crate::semantic::support::Fixture;
use telos_semantic::checker::analysis::AnalysisStatus;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::{DynamicReason, TypeKnowledge};

/// COMPOSED: an unresolved spread call stays dynamic without weakening an independent sibling fact.
#[test]
fn dynamic_spread_preserves_independent_known_fact() {
    let f = Fixture::new(
        r#"
class Receiver {
  target(_ value: Int) -> Int { value }
}

class Probe {
  Self.run(_ receiver: Receiver, values: Dynamic) -> Int {
    let known = 42
    let spread = receiver.target(*values)
    known
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let spread = f.expression(run, "receiver.target(*values)");

    assert_eq!(spread.knowledge, TypeKnowledge::Dynamic(DynamicReason::DynamicRestPack));
    assert_eq!(spread.status, AnalysisStatus::DynamicBoundary(DynamicReason::DynamicRestPack));
    f.assert_binding_established(run, "known", int_ty);
    f.assert_normal_return(
        run,
        crate::semantic::support::known(int_ty)
            .established()
            .origin(telos_semantic::EvidenceOrigin::Syntax),
    );
    f.assert_no_error_diagnostics();
}

/// COMPOSED: reflective dispatch with a dynamic outgoing pack must stay opaque.
#[test]
fn reflective_dynamic_pack_stays_conservative_but_keeps_known_fact() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ target: Object, args: Dynamic) -> Int {
    let known = 42
    let reflected = target.perform(Symbol("add(_,_)"), ***args)
    known
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let reflected = f.expression(run, "target.perform(Symbol(\"add(_,_)\"), ***args)");

    assert!(
        matches!(
            reflected.knowledge,
            TypeKnowledge::Dynamic(DynamicReason::RuntimeReflection | DynamicReason::DynamicRestPack)
        ),
        "reflection must not fabricate a concrete return: {reflected:#?}"
    );
    assert!(matches!(reflected.status, AnalysisStatus::DynamicBoundary(_)));
    f.assert_binding_established(run, "known", int_ty);
    f.assert_no_error_diagnostics();
}

/// LAW: a `Dynamic` result accepts a known value from every kind of body exit.
#[test]
fn dynamic_result_accepts_known_values_from_every_body_form() {
    let f = Fixture::new(
        r#"
class Probe {
  expression -> Dynamic = 1
  tail() -> Dynamic { 1 }
  early() -> Dynamic { return 1 }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

/// LAW: a `Dynamic` data component reads as dynamic, not as its receiver's type.
#[test]
fn dynamic_data_component_read_is_not_the_receiver_type() {
    let f = Fixture::new(
        r#"
data Holder(payload: Dynamic)
impl Holder {
  bare() -> String { payload }
  throughSelf() -> String { self.payload }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

/// LAW: statements control flow cannot reach are published as unreachable, so
/// lowering never demands facts for code the checker did not analyze; a
/// statement reached in any pass is never published as unreachable.
#[test]
fn statements_after_abrupt_exit_are_published_unreachable() {
    let f = Fixture::new(
        r#"
class Probe {
  afterReturn() -> Int {
    return 1
    let dead = 2
  }
  live(_ flag: Bool) -> Int {
    if flag {
      return 1
    }
    let alive = 3
    alive
  }
}
"#,
    );
    let after_return = f.callable("Probe", "afterReturn", DispatchSide::Instance);
    let live = f.callable("Probe", "live", DispatchSide::Instance);
    let texts = |analysis: &telos_semantic::checker::CallableAnalysis| {
        analysis
            .unreachable_statements
            .iter()
            .map(|range| f.source[range.start..range.end].to_string())
            .collect::<Vec<_>>()
    };

    assert_eq!(texts(after_return), vec!["let dead = 2".to_string()]);
    assert!(texts(live).is_empty(), "reachable statements must not be published unreachable: {:?}", texts(live));
    f.assert_no_error_diagnostics();
}
