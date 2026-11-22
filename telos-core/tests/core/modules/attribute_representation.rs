use std::fs;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;
use tempfile::TempDir;

fn compile_and_run_single(source: &str) -> (VM, Value, TempDir) {
    let temp = TempDir::new().expect("temporary project");
    let src_dir = temp.path().join("src");
    fs::create_dir_all(&src_dir).expect("create source directory");
    fs::write(
        temp.path().join("Archon.toml"),
        "[package]\nname = \"attr_repr_test\"\nnamespace = \"attr_repr_test\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"attr_repr_test\"\nentry = \"attr_repr_test.main\"\n",
    )
    .expect("write manifest");
    fs::write(src_dir.join(".telos"), "expose .main\n").expect("write package root");
    fs::write(src_dir.join("main.telos"), source).expect("write main source");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(temp.path().to_path_buf()))
        .unwrap_or_else(|err| panic!("failed to compile attribute representation fixture:\n{err:#?}"));
    let mut vm = VM::new();
    vm.run_compiled(&program)
        .unwrap_or_else(|err| panic!("failed to run attribute representation fixture:\n{err:#?}"));
    let module_id = program
        .modules
        .keys()
        .find(|module| module.path.to_string() == "main")
        .expect("main module");
    let module_obj = vm.module_registry.get(module_id).expect("registered main module").object;
    (vm, Value::obj(module_obj), temp)
}

fn export_int(vm: &mut VM, module_obj: Value, name: &str) -> Option<i64> {
    let key = vm.interner.intern(name);
    let module = vm.heap.module(module_obj.as_obj().expect("module object"));
    module.get(key).and_then(|value| value.as_int())
}

fn export_bool(vm: &mut VM, module_obj: Value, name: &str) -> Option<bool> {
    let key = vm.interner.intern(name);
    let module = vm.heap.module(module_obj.as_obj().expect("module object"));
    module.get(key).and_then(|value| value.as_bool())
}

fn export_string(vm: &mut VM, module_obj: Value, name: &str) -> Option<String> {
    let key = vm.interner.intern(name);
    let value = vm.heap.module(module_obj.as_obj().expect("module object")).get(key)?;
    Some(vm.heap.string(value.as_obj().expect("string object")).as_str().to_string())
}

fn send(vm: &mut VM, receiver: Value, selector: &str, args: &[Value]) -> Value {
    let sel = vm.interner.intern(selector);
    vm.send_dynamic(receiver, sel, args)
        .unwrap_or_else(|err| panic!("send `{selector}` failed: {err}"))
}

