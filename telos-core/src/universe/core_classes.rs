use crate::heap::{ClassId, Heap, ObjRef};

use super::Universe;

impl Universe {
    /// Allocates and wires the kernel class tower via allocate-then-patch.
    ///
    /// Follows the seven-step order of `object-model.md` §6: allocate the 8
    /// apex rows bare, wire instance-of, wire instance-side superclasses, wire
    /// metaclass-side superclasses by the parallel rule
    /// ([ADR-0002](../../../docs/adr/accepted/0002-metaclass-tower-parallel-rule.md)),
    /// then create the remaining core classes through `make_core_class`.
    /// Step 7 (`verify_invariants`) is run by the caller ([`crate::vm::VM::new`]) once
    /// primitives are installed.
    pub fn create_core_classes(heap: &mut Heap) -> CoreClasses {
        // 1. Allocate apex rows bare (object-model.md §6 step 1).
        let any_class = heap.alloc_class(crate::heap::ClassObject::bare("Any"));
        let any_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("Any class"));
        let object_class = heap.alloc_class(crate::heap::ClassObject::bare("Object"));
        let object_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("Object class"));
        let value_class = heap.alloc_class(crate::heap::ClassObject::bare("Value"));
        let value_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("Value class"));
        let data_class = heap.alloc_class(crate::heap::ClassObject::bare("Data"));
        let data_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("Data class"));
        let sum_data_class = heap.alloc_class(crate::heap::ClassObject::bare("SumData"));
        let sum_data_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("SumData class"));
        let behavior_class = heap.alloc_class(crate::heap::ClassObject::bare("Behavior"));
        let behavior_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("Behavior class"));
        let class_class = heap.alloc_class(crate::heap::ClassObject::bare("Class"));
        let class_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("Class class"));
        let metaclass_class = heap.alloc_class(crate::heap::ClassObject::bare("Metaclass"));
        let metaclass_metaclass = heap.alloc_class(crate::heap::ClassObject::bare("Metaclass class"));

        // 2. Wire instance-of (§6 step 2): every metaclass is an instance of
        //    Metaclass; Metaclass itself is an instance of Metaclass class,
        //    closing the loop; each ordinary class is an instance of its own
        //    metaclass.
        heap.class_mut(any_metaclass).class = metaclass_class;
        heap.class_mut(object_metaclass).class = metaclass_class;
        heap.class_mut(value_metaclass).class = metaclass_class;
        heap.class_mut(data_metaclass).class = metaclass_class;
        heap.class_mut(sum_data_metaclass).class = metaclass_class;
        heap.class_mut(behavior_metaclass).class = metaclass_class;
        heap.class_mut(class_metaclass).class = metaclass_class;
        heap.class_mut(metaclass_metaclass).class = metaclass_class;
        heap.class_mut(metaclass_class).class = metaclass_metaclass;
        heap.class_mut(any_class).class = any_metaclass;
        heap.class_mut(object_class).class = object_metaclass;
        heap.class_mut(value_class).class = value_metaclass;
        heap.class_mut(data_class).class = data_metaclass;
        heap.class_mut(sum_data_class).class = sum_data_metaclass;
        heap.class_mut(behavior_class).class = behavior_metaclass;
        heap.class_mut(class_class).class = class_metaclass;

        // 3. Wire instance-side superclasses (§6 step 3).
        heap.class_mut(any_class).superclass = None;
        heap.class_mut(object_class).superclass = Some(any_class);
        heap.class_mut(value_class).superclass = Some(any_class);
        heap.class_mut(data_class).superclass = Some(value_class);
        heap.class_mut(sum_data_class).superclass = Some(data_class);
        heap.class_mut(behavior_class).superclass = Some(object_class);
        heap.class_mut(class_class).superclass = Some(behavior_class);
        heap.class_mut(metaclass_class).superclass = Some(behavior_class);

        // 4. Wire metaclass-side superclasses:
        //    Root exception (B2-META-01): Any.class.superclass == Class.
        //    Parallel rule (B2-META-02): (X class).superclass == (X.superclass) class.
        heap.class_mut(any_metaclass).superclass = Some(class_class);
        heap.class_mut(object_metaclass).superclass = Some(any_metaclass);
        heap.class_mut(value_metaclass).superclass = Some(any_metaclass);
        heap.class_mut(data_metaclass).superclass = Some(value_metaclass);
        heap.class_mut(sum_data_metaclass).superclass = Some(data_metaclass);
        heap.class_mut(behavior_metaclass).superclass = Some(object_metaclass);
        heap.class_mut(class_metaclass).superclass = Some(behavior_metaclass);
        heap.class_mut(metaclass_metaclass).superclass = Some(behavior_metaclass);

        // Wire strata and abstract flags (B2-STRATUM-01, B2-STRATUM-02).
        use crate::heap::InstanceStratum;
        heap.class_mut(any_class).stratum = InstanceStratum::Universal;
        heap.class_mut(object_class).stratum = InstanceStratum::Object;
        heap.class_mut(value_class).stratum = InstanceStratum::Value;
        heap.class_mut(data_class).stratum = InstanceStratum::Value;
        heap.class_mut(sum_data_class).stratum = InstanceStratum::Value;
        heap.class_mut(behavior_class).stratum = InstanceStratum::Object;
        heap.class_mut(class_class).stratum = InstanceStratum::Object;
        heap.class_mut(metaclass_class).stratum = InstanceStratum::Object;

        heap.class_mut(any_class).is_abstract = true;
        heap.class_mut(value_class).is_abstract = true;
        heap.class_mut(data_class).is_abstract = true;
        heap.class_mut(sum_data_class).is_abstract = true;

        // These bootstrapped roots are used as parents before their source
        // declarations have executed. Keep their explicit base policy active
        // from VM construction through Universe initialization.
        for class in [any_class, object_class, value_class, data_class, sum_data_class, behavior_class, class_class] {
            let metaclass = heap.class(class).class;
            heap.class_mut(class).is_base = true;
            heap.class_mut(metaclass).is_base = true;
        }

        // 5. The remaining core classes, each with its own metaclass wired by
        //    the same parallel rule (§6 step 5).
        let number_class = make_core_class(heap, "Number", value_class, metaclass_class);
        let int_class = make_core_class(heap, "Int", number_class, metaclass_class);
        let float_class = make_core_class(heap, "Float", number_class, metaclass_class);
        heap.class_mut(number_class).is_abstract = true;
        heap.class_mut(number_class).is_base = true;
        let number_metaclass = heap.class(number_class).class;
        heap.class_mut(number_metaclass).is_base = true;
        heap.class_mut(behavior_class).is_abstract = true;
        let string_class = make_core_class(heap, "String", value_class, metaclass_class);
        let char_class = make_core_class(heap, "Char", value_class, metaclass_class);
        let nil_class = make_core_class(heap, "Nil", value_class, metaclass_class);
        let bool_class = make_core_class(heap, "Bool", sum_data_class, metaclass_class);
        heap.class_mut(bool_class).is_abstract = true;
        // The boolean tower (ADR-0004): `Bool` is abstract — no value is ever
        // *directly* an instance of it. Its two concrete singleton subclasses,
        // `True` and `False`, are the surface classes of the `true`/`false`
        // immediates (`Value::class`, value.rs), so `true.class == True` and
        // `false.class == False`. The six sacred control-flow selectors
        // (`not`/`and`/`or`/`ifTrue`/`ifFalse`/`ifTrue:ifFalse:`) stay as native
        // primitives on `Bool` and are reached by inheritance (see
        // `floor-census.md` §2.6/§5; ADR-0004 dispatches by class, and walking
        // `True`/`False` to their shared parent *is* dispatch by class).
        let true_class = make_core_class(heap, "True", bool_class, metaclass_class);
        let false_class = make_core_class(heap, "False", bool_class, metaclass_class);
        // Callable surface (callables spec §1): `Function` is abstract;
        // executable callable values are its sealed concrete descendants.
        // `Method` is a reified dispatch object under `Object`, not a
        // Function descendant.
        let function_class = make_core_class(heap, "Function", object_class, metaclass_class);
        heap.class_mut(function_class).is_abstract = true;
        heap.class_mut(function_class).is_base = true;
        let function_metaclass = heap.class(function_class).class;
        heap.class_mut(function_metaclass).is_base = true;
        let closure_class = make_core_class(heap, "Closure", function_class, metaclass_class);
        let bound_method_class = make_core_class(heap, "BoundMethod", function_class, metaclass_class);
        let family_class = make_core_class(heap, "Family", function_class, metaclass_class);
        let unbound_family_class = make_core_class(heap, "UnboundFamily", object_class, metaclass_class);
        let associated_family_class = make_core_class(heap, "AssociatedFamily", function_class, metaclass_class);
        let method_family_class = make_core_class(heap, "MethodFamily", object_class, metaclass_class);
        let bound_method_family_class = make_core_class(heap, "BoundMethodFamily", function_class, metaclass_class);
        let method_class = make_core_class(heap, "Method", object_class, metaclass_class);
        let symbol_class = make_core_class(heap, "Symbol", value_class, metaclass_class);
        let selector_pattern_class = make_core_class(heap, "SelectorPattern", data_class, metaclass_class);
        let module_class = make_core_class(heap, "Module", object_class, metaclass_class);
        // `Module` is a declared `base` class (`Package is Module`); seed its policy.
        heap.class_mut(module_class).is_base = true;
        let module_metaclass = heap.class(module_class).class;
        heap.class_mut(module_metaclass).is_base = true;
        let system_class = make_core_class(heap, "System", object_class, metaclass_class);

        // Option is the language declaration/root runtime class.
        // Some and None are runtime case behavior classes for the canonical
        // Option variants. They are not independent semantic declarations.
        let option_class = make_core_class(heap, "Option", sum_data_class, metaclass_class);
        heap.class_mut(option_class).is_abstract = true;
        let some_class = make_core_class(heap, "Some", option_class, metaclass_class);
        let none_class = make_core_class(heap, "None", option_class, metaclass_class);
        let result_class = make_core_class(heap, "Result", sum_data_class, metaclass_class);
        heap.class_mut(result_class).is_abstract = true;
        let ordering_class = make_core_class(heap, "Ordering", sum_data_class, metaclass_class);

        // Kernel collections (Buildwork B2):
        // `List`, `Array`, `Slice`, `Buffer`, `Map`, `Set`, `MutableBag`,
        // `IndexedDict`, `OrderedSet`, `Bytes` sit under `Object`.
        // `Vector`, `Bag`, `Bijection`, `Range` sit under `Value`.
        // `Tuple`, `Record`, `Pack` sit under `Data` (under `Value`).
        // `Collection` is eliminated.
        let list_class = make_core_class(heap, "List", object_class, metaclass_class);
        let array_class = make_core_class(heap, "Array", object_class, metaclass_class);
        let vector_class = make_core_class(heap, "Vector", value_class, metaclass_class);
        let slice_class = make_core_class(heap, "Slice", object_class, metaclass_class);
        let buffer_class = make_core_class(heap, "Buffer", object_class, metaclass_class);
        let bounded_storage_class = make_core_class(heap, "BoundedStorage", object_class, metaclass_class);
        let frozen_storage_class = make_core_class(heap, "FrozenStorage", value_class, metaclass_class);

        let mut_map_class = make_core_class(heap, "MutMap", object_class, metaclass_class);
        let mut_set_class = make_core_class(heap, "MutSet", object_class, metaclass_class);
        let map_class = make_core_class(heap, "Map", value_class, metaclass_class);
        let set_class = make_core_class(heap, "Set", value_class, metaclass_class);
        let map_iter_class = make_core_class(heap, "MapIter", object_class, metaclass_class);
        let set_iter_class = make_core_class(heap, "SetIter", object_class, metaclass_class);
        let mutable_bag_class = make_core_class(heap, "MutableBag", object_class, metaclass_class);
        let indexed_dict_class = make_core_class(heap, "IndexedDict", object_class, metaclass_class);
        let ordered_set_class = make_core_class(heap, "OrderedSet", object_class, metaclass_class);
        let bag_class = make_core_class(heap, "Bag", value_class, metaclass_class);
        let bijection_class = make_core_class(heap, "Bijection", value_class, metaclass_class);

        let tuple_class = make_core_class(heap, "Tuple", data_class, metaclass_class);
        let record_class = make_core_class(heap, "Record", data_class, metaclass_class);

        let range_class = make_core_class(heap, "Range", value_class, metaclass_class);

        let bytes_class = make_core_class(heap, "Bytes", object_class, metaclass_class);

        // `Error` root + `MessageNotUnderstood < Error` (U-CORE-6, ADR-0008):
        // the minimal reification slice of the surface error hierarchy. Like
        // `Message`, both are ordinary fixed-slot `InstanceObject`s stamped in
        // `VM::new`'s Phase E rather than given a `.telos` field layout (avoids
        // the compiler's read-before-write check on a getter that only reads
        // `_message`, never assigns it). `error_class` must be created before
        // `message_not_understood_class` since the latter's superclass is the
        // former (mirrors the `Option → Some/None` ordering above).
        let error_class = make_core_class(heap, "Error", object_class, metaclass_class);
        let message_not_understood_class = make_core_class(heap, "MessageNotUnderstood", error_class, metaclass_class);
        // `Error` is a declared `base` root of the surface error hierarchy and
        // parents source classes; seed its policy like the other base roots.
        heap.class_mut(error_class).is_base = true;
        let error_metaclass = heap.class(error_class).class;
        heap.class_mut(error_metaclass).is_base = true;

        // `Fiber` (ADR-0030, U-FIBER): the sole concurrency primitive, a
        // native `Object::Fiber` heap variant (D2 — no `Value::Fiber` arm),
        // mirroring how `List` sits directly under `Object`.
        // `CannotYieldAcrossNativeFrame < Error`: the restricted-yield guard's
        // catchable error (D-FIB-1) — a `yield` attempted across a re-entrant
        // native frame (e.g. under `.each { }`'s `block_call`) raises this
        // instead of corrupting the suspended position (ADR-0030 §4).
        let fiber_class = make_core_class(heap, "Fiber", object_class, metaclass_class);
        let cannot_yield_across_native_frame_class = make_core_class(heap, "CannotYieldAcrossNativeFrame", error_class, metaclass_class);

        // `Family` (selectors.md §3, ADR-0047): the callable value an `&`
        // callable reference produces, a native `Object::Family` heap
        // variant (no `Value::Family` arm) sitting directly under `Object`,
        // mirroring `Fiber`/`List`.
        let resource_class = make_core_class(heap, "Resource", object_class, metaclass_class);
        // `Resource` is a declared `base` class parenting source classes
        // (`BytesReader`, `BufferedWriter`, ...); seed its policy.
        heap.class_mut(resource_class).is_base = true;
        let resource_metaclass = heap.class(resource_class).class;
        heap.class_mut(resource_metaclass).is_base = true;
        let use_after_close_error_class = make_core_class(heap, "UseAfterCloseError", error_class, metaclass_class);

        let package_class = make_core_class(heap, "Package", module_class, metaclass_class);
        let project_class = make_core_class(heap, "Project", object_class, metaclass_class);

        let project_manifest_class = make_core_class(heap, "ProjectManifest", object_class, metaclass_class);
        let package_info_class = make_core_class(heap, "PackageInfo", object_class, metaclass_class);
        let package_author_class = make_core_class(heap, "PackageAuthor", object_class, metaclass_class);
        let package_requirement_class = make_core_class(heap, "PackageRequirement", object_class, metaclass_class);
        let resolved_project_dependency_class = make_core_class(heap, "ResolvedProjectDependency", object_class, metaclass_class);
        let module_dependency_class = make_core_class(heap, "ModuleDependency", object_class, metaclass_class);
        let export_table_class = make_core_class(heap, "ExportTable", object_class, metaclass_class);
        let export_class = make_core_class(heap, "Export", object_class, metaclass_class);
        let export_kind_class = make_core_class(heap, "ExportKind", object_class, metaclass_class);
        let child_module_table_class = make_core_class(heap, "ChildModuleTable", object_class, metaclass_class);
        let module_identity_class = make_core_class(heap, "ModuleIdentity", object_class, metaclass_class);
        let package_identity_class = make_core_class(heap, "PackageIdentity", object_class, metaclass_class);
        let project_identity_class = make_core_class(heap, "ProjectIdentity", object_class, metaclass_class);
        let dynamic_method_view_class = make_core_class(heap, "DynamicMethodView", object_class, metaclass_class);
        let type_argument_view_class = make_core_class(heap, "TypeArgumentView", object_class, metaclass_class);
        let type_descriptor_view_class = make_core_class(heap, "TypeDescriptorView", object_class, metaclass_class);
        let dynamic_method_class = make_core_class(heap, "DynamicMethod", object_class, metaclass_class);
        let dynamic_route_class = make_core_class(heap, "DynamicRoute", object_class, metaclass_class);
        let debug_formatter_class = make_core_class(heap, "DebugFormatter", object_class, metaclass_class);
        let debug_struct_class = make_core_class(heap, "DebugStruct", object_class, metaclass_class);
        let debug_tuple_class = make_core_class(heap, "DebugTuple", object_class, metaclass_class);
        let debug_list_class = make_core_class(heap, "DebugList", object_class, metaclass_class);
        let debug_map_class = make_core_class(heap, "DebugMap", object_class, metaclass_class);
        let debug_set_class = make_core_class(heap, "DebugSet", object_class, metaclass_class);

        let res = CoreClasses {
            any_class,
            object_class,
            value_class,
            data_class,
            sum_data_class,
            behavior_class,
            class_class,
            metaclass_class,
            number_class,
            int_class,
            float_class,
            string_class,
            char_class,
            nil_class,
            bool_class,
            true_class,
            false_class,
            method_class,
            function_class,
            closure_class,
            bound_method_class,
            method_family_class,
            bound_method_family_class,
            symbol_class,
            selector_pattern_class,
            module_class,
            package_class,
            project_class,
            system_class,
            option_class,
            some_class,
            none_class,
            result_class,
            ordering_class,
            list_class,
            array_class,
            vector_class,
            slice_class,
            buffer_class,
            bounded_storage_class,
            frozen_storage_class,
            mut_map_class,
            mut_set_class,
            map_class,
            set_class,
            map_iter_class,
            set_iter_class,
            mutable_bag_class,
            indexed_dict_class,
            ordered_set_class,
            bag_class,
            bijection_class,
            tuple_class,
            record_class,
            range_class,
            bytes_class,
            error_class,
            message_not_understood_class,
            fiber_class,
            cannot_yield_across_native_frame_class,
            family_class,
            unbound_family_class,
            associated_family_class,
            resource_class,
            use_after_close_error_class,
            project_manifest_class,
            package_info_class,
            package_author_class,
            package_requirement_class,
            resolved_project_dependency_class,
            module_dependency_class,
            export_table_class,
            export_class,
            export_kind_class,
            child_module_table_class,
            module_identity_class,
            package_identity_class,
            project_identity_class,
            dynamic_method_view_class,
            type_argument_view_class,
            type_descriptor_view_class,
            dynamic_method_class,
            dynamic_route_class,
            debug_formatter_class,
            debug_struct_class,
            debug_tuple_class,
            debug_list_class,
            debug_map_class,
            debug_set_class,
        };

        // Apply canonical instance-side relations after allocation. The
        // construction order above supplies dependency-safe class IDs; this
        // catalog pass owns the final graph and mirrors each edge onto the
        // corresponding metaclass according to the parallel rule.
        for relation in telos_native_meta::UNIVERSE_CLASS_RELATIONS {
            let class = res.resolve(relation.class);
            let superclass = relation.superclass.map(|key| res.resolve(key));
            heap.class_mut(class).superclass = superclass;
            if relation.class != telos_native_meta::UniverseKey::Any {
                let metaclass = heap.class(class).class;
                let metaclass_superclass = superclass.map(|parent| heap.class(parent).class);
                heap.class_mut(metaclass).superclass = metaclass_superclass;
            }
        }

        // Mark native representation classes that cannot be allocated via generic InstanceObject::new (new_).
        let native_repr_classes = [
            res.number_class,
            res.int_class,
            res.float_class,
            res.string_class,
            res.nil_class,
            res.bool_class,
            res.true_class,
            res.false_class,
            res.symbol_class,
            res.selector_pattern_class,
            res.list_class,
            res.array_class,
            res.vector_class,
            res.slice_class,
            res.buffer_class,
            res.bounded_storage_class,
            res.frozen_storage_class,
            res.mut_map_class,
            res.mut_set_class,
            res.map_class,
            res.set_class,
            res.map_iter_class,
            res.set_iter_class,
            res.mutable_bag_class,
            res.indexed_dict_class,
            res.ordered_set_class,
            res.bag_class,
            res.bijection_class,
            res.tuple_class,
            res.record_class,
            res.range_class,
            res.bytes_class,
            res.fiber_class,
            res.method_class,
            res.module_class,
            res.package_class,
            res.project_class,
            res.closure_class,
            res.bound_method_class,
            res.method_family_class,
            res.bound_method_family_class,
            res.function_class,
            res.family_class,
            res.unbound_family_class,
            res.associated_family_class,
            res.class_class,
            res.behavior_class,
            res.metaclass_class,
            res.system_class,
            res.option_class,
            res.some_class,
            res.none_class,
            res.result_class,
            res.ordering_class,
            res.project_manifest_class,
            res.package_info_class,
            res.package_author_class,
            res.package_requirement_class,
            res.resolved_project_dependency_class,
            res.module_dependency_class,
            res.export_table_class,
            res.export_class,
            res.export_kind_class,
            res.child_module_table_class,
            res.module_identity_class,
            res.package_identity_class,
            res.project_identity_class,
            res.dynamic_method_view_class,
            res.type_argument_view_class,
            res.type_descriptor_view_class,
            res.dynamic_method_class,
            res.dynamic_route_class,
            res.debug_formatter_class,
            res.debug_struct_class,
            res.debug_tuple_class,
            res.debug_list_class,
            res.debug_map_class,
            res.debug_set_class,
        ];
        for cid in native_repr_classes {
            heap.class_mut(cid).native_repr = true;
        }

        res
    }
}

