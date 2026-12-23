//! End-to-end integration tests for first-class data declarations.

use std::sync::Arc;
use telos_core::error::PhError;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

fn run_inline(source: &str) -> Result<(VM, telos_core::heap::ObjRef), telos_core::error::VmDriveError> {
    let mut vm = VM::new();
    let src: Arc<str> = source.into();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(src)).map_err(PhError::from)?;
    vm.run_compiled(&program)?;
    let entry_id = program.initialization_order.last().expect("entry module");
    let mod_obj = vm.module_registry.get(entry_id).unwrap().object;
    Ok((vm, mod_obj))
}

#[test]
fn data_positional_tuple_construction_and_component_access() {
    let src = r#"
data Point(_ x: Int, _ y: Int)

let p = Point(10, 20)
let px = p.x
let py = p.y
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let px_sym = vm.interner.find("px").unwrap();
    let py_sym = vm.interner.find("py").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(px_sym), Some(Value::int(10)));
    assert_eq!(vm.heap.module(main_mod).get(py_sym), Some(Value::int(20)));
}

#[test]
fn data_labeled_tuple_construction_and_access() {
    let src = r#"
data Point(x: Int, y: Int)

let p = Point(x: 10, y: 20)
let px = p.x
let py = p.y
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let px_sym = vm.interner.find("px").unwrap();
    let py_sym = vm.interner.find("py").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(px_sym), Some(Value::int(10)));
    assert_eq!(vm.heap.module(main_mod).get(py_sym), Some(Value::int(20)));
}

#[test]
fn data_instance_methods_read_components_implicitly() {
    let src = r#"
data Scale(_ factor: Int)

impl Scale {
  call(_ value: Int) -> Int = value * factor
}

let thousand = Scale(1000)
let scaled = thousand(5)
"#;
    let (vm, main_mod) = run_inline(src).expect("an instance method should read its data component through implicit self");
    assert_eq!(vm.heap.module(main_mod).get(vm.interner.find("scaled").unwrap()), Some(Value::int(5000)));
}

#[test]
fn data_record_construction_and_access() {
    let src = r#"
data User {
  id: Int,
  name: String
}

let u1 = User { id: 42, name: "Alice" }
let u2 = User { name: "Bob", id: 99 }

let u1_id = u1.id
let u1_name = u1.name
let u2_id = u2.id
let u2_name = u2.name
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let u1_id_sym = vm.interner.find("u1_id").unwrap();
    let u2_id_sym = vm.interner.find("u2_id").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(u1_id_sym), Some(Value::int(42)));
    assert_eq!(vm.heap.module(main_mod).get(u2_id_sym), Some(Value::int(99)));
}

#[test]
fn intrinsic_structural_generic_constructors_preserve_explicit_and_inferred_specializations() {
    let src = r#"
let tuple_hole = Tuple<_>(1, "x")
let tuple_explicit = Tuple<***(Int, String)>(1, "x")
let pack_hole = Pack<_>(1, "x")
let pack_explicit = Pack<***(Int, String)>(1, "x")
let record_empty = Record<> {}
let record_hole = Record<_> { a: 1 }
let record_explicit = Record<**{ a: Int }> { a: 2 }
let contextual_tuple: Tuple<_> = (3, "y")
let contextual_record: Record<_> = { a: 4, b: "z" }

let hole_a = record_hole.a
let explicit_a = record_explicit.a
let contextual_a = contextual_record.a
"#;

    let (vm, main_mod) = run_inline(src).expect("intrinsic structural generic constructors should preserve explicit/inferred specializations");
    assert_eq!(vm.heap.module(main_mod).get(vm.interner.find("hole_a").unwrap()), Some(Value::int(1)));
    assert_eq!(vm.heap.module(main_mod).get(vm.interner.find("explicit_a").unwrap()), Some(Value::int(2)));
    assert_eq!(vm.heap.module(main_mod).get(vm.interner.find("contextual_a").unwrap()), Some(Value::int(4)));
}

#[test]
fn data_exact_sameness_value_semantics() {
    let src = r#"
data Point(_ x: Int, _ y: Int)

let p1 = Point(1, 2)
let p2 = Point(1, 2)
let p3 = Point(1, 3)

let eq12 = p1 === p2
let eq13 = p1 === p3
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let eq12_sym = vm.interner.find("eq12").unwrap();
    let eq13_sym = vm.interner.find("eq13").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(eq12_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(main_mod).get(eq13_sym), Some(Value::bool(false)));
}

#[test]
fn data_nullary_singleton_identity() {
    let src = r#"
data Empty()

let e1 = Empty()
let e2 = Empty()

let eq = e1 === e2
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let eq_sym = vm.interner.find("eq").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(eq_sym), Some(Value::bool(true)));
}

#[test]
fn empty_tuple_and_record_keep_distinct_runtime_classes_and_equality() {
    let src = r#"
let unit = ()
let empty_record = {}

let tuple_class = unit.class === Tuple
let record_class = empty_record.class === Record
let unit_size = unit.size
let record_size = empty_record.size
let empty_positionals = unit.positionals
let empty_labeled = unit.labeled
let unit_string = unit.toString == "()"
let unit_iteration_empty = unit.iter.next.isNone
let unit_hash_equal = unit.hash == ().hash
let record_hash_equal = empty_record.hash == {}.hash
let unit_equal = unit == ()
let record_equal = empty_record == {}
let cross_equal = unit == empty_record
let unit_same = unit === ()
let record_same = empty_record === {}
let tuple_lanes_empty = empty_positionals == () and empty_labeled == ()
"#;
    let (vm, module) = run_inline(src).expect("empty structural values should execute");
    for (name, expected) in [
        ("tuple_class", true),
        ("record_class", true),
        ("unit_equal", true),
        ("record_equal", true),
        ("unit_same", true),
        ("record_same", true),
        ("tuple_lanes_empty", true),
        ("unit_hash_equal", true),
        ("record_hash_equal", true),
        ("cross_equal", false),
        ("unit_string", true),
        ("unit_iteration_empty", true),
    ] {
        let symbol = vm.interner.find(name).unwrap();
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::bool(expected)), "{name}");
    }
    for name in ["unit_size", "record_size"] {
        let symbol = vm.interner.find(name).unwrap();
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::int(0)), "{name}");
    }
}

#[test]
fn data_nested_product_composition() {
    let src = r#"
data Point(_ x: Int, _ y: Int)
data Segment(_ start: Point, _ end: Point)

let s = Segment(Point(0, 1), Point(10, 20))
let sx = s.start.x
let sy = s.start.y
let ex = s.end.x
let ey = s.end.y

let s_copy = Segment(Point(0, 1), Point(10, 20))
let same_segment = s === s_copy
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let sx_sym = vm.interner.find("sx").unwrap();
    let sy_sym = vm.interner.find("sy").unwrap();
    let ex_sym = vm.interner.find("ex").unwrap();
    let ey_sym = vm.interner.find("ey").unwrap();
    let same_sym = vm.interner.find("same_segment").unwrap();

    assert_eq!(vm.heap.module(main_mod).get(sx_sym), Some(Value::int(0)));
    assert_eq!(vm.heap.module(main_mod).get(sy_sym), Some(Value::int(1)));
    assert_eq!(vm.heap.module(main_mod).get(ex_sym), Some(Value::int(10)));
    assert_eq!(vm.heap.module(main_mod).get(ey_sym), Some(Value::int(20)));
    assert_eq!(vm.heap.module(main_mod).get(same_sym), Some(Value::bool(true)));
}

#[test]
fn data_generic_applications_keep_exact_identity() {
    let (vm, module) = run_inline(
        r#"
data Box<T>(_ value: T)
let a = Box(1)
let b = Box(1.0)
let c = Box(1)
let different = a == b
let same = a === c
let same_class = a.class === b.class
"#,
    )
    .expect("generic data should execute");
    for (name, expected) in [("different", false), ("same", true), ("same_class", true)] {
        assert_eq!(
            vm.heap.module(module).get(vm.interner.find(name).unwrap()),
            Some(Value::bool(expected)),
            "{name}"
        );
    }
}

#[test]
fn data_explicit_specialization_uses_primary_constructor_for_tuple_and_record() {
    let (vm, module) = run_inline(
        r#"
data Tagged<T>(_ id: Int)
data Person<T> {
    name: String,
    payload: T
}

let tuple_direct = Tagged<Int>(42)
let tuple_associated = Tagged<Int>::Construct(42)
let tuple_same = tuple_direct == tuple_associated

let record_direct = Person<Int> { name: "Ada", payload: 42 }
let record_associated = Person<Int>::Construct(name: "Ada", payload: 42)
let record_same = record_direct == record_associated
let record_payload = record_direct.payload
"#,
    )
    .expect("explicitly specialized primary constructors should execute");

    for name in ["tuple_same", "record_same"] {
        let symbol = vm.interner.find(name).unwrap();
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::bool(true)));
    }
    let payload = vm.interner.find("record_payload").unwrap();
    assert_eq!(vm.heap.module(module).get(payload), Some(Value::int(42)));
}

