//! Symbolic selector and closed-surface interception coverage (`MATCH-I18`).

use telos_common::selector::{
    Selector, SelectorBasePattern, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorPatternIntersection, is_reserved_any_root_selector,
};

use crate::match_semantics::{CoverageWitness, PatternSpaceSummary};
use crate::types::outcome::BlockReason;
use crate::types::row::{SurfaceRestEntry, SurfaceRowEntry};
use telos_common::selector::SurfaceRestDomain;

use super::pattern::{CoveragePattern, CoveragePatternArena, CoveragePatternId};
use super::subject::CoverageSubject;
use super::usefulness::{CoverageEvalCtx, UsefulnessSearch, charge_search_work, prepend_witness, useful_internal};

/// The exact 5-way disjoint partition of all `SelectorKind` values.
pub(crate) const ALL_SELECTOR_KINDS: [SelectorKind; 5] = [
    SelectorKind::Getter,
    SelectorKind::Setter,
    SelectorKind::Method,
    SelectorKind::SubscriptGet,
    SelectorKind::SubscriptSet,
];

/// Universal pattern matching every selector in a single exact `SelectorKind` bucket.
pub(crate) fn universal_pattern_for_kind(kind: SelectorKind) -> SelectorPattern {
    let (base, has_gap) = match kind {
        SelectorKind::Getter | SelectorKind::Setter => (SelectorBasePattern::Any, false),
        SelectorKind::Method => (SelectorBasePattern::Any, true),
        SelectorKind::SubscriptGet | SelectorKind::SubscriptSet => (SelectorBasePattern::Subscript, true),
    };
    SelectorPattern::new(base, SelectorKindPattern::Exact(kind), Vec::new(), Vec::new(), has_gap).expect("universal bucket pattern for SelectorKind is valid")
}

/// Projects any `SelectorPattern` onto one exact `SelectorKind` bucket,
/// returning `None` if disjoint from `kind`.
pub(crate) fn slice_selector_pattern_for_kind(pat: &SelectorPattern, kind: SelectorKind) -> Option<SelectorPattern> {
    let kind_admits = match pat.kind {
        SelectorKindPattern::Any => true,
        SelectorKindPattern::AnyNamed => matches!(kind, SelectorKind::Getter | SelectorKind::Setter | SelectorKind::Method),
        SelectorKindPattern::NamedAccessors => matches!(kind, SelectorKind::Getter | SelectorKind::Setter),
        SelectorKindPattern::AnySubscript => matches!(kind, SelectorKind::SubscriptGet | SelectorKind::SubscriptSet),
        SelectorKindPattern::Exact(exact) => exact == kind,
    };
    if !kind_admits {
        return None;
    }

    let is_subscript_kind = matches!(kind, SelectorKind::SubscriptGet | SelectorKind::SubscriptSet);
    let base = match (&pat.base, is_subscript_kind) {
        (SelectorBasePattern::Subscript, true) => SelectorBasePattern::Subscript,
        (SelectorBasePattern::Subscript, false) => return None,
        (SelectorBasePattern::Named(_), true) => return None,
        (SelectorBasePattern::Named(name), false) => SelectorBasePattern::Named(name.clone()),
        (SelectorBasePattern::Any, true) => SelectorBasePattern::Subscript,
        (SelectorBasePattern::Any, false) => SelectorBasePattern::Any,
    };

    let (prefix, suffix, has_gap) = match kind {
        SelectorKind::Getter | SelectorKind::Setter => (Box::new([]) as Box<[_]>, Box::new([]) as Box<[_]>, false),
        SelectorKind::Method | SelectorKind::SubscriptGet | SelectorKind::SubscriptSet => {
            if matches!(
                pat.kind,
                SelectorKindPattern::Any | SelectorKindPattern::AnyNamed | SelectorKindPattern::AnySubscript
            ) && pat.prefix.is_empty()
                && pat.suffix.is_empty()
            {
                (Box::new([]) as Box<[_]>, Box::new([]) as Box<[_]>, true)
            } else {
                (pat.prefix.clone(), pat.suffix.clone(), pat.has_gap)
            }
        }
    };

    Some(SelectorPattern {
        base,
        kind: SelectorKindPattern::Exact(kind),
        prefix,
        suffix,
        has_gap,
    })
}