#[test]
fn represented_class_instance_static_and_inherited_fields_route_through_representation() {
    let (mut vm, module, _temp) = compile_and_run_single(
        r#"
from universe.attribute import (
  Attribute,
  LayoutContext,
  LayoutDerive,
  StorageCell,
  StorageRepresentation,
  StorageTarget,
)

class Stats {
  mut Self.initCalls: Int = 0
  mut Self.readCalls: Int = 0
  mut Self.writeCalls: Int = 0
}

export data Offset(bias: Int)
impl Attribute for Offset {}

impl StorageRepresentation<Int> for Offset {
  type Physical = Int
  initialize(_ logical: Int) -> Int {
    Stats.initCalls = Stats.initCalls + 1
    logical + bias
  }
  read(_ cell: StorageCell<Int>) -> Int {
    Stats.readCalls = Stats.readCalls + 1
    cell.load - bias
  }
  write(_ cell: StorageCell<Int>, _ value: Int) -> Unit {
    Stats.writeCalls = Stats.writeCalls + 1
    cell.store(value + bias)
  }
}

impl<R> LayoutDerive<R, StorageTarget<R, Int>> for Offset {
  deriveLayout(
    _ target: StorageTarget<R, Int>,
    _ context: LayoutContext<R, StorageTarget<R, Int>>,
  ) -> Unit {
    let kept = context.represent(target, using: self)
  }
}

base class Counter {
  @Offset(bias: 100)
  mut _count: Int

  @Offset(bias: 500)
  _fixed: Int

  @Offset(bias: 1000)
  mut _uninit: Int

  @Offset(bias: 10)
  mut Self._globalCount: Int = 7

  init Self(start: Int, fixed: Int) {
    _count = start
    _fixed = fixed
  }

  init Self.uninitializedOnly() {
    _fixed = 0
  }

  getCount -> Int = _count
  setCount(_ next: Int) -> Unit { _count = next }
  getFixed -> Int = _fixed
  getUninit -> Int = _uninit
  Self.getGlobal -> Int = _globalCount
  Self.setGlobal(_ next: Int) -> Unit { _globalCount = next }
}

class DerivedCounter is Counter {
  init Self(start: Int) { super(start: start, fixed: 99) }
  bump(_ delta: Int) -> Int {
    _count = _count + delta
    _count
  }
}

let c = Counter(start: 12, fixed: 44)
let initialRead = c.getCount
let fixedRead = c.getFixed
let initsAfterC = Stats.initCalls
let readsAfterC = Stats.readCalls
let writesAfterC = Stats.writeCalls

c.setCount(25)
let updatedRead = c.getCount
let writesAfterUpdate = Stats.writeCalls

let d = DerivedCounter(start: 3)
let inheritedAfterBump = d.bump(5)
let inheritedFixed = d.getFixed

let globalInitial = Counter.getGlobal
Counter.setGlobal(77)
let globalUpdated = Counter.getGlobal

let uninitInstanceFailed = || {
  let u = Counter.uninitializedOnly()
  let v = u.getUninit
  false
}.on(Error) |_| { true }

export initialRead, fixedRead, initsAfterC, readsAfterC, writesAfterC
export updatedRead, writesAfterUpdate, inheritedAfterBump, inheritedFixed
export globalInitial, globalUpdated
export uninitInstanceFailed
"#,
    );

    assert_eq!(export_int(&mut vm, module, "initialRead"), Some(12));
    assert_eq!(export_int(&mut vm, module, "fixedRead"), Some(44));
    // Counter._globalCount (1) + c._count (1) + c._fixed (1) = 3
    assert_eq!(export_int(&mut vm, module, "initsAfterC"), Some(3));
    assert_eq!(export_int(&mut vm, module, "readsAfterC"), Some(2));
    assert_eq!(export_int(&mut vm, module, "writesAfterC"), Some(0));
    assert_eq!(export_int(&mut vm, module, "updatedRead"), Some(25));
    assert_eq!(export_int(&mut vm, module, "writesAfterUpdate"), Some(1));
    assert_eq!(export_int(&mut vm, module, "inheritedAfterBump"), Some(8));
    assert_eq!(export_int(&mut vm, module, "inheritedFixed"), Some(99));
    assert_eq!(export_int(&mut vm, module, "globalInitial"), Some(7));
    assert_eq!(export_int(&mut vm, module, "globalUpdated"), Some(77));
    assert_eq!(export_bool(&mut vm, module, "uninitInstanceFailed"), Some(true));
}

#[test]
fn represented_generic_class_field_with_physical_list_survives_forced_gc() {
    let (mut vm, module, _temp) = compile_and_run_single(
        r#"
from universe.attribute import (
  Attribute,
  LayoutContext,
  LayoutDerive,
  StorageCell,
  StorageRepresentation,
  StorageTarget,
)

export data Boxed()
impl Attribute for Boxed {}

impl<T> StorageRepresentation<T> for Boxed {
  type Physical = List<T>
  initialize(_ logical: T) -> List<T> = [logical]
  read(_ cell: StorageCell<List<T>>) -> T = cell.load.at(0)
  write(_ cell: StorageCell<List<T>>, _ value: T) -> Unit {
    cell.store([value])
  }
}

impl<T> LayoutDerive<Vault<T>, StorageTarget<Vault<T>, T>> for Boxed {
  deriveLayout(
    _ target: StorageTarget<Vault<T>, T>,
    _ context: LayoutContext<Vault<T>, StorageTarget<Vault<T>, T>>,
  ) -> Unit {
    let kept = context.represent(target, using: self)
  }
}

export class Vault<T> {
  @Boxed
  mut _value: T

  init Self(_ value: T) { _value = value }
  get -> T = _value
  set(_ next: T) -> Unit { _value = next }
}

let stringVault = Vault<String>("alpha")
let intVault = Vault<Int>(42)
export stringVault, intVault
"#,
    );

    vm.force_gc();

    let sv_key = vm.interner.intern("stringVault");
    let iv_key = vm.interner.intern("intVault");
    let module_obj = module.as_obj().unwrap();
    let sv = vm.heap.module(module_obj).get(sv_key).unwrap();
    let iv = vm.heap.module(module_obj).get(iv_key).unwrap();

    let first = send(&mut vm, sv, "get", &[]);
    assert_eq!(vm.heap.string(first.as_obj().unwrap()).as_str(), "alpha");

    let first_int = send(&mut vm, iv, "get", &[]);
    assert_eq!(first_int.as_int(), Some(42));

    let beta = Value::obj(vm.heap.alloc_string("beta".to_string()));
    send(&mut vm, sv, "set(_)", &[beta]);
    vm.force_gc();

    let second = send(&mut vm, sv, "get", &[]);
    assert_eq!(vm.heap.string(second.as_obj().unwrap()).as_str(), "beta");
}

