//! Associated expression lowering to direct bytecodes and family objects (Part 4).

use std::sync::Arc;

use crate::bytecode::Bytecode;
use crate::chunk::{ConditionalFamilyDescriptor, ConditionalFamilyEntry};
use crate::compiler::lib::error::{CompilerError, checked_product_slot};
use crate::compiler::lib::{Compiler, checked_send_arity};
use crate::modules::semantic_lowering::{
    AssociatedLoweringSpec, CallableReferenceLoweringSpec, DataConstructionLoweringSpec, ExecutableConditionalFamilyEntry, ExecutableFamilyCandidateSet,
    FamilyApplicationLoweringSpec, LoweringSiteKind, VariantConstructionLoweringSpec,
};
use crate::parameters::ParameterShape;
use crate::value::Value;
use telos_ast::ast::{AssociatedInvokeExpr, AssociatedLookupExpr, CallableReferenceExpr, CallableReferenceTarget, Expr, PackItem};
use telos_common::range::SourceRange;
use telos_common::selector::SelectorSlot;
use telos_semantic::checker::associated::{BehavioralFamilySpec, FamilyApplicationKind};
use telos_semantic::identity::{DataConstructorId, VariantId};
use telos_semantic::types::FamilyOperationShape;

impl<'vm> Compiler<'vm> {
    fn compile_conditional_family_descriptor(&mut self, entries: &[ExecutableConditionalFamilyEntry], range: SourceRange) -> Result<u16, CompilerError> {
        let mut compiled = Vec::with_capacity(entries.len());
        for entry in entries {
            let fallback_method = self.get_or_compile_conditional_method(&entry.callable)?;
            let fallback_method = self.add_constant(Value::obj(fallback_method), range)?;
            let selector = self.vm.interner.intern(&entry.callable.selector.to_string());
            compiled.push(ConditionalFamilyEntry {
                operation: entry.operation.clone(),
                selector,
                declaring_owner: entry.declaring_owner.clone(),
                side: entry.side,
                fallback_method,
                call_environment_recipe: entry.call_environment_recipe.clone(),
            });
        }
        self.functions.last_mut().unwrap().chunk.executable_semantics.add_conditional_family_descriptor(
            ConditionalFamilyDescriptor {
                entries: compiled.into_boxed_slice(),
            },
            range,
        )
    }

    fn family_application_spec(&self, range: SourceRange) -> Option<FamilyApplicationLoweringSpec> {
        self.lowering().and_then(|l| {
            l.family_applications
                .iter()
                .find(|(site, _)| site.range == range && site.kind == LoweringSiteKind::FamilyApplication)
                .map(|(_, spec)| spec.clone())
        })
    }

    fn family_application_site_exists(&self, range: SourceRange) -> bool {
        self.lowering().is_some_and(|l| {
            l.family_application_sites
                .iter()
                .any(|site| site.range == range && site.kind == LoweringSiteKind::FamilyApplication)
        })
    }

    fn family_value_site_exists(&self, range: SourceRange) -> bool {
        self.lowering().is_some_and(|l| {
            l.family_values
                .iter()
                .any(|site| site.range == range && site.kind == LoweringSiteKind::FamilyApplication)
        })
    }

