use crate::bytecode::Bytecode;
use crate::modules::semantic_lowering::{ExecutableBindingSpec, ExecutablePattern};
use crate::value::Value;
use telos_ast::ast::{MapPatternKey, Pattern};
use telos_common::range::SourceRange;

use super::Compiler;
use super::error::CompilerError;

/// Tracks local variable slots and staging scratch slots for a pattern execution frame.
pub(crate) struct PatternExecutionFrame {
    pub(crate) scope_start: u16,
    pub(crate) visible_slots: Vec<u16>,
    pub(crate) deferred_visible_names: Vec<crate::interner::Symbol>,
    pub(crate) binding_ids: Vec<telos_semantic::identity::BindingId>,
    pub(crate) staging_slots: Vec<u16>,
    pub(crate) temp_slots: Vec<u16>,
}

pub(crate) struct CasePatternAnchorContext {
    pub(crate) callable: telos_semantic::identity::CallableId,
    pub(crate) match_expression: telos_semantic::identity::ExpressionId,
    pub(crate) arm_index: u32,
    pub(crate) variant: telos_semantic::identity::VariantId,
    pub(crate) bindings: std::collections::BTreeSet<telos_semantic::identity::BindingId>,
}

pub(crate) fn count_pattern_temp_depth(pattern: &ExecutablePattern) -> usize {
    match pattern {
        ExecutablePattern::Wildcard
        | ExecutablePattern::Bool(_)
        | ExecutablePattern::Char(_)
        | ExecutablePattern::Int(_)
        | ExecutablePattern::String(_)
        | ExecutablePattern::Symbol(_)
        | ExecutablePattern::IntRange { .. }
        | ExecutablePattern::CharRange { .. }
        | ExecutablePattern::SelectorPattern(_)
        | ExecutablePattern::Binding { .. } => 0,
        ExecutablePattern::TypeTest { inner, .. } => count_pattern_temp_depth(inner),
        ExecutablePattern::Variant { candidates } => candidates
            .iter()
            .map(|c| {
                c.fields
                    .iter()
                    .map(|f| {
                        if matches!(f.child, ExecutablePattern::Wildcard | ExecutablePattern::Binding { .. }) {
                            0
                        } else {
                            1 + count_pattern_temp_depth(&f.child)
                        }
                    })
                    .max()
                    .unwrap_or(0)
            })
            .max()
            .unwrap_or(0),
        ExecutablePattern::Product { fields, .. } => fields.iter().map(|(_, child)| 1 + count_pattern_temp_depth(child)).max().unwrap_or(0),
        ExecutablePattern::Tuple {
            entries,
            pos_rest,
            lab_rest,
            complete_rest,
        } => {
            let entries_depth = entries.iter().map(|entry| 1 + count_pattern_temp_depth(&entry.child)).max().unwrap_or(0);
            let rest_depth = [pos_rest, lab_rest, complete_rest]
                .into_iter()
                .flatten()
                .filter(|r| !matches!(r.as_ref(), ExecutablePattern::Wildcard))
                .map(|r| 1 + count_pattern_temp_depth(r))
                .max()
                .unwrap_or(0);
            entries_depth.max(rest_depth)
        }
        ExecutablePattern::List { elements, rest, .. } => {
            let elem_max = elements.iter().map(|e| 1 + count_pattern_temp_depth(e)).max().unwrap_or(0);
            let rest_max = rest
                .as_ref()
                .filter(|r| !matches!(r.as_ref(), ExecutablePattern::Wildcard))
                .map_or(0, |r| 1 + count_pattern_temp_depth(r));
            elem_max.max(rest_max)
        }
        ExecutablePattern::Record { entries, rest } => {
            let entries_depth = entries.iter().map(|(_, e)| 2 + count_pattern_temp_depth(e)).max().unwrap_or(0);
            let rest_depth = rest
                .as_ref()
                .filter(|r| !matches!(r.as_ref(), ExecutablePattern::Wildcard))
                .map_or(0, |r| 1 + count_pattern_temp_depth(r));
            entries_depth.max(rest_depth)
        }
        ExecutablePattern::Map { entries, .. } => entries.iter().map(|(_, e)| 2 + count_pattern_temp_depth(e)).max().unwrap_or(0),
        ExecutablePattern::Or { alternatives } => alternatives.iter().map(count_pattern_temp_depth).max().unwrap_or(0),
    }
}

impl<'vm> Compiler<'vm> {
    pub(crate) fn pattern_site_spec(
        &self,
        kind: crate::modules::semantic_lowering::LoweringSiteKind,
        range: SourceRange,
    ) -> Result<crate::modules::semantic_lowering::PatternSiteLoweringSpec, CompilerError> {
        self.lowering()
            .and_then(|l| {
                l.pattern_sites
                    .iter()
                    .find(|(site, _)| site.range == range && site.kind == kind)
                    .map(|(_, spec)| spec.clone())
            })
            .ok_or(CompilerError::MissingPatternSiteLoweringSemantics(range))
    }

    pub(crate) fn match_test_spec(&self, range: SourceRange) -> Result<crate::modules::semantic_lowering::MatchTestLoweringSpec, CompilerError> {
        self.lowering()
            .and_then(|l| {
                l.match_tests
                    .iter()
                    .find(|(site, _)| site.range == range && site.kind == crate::modules::semantic_lowering::LoweringSiteKind::MatchTest)
                    .map(|(_, spec)| spec.clone())
            })
            .ok_or(CompilerError::MissingPatternSiteLoweringSemantics(range))
    }

    /// Sets up visible locals, staging scratch slots, and evaluation temporaries for pattern matching.
    pub(crate) fn setup_pattern_frame(
        &mut self,
        bindings: &[ExecutableBindingSpec],
        pattern: &ExecutablePattern,
        range: SourceRange,
    ) -> Result<PatternExecutionFrame, CompilerError> {
        let scope_start = self.functions.last().unwrap().num_locals as u16;
        let mut visible_slots = Vec::with_capacity(bindings.len());
        let mut deferred_visible_names = Vec::with_capacity(bindings.len());
        let mut binding_ids = Vec::with_capacity(bindings.len());
        let mut staging_slots = Vec::with_capacity(bindings.len());

        for binding in bindings {
            let symbol = self.vm.interner.intern(&binding.name);
            let source_name = self.vm.resolve_symbol(symbol);
            if telos_modules::DunderPolicy::default()
                .validate_user_declaration(source_name, telos_modules::DunderRole::Binding)
                .is_err()
            {
                return Err(CompilerError::Message(format!("dunder name '{source_name}' is language-reserved")));
            }
            if source_name != "_" {
                let func = self.functions.last().unwrap();
                let depth = func.scope_depth;
                if func
                    .locals
                    .iter()
                    .rev()
                    .take_while(|local| local.depth == depth)
                    .any(|local| local.name == symbol)
                    || self.static_const_scopes.last().is_some_and(|s| s.contains(&symbol))
                    || deferred_visible_names.contains(&symbol)
                {
                    return Err(CompilerError::BindingRedeclared(source_name.to_string()));
                }
            }
            // Reserve visible pattern slots under a synthetic scratch name until
            // `commit_pattern_frame` so a binding like `target is target` never
            // shadows the outer runtime carrier while matching the pattern.
            let scratch_name = self.fresh_scratch_symbol("$pattern_visible");
            self.add_local(scratch_name, false)?;
            let visible_slot = (self.functions.last().unwrap().num_locals - 1) as u16;
            self.emit(Bytecode::ReserveScratchLocal(visible_slot), binding.range);
            visible_slots.push(visible_slot);
            deferred_visible_names.push(symbol);
            binding_ids.push(binding.binding);

            let staging_slot = self.reserve_pack_scratch("$pattern_stage", binding.range)?;
            staging_slots.push(staging_slot);
        }

        let temp_depth = count_pattern_temp_depth(pattern);
        let mut temp_slots = Vec::with_capacity(temp_depth);
        for _ in 0..temp_depth {
            let temp_slot = self.reserve_pack_scratch("$pattern_temp", range)?;
            temp_slots.push(temp_slot);
        }

        Ok(PatternExecutionFrame {
            scope_start,
            visible_slots,
            deferred_visible_names,
            binding_ids,
            staging_slots,
            temp_slots,
        })
    }

    /// Commits staged binding values into visible locals upon complete pattern success.
    pub(crate) fn commit_pattern_frame(&mut self, frame: &PatternExecutionFrame, range: SourceRange) -> Result<(), CompilerError> {
        if !frame.deferred_visible_names.is_empty() {
            let func = self.functions.last_mut().unwrap();
            for (&visible_slot, &symbol) in frame.visible_slots.iter().zip(frame.deferred_visible_names.iter()) {
                let index = visible_slot as usize;
                func.locals[index].name = symbol;
                func.local_names[index] = symbol;
            }
        }
        for (visible_slot, staging_slot) in frame.visible_slots.iter().zip(frame.staging_slots.iter()) {
            self.emit(Bytecode::GetLocal(*staging_slot), range);
            self.emit(Bytecode::SetLocal(*visible_slot), range);
            self.emit(Bytecode::Pop, range);
        }
        Ok(())
    }