#[test]
fn represented_data_preserves_logical_equality_identity_hash_patterns_and_physical_gc() {
    let (mut vm, module, _temp) = compile_and_run_single(
        r#"
from universe.attribute import (
  Attribute,
  DataComponentTarget,
  LayoutContext,
  LayoutDerive,
  StorageCell,
  StorageRepresentation,
)

export data Code()
impl Attribute for Code {}

impl StorageRepresentation<String> for Code {
  type Physical = Float
  initialize(_ logical: String) -> Float {
    if logical === "alpha" { 1.5 } else { if logical === "beta" { 2.5 } else { 99.5 } }
  }
  read(_ cell: StorageCell<Float>) -> String {
    let raw = cell.load
    if raw == 1.5 { "alpha" } else { if raw == 2.5 { "beta" } else { "other" } }
  }
  write(_ cell: StorageCell<Float>, _ value: String) -> Unit {
    if value === "alpha" { cell.store(1.5) } else { if value === "beta" { cell.store(2.5) } else { cell.store(99.5) } }
  }
}

impl<D> LayoutDerive<D, DataComponentTarget<D, String>> for Code {
  deriveLayout(
    _ target: DataComponentTarget<D, String>,
    _ context: LayoutContext<D, DataComponentTarget<D, String>>,
  ) -> Unit {
    let kept = context.representComponent(target, using: self)
  }
}

export data Boxed()
impl Attribute for Boxed {}

impl<T> StorageRepresentation<T> for Boxed {
  type Physical = List<T>
  initialize(_ logical: T) -> List<T> = [logical]
  read(_ cell: StorageCell<List<T>>) -> T = cell.load.at(0)
  write(_ cell: StorageCell<List<T>>, _ value: T) -> Unit { cell.store([value]) }
}

impl<D, T> LayoutDerive<D, DataComponentTarget<D, T>> for Boxed {
  deriveLayout(
    _ target: DataComponentTarget<D, T>,
    _ context: LayoutContext<D, DataComponentTarget<D, T>>,
  ) -> Unit {
    let kept = context.representComponent(target, using: self)
  }
}

data ForwardBox(@Code _ tag: String)

data Mixed<T>(
  @Code _ code: String,
  @Boxed _ item: T,
  _ plain: Int,
)

data Holder {
  Wrap(_ value: ForwardBox)
  Empty
}

let fa = ForwardBox("alpha")
let fb = ForwardBox("alpha")
let fc = ForwardBox("beta")

let forwardEq = fa == fb
let forwardNeq = fa != fc
let forwardSame = fa === fb
let forwardDiffSame = not (fa === fc)
let forwardRead = fa.tag
let forwardMatch = match Holder::Wrap(fc) {
  Wrap(b) => b.tag
  Empty => "none"
}

let m1 = Mixed<Int>("alpha", 42, 7)
let m2 = Mixed<Int>("alpha", 42, 7)
let m3 = Mixed<Int>("beta", 42, 7)
let mixedEq = m1 == m2
let mixedNeq = m1 != m3
let mixedSame = m1 === m2
let mixedCode = m1.code
let mixedItem = m1.item
let mixedPlain = m1.plain
let mixedMatch = match (m3, 1) {
  (x, n) => x.code + ":" + x.item.toString + ":" + x.plain.toString + ":" + n.toString
}
let ms = Mixed<String>("beta", "kept-across-gc", 9)

export forwardEq, forwardNeq, forwardSame, forwardDiffSame, forwardRead, forwardMatch
export mixedEq, mixedNeq, mixedSame, mixedCode, mixedItem, mixedPlain, mixedMatch
export fa, fb, fc, m1, m2, m3, ms
"#,
    );

    assert_eq!(export_bool(&mut vm, module, "forwardEq"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "forwardNeq"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "forwardSame"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "forwardDiffSame"), Some(true));
    assert_eq!(export_string(&mut vm, module, "forwardRead").as_deref(), Some("alpha"));
    assert_eq!(export_string(&mut vm, module, "forwardMatch").as_deref(), Some("beta"));

    assert_eq!(export_bool(&mut vm, module, "mixedEq"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "mixedNeq"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "mixedSame"), Some(true));
    assert_eq!(export_string(&mut vm, module, "mixedCode").as_deref(), Some("alpha"));
    assert_eq!(export_int(&mut vm, module, "mixedItem"), Some(42));
    assert_eq!(export_int(&mut vm, module, "mixedPlain"), Some(7));
    assert_eq!(export_string(&mut vm, module, "mixedMatch").as_deref(), Some("beta:42:7:1"));

    let module_obj = module.as_obj().unwrap();
    let get_export = |vm: &mut VM, name: &str| {
        let key = vm.interner.intern(name);
        vm.heap.module(module_obj).get(key).unwrap()
    };
    let fa_val = get_export(&mut vm, "fa");
    let fb_val = get_export(&mut vm, "fb");
    let fc_val = get_export(&mut vm, "fc");
    let m1_val = get_export(&mut vm, "m1");
    let m2_val = get_export(&mut vm, "m2");
    let m3_val = get_export(&mut vm, "m3");
    let ms_val = get_export(&mut vm, "ms");

    let h_fa = telos_core::primitive::object::object_hash(&mut vm, &fa_val, &[]).unwrap();
    let h_fb = telos_core::primitive::object::object_hash(&mut vm, &fb_val, &[]).unwrap();
    let h_fc = telos_core::primitive::object::object_hash(&mut vm, &fc_val, &[]).unwrap();
    assert_eq!(h_fa, h_fb);
    assert_ne!(h_fa, h_fc);

    let h_m1 = telos_core::primitive::object::object_hash(&mut vm, &m1_val, &[]).unwrap();
    let h_m2 = telos_core::primitive::object::object_hash(&mut vm, &m2_val, &[]).unwrap();
    let h_m3 = telos_core::primitive::object::object_hash(&mut vm, &m3_val, &[]).unwrap();
    assert_eq!(h_m1, h_m2);
    assert_ne!(h_m1, h_m3);

    // Bidirectional GC & physical slot representation verification:
    // ForwardBox(@Code _ tag: String) stores Physical = Float (unboxed Float64 slot).
    let fa_layout_id = vm.heap.as_data(fa_val.as_obj().unwrap()).unwrap().storage.layout_id();
    let fa_layout = vm.heap.product_layouts.get(fa_layout_id).unwrap();
    assert_eq!(fa_layout.components.len(), 1);
    assert_eq!(
        fa_layout.components[0].repr,
        telos_core::product::ProductSlotRepr::Float64,
        "String logical component with Physical = Float must use unboxed Float64 physical slot"
    );
    // Mixed<String>(@Code String, @Boxed String, Int) stores (Float64, Value[List<String>], Value[Int]).
    let ms_layout_id = vm.heap.as_data(ms_val.as_obj().unwrap()).unwrap().storage.layout_id();
    let ms_layout = vm.heap.product_layouts.get(ms_layout_id).unwrap();
    assert_eq!(ms_layout.components.len(), 3);
    assert_eq!(ms_layout.components[0].repr, telos_core::product::ProductSlotRepr::Float64);
    assert_eq!(ms_layout.components[1].repr, telos_core::product::ProductSlotRepr::Value);
    assert_eq!(ms_layout.components[2].repr, telos_core::product::ProductSlotRepr::Value);

    vm.force_gc();

    let fa = get_export(&mut vm, "fa");
    let m1 = get_export(&mut vm, "m1");
    let ms = get_export(&mut vm, "ms");

    let tag_val = send(&mut vm, fa, "tag", &[]);
    assert_eq!(vm.heap.string(tag_val.as_obj().unwrap()).as_str(), "alpha");
    let item_val = send(&mut vm, m1, "item", &[]);
    assert_eq!(item_val.as_int(), Some(42));
    let ms_item_val = send(&mut vm, ms, "item", &[]);
    assert_eq!(vm.heap.string(ms_item_val.as_obj().unwrap()).as_str(), "kept-across-gc");
}