/// Allocates a class and its companion metaclass, wiring the parallel rule.
pub(crate) fn make_class_pair(heap: &mut Heap, name: &str, superclass: ClassId, metaclass_class: ClassId, stratum: crate::heap::InstanceStratum) -> ClassId {
    let metaclass_superclass = heap.class(superclass).class;

    let metaclass = heap.alloc_class(crate::heap::ClassObject::bare(&format!("{name} class")));
    {
        let meta = heap.class_mut(metaclass);
        meta.class = metaclass_class;
        meta.superclass = Some(metaclass_superclass);
        meta.stratum = crate::heap::InstanceStratum::Object;
    }
    let class = heap.alloc_class(crate::heap::ClassObject::bare(name));
    {
        let class_ref = heap.class_mut(class);
        class_ref.class = metaclass;
        class_ref.superclass = Some(superclass);
        class_ref.stratum = stratum;
    }
    class
}

/// Allocates a core class `name` (with its own metaclass) and wires it.
///
/// The metaclass `"{name} class"` is an instance of `metaclass_class` with
/// superclass `superclass.class` (the parallel rule,
/// [ADR-0002](../../../docs/adr/accepted/0002-metaclass-tower-parallel-rule.md)); the
/// class itself is an instance of that metaclass with the given
/// `superclass`. `superclass` must already have its `class` link wired.
pub(crate) fn make_core_class(heap: &mut Heap, name: &str, superclass: ClassId, metaclass_class: ClassId) -> ClassId {
    let super_stratum = heap.class(superclass).stratum;
    let stratum = match super_stratum {
        crate::heap::InstanceStratum::Value => crate::heap::InstanceStratum::Value,
        _ => crate::heap::InstanceStratum::Object,
    };
    make_class_pair(heap, name, superclass, metaclass_class, stratum)
}

