use indexmap::IndexMap;
use std::sync::Arc;
use telos_common::selector::{SelectorKindPattern, SelectorPattern};
use telos_core::bytecode::{Bytecode, FamilySpecKind};
use telos_core::error::{PhError, RuntimeError, VmDriveError};
use telos_core::heap::{BoundMethodFamilyObject, InstanceObject, MethodFamilyObject, Object};
use telos_core::method::{ArgumentView, CallOutcome, FrozenMethodBinding, MethodObject, Signature, SignatureKind};
use telos_core::modules::ModuleFailure;
use telos_core::modules::compile::{CompiledProgram, EntrySelection, ProgramCompiler};
use telos_core::primitive::block::block_call;
use telos_core::primitive::class::{behavior_extract, class_new_};
use telos_core::primitive::method::method_bind;
use telos_core::primitive::method_family::{method_family_bind, method_family_method_for, method_family_selectors, method_family_size};
use telos_core::value::Value;
use telos_core::vm::VM;

fn compile_inline(source: &str) -> Result<(VM, CompiledProgram, telos_core::heap::ObjRef), PhError> {
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).map_err(PhError::from)?;
    let mut vm = VM::new();
    vm.materialize_program(&program)?;
    let closure = vm.compile_program_module_closure(&program.entry, source, &program)?;
    Ok((vm, program, closure))
}

fn lane_probe(vm: &mut VM, receiver: Value, args: ArgumentView) -> telos_core::error::VmDriveResult<CallOutcome> {
    let key = args.positional(vm, 0).ok_or_else(|| RuntimeError::Internal("missing positional lane".into()))?;
    let debug = args.labeled_value(vm, 0).ok_or_else(|| RuntimeError::Internal("missing labeled lane".into()))?;
    let value = args.setter_value(vm).ok_or_else(|| RuntimeError::Internal("missing setter lane".into()))?;
    assert_eq!(args.positional_count(), 1);
    assert_eq!(args.labels().len(), 1);
    assert!(args.has_setter_value());
    let Some(receiver_id) = receiver.as_obj() else {
        return Err(RuntimeError::Internal("lane probe receiver is not an instance".into()).into());
    };
    let encoded = key.as_int().unwrap_or_default() + if debug == Value::bool(true) { 10 } else { 0 } + value.as_int().unwrap_or_default() * 100;
    vm.heap.instance_mut(receiver_id).slots[0] = Value::int(encoded);
    Ok(CallOutcome::Returned(Value::unit()))
}

fn run_inline_module(source: &str) -> (VM, telos_core::heap::ObjRef) {
    let (mut vm, program, _closure) = compile_inline(source).expect("fixture should compile");
    vm.run_compiled(&program).expect("fixture should initialize");
    let module = vm.module_registry.get(&program.entry).expect("entry module should exist").object;
    (vm, module)
}

#[test]
fn exact_family_spec_preserves_selector_arity() {
    let (mut vm, module) = run_inline_module(
        r#"
let family = &1.bitAt(_)
let pattern = family.spec.pattern
let matched = pattern.matches(#bitAt(_))
let extra = pattern.matches(#bitAt(_, _))
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "matched"), Value::bool(true));
    assert_eq!(module_binding(&mut vm, module, "extra"), Value::bool(false));
}

#[test]
fn make_family_uses_explicit_exact_discriminator() {
    let source = "let f = &1.bitAt(_)\n";
    let (mut vm, program, closure) = compile_inline(source).expect("exact family compiles");
    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert!(chunk.code.iter().any(|opcode| matches!(
        opcode,
        Bytecode::MakeFamily {
            kind: FamilySpecKind::Exact,
            ..
        }
    )));
    vm.run_compiled(&program).expect("exact family acquires a valid live operation");
}

#[test]
fn unbound_exact_family_binds_without_capturing_a_receiver() {
    let source = r#"
class Meter {
  init Self() {}
  value -> Int = 41
}
let unbound = &Meter#value
let meter = Meter()
let bound = unbound.bind(meter)
let result = bound.get()
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("unbound exact Family compiles");
    assert!(
        vm.heap.closure(closure).callable.chunk.code.iter().any(|opcode| matches!(
            opcode,
            Bytecode::MakeUnboundFamily {
                kind: FamilySpecKind::Exact,
                callable: false,
                ..
            }
        )),
        "unbound exact acquisition must not imply contextual callable conversion"
    );
    vm.run_compiled(&program).expect("unbound exact Family executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let unbound = module_binding(&mut vm, module, "unbound");
    let bound = module_binding(&mut vm, module, "bound");
    assert!(matches!(vm.heap.get(unbound.as_obj().unwrap()), Object::UnboundFamily(_)));
    assert!(matches!(vm.heap.get(bound.as_obj().unwrap()), Object::Family(_)));
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(41));
}

#[test]
fn exact_unbound_family_contextually_converts_to_callable_without_changing_runtime_class() {
    let source = r#"
class Meter {
  init Self() {}
  value -> Int = 41
  add(_ delta: Int) -> Int { 41 + delta }
}
let getter: (Meter) -> Int = &Meter#value
let add: (Meter, Int) -> Int = &Meter#add(_)
let getterResult = getter(Meter())
let addResult = add(Meter(), 1)
"#;
    let (mut vm, program, closure) = compile_inline(source).expect("contextual UnboundFamily compiles");
    let conversions = vm
        .heap
        .closure(closure)
        .callable
        .chunk
        .code
        .iter()
        .filter(|opcode| matches!(opcode, Bytecode::MakeUnboundFamily { callable: true, .. }))
        .count();
    assert_eq!(conversions, 2, "only checked acquisitions may activate as callables");
    vm.run_compiled(&program).expect("contextual UnboundFamily executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let getter = module_binding(&mut vm, module, "getter");
    let add = module_binding(&mut vm, module, "add");
    assert!(matches!(vm.heap.get(getter.as_obj().unwrap()), Object::UnboundFamily(_)));
    assert!(matches!(vm.heap.get(add.as_obj().unwrap()), Object::UnboundFamily(_)));
    assert_eq!(module_binding(&mut vm, module, "getterResult"), Value::int(41));
    assert_eq!(module_binding(&mut vm, module, "addResult"), Value::int(42));
}

#[test]
fn exact_family_retains_private_operation_authority_after_escape() {
    let source = r#"
class Vault {
  init Self() {}
  private secret -> Int = 42
  grant() -> Dynamic { &self.secret }
}
let vault = Vault()
let family = vault.grant()
let result = family.get()
"#;
    let (mut vm, module) = run_inline_module(source);
    let result = vm.get_or_intern("result");
    assert_eq!(vm.heap.module(module).get(result), Some(Value::int(42)));
    let family_name = vm.get_or_intern("family");
    let family = vm.heap.module(module).get(family_name).unwrap();
    vm.force_gc();
    let getter = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(family, getter, &[]).unwrap(), Value::int(42));
    let vault_name = vm.get_or_intern("vault");
    let vault = vm.heap.module(module).get(vault_name).unwrap();
    let secret = vm.get_or_intern("secret");
    assert!(
        vm.send_dynamic(vault, secret, &[]).is_err(),
        "possession must not make the original receiver's secret public"
    );
}

#[test]
fn exact_family_activation_observes_replacement_without_freezing_method() {
    let (mut vm, module) = run_inline_module(
        r#"
class Vault {
  init Self() {}
  private secret -> Int = 42
  grant() -> Dynamic { &self.secret }
}
let vault = Vault()
let family = vault.grant()
"#,
    );
    let vault_name = vm.get_or_intern("vault");
    let vault = vm.heap.module(module).get(vault_name).unwrap();
    let family_name = vm.get_or_intern("family");
    let family = vm.heap.module(module).get(family_name).unwrap();
    let getter = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(family, getter, &[]).unwrap(), Value::int(42));
    let class = vault.class(&vm);
    let selector = vm.get_or_intern("secret");
    let mut replacement = MethodObject::new_primitive(Signature::new(selector, SignatureKind::Getter, 0), |_, _, _| Ok(Value::int(73)), class);
    replacement.visibility = telos_core::method::MemberVisibility::Private;
    let replacement = vm.heap.alloc(Object::Method(Box::new(replacement)));
    vm.install_method_binding(class, selector, replacement).unwrap();
    assert_eq!(vm.send_dynamic(family, getter, &[]).unwrap(), Value::int(73));
    assert!(vm.send_dynamic(vault, selector, &[]).is_err());
}

#[test]
fn exact_family_acquires_only_one_rest_specialization() {
    let (mut vm, module) = run_inline_module(
        r#"
class Counter {
  init Self() {}
  private count(*items: Int) -> Int { items.size }
  grant() -> Dynamic { &self.count(_, _) }
}
let counter = Counter()
let family = counter.grant()
let result = family(1, 2)
"#,
    );
    let result = vm.get_or_intern("result");
    assert_eq!(vm.heap.module(module).get(result), Some(Value::int(2)));
    let family_name = vm.get_or_intern("family");
    let family = vm.heap.module(module).get(family_name).unwrap();
    let call_one = vm.get_or_intern("call(_)");
    assert!(vm.send_dynamic(family, call_one, &[Value::int(1)]).is_err());
}

#[test]
fn exact_family_acquisition_rejects_private_operation_from_outside() {
    let source = r#"
class Vault {
  init Self() {}
  private secret -> Int = 42
}
let vault = Vault()
let leaked = &vault.secret
"#;
    // Either semantic rejection or runtime acquisition rejection is valid;
    // successful construction is never valid.
    if let Ok((mut vm, program, _)) = compile_inline(source) {
        let error = vm.run_compiled(&program).expect_err("unauthorized exact acquisition must fail");
        assert!(format!("{error:?}").contains("member.private_access"), "{error:?}");
    }
}

#[test]
fn make_family_compiles_pattern_object_without_punctuation_heuristic() {
    let source = "let f = &1.bitAt...\n";
    let (mut vm, program, closure) = compile_inline(source).expect("pattern family compiles");
    let chunk = &vm.heap.closure(closure).callable.chunk;
    let pattern = chunk.constants.iter().find_map(|constant| {
        if let Some(id) = constant.as_obj() {
            if matches!(vm.heap.get(id), Object::SelectorPattern(_)) {
                return Some(id);
            }
        }
        None
    });
    assert!(pattern.is_some(), "pattern must be a first-class immutable heap object");
    assert!(chunk.code.iter().any(|opcode| matches!(
        opcode,
        Bytecode::MakeAcquiredFamily {
            kind: FamilySpecKind::Pattern,
            ..
        }
    )));
    vm.run_compiled(&program).expect("pattern family construction succeeds");
}

#[test]
fn family_pattern_mismatch_returns_typed_error_before_dispatch() {
    let source = "class Router {\n  init Self() {}\n  route() -> Int = 0\n  route(_ value: Dynamic) -> Dynamic = value\n}\nclass Erased {\n  Self.invoke(_ family: Dynamic) -> Dynamic { family() }\n}\nlet router = Router()\nErased.invoke(&router.route(_, ...))\n";
    let (mut vm, program, _closure) = compile_inline(source).expect("family mismatch fixture compiles");

    let error = vm.run_compiled(&program).expect_err("mismatched family call must fail");
    let VmDriveError::Guest(PhError::ModuleInitialization(initialization)) = error else {
        panic!("expected module initialization envelope, got {error:?}");
    };
    let ModuleFailure::Initializer { cause } = initialization.failure.as_ref() else {
        panic!("expected initializer failure, got {:?}", initialization.failure);
    };
    let PhError::Runtime(RuntimeError::SelectorPatternMismatch(ctx)) = cause.as_ref() else {
        panic!("expected typed selector-pattern mismatch, got {cause:?}");
    };
    let pattern = &ctx.pattern;
    let selector = &ctx.selector;
    let family_id = ctx.family.as_obj().expect("expected family obj");
    let receiver_id = ctx.receiver.as_obj().expect("expected receiver obj");

    assert_eq!(pattern.encode(), "route(_, ...)");
    assert_eq!(selector.encode(), "route()");
    assert!(matches!(vm.heap.get(family_id), Object::Family(_)));
    assert!(matches!(vm.heap.get(receiver_id), Object::Instance(_)));
}