    /// Emits one checker-certified semantic membership operation. Expression
    /// `is` and pattern `name is T` both call this path, so the runtime
    /// membership kernel and metadata-pool handling cannot diverge.
    pub(crate) fn emit_type_test_operation_on_stack(
        &mut self,
        operation: &crate::modules::semantic_lowering::TypeTestLoweringOperation,
        negated: bool,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        match operation {
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Constant(result) => {
                self.emit(Bytecode::Pop, range);
                let observed = *result ^ negated;
                self.emit(if observed { Bytecode::True } else { Bytecode::False }, range);
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::NominalAncestry { classes } => {
                let count = u16::try_from(classes.len()).map_err(|_| CompilerError::MissingTypeTestLowering(range))?;
                for class in classes.iter() {
                    self.emit_declaration_class_reference(class, range)?;
                }
                self.emit(Bytecode::TypeTestClasses { count, negated }, range);
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Reified(target) => {
                let pool = &mut self.functions.last_mut().expect("active compiler function").chunk.executable_semantics;
                let index = u16::try_from(pool.type_tests.len()).map_err(|_| CompilerError::MissingTypeTestLowering(range))?;
                pool.type_tests.push(target.clone());
                self.emit(Bytecode::TypeTestReified { index, negated }, range);
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::Surface(surface_spec) => {
                let index = self
                    .functions
                    .last_mut()
                    .and_then(|function| function.chunk.add_type_test_surface(surface_spec.clone()))
                    .ok_or(CompilerError::MissingTypeTestLowering(range))?;
                self.emit(Bytecode::TypeTestSurface { index, negated }, range);
            }
            crate::modules::semantic_lowering::TypeTestLoweringOperation::RuntimeCarrier(_) => {
                return Err(CompilerError::MissingTypeTestLowering(range));
            }
        }
        Ok(())
    }

    /// Emits test and staging code for an ExecutablePattern.
    pub(crate) fn emit_executable_pattern(
        &mut self,
        pattern: &ExecutablePattern,
        value_slot: u16,
        frame: &PatternExecutionFrame,
        failures: &mut Vec<usize>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        self.emit_executable_pattern_at_depth(pattern, value_slot, frame, failures, 0, range, None)
    }

    pub(crate) fn emit_executable_pattern_for_case(
        &mut self,
        pattern: &ExecutablePattern,
        value_slot: u16,
        frame: &PatternExecutionFrame,
        failures: &mut Vec<usize>,
        range: SourceRange,
        case: &CasePatternAnchorContext,
    ) -> Result<(), CompilerError> {
        self.emit_executable_pattern_at_depth(pattern, value_slot, frame, failures, 0, range, Some(case))
    }

    fn emit_executable_pattern_at_depth(
        &mut self,
        pattern: &ExecutablePattern,
        value_slot: u16,
        frame: &PatternExecutionFrame,
        failures: &mut Vec<usize>,
        depth: usize,
        range: SourceRange,
        case: Option<&CasePatternAnchorContext>,
    ) -> Result<(), CompilerError> {
        match pattern {
            ExecutablePattern::Wildcard => Ok(()),
            ExecutablePattern::Bool(value) => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                if *value {
                    self.emit(Bytecode::True, range);
                } else {
                    self.emit(Bytecode::False, range);
                }
                self.emit(Bytecode::Same, range);
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::Char(value) => {
                let constant = self.add_constant(crate::value::Value::char(*value), range)?;
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(Bytecode::Constant(constant), range);
                self.emit(Bytecode::Same, range);
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::Int(value) => {
                let runtime_val = match value.try_to_i64() {
                    Some(i) => crate::value::Value::int(i),
                    None => Value::obj(self.vm.heap.alloc(crate::heap::Object::LargeInt(value.to_bigint()))),
                };
                let constant = self.add_constant(runtime_val, range)?;
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(Bytecode::Constant(constant), range);
                self.emit(Bytecode::Same, range);
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::String(value) => {
                let string_val = self.vm.alloc_string_value(value.as_ref().to_string());
                let constant = self.add_constant(string_val, range)?;
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(Bytecode::Constant(constant), range);
                self.emit(Bytecode::Same, range);
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::Symbol(value) => {
                let sym = self.vm.interner.intern(value.as_ref());
                let constant = self.add_constant(Value::symbol(sym), range)?;
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(Bytecode::Constant(constant), range);
                self.emit(Bytecode::Same, range);
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::IntRange { lower, upper, inclusive_upper } => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                if let Some(lo) = lower {
                    let runtime_val = match lo.try_to_i64() {
                        Some(i) => crate::value::Value::int(i),
                        None => Value::obj(self.vm.heap.alloc(crate::heap::Object::LargeInt(lo.to_bigint()))),
                    };
                    let constant = self.add_constant(runtime_val, range)?;
                    self.emit(Bytecode::Constant(constant), range);
                }
                if let Some(hi) = upper {
                    let runtime_val = match hi.try_to_i64() {
                        Some(i) => crate::value::Value::int(i),
                        None => Value::obj(self.vm.heap.alloc(crate::heap::Object::LargeInt(hi.to_bigint()))),
                    };
                    let constant = self.add_constant(runtime_val, range)?;
                    self.emit(Bytecode::Constant(constant), range);
                }
                self.emit(
                    Bytecode::MatchIntRange {
                        has_lower: lower.is_some(),
                        has_upper: upper.is_some(),
                        inclusive_upper: *inclusive_upper,
                    },
                    range,
                );
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::CharRange { min_scalar, max_scalar } => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(Bytecode::MatchCharRange(crate::bytecode::PackedCharRange::new(*min_scalar, *max_scalar)), range);
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::SelectorPattern(pattern) => {
                let pattern_object = crate::heap::SelectorPatternObject::compile(pattern.clone(), &mut self.vm.interner);
                let object = self.vm.heap.alloc(crate::heap::Object::SelectorPattern(Box::new(pattern_object)));
                let constant = self.add_constant(Value::obj(object), range)?;
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(Bytecode::MatchSelectorPattern(constant), range);
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                Ok(())
            }
            ExecutablePattern::Binding { binding_index, .. } => {
                if let Some(&stage_slot) = frame.staging_slots.get(*binding_index as usize) {
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    self.emit(Bytecode::SetLocal(stage_slot), range);
                    self.emit(Bytecode::Pop, range);
                }
                Ok(())
            }
            ExecutablePattern::TypeTest {
                target_binding,
                operation,
                inner,
            } => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                if let crate::modules::semantic_lowering::TypeTestLoweringOperation::RuntimeCarrier(carrier_spec) = operation {
                    let Some((target_name, target_range)) = target_binding else {
                        return Err(CompilerError::MissingTypeTestLowering(range));
                    };
                    self.emit_runtime_carrier_binding_load(target_name, *target_range)?;
                    let pool = &mut self.functions.last_mut().expect("active compiler function").chunk.executable_semantics;
                    let index = u16::try_from(pool.runtime_test_carriers.len()).map_err(|_| CompilerError::MissingTypeTestLowering(range))?;
                    pool.runtime_test_carriers.push(carrier_spec.clone());
                    self.emit(Bytecode::TypeTestRuntime { index, negated: false }, range);
                } else {
                    self.emit_type_test_operation_on_stack(operation, false, range)?;
                }
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                self.emit_executable_pattern_at_depth(inner, value_slot, frame, failures, depth, range, case)
            }
            ExecutablePattern::Variant { candidates } => {
                let mut candidate_success_jumps = Vec::new();
                let candidate_count = candidates.len();

                for (idx, candidate) in candidates.iter().enumerate() {
                    let is_last = idx == candidate_count - 1;
                    let case_candidate = (depth == 0)
                        .then_some(case)
                        .flatten()
                        .filter(|case| candidates.len() == 1 && candidate.variant == case.variant);
                    let var_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_variant_target(&candidate.variant, range)?;

                    // Test IsVariant
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    self.emit(Bytecode::IsVariant(var_idx), range);
                    if let Some(case) = case_candidate {
                        let ip = self.functions.last().unwrap().chunk.code.len() - 1;
                        self.functions.last_mut().unwrap().chunk.register_case_provenance_anchor_at(
                            ip,
                            crate::chunk::CaseProvenanceAnchor {
                                callable: case.callable.clone(),
                                kind: crate::chunk::CaseProvenanceAnchorKind::VariantTest {
                                    match_expression: case.match_expression,
                                    arm_index: case.arm_index,
                                },
                            },
                        )?;
                    }

                    let next_candidate_or_fail = self.emit_forward_jump(Bytecode::JumpIfFalse, range);

                    // Candidate matched: project fields
                    let mut nested_failures = Vec::new();
                    for field_proj in candidate.fields.iter() {
                        if matches!(field_proj.child, ExecutablePattern::Wildcard) {
                            continue;
                        }

                        if let ExecutablePattern::Binding { binding_index, .. } = &field_proj.child {
                            if let Some(&stage_slot) = frame.staging_slots.get(*binding_index as usize) {
                                self.emit(Bytecode::GetLocal(value_slot), range);
                                let payload_ip = self.functions.last().unwrap().chunk.code.len();
                                self.emit(Bytecode::GetVariantPayload(field_proj.slot), range);
                                if let Some(case) = case_candidate
                                    && let Some(&binding) = frame.binding_ids.get(*binding_index as usize)
                                    && case.bindings.contains(&binding)
                                {
                                    self.functions.last_mut().unwrap().chunk.register_case_provenance_anchor_at(
                                        payload_ip,
                                        crate::chunk::CaseProvenanceAnchor {
                                            callable: case.callable.clone(),
                                            kind: crate::chunk::CaseProvenanceAnchorKind::Payload {
                                                match_expression: case.match_expression,
                                                arm_index: case.arm_index,
                                                binding,
                                                field: field_proj.field_id.clone(),
                                            },
                                        },
                                    )?;
                                }
                                self.emit(Bytecode::SetLocal(stage_slot), range);
                                self.emit(Bytecode::Pop, range);
                            }
                            continue;
                        }

                        // Child is refutable or structured: extract to hidden temp and recurse
                        let child_temp = if let Some(&slot) = frame.temp_slots.get(depth) {
                            slot
                        } else {
                            self.reserve_pack_scratch("$variant_child", range)?
                        };
                        self.emit(Bytecode::GetLocal(value_slot), range);
                        self.emit(Bytecode::GetVariantPayload(field_proj.slot), range);
                        self.emit(Bytecode::SetLocal(child_temp), range);
                        self.emit(Bytecode::Pop, range);

                        self.emit_executable_pattern_at_depth(&field_proj.child, child_temp, frame, &mut nested_failures, depth + 1, range, case)?;
                    }

                    if !is_last {
                        let succ_jump = self.emit_forward_jump(Bytecode::Jump, range);
                        candidate_success_jumps.push(succ_jump);

                        let next_label = self.chunk_len();
                        self.patch_forward_jump_to(next_candidate_or_fail, next_label);
                        for j in nested_failures {
                            self.patch_forward_jump_to(j, next_label);
                        }
                    } else {
                        failures.push(next_candidate_or_fail);
                        failures.extend(nested_failures);
                    }
                }

                let success_label = self.chunk_len();
                for j in candidate_success_jumps {
                    self.patch_forward_jump_to(j, success_label);
                }

                Ok(())
            }
            ExecutablePattern::Or { alternatives } => {
                let mut alt_success_jumps = Vec::new();
                let alt_count = alternatives.len();

                for (idx, alt) in alternatives.iter().enumerate() {
                    let is_last = idx == alt_count - 1;
                    let mut alt_failures = Vec::new();

                    self.emit_executable_pattern_at_depth(alt, value_slot, frame, &mut alt_failures, depth, range, case)?;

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
            ExecutablePattern::Product { owner, membership, fields } => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                if let Some(spec) = membership {
                    let pool = &mut self.functions.last_mut().expect("active compiler function").chunk.executable_semantics;
                    let index = u16::try_from(pool.type_tests.len()).map_err(|_| CompilerError::MissingTypeTestLowering(range))?;
                    pool.type_tests.push(spec.clone());
                    self.emit(Bytecode::TypeTestReified { index, negated: false }, range);
                } else {
                    self.emit_route_predicate_class(owner, range)?;
                    self.emit(Bytecode::TypeTestClasses { count: 1, negated: false }, range);
                }
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                for (slot, child) in fields.iter() {
                    if matches!(child, ExecutablePattern::Wildcard) {
                        continue;
                    }
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    self.emit(Bytecode::GetDataComponent(*slot), range);
                    let temp = self.claim_pattern_temp_at_depth(frame, depth, "$product_child", range)?;
                    self.emit_executable_pattern_at_depth(child, temp, frame, failures, depth + 1, range, case)?;
                }
                Ok(())
            }
            ExecutablePattern::Tuple {
                entries,
                pos_rest,
                lab_rest,
                complete_rest,
            } => {
                let min_pos = entries
                    .iter()
                    .filter(|e| matches!(e.coordinate, crate::modules::semantic_lowering::ExecutableTupleCoordinate::Positional { .. }))
                    .count();
                let min_lab = entries
                    .iter()
                    .filter(|e| matches!(e.coordinate, crate::modules::semantic_lowering::ExecutableTupleCoordinate::Labeled { .. }))
                    .count();
                let pos_open = pos_rest.is_some() || complete_rest.is_some();
                let lab_open = lab_rest.is_some() || complete_rest.is_some();
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(
                    Bytecode::MatchTupleShape {
                        min_pos: u16::try_from(min_pos).map_err(|_| CompilerError::Message("tuple pattern too wide".into()))?,
                        pos_open,
                        min_lab: u16::try_from(min_lab).map_err(|_| CompilerError::Message("tuple pattern too wide".into()))?,
                        lab_open,
                    },
                    range,
                );
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                let mut labeled_ord = 0u16;
                for entry in entries.iter() {
                    match &entry.coordinate {
                        crate::modules::semantic_lowering::ExecutableTupleCoordinate::Positional { index } => {
                            if matches!(entry.child, ExecutablePattern::Wildcard) {
                                continue;
                            }
                            self.emit(Bytecode::GetLocal(value_slot), range);
                            self.emit(
                                Bytecode::GetTupleSlot {
                                    labeled: false,
                                    index: *index as u32,
                                },
                                range,
                            );
                            let child = self.claim_pattern_temp_at_depth(frame, depth, "$pattern_tuple_pos", range)?;
                            self.emit_executable_pattern_at_depth(&entry.child, child, frame, failures, depth + 1, range, case)?;
                        }
                        crate::modules::semantic_lowering::ExecutableTupleCoordinate::Labeled { label } => {
                            let label_sym = self.vm.interner.intern(label);
                            let label_const = self.add_constant(Value::symbol(label_sym), range)?;
                            self.emit(Bytecode::GetLocal(value_slot), range);
                            self.emit(
                                Bytecode::CheckTupleLabelAt {
                                    index: labeled_ord,
                                    label: label_const,
                                },
                                range,
                            );
                            failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                            if !matches!(entry.child, ExecutablePattern::Wildcard) {
                                self.emit(Bytecode::GetLocal(value_slot), range);
                                self.emit(
                                    Bytecode::GetTupleSlot {
                                        labeled: true,
                                        index: u32::from(labeled_ord),
                                    },
                                    range,
                                );
                                let child = self.claim_pattern_temp_at_depth(frame, depth, "$pattern_tuple_lab", range)?;
                                self.emit_executable_pattern_at_depth(&entry.child, child, frame, failures, depth + 1, range, case)?;
                            }
                            labeled_ord += 1;
                        }
                    }
                }
                let pos_skip = u16::try_from(min_pos).map_err(|_| CompilerError::Message("tuple pattern too wide".into()))?;
                let lab_skip = u16::try_from(min_lab).map_err(|_| CompilerError::Message("tuple pattern too wide".into()))?;
                for (rest_opt, mode) in [(pos_rest, 0u8), (lab_rest, 1u8), (complete_rest, 2u8)] {
                    if let Some(rest_pat) = rest_opt
                        && !matches!(rest_pat.as_ref(), ExecutablePattern::Wildcard)
                    {
                        self.emit(Bytecode::GetLocal(value_slot), range);
                        self.emit(Bytecode::SliceTupleRest { pos_skip, lab_skip, mode }, range);
                        let child = self.claim_pattern_temp_at_depth(frame, depth, "$pattern_tuple_rest", range)?;
                        self.emit_executable_pattern_at_depth(rest_pat, child, frame, failures, depth + 1, range, case)?;
                    }
                }
                Ok(())
            }
            ExecutablePattern::List { owner_mask, elements, rest } => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(
                    Bytecode::MatchSequenceShape {
                        min_len: u16::try_from(elements.len()).map_err(|_| CompilerError::Message("sequence pattern too wide".into()))?,
                        open: rest.is_some(),
                        owner_mask: *owner_mask,
                    },
                    range,
                );
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                for (index, element) in elements.iter().enumerate() {
                    if matches!(element, ExecutablePattern::Wildcard) {
                        continue;
                    }
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    self.emit(
                        Bytecode::GetSequenceElement(u16::try_from(index).map_err(|_| CompilerError::Message("sequence index too wide".into()))?),
                        range,
                    );
                    let child = self.claim_pattern_temp_at_depth(frame, depth, "$pattern_seq_elem", range)?;
                    self.emit_executable_pattern_at_depth(element, child, frame, failures, depth + 1, range, case)?;
                }
                if let Some(rest_pattern) = rest
                    && !matches!(rest_pattern.as_ref(), ExecutablePattern::Wildcard)
                {
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    self.emit(
                        Bytecode::SliceSequenceRest(u16::try_from(elements.len()).map_err(|_| CompilerError::Message("sequence skip too wide".into()))?),
                        range,
                    );
                    let child = self.claim_pattern_temp_at_depth(frame, depth, "$pattern_seq_rest", range)?;
                    self.emit_executable_pattern_at_depth(rest_pattern, child, frame, failures, depth + 1, range, case)?;
                }
                Ok(())
            }
            ExecutablePattern::Record { entries, rest } => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(
                    Bytecode::MatchRecordShape {
                        min_fields: u16::try_from(entries.len()).map_err(|_| CompilerError::Message("record pattern too wide".into()))?,
                        open: rest.is_some(),
                    },
                    range,
                );
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                for (key, child_pat) in entries.iter() {
                    let key_val = self.field_key_value(key);
                    let key_const = self.add_constant(key_val, range)?;
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    self.emit(Bytecode::Constant(key_const), range);
                    self.emit(Bytecode::TryGetRecordField, range);
                    let found_slot = self.claim_pattern_temp_at_depth(frame, depth, "$record_found", range)?;
                    let val_slot = self.claim_pattern_temp_at_depth(frame, depth + 1, "$record_val", range)?;
                    self.emit(Bytecode::GetLocal(found_slot), range);
                    failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                    if !matches!(child_pat, ExecutablePattern::Wildcard) {
                        self.emit_executable_pattern_at_depth(child_pat, val_slot, frame, failures, depth + 2, range, case)?;
                    }
                }
                if let Some(rest_pat) = rest
                    && !matches!(rest_pat.as_ref(), ExecutablePattern::Wildcard)
                {
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    for (key, _) in entries.iter() {
                        let key_val = self.field_key_value(key);
                        let key_const = self.add_constant(key_val, range)?;
                        self.emit(Bytecode::Constant(key_const), range);
                    }
                    self.emit(
                        Bytecode::SliceRecordRest(u16::try_from(entries.len()).map_err(|_| CompilerError::Message("record pattern too wide".into()))?),
                        range,
                    );
                    let rest_slot = self.claim_pattern_temp_at_depth(frame, depth, "$record_rest", range)?;
                    self.emit_executable_pattern_at_depth(rest_pat, rest_slot, frame, failures, depth + 1, range, case)?;
                }
                Ok(())
            }
            ExecutablePattern::Map { mode, entries } => {
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(
                    Bytecode::MatchMapShape {
                        empty_only: matches!(mode, telos_semantic::match_semantics::MapPatternMode::ExactEmpty),
                    },
                    range,
                );
                failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                for (key_pattern, child_pat) in entries.iter() {
                    let key = self.pattern_key_value(key_pattern);
                    let key_const = self.add_constant(key, range)?;
                    self.emit(Bytecode::GetLocal(value_slot), range);
                    self.emit(Bytecode::Constant(key_const), range);
                    self.emit(Bytecode::TryGetMapStaticKey, range);
                    let found_slot = self.claim_pattern_temp_at_depth(frame, depth, "$map_found", range)?;
                    let val_slot = self.claim_pattern_temp_at_depth(frame, depth + 1, "$map_val", range)?;
                    self.emit(Bytecode::GetLocal(found_slot), range);
                    failures.push(self.emit_forward_jump(Bytecode::JumpIfFalse, range));
                    if !matches!(child_pat, ExecutablePattern::Wildcard) {
                        self.emit_executable_pattern_at_depth(child_pat, val_slot, frame, failures, depth + 2, range, case)?;
                    }
                }
                Ok(())
            }
        }
    }

    // (legacy refutable pattern methods retired in favor of staged ExecutablePattern execution)

    fn emit_required_class_check(&mut self, value_slot: u16, class_name: &str, range: SourceRange) -> Result<(), CompilerError> {
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit_getter_send("class", range)?;
        let class_symbol = self.vm.interner.intern(class_name);
        self.emit_global_reference(class_symbol, range)?;
        self.emit(Bytecode::Same, range);
        self.emit_required_predicate_result(format!("pattern expected {}", class_name), range)?;
        Ok(())
    }

    fn emit_required_predicate(&mut self, value_slot: u16, selector: &str, range: SourceRange) -> Result<(), CompilerError> {
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit_getter_send(selector, range)?;
        self.emit_required_predicate_result(format!("pattern predicate {} failed", selector), range)?;
        Ok(())
    }

    fn emit_required_predicate_result(&mut self, message: String, range: SourceRange) -> Result<(), CompilerError> {
        let skip_raise = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
        let after_raise = self.emit_forward_jump(Bytecode::Jump, range);
        let failure = self.chunk_len();
        self.patch_forward_jump_to(skip_raise, failure);
        self.emit_pattern_mismatch_raise(message, range)?;
        self.patch_forward_jump_to(after_raise, self.chunk_len());
        Ok(())
    }

    fn claim_pattern_temp(&mut self, prefix: &str, range: SourceRange) -> Result<u16, CompilerError> {
        let slot = self.reserve_pack_scratch(prefix, range)?;
        self.emit(Bytecode::SetLocal(slot), range);
        self.emit(Bytecode::Pop, range);
        Ok(slot)
    }

    /// Claims the evaluation temporary at `depth`, pre-reserved by
    /// [`Self::setup_pattern_frame`]. Under-provisioning is a compiler
    /// invariant failure, not permission to allocate a new local in a loop
    /// iteration or while resolving alternative pattern branches.
    fn claim_pattern_temp_at_depth(&mut self, frame: &PatternExecutionFrame, depth: usize, prefix: &str, range: SourceRange) -> Result<u16, CompilerError> {
        let slot = frame
            .temp_slots
            .get(depth)
            .copied()
            .ok_or_else(|| CompilerError::Message(format!("pattern scratch layout under-provisioned for {prefix} at depth {depth}")))?;
        self.emit(Bytecode::SetLocal(slot), range);
        self.emit(Bytecode::Pop, range);
        Ok(slot)
    }

    fn emit_option_value_temp(&mut self, value_slot: u16, range: SourceRange) -> Result<u16, CompilerError> {
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit(Bytecode::Nil, range);
        self.emit_operator_send("unwrapOr", 1, range)?;
        self.claim_pattern_temp("$pattern_option_value", range)
    }

    fn emit_lookup_temp(&mut self, value_slot: u16, key: Value, range: SourceRange) -> Result<u16, CompilerError> {
        self.emit(Bytecode::GetLocal(value_slot), range);
        let key_idx = self.add_constant(key, range)?;
        self.emit(Bytecode::Constant(key_idx), range);
        self.emit_operator_send("get", 1, range)?;
        self.claim_pattern_temp("$pattern_lookup", range)
    }

    fn emit_record_rest_temp(&mut self, value_slot: u16, matched_labels: &[String], range: SourceRange) -> Result<u16, CompilerError> {
        self.emit(Bytecode::NewRecordLiteralBuilder, range);
        let builder_slot = self.claim_pattern_temp("$pattern_record_builder", range)?;

        self.begin_scope();
        let zero = self.add_constant(Value::int(0), range)?;
        self.emit(Bytecode::Constant(zero), range);
        let counter = self.claim_pattern_temp("$pattern_record_index", range)?;
        let loop_start = self.chunk_len();

        self.emit(Bytecode::GetLocal(counter), range);
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit_compiler_internal_getter_send("rawSize", range)?;
        self.emit_operator_send("<", 1, range)?;
        let done = self.emit_forward_jump(Bytecode::JumpIfFalse, range);

        let mut skip_jumps = Vec::new();
        for label in matched_labels {
            let sym = self.vm.interner.intern(label);
            let sym_idx = self.add_constant(Value::symbol(sym), range)?;
            self.emit(Bytecode::GetLocal(value_slot), range);
            self.emit(Bytecode::GetLocal(counter), range);
            self.emit_compiler_internal_operator_send("rawLabelAt", 1, range)?;
            self.emit(Bytecode::Constant(sym_idx), range);
            self.emit_operator_send("!=", 1, range)?;
            let skip_jump = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
            skip_jumps.push(skip_jump);
        }

        self.emit(Bytecode::GetLocal(builder_slot), range);
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit(Bytecode::GetLocal(counter), range);
        self.emit_compiler_internal_operator_send("rawLabelAt", 1, range)?;
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit(Bytecode::GetLocal(counter), range);
        self.emit_compiler_internal_operator_send("rawValueAt", 1, range)?;
        self.emit(Bytecode::RecordLiteralAppend, range);

        let append_end = self.chunk_len();
        for skip_jump in skip_jumps {
            self.patch_forward_jump_to(skip_jump, append_end);
        }

        self.emit(Bytecode::GetLocal(counter), range);
        let one = self.add_constant(Value::int(1), range)?;
        self.emit(Bytecode::Constant(one), range);
        self.emit_operator_send("+", 1, range)?;
        self.emit(Bytecode::SetLocal(counter), range);
        self.emit(Bytecode::Pop, range);
        self.emit_backward_loop(loop_start, range);

        self.patch_forward_jump_to(done, self.chunk_len());
        self.end_scope(range);

        self.emit(Bytecode::GetLocal(builder_slot), range);
        self.emit(Bytecode::FinishRecordLiteral, range);
        self.claim_pattern_temp("$pattern_record_rest", range)
    }

    fn field_key_value(&mut self, key: &telos_semantic::field_key::FieldKey) -> Value {
        match key {
            telos_semantic::field_key::FieldKey::Symbol(s) => Value::symbol(self.vm.interner.intern(s)),
            telos_semantic::field_key::FieldKey::String(s) => self.vm.alloc_string_value(s.as_ref().to_string()),
            telos_semantic::field_key::FieldKey::Int(v) => match v.try_to_i64() {
                Some(i) => Value::int(i),
                None => Value::obj(self.vm.heap.alloc(crate::heap::Object::LargeInt(v.to_bigint()))),
            },
            telos_semantic::field_key::FieldKey::Bool(b) => Value::bool(*b),
        }
    }

    fn pattern_key_value(&mut self, key: &MapPatternKey) -> Value {
        match key {
            MapPatternKey::Symbol(symbol) => Value::symbol(self.vm.interner.intern(symbol)),
            MapPatternKey::Bool(b) => Value::bool(*b),
            MapPatternKey::String(string) => self.vm.alloc_string_value(string.clone()),
            MapPatternKey::Int { digits, radix, negative } => {
                let mut big = num_bigint::BigInt::parse_bytes(digits.as_bytes(), *radix).unwrap_or_default();
                if *negative {
                    big = -big;
                }
                match i64::try_from(&big) {
                    Ok(v) => Value::int(v),
                    Err(_) => Value::obj(self.vm.heap.alloc(crate::heap::Object::LargeInt(big))),
                }
            }
        }
    }

    /// Binds `pattern` against the value currently sitting on top of the
    /// operand stack — the single, shared entry point for every `let`/`const`
    /// binding (U14): a bare [`Pattern::Name`] claims the value directly
    /// (identical to the pre-U14 binding path); a [`Pattern::Tuple`]/
    /// [`Pattern::List`] first claims it into a synthetic scratch local (so
    /// its sub-patterns can read it positionally more than once) and then
    /// recurses through [`Self::compile_pattern_bind_from_slot`].
    ///
    /// `as_global` mirrors ADR-0064's local-vs-global split (module top level
    /// binds a global; anywhere else binds a local) and is threaded unchanged
    /// through every leaf of the pattern, so `let (a, b) = point` at module
    /// scope defines two globals exactly as two sequential `let a = …`/
    /// `let b = …` statements would.
    ///
    /// # Errors
    ///
    /// Returns [`CompilerError::BindingRedeclared`] if a leaf name is already
    /// declared in the same scope (L-3/L-5); otherwise propagates any error
    /// from a nested pattern.
    pub(super) fn compile_pattern_bind_top_of_stack(&mut self, pattern: &Pattern, mutable: bool, as_global: bool) -> Result<(), CompilerError> {
        if let Ok(spec) = self.pattern_site_spec(crate::modules::semantic_lowering::LoweringSiteKind::DeclarationPattern, pattern.range()) {
            return self.compile_certified_product_binding(&spec, mutable, as_global, pattern.range());
        }
        if contains_char_literal(pattern) {
            return Err(CompilerError::InvalidExecutablePattern(pattern.range()));
        }
        match pattern {
            Pattern::Bool { .. } | Pattern::Int { .. } | Pattern::String { .. } | Pattern::Symbol { .. } | Pattern::Selector { .. } | Pattern::Range { .. } => {
                Err(CompilerError::InvalidExecutablePattern(pattern.range()))
            }
            Pattern::Name { name, range } => {
                let name_sym = self.vm.interner.intern(name);
                if as_global {
                    // Module-level (global) variable. Globals never appear in
                    // `functions`, so mutability is tracked in a side map the
                    // assignment path consults (ADR-0064); the same call
                    // rejects a same-scope redeclaration (L-3/L-5).
                    self.declare_global(name_sym, mutable)?;
                    let name_idx = self.add_constant(Value::symbol(name_sym), *range)?;
                    self.emit(Bytecode::DefineGlobal(name_idx), *range);
                } else {
                    // Local variable — record its mutability for the
                    // assignment path (ADR-0064); rejects a same-scope
                    // redeclaration (L-3/L-5).
                    self.add_local(name_sym, mutable)?;
                    let slot = self.functions.last().unwrap().num_locals - 1;
                    self.emit(Bytecode::ReserveScratchLocal(slot as u16), *range);
                    self.emit(Bytecode::SetLocal(slot as u16), *range);
                    self.attach_case_result_initialization_if_present(*range, slot as u16, mutable)?;
                }
                Ok(())
            }
            Pattern::Tuple { range, .. } | Pattern::List { range, .. } | Pattern::Record { range, .. } | Pattern::Map { range, .. } => {
                let slot = self.reserve_pack_scratch("$destructure", *range)?;
                self.emit(Bytecode::SetLocal(slot), *range);
                self.compile_pattern_bind_from_slot(pattern, slot, mutable, as_global)
            }
            Pattern::QualifiedProduct { range, .. } | Pattern::TypeTest { range, .. } => Err(CompilerError::InvalidExecutablePattern(*range)),
            Pattern::Variant(variant_pat) => {
                let slot = self.reserve_pack_scratch("$destructure", variant_pat.range)?;
                self.emit(Bytecode::SetLocal(slot), variant_pat.range);
                self.compile_pattern_bind_from_slot(pattern, slot, mutable, as_global)
            }
            Pattern::Or { .. } | Pattern::Wildcard { .. } => Ok(()),
            Pattern::Char { .. } => Err(CompilerError::InvalidExecutablePattern(pattern.range())),
        }
    }

    /// Execute an irrefutability-certified nominal declaration observation.
    /// Unlike refutable sites, the resulting bindings belong to the enclosing
    /// declaration scope and preserve the declaration's mutability.
    fn compile_certified_product_binding(
        &mut self,
        spec: &crate::modules::semantic_lowering::PatternSiteLoweringSpec,
        mutable: bool,
        as_global: bool,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let scope_start = self.functions.last().unwrap().num_locals as u16;
        let mut visible_slots = Vec::new();
        if !as_global {
            for binding in &spec.bindings {
                let symbol = self.vm.interner.intern(&binding.name);
                self.add_local(symbol, mutable)?;
                let slot = (self.functions.last().unwrap().num_locals - 1) as u16;
                self.emit(Bytecode::ReserveScratchLocal(slot), binding.range);
                visible_slots.push(slot);
            }
        }
        let scratch_start = self.functions.last().unwrap().num_locals as u16;
        let value_slot = self.reserve_pack_scratch("$product_subject", range)?;
        self.emit(Bytecode::SetLocal(value_slot), range);
        let staging_slots = spec
            .bindings
            .iter()
            .map(|_| self.reserve_pack_scratch("$product_stage", range))
            .collect::<Result<Vec<_>, _>>()?;
        let temp_slots = (0..count_pattern_temp_depth(&spec.pattern))
            .map(|_| self.reserve_pack_scratch("$product_temp", range))
            .collect::<Result<Vec<_>, _>>()?;
        let frame = PatternExecutionFrame {
            scope_start,
            visible_slots,
            deferred_visible_names: Vec::new(),
            binding_ids: spec.bindings.iter().map(|binding| binding.binding).collect(),
            staging_slots,
            temp_slots,
        };
        let mut failures = Vec::new();
        self.emit_executable_pattern(&spec.pattern, value_slot, &frame, &mut failures, range)?;
        let success = self.emit_forward_jump(Bytecode::Jump, range);
        let failure = self.chunk_len();
        for jump in failures {
            self.patch_forward_jump_to(jump, failure);
        }
        self.emit(Bytecode::MatchInvariantFailure, range);
        let commit = self.chunk_len();
        self.patch_forward_jump_to(success, commit);
        if as_global {
            for (binding, slot) in spec.bindings.iter().zip(&frame.staging_slots) {
                let symbol = self.vm.interner.intern(&binding.name);
                self.declare_global(symbol, mutable)?;
                let name = self.add_constant(Value::symbol(symbol), binding.range)?;
                self.emit(Bytecode::GetLocal(*slot), binding.range);
                self.emit(Bytecode::DefineGlobal(name), binding.range);
            }
        } else {
            self.commit_pattern_frame(&frame, range)?;
        }
        let scratch_count = self.functions.last().unwrap().num_locals - scratch_start as usize;
        self.release_pack_scratch_from(scratch_start, scratch_count, range);
        if as_global {
            self.emit(Bytecode::Pop, range);
        }
        Ok(())
    }

    /// Binds `pattern` against the value already resident in local `value_slot`
    /// — the recursive workhorse behind [`Self::compile_pattern_bind_top_of_stack`].
    ///
    /// A [`Pattern::Tuple`] requires the scrutinee's `size` to match the
    /// pattern's arity **exactly**; a [`Pattern::List`] with no `*rest`
    /// likewise; a [`Pattern::List`] with `*rest` requires `size` to be **at
    /// least** the fixed element count. Either mismatch raises a clean
    /// `Error` at runtime ([`Self::emit_pattern_arity_check`]) rather than
    /// silently truncating or panicking — the bind is irrefutable (ADR-0046
    /// §2). A non-`Tuple`/`List` scrutinee instead raises the natural
    /// `doesNotUnderstand` miss on the `size`/`at(_)` sends themselves.
    ///
    /// # Errors
    ///
    /// Propagates any error from a nested pattern (see
    /// [`Self::compile_pattern_bind_top_of_stack`]'s `# Errors`).
    fn compile_pattern_bind_from_slot(&mut self, pattern: &Pattern, value_slot: u16, mutable: bool, as_global: bool) -> Result<(), CompilerError> {
        match pattern {
            Pattern::Name { .. } => {
                let range = pattern.range();
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.compile_pattern_bind_top_of_stack(pattern, mutable, as_global)?;
                if !as_global {
                    self.emit(Bytecode::Pop, range);
                }
                Ok(())
            }
            Pattern::Wildcard { .. } => Ok(()),
            Pattern::QualifiedProduct { .. }
            | Pattern::Char { .. }
            | Pattern::TypeTest { .. }
            | Pattern::Bool { .. }
            | Pattern::Int { .. }
            | Pattern::String { .. }
            | Pattern::Symbol { .. }
            | Pattern::Selector { .. }
            | Pattern::Range { .. } => Err(CompilerError::InvalidExecutablePattern(pattern.range())),
            Pattern::Or { alternatives, .. } => {
                for p in alternatives {
                    self.compile_pattern_bind_from_slot(p, value_slot, mutable, as_global)?;
                }
                Ok(())
            }
            Pattern::Tuple {
                positionals,
                positional_rest,
                labeled,
                labeled_rest,
                complete_rest,
                ..
            } => {
                let range = pattern.range();
                let pos_open = positional_rest.is_some() || complete_rest.is_some();
                let lab_open = labeled_rest.is_some() || complete_rest.is_some();
                self.emit(Bytecode::GetLocal(value_slot), range);
                self.emit(
                    Bytecode::MatchTupleShape {
                        min_pos: positionals.len() as u16,
                        pos_open,
                        min_lab: labeled.len() as u16,
                        lab_open,
                    },
                    range,
                );
                let shape_failed = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
                let shape_ok = self.emit_forward_jump(Bytecode::Jump, range);
                self.patch_forward_jump_to(shape_failed, self.chunk_len());
                self.emit_pattern_mismatch_raise(
                    format!(
                        "destructuring pattern expected a Tuple with {} positional and {} labeled slot(s)",
                        positionals.len(),
                        labeled.len()
                    ),
                    range,
                )?;
                self.patch_forward_jump_to(shape_ok, self.chunk_len());
                for (positional_index, child_pattern) in positionals.iter().enumerate() {
                    self.emit(Bytecode::GetLocal(value_slot), child_pattern.range());
                    self.emit(
                        Bytecode::GetTupleSlot {
                            labeled: false,
                            index: positional_index as u32,
                        },
                        child_pattern.range(),
                    );
                    self.compile_pattern_bind_top_of_stack(child_pattern, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, child_pattern.range());
                    }
                }
                if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. }) = positional_rest {
                    self.emit(Bytecode::GetLocal(value_slot), rest_pat.range());
                    self.emit(
                        Bytecode::SliceTupleRest {
                            pos_skip: positionals.len() as u16,
                            lab_skip: 0,
                            mode: 0,
                        },
                        rest_pat.range(),
                    );
                    self.compile_pattern_bind_top_of_stack(rest_pat, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, rest_pat.range());
                    }
                }
                for (labeled_index, entry) in labeled.iter().enumerate() {
                    let label_sym = self.vm.interner.intern(&entry.label);
                    let label_const = self.add_constant(Value::symbol(label_sym), entry.range)?;
                    self.emit(Bytecode::GetLocal(value_slot), entry.range);
                    self.emit(
                        Bytecode::CheckTupleLabelAt {
                            index: labeled_index as u16,
                            label: label_const,
                        },
                        entry.range,
                    );
                    let label_failed = self.emit_forward_jump(Bytecode::JumpIfFalse, entry.range);
                    let label_ok = self.emit_forward_jump(Bytecode::Jump, entry.range);
                    self.patch_forward_jump_to(label_failed, self.chunk_len());
                    self.emit_pattern_mismatch_raise(format!("destructuring pattern missing Tuple label `{}`", entry.label), entry.range)?;
                    self.patch_forward_jump_to(label_ok, self.chunk_len());
                    self.emit(Bytecode::GetLocal(value_slot), entry.range);
                    self.emit(
                        Bytecode::GetTupleSlot {
                            labeled: true,
                            index: labeled_index as u32,
                        },
                        entry.range,
                    );
                    self.compile_pattern_bind_top_of_stack(&entry.pattern, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, entry.range);
                    }
                }
                if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. }) = labeled_rest {
                    self.emit(Bytecode::GetLocal(value_slot), rest_pat.range());
                    self.emit(
                        Bytecode::SliceTupleRest {
                            pos_skip: 0,
                            lab_skip: labeled.len() as u16,
                            mode: 1,
                        },
                        rest_pat.range(),
                    );
                    self.compile_pattern_bind_top_of_stack(rest_pat, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, rest_pat.range());
                    }
                }
                if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. }) = complete_rest {
                    self.emit(Bytecode::GetLocal(value_slot), rest_pat.range());
                    self.emit(
                        Bytecode::SliceTupleRest {
                            pos_skip: positionals.len() as u16,
                            lab_skip: labeled.len() as u16,
                            mode: 2,
                        },
                        rest_pat.range(),
                    );
                    self.compile_pattern_bind_top_of_stack(rest_pat, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, rest_pat.range());
                    }
                }
                Ok(())
            }
            Pattern::List { elements, rest, range } => {
                self.emit(Bytecode::GetLocal(value_slot), *range);
                self.emit(
                    Bytecode::MatchSequenceShape {
                        min_len: elements.len() as u16,
                        open: rest.is_some(),
                        owner_mask: 0b111,
                    },
                    *range,
                );
                let shape_failed = self.emit_forward_jump(Bytecode::JumpIfFalse, *range);
                let shape_ok = self.emit_forward_jump(Bytecode::Jump, *range);
                self.patch_forward_jump_to(shape_failed, self.chunk_len());
                let message = if rest.is_some() {
                    format!("destructuring pattern expected a sequence of at least {} element(s)", elements.len())
                } else {
                    format!("destructuring pattern expected a {}-element sequence", elements.len())
                };
                self.emit_pattern_mismatch_raise(message, *range)?;
                self.patch_forward_jump_to(shape_ok, self.chunk_len());
                for (index, elem) in elements.iter().enumerate() {
                    self.emit(Bytecode::GetLocal(value_slot), elem.range());
                    self.emit(Bytecode::GetSequenceElement(index as u16), elem.range());
                    self.compile_pattern_bind_top_of_stack(elem, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, elem.range());
                    }
                }
                if let Some(telos_ast::ast::SequencePatternRest::Capture { pattern: rest_pattern, .. }) = rest {
                    self.emit(Bytecode::GetLocal(value_slot), rest_pattern.range());
                    self.emit(Bytecode::SliceSequenceRest(elements.len() as u16), rest_pattern.range());
                    self.compile_pattern_bind_top_of_stack(rest_pattern, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, rest_pattern.range());
                    }
                }
                Ok(())
            }
            Pattern::Variant(variant_pat) => {
                let range = variant_pat.range;
                let constructor = &variant_pat.base;
                if constructor == "Some" {
                    if let telos_ast::ast::VariantPatternMode::ExactCall { arguments } = &variant_pat.mode {
                        if arguments.len() != 1 {
                            return Err(CompilerError::Message("Some pattern requires exactly one payload pattern".into()));
                        }
                        self.emit_required_predicate(value_slot, "isSome", range)?;
                        let child = self.emit_option_value_temp(value_slot, range)?;
                        self.compile_pattern_bind_from_slot(&arguments[0].pattern, child, mutable, as_global)?;
                    }
                } else if constructor == "None" {
                    self.emit_required_predicate(value_slot, "isNone", range)?;
                } else {
                    self.emit_required_class_check(value_slot, constructor, range)?;
                    match &variant_pat.mode {
                        telos_ast::ast::VariantPatternMode::ExactCall { arguments } => {
                            let message = format!("destructuring pattern {} expected {} argument(s)", constructor, arguments.len());
                            self.emit_pattern_arity_check(value_slot, arguments.len(), false, message, range)?;
                            for (index, argument) in arguments.iter().enumerate() {
                                self.emit_element_read(value_slot, index, argument.pattern.range())?;
                                let child = self.claim_pattern_temp("$destructure_variant", argument.pattern.range())?;
                                self.compile_pattern_bind_from_slot(&argument.pattern, child, mutable, as_global)?;
                            }
                        }
                        telos_ast::ast::VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                            let total_len = prefix.len() + suffix.len();
                            let message = format!("destructuring pattern {} expected {} argument(s)", constructor, total_len);
                            self.emit_pattern_arity_check(value_slot, total_len, false, message, range)?;
                            for (index, argument) in prefix.iter().enumerate() {
                                self.emit_element_read(value_slot, index, argument.pattern.range())?;
                                let child = self.claim_pattern_temp("$destructure_variant", argument.pattern.range())?;
                                self.compile_pattern_bind_from_slot(&argument.pattern, child, mutable, as_global)?;
                            }
                            for (index, argument) in suffix.iter().enumerate() {
                                self.emit_element_read(value_slot, prefix.len() + index, argument.pattern.range())?;
                                let child = self.claim_pattern_temp("$destructure_variant", argument.pattern.range())?;
                                self.compile_pattern_bind_from_slot(&argument.pattern, child, mutable, as_global)?;
                            }
                        }
                        _ => {}
                    }
                }
                Ok(())
            }
            Pattern::Record { entries, rest, range } => {
                self.emit(Bytecode::GetLocal(value_slot), *range);
                self.emit(
                    Bytecode::MatchRecordShape {
                        min_fields: entries.len() as u16,
                        open: rest.is_some(),
                    },
                    *range,
                );
                let shape_failed = self.emit_forward_jump(Bytecode::JumpIfFalse, *range);
                let shape_ok = self.emit_forward_jump(Bytecode::Jump, *range);
                self.patch_forward_jump_to(shape_failed, self.chunk_len());
                self.emit_pattern_mismatch_raise(
                    format!("destructuring pattern expected a Record with {} field(s)", entries.len()),
                    *range,
                )?;
                self.patch_forward_jump_to(shape_ok, self.chunk_len());
                for entry in entries {
                    let label = entry.label().unwrap_or("");
                    let key_sym = Value::symbol(self.vm.interner.intern(label));
                    let key_const = self.add_constant(key_sym, entry.range)?;
                    self.emit(Bytecode::GetLocal(value_slot), entry.range);
                    self.emit(Bytecode::Constant(key_const), entry.range);
                    self.emit(Bytecode::TryGetRecordField, entry.range);
                    let missing = self.emit_forward_jump(Bytecode::JumpIfFalse, entry.range);
                    let found = self.emit_forward_jump(Bytecode::Jump, entry.range);
                    self.patch_forward_jump_to(missing, self.chunk_len());
                    self.emit(Bytecode::Pop, entry.range);
                    self.emit_pattern_mismatch_raise(format!("destructuring record missing field `{label}`"), entry.range)?;
                    self.patch_forward_jump_to(found, self.chunk_len());
                    self.compile_pattern_bind_top_of_stack(&entry.pattern, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, entry.range);
                    }
                }
                if let Some(telos_ast::ast::RecordPatternRest::Capture { pattern: rest_pattern, .. }) = rest {
                    self.emit(Bytecode::GetLocal(value_slot), rest_pattern.range());
                    for entry in entries {
                        let label = entry.label().unwrap_or("");
                        let key_sym = Value::symbol(self.vm.interner.intern(label));
                        let key_const = self.add_constant(key_sym, entry.range)?;
                        self.emit(Bytecode::Constant(key_const), entry.range);
                    }
                    self.emit(Bytecode::SliceRecordRest(entries.len() as u16), rest_pattern.range());
                    self.compile_pattern_bind_top_of_stack(rest_pattern, mutable, as_global)?;
                    if !as_global {
                        self.emit(Bytecode::Pop, rest_pattern.range());
                    }
                }
                Ok(())
            }
            Pattern::Map { entries, range, .. } => {
                self.emit_required_class_check(value_slot, "Map", *range)?;
                for entry in entries {
                    let key_val = self.pattern_key_value(&entry.key);
                    let child = self.emit_required_lookup_value(value_slot, key_val, entry.range, "destructuring map missing key".into())?;
                    self.compile_pattern_bind_from_slot(&entry.pattern, child, mutable, as_global)?;
                }
                Ok(())
            }
        }
    }

    /// Emits `GetLocal(value_slot).at(index)`, leaving the element's value on
    /// top of the operand stack — the shared positional read every pattern
    /// element compiles through (ADR-0020's `at(_)`, ADR-0046 §1).
    fn emit_list_element_read(&mut self, value_slot: u16, index: usize, range: SourceRange) -> Result<(), CompilerError> {
        self.emit(Bytecode::GetLocal(value_slot), range);
        let idx_const = self.add_constant(Value::int(index as i64), range)?;
        self.emit(Bytecode::Constant(idx_const), range);
        self.emit_operator_send("at", 1, range)?;
        Ok(())
    }

    fn emit_element_read(&mut self, value_slot: u16, index: usize, range: SourceRange) -> Result<(), CompilerError> {
        self.emit(Bytecode::GetLocal(value_slot), range);
        let idx_const = self.add_constant(Value::int(index as i64), range)?;
        self.emit(Bytecode::Constant(idx_const), range);
        self.emit_operator_send("at", 1, range)?;
        self.emit(Bytecode::Nil, range);
        self.emit_operator_send("unwrapOr", 1, range)?;
        Ok(())
    }

    fn emit_required_labeled_tuple_value(&mut self, tuple_slot: u16, label: &str, range: SourceRange) -> Result<u16, CompilerError> {
        let label_symbol = self.vm.interner.intern(label);
        let label_const = self.add_constant(Value::symbol(label_symbol), range)?;
        let value_slot = self.reserve_pack_scratch("$destructure_tuple_label_value", range)?;
        self.emit(Bytecode::GetLocal(tuple_slot), range);
        self.emit(Bytecode::TryGetTupleLabel(label_const), range);
        let not_found = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
        let skip_raise = self.emit_forward_jump(Bytecode::Jump, range);
        let missing_label = self.chunk_len();
        self.patch_forward_jump_to(not_found, missing_label);
        self.emit(Bytecode::Pop, range);
        self.emit_pattern_mismatch_raise(format!("destructuring pattern missing Tuple label `{label}`"), range)?;
        let skip_read = self.emit_forward_jump(Bytecode::Jump, range);
        self.patch_forward_jump_to(skip_raise, self.chunk_len());
        self.emit(Bytecode::SetLocal(value_slot), range);
        self.emit(Bytecode::Pop, range);
        self.patch_forward_jump_to(skip_read, self.chunk_len());
        Ok(value_slot)
    }

    fn emit_required_lookup_value(&mut self, value_slot: u16, key: Value, range: SourceRange, message: String) -> Result<u16, CompilerError> {
        let option = self.emit_lookup_temp(value_slot, key, range)?;
        self.emit_required_predicate(option, "isSome", range)?;
        let value = self.emit_option_value_temp(option, range)?;
        // Keep diagnostic text attached to the pattern path even though the
        // shared predicate helper provides the runtime branch.
        let _ = message;
        Ok(value)
    }

    /// Emits an inline arity guard for a destructuring pattern (ADR-0046 §2):
    /// if the scrutinee held in `value_slot` doesn't match the pattern's
    /// shape, raises a fresh `Error` carrying `message` instead of falling
    /// through to a silent truncation.
    ///
    /// `at_least` selects the comparison: `false` requires `size` to equal
    /// `expected` exactly (a `Tuple` pattern, or a rest-less `List` pattern);
    /// `true` requires `size >= expected` (a `List` pattern with `*rest`).
    fn emit_pattern_arity_check(&mut self, value_slot: u16, expected: usize, at_least: bool, message: String, range: SourceRange) -> Result<(), CompilerError> {
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit_getter_send("size", range)?;
        let count_idx = self.add_constant(Value::int(expected as i64), range)?;
        self.emit(Bytecode::Constant(count_idx), range);
        // `size < expected` (rest form) or `size != expected` (exact form) is
        // a mismatch — the condition pushed here is true exactly when the
        // pattern does NOT match.
        self.emit_operator_send(if at_least { "<" } else { "!=" }, 1, range)?;
        let skip_raise = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
        self.emit_pattern_mismatch_raise(message, range)?;
        let after_raise = self.chunk_len();
        self.patch_forward_jump_to(skip_raise, after_raise);
        Ok(())
    }

    /// Emits `Error(message).raise()` — the shape-mismatch diagnostic a
    /// destructuring pattern's arity guard raises (ADR-0046 §2). Mirrors
    /// [`super::loops`]'s deopt-block-control-trap raise-and-balance idiom.
    pub(super) fn emit_pattern_mismatch_raise(&mut self, message: String, range: SourceRange) -> Result<(), CompilerError> {
        let error_sym = self.vm.interner.intern("Error");
        self.emit_global_reference(error_sym, range)?;
        let message_obj = self.vm.alloc_string_value(message);
        let message_idx = self.add_constant(message_obj, range)?;
        self.emit(Bytecode::Constant(message_idx), range);
        self.emit_operator_send("call", 1, range)?;
        self.emit_operator_send("raise", 0, range)?;
        // `raise` never returns normally, so this `Pop` is unreachable dead
        // code — kept only so the chunk's static stack shape stays balanced.
        self.emit(Bytecode::Pop, range);
        Ok(())
    }

    /// Builds the `*rest` tail of a [`Pattern::List`] as a fresh `List`
    /// holding every element of `value_slot` from index `fixed_count`
    /// onward, then binds `rest_pattern` against it (ADR-0046 §1).
    ///
    /// Realized as an inlined `while` copy loop — `List`/`Tuple` expose no
    /// slice/tail selector, so this reuses only the existing `List()`/
    /// `append(_)`/`size`/`at(_)` sends, mirroring [`super::loops`]'s own
    /// `compile_for` hand-rolled loop skeleton. The loop counter is a synthetic local
    /// scoped away once the copy finishes (it never needs to outlive this
    /// call); the built `List` itself is claimed as a scratch local that
    /// survives to be bound below.
    ///
    /// # Errors
    ///
    /// Propagates any error from binding `rest_pattern`.
    fn compile_list_rest_and_bind(
        &mut self,
        value_slot: u16,
        fixed_count: usize,
        rest_pattern: &Pattern,
        mutable: bool,
        as_global: bool,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        // `$rest = List()`
        let list_sym = self.vm.interner.intern("List");
        self.emit_global_reference(list_sym, range)?;
        self.emit_operator_send("call", 0, range)?;
        let rest_sym = self.fresh_scratch_symbol("$destructure_rest");
        self.add_local(rest_sym, true)?;
        let rest_slot = (self.functions.last().unwrap().num_locals - 1) as u16;
        self.emit(Bytecode::SetLocal(rest_slot), range);

        // `$i = fixed_count` — scoped to this copy loop only.
        self.begin_scope();
        let count_idx = self.add_constant(Value::int(fixed_count as i64), range)?;
        self.emit(Bytecode::Constant(count_idx), range);
        let i_sym = self.fresh_scratch_symbol("$destructure_i");
        self.add_local(i_sym, true)?;
        let i_slot = (self.functions.last().unwrap().num_locals - 1) as u16;
        self.emit(Bytecode::SetLocal(i_slot), range);

        // `while ($i < value.size) { $rest.append(value.at($i)); $i = $i + 1 }`
        let loop_start = self.chunk_len();
        self.emit(Bytecode::GetLocal(i_slot), range);
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit_getter_send("size", range)?;
        self.emit_operator_send("<", 1, range)?;
        let exit_on_false = self.emit_forward_jump(Bytecode::JumpIfFalse, range);

        self.emit(Bytecode::GetLocal(rest_slot), range);
        self.emit(Bytecode::GetLocal(value_slot), range);
        self.emit(Bytecode::GetLocal(i_slot), range);
        self.emit_operator_send("at", 1, range)?;
        self.emit_operator_send("append", 1, range)?;
        self.emit(Bytecode::Pop, range);

        self.emit(Bytecode::GetLocal(i_slot), range);
        let one_idx = self.add_constant(Value::int(1), range)?;
        self.emit(Bytecode::Constant(one_idx), range);
        self.emit_operator_send("+", 1, range)?;
        self.emit(Bytecode::SetLocal(i_slot), range);
        self.emit(Bytecode::Pop, range);
        self.emit_backward_loop(loop_start, range);

        let exit_label = self.chunk_len();
        self.patch_forward_jump_to(exit_on_false, exit_label);
        self.end_scope(range);

        self.compile_pattern_bind_from_slot(rest_pattern, rest_slot, mutable, as_global)
    }
}

