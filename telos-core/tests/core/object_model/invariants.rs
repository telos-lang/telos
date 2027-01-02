//! `verify_invariants()` harness for the object model / metaclass tower.
//!
//! `docs/spec/object-model.md` §6 step 7 calls for a `verify_invariants()`
//! that runs after bootstrap and asserts every rule in §5. That function now
//! lives on [`Universe`] and is called from [`VM::new`], `.expect()`-ed since
//! a malformed kernel cannot run any program correctly. This file exercises
//! it end-to-end via a real [`VM`] (which runs the actual bootstrap in
//! [`Universe::create_core_classes`]) and asserts, via **handle identity** on
//! the live class graph, the full §5 apex table plus the parallel rule
//! ([ADR-0002](../../docs/adr/accepted/0002-metaclass-tower-parallel-rule.md)) and the
//! `Behavior` kernel class ([ADR-0003](../../docs/adr/accepted/0003-introduce-behavior-kernel-class.md)).
//!
//! Since [ADR-0009](../../docs/adr/accepted/0009-handle-arena-heap.md) every class is a
//! [`ClassId`] into the [`VM`]'s [`Heap`], and its metaclass (`class`) and
//! superclass links are plain [`ClassId`] handles. Object identity is
//! therefore a `==` on the `Copy` handle. Links are read through
//! [`Heap::class`].
//!
//! [`VM`]: telos_core::vm::VM
//! [`VM::new`]: telos_core::vm::VM::new
//! [`Universe`]: telos_core::universe::Universe
//! [`Universe::create_core_classes`]: telos_core::universe::Universe
//! [`ClassId`]: telos_core::heap::ClassId
//! [`Heap`]: telos_core::heap::Heap
//! [`Heap::class`]: telos_core::heap::Heap::class

use std::collections::HashSet;
use telos_core::error::{PhError, RuntimeError, VmDriveError};
use telos_core::heap::ClassId;
use telos_core::heap::lookup_method_in_hierarchy;
use telos_core::interner::Symbol;
use telos_core::primitive::block::{block_arity, block_call, block_name};
use telos_core::primitive::boolean::bool_hash;
use telos_core::primitive::class::{behavior_methods, behavior_name};
use telos_core::primitive::method::method_bind;
use telos_core::primitive::number::number_hash;
use telos_core::primitive::object::object_hash;
use telos_core::primitive::option::some_call;
use telos_core::primitive::string::string_hash;
use telos_core::primitive::symbol::symbol_hash;
use telos_core::value::{Value, sentinel_to_option};
use telos_core::vm::{ClassKey, VM};

/// The 40 named audited kernel classes (`CoreClasses` rows), paired with a stable name.
///
/// Used by the R-INV-0.x audit substrate to enumerate every class whose own —
/// or whose metaclass's own — method dictionary can carry a floor binding.
fn core_class_rows(vm: &VM) -> Vec<(&'static str, ClassId)> {
    let c = vm.universe.classes;
    vec![
        ("Any", c.any_class),
        ("Object", c.object_class),
        ("Value", c.value_class),
        ("Data", c.data_class),
        ("SumData", c.sum_data_class),
        ("Behavior", c.behavior_class),
        ("Class", c.class_class),
        ("Metaclass", c.metaclass_class),
        ("Number", c.number_class),
        ("String", c.string_class),
        ("Nil", c.nil_class),
        ("Bool", c.bool_class),
        ("True", c.true_class),
        ("False", c.false_class),
        ("Method", c.method_class),
        ("Function", c.function_class),
        ("Closure", c.closure_class),
        ("BoundMethod", c.bound_method_class),
        ("MethodFamily", c.method_family_class),
        ("BoundMethodFamily", c.bound_method_family_class),
        ("Symbol", c.symbol_class),
        ("SelectorPattern", c.selector_pattern_class),
        ("Module", c.module_class),
        ("System", c.system_class),
        ("Option", c.option_class),
        ("Some", c.some_class),
        ("None", c.none_class),
        ("List", c.list_class),
        ("Array", c.array_class),
        // U-COLLTYPES Phase 1 (ADR-0039): Map/Set join the audited census.
        ("Map", c.map_class),
        ("Set", c.set_class),
        ("MapIter", c.map_iter_class),
        ("SetIter", c.set_iter_class),
        ("MutMap", c.mut_map_class),
        ("MutSet", c.mut_set_class),
        // COLL006.C1.P6 (TDR-0092): include every new mutable hash family.
        ("MutableBag", c.mutable_bag_class),
        ("IndexedDict", c.indexed_dict_class),
        ("OrderedSet", c.ordered_set_class),
        // U-COLLTYPES Phase 2 (ADR-0039): Tuple joins the audited census.
        ("Tuple", c.tuple_class),
        ("Record", c.record_class),
        // U-COLLTYPES Phase 3 (ADR-0039): Range joins the audited census.
        ("Range", c.range_class),
        // U-BYTES (PDR-0011): Bytes joins the audited census at birth — the
        // CB-5 lesson: a class absent from the census is a class the
        // ADR-0019 freeze does not bind.
        ("Bytes", c.bytes_class),
        ("Error", c.error_class),
        ("MessageNotUnderstood", c.message_not_understood_class),
        // `Family` (U16-Open, ADR-0047): the `::` method-reference call
        // router joins the audited census.
        ("Family", c.family_class),
        // `Fiber` (ADR-0030) joins the audited census 2026-07-15 (DEFERRED
        // CB-5). It shipped with 11 primitives but was never listed here, so
        // `install_primitives` bound a whole kernel class that R-INV-0.1 did
        // not audit and the retired `floor-census.md` did not mention: the ADR-0019 freeze
        // did not bind `Fiber`, and adding or dropping a fiber primitive
        // changed the floor with no red test. The census and the test agreed
        // with each other (125 = 125, green), which is exactly why nothing
        // caught it — neither was ever compared against the install site.
        ("Fiber", c.fiber_class),
    ]
}

/// Extracts the `f64` behind a `Number` result (test-local helper).
fn as_number(value: Value) -> f64 {
    if let Some(n) = value.as_int() {
        n as f64
    } else if let Some(n) = value.as_float() {
        n
    } else {
        panic!("expected a number, got {value:?}");
    }
}

/// Sends a nullary selector to `receiver` and returns the result value.
fn send0(vm: &mut VM, receiver: Value, selector: &str) -> Value {
    let sym = vm.get_or_intern(selector);
    vm.send_dynamic(receiver, sym, &[]).unwrap_or_else(|_| panic!("send `{selector}` failed"))
}

/// Sends a unary selector to `receiver` with one argument.
fn send1(vm: &mut VM, receiver: Value, selector: &str, arg: Value) -> Value {
    let sym = vm.get_or_intern(selector);
    vm.send_dynamic(receiver, sym, &[arg]).unwrap_or_else(|_| panic!("send `{selector}` failed"))
}

#[test]
fn surface_nil_is_unreachable_from_user_code() {
    // U6 Invariant 4 (values-and-absence.md §3;
    // [ADR-0007](../../docs/adr/accepted/0007-option-some-none.md) /
    // [ADR-0010](../../docs/adr/accepted/0010-tagged-value-enum.md)): the private
    // `Value::nil()` sentinel has no surface syntax. U6 removes the `nil`
    // keyword, so `nil` is merely an undefined identifier — no user program can
    // name, print, or compare the sentinel; it fails to compile instead.
    let mut vm = VM::new();
    let module = vm.create_module("main", "surface_nil_is_unreachable_from_user_code");
    // Compile + run directly (rather than `interpret_source`, whose diagnostic
    // path renders source spans) so the assertion is on the result, not on
    // reporting. `nil` is an undefined identifier, so the program errors.
    let result = vm
        .compile_closure(module, "print(nil)\n")
        .map_err(|error| format!("{error:?}"))
        .and_then(|closure| vm.run_in_module(module, closure).map_err(|error| format!("{error:?}")));
    assert!(result.is_err(), "surface `nil` must not resolve to any value — it is an undefined identifier");
}

#[test]
fn sentinel_surfaces_to_none_at_read_boundaries() {
    let surfaced = sentinel_to_option(telos_core::value::NIL);
    assert!(surfaced.is_none(), "the sentinel must surface to immediate None");

    let passthrough = sentinel_to_option(Value::int(1));
    assert_eq!(passthrough.as_int(), Some(1), "non-sentinel values must pass through unchanged");
}

#[test]
fn expression_result_absence_surfaces_to_none() {
    // U6 Invariant 4 (values-and-absence.md §3; ADR-0007/ADR-0010): an absent
    // *expression result* — one produced by a surface-reachable primitive whose
    // value flows into an arg or `print` without crossing a `Get*` read boundary
    // — must be the `None` singleton, never the raw `Value::nil()` sentinel. This
    // exercises the reviewer's leak set at the Value level by calling each fixed
    // primitive directly (`run_in_module` discards the top-level result, so it
    // cannot observe the value; the four programs' printed forms are pinned by
    // the `absence` golden corpus). The inliner's `Bytecode::Nil` result site
    // shares its target with these primitives — see those goldens.
    use telos_core::primitive::block::block_call;
    use telos_core::primitive::boolean::{bool_if_false, bool_if_true};
    use telos_core::primitive::class::class_superclass;

    let mut vm = VM::new_native();
    let is_none = |value: Value, label: &str| {
        assert!(!value.is_nil(), "{label} leaked the raw sentinel");
        assert!(value.is_none(), "{label} should yield immediate None");
    };

    let unused_block = Value::int(0);

    // `false.ifTrue { .. }` / `true.ifFalse { .. }` — branch not taken.
    is_none(bool_if_true(&mut vm, &Value::bool(false), &[unused_block]).expect("ifTrue"), "false.ifTrue");
    is_none(bool_if_false(&mut vm, &Value::bool(true), &[unused_block]).expect("ifFalse"), "true.ifFalse");

    // The prelude print expression must return Unit at the surface.
    let mut print_vm = VM::new();
    let print_module = print_vm.create_module("print", "print_returns_unit");
    print_vm
        .interpret_source(print_module, "let probe = || { print(1) }\n")
        .expect("print probe should compile");
    let probe_symbol = print_vm.interner.intern("probe");
    let probe = print_vm.heap.module(print_module).get(probe_symbol).expect("print probe must exist");
    let print_res = block_call(&mut print_vm, &probe, &[]).expect("print probe should run");
    assert!(!print_res.is_nil(), "print leaked the raw sentinel");
    assert!(print_res.is_unit(), "print should yield Unit");

    // `Any.superclass` — the ratified root (class-tower.md) has no superclass.
    let any = Value::obj(vm.universe.classes.any_class);
    is_none(class_superclass(&mut vm, &any, &[]).expect("superclass"), "Any.superclass");

    let module = vm.create_module("blk", "expression_result_absence_surfaces_to_none");
    vm.interpret_source(module, "let blk = || { }\n").expect("define an empty block global");
    let blk_sym = vm.interner.intern("blk");
    let empty_block = vm.heap.module(module).get(blk_sym).expect("the `blk` global must exist");
    is_none(block_call(&mut vm, &empty_block, &[]).expect("empty block call"), "{ }.call()");
}

#[test]
fn tail_let_and_const_blocks_return_unit_not_initializer_value() {
    use telos_core::primitive::block::block_call;

    let mut vm = VM::new_kernel();
    let module = vm.create_module("tail_bindings", "tail_let_and_const_blocks_return_unit_not_initializer_value");
    vm.interpret_source(module, "let let_block = || { let x = 42 }\nlet const_block = || { const x = 42 }\n")
        .expect("tail let/const blocks should compile");

    for name in ["let_block", "const_block"] {
        let symbol = vm.interner.intern(name);
        let block = vm.heap.module(module).get(symbol).expect("block global must exist");
        assert_eq!(block_call(&mut vm, &block, &[]).expect("block call"), Value::unit(), "{name} must return Unit");
    }
}

#[test]
fn inlined_tail_let_produces_unit_for_consumers() {
    use telos_core::primitive::block::block_call;

    let mut vm = VM::new();
    let module = vm.create_module("inline_tail_binding", "inlined_tail_let_produces_unit_for_consumers");
    vm.interpret_source(
        module,
        "let probe = || { (true.ifTrue || { let x = 42 }).match(some: |value| { value }, none: || { 99 }) }\n",
    )
    .expect("inlined tail let should compile");
    let symbol = vm.interner.intern("probe");
    let probe = vm.heap.module(module).get(symbol).expect("probe global must exist");
    assert_eq!(block_call(&mut vm, &probe, &[]).expect("probe call"), Value::unit());
}

#[test]
fn some_construction_never_wraps_the_sentinel() {
    let mut vm = VM::new_native();
    let some_class = Value::obj(vm.universe.classes.some_class);
    let error = some_call(&mut vm, &some_class, &[telos_core::value::NIL]).expect_err("Some must reject the private Nil sentinel");
    assert!(error.to_string().contains("private Nil"), "unexpected error: {error}");
}

#[test]
fn some_can_wrap_none() {
    let mut vm = VM::new_native();
    let none = Value::none();
    let some_class = Value::obj(vm.universe.classes.some_class);
    let result = some_call(&mut vm, &some_class, &[none]);
    assert!(result.is_ok(), "Some(None) must succeed — None is a legal immediate payload");
}

#[test]
fn verify_invariants_holds_after_bootstrap() {
    // VM::new() already calls verify_invariants() and would have panicked;
    // this test asserts it also succeeds when called again directly.
    let vm = VM::new();
    assert!(vm.universe.verify_invariants(&vm.heap).is_ok());
}

#[test]
fn native_rest_primitives_share_the_method_dictionary_and_rest_index() {
    // Callable-runtime follow-up to F.3: a rest Method is one direct class
    // definition represented in two indexes. `methods` owns the structural
    // selector used by reflection / `::`; `rest_methods` is only the
    // base-family fallback accelerator. Native rest gateways must obey the
    // same invariant as bytecode rest methods.
    let mut vm = VM::new_native();
    let c = vm.universe.classes;
    let rows = [
        (c.any_class, "perform(_,***)", "perform"),
        (c.method_class, "invokeOn(_,***)", "invokeOn"),
        (c.function_class, "call(***)", "call"),
    ];

    for (class, selector_text, base_text) in rows {
        let selector = vm.get_or_intern(selector_text);
        let base = vm.get_or_intern(base_text);
        let exact = vm
            .heap
            .class(class)
            .methods
            .get(&selector)
            .copied()
            .unwrap_or_else(|| panic!("{selector_text} is missing from ClassObject.methods"));

        assert_eq!(
            vm.heap.class(class).get_rest_method(base),
            Some(exact),
            "{selector_text} must name the same Method in methods and rest_methods"
        );
        assert!(
            vm.heap
                .class(class)
                .base_names
                .get(&base)
                .is_some_and(|selectors| selectors.contains(&selector)),
            "{selector_text} must participate in the finalized base-name family index"
        );
    }
}