#[test]
fn immediately_called_exact_method_ref_keeps_family_shape() {
    let source = "let result = (&1.bitAt(_))(2)\n";
    let (vm, _program, closure) = compile_inline(source).expect("immediate exact callable reference compiles");
    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert!(
        chunk.code.iter().any(|opcode| matches!(
            opcode,
            Bytecode::MakeFamily {
                kind: FamilySpecKind::Exact,
                ..
            }
        )),
        "bound exact references must retain Family construction"
    );
}

#[test]
fn behavior_pattern_extraction_snapshots_effective_exact_methods() {
    fn replacement(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> telos_core::error::VmDriveResult<Value> {
        Ok(Value::int(9))
    }

    let mut vm = VM::new();
    let object_class = vm.universe.classes.object_class;
    let pattern_value = SelectorPattern::named(
        "name",
        SelectorKindPattern::AnyNamed,
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        true,
    )
    .expect("valid pattern");
    let pattern = vm.alloc_selector_pattern(pattern_value);

    let first = behavior_extract(&mut vm, &Value::obj(object_class), &[Value::obj(pattern)]).expect("pattern extraction");
    let first_id = first.as_obj().expect("pattern extraction must return a MethodFamily");
    let selector = vm.get_or_intern("name");
    let old_method = vm
        .heap
        .method_family(first_id)
        .exact_methods
        .get(&selector)
        .map(|binding| binding.head())
        .expect("Object defines name");

    let replacement_method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_positional_primitive(
        selector,
        SignatureKind::Getter,
        replacement,
        object_class,
    ))));
    vm.install_method_binding(object_class, selector, replacement_method)
        .expect("replacement installs through the publication path");

    let second = behavior_extract(&mut vm, &Value::obj(object_class), &[Value::obj(pattern)]).expect("second pattern extraction");
    let second_id = second.as_obj().expect("second extraction must return a MethodFamily");
    assert_eq!(
        vm.heap.method_family(first_id).exact_methods.get(&selector).map(|binding| binding.head()),
        Some(old_method)
    );
    assert_eq!(
        vm.heap.method_family(second_id).exact_methods.get(&selector).map(|binding| binding.head()),
        Some(replacement_method)
    );
}

#[test]
fn method_family_bind_captures_receiver_without_live_selection() {
    let mut vm = VM::new();
    let object_class = vm.universe.classes.object_class;
    let pattern_value = SelectorPattern::named(
        "name",
        SelectorKindPattern::AnyNamed,
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        true,
    )
    .expect("valid pattern");
    let pattern = vm.alloc_selector_pattern(pattern_value);
    let family = behavior_extract(&mut vm, &Value::obj(object_class), &[Value::obj(pattern)]).expect("pattern extraction");
    let bound = method_family_bind(&mut vm, &family, &[Value::int(42)]).expect("family binding");
    let bound_id = bound.as_obj().expect("binding must return BoundMethodFamily");
    let Object::BoundMethodFamily(bound) = vm.heap.get(bound_id) else {
        panic!("wrong bound-family heap variant")
    };
    assert_eq!(bound.family, family.as_obj().expect("family handle"));
    assert_eq!(bound.receiver, Value::int(42));
}

#[test]
fn captured_method_can_use_dynamic_behavior_on_foreign_receiver() {
    let (mut vm, module) = run_inline_module(
        "class Source {\n  init Self() {}\n  label -> Int = self.title\n}\nclass Target {\n  init Self() {}\n  title -> Int = 42\n}\nlet source = Source()\nlet target = Target()\n",
    );

    let source = vm.heap.module(module).get(vm.interner.intern("source")).expect("source should exist");
    let target = vm.heap.module(module).get(vm.interner.intern("target")).expect("target should exist");
    let label_selector = vm.get_or_intern("label");
    let method = Value::obj(source.lookup_method(&vm, label_selector).expect("method should exist"));
    let bound = method_bind(&mut vm, &method, &[target]).expect("foreign receiver should bind");
    assert_eq!(block_call(&mut vm, &bound, &[]).expect("foreign method should activate"), Value::int(42));
}

#[test]
fn captured_method_rejects_foreign_field_layout_before_slot_access() {
    let source_text = "class Source {\n  _field: Int\n  \n  init Self() { _field = 41 }\n  read -> Int = _field\n}\nclass Target {\n  _other: Int\n  \n  init Self() { _other = 99 }\n}\nlet source = Source()\nlet target = Target()\n";
    let (mut vm, program, _closure) = compile_inline(source_text).expect("field-bearing classes should compile");
    vm.run_compiled(&program).expect("field-bearing classes should initialize");
    let module = vm.module_registry.get(&program.entry).expect("entry module should exist").object;

    let source = vm.heap.module(module).get(vm.interner.intern("source")).expect("source should exist");
    let target = vm.heap.module(module).get(vm.interner.intern("target")).expect("target should exist");
    let read_selector = vm.get_or_intern("read");
    let method = Value::obj(source.lookup_method(&vm, read_selector).expect("method should exist"));
    let bound = method_bind(&mut vm, &method, &[target]).expect("foreign receiver should bind");
    let result = block_call(&mut vm, &bound, &[]);
    assert!(
        matches!(&result, Err(VmDriveError::Guest(PhError::Runtime(RuntimeError::IncompatibleMethodLayout { selector, .. }))) if selector == "read"),
        "foreign field access should fail with layout error, got {result:?}"
    );
}

#[test]
fn captured_method_nested_native_block_preserves_foreign_layout_guard() {
    let (mut vm, module) = run_inline_module(
        "class Source {\n  _field: Int\n  init Self() { _field = 41 }\n  read -> Dynamic = true.ifTrue { _field }\n}\nclass Target {\n  _other: Int\n  init Self() { _other = 99 }\n}\nlet source = Source()\nlet target = Target()\n",
    );

    let source = vm.heap.module(module).get(vm.interner.intern("source")).expect("source should exist");
    let target = vm.heap.module(module).get(vm.interner.intern("target")).expect("target should exist");
    let read_selector = vm.get_or_intern("read");
    let method = Value::obj(source.lookup_method(&vm, read_selector).expect("method should exist"));
    let bound = method_bind(&mut vm, &method, &[target]).expect("foreign receiver should bind");
    let result = block_call(&mut vm, &bound, &[]);
    assert!(matches!(result, Err(VmDriveError::Guest(PhError::Runtime(RuntimeError::IncompatibleMethodLayout { selector, .. }))) if selector == "read"));
}

#[test]
fn captured_method_allows_subclass_layout_and_lexical_super() {
    let (mut vm, module) = run_inline_module(
        "base class Parent {\n  init Self() {}\n  value -> Int = 7\n}\nbase class Source is Parent {\n  _field: Int\n  init Self() { super()\n    _field = 41 }\n  read -> Int = _field\n  viaSuper -> Int = super.value\n}\nclass Child is Source {\n  _child: Int\n  init Self() { super()\n    _child = 42 }\n}\nlet source = Source()\nlet child = Child()\n",
    );

    let source = vm.heap.module(module).get(vm.interner.intern("source")).expect("source should exist");
    let child = vm.heap.module(module).get(vm.interner.intern("child")).expect("child should exist");

    let read_selector = vm.get_or_intern("read");
    let read_method = Value::obj(source.lookup_method(&vm, read_selector).expect("read method should exist"));
    let bound_read = method_bind(&mut vm, &read_method, &[child]).expect("subclass receiver should bind");
    assert!(block_call(&mut vm, &bound_read, &[]).is_ok(), "subclass field access should succeed");

    let super_selector = vm.get_or_intern("viaSuper");
    let super_method = Value::obj(source.lookup_method(&vm, super_selector).expect("super method should exist"));
    let bound_super = method_bind(&mut vm, &super_method, &[child]).expect("foreign receiver should bind");
    assert_eq!(block_call(&mut vm, &bound_super, &[]).expect("lexical super should succeed"), Value::int(7));
}

#[test]
fn captured_primitive_method_accepts_foreign_receiver() {
    fn constant(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> telos_core::error::VmDriveResult<Value> {
        Ok(Value::int(17))
    }

    let mut vm = VM::new();
    let selector = vm.get_or_intern("constant");
    let object_class = vm.universe.classes.object_class;
    let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_positional_primitive(
        selector,
        SignatureKind::Getter,
        constant,
        object_class,
    ))));
    let method_value = Value::obj(method);
    let bound = method_bind(&mut vm, &method_value, &[Value::int(3)]).expect("primitive method should bind");
    assert_eq!(block_call(&mut vm, &bound, &[]).expect("primitive method should activate"), Value::int(17));
}

#[test]
fn method_family_reflection_exposes_snapshot_routes_without_allocation_access() {
    let mut vm = VM::new();
    let object_class = vm.universe.classes.object_class;
    let pattern_value = SelectorPattern::named(
        "name",
        SelectorKindPattern::AnyNamed,
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        true,
    )
    .expect("valid pattern");
    let pattern = vm.alloc_selector_pattern(pattern_value);
    let family = behavior_extract(&mut vm, &Value::obj(object_class), &[Value::obj(pattern)]).expect("pattern extraction");

    let size = method_family_size(&mut vm, &family, &[]).expect("size should be readable");
    let selectors = method_family_selectors(&mut vm, &family, &[]).expect("selectors should be readable");
    let selector_values = if let Some(id) = selectors.as_obj() {
        vm.heap.list(id).elements().to_vec()
    } else {
        panic!("selectors should return List, got {selectors:?}")
    };
    assert_eq!(size, Value::int(selector_values.len() as i64));
    assert!(selector_values.contains(&Value::symbol(vm.get_or_intern("name"))));

    let name_selector = vm.get_or_intern("name");
    let method = method_family_method_for(&mut vm, &family, &[Value::symbol(name_selector)]).expect("methodFor should be readable");
    assert!(matches!(method.as_obj(), Some(id) if matches!(vm.heap.get(id), Object::Method(_))));

    let method_family_class = Value::obj(vm.universe.classes.method_family_class);
    assert!(matches!(
        class_new_(&mut vm, &method_family_class, &[]),
        Err(PhError::Runtime(RuntimeError::Type { .. }))
    ));
    let bound_method_family_class = Value::obj(vm.universe.classes.bound_method_family_class);
    assert!(matches!(
        class_new_(&mut vm, &bound_method_family_class, &[]),
        Err(PhError::Runtime(RuntimeError::Type { .. }))
    ));
}

#[test]
fn any_named_bound_family_prefers_method_shape_over_accessor_shapes() {
    // Exercise the frozen snapshot router directly. The retired source-level
    // Behavior >> pattern operation is not the ratified acquisition API.
    let (mut vm, module) = run_inline_module(
        "class Source {
  init Self() {}
  mark -> Int = 1
  mark() -> Int = 2
  mark=(_ value: Int) -> Int = 3
  mark(_ value: Int) -> Int = 4
}
let source = Source()
",
    );
    let source_name = vm.get_or_intern("source");
    let source = vm.heap.module(module).get(source_name).expect("source instance");
    let class = source.class(&vm);
    let pattern = vm.alloc_selector_pattern(SelectorPattern::try_decode_pattern("mark...").expect("any-named pattern"));
    let family = behavior_extract(&mut vm, &Value::obj(class), &[Value::obj(pattern)]).expect("snapshot extraction");
    let bound = method_family_bind(&mut vm, &family, &[source]).expect("snapshot binding");
    let nullary = vm.get_or_intern("call()");
    let unary = vm.get_or_intern("call(_)");
    assert_eq!(vm.send_dynamic(bound, nullary, &[]).expect("nullary method"), Value::int(2));
    assert_eq!(vm.send_dynamic(bound, unary, &[Value::int(9)]).expect("unary method"), Value::int(4));
}

