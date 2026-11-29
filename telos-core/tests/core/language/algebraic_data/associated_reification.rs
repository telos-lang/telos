//! Exact associated reference reification tests (Part 4).

use std::sync::Arc;
use telos_common::selector::SelectorSlot;
use telos_core::bytecode::Bytecode;
use telos_core::error::PhError;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

fn run_inline(source: &str) -> Result<(VM, telos_core::heap::ObjRef), telos_core::error::VmDriveError> {
    let mut vm = VM::new();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).map_err(PhError::from)?;
    vm.run_compiled(&program)?;
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    Ok((vm, module))
}

#[test]
fn exact_variant_constructor_reference_reifies_callable_thunk() {
    let source = r#"
data Option<T> {
  Some(_ value: T)
  None
}

let ctor = &Option<Int>::Some(_)
let some = ctor(42)
"#;
    let (vm, module) = run_inline(source).expect("constructor reference should execute");
    let some = vm
        .heap
        .module(module)
        .get(vm.interner.find("some").expect("some symbol"))
        .expect("some binding");
    let variant = vm.runtime_variant_of(some).expect("variant identity");
    assert_eq!(vm.case_payload_at(some, 0).expect("payload"), Value::int(42));
    assert_eq!(vm.adt_registry.variant_descriptor(variant).expect("descriptor").payload_arity, 1);
}

#[test]
fn constructor_reference_lowering_is_distinct_from_direct_construction() {
    let source = r#"
data Option<T> {
  Some(_ value: T)
}

let ctor = &Option<Int>::Some(_)
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("constructor reference should compile");
    let mut vm = VM::new();
    vm.materialize_program(&program).expect("program materializes");
    let closure = vm
        .compile_program_module_closure(&program.entry, source, &program)
        .expect("module closure compiles");
    let chunk = &vm.heap.closure(closure).callable.chunk;
    let spec = program.modules[&program.entry]
        .lowering
        .callable_references
        .values()
        .next()
        .expect("constructor reference lowering");
    let telos_core::modules::semantic_lowering::CallableReferenceLoweringSpec::MakeVariantConstructorThunk { operation, .. } = spec else {
        panic!("expected constructor thunk lowering, got {spec:?}");
    };
    assert_eq!(operation.slots.as_ref(), [SelectorSlot::Positional]);
    assert!(chunk.code.iter().any(|op| matches!(op, Bytecode::Closure(_))));
    assert!(!chunk.code.iter().any(|op| matches!(op, Bytecode::ConstructVariant { .. })));
}

#[test]
fn data_and_const_data_component_references_reify_and_execute_at_runtime() {
    let source = r#"
data PlainVersion(_ major: Int, minor: Int)
const data ConstVersion(_ major: Int, minor: Int)

let plain = PlainVersion(1, minor: 2)
let plainBound = &plain.major
let plainAssoc = &PlainVersion::minor
let plainFromBound = plainBound.value + plainBound.get()
let plainFromAssoc = plainAssoc(plain)

let cver = ConstVersion(3, minor: 4)
let constBound = &cver.minor
let constAssoc = &ConstVersion::major
let constFromBound = constBound.value + constBound.get()
let constFromAssoc = constAssoc(cver)
"#;
    let (vm, module) = run_inline(source).expect("component references should execute");
    for (name, expected) in [
        ("plainFromBound", 2),
        ("plainFromAssoc", 2),
        ("constFromBound", 8),
        ("constFromAssoc", 3),
    ] {
        assert_eq!(
            vm.heap.module(module).get(vm.interner.find(name).expect("binding symbol")),
            Some(Value::int(expected)),
            "unexpected runtime value for `{name}`"
        );
    }

    let assoc_only = r#"
data PlainVersion(_ major: Int, minor: Int)
let reader = &PlainVersion::major
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(assoc_only)))
        .expect("associated component reference should compile");
    let spec = program.modules[&program.entry]
        .lowering
        .callable_references
        .values()
        .next()
        .expect("component reference lowering");
    let telos_core::modules::semantic_lowering::CallableReferenceLoweringSpec::MakeDataComponentThunk {
        component,
        logical_index,
    } = spec
    else {
        panic!("expected component thunk lowering, got {spec:?}");
    };
    assert_eq!(component.owner.name.as_ref(), "PlainVersion");
    assert_eq!(component.index, 0);
    assert_eq!(*logical_index, 0);
}

#[test]
fn bound_family_does_not_expose_its_hidden_receiver() {
    let source = r#"
class Counter {
  value -> Int { 42 }
}
let counter = Counter()
let family = &counter.value
"#;

    run_inline(source).expect("ordinary bound Family construction should compile and execute");

    let source_with_receiver_access = format!("{source}let leaked = family.receiver\n");
    assert!(
        run_inline(&source_with_receiver_access).is_err(),
        "Family's bound receiver is opaque and cannot be read as `family.receiver`"
    );
}