#[test]
fn storage_cell_enforces_load_only_and_revokes_after_exit_and_unwind() {
    let (mut vm, module, _temp) = compile_and_run_single(
        r#"
from universe.attribute import (
  Attribute,
  LayoutContext,
  LayoutDerive,
  StorageCell,
  StorageRepresentation,
  StorageTarget,
)

class Escape {
  mut Self.leakedCell: Option<StorageCell<Int>> = Option<StorageCell<Int>>::None
}

export data StoreInRead()
impl Attribute for StoreInRead {}

impl StorageRepresentation<Int> for StoreInRead {
  type Physical = Int
  initialize(_ logical: Int) -> Int = logical
  read(_ cell: StorageCell<Int>) -> Int {
    cell.store(99)
    cell.load
  }
  write(_ cell: StorageCell<Int>, _ value: Int) -> Unit { cell.store(value) }
}

impl<R> LayoutDerive<R, StorageTarget<R, Int>> for StoreInRead {
  deriveLayout(
    _ target: StorageTarget<R, Int>,
    _ context: LayoutContext<R, StorageTarget<R, Int>>,
  ) -> Unit {
    let kept = context.represent(target, using: self)
  }
}

export data LeakOnExit()
impl Attribute for LeakOnExit {}

impl StorageRepresentation<Int> for LeakOnExit {
  type Physical = Int
  initialize(_ logical: Int) -> Int = logical
  read(_ cell: StorageCell<Int>) -> Int {
    Escape.leakedCell = Some(cell)
    cell.load
  }
  write(_ cell: StorageCell<Int>, _ value: Int) -> Unit {
    Escape.leakedCell = Some(cell)
    cell.store(value)
  }
}

impl<R> LayoutDerive<R, StorageTarget<R, Int>> for LeakOnExit {
  deriveLayout(
    _ target: StorageTarget<R, Int>,
    _ context: LayoutContext<R, StorageTarget<R, Int>>,
  ) -> Unit {
    let kept = context.represent(target, using: self)
  }
}

export data LeakOnThrow()
impl Attribute for LeakOnThrow {}

impl StorageRepresentation<Int> for LeakOnThrow {
  type Physical = Int
  initialize(_ logical: Int) -> Int = logical
  read(_ cell: StorageCell<Int>) -> Int {
    Escape.leakedCell = Some(cell)
    throw Error("abort read")
  }
  write(_ cell: StorageCell<Int>, _ value: Int) -> Unit {
    Escape.leakedCell = Some(cell)
    throw Error("abort write")
  }
}

impl<R> LayoutDerive<R, StorageTarget<R, Int>> for LeakOnThrow {
  deriveLayout(
    _ target: StorageTarget<R, Int>,
    _ context: LayoutContext<R, StorageTarget<R, Int>>,
  ) -> Unit {
    let kept = context.represent(target, using: self)
  }
}

class Holder {
  @StoreInRead
  _badRead: Int

  @LeakOnExit
  mut _exitLeak: Int

  @LeakOnThrow
  mut _throwLeak: Int

  init Self() {
    _badRead = 10
    _exitLeak = 20
    _throwLeak = 30
  }

  triggerBadRead -> Int = _badRead
  triggerReadExit -> Int = _exitLeak
  triggerWriteExit(_ v: Int) -> Unit { _exitLeak = v }
  triggerReadThrow -> Int = _throwLeak
  triggerWriteThrow(_ v: Int) -> Unit { _throwLeak = v }
}

let h = Holder()

let storeInReadRejected = || {
  let v = h.triggerBadRead
  false
}.on(Error) |_| { true }

let rExit = h.triggerReadExit
let escapedReadLoadRejected = || {
  match Escape.leakedCell {
    Some(cell) => {
      let v = cell.load
      false
    }
    None => false
  }
}.on(Error) |_| { true }

Escape.leakedCell = None
h.triggerWriteExit(55)
let escapedWriteStoreRejected = || {
  match Escape.leakedCell {
    Some(cell) => {
      cell.store(66)
      false
    }
    None => false
  }
}.on(Error) |_| { true }

Escape.leakedCell = None
let ignoredReadThrow = || { let v = h.triggerReadThrow; 0 }.on(Error) |_| { 0 }
let unwoundReadLoadRejected = || {
  match Escape.leakedCell {
    Some(cell) => {
      let v = cell.load
      false
    }
    None => false
  }
}.on(Error) |_| { true }

Escape.leakedCell = None
let ignoredWriteThrow = || { h.triggerWriteThrow(77); 0 }.on(Error) |_| { 0 }
let unwoundWriteStoreRejected = || {
  match Escape.leakedCell {
    Some(cell) => {
      cell.store(88)
      false
    }
    None => false
  }
}.on(Error) |_| { true }

export storeInReadRejected
export escapedReadLoadRejected, escapedWriteStoreRejected
export unwoundReadLoadRejected, unwoundWriteStoreRejected
"#,
    );

    assert_eq!(export_bool(&mut vm, module, "storeInReadRejected"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "escapedReadLoadRejected"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "escapedWriteStoreRejected"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "unwoundReadLoadRejected"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "unwoundWriteStoreRejected"), Some(true));
}

