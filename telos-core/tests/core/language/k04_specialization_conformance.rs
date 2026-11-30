//! K04 integration tests for generic declaration specialization, `Self`/associated-type
//! projection reduction, conformance evidence transport, and receiver applicability
//! parity across direct calls, `Dynamic` sends, `Message#send(to:)`, `MethodTable`,
//! and `DynamicMethod`.

use telos_core::modules::compile::{CompiledProgram, EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

fn compile_project(src: &str) -> Result<(tempfile::TempDir, CompiledProgram), String> {
    let scratch = tempfile::tempdir().map_err(|error| error.to_string())?;
    let root = scratch.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"k04_probe\"\nnamespace = \"k04_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"k04_probe\"\nentry = \"k04_probe.main\"\n",
    )
    .map_err(|error| error.to_string())?;
    let source_root = root.join("src");
    std::fs::create_dir_all(&source_root).map_err(|error| error.to_string())?;
    std::fs::write(source_root.join(".telos"), "expose .main\n").map_err(|error| error.to_string())?;
    std::fs::write(
        source_root.join("main.telos"),
        format!(
            "from universe.selector import Selector\nfrom universe.message import Message\nfrom universe.pack import Pack\nfrom universe.reflect.type_descriptor import TypeDescriptor\nfrom universe.reflect.routes import MethodDescriptor\n{src}"
        ),
    )
    .map_err(|error| error.to_string())?;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).map_err(|error| error.to_string())?;
    Ok((scratch, program))
}

fn eval_source(src: &str, var_name: &str) -> Result<(Value, VM), String> {
    let (_scratch, program) = compile_project(src)?;
    let mut vm = crate::vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).map_err(|error| error.to_string())?;
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let symbol = vm.interner.intern(var_name);
    let val = vm.heap.module(module).get(symbol).ok_or_else(|| format!("variable `{var_name}` not found"))?;
    Ok((val, vm))
}

fn eval_err(src: &str, var_name: &str, message: &str) -> String {
    match eval_source(src, var_name) {
        Ok(_) => panic!("{message}"),
        Err(error) => error,
    }
}

#[test]
fn specialized_parent_inheritance_parity_across_direct_dynamic_message_and_reflection() {
    let (result, vm) = eval_source(
        r#"
        class User {
            _tag: String
            init Self(_ tag: String) { self._tag = tag }
            tag -> String = self._tag
        }
        base class Parent<T> {
            wrap(_ value: T) -> T = value
            echoSelf() -> Self = self
        }
        class Child is Parent<User> {}

        let child = Child()
        let u = User("alice")

        // 1. Direct static call
        let direct = child.wrap(u).tag == "alice" and child.echoSelf() == child

        // 2. Dynamic send
        let dynChild: Dynamic = child
        let dynOk = dynChild.wrap(u).tag == "alice" and dynChild.echoSelf() == child

        // 3. Message#send(to:)
        let wrapSel = Selector.parse("wrap(_)").unwrap
        let msg = Message<Selector, Pack<User>, User>(for: wrapSel, with: Pack(u)).unwrap
        let msgOk = msg.send(to: child).tag == "alice"

        // 4. Effective method table & DynamicMethod reflection + invocation
        let userTy = TypeDescriptor.reflect<User>()
        let intTy = TypeDescriptor.reflect<Int>()
        let table = Child.effectiveMethods
        let hit = table.resolveDynamic(wrapSel, for: Pack(userTy)).unwrap
        let miss = table.resolveDynamic(wrapSel, for: Pack(intTy))
        let acquired = Child.acquire(hit.selection.method).unwrap
        let invoked = acquired.invoke(msg, on: child)

        let res = direct and dynOk and msgOk and hit.selection.signature.result == userTy and miss.isNone and acquired.signature.result == userTy and invoked.tag == "alice"
        "#,
        "res",
    )
    .expect("specialized parent parity across all entry paths");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}

