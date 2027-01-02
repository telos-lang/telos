use crate::checker::context::CheckingContext;
use crate::checker::typed_expr::TypedExpression;
use crate::identity::{BindingId, CallableId, PredicateId};
use crate::proof_fact::{ProofFact, ProofFactSet};
use crate::types::id::TypeId;
use telos_ast::ast::{BinaryOp, Expr, PackItem, UnaryOp};

/// Extracts proof-predicate facts for one condition outcome.
///
/// This is intentionally independent of value-predicate extraction: only the
/// three compiler-owned proof predicates recorded by the checker are eligible,
/// and structural classifier conformances remain non-refining in v1.
pub fn extract_proof_facts(ctx: &CheckingContext<'_>, condition: &Expr, truth: bool) -> ProofFactSet {
    match condition {
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Not) => extract_proof_facts(ctx, &unary.expr, !truth),
        Expr::Binary(binary) if matches!(binary.op, BinaryOp::And) && truth => {
            let mut facts = extract_proof_facts(ctx, &binary.left, true);
            facts.extend(&extract_proof_facts(ctx, &binary.right, true));
            facts
        }
        // TDR-0106: the false side of `or` is prune-only. Nested `not` can
        // turn operand facts positive, so demote them before they escape.
        Expr::Binary(binary) if matches!(binary.op, BinaryOp::Or) && !truth => {
            let mut facts = extract_proof_facts(ctx, &binary.left, false);
            facts.extend(&extract_proof_facts(ctx, &binary.right, false));
            facts.into_prune_only()
        }
        Expr::Binary(binary) if matches!(binary.op, BinaryOp::And | BinaryOp::Or) => ProofFactSet::new(),
        _ => extract_direct_proof_fact(ctx, condition, truth),
    }
}

/// Extracts facts that may be recorded on a checker flow path for the active
/// evaluation phase. Open runtime predicates are diagnosed separately and do
/// not contribute branch assumptions because the runtime layout has no slot
/// for them.
pub fn extract_flow_proof_facts(ctx: &CheckingContext<'_>, condition: &Expr, truth: bool) -> ProofFactSet {
    let mut facts = extract_proof_facts(ctx, condition, truth);
    if ctx.phase != crate::checker::context::EvaluationPhase::Runtime {
        return facts;
    }

    let open_ranges = open_proof_predicate_ranges(ctx, condition);
    if open_ranges.is_empty() {
        return facts;
    }
    let open_expressions = ctx
        .proof_predicates
        .values()
        .filter(|resolution| open_ranges.contains(&resolution.range))
        .map(|resolution| resolution.expression)
        .collect::<std::collections::BTreeSet<_>>();
    let positive_to_remove = facts
        .positive
        .iter()
        .filter(|fact| facts.positive_origins.get(*fact).is_some_and(|origin| open_expressions.contains(origin)))
        .cloned()
        .collect::<Vec<_>>();
    for fact in positive_to_remove {
        facts.positive.remove(&fact);
        facts.positive_origins.remove(&fact);
    }
    let negative_to_remove = facts
        .negative
        .iter()
        .filter(|fact| facts.negative_origins.get(*fact).is_some_and(|origin| open_expressions.contains(origin)))
        .cloned()
        .collect::<Vec<_>>();
    for fact in negative_to_remove {
        facts.negative.remove(&fact);
        facts.negative_origins.remove(&fact);
    }
    let prune_only_to_remove = facts
        .prune_only
        .iter()
        .filter(|fact| facts.prune_only_origins.get(*fact).is_some_and(|origin| open_expressions.contains(origin)))
        .cloned()
        .collect::<Vec<_>>();
    for fact in prune_only_to_remove {
        facts.prune_only.remove(&fact);
        facts.prune_only_origins.remove(&fact);
    }
    facts
}

/// Finds open, compiler-owned proof predicates occurring directly in a
/// boolean condition. The result is limited to the condition shapes that may
/// refine in v1; aliases and opaque boolean expressions remain non-refining.
pub fn open_proof_predicate_ranges(ctx: &CheckingContext<'_>, condition: &Expr) -> Vec<telos_common::range::SourceRange> {
    fn collect(ctx: &CheckingContext<'_>, condition: &Expr, ranges: &mut Vec<telos_common::range::SourceRange>) {
        match condition {
            Expr::Unary(unary) if matches!(unary.op, UnaryOp::Not) => collect(ctx, &unary.expr, ranges),
            Expr::Binary(binary) if matches!(binary.op, BinaryOp::And | BinaryOp::Or) => {
                collect(ctx, &binary.left, ranges);
                collect(ctx, &binary.right, ranges);
            }
            Expr::TypeForm(_) => {
                let Some(resolution) = proof_predicate_resolution_at(ctx, condition.range()) else {
                    return;
                };
                if proof_goal_is_open(ctx, &resolution.goal) {
                    ranges.push(resolution.range);
                }
            }
            _ => {}
        }
    }

    let mut ranges = Vec::new();
    collect(ctx, condition, &mut ranges);
    ranges.sort();
    ranges.dedup();
    ranges
}

