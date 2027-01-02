//! The tagged [`Value`] — Telos's uniform in-register value representation.
//!
//! Realizes [ADR-0010](../../../docs/adr/accepted/0010-tagged-value-enum.md) and 16-byte representation.
//! `Value` is a 16-byte `Copy` struct: immediate tags carry their payload inline,
//! and every heap object is carried by an [`ObjRef`] handle ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md)).
//! [`crate::value::NIL`] is a **private** uninitialized-slot sentinel with no surface
//! class; user code can never produce or observe it (`values-and-absence.md`
//! Invariant 4). Because every value is `Copy`, values move freely on the VM stack
//! and in constant pools without cloning or reference counting.

mod boolean;
mod nil;
mod option;
pub mod pretty;
mod render;
mod repr;

pub use boolean::{FALSE, TRUE};
pub use nil::NIL;
pub use option::MAX_OPTION_NESTING;
pub(crate) use option::OptionCase;
pub use repr::Value;

use crate::frame::CallContext;
use crate::heap::{ClassId, ObjRef, Object};
use crate::interner::Symbol;
use crate::vm::VM;
use num_traits::{FromPrimitive, Zero};

/// Normalizes a [`num_bigint::BigInt`] into a [`Value`].
/// Returns [`Value::int`] if representable as `i64`, or allocates a heap [`Object::LargeInt`] otherwise.
pub fn normalize_bigint(bigint: num_bigint::BigInt, heap: &mut crate::heap::Heap) -> Value {
    if let Ok(small) = i64::try_from(&bigint) {
        Value::int(small)
    } else {
        Value::obj(heap.alloc(Object::LargeInt(bigint)))
    }
}

