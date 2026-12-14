//! Language exactness over complete logical value state, independent of heap layout.
//!
//! The comparison worklist avoids consuming the host stack on recursive sums,
//! products and storage. Object-stratum payloads stop at allocation identity.

use super::VM;
use crate::adt::RuntimeSumSpecializationId;
use crate::error::VmDriveResult;
use crate::heap::ObjRef;
use crate::value::Value;

enum Work {
    Compare(Value, Value),
    DataSlots {
        left: ObjRef,
        right: ObjRef,
        remaining: std::vec::IntoIter<u32>,
    },
    ReleaseRoots(usize),
}

impl VM {
    /// Checks language-level exact sameness (`===`).
    ///
    /// Nominal structural values compare exact type/case identity and logical
    /// components. Existential carriers do not introduce identity. Ordinary
    /// object instances compare by allocation identity.
    pub fn semantic_same(&mut self, lhs: Value, rhs: Value) -> VmDriveResult<bool> {
        let lhs = self.unwrap_existential(lhs);
        let rhs = self.unwrap_existential(rhs);
        if lhs.same_as(&rhs) {
            return Ok(true);
        }
        // Unequal scalar immediates need no worklist. Sum specializations
        // can have different VM-local IDs for the same semantic type.
        if !lhs.is_obj() && !rhs.is_obj() && !lhs.is_option() && !rhs.is_option() && !lhs.is_adt_singleton() && !rhs.is_adt_singleton() {
            return Ok(false);
        }
        let depth = self.temp_root_depth();
        self.push_temp_root(lhs);
        self.push_temp_root(rhs);
        let result = self.compare_exact_worklist(lhs, rhs);
        self.truncate_temp_roots(depth);
        result
    }

