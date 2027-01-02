//! Protocol-neutral tooling products for pattern completion, missing-case plans, and match generation (Part 06).

use crate::enum_semantics::{EnumInfo, VariantInfo, VariantShape};
use crate::identity::{VariantFamilyId, VariantId};
use crate::match_semantics::{CoverageWitness, PatternSpaceSummary};
use crate::surface::MemberVisibility;
use crate::types::evidence::TypeKnowledge;
use std::collections::BTreeSet;
use telos_common::selector::Selector;

/// Candidate item for pattern position completion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternCompletionCandidate {
    pub variant: VariantId,
    pub selector: Selector,
    pub family: Option<VariantFamilyId>,
    pub shape: VariantShape,
    pub label: Box<str>,
    pub insert_text: Box<str>,
    pub is_exact: bool,
    pub covers_residual: bool,
}

/// Protocol-neutral completion context for pattern positions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternCompletionContext {
    pub expected: TypeKnowledge,
    pub residual: PatternSpaceSummary,
    pub candidates: Box<[PatternCompletionCandidate]>,
    pub wildcard_recommended: bool,
}

/// One planned missing arm for "Add Missing Cases".
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MissingCaseArmPlan {
    pub pattern_syntax: Box<str>,
    pub variant: Option<VariantId>,
}

/// Protocol-neutral edit plan for "Add Missing Cases".
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MissingCaseEditPlan {
    pub missing_arms: Box<[MissingCaseArmPlan]>,
}

/// Public-safe pattern spelling. A tooling caller without explicit viewer
/// authority may not recover private declaration or payload metadata.
fn format_variant_pattern(variant: &VariantInfo) -> Option<(Selector, String)> {
    if variant.visibility.name != MemberVisibility::Public {
        return None;
    }
    let selector = variant.projected_selector().ok()?;
    let telos_common::selector::SelectorBase::Named(base_name) = &selector.base else {
        return None;
    };
    if variant.is_singleton() {
        return Some((selector.clone(), base_name.clone()));
    }
    if variant.visibility.payload != MemberVisibility::Public {
        return None;
    }
    let params: Vec<String> = variant
        .projected_fields()
        .map(|(_, field)| match &field.external_label {
            Some(label) => format!("{label}: {}", field.local_name),
            None => field.local_name.to_string(),
        })
        .collect();
    let syntax = format!("{base_name}({})", params.join(", "));
    Some((selector, syntax))
}

impl MissingCaseEditPlan {
    /// Builds a viewer-filtered missing-case edit plan using the centralized
    /// [`crate::tooling::witness_format`] formatter for all witness shapes.
    pub fn from_witnesses_with_tables(
        witnesses: &[CoverageWitness],
        viewer: Option<&crate::identity::ModuleId>,
        store: &crate::types::store::TypeStore,
        enum_table: Option<&crate::enum_semantics::EnumSemanticTable>,
        data_table: Option<&crate::data_semantics::DataSemanticTable>,
    ) -> Self {
        let formatted = crate::tooling::witness_format::format_coverage_witnesses(witnesses, viewer, store, enum_table, data_table);
        let missing_arms = formatted
            .into_iter()
            .map(|pattern_syntax| MissingCaseArmPlan {
                pattern_syntax: pattern_syntax.into_boxed_str(),
                variant: None,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self { missing_arms }
    }

    pub fn from_witnesses(witnesses: &[CoverageWitness], variants: &[&VariantInfo]) -> Self {
        let mut arms = Vec::new();
        let mut seen = BTreeSet::new();
        let mut fallback = false;
        for witness in witnesses {
            match witness {
                CoverageWitness::Char(value) => {
                    arms.push(MissingCaseArmPlan {
                        pattern_syntax: crate::tooling::witness_format::format_char_literal(*value).into_boxed_str(),
                        variant: None,
                    });
                }
                CoverageWitness::Variant { variant, .. } => {
                    let Some((selector, syntax)) = variants.iter().find(|v| v.id == *variant).and_then(|v| format_variant_pattern(v)) else {
                        // A raw canonical selector can reveal hidden labels and
                        // arity. Without safe metadata suggest only a wildcard.
                        fallback = true;
                        continue;
                    };
                    if seen.insert((variant.owner.clone(), selector.clone())) {
                        // Never publish an exact selector containing hidden
                        // constructor coordinates in a presentation product.
                        let observable_id = (selector == variant.selector).then(|| variant.clone());
                        arms.push(MissingCaseArmPlan {
                            pattern_syntax: syntax.into_boxed_str(),
                            variant: observable_id,
                        });
                    }
                }
                CoverageWitness::Wildcard
                | CoverageWitness::Opaque(_)
                | CoverageWitness::Bool(_)
                | CoverageWitness::CharRange { .. }
                | CoverageWitness::Int(_)
                | CoverageWitness::IntRange { .. }
                | CoverageWitness::Selector(_)
                | CoverageWitness::SelectorPattern(_)
                | CoverageWitness::Product { .. }
                | CoverageWitness::Tuple { .. }
                | CoverageWitness::Record { .. }
                | CoverageWitness::Sequence { .. }
                | CoverageWitness::MapEmpty
                | CoverageWitness::MapNonEmpty
                | CoverageWitness::TypeTest { .. } => {
                    fallback = true;
                }
            }
        }
        if fallback {
            arms.push(MissingCaseArmPlan {
                pattern_syntax: "_".into(),
                variant: None,
            });
        }
        Self {
            missing_arms: arms.into_boxed_slice(),
        }
    }
}

/// One planned arm for "Generate Match".
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedMatchArmPlan {
    pub pattern_syntax: Box<str>,
    pub body_template: Box<str>,
}

/// Protocol-neutral plan for "Generate Match".
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedMatchPlan {
    pub expression_syntax: Box<str>,
    pub arms: Box<[GeneratedMatchArmPlan]>,
}

impl GeneratedMatchPlan {
    /// Generates a match skeleton for all variants in an enum.
    pub fn from_enum_info(_enum_info: &EnumInfo, variants: &[&VariantInfo], expr_syntax: &str) -> Self {
        let mut arms = Vec::new();
        let mut seen = BTreeSet::new();
        let mut fallback = false;
        for variant in variants {
            let Some((selector, syntax)) = format_variant_pattern(variant) else {
                fallback = true;
                continue;
            };
            if seen.insert(selector) {
                arms.push(GeneratedMatchArmPlan {
                    pattern_syntax: syntax.into_boxed_str(),
                    body_template: "".into(),
                });
            }
        }
        if fallback {
            arms.push(GeneratedMatchArmPlan {
                pattern_syntax: "_".into(),
                body_template: "".into(),
            });
        }
        Self {
            expression_syntax: expr_syntax.into(),
            arms: arms.into_boxed_slice(),
        }
    }
}
