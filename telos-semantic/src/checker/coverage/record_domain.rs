//! Bounded polynomial optional-field splitting for unordered `Record` coverage (`MC-PROD-04`).

use crate::field_key::FieldKey;
use crate::match_semantics::{BranchProofEnvironment, CoverageWitness};
use crate::types::id::TypeId;
use crate::types::row::{AnonymousRecordRemainder, RecordRowData, RecordRowTail};
use std::collections::{BTreeMap, BTreeSet};

use super::pattern::{CoveragePattern, CoveragePatternArena, CoveragePatternId};
use super::subject::CoverageSubject;
use super::usefulness::{CoverageEvalCtx, UsefulnessSearch, charge_search_work, useful_internal};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ExtraState {
    Empty,
    NonEmpty,
}

fn collect_record_keys(arena: &CoveragePatternArena, pat_id: CoveragePatternId, out: &mut BTreeSet<FieldKey>, has_closed: &mut bool) {
    match arena.get(pat_id) {
        CoveragePattern::Record { fields, rest } => {
            if rest.is_none() {
                *has_closed = true;
            }
            for (k, _) in fields.iter() {
                out.insert(k.clone());
            }
        }
        CoveragePattern::Or(alts) => {
            for &alt in alts.iter() {
                collect_record_keys(arena, alt, out, has_closed);
            }
        }
        _ => {}
    }
}

fn pattern_mentions_key(arena: &CoveragePatternArena, pat_id: CoveragePatternId, key: &FieldKey) -> bool {
    match arena.get(pat_id) {
        CoveragePattern::Record { fields, .. } => fields.iter().any(|(k, _)| k == key),
        CoveragePattern::Or(alts) => alts.iter().any(|&alt| pattern_mentions_key(arena, alt, key)),
        _ => false,
    }
}

fn record_matches_leaf(fields: &[(FieldKey, CoveragePatternId)], rest_present: bool, present_set: &BTreeSet<FieldKey>, extra: ExtraState) -> bool {
    if !fields.iter().all(|(k, _)| present_set.contains(k)) {
        return false;
    }
    if rest_present {
        true
    } else {
        extra == ExtraState::Empty && fields.len() == present_set.len()
    }
}