    /// Lowers an ordinary call on a first-class associated family, when formal
    /// semantics marked this source range as a family application.
    pub fn compile_family_application_call(&mut self, callee: Expr, args: Vec<PackItem>, range: SourceRange) -> Result<bool, CompilerError> {
        let Some(spec) = self.family_application_spec(range) else {
            if self.family_application_site_exists(range) || self.family_value_site_exists(callee.range()) {
                return Err(CompilerError::MissingFamilyApplicationResolution(range));
            }
            return Ok(false);
        };

        // Ordinary receiver-bound families are represented by the general
        // Family object. Let the normal `Function.call` send reach its live
        // runtime router; the associated opcodes below are only for the
        // declaration-owned associated-family representation.
        if matches!(
            spec,
            FamilyApplicationLoweringSpec::Static {
                kind: FamilyApplicationKind::Behavioral,
                ..
            } | FamilyApplicationLoweringSpec::DynamicPack {
                kind: FamilyApplicationKind::Behavioral,
                ..
            }
        ) {
            return Ok(false);
        }

        self.compile_expr(callee)?;
        match spec {
            FamilyApplicationLoweringSpec::Static { operation, arity, .. } => {
                for arg in args {
                    self.compile_pack_item(arg)?;
                }
                let operation_idx = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_family_operation(operation, range)?;
                self.emit(
                    Bytecode::InvokeAssociatedFamilyStatic {
                        operation: operation_idx,
                        arity,
                    },
                    range,
                );
            }
            FamilyApplicationLoweringSpec::DynamicPack { candidates, .. } => {
                let builder_slot = self.reserve_pack_scratch("$family_pack_builder", range)?;
                self.emit(Bytecode::NewArgumentPack, range);
                self.emit(Bytecode::SetLocal(builder_slot), range);
                self.emit(Bytecode::Pop, range);
                self.compile_dynamic_pack_items(builder_slot, args)?;
                self.emit(Bytecode::GetLocal(builder_slot), range);
                let candidates_idx = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_family_candidate_set(ExecutableFamilyCandidateSet { candidates }, range)?;
                self.emit(Bytecode::InvokeAssociatedFamilyPack { candidates: candidates_idx }, range);
                self.attach_send_site_at_range(range)?;
                self.release_pack_scratch_from(builder_slot, 1, range);
            }
        }

        Ok(true)
    }

