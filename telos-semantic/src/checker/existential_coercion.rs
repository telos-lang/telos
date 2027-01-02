//! Checked records of values converted into `any Tr`.
//!
//! The assignability relation decides *whether* a value may flow into an
//! existential type; it keeps no durable fact about *where* it happened. Runtime
//! needs that fact, because a pack must carry the conformance evidence of the
//! concrete type and an upcast must re-key the evidence it already carries. One
//! [`ExistentialCoercionAnalysis`] is published per source range at which the
//! checker proved such a conversion. Core lowering attaches by that range and
//! never rediscovers the conversion from types.
//!
//! The record names the types on both sides; the evidence itself is the exact
//! conformance proposition `subject |= trait`, which the body also records as a
//! `GenericConformance` dependency so the product refreshes when the conformance
//! changes. No runtime representation is chosen here.

use super::context::CheckingContext;
use crate::checker::analysis_map::AnalysisMap;
use crate::generic_evidence::{GenericConformanceKey, GenericConformanceProof};
use crate::traits::TraitRef;
use crate::types::id::TypeId;
use crate::types::outcome::RelationOutcome;
use crate::types::parameter::TypeTerm;
use crate::types::store::TypeData;
use telos_common::range::SourceRange;

/// Which conversion into an existential the checker proved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ExistentialCoercionKind {
    /// A value of a concrete type is packed into `any Tr`. The subject type
    /// conforms to `Tr`; the pack needs that conformance's evidence.
    Pack,
    /// A value of `any Child` is widened to `any Parent`, where `Parent` is an
    /// instantiated supertrait of `Child`.
    Upcast,
    /// A `Dynamic` value crosses into `any Tr`. Nothing static supports the
    /// conformance, so the runtime must prove it for the actual receiver and
    /// select that receiver's witness, or reject the value.
    Checked,
}

/// Checked conversion of one value into an existential type.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExistentialCoercionAnalysis {
    /// Source span of the converted value; core lowering attaches by this range.
    pub source_range: SourceRange,
    /// Static type of the value before conversion. A checked conversion has no
    /// static subject and records `Any`, which carries no conformance claim.
    pub subject_type: TypeId,
    /// The `any Tr` type the value is converted into.
    pub target_type: TypeId,
    /// Which conversion was proven.
    pub kind: ExistentialCoercionKind,
}

/// Per-callable index of checked existential conversions, keyed by value range.
pub type ExistentialCoercionIndex = AnalysisMap<SourceRange, ExistentialCoercionAnalysis>;