fn proof_goal_is_open(ctx: &CheckingContext<'_>, goal: &crate::checker::proof_predicate::ProofPredicateGoal) -> bool {
    use crate::checker::proof_predicate::ProofPredicateGoal;

    fn type_is_open(ctx: &CheckingContext<'_>, ty: TypeId) -> bool {
        matches!(ctx.store.get(ty), crate::types::store::TypeData::SelfType(_)) || crate::checker::associated::contains_any_type_parameter(ctx.store, ty)
    }

    fn term_is_open(ctx: &CheckingContext<'_>, term: &crate::types::parameter::TypeTerm) -> bool {
        match term {
            crate::types::parameter::TypeTerm::Canonical(ty) => type_is_open(ctx, *ty),
            crate::types::parameter::TypeTerm::SelfType(_) | crate::types::parameter::TypeTerm::Infer(_) => true,
        }
    }

    match goal {
        ProofPredicateGoal::Equivalent { left, right } => type_is_open(ctx, *left) || type_is_open(ctx, *right),
        ProofPredicateGoal::Subtype { lower, upper } => type_is_open(ctx, *lower) || type_is_open(ctx, *upper),
        ProofPredicateGoal::Conforms { key } => {
            is_refining_conformance(ctx, key) && (term_is_open(ctx, &key.subject) || key.trait_ref.arguments.iter().copied().any(|ty| type_is_open(ctx, ty)))
        }
    }
}

fn proof_predicate_resolution_at<'a>(
    ctx: &'a CheckingContext<'_>,
    range: telos_common::range::SourceRange,
) -> Option<&'a crate::checker::proof_predicate::ProofPredicateResolution> {
    let mut matches = ctx.proof_predicates.values().filter(|resolution| resolution.range == range);
    let resolution = matches.next()?;
    matches.next().is_none().then_some(resolution)
}

fn extract_direct_proof_fact(ctx: &CheckingContext<'_>, condition: &Expr, truth: bool) -> ProofFactSet {
    // Proof predicates are represented as type-form expressions. This also
    // prevents an unrelated Bool expression with a coincident source range
    // from consuming another expression's checked resolution.
    if !matches!(condition, Expr::TypeForm(_)) {
        return ProofFactSet::new();
    }
    let Some(resolution) = proof_predicate_resolution_at(ctx, condition.range()) else {
        return ProofFactSet::new();
    };

    let fact = match &resolution.goal {
        crate::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => ProofFact::equal(*left, *right),
        crate::checker::proof_predicate::ProofPredicateGoal::Subtype { lower, upper } => ProofFact::Subtype { lower: *lower, upper: *upper },
        crate::checker::proof_predicate::ProofPredicateGoal::Conforms { key } if is_refining_conformance(ctx, key) => ProofFact::Conforms { key: key.clone() },
        crate::checker::proof_predicate::ProofPredicateGoal::Conforms { .. } => return ProofFactSet::new(),
    };

    let mut facts = ProofFactSet::new();
    if truth {
        facts.insert_positive(fact, resolution.expression);
    } else {
        facts.insert_negative(fact, resolution.expression);
    }
    facts
}

fn is_refining_conformance(ctx: &CheckingContext<'_>, key: &crate::generic_evidence::GenericConformanceKey) -> bool {
    let declaration = &key.trait_ref.declaration;
    let has_trait_surface = ctx
        .conformance_semantics
        .is_some_and(|semantics| semantics.trait_surfaces.get(declaration).is_some())
        || ctx.trait_surface.is_some_and(|surface| &surface.declaration == declaration);
    !is_structural_classifier_declaration(declaration) && has_trait_surface
}

