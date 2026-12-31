//! C8 branch-local existential escape and exact-case reconstruction laws.

use crate::semantic::support::Fixture;
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::case_instantiation::CaseInstantiation;
use telos_semantic::types::rigid::RigidArena;
use telos_semantic::types::store::TypeData;

fn direct_escape_source(branch: &str, return_type: &str) -> String {
    format!(
        r#"
data Expr<T> {{
  Pack<U>(_ value: U) -> Expr<U> where U <: Object
}}

class Eval {{
  Self.eval<T>(_ value: Expr<T>) -> {return_type} {{
    match value {{
      Expr::Pack(x) => {branch}
    }}
  }}
}}
"#
    )
}

#[test]
fn direct_branch_result_rejects_local_existential_escape() {
    let fixture = Fixture::new(&direct_escape_source("x", "Int"));
    fixture.assert_diagnostic(DiagnosticCode::ExistentialEscape, 1);
}

#[test]
fn structural_wrapper_cannot_hide_local_existential_escape() {
    let fixture = Fixture::new(&direct_escape_source("[x]", "Int"));
    fixture.assert_diagnostic(DiagnosticCode::ExistentialEscape, 1);
}

#[test]
fn outer_assignment_rejects_local_existential_value() {
    let fixture = Fixture::new(
        r#"
data Expr<T> {
  Pack<U>(_ value: U) -> Expr<U> where U <: Object
}

class Eval {
  Self.eval<T>(_ value: Expr<T>) -> Unit {
    let mut out: Int = 0
    match value {
      Expr::Pack(x) => out = x
    }
  }
}
"#,
    );
    fixture.assert_diagnostic(DiagnosticCode::ExistentialEscape, 1);
}

#[test]
fn incompatible_call_argument_rejects_local_existential_value() {
    let fixture = Fixture::new(
        r#"
data Expr<T> {
  Pack<U>(_ value: U) -> Expr<U> where U <: Object
}

class Sink {
  Self.consume(_ value: Int) -> Int { value }
}

class Eval {
  Self.eval<T>(_ value: Expr<T>) -> Int {
    match value {
      Expr::Pack(x) => Sink.consume(x)
    }
  }
}
"#,
    );
    fixture.assert_diagnostic(DiagnosticCode::ExistentialEscape, 1);
}

#[test]
fn rigid_free_expected_supertype_allows_sound_widening() {
    let fixture = Fixture::new(&direct_escape_source("x", "Object"));
    fixture.assert_no_diagnostic(DiagnosticCode::ExistentialEscape);
}

#[test]
fn closure_capture_cannot_package_local_existential() {
    let fixture = Fixture::new(
        r#"
data Expr<T> {
  Pack<U>(_ value: U) -> Expr<U> where U <: Object
}

class Eval {
  Self.eval<T>(_ value: Expr<T>) -> () -> Int {
    match value {
      Expr::Pack(x) => || { x; 0 }
    }
  }
}
"#,
    );
    fixture.assert_diagnostic(DiagnosticCode::ExistentialEscape, 1);
}

#[test]
fn exact_case_elimination_reopens_hidden_locals_without_changing_canonical_case() {
    let fixture = Fixture::new(
        r#"
data Expr<T> {
  Pack<U>(_ value: U) -> Expr<U> where U <: Value
}

class Eval {
  Self.eval() -> Int {
    let value = Expr::Pack(1)
    match value {
      Expr::Pack(_) => 0
    }
  }
}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let eval = fixture.callable("Eval", "eval", DispatchSide::Class);
    let value = fixture.expression(eval, "Expr::Pack(1)");
    let exact_case = value.knowledge.ty().unwrap_or_else(|| {
        panic!(
            "constructor exact case missing: {:#?}; diagnostics: {:#?}",
            value.knowledge, fixture.analysis.snapshot.diagnostics
        )
    });
    assert!(matches!(fixture.analysis.snapshot.store.get(exact_case), TypeData::ExactCase { .. }));
    let value_binding = fixture.binding(eval, "value");
    let contract_ty = value_binding.contract.as_ref().expect("value binding contract").ty;
    assert!(
        matches!(fixture.analysis.snapshot.store.get(contract_ty), TypeData::Applied { .. }),
        "unannotated binding contract must widen fresh Expr::Pack(1) to Expr<Int>: {value_binding:#?}"
    );

    let resolution = eval.match_resolutions.values().next().expect("exact-case match resolution");
    let candidate = match &resolution.arms[0].pattern {
        telos_semantic::match_semantics::PatternResolution::Variant(pattern) => pattern.candidates.first().unwrap_or_else(|| {
            let info = fixture.analysis.snapshot.enum_semantics.enum_info(&fixture.decl("Expr")).expect("Expr enum");
            panic!("Pack candidate missing: {pattern:#?}; variants: {:#?}", info.variants)
        }),
        other => panic!("expected exact-case variant pattern, got {other:?}"),
    };
    let opened = candidate
        .case_instantiation
        .as_ref()
        .expect("exact-case elimination must open constructor locals");
    assert_eq!(opened.local_rigids.len(), 1);

    let variant_id = telos_semantic::identity::VariantId::new(
        fixture.decl("Expr"),
        Selector::method("Pack", [SelectorSlot::Positional]).expect("Pack selector"),
    );
    let variant = fixture.analysis.snapshot.enum_semantics.variant_info(&variant_id).expect("Pack variant");
    let mut arena = RigidArena::new();
    let first = CaseInstantiation::open(fixture.analysis.snapshot.store.as_ref(), &mut arena, variant, None);
    let second = CaseInstantiation::open(fixture.analysis.snapshot.store.as_ref(), &mut arena, variant, None);
    assert_eq!(first.local_rigids.len(), 1);
    assert_ne!(first.scope, second.scope);
    assert!(matches!(fixture.analysis.snapshot.store.get(exact_case), TypeData::ExactCase { .. }));
}

#[test]
fn value_stratum_cannot_satisfy_object_bounded_case_constructor() {
    let fixture = Fixture::new(
        r#"
data Expr<T> {
  Pack<U>(_ value: U) -> Expr<U> where U <: Object
}
class Eval {
  Self.eval() -> Unit {
    let value = Expr::Pack(1)
  }
}
"#,
    );
    fixture.assert_diagnostic(DiagnosticCode::GenericConstraintUnsatisfied, 1);
}
