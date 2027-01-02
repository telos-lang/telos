//! The central object [`Heap`]: arena storage keyed by `Copy` generational handles.
//!
//! Realizes [ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md). Every heap
//! object (instances, classes, methods, modules, closures and strings) lives in
//! one [`Heap`] and is referred to by an [`ObjRef`] — a small `Copy` handle, not
//! a pointer. Dereferencing goes through the heap ([`Heap::get`] and the typed
//! accessors), so the cyclic kernel graph (a metaclass that is an instance of
//! itself, [`crate::universe`]) is expressed as handles that point at each other
//! with no ownership paradox and no `Rc<RefCell<T>>` borrow-panic surface.
//!
//! ## Why `slotmap`
//!
//! The arena is a [`slotmap::SlotMap`]. `slotmap` gives us exactly the shape
//! [ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md) asks for with **zero
//! `unsafe`** in this crate:
//!
//! - keys ([`ObjRef`]) are `Copy` and generational, so a stale handle resolves
//!   to a clean `None` rather than undefined behavior (no use-after-free);
//! - interior mutability lives here, in the arena, instead of in a per-object
//!   `RefCell`, which removes the double-borrow panic hazard entirely;
//! - the stable-key design leaves room for a future tracing collector to
//!   relocate or reclaim entries behind the same [`ObjRef`] surface.
//!
//! `generational-arena` was the fallback; `slotmap` was chosen for its richer
//! typed-key ergonomics and `no unsafe`-at-the-call-site guarantee.
//!
//! NaN-boxing of [`crate::value::Value`] stays deferred behind this API
//! ([ADR-0010](../../../docs/adr/accepted/0010-tagged-value-enum.md)); it does not affect
//! the heap contract.

mod accessors;
pub mod adt;
pub mod array;
pub mod associated;
pub mod bag;
pub mod bijection;
mod block;
pub mod buffer;
mod bytes;
mod class;
mod closure;
pub mod data;
pub mod debug_format;
mod fiber;
mod indexed_dict;
mod instance;
pub mod interception;
mod keyed_iter;
mod list;
mod map;
mod module;
mod mutable_bag;
mod object;
mod ordered_set;
mod pack_builder;
pub mod persistent_hash;
mod persistent_keyed;
mod range;
mod record;
mod record_literal_builder;
pub mod reflection;
pub mod route_reflection;
pub(crate) mod selector_pattern;
pub mod slice;
mod storage_cell;
mod string;
mod trace;
mod tuple;
pub mod typing;
mod upvalue;
mod vector;

pub use adt::AdtCaseObject;
pub use array::{ArrayLiteralBuilderObject, ArrayMutationError, ArrayObject};
pub use associated::AssociatedFamilyObject;
pub use bag::BagObject;
pub use bijection::BijectionObject;
pub use block::BlockObject;
pub use buffer::{BufferCopyError, BufferMutationError, BufferObject, BufferThawError};
pub use bytes::BytesObject;
pub use class::{ClassObject, InstanceStratum, is_strict_subclass, lookup_method_in_hierarchy, lookup_method_with_definer};
pub use closure::ClosureObject;
pub(crate) use closure::IntrinsicContext;
pub use data::DataObject;
pub use debug_format::{DebugBuilderKind, DebugBuilderObject, DebugFormatterObject, DebugFormatterState};
pub use fiber::{FiberConsumer, FiberConsumerMode, FiberObject, FiberStatus};
pub use indexed_dict::IndexedDictObject;
pub use instance::InstanceObject;
pub use interception::{ContinuationLease, ContinuationToken, InterceptionCall, InterceptionObject, InterceptionPayload, InterceptionSiteMode};
pub use keyed_iter::KeyedIterObject;
pub use list::{ListCapacityError, ListObject, MAX_LIST_CAPACITY, MAX_LIST_CAPACITY_BYTES};
pub use map::MapObject;
pub use module::{MAIN_MODULE_NAME, MAX_GLOBALS, ModuleId, ModuleKind, ModuleObject, RuntimeAttributeRegistration, RuntimeExportRef};
pub use mutable_bag::MutableBagObject;
#[allow(unused_imports)]
pub(crate) use object::UnboundPatternFamilyAuthority;
pub use object::{
    BoundMethodFamilyObject, BoundMethodObject, ConditionalFamilyDispatchEntry, ExistentialCarrierObject, FamilyObject, FamilySpec, MethodFamilyObject, Object,
    OptionSomeObject, UnboundFamilyObject,
};
pub(crate) use object::{TraitFamilyDispatch, TraitFamilyDispatchEntry};
pub use ordered_set::OrderedSetObject;
pub(crate) use pack_builder::CompleteTupleSource;
pub use pack_builder::{ArgumentPackBuilderObject, CompletedArguments, PackBuilderError, PackBuilderKind};
pub use persistent_hash::PersistentHashNode;
pub use persistent_keyed::PersistentKeyedObject;
pub use range::RangeObject;
pub use record::RecordObject;
pub use record_literal_builder::RecordLiteralBuilderObject;
pub use reflection::{ChildModuleTableObject, ExportTableObject, ModuleIdentityObject, PackageIdentityObject, ProjectIdentityObject, ProjectObject};
pub use route_reflection::{DynamicRouteSnapshot, RouteReflectionObject, RouteReflectionPayload, RouteView};
pub use selector_pattern::SelectorPatternObject;
pub use slice::{SliceError, SliceObject};
pub(crate) use storage_cell::{CellAccess, NativeStorageCell, StorageCellObject, StorageLocator};
pub use string::StringObject;
pub use trace::{trace_frame, trace_object};
pub use tuple::{MetadataTupleObject, TupleObject, TupleSliceObject};
pub use typing::{TypingObject, TypingPayload};
pub use upvalue::Upvalue;
pub use vector::VectorObject;

use slotmap::{Key, KeyData, SecondaryMap, SlotMap, new_key_type};

new_key_type! {
    /// A `Copy` generational handle to an [`Object`] stored in the [`Heap`].
    ///
    /// An `ObjRef` is an index-plus-generation into the arena, **not** a
    /// pointer. It is cheap to copy, hash and compare, and comparing two
    /// `ObjRef`s tests *object identity*. Resolve it through the heap
    /// ([`Heap::get`] / [`Heap::class`] / …). Realizes
    /// [ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md).
    pub struct ObjRef;
}

