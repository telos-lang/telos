//! Inherent impl behavior member compilation and target installation.

use crate::bytecode::Bytecode;
use crate::compiler::attributes::CompileMode;
use crate::compiler::lib::class_decl::{member_visibility, rest_layout, rest_selector};
use crate::compiler::lib::error::CompilerError;
use crate::compiler::lib::{Compiler, checked_send_arity};
use crate::heap::ObjRef;
use crate::method::{MethodKind, MethodObject, Signature, SignatureKind, encode_selector, make_signature};
use crate::value::Value;
use telos_ast::ast::{
    Attribute, BehaviorMember, ClosureParameters, DelegatedAccessorDef, DelegatedAccessorKind, ImplementationKind, IndexAccessor, Visibility,
};
use telos_common::range::SourceRange;
use telos_common::selector::SelectorKind;
use telos_modules::DeclarationId;
use telos_semantic::identity::{CallableId, CallableOwnerId, DispatchSide, VariantId, module_behavior_declaration};

pub(crate) struct CompiledBehaviorMember {
    pub method_obj: ObjRef,
    pub method_obj_idx: u16,
    pub selector_const: u16,
    pub is_class_side: bool,
    pub range: SourceRange,
    pub attributes: Box<[Attribute]>,
}

impl<'vm> Compiler<'vm> {
    /// Compiles one ordinary getter/setter projection for a direct-field
    /// delegation. The target field and slot are resolved by the owning class
    /// layout; no delegation-specific runtime method or lookup is introduced.
    pub(crate) fn compile_delegated_accessor(
        &mut self,
        delegation: &DelegatedAccessorDef,
        target_field: &str,
        setter: bool,
        expected_callable: Option<&CallableId>,
    ) -> Result<CompiledBehaviorMember, CompilerError> {
        let supports_accessor = matches!(
            (delegation.kind, setter),
            (DelegatedAccessorKind::Getter, false) | (DelegatedAccessorKind::Setter, true) | (DelegatedAccessorKind::ReadWrite, _)
        );
        if !supports_accessor {
            return Err(CompilerError::ImplCallableMismatch(delegation.range));
        }

        let selector = make_signature(&delegation.name, if setter { SignatureKind::Setter } else { SignatureKind::Getter });
        let selector_sym = self.vm.interner.intern(&selector);
        if let Some(expected) = expected_callable
            && (expected.selector.encode() != selector || expected.side != DispatchSide::Instance)
        {
            return Err(CompilerError::ImplCallableMismatch(delegation.range));
        }

        let class_key = self.current_class.ok_or(CompilerError::ImplCallableMismatch(delegation.range))?;
        let field_sym = self.vm.interner.intern(target_field);
        let slot = self
            .vm
            .field_layouts
            .get(&class_key)
            .and_then(|layout| layout.field_slots.get(&field_sym).copied())
            .ok_or(CompilerError::ImplCallableMismatch(delegation.range))?;

        let prior_static = self.is_static_context;
        self.is_static_context = false;
        let closure = self.compile_generated_field_accessor(selector_sym, slot, setter, delegation.range);
        self.is_static_context = prior_static;
        let closure = closure?;

        let signature_kind = if setter { SignatureKind::Setter } else { SignatureKind::Getter };
        let method_obj = self.alloc_source_method(MethodObject::new_single_positional(selector_sym, signature_kind, MethodKind::Closure(closure)));
        self.vm.heap.method_mut(method_obj).visibility = member_visibility(Visibility::Public);

        let strip_metadata = match self.vm.compile_mode {
            CompileMode::Debug => self.vm.strip_contract_metadata,
            CompileMode::Release => self.vm.strip_contract_metadata,
            CompileMode::Unchecked => true,
        };
        if !strip_metadata {
            let contracts = self.build_contracts_metadata(&delegation.attributes)?;
            if !contracts.is_empty() {
                self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
            }
        }

        let method_obj_idx = self.add_constant(Value::obj(method_obj), delegation.range)?;
        let selector_const = self.add_constant(Value::symbol(selector_sym), delegation.range)?;
        Ok(CompiledBehaviorMember {
            method_obj,
            method_obj_idx,
            selector_const,
            is_class_side: false,
            range: delegation.range,
            attributes: delegation.attributes.clone().into_boxed_slice(),
        })
    }

