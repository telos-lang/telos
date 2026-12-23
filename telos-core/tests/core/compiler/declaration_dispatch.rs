//! Targeted unit tests for Task 1-4 Declaration Grammar:
//! - Parser parameter, setter, subscript verification
//! - Duplicate selector checks (getter vs setter duplicate behavior)
//! - Compiler & VM dispatch for method declarations and calls

use std::sync::Arc;
use telos_core::compiler::lib::UnitKind;
use telos_core::error::VmDriveResult;
use telos_core::heap::Object;
use telos_core::interpret::Interpreter;
use telos_core::method::{MethodKind, RestLayout, RestMode};
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::semantic_lowering::{DataDeclarationLoweringSpec, EnumLoweringSpec, IntrinsicRuntimeFacadeLoweringSpec, ModuleLoweringSemantics};
use telos_core::value::Value;
use telos_core::vm::VM;
use telos_modules::{DeclarationId, ModuleComponent, ModuleId, ModulePath};
use telos_semantic::declarations::IntrinsicRuntimeOwner;

fn native_stub(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> VmDriveResult<Value> {
    Ok(Value::unit())
}

fn run_source(src: &str) -> Result<(), String> {
    let mut interp = Interpreter::new();
    let main = interp.vm.create_module("main", "<test>");
    interp.vm.interpret_source(main, src).map_err(|e| e.to_string())
}

#[test]
fn class_keyword_at_module_level_is_undefined_variable() {
    let error = run_source("class\n").expect_err("module-level `class` must not bind to self.class");
    assert!(error.contains("undefined variable 'class'"), "unexpected error: {error}");
}

fn eval_source(src: &str, var_name: &str) -> Result<Value, String> {
    let mut interp = Interpreter::new();
    let main = interp.vm.create_module("main", "<test>");
    interp.vm.interpret_source(main, src).map_err(|e| e.to_string())?;
    let sym = interp.vm.interner.intern(var_name);
    let module = match interp.vm.heap.get(main) {
        telos_core::heap::Object::Module(m) => m,
        _ => return Err("main module is not Module".into()),
    };
    module.get(sym).ok_or_else(|| format!("variable `{var_name}` not found"))
}

#[test]
fn static_duplicate_labels_fail_before_static_send_lowering() {
    let error = run_source(
        r#"
class Receiver {
  target(x: Int) -> Int { return x }
}
let receiver = Receiver()
receiver.target(x: 1, x: 2)
"#,
    )
    .expect_err("duplicate static labels must be a compiler error");
    assert!(error.contains("duplicate argument label `x`"), "unexpected error: {error}");
}

#[test]
fn constructor_rest_is_rejected_in_f3_scope() {
    let error = run_source(
        r#"
class C {

  init Self(*args) { }
}
"#,
    )
    .expect_err("constructor rest is outside F.3 method scope");
    assert!(
        error.contains("not supported on constructors or subscript methods in F.3"),
        "unexpected error: {error}"
    );
}

#[test]
fn native_rest_method_installs_during_method_definition() {
    let mut vm = VM::new();
    let main = vm.create_module("main", "native_rest_installation");
    let closure = vm
        .compile_closure_as(main, "class C {\n  target() -> Unit { }\n}\n", UnitKind::File)
        .expect("class should compile");
    let method_id = vm
        .heap
        .closure(closure)
        .callable
        .chunk
        .constants
        .iter()
        .copied()
        .find_map(|constant| {
            let id = constant.as_obj()?;
            (matches!(vm.heap.get(id), Object::Method(_)) && vm.resolve_symbol(vm.heap.method(id).selector()) == "target()").then_some(id)
        })
        .expect("compiled class should carry target method constant");
    {
        let method = vm.heap.method_mut(method_id);
        method.kind = MethodKind::Primitive(telos_core::method::PrimitiveFn::Legacy(native_stub));
        method.signature.rest = Some(RestLayout::new(0, Vec::new().into_boxed_slice(), RestMode::Positional { param_index: 0 }));
    }

    vm.run_cell(main, closure).expect("shape-compatible native rest methods should install");
}

#[test]
fn reflective_send_uses_rest_family_fallback() {
    let mut vm = VM::new();
    let main = vm.create_module("main", "reflective_rest_send");
    vm.interpret_source(
        main,
        "class C {\n  sum(*args: PositionalPack<Dynamic>) -> Int { return args.size }\n}\nlet c = C()\n",
    )
    .expect("rest method should install");
    let receiver = vm.heap.module(main).get(vm.interner.intern("c")).expect("receiver should exist");
    let selector = vm.get_or_intern("sum(_,_)");
    let result = vm
        .send_dynamic(receiver, selector, &[Value::int(1), Value::int(2)])
        .expect("reflective rest send should resolve");
    assert_eq!(result, Value::int(2));
}

#[test]
fn positional_spread_of_non_iterable_has_structured_boundary() {
    // Bootstrap and traceback paths currently exceed the test harness's
    // default worker stack when this runtime error unwinds through core.telos.
    // Keep the regression itself isolated without weakening production logic.
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let error = run_source(
                r#"
1.target(*1)
"#,
            )
            .expect_err("non-Iterate * operand must not fall through to dNU");
            assert!(
                error.contains("* expansion requires Tuple, Unit, or an iterable value; got int"),
                "unexpected error: {error}"
            );
        })
        .expect("spawn isolated stack")
        .join()
        .expect("non-Iterate regression thread");
}

