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
  Self.pair<A, B>(_ a: A, _ b: B) -> Box<A> { Box<A>() }
  Self.packed<***Es>(***xs: ***Es) -> Int { 1 }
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

/// Once an explicit generic application is written, every fixed slot is
/// represented explicitly; `_` is the spelling that leaves one slot inferable.
#[test]
fn explicit_hole_leaves_only_that_fixed_parameter_to_inference() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let boxed: Box<Int> = Probe.pair<Int, _>(1, true)\n  }"));
    f.assert_no_error_diagnostics();
}

#[test]
fn explicit_empty_application_does_not_infer_required_fixed_parameters() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let boxed = Probe.make<>()\n  }"));
    f.assert_diagnostic(DiagnosticCode::ApplicationTooManyArguments, 1);
}

#[test]
fn mixed_explicit_and_inferred_method_arguments_preserve_explicit_constraints() {
    let f = Fixture::new(&source("  Self.run() -> Unit {\n    let boxed = Probe.pair<String, _>(1, true)\n  }"));
    assert!(
        !f.diagnostics(DiagnosticCode::GenericInferenceConflict).is_empty(),
        "the explicit String slot must conflict with the Int argument rather than being discarded"
    );
}

#[test]
fn explicit_complete_pack_method_arguments_are_enforced() {
    let ok = Fixture::new(&source("  Self.run() -> Unit {\n    let n = Probe.packed<***(Int, Bool)>(1, true)\n  }"));
    ok.assert_no_error_diagnostics();

    let bad = Fixture::new(&source("  Self.run() -> Unit {\n    let n = Probe.packed<***(String, Bool)>(1, true)\n  }"));
    assert!(
        !bad.diagnostics(DiagnosticCode::GenericInferenceConflict).is_empty(),
        "the explicit complete-pack specialization must constrain the call arguments"
    );

    let empty = Fixture::new(&source("  Self.run() -> Unit {\n    let n = Probe.packed<>(1)\n  }"));
    assert!(
        !empty.diagnostics(DiagnosticCode::CallShapeMismatch).is_empty(),
        "an explicit empty complete pack must reject a nonempty runtime argument list"
    );
}


#[test]
fn explicit_record_fields_method_arguments_are_heterogeneous_static_bindings() {
    let explicit = Fixture::new(
        "class Probe {\n  Self.row<**Fs>() -> Int where Fs: RecordFields { 1 }\n  Self.run() -> Unit { let n = Probe.row<**{ a: Int }>() }\n}\n",
    );
    explicit.assert_no_error_diagnostics();

    let empty = Fixture::new(
        "class Probe {\n  Self.row<**Fs>() -> Int where Fs: RecordFields { 1 }\n  Self.run() -> Unit { let n = Probe.row<>() }\n}\n",
    );
    empty.assert_no_error_diagnostics();

    let wrong = Fixture::new(
        "class Probe {\n  Self.row<**Fs>() -> Int where Fs: RecordFields { 1 }\n  Self.run() -> Unit { let n = Probe.row<Int>() }\n}\n",
    );
    assert!(
        !wrong.diagnostics(DiagnosticCode::AnnotationUnsupported).is_empty(),
        "a RecordFields binder must reject an ordinary Type argument"
    );
}

#[test]
fn explicit_static_value_method_arguments_honor_the_value_classifier() {
    let ok = Fixture::new(
        "class Probe {\n  Self.value<N: Int>() -> Int { N }\n  Self.run() -> Unit { let n = Probe.value<3>() }\n}\n",
    );
    ok.assert_no_error_diagnostics();

    for bad_argument in ["true", "Int"] {
        let source = format!(
            "class Probe {{\n  Self.value<N: Int>() -> Int {{ N }}\n  Self.run() -> Unit {{ let n = Probe.value<{bad_argument}>() }}\n}}\n"
        );
        let bad = Fixture::new(&source);
        assert!(
            !bad.diagnostics(DiagnosticCode::ApplicationArgumentKindMismatch).is_empty(),
            "{bad_argument} must not satisfy a static Int generic parameter"
        );
    }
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
