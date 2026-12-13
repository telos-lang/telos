//! Regression tests for opt.proof.guaranteed-representation-proofs checked-entry zero-guard soundness.
//!
//! Flow-narrowed call-site `Guaranteed(CanonicalDomain)` proofs (such as the RHS
//! of `x is Float and x.isNaN`) must never be hoisted into frame-entry guards
//! when the entry parameter's own domain is `Dynamic` or otherwise non-canonical.

use std::sync::Arc;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
use telos_core::vm::{BufferedOutput, VM};

fn run_inline_captured(source: &str) -> Vec<u8> {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source)))
        .expect("compile opt.proof.guaranteed-representation-proofs fixture");
    let mut vm = VM::new();
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    vm.run_compiled(&program).expect("execute opt.proof.guaranteed-representation-proofs fixture");
    captured.bytes()
}

#[test]
fn entry_domain_flow_narrowed_dynamic_unary_intrinsics_source_execution() {
    let source = r#"
fn isNanDynamic(_ x: Dynamic) -> Bool {
  x is Float and x.isNaN
}

fn isBoolNotDynamic(_ x: Dynamic) -> Bool {
  x is Bool and x.not
}

fn isUpperDynamic(_ x: Dynamic) -> Bool {
  x is Char and x.isAsciiUppercase
}

fn numericRelationShape(_ left: Dynamic, _ right: Dynamic) -> Symbol {
  if left is Float and left.isNaN or right is Float and right.isNaN {
    return #nan
  }
  if left is Int and right is Int {
    return #int
  }
  return #other
}

System.print(isNanDynamic(1))
System.print(isNanDynamic(#foo))
System.print(isNanDynamic(0.0 / 0.0))
System.print(isBoolNotDynamic(1))
System.print(isBoolNotDynamic(false))
System.print(isUpperDynamic(1))
System.print(isUpperDynamic('A'))
System.print(numericRelationShape(1, 2))
System.print(numericRelationShape(1.5, 2))
"#;
    let output = run_inline_captured(source);
    assert_eq!(String::from_utf8_lossy(&output), "false\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\n#int\n#other\n");
}

#[test]
fn entry_domain_flow_narrowed_dynamic_unary_intrinsics_source_free_telosc() {
    let source = r#"
fn isNanDynamic(_ x: Dynamic) -> Bool {
  x is Float and x.isNaN
}

fn isBoolNotDynamic(_ x: Dynamic) -> Bool {
  x is Bool and x.not
}

fn isUpperDynamic(_ x: Dynamic) -> Bool {
  x is Char and x.isAsciiUppercase
}

fn numericRelationShape(_ left: Dynamic, _ right: Dynamic) -> Symbol {
  if left is Float and left.isNaN or right is Float and right.isNaN {
    return #nan
  }
  if left is Int and right is Int {
    return #int
  }
  return #other
}

System.print(isNanDynamic(1))
System.print(isNanDynamic(#foo))
System.print(isNanDynamic(0.0 / 0.0))
System.print(isBoolNotDynamic(1))
System.print(isBoolNotDynamic(false))
System.print(isUpperDynamic(1))
System.print(isUpperDynamic('A'))
System.print(numericRelationShape(1, 2))
System.print(numericRelationShape(1.5, 2))
"#;
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = crate::modules_package_chain_support::full_universe(&limits, scratch.path());
    let project = crate::modules_package_chain_support::package(
        &scratch.path().join("packages"),
        "entry_domain_flow_narrow",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );

    let source_program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.clone())).expect("compile source");
    let mut source_vm = universe.new_vm().expect("source VM");
    let source_output = BufferedOutput::new();
    let source_captured = source_output.handle();
    source_vm.set_output(Box::new(source_output));
    source_vm.run_compiled(&source_program).expect("execute source");
    assert_eq!(
        String::from_utf8_lossy(&source_captured.bytes()),
        "false\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\n#int\n#other\n"
    );

    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build package");
    std::fs::remove_dir_all(project.join("src")).expect("remove package source");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load package without source");
    let mut vm = universe.new_vm().expect("source-free VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute package without source");
    assert_eq!(captured.bytes(), source_captured.bytes());
}

#[test]
fn entry_domain_source_site_invariant_no_entry_guards_without_entry_domain_evidence() {
    let source = r#"
class Probe {
  isNanDynamic(_ x: Dynamic) -> Bool { x is Float and x.isNaN }
  isNanFloat(_ x: Float) -> Bool { x.isNaN }
  isBoolNot(_ x: Bool) -> Bool { x.not }
}
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source)))
        .expect("compile opt.proof.guaranteed-representation-proofs invariant fixture");
    let mut vm = VM::new();
    vm.run_compiled(&program)
        .expect("execute opt.proof.guaranteed-representation-proofs invariant fixture");
    let module = vm.module_registry.get(&program.entry).expect("entry module info").object;
    let probe_sym = vm.interner.find("Probe").expect("Probe symbol");
    let probe_val = vm.heap.module(module).get(probe_sym).expect("Probe global");
    let probe_id = telos_core::heap::ClassId::from(probe_val.as_obj().expect("Probe class obj"));
    let method_refs: Vec<_> = vm.heap.class(probe_id).methods.values().copied().collect();
    assert!(method_refs.len() >= 3);
    let mut checked_closures = 0usize;
    for method_ref in method_refs {
        if let telos_core::heap::Object::Method(method) = vm.heap.get(method_ref)
            && let telos_core::method::MethodKind::Closure(closure_ref) = method.kind
        {
            let chunk = &vm.heap.closure(closure_ref).callable.chunk;
            assert_eq!(chunk.runtime_intrinsic_entry_guard_count(), 0, "must have no entry guards without evidence");
            assert_eq!(
                chunk.runtime_intrinsic_unchecked_site_count(),
                0,
                "must have no unchecked sites without evidence"
            );
            checked_closures += 1;
        }
    }
    assert!(checked_closures >= 3);
}