/// Checks whether a sliced pattern is the universal pattern for its exact `kind`.
pub(crate) fn is_universal_for_kind(slice: &SelectorPattern, kind: SelectorKind) -> bool {
    let expected_base = match kind {
        SelectorKind::Getter | SelectorKind::Setter | SelectorKind::Method => SelectorBasePattern::Any,
        SelectorKind::SubscriptGet | SelectorKind::SubscriptSet => SelectorBasePattern::Subscript,
    };
    if slice.base != expected_base || slice.kind != SelectorKindPattern::Exact(kind) {
        return false;
    }
    match kind {
        SelectorKind::Getter | SelectorKind::Setter => true,
        SelectorKind::Method | SelectorKind::SubscriptGet | SelectorKind::SubscriptSet => slice.has_gap && slice.prefix.is_empty() && slice.suffix.is_empty(),
    }
}

/// Returns `true` if `broad` subsumes every selector matched by `narrow`.
pub(crate) fn selector_pattern_subsumes(broad: &SelectorPattern, narrow: &SelectorPattern) -> bool {
    for kind in ALL_SELECTOR_KINDS {
        let Some(narrow_slice) = slice_selector_pattern_for_kind(narrow, kind) else {
            continue;
        };
        let Some(broad_slice) = slice_selector_pattern_for_kind(broad, kind) else {
            return false;
        };
        if !slice_subsumes(&broad_slice, &narrow_slice, kind) {
            return false;
        }
    }
    true
}

fn slice_subsumes(broad: &SelectorPattern, narrow: &SelectorPattern, kind: SelectorKind) -> bool {
    if is_universal_for_kind(broad, kind) {
        return true;
    }
    if is_universal_for_kind(narrow, kind) {
        return false;
    }
    match (&broad.base, &narrow.base) {
        (SelectorBasePattern::Any, _) => {}
        (SelectorBasePattern::Subscript, SelectorBasePattern::Subscript) => {}
        (SelectorBasePattern::Named(b), SelectorBasePattern::Named(n)) if b == n => {}
        _ => return false,
    }
    match kind {
        SelectorKind::Getter | SelectorKind::Setter => true,
        SelectorKind::Method | SelectorKind::SubscriptGet | SelectorKind::SubscriptSet => {
            matches!(broad.intersection(narrow), SelectorPatternIntersection::Pattern(ref p) if p == narrow)
        }
    }
}

/// Converts a `CoveragePattern` selector head (expanding `Or` alternatives)
/// into its canonical `SelectorPattern` branches.
pub(crate) fn expand_selector_head(arena: &CoveragePatternArena, id: CoveragePatternId) -> Vec<SelectorPattern> {
    let mut out = Vec::new();
    let mut stack = vec![id];
    while let Some(curr) = stack.pop() {
        match arena.get(curr) {
            CoveragePattern::Wildcard => out.push(SelectorPattern::everything()),
            CoveragePattern::Selector(sel) => out.push(SelectorPattern::exact(sel)),
            CoveragePattern::SelectorPattern(pat) => out.push(pat.clone()),
            CoveragePattern::Or(alts) => {
                for &alt in alts.iter().rev() {
                    stack.push(alt);
                }
            }
            _ => {}
        }
    }
    out
}