impl ObjRef {
    #[inline]
    pub(crate) fn to_opaque_u64(self) -> u64 {
        self.data().as_ffi()
    }

    #[inline]
    pub(crate) fn from_opaque_u64(raw: u64) -> Self {
        KeyData::from_ffi(raw).into()
    }
}

/// An [`ObjRef`] whose referent is statically intended to be a [`ClassObject`].
///
/// This is a documentation alias — it sharpens intent at class-typed fields and
/// signatures without introducing a distinct key type. Resolve it with
/// [`Heap::class`] / [`Heap::class_mut`].
pub type ClassId = ObjRef;

/// The central arena owning every heap [`Object`], keyed by [`ObjRef`].
///
/// The [`crate::vm::VM`] owns exactly one `Heap`. Methods that historically
/// called `self.borrow()` / `self.borrow_mut()` now take `&Heap` / `&mut Heap`
/// and dereference a handle through it. Realizes
/// [ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md).
#[derive(Clone, Debug)]
struct RetainedRuntimeType {
    exact_type: crate::typing::RuntimeTypeRef,
    class_roots: Box<[ObjRef]>,
    constructor_evidence: crate::typing::RuntimeConformanceEnvironmentId,
}

struct MethodTableMetadata {
    behavior: ClassId,
    arms: Box<[ObjRef]>,
}

pub struct Heap {
    /// Backing arena. Generational keys make stale handles resolve to `None`.
    objects: SlotMap<ObjRef, Object>,
    /// Exact specialization attachments share the arena's generational lifetime.
    runtime_types: SecondaryMap<ObjRef, RetainedRuntimeType>,
    /// Complete, viewer-independent membership evidence attached to an existing
    /// reified type value. Its lifetime is that object's heap generation.
    runtime_test_evidence: SecondaryMap<ObjRef, crate::typing::membership::RuntimeTestEvidence>,
    /// Captured route-selection inputs owned by a live observational MethodTable.
    /// No global method root or guest-visible executable handle is created.
    method_table_arms: SecondaryMap<ObjRef, MethodTableMetadata>,
    /// Live-object count at which `alloc` next latches `gc_pending`.
    next_gc: usize,
    /// Set by `alloc` when `objects.len()` crosses `next_gc`; serviced only at
    /// the dispatch back-edge safepoint. See Invariant L.
    gc_pending: bool,
    /// Optional `TELOS_GC_STRESS=N` cadence, measured in legal dispatch
    /// safepoints rather than allocations.
    gc_stress_interval: Option<usize>,
    /// Safepoints elapsed since the last stress-triggered collection.
    gc_stress_safepoints: usize,
    /// Approximate total live heap bytes maintained across allocations and collections.
    live_estimated_bytes: u64,
    /// Interned registry of physical product layouts.
    pub product_layouts: crate::product::ProductLayoutRegistry,
    #[cfg(feature = "runtime-counters")]
    pub(crate) counters: crate::vm::runtime_counters::HeapCounters,
    // Weak diagnostic provenance. Never part of the root set or call dispatch.
    #[cfg(feature = "runtime-counters")]
    pub(crate) generated_getters: SecondaryMap<ObjRef, ()>,
}

fn estimated_object_bytes(object: &Object) -> u64 {
    let base = std::mem::size_of::<Object>() as u64;
    let extra = match object {
        Object::Str(s) => s.as_str().len(),
        Object::Bytes(b) => b.len(),
        Object::List(l) => l.len().saturating_mul(std::mem::size_of::<crate::value::Value>()),
        Object::Array(a) => a.len().saturating_mul(std::mem::size_of::<crate::value::Value>()),
        Object::Vector(v) | Object::FrozenStorage(v) => v.len().saturating_mul(std::mem::size_of::<crate::value::Value>()),
        Object::Buffer(b) | Object::BoundedStorage(b) => b.capacity().saturating_mul(std::mem::size_of::<crate::value::Value>()),
        Object::MutMap(m) | Object::MutSet(m) => m.len().saturating_mul(std::mem::size_of::<crate::value::Value>() * 2 + 16),
        Object::PersistentHashNode(node) => {
            let payload = match node.as_ref() {
                PersistentHashNode::Leaf { .. } => 0,
                PersistentHashNode::Collision { entries, .. } => std::mem::size_of_val(entries.as_ref()),
                PersistentHashNode::Branch { children, .. } => std::mem::size_of_val(children.as_ref()),
            };
            std::mem::size_of::<PersistentHashNode>().saturating_add(payload)
        }
        _ => 0,
    };
    base.saturating_add(extra as u64)
}

const INITIAL_GC_THRESHOLD: usize = 4096;
/// Threshold growth after a **productive** collection — one that reclaimed at
/// least [`GC_LOW_YIELD`] of the heap.
const GC_GROW_FACTOR: f64 = 1.5;
/// Threshold growth after an **unproductive** collection (see
/// [`GC_LOW_YIELD`]): back off harder, because tracing cost scales with the
/// *live* set while the benefit scales with the *garbage*, and a heap that is
/// nearly all-live pays the former to get none of the latter.
///
/// Skynet is the pathological case the flat 1.5× was never chosen for: its
/// ~1.1M fibers are all live until the program ends, so every collection traced
/// the entire heap, freed ~nothing, and re-triggered 1.5× later. `trace_object`
/// alone was ~20% of its samples ([perf-log F11](../../../docs/forge/perf-log/findings.md)).
const GC_UNPRODUCTIVE_GROW_FACTOR: f64 = 4.0;
/// Reclaimed fraction below which a collection is judged unproductive and the
/// next threshold grows by [`GC_UNPRODUCTIVE_GROW_FACTOR`] instead.
const GC_LOW_YIELD: f64 = 0.10;

fn parse_gc_stress_interval(raw: Option<&str>) -> Option<usize> {
    let raw = raw?;
    let raw = raw.trim();
    if raw.is_empty() || raw == "0" {
        return None;
    }
    match raw.parse::<usize>() {
        Ok(interval) if interval > 0 => Some(interval),
        _ => panic!("TELOS_GC_STRESS must be 0, 1, or a positive integer safepoint interval; got `{raw}`"),
    }
}