#[test]
fn bound_subscript_family_activates_get_and_set_lanes() {
    let source = "class Table { [_ index: Int] -> Int { index } [_ index: Int]=(_ value: Int) -> Int { value } }\nlet table = Table()\nlet family = &table[_]\nlet family_set = &table[_]=(_)\nlet got = family[3]\nlet stored = family_set[3] = 9\n";
    let (mut vm, program, _closure) = compile_inline(source).expect("bound subscript family should compile");
    vm.run_compiled(&program).expect("bound subscript family should dispatch both lanes");
    let module = vm.module_registry.get(&program.entry).expect("entry module should be materialized").object;
    let got = vm.heap.module(module).get(vm.interner.intern("got")).expect("getter result should exist");
    let stored = vm.heap.module(module).get(vm.interner.intern("stored")).expect("setter result should exist");
    assert_eq!(got, Value::int(3));
    assert_eq!(stored, Value::int(9));
}

#[test]
fn pattern_subscript_family_labeled_setter_preserves_tuple_and_rhs_lanes() {
    let source = "class Table {\n  mut _seen: Int\n  init Self() { _seen = 0 }\n  [_ key: Int, debug flag: Int]=(_ value: Int) -> Int { _seen = key + flag * 10 + value * 100 }\n  seen -> Int = _seen\n}\nlet table = Table()\nlet setter = &table[...]=(_)\nsetter[2, debug: 3] = 4\nlet direct = table.seen\nsetter.set((5, debug: 6), 7)\nlet tuple = table.seen\n";
    let (mut vm, program, _closure) = compile_inline(source).expect("pattern labeled setter fixture should compile");
    vm.run_compiled(&program).expect("pattern labeled setter fixture should execute");
    let module = vm.module_registry.get(&program.entry).expect("entry module should be materialized").object;
    let direct = vm
        .heap
        .module(module)
        .get(vm.interner.intern("direct"))
        .expect("pattern direct result should exist");
    let tuple = vm
        .heap
        .module(module)
        .get(vm.interner.intern("tuple"))
        .expect("pattern tuple result should exist");
    assert_eq!(direct, Value::int(432));
    assert_eq!(tuple, Value::int(765));
}

#[test]
fn family_accessor_aliases_activate_named_getter_and_setter_lanes() {
    let source = "class Box { value -> Int = 7 value=(_ newValue: Int) -> Int = newValue }\nlet box = Box()\nlet getter = &box.value\nlet setter = &box.value=(_)\nlet getCall = getter.get()\nlet getValue = getter.value\nlet setCall = setter.set(9)\nlet setValue = setter.value = 11\n";
    let (mut vm, program, _closure) = compile_inline(source).expect("family accessor aliases should compile");
    vm.run_compiled(&program).expect("family accessor aliases should activate");
    let module = vm.module_registry.get(&program.entry).expect("entry module should be materialized").object;
    for (name, expected) in [("getCall", 7), ("getValue", 7), ("setCall", 9), ("setValue", 11)] {
        let actual = vm.heap.module(module).get(vm.interner.intern(name)).expect("family result should exist");
        assert_eq!(actual, Value::int(expected), "unexpected {name} result");
    }
}

#[test]
fn family_subscript_tuple_apis_preserve_index_shape_and_rhs_lane() {
    let source = "class Table { [_ index: Int] -> Int { index } [_ index: Int]=(_ value: Int) -> Int { value } }\nlet table = Table()\nlet getter = &table[_]\nlet setter = &table[_]=(_)\nlet getValue = getter.get((3,))\nlet setValue = setter.set((4,), 12)\n";
    let (mut vm, program, _closure) = compile_inline(source).expect("family subscript APIs should compile");
    vm.run_compiled(&program).expect("family subscript APIs should activate");
    let module = vm.module_registry.get(&program.entry).expect("entry module should be materialized").object;
    let get_value = vm
        .heap
        .module(module)
        .get(vm.interner.intern("getValue"))
        .expect("subscript getter result should exist");
    let set_value = vm
        .heap
        .module(module)
        .get(vm.interner.intern("setValue"))
        .expect("subscript setter result should exist");
    assert_eq!(get_value, Value::int(3));
    assert_eq!(set_value, Value::int(12));
}

#[test]
fn family_labeled_subscript_setter_keeps_tuple_and_rhs_lanes_separate() {
    let source = "class Table {\n  mut _seen: Int\n  init Self() { _seen = 0 }\n  [_ key: Int, debug flag: Int]=(_ value: Int) -> Unit { _seen = key + flag * 10 + value * 100 }\n  seen -> Int = _seen\n}\nlet table = Table()\nlet setter = &table[_, debug]=(_)\nsetter[2, debug: 3] = 4\nlet direct = table.seen\nsetter.set((5, debug: 6), 7)\nlet tuple = table.seen\n";
    let (mut vm, program, _closure) = compile_inline(source).expect("labeled setter fixture should compile");
    vm.run_compiled(&program).expect("labeled setter fixture should execute");
    let module = vm.module_registry.get(&program.entry).expect("entry module should be materialized").object;
    let direct = vm.heap.module(module).get(vm.interner.intern("direct")).expect("direct result should exist");
    let tuple = vm.heap.module(module).get(vm.interner.intern("tuple")).expect("tuple result should exist");
    assert_eq!(direct, Value::int(432));
    assert_eq!(tuple, Value::int(765));
}

#[test]
fn shape_aware_subscript_setter_reads_structural_and_rhs_lanes() {
    let (mut vm, module) = run_inline_module("class Table {\n  mut _seen: Int\n  init Self() { _seen = 0 }\n  seen -> Int = _seen\n}\nlet table = Table()\n");
    let table = vm.heap.module(module).get(vm.interner.intern("table")).expect("table should exist");
    let table_id = table.as_obj().expect("table should be an instance");
    let class = vm.heap.instance(table_id).class;
    let selector = vm.get_or_intern("[_,debug]=(_)");
    let signature = Signature::new(selector, SignatureKind::SubscriptSet(2), 2);
    let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_shape_primitive(
        selector, signature, lane_probe, class,
    ))));
    vm.install_method_binding(class, selector, method)
        .expect("shape-aware setter installs through the publication path");

    vm.interpret_source(module, "table[42, debug: true] = 99\n")
        .expect("static subscript setter should dispatch");
    let seen = vm.get_or_intern("seen");
    let static_result = vm.send_dynamic(table, seen, &[]).expect("static setter observation getter should dispatch");
    assert_eq!(static_result, Value::int(9952));

    vm.send_dynamic(table, selector, &[Value::int(42), Value::bool(true), Value::int(99)])
        .expect("shape-aware setter should dispatch");

    vm.interpret_source(module, "let shape = (7, debug: true)\ntable[***shape] = 88\n")
        .expect("dynamic subscript setter should dispatch");
    let dynamic_result = vm.send_dynamic(table, seen, &[]).expect("dynamic setter observation getter should dispatch");
    assert_eq!(dynamic_result, Value::int(8817));
}

#[test]
fn method_family_and_bound_receiver_are_gc_edges() {
    fn constant(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> telos_core::error::VmDriveResult<Value> {
        Ok(Value::int(1))
    }

    let mut vm = VM::new();
    vm.force_gc();
    let object_class = vm.universe.classes.object_class;
    let selector = vm.get_or_intern("captured");
    let pattern_value = SelectorPattern::named(
        "captured",
        SelectorKindPattern::AnyNamed,
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        Vec::<telos_common::selector::SelectorSlot>::new().into_boxed_slice(),
        true,
    )
    .expect("valid pattern");
    let pattern = vm.alloc_selector_pattern(pattern_value);
    let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_positional_primitive(
        selector,
        SignatureKind::Getter,
        constant,
        object_class,
    ))));
    let mut exact_methods = IndexMap::new();
    exact_methods.insert(selector, FrozenMethodBinding::Direct(method));
    let family = vm.heap.alloc(Object::MethodFamily(Box::new(MethodFamilyObject {
        source_behavior: object_class,
        pattern,
        exact_methods,
        rest_candidates: Box::new([]),
    })));
    let receiver = vm.heap.alloc(Object::Instance(InstanceObject::new(object_class, 0)));
    let bound = vm.heap.alloc(Object::BoundMethodFamily(BoundMethodFamilyObject {
        family,
        receiver: Value::obj(receiver),
    }));

    vm.push_root_for_test(Value::obj(bound));
    vm.force_gc();
    assert!(vm.heap.try_get(family).is_some());
    assert!(vm.heap.try_get(method).is_some());
    assert!(vm.heap.try_get(pattern).is_some());
    assert!(vm.heap.try_get(receiver).is_some());

    vm.pop_root_for_test();
    vm.force_gc();
    assert!(vm.heap.try_get(bound).is_none());
    assert!(vm.heap.try_get(family).is_none());
    assert!(vm.heap.try_get(method).is_none());
    assert!(vm.heap.try_get(pattern).is_none());
    assert!(vm.heap.try_get(receiver).is_none());
}

#[test]
fn broad_family_retains_only_acquired_private_operations_across_worlds() {
    let (mut vm, module) = run_inline_module(
        r#"
class Vault {
  init Self() {}
  private secret -> Int = 42
  private secret(_ value: Int) -> Int = value
  grant() -> Dynamic { &self.secret... }
}
let vault = Vault()
let family = vault.grant()
let got = family.get()
let called = family(19)
"#,
    );
    let family_name = vm.get_or_intern("family");
    let family = vm.heap.module(module).get(family_name).unwrap();
    let vault_name = vm.get_or_intern("vault");
    let vault = vm.heap.module(module).get(vault_name).unwrap();
    let getter = vm.get_or_intern("get()");
    let call = vm.get_or_intern("call(_)");
    let call_two = vm.get_or_intern("call(_,_)");
    vm.force_gc();
    assert_eq!(vm.send_dynamic(family, getter, &[]).unwrap(), Value::int(42));
    assert_eq!(vm.send_dynamic(family, call, &[Value::int(19)]).unwrap(), Value::int(19));
    let class = vault.class(&vm);
    let selector = vm.get_or_intern("secret");
    let mut replacement = MethodObject::new_primitive(Signature::new(selector, SignatureKind::Getter, 0), |_, _, _| Ok(Value::int(73)), class);
    replacement.visibility = telos_core::method::MemberVisibility::Private;
    let replacement = vm.heap.alloc(Object::Method(Box::new(replacement)));
    vm.install_method_binding(class, selector, replacement).unwrap();
    assert_eq!(vm.send_dynamic(family, getter, &[]).unwrap(), Value::int(73));
    let new_selector = vm.get_or_intern("secret(_,_)");
    let mut new_method = MethodObject::new_primitive(Signature::new(new_selector, SignatureKind::Method(2), 2), |_, _, _| Ok(Value::int(99)), class);
    new_method.visibility = telos_core::method::MemberVisibility::Private;
    let new_method = vm.heap.alloc(Object::Method(Box::new(new_method)));
    vm.install_method_binding(class, new_selector, new_method).unwrap();
    let error = vm
        .send_dynamic(family, call_two, &[Value::int(1), Value::int(2)])
        .expect_err("late overload cannot extend acquired inventory");
    assert!(format!("{error:?}").contains("acquired operation inventory"), "{error:?}");
    assert!(vm.send_dynamic(vault, selector, &[]).is_err());
}

#[test]
fn broad_family_preserves_symbolic_private_rest_domain() {
    let (mut vm, module) = run_inline_module(
        r#"
class Counter {
  init Self() {}
  private count(*items: Int) -> Int { items.size }
  grant() -> Dynamic { &self.count(_, ...) }
}
let counter = Counter()
let family = counter.grant()
let result = family(1, 2)
"#,
    );
    let result = vm.get_or_intern("result");
    assert_eq!(vm.heap.module(module).get(result), Some(Value::int(2)));
    let family_name = vm.get_or_intern("family");
    let family = vm.heap.module(module).get(family_name).unwrap();
    let call_one = vm.get_or_intern("call(_)");
    let call_three = vm.get_or_intern("call(_,_,_)");
    let call_zero = vm.get_or_intern("call()");
    assert_eq!(vm.send_dynamic(family, call_one, &[Value::int(1)]).unwrap(), Value::int(1));
    assert_eq!(
        vm.send_dynamic(family, call_three, &[Value::int(1), Value::int(2), Value::int(3)]).unwrap(),
        Value::int(3)
    );
    assert!(
        vm.send_dynamic(family, call_zero, &[]).is_err(),
        "pattern remains a restriction on the symbolic rest domain"
    );
}