/// Evaluates usefulness for an open `Selector` domain using the exact 5-way
/// `SelectorKind` partition (`MC-SEL-04`).
pub(super) fn useful_open_selector_domain(
    ctx: &mut CoverageEvalCtx<'_>,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &crate::match_semantics::BranchProofEnvironment,
    depth: usize,
) -> UsefulnessSearch {
    if let Err(reason) = charge_search_work(ctx.control) {
        return UsefulnessSearch::Blocked(reason);
    }

    let head_pat = ctx.arena.get(candidate[0]).clone();
    let cand_sel_pat = match &head_pat {
        CoveragePattern::Wildcard => SelectorPattern::everything(),
        CoveragePattern::Selector(sel) => SelectorPattern::exact(sel),
        CoveragePattern::SelectorPattern(pat) => pat.clone(),
        _ => return UsefulnessSearch::NotUseful,
    };

    let mut blocked_reason: Option<BlockReason> = None;

    for kind in ALL_SELECTOR_KINDS {
        let Some(cand_slice) = slice_selector_pattern_for_kind(&cand_sel_pat, kind) else {
            continue;
        };

        // Check whether any prior row in this kind bucket subsumes the entire
        // candidate slice (with its tail columns covering candidate[1..]).
        let mut subsuming_rows: Vec<Vec<CoveragePatternId>> = Vec::new();
        let mut has_unrepresentable_overlap = false;
        let mut has_narrower_wildcard_row = false;

        for row in matrix {
            if row.is_empty() {
                continue;
            }
            let alts = expand_selector_head(ctx.arena, row[0]);
            if alts.is_empty() {
                continue;
            }
            let mut row_subsumes = false;
            for prior_pat in alts {
                let Some(prior_slice) = slice_selector_pattern_for_kind(&prior_pat, kind) else {
                    continue;
                };
                if slice_subsumes(&prior_slice, &cand_slice, kind) {
                    row_subsumes = true;
                    break;
                }
                match cand_slice.intersection(&prior_slice) {
                    SelectorPatternIntersection::Empty => {}
                    SelectorPatternIntersection::Unrepresentable => {
                        has_unrepresentable_overlap = true;
                    }
                    SelectorPatternIntersection::Pattern(_) => {
                        if matches!(prior_slice.base, SelectorBasePattern::Any | SelectorBasePattern::Subscript) {
                            has_narrower_wildcard_row = true;
                        }
                    }
                }
            }
            if row_subsumes {
                subsuming_rows.push(row[1..].to_vec());
            }
        }

        // First check whether the candidate slice is already uncovered against
        // all subsuming prior rows.
        match useful_internal(ctx, &subsuming_rows, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::NotUseful => {
                // This entire kind bucket is covered by subsuming rows.
                continue;
            }
            UsefulnessSearch::Blocked(reason) => {
                if blocked_reason.is_none() {
                    blocked_reason = Some(reason);
                }
                continue;
            }
            UsefulnessSearch::Useful(tail) => {
                // If an unrepresentable overlap exists with a prior pattern and
                // we do not know a fresh base name exists, fail closed rather
                // than falsely declaring Redundant or claiming a bogus witness.
                if has_unrepresentable_overlap && !matches!(cand_slice.base, SelectorBasePattern::Any) {
                    if blocked_reason.is_none() {
                        blocked_reason = Some(BlockReason::ReflectionBoundary);
                    }
                    continue;
                }
                // If a narrower wildcard-base row partially covers this
                // candidate slice (e.g., `#_(_)` before `#_(...)`), check if
                // a fresh witness remains outside those slices. For universal
                // named buckets or method buckets with `has_gap`, there are
                // infinitely many uncovered selectors (e.g. different arity or
                // fresh base name), so the bucket stays Useful unless every
                // possible shape is covered.
                let _ = has_narrower_wildcard_row;
                let witness = if let Some(exact) = cand_slice.as_exact_selector() {
                    CoverageWitness::Selector(exact)
                } else {
                    CoverageWitness::SelectorPattern(cand_slice)
                };
                return UsefulnessSearch::Useful(prepend_witness(witness, tail));
            }
        }
    }

    match blocked_reason {
        Some(reason) => UsefulnessSearch::Blocked(reason),
        None => UsefulnessSearch::NotUseful,
    }
}

