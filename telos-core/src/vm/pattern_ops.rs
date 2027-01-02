//! Pure pattern-matching VM opcode executors (MATCH001.C1.P3).
//!
//! Every operation in this module is pure: it performs zero user message sends
//! (`hash`, `==`, indexing, etc.) and never mutates source containers.

use std::cmp::Ordering;

use num_bigint::BigInt;

use crate::error::{RuntimeError, VmDriveResult};
use crate::heap::ObjRef;
use crate::heap::persistent_hash::{self, MAX_SHIFT, PersistentHashNode};
use crate::primitive::persistent_keyed;
use crate::typing::handle::RuntimeTypeRef;
use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument};
use crate::value::Value;
use crate::vm::VM;

/// Owner bitmask flags for [`Bytecode::MatchSequenceShape`].
const SEQ_OWNER_LIST: u8 = 1;
const SEQ_OWNER_ARRAY: u8 = 2;
const SEQ_OWNER_VECTOR: u8 = 4;

/// Mode values for [`Bytecode::SliceTupleRest`].
const TUPLE_SLICE_POSITIONAL_TAIL: u8 = 0;
const TUPLE_SLICE_LABELED_TAIL: u8 = 1;
const TUPLE_SLICE_COMPLETE_TAIL: u8 = 2;

/// Compares two integer `Value`s (`Int` or `LargeInt`) without user dispatch.
/// Returns `None` if either value is not an exact integer (e.g. `Float`).
fn compare_int_values(vm: &VM, lhs: Value, rhs: Value) -> Option<Ordering> {
    if let (Some(a), Some(b)) = (lhs.as_int(), rhs.as_int()) {
        return Some(a.cmp(&b));
    }
    let lhs_big = value_to_bigint(vm, lhs)?;
    let rhs_big = value_to_bigint(vm, rhs)?;
    Some(lhs_big.cmp(&rhs_big))
}

fn value_to_bigint(vm: &VM, value: Value) -> Option<BigInt> {
    if let Some(n) = value.as_int() {
        return Some(BigInt::from(n));
    }
    let id = value.as_obj()?;
    vm.heap.as_large_int(id).cloned()
}

/// Computes the canonical pure-Rust hash matching `primitive/{number,boolean,char,symbol,string}.rs`.
/// Returns `None` for non-primitive keys that require user `hash` dispatch.
fn canonical_static_key_hash(vm: &VM, key: Value) -> Option<i64> {
    if let Some(n) = key.as_int() {
        return Some(((n as u64) & 0x1F_FFFF_FFFF_FFFF) as i64);
    }
    if let Some(val) = key.as_float() {
        let bits = if val == 0.0 {
            0u64
        } else if val.is_finite() && val.fract() == 0.0 && val.abs() < 9_007_199_254_740_992.0 {
            (val as i64) as u64
        } else {
            val.to_bits()
        };
        return Some((bits & 0x1F_FFFF_FFFF_FFFF) as i64);
    }
    if let Some(b) = key.as_bool() {
        return Some(i64::from(b));
    }
    if let Some(ch) = key.as_char() {
        return Some(ch as u32 as i64);
    }
    if let Some(sym) = key.symbol_value() {
        return Some((u64::from(sym.0) & 0x1F_FFFF_FFFF_FFFF) as i64);
    }
    if let Some(id) = key.as_obj() {
        if let Some(s) = vm.heap.as_string(id) {
            return Some((u64::from(s.hash()) & 0x1F_FFFF_FFFF_FFFF) as i64);
        }
        if let Some(b) = vm.heap.as_large_int(id) {
            use std::hash::Hasher;
            let mut state = telos_type_meta::stable_hash::StableHasher::new();
            std::hash::Hash::hash(b, &mut state);
            return Some((state.finish() & 0x1F_FFFF_FFFF_FFFF) as i64);
        }
    }
    None
}