#[test]
fn sealed_hierarchy_rejects_runtime_reparent_and_keeps_invariants() {
    // U13 / DEC-U13a=A ([ADR-0026](../../docs/adr/accepted/0026-class-hierarchy-mutability.md),
    // [ADR-0041](../../docs/adr/accepted/0041-hierarchy-stability-policy.md)): a class's
    // `superclass` is sealed at creation. The Universe no longer declares a
    // `superclass=(_)` member at all, so a reparent attempt is an ordinary
    // failed send that never mutates the class graph; `ClassId`-keyed dispatch
    // and the ADR-0011 fixed instance slot layout stay provably stable. This
    // asserts the attempt fails cleanly (never a panic), that it leaves
    // `Dog.superclass` untouched, and that `verify_invariants()` is still
    // green *after* the rejected mutation.

    let mut vm = VM::new();
    let module = vm.create_module("main", "test");
    let object_class = vm.universe.classes.object_class;
    let animal = vm.create_class(module, "Animal", Some(object_class));
    let dog = vm.create_class(module, "Dog", Some(animal));
    let cat = vm.create_class(module, "Cat", Some(object_class));

    let dog_value = Value::obj(dog);
    let set_superclass = vm.get_or_intern("superclass=(_)");
    let result = vm.send_dynamic(dog_value, set_superclass, &[Value::obj(cat)]);
    assert!(result.is_err(), "a runtime reparent attempt must fail, got {result:?}");

    assert_eq!(
        vm.heap.class(dog).superclass,
        Some(animal),
        "a rejected superclass= must not mutate the class graph — Dog.superclass should stay Animal"
    );

    assert!(
        vm.universe.verify_invariants(&vm.heap).is_ok(),
        "verify_invariants() must still pass after a rejected reparent attempt"
    );
}

#[test]
fn metaclass_superclass_parallels_instance_superclass() {
    // object-model.md §5 rule 4 / ADR-0002: (X class).superclass ==
    // (X.superclass) class.
    let vm = VM::new();
    let number_class = vm.universe.classes.number_class;
    let value_class = vm.universe.classes.value_class;

    let number_meta = vm.heap.class(number_class).class;
    let value_meta = vm.heap.class(value_class).class;
    let number_meta_super = vm.heap.class(number_meta).superclass.expect("Number.class should have a superclass");

    assert_eq!(
        number_meta_super, value_meta,
        "Number.class.superclass should be Value.class (Number is a kernel Value)"
    );
}

#[test]
fn user_subclass_metaclass_parallels_superclass() {
    // U-INH §3.3 / ADR-0002 rule 4 — the user-class analogue of
    // `metaclass_superclass_parallels_instance_superclass`. A class created
    // with an explicit superclass has BOTH `B.superclass == A` AND
    // `B.class.superclass == A.class`; the second link is what makes `static`
    // and `construct` members inherit across `extends`. `create_class` is the
    // single site that maintains rule 4 (DEC-INH-E), so both a surface
    // `class B is A` and a reflective creation stay parallel.
    let mut vm = VM::new();
    let module = vm.create_module("main", "test");
    let object_class = vm.universe.classes.object_class;
    let animal = vm.create_class(module, "Animal", Some(object_class));
    let dog = vm.create_class(module, "Dog", Some(animal));

    assert_eq!(vm.heap.class(dog).superclass, Some(animal), "Dog.superclass should be Animal");

    let dog_meta = vm.heap.class(dog).class;
    let animal_meta = vm.heap.class(animal).class;
    let dog_meta_super = vm.heap.class(dog_meta).superclass.expect("Dog.class should have a superclass");
    assert_eq!(dog_meta_super, animal_meta, "Dog.class.superclass should be Animal.class");
}

#[test]
fn behavior_class_exists_in_tower() {
    // object-model.md §5 diagram / ADR-0003: Behavior is the shared abstract
    // superclass of Class and Metaclass, itself a subclass of Object.
    let vm = VM::new();
    let behavior_class = vm.universe.classes.behavior_class;
    let object_class = vm.universe.classes.object_class;
    let class_class = vm.universe.classes.class_class;
    let metaclass_class = vm.universe.classes.metaclass_class;

    assert_eq!(
        vm.heap.class(behavior_class).superclass,
        Some(object_class),
        "Behavior.superclass should be Object"
    );
    assert_eq!(
        vm.heap.class(class_class).superclass,
        Some(behavior_class),
        "Class.superclass should be Behavior"
    );
    assert_eq!(
        vm.heap.class(metaclass_class).superclass,
        Some(behavior_class),
        "Metaclass.superclass should be Behavior"
    );
}

#[test]
fn metaclass_responds_to_superclass_via_behavior() {
    // Behavior inheritance: `superclass` is installed once on Behavior
    // (universe.rs::install_primitives) and both Class and Metaclass inherit
    // it through the superclass chain, rather than each metaclass
    // special-casing its own accessor.
    use telos_core::heap::lookup_method_in_hierarchy;
    use telos_core::method::{SignatureKind, make_signature};

    let mut vm = VM::new();
    let behavior_class = vm.universe.classes.behavior_class;
    let class_class = vm.universe.classes.class_class;
    let metaclass_class = vm.universe.classes.metaclass_class;

    let getter_sym = vm.get_or_intern(&make_signature("superclass", SignatureKind::Getter));

    assert!(
        vm.heap.class(behavior_class).get_method(getter_sym).is_some(),
        "Behavior should define superclass directly"
    );
    assert!(
        vm.heap.class(class_class).get_method(getter_sym).is_none(),
        "Class should not redefine superclass directly"
    );
    assert!(
        vm.heap.class(metaclass_class).get_method(getter_sym).is_none(),
        "Metaclass should not redefine superclass directly"
    );
    assert!(
        lookup_method_in_hierarchy(&vm.heap, class_class, getter_sym).is_some(),
        "Class should inherit superclass from Behavior"
    );
    assert!(
        lookup_method_in_hierarchy(&vm.heap, metaclass_class, getter_sym).is_some(),
        "Metaclass should inherit superclass from Behavior"
    );
}

#[test]
fn metaclass_is_instance_of_metaclass_class_closing_the_loop() {
    // object-model.md §5 apex table: Metaclass.class == Metaclass class, and
    // (Metaclass class).class == Metaclass — the loop closes through a
    // distinct row rather than Metaclass folding into itself (F6).
    let vm = VM::new();
    let metaclass = vm.universe.classes.metaclass_class;
    let metaclass_meta = vm.heap.class(metaclass).class;

    assert_ne!(
        metaclass_meta, metaclass,
        "Metaclass.class should be a distinct 'Metaclass class' row, not itself"
    );
    assert_eq!(
        vm.heap.class(metaclass_meta).class,
        metaclass,
        "Metaclass.class.class should be Metaclass (closed loop)"
    );
}

#[test]
fn class_is_instance_of_class_class_not_metaclass_directly() {
    // object-model.md §5 apex table: Class.class == Class class (a distinct
    // row), and (Class class).class == Metaclass — not Class.class ==
    // Metaclass directly (F6: the apex must not be 3-way collapsed).
    let vm = VM::new();
    let class_class = vm.universe.classes.class_class;
    let metaclass_class = vm.universe.classes.metaclass_class;
    let class_meta = vm.heap.class(class_class).class;

    assert_ne!(class_meta, metaclass_class, "Class.class should be 'Class class', not Metaclass directly");
    assert_eq!(vm.heap.class(class_meta).class, metaclass_class, "Class.class.class should be Metaclass");
}

#[test]
fn object_class_class_is_metaclass() {
    // object-model.md §5 sanity check: "Object.class.class == Metaclass".
    let vm = VM::new();
    let object_class = vm.universe.classes.object_class;
    let metaclass = vm.universe.classes.metaclass_class;
    let object_metaclass = vm.heap.class(object_class).class;
    assert_eq!(vm.heap.class(object_metaclass).class, metaclass, "Object.class.class should be Metaclass");
}