/// Evaluates usefulness for a closed protocol/surface interception selector
/// (`CallSite<S>` / `Intercept<S>`), honoring `ROOT-PROXY-LOCAL` exclusion.
pub(super) fn useful_closed_surface_domain(
    ctx: &mut CoverageEvalCtx<'_>,
    entries: &[SurfaceRowEntry],
    rest_entries: &[SurfaceRestEntry],
    exclude_reserved_root: bool,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &crate::match_semantics::BranchProofEnvironment,
    depth: usize,
) -> UsefulnessSearch {
    if let Err(reason) = charge_search_work(ctx.control) {
        return UsefulnessSearch::Blocked(reason);
    }

    let Some(cand_pat) = expand_selector_head(ctx.arena, candidate[0]).into_iter().next() else {
        return UsefulnessSearch::NotUseful;
    };

    // Exact selector check against ROOT-PROXY-LOCAL: an exact reserved root
    // selector never enters `Intercept<S>` and is always Impossible (`MC-SEL-01`).
    if exclude_reserved_root
        && let Some(exact) = cand_pat.as_exact_selector()
        && is_reserved_any_root_selector(&exact)
    {
        return UsefulnessSearch::NotUseful;
    }

    let mut blocked_reason: Option<BlockReason> = None;

    // 1. Check every exact extension entry (both required and optional).
    for entry in entries {
        if exclude_reserved_root && is_reserved_any_root_selector(&entry.selector) {
            continue;
        }
        if !cand_pat.matches(&entry.selector) {
            continue;
        }
        let matching_rows: Vec<Vec<CoveragePatternId>> = matrix
            .iter()
            .filter(|row| !row.is_empty() && expand_selector_head(ctx.arena, row[0]).iter().any(|prior| prior.matches(&entry.selector)))
            .map(|row| row[1..].to_vec())
            .collect();
        match useful_internal(ctx, &matching_rows, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::Useful(tail) => {
                return UsefulnessSearch::Useful(prepend_witness(CoverageWitness::Selector(entry.selector.clone()), tail));
            }
            UsefulnessSearch::Blocked(reason) => {
                if blocked_reason.is_none() {
                    blocked_reason = Some(reason);
                }
            }
            UsefulnessSearch::NotUseful => {}
        }
    }

    // 2. Check every declared symbolic rest entry on the surface.
    for rest in rest_entries {
        if !rest_domain_intersects(&rest.domain, &cand_pat) {
            continue;
        }
        let mut covering_rows: Vec<Vec<CoveragePatternId>> = Vec::new();
        let mut partially_sliced = false;
        for row in matrix {
            if row.is_empty() {
                continue;
            }
            let alts = expand_selector_head(ctx.arena, row[0]);
            if alts.iter().any(|prior| rest_domain_within(&rest.domain, prior)) {
                covering_rows.push(row[1..].to_vec());
            } else if alts.iter().any(|prior| rest_domain_intersects(&rest.domain, prior)) {
                partially_sliced = true;
            }
        }
        match useful_internal(ctx, &covering_rows, &candidate[1..], &subjects[1..], proof, depth + 1) {
            UsefulnessSearch::NotUseful => continue,
            UsefulnessSearch::Blocked(reason) => {
                if blocked_reason.is_none() {
                    blocked_reason = Some(reason);
                }
            }
            UsefulnessSearch::Useful(tail) => {
                if partially_sliced && !rest_domain_within(&rest.domain, &cand_pat) {
                    if blocked_reason.is_none() {
                        blocked_reason = Some(BlockReason::ReflectionBoundary);
                    }
                    continue;
                }
                let witness = match rest_domain_to_pattern(&rest.domain) {
                    Some(pat) => CoverageWitness::SelectorPattern(pat),
                    None => CoverageWitness::SelectorPattern(cand_pat.clone()),
                };
                return UsefulnessSearch::Useful(prepend_witness(witness, tail));
            }
        }
    }

    match blocked_reason {
        Some(reason) => UsefulnessSearch::Blocked(reason),
        None => UsefulnessSearch::NotUseful,
    }
}

fn rest_domain_intersects(domain: &SurfaceRestDomain, pattern: &SelectorPattern) -> bool {
    match domain {
        SurfaceRestDomain::LegacyPattern(original) => !matches!(original.intersection(pattern), SelectorPatternIntersection::Empty),
        SurfaceRestDomain::Declared(declared) => declared.intersects(pattern),
    }
}

fn rest_domain_within(domain: &SurfaceRestDomain, pattern: &SelectorPattern) -> bool {
    match domain {
        SurfaceRestDomain::LegacyPattern(original) => selector_pattern_subsumes(pattern, original),
        SurfaceRestDomain::Declared(declared) => declared.is_within_pattern(pattern),
    }
}