/// Pure-Rust HAMT descent over `PersistentHashNode` with zero user sends.
fn pure_hamt_lookup(vm: &VM, root: Option<ObjRef>, key: Value, hash: i64) -> Option<Value> {
    let mut current = root?;
    let mut shift = 0u32;
    loop {
        let node = vm.heap.as_persistent_hash_node(current)?;
        match node {
            PersistentHashNode::Leaf {
                hash: leaf_hash,
                key: leaf_key,
                payload,
            } => {
                if *leaf_hash == hash && crate::value::same_value_zero(*leaf_key, key, &vm.heap) {
                    return Some(*payload);
                }
                return None;
            }
            PersistentHashNode::Collision { hash: collision_hash, entries } => {
                if *collision_hash != hash {
                    return None;
                }
                for (entry_key, payload) in entries.iter() {
                    if crate::value::same_value_zero(*entry_key, key, &vm.heap) {
                        return Some(*payload);
                    }
                }
                return None;
            }
            PersistentHashNode::Branch { bitmap, children } => {
                if shift > MAX_SHIFT {
                    return None;
                }
                let frag = persistent_hash::fragment(hash, shift);
                let bit = persistent_hash::child_bit(frag);
                if (bitmap & bit) == 0 {
                    return None;
                }
                let idx = persistent_hash::compact_index(*bitmap, bit);
                current = *children.get(idx)?;
                shift += persistent_hash::BITS;
            }
        }
    }
}

impl VM {
    fn pop_pattern_value(&mut self, opcode: &str) -> Result<Value, RuntimeError> {
        self.stack.pop().ok_or_else(|| RuntimeError::Internal(format!("{opcode}: stack underflow")))
    }

    /// `MatchIntRange { has_lower, has_upper, inclusive_upper }`
    ///
    /// Stack: `[subject, lower?, upper?] -> [Bool]`.
    pub(super) fn exec_match_int_range(&mut self, has_lower: bool, has_upper: bool, inclusive_upper: bool) -> VmDriveResult<()> {
        let upper = if has_upper { Some(self.pop_pattern_value("MatchIntRange")?) } else { None };
        let lower = if has_lower { Some(self.pop_pattern_value("MatchIntRange")?) } else { None };
        let raw_subject = self.pop_pattern_value("MatchIntRange")?;
        let subject = self.unwrap_existential(raw_subject);

        let is_int = subject.as_int().is_some() || subject.as_obj().is_some_and(|id| self.heap.as_large_int(id).is_some());
        if !is_int {
            self.stack.push(Value::bool(false));
            return Ok(());
        }

        let mut matched = true;
        if let Some(low) = lower {
            let low = self.unwrap_existential(low);
            matched = matches!(compare_int_values(self, subject, low), Some(Ordering::Equal | Ordering::Greater));
        }
        if matched && let Some(high) = upper {
            let high = self.unwrap_existential(high);
            matched = match compare_int_values(self, subject, high) {
                Some(Ordering::Less) => true,
                Some(Ordering::Equal) => inclusive_upper,
                _ => false,
            };
        }
        self.stack.push(Value::bool(matched));
        Ok(())
    }