#[test]
fn canonical_lowering_rejects_non_iterable_spread_without_selector_fallback() {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(
        r#"
class Receiver {
  target(_ value: Int) -> Int { return value }
}
let receiver = Receiver()
receiver.target(*1)
"#,
    )))
    .expect("known invalid spread remains a runtime boundary");
    let mut vm = VM::new();
    let error = vm.run_compiled(&program).expect_err("canonical lowering must fail closed");
    assert!(
        error.to_string().contains("* expansion requires Tuple, Unit, or an iterable value; got int"),
        "unexpected error: {error}"
    );
}

#[test]
fn canonical_lowering_executes_selected_iterable_requirements() {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(
        r#"
class Receiver {
  collect(*values: PositionalPack<Dynamic>) -> Int { return values.size }
}
let result = Receiver().collect(*(1..=3))
"#,
    )))
    .expect("canonical Iterate spread should compile");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("canonical Iterate spread should execute");
}

#[test]
fn canonical_spreads_execute_blanket_iterate_for_packs_lists_and_arrays() {
    let package = tempfile::tempdir().expect("temporary package");
    std::fs::write(package.path().join(".telos"), "expose .main\n").expect("package manifest");
    std::fs::write(
        package.path().join("main.telos"),
        r#"
from universe.iteration import Iter

class Counter {
  mut _next: Int
  init Self(_ start: Int) { _next = start }
  next -> Option<Int> {
    if _next <= 0 { return None }
    let value = _next
    _next = _next - 1
    Some(value)
  }
}

impl Iter for Counter { type Item = Int }

class Receiver {
  collect(*values: Dynamic) -> Int { return values.size }
}

let packed = Receiver().collect(*((0..).iter.take(3)), *Counter(2))
let list: List<Number> = [*((0..).iter.take(3)), *Counter(2)]
let array: Array<Number> = [*((0..).iter.take(3)), *Counter(2)]
let listSize = list.size
let arraySize = array.size
"#,
    )
    .expect("package source");
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Package(package.path().to_path_buf())).expect("blanket Iterate spreads should compile");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("blanket Iterate spreads should execute");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    for name in ["packed", "listSize", "arraySize"] {
        let symbol = vm.interner.find(name).expect("result symbol");
        assert_eq!(vm.heap.module(module).get(symbol).and_then(Value::as_int), Some(5), "{name}");
    }
}

#[test]
fn intrinsic_tuple_facade_reuses_the_preinstalled_runtime_class() {
    let mut vm = VM::new();
    let module_id = ModuleId::universe(ModulePath::from_components(
        ["tuple"]
            .into_iter()
            .map(|part| ModuleComponent::from_identifier(part).expect("valid module component"))
            .collect::<Vec<_>>(),
    ));
    let module = vm.module_registry.get(&module_id).expect("Tuple source module is materialized").object;
    let before = vm.universe_global(&["tuple"], "Tuple").expect("Tuple is bootstrapped");
    let declaration = DeclarationId::new(module_id.clone(), "Tuple".into());
    let mut lowering = ModuleLoweringSemantics::new(module_id);
    lowering.intrinsic_runtime_facades = vec![IntrinsicRuntimeFacadeLoweringSpec {
        declaration,
        owner: IntrinsicRuntimeOwner::Tuple,
    }]
    .into_boxed_slice();
    vm.heap.module_mut(module).lowering = Some(Arc::new(lowering));

    // Recompile a replacement to exercise the compiler path after canonical
    // Universe bootstrap has already loaded the Tuple source facade.
    let closure = vm
        .compile_closure_as(module, "intrinsic data Tuple<***Es>(***Es)\n", UnitKind::Repl)
        .expect("intrinsic Tuple facade compiles against its existing owner");
    let code = &vm.heap.closure(closure).callable.chunk.code;
    assert!(
        !code
            .iter()
            .any(|op| matches!(op, telos_core::bytecode::Bytecode::Data(_) | telos_core::bytecode::Bytecode::FinalizeData(_)))
    );
    vm.run_cell(module, closure).expect("facade rebind executes");
    let after = vm.universe_global(&["tuple"], "Tuple").expect("Tuple binding remains present");
    assert_eq!(after, before, "the source facade must reuse the canonical runtime class object");
}