#[test]
fn any_has_no_superclass_and_b2_root_topology() {
    let vm = VM::new();
    let any_class = vm.universe.classes.any_class;
    let object_class = vm.universe.classes.object_class;
    let value_class = vm.universe.classes.value_class;
    let data_class = vm.universe.classes.data_class;
    let sum_data_class = vm.universe.classes.sum_data_class;
    let class_class = vm.universe.classes.class_class;

    assert!(vm.heap.class(any_class).superclass.is_none(), "Any.superclass should be None");
    assert_eq!(vm.heap.class(object_class).superclass, Some(any_class), "Object.superclass should be Any");
    assert_eq!(vm.heap.class(value_class).superclass, Some(any_class), "Value.superclass should be Any");
    assert_eq!(vm.heap.class(data_class).superclass, Some(value_class), "Data.superclass should be Value");
    assert_eq!(vm.heap.class(sum_data_class).superclass, Some(data_class), "SumData.superclass should be Data");

    let any_meta = vm.heap.class(any_class).class;
    let object_meta = vm.heap.class(object_class).class;
    let value_meta = vm.heap.class(value_class).class;
    let data_meta = vm.heap.class(data_class).class;
    let sum_data_meta = vm.heap.class(sum_data_class).class;

    // Root exception: Any.class.superclass == Class
    assert_eq!(vm.heap.class(any_meta).superclass, Some(class_class), "Any.class.superclass should be Class");
    // Parallel rule
    assert_eq!(
        vm.heap.class(object_meta).superclass,
        Some(any_meta),
        "Object.class.superclass should be Any.class"
    );
    assert_eq!(
        vm.heap.class(value_meta).superclass,
        Some(any_meta),
        "Value.class.superclass should be Any.class"
    );
    assert_eq!(
        vm.heap.class(data_meta).superclass,
        Some(value_meta),
        "Data.class.superclass should be Value.class"
    );
    assert_eq!(
        vm.heap.class(sum_data_meta).superclass,
        Some(data_meta),
        "SumData.class.superclass should be Data.class"
    );

    // Stratum checks
    assert_eq!(vm.heap.class(any_class).stratum, telos_core::heap::InstanceStratum::Universal);
    assert_eq!(vm.heap.class(object_class).stratum, telos_core::heap::InstanceStratum::Object);
    assert_eq!(vm.heap.class(value_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(data_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(sum_data_class).stratum, telos_core::heap::InstanceStratum::Value);
}

#[test]
fn core_classes_have_correct_metaclass_and_superclass() {
    // Every direct-`Object` subclass created via `make_core_class` (Number,
    // String, Nil, Bool, Symbol, Module, System):
    //   - X.class.class == Metaclass (every metaclass is instance-of Metaclass)
    //   - X.superclass == Object
    //   - X.class.superclass == Object.class (the parallel rule)
    // `Method` is deliberately excluded: it remains a reified dispatch object
    // directly under `Object`; its shape is asserted by the dedicated Method
    // reflection invariant and the general parallel-rule check.
    let vm = VM::new();
    let metaclass = vm.universe.classes.metaclass_class;
    let object_class = vm.universe.classes.object_class;
    let object_meta = vm.heap.class(object_class).class;
    let value_class = vm.universe.classes.value_class;
    let value_meta = vm.heap.class(value_class).class;

    let core_values = [
        ("Number", vm.universe.classes.number_class),
        ("String", vm.universe.classes.string_class),
        ("Nil", vm.universe.classes.nil_class),
        ("Symbol", vm.universe.classes.symbol_class),
        ("Char", vm.universe.classes.char_class),
    ];

    for (name, class) in core_values {
        let class_meta = vm.heap.class(class).class;
        assert_eq!(vm.heap.class(class_meta).class, metaclass, "{name}.class.class should be Metaclass");
        let sup = vm.heap.class(class).superclass.unwrap_or_else(|| panic!("{name}.superclass should be set"));
        assert_eq!(sup, value_class, "{name}.superclass should be Value");
        let meta_sup = vm
            .heap
            .class(class_meta)
            .superclass
            .unwrap_or_else(|| panic!("{name}.class.superclass should be set"));
        assert_eq!(meta_sup, value_meta, "{name}.class.superclass should be Value.class (parallel rule)");
    }

    let core_objects = [("Module", vm.universe.classes.module_class), ("System", vm.universe.classes.system_class)];

    for (name, class) in core_objects {
        let class_meta = vm.heap.class(class).class;
        assert_eq!(vm.heap.class(class_meta).class, metaclass, "{name}.class.class should be Metaclass");
        let sup = vm.heap.class(class).superclass.unwrap_or_else(|| panic!("{name}.superclass should be set"));
        assert_eq!(sup, object_class, "{name}.superclass should be Object");
        let meta_sup = vm
            .heap
            .class(class_meta)
            .superclass
            .unwrap_or_else(|| panic!("{name}.class.superclass should be set"));
        assert_eq!(meta_sup, object_meta, "{name}.class.superclass should be Object.class (parallel rule)");
    }
}

#[test]
fn user_class_metaclass_superclass_parallels_instance_superclass() {
    // object-model.md §5 rule 4 / ADR-0002, exercised on a user-defined class
    // rather than a core class: (SomeUserClass.class).superclass ==
    // (SomeUserClass.superclass).class. Runs real source through the
    // compiler/VM (rather than constructing the class via the Rust API) so
    // this proves the parallel rule holds for classes built by `class { }`
    // syntax, not just `make_core_class`.
    let mut vm = VM::new();
    let module = vm.create_module("main", "user_class_metaclass_superclass_parallels_instance_superclass");
    vm.interpret_source(module, "class SomeUserClass {\n}\n")
        .expect("class declaration should run without error");

    let name = vm.get_or_intern("SomeUserClass");
    let user_class = *vm
        .classes
        .get(&ClassKey { module, name })
        .expect("SomeUserClass should be registered as a named class");
    let object_class = vm.universe.classes.object_class;

    let user_meta = vm.heap.class(user_class).class;
    let user_super = vm.heap.class(user_class).superclass.expect("SomeUserClass.superclass should be set");
    assert_eq!(user_super, object_class, "SomeUserClass.superclass should default to Object");

    let user_super_meta = vm.heap.class(user_super).class;
    let user_meta_super = vm.heap.class(user_meta).superclass.expect("SomeUserClass.class.superclass should be set");

    assert_eq!(
        user_meta_super, user_super_meta,
        "SomeUserClass.class.superclass should equal SomeUserClass.superclass.class (parallel rule)"
    );
}

#[test]
fn walking_metaclass_superclass_chain_terminates() {
    // object-model.md §5 sanity check: walking any metaclass's superclass
    // chain terminates (does not loop forever / dangle). Bounded walk guards
    // against an infinite loop turning into a hang instead of a failure.
    let vm = VM::new();
    let number_class = vm.universe.classes.number_class;
    let mut current = vm.heap.class(number_class).class;
    let mut steps = 0;
    loop {
        let next = vm.heap.class(current).superclass;
        steps += 1;
        assert!(steps < 64, "metaclass superclass chain did not terminate within 64 steps");
        match next {
            Some(n) => current = n,
            None => break,
        }
    }
}

#[test]
fn subclass_field_offset_stability() {
    // Base and Subclass share one resolved-world compile so both constructor
    // products exist; `Subclass is Base` is declared directly (U-CLASSCLOSE:
    // classes are closed, and `Bytecode::Class`'s own `create_class` call
    // wires the field layout).
    let source = "
        base class Base {
            mut _name
            mut _other
            init Self() {
                _name = \"Base\"
                _other = 42
            }
        }
        class Subclass is Base {
            mut _name
            init Self() {
                super()
                _name = \"Subclass\"
            }
        }
    ";
    let (mut vm, module) = crate::vm_support::run_inline(source).expect("Base and Subclass should compile and run");

    let name_sym = vm.get_or_intern("_name");
    let other_sym = vm.get_or_intern("_other");
    let base_sym = vm.get_or_intern("Base");
    let sub_sym = vm.get_or_intern("Subclass");

    let base_cls = *vm.classes.get(&ClassKey { module, name: base_sym }).unwrap();
    let sub_cls = *vm.classes.get(&ClassKey { module, name: sub_sym }).unwrap();

    let base_layout = vm.heap.class(base_cls);
    let sub_layout = vm.heap.class(sub_cls);

    assert_eq!(base_layout.field_slots.get(&name_sym).copied(), Some(0));
    assert_eq!(base_layout.field_slots.get(&other_sym).copied(), Some(1));
    assert_eq!(base_layout.field_count, 2);

    assert_eq!(sub_layout.field_slots.get(&name_sym).copied(), Some(2));
    assert_eq!(sub_layout.field_count, 3);
}

#[test]
fn subclass_static_field_offset_stability() {
    let mut vm = VM::new();
    let module = vm.create_module("main", "subclass_static_field_offset_stability");

    // 1. Compile and define Base
    let base_code = "
        base class Base {
            Self._count = 10
        }
    ";
    vm.interpret_source(module, base_code).expect("Base definition should succeed");

    // 2. Compile and run Subclass, declaring `extends Base` directly rather
    // than pre-registering a class object via `create_class` (U-CLASSCLOSE:
    // classes are closed, so there is no "reopen keeps the Rust stub's
    // established superclass" path outside the core module — see decision
    // 0065 ruling 4 — and `create_class` itself already wires field layout
    // from `vm.field_layouts` once it exists, so no manual copy is needed
    // either; `Bytecode::Class`'s own `create_class` call does it).
    let sub_code = "
        class Subclass is Base {
            Self._count = 20
        }
    ";
    let closure = vm.compile_closure(module, sub_code).expect("Subclass compilation should succeed");
    vm.run_in_module(module, closure).expect("Subclass execution should succeed");

    let count_sym = vm.get_or_intern("_count");
    let base_sym = vm.get_or_intern("Base");
    let sub_sym = vm.get_or_intern("Subclass");

    let base_cls = *vm.classes.get(&ClassKey { module, name: base_sym }).unwrap();
    let sub_cls = *vm.classes.get(&ClassKey { module, name: sub_sym }).unwrap();

    let base_meta = vm.heap.class(base_cls).class;
    let sub_meta = vm.heap.class(sub_cls).class;

    let base_meta_layout = vm.heap.class(base_meta);
    let sub_meta_layout = vm.heap.class(sub_meta);

    assert_eq!(base_meta_layout.field_slots.get(&count_sym).copied(), Some(0));
    assert_eq!(base_meta_layout.field_count, 1);

    assert_eq!(sub_meta_layout.field_slots.get(&count_sym).copied(), Some(1));
    assert_eq!(sub_meta_layout.field_count, 2);
}

#[test]
fn resource_bootstrap_keeps_hidden_slot_without_source_field() {
    let vm = VM::new();
    let resource = vm.heap.class(vm.universe.classes.resource_class);
    assert_eq!(resource.field_count, 1);
    assert!(resource.field_slots.is_empty(), "resource handle slot must not be source-addressable");
}

// ---------------------------------------------------------------------------
// R-INV-0.x — the audit substrate (U-CORE-1 spec §5.1). These are the shared
// invariants every later U-CORE unit extends: the census set/count audit
// (0.1), plus the corpus half of the parallel-rule / absence / fixed-slot
// checks whose boot half rides `Universe::verify_invariants` (0.2/0.3/0.4).
// ---------------------------------------------------------------------------

#[test]
fn floor_census_matches_installed_bindings() {
    // R-INV-0.1 — reconstruct installed `(class, selector)` bindings from a
    // live `VM::new()` and assert they equal this deliberately partial
    // explicit audit. The historical `docs/spec/current/core/floor-census.md`
    // path is retired; the generated native-surface catalog is the
    // machine-readable descriptor inventory. This audit remains useful for
    // its enumerated classes but is not a global native-floor census. Its
    // pre-P6 assertion was 239. The historical amendment progression below
    // starts at count = 88 after ADR-0023's +7,
    // ADR-0028's +5, U-CORE-4's +1, and U-CORE-6's own +2). Turns silent
    // floor drift — an accidental extra primitive, or a dropped one — into a
    // red test. The baseline is 73; the first +7 (marked NEW below) is the
    // ADR-0023 kernel-reflection amendment (`hash` ×5 + `Behavior#name` +
    // `Behavior#methods`); the second +5 (marked NEW_METHOD_REFLECTION) is
    // ADR-0028's `Method` reflection surface (U-CORE-3):
    // `Object#methodFor(_)`, `Method#invokeOn(_,***)`, `Method#bind(_)`,
    // `Method#selector`, `Method#holder`; the third +1 (marked
    // NEW_VALUE_TOSTRING) is U-CORE-4's amendment (`Number#toString`); the
    // fourth +2 (marked NEW_ERROR) is U-CORE-6's amendment (ADR-0037):
    // `Error#message`, `Error#raise`.
    // U-COLLTYPES Phase 1 (ADR-0039): Map (8: new/size_/get_/put_/
    // has_/remove_/keyAt_/valueAt_) + Set (6: new/size_/add_/
    // has_/remove_/at_) = +14 (88 -> 102).
    // U-COLLTYPES Phase 2 (ADR-0039): Tuple (3: fromList/size_/at_) = +3
    // (102 -> 105). No mutation primitive — immutability is structural.
    // U-COLLTYPES Phase 3 (ADR-0039): Range originally contributed four
    // bindings. C.2 superseded that construction surface with direct
    // `BuildRange` bytecode and three raw observers.
    // U-ERR (ADR-0038, this unit's own amendment): `Block#on(_,_)` +
    // `Block#ensure(_)` = +2 (109 -> 111) — the catch protocol `try`/`on`/
    // `catch`/`ensure` (ADR-0031) desugar to. The WHOLE remaining error
    // surface — `throw`, the `try` statement, `Result`/`Ok`/`Err`, `attempt` —
    // is `.telos`/parser sugar over these two plus the pre-existing `Error#raise`
    // (U-CORE-6/ADR-0037), so this is the floor's final word on error
    // handling.
    // U15 (ADR-0045, this unit's own amendment): `Module#doesNotUnderstand(_)`
    // = +1 (111 -> 112) — member access (`math.pi`, `math.distance(1, 2)`) as
    // an ordinary send over the module's own globals table; the only way to
    // reach it from a message send (floor-census.md §2.12).
    // U16-Open's former Family dNU router (ADR-0047) is superseded by the
    // shared shape-aware Function gateway. Family's six reflective protocol
    // bindings remain native; its call activation rebuilds the target selector
    // directly.
    // U-SCHED (floor-census.md amendment, ADR-0030 §Consequences): the
    // native ready-queue scheduler seam admits `System::schedule(_)`; raw
    // dequeue and scheduler resume are internal runtime bindings.
    // U-ANNOT-CONTRACTS (ADR-0052 Fix 1, this unit's own amendment): the
    // `@invariant` re-entrancy guard admits **+2** bindings (115 -> 117):
    // `Object::__invariantEnter()` and `Object::__invariantExit()`, both
    // `primitive/object.rs` — the native pair the woven prologue/epilogue
    // call, never `.telos`-authored.
    // M-ATTR-ROOT (attribute-classes.md, this unit's own amendment): the
    // attribute-retention mechanism admits **+3** bindings (117 -> 120):
    // `Object#__attach(_)`, `Object#__attributes`, `Object#__freezeAttributes()`,
    // all `primitive/attribute.rs` — the native pair (triple) the compiler's
    // `@Name(args)` desugar (`compiler::attributes`/`compiler::lib::class_decl`)
    // calls, never `.telos`-authored.
    // U-GC Step 3: System.gc = +1 (120 -> 121)
    // U-STRING (ADR-0049 amendment): raw byte-level string accessors +
    // raw stdout write = +4 (121 -> 125):
    // `String#byteCount_`, `String#byteAt_(_)`, `String#slice_(_,_)`,
    // `System.write_(_)` — all `primitive/string.rs`/`primitive/system.rs`.
    // `Fiber` (ADR-0030) — admitted to the census 2026-07-15 (DEFERRED CB-5).
    // The first 11 were NOT a floor amendment: they had been installed since the
    // fiber work landed. What changed is that they became *audited*. Before
    // this, `Fiber` was absent from `core_class_rows` and from the retired
    // `floor-census.md` entirely, so the ADR-0019 freeze did not bind it
    // (125 -> 136): `Fiber.new(_)`, `#call()`/`#call(_)`, `#try()`/`#try(_)`,
    // `Fiber.yield()`/`Fiber.yield(_)`, `Fiber.current`, `Fiber.abort(_)`,
    // `#isDone`, `#error` — all `primitive/fiber.rs`, bound at
    // `universe/primitives.rs`. `call`/`try`/`yield` are each shared across two
    // arities.
    //
    // The 12th, `#isRoot`, **is** a floor amendment (136 -> 137, 9 distinct
    // native fns): the predicate form of `Fiber::yield`'s root refusal, added
    // 2026-07-19 to fix E004. `Future#await` had no way to ask whether it was
    // allowed to suspend, so it attempted a yield and inspected the failure —
    // but the `{ … }.attempt()` wrapper it used to catch that failure is itself
    // two native re-entrant frames, so the probe tripped the restricted-yield
    // guard it was probing for and `await` could never suspend any fiber.
    // Justified against the ADR-0019 freeze on the ground that attempt-and-
    // inspect is unfixable in `.telos` when the attempt changes the answer: no
    // arrangement of library code can observe root-ness without a predicate.
    // U-BYTES (PDR-0011 ruling 3, this unit's own amendment): the kernel
    // octet buffer admits **+10** bindings (137 -> 147): `Bytes.new(_)`,
    // `Bytes.fromString_(_)`, `size_`, `at_(_)`, `set_(_,_)`, `fill_(_)`,
    // `slice_(_,_)`, `copyInto_(_,_)`, `utf8_`, `equalsConstantTime_(_)` —
    // all `primitive/bytes.rs`, under the container bulk-op posture (bulk
    // no-user-code ops native; block-taking selectors stay `.telos` so
    // `Fiber#yield` works mid-iteration, bytes.md §3.1).
    // PDR-0013 ruling 4 (ships with U-BYTES, censused to its own record):
    // `utf8Lossy_` (147 -> 148) — total lossy decode for `Path#toString`;
    // display-only, never round-tripped into data.
    // Spec A product foundations replace the public Tuple.fromList(_) floor
    // entry with internal __fromList(_), add four lane observers, and admit
    // three immutable Record observers: +7 (151 -> 158).
    // C.2 retires `Range class#new(_,_,_)`; C.3 admits two underivable
    // operations: Tuple#slice_ reconstructs a label-preserving immutable
    // product, and List#replaceSlice_ mutates a variable-length span while
    // preserving receiver identity. Combined delta: +1 (158 -> 159).
    // Spec 03.5 admits Method implementation provenance reflection: `isNative`,
    // `isIntrinsic`, and `implementationKind` (+3, 216 -> 219).

    let mut vm = VM::new();
    let c = vm.universe.classes;

    // `(class, is_static, human-canonical selector)`. `is_static` bindings are
    // installed on the class's metaclass. Selectors are the interned `_:` form
    // (floor-census §1.2).
    let bindings: Vec<(ClassId, bool, &str)> = vec![
        // §2.0 Any
        (c.any_class, false, "send(_,***)"),
        (c.any_class, false, "send(message)"),
        (c.any_class, false, "class"),
        (c.any_class, false, "toString"),
        (c.any_class, false, "==(_)"),
        (c.any_class, false, "!=(_)"),
        (c.any_class, false, "respondsTo(_)"),
        (c.any_class, false, "doesNotUnderstand(_)"),
        (c.any_class, false, "methodFor(_)"),
        (c.any_class, false, "matches(_)"),
        (c.any_class, false, "understands(_)"),
        // §2.1 Object
        (c.object_class, false, "attachDataComponentAttribute(_,_)"),
        (c.object_class, false, "attachStorageMemberAttribute(_,_)"),
        (c.object_class, false, "name"),
        (c.object_class, false, "hash"),               // NEW (ADR-0023)
        (c.object_class, false, "invariantEnter()"),   // NEW_INVARIANT_GUARD (ADR-0052)
        (c.object_class, false, "invariantExit()"),    // NEW_INVARIANT_GUARD (ADR-0052)
        (c.object_class, false, "attachAttribute(_)"), // NEW_ATTR_ROOT (M-ATTR-ROOT)
        (c.object_class, false, "rawAttributes"),      // NEW_ATTR_ROOT (M-ATTR-ROOT)
        (c.object_class, false, "freezeAttributes()"), // NEW_ATTR_ROOT (M-ATTR-ROOT)
        // §2.2 Behavior
        (c.behavior_class, false, "acquire(_)"),
        (c.behavior_class, false, "acquire(_,for)"),
        (c.behavior_class, false, "declarationMetadata"),
        (c.behavior_class, false, "effectiveMethods"),
        (c.behavior_class, false, "frozenFamily(_)"),
        (c.behavior_class, false, "superclass"),
        (c.behavior_class, false, "name"),    // NEW (ADR-0023)
        (c.behavior_class, false, "methods"), // NEW (ADR-0023)
        (c.behavior_class, false, ">>(_)"),   // selector-pattern reflection
        (c.behavior_class, false, "kind"),
        (c.behavior_class, false, "remainingParameterCount"),
        (c.behavior_class, false, "remainingParameterAt(_)"),
        (c.behavior_class, false, "remainingParameters"),
        (c.behavior_class, false, "freeParameterCount"),
        (c.behavior_class, false, "freeParameterAt(_)"),
        (c.behavior_class, false, "freeParameters"),
        (c.behavior_class, false, "genericSignature"),
        (c.behavior_class, false, "display"),
        (c.behavior_class, false, "equivalentTo(_)"),
        (c.behavior_class, false, "subtypeOf(_)"),
        // §2.3 Class
        (c.class_class, false, "allocate()"),
        // §2.4 Number
        (c.number_class, false, "<=>(_)"),
        (c.number_class, false, "<(_)"),
        (c.number_class, false, "<=(_)"),
        (c.number_class, false, ">(_)"),
        (c.number_class, false, ">=(_)"),
        (c.number_class, false, "+"),        // unary plus (identity)
        (c.number_class, false, "-"),        // unary minus (negation)
        (c.number_class, false, "hash"),     // NEW (ADR-0023)
        (c.number_class, false, "toString"), // NEW_VALUE_TOSTRING (U-CORE-4)
        // §2.5 String
        (c.string_class, false, "+(_)"),
        (c.string_class, false, "hash"), // NEW (ADR-0023)
        (c.string_class, true, "call()"),
        (c.string_class, true, "call(_)"),
        // U-STRING raw byte accessors (ADR-0049 amendment)
        (c.string_class, false, "rawByteCount"),  // NEW (ADR-0049)
        (c.string_class, false, "rawByteAt(_)"),  // NEW (ADR-0049)
        (c.string_class, false, "rawSlice(_,_)"), // NEW (ADR-0049)
        // Census amendment without an ADR record (owner to ratify): raw string
        // observers and case/char helpers installed on String.
        (c.string_class, true, "rawJoin(_)"),
        (c.string_class, false, "rawEquals(_)"),
        (c.string_class, false, "==(_)"),
        (c.string_class, false, "byte(at)"),
        (c.string_class, false, "byteCount"),
        (c.string_class, false, "byteSlice(_,_)"),
        (c.string_class, false, "size"),
        (c.string_class, false, "toString"),
        (c.string_class, false, "rawFindSlice(_,_,_)"),
        (c.string_class, false, "rawRFindSlice(_,_,_)"),
        (c.string_class, false, "decodeCharAt(_)"),
        (c.string_class, false, "isCharBoundary(_)"),
        (c.string_class, false, "lowercase()"),
        (c.string_class, false, "uppercase()"),
        // §2.6 Bool
        (c.bool_class, true, "call()"),
        (c.bool_class, true, "call(_)"),
        (c.bool_class, false, "and(_)"),
        (c.bool_class, false, "or(_)"),
        (c.bool_class, false, "not"),
        (c.bool_class, false, "ifTrue(_)"),
        (c.bool_class, false, "ifFalse(_)"),
        (c.bool_class, false, "ifTrue(_,ifFalse)"),
        (c.bool_class, false, "hash"), // NEW (ADR-0023)
        // §2.7 Symbol
        (c.symbol_class, false, "toString"),
        (c.symbol_class, false, "hash"), // NEW (ADR-0023)
        (c.symbol_class, false, "isSelector"),
        (c.symbol_class, false, "isSelectorPattern"),
        (c.symbol_class, true, "call(_)"),
        // §2.7.2 SelectorPattern
        (c.selector_pattern_class, true, "call(_)"),
        (c.selector_pattern_class, true, "from(_)"),
        (c.selector_pattern_class, false, "base"),
        (c.selector_pattern_class, false, "matches(_)"),
        (c.selector_pattern_class, false, "toString"),
        (c.selector_pattern_class, false, "==(_)"),
        (c.selector_pattern_class, false, "hash"),
        // §2.8 Absence
        (c.some_class, true, "call(_)"),
        (c.option_class, false, "isNone"),
        (c.option_class, false, "isSome"),
        (c.option_class, false, "match(some,none)"),
        // §2.9 Method
        (c.method_class, false, "attributes()"),
        (c.method_class, false, "declarationRoute"),
        (c.method_class, false, "descriptor"),
        (c.method_class, false, "isConst"),
        (c.method_class, false, "isFinal"),
        (c.method_class, false, "kind"),
        (c.method_class, false, "signature"),
        (c.method_class, true, "call(_)"),
        (c.method_class, false, "arity"),
        (c.method_class, false, "name"),
        (c.method_class, false, "invokeOn(_,***)"),    // callable rest gateway
        (c.method_class, false, "bind(_)"),            // NEW (ADR-0028)
        (c.method_class, false, "holder"),             // NEW (ADR-0028)
        (c.method_class, false, "isNative"),           // Spec 03.5 provenance
        (c.method_class, false, "isIntrinsic"),        // Spec 03.5 provenance
        (c.method_class, false, "implementationKind"), // Spec 03.5 provenance
        (c.method_class, false, "rawAttributes"),      // M-ATTR-ROOT source anchor
        // §2.9 MethodFamily
        (c.method_family_class, false, "selectors"),
        (c.method_family_class, false, "size"),
        (c.method_family_class, false, "methodFor(_)"),
        (c.method_family_class, false, "bind(_)"),
        // §2.10 Family
        (c.family_class, false, "restrict()"),
        (c.family_class, false, "spec"),
        (c.family_class, false, "selector"),
        (c.family_class, false, "pattern"),
        (c.family_class, false, "isExact"),
        (c.family_class, false, "get()"),
        (c.family_class, false, "set(_)"),
        (c.family_class, false, "value"),
        (c.family_class, false, "value=(_)"),
        (c.family_class, false, "get(_)"),
        (c.family_class, false, "set(_,_)"),
        // §2.10 Function
        (c.function_class, false, "call(with)"),
        (c.function_class, false, "arity"),
        (c.function_class, false, "name"),
        (c.function_class, false, "call(***)"),
        // §2.10 Closure
        (c.closure_class, false, "arity"),
        (c.closure_class, false, "name"),
        (c.closure_class, false, "whileTrue(_)"),
        // U-ERR error-handling catch protocol (ADR-0038) — NEW_ON_ENSURE
        (c.closure_class, false, "on(_,_)"),
        (c.closure_class, false, "ensure(_)"),
        // §2.11 System
        (c.system_class, true, "args"),
        (c.system_class, true, "argsBytes"),
        (c.system_class, true, "cancelTimer(_)"),
        (c.system_class, true, "deliverEvent()"),
        (c.system_class, true, "env(_)"),
        (c.system_class, true, "exit(_)"),
        (c.system_class, true, "externalInterests()"),
        (c.system_class, true, "observationId(_)"),
        (c.system_class, true, "serviceEvents(_)"),
        (c.system_class, true, "withoutSuspension(_)"),
        (c.system_class, true, "call()"),
        // Native ready-queue scheduler seam (U-SCHED) — NEW_SCHED
        (c.system_class, true, "schedule(_)"),
        (c.system_class, true, "gc"),
        // STDL002.C1.P1 moved `monotonicNanoseconds` to the source-owned
        // `SystemClock` class (primitive/time.rs); it has no primordial slot, so
        // this audit cannot see it. It is audited in native/contracts.rs.
        // §2.12 Module (U15, ADR-0045) — NEW_IMPORTS
        (c.module_class, false, "attributeRegistrations()"),
        (c.module_class, false, "bindRegisteredUnary(_,_)"),
        (c.module_class, true, "call()"),
        (c.module_class, false, "doesNotUnderstand(_)"),
        (c.module_class, false, "name"),
        (c.module_class, false, "namespace"),
        (c.module_class, false, "package"),
        (c.module_class, false, "rootPackage"),
        (c.module_class, false, "packageInfo"),
        (c.module_class, false, "exports"),
        (c.module_class, false, "metadata"),
        (c.module_class, false, "dependencies"),
        (c.module_class, false, "uri"),
        (c.module_class, false, "identity"),
        (c.module_class, false, "__exports__"),
        (c.module_class, false, "__export__(_)"),
        (c.module_class, false, "__understands__(_)"),
        (c.module_class, false, "__metadata__"),
        (c.module_class, false, "__dependencies__"),
        (c.module_class, false, "__uri__"),
        (c.module_class, false, "__name__"),
        (c.module_class, false, "__id__"),
        (c.module_class, false, "__path__"),
        (c.module_class, false, "toString"),
        // §2.13 List
        (c.list_class, true, "call()"),
        (c.list_class, false, "rawLength"),
        (c.list_class, false, "rawAt(_)"),
        (c.list_class, false, "rawSet(_,_)"),
        (c.list_class, false, "rawPush(_)"),
        (c.list_class, false, "rawReplaceSlice(_,_,_)"),
        (c.list_class, false, "toString"),
        // Census amendment without an ADR record (owner to ratify).
        (c.list_class, true, "rawWithCapacity(_)"),
        // Array (COLL006.C1.P2)
        (c.array_class, false, "rawLength"),
        (c.array_class, false, "rawAt(_)"),
        (c.array_class, false, "rawSet(_,_)"),
        (c.array_class, false, "toString"),
        // Census amendment without an ADR record (owner to ratify).
        (c.array_class, false, "rawSlice(_,_)"),
        // §2.x Bytes (PDR-0011 ruling 3 + PDR-0013 ruling 4, U-BYTES)
        (c.bytes_class, true, "call(_)"),
        (c.bytes_class, true, "rawFromString(_)"),
        (c.bytes_class, false, "rawSize"),
        (c.bytes_class, false, "rawAt(_)"),
        (c.bytes_class, false, "rawSet(_,_)"),
        (c.bytes_class, false, "rawFill(_)"),
        (c.bytes_class, false, "rawSlice(_,_)"),
        (c.bytes_class, false, "rawCopyInto(_,_)"),
        (c.bytes_class, false, "rawUtf8"),
        (c.bytes_class, false, "rawUtf8Lossy"),
        (c.bytes_class, false, "rawEqualsConstantTime(_)"),
        // §2.14 Message: retired. `Message<A, R>` is a source-owned `data`
        // declaration (typed-dispatch.md), so it has no kernel class row.
        // §2.15 Error (U-CORE-6, ADR-0037) — NEW_ERROR
        (c.error_class, true, "caughtOccurrence"),
        (c.error_class, true, "occurrenceDisabled(_)"),
        (c.error_class, true, "occurrenceDisplaced(_)"),
        (c.error_class, true, "occurrenceDisplacedCut(_)"),
        (c.error_class, true, "occurrenceFile(_,_)"),
        (c.error_class, true, "occurrenceFrame(_,_)"),
        (c.error_class, true, "occurrenceHelp(_)"),
        (c.error_class, true, "occurrenceLabel(_,_,_)"),
        (c.error_class, true, "occurrenceSize(_)"),
        (c.error_class, true, "occurrenceTruncated(_)"),
        (c.error_class, true, "occurrenceValue(_)"),
        (c.error_class, true, "rethrowOccurrence(_,_)"),
        (c.error_class, true, "sameOccurrence(_,_)"),
        (c.error_class, false, "message"),
        (c.error_class, false, "raise()"),
        // Persistent Map/Set and their native cursors (COLL006 persistent family).
        (c.map_class, true, "call()"),
        (c.map_class, false, "size"),
        (c.map_class, false, "get(_)"),
        (c.map_class, false, "setting(_,for)"),
        (c.map_class, false, "removing(_)"),
        (c.map_class, false, "hash"),
        (c.map_iter_class, true, "call(_)"),
        (c.map_iter_class, false, "next"),
        (c.set_class, true, "call()"),
        (c.set_class, false, "size"),
        (c.set_class, false, "get(_)"),
        (c.set_class, false, "adding(_)"),
        (c.set_class, false, "removing(_)"),
        (c.set_class, false, "hash"),
        (c.set_iter_class, true, "call(_)"),
        (c.set_iter_class, false, "next"),
        // Mutable counterparts MutMap/MutSet (ADR-0039 mutable floor).
        (c.mut_map_class, true, "call()"),
        (c.mut_map_class, false, "size"),
        (c.mut_map_class, false, "get(_)"),
        (c.mut_map_class, false, "insert(_,for)"),
        (c.mut_map_class, false, "remove(_)"),
        (c.mut_map_class, false, "clear"),
        (c.mut_map_class, false, "clone"),
        (c.mut_map_class, false, "freeze"),
        (c.mut_map_class, false, "rawEntryAt(_)"),
        (c.mut_map_class, false, "mutationVersion"),
        (c.mut_map_class, false, "rawAssertVersion(_)"),
        (c.mut_map_class, true, "rawFromMap(_)"),
        (c.mut_set_class, true, "call()"),
        (c.mut_set_class, false, "size"),
        (c.mut_set_class, false, "get(_)"),
        (c.mut_set_class, false, "insert(_)"),
        (c.mut_set_class, false, "remove(_)"),
        (c.mut_set_class, false, "clear"),
        (c.mut_set_class, false, "clone"),
        (c.mut_set_class, false, "freeze"),
        (c.mut_set_class, false, "rawAt(_)"),
        (c.mut_set_class, false, "mutationVersion"),
        (c.mut_set_class, false, "rawAssertVersion(_)"),
        (c.mut_set_class, true, "rawFromSet(_)"),
        // COLL006.C1.P6, TDR-0092 — exactly the approved native inventory.
        (c.mutable_bag_class, true, "call()"),
        (c.mutable_bag_class, false, "rawSize"),
        (c.mutable_bag_class, false, "rawDistinctCount"),
        (c.mutable_bag_class, false, "rawCount(_)"),
        (c.mutable_bag_class, false, "rawAdd(_,_)"),
        (c.mutable_bag_class, false, "rawRemove(_,_)"),
        (c.mutable_bag_class, false, "rawAt(_)"),
        (c.mutable_bag_class, false, "rawCountAt(_)"),
        (c.mutable_bag_class, false, "rawClear"),
        (c.indexed_dict_class, true, "call()"),
        (c.indexed_dict_class, false, "rawSize"),
        (c.indexed_dict_class, false, "rawPut(_,_)"),
        (c.indexed_dict_class, false, "rawKeyAt(_)"),
        (c.indexed_dict_class, false, "rawValueAt(_)"),
        (c.indexed_dict_class, false, "rawInsertAt(_,_,_)"),
        (c.indexed_dict_class, false, "rawMove(_,_)"),
        (c.indexed_dict_class, false, "rawRemoveAt(_)"),
        (c.indexed_dict_class, false, "rawIndexOfKey(_)"),
        (c.indexed_dict_class, false, "rawClear"),
        (c.ordered_set_class, true, "call()"),
        (c.ordered_set_class, false, "rawSize"),
        (c.ordered_set_class, false, "rawAdd(_)"),
        (c.ordered_set_class, false, "rawAt(_)"),
        (c.ordered_set_class, false, "rawIndexOf(_)"),
        (c.ordered_set_class, false, "rawInsertAt(_,_)"),
        (c.ordered_set_class, false, "rawReplaceAt(_,_)"),
        (c.ordered_set_class, false, "rawMove(_,_)"),
        (c.ordered_set_class, false, "rawRemoveAt(_)"),
        (c.ordered_set_class, false, "rawClear"),
        // Tuple
        (c.tuple_class, true, "fromList(_)"),
        (c.tuple_class, false, "at(_)"),
        (c.tuple_class, false, "get(_)"),
        (c.tuple_class, false, "labelAt(_)"),
        (c.tuple_class, false, "labeled"),
        (c.tuple_class, false, "labeledSize"),
        (c.tuple_class, false, "positionalSize"),
        (c.tuple_class, false, "positionals"),
        (c.tuple_class, false, "size"),
        // Record (Spec A product foundations) — NEW_RECORD
        (c.record_class, false, "rawSize"),
        (c.record_class, false, "rawLabelAt(_)"),
        (c.record_class, false, "rawValueAt(_)"),
        // Census amendment without an ADR record (owner to ratify): raw key and
        // lookup observers on Record.
        (c.record_class, false, "rawKeyAt(_)"),
        (c.record_class, false, "rawKeyHashAt(_)"),
        (c.record_class, false, "rawLogicalValueAt(_)"),
        (c.record_class, false, "rawLookup(_)"),
        (c.record_class, false, "rawSameKeys(_)"),
        // Range construction is direct `BuildRange` bytecode; only these
        // native observers belong to the floor.
        (c.range_class, false, "rawLower"),
        (c.range_class, false, "rawUpper"),
        (c.range_class, false, "rawUpperInclusive"),
        // Fiber (ADR-0030) — NEW_FIBER. Installed since the fiber work landed;
        // audited only from 2026-07-15 (DEFERRED CB-5). `universe/primitives.rs`
        // L362-374, `primitive/fiber.rs`.
        (c.fiber_class, true, "relinquish()"),
        (c.fiber_class, true, "suspendExecution()"),
        (c.fiber_class, false, "call(with)"),
        (c.fiber_class, false, "driveExecution(_,_)"),
        (c.fiber_class, false, "failureOccurrence"),
        (c.fiber_class, false, "try(with)"),
        (c.fiber_class, true, "call(_)"),
        (c.fiber_class, false, "call()"),
        (c.fiber_class, false, "try()"),
        (c.fiber_class, true, "yield()"),
        (c.fiber_class, true, "yield(_)"),
        (c.fiber_class, true, "current"),
        (c.fiber_class, true, "abort(_)"),
        (c.fiber_class, false, "isDone"),
        (c.fiber_class, false, "isRoot"),
        (c.fiber_class, false, "error"),
        (c.fiber_class, false, "resumeScheduled()"),
        (c.fiber_class, false, "preparePark()"),
        (c.fiber_class, false, "park(_)"),
        (c.fiber_class, false, "onComplete(_)"),
        (c.fiber_class, false, "terminalValue"),
        // System (Resource tracking primitives)
        (c.system_class, true, "leakReport"),
        (c.system_class, true, "strictResources(_)"),
        (c.system_class, true, "nextScheduled"),
        (c.system_class, true, "schedulerFailureCursor"),
        (c.system_class, true, "takeUnhandledScheduledFailures(_)"),
        (c.system_class, true, "reportUnhandledScheduledFailures"),
        (c.system_class, true, "wake(_,_)"),
        (c.system_class, true, "sleepRaw(_)"),
        // testing host channel (TEST004 host-variable amendment, ADR-0019
        // floor amendment +1, 310 -> 311): `System.hostVariable(_)` lets an
        // embedding host (Archon) hand a test artifact its filter, seed and run
        // identity. Guest code can only read; no environment or file access.
        (c.system_class, true, "hostVariable(_)"),
        // structured event channel (floor amendment +1, 311 -> 312):
        // `System.hostEmit(_,_)` sends test events to the embedding host over a
        // channel separate from program output.
        (c.system_class, true, "hostEmit(_,_)"),
    ];

    // Resolve each binding to its owning class (metaclass for statics).
    let targets: Vec<(ClassId, String)> = bindings
        .iter()
        .map(|&(cls, is_static, sel)| {
            let owner = if is_static { vm.heap.class(cls).class } else { cls };
            (owner, sel.to_string())
        })
        .collect();

    let mut expected: HashSet<(ClassId, Symbol)> = HashSet::new();
    for (owner, sel) in targets {
        let sym = vm.get_or_intern(&sel);
        assert!(expected.insert((owner, sym)), "duplicate census entry for `{sel}`");
    }

    // Reconstruct the live floor from the heap: every core row's own methods
    // (instance side) plus its metaclass's own methods (static side). Only
    // native `Primitive` bindings count — `core.telos`-defined closures (e.g.
    // `Object#isA(_)`, the `List`/`Option` protocol) are *derived* surface, not
    // floor, and must be excluded (floor-census §1/§3).
    let mut live: HashSet<(ClassId, Symbol)> = HashSet::new();
    for (_, class_id) in core_class_rows(&vm) {
        for owner in [class_id, vm.heap.class(class_id).class] {
            let primitives: Vec<Symbol> = vm
                .heap
                .class(owner)
                .methods
                .iter()
                .filter(|(_, method_id)| vm.heap.method(**method_id).is_primitive())
                .map(|(sym, _)| *sym)
                .collect();
            for sym in primitives {
                live.insert((owner, sym));
            }
            let rest_primitives: Vec<Symbol> = vm
                .heap
                .class(owner)
                .rest_methods
                .values()
                .filter(|method_id| vm.heap.method(**method_id).is_primitive())
                .map(|method_id| vm.heap.method(*method_id).signature.selector)
                .collect();
            for sym in rest_primitives {
                live.insert((owner, sym));
            }
        }
    }

    let describe = |pairs: HashSet<(ClassId, Symbol)>| -> Vec<String> {
        let mut out: Vec<String> = pairs
            .iter()
            .map(|(id, sym)| format!("{}#{}", vm.heap.class(*id).name, vm.interner.lookup(*sym)))
            .collect();
        out.sort();
        out
    };

    let missing: HashSet<_> = expected.difference(&live).copied().collect();
    let extra: HashSet<_> = live.difference(&expected).copied().collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "floor census drift:\n  in census but NOT installed: {:?}\n  installed but NOT in census: {:?}",
        describe(missing),
        describe(extra),
    );

    const AUDITED_BINDINGS: usize = 333;
    assert_eq!(expected.len(), AUDITED_BINDINGS, "explicit native binding count");
    assert_eq!(live.len(), AUDITED_BINDINGS, "installed native binding count");
}

#[test]
fn parallel_rule_holds_for_all_ordinary_rows() {
    // R-INV-0.2 (corpus half) — `X.class.superclass == X.superclass.class` for
    // every ordinary (non-apex) core row, including the U11 `True`/`False`
    // rows (both resolve to `Bool class`) and the absence / collection / message
    // rows. The boot half of this rides `Universe::verify_invariants`.
    let vm = VM::new();
    let c = &vm.universe.classes;
    let rows: [(&str, ClassId); 22] = [
        ("Number", c.number_class),
        ("Int", c.int_class),
        ("Float", c.float_class),
        ("String", c.string_class),
        ("Nil", c.nil_class),
        ("Bool", c.bool_class),
        ("True", c.true_class),
        ("False", c.false_class),
        ("Method", c.method_class),
        ("Function", c.function_class),
        ("Closure", c.closure_class),
        ("BoundMethod", c.bound_method_class),
        ("Symbol", c.symbol_class),
        ("Module", c.module_class),
        ("System", c.system_class),
        ("Option", c.option_class),
        ("Some", c.some_class),
        ("None", c.none_class),
        ("List", c.list_class),
        ("Array", c.array_class),
        ("Error", c.error_class),
        ("MessageNotUnderstood", c.message_not_understood_class),
    ];
    for (name, class_id) in rows {
        let meta = vm.heap.class(class_id).class;
        let superclass = vm.heap.class(class_id).superclass.unwrap_or_else(|| panic!("{name}.superclass should be set"));
        let expected = vm.heap.class(superclass).class;
        assert_eq!(
            vm.heap.class(meta).superclass,
            Some(expected),
            "{name}.class.superclass should equal {name}.superclass.class (parallel rule)"
        );
    }
}

// ---------------------------------------------------------------------------
// R-INV-1.x — U-CORE-1 unit invariants (spec §5.2).
// ---------------------------------------------------------------------------

#[test]
fn isa_is_reflexive_and_superclass_closed() {
    // R-INV-1.2 — `C.hasInstance(x)` holds for `x.class` and for `Object`;
    // `C.hasInstance(x)` iff `C` is on `x.class`'s superclass chain. Exercised on an immediate, a class
    // receiver, and a user instance.
    let (mut vm, module) = crate::vm_support::run_inline("class IsaFoo {}\n").expect("class decl should run");
    let number = Value::obj(vm.universe.classes.number_class);
    let string = Value::obj(vm.universe.classes.string_class);
    let object = Value::obj(vm.universe.classes.any_class);
    let class = Value::obj(vm.universe.classes.class_class);
    let option = Value::obj(vm.universe.classes.option_class);
    let none = Value::none();

    // Immediate receiver `3`.
    assert_eq!(
        send1(&mut vm, number, "hasInstance(_)", Value::int(3)).as_bool(),
        Some(true),
        "Number.hasInstance(3)"
    );
    assert_eq!(
        send1(&mut vm, object, "hasInstance(_)", Value::int(3)).as_bool(),
        Some(true),
        "Any.hasInstance(3) — reflexive-to-root (`Any` is the ratified root)"
    );
    assert_eq!(
        send1(&mut vm, string, "hasInstance(_)", Value::int(3)).as_bool(),
        Some(false),
        "!String.hasInstance(3)"
    );
    // `Int` is a kernel `Value`, so it is not an `Object` (`Object ⊓ Value = Never`).
    let real_object = Value::obj(vm.universe.classes.object_class);
    assert_eq!(
        send1(&mut vm, real_object, "hasInstance(_)", Value::int(3)).as_bool(),
        Some(false),
        "!Object.hasInstance(3)"
    );

    // None's Option equality walks the class chain, so the walk must
    // terminate with identity comparison rather than dispatching `!=` again.
    assert_eq!(send1(&mut vm, option, "hasInstance(_)", none).as_bool(), Some(true), "Option.hasInstance(None)");
    assert_eq!(send1(&mut vm, object, "hasInstance(_)", none).as_bool(), Some(true), "Any.hasInstance(None)");

    // Class receiver `Number` (walks the metaclass chain, Smalltalk isKindOf:).
    assert_eq!(
        send1(&mut vm, class, "hasInstance(_)", number).as_bool(),
        Some(true),
        "Class.hasInstance(Number)"
    );
    assert_eq!(
        send1(&mut vm, object, "hasInstance(_)", number).as_bool(),
        Some(true),
        "Any.hasInstance(Number)"
    );

    // User instance.
    let foo_sym = vm.get_or_intern("IsaFoo");
    let foo_cls = *vm.classes.get(&ClassKey { module, name: foo_sym }).expect("IsaFoo registered");
    let foo_val = Value::obj(foo_cls);
    let instance = send0(&mut vm, foo_val, "call()");
    assert_eq!(
        send1(&mut vm, foo_val, "hasInstance(_)", instance).as_bool(),
        Some(true),
        "IsaFoo.hasInstance(aFoo)"
    );
    assert_eq!(
        send1(&mut vm, object, "hasInstance(_)", instance).as_bool(),
        Some(true),
        "Any.hasInstance(aFoo)"
    );
    assert_eq!(
        send1(&mut vm, number, "hasInstance(_)", instance).as_bool(),
        Some(false),
        "!Number.hasInstance(aFoo)"
    );
}

#[test]
fn hash_is_consistent_with_equality() {
    let mut vm = VM::new_kernel();

    // Number: 3 == 3.
    let n3a = as_number(number_hash(&mut vm, &Value::int(3), &[]).unwrap());
    let n3b = as_number(number_hash(&mut vm, &Value::int(3), &[]).unwrap());
    let n4 = as_number(number_hash(&mut vm, &Value::int(4), &[]).unwrap());
    assert_eq!(n3a, n3b, "3.hash == 3.hash");
    assert_ne!(n3a, n4, "3.hash != 4.hash");

    // String: two distinct-handle, equal-content strings.
    let s1 = vm.alloc_string_value("ab".to_string());
    let s2 = vm.alloc_string_value("ab".to_string());
    assert!(
        s1.as_obj().is_some() && s2.as_obj().is_some() && s1.as_obj() != s2.as_obj(),
        "the two strings must have distinct handles"
    );
    let h1 = as_number(string_hash(&mut vm, &s1, &[]).unwrap());
    let h2 = as_number(string_hash(&mut vm, &s2, &[]).unwrap());
    assert_eq!(h1, h2, "equal string content ⇒ equal hash");

    // Bool: distinct codes.
    let ht = as_number(bool_hash(&mut vm, &Value::bool(true), &[]).unwrap());
    let hf = as_number(bool_hash(&mut vm, &Value::bool(false), &[]).unwrap());
    assert_ne!(ht, hf, "true.hash != false.hash");

    // Identity object: same handle ⇒ equal hash.
    let obj = Value::obj(vm.universe.classes.none_class);
    let o1 = as_number(object_hash(&mut vm, &obj, &[]).unwrap());
    let o2 = as_number(object_hash(&mut vm, &obj, &[]).unwrap());
    assert_eq!(o1, o2, "same-handle identity hash is equal");

    // Symbol: stability across two references to the same interned symbol.
    let sym = Value::symbol(vm.get_or_intern("someSelector"));
    let y1 = as_number(symbol_hash(&mut vm, &sym, &[]).unwrap());
    let y2 = as_number(symbol_hash(&mut vm, &sym, &[]).unwrap());
    assert_eq!(y1, y2, "the same interned symbol hashes stably");
}

#[test]
fn hash_is_stable_across_repeated_calls() {
    let mut vm = VM::new_native();
    let obj = Value::obj(vm.universe.classes.none_class);
    let cases: [Value; 4] = [Value::int(42), Value::bool(true), Value::symbol(vm.get_or_intern("stable")), obj];
    for value in cases {
        let first = send0(&mut vm, value, "hash");
        let second = send0(&mut vm, value, "hash");
        assert_eq!(as_number(first), as_number(second), "hash of {value:?} must be stable across calls");
    }
    // String separately (needs a heap allocation, not a bare immediate).
    let s = vm.alloc_string_value("stableString".to_string());
    let a = send0(&mut vm, s, "hash");
    let b = send0(&mut vm, s, "hash");
    assert_eq!(as_number(a), as_number(b), "String#hash must be stable across calls");
}

#[test]
fn method_is_a_reified_object_outside_function_hierarchy() {
    // `Method` is a reified dispatch object, not an executable Function
    // descendant. It retains reflection metadata without inheriting call.
    let mut vm = VM::new();
    let method_class = vm.universe.classes.method_class;
    let object_class = vm.universe.classes.object_class;
    assert_eq!(vm.heap.class(method_class).superclass, Some(object_class), "Method.superclass should be Object");

    // Parallel rule for Method.
    let method_meta = vm.heap.class(method_class).class;
    let object_meta = vm.heap.class(object_class).class;
    assert_eq!(
        vm.heap.class(method_meta).superclass,
        Some(object_meta),
        "Method.class.superclass should be Object.class"
    );

    for selector in ["arity", "name"] {
        let sym = vm.get_or_intern(selector);
        assert!(
            lookup_method_in_hierarchy(&vm.heap, method_class, sym).is_some(),
            "Method should expose `{selector}` reflection"
        );
    }
    for selector in ["call()", "call(_)"] {
        let sym = vm.get_or_intern(selector);
        assert!(
            lookup_method_in_hierarchy(&vm.heap, method_class, sym).is_none(),
            "Method must not expose `{selector}`"
        );
    }
}

#[test]
fn callable_surface_is_vm_owned_and_sealed() {
    let vm = VM::new();
    let c = vm.universe.classes;
    assert!(vm.heap.class(c.function_class).is_abstract);
    assert_eq!(vm.heap.class(c.closure_class).superclass, Some(c.function_class));
    assert_eq!(vm.heap.class(c.bound_method_class).superclass, Some(c.function_class));
    assert_eq!(vm.heap.class(c.family_class).superclass, Some(c.function_class));
    assert_eq!(vm.heap.class(c.method_class).superclass, Some(c.object_class));

    let mut vm = vm;
    let module = vm.create_module("main", "callable_surface_is_vm_owned_and_sealed");
    for (index, superclass) in ["Function", "Closure", "BoundMethod", "Family", "Method"].into_iter().enumerate() {
        let source = format!("class UserCallable{index} is {superclass} {{}}\n");
        let error = vm.interpret_source(module, &source).expect_err("user subclass of callable surface must fail");
        assert!(error.to_string().contains("attr.sealed_violation"), "unexpected error: {error}");
    }
}

#[test]
fn reflection_is_side_effect_free() {
    // R-INV-1.6 — `Behavior#name` / `Behavior#methods` read the class's data
    // without mutating it: two calls agree and the method dictionary is
    // unchanged afterward.
    let mut vm = VM::new();
    let number_class = vm.universe.classes.number_class;
    let receiver = Value::obj(number_class);
    let before = vm.heap.class(number_class).methods.len();

    let n1 = behavior_name(&mut vm, &receiver, &[]).unwrap();
    let n2 = behavior_name(&mut vm, &receiver, &[]).unwrap();
    let name1 = match n1.as_obj() {
        Some(id) => vm.heap.string(id).as_str().to_string(),
        None => panic!("Behavior#name should return a String, got {n1:?}"),
    };
    let name2 = match n2.as_obj() {
        Some(id) => vm.heap.string(id).as_str().to_string(),
        None => panic!("Behavior#name should return a String, got {n2:?}"),
    };
    assert_eq!(name1, "Number");
    assert_eq!(name1, name2, "Behavior#name is deterministic");

    let m1 = match behavior_methods(&mut vm, &receiver, &[]).unwrap().as_obj() {
        Some(id) => vm.heap.list(id).len(),
        None => panic!("Behavior#methods should return a List"),
    };
    let m2 = match behavior_methods(&mut vm, &receiver, &[]).unwrap().as_obj() {
        Some(id) => vm.heap.list(id).len(),
        None => panic!("Behavior#methods should return a List"),
    };
    assert_eq!(m1, m2, "Behavior#methods returns the same count on repeat");

    let after = vm.heap.class(number_class).methods.len();
    assert_eq!(before, after, "reflection must not mutate the method dictionary");
}

// ---------------------------------------------------------------------------
// R-INV-3.x — U-CORE-3 unit invariants (the `Method` reflection surface,
// ADR-0028).
// ---------------------------------------------------------------------------

#[test]
fn callable_tower_and_reflection_protocol() {
    // R-INV-3.1 — `Closure`/`BoundMethod`/`Family` are `Function` descendants
    // (the boot half rides `Universe::verify_invariants`); a reified `Method`
    // and its bound counterpart both expose `arity`/`name` through the
    // reflection primitives' receiver-shape handling.
    let vm = VM::new();
    let closure_class = vm.universe.classes.closure_class;
    let function_class = vm.universe.classes.function_class;
    assert_eq!(
        vm.heap.class(closure_class).superclass,
        Some(function_class),
        "Closure.superclass should be Function"
    );

    let (mut vm, module) =
        crate::vm_support::run_inline("class Greeter() {\n  greet(_ name: Dynamic) -> Dynamic { return \"Hello, \" + name }\n}\nlet g = Greeter()\n")
            .expect("class + instance should compile and run");
    let g_sym = vm.interner.intern("g");
    let g = vm.heap.module(module).get(g_sym).expect("`g` global should exist");

    let selector_sym = vm.get_or_intern("greet(_)");
    let method_value = Value::obj(g.lookup_method(&vm, selector_sym).expect("methodFor should succeed"));
    assert!(!method_value.is_none(), "methodFor should hit for a defined selector");

    // `arity`/`name` on the bare `Method`.
    assert_eq!(block_arity(&mut vm, &method_value, &[]).unwrap().as_int(), Some(1), "Method#arity should be 1");
    match method_value.as_obj() {
        Some(_) => {
            let res = block_name(&mut vm, &method_value, &[]).unwrap();
            let name_id = res.as_obj().expect("Method#name should return String");
            assert_eq!(vm.heap.string(name_id).as_str(), "greet(_)", "Method#name should be the encoded selector");
        }
        None => panic!("Method#name should return a String"),
    }

    // `arity`/`name` on the `BoundMethod` produced by `bind(_)`.
    let bound = method_bind(&mut vm, &method_value, &[g]).expect("bind should succeed");
    assert_eq!(block_arity(&mut vm, &bound, &[]).unwrap().as_int(), Some(1), "BoundMethod#arity should be 1");
    let bound_res = block_name(&mut vm, &bound, &[]).unwrap();
    let bound_name_id = bound_res.as_obj().expect("BoundMethod#name should return String");
    assert_eq!(
        vm.heap.string(bound_name_id).as_str(),
        "greet(_)",
        "BoundMethod#name should be the wrapped method's name"
    );
}

#[test]
fn invoke_on_preserves_local_return_for_escaping_closures() {
    let (mut vm, module) = crate::vm_support::run_inline("class Maker() {\n  make() -> () -> Int { return || { return 1 } }\n}\nlet maker = Maker()\n")
        .expect("class + instance should compile and run");

    let maker_sym = vm.interner.intern("maker");
    let maker = vm.heap.module(module).get(maker_sym).expect("`maker` global should exist");

    let make_sym = vm.get_or_intern("make()");
    let method_id = maker.lookup_method(&vm, make_sym).expect("Maker should define make()");

    let escaped = vm.invoke_method_object(method_id, maker, &[]).expect("invokeOn `make()` should succeed");

    let call_sym = vm.get_or_intern("call()");
    let result = vm
        .send_dynamic(escaped, call_sym, &[])
        .expect("EXEC-RETURN-LOCAL: escaped closure return exits only the closure");
    assert_eq!(result.as_int(), Some(1));
}

#[test]
fn cross_fiber_escaped_closure_local_return_succeeds() {
    let (mut vm, module) =
        crate::vm_support::run_inline("class Maker() {\n  make() -> () -> Int { return || { return 1 } }\n}\nlet escaped = Maker().make()\n")
            .expect("class + escaping block should compile and run");

    vm.interpret_source(module, "let f = Fiber(escaped)\nlet fiber_res = f.call()\n")
        .expect("EXEC-RETURN-LOCAL: cross-fiber closure return exits only the closure");
    let sym = vm.interner.intern("fiber_res");
    let val = vm.heap.module(module).get(sym).expect("fiber_res binding");
    assert_eq!(val.as_int(), Some(1));
}

#[test]
fn escaping_closure_early_return_none_does_not_unwind_caller() {
    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
class Stepper() {
  make() -> () -> Option<Int> {
    let mut calls = 0
    return || {
      calls = calls + 1
      if calls == 2 { return None }
      Option::Some(calls)
    }
  }
}
let next = Stepper().make()
let r1 = next.call()
let r2 = next.call()
let r3 = next.call()
let summary = r1.toString + "|" + r2.toString + "|" + r3.toString
"#,
    )
    .expect("escaping closure early return None should compile and run cleanly");
    let sym = vm.interner.intern("summary");
    let val = vm.heap.module(module).get(sym).expect("summary binding");
    let id = val.as_obj().expect("String result");
    assert_eq!(vm.heap.string(id).as_str(), "Some(1)|None|Some(3)");
}

