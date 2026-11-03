use super::vm_support;

fn run_project(source: &str) -> (telos_core::vm::VM, telos_core::heap::ObjRef) {
    let temp = tempfile::tempdir().expect("temporary project");
    let root = temp.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"range_last_option\"\nnamespace = \"range_last_option\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"range_last_option\"\nentry = \"range_last_option.main\"\n",
    )
    .expect("project manifest");
    let source_root = root.join("src");
    std::fs::create_dir_all(&source_root).expect("source directory");
    std::fs::write(source_root.join(".telos"), "expose .main\n").expect("package manifest");
    std::fs::write(source_root.join("main.telos"), source).expect("entry source");

    let program =
        telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Project(root.to_path_buf()))
            .expect("Range.last and generic Iterable.lastOption should compile");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("Range.last and generic Iterable.lastOption should execute");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    (vm, module)
}

#[test]
fn range_last_stays_scalar_while_generic_iterable_last_option_is_optional() {
    let source = r#"
from universe.collections.iteration import Iterable

class LastOptionProbe {
  @class
  observeLast<I>(_ values: I) -> Option<<I as Iterable>::Item>
    where I |= Iterable
  {
    values.lastOption
  }
}

let empty: List<Int> = List<Int>.new()
let populated: List<Int> = List<Int>.new()
populated.append(2)
populated.append(5)

let emptyLast: Option<Int> = LastOptionProbe.observeLast(empty)
let populatedLast: Option<Int> = LastOptionProbe.observeLast(populated)
let rangeLast: Number = Range.new(2, 8, false).last
let result = rangeLast == 7 and emptyLast.isNone and populatedLast.isSome and populatedLast.unwrap == 5
"#;

    let (vm, module) = run_project(source);
    let symbol = vm.interner.find("result").expect("result symbol");
    assert_eq!(vm.heap.module(module).get(symbol).expect("result binding").as_bool(), Some(true));
}