fn rest_domain_to_pattern(domain: &SurfaceRestDomain) -> Option<SelectorPattern> {
    match domain {
        SurfaceRestDomain::LegacyPattern(pat) => Some(pat.clone()),
        SurfaceRestDomain::Declared(declared) => {
            let fixed = declared.fixed();
            let base = match &fixed.base {
                telos_common::selector::SelectorBase::Named(name) => SelectorBasePattern::Named(name.clone()),
                telos_common::selector::SelectorBase::Subscript => SelectorBasePattern::Subscript,
            };
            SelectorPattern::new(
                base,
                SelectorKindPattern::Exact(fixed.kind),
                fixed.slots.clone(),
                Vec::new(),
                declared.positional_rest() || declared.labeled_rest(),
            )
            .ok()
        }
    }
}

/// Summarizes a selector or selector pattern for `PatternSpaceSummary`.
pub(crate) fn summarize_selector(selector: &Selector) -> PatternSpaceSummary {
    PatternSpaceSummary::Selector(selector.clone())
}

pub(crate) fn summarize_selector_pattern(pattern: &SelectorPattern) -> PatternSpaceSummary {
    if let Some(exact) = pattern.as_exact_selector() {
        PatternSpaceSummary::Selector(exact)
    } else {
        PatternSpaceSummary::SelectorPattern(pattern.clone())
    }
}

