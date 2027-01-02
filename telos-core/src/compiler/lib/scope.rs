use crate::bytecode::Bytecode;
use crate::callable::UpvalueDescriptor;
use crate::interner::Symbol;
use crate::method::{SignatureKind, encode_selector};
use crate::value::Value;
use telos_ast::ast::{InvocationAuthority, PackItem};
use telos_common::range::SourceRange;

use super::error::CompilerError;
use super::state::Local;
use super::{Compiler, UnitKind};
use telos_modules::ImportBindingId;
use telos_semantic::identity::ExpressionId;

/// Binding class for syntax that omits a receiver.
pub(super) enum BareNameResolution {
    Local(usize),
    Upvalue(usize),
    Global,
    Linked(ImportBindingId),
    ImplicitSelf,
    Unresolved,
}

/// Canonical selector lanes are in physical evaluation order for ordinary
/// sends. Matching the selector does not establish bytecode producer identity.
fn actual_scalar_selector_matches(
    spec: &crate::modules::semantic_lowering::ActualScalarArgumentsLoweringSpec,
    arity: u8,
    selector: &telos_common::selector::Selector,
) -> bool {
    use telos_common::selector::{SelectorKind, SelectorSlot};
    selector.kind == SelectorKind::Method
        && selector.kind == spec.target.selector.kind
        && selector.base == spec.target.selector.base
        && usize::from(arity) == spec.contributions.len()
        && selector.slots.len() == spec.contributions.len()
        && selector.slots.iter().zip(&spec.contributions).all(|(physical, checked)| match physical {
            SelectorSlot::Positional => checked.label.is_none(),
            SelectorSlot::Label(label) => checked.label.as_deref() == Some(label.as_str()),
        })
}

impl<'vm> Compiler<'vm> {
    fn active_case_trait_operand_for_range(
        &self,
        range: SourceRange,
    ) -> Option<(
        crate::modules::semantic_lowering::CaseTraitInvocationSpec,
        crate::modules::semantic_lowering::CaseTraitOperandSpec,
    )> {
        let lowering = self.lowering()?;
        let scope = self.functions.last()?.case_witness_scopes.last()?;
        let mut matching = lowering.case_trait_invocations.values().filter_map(|site| {
            if site.callable != scope.callable
                || site.match_expression != scope.match_expression
                || site.match_range != scope.match_range
                || site.arm_index != scope.arm_index
            {
                return None;
            }
            let mut operands = [&site.left, &site.right].into_iter().filter(|operand| operand.range == range);
            let operand = operands.next()?;
            if operands.next().is_some() {
                return None;
            }
            let mut matches = lowering.matches.iter().filter(|(match_site, match_spec)| {
                match_site.range == scope.match_range
                    && match_site.kind == crate::modules::semantic_lowering::LoweringSiteKind::Match
                    && match_spec.callable == site.callable
                    && match_spec.expression == site.match_expression
            });
            let _ = matches.next()?;
            if matches.next().is_some() {
                return None;
            }
            Some((site.clone(), operand.clone()))
        });
        let first = matching.next()?;
        matching.next().is_none().then_some(first)
    }

    fn active_case_scrutinee_binding_read_for_range(&self, range: SourceRange) -> Option<(telos_semantic::identity::CallableId, ExpressionId)> {
        let lowering = self.lowering()?;
        let scope = self.functions.last()?.case_witness_scopes.last()?;
        let mut matching = lowering.case_trait_invocations.values().filter_map(|site| {
            if site.callable != scope.callable
                || site.match_expression != scope.match_expression
                || site.match_range != scope.match_range
                || site.arm_index != scope.arm_index
            {
                return None;
            }
            let mut matches = lowering.matches.iter().filter(|(match_site, match_spec)| {
                match_site.range == scope.match_range
                    && match_site.kind == crate::modules::semantic_lowering::LoweringSiteKind::Match
                    && match_spec.callable == site.callable
                    && match_spec.expression == site.match_expression
            });
            let match_spec = matches.next()?.1;
            if matches.next().is_some() || match_spec.scrutinee_range != Some(range) || match_spec.scrutinee_binding_read.is_none() {
                return None;
            }
            Some((site.callable.clone(), match_spec.scrutinee_expression?))
        });
        let first = matching.next()?;
        matching.all(|candidate| candidate == first).then_some(first)
    }

    /// Finds an exact checked-call argument read in the active callable/arm.
    /// The outer call and its inner actuals have different expression IDs.
    fn active_case_call_argument_read_for_range(&self, range: SourceRange) -> Option<(telos_semantic::identity::CallableId, ExpressionId)> {
        let lowering = self.lowering()?;
        let scope = self.functions.last()?.case_witness_scopes.last()?;
        let mut matches = lowering.checked_case_call_sites.values().filter_map(|site| {
            if site.callable != scope.callable
                || site.match_expression != scope.match_expression
                || site.match_range != scope.match_range
                || site.arm_index != scope.arm_index
            {
                return None;
            }
            let mut reads = site.argument_reads.iter().filter(|read| read.range == range);
            let read = reads.next()?;
            if reads.next().is_some() {
                return None;
            }
            Some((site.callable.clone(), read.expression))
        });
        let first = matches.next()?;
        matches.all(|candidate| candidate == first).then_some(first)
    }

    /// Attaches a case operand's exact semantic read only when this variable
    /// expression emitted a direct `GetLocal` instruction.
    pub(crate) fn attach_case_binding_read_if_present(&mut self, range: SourceRange) -> Result<(), CompilerError> {
        let operand_read = self
            .active_case_trait_operand_for_range(range)
            .filter(|(_, operand)| {
                matches!(
                    &operand.producer,
                    crate::modules::semantic_lowering::CaseTraitOperandProducer::BindingRead { .. }
                )
            })
            .map(|(site, operand)| (site.callable, operand.expression));
        let scrutinee_read = self.active_case_scrutinee_binding_read_for_range(range);
        let argument_read = self.active_case_call_argument_read_for_range(range);
        let mut reads = [operand_read, scrutinee_read, argument_read].into_iter().flatten();
        let Some((callable, expression)) = reads.next() else {
            return Ok(());
        };
        if reads.any(|other| other != (callable.clone(), expression)) {
            return Err(CompilerError::Message("case binding read has ambiguous semantic expression identity".into()));
        }
        let chunk = &mut self.functions.last_mut().expect("compiler always has an active function").chunk;
        let Some(ip) = chunk.code.len().checked_sub(1) else {
            return Ok(());
        };
        if !matches!(chunk.code.get(ip), Some(Bytecode::GetLocal(_))) {
            return Ok(());
        }
        chunk.register_case_provenance_anchor_at(
            ip,
            crate::chunk::CaseProvenanceAnchor {
                callable,
                kind: crate::chunk::CaseProvenanceAnchorKind::BindingRead { expression },
            },
        )
    }

    /// Attaches a case operand's checked-call anchor to the exact resolved
    /// invocation instruction emitted for that operand.
    pub(super) fn attach_case_checked_call_at(&mut self, ip: Option<usize>, range: SourceRange) -> Result<(), CompilerError> {
        let Some(lowering) = self.lowering() else {
            return Ok(());
        };
        let Some((callable, expression)) = lowering.checked_case_call_site_ranges.get(&range).cloned() else {
            return Ok(());
        };
        let site = lowering
            .checked_case_call_sites
            .get(&(callable.clone(), expression))
            .filter(|site| site.callable == callable && site.expression == expression && site.range == range)
            .cloned()
            .ok_or_else(|| CompilerError::Message("checked case-call range index names no exact producer".into()))?;
        let active = self
            .functions
            .last()
            .and_then(|function| function.case_witness_scopes.last())
            .ok_or_else(|| CompilerError::Message("checked case-call producer is outside its matching case scope".into()))?;
        if site.callable != active.callable
            || site.match_expression != active.match_expression
            || site.match_range != active.match_range
            || site.arm_index != active.arm_index
            || site.transfer.match_expression != site.match_expression
            || site.transfer.arm_index != site.arm_index
            || site.transfer.variant != site.variant
            || site.transfer.constructor_parameter != site.constructor_parameter
        {
            return Err(CompilerError::Message("checked case-call producer disagrees with its active match arm".into()));
        }
        let mut match_owners = lowering.matches.iter().filter(|(match_site, match_spec)| {
            match_site.range == site.match_range
                && match_site.kind == crate::modules::semantic_lowering::LoweringSiteKind::Match
                && match_spec.callable == site.callable
                && match_spec.expression == site.match_expression
        });
        if match_owners.next().is_none() || match_owners.next().is_some() {
            return Err(CompilerError::Message("checked case-call producer has no unique exact match owner".into()));
        }
        let Some(ip) = ip else {
            return Err(CompilerError::Message(
                "checked case-call producer has no unique resolved invocation instruction".into(),
            ));
        };
        let case_local = active.case_local;
        let chunk = &mut self.functions.last_mut().expect("compiler always has an active function").chunk;
        let Some(Bytecode::InvokeResolvedAssociated { target, .. }) = chunk.code.get(ip) else {
            return Err(CompilerError::Message(
                "checked case-call producer is not attached to an exact resolved invocation".into(),
            ));
        };
        let emitted_target = chunk.executable_semantics.associated_target(*target);
        let crate::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { callable, .. } = emitted_target else {
            return Err(CompilerError::Message("checked case-call transfer targets a non-behavioral invocation".into()));
        };
        if callable != &site.transfer.target {
            return Err(CompilerError::Message(
                "checked case-call producer target disagrees with the emitted invocation target".into(),
            ));
        }
        let variant = chunk.executable_semantics.add_variant_target(&site.variant, range)?;
        chunk.register_case_provenance_anchor_at(
            ip,
            crate::chunk::CaseProvenanceAnchor {
                callable: site.callable,
                kind: crate::chunk::CaseProvenanceAnchorKind::CheckedCall {
                    expression: site.expression,
                    case_local,
                    variant,
                },
            },
        )
    }