#[test]
fn invoke_on_and_bind_call_are_equivalent() {
    let (mut vm, module) =
        crate::vm_support::run_inline("class Greeter() {\n  greet(_ name: Dynamic) -> Dynamic { return \"Hello, \" + name }\n}\nlet g = Greeter()\n")
            .expect("class + instance should compile and run");
    let g_sym = vm.interner.intern("g");
    let g = vm.heap.module(module).get(g_sym).expect("`g` global should exist");

    let selector_sym = vm.get_or_intern("greet(_)");
    let method_value = Value::obj(g.lookup_method(&vm, selector_sym).expect("methodFor should succeed"));

    let arg = vm.alloc_string_value("World".to_string());
    let method_id = method_value.as_obj().expect("methodFor should return Method");
    let via_invoke_on = vm.invoke_method_object(method_id, g, &[arg]).expect("synchronous host invoke should succeed");
    let bound = method_bind(&mut vm, &method_value, &[g]).expect("bind should succeed");
    let via_bind_call = block_call(&mut vm, &bound, &[arg]).expect("bound.call should succeed");

    assert!(
        via_invoke_on.value_eq(&via_bind_call, &vm.heap),
        "invokeOn(recv, ***args) and bind(recv).call(***args) should produce equal results"
    );
}

#[test]
fn invoke_on_and_bind_call_reject_arity_mismatch() {
    let (mut vm, module) =
        crate::vm_support::run_inline("class Greeter() {\n  greet(_ name: Dynamic) -> Dynamic { return \"Hello, \" + name }\n}\nlet g = Greeter()\n")
            .expect("class + instance should compile and run");
    let g_sym = vm.interner.intern("g");
    let g = vm.heap.module(module).get(g_sym).expect("`g` global should exist");

    let selector_sym = vm.get_or_intern("greet(_)");
    let method_value = Value::obj(g.lookup_method(&vm, selector_sym).expect("methodFor should succeed"));

    let method_id = method_value.as_obj().expect("methodFor should return Method");
    let result = vm.invoke_method_object(method_id, g, &[]);
    assert!(
        matches!(result, Err(VmDriveError::Guest(PhError::Runtime(RuntimeError::Arity { .. })))),
        "invokeOn with the wrong argument count should raise RuntimeError::Arity, got {result:?}"
    );

    let bound = method_bind(&mut vm, &method_value, &[g]).expect("bind should succeed");
    let bound_result = block_call(&mut vm, &bound, &[]);
    assert!(
        matches!(bound_result, Err(VmDriveError::Guest(PhError::Runtime(RuntimeError::Arity { .. })))),
        "bound.call with the wrong argument count should raise RuntimeError::Arity, got {bound_result:?}"
    );
}