#[test]
fn data_canonical_identity_matches_direct_and_generic_construction_in_either_order() {
    let (mut vm, module) = run_inline(
        r#"
data Box<T>(_ value: T)
class Factory {
  Self.make<T>(value: T) -> Box<T> = Box(value)
}
let generic_first = Factory.make(value: 7)
let direct_second = Box(7)
let direct_first = Box(true)
let generic_second = Factory.make(value: true)
let forward_same = generic_first === direct_second
let reverse_same = direct_first === generic_second
let forward_equal = generic_first == direct_second
let reverse_equal = direct_first == generic_second
let forward_hash = generic_first.hash == direct_second.hash
let reverse_hash = direct_first.hash == generic_second.hash
let nested_generic = Factory.make(value: Factory.make(value: 7))
let nested_direct = Box(Box(7))
let nested_same = nested_generic === nested_direct
let nested_hash = nested_generic.hash == nested_direct.hash
let different_argument = not (Factory.make(value: 7.0) === direct_second)
"#,
    )
    .expect("generic construction executes");
    vm.force_gc();
    for name in [
        "forward_same",
        "reverse_same",
        "forward_equal",
        "reverse_equal",
        "forward_hash",
        "reverse_hash",
        "nested_same",
        "nested_hash",
        "different_argument",
    ] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::bool(true)), "{name}");
    }
    let value = |vm: &VM, name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    let generic_first = value(&vm, "generic_first");
    let direct_second = value(&vm, "direct_second");
    let direct_first = value(&vm, "direct_first");
    let generic_second = value(&vm, "generic_second");
    let nested_generic = value(&vm, "nested_generic");
    let nested_direct = value(&vm, "nested_direct");
    assert!(vm.semantic_same(generic_first, direct_second).unwrap());
    assert!(vm.semantic_same(direct_first, generic_second).unwrap());
    assert!(vm.semantic_same(nested_generic, nested_direct).unwrap());
}

#[test]
fn data_canonical_identity_retains_phantom_and_row_arguments() {
    let (mut vm, module) = run_inline(
        r#"
data Tag<T>()
data PhantomRow<**Fs>() where Fs: RecordFields
class Factory {
  Self.tag<T>(witness: T) -> Tag<T> = Tag()
  Self.row<T>(witness: T) -> PhantomRow<**{ payload: T }> { PhantomRow() }
}
let int_tag = Factory.tag(witness: 1)
let string_tag = Factory.tag(witness: "x")
let tag_same = int_tag === Tag<Int>()
let tag_different = not (int_tag === string_tag)
let nested_tag = Factory.tag(witness: int_tag)
let nested_same = nested_tag === Tag<Tag<Int>>()
let nested_different = not (nested_tag === Tag<Tag<String>>())
let int_row = Factory.row(witness: 1)
let direct_row: PhantomRow<**{ payload: Int }> = PhantomRow()
let other_row: PhantomRow<**{ other: Int }> = PhantomRow()
let row_same = int_row === direct_row
let row_different = not (int_row === other_row)
let row_type_different = not (int_row === Factory.row(witness: "x"))
"#,
    )
    .expect("phantom construction executes");
    vm.force_gc();
    for name in [
        "tag_same",
        "tag_different",
        "nested_same",
        "nested_different",
        "row_same",
        "row_different",
        "row_type_different",
    ] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::bool(true)), "{name}");
    }
}

#[test]
fn data_canonical_identity_preserves_same_spelled_module_owners_and_arguments() {
    let temp = tempfile::tempdir().expect("temporary package");
    std::fs::write(temp.path().join(".telos"), "expose .left\nexpose .right\nexpose .main\n").unwrap();
    let provider = r#"
data Box<T>(_ value: T)
data Tag<T>()
data Token()
class Factory {
  Self.make<T>(value: T) -> Box<T> = Box(value)
  Self.tag<T>(witness: T) -> Tag<T> = Tag()
}
export Box, Tag, Token, Factory
"#;
    for name in ["left.telos", "right.telos"] {
        std::fs::write(temp.path().join(name), provider).unwrap();
    }
    std::fs::write(
        temp.path().join("main.telos"),
        r#"
from .left import Box as LeftBox, Tag as LeftTag, Token as LeftToken, Factory as LeftFactory
from .right import Box as RightBox, Token as RightToken, Factory as RightFactory
let left_box = LeftFactory.make(value: 7)
let right_box = RightFactory.make(value: 7)
let left_same = left_box === LeftBox(7)
let right_same = right_box === RightBox(7)
let owner_different = not (left_box === right_box)
let left_tag = LeftFactory.tag(witness: LeftToken())
let right_argument = LeftFactory.tag(witness: RightToken())
let argument_same = left_tag === LeftTag<LeftToken>()
let argument_different = not (left_tag === right_argument)
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Package(temp.path().to_path_buf())).expect("two providers compile");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("two providers execute");
    let module = vm.module_registry.get(&program.entry).unwrap().object;
    vm.force_gc();
    for name in ["left_same", "right_same", "owner_different", "argument_same", "argument_different"] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::bool(true)), "{name}");
    }
}

#[test]
fn data_constructor_call_collision_preserves_explicit_and_runtime_call_paths() {
    let (vm, module) = run_inline(
        r#"
data Tagged<T>(_ id: Int)

impl<T> Tagged<T> {

    Self.call(_ value: Int) -> Int {
        value + 100
    }
}

let inferred_direct: Tagged<Int> = Tagged(42)
let specialized_direct = Tagged<Int>(42)
let associated_direct = Tagged<Int>::Construct(42)
let inferred_id = inferred_direct.id
let specialized_id = specialized_direct.id
let associated_id = associated_direct.id

let constructor_ref_sugar = &Tagged<Int>(_)
let constructor_ref_associated = &Tagged<Int>::Construct(_)
let constructor_value = constructor_ref_sugar(42)
let associated_constructor_value = constructor_ref_associated(42)
let constructor_ref_id = constructor_value.id
let associated_constructor_ref_id = associated_constructor_value.id

let explicit_call = Tagged.call(42)
let explicit_specialized_call = Tagged<Int>.call(42)
let behavior_ref = &Tagged.call(_)
let specialized_behavior_ref = &Tagged<Int>.call(_)
let referenced_behavior = behavior_ref(42)
let referenced_specialized_behavior = specialized_behavior_ref(42)

let factory = Tagged<Int>
let runtime_factory_call = factory(42)
let constructor_factory = &Tagged<Int>(_)
let constructor_factory_value = constructor_factory(42)
let constructor_factory_id = constructor_factory_value.id
"#,
    )
    .expect("direct constructors, explicit call sends, and runtime invocation stay distinct");

    for name in [
        "inferred_id",
        "specialized_id",
        "associated_id",
        "constructor_ref_id",
        "associated_constructor_ref_id",
        "constructor_factory_id",
    ] {
        assert_eq!(
            vm.heap.module(module).get(vm.interner.find(name).unwrap()),
            Some(Value::int(42)),
            "{name} must come from the primary constructor"
        );
    }

    for name in [
        "explicit_call",
        "explicit_specialized_call",
        "referenced_behavior",
        "referenced_specialized_behavior",
        "runtime_factory_call",
    ] {
        assert_eq!(
            vm.heap.module(module).get(vm.interner.find(name).unwrap()),
            Some(Value::int(142)),
            "{name} must use ordinary class-side call behavior"
        );
    }
}

#[test]
fn equal_nested_data_have_equal_hashes() {
    let (vm, module) = run_inline(
        r#"
data Point(_ x: Int)
data Wrapper(_ point: Point, _ f: Float)
let a = Wrapper(Point(1), 0.0)
let b = Wrapper(Point(1), -0.0)
let equal = a == b
let hashes = a.hash == b.hash
"#,
    )
    .expect("nested data hashing should execute");
    for name in ["equal", "hashes"] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::bool(true)), "{name}");
    }
}

#[test]
fn data_record_evaluates_arguments_in_source_order() {
    let (vm, module) = run_inline(
        r#"
data Pair { first: Int, second: Int }
let mut n = 0
let next = || { n = n + 1; n }
let p = Pair { second: next(), first: next() }
let first = p.first
let second = p.second
"#,
    )
    .expect("record argument evaluation should execute");
    for (name, value) in [("first", 2), ("second", 1)] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::int(value)), "{name}");
    }
}

#[test]
fn data_int_components_preserve_arbitrary_precision() {
    let (mut vm, module) = run_inline(
        r#"
data Big(_ value: Int)
let b = Big(9223372036854775808)
let result = b.value == 9223372036854775808
"#,
    )
    .expect("large Int data component should execute");
    vm.force_gc();
    assert_eq!(vm.heap.module(module).get(vm.interner.find("result").unwrap()), Some(Value::bool(true)));
}

#[test]
fn data_constructor_first_class_callable_reference() {
    let (vm, module) = run_inline(
        r#"
data Point(_ x: Int, _ y: Int)
let ctor = &Point::Construct(_, _)
let p = ctor(10, 20)
let explicit = Point::Construct(10, 20)
let direct = Point(10, 20)
let same = p === direct
let same_explicit = p === explicit
let px = p.x
let py = p.y
"#,
    )
    .expect("callable reference to data constructor should execute");
    let same_sym = vm.interner.find("same").unwrap();
    let same_explicit_sym = vm.interner.find("same_explicit").unwrap();
    let px_sym = vm.interner.find("px").unwrap();
    let py_sym = vm.interner.find("py").unwrap();
    assert_eq!(vm.heap.module(module).get(same_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(module).get(same_explicit_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(module).get(px_sym), Some(Value::int(10)));
    assert_eq!(vm.heap.module(module).get(py_sym), Some(Value::int(20)));
}

#[test]
fn data_constructor_reference_sugar_matches_associated_capabilities() {
    let (vm, module) = run_inline(
        r#"
data Tagged<T>(_ id: Int)
data Person<T> {
    name: String,
    payload: T
}

let tuple_canonical = &Tagged<Int>::Construct(_)
let tuple_sugar = &Tagged<Int>(_)
let tuple_a = tuple_canonical(42)
let tuple_b = tuple_sugar(42)
let tuple_same = tuple_a === tuple_b

let record_canonical = &Person<Int>::Construct(name: _, payload: _)
let record_sugar = &Person<Int>(name: _, payload: _)
let record_a = record_canonical(name: "Ada", payload: 42)
let record_b = record_sugar(name: "Ada", payload: 42)
let record_a_name_matches = record_a.name == "Ada"
let record_a_payload_matches = record_a.payload == 42
let record_b_name_matches = record_b.name == "Ada"
let record_b_payload_matches = record_b.payload == 42
"#,
    )
    .expect("ergonomic data-constructor references should execute as canonical capabilities");

    let symbol = vm.interner.find("tuple_same").expect("result symbol");
    assert_eq!(vm.heap.module(module).get(symbol), Some(Value::bool(true)));
    for name in [
        "record_a_name_matches",
        "record_a_payload_matches",
        "record_b_name_matches",
        "record_b_payload_matches",
    ] {
        let symbol = vm.interner.find(name).expect("record field symbol");
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::bool(true)), "{name}");
    }
}