#[test]
fn intrinsic_record_facade_reuses_the_preinstalled_runtime_class() {
    let mut vm = VM::new();
    let module_id = ModuleId::universe(ModulePath::from_components(
        ["record"]
            .into_iter()
            .map(|part| ModuleComponent::from_identifier(part).expect("valid module component"))
            .collect::<Vec<_>>(),
    ));
    let module = vm.module_registry.get(&module_id).expect("Record source module is materialized").object;
    let before = vm.universe_global(&["record"], "Record").expect("Record is bootstrapped");
    let declaration = DeclarationId::new(module_id.clone(), "Record".into());
    let mut lowering = ModuleLoweringSemantics::new(module_id);
    lowering.intrinsic_runtime_facades = vec![IntrinsicRuntimeFacadeLoweringSpec {
        declaration,
        owner: IntrinsicRuntimeOwner::Record,
    }]
    .into_boxed_slice();
    vm.heap.module_mut(module).lowering = Some(Arc::new(lowering));

    let closure = vm
        .compile_closure_as(module, "intrinsic data Record<**Fs> { **Fs }\n", UnitKind::Repl)
        .expect("intrinsic Record facade compiles against its existing owner");
    let code = &vm.heap.closure(closure).callable.chunk.code;
    assert!(
        !code
            .iter()
            .any(|op| matches!(op, telos_core::bytecode::Bytecode::Data(_) | telos_core::bytecode::Bytecode::FinalizeData(_)))
    );
    vm.run_cell(module, closure).expect("Record facade rebind executes");
    let after = vm.universe_global(&["record"], "Record").expect("Record binding remains present");
    assert_eq!(after, before, "the source facade must reuse the canonical runtime Record class object");
}

#[test]
fn intrinsic_structural_data_without_facade_semantics_fails_closed() {
    let mut vm = VM::new();
    let module_id = ModuleId::universe(ModulePath::from_components(
        ["tuple"]
            .into_iter()
            .map(|part| ModuleComponent::from_identifier(part).expect("valid module component"))
            .collect::<Vec<_>>(),
    ));
    let module = vm.module_registry.get(&module_id).expect("Tuple source module is materialized").object;
    vm.heap.module_mut(module).lowering = Some(Arc::new(ModuleLoweringSemantics::new(module_id)));

    let error = vm
        .compile_closure_as(module, "intrinsic data Tuple<***Es>(***Es)\n", UnitKind::Repl)
        .expect_err("missing semantic owner product must not trigger name-based runtime-owner guessing");
    assert!(
        error.to_string().contains("no formal lowering semantics"),
        "expected missing generic lowering to fail closed, got: {error}"
    );
}

#[test]
fn intrinsic_data_with_generic_semantics_uses_generic_enum_and_product_lowering() {
    let mut vm = VM::new();
    let module = vm.create_module("intrinsic_generic_lowering", "<test>");
    let module_id = vm.heap.module(module).id.clone();
    let enum_owner = DeclarationId::new(module_id.clone(), "GenericChoice".into());
    let data_owner = DeclarationId::new(module_id.clone(), "GenericProduct".into());
    let mut lowering = ModuleLoweringSemantics::new(module_id);
    lowering.enums = vec![EnumLoweringSpec {
        owner: enum_owner,
        representation: telos_core::adt::RuntimeAdtRepresentation::General,
        variants: Box::new([]),
    }]
    .into_boxed_slice();
    lowering.data_decls = vec![DataDeclarationLoweringSpec {
        owner: data_owner,
        layout: None,
        components: Box::new([]),
    }]
    .into_boxed_slice();
    vm.heap.module_mut(module).lowering = Some(Arc::new(lowering));

    let closure = vm
        .compile_closure_as(
            module,
            "intrinsic data GenericChoice {\n  First\n  Second\n}\nintrinsic data GenericProduct()\n",
            UnitKind::Repl,
        )
        .expect("generic semantic products should lower intrinsic enum and product declarations");
    let code = &vm.heap.closure(closure).callable.chunk.code;
    assert!(code.iter().any(|op| matches!(op, telos_core::bytecode::Bytecode::Enum(_))));
    assert!(code.iter().any(|op| matches!(op, telos_core::bytecode::Bytecode::Data(_))));
}