    /// Lowers a prefix-`&` callable reference from the canonical semantic
    /// product. Ordinary references compile their receiver exactly once;
    /// associated references use the already-resolved callable/family target.
    pub fn compile_callable_reference(&mut self, expr: &CallableReferenceExpr) -> Result<(), CompilerError> {
        let spec = self
            .lowering()
            .and_then(|lowering| {
                lowering
                    .callable_references
                    .iter()
                    .find(|(site, _)| site.range == expr.range && site.kind == LoweringSiteKind::CallableReference)
                    .map(|(_, spec)| spec.clone())
            })
            .ok_or(CompilerError::CallableReferenceNotLoweredYet(expr.range))?;

        match spec {
            CallableReferenceLoweringSpec::MakeAssumedFamily { invocation, result_type } => {
                let CallableReferenceTarget::Bound { receiver, .. } = &expr.target else {
                    return Err(CompilerError::CallableReferenceNotLoweredYet(expr.range));
                };
                let prev_class_side = self.is_class_side_receiver;
                if invocation.requirement.side.is_class() {
                    self.is_class_side_receiver = true;
                }
                let compile_res = self.compile_expr((**receiver).clone());
                self.is_class_side_receiver = prev_class_side;
                compile_res?;
                let index = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_trait_requirement_invocation(invocation, expr.range)?;
                self.emit(Bytecode::MakeAssumedFamily(index), expr.range);
                if let Some(result_type) = result_type {
                    let type_index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_exact_value_type(result_type, expr.range)?;
                    self.emit(Bytecode::RetainRuntimeType(type_index), expr.range);
                }
            }
            CallableReferenceLoweringSpec::MakeExistentialFamily { invocation, result_type } => {
                let CallableReferenceTarget::Bound { receiver, .. } = &expr.target else {
                    return Err(CompilerError::CallableReferenceNotLoweredYet(expr.range));
                };
                self.compile_expr((**receiver).clone())?;
                let index = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_existential_requirement_invocation(invocation, expr.range)?;
                self.emit(Bytecode::MakeExistentialFamily(index), expr.range);
                if let Some(result_type) = result_type {
                    let type_index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_exact_value_type(result_type, expr.range)?;
                    self.emit(Bytecode::RetainRuntimeType(type_index), expr.range);
                }
            }
            CallableReferenceLoweringSpec::MakeBoundFamily {
                spec,
                result_type,
                conditional_members,
                admitted_members,
                trait_invocation,
                pattern_trait_invocations,
                pattern_assumed_invocations,
                pattern_existential_invocations,
            } => {
                let CallableReferenceTarget::Bound { receiver, .. } = &expr.target else {
                    return Err(CompilerError::CallableReferenceNotLoweredYet(expr.range));
                };
                if let Some(invocation) = trait_invocation {
                    self.prepare_trait_invocation_methods(&invocation)?;
                    let prev_class_side = self.is_class_side_receiver;
                    if invocation.selection.requirement.side.is_class() {
                        self.is_class_side_receiver = true;
                    }
                    let compile_res = self.compile_expr((**receiver).clone());
                    self.is_class_side_receiver = prev_class_side;
                    compile_res?;
                    let target_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_trait_invocation(*invocation, expr.range)?;
                    // Reuse wire opcode `MakeTraitBoundMethod` (tag 106) for
                    // ABI compatibility; runtime constructs a live trait-backed
                    // `Object::Family` capability, not a frozen `BoundMethod`.
                    self.emit(Bytecode::MakeTraitBoundMethod(target_idx), expr.range);
                    if let Some(result_type) = result_type {
                        let type_index = self
                            .functions
                            .last_mut()
                            .unwrap()
                            .chunk
                            .executable_semantics
                            .add_exact_value_type(result_type, expr.range)?;
                        self.emit(Bytecode::RetainRuntimeType(type_index), expr.range);
                    }
                    return Ok(());
                }
                let class_side_pattern = admitted_members.iter().any(|member| member.callable.side.is_class())
                    || pattern_assumed_invocations.iter().any(|(_, inv)| inv.requirement.side.is_class());
                let prev_class_side = self.is_class_side_receiver;
                if class_side_pattern {
                    self.is_class_side_receiver = true;
                }
                let compile_res = self.compile_expr((**receiver).clone());
                self.is_class_side_receiver = prev_class_side;
                compile_res?;
                let (spec_idx, kind) = self.compile_behavioral_family_spec(&spec, expr.range)?;
                if matches!(spec, BehavioralFamilySpec::Pattern(_)) {
                    let conditional = if conditional_members.is_empty() {
                        None
                    } else {
                        Some(self.compile_conditional_family_descriptor(&conditional_members, expr.range)?)
                    };
                    let mut trait_invocations = Vec::new();
                    for (member, invocation) in pattern_trait_invocations.into_vec() {
                        self.prepare_trait_invocation_methods(&invocation)?;
                        let index = self
                            .functions
                            .last_mut()
                            .unwrap()
                            .chunk
                            .executable_semantics
                            .add_trait_invocation(invocation, expr.range)?;
                        trait_invocations.push((member, index));
                    }
                    let mut assumed_invocations = Vec::new();
                    for (member, invocation) in pattern_assumed_invocations.into_vec() {
                        let index = self
                            .functions
                            .last_mut()
                            .unwrap()
                            .chunk
                            .executable_semantics
                            .add_trait_requirement_invocation(invocation, expr.range)?;
                        assumed_invocations.push((member, index));
                    }
                    let mut existential_invocations = Vec::new();
                    for (member, invocation) in pattern_existential_invocations.into_vec() {
                        let index = self
                            .functions
                            .last_mut()
                            .unwrap()
                            .chunk
                            .executable_semantics
                            .add_existential_requirement_invocation(invocation, expr.range)?;
                        existential_invocations.push((member, index));
                    }
                    let inventory = self.functions.last_mut().unwrap().chunk.executable_semantics.add_acquired_family_descriptor(
                        crate::chunk::AcquiredFamilyDescriptor {
                            members: Arc::from(admitted_members),
                            conditional,
                            trait_invocations: trait_invocations.into_boxed_slice(),
                            assumed_invocations: assumed_invocations.into_boxed_slice(),
                            existential_invocations: existential_invocations.into_boxed_slice(),
                        },
                        expr.range,
                    )?;
                    self.emit(
                        Bytecode::MakeAcquiredFamily {
                            spec: spec_idx,
                            kind,
                            inventory,
                        },
                        expr.range,
                    );
                } else if conditional_members.is_empty() {
                    self.emit(Bytecode::MakeFamily { spec: spec_idx, kind }, expr.range);
                } else {
                    let conditional_idx = self.compile_conditional_family_descriptor(&conditional_members, expr.range)?;
                    self.emit(
                        Bytecode::MakeConditionalFamily {
                            spec: spec_idx,
                            kind,
                            conditional: conditional_idx,
                        },
                        expr.range,
                    );
                }
                if let Some(result_type) = result_type {
                    let type_index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_exact_value_type(result_type, expr.range)?;
                    self.emit(Bytecode::RetainRuntimeType(type_index), expr.range);
                }
            }
            CallableReferenceLoweringSpec::MakeUnboundFamily {
                spec,
                callable,
                conditional_members,
                admitted_members,
                trait_invocation,
                pattern_trait_invocations,
                pattern_assumed_invocations,
                pattern_existential_invocations,
            } => {
                if !matches!(&expr.target, CallableReferenceTarget::Unbound { .. }) {
                    return Err(CompilerError::CallableReferenceNotLoweredYet(expr.range));
                }
                let (spec_idx, kind) = self.compile_behavioral_family_spec(&spec, expr.range)?;
                let conditional = if conditional_members.is_empty() {
                    None
                } else {
                    Some(self.compile_conditional_family_descriptor(&conditional_members, expr.range)?)
                };
                let mut trait_invocations = Vec::new();
                if let Some(invocation) = trait_invocation {
                    self.prepare_trait_invocation_methods(&invocation)?;
                    let index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_trait_invocation(*invocation, expr.range)?;
                    trait_invocations.push((0, index));
                }
                for (member, invocation) in pattern_trait_invocations.into_vec() {
                    self.prepare_trait_invocation_methods(&invocation)?;
                    let index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_trait_invocation(invocation, expr.range)?;
                    trait_invocations.push((member, index));
                }
                let mut assumed_invocations = Vec::new();
                for (member, invocation) in pattern_assumed_invocations.into_vec() {
                    let index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_trait_requirement_invocation(invocation, expr.range)?;
                    assumed_invocations.push((member, index));
                }
                let mut existential_invocations = Vec::new();
                for (member, invocation) in pattern_existential_invocations.into_vec() {
                    let index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_existential_requirement_invocation(invocation, expr.range)?;
                    existential_invocations.push((member, index));
                }
                let inventory = self.functions.last_mut().unwrap().chunk.executable_semantics.add_acquired_family_descriptor(
                    crate::chunk::AcquiredFamilyDescriptor {
                        members: Arc::from(admitted_members),
                        conditional,
                        trait_invocations: trait_invocations.into_boxed_slice(),
                        assumed_invocations: assumed_invocations.into_boxed_slice(),
                        existential_invocations: existential_invocations.into_boxed_slice(),
                    },
                    expr.range,
                )?;
                self.emit(
                    Bytecode::MakeUnboundFamily {
                        spec: spec_idx,
                        kind,
                        inventory,
                        callable,
                    },
                    expr.range,
                );
            }
            CallableReferenceLoweringSpec::MakeResolvedBoundMethod { target } => {
                let target_idx = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_associated_target(target, expr.range)?;
                self.emit(Bytecode::MakeResolvedBoundMethod(target_idx), expr.range);
            }
            CallableReferenceLoweringSpec::MakeVariantConstructorThunk { variant, construction, .. } => {
                self.compile_variant_constructor_thunk(&variant, construction.as_ref(), expr.range)?;
            }
            CallableReferenceLoweringSpec::MakeDataConstructorThunk {
                constructor,
                operation,
                construction,
            } => {
                self.compile_data_constructor_thunk(&constructor, &operation, &construction, expr.range)?;
            }
            CallableReferenceLoweringSpec::MakeDataComponentThunk { component, logical_index } => {
                self.compile_data_component_thunk(&component, logical_index, expr.range)?;
            }
            CallableReferenceLoweringSpec::MakeAssociatedFamily { mut descriptor } => {
                let registry = telos_semantic::console_intrinsic::ConsoleIntrinsicRegistry::shared_canonical_universe();
                let entries_slice = &mut std::sync::Arc::make_mut(&mut descriptor).entries;
                for entry in entries_slice.iter_mut() {
                    let intrinsic_replacement = if let crate::modules::semantic_lowering::ExecutableFamilyTarget::Behavioral {
                        target: crate::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { callable, .. },
                    } = &entry.target
                    {
                        registry.get(callable).map(|intrinsic| (callable.clone(), intrinsic))
                    } else {
                        None
                    };
                    if let Some((callable, intrinsic)) = intrinsic_replacement {
                        entry.target = crate::modules::semantic_lowering::ExecutableFamilyTarget::Behavioral {
                            target: crate::modules::semantic_lowering::ExecutableInvocationTarget::Intrinsic { callable, intrinsic },
                        };
                    }
                }
                let desc_idx = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_family_descriptor(descriptor, expr.range)?;
                self.emit(Bytecode::MakeAssociatedFamily(desc_idx), expr.range);
            }
        }
        Ok(())
    }

