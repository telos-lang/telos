//! Runtime access to compiler-reserved attribute layout slots.
//!
//! Hidden slots are not fields: they have no source selector or field identity.
//! The compiler fixes their physical offset in ClassLayout, keyed by the exact
//! attribute application plus its application-local key. Runtime consumers
//! (implementation wrappers and declaration mediators) must carry the issuing
//! AttributeApplicationId separately from the opaque LayoutSlot value, whose
//! payload contains only the local key.
//!
//! These helpers intentionally expose no reflective offset API. They are the
//! VM-private capability boundary that later attribute invocation frames use.

use crate::error::RuntimeError;
use crate::heap::{ClassId, is_strict_subclass};
use crate::value::Value;
use telos_semantic::attribute_analysis::AttributeApplicationId;

use super::{ClassKey, VM};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ResolvedHiddenAttributeSlot {
    pub(crate) declaring_class: ClassId,
    pub(crate) slot: u16,
}

impl VM {
    /// Resolves one compiler-reserved hidden slot without observing ordinary
    /// field names or walking runtime attributes.
    ///
    /// Attribute slot ownership is the pair (application, key). The source
    /// ClassLayout is the only physical-offset authority.
    pub(crate) fn resolve_hidden_attribute_slot(
        &self,
        application: &AttributeApplicationId,
        key: &str,
    ) -> Result<ResolvedHiddenAttributeSlot, RuntimeError> {
        let owner = application.owner.declaration().ok_or_else(|| {
            RuntimeError::Internal("attribute hidden slot application has no nominal declaration owner".into())
        })?;
        let module = self
            .module_registry
            .get(&owner.module)
            .map(|record| record.object)
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner module {} is not materialized", owner.module)))?;
        let name = self
            .interner
            .find(owner.name.as_ref())
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} has no interned name", owner.name)))?;
        let class_key = ClassKey { module, name };
        let declaring_class = self
            .classes
            .get(&class_key)
            .copied()
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} is not materialized", owner.name)))?;
        let layout = self
            .field_layouts
            .get(&class_key)
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} has no physical layout", owner.name)))?;
        let slot = layout
            .hidden_attribute_slots
            .iter()
            .find_map(|((candidate, candidate_key), slot)| {
                (candidate == application && candidate_key.as_ref() == key).then_some(*slot)
            })
            .ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "attribute application @{} has no reserved hidden slot {:?}",
                    application.name, key
                ))
            })?;
        Ok(ResolvedHiddenAttributeSlot { declaring_class, slot })
    }

    /// Validates that receiver is an instance of the slot's declaring class
    /// (or a strict subclass whose inherited prefix preserves the offset).
    fn validate_hidden_attribute_receiver(
        &self,
        receiver: Value,
        resolved: ResolvedHiddenAttributeSlot,
    ) -> Result<crate::heap::ObjRef, RuntimeError> {
        let object = receiver
            .as_obj()
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot receiver is not an object instance".into()))?;
        let instance = self
            .heap
            .as_instance(object)
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot receiver is not an InstanceObject".into()))?;
        if instance.class != resolved.declaring_class && !is_strict_subclass(&self.heap, instance.class, resolved.declaring_class) {
            return Err(RuntimeError::Internal(
                "attribute hidden slot receiver does not belong to the declaring class hierarchy".into(),
            ));
        }
        if usize::from(resolved.slot) >= instance.slots.len() {
            return Err(RuntimeError::Internal(
                "attribute hidden slot offset is outside the receiver layout".into(),
            ));
        }
        Ok(object)
    }

    /// Reads the raw VM value of one hidden slot.
    ///
    /// Raw absence is deliberately not projected through ordinary field
    /// semantics: hidden-state initialization policy belongs to the attribute
    /// runtime frame, not to Object field reflection.
    pub(crate) fn read_hidden_attribute_slot(
        &self,
        receiver: Value,
        application: &AttributeApplicationId,
        key: &str,
    ) -> Result<Value, RuntimeError> {
        let resolved = self.resolve_hidden_attribute_slot(application, key)?;
        let object = self.validate_hidden_attribute_receiver(receiver, resolved)?;
        Ok(self
            .heap
            .as_instance(object)
            .and_then(|instance| instance.slots.get(usize::from(resolved.slot)).copied())
            .ok_or_else(|| RuntimeError::Internal("validated attribute hidden slot became unavailable".into()))?)
    }

    /// Writes one raw VM value into an attribute-owned hidden slot.
    pub(crate) fn write_hidden_attribute_slot(
        &mut self,
        receiver: Value,
        application: &AttributeApplicationId,
        key: &str,
        value: Value,
    ) -> Result<(), RuntimeError> {
        let resolved = self.resolve_hidden_attribute_slot(application, key)?;
        let object = self.validate_hidden_attribute_receiver(receiver, resolved)?;
        let slot = self
            .heap
            .instance_mut(object)
            .slots
            .get_mut(usize::from(resolved.slot))
            .ok_or_else(|| RuntimeError::Internal("validated attribute hidden slot became unavailable".into()))?;
        *slot = value;
        Ok(())
    }
}