#[test]
fn ordinary_source_closures_remain_positional_only() {
    let error = match run_inline(
        r#"
let identity = |value| { value }
let result = identity(value: 42)
"#,
    ) {
        Err(error) => error,
        Ok(_) => panic!("ordinary source closures must not acquire labeled-call behavior"),
    };
    assert!(error.to_string().contains("Method call expected 0 arguments, got 1"), "{error:?}");
}

#[test]
fn data_phantom_type_specializations() {
    let (vm, module) = run_inline(
        r#"
data Tagged<T>(_ id: Int)
let t1 = Tagged<Int>::Construct(42)
let t2 = Tagged<String>::Construct(42)
let same_value = t1.id === t2.id
let equal = t1 == t2
let same_class = t1.class === t2.class
"#,
    )
    .expect("phantom generic data should execute");
    let same_val_sym = vm.interner.find("same_value").unwrap();
    let equal_sym = vm.interner.find("equal").unwrap();
    let same_class_sym = vm.interner.find("same_class").unwrap();
    assert_eq!(vm.heap.module(module).get(same_val_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(module).get(equal_sym), Some(Value::bool(false)));
    assert_eq!(vm.heap.module(module).get(same_class_sym), Some(Value::bool(true)));
}
#[test]
fn data_generic_callable_reference_specialization() {
    let (vm, module) = run_inline(
        r#"
data Tagged<T>(_ id: Int)
let make_int = &Tagged<Int>::Construct(_)
let make_str = &Tagged<String>::Construct(_)
let t1 = make_int(10)
let t2 = make_str(10)
let eq = t1 == t2
let t1_id = t1.id
let t2_id = t2.id
"#,
    )
    .expect("generic data callable references should execute");
    let eq_sym = vm.interner.find("eq").unwrap();
    let t1_sym = vm.interner.find("t1_id").unwrap();
    let t2_sym = vm.interner.find("t2_id").unwrap();
    assert_eq!(vm.heap.module(module).get(eq_sym), Some(Value::bool(false)));
    assert_eq!(vm.heap.module(module).get(t1_sym), Some(Value::int(10)));
    assert_eq!(vm.heap.module(module).get(t2_sym), Some(Value::int(10)));
}

#[test]
fn data_associated_family_dynamic_pack_invocation() {
    let (vm, module) = run_inline(
        r#"
data Point(_ x: Int, _ y: Int)
let fam = &Point::Construct...
let p = fam(10, 20)
let px = p.x
let py = p.y
"#,
    )
    .expect("whole-family capture and dynamic pack invocation on data should execute");
    let px_sym = vm.interner.find("px").unwrap();
    let py_sym = vm.interner.find("py").unwrap();
    assert_eq!(vm.heap.module(module).get(px_sym), Some(Value::int(10)));
    assert_eq!(vm.heap.module(module).get(py_sym), Some(Value::int(20)));
}

#[test]
fn data_component_custom_equality_protocol() {
    let (vm, module) = run_inline(
        r#"
class CustomKey {
  _id: Int


  init Self(_ id: Int) {
    _id = id
  }

  id() -> Int { _id }

  ==(_ other: Object) -> Bool {
    if other.class === self.class {
      _id === other.id()
    } else {
      false
    }
  }

  hash -> Int {
    _id.hash
  }
}

data Wrapper(_ key: CustomKey, _ tag: String)

let k1 = CustomKey(5)
let k2 = CustomKey(5)
let k3 = CustomKey(6)

let w1 = Wrapper(k1, "alpha")
let w2 = Wrapper(k2, "alpha")
let w3 = Wrapper(k3, "alpha")

let eq12 = w1 == w2
let neq12 = w1 != w2
let eq13 = w1 == w3
let same12 = w1 === w2
let hash_eq = w1.hash === w2.hash
"#,
    )
    .expect("custom component equality protocol should execute");
    let eq12_sym = vm.interner.find("eq12").unwrap();
    let neq12_sym = vm.interner.find("neq12").unwrap();
    let eq13_sym = vm.interner.find("eq13").unwrap();
    let same12_sym = vm.interner.find("same12").unwrap();
    let hash_eq_sym = vm.interner.find("hash_eq").unwrap();
    assert_eq!(vm.heap.module(module).get(eq12_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(module).get(neq12_sym), Some(Value::bool(false)));
    assert_eq!(vm.heap.module(module).get(eq13_sym), Some(Value::bool(false)));
    assert_eq!(vm.heap.module(module).get(same12_sym), Some(Value::bool(false)));
    assert_eq!(vm.heap.module(module).get(hash_eq_sym), Some(Value::bool(true)));
}

#[test]
fn open_generic_data_construction_fails_closed() {
    let src = r#"
data Container<T>(_ item: T)
fun <T> make_it(x: T) {
  Container(x)
}
"#;
    let res = run_inline(src);
    assert!(res.is_err(), "open generic data construction must fail closed during compilation");
}

#[test]
fn data_source_order_with_exception_proves_evaluation_semantics() {
    let src = r#"
data User {
  id: Int,
  name: String
}

let mut order = 0

let get_id = || {
  order = order + 1
  42
}

let fail_name = || {
  order = order + 10
  throw Error("fail")
}

let mut threw = false
try {
  let u = User { name: fail_name(), id: get_id() }
} catch e {
  threw = true
}
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let order_sym = vm.interner.find("order").unwrap();
    let threw_sym = vm.interner.find("threw").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(threw_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(main_mod).get(order_sym), Some(Value::int(10)));
}

#[test]
fn data_nullary_phantom_specialization_source_level() {
    let src = r#"
data Tag()

let t1 = Tag()
let t2 = Tag()
let same = t1 === t2
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let same_sym = vm.interner.find("same").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(same_sym), Some(Value::bool(true)));
}

#[test]
fn p4_shape_generic_tuple_specializations_share_behavior_and_keep_exact_descriptors() {
    let (vm, module) = run_inline(
        r#"
data MyTuple<***Es>(***Es) where Es: CompleteTypePack

let one = MyTuple(1)
let two = MyTuple(1, "x")
let one_again = MyTuple(2)

let one_value = one
let two_value = two
let one_again_value = one_again
let same_class = one.class === two.class
"#,
    )
    .expect("shape-generic tuple data should execute");

    assert_eq!(vm.heap.module(module).get(vm.interner.find("same_class").unwrap()), Some(Value::bool(true)));

    let descriptor = |name: &str| {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        let object = value.as_obj().expect("shape-generic data is heap allocated");
        vm.heap.data(object).descriptor
    };
    let one = descriptor("one_value");
    let two = descriptor("two_value");
    let one_again = descriptor("one_again_value");

    assert_eq!(one, one_again, "identical exact specializations must reuse one descriptor");
    assert_ne!(one, two, "different exact tuple packs must have different descriptors");

    let one_desc = vm.data_registry.descriptor(one).expect("one descriptor");
    let two_desc = vm.data_registry.descriptor(two).expect("two descriptor");
    assert_eq!(
        one_desc.behavior_class, two_desc.behavior_class,
        "specializations must share one behavior class"
    );
    assert_ne!(one_desc.exact_type, two_desc.exact_type, "exact semantic type identity must remain distinct");
    assert_ne!(one_desc.layout, two_desc.layout, "different tuple arities must use exact layouts");
}

#[test]
fn p4_shape_generic_record_specializations_expose_generated_fields_without_fake_declarations() {
    let (vm, module) = run_inline(
        r#"
data MyRecord<**Fs> where Fs: RecordFields {
  **Fs
}

let first = MyRecord { name: "Ada" }
let second = MyRecord { age: 42, active: true }
let first_again = MyRecord { name: "Grace" }

let name = first.name
let age = second.age
let active = second.active
let same_class = first.class === second.class
let first_value = first
let second_value = second
let first_again_value = first_again
"#,
    )
    .expect("shape-generic record data should execute");

    assert_eq!(vm.heap.module(module).get(vm.interner.find("name").unwrap()).unwrap().to_string(&vm), "Ada");
    assert_eq!(vm.heap.module(module).get(vm.interner.find("age").unwrap()), Some(Value::int(42)));
    assert_eq!(vm.heap.module(module).get(vm.interner.find("active").unwrap()), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(module).get(vm.interner.find("same_class").unwrap()), Some(Value::bool(true)));

    let descriptor = |name: &str| {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        vm.heap.data(value.as_obj().expect("record specialization is data")).descriptor
    };
    let first = descriptor("first_value");
    let second = descriptor("second_value");
    let first_again = descriptor("first_again_value");
    assert_eq!(first, first_again, "same exact record shape must reuse its descriptor");
    assert_ne!(first, second, "different exact record shapes must keep distinct descriptors");

    let first_desc = vm.data_registry.descriptor(first).expect("first descriptor");
    let second_desc = vm.data_registry.descriptor(second).expect("second descriptor");
    assert_eq!(first_desc.behavior_class, second_desc.behavior_class);
    assert_ne!(first_desc.exact_type, second_desc.exact_type);
    assert_ne!(first_desc.layout, second_desc.layout);
}

#[test]
fn cross_module_import_reconstructs_generic_data_product_shapes_from_source_declarations() {
    let temp = tempfile::tempdir().expect("temporary project");
    let root = temp.path();
    let source = root.join("src");
    std::fs::create_dir_all(&source).expect("source directory");
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"shape_import\"\nnamespace = \"shape_import\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"shape_import\"\nentry = \"shape_import.main\"\n",
    )
    .expect("project manifest");
    std::fs::write(source.join(".telos"), "expose .provider\nexpose .main\n").expect("package manifest");
    std::fs::write(
        source.join("provider.telos"),
        r#"
data Envelope<**Fs> where Fs: RecordFields { id: Int, **Fs }
data Packed<***Es>(***Es) where Es: CompleteTypePack
export Envelope, Packed
"#,
    )
    .expect("provider source");
    std::fs::write(
        source.join("main.telos"),
        r#"
from .provider import Envelope, Packed

let envelope = Envelope { id: 7, name: "Ada", age: 42 }
let name = envelope.name
let age = envelope.age
let id = envelope.id
let packed = Packed(1, "x")
let packed_again = Packed(2, "y")
let same_packed_behavior = packed.class === packed_again.class
"#,
    )
    .expect("consumer source");

    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).expect("cross-module data project compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("cross-module data project executes");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    let get = |name: &str| vm.heap.module(module).get(vm.interner.find(name).expect("interned binding"));
    assert_eq!(get("id"), Some(Value::int(7)));
    assert_eq!(get("name").map(|value| value.to_string(&vm)).as_deref(), Some("Ada"));
    assert_eq!(get("age"), Some(Value::int(42)));
    assert!(matches!(get("packed"), Some(value) if value.as_obj().is_some()));
    assert_eq!(get("same_packed_behavior"), Some(Value::bool(true)));
}