    /// Lowers an associated value expression such as `Option::None`.
    pub fn compile_associated_lookup(&mut self, expr: &AssociatedLookupExpr) -> Result<(), CompilerError> {
        self.compile_associated_lookup_at(expr.range)
    }

    /// Consumes the canonical associated value product for either qualified or
    /// contextually resolved syntax. The source spelling supplies no identity.
    pub(super) fn compile_associated_lookup_at(&mut self, range: SourceRange) -> Result<(), CompilerError> {
        let spec = self.lowering().and_then(|l| {
            l.associated
                .iter()
                .find(|(site, _)| site.range == range && site.kind == LoweringSiteKind::AssociatedLookup)
                .map(|(_, spec)| spec.clone())
        });

        if let Some(spec) = spec {
            match spec {
                AssociatedLoweringSpec::SingletonLoad { variant, construction } => {
                    let var_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_variant_target(&variant, range)?;
                    let ip = self.functions.last().unwrap().chunk.code.len();
                    self.emit(Bytecode::LoadVariantSingleton(var_idx), range);
                    if let Some(construction) = construction {
                        self.functions.last_mut().unwrap().chunk.register_variant_construction_at(ip, construction);
                    }
                    return Ok(());
                }
                AssociatedLoweringSpec::GetDataComponent { logical_index, .. } => {
                    let index = checked_product_slot(logical_index, range)?;
                    self.emit_self(range);
                    self.emit(Bytecode::GetDataComponent(index), range);
                    return Ok(());
                }
                AssociatedLoweringSpec::GetDataProductSlot { logical_index } => {
                    let index = checked_product_slot(logical_index, range)?;
                    self.emit_self(range);
                    self.emit(Bytecode::GetDataProductSlot(index), range);
                    return Ok(());
                }
                AssociatedLoweringSpec::MakeVariantConstructorThunk { variant, construction, .. } => {
                    return self.compile_variant_constructor_thunk(&variant, construction.as_ref(), range);
                }
                AssociatedLoweringSpec::MakeDataConstructorThunk {
                    constructor,
                    operation,
                    construction,
                } => {
                    return self.compile_data_constructor_thunk(&constructor, &operation, &construction, range);
                }
                AssociatedLoweringSpec::MakeDataComponentThunk { component, logical_index } => {
                    return self.compile_data_component_thunk(&component, logical_index, range);
                }
                AssociatedLoweringSpec::MakeResolvedBoundMethod { target } => {
                    let target_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_associated_target(target, range)?;
                    self.emit(Bytecode::MakeResolvedBoundMethod(target_idx), range);
                    return Ok(());
                }
                AssociatedLoweringSpec::LoadCallKeySelector { parameter } => {
                    let index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_type_parameter_class_receiver(parameter, range)?;
                    self.emit(Bytecode::LoadCallKeySelector(index), range);
                    return Ok(());
                }
                AssociatedLoweringSpec::MakeAssociatedFamily { descriptor } => {
                    let desc_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_family_descriptor(descriptor, range)?;
                    self.emit(Bytecode::MakeAssociatedFamily(desc_idx), range);
                    return Ok(());
                }
                _ => {}
            }
        }

        Err(CompilerError::AssociatedLookupNotLoweredYet(range))
    }

