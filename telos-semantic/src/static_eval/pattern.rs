//! General resolved-pattern × static-value matching engine (LANG007.C4.P6 T3).

use super::error::StaticEvalError;
use crate::db::CancellationToken;
use crate::identity::BindingId;
use crate::match_semantics::PatternResolution;
use crate::static_eval::budget::StaticEvalBudget;
use crate::static_value::membership::{StaticMembership, StaticMembershipTables, static_value_in_type_bounded};
use crate::static_value::{StaticValueData, StaticValueRef, StaticValueStore};
use crate::types::outcome::{BlockReason, BudgetReport, DynamicBoundaryObligation, QueryBudget};
use crate::types::relation::TypeHierarchy;
use crate::types::store::TypeStore;
use crate::types::substitution::TypeSubstitution;
use std::collections::BTreeMap;

/// Bindings established by matching a pattern against a static value.
pub(crate) type StaticPatternBindings = BTreeMap<BindingId, StaticValueRef>;

/// Outcome of matching one pattern against one static value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum StaticPatternMatchOutcome {
    Matched(StaticPatternBindings),
    NoMatch,
    Symbolic,
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Invalid(StaticEvalError),
    Cancelled,
    BudgetExceeded(BudgetReport),
}

impl StaticPatternMatchOutcome {
    #[allow(dead_code)]
    pub fn is_matched(&self) -> bool {
        matches!(self, Self::Matched(_))
    }
}

/// Semantic context used only when a resolved type pattern still needs a
/// value-level membership decision during static execution.
pub(crate) struct StaticPatternMembershipContext<'a> {
    pub types: &'a mut TypeStore,
    pub hierarchy: &'a dyn TypeHierarchy,
    pub tables: StaticMembershipTables<'a>,
    pub substitution: &'a TypeSubstitution,
    pub query_budget: &'a mut QueryBudget,
}

/// Evaluate a checked membership target under the active static specialization.
pub(crate) fn checked_static_membership(
    values: &mut StaticValueStore,
    value: StaticValueRef,
    target: crate::types::id::TypeId,
    context: &mut StaticPatternMembershipContext<'_>,
    cancellation: &CancellationToken,
) -> StaticMembership {
    if cancellation.is_cancelled() {
        return StaticMembership::Cancelled;
    }
    if let Err(report) = context.query_budget.charge_step() {
        return StaticMembership::BudgetExceeded(report);
    }
    let Ok(target) = context.substitution.try_apply(context.types, target) else {
        return StaticMembership::Unknown;
    };
    static_value_in_type_bounded(
        values,
        context.types,
        context.hierarchy,
        context.tables,
        value,
        target,
        context.query_budget,
        cancellation,
    )
}

/// Matches a resolved pattern when no static membership context is available.
/// Runtime-dependent type patterns remain symbolic rather than being treated
/// as false.
pub(crate) fn match_pattern_against_value<R, S, K>(
    pattern: &PatternResolution<R, S, K>,
    value: StaticValueRef,
    store: &mut StaticValueStore,
    budget: &mut StaticEvalBudget,
    cancellation: &CancellationToken,
) -> StaticPatternMatchOutcome {
    let mut membership = None;
    match_pattern_against_value_with_membership(pattern, value, store, &mut membership, budget, cancellation)
}

