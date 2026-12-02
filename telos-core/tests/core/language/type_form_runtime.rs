use std::sync::Arc;
use telos_core::modules::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

fn named(vm: &VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    let symbol = vm.interner.find(name)?;
    vm.heap.module(module).get(symbol)
}

#[test]
fn runtime_type_form_equality_and_hash_follow_semantic_identity() {
    let source = r#"
base class Animal {}
class Dog is Animal {}
let dog: Type = Dog
let animal: Type = Animal
let absorbed: Type = dog | animal
let properEquivalent = absorbed.isEquivalent(to: animal)
let properEqual = absorbed == animal
let properHashEqual = absorbed.hash == animal.hash
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("TypeForm runtime identity fixture compiles");

    let snapshot = program.semantic_snapshot.as_ref().expect("semantic snapshot retained");
    let mut checked_equal = 0;
    let mut checked_hash = 0;
    for (_, analysis) in snapshot.executable_analyses().filter(|(callable, _)| callable.owner.module() == &program.entry) {
        for expression in analysis.expressions.values() {
            let Some(callable) = expression.callable.as_ref() else {
                continue;
            };
            match telos_semantic::const_native::ConstNativeRegistry::canonical().operation(callable) {
                Some(telos_semantic::const_native::ConstNativeOperation::TypeFormEqual) => checked_equal += 1,
                Some(telos_semantic::const_native::ConstNativeOperation::TypeFormHash) => checked_hash += 1,
                _ => {}
            }
        }
    }
    assert_eq!(checked_equal, 1, "refined proper-type carriers must select canonical TypeForm equality");
    assert_eq!(checked_hash, 2, "both proper-type hash reads must select canonical TypeForm hashing");

    let lowering = &program.modules.get(&program.entry).expect("entry module lowering").lowering;
    let equal_sites = lowering
        .runtime_type_form_operations
        .values()
        .filter(|operation| matches!(operation, telos_core::modules::semantic_lowering::RuntimeTypeFormOperation::Equal))
        .count();
    let hash_sites = lowering
        .runtime_type_form_operations
        .values()
        .filter(|operation| matches!(operation, telos_core::modules::semantic_lowering::RuntimeTypeFormOperation::Hash))
        .count();
    assert_eq!(equal_sites, 1);
    assert_eq!(hash_sites, 2);

    let mut vm = VM::new();
    vm.run_compiled(&program).expect("TypeForm runtime identity fixture runs");
    let module = vm.module_registry.get(&program.entry).expect("entry module registered").object;
    for (name, expected) in [("properEquivalent", true), ("properEqual", true), ("properHashEqual", true)] {
        assert_eq!(named(&vm, module, name).and_then(Value::as_bool), Some(expected), "{name}");
    }
}