#[test]
fn specialized_parent_with_method_binder_rejects_wrong_owner_arg_across_paths() {
    // Valid specialized execution with method-level generic binder <U>.
    let (result, vm) = eval_source(
        r#"
        class User {
            _tag: String
            init Self(_ tag: String) { self._tag = tag }
            tag -> String = self._tag
        }
        base class Parent<T> {
            pair<U>(_ first: T, with second: U) -> U = second
        }
        class Child is Parent<User> {}

        let child = Child()
        let u = User("bob")
        let sel = Selector.parse("pair(_,with)").unwrap
        let dynChild: Dynamic = child
        let dynOk = dynChild.pair(u, with: 42) == 42

        let msg = Message<Selector, Pack<User, with: Int>, Int>(for: sel, with: Pack(u, with: 99)).unwrap
        let msgOk = msg.send(to: child) == 99

        let userTy = TypeDescriptor.reflect<User>()
        let intTy = TypeDescriptor.reflect<Int>()
        let resolved = Child.effectiveMethods.resolveDynamic(sel, for: Pack(userTy, intTy)).unwrap
        let invalidResolved = Child.effectiveMethods.resolveDynamic(sel, for: Pack(intTy, intTy))
        let dm = Child.acquire(resolved.selection.method).unwrap
        let dmOk = dm.invoke(msg, on: child) == 99

        let res = child.pair(u, with: 7) == 7 and dynOk and msgOk and resolved.selection.signature.result == intTy and invalidResolved.isNone and dmOk
        "#,
        "res",
    )
    .expect("specialized parent with method-level generic binder");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));

    // Runtime Dynamic send with wrong parent-specialized T argument must fail cleanly.
    let dyn_err = eval_err(
        r#"
        class User {
            _tag: String
            init Self(_ tag: String) { self._tag = tag }
            tag -> String = self._tag
        }
        base class Parent<T> {
            pair<U>(_ first: T, with second: U) -> U = second
        }
        class Child is Parent<User> {}

        let dynChild: Dynamic = Child()
        let res = dynChild.pair(123, with: "bad")
        "#,
        "res",
        "Dynamic send must reject wrong specialized T argument",
    );
    assert!(
        dyn_err.contains("expected `User`") || dyn_err.contains("argument"),
        "unexpected Dynamic rejection: {dyn_err}"
    );

    // Message#send(to:) and DynamicMethod#invoke with wrong specialized T argument must fail cleanly.
    let msg_err = eval_err(
        r#"
        class User {
            _tag: String
            init Self(_ tag: String) { self._tag = tag }
            tag -> String = self._tag
        }
        base class Parent<T> {
            pair<U>(_ first: T, with second: U) -> U = second
        }
        class Child is Parent<User> {}

        let sel = Selector.parse("pair(_,with)").unwrap
        let badMsg = Message<Selector, Pack<Int, with: String>, String>(for: sel, with: Pack(123, with: "bad")).unwrap
        let res = badMsg.send(to: Child())
        "#,
        "res",
        "Message#send(to:) must reject wrong specialized T argument",
    );
    assert!(
        msg_err.contains("expected `User`") || msg_err.contains("argument"),
        "unexpected Message rejection: {msg_err}"
    );
}

#[test]
fn specialized_associated_type_projection_across_dispatch_and_reflection() {
    let (result, vm) = eval_source(
        r#"
        trait Carrier {
            type Item
            produce() -> Self::Item
        }
        class IntCarrier {}
        impl Carrier for IntCarrier {
            type Item = Int
            produce() -> Int = 77
        }
        base class Box<T> where T |= Carrier {
            unwrap(_ owner: T) -> T::Item = owner.produce()
            echoItem(_ owner: T, item value: T::Item) -> T::Item = value
        }
        class IntBox is Box<IntCarrier> {}

        let b = IntBox()
        let carrier = IntCarrier()
        let direct = b.unwrap(carrier) == 77 and b.echoItem(carrier, item: 88) == 88

        let dynB: Dynamic = b
        let dynOk = dynB.unwrap(carrier) == 77 and dynB.echoItem(carrier, item: 88) == 88

        let unwrapSel = Selector.parse("unwrap(_)").unwrap
        let msg = Message<Selector, Pack<IntCarrier>, Int>(for: unwrapSel, with: Pack(carrier)).unwrap
        let msgOk = msg.send(to: b) == 77

        let carrierTy = TypeDescriptor.reflect<IntCarrier>()
        let intTy = TypeDescriptor.reflect<Int>()
        let resolved = IntBox.effectiveMethods.resolveDynamic(unwrapSel, for: Pack(carrierTy)).unwrap
        let echoSel = Selector.parse("echoItem(_,item)").unwrap
        let echoHit = IntBox.effectiveMethods.resolveDynamic(echoSel, for: Pack(carrierTy, intTy))
        let dm = IntBox.acquire(resolved.selection.method).unwrap
        let dmOk = dm.invoke(msg, on: b) == 77

        let res = direct and dynOk and msgOk and resolved.selection.signature.result == intTy and echoHit.isSome and dmOk
        "#,
        "res",
    )
    .expect("specialized associated type projection parity");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}