#[test]
fn p4_shape_generic_construction_through_generic_callable_keeps_behavior_class_identity() {
    let (vm, module) = run_inline(
        r#"
data MyRecord<**Fs> where Fs: RecordFields {
  **Fs
}

class Factory {
  Self.make_record<T>(value: T) -> MyRecord<**{ payload: T }> {
    MyRecord { payload: value }
  }
}

let int_record: MyRecord<**{ payload: Int }> = Factory.make_record(value: 42)
let string_record: MyRecord<**{ payload: String }> = Factory.make_record(value: "text")
let same_class = int_record.class === string_record.class
"#,
    )
    .expect("generic callable should construct exact shape-generic specializations");

    assert_eq!(vm.heap.module(module).get(vm.interner.find("same_class").unwrap()), Some(Value::bool(true)));

    let descriptor = |name: &str| {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        vm.heap.data(value.as_obj().expect("shape-generic record is data")).descriptor
    };
    let int_descriptor = descriptor("int_record");
    let string_descriptor = descriptor("string_record");
    let int_desc = vm.data_registry.descriptor(int_descriptor).expect("Int specialization descriptor");
    let string_desc = vm.data_registry.descriptor(string_descriptor).expect("String specialization descriptor");
    assert_eq!(int_desc.behavior_class, string_desc.behavior_class);
    assert_ne!(int_desc.exact_type, string_desc.exact_type);
}

#[test]
fn p4_empty_layout_row_specializations_keep_exact_identity_through_generic_callable() {
    let (vm, module) = run_inline(
        r#"
data PhantomRow<**Fs>() where Fs: RecordFields

class Factory {
  Self.make<T>(value: T) -> PhantomRow<**{ payload: T }> {
    PhantomRow()
  }
}

let int_row: PhantomRow<**{ payload: Int }> = Factory.make(value: 1)
let string_row: PhantomRow<**{ payload: String }> = Factory.make(value: "text")
let int_row_again: PhantomRow<**{ payload: Int }> = Factory.make(value: 2)
let same_class = int_row.class === string_row.class
"#,
    )
    .expect("generic callable should preserve phantom row specializations");

    assert_eq!(vm.heap.module(module).get(vm.interner.find("same_class").unwrap()), Some(Value::bool(true)));
    let descriptor = |name: &str| {
        let value = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        value.as_data_singleton().expect("nullary data is a descriptor-bearing singleton")
    };
    let int_id = descriptor("int_row");
    let string_id = descriptor("string_row");
    let int_again_id = descriptor("int_row_again");
    assert_ne!(int_id, string_id, "exact row type identity must survive an empty product layout");
    assert_eq!(int_id, int_again_id, "the same exact phantom specialization is interned");

    let int = vm.data_registry.descriptor(int_id).expect("Int phantom row descriptor");
    let string = vm.data_registry.descriptor(string_id).expect("String phantom row descriptor");
    assert_eq!(int.behavior_class, string.behavior_class);
    assert_eq!(int.layout, string.layout, "phantom row specializations have the same empty layout");
    assert_ne!(int.exact_type, string.exact_type);
}

#[test]
fn p4_fixed_and_expanded_record_components_use_exact_specialization_slots() {
    let (vm, module) = run_inline(
        r#"
data Envelope<**Fs> where Fs: RecordFields {
  id: Int,
  **Fs
}

let envelope = Envelope { title: "hello", id: 7 }
let id = envelope.id
let title = envelope.title
"#,
    )
    .expect("fixed plus expanded record data should execute");

    assert_eq!(vm.heap.module(module).get(vm.interner.find("id").unwrap()), Some(Value::int(7)));
    assert_eq!(vm.heap.module(module).get(vm.interner.find("title").unwrap()).unwrap().to_string(&vm), "hello");
}

#[test]
fn slot_only_data_preserves_owner_access_and_complete_state_exactness() {
    let (vm, module) = run_inline(
        r#"
data Hidden<T>(_ visible: Int, _secret: T)
impl<T> Hidden<T> {
    reveal() -> T = _secret
}
let a = Hidden<Int>(3, secret: 10)
let b = Hidden<Int>(3, secret: 10)
let c = Hidden<Int>(3, secret: 11)
let revealed = a.reveal()
let same = a === b
let distinct = not (a === c)
"#,
    )
    .expect("slot-only owner read and construction should execute");
    let get = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(get("revealed"), Value::int(10));
    assert_eq!(get("same"), Value::bool(true));
    assert_eq!(get("distinct"), Value::bool(true));
    let class = get("a").class(&vm);
    for selector in ["secret", "_secret"] {
        assert!(vm.interner.find(selector).and_then(|sym| vm.heap.class(class).get_method(sym)).is_none());
    }
}

#[test]
#[ignore = "TASK-0454: guest Behavior.declarationMetadata lacks declaration-backed Option evidence in this fixture"]
fn slot_only_data_declaration_metadata_filters_foreign_viewer() {
    let temp = tempfile::tempdir().expect("temporary reflection project");
    let source = temp.path().join("src");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(
        temp.path().join("Archon.toml"),
        "[package]\nname = \"slot_projection\"\nnamespace = \"slot_projection\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"slot_projection\"\nentry = \"slot_projection.main\"\n",
    ).unwrap();
    std::fs::write(source.join(".telos"), "expose .main\n").unwrap();
    std::fs::write(
        source.join("main.telos"),
        r#"
from universe.reflect import (TypeDescriptor, MethodDescriptor)

data Hidden(_ visible: Int, _secret: Int)
let localMeta = match Hidden.declarationMetadata {
    Some(m) => m
    None => panic("missing declaration metadata")
}
let localCount = localMeta.components.positionalCount
let foreignViewer = match TypeDescriptor.reflect<MethodDescriptor>() {
    TypeDescriptor::Applied(head, _) => head.module
    _ => panic("expected Applied")
}
let foreignMeta = localMeta.declaration.declarationMetadata(viewedFrom: foreignViewer)
let foreignCount = foreignMeta.components.positionalCount
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(temp.path().to_path_buf())).expect("reflection fixture compiles in project context");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("declaration metadata should respect viewer authority");
    let module = vm.module_registry.get(program.initialization_order.last().unwrap()).unwrap().object;
    let get = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(get("localCount"), Value::int(2));
    assert_eq!(get("foreignCount"), Value::int(1));
}

#[test]
fn value_classified_data_construction_preserves_currency_identity() {
    let (vm, module) = run_inline(
        r#"
const data Currency { USD EUR }
const data Amount<C: Currency>(_ value: Int)
const data Envelope<C: Currency>(_ amount: Amount<C>)
const fn usd(_ value: Int) -> Amount<Currency::USD> { Amount<Currency::USD>(value) }
const fn wrap<C: Currency>(_ value: Amount<C>) -> Envelope<C> { Envelope<C>(value) }
let direct = Amount<Currency::USD>(7)
let same = direct === usd(7)
let distinct = direct === Amount<Currency::EUR>(7)
let nested = wrap(direct).amount === direct
"#,
    )
    .expect("value-classified data constructors should lower and execute");
    for (name, expected) in [("same", true), ("distinct", false), ("nested", true)] {
        assert_eq!(
            vm.heap.module(module).get(vm.interner.find(name).unwrap()),
            Some(Value::bool(expected)),
            "{name}"
        );
    }
}

#[test]
fn value_classified_parameters_remain_values_inside_generic_methods() {
    let source = r#"
const data Currency { USD EUR }
const data Jurisdiction { Domestic Export }
const data Amount<C: Currency>(_ value: Int)
const data Policy<J: Jurisdiction>()
impl<C: Currency> Amount<C> {
  currency -> Currency = C
}
impl<J: Jurisdiction> Policy<J> {
  isExport -> Bool { return J === Jurisdiction::Export }
}
let usd = Amount<Currency::USD>(7).currency === Currency::USD
let eur = Amount<Currency::EUR>(7).currency === Currency::EUR
let exported = Policy<Jurisdiction::Export>().isExport
let domestic = Policy<Jurisdiction::Domestic>().isExport
"#;
    let (vm, module) = run_inline(source).expect("value-classified parameters should evaluate as their bound values");
    for (name, expected) in [("usd", true), ("eur", true), ("exported", true), ("domestic", false)] {
        assert_eq!(
            vm.heap.module(module).get(vm.interner.find(name).unwrap()),
            Some(Value::bool(expected)),
            "{name}"
        );
    }
}

