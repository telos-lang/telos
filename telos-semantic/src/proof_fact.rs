//! Canonical proof goals used by checker flow and static evaluation.

use crate::generic_evidence::GenericConformanceKey;
use crate::identity::ExpressionId;
use crate::types::id::TypeId;
use crate::types::parameter::TypeParameterOwner;
use std::collections::{BTreeMap, BTreeSet};

/// Canonical identifier for an interned proof justification.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ProofJustificationId(pub u32);

/// Authority or derivation justifying a proof proposition.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ProofJustification {
    /// Established by evaluating a compiler-owned proof predicate expression.
    Predicate(ExpressionId),
    /// Established by an enclosing generic declaration or where-clause contract.
    Lexical { owner: TypeParameterOwner, ordinal: u32 },
    /// Conjunction: all subordinate justifications must hold.
    All(Box<[ProofJustificationId]>),
    /// Disjunction: at least one branch justification holds across joined paths.
    Any(Box<[ProofJustificationId]>),
}

/// Append-only arena for interned, canonical proof justifications.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProofJustificationArena {
    justifications: Vec<ProofJustification>,
    index: BTreeMap<ProofJustification, ProofJustificationId>,
}

impl ProofJustificationArena {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, justification: ProofJustification) -> ProofJustificationId {
        if let Some(&id) = self.index.get(&justification) {
            return id;
        }
        let id = ProofJustificationId(self.justifications.len() as u32);
        self.justifications.push(justification.clone());
        self.index.insert(justification, id);
        id
    }

    pub fn get(&self, id: ProofJustificationId) -> Option<&ProofJustification> {
        self.justifications.get(id.0 as usize)
    }

    pub fn import_from(&mut self, other: &Self, id: ProofJustificationId) -> ProofJustificationId {
        match other.get(id) {
            Some(ProofJustification::Predicate(expr)) => self.intern(ProofJustification::Predicate(*expr)),
            Some(ProofJustification::Lexical { owner, ordinal }) => self.intern(ProofJustification::Lexical {
                owner: owner.clone(),
                ordinal: *ordinal,
            }),
            Some(ProofJustification::All(children)) => {
                let remapped = children.iter().map(|child| self.import_from(other, *child)).collect::<Vec<_>>();
                self.intern(ProofJustification::All(remapped.into_boxed_slice()))
            }
            Some(ProofJustification::Any(children)) => {
                let remapped = children.iter().map(|child| self.import_from(other, *child)).collect::<Vec<_>>();
                self.intern(ProofJustification::Any(remapped.into_boxed_slice()))
            }
            None => id,
        }
    }

    pub fn collect_expressions(&self, id: ProofJustificationId, out: &mut BTreeSet<ExpressionId>) {
        if let Some(justification) = self.get(id) {
            match justification {
                ProofJustification::Predicate(expr) => {
                    out.insert(*expr);
                }
                ProofJustification::Lexical { .. } => {}
                ProofJustification::All(children) | ProofJustification::Any(children) => {
                    for child in children.iter() {
                        self.collect_expressions(*child, out);
                    }
                }
            }
        }
    }
}

/// The set of proof propositions consumed by a semantic operation.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ProofDependencySet {
    pub facts: BTreeSet<ProofFact>,
}

impl ProofDependencySet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    pub fn insert(&mut self, fact: ProofFact) {
        self.facts.insert(fact);
    }

    pub fn extend(&mut self, other: &Self) {
        self.facts.extend(other.facts.iter().cloned());
    }

    pub fn is_subset_of(&self, authority: &BTreeSet<ProofFact>) -> bool {
        self.facts.is_subset(authority)
    }

    pub fn unfulfilled_by(&self, authority: &BTreeSet<ProofFact>) -> BTreeSet<ProofFact> {
        self.facts.difference(authority).cloned().collect()
    }
}

/// A canonical proposition that can be established by a proof predicate.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ProofFact {
    /// The subject has the conformance represented by `key`.
    Conforms { key: GenericConformanceKey },
    /// The two types are equivalent; construct this using [`ProofFact::equal`].
    Equal { left: TypeId, right: TypeId },
    /// `lower` is a subtype of `upper`.
    Subtype { lower: TypeId, upper: TypeId },
}

impl ProofFact {
    /// Constructs a canonical equality fact with its operands in stable order.
    pub fn equal(left: TypeId, right: TypeId) -> Self {
        if left <= right {
            Self::Equal { left, right }
        } else {
            Self::Equal { left: right, right: left }
        }
    }
}

