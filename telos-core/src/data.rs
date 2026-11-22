//! Runtime descriptor and registry for materialized data declarations.

use crate::heap::ClassId;
use crate::product::ProductLayoutId;
use crate::typing::handle::RuntimeTypeRef;
use telos_semantic::identity::{DataComponentId, DeclarationId};
use std::collections::HashMap;

/// Identifies an interned concrete data descriptor in [`RuntimeDataRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct RuntimeDataDescriptorId(pub u32);

/// Runtime metadata for one concrete specialization of a `data` declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeDataDescriptor {
    pub semantic_owner: DeclarationId,
    pub runtime_id: RuntimeDataDescriptorId,
    pub behavior_class: ClassId,
    pub exact_type: Option<RuntimeTypeRef>,
    pub layout: ProductLayoutId,
    /// Declaration component ordinal to exact specialization logical slot.
    /// `None` means the declaration has a fixed, identity-ordered layout.
    pub component_slots: Option<Box<[u32]>>,
    /// Physicalized `StorageRepresentation` slots indexed by exact specialization
    /// product slot. `None` when zero components use `StorageRepresentation`.
    pub(crate) represented_slots: Option<Box<[Option<(crate::vm::RuntimeRepresentationId, RuntimeTypeRef)>]>>,
}

/// Complete specialization supplied to exact descriptor interning. Identity is
/// assigned by the registry rather than by the caller.
pub struct RuntimeDataSpecialization {
    pub semantic_owner: DeclarationId,
    pub behavior_class: ClassId,
    pub exact_type: RuntimeTypeRef,
    pub layout: ProductLayoutId,
    pub component_slots: Option<Box<[u32]>>,
}

/// Source-owned component identity retained for validated native construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeDataComponent {
    pub(crate) id: DataComponentId,
    pub(crate) local_name: Box<str>,
    pub(crate) logical_index: u32,
}

/// Registered declaration schema for a source-defined `data` type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeDataDeclaration {
    pub(crate) owner: DeclarationId,
    pub(crate) behavior_class: ClassId,
    pub(crate) components: Box<[RuntimeDataComponent]>,
    /// Descriptor used for fixed, non-generic declarations. Generic data
    /// declarations remain constructible through their lowering recipe.
    pub(crate) fixed_descriptor: Option<RuntimeDataDescriptorId>,
}

/// VM-level registry managing interned data descriptors.
#[derive(Debug, Clone, Default)]
pub struct RuntimeDataRegistry {
    descriptors: Vec<RuntimeDataDescriptor>,
    descriptor_by_key: HashMap<(DeclarationId, Option<RuntimeTypeRef>), RuntimeDataDescriptorId>,
    descriptor_by_class: HashMap<ClassId, RuntimeDataDescriptorId>,
    behavior_class_by_declaration: HashMap<DeclarationId, ClassId>,
    declarations: HashMap<DeclarationId, RuntimeDataDeclaration>,
}

