//! Runtime behavior of frozen associated-family capabilities (Part 4).

use std::sync::Arc;
use telos_core::error::PhError;
use telos_core::heap::Object;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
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
fn associated_family_freezes_variant_capabilities() {
    let source = r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}

let family = &Weird::Marker...;
"#;
    let (vm, module) = run_inline(source).expect("associated family should execute");
    let family = vm
        .heap
        .module(module)
        .get(vm.interner.find("family").expect("family symbol"))
        .expect("family binding");
    let family_ref = family.as_obj().expect("family must be heap capability");
    let Object::AssociatedFamily(family_obj) = vm.heap.get(family_ref) else {
        panic!("expected AssociatedFamily object")
    };
    assert_eq!(family_obj.descriptor.entries.len(), 3);
    assert_eq!(
        family_obj
            .descriptor
            .entries
            .iter()
            .filter(|entry| matches!(entry.member_kind, telos_semantic::types::family::FamilyMemberTypeKind::Value))
            .count(),
        1
    );
    assert_eq!(
        family_obj
            .descriptor
            .entries
            .iter()
            .filter(|entry| matches!(entry.member_kind, telos_semantic::types::family::FamilyMemberTypeKind::Callable))
            .count(),
        2
    );
    assert!(family_obj.bound_owner.is_none(), "variant family needs no runtime hierarchy owner");
}

#[test]
fn singleton_reference_is_a_getter_family_for_the_canonical_value() {
    let source = r#"
data Option {
  None
}

let direct = Option::None
let capability = &Option::None
let via_get = capability.get()
let via_value = capability.value
let same_get = direct === via_get
let same_value = direct === via_value
"#;
    let (vm, module) = run_inline(source).expect("singleton reference should execute");
    assert_eq!(
        vm.heap.module(module).get(vm.interner.find("same_get").expect("same_get symbol")),
        Some(telos_core::value::Value::bool(true))
    );
    assert_eq!(
        vm.heap.module(module).get(vm.interner.find("same_value").expect("same_value symbol")),
        Some(telos_core::value::Value::bool(true))
    );
    let capability = vm
        .heap
        .module(module)
        .get(vm.interner.find("capability").expect("capability symbol"))
        .expect("capability binding");
    assert!(matches!(capability.as_obj(), Some(id) if matches!(vm.heap.get(id), Object::AssociatedFamily(_))));
}

#[test]
fn generic_singleton_reference_value_keeps_its_instantiated_type() {
    let source = r#"
data Option<T> { Some(_ value: T) None }
class Probe {
  Self.run() -> Bool {
    let none = &Option<Int>::None
    none.value === Option<Int>::None
  }
}
let result = Probe.run()
"#;
    let (vm, module) = run_inline(source).expect("generic singleton getter should compile and execute");
    assert_eq!(
        vm.heap.module(module).get(vm.interner.find("result").expect("result symbol")),
        Some(telos_core::value::Value::bool(true))
    );
}

#[test]
fn associated_dynamic_pack_preserves_arguments_and_native_option() {
    let (vm, module) = run_inline(
        r#"
data PairBox { Pair(_ x: Int, _ y: Int) }
let pair_fn = &PairBox::Pair...
let pair = pair_fn(*[7, 8])
let some_fn = &Option<Int>::Some...
let some = some_fn(*[9])
let x = pair.x
let y = pair.y
"#,
    )
    .unwrap_or_else(|error| panic!("family packs should execute: {error}"));
    for (name, value) in [("x", 7), ("y", 8)] {
        assert_eq!(
            vm.heap.module(module).get(vm.interner.find(name).unwrap()),
            Some(telos_core::value::Value::int(value))
        );
    }
    let some = vm.heap.module(module).get(vm.interner.find("some").unwrap()).unwrap();
    assert!(some.is_some());
    assert_eq!(vm.case_payload_at(some, 0).unwrap(), telos_core::value::Value::int(9));
}