    /// Authenticates the exact initial write of a certified immutable result
    /// binding. This is intentionally called only from named-local pattern
    /// initialization after a fresh slot reservation and `SetLocal`.
    pub(super) fn attach_case_result_initialization_if_present(&mut self, range: SourceRange, slot: u16, mutable: bool) -> Result<(), CompilerError> {
        let Some(lowering) = self.lowering() else {
            return Ok(());
        };
        let Some((callable, binding)) = lowering.checked_case_result_initialization_ranges.get(&range).cloned() else {
            return Ok(());
        };
        let spec = lowering
            .checked_case_result_initializations
            .get(&(callable.clone(), binding))
            .filter(|spec| spec.callable == callable && spec.binding == binding && spec.declaration_range == range)
            .cloned()
            .ok_or_else(|| CompilerError::Message("case-result declaration range names no exact binding".into()))?;
        if mutable {
            return Err(CompilerError::Message("case-result initialization cannot target a mutable local".into()));
        }
        let function = self.functions.last().expect("compiler always has an active function");
        let active = function
            .case_witness_scopes
            .last()
            .ok_or_else(|| CompilerError::Message("case-result initialization is outside its matching case scope".into()))?;
        if spec.callable != active.callable
            || spec.match_expression != active.match_expression
            || spec.match_range != active.match_range
            || spec.arm_index != active.arm_index
        {
            return Err(CompilerError::Message("case-result initialization disagrees with its active match arm".into()));
        }
        let producer = lowering
            .checked_case_call_sites
            .get(&(spec.callable.clone(), spec.producer))
            .filter(|producer| {
                producer.callable == spec.callable
                    && producer.expression == spec.producer
                    && producer.match_expression == spec.match_expression
                    && producer.match_range == spec.match_range
                    && producer.arm_index == spec.arm_index
                    && producer.variant == spec.variant
                    && producer.constructor_parameter == spec.constructor_parameter
            })
            .ok_or_else(|| CompilerError::Message("case-result initialization has no matching checked producer".into()))?;
        if lowering.checked_case_call_site_ranges.get(&producer.range) != Some(&(spec.callable.clone(), spec.producer)) {
            return Err(CompilerError::Message("case-result producer has no exact source-range index".into()));
        }
        let slot_index = usize::from(slot);
        if function.num_locals != slot_index + 1 || function.locals.get(slot_index).is_none_or(|local| local.is_mutable) {
            return Err(CompilerError::Message(
                "case-result initialization did not target a fresh immutable local".into(),
            ));
        }
        let chunk = &mut self.functions.last_mut().expect("compiler always has an active function").chunk;
        let Some(ip) = chunk.code.len().checked_sub(1) else {
            return Err(CompilerError::Message("case-result initialization has no emitted SetLocal".into()));
        };
        if !matches!(chunk.code.get(ip), Some(Bytecode::SetLocal(destination)) if *destination == slot)
            || ip == 0
            || !matches!(chunk.code.get(ip - 1), Some(Bytecode::ReserveScratchLocal(reserved)) if *reserved == slot)
        {
            return Err(CompilerError::Message(
                "case-result initialization is not the SetLocal of a fresh reserved slot".into(),
            ));
        }
        chunk.register_case_provenance_anchor_at(
            ip,
            crate::chunk::CaseProvenanceAnchor {
                callable: spec.callable,
                kind: crate::chunk::CaseProvenanceAnchorKind::BindingInitialization {
                    binding,
                    producer: spec.producer,
                },
            },
        )
    }

    /// Emits `opcode` into the current function's chunk.
    pub(crate) fn emit(&mut self, opcode: Bytecode, range: SourceRange) {
        self.functions.last_mut().unwrap().chunk.add_instruction(opcode, range);
    }

    /// Adds `value` to the current function's constant pool, returning its index.
    pub(crate) fn add_constant(&mut self, value: Value, range: SourceRange) -> Result<u16, CompilerError> {
        self.functions.last_mut().unwrap().chunk.add_constant(value, range)
    }