impl RuntimeDataRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers/interns a concrete data descriptor for a given semantic owner and exact type.
    pub fn register(
        &mut self,
        semantic_owner: DeclarationId,
        behavior_class: ClassId,
        exact_type: Option<RuntimeTypeRef>,
        layout: ProductLayoutId,
    ) -> RuntimeDataDescriptorId {
        self.register_with_component_slots(semantic_owner, behavior_class, exact_type, layout, None)
    }

    pub fn register_with_component_slots(
        &mut self,
        semantic_owner: DeclarationId,
        behavior_class: ClassId,
        exact_type: Option<RuntimeTypeRef>,
        layout: ProductLayoutId,
        component_slots: Option<Box<[u32]>>,
    ) -> RuntimeDataDescriptorId {
        let behavior_class = self.register_behavior_class(semantic_owner.clone(), behavior_class);
        let key = (semantic_owner.clone(), exact_type);
        if let Some(&existing) = self.descriptor_by_key.get(&key) {
            if component_slots.is_some()
                && let Some(descriptor) = self.descriptors.get_mut(existing.0 as usize)
            {
                descriptor.component_slots = component_slots;
            }
            return existing;
        }

        let runtime_id = RuntimeDataDescriptorId(self.descriptors.len() as u32);
        let descriptor = RuntimeDataDescriptor {
            semantic_owner,
            runtime_id,
            behavior_class,
            exact_type,
            layout,
            component_slots,
            represented_slots: None,
        };

        self.descriptors.push(descriptor);
        self.descriptor_by_key.insert(key, runtime_id);
        self.descriptor_by_class.entry(behavior_class).or_insert(runtime_id);
        runtime_id
    }

    /// Interns an exact specialization across metadata/overlay representations.
    /// The first descriptor remains the representative, so already-issued data
    /// values retain their identity. Raw handles cache aliases only; runtime
    /// typing's complete recursive comparison decides equivalence.
    pub fn intern_exact_with_component_slots(
        &mut self,
        descriptor: RuntimeDataSpecialization,
        context: &crate::typing::TypingContextData,
        typing: &crate::typing::RuntimeTypingRegistry,
    ) -> Result<RuntimeDataDescriptorId, &'static str> {
        let exact_type = descriptor.exact_type;
        let key = (descriptor.semantic_owner.clone(), Some(exact_type));
        let existing = self.descriptor_by_key.get(&key).copied().or_else(|| {
            self.descriptors
                .iter()
                .find(|candidate| {
                    candidate.semantic_owner == descriptor.semantic_owner
                        && candidate
                            .exact_type
                            .is_some_and(|ty| crate::typing::identity::equivalent(context, typing, ty, exact_type))
                })
                .map(|candidate| candidate.runtime_id)
        });
        if let Some(id) = existing {
            let canonical = &self.descriptors[id.0 as usize];
            // Direct closed lowering may use compact lanes while a generic
            // body uses Value lanes. Construction consumes the representative's
            // layout, as with the raw-handle interner, so physical layout is
            // deliberately not part of exact type identity.
            if canonical.component_slots != descriptor.component_slots {
                return Err("equivalent exact data types have inconsistent component mappings");
            }
            self.descriptor_by_key.insert(key, id);
            return Ok(id);
        }
        Ok(self.register_with_component_slots(
            descriptor.semantic_owner,
            descriptor.behavior_class,
            Some(exact_type),
            descriptor.layout,
            descriptor.component_slots,
        ))
    }

    /// Registers one declaration's shared behavior class independently of any
    /// fixed or specialized product layout.
    pub fn register_behavior_class(&mut self, owner: DeclarationId, class: ClassId) -> ClassId {
        *self.behavior_class_by_declaration.entry(owner).or_insert(class)
    }

    /// Registers a declaration's component schema, rejecting inconsistent
    /// repetitions even when the declaration has already acquired a behavior
    /// class through an earlier lowering path.
    pub(crate) fn register_declaration(
        &mut self,
        owner: DeclarationId,
        behavior_class: ClassId,
        components: Box<[RuntimeDataComponent]>,
        fixed_descriptor: Option<RuntimeDataDescriptorId>,
    ) -> Result<(), &'static str> {
        validate_component_schema(&owner, &components)?;
        if self.behavior_class_for_declaration(&owner).is_some_and(|class| class != behavior_class) {
            return Err("data declaration was registered with a different behavior class");
        }
        if let Some(descriptor_id) = fixed_descriptor {
            let descriptor = self.descriptor(descriptor_id).ok_or("data declaration references an unknown descriptor")?;
            if descriptor.semantic_owner != owner || descriptor.behavior_class != behavior_class {
                return Err("data declaration descriptor does not match its owner and behavior class");
            }
            let expected_slots = (0..components.len()).map(|index| index as u32).collect::<Vec<_>>();
            if descriptor.component_slots.as_deref() != Some(expected_slots.as_slice()) {
                return Err("data declaration descriptor component mapping does not match its schema");
            }
        }

        if let Some(existing) = self.declarations.get(&owner) {
            if existing.behavior_class != behavior_class || existing.components != components {
                return Err("data declaration component schema changed after registration");
            }
            if let (Some(old), Some(new)) = (existing.fixed_descriptor, fixed_descriptor) {
                let old_descriptor = self.descriptor(old).ok_or("data declaration references an unknown descriptor")?;
                let new_descriptor = self.descriptor(new).ok_or("data declaration references an unknown descriptor")?;
                if old != new
                    || old_descriptor.layout != new_descriptor.layout
                    || old_descriptor.component_slots != new_descriptor.component_slots
                {
                    return Err("data declaration fixed descriptor layout changed after registration");
                }
            }
            if existing.fixed_descriptor.is_none() && fixed_descriptor.is_some() {
                if let Some(existing) = self.declarations.get_mut(&owner) {
                    existing.fixed_descriptor = fixed_descriptor;
                }
            }
            return Ok(());
        }

        self.behavior_class_by_declaration.insert(owner.clone(), behavior_class);
        self.declarations.insert(
            owner.clone(),
            RuntimeDataDeclaration {
                owner,
                behavior_class,
                components,
                fixed_descriptor,
            },
        );
        Ok(())
    }

    /// Looks up the registered declaration schema for a source owner.
    pub(crate) fn declaration(&self, owner: &DeclarationId) -> Option<&RuntimeDataDeclaration> {
        self.declarations.get(owner)
    }

    pub fn behavior_class_for_declaration(&self, owner: &DeclarationId) -> Option<ClassId> {
        self.behavior_class_by_declaration.get(owner).copied()
    }

    /// Attaches physicalized `StorageRepresentation` slots to a concrete descriptor
    /// without altering its exact type or already-bound canonical layout.
    pub(crate) fn set_descriptor_represented_slots(
        &mut self,
        id: RuntimeDataDescriptorId,
        represented_slots: Option<Box<[Option<(crate::vm::RuntimeRepresentationId, RuntimeTypeRef)>]>>,
    ) {
        if let Some(descriptor) = self.descriptors.get_mut(id.0 as usize)
            && descriptor.represented_slots.is_none()
        {
            descriptor.represented_slots = represented_slots;
        }
    }

    /// Attaches canonical nominal metadata without changing already-issued value identity.
    pub fn bind_nominal_type(&mut self, id: RuntimeDataDescriptorId, exact_type: RuntimeTypeRef) {
        let descriptor = &mut self.descriptors[id.0 as usize];
        descriptor.exact_type = Some(exact_type);
        self.descriptor_by_key.insert((descriptor.semantic_owner.clone(), Some(exact_type)), id);
    }

    /// Looks up a descriptor by its ID.
    pub fn descriptor(&self, id: RuntimeDataDescriptorId) -> Option<&RuntimeDataDescriptor> {
        self.descriptors.get(id.0 as usize)
    }

    /// Looks up a descriptor ID by its behavior class.
    pub fn descriptor_by_behavior_class(&self, class: ClassId) -> Option<RuntimeDataDescriptorId> {
        self.descriptor_by_class.get(&class).copied()
    }

    /// Looks up a descriptor ID by semantic owner declaration.
    pub fn descriptor_by_declaration(&self, owner: &DeclarationId) -> Option<RuntimeDataDescriptorId> {
        self.descriptors.iter().find(|d| &d.semantic_owner == owner).map(|d| d.runtime_id)
    }

    /// Enumerates the canonical behavior descriptors, including their
    /// semantic owners, for runtime publication of source-owned data values.
    pub fn descriptors(&self) -> impl Iterator<Item = &RuntimeDataDescriptor> {
        self.descriptors.iter()
    }

    /// Enumerates all behavior classes rooted by this registry for GC root marking.
    pub fn all_behavior_classes(&self) -> impl Iterator<Item = ClassId> + '_ {
        self.behavior_class_by_declaration.values().copied()
    }
}