/// Positive evidence and negative reachability facts known at a flow point.
///
/// Origins are retained per fact so a positive assumption can later be
/// published with its `ProofCondition` source expression. Negative origins
/// are retained for diagnostics, but negative facts must never be converted
/// into evidence.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProofFactSet {
    /// Goals that may be used as branch-local evidence.
    pub positive: BTreeSet<ProofFact>,
    /// Refuted goals, usable only for reachability and diagnostics.
    pub negative: BTreeSet<ProofFact>,
    /// Predicate expression that introduced each positive goal.
    pub positive_origins: BTreeMap<ProofFact, ExpressionId>,
    /// Predicate expression that introduced each negative goal.
    pub negative_origins: BTreeMap<ProofFact, ExpressionId>,
    /// Goals known true on this path that must never serve as evidence.
    ///
    /// The false side of `or` produces these facts: they prune contradictory
    /// paths but no proof consumer, evidence layout, or lowering may read them.
    pub prune_only: BTreeSet<ProofFact>,
    /// Predicate expression that introduced each prune-only goal.
    pub prune_only_origins: BTreeMap<ProofFact, ExpressionId>,
    /// Arena storing canonical justifications for facts in this set.
    pub arena: ProofJustificationArena,
    /// Canonical justification for each positive fact.
    pub positive_justifications: BTreeMap<ProofFact, ProofJustificationId>,
}

impl ProofFactSet {
    /// Creates an empty proof-fact set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds positive evidence and records its originating predicate expression.
    pub fn insert_positive(&mut self, fact: ProofFact, expression: ExpressionId) {
        self.positive.insert(fact.clone());
        self.positive_origins
            .entry(fact.clone())
            .and_modify(|origin| *origin = (*origin).min(expression))
            .or_insert(expression);
        let jid = self.arena.intern(ProofJustification::Predicate(expression));
        self.positive_justifications.insert(fact, jid);
    }

    /// Adds a negative reachability fact and records its predicate expression.
    pub fn insert_negative(&mut self, fact: ProofFact, expression: ExpressionId) {
        self.negative.insert(fact.clone());
        self.negative_origins
            .entry(fact)
            .and_modify(|origin| *origin = (*origin).min(expression))
            .or_insert(expression);
    }

    /// Adds a prune-only fact unless the same goal is already evidence.
    pub fn insert_prune_only(&mut self, fact: ProofFact, expression: ExpressionId) {
        if self.positive.contains(&fact) {
            return;
        }
        self.prune_only.insert(fact.clone());
        self.prune_only_origins
            .entry(fact)
            .and_modify(|origin| *origin = (*origin).min(expression))
            .or_insert(expression);
    }

    /// Moves every positive fact absent from `baseline` into the prune-only lane.
    pub fn demote_positive_not_in(&mut self, baseline: &Self) {
        let demoted = self.positive.difference(&baseline.positive).cloned().collect::<Vec<_>>();
        for fact in demoted {
            self.positive.remove(&fact);
            self.positive_justifications.remove(&fact);
            let origin = self.positive_origins.remove(&fact);
            match origin {
                Some(origin) => self.insert_prune_only(fact, origin),
                None => {
                    self.prune_only.insert(fact);
                }
            }
        }
    }

    /// Returns the set with all positive facts demoted to prune-only facts.
    pub fn into_prune_only(mut self) -> Self {
        self.demote_positive_not_in(&Self::default());
        self
    }

    /// Unions facts from another path refinement, preserving deterministic origins.
    pub fn extend(&mut self, other: &Self) {
        for fact in &other.positive {
            if let Some(other_jid) = other.positive_justifications.get(fact) {
                let imported_jid = self.arena.import_from(&other.arena, *other_jid);
                self.positive_justifications.insert(fact.clone(), imported_jid);
            }
            if let Some(origin) = other.positive_origins.get(fact) {
                self.positive.insert(fact.clone());
                self.positive_origins
                    .entry(fact.clone())
                    .and_modify(|existing| *existing = (*existing).min(*origin))
                    .or_insert(*origin);
            } else {
                self.positive.insert(fact.clone());
            }
        }
        for fact in &other.negative {
            if let Some(origin) = other.negative_origins.get(fact) {
                self.insert_negative(fact.clone(), *origin);
            } else {
                self.negative.insert(fact.clone());
            }
        }
        for fact in &other.prune_only {
            match other.prune_only_origins.get(fact) {
                Some(origin) => self.insert_prune_only(fact.clone(), *origin),
                None if !self.positive.contains(fact) => {
                    self.prune_only.insert(fact.clone());
                }
                None => {}
            }
        }
        for fact in &self.positive {
            self.prune_only.remove(fact);
            self.prune_only_origins.remove(fact);
        }
    }