/// Handles to the bootstrapped kernel classes and their metaclasses.
#[derive(Debug, Clone, Copy)]
pub struct CoreClasses {
    /// The universal root class, `Any`.
    pub any_class: ClassId,
    /// The root class of the object stratum, `Object`.
    pub object_class: ClassId,
    /// The root class of the value stratum, `Value`.
    pub value_class: ClassId,
    /// The root class of product data, `Data`.
    pub data_class: ClassId,
    /// The root class of sum data, `SumData`.
    pub sum_data_class: ClassId,
    /// `Behavior`, the shared abstract superclass of `Class` and `Metaclass`
    /// ([ADR-0003](../../../docs/adr/accepted/0003-introduce-behavior-kernel-class.md)).
    pub behavior_class: ClassId,
    /// `Class`, the class of every ordinary class.
    pub class_class: ClassId,
    /// `Metaclass`, the class of every metaclass (instance of `Metaclass class`).
    pub metaclass_class: ClassId,
    /// `Number`.
    pub number_class: ClassId,
    /// `Int`.
    pub int_class: ClassId,
    /// `Float`.
    pub float_class: ClassId,
    /// `String`.
    pub string_class: ClassId,
    /// `Char`.
    pub char_class: ClassId,
    /// `Nil`.
    pub nil_class: ClassId,
    /// `Bool`, the abstract boolean superclass
    /// ([ADR-0004](../../../docs/adr/accepted/0004-boolean-as-abstract-bool-with-true-false.md)). No value is ever a
    /// direct instance of it; it holds the six sacred control-flow primitives
    /// that [`Self::true_class`]/[`Self::false_class`] inherit.
    pub bool_class: ClassId,
    /// `True`, the concrete singleton subclass of [`Self::bool_class`] whose sole
    /// inhabitant is the `true` immediate
    /// ([ADR-0004](../../../docs/adr/accepted/0004-boolean-as-abstract-bool-with-true-false.md)). Selected by
    /// [`Value::class`](crate::value::Value::class), so `true.class == True`.
    pub true_class: ClassId,
    /// `False`, the concrete singleton subclass of [`Self::bool_class`] whose sole
    /// inhabitant is the `false` immediate
    /// ([ADR-0004](../../../docs/adr/accepted/0004-boolean-as-abstract-bool-with-true-false.md)). Selected by
    /// [`Value::class`](crate::value::Value::class), so `false.class == False`.
    pub false_class: ClassId,
    /// `Method`.
    pub method_class: ClassId,
    /// `Function`.
    pub function_class: ClassId,
    /// `Closure`.
    pub closure_class: ClassId,
    /// `BoundMethod`.
    pub bound_method_class: ClassId,
    /// `MethodFamily`, an immutable captured selector-pattern snapshot.
    pub method_family_class: ClassId,
    /// `BoundMethodFamily`, a Function-like captured snapshot bound to a receiver.
    pub bound_method_family_class: ClassId,
    /// `Symbol`.
    pub symbol_class: ClassId,
    /// `SelectorPattern`, the runtime class of structural selector patterns.
    pub selector_pattern_class: ClassId,
    /// `Module`.
    pub module_class: ClassId,
    /// `Package < Module`.
    pub package_class: ClassId,
    /// `Project < Package`; a project root object is simultaneously its root package.
    pub project_class: ClassId,
    /// `System`.
    pub system_class: ClassId,
    /// `Option`, the abstract absence type
    /// ([ADR-0007](../../../docs/adr/accepted/0007-option-some-none.md)); superclass of
    /// `Some` and `None`, and holder of the `match(some:none:)` eliminator.
    pub option_class: ClassId,
    /// `Some`, the final immediate present-value `Option` variant.
    pub some_class: ClassId,
    /// `None`, the final immediate absent-value `Option` variant.
    pub none_class: ClassId,
    /// `Result`, the canonical success/error ADT root.
    pub result_class: ClassId,
    /// `Ordering`, the canonical four-state comparison ADT root.
    pub ordering_class: ClassId,
    /// `List`, the native array-backed kernel list
    /// ([ADR-0020](../../../docs/adr/accepted/0020-kernel-list-native-array-protocol.md)).
    /// A dedicated [`crate::heap::Object::List`] heap variant, not an
    /// `InstanceObject` — see [`crate::heap::ListObject`].
    pub list_class: ClassId,
    /// `Array`, the native fixed-extent kernel array.
    pub array_class: ClassId,
    /// `Vector`, immutable storage with static dimension identity.
    pub vector_class: ClassId,
    /// `Slice`, a read-only view over an owner-rooted collection range.
    pub slice_class: ClassId,
    /// `Buffer`, bounded mutable construction storage.
    pub buffer_class: ClassId,
    /// Internal fixed-capacity mutable storage.
    pub bounded_storage_class: ClassId,
    /// Internal immutable runtime-sized storage.
    pub frozen_storage_class: ClassId,
    /// `Map`, the native insertion-ordered hash map
    /// ([ADR-0032](../../../docs/adr/accepted/0032-collections-representation-and-literals.md) §1,
    /// [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)).
    /// A dedicated [`crate::heap::Object::MutMap`] heap variant over
    /// [`crate::heap::MapObject`] — mutable, so it inherits identity
    /// `Object#hash` and is not a valid `Map`/`Set` key (Q5).
    pub mut_map_class: ClassId,
    /// `Set`, the native hash set — a keys-only [`Self::mut_map_class`] sibling
    /// sharing [`crate::heap::MapObject`]'s backing struct (DEC-CT-B), reached
    /// through the distinct [`crate::heap::Object::MutSet`] heap variant.
    pub mut_set_class: ClassId,
    /// `Map`, the persistent immutable hash map over a persistent hash trie and
    /// encounter-order index.
    pub map_class: ClassId,
    /// `Set`, the persistent immutable hash set over a persistent hash trie and
    /// encounter-order index.
    pub set_class: ClassId,
    /// `MapIter`, the native encounter-order cursor over a persistent `Map`.
    pub map_iter_class: ClassId,
    /// `SetIter`, the native encounter-order cursor over a persistent `Set`.
    pub set_iter_class: ClassId,
    /// `MutableBag`, a mutable exact-multiplicity hash collection.
    pub mutable_bag_class: ClassId,
    /// `IndexedDict`, a mutable ordered mapping with explicit positional access.
    pub indexed_dict_class: ClassId,
    /// `OrderedSet`, a mutable unique collection whose order is semantic.
    pub ordered_set_class: ClassId,
    /// `Bag`, a persistent immutable multiset backed by persistent hash trie.
    pub bag_class: ClassId,
    /// `Bijection`, a persistent bidirectional mapping backed by dual persistent hash tries.
    pub bijection_class: ClassId,
    /// `Tuple`, the native fixed-arity immutable product
    /// ([ADR-0032](../../../docs/adr/accepted/0032-collections-representation-and-literals.md) §1,
    /// [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)).
    /// A dedicated [`crate::heap::Object::Tuple`] heap variant over
    /// [`crate::heap::TupleObject`] — immutable, so it value-hashes and is a
    /// valid `Map`/`Set` key (Q5).
    pub tuple_class: ClassId,
    /// `Record`, the immutable labeled product representation.
    pub record_class: ClassId,
    /// `Range`, the native bounds descriptor
    /// ([ADR-0032](../../../docs/adr/accepted/0032-collections-representation-and-literals.md) §1,
    /// [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)).
    /// A dedicated [`crate::heap::Object::Range`] heap variant over
    /// [`crate::heap::RangeObject`] — optional lower/upper bounds plus upper
    /// inclusion. Progression and equality semantics are deferred.
    pub range_class: ClassId,
    /// `Bytes`, the native fixed-length mutable octet buffer
    /// ([PDR-0011](../../../docs/decisions/0011-admit-bytes-native-octet-buffer.md)).
    /// A dedicated [`crate::heap::Object::Bytes`] heap variant over
    /// [`crate::heap::BytesObject`] — `Box<[u8]>`, length fixed at
    /// construction. Mutable ⇒ identity hash, **not** a valid `Map`/`Set`
    /// key (collection-protocol law 4); `toTuple` is the immutable escape
    /// hatch.
    pub bytes_class: ClassId,
    /// `Error`, the raisable root of the surface error hierarchy
    /// ([ADR-0008](../../../docs/adr/accepted/0008-layered-exceptions-and-result.md),
    /// U-CORE-6). Holds one field (`_message`, slot 0) and the native
    /// `message`/`raise` primitives; `raise` initiates the unified unwind's
    /// `Raise` payload ([`crate::error::RuntimeError::Raise`]). Only `Error`
    /// and its subclasses respond to `raise`.
    pub error_class: ClassId,
    /// `MessageNotUnderstood`, the sole surface subclass of
    /// [`Self::error_class`] this unit reifies — raised by the default
    /// `doesNotUnderstand(_:)` handler
    /// ([`crate::primitive::object::object_does_not_understand`])
    /// on a genuine dispatch miss (method-lookup.md §2, ADR-0012, U-CORE-6).
    /// Adds one field beyond `Error`'s `_message`: `_reifiedMessage` (slot 1),
    /// the reified `Message<A, R>` that missed (`crate::vm::message`).
    pub message_not_understood_class: ClassId,
    /// `Fiber`, the sole concurrency primitive
    /// ([ADR-0030](../../../docs/adr/accepted/0030-fibers-and-futures-cooperative-concurrency.md)).
    /// A dedicated [`crate::heap::Object::Fiber`] heap variant — see
    /// [`crate::heap::FiberObject`] — not an `InstanceObject`.
    pub fiber_class: ClassId,
    /// `CannotYieldAcrossNativeFrame`, the catchable error the restricted-yield
    /// guard raises when a `Fiber#yield` is attempted across a re-entrant
    /// native frame (ADR-0030 §4, D-FIB-1). A direct subclass of
    /// [`Self::error_class`].
    pub cannot_yield_across_native_frame_class: ClassId,
    /// `Family`, the callable value an `&` callable reference produces
    /// (selectors.md §3, [ADR-0047](../../../docs/adr/accepted/0047-amend-floor-admit-family-call-router.md)).
    /// Backed by [`crate::heap::Object::Family`] — no `Value::Family` arm.
    pub family_class: ClassId,
    pub unbound_family_class: ClassId,
    pub associated_family_class: ClassId,
    /// `Resource`, kernel disposable handle base class.
    pub resource_class: ClassId,
    /// `UseAfterCloseError`, error raised when acting on closed resource.
    pub use_after_close_error_class: ClassId,
    /// `ProjectManifest`.
    pub project_manifest_class: ClassId,
    /// `PackageInfo`.
    pub package_info_class: ClassId,
    /// `PackageAuthor`.
    pub package_author_class: ClassId,
    /// `PackageRequirement`.
    pub package_requirement_class: ClassId,
    /// `ResolvedProjectDependency`.
    pub resolved_project_dependency_class: ClassId,
    /// `ModuleDependency`.
    pub module_dependency_class: ClassId,
    /// `ExportTable`.
    pub export_table_class: ClassId,
    pub debug_formatter_class: ClassId,
    pub debug_struct_class: ClassId,
    pub debug_tuple_class: ClassId,
    pub debug_list_class: ClassId,
    pub debug_map_class: ClassId,
    pub debug_set_class: ClassId,
    /// `Export`.
    pub export_class: ClassId,
    /// `ExportKind`.
    pub export_kind_class: ClassId,
    /// `ChildModuleTable`.
    pub child_module_table_class: ClassId,
    /// `ModuleIdentity`.
    pub module_identity_class: ClassId,
    /// `PackageIdentity`.
    pub package_identity_class: ClassId,
    /// `ProjectIdentity`.
    pub project_identity_class: ClassId,
    /// `DynamicMethodView` (native route-reflection class).
    pub dynamic_method_view_class: ClassId,
    /// `TypeArgumentView` (native route-reflection class).
    pub type_argument_view_class: ClassId,
    /// `TypeDescriptorView` (native route-reflection class).
    pub type_descriptor_view_class: ClassId,
    /// `DynamicMethod` (native route-reflection class).
    pub dynamic_method_class: ClassId,
    /// `DynamicRoute` (native route-reflection class).
    pub dynamic_route_class: ClassId,
}