fn contains_char_literal(pattern: &Pattern) -> bool {
    match pattern {
        Pattern::Char { .. } => true,
        Pattern::Tuple {
            positionals,
            positional_rest,
            labeled,
            labeled_rest,
            complete_rest,
            ..
        } => {
            positionals.iter().any(contains_char_literal)
                || matches!(positional_rest, Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) if contains_char_literal(pattern))
                || labeled.iter().any(|entry| contains_char_literal(&entry.pattern))
                || matches!(labeled_rest, Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) if contains_char_literal(pattern))
                || matches!(complete_rest, Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) if contains_char_literal(pattern))
        }
        Pattern::List { elements, rest, .. } => {
            elements.iter().any(contains_char_literal)
                || matches!(rest, Some(telos_ast::ast::SequencePatternRest::Capture { pattern, .. }) if contains_char_literal(pattern))
        }
        Pattern::QualifiedProduct { shape, .. } => contains_char_literal(shape),
        Pattern::Variant(variant) => match &variant.mode {
            telos_ast::ast::VariantPatternMode::ExactCall { arguments } => arguments.iter().any(|argument| contains_char_literal(&argument.pattern)),
            telos_ast::ast::VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                prefix.iter().chain(suffix).any(|argument| contains_char_literal(&argument.pattern))
            }
            telos_ast::ast::VariantPatternMode::Singleton | telos_ast::ast::VariantPatternMode::WholeFamily { .. } => false,
        },
        Pattern::Or { alternatives, .. } => alternatives.iter().any(contains_char_literal),
        Pattern::Record { entries, rest, .. } => {
            entries.iter().any(|entry| contains_char_literal(&entry.pattern))
                || matches!(rest, Some(telos_ast::ast::RecordPatternRest::Capture { pattern, .. }) if contains_char_literal(pattern))
        }
        Pattern::Map { entries, .. } => entries.iter().any(|entry| contains_char_literal(&entry.pattern)),
        Pattern::Name { .. }
        | Pattern::TypeTest { .. }
        | Pattern::Wildcard { .. }
        | Pattern::Bool { .. }
        | Pattern::Int { .. }
        | Pattern::String { .. }
        | Pattern::Symbol { .. }
        | Pattern::Selector { .. }
        | Pattern::Range { .. } => false,
    }
}