#[test]
fn tuple_exact_symbol_and_computed_key_lowering_agree_at_runtime() {
    let source = r#"
class Probe {
  Self.build(_ key: Symbol) -> (name: Int, **: Bool) {
    (name: 7, [key]: true)
  }
}
let exact = (#move(_): 1, #move(_,to): "two", [#[_]]: true)
let computed = ([#move(_)]: 1, [#move(_,to)]: "two", [#[_]]: true)
let result = exact == computed and exact.labelAt(0) == #move(_) and exact.labelAt(1) == #move(_,to) and exact.labelAt(2) == #[_]
let runtime = Probe.build(#ready)
let runtimeResult = runtime.labelAt(0) == #name and runtime.labelAt(1) == #ready
"#;
    let (vm, module) = run_inline(source).expect("checked exact and computed Tuple construction");
    for name in ["result", "runtimeResult"] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::bool(true)), "{name}");
    }
}

#[test]
fn tuple_dynamic_payload_constructs_a_tuple_at_runtime() {
    let source = r#"
class Probe {
  Self.build(value: Dynamic) -> Dynamic { (name: value, count: 1) }
}
let result = Probe.build(value: 7)
let valid = result == (name: 7, count: 1) and result.labelAt(0) == #name and result.labelAt(1) == #count
"#;
    let (vm, module) = run_inline(source).expect("Dynamic payload retains checked Tuple construction authority");
    assert_eq!(vm.heap.module(module).get(vm.interner.find("valid").unwrap()), Some(Value::bool(true)));
    let result = vm.heap.module(module).get(vm.interner.find("result").unwrap()).unwrap();
    assert!(vm.tuple_view_value(result).is_some());
    assert!(vm.pack_view_value(result).is_none());
}

#[test]
fn tuple_unordered_expansion_bounds_agree_with_runtime_admission() {
    let source = r#"
class Probe {
  Self.fromRow(_ row: {z: Int, a: Bool}) -> (**: Int | Bool | String) {
    (**row, later: "s")
  }
  Self.fromMap(_ map: Map<Symbol, String>) -> (tag: Int, **: String) {
    (tag: 1, **map)
  }
}
let row = Probe.fromRow({z: 7, a: true})
let map = Probe.fromMap(Map {ready: "yes"})
let rowResult = row is (**: Int | Bool | String) and row.size == 3 and row.labelAt(0) == #z and row.labelAt(2) == #later
let mapResult = map is (tag: Int, **: String) and map.size == 2 and map.labelAt(0) == #tag and map.labelAt(1) == #ready
"#;
    let (vm, module) = run_inline(source).expect("checked unordered labeled expansion");
    for name in ["rowResult", "mapResult"] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::bool(true)), "{name}");
    }
}

#[test]
fn tuple_rejected_inference_keeps_construction_without_type_claims() {
    use telos_semantic::checker::analysis::{TupleConstructionContribution as Contribution, TupleConstructionLabelEvidence as LabelEvidence};

    let rejected_source = r#"
fn dyn_id<T>(_ x: T) -> Dynamic { x }
let pair = (dyn_id(1), count: 2)
let valid = pair == (1, count: 2) and pair[0] == 1 and pair.labelAt(0) == #count and pair[1] == 2
"#;
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Inline(rejected_source.into())).expect("rejected inference retains fixed Tuple construction");
    let snapshot = program.semantic_snapshot.as_ref().expect("semantic snapshot");
    let rejected_tuple = snapshot
        .callable_analyses
        .iter()
        .filter(|(id, _)| *id.module() == program.entry)
        .flat_map(|(_, analysis)| analysis.tuple_constructions.values())
        .find(|row| {
            matches!(
                row.contributions.as_ref(),
                [
                    Contribution::Positional { .. },
                    Contribution::Labeled {
                        label: LabelEvidence::Exact { symbol, key_expression: None },
                        ..
                    }
                ] if symbol.as_ref() == "count"
            )
        })
        .expect("rejected-inference Tuple construction product");
    assert_eq!(rejected_tuple.result_type, None);
    assert!(rejected_tuple.contributions.iter().all(|contribution| matches!(
        contribution,
        Contribution::Positional { value_type: None, .. } | Contribution::Labeled { value_type: None, .. }
    )));

    let mut vm = VM::new();
    vm.run_compiled(&program).expect("rejected-inference Tuple executes");
    let entry_module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(vm.heap.module(entry_module).get(vm.interner.find("valid").unwrap()), Some(Value::bool(true)));
    let pair = vm.heap.module(entry_module).get(vm.interner.find("pair").unwrap()).unwrap();
    assert!(vm.tuple_view_value(pair).is_some());
    assert!(vm.pack_view_value(pair).is_none());

    // Control: without a rejected generic owner, the sibling literal retains its Int type claim.
    let control_source = r#"
fn non_generic_dyn(_ x: Int) -> Dynamic { x }
let pair = (non_generic_dyn(1), count: 2)
"#;
    let control_program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(control_source.into())).expect("control Tuple construction");
    let control_snapshot = control_program.semantic_snapshot.as_ref().expect("control semantic snapshot");
    let control_tuple = control_snapshot
        .callable_analyses
        .iter()
        .filter(|(id, _)| *id.module() == control_program.entry)
        .flat_map(|(_, analysis)| analysis.tuple_constructions.values())
        .find(|row| {
            matches!(
                row.contributions.as_ref(),
                [
                    Contribution::Positional { .. },
                    Contribution::Labeled {
                        label: LabelEvidence::Exact { symbol, key_expression: None },
                        ..
                    }
                ] if symbol.as_ref() == "count"
            )
        })
        .expect("control Tuple construction product");
    assert!(matches!(
        control_tuple.contributions.as_ref(),
        [
            Contribution::Positional { value_type: None, .. },
            Contribution::Labeled { value_type: Some(_), .. }
        ]
    ));
}

#[test]
fn tuple_proper_member_source_execution() {
    let source = r#"
type Open = (Int, *: String, ready: Bool)
fn p(_ x: Open::Positionals) -> Open::Positionals { x }
fn l(_ x: Open::Labeled) -> Open::Labeled { x }
fn a(_ x: Open::At<1>) -> Open::At<1> { x }
let positional = p((7, "s"))
let labeled = l((ready: true))
let valid = positional.size == 2 and labeled.labelAt(0) == #ready and a(true) == true and a("s") == "s"
"#;
    let (vm, module) = run_inline(source).expect("proper Tuple members should check and execute");
    assert_eq!(vm.heap.module(module).get(vm.interner.find("valid").unwrap()), Some(Value::bool(true)));
}

/// An explicit artifact path makes the same execution probes usable in a
/// fresh process with source bootstrap denied. Do not allow fallback to a
/// source-backed compiler when this test authority was supplied.
fn run_tuple_source(source: &str) -> Result<(VM, telos_core::heap::ObjRef), telos_core::error::VmDriveError> {
    let Some(path) = std::env::var_os("TELOS_TEST_G4_ARTIFACT") else {
        return run_inline(source);
    };
    let artifact = telos_core::modules::canonical_artifact::load_universe_telosc(std::path::Path::new(&path), &Default::default())
        .expect("validated full Universe artifact");
    assert!(artifact.has_portable_executable());
    let package = tempfile::tempdir().expect("tuple project fixture");
    std::fs::write(package.path().join(".telos"), "expose .main\n").unwrap();
    std::fs::write(package.path().join("main.telos"), source).unwrap();
    let program = artifact
        .compile_user_entry(EntrySelection::Package(package.path().to_path_buf()))
        .map_err(PhError::from)?;
    let mut vm = artifact.new_vm().expect("artifact VM");
    vm.run_compiled(&program)?;
    let entry_id = program
        .initialization_order
        .iter()
        .find(|id| !id.project.is_universe() && id.path.to_string() == "main")
        .expect("main fixture module");
    let module = vm.module_registry.get(entry_id).unwrap().object;
    assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    Ok((vm, module))
}

#[test]
fn tuple_legacy_public_at_checked_execution() {
    let source = r#"
let t = (10, 20, last: 30)
let first = t.at(0).unwrapOr(-999)
let last = t.at(-1).unwrapOr(-999)
let before = t.at(-4)
let after = t.at(3)
let huge = t.at(1000000000000000000000000000000000000)
let none = Option<Never>::None
let valid = first == 10 and last == 30 and before == none and after == none and huge == none
"#;
    let (vm, module) = run_tuple_source(source).expect("checked source must execute the transitional public Tuple at contract");
    assert_eq!(vm.heap.module(module).get(vm.interner.find("valid").unwrap()), Some(Value::bool(true)));
}