#[test]
fn bind_allows_foreign_receiver_for_representation_independent_method() {
    let (mut vm, module) = crate::vm_support::run_inline("class Greeter() { greet(_ name: Dynamic) -> Dynamic { name } }\nlet g = Greeter()\n")
        .expect("class + instance should run");
    let g = vm.heap.module(module).get(vm.interner.intern("g")).expect("`g` global should exist");
    let selector = vm.get_or_intern("greet(_)");
    let method = Value::obj(g.lookup_method(&vm, selector).expect("methodFor should return Greeter#greet(_)"));
    let bound = method_bind(&mut vm, &method, &[Value::int(3)]).expect("foreign receiver should bind");
    let result = block_call(&mut vm, &bound, &[Value::int(3)]).expect("representation-independent method should activate");
    assert_eq!(result, Value::int(3));
}

fn value_type_sweep(vm: &mut VM) -> Vec<(&'static str, Value)> {
    let string = vm.alloc_string_value("hi".to_string());
    let symbol = Value::symbol(vm.get_or_intern("foo"));
    let list = Value::obj(vm.heap.alloc_list(vec![Value::int(1), Value::int(2)]));
    let none = Value::none();
    let some_class = Value::obj(vm.universe.classes.some_class);
    let some = some_call(vm, &some_class, &[Value::int(42)]).expect("Some(42) should succeed");
    vec![
        ("Number", Value::int(42)),
        ("String", string),
        ("Symbol", symbol),
        ("Bool", Value::bool(true)),
        ("None", none),
        ("Some(_)", some),
        ("List", list),
    ]
}

