use crate::bytecode::Bytecode;
use crate::compiler::lib::Compiler;
use crate::compiler::lib::error::CompilerError;
use crate::compiler::lib::scope::BareNameResolution;
use crate::modules::semantic_lowering::{ExecutablePattern, LoweringSiteKind, MatchLoweringSpec};
use telos_ast::ast::{Expr, MatchArmBody, MatchExpr};
use telos_common::range::SourceRange;

impl<'vm> Compiler<'vm> {
    pub(crate) fn compile_match_expr(&mut self, node: MatchExpr) -> Result<(), CompilerError> {
        let range = node.range;
        let spec = self
            .lowering()
            .and_then(|l| {
                l.matches
                    .iter()
                    .find(|(site, _)| site.range == range && site.kind == LoweringSiteKind::Match)
                    .map(|(_, spec)| spec.clone())
            })
            .ok_or(CompilerError::MissingMatchLoweringSemantics(range))?;

        self.compile_match_with_spec(node, spec)
    }

    fn compile_match_with_spec(&mut self, node: MatchExpr, spec: MatchLoweringSpec) -> Result<(), CompilerError> {
        let range = node.range;
        self.begin_scope();

        let active_variant = if let Expr::Var { value, .. } = &*node.value {
            let sym = self.vm.interner.intern(value);
            if let BareNameResolution::Local(slot) = self.resolve_bare_name(sym) {
                self.active_virtual_product(slot).cloned()
            } else {
                None
            }
        } else {
            None
        };

        let has_case_witness_use = self.lowering().is_some_and(|lowering| {
            lowering
                .case_trait_invocations
                .values()
                .any(|site| site.match_range == range && site.callable == spec.callable && site.match_expression == spec.expression)
        });
        if has_case_witness_use && active_variant.is_some() {
            return Err(CompilerError::Message("case witness requires a materialized match scrutinee".into()));
        }
        if let Some(active_variant) = active_variant {
            if let super::product_opt::VirtualProductKind::Variant { variant: known_variant } = &active_variant.shape.kind {
                let result_slot = self.reserve_pack_scratch("$match_result", range)?;
                let mut end_jumps = Vec::new();

                for (arm_idx, arm) in node.arms.into_iter().enumerate() {
                    let arm_spec = spec.arms.get(arm_idx).ok_or(CompilerError::InvalidExecutablePattern(arm.range))?;

                    self.begin_scope();
                    let frame = self.setup_pattern_frame(&arm_spec.bindings, &arm_spec.pattern, arm.range)?;

                    let mut failure_jumps = Vec::new();
                    self.emit_virtual_variant_pattern(&arm_spec.pattern, &active_variant, known_variant, &frame, &mut failure_jumps, arm.range)?;

                    let arm_scratch_count = self.functions.last().unwrap().num_locals - frame.scope_start as usize;

                    // Success path: commit bindings to visible locals
                    self.commit_pattern_frame(&frame, arm.range)?;

                    if let Some(guard) = arm.guard {
                        let guard_class = arm_spec.guard.unwrap_or(telos_semantic::match_semantics::GuardClassification::RuntimeDependent);
                        if matches!(guard_class, telos_semantic::match_semantics::GuardClassification::ProvenFalse) {
                            failure_jumps.push(self.emit_forward_jump(Bytecode::Jump, guard.range));
                        } else if !matches!(&*guard.condition, Expr::Boolean { value: true, .. }) {
                            self.compile_expr(*guard.condition)?;
                            let guard_fail = self.emit_forward_jump(Bytecode::JumpIfFalse, guard.range);
                            failure_jumps.push(guard_fail);
                        }
                    }

                    // Compile arm branch (inline for block, expr otherwise)
                    self.compile_match_branch(arm.branch, arm.range)?;
                    self.emit(Bytecode::SetLocal(result_slot), arm.range);
                    self.emit(Bytecode::Pop, arm.range);

                    self.end_scope(arm.range);
                    self.emit_release_scratch_range(frame.scope_start, arm_scratch_count, arm.range);

                    let jump_end = self.emit_forward_jump(Bytecode::Jump, arm.range);
                    end_jumps.push(jump_end);

                    // Failure path: next arm
                    let next_arm_label = self.chunk_len();
                    for jump in failure_jumps {
                        self.patch_forward_jump_to(jump, next_arm_label);
                    }
                    self.emit_release_scratch_range(frame.scope_start, arm_scratch_count, arm.range);
                }

                // Exhaustive match internal fallthrough trap
                self.emit(Bytecode::MatchInvariantFailure, range);

                let end_label = self.chunk_len();
                for jump in end_jumps {
                    self.patch_forward_jump_to(jump, end_label);
                }

                // Put result on top of operand stack
                self.emit(Bytecode::GetLocal(result_slot), range);

                self.emit_release_scratch_range(result_slot, 1, range);
                self.end_scope(range);
                return Ok(());
            }
        }

        // 1. Evaluate scrutinee exactly once and store in $match_scrutinee.
        // The temporary witness scope lets the variable emitter attach the
        // exact scrutinee BindingRead to its actual GetLocal instruction.
        let scrutinee_anchor_arm = match node.value.as_ref() {
            Expr::Var { range: scrutinee_range, .. }
                if spec.scrutinee_expression.is_some() && spec.scrutinee_binding_read.is_some() && spec.scrutinee_range == Some(*scrutinee_range) =>
            {
                self.lowering().and_then(|lowering| {
                    lowering
                        .case_trait_invocations
                        .values()
                        .find(|site| site.callable == spec.callable && site.match_expression == spec.expression && site.match_range == range)
                        .map(|site| site.arm_index)
                })
            }
            _ => None,
        };
        if let Some(arm_index) = scrutinee_anchor_arm {
            self.functions.last_mut().unwrap().case_witness_scopes.push(super::state::CaseWitnessScope {
                match_range: range,
                match_expression: spec.expression,
                callable: spec.callable.clone(),
                arm_index,
                case_local: 0,
            });
            let compiled_scrutinee = self.compile_expr(*node.value);
            self.functions.last_mut().unwrap().case_witness_scopes.pop();
            compiled_scrutinee?;
        } else {
            self.compile_expr(*node.value)?;
        }
        let scrutinee_slot = self.reserve_pack_scratch("$match_scrutinee", range)?;
        self.emit(Bytecode::SetLocal(scrutinee_slot), range);
        self.emit(Bytecode::Pop, range);

        // 2. Reserve $match_result local for branch value join
        let result_slot = self.reserve_pack_scratch("$match_result", range)?;

        let mut end_jumps = Vec::new();

        for (arm_idx, arm) in node.arms.into_iter().enumerate() {
            let arm_spec = spec.arms.get(arm_idx).ok_or(CompilerError::InvalidExecutablePattern(arm.range))?;

            self.begin_scope();
            let frame = self.setup_pattern_frame(&arm_spec.bindings, &arm_spec.pattern, arm.range)?;

            let mut failure_jumps = Vec::new();
            let case_pattern = self.lowering().and_then(|lowering| {
                let mut case_sites = lowering.case_trait_invocations.values().filter(|site| {
                    site.callable == spec.callable
                        && site.match_expression == spec.expression
                        && site.match_range == range
                        && site.arm_index == arm_spec.arm_index
                });
                use crate::modules::semantic_lowering::CaseTraitOperandProducer;
                let first = case_sites.next()?;
                let mut bindings = std::collections::BTreeSet::new();
                let checked_call_carrier = |producer| -> Option<Option<telos_semantic::identity::BindingId>> {
                    let call_site = lowering.checked_case_call_sites.get(&(first.callable.clone(), producer))?;
                    if call_site.callable != first.callable
                        || call_site.match_expression != first.match_expression
                        || call_site.arm_index != first.arm_index
                        || call_site.variant != first.variant
                    {
                        return None;
                    }
                    Some(
                        call_site
                            .argument_reads
                            .iter()
                            .find(|read| read.expression == call_site.transfer.carrier.argument_expression)
                            .map(|carrier| carrier.binding),
                    )
                };
                for site in std::iter::once(first).chain(case_sites) {
                    if site.variant != first.variant {
                        return None;
                    }
                    for operand in [&site.left, &site.right] {
                        match &operand.producer {
                            CaseTraitOperandProducer::BindingRead { binding } => {
                                if let Some(init) = lowering.checked_case_result_initializations.get(&(first.callable.clone(), *binding)) {
                                    if let Some(carrier_binding) = checked_call_carrier(init.producer)? {
                                        bindings.insert(carrier_binding);
                                    }
                                } else {
                                    bindings.insert(*binding);
                                }
                            }
                            CaseTraitOperandProducer::CheckedCall { producer } => {
                                if let Some(carrier_binding) = checked_call_carrier(*producer)? {
                                    bindings.insert(carrier_binding);
                                }
                            }
                            CaseTraitOperandProducer::Unsupported => {}
                        }
                    }
                }
                Some(super::patterns::CasePatternAnchorContext {
                    callable: first.callable.clone(),
                    match_expression: first.match_expression,
                    arm_index: first.arm_index,
                    variant: first.variant.clone(),
                    bindings,
                })
            });
            if let Some(case_pattern) = case_pattern.as_ref() {
                self.emit_executable_pattern_for_case(&arm_spec.pattern, scrutinee_slot, &frame, &mut failure_jumps, arm.range, case_pattern)?;
            } else {
                self.emit_executable_pattern(&arm_spec.pattern, scrutinee_slot, &frame, &mut failure_jumps, arm.range)?;
            }

            let arm_scratch_count = self.functions.last().unwrap().num_locals - frame.scope_start as usize;

            // Success path: commit bindings to visible locals
            self.commit_pattern_frame(&frame, arm.range)?;

            // Evaluate match guard after committing staged bindings (`guards-and-coverage.md` §1.1, R9).
            // Non-trivial `ProvenTrue` guards still execute so side effects are preserved.
            let mut guard_failure_jumps = Vec::new();
            let mut guard_proven_false = false;
            if let Some(guard) = arm.guard {
                let guard_class = arm_spec.guard.unwrap_or(telos_semantic::match_semantics::GuardClassification::RuntimeDependent);
                if matches!(guard_class, telos_semantic::match_semantics::GuardClassification::ProvenFalse) {
                    guard_proven_false = true;
                } else if !matches!(&*guard.condition, Expr::Boolean { value: true, .. }) {
                    self.compile_expr(*guard.condition)?;
                    guard_failure_jumps.push(self.emit_forward_jump(Bytecode::JumpIfFalse, guard.range));
                }
            }

            // Compile arm branch (inline for block, expr otherwise)
            if guard_proven_false {
                guard_failure_jumps.push(self.emit_forward_jump(Bytecode::Jump, arm.range));
            } else {
                self.functions.last_mut().unwrap().case_witness_scopes.push(super::state::CaseWitnessScope {
                    match_range: range,
                    match_expression: spec.expression,
                    callable: spec.callable.clone(),
                    arm_index: arm_spec.arm_index,
                    case_local: scrutinee_slot,
                });
                self.compile_match_branch(arm.branch, arm.range)?;
                self.functions.last_mut().unwrap().case_witness_scopes.pop();
                self.emit(Bytecode::SetLocal(result_slot), arm.range);
                self.emit(Bytecode::Pop, arm.range);
            }

            let captured_to_close: Vec<u16> = {
                let func = self.functions.last().unwrap();
                frame
                    .visible_slots
                    .iter()
                    .copied()
                    .filter(|&slot| func.locals.get(slot as usize).is_some_and(|local| local.is_captured))
                    .collect()
            };

            self.end_scope(arm.range);
            self.emit_release_scratch_range(frame.scope_start, arm_scratch_count, arm.range);

            let jump_end = self.emit_forward_jump(Bytecode::Jump, arm.range);
            end_jumps.push(jump_end);

            // Failure path: close any upvalues captured by a failing guard, then release scratch and try next arm
            let next_arm_label = self.chunk_len();
            for jump in failure_jumps {
                self.patch_forward_jump_to(jump, next_arm_label);
            }
            if !guard_failure_jumps.is_empty() {
                let guard_fail_label = self.chunk_len();
                for jump in guard_failure_jumps {
                    self.patch_forward_jump_to(jump, guard_fail_label);
                }
                for slot in captured_to_close {
                    self.emit(Bytecode::CloseUpvalue(slot), arm.range);
                }
            }
            self.emit_release_scratch_range(frame.scope_start, arm_scratch_count, arm.range);
        }

        // Exhaustive match internal fallthrough trap
        self.emit(Bytecode::MatchInvariantFailure, range);

        let end_label = self.chunk_len();
        for jump in end_jumps {
            self.patch_forward_jump_to(jump, end_label);
        }

        // Put result on top of operand stack
        self.emit(Bytecode::GetLocal(result_slot), range);

        self.emit_release_scratch_range(scrutinee_slot, 2, range);
        self.end_scope(range);
        Ok(())
    }