#[test]
fn tuple_native_get_symbol_broad_carrier_identity() {
    use telos_native_meta::{NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};

    let source = r#"
let t = (10, ready: true, name: "x")
let ready = t.get(#ready)
let name = t.get(#name)
let missing = t.get(#missing)
let valid = ready == Option<Bool | String>::Some(true) and name == Option<Bool | String>::Some("x") and missing == Option<Bool | String>::None
"#;
    let (vm, module) = run_tuple_source(source).expect("checked native broad Tuple Symbol lookup");
    assert_eq!(vm.heap.module(module).get(vm.interner.find("valid").unwrap()), Some(Value::bool(true)));

    let tuple = vm.universe.classes.resolve(UniverseKey::Tuple);
    let method = vm
        .heap
        .class(tuple)
        .get_method(vm.interner.find("get(_)").unwrap())
        .expect("installed public Tuple.get");
    let implementation = vm.typing_registry.method_implementations.get(method).expect("native provenance");
    assert_eq!(
        implementation.key,
        Some(PrimitiveKey {
            owner: UniverseKey::Tuple,
            side: NativeDispatch::Instance,
            selector: "get(_)",
            arm: "",
        })
    );
    assert_eq!(implementation.abi, Some(PrimitiveAbi::Shape));
}

/// Compile a source module with project ownership so imports resolve in both
/// source and validated-artifact runs.
fn run_tuple_project(source: &str) -> Result<(VM, telos_core::heap::ObjRef), telos_core::error::VmDriveError> {
    let project = tempfile::tempdir().expect("tuple project fixture");
    std::fs::write(project.path().join(".telos"), "expose .main\n").unwrap();
    std::fs::write(project.path().join("main.telos"), source).unwrap();
    let (mut vm, program) = if let Some(path) = std::env::var_os("TELOS_TEST_G4_ARTIFACT") {
        let artifact = telos_core::modules::canonical_artifact::load_universe_telosc(std::path::Path::new(&path), &Default::default())
            .expect("validated full Universe artifact");
        assert!(artifact.has_portable_executable());
        let program = artifact
            .compile_user_entry(EntrySelection::Package(project.path().to_path_buf()))
            .map_err(PhError::from)?;
        (artifact.new_vm().expect("artifact VM"), program)
    } else {
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Package(project.path().to_path_buf())).map_err(PhError::from)?;
        (VM::new(), program)
    };
    vm.run_compiled(&program)?;
    let entry = program
        .initialization_order
        .iter()
        .find(|id| !id.project.is_universe() && id.path.to_string() == "main")
        .expect("main fixture module");
    let module = vm.module_registry.get(entry).unwrap().object;
    Ok((vm, module))
}

#[test]
fn tuple_native_raising_subscript_routes() {
    let source = r#"
from universe.diagnostic.argument import IndexError, KeyError
let t = (10, ready: true, name: "x")
let first = t[0]
let last = t[-1]
let ready = t[#ready]
let name = t[#name]
fn runtimeIndex(_ tuple: (Int, ready: Bool, name: String), _ index: Int) -> Int | Bool | String { tuple[index] }
fn runtimeLabel(_ tuple: (Int, ready: Bool, name: String), _ label: Symbol) -> Bool | String { tuple[label] }
let mut indexRejected = false
let mut labelRejected = false
try { let _ = runtimeIndex(t, 99) } catch e { indexRejected = IndexError.hasInstance(e) }
try { let _ = runtimeLabel(t, #missing) } catch e { labelRejected = KeyError.hasInstance(e) }
let valid = first == 10 and last == "x" and ready == true and name == "x" and indexRejected and labelRejected
"#;
    let (vm, module) = run_tuple_project(source).expect("typed native Tuple subscripts must execute");
    assert_eq!(vm.heap.module(module).get(vm.interner.find("valid").unwrap()), Some(Value::bool(true)));
}

#[test]
fn tuple_raising_subscript_rejects_static_impossible_keys() {
    for source in ["let t = (10, ready: true)\nlet _ = t[99]\n", "let t = (10, ready: true)\nlet _ = t[#missing]\n"] {
        let error = run_tuple_source(source).err().expect("statically impossible raising Tuple lookup must reject");
        assert!(format!("{error:?}").contains("type.tuple.impossible_lookup"), "{error:?}");
    }
}

#[test]
fn tuple_native_at_broad_carrier_identity() {
    use telos_core::typing::{RuntimeStaticArgument, identity, inspect};
    use telos_native_meta::{NativeDispatch, PrimitiveAbi, PrimitiveKey, UniverseKey};
    let source = r#"
fn lookup(_ t: (Int, String, last: Bool), _ index: Int) -> Option<Int | String | Bool> { t.at(index) }
let t = (10, "text", last: true)
let first = lookup(t, 0)
let second = lookup(t, 1)
let last = lookup(t, -1)
let miss = lookup(t, 3)
let huge = lookup(t, -1000000000000000000000000000000000000)
let expected = Option<Int | String | Bool>::None
let empty = ().at(0)
let emptyExpected = Option<Never>::None
fn widened(_ t: (Any, String), _ index: Int) -> Option<Any> { t.at(index) }
let wider = widened((10, "text"), 0)
let widerMiss = widened((10, "text"), 2)
let widerExpected = Option<Any>::None
"#;
    let (vm, module) = run_tuple_source(source).expect("checked native broad Tuple lookup");
    let read = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    let tuple = vm.universe.classes.resolve(UniverseKey::Tuple);
    let method = vm
        .heap
        .class(tuple)
        .get_method(vm.interner.find("at(_)").unwrap())
        .expect("installed public Tuple.at");
    let implementation = vm.typing_registry.method_implementations.get(method).expect("native provenance");
    assert_eq!(
        implementation.key,
        Some(PrimitiveKey {
            owner: UniverseKey::Tuple,
            side: NativeDispatch::Instance,
            selector: "at(_)",
            arm: ""
        })
    );
    assert_eq!(implementation.abi, Some(PrimitiveAbi::Shape));
    let metadata = vm.typing_registry.method_semantics.get(method).expect("native semantic metadata");
    let loaded = vm.typing_registry.get_pool(metadata.pool).unwrap();
    let record = &loaded.bundle.callables[metadata.record.0 as usize];
    assert_eq!(
        record.callable,
        telos_semantic::metadata::stable_identity::to_stable_callable(&telos_semantic::identity::CallableId::new(
            telos_semantic::core_surface::universe_declaration(UniverseKey::Tuple),
            telos_common::selector::Selector::method("at", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
            telos_semantic::identity::DispatchSide::Instance
        ))
    );
    let exact = |name| {
        vm.adt_registry
            .specialization(vm.runtime_sum_specialization_of(read(name)).expect("specialized Option"))
            .unwrap()
            .exact_type
    };
    // Explicit associated case construction retains an ExactCase form in
    // the sum specialization. Compare its enclosing application, not the
    // case constructor's narrower classifier, to the native result.
    let expected_application = |name| {
        use telos_core::typing::{RuntimeOverlayTypeNode, RuntimeTypeRef};
        use telos_type_meta::type_node::TypeNode;
        match exact(name) {
            RuntimeTypeRef::Base { pool, node } => match &vm.typing_registry.get_pool(pool).unwrap().bundle.types[node.0 as usize].form {
                TypeNode::ExactCase { enum_type, .. } => RuntimeTypeRef::Base { pool, node: *enum_type },
                other => panic!("expected control exact case, got {other:?}"),
            },
            RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id).unwrap() {
                RuntimeOverlayTypeNode::ExactCase { enum_type, .. } => *enum_type,
                other => panic!("expected control exact case, got {other:?}"),
            },
        }
    };
    let expected = expected_application("expected");
    for name in ["first", "second", "last", "miss", "huge"] {
        assert!(matches!(
            inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact(name))
                .unwrap()
                .as_slice(),
            [RuntimeStaticArgument::Term(_)]
        ));
        assert!(
            identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, exact(name), expected),
            "{name}: expected {} ({expected:?}), got {} ({:?}); expected args {:?}, actual args {:?}",
            inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, expected),
            inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, exact(name)),
            exact(name),
            inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, expected),
            inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact(name))
        );
    }
    assert!(read("miss").is_none());
    assert!(read("huge").is_none());
    assert!(read("empty").is_none());
    assert!(identity::equivalent(
        &vm.runtime_typing_context,
        &vm.typing_registry,
        exact("empty"),
        expected_application("emptyExpected")
    ));
    assert!(matches!(
        inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, expected)
            .unwrap()
            .as_slice(),
        [RuntimeStaticArgument::Term(_)]
    ));
    for name in ["wider", "widerMiss"] {
        assert!(
            identity::equivalent(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                exact(name),
                expected_application("widerExpected")
            ),
            "{name}: widened semantic receiver must retain Option<Any>, got {}",
            inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, exact(name))
        );
    }
    assert!(read("widerMiss").is_none());
}

#[test]
fn tuple_native_at_broad_generic_and_bound_routes() {
    let source = r#"
class Lookup {
    Self.generic<***Es>(_ t: Tuple<***Es>, _ index: Int) -> Option<Tuple<***Es>::Element> {
        t.at(index)
    }
}
let t = (10, "text")
let genericHit = Lookup.generic<***(Int, String)>(t, 0)
let genericMiss = Lookup.generic<***(Int, String)>(t, 2)
let reader = &t.at(_)
let boundHit = reader.call(0)
"#;
    let (vm, module) = run_tuple_source(source).expect("native broad Tuple explicit generic and bound family call routes");
    let read = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(vm.unwrap_some_value(read("genericHit")), Some(Value::int(10)));
    assert!(read("genericMiss").is_none());
    assert_eq!(vm.unwrap_some_value(read("boundHit")), Some(Value::int(10)));
    let exact = |name| {
        vm.adt_registry
            .specialization(vm.runtime_sum_specialization_of(read(name)).expect("specialized Option"))
            .unwrap()
            .exact_type
    };
    for name in ["genericMiss", "boundHit"] {
        assert!(telos_core::typing::identity::equivalent(
            &vm.runtime_typing_context,
            &vm.typing_registry,
            exact(name),
            exact("genericHit")
        ));
    }
}

