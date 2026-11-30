//! Architectural draft: conservative AST planner for collection fast paths.
//!
//! This mirrors the existing `product_opt.rs` model: semantic lowering owns
//! binding/type/callable identity, the planner classifies one function body,
//! and bytecode emission later consumes a `CollectionFunctionPlan`.
//!
//! Initial scope is intentionally narrow: top-level linear block locals whose
//! canonical List construction is followed by zero/one canonical-shape
//! `rawPush` statement and exactly one `rawReplaceSlice(..., replacement)`
//! terminal statement. Any other semantic use of the local rejects the
//! candidate rather than requiring CFG state merging.

use std::collections::{BTreeMap, BTreeSet};

use telos_ast::ast::{Expr, MethodCallExpr, PackItem, PackLabel, Pattern, Program, Statement};
use telos_common::range::SourceRange;
use telos_semantic::identity::{BindingId, CallableId, DeclarationId};

use crate::method::{SignatureKind, encode_selector};
use crate::modules::semantic_lowering::{ModuleLoweringSemantics, RuntimeTypeFormValueSpec};

use super::collection_opt::{
    CollectionFunctionPlan, CollectionOptimizationMode, DispatchFastPathGuard, GuardFallback, GuardReceiverRequirement, ShortListRejection,
    VirtualListCandidate, VirtualListShape,
};

/// Canonical semantic/native identities supplied by compiler bootstrap rather
/// than rediscovered by source spelling.
#[derive(Clone, Debug)]
pub struct CanonicalListFastPathSymbols {
    pub declaration: DeclarationId,
    pub constructor: CallableId,
    pub raw_push: CallableId,
    pub raw_replace_slice: CallableId,
}

/// Plans collection optimizations for one ordinary compiled statement body.
///
/// This matches the existing ProductPlanner integration point used for member,
/// function and block bodies.
pub fn plan_collection_statements(
    statements: &[Statement],
    lowering: &ModuleLoweringSemantics,
    canonical: &CanonicalListFastPathSymbols,
    mode: CollectionOptimizationMode,
) -> CollectionFunctionPlan {
    let mut plan = CollectionFunctionPlan::default();
    if mode == CollectionOptimizationMode::Disabled {
        return plan;
    }

    for (declaration_index, statement) in statements.iter().enumerate() {
        let Statement::Let(binding) = statement else {
            continue;
        };
        let Pattern::Name { range: pattern_range, .. } = &binding.pattern else {
            continue;
        };
        let Some(initializer) = binding.value.as_ref() else {
            continue;
        };

        // Only declarations that are semantically the canonical List class
        // construction enter the short-List rejection/acceptance pipeline.
        if !is_canonical_list_constructor(initializer, lowering, canonical) {
            continue;
        }

        let Some(binding_id) = lowering.bindings.get(&binding.range).cloned() else {
            plan.reject_short_list(binding.range, ShortListRejection::NotLocalBinding);
            continue;
        };

        let constructor_call = initializer.range();
        let use_ranges = semantic_use_ranges(lowering, &binding_id, binding.range);

        let result = classify_linear_short_list(
            statements,
            declaration_index + 1,
            binding.range,
            binding_id.clone(),
            &use_ranges,
            lowering,
            canonical,
        );

        match result {
            Ok(mut candidate) => {
                candidate.constructor_call = constructor_call;
                record_candidate_guards(&mut plan, &candidate, canonical);
                plan.record_virtual_list(candidate);
            }
            Err(reason) => plan.reject_short_list(binding.range, reason),
        }
    }

    plan
}

/// Plans a module body. Short-List candidates at module/global scope are
/// deliberately not virtualized because their identity can escape globally.
/// The function exists so integration mirrors ProductPlanner::plan_program and
/// can later host module-local nonescaping expression optimizations.
pub fn plan_collection_program(
    program: &Program,
    lowering: &ModuleLoweringSemantics,
    canonical: &CanonicalListFastPathSymbols,
    mode: CollectionOptimizationMode,
) -> CollectionFunctionPlan {
    let mut plan = CollectionFunctionPlan::default();
    if mode == CollectionOptimizationMode::Disabled {
        return plan;
    }

    for statement in &program.statements {
        let Statement::Let(binding) = statement else {
            continue;
        };
        let Some(initializer) = binding.value.as_ref() else {
            continue;
        };
        if is_canonical_list_constructor(initializer, lowering, canonical) {
            plan.reject_short_list(
                binding.range,
                ShortListRejection::NotLocalBinding,
            );
        }
    }
    plan
}