    /// Lowers an AssociatedInvoke expression (e.g. `Option::Some(42)`, `Type::method(a, b)`).
    pub fn compile_associated_invoke(&mut self, expr: &AssociatedInvokeExpr) -> Result<Option<usize>, CompilerError> {
        let spec = self.lowering().and_then(|l| {
            l.associated
                .iter()
                .find(|(site, _)| site.range == expr.range && site.kind == LoweringSiteKind::AssociatedInvoke)
                .map(|(_, spec)| spec.clone())
        });

        if let Some(spec) = spec {
            match spec {
                AssociatedLoweringSpec::SingletonLoad { variant, construction } => {
                    let var_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_variant_target(&variant, expr.range)?;
                    let ip = self.functions.last().unwrap().chunk.code.len();
                    self.emit(Bytecode::LoadVariantSingleton(var_idx), expr.range);
                    if let Some(construction) = construction {
                        self.functions.last_mut().unwrap().chunk.register_variant_construction_at(ip, construction);
                    }
                    return Ok(None);
                }
                AssociatedLoweringSpec::ConstructVariant { variant, construction, .. } => {
                    for arg in &expr.args {
                        self.compile_pack_item(arg.clone())?;
                    }
                    let arity = checked_send_arity("variant construction", expr.args.len(), expr.range)?;
                    let var_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_variant_target(&variant, expr.range)?;
                    let ip = self.functions.last().unwrap().chunk.code.len();
                    self.emit(Bytecode::ConstructVariant { variant: var_idx, arity }, expr.range);
                    self.attach_variant_constructor_evidence(ip, expr.range)?;
                    if let Some(construction) = construction {
                        self.functions.last_mut().unwrap().chunk.register_variant_construction_at(ip, construction);
                    }
                    return Ok(None);
                }
                AssociatedLoweringSpec::ConstructData {
                    constructor: _,
                    arity,
                    construction,
                } => {
                    for arg in &expr.args {
                        self.compile_pack_item(arg.clone())?;
                    }
                    let ctor_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_data_construction(construction, expr.range)?;
                    if arity == 0 {
                        self.emit(Bytecode::LoadDataSingleton(ctor_idx), expr.range);
                    } else {
                        self.emit(Bytecode::ConstructData { constructor: ctor_idx, arity }, expr.range);
                    }
                    return Ok(None);
                }
                AssociatedLoweringSpec::InvokeResolvedAssociated { target, .. } => {
                    for arg in &expr.args {
                        self.compile_pack_item(arg.clone())?;
                    }
                    let arity = checked_send_arity("associated invocation", expr.args.len(), expr.range)?;
                    let target_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_associated_target(target, expr.range)?;
                    let ip = self.functions.last().unwrap().chunk.code.len();
                    self.emit(Bytecode::InvokeResolvedAssociated { target: target_idx, arity }, expr.range);
                    return Ok(Some(ip));
                }
                AssociatedLoweringSpec::MakeAssociatedFamily { descriptor } => {
                    let desc_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_family_descriptor(descriptor, expr.range)?;
                    self.emit(Bytecode::MakeAssociatedFamily(desc_idx), expr.range);
                    return Ok(None);
                }
                _ => {}
            }
        }

        Err(CompilerError::AssociatedInvokeNotLoweredYet(expr.range))
    }

