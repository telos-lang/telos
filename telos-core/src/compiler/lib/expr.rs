use crate::bytecode::{Bytecode, FamilySpecKind, PackAccess, PackSendKind};
use crate::chunk::ExecutableConditionalInvocation;
use crate::compiler::inliner;
use crate::interner::Symbol;
use crate::method::{SignatureKind, encode_selector, make_signature};
use crate::modules::semantic_lowering::{AssociatedLoweringSpec, LoweringSiteKind, ResolvedInvocationSpec};
use crate::value::Value;
use telos_ast::ast::{
    BinaryOp, BlockExpr, BracketLiteralElement, Expr, InvocationAuthority, MapLiteralEntry, MapLiteralKey, NormalizedSelectorSpec, PackItem, PackLabel,
    ProductLabel, RecordLiteralEntry, SelectorSpecSyntax, SetLiteralEntry, Statement, SymbolLiteralKind, TupleLiteralEntry, UnaryOp,
};
use telos_common::range::SourceRange;

use super::error::{CompilerError, checked_product_slot};
use super::scope::BareNameResolution;
use super::{Compiler, UnitKind, checked_product_count, checked_send_arity};

enum PackReceiver {
    Expression(Expr),
    CanonicalModule(telos_modules::ModuleId),
}

#[derive(Clone, Copy)]
enum PositionalExpansionTarget {
    ArgumentPack { builder_slot: u16 },
    ListLiteral { list_slot: u16 },
    ArrayLiteral { array_slot: u16 },
}

impl<'vm> Compiler<'vm> {
    pub(super) fn resolved_invocation_spec(
        &self,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
    ) -> Option<ResolvedInvocationSpec> {
        self.lowering().and_then(|l| {
            l.resolved_invocations
                .iter()
                .find(|(site, _)| site.range == range && site.interpolation_site == interpolation_site && site.kind == LoweringSiteKind::ResolvedInvoke)
                .map(|(_, spec)| spec.clone())
        })
    }

    pub(super) fn emit_resolved_invocation(&mut self, spec: ResolvedInvocationSpec, range: SourceRange) -> Result<(), CompilerError> {
        let target = spec.target;
        let target_idx = self
            .functions
            .last_mut()
            .unwrap()
            .chunk
            .executable_semantics
            .add_associated_target(target.clone(), range)?;
        let recipe_idx = if let Some(recipe) = spec.call_environment_recipe {
            Some(
                self.functions
                    .last_mut()
                    .unwrap()
                    .chunk
                    .executable_semantics
                    .add_call_environment_recipe(recipe, range)?,
            )
        } else {
            None
        };
        let ip = self.functions.last().unwrap().chunk.code.len();
        self.emit(
            Bytecode::InvokeResolvedAssociated {
                target: target_idx,
                arity: spec.arity,
            },
            range,
        );
        self.attach_case_checked_call_at(Some(ip), range)?;
        if let Some(recipe_idx) = recipe_idx {
            self.functions.last_mut().unwrap().chunk.register_resolved_call_environment_at(ip, recipe_idx);
        }
        Ok(())
    }

    /// A local module rest declaration owns the minimum selector, not the
    /// physical invocation window. Use the ordinary rest send path with the
    /// actual scalar selector and the already checked call environment.
    fn local_module_rest_base(&self, spec: &ResolvedInvocationSpec) -> Option<String> {
        use crate::modules::semantic_lowering::{ExecutableInvocationTarget, ExecutableRestMode};
        let ExecutableInvocationTarget::Behavioral { callable, rest_mode, .. } = &spec.target else {
            return None;
        };
        if *rest_mode == ExecutableRestMode::None
            || !telos_semantic::artifact::projection::is_module_behavior_callable(callable)
            || callable.module() != &self.vm.heap.module(self.module).id
        {
            return None;
        }
        match &callable.selector.base {
            telos_common::selector::SelectorBase::Named(base) => Some(base.to_string()),
            _ => None,
        }
    }

    /// The checker selects the source callable, including the canonical
    /// provider behind any import alias. Expanded calls do not use the
    /// detached scalar invocation ABI.
    fn is_resolved_module_rest(spec: &ResolvedInvocationSpec) -> bool {
        use crate::modules::semantic_lowering::{ExecutableInvocationTarget, ExecutableRestMode};
        matches!(&spec.target, ExecutableInvocationTarget::Behavioral { callable, rest_mode, .. }
            if *rest_mode != ExecutableRestMode::None && callable.is_module_function())
    }

    fn is_text_writer_write_call(&self, range: SourceRange) -> bool {
        use crate::modules::semantic_lowering::ExecutableInvocationTarget;
        let Some(lowering) = self.lowering() else {
            return false;
        };
        let is_text_writer_owner = |owner: &telos_semantic::identity::DeclarationId| matches!(owner.name.as_ref(), "TextWriter" | "StringBuilder");
        lowering.resolved_invocations.iter().any(|(site, spec)| {
            site.range == range
                && matches!(
                    &spec.target,
                    ExecutableInvocationTarget::Behavioral { lookup_owner, callable, .. }
                        if callable.selector.to_string() == "write(_)" && is_text_writer_owner(lookup_owner)
                )
        }) || lowering.trait_invocations.iter().any(|(site, spec)| {
            site.range == range
                && spec.selection.callable.as_ref().is_some_and(|callable| {
                    callable.selector.to_string() == "write(_)"
                        && matches!(
                            &callable.owner,
                            telos_semantic::identity::CallableOwnerId::Declaration(decl) if is_text_writer_owner(decl)
                        )
                })
        }) || lowering
            .existential_requirement_invocations
            .iter()
            .any(|(site, spec)| site.range == range && spec.requirement.selector.to_string() == "write(_)" && is_text_writer_owner(&spec.requirement.owner))
    }

    fn try_compile_console_intrinsic(&mut self, spec: &ResolvedInvocationSpec, args: &[PackItem], range: SourceRange) -> Result<bool, CompilerError> {
        use crate::modules::semantic_lowering::ExecutableInvocationTarget;
        use crate::vm::console_intrinsic::{
            ArgFormatDispatch, DebugSiteMetadata, ExecutableColorMode, ExecutableIntrinsicSpec, ExecutablePrettyConfig, IoStreamTarget,
        };
        use telos_semantic::console_intrinsic::{ConsoleIntrinsicId, ConsoleIntrinsicRegistry};

        let ExecutableInvocationTarget::Behavioral { callable, .. } = &spec.target else {
            return Ok(false);
        };
        let Some(intrinsic_id) = ConsoleIntrinsicRegistry::shared_canonical_universe().get(callable) else {
            return Ok(false);
        };

        // If any argument uses `*spread`/`**record`, lower through pack builder + InvokeIntrinsicPack.
        let has_expand = args.iter().any(|a| matches!(a, PackItem::Expand { .. }));
        let has_dynamic_label = args.iter().any(|a| {
            matches!(
                a,
                PackItem::Labeled {
                    label: PackLabel::Computed { .. },
                    ..
                }
            )
        });

        let mut positionals: Vec<&Expr> = Vec::new();
        let mut separator: Option<Box<str>> = None;
        let mut terminator: Option<Box<str>> = None;
        let mut force_flush: Option<bool> = None;
        let mut label_expr: Option<&Expr> = None;
        let mut pretty_config = ExecutablePrettyConfig::default();
        let mut needs_pack = has_expand || has_dynamic_label;

        for item in args {
            match item {
                PackItem::Positional { expr, .. } => positionals.push(expr),
                PackItem::Labeled {
                    label: PackLabel::Static { text, .. },
                    value,
                    ..
                } => match (intrinsic_id, text.as_str()) {
                    (ConsoleIntrinsicId::DbgLabeled, "label") => label_expr = Some(value),
                    (_, "separator") => {
                        if let Expr::String { value: s, .. } = value {
                            separator = Some(s.clone().into_boxed_str());
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "terminator") => {
                        if let Expr::String { value: s, .. } = value {
                            terminator = Some(s.clone().into_boxed_str());
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "flush") => {
                        if let Expr::Boolean { value: b, .. } = value {
                            force_flush = Some(*b);
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "indent") => {
                        if let Expr::Int { digits, .. } = value
                            && let Ok(n) = digits.parse::<u32>()
                        {
                            pretty_config.indent = n;
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "width") => {
                        if let Expr::Int { digits, .. } = value
                            && let Ok(n) = digits.parse::<u32>()
                        {
                            pretty_config.width = Some(n);
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "depth") => {
                        if let Expr::Int { digits, .. } = value
                            && let Ok(n) = digits.parse::<u32>()
                        {
                            pretty_config.depth = Some(n);
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "compact") => {
                        if let Expr::Boolean { value: b, .. } = value {
                            pretty_config.compact = *b;
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "expand") => {
                        if let Expr::Boolean { value: b, .. } = value {
                            pretty_config.expand = *b;
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "sortKeys") => {
                        if let Expr::Boolean { value: b, .. } = value {
                            pretty_config.sort_keys = *b;
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "maxItems") => {
                        if let Expr::Int { digits, .. } = value
                            && let Ok(n) = digits.parse::<u32>()
                        {
                            pretty_config.max_items = Some(n);
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "maxStringLength") => {
                        if let Expr::Int { digits, .. } = value
                            && let Ok(n) = digits.parse::<u32>()
                        {
                            pretty_config.max_string_length = Some(n);
                        } else {
                            needs_pack = true;
                        }
                    }
                    (_, "color") => {
                        // Conservative: route dynamic/enum color expressions through pack or default Auto.
                        pretty_config.color = ExecutableColorMode::Auto;
                        needs_pack = true;
                    }
                    _ => needs_pack = true,
                },
                PackItem::Labeled { .. } | PackItem::Expand { .. } => {
                    needs_pack = true;
                }
            }
        }

        // Zero-allocation sink fusion for `print("...\(x)")` and `eprint("...\(x)")`.
        let fused_interp = if !needs_pack
            && positionals.len() == 1
            && label_expr.is_none()
            && matches!(
                intrinsic_id,
                ConsoleIntrinsicId::PrintOne | ConsoleIntrinsicId::PrintOptions | ConsoleIntrinsicId::EprintOne | ConsoleIntrinsicId::EprintOptions
            ) {
            extract_interpolation_template(positionals[0])
        } else {
            None
        };

        let (intrinsic_spec, eval_exprs): (ExecutableIntrinsicSpec, Vec<&Expr>) = if let Some(template) = fused_interp {
            let stream = if matches!(intrinsic_id, ConsoleIntrinsicId::EprintOne | ConsoleIntrinsicId::EprintOptions) {
                IoStreamTarget::Stderr
            } else {
                IoStreamTarget::Stdout
            };
            let is_stderr = matches!(stream, IoStreamTarget::Stderr);
            let holes = template
                .is_debug
                .into_iter()
                .zip(template.format_specs)
                .map(|(is_dbg, spec)| {
                    let plan = if is_dbg {
                        ArgFormatDispatch::DynamicDebugFallback
                    } else {
                        ArgFormatDispatch::DynamicDisplayFallback
                    };
                    (plan, spec)
                })
                .collect();
            (
                ExecutableIntrinsicSpec::PrintFused {
                    stream,
                    literals: template.literals.into_boxed_slice(),
                    holes,
                    terminator: terminator.unwrap_or_else(|| "\n".into()),
                    force_flush: force_flush.unwrap_or(is_stderr),
                    discard_result: false,
                },
                template.holes,
            )
        } else {
            let spec = match intrinsic_id {
                ConsoleIntrinsicId::PrintOne | ConsoleIntrinsicId::PrintOptions => ExecutableIntrinsicSpec::Print {
                    stream: IoStreamTarget::Stdout,
                    separator,
                    terminator,
                    force_flush,
                    discard_result: false,
                    arg_plans: positionals.iter().map(|_| ArgFormatDispatch::DynamicDisplayFallback).collect(),
                },
                ConsoleIntrinsicId::EprintOne | ConsoleIntrinsicId::EprintOptions => ExecutableIntrinsicSpec::Print {
                    stream: IoStreamTarget::Stderr,
                    separator,
                    terminator,
                    force_flush: force_flush.or(Some(true)),
                    discard_result: false,
                    arg_plans: positionals.iter().map(|_| ArgFormatDispatch::DynamicDisplayFallback).collect(),
                },
                ConsoleIntrinsicId::FormatOptions => ExecutableIntrinsicSpec::Print {
                    stream: IoStreamTarget::ReturnString,
                    separator,
                    terminator: terminator.or_else(|| Some("".into())),
                    force_flush: Some(false),
                    discard_result: false,
                    arg_plans: positionals.iter().map(|_| ArgFormatDispatch::DynamicDisplayFallback).collect(),
                },
                ConsoleIntrinsicId::DbgOne | ConsoleIntrinsicId::DbgLabeled | ConsoleIntrinsicId::DbgMany => {
                    let source = self.source_text();
                    let (line, col) = crate::diagnostics::line_col(&source, range.start);
                    let expr_sources = positionals
                        .iter()
                        .map(|expr| {
                            let r = expr.range();
                            if r.start <= r.end && r.end <= source.len() && source.is_char_boundary(r.start) && source.is_char_boundary(r.end) {
                                source[r.start..r.end].trim().to_string().into_boxed_str()
                            } else {
                                "<expr>".into()
                            }
                        })
                        .collect();
                    let site = DebugSiteMetadata {
                        file: self.vm.heap.module(self.module).id.to_string().into_boxed_str(),
                        line: line as u32,
                        column: col as u32,
                        expr_sources,
                    };
                    ExecutableIntrinsicSpec::Dbg {
                        site,
                        has_label: intrinsic_id == ConsoleIntrinsicId::DbgLabeled || label_expr.is_some(),
                        arg_plans: positionals.iter().map(|_| ArgFormatDispatch::DynamicDebugFallback).collect(),
                    }
                }
                ConsoleIntrinsicId::PprintOptions | ConsoleIntrinsicId::PprintConfig | ConsoleIntrinsicId::PprintConfigToWriter => {
                    ExecutableIntrinsicSpec::Pretty {
                        stream: IoStreamTarget::Stdout,
                        base_config: pretty_config,
                        arg_plan: ArgFormatDispatch::DynamicDebugFallback,
                        discard_result: false,
                    }
                }
                ConsoleIntrinsicId::EpprintOptions | ConsoleIntrinsicId::EpprintConfig => ExecutableIntrinsicSpec::Pretty {
                    stream: IoStreamTarget::Stderr,
                    base_config: pretty_config,
                    arg_plan: ArgFormatDispatch::DynamicDebugFallback,
                    discard_result: false,
                },
                ConsoleIntrinsicId::PformatOptions | ConsoleIntrinsicId::PformatConfig => {
                    pretty_config.color = ExecutableColorMode::Never;
                    ExecutableIntrinsicSpec::Pretty {
                        stream: IoStreamTarget::ReturnString,
                        base_config: pretty_config,
                        arg_plan: ArgFormatDispatch::DynamicDebugFallback,
                        discard_result: false,
                    }
                }
            };
            (spec, positionals)
        };

        let spec_index = self
            .functions
            .last_mut()
            .expect("active compiler function")
            .chunk
            .executable_semantics
            .add_console_intrinsic(intrinsic_spec, range)?;

        if needs_pack {
            let builder_slot = self.reserve_pack_scratch("$console_pack_builder", range)?;
            self.emit(Bytecode::NewArgumentPack, range);
            self.emit(Bytecode::SetLocal(builder_slot), range);
            self.emit(Bytecode::Pop, range);
            self.compile_pack_items_with_mode(builder_slot, args.to_vec(), false)?;
            self.emit(Bytecode::GetLocal(builder_slot), range);
            self.emit(Bytecode::InvokeIntrinsicPack { spec: spec_index }, range);
            self.release_pack_scratch_from(builder_slot, 1, range);
            return Ok(true);
        }

        let mut arity = 0usize;
        for expr in eval_exprs {
            self.compile_expr_want_inner(expr.clone(), true)?;
            arity += 1;
        }
        if let Some(label) = label_expr {
            self.compile_expr_want_inner(label.clone(), true)?;
            arity += 1;
        }
        let arity_u8 = u8::try_from(arity).map_err(|_| CompilerError::Message("console intrinsic arity exceeds 255".into()))?;
        self.emit(
            Bytecode::InvokeIntrinsic {
                spec: spec_index,
                arity: arity_u8,
            },
            range,
        );
        Ok(true)
    }

    fn compile_resolved_module_pack_send(&mut self, spec: ResolvedInvocationSpec, args: Vec<PackItem>, range: SourceRange) -> Result<(), CompilerError> {
        use crate::modules::semantic_lowering::ExecutableInvocationTarget;
        let ExecutableInvocationTarget::Behavioral { callable, .. } = spec.target else {
            return Err(CompilerError::Message("checked module pack call lacks a behavioral target".into()));
        };
        if !callable.is_module_function() {
            return Err(CompilerError::Message("checked module pack call is not a module function".into()));
        }
        let telos_common::selector::SelectorBase::Named(base) = &callable.selector.base else {
            return Err(CompilerError::Message("checked module pack call lacks a named selector".into()));
        };
        self.compile_dynamic_method_send_with_environment(
            PackReceiver::CanonicalModule(callable.module().clone()),
            base.to_string(),
            args,
            PackSendKind::Method,
            PackAccess::Ordinary,
            range,
            spec.call_environment_recipe,
        )
    }

    /// Consume a finalized module read. Kernel embedding tests can instead
    /// seed an existing materialized module read; neither path invents slots.
    fn emit_checked_pack_module_receiver(&mut self, provider: &telos_modules::ModuleId, range: SourceRange) -> Result<(), CompilerError> {
        if provider == &self.vm.heap.module(self.module).id {
            return self.compile_expr_want_inner(Expr::CurrentModule { range }, true);
        }
        let target = telos_modules::LinkedReadSpec::Module(provider.clone());
        let index = if let Some(binding) = self.finalized_linked_read(&target) {
            Some(binding.0 as usize)
        } else if self.linked_bindings.as_ref().is_some_and(crate::modules::CompileBindings::is_finalized) {
            None
        } else {
            self.vm.module_registry.get(provider).and_then(|record| {
                self.vm
                    .heap
                    .module(self.module)
                    .linked_reads
                    .iter()
                    .position(|read| matches!(read, crate::modules::RuntimeLinkedRead::Module(object) if *object == record.object))
            })
        };
        let slot = index
            .and_then(|index| u16::try_from(index).ok())
            .ok_or_else(|| CompilerError::Message(format!("checked pack call has no canonical module read for {provider}")))?;
        self.emit(Bytecode::GetLinked(slot), range);
        Ok(())
    }

    fn compile_local_module_scalar_rest_send(&mut self, base: &str, args: Vec<PackItem>, range: SourceRange) -> Result<(), CompilerError> {
        let arity = checked_send_arity("module rest send", args.len(), range)?;
        let labels = self.pack_labels(&args)?;
        let selector = encode_selector(base, &labels, SignatureKind::Method(arity));
        let symbol = self.vm.interner.intern(&selector);
        self.compile_expr_want_inner(Expr::CurrentModule { range }, true)?;
        for arg in args {
            self.compile_pack_item(arg)?;
        }
        let selector_idx = self.add_constant(Value::symbol(symbol), range)?;
        self.emit_invoke(arity, selector_idx, range, InvocationAuthority::Ordinary)
    }

    /// Attach the checked constructor's evidence to this direct construction
    /// site, not to an executable behavioral send or a shared sum descriptor.
    pub(super) fn attach_variant_constructor_evidence(&mut self, ip: usize, range: SourceRange) -> Result<(), CompilerError> {
        let site = crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range);
        let recipe = self
            .lowering()
            .and_then(|lowering| lowering.call_environment_recipes.get(&site))
            .filter(|recipe| {
                matches!(recipe.callable.owner, telos_type_meta::identity::StableCallableOwnerRef::Variant(_))
                    && recipe.callable.side == telos_type_meta::identity::StableDispatchSide::Class
                    && (!recipe.conformance_slots.is_empty()
                        || recipe.bindings.iter().any(|(parameter, _)| {
                            matches!(
                                &parameter.owner,
                                telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(owner)
                                    if owner == &recipe.callable
                            )
                        }))
            })
            .cloned();
        if let Some(recipe) = recipe {
            let chunk = &mut self.functions.last_mut().expect("active compiler function").chunk;
            let index = chunk.executable_semantics.add_call_environment_recipe(recipe, range)?;
            chunk.register_resolved_call_environment_at(ip, index);
        }
        Ok(())
    }

    pub(super) fn needs_dynamic_pack(items: &[PackItem]) -> bool {
        items.iter().any(|item| {
            matches!(
                item,
                PackItem::Expand { .. }
                    | PackItem::Labeled {
                        label: PackLabel::Computed { .. },
                        ..
                    }
            )
        })
    }

    pub(super) fn reserve_pack_scratch(&mut self, base: &str, range: SourceRange) -> Result<u16, CompilerError> {
        let name = self.fresh_scratch_symbol(base);
        self.add_local(name, true)?;
        let slot = (self.functions.last().unwrap().num_locals - 1) as u16;
        self.emit(Bytecode::ReserveScratchLocal(slot), range);
        Ok(slot)
    }

    fn map_primary_header_call_slots(
        &self,
        factory: &telos_semantic::identity::CallableId,
        args: Vec<PackItem>,
    ) -> Option<(String, Vec<Option<(usize, Expr)>>)> {
        let lowering = self.lowering()?;
        let sig = lowering.callable_signatures.get(factory)?;
        let param_labels: Vec<Option<&str>> = sig.parameters.iter().map(|p| p.external_label.as_deref()).collect();
        let pos_indices: Vec<usize> = param_labels.iter().enumerate().filter(|(_, l)| l.is_none()).map(|(i, _)| i).collect();
        let mut slots: Vec<Option<(usize, Expr)>> = vec![None; param_labels.len()];
        let mut next_pos = 0usize;
        let mut source_order = 0usize;
        for item in args {
            match item {
                PackItem::Positional { expr, .. } => {
                    let is_default = matches!(&expr, Expr::Var { value, .. } if value == "_");
                    if !is_default && let Some(&slot_idx) = pos_indices.get(next_pos) {
                        slots[slot_idx] = Some((source_order, expr));
                        source_order += 1;
                    }
                    next_pos += 1;
                }
                PackItem::Labeled { label, value, .. } => {
                    let is_default = matches!(&value, Expr::Var { value: v, .. } if v == "_");
                    if !is_default
                        && let PackLabel::Static { text, .. } = label
                        && let Some(slot_idx) = param_labels.iter().position(|l| *l == Some(text.as_str()))
                    {
                        slots[slot_idx] = Some((source_order, value));
                        source_order += 1;
                    }
                }
                PackItem::Expand { .. } => return None,
            }
        }
        Some((factory.selector.encode(), slots))
    }

    fn slots_in_source_order(slots: &[Option<(usize, Expr)>]) -> bool {
        let mut last = None;
        for (order, _) in slots.iter().flatten() {
            if last.is_some_and(|prev| *order < prev) {
                return false;
            }
            last = Some(*order);
        }
        true
    }

    fn emit_canonical_call_with_receiver(
        &mut self,
        emit_receiver: impl FnOnce(&mut Self) -> Result<(), CompilerError>,
        slots: Vec<Option<(usize, Expr)>>,
        selector: &str,
        range: SourceRange,
        emit_call: impl FnOnce(&mut Self, u8, u16) -> Result<(), CompilerError>,
    ) -> Result<(), CompilerError> {
        let arity = checked_send_arity("primary constructor call", slots.len(), range)?;
        let selector_sym = self.vm.interner.intern(selector);
        let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;

        if Self::slots_in_source_order(&slots) {
            emit_receiver(self)?;
            for entry in slots {
                if let Some((_, expr)) = entry {
                    self.compile_expr(expr)?;
                } else {
                    self.emit(Bytecode::Nil, range);
                }
            }
            emit_call(self, arity, selector_idx)
        } else {
            let recv_slot = self.reserve_pack_scratch("$prim_recv", range)?;
            emit_receiver(self)?;
            self.emit(Bytecode::SetLocal(recv_slot), range);
            self.emit(Bytecode::Pop, range);

            let total_slots = slots.len();
            let mut supplied: Vec<(usize, usize, Expr)> = slots
                .into_iter()
                .enumerate()
                .filter_map(|(slot_idx, entry)| entry.map(|(order, expr)| (order, slot_idx, expr)))
                .collect();
            supplied.sort_by_key(|(order, _, _)| *order);

            let supplied_count = supplied.len();
            let mut slot_to_local: Vec<Option<u16>> = vec![None; total_slots];
            for (_, slot_idx, expr) in supplied {
                let arg_slot = self.reserve_pack_scratch("$prim_arg", range)?;
                self.compile_expr(expr)?;
                self.emit(Bytecode::SetLocal(arg_slot), range);
                self.emit(Bytecode::Pop, range);
                slot_to_local[slot_idx] = Some(arg_slot);
            }

            self.emit(Bytecode::GetLocal(recv_slot), range);
            for local_opt in slot_to_local {
                if let Some(arg_slot) = local_opt {
                    self.emit(Bytecode::GetLocal(arg_slot), range);
                } else {
                    self.emit(Bytecode::Nil, range);
                }
            }
            emit_call(self, arity, selector_idx)?;
            self.release_pack_scratch_from(recv_slot, 1 + supplied_count, range);
            Ok(())
        }
    }

    fn compile_primary_header_unqualified_call(
        &mut self,
        factory: &telos_semantic::identity::CallableId,
        name: &str,
        name_range: SourceRange,
        resolution: BareNameResolution,
        args: Vec<PackItem>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let Some((selector, slots)) = self.map_primary_header_call_slots(factory, args) else {
            return Err(CompilerError::Message(format!(
                "primary constructor call `{}` missing canonical signature in lowering",
                factory.selector.encode()
            )));
        };
        self.emit_canonical_call_with_receiver(
            |compiler| compiler.emit_unqualified_callee(name, name_range, resolution, range),
            slots,
            &selector,
            range,
            |compiler, arity, selector_idx| {
                if !compiler.emit_proven_invoke_if_present(arity, selector_idx, range)? {
                    compiler.emit_invoke(arity, selector_idx, range, InvocationAuthority::Ordinary)?;
                }
                Ok(())
            },
        )
    }

    fn compile_primary_header_method_call(
        &mut self,
        factory: &telos_semantic::identity::CallableId,
        object: Expr,
        args: Vec<PackItem>,
        range: SourceRange,
        authority: InvocationAuthority,
    ) -> Result<(), CompilerError> {
        let Some((selector, slots)) = self.map_primary_header_call_slots(factory, args) else {
            return Err(CompilerError::Message(format!(
                "primary constructor call `{}` missing canonical signature in lowering",
                factory.selector.encode()
            )));
        };
        let is_class_side = self.is_class_side_invocation(range, None);
        self.emit_canonical_call_with_receiver(
            |compiler| compiler.compile_invocation_receiver(object, is_class_side),
            slots,
            &selector,
            range,
            |compiler, arity, selector_idx| compiler.emit_invoke(arity, selector_idx, range, authority),
        )
    }

    fn compile_primary_header_super_delegation(&mut self, plan: super::SuperDelegationPlan, range: SourceRange) -> Result<(), CompilerError> {
        self.current_class.ok_or(CompilerError::SuperOutsideMethod)?;
        self.emit_canonical_call_with_receiver(
            |compiler| {
                compiler.emit_self(range);
                Ok(())
            },
            plan.slots,
            &plan.parent_init_selector,
            range,
            |compiler, arity, selector_idx| {
                compiler.emit(Bytecode::SuperSend(arity, selector_idx), range);
                compiler.attach_send_site_at_range(range)?;
                let site = crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range);
                let recipe = compiler
                    .lowering()
                    .filter(|lowering| lowering.constructor_super_initializers.contains_key(&range))
                    .and_then(|lowering| lowering.call_environment_recipes.get(&site))
                    .cloned();
                if let Some(recipe) = recipe {
                    let chunk = &mut compiler.functions.last_mut().expect("active compiler function").chunk;
                    let index = chunk.executable_semantics.add_call_environment_recipe(recipe, range)?;
                    chunk.register_resolved_call_environment_at(chunk.code.len() - 1, index);
                }
                Ok(())
            },
        )
    }

    pub(crate) fn emit_release_scratch_range(&mut self, first_slot: u16, count: usize, range: SourceRange) {
        for slot in (first_slot as usize..first_slot as usize + count).rev() {
            self.emit(Bytecode::ReleaseScratchLocal(slot as u16), range);
        }
    }

    pub(super) fn release_pack_scratch_from(&mut self, first_slot: u16, count: usize, range: SourceRange) {
        let function = self.functions.last().unwrap();
        debug_assert_eq!(function.locals.len(), function.num_locals);
        debug_assert_eq!(first_slot as usize + count, function.num_locals);
        for slot in (first_slot as usize..first_slot as usize + count).rev() {
            self.emit(Bytecode::ReleaseScratchLocal(slot as u16), range);
        }
        let function = self.functions.last_mut().unwrap();
        function.locals.truncate(function.locals.len() - count);
        function.num_locals -= count;
        debug_assert_eq!(function.locals.len(), function.num_locals);
    }

    fn emit_reified_type_form(&mut self, recipe: crate::typing::RuntimeTypeRecipe, range: SourceRange) -> Result<(), CompilerError> {
        let index = self
            .functions
            .last_mut()
            .expect("active compiler function")
            .chunk
            .executable_semantics
            .add_exact_value_type(recipe, range)?;
        self.emit(Bytecode::ReifyTypeForm(index), range);
        Ok(())
    }

    fn emit_retain_runtime_type(&mut self, recipe: crate::typing::RuntimeTypeRecipe, range: SourceRange) -> Result<(), CompilerError> {
        let index = self
            .functions
            .last_mut()
            .expect("active compiler function")
            .chunk
            .executable_semantics
            .add_exact_value_type(recipe, range)?;
        self.emit(Bytecode::RetainRuntimeType(index), range);
        Ok(())
    }

    fn emit_positional_target_before_value(&mut self, target: PositionalExpansionTarget, range: SourceRange) {
        match target {
            PositionalExpansionTarget::ListLiteral { list_slot } => {
                self.emit(Bytecode::GetLocal(list_slot), range);
            }
            PositionalExpansionTarget::ArrayLiteral { array_slot } => {
                self.emit(Bytecode::GetLocal(array_slot), range);
            }
            _ => {}
        }
    }

    fn emit_positional_target_append(&mut self, target: PositionalExpansionTarget, range: SourceRange) {
        match target {
            PositionalExpansionTarget::ArgumentPack { builder_slot } => {
                self.emit(Bytecode::GetLocal(builder_slot), range);
                self.emit(Bytecode::PackPushPositional, range);
            }
            PositionalExpansionTarget::ListLiteral { .. } => {
                self.emit(Bytecode::ListLiteralAppend, range);
                self.emit(Bytecode::Pop, range);
            }
            PositionalExpansionTarget::ArrayLiteral { .. } => {
                self.emit(Bytecode::ArrayLiteralAppend, range);
                self.emit(Bytecode::Pop, range);
            }
        }
    }

    fn emit_positional_target_for_probe(&mut self, target: PositionalExpansionTarget, range: SourceRange) {
        match target {
            PositionalExpansionTarget::ArgumentPack { builder_slot } => self.emit(Bytecode::GetLocal(builder_slot), range),
            PositionalExpansionTarget::ListLiteral { list_slot } => self.emit(Bytecode::GetLocal(list_slot), range),
            PositionalExpansionTarget::ArrayLiteral { array_slot } => self.emit(Bytecode::GetLocal(array_slot), range),
        }
    }

    /// Adds one positional spread through the shared Tuple/Unit probe, then
    /// the canonical stateful Iterator protocol. Hidden locals root source, iterator,
    /// and payload across arbitrary sends (including fiber suspension); only append
    /// destination differs between packs and List literals.
    fn compile_positional_expansion(&mut self, target: PositionalExpansionTarget, expr: Expr, range: SourceRange) -> Result<(), CompilerError> {
        self.check_bounded_expansion(&expr, range)?;
        let source_slot = self.reserve_pack_scratch("$pack_source", range)?;
        self.compile_expr(expr)?;
        self.emit(Bytecode::SetLocal(source_slot), range);
        self.emit(Bytecode::Pop, range);

        if self
            .lowering()
            .is_some_and(|lowering| lowering.known_invalid_positional_expansions.contains_key(&range))
        {
            self.emit(Bytecode::GetLocal(source_slot), range);
            self.emit(Bytecode::RaiseNonIterableStarOperand, range);
            self.release_pack_scratch_from(source_slot, 1, range);
            return Ok(());
        }

        let iterator_slot = self.reserve_pack_scratch("$pack_iterator", range)?;
        let item_slot = self.reserve_pack_scratch("$pack_item", range)?;

        self.emit(Bytecode::GetLocal(source_slot), range);
        self.emit_positional_target_for_probe(target, range);
        self.emit(
            match target {
                PositionalExpansionTarget::ArgumentPack { .. } => Bytecode::PackTryExpandTuplePositionals,
                PositionalExpansionTarget::ListLiteral { .. } => Bytecode::ListTryExpandTuplePositionals,
                PositionalExpansionTarget::ArrayLiteral { .. } => Bytecode::ArrayTryExpandTuplePositionals,
            },
            range,
        );
        let generic = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
        let done = self.emit_forward_jump(Bytecode::Jump, range);

        self.patch_forward_jump(generic);
        let spec = self.lowering().and_then(|l| l.positional_expansions.get(&range)).cloned();

        self.emit(Bytecode::GetLocal(source_slot), range);
        if let Some(spec) = &spec {
            self.emit_for_iteration_requirement(&spec.iterator, range)?;
        } else {
            // Context-free compilation has no selected Iterate witness. Probe
            // the dynamic getter here so a miss retains the spread error.
            let iterator = self.vm.interner.intern("iter");
            let selector = self.add_constant(Value::symbol(iterator), range)?;
            self.emit(
                Bytecode::TryInvokeExact {
                    arity: 0,
                    selector,
                    missing_offset: 0,
                },
                range,
            );
            let missing = self.chunk_len() - 1;
            let found = self.emit_forward_jump(Bytecode::Jump, range);
            self.patch_forward_jump(missing);
            self.emit(Bytecode::GetLocal(source_slot), range);
            self.emit(Bytecode::RaiseNonIterableStarOperand, range);
            self.patch_forward_jump(found);
        }
        self.emit(Bytecode::SetLocal(iterator_slot), range);
        self.emit(Bytecode::Pop, range);

        let loop_start = self.chunk_len();
        self.emit(Bytecode::GetLocal(iterator_slot), range);
        if let Some(spec) = &spec {
            self.emit_for_iteration_requirement(&spec.next, range)?;
        } else {
            self.emit_getter_send("next", range)?;
        }
        self.emit(Bytecode::Dup, range);
        let exit = self.emit_forward_jump(Bytecode::JumpIfNone, range);
        self.emit(Bytecode::GetVariantPayload(0), range);
        self.emit(Bytecode::SetLocal(item_slot), range);
        self.emit(Bytecode::Pop, range);

        self.emit_positional_target_before_value(target, range);
        self.emit(Bytecode::GetLocal(item_slot), range);
        self.emit_positional_target_append(target, range);

        self.emit_backward_loop(loop_start, range);
        self.patch_forward_jump(exit);
        self.emit(Bytecode::Pop, range);
        self.patch_forward_jump(done);

        self.release_pack_scratch_from(source_slot, 3, range);
        Ok(())
    }

    pub(super) fn compile_dynamic_pack_items(&mut self, builder_slot: u16, items: Vec<PackItem>) -> Result<(), CompilerError> {
        self.compile_pack_items_with_mode(builder_slot, items, false)
    }

    /// Checked kinded lane inference already establishes a structural expansion
    /// operand, not an arbitrary Iterator. The false probe edge must terminate
    /// instead of adding an unauthenticated sequence of scalar contributions.
    fn compile_checked_positional_pack_expansion(&mut self, builder_slot: u16, expr: Expr, range: SourceRange) -> Result<(), CompilerError> {
        self.check_bounded_expansion(&expr, range)?;
        let source = self.reserve_pack_scratch("$pack_source", range)?;
        self.compile_expr(expr)?;
        self.emit(Bytecode::SetLocal(source), range);
        self.emit(Bytecode::Pop, range);
        self.emit(Bytecode::GetLocal(source), range);
        self.emit(Bytecode::GetLocal(builder_slot), range);
        self.emit(Bytecode::PackTryExpandTuplePositionals, range);
        let failed = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
        let done = self.emit_forward_jump(Bytecode::Jump, range);
        self.patch_forward_jump(failed);
        self.emit(Bytecode::GetLocal(source), range);
        self.emit(Bytecode::RaiseNonIterableStarOperand, range);
        self.patch_forward_jump(done);
        self.release_pack_scratch_from(source, 1, range);
        Ok(())
    }

    fn compile_pack_items_with_mode(&mut self, builder_slot: u16, items: Vec<PackItem>, checked: bool) -> Result<(), CompilerError> {
        for item in items {
            let range = match &item {
                PackItem::Positional { range, .. } | PackItem::Labeled { range, .. } | PackItem::Expand { range, .. } => *range,
            };
            match item {
                PackItem::Positional { expr, .. } => {
                    self.compile_expr(expr)?;
                    self.emit(Bytecode::GetLocal(builder_slot), range);
                    self.emit(Bytecode::PackPushPositional, range);
                }
                PackItem::Labeled {
                    label: PackLabel::Static { text, .. },
                    value,
                    ..
                } => {
                    let label = self.vm.interner.intern(&text);
                    let index = self.add_constant(Value::symbol(label), range)?;
                    self.emit(Bytecode::GetLocal(builder_slot), range);
                    self.emit(Bytecode::PackReserveStaticLabel(index), range);
                    self.compile_expr(value)?;
                    self.emit(Bytecode::GetLocal(builder_slot), range);
                    self.emit(Bytecode::PackFillReservedLabel, range);
                }
                PackItem::Labeled {
                    label: PackLabel::Computed { expr, .. },
                    value,
                    ..
                } => {
                    self.compile_expr(*expr)?;
                    self.emit(Bytecode::GetLocal(builder_slot), range);
                    self.emit(Bytecode::PackReserveComputedLabel, range);
                    self.compile_expr(value)?;
                    self.emit(Bytecode::GetLocal(builder_slot), range);
                    self.emit(Bytecode::PackFillReservedLabel, range);
                }
                PackItem::Expand { mode, expr, .. } => {
                    if matches!(mode, telos_ast::ast::ExpansionMode::Positional) {
                        if checked {
                            self.compile_checked_positional_pack_expansion(builder_slot, expr, range)?;
                        } else {
                            self.compile_positional_expansion(PositionalExpansionTarget::ArgumentPack { builder_slot }, expr, range)?;
                        }
                        continue;
                    }
                    self.compile_expr(expr)?;
                    self.emit(Bytecode::GetLocal(builder_slot), range);
                    self.emit(
                        if matches!(mode, telos_ast::ast::ExpansionMode::Labeled) {
                            Bytecode::PackExpandLabels
                        } else {
                            Bytecode::PackExpandComplete
                        },
                        range,
                    );
                }
            }
        }
        Ok(())
    }

    fn compile_invocation_receiver(&mut self, receiver: Expr, class_side: bool) -> Result<(), CompilerError> {
        let previous = self.is_class_side_receiver;
        self.is_class_side_receiver = class_side && matches!(&receiver, Expr::TypeForm(_) | Expr::Var { .. });
        let result = self.compile_expr(receiver);
        self.is_class_side_receiver = previous;
        result
    }

    fn compile_dynamic_method_send(
        &mut self,
        receiver: Expr,
        base: String,
        items: Vec<PackItem>,
        kind: PackSendKind,
        access: PackAccess,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        self.compile_dynamic_method_send_with_environment(PackReceiver::Expression(receiver), base, items, kind, access, range, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_dynamic_method_send_with_environment(
        &mut self,
        receiver: PackReceiver,
        base: String,
        items: Vec<PackItem>,
        kind: PackSendKind,
        access: PackAccess,
        range: SourceRange,
        environment: Option<std::sync::Arc<crate::typing::RuntimeCallEnvironmentRecipe>>,
    ) -> Result<(), CompilerError> {
        let receiver_slot = self.reserve_pack_scratch("$pack_receiver", range)?;
        match receiver {
            PackReceiver::Expression(receiver) => self.compile_invocation_receiver(receiver, self.is_class_side_invocation(range, None))?,
            PackReceiver::CanonicalModule(provider) => self.emit_checked_pack_module_receiver(&provider, range)?,
        }
        self.emit(Bytecode::SetLocal(receiver_slot), range);
        self.emit(Bytecode::Pop, range);
        let builder_slot = self.reserve_pack_scratch("$pack_builder", range)?;
        self.emit(Bytecode::NewArgumentPack, range);
        self.emit(Bytecode::SetLocal(builder_slot), range);
        self.emit(Bytecode::Pop, range);
        self.compile_pack_items_with_mode(builder_slot, items, environment.is_some())?;
        let base = self.vm.interner.intern(&base);
        let base_idx = self.add_constant(Value::symbol(base), range)?;
        self.emit(Bytecode::GetLocal(receiver_slot), range);
        self.emit(Bytecode::GetLocal(builder_slot), range);
        self.emit(
            Bytecode::InvokePack {
                base_name: base_idx,
                kind,
                access,
            },
            range,
        );
        if let Some(environment) = environment {
            let chunk = &mut self.functions.last_mut().expect("active compiler function").chunk;
            let index = chunk.executable_semantics.add_call_environment_recipe(environment, range)?;
            chunk.register_resolved_call_environment_at(chunk.code.len() - 1, index);
        }
        self.attach_send_site_at_range(range)?;
        self.release_pack_scratch_from(receiver_slot, 2, range);
        Ok(())
    }
    /// Builds static selector slots and rejects duplicate labels before any
    /// value bytecode is emitted for a send.
    pub(super) fn pack_labels(&self, items: &[PackItem]) -> Result<Vec<Option<String>>, CompilerError> {
        let mut labels = Vec::with_capacity(items.len());
        let mut seen = std::collections::HashMap::<String, SourceRange>::new();
        for item in items {
            match item {
                PackItem::Positional { .. } => labels.push(None),
                PackItem::Labeled {
                    label: PackLabel::Static { text, range },
                    ..
                } => {
                    if let Some(first_span) = seen.get(text) {
                        return Err(CompilerError::DuplicateArgumentLabel {
                            label: text.clone(),
                            span: *range,
                            first_span: *first_span,
                        });
                    }
                    seen.insert(text.clone(), *range);
                    labels.push(Some(text.clone()));
                }
                PackItem::Labeled {
                    label: PackLabel::Computed { range, .. },
                    ..
                } => return Err(CompilerError::ComputedLabelNotYetSupported(*range)),
                PackItem::Expand { range, .. } => return Err(CompilerError::PackExpansionNotYetSupported(*range)),
            }
        }
        Ok(labels)
    }

    /// Compiles an exact literal block `call(...)` without materializing the
    /// block on the guarded fast path. Arguments are staged before block
    /// parameters are introduced so every argument observes caller scope.
    fn compile_inline_literal_block_call(
        &mut self,
        block: telos_ast::ast::BlockExpr,
        args: Vec<PackItem>,
        fallback: Box<telos_ast::ast::MethodCallExpr>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        debug_assert_eq!(block.params.fixed.len(), args.len());
        debug_assert!(block.params.positional_rest.is_none());
        debug_assert!(args.iter().all(|arg| matches!(arg, PackItem::Positional { .. })));

        let guard = self.emit_forward_jump(Bytecode::GuardBlock, range);

        let first_staging = if args.is_empty() {
            None
        } else {
            Some(self.reserve_pack_scratch("$hof_arg", range)?)
        };
        let mut staging_slots = Vec::with_capacity(args.len());
        if let Some(first) = first_staging {
            staging_slots.push(first);
            for _ in 1..args.len() {
                staging_slots.push(self.reserve_pack_scratch("$hof_arg", range)?);
            }
        }
        for (arg, slot) in args.into_iter().zip(staging_slots.iter().copied()) {
            self.compile_pack_item(arg)?;
            self.emit(Bytecode::SetLocal(slot), range);
            self.emit(Bytecode::Pop, range);
        }

        self.begin_scope();
        for (parameter, source_slot) in block.params.fixed.iter().zip(staging_slots.iter().copied()) {
            let symbol = self.vm.interner.intern(&parameter.name);
            self.add_local(symbol, false)?;
            let parameter_slot = (self.functions.last().unwrap().num_locals - 1) as u16;
            self.emit(Bytecode::ReserveScratchLocal(parameter_slot), parameter.range);
            self.emit(Bytecode::GetLocal(source_slot), parameter.range);
            self.emit(Bytecode::SetLocal(parameter_slot), parameter.range);
            self.emit(Bytecode::Pop, parameter.range);
        }
        self.compile_inline_block_body(block)?;
        self.end_scope_releasing_locals(range);
        if let Some(first) = first_staging {
            self.release_pack_scratch_from(first, staging_slots.len(), range);
        }

        let to_end = self.emit_forward_jump(Bytecode::Jump, range);
        self.patch_forward_jump(guard);
        self.with_deopt_fallback(|compiler| compiler.compile_expr(Expr::MethodCall(fallback)))?;
        self.patch_forward_jump(to_end);
        Ok(())
    }

    /// Lowers a statically shaped F.1 pack contribution.
    pub(super) fn compile_pack_item(&mut self, item: PackItem) -> Result<(), CompilerError> {
        match item {
            PackItem::Positional { expr, .. } => self.compile_expr(expr),
            PackItem::Labeled {
                label: PackLabel::Static { .. },
                value,
                ..
            } => self.compile_expr(value),
            PackItem::Labeled {
                label: PackLabel::Computed { range, .. },
                ..
            } => Err(CompilerError::ComputedLabelNotYetSupported(range)),
            PackItem::Expand { range, .. } => Err(CompilerError::PackExpansionNotYetSupported(range)),
        }
    }
    /// Analyzed units consume semantic constructor identity. The standalone
    /// compiler can only specialize an immutable linked canonical class binding.
    fn is_pack_construction(&mut self, name: &str, range: SourceRange) -> bool {
        if let Some(lowering) = self.lowering() {
            return lowering.pack_constructions.contains(&range);
        }
        let symbol = self.vm.interner.intern(name);
        let BareNameResolution::Linked(index) = self.resolve_bare_name(symbol) else {
            return false;
        };
        let Some(crate::modules::RuntimeLinkedRead::Binding(binding)) = self.vm.heap.module(self.module).linked_reads.get(index.0 as usize) else {
            return false;
        };
        let owner = self.vm.heap.module(binding.module);
        owner.builtin && owner.get_by_slot(binding.slot as usize) == Some(Value::obj(self.vm.universe.classes.tuple_class))
    }

    /// Emits the runtime class of a certified typed route predicate.
    pub(crate) fn emit_route_predicate_class(&mut self, declaration: &telos_modules::DeclarationId, range: SourceRange) -> Result<(), CompilerError> {
        // Universe route predicates may name canonical classes that are
        // semantically available but intentionally absent from the source
        // module's runtime linked-read plan. The privileged Universe compiler
        // already owns those preinstalled classes by exact declaration
        // identity, so capture them as stable constants instead of mutating
        // the immutable P7 linked-read namespace during code generation.
        if self.compiling_privileged_universe()
            && let Some(class) = self.vm.resolve_universe_declaration_class(declaration)
        {
            let index = self.add_constant(Value::obj(class), range)?;
            self.emit(Bytecode::Constant(index), range);
            return Ok(());
        }
        self.emit_declaration_class_reference(declaration, range)
    }

    pub(crate) fn emit_declaration_class_reference(&mut self, declaration: &telos_modules::DeclarationId, range: SourceRange) -> Result<(), CompilerError> {
        let current_module = self.vm.heap.module(self.module).id.clone();
        if declaration.module == current_module {
            let symbol = self.vm.interner.intern(&declaration.name);
            let index = self.add_constant(Value::symbol(symbol), range)?;
            self.emit(Bytecode::GetGlobal(index), range);
            return Ok(());
        }

        let target = telos_modules::LinkedReadSpec::Binding(telos_modules::SymbolId {
            module: declaration.module.clone(),
            name: declaration.name.clone(),
        });
        if let Some(binding) = self.finalized_linked_read(&target) {
            self.emit(Bytecode::GetLinked(binding.0 as u16), range);
            return Ok(());
        }

        if let Some(bindings) = self.linked_bindings.as_ref() {
            if let Some(import) = bindings.imports.values().find(|import| {
                import
                    .symbol
                    .as_ref()
                    .is_some_and(|symbol| symbol.module == declaration.module && symbol.name == declaration.name)
            }) {
                self.emit(Bytecode::GetLinked(import.binding.0 as u16), range);
                return Ok(());
            }
            if let Some(import) = bindings
                .imports
                .values()
                .find(|import| matches!(&import.target, telos_modules::LinkedReadSpec::Module(module) if module == &declaration.module))
            {
                self.emit(Bytecode::GetLinked(import.binding.0 as u16), range);
                let member = self.vm.interner.intern(&declaration.name);
                let index = self.add_constant(Value::symbol(member), range)?;
                self.emit_invoke(0, index, range, InvocationAuthority::Ordinary)?;
                return Ok(());
            }
        }

        // Primordial Universe declarations are guaranteed by the native
        // floor and therefore may be intentionally elided from the finalized
        // executable link. Route predicates still need the exact class object;
        // use the declaration-qualified native-floor binding rather than
        // inventing a post-link linked read.
        if declaration.module.project.is_universe()
            && let Some(class) = self.vm.resolve_universe_declaration_class(declaration)
        {
            let index = self.add_constant(Value::obj(class), range)?;
            self.emit(Bytecode::Constant(index), range);
            return Ok(());
        }

        if self.linked_bindings.as_ref().is_some_and(crate::modules::CompileBindings::is_finalized) {
            return Err(CompilerError::Message(format!(
                "finalized executable link has no runtime read for class `{}` from `{}`",
                declaration.name, declaration.module
            )));
        }

        let symbol = self.vm.interner.intern(&declaration.name);
        if let Some(binding) = self.vm.canonical_universe_binding(symbol)
            && self.vm.heap.module(binding.module).id == declaration.module
        {
            let index = self.vm.heap.module(self.module).linked_reads.len();
            self.vm
                .heap
                .module_mut(self.module)
                .linked_reads
                .push(crate::modules::RuntimeLinkedRead::Binding(binding));
            self.emit(
                Bytecode::GetLinked(u16::try_from(index).map_err(|_| CompilerError::Message("too many linked reads".into()))?),
                range,
            );
            return Ok(());
        }

        Err(CompilerError::Message(format!(
            "contextual realization cannot load canonical class `{}` from `{}`",
            declaration.name, declaration.module
        )))
    }

    fn emit_selected_trait_invocation(
        &mut self,
        invocation: crate::modules::semantic_lowering::TraitInvocationSpec,
        arity: u8,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        self.prepare_trait_invocation_methods(&invocation)?;
        let selection = self
            .functions
            .last_mut()
            .expect("compiler always has an active function")
            .chunk
            .executable_semantics
            .add_trait_invocation(invocation, range)?;
        self.emit(Bytecode::InvokeTraitSelected { selection, arity }, range);
        Ok(())
    }

    fn emit_contextual_class_receiver(
        &mut self,
        receiver: &crate::modules::semantic_lowering::ContextualClassReceiver,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        use crate::modules::semantic_lowering::ContextualClassReceiver;

        match receiver {
            ContextualClassReceiver::Declaration(declaration) => self.emit_declaration_class_reference(declaration, range),
            ContextualClassReceiver::TypeParameter(parameter) => {
                let index = self
                    .functions
                    .last_mut()
                    .expect("compiler always has an active function")
                    .chunk
                    .executable_semantics
                    .add_type_parameter_class_receiver(parameter.clone(), range)?;
                self.emit(Bytecode::LoadTypeParameterClass(index), range);
                Ok(())
            }
        }
    }

    fn emit_contextual_capability_invocation(
        &mut self,
        invocation: crate::modules::semantic_lowering::ForIterationRequirementSpec,
        arity: u8,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        use crate::modules::semantic_lowering::ForIterationRequirementSpec;

        match invocation {
            ForIterationRequirementSpec::Selected(invocation) => self.emit_selected_trait_invocation(invocation, arity, range),
            ForIterationRequirementSpec::Requirement(invocation) => {
                let index = self
                    .functions
                    .last_mut()
                    .expect("compiler always has an active function")
                    .chunk
                    .executable_semantics
                    .add_trait_requirement_invocation(invocation, range)?;
                self.emit(Bytecode::InvokeTraitRequirement { slot: index, arity }, range);
                Ok(())
            }
        }
    }

    fn compile_contextual_realization(
        &mut self,
        source: Expr,
        spec: std::sync::Arc<crate::modules::semantic_lowering::ContextualRealizationLoweringSpec>,
    ) -> Result<(), CompilerError> {
        use crate::modules::semantic_lowering::ContextualRealizationOperationLowering;
        use telos_semantic::checker::analysis::{RealizationCoefficientSource, RealizationEvaluationPlan};

        let range = spec.source_range;
        self.emit_contextual_class_receiver(&spec.target_receiver, range)?;

        if let ContextualRealizationOperationLowering::RealEmbedding { value, .. } = &spec.operation {
            if *value != spec.source_expression {
                return Err(CompilerError::Message("real embedding value does not match its source expression".into()));
            }
            self.compile_expr_want_inner(source, true)?;
            return self.emit_contextual_capability_invocation(spec.realization.clone(), 1, range);
        }

        let ContextualRealizationOperationLowering::Basis {
            basis_construction,
            coefficient,
            evaluation,
            coefficient_receiver,
            coefficient_one,
        } = &spec.operation
        else {
            unreachable!("real embedding was handled above")
        };

        match (coefficient.as_ref(), &source) {
            (RealizationCoefficientSource::One { .. }, Expr::Imaginary { .. })
            | (RealizationCoefficientSource::IntegerLiteral { .. } | RealizationCoefficientSource::FloatLiteral { .. }, Expr::Imaginary { .. }) => {
                if !matches!(coefficient.as_ref(), RealizationCoefficientSource::One { .. }) {
                    match coefficient.as_ref() {
                        RealizationCoefficientSource::IntegerLiteral { digits, radix } => {
                            let value = if *radix == 10 {
                                digits.parse::<i64>().ok().map(Value::int).or_else(|| {
                                    num_bigint::BigInt::parse_bytes(digits.as_bytes(), 10)
                                        .map(|big| Value::obj(self.vm.heap.alloc(crate::heap::Object::LargeInt(big))))
                                })
                            } else {
                                i64::from_str_radix(digits, *radix).ok().map(Value::int).or_else(|| {
                                    num_bigint::BigInt::parse_bytes(digits.as_bytes(), *radix)
                                        .map(|big| Value::obj(self.vm.heap.alloc(crate::heap::Object::LargeInt(big))))
                                })
                            }
                            .ok_or_else(|| CompilerError::Message(format!("invalid imaginary integer coefficient: {digits}")))?;
                            let constant = self.add_constant(value, range)?;
                            self.emit(Bytecode::Constant(constant), range);
                        }
                        RealizationCoefficientSource::FloatLiteral { bits } => {
                            let constant = self.add_constant(Value::float(f64::from_bits(*bits)), range)?;
                            self.emit(Bytecode::Constant(constant), range);
                        }
                        RealizationCoefficientSource::One { .. } | RealizationCoefficientSource::Expression { .. } => {
                            return Err(CompilerError::Message("unsupported contextual realization coefficient".into()));
                        }
                    }
                } else {
                    return Err(CompilerError::Message("imaginary suffix realization cannot use `One`".into()));
                }

                let construction = self
                    .functions
                    .last_mut()
                    .expect("compiler always has an active function")
                    .chunk
                    .executable_semantics
                    .add_data_construction(basis_construction.clone(), range)?;
                self.emit(Bytecode::LoadDataSingleton(construction), range);
            }
            (RealizationCoefficientSource::One { .. }, _) => {
                let scalar_receiver = coefficient_receiver
                    .as_ref()
                    .ok_or_else(|| CompilerError::Message("contextual realization is missing its scalar class receiver".into()))?;
                self.emit_contextual_class_receiver(scalar_receiver, range)?;
                let one = coefficient_one
                    .as_deref()
                    .ok_or_else(|| CompilerError::Message("contextual realization is missing its selected `One` capability".into()))?
                    .clone();
                self.emit_contextual_capability_invocation(one, 0, range)?;
                self.compile_expr_want_inner(source, true)?;
            }
            (RealizationCoefficientSource::IntegerLiteral { .. } | RealizationCoefficientSource::FloatLiteral { .. }, _) => {
                return Err(CompilerError::Message(
                    "literal realization evidence is attached to a non-literal expression".into(),
                ));
            }
            (RealizationCoefficientSource::Expression { expression, .. }, Expr::Binary(binary)) => {
                let RealizationEvaluationPlan::SourceOperands {
                    first,
                    second,
                    coefficient,
                    basis,
                } = evaluation
                else {
                    return Err(CompilerError::Message("expression coefficient is missing its source-operand plan".into()));
                };
                if !matches!(binary.op, telos_ast::ast::BinaryOp::Multiply)
                    || expression != coefficient
                    || !((*first == *coefficient && *second == *basis) || (*first == *basis && *second == *coefficient))
                {
                    return Err(CompilerError::Message(
                        "expression coefficient order does not match its source-operand plan".into(),
                    ));
                }
                if first == coefficient {
                    self.compile_expr_want(binary.left.clone(), true)?;
                    self.compile_expr_want(binary.right.clone(), true)?;
                } else {
                    let basis_slot = self.reserve_pack_scratch("$algebraic_basis", range)?;
                    self.compile_expr_want(binary.left.clone(), true)?;
                    self.emit(Bytecode::SetLocal(basis_slot), range);
                    self.emit(Bytecode::Pop, range);
                    self.compile_expr_want(binary.right.clone(), true)?;
                    self.emit(Bytecode::GetLocal(basis_slot), range);
                    self.release_pack_scratch_from(basis_slot, 1, range);
                }
            }
            (RealizationCoefficientSource::Expression { .. }, _) => {
                return Err(CompilerError::Message("expression coefficient is attached to a non-binary expression".into()));
            }
        }

        if !matches!(
            (coefficient.as_ref(), evaluation),
            (
                RealizationCoefficientSource::One { .. },
                RealizationEvaluationPlan::MultiplicativeIdentityThenSourceBasis
            ) | (
                RealizationCoefficientSource::IntegerLiteral { .. } | RealizationCoefficientSource::FloatLiteral { .. },
                RealizationEvaluationPlan::LiteralCoefficientThenAxis
            ) | (
                RealizationCoefficientSource::Expression { .. },
                RealizationEvaluationPlan::SourceOperands { .. }
            )
        ) {
            return Err(CompilerError::Message(
                "contextual realization evaluation plan does not match its coefficient source".into(),
            ));
        }
        self.emit_contextual_capability_invocation(spec.realization.clone(), 2, range)
    }

    /// Compiles `expr`, always leaving exactly one value on the stack.
    /// Equivalent to `compile_expr_want(expr, true)` — see that method for
    /// `want_value`.
    pub(crate) fn compile_expr(&mut self, expr: Expr) -> Result<(), CompilerError> {
        self.compile_expr_want(expr, true)
    }

    /// Compiles `expr`, always leaving exactly one value on the stack.
    /// `want_value` is `false` only when the immediate caller is about to
    /// discard that value with a `Pop` right after
    /// (`compile_statement_with_pop_control`'s bare-statement case) — it lets
    /// a recognized one-armed sacred conditional (`ifTrue`/`ifFalse`) skip
    /// its immediate `Some` wrap, since the wrap is unobservable when the
    /// value is popped unread (U-CORE-2; see
    /// [`Self::compile_sacred_call_want`]). Every other expression shape
    /// ignores `want_value` — it still pushes its one value as normal.
    pub(crate) fn compile_expr_want(&mut self, expr: Expr, want_value: bool) -> Result<(), CompilerError> {
        let range = expr.range();
        if let Some(spec) = self.lowering().and_then(|lowering| lowering.contextual_realizations.get(&range).cloned()) {
            self.compile_contextual_realization(expr, spec)?;
        } else {
            self.compile_expr_want_inner(expr, want_value)?;
            if want_value {
                self.emit_existential_pack_if_present(range)?;
            }
        }
        if self.observe_expectations
            && let Some(&site_id) = self.observation_sites_by_range.get(&range)
        {
            self.emit(Bytecode::ObserveSite(site_id), range);
        }
        Ok(())
    }

    pub(crate) fn emit_existential_pack_if_present(&mut self, range: SourceRange) -> Result<(), CompilerError> {
        let Some(lowering) = self.lowering() else { return Ok(()) };
        if let Some(spec) = lowering.checked_existential_packs.get(&range).cloned() {
            let index = self
                .functions
                .last_mut()
                .expect("compiler always has an active function")
                .chunk
                .executable_semantics
                .add_checked_existential_pack(spec, range)?;
            self.emit(Bytecode::PackExistentialChecked(index), range);
            return Ok(());
        }
        let Some(spec) = lowering.existential_packs.get(&range).cloned() else {
            return Ok(());
        };
        let index = self
            .functions
            .last_mut()
            .expect("compiler always has an active function")
            .chunk
            .executable_semantics
            .add_existential_pack(spec, range)?;
        self.emit(Bytecode::PackExistential(index), range);
        Ok(())
    }

    fn compile_expr_want_inner(&mut self, expr: Expr, want_value: bool) -> Result<(), CompilerError> {
        // Other expression forms have large lowering temporaries. Keep them
        // out of the frame retained for each nested arithmetic operation.
        match expr {
            Expr::Binary(binary) => self.compile_binary_expr(*binary),
            other => self.compile_non_binary_expr_want(other, want_value),
        }
    }

    fn compile_binary_expr(&mut self, binary_expr: telos_ast::ast::BinaryExpr) -> Result<(), CompilerError> {
        // U5 (control-flow.md §1): every binary operator is an
        // ordinary `Invoke` send — none of these are opcodes anymore.
        // `and`/`or` are the two *lazy* exceptions (control-flow.md
        // §2): their right operand compiles as a 0-arity block
        // literal, not a plain expression, so `Bool::and(_)`/`or(_)`
        // can choose whether to evaluate it at all. That literal
        // block is compiler-synthesized here but is exactly as
        // "literal" as a user-written `{ ... }` — U5-plan.md §4.2's
        // "literal block at the call site" inlining condition is
        // about the block's *shape*, not its origin — so `a and b`
        // is built directly as a recognized `SacredCall::And` and
        // handed to the same guarded-jump emitter `a.and { b }`
        // uses (`inliner.rs`), not a plain send.
        let range = binary_expr.range;
        if let Some(spec) = self.lowering().and_then(|lowering| lowering.case_trait_invocations.get(&range)).cloned() {
            let operator_matches = match spec.operator {
                telos_semantic::checker::analysis::CaseTraitOperator::Equal => matches!(&binary_expr.op, BinaryOp::Equal),
                telos_semantic::checker::analysis::CaseTraitOperator::LessThan => matches!(&binary_expr.op, BinaryOp::LessThan),
                telos_semantic::checker::analysis::CaseTraitOperator::LessThanOrEqual => matches!(&binary_expr.op, BinaryOp::LessThanOrEqual),
                telos_semantic::checker::analysis::CaseTraitOperator::GreaterThan => matches!(&binary_expr.op, BinaryOp::GreaterThan),
                telos_semantic::checker::analysis::CaseTraitOperator::GreaterThanOrEqual => matches!(&binary_expr.op, BinaryOp::GreaterThanOrEqual),
                telos_semantic::checker::analysis::CaseTraitOperator::Compare => matches!(&binary_expr.op, BinaryOp::Compare),
            };
            if !operator_matches || spec.left.range != binary_expr.left.range() || spec.right.range != binary_expr.right.range() {
                return Err(CompilerError::Message(
                    "case-trait lowering identities do not match the emitted binary expression".into(),
                ));
            }
            let match_spec = self
                .lowering()
                .and_then(|lowering| {
                    let mut matches = lowering.matches.iter().filter(|(match_site, match_spec)| {
                        match_site.range == spec.match_range
                            && match_site.kind == LoweringSiteKind::Match
                            && match_spec.callable == spec.callable
                            && match_spec.expression == spec.match_expression
                    });
                    let first = matches.next()?.1;
                    matches.next().is_none().then_some(first)
                })
                .ok_or_else(|| CompilerError::Message("case-trait lowering has no unique exact match owner".into()))?;
            if match_spec.callable != spec.callable || match_spec.expression != spec.match_expression {
                return Err(CompilerError::Message("case-trait operation and match have different semantic owners".into()));
            }
            let case_local = self
                .functions
                .last()
                .unwrap()
                .case_witness_scopes
                .iter()
                .find_map(|scope| {
                    (scope.match_range == spec.match_range
                        && scope.match_expression == spec.match_expression
                        && scope.callable == spec.callable
                        && scope.arm_index == spec.arm_index)
                        .then_some(scope.case_local)
                })
                .ok_or_else(|| CompilerError::Message("case witness use is outside its matching arm".into()))?;
            self.compile_expr(binary_expr.left)?;
            self.compile_expr(binary_expr.right)?;
            let semantics = &mut self.functions.last_mut().unwrap().chunk.executable_semantics;
            let variant = semantics.add_variant_target(&spec.variant, range)?;
            let slot = semantics.add_trait_requirement_invocation(spec.invocation.clone(), range)?;
            let ip = self.functions.last().unwrap().chunk.code.len();
            self.emit(Bytecode::InvokeCaseTraitRequirement { slot, case_local, variant }, range);
            self.functions.last_mut().unwrap().chunk.register_case_trait_site_at(
                ip,
                crate::chunk::CaseTraitSite {
                    callable: spec.callable,
                    operation: spec.operation,
                },
            )?;
            return Ok(());
        }
        let type_form_equal = matches!(binary_expr.op, BinaryOp::Equal)
            && self
                .lowering()
                .and_then(|lowering| {
                    lowering
                        .runtime_type_form_operations
                        .get(&crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range))
                })
                .is_some_and(|operation| matches!(operation, crate::modules::semantic_lowering::RuntimeTypeFormOperation::Equal));
        if type_form_equal {
            self.compile_expr(binary_expr.left)?;
            self.compile_expr(binary_expr.right)?;
            self.emit(Bytecode::RuntimeTypeOp(crate::bytecode::RuntimeTypeOperation::Equal), range);
            return Ok(());
        }
        // Standalone string interpolation lowers directly to `InvokeIntrinsic(FormatInterpolated)`
        // so formatting uses a stack-local buffer and preserves per-hole `FormatSpec`s.
        if matches!(binary_expr.op, BinaryOp::Add) {
            let as_expr = Expr::Binary(Box::new(binary_expr));
            if let Some(template) = extract_interpolation_template(&as_expr) {
                let holes = template
                    .is_debug
                    .into_iter()
                    .zip(template.format_specs)
                    .map(|(is_dbg, spec)| {
                        let plan = if is_dbg {
                            crate::vm::console_intrinsic::ArgFormatDispatch::DynamicDebugFallback
                        } else {
                            crate::vm::console_intrinsic::ArgFormatDispatch::DynamicDisplayFallback
                        };
                        (plan, spec)
                    })
                    .collect();
                let hole_exprs: Vec<Expr> = template.holes.into_iter().cloned().collect();
                let spec = crate::vm::console_intrinsic::ExecutableIntrinsicSpec::FormatInterpolated {
                    literals: template.literals.into_boxed_slice(),
                    holes,
                };
                let spec_index = self
                    .functions
                    .last_mut()
                    .expect("active compiler function")
                    .chunk
                    .executable_semantics
                    .add_console_intrinsic(spec, range)?;
                let arity = hole_exprs.len();
                for expr in hole_exprs {
                    self.compile_expr_want_inner(expr, true)?;
                }
                self.emit(
                    Bytecode::InvokeIntrinsic {
                        spec: spec_index,
                        arity: arity as u8,
                    },
                    range,
                );
                return Ok(());
            }
            let Expr::Binary(boxed) = as_expr else { unreachable!() };
            let binary_expr = *boxed;
            return self.compile_binary_expr_fallback(binary_expr, range);
        }
        self.compile_binary_expr_fallback(binary_expr, range)
    }

    fn compile_binary_expr_fallback(&mut self, binary_expr: telos_ast::ast::BinaryExpr, range: SourceRange) -> Result<(), CompilerError> {
        match binary_expr.op.clone() {
            BinaryOp::And => {
                // The left operand is a branch condition (control-flow
                // .md §2); reject a literal `Option` there (BD-U6-1).
                if is_option_literal(&binary_expr.left) {
                    return Err(CompilerError::OptionTruthiness);
                }
                let rhs_block = wrap_expr_as_lazy_block(binary_expr.right, range);
                return self.compile_sacred_call(
                    inliner::SacredCall::And {
                        receiver: binary_expr.left,
                        rhs_block,
                    },
                    range,
                );
            }
            BinaryOp::Or => {
                if is_option_literal(&binary_expr.left) {
                    return Err(CompilerError::OptionTruthiness);
                }
                let rhs_block = wrap_expr_as_lazy_block(binary_expr.right, range);
                return self.compile_sacred_call(
                    inliner::SacredCall::Or {
                        receiver: binary_expr.left,
                        rhs_block,
                    },
                    range,
                );
            }
            BinaryOp::Same => {
                self.compile_expr(binary_expr.left)?;
                self.compile_expr(binary_expr.right)?;
                self.emit(Bytecode::Same, range);
            }
            BinaryOp::Add
            | BinaryOp::Subtract
            | BinaryOp::Multiply
            | BinaryOp::Divide
            | BinaryOp::IntegerDivide
            | BinaryOp::Power
            | BinaryOp::Modulo
            | BinaryOp::ShiftLeft
            | BinaryOp::ShiftRight
            | BinaryOp::BitAnd
            | BinaryOp::BitXor
            | BinaryOp::BitOr
            | BinaryOp::Compare => {
                self.compile_bilateral_binary(binary_expr.left, binary_expr.right, &binary_expr.op, range)?;
            }
            op => {
                self.compile_expr(binary_expr.left)?;
                self.compile_expr(binary_expr.right)?;
                self.emit_operator_send(binary_op_selector_name(&op), 1, range)?;
            }
        }
        Ok(())
    }

    fn intrinsic_runtime_constructor_owner(
        &self,
        constructor: &telos_semantic::identity::DataConstructorId,
    ) -> Option<telos_semantic::declarations::IntrinsicRuntimeOwner> {
        use telos_native_meta::UniverseKey;
        use telos_semantic::declarations::IntrinsicRuntimeOwner;

        if constructor.owner == telos_semantic::core_surface::universe_declaration(UniverseKey::Tuple) {
            return Some(IntrinsicRuntimeOwner::Tuple);
        }
        if constructor.owner == telos_semantic::core_surface::universe_declaration(UniverseKey::Record) {
            return Some(IntrinsicRuntimeOwner::Record);
        }

        self.lowering()?
            .intrinsic_runtime_facades
            .iter()
            .find(|facade| facade.declaration == constructor.owner)
            .map(|facade| facade.owner)
    }

    fn intrinsic_resolved_constructor_owner(
        &self,
        spec: &crate::modules::semantic_lowering::ResolvedInvocationSpec,
    ) -> Option<telos_semantic::declarations::IntrinsicRuntimeOwner> {
        let crate::modules::semantic_lowering::ExecutableInvocationTarget::DataConstructor { constructor, .. } = &spec.target else {
            return None;
        };
        self.intrinsic_runtime_constructor_owner(constructor)
    }

    fn compile_tuple_construction(&mut self, args: Vec<PackItem>, range: SourceRange) -> Result<(), CompilerError> {
        if let Some(spec) = self.lowering().and_then(|lowering| lowering.anonymous_products.get(&range)).cloned()
            && matches!(spec.kind, crate::modules::semantic_lowering::AnonymousProductConstructionKind::Tuple { .. })
        {
            let spec_idx = self
                .functions
                .last_mut()
                .unwrap()
                .chunk
                .executable_semantics
                .add_anonymous_product_spec(spec, range)?;
            for arg in &args {
                match arg {
                    PackItem::Positional { expr, .. } | PackItem::Labeled { value: expr, .. } => self.compile_expr(expr.clone())?,
                    PackItem::Expand { .. } => unreachable!("static tuple spec cannot contain expansion"),
                }
            }
            self.emit(Bytecode::BuildStaticTuple { spec: spec_idx }, range);
            return Ok(());
        }

        if Self::needs_dynamic_pack(&args) {
            let builder_slot = self.reserve_pack_scratch("$tuple_builder", range)?;
            self.emit(Bytecode::NewTuplePack, range);
            self.emit(Bytecode::SetLocal(builder_slot), range);
            self.emit(Bytecode::Pop, range);
            self.compile_dynamic_pack_items(builder_slot, args)?;
            self.emit(Bytecode::GetLocal(builder_slot), range);
            self.emit(Bytecode::FinishTuplePack, range);
            self.release_pack_scratch_from(builder_slot, 1, range);
            return Ok(());
        }

        let mut positional = 0u16;
        let mut labeled = 0u16;
        for arg in args {
            match arg {
                PackItem::Positional { expr, .. } => {
                    positional = checked_product_count("Tuple positional", usize::from(positional) + 1, range)?;
                    self.compile_expr(expr)?;
                }
                PackItem::Labeled {
                    label: PackLabel::Static { text, range: label_range },
                    value,
                    ..
                } => {
                    labeled = checked_product_count("Tuple labeled", usize::from(labeled) + 1, range)?;
                    let symbol = self.vm.interner.intern(&text);
                    let index = self.add_constant(Value::symbol(symbol), label_range)?;
                    self.emit(Bytecode::Constant(index), label_range);
                    self.compile_expr(value)?;
                }
                _ => unreachable!("dynamic Tuple items use the builder path"),
            }
        }
        self.emit(Bytecode::BuildTuple { positional, labeled }, range);
        Ok(())
    }

    fn compile_structural_record_construction(
        &mut self,
        entries: Vec<telos_ast::ast::RecordConstructionEntry>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        if entries.is_empty() {
            let idx = self.add_constant(Value::empty_record(), range)?;
            self.emit(Bytecode::Constant(idx), range);
            return Ok(());
        }

        if let Some(spec) = self.lowering().and_then(|lowering| lowering.anonymous_products.get(&range)).cloned()
            && matches!(spec.kind, crate::modules::semantic_lowering::AnonymousProductConstructionKind::Record { .. })
        {
            let spec_idx = self
                .functions
                .last_mut()
                .unwrap()
                .chunk
                .executable_semantics
                .add_anonymous_product_spec(spec, range)?;
            for entry in entries {
                self.compile_expr(entry.value)?;
            }
            self.emit(Bytecode::BuildStaticRecord { spec: spec_idx }, range);
            return Ok(());
        }

        let fields = checked_product_count("Record", entries.len(), range)?;
        for entry in entries {
            let symbol = self.vm.interner.intern(&entry.label);
            let index = self.add_constant(Value::symbol(symbol), entry.label_range)?;
            self.emit(Bytecode::Constant(index), entry.label_range);
            self.compile_expr(entry.value)?;
        }
        self.emit(Bytecode::BuildRecord { fields }, range);
        Ok(())
    }

    /// Lowers a semantically certified unqualified `Pack(...)` construction.
    fn compile_pack_construction(&mut self, args: Vec<PackItem>, range: SourceRange) -> Result<(), CompilerError> {
        if let Some(spec) = self.lowering().and_then(|lowering| lowering.anonymous_products.get(&range)).cloned() {
            let spec_idx = self
                .functions
                .last_mut()
                .unwrap()
                .chunk
                .executable_semantics
                .add_anonymous_product_spec(spec, range)?;
            for arg in &args {
                match arg {
                    telos_ast::ast::PackItem::Positional { expr, .. } | telos_ast::ast::PackItem::Labeled { value: expr, .. } => {
                        self.compile_expr(expr.clone())?;
                    }
                    telos_ast::ast::PackItem::Expand { .. } => unreachable!("static pack spec cannot contain expansion"),
                }
            }
            self.emit(Bytecode::BuildStaticPack { spec: spec_idx }, range);
            return Ok(());
        }
        if Self::needs_dynamic_pack(&args) {
            let builder_slot = self.reserve_pack_scratch("$pack_builder", range)?;
            self.emit(Bytecode::NewArgumentPack, range);
            self.emit(Bytecode::SetLocal(builder_slot), range);
            self.emit(Bytecode::Pop, range);
            self.compile_dynamic_pack_items(builder_slot, args)?;
            self.emit(Bytecode::GetLocal(builder_slot), range);
            self.emit(Bytecode::FinishPack, range);
            self.release_pack_scratch_from(builder_slot, 1, range);
            return Ok(());
        }
        let mut positional = 0u16;
        let mut labeled = 0u16;
        for arg in args {
            match arg {
                PackItem::Positional { expr, .. } => {
                    positional = checked_product_count("Pack positional", usize::from(positional) + 1, range)?;
                    self.compile_expr(expr)?;
                }
                PackItem::Labeled {
                    label: PackLabel::Static { text, range: label_range },
                    value,
                    ..
                } => {
                    labeled = checked_product_count("Pack labeled", usize::from(labeled) + 1, range)?;
                    let symbol = self.vm.interner.intern(&text);
                    let index = self.add_constant(Value::symbol(symbol), label_range)?;
                    self.emit(Bytecode::Constant(index), label_range);
                    self.compile_expr(value)?;
                }
                _ => unreachable!("dynamic Pack items use the builder path"),
            }
        }
        self.emit(Bytecode::BuildPack { positional, labeled }, range);
        Ok(())
    }

    fn compile_non_binary_expr_want(&mut self, expr: Expr, want_value: bool) -> Result<(), CompilerError> {
        match expr {
            Expr::UnqualifiedCall(call) => {
                let call = *call;
                // The published intrinsic identity is authoritative; the call
                // name is never re-resolved here.
                if let Some(intrinsic) = self.lowering().and_then(|lowering| lowering.bottom_intrinsics.get(&call.range)).copied() {
                    self.emit(Bytecode::BottomIntrinsic(intrinsic), call.range);
                    // The intrinsic never falls through (type `Never`). The
                    // placeholder keeps the surrounding expression's stack
                    // shape well-formed for the dead continuation.
                    if want_value {
                        self.emit(Bytecode::Nil, call.range);
                    }
                    return Ok(());
                }
                if self.is_pack_construction(&call.name, call.range) {
                    return self.compile_pack_construction(call.args, call.range);
                }
                if let Some(spec) = self.resolved_invocation_spec(call.range, None) {
                    match self.intrinsic_resolved_constructor_owner(&spec) {
                        Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Tuple) => {
                            return self.compile_tuple_construction(call.args, call.range);
                        }
                        Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Pack) => {
                            return self.compile_pack_construction(call.args, call.range);
                        }
                        Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Record) => {
                            return Err(CompilerError::Message("Record intrinsic requires record-construction syntax".into()));
                        }
                        None => {}
                    }
                    if self.try_compile_console_intrinsic(&spec, &call.args, call.range)? {
                        return Ok(());
                    }
                    if Self::needs_dynamic_pack(&call.args) && Self::is_resolved_module_rest(&spec) {
                        return self.compile_resolved_module_pack_send(spec, call.args, call.range);
                    }
                    if let Some(base) = self.local_module_rest_base(&spec) {
                        return self.compile_local_module_scalar_rest_send(&base, call.args, call.range);
                    }
                    for arg in &call.args {
                        self.compile_pack_item(arg.clone())?;
                    }
                    return self.emit_resolved_invocation(spec, call.range);
                }
                if let Some(spec) = self.lowering().and_then(|l| {
                    l.associated
                        .iter()
                        .find(|(site, _)| {
                            site.range == call.range && (site.kind == LoweringSiteKind::AssociatedInvoke || site.kind == LoweringSiteKind::AssociatedLookup)
                        })
                        .map(|(_, spec)| spec.clone())
                }) {
                    match spec {
                        AssociatedLoweringSpec::ConstructData {
                            constructor,
                            arity,
                            construction,
                        } => {
                            match self.intrinsic_runtime_constructor_owner(&constructor) {
                                Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Tuple) => {
                                    return self.compile_tuple_construction(call.args, call.range);
                                }
                                Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Pack) => {
                                    return self.compile_pack_construction(call.args, call.range);
                                }
                                Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Record) => {
                                    return Err(CompilerError::Message("Record intrinsic requires record-construction syntax".into()));
                                }
                                None => {}
                            }
                            for arg in &call.args {
                                self.compile_pack_item(arg.clone())?;
                            }
                            let ctor_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_data_construction(construction, call.range)?;
                            if arity == 0 {
                                self.emit(Bytecode::LoadDataSingleton(ctor_idx), call.range);
                            } else {
                                self.emit(Bytecode::ConstructData { constructor: ctor_idx, arity }, call.range);
                            }
                            return Ok(());
                        }
                        AssociatedLoweringSpec::ConstructVariant { variant, arity, construction } => {
                            for arg in &call.args {
                                self.compile_pack_item(arg.clone())?;
                            }
                            let var_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_variant_target(&variant, call.range)?;
                            let ip = self.functions.last().unwrap().chunk.code.len();
                            self.emit(Bytecode::ConstructVariant { variant: var_idx, arity }, call.range);
                            self.attach_variant_constructor_evidence(ip, call.range)?;
                            if let Some(construction) = construction {
                                self.functions.last_mut().unwrap().chunk.register_variant_construction_at(ip, construction);
                            }
                            return Ok(());
                        }
                        AssociatedLoweringSpec::InvokeResolvedAssociated { target, arity } => {
                            for arg in &call.args {
                                self.compile_pack_item(arg.clone())?;
                            }
                            let target_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_associated_target(target.clone(), call.range)?;
                            let ip = self.functions.last().unwrap().chunk.code.len();
                            self.emit(Bytecode::InvokeResolvedAssociated { target: target_idx, arity }, call.range);
                            self.attach_case_checked_call_at(Some(ip), call.range)?;
                            return Ok(());
                        }
                        AssociatedLoweringSpec::SingletonLoad { variant, construction } => {
                            let var_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_variant_target(&variant, call.range)?;
                            let ip = self.functions.last().unwrap().chunk.code.len();
                            self.emit(Bytecode::LoadVariantSingleton(var_idx), call.range);
                            if let Some(construction) = construction {
                                self.functions.last_mut().unwrap().chunk.register_variant_construction_at(ip, construction);
                            }
                            return Ok(());
                        }
                        _ => {}
                    }
                }
                if self.compile_canonical_variant_constructor(&call.name, &call.args, call.range)? {
                    return Ok(());
                }
                if self.compile_family_application_call(
                    Expr::Var {
                        value: call.name.clone(),
                        range: call.name_range.unwrap_or(call.range),
                    },
                    call.args.clone(),
                    call.range,
                )? {
                    return Ok(());
                }
                let name_sym = self.vm.interner.intern(&call.name);
                let resolution = self.resolve_bare_name(name_sym);
                if Self::needs_dynamic_pack(&call.args) {
                    if matches!(resolution, BareNameResolution::ImplicitSelf) {
                        let receiver = Expr::SelfVar { range: call.range };
                        return self.compile_dynamic_method_send(receiver, call.name, call.args, PackSendKind::Method, PackAccess::Ordinary, call.range);
                    } else {
                        // A callable receiver can appear above partial-expression
                        // values on the operand stack. Root it before assembling
                        // the pack; treating the already-pushed value as a local
                        // would instead capture that earlier operand.
                        let receiver_slot = self.reserve_pack_scratch("$pack_receiver", call.range)?;
                        self.emit_unqualified_callee(&call.name, call.name_range.unwrap_or(call.range), resolution, call.range)?;
                        self.emit(Bytecode::SetLocal(receiver_slot), call.range);
                        self.emit(Bytecode::Pop, call.range);

                        let builder_slot = self.reserve_pack_scratch("$pack_builder", call.range)?;
                        self.emit(Bytecode::NewArgumentPack, call.range);
                        self.emit(Bytecode::SetLocal(builder_slot), call.range);
                        self.emit(Bytecode::Pop, call.range);
                        self.compile_dynamic_pack_items(builder_slot, call.args)?;
                        let base = self.vm.interner.intern("call");
                        let base_idx = self.add_constant(Value::symbol(base), call.range)?;
                        self.emit(Bytecode::GetLocal(receiver_slot), call.range);
                        self.emit(Bytecode::GetLocal(builder_slot), call.range);
                        self.emit(
                            Bytecode::InvokePack {
                                base_name: base_idx,
                                kind: PackSendKind::Method,
                                access: PackAccess::Ordinary,
                            },
                            call.range,
                        );
                        self.attach_send_site_at_range(call.range)?;
                        self.release_pack_scratch_from(receiver_slot, 2, call.range);
                        return Ok(());
                    }
                }
                if let Some(factory) = self.lowering().and_then(|l| l.primary_header_calls.get(&call.range).cloned())
                    && !Self::needs_dynamic_pack(&call.args)
                {
                    return self.compile_primary_header_unqualified_call(
                        &factory,
                        &call.name,
                        call.name_range.unwrap_or(call.range),
                        resolution,
                        call.args,
                        call.range,
                    );
                }
                match resolution {
                    BareNameResolution::Local(_)
                    | BareNameResolution::Upvalue(_)
                    | BareNameResolution::Linked(_)
                    | BareNameResolution::Global
                    | BareNameResolution::Unresolved => {
                        self.emit_unqualified_callee(&call.name, call.name_range.unwrap_or(call.range), resolution, call.range)?;
                    }
                    BareNameResolution::ImplicitSelf => {
                        let arity = checked_send_arity("implicit message send", call.args.len(), call.range)?;
                        let labels = self.pack_labels(&call.args)?;
                        let selector = encode_selector(&call.name, &labels, SignatureKind::Method(arity));
                        let selector_sym = self.vm.interner.intern(&selector);
                        self.emit_self(call.range);
                        for arg in call.args {
                            self.compile_pack_item(arg)?;
                        }
                        let selector_idx = self.add_constant(Value::symbol(selector_sym), call.range)?;
                        let is_conditional = self.lowering().and_then(|l| {
                            l.conditional_invocations
                                .iter()
                                .find(|(site, _)| {
                                    site.range == call.range && site.kind == crate::modules::semantic_lowering::LoweringSiteKind::ConditionalInvoke
                                })
                                .map(|(_, spec)| spec.clone())
                        });
                        if self.emit_existential_requirement_at_site_for_selector(arity, call.range, None, Some(selector.as_str()))?
                            || self.emit_trait_requirement_at_site_for_selector(arity, call.range, None, Some(selector.as_str()))?
                            || self.emit_trait_invoke_at_site_for_selector(arity, call.range, None, Some(selector.as_str()))?
                        {
                        } else if let Some(spec) = is_conditional {
                            let declaring_sym = self.vm.interner.intern(&spec.declaring_owner.name);
                            let declaring_module = self
                                .vm
                                .module_registry
                                .get(&spec.declaring_owner.module)
                                .map(|record| record.object)
                                .ok_or(CompilerError::MissingImplLoweringSemantics(call.range))?;
                            let declaring_module_idx = self.add_constant(Value::obj(declaring_module), call.range)?;
                            let declaring_name_idx = self.add_constant(Value::symbol(declaring_sym), call.range)?;
                            let fallback_method_obj = self.get_or_compile_conditional_method(&spec.callable)?;
                            let fallback_method_idx = self.add_constant(Value::obj(fallback_method_obj), call.range)?;
                            let recipe = spec.call_environment_recipe.ok_or(CompilerError::CallableReferenceNotLoweredYet(call.range))?;
                            let recipe_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_call_environment_recipe(recipe, call.range)?;
                            let invocation = self.functions.last_mut().unwrap().chunk.executable_semantics.add_conditional_invocation(
                                ExecutableConditionalInvocation {
                                    selector: selector_idx,
                                    declaring_module: declaring_module_idx,
                                    declaring_name: declaring_name_idx,
                                    class_side: spec.side == telos_semantic::identity::DispatchSide::Class,
                                    fallback_method: fallback_method_idx,
                                    call_environment_recipe: recipe_idx,
                                },
                                call.range,
                            )?;
                            self.emit(Bytecode::InvokeConditional { arity, invocation }, call.range);
                        } else {
                            self.emit_invoke(arity, selector_idx, call.range, InvocationAuthority::Ordinary)?;
                        }
                        return Ok(());
                    }
                }
                let arity = checked_send_arity("callable call", call.args.len(), call.range)?;
                let labels = self.pack_labels(&call.args)?;
                for arg in call.args {
                    self.compile_pack_item(arg)?;
                }
                let selector = encode_selector("call", &labels, SignatureKind::Method(arity));
                let selector_sym = self.vm.interner.intern(&selector);
                let selector_idx = self.add_constant(Value::symbol(selector_sym), call.range)?;
                // `value(args)` is a `call(...)` send; a trait-selected or
                // conditional `call` member needs its semantic dispatch edge.
                if !self.emit_proven_invoke_if_present(arity, selector_idx, call.range)? {
                    self.emit_invoke(arity, selector_idx, call.range, InvocationAuthority::Ordinary)?;
                }
            }
            Expr::MethodCall(method_call) => {
                self.check_bounded_method_call(&method_call)?;
                if self.lowering().is_some_and(|lowering| lowering.pack_constructions.contains(&method_call.range)) {
                    return self.compile_pack_construction(method_call.args, method_call.range);
                }
                // The compiler-owned type relation is selected only through
                // the exact checked conditional invocation, never its spelling.
                let relation_op = self.lowering().and_then(|lowering| {
                    let mut selected = lowering
                        .conditional_invocations
                        .iter()
                        .filter(|(site, _)| site.range == method_call.range && site.kind == LoweringSiteKind::ConditionalInvoke);
                    let (_, spec) = selected.next()?;
                    if selected.next().is_some() {
                        return None;
                    }
                    use telos_semantic::const_native::{ConstNativeOperation, ConstNativeRegistry};
                    match ConstNativeRegistry::canonical().operation(&spec.callable) {
                        Some(ConstNativeOperation::TypeSubtype) => Some(crate::bytecode::RuntimeTypeOperation::Subtype),
                        Some(ConstNativeOperation::TypeEquivalent) => Some(crate::bytecode::RuntimeTypeOperation::Equivalent),
                        _ => None,
                    }
                });
                if let Some(operation) = relation_op
                    && !Self::needs_dynamic_pack(&method_call.args)
                    && method_call.args.len() == 1
                {
                    let method_call = *method_call;
                    self.compile_expr(method_call.object)?;
                    self.compile_pack_item(method_call.args.into_iter().next().expect("checked single argument"))?;
                    self.emit(Bytecode::RuntimeTypeOp(operation), method_call.range);
                    return Ok(());
                }
                if let Some(carrier_op) = self
                    .lowering()
                    .and_then(|l| {
                        l.runtime_test_carrier_ops
                            .get(&crate::modules::semantic_lowering::CallEnvironmentSite::source_range(method_call.range))
                    })
                    .cloned()
                    && !Self::needs_dynamic_pack(&method_call.args)
                    && method_call.args.len() == 1
                {
                    let method_call = *method_call;
                    self.compile_expr(method_call.object)?;
                    let arg = method_call.args.into_iter().next().expect("checked single argument");
                    self.compile_pack_item(arg)?;
                    let pool = &mut self.functions.last_mut().expect("active compiler function").chunk.executable_semantics;
                    let index = u16::try_from(pool.runtime_test_carriers.len()).map_err(|_| CompilerError::MissingTypeTestLowering(method_call.range))?;
                    pool.runtime_test_carriers.push(carrier_op.spec);
                    let opcode = match carrier_op.operation {
                        telos_semantic::core_surface::RuntimeTestCarrierOperation::Admits => Bytecode::RuntimeTestAdmits { index },
                        telos_semantic::core_surface::RuntimeTestCarrierOperation::Narrow => Bytecode::RuntimeTestNarrow { index },
                        telos_semantic::core_surface::RuntimeTestCarrierOperation::AsTest => {
                            return Err(CompilerError::MissingTypeTestLowering(method_call.range));
                        }
                    };
                    self.emit(opcode, method_call.range);
                    return Ok(());
                }
                if let Some(spec) = self.resolved_invocation_spec(method_call.range, None) {
                    match self.intrinsic_resolved_constructor_owner(&spec) {
                        Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Tuple) => {
                            return self.compile_tuple_construction(method_call.args, method_call.range);
                        }
                        Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Pack) => {
                            return self.compile_pack_construction(method_call.args, method_call.range);
                        }
                        Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Record) => {
                            return Err(CompilerError::Message("Record intrinsic requires record-construction syntax".into()));
                        }
                        None => {}
                    }
                    if Self::needs_dynamic_pack(&method_call.args) && Self::is_resolved_module_rest(&spec) {
                        return self.compile_resolved_module_pack_send(spec, method_call.args, method_call.range);
                    }
                    for arg in &method_call.args {
                        self.compile_pack_item(arg.clone())?;
                    }
                    return self.emit_resolved_invocation(spec, method_call.range);
                }
                if let Some(spec) = self.lowering().and_then(|l| {
                    l.associated
                        .iter()
                        .find(|(site, _)| {
                            site.range == method_call.range
                                && (site.kind == LoweringSiteKind::AssociatedInvoke || site.kind == LoweringSiteKind::AssociatedLookup)
                        })
                        .map(|(_, spec)| spec.clone())
                }) {
                    match spec {
                        AssociatedLoweringSpec::ConstructData {
                            constructor,
                            arity,
                            construction,
                        } => {
                            match self.intrinsic_runtime_constructor_owner(&constructor) {
                                Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Tuple) => {
                                    return self.compile_tuple_construction(method_call.args, method_call.range);
                                }
                                Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Pack) => {
                                    return self.compile_pack_construction(method_call.args, method_call.range);
                                }
                                Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Record) => {
                                    return Err(CompilerError::Message("Record intrinsic requires record-construction syntax".into()));
                                }
                                None => {}
                            }
                            for arg in &method_call.args {
                                self.compile_pack_item(arg.clone())?;
                            }
                            let ctor_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_data_construction(construction, method_call.range)?;
                            if arity == 0 {
                                self.emit(Bytecode::LoadDataSingleton(ctor_idx), method_call.range);
                            } else {
                                self.emit(Bytecode::ConstructData { constructor: ctor_idx, arity }, method_call.range);
                            }
                            return Ok(());
                        }
                        AssociatedLoweringSpec::ConstructVariant { variant, arity, construction } => {
                            for arg in &method_call.args {
                                self.compile_pack_item(arg.clone())?;
                            }
                            let var_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_variant_target(&variant, method_call.range)?;
                            let ip = self.functions.last().unwrap().chunk.code.len();
                            self.emit(Bytecode::ConstructVariant { variant: var_idx, arity }, method_call.range);
                            self.attach_variant_constructor_evidence(ip, method_call.range)?;
                            if let Some(construction) = construction {
                                self.functions.last_mut().unwrap().chunk.register_variant_construction_at(ip, construction);
                            }
                            return Ok(());
                        }
                        AssociatedLoweringSpec::InvokeResolvedAssociated { target, arity } => {
                            for arg in &method_call.args {
                                self.compile_pack_item(arg.clone())?;
                            }
                            let target_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_associated_target(target.clone(), method_call.range)?;
                            let ip = self.functions.last().unwrap().chunk.code.len();
                            self.emit(Bytecode::InvokeResolvedAssociated { target: target_idx, arity }, method_call.range);
                            self.attach_case_checked_call_at(Some(ip), method_call.range)?;
                            return Ok(());
                        }
                        AssociatedLoweringSpec::SingletonLoad { variant, construction } => {
                            let var_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_variant_target(&variant, method_call.range)?;
                            let ip = self.functions.last().unwrap().chunk.code.len();
                            self.emit(Bytecode::LoadVariantSingleton(var_idx), method_call.range);
                            if let Some(construction) = construction {
                                self.functions.last_mut().unwrap().chunk.register_variant_construction_at(ip, construction);
                            }
                            return Ok(());
                        }
                        _ => {}
                    }
                }
                if let Some(method_range) = method_call.method_range {
                    let receiver_range = SourceRange {
                        start: method_call.range.start,
                        end: method_range.end,
                    };
                    if self.lowering().is_some_and(|l| {
                        matches!(
                            l.type_form_values.get(&receiver_range),
                            Some(
                                crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ClassObject { .. }
                                    | crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ReifiedApplication { .. }
                            )
                        )
                    }) {
                        let receiver = Expr::GetProperty(Box::new(telos_ast::ast::GetPropertyExpr {
                            object: method_call.object,
                            property: method_call.method.into(),
                            property_range: Some(method_range),
                            interpolation_site: None,
                            format_spec: None,
                            range: receiver_range,
                        }));
                        let factory_call = telos_ast::ast::MethodCallExpr {
                            object: receiver,
                            method: "call".to_string(),
                            method_range: None,
                            args: method_call.args,
                            type_arguments: method_call.type_arguments,
                            invocation_authority: method_call.invocation_authority,
                            range: method_call.range,
                        };
                        return self.compile_expr_want(Expr::MethodCall(Box::new(factory_call)), want_value);
                    }
                }
                if method_call.method == "write"
                    && !Self::needs_dynamic_pack(&method_call.args)
                    && method_call.args.len() == 1
                    && self.is_text_writer_write_call(method_call.range)
                    && let PackItem::Positional { expr, .. } = &method_call.args[0]
                    && let Some(template) = extract_interpolation_template(expr)
                {
                    let holes = template
                        .is_debug
                        .into_iter()
                        .zip(template.format_specs)
                        .map(|(is_dbg, spec)| {
                            let plan = if is_dbg {
                                crate::vm::console_intrinsic::ArgFormatDispatch::DynamicDebugFallback
                            } else {
                                crate::vm::console_intrinsic::ArgFormatDispatch::DynamicDisplayFallback
                            };
                            (plan, spec)
                        })
                        .collect();
                    let hole_exprs: Vec<Expr> = template.holes.into_iter().cloned().collect();
                    let spec = crate::vm::console_intrinsic::ExecutableIntrinsicSpec::WriteFused {
                        literals: template.literals.into_boxed_slice(),
                        holes,
                    };
                    let spec_index = self
                        .functions
                        .last_mut()
                        .expect("active compiler function")
                        .chunk
                        .executable_semantics
                        .add_console_intrinsic(spec, method_call.range)?;
                    self.compile_expr(method_call.object)?;
                    let arity = 1 + hole_exprs.len();
                    for hole_expr in hole_exprs {
                        self.compile_expr_want_inner(hole_expr, true)?;
                    }
                    self.emit(
                        Bytecode::InvokeIntrinsic {
                            spec: spec_index,
                            arity: arity as u8,
                        },
                        method_call.range,
                    );
                    return Ok(());
                }
                if matches!(method_call.method.as_str(), "call" | "new")
                    && let Expr::Var { value, .. } = &method_call.object
                    && self.compile_canonical_variant_constructor(value, &method_call.args, method_call.range)?
                {
                    return Ok(());
                }
                let is_invariant_guard = method_call.method == "invariantEnter" || method_call.method == "invariantExit";
                if method_call.method == "call"
                    && self.compile_family_application_call(method_call.object.clone(), method_call.args.clone(), method_call.range)?
                {
                    return Ok(());
                }
                if Self::needs_dynamic_pack(&method_call.args) && !matches!(&method_call.object, Expr::SuperVar { .. }) {
                    let method_call = *method_call;
                    return self.compile_dynamic_method_send(
                        method_call.object,
                        method_call.method,
                        method_call.args,
                        PackSendKind::Method,
                        PackAccess::Ordinary,
                        method_call.range,
                    );
                }
                // A `super.sel(args)` send lowers to `SuperSend`, never an
                // ordinary `Invoke` — and must be intercepted *before* the
                // sacred inliner, so a `super.ifTrue { … }` is a real dispatch
                // starting above the defining class, not an inlined fast path
                // keyed on the receiver's static type (U-INH §3.4).
                if matches!(&method_call.object, Expr::SuperVar { .. }) {
                    let mc = *method_call;
                    if let Some(plan) = self.pending_super_delegations.remove(&mc.range) {
                        return self.compile_primary_header_super_delegation(plan, mc.range);
                    }
                    let selected_constructor_initializer = self
                        .lowering()
                        .and_then(|lowering| lowering.constructor_super_initializers.get(&mc.range))
                        .cloned();
                    if Self::needs_dynamic_pack(&mc.args) {
                        self.current_class.ok_or(CompilerError::SuperOutsideMethod)?;
                        let base = selected_constructor_initializer
                            .as_ref()
                            .map(|initializer| match &initializer.selector.base {
                                telos_common::selector::SelectorBase::Named(name) => name.clone(),
                                telos_common::selector::SelectorBase::Subscript => mc.method.clone(),
                            })
                            .unwrap_or_else(|| mc.method.clone());
                        let receiver_slot = self.reserve_pack_scratch("$pack_receiver", mc.range)?;
                        self.emit_self(mc.range);
                        self.emit(Bytecode::SetLocal(receiver_slot), mc.range);
                        self.emit(Bytecode::Pop, mc.range);
                        let builder_slot = self.reserve_pack_scratch("$pack_builder", mc.range)?;
                        self.emit(Bytecode::NewArgumentPack, mc.range);
                        self.emit(Bytecode::SetLocal(builder_slot), mc.range);
                        self.emit(Bytecode::Pop, mc.range);
                        self.compile_dynamic_pack_items(builder_slot, mc.args)?;
                        let base_sym = self.vm.interner.intern(&base);
                        let base_idx = self.add_constant(Value::symbol(base_sym), mc.range)?;
                        self.emit(Bytecode::GetLocal(receiver_slot), mc.range);
                        self.emit(Bytecode::GetLocal(builder_slot), mc.range);
                        self.emit(Bytecode::SuperSendPack { base_name: base_idx }, mc.range);
                        self.attach_send_site_at_range(mc.range)?;
                        self.release_pack_scratch_from(receiver_slot, 2, mc.range);
                        return Ok(());
                    }
                    let argc = mc.args.len();
                    let labels = self.pack_labels(&mc.args)?;
                    // Constructor chaining uses the initializer selected and
                    // published by semantic analysis. Ordinary `super` sends
                    // keep their source selector.
                    let argc = checked_send_arity("super send", argc, mc.range)?;
                    let selector = if let Some(initializer) = selected_constructor_initializer {
                        initializer.selector.encode()
                    } else {
                        encode_selector(&mc.method, &labels, SignatureKind::Method(argc))
                    };
                    let selector_sym = self.vm.interner.intern(&selector);
                    return self.compile_super_send(selector_sym, mc.args, argc, mc.range);
                }

                // HOF first executable lane: an exact literal block receiver can
                // execute inline when semantic lowering nominates that exact block site
                // and the conservative specialization profile proves a fixed-arity,
                // capture-free expression body. The ordinary call remains the guarded
                // fallback, so this does not treat advisory target flow as open-world
                // execution authority.
                if !self.in_deopt_fallback()
                    && method_call.method == "call"
                    && method_call.args.iter().all(|arg| matches!(arg, PackItem::Positional { .. }))
                    && let Expr::Block(block) = &method_call.object
                    && let Some(candidate) = self
                        .lowering()
                        .and_then(|lowering| lowering.higher_order_call_candidates.get(&method_call.range))
                    && candidate.targets.len() == 1
                    && candidate.targets[0].range == block.range
                    && candidate.targets[0]
                        .specialization
                        .as_ref()
                        .is_some_and(|spec| usize::from(spec.fixed_arity) == method_call.args.len())
                {
                    let fallback = method_call.clone();
                    let block = (**block).clone();
                    let args = method_call.args.clone();
                    return self.compile_inline_literal_block_call(block, args, fallback, method_call.range);
                }

                // U5 Layer 1 (control-flow.md §3, ADR-0018): a sacred
                // selector sent with literal-block arguments compiles to a
                // guarded inline fast path instead of a plain send. Every
                // other call — including a sacred selector with a
                // *non*-literal block argument — falls through unchanged.
                let range = method_call.range;
                // Inside a sacred call's deopt-fallback copy, skip recognition
                // and take the ordinary-send arm below: the copy is cold, and
                // inlining within it is what makes nested conditionals cost
                // 2^depth to compile (perf-log F13).
                let recognized = if self.in_deopt_fallback() {
                    inliner::Recognition::Ordinary(method_call)
                } else {
                    inliner::recognize(method_call)
                };
                match recognized {
                    inliner::Recognition::Sacred(sacred) => {
                        // BD-U6-1 (ADR-0007, values-and-absence §3.5): a
                        // conditional's condition that is a syntactically
                        // detectable `Option` literal (`if (None) { … }`,
                        // `if (Some(x)) { … }`, `None and …`) is a compile
                        // error — `Option` has no truth value. General
                        // non-`Bool` conditions are a hard runtime type error
                        // via the branch opcode's `Bool` requirement.
                        if let Some(condition) = branch_condition_of(&sacred)
                            && is_option_literal(condition)
                        {
                            return Err(CompilerError::OptionTruthiness);
                        }
                        return self.compile_sacred_call_want(sacred, range, want_value);
                    }
                    inliner::Recognition::Ordinary(method_call) => {
                        if method_call.method == "call"
                            && let Some(factory) = self.lowering().and_then(|l| l.primary_header_calls.get(&method_call.range).cloned())
                            && !Self::needs_dynamic_pack(&method_call.args)
                        {
                            return self.compile_primary_header_method_call(
                                &factory,
                                method_call.object,
                                method_call.args,
                                method_call.range,
                                method_call.invocation_authority,
                            );
                        }
                        let receiver_class_sym = match &method_call.object {
                            Expr::Var { value, .. } => Some(self.vm.interner.intern(value)),
                            _ => None,
                        };

                        let arity = checked_send_arity("message send", method_call.args.len(), method_call.range)?;
                        let labels = self.pack_labels(&method_call.args)?;
                        let selector = encode_selector(&method_call.method, &labels, SignatureKind::Method(arity));
                        let selector_sym = self.vm.interner.intern(&selector);

                        let is_class_side = self.is_class_side_invocation(method_call.range, None);
                        self.compile_invocation_receiver(method_call.object, is_class_side)?;
                        for arg in method_call.args {
                            self.compile_pack_item(arg)?;
                        }
                        let selector_idx = self.add_constant(Value::symbol(selector_sym), method_call.range)?;
                        let is_conditional = self.lowering().and_then(|l| {
                            l.conditional_invocations
                                .iter()
                                .find(|(site, _)| {
                                    site.range == method_call.range && site.kind == crate::modules::semantic_lowering::LoweringSiteKind::ConditionalInvoke
                                })
                                .map(|(_, spec)| spec.clone())
                        });
                        if self.emit_existential_requirement_at_site_for_selector(arity, method_call.range, None, Some(selector.as_str()))?
                            || self.emit_trait_requirement_at_site_for_selector(arity, method_call.range, None, Some(selector.as_str()))?
                            || self.emit_trait_invoke_at_site_for_selector(arity, method_call.range, None, Some(selector.as_str()))?
                        {
                        } else if let Some(spec) = is_conditional {
                            let declaring_sym = self.vm.interner.intern(&spec.declaring_owner.name);
                            let declaring_module = self
                                .vm
                                .module_registry
                                .get(&spec.declaring_owner.module)
                                .map(|record| record.object)
                                .ok_or(CompilerError::MissingImplLoweringSemantics(method_call.range))?;
                            let declaring_module_idx = self.add_constant(Value::obj(declaring_module), method_call.range)?;
                            let declaring_name_idx = self.add_constant(Value::symbol(declaring_sym), method_call.range)?;
                            let fallback_method_obj = self.get_or_compile_conditional_method(&spec.callable)?;
                            let fallback_method_idx = self.add_constant(Value::obj(fallback_method_obj), method_call.range)?;
                            let recipe = spec
                                .call_environment_recipe
                                .ok_or(CompilerError::CallableReferenceNotLoweredYet(method_call.range))?;
                            let recipe_idx = self
                                .functions
                                .last_mut()
                                .unwrap()
                                .chunk
                                .executable_semantics
                                .add_call_environment_recipe(recipe, method_call.range)?;
                            let invocation = self.functions.last_mut().unwrap().chunk.executable_semantics.add_conditional_invocation(
                                ExecutableConditionalInvocation {
                                    selector: selector_idx,
                                    declaring_module: declaring_module_idx,
                                    declaring_name: declaring_name_idx,
                                    class_side: spec.side == telos_semantic::identity::DispatchSide::Class,
                                    fallback_method: fallback_method_idx,
                                    call_environment_recipe: recipe_idx,
                                },
                                method_call.range,
                            )?;
                            self.emit(Bytecode::InvokeConditional { arity, invocation }, method_call.range);
                        } else {
                            self.emit_invoke(arity, selector_idx, method_call.range, method_call.invocation_authority)?;
                        }
                    }
                }
            }
            Expr::AssociatedLookup(expr) => {
                self.compile_associated_lookup(&expr)?;
            }
            Expr::AssociatedInvoke(expr) => {
                let range = expr.range;
                let invocation_ip = self.compile_associated_invoke(&expr)?;
                self.attach_case_checked_call_at(invocation_ip, range)?;
            }
            Expr::CallableReference(expr) => {
                self.compile_callable_reference(&expr)?;
            }
            Expr::GetProperty(get_prop) => {
                if get_prop.property_range.is_some()
                    && let Some(prop_name @ ("size" | "positionalSize" | "labeledSize")) = get_prop.property.name()
                    && let Expr::Var { value: var_name, .. } = get_prop.object.as_ref()
                {
                    let var_sym = self.vm.interner.intern(var_name);
                    if let Some(&slot) = self.functions.last().and_then(|f| f.elided_rest_slots.get(&var_sym)) {
                        let op = match prop_name {
                            "size" => Bytecode::RestWindowCount(slot),
                            "positionalSize" => Bytecode::RestWindowPositionalCount(slot),
                            "labeledSize" => Bytecode::RestWindowLabeledCount(slot),
                            _ => unreachable!(),
                        };
                        self.emit(op, get_prop.range);
                        return Ok(());
                    }
                }
                if get_prop.property_range.is_some()
                    && let Some(AssociatedLoweringSpec::GetTupleSlot { labeled, index, owner }) = self.lowering().and_then(|lowering| {
                        lowering
                            .associated
                            .iter()
                            .find(|(site, _)| site.range == get_prop.range && site.kind == LoweringSiteKind::AssociatedLookup)
                            .map(|(_, spec)| spec.clone())
                    })
                {
                    self.compile_expr(get_prop.object)?;
                    let chunk = &mut self.functions.last_mut().unwrap().chunk;
                    if chunk.tuple_projection_owner.get_or_insert_with(|| owner.clone()) != &owner {
                        return Err(CompilerError::Message("conflicting Tuple projection owners".into()));
                    }
                    self.emit(Bytecode::GetTupleSlot { labeled, index }, get_prop.range);
                    return Ok(());
                }
                let interpolation_site = get_prop.interpolation_site;
                let carrier_site = interpolation_site.map_or_else(
                    || crate::modules::semantic_lowering::CallEnvironmentSite::source_range(get_prop.range),
                    crate::modules::semantic_lowering::CallEnvironmentSite::interpolation,
                );
                if self
                    .lowering()
                    .and_then(|lowering| lowering.runtime_type_form_operations.get(&carrier_site))
                    .is_some_and(|operation| matches!(operation, crate::modules::semantic_lowering::RuntimeTypeFormOperation::Hash))
                {
                    let get_prop = *get_prop;
                    self.compile_expr(get_prop.object)?;
                    self.emit(Bytecode::RuntimeTypeOp(crate::bytecode::RuntimeTypeOperation::Hash), get_prop.range);
                    return Ok(());
                }
                if let Some(carrier_op) = self.lowering().and_then(|l| l.runtime_test_carrier_ops.get(&carrier_site)).cloned()
                    && carrier_op.operation == telos_semantic::core_surface::RuntimeTestCarrierOperation::AsTest
                {
                    let get_prop = *get_prop;
                    self.compile_expr(get_prop.object)?;
                    let pool = &mut self.functions.last_mut().expect("active compiler function").chunk.executable_semantics;
                    let index = u16::try_from(pool.runtime_test_carriers.len()).map_err(|_| CompilerError::MissingTypeTestLowering(get_prop.range))?;
                    pool.runtime_test_carriers.push(carrier_op.spec);
                    self.emit(Bytecode::RuntimeTestAsTest { index }, get_prop.range);
                    return Ok(());
                }
                if let Some(spec) = self.resolved_invocation_spec(get_prop.range, interpolation_site) {
                    return self.emit_resolved_invocation(spec, get_prop.range);
                }
                // 1. Ephemeral direct projection from constructor
                if get_prop.property_range.is_some()
                    && let Some((shape, path)) = self
                        .functions
                        .last()
                        .and_then(|f| f.product_plan.ephemeral_projections.get(&get_prop.range).cloned())
                {
                    let head_slot = self.reserve_ephemeral_virtual_slots(shape.leaf_count, get_prop.range)?;
                    let mut curr: &Expr = &get_prop.object;
                    while let Expr::GetProperty(gp) = curr {
                        curr = &gp.object;
                    }
                    self.compile_virtual_constructor_into_slots(curr, &shape, head_slot, get_prop.range)?;
                    let crate::compiler::lib::product_opt::ProjectionPlan::Scalar(leaf_offset) = shape.plan_projection(&path) else {
                        return Err(CompilerError::Internal("ephemeral projection must resolve to a scalar leaf".into()));
                    };
                    self.emit(Bytecode::GetLocal(head_slot + leaf_offset), get_prop.range);
                    self.release_pack_scratch_from(head_slot, shape.leaf_count as usize, get_prop.range);
                    return Ok(());
                }

                // 2. Direct projection from active virtual product
                let mut path = Vec::new();
                let mut curr_expr: &Expr = &Expr::GetProperty(get_prop.clone());
                while let Expr::GetProperty(gp) = curr_expr {
                    if gp.property_range.is_none() {
                        break;
                    }
                    if let Some(lowering) = self.lowering() {
                        if let Some(AssociatedLoweringSpec::GetDataComponent { logical_index, .. }) = lowering
                            .associated
                            .iter()
                            .find(|(site, _)| site.range == gp.range && site.kind == LoweringSiteKind::AssociatedLookup)
                            .map(|(_, s)| s)
                        {
                            path.push(*logical_index);
                            curr_expr = &gp.object;
                            continue;
                        }
                    }
                    break;
                }

                if !path.is_empty() {
                    if let Expr::Var { value, .. } = curr_expr {
                        let name_sym = self.vm.interner.intern(value);
                        if let BareNameResolution::Local(slot) = self.resolve_bare_name(name_sym) {
                            if let Some(virtual_product) = self.active_virtual_product(slot).cloned() {
                                path.reverse();
                                self.emit_virtual_projection(&virtual_product, &path, get_prop.range)?;
                                return Ok(());
                            }
                        }
                    }
                }

                if get_prop.property_range.is_some()
                    && let Some(AssociatedLoweringSpec::GetDataComponent { logical_index, .. }) = self.lowering().and_then(|l| {
                        l.associated
                            .iter()
                            .find(|(site, _)| site.range == get_prop.range && site.kind == LoweringSiteKind::AssociatedLookup)
                            .map(|(_, spec)| spec.clone())
                    })
                {
                    let index = checked_product_slot(logical_index, get_prop.range)?;
                    self.compile_expr(get_prop.object)?;
                    self.emit(Bytecode::GetDataComponent(index), get_prop.range);
                    return Ok(());
                }
                if get_prop.property_range.is_some()
                    && let Some(AssociatedLoweringSpec::GetDataProductSlot { logical_index }) = self.lowering().and_then(|l| {
                        l.associated
                            .iter()
                            .find(|(site, _)| site.range == get_prop.range && site.kind == LoweringSiteKind::AssociatedLookup)
                            .map(|(_, spec)| spec.clone())
                    })
                {
                    let index = checked_product_slot(logical_index, get_prop.range)?;
                    self.compile_expr(get_prop.object)?;
                    self.emit(Bytecode::GetDataProductSlot(index), get_prop.range);
                    return Ok(());
                }
                let name = get_prop.property.name().ok_or(CompilerError::MissingDataLoweringSemantics(get_prop.range))?;
                self.check_bounded_property(name, &get_prop.object, get_prop.range)?;
                // `super.prop` is a zero-arg super send (U-INH §3.4); the
                // getter/no-arg selector is the bare property name, matching the
                // ordinary getter dispatch below.
                if matches!(&get_prop.object, Expr::SuperVar { .. }) {
                    let selector_sym = self.vm.interner.intern(name);
                    return self.compile_super_send(selector_sym, Vec::new(), 0, get_prop.range);
                }
                let is_class_side = self.is_class_side_invocation(get_prop.range, interpolation_site);
                self.compile_invocation_receiver(get_prop.object, is_class_side)?;
                let selector_sym = self.vm.interner.intern(name);
                let selector_idx = self.add_constant(Value::symbol(selector_sym), get_prop.range)?;
                if self.emit_existential_requirement_at_site_for_selector(0, get_prop.range, interpolation_site, Some(name))?
                    || self.emit_trait_requirement_at_site_for_selector(0, get_prop.range, interpolation_site, Some(name))?
                    || self.emit_trait_invoke_at_site_for_selector(0, get_prop.range, interpolation_site, Some(name))?
                {
                } else if !self.emit_proven_invoke_at_site(0, selector_idx, get_prop.range, interpolation_site)? {
                    let site = interpolation_site.map_or_else(
                        || crate::modules::semantic_lowering::CallEnvironmentSite::source_range(get_prop.range),
                        crate::modules::semantic_lowering::CallEnvironmentSite::interpolation,
                    );
                    self.emit_invoke_at_site(0, selector_idx, get_prop.range, InvocationAuthority::Ordinary, site)?;
                }
            }
            Expr::SetProperty(set_prop) => {
                if let Some(spec) = self.resolved_invocation_spec(set_prop.range, None) {
                    self.compile_expr(set_prop.value)?;
                    self.emit_resolved_invocation(spec, set_prop.range)?;
                    self.emit(Bytecode::Pop, set_prop.range);
                    self.emit(Bytecode::Nil, set_prop.range);
                    return Ok(());
                }
                self.compile_expr(set_prop.object)?;
                self.compile_expr(set_prop.value)?;
                let selector = make_signature(&set_prop.property, SignatureKind::Setter);
                let selector_sym = self.vm.interner.intern(&selector);
                let selector_idx = self.add_constant(Value::symbol(selector_sym), set_prop.range)?;
                if self.emit_existential_requirement_at_site_for_selector(1, set_prop.range, None, Some(selector.as_str()))?
                    || self.emit_trait_requirement_at_site_for_selector(1, set_prop.range, None, Some(selector.as_str()))?
                    || self.emit_trait_invoke_at_site_for_selector(1, set_prop.range, None, Some(selector.as_str()))?
                {
                } else {
                    self.emit_invoke(1, selector_idx, set_prop.range, InvocationAuthority::Ordinary)?;
                }
            }
            Expr::Index(ix) => {
                let ix = *ix;
                if ix.args.len() == 1
                    && let Expr::Var { value: var_name, .. } = ix.object.as_ref()
                {
                    let var_sym = self.vm.interner.intern(var_name);
                    if let Some(&slot) = self.functions.last().and_then(|f| f.elided_rest_slots.get(&var_sym))
                        && let Some(op_kind) = super::product_opt::rest_window_index_kind(&ix.args[0])
                    {
                        self.compile_pack_item(ix.args.into_iter().next().unwrap())?;
                        let op = match op_kind {
                            super::product_opt::RestWindowIndexKind::Int => Bytecode::RestWindowAt(slot),
                            super::product_opt::RestWindowIndexKind::Symbol => Bytecode::RestWindowLookup(slot),
                        };
                        self.emit(op, ix.range);
                        return Ok(());
                    }
                }
                if let Some(spec) = self.resolved_invocation_spec(ix.range, None) {
                    for arg in ix.args {
                        self.compile_pack_item(arg)?;
                    }
                    return self.emit_resolved_invocation(spec, ix.range);
                }
                if Self::needs_dynamic_pack(&ix.args) {
                    return self.compile_dynamic_method_send(ix.object, String::new(), ix.args, PackSendKind::SubscriptGet, PackAccess::Ordinary, ix.range);
                }
                let argc = checked_send_arity("subscript read", ix.args.len(), ix.range)?;
                let labels = self.pack_labels(&ix.args)?;
                self.compile_expr(ix.object)?;
                for arg in ix.args {
                    self.compile_pack_item(arg)?;
                }
                let selector = encode_selector("", &labels, SignatureKind::SubscriptGet(argc));
                let sym = self.vm.interner.intern(&selector);
                let idx = self.add_constant(Value::symbol(sym), ix.range)?;
                if self.emit_existential_requirement_at_site_for_selector(argc, ix.range, None, Some(selector.as_str()))?
                    || self.emit_trait_requirement_at_site_for_selector(argc, ix.range, None, Some(selector.as_str()))?
                    || self.emit_trait_invoke_at_site_for_selector(argc, ix.range, None, Some(selector.as_str()))?
                {
                } else {
                    self.emit_invoke(argc, idx, ix.range, InvocationAuthority::Ordinary)?;
                }
            }
            Expr::SetIndex(six) => {
                let six = *six;
                if let Some(spec) = self.resolved_invocation_spec(six.range, None) {
                    for arg in six.args {
                        self.compile_pack_item(arg)?;
                    }
                    self.compile_expr(six.value)?;
                    self.emit_resolved_invocation(spec, six.range)?;
                    self.emit(Bytecode::Pop, six.range);
                    self.emit(Bytecode::Nil, six.range);
                    return Ok(());
                }
                if Self::needs_dynamic_pack(&six.args) {
                    let receiver_slot = self.reserve_pack_scratch("$pack_receiver", six.range)?;
                    self.compile_expr(six.object)?;
                    self.emit(Bytecode::SetLocal(receiver_slot), six.range);
                    self.emit(Bytecode::Pop, six.range);
                    let builder_slot = self.reserve_pack_scratch("$pack_builder", six.range)?;
                    self.emit(Bytecode::NewArgumentPack, six.range);
                    self.emit(Bytecode::SetLocal(builder_slot), six.range);
                    self.emit(Bytecode::Pop, six.range);
                    self.compile_dynamic_pack_items(builder_slot, six.args)?;
                    let rhs_slot = self.reserve_pack_scratch("$setindex_rhs", six.range)?;
                    self.compile_expr(six.value)?;
                    self.emit(Bytecode::SetLocal(rhs_slot), six.range);
                    self.emit(Bytecode::Pop, six.range);
                    let base = self.vm.interner.intern("");
                    let base_idx = self.add_constant(Value::symbol(base), six.range)?;
                    self.emit(Bytecode::GetLocal(receiver_slot), six.range);
                    self.emit(Bytecode::GetLocal(builder_slot), six.range);
                    self.emit(Bytecode::GetLocal(rhs_slot), six.range);
                    self.emit(
                        Bytecode::InvokeSubscriptSetPack {
                            base_name: base_idx,
                            access: PackAccess::Ordinary,
                        },
                        six.range,
                    );
                    self.attach_send_site_at_range(six.range)?;
                    self.emit(Bytecode::Pop, six.range);
                    self.emit(Bytecode::GetLocal(rhs_slot), six.range);
                    self.release_pack_scratch_from(receiver_slot, 3, six.range);
                    return Ok(());
                }
                let labels = self.pack_labels(&six.args)?;
                let index_argc = checked_send_arity("subscript write index", six.args.len(), six.range)?;
                let invoke_argc = checked_send_arity("subscript write", six.args.len() + 1, six.range)?;

                // 1. Reserve hidden slot (push placeholder)
                let scratch_sym = self.fresh_scratch_symbol("$setindex_rhs");
                self.add_local(scratch_sym, true)?;
                let slot = (self.functions.last().unwrap().num_locals - 1) as u16;
                self.emit(Bytecode::Nil, six.range);

                // 2. Compile receiver
                self.compile_expr(six.object)?;

                // 3. Compile subscript arguments in lexical order
                for arg in six.args {
                    self.compile_pack_item(arg)?;
                }

                // 4. Compile RHS
                self.compile_expr(six.value)?;

                // 5. Copy RHS into hidden slot using SetLocal
                self.emit(Bytecode::SetLocal(slot), six.range);

                // 6. Invoke setter
                let selector = encode_selector("", &labels, SignatureKind::SubscriptSet(index_argc));
                let sym = self.vm.interner.intern(&selector);
                let idx = self.add_constant(Value::symbol(sym), six.range)?;
                if self.emit_existential_requirement_at_site_for_selector(invoke_argc, six.range, None, Some(selector.as_str()))?
                    || self.emit_trait_requirement_at_site_for_selector(invoke_argc, six.range, None, Some(selector.as_str()))?
                    || self.emit_trait_invoke_at_site_for_selector(invoke_argc, six.range, None, Some(selector.as_str()))?
                {
                } else {
                    self.emit_invoke(invoke_argc, idx, six.range, InvocationAuthority::Ordinary)?;
                }

                // 7. Pop setter result
                self.emit(Bytecode::Pop, six.range);

                // 8. Remove compiler-local metadata without emitting Pop
                let func = self.functions.last_mut().unwrap();
                func.locals.pop();
                func.num_locals -= 1;
            }
            Expr::Range(range) => {
                let range = *range;
                let has_lower = range.lower.is_some();
                let has_upper = range.upper.is_some();
                if let Some(lower) = range.lower {
                    self.compile_expr(lower)?;
                }
                if let Some(upper) = range.upper {
                    self.compile_expr(upper)?;
                }
                self.emit(
                    Bytecode::BuildRange {
                        has_lower,
                        has_upper,
                        upper_inclusive: range.upper_inclusive,
                    },
                    range.range,
                );
            }
            Expr::Int { digits, radix, range } => {
                let val = if radix == 10 {
                    if let Ok(i) = digits.parse::<i64>() {
                        Value::int(i)
                    } else if let Some(big) = num_bigint::BigInt::parse_bytes(digits.as_bytes(), 10) {
                        let obj = self.vm.heap.alloc(crate::heap::Object::LargeInt(big));
                        Value::obj(obj)
                    } else {
                        return Err(CompilerError::Message(format!("Invalid integer literal: {digits}")));
                    }
                } else {
                    if let Ok(i) = i64::from_str_radix(&digits, radix) {
                        Value::int(i)
                    } else if let Some(big) = num_bigint::BigInt::parse_bytes(digits.as_bytes(), radix) {
                        let obj = self.vm.heap.alloc(crate::heap::Object::LargeInt(big));
                        Value::obj(obj)
                    } else {
                        return Err(CompilerError::Message(format!("Invalid radix integer literal: {digits}")));
                    }
                };
                let idx = self.add_constant(val, range)?;
                self.emit(Bytecode::Constant(idx), range);
            }
            Expr::Float { value, range } => {
                let idx = self.add_constant(Value::float(value), range)?;
                self.emit(Bytecode::Constant(idx), range);
            }
            Expr::Imaginary { range, .. } => {
                return Err(CompilerError::Message(format!(
                    "imaginary literal lowering requires semantic algebra realization ({range:?})"
                )));
            }
            Expr::String { value, range } => {
                let string_obj = self.vm.alloc_string_value(value);
                let idx = self.add_constant(string_obj, range)?;
                self.emit(Bytecode::Constant(idx), range);
            }
            Expr::Char { value, range } => {
                let idx = self.add_constant(Value::char(value), range)?;
                self.emit(Bytecode::Constant(idx), range);
            }
            Expr::Boolean { value, range } => {
                if value {
                    self.emit(Bytecode::True, range);
                } else {
                    self.emit(Bytecode::False, range);
                }
            }
            Expr::Symbol(symbol_expr) => {
                let range = symbol_expr.range;
                // Both symbol shapes intern to a `Value::Symbol` constant
                // (selectors.md §2). A selector symbol is canonicalized
                // through `encode_selector` — the same routine method
                // definitions use — so `#move(_,to)` interns to the *same*
                // `Symbol` as the selector a `move(_,to:)` method definition
                // registers (ADR-0012).
                let canonical = match symbol_expr.kind {
                    SymbolLiteralKind::Pattern(pattern) => {
                        let normalized = SelectorSpecSyntax::Pattern(pattern)
                            .normalize()
                            .map_err(|error| CompilerError::Message(format!("invalid selector pattern: {error}")))?;
                        let NormalizedSelectorSpec::Pattern(pattern) = normalized else {
                            unreachable!("pattern syntax normalized to exact selector")
                        };
                        pattern.encode()
                    }
                    kind => telos_ast::selector::exact_symbol_spelling(&kind)
                        .map_err(|error| CompilerError::Message(format!("invalid exact Symbol at {range:?}: {error}")))?,
                };
                let sym = self.vm.interner.intern(&canonical);
                let idx = self.add_constant(Value::symbol(sym), range)?;
                self.emit(Bytecode::Constant(idx), range);
            }
            Expr::TupleLiteral(tuple_expr) => {
                let tuple_expr = *tuple_expr;
                if tuple_expr.entries.is_empty() {
                    let idx = self.add_constant(Value::unit(), tuple_expr.range)?;
                    self.emit(Bytecode::Constant(idx), tuple_expr.range);
                    return Ok(());
                }
                let checked_tuple = self
                    .lowering()
                    .and_then(|lowering| lowering.tuple_constructions.get(&tuple_expr.range))
                    .cloned()
                    .ok_or_else(|| CompilerError::Message(format!("missing checked Tuple construction authority at {:?}", tuple_expr.range)))?;
                if checked_tuple.source_range != tuple_expr.range || checked_tuple.contributions.len() != tuple_expr.entries.len() {
                    return Err(CompilerError::Message(format!(
                        "stale checked Tuple construction authority at {:?}",
                        tuple_expr.range
                    )));
                }
                if let Some(spec) = self.lowering().and_then(|lowering| lowering.anonymous_products.get(&tuple_expr.range)).cloned() {
                    let spec_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_anonymous_product_spec(spec, tuple_expr.range)?;
                    for entry in &tuple_expr.entries {
                        match entry {
                            TupleLiteralEntry::Positional { expr, .. } | TupleLiteralEntry::Labeled { value: expr, .. } => self.compile_expr(expr.clone())?,
                            TupleLiteralEntry::Expand { .. } => unreachable!("static tuple spec cannot contain expansion"),
                        }
                    }
                    self.emit(Bytecode::BuildStaticTuple { spec: spec_idx }, tuple_expr.range);
                    return Ok(());
                }
                let dynamic = checked_tuple.contributions.iter().any(|contribution| {
                    matches!(
                        contribution,
                        telos_semantic::checker::TupleConstructionContribution::Expand { .. }
                            | telos_semantic::checker::TupleConstructionContribution::Labeled {
                                label: telos_semantic::checker::TupleConstructionLabelEvidence::Runtime { .. }
                                    | telos_semantic::checker::TupleConstructionLabelEvidence::Exact { key_expression: Some(_), .. },
                                ..
                            }
                    )
                });
                if dynamic {
                    let builder_slot = self.reserve_pack_scratch("$tuple_pack_builder", tuple_expr.range)?;
                    self.emit(Bytecode::NewTuplePack, tuple_expr.range);
                    self.emit(Bytecode::SetLocal(builder_slot), tuple_expr.range);
                    self.emit(Bytecode::Pop, tuple_expr.range);
                    for (entry, contribution) in tuple_expr.entries.into_iter().zip(checked_tuple.contributions.iter()) {
                        match (entry, contribution) {
                            (TupleLiteralEntry::Positional { expr, range }, telos_semantic::checker::TupleConstructionContribution::Positional { .. }) => {
                                self.compile_expr(expr)?;
                                self.emit(Bytecode::GetLocal(builder_slot), range);
                                self.emit(Bytecode::PackPushPositional, range);
                            }
                            (
                                TupleLiteralEntry::Labeled {
                                    label: ProductLabel::Static { .. },
                                    value,
                                    range,
                                },
                                telos_semantic::checker::TupleConstructionContribution::Labeled {
                                    label: telos_semantic::checker::TupleConstructionLabelEvidence::Exact { symbol, key_expression: None },
                                    ..
                                },
                            ) => {
                                let sym = self.vm.interner.intern(symbol.as_ref());
                                let idx = self.add_constant(Value::symbol(sym), range)?;
                                self.emit(Bytecode::GetLocal(builder_slot), range);
                                self.emit(Bytecode::PackReserveStaticLabel(idx), range);
                                self.compile_expr(value)?;
                                self.emit(Bytecode::GetLocal(builder_slot), range);
                                self.emit(Bytecode::PackFillReservedLabel, range);
                            }
                            (
                                TupleLiteralEntry::Labeled {
                                    label: ProductLabel::Computed { expr, .. },
                                    value,
                                    range,
                                },
                                telos_semantic::checker::TupleConstructionContribution::Labeled {
                                    label:
                                        telos_semantic::checker::TupleConstructionLabelEvidence::Runtime { .. }
                                        | telos_semantic::checker::TupleConstructionLabelEvidence::Exact { key_expression: Some(_), .. },
                                    ..
                                },
                            ) => {
                                // The key executes before payload reservation/fill exactly as checked.
                                self.compile_expr(*expr)?;
                                self.emit(Bytecode::GetLocal(builder_slot), range);
                                self.emit(Bytecode::PackReserveComputedLabel, range);
                                self.compile_expr(value)?;
                                self.emit(Bytecode::GetLocal(builder_slot), range);
                                self.emit(Bytecode::PackFillReservedLabel, range);
                            }
                            (
                                TupleLiteralEntry::Expand { mode, expr, range },
                                telos_semantic::checker::TupleConstructionContribution::Expand { mode: checked_mode, .. },
                            ) if mode == *checked_mode => match mode {
                                telos_ast::ast::ExpansionMode::Positional => {
                                    self.compile_positional_expansion(PositionalExpansionTarget::ArgumentPack { builder_slot }, expr, range)?;
                                }
                                telos_ast::ast::ExpansionMode::Labeled => {
                                    self.compile_expr(expr)?;
                                    self.emit(Bytecode::GetLocal(builder_slot), range);
                                    self.emit(Bytecode::PackExpandLabels, range);
                                }
                                telos_ast::ast::ExpansionMode::Complete => {
                                    self.compile_expr(expr)?;
                                    self.emit(Bytecode::GetLocal(builder_slot), range);
                                    self.emit(Bytecode::PackExpandComplete, range);
                                }
                            },
                            _ => {
                                return Err(CompilerError::Message(format!(
                                    "Tuple AST no longer matches checked construction authority at {:?}",
                                    tuple_expr.range
                                )));
                            }
                        }
                    }
                    self.emit(Bytecode::GetLocal(builder_slot), tuple_expr.range);
                    self.emit(Bytecode::FinishTuplePack, tuple_expr.range);
                    self.release_pack_scratch_from(builder_slot, 1, tuple_expr.range);
                    return Ok(());
                }
                let positional_count = checked_tuple
                    .contributions
                    .iter()
                    .filter(|contribution| matches!(contribution, telos_semantic::checker::TupleConstructionContribution::Positional { .. }))
                    .count();
                let labeled_count = checked_tuple.contributions.len() - positional_count;
                let positional = checked_product_count("Tuple positional lane", positional_count, tuple_expr.range)?;
                let labeled = checked_product_count("Tuple labeled lane", labeled_count, tuple_expr.range)?;
                for (entry, contribution) in tuple_expr.entries.into_iter().zip(checked_tuple.contributions.iter()) {
                    match (entry, contribution) {
                        (TupleLiteralEntry::Positional { expr, .. }, telos_semantic::checker::TupleConstructionContribution::Positional { .. }) => {
                            self.compile_expr(expr)?
                        }
                        (
                            TupleLiteralEntry::Labeled { value, range, .. },
                            telos_semantic::checker::TupleConstructionContribution::Labeled {
                                label: telos_semantic::checker::TupleConstructionLabelEvidence::Exact { symbol, key_expression: None },
                                ..
                            },
                        ) => {
                            let sym = self.vm.interner.intern(symbol.as_ref());
                            let idx = self.add_constant(Value::symbol(sym), range)?;
                            self.emit(Bytecode::Constant(idx), range);
                            self.compile_expr(value)?;
                        }
                        _ => {
                            return Err(CompilerError::Message(format!(
                                "non-dynamic Tuple plan contains dynamic contribution at {:?}",
                                tuple_expr.range
                            )));
                        }
                    }
                }
                self.emit(Bytecode::BuildTuple { positional, labeled }, tuple_expr.range);
            }
            Expr::RecordLiteral(record_expr) => {
                let record_expr = *record_expr;
                if record_expr.entries.is_empty() {
                    let idx = self.add_constant(Value::empty_record(), record_expr.range)?;
                    self.emit(Bytecode::Constant(idx), record_expr.range);
                    return Ok(());
                }
                if let Some(spec) = self
                    .lowering()
                    .and_then(|lowering| lowering.anonymous_products.get(&record_expr.range))
                    .cloned()
                {
                    let spec_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_anonymous_product_spec(spec, record_expr.range)?;
                    for entry in &record_expr.entries {
                        match entry {
                            RecordLiteralEntry::Field(field) => self.compile_expr(field.value.clone())?,
                            RecordLiteralEntry::Expansion { .. } => unreachable!("static record spec cannot contain expansion"),
                        }
                    }
                    self.emit(Bytecode::BuildStaticRecord { spec: spec_idx }, record_expr.range);
                    return Ok(());
                }

                let needs_builder = record_expr.entries.iter().any(|entry| match entry {
                    RecordLiteralEntry::Expansion { .. } => true,
                    RecordLiteralEntry::Field(field) => matches!(field.label, ProductLabel::Computed { .. }),
                });
                if !needs_builder {
                    let mut seen = std::collections::HashSet::new();
                    let fields = checked_product_count("Record", record_expr.entries.len(), record_expr.range)?;
                    for entry in record_expr.entries {
                        let RecordLiteralEntry::Field(field) = entry else {
                            unreachable!("static Record literal cannot contain expansion");
                        };
                        let telos_ast::ast::RecordLiteralField { label, value, range } = field;
                        self.compile_record_field_key(label, &mut seen, range)?;
                        self.compile_expr(value)?;
                    }
                    self.emit(Bytecode::BuildRecord { fields }, record_expr.range);
                    return Ok(());
                }

                let builder_slot = self.reserve_pack_scratch("$record_literal_builder", record_expr.range)?;
                self.emit(Bytecode::NewRecordLiteralBuilder, record_expr.range);
                self.emit(Bytecode::SetLocal(builder_slot), record_expr.range);
                self.emit(Bytecode::Pop, record_expr.range);
                let mut seen = std::collections::HashSet::new();
                for entry in record_expr.entries {
                    match entry {
                        RecordLiteralEntry::Field(field) => {
                            let telos_ast::ast::RecordLiteralField { label, value, range } = field;
                            // Keep builder below label/value so the append opcode
                            // can consume `builder | label | value` after the
                            // label's required-before-value evaluation.
                            self.emit(Bytecode::GetLocal(builder_slot), range);
                            self.compile_record_field_key(label, &mut seen, range)?;
                            self.emit(Bytecode::RecordLiteralCheckKey, range);
                            self.compile_expr(value)?;
                            self.emit(Bytecode::RecordLiteralAppend, range);
                        }
                        RecordLiteralEntry::Expansion { expr, range } => {
                            self.emit(Bytecode::GetLocal(builder_slot), range);
                            self.compile_expr(expr)?;
                            self.emit(Bytecode::RecordLiteralExpandLabels, range);
                        }
                    }
                }
                self.emit(Bytecode::GetLocal(builder_slot), record_expr.range);
                self.emit(Bytecode::FinishRecordLiteral, record_expr.range);
                self.release_pack_scratch_from(builder_slot, 1, record_expr.range);
            }
            Expr::MapLiteral(map_expr) => {
                let map_expr = *map_expr;
                let mut static_symbols = std::collections::HashSet::new();
                self.emit(Bytecode::BeginMapLiteral, map_expr.range);
                for entry in map_expr.entries {
                    match entry {
                        MapLiteralEntry::Association { key, value, range } => {
                            match key {
                                MapLiteralKey::BareSymbol { name, range } => {
                                    if !static_symbols.insert(name.clone()) {
                                        return Err(CompilerError::Message(format!("duplicate Map literal key `#{name}`")));
                                    }
                                    let symbol = self.vm.interner.intern(&name);
                                    let idx = self.add_constant(Value::symbol(symbol), range)?;
                                    self.emit(Bytecode::Constant(idx), range);
                                }
                                MapLiteralKey::Computed { expr, .. } => {
                                    if let Expr::Symbol(symbol_expr) = &expr
                                        && let SymbolLiteralKind::Name(name) = &symbol_expr.kind
                                        && !static_symbols.insert(name.clone())
                                    {
                                        return Err(CompilerError::Message(format!("duplicate Map literal key `#{name}`")));
                                    }
                                    self.compile_expr(expr)?;
                                }
                            }
                            self.compile_expr(value)?;
                            self.emit(Bytecode::MapLiteralInsertUnique, range);
                        }
                        MapLiteralEntry::Expansion { expr, range } => {
                            self.compile_expr(expr)?;
                            self.emit(Bytecode::MapLiteralExpandLabels, range);
                        }
                    }
                }
                self.emit(Bytecode::FinishMapLiteral, map_expr.range);
            }
            Expr::SetLiteral(set_expr) => {
                let set_expr = *set_expr;
                self.emit(Bytecode::BeginSetLiteral, set_expr.range);
                for entry in set_expr.entries {
                    match entry {
                        SetLiteralEntry::Element { expr, range } => {
                            self.compile_expr(expr)?;
                            self.emit(Bytecode::SetLiteralAdd, range);
                        }
                        SetLiteralEntry::Expansion { .. } => {
                            return Err(CompilerError::Message("Set literal `*` expansion is pending Spec F".to_string()));
                        }
                    }
                }
                self.emit(Bytecode::FinishSetLiteral, set_expr.range);
            }
            Expr::BracketLiteral(list_expr) => {
                let lowering_available = self.lowering().is_some();
                let checked_spec = if let Some(lowering) = self.lowering() {
                    let spec = lowering.sequence_literals.get(&list_expr.range).cloned();
                    if spec.is_none() {
                        for element in &list_expr.elements {
                            if let BracketLiteralElement::Expansion { expr, range } = element
                                && lowering.known_invalid_positional_expansions.contains_key(range)
                            {
                                self.check_bounded_expansion(expr, *range)?;
                            }
                        }
                    }
                    Some(spec.ok_or(CompilerError::MissingSequenceLiteralLowering(list_expr.range))?)
                } else {
                    None
                };
                let family = if let Some(spec) = &checked_spec {
                    spec.family
                } else if !lowering_available && list_expr.head.as_ref().is_some_and(|head| head.arguments.len() == 1) {
                    telos_semantic::checker::SequenceLiteralFamily::Array
                } else {
                    return Err(CompilerError::MissingSequenceLiteralLowering(list_expr.range));
                };

                let list_expr = *list_expr;
                let range = list_expr.range;
                let exact_type = checked_spec.as_ref().and_then(|spec| spec.exact_type);
                match family {
                    telos_semantic::checker::SequenceLiteralFamily::List => {
                        let dynamic = list_expr
                            .elements
                            .iter()
                            .any(|element| matches!(element, BracketLiteralElement::Expansion { .. }));
                        if !dynamic {
                            let count = list_expr.elements.len();
                            if count > u16::MAX as usize {
                                return Err(CompilerError::Message("List literal elements exceed maximum count".to_string()));
                            }
                            for element in list_expr.elements {
                                let BracketLiteralElement::Element { expr, .. } = element else {
                                    unreachable!("static List literal cannot contain expansion");
                                };
                                self.compile_expr(expr)?;
                            }
                            self.emit(Bytecode::BuildList(count as u16), range);
                        } else {
                            let list_slot = self.reserve_pack_scratch("$list_literal_builder", range)?;
                            self.emit(Bytecode::BeginListLiteral, range);
                            self.emit(Bytecode::SetLocal(list_slot), range);
                            self.emit(Bytecode::Pop, range);
                            let target = PositionalExpansionTarget::ListLiteral { list_slot };
                            for element in list_expr.elements {
                                let elem_range = match &element {
                                    BracketLiteralElement::Element { range, .. } | BracketLiteralElement::Expansion { range, .. } => *range,
                                };
                                match element {
                                    BracketLiteralElement::Element { expr, .. } => {
                                        self.emit_positional_target_before_value(target, elem_range);
                                        self.compile_expr(expr)?;
                                        self.emit_positional_target_append(target, elem_range);
                                    }
                                    BracketLiteralElement::Expansion { expr, range } => {
                                        self.compile_positional_expansion(target, expr, range)?;
                                    }
                                }
                            }
                            self.emit(Bytecode::GetLocal(list_slot), range);
                            self.emit(Bytecode::FinishListLiteral, range);
                            self.release_pack_scratch_from(list_slot, 1, range);
                        }
                    }
                    telos_semantic::checker::SequenceLiteralFamily::Array => {
                        let dynamic = list_expr
                            .elements
                            .iter()
                            .any(|element| matches!(element, BracketLiteralElement::Expansion { .. }));
                        if !dynamic {
                            let count = list_expr.elements.len();
                            if count > u16::MAX as usize {
                                return Err(CompilerError::Message("Array literal elements exceed maximum count".to_string()));
                            }
                            for element in list_expr.elements {
                                let BracketLiteralElement::Element { expr, .. } = element else {
                                    unreachable!("static Array literal cannot contain expansion");
                                };
                                self.compile_expr(expr)?;
                            }
                            self.emit(Bytecode::BuildArray(count as u16), range);
                        } else {
                            let array_slot = self.reserve_pack_scratch("$array_literal_builder", range)?;
                            self.emit(Bytecode::BeginArrayLiteral, range);
                            self.emit(Bytecode::SetLocal(array_slot), range);
                            self.emit(Bytecode::Pop, range);
                            let target = PositionalExpansionTarget::ArrayLiteral { array_slot };
                            for element in list_expr.elements {
                                let elem_range = match &element {
                                    BracketLiteralElement::Element { range, .. } | BracketLiteralElement::Expansion { range, .. } => *range,
                                };
                                match element {
                                    BracketLiteralElement::Element { expr, .. } => {
                                        self.emit_positional_target_before_value(target, elem_range);
                                        self.compile_expr(expr)?;
                                        self.emit_positional_target_append(target, elem_range);
                                    }
                                    BracketLiteralElement::Expansion { expr, range } => {
                                        self.compile_positional_expansion(target, expr, range)?;
                                    }
                                }
                            }
                            self.emit(Bytecode::GetLocal(array_slot), range);
                            self.emit(Bytecode::FinishArrayLiteral, range);
                            self.release_pack_scratch_from(array_slot, 1, range);
                        }
                    }
                    telos_semantic::checker::SequenceLiteralFamily::Vector => {
                        let spec = checked_spec.ok_or(CompilerError::MissingSequenceLiteralLowering(range))?;
                        if let telos_semantic::checker::SequenceConstructionPlan::VectorIdentitySpread { source_range, extent } = spec.construction {
                            if spec.extent != Some(extent)
                                || !matches!(spec.exact_expansions.get(&source_range),
                                Some(telos_semantic::checker::SequenceExpansionResolution::VectorStorage { extent: source_extent }) if *source_extent == extent)
                            {
                                return Err(CompilerError::Message("inconsistent checked Vector identity spread proof".into()));
                            }
                            let [BracketLiteralElement::Expansion { expr, range: spread_range }] = list_expr.elements.as_slice() else {
                                return Err(CompilerError::Message("Vector identity proof requires a lone spread".into()));
                            };
                            if *spread_range != source_range {
                                return Err(CompilerError::Message("Vector identity spread proof has incorrect source site".into()));
                            }
                            self.compile_expr(expr.clone())?;
                            self.emit(Bytecode::CopyVector, range);
                        } else {
                            let expected_extent = spec
                                .expected_extent
                                .ok_or_else(|| CompilerError::Message("Vector construction requires a concrete host-addressable checked extent".into()))?;
                            let mut emitted_fixed = false;
                            if let telos_semantic::checker::SequenceConstructionPlan::Fixed { element_count } = spec.construction {
                                if usize::try_from(expected_extent).ok() != Some(element_count) || element_count != list_expr.elements.len() {
                                    return Err(CompilerError::Message("checked Vector extent and operand count disagree".into()));
                                }
                                if let Ok(count) = u16::try_from(element_count) {
                                    for element in &list_expr.elements {
                                        let BracketLiteralElement::Element { expr, .. } = element else {
                                            return Err(CompilerError::Message("fixed Vector construction contains expansion".into()));
                                        };
                                        self.compile_expr(expr.clone())?;
                                    }
                                    self.emit(Bytecode::BuildVector(count), range);
                                    emitted_fixed = true;
                                }
                            }
                            if !emitted_fixed {
                                let builder_slot = self.reserve_pack_scratch("$vector_literal_builder", range)?;
                                self.emit(Bytecode::BeginVectorLiteral, range);
                                self.emit(Bytecode::SetLocal(builder_slot), range);
                                self.emit(Bytecode::Pop, range);
                                for element in list_expr.elements {
                                    self.emit(Bytecode::GetLocal(builder_slot), range);
                                    match element {
                                        BracketLiteralElement::Element { expr, range } => {
                                            self.compile_expr(expr)?;
                                            self.emit(Bytecode::ArrayLiteralAppend, range);
                                        }
                                        BracketLiteralElement::Expansion { expr, range } => {
                                            let expansion = spec.exact_expansions.get(&range).ok_or(CompilerError::MissingSequenceLiteralLowering(range))?;
                                            let expected = *spec.exact_expansion_counts.get(&range).ok_or_else(|| {
                                                CompilerError::Message("exact Vector spread requires a concrete host-addressable cardinality".into())
                                            })?;
                                            self.compile_expr(expr)?;
                                            self.emit(
                                                Bytecode::VectorExpandExactPositionals {
                                                    vector: matches!(expansion, telos_semantic::checker::SequenceExpansionResolution::VectorStorage { .. }),
                                                    expected,
                                                },
                                                range,
                                            );
                                        }
                                    }
                                    self.emit(Bytecode::Pop, range);
                                }
                                self.emit(Bytecode::GetLocal(builder_slot), range);
                                self.emit(Bytecode::FinishVectorLiteral(expected_extent), range);
                                self.release_pack_scratch_from(builder_slot, 1, range);
                            }
                        }
                    }
                }
                if let Some(recipe) = exact_type {
                    self.emit_retain_runtime_type(recipe, range)?;
                }
            }
            Expr::Var { value, range } => {
                if let Some(spec) = self.resolved_invocation_spec(range, None) {
                    return self.emit_resolved_invocation(spec, range);
                }
                if self.lowering().is_some_and(|lowering| {
                    lowering
                        .associated
                        .keys()
                        .any(|site| site.range == range && site.kind == LoweringSiteKind::AssociatedLookup)
                }) {
                    return self.compile_associated_lookup_at(range);
                }
                if value == "nil" {
                    return Err(CompilerError::UndefinedVariable(value.clone()));
                }
                if let Some(spec) = self.lowering().and_then(|l| l.type_form_values.get(&range)).cloned() {
                    match spec {
                        crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ClassObject { declaration } => {
                            self.emit_declaration_class_reference(&declaration, range)?;
                            return Ok(());
                        }
                        crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ReifiedApplication { declaration, recipe } => {
                            if self.is_class_side_receiver {
                                self.emit_declaration_class_reference(&declaration, range)?;
                            } else {
                                self.emit_reified_type_form(recipe.ok_or(CompilerError::StaticTypeFormHasNoRuntimeValue { range })?, range)?;
                            }
                            return Ok(());
                        }
                        crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::StaticValueParameter { parameter } => {
                            let index = self
                                .functions
                                .last_mut()
                                .expect("compiler always has an active function")
                                .chunk
                                .executable_semantics
                                .add_type_parameter_class_receiver(parameter, range)?;
                            self.emit(Bytecode::LoadTypeParameterClass(index), range);
                            return Ok(());
                        }
                        crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::TypeParameter { parameter, recipe } => {
                            if self.is_class_side_receiver || recipe.is_none() {
                                let index = self
                                    .functions
                                    .last_mut()
                                    .expect("compiler always has an active function")
                                    .chunk
                                    .executable_semantics
                                    .add_type_parameter_class_receiver(parameter, range)?;
                                self.emit(Bytecode::LoadTypeParameterClass(index), range);
                            } else if let Some(recipe) = recipe {
                                self.emit_reified_type_form(recipe, range)?;
                            }
                            return Ok(());
                        }
                        crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ReifiedTypeForm { recipe } => {
                            self.emit_reified_type_form(recipe.ok_or(CompilerError::StaticTypeFormHasNoRuntimeValue { range })?, range)?;
                            return Ok(());
                        }
                        crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::StaticOnlyProjection { .. } => {
                            if self.is_class_side_receiver {
                                self.emit(Bytecode::Nil, range);
                                return Ok(());
                            }
                            return Err(CompilerError::StaticTypeFormHasNoRuntimeValue { range });
                        }
                    }
                }
                let name_sym = self.vm.interner.intern(&value);
                let is_static_constant = self.is_static_constant(name_sym);
                let is_module_static_constant = self.is_module_static_constant(name_sym);
                let is_lexical_static_constant = self.static_const_scopes.iter().any(|scope| scope.contains(&name_sym));
                let mut resolved_name = None;
                if is_static_constant {
                    match self.resolve_bare_name(name_sym) {
                        BareNameResolution::Linked(binding) if !is_module_static_constant && !is_lexical_static_constant => {
                            self.emit(Bytecode::GetLinked(binding.0 as u16), range);
                            return Ok(());
                        }
                        resolution @ (BareNameResolution::Local(_) | BareNameResolution::Upvalue(_)) => {
                            // A local or captured binding shadows a static constant with the
                            // same spelling. Preserve its resolved storage instead.
                            resolved_name = Some(resolution);
                        }
                        BareNameResolution::Global if !is_module_static_constant && !is_lexical_static_constant => {
                            // A source-owned global shadows an imported static constant.
                            resolved_name = Some(BareNameResolution::Global);
                        }
                        BareNameResolution::Linked(_) | BareNameResolution::Global => {}
                        BareNameResolution::ImplicitSelf | BareNameResolution::Unresolved => {}
                    }
                }
                if is_static_constant && resolved_name.is_none() {
                    if is_lexical_static_constant {
                        return Err(CompilerError::StaticConstUnmaterialized(value.clone()));
                    }
                    let has_lowering = self.lowering().is_some();
                    let spec = self.lowering().and_then(|l| l.static_constants.get(&value)).cloned();
                    if let Some(spec) = spec {
                        if spec.runtime_descriptor.is_some() {
                            return self.emit_static_constant_read(&spec, range);
                        }
                        match spec.descriptor.clone() {
                            telos_semantic::materialization::MaterializationDescriptor::Unit => {
                                let idx = self.add_constant(Value::unit(), range)?;
                                self.emit(Bytecode::Constant(idx), range);
                                return Ok(());
                            }
                            telos_semantic::materialization::MaterializationDescriptor::Bool(b) => {
                                if b {
                                    self.emit(Bytecode::True, range);
                                } else {
                                    self.emit(Bytecode::False, range);
                                }
                                return Ok(());
                            }
                            telos_semantic::materialization::MaterializationDescriptor::Char(value) => {
                                let idx = self.add_constant(Value::char(value), range)?;
                                self.emit(Bytecode::Constant(idx), range);
                                return Ok(());
                            }
                            telos_semantic::materialization::MaterializationDescriptor::Int(static_int) => {
                                match static_int {
                                    telos_semantic::static_value::StaticInt::Small(i) => {
                                        let idx = self.add_constant(Value::int(i), range)?;
                                        self.emit(Bytecode::Constant(idx), range);
                                    }
                                    telos_semantic::static_value::StaticInt::Large(big) => {
                                        let obj = self.vm.heap.alloc(crate::heap::Object::LargeInt(big.as_ref().clone()));
                                        let idx = self.add_constant(Value::obj(obj), range)?;
                                        self.emit(Bytecode::Constant(idx), range);
                                    }
                                }
                                return Ok(());
                            }
                            telos_semantic::materialization::MaterializationDescriptor::Float(static_float) => {
                                let idx = self.add_constant(Value::float(static_float.to_f64()), range)?;
                                self.emit(Bytecode::Constant(idx), range);
                                return Ok(());
                            }
                            telos_semantic::materialization::MaterializationDescriptor::String(s) => {
                                let string_obj = self.vm.alloc_string_value(s.to_string());
                                let idx = self.add_constant(string_obj, range)?;
                                self.emit(Bytecode::Constant(idx), range);
                                return Ok(());
                            }
                            telos_semantic::materialization::MaterializationDescriptor::Symbol(s) => {
                                let sym = self.vm.interner.intern(s.as_ref());
                                let idx = self.add_constant(Value::symbol(sym), range)?;
                                self.emit(Bytecode::Constant(idx), range);
                                return Ok(());
                            }
                            telos_semantic::materialization::MaterializationDescriptor::Sequence { .. }
                            | telos_semantic::materialization::MaterializationDescriptor::Tuple(_)
                            | telos_semantic::materialization::MaterializationDescriptor::LabeledTuple { .. }
                            | telos_semantic::materialization::MaterializationDescriptor::Record(_)
                            | telos_semantic::materialization::MaterializationDescriptor::Pack { .. }
                            | telos_semantic::materialization::MaterializationDescriptor::Range(_)
                            | telos_semantic::materialization::MaterializationDescriptor::NullaryVariant(_)
                            | telos_semantic::materialization::MaterializationDescriptor::Variant { .. } => {
                                return self.emit_static_constant_read(&spec, range);
                            }
                            telos_semantic::materialization::MaterializationDescriptor::DeferredStructural(_) => {
                                return Err(CompilerError::StaticConstStructuralDeferred(value.clone()));
                            }
                            telos_semantic::materialization::MaterializationDescriptor::Unsupported(msg) => {
                                return Err(CompilerError::Message(format!("unsupported static constant `{value}`: {msg}")));
                            }
                        }
                    } else if has_lowering {
                        return Err(CompilerError::Message(format!(
                            "internal consistency error: static constant `{value}` is declared but missing successful lowering projection"
                        )));
                    } else {
                        return Err(CompilerError::StaticConstUnmaterialized(value.clone()));
                    }
                }
                if let Some(variant) = self.vm.canonical_variant_alias(name_sym).cloned()
                    && variant.selector.slots.is_empty()
                {
                    let variant_index = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_variant_target(&variant, range)?;
                    self.emit(Bytecode::LoadVariantSingleton(variant_index), range);
                    return Ok(());
                }
                match resolved_name.unwrap_or_else(|| self.resolve_bare_name(name_sym)) {
                    BareNameResolution::Local(slot) => {
                        let direct_local_read = self.active_virtual_product(slot).is_none();
                        if let Some(virtual_product) = self.active_virtual_product(slot).cloned() {
                            if virtual_product.is_transparent_product() {
                                self.emit_virtual_materialization(&virtual_product, range)?;
                            } else {
                                return Err(CompilerError::Message("Cannot read whole unmaterialized variant".into()));
                            }
                        } else {
                            self.emit_bare_local_read(slot, name_sym, range)?;
                        }
                        if direct_local_read {
                            self.attach_case_binding_read_if_present(range)?;
                        }
                    }
                    BareNameResolution::Upvalue(upvalue) => self.emit_bare_upvalue_read(upvalue, name_sym, range)?,
                    BareNameResolution::Linked(binding) => self.emit(Bytecode::GetLinked(binding.0 as u16), range),
                    BareNameResolution::Global => {
                        let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                        self.emit(Bytecode::GetGlobal(name_idx), range);
                    }
                    BareNameResolution::Unresolved => self.emit_global_reference(name_sym, range)?,
                    BareNameResolution::ImplicitSelf => {
                        self.emit_self(range);
                        let name_str = self.vm.interner.lookup(name_sym).to_string();
                        if self.emit_existential_requirement_at_site_for_selector(0, range, None, Some(name_str.as_str()))?
                            || self.emit_trait_requirement_at_site_for_selector(0, range, None, Some(name_str.as_str()))?
                            || self.emit_trait_invoke_at_site_for_selector(0, range, None, Some(name_str.as_str()))?
                        {
                        } else {
                            let selector_idx = self.add_constant(Value::symbol(name_sym), range)?;
                            self.emit(Bytecode::Invoke(0, selector_idx), range);
                            self.attach_send_site_at_range(range)?;
                        }
                    }
                }
            }
            Expr::Field { value, kind, range } => {
                let case_slot = self.lowering().and_then(|lowering| {
                    lowering.associated.iter().find_map(|(site, spec)| {
                        if site.range == range
                            && site.kind == LoweringSiteKind::AssociatedLookup
                            && let AssociatedLoweringSpec::GetVariantSlot { slot, .. } = spec
                        {
                            return Some(*slot);
                        }
                        None
                    })
                });
                if let Some(slot) = case_slot {
                    self.emit_self(range);
                    self.emit(Bytecode::GetVariantPayload(slot), range);
                    return Ok(());
                }
                // Data backing slots are logical product projections, not
                // entries in the enclosing class's physical field layout.
                let component_index = self.lowering().and_then(|lowering| {
                    lowering.associated.iter().find_map(|(site, spec)| {
                        if site.range == range && site.kind == LoweringSiteKind::AssociatedLookup {
                            if let AssociatedLoweringSpec::GetDataComponent { logical_index, .. } = spec {
                                return Some(*logical_index);
                            }
                        }
                        None
                    })
                });
                if let Some(index) = component_index {
                    let index = checked_product_slot(index, range)?;
                    self.emit_self(range);
                    self.emit(Bytecode::GetDataComponent(index), range);
                    return Ok(());
                }
                let name_sym = self.vm.interner.intern(&value);
                let class_key = self.current_class.ok_or_else(|| CompilerError::FieldRequiresClassContext {
                    field: value.clone(),
                    span: range,
                })?;
                let layout = self
                    .vm
                    .field_layouts
                    .get(&class_key)
                    .cloned()
                    .ok_or_else(|| CompilerError::Message(format!("No layout registered for class: {}", self.vm.resolve_symbol(class_key.name))))?;

                if let Some(&slot) = layout.static_field_slots.get(&name_sym) {
                    if self.is_static_context {
                        self.emit_self(range);
                    } else {
                        self.emit_self(range);
                        let class_sym = self.vm.interner.intern("class");
                        let class_idx = self.add_constant(Value::symbol(class_sym), range)?;
                        self.emit(Bytecode::Invoke(0, class_idx), range);
                    }
                    if layout.immutable_static_slots.contains(&slot) {
                        let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                        self.emit(Bytecode::GetFieldChecked(slot, name_idx), range);
                    } else {
                        self.emit(Bytecode::GetField(slot), range);
                    }
                } else if let Some(&slot) = layout.field_slots.get(&name_sym) {
                    self.emit_self(range);
                    if layout.immutable_instance_slots.contains(&slot) {
                        let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                        self.emit(Bytecode::GetFieldChecked(slot, name_idx), range);
                    } else {
                        self.emit(Bytecode::GetField(slot), range);
                    }
                } else {
                    return Err(CompilerError::ReadBeforeWrite(value.clone()));
                }
            }
            Expr::Assignment(assign_expr) => {
                let assignment_range = assign_expr.range;
                if let Some(spec) = self.resolved_invocation_spec(assign_expr.range, None) {
                    self.compile_expr(assign_expr.value)?;
                    self.emit_resolved_invocation(spec, assign_expr.range)?;
                    self.emit(Bytecode::Pop, assign_expr.range);
                    let unit_idx = self.add_constant(Value::unit(), assign_expr.range)?;
                    self.emit(Bytecode::Constant(unit_idx), assign_expr.range);
                    return Ok(());
                }
                match *assign_expr.name {
                    Expr::Var { value, range } => {
                        let name_sym = self.vm.interner.intern(&value);
                        // Enforce `const` immutability (ADR-0064, L-3) before
                        // evaluating the RHS. Resolution order mirrors the
                        // emit order below: current-function local, then an
                        // enclosing captured local (upvalue), then a global.
                        if self.is_static_constant(name_sym) {
                            return Err(CompilerError::AssignToImmutable(value));
                        }
                        if let Some(slot) = self.resolve_local(name_sym) {
                            if !self.functions.last().unwrap().locals[slot].is_mutable {
                                return Err(CompilerError::AssignToImmutable(value));
                            }
                            self.compile_expr(assign_expr.value)?;
                            self.emit(Bytecode::SetLocal(slot as u16), range);
                        } else if let Some(upvalue) = self.resolve_upvalue(name_sym) {
                            // L-3 closes DEFERRED #13: a captured write to an
                            // outer `const` (reached through an upvalue) is
                            // rejected exactly like a direct write.
                            if self.resolve_captured_mutable(name_sym) == Some(false) {
                                return Err(CompilerError::AssignToImmutable(value));
                            }
                            self.compile_expr(assign_expr.value)?;
                            self.emit(Bytecode::SetUpvalue(upvalue as u16), range);
                        } else if self.linked_binding(name_sym).is_some() {
                            return Err(CompilerError::AssignToImmutable(value));
                        } else if self.resolves_known_global(name_sym) {
                            let is_const_this_unit = self.global_bindings.get(&name_sym) == Some(&false);
                            let is_const_prior_unit =
                                self.unit_kind != UnitKind::Repl && self.vm.heap.module(self.module).global_bindings.get(&name_sym) == Some(&false);
                            if is_const_this_unit || is_const_prior_unit {
                                return Err(CompilerError::AssignToImmutable(value));
                            }
                            self.compile_expr(assign_expr.value)?;
                            let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                            self.emit(Bytecode::SetGlobal(name_idx), range);
                        } else if self.functions.last().is_some_and(|function| function.has_source_self) {
                            self.emit_self(range);
                            self.compile_expr(assign_expr.value)?;
                            let selector = make_signature(&value, SignatureKind::Setter);
                            let selector_sym = self.vm.interner.intern(&selector);
                            let selector_idx = self.add_constant(Value::symbol(selector_sym), range)?;
                            self.emit(Bytecode::Invoke(1, selector_idx), range);
                            self.attach_send_site_at_range(range)?;
                        } else {
                            self.compile_expr(assign_expr.value)?;
                            let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                            self.emit(Bytecode::SetGlobal(name_idx), range);
                        }
                    }
                    Expr::Field { value, kind: _, range } => {
                        let name_sym = self.vm.interner.intern(&value);
                        let class_key = self.current_class.ok_or_else(|| CompilerError::FieldRequiresClassContext {
                            field: value.clone(),
                            span: range,
                        })?;
                        let layout = self
                            .vm
                            .field_layouts
                            .get(&class_key)
                            .cloned()
                            .ok_or_else(|| CompilerError::Message(format!("No layout registered for class: {}", self.vm.resolve_symbol(class_key.name))))?;

                        if let Some(&slot) = layout.static_field_slots.get(&name_sym) {
                            if !self.in_constructor && layout.immutable_static_fields.contains(&name_sym) {
                                return Err(CompilerError::ConstFieldWrite(value));
                            }
                            if self.is_static_context {
                                self.emit_self(range);
                            } else {
                                self.emit_self(range);
                                let class_sym = self.vm.interner.intern("class");
                                let class_idx = self.add_constant(Value::symbol(class_sym), range)?;
                                self.emit(Bytecode::Invoke(0, class_idx), range);
                            }
                            self.compile_expr(assign_expr.value)?;
                            self.emit(Bytecode::SetField(slot), range);
                        } else if let Some(&slot) = layout.field_slots.get(&name_sym) {
                            if !self.in_constructor && layout.immutable_instance_fields.contains(&name_sym) {
                                return Err(CompilerError::ConstFieldWrite(value));
                            }
                            self.emit_self(range);
                            self.compile_expr(assign_expr.value)?;
                            self.emit(Bytecode::SetField(slot), range);
                        } else {
                            return Err(CompilerError::Message(format!("Field not collected in layout: {}", value)));
                        }
                    }
                    _ => return Err(CompilerError::InvalidAssignmentTarget),
                }
                // An assignment is a `Unit` expression. The stores above leave
                // the assigned value on the stack; a value position (a tail
                // expression of a `-> Unit` body or block, an argument) must
                // observe `()`, as the resolved-setter path above does. An
                // unused statement position pops it anyway.
                if want_value {
                    self.emit(Bytecode::Pop, assignment_range);
                    let unit_idx = self.add_constant(Value::unit(), assignment_range)?;
                    self.emit(Bytecode::Constant(unit_idx), assignment_range);
                }
            }
            Expr::Binary(_) => unreachable!("binary expressions are dispatched before other expression forms"),
            Expr::Unary(unary_expr) => {
                // All four unary operators lower to bare getter sends so user-defined
                // classes can implement them as zero-arg getters with bare selector
                // names: `+`, `-`, `not`, `~`.
                self.compile_expr(unary_expr.expr)?;
                let range = unary_expr.range;
                match unary_expr.op {
                    UnaryOp::Plus => self.emit_getter_send("+", range),
                    UnaryOp::Minus => self.emit_getter_send("-", range),
                    UnaryOp::Not => self.emit_getter_send("not", range),
                    UnaryOp::BitNot => self.emit_getter_send("~", range),
                }?;
            }
            Expr::Membership(m) => {
                let range = m.range;
                let left_slot = self.reserve_pack_scratch("$mem_left", range)?;
                self.compile_expr(m.left)?;
                self.emit(Bytecode::SetLocal(left_slot), range);
                self.emit(Bytecode::Pop, range);

                let right_slot = self.reserve_pack_scratch("$mem_right", range)?;
                self.compile_expr(m.right)?;
                self.emit(Bytecode::SetLocal(right_slot), range);
                self.emit(Bytecode::Pop, range);

                self.emit(Bytecode::GetLocal(right_slot), range);
                self.emit(Bytecode::GetLocal(left_slot), range);

                self.emit_operator_send("contains", 1, range)?;
                if m.negated {
                    self.emit_getter_send("not", range)?;
                }

                self.release_pack_scratch_from(left_slot, 2, range);
            }
            Expr::MatchTest(test) => {
                let range = test.range;
                let spec = self.match_test_spec(range)?;
                self.begin_scope();
                self.compile_expr(test.subject)?;
                if let Some(constant) = spec.constant_result {
                    // Always evaluate subject once (`MATCH-I02`), preserving side effects/throws/divergence.
                    self.emit(Bytecode::Pop, range);
                    self.emit(if constant { Bytecode::True } else { Bytecode::False }, range);
                    self.end_scope(range);
                } else {
                    let value_slot = self.reserve_pack_scratch("$match_test_value", range)?;
                    self.emit(Bytecode::SetLocal(value_slot), range);
                    self.emit(Bytecode::Pop, range);
                    let frame = self.setup_pattern_frame(&[], &spec.pattern, test.pattern.range())?;
                    let mut failures = Vec::new();
                    self.emit_executable_pattern(&spec.pattern, value_slot, &frame, &mut failures, test.pattern.range())?;
                    let pattern_scratch_count = self.functions.last().unwrap().num_locals - frame.scope_start as usize;
                    self.emit_release_scratch_range(frame.scope_start, pattern_scratch_count, range);
                    self.emit_release_scratch_range(value_slot, 1, range);
                    self.emit(if spec.negated { Bytecode::False } else { Bytecode::True }, range);
                    let success_end = self.emit_forward_jump(Bytecode::Jump, range);

                    let failure_label = self.chunk_len();
                    for jump in failures {
                        self.patch_forward_jump_to(jump, failure_label);
                    }
                    self.emit_release_scratch_range(frame.scope_start, pattern_scratch_count, range);
                    self.emit_release_scratch_range(value_slot, 1, range);
                    self.emit(if spec.negated { Bytecode::True } else { Bytecode::False }, range);
                    let end = self.chunk_len();
                    self.patch_forward_jump_to(success_end, end);
                    self.end_scope(range);
                }
            }
            Expr::TypeTest(test) => {
                let test = *test;
                let spec = self
                    .lowering()
                    .and_then(|lowering| lowering.type_tests.get(&test.range))
                    .cloned()
                    .ok_or(CompilerError::MissingTypeTestLowering(test.range))?;
                if let crate::modules::semantic_lowering::TypeTestLoweringOperation::RuntimeCarrier(carrier_spec) = spec.operation {
                    let target_name = match &test.target.expr {
                        telos_ast::ast::TypeAnnotationExpr::Reference(reference) if reference.is_bare() => reference.root.clone(),
                        _ => return Err(CompilerError::MissingTypeTestLowering(test.range)),
                    };
                    // Spec §4.4: evaluate subject once, then runtime carrier once, then execute canonical membership.
                    self.compile_expr(test.subject)?;
                    self.compile_expr(Expr::Var {
                        value: target_name,
                        range: test.target.range,
                    })?;
                    let pool = &mut self.functions.last_mut().expect("active compiler function").chunk.executable_semantics;
                    let index = u16::try_from(pool.runtime_test_carriers.len()).map_err(|_| CompilerError::MissingTypeTestLowering(test.range))?;
                    pool.runtime_test_carriers.push(carrier_spec);
                    self.emit(Bytecode::TypeTestRuntime { index, negated: spec.negated }, test.range);
                } else {
                    // The target is a type form, never a value; only the subject is evaluated.
                    self.compile_expr(test.subject)?;
                    self.emit_type_test_operation_on_stack(&spec.operation, spec.negated, test.range)?;
                }
            }
            Expr::IsMembership(m) => {
                // Left is evaluated once, then the candidates, both onto the operand stack.
                // `TypeTestAnyOf` performs the in-order any-of test with short-circuit
                // and no closure or selector send, so user `is` overrides cannot affect it.
                let range = m.range;
                self.compile_expr(m.left)?;
                self.compile_expr(m.candidates)?;
                self.emit(
                    Bytecode::TypeTestAnyOf {
                        strict: m.strict,
                        negated: m.negated,
                    },
                    range,
                );
            }
            Expr::SelfVar { range } => {
                if !self.functions.last().is_some_and(|function| function.has_source_self)
                    && self
                        .functions
                        .iter()
                        .any(|function| function.receiver_mode == super::state::ActivationReceiverMode::HiddenModule)
                {
                    return Err(CompilerError::Message(
                        "`self` is unavailable in module functions; use `module` to refer to the current module".to_string(),
                    ));
                }
                self.emit_self(range);
            }
            Expr::SelfClass { range } => {
                let class = self.current_class.ok_or(CompilerError::SuperOutsideMethod)?;
                self.emit_global_reference(class.name, range)?;
            }
            Expr::CatchAllTarget { range } => {
                // The existing control reducer recognizes this canonical root
                // as admitting every guest raise, including data values.
                let index = self.add_constant(Value::obj(self.vm.universe.classes.error_class), range)?;
                self.emit(Bytecode::Constant(index), range);
            }
            Expr::CurrentModule { range } => {
                if self
                    .functions
                    .last()
                    .is_some_and(|function| function.receiver_mode == super::state::ActivationReceiverMode::HiddenModule)
                {
                    self.emit(Bytecode::GetLocal(0), range);
                } else {
                    let module_recv_sym = self.vm.interner.intern("<module-receiver>");
                    if let Some(upvalue) = self.resolve_upvalue(module_recv_sym) {
                        self.emit(Bytecode::GetUpvalue(upvalue as u16), range);
                    } else {
                        let module_sym = self.vm.interner.intern("__module__");
                        if self.vm.heap.module(self.module).slot_of(module_sym).is_none() && !self.vm.heap.module(self.module).namespace_frozen {
                            let _ = self.vm.define_global(self.module, module_sym, Value::obj(self.module));
                        }
                        let module_idx = self.add_constant(Value::symbol(module_sym), range)?;
                        self.emit(Bytecode::GetGlobal(module_idx), range);
                    }
                }
            }
            Expr::SuperVar { range: _ } => {
                // A bare `super` that reaches here is not the receiver of a
                // message send (the `super.sel(…)` forms are intercepted in the
                // `MethodCall`/`GetProperty` arms). `super` has no value on its
                // own — it only redirects a send's lookup start (U-INH §3.4).
                return Err(CompilerError::BareSuper);
            }
            Expr::Block(block_expr) => {
                let range = block_expr.range;
                let name_sym = self.vm.interner.intern("<closure>");
                let constructor_name = self.functions.last().unwrap().constructor_name.clone();
                let mode = if block_expr.is_try_clause {
                    super::state::ActivationReceiverMode::TryClause
                } else {
                    super::state::ActivationReceiverMode::Block
                };
                let closure = self.compile_block_with_receiver_mode(block_expr.body, name_sym, block_expr.params, mode, false, constructor_name)?;
                let idx = self.add_constant(Value::obj(closure), range)?;
                self.emit(Bytecode::Closure(idx), range);
                if let Some(recipe) = self.lowering().and_then(|lowering| lowering.block_types.get(&range).cloned()) {
                    self.emit_retain_runtime_type(recipe, range)?;
                }
            } // Expr::Call(call_expr) => {
            //     // TODO: Implement function call compilation
            //     self.compile_expr(call_expr.callee)?;
            //     for arg in call_expr.args {
            //         self.compile_expr(arg)?;
            //     }
            //     // For now, push Nil as a placeholder for the return value
            //     self.emit(Bytecode::Nil);
            // }
            Expr::ComparisonChain(chain) => {
                if chain.operands.len() < 2 || chain.operators.len() + 1 != chain.operands.len() {
                    return Err(CompilerError::Message("invalid comparison chain".into()));
                }
                // Locals are stack-backed in this VM. Keep each claimed value
                // in its slot and evaluate each next operand only after the
                // preceding relation succeeds.
                let first_chain_slot = self.reserve_pack_scratch("$chain_operand", chain.range)?;
                let mut operand_slots = Vec::with_capacity(chain.operands.len());
                let mut false_jumps = Vec::with_capacity(chain.operators.len());
                for (index, operand) in chain.operands.iter().enumerate() {
                    let slot = if index == 0 {
                        first_chain_slot
                    } else {
                        self.reserve_pack_scratch("$chain_operand", chain.range)?
                    };
                    self.compile_expr(operand.clone())?;
                    self.emit(Bytecode::SetLocal(slot), chain.range);
                    self.emit(Bytecode::Pop, chain.range);
                    operand_slots.push(slot);

                    if index == 0 {
                        continue;
                    }

                    match &chain.operators[index - 1] {
                        telos_ast::ast::RelationOp::Binary(op) => {
                            self.emit(Bytecode::GetLocal(operand_slots[index - 1]), chain.range);
                            self.emit(Bytecode::GetLocal(operand_slots[index]), chain.range);
                            if matches!(op, BinaryOp::Same) {
                                self.emit(Bytecode::Same, chain.range);
                            } else {
                                self.emit_operator_send(binary_op_selector_name(op), 1, chain.range)?;
                            }
                        }
                        telos_ast::ast::RelationOp::Understands => {
                            self.emit(Bytecode::GetLocal(operand_slots[index - 1]), chain.range);
                            self.emit(Bytecode::GetLocal(operand_slots[index]), chain.range);
                            self.emit_compiler_internal_operator_send("understands", 1, chain.range)?;
                        }
                    }
                    let result_slot = self.reserve_pack_scratch("$chain_result", chain.range)?;
                    self.emit(Bytecode::SetLocal(result_slot), chain.range);
                    self.emit(Bytecode::Pop, chain.range);
                    self.emit(Bytecode::GetLocal(result_slot), chain.range);
                    false_jumps.push(self.emit_forward_jump(Bytecode::JumpIfFalse, chain.range));
                }
                self.emit(Bytecode::True, chain.range);
                let success_jump = self.emit_forward_jump(Bytecode::Jump, chain.range);
                let false_label = self.chunk_len();
                for &jump in &false_jumps {
                    self.patch_forward_jump_to(jump, false_label);
                }
                self.emit(Bytecode::False, chain.range);
                let end = self.chunk_len();
                self.patch_forward_jump_to(success_jump, end);
                self.release_pack_scratch_from(first_chain_slot, operand_slots.len() + chain.operators.len(), chain.range);
            }
            Expr::IfLet(if_let) => self.compile_if_let(*if_let)?,
            Expr::If(if_expr) => self.compile_if_expr(*if_expr)?,
            Expr::While(while_expr) => self.compile_while_expr(*while_expr)?,
            Expr::WhileLet(while_let) => self.compile_while_let(*while_let)?,
            // The one lexical-block implementation: braced conditional and
            // loop bodies, `then { ... }`, `else { ... }`, and `let ... then`
            // bodies all reach this arm through ordinary expression lowering.
            Expr::LexicalBlock(block) => self.compile_inline_lexical_body(block.body, block.range)?,
            Expr::Let(let_expr) => self.compile_let_expr(*let_expr)?,
            Expr::Match(match_expr) => self.compile_match_expr(match_expr)?,
            Expr::Ellipsis { range } => {
                self.emit(Bytecode::GetEllipsis, range);
            }
            Expr::TypeForm(type_annotation) => {
                let type_form_value = self
                    .lowering()
                    .and_then(|lowering| {
                        lowering.type_form_values.get(&type_annotation.range).or_else(|| {
                            if self.is_class_side_receiver
                                && let telos_ast::ast::TypeAnnotationExpr::Application { origin, .. } = &type_annotation.expr
                            {
                                lowering.type_form_values.get(&origin.range)
                            } else {
                                None
                            }
                        })
                    })
                    .cloned();
                match type_form_value {
                    Some(crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ClassObject { declaration }) => {
                        self.emit_declaration_class_reference(&declaration, type_annotation.range)?;
                    }
                    Some(crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ReifiedApplication { declaration, recipe }) => {
                        if self.is_class_side_receiver {
                            self.emit_declaration_class_reference(&declaration, type_annotation.range)?;
                        } else {
                            self.emit_reified_type_form(
                                recipe.ok_or(CompilerError::StaticTypeFormHasNoRuntimeValue { range: type_annotation.range })?,
                                type_annotation.range,
                            )?;
                        }
                    }
                    Some(crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::StaticValueParameter { parameter }) => {
                        let index = self
                            .functions
                            .last_mut()
                            .expect("compiler always has an active function")
                            .chunk
                            .executable_semantics
                            .add_type_parameter_class_receiver(parameter, type_annotation.range)?;
                        self.emit(Bytecode::LoadTypeParameterClass(index), type_annotation.range);
                    }
                    Some(crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::TypeParameter { parameter, recipe }) => {
                        if self.is_class_side_receiver || recipe.is_none() {
                            let index = self
                                .functions
                                .last_mut()
                                .expect("compiler always has an active function")
                                .chunk
                                .executable_semantics
                                .add_type_parameter_class_receiver(parameter, type_annotation.range)?;
                            self.emit(Bytecode::LoadTypeParameterClass(index), type_annotation.range);
                        } else if let Some(recipe) = recipe {
                            self.emit_reified_type_form(recipe, type_annotation.range)?;
                        }
                    }
                    Some(crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::ReifiedTypeForm { recipe }) => {
                        self.emit_reified_type_form(
                            recipe.ok_or(CompilerError::StaticTypeFormHasNoRuntimeValue { range: type_annotation.range })?,
                            type_annotation.range,
                        )?;
                    }
                    Some(crate::modules::semantic_lowering::RuntimeTypeFormValueSpec::StaticOnlyProjection { .. }) => {
                        if self.is_class_side_receiver {
                            self.emit(Bytecode::Nil, type_annotation.range);
                        } else {
                            return Err(CompilerError::StaticTypeFormHasNoRuntimeValue { range: type_annotation.range });
                        }
                    }
                    None => match &type_annotation.expr {
                        telos_ast::ast::TypeAnnotationExpr::Reference(sym_ref) => {
                            if self.is_class_side_receiver {
                                self.emit(Bytecode::Nil, sym_ref.range);
                            } else {
                                let sym = self.vm.interner.intern(sym_ref.leaf_name());
                                self.emit_global_reference(sym, sym_ref.range)?;
                            }
                        }
                        telos_ast::ast::TypeAnnotationExpr::Application { origin, .. } => {
                            if self.is_class_side_receiver {
                                self.emit(Bytecode::Nil, type_annotation.range);
                            } else if let telos_ast::ast::TypeAnnotationExpr::Reference(sym_ref) = &origin.expr {
                                let sym = self.vm.interner.intern(sym_ref.leaf_name());
                                self.emit_global_reference(sym, sym_ref.range)?;
                            } else {
                                return Err(CompilerError::Message(format!(
                                    "unsupported executable type form at {:?}",
                                    type_annotation.range
                                )));
                            }
                        }
                        telos_ast::ast::TypeAnnotationExpr::QualifiedAssociatedTypeProjection { .. }
                        | telos_ast::ast::TypeAnnotationExpr::AssociatedTypeProjection { .. }
                        | telos_ast::ast::TypeAnnotationExpr::TypeMemberProjection { .. } => {
                            if self.is_class_side_receiver {
                                self.emit(Bytecode::Nil, type_annotation.range);
                            } else {
                                return Err(CompilerError::StaticTypeFormHasNoRuntimeValue { range: type_annotation.range });
                            }
                        }
                        _ => {
                            return Err(CompilerError::Message(format!(
                                "unsupported executable type form at {:?}",
                                type_annotation.range
                            )));
                        }
                    },
                }
            }
            Expr::RecordConstruction(record_expr) => {
                let spec = self.lowering().and_then(|l| {
                    l.associated
                        .iter()
                        .find(|(site, _)| site.range == record_expr.range && site.kind == LoweringSiteKind::AssociatedInvoke)
                        .map(|(_, spec)| spec.clone())
                });

                if let Some(AssociatedLoweringSpec::ConstructData {
                    constructor,
                    arity,
                    construction,
                }) = spec
                {
                    if self.intrinsic_runtime_constructor_owner(&constructor) == Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Record) {
                        return self.compile_structural_record_construction(record_expr.entries, record_expr.range);
                    }
                    // Evaluate in source order; the executable product maps to logical component order.
                    for entry in &record_expr.entries {
                        self.compile_expr(entry.value.clone())?;
                    }

                    let ctor_idx = self
                        .functions
                        .last_mut()
                        .unwrap()
                        .chunk
                        .executable_semantics
                        .add_data_construction(construction, record_expr.range)?;
                    if arity == 0 {
                        self.emit(Bytecode::LoadDataSingleton(ctor_idx), record_expr.range);
                    } else {
                        self.emit(Bytecode::ConstructData { constructor: ctor_idx, arity }, record_expr.range);
                    }
                } else {
                    return Err(CompilerError::MissingAssociatedResolution(record_expr.range));
                }
            }
        }
        Ok(())
    }

    /// Emits an exact ADT construction for a canonical variant alias such as
    /// `Ok(value)` or `Err(value)`. The alias table is populated from the
    /// canonical Universe enum identities during bootstrap; no owner is
    /// inferred from the source spelling here.
    fn compile_canonical_variant_constructor(&mut self, name: &str, args: &[PackItem], range: SourceRange) -> Result<bool, CompilerError> {
        let name_sym = self.vm.interner.intern(name);
        let Some(variant) = self.vm.canonical_variant_alias(name_sym).cloned() else {
            return Ok(false);
        };
        let arity = variant.selector.slots.len();
        if arity == 0 {
            return Ok(false);
        }
        if args.len() != arity || args.iter().any(|arg| !matches!(arg, PackItem::Positional { .. })) {
            return Ok(false);
        }
        let variant_index = self
            .functions
            .last_mut()
            .unwrap()
            .chunk
            .executable_semantics
            .add_variant_target(&variant, range)?;
        for arg in args {
            self.compile_pack_item(arg.clone())?;
        }
        self.emit(
            Bytecode::ConstructVariant {
                variant: variant_index,
                arity: checked_send_arity("canonical variant constructor", arity, range)?,
            },
            range,
        );
        Ok(true)
    }
}

impl<'vm> Compiler<'vm> {
    /// Emits an owner-local static-constant read that resolves through the
    /// declaring module's shared cache at runtime.
    fn emit_static_constant_read(
        &mut self,
        spec: &crate::modules::semantic_lowering::StaticConstantLoweringSpec,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let module = self.vm.heap.module(self.module).id.clone();
        if spec.id.module() != &module {
            return Err(CompilerError::Message(format!(
                "cannot emit foreign static constant `{}` as a module-local read in `{module}`",
                spec.id
            )));
        }
        let name = self.vm.interner.intern(spec.id.name());
        let constant = self.add_constant(Value::symbol(name), range)?;
        self.emit(Bytecode::LoadStaticConstant(constant), range);
        Ok(())
    }

    /// Looks up a canonically projected runtime-intrinsic lowering spec for the
    /// bilateral binary operator site at `range` (`opt.bytecode.scratch-free-hot-lowering`).
    fn runtime_intrinsic_for_bilateral(
        &self,
        range: SourceRange,
        direct_selector: &str,
    ) -> Option<crate::modules::semantic_lowering::RuntimeIntrinsicLoweringSpec> {
        let (_, spec) = self.lowering()?.runtime_intrinsics.iter().find(|(key, spec)| {
            key.site.range == range
                && key.site.interpolation_site.is_none()
                && key.site.kind == crate::modules::semantic_lowering::LoweringSiteKind::ResolvedInvoke
                && key.orientation == Some(crate::modules::semantic_lowering::BilateralOrientation::Direct)
                && spec.callable.selector.encode() == direct_selector
        })?;
        let spec = spec.clone();
        let proof = crate::chunk::ExecutableRuntimeIntrinsicProof {
            operation: spec.operation,
            callable: spec.callable.clone(),
            representation: spec.representation,
            authority: spec.authority,
            coverage: spec.coverage,
            native_key: spec.native_key,
            orientation: spec.orientation,
            wrapper_certificate: spec.wrapper_certificate.clone(),
        };
        crate::vm::runtime_intrinsic::resolve_runtime_intrinsic(&proof).ok()?;
        Some(spec)
    }

    /// Shared ordinary selected-call hook, after operand evaluation. No selector
    /// recognition: the published exact callable is checked against the actual
    /// emission only to prevent attaching a proof to a different send.
    pub(super) fn try_emit_runtime_intrinsic_for_selected_call(
        &mut self,
        arity: u8,
        selector: u16,
        range: SourceRange,
        site: crate::modules::semantic_lowering::CallEnvironmentSite,
    ) -> Result<bool, CompilerError> {
        use crate::modules::semantic_lowering::LoweringSiteKind;
        let Some(lowering) = self.lowering() else {
            return Ok(false);
        };
        let mut matches = lowering.runtime_intrinsics.iter().filter(|(key, _)| {
            key.orientation.is_none()
                && key.site.kind == LoweringSiteKind::ResolvedInvoke
                && key.site.range == range
                && key.site.call_environment_site() == site
        });
        let Some((_, spec)) = matches.next() else {
            return Ok(false);
        };
        if matches.next().is_some() || spec.operation.descriptor().operands != arity.checked_add(1).unwrap_or(0) {
            return Ok(false);
        }
        let symbol = self.functions.last().expect("active function").chunk.constants[selector as usize].symbol_value();
        if !symbol.is_some_and(|symbol| self.vm.resolve_symbol(symbol) == spec.callable.selector.encode()) {
            return Ok(false);
        }
        let proof = crate::chunk::ExecutableRuntimeIntrinsicProof {
            operation: spec.operation,
            callable: spec.callable.clone(),
            representation: spec.representation,
            authority: spec.authority,
            coverage: spec.coverage,
            native_key: spec.native_key,
            orientation: None,
            wrapper_certificate: spec.wrapper_certificate.clone(),
        };
        if crate::vm::runtime_intrinsic::resolve_runtime_intrinsic(&proof).is_err() {
            return Ok(false);
        }
        let operands = spec.operation.descriptor().operands;
        let guaranteed = spec.representation.is_guaranteed();
        let index = self
            .functions
            .last_mut()
            .expect("active function")
            .chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(proof, range)?;
        if guaranteed {
            self.emit(Bytecode::RuntimeIntrinsic { site: index, operands }, range);
        } else {
            let try_ip = self.chunk_len();
            self.emit(
                Bytecode::TryRuntimeIntrinsic {
                    site: index,
                    operands,
                    miss_offset: 0,
                },
                range,
            );
            let continuation_ip = self.chunk_len();
            self.functions
                .last_mut()
                .expect("active function")
                .deferred_runtime_intrinsic_fallbacks
                .push(super::state::DeferredRuntimeIntrinsicFallback {
                    try_ip,
                    continuation_ip,
                    source_range: range,
                    active_local_depth: 0,
                    kind: super::state::DeferredRuntimeIntrinsicFallbackKind::SelectedCall { arity, selector, site },
                });
        }
        Ok(true)
    }

    /// Emits a deferred cold-block `ReserveScratchLocal(slot)` updating peak
    /// `max_slots` WITHOUT mutating lexical `locals`, `num_locals`, or
    /// `local_names` (`RIF-D061`).
    pub(super) fn emit_deferred_scratch_reserve(&mut self, slot: u16, range: SourceRange) {
        self.emit(Bytecode::ReserveScratchLocal(slot), range);
        let func = self.functions.last_mut().expect("active compiler function");
        let needed = usize::from(slot) + 1;
        if needed > func.max_slots {
            func.max_slots = needed;
        }
    }

    /// Emits deferred cold-block `ReleaseScratchLocal` opcodes top-down WITHOUT
    /// mutating lexical `locals`, `num_locals`, or `local_names` (`RIF-D061`).
    pub(super) fn emit_deferred_scratch_release(&mut self, first_slot: u16, count: usize, range: SourceRange) {
        for slot in (usize::from(first_slot)..usize::from(first_slot) + count).rev() {
            self.emit(Bytecode::ReleaseScratchLocal(slot as u16), range);
        }
    }

    /// Flushes all deferred cold runtime-intrinsic fallback stubs after the
    /// function's terminal `Return` and before `max_slots` capture /
    /// superinstruction fusion / runtime-intrinsic materialization (`opt.bytecode.scratch-free-hot-lowering`).
    pub(super) fn flush_deferred_runtime_intrinsic_fallbacks(&mut self) -> Result<(), CompilerError> {
        let fallbacks = std::mem::take(
            &mut self
                .functions
                .last_mut()
                .expect("active compiler function")
                .deferred_runtime_intrinsic_fallbacks,
        );
        for fallback in fallbacks {
            let cold_start = self.chunk_len();
            self.patch_forward_jump_to(fallback.try_ip, cold_start);
            match fallback.kind {
                super::state::DeferredRuntimeIntrinsicFallbackKind::SelectedCall { arity, selector, site } => {
                    // Miss preserves the original receiver/argument window and
                    // any specialized call-environment recipe attached to `site`.
                    if let Some(recipe) = self.lowering().and_then(|lowering| lowering.call_environment_recipes.get(&site)).cloned() {
                        let recipe_idx = self
                            .functions
                            .last_mut()
                            .expect("active compiler function")
                            .chunk
                            .executable_semantics
                            .add_call_environment_recipe(recipe, fallback.source_range)?;
                        self.emit(Bytecode::InvokeSpecialized(arity, selector, recipe_idx), fallback.source_range);
                    } else {
                        self.emit(Bytecode::Invoke(arity, selector), fallback.source_range);
                    }
                    self.attach_send_site_semantics(site)?;
                    let jump_ip = self.chunk_len();
                    let offset = fallback.continuation_ip as i32 - (jump_ip as i32 + 1);
                    self.emit(Bytecode::Jump(offset), fallback.source_range);
                }
                super::state::DeferredRuntimeIntrinsicFallbackKind::Bilateral {
                    direct,
                    reflected,
                    operator_idx,
                    direct_executable,
                    reflected_executable,
                    compare,
                } => {
                    let left_slot = fallback.active_local_depth;
                    let right_slot = left_slot
                        .checked_add(1)
                        .ok_or_else(|| CompilerError::Message("deferred runtime-intrinsic bilateral scratch slot overflow".into()))?;
                    // On miss, operands remain on the stack in `[..., lhs, rhs]` order.
                    // Insert scratch slots at historical `active_local_depth` (which shifts
                    // `[lhs, rhs]` and any open upvalues above `active_local_depth` safely),
                    // then spill `rhs` and `lhs` into `right_slot` and `left_slot`.
                    self.emit_deferred_scratch_reserve(left_slot, fallback.source_range);
                    self.emit_deferred_scratch_reserve(right_slot, fallback.source_range);
                    self.emit(Bytecode::SetLocal(right_slot), fallback.source_range);
                    self.emit(Bytecode::Pop, fallback.source_range);
                    self.emit(Bytecode::SetLocal(left_slot), fallback.source_range);
                    self.emit(Bytecode::Pop, fallback.source_range);

                    self.emit_bilateral_dispatch_body(
                        left_slot,
                        right_slot,
                        direct,
                        reflected,
                        operator_idx,
                        direct_executable,
                        reflected_executable,
                        compare,
                        fallback.source_range,
                    )?;
                    self.emit_deferred_scratch_release(left_slot, 2, fallback.source_range);
                    let jump_ip = self.chunk_len();
                    let offset = fallback.continuation_ip as i32 - (jump_ip as i32 + 1);
                    self.emit(Bytecode::Jump(offset), fallback.source_range);
                }
            }
        }
        Ok(())
    }

    fn compile_bilateral_binary(&mut self, left: Expr, right: Expr, op: &BinaryOp, range: SourceRange) -> Result<(), CompilerError> {
        // The semantic operator registry is the only authority for selector
        // names, labels, and reflected-result rules.
        let spec = telos_semantic::bilateral::binary_operator_spec(op);
        let reflected_spec = spec
            .reflected
            .ok_or_else(|| CompilerError::Message(format!("operator `{}` has no reflected orientation", spec.name)))?;
        let (operator, direct_name, reflected_name) = (spec.name, spec.name, reflected_spec.name);
        let compare = matches!(op, BinaryOp::Compare);

        // The published plan decides which orientations exist. A refuted
        // orientation is never lowered; a site without a plan keeps both.
        let (direct_executable, reflected_executable) = self
            .lowering()
            .and_then(|lowering| lowering.bilateral_plans.get(&range))
            .map_or((true, true), |plan| (plan.direct.is_executable(), plan.reflected.is_executable()));

        // opt.bytecode.scratch-free-hot-lowering: When semantic lowering certifies a runtime intrinsic for this
        // bilateral site, evaluate `left` and `right` stack-resident with ZERO
        // scratch local reservations on the hot path, emit `TryRuntimeIntrinsic`
        // (or unconditional `RuntimeIntrinsic` if `Guaranteed`), and defer the
        // generic bilateral fallback to a cold stub after `Return`.
        let direct_selector_for_rif = encode_selector(direct_name, &[None], SignatureKind::Method(1));
        if let Some(rif_spec) = self.runtime_intrinsic_for_bilateral(range, &direct_selector_for_rif) {
            self.compile_expr(left)?;
            self.compile_expr(right)?;
            let active_local_depth = u16::try_from(self.functions.last().expect("active compiler function").num_locals)
                .map_err(|_| CompilerError::Message("active local depth exceeds u16 for runtime intrinsic".into()))?;
            let proof = crate::chunk::ExecutableRuntimeIntrinsicProof {
                operation: rif_spec.operation,
                callable: rif_spec.callable,
                representation: rif_spec.representation,
                authority: rif_spec.authority,
                coverage: rif_spec.coverage,
                native_key: rif_spec.native_key,
                orientation: rif_spec.orientation,
                wrapper_certificate: rif_spec.wrapper_certificate,
            };
            let operands = rif_spec.operation.descriptor().operands;
            let site = self
                .functions
                .last_mut()
                .expect("active compiler function")
                .chunk
                .executable_semantics
                .add_runtime_intrinsic_proof(proof, range)?;
            if rif_spec.representation.is_guaranteed() {
                self.emit(Bytecode::RuntimeIntrinsic { site, operands }, range);
                return Ok(());
            }

            let direct_selector = encode_selector(direct_name, &[None], SignatureKind::Method(1));
            let direct_symbol = self.vm.interner.intern(&direct_selector);
            let direct = self.add_constant(Value::symbol(direct_symbol), range)?;
            let reflected_label = spec.reflected_argument_label().map(str::to_owned);
            let reflected_selector = encode_selector(reflected_name, &[reflected_label], SignatureKind::Method(1));
            let reflected_symbol = self.vm.interner.intern(&reflected_selector);
            let reflected = self.add_constant(Value::symbol(reflected_symbol), range)?;
            let operator_symbol = self.vm.interner.intern(operator);
            let operator_idx = self.add_constant(Value::symbol(operator_symbol), range)?;

            let try_ip = self.chunk_len();
            self.emit(
                Bytecode::TryRuntimeIntrinsic {
                    site,
                    operands,
                    miss_offset: 0,
                },
                range,
            );
            let continuation_ip = self.chunk_len();
            self.functions
                .last_mut()
                .expect("active compiler function")
                .deferred_runtime_intrinsic_fallbacks
                .push(super::state::DeferredRuntimeIntrinsicFallback {
                    try_ip,
                    continuation_ip,
                    source_range: range,
                    active_local_depth,
                    kind: super::state::DeferredRuntimeIntrinsicFallbackKind::Bilateral {
                        direct,
                        reflected,
                        operator_idx,
                        direct_executable,
                        reflected_executable,
                        compare,
                    },
                });
            return Ok(());
        }

        let left_slot = self.reserve_pack_scratch("$bilateral_left", range)?;
        self.compile_expr(left)?;
        self.emit(Bytecode::SetLocal(left_slot), range);
        self.emit(Bytecode::Pop, range);
        let right_slot = self.reserve_pack_scratch("$bilateral_right", range)?;
        self.compile_expr(right)?;
        self.emit(Bytecode::SetLocal(right_slot), range);
        self.emit(Bytecode::Pop, range);

        let direct_selector = encode_selector(direct_name, &[None], SignatureKind::Method(1));
        let direct_symbol = self.vm.interner.intern(&direct_selector);
        let direct = self.add_constant(Value::symbol(direct_symbol), range)?;
        let reflected_label = spec.reflected_argument_label().map(str::to_owned);
        let reflected_selector = encode_selector(reflected_name, &[reflected_label], SignatureKind::Method(1));
        let reflected_symbol = self.vm.interner.intern(&reflected_selector);
        let reflected = self.add_constant(Value::symbol(reflected_symbol), range)?;
        let operator_symbol = self.vm.interner.intern(operator);
        let operator_idx = self.add_constant(Value::symbol(operator_symbol), range)?;

        self.emit_bilateral_dispatch_body(
            left_slot,
            right_slot,
            direct,
            reflected,
            operator_idx,
            direct_executable,
            reflected_executable,
            compare,
            range,
        )?;
        self.release_pack_scratch_from(left_slot, 2, range);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_bilateral_dispatch_body(
        &mut self,
        left_slot: u16,
        right_slot: u16,
        direct: u16,
        reflected: u16,
        operator_idx: u16,
        direct_executable: bool,
        reflected_executable: bool,
        compare: bool,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        if !(direct_executable && reflected_executable) {
            let attempt = match (direct_executable, reflected_executable) {
                (true, false) => Some((left_slot, right_slot, direct, crate::modules::semantic_lowering::BilateralOrientation::Direct)),
                (false, true) => Some((
                    right_slot,
                    left_slot,
                    reflected,
                    crate::modules::semantic_lowering::BilateralOrientation::Reflected,
                )),
                _ => None,
            };
            let mut success = None;
            let mut miss = None;
            if let Some((receiver_slot, argument_slot, selector, orientation)) = attempt {
                self.emit(Bytecode::GetLocal(receiver_slot), range);
                self.emit(Bytecode::GetLocal(argument_slot), range);
                miss = self.emit_bilateral_candidate(selector, range, orientation)?;
                if compare {
                    self.emit(Bytecode::ValidateOrdering { reverse: false }, range);
                }
                success = Some(self.emit_forward_jump(Bytecode::Jump, range));
            }
            let exhausted = self.chunk_len();
            if let Some(miss) = miss {
                self.patch_forward_jump_to(miss, exhausted);
            }
            self.emit(Bytecode::GetLocal(left_slot), range);
            self.emit(Bytecode::GetLocal(right_slot), range);
            self.emit(
                Bytecode::RaiseUnsupported {
                    operator: operator_idx,
                    direct,
                    reflected,
                },
                range,
            );
            let cleanup = self.chunk_len();
            if let Some(success) = success {
                self.patch_forward_jump_to(success, cleanup);
            }
            return Ok(());
        }

        self.emit(Bytecode::GetLocal(left_slot), range);
        self.emit(Bytecode::GetLocal(right_slot), range);
        self.emit(Bytecode::BilateralPreferReflected(reflected), range);
        let direct_first = self.emit_forward_jump(Bytecode::JumpIfFalse, range);

        // Reflected-first path. Remove the preference probe's operand pair and
        // rebuild it in reflected receiver/argument orientation.
        self.emit(Bytecode::Pop, range);
        self.emit(Bytecode::Pop, range);
        self.emit(Bytecode::GetLocal(right_slot), range);
        self.emit(Bytecode::GetLocal(left_slot), range);
        let reflected_try = self.emit_bilateral_candidate(reflected, range, crate::modules::semantic_lowering::BilateralOrientation::Reflected)?;
        if compare {
            self.emit(Bytecode::ValidateOrdering { reverse: false }, range);
        }
        let mut success_jumps = vec![self.emit_forward_jump(Bytecode::Jump, range)];

        let direct_first_label = self.chunk_len();
        self.patch_forward_jump_to(direct_first, direct_first_label);
        let direct_try = self.emit_bilateral_candidate(direct, range, crate::modules::semantic_lowering::BilateralOrientation::Direct)?;
        if compare {
            self.emit(Bytecode::ValidateOrdering { reverse: false }, range);
        }
        success_jumps.push(self.emit_forward_jump(Bytecode::Jump, range));

        // Direct-first fallback to reflected candidate.
        let reflected_after_direct = self.chunk_len();
        self.emit(Bytecode::GetLocal(right_slot), range);
        self.emit(Bytecode::GetLocal(left_slot), range);
        let reflected_second_try = self.emit_bilateral_candidate(reflected, range, crate::modules::semantic_lowering::BilateralOrientation::Reflected)?;
        if compare {
            self.emit(Bytecode::ValidateOrdering { reverse: false }, range);
        }
        success_jumps.push(self.emit_forward_jump(Bytecode::Jump, range));

        // Reflected-first fallback to direct candidate.
        let direct_after_reflected = self.chunk_len();
        self.emit(Bytecode::GetLocal(left_slot), range);
        self.emit(Bytecode::GetLocal(right_slot), range);
        let direct_second_try = self.emit_bilateral_candidate(direct, range, crate::modules::semantic_lowering::BilateralOrientation::Direct)?;
        if compare {
            self.emit(Bytecode::ValidateOrdering { reverse: false }, range);
        }
        success_jumps.push(self.emit_forward_jump(Bytecode::Jump, range));

        let unsupported_label = self.chunk_len();
        for (candidate, missing_target) in [
            (reflected_try, direct_after_reflected),
            (direct_try, reflected_after_direct),
            (reflected_second_try, unsupported_label),
            (direct_second_try, unsupported_label),
        ] {
            if let Some(candidate) = candidate {
                self.patch_forward_jump_to(candidate, missing_target);
            }
        }
        self.emit(Bytecode::GetLocal(left_slot), range);
        self.emit(Bytecode::GetLocal(right_slot), range);
        self.emit(
            Bytecode::RaiseUnsupported {
                operator: operator_idx,
                direct,
                reflected,
            },
            range,
        );
        let cleanup = self.chunk_len();
        for jump in success_jumps {
            self.patch_forward_jump_to(jump, cleanup);
        }
        Ok(())
    }

    /// A proven candidate uses its canonical evidence; other candidates retain
    /// exact runtime lookup and the existing missing/Unsupported fallback paths.
    fn emit_bilateral_candidate(
        &mut self,
        selector: u16,
        range: SourceRange,
        orientation: crate::modules::semantic_lowering::BilateralOrientation,
    ) -> Result<Option<usize>, CompilerError> {
        // TypeForm's compiler-owned union/intersection operations have no
        // installable class method. Consume the exact checked bilateral and
        // conditional selection, never operator spelling alone. Ordinary and
        // reflected sends stay intact.
        let canonical_type_algebra = if orientation == crate::modules::semantic_lowering::BilateralOrientation::Direct {
            self.lowering().and_then(|lowering| {
                let operation = lowering.bilateral_plans.get(&range).and_then(|plan| match &plan.direct {
                    telos_semantic::bilateral::OrientationPlan::Admitted {
                        binding,
                        entry: telos_semantic::bilateral::EntryEvidence::Proven,
                        ..
                    } => telos_semantic::const_native::ConstNativeRegistry::canonical().operation(binding.callable()),
                    _ => None,
                })?;
                if !matches!(
                    operation,
                    telos_semantic::const_native::ConstNativeOperation::TypeUnion | telos_semantic::const_native::ConstNativeOperation::TypeIntersection
                ) {
                    return None;
                }
                lowering
                    .conditional_invocations
                    .iter()
                    .any(|(site, spec)| {
                        site.range == range && telos_semantic::const_native::ConstNativeRegistry::canonical().operation(&spec.callable) == Some(operation)
                    })
                    .then_some(operation)
            })
        } else {
            None
        };
        match canonical_type_algebra {
            Some(telos_semantic::const_native::ConstNativeOperation::TypeUnion) => {
                self.emit(Bytecode::RuntimeTypeUnion, range);
                return Ok(None);
            }
            Some(telos_semantic::const_native::ConstNativeOperation::TypeIntersection) => {
                self.emit(Bytecode::RuntimeTypeIntersection, range);
                return Ok(None);
            }
            _ => {}
        }
        // Candidates reached through trait, conditional, existential or
        // call-environment evidence cannot use the exact-lookup probe opcode.
        // They are armed so the frame the invocation enters still owns a
        // bilateral probe and its source `unsupported()` declines to the next
        // orientation. The arm slot becomes the exact-lookup probe when no
        // evidence-bearing invocation is emitted.
        let arm = self.chunk_len();
        self.emit(Bytecode::ArmBilateralCandidate { arity: 1, decline_offset: 0 }, range);
        if self.emit_proven_invoke_if_present(1, selector, range)? {
            self.emit(Bytecode::DisarmBilateralCandidate, range);
            return Ok(Some(arm));
        }
        // A generic operator member selected by semantic analysis needs its
        // call environment (type and conformance evidence). The member is
        // proven present, so the exact-miss probe is unnecessary.
        let selector_symbol = self.functions.last().expect("active compiler function").chunk.constants[selector as usize]
            .symbol_value()
            .ok_or_else(|| CompilerError::Message("operator selector is not a symbol".into()))?;
        let selector_text = self.vm.resolve_symbol(selector_symbol).to_owned();
        let site = crate::modules::semantic_lowering::CallEnvironmentSite::source_range(range);
        if self
            .lowering()
            .and_then(|lowering| lowering.call_environment_recipes.get(&site))
            .is_some_and(|recipe| recipe.callable.selector.as_ref() == selector_text)
        {
            self.emit_invoke(1, selector, range, InvocationAuthority::Ordinary)?;
            self.attach_bilateral_send_site_at_range(range, orientation);
            self.emit(Bytecode::DisarmBilateralCandidate, range);
            return Ok(Some(arm));
        }
        self.functions.last_mut().expect("active compiler function").chunk.code[arm] = Bytecode::TryInvokeExact {
            arity: 1,
            selector,
            missing_offset: 0,
        };
        // `TryInvokeExact` is the selected-send boundary for the residual
        // orientation. Its instruction-indexed site must be attached after
        // the placeholder ArmBilateralCandidate is rewritten, just as it is
        // for an ordinary emitted invocation.
        self.attach_bilateral_send_site_at_range(range, orientation);
        Ok(Some(arm))
    }

    fn compile_if_let(&mut self, node: telos_ast::ast::IfLetExpr) -> Result<(), CompilerError> {
        let range = node.range;
        let spec = self.pattern_site_spec(LoweringSiteKind::IfLetPattern, node.pattern.range())?;

        self.begin_scope();
        self.compile_expr(node.value)?;
        let value_slot = self.reserve_pack_scratch("$if_let_value", range)?;
        self.emit(Bytecode::SetLocal(value_slot), range);
        self.emit(Bytecode::Pop, range);

        // Pattern names live only in then-body. Keep their declaration scope
        // separate so an else-body cannot resolve them accidentally.
        self.begin_scope();
        let frame = self.setup_pattern_frame(&spec.bindings, &spec.pattern, node.pattern.range())?;
        let mut failures = Vec::new();
        self.emit_executable_pattern(&spec.pattern, value_slot, &frame, &mut failures, node.pattern.range())?;
        let pattern_scratch_count = self.functions.last().unwrap().num_locals - frame.scope_start as usize;
        self.commit_pattern_frame(&frame, node.pattern.range())?;
        self.compile_expr(node.then_branch)?;
        self.end_scope(range);
        if node.else_branch.is_none() {
            self.emit(Bytecode::Pop, range);
            let unit_idx = self.add_constant(crate::value::Value::unit(), range)?;
            self.emit(Bytecode::Constant(unit_idx), range);
        }
        self.emit_release_scratch_range(frame.scope_start, pattern_scratch_count, range);
        self.emit_release_scratch_range(value_slot, 1, range);
        let success_end = self.emit_forward_jump(Bytecode::Jump, range);

        let failure_label = self.chunk_len();
        for jump in failures {
            self.patch_forward_jump_to(jump, failure_label);
        }
        self.emit_release_scratch_range(frame.scope_start, pattern_scratch_count, range);
        self.emit_release_scratch_range(value_slot, 1, range);
        if let Some(else_branch) = node.else_branch {
            self.compile_expr(else_branch)?;
        } else {
            let unit_idx = self.add_constant(crate::value::Value::unit(), range)?;
            self.emit(Bytecode::Constant(unit_idx), range);
        }
        let end = self.chunk_len();
        self.patch_forward_jump_to(success_end, end);
        self.end_scope(range);
        Ok(())
    }

    /// Lowers `let P [: T] = E1 then E2` onto the ordinary `let` binding path.
    ///
    /// The enclosing lexical scope keeps the bindings local (never module
    /// globals), and the binding statement is compiled exactly as a `let`
    /// statement, so pattern validity, product virtualization, and
    /// redeclaration rules are shared. The initializer is evaluated once
    /// before the bindings enter scope. The body's value is the expression's
    /// value; `end_scope_releasing_locals` removes the bindings beneath it.
    fn compile_let_expr(&mut self, node: telos_ast::ast::LetExpr) -> Result<(), CompilerError> {
        let range = node.range;
        let binding_range: SourceRange = (range.start..node.initializer.range().end).into();
        self.begin_scope();
        let binding = telos_ast::ast::LetBinding {
            kind: telos_ast::ast::BindingKind::Let,
            pattern: node.pattern,
            annotation: node.annotation,
            value: Some(node.initializer),
            export_range: None,
            range: binding_range,
        };
        self.compile_statement_with_pop_control(telos_ast::ast::Statement::Let(binding), false)?;
        self.compile_expr(node.body)?;
        self.end_scope_releasing_locals(range);
        Ok(())
    }

    fn compile_if_expr(&mut self, node: telos_ast::ast::IfExpr) -> Result<(), CompilerError> {
        let range = node.range;
        self.begin_scope();
        self.compile_expr(node.condition)?;
        let to_else = self.emit_forward_jump(Bytecode::JumpIfFalse, range);
        self.compile_expr(node.then_branch)?;
        let unit_constant = if node.else_branch.is_none() {
            self.emit(Bytecode::Pop, range);
            let index = self.add_constant(crate::value::Value::unit(), range)?;
            self.emit(Bytecode::Constant(index), range);
            Some(index)
        } else {
            None
        };
        let to_end = self.emit_forward_jump(Bytecode::Jump, range);
        self.patch_forward_jump_to(to_else, self.chunk_len());
        match node.else_branch {
            Some(else_branch) => self.compile_expr(else_branch)?,
            None => {
                let index = unit_constant.expect("one-arm if records its Unit constant");
                self.emit(Bytecode::Constant(index), range);
            }
        }
        self.patch_forward_jump_to(to_end, self.chunk_len());
        self.end_scope(range);
        Ok(())
    }

    fn compile_while_let(&mut self, node: telos_ast::ast::WhileLetExpr) -> Result<(), CompilerError> {
        let range = node.range;
        let spec = self.pattern_site_spec(LoweringSiteKind::WhileLetPattern, node.pattern.range())?;
        self.begin_scope();

        // Reserve the value slot once; each loop attempt overwrites it after
        // evaluating the RHS exactly once.
        let value_slot = self.reserve_pack_scratch("$while_let_value", range)?;
        self.emit(Bytecode::Nil, range);
        self.emit(Bytecode::SetLocal(value_slot), range);
        self.emit(Bytecode::Pop, range);

        self.begin_scope();
        let frame = self.setup_pattern_frame(&spec.bindings, &spec.pattern, node.pattern.range())?;
        let pattern_scratch_count = self.functions.last().unwrap().num_locals - frame.scope_start as usize;

        self.push_loop_context();
        let loop_start = self.chunk_len();
        self.compile_expr(node.value)?;
        self.emit(Bytecode::SetLocal(value_slot), range);
        self.emit(Bytecode::Pop, range);

        let mut failures = Vec::new();
        self.emit_executable_pattern(&spec.pattern, value_slot, &frame, &mut failures, node.pattern.range())?;
        self.commit_pattern_frame(&frame, node.pattern.range())?;

        self.begin_scope();
        for statement in node.body.into_inline_statements() {
            self.compile_statement_with_pop_control(statement, true)?;
        }
        self.end_scope_releasing_locals(range);

        let step = self.chunk_len();
        for b in spec.bindings.iter() {
            let symbol = self.vm.interner.intern(&b.name);
            if let Some(slot) = self.resolve_local(symbol)
                && self.functions.last().unwrap().locals[slot].is_captured
            {
                self.emit(Bytecode::CloseUpvalue(slot as u16), range);
            }
        }
        self.emit_backward_loop(loop_start, range);

        let exit = self.chunk_len();
        for jump in failures {
            self.patch_forward_jump_to(jump, exit);
        }
        let (breaks, continues) = self.pop_loop_context();
        for jump in breaks {
            self.patch_forward_jump_to(jump, exit);
        }
        for jump in continues {
            self.patch_forward_jump_to(jump, step);
        }
        self.emit_release_scratch_range(frame.scope_start, pattern_scratch_count, range);
        self.end_scope(range);
        self.emit_release_scratch_range(value_slot, 1, range);
        self.end_scope(range);
        self.emit(Bytecode::Nil, range);
        Ok(())
    }

    #[allow(dead_code)]
    fn compile_product_label(
        &mut self,
        label: ProductLabel,
        seen: &mut std::collections::HashSet<crate::interner::Symbol>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        match label {
            ProductLabel::Static { symbol, .. } => {
                let sym = self.canonical_symbol(symbol, range)?;
                if !seen.insert(sym) {
                    return Err(CompilerError::Message(format!("duplicate product label `{}`", self.vm.resolve_symbol(sym))));
                }
                let idx = self.add_constant(Value::symbol(sym), range)?;
                self.emit(Bytecode::Constant(idx), range);
            }
            ProductLabel::Computed { expr, range } => {
                self.compile_expr(*expr)?;
                self.emit(Bytecode::GuardSymbol, range);
            }
        }
        Ok(())
    }

    fn compile_record_field_key(
        &mut self,
        label: ProductLabel,
        seen: &mut std::collections::HashSet<telos_semantic::field_key::FieldKey>,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        match label {
            ProductLabel::Static { symbol, .. } => {
                let symbol = self.canonical_symbol(symbol, range)?;
                let key = telos_semantic::field_key::FieldKey::symbol(self.vm.resolve_symbol(symbol));
                if !seen.insert(key.clone()) {
                    return Err(CompilerError::Message(format!("duplicate Record field key `{key}`")));
                }
                let idx = self.add_constant(Value::symbol(symbol), range)?;
                self.emit(Bytecode::Constant(idx), range);
            }
            ProductLabel::Computed { expr, range } => {
                self.compile_expr(*expr)?;
                self.emit(Bytecode::GuardFieldKey, range);
            }
        }
        Ok(())
    }

    #[allow(dead_code)]
    fn compile_selector_spec_constant(&mut self, spec: &SelectorSpecSyntax, range: SourceRange) -> Result<(u16, FamilySpecKind), CompilerError> {
        let normalized = spec.normalize().map_err(|error| match error {
            telos_common::selector::SelectorError::TooManySlots => CompilerError::ArityLimit {
                subject: "pinned selector",
                found: selector_spec_slot_count(spec),
                limit: u8::MAX,
                span: spec.range(),
            },
            error => CompilerError::Message(format!("invalid selector specification: {error}")),
        })?;
        match normalized {
            NormalizedSelectorSpec::Exact(selector) => {
                let symbol = self.vm.interner.intern(&selector.encode());
                Ok((self.add_constant(Value::symbol(symbol), range)?, FamilySpecKind::Exact))
            }
            NormalizedSelectorSpec::Pattern(pattern) => {
                let pattern_object = crate::heap::SelectorPatternObject::compile(pattern, &mut self.vm.interner);
                let object = self.vm.heap.alloc(crate::heap::Object::SelectorPattern(Box::new(pattern_object)));
                Ok((self.add_constant(Value::obj(object), range)?, FamilySpecKind::Pattern))
            }
        }
    }

    fn canonical_symbol(&mut self, kind: SymbolLiteralKind, range: SourceRange) -> Result<crate::interner::Symbol, CompilerError> {
        let canonical = telos_ast::selector::exact_symbol_spelling(&kind)
            .map_err(|error| CompilerError::Message(format!("invalid product label at {range:?}: {error}")))?;
        Ok(self.vm.interner.intern(&canonical))
    }

    /// Pushes the receiver of an unqualified call `name(...)`. A static
    /// constant callee is read through the ordinary variable path so a
    /// same-module `const` materializes instead of becoming a missing global.
    fn emit_unqualified_callee(
        &mut self,
        name: &str,
        name_range: SourceRange,
        resolution: BareNameResolution,
        range: SourceRange,
    ) -> Result<(), CompilerError> {
        let name_sym = self.vm.interner.intern(name);
        match resolution {
            BareNameResolution::Local(slot) => self.emit_bare_local_read(slot, name_sym, range)?,
            BareNameResolution::Upvalue(upvalue) => self.emit_bare_upvalue_read(upvalue, name_sym, range)?,
            BareNameResolution::Linked(_) | BareNameResolution::Global | BareNameResolution::Unresolved if self.is_static_constant(name_sym) => {
                self.compile_expr(Expr::Var {
                    value: name.to_string(),
                    range: name_range,
                })?;
            }
            BareNameResolution::Linked(binding) => self.emit(Bytecode::GetLinked(binding.0 as u16), range),
            BareNameResolution::Global => {
                if std::env::var_os("TELOS_DEBUG_DNU").is_some() {
                    eprintln!("[CALLEE-GLOBAL] {name} module={} range={range:?}", self.vm.heap.module(self.module).id);
                }
                let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                self.emit(Bytecode::GetGlobal(name_idx), range);
            }
            BareNameResolution::Unresolved => {
                if std::env::var_os("TELOS_DEBUG_DNU").is_some() {
                    eprintln!("[CALLEE-UNRESOLVED] {name} module={} range={range:?}", self.vm.heap.module(self.module).id);
                }
                self.emit_global_reference(name_sym, range)?
            }
            BareNameResolution::ImplicitSelf => unreachable!("implicit-self calls are compiled as message sends"),
        }
        Ok(())
    }

    fn emit_bare_local_read(&mut self, slot: usize, name_sym: Symbol, range: SourceRange) -> Result<(), CompilerError> {
        let safety = self.lowering().and_then(|l| l.binding_read_safeties.get(&range)).copied();
        match safety {
            Some(telos_semantic::checker::flow::BindingReadSafety::ProvenInitialized) => {
                self.emit(Bytecode::GetLocal(slot as u16), range);
            }
            Some(telos_semantic::checker::flow::BindingReadSafety::RuntimeCheckRequired)
            | Some(telos_semantic::checker::flow::BindingReadSafety::DefinitelyUninitialized) => {
                let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                self.emit(Bytecode::GetLocalChecked(slot as u16, name_idx), range);
            }
            None => {
                let is_mutable = self.functions.last().and_then(|f| f.locals.get(slot)).is_none_or(|l| l.is_mutable);
                if is_mutable {
                    let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                    self.emit(Bytecode::GetLocalChecked(slot as u16, name_idx), range);
                } else {
                    self.emit(Bytecode::GetLocal(slot as u16), range);
                }
            }
        }
        Ok(())
    }

    fn emit_bare_upvalue_read(&mut self, upvalue: usize, name_sym: Symbol, range: SourceRange) -> Result<(), CompilerError> {
        let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
        self.emit(Bytecode::GetUpvalueChecked(upvalue as u16, name_idx), range);
        Ok(())
    }

    pub(super) fn emit_runtime_carrier_binding_load(&mut self, name: &str, range: SourceRange) -> Result<(), CompilerError> {
        let name_sym = self.vm.interner.intern(name);
        match self.resolve_bare_name(name_sym) {
            BareNameResolution::Local(slot) => self.emit_bare_local_read(slot, name_sym, range),
            BareNameResolution::Upvalue(upvalue) => self.emit_bare_upvalue_read(upvalue, name_sym, range),
            BareNameResolution::Linked(binding) => {
                self.emit(Bytecode::GetLinked(binding.0 as u16), range);
                Ok(())
            }
            BareNameResolution::Global => {
                let name_idx = self.add_constant(Value::symbol(name_sym), range)?;
                self.emit(Bytecode::GetGlobal(name_idx), range);
                Ok(())
            }
            BareNameResolution::ImplicitSelf | BareNameResolution::Unresolved => Err(CompilerError::MissingTypeTestLowering(range)),
        }
    }
}

#[allow(dead_code)]
fn selector_spec_slot_count(spec: &SelectorSpecSyntax) -> usize {
    match spec {
        SelectorSpecSyntax::Exact(exact) => exact.slots.len(),
        SelectorSpecSyntax::Pattern(pattern) => pattern.prefix.len() + pattern.suffix.len() + 1,
    }
}

/// Returns the branch-condition sub-expression of a recognized [`inliner::SacredCall`],
/// or `None` for the forms whose condition is a block rather than a plain
/// expression (`whileTrue`).
///
/// The condition is the receiver of the inlined conditional/short-circuit
/// selectors (`ifTrue:`/`ifFalse:`/`ifTrue:ifFalse:`/`and:`/`or:`); it is the
/// value the branch opcode tests, so it is exactly where the "no `Option`
/// truthiness" rule applies (BD-U6-1, values-and-absence §3.5).
fn branch_condition_of(sacred: &inliner::SacredCall) -> Option<&Expr> {
    match sacred {
        inliner::SacredCall::IfTrue { receiver, .. }
        | inliner::SacredCall::IfFalse { receiver, .. }
        | inliner::SacredCall::IfTrueIfFalse { receiver, .. }
        | inliner::SacredCall::And { receiver, .. }
        | inliner::SacredCall::Or { receiver, .. } => Some(receiver),
        inliner::SacredCall::WhileTrue { .. } => None,
    }
}

/// Reports whether `expr` is a syntactically detectable `Option` literal.
///
/// Matches the surface forms of the two `Option` cases that carry no truth
/// value ([ADR-0007](../../../docs/adr/accepted/0007-option-type.md)):
///
/// - immediate `None`, which lexes to `Var { value: "None" }`; and
/// - a canonical `Some(…)` unqualified call; and
/// - explicit `Some.call(…)` or compatibility `Some.new(…)` sends.
///
/// This is the literal-only half of BD-U6-1's `if (opt)` compile check; every
/// non-literal, non-`Bool` condition is caught at runtime by the branch
/// opcode's `Bool` requirement.
fn is_option_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Var { value, .. } => value == "None",
        Expr::UnqualifiedCall(call) => call.name == "Some",
        Expr::MethodCall(call) => call.method == "call" && matches!(&call.object, Expr::Var { value, .. } if value == "Some"),
        _ => false,
    }
}

/// Wraps `expr` in a synthetic 0-parameter, expression-bodied block literal
/// spanning `range`, for `and`/`or`'s lazily-evaluated right-hand side
/// (control-flow.md §2: `a and b` ≡ `a.and { b }`).
fn wrap_expr_as_lazy_block(expr: Expr, range: SourceRange) -> Expr {
    Expr::Block(Box::new(BlockExpr {
        params: telos_ast::ast::ClosureParameters::default(),
        body: vec![Statement::Expr { expr, range }],
        expr_body: true,
        is_try_clause: false,
        range,
    }))
}

/// Maps a non-lazy [`BinaryOp`] to the base selector name `emit_operator_send`
/// encodes it under. `And`/`Or` are handled separately (lazy — see
/// [`Compiler::compile_lazy_block_operand`]) and never reach this function.
///
/// # Panics
///
/// Panics if called with `BinaryOp::And`/`BinaryOp::Or` — a compiler-internal
/// invariant violation, not a user-reachable error.
fn binary_op_selector_name(op: &BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::IntegerDivide => "~/",
        BinaryOp::Power => "**",
        BinaryOp::Modulo => "%",
        BinaryOp::ShiftLeft => "<<",
        BinaryOp::ShiftRight => ">>",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitXor => "^",
        BinaryOp::BitOr => "|",
        BinaryOp::Equal => "==",
        BinaryOp::Same => "===",
        BinaryOp::NotEqual => "!=",
        BinaryOp::LessThan => "<",
        BinaryOp::LessThanOrEqual => "<=",
        BinaryOp::GreaterThan => ">",
        BinaryOp::GreaterThanOrEqual => ">=",
        BinaryOp::Compare => "<=>",
        BinaryOp::And | BinaryOp::Or => unreachable!("and/or are lazy and compiled separately"),
    }
}

#[cfg(test)]
mod finalized_runtime_read_tests {
    use super::Compiler;
    use crate::compiler::lib::{ProductOptimizationMode, UnitKind};
    use crate::modules::CompileBindings;
    use crate::vm::VM;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use telos_ast::parser::parse;
    use telos_modules::{
        ExecutableLinkedProgram, InterfaceBuilder, ModuleComponent, ModuleId, ModuleKind, ModuleLinker, ModulePath, ProjectUniverse, ResolvedProjectId,
    };

    #[test]
    fn finalized_declaration_reference_fails_closed_without_appending_a_read() {
        let importer = ModuleId::resolved(
            ResolvedProjectId::from_raw(24),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("importer").expect("valid module component")]),
        );
        let program = parse("let result = 0\n", 0).program;
        let interface = InterfaceBuilder::build(importer.clone(), ModuleKind::Module, &program).expect("module interface");
        let linker = ModuleLinker::new(Arc::new(ProjectUniverse::new()), BTreeMap::from([(importer.clone(), interface)]));
        let linked = linker.link(importer.clone(), &BTreeMap::new()).expect("conservative linked program");
        let executable = ExecutableLinkedProgram::from_conservative_link(linked).expect("validated executable link");
        let bindings = CompileBindings::from_executable_linked_program(&executable, &importer).expect("finalized compiler namespace");

        let mut vm = VM::new_kernel();
        let module = vm.create_module_with_id(importer, ModuleKind::Module, "importer", "<test>");
        let declaration = telos_modules::DeclarationId::new(
            ModuleId::resolved(
                ResolvedProjectId::from_raw(25),
                ModulePath::from_components(vec![ModuleComponent::from_identifier("owner").expect("valid module component")]),
            ),
            "ExternalClass".into(),
        );
        let mut compiler = Compiler::new_with_bindings_and_mode(&mut vm, module, 0, UnitKind::File, Some(bindings), ProductOptimizationMode::Enabled);

        let error = compiler
            .emit_declaration_class_reference(&declaration, Default::default())
            .expect_err("a missing declaration read must fail closed");
        assert!(
            error
                .to_string()
                .contains("finalized executable link has no runtime read for class `ExternalClass`"),
            "unexpected compiler error: {error}"
        );
        drop(compiler);
        assert!(
            vm.heap.module(module).linked_reads.is_empty(),
            "failed declaration lookup must not append a late read"
        );
    }

    #[test]
    fn applied_type_value_without_runtime_recipe_fails_closed() {
        use crate::compiler::lib::CompilerError;
        use crate::modules::semantic_lowering::{ModuleLoweringSemantics, RuntimeTypeFormValueSpec};
        use telos_ast::ast::{Expr, Statement};

        let id = ModuleId::resolved(
            ResolvedProjectId::from_raw(24),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("test").unwrap()]),
        );
        let program = parse("let value = Box<Int>\n", 0).program;
        let Statement::Let(binding) = &program.statements[0] else {
            panic!("expected binding");
        };
        let expr = binding.value.clone().expect("initializer");
        let Expr::TypeForm(annotation) = &expr else {
            panic!("expected applied type form");
        };
        let range = annotation.range;
        let mut lowering = ModuleLoweringSemantics::new(id.clone());
        lowering.type_form_values.insert(
            range,
            RuntimeTypeFormValueSpec::ReifiedApplication {
                declaration: telos_modules::DeclarationId::new(id.clone(), "Box".into()),
                recipe: None,
            },
        );
        let mut vm = VM::new_kernel();
        let module = vm.create_module_with_id(id, ModuleKind::Module, "test", "<test>");
        vm.heap.module_mut(module).lowering = Some(Arc::new(lowering));
        let mut compiler = Compiler::new_with_bindings_and_mode(&mut vm, module, 0, UnitKind::File, None, ProductOptimizationMode::Enabled);
        assert!(matches!(
            compiler.compile_expr(expr),
            Err(CompilerError::StaticTypeFormHasNoRuntimeValue { range: actual }) if actual == range
        ));
        assert!(
            compiler.functions.last().unwrap().chunk.code.is_empty(),
            "missing denotation must not emit an origin-class load"
        );
    }

    fn test_callable_record(callable: telos_type_meta::identity::StableCallableRef) -> telos_type_meta::declaration::CallableSemanticRecord {
        telos_type_meta::declaration::CallableSemanticRecord {
            callable,
            generic_signature: None,
            parameters: Box::new([]),
            return_type: telos_type_meta::declaration::PublishedTypeSlot::Known {
                form: telos_type_meta::type_node::TypeNodeId(0),
                authority: telos_type_meta::declaration::PublishedTypeAuthority::DeclaredAnnotation,
            },
            declared_return_type: Some(telos_type_meta::declaration::PublishedTypeSlot::Known {
                form: telos_type_meta::type_node::TypeNodeId(0),
                authority: telos_type_meta::declaration::PublishedTypeAuthority::DeclaredAnnotation,
            }),
            static_call_contract: Some(telos_type_meta::declaration::StaticCallContractRef::RuntimeOrdinary),
            is_final: Some(false),
            is_intrinsic: Some(false),
            source: None,
        }
    }

    fn install_test_callable_metadata(vm: &mut VM, callables: Vec<telos_type_meta::declaration::CallableSemanticRecord>) -> crate::typing::MetadataPoolId {
        install_test_callable_metadata_with_types(
            vm,
            callables,
            vec![telos_type_meta::type_node::TypeNode::Any, telos_type_meta::type_node::TypeNode::Unit],
            Vec::new(),
            Vec::new(),
            true,
        )
    }

    fn install_test_callable_metadata_with_types(
        vm: &mut VM,
        callables: Vec<telos_type_meta::declaration::CallableSemanticRecord>,
        types: Vec<telos_type_meta::type_node::TypeNode>,
        parameters: Vec<telos_type_meta::generic::TypeParameterRecord>,
        generic_signatures: Vec<telos_type_meta::generic::GenericSignatureRecord>,
        install_primitives: bool,
    ) -> crate::typing::MetadataPoolId {
        use telos_type_meta::fingerprint::Fingerprint128;
        use telos_type_meta::header::{
            ArtifactIdentityScheme, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION, ProducerIdentity, SEMANTIC_MODEL_VERSION,
            SemanticMetadataHeader, TYPE_METADATA_SCHEMA_VERSION,
        };
        use telos_type_meta::kind::KindNodeId;
        use telos_type_meta::type_node::TypeNodeEntry;
        if install_primitives {
            crate::native::install::install_registered_primitives(vm).expect("install kernel primitives");
        }
        let bundle = Arc::new(telos_type_meta::bundle::SemanticMetadataBundle {
            header: SemanticMetadataHeader {
                schema_version: TYPE_METADATA_SCHEMA_VERSION,
                semantic_model_version: SEMANTIC_MODEL_VERSION,
                producer: ProducerIdentity("test".into()),
                producer_version: "1".into(),
                native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
                profile: MetadataProfile::RuntimePublic,
                features: MetadataFeatures::default(),
                identity_scheme: ArtifactIdentityScheme::V1Standard,
                source_fingerprint: Fingerprint128::ZERO,
                interface_fingerprint: Fingerprint128::ZERO,
            },
            kinds: Box::new([telos_type_meta::kind::KindNodeEntry {
                node: telos_type_meta::kind::KindNode::Type,
                structural_fingerprint: Fingerprint128::ZERO,
            }]),
            types: types
                .into_iter()
                .map(|form| TypeNodeEntry {
                    kind: KindNodeId(0),
                    form,
                    structural_fingerprint: Fingerprint128::ZERO,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            scoped_types: Box::new([]),
            parameters: parameters.into_boxed_slice(),
            generic_signatures: generic_signatures.into_boxed_slice(),
            declarations: Box::new([]),
            static_domains: Box::new([]),
            static_values: Box::new([]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            aliases: Box::new([]),
            callables: callables.into_boxed_slice(),
            fields: Box::new([]),
            module_roots: Box::new([]),
            runtime_roots: Box::new([]),
            occurrences: Box::new([]),
            extensions: Box::new([]),
        });
        vm.install_semantic_metadata_bundle(bundle).expect("install test metadata bundle")
    }

    fn generic_identity_test_metadata(
        callable: telos_type_meta::identity::StableCallableRef,
    ) -> (
        telos_type_meta::declaration::CallableSemanticRecord,
        telos_type_meta::generic::TypeParameterRecord,
        telos_type_meta::generic::GenericSignatureRecord,
        telos_type_meta::generic::StableTypeParameterRef,
    ) {
        use telos_type_meta::declaration::{CallableParameterRecord, CallableParameterRoleRef, PublishedTypeAuthority, PublishedTypeSlot, RestModeRef};
        use telos_type_meta::generic::{
            GenericParameterModeRef, GenericSignatureRecord, GenericSignatureRecordId, StableTypeParameterOwnerRef, TypeParameterRecord, VarianceRef,
        };
        use telos_type_meta::kind::KindNodeId;
        use telos_type_meta::type_node::TypeNodeId;

        let parameter = telos_type_meta::generic::StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Callable(callable.clone()),
            index: 0,
        };
        let parameter_type = TypeNodeId(4);
        let mut record = test_callable_record(callable.clone());
        record.generic_signature = Some(GenericSignatureRecordId(0));
        record.parameters = Box::new([CallableParameterRecord {
            index: 0,
            local_name: "_value".into(),
            external_label: None,
            rest: RestModeRef::None,
            role: Some(CallableParameterRoleRef::Positional),
            ty: PublishedTypeSlot::Known {
                form: parameter_type,
                authority: PublishedTypeAuthority::DeclaredAnnotation,
            },
            source: None,
        }]);
        record.return_type = PublishedTypeSlot::Known {
            form: parameter_type,
            authority: PublishedTypeAuthority::DeclaredAnnotation,
        };
        record.declared_return_type = Some(PublishedTypeSlot::Known {
            form: parameter_type,
            authority: PublishedTypeAuthority::DeclaredAnnotation,
        });

        let parameter_record = TypeParameterRecord {
            id: parameter.clone(),
            name: "T".into(),
            kind: KindNodeId(0),
            variance: VarianceRef::Invariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        };
        let signature = GenericSignatureRecord {
            owner: StableTypeParameterOwnerRef::Callable(callable),
            parameters: Box::new([parameter.clone()]),
            constraints: Box::new([]),
        };
        (record, parameter_record, signature, parameter)
    }

    #[test]
    fn module_functions_execute_with_hidden_receiver_and_module_expression() {
        use crate::bytecode::Bytecode;
        use crate::heap::Object;
        use crate::modules::semantic_lowering::{
            DetachedMethodSource, DetachedMethodSpec, ExecutableInvocationTarget, ExecutableRestMode, LoweringSite, LoweringSiteKind, ModuleLoweringSemantics,
            ResolvedInvocationSpec, behavioral_operation,
        };
        use crate::value::Value;
        use telos_common::range::SourceRange;
        use telos_common::selector::{Selector, SelectorSlot};
        use telos_modules::SourceId;
        use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable_with_context;

        let mod_id = ModuleId::synthetic(
            telos_modules::SyntheticProjectIdAllocator.allocate(),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("math").expect("valid module component")]),
        );
        let source = "\
let mut backing = 0
fn add(_ a: Int, _ b: Int) -> Int {
    b
}
fn version -> Int {
    backing
}
fn state=(_ v: Int) -> Unit {
    backing = v
}
fn owner() -> Module {
    module
}
fn nestedOwner() -> Object {
    || module
}
state = 17
let sum = add(2, 5)
let ver = version
let directOwner = owner()
let nestedClosure = nestedOwner()
let topOwner = module
";
        let owner = module_behavior_declaration(mod_id.clone());
        let add_sel = Selector::method("add", vec![SelectorSlot::Positional, SelectorSlot::Positional]).expect("add selector");
        let version_sel = Selector::getter("version").expect("version selector");
        let state_set_sel = Selector::setter("state").expect("state= selector");
        let owner_sel = Selector::method("owner", vec![]).expect("owner selector");
        let nested_owner_sel = Selector::method("nestedOwner", vec![]).expect("nestedOwner selector");

        let add_callable = CallableId::new(owner.clone(), add_sel.clone(), DispatchSide::Instance);
        let version_callable = CallableId::new(owner.clone(), version_sel.clone(), DispatchSide::Instance);
        let state_set_callable = CallableId::new(owner.clone(), state_set_sel.clone(), DispatchSide::Instance);
        let owner_callable = CallableId::new(owner.clone(), owner_sel.clone(), DispatchSide::Instance);
        let nested_owner_callable = CallableId::new(owner.clone(), nested_owner_sel.clone(), DispatchSide::Instance);

        let projects = Arc::new(ProjectUniverse::new());
        let stable_ctx = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);

        let mut vm = VM::new_kernel();
        vm.pending_metadata_project_universe = Some(projects.clone());
        let _pool = install_test_callable_metadata(
            &mut vm,
            vec![
                test_callable_record(to_stable_callable_with_context(&add_callable, &stable_ctx)),
                test_callable_record(to_stable_callable_with_context(&version_callable, &stable_ctx)),
                test_callable_record(to_stable_callable_with_context(&state_set_callable, &stable_ctx)),
                test_callable_record(to_stable_callable_with_context(&owner_callable, &stable_ctx)),
                test_callable_record(to_stable_callable_with_context(&nested_owner_callable, &stable_ctx)),
            ],
        );

        let mut detached_methods = BTreeMap::new();
        for (callable, sel) in [
            (&add_callable, &add_sel),
            (&version_callable, &version_sel),
            (&state_set_callable, &state_set_sel),
            (&owner_callable, &owner_sel),
            (&nested_owner_callable, &nested_owner_sel),
        ] {
            detached_methods.insert(
                callable.clone(),
                DetachedMethodSpec {
                    callable: callable.clone(),
                    source: DetachedMethodSource::ModuleFunction {
                        module: mod_id.clone(),
                        selector: sel.clone(),
                    },
                },
            );
        }

        let source_id = SourceId(mod_id.to_string().into_boxed_str());
        let span_of = |needle: &str| -> SourceRange {
            let start = source.rfind(needle).expect("needle in source");
            SourceRange::new(start, start + needle.len())
        };
        let resolved_spec = |callable: &CallableId, arity: u8| ResolvedInvocationSpec {
            target: ExecutableInvocationTarget::Behavioral {
                lookup_owner: owner.clone(),
                callable: callable.clone(),
                operation: behavioral_operation(callable),
                rest_mode: ExecutableRestMode::None,
            },
            arity,
            call_environment_recipe: None,
        };

        let mut resolved_invocations = BTreeMap::new();
        resolved_invocations.insert(
            LoweringSite::new(source_id.clone(), span_of("state = 17"), LoweringSiteKind::ResolvedInvoke),
            resolved_spec(&state_set_callable, 1),
        );
        resolved_invocations.insert(
            LoweringSite::new(source_id.clone(), span_of("add(2, 5)"), LoweringSiteKind::ResolvedInvoke),
            resolved_spec(&add_callable, 2),
        );
        let ver_start = source.find("let ver = version").expect("let ver") + "let ver = ".len();
        let ver_range = SourceRange::new(ver_start, ver_start + "version".len());
        resolved_invocations.insert(
            LoweringSite::new(source_id.clone(), ver_range, LoweringSiteKind::ResolvedInvoke),
            resolved_spec(&version_callable, 0),
        );
        resolved_invocations.insert(
            LoweringSite::new(source_id.clone(), span_of("owner()"), LoweringSiteKind::ResolvedInvoke),
            resolved_spec(&owner_callable, 0),
        );
        resolved_invocations.insert(
            LoweringSite::new(source_id.clone(), span_of("nestedOwner()"), LoweringSiteKind::ResolvedInvoke),
            resolved_spec(&nested_owner_callable, 0),
        );

        let mut lowering = ModuleLoweringSemantics::new(mod_id.clone());
        lowering.detached_methods = detached_methods;
        lowering.resolved_invocations = resolved_invocations;

        let module_obj = vm.create_module_with_id(mod_id.clone(), ModuleKind::Module, "math", "<test>");
        let mod_sym = vm.interner.intern("__module__");
        vm.define_global(module_obj, mod_sym, Value::obj(module_obj)).expect("define __module__");
        vm.heap.module_mut(module_obj).lowering = Some(Arc::new(lowering));

        let closure = vm.compile_closure(module_obj, source).expect("compile module with functions");

        // Verify P5: detached method closure slot 0 is `<module-receiver>`, not `self`,
        // and `owner()` lowers `module` to `GetLocal(0)` without `GetGlobal`.
        let owner_method_ref = *vm.detached_method_objects.get(&owner_callable).expect("owner method compiled");
        let Object::Method(owner_method) = vm.heap.get(owner_method_ref) else {
            panic!("expected MethodObject");
        };
        let crate::method::MethodKind::Closure(owner_closure_ref) = owner_method.kind else {
            panic!("expected Closure MethodKind");
        };
        let owner_closure = vm.heap.closure(owner_closure_ref);
        assert_eq!(
            vm.resolve_symbol(owner_closure.callable.local_names[0]),
            "<module-receiver>",
            "module function slot 0 must be <module-receiver>, not self"
        );
        assert!(
            owner_closure.callable.chunk.code.contains(&Bytecode::GetLocal(0)),
            "direct `module` inside module function must lower to GetLocal(0)"
        );
        assert!(
            !owner_closure.callable.chunk.code.iter().any(|op| matches!(op, Bytecode::GetGlobal(_))),
            "`module` inside module function must not perform a global lookup"
        );

        // Verify top-level chunk uses InvokeResolvedAssociated, not MakeFamily or MakeBoundMethod.
        let top_chunk = &vm.heap.closure(closure).callable.chunk;
        assert!(
            top_chunk.code.iter().any(|op| matches!(op, Bytecode::InvokeResolvedAssociated { .. })),
            "module function call must emit InvokeResolvedAssociated"
        );
        assert!(
            !top_chunk
                .code
                .iter()
                .any(|op| matches!(op, Bytecode::MakeAssociatedFamily(_) | Bytecode::MakeResolvedBoundMethod(_))),
            "exact module function call must not allocate families or bound methods"
        );

        vm.run_in_module(module_obj, closure).expect("execute module with functions");

        let read_global = |vm: &VM, name: &str| -> Value {
            let sym = vm.interner.find(name).expect("global symbol");
            let slot = vm.heap.module(module_obj).slot_of(sym).expect("global slot");
            vm.heap.module(module_obj).globals[slot]
        };
        assert_eq!(read_global(&vm, "sum").as_int(), Some(5));
        assert_eq!(read_global(&vm, "ver").as_int(), Some(17));
        assert_eq!(read_global(&vm, "directOwner"), Value::obj(module_obj));
        let nested_block_ref = read_global(&vm, "nestedClosure").as_obj().expect("nested block object");
        let nested_closure_ref = vm.heap.block(nested_block_ref).closure;
        let nested_closure = vm.heap.closure(nested_closure_ref);
        assert!(
            nested_closure.callable.chunk.code.contains(&Bytecode::GetUpvalue(0)),
            "nested closure inside module function must capture `<module-receiver>` via GetUpvalue(0)"
        );
        assert_eq!(
            *vm.heap.upvalue(nested_closure.upvalues[0]),
            crate::heap::Upvalue::Closed(Value::obj(module_obj)),
            "captured `<module-receiver>` upvalue must close over the canonical ModuleObject"
        );
        assert_eq!(read_global(&vm, "topOwner"), Value::obj(module_obj));
    }

    #[test]
    fn local_module_rest_send_preserves_physical_argument_lanes() {
        use crate::bytecode::Bytecode;
        use crate::modules::semantic_lowering::{
            DetachedMethodSource, DetachedMethodSpec, ExecutableInvocationTarget, ExecutableRestMode, LoweringSite, LoweringSiteKind, ModuleLoweringSemantics,
            ResolvedInvocationSpec, behavioral_operation,
        };
        use crate::value::Value;
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;
        use telos_modules::SourceId;
        use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable_with_context;

        let module = ModuleId::synthetic(
            telos_modules::SyntheticProjectIdAllocator.allocate(),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("rest").expect("module component")]),
        );
        let owner = module_behavior_declaration(module.clone());
        let selector = Selector::method("gather", vec![]).expect("minimum rest selector");
        let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
        let source = r#"fn gather(***values: Any) -> Any { values }
let mixed = gather(1, 2, named: 3)
let empty = gather()
"#;
        let projects = Arc::new(ProjectUniverse::new());
        let stable_ctx = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
        let mut vm = VM::new_kernel();
        vm.pending_metadata_project_universe = Some(projects.clone());
        install_test_callable_metadata(&mut vm, vec![test_callable_record(to_stable_callable_with_context(&callable, &stable_ctx))]);

        let source_id = SourceId(module.to_string().into_boxed_str());
        let mut lowering = ModuleLoweringSemantics::new(module.clone());
        lowering.detached_methods.insert(
            callable.clone(),
            DetachedMethodSpec {
                callable: callable.clone(),
                source: DetachedMethodSource::ModuleFunction {
                    module: module.clone(),
                    selector,
                },
            },
        );
        for invocation in ["gather(1, 2, named: 3)", "gather()"] {
            let start = source.rfind(invocation).expect("call site");
            let range = SourceRange::new(start, start + invocation.len());
            lowering.resolved_invocations.insert(
                LoweringSite::new(source_id.clone(), range, LoweringSiteKind::ResolvedInvoke),
                ResolvedInvocationSpec {
                    target: ExecutableInvocationTarget::Behavioral {
                        lookup_owner: owner.clone(),
                        callable: callable.clone(),
                        operation: behavioral_operation(&callable),
                        rest_mode: ExecutableRestMode::Complete,
                    },
                    arity: 0,
                    call_environment_recipe: None,
                },
            );
        }
        let object = vm.create_module_with_id(module, ModuleKind::Module, "rest", "<test>");
        let module_sym = vm.interner.intern("__module__");
        vm.define_global(object, module_sym, Value::obj(object)).expect("module receiver");
        vm.heap.module_mut(object).lowering = Some(Arc::new(lowering));
        let closure = vm.compile_closure(object, source).expect("compile rest sends");
        let chunk = &vm.heap.closure(closure).callable.chunk;
        assert!(chunk.code.iter().any(|op| matches!(op, Bytecode::Invoke(3, _))));
        assert!(chunk.code.iter().any(|op| matches!(op, Bytecode::Invoke(0, _))));
        assert!(!chunk.code.iter().any(|op| matches!(op, Bytecode::InvokeResolvedAssociated { .. })));
        vm.run_in_module(object, closure).expect("execute rest sends");

        let read_global = |vm: &VM, name: &str| {
            let sym = vm.interner.find(name).expect("global symbol");
            let slot = vm.heap.module(object).slot_of(sym).expect("global slot");
            vm.heap.module(object).globals[slot]
        };
        let view = vm.tuple_view_value(read_global(&vm, "mixed")).expect("materialized rest tuple");
        assert_eq!(view.positional_len(), 2);
        assert_eq!(view.labeled_len(), 1);
        assert_eq!(
            view.values().iter().map(|value| value.as_int()).collect::<Vec<_>>(),
            vec![Some(1), Some(2), Some(3)]
        );
        assert_eq!(vm.resolve_symbol(view.labels()[0]), "named");
        assert!(read_global(&vm, "empty").is_unit());
    }

    #[test]
    fn checked_module_pack_send_preserves_physical_argument_lanes() {
        use crate::bytecode::Bytecode;
        use crate::modules::semantic_lowering::{
            DetachedMethodSource, DetachedMethodSpec, ExecutableInvocationTarget, ExecutableRestMode, LoweringSite, LoweringSiteKind, ModuleLoweringSemantics,
            ResolvedInvocationSpec, behavioral_operation,
        };
        use crate::typing::overlay::{RuntimeLabeledTypePackElement, RuntimeOverlayTypeNode, RuntimeTupleElement};
        use crate::typing::{RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe};
        use crate::value::Value;
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;
        use telos_modules::SourceId;
        use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable_with_context;
        use telos_type_meta::generic::{StableTypeParameterOwnerRef, StableTypeParameterRef};

        let module = ModuleId::synthetic(
            telos_modules::SyntheticProjectIdAllocator.allocate(),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("rest").expect("module component")]),
        );
        let owner = module_behavior_declaration(module.clone());
        let selector = Selector::method("gather", vec![]).expect("minimum rest selector");
        let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
        let source = r#"fn gather(***values: Any) -> Any { values }
let mixed = gather(*input, **input)
let forwarded = gather(***input)
let reused = gather(***mixed)
let empty = gather(***emptyInput)
"#;
        let projects = Arc::new(ProjectUniverse::new());
        let stable_ctx = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
        let mut vm = VM::new_kernel();
        vm.pending_metadata_project_universe = Some(projects.clone());
        let stable = to_stable_callable_with_context(&callable, &stable_ctx);
        install_test_callable_metadata(&mut vm, vec![test_callable_record(stable.clone())]);
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Callable(stable.clone()),
            index: 0,
        };
        let any = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Any".into()));
        let make_pack = |vm: &mut VM, empty: bool| {
            let positionals = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::TypePack(if empty {
                Box::new([])
            } else {
                vec![any, any].into_boxed_slice()
            }));
            let labeled = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::LabeledTypePack(if empty {
                Box::new([])
            } else {
                vec![RuntimeLabeledTypePackElement {
                    label: "named".into(),
                    element: any,
                }]
                .into_boxed_slice()
            }));
            vm.runtime_typing_context
                .overlay
                .type_ref(RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled })
        };
        let mixed_pack = make_pack(&mut vm, false);
        let empty_pack = make_pack(&mut vm, true);

        let source_id = SourceId(module.to_string().into_boxed_str());
        let mut lowering = ModuleLoweringSemantics::new(module.clone());
        lowering.detached_methods.insert(
            callable.clone(),
            DetachedMethodSpec {
                callable: callable.clone(),
                source: DetachedMethodSource::ModuleFunction {
                    module: module.clone(),
                    selector,
                },
            },
        );
        for (invocation, pack) in [
            ("gather(*input, **input)", mixed_pack),
            ("gather(***input)", mixed_pack),
            ("gather(***mixed)", mixed_pack),
            ("gather(***emptyInput)", empty_pack),
        ] {
            let start = source.rfind(invocation).expect("call site");
            let range = SourceRange::new(start, start + invocation.len());
            lowering.resolved_invocations.insert(
                LoweringSite::new(source_id.clone(), range, LoweringSiteKind::ResolvedInvoke),
                ResolvedInvocationSpec {
                    target: ExecutableInvocationTarget::Behavioral {
                        lookup_owner: owner.clone(),
                        callable: callable.clone(),
                        operation: behavioral_operation(&callable),
                        rest_mode: ExecutableRestMode::Complete,
                    },
                    arity: 0,
                    call_environment_recipe: Some(Arc::new(RuntimeCallEnvironmentRecipe {
                        callable: stable.clone(),
                        bindings: Box::new([(parameter.clone(), RuntimeTypeRecipe::Closed(pack))]),
                        conformance_slots: Box::new([]),
                    })),
                },
            );
        }
        vm.typing_registry.register_module_identity(
            module.clone(),
            telos_semantic::metadata::stable_identity::to_stable_module_with_context(&module, &stable_ctx),
        );
        let object = vm.create_module_with_id(module, ModuleKind::Module, "rest", "<test>");
        let module_sym = vm.interner.intern("__module__");
        vm.define_global(object, module_sym, Value::obj(object)).expect("module receiver");
        let named = vm.interner.intern("named");
        let input = crate::product::finish_tuple(&mut vm, vec![Value::int(1), Value::int(2)], vec![(named, Value::int(3))]).expect("input tuple");
        let input_name = vm.interner.intern("input");
        vm.define_global(object, input_name, input).expect("input");
        let empty_name = vm.interner.intern("emptyInput");
        vm.define_global(object, empty_name, Value::unit()).expect("empty input");
        vm.heap.module_mut(object).lowering = Some(Arc::new(lowering));
        let closure = vm.compile_closure(object, source).expect("compile rest sends");
        let chunk = &vm.heap.closure(closure).callable.chunk;
        let checked_sites = chunk
            .code
            .iter()
            .enumerate()
            .filter(|(ip, op)| matches!(op, Bytecode::InvokePack { .. }) && chunk.resolved_call_environment_at(*ip).is_some())
            .count();
        assert_eq!(checked_sites, 4);
        assert!(!chunk.code.iter().any(|op| matches!(op, Bytecode::InvokeResolvedAssociated { .. })));
        vm.run_in_module(object, closure).expect("execute rest sends");

        let read_global = |vm: &VM, name: &str| {
            let sym = vm.interner.find(name).expect("global symbol");
            let slot = vm.heap.module(object).slot_of(sym).expect("global slot");
            vm.heap.module(object).globals[slot]
        };
        let view = vm.tuple_view_value(read_global(&vm, "mixed")).expect("materialized rest tuple");
        assert_eq!(view.positional_len(), 2);
        assert_eq!(view.labeled_len(), 1);
        assert_eq!(
            view.values().iter().map(|value| value.as_int()).collect::<Vec<_>>(),
            vec![Some(1), Some(2), Some(3)]
        );
        assert_eq!(vm.resolve_symbol(view.labels()[0]), "named");
        assert!(read_global(&vm, "empty").is_unit());
        let expected = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            RuntimeTupleElement { label: None, ty: any },
            RuntimeTupleElement { label: None, ty: any },
            RuntimeTupleElement {
                label: Some("named".into()),
                ty: any,
            },
        ])));
        let mixed = read_global(&vm, "mixed");
        let forwarded = read_global(&vm, "forwarded");
        let reused = read_global(&vm, "reused");
        assert_ne!(forwarded, input, "a value-derived descriptor cannot be retagged");
        assert_eq!(mixed, reused, "a fully covered equivalent descriptor reuses its source");
        for value in [mixed, forwarded, reused] {
            assert_eq!(crate::typing::reify::runtime_type_of_value(&mut vm, value), expected);
        }
        assert_ne!(crate::typing::reify::runtime_type_of_value(&mut vm, input), expected);
        vm.force_gc();
        for name in ["mixed", "forwarded", "reused"] {
            let value = read_global(&vm, name);
            assert_eq!(crate::typing::reify::runtime_type_of_value(&mut vm, value), expected);
        }
    }

    /// Exercise a single inner Template call from multiple concrete caller
    /// frames. Unlike the closed-recipe kernel fixture, the binder and all
    /// type roots here come from source checking and metadata export.
    #[test]
    fn checked_module_pack_substitutes_active_caller_frame() {
        run_checked_pack_frame_witness(false, false, false);
    }

    #[test]
    fn checked_module_pack_uses_canonical_provider_receiver() {
        run_checked_pack_frame_witness(true, false, false);
    }

    #[test]
    fn checked_module_pack_rejects_substituted_provider_receiver() {
        run_checked_pack_frame_witness(true, true, false);
    }

    #[test]
    fn checked_module_pack_uses_immutable_local_alias() {
        run_checked_pack_frame_witness(false, false, true);
    }

    fn run_checked_pack_frame_witness(cross_module: bool, substitute_receiver: bool, local_alias: bool) {
        use crate::bytecode::Bytecode;
        use crate::method::MethodKind;
        use crate::modules::semantic_lowering::build_module_lowering_semantics_with_runtime_types_and_calls;
        use crate::typing::{RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
        use crate::value::Value;
        use telos_native_meta::UniverseKey;
        use telos_semantic::artifact::projection::ArtifactProjectionScope;
        use telos_semantic::metadata::{MetadataExporter, stable_identity::to_stable_callable_with_context};
        use telos_semantic::types::{id::KindId, store::TypeData};
        use telos_type_meta::fingerprint::Fingerprint128;
        use telos_type_meta::header::MetadataProfile;
        use telos_type_meta::type_node::TypeNode;

        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("pack_frame_test").unwrap()]));
        let provider = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("pack_frame_provider").unwrap(),
        ]));
        let provider_source = "export fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }";
        let source: Arc<str> = if cross_module {
            Arc::from(
                r#"
import .pack_frame_provider as api
from .pack_frame_provider import complete() as collect
fn replay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> { return api.complete(***value) }
fn replayImported<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> { return collect(***value) }
let first = replay((1, named: 3))
let second = replayImported((true, false, flag: true))
let empty = replayImported(())
"#,
            )
        } else {
            Arc::from(
                r#"
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
fn replay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> { return complete(***value) }
let first = replay((1, named: 3))
let second = replay((true, false, flag: true))
let empty = replay(())
"#,
            )
        };
        let source: Arc<str> = if local_alias {
            Arc::from(source.replace("return complete(***value)", "let saved = value\n    return complete(***saved)"))
        } else {
            source
        };
        let projects = Arc::new(ProjectUniverse::new());
        let request = telos_semantic::request::SemanticProductRequest::canonical_compiler_image();
        let parsed = Arc::new(telos_ast::parse_source(&source, 0).unwrap());
        let (snapshot, executable) = if cross_module {
            use telos_semantic::source::ParsedModuleUnit;
            use telos_semantic::workspace::SemanticWorkspaceInput;
            let provider_parsed = Arc::new(telos_ast::parse_source(provider_source, 0).unwrap());
            let interfaces = BTreeMap::from([
                (module.clone(), InterfaceBuilder::build(module.clone(), ModuleKind::Module, &parsed).unwrap()),
                (
                    provider.clone(),
                    InterfaceBuilder::build(provider.clone(), ModuleKind::Module, &provider_parsed).unwrap(),
                ),
            ]);
            let linker = ModuleLinker::new(projects.clone(), interfaces.clone());
            let semantic = Arc::new(
                linker
                    .link_semantic(
                        module.clone(),
                        &BTreeMap::from([((module.clone(), ".pack_frame_provider".to_owned()), provider.clone())]),
                    )
                    .unwrap(),
            );
            let sources = BTreeMap::from([
                (
                    module.clone(),
                    Arc::new(ParsedModuleUnit::new(module.clone(), ModuleKind::Module, None, source.clone(), parsed)),
                ),
                (
                    provider.clone(),
                    Arc::new(ParsedModuleUnit::new(
                        provider.clone(),
                        ModuleKind::Module,
                        None,
                        Arc::from(provider_source),
                        provider_parsed,
                    )),
                ),
            ]);
            let input = SemanticWorkspaceInput::new(semantic.to_unfinalized_program(), sources, 1)
                .with_interfaces(interfaces.into_iter().map(|(id, interface)| (id, Arc::new(interface))).collect())
                .with_semantic_linked(semantic.clone());
            let snapshot = telos_semantic::workspace::try_analyze_workspace_with_request(input, request).unwrap().snapshot;
            assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
            // Kernel test finalization only for these two modules. Canonical
            // Universe availability and package execution are separate gates.
            let requirements = snapshot
                .generated_runtime_requirements
                .iter()
                .filter(|r| r.importer == module && r.dependency == provider)
                .cloned()
                .collect::<Vec<_>>();
            assert_eq!(
                requirements
                    .iter()
                    .filter(|r| r.read_target == Some(telos_modules::LinkedReadSpec::Module(provider.clone()))
                        && r.provenance.producer == telos_modules::RuntimeRequirementProducer::CompilerGeneratedRead)
                    .count(),
                2
            );
            let executable = linker
                .finalize_executable_with_requirements((*semantic).clone(), &snapshot.import_phase_products, &requirements)
                .unwrap();
            assert!(
                executable
                    .runtime_reads_for(&module)
                    .any(|(target, _)| target == &telos_modules::LinkedReadSpec::Module(provider.clone()))
            );
            (snapshot, Some(executable))
        } else {
            (
                telos_semantic::workspace::try_analyze_single_module_with_request(module.clone(), source.clone(), parsed, request)
                    .unwrap()
                    .snapshot,
                None,
            )
        };
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
        let mut exporter = MetadataExporter::new(
            &snapshot.store,
            Some(&snapshot.declarations),
            Some(&snapshot.callable_signatures),
            None,
            MetadataProfile::RuntimePublic,
        )
        .with_identity_context(identity)
        .with_package_projection(ArtifactProjectionScope::new([module.clone(), provider.clone()]), Fingerprint128::ZERO);
        // Export each selected specialization, plus the result and Tuple
        // construction roots needed by ordinary semantic lowering.
        let mut roots = Vec::new();
        let mut calls = Vec::new();
        let mut types = std::collections::BTreeMap::new();
        for (owner, analysis) in snapshot.executable_analyses().filter(|(owner, _)| owner.module() == &module) {
            for expression in analysis.expressions.values() {
                if let Some(ty) = expression
                    .knowledge
                    .ty()
                    .filter(|ty| MetadataExporter::is_type_form_exportable(&snapshot.store, *ty))
                {
                    types.insert(expression.range, ty);
                }
                let Some(spec) = expression.call_specialization.as_ref() else {
                    continue;
                };
                if !spec.callable.is_module_function() || (spec.callable.module() != &module && spec.callable.module() != &provider) {
                    continue;
                }
                let [(parameter, argument)] = spec.bindings.as_ref() else {
                    panic!("one pack binder");
                };
                assert!(spec.conformances.is_empty());
                let ty = argument.as_type_id().expect("kinded pack term");
                assert_eq!(snapshot.store.kind_of(ty), KindId::COMPLETE_TYPE_PACK);
                let binding = exporter.export_type_parameter(*parameter).unwrap();
                let template = telos_semantic::checker::associated::contains_type_parameter_through_projections(&snapshot.store, ty);
                let key = format!("call-{}", expression.range.start);
                if let Some(shape) = expression.checked_pack_arguments.as_ref() {
                    if local_alias {
                        assert!(matches!(
                            shape.contributions[0].proof,
                            Some(telos_semantic::caller_contract::CheckedPackProducerProof::LocalAlias { .. })
                        ));
                    }
                    assert!(template);
                    let TypeData::Parameter(caller_parameter) = snapshot.store.get(ty) else {
                        panic!("caller pack binder was lost");
                    };
                    assert_ne!(*caller_parameter, *parameter);
                    assert_eq!(
                        exporter.export_type_parameter(*caller_parameter).unwrap().owner,
                        telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(to_stable_callable_with_context(owner, &identity))
                    );
                } else {
                    assert!(!template);
                }
                roots.push((key.clone(), ty));
                calls.push((
                    expression.range,
                    to_stable_callable_with_context(&spec.callable, &identity),
                    binding,
                    key,
                    template,
                ));
            }
        }
        assert_eq!(calls.len(), if cross_module { 5 } else { 4 });
        assert_eq!(
            calls.iter().filter(|(_, _, _, _, template)| *template).count(),
            if cross_module { 2 } else { 1 }
        );
        for (range, ty) in &types {
            roots.push((format!("expr-{}-{}", range.start, range.end), *ty));
        }
        let refs = roots.iter().map(|(key, ty)| (&module, key.as_str(), *ty)).collect::<Vec<_>>();
        let bundle = Arc::new(exporter.build_bundle(&refs).expect("checked metadata"));
        let root = |key: &str| bundle.runtime_roots.iter().find(|root| root.local_key.0.as_ref() == key).unwrap().form;
        let mut vm = VM::new_kernel();
        vm.pending_metadata_project_universe = Some(projects.clone());
        crate::native::install::install_registered_primitives(&mut vm).expect("kernel primitives");
        for (key, class) in [
            (UniverseKey::Int, vm.universe.classes.int_class),
            (UniverseKey::Bool, vm.universe.classes.bool_class),
        ] {
            let decl = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(key));
            vm.typing_registry.register_nominal_binding(decl, class);
        }
        let pool = vm.install_semantic_metadata_bundle(bundle.clone()).expect("source-derived pack metadata");
        let mut recipes = std::collections::BTreeMap::new();
        for (range, callable, parameter, key, template) in calls {
            let node = root(&key);
            let ty = RuntimeTypeRef::Base { pool, node };
            if template {
                let TypeNode::Parameter(caller_parameter) = &bundle.types[node.0 as usize].form else {
                    panic!("missing portable caller binder");
                };
                let record = bundle.parameters.iter().find(|p| &p.id == caller_parameter).unwrap();
                assert_eq!(record.mode, telos_type_meta::generic::GenericParameterModeRef::CompletePack);
                assert!(matches!(
                    bundle.kinds[record.kind.0 as usize].node,
                    telos_type_meta::kind::KindNode::PackRepr {
                        lane: telos_type_meta::kind::PackLaneRef::Complete,
                        ..
                    }
                ));
            }
            recipes.insert(
                range,
                Arc::new(RuntimeCallEnvironmentRecipe {
                    callable,
                    bindings: Box::new([(
                        parameter,
                        if template {
                            RuntimeTypeRecipe::Template(ty)
                        } else {
                            RuntimeTypeRecipe::Closed(ty)
                        },
                    )]),
                    conformance_slots: Box::new([]),
                }),
            );
        }
        let type_roots = types
            .keys()
            .map(|range| {
                (
                    *range,
                    RuntimeTypeRef::Base {
                        pool,
                        node: root(&format!("expr-{}-{}", range.start, range.end)),
                    },
                )
            })
            .collect();
        let lowering =
            build_module_lowering_semantics_with_runtime_types_and_calls(&module, &snapshot, &projects, &type_roots, &recipes).expect("checked lowering");
        let replay = snapshot
            .callable_signatures
            .iter()
            .find(|(id, _)| id.module() == &module && id.selector.encode() == "replay(_)")
            .unwrap()
            .0
            .clone();
        vm.typing_registry.register_module_identity(
            module.clone(),
            telos_semantic::metadata::stable_identity::to_stable_module_with_context(&module, &identity),
        );
        let object = vm.create_module_with_id(module.clone(), ModuleKind::Module, "pack_frame_test", "<pack-frame>");
        let module_sym = vm.interner.intern("__module__");
        vm.define_global(object, module_sym, Value::obj(object)).unwrap();
        vm.heap.module_mut(object).lowering = Some(Arc::new(lowering));
        let bindings = if let Some(executable) = &executable {
            vm.typing_registry.register_module_identity(
                provider.clone(),
                telos_semantic::metadata::stable_identity::to_stable_module_with_context(&provider, &identity),
            );
            let provider_obj = vm.create_module_with_id(provider.clone(), ModuleKind::Module, "pack_frame_provider", "<pack-provider>");
            vm.define_global(provider_obj, module_sym, Value::obj(provider_obj)).unwrap();
            let provider_lowering =
                build_module_lowering_semantics_with_runtime_types_and_calls(&provider, &snapshot, &projects, &BTreeMap::new(), &BTreeMap::new()).unwrap();
            vm.heap.module_mut(provider_obj).lowering = Some(Arc::new(provider_lowering));
            let provider_bindings = CompileBindings::from_executable_linked_program(executable, &provider).unwrap();
            let provider_link = &executable.modules[&provider];
            vm.materialize_linked_authority_for_module(&provider, &provider_link.linked_reads, &provider_link.interface)
                .unwrap();
            let provider_closure = vm
                .compile_closure_as_with_bindings(provider_obj, provider_source, UnitKind::File, Some(provider_bindings))
                .unwrap();
            vm.run_in_module(provider_obj, provider_closure).unwrap();
            let consumer_link = &executable.modules[&module];
            vm.materialize_linked_authority_for_module(&module, &consumer_link.linked_reads, &consumer_link.interface)
                .unwrap();
            Some(CompileBindings::from_executable_linked_program(executable, &module).unwrap())
        } else {
            None
        };
        let closure = vm
            .compile_closure_as_with_bindings(object, &source, UnitKind::File, bindings.clone())
            .expect("compile checked nested forwarding");
        if substitute_receiver {
            // The kernel fixture has no source-installed Error layout. Supply
            // the slots required by the fiber-floor error capture path so the
            // test observes the actual checked-send rejection.
            let error_class = vm.universe.classes.error_class;
            vm.heap.class_mut(error_class).field_count = 4;
            let slot = bindings
                .as_ref()
                .unwrap()
                .runtime_binding(&telos_modules::LinkedReadSpec::Module(provider.clone()))
                .unwrap()
                .0 as usize;
            vm.heap.module_mut(object).linked_reads[slot] = crate::modules::RuntimeLinkedRead::Module(object);
            let error = vm.run_in_module(object, closure).expect_err("foreign receiver substitution must fail");
            assert!(format!("{error:?}").contains("invalid module receiver or binder authority"), "{error:?}");
            return;
        }
        vm.run_in_module(object, closure).expect("execute three different caller frames");
        let method = vm.detached_method_objects[&replay];
        let MethodKind::Closure(body) = vm.heap.method(method).kind else {
            panic!("replay closure");
        };
        let chunk = &vm.heap.closure(body).callable.chunk;
        let inner = chunk
            .code
            .iter()
            .enumerate()
            .filter_map(|(ip, op)| {
                matches!(op, Bytecode::InvokePack { .. })
                    .then(|| chunk.resolved_call_environment_at(ip))
                    .flatten()
            })
            .collect::<Vec<_>>();
        assert_eq!(inner.len(), 1, "all three frames share one checked inner instruction");
        assert!(matches!(inner[0].bindings[0].1, RuntimeTypeRecipe::Template(_)));
        if cross_module {
            let imported = snapshot
                .callable_signatures
                .iter()
                .find(|(id, _)| id.module() == &module && id.selector.encode() == "replayImported(_)")
                .unwrap()
                .0;
            let MethodKind::Closure(imported_body) = vm.heap.method(vm.detached_method_objects[imported]).kind else {
                panic!("imported closure");
            };
            let imported_chunk = &vm.heap.closure(imported_body).callable.chunk;
            let imported_inner = imported_chunk
                .code
                .iter()
                .enumerate()
                .find_map(|(ip, op)| {
                    matches!(op, Bytecode::InvokePack { .. })
                        .then(|| imported_chunk.resolved_call_environment_at(ip))
                        .flatten()
                })
                .unwrap();
            assert_eq!(inner[0].callable, imported_inner.callable);
            assert!(matches!(imported_inner.bindings[0].1, RuntimeTypeRecipe::Template(_)));
            let slot = bindings
                .as_ref()
                .unwrap()
                .runtime_binding(&telos_modules::LinkedReadSpec::Module(provider.clone()))
                .unwrap()
                .0 as u16;
            assert!(chunk.code.contains(&Bytecode::GetLinked(slot)));
            assert!(imported_chunk.code.contains(&Bytecode::GetLinked(slot)));
        }

        for (name, expected_positionals, label, expected_values) in [
            ("first", 1, "named", vec![Value::int(1), Value::int(3)]),
            ("second", 2, "flag", vec![Value::bool(true), Value::bool(false), Value::bool(true)]),
        ] {
            let sym = vm.interner.find(name).unwrap();
            let slot = vm.heap.module(object).slot_of(sym).unwrap();
            let value = vm.heap.module(object).globals[slot];
            let view = vm.tuple_view_value(value).expect("captured Tuple");
            assert_eq!(view.positional_len(), expected_positionals);
            assert_eq!(view.labeled_len(), 1);
            assert_eq!(vm.resolve_symbol(view.labels()[0]), label);
            assert_eq!(view.values(), expected_values.as_slice());
            let actual = crate::typing::reify::runtime_type_of_value(&mut vm, value);
            let call = recipes
                .keys()
                .find(|range| {
                    source[range.start..range.end].starts_with(if name == "first" {
                        "replay((1"
                    } else if cross_module {
                        "replayImported((true"
                    } else {
                        "replay((true"
                    })
                })
                .unwrap();
            let expected = type_roots[call];
            assert!(crate::typing::identity::equivalent(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                actual,
                expected
            ));
        }
        let empty = vm.interner.find("empty").unwrap();
        assert!(vm.heap.module(object).globals[vm.heap.module(object).slot_of(empty).unwrap()].is_unit());
        vm.force_gc();
        assert!(vm.heap.module(object).globals[vm.heap.module(object).slot_of(empty).unwrap()].is_unit());
    }

    #[test]
    fn generic_and_cross_module_functions_execute_through_resolved_invocation_lane() {
        use crate::modules::semantic_lowering::{
            DetachedMethodSource, DetachedMethodSpec, ExecutableInvocationTarget, ExecutableRestMode, LoweringSite, LoweringSiteKind, ModuleLoweringSemantics,
            ResolvedInvocationSpec, behavioral_operation,
        };
        use crate::typing::{MetadataPoolId, RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
        use crate::value::Value;
        use telos_common::range::SourceRange;
        use telos_common::selector::{Selector, SelectorSlot};
        use telos_modules::SourceId;
        use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable_with_context;
        use telos_type_meta::type_node::{TypeNode, TypeNodeId};

        let syn_proj = telos_modules::SyntheticProjectIdAllocator.allocate();
        let provider_id = ModuleId::synthetic(
            syn_proj,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("provider").expect("valid module component")]),
        );
        let client_id = ModuleId::synthetic(
            syn_proj,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("client").expect("valid module component")]),
        );

        let provider_source = "\
export fn add(_ a: Int, _ b: Int) -> Int {
    b
}
export fn identity<T: Type>(_ value: T) -> T {
    value
}
";
        let client_source = "\
let importedSum = add(2, 5)
let qualifiedSum = provider.add(4, 9)
let idInt = identity(42)
let idStr = identity(\"hello\")
";

        let provider_owner = module_behavior_declaration(provider_id.clone());
        let add_sel = Selector::method("add", vec![SelectorSlot::Positional, SelectorSlot::Positional]).expect("add selector");
        let id_sel = Selector::method("identity", vec![SelectorSlot::Positional]).expect("identity selector");
        let add_callable = CallableId::new(provider_owner.clone(), add_sel.clone(), DispatchSide::Instance);
        let id_callable = CallableId::new(provider_owner.clone(), id_sel.clone(), DispatchSide::Instance);

        let projects = Arc::new(ProjectUniverse::new());
        let stable_ctx = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
        let stable_add = to_stable_callable_with_context(&add_callable, &stable_ctx);
        let stable_id = to_stable_callable_with_context(&id_callable, &stable_ctx);
        let (identity_record, parameter_record, generic_signature, t_param) = generic_identity_test_metadata(stable_id.clone());

        let mut vm = VM::new_kernel();
        vm.pending_metadata_project_universe = Some(projects.clone());
        let int_declaration = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Int,
        ));
        let string_declaration = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::String,
        ));
        vm.typing_registry
            .register_nominal_binding(int_declaration.clone(), vm.universe.classes.int_class);
        vm.typing_registry
            .register_nominal_binding(string_declaration.clone(), vm.universe.classes.string_class);
        let pool_id = install_test_callable_metadata_with_types(
            &mut vm,
            vec![test_callable_record(stable_add), identity_record],
            vec![
                TypeNode::Any,
                TypeNode::Unit,
                TypeNode::Nominal { declaration: int_declaration },
                TypeNode::Nominal {
                    declaration: string_declaration,
                },
                TypeNode::Parameter(t_param.clone()),
            ],
            vec![parameter_record],
            vec![generic_signature],
            true,
        );

        // Compile provider detached methods
        let mut provider_lowering = ModuleLoweringSemantics::new(provider_id.clone());
        provider_lowering.detached_methods.insert(
            add_callable.clone(),
            DetachedMethodSpec {
                callable: add_callable.clone(),
                source: DetachedMethodSource::ModuleFunction {
                    module: provider_id.clone(),
                    selector: add_sel,
                },
            },
        );
        provider_lowering.detached_methods.insert(
            id_callable.clone(),
            DetachedMethodSpec {
                callable: id_callable.clone(),
                source: DetachedMethodSource::ModuleFunction {
                    module: provider_id.clone(),
                    selector: id_sel,
                },
            },
        );
        let provider_mod = vm.create_module_with_id(provider_id.clone(), ModuleKind::Module, "provider", "<provider>");
        vm.heap.module_mut(provider_mod).lowering = Some(Arc::new(provider_lowering));
        let provider_closure = vm.compile_closure(provider_mod, provider_source).expect("compile provider");
        vm.run_in_module(provider_mod, provider_closure).expect("run provider");

        // Compile and run client
        let client_source_id = SourceId(client_id.to_string().into_boxed_str());
        let span_of = |needle: &str| -> SourceRange {
            let start = client_source.find(needle).expect("needle in client_source");
            SourceRange::new(start, start + needle.len())
        };
        let add_target = ExecutableInvocationTarget::Behavioral {
            lookup_owner: provider_owner.clone(),
            callable: add_callable.clone(),
            operation: behavioral_operation(&add_callable),
            rest_mode: ExecutableRestMode::None,
        };
        let id_target = ExecutableInvocationTarget::Behavioral {
            lookup_owner: provider_owner,
            callable: id_callable.clone(),
            operation: behavioral_operation(&id_callable),
            rest_mode: ExecutableRestMode::None,
        };
        let recipe_for = |node: TypeNodeId| {
            Some(Arc::new(RuntimeCallEnvironmentRecipe {
                callable: stable_id.clone(),
                bindings: Box::new([(
                    t_param.clone(),
                    RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base {
                        pool: MetadataPoolId(pool_id.0),
                        node,
                    }),
                )]),
                conformance_slots: Box::new([]),
            }))
        };

        let mut client_lowering = ModuleLoweringSemantics::new(client_id.clone());
        client_lowering.resolved_invocations.insert(
            LoweringSite::new(client_source_id.clone(), span_of("add(2, 5)"), LoweringSiteKind::ResolvedInvoke),
            ResolvedInvocationSpec {
                target: add_target.clone(),
                arity: 2,
                call_environment_recipe: None,
            },
        );
        client_lowering.resolved_invocations.insert(
            LoweringSite::new(client_source_id.clone(), span_of("provider.add(4, 9)"), LoweringSiteKind::ResolvedInvoke),
            ResolvedInvocationSpec {
                target: add_target,
                arity: 2,
                call_environment_recipe: None,
            },
        );
        client_lowering.resolved_invocations.insert(
            LoweringSite::new(client_source_id.clone(), span_of("identity(42)"), LoweringSiteKind::ResolvedInvoke),
            ResolvedInvocationSpec {
                target: id_target.clone(),
                arity: 1,
                call_environment_recipe: recipe_for(TypeNodeId(2)),
            },
        );
        client_lowering.resolved_invocations.insert(
            LoweringSite::new(client_source_id, span_of("identity(\"hello\")"), LoweringSiteKind::ResolvedInvoke),
            ResolvedInvocationSpec {
                target: id_target,
                arity: 1,
                call_environment_recipe: recipe_for(TypeNodeId(3)),
            },
        );

        let client_mod = vm.create_module_with_id(client_id, ModuleKind::Module, "client", "<client>");
        vm.heap.module_mut(client_mod).lowering = Some(Arc::new(client_lowering));
        let client_closure = vm.compile_closure(client_mod, client_source).expect("compile client");
        vm.run_in_module(client_mod, client_closure).expect("run client");

        let read_global = |vm: &VM, name: &str| -> Value {
            let sym = vm.interner.find(name).expect("global symbol");
            let slot = vm.heap.module(client_mod).slot_of(sym).expect("global slot");
            vm.heap.module(client_mod).globals[slot]
        };
        assert_eq!(read_global(&vm, "importedSum").as_int(), Some(5));
        assert_eq!(read_global(&vm, "qualifiedSum").as_int(), Some(9));
        assert_eq!(read_global(&vm, "idInt").as_int(), Some(42));
        assert_eq!(read_global(&vm, "idStr").to_string(&vm), "hello");
    }

    #[test]
    fn resolved_generic_identity_checks_the_callee_return_boundary() {
        use crate::bytecode::Bytecode;
        use crate::error::{PhError, RuntimeError, VmDriveError};
        use crate::heap::Object;
        use crate::method::MethodKind;
        use crate::modules::semantic_lowering::{
            DetachedMethodSource, DetachedMethodSpec, ExecutableInvocationTarget, ExecutableRestMode, LoweringSite, LoweringSiteKind, ModuleLoweringSemantics,
            ResolvedInvocationSpec,
        };
        use crate::typing::{MetadataPoolId, RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
        use crate::value::Value;
        use telos_common::range::SourceRange;
        use telos_common::selector::{Selector, SelectorSlot};
        use telos_modules::SourceId;
        use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable_with_context;
        use telos_type_meta::type_node::{TypeNode, TypeNodeId};

        let synthetic_project = telos_modules::SyntheticProjectIdAllocator.allocate();
        let provider_id = ModuleId::synthetic(
            synthetic_project,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("generic_provider").expect("valid module component")]),
        );
        let client_id = ModuleId::synthetic(
            synthetic_project,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("generic_client").expect("valid module component")]),
        );
        let provider_source = "export fn identity<T: Type>(_ value: T) -> T { value }\n";
        let client_source = "let identityResult = identity(42)\n";

        let provider_owner = module_behavior_declaration(provider_id.clone());
        let identity_selector = Selector::method("identity", vec![SelectorSlot::Positional]).expect("identity selector");
        let identity_callable = CallableId::new(provider_owner.clone(), identity_selector.clone(), DispatchSide::Instance);
        let projects = Arc::new(ProjectUniverse::new());
        let stable_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);
        let stable_identity = to_stable_callable_with_context(&identity_callable, &stable_context);
        let (identity_record, parameter_record, generic_signature, type_parameter) = generic_identity_test_metadata(stable_identity.clone());

        let mut vm = VM::new();
        vm.pending_metadata_project_universe = Some(projects.clone());
        let int_declaration = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Int,
        ));
        let string_declaration = telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::String,
        ));
        vm.typing_registry
            .register_nominal_binding(int_declaration.clone(), vm.universe.classes.int_class);
        vm.typing_registry
            .register_nominal_binding(string_declaration.clone(), vm.universe.classes.string_class);
        let pool_id = install_test_callable_metadata_with_types(
            &mut vm,
            vec![identity_record],
            vec![
                TypeNode::Any,
                TypeNode::Unit,
                TypeNode::Nominal { declaration: int_declaration },
                TypeNode::Nominal {
                    declaration: string_declaration,
                },
                TypeNode::Parameter(type_parameter.clone()),
            ],
            vec![parameter_record],
            vec![generic_signature],
            false,
        );

        let mut provider_lowering = ModuleLoweringSemantics::new(provider_id.clone());
        provider_lowering.detached_methods.insert(
            identity_callable.clone(),
            DetachedMethodSpec {
                callable: identity_callable.clone(),
                source: DetachedMethodSource::ModuleFunction {
                    module: provider_id.clone(),
                    selector: identity_selector,
                },
            },
        );
        let provider_module = vm.create_module_with_id(provider_id.clone(), ModuleKind::Module, "generic_provider", "<generic-provider>");
        vm.heap.module_mut(provider_module).lowering = Some(Arc::new(provider_lowering));
        let provider_closure = vm.compile_closure(provider_module, provider_source).expect("compile generic provider");
        vm.run_in_module(provider_module, provider_closure).expect("run generic provider");

        let method_ref = *vm.detached_method_objects.get(&identity_callable).expect("compiled identity method");
        let identity_body = match vm.heap.method(method_ref).kind {
            MethodKind::Closure(body) => body,
            kind => panic!("expected compiled identity closure, got {kind:?}"),
        };
        let wrong_return = Value::obj(vm.heap.alloc_string("not an Int".to_owned()));
        let body_chunk = &mut std::rc::Rc::make_mut(&mut vm.heap.closure_mut(identity_body).callable).chunk;
        let wrong_return_constant = u16::try_from(body_chunk.constants.len()).expect("constant index fits bytecode operand");
        body_chunk.constants.push(wrong_return);
        let result_load = body_chunk
            .code
            .iter()
            .rposition(|instruction| *instruction == Bytecode::GetLocal(1))
            .expect("identity body reads its argument for the result");
        body_chunk.code[result_load] = Bytecode::Constant(wrong_return_constant);

        let client_source_id = SourceId(client_id.to_string().into_boxed_str());
        let call_start = client_source.find("identity(42)").expect("identity call in client source");
        let call_site = LoweringSite::new(
            client_source_id.clone(),
            SourceRange::new(call_start, call_start + "identity(42)".len()),
            LoweringSiteKind::ResolvedInvoke,
        );
        let identity_target = ExecutableInvocationTarget::Behavioral {
            lookup_owner: provider_owner,
            callable: identity_callable.clone(),
            operation: crate::modules::semantic_lowering::behavioral_operation(&identity_callable),
            rest_mode: ExecutableRestMode::None,
        };
        let call_environment_recipe = Arc::new(RuntimeCallEnvironmentRecipe {
            callable: stable_identity,
            bindings: Box::new([(
                type_parameter,
                RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base {
                    pool: MetadataPoolId(pool_id.0),
                    node: TypeNodeId(2),
                }),
            )]),
            conformance_slots: Box::new([]),
        });
        let mut client_lowering = ModuleLoweringSemantics::new(client_id.clone());
        client_lowering.resolved_invocations.insert(
            call_site,
            ResolvedInvocationSpec {
                target: identity_target,
                arity: 1,
                call_environment_recipe: Some(call_environment_recipe),
            },
        );
        let client_module = vm.create_module_with_id(client_id, ModuleKind::Module, "generic_client", "<generic-client>");
        vm.heap.module_mut(client_module).lowering = Some(Arc::new(client_lowering));
        let client_closure = vm.compile_closure(client_module, client_source).expect("compile generic client");
        assert!(
            vm.heap
                .closure(client_closure)
                .callable
                .chunk
                .code
                .iter()
                .any(|instruction| matches!(instruction, Bytecode::InvokeResolvedAssociated { .. })),
            "generic identity call must use the resolved associated-call lane"
        );
        let raised = vm
            .run_in_module(client_module, client_closure)
            .expect_err("wrong generic result must raise TypeError");
        let error_value = match raised {
            VmDriveError::Guest(PhError::Runtime(RuntimeError::Raise { error, .. })) => error,
            other => panic!("expected structured runtime TypeError from identity return, got {other:?}"),
        };

        let Object::Data(error_data) = vm.heap.get(error_value.as_obj().expect("TypeError object")) else {
            panic!("expected canonical TypeError data, got {error_value:?}");
        };
        let core_declarations = telos_semantic::core_surface::CoreDeclarationIds::default();
        assert_eq!(
            error_data.descriptor,
            vm.data_registry
                .descriptor_by_declaration(&core_declarations.type_error)
                .expect("canonical TypeError descriptor")
        );
        assert_eq!(
            vm.data_registry
                .descriptor(error_data.descriptor)
                .expect("registered TypeError descriptor")
                .semantic_owner
                .name
                .as_ref(),
            "TypeError"
        );
        let expected_type = vm.get_data_component(error_value, 0).expect("expected result type");
        let Object::Class(expected_class) = vm.heap.get(expected_type.as_obj().expect("expected type class")) else {
            panic!("expected Int class descriptor, got {expected_type:?}");
        };
        assert_eq!(expected_class.name, "Int");
        let actual_type = vm.get_data_component(error_value, 1).expect("actual result type");
        let Object::Class(actual_class) = vm.heap.get(actual_type.as_obj().expect("actual type class")) else {
            panic!("expected String class descriptor, got {actual_type:?}");
        };
        assert_eq!(actual_class.name, "String");

        let site = vm.get_data_component(error_value, 2).expect("result type-check site");
        let variant = vm.runtime_variant_of(site).expect("result site variant");
        let site_descriptor = vm.adt_registry.variant_descriptor(variant).expect("registered result site variant");
        assert_eq!(site_descriptor.semantic_id.owner.name.as_ref(), "TypeCheckSite");
        assert_eq!(site_descriptor.semantic_id.family().unwrap().base_name.as_ref(), "Result");
        let selector = vm.case_payload_at(site, 0).expect("result site selector");
        assert_eq!(vm.decode_selector_value(selector).expect("selector payload").to_string(), "identity(_)");
    }

    #[test]
    fn self_inside_module_function_or_nested_block_is_rejected_by_compiler() {
        use crate::modules::semantic_lowering::{DetachedMethodSource, DetachedMethodSpec, ModuleLoweringSemantics};
        use telos_common::selector::Selector;
        use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable_with_context;

        let mod_id = ModuleId::synthetic(
            telos_modules::SyntheticProjectIdAllocator.allocate(),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("bad_self").expect("valid module component")]),
        );
        let owner = module_behavior_declaration(mod_id.clone());
        let bad_sel = Selector::method("bad", vec![]).expect("bad selector");
        let bad_callable = CallableId::new(owner, bad_sel.clone(), DispatchSide::Instance);
        let projects = Arc::new(ProjectUniverse::new());
        let stable_ctx = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);

        for source in ["fn bad() -> Object { self }\n", "fn bad() -> Object { let f = || self; f() }\n"] {
            let mut vm = VM::new_kernel();
            vm.pending_metadata_project_universe = Some(projects.clone());
            let _pool = install_test_callable_metadata(&mut vm, vec![test_callable_record(to_stable_callable_with_context(&bad_callable, &stable_ctx))]);
            let mut lowering = ModuleLoweringSemantics::new(mod_id.clone());
            lowering.detached_methods.insert(
                bad_callable.clone(),
                DetachedMethodSpec {
                    callable: bad_callable.clone(),
                    source: DetachedMethodSource::ModuleFunction {
                        module: mod_id.clone(),
                        selector: bad_sel.clone(),
                    },
                },
            );
            let module_obj = vm.create_module_with_id(mod_id.clone(), ModuleKind::Module, "bad_self", "<test>");
            vm.heap.module_mut(module_obj).lowering = Some(Arc::new(lowering));
            let err = vm
                .compile_closure(module_obj, source)
                .expect_err("self inside module function must be rejected");
            assert!(
                err.to_string().contains("`self` is unavailable in module functions"),
                "unexpected compiler error: {err}"
            );
        }
    }

    #[test]
    fn module_behavior_holder_and_projection_methods_dispatch_dynamically() {
        use crate::modules::semantic_lowering::{DetachedMethodSource, DetachedMethodSpec, ModuleLoweringSemantics};
        use crate::value::Value;
        use telos_common::selector::{Selector, SelectorSlot};
        use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable_with_context;

        let syn_proj = telos_modules::SyntheticProjectIdAllocator.allocate();
        let provider_id = ModuleId::synthetic(
            syn_proj,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("provider").expect("valid module component")]),
        );
        let pkg_id = ModuleId::synthetic(
            syn_proj,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("pkg").expect("valid module component")]),
        );
        let client_id = ModuleId::synthetic(
            syn_proj,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("client").expect("valid module component")]),
        );

        let provider_source = "\
export let mut count = 10
export fn add(_ a: Int, _ b: Int) -> Int {
    b
}
fn parse(_ v: Int) -> Int {
    v
}
export parse(_) as decode
fn secret() -> Int {
    99
}
";
        let provider_ast = parse(provider_source, 0).program;
        let provider_unlinked = InterfaceBuilder::build(provider_id.clone(), ModuleKind::Module, &provider_ast).expect("provider interface");

        let provider_owner = module_behavior_declaration(provider_id.clone());
        let add_sel = Selector::method("add", vec![SelectorSlot::Positional, SelectorSlot::Positional]).expect("add selector");
        let parse_sel = Selector::method("parse", vec![SelectorSlot::Positional]).expect("parse selector");
        let secret_sel = Selector::method("secret", vec![]).expect("secret selector");

        let add_callable = CallableId::new(provider_owner.clone(), add_sel.clone(), DispatchSide::Instance);
        let parse_callable = CallableId::new(provider_owner.clone(), parse_sel.clone(), DispatchSide::Instance);
        let secret_callable = CallableId::new(provider_owner, secret_sel.clone(), DispatchSide::Instance);

        let projects = Arc::new(ProjectUniverse::new());
        let linker = ModuleLinker::new(projects.clone(), BTreeMap::from([(provider_id.clone(), provider_unlinked)]));
        let linked = linker.link(provider_id.clone(), &BTreeMap::new()).expect("link provider");
        let provider_linked_iface = linked.modules[&provider_id].interface.clone();

        let stable_ctx = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects);

        let mut vm = VM::new_kernel();
        vm.pending_metadata_project_universe = Some(projects.clone());
        let _pool = install_test_callable_metadata(
            &mut vm,
            vec![
                test_callable_record(to_stable_callable_with_context(&add_callable, &stable_ctx)),
                test_callable_record(to_stable_callable_with_context(&parse_callable, &stable_ctx)),
                test_callable_record(to_stable_callable_with_context(&secret_callable, &stable_ctx)),
            ],
        );

        let provider_mod = vm.create_module_with_id(provider_id.clone(), ModuleKind::Module, "provider", "<provider>");
        let pkg_mod = vm.create_module_with_id(pkg_id.clone(), ModuleKind::Package, "pkg", "<pkg>");
        let client_mod = vm.create_module_with_id(client_id.clone(), ModuleKind::Module, "client", "<client>");

        // Verify P7: synthetic behavior_class holder invariants
        let provider_holder = vm.heap.module(provider_mod).behavior_class();
        let pkg_holder = vm.heap.module(pkg_mod).behavior_class();
        assert_eq!(Value::obj(provider_mod).class(&vm), provider_holder);
        assert_eq!(Value::obj(pkg_mod).class(&vm), pkg_holder);
        assert_ne!(provider_holder, pkg_holder);
        assert_eq!(vm.heap.class(provider_holder).superclass, Some(vm.universe.classes.module_class));
        assert_eq!(vm.heap.class(pkg_holder).superclass, Some(vm.universe.classes.package_class));
        let provider_meta = vm.heap.class(provider_holder).class;
        assert_eq!(vm.heap.class(provider_meta).class, vm.universe.classes.metaclass_class);
        assert_eq!(
            vm.heap.class(provider_meta).superclass,
            Some(vm.heap.class(vm.universe.classes.module_class).class)
        );

        let mut provider_lowering = ModuleLoweringSemantics::new(provider_id.clone());
        for (callable, sel) in [(&add_callable, &add_sel), (&parse_callable, &parse_sel), (&secret_callable, &secret_sel)] {
            provider_lowering.detached_methods.insert(
                callable.clone(),
                DetachedMethodSpec {
                    callable: callable.clone(),
                    source: DetachedMethodSource::ModuleFunction {
                        module: provider_id.clone(),
                        selector: sel.clone(),
                    },
                },
            );
        }
        vm.heap.module_mut(provider_mod).lowering = Some(Arc::new(provider_lowering));
        vm.materialize_legacy_getter_projection_from_routes(&provider_id, &provider_linked_iface)
            .expect("materialize binding routes");
        let provider_closure = vm.compile_closure(provider_mod, provider_source).expect("compile provider");
        vm.materialize_module_function_routes_for_module(&provider_id, &provider_linked_iface)
            .expect("materialize function routes");
        vm.run_in_module(provider_mod, provider_closure).expect("run provider");

        // Verify P13 GC survival: force a full mark-sweep before dynamic sends!
        vm.force_gc();

        // Verify P8: dynamic dispatch on module receiver from an external client module
        let m_sym = vm.interner.intern("m");
        vm.define_global(client_mod, m_sym, Value::obj(provider_mod)).expect("define m");
        let client_source = "\
let initialCount = m.count
m.count = 42
let updatedCount = m.count
let dynamicSum = m.add(3, 8)
let aliasedDecode = m.decode(77)
";
        let client_closure = vm.compile_closure(client_mod, client_source).expect("compile client");
        vm.run_in_module(client_mod, client_closure).expect("run client dynamic sends");

        let read_client = |vm: &VM, name: &str| -> Value {
            let sym = vm.interner.find(name).expect("global symbol");
            let slot = vm.heap.module(client_mod).slot_of(sym).expect("global slot");
            vm.heap.module(client_mod).globals[slot]
        };
        assert_eq!(read_client(&vm, "initialCount").as_int(), Some(10));
        assert_eq!(read_client(&vm, "updatedCount").as_int(), Some(42));
        assert_eq!(read_client(&vm, "dynamicSum").as_int(), Some(8));
        assert_eq!(read_client(&vm, "aliasedDecode").as_int(), Some(77));

        // Verify unexported `secret()` is denied externally via `member.module_access`
        let client_authority = (None, vm.access_origin_for_module(client_mod));
        let secret_sym = vm.interner.intern("secret()");
        let secret_method = Value::obj(provider_mod).lookup_method(&vm, secret_sym).expect("secret() installed on holder");
        let err = vm
            .authorize_method_access_as(secret_method, client_authority.0, client_authority.1)
            .expect_err("external dynamic send to unexported module function must fail");
        assert!(
            err.to_string().contains("member.module_access"),
            "expected member.module_access denial, got: {err}"
        );
        let provider_authority = (None, vm.access_origin_for_module(provider_mod));
        vm.authorize_method_access_as(secret_method, provider_authority.0, provider_authority.1)
            .expect("same-module dynamic send to internal module function must be allowed");
    }

    #[test]
    fn static_constant_compound_descriptors_materialize_lazily_on_first_read_and_cache() {
        use crate::modules::semantic_lowering::{ModuleLoweringSemantics, StaticConstantLoweringSpec};
        use crate::value::Value;
        use telos_semantic::materialization::{MaterializationDescriptor, SequenceMaterializationKind};
        use telos_semantic::static_constant::StaticConstantId;
        use telos_semantic::static_value::StaticInt;

        let syn_proj = telos_modules::SyntheticProjectIdAllocator.allocate();
        let provider_id = ModuleId::synthetic(
            syn_proj,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("provider").expect("valid module component")]),
        );
        let client_id = ModuleId::synthetic(
            syn_proj,
            ModulePath::from_components(vec![ModuleComponent::from_identifier("client").expect("valid module component")]),
        );

        let provider_source = "\
export const SEQ = [10, 20]
fn readLocalSeq() -> Object {
    SEQ
}
export readLocalSeq()
";
        let provider_ast = parse(provider_source, 0).program;
        let provider_unlinked = InterfaceBuilder::build(provider_id.clone(), ModuleKind::Module, &provider_ast).expect("provider interface");

        let client_source = "\
from provider import SEQ
fn readImportedSeq() -> Object {
    SEQ
}
";
        let client_ast = parse(client_source, 0).program;
        let client_unlinked = InterfaceBuilder::build(client_id.clone(), ModuleKind::Module, &client_ast).expect("client interface");

        let projects = Arc::new(ProjectUniverse::new());
        let linker = ModuleLinker::new(
            projects.clone(),
            BTreeMap::from([(provider_id.clone(), provider_unlinked), (client_id.clone(), client_unlinked)]),
        );
        let linked = linker
            .link(
                client_id.clone(),
                &BTreeMap::from([((client_id.clone(), "provider".to_owned()), provider_id.clone())]),
            )
            .expect("link provider and client");
        let executable = ExecutableLinkedProgram::from_conservative_link(linked).expect("executable link");
        let provider_exec = executable.modules[&provider_id].clone();
        let client_exec = executable.modules[&client_id].clone();

        let mut vm = VM::new_kernel();
        vm.pending_metadata_project_universe = Some(projects);
        let provider_mod = vm.create_module_with_id(provider_id.clone(), ModuleKind::Module, "provider", "<provider>");
        let client_mod = vm.create_module_with_id(client_id.clone(), ModuleKind::Module, "client", "<client>");

        let seq_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(provider_id.clone(), "SEQ"),
            descriptor: MaterializationDescriptor::Sequence {
                kind: SequenceMaterializationKind::Vector,
                elements: Arc::from([
                    MaterializationDescriptor::Int(StaticInt::Small(10)),
                    MaterializationDescriptor::Int(StaticInt::Small(20)),
                ]),
            },
            runtime_descriptor: None,
        };
        let mut provider_lowering = ModuleLoweringSemantics::new(provider_id.clone());
        provider_lowering.static_constants.insert("SEQ".to_owned(), seq_spec);
        vm.heap.module_mut(provider_mod).lowering = Some(Arc::new(provider_lowering));

        // Link and compile both provider and client without executing a read of `SEQ` yet
        vm.materialize_linked_authority_for_module(&provider_id, &provider_exec.linked_reads, &provider_exec.interface)
            .expect("materialize provider linked authority");
        vm.materialize_linked_authority_for_module(&client_id, &client_exec.linked_reads, &client_exec.interface)
            .expect("materialize client linked authority");
        let _provider_closure = vm
            .compile_closure(provider_mod, "let f = || SEQ\n")
            .expect("compile owner-local closure referencing SEQ without eager materialization");

        // Verify P9 laziness: neither linking nor compiling `SEQ` materialized the vector on the heap!
        let seq_sym = vm.interner.intern("SEQ");
        assert!(
            !vm.heap.module(provider_mod).static_constants.contains_key(&seq_sym),
            "static constant SEQ must remain unmaterialized after linking and compilation"
        );

        // First read via dynamic projection method `m.SEQ` materializes and caches the vector
        let m_sym = vm.interner.intern("m");
        vm.define_global(client_mod, m_sym, Value::obj(provider_mod)).expect("define m");
        let read_closure = vm
            .compile_closure(client_mod, "let first = m.SEQ\nlet second = m.SEQ\n")
            .expect("compile dynamic reads");
        vm.run_in_module(client_mod, read_closure).expect("run dynamic reads");

        assert!(
            vm.heap.module(provider_mod).static_constants.contains_key(&seq_sym),
            "static constant SEQ must be cached after first read"
        );
        let read_client = |vm: &VM, name: &str| -> Value {
            let sym = vm.interner.find(name).expect("global symbol");
            let slot = vm.heap.module(client_mod).slot_of(sym).expect("global slot");
            vm.heap.module(client_mod).globals[slot]
        };
        let first = read_client(&vm, "first");
        let second = read_client(&vm, "second");
        assert_eq!(first, second, "repeated reads must reuse the cached materialized object");
    }

    #[test]
    fn runtime_intrinsic_structural_deferred_multiply() {
        use crate::bytecode::Bytecode;
        use crate::heap::Object;
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        let mut vm = crate::vm::VM::new();
        let source: Arc<str> = "fn forcingMul(_ a: Int, _ b: Int) -> Int { a * b }
let result = forcingMul(6, 7)
"
        .into();
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source)).expect("compile forcing slice");
        vm.run_compiled(&program).expect("execute forcing slice");
        let callable = vm
            .detached_method_objects
            .values()
            .find_map(|reference| {
                let Object::Method(method) = vm.heap.get(*reference) else {
                    return None;
                };
                let crate::method::MethodKind::Closure(closure) = method.kind else {
                    return None;
                };
                let callable = &vm.heap.closure(closure).callable;
                vm.resolve_symbol(callable.name_sym).starts_with("forcingMul").then_some(callable)
            })
            .expect("compiled forcingMul callable");
        let code = &callable.chunk.code;
        let (ip, miss_offset) = code
            .iter()
            .enumerate()
            .find_map(|(ip, op)| match op {
                Bytecode::TryRuntimeIntrinsic { operands: 2, miss_offset, .. } => Some((ip, *miss_offset)),
                _ => None,
            })
            .expect("multiplication must emit a guarded intrinsic");
        let cold = usize::try_from(ip as i64 + 1 + i64::from(miss_offset)).expect("positive cold target");
        let terminal = code.iter().position(|op| matches!(op, Bytecode::Return)).expect("hot return");
        assert!(ip < terminal && terminal < cold);
        // This forcing function has two argument reads, one intrinsic, and
        // one Return: no generic preservation, reload or candidate traffic.
        assert_eq!(ip, 2, "only operand producers precede the intrinsic: {code:?}");
        assert_eq!(terminal, ip + 1, "hit must fall directly into Return");
        assert!(matches!(&code[..ip], [Bytecode::GetLocal(a), Bytecode::GetLocal(b)] if a != b));
        assert!(!code[..=terminal].iter().any(|op| matches!(
            op,
            Bytecode::ReserveScratchLocal(_)
                | Bytecode::ReleaseScratchLocal(_)
                | Bytecode::SetLocal(_)
                | Bytecode::Pop
                | Bytecode::BilateralPreferReflected(_)
                | Bytecode::TryInvokeExact { .. }
                | Bytecode::ArmBilateralCandidate { .. }
                | Bytecode::DisarmBilateralCandidate
                | Bytecode::RaiseUnsupported { .. }
                | Bytecode::ValidateOrdering { .. }
        )));
        let Bytecode::ReserveScratchLocal(left) = code[cold] else {
            panic!("missing cold left scratch");
        };
        let Bytecode::ReserveScratchLocal(right) = code[cold + 1] else {
            panic!("missing cold right scratch");
        };
        assert_eq!(right, left + 1);
        assert!(
            matches!(&code[cold + 2..cold + 6], [Bytecode::SetLocal(r), Bytecode::Pop, Bytecode::SetLocal(l), Bytecode::Pop] if *r == right && *l == left),
            "cold preservation order: {code:?}"
        );
        assert!(
            matches!(&code[cold + 6..cold + 8], [Bytecode::GetLocal(l), Bytecode::GetLocal(r)] if *l == left && *r == right),
            "cold operand reload order: {code:?}"
        );
        assert!(
            !code[..=terminal]
                .iter()
                .any(|op| matches!(op, Bytecode::GetLocal(slot) if *slot == left || *slot == right))
        );
        assert!(callable.max_slots > usize::from(right));
        assert!(callable.local_names.iter().all(|name| !vm.resolve_symbol(*name).starts_with("$bilateral")));
        assert!(code[cold..].windows(3).enumerate().any(|(offset, ops)| matches!(ops, [Bytecode::ReleaseScratchLocal(r), Bytecode::ReleaseScratchLocal(l), Bytecode::Jump(delta)] if *r == right && *l == left && (cold + offset + 3) as i64 + i64::from(*delta) == (ip + 1) as i64)));
    }

    #[test]
    fn bilateral_int_operators_emit_try_runtime_intrinsic() {
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        let mut vm = crate::vm::VM::new();
        let source: Arc<str> = "\
fn calc(_ a: Int, _ b: Int) -> Int {
    if a < b { a * b + 1 } else { a - b }
}
fn divmod(_ a: Int, _ b: Int) -> Int {
    (a ~/ b) * 10 + (a % b)
}
let out = calc(6, 7)
let out2 = calc(10, 3)
let out3 = divmod(-5, 2)
"
        .into();
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source)).expect("compile");
        let entry_id = program.initialization_order.last().expect("entry");
        vm.run_compiled(&program).expect("run");
        let mod_obj = vm.module_registry.get(entry_id).unwrap().object;
        let out_sym = vm.interner.find("out").expect("out");
        let out_slot = vm.heap.module(mod_obj).slot_of(out_sym).expect("slot");
        assert_eq!(vm.heap.module(mod_obj).globals[out_slot].as_int(), Some(43));
        let out2_sym = vm.interner.find("out2").expect("out2");
        let out2_slot = vm.heap.module(mod_obj).slot_of(out2_sym).expect("slot2");
        assert_eq!(vm.heap.module(mod_obj).globals[out2_slot].as_int(), Some(7));
        let out3_sym = vm.interner.find("out3").expect("out3");
        let out3_slot = vm.heap.module(mod_obj).slot_of(out3_sym).expect("slot3");
        assert_eq!(vm.heap.module(mod_obj).globals[out3_slot].as_int(), Some(-29));
    }
}

struct ExtractedInterpolation<'a> {
    literals: Vec<Box<str>>,
    holes: Vec<&'a Expr>,
    is_debug: Vec<bool>,
    format_specs: Vec<telos_semantic::console_intrinsic::FormatSpec>,
}

/// Flattens a parser-desugared string interpolation chain
/// (`"lit" + hole.toString + "lit" ...`) into literal segments, hole
/// expressions, and parsed [`FormatSpec`]s so `print`/`eprint`/`TextWriter#write`
/// and standalone interpolations can fuse directly into `InvokeIntrinsic` with
/// zero intermediate `Object::Str` allocations.
fn extract_interpolation_template(expr: &Expr) -> Option<ExtractedInterpolation<'_>> {
    let mut literals: Vec<Box<str>> = Vec::new();
    let mut holes: Vec<&Expr> = Vec::new();
    let mut is_debug: Vec<bool> = Vec::new();
    let mut format_specs: Vec<telos_semantic::console_intrinsic::FormatSpec> = Vec::new();
    let mut pending = String::new();

    fn walk<'a>(
        node: &'a Expr,
        literals: &mut Vec<Box<str>>,
        holes: &mut Vec<&'a Expr>,
        is_debug: &mut Vec<bool>,
        format_specs: &mut Vec<telos_semantic::console_intrinsic::FormatSpec>,
        pending: &mut String,
    ) -> bool {
        match node {
            Expr::String { value, .. } => {
                pending.push_str(value);
                true
            }
            Expr::GetProperty(get) if get.interpolation_site.is_some() => {
                literals.push(std::mem::take(pending).into_boxed_str());
                holes.push(&get.object);
                let is_dbg = get.property == "toDebug";
                let mut spec = get
                    .format_spec
                    .as_deref()
                    .and_then(|raw| telos_semantic::console_intrinsic::FormatSpec::parse(raw).ok())
                    .unwrap_or_default();
                if is_dbg && spec.fmt_type == telos_semantic::console_intrinsic::FormatType::Default {
                    spec.fmt_type = telos_semantic::console_intrinsic::FormatType::Debug;
                }
                is_debug.push(is_dbg);
                format_specs.push(spec);
                true
            }
            Expr::Binary(bin) if matches!(bin.op, BinaryOp::Add) => {
                walk(&bin.left, literals, holes, is_debug, format_specs, pending) && walk(&bin.right, literals, holes, is_debug, format_specs, pending)
            }
            _ => false,
        }
    }

    if !walk(expr, &mut literals, &mut holes, &mut is_debug, &mut format_specs, &mut pending) || holes.is_empty() {
        return None;
    }
    literals.push(pending.into_boxed_str());
    Some(ExtractedInterpolation {
        literals,
        holes,
        is_debug,
        format_specs,
    })
}

#[cfg(test)]
mod console_fusion_tests {
    use super::*;

    #[test]
    fn extracts_display_and_debug_interpolation_template() {
        let parsed = telos_ast::parse("\"count=\\(x) dbg=\\(y:?)\"", 0);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let expr = match &parsed.program.statements[0] {
            telos_ast::ast::Statement::Expr { expr, .. } => expr,
            other => panic!("expected expr, got {other:?}"),
        };
        let template = extract_interpolation_template(expr).expect("template");
        assert_eq!(template.literals.len(), 3);
        assert_eq!(template.literals[0].as_ref(), "count=");
        assert_eq!(template.literals[1].as_ref(), " dbg=");
        assert_eq!(template.literals[2].as_ref(), "");
        assert_eq!(template.holes.len(), 2);
        assert_eq!(template.is_debug, vec![false, true]);
        assert_eq!(template.format_specs[0], telos_semantic::console_intrinsic::FormatSpec::default());
        assert_eq!(template.format_specs[1].fmt_type, telos_semantic::console_intrinsic::FormatType::Debug);
    }

    #[test]
    fn extracts_format_spec_in_interpolation_template() {
        let parsed = telos_ast::parse("\"hex=\\(n:#06x)\"", 0);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let expr = match &parsed.program.statements[0] {
            telos_ast::ast::Statement::Expr { expr, .. } => expr,
            other => panic!("expected expr, got {other:?}"),
        };
        let template = extract_interpolation_template(expr).expect("template");
        assert_eq!(template.format_specs.len(), 1);
        assert!(template.format_specs[0].alternate);
        assert!(template.format_specs[0].zero_pad);
        assert_eq!(template.format_specs[0].width, Some(6));
        assert_eq!(template.format_specs[0].fmt_type, telos_semantic::console_intrinsic::FormatType::LowerHex);
    }

    #[test]
    fn does_not_fuse_plain_string_concat() {
        let parsed = telos_ast::parse("\"a\" + \"b\"", 0);
        assert!(parsed.errors.is_empty());
        let expr = match &parsed.program.statements[0] {
            telos_ast::ast::Statement::Expr { expr, .. } => expr,
            other => panic!("expected expr, got {other:?}"),
        };
        assert!(extract_interpolation_template(expr).is_none());
    }
}