impl CoreClasses {
    /// Exhaustively resolves a [`telos_native_meta::UniverseKey`] to its runtime [`ClassId`].
    pub fn resolve(&self, key: telos_native_meta::UniverseKey) -> ClassId {
        use telos_native_meta::UniverseKey;
        match key {
            UniverseKey::Any => self.any_class,
            UniverseKey::Object => self.object_class,
            UniverseKey::Value => self.value_class,
            UniverseKey::Data => self.data_class,
            UniverseKey::SumData => self.sum_data_class,
            UniverseKey::Behavior => self.behavior_class,
            UniverseKey::Class => self.class_class,
            UniverseKey::Metaclass => self.metaclass_class,
            UniverseKey::Number => self.number_class,
            UniverseKey::Int => self.int_class,
            UniverseKey::Float => self.float_class,
            UniverseKey::String => self.string_class,
            UniverseKey::Char => self.char_class,
            UniverseKey::Nil => self.nil_class,
            UniverseKey::Bool => self.bool_class,
            UniverseKey::True => self.true_class,
            UniverseKey::False => self.false_class,
            UniverseKey::Symbol => self.symbol_class,
            UniverseKey::Selector => panic!("source-owned Universe data Selector has no primordial class slot"),
            UniverseKey::SelectorBase => panic!("source-owned Universe data SelectorBase has no primordial class slot"),
            UniverseKey::SelectorKind => panic!("source-owned Universe data SelectorKind has no primordial class slot"),
            UniverseKey::SelectorSlot => panic!("source-owned Universe data SelectorSlot has no primordial class slot"),
            UniverseKey::SelectorPattern => self.selector_pattern_class,
            UniverseKey::Function => self.function_class,
            UniverseKey::Closure => self.closure_class,
            UniverseKey::BoundMethod => self.bound_method_class,
            UniverseKey::Method => self.method_class,
            UniverseKey::MethodFamily => self.method_family_class,
            UniverseKey::BoundMethodFamily => self.bound_method_family_class,
            UniverseKey::Family => self.family_class,
            UniverseKey::UnboundFamily => self.unbound_family_class,
            UniverseKey::AssociatedFamily => self.associated_family_class,
            UniverseKey::Option => self.option_class,
            UniverseKey::Result => self.result_class,
            UniverseKey::Ordering => self.ordering_class,
            UniverseKey::Some => self.some_class,
            UniverseKey::None => self.none_class,
            UniverseKey::EmptyRecord => self.record_class,
            UniverseKey::List => self.list_class,
            UniverseKey::Array => self.array_class,
            UniverseKey::Vector => self.vector_class,
            UniverseKey::Slice => self.slice_class,
            UniverseKey::Buffer => self.buffer_class,
            UniverseKey::BoundedStorage => self.bounded_storage_class,
            UniverseKey::FrozenStorage => self.frozen_storage_class,
            UniverseKey::MutMap => self.mut_map_class,
            UniverseKey::MutSet => self.mut_set_class,
            UniverseKey::Map => self.map_class,
            UniverseKey::Set => self.set_class,
            UniverseKey::MapIter => self.map_iter_class,
            UniverseKey::SetIter => self.set_iter_class,
            UniverseKey::MutableBag => self.mutable_bag_class,
            UniverseKey::IndexedDict => self.indexed_dict_class,
            UniverseKey::OrderedSet => self.ordered_set_class,
            UniverseKey::Bag => self.bag_class,
            UniverseKey::Bijection => self.bijection_class,
            UniverseKey::Tuple => self.tuple_class,
            UniverseKey::Record => self.record_class,
            UniverseKey::Range => self.range_class,
            UniverseKey::Bytes => self.bytes_class,
            UniverseKey::Module => self.module_class,
            UniverseKey::Package => self.package_class,
            UniverseKey::Project => self.project_class,
            UniverseKey::System => self.system_class,
            UniverseKey::SystemClock => panic!("source-owned Universe class SystemClock has no primordial class slot"),
            UniverseKey::SystemWallClock => panic!("source-owned Universe class SystemWallClock has no primordial class slot"),
            UniverseKey::TimeZone => panic!("source-owned Universe class TimeZone has no primordial class slot"),
            UniverseKey::SecureRandom => panic!("source-owned Universe class SecureRandom has no primordial class slot"),
            UniverseKey::Message => panic!("source-owned Universe data Message has no primordial class slot"),
            UniverseKey::PackageOrigin => panic!("source-owned Universe data PackageOrigin has no primordial class slot"),
            UniverseKey::DependencyPhase => panic!("source-owned Universe data DependencyPhase has no primordial class slot"),
            UniverseKey::DependencyReason => panic!("source-owned Universe data DependencyReason has no primordial class slot"),
            UniverseKey::ProjectDependencyDeclaration => panic!("source-owned Universe data ProjectDependencyDeclaration has no primordial class slot"),
            UniverseKey::Error => self.error_class,
            UniverseKey::MessageNotUnderstood => self.message_not_understood_class,
            UniverseKey::CannotYieldAcrossNativeFrame => self.cannot_yield_across_native_frame_class,
            UniverseKey::UseAfterCloseError => self.use_after_close_error_class,
            UniverseKey::Fiber => self.fiber_class,
            UniverseKey::Resource => self.resource_class,
            UniverseKey::ProjectManifest => self.project_manifest_class,
            UniverseKey::PackageInfo => self.package_info_class,
            UniverseKey::PackageAuthor => self.package_author_class,
            UniverseKey::PackageRequirement => self.package_requirement_class,
            UniverseKey::ResolvedProjectDependency => self.resolved_project_dependency_class,
            UniverseKey::ModuleDependency => self.module_dependency_class,
            UniverseKey::ExportTable => self.export_table_class,
            UniverseKey::DebugFormatter => self.debug_formatter_class,
            UniverseKey::DebugStruct => self.debug_struct_class,
            UniverseKey::DebugTuple => self.debug_tuple_class,
            UniverseKey::DebugList => self.debug_list_class,
            UniverseKey::DebugMap => self.debug_map_class,
            UniverseKey::DebugSet => self.debug_set_class,
            UniverseKey::Export => self.export_class,
            UniverseKey::ExportKind => self.export_kind_class,
            UniverseKey::ChildModuleTable => self.child_module_table_class,
            UniverseKey::ModuleIdentity => self.module_identity_class,
            UniverseKey::PackageIdentity => self.package_identity_class,
            UniverseKey::ProjectIdentity => self.project_identity_class,
            UniverseKey::DynamicMethodView => self.dynamic_method_view_class,
            UniverseKey::TypeArgumentView => self.type_argument_view_class,
            UniverseKey::TypeDescriptorView => self.type_descriptor_view_class,
            UniverseKey::DynamicMethod => self.dynamic_method_class,
            UniverseKey::DynamicRoute => self.dynamic_route_class,
            UniverseKey::RouteSetDescriptor => panic!("source-owned Universe data RouteSetDescriptor has no primordial class slot"),
            UniverseKey::SurfaceDescriptor => panic!("source-owned Universe data SurfaceDescriptor has no primordial class slot"),
            UniverseKey::MethodDescriptor => panic!("source-owned Universe data MethodDescriptor has no primordial class slot"),
            UniverseKey::TypeConstructor => panic!("source-owned Universe data TypeConstructor has no primordial class slot"),
            UniverseKey::TypeDescriptor => panic!("source-owned Universe data TypeDescriptor has no primordial class slot"),
            UniverseKey::MethodTable => panic!("source-owned Universe data MethodTable has no primordial class slot"),
            UniverseKey::DispatchRoute => panic!("source-owned Universe data DispatchRoute has no primordial class slot"),
            UniverseKey::ImplementationKind => panic!("source-owned Universe data ImplementationKind has no primordial class slot"),
            UniverseKey::Invocation => panic!("source-owned Universe class Invocation has no primordial class slot"),
            UniverseKey::Proceed => panic!("source-owned Universe class Proceed has no primordial class slot"),
            UniverseKey::Proxy => panic!("source-owned Universe class Proxy has no primordial class slot"),
            UniverseKey::Capability => panic!("source-owned Universe class Capability has no primordial class slot"),
            UniverseKey::ImplementationInvocation
            | UniverseKey::GetterImplementationInvocation
            | UniverseKey::SetterImplementationInvocation
            | UniverseKey::DerivedInvocation
            | UniverseKey::DerivedGetterInvocation
            | UniverseKey::DeclarationInvocation
            | UniverseKey::LayoutSlot
            | UniverseKey::DynamicLayoutSlot
            | UniverseKey::StorageCell => {
                panic!("source-owned Universe class {} has no primordial class slot", key.name())
            }
            UniverseKey::Uri => panic!("source-owned Universe data Uri has no primordial class slot"),
        }
    }