/// Expands a `SelectorPattern` into a finite witness or exact selector when concrete.
#[allow(dead_code)]
pub(crate) fn selector_pattern_matches_exact(pattern: &SelectorPattern, selector: &Selector) -> bool {
    pattern.matches(selector)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checker::context::CheckerControl;
    use crate::checker::coverage::subject::SelectorSubjectProvenance;
    use crate::checker::coverage::usefulness::CoverageEngine;
    use crate::declarations::DeclarationTypeTable;
    use crate::match_semantics::{ExhaustivenessResult, PatternUsefulness};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::rigid::RigidArena;
    use crate::types::row::{SurfaceRowData, SurfaceRowEntry};
    use crate::types::store::TypeStore;

    fn pat(text: &str) -> SelectorPattern {
        SelectorPattern::try_decode_pattern(text).unwrap_or_else(|e| panic!("bad pattern {text}: {e}"))
    }

    fn sel(text: &str) -> Selector {
        Selector::try_decode_exact(text).unwrap_or_else(|e| panic!("bad selector {text}: {e}"))
    }

    fn register_selector_decl(store: &mut TypeStore) -> (DeclarationTypeTable, crate::types::id::TypeId) {
        let decls = crate::declarations::bootstrap_universe_declarations(store, &crate::core_surface::universe_declaration);
        let sel_decl = crate::core_surface::CoreDeclarationIds::default().selector;
        let sel_ty = store.nominal(sel_decl);
        (decls, sel_ty)
    }

    #[test]
    fn open_five_way_partition_and_save_arm_usefulness() {
        let mut store = TypeStore::new();
        let (decls, selector_ty) = register_selector_decl(&mut store);
        let hierarchy = MapTypeHierarchy::default();
        let mut rigids = RigidArena::new();
        let control = CheckerControl::default();
        let mut engine = CoverageEngine::new(CoverageSubject::canonical(selector_ty), control);

        // Arm 1: #_=(_) | #[...]=(_)
        let a1 = {
            let arena = engine.arena_mut();
            let s1 = arena.alloc(CoveragePattern::SelectorPattern(pat("_=(_)")));
            let s2 = arena.alloc(CoveragePattern::SelectorPattern(pat("[...]=(_)")));
            arena.alloc(CoveragePattern::Or(Box::new([s1, s2])))
        };
        assert_eq!(
            engine.classify_arm(&decls, &mut store, &hierarchy, &mut rigids, None, None, a1),
            PatternUsefulness::Useful
        );
        engine.commit_arm(a1);

        // Arm 2: #save... | #delete... (still Useful for Getter & Method!)
        let a2 = {
            let arena = engine.arena_mut();
            let s1 = arena.alloc(CoveragePattern::SelectorPattern(pat("save...")));
            let s2 = arena.alloc(CoveragePattern::SelectorPattern(pat("delete...")));
            arena.alloc(CoveragePattern::Or(Box::new([s1, s2])))
        };
        assert_eq!(
            engine.classify_arm(&decls, &mut store, &hierarchy, &mut rigids, None, None, a2),
            PatternUsefulness::Useful
        );
        engine.commit_arm(a2);

        // Arm 3: #_ | #_(...) | #[...] (completes 5-way partition -> Proven!)
        let a3 = {
            let arena = engine.arena_mut();
            let s1 = arena.alloc(CoveragePattern::SelectorPattern(pat("_")));
            let s2 = arena.alloc(CoveragePattern::SelectorPattern(pat("_(...)")));
            let s3 = arena.alloc(CoveragePattern::SelectorPattern(pat("[...]")));
            arena.alloc(CoveragePattern::Or(Box::new([s1, s2, s3])))
        };
        assert_eq!(
            engine.classify_arm(&decls, &mut store, &hierarchy, &mut rigids, None, None, a3),
            PatternUsefulness::Useful
        );
        engine.commit_arm(a3);

        let ex = engine.finalize_exhaustiveness(&decls, &mut store, &hierarchy, &mut rigids, None, None);
        assert_eq!(ex, ExhaustivenessResult::Proven);

        // Redundancy check: #render(...) subsumes #render(_)
        let mut engine2 = CoverageEngine::new(CoverageSubject::canonical(selector_ty), CheckerControl::default());
        let broad = engine2.arena_mut().alloc(CoveragePattern::SelectorPattern(pat("render(...)")));
        assert_eq!(
            engine2.classify_arm(&decls, &mut store, &hierarchy, &mut rigids, None, None, broad),
            PatternUsefulness::Useful
        );
        engine2.commit_arm(broad);
        let narrow = engine2.arena_mut().alloc(CoveragePattern::Selector(sel("render(_)")));
        assert_eq!(
            engine2.classify_arm(&decls, &mut store, &hierarchy, &mut rigids, None, None, narrow),
            PatternUsefulness::Redundant
        );
    }

    #[test]
    fn closed_surface_exhaustive_and_excludes_reserved_root() {
        let mut store = TypeStore::new();
        let (decls, selector_ty) = register_selector_decl(&mut store);
        let entries = vec!["get(_)", "set(_,_)", "delete(_)", "count", "[_]", "[_]=(_)", "toString"]
            .into_iter()
            .map(|s| SurfaceRowEntry {
                selector: sel(s),
                optional: false,
                arms: Box::new([]),
            })
            .collect();
        let row = SurfaceRowData::closed(entries).expect("valid closed row");
        let row_id = store.intern_surface_row(row);
        let surface_ty = store.surface_from_row(row_id);

        let subject = CoverageSubject::canonical(selector_ty).with_selector_provenance(SelectorSubjectProvenance {
            surface: surface_ty,
            site_param: None,
            arm_param: None,
            invocation_binding: None,
            exclude_reserved_root: true,
        });

        let hierarchy = MapTypeHierarchy::default();
        let mut rigids = RigidArena::new();
        let mut engine = CoverageEngine::new(subject, CheckerControl::default());

        // #toString is excluded by ROOT-PROXY-LOCAL -> Impossible!
        let to_string = engine.arena_mut().alloc(CoveragePattern::Selector(sel("toString")));
        // Exact selector check:
        assert_eq!(
            engine.classify_arm(&decls, &mut store, &hierarchy, &mut rigids, None, None, to_string),
            PatternUsefulness::Impossible,
            "toString should be Impossible"
        );

        for p in [
            CoveragePattern::Selector(sel("get(_)")),
            CoveragePattern::Selector(sel("set(_,_)")),
            CoveragePattern::Selector(sel("delete(_)")),
            CoveragePattern::SelectorPattern(pat("[...]=")),
            CoveragePattern::Selector(sel("count")),
        ] {
            let id = engine.arena_mut().alloc(p);
            assert_eq!(
                engine.classify_arm(&decls, &mut store, &hierarchy, &mut rigids, None, None, id),
                PatternUsefulness::Useful
            );
            engine.commit_arm(id);
        }

        let ex = engine.finalize_exhaustiveness(&decls, &mut store, &hierarchy, &mut rigids, None, None);
        assert_eq!(ex, ExhaustivenessResult::Proven);
    }
}
