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
//! Historical-world lifetime is lease-driven. The VM owns the current world;
//! each in-flight send retains an Arc, publication records a Weak reference only
//! when such an external lease exists, and GC upgrades live retired worlds to
//! trace their heap handles. Once the last lease drops, the world contents are
//! released automatically; dead Weak records are pruned on later publication.

use std::collections::HashMap;
use std::sync::Arc;

use crate::heap::{ClassId, Heap, ObjRef};
use crate::interner::Symbol;

use super::VM;

/// Shared immutable binding representation used by dispatch worlds and reflective snapshots.
pub(crate) type WorldMethodBinding = crate::method::FrozenMethodBinding;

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
        Self {
            generation,
            classes: Arc::new(HashMap::new()),
        }
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns a new world with class recaptured from the already-mutated heap.
    pub(crate) fn with_recaptured_class(&self, generation: u64, class: ClassId, heap: &Heap) -> Self {
        let mut classes = (*self.classes).clone();
        classes.insert(class, Arc::new(ClassDispatchRow::capture(heap, class)));
        Self {
            generation,
            classes: Arc::new(classes),
        }
    }

    pub(crate) fn local_method(&self, class: ClassId, selector: Symbol) -> Option<WorldMethodBinding> {
        self.classes.get(&class).and_then(|row| row.method(selector)).cloned()
    }

    pub(crate) fn local_rest_method(&self, class: ClassId, base: Symbol) -> Option<WorldMethodBinding> {
        self.classes.get(&class).and_then(|row| row.rest_method(base)).cloned()
    }

    pub(crate) fn local_methods(&self, class: ClassId) -> impl Iterator<Item = (Symbol, WorldMethodBinding)> + '_ {
        self.classes
            .get(&class)
            .into_iter()
            .flat_map(|row| row.methods.iter().map(|(&selector, binding)| (selector, binding.clone())))
    }

    pub(crate) fn local_rest_methods(&self, class: ClassId) -> impl Iterator<Item = (Symbol, WorldMethodBinding)> + '_ {
        self.classes
            .get(&class)
            .into_iter()
            .flat_map(|row| row.rest_methods.iter().map(|(&base, binding)| (base, binding.clone())))
    }

    /// Looks up a selector through the fixed superclass graph while consulting
    /// only immutable world rows for local behavior.
    pub(crate) fn lookup_method(&self, heap: &Heap, mut class: ClassId, selector: Symbol) -> Option<WorldMethodBinding> {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.world_method_lookup += 1);
        loop {
            if let Some(binding) = self.local_method(class, selector) {
                return Some(binding);
            }
            class = heap.class(class).superclass?;
        }
    }

    /// Looks up a selector and retains the class whose immutable row supplied it.
    ///
    /// The superclass graph is fixed in the current behavior-world theorem scope,
    /// so only the method rows need to come from the captured world.
    pub(crate) fn lookup_method_with_definer(&self, heap: &Heap, mut class: ClassId, selector: Symbol) -> Option<(WorldMethodBinding, ClassId)> {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.world_method_lookup += 1);
        loop {
            if let Some(binding) = self.local_method(class, selector) {
                return Some((binding, class));
            }
            class = heap.class(class).superclass?;
        }
    }

    pub(crate) fn lookup_rest_method(&self, heap: &Heap, mut class: ClassId, base: Symbol) -> Option<WorldMethodBinding> {
        loop {
            if let Some(binding) = self.local_rest_method(class, base) {
                return Some(binding);
            }
            class = heap.class(class).superclass?;
        }
    }

    /// Looks up a rest-family declaration and retains the class whose
    /// immutable world row supplied it. Conditional Family activation uses
    /// this to distinguish a genuine subclass override from its selected
    /// conditional fallback without re-running impl applicability.
    pub(crate) fn lookup_rest_method_with_definer(&self, heap: &Heap, mut class: ClassId, base: Symbol) -> Option<(WorldMethodBinding, ClassId)> {
        loop {
            if let Some(binding) = self.local_rest_method(class, base) {
                return Some((binding, class));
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
    /// Until publication can prove route-contract refinement for a new exact
    /// overload, conservatively refuse to shadow a live Family's symbolic rest
    /// operation with an exact declaration that was not acquired. A rest
    /// declaration is one symbolic grant, not an enumeration of future methods.
    /// Called before any class dictionary mutation.
    pub(crate) fn validate_family_publication(&mut self, class: ClassId, selector: Symbol, method: ObjRef) -> crate::error::PhResult<()> {
        use telos_common::selector::Selector;
        self.family_publication_leases.retain(|lease| lease.strong_count() != 0);
        let candidate = self.heap.method(method);
        // The current check concerns newly shadowing exact operations only;
        // it does not certify arbitrary replacement result contracts.
        if candidate.signature.rest.is_some() {
            return Ok(());
        }
        let Ok(selector) = Selector::try_decode_exact(self.resolve_symbol(selector)) else {
            return Ok(());
        };
        for lease in self.family_publication_leases.iter().filter_map(std::sync::Weak::upgrade) {
            if !lease.pattern.matches(&selector) || lease.restricted_scope.as_ref().is_some_and(|scope| !scope.contains(&selector)) {
                continue;
            }
            let mut cursor = Some(lease.target_class);
            let mut affected = false;
            while let Some(current) = cursor {
                if current == class {
                    affected = true;
                    break;
                }
                cursor = self.heap.class(current).superclass;
            }
            if !affected {
                continue;
            }
            let mut rest_admitted = false;
            let mut exact_admitted = false;
            for member in lease.members.iter().filter(|member| member.domain.contains(&selector)) {
                if member.domain.positional_rest() || member.domain.labeled_rest() {
                    rest_admitted = true;
                } else {
                    exact_admitted = true;
                }
            }
            if rest_admitted && !exact_admitted {
                return Err(crate::error::RuntimeError::NotAllowed(format!(
                    "publication of {} would shadow a live Family's acquired symbolic rest domain without a route compatibility proof",
                    selector.encode()
                ))
                .into());
            }
        }
        Ok(())
    }

    /// Publishes one behavior mutation into a fresh immutable dispatch world.
    ///
    /// Call this only after the heap class row has been updated successfully.
    /// The generation and snapshot advance together; callers must not mutate
    /// method/rest dictionaries and bump world_version separately.
    pub(crate) fn publish_dispatch_class(&mut self, class: ClassId) {
        self.world_version = self.world_version.checked_add(1).expect("dispatch world generation overflow");
        let next = self.dispatch_world.with_recaptured_class(self.world_version, class, &self.heap);

        // Weak retirement keeps historical worlds visible to the Telos GC only
        // while some external Arc lease (an in-flight send or fiber-owned
        // bilateral operation) can still execute through them. Expired weak
        // records retain no world contents and are pruned opportunistically.
        self.retired_dispatch_worlds.retain(|world| world.strong_count() != 0);
        let previous = std::mem::replace(&mut self.dispatch_world, Arc::new(next));
        if Arc::strong_count(&previous) > 1 {
            self.retired_dispatch_worlds.push(Arc::downgrade(&previous));
        }
    }
}