    /// `MatchCharRange { min_scalar, max_scalar }`
    ///
    /// Stack: `[subject] -> [Bool]`.
    pub(super) fn exec_match_char_range(&mut self, min_scalar: u32, max_scalar: u32) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("MatchCharRange")?;
        let subject = self.unwrap_existential(raw_subject);
        let matched = subject.as_char().is_some_and(|ch| (min_scalar..=max_scalar).contains(&(ch as u32)));
        self.stack.push(Value::bool(matched));
        Ok(())
    }

    /// `MatchSelectorPattern(pattern_const)`
    ///
    /// Stack: `[subject] -> [Bool]`.
    pub(super) fn exec_match_selector_pattern(&mut self, pattern_val: Value) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("MatchSelectorPattern")?;
        let subject = self.unwrap_existential(raw_subject);
        let Some(pattern_obj) = pattern_val.as_obj().and_then(|id| self.heap.as_selector_pattern(id)) else {
            return Err(RuntimeError::Internal("MatchSelectorPattern constant must be SelectorPattern".into()).into());
        };
        let matched = self
            .decode_selector_value(subject)
            .is_some_and(|selector| pattern_obj.runtime.matches_selector(&selector, &self.interner));
        self.stack.push(Value::bool(matched));
        Ok(())
    }

    /// `MatchTupleShape { min_pos, pos_open, min_lab, lab_open }`
    ///
    /// Stack: `[subject] -> [Bool]`.
    pub(super) fn exec_match_tuple_shape(&mut self, min_pos: u16, pos_open: bool, min_lab: u16, lab_open: bool) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("MatchTupleShape")?;
        let subject = self.unwrap_existential(raw_subject);
        let (pos_len, lab_len) = if subject.is_unit() {
            (0usize, 0usize)
        } else if let Some(id) = subject.as_obj() {
            if let Some(meta) = self.heap.as_metadata_tuple(id) {
                (meta.len as usize, 0usize)
            } else if let Some(view) = self.tuple_view(id) {
                (view.positional_len(), view.labeled_len())
            } else {
                self.stack.push(Value::bool(false));
                return Ok(());
            }
        } else {
            self.stack.push(Value::bool(false));
            return Ok(());
        };
        let min_pos = usize::from(min_pos);
        let min_lab = usize::from(min_lab);
        let pos_ok = if pos_open { pos_len >= min_pos } else { pos_len == min_pos };
        let lab_ok = if lab_open { lab_len >= min_lab } else { lab_len == min_lab };
        self.stack.push(Value::bool(pos_ok && lab_ok));
        Ok(())
    }

    /// `CheckTupleLabelAt { index, label }`
    ///
    /// Stack: `[subject] -> [Bool]`.
    pub(super) fn exec_check_tuple_label_at(&mut self, index: u16, label_val: Value) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("CheckTupleLabelAt")?;
        let subject = self.unwrap_existential(raw_subject);
        let Some(expected_label) = label_val.symbol_value() else {
            return Err(RuntimeError::Internal("CheckTupleLabelAt constant must be Symbol".into()).into());
        };
        let matched = self
            .tuple_view_value(subject)
            .and_then(|view| view.labels().get(usize::from(index)).copied())
            .is_some_and(|actual| actual == expected_label);
        self.stack.push(Value::bool(matched));
        Ok(())
    }

    /// `SliceTupleRest { pos_skip, lab_skip, mode }`
    ///
    /// Stack: `[subject] -> [Tuple]`.
    /// Mode: 0 = PositionalTail, 1 = LabeledTail, 2 = CompleteTail.
    pub(super) fn exec_slice_tuple_rest(&mut self, pos_skip: u16, lab_skip: u16, mode: u8) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("SliceTupleRest")?;
        let subject = self.unwrap_existential(raw_subject);
        let root_depth = self.temp_root_depth();
        self.push_temp_root(subject);
        let result = (|| -> Result<Value, RuntimeError> {
            if subject.is_unit() {
                if pos_skip == 0 && lab_skip == 0 {
                    return Ok(Value::unit());
                }
                return Err(RuntimeError::Internal("SliceTupleRest skip out of bounds on Unit".into()));
            }
            let Some(id) = subject.as_obj() else {
                return Err(RuntimeError::Internal("SliceTupleRest expects a Tuple value".into()));
            };
            if let Some(meta) = self.heap.as_metadata_tuple(id) {
                let (sequence, meta_start, meta_len) = (meta.sequence.clone(), meta.start, meta.len);
                let skip = usize::from(pos_skip);
                let avail = meta_len as usize;
                if mode != TUPLE_SLICE_POSITIONAL_TAIL && mode != TUPLE_SLICE_COMPLETE_TAIL {
                    if lab_skip != 0 {
                        return Err(RuntimeError::Internal("SliceTupleRest labeled skip out of bounds on MetadataTuple".into()));
                    }
                    return Ok(Value::unit());
                }
                if skip > avail || lab_skip != 0 {
                    return Err(RuntimeError::Internal("SliceTupleRest skip out of bounds on MetadataTuple".into()));
                }
                let rem = avail - skip;
                if rem == 0 {
                    return Ok(Value::unit());
                }
                if skip == 0 {
                    return Ok(subject);
                }
                return Ok(Value::obj(self.heap.alloc_metadata_tuple(sequence, meta_start + skip as u32, rem as u32)));
            }
            let Some(view) = self.tuple_view(id) else {
                return Err(RuntimeError::Internal("SliceTupleRest expects a Tuple value".into()));
            };
            let avail_pos = view.positional_len();
            let avail_lab = view.labeled_len();
            let (pos_offset, pos_len, lab_offset, lab_len) = match mode {
                TUPLE_SLICE_POSITIONAL_TAIL => {
                    let skip = usize::from(pos_skip);
                    if skip > avail_pos {
                        return Err(RuntimeError::Internal("SliceTupleRest positional skip out of bounds".into()));
                    }
                    (skip as u32, (avail_pos - skip) as u32, 0u32, 0u32)
                }
                TUPLE_SLICE_LABELED_TAIL => {
                    let skip = usize::from(lab_skip);
                    if skip > avail_lab {
                        return Err(RuntimeError::Internal("SliceTupleRest labeled skip out of bounds".into()));
                    }
                    (0u32, 0u32, skip as u32, (avail_lab - skip) as u32)
                }
                TUPLE_SLICE_COMPLETE_TAIL => {
                    let p_skip = usize::from(pos_skip);
                    let l_skip = usize::from(lab_skip);
                    if p_skip > avail_pos || l_skip > avail_lab {
                        return Err(RuntimeError::Internal("SliceTupleRest skip out of bounds".into()));
                    }
                    (p_skip as u32, (avail_pos - p_skip) as u32, l_skip as u32, (avail_lab - l_skip) as u32)
                }
                _ => {
                    return Err(RuntimeError::Internal(format!("SliceTupleRest invalid mode {mode}")));
                }
            };
            crate::product::finish_tuple_slice(self, subject, pos_offset, pos_len, lab_offset, lab_len)
                .map_err(|err| crate::product::runtime_error(self, "SliceTupleRest", err))
        })();
        self.truncate_temp_roots(root_depth);
        self.stack.push(result?);
        Ok(())
    }

    /// `MatchRecordShape { min_fields, open }`
    ///
    /// Stack: `[subject] -> [Bool]`.
    pub(super) fn exec_match_record_shape(&mut self, min_fields: u16, open: bool) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("MatchRecordShape")?;
        let subject = self.unwrap_existential(raw_subject);
        let Some(view) = self.record_view_value(subject) else {
            self.stack.push(Value::bool(false));
            return Ok(());
        };
        let len = view.len();
        let min_fields = usize::from(min_fields);
        let matched = if open { len >= min_fields } else { len == min_fields };
        self.stack.push(Value::bool(matched));
        Ok(())
    }

    /// `TryGetRecordField`
    ///
    /// Stack: `[record, key] -> [value_or_nil, found_bool]`.
    pub(super) fn exec_try_get_record_field(&mut self) -> VmDriveResult<()> {
        let key = self.pop_pattern_value("TryGetRecordField")?;
        let raw_record = self.pop_pattern_value("TryGetRecordField")?;
        let record = self.unwrap_existential(raw_record);
        let Some(view) = self.record_view_value(record) else {
            self.stack.push(Value::nil());
            self.stack.push(Value::bool(false));
            return Ok(());
        };
        match view.get_by_value(self, key)? {
            Some(value) => {
                self.stack.push(value);
                self.stack.push(Value::bool(true));
            }
            None => {
                self.stack.push(Value::nil());
                self.stack.push(Value::bool(false));
            }
        }
        Ok(())
    }

    /// `SliceRecordRest(excluded_count)`
    ///
    /// Stack: `[record, key_0, ..., key_{n-1}] -> [Record]`.
    pub(super) fn exec_slice_record_rest(&mut self, excluded_count: u16) -> VmDriveResult<()> {
        let count = usize::from(excluded_count);
        if self.stack.len() < count + 1 {
            return Err(RuntimeError::Internal("SliceRecordRest: stack underflow".into()).into());
        }
        let mut excluded = Vec::with_capacity(count);
        for _ in 0..count {
            excluded.push(self.pop_pattern_value("SliceRecordRest")?);
        }
        excluded.reverse();
        let raw_record = self.pop_pattern_value("SliceRecordRest")?;
        let record = self.unwrap_existential(raw_record);

        let root_depth = self.temp_root_depth();
        self.push_temp_root(record);
        for &key in &excluded {
            self.push_temp_root(key);
        }

        let result = (|| -> Result<Value, RuntimeError> {
            let Some(view) = self.record_view_value(record) else {
                return Err(RuntimeError::Internal("SliceRecordRest expects a Record value".into()));
            };
            let entries = view.entries();
            let mut remaining = Vec::with_capacity(entries.len());
            for (field_key, value) in entries {
                let mut is_excluded = false;
                for &excluded_key in &excluded {
                    if crate::product::compare_field_key_to_value(self, &field_key, excluded_key)? == Ordering::Equal {
                        is_excluded = true;
                        break;
                    }
                }
                if !is_excluded {
                    remaining.push((field_key, value));
                }
            }
            if remaining.is_empty() {
                return Ok(Value::empty_record());
            }
            crate::product::finish_record(self, remaining).map_err(|err| crate::product::runtime_error(self, "SliceRecordRest", err))
        })();
        self.truncate_temp_roots(root_depth);
        self.stack.push(result?);
        Ok(())
    }

    /// `MatchSequenceShape { min_len, open, owner_mask }`
    ///
    /// Stack: `[subject] -> [Bool]`.
    /// Owner mask: List = 1, Array = 2, Vector = 4.
    pub(super) fn exec_match_sequence_shape(&mut self, min_len: u32, open: bool, owner_mask: u8) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("MatchSequenceShape")?;
        let subject = self.unwrap_existential(raw_subject);
        let len = sequence_len_matching_mask(self, subject, owner_mask);
        let Some(len) = len else {
            self.stack.push(Value::bool(false));
            return Ok(());
        };
        let min_len = min_len as usize;
        let matched = if open { len >= min_len } else { len == min_len };
        self.stack.push(Value::bool(matched));
        Ok(())
    }

    /// `GetSequenceElement(index)`
    ///
    /// Stack: `[subject] -> [value]`.
    pub(super) fn exec_get_sequence_element(&mut self, index: u32) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("GetSequenceElement")?;
        let subject = self.unwrap_existential(raw_subject);
        let idx = index as usize;
        let value = sequence_element_at(self, subject, idx)
            .ok_or_else(|| RuntimeError::Internal("GetSequenceElement index out of bounds or invalid sequence".into()))?;
        self.stack.push(value);
        Ok(())
    }

    /// `SliceSequenceRest(start)`
    ///
    /// Stack: `[subject] -> [Array]`.
    ///
    /// R7: always allocates a fresh mutable `Array` snapshot.
    /// R6: when slicing a `Vector<T, N>` carrying a retained runtime type,
    /// re-derives `Vector<T, N - start>` and attaches it to the result.
    pub(super) fn exec_slice_sequence_rest(&mut self, start: u32) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("SliceSequenceRest")?;
        let subject = self.unwrap_existential(raw_subject);
        let root_depth = self.temp_root_depth();
        self.push_temp_root(subject);
        let result = (|| -> Result<Value, RuntimeError> {
            let start = start as usize;
            let Some(id) = subject.as_obj() else {
                return Err(RuntimeError::Internal("SliceSequenceRest expects List, Array, or Vector".into()));
            };
            let (tail, kind) = if let Some(list) = self.heap.as_list(id) {
                if start > list.len() {
                    return Err(RuntimeError::Internal("SliceSequenceRest start out of bounds".into()));
                }
                (list.elements()[start..].to_vec(), 0u8)
            } else if let Some(array) = self.heap.as_array(id) {
                if start > array.len() {
                    return Err(RuntimeError::Internal("SliceSequenceRest start out of bounds".into()));
                }
                (array.elements()[start..].to_vec(), 1u8)
            } else if let Some(vector) = self.heap.as_vector(id) {
                if start > vector.len() {
                    return Err(RuntimeError::Internal("SliceSequenceRest start out of bounds".into()));
                }
                (vector.elements()[start..].to_vec(), 2u8)
            } else {
                return Err(RuntimeError::Internal("SliceSequenceRest expects List, Array, or Vector".into()));
            };
            let new_len = tail.len();
            let result_val = match kind {
                0 => {
                    let val = Value::obj(self.heap.alloc_list(tail));
                    if let Some(source_type) = self.heap.retained_runtime_type(id) {
                        self.retain_value_runtime_type(val, source_type);
                    }
                    val
                }
                1 => {
                    let val = Value::obj(self.heap.alloc_array(tail));
                    if let Some(source_type) = self.heap.retained_runtime_type(id) {
                        self.retain_value_runtime_type(val, source_type);
                    }
                    val
                }
                _ => {
                    let val = Value::obj(self.heap.alloc_vector(tail));
                    self.rederive_vector_slice_runtime_type(id, val, new_len);
                    val
                }
            };
            Ok(result_val)
        })();
        self.truncate_temp_roots(root_depth);
        self.stack.push(result?);
        Ok(())
    }

    fn rederive_vector_slice_runtime_type(&mut self, source_id: ObjRef, result_val: Value, new_len: usize) {
        let Some(source_type) = self.heap.retained_runtime_type(source_id) else {
            return;
        };
        let (origin, elem_arg) = match source_type {
            RuntimeTypeRef::Overlay(id) => match self.runtime_typing_context.overlay.type_node(id) {
                Some(RuntimeOverlayTypeNode::Applied { origin, arguments }) if arguments.len() >= 2 => (*origin, arguments[0].clone()),
                _ => return,
            },
            RuntimeTypeRef::Base { pool, node } => {
                let Some(loaded) = self.typing_registry.get_pool(pool) else {
                    return;
                };
                let Some(entry) = loaded.bundle.types.get(node.0 as usize) else {
                    return;
                };
                let telos_type_meta::type_node::TypeNode::Applied { origin, arguments } = &entry.form else {
                    return;
                };
                if arguments.len() < 2 {
                    return;
                }
                let origin_ref = RuntimeTypeRef::Base { pool, node: *origin };
                let elem_arg = match &arguments[0] {
                    telos_type_meta::type_node::StaticArgumentRef::Term(ty) => RuntimeStaticArgument::Term(RuntimeTypeRef::Base { pool, node: *ty }),
                    _ => return,
                };
                (origin_ref, elem_arg)
            }
        };
        let (len_pool, len_node) = self.typing_registry.intern_static_int(new_len as i64);
        let new_type = self.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: Box::new([
                elem_arg,
                RuntimeStaticArgument::Value {
                    pool: len_pool,
                    node: len_node,
                },
            ]),
        });
        self.retain_value_runtime_type(result_val, new_type);
    }

    /// `MatchMapShape { empty_only }`
    ///
    /// Stack: `[subject] -> [Bool]`.
    /// Matches persistent `Object::Map(_)` only (never `MutMap`).
    pub(super) fn exec_match_map_shape(&mut self, empty_only: bool) -> VmDriveResult<()> {
        let raw_subject = self.pop_pattern_value("MatchMapShape")?;
        let subject = self.unwrap_existential(raw_subject);
        let matched = match subject.as_obj().and_then(|id| self.heap.as_map(id)) {
            Some(map) => !empty_only || map.is_empty(),
            None => false,
        };
        self.stack.push(Value::bool(matched));
        Ok(())
    }

    /// `TryGetMapStaticKey`
    ///
    /// Stack: `[map, key] -> [value_or_nil, found_bool]`.
    /// Pure-Rust HAMT lookup over persistent `Object::Map` with zero user sends.
    pub(super) fn exec_try_get_map_static_key(&mut self) -> VmDriveResult<()> {
        let key = self.pop_pattern_value("TryGetMapStaticKey")?;
        let raw_map = self.pop_pattern_value("TryGetMapStaticKey")?;
        let map_val = self.unwrap_existential(raw_map);
        let Some(map) = map_val.as_obj().and_then(|id| self.heap.as_map(id)) else {
            self.stack.push(Value::nil());
            self.stack.push(Value::bool(false));
            return Ok(());
        };
        let Some(hash) = canonical_static_key_hash(self, key) else {
            self.stack.push(Value::nil());
            self.stack.push(Value::bool(false));
            return Ok(());
        };
        match pure_hamt_lookup(self, map.root(), key, hash).and_then(|payload| payload.as_obj()) {
            Some(entry) => {
                self.stack.push(persistent_keyed::entry_value(&self.heap, entry));
                self.stack.push(Value::bool(true));
            }
            None => {
                self.stack.push(Value::nil());
                self.stack.push(Value::bool(false));
            }
        }
        Ok(())
    }
}

fn sequence_len_matching_mask(vm: &VM, subject: Value, owner_mask: u8) -> Option<usize> {
    let id = subject.as_obj()?;
    if (owner_mask & SEQ_OWNER_LIST) != 0
        && let Some(list) = vm.heap.as_list(id)
    {
        return Some(list.len());
    }
    if (owner_mask & SEQ_OWNER_ARRAY) != 0
        && let Some(array) = vm.heap.as_array(id)
    {
        return Some(array.len());
    }
    if (owner_mask & SEQ_OWNER_VECTOR) != 0
        && let Some(vector) = vm.heap.as_vector(id)
    {
        return Some(vector.len());
    }
    None
}

fn sequence_element_at(vm: &VM, subject: Value, index: usize) -> Option<Value> {
    let id = subject.as_obj()?;
    if let Some(list) = vm.heap.as_list(id) {
        return list.get(index);
    }
    if let Some(array) = vm.heap.as_array(id) {
        return array.get(index);
    }
    if let Some(vector) = vm.heap.as_vector(id) {
        return vector.get(index);
    }
    None
}