    /// Intersects the facts true on both paths, retaining a stable source origin.
    pub fn join(&self, other: &Self) -> Self {
        let positive = self.positive.intersection(&other.positive).cloned().collect::<BTreeSet<_>>();
        let negative = self.negative.intersection(&other.negative).cloned().collect::<BTreeSet<_>>();
        let positive_origins = shared_origins(&positive, &self.positive_origins, &other.positive_origins);
        let negative_origins = shared_origins(&negative, &self.negative_origins, &other.negative_origins);
        // A goal true on both paths but evidence on at most one stays prune-only.
        let left_true = self.positive.union(&self.prune_only).cloned().collect::<BTreeSet<_>>();
        let right_true = other.positive.union(&other.prune_only).cloned().collect::<BTreeSet<_>>();
        let prune_only = left_true
            .intersection(&right_true)
            .filter(|fact| !positive.contains(*fact))
            .cloned()
            .collect::<BTreeSet<_>>();
        let left_origins = merged_origins(&self.positive_origins, &self.prune_only_origins);
        let right_origins = merged_origins(&other.positive_origins, &other.prune_only_origins);
        let prune_only_origins = shared_origins(&prune_only, &left_origins, &right_origins);

        let mut arena = ProofJustificationArena::new();
        let mut positive_justifications = BTreeMap::new();
        for fact in &positive {
            let left_jid = self.positive_justifications.get(fact).map(|id| arena.import_from(&self.arena, *id));
            let right_jid = other.positive_justifications.get(fact).map(|id| arena.import_from(&other.arena, *id));
            let joined_jid = match (left_jid, right_jid) {
                (Some(left), Some(right)) if left == right => left,
                (Some(left), Some(right)) => {
                    let mut choices = vec![left, right];
                    choices.sort();
                    choices.dedup();
                    arena.intern(ProofJustification::Any(choices.into_boxed_slice()))
                }
                (Some(id), None) | (None, Some(id)) => id,
                (None, None) => continue,
            };
            positive_justifications.insert(fact.clone(), joined_jid);
        }

        Self {
            positive,
            negative,
            positive_origins,
            negative_origins,
            prune_only,
            prune_only_origins,
            arena,
            positive_justifications,
        }
    }

    /// Returns whether a goal appears in both polarities.
    ///
    /// Semantic contradictions between distinct goals require the canonical
    /// prover and are intentionally not inferred by this structural check.
    pub fn is_contradictory(&self) -> bool {
        self.positive.iter().chain(&self.prune_only).any(|fact| self.negative.contains(fact))
    }
}

fn merged_origins(left: &BTreeMap<ProofFact, ExpressionId>, right: &BTreeMap<ProofFact, ExpressionId>) -> BTreeMap<ProofFact, ExpressionId> {
    let mut merged = left.clone();
    for (fact, origin) in right {
        merged
            .entry(fact.clone())
            .and_modify(|existing| *existing = (*existing).min(*origin))
            .or_insert(*origin);
    }
    merged
}

