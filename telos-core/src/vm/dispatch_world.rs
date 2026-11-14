//! Immutable runtime dispatch-world snapshots.
//!
//! The production VM historically stored behavior only in mutable
//! ClassObject method dictionaries and used VM::world_version solely as an
//! inline-cache invalidation epoch. The live-evolution paper needs a stronger
//! object: a send must retain the exact method/rest bindings and typed-route
//! arm membership that were current at its capture boundary.
//!
//! A DispatchWorld is immutable and persistent at class-row granularity:
//! publishing a behavior mutation clones the world index, replaces only the
//! changed class row, and shares every unchanged row through Arc.
//!
//! The paper's first implementation scope fixes the runtime type universe.
//! Superclass links are therefore not copied into this snapshot yet; lookup
//! walks the VM heap's fixed superclass links while reading local behavior
//! rows exclusively from the captured world. P20 requires hierarchy mutation
//! to be rejected before it can be a compatible behavior update.
//!
//! No escaped-world reclamation policy is implemented here. The VM retains
//! the current world, while each in-flight send retains its captured Arc.

use std::collections::HashMap;
use std::sync::Arc;

use crate::heap::{ClassId, Heap, ObjRef};
use crate::interner::Symbol;
use crate::method::MethodRoute;

use super::VM;

/// One exact local selector binding frozen in a dispatch world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WorldMethodBinding {
    /// Ordinary method object whose executable identity is immutable after installation.
    Direct(ObjRef),
    /// Typed route head plus the exact arm table visible in this world.
    Route {
        head: ObjRef,
        arms: Arc<[Option<ObjRef>]>,
    },
}

impl WorldMethodBinding {
    fn capture(heap: &Heap, method: ObjRef) -> Self {
        match heap.method(method).route.as_deref() {
            Some(MethodRoute::Head { arms }) => Self::Route {
                head: method,
                arms: Arc::from(arms.clone().into_boxed_slice()),
            },
            _ => Self::Direct(method),
        }
    }

    pub(crate) fn head(&self) -> ObjRef {
        match self {
            Self::Direct(method) => *method,
            Self::Route { head, .. } => *head,
        }
    }

    pub(crate) fn route_arms(&self) -> Option<&[Option<ObjRef>]> {
        match self {
            Self::Direct(_) => None,
            Self::Route { arms, .. } => Some(arms),
        }
    }

    fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        push(self.head());
        if let Self::Route { arms, .. } = self {
            for arm in arms.iter().flatten().copied() {
                push(arm);
            }
        }
    }
}

/// Immutable behavior defined directly on one class or metaclass.
#[derive(Clone, Debug, Default)]
pub(crate) struct ClassDispatchRow {
    methods: HashMap<Symbol, WorldMethodBinding>,
    rest_methods: HashMap<Symbol, WorldMethodBinding>,
}

impl ClassDispatchRow {
    fn capture(heap: &Heap, class: ClassId) -> Self {
        let class = heap.class(class);
        let methods = class
            .methods
            .iter()
            .map(|(&selector, &method)| (selector, WorldMethodBinding::capture(heap, method)))
            .collect();
        let rest_methods = class
            .rest_methods
            .iter()
            .map(|(&base, &method)| (base, WorldMethodBinding::capture(heap, method)))
            .collect();
        Self { methods, rest_methods }
    }

    pub(crate) fn method(&self, selector: Symbol) -> Option<&WorldMethodBinding> {
        self.methods.get(&selector)
    }

    pub(crate) fn rest_method(&self, base: Symbol) -> Option<&WorldMethodBinding> {
        self.rest_methods.get(&base)
    }

    fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        for binding in self.methods.values() {
            binding.trace_handles(push);
        }
        for binding in self.rest_methods.values() {
            binding.trace_handles(push);
        }
    }
}

/// Immutable mapping from runtime classes to their local dispatch behavior.
#[derive(Clone, Debug)]
pub(crate) struct DispatchWorld {
    generation: u64,
    classes: Arc<HashMap<ClassId, Arc<ClassDispatchRow>>>,
}

impl DispatchWorld {
    pub(crate) fn empty(generation: u64) -> Self {
        Self { generation, classes: Arc::new(HashMap::new()) }
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns a new world with class recaptured from the already-mutated heap.
    pub(crate) fn with_recaptured_class(
        &self,
        generation: u64,
        class: ClassId,
        heap: &Heap,
    ) -> Self {
        let mut classes = (*self.classes).clone();
        classes.insert(class, Arc::new(ClassDispatchRow::capture(heap, class)));
        Self { generation, classes: Arc::new(classes) }
    }

    pub(crate) fn local_method(
        &self,
        class: ClassId,
        selector: Symbol,
    ) -> Option<WorldMethodBinding> {
        self.classes.get(&class).and_then(|row| row.method(selector)).cloned()
    }

    pub(crate) fn local_rest_method(
        &self,
        class: ClassId,
        base: Symbol,
    ) -> Option<WorldMethodBinding> {
        self.classes.get(&class).and_then(|row| row.rest_method(base)).cloned()
    }

    /// Looks up a selector through the fixed superclass graph while consulting
    /// only immutable world rows for local behavior.
    pub(crate) fn lookup_method(
        &self,
        heap: &Heap,
        mut class: ClassId,
        selector: Symbol,
    ) -> Option<WorldMethodBinding> {
        loop {
            if let Some(binding) = self.local_method(class, selector) {
                return Some(binding);
            }
            class = heap.class(class).superclass?;
        }
    }

    pub(crate) fn lookup_rest_method(
        &self,
        heap: &Heap,
        mut class: ClassId,
        base: Symbol,
    ) -> Option<WorldMethodBinding> {
        loop {
            if let Some(binding) = self.local_rest_method(class, base) {
                return Some(binding);
            }
            class = heap.class(class).superclass?;
        }
    }

    /// Enumerates every heap handle retained by this world for GC rooting.
    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        for (&class, row) in self.classes.iter() {
            push(class);
            row.trace_handles(push);
        }
    }
}

impl VM {
    /// Publishes one behavior mutation into a fresh immutable dispatch world.
    ///
    /// Call this only after the heap class row has been updated successfully.
    /// The generation and snapshot advance together; callers must not mutate
    /// method/rest dictionaries and bump world_version separately.
    pub(crate) fn publish_dispatch_class(&mut self, class: ClassId) {
        self.world_version = self
            .world_version
            .checked_add(1)
            .expect("dispatch world generation overflow");
        let next = self
            .dispatch_world
            .with_recaptured_class(self.world_version, class, &self.heap);
        self.dispatch_world = Arc::new(next);
    }
}