    fn compile_behavioral_family_spec(
        &mut self,
        spec: &BehavioralFamilySpec,
        range: SourceRange,
    ) -> Result<(u16, crate::bytecode::FamilySpecKind), CompilerError> {
        match spec {
            BehavioralFamilySpec::Exact(selector) => {
                let symbol = self.vm.interner.intern(&selector.encode());
                Ok((self.add_constant(Value::symbol(symbol), range)?, crate::bytecode::FamilySpecKind::Exact))
            }
            BehavioralFamilySpec::Pattern(pattern) => {
                let pattern_object = crate::heap::SelectorPatternObject::compile(pattern.clone(), &mut self.vm.interner);
                let object = self.vm.heap.alloc(crate::heap::Object::SelectorPattern(Box::new(pattern_object)));
                Ok((self.add_constant(Value::obj(object), range)?, crate::bytecode::FamilySpecKind::Pattern))
            }
        }
    }

    /// Emits a callable thunk that constructs a variant instance when called.
    fn compile_variant_constructor_thunk(
        &mut self,
        variant: &VariantId,
        construction: Option<&Arc<VariantConstructionLoweringSpec>>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let arity = checked_send_arity("variant constructor thunk", variant.selector.slots.len(), range)?;
        let name_sym = self.vm.interner.intern(&format!("thunk::{}", variant.selector));
        let param_names = (0..arity).map(|i| format!("_{i}")).collect();
        let closure = self.compile_block(Vec::new(), name_sym, telos_ast::ast::ClosureParameters::fixed(param_names), false, false, None)?;

        let cls = self.vm.heap.closure_mut(closure);
        let mut callable = (*cls.callable).clone();
        callable.chunk.clear_code();
        let var_idx = callable.chunk.executable_semantics.add_variant_target(variant, range)?;
        // Reserve slot 0 for receiver, arguments in slots 1..=arity
        for slot in 1..=u16::from(arity) {
            callable.chunk.add_instruction(Bytecode::GetLocal(slot), range);
        }
        let ip = callable.chunk.code.len();
        callable.chunk.add_instruction(Bytecode::ConstructVariant { variant: var_idx, arity }, range);
        if let Some(construction) = construction {
            callable.chunk.register_variant_construction_at(ip, construction.clone());
        }
        callable.chunk.add_instruction(Bytecode::Return, range);
        callable.max_slots = (arity as usize) + 2;
        cls.callable = std::rc::Rc::new(callable);

        let const_idx = self.add_constant(Value::obj(closure), range)?;
        self.emit(Bytecode::Closure(const_idx), range);

        Ok(())
    }