// --- Duplicate Selector Checks ---

#[test]
fn test_subscript_getter_and_setter_do_not_trigger_duplicate_selector() {
    let src = r#"
class Container {
  _items

  init Self() {
    _items = Map()
  }
  [_ key: Int] -> Int {
    return _items[key]
  }
  [_ key: Int]=(_ val: Int) -> Unit {
    _items[key] = val
  }
}

let c = Container()
c[10] = 42
let result = c[10]
"#;
    let res = eval_source(src, "result");
    assert!(
        res.is_ok(),
        "subscript getter and setter must not trigger duplicate selector warning/error: {:?}",
        res.err()
    );
    assert_eq!(res.unwrap(), Value::int(42));
}

#[test]
fn test_duplicate_subscript_getters_rejected() {
    let src = r#"
class Foo {
  [_ index: Int] -> Int = 1
  [_ key: Int] -> Int = 2
}
"#;
    let res = run_source(src);
    assert!(res.is_err(), "duplicate subscript getters must trigger duplicate selector error");
    let err = res.unwrap_err();
    assert!(err.contains("class.duplicate_selector"), "expected class.duplicate_selector error, got: {err}");
}

#[test]
fn test_duplicate_subscript_setters_rejected() {
    let src = r#"
class Foo {
  [_ index: Int]=(_ v1: Dynamic) -> Unit { }
  [_ key: Int]=(_ v2: Dynamic) -> Unit { }
}
"#;
    let res = run_source(src);
    assert!(res.is_err(), "duplicate subscript setters must trigger duplicate selector error");
    let err = res.unwrap_err();
    assert!(err.contains("class.duplicate_selector"), "expected class.duplicate_selector error, got: {err}");
}

#[test]
fn test_duplicate_method_getters_rejected() {
    let src = r#"
class Foo {
  bar() -> Int { return 1 }
  bar() -> Int { return 2 }
}
"#;
    let res = run_source(src);
    assert!(res.is_err(), "duplicate method getters must trigger duplicate selector error");
    let err = res.unwrap_err();
    assert!(err.contains("class.duplicate_selector"), "expected class.duplicate_selector error, got: {err}");
}

#[test]
fn test_duplicate_method_setters_rejected() {
    let src = r#"
class Foo {
  bar=(_ v1) { }
  bar=(_ v2) { }
}
"#;
    let res = run_source(src);
    assert!(res.is_err(), "duplicate method setters must trigger duplicate selector error");
    let err = res.unwrap_err();
    assert!(err.contains("class.duplicate_selector"), "expected class.duplicate_selector error, got: {err}");
}

// --- Dispatch Tests for New Method Signatures ---

#[test]
fn test_dispatch_labeled_method_and_shorthand() {
    let src = r#"
class Calculator {
  add(_ base: Int, to val: Int) -> Int {
    return base + val
  }
  compute(multiplier mult: Int, offset: Int) -> Int {
    return mult * 10 + offset
  }
}

let calc = Calculator()
let r1 = calc.add(10, to: 20)
let r2 = calc.compute(multiplier: 3, offset: 5)
"#;
    let res1 = eval_source(src, "r1");
    assert_eq!(res1.unwrap(), Value::int(30));

    let res2 = eval_source(src, "r2");
    assert_eq!(res2.unwrap(), Value::int(35));
}

#[test]
fn test_dispatch_setter_name_put_value() {
    let src = r#"
class Box {
  _val
  val -> Int = _val
  val=(_ v) {
    _val = v
  }
}

let b = Box()
b.val = 99
let r = b.val
"#;
    let res = eval_source(src, "r");
    assert_eq!(res.unwrap(), Value::int(99));
}

