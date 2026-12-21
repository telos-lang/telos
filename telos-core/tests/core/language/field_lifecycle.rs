//! Immutable field initialization runtime checks.

use super::vm_support;

#[test]
fn early_method_read_of_immutable_field_traps_during_construction() {
    let source = r#"
class Cell {
  _value: Int

  init Self() {
    observe()
    _value = 1
  }

  observe() -> Int { _value }
}

let cell = Cell()
"#;

    let error = match vm_support::run_inline(source) {
        Ok(_) => panic!("early immutable field read must trap"),
        Err(error) => error,
    };
    assert!(
        error.to_string().contains("immutable field `_value` is read before it is initialized"),
        "{error}"
    );
}

#[test]
fn declared_default_is_visible_to_immutable_field_reads() {
    let source = r#"
class Cell {
  _value: Int = 7
  read() -> Int { _value }
}

let cell = Cell()
let result = cell.read()
"#;

    let (vm, module) = vm_support::run_inline(source).expect("initialized immutable field should be readable");
    let result = vm
        .heap
        .module(module)
        .get(vm.interner.find("result").expect("result binding"))
        .expect("result value");
    assert_eq!(result.as_int(), Some(7));
}

#[test]
fn resource_subclasses_retain_handle_slot_zero_across_field_writes() {
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
    use telos_core::vm::VM;

    let source = r#"
from universe.collection.bytes import BytesReader, BytesWriter, BufferedWriter

let reader = BytesReader(Bytes.fromString("ab"))
let writer = BytesWriter()
let buffered = BufferedWriter(writer)

let open_states = (not reader.isClosed) and (not writer.isClosed) and (not buffered.isClosed)
let buf = Bytes(1)
let reader_handle_preserved = reader.read(buf).await == 1
let writer_handle_preserved = writer.write(Bytes.fromString("cd")).await == 2

let closed_states = reader.close.isOk and buffered.close.isOk and writer.isClosed and reader.isClosed and buffered.isClosed
let result = open_states and reader_handle_preserved and writer_handle_preserved and closed_states
"#;

    let scratch = tempfile::tempdir().expect("temp project");
    let root = scratch.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"resource_probe\"\nnamespace = \"resource_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"resource_probe\"\nentry = \"resource_probe.main\"\n",
    )
    .expect("Archon.toml");
    let src_dir = root.join("src");
    std::fs::create_dir_all(&src_dir).expect("src dir");
    std::fs::write(src_dir.join(".telos"), "expose .main\n").expect(".telos");
    std::fs::write(src_dir.join("main.telos"), source).expect("main.telos");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf()))
        .expect("Resource probe project should compile");
    let mut vm = VM::new();
    vm.run_compiled(&program)
        .expect("Resource subclasses must preserve slot 0 handle across field writes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let mod_obj = vm.heap.module(module);
    for name in ["reader", "writer", "buffered"] {
        let obj = mod_obj
            .get(vm.interner.find(name).expect("binding symbol"))
            .expect("resource binding")
            .as_obj()
            .expect("resource object");
        assert!(
            vm.heap.instance(obj).slots.first().and_then(|v| v.as_float()).is_some(),
            "{name} must retain ResourceHandle in slots[0]"
        );
    }
    let result = mod_obj
        .get(vm.interner.find("result").expect("result binding"))
        .expect("result value");
    assert_eq!(result.to_string(&vm), "true");
}