#[test]
fn constrained_owner_and_method_evidence_transport_and_rejection() {
    let (result, vm) = eval_source(
        r#"
        trait Show {
            show() -> String
        }
        class User {}
        impl Show for User {
            show() -> String = "user"
        }
        base class Printer<T> where T |= Show {
            renderTwo<U>(_ x: T, _ y: U) -> String where U |= Show = x.show() + ":" + y.show()
        }
        class UserPrinter is Printer<User> {}

        let p = UserPrinter()
        let u = User()
        let direct = p.renderTwo(u, u) == "user:user"

        let dynP: Dynamic = p
        let dynOk = dynP.renderTwo(u, u) == "user:user"

        let sel = Selector.parse("renderTwo(_,_)").unwrap
        let msg = Message<Selector, Pack<User, User>, String>(for: sel, with: Pack(u, u)).unwrap
        let msgOk = msg.send(to: p) == "user:user"

        let userTy = TypeDescriptor.reflect<User>()
        let resolved = UserPrinter.effectiveMethods.resolveDynamic(sel, for: Pack(userTy, userTy)).unwrap
        let dm = UserPrinter.acquire(resolved.selection.method).unwrap
        let dmOk = dm.invoke(msg, on: p) == "user:user"

        let res = direct and dynOk and msgOk and dmOk
        "#,
        "res",
    )
    .expect("constrained owner and method conformance transport");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));

    // Missing conformance witness on Dynamic must fail cleanly before invoking body.
    let dyn_err = eval_err(
        r#"
        trait Show {
            show() -> String
        }
        class User {}
        impl Show for User {
            show() -> String = "user"
        }
        class Plain {}
        base class Printer<T> where T |= Show {
            renderTwo<U>(_ x: T, _ y: U) -> String where U |= Show = x.show() + ":" + y.show()
        }
        class UserPrinter is Printer<User> {}

        let dynP: Dynamic = UserPrinter()
        let res = dynP.renderTwo(User(), Plain())
        "#,
        "res",
        "Dynamic send must reject missing conformance witness",
    );
    assert!(
        dyn_err.contains("conform") || dyn_err.contains("Show") || dyn_err.contains("witness"),
        "unexpected missing-conformance error: {dyn_err}"
    );

    // Missing conformance witness on Message#send(to:) must also fail cleanly.
    let msg_err = eval_err(
        r#"
        trait Show {
            show() -> String
        }
        class User {}
        impl Show for User {
            show() -> String = "user"
        }
        class Plain {}
        base class Printer<T> where T |= Show {
            renderTwo<U>(_ x: T, _ y: U) -> String where U |= Show = x.show() + ":" + y.show()
        }
        class UserPrinter is Printer<User> {}

        let sel = Selector.parse("renderTwo(_,_)").unwrap
        let badMsg = Message<Selector, Pack<User, Plain>, String>(for: sel, with: Pack(User(), Plain())).unwrap
        let res = badMsg.send(to: UserPrinter())
        "#,
        "res",
        "Message#send(to:) must reject missing conformance witness",
    );
    assert!(
        msg_err.contains("conform") || msg_err.contains("Show") || msg_err.contains("witness"),
        "unexpected Message missing-conformance error: {msg_err}"
    );

    // Reflection resolveDynamic must also reject non-conforming U = Plain.
    let (refl_miss, vm2) = eval_source(
        r#"
        trait Show {
            show() -> String
        }
        class User {}
        impl Show for User {
            show() -> String = "user"
        }
        class Plain {}
        base class Printer<T> where T |= Show {
            renderTwo<U>(_ x: T, _ y: U) -> String where U |= Show = x.show() + ":" + y.show()
        }
        class UserPrinter is Printer<User> {}

        let sel = Selector.parse("renderTwo(_,_)").unwrap
        let res = UserPrinter.effectiveMethods.resolveDynamic(sel, for: Pack(TypeDescriptor.reflect<User>(), TypeDescriptor.reflect<Plain>())).isNone
        "#,
        "res",
    )
    .expect("resolveDynamic should return None for non-conforming generic argument");
    assert_eq!(refl_miss.as_bool(), Some(true), "{}", refl_miss.to_string(&vm2));
}