    /// Emits an ordinary or semantically specialized invocation. The
    /// specialized form is selected only when semantic lowering attached a
    /// canonical call-entry recipe at this source site.
    pub(crate) fn emit_invoke(&mut self, arity: u8, selector_idx: u16, range: SourceRange, authority: InvocationAuthority) -> Result<(), CompilerError> {
        self.emit_invoke_at_site(
            arity,
            selector_idx,
            range,
            authority,
            crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range),
        )
    }

    /// The proven recipe for one emitted send. Several sends can share a source
    /// site, so the recipe applies only when its callable admits this selector.
    fn call_environment_recipe_for_send(
        &self,
        selector_idx: u16,
        site: crate::modules::semantic_lowering::CallEnvironmentSite,
    ) -> Option<std::sync::Arc<crate::typing::RuntimeCallEnvironmentRecipe>> {
        let lowering = self.lowering()?;
        let recipe = lowering.call_environment_recipes.get(&site)?;
        let admits = self
            .functions
            .last()
            .and_then(|function| function.chunk.constants.get(selector_idx as usize))
            .and_then(|value| value.symbol_value())
            .is_none_or(|symbol| {
                let selector = self.vm.resolve_symbol(symbol);
                selector == recipe.callable.selector.as_ref()
                    || lowering
                        .call_environment_rest_domains
                        .get(&site)
                        .is_some_and(|domain| domain.contains(&telos_common::selector::Selector::decode(selector)))
            });
        admits.then(|| recipe.clone())
    }

    pub(crate) fn emit_invoke_at_site(
        &mut self,
        arity: u8,
        selector_idx: u16,
        range: SourceRange,
        authority: InvocationAuthority,
        site: crate::modules::semantic_lowering::CallEnvironmentSite,
    ) -> Result<(), CompilerError> {
        let mandatory_tuple_at = self
            .lowering()
            .and_then(|lowering| lowering.send_sites.get(&site))
            .and_then(|site| site.tuple_at())
            .is_some_and(|at| at.mandatory);
        if mandatory_tuple_at && authority != InvocationAuthority::Ordinary {
            return Err(CompilerError::MissingMandatoryTupleAtSite(range));
        }
        if !mandatory_tuple_at
            && authority == InvocationAuthority::Ordinary
            && self.try_emit_runtime_intrinsic_for_selected_call(arity, selector_idx, range, site)?
        {
            return Ok(());
        }
        let invoke_ip = self.functions.last().expect("compiler always has an active function").chunk.code.len();
        let emitted = if authority == InvocationAuthority::CompilerInternal {
            self.emit(Bytecode::InvokeCompilerInternal(arity, selector_idx), range);
            false
        } else if let Some(recipe) = self.call_environment_recipe_for_send(selector_idx, site) {
            let recipe_idx = self
                .functions
                .last_mut()
                .expect("compiler always has an active function")
                .chunk
                .executable_semantics
                .add_call_environment_recipe(recipe, range)?;
            self.emit(Bytecode::InvokeSpecialized(arity, selector_idx, recipe_idx), range);
            true
        } else {
            self.emit(Bytecode::Invoke(arity, selector_idx), range);
            true
        };
        if emitted {
            self.attach_send_site_semantics(site)?;
            self.attach_case_checked_call_at(Some(invoke_ip), range)?;
            // A generated-proxy creation send carries the compiler-certified
            // surface evidence its native reads from this exact instruction.
            if let Some(spec) = self.lowering().and_then(|lowering| lowering.proxy_creation_sites.get(&site)).cloned() {
                let chunk = &mut self.functions.last_mut().expect("compiler always has an active function").chunk;
                let ip = chunk.code.len() - 1;
                let handler = match &spec.handler {
                    Some(crate::modules::semantic_lowering::ProxyCreationHandlerSpec::Exact { handler, coordinate }) => {
                        let slot = chunk.executable_semantics.add_trait_invocation(handler.handler_invocation.clone(), range)?;
                        Some(crate::chunk::ExecutableProxyCreationHandler::Exact {
                            kind: handler.kind,
                            coordinate: coordinate.clone(),
                            handler_invocation_slot: u32::from(slot),
                            site_parameter: handler.ground_bindings.site_parameter.clone(),
                            arm_parameter: handler.ground_bindings.arm_parameter.clone(),
                            live: handler.live.clone(),
                        })
                    }
                    Some(crate::modules::semantic_lowering::ProxyCreationHandlerSpec::Forwarded { kind, coordinate }) => {
                        Some(crate::chunk::ExecutableProxyCreationHandler::Forwarded {
                            kind: *kind,
                            coordinate: coordinate.clone(),
                        })
                    }
                    None => None,
                };
                chunk.register_proxy_creation_site_at(
                    ip,
                    std::sync::Arc::new(crate::chunk::ExecutableProxyCreationSpec {
                        selectors: spec.selectors.clone(),
                        handler,
                        transform: spec.transform,
                        final_route: spec.final_route.clone(),
                        argument_map_identity: spec.argument_map_identity,
                    }),
                );
            }
            if let Some(spec) = self.lowering().and_then(|lowering| lowering.family_restriction_sites.get(&site)).cloned() {
                let chunk = &mut self.functions.last_mut().expect("compiler always has an active function").chunk;
                let ip = chunk.code.len() - 1;
                chunk.register_family_restriction_site_at(
                    ip,
                    std::sync::Arc::new(crate::chunk::ExecutableFamilyRestrictionSpec {
                        scope: spec.scope.clone(),
                        scope_type: spec.scope_type,
                        result_type: spec.result_type,
                    }),
                );
            }
        }
        Ok(())
    }

    /// Attaches explicit send-site boundary metadata for `site` to the send
    /// instruction most recently appended to the active chunk.
    pub(crate) fn attach_send_site_semantics(&mut self, site: crate::modules::semantic_lowering::CallEnvironmentSite) -> Result<(), CompilerError> {
        let Some(mut send_site) = self.lowering().and_then(|lowering| lowering.send_sites.get(&site)).cloned() else {
            return Ok(());
        };
        let scalar_candidate = self.lowering().and_then(|l| l.actual_scalar_arguments.get(&site)).cloned();
        use crate::chunk::tuple_key::KeyProducer;
        let (producer, magnitude) = self.lowering().and_then(|l| l.tuple_key_producers.get(&site)).cloned().unwrap_or_else(|| {
            (
                KeyProducer::Literal,
                send_site
                    .tuple_at()
                    .and_then(|at| at.legacy_literal_bits)
                    .map(|bits| num_bigint::BigInt::from(bits as i64)),
            )
        });
        let state = self.functions.last_mut().expect("compiler always has an active function");
        let direct_body = !state.is_block;
        let chunk = &mut state.chunk;
        let ip = chunk.code.len() - 1;
        if let crate::chunk::ExecutableSendSite::Proven {
            caller_contract: Some(contract),
            ..
        } = &mut send_site
        {
            if let Some(at) = contract.tuple_at.as_ref() {
                let symbol = |index: u16| {
                    chunk
                        .constants
                        .get(index as usize)
                        .and_then(|v| v.as_symbol().ok())
                        .map(|symbol| self.vm.interner.lookup(symbol))
                };
                let int_constant = |index: u16| {
                    chunk.constants.get(index as usize).and_then(|value| {
                        value
                            .as_int()
                            .map(num_bigint::BigInt::from)
                            .or_else(|| value.as_obj().and_then(|id| self.vm.heap.as_large_int(id)).cloned())
                    })
                };
                let receiver_ok = |key_start: usize| match key_start.checked_sub(1).and_then(|i| chunk.code.get(i)) {
                    Some(_) if at.receiver_slot == u32::MAX && at.mandatory => true,
                    Some(Bytecode::GetUpvalue(_) | Bytecode::GetUpvalueChecked(_, _)) if at.mandatory && state.is_block => true,
                    Some(Bytecode::GetSelf) if at.receiver_slot == 0 => true,
                    Some(Bytecode::GetLocal(slot)) if *slot > 0 && u32::from(*slot) == at.receiver_slot => true,
                    _ => false,
                };
                let expected_selector = at.operation.expected_selector();
                let call_ok = (at.mandatory || ip == 2 && !state.is_block && state.upvalues.is_empty())
                    && matches!(chunk.code[ip], Bytecode::Invoke(1, selector) | Bytecode::InvokeSpecialized(1, selector, _)
                        if symbol(selector) == Some(expected_selector));
                let valid = call_ok
                    && match &producer {
                        KeyProducer::Range { lower, upper, inclusive } => ip.checked_sub(1).is_some_and(|build_ip| {
                            matches!(
                                chunk.code[build_ip],
                                Bytecode::BuildRange { has_lower, has_upper, upper_inclusive }
                                    if has_lower == lower.is_some()
                                        && has_upper == upper.is_some()
                                        && upper_inclusive == *inclusive
                            ) && {
                                use crate::chunk::tuple_key::RangeEndpointProducer;
                                let mut cursor = build_ip;
                                let verify_endpoint = |cursor: &mut usize, endpoint: &RangeEndpointProducer| -> bool {
                                    match endpoint {
                                        RangeEndpointProducer::Signed { sign, magnitude } => {
                                            let Some(val_ip) = cursor.checked_sub(2) else {
                                                return false;
                                            };
                                            let sign_ip = *cursor - 1;
                                            let ok = matches!(
                                                chunk.code[sign_ip],
                                                Bytecode::Invoke(0, idx) | Bytecode::InvokeSpecialized(0, idx, _)
                                                    if symbol(idx) == Some(*sign)
                                            ) && matches!(
                                                chunk.code[val_ip],
                                                Bytecode::Constant(idx) if int_constant(idx).as_ref() == Some(magnitude)
                                            );
                                            if ok {
                                                *cursor = val_ip;
                                            }
                                            ok
                                        }
                                        RangeEndpointProducer::Literal(expected) => {
                                            let Some(val_ip) = cursor.checked_sub(1) else {
                                                return false;
                                            };
                                            let ok = matches!(
                                                chunk.code[val_ip],
                                                Bytecode::Constant(idx) if int_constant(idx).as_ref() == Some(expected)
                                            );
                                            if ok {
                                                *cursor = val_ip;
                                            }
                                            ok
                                        }
                                        RangeEndpointProducer::Module { name, value } => {
                                            let Some(val_ip) = cursor.checked_sub(1) else {
                                                return false;
                                            };
                                            let ok = match chunk.code[val_ip] {
                                                Bytecode::LoadStaticConstant(idx) => symbol(idx) == Some(name.as_str()),
                                                Bytecode::Constant(idx) => int_constant(idx).as_ref() == Some(value),
                                                _ => false,
                                            };
                                            if ok {
                                                *cursor = val_ip;
                                            }
                                            ok
                                        }
                                    }
                                };
                                let upper_ok = upper.as_ref().is_none_or(|endpoint| verify_endpoint(&mut cursor, endpoint));
                                let lower_ok = upper_ok && lower.as_ref().is_none_or(|endpoint| verify_endpoint(&mut cursor, endpoint));
                                lower_ok && receiver_ok(cursor)
                            }
                        }),
                        _ => {
                            let key_ip = ip.checked_sub(if matches!(producer, KeyProducer::Signed(_)) { 2 } else { 1 });
                            key_ip.is_some_and(|key| {
                            if !receiver_ok(key) {
                                return false;
                            }
                            if let KeyProducer::Signed(sign) = &producer
                                && !matches!(chunk.code[key + 1], Bytecode::Invoke(0, idx) | Bytecode::InvokeSpecialized(0, idx, _) if symbol(idx) == Some(*sign))
                            { return false; }
                            match (&producer, &chunk.code[key]) {
                                (KeyProducer::RangeModule { id }, Bytecode::LoadStaticConstant(idx)) =>
                                    id.module() == &self.vm.heap.module(self.module).id && symbol(*idx) == Some(id.name()),
                                (KeyProducer::RangeModule { id }, Bytecode::GetLinked(idx)) =>
                                    matches!(self.vm.heap.module(self.module).linked_reads.get(*idx as usize),
                                        Some(crate::modules::RuntimeLinkedRead::StaticConstant(reference))
                                            if &self.vm.heap.module(reference.module).id == id.module()
                                                && self.vm.interner.lookup(reference.name) == id.name()),
                                (KeyProducer::Module(name), Bytecode::LoadStaticConstant(idx)) => symbol(*idx) == Some(name.as_str()),
                                (KeyProducer::Parameter(index), Bytecode::LoadTypeParameterClass(idx)) =>
                                    chunk.executable_semantics.type_parameter_class_receivers.get(*idx as usize)
                                        == Some(&KeyProducer::parameter(&at.owner, *index)),
                                (KeyProducer::Literal | KeyProducer::Signed(_) | KeyProducer::Module(_), Bytecode::Constant(idx)) =>
                                    int_constant(*idx).is_some() && int_constant(*idx) == magnitude,
                                (KeyProducer::SymbolLiteral(expected), Bytecode::Constant(idx)) =>
                                    chunk.constants.get(*idx as usize).and_then(|value| value.as_symbol().ok())
                                        .is_some_and(|actual| self.vm.interner.lookup(actual) == expected),
                                (KeyProducer::SymbolModule { name, .. }, Bytecode::LoadStaticConstant(idx)) =>
                                    symbol(*idx) == Some(name.as_str()),
                                (KeyProducer::SymbolModule { value, .. }, Bytecode::Constant(idx)) =>
                                    chunk.constants.get(*idx as usize).and_then(|value| value.as_symbol().ok())
                                        .is_some_and(|actual| self.vm.interner.lookup(actual) == value),
                                _ => false,
                            }
                        })
                        }
                    };
                if !valid {
                    if at.mandatory {
                        return Err(CompilerError::MissingMandatoryTupleAtSite(chunk.spans[ip]));
                    }
                    contract.tuple_at = None;
                }
            }
        }
        // The ordinary fixed-shape selector is the physical lane contract.
        // Do not transfer source evidence onto a rewritten or packed send.
        if direct_body && let (Some(spec), crate::chunk::ExecutableSendSite::Proven { actual_scalar_candidate, .. }) = (scalar_candidate, &mut send_site) {
            let invoke = match chunk.code[ip] {
                Bytecode::Invoke(arity, selector) | Bytecode::InvokeSpecialized(arity, selector, _) => Some((arity, selector)),
                _ => None,
            };
            if let Some((arity, selector)) = invoke
                && spec.runtime_eligible
            {
                let selector = chunk
                    .constants
                    .get(selector as usize)
                    .and_then(|v| v.as_symbol().ok())
                    .and_then(|s| telos_common::selector::Selector::try_decode_exact(self.vm.interner.lookup(s)).ok());
                if let Some(selector) = selector
                    && actual_scalar_selector_matches(&spec, arity, &selector)
                {
                    if chunk.scalar_argument_owner.get_or_insert_with(|| spec.owner.clone()) != &spec.owner {
                        return Err(CompilerError::Message("scalar argument sites disagree on semantic body owner".into()));
                    }
                    *actual_scalar_candidate = Some(std::sync::Arc::new(crate::chunk::ActualScalarSiteCandidate {
                        expression: spec.call_ordinal,
                        contributions: spec
                            .contributions
                            .iter()
                            .map(|slot| crate::chunk::ActualScalarSlotCandidate {
                                producer: slot.producer_ordinal,
                                label: slot.label.clone(),
                                recipe: slot.recipe,
                            })
                            .collect(),
                    }));
                }
            }
        }
        chunk.register_send_site_at(ip, send_site);
        Ok(())
    }

    /// Attaches explicit send-site boundary metadata to the send instruction
    /// just emitted for a source expression at `range`.
    pub(crate) fn attach_send_site_at_range(&mut self, range: SourceRange) -> Result<(), CompilerError> {
        self.attach_send_site_semantics(crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range))
    }

    /// Attaches the caller-boundary row for one bilateral orientation to the
    /// instruction most recently appended to the active chunk.
    pub(crate) fn attach_bilateral_send_site_at_range(&mut self, range: SourceRange, orientation: crate::modules::semantic_lowering::BilateralOrientation) {
        let site = crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range);
        let Some(send_site) = self
            .lowering()
            .and_then(|lowering| lowering.bilateral_send_sites.get(&(site, orientation)))
            .cloned()
        else {
            return;
        };
        let chunk = &mut self.functions.last_mut().expect("compiler always has an active function").chunk;
        let ip = chunk.code.len() - 1;
        chunk.register_send_site_at(ip, send_site);
    }

    fn selector_matches_trait_requirement(&self, requirement: &telos_semantic::traits::TraitRequirementId, expected_selector: &str) -> bool {
        if requirement.selector.encode() == expected_selector {
            return true;
        }
        let Ok(actual) = telos_common::selector::Selector::try_decode_exact(expected_selector) else {
            return false;
        };
        let Some(lowering) = self.lowering() else {
            return false;
        };
        if let Some(member) = lowering
            .trait_surfaces
            .get(&requirement.owner)
            .and_then(|surface| surface.get(requirement))
        {
            return member.signature.selector_domain().contains(&actual);
        }
        let req_callable = requirement.source_callable();
        lowering
            .callable_signatures
            .get(&req_callable)
            .is_some_and(|signature| signature.selector_domain().contains(&actual))
    }

    fn trait_call_selector_override(
        requirement: &telos_semantic::traits::TraitRequirementId,
        expected_selector: Option<&str>,
    ) -> Option<telos_common::selector::Selector> {
        let sel = expected_selector?;
        let decoded = telos_common::selector::Selector::try_decode_exact(sel).ok()?;
        (decoded != requirement.selector).then_some(decoded)
    }

    fn attach_checked_trait_send_site_semantics(
        &mut self,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
    ) -> Result<(), CompilerError> {
        let site = match interpolation_site {
            Some(interpolation_site) => crate::modules::semantic_lowering::CallEnvironmentSite::interpolation(interpolation_site),
            None => crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range),
        };
        let Some(send_site) = self.lowering().and_then(|lowering| lowering.send_sites.get(&site)).cloned() else {
            return Ok(());
        };
        if !matches!(send_site, crate::chunk::ExecutableSendSite::Checked { .. }) {
            return Ok(());
        }
        let chunk = &mut self.functions.last_mut().expect("compiler always has an active function").chunk;
        let ip = chunk.code.len() - 1;
        chunk.register_send_site_at(ip, send_site);
        Ok(())
    }

    /// Emits the explicit executable trait invocation selected by semantic
    /// analysis for the given source range and call selector.
    pub(crate) fn emit_trait_invoke_at_site_for_selector(
        &mut self,
        arity: u8,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
        expected_selector: Option<&str>,
    ) -> Result<bool, CompilerError> {
        let Some(lowering) = self.lowering() else { return Ok(false) };
        let Some((_, spec)) = lowering.trait_invocations.iter().find(|(site, spec)| {
            site.range == range
                && site.interpolation_site == interpolation_site
                && site.kind == crate::modules::semantic_lowering::LoweringSiteKind::TraitInvoke
                && expected_selector.is_none_or(|sel| self.selector_matches_trait_requirement(&spec.selection.requirement, sel))
        }) else {
            return Ok(false);
        };
        let mut spec = spec.clone();
        spec.call_selector = Self::trait_call_selector_override(&spec.selection.requirement, expected_selector);
        self.prepare_trait_invocation_methods(&spec)?;
        let index = self
            .functions
            .last_mut()
            .expect("compiler always has an active function")
            .chunk
            .executable_semantics
            .add_trait_invocation(spec, range)?;
        self.emit(Bytecode::InvokeTraitSelected { selection: index, arity }, range);
        self.attach_checked_trait_send_site_semantics(range, interpolation_site)?;
        Ok(true)
    }

    /// Emits an abstract requirement invocation for a trait default or bounded generic.
    pub(crate) fn emit_trait_requirement_at_site_for_selector(
        &mut self,
        arity: u8,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
        expected_selector: Option<&str>,
    ) -> Result<bool, CompilerError> {
        let Some(lowering) = self.lowering() else { return Ok(false) };
        let Some((_, spec)) = lowering.trait_requirement_invocations.iter().find(|(site, spec)| {
            site.range == range
                && site.interpolation_site == interpolation_site
                && site.kind == crate::modules::semantic_lowering::LoweringSiteKind::TraitRequirementInvoke
                && expected_selector.is_none_or(|sel| self.selector_matches_trait_requirement(&spec.requirement, sel))
        }) else {
            return Ok(false);
        };
        let mut spec = spec.clone();
        spec.call_selector = Self::trait_call_selector_override(&spec.requirement, expected_selector);
        let index = self
            .functions
            .last_mut()
            .expect("compiler always has an active function")
            .chunk
            .executable_semantics
            .add_trait_requirement_invocation(spec, range)?;
        self.emit(Bytecode::InvokeTraitRequirement { slot: index, arity }, range);
        self.attach_checked_trait_send_site_semantics(range, interpolation_site)?;
        Ok(true)
    }

    /// Emits an existential requirement invocation for the given source range and call selector.
    pub(crate) fn emit_existential_requirement_at_site_for_selector(
        &mut self,
        arity: u8,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
        expected_selector: Option<&str>,
    ) -> Result<bool, CompilerError> {
        let Some(lowering) = self.lowering() else { return Ok(false) };
        let Some((_, spec)) = lowering.existential_requirement_invocations.iter().find(|(site, spec)| {
            site.range == range
                && site.interpolation_site == interpolation_site
                && site.kind == crate::modules::semantic_lowering::LoweringSiteKind::ExistentialRequirementInvoke
                && expected_selector.is_none_or(|sel| self.selector_matches_trait_requirement(&spec.requirement, sel))
        }) else {
            return Ok(false);
        };
        let mut spec = spec.clone();
        spec.call_selector = Self::trait_call_selector_override(&spec.requirement, expected_selector);
        let index = self
            .functions
            .last_mut()
            .expect("compiler always has an active function")
            .chunk
            .executable_semantics
            .add_existential_requirement_invocation(spec, range)?;
        self.emit(Bytecode::InvokeExistentialRequirement { spec: index, arity }, range);
        self.attach_checked_trait_send_site_semantics(range, interpolation_site)?;
        Ok(true)
    }

    /// Emits the already-proven call edge for one exact selector, if present.
    /// Operators share a source range across direct/reflected paths; matching
    /// selector identity keeps evidence attached to its selected orientation.
    pub(crate) fn emit_proven_invoke_if_present(&mut self, arity: u8, selector_idx: u16, range: SourceRange) -> Result<bool, CompilerError> {
        self.emit_proven_invoke_at_site(arity, selector_idx, range, None)
    }

    pub(crate) fn emit_proven_invoke_at_site(
        &mut self,
        arity: u8,
        selector_idx: u16,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
    ) -> Result<bool, CompilerError> {
        let selector = self.functions.last().expect("active compiler function").chunk.constants[selector_idx as usize]
            .symbol_value()
            .ok_or_else(|| CompilerError::Message("invocation selector is not a symbol".into()))?;
        let selector_text = self.vm.resolve_symbol(selector).to_owned();
        let Some(lowering) = self.lowering() else { return Ok(false) };
        let requirement = lowering.trait_requirement_invocations.iter().any(|(site, spec)| {
            site.range == range
                && site.interpolation_site == interpolation_site
                && self.selector_matches_trait_requirement(&spec.requirement, &selector_text)
        });
        let trait_selected = lowering.trait_invocations.iter().any(|(site, spec)| {
            site.range == range
                && site.interpolation_site == interpolation_site
                && self.selector_matches_trait_requirement(&spec.selection.requirement, &selector_text)
        });
        let existential = lowering.existential_requirement_invocations.iter().any(|(site, spec)| {
            site.range == range
                && site.interpolation_site == interpolation_site
                && self.selector_matches_trait_requirement(&spec.requirement, &selector_text)
        });
        let conditional = lowering
            .conditional_invocations
            .iter()
            .find(|(site, spec)| {
                site.range == range
                    && site.interpolation_site == interpolation_site
                    && (spec.callable.selector.to_string() == selector_text
                        || lowering
                            .callable_signatures
                            .get(&spec.callable)
                            .is_some_and(|signature| signature.selector_domain().contains(&telos_common::selector::Selector::decode(&selector_text))))
            })
            .map(|(_, spec)| spec.clone());

        if requirement {
            return self.emit_trait_requirement_at_site_for_selector(arity, range, interpolation_site, Some(selector_text.as_str()));
        }
        if trait_selected {
            return self.emit_trait_invoke_at_site_for_selector(arity, range, interpolation_site, Some(selector_text.as_str()));
        }
        if existential {
            return self.emit_existential_requirement_at_site_for_selector(arity, range, interpolation_site, Some(selector_text.as_str()));
        }
        let Some(spec) = conditional else { return Ok(false) };
        let declaring_sym = self.vm.interner.intern(&spec.declaring_owner.name);
        let declaring_module = self
            .vm
            .module_registry
            .get(&spec.declaring_owner.module)
            .map(|record| record.object)
            .ok_or(CompilerError::MissingImplLoweringSemantics(range))?;
        let declaring_module_idx = self.add_constant(Value::obj(declaring_module), range)?;
        let declaring_name_idx = self.add_constant(Value::symbol(declaring_sym), range)?;
        let method = self.get_or_compile_conditional_method(&spec.callable)?;
        let fallback_method = self.add_constant(Value::obj(method), range)?;
        let recipe = spec.call_environment_recipe.ok_or(CompilerError::CallableReferenceNotLoweredYet(range))?;
        let recipe_idx = self
            .functions
            .last_mut()
            .expect("active compiler function")
            .chunk
            .executable_semantics
            .add_call_environment_recipe(recipe, range)?;
        let invocation = self
            .functions
            .last_mut()
            .expect("active compiler function")
            .chunk
            .executable_semantics
            .add_conditional_invocation(
                crate::chunk::ExecutableConditionalInvocation {
                    selector: selector_idx,
                    declaring_module: declaring_module_idx,
                    declaring_name: declaring_name_idx,
                    class_side: spec.side == telos_semantic::identity::DispatchSide::Class,
                    fallback_method,
                    call_environment_recipe: recipe_idx,
                },
                range,
            )?;
        self.emit(Bytecode::InvokeConditional { arity, invocation }, range);
        Ok(true)
    }

    /// Emits one canonical `for` requirement from the already projected lane
    /// spec. The compiler does not perform selector lookup or conformance
    /// proof here; it only chooses the VM's existing selected/slot opcode.
    pub(crate) fn emit_for_iteration_requirement(
        &mut self,
        spec: &crate::modules::semantic_lowering::ForIterationRequirementSpec,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        match spec {
            crate::modules::semantic_lowering::ForIterationRequirementSpec::Selected(spec) => {
                self.prepare_trait_invocation_methods(spec)?;
                let index = self
                    .functions
                    .last_mut()
                    .expect("compiler always has an active function")
                    .chunk
                    .executable_semantics
                    .add_trait_invocation(spec.clone(), range)?;
                self.emit(Bytecode::InvokeTraitSelected { selection: index, arity: 0 }, range);
            }
            crate::modules::semantic_lowering::ForIterationRequirementSpec::Requirement(spec) => {
                let index = self
                    .functions
                    .last_mut()
                    .expect("compiler always has an active function")
                    .chunk
                    .executable_semantics
                    .add_trait_requirement_invocation(spec.clone(), range)?;
                self.emit(Bytecode::InvokeTraitRequirement { slot: index, arity: 0 }, range);
            }
        }
        Ok(())
    }

    /// Emits a read of the receiver `self` for the current body.
    ///
    /// In a method/module body `self` is the frame receiver, emitted as
    /// [`Bytecode::GetSelf`]. Inside a block, `self` is not the block object —
    /// it is the enclosing method's receiver, captured as an ordinary upvalue
    /// (functions.md §2), so it resolves through [`Self::resolve_upvalue`] and is
    /// emitted as [`Bytecode::GetUpvalue`].
    pub(super) fn emit_self(&mut self, range: SourceRange) {
        if self.functions.last().is_some_and(|function| function.is_block) {
            let self_sym = self.vm.interner.intern("self");
            if let Some(upvalue) = self.resolve_upvalue(self_sym) {
                self.emit(Bytecode::GetUpvalue(upvalue as u16), range);
                return;
            }
        }
        self.emit(Bytecode::GetSelf, range);
    }

    /// Lowers a `super.sel(args)` send to [`Bytecode::SuperSend`] (U-INH §3.4,
    /// method-lookup.md §1.14).
    ///
    /// Emits the original receiver (`self`), then the arguments, then a
    /// `SuperSend` carrying only `selector_sym` and `argc`; the VM obtains the
    /// lexical lookup anchor from the executing closure. A `super` with no enclosing class —
    /// at top level or in a free function — has no defining class to anchor the
    /// walk and is rejected with [`CompilerError::SuperOutsideMethod`].
    pub(super) fn compile_super_send(&mut self, selector_sym: Symbol, args: Vec<PackItem>, argc: u8, range: SourceRange) -> Result<(), CompilerError> {
        self.current_class.ok_or(CompilerError::SuperOutsideMethod)?;
        self.emit_self(range);
        for arg in args {
            self.compile_pack_item(arg)?;
        }
        let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
        self.emit(Bytecode::SuperSend(argc, selector_idx), range);
        self.attach_send_site_at_range(range)?;
        let site = crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range);
        let recipe = self
            .lowering()
            .filter(|lowering| lowering.constructor_super_initializers.contains_key(&range))
            .and_then(|lowering| lowering.call_environment_recipes.get(&site))
            .cloned();
        if let Some(recipe) = recipe {
            let chunk = &mut self.functions.last_mut().expect("active compiler function").chunk;
            let index = chunk.executable_semantics.add_call_environment_recipe(recipe, range)?;
            chunk.register_resolved_call_environment_at(chunk.code.len() - 1, index);
        }
        Ok(())
    }

    pub(crate) fn begin_scope(&mut self) {
        self.functions.last_mut().unwrap().scope_depth += 1;
        self.const_fact_scopes.push(std::collections::HashMap::new());
        self.static_const_scopes.push(std::collections::HashSet::new());
    }

    /// Closes the innermost scope, promoting captured locals to heap cells.
    ///
    /// The function-body scope is cleaned up by [`Bytecode::Return`], which
    /// truncates the whole frame window (see the VM's `Return`/`run_until`
    /// handling). Nested lexical scopes release their frame slots with
    /// [`Bytecode::ReleaseScratchLocal`]; removing the slot in place preserves
    /// any expression value above it. This also keeps inlined branch and loop
    /// paths at the same frame height. The root scope still only closes
    /// captured locals early, while `Return` handles the frame as a whole.
    pub(crate) fn end_scope(&mut self, range: SourceRange) {
        self.end_scope_inner(range, false);
    }

    /// Ends a lexical body whose locals must leave the activation frame at
    /// this point (for example, an inlined branch or loop body).
    pub(crate) fn end_scope_releasing_locals(&mut self, range: SourceRange) {
        self.end_scope_inner(range, true);
    }

    fn end_scope_inner(&mut self, range: SourceRange, release_locals: bool) {
        self.const_fact_scopes.pop();
        self.static_const_scopes.pop();
        let func = self.functions.last_mut().unwrap();
        func.scope_depth -= 1;
        let scope_depth = func.scope_depth;
        let mut to_close = Vec::new();
        let mut to_release = Vec::new();
        while func.num_locals > 0 && func.locals[func.num_locals - 1].depth > scope_depth {
            func.num_locals -= 1;
            let slot = func.num_locals as u16;
            let local = func.locals.pop().unwrap();
            if release_locals {
                // Nested lexical scopes and inlined loop bodies share the
                // activation frame. Remove each dead slot in place so branch
                // joins agree and repeated iterations can safely reuse the
                // same local index.
                to_release.push(slot);
            } else if local.is_captured {
                to_close.push(slot);
            }
        }
        for slot in to_release {
            self.emit(Bytecode::ReleaseScratchLocal(slot), range);
        }
        for slot in to_close {
            self.emit(Bytecode::CloseUpvalue(slot), range);
        }
        self.remove_virtual_products_outside_live_locals();
    }

    /// Declares a new local named `name` in the current function.
    ///
    /// `is_mutable` records whether the binding may later be reassigned:
    /// `let` locals pass `true`, `const` locals pass `false`
    /// ([ADR-0064](../../../docs/adr/accepted/0064-let-const-bindings-and-field-mutability.md)).
    /// The receiver slot and every implicit parameter binding always pass
    /// `false` (L-6) — the receiver's own `is_mutable` is purely documentary
    /// since `self` is never reachable through the ordinary assignment path
    /// (see `mod.rs::compile_function`'s call site).
    ///
    /// Rejects a same-scope redeclaration of `name` — one name, one
    /// declaration per scope, for both `let` and `const` (L-3/L-5). Locals
    /// with `depth` strictly greater than the current scope are always
    /// already popped by [`Self::end_scope`] before control returns here, so
    /// every local currently recorded at the current `scope_depth` forms a
    /// contiguous suffix of `func.locals`; nested-scope shadowing (a deeper
    /// `depth`) is unaffected. Compiler-synthesized scratch locals
    /// (`$destructure…`) never collide because each draws a fresh,
    /// counter-suffixed name (L-9) — see [`super::Compiler::scratch_counter`].
    ///
    /// # Errors
    ///
    /// Returns [`CompilerError::BindingRedeclared`] if `name` is already
    /// declared at the current scope depth.
    pub(super) fn add_local(&mut self, name: Symbol, is_mutable: bool) -> Result<(), CompilerError> {
        let source_name = self.vm.resolve_symbol(name);
        if telos_modules::DunderPolicy::default()
            .validate_user_declaration(source_name, telos_modules::DunderRole::Binding)
            .is_err()
        {
            return Err(CompilerError::Message(format!("dunder name '{source_name}' is language-reserved")));
        }
        let func = self.functions.last_mut().unwrap();
        let depth = func.scope_depth;
        let is_throwaway = source_name == "_";
        if !is_throwaway
            && (func
                .locals
                .iter()
                .rev()
                .take_while(|local| local.depth == depth)
                .any(|local| local.name == name)
                || self.static_const_scopes.last().is_some_and(|s| s.contains(&name)))
        {
            return Err(CompilerError::BindingRedeclared(self.vm.resolve_symbol(name).to_string()));
        }
        let func = self.functions.last_mut().unwrap();
        tracing::debug!("[Compiler] Adding local at depth {}", func.scope_depth);
        func.locals.push(Local {
            name,
            depth: func.scope_depth,
            is_captured: false,
            is_mutable,
        });
        func.local_names.push(name);
        func.num_locals += 1;
        if func.num_locals > func.max_slots {
            func.max_slots = func.num_locals;
        }
        Ok(())
    }

    /// Mints a fresh, guaranteed-unique interned symbol for a
    /// compiler-synthesized destructuring scratch local, suffixed with
    /// [`super::Compiler::scratch_counter`]'s next value (L-9).
    ///
    /// `base` is a display prefix only (e.g. `"$destructure"`); the returned
    /// symbol is never resolved back to source, since every scratch local is
    /// write-only (`patterns.rs` claims it via `SetLocal` and reads it back
    /// only through its numeric slot, never by name).
    pub(super) fn fresh_scratch_symbol(&mut self, base: &str) -> Symbol {
        let n = self.scratch_counter;
        self.scratch_counter += 1;
        self.vm.interner.intern(&format!("{base}#{n}"))
    }

    /// Declares a module-level global binding named `name`, recording its
    /// mutability in [`super::Compiler::global_bindings`].
    ///
    /// The shared entry point behind every source-level `let`/`const`
    /// binding at module scope ([`super::patterns`]) — anywhere a name is declared as a global
    /// rather than emitted directly by `class_decl.rs` (see that field's own
    /// doc for why class declarations are exempt). Rejects a same-scope
    /// redeclaration exactly as [`Self::add_local`] does for locals
    /// (L-3/L-5); a `const` may never be reacquired as mutable by a later
    /// `let` of the same name.
    ///
    /// # Errors
    ///
    /// Returns [`CompilerError::BindingRedeclared`] if `name` is already
    /// declared as a global.
    pub(super) fn declare_global(&mut self, name: Symbol, is_mutable: bool) -> Result<(), CompilerError> {
        let source_name = self.vm.resolve_symbol(name);
        if telos_modules::DunderPolicy::default()
            .validate_user_declaration(source_name, telos_modules::DunderRole::Binding)
            .is_err()
        {
            return Err(CompilerError::Message(format!("dunder name '{source_name}' is language-reserved")));
        }
        let is_throwaway = source_name == "_";
        if !is_throwaway {
            let redeclared_this_unit =
                self.global_bindings.contains_key(&name) || self.import_bindings.contains_key(&name) || self.global_static_constants.contains(&name);
            let redeclared_prior_unit = self.unit_kind != UnitKind::Repl && self.vm.heap.module(self.module).global_bindings.contains_key(&name);
            if redeclared_this_unit || redeclared_prior_unit {
                return Err(CompilerError::BindingRedeclared(self.vm.resolve_symbol(name).to_string()));
            }
        }
        self.global_bindings.insert(name, is_mutable);
        Ok(())
    }

    /// Resolves `name` as a local in the current function, returning its slot.
    pub(super) fn resolve_local(&self, name: Symbol) -> Option<usize> {
        self.resolve_local_in(self.functions.len() - 1, name)
    }

    /// Resolves `name` as a local in the function at `func_idx`, returning its
    /// slot index (which doubles as the runtime stack slot within the frame).
    fn resolve_local_in(&self, func_idx: usize, name: Symbol) -> Option<usize> {
        let func = &self.functions[func_idx];
        (0..func.num_locals).rev().find(|&i| func.locals[i].name == name)
    }

    /// Resolves `name` as an upvalue captured by the current function.
    ///
    /// Walks the enclosing function-compilation states (via [`Self::functions`]
    /// indices — no aliasing borrows) marking the captured local so the
    /// enclosing frame closes it on scope exit
    /// ([ADR-0013](../../../docs/adr/accepted/0013-block-closure-upvalues.md)).
    pub(super) fn resolve_upvalue(&mut self, name: Symbol) -> Option<usize> {
        self.resolve_upvalue_in(self.functions.len() - 1, name)
    }

    pub(super) fn resolve_bare_name(&mut self, name: Symbol) -> BareNameResolution {
        if let Some(slot) = self.resolve_local(name) {
            BareNameResolution::Local(slot)
        } else if let Some(upvalue) = self.resolve_upvalue(name) {
            BareNameResolution::Upvalue(upvalue)
        } else if self.resolves_local_global(name) {
            BareNameResolution::Global
        } else if let Some(binding) = self.linked_binding(name) {
            BareNameResolution::Linked(binding)
        } else if self.compiling_privileged_universe() && self.vm.canonical_universe_binding(name).is_some() {
            // Canonical Universe sources may use non-prelude native classes
            // (for example `UseAfterCloseError`) without importing their
            // presentation module. Keep that read linked and scoped to the
            // privileged bootstrap; ordinary user modules must not gain those
            // names implicitly.
            BareNameResolution::Unresolved
        } else if self.resolves_known_global(name) {
            BareNameResolution::Global
        } else if self.functions.last().is_some_and(|function| function.has_source_self) {
            BareNameResolution::ImplicitSelf
        } else {
            BareNameResolution::Unresolved
        }
    }

    /// Returns whether the current compilation unit declares `name` itself.
    ///
    /// A source declaration must shadow a same-spelled canonical prelude
    /// binding. Imports are tracked in `import_bindings` and therefore remain
    /// linked; all other known globals here originate in this unit's source.
    pub(super) fn resolves_local_global(&self, name: Symbol) -> bool {
        (self.known_globals.contains(&name) && !self.import_bindings.contains_key(&name))
            || self.global_bindings.contains_key(&name)
            || self.vm.heap.module(self.module).slot_of(name).is_some()
    }

    /// Recognizes only bindings already known during compilation.
    pub(super) fn resolves_known_global(&self, name: Symbol) -> bool {
        self.known_globals.contains(&name)
            || self.global_bindings.contains_key(&name)
            || self.import_bindings.contains_key(&name)
            || self.vm.heap.module(self.module).slot_of(name).is_some()
            || self
                .linked_bindings
                .as_ref()
                .is_some_and(|bindings| bindings.prelude.contains_key(self.vm.resolve_symbol(name)))
    }

    /// Returns the pre-linked import index for a local binding.
    pub(super) fn linked_binding(&self, name: Symbol) -> Option<ImportBindingId> {
        self.linked_bindings.as_ref().and_then(|bindings| {
            bindings
                .import(self.vm.resolve_symbol(name))
                .map(|info| info.binding)
                .or_else(|| bindings.prelude.get(self.vm.resolve_symbol(name)).copied())
        })
    }

    /// Resolves `name` as an upvalue of the function at `func_idx`, recursing
    /// into the enclosing function when the variable is itself an upvalue there.
    fn resolve_upvalue_in(&mut self, func_idx: usize, name: Symbol) -> Option<usize> {
        if func_idx == 0 {
            return None;
        }
        let enclosing = func_idx - 1;

        // 1. Resolve as a local in the enclosing function -> capture it directly.
        if let Some(slot) = self.resolve_local_in(enclosing, name) {
            self.functions[enclosing].locals[slot].is_captured = true;
            return Some(self.add_upvalue(func_idx, slot, true));
        }

        // 2. Otherwise resolve recursively as an upvalue of the enclosing
        //    function and chain through it.
        if let Some(upvalue_idx) = self.resolve_upvalue_in(enclosing, name) {
            return Some(self.add_upvalue(func_idx, upvalue_idx, false));
        }

        None
    }

    /// Reports whether a name captured from an enclosing function is mutable,
    /// without mutating any capture flags — a read-only mirror of
    /// [`Self::resolve_upvalue_in`]'s local-then-recurse search.
    ///
    /// Closes DEFERRED #13 / L-3's captured-write hole: a block that writes a
    /// `const` local from an enclosing scope through `Bytecode::SetUpvalue`
    /// was not previously checked at all (only direct `SetLocal`/`SetGlobal`
    /// were). Returns `None` if `name` is not found as a local in any
    /// enclosing function (the caller only invokes this once
    /// [`Self::resolve_upvalue`] has already confirmed `name` resolves as an
    /// upvalue at all, so `None` here is unreachable in practice, but the
    /// search is independent so it stays total).
    pub(super) fn resolve_captured_mutable(&self, name: Symbol) -> Option<bool> {
        for func_idx in (0..self.functions.len().saturating_sub(1)).rev() {
            if let Some(slot) = self.resolve_local_in(func_idx, name) {
                return Some(self.functions[func_idx].locals[slot].is_mutable);
            }
        }
        None
    }

    /// Records (deduplicating) an upvalue descriptor on the function at
    /// `func_idx`, returning its index in that function's upvalue list.
    fn add_upvalue(&mut self, func_idx: usize, index: usize, is_local: bool) -> usize {
        let upvalues = &mut self.functions[func_idx].upvalues;
        for (i, upval) in upvalues.iter().enumerate() {
            if upval.index == index && upval.is_local == is_local {
                return i;
            }
        }
        upvalues.push(UpvalueDescriptor { is_local, index });
        upvalues.len() - 1
    }

    /// Emits an ordinary `Invoke` send for operator selector `name` at
    /// `arity` (control-flow.md §1; U5-plan.md §4.1). Always builds the
    /// selector through [`encode_selector`] — never a hand-rolled string —
    /// so the compiler and the primitive registrations in `universe.rs`
    /// stay in lockstep (ADR-0012).
    pub(super) fn emit_operator_send(&mut self, name: &str, arity: u8, range: SourceRange) -> Result<(), CompilerError> {
        let labels = vec![None; arity as usize];
        let selector = encode_selector(name, &labels, SignatureKind::Method(arity));
        let selector_sym = self.vm.interner.intern(&selector);
        let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
        if !self.emit_proven_invoke_if_present(arity, selector_idx, range)? {
            self.emit_invoke(arity, selector_idx, range, InvocationAuthority::Ordinary)?;
        }
        Ok(())
    }

    /// Emits one compiler-authorized internal operator send. VM authorization
    /// covers only this dispatch and is removed before the callee executes.
    pub(super) fn emit_compiler_internal_operator_send(&mut self, name: &str, arity: u8, range: SourceRange) -> Result<(), CompilerError> {
        let labels = vec![None; arity as usize];
        let selector = encode_selector(name, &labels, SignatureKind::Method(arity));
        let selector_sym = self.vm.interner.intern(&selector);
        let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
        self.emit_invoke(arity, selector_idx, range, InvocationAuthority::CompilerInternal)
    }

    /// Emits a 0-arity getter send for `name` using its raw-name selector.
    pub(super) fn emit_getter_send(&mut self, name: &str, range: SourceRange) -> Result<(), CompilerError> {
        let selector_sym = self.vm.interner.intern(name);
        let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
        if !self.emit_proven_invoke_if_present(0, selector_idx, range)? {
            self.emit_invoke(0, selector_idx, range, InvocationAuthority::Ordinary)?;
        }
        Ok(())
    }

    /// Emits one compiler-authorized internal getter send. VM authorization
    /// covers only this dispatch and is removed before the callee executes.
    pub(super) fn emit_compiler_internal_getter_send(&mut self, name: &str, range: SourceRange) -> Result<(), CompilerError> {
        let selector_sym = self.vm.interner.intern(name);
        let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
        self.emit_invoke(0, selector_idx, range, InvocationAuthority::CompilerInternal)
    }
}

