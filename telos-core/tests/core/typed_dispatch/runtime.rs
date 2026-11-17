//! End-to-end runtime checks for the typed-route kernel.

use telos_core::heap::Object;
use telos_core::interpret::Interpreter;

fn eval_int(source: &str, binding: &str) -> i64 {
    let mut interpreter = Interpreter::new();
    let main = interpreter.vm.create_module("typed_dispatch_test", "<typed-dispatch-test>");
    interpreter
        .vm
        .interpret_source(main, source)
        .unwrap_or_else(|error| panic!("typed-dispatch fixture failed: {error}"));
    let symbol = interpreter.vm.interner.intern(binding);
    let value = match interpreter.vm.heap.get(main) {
        Object::Module(module) => module.get(symbol).unwrap_or_else(|| panic!("missing fixture binding `{binding}`")),
        other => panic!("fixture main object is not a module: {other:?}"),
    };
    value.as_int().unwrap_or_else(|| panic!("fixture binding `{binding}` is not Int: {value:?}"))
}

#[test]
fn runtime_dispatch_selects_the_explicit_diagonal_meet() {
    let result = eval_int(
        r#"
class A {}
class A1 is A {}
class B {}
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
class A {}
class A1 is A {}
class B {}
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
class A {}
class A1 is A {}
class B {}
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
