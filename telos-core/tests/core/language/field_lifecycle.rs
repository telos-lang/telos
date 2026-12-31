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
class Cell() {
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
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).expect("Resource probe project should compile");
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
    let result = mod_obj.get(vm.interner.find("result").expect("result binding")).expect("result value");
    assert_eq!(result.to_string(&vm), "true");
}

#[test]
fn primary_header_defaults_omission_underscore_reordered_labels_and_option_none() {
    let source = r#"
let mut log = ""
let record = |s: String| {
  log = log + s + ";"
  s
}

class Request(
  _ id: Int = 10,
  mut attempts: Int = 0,
  label: String = record("def-label"),
  opt: Option<Int> = Option::Some(99),
)

let a = Request()
let b = Request(42)
let c = Request(_, attempts: 3)
let d = Request(label: record("explicit-label"), attempts: 5)
let e = Request(7, opt: Option<Int>::None)
let f = Request(8, label: _)

let mut out = ""
out = out + a.id.toString + ":" + a.attempts.toString + ":" + a.label + ":" + a.opt.toString + "|"
out = out + b.id.toString + ":" + b.attempts.toString + "|"
out = out + c.id.toString + ":" + c.attempts.toString + "|"
out = out + d.id.toString + ":" + d.attempts.toString + ":" + d.label + "|"
out = out + e.id.toString + ":" + e.opt.isNone.toString + "|"
out = out + f.id.toString + ":" + f.label + "|"
out = out + log
"#;
    let (vm, module) = vm_support::run_inline(source).expect("primary header defaults should execute cleanly");
    let out = vm.heap.module(module).get(vm.interner.find("out").expect("out binding")).expect("out value");
    let id = out.as_obj().expect("String result");
    assert_eq!(
        vm.heap.string(id).as_str(),
        "10:0:def-label:Some(99)|42:0|10:3|10:5:explicit-label|7:true|8:def-label|def-label;def-label;def-label;explicit-label;def-label;def-label;"
    );
}

#[test]
fn primary_header_rule_b_four_phase_order_and_let_params_in_body_defaults() {
    let source = r#"
let mut trace = ""
let step = |tag: String, val: Int| {
  trace = trace + tag + ";"
  val
}

base class Parent(
  _ baseVal: Int,
  pDef: Int = step("phase2-parent-default", 100),
)

class Child(
  let _ seed: Int = step("phase1-seed", 10),
  _ bonus: Int = step("phase1-bonus", seed + 5),
) is Parent(step("phase2-super-arg", bonus), pDef: _) {
  total: Int = step("phase4-body-default", self.baseVal + self.pDef + self.bonus + seed)
}

let c = Child()
let summary = c.total.toString + "|" + trace
"#;
    let (vm, module) = vm_support::run_inline(source).expect("Rule B 4-phase evaluation should execute cleanly");
    let val = vm
        .heap
        .module(module)
        .get(vm.interner.find("summary").expect("summary binding"))
        .expect("summary value");
    let id = val.as_obj().expect("String result");
    assert_eq!(
        vm.heap.string(id).as_str(),
        "140|phase1-seed;phase1-bonus;phase2-super-arg;phase2-parent-default;phase4-body-default;"
    );
}

#[test]
fn primary_header_super_forwarding_mutable_setter_and_via_backing_execute_cleanly() {
    let source = r#"
let mut parentDefaultCalls = 0
let nextTag = || {
  parentDefaultCalls = parentDefaultCalls + 1
  "tag-" + parentDefaultCalls.toString
}

base class Entity(
  _ id: Int,
  tag: String = nextTag.call(),
)

class User(
  ***super,
  mut name: String,
  private mut state via _connectionState: Int = 1,
  internal endpoint via _: String = "local",
) is Entity(***super) {
  advance() -> Int {
    _connectionState = _connectionState + 10
    self.state = self.state + 2
    _connectionState
  }
  readEndpoint() -> String { _endpoint }
}

let u1 = User(1, name: "ada")
let u2 = User(2, tag: "custom", name: "grace")
let u3 = User(3, tag: _, name: "alan")
u1.name = "lovelace"
let s = u1.advance()

let summary = u1.tag + "|" + u2.tag + "|" + u3.tag + "|" + parentDefaultCalls.toString + "|" + u1.name + "|" + s.toString + "|" + u1.readEndpoint()
"#;
    let (vm, module) = vm_support::run_inline(source).expect("super forwarding, mut setter, and via backing should execute cleanly");
    let val = vm
        .heap
        .module(module)
        .get(vm.interner.find("summary").expect("summary binding"))
        .expect("summary value");
    let id = val.as_obj().expect("String result");
    assert_eq!(vm.heap.string(id).as_str(), "tag-1|custom|tag-2|2|lovelace|13|local");
}