#[cfg(test)]
mod send_site_attachment_tests {
    use super::*;
    use crate::chunk::{ExecutableSendSite, SendBoundaryKind};
    use crate::modules::semantic_lowering::{CallEnvironmentSite, DataConstructionLoweringSpec, ModuleLoweringSemantics};
    use crate::typing::RuntimeCallEnvironmentRecipe;
    use crate::vm::VM;
    use std::sync::Arc;
    use telos_common::range::SourceRange;
    use telos_modules::{ModuleId, ModuleKind};
    use telos_semantic::identity::{CallableId, DataConstructorId, DeclarationId, DispatchSide};
    use telos_semantic::metadata::stable_identity::to_stable_callable;

    fn sample_checked_site() -> ExecutableSendSite {
        let contract = Arc::new(DataConstructionLoweringSpec {
            constructor: DataConstructorId::new(telos_semantic::caller_contract::message_declaration()),
            exact_type: None,
            type_recipe: crate::typing::RuntimeTypeRecipe::Closed(crate::typing::RuntimeTypeRef::Overlay(crate::typing::RuntimeOverlayTypeId(0))),
            layout: crate::product::ProductLayoutSpec::new(Vec::new()),
            argument_to_component: Box::new([]),
            component_to_logical: Box::new([]),
        });
        let recipe = contract.type_recipe;
        ExecutableSendSite::Checked {
            caller_surface: None,
            caller_contract: Arc::new(crate::chunk::CheckedCallSiteSpec {
                message_construction: contract,
                arguments: recipe,
                result: recipe,
            }),
        }
    }