#[test]
fn value_tostring_message_agrees_with_print_path() {
    let mut vm = VM::new();
    for (label, value) in value_type_sweep(&mut vm) {
        let message = send0(&mut vm, value, "toString");
        let message_text = message.to_string(&vm);
        let print_text = value.to_string(&vm);
        assert_eq!(message_text, print_text, "{label}: `toString` message disagrees with the print path");
    }
}

#[test]
fn value_object_default_tostring_is_angle_bracket_class_name() {
    let (mut vm, module) = crate::vm_support::run_inline("class Foo() {}\nlet f = Foo()\n").expect("class + instance should compile and run");
    let f_sym = vm.interner.intern("f");
    let f = vm.heap.module(module).get(f_sym).expect("`f` global should exist");

    let rendered = send0(&mut vm, f, "toString");
    assert_eq!(rendered.to_string(&vm), "<Foo>", "a bare user instance should render as `<ClassName>`");

    let number_rendered = send0(&mut vm, Value::int(42), "toString");
    assert_eq!(
        number_rendered.to_string(&vm),
        "42",
        "Number's own toString override must still read the numeric value"
    );
}

#[test]
fn option_tostring_matches_none_and_wraps_some() {
    let mut vm = VM::new();
    let none = Value::none();
    let none_rendered = send0(&mut vm, none, "toString");
    assert_eq!(none_rendered.to_string(&vm), "None");

    let some_class = Value::obj(vm.universe.classes.some_class);
    let some = some_call(&mut vm, &some_class, &[Value::int(42)]).expect("Some(42) should succeed");
    let some_rendered = send0(&mut vm, some, "toString");
    assert_eq!(some_rendered.to_string(&vm), "Some(42)");

    let some_none = some_call(&mut vm, &some_class, &[none]).expect("Some(None) should succeed");
    let some_none_rendered = send0(&mut vm, some_none, "toString");
    assert_eq!(some_none_rendered.to_string(&vm), "Some(None)");

    let inner_some = some_call(&mut vm, &some_class, &[Value::int(1)]).expect("Some(1) should succeed");
    let nested_some = some_call(&mut vm, &some_class, &[inner_some]).expect("Some(Some(1)) should succeed");
    let nested_rendered = send0(&mut vm, nested_some, "toString");
    assert_eq!(nested_rendered.to_string(&vm), "Some(Some(1))");
}

#[test]
fn value_tostring_is_total_and_never_leaks_nil() {
    let mut vm = VM::new();
    for (label, value) in value_type_sweep(&mut vm) {
        let sym = vm.get_or_intern("toString");
        let result = vm.send_dynamic(value, sym, &[]);
        let rendered = result.unwrap_or_else(|err| panic!("{label}: toString should never raise, got {err:?}"));
        let text = rendered.to_string(&vm);
        assert!(!text.contains("nil"), "{label}: toString rendered the raw `nil` sentinel: {text:?}");
    }

    let module = vm.create_module("main", "value_tostring_is_total_and_never_leaks_nil");
    vm.interpret_source(module, "let r = true.ifTrue || { }\n")
        .expect("empty ifTrue should compile and run");
    let r_sym = vm.interner.intern("r");
    let result = vm.heap.module(module).get(r_sym).expect("`r` global should exist");
    let rendered = send0(&mut vm, result, "toString");
    assert_eq!(rendered.to_string(&vm), "Some(None)");
}

fn is_a(vm: &VM, mut class_id: ClassId, target: ClassId) -> bool {
    loop {
        if class_id == target {
            return true;
        }
        match vm.heap.class(class_id).superclass {
            Some(next) => class_id = next,
            None => return false,
        }
    }
}

#[test]
fn genuine_miss_raises_surface_message_not_understood() {
    let mut vm = VM::new();
    let bogus = vm.get_or_intern("frobnicate");
    let err = vm.send_dynamic(Value::int(3), bogus, &[]).unwrap_err();
    // The fatal plane wraps native-produced errors in `NativeOrigin`; peel it.
    let err = match err {
        VmDriveError::Guest(inner) => VmDriveError::Guest(inner.into_underlying().0),
        other => other,
    };

    let raised = match err {
        VmDriveError::Guest(PhError::Runtime(RuntimeError::Raise { error, .. })) => error,
        other => panic!("expected RuntimeError::Raise, got {other:?}"),
    };

    let cls = raised.class(&vm);
    assert_eq!(
        cls, vm.universe.classes.message_not_understood_class,
        "the raised object's class should be MessageNotUnderstood"
    );
    assert!(
        is_a(&vm, cls, vm.universe.classes.error_class),
        "the raised MessageNotUnderstood must be isA(Error)"
    );

    let message = send0(&mut vm, raised, "message");
    assert_eq!(
        message.to_string(&vm),
        "3 does not understand 'frobnicate'",
        "Error#message should read the rendered miss string"
    );

    let layout = vm.heap.class(cls);
    let fields = &vm.heap.instance(raised.as_obj().unwrap()).slots;
    let field = |name| fields[usize::from(layout.field_slots[&vm.interner.find(name).unwrap()])];
    assert!(field("_kind").is_nil(), "a reified message must not occupy the kind slot");
    let reified_message = field("_reifiedMessage");
    let reified_selector = send0(&mut vm, reified_message, "selector");
    let rendered = send0(&mut vm, reified_selector, "toString");
    assert_eq!(rendered.to_string(&vm), vm.resolve_symbol(bogus));
}

#[test]
fn miss_suggestions_respect_caller_visibility() {
    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
class Vault() {
  private sealedSecret() -> Int { 7 }
  readPublic() -> Int { 3 }
}
let vault = Vault()
"#,
    )
    .expect("compile visibility control");
    let vault = vm.heap.module(module).get(vm.interner.find("vault").unwrap()).unwrap();
    for (miss, expected) in [("sealedSecre()", None), ("readPubli()", Some("readPublic()"))] {
        let sym = vm.get_or_intern(miss);
        let VmDriveError::Guest(guest) = vm.send_dynamic(vault, sym, &[]).unwrap_err() else {
            panic!("expected a guest miss")
        };
        let PhError::Runtime(RuntimeError::Raise { help, .. }) = guest.into_underlying().0 else {
            panic!("expected a raised miss")
        };
        match expected {
            Some(visible) => assert!(help.as_deref().is_some_and(|hint| hint.contains(visible)), "{help:?}"),
            None => assert!(help.is_none(), "{help:?}"),
        }
    }
}

#[test]
fn raising_does_not_call_an_overridden_message_getter() {
    let (vm, module) = crate::vm_support::run_inline(
        r#"
class Fault is Error {
  init Self(_ reason: String) { super(reason) }
  message -> String { throw Error("getter replaced payload") }
}
let fault = Fault("original")
let caught = || { fault.raise() }.on(Error) |e| { e }
"#,
    )
    .expect("a handler can observe the error without presenting it");
    let read = |name| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
    assert_eq!(read("caught"), read("fault"));
}