/// Matches a resolved pattern with access to the canonical static membership
/// relation. The same context is threaded through recursive children so nested
/// type patterns never re-form their target from syntax.
pub(crate) fn match_pattern_against_value_with_membership<R, S, K>(
    pattern: &PatternResolution<R, S, K>,
    value: StaticValueRef,
    store: &mut StaticValueStore,
    membership: &mut Option<StaticPatternMembershipContext<'_>>,
    budget: &mut StaticEvalBudget,
    cancellation: &CancellationToken,
) -> StaticPatternMatchOutcome {
    if cancellation.is_cancelled() {
        return StaticPatternMatchOutcome::Cancelled;
    }
    if let Err(report) = budget.charge_fuel(1) {
        return StaticPatternMatchOutcome::BudgetExceeded(report);
    }

    match pattern {
        PatternResolution::Wildcard => StaticPatternMatchOutcome::Matched(BTreeMap::new()),

        PatternResolution::Binding { binding, .. } => {
            let mut bindings = BTreeMap::new();
            bindings.insert(*binding, value);
            StaticPatternMatchOutcome::Matched(bindings)
        }

        PatternResolution::TypeTest(pattern) => match &pattern.classification {
            Err(BlockReason::BudgetExceeded(report)) => StaticPatternMatchOutcome::BudgetExceeded(report.clone()),
            Err(reason) => StaticPatternMatchOutcome::Blocked(reason.clone()),
            Ok(crate::checker::type_test::TypeTestClassification::ProvenTrue) => {
                let mut bindings = BTreeMap::new();
                bindings.insert(pattern.binding, value);
                StaticPatternMatchOutcome::Matched(bindings)
            }
            Ok(crate::checker::type_test::TypeTestClassification::ProvenFalse) => StaticPatternMatchOutcome::NoMatch,
            Ok(crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::RuntimeCarrier { .. })) => {
                StaticPatternMatchOutcome::Symbolic
            }
            Ok(crate::checker::type_test::TypeTestClassification::Runtime(_)) => {
                let Some(context) = membership.as_mut() else {
                    return StaticPatternMatchOutcome::Symbolic;
                };
                match checked_static_membership(store, value, pattern.target_type, context, cancellation) {
                    StaticMembership::Member => {
                        let mut bindings = BTreeMap::new();
                        bindings.insert(pattern.binding, value);
                        StaticPatternMatchOutcome::Matched(bindings)
                    }
                    StaticMembership::NotMember => StaticPatternMatchOutcome::NoMatch,
                    StaticMembership::Unknown => StaticPatternMatchOutcome::Symbolic,
                    StaticMembership::Blocked(reason) => StaticPatternMatchOutcome::Blocked(reason),
                    StaticMembership::Dynamic(obligation) => StaticPatternMatchOutcome::Dynamic(obligation),
                    StaticMembership::Cancelled => StaticPatternMatchOutcome::Cancelled,
                    StaticMembership::BudgetExceeded(report) => StaticPatternMatchOutcome::BudgetExceeded(report),
                    StaticMembership::InternalFailure(message) => StaticPatternMatchOutcome::Invalid(StaticEvalError::MembershipInternalFailure(message)),
                }
            }
        },

        PatternResolution::Char(expected) => match store.get(value) {
            Ok(StaticValueData::Char(c)) if *c == *expected => StaticPatternMatchOutcome::Matched(BTreeMap::new()),
            Ok(_) => StaticPatternMatchOutcome::NoMatch,
            Err(e) => StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
        },

        PatternResolution::Tuple(elements) => match store.get(value) {
            Ok(StaticValueData::Tuple(tuple_id)) => {
                let tuple_elements = match store.get_tuple(*tuple_id) {
                    Ok(elems) => elems.to_vec(),
                    Err(e) => return StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
                };
                if elements.len() != tuple_elements.len() {
                    return StaticPatternMatchOutcome::NoMatch;
                }
                let mut all_bindings = BTreeMap::new();
                for entry in elements.iter() {
                    let Some(index) = entry.component_index else {
                        return StaticPatternMatchOutcome::Symbolic;
                    };
                    let Some(elem_val) = tuple_elements.get(index) else {
                        return StaticPatternMatchOutcome::NoMatch;
                    };
                    match match_pattern_against_value_with_membership(&entry.child, *elem_val, store, membership, budget, cancellation) {
                        StaticPatternMatchOutcome::Matched(b) => all_bindings.extend(b),
                        StaticPatternMatchOutcome::NoMatch => return StaticPatternMatchOutcome::NoMatch,
                        terminal => return terminal,
                    }
                }
                StaticPatternMatchOutcome::Matched(all_bindings)
            }
            Ok(_) => StaticPatternMatchOutcome::NoMatch,
            Err(e) => StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
        },

        PatternResolution::Product(product) => {
            if let Some(reason) = &product.blocked {
                return match reason {
                    BlockReason::BudgetExceeded(report) => StaticPatternMatchOutcome::BudgetExceeded(report.clone()),
                    reason => StaticPatternMatchOutcome::Blocked(reason.clone()),
                };
            }
            let (data_owner, data_result_type, data_components) = match store.get(value) {
                Ok(StaticValueData::Data(id)) => match store.get_data(*id) {
                    Ok(data) => (data.owner.clone(), data.result_type, data.components.clone()),
                    Err(e) => return StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
                },
                Ok(_) => return StaticPatternMatchOutcome::NoMatch,
                Err(e) => return StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
            };
            if data_owner != product.owner || data_result_type != product.ty {
                return StaticPatternMatchOutcome::NoMatch;
            }
            let mut all_bindings = BTreeMap::new();
            for field in product.fields.iter() {
                if let Err(report) = budget.charge_fuel(data_components.len() as u64) {
                    return StaticPatternMatchOutcome::BudgetExceeded(report);
                }
                let Some((_, component)) = data_components.iter().find(|(id, _)| *id == field.component) else {
                    return StaticPatternMatchOutcome::Invalid(StaticEvalError::InvalidOperationOperands);
                };
                match match_pattern_against_value_with_membership(&field.child, *component, store, membership, budget, cancellation) {
                    StaticPatternMatchOutcome::Matched(bindings) => all_bindings.extend(bindings),
                    terminal => return terminal,
                }
            }
            StaticPatternMatchOutcome::Matched(all_bindings)
        }

        PatternResolution::Variant(variant_pat) => match store.get(value) {
            Ok(StaticValueData::Variant(v_id)) => {
                let (variant_identity, variant_fields) = match store.get_variant(*v_id) {
                    Ok(v) => (v.variant.clone(), v.fields.clone()),
                    Err(e) => return StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
                };
                if let Err(report) = budget.charge_fuel(variant_pat.candidates.len() as u64) {
                    return StaticPatternMatchOutcome::BudgetExceeded(report);
                }
                let candidate = variant_pat.candidates.iter().find(|c| c.variant == variant_identity);
                let Some(candidate) = candidate else {
                    if let Some(reason) = &variant_pat.blocked {
                        return match reason {
                            BlockReason::BudgetExceeded(report) => StaticPatternMatchOutcome::BudgetExceeded(report.clone()),
                            reason => StaticPatternMatchOutcome::Blocked(reason.clone()),
                        };
                    }
                    return StaticPatternMatchOutcome::NoMatch;
                };

                let mut all_bindings = BTreeMap::new();
                for field_pat in candidate.fields.iter() {
                    if cancellation.is_cancelled() {
                        return StaticPatternMatchOutcome::Cancelled;
                    }
                    if let Err(report) = budget.charge_fuel(variant_fields.len() as u64) {
                        return StaticPatternMatchOutcome::BudgetExceeded(report);
                    }
                    let field_val = variant_fields.iter().find(|(fid, _)| *fid == field_pat.field).map(|(_, val)| *val);

                    let Some(field_val) = field_val else {
                        // An admitted exact case cannot lose a canonical field.
                        // Never substitute a physical ordinal or try a later arm.
                        return StaticPatternMatchOutcome::Invalid(StaticEvalError::InvalidOperationOperands);
                    };

                    match match_pattern_against_value_with_membership(&field_pat.child, field_val, store, membership, budget, cancellation) {
                        StaticPatternMatchOutcome::Matched(b) => all_bindings.extend(b),
                        StaticPatternMatchOutcome::NoMatch => return StaticPatternMatchOutcome::NoMatch,
                        terminal => return terminal,
                    }
                }
                StaticPatternMatchOutcome::Matched(all_bindings)
            }
            Ok(_) => StaticPatternMatchOutcome::NoMatch,
            Err(e) => StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
        },

        PatternResolution::Or(or_pat) => {
            for alt in or_pat.alternatives.iter() {
                match match_pattern_against_value_with_membership(alt, value, store, membership, budget, cancellation) {
                    StaticPatternMatchOutcome::Matched(b) => return StaticPatternMatchOutcome::Matched(b),
                    StaticPatternMatchOutcome::NoMatch => continue,
                    terminal => return terminal,
                }
            }
            StaticPatternMatchOutcome::NoMatch
        }

        PatternResolution::Record(fields) => match store.get(value) {
            Ok(StaticValueData::Record(rec_id)) => {
                let record_fields = match store.get_record(*rec_id) {
                    Ok(f) => f.to_vec(),
                    Err(e) => return StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
                };
                let mut all_bindings = BTreeMap::new();
                for field_pat in fields.iter() {
                    if cancellation.is_cancelled() {
                        return StaticPatternMatchOutcome::Cancelled;
                    }
                    // Canonical record fields are sorted by canonical_cmp.
                    // Binary search fuel cost is proportional to ceil(log2(n + 1)).
                    let search_fuel = (usize::BITS - record_fields.len().leading_zeros()) as u64;
                    if let Err(report) = budget.charge_fuel(search_fuel.max(1)) {
                        return StaticPatternMatchOutcome::BudgetExceeded(report);
                    }
                    let key_sym = crate::field_key::FieldKey::symbol(field_pat.label.as_ref());
                    let field_val = record_fields
                        .binary_search_by(|f| f.key.canonical_cmp(&key_sym))
                        .ok()
                        .or_else(|| {
                            let key_str = crate::field_key::FieldKey::string(field_pat.label.as_ref());
                            record_fields.binary_search_by(|f| f.key.canonical_cmp(&key_str)).ok()
                        })
                        .map(|idx| record_fields[idx].value);
                    let Some(field_val) = field_val else {
                        return StaticPatternMatchOutcome::NoMatch;
                    };
                    match match_pattern_against_value_with_membership(&field_pat.child, field_val, store, membership, budget, cancellation) {
                        StaticPatternMatchOutcome::Matched(b) => all_bindings.extend(b),
                        StaticPatternMatchOutcome::NoMatch => return StaticPatternMatchOutcome::NoMatch,
                        terminal => return terminal,
                    }
                }
                StaticPatternMatchOutcome::Matched(all_bindings)
            }
            Ok(_) => StaticPatternMatchOutcome::NoMatch,
            Err(e) => StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
        },

        PatternResolution::List(list_pat) => match store.get(value) {
            Ok(StaticValueData::Sequence(seq_id)) => {
                let seq_data = match store.get_sequence(*seq_id) {
                    Ok(s) => s,
                    Err(e) => return StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
                };
                let items = seq_data.elements().to_vec();
                if items.len() < list_pat.prefix.len() {
                    return StaticPatternMatchOutcome::NoMatch;
                }
                if list_pat.rest.is_none() && items.len() != list_pat.prefix.len() {
                    return StaticPatternMatchOutcome::NoMatch;
                }
                let mut all_bindings = BTreeMap::new();
                for (pat, item_val) in list_pat.prefix.iter().zip(items.iter()) {
                    match match_pattern_against_value_with_membership(pat, *item_val, store, membership, budget, cancellation) {
                        StaticPatternMatchOutcome::Matched(b) => all_bindings.extend(b),
                        StaticPatternMatchOutcome::NoMatch => return StaticPatternMatchOutcome::NoMatch,
                        terminal => return terminal,
                    }
                }
                if let Some(rest_pat) = &list_pat.rest {
                    if matches!(**rest_pat, PatternResolution::Wildcard) {
                        // Wildcard matches remaining slice
                    } else {
                        return StaticPatternMatchOutcome::Invalid(StaticEvalError::UnsupportedExpression);
                    }
                }
                StaticPatternMatchOutcome::Matched(all_bindings)
            }
            Ok(_) => StaticPatternMatchOutcome::NoMatch,
            Err(e) => StaticPatternMatchOutcome::Invalid(StaticEvalError::ValueStore(e.to_string())),
        },

        PatternResolution::Map(_) => StaticPatternMatchOutcome::NoMatch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checker::type_test::{TypeTestClassification, TypeTestRuntimeEvidence};
    use crate::data_semantics::DataSemanticTable;
    use crate::enum_semantics::EnumSemanticTable;
    use crate::match_semantics::ResolvedTypeTestPattern;
    use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
    use crate::types::relation::MapTypeHierarchy;
    use telos_native_meta::UniverseKey;

    fn runtime_type_pattern(target_type: crate::types::id::TypeId, class: crate::identity::DeclarationId) -> PatternResolution {
        PatternResolution::TypeTest(ResolvedTypeTestPattern {
            binding: BindingId(7),
            name: "matched".into(),
            knowledge: TypeKnowledge::established(target_type, EvidenceOrigin::PatternDecomposition),
            subject_type: target_type,
            target_type,
            classification: Ok(TypeTestClassification::Runtime(TypeTestRuntimeEvidence::NominalAncestry {
                classes: vec![class].into_boxed_slice(),
            })),
        })
    }

    #[test]
    fn runtime_type_pattern_uses_static_membership_and_binds_on_success() {
        let mut types = TypeStore::new();
        let int_decl = crate::core_surface::universe_declaration(UniverseKey::Int);
        let int_type = types.nominal_type(int_decl.clone());
        let pattern = runtime_type_pattern(int_type, int_decl);
        let mut values = StaticValueStore::new();
        let value = values.intern_int(7);
        let data = DataSemanticTable::default();
        let enums = EnumSemanticTable::default();
        let hierarchy = MapTypeHierarchy::default();
        let substitution = TypeSubstitution::new();
        let mut query_budget = QueryBudget::default();
        let mut membership = Some(StaticPatternMembershipContext {
            types: &mut types,
            hierarchy: &hierarchy,
            tables: StaticMembershipTables { data: &data, enums: &enums },
            substitution: &substitution,
            query_budget: &mut query_budget,
        });
        let mut budget = StaticEvalBudget::default();
        let cancellation = CancellationToken::new();

        let outcome = match_pattern_against_value_with_membership(&pattern, value, &mut values, &mut membership, &mut budget, &cancellation);
        assert!(matches!(outcome, StaticPatternMatchOutcome::Matched(ref bindings) if bindings.get(&BindingId(7)) == Some(&value)));
    }

    #[test]
    fn checked_type_pattern_preserves_blocked_authority_and_query_budget() {
        let mut types = TypeStore::new();
        let int_decl = crate::core_surface::universe_declaration(UniverseKey::Int);
        let int_type = types.nominal_type(int_decl.clone());
        let mut blocked = runtime_type_pattern(int_type, int_decl.clone());
        let PatternResolution::TypeTest(pattern) = &mut blocked else { unreachable!() };
        pattern.classification = Err(BlockReason::ReflectionBoundary);
        let mut values = StaticValueStore::new();
        let value = values.intern_int(7);
        let mut budget = StaticEvalBudget::default();
        let cancellation = CancellationToken::new();
        assert_eq!(
            match_pattern_against_value(&blocked, value, &mut values, &mut budget, &cancellation),
            StaticPatternMatchOutcome::Blocked(BlockReason::ReflectionBoundary)
        );

        let pattern = runtime_type_pattern(int_type, int_decl);
        let data = DataSemanticTable::default();
        let enums = EnumSemanticTable::default();
        let hierarchy = MapTypeHierarchy::default();
        let substitution = TypeSubstitution::new();
        let mut query_budget = QueryBudget::new(0);
        let mut membership = Some(StaticPatternMembershipContext {
            types: &mut types,
            hierarchy: &hierarchy,
            tables: StaticMembershipTables { data: &data, enums: &enums },
            substitution: &substitution,
            query_budget: &mut query_budget,
        });
        assert!(matches!(
            match_pattern_against_value_with_membership(&pattern, value, &mut values, &mut membership, &mut budget, &cancellation),
            StaticPatternMatchOutcome::BudgetExceeded(report) if report.kind == crate::types::outcome::BudgetKind::Steps
        ));
    }

    #[test]
    fn runtime_type_pattern_without_membership_context_is_symbolic_not_false() {
        let mut types = TypeStore::new();
        let int_decl = crate::core_surface::universe_declaration(UniverseKey::Int);
        let int_type = types.nominal_type(int_decl.clone());
        let pattern = runtime_type_pattern(int_type, int_decl);
        let mut values = StaticValueStore::new();
        let value = values.intern_int(7);
        let mut budget = StaticEvalBudget::default();
        let cancellation = CancellationToken::new();

        assert_eq!(
            match_pattern_against_value(&pattern, value, &mut values, &mut budget, &cancellation),
            StaticPatternMatchOutcome::Symbolic
        );
    }
}
