use std::sync::Arc;

use telos_core::modules::compile::{EntrySelection, ProgramAnalyzer};
use telos_core::modules::{ProgramCompileError, ProgramCompiler};
use telos_semantic::DiagnosticCode;

#[test]
fn analyzer_preserves_semantic_errors_in_snapshot() {
    let source = Arc::<str>::from("const count: String = 1");

    let analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Inline(source)).expect("semantic errors should not prevent analysis");

    assert!(analyzed.semantic.has_errors());

    let diagnostics = analyzed
        .semantic
        .diagnostics
        .get(&analyzed.entry)
        .expect("entry module should have diagnostics");

    assert_eq!(diagnostics.len(), 1);

    assert_eq!(diagnostics[0].code, DiagnosticCode::BindingInitializerMismatch);
    assert_eq!(analyzed.sources[&analyzed.entry].text.as_ref(), "const count: String = 1");
    assert_eq!(analyzed.semantic.sources[&analyzed.entry].text.as_ref(), "const count: String = 1");
}

#[test]
fn compiler_accepts_valid_analyzed_program() {
    let source = Arc::<str>::from("const count: Int = 1");

    let analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Inline(source)).expect("valid program should analyze");
    assert!(!analyzed.semantic.has_errors());

    ProgramCompiler::compile_analyzed(&analyzed).expect("valid analyzed program should compile");
}

#[test]
fn compiler_rejects_program_with_semantic_errors() {
    let source = Arc::<str>::from("const count: String = 1");

    let error = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source)).expect_err("compiler must reject semantic errors");

    let ProgramCompileError::Semantic(diagnostics) = error else {
        panic!("expected semantic compilation error");
    };

    assert!(diagnostics.has_errors());
}

#[test]
fn standalone_module_projects_canonical_for_iteration_lowering() {
    let directory = tempfile::tempdir().expect("temporary source directory");
    let source_path = directory.path().join("iteration.telos");
    std::fs::write(
        &source_path,
        r#"
for value in [1, 2] {
  System.print(value)
}
"#,
    )
    .expect("standalone source");

    let analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Module(source_path)).expect("standalone module analyzes");
    assert!(
        !analyzed.semantic.has_errors(),
        "canonical List iteration must analyze without diagnostics: {:#?}",
        analyzed.semantic.diagnostics
    );

    let program = ProgramCompiler::compile_analyzed(&analyzed).expect("standalone module projects");
    assert_eq!(
        program.modules[&program.entry].lowering.for_iteration_lanes.len(),
        1,
        "standalone List iteration must retain its semantic lowering specification"
    );
}

#[test]
fn exact_literal_block_call_uses_guarded_zero_allocation_fast_path() {
    use telos_core::bytecode::Bytecode;
    use telos_core::value::Value;
    use telos_core::vm::VM;

    let source_text = "let result = (|x| { x }).call(41)\n";
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::<str>::from(source_text))).expect("exact literal block call compiles");
    let lowering = &program.modules[&program.entry].lowering;
    let candidate = lowering.higher_order_call_candidates.values().next().expect("literal call has HOF candidate");
    assert_eq!(candidate.targets.len(), 1);
    assert_eq!(candidate.targets[0].specialization.as_ref().map(|spec| spec.fixed_arity), Some(1));

    let mut vm = VM::new();
    vm.materialize_program(&program).expect("materialize checked program");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let closure = vm
        .compile_program_module_closure(&program.entry, source_text, &program)
        .expect("compile checked entry closure");
    let code = vm.heap.closure(closure).callable.chunk.code.clone();
    let guard = code
        .iter()
        .position(|op| matches!(op, Bytecode::GuardBlock(_)))
        .expect("guarded literal block-call fast path");
    let fallback_closure = code
        .iter()
        .position(|op| matches!(op, Bytecode::Closure(_)))
        .expect("ordinary block-call fallback");
    assert!(guard < fallback_closure, "fast-path guard must precede fallback materialization: {code:?}");

    vm.run_in_module(module, closure).expect("guarded literal block call executes");
    let result = vm
        .heap
        .module(module)
        .get(vm.interner.find("result").expect("result symbol"))
        .expect("result global");
    assert_eq!(result, Value::int(41));
}

#[test]
fn exact_literal_block_call_evaluates_all_arguments_in_caller_scope() {
    use telos_core::value::Value;
    use telos_core::vm::VM;

    let source_text = "let outer = 40\nlet result = (|outer, y| { y }).call(1, outer)\n";
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::<str>::from(source_text)))
        .expect("literal block call with shadowing parameters compiles");
    let mut vm = VM::new();
    vm.materialize_program(&program).expect("materialize checked program");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let closure = vm
        .compile_program_module_closure(&program.entry, source_text, &program)
        .expect("compile checked entry closure");
    vm.run_in_module(module, closure).expect("guarded literal block call executes");
    let result = vm
        .heap
        .module(module)
        .get(vm.interner.find("result").expect("result symbol"))
        .expect("result global");
    assert_eq!(
        result,
        Value::int(40),
        "later arguments must resolve before block parameters shadow caller names"
    );
}

#[test]
fn exact_literal_block_call_deopt_fallback_preserves_ordinary_call() {
    use telos_core::value::Value;
    use telos_core::vm::VM;

    let source_text = "let result = (|x| { x }).call(41)\n";
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::<str>::from(source_text))).expect("exact literal block call compiles");
    let mut vm = VM::new();
    vm.materialize_program(&program).expect("materialize checked program");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let closure = vm
        .compile_program_module_closure(&program.entry, source_text, &program)
        .expect("compile checked entry closure");

    // Force the same epoch failure that a relevant Function/Closure method
    // installation would cause. Execution must take the original call path.
    vm.universe.block_sacred_pristine = false;
    vm.run_in_module(module, closure).expect("deopt fallback executes ordinary block call");
    let result = vm
        .heap
        .module(module)
        .get(vm.interner.find("result").expect("result symbol"))
        .expect("result global");
    assert_eq!(result, Value::int(41));
}