#[test]
fn only_error_subclasses_respond_to_raise() {
    let mut vm = VM::new();
    let raise_sym = Value::symbol(vm.get_or_intern("raise()"));

    let responds_to_number = send1(&mut vm, Value::int(3), "respondsTo(_)", raise_sym);
    assert_eq!(responds_to_number.as_bool(), Some(false), "a Number should not respond to `raise`");

    let error_instance = {
        let error_class = vm.universe.classes.error_class;
        let field_count = vm.heap.class(error_class).field_count;
        let inst = telos_core::heap::InstanceObject::new(error_class, field_count);
        Value::obj(vm.heap.alloc(telos_core::heap::Object::Instance(inst)))
    };
    let responds_to_error = send1(&mut vm, error_instance, "respondsTo(_)", raise_sym);
    assert_eq!(responds_to_error.as_bool(), Some(true), "an Error instance should respond to `raise`");
}

#[test]
fn error_raise_unwinds_through_the_shared_raise_payload() {
    let mut vm = VM::new();
    let error_class = vm.universe.classes.error_class;
    let field_count = vm.heap.class(error_class).field_count;
    let mut inst = telos_core::heap::InstanceObject::new(error_class, field_count);
    let text = vm.alloc_string_value("boom".to_string());
    inst.slots[0] = text;
    let error_instance = Value::obj(vm.heap.alloc(telos_core::heap::Object::Instance(inst)));

    let raise_sym = vm.get_or_intern("raise()");
    let err = vm.send_dynamic(error_instance, raise_sym, &[]).unwrap_err();
    // The fatal plane wraps native-produced errors in `NativeOrigin`; peel it.
    let err = match err {
        VmDriveError::Guest(inner) => VmDriveError::Guest(inner.into_underlying().0),
        other => other,
    };
    match err {
        VmDriveError::Guest(PhError::Runtime(RuntimeError::Raise { error, rendered, .. })) => {
            assert!(
                error.as_obj().is_some() && error.as_obj() == error_instance.as_obj(),
                "raise() should carry `self` as the raised error"
            );
            assert_eq!(rendered, "boom", "raise() should preserve the stored message");
        }
        other => panic!("expected RuntimeError::Raise, got {other:?}"),
    }
}

#[test]
fn error_constructors_leave_optional_metadata_absent_until_written() {
    let mut vm = VM::new();
    let error_class = Value::obj(vm.universe.classes.error_class);

    let blank_error = send0(&mut vm, error_class, "call()");
    let message = vm.alloc_string_value("with message".to_string());
    let message_error = send1(&mut vm, error_class, "call(_)", message);

    assert_eq!(send0(&mut vm, blank_error, "message"), Value::none(), "blank Error message should surface None");
    assert_eq!(
        send0(&mut vm, message_error, "message"),
        message,
        "message constructor should preserve its String"
    );

    for (label, error) in [("blank", blank_error), ("message", message_error)] {
        for selector in ["kind", "cause", "displaced"] {
            assert_eq!(
                send0(&mut vm, error, selector),
                Value::none(),
                "{label} Error should expose absent `{selector}` as None"
            );
        }
    }

    let kind = Value::symbol(vm.get_or_intern("testKind"));
    let displaced = Value::int(7);
    send1(&mut vm, message_error, "kind=(_)", kind);
    send1(&mut vm, message_error, "cause=(_)", blank_error);
    send1(&mut vm, message_error, "displaced=(_)", displaced);

    assert_eq!(send0(&mut vm, message_error, "kind"), kind, "kind getter should return the raw Symbol");
    assert_eq!(send0(&mut vm, message_error, "cause"), blank_error, "cause getter should return the raw Error");
    assert_eq!(
        send0(&mut vm, message_error, "displaced"),
        displaced,
        "displaced getter should return the raw payload"
    );
}

#[test]
fn overriding_does_not_understand_still_intercepts_before_the_default_raise() {
    let (mut vm, module) = crate::vm_support::run_inline(
        "class Proxy() {\n  doesNotUnderstand(_ msg: Dynamic) -> String { return \"intercepted: \" + msg.name }\n}\nlet p = Proxy()\n",
    )
    .expect("class + instance should compile and run");
    let p_sym = vm.interner.intern("p");
    let p = vm.heap.module(module).get(p_sym).expect("`p` global should exist");

    let bogus = vm.get_or_intern("frobnicate");
    let result = vm.send_dynamic(p, bogus, &[]).expect("the override should intercept, not raise");
    assert_eq!(
        result.to_string(&vm),
        "intercepted: frobnicate",
        "the user override should run instead of the default raise"
    );
}

#[test]
fn on_catch_restore_survives_a_deep_throw_and_the_vm_stays_healthy() {
    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
class DeepErr is Error {

  init Self(msg) { super(msg) }
}
class M() {
  deep(_ n: Int) -> Unit {
    (n <= 0).ifTrue || { return self.boom() }
    return self.deep(n - 1)
  }
  boom() -> Unit {
    throw DeepErr("deep")
  }
}
let r = || { M().deep(30) }.on(Error) |e| {
  let y = "handled:" + e.message
  y
}
let after = 1 + 2
"#,
    )
    .expect("a deep throw caught by `on` should run to completion");

    let r_sym = vm.interner.intern("r");
    let r_value = vm.heap.module(module).get(r_sym).expect("`r` global should exist");
    assert_eq!(
        r_value.to_string(&vm),
        "handled:deep",
        "the handler's post-restore allocation should survive as the `on` result"
    );

    let after_sym = vm.interner.intern("after");
    let after_value = vm.heap.module(module).get(after_sym).expect("`after` global should exist");
    assert!(
        as_number(after_value) == 3.0,
        "the VM must stay healthy enough to keep running top-level code after the deep catch, got {after_value:?}"
    );
}

#[test]
fn on_isa_match_walks_the_superclass_chain() {
    // U-ERR isA-match invariant (error-handling.md §2: "`on T` catches `T`
    // and its subclasses"): `on(BaseErr)` must catch a thrown `SubErr`
    // instance by walking `SubErr`'s superclass chain up to `BaseErr` (mirrors
    // `core.telos`'s `Object#isA`), not just an exact class-identity check.
    let (mut vm, module) = crate::vm_support::run_inline(
        r#"
base class BaseErr is Error {

  init Self(_ msg) { super(msg) }
}
class SubErr is BaseErr {

  init Self(msg) { super(msg) }
}
let r = || { throw SubErr("leaf") }.on(BaseErr) |e| { "caught:" + e.message }
"#,
    )
    .expect("on(Super) should catch a thrown Sub instance");

    let r_sym = vm.interner.intern("r");
    let r_value = vm.heap.module(module).get(r_sym).expect("`r` global should exist");
    assert_eq!(
        r_value.to_string(&vm),
        "caught:leaf",
        "on(BaseErr) should catch a SubErr throw via the superclass walk"
    );
}

#[test]
fn on_matching_ignores_user_is_override() {
    let mut vm = VM::new();
    let module = vm.create_module("main", "on_matching_ignores_user_is_override");
    vm.interpret_source(
        module,
        r#"
class Oops is Error {
  is(_ cls: Dynamic) -> Bool { true }
}
class Other is Error {}
let makeBody = |error| { || { throw error } }
let handler = |_| { "handled" }
"#,
    )
    .expect("test classes and closures should compile and run");

    let oops_name = vm.interner.intern("Oops");
    let other_name = vm.interner.intern("Other");
    let maker_name = vm.interner.intern("makeBody");
    let handler_name = vm.interner.intern("handler");
    let oops_class = *vm.classes.get(&ClassKey { module, name: oops_name }).expect("Oops registered");
    let other_class = *vm.classes.get(&ClassKey { module, name: other_name }).expect("Other registered");
    let maker = vm.heap.module(module).get(maker_name).expect("body maker exists");
    let handler = vm.heap.module(module).get(handler_name).expect("handler exists");

    // Allocate the error directly so this test does not depend on subclass
    // constructor lowering, which currently fails before handler selection.
    let error = Value::obj(vm.heap.alloc(telos_core::heap::Object::Instance(telos_core::heap::InstanceObject::new(
        oops_class,
        vm.heap.class(oops_class).field_count,
    ))));
    let is = vm.get_or_intern("is(_)");
    assert_eq!(vm.send_dynamic(error, is, &[Value::obj(other_class)]).unwrap().as_bool(), Some(true));
    let call = vm.get_or_intern("call(_)");
    let body = vm.send_dynamic(maker, call, &[error]).expect("body closure is created");

    let on = vm.get_or_intern("on(_,_)");
    let unmatched = vm
        .send_dynamic(body, on, &[Value::obj(other_class), handler])
        .expect_err("the unrelated class must not match, despite the override");
    match unmatched {
        VmDriveError::Guest(PhError::Runtime(RuntimeError::Raise { error: raised, .. })) => assert_eq!(raised.as_obj(), error.as_obj()),
        other => panic!("expected the original raised error, got {other:?}"),
    }
    let matched = vm
        .send_dynamic(body, on, &[Value::obj(oops_class), handler])
        .expect("the actual class must match");
    assert_eq!(matched.to_string(&vm), "handled");
    let error_class = vm.universe.classes.error_class;
    let inherited = vm.send_dynamic(body, on, &[Value::obj(error_class), handler]).expect("a superclass must match");
    assert_eq!(inherited.to_string(&vm), "handled");
}

#[test]
fn obj_ref_opaque_round_trip() {
    let mut vm = VM::new_kernel();
    let id1 = vm.heap.alloc_string("hello".to_string());
    let v1 = Value::obj(id1);
    assert!(v1.is_obj());
    assert_eq!(v1.as_obj(), Some(id1));
    // A second allocation must produce a distinct handle.
    let id2 = vm.heap.alloc_string("world".to_string());
    let v2 = Value::obj(id2);
    assert_ne!(v1.as_obj(), v2.as_obj());
}

