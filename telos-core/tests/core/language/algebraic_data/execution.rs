//! ADT / GADT runtime, associated resolution, and family lowering tests (Part 4).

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
fn enum_singletons_and_independent_payload_cases_are_exact() {
    let src = r#"
data Status {
  Pending
  Active(code: Int)
}

let p1 = Status::Pending
let p2 = Status::Pending
let a1 = Status::Active(code: 42)
let a2 = Status::Active(code: 42)

let same_singleton = p1 === p2
let same_constructors = a1 === a2
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let same_singleton_sym = vm.interner.find("same_singleton").unwrap();
    let same_constructors_sym = vm.interner.find("same_constructors").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(same_singleton_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(main_mod).get(same_constructors_sym), Some(Value::bool(true)));
}

#[test]
fn singleton_access_and_nullary_construction_are_exact_within_each_case() {
    let src = r#"
data CustomOption {
  None
  Nullary()
}

let s1 = CustomOption::None
let s2 = CustomOption::None
let n1 = CustomOption::Nullary()
let n2 = CustomOption::Nullary()

let singletons_canonical = s1 === s2
let nullaries_same = n1 === n2
let cases_distinct = not (s1 === n1)
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let singletons_canonical_sym = vm.interner.find("singletons_canonical").unwrap();
    let nullaries_same_sym = vm.interner.find("nullaries_same").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(singletons_canonical_sym), Some(Value::bool(true)));
    assert_eq!(vm.heap.module(main_mod).get(nullaries_same_sym), Some(Value::bool(true)));
    assert_eq!(
        vm.heap.module(main_mod).get(vm.interner.find("cases_distinct").unwrap()),
        Some(Value::bool(true))
    );
}

#[test]
fn enum_case_payloads_are_readable_by_declared_field() {
    let src = r#"
data Shape {
  Circle(r: Int)
  Rectangle(w: Int, h: Int)
}

let c = Shape::Circle(r: 10)
let r = Shape::Rectangle(w: 20, h: 30)
let r_w = r.w
let r_h = r.h
let c_r = c.r
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let r_w_sym = vm.interner.find("r_w").unwrap();
    let r_h_sym = vm.interner.find("r_h").unwrap();
    let c_r_sym = vm.interner.find("c_r").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(r_w_sym), Some(Value::int(20)));
    assert_eq!(vm.heap.module(main_mod).get(r_h_sym), Some(Value::int(30)));
    assert_eq!(vm.heap.module(main_mod).get(c_r_sym), Some(Value::int(10)));
}

#[test]
fn variant_getter_metadata_keeps_same_named_case_owners_distinct() {
    use telos_type_meta::identity::StableCallableOwnerRef;

    let src = r#"
data Payload {
  Count(value: Int)
  Label(value: String)
}
let count = Payload::Count(value: 42)
let label = Payload::Label(value: "name")
let count_value = count.value
let label_value = label.value
"#;
    let (vm, module) = run_inline(src).expect("both projected getters execute");
    let mut records = Vec::new();
    for name in ["count", "label"] {
        let receiver = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        let variant = vm.adt_registry.variant_descriptor(vm.runtime_variant_of(receiver).unwrap()).unwrap();
        let class = vm.case_behavior_class(receiver).unwrap();
        let method = vm.heap.class(class).get_method(vm.interner.find("value").unwrap()).unwrap();
        let reference = vm.typing_registry.method_semantics.get(method).expect("getter metadata");
        let pool = vm.typing_registry.get_pool(reference.pool).unwrap();
        let record = &pool.bundle.callables[reference.record.0 as usize];
        let StableCallableOwnerRef::Variant(owner) = &record.callable.owner else {
            panic!("getter metadata must retain the variant owner");
        };
        assert_eq!(owner.selector.as_ref(), variant.semantic_id.selector.encode());
        assert_eq!(record.callable.selector.as_ref(), "value");
        assert!(record.parameters.is_empty());
        assert_eq!(record.is_final, Some(true));
        records.push(reference);
    }
    assert_ne!(records[0], records[1]);
}

#[test]
fn enum_root_instantiation_is_rejected() {
    let src = r#"
data Status {
  Pending
  Active(code: Int)
}

let s = Status()
"#;
    let res = run_inline(src);
    assert!(res.is_err());
}

#[test]
fn enum_case_payload_mutation_is_rejected() {
    let src = r#"
data Status {
  Active(code: Int)
}

let a = Status::Active(code: 42)
a.code = 99
"#;
    let res = run_inline(src);
    assert!(res.is_err());
}