    /// Emits a callable thunk that constructs a data instance when called.
    fn compile_data_constructor_thunk(
        &mut self,
        constructor: &DataConstructorId,
        operation: &FamilyOperationShape,
        construction: &DataConstructionLoweringSpec,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let arity = checked_send_arity("data constructor thunk", operation.slots.len(), range)?;
        let name_sym = self.vm.interner.intern(&format!("thunk::{}", constructor.owner.name));
        let param_names = (0..arity).map(|i| format!("_{i}")).collect();
        let closure = self.compile_block(Vec::new(), name_sym, telos_ast::ast::ClosureParameters::fixed(param_names), false, false, None)?;

        let cls = self.vm.heap.closure_mut(closure);
        let mut callable = (*cls.callable).clone();
        callable.chunk.clear_code();
        let constructor_labels = operation
            .slots
            .iter()
            .map(|slot| match slot {
                SelectorSlot::Label(label) => Some(self.vm.interner.intern(label)),
                SelectorSlot::Positional => None,
            })
            .collect::<Option<Vec<_>>>();
        if let Some(labels) = constructor_labels.filter(|labels| !labels.is_empty()) {
            callable.parameter_shape = ParameterShape::closure_with_labels(labels);
        }
        let ctor_idx = callable
            .chunk
            .executable_semantics
            .add_data_construction(std::sync::Arc::new(construction.clone()), range)?;
        // Reserve slot 0 for receiver, arguments in slots 1..=arity
        for slot in 1..=u16::from(arity) {
            callable.chunk.add_instruction(Bytecode::GetLocal(slot), range);
        }
        if arity == 0 {
            callable.chunk.add_instruction(Bytecode::LoadDataSingleton(ctor_idx), range);
        } else {
            callable.chunk.add_instruction(Bytecode::ConstructData { constructor: ctor_idx, arity }, range);
        }
        callable.chunk.add_instruction(Bytecode::Return, range);
        callable.max_slots = (arity as usize) + 2;
        cls.callable = std::rc::Rc::new(callable);

        let const_idx = self.add_constant(Value::obj(closure), range)?;
        self.emit(Bytecode::Closure(const_idx), range);

        Ok(())
    }

    /// Emits a callable thunk that projects a declared data component from a single receiver argument.
    fn compile_data_component_thunk(
        &mut self,
        component: &telos_semantic::identity::DataComponentId,
        logical_index: u32,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let index = checked_product_slot(logical_index, range)?;
        let name_sym = self.vm.interner.intern(&format!("thunk::{}#{}", component.owner.name, component.index));
        let closure = self.compile_block(
            Vec::new(),
            name_sym,
            telos_ast::ast::ClosureParameters::fixed(vec!["_0".to_string()]),
            false,
            false,
            None,
        )?;

        let cls = self.vm.heap.closure_mut(closure);
        let mut callable = (*cls.callable).clone();
        callable.chunk.clear_code();
        callable.chunk.add_instruction(Bytecode::GetLocal(1), range);
        callable.chunk.add_instruction(Bytecode::GetDataComponent(index), range);
        callable.chunk.add_instruction(Bytecode::Return, range);
        callable.max_slots = 3;
        cls.callable = std::rc::Rc::new(callable);

        let const_idx = self.add_constant(Value::obj(closure), range)?;
        self.emit(Bytecode::Closure(const_idx), range);

        Ok(())
    }
}