#[test]
fn represented_data_declared_before_attribute_and_representation_impl_executes() {
    let (mut vm, module, _temp) = compile_and_run_single(
        r#"
from universe.attribute import (
  Attribute,
  DataComponentTarget,
  LayoutContext,
  LayoutDerive,
  StorageCell,
  StorageRepresentation,
)

data EarlyBox(@LateCode _ tag: String)

export data LateCode()
impl Attribute for LateCode {}

impl StorageRepresentation<String> for LateCode {
  type Physical = Int
  initialize(_ logical: String) -> Int {
    if logical === "alpha" { 10 } else { 20 }
  }
  read(_ cell: StorageCell<Int>) -> String {
    if cell.load == 10 { "alpha" } else { "other" }
  }
  write(_ cell: StorageCell<Int>, _ value: String) -> Unit {
    if value === "alpha" { cell.store(10) } else { cell.store(20) }
  }
}

impl<D> LayoutDerive<D, DataComponentTarget<D, String>> for LateCode {
  deriveLayout(
    _ target: DataComponentTarget<D, String>,
    _ context: LayoutContext<D, DataComponentTarget<D, String>>,
  ) -> Unit {
    let kept = context.representComponent(target, using: self)
  }
}

let early = EarlyBox("alpha")
let earlyTag = early.tag
let late = EarlyBox("beta")
let lateTag = late.tag
let eqDifferent = early == late

export earlyTag, lateTag, eqDifferent
"#,
    );

    assert_eq!(export_string(&mut vm, module, "earlyTag").as_deref(), Some("alpha"));
    assert_eq!(export_string(&mut vm, module, "lateTag").as_deref(), Some("other"));
    assert_eq!(export_bool(&mut vm, module, "eqDifferent"), Some(false));
}

