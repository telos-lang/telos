//! Hierarchy edge query product.

use crate::diagnostic::SemanticDiagnostic;
use crate::identity::DeclarationId;
use crate::types::relation::ClassInheritancePolicy;

/// Stored product for a class hierarchy edge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HierarchyEdgeProduct {
    pub class_decl: DeclarationId,
    pub super_decl: Option<DeclarationId>,
    /// Whether this declaration is permitted to appear as a superclass.
    pub is_base: bool,
    /// Whether direct subclasses must belong to the declaring module.
    pub is_sealed: bool,
    pub diagnostics: Vec<SemanticDiagnostic>,
}

impl HierarchyEdgeProduct {
    pub fn new(class_decl: DeclarationId, super_decl: Option<DeclarationId>) -> Self {
        Self {
            class_decl,
            super_decl,
            is_base: false,
            is_sealed: false,
            diagnostics: Vec::new(),
        }
    }

    pub fn new_with_policy(class_decl: DeclarationId, super_decl: Option<DeclarationId>, policy: ClassInheritancePolicy) -> Self {
        Self {
            class_decl,
            super_decl,
            is_base: policy.is_base,
            is_sealed: policy.is_sealed,
            diagnostics: Vec::new(),
        }
    }

    pub fn new_rejected(class_decl: DeclarationId, diagnostic: SemanticDiagnostic) -> Self {
        Self {
            class_decl,
            super_decl: None,
            is_base: false,
            is_sealed: false,
            diagnostics: vec![diagnostic],
        }
    }

    pub fn new_rejected_with_policy(
        class_decl: DeclarationId,
        diagnostic: SemanticDiagnostic,
        policy: ClassInheritancePolicy,
    ) -> Self {
        Self {
            class_decl,
            super_decl: None,
            is_base: policy.is_base,
            is_sealed: policy.is_sealed,
            diagnostics: vec![diagnostic],
        }
    }

    pub fn inheritance_policy(&self) -> ClassInheritancePolicy {
        ClassInheritancePolicy {
            is_base: self.is_base,
            is_sealed: self.is_sealed,
        }
    }
}