#[test]
fn empty_broad_family_does_not_gain_operations_after_acquisition() {
    let (mut vm, module) = run_inline_module(
        r#"
class Vault {
  init Self() {}
  private secret -> Int = 42
}
let vault = Vault()
let family: Dynamic = &vault.secret...
"#,
    );
    let family_name = vm.get_or_intern("family");
    let family = vm.heap.module(module).get(family_name).unwrap();
    let getter = vm.get_or_intern("get()");
    let error = vm.send_dynamic(family, getter, &[]).expect_err("inaccessible operation was never acquired");
    assert!(format!("{error:?}").contains("acquired operation inventory"), "{error:?}");
}

#[test]
fn static_family_materializes_aliases_and_distinct_allocations() {
    let (mut vm, module) = run_inline_module(
        r#"
const data Counter(_ count: Int)
const counter = Counter(42)
const first = &counter.count
const second = &counter.count
const alias = first
let runtimeFirst: Dynamic = first
let runtimeSecond: Dynamic = second
let runtimeAlias: Dynamic = alias
let result = runtimeAlias.get()
"#,
    );
    let first_name = vm.get_or_intern("runtimeFirst");
    let second_name = vm.get_or_intern("runtimeSecond");
    let alias_name = vm.get_or_intern("runtimeAlias");
    let result_name = vm.get_or_intern("result");
    let first = vm.heap.module(module).get(first_name).unwrap();
    let second = vm.heap.module(module).get(second_name).unwrap();
    let alias = vm.heap.module(module).get(alias_name).unwrap();
    assert_eq!(first, alias);
    assert_ne!(first, second);
    assert_eq!(vm.heap.module(module).get(result_name), Some(Value::int(42)));
    vm.force_gc();
    let getter = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(first, getter, &[]).unwrap(), Value::int(42));
}

fn module_binding(vm: &mut VM, module: telos_core::heap::ObjRef, name: &str) -> Value {
    let sym = vm.get_or_intern(name);
    vm.heap.module(module).get(sym).unwrap_or_else(|| panic!("expected module binding `{name}`"))
}

#[test]
fn trait_derived_exact_family_preserves_family_identity_protocol_and_closed_authority() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Tagged {
  tag(_ value: Int) -> Int
}
class User {
  init Self() {}
}
impl Tagged for User {
  tag(_ value: Int) -> Int { value + 10 }
}
let user = User()
let family = &user.tag(_)
let isExact = family.isExact
let sel = family.selector
let pat = family.pattern
let result = family(32)
"#,
    );
    let family = module_binding(&mut vm, module, "family");
    let family_id = family.as_obj().expect("trait-derived reference must be a heap object");
    assert!(
        matches!(vm.heap.get(family_id), Object::Family(_)),
        "trait-derived exact reference must be Object::Family, not Object::BoundMethod (found {})",
        family.type_name()
    );
    assert_eq!(module_binding(&mut vm, module, "isExact"), Value::bool(true));
    let tag_selector = vm.get_or_intern("tag(_)");
    assert_eq!(module_binding(&mut vm, module, "sel"), Value::symbol(tag_selector));
    let pat = module_binding(&mut vm, module, "pat");
    assert_eq!(pat.to_string(&vm), "None");
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(42));

    // Survives GC and continues invoking live.
    vm.force_gc();
    let call_one = vm.get_or_intern("call(_)");
    assert_eq!(vm.send_dynamic(family, call_one, &[Value::int(5)]).unwrap(), Value::int(15));

    // Late overload installed on receiver class does not enlarge exact Family authority.
    let user = module_binding(&mut vm, module, "user");
    let user_class = user.class(&vm);
    let late_sel = vm.get_or_intern("tag(_,_)");
    let late_method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_primitive(
        Signature::new(late_sel, SignatureKind::Method(2), 2),
        |_, _, _| Ok(Value::int(999)),
        user_class,
    ))));
    vm.install_method_binding(user_class, late_sel, late_method).unwrap();
    let call_two = vm.get_or_intern("call(_,_)");
    assert!(
        vm.send_dynamic(family, call_two, &[Value::int(1), Value::int(2)]).is_err(),
        "late overload must not expand an acquired exact trait Family"
    );
    let getter = vm.get_or_intern("get()");
    assert!(
        vm.send_dynamic(family, getter, &[]).is_err(),
        "method-kind trait Family must reject getter-kind activation"
    );
}

#[test]
fn trait_derived_default_family_observes_live_inherent_replacement() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Printable {
  raw -> Int
  formatted() -> Int { self.raw + 1 }
}
class User {
  init Self() {}
  raw -> Int = 10
}
impl Printable for User {}
let user = User()
let family = &user.formatted()
"#,
    );
    let user = module_binding(&mut vm, module, "user");
    let family = module_binding(&mut vm, module, "family");
    let family_id = family.as_obj().expect("family must be an object");
    assert!(matches!(vm.heap.get(family_id), Object::Family(_)));

    let call_zero = vm.get_or_intern("call()");
    assert_eq!(vm.send_dynamic(family, call_zero, &[]).unwrap(), Value::int(11));

    // Replace the inherent `raw` requirement live after Family acquisition.
    // A frozen BoundMethod would stay stuck at 11; a live Family observes 74.
    let user_class = user.class(&vm);
    let raw_sel = vm.get_or_intern("raw");
    let replacement = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_primitive(
        Signature::new(raw_sel, SignatureKind::Getter, 0),
        |_, _, _| Ok(Value::int(73)),
        user_class,
    ))));
    vm.install_method_binding(user_class, raw_sel, replacement).unwrap();

    assert_eq!(
        vm.send_dynamic(family, call_zero, &[]).unwrap(),
        Value::int(74),
        "trait-derived Family must observe live replacement of receiver requirements"
    );
}

#[test]
fn trait_derived_default_family_observes_subclass_override() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Printable {
  raw -> String
  formatted() -> String { "[" + self.raw + "]" }
}
base class Base {
  init Self() {}
  raw -> String = "base"
}
impl Printable for Base {}
class Sub is Base {
  init Self() { super() }
  raw -> String = "sub"
}
class Capture {
  Self.make(_ value: Base) -> Dynamic { &value.formatted() }
  Self.direct(_ value: Base) -> String { value.formatted() }
}
let baseFamily = Capture.make(Base())
let subFamily = Capture.make(Sub())
let baseResult = baseFamily()
let subResult = subFamily()
let directSubResult = Capture.direct(Sub())
"#,
    );
    let base_result = module_binding(&mut vm, module, "baseResult");
    let sub_result = module_binding(&mut vm, module, "subResult");
    assert_eq!(base_result.to_string(&vm), "[base]");
    assert_eq!(sub_result.to_string(&vm), "[sub]");
    let direct_sub_result = module_binding(&mut vm, module, "directSubResult");
    assert_eq!(direct_sub_result.to_string(&vm), "[sub]");
}

#[test]
fn trait_derived_derived_conformance_and_generic_caller_evidence_survive_escape_and_gc() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Printable {
  print -> String
}
class User {
  init Self() {}
}
impl Printable for User {
  print -> String = "user"
}
data Box<T>(_ value: T)
impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String { "box(" + self.value.print + ")" }
}
class Capture {
  Self.make<T>(_ box: Box<T>) -> Dynamic
    where T |= Printable
  {
    &box.print
  }
}
let concreteBox = Box(User())
let concreteFamily = &concreteBox.print
let escapedGenericFamily = Capture.make(Box(User()))
"#,
    );
    let concrete = module_binding(&mut vm, module, "concreteFamily");
    let escaped = module_binding(&mut vm, module, "escapedGenericFamily");
    assert!(matches!(vm.heap.get(concrete.as_obj().unwrap()), Object::Family(_)));
    assert!(matches!(vm.heap.get(escaped.as_obj().unwrap()), Object::Family(_)));

    vm.force_gc();
    let getter = vm.get_or_intern("get()");
    let value_getter = vm.get_or_intern("value");
    assert_eq!(vm.send_dynamic(concrete, getter, &[]).unwrap().to_string(&vm), "box(user)");
    assert_eq!(vm.send_dynamic(concrete, value_getter, &[]).unwrap().to_string(&vm), "box(user)");
    assert_eq!(vm.send_dynamic(escaped, getter, &[]).unwrap().to_string(&vm), "box(user)");
    assert_eq!(vm.send_dynamic(escaped, value_getter, &[]).unwrap().to_string(&vm), "box(user)");
}

#[test]
fn trait_derived_data_component_conformance_family_executes_live() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Named {
  name -> String
  banner() -> String { "hello:" + self.name }
}
data Person(_ name: String)
impl Named for Person {}
let person = Person("ada")
let bannerFamily = &person.banner()
let result = bannerFamily()
"#,
    );
    let family = module_binding(&mut vm, module, "bannerFamily");
    assert!(matches!(vm.heap.get(family.as_obj().unwrap()), Object::Family(_)));
    let result = module_binding(&mut vm, module, "result");
    assert_eq!(result.to_string(&vm), "hello:ada");
}

#[test]
fn trait_derived_rest_requirement_exact_family_executes_and_rejects_other_shapes() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Formatter {
  format(_ prefix: String, *items: String) -> String
}
class Joiner {
  init Self() {}
}
impl Formatter for Joiner {
  format(_ prefix: String, *items: String) -> String { prefix }
}
let joiner = Joiner()
let exactMin = &joiner.format(_)
let exactResult = exactMin("head")
"#,
    );
    let family = module_binding(&mut vm, module, "exactMin");
    assert!(matches!(vm.heap.get(family.as_obj().unwrap()), Object::Family(_)));
    let result = module_binding(&mut vm, module, "exactResult");
    assert_eq!(result.to_string(&vm), "head");

    let call_two = vm.get_or_intern("call(_,_)");
    let a = Value::obj(vm.heap.alloc_string("a".to_owned()));
    let b = Value::obj(vm.heap.alloc_string("b".to_owned()));
    assert!(
        vm.send_dynamic(family, call_two, &[a, b]).is_err(),
        "exact trait rest specialization must not accept wider arities"
    );
}

#[test]
fn family_corpus_exact_accessor_method_operator_class_side_and_subscript_forms() {
    let (mut vm, module) = run_inline_module(
        r#"
class Ledger {
  mut _total: Int
  init Self(_ initial: Int) {
    _total = initial
  }
  Self.make(_ seed: Int) -> Ledger { Ledger(seed) }
  total -> Int = _total
  total=(_ next: Int) -> Unit { _total = next }
  add(_ amount: Int, scale: Int) -> Int { _total + amount * scale }
  +(_ delta: Int) -> Int { _total + delta }
  [_ index: Int, bonus: Int] -> Int { _total + index + bonus }
  [_ index: Int, bonus: Int]=(_ value: Int) -> Unit { _total = value + index + bonus }
}

let ledger = Ledger(10)
let getter = &ledger.total
let setter = &ledger.total=(_)
let method = &ledger.add(_, scale)
let op = &ledger.+(_)
let classSide = &Ledger.make(_)
let subGet = &ledger[_, bonus]
let subSet = &ledger[_, bonus]=(_)

let beforeGet = getter.get()
let beforeValue = getter.value
setter.set(20)
let afterSet = getter.get()
setter.value = 30
let afterValueSet = getter.value
let methodOut = method(4, scale: 5)
let opOut = op(7)
let built = classSide(99)
let builtTotal = built.total
let subGetDirect = subGet[2, bonus: 3]
let subGetApi = subGet.get((2, bonus: 3))
subSet[1, bonus: 4] = 50
let afterSubSetDirect = ledger.total
subSet.set((2, bonus: 5), 60)
let afterSubSetApi = ledger.total
"#,
    );
    for name in ["getter", "setter", "method", "op", "classSide", "subGet", "subSet"] {
        let value = module_binding(&mut vm, module, name);
        let id = value.as_obj().unwrap_or_else(|| panic!("{name} must be an object"));
        assert!(matches!(vm.heap.get(id), Object::Family(_)), "{name} must be Object::Family");
    }
    assert_eq!(module_binding(&mut vm, module, "beforeGet"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "beforeValue"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "afterSet"), Value::int(20));
    assert_eq!(module_binding(&mut vm, module, "afterValueSet"), Value::int(30));
    assert_eq!(module_binding(&mut vm, module, "methodOut"), Value::int(50));
    assert_eq!(module_binding(&mut vm, module, "opOut"), Value::int(37));
    assert_eq!(module_binding(&mut vm, module, "builtTotal"), Value::int(99));
    assert_eq!(module_binding(&mut vm, module, "subGetDirect"), Value::int(35));
    assert_eq!(module_binding(&mut vm, module, "subGetApi"), Value::int(35));
    assert_eq!(module_binding(&mut vm, module, "afterSubSetDirect"), Value::int(55));
    assert_eq!(module_binding(&mut vm, module, "afterSubSetApi"), Value::int(67));

    // Negative kind checks: getter rejects call(), setter rejects get(), method rejects get().
    let getter = module_binding(&mut vm, module, "getter");
    let setter = module_binding(&mut vm, module, "setter");
    let method = module_binding(&mut vm, module, "method");
    let call_zero = vm.get_or_intern("call()");
    let get_zero = vm.get_or_intern("get()");
    assert!(vm.send_dynamic(getter, call_zero, &[]).is_err());
    assert!(vm.send_dynamic(setter, get_zero, &[]).is_err());
    assert!(vm.send_dynamic(method, get_zero, &[]).is_err());
}

