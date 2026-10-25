use phalcom_core::heap::Object;
use phalcom_core::modules::compile::{EntrySelection, ProgramCompiler};
use phalcom_core::value::Value;
use phalcom_core::vm::VM;
use std::path::PathBuf;

fn package_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packages/parse")
}

/// The library project compiles from its declared entry.
#[test]
fn parse_project_compiles_from_declared_entry() {
    let compiled =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(package_root())).expect("parse and the modules reachable from parse.main compile");
    assert_eq!(compiled.entry.path.to_string(), "main");
    for path in [
        "core.source",
        "core.cursor",
        "core.error",
        "core.result",
        "core.rule",
        "core.pair",
        "core.span",
        "core.parser",
        "source.text_source",
        "source.list_source",
        "text",
        "run",
    ] {
        assert!(
            compiled
                .modules
                .keys()
                .any(|module| { module.project == compiled.entry.project && module.path.to_string() == path }),
            "reachable parse module {path} must be included in the compiled graph",
        );
    }
}

// The `*-test.ph` runtime fixtures are no longer driven from here: they are
// registered with the `testkit` harness and run by `archon test` from
// `packages/parse`. Only the native GC check below stays, because it drives a
// VM directly and needs the fixture factory as a standalone module.

/// The `ListSource` Slice owner keeps its heap graph alive across a collection.
#[test]
fn parse_list_source_snapshot_owner_survives_gc() {
    let fixture = package_root().join("tests/core/source-factory.ph");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Module(fixture)).expect("independent ListSource fixture compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("independent ListSource fixture runs");
    let source_module = program
        .modules
        .keys()
        .find(|id| id.path.to_string() == "source.list_source")
        .expect("real ListSource module");
    let module = vm.module_registry.get(source_module).expect("loaded source module").object;
    let list_source = vm
        .heap
        .module(module)
        .get(vm.interner.find("ListSource").expect("ListSource symbol"))
        .expect("ListSource class");

    let first = vm.alloc_string_value("first heap token".to_owned());
    vm.push_root_for_test(first);
    let second = vm.alloc_string_value("second heap token".to_owned());
    let caller = vm.heap.alloc_list(vec![first, second]);
    vm.pop_root_for_test();
    vm.push_root_for_test(Value::obj(caller));
    let new = vm.get_or_intern("new(_)");
    let source = vm
        .send_dynamic(list_source, new, &[Value::obj(caller)])
        .expect("real ListSource constructor snapshots the caller List");
    vm.pop_root_for_test();
    vm.push_root_for_test(source);

    let Object::Instance(instance) = vm.heap.get(source.as_obj().expect("ListSource instance")) else {
        panic!("ListSource must be a source instance");
    };
    assert_eq!(instance.slots.len(), 1, "no independently rooted backing Array field");
    let slice_id = instance.slots[0].as_obj().expect("source field is heap-backed");
    let Object::Slice(slice) = vm.heap.get(slice_id) else {
        panic!("ListSource must retain the canonical Slice");
    };
    let owner = slice.owner();
    assert!(matches!(vm.heap.get(owner), Object::Array(_)), "Slice owner is Array, not List or Vector");
    assert_ne!(owner, caller, "snapshot has independent storage");
    assert_eq!(slice.start(), 0);
    assert_eq!(slice.len(), 2);

    // ObjRef/Value locals are not roots. Only the ListSource root retains this
    // freshly allocated Slice -> Array -> String graph during collection.
    vm.force_gc();
    assert!(vm.heap.try_get(caller).is_none(), "caller List is unreachable and collected");
    assert!(vm.heap.try_get(slice_id).is_some(), "source retains Slice");
    assert!(vm.heap.try_get(owner).is_some(), "Slice retains private Array");
    for token in [first, second] {
        assert!(vm.heap.try_get(token.as_obj().expect("heap token")).is_some(), "Array retains heap token");
    }
    let entry = vm.module_registry.get(&program.entry).expect("fixture entry").object;
    let factory = vm
        .heap
        .module(entry)
        .get(vm.interner.find("SourceFactory").expect("factory symbol"))
        .expect("fixture factory");
    let verify = vm.get_or_intern("verifyStrings(_)");
    assert_eq!(
        vm.send_dynamic(factory, verify, &[source]).expect("post-GC Cursor and parser reads"),
        Value::bool(true)
    );
    vm.pop_root_for_test();
}