#[test]
fn attribute_reflection_exposes_normative_descriptors_and_preserves_logical_types_and_authority() {
    let (mut vm, module, _temp) = compile_and_run_single(
        r#"
from universe.attribute import (
  Attribute,
  DataComponentTarget,
  ImplementationContext,
  ImplementationDerive,
  ImplementationInvocation,
  LayoutContext,
  LayoutDerive,
  MethodTarget,
  StorageCell,
  StorageRepresentation,
  StorageTarget,
  TransformSend,
)
from universe.reflect import (
  AttributeEffectDescriptor,
  AttributeStage,
  AttributeTargetDescriptor,
  DataComponentDescriptor,
  DataVariantDescriptor,
  DeclarationMetadata,
  MethodDescriptor,
  StorageMemberDescriptor,
  StorageMemberKind,
  TypeDescriptor,
)
from universe.selector import Selector

export data Tag(label: String)
impl Attribute for Tag {}

export data Bias(delta: Int)
impl Attribute for Bias {}

impl StorageRepresentation<Int> for Bias {
  type Physical = String
  initialize(_ logical: Int) -> String = logical.toString
  read(_ cell: StorageCell<String>) -> Int = 42
  write(_ cell: StorageCell<String>, _ value: Int) -> Unit {
    cell.store(value.toString)
  }
}

impl<R> LayoutDerive<R, StorageTarget<R, Int>> for Bias {
  deriveLayout(
    _ target: StorageTarget<R, Int>,
    _ context: LayoutContext<R, StorageTarget<R, Int>>,
  ) -> Unit {
    let kept = context.represent(target, using: self)
  }
}

impl<D> LayoutDerive<D, DataComponentTarget<D, Int>> for Bias {
  deriveLayout(
    _ target: DataComponentTarget<D, Int>,
    _ context: LayoutContext<D, DataComponentTarget<D, Int>>,
  ) -> Unit {
    let kept = context.representComponent(target, using: self)
  }
}

export data Trace()
impl Attribute for Trace {}

impl<S, T> TransformSend<S, T> for Trace {
  transformSend<Site: S, Arm: T>(
    around invocation: ImplementationInvocation<Site, Arm>,
  ) -> Arm::Result {
    invocation.proceed
  }
}

impl<R, S> ImplementationDerive<R, MethodTarget<R, S>> for Trace {
  deriveImplementation(
    _ target: MethodTarget<R, S>,
    _ context: ImplementationContext<R, MethodTarget<R, S>>,
  ) -> Unit {
    context.transform(target, using: self)
  }
}

@Tag(label: "svc")
class Service {
  @Bias(delta: 5)
  @Tag(label: "pub-field")
  mut count: Int

  @Tag(label: "priv-field")
  private mut _secret: Int

  init Self() {
    count = 10
    _secret = 99
  }

  @Trace()
  @Tag(label: "compute-method")
  compute(_ x: Int) -> Int = x + 1
}

@Tag(label: "rec-data")
data Measured(@Bias(delta: 3) @Tag(label: "val-comp") value: Int)

@Tag(label: "sum-data")
data Outcome {
  @Tag(label: "ok-case")
  Ok(score: Int)

  @Tag(label: "err-case")
  Err(reason: String)
}

let intType = TypeDescriptor.reflect<Int>()
let stringType = TypeDescriptor.reflect<String>()

let svcMetaOpt = Service.declarationMetadata
let hasSvcMeta = match svcMetaOpt {
  Some(_) => true
  None => false
}
let svcMeta = match svcMetaOpt {
  Some(m) => m
  None => panic("missing Service declarationMetadata")
}
let svcDeclAttrCount = svcMeta.attributes.positionalCount
let svcDeclAppCount = svcMeta.applications.positionalCount

// Same-module viewer sees both count and _secret (2 storage members)
let sameModuleStorageCount = svcMeta.storageMembers.positionalCount
let firstMember = svcMeta.storageMembers.positionalAt(0)
let firstMemberLogicalIsInt = firstMember.logicalType == intType
let firstMemberAppsCount = firstMember.applications.positionalCount
let firstMemberHasStorageRep = match firstMember.applications.positionalAt(0).effects.positionalAt(0) {
  AttributeEffectDescriptor::StorageRepresentation => true
  _ => false
}

// Foreign module (universe.reflect) viewer must filter out private _secret
let foreignMeta = svcMeta.declaration.declarationMetadata(viewedFrom: TypeDescriptor.reflect<MethodDescriptor>() match {
  TypeDescriptor::Applied(head, _) => head.module
  _ => panic("expected Applied")
})
let foreignStorageCount = foreignMeta.storageMembers.positionalCount

// MethodDescriptor & attributeApplications
let computeMethod = Service.methods.lookup(#compute(_)).positionalAt(0)
let md = computeMethod.descriptor
let mdAttrCount = md.attributes.positionalCount
let mdApps = md.attributeApplications
let mdAppCount = mdApps.positionalCount
let firstMdApp = mdApps.positionalAt(0)
let firstMdAppIsStatic = match firstMdApp.stage {
  AttributeStage::Static => true
  AttributeStage::RuntimeRetained => false
}
let firstMdAppHasTransform = match firstMdApp.effects.positionalAt(0) {
  AttributeEffectDescriptor::ImplementationTransform => true
  _ => false
}
let secondMdAppIsRuntimeRetained = match mdApps.positionalAt(1).stage {
  AttributeStage::RuntimeRetained => true
  AttributeStage::Static => false
}

// Product data component metadata preserves logical Int under Bias (Physical = String)
let measuredMeta = match Measured.declarationMetadata {
  Some(m) => m
  None => panic("missing Measured declarationMetadata")
}
let compCount = measuredMeta.components.positionalCount
let comp0 = measuredMeta.components.positionalAt(0)
let comp0LogicalIsInt = comp0.logicalType == intType
let comp0AttrCount = comp0.attributes.positionalCount
let comp0AppCount = comp0.applications.positionalCount

// Sum data variant metadata
let outcomeMeta = match Outcome.declarationMetadata {
  Some(m) => m
  None => panic("missing Outcome declarationMetadata")
}
let variantCount = outcomeMeta.variants.positionalCount
let var0 = outcomeMeta.variants.positionalAt(0)
let var0NameIsOk = var0.name == #Ok
let var0AttrCount = var0.attributes.positionalCount
let var0CompCount = var0.components.positionalCount
let var0Comp0LogicalIsInt = var0.components.positionalAt(0).logicalType == intType

export hasSvcMeta, svcDeclAttrCount, svcDeclAppCount
export sameModuleStorageCount, firstMemberLogicalIsInt, firstMemberAppsCount, firstMemberHasStorageRep
export foreignStorageCount
export mdAttrCount, mdAppCount, firstMdAppIsStatic, firstMdAppHasTransform, secondMdAppIsRuntimeRetained
export compCount, comp0LogicalIsInt, comp0AttrCount, comp0AppCount
export variantCount, var0NameIsOk, var0AttrCount, var0CompCount, var0Comp0LogicalIsInt
"#,
    );

    assert_eq!(export_bool(&mut vm, module, "hasSvcMeta"), Some(true));
    assert_eq!(export_int(&mut vm, module, "svcDeclAttrCount"), Some(1));
    assert_eq!(export_int(&mut vm, module, "svcDeclAppCount"), Some(1));
    assert_eq!(export_int(&mut vm, module, "sameModuleStorageCount"), Some(2));
    assert_eq!(export_bool(&mut vm, module, "firstMemberLogicalIsInt"), Some(true));
    assert_eq!(export_int(&mut vm, module, "firstMemberAppsCount"), Some(2));
    assert_eq!(export_bool(&mut vm, module, "firstMemberHasStorageRep"), Some(true));
    assert_eq!(export_int(&mut vm, module, "foreignStorageCount"), Some(1));
    assert_eq!(export_int(&mut vm, module, "mdAttrCount"), Some(2));
    assert_eq!(export_int(&mut vm, module, "mdAppCount"), Some(2));
    assert_eq!(export_bool(&mut vm, module, "firstMdAppIsStatic"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "firstMdAppHasTransform"), Some(true));
    assert_eq!(export_bool(&mut vm, module, "secondMdAppIsRuntimeRetained"), Some(true));
    assert_eq!(export_int(&mut vm, module, "compCount"), Some(1));
    assert_eq!(export_bool(&mut vm, module, "comp0LogicalIsInt"), Some(true));
    assert_eq!(export_int(&mut vm, module, "comp0AttrCount"), Some(2));
    assert_eq!(export_int(&mut vm, module, "comp0AppCount"), Some(2));
    assert_eq!(export_int(&mut vm, module, "variantCount"), Some(2));
    assert_eq!(export_bool(&mut vm, module, "var0NameIsOk"), Some(true));
    assert_eq!(export_int(&mut vm, module, "var0AttrCount"), Some(1));
    assert_eq!(export_int(&mut vm, module, "var0CompCount"), Some(1));
    assert_eq!(export_bool(&mut vm, module, "var0Comp0LogicalIsInt"), Some(true));
}