fn gc_stress_interval_from_env() -> Option<usize> {
    let raw = std::env::var("TELOS_GC_STRESS").ok();
    parse_gc_stress_interval(raw.as_deref())
}

impl Default for Heap {
    fn default() -> Self {
        Self::new()
    }
}

impl Heap {
    /// Creates an empty heap.
    pub fn new() -> Self {
        Self {
            objects: SlotMap::with_key(),
            runtime_types: SecondaryMap::new(),
            runtime_test_evidence: SecondaryMap::new(),
            method_table_arms: SecondaryMap::new(),
            next_gc: INITIAL_GC_THRESHOLD,
            gc_pending: false,
            gc_stress_interval: gc_stress_interval_from_env(),
            gc_stress_safepoints: 0,
            live_estimated_bytes: 0,
            product_layouts: crate::product::ProductLayoutRegistry::new(),
            #[cfg(feature = "runtime-counters")]
            counters: crate::vm::runtime_counters::HeapCounters::default(),
            #[cfg(feature = "runtime-counters")]
            generated_getters: SecondaryMap::new(),
        }
    }

    /// Attach internal selection inputs to an immutable MethodTable.
    pub(crate) fn retain_method_table_arms(&mut self, table: ObjRef, behavior: ClassId, arms: Box<[ObjRef]>) {
        debug_assert!(self.objects.contains_key(table));
        debug_assert!(self.objects.contains_key(behavior));
        debug_assert!(arms.iter().all(|arm| self.objects.contains_key(*arm)));
        self.method_table_arms.insert(table, MethodTableMetadata { behavior, arms });
    }

    pub(crate) fn method_table_arms(&self, table: ObjRef) -> Option<&[ObjRef]> {
        self.method_table_arms.get(table).map(|meta| meta.arms.as_ref())
    }

    pub(crate) fn method_table_behavior(&self, table: ObjRef) -> Option<ClassId> {
        self.method_table_arms.get(table).map(|meta| meta.behavior)
    }

    pub(crate) fn runtime_test_evidence(&self, object: ObjRef) -> Option<&crate::typing::membership::RuntimeTestEvidence> {
        self.objects.contains_key(object).then(|| self.runtime_test_evidence.get(object)).flatten()
    }

    pub(crate) fn retain_runtime_test_evidence(&mut self, object: ObjRef, evidence: crate::typing::membership::RuntimeTestEvidence) {
        assert!(self.objects.contains_key(object), "test evidence requires a live type value");
        if let Some(previous) = self.runtime_test_evidence.get(object) {
            assert_eq!(previous.target(), evidence.target(), "a type value cannot change its certified denotation");
        } else {
            self.runtime_test_evidence.insert(object, evidence);
        }
    }

    pub(crate) fn retained_runtime_type(&self, object: ObjRef) -> Option<crate::typing::RuntimeTypeRef> {
        self.objects
            .contains_key(object)
            .then(|| self.runtime_types.get(object).map(|entry| entry.exact_type))
            .flatten()
    }

    pub(crate) fn retain_runtime_type(&mut self, object: ObjRef, exact_type: crate::typing::RuntimeTypeRef, class_roots: Box<[ObjRef]>) {
        assert!(self.objects.contains_key(object), "runtime type attachment requires a live object");
        if !self.runtime_types.contains_key(object) {
            self.runtime_types.insert(
                object,
                RetainedRuntimeType {
                    exact_type,
                    class_roots,
                    constructor_evidence: crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                },
            );
        }
    }

    pub(crate) fn retain_constructor_evidence(&mut self, object: ObjRef, environment: crate::typing::RuntimeConformanceEnvironmentId) {
        if let Some(retained) = self.runtime_types.get_mut(object) {
            retained.constructor_evidence = environment;
        }
    }

    pub(crate) fn constructor_evidence(&self, object: ObjRef) -> Option<crate::typing::RuntimeConformanceEnvironmentId> {
        Some(self.runtime_types.get(object)?.constructor_evidence)
    }

    /// Returns the currently tracked aggregate estimated live heap bytes.
    pub fn live_estimated_bytes(&self) -> u64 {
        self.live_estimated_bytes
    }

    /// Recomputes and returns the aggregate estimated live heap bytes across all live objects.
    pub fn refresh_live_estimated_bytes(&mut self) -> u64 {
        self.live_estimated_bytes = self.objects.values().map(estimated_object_bytes).sum();
        self.live_estimated_bytes
    }

    #[cfg(feature = "runtime-counters")]
    pub fn allocation_totals(&self) -> (u64, u64) {
        (self.counters.total_allocations, self.counters.total_estimated_bytes)
    }

    fn insert(&mut self, object: Object) -> ObjRef {
        let est = estimated_object_bytes(&object);
        self.live_estimated_bytes = self.live_estimated_bytes.saturating_add(est);
        #[cfg(feature = "runtime-counters")]
        {
            self.counters.total_allocations += 1;
            self.counters.total_estimated_bytes = self.counters.total_estimated_bytes.saturating_add(est);
            match &object {
                Object::Data(d) => {
                    self.counters.data_allocations += 1;
                    *self.counters.data_descriptor_counts.entry(d.descriptor.0).or_insert(0) += 1;
                }
                Object::Str(_) => self.counters.string_allocations += 1,
                Object::List(_) => self.counters.list_allocations += 1,
                Object::Closure(_) => self.counters.closure_allocations += 1,
                _ => self.counters.other_allocations += 1,
            }
        }
        let id = self.objects.insert(object);
        if self.objects.len() >= self.next_gc {
            self.gc_pending = true; // LATCH ONLY — never collect here (Invariant L)
        }
        id
    }

    /// Returns whether a garbage collection is pending.
    pub fn gc_pending(&self) -> bool {
        self.gc_pending
    }

    /// Returns whether deterministic GC-stress cadence is enabled.
    #[inline]
    pub(crate) fn gc_stress_enabled(&self) -> bool {
        self.gc_stress_interval.is_some()
    }

    #[cfg(test)]
    pub(crate) fn set_gc_stress_interval_for_test(&mut self, interval: Option<usize>) {
        self.gc_stress_interval = interval;
        self.gc_stress_safepoints = 0;
    }