impl Value {
    /// Returns a coarse, heap-free type tag for diagnostics.
    ///
    /// Immediate arms report their exact kind; every [`Value::obj`] reports
    /// `"object"` because discriminating its heap kind would require heap access
    /// (see [`Value::class`] for the precise class). Used by the `expect_value!`
    /// diagnostics macro.
    pub fn type_name(&self) -> &'static str {
        if self.is_option() {
            "option"
        } else if self.is_adt_singleton() {
            "case"
        } else if self.is_data_singleton() {
            "data"
        } else if self.is_nil() {
            "nil"
        } else if self.is_unit() {
            "unit"
        } else if self.is_empty_record() {
            "record"
        } else if self.is_empty_pack() {
            "pack"
        } else if self.is_bool() {
            "bool"
        } else if self.is_int() {
            "int"
        } else if self.is_char() {
            "Char"
        } else if self.is_float() {
            "float"
        } else if self.is_symbol() {
            "symbol"
        } else if self.is_obj() {
            "object"
        } else {
            "unknown"
        }
    }

    /// Returns the [`ClassId`] of this value's class.
    ///
    /// Immediates map to their core class; a [`Value::obj`] resolves through the
    /// heap (an instance to its class, a class to its metaclass, a string to
    /// `String`, and so on). Realizes the "every value maps onto a class" rule
    /// (`object-model.md` §3).
    ///
    /// A [`Value::bool`] resolves by its payload to one of the two concrete
    /// singleton subclasses of the abstract `Bool` class — `true` to `True`,
    /// `false` to `False` — so `true.class == True` and `false.class == False`
    /// ([ADR-0004](../../../docs/adr/accepted/0004-boolean-as-abstract-bool-with-true-false.md)).
    /// The selection is a plain [`ClassId`] field read with no allocation, on
    /// the hot dispatch path.
    ///
    /// # Panics
    ///
    /// Panics if the value is a [`Value::obj`] whose handle is stale, or a bare
    /// closure handle (closures are never surface values).
    #[inline]
    pub fn class(&self, vm: &VM) -> ClassId {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.class += 1);
        if self.is_existential() {
            return vm.unwrap_existential(*self).class(vm);
        }
        if self.is_none() {
            return vm.universe.classes.none_class;
        }
        if self.is_some() {
            return vm.universe.classes.some_class;
        }
        if let Some(rid) = self.as_adt_singleton() {
            return vm
                .adt_registry
                .variant_descriptor(rid)
                .expect("registered variant descriptor for ADT singleton")
                .behavior_class;
        }
        if let Some(did) = self.as_data_singleton() {
            return vm
                .data_registry
                .descriptor(did)
                .expect("registered data descriptor for data singleton")
                .behavior_class;
        }
        if self.is_nil() {
            return vm.universe.classes.nil_class;
        }
        if self.is_unit() {
            return vm.universe.classes.tuple_class;
        }
        if self.is_empty_record() {
            return vm.universe.classes.record_class;
        }
        if let Some(b) = self.as_bool() {
            return if b { vm.universe.classes.true_class } else { vm.universe.classes.false_class };
        }
        if self.is_int() {
            return vm.universe.classes.int_class;
        }
        if self.is_char() {
            return vm.universe.classes.char_class;
        }
        if self.is_float() {
            return vm.universe.classes.float_class;
        }
        if self.is_symbol() {
            return vm.universe.classes.symbol_class;
        }
        if let Some(id) = self.as_obj() {
            return match vm.heap.get(id) {
                Object::Instance(instance) => instance.class,
                Object::Class(class) => class.class,
                Object::Method(_) => vm.universe.classes.method_class,
                Object::Set(_) => vm.universe.classes.set_class,
                Object::Map(_) => vm.universe.classes.map_class,
                Object::SetIter(_) => vm.universe.classes.set_iter_class,
                Object::MapIter(_) => vm.universe.classes.map_iter_class,
                Object::Module(module) => module.behavior_class(),
                Object::Str(_) => vm.universe.classes.string_class,
                Object::Closure(_) => vm.universe.classes.closure_class,
                // Transitional home-frame wrapper. Public closure values
                // surface as `Closure` until Task Set 4 removes this wrapper.
                Object::Block(_) => vm.universe.classes.closure_class,
                Object::BoundMethod(_) => vm.universe.classes.bound_method_class,
                Object::List(_) => vm.universe.classes.list_class,
                Object::Array(_) => vm.universe.classes.array_class,
                Object::Vector(_) => vm.universe.classes.vector_class,
                Object::Buffer(_) => vm.universe.classes.buffer_class,
                Object::BoundedStorage(_) => vm.universe.classes.bounded_storage_class,
                Object::FrozenStorage(_) => vm.universe.classes.frozen_storage_class,
                Object::Slice(_) => vm.universe.classes.slice_class,
                Object::ArrayLiteralBuilder(_) => vm.universe.classes.nil_class,
                Object::Bytes(_) => vm.universe.classes.bytes_class,
                Object::Fiber(_) => vm.universe.classes.fiber_class,
                Object::MutMap(_) => vm.universe.classes.mut_map_class,
                Object::MutSet(_) => vm.universe.classes.mut_set_class,
                Object::MutableBag(_) => vm.universe.classes.mutable_bag_class,
                Object::IndexedDict(_) => vm.universe.classes.indexed_dict_class,
                Object::OrderedSet(_) => vm.universe.classes.ordered_set_class,
                Object::Bag(_) => vm.universe.classes.bag_class,
                Object::Bijection(_) => vm.universe.classes.bijection_class,
                Object::Tuple(_) | Object::TupleSlice(_) | Object::MetadataTuple(_) => vm.universe.classes.tuple_class,
                Object::Record(_) => vm.universe.classes.record_class,
                Object::Range(_) => vm.universe.classes.range_class,
                // `&` callable reference (selectors.md §3) — reached
                // through `Value::obj` exactly as `Object::List` is; no
                // `Value::Family` arm (ADR-0010 keeps `Value` minimal).
                Object::Family(_) => vm.universe.classes.family_class,
                Object::UnboundFamily(_) => vm.universe.classes.unbound_family_class,
                Object::SelectorPattern(_) => vm.universe.classes.selector_pattern_class,
                Object::MethodFamily(_) => vm.universe.classes.method_family_class,
                Object::BoundMethodFamily(_) => vm.universe.classes.bound_method_family_class,
                Object::LargeInt(_) => vm.universe.classes.int_class,
                Object::Project(_) => vm.universe.classes.project_class,
                Object::ExportTable(_) => vm.universe.classes.export_table_class,
                Object::DebugFormatter(_) => vm.universe.classes.debug_formatter_class,
                Object::DebugBuilder(b) => match b.kind {
                    crate::heap::DebugBuilderKind::Struct => vm.universe.classes.debug_struct_class,
                    crate::heap::DebugBuilderKind::Tuple => vm.universe.classes.debug_tuple_class,
                    crate::heap::DebugBuilderKind::List => vm.universe.classes.debug_list_class,
                    crate::heap::DebugBuilderKind::Map => vm.universe.classes.debug_map_class,
                    crate::heap::DebugBuilderKind::Set => vm.universe.classes.debug_set_class,
                },
                Object::ChildModuleTable(_) => vm.universe.classes.child_module_table_class,
                Object::ModuleIdentity(_) => vm.universe.classes.module_identity_class,
                Object::PackageIdentity(_) => vm.universe.classes.package_identity_class,
                Object::ProjectIdentity(_) => vm.universe.classes.project_identity_class,
                Object::Typing(t) => t.class,
                Object::RouteReflection(r) => r.class,
                Object::Interception(object) => object.class,
                Object::AttributeInvocation(object) => object.class,
                Object::AttributeLayoutSlot(object) => object.class,
                Object::StorageCell(object) => object.class,
                Object::Raised(_) => vm.universe.classes.object_class,
                Object::AdtCase(case) => {
                    vm.adt_registry
                        .variant_descriptor(case.variant)
                        .expect("registered variant descriptor for ADT case")
                        .behavior_class
                }
                Object::OptionSome(_) => vm.universe.classes.some_class,
                Object::Data(data) => {
                    vm.data_registry
                        .descriptor(data.descriptor)
                        .expect("registered data descriptor for Data object")
                        .behavior_class
                }
                Object::AssociatedFamily(_) => vm.universe.classes.associated_family_class,
                Object::Upvalue(_) => panic!("upvalues are not surface values"),
                Object::PackBuilder(_) => panic!("pack builders are not surface values"),
                Object::RecordLiteralBuilder(_) => panic!("Record literal builders are not surface values"),
                Object::PersistentHashNode(_) => panic!("persistent hash nodes are not surface values"),
                Object::Existential(carrier) => carrier.underlying.class(vm),
            };
        }
        panic!("invalid Value tag in class()")
    }

    /// Looks up `selector` on this value's class hierarchy.
    ///
    /// Returns the resolved [`MethodObject`](crate::method::MethodObject) handle,
    /// or `None` if no class in the chain defines it.
    ///
    /// Class-object application has no constructor-specific fallback:
    /// the ordinary hierarchy walk finds the initializer on the receiver's
    /// metaclass, shadowing inherited class-object allocation at the root
    /// just as it resolves any other class-side call.
    pub fn lookup_method(&self, vm: &VM, selector: Symbol) -> Option<ObjRef> {
        let class = self.class(vm);
        vm.dispatch_world.lookup_method(&vm.heap, class, selector).map(|binding| binding.head())
    }

    /// Builds the [`CallContext`] a closure-backed method call against `self`
    /// runs with.
    ///
    /// An immediate receiver (`Bool`/`Int`/`Char`/`Float`/`Symbol`/`Option`/the private `Nil`
    /// sentinel) yields [`CallContext::Immediate`] rather than panicking —
    /// U5 (ADR-0018) needs this so a user-reopened sacred selector on the
    /// kernel `Bool` class (a closure method, unlike the primitive it
    /// shadows) is actually callable on a real `true`/`false` receiver, not
    /// just a heap object.
    pub fn to_context(&self, heap: &crate::heap::Heap) -> CallContext {
        if let Some(id) = self.as_obj() {
            match heap.get(id) {
                Object::Instance(_)
                | Object::Block(_)
                | Object::Closure(_)
                | Object::Str(_)
                | Object::Method(_)
                | Object::BoundMethod(_)
                | Object::List(_)
                | Object::Array(_)
                | Object::Vector(_)
                | Object::Buffer(_)
                | Object::BoundedStorage(_)
                | Object::FrozenStorage(_)
                | Object::Slice(_)
                | Object::ArrayLiteralBuilder(_)
                | Object::Bytes(_)
                | Object::Fiber(_)
                | Object::MutMap(_)
                | Object::MutSet(_)
                | Object::Set(_)
                | Object::Map(_)
                | Object::SetIter(_)
                | Object::MapIter(_)
                | Object::MutableBag(_)
                | Object::IndexedDict(_)
                | Object::OrderedSet(_)
                | Object::Bag(_)
                | Object::Bijection(_)
                | Object::Tuple(_)
                | Object::TupleSlice(_)
                | Object::MetadataTuple(_)
                | Object::Record(_)
                | Object::Range(_)
                | Object::Family(_)
                | Object::UnboundFamily(_)
                | Object::SelectorPattern(_)
                | Object::MethodFamily(_)
                | Object::LargeInt(_)
                | Object::BoundMethodFamily(_)
                | Object::Project(_)
                | Object::ExportTable(_)
                | Object::DebugFormatter(_)
                | Object::DebugBuilder(_)
                | Object::ChildModuleTable(_)
                | Object::ModuleIdentity(_)
                | Object::PackageIdentity(_)
                | Object::ProjectIdentity(_)
                | Object::Typing(_)
                | Object::RouteReflection(_)
                | Object::Interception(_)
                | Object::AttributeInvocation(_)
                | Object::AttributeLayoutSlot(_)
                | Object::StorageCell(_)
                | Object::Raised(_)
                | Object::AdtCase(_)
                | Object::OptionSome(_)
                | Object::Data(_)
                | Object::AssociatedFamily(_) => CallContext::Instance { instance: id },
                Object::PackBuilder(_) => panic!("pack builders are not surface receivers"),
                Object::RecordLiteralBuilder(_) => panic!("Record literal builders are not surface receivers"),
                Object::PersistentHashNode(_) => panic!("persistent hash nodes are not surface receivers"),
                Object::Class(_) => CallContext::Class { class: id },
                Object::Module(_) => CallContext::Module { module: id },
                Object::Upvalue(_) => panic!("upvalues are not surface receivers"),
                Object::Existential(carrier) => carrier.underlying.to_context(heap),
            }
        } else {
            CallContext::Immediate { value: *self }
        }
    }

    /// Tests Telos value equality (the `==` operator).
    ///
    /// This reproduces, exactly, the observable semantics of the pre-heap
    /// hand-written `impl PartialEq for Value`, so `==`/`!=` behaviour is
    /// preserved across the handle-arena migration
    /// ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md)):
    ///
    /// - `Nil`, `Bool`, `Int`, `Char`, and `Float` compare by value.
    /// - Two [`Value::obj`] strings compare by content; instances, classes and
    ///   methods compare by identity ([`ObjRef`] handle equality).
    /// - [`Value::symbol`] pairs compare by **interned identity**: two symbols
    ///   are equal if and only if they have the same interned `u32` id, which
    ///   happens when they name the same string. Two symbols for different strings
    ///   are never equal.
    /// - [`Object::Module`] pairs compare by identity ([`ObjRef`] handle equality).
    /// - `None` compares equal only to `None`; equal-depth `Some` values compare
    ///   by their payload, while different wrapper depths are unequal.
    /// - Every mismatched or otherwise unhandled pair is unequal.
    pub fn value_eq(&self, other: &Value, heap: &crate::heap::Heap) -> bool {
        debug_assert!(
            !self.is_uninitialized_binding() && !other.is_uninitialized_binding(),
            "uninitialized binding reached value_eq"
        );
        if self.is_uninitialized_binding() || other.is_uninitialized_binding() {
            return false;
        }

        let is_boxed_some = |v: Value| v.as_obj().is_some_and(|id| matches!(heap.get(id), Object::OptionSome(_)));
        let is_opt = |v: Value| v.is_option() || is_boxed_some(v);
        if is_opt(*self) || is_opt(*other) {
            let mut a = *self;
            let mut b = *other;
            loop {
                if a.is_none() && b.is_none() {
                    return true;
                }
                let a_some = a.is_some() || is_boxed_some(a);
                let b_some = b.is_some() || is_boxed_some(b);
                if a_some && b_some {
                    // Fast O(1) peel when both are immediate compressed Some layers.
                    if a.is_some() && b.is_some() {
                        let da = a.option_depth();
                        let db = b.option_depth();
                        let common = da.min(db);
                        let rem_a = da - common;
                        let rem_b = db - common;
                        a = if rem_a == 0 { a.without_some_wrappers() } else { a.with_some_depth(rem_a) };
                        b = if rem_b == 0 { b.without_some_wrappers() } else { b.with_some_depth(rem_b) };
                        continue;
                    }
                    a = if let Some(inner) = a.unwrap_some() {
                        inner
                    } else if let Some(id) = a.as_obj()
                        && let Object::OptionSome(opt) = heap.get(id)
                    {
                        opt.payload
                    } else {
                        return false;
                    };
                    b = if let Some(inner) = b.unwrap_some() {
                        inner
                    } else if let Some(id) = b.as_obj()
                        && let Object::OptionSome(opt) = heap.get(id)
                    {
                        opt.payload
                    } else {
                        return false;
                    };
                    continue;
                }
                if is_opt(a) || is_opt(b) {
                    return false;
                }
                return a.value_eq(&b, heap);
            }
        }

        if let (Some(a), Some(b)) = (self.as_adt_singleton(), other.as_adt_singleton()) {
            return a == b;
        }
        if self.is_adt_singleton() || other.is_adt_singleton() {
            return false;
        }

        if let (Some(a), Some(b)) = (self.as_data_singleton(), other.as_data_singleton()) {
            return a == b;
        }
        if let (Some(did), Some(obj)) = (self.as_data_singleton(), other.as_obj()) {
            if let Some(da) = heap.as_data(obj) {
                return did == da.descriptor;
            }
            return false;
        }
        if let (Some(obj), Some(did)) = (self.as_obj(), other.as_data_singleton()) {
            if let Some(da) = heap.as_data(obj) {
                return did == da.descriptor;
            }
            return false;
        }
        if self.is_data_singleton() || other.is_data_singleton() {
            return false;
        }

        if self.is_nil() && other.is_nil() {
            return true;
        }
        if self.is_unit() && other.is_unit() {
            return true;
        }
        if self.is_empty_record() && other.is_empty_record() {
            return true;
        }
        if self.is_empty_pack() && other.is_empty_pack() {
            return true;
        }
        if let (Some(a), Some(b)) = (self.as_bool(), other.as_bool()) {
            return a == b;
        }
        if let (Some(a), Some(b)) = (self.as_char(), other.as_char()) {
            return a == b;
        }
        if let (Some(a), Some(b)) = (self.as_int(), other.as_int()) {
            return a == b;
        }
        if let (Some(a), Some(b)) = (self.as_float(), other.as_float()) {
            return if a.is_nan() || b.is_nan() { false } else { a == b };
        }
        if let (Some(a), Some(b)) = (self.as_int(), other.as_float()) {
            return if b.is_nan() || b.is_infinite() || b.fract() != 0.0 {
                false
            } else {
                num_bigint::BigInt::from_f64(b).map(|big| big == num_bigint::BigInt::from(a)).unwrap_or(false)
            };
        }
        if let (Some(a), Some(b)) = (self.as_float(), other.as_int()) {
            return if a.is_nan() || a.is_infinite() || a.fract() != 0.0 {
                false
            } else {
                num_bigint::BigInt::from_f64(a).map(|big| big == num_bigint::BigInt::from(b)).unwrap_or(false)
            };
        }
        if let (Some(a_ref), Some(b)) = (self.as_obj(), other.as_float()) {
            return if let Some(large_int) = heap.as_large_int(a_ref) {
                if b.is_nan() || b.is_infinite() || b.fract() != 0.0 {
                    false
                } else {
                    num_bigint::BigInt::from_f64(b).map(|big| &big == large_int).unwrap_or(false)
                }
            } else {
                false
            };
        }
        if let (Some(b), Some(a_ref)) = (self.as_float(), other.as_obj()) {
            return if let Some(large_int) = heap.as_large_int(a_ref) {
                if b.is_nan() || b.is_infinite() || b.fract() != 0.0 {
                    false
                } else {
                    num_bigint::BigInt::from_f64(b).map(|big| &big == large_int).unwrap_or(false)
                }
            } else {
                false
            };
        }
        if let (Some(a), Some(b)) = (self.symbol_value(), other.symbol_value()) {
            return a == b;
        }
        if let (Some(a), Some(b)) = (self.as_obj(), other.as_obj()) {
            // Strings compare by content, regardless of handle.
            match (heap.as_string(a), heap.as_string(b)) {
                (Some(x), Some(y)) => return x == y,
                (Some(_), None) | (None, Some(_)) => return false,
                (None, None) => {}
            }
            // LargeInts compare by BigInt content, regardless of handle.
            match (heap.as_large_int(a), heap.as_large_int(b)) {
                (Some(x), Some(y)) => return x == y,
                (Some(_), None) | (None, Some(_)) => return false,
                (None, None) => {}
            }
            // Data objects compare structurally by descriptor and components.
            if let (Some(da), Some(db)) = (heap.as_data(a), heap.as_data(b)) {
                if da.descriptor != db.descriptor {
                    return false;
                }
                if let Some(layout) = heap.product_layouts.get(da.storage.layout_id()) {
                    for comp in &layout.components {
                        match comp.repr {
                            crate::product::ProductSlotRepr::Value => {
                                let Ok(va) = da.storage.load_component(layout, comp.logical_index) else {
                                    return false;
                                };
                                let Ok(vb) = db.storage.load_component(layout, comp.logical_index) else {
                                    return false;
                                };
                                if !va.value_eq(&vb, heap) {
                                    return false;
                                }
                            }
                            crate::product::ProductSlotRepr::Float64 => {
                                let f1 = f64::from_bits(da.storage.words()[comp.word_offset as usize]);
                                let f2 = f64::from_bits(db.storage.words()[comp.word_offset as usize]);
                                if f1.is_nan() || f2.is_nan() || f1 != f2 {
                                    return false;
                                }
                            }
                            _ => {
                                if da.storage.words()[comp.word_offset as usize] != db.storage.words()[comp.word_offset as usize] {
                                    return false;
                                }
                            }
                        }
                    }
                    return true;
                }
                return false;
            }
            if heap.as_data(a).is_some() || heap.as_data(b).is_some() {
                return false;
            }
            // Instances, classes, methods and modules compare by identity. A
            // module is one loaded object, so identity is its equality; data
            // that carries a module (such as `TypeConstructor`) relies on it.
            return a == b;
        }

        false
    }

    /// Tests exact sameness for the `===` operator. Immediate values compare
    /// by their complete tagged representation; heap values compare by object
    /// handle identity. No numeric coercion, string/content comparison, or
    /// `Some` unwrapping is performed.
    #[inline]
    pub fn same_as(&self, other: &Value) -> bool {
        self.same_bits(*other)
    }
}