fn classify_linear_short_list(
    statements: &[Statement],
    first_use_statement: usize,
    declaration_range: SourceRange,
    binding: BindingId,
    use_ranges: &[SourceRange],
    lowering: &ModuleLoweringSemantics,
    canonical: &CanonicalListFastPathSymbols,
) -> Result<VirtualListCandidate, ShortListRejection> {
    let mut push_call = None;
    let mut pushed_value = None;
    let mut terminal_use = None;
    let mut consumed_uses = BTreeSet::new();

    for statement in statements.iter().skip(first_use_statement) {
        let statement_range = statement.range();
        let statement_uses = uses_inside(statement_range, use_ranges);
        if statement_uses.is_empty() {
            continue;
        }

        // A candidate may not survive through structured control flow or
        // nested executable syntax in v1. Any use outside one top-level
        // expression statement is an explicit rejection.
        let Statement::Expr { expr, .. } = statement else {
            return Err(match statement {
                Statement::For(_) => ShortListRejection::PushInLoop,
                _ => ShortListRejection::ControlFlowDiverges,
            });
        };
        let Expr::MethodCall(call) = expr else {
            return Err(ShortListRejection::UnknownUse);
        };

        if method_matches(call, &canonical.raw_push) && receiver_is_binding(call, lowering, &binding) {
            if terminal_use.is_some() {
                return Err(ShortListRejection::UnknownUse);
            }
            if push_call.is_some() {
                return Err(ShortListRejection::TooManyPushes);
            }
            if statement_uses.len() != 1 {
                return Err(ShortListRejection::UnknownUse);
            }
            let Some(value) = single_positional_argument(call) else {
                return Err(ShortListRejection::DynamicDispatch);
            };

            push_call = Some(call.range);
            pushed_value = Some(value.range());
            consumed_uses.extend(statement_uses);
            continue;
        }

        if method_matches(call, &canonical.raw_replace_slice) && replacement_argument_is_binding(call, lowering, &binding) {
            if terminal_use.is_some() {
                return Err(ShortListRejection::MultipleTerminalUses);
            }
            if statement_uses.len() != 1 {
                return Err(ShortListRejection::UnknownUse);
            }
            terminal_use = Some(call.range);
            consumed_uses.extend(statement_uses);
            continue;
        }

        return Err(ShortListRejection::UnknownUse);
    }

    let Some(terminal_use) = terminal_use else {
        return Err(ShortListRejection::UnknownUse);
    };

    if consumed_uses.len() != use_ranges.len() || use_ranges.iter().any(|range| !consumed_uses.contains(range)) {
        return Err(ShortListRejection::UnknownUse);
    }

    let shape = match pushed_value {
        None => VirtualListShape::Empty,
        Some(value_range) => VirtualListShape::One { value_range },
    };

    Ok(VirtualListCandidate {
        binding,
        declaration_range,
        // Filled by the outer declaration recognizer.
        constructor_call: SourceRange::default(),
        push_call,
        shape,
        terminal_use,
    })
}

fn record_candidate_guards(plan: &mut CollectionFunctionPlan, candidate: &VirtualListCandidate, canonical: &CanonicalListFastPathSymbols) {
    plan.record_dispatch_guard(DispatchFastPathGuard {
        call_range: candidate.constructor_call,
        receiver: GuardReceiverRequirement::CanonicalClassObject(canonical.declaration.clone()),
        expected: canonical.constructor.clone(),
        fallback: GuardFallback::OrdinarySend,
    });

    if let Some(push_call) = candidate.push_call {
        plan.record_dispatch_guard(DispatchFastPathGuard {
            call_range: push_call,
            receiver: GuardReceiverRequirement::ProvenCanonicalRepresentation(canonical.declaration.clone()),
            expected: canonical.raw_push.clone(),
            fallback: GuardFallback::MaterializeVirtualListThenSend {
                binding: candidate.binding.clone(),
            },
        });
    }

    plan.record_dispatch_guard(DispatchFastPathGuard {
        call_range: candidate.terminal_use,
        receiver: GuardReceiverRequirement::ExactInstanceClass(canonical.declaration.clone()),
        expected: canonical.raw_replace_slice.clone(),
        fallback: GuardFallback::MaterializeVirtualListThenSend {
            binding: candidate.binding.clone(),
        },
    });
}