impl VM {
    /// Materializes and caches the frozen attribute chain attached to one exact
    /// method. Every heap value is temporarily rooted until the complete chain
    /// is committed to the MethodObject.
    pub(crate) fn ensure_method_attribute_chain_ready(
        &mut self,
        method: crate::heap::ObjRef,
    ) -> crate::error::PhResult<Option<std::sync::Arc<crate::method::RuntimeAttributeChain>>> {
        use crate::method::{
            MethodAttributeChain, RuntimeAttributeChain, RuntimeAttributeChainBody, RuntimeAttributeMediator,
        };
        use crate::modules::semantic_lowering::AttributeChainBodyLoweringSpec;

        let pending = match self.heap.method(method).attribute_chain.as_ref() {
            None => return Ok(None),
            Some(MethodAttributeChain::Ready(chain)) => return Ok(Some(std::sync::Arc::clone(chain))),
            Some(MethodAttributeChain::Pending(plan)) => std::sync::Arc::clone(plan),
        };

        let root_depth = self.temp_root_depth();
        let staged = (|| -> crate::error::PhResult<RuntimeAttributeChain> {
            let mut mediators = Vec::new();
            mediators.try_reserve_exact(pending.mediators.len()).map_err(|_| RuntimeError::ResourceLimit)?;
            for mediator in pending.mediators.iter() {
                let owner = format!(
                    "attribute mediator @{} for {}",
                    mediator.application.name,
                    pending.target.selector.encode()
                );
                let value = self.materialize_runtime_descriptor(&mediator.value, &owner)?;
                mediators.push(RuntimeAttributeMediator {
                    application: mediator.application.clone(),
                    range: mediator.range,
                    tier: mediator.tier,
                    frame: mediator.frame,
                    value,
                    witness: mediator.witness.clone(),
                });
            }

            let body = match &pending.body {
                AttributeChainBodyLoweringSpec::Declared => RuntimeAttributeChainBody::Declared,
                AttributeChainBodyLoweringSpec::Provided {
                    application,
                    range,
                    frame,
                    body,
                    witness,
                    ..
                } => {
                    let owner = format!(
                        "attribute provided body @{} for {}",
                        application.name,
                        pending.target.selector.encode()
                    );
                    RuntimeAttributeChainBody::Provided {
                        application: application.clone(),
                        range: *range,
                        frame: *frame,
                        value: self.materialize_runtime_descriptor(body, &owner)?,
                        witness: witness.clone(),
                    }
                }
            };
            Ok(RuntimeAttributeChain {
                target: pending.target.clone(),
                mediators: mediators.into_boxed_slice(),
                body,
            })
        })();

        match staged {
            Ok(chain) => {
                let chain = std::sync::Arc::new(chain);
                self.heap.method_mut(method).attribute_chain = Some(MethodAttributeChain::Ready(std::sync::Arc::clone(&chain)));
                self.truncate_temp_roots(root_depth);
                Ok(Some(chain))
            }
            Err(error) => {
                self.truncate_temp_roots(root_depth);
                Err(error)
            }
        }
    }
}


impl VM {
    /// Returns the VM-owned attribute invocation payload after validating that
    /// the receiver is the third opaque interception-capability kind.
    pub(crate) fn attribute_invocation(
        &self,
        receiver: Value,
    ) -> Result<(std::sync::Arc<crate::heap::AttributeImplementationCall>, usize, crate::heap::AttributeInvocationKind), RuntimeError> {
        let object = receiver.as_obj().and_then(|id| self.heap.try_get(id));
        match object {
            Some(crate::heap::Object::Interception(object)) => match &object.payload {
                crate::heap::InterceptionPayload::AttributeInvocation { call, cursor, kind } => {
                    Ok((std::sync::Arc::clone(call), *cursor, *kind))
                }
                _ => Err(RuntimeError::Type {
                    expected: "attribute invocation",
                    found: receiver.type_name(),
                }),
            },
            _ => Err(RuntimeError::Type {
                expected: "attribute invocation",
                found: receiver.type_name(),
            }),
        }
    }

    /// Resumes the frozen implementation chain represented by an attribute
    /// invocation. Activation is intentionally fail-closed until the method
    /// call hook installs the cursor-aware continuation.
    pub(crate) fn resume_attribute_implementation(
        &mut self,
        _receiver_index: usize,
        _capability: Value,
        _replacement: Option<Value>,
    ) -> crate::error::VmDriveResult<crate::method::CallOutcome> {
        Err(RuntimeError::Internal(
            "attribute implementation continuation reached before chain activation is enabled".into(),
        )
        .into())
    }
}
