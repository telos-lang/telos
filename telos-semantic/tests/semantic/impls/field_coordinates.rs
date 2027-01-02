//! Field reads and writes inside an inherent impl body, or through an
//! inherited declaration, use the receiver's instantiation of the declaring
//! class rather than the class's own type parameters.

use telos_semantic::diagnostic::DiagnosticCode;

use crate::semantic::support::Fixture;

const CRATE: &str = "class Crate<T> {\n  mut _v: T\n  init Self(_ v: T) { _v = v }\n}\n";

fn fixture(body: &str) -> Fixture {
    Fixture::new(&format!("{CRATE}{body}"))
}

#[test]
fn a_specialized_impl_reads_the_field_at_its_own_arguments() {
    fixture("impl Crate<Int> { next() -> Int { _v + 1 } }\n").assert_no_error_diagnostics();
    fixture("impl<E> Crate<E> { got() -> E { _v } }\n").assert_no_error_diagnostics();
    fixture("impl<E> Crate<List<E>> { all() -> List<E> { _v } }\n").assert_no_error_diagnostics();
}

#[test]
fn a_specialized_impl_rejects_a_field_read_at_another_type() {
    fixture("impl Crate<Int> { bad() -> String { _v } }\n").assert_diagnostic(DiagnosticCode::ReturnMismatch, 1);
}

#[test]
fn a_specialized_impl_checks_field_writes_at_its_own_arguments() {
    fixture("impl Crate<Int> { set() -> Unit { _v = 9 } }\n").assert_no_error_diagnostics();
    fixture("impl Crate<Int> { set() -> Unit { _v = \"s\" } }\n").assert_diagnostic(DiagnosticCode::FieldMismatch, 1);
}

#[test]
fn an_inherited_field_is_read_at_the_supertype_arguments() {
    let base = "base class Parent<T> {\n  _v: T\n  init Self(_ v: T) { _v = v }\n}\n";
    Fixture::new(&format!(
        "{base}class Child is Parent<String> {{\n  init Self(_ v: String) {{ super(v) }}\n  good() -> String {{ _v }}\n}}\n"
    ))
    .assert_no_error_diagnostics();
    Fixture::new(&format!(
        "{base}class Child is Parent<String> {{\n  init Self(_ v: String) {{ super(v) }}\n  bad() -> Int {{ _v }}\n}}\n"
    ))
    .assert_diagnostic(DiagnosticCode::ReturnMismatch, 1);
}