    fn compile_match_branch(&mut self, branch: MatchArmBody, _range: SourceRange) -> Result<(), CompilerError> {
        match branch {
            MatchArmBody::Block(block) => self.compile_inline_lexical_body(block.body, block.range),
            MatchArmBody::Expression(expr) => self.compile_expr(*expr),
        }
    }

    fn emit_virtual_variant_pattern(
        &mut self,
        pattern: &ExecutablePattern,
        active_variant: &super::product_opt::ActiveVirtualProduct,
        known_variant: &telos_semantic::identity::VariantId,
        frame: &super::patterns::PatternExecutionFrame,
        failures: &mut Vec<usize>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        match pattern {
            ExecutablePattern::Wildcard => Ok(()),
            ExecutablePattern::Bool(_)
            | ExecutablePattern::Char(_)
            | ExecutablePattern::Int(_)
            | ExecutablePattern::String(_)
            | ExecutablePattern::Symbol(_)
            | ExecutablePattern::IntRange { .. }
            | ExecutablePattern::CharRange { .. }
            | ExecutablePattern::SelectorPattern(_) => {
                failures.push(self.emit_forward_jump(Bytecode::Jump, range));
                Ok(())
            }
            ExecutablePattern::Binding { .. } => Err(CompilerError::Message("cannot bind whole unmaterialized variant in pattern".to_string())),
            ExecutablePattern::Variant { candidates } => {
                let matching_candidate = candidates.iter().find(|c| c.variant == *known_variant);
                let Some(candidate) = matching_candidate else {
                    let fail_jump = self.emit_forward_jump(Bytecode::Jump, range);
                    failures.push(fail_jump);
                    return Ok(());
                };

                for field_proj in candidate.fields.iter() {
                    if matches!(field_proj.child, ExecutablePattern::Wildcard) {
                        continue;
                    }
                    if let ExecutablePattern::Binding { binding_index, .. } = &field_proj.child {
                        if let Some(&stage_slot) = frame.staging_slots.get(*binding_index as usize) {
                            let leaf_slot = active_variant.head_slot + field_proj.slot;
                            self.emit(Bytecode::GetLocal(leaf_slot), range);
                            self.emit(Bytecode::SetLocal(stage_slot), range);
                            self.emit(Bytecode::Pop, range);
                        }
                        continue;
                    }

                    // Structured or refutable child
                    let child_temp = self.reserve_pack_scratch("$variant_child", range)?;
                    let leaf_slot = active_variant.head_slot + field_proj.slot;
                    self.emit(Bytecode::GetLocal(leaf_slot), range);
                    self.emit(Bytecode::SetLocal(child_temp), range);
                    self.emit(Bytecode::Pop, range);

                    self.emit_executable_pattern(&field_proj.child, child_temp, frame, failures, range)?;
                }
                Ok(())
            }
            ExecutablePattern::Or { alternatives } => {
                let mut alt_success_jumps = Vec::new();
                let alt_count = alternatives.len();

                for (idx, alt) in alternatives.iter().enumerate() {
                    let is_last = idx == alt_count - 1;
                    let mut alt_failures = Vec::new();

                    self.emit_virtual_variant_pattern(alt, active_variant, known_variant, frame, &mut alt_failures, range)?;

                    if !is_last {
                        let succ_jump = self.emit_forward_jump(Bytecode::Jump, range);
                        alt_success_jumps.push(succ_jump);

                        let next_alt_label = self.chunk_len();
                        for j in alt_failures {
                            self.patch_forward_jump_to(j, next_alt_label);
                        }
                    } else {
                        failures.extend(alt_failures);
                    }
                }

                let success_label = self.chunk_len();
                for j in alt_success_jumps {
                    self.patch_forward_jump_to(j, success_label);
                }

                Ok(())
            }
            _ => Err(CompilerError::InvalidExecutablePattern(range)),
        }
    }
}