    /// Returns whether collection is due at this legal VM safepoint.
    ///
    /// Normal threshold latching and stress cadence are independent: stress
    /// never collects from `alloc`, so Invariant L and the single-safepoint
    /// collector contract remain unchanged.
    pub(crate) fn gc_due_at_safepoint(&mut self) -> bool {
        let stress_due = self.gc_stress_interval.is_some_and(|interval| {
            self.gc_stress_safepoints += 1;
            if self.gc_stress_safepoints >= interval {
                self.gc_stress_safepoints = 0;
                true
            } else {
                false
            }
        });
        self.gc_pending || stress_due
    }

    /// Iterates over all active objects in the heap.
    pub(crate) fn iter_objects(&self) -> impl Iterator<Item = (ObjRef, &Object)> {
        self.objects.iter()
    }

    /// Allocates `object` and returns its fresh [`ObjRef`].
    pub fn alloc(&mut self, object: Object) -> ObjRef {
        self.insert(object)
    }

    /// Allocates a [`DataObject`] and returns its [`ObjRef`].
    pub fn alloc_data(&mut self, descriptor: crate::data::RuntimeDataDescriptorId, storage: crate::product::ProductStorage) -> ObjRef {
        self.insert(Object::Data(Box::new(DataObject::new(descriptor, storage))))
    }

    /// Allocates a [`ClassObject`] and returns its [`ClassId`].
    pub fn alloc_class(&mut self, class: ClassObject) -> ClassId {
        self.insert(Object::Class(Box::new(class)))
    }

    /// Allocates a [`StringObject`] from `value` and returns its [`ObjRef`].
    pub fn alloc_string(&mut self, value: String) -> ObjRef {
        self.insert(Object::Str(StringObject::from_string(value)))
    }

    /// Allocates a [`ListObject`] from `elements` and returns its [`ObjRef`].
    pub fn alloc_list(&mut self, elements: Vec<crate::value::Value>) -> ObjRef {
        self.alloc_list_object(ListObject::new(elements))
    }

    /// Allocates an already-constructed [`ListObject`] and returns its [`ObjRef`].
    pub fn alloc_list_object(&mut self, list: ListObject) -> ObjRef {
        self.insert(Object::List(list))
    }

    /// Allocates an [`ArrayObject`] from `elements` and returns its [`ObjRef`].
    pub fn alloc_array(&mut self, elements: Vec<crate::value::Value>) -> ObjRef {
        self.insert(Object::Array(ArrayObject::from_vec(elements)))
    }

    /// Allocates a bounded [`BufferObject`] and returns its [`ObjRef`].
    pub fn alloc_buffer(&mut self, buffer: BufferObject) -> ObjRef {
        self.insert(Object::Buffer(buffer))
    }

    /// Publishes private immutable dense backing without changing its nominal
    /// Array class. Not a source-level FrozenStorage constructor.
    pub(crate) fn alloc_frozen_array(&mut self, elements: Vec<crate::value::Value>) -> ObjRef {
        self.insert(Object::Array(ArrayObject::from_vec_frozen(elements)))
    }

    /// Copies an initialized Buffer range into independent frozen backing.
    /// The source remains valid; no Slice alias is shifted or invalidated.
    pub fn freeze_buffer_range(&mut self, source: ObjRef, start: usize, end: usize) -> Result<ObjRef, BufferCopyError> {
        let elements = self.buffer(source).try_copy_range(start, end)?;
        Ok(self.alloc_frozen_array(elements))
    }

    /// Creates independent bounded storage from a frozen Array. This is a host
    /// substrate operation and does not promise source-level Value exactness.
    pub fn thaw_frozen_array(&mut self, source: ObjRef, capacity: usize) -> Result<ObjRef, BufferThawError> {
        let array = self.array(source);
        if !array.is_frozen() {
            return Err(BufferThawError::NotFrozen);
        }
        let buffer = BufferObject::try_from_slice(array.elements(), capacity)?;
        Ok(self.alloc_buffer(buffer))
    }

    /// Allocates a normalized Slice over an Array, Vector, Buffer, or Slice.
    ///
    /// A Slice owner is flattened to its original backing object, keeping
    /// lookup O(1) regardless of how many nested views are created.
    pub fn alloc_slice_from_range(&mut self, owner: ObjRef, start: usize, len: usize) -> Result<ObjRef, SliceError> {
        let (root_owner, base_start, visible_len) = match self.objects.get(owner) {
            Some(Object::Array(array)) => (owner, 0, array.len()),
            Some(Object::Vector(vector)) => (owner, 0, vector.len()),
            Some(Object::Buffer(buffer)) => (owner, 0, buffer.len()),
            Some(Object::Slice(slice)) => (slice.owner(), slice.start(), slice.len()),
            _ => return Err(SliceError::UnsupportedOwner),
        };

        let requested_end = start.checked_add(len).ok_or(SliceError::RangeOverflow)?;
        if start > visible_len || requested_end > visible_len {
            return Err(SliceError::OutOfBounds);
        }

        let root_start = base_start.checked_add(start).ok_or(SliceError::RangeOverflow)?;
        let root_end = root_start.checked_add(len).ok_or(SliceError::RangeOverflow)?;
        let root_len = match self.objects.get(root_owner) {
            Some(Object::Array(array)) => array.len(),
            Some(Object::Vector(vector)) => vector.len(),
            Some(Object::Buffer(buffer)) => buffer.len(),
            _ => return Err(SliceError::UnsupportedOwner),
        };
        if root_end > root_len {
            return Err(SliceError::OutOfBounds);
        }

        Ok(self.insert(Object::Slice(SliceObject::new(root_owner, root_start, len))))
    }

    /// Reads a Slice element by non-negative relative index from current
    /// backing storage. Returns `None` for an invalid index or corrupt backing.
    pub fn slice_element(&self, slice_id: ObjRef, index: usize) -> Option<crate::value::Value> {
        let slice = self.as_slice(slice_id)?;
        if index >= slice.len() {
            return None;
        }
        let backing_index = slice.start().checked_add(index)?;
        match self.objects.get(slice.owner())? {
            Object::Array(array) => array.get(backing_index),
            Object::Vector(vector) => vector.get(backing_index),
            Object::Buffer(buffer) => buffer.get(backing_index),
            _ => None,
        }
    }

    /// Allocates immutable Vector storage after checked construction.
    pub fn alloc_vector(&mut self, elements: Vec<crate::value::Value>) -> ObjRef {
        self.insert(Object::Vector(VectorObject::new(elements.into_boxed_slice())))
    }

