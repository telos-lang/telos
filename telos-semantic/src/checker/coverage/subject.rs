//! Coverage subject representation pairing canonical TypeId and query-local LocalType.

use crate::identity::BindingId;
use crate::match_semantics::ResolvedInterceptArm;
use crate::types::id::{TypeId, TypeParameterId};
use crate::types::rigid::LocalType;
use telos_common::selector::Selector;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct SelectorSubjectProvenance {
    pub surface: TypeId,
    pub site_param: Option<TypeParameterId>,
    pub arm_param: Option<TypeParameterId>,
    pub invocation_binding: Option<BindingId>,
    pub exclude_reserved_root: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct ArmArgumentsProvenance {
    pub arm_param: TypeParameterId,
    pub surface: TypeId,
    pub selector: Selector,
    pub candidate_arms: Box<[ResolvedInterceptArm]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct CoverageSubject {
    pub canonical: TypeId,
    pub local: LocalType,
    pub selector_provenance: Option<SelectorSubjectProvenance>,
    pub arm_arguments_provenance: Option<ArmArgumentsProvenance>,
}

impl CoverageSubject {
    pub(crate) fn canonical(canonical: TypeId) -> Self {
        Self {
            canonical,
            local: LocalType::Canonical(canonical),
            selector_provenance: None,
            arm_arguments_provenance: None,
        }
    }

    pub(crate) fn from_parts(canonical: TypeId, local: LocalType) -> Self {
        Self {
            canonical,
            local,
            selector_provenance: None,
            arm_arguments_provenance: None,
        }
    }

    pub(crate) fn with_selector_provenance(mut self, provenance: SelectorSubjectProvenance) -> Self {
        self.selector_provenance = Some(provenance);
        self
    }

    pub(crate) fn with_arm_arguments_provenance(mut self, provenance: ArmArgumentsProvenance) -> Self {
        self.arm_arguments_provenance = Some(provenance);
        self
    }

    #[allow(dead_code)]
    pub(crate) fn canonical_type(&self) -> TypeId {
        self.canonical
    }

    #[allow(dead_code)]
    pub(crate) fn local_type(&self) -> &LocalType {
        &self.local
    }

    #[allow(dead_code)]
    pub(crate) fn contains_local_rigids(&self) -> bool {
        !self.local.free_rigids().is_empty()
    }
}