fn is_structural_classifier_declaration(declaration: &crate::identity::DeclarationId) -> bool {
    let structural = crate::core_surface::identity::StructuralUniverseIds::new();
    declaration == &structural.product
        || declaration == &structural.ordered_product
        || declaration == &structural.unordered_product
        || declaration == &structural.sum
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PredicateAuthority {
    /// The condition itself supplies a runtime/compiler-trusted observation.
    AuthoritativeObservation,
    /// Refinement depends on existing formal knowledge and may not strengthen it.
    DerivedFilter,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrustedFlowPredicate {
    pub predicate: FlowPredicate,
    pub authority: PredicateAuthority,
}

/// A formal predicate asserted on a control flow path.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum FlowPredicate {
    /// Binding is known to be an instance of `target`.
    IsInstance { binding: BindingId, target: TypeId },
    /// Binding is known NOT to be an instance of `target`.
    IsNotInstance { binding: BindingId, target: TypeId },
    /// Binding is known to be nil/Unit.
    IsNil { binding: BindingId },
    /// Binding is known not to be nil.
    NotNil { binding: BindingId },
    /// Binding is known to equal a specific value/type.
    Equal { binding: BindingId, target: TypeId },
    /// Binding is known NOT to equal a specific value/type.
    NotEqual { binding: BindingId, target: TypeId },
    /// Binding equals a literal constant.
    EqualLiteral { binding: BindingId, literal: String },
    /// Binding does not equal a literal constant.
    NotEqualLiteral { binding: BindingId, literal: String },
    /// Ordered comparison predicate (e.g. `amount > 0`).
    OrderedPredicate { binding: BindingId, op: String, threshold: i64 },
    /// Condition is true on this branch.
    Truthy { binding: BindingId },
    /// Condition is false on this branch.
    Falsy { binding: BindingId },
    /// Binding is known to understand the given canonical selector on this branch (`SURF-UNDERSTANDS-INTRINSIC`).
    Understands { binding: BindingId, selector: Box<str> },
}

impl FlowPredicate {
    /// Returns the lexical binding identity affected by this predicate, if any.
    pub fn binding(&self) -> Option<BindingId> {
        match self {
            FlowPredicate::IsInstance { binding, .. }
            | FlowPredicate::IsNotInstance { binding, .. }
            | FlowPredicate::IsNil { binding }
            | FlowPredicate::NotNil { binding }
            | FlowPredicate::Equal { binding, .. }
            | FlowPredicate::NotEqual { binding, .. }
            | FlowPredicate::EqualLiteral { binding, .. }
            | FlowPredicate::NotEqualLiteral { binding, .. }
            | FlowPredicate::OrderedPredicate { binding, .. }
            | FlowPredicate::Truthy { binding }
            | FlowPredicate::Falsy { binding }
            | FlowPredicate::Understands { binding, .. } => Some(*binding),
        }
    }

    /// Logical inversion of this predicate on an alternate branch.
    pub fn invert(&self) -> Option<Self> {
        match self {
            FlowPredicate::IsInstance { binding, target } => Some(FlowPredicate::IsNotInstance {
                binding: *binding,
                target: *target,
            }),
            FlowPredicate::IsNotInstance { binding, target } => Some(FlowPredicate::IsInstance {
                binding: *binding,
                target: *target,
            }),
            FlowPredicate::IsNil { binding } => Some(FlowPredicate::NotNil { binding: *binding }),
            FlowPredicate::NotNil { binding } => Some(FlowPredicate::IsNil { binding: *binding }),
            FlowPredicate::Equal { binding, target } => Some(FlowPredicate::NotEqual {
                binding: *binding,
                target: *target,
            }),
            FlowPredicate::NotEqual { binding, target } => Some(FlowPredicate::Equal {
                binding: *binding,
                target: *target,
            }),
            FlowPredicate::EqualLiteral { binding, literal } => Some(FlowPredicate::NotEqualLiteral {
                binding: *binding,
                literal: literal.clone(),
            }),
            FlowPredicate::NotEqualLiteral { binding, literal } => Some(FlowPredicate::EqualLiteral {
                binding: *binding,
                literal: literal.clone(),
            }),
            FlowPredicate::Truthy { binding } => Some(FlowPredicate::Falsy { binding: *binding }),
            FlowPredicate::Falsy { binding } => Some(FlowPredicate::Truthy { binding: *binding }),
            FlowPredicate::Understands { .. } => None,
            FlowPredicate::OrderedPredicate { binding, op, threshold } => {
                let inv_op = match op.as_str() {
                    ">" => "<=",
                    "<" => ">=",
                    ">=" => "<",
                    "<=" => ">",
                    "==" => "!=",
                    "!=" => "==",
                    _ => return None,
                };
                Some(FlowPredicate::OrderedPredicate {
                    binding: *binding,
                    op: inv_op.into(),
                    threshold: *threshold,
                })
            }
        }
    }

    /// Wraps this predicate with authoritative runtime observation authority.
    pub fn authoritative(self) -> TrustedFlowPredicate {
        TrustedFlowPredicate {
            predicate: self,
            authority: PredicateAuthority::AuthoritativeObservation,
        }
    }

    /// Wraps this predicate with derived filtering authority.
    pub fn derived(self) -> TrustedFlowPredicate {
        TrustedFlowPredicate {
            predicate: self,
            authority: PredicateAuthority::DerivedFilter,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PredicateEntry {
    pub id: PredicateId,
    pub predicate: FlowPredicate,
}

/// Extracts a direct flow predicate from a conditional expression without authority validation.
pub fn extract_predicate_shape(ctx: &mut CheckingContext<'_>, expr: &Expr, truth: bool) -> Option<FlowPredicate> {
    match expr {
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Not) => extract_predicate_shape(ctx, &unary.expr, !truth),
        Expr::MethodCall(call) => match call.method.as_str() {
            "==" => {
                let Expr::Var { value: name, .. } = &call.object else { return None };
                let binding = ctx.lookup_binding_info(name)?.id;
                let arg = call.args.first()?;
                let PackItem::Positional { expr: rhs, .. } = arg else { return None };
                match rhs {
                    Expr::Var { value: rname, .. } if rname == "None" => {
                        if truth {
                            Some(FlowPredicate::IsNil { binding })
                        } else {
                            Some(FlowPredicate::NotNil { binding })
                        }
                    }
                    Expr::Int { digits, .. } => {
                        if truth {
                            Some(FlowPredicate::EqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        } else {
                            Some(FlowPredicate::NotEqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        }
                    }
                    _ => None,
                }
            }
            "!=" => {
                let Expr::Var { value: name, .. } = &call.object else { return None };
                let binding = ctx.lookup_binding_info(name)?.id;
                let arg = call.args.first()?;
                let PackItem::Positional { expr: rhs, .. } = arg else { return None };
                match rhs {
                    Expr::Var { value: rname, .. } if rname == "None" => {
                        if truth {
                            Some(FlowPredicate::NotNil { binding })
                        } else {
                            Some(FlowPredicate::IsNil { binding })
                        }
                    }
                    Expr::Int { digits, .. } => {
                        if truth {
                            Some(FlowPredicate::NotEqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        } else {
                            Some(FlowPredicate::EqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        }
                    }
                    _ => None,
                }
            }
            _ => None,
        },
        Expr::Binary(binary) => match binary.op {
            BinaryOp::Equal | BinaryOp::Same => {
                if let Expr::Var { value: name, .. } = &binary.left {
                    let binding = ctx.lookup_binding_info(name)?.id;
                    if let Expr::Var { value: rname, .. } = &binary.right {
                        if rname == "None" {
                            return if truth {
                                Some(FlowPredicate::IsNil { binding })
                            } else {
                                Some(FlowPredicate::NotNil { binding })
                            };
                        }
                    } else if let Expr::Int { digits, .. } = &binary.right {
                        return if truth {
                            Some(FlowPredicate::EqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        } else {
                            Some(FlowPredicate::NotEqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        };
                    }
                } else if let Expr::Var { value: name, .. } = &binary.right {
                    let binding = ctx.lookup_binding_info(name)?.id;
                    if let Expr::Var { value: lname, .. } = &binary.left {
                        if lname == "None" {
                            return if truth {
                                Some(FlowPredicate::IsNil { binding })
                            } else {
                                Some(FlowPredicate::NotNil { binding })
                            };
                        }
                    }
                }
                None
            }
            BinaryOp::NotEqual => {
                if let Expr::Var { value: name, .. } = &binary.left {
                    let binding = ctx.lookup_binding_info(name)?.id;
                    if let Expr::Var { value: rname, .. } = &binary.right {
                        if rname == "None" {
                            return if truth {
                                Some(FlowPredicate::NotNil { binding })
                            } else {
                                Some(FlowPredicate::IsNil { binding })
                            };
                        }
                    } else if let Expr::Int { digits, .. } = &binary.right {
                        return if truth {
                            Some(FlowPredicate::NotEqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        } else {
                            Some(FlowPredicate::EqualLiteral {
                                binding,
                                literal: digits.clone(),
                            })
                        };
                    }
                } else if let Expr::Var { value: name, .. } = &binary.right {
                    let binding = ctx.lookup_binding_info(name)?.id;
                    if let Expr::Var { value: lname, .. } = &binary.left {
                        if lname == "None" {
                            return if truth {
                                Some(FlowPredicate::IsNil { binding })
                            } else {
                                Some(FlowPredicate::NotNil { binding })
                            };
                        }
                    }
                }
                None
            }
            BinaryOp::GreaterThan | BinaryOp::GreaterThanOrEqual | BinaryOp::LessThan | BinaryOp::LessThanOrEqual => {
                if let Expr::Var { value: name, .. } = &binary.left {
                    let binding = ctx.lookup_binding_info(name)?.id;
                    if let Expr::Int { digits, .. } = &binary.right {
                        if let Ok(threshold) = digits.parse::<i64>() {
                            let op_str = match binary.op {
                                BinaryOp::GreaterThan => {
                                    if truth {
                                        ">"
                                    } else {
                                        "<="
                                    }
                                }
                                BinaryOp::GreaterThanOrEqual => {
                                    if truth {
                                        ">="
                                    } else {
                                        "<"
                                    }
                                }
                                BinaryOp::LessThan => {
                                    if truth {
                                        "<"
                                    } else {
                                        ">="
                                    }
                                }
                                BinaryOp::LessThanOrEqual => {
                                    if truth {
                                        "<="
                                    } else {
                                        ">"
                                    }
                                }
                                _ => unreachable!(),
                            };
                            return Some(FlowPredicate::OrderedPredicate {
                                binding,
                                op: op_str.into(),
                                threshold,
                            });
                        }
                    }
                }
                None
            }
            _ => None,
        },
        Expr::Var { value: name, .. } => {
            let binding = ctx.lookup_binding_info(name)?.id;
            if truth {
                Some(FlowPredicate::Truthy { binding })
            } else {
                Some(FlowPredicate::Falsy { binding })
            }
        }
        _ => None,
    }
}

/// On the path that actually evaluated the right operand, discard any left
/// facts its execution could have invalidated before applying its fresh tests.
fn refine_evaluated_right(ctx: &mut CheckingContext<'_>, right: &Expr, condition_typed: &TypedExpression, truth: bool) {
    crate::checker::expression::invalidate_condition_writes(ctx, right);
    refine_flow_for_condition(ctx, right, condition_typed, truth);
}

/// Recursively refines `ctx.flow` for a compound Boolean condition (`not`, `and`, `or`,
/// `is`, `is not`, `matches`, `not matches`, `TDR-0106` proof predicates, and canonical
/// leaf predicates).
pub fn refine_flow_for_condition(ctx: &mut CheckingContext<'_>, condition: &Expr, condition_typed: &TypedExpression, truth: bool) {
    match condition {
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Not) => {
            refine_flow_for_condition(ctx, &unary.expr, condition_typed, !truth);
        }
        Expr::Binary(binary) if matches!(binary.op, BinaryOp::And) => {
            if truth {
                refine_flow_for_condition(ctx, &binary.left, condition_typed, true);
                refine_evaluated_right(ctx, &binary.right, condition_typed, true);
            } else {
                let base = ctx.flow.clone();
                // False side of `L and R`: either `L` is false, or `L` is true and `R` is false.
                ctx.flow = base.clone();
                refine_flow_for_condition(ctx, &binary.left, condition_typed, false);
                let l_false = ctx.flow.clone();

                ctx.flow = base;
                refine_flow_for_condition(ctx, &binary.left, condition_typed, true);
                refine_evaluated_right(ctx, &binary.right, condition_typed, false);
                let r_false = ctx.flow.clone();

                if let Ok(joined) = ctx.join_flow_states(&[l_false.clone(), r_false.clone()]) {
                    ctx.flow = joined;
                } else {
                    ctx.flow = l_false;
                }
            }
        }
        Expr::Binary(binary) if matches!(binary.op, BinaryOp::Or) => {
            if truth {
                let base = ctx.flow.clone();
                // True side of `L or R`: either `L` is true, or `L` is false and `R` is true.
                ctx.flow = base.clone();
                refine_flow_for_condition(ctx, &binary.left, condition_typed, true);
                let l_true = ctx.flow.clone();

                ctx.flow = base.clone();
                refine_flow_for_condition(ctx, &binary.left, condition_typed, false);
                refine_evaluated_right(ctx, &binary.right, condition_typed, true);
                let r_true = ctx.flow.clone();

                if let Ok(mut joined) = ctx.join_flow_states(&[l_true.clone(), r_true]) {
                    // TDR-0106: positive proof facts cannot escape across `or`.
                    joined.proofs.demote_positive_not_in(&base.proofs);
                    ctx.flow = joined;
                } else {
                    ctx.flow = base;
                }
            } else {
                let entry_proofs = ctx.flow.proofs.clone();
                refine_flow_for_condition(ctx, &binary.left, condition_typed, false);
                refine_evaluated_right(ctx, &binary.right, condition_typed, false);
                // TDR-0106: false side of `or` is prune-only for newly introduced proof facts.
                ctx.flow.proofs.demote_positive_not_in(&entry_proofs);
            }
        }
        Expr::MatchTest(mt) => {
            let Expr::Var { value: name, .. } = mt.subject.as_ref() else {
                return;
            };
            let Some(binding) = ctx.lookup_binding_info(name).map(|b| b.id) else {
                return;
            };
            let Some(resolution) = ctx.match_test_resolutions.values().find(|r| r.source_range == mt.range) else {
                return;
            };
            let effective_positive = truth != resolution.negated;
            let target = if effective_positive {
                resolution.positive_refinement
            } else {
                resolution.negative_refinement
            };
            if let Some(target) = target {
                ctx.apply_flow_predicate(&FlowPredicate::IsInstance { binding, target }.authoritative());
            }
        }
        Expr::ComparisonChain(chain) if truth => {
            for (i, op) in chain.operators.iter().enumerate() {
                if matches!(op, telos_ast::ast::RelationOp::Understands)
                    && let Some(lhs) = chain.operands.get(i)
                    && let Some(rhs) = chain.operands.get(i + 1)
                    && let Expr::Var { value: name, .. } = lhs
                    && let Some(binding) = ctx.lookup_binding_info(name).map(|b| b.id)
                    && let Expr::Symbol(symbol) = rhs
                    && let Ok(selector) = telos_ast::selector::exact_symbol_spelling(&symbol.kind)
                {
                    ctx.apply_flow_predicate(
                        &FlowPredicate::Understands {
                            binding,
                            selector: selector.into_boxed_str(),
                        }
                        .authoritative(),
                    );
                }
            }
        }
        _ => {
            if let Some(predicate) = extract_trusted_predicate(ctx, condition, condition_typed, truth) {
                ctx.apply_flow_predicate(&predicate);
            }
            let proof_facts = extract_flow_proof_facts(ctx, condition, truth);
            ctx.flow.proofs.extend(&proof_facts);
        }
    }
}

/// Extracts a trusted flow predicate only when semantic identity authorizes formal proof.
pub fn extract_trusted_predicate(
    ctx: &mut CheckingContext<'_>,
    condition: &Expr,
    condition_typed: &TypedExpression,
    truth: bool,
) -> Option<TrustedFlowPredicate> {
    // Type-membership facts come only from certified `Expr::TypeTest`
    // analysis (type-tests.md §29); no selector named `is` grants them.
    if let Some(type_test) = crate::checker::type_test::trusted_type_test_predicate(ctx, condition, truth) {
        return Some(type_test);
    }
    let predicate = extract_predicate_shape(ctx, condition, truth)?;
    let callable = resolve_predicate_callable(ctx, condition, condition_typed);
    match &predicate {
        FlowPredicate::IsInstance { .. } | FlowPredicate::IsNotInstance { .. } => None,
        FlowPredicate::IsNil { .. }
        | FlowPredicate::NotNil { .. }
        | FlowPredicate::Equal { .. }
        | FlowPredicate::NotEqual { .. }
        | FlowPredicate::EqualLiteral { .. }
        | FlowPredicate::NotEqualLiteral { .. } => {
            if is_canonical_equality(ctx, callable.as_ref()) {
                Some(TrustedFlowPredicate {
                    predicate,
                    authority: PredicateAuthority::DerivedFilter,
                })
            } else {
                None
            }
        }
        FlowPredicate::OrderedPredicate { .. } => {
            if is_canonical_ordered_comparison(ctx, callable.as_ref()) {
                Some(TrustedFlowPredicate {
                    predicate,
                    authority: PredicateAuthority::DerivedFilter,
                })
            } else {
                None
            }
        }
        FlowPredicate::Truthy { .. } | FlowPredicate::Falsy { .. } => {
            if matches!(condition, Expr::Var { .. }) {
                Some(TrustedFlowPredicate {
                    predicate,
                    authority: PredicateAuthority::DerivedFilter,
                })
            } else {
                None
            }
        }
        FlowPredicate::Understands { .. } => None,
    }
}

fn resolve_predicate_callable(ctx: &mut CheckingContext<'_>, condition: &Expr, condition_typed: &TypedExpression) -> Option<CallableId> {
    if let Some(ref callable) = condition_typed.callable {
        if is_canonical_equality(ctx, Some(callable)) || is_canonical_ordered_comparison(ctx, Some(callable)) {
            return Some(callable.clone());
        }
    }
    match condition {
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Not) => match &unary.expr {
            Expr::MethodCall(call) => {
                let Expr::Var { value: name, .. } = &call.object else { return None };
                let binding = ctx.lookup_binding_info(name)?;
                let receiver_ty = ctx
                    .flow
                    .get_current_type(binding.id)
                    .and_then(|k| k.ty())
                    .or_else(|| ctx.core_type(&ctx.core_ids.object.clone()))?;
                let selector = telos_common::selector::Selector::method(call.method.as_str(), vec![telos_common::selector::SelectorSlot::Positional]).ok()?;
                let target = ctx.resolve_dispatch_target(receiver_ty, &selector, crate::dispatch::DispatchLookup::Normal);
                if let crate::dispatch::ResolvedDispatchResult::Found(found) = target {
                    Some(found.callable)
                } else {
                    None
                }
            }
            Expr::Binary(binary) => {
                let op_name = match binary.op {
                    BinaryOp::Equal | BinaryOp::Same => "==",
                    BinaryOp::NotEqual => "!=",
                    BinaryOp::LessThan => "<",
                    BinaryOp::LessThanOrEqual => "<=",
                    BinaryOp::GreaterThan => ">",
                    BinaryOp::GreaterThanOrEqual => ">=",
                    _ => return None,
                };
                let name = if let Expr::Var { value: name, .. } = &binary.left {
                    name
                } else if let Expr::Var { value: name, .. } = &binary.right {
                    name
                } else {
                    return None;
                };
                let binding = ctx.lookup_binding_info(name)?;
                let receiver_ty = ctx
                    .flow
                    .get_current_type(binding.id)
                    .and_then(|k| k.ty())
                    .or_else(|| ctx.core_type(&ctx.core_ids.object.clone()))?;
                let selector = telos_common::selector::Selector::method(op_name, vec![telos_common::selector::SelectorSlot::Positional]).ok()?;
                let target = ctx.resolve_dispatch_target(receiver_ty, &selector, crate::dispatch::DispatchLookup::Normal);
                if let crate::dispatch::ResolvedDispatchResult::Found(found) = target {
                    Some(found.callable)
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => condition_typed.callable.clone(),
    }
}

fn is_canonical_equality(ctx: &CheckingContext<'_>, callable: Option<&CallableId>) -> bool {
    let Some(callable) = callable else { return false };
    let telos_common::selector::SelectorBase::Named(ref name) = callable.selector.base else {
        return false;
    };
    let owner = callable.declaration_owner();
    (owner == &ctx.core_ids.object
        || owner == &ctx.core_ids.bool_
        || owner == &ctx.core_ids.int
        || owner == &ctx.core_ids.float
        || owner == &ctx.core_ids.string
        || owner == &ctx.core_ids.symbol
        || owner == &ctx.core_ids.number)
        && matches!(name.as_str(), "==" | "!=" | "equals" | "same")
}

fn is_canonical_ordered_comparison(ctx: &CheckingContext<'_>, callable: Option<&CallableId>) -> bool {
    let Some(callable) = callable else { return false };
    let telos_common::selector::SelectorBase::Named(ref name) = callable.selector.base else {
        return false;
    };
    let owner = callable.declaration_owner();
    (owner == &ctx.core_ids.int || owner == &ctx.core_ids.float || owner == &ctx.core_ids.number) && matches!(name.as_str(), "<" | "<=" | ">" | ">=" | "<=>")
}

#[cfg(test)]
mod proof_fact_extraction_tests {
    use super::*;
    use crate::checker::proof_predicate::{ProofPredicateGoal, ProofPredicateResolution};
    use crate::declarations::DeclarationTypeTable;
    use crate::generic_evidence::GenericConformanceKey;
    use crate::identity::{BodyId, ExpressionId, LocalExpressionId, ModuleId};
    use crate::traits::TraitRef;
    use crate::types::annotation::SimpleTypeResolver;
    use crate::types::parameter::TypeTerm;
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::TypeStore;
    use telos_ast::ast::{BinaryExpr, TypeAnnotation, TypeAnnotationExpr, UnaryExpr};
    use telos_common::range::SourceRange;

    fn range(start: usize, end: usize) -> SourceRange {
        SourceRange::new(start, end)
    }

    fn proof_expr(source_range: SourceRange) -> Expr {
        Expr::TypeForm(Box::new(TypeAnnotation {
            expr: TypeAnnotationExpr::Unit { range: source_range },
            range: source_range,
        }))
    }

    fn record_goal(ctx: &mut CheckingContext<'_>, local_id: u32, source_range: SourceRange, goal: ProofPredicateGoal) {
        let expression = ExpressionId::new(BodyId(9), LocalExpressionId(local_id));
        ctx.proof_predicates.insert(
            expression,
            ProofPredicateResolution {
                expression,
                range: source_range,
                goal,
                result_type: TypeId(0),
            },
        );
    }

    #[test]
    fn structural_classifier_declarations_are_never_refining() {
        let structural = crate::core_surface::identity::StructuralUniverseIds::new();
        for declaration in [structural.product, structural.ordered_product, structural.unordered_product, structural.sum] {
            assert!(is_structural_classifier_declaration(&declaration));
        }

        let nominal_trait = crate::identity::DeclarationId::new(crate::identity::ModuleId::universe_root(), "NominalTrait".into());
        assert!(!is_structural_classifier_declaration(&nominal_trait));
    }

    #[test]
    fn condition_shapes_follow_proof_fact_truth_table() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());

        let p_range = range(10, 15);
        let q_range = range(20, 25);
        let p = ProofPredicateGoal::Equivalent {
            left: TypeId(2),
            right: TypeId(8),
        };
        let q = ProofPredicateGoal::Subtype {
            lower: TypeId(3),
            upper: TypeId(9),
        };
        record_goal(&mut ctx, 0, p_range, p.clone());
        record_goal(&mut ctx, 1, q_range, q.clone());
        let p_fact = ProofFact::equal(TypeId(2), TypeId(8));
        let q_fact = ProofFact::Subtype {
            lower: TypeId(3),
            upper: TypeId(9),
        };

        let not_p = Expr::Unary(Box::new(UnaryExpr {
            op: UnaryOp::Not,
            op_range: None,
            expr: proof_expr(p_range),
            range: range(9, 16),
        }));
        let not_true = extract_proof_facts(&ctx, &not_p, true);
        assert!(not_true.positive.is_empty());
        assert_eq!(not_true.negative, [p_fact.clone()].into());
        let not_false = extract_proof_facts(&ctx, &not_p, false);
        assert_eq!(not_false.positive, [p_fact.clone()].into());
        assert!(not_false.negative.is_empty());

        let conjunction = Expr::Binary(Box::new(BinaryExpr {
            op: BinaryOp::And,
            op_range: None,
            left: proof_expr(p_range),
            right: proof_expr(q_range),
            range: range(9, 26),
        }));
        let and_true = extract_proof_facts(&ctx, &conjunction, true);
        assert_eq!(and_true.positive, [p_fact.clone(), q_fact.clone()].into());
        assert!(and_true.negative.is_empty());
        assert!(extract_proof_facts(&ctx, &conjunction, false).positive.is_empty());
        assert!(extract_proof_facts(&ctx, &conjunction, false).negative.is_empty());

        let disjunction = Expr::Binary(Box::new(BinaryExpr {
            op: BinaryOp::Or,
            op_range: None,
            left: proof_expr(p_range),
            right: proof_expr(q_range),
            range: range(9, 26),
        }));
        let or_false = extract_proof_facts(&ctx, &disjunction, false);
        assert!(or_false.positive.is_empty());
        assert_eq!(or_false.negative, [p_fact.clone(), q_fact.clone()].into());

        // `(not P) or (not Q)` false implies P and Q, but only for pruning.
        let not_q = Expr::Unary(Box::new(UnaryExpr {
            op: UnaryOp::Not,
            op_range: None,
            expr: proof_expr(q_range),
            range: range(19, 26),
        }));
        let negated_disjunction = Expr::Binary(Box::new(BinaryExpr {
            op: BinaryOp::Or,
            op_range: None,
            left: not_p.clone(),
            right: not_q,
            range: range(9, 26),
        }));
        let nested_false = extract_proof_facts(&ctx, &negated_disjunction, false);
        assert!(nested_false.positive.is_empty());
        assert_eq!(nested_false.prune_only, [p_fact.clone(), q_fact.clone()].into());
        let negated_or_true = Expr::Unary(Box::new(UnaryExpr {
            op: UnaryOp::Not,
            op_range: None,
            expr: negated_disjunction,
            range: range(5, 26),
        }));
        assert!(extract_proof_facts(&ctx, &negated_or_true, true).positive.is_empty());
        let _ = (p_fact, q_fact);
        assert!(extract_proof_facts(&ctx, &disjunction, true).positive.is_empty());
        assert!(extract_proof_facts(&ctx, &disjunction, true).negative.is_empty());
    }

    #[test]
    fn extraction_fails_closed_for_aliases_structural_classifiers_and_missing_surfaces() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());

        let alias_range = range(30, 35);
        record_goal(
            &mut ctx,
            0,
            alias_range,
            ProofPredicateGoal::Equivalent {
                left: TypeId(1),
                right: TypeId(2),
            },
        );
        let alias = Expr::Var {
            value: "ok".into(),
            range: alias_range,
        };
        assert!(extract_proof_facts(&ctx, &alias, true).positive.is_empty());

        let structural = crate::core_surface::identity::StructuralUniverseIds::new();
        let structural_range = range(40, 48);
        record_goal(
            &mut ctx,
            1,
            structural_range,
            ProofPredicateGoal::Conforms {
                key: GenericConformanceKey::new(TypeTerm::Canonical(TypeId(5)), TraitRef::new(structural.product, Vec::<TypeId>::new())),
            },
        );
        assert!(extract_proof_facts(&ctx, &proof_expr(structural_range), true).positive.is_empty());

        let nominal_range = range(50, 60);
        let nominal = crate::identity::DeclarationId::new(ModuleId::universe_root(), "NominalTrait".into());
        record_goal(
            &mut ctx,
            2,
            nominal_range,
            ProofPredicateGoal::Conforms {
                key: GenericConformanceKey::new(TypeTerm::Canonical(TypeId(5)), TraitRef::new(nominal, Vec::<TypeId>::new())),
            },
        );
        // A conformance goal cannot refine without an available trait surface.
        assert!(extract_proof_facts(&ctx, &proof_expr(nominal_range), true).positive.is_empty());
    }
}