    /// Allocates a compiler-owned dynamic Array literal builder.
    pub(crate) fn alloc_array_literal_builder(&mut self) -> ObjRef {
        self.insert(Object::ArrayLiteralBuilder(Box::default()))
    }

    /// Allocates an empty [`Object::MutMap`] and returns its [`ObjRef`].
    pub fn alloc_mut_map(&mut self) -> ObjRef {
        self.insert(Object::MutMap(Box::new(MapObject::new())))
    }

    /// Allocates a mutable map from a prebuilt backing store.
    pub fn alloc_mut_map_with(&mut self, backing: MapObject) -> ObjRef {
        self.insert(Object::MutMap(Box::new(backing)))
    }

    /// Allocates the canonical empty persistent [`Object::Map`].
    pub fn alloc_map(&mut self) -> ObjRef {
        self.alloc_map_with(PersistentKeyedObject::new())
    }

    /// Allocates a persistent [`Object::Map`] from prebuilt roots and counts.
    pub fn alloc_map_with(&mut self, keyed: PersistentKeyedObject) -> ObjRef {
        self.insert(Object::Map(Box::new(keyed)))
    }

    /// Allocates a native cursor positioned before the first entry of `source`.
    pub fn alloc_map_iter(&mut self, source: ObjRef) -> ObjRef {
        self.insert(Object::MapIter(Box::new(KeyedIterObject::new(source))))
    }

    /// Allocates a compiler-owned dynamic Record literal builder.
    pub(crate) fn alloc_record_literal_builder(&mut self) -> ObjRef {
        self.insert(Object::RecordLiteralBuilder(Box::new(RecordLiteralBuilderObject::new())))
    }

    /// Allocates an empty [`Object::MutSet`] and returns its [`ObjRef`].
    pub fn alloc_mut_set(&mut self) -> ObjRef {
        self.insert(Object::MutSet(Box::new(MapObject::new())))
    }

    /// Allocates a mutable set from a prebuilt backing store.
    pub fn alloc_mut_set_with(&mut self, backing: MapObject) -> ObjRef {
        self.insert(Object::MutSet(Box::new(backing)))
    }

    /// Allocates the canonical empty persistent [`Object::Set`].
    pub fn alloc_set(&mut self) -> ObjRef {
        self.alloc_set_with(PersistentKeyedObject::new())
    }

    /// Allocates a persistent [`Object::Set`] from prebuilt roots and counts.
    pub fn alloc_set_with(&mut self, keyed: PersistentKeyedObject) -> ObjRef {
        self.insert(Object::Set(Box::new(keyed)))
    }

    /// Allocates a native cursor positioned before the first member of `source`.
    pub fn alloc_set_iter(&mut self, source: ObjRef) -> ObjRef {
        self.insert(Object::SetIter(Box::new(KeyedIterObject::new(source))))
    }

    /// Allocates an empty [`Object::MutableBag`].
    pub fn alloc_mutable_bag(&mut self) -> ObjRef {
        self.insert(Object::MutableBag(Box::new(MutableBagObject::new())))
    }

    /// Allocates an empty ordered dictionary.
    pub fn alloc_indexed_dict(&mut self) -> ObjRef {
        self.insert(Object::IndexedDict(Box::new(IndexedDictObject::new())))
    }

    /// Allocates an empty order-sensitive hash set.
    pub fn alloc_ordered_set(&mut self) -> ObjRef {
        self.insert(Object::OrderedSet(Box::new(OrderedSetObject::new())))
    }

    /// Allocates a GC-visible immutable persistent hash trie node.
    pub fn alloc_persistent_hash_node(&mut self, node: PersistentHashNode) -> ObjRef {
        self.insert(Object::PersistentHashNode(Box::new(node)))
    }

    /// Allocates an empty persistent Bag.
    pub fn alloc_bag(&mut self) -> ObjRef {
        self.insert(Object::Bag(Box::default()))
    }

    /// Allocates a persistent Bag with root, total count, and distinct count.
    pub fn alloc_bag_with(&mut self, root: Option<ObjRef>, total_count: num_bigint::BigInt, distinct_count: usize) -> ObjRef {
        self.insert(Object::Bag(Box::new(BagObject::with_root(root, total_count, distinct_count))))
    }

    /// Allocates an empty persistent Bijection.
    pub fn alloc_bijection(&mut self) -> ObjRef {
        self.insert(Object::Bijection(Box::default()))
    }

    /// Allocates a persistent Bijection with forward and reverse roots and length.
    pub fn alloc_bijection_with(&mut self, forward_root: Option<ObjRef>, reverse_root: Option<ObjRef>, len: usize) -> ObjRef {
        self.insert(Object::Bijection(Box::new(BijectionObject::with_roots(forward_root, reverse_root, len))))
    }

    /// Allocates an [`Object::Bytes`] and returns its [`ObjRef`]
    /// ([PDR-0011](../../../docs/decisions/0011-admit-bytes-native-octet-buffer.md)).
    pub fn alloc_bytes(&mut self, bytes: BytesObject) -> ObjRef {
        self.insert(Object::Bytes(bytes))
    }

    /// Mutably borrows **two distinct** [`BytesObject`]s at once — the
    /// aliasing-safe seam `Bytes::copyInto_(_,_)` needs for its
    /// source→destination memmove (`impl/bytes.md` §2.6). Returns `None` if
    /// the handles are equal, stale, or either is not an [`Object::Bytes`].
    pub fn bytes_pair_mut(&mut self, a: ObjRef, b: ObjRef) -> Option<(&mut BytesObject, &mut BytesObject)> {
        match self.objects.get_disjoint_mut([a, b])? {
            [Object::Bytes(first), Object::Bytes(second)] => Some((first, second)),
            _ => None,
        }
    }

    /// Allocates a positive-arity [`Object::Tuple`]. Product finalization owns
    /// zero normalization and duplicate rejection before this boundary.
    pub(crate) fn alloc_tuple_nonempty(
        &mut self,
        descriptor: crate::product::RuntimeAnonymousProductDescriptorId,
        storage: crate::product::ProductStorage,
    ) -> ObjRef {
        self.insert(Object::Tuple(TupleObject::new(descriptor, storage)))
    }