pub(crate) fn validate_component_schema(owner: &DeclarationId, components: &[RuntimeDataComponent]) -> Result<(), &'static str> {
    let mut names = std::collections::HashSet::with_capacity(components.len());
    let mut identity_indexes = vec![false; components.len()];
    let mut logical_indexes = vec![false; components.len()];
    for component in components {
        if component.id.owner != *owner {
            return Err("data declaration component belongs to a different owner");
        }
        if component.local_name.is_empty() {
            return Err("data declaration component has an empty name");
        }
        if !names.insert(component.local_name.as_ref()) {
            return Err("data declaration component names are not unique");
        }
        if component.id.index as usize >= identity_indexes.len() {
            return Err("data declaration component identities are not dense");
        }
        if std::mem::replace(&mut identity_indexes[component.id.index as usize], true) {
            return Err("data declaration component identities are not unique");
        }
        if component.logical_index as usize >= logical_indexes.len() {
            return Err("data declaration component logical indexes are not dense");
        }
        let index = component.logical_index as usize;
        if std::mem::replace(&mut logical_indexes[index], true) {
            return Err("data declaration component logical indexes are not unique");
        }
    }
    if identity_indexes.iter().any(|seen| !seen) {
        return Err("data declaration component identities are not dense");
    }
    if logical_indexes.iter().any(|seen| !seen) {
        return Err("data declaration component logical indexes are not dense");
    }
    Ok(())
}