fn extract_record_fields_for_leaf(
    arena: &CoveragePatternArena,
    pat_id: CoveragePatternId,
    present_keys: &[FieldKey],
    present_set: &BTreeSet<FieldKey>,
    extra: ExtraState,
) -> Vec<Vec<CoveragePatternId>> {
    match arena.get(pat_id) {
        CoveragePattern::Wildcard => vec![vec![arena.wildcard(); present_keys.len()]],
        CoveragePattern::Record { fields, rest } => {
            if !record_matches_leaf(fields, rest.is_some(), present_set, extra) {
                return Vec::new();
            }
            let mut row = vec![arena.wildcard(); present_keys.len()];
            for (k, child) in fields.iter() {
                if let Some(pos) = present_keys.iter().position(|pk| pk == k) {
                    row[pos] = *child;
                }
            }
            vec![row]
        }
        CoveragePattern::Or(alts) => {
            let mut out = Vec::new();
            for &alt in alts.iter() {
                out.extend(extract_record_fields_for_leaf(arena, alt, present_keys, present_set, extra));
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Evaluates usefulness on a `Record` subject using bounded optional-field splitting:
/// only optional keys referenced by column 0 of `matrix` or `candidate` are split,
/// keeping untouched optional fields in one abstracted `ExtraState` (`O(|R| + |O| + |K_ref|*rows)`).
#[allow(clippy::too_many_arguments)]
pub(super) fn useful_record_domain(
    ctx: &mut CoverageEvalCtx<'_>,
    row_data: &RecordRowData,
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    depth: usize,
) -> UsefulnessSearch {
    let mut required_keys: Vec<(FieldKey, TypeId)> = Vec::new();
    let mut optional_map: BTreeMap<FieldKey, TypeId> = BTreeMap::new();
    for f in row_data.fields.iter() {
        if f.presence.is_required() {
            required_keys.push((f.key.clone(), f.ty));
        } else {
            optional_map.insert(f.key.clone(), f.ty);
        }
    }

    let mut referenced_keys = BTreeSet::new();
    let mut has_closed = false;
    collect_record_keys(ctx.arena, candidate[0], &mut referenced_keys, &mut has_closed);
    for row in matrix {
        if let Some(&head) = row.first() {
            collect_record_keys(ctx.arena, head, &mut referenced_keys, &mut has_closed);
        }
    }

    let tail_val_ty = match row_data.tail {
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { value_type, .. }) => Some(value_type),
        RecordRowTail::Closed => None,
        _ => Some(
            ctx.store
                .nominal_origin_declaration(subjects[0].canonical)
                .map(|_| subjects[0].canonical)
                .unwrap_or(subjects[0].canonical),
        ),
    };

    let mut active_optional: Vec<(FieldKey, TypeId)> = Vec::new();
    let mut has_untouched_optional = false;
    for (k, ty) in &optional_map {
        if referenced_keys.contains(k) {
            active_optional.push((k.clone(), *ty));
        } else {
            has_untouched_optional = true;
        }
    }
    if !matches!(row_data.tail, RecordRowTail::Closed) {
        let fallback_ty = tail_val_ty.unwrap_or(subjects[0].canonical);
        for k in &referenced_keys {
            if !optional_map.contains_key(k) && !required_keys.iter().any(|(rk, _)| rk == k) {
                active_optional.push((k.clone(), fallback_ty));
            }
        }
    }

    let has_possible_extra = !matches!(row_data.tail, RecordRowTail::Closed) || has_untouched_optional;
    let extra_states: &[ExtraState] = if has_possible_extra && has_closed {
        &[ExtraState::Empty, ExtraState::NonEmpty]
    } else if has_possible_extra {
        &[ExtraState::NonEmpty]
    } else {
        &[ExtraState::Empty]
    };

    let mut chosen_present: Vec<(FieldKey, TypeId)> = required_keys;
    split_active_optionals(
        ctx,
        &active_optional,
        0,
        &mut chosen_present,
        extra_states,
        matrix,
        candidate,
        subjects,
        proof,
        depth,
    )
}

#[allow(clippy::too_many_arguments)]
fn split_active_optionals(
    ctx: &mut CoverageEvalCtx<'_>,
    active_optional: &[(FieldKey, TypeId)],
    idx: usize,
    chosen_present: &mut Vec<(FieldKey, TypeId)>,
    extra_states: &[ExtraState],
    matrix: &[Vec<CoveragePatternId>],
    candidate: &[CoveragePatternId],
    subjects: &[CoverageSubject],
    proof: &BranchProofEnvironment,
    depth: usize,
) -> UsefulnessSearch {
    if let Err(reason) = charge_search_work(ctx.control) {
        return UsefulnessSearch::Blocked(reason);
    }
    if idx < active_optional.len() {
        let (key, ty) = active_optional[idx].clone();
        let discriminated = pattern_mentions_key(ctx.arena, candidate[0], &key)
            || matrix.iter().any(|row| row.first().is_some_and(|&h| pattern_mentions_key(ctx.arena, h, &key)));
        if !discriminated {
            return split_active_optionals(
                ctx,
                active_optional,
                idx + 1,
                chosen_present,
                extra_states,
                matrix,
                candidate,
                subjects,
                proof,
                depth,
            );
        }
        // Branch 1: key Absent
        match split_active_optionals(
            ctx,
            active_optional,
            idx + 1,
            chosen_present,
            extra_states,
            matrix,
            candidate,
            subjects,
            proof,
            depth,
        ) {
            UsefulnessSearch::NotUseful => {}
            other => return other,
        }
        // Branch 2: key Present
        chosen_present.push((key, ty));
        let res = split_active_optionals(
            ctx,
            active_optional,
            idx + 1,
            chosen_present,
            extra_states,
            matrix,
            candidate,
            subjects,
            proof,
            depth,
        );
        chosen_present.pop();
        return res;
    }

    let present_keys: Vec<FieldKey> = chosen_present.iter().map(|(k, _)| k.clone()).collect();
    let present_set: BTreeSet<FieldKey> = present_keys.iter().cloned().collect();

    for &extra in extra_states {
        let cand_rows = extract_record_fields_for_leaf(ctx.arena, candidate[0], &present_keys, &present_set, extra);
        if cand_rows.is_empty() {
            continue;
        }
        let mut spec_matrix: Vec<Vec<CoveragePatternId>> = Vec::new();
        for row in matrix {
            if let Some(&head) = row.first() {
                for mut extracted in extract_record_fields_for_leaf(ctx.arena, head, &present_keys, &present_set, extra) {
                    extracted.extend_from_slice(&row[1..]);
                    spec_matrix.push(extracted);
                }
            }
        }
        let mut child_subjects: Vec<CoverageSubject> = chosen_present.iter().map(|(_, ty)| CoverageSubject::canonical(*ty)).collect();
        child_subjects.extend_from_slice(&subjects[1..]);

        for mut cand_row in cand_rows {
            cand_row.extend_from_slice(&candidate[1..]);
            match useful_internal(ctx, &spec_matrix, &cand_row, &child_subjects, proof, depth + 1) {
                UsefulnessSearch::NotUseful => {}
                UsefulnessSearch::Blocked(reason) => return UsefulnessSearch::Blocked(reason),
                UsefulnessSearch::Useful(mut wits) => {
                    let k = present_keys.len();
                    let field_wits: Vec<(FieldKey, CoverageWitness)> = present_keys.iter().cloned().zip(wits.drain(..k.min(wits.len()))).collect();
                    let head_wit = CoverageWitness::Record {
                        fields: field_wits.into_boxed_slice(),
                        has_rest: extra == ExtraState::NonEmpty,
                    };
                    let mut out = Vec::with_capacity(1 + wits.len());
                    out.push(head_wit);
                    out.extend(wits);
                    return UsefulnessSearch::Useful(out);
                }
            }
        }
    }
    UsefulnessSearch::NotUseful
}