fn shared_origins(
    facts: &BTreeSet<ProofFact>,
    left: &BTreeMap<ProofFact, ExpressionId>,
    right: &BTreeMap<ProofFact, ExpressionId>,
) -> BTreeMap<ProofFact, ExpressionId> {
    facts
        .iter()
        .filter_map(|fact| {
            let origin = match (left.get(fact), right.get(fact)) {
                (Some(left), Some(right)) => (*left).min(*right),
                (Some(origin), None) | (None, Some(origin)) => *origin,
                (None, None) => return None,
            };
            Some((fact.clone(), origin))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{BodyId, LocalExpressionId};

    fn expression(local: u32) -> ExpressionId {
        ExpressionId::new(BodyId(7), LocalExpressionId(local))
    }

    #[test]
    fn equality_facts_have_canonical_operand_order() {
        let forward = ProofFact::equal(TypeId(2), TypeId(9));
        let reverse = ProofFact::equal(TypeId(9), TypeId(2));
        assert_eq!(forward, reverse);
        assert_eq!(
            forward,
            ProofFact::Equal {
                left: TypeId(2),
                right: TypeId(9)
            }
        );
    }

    #[test]
    fn join_intersects_polarities_and_preserves_stable_origins() {
        let shared = ProofFact::equal(TypeId(1), TypeId(2));
        let left_only = ProofFact::equal(TypeId(3), TypeId(4));
        let shared_negative = ProofFact::Subtype {
            lower: TypeId(5),
            upper: TypeId(6),
        };
        let right_only_negative = ProofFact::Subtype {
            lower: TypeId(7),
            upper: TypeId(8),
        };

        let mut left = ProofFactSet::new();
        left.insert_positive(shared.clone(), expression(8));
        left.insert_positive(left_only, expression(1));
        left.insert_negative(shared_negative.clone(), expression(9));

        let mut right = ProofFactSet::new();
        right.insert_positive(shared.clone(), expression(3));
        right.insert_negative(shared_negative.clone(), expression(2));
        right.insert_negative(right_only_negative, expression(4));

        let joined = left.join(&right);
        assert_eq!(joined.positive, [shared.clone()].into());
        assert_eq!(joined.negative, [shared_negative.clone()].into());
        assert_eq!(joined.positive_origins.get(&shared), Some(&expression(3)));
        assert_eq!(joined.negative_origins.get(&shared_negative), Some(&expression(2)));
    }

    #[test]
    fn extending_facts_keeps_the_earliest_origin_and_detects_polarity_conflicts() {
        let fact = ProofFact::Subtype {
            lower: TypeId(10),
            upper: TypeId(11),
        };
        let mut facts = ProofFactSet::new();
        facts.insert_positive(fact.clone(), expression(8));

        let mut incoming = ProofFactSet::new();
        incoming.insert_positive(fact.clone(), expression(3));
        facts.extend(&incoming);
        assert_eq!(facts.positive_origins.get(&fact), Some(&expression(3)));
        assert!(!facts.is_contradictory());

        facts.insert_negative(fact, expression(12));
        assert!(facts.is_contradictory());
    }

    #[test]
    fn prune_only_facts_never_join_into_evidence() {
        let fact = ProofFact::equal(TypeId(1), TypeId(2));
        let mut evidence = ProofFactSet::new();
        evidence.insert_positive(fact.clone(), expression(1));
        let pruned = evidence.clone().into_prune_only();
        assert!(pruned.positive.is_empty());
        assert_eq!(pruned.prune_only, [fact.clone()].into());

        let joined = evidence.join(&pruned);
        assert!(joined.positive.is_empty());
        assert_eq!(joined.prune_only, [fact.clone()].into());

        let mut contradiction = pruned;
        contradiction.insert_negative(fact, expression(2));
        assert!(contradiction.is_contradictory());
    }

    #[test]
    fn join_creates_canonical_any_justification_when_predecessor_origins_differ() {
        let shared = ProofFact::equal(TypeId(1), TypeId(2));
        let mut left = ProofFactSet::new();
        left.insert_positive(shared.clone(), expression(10));

        let mut right = ProofFactSet::new();
        right.insert_positive(shared.clone(), expression(20));

        let joined = left.join(&right);
        let jid = joined.positive_justifications.get(&shared).copied().expect("justification exists");
        let justification = joined.arena.get(jid).expect("justification in arena");
        match justification {
            ProofJustification::Any(children) => {
                assert_eq!(children.len(), 2);
                let mut exprs = BTreeSet::new();
                joined.arena.collect_expressions(jid, &mut exprs);
                assert_eq!(exprs, [expression(10), expression(20)].into());
            }
            other => panic!("expected Any justification, got {other:?}"),
        }
    }

    #[test]
    fn proof_dependency_set_tracks_subset_and_unfulfilled() {
        let f1 = ProofFact::equal(TypeId(1), TypeId(2));
        let f2 = ProofFact::equal(TypeId(3), TypeId(4));
        let mut deps = ProofDependencySet::new();
        deps.insert(f1.clone());
        deps.insert(f2.clone());

        let authority: BTreeSet<_> = [f1.clone()].into();
        assert!(!deps.is_subset_of(&authority));
        assert_eq!(deps.unfulfilled_by(&authority), [f2].into());

        let full_authority: BTreeSet<_> = [f1, ProofFact::equal(TypeId(3), TypeId(4))].into();
        assert!(deps.is_subset_of(&full_authority));
        assert!(deps.unfulfilled_by(&full_authority).is_empty());
    }
}