impl CheckingContext<'_> {
    /// Checks whether `actual` packs into an existential `expected` using the
    /// callable's contextual/lexical generic evidence.
    ///
    /// The context-free relation layer has no access to lexical bounds (such as
    /// `where T |= Tr`), so an open parameter relation is softened to Blocked.
    /// This method re-evaluates the conformance using the checker's effective
    /// generic evidence.
    pub(crate) fn check_lexical_existential_pack(&mut self, actual: TypeId, expected: TypeId) -> Option<RelationOutcome> {
        if actual == expected {
            return None;
        }
        let TypeData::Existential { trait_ref, associated } = self.store.get(expected).clone() else {
            return None;
        };
        if matches!(self.store.get(actual), TypeData::Existential { .. } | TypeData::Never) {
            return None;
        }
        let view = self.conformance_semantics?;
        let surface = view.trait_surfaces.get(&trait_ref.declaration)?;
        if !crate::traits::existential_dispatchability(surface, self.store, &associated).is_empty() {
            return None;
        }
        let subjects = match self.store.get(actual) {
            TypeData::Union(members) => members.to_vec(),
            _ => vec![actual],
        };
        for subject in subjects {
            let key = GenericConformanceKey::new(TypeTerm::Canonical(subject), trait_ref.clone());
            let mut proof = self.prove_existential_pack_conformance(&key);
            if matches!(proof, GenericConformanceProof::Missing)
                && let TypeData::ExactCase { enum_type, .. } = *self.store.get(subject)
            {
                let widened_key = GenericConformanceKey::new(TypeTerm::Canonical(enum_type), trait_ref.clone());
                proof = self.prove_existential_pack_conformance(&widened_key);
            }
            if let Some(terminal) = proof_terminal(&proof) {
                return Some(terminal);
            }
            if !proof.is_proven() {
                return None;
            }
        }
        Some(RelationOutcome::proven(()))
    }

    /// Records the conversion proven by a successful assignability check of
    /// `actual` against `expected`, when `expected` is an existential and
    /// `actual` is not already that exact type.
    ///
    /// The pack path re-proves `actual |= trait` through the same authority the
    /// relation used, so the body records the conformance dependency; the
    /// relation itself records none.
    pub(crate) fn record_existential_coercion(&mut self, actual: TypeId, expected: TypeId, range: SourceRange) {
        if actual == expected {
            return;
        }
        let TypeData::Existential { trait_ref, .. } = self.store.get(expected).clone() else {
            return;
        };
        let kind = match self.store.get(actual) {
            // A checked opening already supplies evidence for every supertrait.
            // Replacing it would leave the value without any witness.
            TypeData::Existential { .. }
                if self
                    .existential_coercions
                    .get(&range)
                    .is_some_and(|coercion| coercion.kind == ExistentialCoercionKind::Checked) =>
            {
                return;
            }
            TypeData::Existential { .. } => ExistentialCoercionKind::Upcast,
            TypeData::Never => return,
            _ => ExistentialCoercionKind::Pack,
        };
        let mut recorded_subject = actual;
        if kind == ExistentialCoercionKind::Pack {
            // A union is packed member by member, so each member's conformance
            // is its own dependency. An exact enum case packing into a trait
            // implemented on its sum root (including `Self`-returning traits
            // whose `Self` is erased by `any Tr`) widens to the enclosing sum
            // when the case itself does not directly conform.
            let is_union = matches!(self.store.get(actual), TypeData::Union(_));
            let subjects = match self.store.get(actual) {
                TypeData::Union(members) => members.to_vec(),
                _ => vec![actual],
            };
            let mut rewritten_union = Vec::with_capacity(subjects.len());
            let mut any_widened = false;
            for subject in subjects {
                let mut key = GenericConformanceKey::new(TypeTerm::Canonical(subject), trait_ref.clone());
                let mut proof = self.prove_existential_pack_conformance(&key);
                let mut effective_subject = subject;
                if matches!(proof, GenericConformanceProof::Missing)
                    && let TypeData::ExactCase { enum_type, .. } = *self.store.get(subject)
                {
                    self.record_exact_conformance_query_dependency(&key, &proof);
                    key = GenericConformanceKey::new(TypeTerm::Canonical(enum_type), trait_ref.clone());
                    proof = self.prove_existential_pack_conformance(&key);
                    if proof.is_proven() {
                        effective_subject = enum_type;
                        any_widened = true;
                    }
                }
                if let Some(terminal) = proof_terminal(&proof) {
                    self.record_relation_terminal(&terminal);
                    return;
                }
                self.record_exact_conformance_query_dependency(&key, &proof);
                rewritten_union.push(effective_subject);
            }
            if any_widened {
                recorded_subject = if is_union {
                    self.store.union(&rewritten_union)
                } else {
                    rewritten_union[0]
                };
            }
        }
        let _ = self.existential_coercions.insert_source(
            range,
            ExistentialCoercionAnalysis {
                source_range: range,
                subject_type: recorded_subject,
                target_type: expected,
                kind,
            },
        );
    }

    /// Opens a `Dynamic` value at `any trait_ref`, recording the runtime
    /// obligation at `range`. Returns the existential type, or `None` when the
    /// trait has no published dispatchable surface.
    ///
    /// The value's own knowledge stays `Dynamic`. Only the consumer that asked
    /// for the conversion may rely on the returned type, because the check runs
    /// exactly where the record is attached.
    pub(crate) fn record_checked_existential_opening(&mut self, trait_ref: TraitRef, range: SourceRange) -> Option<TypeId> {
        let target_type = self.store.existential(trait_ref, []);
        self.checked_existential_trait(target_type)?;
        let subject_type = self.store.any();
        let _ = self.existential_coercions.insert_source(
            range,
            ExistentialCoercionAnalysis {
                source_range: range,
                subject_type,
                target_type,
                kind: ExistentialCoercionKind::Checked,
            },
        );
        Some(target_type)
    }

    /// The trait of `ty` when a runtime check can open a value at it: an
    /// unapplied `any Tr` without associated bindings whose surface dispatches.
    /// Portable openings name only the trait declaration, so no other
    /// existential could be checked faithfully after loading.
    pub(crate) fn checked_existential_trait(&self, ty: TypeId) -> Option<TraitRef> {
        let TypeData::Existential { trait_ref, associated } = self.store.get(ty) else {
            return None;
        };
        if !trait_ref.arguments.is_empty() || !associated.is_empty() {
            return None;
        }
        let surface = self.conformance_semantics?.trait_surfaces.get(&trait_ref.declaration)?;
        crate::traits::existential_dispatchability(surface, self.store, &[])
            .is_empty()
            .then(|| trait_ref.clone())
    }

    /// Opens a binding read whose `any Tr` type came from a type test.
    ///
    /// The test decided membership but left the stored value unpacked, so each
    /// read must supply the witness its type promises. A value that is already
    /// packed keeps its own witness, which makes a redundant opening harmless.
    pub(crate) fn open_narrowed_existential_read(
        &mut self,
        binding: crate::identity::BindingId,
        knowledge: &crate::types::evidence::TypeKnowledge,
        range: SourceRange,
    ) {
        let crate::types::evidence::TypeKnowledge::Known(evidence) = knowledge else { return };
        let target = evidence.ty();
        let narrowed = evidence.origin() == crate::types::evidence::EvidenceOrigin::Flow
            || self
                .flow
                .facts
                .contains(&crate::checker::flow::FlowPredicate::IsInstance { binding, target });
        if narrowed && let Some(trait_ref) = self.checked_existential_trait(target) {
            self.record_checked_existential_opening(trait_ref, range);
        }
    }

    /// Records the conversion when `relation` proved `actual` assignable to
    /// `expected`. For the binding and assignment paths, which decide the
    /// relation themselves rather than through `apply_assignability`.
    pub(crate) fn record_proven_existential_coercion(
        &mut self,
        relation: &crate::types::outcome::RelationOutcome<()>,
        actual: &crate::types::evidence::TypeKnowledge,
        expected: TypeId,
        range: SourceRange,
    ) {
        if let (true, Some(actual)) = (relation.is_proven(), actual.ty()) {
            self.record_existential_coercion(actual, expected, range);
        }
    }

    /// Observe a concrete target's conformance without introducing a
    /// conversion at the type expression. A rejected target must also
    /// be reconsidered when its witness is added by a later edit.
    pub(super) fn observe_handler_conformance(&mut self, subject: TypeId, trait_ref: TraitRef) -> Option<bool> {
        let key = GenericConformanceKey::new(TypeTerm::Canonical(subject), trait_ref);
        let proof = self.prove_existential_pack_conformance(&key);
        if let Some(terminal) = proof_terminal(&proof) {
            self.record_relation_terminal(&terminal);
            return None;
        }
        self.record_exact_conformance_query_dependency(&key, &proof);
        Some(proof.is_proven())
    }

    fn prove_existential_pack_conformance(&mut self, key: &GenericConformanceKey) -> GenericConformanceProof {
        let Some(view) = self.conformance_semantics else {
            return GenericConformanceProof::InternalFailure("conformance semantics are unavailable for an existential pack".into());
        };
        let evidence = self.effective_generic_evidence().into_owned();
        let mut proof_context = crate::generic_evidence::ConformanceProofContext::new(
            Some(&evidence),
            Some(view.conformance_index),
            Some(view.witness_plans),
            Some(view.trait_surfaces),
            Some(self.declarations),
            Some(self.hierarchy.inner()),
            Some(&mut *self.store),
        )
        .with_derived_rules(Some(view.derived_conformance_rules));
        self.control.relation(|budget, cancellation| {
            proof_context.budget = *budget;
            proof_context.cancellation = cancellation.clone();
            let proof = crate::generic_evidence::prove_conformance_with_context(key, &mut proof_context);
            *budget = proof_context.budget;
            proof
        })
    }
}

fn proof_terminal(proof: &GenericConformanceProof) -> Option<RelationOutcome> {
    match proof {
        GenericConformanceProof::Cancelled => Some(RelationOutcome::Cancelled),
        GenericConformanceProof::BudgetExceeded(report) => Some(RelationOutcome::BudgetExceeded(report.clone())),
        GenericConformanceProof::InternalFailure(message) => Some(RelationOutcome::InternalFailure(message.to_string())),
        _ => None,
    }
}