#[test]
fn family_corpus_pattern_and_symbolic_rest_shapes_positional_labeled_complete_and_split() {
    let (mut vm, module) = run_inline_module(
        r#"
class Sink {
  mut _state: Int
  init Self() { _state = 1 }
  pos(_ first: Int, *rest: Int) -> Int { rest.size }
  lab(_ first: Int, **opts: Int) -> Int { opts.size }
  all(***pack: Int) -> Int { pack.size }
  split(_ first: Int, *rest: Int, **opts: Int) -> Int { rest.size * 10 + opts.size }
  item -> Int = _state
  item=(_ next: Int) -> Unit { _state = next }
  item(_ delta: Int) -> Int { _state + delta }
  [_ index: Int] -> Int { _state + index }
  [_ index: Int]=(_ next: Int) -> Unit { _state = next + index }
}

let sink = Sink()
let posPat: Dynamic = &sink.pos(_, ...)
let labPat: Dynamic = &sink.lab(_, ...)
let allPat: Dynamic = &sink.all(...)
let splitPat: Dynamic = &sink.split(_, ...)
let accessorPat: Dynamic = (&sink.item=)
let wholePat: Dynamic = &sink.item...
let subGetPat: Dynamic = &sink[...]
let subSetPat: Dynamic = &sink[...]=(_)

let pos1 = posPat(5)
let pos3 = posPat(5, 1, 2)
let lab0 = labPat(5)
let lab2 = labPat(5, a: 1, b: 2)
let all0 = allPat()
let allMixed = allPat(1, 2, tag: 3)
let splitMixed = splitPat(5, 1, 2, a: 3, b: 4, c: 5)
let accBefore = accessorPat.get()
accessorPat.set(10)
let accAfter = accessorPat.get()
let wholeGet = wholePat.get()
let wholeCall = wholePat(7)
let subRead = subGetPat[3]
subSetPat[4] = 40
let afterSubWrite = sink.item
"#,
    );
    for name in ["posPat", "labPat", "allPat", "splitPat", "accessorPat", "wholePat", "subGetPat", "subSetPat"] {
        let value = module_binding(&mut vm, module, name);
        let id = value.as_obj().unwrap_or_else(|| panic!("{name} must be an object"));
        assert!(matches!(vm.heap.get(id), Object::Family(_)), "{name} must be Object::Family");
    }
    assert_eq!(module_binding(&mut vm, module, "pos1"), Value::int(0));
    assert_eq!(module_binding(&mut vm, module, "pos3"), Value::int(2));
    assert_eq!(module_binding(&mut vm, module, "lab0"), Value::int(0));
    assert_eq!(module_binding(&mut vm, module, "lab2"), Value::int(2));
    assert_eq!(module_binding(&mut vm, module, "all0"), Value::int(0));
    assert_eq!(module_binding(&mut vm, module, "allMixed"), Value::int(3));
    assert_eq!(module_binding(&mut vm, module, "splitMixed"), Value::int(23));
    assert_eq!(module_binding(&mut vm, module, "accBefore"), Value::int(1));
    assert_eq!(module_binding(&mut vm, module, "accAfter"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "wholeGet"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "wholeCall"), Value::int(17));
    assert_eq!(module_binding(&mut vm, module, "subRead"), Value::int(13));
    assert_eq!(module_binding(&mut vm, module, "afterSubWrite"), Value::int(44));

    // Negative fail-closed checks: pattern mismatch rejects out-of-pattern arity,
    // accessor pattern rejects method call, and GC preserves all pattern Families.
    vm.force_gc();
    let pos_pat = module_binding(&mut vm, module, "posPat");
    let acc_pat = module_binding(&mut vm, module, "accessorPat");
    let call_zero = vm.get_or_intern("call()");
    let call_one = vm.get_or_intern("call(_)");
    assert!(vm.send_dynamic(pos_pat, call_zero, &[]).is_err(), "pos(_, ...) must reject 0 args");
    assert!(vm.send_dynamic(acc_pat, call_one, &[Value::int(1)]).is_err(), "item= must reject method call");
    assert_eq!(vm.send_dynamic(pos_pat, call_one, &[Value::int(9)]).unwrap(), Value::int(0));
}

#[test]
fn family_corpus_conditional_inherent_subclass_override_and_rest_modes() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Printable {
  print -> String
}
class Tag {
  init Self() {}
}
impl Printable for Tag {
  print -> String = "tag"
}
base class Box<T> {
  _value: T
  init Self(_ value: T) { _value = value }
  value -> T = _value
}
impl<T> Box<T>
  where T |= Printable
{
  render(_ prefix: String) -> String { prefix + ":" + self.value.print }
  lab(_ prefix: String, **opts: String) -> String { prefix + ":" + self.value.print }
  all(***pack: String) -> String { self.value.print }
}
class FancyBox<T> is Box<T> {
  init Self(_ value: T) { super(value) }
  render(_ prefix: String) -> String { "fancy:" + prefix }
}
class Capture {
  Self.makeRender<T>(_ box: Box<T>) -> Dynamic
    where T |= Printable
  {
    &box.render(_)
  }
}

let baseBox = Box(Tag())
let fancyBox = FancyBox(Tag())
let baseRender = Capture.makeRender(baseBox)
let fancyRender = Capture.makeRender(fancyBox)
let labFamily: Dynamic = &baseBox.lab(_, ...)
let allFamily: Dynamic = &baseBox.all(...)

let baseOut = baseRender("ok")
let fancyOut = fancyRender("ok")
let labOut0 = labFamily("k")
let labOut1 = labFamily("k", extra: "x")
let allOut0 = allFamily()
let allOut2 = allFamily("a", b: "c")
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "baseOut").to_string(&vm), "ok:tag");
    assert_eq!(module_binding(&mut vm, module, "fancyOut").to_string(&vm), "fancy:ok");
    assert_eq!(module_binding(&mut vm, module, "labOut0").to_string(&vm), "k:tag");
    assert_eq!(module_binding(&mut vm, module, "labOut1").to_string(&vm), "k:tag");
    assert_eq!(module_binding(&mut vm, module, "allOut0").to_string(&vm), "tag");
    assert_eq!(module_binding(&mut vm, module, "allOut2").to_string(&vm), "tag");

    vm.force_gc();
    let base_render = module_binding(&mut vm, module, "baseRender");
    let call_one = vm.get_or_intern("call(_)");
    let arg = Value::obj(vm.heap.alloc_string("gc".to_owned()));
    assert_eq!(vm.send_dynamic(base_render, call_one, &[arg]).unwrap().to_string(&vm), "gc:tag");
}

#[test]
fn family_corpus_protected_authority_escape_does_not_leak_receiver_member() {
    let (mut vm, module) = run_inline_module(
        r#"
base class Account {
  init Self() {}
  protected auditCode -> Int = 707
}
class SubAccount is Account {
  init Self() { super() }
  grantAudit() -> Dynamic { &self.auditCode }
}
let account = SubAccount()
let family = account.grantAudit()
let result = family.get()
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(707));
    vm.force_gc();
    let family = module_binding(&mut vm, module, "family");
    let getter = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(family, getter, &[]).unwrap(), Value::int(707));

    let account = module_binding(&mut vm, module, "account");
    let audit_sel = vm.get_or_intern("auditCode");
    assert!(
        vm.send_dynamic(account, audit_sel, &[]).is_err(),
        "possessing a protected Family must not expose the original receiver member publicly"
    );

    let unauthorized = r#"
base class Account {
  init Self() {}
  protected auditCode -> Int = 707
}
let account = Account()
let leaked = &account.auditCode
"#;
    if let Ok((mut vm, program, _)) = compile_inline(unauthorized) {
        let error = vm.run_compiled(&program).expect_err("unauthorized protected acquisition must fail");
        assert!(format!("{error:?}").contains("member.protected_access"), "{error:?}");
    }
}

#[test]
fn trait_pattern_family_mixed_members_keep_live_authority() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Tagged {
  tag -> Int
  tag(_ value: Int) -> Int { self.tag + value }
}
class User {
  init Self() {}
  tag(_ first: Int, _ second: Int) -> Int { first + second }
}
impl Tagged for User {
  tag -> Int = 10
}
let user = User()
let family: Dynamic = &user.tag...
let getterResult = family.get()
let defaultResult = family(32)
let inherentResult = family(20, 22)
let typedFamily = &user.tag...
let typedGetter = typedFamily.get()
let typedDefault = typedFamily(32)
let typedInherent = typedFamily(20, 22)
"#,
    );
    let family = module_binding(&mut vm, module, "family");
    assert!(matches!(vm.heap.get(family.as_obj().unwrap()), Object::Family(_)));
    assert_eq!(module_binding(&mut vm, module, "getterResult"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "defaultResult"), Value::int(42));
    assert_eq!(module_binding(&mut vm, module, "inherentResult"), Value::int(42));
    assert_eq!(module_binding(&mut vm, module, "typedGetter"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "typedDefault"), Value::int(42));
    assert_eq!(module_binding(&mut vm, module, "typedInherent"), Value::int(42));
    vm.force_gc();
    let call = vm.get_or_intern("call(_)");
    assert_eq!(vm.send_dynamic(family, call, &[Value::int(2)]).unwrap(), Value::int(12));
    let bad = vm.get_or_intern("call(_,_,_)");
    assert!(vm.send_dynamic(family, bad, &[Value::int(1); 3]).is_err());
}

#[test]
fn trait_pattern_family_preserves_symbolic_rest_and_escaped_generic_evidence() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Formatter {
  format(_ prefix: String, *items: String) -> String
}
class Joiner {
  init Self() {}
}
impl Formatter for Joiner {
  format(_ prefix: String, *items: String) -> String { prefix }
}
trait Printable {
  print -> String
}
class User {
  init Self() {}
}
impl Printable for User {
  print -> String = "ada"
}
data Box<T>(_ value: T)
impl<T> Printable for Box<T> where T |= Printable {
  print -> String { "box(" + self.value.print + ")" }
}
class Capture {
  Self.make<T>(_ box: Box<T>) -> Dynamic where T |= Printable {
    &box.print...
  }
}
let joiner = Joiner()
let restFamily: Dynamic = &joiner.format(...)
let restResult = restFamily("head", "one", "two")
let escaped: Dynamic = Capture.make(Box(User()))
let escapedResult = escaped.get()
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "restResult").to_string(&vm), "head");
    assert_eq!(module_binding(&mut vm, module, "escapedResult").to_string(&vm), "box(ada)");
    let escaped = module_binding(&mut vm, module, "escaped");
    vm.force_gc();
    let get = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(escaped, get, &[]).unwrap().to_string(&vm), "box(ada)");
    let rest = module_binding(&mut vm, module, "restFamily");
    let zero = vm.get_or_intern("call()");
    assert!(vm.send_dynamic(rest, zero, &[]).is_err());
}

