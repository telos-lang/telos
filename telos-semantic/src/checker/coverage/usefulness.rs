//! Finite demand-driven pattern-matrix usefulness and exhaustiveness engine.

use crate::checker::context::CheckerControl;
use crate::declarations::DeclarationTypeTable;
use crate::enum_semantics::EnumSemanticTable;
use crate::match_semantics::{BranchProofEnvironment, CoverageWitness, ExhaustivenessResult, PatternSpaceSummary, PatternUsefulness};
use crate::types::evidence::UnknownReason;
use crate::types::outcome::{BlockReason, RelationFailure, RelationOutcome};
use crate::types::relation::{TypeHierarchy, check_subtype_bounded};
use crate::types::rigid::RigidArena;
use crate::types::store::{TypeData, TypeStore};
use std::collections::{BTreeSet, HashMap};

use super::domain::{ConstructorCase, ConstructorHead, DomainDecomposition, decompose_domain, decompose_variant_domain};
use super::inhabitation::{Inhabitation, check_inhabitation};
use super::pattern::{CoveragePattern, CoveragePatternArena, CoveragePatternId};
use super::subject::CoverageSubject;

pub(crate) const MAX_COVERAGE_WITNESSES: usize = 8;

#[derive(Clone, Debug)]
pub(crate) enum UsefulnessSearch {
    /// Column-aligned missing-value witness vector (`witnesses.len() == subjects.len()`).
    Useful(Vec<CoverageWitness>),
    NotUseful,
    Blocked(BlockReason),
}

/// Bounded structural work performed by one coverage query.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct CoverageMetrics {
    pub(crate) constructor_decompositions: usize,
    pub(crate) matrix_specializations: usize,
    pub(crate) proof_merges: usize,
    pub(crate) witness_states: usize,
    pub(crate) inhabitation_iterations: usize,
}

/// Demand-driven pattern matrix coverage engine.
#[derive(Clone)]
pub(crate) struct CoverageEngine {
    root: CoverageSubject,
    arena: CoveragePatternArena,
    prior_matrix: Vec<Vec<CoveragePatternId>>,
    blocked: Option<BlockReason>,
    inhabitation_cache: Option<Inhabitation>,
    domain_cache: HashMap<CoverageSubject, DomainDecomposition>,
    // Plain payload-free sums have no branch-local proof or payload space.
    // Keep an incremental residual instead of reopening the entire enum
    // after every arm.
    plain_enum: Option<PlainEnumResidual>,
    plain_enum_checked: bool,
    control: CheckerControl,
    metrics: CoverageMetrics,
}

pub(super) struct CoverageEvalCtx<'a> {
    declarations: &'a DeclarationTypeTable,
    pub(super) store: &'a mut TypeStore,
    hierarchy: &'a dyn TypeHierarchy,
    rigids: &'a mut RigidArena,
    enum_table: Option<&'a EnumSemanticTable>,
    data_table: Option<&'a crate::data_semantics::DataSemanticTable>,
    pub(super) arena: &'a mut CoveragePatternArena,
    pub(super) control: &'a CheckerControl,
    metrics: &'a mut CoverageMetrics,
    domain_cache: &'a mut HashMap<CoverageSubject, DomainDecomposition>,
}

impl CoverageEvalCtx<'_> {
    fn decompose_cached(&mut self, subject: &CoverageSubject) -> DomainDecomposition {
        if let Some(cached) = self.domain_cache.get(subject) {
            return cached.clone();
        }
        self.metrics.constructor_decompositions += 1;
        let result = decompose_domain(
            self.declarations,
            self.store,
            self.hierarchy,
            self.rigids,
            self.enum_table,
            self.data_table,
            subject,
            self.control,
        );
        if !matches!(
            result,
            DomainDecomposition::Blocked(BlockReason::BudgetExceeded(_) | BlockReason::UnknownType(UnknownReason::InferenceCancelled))
        ) {
            self.domain_cache.insert(subject.clone(), result.clone());
        }
        result
    }
}

#[derive(Clone)]
struct PlainEnumResidual {
    // Index preserves declaration order for deterministic witnesses.
    indices: std::collections::BTreeMap<crate::identity::VariantId, usize>,
    remaining: std::collections::BTreeMap<usize, (crate::identity::VariantId, crate::types::id::TypeId)>,
}

impl PlainEnumResidual {
    fn new(root: &CoverageSubject, store: &TypeStore, table: Option<&EnumSemanticTable>, control: &CheckerControl) -> Result<Option<Self>, BlockReason> {
        let TypeData::Nominal { declaration } = store.get(root.canonical) else {
            return Ok(None);
        };
        if !matches!(&root.local, crate::types::rigid::LocalType::Canonical(ty) if *ty == root.canonical) {
            return Ok(None);
        }
        let Some(table) = table else { return Ok(None) };
        let Some(info) = table.enums.get(declaration) else { return Ok(None) };
        if info.generic_signature.is_some() || info.static_data.is_some() || info.variants.is_empty() {
            return Ok(None);
        }
        let mut indices = std::collections::BTreeMap::new();
        let mut remaining = std::collections::BTreeMap::new();
        for (index, id) in info.variants.iter().enumerate() {
            charge_search_work(control)?;
            let Some(variant) = table.variants.get(id) else { return Ok(None) };
            if !variant.is_singleton() || !variant.fields.is_empty() || !variant.case_environment.is_empty() || variant.result_type_template != root.canonical {
                return Ok(None);
            }
            indices.insert(id.clone(), index);
            remaining.insert(index, (id.clone(), variant.exact_case_template));
        }
        Ok(Some(Self { indices, remaining }))
    }

    // None means the full matrix engine is required. A wildcard covers the
    // complete domain; all other accepted patterns are finite case sets.
    fn selection(
        &self,
        arena: &CoveragePatternArena,
        pattern: CoveragePatternId,
        control: &CheckerControl,
    ) -> Result<Option<(bool, BTreeSet<usize>)>, BlockReason> {
        let mut pending = vec![pattern];
        let mut selected = BTreeSet::new();
        let mut wildcard = false;
        while let Some(pattern) = pending.pop() {
            charge_search_work(control)?;
            match arena.get(pattern) {
                CoveragePattern::Wildcard => wildcard = true,
                CoveragePattern::Impossible => {}
                CoveragePattern::Variant { candidates, fields, .. } if fields.is_empty() => {
                    for candidate in candidates {
                        charge_search_work(control)?;
                        if let Some(index) = self.indices.get(candidate) {
                            selected.insert(*index);
                        } else {
                            return Ok(None);
                        }
                    }
                }
                CoveragePattern::Bool(value) => {
                    let target = if *value { "True" } else { "False" };
                    let bool_decl = crate::core_surface::CoreDeclarationIds::default().bool_;
                    if let Some((_, &index)) = self
                        .indices
                        .iter()
                        .find(|(vid, _)| vid.owner == bool_decl && matches!(&vid.selector.base, telos_common::selector::SelectorBase::Named(n) if n == target))
                    {
                        selected.insert(index);
                    } else {
                        return Ok(None);
                    }
                }
                CoveragePattern::Or(alternatives) => pending.extend(alternatives.iter().copied()),
                _ => return Ok(None),
            }
        }
        Ok(Some((wildcard, selected)))
    }

    fn witness(&self) -> Option<CoverageWitness> {
        self.remaining.first_key_value().map(|(_, (variant, exact_case))| CoverageWitness::Variant {
            variant: variant.clone(),
            exact_case: *exact_case,
            fields: Box::new([]),
        })
    }

    fn witnesses(&self, limit: usize) -> Vec<CoverageWitness> {
        self.remaining
            .values()
            .take(limit)
            .map(|(variant, exact_case)| CoverageWitness::Variant {
                variant: variant.clone(),
                exact_case: *exact_case,
                fields: Box::new([]),
            })
            .collect()
    }
}

impl CoverageEngine {
    pub(crate) fn new(root: CoverageSubject, control: CheckerControl) -> Self {
        Self {
            root,
            arena: CoveragePatternArena::new(),
            prior_matrix: Vec::new(),
            blocked: None,
            inhabitation_cache: None,
            domain_cache: HashMap::new(),
            plain_enum: None,
            plain_enum_checked: false,
            control,
            metrics: CoverageMetrics::default(),
        }
    }

    pub(crate) fn arena(&self) -> &CoveragePatternArena {
        &self.arena
    }

    pub(crate) fn arena_mut(&mut self) -> &mut CoveragePatternArena {
        &mut self.arena
    }

    pub(crate) fn root(&self) -> &CoverageSubject {
        &self.root
    }