fn is_canonical_list_constructor(expr: &Expr, lowering: &ModuleLoweringSemantics, canonical: &CanonicalListFastPathSymbols) -> bool {
    let Expr::MethodCall(call) = expr else {
        return false;
    };
    if !method_matches(call, &canonical.constructor) {
        return false;
    }
    let Expr::TypeForm(annotation) = &call.object else {
        return false;
    };
    matches!(
        lowering.type_form_values.get(&annotation.range),
        Some(RuntimeTypeFormValueSpec::ClassObject { declaration })
            if declaration == &canonical.declaration
    )
}

fn method_matches(call: &MethodCallExpr, expected: &CallableId) -> bool {
    static_method_selector(call).is_some_and(|selector| selector == expected.selector.encode())
}

fn static_method_selector(call: &MethodCallExpr) -> Option<String> {
    let mut labels = Vec::with_capacity(call.args.len());
    let mut seen = BTreeSet::new();
    for item in &call.args {
        match item {
            PackItem::Positional { .. } => labels.push(None),
            PackItem::Labeled {
                label: PackLabel::Static { text, .. },
                ..
            } => {
                if !seen.insert(text.as_str()) {
                    return None;
                }
                labels.push(Some(text.clone()));
            }
            PackItem::Labeled {
                label: PackLabel::Computed { .. },
                ..
            }
            | PackItem::Expand { .. } => return None,
        }
    }
    let arity = u8::try_from(call.args.len()).ok()?;
    Some(encode_selector(&call.method, &labels, SignatureKind::Method(arity)))
}

fn receiver_is_binding(call: &MethodCallExpr, lowering: &ModuleLoweringSemantics, binding: &BindingId) -> bool {
    expr_is_binding(&call.object, lowering, binding)
}

fn replacement_argument_is_binding(call: &MethodCallExpr, lowering: &ModuleLoweringSemantics, binding: &BindingId) -> bool {
    if call.args.len() != 3 {
        return false;
    }
    match &call.args[2] {
        PackItem::Positional { expr, .. } => expr_is_binding(expr, lowering, binding),
        _ => false,
    }
}

fn single_positional_argument(call: &MethodCallExpr) -> Option<&Expr> {
    if call.args.len() != 1 {
        return None;
    }
    match &call.args[0] {
        PackItem::Positional { expr, .. } => Some(expr),
        _ => None,
    }
}

fn expr_is_binding(expr: &Expr, lowering: &ModuleLoweringSemantics, binding: &BindingId) -> bool {
    let Expr::Var { range, .. } = expr else {
        return false;
    };
    lowering.bindings.get(range) == Some(binding)
}

fn semantic_use_ranges(lowering: &ModuleLoweringSemantics, binding: &BindingId, declaration_pattern: SourceRange) -> Vec<SourceRange> {
    lowering
        .bindings
        .iter()
        .filter_map(|(range, attached)| (attached == binding && *range != declaration_pattern).then_some(*range))
        .collect()
}

fn uses_inside(statement: SourceRange, uses: &[SourceRange]) -> Vec<SourceRange> {
    uses.iter().copied().filter(|range| statement.contains_range(range)).collect()
}

#[cfg(test)]
mod tests {
    use super::uses_inside;
    use telos_common::range::SourceRange;

    #[test]
    fn source_range_use_accounting_is_exact() {
        let statement = SourceRange::new(10, 30);
        let uses = vec![SourceRange::new(12, 13), SourceRange::new(20, 22), SourceRange::new(40, 41)];
        assert_eq!(uses_inside(statement, &uses), vec![SourceRange::new(12, 13), SourceRange::new(20, 22)]);
    }
}