#[test]
fn enum_case_methods_dispatch_through_nested_payloads() {
    let src = r#"
data Expr {
  Lit(val: Int)
  Add(left: Expr, right: Expr)
}

impl Expr::Lit(val: _) {
  eval() -> Int {
    self.val
  }
}

impl Expr::Add(left: _, right: _) {
  eval() -> Int {
    self.left.eval() + self.right.eval()
  }
}

let e1 = Expr::Lit(val: 5)
let e2 = Expr::Lit(val: 10)
let sum = Expr::Add(left: e1, right: e2)
let result = sum.eval()
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let result_sym = vm.interner.find("result").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(result_sym), Some(Value::int(15)));
}

#[test]
fn associated_behavior_invocations_dispatch_normally() {
    let src = r#"
class MathUtils {
  Self.add(a: Int, b: Int) -> Int {
    a + b
  }
}

let sum = MathUtils.add(a: 10, b: 20)
"#;
    let (vm, main_mod) = run_inline(src).expect("should run successfully");
    let sum_sym = vm.interner.find("sum").unwrap();
    assert_eq!(vm.heap.module(main_mod).get(sum_sym), Some(Value::int(30)));
}

#[test]
fn enum_product_storage_keeps_case_identity_and_traces_mixed_payloads() {
    let (mut vm, module) = run_inline(
        r#"
data Packed {
  First(_ f: Float, _ flag: Bool, _ text: String)
  Second(_ f: Float, _ flag: Bool, _ text: String)
  Big(_ value: Int)
}
let a = Packed::First(1.5, true, "child")
let b = Packed::Second(1.5, true, "child")
let big = Packed::Big(9223372036854775808)
let exact = big.value == 9223372036854775808
"#,
    )
    .expect("packed enum should execute");
    let get = |vm: &VM, name: &str| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    let a = get(&vm, "a");
    let b = get(&vm, "b");
    assert_ne!(vm.runtime_variant_of(a), vm.runtime_variant_of(b));
    let layout_of = |value: Value| {
        let telos_core::heap::Object::AdtCase(case) = vm.heap.get(value.as_obj().unwrap()) else {
            panic!("case")
        };
        assert_eq!(case.storage.word_len(), 4);
        case.storage.layout_id()
    };
    assert_eq!(layout_of(a), layout_of(b));
    let child = vm.case_payload_at(a, 2).unwrap();
    vm.force_gc();
    assert!(vm.heap.try_get(child.as_obj().unwrap()).is_some());
    assert_eq!(vm.case_payload_at(a, 0).unwrap(), Value::float(1.5));
    assert_eq!(vm.case_payload_at(a, 1).unwrap(), Value::bool(true));
    assert_eq!(get(&vm, "exact"), Value::bool(true));
}

#[test]
fn enum_variants_sharing_layout_retain_distinct_case_identity() {
    let (vm, module) = run_inline(
        r#"
data Shapes {
  Rect(w: Int, h: Int)
  Bounds(w: Int, h: Int)
}
let r = Shapes::Rect(w: 10, h: 20)
let b = Shapes::Bounds(w: 10, h: 20)
let same = r === b
let eq = r == b
"#,
    )
    .expect("enum shapes should execute");
    let get = |vm: &VM, name: &str| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    let same = get(&vm, "same");
    let eq = get(&vm, "eq");
    assert_eq!(same, Value::bool(false));
    assert_eq!(eq, Value::bool(false));
    let r = get(&vm, "r");
    let b = get(&vm, "b");
    assert_ne!(vm.runtime_variant_of(r), vm.runtime_variant_of(b));
}

#[test]
fn contextual_enum_construction_and_union_payload_patterns_execute() {
    let src = r#"
data Boxed<T> {
  some(_ value: T)
  none
}
data Other { other }
let singleton: Boxed<Int> = none
let qualified = Boxed<Int>::none
let same_singleton = singleton === qualified
let value: Boxed<Int> = some(42)
let extracted = match value { some(item) => item none => 0 }
// Keep both union branches reachable to the semantic checker; an immediate
// single-variant assignment can be flow-narrowed and makes _ redundant.
let union: Boxed<Int> | Other = if same_singleton { Boxed<Int>::some(7) } else { Other::other }
let union_payload = match union { some(item) => item _ => 0 }
"#;
    let (vm, main_mod) = run_inline(src).expect("contextual enum program should compile and run");
    for (name, expected) in [
        ("same_singleton", Value::bool(true)),
        ("extracted", Value::int(42)),
        ("union_payload", Value::int(7)),
    ] {
        let symbol = vm.interner.find(name).expect("binding symbol");
        assert_eq!(vm.heap.module(main_mod).get(symbol), Some(expected), "{name}");
    }
}

