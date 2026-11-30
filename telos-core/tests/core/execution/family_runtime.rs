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
use telos_core::primitive::object::object_method_for;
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
    let source = "class Router {\n  init Self() {}\n  route() -> Int = 0\n  route(_ value: Dynamic) -> Dynamic = value\n}\nlet router = Router()\nlet family = &router.route(_, ...)\nfamily()\n";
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
    let method = object_method_for(&mut vm, &source, &[Value::symbol(label_selector)]).expect("method should exist");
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
    let method = object_method_for(&mut vm, &source, &[Value::symbol(read_selector)]).expect("method should exist");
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
    let method = object_method_for(&mut vm, &source, &[Value::symbol(read_selector)]).expect("method should exist");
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
    let read_method = object_method_for(&mut vm, &source, &[Value::symbol(read_selector)]).expect("read method should exist");
    let bound_read = method_bind(&mut vm, &read_method, &[child]).expect("subclass receiver should bind");
    assert!(block_call(&mut vm, &bound_read, &[]).is_ok(), "subclass field access should succeed");

    let super_selector = vm.get_or_intern("viaSuper");
    let super_method = object_method_for(&mut vm, &source, &[Value::symbol(super_selector)]).expect("super method should exist");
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
