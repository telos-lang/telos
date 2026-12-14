//! Registry-aware read views for materialized anonymous products.

use super::{ProductShape, ProductShapeId};
use crate::heap::ObjRef;
use crate::interner::Symbol;
use crate::value::Value;
use crate::vm::VM;
use telos_semantic::field_key::FieldKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TupleReadError {
    MissingBacking,
    OutOfBounds,
    CorruptSlot,
}

/// Read-only view over a materialized Tuple (dense root or O(1) root-relative slice).
pub struct TupleView<'a> {
    object: Option<&'a crate::heap::TupleObject>,
    shape: Option<&'a super::TupleProductShape>,
    layout: Option<&'a super::ProductLayout>,
    pos_start: usize,
    pos_len: usize,
    lab_start: usize,
    lab_len: usize,
}

impl<'a> TupleView<'a> {
    fn empty() -> Self {
        Self {
            object: None,
            shape: None,
            layout: None,
            pos_start: 0,
            pos_len: 0,
            lab_start: 0,
            lab_len: 0,
        }
    }

    fn load(&self, root_index: usize) -> Option<Value> {
        self.object?.storage().load_component(self.layout?, root_index as u32).ok()
    }

    pub fn len(&self) -> usize {
        self.pos_len + self.lab_len
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn positional_len(&self) -> usize {
        self.pos_len
    }

    pub fn labeled_len(&self) -> usize {
        self.lab_len
    }

    pub fn get(&self, index: usize) -> Option<Value> {
        if index < self.pos_len {
            return self.load(self.pos_start + index);
        }
        let lab_offset = index - self.pos_len;
        if lab_offset < self.lab_len {
            let root_pos_len = self.shape?.positional_len as usize;
            return self.load(root_pos_len + self.lab_start + lab_offset);
        }
        None
    }

    pub fn values(&self) -> Vec<Value> {
        (0..self.len()).filter_map(|index| self.get(index)).collect()
    }

    pub fn positionals(&self) -> Vec<Value> {
        (0..self.pos_len).filter_map(|index| self.get(index)).collect()
    }

    pub fn labeled_values(&self) -> Vec<Value> {
        (self.pos_len..self.len()).filter_map(|index| self.get(index)).collect()
    }

    pub fn labels(&self) -> &[Symbol] {
        let Some(shape) = self.shape else {
            return &[];
        };
        shape.labels.get(self.lab_start..self.lab_start + self.lab_len).unwrap_or(&[])
    }

    #[inline]
    pub fn load_slot_checked(&self, root_index: usize) -> Result<Value, TupleReadError> {
        let object = self.object.ok_or(TupleReadError::MissingBacking)?;
        let layout = self.layout.ok_or(TupleReadError::MissingBacking)?;
        object
            .storage()
            .load_component(layout, root_index as u32)
            .map_err(|_| TupleReadError::CorruptSlot)
    }

    #[inline]
    pub fn load_total_checked(&self, index: usize) -> Result<Value, TupleReadError> {
        if index < self.pos_len {
            return self.load_slot_checked(self.pos_start + index);
        }
        let lab_offset = index - self.pos_len;
        if lab_offset < self.lab_len {
            let root_pos_len = self.shape.ok_or(TupleReadError::MissingBacking)?.positional_len as usize;
            return self.load_slot_checked(root_pos_len + self.lab_start + lab_offset);
        }
        Err(TupleReadError::OutOfBounds)
    }

    #[inline]
    pub fn find_label_offset(&self, label: Symbol) -> Option<usize> {
        self.shape?.find_label_offset(self.lab_start, self.lab_len, label)
    }

    pub fn get_label(&self, label: Symbol) -> Option<Value> {
        self.find_label_offset(label)
            .and_then(|offset| self.get(self.pos_len + offset))
    }

    pub fn labeled_entries(&self) -> Vec<(Symbol, Value)> {
        self.labels().iter().copied().zip(self.labeled_values()).collect()
    }
}

/// Read-only view over a materialized Record and its shared metadata.
pub struct RecordView<'a> {
    object: Option<&'a crate::heap::RecordObject>,
    shape: Option<&'a super::RecordProductShape>,
    layout: Option<&'a super::ProductLayout>,
}

impl<'a> RecordView<'a> {
    fn empty() -> Self {
        Self {
            object: None,
            shape: None,
            layout: None,
        }
    }