#[test]
fn test_dispatch_subscript_getter_and_setter() {
    let src = r#"
class Storage {
  _m

  init Self() {
    _m = Map()
  }
  [_ k: Int] -> Int {
    return _m[k]
  }
  [_ k: Int]=(_ v: Int) -> Unit {
    _m[k] = v
  }
}

let s = Storage()
s[100] = 777
let r = s[100]
"#;
    let res = eval_source(src, "r");
    assert_eq!(res.unwrap(), Value::int(777));
}

// --- Access-control coverage ---

#[test]
fn private_member_allows_defining_class_and_rejects_external_call() {
    let ok = eval_source(
        "class Vault {\n  private secret -> Int = 42\n  reveal -> Int = secret\n}\nlet result = Vault().reveal\n",
        "result",
    );
    assert_eq!(ok.unwrap(), Value::int(42));

    let err = run_source("class Vault {\n  private secret -> Int = 42\n}\nVault().secret\n").unwrap_err();
    assert!(err.contains("member.private_access"), "unexpected error: {err}");
}

#[test]
fn protected_member_allows_subclass_and_rejects_external_call() {
    let ok = eval_source(
        "class Base {\n  protected secret -> Int = 42\n}\nclass Child is Base {\n  reveal -> Int = secret\n}\nlet result = Child().reveal\n",
        "result",
    );
    assert_eq!(ok.unwrap(), Value::int(42));

    let err = run_source("class Base {\n  protected secret -> Int = 42\n}\nBase().secret\n").unwrap_err();
    assert!(err.contains("member.protected_access"), "unexpected error: {err}");
}

#[test]
fn private_subscript_enforces_visibility() {
    let err = run_source("class SecretList {\n  private [_ index: Int] -> Int { return index }\n}\nSecretList()[0]\n").unwrap_err();
    assert!(err.contains("member.private_access"), "unexpected error: {err}");
}

#[test]
fn reflection_cannot_bypass_private_visibility() {
    let source = r#"
from universe.message import Message
from universe.selector import Selector
from universe.pack import Pack

class Vault {
  init Self() {}
  private secret(_ value: Int) -> Int { value }
}
let vault = Vault()
let msg = Message<Selector, Pack<Int>, Int>(for: Selector.parse("secret(_)").unwrap, with: Pack(42)).unwrap
msg.send(to: vault)
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "reflectionprivate",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("checked Message fixture compiles");
    let mut vm = crate::vm_support::universe_vm();
    let err = vm.run_compiled(&program).expect_err("Message must not acquire private authority");
    assert!(err.to_string().contains("member.private_access"), "unexpected error: {err}");
}

#[test]
fn primitive_and_intrinsic_metadata_are_universe_only() {
    let attribute = "primitive";
    let source = format!("class C {{ @{attribute} foo() -> Int = 1 }}\n");
    let err = run_source(&source).expect_err("metadata attributes must be rejected outside Universe");
    assert!(err.contains("attr.universe_only"), "unexpected error for @{attribute}: {err}");
}

#[test]
fn ordinary_source_rejects_retired_selector_namespace() {
    let err = run_source("List()._$at(0)\n").unwrap_err();
    assert!(err.contains("Invalid token"), "unexpected error: {err}");
}

/// Runs `src` as the main module, marking it as a privileged Universe module when requested.
fn run_source_as(src: &str, privileged: bool) -> Result<(), String> {
    let mut interp = Interpreter::new();
    let main = interp.vm.create_module("main", "<test>");
    if privileged {
        interp.vm.privileged_modules.insert(main);
    }
    interp.vm.interpret_source(main, src).map_err(|e| e.to_string())
}

#[test]
fn bodyless_intrinsic_member_creates_no_runtime_method_in_privileged_universe() {
    // TDR-0103 §1: the Universe `intrinsic` facade is compiler-owned and has no
    // runtime Method, so a privileged module must compile it without a binding.
    run_source_as("class Facade {\n  intrinsic probe() -> Int\n}\n", true).expect("privileged intrinsic facade must compile");
}

#[test]
fn bodyless_intrinsic_member_is_rejected_in_user_modules() {
    let err = run_source_as("class Facade {\n  intrinsic probe() -> Int\n}\n", false).expect_err("user intrinsic members need a binding");
    assert!(err.contains("probe"), "unexpected error: {err}");
}
