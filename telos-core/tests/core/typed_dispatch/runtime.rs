//! End-to-end runtime checks for the typed-route kernel.
//!
//! These fixtures deliberately enter through the production ProgramCompiler
//! path. The legacy direct Interpreter compiler rejects duplicate selectors
//! before semantic route formation and is not the typed-route authority.

fn eval_int(source: &str, binding: &str) -> i64 {
    let (vm, module) = crate::vm_support::run_inline(source).unwrap_or_else(|error| panic!("typed-dispatch fixture failed: {error}"));
    let symbol = vm.interner.find(binding).unwrap_or_else(|| panic!("missing fixture symbol `{binding}`"));
    let value = vm
        .heap
        .module(module)
        .get(symbol)
        .unwrap_or_else(|| panic!("missing fixture binding `{binding}`"));
    value.as_int().unwrap_or_else(|| panic!("fixture binding `{binding}` is not Int: {value:?}"))
}

#[test]
fn runtime_dispatch_selects_the_explicit_diagonal_meet() {
    let result = eval_int(
        r#"
base class A {}
class A1 is A {}
base class B {}
class B1 is B {}

class Router {
  route(_ x: A, _ y: B) -> Int = 0
  route(_ x: A1, _ y: B) -> Int = 1
  route(_ x: A, _ y: B1) -> Int = 2
  route(_ x: A1, _ y: B1) -> Int = 3
}

let result = Router().route(A1(), B1())
"#,
        "result",
    );
    assert_eq!(result, 3);
}

#[test]
fn runtime_dispatch_uses_runtime_arm_under_weaker_static_views() {
    let result = eval_int(
        r#"
base class A {}
class A1 is A {}
base class B {}
class B1 is B {}

class Router {
  route(_ x: A, _ y: B) -> Int = 0
  route(_ x: A1, _ y: B) -> Int = 1
  route(_ x: A, _ y: B1) -> Int = 2
  route(_ x: A1, _ y: B1) -> Int = 3
}

let x: A = A1()
let y: B = B1()
let result = Router().route(x, y)
"#,
        "result",
    );
    assert_eq!(result, 3);
}

#[test]
fn runtime_dispatch_is_independent_of_typed_arm_declaration_order() {
    let result = eval_int(
        r#"
base class A {}
class A1 is A {}
base class B {}
class B1 is B {}

class Forward {
  route(_ x: A, _ y: B) -> Int = 0
  route(_ x: A1, _ y: B) -> Int = 1
  route(_ x: A, _ y: B1) -> Int = 2
  route(_ x: A1, _ y: B1) -> Int = 3
}

class Reverse {
  route(_ x: A1, _ y: B1) -> Int = 3
  route(_ x: A, _ y: B1) -> Int = 2
  route(_ x: A1, _ y: B) -> Int = 1
  route(_ x: A, _ y: B) -> Int = 0
}

let result = Forward().route(A1(), B1()) * 10 + Reverse().route(A1(), B1())
"#,
        "result",
    );
    assert_eq!(result, 33);
}

#[test]
fn exact_before_rest_agrees_between_direct_and_dynamic_send() {
    use telos_core::value::Value;

    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
class Receiver {
  sum(*args: Dynamic) -> Int = 10 + args.size
  sum(_ left: Int, _ right: Int) -> Int = 99
}

let receiver = Receiver()
let directExact = receiver.sum(1, 2)
let directRest = receiver.sum(1, 2, 3)
"#,
    )
    .expect("exact/rest fixture must compile and execute");

    let lookup_int = |vm: &telos_core::vm::VM, name: &str| {
        let symbol = vm.interner.find(name).unwrap_or_else(|| panic!("missing fixture symbol `{name}`"));
        vm.heap
            .module(module)
            .get(symbol)
            .and_then(|value| value.as_int())
            .unwrap_or_else(|| panic!("fixture binding `{name}` is not Int"))
    };
    assert_eq!(lookup_int(&vm, "directExact"), 99, "ordinary dispatch must prefer the exact selector entry");
    assert_eq!(lookup_int(&vm, "directRest"), 13, "ordinary dispatch must fall back to the symbolic rest entry");

    let receiver_symbol = vm.interner.find("receiver").expect("receiver fixture symbol");
    let receiver = vm.heap.module(module).get(receiver_symbol).expect("receiver fixture binding");
    let exact = vm.get_or_intern("sum(_,_)");
    let rest = vm.get_or_intern("sum(_,_,_)");

    let dynamic_exact = vm.send_dynamic(receiver, exact, &[Value::int(1), Value::int(2)]).expect("Dynamic exact send");
    let dynamic_rest = vm
        .send_dynamic(receiver, rest, &[Value::int(1), Value::int(2), Value::int(3)])
        .expect("Dynamic rest-backed send");

    assert_eq!(dynamic_exact.as_int(), Some(99), "Dynamic dispatch must share exact-before-rest resolution");
    assert_eq!(dynamic_rest.as_int(), Some(13), "Dynamic dispatch must share rest fallback resolution");
}