#[test]
fn assumed_exact_family_escapes_generic_frames_and_preserves_authority() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Tagged {
  tag -> Int
  add(_ value: Int) -> Int { self.tag + value }
}
class User {
  init Self() {}
}
impl Tagged for User {
  tag -> Int = 10
}
class Capture {
  Self.getter<T>(_ value: T) -> Dynamic where T |= Tagged { &value.tag }
  Self.method<T>(_ value: T) -> Dynamic where T |= Tagged { &value.add(_) }
  Self.forward<T>(_ value: T) -> Dynamic where T |= Tagged { Capture.method(value) }
  Self.typed<T>(_ value: T) -> Int where T |= Tagged {
    let family = &value.tag
    family.get()
  }
}
let user = User()
let getter: Dynamic = Capture.getter(user)
let method: Dynamic = Capture.forward(user)
let result = getter.get()
let added = method(32)
let typedResult = Capture.typed(user)
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "added"), Value::int(42));
    assert_eq!(module_binding(&mut vm, module, "typedResult"), Value::int(10));
    let getter = module_binding(&mut vm, module, "getter");
    let method = module_binding(&mut vm, module, "method");
    assert!(matches!(vm.heap.get(getter.as_obj().unwrap()), Object::Family(_)));
    assert!(matches!(vm.heap.get(method.as_obj().unwrap()), Object::Family(_)));
    vm.force_gc();
    let call = vm.get_or_intern("call(_)");
    assert_eq!(vm.send_dynamic(method, call, &[Value::int(32)]).unwrap(), Value::int(42));
    let get = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(getter, get, &[]).unwrap(), Value::int(10));
    let zero = vm.get_or_intern("call()");
    assert!(vm.send_dynamic(getter, zero, &[]).is_err());
}

#[test]
fn assumed_exact_family_rejects_missing_and_ambiguous_evidence() {
    for source in [
        r#"
class Capture {
  Self.make<T>(_ value: T) -> Dynamic { &value.tag }
}
"#,
        r#"
trait First { tag -> Int }
trait Second { tag -> Int }
class Capture {
  Self.make<T>(_ value: T) -> Dynamic where T |= First, T |= Second { &value.tag }
}
"#,
    ] {
        assert!(compile_inline(source).is_err(), "unproven generic Family must not compile: {source}");
    }
}

#[test]
fn assumed_pattern_family_supports_multiple_requirements_supertraits_rest_and_isolation() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Base {
  tag -> Int
}
trait Tagged |= Base {
  tag(_ value: Int) -> Int { self.tag + value }
  tag(*items: String, prefix: String) -> String
}
class User {
  init Self() {}
  tag -> Int = 10
  tag(_ a: Int, _ b: Int) -> Int { a + b }
}
impl Tagged for User {
  tag(*items: String, prefix: String) -> String { prefix }
}
class Capture {
  Self.make<T>(_ value: T) -> Dynamic where T |= Tagged { &value.tag... }
  Self.duplicate<T>(_ value: T) -> Dynamic where T |= Tagged, T |= Base { &value.tag... }
  Self.forward<T>(_ value: T) -> Dynamic where T |= Tagged { Capture.make(value) }
  Self.empty<T>(_ value: T) -> Dynamic where T |= Tagged { &value.missing... }
}
let user = User()
let family: Dynamic = Capture.forward(user)
let dup: Dynamic = Capture.duplicate(user)
let empty: Dynamic = Capture.empty(user)
let g = family.get()
let m = family(32)
let r = family("a", "b", prefix: "head")
let dg = dup.value
let dm = dup(5)
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "g"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "m"), Value::int(42));
    assert_eq!(module_binding(&mut vm, module, "r").to_string(&vm), "head");
    assert_eq!(module_binding(&mut vm, module, "dg"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "dm"), Value::int(15));
    let family = module_binding(&mut vm, module, "family");
    let empty = module_binding(&mut vm, module, "empty");
    assert!(matches!(vm.heap.get(family.as_obj().unwrap()), Object::Family(_)));
    vm.force_gc();
    let call_one = vm.get_or_intern("call(_)");
    assert_eq!(vm.send_dynamic(family, call_one, &[Value::int(32)]).unwrap(), Value::int(42));
    // Must NOT discover User's inherent 2-arg `tag(_,_)` outside the statically admitted trait surface.
    let call_two = vm.get_or_intern("call(_,_)");
    assert!(
        vm.send_dynamic(family, call_two, &[Value::int(1), Value::int(2)]).is_err(),
        "assumed pattern Family must not enumerate runtime class methods outside trait constraints"
    );
    let get = vm.get_or_intern("get()");
    assert!(
        vm.send_dynamic(empty, get, &[]).is_err(),
        "empty assumed pattern Family must fail closed on activation"
    );

    // Distinct ambiguous requirements overlapping the pattern must fail closed at compile time.
    let ambiguous_pattern = r#"
trait First { tag -> Int }
trait Second { tag -> Int }
class Capture {
  Self.make<T>(_ value: T) -> Dynamic where T |= First, T |= Second { &value.tag... }
}
"#;
    assert!(
        compile_inline(ambiguous_pattern).is_err(),
        "ambiguous overlapping trait requirements in pattern Family must be rejected"
    );
}

#[test]
fn class_side_generic_assumed_exact_and_pattern_family() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Factory {
  Self.make -> Int
  Self.make(_ scale: Int) -> Int
}
class Widget {
  init Self() {}
}
impl Factory for Widget {
  Self.make -> Int = 7
  Self.make(_ scale: Int) -> Int { scale * 3 }
}
class Capture {
  Self.exact<T>() -> Dynamic where T |= Factory { &T.make }
  Self.exactMethod<T>() -> Dynamic where T |= Factory { &T.make(_) }
  Self.pattern<T>() -> Dynamic where T |= Factory { &T.make... }
}
let exact: Dynamic = Capture.exact<Widget>()
let exactMethod: Dynamic = Capture.exactMethod<Widget>()
let pattern: Dynamic = Capture.pattern<Widget>()
let v1 = exact.get()
let v2 = exactMethod(6)
let v3 = pattern.value
let v4 = pattern(8)
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "v1"), Value::int(7));
    assert_eq!(module_binding(&mut vm, module, "v2"), Value::int(18));
    assert_eq!(module_binding(&mut vm, module, "v3"), Value::int(7));
    assert_eq!(module_binding(&mut vm, module, "v4"), Value::int(24));
    let exact = module_binding(&mut vm, module, "exact");
    let pattern = module_binding(&mut vm, module, "pattern");
    assert!(matches!(vm.heap.get(exact.as_obj().unwrap()), Object::Family(_)));
    assert!(matches!(vm.heap.get(pattern.as_obj().unwrap()), Object::Family(_)));
    vm.force_gc();
    let get = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(exact, get, &[]).unwrap(), Value::int(7));
    let call_one = vm.get_or_intern("call(_)");
    assert_eq!(vm.send_dynamic(pattern, call_one, &[Value::int(9)]).unwrap(), Value::int(27));
}

#[test]
fn abstract_trait_self_exact_and_pattern_family() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Tagged {
  tag -> Int
  tag(_ delta: Int) -> Int { self.tag + delta }
  captureExact -> Dynamic { &self.tag }
  capturePattern -> Dynamic { &self.tag... }
}
class User {
  init Self() {}
}
impl Tagged for User {
  tag -> Int = 10
}
let user = User()
let exact: Dynamic = user.captureExact
let pattern: Dynamic = user.capturePattern
let a = exact.get()
let b = pattern.value
let c = pattern(32)
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "a"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "b"), Value::int(10));
    assert_eq!(module_binding(&mut vm, module, "c"), Value::int(42));
    let exact = module_binding(&mut vm, module, "exact");
    let pattern = module_binding(&mut vm, module, "pattern");
    assert!(matches!(vm.heap.get(exact.as_obj().unwrap()), Object::Family(_)));
    assert!(matches!(vm.heap.get(pattern.as_obj().unwrap()), Object::Family(_)));
    vm.force_gc();
    let get = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(exact, get, &[]).unwrap(), Value::int(10));
    let call_one = vm.get_or_intern("call(_)");
    assert_eq!(vm.send_dynamic(pattern, call_one, &[Value::int(5)]).unwrap(), Value::int(15));
}

#[test]
fn assumed_family_generic_requirement_method_specialization() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Show {
  show -> String
}
class Label {
  _text: String
  init Self(_ text: String) { _text = text }
  text -> String = _text
}
impl Show for Label {
  show -> String = self.text
}
trait Combiner {
  prefix -> String
  combine<U>(_ item: U) -> String where U |= Show
  defaultCombine<U>(_ item: U) -> String where U |= Show {
    self.prefix + ":" + item.show
  }
}
class Builder {
  init Self() {}
}
impl Combiner for Builder {
  prefix -> String = "b"
  combine<V>(_ item: V) -> String where V |= Show {
    self.prefix + "-" + item.show
  }
}
class Runner {
  Self.runImpl<T, W>(_ target: T, _ item: W) -> String where T |= Combiner, W |= Show {
    let f = &target.combine(_)
    f(item)
  }
  Self.runDefault<T, W>(_ target: T, _ item: W) -> String where T |= Combiner, W |= Show {
    let f = &target.defaultCombine(_)
    f(item)
  }
}
let b = Builder()
let l = Label("ok")
let r1 = Runner.runImpl(b, l)
let r2 = Runner.runDefault(b, l)
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "r1").to_string(&vm), "b-ok");
    assert_eq!(module_binding(&mut vm, module, "r2").to_string(&vm), "b:ok");
}

#[test]
fn existential_exact_and_pattern_family_with_supertraits_and_self_erasure() {
    let (mut vm, module) = run_inline_module(
        r#"
trait Base {
  base -> Int
}
trait Printable |= Base {
  print -> String
  print(_ suffix: String) -> String { self.print + suffix }
  cloneSelf -> Self
}
class User {
  _name: String
  init Self(_ name: String) { _name = name }
  name -> String = _name
  base -> Int = 99
  print(_ a: Int, _ b: Int) -> Int { a + b }
}
impl Printable for User {
  print -> String = self.name
  cloneSelf -> Self { User(self.name + "!") }
}
class Capture {
  Self.exact(_ value: any Printable) -> Dynamic { &value.print }
  Self.supertrait(_ value: any Printable) -> Dynamic { &value.base }
  Self.pattern(_ value: any Printable) -> Dynamic { &value.print... }
  Self.cloneRef(_ value: any Printable) -> Dynamic { &value.cloneSelf }
}
let p: any Printable = User("ada")
let exact: Dynamic = Capture.exact(p)
let superRef: Dynamic = Capture.supertrait(p)
let pattern: Dynamic = Capture.pattern(p)
let cloneRef: Dynamic = Capture.cloneRef(p)
let s1 = exact.get()
let b1 = superRef.get()
let s2 = pattern.value
let s3 = pattern("?")
let cloned: Dynamic = cloneRef.get()
"#,
    );
    assert_eq!(module_binding(&mut vm, module, "s1").to_string(&vm), "ada");
    assert_eq!(module_binding(&mut vm, module, "b1"), Value::int(99));
    assert_eq!(module_binding(&mut vm, module, "s2").to_string(&vm), "ada");
    assert_eq!(module_binding(&mut vm, module, "s3").to_string(&vm), "ada?");
    let cloned = module_binding(&mut vm, module, "cloned");
    assert!(
        cloned.is_existential(),
        "existential Family returning Self must preserve existential erasure, got {}",
        cloned.type_name()
    );
    let exact = module_binding(&mut vm, module, "exact");
    let pattern = module_binding(&mut vm, module, "pattern");
    assert!(matches!(vm.heap.get(exact.as_obj().unwrap()), Object::Family(_)));
    assert!(matches!(vm.heap.get(pattern.as_obj().unwrap()), Object::Family(_)));
    vm.force_gc();
    let get = vm.get_or_intern("get()");
    assert_eq!(vm.send_dynamic(exact, get, &[]).unwrap().to_string(&vm), "ada");
    let call_two = vm.get_or_intern("call(_,_)");
    assert!(
        vm.send_dynamic(pattern, call_two, &[Value::int(1), Value::int(2)]).is_err(),
        "existential pattern Family must not expose unacquired concrete class overloads"
    );
}