    /// Compiles accepted conformance witnesses and trait defaults into
    /// detached method objects. These handles are VM-rooted and callable by
    /// semantic identity; this path never emits a class-method installation.
    pub(crate) fn compile_detached_methods(&mut self, program: &telos_ast::ast::Program) -> Result<(), CompilerError> {
        let specs = self
            .lowering()
            .map(|lowering| lowering.detached_methods.values().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        for spec in specs {
            let (member, receiver_mode, force_public) = match &spec.source {
                crate::modules::semantic_lowering::DetachedMethodSource::ConformanceWitness { impl_id, source_member_index } => {
                    let Some(impl_def) = self.inherent_impl_defs.get(impl_id) else {
                        return Err(CompilerError::MissingImplLoweringSemantics(SourceRange::new(0, 0)));
                    };
                    let member = impl_def
                        .members
                        .get(*source_member_index)
                        .and_then(|member| member.behavior().cloned())
                        .ok_or(CompilerError::ImplCallableMismatch(impl_def.range))?;
                    (member, super::state::ActivationReceiverMode::MethodSelf, false)
                }
                crate::modules::semantic_lowering::DetachedMethodSource::TraitDefault {
                    trait_declaration,
                    source_member_index,
                } => {
                    let Some(member) = program.statements.iter().find_map(|statement| match statement {
                        telos_ast::ast::Statement::Trait(trait_def)
                            if telos_modules::DeclarationId::new(self.vm.heap.module(self.module).id.clone(), trait_def.name.clone().into())
                                == *trait_declaration =>
                        {
                            trait_def.members.get(*source_member_index).and_then(|member| member.behavior().cloned())
                        }
                        _ => None,
                    }) else {
                        return Err(CompilerError::ImplCallableMismatch(SourceRange::new(0, 0)));
                    };
                    (member, super::state::ActivationReceiverMode::MethodSelf, false)
                }
                crate::modules::semantic_lowering::DetachedMethodSource::ModuleFunction { module, selector } => {
                    // Typed route arms share one selector; the source-ordinal
                    // callable identity picks the arm's own body.
                    let Some((member, is_exported)) = program.statements.iter().find_map(|statement| match statement {
                        telos_ast::ast::Statement::Function(function)
                            if function.selector().as_ref() == Some(selector)
                                && telos_semantic::module_functions::callable_id_for_function_in(module.clone(), &program.statements, function).as_ref()
                                    == Some(&spec.callable) =>
                        {
                            Some((function.behavior.clone(), function.export_range.is_some()))
                        }
                        _ => None,
                    }) else {
                        return Err(CompilerError::ImplCallableMismatch(SourceRange::new(0, 0)));
                    };
                    (member, super::state::ActivationReceiverMode::HiddenModule, is_exported)
                }
            };
            if matches!(&spec.source, crate::modules::semantic_lowering::DetachedMethodSource::TraitDefault { .. })
                && !member.body().is_executable()
                && member.implementation() == telos_common::modifier::ImplementationKind::Native
            {
                let descriptor = crate::native::trait_default_primitive_for_callable(&spec.callable)
                    .ok_or_else(|| CompilerError::Message(format!("native trait default {:?} has no exact canonical implementation", spec.callable)))?;
                let method = if let Some(&cached) = self.vm.detached_method_objects.get(&spec.callable) {
                    let method = self.vm.heap.method(cached);
                    if method.holder.is_some()
                        || !method.is_primitive()
                        || method.origin.module != Some(self.module)
                        || self.vm.typing_registry.method_implementations.get(cached).and_then(|entry| entry.trait_default) != Some(descriptor.key)
                    {
                        return Err(CompilerError::Message(format!(
                            "native trait default {:?} conflicts with cached method",
                            spec.callable
                        )));
                    }
                    cached
                } else {
                    crate::native::install_trait_default(self.vm, descriptor, self.module)
                };
                self.register_detached_method_metadata(&spec.callable, method)?;
                continue;
            }
            let native_module_key = if matches!(receiver_mode, super::state::ActivationReceiverMode::HiddenModule)
                && !member.body().is_executable()
                && member.implementation() == telos_common::modifier::ImplementationKind::Native
            {
                let module_id = self.vm.heap.module(self.module).id.clone();
                let expected_callable = CallableId::new(module_behavior_declaration(module_id), spec.callable.selector.clone(), DispatchSide::Instance);
                if spec.callable != expected_callable {
                    return Err(CompilerError::ImplCallableMismatch(SourceRange::new(0, 0)));
                }
                Some(
                    crate::native::module_function_primitive_for_callable(&spec.callable)
                        .ok_or_else(|| CompilerError::Message(format!("native module function {:#?} has no exact canonical implementation", spec.callable)))?
                        .key,
                )
            } else {
                None
            };

            if let Some(&method) = self.vm.detached_method_objects.get(&spec.callable) {
                if matches!(receiver_mode, super::state::ActivationReceiverMode::HiddenModule) && self.vm.heap.method(method).is_primitive() {
                    let Some(key) = native_module_key else {
                        return Err(CompilerError::Message(format!(
                            "cached primitive for module callable {:#?} has no matching native source declaration",
                            spec.callable
                        )));
                    };
                    let holder = self.vm.heap.module(self.module).behavior_class();
                    let selector = self.vm.interner.intern(&spec.callable.selector.encode());
                    if !crate::native::install::module_function_method_matches(self.vm, method, key, holder, selector) {
                        return Err(CompilerError::Message(format!(
                            "cached primitive for module callable {:#?} does not match its exact native registration",
                            spec.callable
                        )));
                    }
                } else if native_module_key.is_some() {
                    return Err(CompilerError::Message(format!(
                        "cached method for native module callable {:#?} is not its registered primitive",
                        spec.callable
                    )));
                }
                self.register_detached_method_metadata(&spec.callable, method)?;
                continue;
            }

            if matches!(receiver_mode, super::state::ActivationReceiverMode::HiddenModule)
                && !member.body().is_executable()
                && member.implementation() == telos_common::modifier::ImplementationKind::Native
                && native_module_key.is_some()
            {
                let holder = self.vm.heap.module(self.module).behavior_class();
                let method_obj = crate::native::install_module_function_primitive(self.vm, holder, &spec.callable)
                    .map_err(|error| CompilerError::Message(error.to_string()))?;
                {
                    let method = self.vm.heap.method_mut(method_obj);
                    method.visibility = if force_public {
                        crate::method::MemberVisibility::Public
                    } else {
                        crate::method::MemberVisibility::Module
                    };
                    method.origin.module = Some(self.module);
                }
                self.register_detached_method_metadata(&spec.callable, method_obj)?;
                continue;
            }
            let compiled = self.compile_behavior_member_with_receiver_mode(&member, &spec.callable, receiver_mode)?;
            if matches!(receiver_mode, super::state::ActivationReceiverMode::HiddenModule) {
                self.vm.heap.method_mut(compiled.method_obj).visibility = if force_public {
                    crate::method::MemberVisibility::Public
                } else {
                    crate::method::MemberVisibility::Module
                };
            } else if force_public {
                self.vm.heap.method_mut(compiled.method_obj).visibility = crate::method::MemberVisibility::Public;
            }
            if let Some(route) = self.lowering().and_then(|lowering| lowering.route_arms.get(&spec.callable).cloned()) {
                // Module-function arms are installed at compile time, so the
                // arm state is set here; predicates attach at runtime once
                // their classes exist.
                let expected_slots =
                    u16::try_from(route.slots.len()).map_err(|_| CompilerError::Message("typed route arm has too many discriminating slots".into()))?;
                self.vm.heap.method_mut(compiled.method_obj).route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
                    rank: route.rank,
                    arm_count: route.arm_count,
                    expected_slots,
                    slots: Vec::new(),
                    expected: Some(route.expected.clone()),
                })));
                let range = SourceRange::new(0, 0);
                let method_constant = self.add_constant(crate::value::Value::obj(compiled.method_obj), range)?;
                self.pending_route_predicates.push(super::PendingRoutePredicates {
                    method_constant,
                    slots: route.slots.clone(),
                    range,
                });
            }
            self.register_detached_method_metadata(&spec.callable, compiled.method_obj)?;
            if let crate::modules::semantic_lowering::DetachedMethodSource::ConformanceWitness { impl_id, .. } = &spec.source
                && let Some(impl_def) = self.inherent_impl_defs.get(impl_id)
                && let telos_ast::ast::ImplKind::Conformance { trait_refs, .. } = &impl_def.kind
                && let telos_ast::ast::TypeAnnotationExpr::Reference(target_ref) = &impl_def.target.expr
            {
                let target_name = target_ref.leaf_name().to_string();
                let target_sym = self.vm.interner.intern(&target_name);
                let target_mod = self
                    .vm
                    .heap
                    .module(self.module)
                    .slot_of(target_sym)
                    .and_then(|slot| self.vm.heap.module(self.module).globals[slot].as_obj())
                    .and_then(|obj| self.vm.heap.as_class(obj))
                    .and_then(|cls| cls.defining_module.clone())
                    .unwrap_or_else(|| self.vm.heap.module(self.module).id.clone());
                let key = (Some(target_mod), target_name);
                let has_trait = |name: &str| {
                    trait_refs
                        .iter()
                        .any(|tr| matches!(&tr.expr, telos_ast::ast::TypeAnnotationExpr::Reference(r) if r.leaf_name() == name))
                };
                if has_trait("Display") && matches!(&spec.callable.selector.base, telos_common::selector::SelectorBase::Named(name) if name == "format") {
                    self.vm.display_witness_callables.insert(key.clone(), spec.callable.clone());
                }
                if has_trait("Debug") && matches!(&spec.callable.selector.base, telos_common::selector::SelectorBase::Named(name) if name == "debugFormat") {
                    self.vm.debug_witness_callables.insert(key, spec.callable.clone());
                }
            }
        }
        Ok(())
    }

    fn register_detached_method_metadata(&mut self, callable: &CallableId, method: ObjRef) -> Result<(), CompilerError> {
        if let Some(existing) = self.vm.detached_method_objects.get(callable).copied() {
            if existing != method {
                return Err(CompilerError::Message(format!(
                    "detached callable {callable:?} was compiled to conflicting method objects {existing:?} and {method:?}"
                )));
            }
        } else {
            self.vm.detached_method_objects.insert(callable.clone(), method);
        }

        if callable.is_module_function() {
            self.vm
                .install_module_behavior_method(self.module, method)
                .map_err(|error| CompilerError::Message(error.to_string()))?;
        }

        let stable_callable = if let Some(projects) = self.vm.pending_metadata_project_universe.as_deref() {
            telos_semantic::metadata::stable_identity::to_stable_callable_with_context(
                callable,
                &telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects),
            )
        } else if callable.owner.module().project.is_universe() {
            // Source-built Universe bootstrap has a single accepted builtin
            // identity even before ordinary package materialization installs
            // its project-universe context.
            telos_semantic::metadata::stable_identity::to_stable_callable(callable)
        } else {
            return Err(CompilerError::Message(format!(
                "detached callable {callable:?} has no explicit stable project identity context"
            )));
        };
        self.vm
            .bind_detached_callable_metadata(&stable_callable, method)
            .map_err(|error| CompilerError::Message(error.to_string()))?;
        Ok(())
    }

    /// Compiles a single [`BehaviorMember`] into a method object constant and selector constant.
    ///
    /// Validates that the generated selector and side strictly match the supplied
    /// target-owned [`CallableId`]; any mismatch fails closed.
    pub(crate) fn compile_behavior_member(&mut self, member: &BehaviorMember, expected_callable: &CallableId) -> Result<CompiledBehaviorMember, CompilerError> {
        self.compile_behavior_member_with_receiver_mode(member, expected_callable, super::state::ActivationReceiverMode::MethodSelf)
    }

    pub(crate) fn compile_behavior_member_with_receiver_mode(
        &mut self,
        member: &BehaviorMember,
        expected_callable: &CallableId,
        receiver_mode: super::state::ActivationReceiverMode,
    ) -> Result<CompiledBehaviorMember, CompilerError> {
        let primitive = match member {
            BehaviorMember::Method(method) => Some((method.is_primitive, method.implementation)),
            BehaviorMember::Getter(getter) => Some((getter.is_primitive, getter.implementation)),
            BehaviorMember::Setter(setter) => Some((setter.is_primitive, setter.implementation)),
            BehaviorMember::Index(index) => Some((index.is_primitive, index.implementation)),
        };
        if let Some((true, implementation)) = primitive {
            if implementation != telos_common::modifier::ImplementationKind::Native {
                return Err(CompilerError::Message(
                    "primitive.requires_native: primitive callables must also be native".to_string(),
                ));
            }
            if !self.compiling_privileged_universe() {
                return Err(CompilerError::Message(
                    "primitive.universe_only: primitive declarations are permitted only in the canonical Universe project".to_string(),
                ));
            }
        }
        let strip_metadata = match self.vm.compile_mode {
            CompileMode::Debug => false,
            CompileMode::Release => self.vm.strip_contract_metadata,
            CompileMode::Unchecked => true,
        };

        match member {
            BehaviorMember::Method(method_def) => {
                let range = method_def.range;
                let rest = rest_layout(&method_def.params, &mut self.vm.interner);
                let structural_arity = method_def.params.iter().filter(|param| !param.is_rest()).count();
                let encoded_arity = checked_send_arity("method declaration", structural_arity, method_def.range)?;
                let sig_kind = SignatureKind::Method(encoded_arity);
                let selector = if rest.is_some() {
                    rest_selector(&method_def.name, &method_def.params)
                } else {
                    let labels: Vec<Option<String>> = method_def.params.iter().map(|p| p.label.clone()).collect();
                    encode_selector(&method_def.name, &labels, sig_kind)
                };
                let selector_sym = self.vm.interner.intern(&selector);

                let is_class_side = method_def.side == telos_ast::ast::MemberSideSyntax::Class;
                let side = if is_class_side { DispatchSide::Class } else { DispatchSide::Instance };

                // Validate that generated selector and side match the target-owned CallableId
                // The semantic CallableId names a method by its fixed slots only
                // (rest parameters carry no `SelectorSlot`), while the runtime
                // selector spells rest slots as `*`/`**`/`***`. Compare the
                // structural identity, not the runtime spelling.
                let structural_selector = if rest.is_some() {
                    let labels: Vec<Option<String>> = method_def.params.iter().filter(|p| !p.is_rest()).map(|p| p.label.clone()).collect();
                    encode_selector(&method_def.name, &labels, sig_kind)
                } else {
                    selector.clone()
                };
                if matches!(structural_selector.as_str(), "===(_)" | "===") {
                    return Err(CompilerError::Message(format!(
                        "reserved semantic selector `{structural_selector}` cannot be declared in an impl",
                    )));
                }
                if expected_callable.selector.encode() != structural_selector || expected_callable.side != side {
                    return Err(CompilerError::ImplCallableMismatch(range));
                }

                let param_names: Vec<String> = method_def.params.iter().map(|p| p.name.clone()).collect();
                self.is_static_context = is_class_side;
                let body_stmts = match super::member_body_statements(method_def.body.clone()) {
                    Some(stmts) => stmts,
                    None => {
                        if method_def.implementation == ImplementationKind::Foreign {
                            return Err(CompilerError::ForeignBindingUnimplemented(method_def.name.clone(), method_def.range));
                        }
                        return Err(CompilerError::DeclarationBodyRequiresImplementation(method_def.name.clone(), method_def.range));
                    }
                };
                self.pending_rest_param_names = if rest.is_some() {
                    method_def.params.iter().filter(|p| p.is_rest()).map(|p| p.name.clone()).collect()
                } else {
                    Vec::new()
                };
                let closure_result =
                    self.compile_block_with_receiver_mode(body_stmts, selector_sym, ClosureParameters::fixed(param_names), receiver_mode, false, None);
                let closure = closure_result?;

                let signature = match rest {
                    Some(rest) => Signature::new_with_arity(selector_sym, sig_kind, rest.fixed_positionals(), Some(rest)),
                    None => {
                        let positional_arity = method_def.params.iter().filter(|param| param.label.is_none()).count();
                        Signature::new(
                            selector_sym,
                            sig_kind,
                            checked_send_arity("method declaration", positional_arity, method_def.range)?,
                        )
                    }
                };
                let method_obj = self.alloc_source_method(MethodObject::new_single(signature, MethodKind::Closure(closure)));
                {
                    let method = self.vm.heap.method_mut(method_obj);
                    method.visibility = member_visibility(method_def.visibility);
                }

                if !strip_metadata {
                    let contracts = self.build_contracts_metadata(&method_def.attributes)?;
                    if !contracts.is_empty() {
                        self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                    }
                }

                let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                let selector_const = self.add_constant(Value::symbol(selector_sym), range)?;

                Ok(CompiledBehaviorMember {
                    method_obj,
                    method_obj_idx,
                    selector_const,
                    is_class_side,
                    range,
                    attributes: method_def.attributes.clone().into_boxed_slice(),
                })
            }
            BehaviorMember::Getter(getter_def) => {
                let range = getter_def.range;
                let selector = make_signature(&getter_def.name, SignatureKind::Getter);
                let selector_sym = self.vm.interner.intern(&selector);

                let is_class_side = getter_def.side == telos_ast::ast::MemberSideSyntax::Class;
                let side = if is_class_side { DispatchSide::Class } else { DispatchSide::Instance };

                if expected_callable.selector.encode() != selector || expected_callable.side != side {
                    return Err(CompilerError::ImplCallableMismatch(range));
                }

                self.is_static_context = is_class_side;
                let body_stmts = match super::member_body_statements(getter_def.body.clone()) {
                    Some(stmts) => stmts,
                    None => {
                        if getter_def.implementation == ImplementationKind::Foreign {
                            return Err(CompilerError::ForeignBindingUnimplemented(getter_def.name.clone(), getter_def.range));
                        }
                        return Err(CompilerError::DeclarationBodyRequiresImplementation(getter_def.name.clone(), getter_def.range));
                    }
                };
                let closure =
                    self.compile_block_with_receiver_mode(body_stmts, selector_sym, ClosureParameters::fixed(Vec::new()), receiver_mode, false, None)?;

                let method_obj = self.alloc_source_method(MethodObject::new_single_positional(
                    selector_sym,
                    SignatureKind::Getter,
                    MethodKind::Closure(closure),
                ));
                self.vm.heap.method_mut(method_obj).visibility = member_visibility(getter_def.visibility);

                if !strip_metadata {
                    let contracts = self.build_contracts_metadata(&getter_def.attributes)?;
                    if !contracts.is_empty() {
                        self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                    }
                }

                let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                let selector_const = self.add_constant(Value::symbol(selector_sym), range)?;

                Ok(CompiledBehaviorMember {
                    method_obj,
                    method_obj_idx,
                    selector_const,
                    is_class_side,
                    range,
                    attributes: getter_def.attributes.clone().into_boxed_slice(),
                })
            }
            BehaviorMember::Setter(setter_def) => {
                let range = setter_def.range;
                let selector = make_signature(&setter_def.name, SignatureKind::Setter);
                let selector_sym = self.vm.interner.intern(&selector);

                let is_class_side = setter_def.side == telos_ast::ast::MemberSideSyntax::Class;
                let side = if is_class_side { DispatchSide::Class } else { DispatchSide::Instance };

                if expected_callable.selector.encode() != selector || expected_callable.side != side {
                    return Err(CompilerError::ImplCallableMismatch(range));
                }

                self.is_static_context = is_class_side;
                let body_stmts = match super::member_body_statements(setter_def.body.clone()) {
                    Some(stmts) => stmts,
                    None => {
                        if setter_def.implementation == ImplementationKind::Foreign {
                            return Err(CompilerError::ForeignBindingUnimplemented(setter_def.name.clone(), setter_def.range));
                        }
                        return Err(CompilerError::DeclarationBodyRequiresImplementation(setter_def.name.clone(), setter_def.range));
                    }
                };
                let closure = self.compile_block_with_receiver_mode(
                    body_stmts,
                    selector_sym,
                    ClosureParameters::fixed(vec![setter_def.param.name.clone()]),
                    receiver_mode,
                    false,
                    None,
                )?;

                let method_obj = self.alloc_source_method(MethodObject::new_single_positional(
                    selector_sym,
                    SignatureKind::Setter,
                    MethodKind::Closure(closure),
                ));
                self.vm.heap.method_mut(method_obj).visibility = member_visibility(setter_def.visibility);

                if !strip_metadata {
                    let contracts = self.build_contracts_metadata(&setter_def.attributes)?;
                    if !contracts.is_empty() {
                        self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                    }
                }

                let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                let selector_const = self.add_constant(Value::symbol(selector_sym), range)?;

                Ok(CompiledBehaviorMember {
                    method_obj,
                    method_obj_idx,
                    selector_const,
                    is_class_side,
                    range,
                    attributes: setter_def.attributes.clone().into_boxed_slice(),
                })
            }
            BehaviorMember::Index(index_def) => {
                let range = index_def.range;
                let arity = checked_send_arity("subscript declaration", index_def.params.len(), index_def.range)?;
                let labels: Vec<Option<String>> = index_def.params.iter().map(|p| p.label.clone()).collect();

                let mut param_names: Vec<String> = index_def.params.iter().map(|p| p.name.clone()).collect();
                let sig_kind = match &index_def.accessor {
                    IndexAccessor::Get => SignatureKind::SubscriptGet(arity),
                    IndexAccessor::Set { value } => {
                        checked_send_arity("subscript declaration", index_def.params.len() + 1, index_def.range)?;
                        param_names.push(value.name.clone());
                        SignatureKind::SubscriptSet(arity)
                    }
                };

                let selector = encode_selector("", &labels, sig_kind);
                let selector_sym = self.vm.interner.intern(&selector);

                if expected_callable.selector.encode() != selector || expected_callable.side != DispatchSide::Instance {
                    return Err(CompilerError::ImplCallableMismatch(range));
                }

                self.is_static_context = false;
                let body = match super::member_body_statements(index_def.body.clone()) {
                    Some(stmts) => stmts,
                    None => {
                        if index_def.implementation == ImplementationKind::Foreign {
                            return Err(CompilerError::ForeignBindingUnimplemented("subscript".into(), index_def.range));
                        }
                        return Err(CompilerError::DeclarationBodyRequiresImplementation("subscript".into(), index_def.range));
                    }
                };
                let closure = self.compile_block_with_receiver_mode(body, selector_sym, ClosureParameters::fixed(param_names), receiver_mode, false, None)?;

                let positional_arity = index_def.params.iter().filter(|param| param.label.is_none()).count()
                    + usize::from(matches!(&index_def.accessor, IndexAccessor::Set { .. }));
                let positional_arity = checked_send_arity("subscript declaration", positional_arity, index_def.range)?;
                let signature = Signature::new(selector_sym, sig_kind, positional_arity);
                let method_obj = self.alloc_source_method(MethodObject::new_single(signature, MethodKind::Closure(closure)));
                self.vm.heap.method_mut(method_obj).visibility = member_visibility(index_def.visibility);

                if !strip_metadata {
                    let contracts = self.build_contracts_metadata(&index_def.attributes)?;
                    if !contracts.is_empty() {
                        self.vm.heap.method_mut(method_obj).contracts = Some(contracts);
                    }
                }

                let method_obj_idx = self.add_constant(Value::obj(method_obj), range)?;
                let selector_const = self.add_constant(Value::symbol(selector_sym), range)?;

                Ok(CompiledBehaviorMember {
                    method_obj,
                    method_obj_idx,
                    selector_const,
                    is_class_side: false,
                    range,
                    attributes: index_def.attributes.clone().into_boxed_slice(),
                })
            }
        }
    }

    /// Looks up or compiles the compiled method object for a conditional inherent callable.
    pub(crate) fn get_or_compile_conditional_method(&mut self, callable: &CallableId) -> Result<ObjRef, CompilerError> {
        if let Some(&obj_ref) = self.vm.detached_method_objects.get(callable) {
            return Ok(obj_ref);
        }
        if let Some(&obj_ref) = self.conditional_method_objects.get(callable) {
            return Ok(obj_ref);
        }
        for specs in self.inherent_impl_specs.values() {
            for spec in specs {
                for member_lowering in spec.members.iter() {
                    if &member_lowering.callable == callable {
                        if let Some(impl_def) = self.inherent_impl_defs.get(&spec.id).cloned() {
                            if let Some(member) = impl_def.members.get(member_lowering.source_member_index).and_then(|member| member.behavior()) {
                                let is_conditional = spec.is_conditional;
                                let compiled = self.compile_behavior_member(member, callable)?;
                                self.conditional_method_objects.insert(callable.clone(), compiled.method_obj);
                                if is_conditional {
                                    self.vm.typing_registry.mark_method_conditional(compiled.method_obj);
                                    self.register_detached_method_metadata(callable, compiled.method_obj)?;
                                }
                                return Ok(compiled.method_obj);
                            }
                        }
                    }
                }
            }
        }
        for specs in self.inherent_impl_specs_by_variant.values() {
            for spec in specs {
                for member_lowering in spec.members.iter() {
                    if &member_lowering.callable == callable {
                        if let Some(impl_def) = self.inherent_impl_defs.get(&spec.id).cloned() {
                            if let Some(member) = impl_def.members.get(member_lowering.source_member_index).and_then(|member| member.behavior()) {
                                let is_conditional = spec.is_conditional;
                                let compiled = self.compile_behavior_member(member, callable)?;
                                self.conditional_method_objects.insert(callable.clone(), compiled.method_obj);
                                if is_conditional {
                                    self.vm.typing_registry.mark_method_conditional(compiled.method_obj);
                                    self.register_detached_method_metadata(callable, compiled.method_obj)?;
                                }
                                return Ok(compiled.method_obj);
                            }
                        }
                    }
                }
            }
        }
        Err(CompilerError::ImplCallableMismatch(SourceRange::new(0, 0)))
    }

    /// Ensures every conditional inherent callable retained by one trait
    /// invocation has an executable method handle available to the VM. The
    /// semantic proof has already selected these targets; this only publishes
    /// the existing C2-compiled method object by canonical callable identity.
    pub(crate) fn prepare_trait_invocation_methods(&mut self, spec: &crate::modules::semantic_lowering::TraitInvocationSpec) -> Result<(), CompilerError> {
        self.prepare_trait_selection_method(&spec.selection.selection)?;
        for selection in spec.selection.requirement_targets.values() {
            self.prepare_trait_selection_method(selection)?;
        }
        for (_, selection, _) in spec.antecedent_slots.iter() {
            self.prepare_trait_selection_method(selection)?;
        }
        Ok(())
    }

    fn prepare_trait_selection_method(&mut self, selection: &telos_semantic::impls::RequirementSelectionTemplate) -> Result<(), CompilerError> {
        use telos_semantic::impls::RequirementSelectionTemplate;

        let callable = match selection {
            RequirementSelectionTemplate::ConditionalInherent { candidate, .. } => Some(candidate.callable.clone()),
            RequirementSelectionTemplate::InherentCallable {
                callable,
                conditional_impl: Some(_),
                ..
            } => Some(callable.clone()),
            RequirementSelectionTemplate::InherentCallable { .. }
            | RequirementSelectionTemplate::ConformanceCallable { .. }
            | RequirementSelectionTemplate::DataComponent { .. }
            | RequirementSelectionTemplate::TraitDefault { .. } => None,
        };
        let Some(callable) = callable else {
            return Ok(());
        };
        let method = self.get_or_compile_conditional_method(&callable)?;
        self.register_detached_method_metadata(&callable, method)?;
        Ok(())
    }

    /// Installs all semantically accepted inherent `impl` members for nominal `target`
    /// onto the target behavior class currently sitting on top of the stack.
    pub(crate) fn install_accepted_inherent_impl_members(&mut self, target: &DeclarationId) -> Result<(), CompilerError> {
        let Some(specs) = self.inherent_impl_specs.get(target).cloned() else {
            return Ok(());
        };

        for spec in specs {
            let Some(impl_def) = self.inherent_impl_defs.get(&spec.id).cloned() else {
                return Err(CompilerError::MissingImplLoweringSemantics(SourceRange::new(0, 0)));
            };

            for member_lowering in spec.members.iter() {
                if member_lowering.callable.owner != CallableOwnerId::Declaration(target.clone()) {
                    return Err(CompilerError::ImplCallableMismatch(impl_def.range));
                }
                // A conditional member already compiled on demand by an
                // earlier conditional call site keeps that one method object.
                if spec.is_conditional
                    && let Some(&existing) = self.conditional_method_objects.get(&member_lowering.callable)
                {
                    self.vm.typing_registry.mark_method_conditional(existing);
                    self.register_detached_method_metadata(&member_lowering.callable, existing)?;
                    continue;
                }

                let compiled = if let Some(member) = impl_def.members.get(member_lowering.source_member_index).and_then(|member| member.behavior()) {
                    self.compile_behavior_member(member, &member_lowering.callable)?
                } else if let (Some(target_field), Some(telos_ast::ast::ImplMember::Delegation(delegation))) = (
                    member_lowering.delegation_target_field.as_deref(),
                    impl_def.members.get(member_lowering.source_member_index),
                ) {
                    let setter = matches!(member_lowering.callable.selector.kind, SelectorKind::Setter);
                    self.compile_delegated_accessor(delegation, target_field, setter, Some(&member_lowering.callable))?
                } else {
                    return Err(CompilerError::ImplCallableMismatch(impl_def.range));
                };
                self.conditional_method_objects.insert(member_lowering.callable.clone(), compiled.method_obj);
                if spec.is_conditional {
                    self.vm.typing_registry.mark_method_conditional(compiled.method_obj);
                    self.register_detached_method_metadata(&member_lowering.callable, compiled.method_obj)?;
                }
                if !spec.is_conditional {
                    self.attach_attribute_chain_plan(compiled.method_obj, Some(&member_lowering.callable));
                    self.emit(Bytecode::Constant(compiled.method_obj_idx), compiled.range);
                    let route_spec = self
                        .lowering()
                        .and_then(|lowering| lowering.effective_route_arms.get(&(target.clone(), member_lowering.callable.clone())))
                        .cloned();
                    self.emit_route_arm_marker(route_spec.as_ref(), compiled.method_obj, compiled.method_obj_idx, compiled.range)?;
                    self.emit(Bytecode::Method(compiled.selector_const, compiled.is_class_side), compiled.range);
                    self.emit_member_attribute_attaches(&compiled.attributes, compiled.method_obj_idx, compiled.range)?;
                }
            }
        }

        Ok(())
    }

    /// Installs all semantically accepted exact-case inherent `impl` members for `variant`
    /// via `Bytecode::VariantMethod`.
    pub(crate) fn install_accepted_exact_case_impl_members(&mut self, variant: &VariantId) -> Result<(), CompilerError> {
        let Some(specs) = self.inherent_impl_specs_by_variant.get(variant).cloned() else {
            return Ok(());
        };

        for spec in specs {
            let Some(impl_def) = self.inherent_impl_defs.get(&spec.id).cloned() else {
                return Err(CompilerError::MissingImplLoweringSemantics(SourceRange::new(0, 0)));
            };

            for member_lowering in spec.members.iter() {
                if member_lowering.callable.owner != CallableOwnerId::Variant(variant.clone()) || member_lowering.callable.side != DispatchSide::Instance {
                    return Err(CompilerError::ImplCallableMismatch(impl_def.range));
                }

                let Some(member) = impl_def.members.get(member_lowering.source_member_index).and_then(|member| member.behavior()) else {
                    return Err(CompilerError::ImplCallableMismatch(impl_def.range));
                };

                let compiled = self.compile_behavior_member(member, &member_lowering.callable)?;
                if compiled.is_class_side {
                    return Err(CompilerError::ImplCallableMismatch(compiled.range));
                }

                let var_idx = self
                    .functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_variant_target(variant, compiled.range)?;

                self.conditional_method_objects.insert(member_lowering.callable.clone(), compiled.method_obj);
                if spec.is_conditional {
                    self.vm.typing_registry.mark_method_conditional(compiled.method_obj);
                    self.register_detached_method_metadata(&member_lowering.callable, compiled.method_obj)?;
                }
                if !spec.is_conditional {
                    self.emit(Bytecode::Constant(compiled.method_obj_idx), compiled.range);
                    self.emit(
                        Bytecode::VariantMethod {
                            variant: var_idx,
                            selector: compiled.selector_const,
                        },
                        compiled.range,
                    );
                    self.emit_member_attribute_attaches(&compiled.attributes, compiled.method_obj_idx, compiled.range)?;
                }
            }
        }

        Ok(())
    }
}
