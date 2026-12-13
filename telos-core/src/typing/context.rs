//! Runtime typing context, descriptor weak cache, and capabilities.

use crate::heap::ObjRef;
use crate::typing::capability::{TypingCapabilities, TypingCapability};
use crate::typing::handle::{MetadataPoolId, RuntimeSemanticHandle};
use crate::typing::overlay::RuntimeTypingOverlay;
use std::collections::HashMap;
use telos_type_meta::header::MetadataProfile;

/// Runtime typing context data attached to typing context objects.
#[derive(Clone, Debug)]
pub struct TypingContextData {
    pub base_pools: Box<[MetadataPoolId]>,
    pub profile: MetadataProfile,
    pub capabilities: TypingCapabilities,
    pub overlay: RuntimeTypingOverlay,
    /// Weak cache of descriptor objects. NOT traced by the garbage collector!
    pub descriptor_cache: HashMap<RuntimeSemanticHandle, ObjRef>,
}

impl TypingContextData {
    pub fn new(base_pools: Box<[MetadataPoolId]>) -> Self {
        Self::with_profile(base_pools, MetadataProfile::RuntimePublic)
    }

    pub fn with_profile(base_pools: Box<[MetadataPoolId]>, profile: MetadataProfile) -> Self {
        Self {
            base_pools,
            profile,
            capabilities: TypingCapabilities::for_profile(profile),
            overlay: RuntimeTypingOverlay::new(),
            descriptor_cache: HashMap::new(),
        }
    }

    pub fn with_capabilities(base_pools: Box<[MetadataPoolId]>, profile: MetadataProfile, capabilities: TypingCapabilities) -> Self {
        Self {
            base_pools,
            profile,
            capabilities,
            overlay: RuntimeTypingOverlay::new(),
            descriptor_cache: HashMap::new(),
        }
    }

    /// Checked registry-aware formation for runtime Tuple producers.
    pub(crate) fn try_tuple_ref(
        &mut self,
        registry: &crate::typing::registry::RuntimeTypingRegistry,
        elements: Box<[crate::typing::overlay::RuntimeTupleElement]>,
        positional: crate::typing::overlay::RuntimePackRemainder,
        labeled: crate::typing::overlay::RuntimePackRemainder,
    ) -> Option<crate::typing::handle::RuntimeTypeRef> {
        use crate::typing::handle::RuntimeTypeRef as T;
        use crate::typing::overlay::{RuntimeOverlayTypeNode as N, RuntimePackRemainder as R, ordered_tuple_labels_valid};
        use telos_type_meta::{kind::KindNode, type_node::TypeNode};
        if !ordered_tuple_labels_valid(elements.iter().map(|e| e.label.as_deref())) {
            return None;
        }
        let base_entry = |pool, node: telos_type_meta::type_node::TypeNodeId| {
            let loaded = registry.get_pool(pool)?;
            let entry = loaded.bundle.types.get(node.0 as usize)?;
            let kind = &loaded.bundle.kinds.get(entry.kind.0 as usize)?.node;
            Some((entry, kind))
        };
        let mut adapter = None;
        let mut proper = |ty| match ty {
            T::Base { pool, node } => matches!(base_entry(pool, node), Some((_, KindNode::Type))).then_some(()),
            T::Overlay(id) => match self.overlay.type_node(id)? {
                N::TypePack(_) | N::LabeledTypePack(_) | N::CompleteTypePack { .. } | N::TypeLambda { .. } => None,
                N::Nominal { class } => {
                    if let Some((pool, declaration)) = crate::typing::inspect::declaration_record_for_class(registry, *class) {
                        let kind = &registry.get_pool(pool)?.bundle.kinds.get(declaration.kind.0 as usize)?.node;
                        matches!(kind, KindNode::Type).then_some(())
                    } else {
                        // Preserve the existing runtime-only nominal authority.
                        Some(())
                    }
                }
                N::Applied { .. } => {
                    let adapter = adapter.get_or_insert_with(|| crate::typing::relation::RuntimeTypes::new_lazy(self, registry));
                    let term = adapter.checked_tuple_application_term(ty, 0)?;
                    adapter.store.is_proper_type(term).then_some(())
                }
                _ => Some(()),
            },
        };
        for element in elements.iter() {
            proper(element.ty)?;
        }
        let mut tail = |remainder| {
            let R::Typed(ty) = remainder else { return Some(remainder) };
            proper(ty)?;
            let never = match ty {
                T::Base { pool, node } => matches!(base_entry(pool, node), Some((entry, _)) if matches!(entry.form, TypeNode::Never)),
                T::Overlay(id) => matches!(self.overlay.type_node(id), Some(N::Special(name)) if name.as_ref() == "Never"),
            };
            Some(if never { R::None } else { remainder })
        };
        let positional_remainder = tail(positional)?;
        let labeled_remainder = tail(labeled)?;
        drop(adapter);
        self.overlay
            .try_intern_type(N::OpenTuple {
                elements,
                positional_remainder,
                labeled_remainder,
            })
            .map(T::Overlay)
    }

    pub fn can(&self, capability: TypingCapability) -> bool {
        self.capabilities.contains(capability)
    }
}