    #[test]
    fn tuple_actual_scalar_candidates_attach_only_to_matching_ordinary_sends() {
        use crate::modules::semantic_lowering::{ActualScalarArgumentLoweringSpec, ActualScalarArgumentsLoweringSpec};
        use crate::typing::{MetadataPoolId, RuntimeTypeRecipe, RuntimeTypeRef};
        use telos_common::selector::{Selector, SelectorSlot};
        use telos_semantic::identity::{BodyId, LocalExpressionId};
        let mut vm = VM::new_kernel();
        let module_id = ModuleId::universe_root();
        let module = vm.create_module_with_id(module_id.clone(), ModuleKind::Module, "scalar_site_test", "<test>");
        let target = CallableId::new(
            DeclarationId::new(module_id.clone(), "Target".into()),
            Selector::method("capture", vec![SelectorSlot::Positional]).unwrap(),
            DispatchSide::Instance,
        );
        let actual = Selector::method("capture", vec![SelectorSlot::Positional, SelectorSlot::Label("ready".into())]).unwrap();
        let recipe = RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: telos_type_meta::type_node::TypeNodeId(0),
        });
        let mut lowering = ModuleLoweringSemantics::new(module_id);
        let ranges: Vec<_> = (0..5).map(|i| SourceRange::new(10 + i * 30, 30 + i * 30)).collect();
        for (i, range) in ranges.iter().copied().enumerate() {
            let site = CallEnvironmentSite::source_range(range);
            lowering.send_sites.insert(
                site,
                if i == 4 {
                    sample_checked_site()
                } else {
                    ExecutableSendSite::Proven {
                        caller_surface: None,
                        caller_contract: None,
                        actual_scalar_candidate: None,
                    }
                },
            );
            lowering.actual_scalar_arguments.insert(
                site,
                ActualScalarArgumentsLoweringSpec {
                    runtime_eligible: true, // synthetic plumbing test
                    owner: target.clone(),
                    call: ExpressionId::new(BodyId(1), LocalExpressionId(77)),
                    call_ordinal: 12,
                    target: target.clone(),
                    contributions: Box::new([
                        ActualScalarArgumentLoweringSpec {
                            producer: ExpressionId::new(BodyId(1), LocalExpressionId(81)),
                            producer_ordinal: 3,
                            producer_range: SourceRange::new(range.start + 1, range.start + 2),
                            label: None,
                            recipe: None,
                        },
                        ActualScalarArgumentLoweringSpec {
                            producer: ExpressionId::new(BodyId(1), LocalExpressionId(96)),
                            producer_ordinal: 8,
                            producer_range: SourceRange::new(range.start + 3, range.start + 4),
                            label: Some("ready".into()),
                            recipe: Some(recipe),
                        },
                    ]),
                },
            );
        }
        let mut compiler = Compiler::new_with_bindings(&mut vm, module, 0, UnitKind::File, None);
        compiler.lowering = Some(Arc::new(lowering));
        let matching = compiler.vm.interner.intern(&actual.encode());
        let wrong = compiler.vm.interner.intern("capture(_,wrong)");
        let matching = compiler.add_constant(Value::symbol(matching), ranges[0]).unwrap();
        let wrong = compiler.add_constant(Value::symbol(wrong), ranges[0]).unwrap();
        // A preceding Constant would normally be fused into InvokeConst.
        compiler.emit(Bytecode::Constant(matching), ranges[0]);
        let mut ips = Vec::new();
        for (i, range) in ranges.into_iter().enumerate() {
            compiler
                .emit_invoke_at_site(
                    if i == 2 { 1 } else { 2 },
                    if i == 1 { wrong } else { matching },
                    range,
                    if i == 3 {
                        InvocationAuthority::CompilerInternal
                    } else {
                        InvocationAuthority::Ordinary
                    },
                    CallEnvironmentSite::source_range(range),
                )
                .unwrap();
            ips.push(compiler.functions.last().unwrap().chunk.code.len() - 1);
        }
        let chunk = &mut compiler.functions.last_mut().unwrap().chunk;
        let candidate = chunk.send_site_at(ips[0]).unwrap().actual_scalar_candidate().unwrap();
        assert_eq!(candidate.expression, 12);
        assert_eq!(candidate.contributions[0].producer, 3);
        assert_eq!(candidate.contributions[0].recipe, None);
        assert_eq!(candidate.contributions[1].producer, 8);
        assert_eq!(candidate.contributions[1].recipe, Some(recipe));
        for ip in &ips[1..] {
            assert!(chunk.send_site_at(*ip).and_then(ExecutableSendSite::actual_scalar_candidate).is_none());
        }
        chunk.fuse_superinstructions().unwrap();
        assert!(matches!(chunk.code[ips[0]], Bytecode::Invoke(2, _)));
        assert!(matches!(chunk.code[ips[0] - 1], Bytecode::Constant(_)));
    }

    #[test]
    fn emit_invoke_at_site_attaches_send_sites_orthogonally() {
        let mut vm = VM::new_kernel();
        let module_id = ModuleId::universe_root();
        let module = vm.create_module_with_id(module_id.clone(), ModuleKind::Module, "site_test", "<test>");
        let selector_sym = vm.get_or_intern("pick(_)");
        let invoke_range = SourceRange::new(10, 20);
        let specialized_range = SourceRange::new(30, 40);
        let proven_range = SourceRange::new(50, 60);
        let internal_range = SourceRange::new(70, 80);

        let mut lowering = ModuleLoweringSemantics::new(module_id.clone());
        lowering
            .send_sites
            .insert(CallEnvironmentSite::source_range(invoke_range), sample_checked_site());
        lowering
            .send_sites
            .insert(CallEnvironmentSite::source_range(specialized_range), sample_checked_site());
        lowering.send_sites.insert(
            CallEnvironmentSite::source_range(proven_range),
            ExecutableSendSite::Proven {
                caller_surface: None,
                caller_contract: None,
                actual_scalar_candidate: None,
            },
        );
        lowering
            .send_sites
            .insert(CallEnvironmentSite::source_range(internal_range), sample_checked_site());
        let target_callable = CallableId::new(
            DeclarationId::new(module_id, "Target".into()),
            telos_common::selector::Selector::method("pick", vec![telos_common::selector::SelectorSlot::Positional]).expect("selector"),
            DispatchSide::Instance,
        );
        lowering.call_environment_recipes.insert(
            CallEnvironmentSite::source_range(specialized_range),
            Arc::new(RuntimeCallEnvironmentRecipe {
                callable: to_stable_callable(&target_callable),
                bindings: Box::new([]),
                conformance_slots: Box::new([]),
            }),
        );

        let mut compiler = Compiler::new_with_bindings(&mut vm, module, 0, UnitKind::File, None);
        compiler.lowering = Some(Arc::new(lowering));
        let selector_idx = compiler.add_constant(Value::symbol(selector_sym), invoke_range).expect("constant");

        compiler
            .emit_invoke_at_site(
                1,
                selector_idx,
                invoke_range,
                InvocationAuthority::Ordinary,
                CallEnvironmentSite::source_range(invoke_range),
            )
            .expect("emit Invoke");
        let invoke_ip = compiler.functions.last().unwrap().chunk.code.len() - 1;

        compiler
            .emit_invoke_at_site(
                1,
                selector_idx,
                specialized_range,
                InvocationAuthority::Ordinary,
                CallEnvironmentSite::source_range(specialized_range),
            )
            .expect("emit InvokeSpecialized");
        let specialized_ip = compiler.functions.last().unwrap().chunk.code.len() - 1;

        compiler
            .emit_invoke_at_site(
                1,
                selector_idx,
                proven_range,
                InvocationAuthority::Ordinary,
                CallEnvironmentSite::source_range(proven_range),
            )
            .expect("emit Proven Invoke");
        let proven_ip = compiler.functions.last().unwrap().chunk.code.len() - 1;

        compiler
            .emit_invoke_at_site(
                1,
                selector_idx,
                internal_range,
                InvocationAuthority::CompilerInternal,
                CallEnvironmentSite::source_range(internal_range),
            )
            .expect("emit InvokeCompilerInternal");
        let internal_ip = compiler.functions.last().unwrap().chunk.code.len() - 1;

        let chunk = &compiler.functions.last().unwrap().chunk;
        assert!(matches!(chunk.code[invoke_ip], Bytecode::Invoke(1, _)));
        assert_eq!(chunk.send_site_at(invoke_ip).map(ExecutableSendSite::boundary), Some(SendBoundaryKind::Checked));

        assert!(matches!(chunk.code[specialized_ip], Bytecode::InvokeSpecialized(1, _, _)));
        assert_eq!(
            chunk.send_site_at(specialized_ip).map(ExecutableSendSite::boundary),
            Some(SendBoundaryKind::Checked),
            "InvokeSpecialized must preserve Checked boundary metadata"
        );

        assert!(matches!(chunk.code[proven_ip], Bytecode::Invoke(1, _)));
        assert_eq!(chunk.send_site_at(proven_ip).map(ExecutableSendSite::boundary), Some(SendBoundaryKind::Proven));

        assert!(matches!(chunk.code[internal_ip], Bytecode::InvokeCompilerInternal(1, _)));
        assert!(chunk.send_site_at(internal_ip).is_none());
    }
}