#[test]
fn tuple_native_at_broad_open_receiver() {
    let source = r#"
type Open = (Int, *: String, ready: Bool)
fn read(_ t: Open, _ index: Int) -> Option<Int | String | Bool> {
    t.at(index)
}
let hit = read((7, ready: true), -1)
let tailHit = read((7, "tail", ready: true), 1)
let miss = read((7, ready: false), 9)
let expected = Option<Int | String | Bool>::None
type Both = (Int, *: String, ready: Bool, **: Symbol)
fn readBoth(_ t: Both, _ index: Int) -> Option<Int | String | Bool | Symbol> {
    t.at(index)
}
let bothHit = readBoth((7, ready: true, extra: #tail), -1)
let bothMiss = readBoth((7, ready: false), 9)
let bothExpected = Option<Int | String | Bool | Symbol>::None
"#;
    let (vm, module) = run_tuple_source(source).expect("native broad Tuple open receiver");
    let read = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(vm.unwrap_some_value(read("hit")), Some(Value::bool(true)));
    assert!(vm.unwrap_some_value(read("tailHit")).is_some());
    assert!(read("miss").is_none());
    let exact = |name| {
        vm.adt_registry
            .specialization(vm.runtime_sum_specialization_of(read(name)).expect("specialized Option"))
            .unwrap()
            .exact_type
    };
    for name in ["tailHit", "miss"] {
        assert!(telos_core::typing::identity::equivalent(
            &vm.runtime_typing_context,
            &vm.typing_registry,
            exact(name),
            exact("hit")
        ));
    }
    // Union member display order is not semantic identity. Compare to the
    // enclosing application of an explicitly specialized control case.
    use telos_core::typing::{RuntimeOverlayTypeNode, RuntimeTypeRef};
    use telos_type_meta::type_node::TypeNode;
    let expected_application = |name| match exact(name) {
        RuntimeTypeRef::Base { pool, node } => match &vm.typing_registry.get_pool(pool).unwrap().bundle.types[node.0 as usize].form {
            TypeNode::ExactCase { enum_type, .. } => RuntimeTypeRef::Base { pool, node: *enum_type },
            other => panic!("expected control exact case, got {other:?}"),
        },
        RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id).unwrap() {
            RuntimeOverlayTypeNode::ExactCase { enum_type, .. } => *enum_type,
            other => panic!("expected control exact case, got {other:?}"),
        },
    };
    assert!(vm.unwrap_some_value(read("bothHit")).is_some());
    assert!(read("bothMiss").is_none());
    for (name, control) in [("hit", "expected"), ("bothHit", "bothExpected"), ("bothMiss", "bothExpected")] {
        assert!(
            telos_core::typing::identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, exact(name), expected_application(control)),
            "{name}: {}",
            telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, exact(name))
        );
    }
}

#[test]
fn tuple_mandatory_precise_result_source_execution() {
    let source = r#"
const key: Int = 1
class Probe {
    Self.staticAt<I: Int>(_ t: (Int, String)) -> Option<(Int, String)::At<I>> { t.at(I) }
    Self.forwardAt<J: Int>(_ t: (Int, String)) -> Option<(Int, String)::At<J>> { Probe.staticAt<J>(t) }
    Self.read(_ t: (Int, String)) -> Option<Int> { t.at(0) }
    Self.generic<T>(_ t: (T, String)) -> Option<(T, String)::At<0>> { t.at(0) }
    Self.genericMiss<T>(_ t: (T, String)) -> Option<(T, String)::At<2>> { t.at(2) }
    Self.genericLast<T>(_ t: (T, String)) -> Option<(T, String)::At<-1>> { t.at(-1) }
    Self.miss(_ t: (Int, String)) -> Option<Never> { t.at(2) }
    Self.widened(_ t: (Any, String)) -> Option<String> { t.at(1) }
    readLocal(_ t: (Int, String)) -> Option<String> { t.at(1) }
    Self.open(_ t: (Int, *: String, ready: Bool, **: Symbol)) -> Option<Int> { t.at(0) }
    Self.signed(_ t: (Int, String)) -> Option<String> { t.at(-1) }
    Self.positive(_ t: (Int, String)) -> Option<String> { t.at(+1) }
    Self.constant(_ t: (Int, String)) -> Option<String> { t.at(key) }
    Self.local(_ t: (Int, String)) -> Option<Never> {
        let first = t.at(0)
        let absent = t.at(2)
        absent
    }
    Self.sequence(_ t: (Int, String)) -> Option<String> {
        let first = t.at(0)
        let absent = t.at(2)
        t.at(1)
    }
}
let staticHuge = Probe.staticAt<1000000000000000000000000000000000000>((7, "text"))
let staticNegative = Probe.staticAt<-1000000000000000000000000000000000000>((7, "text"))
let staticForwarded = Probe.forwardAt<-1>((7, "text"))
let hit = Probe.read((7, "text"))
let genericInt = Probe.generic<Int>((7, "text"))
let genericBool = Probe.generic<Bool>((true, "text"))
let genericMiss = Probe.genericMiss<Int>((7, "text"))
let genericLast = Probe.genericLast<Bool>((true, "text"))
let miss = Probe.miss((7, "text"))
let widened = Probe.widened((7, "text"))
let sequence = Probe.sequence((7, "text"))
let local = Probe.local((7, "text"))
fn localRead(_ t: (Int, String)) -> Option<Int> { t.at(0) }
let moduleHit = localRead((7, "text"))
let instanceHit = Probe().readLocal((7, "text"))
let openHit = Probe.open((7, "text", ready: true, extra: #tail))
let signed = Probe.signed((7, "text"))
let positive = Probe.positive((7, "text"))
let constant = Probe.constant((7, "text"))
"#;
    let (vm, module) = run_tuple_source(source).expect("checked source precise Tuple calls");
    let read = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert!(read("miss").is_none());
    assert!(read("genericMiss").is_none());
    assert!(read("staticHuge").is_none() && read("staticNegative").is_none());
    assert!(vm.unwrap_some_value(read("staticForwarded")).is_some());
    for (name, expected) in [
        ("staticHuge", "Never"),
        ("staticNegative", "Never"),
        ("staticForwarded", "String"),
        ("genericInt", "Int"),
        ("genericBool", "Bool"),
        ("genericMiss", "Never"),
        ("genericLast", "String"),
        ("hit", "Int"),
        ("miss", "Never"),
        ("widened", "String"),
        ("sequence", "String"),
        ("local", "Never"),
        ("signed", "String"),
        ("positive", "String"),
        ("constant", "String"),
        ("moduleHit", "Int"),
        ("instanceHit", "String"),
        ("openHit", "Int"),
    ] {
        let exact = vm
            .adt_registry
            .specialization(vm.runtime_sum_specialization_of(read(name)).unwrap())
            .unwrap()
            .exact_type;
        let args = telos_core::typing::inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact).unwrap();
        let [telos_core::typing::RuntimeStaticArgument::Term(payload)] = args.as_slice() else {
            panic!("invalid Option payload {args:?}")
        };
        assert_eq!(
            telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, *payload),
            expected
        );
    }
}

#[test]
fn tuple_dependent_endpoint_getters() {
    use telos_compiler_artifact::{
        container::TeloscContainerView,
        executable::{
            image::{ExecutableImageLimitsV1, ExecutableImageV1},
            instruction::PortableInstructionV1,
            prototype::PrototypeOwnerV1,
        },
        limits::ValidationLimits,
        section::SectionKind,
        semantic::world::{CallableTupleAtKeyV1, CallableTupleAtResultV1, SemanticWorldV4},
    };
    use telos_type_meta::{
        allocation::AllocationBudget,
        identity::{StableCallableOwnerRef, StableDispatchSide},
    };
    let limits = ValidationLimits::default();
    let path = std::env::var_os("TELOS_TEST_G4_ARTIFACT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../artifacts/universe.telosc")));
    let bytes = std::fs::read(path).unwrap();
    let view = TeloscContainerView::parse(&bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(view.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    let image = ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(512 * 1024 * 1024),
    )
    .unwrap();
    let owner = StableCallableOwnerRef::Declaration(telos_semantic::metadata::stable_identity::to_stable_declaration(
        &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple),
    ));
    for (selector, literal) in [("first", 0i64), ("last", -1i64)] {
        let analysis = world
            .callable_analyses
            .iter()
            .find(|row| row.callable.owner == owner && row.callable.side == StableDispatchSide::Instance && row.callable.selector.as_ref() == selector)
            .unwrap();
        let [at] = analysis.tuple_at.0.as_slice() else {
            panic!("{selector}: missing unique Tuple observation");
        };
        assert!(
            matches!(at.result, CallableTupleAtResultV1::RequiredSymbolic { .. }),
            "{selector}: {:?}",
            at.result
        );
        assert!(if literal == 0 {
            matches!(at.key, CallableTupleAtKeyV1::Literal { .. })
        } else {
            matches!(at.key, CallableTupleAtKeyV1::SignedLiteral { .. })
        });
        let prototype = image
            .prototypes
            .iter()
            .find(|p| {
                matches!(&p.owner, PrototypeOwnerV1::Callable { callable }
            if callable == &analysis.callable)
            })
            .unwrap();
        assert!(matches!(prototype.code.first(), Some(PortableInstructionV1::GetSelf {})));
        let site = prototype
            .send_sites
            .iter()
            .find_map(|s| s.tuple_at.as_ref())
            .expect("mandatory getter descriptor");
        assert_eq!(site.receiver_slot, 0);
        if image.compatibility.executable_schema >= telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V42 {
            assert_eq!(site.literal_bits, 0);
        } else {
            assert_eq!(site.literal_bits, literal as u64);
        }
        assert_eq!(site.expression, at.expression);
    }
    let (vm, module) = run_tuple_source(
        r#"
let row = (7, first: "field", last: true)
let first = row.first
let last = row.last
let emptyFirst = ().first
let emptyLast = ().last
fn widened(_ t: (Any, String)) -> Option<Any> { t.first }
fn openLast(_ t: (Int, *: String, ready: Bool)) -> Option<Bool> { t.last }
let wide = widened((7, "text"))
let open = openLast((7, "text", ready: false))
"#,
    )
    .expect("dependent Tuple endpoint getters");
    let read = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    for (name, expected) in [
        ("first", "Int"),
        ("last", "Bool"),
        ("emptyFirst", "Never"),
        ("emptyLast", "Never"),
        ("wide", "Any"),
        ("open", "Bool"),
    ] {
        let value = read(name);
        assert_eq!(value.is_none(), expected == "Never", "{name}");
        let exact = vm
            .adt_registry
            .specialization(vm.runtime_sum_specialization_of(value).unwrap())
            .unwrap()
            .exact_type;
        let args = telos_core::typing::inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, exact).unwrap();
        let [telos_core::typing::RuntimeStaticArgument::Term(payload)] = args.as_slice() else {
            panic!("invalid Option payload {args:?}")
        };
        assert_eq!(
            telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, *payload),
            expected,
            "{name}"
        );
    }
}