    /// Calls `push` once for every handle the kernel pins — the `universe` row of
    /// [memory-management.md §2.1](../../../docs/spec/v0.2/memory-management.md).
    ///
    /// The kernel is **pinned**: it survives every collection (Invariant M5), and
    /// it is a cycle by construction (`Metaclass` is an instance of itself), which
    /// mark-sweep handles and reference counting could not
    /// ([ADR-0050](../../../docs/adr/accepted/0050-non-moving-mark-sweep-collector.md)
    /// §Alternatives).
    ///
    /// **Written as an exhaustive destructure on purpose.** Adding a field to
    /// [`CoreClasses`] then fails to compile here rather than silently going
    /// unrooted — a missed root frees a live object (Invariant M3). This is forge
    /// finding F6's lesson applied: the tracer's exhaustive `match` catches a new
    /// `Object` *variant*, but nothing catches a new *field* except a destructure
    /// like this one. Do not replace it with field accesses.
    pub fn each_handle(&self, push: &mut impl FnMut(ObjRef)) {
        let CoreClasses {
            any_class,
            object_class,
            value_class,
            data_class,
            sum_data_class,
            behavior_class,
            class_class,
            metaclass_class,
            number_class,
            int_class,
            float_class,
            string_class,
            char_class,
            nil_class,
            bool_class,
            true_class,
            false_class,
            method_class,
            function_class,
            closure_class,
            bound_method_class,
            method_family_class,
            bound_method_family_class,
            symbol_class,
            selector_pattern_class,
            module_class,
            package_class,
            project_class,
            system_class,
            option_class,
            some_class,
            none_class,
            result_class,
            ordering_class,
            list_class,
            array_class,
            vector_class,
            slice_class,
            buffer_class,
            bounded_storage_class,
            frozen_storage_class,
            mut_map_class,
            mut_set_class,
            map_class,
            set_class,
            map_iter_class,
            set_iter_class,
            mutable_bag_class,
            indexed_dict_class,
            ordered_set_class,
            bag_class,
            bijection_class,
            tuple_class,
            record_class,
            range_class,
            bytes_class,
            error_class,
            message_not_understood_class,
            fiber_class,
            cannot_yield_across_native_frame_class,
            family_class,
            unbound_family_class,
            associated_family_class,
            resource_class,
            use_after_close_error_class,
            project_manifest_class,
            package_info_class,
            package_author_class,
            package_requirement_class,
            resolved_project_dependency_class,
            module_dependency_class,
            export_table_class,
            export_class,
            export_kind_class,
            child_module_table_class,
            module_identity_class,
            package_identity_class,
            project_identity_class,
            dynamic_method_view_class,
            type_argument_view_class,
            type_descriptor_view_class,
            dynamic_method_class,
            dynamic_route_class,
            debug_formatter_class,
            debug_struct_class,
            debug_tuple_class,
            debug_list_class,
            debug_map_class,
            debug_set_class,
        } = self;

        for handle in [
            any_class,
            object_class,
            value_class,
            data_class,
            sum_data_class,
            behavior_class,
            class_class,
            metaclass_class,
            number_class,
            int_class,
            float_class,
            string_class,
            char_class,
            nil_class,
            bool_class,
            true_class,
            false_class,
            method_class,
            function_class,
            closure_class,
            bound_method_class,
            method_family_class,
            bound_method_family_class,
            symbol_class,
            selector_pattern_class,
            module_class,
            package_class,
            project_class,
            system_class,
            option_class,
            some_class,
            none_class,
            result_class,
            ordering_class,
            list_class,
            array_class,
            vector_class,
            slice_class,
            buffer_class,
            bounded_storage_class,
            frozen_storage_class,
            mut_map_class,
            mut_set_class,
            map_class,
            set_class,
            map_iter_class,
            set_iter_class,
            mutable_bag_class,
            indexed_dict_class,
            ordered_set_class,
            bag_class,
            bijection_class,
            tuple_class,
            record_class,
            range_class,
            bytes_class,
            error_class,
            message_not_understood_class,
            fiber_class,
            cannot_yield_across_native_frame_class,
            family_class,
            unbound_family_class,
            associated_family_class,
            resource_class,
            use_after_close_error_class,
            project_manifest_class,
            package_info_class,
            package_author_class,
            package_requirement_class,
            resolved_project_dependency_class,
            module_dependency_class,
            export_table_class,
            export_class,
            export_kind_class,
            child_module_table_class,
            module_identity_class,
            package_identity_class,
            project_identity_class,
            dynamic_method_view_class,
            type_argument_view_class,
            type_descriptor_view_class,
            dynamic_method_class,
            dynamic_route_class,
            debug_formatter_class,
            debug_struct_class,
            debug_tuple_class,
            debug_list_class,
            debug_map_class,
            debug_set_class,
        ] {
            push(*handle);
        }
    }
}