    /// Allocates an O(1) [`Object::TupleSlice`] over an existing root [`TupleObject`].
    pub(crate) fn alloc_tuple_slice(&mut self, root: ObjRef, positional_start: u32, positional_len: u32, labeled_start: u32, labeled_len: u32) -> ObjRef {
        self.insert(Object::TupleSlice(TupleSliceObject::new(
            root,
            positional_start,
            positional_len,
            labeled_start,
            labeled_len,
        )))
    }

    /// Allocates a lazy [`Object::MetadataTuple`] over a committed metadata sequence.
    pub(crate) fn alloc_metadata_tuple(
        &mut self,
        sequence: std::sync::Arc<crate::typing::descriptor_materialize::MetadataSequence>,
        start: u32,
        len: u32,
    ) -> ObjRef {
        self.insert(Object::MetadataTuple(MetadataTupleObject { sequence, start, len }))
    }

    /// Allocates a positive-arity [`Object::Record`].
    pub(crate) fn alloc_record_nonempty(
        &mut self,
        descriptor: crate::product::RuntimeAnonymousProductDescriptorId,
        storage: crate::product::ProductStorage,
    ) -> ObjRef {
        self.insert(Object::Record(Box::new(RecordObject::new(descriptor, storage))))
    }

    /// Allocates an [`Object::Range`] from optional endpoint values.
    pub fn alloc_range(&mut self, lower: Option<crate::value::Value>, upper: Option<crate::value::Value>, upper_inclusive: bool) -> ObjRef {
        self.insert(Object::Range(RangeObject::new(lower, upper, upper_inclusive)))
    }

    /// Allocates a fresh [`Object::AdtCase`] and returns its [`ObjRef`].
    pub fn alloc_adt_case(&mut self, variant: crate::adt::RuntimeVariantId, storage: crate::product::ProductStorage) -> ObjRef {
        self.alloc_adt_case_with_specialization(variant, storage, None)
    }

    /// Allocates a fresh [`Object::AdtCase`] with an optional specialization and returns its [`ObjRef`].
    pub fn alloc_adt_case_with_specialization(
        &mut self,
        variant: crate::adt::RuntimeVariantId,
        storage: crate::product::ProductStorage,
        specialization: Option<crate::adt::RuntimeSumSpecializationId>,
    ) -> ObjRef {
        self.insert(Object::AdtCase(Box::new(AdtCaseObject::new_with_specialization(
            variant,
            storage,
            specialization,
        ))))
    }

    /// Allocates a fresh [`Object::OptionSome`] retaining an independent per-layer specialization.
    pub fn alloc_option_some(&mut self, payload: crate::value::Value, specialization: Option<crate::adt::RuntimeSumSpecializationId>) -> ObjRef {
        self.insert(Object::OptionSome(OptionSomeObject { payload, specialization }))
    }

    /// Allocates a fresh [`Object::AssociatedFamily`] and returns its [`ObjRef`].
    pub fn alloc_associated_family(
        &mut self,
        descriptor: std::sync::Arc<crate::modules::semantic_lowering::ExecutableFamilyDescriptor>,
        bound_owner: Option<crate::value::Value>,
    ) -> ObjRef {
        self.insert(Object::AssociatedFamily(Box::new(AssociatedFamilyObject::new(descriptor, bound_owner))))
    }

    /// Borrows the [`Object`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or was never allocated in this heap.
    pub fn get(&self, id: ObjRef) -> &Object {
        self.objects.get(id).unwrap_or_else(|| panic!("dangling ObjRef {id:?}"))
    }

    /// Mutably borrows the [`Object`] behind `id`.
    ///
    /// # Panics
    ///
    /// Panics if `id` is stale or was never allocated in this heap.
    pub fn get_mut(&mut self, id: ObjRef) -> &mut Object {
        self.objects.get_mut(id).unwrap_or_else(|| panic!("dangling ObjRef {id:?}"))
    }

    /// Borrows the [`Object`] behind `id`, or `None` if `id` is **stale** —
    /// i.e. its object has been swept.
    ///
    /// The non-panicking counterpart to [`Self::get`], and the observable behind
    /// Invariant M6 (*defined staleness*): after a collection a handle to a swept
    /// object resolves here to `None`, never to a live object and never to
    /// undefined behaviour. The `SlotMap`'s generation bump is what makes this
    /// sound — a recycled slot never answers to the old handle.
    pub fn try_get(&self, id: ObjRef) -> Option<&Object> {
        self.objects.get(id)
    }

    /// Every live handle — **test scaffolding** for GC probes.
    #[doc(hidden)]
    pub fn iter_handles_for_test(&self) -> Vec<ObjRef> {
        self.objects.keys().collect()
    }