pub fn same_value_zero(a: Value, b: Value, heap: &crate::heap::Heap) -> bool {
    let a_num = is_numeric(a, heap);
    let b_num = is_numeric(b, heap);
    if a_num && b_num {
        let a_nan = a.as_float().map(|f| f.is_nan()).unwrap_or(false);
        let b_nan = b.as_float().map(|f| f.is_nan()).unwrap_or(false);
        if a_nan || b_nan {
            return a_nan && b_nan;
        }

        let a_zero = is_zero(a, heap);
        let b_zero = is_zero(b, heap);
        if a_zero || b_zero {
            return a_zero && b_zero;
        }

        a.value_eq(&b, heap)
    } else {
        a.value_eq(&b, heap)
    }
}

fn is_numeric(val: Value, heap: &crate::heap::Heap) -> bool {
    if val.is_int() || val.is_float() {
        true
    } else if let Some(id) = val.as_obj() {
        heap.as_large_int(id).is_some()
    } else {
        false
    }
}

fn is_zero(val: Value, heap: &crate::heap::Heap) -> bool {
    if let Some(n) = val.as_int() {
        n == 0
    } else if let Some(f) = val.as_float() {
        f == 0.0
    } else if let Some(id) = val.as_obj() {
        heap.as_large_int(id).map(|big| big.is_zero()).unwrap_or(false)
    } else {
        false
    }
}

