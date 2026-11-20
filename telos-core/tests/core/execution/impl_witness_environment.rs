//! A method selected from a generic `impl<B> Trait for Holder<B>` runs in that
//! impl's binder environment, so a reified test such as `value is B` grounds.
//! Covered entries: a direct send on a concrete receiver (evidenced trait
//! dispatch with no call specialization), and the exact conformance witness a
//! generic callee receives, with the witness declared in the calling module or
//! in another module of the package.

use telos_core::modules::compile::{EntrySelection, ProgramCompiler};

const HOLDER: &str = r#"
trait Checks { check(_ value: Any) -> Bool }
class Holder<B> {
  init Self() {}
}
impl<B> Checks for Holder<B> {
  check(_ value: Any) -> Bool { value is B }
}
"#;

const RUNNER: &str = r#"
class Runner {
  Self.run<T>(_ checker: T, _ value: Any) -> Bool where T |= Checks { checker.check(value) }
}
let direct = if Holder<Int>().check(1) { 1 } else { 0 }
let directNo = if Holder<String>().check(1) { 1 } else { 0 }
let viaWitness = if Runner.run(Holder<Int>(), 1) { 1 } else { 0 }
let viaWitnessNo = if Runner.run(Holder<String>(), 1) { 1 } else { 0 }
"#;

const BINDINGS: [&str; 4] = ["direct", "directNo", "viaWitness", "viaWitnessNo"];

fn run_package_ints(name: &str, files: &[(&str, &str)]) -> Vec<Option<i64>> {
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(scratch.path(), name, &[], files);
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).unwrap_or_else(|error| panic!("project compiles: {error:?}"));
    let mut vm = super::vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("project executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    BINDINGS
        .iter()
        .map(|binding| {
            let symbol = vm.get_or_intern(binding);
            vm.heap.module(module).get(symbol).and_then(|value| value.as_int())
        })
        .collect()
}

#[test]
fn impl_binder_grounds_for_direct_and_witness_sends() {
    let source = format!("{HOLDER}{RUNNER}");
    assert_eq!(
        run_package_ints("implwitnesslocal", &[(".telos", "expose .main\n"), ("main.telos", &source)]),
        vec![Some(1), Some(0), Some(1), Some(0)]
    );
}

#[test]
fn impl_binder_grounds_for_witness_declared_in_another_module() {
    let main = format!("from .holder import Checks, Holder\n{RUNNER}");
    let holder = format!("{HOLDER}\nexport Checks, Holder\n");
    assert_eq!(
        run_package_ints(
            "implwitnesscross",
            &[(".telos", "expose .main\nexpose .holder\n"), ("main.telos", &main), ("holder.telos", &holder)]
        ),
        vec![Some(1), Some(0), Some(1), Some(0)]
    );
}