#[test]
fn contextual_enum_completion_mutable_while_let_executes() {
    let src = r#"
data Envelope<T> { some(_ value: T) none }
let mut state: Envelope<Int> = some(9)
let mut result: Int = 0
while let some(value) = state {
  result = result + value
  state = none
}
let once = result
let stopped: Envelope<Int> = state
"#;
    let (vm, module) = run_inline(src).expect("mutable contextual enum loop should compile and execute");
    let result = vm.interner.find("once").expect("exported result");
    assert_eq!(vm.heap.module(module).get(result), Some(Value::int(9)));
}

#[test]
fn generic_sum_exactness_preserves_phantom_types_and_recursive_payloads() {
    let (mut vm, module) = run_inline(
        r#"
data Tagged<T> {
  Empty
  Item(_ value: Int)
  Link(_ next: Tagged<T>)
}
let a = Tagged<Int>::Link(Tagged<Int>::Item(7))
let b = Tagged<Int>::Link(Tagged<Int>::Item(7))
let c = Tagged<String>::Link(Tagged<String>::Item(7))
let d = Tagged<Int>::Link(Tagged<Int>::Item(8))
let same = a === b
let different_type = not (a === c)
let different_payload = not (a === d)
let empty_type = not (Tagged<Int>::Empty === Tagged<String>::Empty)
let wrapped_a: Option<Tagged<Int>> = Option::Some(a)
let wrapped_b: Option<Tagged<Int>> = Option::Some(b)
let wrapped_same = wrapped_a === wrapped_b
class TaggedFactory {
  Self.make<T>(_ value: T) -> Tagged<T> = Tagged<T>::Item(7)
}
let direct = Tagged<Int>::Item(7)
let generic = TaggedFactory.make(42)
let generic_same = direct === generic
let generic_different = not (direct === TaggedFactory.make("witness"))
"#,
    )
    .expect("generic structural cases execute");
    for name in [
        "same",
        "different_type",
        "different_payload",
        "empty_type",
        "wrapped_same",
        "generic_same",
        "generic_different",
    ] {
        assert_eq!(vm.heap.module(module).get(vm.interner.find(name).unwrap()), Some(Value::bool(true)), "{name}");
    }
    let a = vm.heap.module(module).get(vm.interner.find("a").unwrap()).unwrap();
    let b = vm.heap.module(module).get(vm.interner.find("b").unwrap()).unwrap();
    vm.force_gc();
    assert!(vm.semantic_same(a, b).unwrap());
}

#[test]
fn slot_only_variant_payload_projection_preserves_complete_state() {
    let (vm, module) = run_inline(
        r#"
data Secret {
    Item(_ value: Int, _secret: Int)
}
let a = Secret::Item(7, secret: 1000)
let b = Secret::Item(7, secret: 1000)
let c = Secret::Item(7, secret: 1001)
let projected = match a { Secret::Item(x) => x }
let same = a === b
let distinct = not (a === c)
"#,
    )
    .expect("case payload projection must execute");
    let get = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(get("projected"), Value::int(7));
    assert_eq!(get("same"), Value::bool(true));
    assert_eq!(get("distinct"), Value::bool(true));
    let receiver = get("a");
    assert_eq!(vm.case_payload_len(receiver), Some(2));
    let class = vm.case_behavior_class(receiver).unwrap();
    for selector in ["secret", "_secret"] {
        assert!(vm.interner.find(selector).and_then(|sym| vm.heap.class(class).get_method(sym)).is_none());
    }
}

#[test]
fn exact_case_owner_reads_slot_only_and_projected_payload_directly() {
    let (vm, module) = run_inline(
        r#"
data Secret {
    Item(_ value: Int, _secret: Int)
}
impl Secret::Item(_, secret: _) {
    reveal -> Int = _secret
    visible -> Int = _value
}
let item = Secret::Item(7, secret: 1000)
let hidden = item.reveal
let visible = item.visible
"#,
    )
    .expect("case-owned logical slots must execute");
    let get = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(get("hidden"), Value::int(1000));
    assert_eq!(get("visible"), Value::int(7));
}