#[test]
fn restricted_family_erasure_does_not_recover_omitted_selector() {
    let source = r#"
from universe.callable.family import Family
protocol IntegerTransfer {
    transfer(_ value: Int) -> Int
}
class Channel {
    init Self() {}
    transfer(_ value: Int) -> Int { value + 1 }
    transfer(_ value: String, limit: Int) -> String { value }
}
class Erased {
    Self.invoke(_ family: Dynamic) -> Dynamic {
        family("forbidden", limit: 1)
    }
}
let channel = Channel()
let restricted = (&channel.transfer(...)).restrict<IntegerTransfer>()
Erased.invoke(restricted)
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "familyrestricterasure",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("erased restricted Family project compiles");
    let mut vm = crate::vm_support::universe_vm();
    let error = vm.run_compiled(&program).expect_err("omitted selector must remain unavailable after erasure");
    let VmDriveError::Guest(PhError::ModuleInitialization(initialization)) = error else {
        panic!("expected module initialization envelope, got {error:?}");
    };
    let ModuleFailure::Initializer { cause } = initialization.failure.as_ref() else {
        panic!("expected initializer failure, got {:?}", initialization.failure);
    };
    let PhError::Runtime(RuntimeError::SelectorPatternMismatch(ctx)) = cause.as_ref() else {
        panic!("expected selector-pattern confinement failure, got {cause:?}");
    };
    assert_eq!(ctx.selector.encode(), "transfer(_,limit)");
}