/// The nullary covering-impl receiver profile must be authenticated even
/// when the attacker changes semantic and executable evidence together.
#[test]
fn tuple_endpoint_artifact_rejects_forgery() {
    use telos_compiler_artifact::{
        container::{TeloscContainerBuilder, TeloscContainerView},
        digest::{ArtifactDigest, DOMAIN_SEMANTIC_WORLD},
        executable::{
            constant::{ConstantRecipeV1, MethodBodyV1},
            image::{ExecutableImageLimitsV1, ExecutableImageV1},
            prototype::PrototypeOwnerV1,
        },
        limits::ValidationLimits,
        section::SectionKind,
        semantic::world::{CallableTupleAtResultV1, SemanticWorldV4},
    };
    use telos_type_meta::{
        allocation::AllocationBudget,
        identity::{StableCallableOwnerRef, StableDispatchSide},
    };
    let limits = ValidationLimits::default();
    let path = std::env::var_os("TELOS_TEST_G4_ARTIFACT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../artifacts/universe.telosc")));
    let bytes = std::fs::read(path).unwrap();
    let view = TeloscContainerView::parse(&bytes, &limits).unwrap();
    let world = SemanticWorldV4::decode(view.require_section(SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
    let image = ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).unwrap(),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(512 * 1024 * 1024),
    )
    .unwrap();
    let owner = StableCallableOwnerRef::Declaration(telos_semantic::metadata::stable_identity::to_stable_declaration(
        &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple),
    ));
    let endpoint = |selector: &str| {
        world
            .callable_analyses
            .iter()
            .position(|row| row.callable.owner == owner && row.callable.side == StableDispatchSide::Instance && row.callable.selector.as_ref() == selector)
            .unwrap()
    };
    let first = endpoint("first");
    let last = endpoint("last");
    let first_id = world.callable_analyses[first].callable.clone();
    let last_id = world.callable_analyses[last].callable.clone();
    let definition = world.callable_definitions.iter().position(|row| row.callable == first_id).unwrap();
    let first_prototype = image
        .prototypes
        .iter()
        .position(|p| matches!(&p.owner, PrototypeOwnerV1::Callable { callable } if callable == &first_id))
        .unwrap();
    let last_prototype = image
        .prototypes
        .iter()
        .position(|p| matches!(&p.owner, PrototypeOwnerV1::Callable { callable } if callable == &last_id))
        .unwrap();

    let original_world = view.require_section(SectionKind::SemanticWorld).unwrap();
    let original_exec = view.require_section(SectionKind::Executable).unwrap();
    let admit = |semantic: &[u8], executable: &[u8]| {
        let mut header = view.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        header.semantic_digest = ArtifactDigest::digest_domain(DOMAIN_SEMANTIC_WORLD, semantic);
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in view.directory() {
            let section = match entry.kind {
                SectionKind::SemanticWorld => semantic.to_vec(),
                SectionKind::Executable => executable.to_vec(),
                _ => view.require_section(entry.kind).unwrap().to_vec(),
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
        }
        telos_core::modules::canonical_artifact::load_universe_telosc_from_bytes(&builder.build().unwrap(), &limits)
    };
    assert!(admit(original_world, original_exec).is_ok(), "unmodified endpoint authority must admit");
    let mut no_first_site = image.clone();
    for site in &mut no_first_site.prototypes[first_prototype].send_sites {
        site.tuple_at = None;
    }
    let no_first_site = no_first_site.encode().unwrap();
    for mutation in 0..6 {
        let mut hostile = world.clone();
        let executable = match mutation {
            0 => &no_first_site[..],
            1 => {
                let row = &mut hostile.callable_analyses[first].tuple_at.0[0];
                let CallableTupleAtResultV1::RequiredSymbolic { payload, result } = row.result else {
                    panic!("required endpoint result")
                };
                row.result = CallableTupleAtResultV1::Symbolic { payload, result };
                &no_first_site[..]
            }
            2 => {
                hostile.callable_analyses[first].tuple_at.0.clear();
                &no_first_site[..]
            }
            3 => {
                hostile.callable_definitions[definition].inherent_body_context.as_mut().unwrap().covering = None;
                original_exec
            }
            4 => {
                let wrong_head = hostile.callable_analyses[first].tuple_at.0[0]
                    .option_origin
                    .expect("safe lookup row has Option origin");
                hostile.callable_definitions[definition]
                    .inherent_body_context
                    .as_mut()
                    .unwrap()
                    .source_target_head = wrong_head;
                original_exec
            }
            5 => {
                hostile.callable_definitions[definition].inherent_body_context.as_mut().unwrap().covering = None;
                hostile.callable_analyses[first].tuple_at.0.clear();
                &no_first_site[..]
            }
            _ => unreachable!(),
        };
        let semantic = hostile.encode().expect("structurally encoded hostile endpoint evidence");
        let error = admit(&semantic, executable)
            .err()
            .unwrap_or_else(|| panic!("endpoint mutation {mutation} admitted"));
        eprintln!("endpoint mutation {mutation}: {error:?}");
        let detail = format!("{error:?}");
        assert!(
            detail.contains("Tuple at")
                || detail.contains("covering")
                || detail.contains("callable definition")
                || detail.contains("fingerprint")
                || detail.contains("body context"),
            "unexpected rejection {mutation}: {detail}"
        );
    }
    // Keep the original semantic products, owners, bytecode and send sites.
    // Swap only the actual installed method bodies (both are nullary).
    let mut hostile = image.clone();
    let method = |prototype_index| {
        image
            .constants
            .iter()
            .enumerate()
            .find_map(|(index, constant)| {
                let ConstantRecipeV1::Method { recipe } = constant else {
                    return None;
                };
                let MethodBodyV1::Closure { template } = recipe.body else {
                    return None;
                };
                let ConstantRecipeV1::ClosureTemplate { prototype, .. } = image.constants.get(template.0 as usize)? else {
                    return None;
                };
                (prototype.0 as usize == prototype_index).then_some((index, template))
            })
            .expect("endpoint method installation")
    };
    let (first_method, first_template) = method(first_prototype);
    let (last_method, last_template) = method(last_prototype);
    let ConstantRecipeV1::Method { recipe } = &mut hostile.constants[first_method] else {
        unreachable!()
    };
    recipe.body = MethodBodyV1::Closure { template: last_template };
    let ConstantRecipeV1::Method { recipe } = &mut hostile.constants[last_method] else {
        unreachable!()
    };
    recipe.body = MethodBodyV1::Closure { template: first_template };
    let error = admit(original_world, &hostile.encode().unwrap())
        .err()
        .expect("swapped endpoint installations admitted");
    assert!(
        format!("{error:?}").contains("no exact callable installation"),
        "unexpected installation rejection: {error:?}"
    );
}

/// Exercise the semantic authority boundary independently of transport
/// fingerprints. These are deliberately modified relocated products, not
/// forged receipts and not a second artifact admission implementation.
#[test]
fn tuple_endpoint_semantic_replay_rejects_erasure() {
    use std::sync::Arc;
    use telos_semantic::{
        checker::CallableAnalysisTable,
        core_surface::tuple_calls::{validate_canonical_tuple_endpoint_obligations, validate_tuple_at_observation_prefix},
        identity::{CallableId, DispatchSide},
        parent_map::ParentMap,
        types::outcome::{CancellationToken, QueryBudget},
    };
    let path = std::env::var_os("TELOS_TEST_G4_ARTIFACT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../artifacts/universe.telosc")));
    let artifact = telos_core::modules::canonical_artifact::load_universe_telosc(&path, &Default::default()).unwrap();
    let snapshot = artifact.formal_image.snapshot();
    let caller = CallableId::new(
        telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple),
        telos_common::selector::Selector::getter("first").unwrap(),
        DispatchSide::Instance,
    );
    let replay = |candidate: &telos_semantic::SemanticSnapshot| {
        validate_canonical_tuple_endpoint_obligations(candidate)?;
        validate_tuple_at_observation_prefix(candidate, snapshot, &mut QueryBudget::new(1_000_000), &CancellationToken::new())
    };
    replay(snapshot).expect("unmodified endpoint replay");
    for mutation in 0..5 {
        let mut candidate = (**snapshot).clone();
        let mut definitions = ParentMap::default();
        for (id, definition) in snapshot.callable_definitions.iter() {
            let mut definition = definition.clone();
            if id == &caller && matches!(mutation, 0 | 2 | 3) {
                let context = definition.inherent_body_context.as_mut().unwrap();
                if mutation == 3 {
                    let parameter = context.covering.as_ref().unwrap().impl_to_decl.keys().next().copied().unwrap();
                    // A same-kind declaration binder cannot masquerade as the
                    // covering implementation's own generic parameter.
                    let declaration = context.covering.as_ref().unwrap().impl_to_decl[&parameter];
                    context.generic_signature.as_mut().unwrap().parameters = Box::new([declaration]);
                } else {
                    context.covering = None;
                }
            }
            definitions.insert(id.clone(), definition);
        }
        candidate.callable_definitions = Arc::new(definitions);
        let mut analyses = CallableAnalysisTable::new();
        for (id, body) in snapshot.callable_analyses.iter() {
            if id == &caller && mutation == 4 {
                continue;
            }
            let body = if id == &caller && matches!(mutation, 1 | 2) {
                let mut body = (**body).clone();
                body.expressions = body
                    .expressions
                    .iter()
                    .map(|(id, expression)| {
                        let mut expression = expression.clone();
                        expression.tuple_at_source_observation = None;
                        (*id, expression)
                    })
                    .collect();
                Arc::new(body)
            } else {
                Arc::clone(body)
            };
            analyses.insert_source(id.clone(), body).unwrap();
        }
        candidate.callable_analyses = Arc::new(analyses);
        let error = replay(&candidate).expect_err(&format!("semantic endpoint mutation {mutation} admitted"));
        assert!(
            error.contains("mandatory Tuple at result") || error.contains("dependent Tuple endpoint"),
            "{mutation}: {error}"
        );
    }
}