#[test]
fn acquire_and_dynamic_method_reject_incompatible_receiver_and_specialization() {
    let (res, vm) = eval_source(
        r#"
        from universe.diagnostic.method_acquisition_error import MethodAcquisitionError
        base class Parent<T> {
            echo(_ x: T) -> T = x
        }
        class IntChild is Parent<Int> {}
        class StringChild is Parent<String> {}

        let sel = Selector.parse("echo(_)").unwrap
        let intDesc = IntChild.effectiveMethods.resolveDynamic(sel, for: Pack(TypeDescriptor.reflect<Int>())).unwrap.selection.method
        let acqOnString = StringChild.acquire(intDesc)
        let res = acqOnString.unwrapErr == MethodAcquisitionError::Unavailable
        "#,
        "res",
    )
    .expect("cross-specialization MethodDescriptor acquisition must fail cleanly");
    assert_eq!(res.as_bool(), Some(true), "{}", res.to_string(&vm));

    // Acquiring an effective descriptor for IntChild and invoking it on StringChild must reject incompatible receiver.
    let invoke_err = eval_err(
        r#"
        base class Parent<T> {
            echo(_ x: T) -> T = x
        }
        class IntChild is Parent<Int> {}
        class StringChild is Parent<String> {}

        let sel = Selector.parse("echo(_)").unwrap
        let desc = IntChild.effectiveMethods.resolveDynamic(sel, for: Pack(TypeDescriptor.reflect<Int>())).unwrap.selection.method
        let dm = IntChild.acquire(desc).unwrap
        let msg = Message<Selector, Pack<Int>, Int>(for: sel, with: Pack(42)).unwrap
        let res = dm.invoke(msg, on: StringChild())
        "#,
        "res",
        "DynamicMethod#invoke must reject wrong receiver class",
    );
    assert!(
        invoke_err.contains("receiver") || invoke_err.contains("IntChild") || invoke_err.contains("not"),
        "unexpected receiver mismatch error: {invoke_err}"
    );
}

#[test]
fn interception_preserves_specialized_owner_and_conformance_evidence() {
    let (result, vm) = eval_source(
        r#"
        from universe.proxy import Proxy
        from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

        trait Show {
            show() -> String
        }
        class User {}
        impl Show for User {
            show() -> String = "user"
        }
        base class Printer<T> where T |= Show {
            renderTwo<U>(_ x: T, _ y: U) -> String where U |= Show = x.show() + ":" + y.show()
        }
        class UserPrinter is Printer<User> {}

        class SpyHandler {
            mut _sawArgs: Bool
            mut _sawResult: Bool
            init Self() {
                self._sawArgs = false
                self._sawResult = false
            }
            sawArgs -> Bool = self._sawArgs
            sawResult -> Bool = self._sawResult
            record(_ argsOk: Bool, _ resOk: Bool) -> Unit {
                self._sawArgs = argsOk
                self._sawResult = resOk
            }
        }

        impl<S> Intercept<S> for SpyHandler {
            intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
                where Site |= CallSite<S>, Arm |= Intercepted<S>
            {
                let args: Any = inv.arguments
                let out = inv.proceed()
                let outAny: Any = out
                self.record(args is Arm::Arguments, outAny is Arm::Result)
                out
            }
        }

        let target = UserPrinter()
        let handler = SpyHandler()
        let proxied = Proxy(of: target, via: handler)
        let u = User()
        let rendered = proxied.renderTwo(u, u)
        let res = rendered == "user:user" and handler.sawArgs and handler.sawResult
        "#,
        "res",
    )
    .expect("interception must preserve specialized owner and conformance evidence");
    assert_eq!(result.as_bool(), Some(true), "{}", result.to_string(&vm));
}
