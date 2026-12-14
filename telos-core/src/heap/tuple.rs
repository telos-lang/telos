//! A native, heap-backed fixed-arity immutable product.
//!
//! Realizes [ADR-0032 §1](../../../docs/adr/accepted/0032-collections-representation-and-literals.md)
//! (native heap-arm representation) and
//! [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)
//! (the raw-primitive floor amendment): `Tuple` is a dedicated
//! [`crate::heap::Object::Tuple`] heap variant, mirroring
//! [`crate::heap::ListObject`] — **not** an [`crate::heap::InstanceObject`].
//! Unlike `List`, immutability is a **representation guarantee**: the backing
//! `Box<[Value]>` is a fixed-length slice, and [`TupleObject`] exposes no
//! mutation accessor at all (`docs/spec/v0.2/core/tuple-and-range.md` §1) — a
//! later diff cannot accidentally reintroduce mutation the way a missing
//! selector could.

use crate::product::{ProductStorage, RuntimeAnonymousProductDescriptorId};

/// A native, fixed-length immutable Tuple product.
///
/// The three VM-blessed floor primitives
/// ([ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md),
/// `telos-core/src/primitive/tuple.rs`) operate directly on this buffer;
/// the surfaced `at(_)`/`size`/`each(_)`/`==`/`hash` protocol is defined in
/// `.telos` over those primitives (`tuple-and-range.md` §1).
#[derive(Debug, Clone, PartialEq)]
pub struct TupleObject {
    descriptor: RuntimeAnonymousProductDescriptorId,
    storage: ProductStorage,
}

impl TupleObject {
    pub(crate) fn new(descriptor: RuntimeAnonymousProductDescriptorId, storage: ProductStorage) -> Self {
        Self { descriptor, storage }
    }

    pub fn descriptor(&self) -> RuntimeAnonymousProductDescriptorId {
        self.descriptor
    }

    pub fn storage(&self) -> &ProductStorage {
        &self.storage
    }
}

/// An immutable O(1) root-relative view over an existing [`TupleObject`].
///
/// Shares the `Tuple` language class and value semantics while keeping
/// [`TupleObject`] compact for dense roots. Nested slices always compose
/// directly against the ultimate root `TupleObject`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TupleSliceObject {
    root: super::ObjRef,
    positional_start: u32,
    positional_len: u32,
    labeled_start: u32,
    labeled_len: u32,
}

impl TupleSliceObject {
    pub(crate) fn new(root: super::ObjRef, positional_start: u32, positional_len: u32, labeled_start: u32, labeled_len: u32) -> Self {
        Self {
            root,
            positional_start,
            positional_len,
            labeled_start,
            labeled_len,
        }
    }

    pub fn root(&self) -> super::ObjRef {
        self.root
    }

    pub fn positional_start(&self) -> u32 {
        self.positional_start
    }

    pub fn positional_len(&self) -> u32 {
        self.positional_len
    }

    pub fn labeled_start(&self) -> u32 {
        self.labeled_start
    }

    pub fn labeled_len(&self) -> u32 {
        self.labeled_len
    }

    pub fn total_len(&self) -> u32 {
        self.positional_len + self.labeled_len
    }
}

/// An immutable lazy `Tuple` backed by a committed metadata descriptor sequence.
///
/// Shares the `Tuple` language class and value semantics while deferring
/// `TypeDescriptor` element materialization until an individual coordinate is read.
#[derive(Debug, Clone)]
pub struct MetadataTupleObject {
    pub sequence: std::sync::Arc<crate::typing::descriptor_materialize::MetadataSequence>,
    pub start: u32,
    pub len: u32,
}

impl PartialEq for MetadataTupleObject {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.sequence.uid == other.sequence.uid && self.start == other.start && self.len == other.len
    }
}

impl Eq for MetadataTupleObject {}
