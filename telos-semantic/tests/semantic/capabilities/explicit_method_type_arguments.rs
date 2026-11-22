//! Explicit method type arguments (`Type.m<T>()`, `value.m<T>()`) and structural
//! `Pack<A, label: B>` annotations.

use crate::semantic::support::Fixture;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;

const PRELUDE: &str = r#"
class Box<T> {
  init Self() {}
}
class Probe {
  Self.plain() -> Int { 1 }
  Self.make<T>() -> Box<T> { Box<T>() }
  Self.pair<A, B>() -> Box<A> { Box<A>() }
  Self.phantom<P>() -> Int { 1 }
"#;

fn source(body: &str) -> String {
    format!("{PRELUDE}{body}\n}}\n")
}

/// An explicit argument fixes the generic parameter, so the result type is substituted.
#[test]
fn explicit_argument_fixes_return_type() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let boxed: Box<Int> = Probe.make<Int>()\n  }"));
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let _ = f.binding(run, "boxed");
}

/// An explicit argument that contradicts the declared target is reported, not ignored.
#[test]
fn explicit_argument_conflicting_with_target_is_rejected() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let boxed: Box<String> = Probe.make<Int>()\n  }"));
    assert!(
        !f.diagnostics(DiagnosticCode::GenericInferenceConflict).is_empty() || !f.diagnostics(DiagnosticCode::BindingInitializerMismatch).is_empty(),
        "an explicit `Int` must not satisfy `Box<String>`"
    );
}

/// More explicit arguments than the method declares are diagnosed.
#[test]
fn too_many_explicit_arguments_are_rejected() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let boxed = Probe.make<Int, String>()\n  }"));
    f.assert_diagnostic(DiagnosticCode::ApplicationTooManyArguments, 1);
}

/// A prefix of the parameters may be fixed; the remaining ones are inferred.
#[test]
fn explicit_prefix_leaves_remaining_parameters_to_inference() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let boxed: Box<Int> = Probe.pair<Int>()\n  }"));
    f.assert_no_diagnostic(DiagnosticCode::ApplicationTooManyArguments);
}

/// Explicit type arguments on a non-generic method are diagnosed.
#[test]
fn explicit_arguments_on_non_generic_method_are_rejected() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let n = Probe.plain<Int>()\n  }"));
    f.assert_diagnostic(DiagnosticCode::ApplicationTooManyArguments, 1);
}

/// `Pack<A, label: B>` forms a structural Pack type, and a mismatched entry is not accepted.
#[test]
fn labeled_pack_annotation_forms_and_rejects_duplicates() {
    let ok = Fixture::new("class Probe {\n  Self.take(_ p: Pack<String, amount: Int>) -> Int { 1 }\n}\n");
    ok.assert_no_error_diagnostics();
    let bad = Fixture::new("class Probe {\n  Self.take(_ p: Pack<amount: Int, amount: Int>) -> Int { 1 }\n}\n");
    assert!(
        !bad.diagnostics(DiagnosticCode::AnnotationUnsupported).is_empty(),
        "duplicate labels must be diagnosed"
    );
}

/// A type parameter the signature never mentions can still be supplied explicitly.
#[test]
fn explicit_argument_may_fill_a_parameter_the_signature_never_mentions() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let n = Probe.phantom<Int>()\n  }"));
    f.assert_no_error_diagnostics();
}