#[cfg(test)]
mod pattern_temp_depth_tests {
    use super::{ExecutablePattern, count_pattern_temp_depth};

    fn rest_binding() -> ExecutablePattern {
        ExecutablePattern::Binding {
            binding_index: 0,
            name: "tail".into(),
        }
    }

    #[test]
    fn list_rest_reserves_single_tail_slot_for_slice_opcode() {
        let pattern = ExecutablePattern::List {
            owner_mask: telos_semantic::match_semantics::SequenceOwnerMask::ALL.0,
            elements: Box::new([]),
            rest: Some(Box::new(rest_binding())),
        };
        assert_eq!(count_pattern_temp_depth(&pattern), 1);
    }

    #[test]
    fn nested_list_rest_uses_one_slot_per_nested_frame() {
        let inner = ExecutablePattern::List {
            owner_mask: telos_semantic::match_semantics::SequenceOwnerMask::ALL.0,
            elements: Box::new([]),
            rest: Some(Box::new(rest_binding())),
        };
        let outer = ExecutablePattern::List {
            owner_mask: telos_semantic::match_semantics::SequenceOwnerMask::ALL.0,
            elements: Box::new([]),
            rest: Some(Box::new(inner)),
        };
        assert_eq!(count_pattern_temp_depth(&outer), 2);
    }

    #[test]
    fn list_without_rest_needs_only_element_projection_temp() {
        let pattern = ExecutablePattern::List {
            owner_mask: telos_semantic::match_semantics::SequenceOwnerMask::ALL.0,
            elements: vec![rest_binding()].into_boxed_slice(),
            rest: None,
        };
        assert_eq!(count_pattern_temp_depth(&pattern), 1);
    }
}