    /// Debug-renders the object behind `id` — **test scaffolding**.
    #[doc(hidden)]
    pub fn kind_of_for_test(&self, id: ObjRef) -> &'static str {
        match self.objects.get(id) {
            Some(Object::Instance(_)) => "Instance",
            Some(Object::Class(_)) => "Class",
            Some(Object::Method(_)) => "Method",
            Some(Object::Module(_)) => "Module",
            Some(Object::Closure(_)) => "Closure",
            Some(Object::Str(_)) => "Str",
            Some(Object::Block(_)) => "Closure",
            Some(Object::BoundMethod(_)) => "BoundMethod",
            Some(Object::Upvalue(_)) => "Upvalue",
            Some(Object::List(_)) => "List",
            Some(Object::Array(_)) => "Array",
            Some(Object::Vector(_)) => "Vector",
            Some(Object::Buffer(_)) => "Buffer",
            Some(Object::BoundedStorage(_)) => "BoundedStorage",
            Some(Object::FrozenStorage(_)) => "FrozenStorage",
            Some(Object::Slice(_)) => "Slice",
            Some(Object::ArrayLiteralBuilder(_)) => "ArrayLiteralBuilder",
            Some(Object::Fiber(_)) => "Fiber",
            Some(Object::MutMap(_)) => "MutMap",
            Some(Object::MutSet(_)) => "MutSet",
            Some(Object::Map(_)) => "Map",
            Some(Object::Set(_)) => "Set",
            Some(Object::MapIter(_)) => "MapIter",
            Some(Object::SetIter(_)) => "SetIter",
            Some(Object::MutableBag(_)) => "MutableBag",
            Some(Object::IndexedDict(_)) => "IndexedDict",
            Some(Object::OrderedSet(_)) => "OrderedSet",
            Some(Object::Bag(_)) => "Bag",
            Some(Object::Bijection(_)) => "Bijection",
            Some(Object::PersistentHashNode(_)) => "PersistentHashNode",
            Some(Object::Bytes(_)) => "Bytes",
            Some(Object::Tuple(_)) | Some(Object::TupleSlice(_)) | Some(Object::MetadataTuple(_)) => "Tuple",
            Some(Object::Record(_)) => "Record",
            Some(Object::Range(_)) => "Range",
            Some(Object::Family(_)) => "Family",
            Some(Object::UnboundFamily(_)) => "UnboundFamily",
            Some(Object::SelectorPattern(_)) => "SelectorPattern",
            Some(Object::MethodFamily(_)) => "MethodFamily",
            Some(Object::BoundMethodFamily(_)) => "BoundMethodFamily",
            Some(Object::LargeInt(_)) => "LargeInt",
            Some(Object::PackBuilder(_)) => "PackBuilder",
            Some(Object::RecordLiteralBuilder(_)) => "RecordLiteralBuilder",
            Some(Object::Project(_)) => "Project",
            Some(Object::ExportTable(_)) => "ExportTable",
            Some(Object::ChildModuleTable(_)) => "ChildModuleTable",
            Some(Object::ModuleIdentity(_)) => "ModuleIdentity",
            Some(Object::PackageIdentity(_)) => "PackageIdentity",
            Some(Object::ProjectIdentity(_)) => "ProjectIdentity",
            Some(Object::Typing(_)) => "Typing",
            Some(Object::RouteReflection(_)) => "RouteReflection",
            Some(Object::Interception(_)) => "Interception",
            Some(Object::AttributeInvocation(_)) => "AttributeInvocation",
            Some(Object::AttributeLayoutSlot(_)) => "AttributeLayoutSlot",
            Some(Object::StorageCell(_)) => "StorageCell",
            Some(Object::Raised(_)) => "Raised",
            Some(Object::AdtCase(_)) => "AdtCase",
            Some(Object::OptionSome(_)) => "OptionSome",
            Some(Object::AssociatedFamily(_)) => "AssociatedFamily",
            Some(Object::Data(_)) => "Data",
            Some(Object::Existential(_)) => "Existential",
            Some(Object::DebugFormatter(_)) => "DebugFormatter",
            Some(Object::DebugBuilder(_)) => "DebugBuilder",
            None => "<stale>",
        }
    }

    /// Number of live objects currently in the arena.
    ///
    /// The collection trigger keys on this (DEC-GC-B option A: count-based, not
    /// byte-based — post-`Box` the slot size is uniform at 40 B). Also the
    /// observable a GC test asserts against.
    /// The live-object count at which the next `alloc` will latch `gc_pending`.
    ///
    /// Test-only. Exists so the GC tests can assert Invariant L against the
    /// collector's *actual* threshold instead of hard-coding a constant: the
    /// threshold is a tuning decision (see `GC_UNPRODUCTIVE_GROW_FACTOR`) and a
    /// test that bakes in today's number fails the next time it is tuned, which
    /// says nothing about the invariant under test.
    pub fn next_gc_for_test(&self) -> usize {
        self.next_gc
    }

    pub fn live_count(&self) -> usize {
        self.objects.len()
    }

    /// Runs one full **non-moving, precise, stop-the-world mark-sweep**, freeing
    /// every object not reachable from `roots`. Returns the number of objects swept.
    ///
    /// Realises [memory-management.md §3](../../../docs/spec/v0.2/memory-management.md)
    /// per [ADR-0050](../../../docs/adr/accepted/0050-non-moving-mark-sweep-collector.md).
    ///
    /// `roots` is the **complete** root set of
    /// [memory-management.md §2.1](../../../docs/spec/v0.2/memory-management.md),
    /// enumerated by the VM (which alone knows it) — see
    /// [`VM::collect_roots`](crate::vm::VM::collect_roots). A *missed* root frees a
    /// live object (Invariant M3); an *extra* non-root over-retains, which is safe.
    /// Passing roots as a slice rather than a callback is deliberate: the VM must
    /// finish reading itself before it hands `&mut Heap` over, so there is no way
    /// to hold a `&VM` across the sweep.
    ///
    /// **Non-moving** (Invariant M1): a surviving object keeps its `ObjRef` for
    /// life, so inline-cache tags ([ADR-0012](../../../docs/adr/accepted/0012-selector-signature-encoding-and-dispatch.md)),
    /// `==` identity (`Value::value_eq`), and the `Value`s parked in suspended
    /// fiber stacks all stay valid across a collection. A swept handle becomes
    /// stale and resolves to the `dangling ObjRef` diagnostic in [`Self::get`],
    /// never to a live object (Invariant M6) — the `SlotMap` generation bump is
    /// what guarantees that.
    ///
    /// Marking uses an **explicit worklist**, never Rust recursion: a 100k-deep
    /// `List`/`Instance` chain must not overflow the native stack. Cycles — including
    /// the kernel's own (`Metaclass` is an instance of itself) — terminate because
    /// an already-marked object is never re-pushed (Invariant M5); this is why
    /// mark-sweep and not reference counting (ADR-0050 §Alternatives).
    ///
    /// Runs **no finalizers** and resurrects nothing: there is zero `impl Drop` on
    /// the object graph (Invariant M4).
    pub fn collect(&mut self, roots: &[ObjRef]) -> usize {
        #[cfg(feature = "runtime-counters")]
        let started = std::time::Instant::now();
        // DEC-GC-D option B: a per-collection local, not a persistent field — no
        // stale-marks invariant to hold between cycles.
        let mut marked: SecondaryMap<ObjRef, ()> = SecondaryMap::new();
        let mut gray: Vec<ObjRef> = Vec::new();

        for root in roots {
            // A root may be stale only if the VM's own bookkeeping is corrupt;
            // `contains_key` keeps `collect` total rather than panicking mid-sweep.
            if self.objects.contains_key(*root) && marked.insert(*root, ()).is_none() {
                gray.push(*root);
            }
        }

        let objects = &self.objects;
        while let Some(id) = gray.pop() {
            let Some(object) = objects.get(id) else { continue };
            // Push children straight onto the worklist. `objects` is reborrowed
            // immutably inside the closure alongside `object`'s own borrow (both
            // shared, so they coexist); `marked`/`gray` are locals, disjoint from
            // the arena. This is what keeps marking allocation-free per object.
            if let Some(retained) = self.runtime_types.get(id) {
                for &class in retained.class_roots.iter() {
                    if objects.contains_key(class) && marked.insert(class, ()).is_none() {
                        gray.push(class);
                    }
                }
            }
            if let Some(evidence) = self.runtime_test_evidence.get(id) {
                for &class in evidence.class_roots() {
                    if objects.contains_key(class) && marked.insert(class, ()).is_none() {
                        gray.push(class);
                    }
                }
            }
            if let Some(meta) = self.method_table_arms.get(id) {
                if objects.contains_key(meta.behavior) && marked.insert(meta.behavior, ()).is_none() {
                    gray.push(meta.behavior);
                }
                for &arm in meta.arms.iter() {
                    if objects.contains_key(arm) && marked.insert(arm, ()).is_none() {
                        gray.push(arm);
                    }
                }
            }
            trace_object(object, &self.product_layouts, &mut |child| {
                if objects.contains_key(child) && marked.insert(child, ()).is_none() {
                    gray.push(child);
                }
            });
        }

        let before = self.objects.len();
        self.objects.retain(|id, _| marked.contains_key(id));
        self.runtime_types.retain(|id, _| marked.contains_key(id));
        self.runtime_test_evidence.retain(|id, _| marked.contains_key(id));
        self.method_table_arms.retain(|id, _| marked.contains_key(id));
        let live = self.objects.len();
        self.live_estimated_bytes = self.objects.values().map(estimated_object_bytes).sum();
        // Scale the next threshold by how much this cycle actually reclaimed.
        // A collection that frees almost nothing has just traced the whole live
        // set for no benefit, and growing by a flat 1.5× schedules the same
        // wasted trace again almost immediately (F11).
        let reclaimed_fraction = if before > 0 { (before - live) as f64 / before as f64 } else { 1.0 };
        let factor = if reclaimed_fraction < GC_LOW_YIELD {
            GC_UNPRODUCTIVE_GROW_FACTOR
        } else {
            GC_GROW_FACTOR
        };
        self.next_gc = std::cmp::max(INITIAL_GC_THRESHOLD, (live as f64 * factor) as usize);
        self.gc_pending = false;
        #[cfg(feature = "runtime-counters")]
        {
            self.generated_getters.retain(|id, _| marked.contains_key(id));
            self.counters.gc_collections += 1;
            self.counters.gc_marked_objects += live as u64;
            self.counters.gc_swept_objects += (before - live) as u64;
            self.counters.gc_total_ns = self.counters.gc_total_ns.saturating_add(started.elapsed().as_nanos() as u64);
        }
        before - live
    }
}