#[test]
fn contextual_nominal_products_match_direct_logical_components() {
    let source = r#"
data Pair<T>(_ first: T, second: Int, _secret: String)
data Account { _credential: Int, id: Int, tag: Char }
class Test {
    pair(_ value: Pair<Char>) -> Int {
        match value {
            ('x', second: n) => n
            (_, second: _) => 0
        }
    }
    account(_ value: Account) -> Int {
        match value {
            {tag: 'x', id} => id
            {tag: _, id: _} => 0
        }
    }
}
let test = Test()
let ordered = test.pair(Pair('x', second: 7, secret: "hidden"))
let unordered = test.account(Account(credential: 1000, id: 11, tag: 'x'))
"#;
    let (vm, module) = run_inline(source).expect("nominal product patterns execute");
    for (name, expected) in [("ordered", 7), ("unordered", 11)] {
        let symbol = vm.interner.find(name).unwrap();
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::int(expected)));
    }
}

const APPLIED_PRODUCT_PATTERN_SOURCE: &str = r#"
data Pair<T>(_ first: T, second: Int)
data Account { _credential: Int, id: Int }
class Test {
    read(_ value: Pair<Int> | Pair<Char> | Account) -> Int {
        match value {
            Pair<Int>(first, second: n) => first + n
            Pair<Char>(_, second: n) => n
            Account {id} => id
        }
    }
}
let test = Test()
let integer = test.read(Pair(2, second: 5))
let character = test.read(Pair('x', second: 11))
let record = test.read(Account(credential: 9000, id: 17))
"#;

#[test]
fn explicit_applied_product_patterns_test_specialization_before_observation() {
    let source = APPLIED_PRODUCT_PATTERN_SOURCE;
    let (vm, module) = run_inline(source).expect("applied nominal product membership");
    for (name, expected) in [("integer", 7), ("character", 11), ("record", 17)] {
        let symbol = vm.interner.find(name).unwrap();
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::int(expected)));
    }
}

const PRODUCT_DECLARATION_SOURCE: &str = r#"
data Point(_ x: Int, _ y: Int, _ _hidden: String)
data Account { _credential: Int, id: Int }
class Test {
    read(_ point: Point, account: Account) -> Int {
        let (x, y) = point
        let Account {id} = account
        let mut Point(a, b) = point
        a = a + b
        x + y + id + a
    }
}
let Point(gx, gy) = Point(2, 5, "hidden")
let globalSum = gx + gy
let localSum = Test().read(Point(3, 4, "secret"), account: Account(credential: 9000, id: 11))
let expressionSum = let Point(x, y) = Point(7, 8, "hidden") then x + y
"#;

#[test]
fn nominal_product_declarations_bind_locals_globals_and_mutability() {
    let source = PRODUCT_DECLARATION_SOURCE;
    let (vm, module) = run_inline(source).expect("certified nominal declaration observations");
    for (name, expected) in [("globalSum", 7), ("localSum", 25), ("expressionSum", 15)] {
        let symbol = vm.interner.find(name).unwrap();
        assert_eq!(vm.heap.module(module).get(symbol), Some(Value::int(expected)));
    }
}

/// Compile and project semantic lowering without guest initialization.
/// Bytecode materialization still requires installed runtime dependencies.
#[test]
fn qualified_product_and_declaration_patterns_project_without_guest_bootstrap() {
    use telos_core::modules::semantic_lowering::{ExecutablePattern, LoweringSiteKind};
    for source in [APPLIED_PRODUCT_PATTERN_SOURCE, PRODUCT_DECLARATION_SOURCE] {
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("product observation must compile");
        let lowering = &program.modules.get(&program.entry).expect("entry").lowering;
        if source == APPLIED_PRODUCT_PATTERN_SOURCE {
            assert!(lowering.matches.values().any(|spec| {
                spec.arms
                    .iter()
                    .filter(|arm| matches!(&arm.pattern, ExecutablePattern::Product { membership: Some(_), .. }))
                    .count()
                    == 2
            }));
        } else {
            assert!(
                lowering
                    .pattern_sites
                    .iter()
                    .any(|(site, spec)| site.kind == LoweringSiteKind::DeclarationPattern && matches!(&spec.pattern, ExecutablePattern::Product { .. }))
            );
        }
    }
}
