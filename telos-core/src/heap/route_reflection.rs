//! Heap representation of route-reflection views and frozen route snapshots.
//!
//! The Telos classes `DynamicMethodView`, `TypeArgumentView`,
//! `TypeDescriptorView`, `DynamicMethod`, and `DynamicRoute`
//! (`packages/universe/src/reflect/routes.telos` and `dynamic_route.telos`)
//! share one heap object, [`RouteReflectionObject`].
//! The object records which Universe class it is an instance of and a payload
//! that is frozen at acquisition: nothing here is mutated after allocation, so
//! sharing a payload never amplifies authority.
//!
//! Views are `(shared backing, start, length)` triples ([`RouteView`]): count
//! and index are O(1), enumeration allocates no language collection, and the
//! wrapper object's identity never participates in descriptor equality.

use std::sync::Arc;

use crate::heap::{ClassId, ObjRef};
use crate::value::Value;

/// Immutable `(backing, start, length)` window over shared reflection values.
///
/// The backing is reference counted, so a window can outlive the producer that
/// created it, and sub-windows never copy elements. Elements are heap values
/// already filtered by the producer for one viewer; a view never exposes more
/// than the backing it was given.
#[derive(Clone, Debug)]
pub struct RouteView {
    /// Shared, immutable element storage.
    backing: Arc<[Value]>,
    /// Index of the first visible element.
    start: usize,
    /// Number of visible elements.
    len: usize,
}

impl RouteView {
    /// Creates a view over the whole `backing`.
    pub fn new(backing: Arc<[Value]>) -> Self {
        let len = backing.len();
        Self { backing, start: 0, len }
    }

    /// Creates a sub-window of `len` elements beginning at `start` of this
    /// view, or `None` when the window leaves the view.
    pub fn window(&self, start: usize, len: usize) -> Option<Self> {
        let end = start.checked_add(len)?;
        if end > self.len {
            return None;
        }
        Some(Self {
            backing: Arc::clone(&self.backing),
            start: self.start + start,
            len,
        })
    }

    /// Number of visible elements.
    pub fn count(&self) -> usize {
        self.len
    }

    /// Returns the element at `index`, or `None` past the end.
    pub fn get(&self, index: usize) -> Option<Value> {
        (index < self.len).then(|| self.backing[self.start + index])
    }

    /// Iterates the visible elements in canonical order without allocating.
    pub fn iter(&self) -> impl Iterator<Item = Value> + '_ {
        self.backing[self.start..self.start + self.len].iter().copied()
    }
}

/// Observational route snapshot for one exact selector.
///
/// `methods` holds the captured arm `Method` objects in canonical arm order.
/// The slice index is the arm rank, so a selected arm maps to its method
/// directly and no second signature scan exists. A single non-route method is
/// a one-arm snapshot. The compiler-owned route head is never stored: it has
/// no `DynamicMethod` identity.
#[derive(Clone, Debug)]
pub struct DynamicRouteSnapshot {
    /// The requested exact selector, as a `Selector` data value.
    pub selector: Value,
    /// Table-scoped `RouteSetDescriptor`, or `None` while the semantic arm
    /// contracts cannot yet be reified (see `reflect_route_descriptor`).
    pub descriptor: Option<Value>,
    /// Captured arm methods, index-aligned with the descriptor arms.
    pub methods: Arc<[ObjRef]>,
    /// Pack of immutable MethodDescriptors, aligned with the captured arms.
    pub methods_view: Value,
    /// Original `DispatchRoute` declaration for rest-backed snapshots; `None`
    /// for an exact declaration.
    pub declaration_route: Option<Value>,
    /// VM world version at acquisition. Later class mutations do not change
    /// this snapshot; the captured methods keep their own live bodies.
    pub world_version: u64,
    /// Behavior (`ClassId`) this route snapshot was observed from, when any.
    pub behavior: Option<ClassId>,
}

/// What a [`RouteReflectionObject`] holds.
#[derive(Clone, Debug)]
pub enum RouteReflectionPayload {
    /// A count/index view ([`RouteView`]) of one of the eight view classes.
    View(RouteView),
    /// A `DynamicMethod`: a captured executable arm method.
    DynamicMethod {
        /// The captured `Method` object.
        method: ObjRef,
        /// Exact or symbolic declaration route retained by this handle.
        route: Value,
        /// Exact acquired operation, including rest specialization.
        selector: crate::interner::Symbol,
        /// Captured lexical authority for this exact entry only.
        authority: (Option<ClassId>, crate::method::RuntimeAccessOrigin),
        /// Captured specialized holder/receiver type domain when acquired from a behavior.
        receiver_type: Option<crate::typing::RuntimeTypeRef>,
    },
    /// An observational `DynamicRoute` snapshot.
    DynamicRoute(Box<DynamicRouteSnapshot>),
}

/// Heap object shared by every route-reflection class.
#[derive(Clone, Debug)]
pub struct RouteReflectionObject {
    /// The Universe class this object is an instance of.
    pub class: ClassId,
    /// Frozen payload.
    pub payload: RouteReflectionPayload,
}