    /// Compare retained sum specializations across metadata pools. Absence is
    /// not evidence of an arbitrary applied type; legacy unspecialized values
    /// can only compare with other unspecialized values of the same case.
    fn same_sum_specialization(&self, lhs: Option<RuntimeSumSpecializationId>, rhs: Option<RuntimeSumSpecializationId>) -> bool {
        match (lhs, rhs) {
            (None, None) => true,
            (Some(lhs), Some(rhs)) => {
                let Some(left) = self.adt_registry.specialization(lhs) else { return false };
                let Some(right) = self.adt_registry.specialization(rhs) else { return false };
                left.enum_id == right.enum_id
                    && (lhs == rhs
                        || crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left.exact_type, right.exact_type))
            }
            _ => false,
        }
    }

    fn compare_exact_worklist(&mut self, lhs: Value, rhs: Value) -> VmDriveResult<bool> {
        let mut pending = Vec::new();
        let mut next = Some(Work::Compare(lhs, rhs));
        while let Some(work) = next.take().or_else(|| pending.pop()) {
            let (lhs, rhs) = match work {
                Work::Compare(lhs, rhs) => (self.unwrap_existential(lhs), self.unwrap_existential(rhs)),
                Work::ReleaseRoots(depth) => {
                    self.truncate_temp_roots(depth);
                    continue;
                }
                Work::DataSlots { left, right, mut remaining } => {
                    let Some(slot) = remaining.next() else { continue };
                    // A represented slot can run guest code and return a newly
                    // allocated value. Root it before reading its counterpart.
                    let depth = self.temp_root_depth();
                    let a = self.drive_read_data_product_slot(left, slot)?;
                    self.push_temp_root(a);
                    let b = self.drive_read_data_product_slot(right, slot)?;
                    self.push_temp_root(b);
                    pending.push(Work::DataSlots { left, right, remaining });
                    pending.push(Work::ReleaseRoots(depth));
                    pending.push(Work::Compare(a, b));
                    continue;
                }
            };
            if lhs.same_as(&rhs) {
                continue;
            }

            // Immediate unspecialized `Some` wrappers compress successive layers
            // into a 32-bit depth; nested specialized `Some` wrappers retain
            // per-layer specializations via `Object::OptionSome` and peel one
            // layer at a time on the iterative worklist.
            if self.is_option_value(lhs) || self.is_option_value(rhs) {
                if !self.is_option_value(lhs) || !self.is_option_value(rhs) {
                    return Ok(false);
                }
                if lhs.is_none() || rhs.is_none() {
                    if !lhs.is_none() || !rhs.is_none() {
                        return Ok(false);
                    }
                    if !self.same_sum_specialization(self.runtime_sum_specialization_of(lhs), self.runtime_sum_specialization_of(rhs)) {
                        return Ok(false);
                    }
                    continue;
                }
                // Fast O(1) depth check when both sides are unspecialized immediate Some.
                if lhs.is_some() && rhs.is_some() && lhs.some_specialization().is_none() && rhs.some_specialization().is_none() {
                    if lhs.option_depth() != rhs.option_depth() {
                        return Ok(false);
                    }
                    next = Some(Work::Compare(lhs.without_some_wrappers(), rhs.without_some_wrappers()));
                    continue;
                }
                if !self.same_sum_specialization(self.runtime_sum_specialization_of(lhs), self.runtime_sum_specialization_of(rhs)) {
                    return Ok(false);
                }
                let (Some(left_inner), Some(right_inner)) = (self.unwrap_some_value(lhs), self.unwrap_some_value(rhs)) else {
                    return Ok(false);
                };
                next = Some(Work::Compare(left_inner, right_inner));
                continue;
            }

            match (self.runtime_variant_of(lhs), self.runtime_variant_of(rhs)) {
                (Some(left), Some(right)) => {
                    if left != right || !self.same_sum_specialization(self.runtime_sum_specialization_of(lhs), self.runtime_sum_specialization_of(rhs)) {
                        return Ok(false);
                    }
                    let (Some(left_len), Some(right_len)) = (self.case_payload_len(lhs), self.case_payload_len(rhs)) else {
                        return Ok(false);
                    };
                    if left_len != right_len {
                        return Ok(false);
                    }
                    for index in (1..left_len).rev() {
                        pending.push(Work::Compare(self.case_payload_at(lhs, index)?, self.case_payload_at(rhs, index)?));
                    }
                    if left_len != 0 {
                        next = Some(Work::Compare(self.case_payload_at(lhs, 0)?, self.case_payload_at(rhs, 0)?));
                    }
                    continue;
                }
                (Some(_), None) | (None, Some(_)) => return Ok(false),
                (None, None) => {}
            }

            let lhs_large_int = lhs.as_obj().and_then(|id| self.heap.as_large_int(id));
            let rhs_large_int = rhs.as_obj().and_then(|id| self.heap.as_large_int(id));
            let same_int = match (lhs_large_int, rhs_large_int) {
                (Some(left), Some(right)) => Some(left == right),
                (Some(left), None) => Some(rhs.as_int().is_some_and(|right| left == &num_bigint::BigInt::from(right))),
                (None, Some(right)) => Some(lhs.as_int().is_some_and(|left| &num_bigint::BigInt::from(left) == right)),
                (None, None) => None,
            };
            if let Some(same) = same_int {
                if !same {
                    return Ok(false);
                }
                continue;
            }

            let lhs_string = lhs.as_obj().and_then(|id| self.heap.as_string(id));
            let rhs_string = rhs.as_obj().and_then(|id| self.heap.as_string(id));
            match (lhs_string, rhs_string) {
                (Some(left), Some(right)) if left == right => continue,
                (Some(_), _) | (_, Some(_)) => return Ok(false),
                (None, None) => {}
            }

            let lhs_frozen = lhs.as_obj().filter(|id| self.heap.as_frozen_storage(*id).is_some());
            let rhs_frozen = rhs.as_obj().filter(|id| self.heap.as_frozen_storage(*id).is_some());
            match (lhs_frozen, rhs_frozen) {
                (Some(left), Some(right)) => {
                    let (Some(left_type), Some(right_type)) = (self.heap.retained_runtime_type(left), self.heap.retained_runtime_type(right)) else {
                        return Ok(false);
                    };
                    if !crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left_type, right_type) {
                        return Ok(false);
                    }
                    let left = self.heap.as_frozen_storage(left).expect("validated storage");
                    let right = self.heap.as_frozen_storage(right).expect("validated storage");
                    if left.len() != right.len() {
                        return Ok(false);
                    }
                    pending.extend(
                        left.elements()
                            .iter()
                            .copied()
                            .zip(right.elements().iter().copied())
                            .rev()
                            .map(|(a, b)| Work::Compare(a, b)),
                    );
                    continue;
                }
                (Some(_), None) | (None, Some(_)) => return Ok(false),
                (None, None) => {}
            }

            let lhs_tuple = lhs.as_obj().filter(|id| self.heap.is_tuple_like(*id));
            let rhs_tuple = rhs.as_obj().filter(|id| self.heap.is_tuple_like(*id));
            match (lhs_tuple, rhs_tuple) {
                (Some(lhs_id), Some(rhs_id)) => {
                    let tuple_lane_lens = |vm: &VM, id: crate::heap::ObjRef| -> Option<(usize, usize)> {
                        if let Some(meta) = vm.heap.as_metadata_tuple(id) {
                            Some((meta.len as usize, 0))
                        } else {
                            vm.tuple_view(id).map(|v| (v.positional_len(), v.labeled_len()))
                        }
                    };
                    let Some((lhs_pos, lhs_lab)) = tuple_lane_lens(self, lhs_id) else {
                        return Ok(false);
                    };
                    let Some((rhs_pos, rhs_lab)) = tuple_lane_lens(self, rhs_id) else {
                        return Ok(false);
                    };
                    if (lhs_pos, lhs_lab) != (rhs_pos, rhs_lab) {
                        return Ok(false);
                    }
                    if let (Some(left_meta), Some(right_meta)) = (self.heap.as_metadata_tuple(lhs_id), self.heap.as_metadata_tuple(rhs_id))
                        && left_meta == right_meta
                    {
                        continue;
                    }
                    let depth = self.temp_root_depth();
                    self.push_temp_root(lhs);
                    self.push_temp_root(rhs);
                    let lhs_is_meta = self.heap.as_metadata_tuple(lhs_id).is_some();
                    let rhs_is_meta = self.heap.as_metadata_tuple(rhs_id).is_some();
                    let lhs_vals = if lhs_is_meta {
                        let vals = match crate::typing::descriptor_materialize::materialize_metadata_tuple_all(self, lhs_id) {
                            Ok(v) => v,
                            Err(e) => {
                                self.truncate_temp_roots(depth);
                                return Err(e.into());
                            }
                        };
                        for &v in &vals {
                            self.push_temp_root(v);
                        }
                        vals
                    } else {
                        let Some(left) = self.tuple_view(lhs_id) else {
                            self.truncate_temp_roots(depth);
                            return Ok(false);
                        };
                        let vals = left.values();
                        if rhs_is_meta {
                            for &v in &vals {
                                self.push_temp_root(v);
                            }
                        }
                        vals
                    };
                    let rhs_vals = if rhs_is_meta {
                        let vals = match crate::typing::descriptor_materialize::materialize_metadata_tuple_all(self, rhs_id) {
                            Ok(v) => v,
                            Err(e) => {
                                self.truncate_temp_roots(depth);
                                return Err(e.into());
                            }
                        };
                        for &v in &vals {
                            self.push_temp_root(v);
                        }
                        vals
                    } else {
                        let Some(right) = self.tuple_view(rhs_id) else {
                            self.truncate_temp_roots(depth);
                            return Ok(false);
                        };
                        let lhs_labels = if lhs_is_meta {
                            Vec::new()
                        } else {
                            self.tuple_view(lhs_id).map(|v| v.labels().to_vec()).unwrap_or_default()
                        };
                        if lhs_labels != right.labels() {
                            self.truncate_temp_roots(depth);
                            return Ok(false);
                        }
                        right.values()
                    };
                    pending.push(Work::ReleaseRoots(depth));
                    pending.extend(lhs_vals.into_iter().zip(rhs_vals).rev().map(|(a, b)| Work::Compare(a, b)));
                    continue;
                }
                (Some(_), None) | (None, Some(_)) => return Ok(false),
                (None, None) => {}
            }

            let lhs_record = lhs.as_obj().filter(|id| self.heap.as_record(*id).is_some());
            let rhs_record = rhs.as_obj().filter(|id| self.heap.as_record(*id).is_some());
            match (lhs_record, rhs_record) {
                (Some(lhs_id), Some(rhs_id)) => {
                    let Some(left) = self.record_view(lhs_id) else { return Ok(false) };
                    let Some(right) = self.record_view(rhs_id) else { return Ok(false) };
                    if left.logical_keys() != right.logical_keys() {
                        return Ok(false);
                    }
                    for index in (0..left.len()).rev() {
                        let Some((a, b)) = left.logical_value_at(index).zip(right.logical_value_at(index)) else {
                            return Ok(false);
                        };
                        pending.push(Work::Compare(a, b));
                    }
                    continue;
                }
                (Some(_), None) | (None, Some(_)) => return Ok(false),
                (None, None) => {}
            }

            let lhs_pack = lhs.as_obj().filter(|id| self.heap.as_pack(*id).is_some());
            let rhs_pack = rhs.as_obj().filter(|id| self.heap.as_pack(*id).is_some());
            match (lhs_pack, rhs_pack) {
                (Some(lhs_id), Some(rhs_id)) => {
                    let Some(left) = self.pack_view(lhs_id) else { return Ok(false) };
                    let Some(right) = self.pack_view(rhs_id) else { return Ok(false) };
                    if left.positional_len() != right.positional_len() || left.labeled_len() != right.labeled_len() || left.labels() != right.labels() {
                        return Ok(false);
                    }
                    let mut pairs = left.positionals().into_iter().zip(right.positionals()).collect::<Vec<_>>();
                    pairs.extend(left.labeled_values().into_iter().zip(right.labeled_values()));
                    pending.extend(pairs.into_iter().rev().map(|(a, b)| Work::Compare(a, b)));
                    continue;
                }
                (Some(_), None) | (None, Some(_)) => return Ok(false),
                (None, None) => {}
            }

            let data_id = |value: Value| {
                value
                    .as_data_singleton()
                    .or_else(|| value.as_obj().and_then(|id| self.heap.as_data(id).map(|data| data.descriptor)))
            };
            match (data_id(lhs), data_id(rhs)) {
                (Some(left), Some(right)) if left == right => {
                    if let (Some(left), Some(right)) = (lhs.as_obj(), rhs.as_obj()) {
                        let data = self.heap.as_data(left).expect("validated data");
                        let Some(layout) = self.heap.product_layouts.get(data.storage.layout_id()) else {
                            return Ok(false);
                        };
                        let slots = layout.components.iter().map(|comp| comp.logical_index).collect::<Vec<_>>();
                        pending.push(Work::DataSlots {
                            left,
                            right,
                            remaining: slots.into_iter(),
                        });
                    }
                    continue;
                }
                _ => return Ok(false),
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adt::{RuntimeEnumId, RuntimeVariantId};
    use crate::product::{ProductComponentSpec, ProductLayoutSpec, ProductSlotRepr, ProductStorage};
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument};

    fn payload_layout(vm: &mut VM) -> crate::product::ProductLayoutId {
        let layout = ProductLayoutSpec::new(vec![ProductComponentSpec {
            logical_index: 0,
            repr: ProductSlotRepr::Value,
        }])
        .build_layout()
        .unwrap();
        vm.heap.product_layouts.register(layout)
    }

    fn case(vm: &mut VM, layout: crate::product::ProductLayoutId, variant: u32, spec: Option<RuntimeSumSpecializationId>, payload: Value) -> Value {
        let storage = ProductStorage::from_values(layout, vm.heap.product_layouts.get(layout).unwrap(), &[payload]).unwrap();
        Value::obj(vm.heap.alloc_adt_case_with_specialization(RuntimeVariantId::from_raw(variant), storage, spec))
    }

    #[test]
    fn recursive_sum_exactness_is_iterative_and_identity_sensitive() {
        let mut vm = VM::new_native();
        let layout = payload_layout(&mut vm);
        let mut left = Value::int(7);
        let mut right = Value::int(7);
        let mut different = Value::int(8);
        // Far more recursive nodes than a small host stack can accommodate.
        for _ in 0..20_000 {
            left = case(&mut vm, layout, 900, None, left);
            right = case(&mut vm, layout, 900, None, right);
            different = case(&mut vm, layout, 900, None, different);
        }
        let depth = vm.temp_root_depth();
        vm.push_temp_root(left);
        vm.push_temp_root(right);
        vm.push_temp_root(different);
        vm.force_gc();
        assert!(vm.semantic_same(left, right).unwrap());
        assert!(!vm.semantic_same(left, different).unwrap());
        assert_eq!(vm.temp_root_depth(), depth + 3);
        vm.truncate_temp_roots(depth);

        let object = Value::obj(vm.heap.alloc_list(vec![Value::int(1)]));
        let other = Value::obj(vm.heap.alloc_list(vec![Value::int(1)]));
        let a = case(&mut vm, layout, 900, None, object);
        let b = case(&mut vm, layout, 900, None, object);
        let c = case(&mut vm, layout, 900, None, other);
        let d = case(&mut vm, layout, 901, None, object);
        assert!(vm.semantic_same(a, b).unwrap());
        assert!(!vm.semantic_same(a, c).unwrap());
        assert!(!vm.semantic_same(a, d).unwrap());
    }

    #[test]
    fn sum_exactness_checks_specializations_even_for_phantom_arguments() {
        let mut vm = VM::new_native();
        let layout = payload_layout(&mut vm);
        let origin = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.option_class);
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let any = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.any_class);
        let applied = |vm: &mut VM, arg| {
            vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                origin,
                arguments: Box::new([RuntimeStaticArgument::Term(arg)]),
            })
        };
        let int_type = applied(&mut vm, int);
        let any_type = applied(&mut vm, any);
        let enum_id = RuntimeEnumId::from_raw(900);
        let ints = vm.adt_registry.get_or_register_specialization(enum_id, int_type);
        let anys = vm.adt_registry.get_or_register_specialization(enum_id, any_type);
        let a = case(&mut vm, layout, 900, Some(ints), Value::int(7));
        let b = case(&mut vm, layout, 900, Some(ints), Value::int(7));
        let c = case(&mut vm, layout, 900, Some(anys), Value::int(7));
        let untyped = case(&mut vm, layout, 900, None, Value::int(7));
        assert!(vm.semantic_same(a, b).unwrap());
        assert!(!vm.semantic_same(a, c).unwrap());
        assert!(!vm.semantic_same(a, untyped).unwrap());
        assert!(
            !vm.semantic_same(Value::none_with_specialization(ints), Value::none_with_specialization(anys))
                .unwrap()
        );

        let some_int = Value::int(7).wrap_some_with_specialization(ints).unwrap();
        let some_any = Value::int(7).wrap_some_with_specialization(anys).unwrap();
        assert!(!vm.semantic_same(some_int, some_any).unwrap());
    }

    #[test]
    fn nested_options_keep_distinct_inner_exact_types_when_outer_type_is_widened() {
        let mut vm = VM::new_native();
        let origin = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.option_class);
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let any = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.any_class);
        let applied = |vm: &mut VM, arg| {
            vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                origin,
                arguments: Box::new([RuntimeStaticArgument::Term(arg)]),
            })
        };
        let ints = applied(&mut vm, int);
        let anys = applied(&mut vm, any);
        let enum_id = RuntimeEnumId::from_raw(900);
        let ints_spec = vm.adt_registry.get_or_register_specialization(enum_id, ints);
        let anys_spec = vm.adt_registry.get_or_register_specialization(enum_id, anys);

        let left_inner = vm.wrap_some_value(Value::int(7), Some(ints_spec)).unwrap();
        let right_inner = vm.wrap_some_value(Value::int(7), Some(anys_spec)).unwrap();
        assert!(!vm.semantic_same(left_inner, right_inner).unwrap());

        // Both outer applications are Option<Any>, not Option<Option<T>>.
        // Their payloads still carry different exact types.
        let left = vm.wrap_some_value(left_inner, Some(anys_spec)).unwrap();
        let right = vm.wrap_some_value(right_inner, Some(anys_spec)).unwrap();
        assert!(!vm.semantic_same(left, right).unwrap(), "outer widening must not erase inner exactness");
        assert!(vm.semantic_same(left, left).unwrap());
        assert_eq!(vm.runtime_sum_specialization_of(left), Some(anys_spec));
        assert_eq!(vm.runtime_sum_specialization_of(right), Some(anys_spec));

        // Unwrapping recovers each exact inner specialization without inference.
        let unwrapped_left = vm.unwrap_some_value(left).expect("outer Some");
        let unwrapped_right = vm.unwrap_some_value(right).expect("outer Some");
        assert_eq!(vm.runtime_sum_specialization_of(unwrapped_left), Some(ints_spec));
        assert_eq!(vm.runtime_sum_specialization_of(unwrapped_right), Some(anys_spec));
        assert!(!vm.semantic_same(unwrapped_left, unwrapped_right).unwrap());
        assert!(vm.semantic_same(unwrapped_left, left_inner).unwrap());
        assert!(vm.semantic_same(unwrapped_right, right_inner).unwrap());

        // Value equality, rendering, and class identity agree with immediate Some.
        assert!(left.value_eq(&right, &vm.heap));
        assert_eq!(left.to_string(&vm), "Some(Some(7))");
        assert_eq!(left.class(&vm), vm.universe.classes.some_class);
        assert_eq!(
            crate::typing::reify::runtime_type_of_value(&mut vm, left),
            anys,
            "outer reflected runtime type remains Option<Any>"
        );
        assert_eq!(
            crate::typing::reify::runtime_type_of_value(&mut vm, unwrapped_left),
            ints,
            "inner reflected runtime type remains Option<Int>"
        );
        assert_eq!(
            crate::typing::reify::runtime_type_of_value(&mut vm, unwrapped_right),
            anys,
            "inner reflected runtime type remains Option<Any>"
        );

        // GC tracing retains boxed OptionSome and its heap payload.
        let payload_str = Value::obj(vm.heap.alloc_string("alive".to_owned()));
        let inner_heap = vm.wrap_some_value(payload_str, Some(anys_spec)).unwrap();
        let outer_heap = vm.wrap_some_value(inner_heap, Some(anys_spec)).unwrap();
        let depth = vm.temp_root_depth();
        vm.push_temp_root(outer_heap);
        vm.force_gc();
        let recovered_inner = vm.unwrap_some_value(outer_heap).expect("outer survives GC");
        let recovered_payload = vm.unwrap_some_value(recovered_inner).expect("inner survives GC");
        assert_eq!(recovered_payload.to_string(&vm), "alive");
        vm.truncate_temp_roots(depth);
    }

    #[test]
    fn frozen_storage_exactness_composes_with_recursive_sum_and_option_payloads() {
        use crate::heap::{Object, VectorObject};

        let mut vm = VM::new_native();
        let layout = payload_layout(&mut vm);
        let origin = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.frozen_storage_class);
        let any = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.any_class);
        let storage_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: Box::new([RuntimeStaticArgument::Term(any)]),
        });
        let storage = |vm: &mut VM, payload: Value| {
            let value = Value::obj(vm.heap.alloc(Object::FrozenStorage(VectorObject::new(Box::new([payload])))));
            vm.retain_value_runtime_type(value, storage_type);
            value
        };
        let mut a = Value::int(7);
        let mut b = Value::int(7);
        let mut c = Value::int(8);
        for _ in 0..256 {
            a = storage(&mut vm, a.wrap_some().unwrap());
            b = storage(&mut vm, b.wrap_some().unwrap());
            c = storage(&mut vm, c.wrap_some().unwrap());
            a = case(&mut vm, layout, 900, None, a);
            b = case(&mut vm, layout, 900, None, b);
            c = case(&mut vm, layout, 900, None, c);
        }
        let depth = vm.temp_root_depth();
        for value in [a, b, c] {
            vm.push_temp_root(value);
        }
        vm.force_gc();
        assert!(vm.semantic_same(a, b).unwrap());
        assert!(!vm.semantic_same(a, c).unwrap());
        assert_eq!(vm.temp_root_depth(), depth + 3);
        vm.truncate_temp_roots(depth);
    }

    #[test]
    fn compressed_options_compare_payload_content_without_walking_wrapper_depth() {
        let mut vm = VM::new_native();
        let left = vm.alloc_string_value("same".into());
        let right = vm.alloc_string_value("same".into());
        let different = vm.alloc_string_value("different".into());
        let wrap = |v: Value| v.with_some_depth(u32::MAX);
        assert!(vm.semantic_same(wrap(left), wrap(right)).unwrap());
        assert!(!vm.semantic_same(wrap(left), wrap(different)).unwrap());
        assert!(!vm.semantic_same(wrap(left), right.with_some_depth(u32::MAX - 1)).unwrap());
        assert!(!vm.semantic_same(wrap(left), left).unwrap());
    }
}
