use super::vm_support;

#[test]
fn map_literal_expansion_preserves_values_and_rejects_duplicate_keys() {
    let source = r#"
let source = Map { first: 1 }
let expanded = Map { **source, second: 2 }
let result = expanded.size == 2 and expanded[#first] == 1 and expanded[#second] == 2
"#;
    let (vm, module) = vm_support::run_inline(source).expect("nonconflicting map expansion executes");
    let result = vm.interner.find("result").expect("result symbol");
    assert_eq!(vm.heap.module(module).get(result).expect("result binding").to_string(&vm), "true");

    let duplicate_source = r#"
let source = Map { first: 1 }
let duplicate = Map { **source, first: 2 }
"#;
    let error = match vm_support::run_inline(duplicate_source) {
        Ok(_) => panic!("expanded duplicate key should be rejected"),
        Err(error) => error,
    };
    assert!(error.to_string().to_lowercase().contains("duplicate"), "unexpected expansion error: {error}");
}

#[test]
fn value_subclass_init_self_and_range_map_construct_cleanly() {
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
    use telos_core::vm::VM;

    let source = r#"
from universe.collection.range_map import RangeMap

class BoxedValue is Value {
  _x: Int
  init Self(_ x: Int) {
    _x = x
  }
  x -> Int { _x }
}

let boxed = BoxedValue(42)
let empty = RangeMap<Int, String>()
let result = boxed.x == 42 and empty.isEmpty and empty.size == 0
"#;

    let scratch = tempfile::tempdir().expect("temp project");
    let root = scratch.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"rangemap_probe\"\nnamespace = \"rangemap_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"rangemap_probe\"\nentry = \"rangemap_probe.main\"\n",
    )
    .expect("Archon.toml");
    let src_dir = root.join("src");
    std::fs::create_dir_all(&src_dir).expect("src dir");
    std::fs::write(src_dir.join(".telos"), "expose .main\n").expect(".telos");
    std::fs::write(src_dir.join("main.telos"), source).expect("main.telos");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf()))
        .expect("RangeMap probe project should compile");
    let mut vm = VM::new();
    vm.run_compiled(&program)
        .expect("Value-subclass super() and RangeMap init Self must construct cleanly");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let result = vm.interner.find("result").expect("result symbol");
    assert_eq!(vm.heap.module(module).get(result).expect("result binding").to_string(&vm), "true");
}