pub(crate) use object::{ExactFamilyAuthority, PatternFamilyAuthority, PatternFamilyPublicationLease};

#[cfg(test)]
mod gc_stress_tests {
    use super::*;

    #[test]
    fn exact_type_attachments_follow_object_generations_and_trace_type_classes() {
        let mut heap = Heap::new();
        let object = heap.alloc_list(Vec::new());
        let nominal_root = heap.alloc_string("nominal type root".into());
        let exact = crate::typing::RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(3));
        heap.retain_runtime_type(object, exact, vec![nominal_root].into_boxed_slice());
        heap.collect(&[object]);
        assert!(heap.try_get(nominal_root).is_some());
        assert_eq!(heap.retained_runtime_type(object), Some(exact));
        heap.collect(&[]);
        assert!(heap.runtime_types.is_empty());
        let replacement = heap.alloc_list(Vec::new());
        assert_ne!(object, replacement);
        assert_eq!(heap.retained_runtime_type(replacement), None);
    }

    #[cfg(feature = "runtime-counters")]
    #[test]
    fn collection_counters_count_survivors_and_reclaimed_objects_after_reset() {
        let mut heap = Heap::new();
        let kept = heap.alloc_list(Vec::new());
        let dropped = heap.alloc_list(Vec::new());
        heap.generated_getters.insert(dropped, ());
        heap.counters.reset();
        assert_eq!(heap.collect(&[kept, kept]), 1);
        assert_eq!(heap.counters.gc_collections, 1);
        assert_eq!(heap.counters.gc_marked_objects, 1);
        assert_eq!(heap.counters.gc_swept_objects, 1);
        assert_eq!(heap.counters.total_allocations, 0);
        assert!(heap.generated_getters.is_empty());
        heap.counters.reset();
        assert_eq!(heap.counters.gc_collections, 0);
        assert_eq!(heap.counters.gc_total_ns, 0);
    }

    fn heap_with_stress(interval: Option<usize>) -> Heap {
        let mut heap = Heap::new();
        heap.gc_stress_interval = interval;
        heap.gc_stress_safepoints = 0;
        heap.gc_pending = false;
        heap
    }

    #[test]
    fn stress_interval_one_is_due_at_every_safepoint() {
        let mut heap = heap_with_stress(Some(1));
        assert!(heap.gc_due_at_safepoint());
        assert!(heap.gc_due_at_safepoint());
    }

    #[test]
    fn stress_interval_three_repeats_exactly() {
        let mut heap = heap_with_stress(Some(3));
        assert!(!heap.gc_due_at_safepoint());
        assert!(!heap.gc_due_at_safepoint());
        assert!(heap.gc_due_at_safepoint());
        assert!(!heap.gc_due_at_safepoint());
        assert!(!heap.gc_due_at_safepoint());
        assert!(heap.gc_due_at_safepoint());
    }

    #[test]
    fn ordinary_gc_pending_wins_before_stress_interval() {
        let mut heap = heap_with_stress(Some(100));
        heap.gc_pending = true;
        assert!(heap.gc_due_at_safepoint());
    }

    #[test]
    fn stress_configuration_parser_is_strict() {
        assert_eq!(parse_gc_stress_interval(None), None);
        assert_eq!(parse_gc_stress_interval(Some("0")), None);
        assert_eq!(parse_gc_stress_interval(Some("1")), Some(1));
        assert_eq!(parse_gc_stress_interval(Some("100")), Some(100));
    }
}