    pub fn len(&self) -> usize {
        self.shape.map_or(0, super::RecordProductShape::len)
    }

    pub fn is_empty(&self) -> bool {
        self.shape.is_none_or(super::RecordProductShape::is_empty)
    }

    pub fn logical_keys(&self) -> &[FieldKey] {
        self.shape.map_or(&[], |shape| shape.logical_keys.as_ref())
    }

    pub fn presentation_key(&self, index: usize) -> Option<&FieldKey> {
        self.shape?.presentation_key(index)
    }

    pub fn logical_value_at(&self, index: usize) -> Option<Value> {
        let (Some(object), Some(shape), Some(layout)) = (self.object, self.shape, self.layout) else {
            return None;
        };
        (index < shape.logical_keys.len())
            .then(|| object.storage().load_component(layout, index as u32).ok())
            .flatten()
    }

    pub fn values(&self) -> Vec<Value> {
        (0..self.len())
            .filter_map(|index| {
                let logical = *self.shape?.presentation_to_logical.get(index)? as usize;
                self.logical_value_at(logical)
            })
            .collect()
    }

    pub fn get(&self, key: &FieldKey) -> Option<Value> {
        let shape = self.shape?;
        let logical = shape.lookup_logical_index_by(|candidate| candidate.canonical_cmp(key))?;
        self.logical_value_at(logical as usize)
    }

    pub fn get_by_value(&self, vm: &VM, key: Value) -> Result<Option<Value>, crate::error::RuntimeError> {
        crate::product::validate_field_key_value(vm, key)?;
        let Some(shape) = self.shape else {
            return Ok(None);
        };
        let mut low = 0;
        let mut high = shape.logical_keys.len();
        while low < high {
            let mid = low + (high - low) / 2;
            match crate::product::compare_field_key_to_value(vm, &shape.logical_keys[mid], key)? {
                std::cmp::Ordering::Less => low = mid + 1,
                std::cmp::Ordering::Greater => high = mid,
                std::cmp::Ordering::Equal => return Ok(self.logical_value_at(mid)),
            }
        }
        Ok(None)
    }

    pub fn entries(&self) -> Vec<(FieldKey, Value)> {
        let values = self.values();
        (0..self.len())
            .filter_map(|index| Some((self.presentation_key(index)?.clone(), values.get(index).copied()?)))
            .collect()
    }
}

fn product_metadata(vm: &VM, descriptor_id: super::RuntimeAnonymousProductDescriptorId) -> Option<(ProductShapeId, &super::ProductLayout)> {
    let descriptor = vm.anonymous_product_descriptors.get(descriptor_id)?;
    let layout = vm.heap.product_layouts.get(descriptor.layout)?;
    Some((descriptor.shape, layout))
}

