//! ADT Case Heap Object (Part 4).

use crate::adt::{RuntimeSumSpecializationId, RuntimeVariantId};
use crate::product::ProductStorage;

/// Heap object representing a fresh constructor case result with immutable payload values.
#[derive(Clone, Debug)]
pub struct AdtCaseObject {
    pub variant: RuntimeVariantId,
    pub storage: ProductStorage,
    pub specialization: Option<RuntimeSumSpecializationId>,
    /// Constructor type-parameter bindings belong to the case value, not to
    /// the enclosing sum specialization or an unrelated caller frame.
    pub(crate) constructor_type_environment: crate::typing::RuntimeTypeEnvironmentId,
    /// Constructor evidence belongs to the case value, not to the enclosing
    /// sum specialization. The VM conformance registry traces these handles.
    pub(crate) conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
}

impl AdtCaseObject {
    pub fn new(variant: RuntimeVariantId, storage: ProductStorage) -> Self {
        Self::new_with_specialization(variant, storage, None)
    }

    pub fn new_with_specialization(variant: RuntimeVariantId, storage: ProductStorage, specialization: Option<RuntimeSumSpecializationId>) -> Self {
        Self {
            variant,
            storage,
            specialization,
            constructor_type_environment: crate::typing::RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment: crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        }
    }
}