pub(super) fn raised_class(error: &telos_core::error::VmDriveError, vm: &telos_core::vm::VM) -> Option<telos_core::heap::ClassId> {
    use telos_core::error::{PhError, RuntimeError, VmDriveError};
    use telos_core::modules::registry::ModuleFailure;

    fn guest(error: &PhError, vm: &telos_core::vm::VM) -> Option<telos_core::heap::ClassId> {
        match error {
            PhError::Runtime(RuntimeError::Raise { error, .. }) => Some(error.class(vm)),
            PhError::NativeOrigin { source, .. } => guest(source, vm),
            PhError::ModuleInitialization(initialization) => failure(initialization.failure.as_ref(), vm),
            _ => None,
        }
    }

    fn failure(module_failure: &ModuleFailure, vm: &telos_core::vm::VM) -> Option<telos_core::heap::ClassId> {
        match module_failure {
            ModuleFailure::Initializer { cause } => guest(cause, vm),
            ModuleFailure::Dependency { cause, .. } => failure(cause.as_ref(), vm),
        }
    }

    match error {
        VmDriveError::Guest(error) => guest(error, vm),
        VmDriveError::Fatal(_) | VmDriveError::Resource(_) => None,
    }
}

fn execute_error(source: &str) -> (telos_core::vm::VM, telos_core::error::VmDriveError) {
    use std::sync::Arc;
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
    use telos_core::vm::VM;

    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("negative typed-dispatch fixture must compile");
    let mut vm = VM::new();
    let error = vm.run_compiled(&program).expect_err("negative typed-dispatch fixture must fail at runtime");
    (vm, error)
}

#[test]
fn shared_nondiscriminating_slot_rejects_before_arm_activation() {
    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
base class A {}
class A1 is A {}
base class B {}
class B1 is B {}

class Router {
  route(_ x: A1, _ y: B) -> Int = 1
  route(_ x: A1, _ y: B1) -> Int = 2
}

let router = Router()
let x = A()
let y = B()
"#,
    )
    .expect("shared-slot route fixture must compile and install through ProgramCompiler");

    let router = vm.heap.module(module).get(vm.interner.intern("router")).expect("router binding");
    let x = vm.heap.module(module).get(vm.interner.intern("x")).expect("x binding");
    let y = vm.heap.module(module).get(vm.interner.intern("y")).expect("y binding");
    let selector = vm.get_or_intern("route(_,_)");
    let error = vm
        .send_dynamic(router, selector, &[x, y])
        .expect_err("shared fixed slot mismatch must reject dynamically");

    let class = raised_class(&error, &vm).expect("route mismatch must raise a guest error");
    assert_eq!(
        vm.heap.class(class).name,
        "TypeError",
        "a shared fixed route slot remains part of the entry contract"
    );
}

#[test]
fn existing_route_arm_miss_is_type_error_not_message_not_understood() {
    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
base class A {}
base class B {}
class C {}

class Router {
  route(_ x: A) -> Int = 1
  route(_ x: B) -> Int = 2
}

let router = Router()
let value = C()
"#,
    )
    .expect("route-miss fixture must compile and install through ProgramCompiler");

    let router = vm.heap.module(module).get(vm.interner.intern("router")).expect("router binding");
    let value = vm.heap.module(module).get(vm.interner.intern("value")).expect("value binding");
    let selector = vm.get_or_intern("route(_)");
    let error = vm
        .send_dynamic(router, selector, &[value])
        .expect_err("existing route with no admitting arm must reject dynamically");

    let class = raised_class(&error, &vm).expect("route mismatch must raise a guest error");
    assert_eq!(
        vm.heap.class(class).name,
        "TypeError",
        "an existing selector with no admitting arm must fail at the route boundary"
    );
}

#[test]
fn absent_dynamic_selector_remains_message_not_understood() {
    let (vm, error) = execute_error(
        r#"
class Receiver {}
let receiver: Dynamic = Receiver()
receiver.missing(1)
"#,
    );

    let class = raised_class(&error, &vm).expect("selector miss must raise a guest error");
    assert_eq!(
        vm.heap.class(class).name,
        "MessageNotUnderstood",
        "an absent selector remains a selector miss rather than a route TypeError"
    );
}