    pub(crate) fn blocked_reason(&self) -> Option<&BlockReason> {
        self.blocked.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn metrics(&self) -> &CoverageMetrics {
        &self.metrics
    }

    pub(crate) fn retain_blocked(&mut self, reason: BlockReason) {
        if self.blocked.is_none() {
            self.blocked = Some(reason);
        }
    }

    fn root_inhabitation(
        &mut self,
        declarations: &DeclarationTypeTable,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        rigids: &mut RigidArena,
        enum_table: Option<&EnumSemanticTable>,
        data_table: Option<&crate::data_semantics::DataSemanticTable>,
    ) -> Inhabitation {
        if let Some(result) = &self.inhabitation_cache {
            return result.clone();
        }
        let result = check_inhabitation(
            declarations,
            store,
            hierarchy,
            rigids,
            enum_table,
            data_table,
            &self.root,
            &self.control,
            &mut self.metrics,
        );
        self.inhabitation_cache = Some(result.clone());
        result
    }

    fn classify_in_domain(&mut self, result: UsefulnessSearch) -> Option<PatternUsefulness> {
        match result {
            UsefulnessSearch::NotUseful => Some(PatternUsefulness::Impossible),
            UsefulnessSearch::Blocked(reason) => {
                self.retain_blocked(reason);
                Some(PatternUsefulness::Useful)
            }
            UsefulnessSearch::Useful(_) => None,
        }
    }

    #[cfg(test)]
    fn mark_blocked_for_test(&mut self, reason: BlockReason) {
        self.retain_blocked(reason);
    }

    pub(crate) fn classify_arm(
        &mut self,
        declarations: &DeclarationTypeTable,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        rigids: &mut RigidArena,
        enum_table: Option<&EnumSemanticTable>,
        data_table: Option<&crate::data_semantics::DataSemanticTable>,
        pattern: CoveragePatternId,
    ) -> PatternUsefulness {
        if self.blocked.is_some() {
            return PatternUsefulness::Useful;
        }
        if !self.plain_enum_checked {
            self.plain_enum_checked = true;
            match PlainEnumResidual::new(&self.root, store, enum_table, &self.control) {
                Ok(residual) => self.plain_enum = residual,
                Err(reason) => {
                    self.retain_blocked(reason);
                    return PatternUsefulness::Useful;
                }
            }
        }
        if let Some(residual) = &self.plain_enum {
            match residual.selection(&self.arena, pattern, &self.control) {
                Ok(Some((wildcard, selected))) => {
                    return if !wildcard && selected.is_empty() {
                        PatternUsefulness::Impossible
                    } else if (wildcard && !residual.remaining.is_empty()) || selected.iter().any(|index| residual.remaining.contains_key(index)) {
                        PatternUsefulness::Useful
                    } else {
                        PatternUsefulness::Redundant
                    };
                }
                Ok(None) => self.plain_enum = None,
                Err(reason) => {
                    self.retain_blocked(reason);
                    return PatternUsefulness::Useful;
                }
            }
        }
        match self.root_inhabitation(declarations, store, hierarchy, rigids, enum_table, data_table) {
            Inhabitation::Uninhabited => return PatternUsefulness::Impossible,
            Inhabitation::Blocked(reason) => {
                self.retain_blocked(reason);
                return PatternUsefulness::Useful;
            }
            Inhabitation::Inhabited | Inhabitation::Unknown => {}
        }

        // 1. Check if pattern has values in the domain (useful against empty matrix):
        let mut eval_ctx = CoverageEvalCtx {
            declarations,
            store,
            hierarchy,
            rigids,
            enum_table,
            data_table,
            arena: &mut self.arena,
            control: &self.control,
            metrics: &mut self.metrics,
            domain_cache: &mut self.domain_cache,
        };
        let in_domain = useful_internal(
            &mut eval_ctx,
            &[],
            &[pattern],
            std::slice::from_ref(&self.root),
            &BranchProofEnvironment::default(),
            0,
        );
        if let Some(classification) = self.classify_in_domain(in_domain) {
            return classification;
        }

        // 2. Check if useful against prior matrix:
        let mut eval_ctx = CoverageEvalCtx {
            declarations,
            store,
            hierarchy,
            rigids,
            enum_table,
            data_table,
            arena: &mut self.arena,
            control: &self.control,
            metrics: &mut self.metrics,
            domain_cache: &mut self.domain_cache,
        };
        let against_prior = useful_internal(
            &mut eval_ctx,
            &self.prior_matrix,
            &[pattern],
            std::slice::from_ref(&self.root),
            &BranchProofEnvironment::default(),
            0,
        );
        match against_prior {
            UsefulnessSearch::Useful(_) => PatternUsefulness::Useful,
            UsefulnessSearch::NotUseful => PatternUsefulness::Redundant,
            UsefulnessSearch::Blocked(b) => {
                self.retain_blocked(b);
                PatternUsefulness::Useful
            }
        }
    }

    pub(crate) fn commit_arm(&mut self, pattern: CoveragePatternId) {
        self.prior_matrix.push(vec![pattern]);
        if let Some(residual) = &mut self.plain_enum {
            match residual.selection(&self.arena, pattern, &self.control) {
                Ok(Some((true, _))) => residual.remaining.clear(),
                Ok(Some((false, selected))) => {
                    for index in selected {
                        residual.remaining.remove(&index);
                    }
                }
                Ok(None) => self.plain_enum = None,
                Err(reason) => {
                    self.plain_enum = None;
                    self.retain_blocked(reason);
                }
            }
        }
    }

    /// Evaluates each alternative of an arm's `Pattern::Or` left-to-right against
    /// the live match `prior_matrix` plus earlier alternatives of the same OR.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn check_arm_or_alternatives(
        &mut self,
        declarations: &DeclarationTypeTable,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        rigids: &mut RigidArena,
        enum_table: Option<&EnumSemanticTable>,
        data_table: Option<&crate::data_semantics::DataSemanticTable>,
        alternatives: &[CoveragePatternId],
    ) -> Vec<PatternUsefulness> {
        let mut results = Vec::with_capacity(alternatives.len());
        if self.blocked.is_some() {
            results.resize(alternatives.len(), PatternUsefulness::Useful);
            return results;
        }
        if !self.plain_enum_checked {
            self.plain_enum_checked = true;
            match PlainEnumResidual::new(&self.root, store, enum_table, &self.control) {
                Ok(residual) => self.plain_enum = residual,
                Err(reason) => {
                    self.retain_blocked(reason);
                    results.resize(alternatives.len(), PatternUsefulness::Useful);
                    return results;
                }
            }
        }
        if let Some(base_residual) = &self.plain_enum {
            let mut running = base_residual.clone();
            let mut fell_back = false;
            for &alt in alternatives {
                match running.selection(&self.arena, alt, &self.control) {
                    Ok(Some((wildcard, selected))) => {
                        let u = if !wildcard && selected.is_empty() {
                            PatternUsefulness::Impossible
                        } else if (wildcard && !running.remaining.is_empty()) || selected.iter().any(|index| running.remaining.contains_key(index)) {
                            if wildcard {
                                running.remaining.clear();
                            } else {
                                for index in selected {
                                    running.remaining.remove(&index);
                                }
                            }
                            PatternUsefulness::Useful
                        } else {
                            PatternUsefulness::Redundant
                        };
                        results.push(u);
                    }
                    Ok(None) => {
                        fell_back = true;
                        break;
                    }
                    Err(reason) => {
                        self.retain_blocked(reason);
                        results.resize(alternatives.len(), PatternUsefulness::Useful);
                        return results;
                    }
                }
            }
            if !fell_back {
                return results;
            }
            results.clear();
            self.plain_enum = None;
        }
        match self.root_inhabitation(declarations, store, hierarchy, rigids, enum_table, data_table) {
            Inhabitation::Uninhabited => {
                results.resize(alternatives.len(), PatternUsefulness::Impossible);
                return results;
            }
            Inhabitation::Blocked(reason) => {
                self.retain_blocked(reason);
                results.resize(alternatives.len(), PatternUsefulness::Useful);
                return results;
            }
            Inhabitation::Inhabited | Inhabitation::Unknown => {}
        }
        let mut running_matrix = self.prior_matrix.clone();
        for &alt in alternatives {
            if self.blocked.is_some() {
                results.push(PatternUsefulness::Useful);
                continue;
            }
            let mut eval_ctx = CoverageEvalCtx {
                declarations,
                store,
                hierarchy,
                rigids,
                enum_table,
                data_table,
                arena: &mut self.arena,
                control: &self.control,
                metrics: &mut self.metrics,
                domain_cache: &mut self.domain_cache,
            };
            let in_domain = useful_internal(
                &mut eval_ctx,
                &[],
                &[alt],
                std::slice::from_ref(&self.root),
                &BranchProofEnvironment::default(),
                0,
            );
            if let Some(classification) = self.classify_in_domain(in_domain) {
                results.push(classification);
                continue;
            }
            let mut eval_ctx = CoverageEvalCtx {
                declarations,
                store,
                hierarchy,
                rigids,
                enum_table,
                data_table,
                arena: &mut self.arena,
                control: &self.control,
                metrics: &mut self.metrics,
                domain_cache: &mut self.domain_cache,
            };
            let against_running = useful_internal(
                &mut eval_ctx,
                &running_matrix,
                &[alt],
                std::slice::from_ref(&self.root),
                &BranchProofEnvironment::default(),
                0,
            );
            let u = match against_running {
                UsefulnessSearch::Useful(_) => {
                    running_matrix.push(vec![alt]);
                    PatternUsefulness::Useful
                }
                UsefulnessSearch::NotUseful => PatternUsefulness::Redundant,
                UsefulnessSearch::Blocked(b) => {
                    self.retain_blocked(b);
                    PatternUsefulness::Useful
                }
            };
            results.push(u);
        }
        results
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn finalize_exhaustiveness(
        &mut self,
        declarations: &DeclarationTypeTable,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        rigids: &mut RigidArena,
        enum_table: Option<&EnumSemanticTable>,
        data_table: Option<&crate::data_semantics::DataSemanticTable>,
    ) -> ExhaustivenessResult {
        // R14: Blocked stickiness — a trailing `_` must never override an earlier Blocked state.
        if let Some(reason) = self.blocked.clone() {
            return ExhaustivenessResult::Blocked(reason);
        }
        if let Some(residual) = &self.plain_enum {
            return match charge_search_work(&self.control) {
                Err(reason) => ExhaustivenessResult::Blocked(reason),
                Ok(()) => {
                    let witnesses = residual.witnesses(MAX_COVERAGE_WITNESSES);
                    if witnesses.is_empty() {
                        ExhaustivenessResult::Proven
                    } else {
                        ExhaustivenessResult::Missing(witnesses.into_boxed_slice())
                    }
                }
            };
        }
        match self.root_inhabitation(declarations, store, hierarchy, rigids, enum_table, data_table) {
            Inhabitation::Uninhabited => return ExhaustivenessResult::Proven,
            Inhabitation::Blocked(reason) => return ExhaustivenessResult::Blocked(reason),
            Inhabitation::Inhabited | Inhabitation::Unknown => {}
        }

        if self.prior_matrix.is_empty() {
            let mut eval_ctx = CoverageEvalCtx {
                declarations,
                store,
                hierarchy,
                rigids,
                enum_table,
                data_table,
                arena: &mut self.arena,
                control: &self.control,
                metrics: &mut self.metrics,
                domain_cache: &mut self.domain_cache,
            };
            match eval_ctx.decompose_cached(&self.root) {
                DomainDecomposition::Empty => return ExhaustivenessResult::Proven,
                DomainDecomposition::Blocked(b) => return ExhaustivenessResult::Blocked(b),
                DomainDecomposition::Closed(cases) => {
                    let store = &*eval_ctx.store;
                    let witnesses: Vec<CoverageWitness> = cases
                        .iter()
                        .take(MAX_COVERAGE_WITNESSES)
                        .map(|case| construct_case_witness(store, case, &self.root, &[]))
                        .collect();
                    return ExhaustivenessResult::Missing(witnesses.into_boxed_slice());
                }
                DomainDecomposition::Char => {
                    return ExhaustivenessResult::Missing(Box::new([CoverageWitness::Char('\0')]));
                }
                DomainDecomposition::Int => {
                    return ExhaustivenessResult::Missing(Box::new([CoverageWitness::IntRange { lo: None, hi: None }]));
                }
                DomainDecomposition::String | DomainDecomposition::Symbol => {
                    return ExhaustivenessResult::Missing(Box::new([CoverageWitness::Opaque(self.root.canonical)]));
                }
                DomainDecomposition::OpenSelector => {
                    let witnesses = super::selector_domain::ALL_SELECTOR_KINDS
                        .iter()
                        .map(|k| CoverageWitness::SelectorPattern(super::selector_domain::universal_pattern_for_kind(*k)))
                        .collect::<Vec<_>>();
                    return ExhaustivenessResult::Missing(witnesses.into_boxed_slice());
                }
                DomainDecomposition::ClosedSurface {
                    entries,
                    rest_entries,
                    exclude_reserved_root,
                } => {
                    let mut witnesses = Vec::new();
                    for entry in entries.iter() {
                        if exclude_reserved_root && telos_common::selector::is_reserved_any_root_selector(&entry.selector) {
                            continue;
                        }
                        if witnesses.len() >= MAX_COVERAGE_WITNESSES {
                            break;
                        }
                        witnesses.push(CoverageWitness::Selector(entry.selector.clone()));
                    }
                    if witnesses.len() < MAX_COVERAGE_WITNESSES {
                        for rest in rest_entries.iter() {
                            if witnesses.len() >= MAX_COVERAGE_WITNESSES {
                                break;
                            }
                            if let telos_common::selector::SurfaceRestDomain::LegacyPattern(pat) = &rest.domain {
                                witnesses.push(CoverageWitness::SelectorPattern(pat.clone()));
                            } else {
                                witnesses.push(CoverageWitness::Opaque(self.root.canonical));
                            }
                        }
                    }
                    return if witnesses.is_empty() {
                        ExhaustivenessResult::Proven
                    } else {
                        ExhaustivenessResult::Missing(witnesses.into_boxed_slice())
                    };
                }
                DomainDecomposition::ClosedWithChar(cases) => {
                    let store = &*eval_ctx.store;
                    let mut witnesses = vec![CoverageWitness::Char('\0')];
                    witnesses.extend(
                        cases
                            .iter()
                            .take(MAX_COVERAGE_WITNESSES - 1)
                            .map(|case| construct_case_witness(store, case, &self.root, &[])),
                    );
                    return ExhaustivenessResult::Missing(witnesses.into_boxed_slice());
                }
                DomainDecomposition::Open => {
                    return ExhaustivenessResult::Missing(Box::new([CoverageWitness::Opaque(self.root.canonical)]));
                }
            }
        }

        let wildcard = self.arena.wildcard();
        let mut eval_ctx = CoverageEvalCtx {
            declarations,
            store,
            hierarchy,
            rigids,
            enum_table,
            data_table,
            arena: &mut self.arena,
            control: &self.control,
            metrics: &mut self.metrics,
            domain_cache: &mut self.domain_cache,
        };
        // Multi-witness collection up to MAX_COVERAGE_WITNESSES when root is a closed domain.
        let has_constructor = self
            .prior_matrix
            .iter()
            .any(|r| !r.is_empty() && !matches!(eval_ctx.arena.get(r[0]), CoveragePattern::Wildcard));
        let has_type_predicate = self
            .prior_matrix
            .iter()
            .any(|row| row.first().is_some_and(|head| contains_type_predicate(eval_ctx.arena, *head)));
        let all_predicates_exact_case = !has_type_predicate
            || self.prior_matrix.iter().all(|row| {
                row.first().is_none_or(|head| {
                    !contains_type_predicate(eval_ctx.arena, *head) || type_predicates_are_exact_cases(eval_ctx.arena, eval_ctx.store, *head)
                })
            });
        if has_constructor && all_predicates_exact_case {
            match eval_ctx.decompose_cached(&self.root) {
                DomainDecomposition::Closed(cases) => {
                    let mut witnesses = Vec::new();
                    for case in cases.iter() {
                        if witnesses.len() >= MAX_COVERAGE_WITNESSES {
                            break;
                        }
                        match useful_closed_case(
                            &mut eval_ctx,
                            &self.prior_matrix,
                            &[wildcard],
                            std::slice::from_ref(&self.root),
                            &BranchProofEnvironment::default(),
                            case,
                            &self.root,
                            0,
                        ) {
                            UsefulnessSearch::Useful(mut wits) => {
                                if let Some(w) = wits.pop() {
                                    witnesses.push(w);
                                }
                            }
                            UsefulnessSearch::Blocked(b) => return ExhaustivenessResult::Blocked(b),
                            UsefulnessSearch::NotUseful => {}
                        }
                    }
                    return if witnesses.is_empty() {
                        ExhaustivenessResult::Proven
                    } else {
                        ExhaustivenessResult::Missing(witnesses.into_boxed_slice())
                    };
                }
                DomainDecomposition::ClosedWithChar(cases) => {
                    let mut witnesses = Vec::new();
                    for case in cases.iter() {
                        if witnesses.len() >= MAX_COVERAGE_WITNESSES {
                            break;
                        }
                        match useful_closed_case(
                            &mut eval_ctx,
                            &self.prior_matrix,
                            &[wildcard],
                            std::slice::from_ref(&self.root),
                            &BranchProofEnvironment::default(),
                            case,
                            &self.root,
                            0,
                        ) {
                            UsefulnessSearch::Useful(mut wits) => {
                                if let Some(w) = wits.pop() {
                                    witnesses.push(w);
                                }
                            }
                            UsefulnessSearch::Blocked(b) => return ExhaustivenessResult::Blocked(b),
                            UsefulnessSearch::NotUseful => {}
                        }
                    }
                    if witnesses.len() < MAX_COVERAGE_WITNESSES {
                        match useful_char_domain(
                            &mut eval_ctx,
                            &self.prior_matrix,
                            &[wildcard],
                            std::slice::from_ref(&self.root),
                            &BranchProofEnvironment::default(),
                            0,
                        ) {
                            UsefulnessSearch::Useful(mut wits) => {
                                if let Some(w) = wits.pop() {
                                    witnesses.push(w);
                                }
                            }
                            UsefulnessSearch::Blocked(b) => return ExhaustivenessResult::Blocked(b),
                            UsefulnessSearch::NotUseful => {}
                        }
                    }
                    return if witnesses.is_empty() {
                        ExhaustivenessResult::Proven
                    } else {
                        ExhaustivenessResult::Missing(witnesses.into_boxed_slice())
                    };
                }
                DomainDecomposition::Empty => return ExhaustivenessResult::Proven,
                DomainDecomposition::Blocked(b) => return ExhaustivenessResult::Blocked(b),
                DomainDecomposition::Char
                | DomainDecomposition::Int
                | DomainDecomposition::String
                | DomainDecomposition::Symbol
                | DomainDecomposition::OpenSelector
                | DomainDecomposition::ClosedSurface { .. }
                | DomainDecomposition::Open => {}
            }
        }

        let search = useful_internal(
            &mut eval_ctx,
            &self.prior_matrix,
            &[wildcard],
            std::slice::from_ref(&self.root),
            &BranchProofEnvironment::default(),
            0,
        );
        match search {
            UsefulnessSearch::NotUseful => ExhaustivenessResult::Proven,
            UsefulnessSearch::Useful(mut wits) => {
                let witness = wits.pop().unwrap_or(CoverageWitness::Opaque(self.root.canonical));
                ExhaustivenessResult::Missing(Box::new([witness]))
            }
            UsefulnessSearch::Blocked(b) => ExhaustivenessResult::Blocked(b),
        }
    }

    pub(crate) fn summarize_residual(
        &mut self,
        declarations: &DeclarationTypeTable,
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        rigids: &mut RigidArena,
        enum_table: Option<&EnumSemanticTable>,
        data_table: Option<&crate::data_semantics::DataSemanticTable>,
    ) -> PatternSpaceSummary {
        if let Some(reason) = self.blocked.clone() {
            return PatternSpaceSummary::Blocked(reason);
        }
        if let Some(residual) = &self.plain_enum {
            return match charge_search_work(&self.control) {
                Err(reason) => PatternSpaceSummary::Blocked(reason),
                Ok(()) => residual.witness().as_ref().map(witness_to_summary).unwrap_or(PatternSpaceSummary::Empty),
            };
        }
        match self.root_inhabitation(declarations, store, hierarchy, rigids, enum_table, data_table) {
            Inhabitation::Uninhabited => return PatternSpaceSummary::Empty,
            Inhabitation::Blocked(reason) => return PatternSpaceSummary::Blocked(reason),
            Inhabitation::Inhabited | Inhabitation::Unknown => {}
        }
        let wildcard = self.arena.wildcard();
        let mut eval_ctx = CoverageEvalCtx {
            declarations,
            store,
            hierarchy,
            rigids,
            enum_table,
            data_table,
            arena: &mut self.arena,
            control: &self.control,
            metrics: &mut self.metrics,
            domain_cache: &mut self.domain_cache,
        };
        let search = useful_internal(
            &mut eval_ctx,
            &self.prior_matrix,
            &[wildcard],
            std::slice::from_ref(&self.root),
            &BranchProofEnvironment::default(),
            0,
        );
        match search {
            UsefulnessSearch::NotUseful => PatternSpaceSummary::Empty,
            UsefulnessSearch::Useful(mut wits) => {
                let witness = wits.pop().unwrap_or(CoverageWitness::Opaque(self.root.canonical));
                witness_to_summary(&witness)
            }
            UsefulnessSearch::Blocked(reason) => {
                self.retain_blocked(reason.clone());
                PatternSpaceSummary::Blocked(reason)
            }
        }
    }
}

pub(crate) fn witness_to_summary(witness: &CoverageWitness) -> PatternSpaceSummary {
    match witness {
        CoverageWitness::Bool(v) => PatternSpaceSummary::Bool(*v),
        CoverageWitness::Char(value) => PatternSpaceSummary::Char(*value),
        CoverageWitness::CharRange { lo, hi } => PatternSpaceSummary::CharRange { lo: *lo, hi: *hi },
        CoverageWitness::Int(v) => PatternSpaceSummary::Int(v.clone()),
        CoverageWitness::IntRange { lo, hi } => PatternSpaceSummary::IntRange {
            lo: lo.clone(),
            hi: hi.clone(),
        },
        CoverageWitness::Selector(sel) => PatternSpaceSummary::Selector(sel.clone()),
        CoverageWitness::SelectorPattern(sp) => PatternSpaceSummary::SelectorPattern(sp.clone()),
        CoverageWitness::Wildcard => PatternSpaceSummary::Empty,
        CoverageWitness::Opaque(ty) => PatternSpaceSummary::Opaque(*ty),
        CoverageWitness::Variant { variant, exact_case, fields } => {
            let field_summaries: Box<[PatternSpaceSummary]> = fields.iter().map(witness_to_summary).collect();
            PatternSpaceSummary::Variant {
                variant: variant.clone(),
                exact_case: *exact_case,
                fields: field_summaries,
            }
        }
        CoverageWitness::Product { owner, ty, fields } => PatternSpaceSummary::Product {
            owner: owner.clone(),
            ty: *ty,
            fields: fields.iter().map(|(idx, w)| (*idx, witness_to_summary(w))).collect(),
        },
        CoverageWitness::Tuple { positional, .. } => {
            let field_summaries: Box<[PatternSpaceSummary]> = positional.iter().map(witness_to_summary).collect();
            PatternSpaceSummary::Tuple(field_summaries)
        }
        CoverageWitness::Record { fields, has_rest } => PatternSpaceSummary::Record {
            fields: fields.iter().map(|(k, w)| (k.clone(), witness_to_summary(w))).collect(),
            has_rest: *has_rest,
        },
        CoverageWitness::Sequence { .. } => PatternSpaceSummary::List,
        CoverageWitness::MapEmpty => PatternSpaceSummary::MapEmpty,
        CoverageWitness::MapNonEmpty => PatternSpaceSummary::MapNonEmpty,
        CoverageWitness::TypeTest { target, .. } => PatternSpaceSummary::Opaque(*target),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn summarize_pattern(
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    rigids: &mut RigidArena,
    enum_table: Option<&EnumSemanticTable>,
    data_table: Option<&crate::data_semantics::DataSemanticTable>,
    arena: &CoveragePatternArena,
    pattern: CoveragePatternId,
    subject: &CoverageSubject,
    control: &CheckerControl,
) -> PatternSpaceSummary {
    match arena.get(pattern) {
        CoveragePattern::Wildcard => PatternSpaceSummary::Opaque(subject.canonical),
        CoveragePattern::Impossible => PatternSpaceSummary::Empty,
        CoveragePattern::Blocked(reason) => PatternSpaceSummary::Blocked(reason.clone()),
        CoveragePattern::TypePredicate { target, .. } => PatternSpaceSummary::Opaque(*target),
        CoveragePattern::BoundedTypePredicate { bound, .. } => PatternSpaceSummary::Opaque(*bound),
        CoveragePattern::Bool(value) => PatternSpaceSummary::Bool(*value),
        CoveragePattern::Char(value) => PatternSpaceSummary::Char(*value),
        CoveragePattern::CharRange(interval) => {
            match (
                super::intervals::ord_to_scalar(interval.lo_ord),
                super::intervals::ord_to_scalar(interval.hi_ord),
            ) {
                (Some(lo), Some(hi)) if lo == hi => PatternSpaceSummary::Char(lo),
                (Some(lo), Some(hi)) => PatternSpaceSummary::CharRange { lo, hi },
                _ => PatternSpaceSummary::Empty,
            }
        }
        CoveragePattern::Int(value) => PatternSpaceSummary::Int(crate::scalar::StaticInt::new(value.clone())),
        CoveragePattern::IntRange(interval) => PatternSpaceSummary::IntRange {
            lo: match &interval.lo {
                super::intervals::IntLower::NegInf => None,
                super::intervals::IntLower::Included(v) => Some(crate::scalar::StaticInt::new(v.clone())),
            },
            hi: match &interval.hi {
                super::intervals::IntUpper::Included(v) => Some(crate::scalar::StaticInt::new(v.clone())),
                super::intervals::IntUpper::PosInf => None,
            },
        },
        CoveragePattern::String(_) | CoveragePattern::Symbol(_) => PatternSpaceSummary::Opaque(subject.canonical),
        CoveragePattern::Selector(sel) => super::selector_domain::summarize_selector(sel),
        CoveragePattern::SelectorPattern(pat) => super::selector_domain::summarize_selector_pattern(pat),
        CoveragePattern::Variant { candidates, fields, .. } => {
            let cases = match decompose_variant_domain(declarations, store, hierarchy, rigids, enum_table, data_table, subject, control, candidates) {
                DomainDecomposition::Closed(cases) | DomainDecomposition::ClosedWithChar(cases) => cases,
                DomainDecomposition::Char
                | DomainDecomposition::Int
                | DomainDecomposition::String
                | DomainDecomposition::Symbol
                | DomainDecomposition::OpenSelector
                | DomainDecomposition::ClosedSurface { .. } => {
                    return PatternSpaceSummary::Empty;
                }
                DomainDecomposition::Empty => return PatternSpaceSummary::Empty,
                DomainDecomposition::Blocked(reason) => return PatternSpaceSummary::Blocked(reason),
                DomainDecomposition::Open => return PatternSpaceSummary::Opaque(subject.canonical),
            };
            let mut summaries = Vec::new();
            for case in cases.iter() {
                let ConstructorHead::Variant(variant) = &case.head else {
                    continue;
                };
                if !candidates.contains(variant) {
                    continue;
                }
                let field_summaries = case
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(index, child_subject)| {
                        fields
                            .get(index)
                            .map(|child| {
                                summarize_pattern(
                                    declarations,
                                    store,
                                    hierarchy,
                                    rigids,
                                    enum_table,
                                    data_table,
                                    arena,
                                    *child,
                                    child_subject,
                                    control,
                                )
                            })
                            .unwrap_or(PatternSpaceSummary::Opaque(child_subject.canonical))
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                summaries.push(PatternSpaceSummary::Variant {
                    variant: variant.clone(),
                    exact_case: case.exact_case.unwrap_or(subject.canonical),
                    fields: field_summaries,
                });
            }
            match summaries.len() {
                0 => PatternSpaceSummary::Opaque(subject.canonical),
                1 => summaries.into_iter().next().unwrap_or(PatternSpaceSummary::Opaque(subject.canonical)),
                _ => PatternSpaceSummary::Union(summaries.into_boxed_slice()),
            }
        }
        // Do not publish a complete-state product witness as observable structure.
        CoveragePattern::Product { ty, .. } => PatternSpaceSummary::Opaque(*ty),
        CoveragePattern::TupleLabeled { .. } => PatternSpaceSummary::Opaque(subject.canonical),
        CoveragePattern::Tuple(fields) | CoveragePattern::TupleOpen(fields) => {
            let cases = match decompose_domain(declarations, store, hierarchy, rigids, enum_table, data_table, subject, control) {
                DomainDecomposition::Closed(cases) | DomainDecomposition::ClosedWithChar(cases) => cases,
                DomainDecomposition::Char
                | DomainDecomposition::Int
                | DomainDecomposition::String
                | DomainDecomposition::Symbol
                | DomainDecomposition::OpenSelector
                | DomainDecomposition::ClosedSurface { .. } => {
                    return PatternSpaceSummary::Empty;
                }
                DomainDecomposition::Empty => return PatternSpaceSummary::Empty,
                DomainDecomposition::Blocked(reason) => return PatternSpaceSummary::Blocked(reason),
                DomainDecomposition::Open => return PatternSpaceSummary::Opaque(subject.canonical),
            };
            let Some(case) = cases.iter().find(|case| matches!(&case.head, ConstructorHead::Tuple { .. })) else {
                return PatternSpaceSummary::Empty;
            };
            let summaries = case
                .fields
                .iter()
                .enumerate()
                .map(|(index, child_subject)| {
                    fields
                        .iter()
                        .find(|(component_index, _)| *component_index == index)
                        .map(|(_, child)| {
                            summarize_pattern(
                                declarations,
                                store,
                                hierarchy,
                                rigids,
                                enum_table,
                                data_table,
                                arena,
                                *child,
                                child_subject,
                                control,
                            )
                        })
                        .unwrap_or(PatternSpaceSummary::Opaque(child_subject.canonical))
                })
                .collect();
            PatternSpaceSummary::Tuple(summaries)
        }
        CoveragePattern::List { .. } => PatternSpaceSummary::List,
        CoveragePattern::Or(alts) => {
            let summaries = alts
                .iter()
                .map(|&alt| summarize_pattern(declarations, store, hierarchy, rigids, enum_table, data_table, arena, alt, subject, control))
                .collect();
            PatternSpaceSummary::Union(summaries)
        }
        CoveragePattern::Record { .. }
        | CoveragePattern::RecordPredicate
        | CoveragePattern::MapEmpty
        | CoveragePattern::MapAny
        | CoveragePattern::MapSubset { .. }
        | CoveragePattern::MapPredicate => PatternSpaceSummary::Opaque(subject.canonical),
    }
}

pub(super) fn prepend_witness(head: CoverageWitness, tail: Vec<CoverageWitness>) -> Vec<CoverageWitness> {
    let mut out = Vec::with_capacity(1 + tail.len());
    out.push(head);
    out.extend(tail);
    out
}

pub(super) fn useful_internal(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    depth: usize,
) -> UsefulnessSearch {
    ctx.metrics.witness_states += 1;
    if ctx.control.is_cancelled() {
        return UsefulnessSearch::Blocked(BlockReason::UnknownType(UnknownReason::InferenceCancelled));
    }
    if let Err(report) = ctx.control.charge_step() {
        return UsefulnessSearch::Blocked(BlockReason::BudgetExceeded(report));
    }
    let max_depth = usize::from(ctx.control.budget.borrow().max_type_depth);
    if depth > max_depth {
        return UsefulnessSearch::Blocked(BlockReason::BudgetExceeded(crate::types::outcome::BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            max_depth as u64,
            depth as u64,
        )));
    }

    if subjects.is_empty() || candidate.is_empty() {
        if matrix.is_empty() {
            return UsefulnessSearch::Useful(Vec::new());
        } else {
            return UsefulnessSearch::NotUseful;
        }
    }

    let head_pat_id = candidate[0];
    let head_subject = &subjects[0];
    let head_pat = ctx.arena.get(head_pat_id).clone();

    if let CoveragePattern::Blocked(reason) = &head_pat {
        return UsefulnessSearch::Blocked(reason.clone());
    }
    if matches!(head_pat, CoveragePattern::Impossible) {
        return UsefulnessSearch::NotUseful;
    }

    if let CoveragePattern::BoundedTypePredicate { bound, inner } = head_pat {
        if crate::checker::type_test::prove_disjoint(ctx.store, ctx.hierarchy, head_subject.canonical, bound) {
            return UsefulnessSearch::NotUseful;
        }
        let narrowed = narrow_coverage_type(ctx.store, ctx.hierarchy, ctx.control, head_subject.canonical, bound);
        let mut inner_candidate = candidate.to_vec();
        inner_candidate[0] = inner;
        let mut inner_subjects = subjects.to_vec();
        inner_subjects[0] = CoverageSubject::canonical(narrowed);
        let mut covering_prior = Vec::new();
        for row in matrix.iter().filter(|row| !row.is_empty()) {
            let head = ctx.arena.get(row[0]).clone();
            match head {
                CoveragePattern::Wildcard => covering_prior.push(row.clone()),
                CoveragePattern::TypePredicate {
                    target: prior,
                    inner: prior_inner,
                } => {
                    if matches!(
                        ctx.control
                            .relation(|budget, cancellation| check_subtype_bounded(ctx.store, ctx.hierarchy, narrowed, prior, budget, cancellation)),
                        RelationOutcome::Proven { .. }
                    ) {
                        let mut new_row = row.clone();
                        new_row[0] = prior_inner;
                        covering_prior.push(new_row);
                    }
                }
                CoveragePattern::BoundedTypePredicate { .. } => {
                    // Runtime carrier consumes zero space from subsequent arms.
                }
                CoveragePattern::Or(alternatives) => {
                    for alternative in alternatives.iter() {
                        match ctx.arena.get(*alternative).clone() {
                            CoveragePattern::Wildcard => {
                                let mut new_row = row.clone();
                                new_row[0] = *alternative;
                                covering_prior.push(new_row);
                            }
                            CoveragePattern::TypePredicate {
                                target: prior,
                                inner: prior_inner,
                            } => {
                                if matches!(
                                    ctx.control.relation(|budget, cancellation| check_subtype_bounded(
                                        ctx.store,
                                        ctx.hierarchy,
                                        narrowed,
                                        prior,
                                        budget,
                                        cancellation
                                    )),
                                    RelationOutcome::Proven { .. }
                                ) {
                                    let mut new_row = row.clone();
                                    new_row[0] = prior_inner;
                                    covering_prior.push(new_row);
                                }
                            }
                            CoveragePattern::BoundedTypePredicate { .. } => {}
                            _ => {
                                let mut new_row = row.clone();
                                new_row[0] = *alternative;
                                covering_prior.push(new_row);
                            }
                        }
                    }
                }
                _ => covering_prior.push(row.clone()),
            }
        }
        return match useful_internal(ctx, &covering_prior, &inner_candidate, &inner_subjects, proof, depth + 1) {
            UsefulnessSearch::Useful(mut witnesses) => {
                let inner_is_wild = matches!(ctx.arena.get(inner), CoveragePattern::Wildcard);
                if let Some(first) = witnesses.first_mut() {
                    if matches!(first, CoverageWitness::Opaque(_)) {
                        *first = CoverageWitness::Opaque(bound);
                    } else if !inner_is_wild {
                        let inner_wit = std::mem::replace(first, CoverageWitness::Opaque(bound));
                        *first = CoverageWitness::TypeTest {
                            target: bound,
                            inner: Box::new(inner_wit),
                        };
                    }
                }
                UsefulnessSearch::Useful(witnesses)
            }
            other => other,
        };
    }

    if let CoveragePattern::TypePredicate { target, inner } = head_pat.clone() {
        let relation = ctx
            .control
            .relation(|budget, cancellation| check_subtype_bounded(ctx.store, ctx.hierarchy, head_subject.canonical, target, budget, cancellation));
        if matches!(relation, RelationOutcome::Proven { .. }) {
            let mut inner_candidate = candidate.to_vec();
            inner_candidate[0] = inner;
            return useful_internal(ctx, matrix, &inner_candidate, subjects, proof, depth + 1);
        }
        if crate::checker::type_test::prove_disjoint(ctx.store, ctx.hierarchy, head_subject.canonical, target) {
            return UsefulnessSearch::NotUseful;
        }
        if let TypeData::Union(members) = ctx.store.get(target).clone() {
            let mut blocked = None;
            for member in members.iter().copied() {
                if let Err(reason) = charge_search_work(ctx.control) {
                    return UsefulnessSearch::Blocked(reason);
                }
                let mut member_candidate = candidate.to_vec();
                member_candidate[0] = ctx.arena.alloc(CoveragePattern::TypePredicate { target: member, inner });
                match useful_internal(ctx, matrix, &member_candidate, subjects, proof, depth + 1) {
                    UsefulnessSearch::NotUseful => {}
                    UsefulnessSearch::Useful(witness) => return UsefulnessSearch::Useful(witness),
                    UsefulnessSearch::Blocked(reason) => {
                        blocked.get_or_insert(reason);
                    }
                }
            }
            return match blocked {
                Some(reason) => UsefulnessSearch::Blocked(reason),
                None => UsefulnessSearch::NotUseful,
            };
        }
        let narrowed = narrow_coverage_type(ctx.store, ctx.hierarchy, ctx.control, head_subject.canonical, target);
        let mut inner_candidate = candidate.to_vec();
        inner_candidate[0] = inner;
        let mut inner_subjects = subjects.to_vec();
        inner_subjects[0] = CoverageSubject::canonical(narrowed);
        let target_variant = match ctx.store.get(target) {
            TypeData::ExactCase { variant, .. } => Some(ctx.store.variant_identity(*variant).clone()),
            _ => None,
        };
        let mut covering_prior = Vec::new();
        for row in matrix.iter().filter(|row| !row.is_empty()) {
            let head = ctx.arena.get(row[0]).clone();
            match head {
                CoveragePattern::Wildcard => covering_prior.push(row.clone()),
                CoveragePattern::BoundedTypePredicate { .. } => {
                    // Runtime carrier consumes zero space from subsequent arms.
                }
                CoveragePattern::Variant {
                    ref candidates, ref fields, ..
                } => {
                    if let Some(vid) = &target_variant
                        && candidates.contains(vid)
                        && fields.iter().all(|f| matches!(ctx.arena.get(*f), CoveragePattern::Wildcard))
                    {
                        let mut new_row = row.clone();
                        new_row[0] = ctx.arena.wildcard();
                        covering_prior.push(new_row);
                    } else if target_variant.is_none() {
                        covering_prior.push(row.clone());
                    }
                }
                CoveragePattern::TypePredicate {
                    target: prior,
                    inner: prior_inner,
                } => {
                    if matches!(
                        ctx.control
                            .relation(|budget, cancellation| check_subtype_bounded(ctx.store, ctx.hierarchy, narrowed, prior, budget, cancellation)),
                        RelationOutcome::Proven { .. }
                    ) {
                        let mut new_row = row.clone();
                        new_row[0] = prior_inner;
                        covering_prior.push(new_row);
                    }
                }
                CoveragePattern::Or(alternatives) => {
                    for alternative in alternatives.iter() {
                        match ctx.arena.get(*alternative).clone() {
                            CoveragePattern::Wildcard => {
                                let mut new_row = row.clone();
                                new_row[0] = *alternative;
                                covering_prior.push(new_row);
                            }
                            CoveragePattern::BoundedTypePredicate { .. } => {}
                            CoveragePattern::Variant {
                                ref candidates, ref fields, ..
                            } => {
                                if let Some(vid) = &target_variant
                                    && candidates.contains(vid)
                                    && fields.iter().all(|f| matches!(ctx.arena.get(*f), CoveragePattern::Wildcard))
                                {
                                    let mut new_row = row.clone();
                                    new_row[0] = ctx.arena.wildcard();
                                    covering_prior.push(new_row);
                                } else if target_variant.is_none() {
                                    let mut new_row = row.clone();
                                    new_row[0] = *alternative;
                                    covering_prior.push(new_row);
                                }
                            }
                            CoveragePattern::TypePredicate {
                                target: prior,
                                inner: prior_inner,
                            } => {
                                if matches!(
                                    ctx.control.relation(|budget, cancellation| check_subtype_bounded(
                                        ctx.store,
                                        ctx.hierarchy,
                                        narrowed,
                                        prior,
                                        budget,
                                        cancellation
                                    )),
                                    RelationOutcome::Proven { .. }
                                ) {
                                    let mut new_row = row.clone();
                                    new_row[0] = prior_inner;
                                    covering_prior.push(new_row);
                                }
                            }
                            _ => {
                                let mut new_row = row.clone();
                                new_row[0] = *alternative;
                                covering_prior.push(new_row);
                            }
                        }
                    }
                }
                _ => {
                    // Retain prior literal/range/tuple/record/sequence rows so concrete
                    // coverage can still refine or cover the narrowed subject.
                    covering_prior.push(row.clone());
                }
            }
        }
        return match useful_internal(ctx, &covering_prior, &inner_candidate, &inner_subjects, proof, depth + 1) {
            UsefulnessSearch::Useful(mut witnesses) => {
                let inner_is_wild = matches!(ctx.arena.get(inner), CoveragePattern::Wildcard);
                if let Some(first) = witnesses.first_mut() {
                    if matches!(first, CoverageWitness::Opaque(_)) {
                        *first = CoverageWitness::Opaque(target);
                    } else if !inner_is_wild {
                        let inner_wit = std::mem::replace(first, CoverageWitness::Opaque(target));
                        *first = CoverageWitness::TypeTest {
                            target,
                            inner: Box::new(inner_wit),
                        };
                    }
                }
                UsefulnessSearch::Useful(witnesses)
            }
            other => other,
        };
    }

    // Or-pattern in candidate: useful iff any alternative is useful.
    if let CoveragePattern::Or(alts) = &head_pat {
        for alt in alts.iter() {
            let mut new_cand = candidate.to_vec();
            new_cand[0] = *alt;
            match useful_internal(ctx, matrix, &new_cand, subjects, proof, depth + 1) {
                UsefulnessSearch::Useful(wit) => return UsefulnessSearch::Useful(wit),
                UsefulnessSearch::Blocked(b) => return UsefulnessSearch::Blocked(b),
                UsefulnessSearch::NotUseful => continue,
            }
        }
        return UsefulnessSearch::NotUseful;
    }

    if let CoveragePattern::Char(value) = &head_pat {
        let value = *value;
        match char_pattern_may_match(ctx.declarations, ctx.store, ctx.hierarchy, ctx.control, head_subject) {
            Ok(false) => return UsefulnessSearch::NotUseful,
            Err(reason) => return UsefulnessSearch::Blocked(reason),
            Ok(true) => {}
        }
        if let Some(interval) = super::intervals::CharInterval::from_bounds(Some(value), Some(value), true) {
            return useful_char_candidate(ctx, matrix, candidate, subjects, proof, &interval, depth);
        }
        return UsefulnessSearch::NotUseful;
    }

    if let CoveragePattern::CharRange(interval) = &head_pat {
        let interval = *interval;
        match char_pattern_may_match(ctx.declarations, ctx.store, ctx.hierarchy, ctx.control, head_subject) {
            Ok(false) => return UsefulnessSearch::NotUseful,
            Err(reason) => return UsefulnessSearch::Blocked(reason),
            Ok(true) => {}
        }
        return useful_char_candidate(ctx, matrix, candidate, subjects, proof, &interval, depth);
    }

    if let CoveragePattern::Int(value) = &head_pat {
        let value = value.clone();
        match scalar_pattern_may_match(
            ctx.declarations,
            ctx.store,
            ctx.hierarchy,
            ctx.control,
            head_subject,
            &crate::core_surface::CoreDeclarationIds::default().int,
        ) {
            Ok(false) => return UsefulnessSearch::NotUseful,
            Err(reason) => return UsefulnessSearch::Blocked(reason),
            Ok(true) => {}
        }
        if let Some(interval) = super::intervals::IntInterval::from_bounds(Some(value.clone()), Some(value), true) {
            return useful_int_candidate(ctx, matrix, candidate, subjects, proof, &interval, depth);
        }
        return UsefulnessSearch::NotUseful;
    }

    if let CoveragePattern::IntRange(interval) = &head_pat {
        let interval = interval.clone();
        match scalar_pattern_may_match(
            ctx.declarations,
            ctx.store,
            ctx.hierarchy,
            ctx.control,
            head_subject,
            &crate::core_surface::CoreDeclarationIds::default().int,
        ) {
            Ok(false) => return UsefulnessSearch::NotUseful,
            Err(reason) => return UsefulnessSearch::Blocked(reason),
            Ok(true) => {}
        }
        return useful_int_candidate(ctx, matrix, candidate, subjects, proof, &interval, depth);
    }

    if let CoveragePattern::String(value) = &head_pat {
        let value = value.clone();
        match scalar_pattern_may_match(
            ctx.declarations,
            ctx.store,
            ctx.hierarchy,
            ctx.control,
            head_subject,
            &crate::core_surface::CoreDeclarationIds::default().string,
        ) {
            Ok(false) => return UsefulnessSearch::NotUseful,
            Err(reason) => return UsefulnessSearch::Blocked(reason),
            Ok(true) => {}
        }
        let specialized = specialize_matrix_for_string_value(ctx.arena, matrix, &value);
        return match useful_internal(ctx, &specialized, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => UsefulnessSearch::Useful(prepend_witness(CoverageWitness::Opaque(head_subject.canonical), tail)),
            other => other,
        };
    }

    if let CoveragePattern::Selector(sel) = &head_pat {
        let sel = sel.clone();
        if head_subject.selector_provenance.is_none() {
            match scalar_pattern_may_match(
                ctx.declarations,
                ctx.store,
                ctx.hierarchy,
                ctx.control,
                head_subject,
                &crate::core_surface::CoreDeclarationIds::default().selector,
            ) {
                Ok(false) => return UsefulnessSearch::NotUseful,
                Err(reason) => return UsefulnessSearch::Blocked(reason),
                Ok(true) => {}
            }
        }
        let domain = ctx.decompose_cached(head_subject);
        return match domain {
            DomainDecomposition::ClosedSurface {
                entries,
                rest_entries,
                exclude_reserved_root,
            } => super::selector_domain::useful_closed_surface_domain(
                ctx,
                &entries,
                &rest_entries,
                exclude_reserved_root,
                matrix,
                candidate,
                subjects,
                proof,
                depth + 1,
            ),
            DomainDecomposition::OpenSelector | DomainDecomposition::Open => {
                super::selector_domain::useful_open_selector_domain(ctx, matrix, candidate, subjects, proof, depth + 1)
            }
            DomainDecomposition::Blocked(reason) => UsefulnessSearch::Blocked(reason),
            DomainDecomposition::Empty => UsefulnessSearch::NotUseful,
            _ => {
                let _ = sel;
                UsefulnessSearch::NotUseful
            }
        };
    }

    if let CoveragePattern::SelectorPattern(pat) = &head_pat {
        let pat = pat.clone();
        if head_subject.selector_provenance.is_none() {
            match scalar_pattern_may_match(
                ctx.declarations,
                ctx.store,
                ctx.hierarchy,
                ctx.control,
                head_subject,
                &crate::core_surface::CoreDeclarationIds::default().selector,
            ) {
                Ok(false) => return UsefulnessSearch::NotUseful,
                Err(reason) => return UsefulnessSearch::Blocked(reason),
                Ok(true) => {}
            }
        }
        let domain = ctx.decompose_cached(head_subject);
        return match domain {
            DomainDecomposition::ClosedSurface {
                entries,
                rest_entries,
                exclude_reserved_root,
            } => super::selector_domain::useful_closed_surface_domain(
                ctx,
                &entries,
                &rest_entries,
                exclude_reserved_root,
                matrix,
                candidate,
                subjects,
                proof,
                depth + 1,
            ),
            DomainDecomposition::OpenSelector | DomainDecomposition::Open => {
                super::selector_domain::useful_open_selector_domain(ctx, matrix, candidate, subjects, proof, depth + 1)
            }
            DomainDecomposition::Blocked(reason) => UsefulnessSearch::Blocked(reason),
            DomainDecomposition::Empty => UsefulnessSearch::NotUseful,
            _ => {
                let _ = pat;
                UsefulnessSearch::NotUseful
            }
        };
    }

    if let CoveragePattern::Symbol(value) = &head_pat {
        let value = value.clone();
        match scalar_pattern_may_match(
            ctx.declarations,
            ctx.store,
            ctx.hierarchy,
            ctx.control,
            head_subject,
            &crate::core_surface::CoreDeclarationIds::default().symbol,
        ) {
            Ok(false) => return UsefulnessSearch::NotUseful,
            Err(reason) => return UsefulnessSearch::Blocked(reason),
            Ok(true) => {}
        }
        let specialized = specialize_matrix_for_symbol_value(ctx.arena, matrix, &value);
        return match useful_internal(ctx, &specialized, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => UsefulnessSearch::Useful(prepend_witness(CoverageWitness::Opaque(head_subject.canonical), tail)),
            other => other,
        };
    }

    // Record bounded optional-field splitting (MC-PROD-04):
    if let TypeData::Record(row_id) = ctx.store.get(head_subject.canonical).clone() {
        let matrix_has_record =
            matches!(head_pat, CoveragePattern::Record { .. }) || matrix.iter().any(|r| r.first().is_some_and(|&h| contains_record_pattern(ctx.arena, h)));
        if matrix_has_record {
            let row_data = ctx.store.record_row(row_id).clone();
            return super::record_domain::useful_record_domain(ctx, &row_data, matrix, candidate, subjects, proof, depth);
        }
    }

    // Union of Record types (e.g. `{ a: Int } | { a: Int, b: Int }`):
    // A candidate is useful iff it is useful for at least one union member.
    if let TypeData::Union(members) = ctx.store.get(head_subject.canonical).clone()
        && members.len() > 1
        && members.iter().all(|m| matches!(ctx.store.get(*m), TypeData::Record(_)))
    {
        let mut sub_subjects = subjects.to_vec();
        for member in members {
            sub_subjects[0] = CoverageSubject::canonical(member);
            match useful_internal(ctx, matrix, candidate, &sub_subjects, proof, depth + 1) {
                UsefulnessSearch::Useful(w) => return UsefulnessSearch::Useful(w),
                UsefulnessSearch::NotUseful => continue,
                UsefulnessSearch::Blocked(b) => return UsefulnessSearch::Blocked(b),
            }
        }
        return UsefulnessSearch::NotUseful;
    }

    // Predicates on open domains:
    if matches!(head_pat, CoveragePattern::RecordPredicate | CoveragePattern::MapPredicate) {
        let wildcard_prior: Vec<Vec<CoveragePatternId>> = matrix
            .iter()
            .filter(|r| !r.is_empty() && matches!(ctx.arena.get(r[0]), CoveragePattern::Wildcard))
            .map(|r| r[1..].to_vec())
            .collect();
        return match useful_internal(ctx, &wildcard_prior, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => UsefulnessSearch::Useful(prepend_witness(CoverageWitness::Opaque(head_subject.canonical), tail)),
            other => other,
        };
    }

    // Map subset pattern: never covers MapEmpty or MapNonEmpty, only useful if no prior Wildcard/MapAny covers it.
    if matches!(head_pat, CoveragePattern::MapSubset { .. }) {
        let covering_prior: Vec<Vec<CoveragePatternId>> = matrix
            .iter()
            .filter(|r| !r.is_empty() && matches!(ctx.arena.get(r[0]), CoveragePattern::Wildcard | CoveragePattern::MapAny))
            .map(|r| r[1..].to_vec())
            .collect();
        return match useful_internal(ctx, &covering_prior, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => UsefulnessSearch::Useful(prepend_witness(CoverageWitness::MapNonEmpty, tail)),
            other => other,
        };
    }

    // Normalize `[*r]` directly to `r` so non-wildcard rest patterns work cleanly.
    if let CoveragePattern::List { prefix, rest: Some(r) } = &head_pat
        && prefix.is_empty()
    {
        let mut rewritten = candidate.to_vec();
        rewritten[0] = *r;
        return useful_internal(ctx, matrix, &rewritten, subjects, proof, depth + 1);
    }

    // A canonical union is the union of its member domains, even when an
    // individual member is open. A type predicate covers a member only
    // when the ordinary subtype relation proves membership for all of it.
    // Preserve the remaining matrix columns and branch proof environment.
    if matches!(head_pat, CoveragePattern::Wildcard)
        && matches!(&head_subject.local, crate::types::rigid::LocalType::Canonical(ty) if *ty == head_subject.canonical)
        && matrix
            .iter()
            .any(|row| row.first().is_some_and(|head| contains_type_predicate(ctx.arena, *head)))
        && let TypeData::Union(members) = ctx.store.get(head_subject.canonical).clone()
    {
        for member in members.iter().copied() {
            if let Err(reason) = charge_search_work(ctx.control) {
                return UsefulnessSearch::Blocked(reason);
            }
            let mut member_subjects = subjects.to_vec();
            member_subjects[0] = CoverageSubject::canonical(member);
            let mut member_matrix = matrix.to_vec();
            for row in &mut member_matrix {
                if let Some(head) = row.first_mut()
                    && type_predicate_covers_subject(ctx.arena, *head, member, ctx.store, ctx.hierarchy, ctx.control)
                {
                    *head = ctx.arena.wildcard();
                }
            }
            match useful_internal(ctx, &member_matrix, candidate, &member_subjects, proof, depth + 1) {
                UsefulnessSearch::NotUseful => {}
                UsefulnessSearch::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
                UsefulnessSearch::Useful(mut wits) => {
                    if let Some(first) = wits.first_mut() {
                        if matches!(first, CoverageWitness::Wildcard) {
                            *first = CoverageWitness::Opaque(member);
                        }
                    } else {
                        wits.push(CoverageWitness::Opaque(member));
                    }
                    return UsefulnessSearch::Useful(wits);
                }
            }
        }
        return UsefulnessSearch::NotUseful;
    }

    // Candidate head is Wildcard:
    if matches!(head_pat, CoveragePattern::Wildcard) {
        let has_constructor = matrix
            .iter()
            .any(|r| !r.is_empty() && !matches!(ctx.arena.get(r[0]), CoveragePattern::Wildcard));
        if !has_constructor {
            // No row in column 0 is a constructor: drop column 0 without domain decomposition!
            let sub_matrix: Vec<Vec<CoveragePatternId>> = matrix.iter().filter(|r| !r.is_empty()).map(|r| r[1..].to_vec()).collect();
            return match useful_internal(ctx, &sub_matrix, &candidate[1..], &subjects[1..], proof, depth + 1) {
                UsefulnessSearch::Useful(tail) => UsefulnessSearch::Useful(prepend_witness(CoverageWitness::Wildcard, tail)),
                other => other,
            };
        }

        // At least one prior row inspected this column. Decompose domain (cached):
        match ctx.decompose_cached(head_subject) {
            DomainDecomposition::Empty => UsefulnessSearch::NotUseful,
            DomainDecomposition::Blocked(b) => UsefulnessSearch::Blocked(b),
            DomainDecomposition::Open => {
                let wildcard_matrix: Vec<Vec<CoveragePatternId>> = matrix
                    .iter()
                    .filter(|r| !r.is_empty() && pattern_has_wildcard(ctx.arena, r[0]))
                    .map(|r| r[1..].to_vec())
                    .collect();
                match useful_internal(ctx, &wildcard_matrix, &candidate[1..], &subjects[1..], proof, depth + 1) {
                    UsefulnessSearch::Useful(tail) => UsefulnessSearch::Useful(prepend_witness(CoverageWitness::Opaque(head_subject.canonical), tail)),
                    other => other,
                }
            }
            DomainDecomposition::Char => useful_char_domain(ctx, matrix, candidate, subjects, proof, depth + 1),
            DomainDecomposition::Int => useful_int_domain(ctx, matrix, candidate, subjects, proof, depth + 1),
            DomainDecomposition::OpenSelector => super::selector_domain::useful_open_selector_domain(ctx, matrix, candidate, subjects, proof, depth + 1),
            DomainDecomposition::ClosedSurface {
                entries,
                rest_entries,
                exclude_reserved_root,
            } => super::selector_domain::useful_closed_surface_domain(
                ctx,
                &entries,
                &rest_entries,
                exclude_reserved_root,
                matrix,
                candidate,
                subjects,
                proof,
                depth + 1,
            ),
            DomainDecomposition::String | DomainDecomposition::Symbol => {
                let wildcard_matrix: Vec<Vec<CoveragePatternId>> = matrix
                    .iter()
                    .filter(|r| !r.is_empty() && pattern_has_wildcard(ctx.arena, r[0]))
                    .map(|r| r[1..].to_vec())
                    .collect();
                match useful_internal(ctx, &wildcard_matrix, &candidate[1..], &subjects[1..], proof, depth + 1) {
                    UsefulnessSearch::Useful(tail) => UsefulnessSearch::Useful(prepend_witness(CoverageWitness::Opaque(head_subject.canonical), tail)),
                    other => other,
                }
            }
            DomainDecomposition::Closed(all_constructors) => {
                useful_closed_constructors(ctx, matrix, candidate, subjects, proof, &all_constructors, head_subject, depth + 1)
            }
            DomainDecomposition::ClosedWithChar(all_constructors) => {
                match useful_closed_constructors(ctx, matrix, candidate, subjects, proof, &all_constructors, head_subject, depth + 1) {
                    UsefulnessSearch::Useful(witness) => UsefulnessSearch::Useful(witness),
                    UsefulnessSearch::Blocked(reason) => UsefulnessSearch::Blocked(reason),
                    UsefulnessSearch::NotUseful => useful_char_domain(ctx, matrix, candidate, subjects, proof, depth + 1),
                }
            }
        }
    } else {
        // Candidate head is a constructor (Variant, Tuple, List):
        let domain = match &head_pat {
            CoveragePattern::Variant { candidates, .. } => {
                ctx.metrics.constructor_decompositions += 1;
                decompose_variant_domain(
                    ctx.declarations,
                    ctx.store,
                    ctx.hierarchy,
                    ctx.rigids,
                    ctx.enum_table,
                    ctx.data_table,
                    head_subject,
                    ctx.control,
                    candidates,
                )
            }
            _ => ctx.decompose_cached(head_subject),
        };
        match domain {
            DomainDecomposition::Empty => UsefulnessSearch::NotUseful,
            DomainDecomposition::Char
            | DomainDecomposition::Int
            | DomainDecomposition::String
            | DomainDecomposition::Symbol
            | DomainDecomposition::OpenSelector
            | DomainDecomposition::ClosedSurface { .. } => UsefulnessSearch::NotUseful,
            DomainDecomposition::Blocked(b) => UsefulnessSearch::Blocked(b),
            DomainDecomposition::Open => {
                let mut wits = Vec::with_capacity(subjects.len());
                wits.push(CoverageWitness::Opaque(head_subject.canonical));
                for subj in &subjects[1..] {
                    wits.push(CoverageWitness::Opaque(subj.canonical));
                }
                UsefulnessSearch::Useful(wits)
            }
            DomainDecomposition::Closed(all_constructors) | DomainDecomposition::ClosedWithChar(all_constructors) => {
                for case in all_constructors.iter() {
                    if !case_matches_pattern(ctx.arena, case, &head_pat) {
                        continue;
                    }
                    if let Err(reason) = charge_search_work(ctx.control) {
                        return UsefulnessSearch::Blocked(reason);
                    }
                    ctx.metrics.matrix_specializations += 1;
                    let spec_matrix = specialize_matrix_for_case_with_context(ctx.arena, matrix, case, ctx.store, ctx.hierarchy, ctx.control);
                    let mut spec_cand = extract_constructor_fields(ctx.arena, &head_pat, case);
                    spec_cand.extend_from_slice(&candidate[1..]);

                    let mut spec_subj = case.fields.to_vec();
                    spec_subj.extend_from_slice(&subjects[1..]);

                    ctx.metrics.proof_merges += 1;
                    let merged_proof = match crate::checker::gadt_proof::merge_branch_proofs(ctx.store, proof, &case.proof) {
                        crate::checker::gadt_proof::ProofMerge::Compatible(p) => p,
                        crate::checker::gadt_proof::ProofMerge::Contradictory => continue,
                        crate::checker::gadt_proof::ProofMerge::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
                    };

                    match useful_internal(ctx, &spec_matrix, &spec_cand, &spec_subj, &merged_proof, depth + 1) {
                        UsefulnessSearch::Useful(mut child_wits) => {
                            if let Err(reason) = charge_search_work(ctx.control) {
                                return UsefulnessSearch::Blocked(reason);
                            }
                            let field_count = case.fields.len().min(child_wits.len());
                            let tail = child_wits.split_off(field_count);
                            let witness = construct_case_witness(ctx.store, case, head_subject, &child_wits);
                            return UsefulnessSearch::Useful(prepend_witness(witness, tail));
                        }
                        UsefulnessSearch::Blocked(b) => return UsefulnessSearch::Blocked(b),
                        UsefulnessSearch::NotUseful => continue,
                    }
                }
                UsefulnessSearch::NotUseful
            }
        }
    }
}

fn narrow_coverage_type(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    control: &CheckerControl,
    subject: crate::types::id::TypeId,
    target: crate::types::id::TypeId,
) -> crate::types::id::TypeId {
    if matches!(
        control.relation(|budget, cancellation| check_subtype_bounded(store, hierarchy, subject, target, budget, cancellation)),
        RelationOutcome::Proven { .. }
    ) {
        return subject;
    }
    if matches!(
        control.relation(|budget, cancellation| check_subtype_bounded(store, hierarchy, target, subject, budget, cancellation)),
        RelationOutcome::Proven { .. }
    ) {
        return target;
    }
    if let TypeData::Union(members) = store.get(subject).clone() {
        let mut overlaps = Vec::new();
        for member in members.iter().copied() {
            if crate::checker::type_test::prove_disjoint(store, hierarchy, member, target) {
                continue;
            }
            let overlap = narrow_coverage_type(store, hierarchy, control, member, target);
            if !overlaps.contains(&overlap) {
                overlaps.push(overlap);
            }
        }
        return if overlaps.is_empty() { store.never() } else { store.union(&overlaps) };
    }
    if crate::checker::type_test::prove_disjoint(store, hierarchy, subject, target) {
        return store.never();
    }
    store.intersection(&[subject, target])
}

fn contains_type_predicate(arena: &CoveragePatternArena, pattern: CoveragePatternId) -> bool {
    match arena.get(pattern) {
        CoveragePattern::TypePredicate { .. } => true,
        CoveragePattern::Or(alternatives) => alternatives.iter().any(|alt| contains_type_predicate(arena, *alt)),
        _ => false,
    }
}

fn type_predicates_are_exact_cases(arena: &CoveragePatternArena, store: &TypeStore, pattern: CoveragePatternId) -> bool {
    match arena.get(pattern) {
        CoveragePattern::TypePredicate { target, inner } => {
            matches!(store.get(*target), TypeData::ExactCase { .. }) && type_predicates_are_exact_cases(arena, store, *inner)
        }
        CoveragePattern::Or(alternatives) => alternatives.iter().all(|alt| type_predicates_are_exact_cases(arena, store, *alt)),
        _ => true,
    }
}

fn type_predicate_covers_subject(
    arena: &CoveragePatternArena,
    pattern: CoveragePatternId,
    subject: crate::types::id::TypeId,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    control: &CheckerControl,
) -> bool {
    match arena.get(pattern) {
        CoveragePattern::TypePredicate { target, inner } => {
            matches!(arena.get(*inner), CoveragePattern::Wildcard)
                && matches!(
                    control.relation(|budget, cancellation| check_subtype_bounded(store, hierarchy, subject, *target, budget, cancellation)),
                    RelationOutcome::Proven { .. }
                )
        }
        CoveragePattern::Or(alternatives) => alternatives
            .iter()
            .any(|alt| type_predicate_covers_subject(arena, *alt, subject, store, hierarchy, control)),
        _ => false,
    }
}

fn scalar_pattern_may_match(
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    control: &CheckerControl,
    subject: &CoverageSubject,
    scalar_decl: &crate::identity::DeclarationId,
) -> Result<bool, BlockReason> {
    let Some(scalar_type) = declarations.get(scalar_decl).map(|info| info.form) else {
        return Err(BlockReason::ReflectionBoundary);
    };

    let relation = control.relation(|budget, cancellation| check_subtype_bounded(store, hierarchy, scalar_type, subject.canonical, budget, cancellation));
    match relation {
        RelationOutcome::Proven { .. } => Ok(true),
        RelationOutcome::Blocked(reason) => Err(reason),
        RelationOutcome::Cancelled => Err(BlockReason::UnknownType(UnknownReason::InferenceCancelled)),
        RelationOutcome::BudgetExceeded(report) => Err(BlockReason::BudgetExceeded(report)),
        RelationOutcome::DynamicBoundary(_) | RelationOutcome::InternalFailure(_) => Err(BlockReason::ReflectionBoundary),
        RelationOutcome::Refuted(RelationFailure::CycleDetected { .. } | RelationFailure::DepthExceeded | RelationFailure::Custom(_)) => {
            Err(BlockReason::ReflectionBoundary)
        }
        RelationOutcome::Refuted(_) => {
            if subject.contains_local_rigids()
                || matches!(
                    store.get(subject.canonical),
                    TypeData::Parameter(_) | TypeData::SelfType(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)
                )
            {
                Err(BlockReason::ReflectionBoundary)
            } else {
                Ok(false)
            }
        }
    }
}

fn char_pattern_may_match(
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    control: &CheckerControl,
    subject: &CoverageSubject,
) -> Result<bool, BlockReason> {
    scalar_pattern_may_match(
        declarations,
        store,
        hierarchy,
        control,
        subject,
        &crate::core_surface::CoreDeclarationIds::default().char_,
    )
}

fn char_interval_witness(interval: super::intervals::CharInterval) -> CoverageWitness {
    match (
        super::intervals::ord_to_scalar(interval.lo_ord),
        super::intervals::ord_to_scalar(interval.hi_ord),
    ) {
        (Some(lo), Some(hi)) if lo == hi => CoverageWitness::Char(lo),
        (Some(lo), Some(hi)) => CoverageWitness::CharRange { lo, hi },
        _ => CoverageWitness::Char('\0'),
    }
}

fn int_interval_witness(interval: &super::intervals::IntInterval) -> CoverageWitness {
    match (&interval.lo, &interval.hi) {
        (super::intervals::IntLower::Included(lo), super::intervals::IntUpper::Included(hi)) if lo == hi => {
            CoverageWitness::Int(crate::scalar::StaticInt::new(lo.clone()))
        }
        _ => CoverageWitness::IntRange {
            lo: match &interval.lo {
                super::intervals::IntLower::NegInf => None,
                super::intervals::IntLower::Included(v) => Some(crate::scalar::StaticInt::new(v.clone())),
            },
            hi: match &interval.hi {
                super::intervals::IntUpper::Included(v) => Some(crate::scalar::StaticInt::new(v.clone())),
                super::intervals::IntUpper::PosInf => None,
            },
        },
    }
}

fn char_intervals_in_matrix(
    arena: &CoveragePatternArena,
    matrix: &[Vec<CoveragePatternId>],
    control: &CheckerControl,
) -> Result<Vec<super::intervals::CharInterval>, BlockReason> {
    fn collect(
        arena: &CoveragePatternArena,
        pattern: CoveragePatternId,
        intervals: &mut Vec<super::intervals::CharInterval>,
        control: &CheckerControl,
    ) -> Result<(), BlockReason> {
        charge_search_work(control)?;
        match arena.get(pattern) {
            CoveragePattern::Char(value) => {
                if let Some(iv) = super::intervals::CharInterval::from_bounds(Some(*value), Some(*value), true) {
                    intervals.push(iv);
                }
            }
            CoveragePattern::CharRange(interval) => intervals.push(*interval),
            CoveragePattern::Or(alternatives) => {
                for alternative in alternatives.iter() {
                    collect(arena, *alternative, intervals, control)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    let mut intervals = Vec::new();
    for row in matrix {
        if let Some(head) = row.first() {
            collect(arena, *head, &mut intervals, control)?;
        }
    }
    Ok(intervals)
}

fn int_intervals_in_matrix(
    arena: &CoveragePatternArena,
    matrix: &[Vec<CoveragePatternId>],
    control: &CheckerControl,
) -> Result<Vec<super::intervals::IntInterval>, BlockReason> {
    fn collect(
        arena: &CoveragePatternArena,
        pattern: CoveragePatternId,
        intervals: &mut Vec<super::intervals::IntInterval>,
        control: &CheckerControl,
    ) -> Result<(), BlockReason> {
        charge_search_work(control)?;
        match arena.get(pattern) {
            CoveragePattern::Int(value) => {
                if let Some(iv) = super::intervals::IntInterval::from_bounds(Some(value.clone()), Some(value.clone()), true) {
                    intervals.push(iv);
                }
            }
            CoveragePattern::IntRange(interval) => intervals.push(interval.clone()),
            CoveragePattern::Or(alternatives) => {
                for alternative in alternatives.iter() {
                    collect(arena, *alternative, intervals, control)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    let mut intervals = Vec::new();
    for row in matrix {
        if let Some(head) = row.first() {
            collect(arena, *head, &mut intervals, control)?;
        }
    }
    Ok(intervals)
}

fn specialize_matrix_for_char_interval(
    arena: &CoveragePatternArena,
    matrix: &[Vec<CoveragePatternId>],
    interval: super::intervals::CharInterval,
) -> Vec<Vec<CoveragePatternId>> {
    fn add_matching(
        arena: &CoveragePatternArena,
        pattern: CoveragePatternId,
        interval: super::intervals::CharInterval,
        suffix: &[CoveragePatternId],
        output: &mut Vec<Vec<CoveragePatternId>>,
    ) {
        match arena.get(pattern) {
            CoveragePattern::Wildcard => output.push(suffix.to_vec()),
            CoveragePattern::Char(ch) => {
                if let Some(iv) = super::intervals::CharInterval::from_bounds(Some(*ch), Some(*ch), true)
                    && iv.contains(&interval)
                {
                    output.push(suffix.to_vec());
                }
            }
            CoveragePattern::CharRange(candidate) if candidate.contains(&interval) => output.push(suffix.to_vec()),
            CoveragePattern::Or(alternatives) => {
                for alt in alternatives.iter() {
                    add_matching(arena, *alt, interval, suffix, output);
                }
            }
            _ => {}
        }
    }

    let mut specialized = Vec::new();
    for row in matrix {
        if let Some((&head, suffix)) = row.split_first() {
            add_matching(arena, head, interval, suffix, &mut specialized);
        }
    }
    specialized
}

fn specialize_matrix_for_int_interval(
    arena: &CoveragePatternArena,
    matrix: &[Vec<CoveragePatternId>],
    interval: &super::intervals::IntInterval,
) -> Vec<Vec<CoveragePatternId>> {
    fn add_matching(
        arena: &CoveragePatternArena,
        pattern: CoveragePatternId,
        interval: &super::intervals::IntInterval,
        suffix: &[CoveragePatternId],
        output: &mut Vec<Vec<CoveragePatternId>>,
    ) {
        match arena.get(pattern) {
            CoveragePattern::Wildcard => output.push(suffix.to_vec()),
            CoveragePattern::Int(v) => {
                if let Some(iv) = super::intervals::IntInterval::from_bounds(Some(v.clone()), Some(v.clone()), true)
                    && iv.contains(interval)
                {
                    output.push(suffix.to_vec());
                }
            }
            CoveragePattern::IntRange(candidate) if candidate.contains(interval) => output.push(suffix.to_vec()),
            CoveragePattern::Or(alternatives) => {
                for alt in alternatives.iter() {
                    add_matching(arena, *alt, interval, suffix, output);
                }
            }
            _ => {}
        }
    }

    let mut specialized = Vec::new();
    for row in matrix {
        if let Some((&head, suffix)) = row.split_first() {
            add_matching(arena, head, interval, suffix, &mut specialized);
        }
    }
    specialized
}

fn specialize_matrix_for_string_value(arena: &CoveragePatternArena, matrix: &[Vec<CoveragePatternId>], value: &str) -> Vec<Vec<CoveragePatternId>> {
    fn add_matching(
        arena: &CoveragePatternArena,
        pattern: CoveragePatternId,
        value: &str,
        suffix: &[CoveragePatternId],
        output: &mut Vec<Vec<CoveragePatternId>>,
    ) {
        match arena.get(pattern) {
            CoveragePattern::Wildcard => output.push(suffix.to_vec()),
            CoveragePattern::String(candidate) if candidate.as_ref() == value => output.push(suffix.to_vec()),
            CoveragePattern::Or(alternatives) => {
                for alt in alternatives.iter() {
                    add_matching(arena, *alt, value, suffix, output);
                }
            }
            _ => {}
        }
    }

    let mut specialized = Vec::new();
    for row in matrix {
        if let Some((&head, suffix)) = row.split_first() {
            add_matching(arena, head, value, suffix, &mut specialized);
        }
    }
    specialized
}

fn specialize_matrix_for_symbol_value(arena: &CoveragePatternArena, matrix: &[Vec<CoveragePatternId>], value: &str) -> Vec<Vec<CoveragePatternId>> {
    fn add_matching(
        arena: &CoveragePatternArena,
        pattern: CoveragePatternId,
        value: &str,
        suffix: &[CoveragePatternId],
        output: &mut Vec<Vec<CoveragePatternId>>,
    ) {
        match arena.get(pattern) {
            CoveragePattern::Wildcard => output.push(suffix.to_vec()),
            CoveragePattern::Symbol(candidate) if candidate.as_ref() == value => output.push(suffix.to_vec()),
            CoveragePattern::Or(alternatives) => {
                for alt in alternatives.iter() {
                    add_matching(arena, *alt, value, suffix, output);
                }
            }
            _ => {}
        }
    }

    let mut specialized = Vec::new();
    for row in matrix {
        if let Some((&head, suffix)) = row.split_first() {
            add_matching(arena, head, value, suffix, &mut specialized);
        }
    }
    specialized
}

fn useful_char_candidate(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    cand_interval: &super::intervals::CharInterval,
    depth: usize,
) -> UsefulnessSearch {
    let mut intervals = match char_intervals_in_matrix(ctx.arena, matrix, ctx.control) {
        Ok(ivs) => ivs,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    intervals.push(*cand_interval);
    let parts = match super::intervals::char_partition(intervals.iter(), || charge_search_work(ctx.control)) {
        Ok(parts) => parts,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    for part in parts {
        if !cand_interval.contains(&part) {
            continue;
        }
        let specialized = specialize_matrix_for_char_interval(ctx.arena, matrix, part);
        match useful_internal(ctx, &specialized, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => return UsefulnessSearch::Useful(prepend_witness(char_interval_witness(part), tail)),
            UsefulnessSearch::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
            UsefulnessSearch::NotUseful => {}
        }
    }
    UsefulnessSearch::NotUseful
}

fn useful_char_domain(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    depth: usize,
) -> UsefulnessSearch {
    if candidate.len() == 1 && subjects.len() == 1 && matrix.iter().any(|row| row.first().is_some_and(|head| pattern_has_wildcard(ctx.arena, *head))) {
        return UsefulnessSearch::NotUseful;
    }
    let intervals = match char_intervals_in_matrix(ctx.arena, matrix, ctx.control) {
        Ok(ivs) => ivs,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    let parts = match super::intervals::char_partition(intervals.iter(), || charge_search_work(ctx.control)) {
        Ok(parts) => parts,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    for part in parts {
        let specialized = specialize_matrix_for_char_interval(ctx.arena, matrix, part);
        match useful_internal(ctx, &specialized, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => return UsefulnessSearch::Useful(prepend_witness(char_interval_witness(part), tail)),
            UsefulnessSearch::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
            UsefulnessSearch::NotUseful => {}
        }
    }
    UsefulnessSearch::NotUseful
}

fn useful_int_candidate(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    cand_interval: &super::intervals::IntInterval,
    depth: usize,
) -> UsefulnessSearch {
    let mut intervals = match int_intervals_in_matrix(ctx.arena, matrix, ctx.control) {
        Ok(ivs) => ivs,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    intervals.push(cand_interval.clone());
    let parts = match super::intervals::int_partition(intervals.iter(), || charge_search_work(ctx.control)) {
        Ok(parts) => parts,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    for part in parts {
        if !cand_interval.contains(&part) {
            continue;
        }
        let specialized = specialize_matrix_for_int_interval(ctx.arena, matrix, &part);
        match useful_internal(ctx, &specialized, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => return UsefulnessSearch::Useful(prepend_witness(int_interval_witness(&part), tail)),
            UsefulnessSearch::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
            UsefulnessSearch::NotUseful => {}
        }
    }
    UsefulnessSearch::NotUseful
}

fn useful_int_domain(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    depth: usize,
) -> UsefulnessSearch {
    if candidate.len() == 1 && subjects.len() == 1 && matrix.iter().any(|row| row.first().is_some_and(|head| pattern_has_wildcard(ctx.arena, *head))) {
        return UsefulnessSearch::NotUseful;
    }
    let intervals = match int_intervals_in_matrix(ctx.arena, matrix, ctx.control) {
        Ok(ivs) => ivs,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    let parts = match super::intervals::int_partition(intervals.iter(), || charge_search_work(ctx.control)) {
        Ok(parts) => parts,
        Err(reason) => return UsefulnessSearch::Blocked(reason),
    };
    for part in parts {
        let specialized = specialize_matrix_for_int_interval(ctx.arena, matrix, &part);
        match useful_internal(ctx, &specialized, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => return UsefulnessSearch::Useful(prepend_witness(int_interval_witness(&part), tail)),
            UsefulnessSearch::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
            UsefulnessSearch::NotUseful => {}
        }
    }
    UsefulnessSearch::NotUseful
}

#[allow(clippy::too_many_arguments)]
fn useful_closed_case(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    case: &ConstructorCase,
    head_subject: &CoverageSubject,
    depth: usize,
) -> UsefulnessSearch {
    if let Err(reason) = charge_search_work(ctx.control) {
        return UsefulnessSearch::Blocked(reason);
    }
    ctx.metrics.matrix_specializations += 1;
    let spec_matrix = specialize_matrix_for_case_with_context(ctx.arena, matrix, case, ctx.store, ctx.hierarchy, ctx.control);
    let mut spec_cand = vec![ctx.arena.wildcard(); case.fields.len()];
    spec_cand.extend_from_slice(&candidate[1..]);

    let mut spec_subj = case.fields.to_vec();
    spec_subj.extend_from_slice(&subjects[1..]);

    ctx.metrics.proof_merges += 1;
    let merged_proof = match crate::checker::gadt_proof::merge_branch_proofs(ctx.store, proof, &case.proof) {
        crate::checker::gadt_proof::ProofMerge::Compatible(p) => p,
        crate::checker::gadt_proof::ProofMerge::Contradictory => return UsefulnessSearch::NotUseful,
        crate::checker::gadt_proof::ProofMerge::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
    };

    match useful_internal(ctx, &spec_matrix, &spec_cand, &spec_subj, &merged_proof, depth + 1) {
        UsefulnessSearch::Useful(mut child_wits) => {
            if let Err(reason) = charge_search_work(ctx.control) {
                return UsefulnessSearch::Blocked(reason);
            }
            let field_count = case.fields.len().min(child_wits.len());
            let tail = child_wits.split_off(field_count);
            let witness = construct_case_witness(ctx.store, case, head_subject, &child_wits);
            UsefulnessSearch::Useful(prepend_witness(witness, tail))
        }
        UsefulnessSearch::Blocked(reason) => UsefulnessSearch::Blocked(reason),
        UsefulnessSearch::NotUseful => UsefulnessSearch::NotUseful,
    }
}

#[allow(clippy::too_many_arguments)]
fn useful_closed_constructors(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    cases: &[ConstructorCase],
    head_subject: &CoverageSubject,
    depth: usize,
) -> UsefulnessSearch {
    for case in cases {
        match useful_closed_case(ctx, matrix, candidate, subjects, proof, case, head_subject, depth) {
            UsefulnessSearch::Useful(wits) => return UsefulnessSearch::Useful(wits),
            UsefulnessSearch::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
            UsefulnessSearch::NotUseful => {}
        }
    }
    UsefulnessSearch::NotUseful
}

fn pattern_has_wildcard(arena: &CoveragePatternArena, pattern: CoveragePatternId) -> bool {
    match arena.get(pattern) {
        CoveragePattern::Wildcard => true,
        CoveragePattern::Or(alternatives) => alternatives.iter().any(|alternative| pattern_has_wildcard(arena, *alternative)),
        _ => false,
    }
}

pub(super) fn charge_search_work(control: &CheckerControl) -> Result<(), BlockReason> {
    if control.is_cancelled() {
        return Err(BlockReason::UnknownType(UnknownReason::InferenceCancelled));
    }
    control.charge_step().map_err(BlockReason::BudgetExceeded)
}

fn contains_record_pattern(arena: &CoveragePatternArena, id: CoveragePatternId) -> bool {
    match arena.get(id) {
        CoveragePattern::Record { .. } => true,
        CoveragePattern::Or(alts) => alts.iter().any(|&a| contains_record_pattern(arena, a)),
        _ => false,
    }
}

fn case_matches_pattern(arena: &CoveragePatternArena, case: &ConstructorCase, pat: &CoveragePattern) -> bool {
    match (pat, &case.head) {
        (CoveragePattern::Wildcard, _) => true,
        (CoveragePattern::Impossible, _) => false,
        (CoveragePattern::Bool(value), ConstructorHead::Variant(vid)) => {
            let bool_decl = crate::core_surface::CoreDeclarationIds::default().bool_;
            let target = if *value { "True" } else { "False" };
            vid.owner == bool_decl && matches!(&vid.selector.base, telos_common::selector::SelectorBase::Named(n) if n == target)
        }
        (CoveragePattern::Variant { candidates, .. }, ConstructorHead::Variant(vid)) => candidates.contains(vid),
        (CoveragePattern::Tuple(fields), ConstructorHead::Tuple { arity, .. }) => fields.len() == *arity,
        (CoveragePattern::TupleOpen(fields), ConstructorHead::Tuple { arity, .. }) => fields.iter().all(|(idx, _)| *idx < *arity),
        (CoveragePattern::TupleLabeled { positional, labeled, open }, ConstructorHead::Tuple { labels, .. }) => {
            let pos_count = labels.iter().filter(|l| l.is_none()).count();
            let case_labels: Vec<&str> = labels.iter().filter_map(|l| l.as_deref()).collect();
            let pos_ok = if *open {
                positional.len() <= pos_count
            } else {
                positional.len() == pos_count
            };
            let lab_ok = if *open {
                labeled.len() <= case_labels.len() && labeled.iter().zip(case_labels.iter()).all(|((a, _), b)| a.as_ref() == *b)
            } else {
                labeled.len() == case_labels.len() && labeled.iter().zip(case_labels.iter()).all(|((a, _), b)| a.as_ref() == *b)
            };
            pos_ok && lab_ok
        }
        (CoveragePattern::Product { ty, .. }, ConstructorHead::Product { ty: domain }) => ty == domain,
        (CoveragePattern::List { prefix, rest: Some(r) }, _) if prefix.is_empty() => case_matches_pattern(arena, case, arena.get(*r)),
        (CoveragePattern::List { prefix, rest }, ConstructorHead::ListNil) => prefix.is_empty() && rest.is_none(),
        (CoveragePattern::List { prefix, rest }, ConstructorHead::ListCons) => !prefix.is_empty() || rest.is_some(),
        (CoveragePattern::MapEmpty, ConstructorHead::MapEmpty) => true,
        (CoveragePattern::MapAny, ConstructorHead::MapEmpty | ConstructorHead::MapNonEmpty) => true,
        (CoveragePattern::MapSubset { .. }, _) => false,
        (CoveragePattern::Or(alts), _) => alts.iter().any(|alt| case_matches_pattern(arena, case, arena.get(*alt))),
        _ => false,
    }
}

fn extract_constructor_fields(arena: &mut CoveragePatternArena, pat: &CoveragePattern, case: &ConstructorCase) -> Vec<CoveragePatternId> {
    match pat.clone() {
        CoveragePattern::Variant { fields, .. } => {
            let mut f = fields.to_vec();
            if f.len() < case.fields.len() {
                f.resize(case.fields.len(), arena.wildcard());
            } else if f.len() > case.fields.len() {
                f.truncate(case.fields.len());
            }
            f
        }
        CoveragePattern::Tuple(fields) | CoveragePattern::TupleOpen(fields) | CoveragePattern::Product { fields, .. } => {
            let mut positional = vec![arena.wildcard(); case.fields.len()];
            for (index, pattern) in fields {
                if let Some(slot) = positional.get_mut(index) {
                    *slot = pattern;
                }
            }
            positional
        }
        CoveragePattern::TupleLabeled {
            positional: pos_pats,
            labeled: lab_pats,
            ..
        } => {
            let mut result = vec![arena.wildcard(); case.fields.len()];
            if let ConstructorHead::Tuple { labels, .. } = &case.head {
                let mut p_idx = 0usize;
                for (slot_idx, label_opt) in labels.iter().enumerate() {
                    if let Some(label) = label_opt {
                        if let Some((_, pat)) = lab_pats.iter().find(|(l, _)| l == label) {
                            result[slot_idx] = *pat;
                        }
                    } else if let Some(&pat) = pos_pats.get(p_idx) {
                        result[slot_idx] = pat;
                        p_idx += 1;
                    }
                }
            }
            result
        }
        CoveragePattern::List { prefix, rest } => {
            match &case.head {
                ConstructorHead::ListNil => Vec::new(),
                ConstructorHead::ListCons => {
                    let head = if !prefix.is_empty() { prefix[0] } else { arena.wildcard() };
                    let tail = if prefix.len() > 1 {
                        // remaining prefix
                        arena.alloc(CoveragePattern::List {
                            prefix: prefix[1..].to_vec().into_boxed_slice(),
                            rest,
                        })
                    } else if let Some(r) = rest {
                        r
                    } else {
                        arena.alloc(CoveragePattern::List {
                            prefix: Box::new([]),
                            rest: None,
                        })
                    };
                    vec![head, tail]
                }
                _ => vec![arena.wildcard(); case.fields.len()],
            }
        }
        CoveragePattern::Wildcard => vec![arena.wildcard(); case.fields.len()],
        CoveragePattern::Or(alts) => {
            for alt in alts.iter() {
                let alt_pat = arena.get(*alt).clone();
                if case_matches_pattern(arena, case, &alt_pat) {
                    return extract_constructor_fields(arena, &alt_pat, case);
                }
            }
            vec![arena.wildcard(); case.fields.len()]
        }
        _ => vec![arena.wildcard(); case.fields.len()],
    }
}

fn specialize_matrix_for_case_with_context(
    arena: &mut CoveragePatternArena,
    matrix: &[Vec<CoveragePatternId>],
    case: &ConstructorCase,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    control: &CheckerControl,
) -> Vec<Vec<CoveragePatternId>> {
    let mut specialized = Vec::with_capacity(matrix.len());
    let matches_case =
        |arena: &CoveragePatternArena, pat: &CoveragePattern, store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, control: &CheckerControl| -> bool {
            if case_matches_pattern(arena, case, pat) {
                return true;
            }
            if let CoveragePattern::TypePredicate { target, inner } = pat
                && let Some(case_ty) = case.exact_case
            {
                if crate::checker::type_test::prove_disjoint(store, hierarchy, case_ty, *target) {
                    return false;
                }
                if !matches!(
                    control.relation(|budget, cancellation| check_subtype_bounded(store, hierarchy, case_ty, *target, budget, cancellation)),
                    RelationOutcome::Proven { .. }
                ) {
                    return false;
                }
                return matches!(arena.get(*inner), CoveragePattern::Wildcard) || case_matches_pattern(arena, case, arena.get(*inner));
            }
            false
        };
    for row in matrix {
        if row.is_empty() {
            continue;
        }
        let head_id = row[0];
        let head_pat = arena.get(head_id).clone();

        if let CoveragePattern::Or(alts) = &head_pat {
            for alt in alts.iter() {
                let alt_pat = arena.get(*alt).clone();
                if matches_case(arena, &alt_pat, store, hierarchy, control) {
                    let effective = match &alt_pat {
                        CoveragePattern::TypePredicate { inner, .. } => arena.get(*inner).clone(),
                        other => other.clone(),
                    };
                    let mut new_row = extract_constructor_fields(arena, &effective, case);
                    new_row.extend_from_slice(&row[1..]);
                    specialized.push(new_row);
                }
            }
            continue;
        }

        if matches_case(arena, &head_pat, store, hierarchy, control) {
            let effective = match &head_pat {
                CoveragePattern::TypePredicate { inner, .. } => arena.get(*inner).clone(),
                other => other.clone(),
            };
            let mut new_row = extract_constructor_fields(arena, &effective, case);
            new_row.extend_from_slice(&row[1..]);
            specialized.push(new_row);
        }
    }
    specialized
}

fn construct_case_witness(store: &TypeStore, case: &ConstructorCase, subject: &CoverageSubject, field_witnesses: &[CoverageWitness]) -> CoverageWitness {
    let build_fields = || -> Box<[CoverageWitness]> {
        case.fields
            .iter()
            .enumerate()
            .map(|(idx, f)| field_witnesses.get(idx).cloned().unwrap_or(CoverageWitness::Opaque(f.canonical)))
            .collect::<Vec<_>>()
            .into_boxed_slice()
    };
    match &case.head {
        ConstructorHead::Variant(vid) => CoverageWitness::Variant {
            variant: vid.clone(),
            exact_case: case.exact_case.unwrap_or(subject.canonical),
            fields: build_fields(),
        },
        ConstructorHead::Tuple { labels, .. } => {
            let all_fields = build_fields();
            let mut positional = Vec::new();
            let mut labeled = Vec::new();
            for (idx, w) in all_fields.into_vec().into_iter().enumerate() {
                if let Some(Some(label)) = labels.get(idx) {
                    labeled.push((label.clone(), w));
                } else {
                    positional.push(w);
                }
            }
            CoverageWitness::Tuple {
                positional: positional.into_boxed_slice(),
                pos_open: false,
                labeled: labeled.into_boxed_slice(),
                lab_open: false,
            }
        }
        ConstructorHead::Product { ty } => {
            if let Some(owner) = store.nominal_origin_declaration(*ty) {
                let indexed: Box<[(usize, CoverageWitness)]> = build_fields().into_vec().into_iter().enumerate().collect();
                CoverageWitness::Product {
                    owner: owner.clone(),
                    ty: *ty,
                    fields: indexed,
                }
            } else {
                CoverageWitness::Opaque(*ty)
            }
        }
        ConstructorHead::ListNil => CoverageWitness::Sequence {
            elements: Box::new([]),
            open_tail: false,
        },
        ConstructorHead::ListCons => {
            let head_wit = field_witnesses.first().cloned().unwrap_or(CoverageWitness::Wildcard);
            match field_witnesses.get(1) {
                Some(CoverageWitness::Sequence { elements, open_tail }) => {
                    let mut elems = Vec::with_capacity(1 + elements.len());
                    elems.push(head_wit);
                    elems.extend(elements.iter().cloned());
                    CoverageWitness::Sequence {
                        elements: elems.into_boxed_slice(),
                        open_tail: *open_tail,
                    }
                }
                _ => CoverageWitness::Sequence {
                    elements: Box::new([head_wit]),
                    open_tail: true,
                },
            }
        }
        ConstructorHead::MapEmpty => CoverageWitness::MapEmpty,
        ConstructorHead::MapNonEmpty => CoverageWitness::MapNonEmpty,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::budget::{CancellationToken, QueryBudget};
    use crate::declarations::bootstrap_universe_declarations;
    use crate::types::id::TypeId;
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::rigid::RigidArena;
    use crate::types::store::TypeStore;

    #[test]
    fn first_blocked_state_is_sticky_and_distinct_from_known_opaque() {
        let reason = BlockReason::RecursiveFixpoint;
        let mut engine = CoverageEngine::new(CoverageSubject::canonical(TypeId(0)), CheckerControl::default());
        assert_eq!(
            engine.classify_in_domain(UsefulnessSearch::Blocked(reason.clone())),
            Some(PatternUsefulness::Useful)
        );
        engine.mark_blocked_for_test(BlockReason::ReflectionBoundary);

        assert_eq!(engine.blocked_reason(), Some(&reason));

        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let hierarchy = MapTypeHierarchy::new();
        let mut rigids = RigidArena::new();
        assert_eq!(
            engine.summarize_residual(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            PatternSpaceSummary::Blocked(reason.clone())
        );
        assert_eq!(
            engine.finalize_exhaustiveness(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            ExhaustivenessResult::Blocked(reason)
        );
    }

    #[test]
    fn shared_control_budget_and_cancellation_fail_closed() {
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let hierarchy = MapTypeHierarchy::new();
        let mut rigids = RigidArena::new();
        let token = CancellationToken::new();
        let control = CheckerControl::new(QueryBudget::new(1), &token);
        let mut engine = CoverageEngine::new(CoverageSubject::canonical(store.unit()), control);
        let wildcard = engine.arena_mut().wildcard();

        assert_eq!(
            engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, wildcard),
            PatternUsefulness::Useful
        );
        assert!(engine.metrics().witness_states > 0);
        assert!(engine.metrics().inhabitation_iterations > 0);
        assert!(matches!(
            engine.finalize_exhaustiveness(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            ExhaustivenessResult::Blocked(BlockReason::BudgetExceeded(_))
        ));

        let cancel = CancellationToken::new();
        cancel.cancel();
        let control = CheckerControl::new(QueryBudget::default(), &cancel);
        let mut engine = CoverageEngine::new(CoverageSubject::canonical(store.unit()), control);
        let wildcard = engine.arena_mut().wildcard();
        assert_eq!(
            engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, wildcard),
            PatternUsefulness::Useful
        );
        assert!(matches!(
            engine.finalize_exhaustiveness(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            ExhaustivenessResult::Blocked(BlockReason::UnknownType(UnknownReason::InferenceCancelled))
        ));
    }

    #[test]
    fn char_range_surrogate_gap_and_bigint_exhaustiveness() {
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let hierarchy = MapTypeHierarchy::new();
        let mut rigids = RigidArena::new();

        // Char: U+0000..=U+D7FF and U+E000..=U+10FFFF cover all Unicode scalars with no gap.
        let char_ty = declarations.get(&crate::core_surface::CoreDeclarationIds::default().char_).unwrap().form;
        let mut char_engine = CoverageEngine::new(CoverageSubject::canonical(char_ty), CheckerControl::default());
        let lo = super::super::intervals::CharInterval::from_bounds(Some('\u{0}'), Some('\u{D7FF}'), true).unwrap();
        let hi = super::super::intervals::CharInterval::from_bounds(Some('\u{E000}'), Some('\u{10FFFF}'), true).unwrap();
        let lo_pat = char_engine.arena_mut().alloc(CoveragePattern::CharRange(lo));
        let hi_pat = char_engine.arena_mut().alloc(CoveragePattern::CharRange(hi));
        assert_eq!(
            char_engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, lo_pat),
            PatternUsefulness::Useful
        );
        char_engine.commit_arm(lo_pat);
        assert_eq!(
            char_engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, hi_pat),
            PatternUsefulness::Useful
        );
        char_engine.commit_arm(hi_pat);
        assert_eq!(
            char_engine.finalize_exhaustiveness(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            ExhaustivenessResult::Proven
        );

        // Int: ..0, 0, 1.. covers all arbitrary-precision Ints with no gap.
        let int_ty = declarations.get(&crate::core_surface::CoreDeclarationIds::default().int).unwrap().form;
        let mut int_engine = CoverageEngine::new(CoverageSubject::canonical(int_ty), CheckerControl::default());
        let neg = super::super::intervals::IntInterval::from_bounds(None, Some(0.into()), false).unwrap();
        let pos = super::super::intervals::IntInterval::from_bounds(Some(1.into()), None, true).unwrap();
        let neg_pat = int_engine.arena_mut().alloc(CoveragePattern::IntRange(neg));
        let zero_pat = int_engine.arena_mut().alloc(CoveragePattern::Int(0.into()));
        let pos_pat = int_engine.arena_mut().alloc(CoveragePattern::IntRange(pos));
        assert_eq!(
            int_engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, neg_pat),
            PatternUsefulness::Useful
        );
        int_engine.commit_arm(neg_pat);
        assert_eq!(
            int_engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, pos_pat),
            PatternUsefulness::Useful
        );
        int_engine.commit_arm(pos_pat);
        assert_eq!(
            int_engine.finalize_exhaustiveness(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            ExhaustivenessResult::Missing(Box::new([CoverageWitness::Int(crate::scalar::StaticInt::Small(0))]))
        );
        assert_eq!(
            int_engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, zero_pat),
            PatternUsefulness::Useful
        );
        int_engine.commit_arm(zero_pat);
        assert_eq!(
            int_engine.finalize_exhaustiveness(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            ExhaustivenessResult::Proven
        );
        // Duplicate normalized 0 is Redundant.
        let zero_dup = int_engine.arena_mut().alloc(CoveragePattern::Int(0.into()));
        assert_eq!(
            int_engine.classify_arm(&declarations, &mut store, &hierarchy, &mut rigids, None, None, zero_dup),
            PatternUsefulness::Redundant
        );
    }

    #[test]
    fn blocked_state_stays_sticky_even_with_trailing_wildcard() {
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let hierarchy = MapTypeHierarchy::new();
        let mut rigids = RigidArena::new();
        let mut engine = CoverageEngine::new(CoverageSubject::canonical(store.unit()), CheckerControl::default());
        let reason = BlockReason::RecursiveFixpoint;
        engine.retain_blocked(reason.clone());
        let wildcard = engine.arena_mut().wildcard();
        engine.commit_arm(wildcard);
        assert_eq!(
            engine.finalize_exhaustiveness(&declarations, &mut store, &hierarchy, &mut rigids, None, None),
            ExhaustivenessResult::Blocked(reason)
        );
    }

    #[test]
    fn depth_limit_exceeded_returns_blocked_type_depth() {
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let hierarchy = MapTypeHierarchy::new();
        let mut rigids = RigidArena::new();
        let token = CancellationToken::new();
        let budget = QueryBudget {
            max_type_depth: 0,
            ..Default::default()
        };
        let control = CheckerControl::new(budget, &token);
        let mut engine = CoverageEngine::new(CoverageSubject::canonical(store.unit()), control);
        let wildcard = engine.arena_mut().wildcard();
        let mut domain_cache = HashMap::new();
        let mut ctx = CoverageEvalCtx {
            declarations: &declarations,
            store: &mut store,
            hierarchy: &hierarchy,
            rigids: &mut rigids,
            enum_table: None,
            data_table: None,
            arena: &mut engine.arena,
            control: &engine.control,
            metrics: &mut engine.metrics,
            domain_cache: &mut domain_cache,
        };
        let search = useful_internal(
            &mut ctx,
            &[],
            &[wildcard],
            std::slice::from_ref(&engine.root),
            &BranchProofEnvironment::default(),
            1,
        );
        assert!(matches!(
            search,
            UsefulnessSearch::Blocked(BlockReason::BudgetExceeded(report)) if report.kind == crate::types::outcome::BudgetKind::TypeDepth
        ));
    }

    #[test]
    fn live_matrix_or_alternative_covered_by_prior_arm_is_redundant() {
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let hierarchy = MapTypeHierarchy::new();
        let mut rigids = RigidArena::new();
        let mut engine = CoverageEngine::new(CoverageSubject::canonical(store.unit()), CheckerControl::default());
        let w1 = engine.arena_mut().wildcard();
        engine.commit_arm(w1);
        let alt1 = engine.arena_mut().wildcard();
        let alt2 = engine.arena_mut().wildcard();
        let results = engine.check_arm_or_alternatives(&declarations, &mut store, &hierarchy, &mut rigids, None, None, &[alt1, alt2]);
        assert_eq!(results, vec![PatternUsefulness::Redundant, PatternUsefulness::Redundant]);
    }
}