impl VM {
    pub fn tuple_view(&self, id: ObjRef) -> Option<TupleView<'_>> {
        if let Some(object) = self.heap.as_tuple(id) {
            let (shape_id, layout) = product_metadata(self, object.descriptor())?;
            let Some(ProductShape::Tuple(shape)) = self.product_shapes.get(shape_id) else {
                return None;
            };
            return Some(TupleView {
                object: Some(object),
                shape: Some(shape),
                layout: Some(layout),
                pos_start: 0,
                pos_len: shape.positional_len as usize,
                lab_start: 0,
                lab_len: shape.labels.len(),
            });
        }
        let slice = self.heap.as_tuple_slice(id)?;
        let root_obj = self.heap.as_tuple(slice.root())?;
        let (shape_id, layout) = product_metadata(self, root_obj.descriptor())?;
        let Some(ProductShape::Tuple(shape)) = self.product_shapes.get(shape_id) else {
            return None;
        };
        let pos_start = slice.positional_start() as usize;
        let pos_len = slice.positional_len() as usize;
        let lab_start = slice.labeled_start() as usize;
        let lab_len = slice.labeled_len() as usize;
        if pos_start.checked_add(pos_len)? > shape.positional_len as usize || lab_start.checked_add(lab_len)? > shape.labels.len() {
            return None;
        }
        Some(TupleView {
            object: Some(root_obj),
            shape: Some(shape),
            layout: Some(layout),
            pos_start,
            pos_len,
            lab_start,
            lab_len,
        })
    }

    /// Canonical value-level Tuple view. The immediate Unit is the zero-length
    /// Tuple and is represented directly without allocating a heap object.
    pub fn tuple_view_value(&self, value: Value) -> Option<TupleView<'_>> {
        if value.is_unit() {
            return Some(TupleView::empty());
        }
        self.tuple_view(value.as_obj()?)
    }

    pub fn record_view(&self, id: ObjRef) -> Option<RecordView<'_>> {
        let object = self.heap.as_record(id)?;
        let (shape_id, layout) = product_metadata(self, object.descriptor())?;
        let Some(ProductShape::Record(shape)) = self.product_shapes.get(shape_id) else {
            return None;
        };
        Some(RecordView {
            object: Some(object),
            shape: Some(shape),
            layout: Some(layout),
        })
    }

    /// Canonical value-level Record view. EmptyRecord is the zero-field Record
    /// and is represented directly without allocating a heap object.
    pub fn record_view_value(&self, value: Value) -> Option<RecordView<'_>> {
        if value.is_empty_record() {
            return Some(RecordView::empty());
        }
        self.record_view(value.as_obj()?)
    }

    pub fn pack_view(&self, id: ObjRef) -> Option<PackView<'_>> {
        let object = self.heap.as_pack(id)?;
        let (root_id, storage, descriptor_id, pos_start, pos_len, lab_start, lab_len) = match object.storage() {
            crate::heap::pack::PackStorage::Root { descriptor, storage } => (
                id,
                storage,
                *descriptor,
                object.positional_start(),
                object.positional_len(),
                object.labeled_start(),
                object.labeled_len(),
            ),
            crate::heap::pack::PackStorage::Slice { root } => {
                let root_obj = self.heap.as_pack(*root)?;
                let (descriptor, storage) = match root_obj.storage() {
                    crate::heap::pack::PackStorage::Root { descriptor, storage } => (*descriptor, storage),
                    crate::heap::pack::PackStorage::Slice { .. } => return None,
                };
                (
                    *root,
                    storage,
                    descriptor,
                    object.positional_start(),
                    object.positional_len(),
                    object.labeled_start(),
                    object.labeled_len(),
                )
            }
        };
        let (shape_id, layout) = product_metadata(self, descriptor_id)?;
        let Some(ProductShape::Pack(shape)) = self.product_shapes.get(shape_id) else {
            return None;
        };
        Some(PackView {
            root: Some(root_id),
            storage: Some(storage),
            shape: Some(shape),
            layout: Some(layout),
            pos_start,
            pos_len,
            lab_start,
            lab_len,
        })
    }

    /// Canonical value-level Pack view. EmptyPack is the zero-lane Pack
    /// and is represented directly without allocating a heap object.
    pub fn pack_view_value(&self, value: Value) -> Option<PackView<'_>> {
        if value.is_empty_pack() {
            return Some(PackView::empty());
        }
        self.pack_view(value.as_obj()?)
    }

    /// Unified read-only view over either a canonical Tuple/Unit or a legacy Pack/EmptyPack.
    pub fn product_seq_view(&self, value: Value) -> Option<ProductSeqView<'_>> {
        if value.is_unit() || value.is_empty_pack() {
            return Some(ProductSeqView::Tuple(TupleView::empty()));
        }
        if let Some(view) = self.tuple_view_value(value) {
            return Some(ProductSeqView::Tuple(view));
        }
        self.pack_view_value(value).map(ProductSeqView::Pack)
    }
}