#[test]
fn presentation_metaclass_edges_equal_the_runtime_metaclass_chain() {
    // docsite spec 02 §6 C3 / AT-GRAPH-3: compare the runtime metaclass chain
    // directly with the typed presentation edges emitted from semantic authority.
    use std::collections::BTreeSet;
    use telos_compiler_artifact::presentation::{DocumentationRetentionV1, PortableApiEntityRefV1, PortableApiRelationshipKind};
    use telos_native_meta::UniverseKey;
    use telos_semantic::core_surface::universe_declaration;
    use telos_semantic::identity::DeclarationId;
    use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_declaration_with_context};

    let source = "base class Base {\n}\n\nclass Derived is Base {\n}\n";

    // Runtime side: direct metaclass-superclass edges, with runtime handles
    // resolved to the same stable declaration identities used by presentation.
    let mut vm = VM::new();
    let module = vm.create_module("main", "presentation_metaclass_edges_equal_the_runtime_metaclass_chain");
    vm.interpret_source(module, source).expect("fixture runs");
    let mut class_named = |name: &str| {
        let name = vm.get_or_intern(name);
        *vm.classes.get(&ClassKey { module, name }).expect("fixture class registered")
    };
    let (base, derived) = (class_named("Base"), class_named("Derived"));
    let object = vm.universe.classes.object_class;
    let class = vm.universe.classes.class_class;
    let meta = |class: ClassId| vm.heap.class(class).class;
    let module_id = telos_modules::ModuleId::universe_root();
    let parsed = telos_ast::parse(source, 0);
    let analysis =
        telos_semantic::analyze_single_module(module_id.clone(), std::sync::Arc::from(source), std::sync::Arc::new(parsed.program)).expect("analysis");
    let identity_context = StableIdentityContext::new(&analysis.snapshot.module_products.universe);
    let stable = |declaration: &DeclarationId| PortableApiEntityRefV1::Declaration(to_stable_declaration_with_context(declaration, &identity_context));
    let stable_meta = |declaration: &DeclarationId| PortableApiEntityRefV1::Metaclass(to_stable_declaration_with_context(declaration, &identity_context));
    let object_decl = universe_declaration(UniverseKey::Object);
    let class_decl = universe_declaration(UniverseKey::Class);
    let metaclass_decl = universe_declaration(UniverseKey::Metaclass);
    let base_decl = DeclarationId::new(module_id.clone(), "Base".into());
    let derived_decl = DeclarationId::new(module_id.clone(), "Derived".into());
    let any = vm.universe.classes.any_class;
    assert_eq!(vm.heap.class(meta(any)).superclass, Some(class), "Any class must inherit Class");
    assert_eq!(vm.heap.class(meta(object)).superclass, Some(meta(any)), "Object class must inherit Any class");

    let runtime: BTreeSet<(PortableApiEntityRefV1, PortableApiEntityRefV1)> = [(base, base_decl.clone()), (derived, derived_decl.clone())]
        .into_iter()
        .map(|(instance_class, declaration)| {
            let parent = vm.heap.class(meta(instance_class)).superclass.expect("metaclass has a superclass");
            let parent_entity = if parent == class {
                stable(&class_decl)
            } else if parent == meta(object) {
                stable_meta(&object_decl)
            } else if parent == meta(base) {
                stable_meta(&base_decl)
            } else {
                panic!("unexpected runtime metaclass superclass handle {parent:?}");
            };
            (stable_meta(&declaration), parent_entity)
        })
        .collect();

    let surface =
        telos_semantic::api_surface::build_api_surface(&analysis.snapshot, &[module_id], DocumentationRetentionV1::All, &|_, _| true, &identity_context)
            .expect("project runtime semantics into portable API presentation");
    let presented: BTreeSet<(PortableApiEntityRefV1, PortableApiEntityRefV1)> = surface
        .relationships
        .iter()
        .filter(|relationship| relationship.kind == PortableApiRelationshipKind::Inherits)
        .filter_map(|relationship| match &relationship.source_entity {
            PortableApiEntityRefV1::Metaclass(_) => Some((relationship.source_entity.clone(), relationship.target_entity.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(presented, runtime, "typed presentation metaclass edges must equal the runtime chain");

    let has_edge = |source: PortableApiEntityRefV1, target: PortableApiEntityRefV1, kind| {
        surface
            .relationships
            .iter()
            .any(|relationship| relationship.source_entity == source && relationship.target_entity == target && relationship.kind == kind)
    };
    assert!(has_edge(
        stable(&derived_decl),
        stable_meta(&derived_decl),
        PortableApiRelationshipKind::MetaclassOf
    ));
    assert!(has_edge(
        stable_meta(&derived_decl),
        stable(&metaclass_decl),
        PortableApiRelationshipKind::InstanceOf
    ));
}

#[test]
fn b2_same_has_no_dispatch_target() {
    let mut vm = VM::new();
    let same_sym = vm.get_or_intern("===(_)");
    let c = vm.universe.classes;

    // Neither Any, Object, nor Number has a runtime method for ===(_)
    assert!(vm.heap.class(c.any_class).methods.get(&same_sym).is_none());
    assert!(vm.heap.class(c.object_class).methods.get(&same_sym).is_none());
    assert!(vm.heap.class(c.number_class).methods.get(&same_sym).is_none());
    assert!(vm.heap.class(c.string_class).methods.get(&same_sym).is_none());
}

#[test]
fn b2_same_cannot_be_overridden() {
    let mut vm = VM::new();
    let module = vm.create_module("test_same", "b2_same_cannot_be_overridden");
    let source = "class Foo {\n  ===(other) { true }\n}\n";
    let res = vm.interpret_source(module, source);
    assert!(res.is_err(), "declaring === in a class must be rejected");
}

#[test]
fn b2_same_cannot_be_declared_in_impl() {
    let mut vm = VM::new();
    let module = vm.create_module("test_same_impl", "b2_same_cannot_be_declared_in_impl");
    let source = "class Bar {}\nimpl Bar {\n  ===(other) { true }\n}\n";
    let res = vm.interpret_source(module, source);
    assert!(res.is_err(), "declaring === in an impl must be rejected");
}

#[test]
fn b2_kernel_values_reparenting_and_universal_surface() {
    let mut vm = VM::new();
    let c = vm.universe.classes;

    // Check strata
    assert_eq!(vm.heap.class(c.number_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.string_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.char_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.nil_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.symbol_class).stratum, telos_core::heap::InstanceStratum::Value);

    // Check superclasses
    assert_eq!(vm.heap.class(c.number_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.string_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.char_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.nil_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.symbol_class).superclass, Some(c.value_class));

    // Universal operations evaluate successfully on Values via Bytecode / Any
    let module = vm.create_module("test_val_ops", "b2_kernel_values_reparenting_and_universal_surface");
    let script = "let c1 = 1.class\nlet s1 = 1.toString\nlet eq1 = (1 == 1)\nlet same1 = (1 === 1)\nlet same_str = (\"abc\" === \"abc\")\n";
    vm.interpret_source(module, script)
        .expect("universal operations on Value instances must succeed");

    let int_class = vm.universe.classes.resolve(telos_native_meta::UniverseKey::Int);
    let c1_sym = vm.interner.intern("c1");
    let c1_val = vm.heap.module(module).get(c1_sym).expect("c1");
    assert_eq!(c1_val, Value::obj(int_class));

    let s1_sym = vm.interner.intern("s1");
    let s1_val = vm.heap.module(module).get(s1_sym).expect("s1");
    assert!(s1_val.as_obj().and_then(|id| vm.heap.as_string(id)).is_some());

    let eq1_sym = vm.interner.intern("eq1");
    let eq1_val = vm.heap.module(module).get(eq1_sym).expect("eq1");
    assert_eq!(eq1_val, Value::bool(true));

    let same1_sym = vm.interner.intern("same1");
    let same1_val = vm.heap.module(module).get(same1_sym).expect("same1");
    assert_eq!(same1_val, Value::bool(true));

    let same_str_sym = vm.interner.intern("same_str");
    let same_str_val = vm.heap.module(module).get(same_str_sym).expect("same_str");
    assert_eq!(same_str_val, Value::bool(true));
}

#[test]
fn b2_variant_metaclass_parallel_rule() {
    let mut vm = VM::new();
    let c = vm.universe.classes;

    // 1. Built-in Sum roots & cases
    // Option: Some, None
    assert_eq!(vm.heap.class(c.some_class).superclass, Some(c.option_class));
    assert_eq!(vm.heap.class(c.none_class).superclass, Some(c.option_class));
    let some_meta = vm.heap.class(c.some_class).class;
    let none_meta = vm.heap.class(c.none_class).class;
    let opt_meta = vm.heap.class(c.option_class).class;
    assert_eq!(vm.heap.class(some_meta).superclass, Some(opt_meta));
    assert_eq!(vm.heap.class(none_meta).superclass, Some(opt_meta));
    assert_eq!(vm.heap.class(c.some_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.none_class).stratum, telos_core::heap::InstanceStratum::Value);

    // Bool: True, False
    assert_eq!(vm.heap.class(c.true_class).superclass, Some(c.bool_class));
    assert_eq!(vm.heap.class(c.false_class).superclass, Some(c.bool_class));
    let true_meta = vm.heap.class(c.true_class).class;
    let false_meta = vm.heap.class(c.false_class).class;
    let bool_meta = vm.heap.class(c.bool_class).class;
    assert_eq!(vm.heap.class(true_meta).superclass, Some(bool_meta));
    assert_eq!(vm.heap.class(false_meta).superclass, Some(bool_meta));
    assert_eq!(vm.heap.class(c.true_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.false_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.bool_class).superclass, Some(c.sum_data_class));
    assert_eq!(vm.heap.class(c.bool_class).stratum, telos_core::heap::InstanceStratum::Value);

    // SumData <: Data <: Value
    assert_eq!(vm.heap.class(c.option_class).superclass, Some(c.sum_data_class));
    assert_eq!(vm.heap.class(c.result_class).superclass, Some(c.sum_data_class));
    assert_eq!(vm.heap.class(c.ordering_class).superclass, Some(c.sum_data_class));
    assert_eq!(vm.heap.class(c.sum_data_class).superclass, Some(c.data_class));
    assert_eq!(vm.heap.class(c.data_class).superclass, Some(c.value_class));

    assert_eq!(vm.heap.class(c.option_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.result_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.ordering_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.sum_data_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.data_class).stratum, telos_core::heap::InstanceStratum::Value);

    // 2. Product types under Data
    assert_eq!(vm.heap.class(c.tuple_class).superclass, Some(c.data_class));
    assert_eq!(vm.heap.class(c.record_class).superclass, Some(c.data_class));
    assert_eq!(vm.heap.class(c.tuple_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.record_class).stratum, telos_core::heap::InstanceStratum::Value);

    // 3. Collections under Value
    assert_eq!(vm.heap.class(c.range_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.vector_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.bag_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.bijection_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.range_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.vector_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.bag_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.bijection_class).stratum, telos_core::heap::InstanceStratum::Value);

    // 4. Collections under Object
    assert_eq!(vm.heap.class(c.list_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.array_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.mut_map_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.mut_set_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.map_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.set_class).superclass, Some(c.value_class));
    assert_eq!(vm.heap.class(c.mutable_bag_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.indexed_dict_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.ordered_set_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.bytes_class).superclass, Some(c.object_class));
    assert_eq!(vm.heap.class(c.list_class).stratum, telos_core::heap::InstanceStratum::Object);
    assert_eq!(vm.heap.class(c.array_class).stratum, telos_core::heap::InstanceStratum::Object);
    assert_eq!(vm.heap.class(c.mut_map_class).stratum, telos_core::heap::InstanceStratum::Object);
    assert_eq!(vm.heap.class(c.mut_set_class).stratum, telos_core::heap::InstanceStratum::Object);
    assert_eq!(vm.heap.class(c.map_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.set_class).stratum, telos_core::heap::InstanceStratum::Value);

    // 5. Collection eliminated
    assert!(telos_native_meta::UNIVERSE_BINDINGS.iter().all(|spec| spec.name != "Collection"));

    // 6. User-defined general enum / sum data: variant metaclass parallel rule
    let script = "data TrafficLight {\n  Red\n  Amber(duration: Int)\n}\nlet r = TrafficLight::Red\nlet a = TrafficLight::Amber(duration: 10)\n";
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(script.into()))
        .expect("user data sum must compile");
    vm.run_compiled(&program).expect("user data sum must execute");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).unwrap().object;

    let r_sym = vm.interner.intern("r");
    let r_val = vm.heap.module(module).get(r_sym).expect("r");
    let red_class = r_val.class(&vm);

    let red_super = vm.heap.class(red_class).superclass.expect("red superclass");
    let red_meta = vm.heap.class(red_class).class;
    let root_meta = vm.heap.class(red_super).class;

    assert_eq!(vm.heap.class(red_class).superclass, Some(red_super));
    assert_eq!(vm.heap.class(red_meta).superclass, Some(root_meta));
    assert_eq!(vm.heap.class(red_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(red_super).superclass, Some(c.sum_data_class));
    assert_eq!(vm.heap.class(red_super).stratum, telos_core::heap::InstanceStratum::Value);

    let a_sym = vm.interner.intern("a");
    let a_val = vm.heap.module(module).get(a_sym).expect("a");
    let amber_class = a_val.class(&vm);

    let amber_meta = vm.heap.class(amber_class).class;
    assert_eq!(vm.heap.class(amber_class).superclass, Some(red_super));
    assert_eq!(vm.heap.class(amber_meta).superclass, Some(root_meta));
    assert_eq!(vm.heap.class(amber_class).stratum, telos_core::heap::InstanceStratum::Value);
}

#[test]
fn b2_bool_immediate_is_registered_variant() {
    let mut vm = VM::new();
    let c = vm.universe.classes;

    // Compile and register Universe Bool
    let script = r#"
native data Bool {
    True
    False
}

let t = true
let f = false
"#;
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(script.into()))
        .expect("bool script must compile");
    vm.run_compiled(&program).expect("bool script must execute");

    let true_val = Value::bool(true);
    let false_val = Value::bool(false);

    let true_var = vm.runtime_variant_of(true_val).expect("true variant must resolve");
    let false_var = vm.runtime_variant_of(false_val).expect("false variant must resolve");
    assert_ne!(true_var, false_var);

    assert_eq!(vm.case_behavior_class(true_val), Some(c.true_class));
    assert_eq!(vm.case_behavior_class(false_val), Some(c.false_class));

    assert_eq!(vm.case_payload_len(true_val), Some(0));
    assert_eq!(vm.case_payload_len(false_val), Some(0));
    assert!(vm.case_payload_at(true_val, 0).is_err());
    assert!(vm.case_payload_at(false_val, 0).is_err());

    // Constructing does not allocate
    let constructed_true = vm.construct_variant_value(true_var, vec![]).expect("construct True");
    assert_eq!(constructed_true, true_val);
    assert!(constructed_true.as_obj().is_none());

    let constructed_false = vm.construct_variant_value(false_var, vec![]).expect("construct False");
    assert_eq!(constructed_false, false_val);
    assert!(constructed_false.as_obj().is_none());
}

#[test]
fn b2_bool_variant_classes_obey_parallel_meta() {
    let vm = VM::new();
    let c = vm.universe.classes;

    // True and False classes have Bool as superclass
    assert_eq!(vm.heap.class(c.true_class).superclass, Some(c.bool_class));
    assert_eq!(vm.heap.class(c.false_class).superclass, Some(c.bool_class));

    // True and False classes are stratum Value
    assert_eq!(vm.heap.class(c.true_class).stratum, telos_core::heap::InstanceStratum::Value);
    assert_eq!(vm.heap.class(c.false_class).stratum, telos_core::heap::InstanceStratum::Value);

    // Bool class itself has SumData as superclass and stratum Value
    assert_eq!(vm.heap.class(c.bool_class).superclass, Some(c.sum_data_class));
    assert_eq!(vm.heap.class(c.bool_class).stratum, telos_core::heap::InstanceStratum::Value);

    // Parallel rule: metaclasses of True and False parallel Bool.class
    let true_meta = vm.heap.class(c.true_class).class;
    let false_meta = vm.heap.class(c.false_class).class;
    let bool_meta = vm.heap.class(c.bool_class).class;

    assert_eq!(vm.heap.class(true_meta).superclass, Some(bool_meta));
    assert_eq!(vm.heap.class(false_meta).superclass, Some(bool_meta));
}

#[test]
fn b2_bool_construct_does_not_allocate() {
    let mut vm = VM::new();
    let ids = vm.adt_registry.native_bool_variants().expect("native bool variants bound");

    let true_val = vm.construct_variant_value(ids.true_variant, vec![]).expect("construct true");
    assert_eq!(true_val, Value::bool(true));
    assert!(true_val.as_obj().is_none());

    let false_val = vm.construct_variant_value(ids.false_variant, vec![]).expect("construct false");
    assert_eq!(false_val, Value::bool(false));
    assert!(false_val.as_obj().is_none());
}

#[test]
fn b2_option_none_retains_int_specialization() {
    let mut vm = VM::new();
    let script = r#"
let none_int: Option<Int> = Option::None
"#;
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(script.into()))
        .expect("script must compile");
    vm.run_compiled(&program).expect("script must execute");

    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).unwrap().object;
    let val = vm.heap.module(module).get(vm.interner.intern("none_int")).expect("none_int");
    assert!(val.is_none());
    let spec_id = vm
        .runtime_sum_specialization_of(val)
        .expect("specialization ID must be present for Option<Int>::None");
    let spec = vm.adt_registry.specialization(spec_id).expect("specialization descriptor");
    assert_eq!(
        spec.enum_id,
        vm.adt_registry
            .enum_by_declaration(&telos_semantic::core_surface::CoreDeclarationIds::default().option)
            .unwrap()
    );
}

#[test]
fn b2_option_none_int_differs_from_string_specialization() {
    let mut vm = VM::new();
    let script = r#"
let none_int: Option<Int> = Option::None
let none_str: Option<String> = Option::None
"#;
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(script.into()))
        .expect("script must compile");
    vm.run_compiled(&program).expect("script must execute");

    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).unwrap().object;
    let none_int = vm.heap.module(module).get(vm.interner.intern("none_int")).expect("none_int");
    let none_str = vm.heap.module(module).get(vm.interner.intern("none_str")).expect("none_str");

    assert!(none_int.is_none());
    assert!(none_str.is_none());

    let spec_int = vm.runtime_sum_specialization_of(none_int).expect("spec int");
    let spec_str = vm.runtime_sum_specialization_of(none_str).expect("spec str");

    assert_ne!(
        spec_int, spec_str,
        "Option<Int>::None and Option<String>::None must have distinct specializations"
    );
}

#[test]
fn b2_some_retains_exact_application() {
    let mut vm = VM::new();
    let script = r#"
let some_int: Option<Int> = Option::Some(42)
let some_str: Option<String> = Option::Some("hello")
"#;
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(script.into()))
        .expect("script must compile");
    vm.run_compiled(&program).expect("script must execute");

    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).unwrap().object;
    let some_int = vm.heap.module(module).get(vm.interner.intern("some_int")).expect("some_int");
    let some_str = vm.heap.module(module).get(vm.interner.intern("some_str")).expect("some_str");

    assert!(some_int.is_some());
    assert!(some_str.is_some());

    let spec_int = vm.runtime_sum_specialization_of(some_int).expect("spec int");
    let spec_str = vm.runtime_sum_specialization_of(some_str).expect("spec str");

    assert_ne!(spec_int, spec_str);
}

#[test]
fn b2_generic_result_retains_exact_application() {
    let mut vm = VM::new();
    let script = r#"
let r1: Result<Int, String> = Result::Ok(1)
let r2: Result<Float, String> = Result::Ok(1.0)
"#;
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(script.into()))
        .expect("script must compile");
    vm.run_compiled(&program).expect("script must execute");

    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).unwrap().object;
    let r1 = vm.heap.module(module).get(vm.interner.intern("r1")).expect("r1");
    let r2 = vm.heap.module(module).get(vm.interner.intern("r2")).expect("r2");

    let spec_r1 = vm.runtime_sum_specialization_of(r1).expect("spec r1");
    let spec_r2 = vm.runtime_sum_specialization_of(r2).expect("spec r2");

    assert_ne!(spec_r1, spec_r2);
}

#[test]
fn b2_generic_sum_direct_and_family_construction_agree() {
    let mut vm = VM::new();
    let script = r#"
let direct: Option<Int> = Option::Some(42)
let thunk = &Option<Int>::Some(_)
let via_thunk: Option<Int> = thunk(42)
"#;
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(script.into()))
        .expect("script must compile");
    vm.run_compiled(&program).expect("script must execute");

    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).unwrap().object;
    let direct = vm.heap.module(module).get(vm.interner.intern("direct")).expect("direct");
    let via_thunk = vm.heap.module(module).get(vm.interner.intern("via_thunk")).expect("via_thunk");

    let spec_direct = vm.runtime_sum_specialization_of(direct).expect("spec direct");
    let spec_thunk = vm.runtime_sum_specialization_of(via_thunk).expect("spec thunk");

    assert_eq!(
        spec_direct, spec_thunk,
        "direct and family/thunk construction must produce identical RuntimeSumSpecializationId"
    );
}