#[test]
fn bound_family_matches_direct_typed_route_selection() {
    let result = eval_int(
        r#"
base class A {}
class A1 is A {}

class Router {
  route(_ x: A) -> Int = 1
  route(_ x: A1) -> Int = 2
}

let router = Router()
let family = &router.route(_)
let directBase = router.route(A())
let familyBase = family(A())
let directNarrow = router.route(A1())
let familyNarrow = family(A1())
let result = directBase * 1000 + familyBase * 100 + directNarrow * 10 + familyNarrow
"#,
        "result",
    );

    assert_eq!(
        result, 1122,
        "bound Family activation must share the same typed-arm selection as ordinary sends"
    );
}

#[test]
fn warmed_route_head_cache_reselects_when_second_argument_changes() {
    let result = eval_int(
        r#"
base class A {}
class A1 is A {}
base class B {}
class B1 is B {}

class Router {
  route(_ x: A, _ y: B) -> Int = 0
  route(_ x: A1, _ y: B) -> Int = 1
  route(_ x: A, _ y: B1) -> Int = 2
  route(_ x: A1, _ y: B1) -> Int = 3
}

class Caller {
  run(_ router: Router, _ x: A, _ y: B) -> Int = router.route(x, y)
}

let router = Router()
let caller = Caller()
let result = caller.run(router, A(), B()) * 1000 + caller.run(router, A(), B1()) * 100 + caller.run(router, A1(), B()) * 10 + caller.run(router, A1(), B1())
"#,
        "result",
    );

    assert_eq!(
        result, 213,
        "a warmed route-head inline cache must reselect the arm from every current argument, including the second slot"
    );
}

#[test]
fn shared_foreign_fixed_slot_links_its_runtime_predicate_class() {
    let source_prefix = r#"
base class A {}
base class B {}

class Router {
  route(_ n: Int, _ v: A) -> Int = n * 10 + 1
  route(_ n: Int, _ v: B) -> Int = n * 10 + 2
}

class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let router = Router()
"#;
    let result = eval_int(
        &format!("{source_prefix}let result = router.route(3, Opaque.pass(B())) * 100 + router.route(Opaque.pass(4), Opaque.pass(A()))\n"),
        "result",
    );
    assert_eq!(
        result, 3241,
        "a shared fixed slot typed by a foreign Universe class must link its predicate class and admit matching values"
    );

    let (vm, error) = execute_error(&format!("{source_prefix}let result = router.route(Opaque.pass(B()), Opaque.pass(A()))\n"));
    let class = raised_class(&error, &vm).expect("shared foreign slot mismatch must raise a guest error");
    assert_eq!(
        vm.heap.class(class).name,
        "TypeError",
        "a shared foreign-class fixed slot remains part of the route entry contract"
    );
}

#[test]
fn typed_rest_routes_dispatch_on_fixed_slots_before_capture() {
    use telos_core::value::Value;
    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
base class RouteInput {}
class NarrowInput is RouteInput {}
class RestRouter {
    route(_ value: RouteInput, *items: Int) -> Int { 10 }
    route(_ value: NarrowInput, *items: Int) -> Int { 20 }
}
protocol NarrowRest {
    route(_ value: NarrowInput, *items: Int) -> Int
    ...
}
class Probe {
    Self.erase(_ x: Any) -> Any { x }
    Self.cast(_ x: RestRouter) -> NarrowRest { x }
    Self.check(_ x: Any) -> Int {
        if x is NarrowRest { x.route(NarrowInput(), 1, 2) } else { -1 }
    }
}
let receiver = RestRouter()
let narrow = NarrowInput()
let wide = RouteInput()
let directEmpty = receiver.route(narrow)
let directRest = receiver.route(narrow, 1, 2)
let directWide = receiver.route(wide, 3)
let structural = Probe.check(Probe.erase(receiver))
"#,
    )
    .expect("typed rest fixture compiles and executes");
    let lookup = |vm: &telos_core::vm::VM, name: &str| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(lookup(&vm, "directEmpty").as_int(), Some(20));
    assert_eq!(lookup(&vm, "directRest").as_int(), Some(20));
    assert_eq!(lookup(&vm, "directWide").as_int(), Some(10));
    assert_eq!(lookup(&vm, "structural").as_int(), Some(20));
    let receiver = lookup(&vm, "receiver");
    let narrow = lookup(&vm, "narrow");
    let selector = vm.get_or_intern("route(_,_,_)");
    assert_eq!(
        vm.send_dynamic(receiver, selector, &[narrow, Value::int(1), Value::int(2)]).unwrap().as_int(),
        Some(20)
    );
}