/// Surfaces the private [`crate::value::NIL`] sentinel as immediate `None`.
///
/// This is the **read-boundary surfacer** of U6's absence model: the private
/// `Value::nil()` sentinel ([ADR-0010](../../../docs/adr/accepted/0010-tagged-value-enum.md))
/// backs uninitialized slots internally but must never reach user code
/// (Invariant 4, `values-and-absence.md`). Every read boundary that can observe
/// an unwritten slot — an uninitialized `var` read, an unassigned field read, a
/// bare-`return` default, a method falling off its end — routes the value
/// through here so the sentinel is replaced by immediate `None`
/// ([ADR-0007](../../../docs/adr/accepted/0007-option-some-none.md)); any non-sentinel
/// value passes through unchanged.
#[inline]
#[must_use]
pub fn sentinel_to_option(value: Value) -> Value {
    if value.is_nil() { Value::none() } else { value }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumericPolicy {
    pub max_source_numeric_digits: Option<usize>,
    pub max_text_conversion_digits: Option<usize>,
    pub max_integer_bits: Option<usize>,
    pub max_numeric_allocation_bytes: Option<usize>,
}

impl NumericPolicy {
    pub const fn standard() -> Self {
        Self {
            max_source_numeric_digits: Some(100_000),
            max_text_conversion_digits: Some(100_000),
            max_integer_bits: Some(8_388_608),
            max_numeric_allocation_bytes: Some(2_097_152),
        }
    }

    pub const fn sandbox() -> Self {
        Self {
            max_source_numeric_digits: Some(4_096),
            max_text_conversion_digits: Some(4_096),
            max_integer_bits: Some(262_144),
            max_numeric_allocation_bytes: Some(65_536),
        }
    }
}