#[test]
fn family_restriction_native_rejects_calls_without_certified_site_evidence() {
    let source = "class Channel {\n  init Self() {}\n  transfer(_ value: Int) -> Int = value\n}\nlet channel = Channel()\nlet broad = &channel.transfer(...)\n";
    let (mut vm, program, _closure) = compile_inline(source).expect("broad Family fixture compiles");
    vm.run_compiled(&program).expect("broad Family fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let broad = module_binding(&mut vm, module, "broad");
    let restrict = vm.get_or_intern("restrict()");
    let error = vm
        .send_dynamic(broad, restrict, &[])
        .expect_err("runtime restriction without a certified source site must fail closed");
    let VmDriveError::Guest(PhError::NativeOrigin { source, .. }) = error else {
        panic!("expected native-origin restriction failure, got {error:?}");
    };
    let PhError::Runtime(RuntimeError::NotAllowed(message)) = source.as_ref() else {
        panic!("expected NotAllowed restriction failure, got {source:?}");
    };
    assert!(message.contains("compiler-certified restriction evidence"), "{message}");
}

#[test]
fn generic_family_restriction_wrapper_executes_from_certified_symbolic_scope() {
    let source = r#"
from universe.callable.dispatch import Protocol
from universe.callable.family import Family
protocol BothTransfer {
    transfer(_ value: Int) -> Int
    transfer(_ value: String, limit: Int) -> String
}
protocol IntegerTransfer {
    transfer(_ value: Int) -> Int
}
class Narrowing {
    Self.restrict<P, Q>(_ family: Family<P>) -> Family<Q::Closed>
        where P |= Protocol,
              Q |= Protocol,
              P <: Q::Requirements::Open
    {
        family.restrict<Q>()
    }
}
class Channel {
    init Self() {}
    transfer(_ value: Int) -> Int { value + 1 }
    transfer(_ value: String, limit: Int) -> String { value }
}
let channel = Channel()
let broad: Family<BothTransfer> = &channel.transfer(...)
let restricted = Narrowing.restrict<BothTransfer, IntegerTransfer>(broad)
let result: Int = restricted(42)
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "genericfamilyrestrict",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("generic Family restriction project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("generic Family restriction executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(43));
}

#[test]
fn ground_family_restriction_executes_through_certified_scope() {
    let source = r#"
from universe.callable.family import Family
protocol IntegerTransfer {
    transfer(_ value: Int) -> Int
}
class Channel {
    init Self() {}
    transfer(_ value: Int) -> Int { value + 1 }
    transfer(_ value: String, limit: Int) -> String { value }
}
let channel = Channel()
let broad = &channel.transfer(...)
let restricted = broad.restrict<IntegerTransfer>()
let result: Int = restricted(42)
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(scratch.path(), "familyrestrict", &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("ground Family restriction project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("ground Family restriction executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(43));

    let restricted = module_binding(&mut vm, module, "restricted");
    let restricted_id = restricted.as_obj().expect("restricted Family object");
    assert!(matches!(vm.heap.get(restricted_id), Object::Family(_)));
    let selector_member = vm.get_or_intern("selector");
    let reflected_selector = vm.send_dynamic(restricted, selector_member, &[]).expect("restricted selector reflects");
    let selector = reflected_selector.as_symbol().expect("single exact restriction reflects an exact selector");
    assert_eq!(vm.resolve_symbol(selector), "transfer(_)");
}

/// A Family's nominal contract must remain sufficient after denotation is
/// lost at a typed parameter boundary. Runtime dispatch still uses the
/// original acquired receiver and inventory.
#[test]
fn nominal_bound_family_activates_across_typed_parameter_boundaries() {
    let source = r#"
from universe.callable.family import Family
protocol Read { read(_ value: Int) -> Int }
protocol Balance { balance -> Int }
class Meter {
    init Self() {}
    read(_ value: Int) -> Int { value + 1 }
    balance -> Int { 42 }
}
class Probe {
    Self.invoke(_ family: Family<Read>) -> Int { family(7) }
    Self.get(_ family: Family<Balance>) -> Int { family.get() }
}
let meter = Meter()
let read: Family<Read> = &meter.read(_)
let balance: Family<Balance> = &meter.balance
let result = Probe.invoke(read) + Probe.get(balance)
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(scratch.path(), "nominalfamily", &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("nominal Family project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("nominal Family executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(50));
}

#[test]
fn repeated_and_empty_family_restriction_preserve_monotonicity_and_runtime_membership() {
    let source = r#"
from universe.callable.family import Family
protocol BothTransfer {
    transfer(_ value: Int) -> Int
    transfer(_ value: String, limit: Int) -> String
}
protocol IntegerTransfer {
    transfer(_ value: Int) -> Int
}
protocol EmptyTransfer {}
class Channel {
    init Self() {}
    transfer(_ value: Int) -> Int { value + 1 }
    transfer(_ value: String, limit: Int) -> String { value }
}
class Erased {
    Self.matchesNarrow(_ family: Dynamic) -> Bool {
        family is Family<IntegerTransfer::Closed>
    }
    Self.matchesBroad(_ family: Dynamic) -> Bool {
        family is Family<BothTransfer::Closed>
    }
    Self.invoke(_ family: Dynamic) -> Dynamic {
        family(1)
    }
}
let channel = Channel()
let broad = &channel.transfer(...)
let r1 = broad.restrict<BothTransfer>()
let r2 = r1.restrict<IntegerTransfer>()
let r3 = r2.restrict<EmptyTransfer>()
let value: Int = r2(41)
let matchesNarrow: Bool = Erased.matchesNarrow(r2)
let matchesBroad: Bool = Erased.matchesBroad(r2)
let emptyIsExact: Bool = r3.isExact
let emptyHasNoSelector: Bool = r3.selector is None
let emptyHasNoPattern: Bool = r3.pattern is None
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "familyrestrictchain",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("chained Family restriction project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("chained Family restriction executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&mut vm, module, "value"), Value::int(42));
    assert_eq!(module_binding(&mut vm, module, "matchesNarrow"), Value::bool(true));
    assert_eq!(module_binding(&mut vm, module, "matchesBroad"), Value::bool(false));
    assert_eq!(module_binding(&mut vm, module, "emptyIsExact"), Value::bool(false));
    assert_eq!(module_binding(&mut vm, module, "emptyHasNoSelector"), Value::bool(true));
    assert_eq!(module_binding(&mut vm, module, "emptyHasNoPattern"), Value::bool(true));

    let r3 = module_binding(&mut vm, module, "r3");
    let erased = module_binding(&mut vm, module, "Erased");
    let invoke = vm.get_or_intern("invoke(_)");
    let error = vm
        .send_dynamic(erased, invoke, &[r3])
        .expect_err("empty restricted Family must reject every activation after erasure");
    let VmDriveError::Guest(PhError::NativeOrigin { source, .. }) = error else {
        panic!("expected native-origin empty restriction failure, got {error:?}");
    };
    let PhError::Runtime(RuntimeError::NotAllowed(message)) = source.as_ref() else {
        panic!("expected NotAllowed empty restriction failure, got {source:?}");
    };
    assert!(message.contains("restricted operation scope"), "{message}");
}

#[test]
fn generic_family_restriction_wrapper_enforces_instantiated_scope() {
    let source = r#"
from universe.callable.family import Family
protocol IntegerTransfer {
    transfer(_ value: Int) -> Int
}
class Channel {
    init Self() {}
    transfer(_ value: Int) -> Int { value + 1 }
    transfer(_ value: String, limit: Int) -> String { value }
}
class Narrower {
    Self.narrow<P, Q>(_ family: Family<P>) -> Family<Q::Closed>
      where P |= Protocol,
            Q |= Protocol,
            P <: Q::Requirements::Open
    {
        family.restrict<Q>()
    }
}
class Erased {
    Self.invokeOmitted(_ family: Dynamic) -> Dynamic {
        family("forbidden", limit: 1)
    }
}
let channel = Channel()
let broad = &channel.transfer(...)
let restricted = Narrower.narrow<Channel::Surface, IntegerTransfer>(broad)
let result: Int = restricted(41)
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "familyrestrictgeneric",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    // Family's declaration requires Protocol evidence for P. The generic
    // wrapper must declare that obligation, not synthesize it from spelling
    // the applied type or leave the checked restriction site unpublished.
    let missing_bound = source.replace("where P |= Protocol,\n            Q |= Protocol,", "where Q |= Protocol,");
    let invalid = crate::modules_package_chain_support::package(
        scratch.path(),
        "familyrestrictmissingbound",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", &missing_bound)],
    );
    let error = ProgramCompiler::compile_entry_selection(EntrySelection::Project(invalid))
        .expect_err("missing owner Protocol evidence must reject generic restriction");
    assert!(format!("{error:?}").contains("does not conform to trait `Protocol`"));
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("generic Family restriction wrapper project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("generic Family restriction wrapper executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&mut vm, module, "result"), Value::int(42));

    let restricted = module_binding(&mut vm, module, "restricted");
    let erased = module_binding(&mut vm, module, "Erased");
    let invoke = vm.get_or_intern("invokeOmitted(_)");
    let error = vm
        .send_dynamic(erased, invoke, &[restricted])
        .expect_err("generic restricted Family must reject omitted selector after erasure");
    let VmDriveError::Guest(PhError::Runtime(RuntimeError::SelectorPatternMismatch(ctx))) = error else {
        panic!("expected SelectorPatternMismatch after generic restriction, got {error:?}");
    };
    assert_eq!(ctx.selector.encode(), "transfer(_,limit)");
}

const SYMBOLIC_REST_RESTRICTION_SOURCE: &str = r#"
from universe.callable.dispatch import Protocol
from universe.callable.family import Family
protocol Both {
    collect(***items: Int) -> Int
}
protocol Positional {
    collect(*items: Int) -> Int
}
protocol Exact {
    collect(_ first: Int) -> Int
}
class Narrowing {
    Self.restrict<P, Q>(_ family: Family<P>) -> Family<Q::Closed>
        where P |= Protocol, Q |= Protocol, P <: Q::Requirements::Open
    { family.restrict<Q>() }
}
class Collector {
    collect(***items: Int) -> Int { 42 }
}
let collector = Collector()
let broad: Family<Both> = &collector.collect(...)
let restricted = broad.restrict<Positional>()
let generic = Narrowing.restrict<Both, Positional>(broad)
let exact = restricted.restrict<Exact>()
let empty: Int = restricted()
let many: Int = restricted(1, 2)
let genericResult: Int = generic(1, 2, 3)
let exactResult: Int = exact(1)
"#;

#[test]
fn symbolic_rest_family_restriction_confines_ground_and_generic_scopes() {
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "symbolicfamilyrestrict",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", SYMBOLIC_REST_RESTRICTION_SOURCE)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("symbolic Family restriction project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("symbolic Family restriction executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_symbolic_rest_restriction(&mut vm, module);
}

fn assert_symbolic_rest_restriction(vm: &mut telos_core::vm::VM, module: telos_core::heap::ObjRef) {
    for name in ["empty", "many", "genericResult", "exactResult"] {
        assert_eq!(module_binding(vm, module, name), Value::int(42));
    }
    let broad = module_binding(vm, module, "broad");
    let restricted = module_binding(vm, module, "restricted");
    let generic = module_binding(vm, module, "generic");
    let exact = module_binding(vm, module, "exact");
    let labeled = vm.get_or_intern("call(extra)");
    let call_two = vm.get_or_intern("call(_,_)");
    assert_eq!(vm.send_dynamic(broad, labeled, &[Value::int(1)]).unwrap(), Value::int(42));
    assert!(vm.send_dynamic(restricted, labeled, &[Value::int(1)]).is_err());
    assert!(vm.send_dynamic(generic, labeled, &[Value::int(1)]).is_err());
    assert!(vm.send_dynamic(exact, call_two, &[Value::int(1), Value::int(2)]).is_err());
}

#[test]
fn source_free_symbolic_rest_family_restriction_rejects_widened_scope() {
    use crate::modules_package_chain_support::{full_universe, package, remove_package_source, with_edited_executable};
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("temporary project");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "symbolicfamilyrestrictartifact",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", SYMBOLIC_REST_RESTRICTION_SOURCE)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build symbolic Family package");
    remove_package_source(&project);
    let corrupted = with_edited_executable(&artifact.bytes, &limits, |image| {
        let domain = image
            .semantic_pools
            .iter_mut()
            .flat_map(|pool| &mut pool.family_restriction_specs)
            .flat_map(|spec| &mut spec.domains)
            .find(|domain| domain.fixed == "collect()" && domain.positional_rest && !domain.labeled_rest)
            .expect("ground positional restriction");
        domain.labeled_rest = true;
    });
    let rejection = load_package_telosc_from_bytes(&corrupted, &universe, &[], &limits)
        .err()
        .expect("widened portable Family scope must be rejected");
    assert!(
        format!("{rejection:?}").contains("portable Family restriction scope disagrees"),
        "{rejection:?}"
    );
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("admit source-free symbolic Family package");
    let mut vm = universe.new_vm().expect("fresh VM");
    loaded.install_into(&mut vm).expect("source-free Family restriction executes");
    let module = vm
        .module_registry
        .iter()
        .find(|(id, _)| id.project == telos_modules::ProjectIdentity::Resolved(loaded.project) && id.path.to_string() == "main")
        .map(|(_, record)| record.object)
        .expect("entry module");
    assert_symbolic_rest_restriction(&mut vm, module);
}

const PARTIAL_SYMBOLIC_FAMILY_SOURCE: &str = r#"
from universe.callable.family import Family
protocol AtLeastTwo {
    collect(_ first: Int, _ second: Int, ***items: Int) -> Int
}
protocol AtLeastThree {
    collect(_ first: Int, _ second: Int, _ third: Int, *items: Int) -> Int
}
class Collector {
    collect(***items: Int) -> Int { 42 }
}
let collector = Collector()
let family: Family<AtLeastTwo> = &collector.collect(_, _, ...)
let narrowed = family.restrict<AtLeastThree>()
let two: Int = family(1, 2)
let four: Int = family(1, 2, 3, extra: 4)
let three: Int = narrowed(1, 2, 3)
"#;

#[test]
fn partial_symbolic_family_acquisition_retains_specialized_prefix_and_runtime_scope() {
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "partialfamily",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", PARTIAL_SYMBOLIC_FAMILY_SOURCE)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("partial nominal Family project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("partial Family executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_partial_symbolic_family(&mut vm, module);
}

fn assert_partial_symbolic_family(vm: &mut telos_core::vm::VM, module: telos_core::heap::ObjRef) {
    for name in ["two", "four", "three"] {
        assert_eq!(module_binding(vm, module, name), Value::int(42));
    }
    let family = module_binding(vm, module, "family");
    let narrowed = module_binding(vm, module, "narrowed");
    let one = vm.get_or_intern("call(_)");
    let two = vm.get_or_intern("call(_,_)");
    let label = vm.get_or_intern("call(_,_,_,extra)");
    assert!(vm.send_dynamic(family, one, &[Value::int(1)]).is_err());
    assert!(vm.send_dynamic(narrowed, two, &[Value::int(1), Value::int(2)]).is_err());
    assert!(vm.send_dynamic(narrowed, label, &[Value::int(1); 4]).is_err());
    assert_eq!(vm.send_dynamic(family, label, &[Value::int(1); 4]).unwrap(), Value::int(42));
}

#[test]
fn source_free_partial_symbolic_family_acquisition_preserves_confined_prefix() {
    use crate::modules_package_chain_support::{full_universe, package, remove_package_source, with_edited_executable};
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("temporary project");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "partialfamilyartifact",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", PARTIAL_SYMBOLIC_FAMILY_SOURCE)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build partial symbolic Family package");
    remove_package_source(&project);
    // The original declaration key is unchanged. Broadening only the
    // executable acquisition pattern must still fail checked-site admission.
    let corrupted = with_edited_executable(&artifact.bytes, &limits, |image| {
        use telos_compiler_artifact::executable::constant::{ConstantRecipeV1, SelectorBaseV1, SelectorSlotV1};
        let pattern = image
            .constants
            .iter_mut()
            .find_map(|constant| match constant {
                ConstantRecipeV1::SelectorPattern { pattern }
                    if matches!(&pattern.base, SelectorBaseV1::Named { name } if name == "collect")
                        && pattern.prefix == [SelectorSlotV1::Positional, SelectorSlotV1::Positional]
                        && pattern.has_gap =>
                {
                    Some(pattern)
                }
                _ => None,
            })
            .expect("partial acquisition pattern");
        pattern.prefix.pop();
    });
    let rejection = load_package_telosc_from_bytes(&corrupted, &universe, &[], &limits)
        .err()
        .expect("widened acquisition pattern must not be admitted");
    assert!(
        format!("{rejection:?}").contains("selector pattern disagrees with checked acquisition"),
        "{rejection:?}"
    );

    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("admit source-free partial Family package");
    let mut vm = universe.new_vm().expect("fresh VM");
    loaded.install_into(&mut vm).expect("execute partial Family without source");
    let module = vm
        .module_registry
        .iter()
        .find(|(id, _)| id.project == telos_modules::ProjectIdentity::Resolved(loaded.project) && id.path.to_string() == "main")
        .map(|(_, record)| record.object)
        .expect("entry module");
    assert_partial_symbolic_family(&mut vm, module);
}

const WHOLE_PACK_FAMILY_RESTRICTION_SOURCE: &str = r#"
from universe.callable.dispatch import Protocol
from universe.callable.family import Family
protocol Broad {
    collect(***items: Any) -> Int
}
protocol Finite {
    collect(***items: ***Pack<Int, String>) -> Int
}
protocol Positional {
    collect(*items: *Pack<*: Int>) -> Int
}
protocol Exact {
    collect(_ first: Int, _ second: String) -> Int
}
class Narrowing {
    Self.restrict<P, Q>(_ family: Family<P>) -> Family<Q::Closed>
        where P |= Protocol, Q |= Protocol, P <: Q::Requirements::Open
    { family.restrict<Q>() }
}
class Collector {
    collect(***items: Any) -> Int { 42 }
}
let collector = Collector()
let broad: Family<Broad> = &collector.collect(...)
let finite = broad.restrict<Finite>()
let genericFinite = Narrowing.restrict<Broad, Finite>(broad)
let positional = broad.restrict<Positional>()
let genericPositional = Narrowing.restrict<Broad, Positional>(broad)
let exact = finite.restrict<Exact>()
let finiteResult: Int = finite(1, "ok")
let genericResult: Int = genericFinite(1, "ok")
let empty: Int = positional()
let many: Int = genericPositional(1, 2, 3)
let exactResult: Int = exact(1, "ok")
"#;

fn assert_whole_pack_restriction(vm: &mut telos_core::vm::VM, module: telos_core::heap::ObjRef) {
    for name in ["finiteResult", "genericResult", "empty", "many", "exactResult"] {
        assert_eq!(module_binding(vm, module, name), Value::int(42), "{name}");
    }
    let broad = module_binding(vm, module, "broad");
    let zero = vm.get_or_intern("call()");
    let one = vm.get_or_intern("call(_)");
    let three = vm.get_or_intern("call(_,_,_)");
    let label = vm.get_or_intern("call(_,_,extra)");
    for name in ["finite", "genericFinite", "exact"] {
        let family = module_binding(vm, module, name);
        assert!(vm.send_dynamic(family, zero, &[]).is_err(), "{name} empty");
        assert!(vm.send_dynamic(family, one, &[Value::int(1)]).is_err(), "{name} short");
        assert!(vm.send_dynamic(family, three, &[Value::int(1); 3]).is_err(), "{name} long");
        assert!(vm.send_dynamic(family, label, &[Value::int(1); 3]).is_err(), "{name} labeled");
    }
    for name in ["positional", "genericPositional"] {
        let family = module_binding(vm, module, name);
        assert_eq!(vm.send_dynamic(family, three, &[Value::int(1); 3]).unwrap(), Value::int(42));
        assert!(vm.send_dynamic(family, label, &[Value::int(1); 3]).is_err(), "{name} labeled");
    }
    assert_eq!(vm.send_dynamic(broad, label, &[Value::int(1); 3]).unwrap(), Value::int(42));
}

#[test]
fn whole_pack_family_restriction_confines_effective_shapes() {
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "wholepackrestriction",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", WHOLE_PACK_FAMILY_RESTRICTION_SOURCE)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("whole-Pack Family restriction compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("whole-Pack Family restriction executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_whole_pack_restriction(&mut vm, module);
}

#[test]
fn source_free_whole_pack_family_restriction_confines_effective_shapes() {
    use crate::modules_package_chain_support::{full_universe, package, remove_package_source, with_edited_executable};
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("temporary project");
    let universe = full_universe(&limits, scratch.path());
    let project = package(
        &scratch.path().join("packages"),
        "wholepackrestrictionartifact",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", WHOLE_PACK_FAMILY_RESTRICTION_SOURCE)],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build whole-Pack Family package");
    remove_package_source(&project);
    let corrupted = with_edited_executable(&artifact.bytes, &limits, |image| {
        let domain = image
            .semantic_pools
            .iter_mut()
            .flat_map(|pool| &mut pool.family_restriction_specs)
            .flat_map(|spec| &mut spec.domains)
            .find(|domain| domain.fixed == "collect(_,_)" && !domain.positional_rest && !domain.labeled_rest)
            .expect("finite Pack scope");
        domain.positional_rest = true;
    });
    let rejection = load_package_telosc_from_bytes(&corrupted, &universe, &[], &limits)
        .err()
        .expect("widened finite Pack scope must be rejected");
    assert!(
        format!("{rejection:?}").contains("portable Family restriction scope disagrees"),
        "{rejection:?}"
    );
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("admit source-free whole-Pack Family package");
    let mut vm = universe.new_vm().expect("fresh VM");
    loaded.install_into(&mut vm).expect("execute whole-Pack Family without source");
    let module = vm
        .module_registry
        .iter()
        .find(|(id, _)| id.project == telos_modules::ProjectIdentity::Resolved(loaded.project) && id.path.to_string() == "main")
        .map(|(_, record)| record.object)
        .expect("entry module");
    assert_whole_pack_restriction(&mut vm, module);
}