/// Unified read-only view over a Tuple/Unit or legacy Pack/EmptyPack.
pub enum ProductSeqView<'a> {
    Tuple(TupleView<'a>),
    Pack(PackView<'a>),
}

impl<'a> ProductSeqView<'a> {
    pub fn len(&self) -> usize {
        self.positional_len() + self.labeled_len()
    }

    pub fn positional_len(&self) -> usize {
        match self {
            Self::Tuple(t) => t.positional_len(),
            Self::Pack(p) => p.positional_len(),
        }
    }

    pub fn labeled_len(&self) -> usize {
        match self {
            Self::Tuple(t) => t.labeled_len(),
            Self::Pack(p) => p.labeled_len(),
        }
    }

    pub fn get_positional(&self, index: usize) -> Option<Value> {
        match self {
            Self::Tuple(t) => (index < t.positional_len()).then(|| t.get(index)).flatten(),
            Self::Pack(p) => p.get_positional(index),
        }
    }

    pub fn get_label(&self, index: usize) -> Option<Symbol> {
        match self {
            Self::Tuple(t) => t.labels().get(index).copied(),
            Self::Pack(p) => p.get_label(index),
        }
    }

    pub fn get_labeled_value(&self, index: usize) -> Option<Value> {
        match self {
            Self::Tuple(t) => (index < t.labeled_len()).then(|| t.get(t.positional_len() + index)).flatten(),
            Self::Pack(p) => p.get_labeled_value(index),
        }
    }

    pub fn get_by_label(&self, label: Symbol) -> Option<Value> {
        match self {
            Self::Tuple(t) => t.get_label(label),
            Self::Pack(p) => p.get_by_label(label),
        }
    }

    pub fn positionals(&self) -> Vec<Value> {
        match self {
            Self::Tuple(t) => t.positionals(),
            Self::Pack(p) => p.positionals(),
        }
    }

    pub fn labeled_entries(&self) -> Vec<(Symbol, Value)> {
        match self {
            Self::Tuple(t) => t.labeled_entries(),
            Self::Pack(p) => p.labeled_entries(),
        }
    }
}

/// Read-only view over a materialized Pack (root or slice) and its shared metadata.
pub struct PackView<'a> {
    root: Option<ObjRef>,
    storage: Option<&'a super::ProductStorage>,
    shape: Option<&'a super::PackProductShape>,
    layout: Option<&'a super::ProductLayout>,
    pos_start: u32,
    pos_len: u32,
    lab_start: u32,
    lab_len: u32,
}

impl<'a> PackView<'a> {
    pub fn empty() -> Self {
        Self {
            root: None,
            storage: None,
            shape: None,
            layout: None,
            pos_start: 0,
            pos_len: 0,
            lab_start: 0,
            lab_len: 0,
        }
    }

    pub fn positional_len(&self) -> usize {
        self.pos_len as usize
    }

    pub fn labeled_len(&self) -> usize {
        self.lab_len as usize
    }

    pub fn len(&self) -> usize {
        self.positional_len() + self.labeled_len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn root_obj(&self) -> Option<ObjRef> {
        self.root
    }

    pub fn positional_start(&self) -> u32 {
        self.pos_start
    }

    pub fn labeled_start(&self) -> u32 {
        self.lab_start
    }

    /// O(1) load of visible positional element at index.
    pub fn get_positional(&self, index: usize) -> Option<Value> {
        if index >= self.positional_len() {
            return None;
        }
        let logical_index = self.pos_start as usize + index;
        self.storage?.load_component(self.layout?, logical_index as u32).ok()
    }

    /// O(1) lookup of visible label symbol at index.
    pub fn get_label(&self, index: usize) -> Option<Symbol> {
        if index >= self.labeled_len() {
            return None;
        }
        let root_label_index = self.lab_start as usize + index;
        self.shape?.labels.get(root_label_index).copied()
    }

    /// O(1) load of visible labeled element at index.
    pub fn get_labeled_value(&self, index: usize) -> Option<Value> {
        if index >= self.labeled_len() {
            return None;
        }
        let root_pos_len = self.shape?.positional_len as usize;
        let logical_index = root_pos_len + self.lab_start as usize + index;
        self.storage?.load_component(self.layout?, logical_index as u32).ok()
    }

    /// Lookup labeled value by label spelling/Symbol.
    pub fn get_by_label(&self, label: Symbol) -> Option<Value> {
        let shape = self.shape?;
        let visible_labels = &shape.labels[self.lab_start as usize..(self.lab_start + self.lab_len) as usize];
        let index = visible_labels.iter().position(|l| *l == label)?;
        self.get_labeled_value(index)
    }

    pub fn positionals(&self) -> Vec<Value> {
        (0..self.positional_len()).filter_map(|i| self.get_positional(i)).collect()
    }

    pub fn labels(&self) -> Vec<Symbol> {
        (0..self.labeled_len()).filter_map(|i| self.get_label(i)).collect()
    }

    pub fn labeled_values(&self) -> Vec<Value> {
        (0..self.labeled_len()).filter_map(|i| self.get_labeled_value(i)).collect()
    }

    pub fn labeled_entries(&self) -> Vec<(Symbol, Value)> {
        self.labels().into_iter().zip(self.labeled_values()).collect()
    }
}
