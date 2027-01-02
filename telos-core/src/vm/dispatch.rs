use crate::bytecode::{Bytecode, PackAccess, PackSendKind};
use crate::callable::Callable;
use crate::error::VmDriveResult;
use crate::error::{PhError, PhResult, RuntimeError};
use crate::frame::{CallContext, CallFrame, FrameToken};
use crate::heap::BlockObject;
use crate::heap::ClosureObject;
use crate::heap::Upvalue;
use crate::heap::{ObjRef, Object, is_strict_subclass};
use crate::interner::Symbol;
use crate::method::{ArgumentView, InvocationLayout, MethodKind, SignatureKind, decode_selector, encode_selector};
use crate::typing::RuntimeConformanceEntry;
use crate::value::Value;
use crate::value::{FALSE, TRUE};
use crate::vm::control::{ControlStepOutcome, Transfer};
use std::rc::Rc;
use std::sync::Arc;
use telos_common::range::SourceRange;
#[cfg(feature = "vm-trace")]
use tracing::{Level, debug, span};

use super::VM;

/// Result of selecting within an existing, fully initialized route entry.
pub(crate) enum RouteSelection {
    Selected(ObjRef),
    NoAdmittingArm(RouteMissFrontier),
}

/// The first slot at which the previously viable arms stop admitting the call.
pub(crate) struct RouteMissFrontier {
    /// Declaration-local predicate coordinate, used by the certified product.
    pub slot: u16,
    /// Physical caller argument coordinate, used by the structured error.
    pub raw_slot: u16,
    pub actual: Value,
    /// Canonical ranks of the arms that admitted every preceding slot.
    pub viable_ranks: Vec<u16>,
}

#[derive(Clone, Copy)]
struct ConditionalInvocation {
    arity: u8,
    selector: u16,
    declaring_module: u16,
    declaring_name: u16,
    class_side: bool,
    fallback_method: u16,
    call_environment_recipe: u16,
}

/// Transient evidence for the *original* ordinary invocation window. This
/// is created only by bytecode Invoke/InvokeSpecialized; it is not a send
/// contract, and cannot be transported through replacement or replay.
// Also consumed by checked pack activation after its exact lane and physical membership checks.
pub(super) struct ScalarRestArgumentTypes(Box<[Option<crate::typing::RuntimeTypeRef>]>);

/// Evidence one invocation site contributes to its rest captures.
///
/// The argument window itself still has the incoming call shape. Captures are
/// materialized only after generic solving and checked entry, both of which
/// compare that window with the exact incoming selector.
#[derive(Clone, Copy, Default)]
pub(super) struct RestCaptureEvidence<'a> {
    /// Authenticated Tuple whose lanes supplied the window's suffix.
    pub(super) complete_tuple_source: Option<crate::heap::CompleteTupleSource>,
    /// Checked types of the original scalar operands.
    pub(super) scalar_types: Option<&'a ScalarRestArgumentTypes>,
}

impl VM {
    fn scalar_rest_argument_types(
        &mut self,
        candidate: &crate::chunk::ActualScalarSiteCandidate,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
    ) -> Result<Option<ScalarRestArgumentTypes>, RuntimeError> {
        use crate::typing::membership::{ReflectedMembership, reflected_value_membership};
        use crate::typing::{RuntimeTypeEnvironmentId, RuntimeTypeRecipe};
        let count = positional_count
            .checked_add(labels.len())
            .ok_or_else(|| RuntimeError::Internal("scalar argument census overflow".into()))?;
        if count != candidate.contributions.len()
            || self.stack.len().checked_sub(receiver_idx + 1) != Some(count)
            || !candidate.contributions[..positional_count].iter().all(|slot| slot.label.is_none())
            || !candidate.contributions[positional_count..]
                .iter()
                .zip(labels)
                .all(|(slot, label)| slot.label.as_deref() == Some(self.resolve_symbol(*label)))
        {
            return Err(RuntimeError::Internal("scalar candidate disagrees with original invocation window".into()));
        }
        // First slice: closed recipes only. A template needs independent
        // caller-environment admission, not the callee's formal environment.
        if candidate
            .contributions
            .iter()
            .any(|slot| matches!(slot.recipe, Some(RuntimeTypeRecipe::Template(_))))
            || candidate.contributions.iter().all(|slot| slot.recipe.is_none())
        {
            return Ok(None);
        }
        let env = self
            .runtime_type_environments
            .get(RuntimeTypeEnvironmentId::EMPTY)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("empty runtime type environment missing".into()))?;
        let mut types = Vec::with_capacity(count);
        for (i, slot) in candidate.contributions.iter().enumerate() {
            let Some(recipe) = slot.recipe else {
                types.push(None);
                continue;
            };
            let Some(ty) = crate::typing::instantiate_ground_type_recipe(recipe, &env, &mut self.runtime_typing_context, &self.typing_registry) else {
                return Ok(None);
            };
            let value = self.stack[receiver_idx + 1 + i];
            // Defense in depth. Membership does not create authority: the
            // compiler or admitted artifact supplied the actual checked type.
            match reflected_value_membership(self, value, ty) {
                ReflectedMembership::Member => types.push(Some(ty)),
                ReflectedMembership::Unavailable => return Ok(None),
                ReflectedMembership::NotMember => return Err(RuntimeError::Internal("original scalar operand contradicts checked type".into())),
            }
        }
        Ok(Some(ScalarRestArgumentTypes(types.into_boxed_slice())))
    }

    pub(crate) fn pack_builder_error(&self, kind: crate::heap::PackBuilderKind, error: crate::heap::PackBuilderError) -> RuntimeError {
        match error {
            crate::heap::PackBuilderError::DuplicateLabel(label) => {
                let label = self.resolve_symbol(label).to_owned();
                match kind {
                    crate::heap::PackBuilderKind::Tuple => RuntimeError::DuplicateProductLabel { product: "Tuple label", label },
                    crate::heap::PackBuilderKind::Argument => RuntimeError::DuplicateArgumentLabel { label },
                }
            }
            crate::heap::PackBuilderError::MissingPendingLabel => RuntimeError::Internal("pack fill without a reserved label".into()),
            crate::heap::PackBuilderError::PendingLabelExists => RuntimeError::Internal("pack contribution attempted while a label is pending".into()),
            crate::heap::PackBuilderError::AlreadyConsumed => RuntimeError::Internal("pack builder already consumed".into()),
        }
    }

    /// Captures a rest Pack from already-evaluated positional arguments and labeled argument entries.
    ///
    /// Empty lanes normalize directly to `Value::empty_pack()`.
    /// Otherwise, allocates an immutable root Pack object.
    pub fn capture_rest_pack(&mut self, positionals: &[Value], labeled: &[(Symbol, Value)]) -> PhResult<Value> {
        self.capture_rest_pack_owned(positionals.to_vec(), labeled.to_vec())
    }

    /// Captures owned staging buffers without copying them again at the VM
    /// rest-binding boundary.
    pub fn capture_rest_pack_owned(&mut self, positionals: Vec<Value>, labeled: Vec<(Symbol, Value)>) -> PhResult<Value> {
        if positionals.is_empty() && labeled.is_empty() {
            return Ok(Value::unit());
        }
        crate::vm_counter!(self, tuple.virtual_rest_materializations);
        crate::product::finish_tuple(self, positionals, labeled).map_err(|error| crate::product::runtime_error(self, "Tuple label", error).into())
    }

    /// Captures a positional rest Tuple from already-evaluated positional arguments.
    pub fn capture_positional_rest_pack(&mut self, positionals: &[Value]) -> PhResult<Value> {
        if positionals.is_empty() {
            return Ok(Value::unit());
        }
        self.capture_positional_rest_pack_owned(positionals.to_vec())
    }

    /// Captures an owned positional staging buffer without copying it again.
    pub fn capture_positional_rest_pack_owned(&mut self, positionals: Vec<Value>) -> PhResult<Value> {
        if positionals.is_empty() {
            return Ok(Value::unit());
        }
        crate::vm_counter!(self, tuple.virtual_rest_materializations);
        crate::product::finish_tuple(self, positionals, Vec::new()).map_err(|error| crate::product::runtime_error(self, "Tuple label", error).into())
    }

    /// Captures a labeled rest Tuple from already-evaluated labeled argument entries.
    pub fn capture_labeled_rest_pack(&mut self, labeled: &[(Symbol, Value)]) -> PhResult<Value> {
        if labeled.is_empty() {
            return Ok(Value::unit());
        }
        self.capture_labeled_rest_pack_owned(labeled.to_vec())
    }

    /// Captures an owned labeled staging buffer without copying it again.
    pub fn capture_labeled_rest_pack_owned(&mut self, labeled: Vec<(Symbol, Value)>) -> PhResult<Value> {
        if labeled.is_empty() {
            return Ok(Value::unit());
        }
        crate::vm_counter!(self, tuple.virtual_rest_materializations);
        crate::product::finish_tuple(self, Vec::new(), labeled).map_err(|error| crate::product::runtime_error(self, "Tuple label", error).into())
    }

    /// Returns Unit/EmptyPack/Tuple/Pack positional-lane values without invoking ordinary
    /// iteration. The copied lane can safely cross the target append
    /// operation, including any future GC safepoint.
    fn positional_lane(&mut self, value: Value) -> Option<Vec<Value>> {
        if value.is_unit() || value.is_empty_pack() {
            Some(Vec::new())
        } else if let Some(view) = self.tuple_view_value(value) {
            let mut pos = Vec::with_capacity(view.positional_len());
            for i in 0..view.positional_len() {
                pos.push(view.get_positional(i)?);
            }
            Some(pos)
        } else if let Some(id) = value.as_obj() {
            if self.heap.as_metadata_tuple(id).is_some() {
                crate::typing::descriptor_materialize::materialize_metadata_tuple_all(self, id).ok()
            } else if matches!(self.heap.get(id), Object::Tuple(_) | Object::TupleSlice(_)) {
                Some(self.tuple_view(id)?.positionals())
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Executes the conditional call edge carried by one `InvokeConditional`
    /// instruction. Kept as a single private seam so direct bytecode dispatch
    /// can be tested independently from the interpreter's surrounding loop.
    fn invoke_conditional_at(&mut self, callable: &Callable, ip: usize, invocation: ConditionalInvocation) -> VmDriveResult<()> {
        let ConditionalInvocation {
            arity,
            selector,
            declaring_module,
            declaring_name,
            class_side,
            fallback_method,
            call_environment_recipe,
        } = invocation;
        let arity = arity as usize;
        let receiver_idx = self
            .stack
            .len()
            .checked_sub(arity + 1)
            .ok_or(RuntimeError::Internal("stack underflow in InvokeConditional".into()))?;
        let receiver = self.stack[receiver_idx];
        let selector_sym = callable.chunk.constants[selector as usize].as_symbol().map_err(RuntimeError::Internal)?;
        let declaring_module = callable.chunk.constants[declaring_module as usize]
            .as_obj()
            .ok_or_else(|| RuntimeError::Internal("conditional declaring module is not an object".into()))?;
        let declaring_sym = callable.chunk.constants[declaring_name as usize].as_symbol().map_err(RuntimeError::Internal)?;
        let fallback_val = callable.chunk.constants[fallback_method as usize];
        let fallback_method_ref = fallback_val
            .as_obj()
            .ok_or_else(|| RuntimeError::Internal("fallback method is not an object".into()))?;

        let declaring_class_id = self
            .classes
            .get(&crate::vm::ClassKey {
                module: declaring_module,
                name: declaring_sym,
            })
            .copied()
            .map(|class| if class_side { self.heap.class(class).class } else { class });

        let source_range = callable.chunk.span_at(ip);
        let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
        let layout = self.invocation_layout_for_selector(selector_sym, arity)?;
        let rest_base = self.heap.method(fallback_method_ref).signature.rest.is_some().then(|| {
            let base = crate::method::decode_selector(self.resolve_symbol(selector_sym)).0;
            self.interner.intern(&base)
        });
        let override_binding = declaring_class_id.and_then(|declaring_class| {
            let class = receiver.class(self);
            dispatch_world
                .world()
                .lookup_method_with_definer(&self.heap, class, selector_sym)
                .or_else(|| {
                    dispatch_world
                        .world()
                        .lookup_rest_method_with_definer(&self.heap, class, rest_base?)
                        .filter(|(binding, _)| layout.validate_for_signature(&self.heap.method(binding.head()).signature).is_ok())
                })
                .filter(|(_, defining)| is_strict_subclass(&self.heap, *defining, declaring_class))
                .map(|(binding, _)| binding)
        });

        let (method_to_call, type_environment, conformance_environment) = if let Some(binding) = override_binding {
            let method = match self.resolve_world_binding_method_with_layout(&binding, arity, self.current_caller_authority(), Some(&layout))? {
                super::send::WorldBindingResolution::Selected(method) => method,
                super::send::WorldBindingResolution::Consumed => return Ok(()),
            };
            (
                method,
                crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            )
        } else {
            let recipe = callable.chunk.executable_semantics.call_environment_recipe(call_environment_recipe).clone();
            self.validate_specialized_call(&recipe, fallback_method_ref)?;
            (
                fallback_method_ref,
                self.materialize_call_environment(&recipe)?,
                self.materialize_conformance_environment_in_world(&recipe, &dispatch_world)?,
            )
        };

        let foreign_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
        let frames_before = self.frames.len();
        self.call_method_with_selector_as_and_environments(
            &receiver,
            method_to_call,
            arity,
            selector_sym,
            Some(layout),
            source_range,
            self.current_caller_authority(),
            type_environment,
            conformance_environment,
        )?;
        if self.frames.len() > frames_before {
            self.frames.last_mut().unwrap().foreign_receiver_guard = foreign_guard;
        }
        Ok(())
    }

    fn append_positional_values(&mut self, target: Value, values: Vec<Value>) -> Result<(), RuntimeError> {
        let Some(id) = target.as_obj() else {
            return Err(RuntimeError::Internal("positional expansion target is not an object".into()));
        };
        if matches!(self.heap.get(id), Object::PackBuilder(_)) {
            for value in values {
                self.heap.pack_builder_mut(id).push_positional(value);
            }
            return Ok(());
        }
        if matches!(self.heap.get(id), Object::List(_)) {
            for value in values {
                self.heap.list_mut(id).push(value);
            }
            return Ok(());
        }
        if matches!(self.heap.get(id), Object::ArrayLiteralBuilder(_)) {
            for value in values {
                self.heap.array_literal_builder_mut(id).push(value);
            }
            return Ok(());
        }
        Err(RuntimeError::Internal(
            "positional expansion target is not a pack builder, List, or Array builder".into(),
        ))
    }

    fn try_append_tuple_positionals(&mut self, source: Value, target: Value) -> Result<bool, RuntimeError> {
        let Some(values) = self.positional_lane(source) else {
            // The caller owns iteration dispatch. A class method lookup here
            // cannot see a blanket Iterate implementation.
            return Ok(false);
        };
        self.append_positional_values(target, values)?;
        Ok(true)
    }

    /// Copies the ordered labeled lane exposed by a `**` source. The returned
    /// associations own no heap borrows, so destinations may re-enter the VM
    /// while consuming them.
    fn snapshot_labeled_lane(&mut self, source: Value) -> Result<Vec<(Symbol, Value)>, RuntimeError> {
        if source.is_unit() || source.is_empty_record() || source.is_empty_pack() {
            Ok(Vec::new())
        } else if let Some(view) = self.tuple_view_value(source) {
            let mut entries = Vec::with_capacity(view.labeled_len());
            for i in 0..view.labeled_len() {
                let label = view
                    .labels()
                    .get(i)
                    .copied()
                    .ok_or_else(|| RuntimeError::Internal("missing pack label".into()))?;
                let val = view.get_labeled_value(i).ok_or_else(|| RuntimeError::Internal("missing pack value".into()))?;
                entries.push((label, val));
            }
            Ok(entries)
        } else if let Some(id) = source.as_obj() {
            match self.heap.get(id) {
                Object::MetadataTuple(_) => Ok(Vec::new()),
                Object::Tuple(_) | Object::TupleSlice(_) => self
                    .tuple_view(id)
                    .map(|tuple| tuple.labeled_entries())
                    .ok_or_else(|| RuntimeError::Internal("Tuple descriptor is unavailable".into())),
                Object::Record(_) => {
                    let entries = self
                        .record_view(id)
                        .map(|record| record.entries())
                        .ok_or_else(|| RuntimeError::Internal("Record descriptor is unavailable".into()))?;
                    entries
                        .into_iter()
                        .map(|(key, value)| match key {
                            telos_semantic::field_key::FieldKey::Symbol(text) => Ok((self.interner.intern(&text), value)),
                            key => Err(RuntimeError::NonSymbolRecordKeyInExpansion { key: key.to_string() }),
                        })
                        .collect()
                }
                Object::MutMap(_) => self
                    .heap
                    .mut_map(id)
                    .entries()
                    .map(|(key, value)| match key.symbol_value() {
                        Some(label) => Ok((label, value)),
                        None => Err(RuntimeError::NonSymbolMapKeyInExpansion { found: key.type_name() }),
                    })
                    .collect(),
                Object::Map(_) => crate::primitive::persistent_keyed::entry_pairs(&self.heap, self.heap.map(id))
                    .into_iter()
                    .map(|(key, value)| match key.symbol_value() {
                        Some(label) => Ok((label, value)),
                        None => Err(RuntimeError::NonSymbolMapKeyInExpansion { found: key.type_name() }),
                    })
                    .collect(),
                _ => Err(RuntimeError::InvalidStarStarOperand { found: source.type_name() }),
            }
        } else {
            Err(RuntimeError::InvalidStarStarOperand { found: source.type_name() })
        }
    }

    /// Copies Record-compatible labeled fields with their canonical key kind.
    /// Record-to-Record expansion preserves heterogeneous keys; Tuple and Map
    /// contributors retain their existing Symbol-only label contract.
    fn snapshot_record_fields(&self, source: Value) -> Result<Vec<(telos_semantic::field_key::FieldKey, Value)>, RuntimeError> {
        use telos_semantic::field_key::FieldKey;
        if source.is_unit() || source.is_empty_record() || source.is_empty_pack() {
            return Ok(Vec::new());
        }
        if let Some(view) = self.tuple_view_value(source) {
            return Ok(view
                .labeled_entries()
                .into_iter()
                .map(|(label, value)| (FieldKey::symbol(self.resolve_symbol(label)), value))
                .collect());
        }
        let Some(id) = source.as_obj() else {
            return Err(RuntimeError::InvalidStarStarOperand { found: source.type_name() });
        };
        match self.heap.get(id) {
            Object::MetadataTuple(_) => Ok(Vec::new()),
            Object::Tuple(_) | Object::TupleSlice(_) => self
                .tuple_view(id)
                .map(|tuple| {
                    tuple
                        .labeled_entries()
                        .into_iter()
                        .map(|(label, value)| (FieldKey::symbol(self.resolve_symbol(label)), value))
                        .collect()
                })
                .ok_or_else(|| RuntimeError::Internal("Tuple descriptor is unavailable".into())),
            Object::Record(_) => self
                .record_view(id)
                .map(|record| record.entries())
                .ok_or_else(|| RuntimeError::Internal("Record descriptor is unavailable".into())),
            Object::MutMap(_) => self
                .heap
                .mut_map(id)
                .entries()
                .map(|(key, value)| match key.symbol_value() {
                    Some(label) => Ok((FieldKey::symbol(self.resolve_symbol(label)), value)),
                    None => Err(RuntimeError::NonSymbolMapKeyInExpansion { found: key.type_name() }),
                })
                .collect(),
            Object::Map(_) => crate::primitive::persistent_keyed::entry_pairs(&self.heap, self.heap.map(id))
                .into_iter()
                .map(|(key, value)| match key.symbol_value() {
                    Some(label) => Ok((FieldKey::symbol(self.resolve_symbol(label)), value)),
                    None => Err(RuntimeError::NonSymbolMapKeyInExpansion { found: key.type_name() }),
                })
                .collect(),
            _ => Err(RuntimeError::InvalidStarStarOperand { found: source.type_name() }),
        }
    }

    fn dynamic_pack_selector(&mut self, base: Symbol, kind: PackSendKind, positionals: usize, labels: &[Symbol]) -> PhResult<Symbol> {
        let base = self.resolve_symbol(base).to_owned();
        let mut slots = Vec::with_capacity(positionals + labels.len());
        slots.extend(std::iter::repeat_n(None, positionals));
        slots.extend(labels.iter().map(|label| Some(self.resolve_symbol(*label).to_owned())));
        let signature = match kind {
            PackSendKind::Method => SignatureKind::Method(u8::try_from(slots.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                found: slots.len(),
                limit: u8::MAX as usize,
            })?),
            PackSendKind::SubscriptGet => SignatureKind::SubscriptGet(u8::try_from(slots.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                found: slots.len(),
                limit: u8::MAX as usize,
            })?),
            PackSendKind::SubscriptSet => SignatureKind::SubscriptSet(u8::try_from(slots.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                found: slots.len(),
                limit: u8::MAX as usize,
            })?),
        };
        Ok(self.interner.intern(&encode_selector(&base, &slots, signature)))
    }

    fn invoke_dynamic_selector(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        arity: usize,
        source_range: SourceRange,
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<()> {
        let layout = self.invocation_layout_for_selector(selector, arity)?;
        self.dispatch_selector_window_as_at_site(receiver_idx, selector, layout, source_range, self.current_caller_authority(), send_site)
            .map(|_| ())
    }

    /// Rewrites an accepted incoming pack into declaration-local slots before
    /// entering the closure frame. The raw pack never becomes visible to user
    /// bytecode.
    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(crate) fn call_rest_method_as(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
    ) -> VmDriveResult<()> {
        self.call_rest_method_as_with_environments(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            source_range,
            caller_authority,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn call_rest_method_as_with_environments(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        let caller_selector = self.heap.method(method).signature.selector;
        self.call_rest_method_as_with_environments_at_site(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            caller_selector,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            None,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn call_rest_method_as_with_environments_at_site(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        caller_selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        complete_tuple_source: Option<crate::heap::CompleteTupleSource>,
        scalar_types: Option<&ScalarRestArgumentTypes>,
    ) -> VmDriveResult<()> {
        let arity = self.stack.len() - receiver_idx - 1;
        // The source Tuple is no longer on the stack, and admission may allocate
        // before the capture consumes it.
        let depth = self.temp_root_depth();
        if let Some(source) = complete_tuple_source {
            self.push_temp_root(source.value);
        }
        let result = self.call_rest_method_with_capture_evidence(
            receiver,
            method,
            arity,
            caller_selector,
            InvocationLayout::ordinary(positional_count, labels.to_vec().into_boxed_slice()),
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            RestCaptureEvidence {
                complete_tuple_source,
                scalar_types,
            },
        );
        self.truncate_temp_roots(depth);
        result
    }

    /// Replaces an admitted incoming window with the declaration-local slots of
    /// `closure`. This must be the last step before its frame is entered.
    pub(super) fn capture_rest_arguments(
        &mut self,
        receiver_idx: usize,
        incoming: &InvocationLayout,
        rest: &crate::method::RestLayout,
        closure: crate::heap::ObjRef,
        evidence: RestCaptureEvidence<'_>,
    ) -> VmDriveResult<()> {
        self.reshape_rest_method_arguments_with_authority(
            receiver_idx,
            incoming.structural_positionals(),
            incoming.labels(),
            rest,
            Some(closure),
            evidence.complete_tuple_source,
            evidence.scalar_types,
        )
    }

    pub(super) fn reshape_rest_method_arguments(
        &mut self,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        layout: &crate::method::RestLayout,
        method_closure: Option<crate::heap::ObjRef>,
    ) -> VmDriveResult<()> {
        self.reshape_rest_method_arguments_with_source(receiver_idx, positional_count, labels, layout, method_closure, None)
    }

    fn reshape_rest_method_arguments_with_source(
        &mut self,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        layout: &crate::method::RestLayout,
        method_closure: Option<crate::heap::ObjRef>,
        complete_tuple_source: Option<crate::heap::CompleteTupleSource>,
    ) -> VmDriveResult<()> {
        self.reshape_rest_method_arguments_with_authority(receiver_idx, positional_count, labels, layout, method_closure, complete_tuple_source, None)
    }

    fn reshape_rest_method_arguments_with_authority(
        &mut self,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        layout: &crate::method::RestLayout,
        method_closure: Option<crate::heap::ObjRef>,
        complete_tuple_source: Option<crate::heap::CompleteTupleSource>,
        scalar_types: Option<&ScalarRestArgumentTypes>,
    ) -> VmDriveResult<()> {
        let arguments = self.stack[receiver_idx + 1..].to_vec();
        if let Some(types) = scalar_types {
            if complete_tuple_source.is_some() || positional_count.checked_add(labels.len()) != Some(arguments.len()) || types.0.len() != arguments.len() {
                return Err(RuntimeError::Internal("scalar argument authority disagrees with rest window".into()).into());
            }
        }
        // Authenticate the recorded lane suffix against the actual invocation
        // before deriving a view. Prefix operands have independent authority.
        if let Some(source) = complete_tuple_source {
            let view = self
                .tuple_view_value(source.value)
                .ok_or_else(|| RuntimeError::Internal("complete expansion source is not a Tuple view".into()))?;
            let ps = source.positional_start;
            let ls = source.labeled_start;
            if ps.checked_add(view.positional_len()) != Some(positional_count)
                || ls.checked_add(view.labels().len()) != Some(labels.len())
                || positional_count.checked_add(labels.len()) != Some(arguments.len())
                || view.labels() != &labels[ls..]
                || arguments[ps..positional_count]
                    .iter()
                    .chain(arguments[positional_count + ls..].iter())
                    .enumerate()
                    .any(|(i, v)| view.get(i).is_none_or(|x| x.raw_words() != v.raw_words()))
            {
                return Err(RuntimeError::Internal("complete expansion source disagrees with invocation window".into()).into());
            }
        }
        let project = |vm: &mut VM, ps: usize, pn: usize, ls: usize, ln: usize| -> PhResult<Option<Value>> {
            if let Some(types) = scalar_types {
                let pos_end = ps
                    .checked_add(pn)
                    .filter(|&end| end <= positional_count)
                    .ok_or_else(|| RuntimeError::Internal("invalid scalar positional residual".into()))?;
                let lab_end = ls
                    .checked_add(ln)
                    .filter(|&end| end <= labels.len())
                    .ok_or_else(|| RuntimeError::Internal("invalid scalar labeled residual".into()))?;
                let residual_types = types.0[ps..pos_end]
                    .iter()
                    .chain(&types.0[positional_count + ls..positional_count + lab_end])
                    .copied()
                    .collect::<Vec<_>>();
                if residual_types.iter().any(Option::is_some) {
                    let labeled = labels[ls..lab_end]
                        .iter()
                        .copied()
                        .zip(arguments[positional_count + ls..positional_count + lab_end].iter().copied())
                        .collect();
                    crate::vm_counter!(vm, tuple.virtual_rest_materializations);
                    return crate::product::finish_tuple_with_component_types(vm, arguments[ps..pos_end].to_vec(), labeled, &residual_types)
                        .map(Some)
                        .map_err(|error| crate::product::runtime_error(vm, "Tuple scalar rest", error).into());
                }
                return Ok(None);
            }
            let Some(source) = complete_tuple_source else { return Ok(None) };
            // Only captures wholly covered by the authenticated suffix can
            // inherit its descriptor. Other captures use ordinary construction.
            let Some(ps) = (if pn == 0 { Some(0) } else { ps.checked_sub(source.positional_start) }) else {
                return Ok(None);
            };
            let Some(ls) = (if ln == 0 { Some(0) } else { ls.checked_sub(source.labeled_start) }) else {
                return Ok(None);
            };
            crate::vm_counter!(vm, tuple.virtual_rest_forwards);
            crate::product::finish_tuple_slice(vm, source.value, ps as u32, pn as u32, ls as u32, ln as u32)
                .map(Some)
                .map_err(|error| crate::product::runtime_error(vm, "Tuple rest slice", error).into())
        };
        let depth = self.temp_root_depth();
        for &argument in &arguments {
            self.push_temp_root(argument);
        }
        let target_generation = self.next_frame_generation;
        let fixed_pos = layout.fixed_positionals() as usize;
        let fixed_labels = layout.fixed_labels().len();
        let rest_slot_primary = match layout.mode() {
            crate::method::RestMode::Positional { .. } | crate::method::RestMode::Split { .. } => (1 + fixed_pos) as u16,
            crate::method::RestMode::Labeled { .. } | crate::method::RestMode::Complete { .. } => (1 + fixed_pos + fixed_labels) as u16,
        };
        let rest_slot_secondary = (1 + fixed_pos + 1 + fixed_labels) as u16;
        let check_slot = |c: crate::heap::ObjRef, slot: u16| -> bool {
            self.heap.closure(c).callable.chunk.code.iter().any(|op| {
                matches!(
                    *op,
                    Bytecode::RestWindowCount(s)
                        | Bytecode::RestWindowPositionalCount(s)
                        | Bytecode::RestWindowLabeledCount(s)
                        | Bytecode::RestWindowAt(s)
                        | Bytecode::RestWindowLookup(s)
                        if s == slot
                )
            })
        };
        let elide_primary = method_closure.is_some_and(|c| check_slot(c, rest_slot_primary));
        let elide_secondary = method_closure.is_some_and(|c| check_slot(c, rest_slot_secondary));
        let result = (|| {
            if !layout.accepts(positional_count, labels) {
                return Err(RuntimeError::Message("replacement Pack does not match the rest declaration".into()).into());
            }
            self.stack.truncate(receiver_idx + 1);
            self.stack.extend_from_slice(&arguments[..fixed_pos]);
            match layout.mode() {
                crate::method::RestMode::Positional { .. } => {
                    if elide_primary {
                        crate::vm_counter!(self, tuple.virtual_rest_activations);
                        self.rest_windows.push(crate::vm::rest_window::ActiveRestWindow {
                            frame_generation: target_generation,
                            slot: rest_slot_primary,
                            positional: arguments[fixed_pos..positional_count].to_vec(),
                            labeled: Vec::new(),
                        });
                        self.stack.push(Value::nil());
                    } else {
                        let capture = match project(self, fixed_pos, positional_count - fixed_pos, 0, 0)? {
                            Some(view) => view,
                            None => self.capture_positional_rest_pack(&arguments[fixed_pos..positional_count])?,
                        };
                        self.stack.push(capture);
                    }
                    self.stack.extend_from_slice(&arguments[positional_count..positional_count + fixed_labels]);
                }
                crate::method::RestMode::Labeled { .. } => {
                    self.stack.extend_from_slice(&arguments[positional_count..positional_count + fixed_labels]);
                    let labeled: Vec<(Symbol, Value)> = labels[fixed_labels..]
                        .iter()
                        .copied()
                        .zip(arguments[positional_count + fixed_labels..].iter().copied())
                        .collect();
                    if elide_primary {
                        crate::vm_counter!(self, tuple.virtual_rest_activations);
                        self.rest_windows.push(crate::vm::rest_window::ActiveRestWindow {
                            frame_generation: target_generation,
                            slot: rest_slot_primary,
                            positional: Vec::new(),
                            labeled,
                        });
                        self.stack.push(Value::nil());
                    } else {
                        let capture = match project(self, 0, 0, fixed_labels, labels.len() - fixed_labels)? {
                            Some(view) => view,
                            None => self.capture_labeled_rest_pack_owned(labeled)?,
                        };
                        self.stack.push(capture);
                    }
                }
                crate::method::RestMode::Split { .. } => {
                    if elide_primary {
                        crate::vm_counter!(self, tuple.virtual_rest_activations);
                        self.rest_windows.push(crate::vm::rest_window::ActiveRestWindow {
                            frame_generation: target_generation,
                            slot: rest_slot_primary,
                            positional: arguments[fixed_pos..positional_count].to_vec(),
                            labeled: Vec::new(),
                        });
                        self.stack.push(Value::nil());
                    } else {
                        let positional_capture = match project(self, fixed_pos, positional_count - fixed_pos, 0, 0)? {
                            Some(view) => view,
                            None => self.capture_positional_rest_pack(&arguments[fixed_pos..positional_count])?,
                        };
                        self.stack.push(positional_capture);
                    }
                    self.stack.extend_from_slice(&arguments[positional_count..positional_count + fixed_labels]);
                    let labeled: Vec<(Symbol, Value)> = labels[fixed_labels..]
                        .iter()
                        .copied()
                        .zip(arguments[positional_count + fixed_labels..].iter().copied())
                        .collect();
                    if elide_secondary {
                        crate::vm_counter!(self, tuple.virtual_rest_activations);
                        self.rest_windows.push(crate::vm::rest_window::ActiveRestWindow {
                            frame_generation: target_generation,
                            slot: rest_slot_secondary,
                            positional: Vec::new(),
                            labeled,
                        });
                        self.stack.push(Value::nil());
                    } else {
                        let labeled_capture = match project(self, 0, 0, fixed_labels, labels.len() - fixed_labels)? {
                            Some(view) => view,
                            None => self.capture_labeled_rest_pack_owned(labeled)?,
                        };
                        self.stack.push(labeled_capture);
                    }
                }
                crate::method::RestMode::Complete { .. } => {
                    self.stack.extend_from_slice(&arguments[positional_count..positional_count + fixed_labels]);
                    let labeled: Vec<(Symbol, Value)> = labels[fixed_labels..]
                        .iter()
                        .copied()
                        .zip(arguments[positional_count + fixed_labels..].iter().copied())
                        .collect();
                    if elide_primary {
                        crate::vm_counter!(self, tuple.virtual_rest_activations);
                        self.rest_windows.push(crate::vm::rest_window::ActiveRestWindow {
                            frame_generation: target_generation,
                            slot: rest_slot_primary,
                            positional: arguments[fixed_pos..positional_count].to_vec(),
                            labeled,
                        });
                        self.stack.push(Value::nil());
                    } else {
                        let capture = match project(self, fixed_pos, positional_count - fixed_pos, fixed_labels, labels.len() - fixed_labels)? {
                            Some(view) => view,
                            None => self.capture_rest_pack_owned(arguments[fixed_pos..positional_count].to_vec(), labeled)?,
                        };
                        self.stack.push(capture);
                    }
                }
            }
            Ok(())
        })();
        self.truncate_temp_roots(depth);
        result
    }

    /// Enters a rest-family method with the incoming shape intact for native
    /// implementations, or materializes declaration-local Tuple/Unit captures
    /// for bytecode methods.
    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(crate) fn activate_rest_method(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
    ) -> VmDriveResult<()> {
        let caller_authority = self.current_caller_authority();
        self.activate_rest_method_as(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(crate) fn activate_rest_method_with_environment(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        let caller_authority = self.current_caller_authority();
        self.activate_rest_method_as_with_environment(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(crate) fn activate_rest_method_as(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
    ) -> VmDriveResult<()> {
        self.activate_rest_method_as_with_environment(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(crate) fn activate_rest_method_as_with_environment(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        self.activate_rest_method_as_with_environment_at_site(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn activate_rest_method_as_with_environment_at_site(
        &mut self,
        receiver: &Value,
        method: crate::heap::ObjRef,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        original_scalar_candidate: Option<&crate::chunk::ActualScalarSiteCandidate>,
    ) -> VmDriveResult<()> {
        let total = self.stack.len() - receiver_idx - 1;
        let signature = self.heap.method(method).signature.clone();
        crate::method::InvocationLayout::validate_signature_shape(&signature, positional_count, labels, false)?;
        let layout = crate::method::InvocationLayout::ordinary(positional_count, labels.to_vec().into_boxed_slice());
        layout.validate_window(receiver_idx, self.stack.len())?;
        if layout.physical_arity() != total {
            return Err(RuntimeError::Internal(format!(
                "rest invocation layout arity {} does not match physical arity {total}",
                layout.physical_arity()
            ))
            .into());
        }
        if matches!(
            self.heap.method(method).kind,
            crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Shape(_)) | crate::method::MethodKind::ProxyStub
        ) {
            return self.call_method_with_selector_as_and_environments_at_site(
                receiver,
                method,
                total,
                selector,
                Some(InvocationLayout::ordinary(positional_count, labels.to_vec().into_boxed_slice())),
                source_range,
                caller_authority,
                type_environment,
                conformance_environment,
                send_site,
            );
        }
        // Actual operand types belong to the original caller window, not the
        // callee signature. Exclude every mediated/routed/aliased/native
        // activation from this initial consumption profile.
        let method_object = self.heap.method(method);
        let scalar_types = if matches!(method_object.kind, MethodKind::Closure(_))
            && method_object.attribute_chain.is_none()
            && method_object.route.is_none()
            && method_object.inherited_alias.is_none()
        {
            match original_scalar_candidate {
                Some(candidate) => self.scalar_rest_argument_types(candidate, receiver_idx, positional_count, labels)?,
                None => None,
            }
        } else {
            None
        };
        self.call_rest_method_as_with_environments_at_site(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            None,
            scalar_types.as_ref(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code)]
    pub(crate) fn activate_rest_world_binding_as(
        &mut self,
        receiver: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
    ) -> VmDriveResult<()> {
        self.activate_rest_world_binding_as_at_site(
            receiver,
            binding,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activate_rest_world_binding_as_at_site(
        &mut self,
        receiver: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<()> {
        self.activate_rest_world_binding_as_with_environment_at_site(
            receiver,
            binding,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            send_site,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activate_rest_world_binding_as_with_environment_at_site(
        &mut self,
        receiver: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<()> {
        self.activate_rest_world_binding_as_with_environment_and_source(
            receiver,
            binding,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activate_rest_world_binding_as_with_environment_and_source(
        &mut self,
        receiver: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        receiver_idx: usize,
        positional_count: usize,
        labels: &[Symbol],
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        complete_tuple_source: Option<crate::heap::CompleteTupleSource>,
    ) -> VmDriveResult<()> {
        let total = self.stack.len() - receiver_idx - 1;
        let selection_layout = InvocationLayout::ordinary(positional_count, labels.to_vec().into_boxed_slice());
        let method = match self.resolve_world_binding_method_with_layout(binding, total, caller_authority, Some(&selection_layout))? {
            super::send::WorldBindingResolution::Selected(method) => method,
            super::send::WorldBindingResolution::Consumed => return Ok(()),
        };
        let signature = self.heap.method(method).signature.clone();
        crate::method::InvocationLayout::validate_signature_shape(&signature, positional_count, labels, false)?;
        let layout = crate::method::InvocationLayout::ordinary(positional_count, labels.to_vec().into_boxed_slice());
        layout.validate_window(receiver_idx, self.stack.len())?;
        if layout.physical_arity() != total {
            return Err(RuntimeError::Internal(format!(
                "rest invocation layout arity {} does not match physical arity {total}",
                layout.physical_arity()
            ))
            .into());
        }
        if matches!(
            self.heap.method(method).kind,
            crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Shape(_)) | crate::method::MethodKind::ProxyStub
        ) {
            return self.call_method_with_selector_as_and_environments_at_site(
                receiver,
                method,
                total,
                selector,
                Some(layout),
                source_range,
                caller_authority,
                type_environment,
                conformance_environment,
                send_site,
            );
        }
        self.call_rest_method_as_with_environments_at_site(
            receiver,
            method,
            receiver_idx,
            positional_count,
            labels,
            selector,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            complete_tuple_source,
            None,
        )
    }
    /// Validates all rest-specific installation invariants before mutating
    /// method tables. Both bytecode and shape-aware native methods may occupy
    /// a rest family; the ABI choice is carried by `MethodKind`, not rejected
    /// at installation time.
    fn validate_method_installation(
        &mut self,
        target_class: crate::heap::ClassId,
        selector: Symbol,
        method_id: ObjRef,
    ) -> Result<Option<Symbol>, RuntimeError> {
        let method = self.heap.method(method_id);
        if method.signature.rest.is_none() {
            return Ok(None);
        }

        let (base, _, _) = decode_selector(self.resolve_symbol(selector));
        let base = self.interner.intern(&base);
        if let Some(existing) = self.heap.class(target_class).get_rest_method(base)
            && existing != method_id
            && self.heap.method(existing).signature.selector != selector
        {
            return Err(RuntimeError::DuplicateRestMethodFamily {
                class: self.heap.class(target_class).name.clone(),
                base_family: self.resolve_symbol(base).to_owned(),
                first_selector: self.resolve_symbol(self.heap.method(existing).signature.selector).to_owned(),
                second_selector: self.resolve_symbol(selector).to_owned(),
            });
        }
        Ok(Some(base))
    }

    /// Freezes an inherited delegate at publication. An ordinary selector
    /// looks up from the parent; a route arm binds the immediate parent's
    /// certified rank.
    fn prepare_inherited_method_alias(&mut self, target_class: crate::heap::ClassId, selector: Symbol, method_id: ObjRef) -> PhResult<()> {
        let target = self
            .heap
            .method(method_id)
            .inherited_alias
            .as_ref()
            .map(|alias| alias.target)
            .ok_or_else(|| RuntimeError::Internal("inherited alias has no target descriptor".into()))?;

        let parent = self
            .heap
            .class(target_class)
            .superclass
            .ok_or_else(|| RuntimeError::Internal("inherited alias target has no immediate superclass".into()))?;
        let missing_binding = || {
            RuntimeError::Internal(format!(
                "inherited alias selector {} is absent from the parent publication",
                self.resolve_symbol(selector)
            ))
        };
        let delegate = match target {
            crate::method::InheritedMethodAliasTarget::Direct => {
                let parent_binding = crate::heap::lookup_method_in_hierarchy(&self.heap, parent, selector).ok_or_else(missing_binding)?;
                if matches!(self.heap.method(parent_binding).kind, crate::method::MethodKind::RouteHead) {
                    return Err(RuntimeError::Internal(format!(
                        "direct inherited alias {} resolved to a typed route head",
                        self.resolve_symbol(selector),
                    ))
                    .into());
                }
                parent_binding
            }
            crate::method::InheritedMethodAliasTarget::RouteArm { parent_rank } => {
                let parent_binding = crate::heap::lookup_method_in_hierarchy(&self.heap, parent, selector).ok_or_else(missing_binding)?;
                let Some(crate::method::MethodRoute::Head { arms }) = self.heap.method(parent_binding).route.as_deref() else {
                    return Err(RuntimeError::Internal("inherited route alias resolved to a non-route parent row".into()).into());
                };
                arms.get(usize::from(parent_rank))
                    .and_then(|arm| *arm)
                    .ok_or_else(|| RuntimeError::Internal("inherited route alias parent rank is not published".into()))?
            }
        };

        if delegate == method_id {
            return Err(RuntimeError::Internal("inherited method alias cannot delegate to itself".into()).into());
        }

        let (signature, visibility, holder, access_owner, origin) = {
            let source = self.heap.method(delegate);
            (source.signature.clone(), source.visibility, source.holder, source.access_owner, source.origin)
        };
        let alias = self.heap.method_mut(method_id);
        alias.signature = signature;
        alias.visibility = visibility;
        alias.holder = holder;
        alias.access_owner = access_owner;
        alias.origin = origin;
        alias.inherited_alias.as_mut().expect("alias descriptor checked above").delegate = Some(delegate);
        Ok(())
    }

    /// Commits one already-allocated Method into the class dictionary and,
    /// for a rest Method, its secondary base-family index. Validation runs
    /// before either mutation so a duplicate rest family cannot leave the
    /// two indexes out of sync.
    pub fn install_method_binding(&mut self, target_class: crate::heap::ClassId, selector: Symbol, method: ObjRef) -> PhResult<()> {
        // WORLD-PROOF-STABLE: an escaped continuation's retained result bound
        // must survive this publication.
        self.validate_continuation_dependencies(target_class, selector, method)?;
        self.validate_family_publication(target_class, selector, method)?;
        if let Some(crate::method::MethodRoute::Arm(arm)) = self.heap.method(method).route.as_deref() {
            let (rank, arm_count) = (usize::from(arm.rank), usize::from(arm.arm_count));
            let result = self.install_route_arm(target_class, selector, method, rank, arm_count);
            if result.is_ok() {
                self.universe.note_method_installed(target_class, selector, &self.interner);
            }
            return result;
        }
        let rest_base = self.validate_method_installation(target_class, selector, method)?;
        self.heap.class_mut(target_class).add_method(selector, method);
        if let Some(base) = rest_base {
            self.heap.class_mut(target_class).add_rest_method(base, method);
        }
        self.publish_dispatch_class(target_class);
        self.universe.note_method_installed(target_class, selector, &self.interner);
        Ok(())
    }

    /// Merges one typed route arm into its entry's single route head.
    ///
    /// One selector keeps exactly one dictionary row (TD-WORLD-ENTRY-ONE): the
    /// first arm installs a fresh head and later arms fill their canonical
    /// rank. A head of a different shape (a redefinition) is replaced.
    pub(crate) fn install_route_arm(
        &mut self,
        target_class: crate::heap::ClassId,
        selector: Symbol,
        method: ObjRef,
        rank: usize,
        arm_count: usize,
    ) -> PhResult<()> {
        if rank >= arm_count {
            return Err(RuntimeError::Internal("typed route arm rank exceeds its arm count".into()).into());
        }
        // Validate both dictionaries before mutating either one. The rest
        // index must point to the head, never to an individual typed arm.
        let rest_base = self.validate_method_installation(target_class, selector, method)?;
        let existing = self.heap.class(target_class).get_method(selector).filter(|existing| {
            matches!(
                self.heap.method(*existing).route.as_deref(),
                Some(crate::method::MethodRoute::Head { arms }) if arms.len() == arm_count
            )
        });
        if let Some(head) = existing {
            let head_signature = &self.heap.method(head).signature;
            let arm_signature = &self.heap.method(method).signature;
            if head_signature.rest != arm_signature.rest
                || head_signature.kind != arm_signature.kind
                || head_signature.positional_arity != arm_signature.positional_arity
            {
                return Err(RuntimeError::Internal("typed route arms disagree on invocation layout".into()).into());
            }
        }
        let head = match existing {
            Some(head) => head,
            None => {
                let (signature, visibility, holder, access_owner, origin) = {
                    let arm = self.heap.method(method);
                    (arm.signature.clone(), arm.visibility, arm.holder, arm.access_owner, arm.origin)
                };
                let mut head = crate::method::MethodObject::new(signature, crate::method::MethodKind::RouteHead, holder);
                head.visibility = visibility;
                head.access_owner = access_owner;
                head.origin = origin;
                head.route = Some(Box::new(crate::method::MethodRoute::Head { arms: vec![None; arm_count] }));
                let head = self.heap.alloc(Object::Method(Box::new(head)));
                self.heap.class_mut(target_class).add_method(selector, head);
                head
            }
        };
        if let Some(crate::method::MethodRoute::Head { arms }) = self.heap.method_mut(head).route.as_deref_mut() {
            arms[rank] = Some(method);
        }
        if let Some(base) = rest_base {
            self.heap.class_mut(target_class).add_rest_method(base, head);
        }
        self.publish_dispatch_class(target_class);
        Ok(())
    }

    /// Selects the least admitting arm of a route head for the arguments on
    /// the stack (`arity` values above the receiver).
    ///
    /// Arms are in canonical order, a linear extension of specificity, and
    /// coherence guarantees a unique least admitting arm; the first admitting
    /// arm is therefore the semantic selection (reference-selector equation).
    pub(crate) fn select_route_arm(&self, head: ObjRef, arity: usize) -> Result<RouteSelection, RuntimeError> {
        let Some(crate::method::MethodRoute::Head { arms }) = self.heap.method(head).route.as_deref() else {
            return Err(RuntimeError::Internal("route head has no arm table".into()));
        };
        self.select_route_arms(head, arms, arity)
    }

    /// Selects from an immutable arm table captured with a dispatch world.
    ///
    /// `head` supplies stable route metadata/authority. Arm membership comes
    /// exclusively from `arms`; callers retaining an older world therefore do
    /// not observe later in-place mutations of the legacy route-head object.
    pub(crate) fn select_route_arms(&self, head: ObjRef, arms: &[Option<ObjRef>], arity: usize) -> Result<RouteSelection, RuntimeError> {
        self.select_route_arms_with_layout(head, arms, arity, None)
    }

    /// Predicate slots are declaration-local coordinates; incoming rest
    /// arguments are still raw. Map only fixed slots, without packing or
    /// evaluating any capture before arm selection.
    /// Zero-allocation, zero-sort typed-route selection over an immutable prevalidated plan (`OPT-032`).
    pub(crate) fn select_route_plan(
        &self,
        head: ObjRef,
        plan: &crate::method::ValidatedRoutePlan,
        arity: usize,
        layout: Option<&InvocationLayout>,
    ) -> Result<RouteSelection, RuntimeError> {
        let signature = &self.heap.method(head).signature;
        let structural_positionals = if let Some(ref coords) = plan.rest_coords {
            let layout = layout.ok_or_else(|| RuntimeError::Internal("typed rest route selection requires an invocation layout".into()))?;
            layout.validate_for_signature(signature)?;
            if layout.physical_arity() != arity {
                return Err(RuntimeError::Internal("typed rest route invocation arity disagrees with its layout".into()));
            }
            let _ = coords;
            layout.structural_positionals()
        } else {
            0
        };
        let raw_slot = |slot: u16| -> usize {
            if let Some(ref coords) = plan.rest_coords {
                let fixed = coords.formal_to_fixed[usize::from(slot)].expect("validated route slot");
                if fixed < coords.fixed_pos {
                    usize::from(fixed)
                } else {
                    structural_positionals + usize::from(fixed - coords.fixed_pos)
                }
            } else {
                usize::from(slot)
            }
        };
        let base = self
            .stack
            .len()
            .checked_sub(arity)
            .ok_or_else(|| RuntimeError::Internal("route selection stack underflow".into()))?;
        let slot_count = plan.slots.len();
        let mut oracle = |rank: u16, slot: u16| {
            let slot_idx = plan.slots.binary_search(&slot).expect("validated route slot");
            let predicate = &plan.predicates[usize::from(rank) * slot_count + slot_idx];
            let admits = match predicate {
                crate::method::RuntimeRoutePredicate::Always => true,
                crate::method::RuntimeRoutePredicate::NominalAnyOf { first, rest } => std::iter::once(*first)
                    .chain(rest.iter().copied())
                    .any(|class| crate::typing::membership::value_in_class_ancestry(self, self.stack[base + raw_slot(slot)], class)),
            };
            if admits {
                telos_semantic::route_kernel::Admission::Admits
            } else {
                telos_semantic::route_kernel::Admission::Rejects
            }
        };
        match telos_semantic::route_kernel::select_least_arm(plan.arms.len(), &plan.slots, &mut oracle) {
            telos_semantic::route_kernel::LeastArm::Selected(rank) => Ok(RouteSelection::Selected(plan.arms[usize::from(rank)])),
            telos_semantic::route_kernel::LeastArm::Miss(frontier) => Ok(RouteSelection::NoAdmittingArm(RouteMissFrontier {
                slot: frontier.slot,
                raw_slot: u16::try_from(raw_slot(frontier.slot)).map_err(|_| RuntimeError::Internal("route diagnostic argument coordinate overflow".into()))?,
                actual: self.stack[base + raw_slot(frontier.slot)],
                viable_ranks: frontier.viable_ranks,
            })),
            telos_semantic::route_kernel::LeastArm::Undecided { .. } => Err(RuntimeError::Internal("typed route predicate admission is undecidable".into())),
            telos_semantic::route_kernel::LeastArm::Invalid(_) => Err(RuntimeError::Internal("typed route head has an unselectable shape".into())),
        }
    }

    pub(crate) fn select_route_arms_with_layout(
        &self,
        head: ObjRef,
        arms: &[Option<ObjRef>],
        arity: usize,
        layout: Option<&InvocationLayout>,
    ) -> Result<RouteSelection, RuntimeError> {
        let signature = &self.heap.method(head).signature;
        let rest = signature.rest.as_ref();
        let mut fixed_raw_slots = Vec::new();
        if let Some(rest) = rest {
            let layout = layout.ok_or_else(|| RuntimeError::Internal("typed rest route selection requires an invocation layout".into()))?;
            layout.validate_for_signature(signature)?;
            if layout.physical_arity() != arity {
                return Err(RuntimeError::Internal("typed rest route invocation arity disagrees with its layout".into()));
            }
            let capture_slots = match rest.mode() {
                crate::method::RestMode::Positional { param_index }
                | crate::method::RestMode::Labeled { param_index }
                | crate::method::RestMode::Complete { param_index } => vec![usize::from(param_index)],
                crate::method::RestMode::Split {
                    positional_param_index,
                    labeled_param_index,
                } => vec![usize::from(positional_param_index), usize::from(labeled_param_index)],
            };
            let fixed_pos = usize::from(rest.fixed_positionals());
            let fixed_count = fixed_pos + rest.fixed_labels().len();
            let formal_count = fixed_count + capture_slots.len();
            if capture_slots.iter().any(|&slot| slot >= formal_count) || capture_slots.len() == 2 && capture_slots[0] == capture_slots[1] {
                return Err(RuntimeError::Internal("typed rest route capture coordinates are invalid".into()));
            }
            let mut fixed = 0;
            for slot in 0..formal_count {
                if capture_slots.contains(&slot) {
                    fixed_raw_slots.push(None);
                } else {
                    let raw = if fixed < fixed_pos {
                        fixed
                    } else {
                        layout.structural_positionals() + fixed - fixed_pos
                    };
                    fixed_raw_slots.push(Some(raw));
                    fixed += 1;
                }
            }
        }
        let raw_slot = |slot: u16| -> Option<usize> {
            if rest.is_some() {
                fixed_raw_slots.get(usize::from(slot)).copied().flatten()
            } else {
                (usize::from(slot) < arity).then_some(usize::from(slot))
            }
        };
        if !matches!(self.heap.method(head).route.as_deref(), Some(crate::method::MethodRoute::Head { .. })) {
            return Err(RuntimeError::Internal("captured route head lost route identity".into()));
        }
        let base = self
            .stack
            .len()
            .checked_sub(arity)
            .ok_or_else(|| RuntimeError::Internal("route selection stack underflow".into()))?;
        if arms.is_empty() {
            return Err(RuntimeError::Internal("typed route head has no arms".into()));
        }
        let mut viable = Vec::with_capacity(arms.len());
        let mut slot_order = None::<Vec<u16>>;
        let mut expected_product = None;
        for (rank, arm) in arms.iter().enumerate() {
            let arm = arm.ok_or_else(|| RuntimeError::Internal("typed route arm is not installed".into()))?;
            let Some(crate::method::MethodRoute::Arm(runtime)) = self.heap.method(arm).route.as_deref() else {
                return Err(RuntimeError::Internal("typed route arm lost its predicate table".into()));
            };
            if self.heap.method(arm).signature.rest != signature.rest {
                return Err(RuntimeError::Internal("typed route arm rest layout disagrees with head".into()));
            }
            if !runtime.is_complete() {
                return Err(RuntimeError::Internal("typed route arm predicates are not initialized yet".into()));
            }
            if usize::from(runtime.rank) != rank || usize::from(runtime.arm_count) != arms.len() {
                return Err(RuntimeError::Internal("typed route arm rank or count is inconsistent".into()));
            }
            let expected = runtime
                .expected
                .as_ref()
                .ok_or_else(|| RuntimeError::Internal("typed route diagnostic product is not initialized".into()))?;
            if let Some(previous) = expected_product {
                if previous != expected.as_ref() {
                    return Err(RuntimeError::Internal("typed route arms disagree on diagnostic product".into()));
                }
            } else {
                expected_product = Some(expected.as_ref());
            }
            let mut slots = runtime.slots.iter().map(|(slot, _)| *slot).collect::<Vec<_>>();
            #[cfg(feature = "runtime-counters")]
            self.runtime_counters.route.route_slot_sorts.update(|n| n + 1);
            slots.sort_unstable();
            if slots.windows(2).any(|pair| pair[0] == pair[1]) || slots.iter().any(|slot| raw_slot(*slot).is_none()) {
                return Err(RuntimeError::Internal("typed route predicate slot is invalid".into()));
            }
            if let Some(expected) = &slot_order {
                if *expected != slots {
                    return Err(RuntimeError::Internal("typed route arms disagree on predicate slots".into()));
                }
            } else {
                slot_order = Some(slots);
            }
            viable.push((arm, runtime));
        }
        let slots = slot_order.unwrap_or_default();
        let expected = expected_product.ok_or_else(|| RuntimeError::Internal("typed route diagnostic product is absent".into()))?;
        if expected.len() != slots.len()
            || expected.iter().zip(&slots).any(|(product, slot)| {
                product.slot != *slot
                    || product.arm_atoms.len() != arms.len()
                    || product.arm_always.len() != arms.len()
                    || product.subtype_of.len() != product.atoms.len()
                    || product.arm_atoms.iter().flatten().any(|atom| usize::from(*atom) >= product.atoms.len())
                    || product.subtype_of.iter().flatten().any(|atom| usize::from(*atom) >= product.atoms.len())
            })
        {
            return Err(RuntimeError::Internal("typed route diagnostic product has an invalid shape".into()));
        }
        for (rank, (_, runtime)) in viable.iter().enumerate() {
            for product in expected {
                #[cfg(feature = "runtime-counters")]
                self.runtime_counters.route.route_predicate_linear_scans.update(|n| n + 1);
                let (_, predicate) = runtime.slots.iter().find(|(slot, _)| *slot == product.slot).expect("slot sets validated");
                let always = matches!(predicate, crate::method::RuntimeRoutePredicate::Always);
                if product.arm_always[rank] != always || product.arm_atoms[rank].is_empty() != always {
                    return Err(RuntimeError::Internal("typed route predicate and diagnostic product disagree".into()));
                }
            }
        }
        let mut oracle = |rank: u16, slot: u16| {
            let (_, runtime) = &viable[usize::from(rank)];
            #[cfg(feature = "runtime-counters")]
            self.runtime_counters.route.route_predicate_linear_scans.update(|n| n + 1);
            let predicate = &runtime.slots.iter().find(|(candidate, _)| *candidate == slot).expect("slot sets validated").1;
            let admits = match predicate {
                crate::method::RuntimeRoutePredicate::Always => true,
                crate::method::RuntimeRoutePredicate::NominalAnyOf { first, rest } => std::iter::once(first).chain(rest.iter()).any(|class| {
                    crate::typing::membership::value_in_class_ancestry(self, self.stack[base + raw_slot(slot).expect("predicate slot validated")], *class)
                }),
            };
            if admits {
                telos_semantic::route_kernel::Admission::Admits
            } else {
                telos_semantic::route_kernel::Admission::Rejects
            }
        };
        match telos_semantic::route_kernel::select_least_arm(viable.len(), &slots, &mut oracle) {
            telos_semantic::route_kernel::LeastArm::Selected(rank) => Ok(RouteSelection::Selected(viable[usize::from(rank)].0)),
            telos_semantic::route_kernel::LeastArm::Miss(frontier) => Ok(RouteSelection::NoAdmittingArm(RouteMissFrontier {
                slot: frontier.slot,
                raw_slot: u16::try_from(raw_slot(frontier.slot).expect("frontier slot validated"))
                    .map_err(|_| RuntimeError::Internal("route diagnostic argument coordinate overflow".into()))?,
                actual: self.stack[base + raw_slot(frontier.slot).expect("frontier slot validated")],
                viable_ranks: frontier.viable_ranks,
            })),
            telos_semantic::route_kernel::LeastArm::Undecided { .. } => Err(RuntimeError::Internal("typed route predicate admission is undecidable".into())),
            telos_semantic::route_kernel::LeastArm::Invalid(_) => Err(RuntimeError::Internal("typed route head has an unselectable shape".into())),
        }
    }
    /// Composes the frontier's expected type from semantic atoms and certified relations.
    pub(crate) fn route_miss_expected_type(&mut self, head: ObjRef, frontier: &RouteMissFrontier) -> Result<crate::typing::RuntimeTypeRef, RuntimeError> {
        let Some(crate::method::MethodRoute::Head { arms }) = self.heap.method(head).route.as_deref() else {
            return Err(RuntimeError::Internal("route head has no arm table".into()));
        };
        let arms = arms.clone();
        self.route_miss_expected_type_from_arms(head, &arms, frontier)
    }

    pub(crate) fn route_miss_expected_type_from_arms(
        &mut self,
        head: ObjRef,
        arms: &[Option<ObjRef>],
        frontier: &RouteMissFrontier,
    ) -> Result<crate::typing::RuntimeTypeRef, RuntimeError> {
        if !matches!(self.heap.method(head).route.as_deref(), Some(crate::method::MethodRoute::Head { .. })) {
            return Err(RuntimeError::Internal("captured route head lost route identity".into()));
        }
        let first = arms
            .first()
            .copied()
            .flatten()
            .ok_or_else(|| RuntimeError::Internal("typed route has no first arm".into()))?;
        let Some(crate::method::MethodRoute::Arm(arm)) = self.heap.method(first).route.as_deref() else {
            return Err(RuntimeError::Internal("typed route arm lost its diagnostic product".into()));
        };
        let expected = arm
            .expected
            .as_ref()
            .ok_or_else(|| RuntimeError::Internal("typed route expected types are not initialized".into()))?;
        let product = expected
            .iter()
            .find(|entry| entry.slot == frontier.slot)
            .ok_or_else(|| RuntimeError::Internal("typed route expected slot is absent".into()))?;
        if product.arm_atoms.len() != arms.len() || product.arm_always.len() != arms.len() || product.subtype_of.len() != product.atoms.len() {
            return Err(RuntimeError::Internal("typed route diagnostic product has an invalid shape".into()));
        }
        let mut chosen = vec![false; product.atoms.len()];
        for rank in &frontier.viable_ranks {
            let index = usize::from(*rank);
            if *product
                .arm_always
                .get(index)
                .ok_or_else(|| RuntimeError::Internal("typed route diagnostic rank is invalid".into()))?
            {
                return Err(RuntimeError::Internal("unconditional route arm cannot fail admission".into()));
            }
            for atom in product
                .arm_atoms
                .get(index)
                .ok_or_else(|| RuntimeError::Internal("typed route diagnostic rank is invalid".into()))?
                .iter()
            {
                *chosen
                    .get_mut(usize::from(*atom))
                    .ok_or_else(|| RuntimeError::Internal("typed route diagnostic atom is invalid".into()))? = true;
            }
        }
        let mut members = Vec::new();
        for (index, &selected) in chosen.iter().enumerate() {
            if !selected {
                continue;
            }
            let relations = &product.subtype_of[index];
            if relations.iter().any(|other| usize::from(*other) >= chosen.len()) {
                return Err(RuntimeError::Internal("typed route diagnostic relation is invalid".into()));
            }
            let subsumed = relations
                .iter()
                .copied()
                .map(usize::from)
                .any(|other| other != index && chosen[other] && (!product.subtype_of[other].contains(&(index as u16)) || other < index));
            if !subsumed {
                members.push(product.atoms[index]);
            }
        }
        match members.len() {
            0 => Err(RuntimeError::Internal("typed route diagnostic frontier is empty".into())),
            1 => Ok(members[0]),
            _ => Ok(self
                .runtime_typing_context
                .overlay
                .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Union(members.into_boxed_slice()))),
        }
    }
    /// Builds a [`CallFrame`] stamped with a fresh, monotonically-increasing
    /// generation for the frame-token infrastructure
    /// ([ADR-0013](../../../docs/adr/0013-block-closure-upvalues.md)).
    ///
    /// Every pushed activation gets its own generation so a [`BlockObject`]
    /// created inside it can later (in U10) tell whether its home activation is
    /// still live. U4 only mints and stores the token; it performs no unwinding.
    pub(crate) fn new_call_frame(
        &mut self,
        closure: ObjRef,
        context: CallContext,
        ip: usize,
        stack_offset: usize,
        caller_source: Option<SourceRange>,
    ) -> CallFrame {
        let generation = self.next_frame_generation;
        self.next_frame_generation = self.next_frame_generation.wrapping_add(1);
        let mut frame = CallFrame::new(closure, context, ip, stack_offset, caller_source);
        frame.generation = generation;
        frame
    }

    /// Returns the [`crate::frame::FrameToken`] of the current (innermost)
    /// activation, or `None` if no frame is active.
    ///
    /// Used by the [`Bytecode::Closure`] handler to stamp a new
    /// [`BlockObject`] with the token of the frame that created it
    /// ([ADR-0013](../../../docs/adr/0013-block-closure-upvalues.md)).
    pub(crate) fn current_frame_token(&self) -> Option<crate::frame::FrameToken> {
        self.frames.last().map(|frame| frame.token(self.frames.len() - 1))
    }

    /// Returns the shared **open** [`Upvalue`] cell for absolute stack slot
    /// `stack_index`, allocating one if this is the first capture of that slot.
    ///
    /// Two closures capturing the same live local therefore receive the *same*
    /// heap cell, so writes through either are observed by both and by the
    /// enclosing frame while the slot is open (blocks.md §5,
    /// [ADR-0013](../../../docs/adr/0013-block-closure-upvalues.md)).
    fn capture_upvalue(&mut self, stack_index: usize) -> ObjRef {
        if let Some(&existing) = self.open_upvalues.get(&stack_index) {
            return existing;
        }
        let cell = self.heap.alloc(Object::Upvalue(Upvalue::Open {
            fiber: self.current,
            slot: stack_index,
        }));
        self.open_upvalues.insert(stack_index, cell);
        cell
    }

    /// Closes (heap-promotes) every open upvalue at absolute stack index
    /// `>= from`, copying the live slot value into the cell before the slot is
    /// reclaimed.
    ///
    /// Called on scope exit ([`Bytecode::CloseUpvalue`]) and on every frame
    /// return so escaping closures keep working after their defining frame is
    /// gone ([ADR-0013](../../../docs/adr/0013-block-closure-upvalues.md)). The
    /// caller must invoke this **before** truncating the stack, while the slot
    /// values are still present.
    fn close_upvalues_from(&mut self, from: usize) {
        let to_close: Vec<usize> = self.open_upvalues.range(from..).map(|(&idx, _)| idx).collect();
        for idx in to_close {
            let cell = self.open_upvalues.remove(&idx).expect("open upvalue present");
            let value = self.stack[idx];
            *self.heap.upvalue_mut(cell) = Upvalue::Closed(value);
        }
    }

    /// Drops a native activation's stack temporaries above `len`.
    ///
    /// A nested drive that raised leaves its frames in place for the control
    /// unwinder, so open upvalues may still point above `len`. They are closed
    /// first, as a frame return would, so an escaping closure keeps its value
    /// and the later unwind never reads a slot that no longer exists.
    pub(crate) fn truncate_native_roots(&mut self, len: usize) {
        self.close_upvalues_from(len);
        self.stack.truncate(len);
    }

    /// [`Self::close_upvalues_from`]'s counterpart for a **parked** fiber:
    /// closes every open upvalue at absolute stack index `>= from` recorded
    /// in `fiber_ref`'s own [`crate::heap::FiberObject::open_upvalues`],
    /// copying out of `fiber_ref`'s own parked
    /// [`crate::heap::FiberObject::stack`] rather than [`Self::stack`].
    ///
    /// `close_upvalues_from` only closes upvalues open against the *live*
    /// mirror (`self.stack`/`self.open_upvalues`), which is exactly the
    /// currently-running fiber's state. A fiber that isn't currently running
    /// keeps its own open upvalues — and the stack slots they read from — in
    /// its parked `FiberObject` fields instead, so closing them needs this
    /// fiber-scoped variant (E002,
    /// [`docs/errors/E002-fiber-floor-upvalue-crash.md`](../../../docs/errors/E002-fiber-floor-upvalue-crash.md)).
    ///
    /// Used by the fiber-floor failure cascade
    /// ([`Self::run_until`]) to close each intermediate `Call`-mode
    /// resumer's open upvalues — captured against *its* parked stack, not
    /// the failing fiber's — before that resumer's parked state is
    /// discarded, mirroring [`Self::unwind_to`]'s close-before-truncate
    /// order for the parked case.
    fn close_fiber_upvalues_from(&mut self, fiber_ref: ObjRef, from: usize) {
        let to_close: Vec<(usize, ObjRef)> = self
            .heap
            .fiber(fiber_ref)
            .open_upvalues
            .range(from..)
            .map(|(&idx, &cell)| (idx, cell))
            .collect();
        for (idx, cell) in to_close {
            let value = self.heap.fiber(fiber_ref).stack[idx];
            *self.heap.upvalue_mut(cell) = Upvalue::Closed(value);
            self.heap.fiber_mut(fiber_ref).open_upvalues.remove(&idx);
        }
    }

    /// Discards every frame/stack slot pushed since a caught `Raise` snapshot,
    /// restoring the VM to the state it was in immediately before the
    /// protected block ran ([`primitive::block::block_on`](crate::primitive::block::block_on),
    /// error-handling.md §2, [ADR-0038](../../docs/adr/0038-amend-floor-admit-block-on-ensure.md)).
    ///
    /// `run_until` deliberately leaves a throwing block's frames and stack
    /// live on an `Err` (so the top-level renderer can source-map the full
    /// trace on an *uncaught* `throw`); once a matching `on(_)` handler has
    /// decided to catch it, those abandoned frames must be torn down before
    /// the handler runs. Order matters: **close upvalues first**, then
    /// truncate — mirroring [`Bytecode::Return`](crate::bytecode::Bytecode::Return)/
    /// [`Bytecode::ReturnNonLocal`](crate::bytecode::Bytecode::ReturnNonLocal)'s
    /// own unwind order exactly (`close_upvalues_from` before
    /// `stack.truncate`) — so a closure that escaped the throwing block still
    /// observes its captured locals rather than a use-after-free once its
    /// stack slot is reclaimed.
    ///
    /// `stack_len`/`frames_len` are **relative** snapshots (`vm.stack.len()`/
    /// `vm.frames.len()` taken by the caller, never an absolute index or
    /// `0`), so this stays fiber-local by construction once a fiber owns its
    /// own frame/stack buffers (ADR-0030 D7) — do not hardcode the main
    /// stack.
    pub(crate) fn unwind_to(&mut self, stack_len: usize, frames_len: usize) {
        if let Some(min_gen) = self.frames.get(frames_len).map(|f| f.generation) {
            while self.rest_windows.last().is_some_and(|w| w.frame_generation >= min_gen) {
                self.rest_windows.pop();
            }
        }
        self.close_upvalues_from(stack_len);
        self.frames.truncate(frames_len);
        self.stack.truncate(stack_len);
        self.prune_bilateral_dispatch_world_owner();
    }

    /// Delivers a non-local return to the target home frame, closing escaping upvalues
    /// and truncating intervening frames and stack.
    pub(crate) fn execute_non_local_return(&mut self, token: FrameToken, return_value: Value) -> PhResult<()> {
        let is_live = self.frames.get(token.frame_index).is_some_and(|home| home.generation == token.generation);
        if !is_live {
            return Err(RuntimeError::DeadFrameError.into());
        }
        let home = self.frames[token.frame_index];
        crate::vm_counter!(self, frame.non_local_returns);
        let return_value = self.surface_absence(return_value);
        while self.rest_windows.last().is_some_and(|w| w.frame_generation >= home.generation) {
            self.rest_windows.pop();
        }
        self.close_upvalues_from(home.stack_offset);
        self.stack.truncate(home.stack_offset);
        self.frames.truncate(token.frame_index);
        self.prune_bilateral_dispatch_world_owner();
        let return_value = self.finalize_frame_return(&home, return_value)?;
        self.stack.push(return_value);
        Ok(())
    }

    /// Renders a runtime-error traceback to stderr and returns the error.
    ///
    /// Uses [`crate::diagnostics::traceback::render_traceback`] — the new renderer
    /// that walks the live call stack through [`crate::vm::walk::StackWalk`] (oldest→newest,
    /// no `.rev()`, no `frames.clone()`) and emits a Python-style traceback with the
    /// innermost-frame caret block (IS §5.1, plan.md T4).
    ///
    /// # Errors
    ///
    /// Always returns `err` (the traceback is a side effect on stderr).
    pub fn report_runtime_error(&mut self, err: &PhError) {
        let config = crate::diagnostics::active_render_config();
        crate::diagnostics::traceback::render_traceback(self, err, &config, self.trace_core, self.trace_format_json);
    }

    /// Renders a runtime-error traceback to stderr and returns the error.
    ///
    /// Uses [`crate::diagnostics::traceback::render_traceback`] — the new renderer
    /// that walks the live call stack through [`crate::vm::walk::StackWalk`] (oldest→newest,
    /// no `.rev()`, no `frames.clone()`) and emits a Python-style traceback with the
    /// innermost-frame caret block (IS §5.1, plan.md T4).
    ///
    /// # Errors
    ///
    /// Always returns `err` (the traceback is a side effect on stderr).
    pub fn runtime_error(&mut self, err: PhError) -> PhResult<()> {
        self.report_runtime_error(&err);
        Err(err)
    }

    /// Pops a value from the operand stack.
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeError::Internal`] on stack underflow.
    pub fn pop(&mut self) -> Result<Value, PhError> {
        self.stack.pop().ok_or_else(|| RuntimeError::Internal("Stack underflow".to_string()).into())
    }

    /// Adds a relative instruction-count `offset` to the current (innermost)
    /// frame's instruction pointer.
    ///
    /// Shared by [`Bytecode::Jump`], [`Bytecode::JumpIfFalse`],
    /// [`Bytecode::Loop`], [`Bytecode::GuardBool`] and
    /// [`Bytecode::GuardBlock`] — see [`Bytecode::Jump`]'s doc for the offset
    /// convention (`ip` is already advanced past the jump instruction itself
    /// by the time this runs).
    pub(crate) fn apply_jump_offset(&mut self, offset: i32) {
        let frame = self.frames.last_mut().unwrap();
        frame.ip = (frame.ip as i64 + offset as i64) as usize;
    }

    /// Surfaces the private `nil` sentinel as immediate `None` at a read boundary.
    ///
    /// A thin wrapper over [`sentinel_to_option`](crate::value::sentinel_to_option)
    /// Called wherever the VM can
    /// read an unwritten slot (uninitialized `var`/local, unassigned field,
    /// bare-`return` default, a method falling off its end) so the private
    /// `Value::Nil` sentinel ([ADR-0010](../../../docs/adr/0010-tagged-value-enum.md))
    /// is replaced by `None` and never reaches user code (Invariant 4,
    /// [ADR-0007](../../../docs/adr/0007-option-some-none.md)).
    #[inline]
    pub(crate) fn surface_absence(&self, value: Value) -> Value {
        crate::value::sentinel_to_option(value)
    }

    /// Returns immediate `None` as the surface absence value.
    ///
    /// This is the value every opcode and surface-reachable primitive yields to
    /// signal "no value" — the private [`Value::Nil`] sentinel is never handed
    /// to user code (Invariant 4, [ADR-0007](../../../docs/adr/0007-option-some-none.md)).
    #[inline]
    pub(crate) fn none_value(&self) -> Value {
        Value::none()
    }

    #[inline]
    pub(crate) fn unit_value(&self) -> Value {
        Value::unit()
    }

    /// Runs the dispatch loop until the call stack empties, returning the result.
    ///
    /// # Errors
    ///
    /// Returns any [`RuntimeError`] raised during execution (undefined variable,
    /// method-not-found, unsupported operator, and so on).
    pub fn run(&mut self) -> VmDriveResult<Value> {
        self.run_until(0)
    }

    fn mark_fiber_done(&mut self, fiber: ObjRef, value: Value) {
        self.heap.fiber_mut(fiber).entry = None;
        self.heap.fiber_mut(fiber).status = crate::heap::FiberStatus::Done;
        self.heap.fiber_mut(fiber).result = value;
        self.heap.fiber_mut(fiber).occurrence = None;
    }

    fn mark_fiber_failed(&mut self, fiber: ObjRef, error: Value) {
        self.heap.fiber_mut(fiber).entry = None;
        self.heap.fiber_mut(fiber).status = crate::heap::FiberStatus::Failed;
        self.heap.fiber_mut(fiber).result = error;
    }

    /// Detaches a terminal observer and admits it as fresh scheduler work.
    /// Observer bytecode never executes inline at the fiber floor.
    fn enqueue_completion_observer(&mut self, fiber: ObjRef) -> PhResult<()> {
        let observer = self.heap.fiber_mut(fiber).completion_observer.take();
        let Some(observer) = observer else {
            return Ok(());
        };
        let observer_fiber = crate::primitive::fiber::new_fiber_ref(self, Value::obj(observer))?;
        self.enqueue_unowned_fiber(observer_fiber)
    }

    /// Runs the dispatch loop until the frame stack shrinks back to
    /// `base_frames`, returning the value produced by the frame that dropped it
    /// there.
    ///
    /// With `base_frames == 0` this is the top-level driver ([`Self::run`]).
    /// Block application ([`crate::primitive::block::block_call`]) uses a
    /// non-zero base to run a single block activation re-entrantly and recover
    /// its result without draining the caller's frames.
    ///
    /// # Errors
    ///
    /// Returns any [`RuntimeError`] raised during execution (undefined variable,
    /// method-not-found, unsupported operator, and so on).
    pub(crate) fn run_until(&mut self, base_frames: usize) -> VmDriveResult<Value> {
        // A terminal VM never executes guest code again, at any drive depth.
        self.reject_if_terminal()?;
        if self.exit_status().is_some() {
            return Ok(self.unit_value());
        }
        // Only a top-level drive owns the fiber floor. A nested callback
        // propagates its outcome to the native caller that entered it.
        // An event callback may run after the last guest frame has
        // returned. It still belongs to the active native delivery.
        if base_frames != 0 || self.native_reentry_depth != 0 {
            return self.run_until_nested(base_frames);
        }
        let mut draining_root = false;
        loop {
            match self.run_until_inner(0) {
                Ok(value) => {
                    if self.exit_status().is_some() {
                        return Ok(self.unit_value());
                    }
                    let finished = self.current;
                    if self.heap.fiber(finished).is_root {
                        if !draining_root {
                            // Keep the host activation's outcome independently
                            // of values returned by the scheduler pump. The root
                            // Fiber is GC-traced while child work is running.
                            self.heap.fiber_mut(finished).result = value;
                            draining_root = true;
                        }
                        if let Some(next) = self.wait_for_queued_work()? {
                            crate::primitive::fiber::store_live_into(self, finished);
                            self.resume_queued_fiber(next)?;
                            continue;
                        }
                        self.report_unhandled_scheduler_failures()?;
                        return Ok(self.heap.fiber(finished).result);
                    }

                    // Fiber-floor capture, success path (spec §3.2): `finished`
                    // is a non-root fiber whose entry activation just drained
                    // to nothing.
                    self.mark_fiber_done(finished, value);
                    self.enqueue_completion_observer(finished)?;

                    if self.trace_fibers {
                        let finished_seq = self.heap.fiber(finished).seq;
                        let frames_cnt = self.frames.len();
                        let val_str = value.to_string(self);
                        if self.trace_format_json {
                            tracing::debug!(target: "fibers", "{{\"ev\":\"done\",\"fiber\":{},\"result\":{},\"frames\":{}}}", finished_seq, crate::diagnostics::traceback::json_str(&val_str), frames_cnt);
                        } else {
                            tracing::debug!(target: "fibers", "[fiber] done    #{}  result={}  frames={}", finished_seq, val_str, frames_cnt);
                        }
                    }

                    // Recycle the finished fiber's buffers into the pool to
                    // avoid allocations (U-GC step 5, `fiber-pool` feature —
                    // off by default; measured net negative, perf-log 2026-07-14).
                    #[cfg(feature = "fiber-pool")]
                    {
                        let mut frames = std::mem::take(&mut self.frames);
                        let mut stack = std::mem::take(&mut self.stack);
                        frames.clear();
                        stack.clear();
                        if self.fiber_pool.len() < 100 {
                            self.fiber_pool.push((stack, frames));
                        }
                    }

                    let consumer = self.heap.fiber_mut(finished).consumer.take();
                    if let Some(consumer) = consumer {
                        self.switch_to_fiber_and_deliver(consumer.fiber, value);
                        continue;
                    }

                    // An explicit driver owns exactly one turn. The host
                    // fallback selects a successor only outside that drive.
                    if let Some(driver) = self.scheduler_drivers.pop() {
                        self.switch_to_fiber_and_deliver(driver, Value::nil());
                        continue;
                    }
                    if let Some(next) = self.wait_for_queued_work()? {
                        self.resume_queued_fiber(next)?;
                        continue;
                    }

                    if let Some(leaf) = self.find_root_blocking_parked_leaf() {
                        self.restore_quiescent_wait(leaf);
                        continue;
                    }
                    self.report_unhandled_scheduler_failures()?;
                    return Ok(self.heap.fiber(self.root_fiber).result);
                }
                Err(crate::error::VmDriveError::Fatal(fault)) => {
                    self.pending_candidate_probe = None;
                    return Err(crate::error::VmDriveError::Fatal(fault));
                }
                Err(crate::error::VmDriveError::Resource(termination)) => {
                    self.pending_candidate_probe = None;
                    return Err(crate::error::VmDriveError::Resource(termination));
                }
                Err(crate::error::VmDriveError::Guest(mut e)) => {
                    self.pending_candidate_probe = None;
                    // A terminal VM always preserves its original fatal authority.
                    if self.fatal_fault().is_some() {
                        return Err(self.fatal_authority(e));
                    }
                    if self.exit_status().is_some() {
                        return Ok(self.unit_value());
                    }
                    if !e.is_catchable_guest_failure() {
                        return Err(e.into());
                    }
                    if !self.control_stack.is_empty() {
                        match self.step_control_transfer(Transfer::Raise(e.clone()))? {
                            ControlStepOutcome::Continued => continue,
                            ControlStepOutcome::Completed(v) => {
                                let finished = self.current;
                                if self.heap.fiber(finished).is_root {
                                    return Ok(v);
                                }
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::Raise(e2)) => {
                                e = e2;
                            }
                            ControlStepOutcome::Propagate(Transfer::Returned(v)) => {
                                self.stack.push(v);
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::NonLocalReturn { target, value }) => {
                                self.execute_non_local_return(target, value)?;
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::OperatorDecline { .. }) => {
                                return Err(RuntimeError::Internal("operator decline escaped its probe".into()).into());
                            }
                        }
                    }

                    let mut error_value = self.try_capture_error_value(&e)?;
                    // A terminal observer may read the result long after the
                    // producer stack has gone. A direct root fault still has
                    // live frames and keeps its original host error variant.
                    if !self.heap.fiber(self.current).is_root {
                        e = self.capture_guest_raise(e, error_value, 0);
                    }
                    self.close_upvalues_from(0);
                    let mut failed = self.current;
                    loop {
                        self.mark_fiber_failed(failed, error_value);
                        self.heap.fiber_mut(failed).occurrence = e.occurrence().cloned();

                        if self.trace_fibers {
                            let failed_seq = self.heap.fiber(failed).seq;
                            let error_str = error_value.to_string(self);
                            if self.trace_format_json {
                                tracing::debug!(target: "fibers", "{{\"ev\":\"fail\",\"fiber\":{},\"error\":{}}}", failed_seq, crate::diagnostics::traceback::json_str(&error_str));
                            } else {
                                tracing::debug!(target: "fibers", "[fiber] fail    #{}  error={}", failed_seq, error_str);
                            }
                        }

                        if failed == self.current {
                            self.close_upvalues_from(0);
                        } else {
                            self.close_fiber_upvalues_from(failed, 0);
                        }

                        let consumer = self.heap.fiber_mut(failed).consumer.take();
                        let had_completion_owner = self.heap.fiber(failed).completion_observer.is_some();
                        let is_root = self.heap.fiber(failed).is_root;

                        self.heap.fiber_mut(failed).frames.clear();
                        self.heap.fiber_mut(failed).stack.clear();
                        self.heap.fiber_mut(failed).open_upvalues.clear();

                        if !is_root && consumer.is_none() && !had_completion_owner {
                            self.record_unhandled_scheduler_failure(failed, error_value);
                        }
                        self.enqueue_completion_observer(failed)?;

                        let Some(consumer) = consumer else {
                            if is_root {
                                return Err(e.into());
                            }
                            if let Some(driver) = self.scheduler_drivers.pop() {
                                self.switch_to_fiber_and_deliver(driver, Value::nil());
                                break;
                            }
                            if let Some(next) = self.wait_for_queued_work()? {
                                self.resume_queued_fiber(next)?;
                                break;
                            }
                            if let Some(leaf) = self.find_root_blocking_parked_leaf() {
                                self.restore_quiescent_wait(leaf);
                                break;
                            }
                            self.report_unhandled_scheduler_failures()?;
                            return Ok(self.heap.fiber(self.root_fiber).result);
                        };

                        let resumer = consumer.fiber;
                        let mode = consumer.mode;

                        // The failed fiber retains its own view. A protected
                        // return has no propagating exception on the caller.
                        if mode == crate::heap::FiberConsumerMode::Call
                            && let PhError::Runtime(RuntimeError::Raise { traceback: Some(tb), .. }) = &mut e
                        {
                            let tb = std::sync::Arc::make_mut(tb);
                            let failed_fiber = self.heap.fiber(failed);
                            tb.append(crate::error::FrameRecord::FiberBoundary {
                                seq: failed_fiber.seq,
                                spawn_file: failed_fiber.spawn_file,
                                spawn_line: failed_fiber.spawn_line,
                            });
                            let remaining = tb.limit.saturating_sub(tb.len());
                            tb.truncated |= self.heap.fiber(resumer).frames.len() > remaining;
                            std::sync::Arc::make_mut(&mut tb.frames).extend(self.parked_frame_suffix(resumer, remaining));
                        }

                        match mode {
                            crate::heap::FiberConsumerMode::Try => {
                                self.switch_to_fiber_and_deliver(resumer, error_value);
                                break;
                            }
                            crate::heap::FiberConsumerMode::Call => {
                                self.switch_to_fiber_without_deliver(resumer);
                                if !self.control_stack.is_empty() {
                                    match self.step_control_transfer(Transfer::Raise(e.clone()))? {
                                        ControlStepOutcome::Continued => break,
                                        ControlStepOutcome::Completed(_) => break,
                                        ControlStepOutcome::Propagate(Transfer::Raise(e2)) => {
                                            error_value = self.try_capture_error_value(&e2)?;
                                            e = self.capture_guest_raise(e2, error_value, 0);
                                            failed = resumer;
                                            continue;
                                        }
                                        ControlStepOutcome::Propagate(Transfer::Returned(_)) => break,
                                        ControlStepOutcome::Propagate(Transfer::NonLocalReturn { target, value }) => {
                                            self.execute_non_local_return(target, value)?;
                                            break;
                                        }
                                        ControlStepOutcome::Propagate(Transfer::OperatorDecline { .. }) => {
                                            return Err(RuntimeError::Internal("operator decline escaped its probe".into()).into());
                                        }
                                    }
                                } else {
                                    failed = resumer;
                                }
                            }
                        }
                    }
                    // Loop again: keep draining, now as the fiber the
                    // cascade stopped at.
                }
            }
        }
    }

    /// Switches [`Self::current`] to `target`, restoring its parked live
    /// state and delivering `value` into the stack window its own park
    /// recorded ([`crate::heap::FiberObject::resume_slot`]) — the shared
    /// "land a value at a fiber's resume point" step used by every direction
    /// a switch can complete (an ordinary `yield`/`call` handoff, and the
    /// fiber-floor capture's success/`try`-failure delivery, ADR-0030 §3/§6).
    ///
    /// `pub(crate)` so [`crate::primitive::fiber::fiber_yield`] can reuse it
    /// instead of hand-inlining the same four-step sequence.
    pub(crate) fn switch_to_fiber_and_deliver(&mut self, target: ObjRef, value: Value) {
        debug_assert_eq!(self.heap.fiber(target).status, crate::heap::FiberStatus::BlockedOnChild);
        if self.trace_fibers {
            let from_seq = self.heap.fiber(self.current).seq;
            let to_seq = self.heap.fiber(target).seq;

            // Resolve location where switch/resume happened
            let mut from_file = None;
            let mut from_line = 0;
            let mut from_name = None;
            if let Some(top) = self.frames.last() {
                let closure = self.heap.closure(top.closure);
                let module = self.heap.module(closure.module);
                let span_index = top.ip.saturating_sub(1);
                from_line = closure
                    .callable
                    .chunk
                    .line_at(span_index, module.source_at(closure.callable.chunk.source_id).map_or("", |s| s.as_str()));
                from_file = Some(module.name_sym);
                from_name = Some(closure.callable.name_sym);
            }

            let mut to_file = None;
            let mut to_line = 0;
            // Target fiber's frames are parked in target.frames
            if let Some(top) = self.heap.fiber(target).frames.last() {
                let closure = self.heap.closure(top.closure);
                let module = self.heap.module(closure.module);
                let span_index = top.ip.saturating_sub(1);
                to_line = closure
                    .callable
                    .chunk
                    .line_at(span_index, module.source_at(closure.callable.chunk.source_id).map_or("", |s| s.as_str()));
                to_file = Some(module.name_sym);
            }

            if self.trace_format_json {
                let mut json = format!("{{\"ev\":\"switch\",\"from\":{},\"to\":{}", from_seq, to_seq);
                if let Some(f) = from_file {
                    json.push_str(&format!(
                        ",\"from_at\":{{\"file\":\"{}.telos\",\"line\":{}}}",
                        self.resolve_symbol(f),
                        from_line
                    ));
                }
                if let Some(f) = to_file {
                    json.push_str(&format!(",\"to_at\":{{\"file\":\"{}.telos\",\"line\":{}}}", self.resolve_symbol(f), to_line));
                }
                json.push('}');
                tracing::debug!(target: "fibers", "{}", json);
            } else {
                let mut from_str = String::new();
                if let Some(f) = from_file {
                    let name_str = from_name.map_or(String::new(), |s| format!(" <{}>", self.resolve_symbol(s)));
                    from_str = format!("{} @ {}.telos:{}", name_str, self.resolve_symbol(f), from_line);
                }
                let mut to_str = String::new();
                if let Some(f) = to_file {
                    to_str = format!(" @ {}.telos:{}", self.resolve_symbol(f), to_line);
                }
                tracing::debug!(target: "fibers", "[fiber] switch  #{}{}  ──→  #{}{}", from_seq, from_str, to_seq, to_str);
            }
        }

        crate::vm_counter!(self, frame.fiber_switches);
        self.current = target;
        let slot = crate::primitive::fiber::load_live_from(self, target);
        self.stack.truncate(slot);
        self.stack.push(value);
        self.heap.fiber_mut(target).status = crate::heap::FiberStatus::Running;
    }

    /// Restores [`Self::current`] to `target` without pushing a success operand.
    /// Used when a child fiber fails under `Call` mode and an exception must be injected
    /// into the parent's control continuation / resume site.
    pub(crate) fn switch_to_fiber_without_deliver(&mut self, target: ObjRef) {
        debug_assert_eq!(self.heap.fiber(target).status, crate::heap::FiberStatus::BlockedOnChild);
        if self.trace_fibers {
            let from_seq = self.heap.fiber(self.current).seq;
            let to_seq = self.heap.fiber(target).seq;
            if self.trace_format_json {
                tracing::debug!(target: "fibers", "{{\"ev\":\"restore\",\"from\":{},\"to\":{}}}", from_seq, to_seq);
            } else {
                tracing::debug!(target: "fibers", "[fiber] restore  #{}  ──→  #{}", from_seq, to_seq);
            }
        }
        crate::vm_counter!(self, frame.fiber_switches);
        self.current = target;
        let slot = crate::primitive::fiber::load_live_from(self, target);
        self.stack.truncate(slot);
        self.heap.fiber_mut(target).status = crate::heap::FiberStatus::Running;
    }

    /// Executes one `Invoke`-shaped send: IC probe, exact-selector lookup + refill,
    /// rest-family fallback, then `doesNotUnderstand(_)` forward — method-lookup.md §1's
    /// miss order, in order.
    ///
    /// `cache_ip` is the index whose `caches`/`spans` slots this send owns. For a
    /// plain [`Bytecode::Invoke`] that is the instruction's own `ip`; for the fused
    /// [`Bytecode::InvokeLocal`]/[`Bytecode::InvokeConst`] it is `ip + 1` — the dead
    /// `Invoke` the fusion left behind (`Chunk::fuse_superinstructions`) — so a fused
    /// send probes the same cache slot and reports the same span as the pair it
    /// replaced.
    ///
    /// `callable` is the caller's hoisted [`Callable`] (F14 S1a). It is borrowed from a
    /// local `Rc`, not from `self.heap`, which is what lets this take `&mut self`.
    ///
    /// # Errors
    ///
    /// Propagates any [`RuntimeError`] the dispatched method raises.
    fn trait_binding_for_selection_in_world(
        &mut self,
        receiver: Value,
        selection: &crate::chunk::ExecutableTraitSelectionTarget,
        requirement_selector: &telos_common::selector::Selector,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<super::dispatch_world::WorldMethodBinding> {
        match selection {
            crate::chunk::ExecutableTraitSelectionTarget::DataComponent(component) => {
                // Semantic evidence has already selected this exact data
                // component. Runtime lookup only materializes its getter.
                let selector = self.interner.intern(&requirement_selector.encode());
                capture
                    .world()
                    .lookup_method(&self.heap, receiver.class(self), selector)
                    .ok_or_else(|| {
                        RuntimeError::Internal(format!(
                            "trait-selected data component {component:?} has no runtime projection getter for `{}`",
                            requirement_selector.encode()
                        ))
                    })
                    .map_err(Into::into)
            }
            crate::chunk::ExecutableTraitSelectionTarget::Callable(callable) => {
                self.resolve_conformance_method_in_world(callable, &callable.selector, receiver, capture)
            }
        }
    }

    fn materialize_trait_environment_in_world(
        &mut self,
        receiver: Value,
        spec: &crate::chunk::ExecutableTraitInvocationSpec,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<(
        crate::typing::RuntimeConformanceEnvironmentId,
        super::dispatch_world::WorldMethodBinding,
        crate::typing::RuntimeTypeEnvironmentId,
    )> {
        self.materialize_trait_environment_with_ground_bindings_in_world(receiver, spec, &[], capture)
    }

    /// Materializes one compiler-selected trait invocation while extending its
    /// exact type environment with authoritative late ground bindings.
    ///
    /// This is the interception adaptation seam: the compiler must supply the
    /// stable selected-callable parameter identities for Site/Arm. The runtime
    /// never infers roles from arity or spelling. Recipe bindings and call-entry
    /// evidence are materialized first; late bindings are then merged
    /// conflict-safely, so a disagreement fails instead of overwriting compiler
    /// evidence. Conformance slots and selected callable identity remain the
    /// same as ordinary exact trait invocation.
    pub(super) fn materialize_trait_environment_with_ground_bindings_in_world(
        &mut self,
        receiver: Value,
        spec: &crate::chunk::ExecutableTraitInvocationSpec,
        ground_bindings: &[(telos_type_meta::StableTypeParameterRef, crate::typing::RuntimeTypeRef)],
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<(
        crate::typing::RuntimeConformanceEnvironmentId,
        super::dispatch_world::WorldMethodBinding,
        crate::typing::RuntimeTypeEnvironmentId,
    )> {
        let caller_type_environment = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let caller_conformance_environment = self
            .frames
            .last()
            .map(|frame| frame.conformance_environment)
            .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
        self.materialize_trait_environment_with_ground_bindings_against_in_world(
            receiver,
            spec,
            caller_type_environment,
            caller_conformance_environment,
            ground_bindings,
            capture,
        )
    }

    pub(super) fn materialize_trait_environment_with_ground_bindings_against_in_world(
        &mut self,
        receiver: Value,
        spec: &crate::chunk::ExecutableTraitInvocationSpec,
        caller_type_environment: crate::typing::RuntimeTypeEnvironmentId,
        caller_conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        ground_bindings: &[(telos_type_meta::StableTypeParameterRef, crate::typing::RuntimeTypeRef)],
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<(
        crate::typing::RuntimeConformanceEnvironmentId,
        super::dispatch_world::WorldMethodBinding,
        crate::typing::RuntimeTypeEnvironmentId,
    )> {
        let mut bindings = spec.type_bindings.iter().cloned().collect::<std::collections::BTreeMap<_, _>>();
        if let Some(recipe) = &spec.call_environment_recipe {
            for (parameter, ty) in recipe.bindings.iter().cloned() {
                if bindings.insert(parameter, ty).is_some_and(|previous| previous != ty) {
                    return Err(RuntimeError::Internal("trait owner and method type bindings disagree".into()).into());
                }
            }
        }
        let recipe_type_environment = self.materialize_type_bindings_against(&bindings.into_iter().collect::<Vec<_>>(), caller_type_environment)?;
        let mut materialized_type_environment = self
            .runtime_type_environments
            .get(recipe_type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("materialized trait type environment {} is unavailable", recipe_type_environment.0)))?;
        for (parameter, value) in ground_bindings.iter() {
            materialized_type_environment = materialized_type_environment.with_binding_checked(parameter.clone(), *value).ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "late trait ground binding for {parameter:?} disagrees with compiler-projected type environment"
                ))
            })?;
        }
        let type_environment = self.runtime_type_environments.intern(materialized_type_environment);
        let is_trait_default = spec.selection_is_trait_default;
        let max_req_slot = if is_trait_default {
            spec.requirement_slots.iter().map(|(_, slot)| *slot as usize + 1).max().unwrap_or(0)
        } else {
            0
        };
        let max_ant_slot = spec.antecedent_slots.iter().map(|(slot, _, _)| *slot as usize + 1).max().unwrap_or(0);
        let mut slots = vec![None; max_req_slot.max(max_ant_slot)];
        if let Some(recipe) = &spec.call_environment_recipe {
            let environment =
                self.materialize_conformance_environment_against_in_world(recipe, caller_type_environment, caller_conformance_environment, capture)?;
            for (index, entry) in self
                .runtime_conformance_environments
                .get(environment)
                .ok_or_else(|| RuntimeError::Internal("trait call-entry conformance environment is unavailable".into()))?
                .slots
                .iter()
                .cloned()
                .enumerate()
            {
                if index >= slots.len() {
                    slots.resize(index + 1, None);
                }
                slots[index] = entry;
            }
        }

        for (slot, target, selector) in spec.antecedent_slots.iter() {
            // An antecedent is evidence for a type argument, not for the receiver.
            let binding = match target {
                crate::chunk::ExecutableTraitSelectionTarget::Callable(callable) => {
                    self.resolve_selected_conformance_method_in_world(callable, selector, capture)?
                }
                crate::chunk::ExecutableTraitSelectionTarget::DataComponent(_) => {
                    self.trait_binding_for_selection_in_world(receiver, target, selector, capture)?
                }
            };
            if (*slot as usize) < slots.len() {
                slots[*slot as usize] = Some(
                    crate::typing::RuntimeConformanceSlot::from_binding(&binding, type_environment, crate::typing::RuntimeConformanceEnvironmentId::EMPTY)
                        .with_selection(target.clone(), selector.clone())
                        .into(),
                );
            }
        }

        if is_trait_default {
            for (requirement, slot) in spec.requirement_slots.iter() {
                if let Some(target) = spec.requirement_target(requirement) {
                    let binding = self.trait_binding_for_selection_in_world(receiver, target, &requirement.selector, capture)?;
                    if (*slot as usize) < slots.len() {
                        slots[*slot as usize] = Some(
                            crate::typing::RuntimeConformanceSlot::from_binding(
                                &binding,
                                type_environment,
                                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                            )
                            .with_selection(target.clone(), requirement.selector.clone())
                            .into(),
                        );
                    }
                }
            }
        }
        let environment = self
            .runtime_conformance_environments
            .intern(crate::typing::RuntimeConformanceEnvironment::from_entries(slots));
        let binding = self.trait_binding_for_selection_in_world(receiver, &spec.selection, &spec.requirement.selector, capture)?;
        if let Some(recipe) = &spec.call_environment_recipe {
            self.validate_specialized_call(recipe, binding.head())?;
        }
        Ok((environment, binding, type_environment))
    }

    fn invoke_trait_selected(&mut self, callable: &Callable, ip: usize, selection_index: u16, arity: u8) -> VmDriveResult<()> {
        let spec = callable.chunk.executable_semantics.trait_invocation(selection_index).clone();
        let receiver_idx = self
            .stack
            .len()
            .checked_sub(arity as usize + 1)
            .ok_or(RuntimeError::Internal("trait invocation stack underflow".into()))?;
        let receiver = self.stack[receiver_idx];
        let source_range = callable.chunk.span_at(ip);
        let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
        let (conformance_environment, binding, type_environment) = self.materialize_trait_environment_in_world(receiver, &spec, &dispatch_world)?;
        let call_selector = spec.call_selector.as_ref().unwrap_or(&spec.requirement.selector);
        let selector = self.interner.intern(&call_selector.encode());
        let layout = self.invocation_layout_for_selector(selector, arity as usize)?;
        layout.validate_for_signature(&self.heap.method(binding.head()).signature)?;
        let send_site = callable.chunk.dispatch_send_site_at(ip);
        self.call_world_binding_with_selector_as_and_environments_at_site(
            &receiver,
            &binding,
            arity as usize,
            selector,
            Some(layout),
            source_range,
            self.current_caller_authority(),
            type_environment,
            conformance_environment,
            send_site,
            Some(&spec),
        )
    }

    /// Re-resolve compiler-selected witness authority for a live capability.
    /// A handle-only slot is intentionally not sufficient: reconstructing
    /// authority from the old method would freeze or broaden the selection.
    pub(super) fn live_family_witness_binding_in_world(
        &mut self,
        slot: &crate::typing::RuntimeConformanceSlot,
        requirement: &telos_semantic::traits::TraitRequirementId,
        receiver: Value,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<super::dispatch_world::WorldMethodBinding> {
        let selection = slot
            .selection
            .as_ref()
            .ok_or_else(|| RuntimeError::NotAllowed("live Family requires canonical conformance witness provenance".into()))?;
        if selection.selector != requirement.selector {
            return Err(RuntimeError::NotAllowed("live Family witness disagrees with acquired requirement".into()).into());
        }
        if requirement.side.is_class() && receiver.is_nil() {
            return match &selection.target {
                crate::chunk::ExecutableTraitSelectionTarget::Callable(callable) => {
                    self.resolve_selected_conformance_method_in_world(callable, &selection.selector, capture)
                }
                crate::chunk::ExecutableTraitSelectionTarget::DataComponent(_) => {
                    Err(RuntimeError::NotAllowed("class-side live Family cannot target a data component".into()).into())
                }
            };
        }
        self.trait_binding_for_selection_in_world(receiver, &selection.target, &selection.selector, capture)
    }

    pub(super) fn resolve_existential_family_slot(
        &self,
        receiver: Value,
        spec: &crate::modules::semantic_lowering::ExistentialRequirementInvocationSpec,
    ) -> PhResult<(crate::typing::RuntimeExistentialEvidenceId, Value, crate::typing::RuntimeConformanceSlot)> {
        let carrier = self
            .existential_carrier(receiver)
            .ok_or_else(|| RuntimeError::NotAllowed("existential Family target is not an existential carrier".into()))?;
        let carrier_evidence = carrier.evidence;
        let underlying = carrier.underlying;
        let evidence = self
            .runtime_existential_evidence
            .get(carrier_evidence)
            .ok_or_else(|| RuntimeError::NotAllowed("existential Family evidence is absent".into()))?;
        let view = evidence
            .views
            .get(spec.view_hint as usize)
            .filter(|v| v.trait_ref == spec.trait_ref)
            .or_else(|| evidence.view_for(&spec.trait_ref))
            .ok_or_else(|| RuntimeError::NotAllowed("existential Family evidence has no matching trait view".into()))?;
        let witness = view
            .slot(spec.slot)
            .ok_or_else(|| RuntimeError::NotAllowed("existential Family witness slot is absent".into()))?;
        Ok((carrier_evidence, underlying, witness))
    }

    /// Refresh the selected witness's own proof environment, not the acquiring
    /// caller's unrelated slots. Nested evidence is for static type arguments,
    /// so resolve each canonical target independently of the Family receiver.
    pub(super) fn refresh_family_witness_environment_in_world(
        &mut self,
        environment: crate::typing::RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<crate::typing::RuntimeConformanceEnvironmentId> {
        use crate::typing::{RuntimeConformanceEnvironment, RuntimeConformanceEnvironmentId, RuntimeConformanceSlot};
        fn refresh(
            vm: &mut VM,
            id: RuntimeConformanceEnvironmentId,
            capture: &super::send::DispatchWorldCapture,
            memo: &mut std::collections::HashMap<RuntimeConformanceEnvironmentId, RuntimeConformanceEnvironmentId>,
            depth: usize,
        ) -> PhResult<RuntimeConformanceEnvironmentId> {
            if id == RuntimeConformanceEnvironmentId::EMPTY {
                return Ok(id);
            }
            if let Some(&updated) = memo.get(&id) {
                return Ok(updated);
            }
            if depth >= 128 {
                return Err(RuntimeError::NotAllowed("live Family witness environment exceeds nesting limit".into()).into());
            }
            let old = vm
                .runtime_conformance_environments
                .get(id)
                .cloned()
                .ok_or_else(|| RuntimeError::Internal("live Family witness environment is absent".into()))?;
            let mut slots = Vec::with_capacity(old.slots.len());
            for slot in old.slots.iter() {
                let Some(slot) = slot else {
                    slots.push(None);
                    continue;
                };
                let RuntimeConformanceEntry::Method(slot) = slot else {
                    slots.push(Some(slot.clone()));
                    continue;
                };
                let selection = slot
                    .selection
                    .as_ref()
                    .ok_or_else(|| RuntimeError::NotAllowed("live Family nested witness has no canonical provenance".into()))?;
                let binding = match &selection.target {
                    crate::chunk::ExecutableTraitSelectionTarget::Callable(callable) => {
                        vm.resolve_selected_conformance_method_in_world(callable, &selection.selector, capture)?
                    }
                    crate::chunk::ExecutableTraitSelectionTarget::DataComponent(component) => {
                        let class = vm.resolve_declaration_class(&component.owner)?;
                        let selector = vm.interner.intern(&selection.selector.encode());
                        capture
                            .world()
                            .lookup_method(&vm.heap, class, selector)
                            .ok_or_else(|| RuntimeError::NotAllowed("live Family data-component witness is absent".into()))?
                    }
                };
                let nested = refresh(vm, slot.conformance_environment, capture, memo, depth + 1)?;
                slots.push(Some(
                    RuntimeConformanceSlot::from_binding(&binding, slot.type_environment, nested)
                        .with_selection(selection.target.clone(), selection.selector.clone())
                        .into(),
                ));
            }
            let updated = vm.runtime_conformance_environments.intern(RuntimeConformanceEnvironment::from_entries(slots));
            memo.insert(id, updated);
            Ok(updated)
        }
        refresh(self, environment, capture, &mut std::collections::HashMap::new(), 0)
    }

    /// A slot holds the witness selected for the static type argument. A receiver
    /// of a subclass still answers with its own override of that witness.
    fn dynamic_witness_override_in_world(
        &self,
        slot_entry: &crate::typing::RuntimeConformanceSlot,
        receiver: Value,
        capture: &super::send::DispatchWorldCapture,
    ) -> super::dispatch_world::WorldMethodBinding {
        let witness = slot_entry.method;
        let Some(holder) = self.heap.method(witness).holder else {
            return slot_entry.world_binding();
        };
        let receiver_class = receiver.class(self);
        if receiver_class == holder || !self.is_subclass_of(receiver_class, holder) {
            return slot_entry.world_binding();
        }
        capture
            .world()
            .lookup_method_with_definer(&self.heap, receiver_class, self.heap.method(witness).signature.selector)
            .filter(|(_, defining)| is_strict_subclass(&self.heap, *defining, holder))
            .map(|(binding, _)| binding)
            .unwrap_or_else(|| slot_entry.world_binding())
    }

    fn invoke_trait_requirement(&mut self, callable: &Callable, ip: usize, spec_index: u16, arity: u8) -> VmDriveResult<()> {
        let conformance_environment = self
            .frames
            .last()
            .map(|frame| frame.conformance_environment)
            .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
        self.invoke_trait_requirement_with_evidence(callable, ip, spec_index, arity, conformance_environment)
    }

    fn invoke_trait_requirement_with_evidence(
        &mut self,
        callable: &Callable,
        ip: usize,
        spec_index: u16,
        arity: u8,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        let spec = callable.chunk.executable_semantics.trait_requirement_invocation(spec_index).clone();
        let slot_entry = self
            .runtime_conformance_environments
            .entry(conformance_environment, spec.requirement_slot)
            .ok_or_else(|| RuntimeError::Internal(format!("no active conformance target for requirement {:?}", spec.requirement)))?;
        let slot_entry = match slot_entry {
            RuntimeConformanceEntry::Method(slot) => slot,
            RuntimeConformanceEntry::Packed(view) => {
                if view.requirement != spec.requirement {
                    return Err(RuntimeError::Internal("packed witness requirement mismatch".into()).into());
                }
                return self.invoke_packed_requirement(
                    callable,
                    ip,
                    &view,
                    spec.call_selector.as_ref(),
                    arity,
                    spec.call_environment_recipe.as_deref(),
                    conformance_environment,
                );
            }
        };
        let receiver_idx = self
            .stack
            .len()
            .checked_sub(arity as usize + 1)
            .ok_or(RuntimeError::Internal("trait requirement stack underflow".into()))?;
        let source_range = callable.chunk.span_at(ip);
        let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
        let binding = if spec.requirement.side == telos_semantic::identity::DispatchSide::Class {
            slot_entry.world_binding()
        } else {
            self.dynamic_witness_override_in_world(&slot_entry, self.stack[receiver_idx], &dispatch_world)
        };
        let receiver = if spec.requirement.side == telos_semantic::identity::DispatchSide::Class {
            if let Some(holder) = self.heap.method(binding.head()).holder {
                self.stack[receiver_idx] = Value::obj(holder);
                Value::obj(holder)
            } else {
                self.stack[receiver_idx]
            }
        } else {
            self.stack[receiver_idx]
        };
        let call_selector = spec.call_selector.as_ref().unwrap_or(&spec.requirement.selector);
        let selector = self.interner.intern(&call_selector.encode());
        let layout = self.invocation_layout_for_selector(selector, arity as usize)?;
        layout.validate_for_signature(&self.heap.method(binding.head()).signature)?;
        let send_site = callable.chunk.dispatch_send_site_at(ip);
        let (type_environment, method_conf_env) = if let Some(recipe) = spec.call_environment_recipe.as_deref() {
            self.compose_trait_requirement_environments_in_world(&slot_entry, binding.head(), recipe, conformance_environment, &dispatch_world)?
        } else {
            // A materialized witness slot owns the invocation environments of
            // that witness. EMPTY is a complete statement that the witness has
            // no local type/evidence payload; it is not a request to inherit
            // the enclosing frame. In particular, caller Self is activation-
            // relative and must never leak into a different witness receiver.
            (slot_entry.type_environment, slot_entry.conformance_environment)
        };
        self.call_world_binding_with_selector_as_and_environments_at_site(
            &receiver,
            &binding,
            arity as usize,
            selector,
            Some(layout),
            source_range,
            self.current_caller_authority(),
            type_environment,
            method_conf_env,
            send_site,
            None,
        )
    }

    fn compose_trait_requirement_environments_in_world(
        &mut self,
        slot_entry: &crate::typing::RuntimeConformanceSlot,
        witness: crate::heap::ObjRef,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        caller_conformance_env_id: crate::typing::RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<(crate::typing::RuntimeTypeEnvironmentId, crate::typing::RuntimeConformanceEnvironmentId)> {
        self.compose_trait_family_call_environments_in_world(
            slot_entry.type_environment,
            slot_entry.conformance_environment,
            witness,
            recipe,
            caller_conformance_env_id,
            capture,
        )
    }

    pub(super) fn compose_trait_family_call_environments_in_world(
        &mut self,
        witness_type_env_id: crate::typing::RuntimeTypeEnvironmentId,
        witness_conf_env_id: crate::typing::RuntimeConformanceEnvironmentId,
        witness: crate::heap::ObjRef,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        call_site_conformance_env_id: crate::typing::RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<(crate::typing::RuntimeTypeEnvironmentId, crate::typing::RuntimeConformanceEnvironmentId)> {
        let method = match self.heap.method(witness).kind {
            crate::method::MethodKind::ModuleProjection(crate::method::ModuleProjection::ForwardMethod { target_method, .. }) => target_method,
            _ => witness,
        };
        let method = self.resolve_inherited_alias_leaf(method, "trait requirement inherited alias has no exact delegate")?;
        self.ensure_method_semantics(method)?;
        let selected_selector = self.resolve_symbol(self.heap.method(method).signature.selector);
        let selected_is_rest = self.heap.method(method).signature.rest.is_some();
        if !selected_is_rest && selected_selector != recipe.callable.selector.as_ref() {
            return Err(RuntimeError::Internal(format!(
                "trait requirement call selected `{selected_selector}` for `{}`",
                recipe.callable.selector
            ))
            .into());
        }
        let Some(call_ref) = self.typing_registry.method_semantics.get(method) else {
            return Err(RuntimeError::Internal(format!(
                "trait requirement call: selected witness `{selected_selector}` has no canonical runtime callable metadata for {:?}",
                recipe.callable
            ))
            .into());
        };
        let (actual_callable, witness_parameters) = {
            let pool = self
                .typing_registry
                .get_pool(call_ref.pool)
                .ok_or_else(|| RuntimeError::Internal("trait requirement call metadata pool is unavailable".into()))?;
            let actual = pool
                .bundle
                .callables
                .get(call_ref.record.0 as usize)
                .ok_or_else(|| RuntimeError::Internal("trait requirement call metadata record is unavailable".into()))?;
            let parameters = actual
                .generic_signature
                .and_then(|sig_id| pool.bundle.generic_signatures.get(sig_id.0 as usize))
                .map(|sig| sig.parameters.clone())
                .unwrap_or_default();
            (actual.callable.clone(), parameters)
        };

        let caller_type_env_id = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let caller_type_env = self
            .runtime_type_environments
            .get(caller_type_env_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("missing caller runtime type environment {}", caller_type_env_id.0)))?;

        let mut merged_type_env = self
            .runtime_type_environments
            .get(witness_type_env_id)
            .cloned()
            .unwrap_or_else(|| crate::typing::RuntimeTypeEnvironment::new(Vec::new()));
        for (parameter, type_recipe) in recipe.bindings.iter().cloned() {
            let target_parameter = match &parameter.owner {
                telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(_) => {
                    witness_parameters.get(parameter.index as usize).cloned().ok_or_else(|| {
                        RuntimeError::Internal(format!(
                            "trait requirement witness {:?} lacks method generic parameter at index {}",
                            actual_callable, parameter.index
                        ))
                    })?
                }
                _ => parameter,
            };
            let ty = crate::typing::instantiate_type_recipe(type_recipe, &caller_type_env, &mut self.runtime_typing_context, &self.typing_registry)
                .ok_or_else(|| {
                    RuntimeError::Internal("trait requirement call-entry type recipe could not be instantiated against caller environment".into())
                })?;
            merged_type_env = merged_type_env.with_binding_checked(target_parameter.clone(), ty).ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "trait requirement method type binding for {target_parameter:?} disagrees with witness environment"
                ))
            })?;
        }
        let type_environment = self.runtime_type_environments.intern(merged_type_env);

        let mut method_slots = Vec::with_capacity(recipe.conformance_slots.len());
        for slot_recipe in recipe.conformance_slots.iter() {
            method_slots.push(self.materialize_single_conformance_slot_in_world(slot_recipe, call_site_conformance_env_id, capture)?);
        }

        let mut combined_slots = if witness_conf_env_id != crate::typing::RuntimeConformanceEnvironmentId::EMPTY {
            self.runtime_conformance_environments
                .get(witness_conf_env_id)
                .ok_or_else(|| RuntimeError::Internal("trait requirement witness conformance environment is unavailable".into()))?
                .slots
                .to_vec()
        } else {
            Vec::new()
        };

        if !method_slots.is_empty() {
            if actual_callable == recipe.callable && combined_slots.iter().any(|slot| slot.is_none()) {
                // TraitDefault witnesses lay out [owner_slots..., Self_slot, method_slots..., requirement_slots...]
                // with `None` slots reserved ahead of the trailing requirement slots.
                let last_none = combined_slots
                    .iter()
                    .rposition(|slot| slot.is_none())
                    .ok_or_else(|| RuntimeError::Internal("trait-default witness environment has no open slots for method generics".into()))?;
                let start = last_none
                    .checked_add(1)
                    .and_then(|end| end.checked_sub(method_slots.len()))
                    .ok_or_else(|| RuntimeError::Internal("trait-default witness environment has insufficient open slots for method generics".into()))?;
                for (offset, slot) in method_slots.into_iter().enumerate() {
                    if combined_slots[start + offset].is_some() {
                        return Err(RuntimeError::Internal("trait-default witness environment open slot collision for method generics".into()).into());
                    }
                    combined_slots[start + offset] = slot;
                }
            } else {
                combined_slots.extend(method_slots);
            }
        }

        let method_conf_env = self
            .runtime_conformance_environments
            .intern(crate::typing::RuntimeConformanceEnvironment::from_entries(combined_slots));
        Ok((type_environment, method_conf_env))
    }

    fn invoke_at(
        &mut self,
        callable: &Callable,
        cache_ip: usize,
        arity: u8,
        selector_idx: u16,
        call_environment: Option<&crate::typing::RuntimeCallEnvironmentRecipe>,
    ) -> VmDriveResult<()> {
        crate::vm_counter!(self, send.invoke_total);
        let arity = arity as usize;
        let receiver_idx = self.stack.len() - 1 - arity;
        let receiver = self.unwrap_existential(self.stack[receiver_idx]);
        self.stack[receiver_idx] = receiver;
        crate::vm_counter!(self, send.value_class_before_ic);
        let receiver_class = receiver.class(self);
        let site = callable.chunk.invoke_site(cache_ip).expect("invoke site must exist for Invoke");
        let span_ip = site.span_ip as usize;
        let source_range = callable.chunk.span_at(span_ip);
        crate::vm_counter!(self, send.dispatch_world_capture);
        let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
        if call_environment.is_some() {
            crate::vm_counter!(self, send.call_env_recipe_present);
        }

        let (selector_sym, base_sym, kind, family_gateway, layout_owned, send_site) = if let Some(shape) = site.shape.as_ref() {
            (
                shape.selector,
                shape.base,
                shape.kind,
                shape.family_gateway,
                std::borrow::Cow::Borrowed(&shape.layout),
                site.boundary.clone(),
            )
        } else {
            let selector_val = callable.chunk.constants[selector_idx as usize];
            let selector_sym = selector_val.as_symbol().unwrap();
            crate::vm_counter!(self, send.layout_build);
            crate::vm_counter!(self, send.selector_decode);
            let layout = self.invocation_layout_for_selector(selector_sym, arity)?;
            crate::vm_counter!(self, send.send_site_lookup);
            let send_site = callable.chunk.dispatch_send_site_at(span_ip);
            crate::vm_counter!(self, send.selector_decode);
            let (selector_base, _, kind) = decode_selector(self.resolve_symbol(selector_sym));
            let base_sym = self.interner.intern(&selector_base);
            let family_gateway = match (selector_base.as_str(), kind) {
                ("call", SignatureKind::Method(_)) => Some(crate::chunk::PreparedFamilyGateway::CallMethod),
                ("value", SignatureKind::Getter) | ("get", SignatureKind::Method(_)) if arity == 0 => Some(crate::chunk::PreparedFamilyGateway::Getter),
                (_, SignatureKind::SubscriptGet(_)) => Some(crate::chunk::PreparedFamilyGateway::SubscriptGet),
                (_, SignatureKind::SubscriptSet(_)) => Some(crate::chunk::PreparedFamilyGateway::SubscriptSet),
                _ => None,
            };
            (selector_sym, base_sym, kind, family_gateway, std::borrow::Cow::Owned(layout), send_site)
        };
        let layout = layout_owned.as_ref();
        let checked_tuple_operation = send_site.as_ref().and_then(|site| site.tuple_at_ref()).map(|checked| checked.operation);
        if let Some(operation) = checked_tuple_operation {
            let expected_selector = operation.expected_selector();
            let allowed_gateway = matches!(
                (operation, family_gateway),
                (
                    crate::primitive::tuple::TupleCheckedOperation::RaisingInteger
                        | crate::primitive::tuple::TupleCheckedOperation::RaisingSymbol
                        | crate::primitive::tuple::TupleCheckedOperation::RangeSlice,
                    Some(crate::chunk::PreparedFamilyGateway::SubscriptGet),
                )
            );
            if arity != 1 || self.resolve_symbol(selector_sym) != expected_selector || (family_gateway.is_some() && !allowed_gateway) {
                return Err(RuntimeError::Internal("checked Tuple operation site has an invalid invocation shape".into()).into());
            }
        }

        if matches!(family_gateway, Some(crate::chunk::PreparedFamilyGateway::CallMethod))
            && let Some(id) = receiver.as_obj()
            && matches!(self.heap.get(id), Object::UnboundFamily(_))
        {
            let authority = self.current_caller_authority();
            let view = ArgumentView::from_layout(receiver_idx, layout.clone(), authority.0, authority.1);
            self.activate_unbound_family_callable_in_world(id, view, source_range, call_environment, send_site, &dispatch_world)?;
            return Ok(());
        }
        let family_invocation = match family_gateway {
            Some(crate::chunk::PreparedFamilyGateway::CallMethod) => Some(super::send::FamilyInvocationKind::Method),
            Some(crate::chunk::PreparedFamilyGateway::Getter) => Some(super::send::FamilyInvocationKind::Getter),
            _ => None,
        };
        if let Some(recipe) = call_environment
            && let Some(invocation) = family_invocation
            && receiver.as_obj().is_some_and(|id| matches!(self.heap.get(id), Object::Family(_)))
        {
            let authority = self.current_caller_authority();
            let view = ArgumentView::from_layout(receiver_idx, layout.clone(), authority.0, authority.1);
            self.activate_family_with_kind_and_recipe_in_world(view, invocation, source_range, Some(recipe), send_site, &dispatch_world)?;
            return Ok(());
        }

        let type_environment = call_environment.map(|recipe| self.materialize_call_environment(recipe)).transpose()?;
        let conformance_environment = call_environment
            .map(|recipe| self.materialize_conformance_environment_in_world(recipe, &dispatch_world))
            .transpose()?;

        // A Family owns the selector shape of a callable reference. Bracket
        // sends therefore activate the family directly instead of looking up
        // the Family protocol's ordinary methods.
        if matches!(
            family_gateway,
            Some(crate::chunk::PreparedFamilyGateway::SubscriptGet | crate::chunk::PreparedFamilyGateway::SubscriptSet)
        ) && receiver
            .as_obj()
            .is_some_and(|id| matches!(self.heap.get(id), Object::Family(_) | Object::AssociatedFamily(_)))
        {
            self.dispatch_selector_window_as_at_site_in_world(
                receiver_idx,
                selector_sym,
                layout.clone(),
                source_range,
                self.current_caller_authority(),
                send_site,
                dispatch_world.clone(),
            )?;
            return Ok(());
        }

        // Cache probe. A direct method cached under the captured generation is
        // self-contained and may be entered even if a newer world is now
        // current. Route heads are different: their heap arm table is mutable,
        // so a cached head must be re-associated with the captured world's
        // frozen arm array before selection.
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.cache_probe += 1);
        let cached = site
            .cache
            .get()
            .filter(|slot| slot.class == receiver_class && slot.version == dispatch_world.generation())
            .map(|slot| slot.method);

        let type_environment = type_environment.unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let conformance_environment = conformance_environment.unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
        let caller_authority = self.current_caller_authority();

        // A certified Tuple result cannot be supplied by a route, rest method,
        // DNU handler or attributed replacement. Resolve in the captured world
        // before entering any ordinary fallback path.
        if let Some(operation) = checked_tuple_operation {
            let binding = dispatch_world
                .world()
                .lookup_method(&self.heap, receiver_class, selector_sym)
                .ok_or_else(|| RuntimeError::Internal("checked Tuple operation site has no exact native binding".into()))?;
            let method = match (operation, &binding) {
                (
                    crate::primitive::tuple::TupleCheckedOperation::RaisingInteger
                    | crate::primitive::tuple::TupleCheckedOperation::RaisingSymbol
                    | crate::primitive::tuple::TupleCheckedOperation::RangeSlice,
                    super::dispatch_world::WorldMethodBinding::Route { arms, .. },
                ) => arms
                    .iter()
                    .flatten()
                    .copied()
                    .find(|&arm| crate::primitive::tuple::is_checked_tuple_lookup_native_method(self, arm, operation))
                    .ok_or_else(|| RuntimeError::Internal("checked Tuple operation site has no exact native arm".into()))?,
                (_, super::dispatch_world::WorldMethodBinding::Direct(bound)) => match (operation, self.heap.method(*bound).route.as_deref()) {
                    (
                        crate::primitive::tuple::TupleCheckedOperation::RaisingInteger
                        | crate::primitive::tuple::TupleCheckedOperation::RaisingSymbol
                        | crate::primitive::tuple::TupleCheckedOperation::RangeSlice,
                        Some(crate::method::MethodRoute::Head { arms }),
                    ) => arms
                        .iter()
                        .flatten()
                        .copied()
                        .find(|&arm| crate::primitive::tuple::is_checked_tuple_lookup_native_method(self, arm, operation))
                        .ok_or_else(|| RuntimeError::Internal("checked Tuple operation site has no exact native arm".into()))?,
                    _ => *bound,
                },
                _ => {
                    return Err(RuntimeError::Internal("checked Tuple operation site selected a non-direct binding".into()).into());
                }
            };
            let authorized = crate::primitive::tuple::is_checked_tuple_lookup_native_method(self, method, operation);
            if !authorized || self.heap.method(method).attribute_chain.is_some() {
                return Err(RuntimeError::Internal("checked Tuple operation site selected an unauthorized binding".into()).into());
            }
            if let Some(recipe) = call_environment {
                self.validate_specialized_call(recipe, method)?;
            }
            return self.call_selected_method_at_site(
                &receiver,
                method,
                arity,
                selector_sym,
                Some(layout.clone()),
                source_range,
                caller_authority,
                type_environment,
                conformance_environment,
                send_site,
                Some(super::send::SelectedSend {
                    binding: &binding,
                    world: Some(&dispatch_world),
                    specialized_call: None,
                }),
            );
        }

        if let Some(method) = cached
            && !matches!(self.heap.method(method).kind, MethodKind::RouteHead)
        {
            crate::vm_counter!(self, send.ic_hit);
            crate::vm_counter!(self, send.method_activations);
            if let Some(recipe) = call_environment {
                self.validate_specialized_call(recipe, method)?;
            }
            let (call_type_env, call_conf_env) = if let Some(recipe) = call_environment {
                self.prepare_specialized_call_environments_in_world(recipe, method, type_environment, conformance_environment)?
            } else {
                (type_environment, conformance_environment)
            };
            if self.heap.method(method).signature.rest.is_some() {
                let positional_count = layout.structural_positionals();
                let labels = layout.labels();
                if !matches!(kind, SignatureKind::Method(_)) {
                    return self.forward_does_not_understand_with_site_in_world(
                        receiver_idx,
                        selector_sym,
                        source_range,
                        caller_authority,
                        send_site,
                        &dispatch_world,
                    );
                }
                let original_candidate = send_site.as_ref().and_then(|site| site.actual_scalar_candidate_arc()).cloned();
                self.activate_rest_method_as_with_environment_at_site(
                    &receiver,
                    method,
                    receiver_idx,
                    positional_count,
                    labels,
                    selector_sym,
                    source_range,
                    caller_authority,
                    call_type_env,
                    call_conf_env,
                    send_site,
                    original_candidate.as_deref(),
                )?;
            } else {
                self.call_method_with_selector_as_and_environments_at_site(
                    &receiver,
                    method,
                    arity,
                    selector_sym,
                    Some(layout.clone()),
                    source_range,
                    caller_authority,
                    call_type_env,
                    call_conf_env,
                    send_site,
                )?;
            }
            return Ok(());
        }

        crate::vm_counter!(self, send.ic_miss);

        if let Some(binding) = dispatch_world.world().lookup_method(&self.heap, receiver_class, selector_sym) {
            crate::vm_counter!(self, send.method_activations);
            let selected = match self.resolve_world_binding_method(&binding, arity, caller_authority)? {
                super::send::WorldBindingResolution::Selected(method) => method,
                super::send::WorldBindingResolution::Consumed => return Ok(()),
            };
            if self.dispatch_world_capture_is_current(&dispatch_world) {
                site.cache.set(Some(crate::chunk::InlineCache {
                    class: receiver_class,
                    method: binding.head(),
                    version: dispatch_world.generation(),
                }));
            }
            if let Some(recipe) = call_environment
                && !matches!(self.heap.method(selected).kind, MethodKind::RouteHead)
            {
                self.validate_specialized_call(recipe, selected)?;
            }
            let (call_type_env, call_conf_env) = if let Some(recipe) = call_environment
                && !matches!(self.heap.method(selected).kind, MethodKind::RouteHead)
            {
                self.prepare_specialized_call_environments_in_world(recipe, selected, type_environment, conformance_environment)?
            } else {
                (type_environment, conformance_environment)
            };
            self.call_selected_method_at_site(
                &receiver,
                selected,
                arity,
                selector_sym,
                Some(layout.clone()),
                source_range,
                caller_authority,
                call_type_env,
                call_conf_env,
                send_site,
                Some(super::send::SelectedSend {
                    binding: &binding,
                    world: Some(&dispatch_world),
                    specialized_call: call_environment,
                }),
            )?;
            return Ok(());
        }

        crate::vm_counter!(self, send.rest_lookup);
        let positional_count = layout.structural_positionals();
        let labels = layout.labels();
        let rest = if matches!(kind, SignatureKind::Method(_)) {
            dispatch_world
                .world()
                .lookup_rest_method(&self.heap, receiver_class, base_sym)
                .filter(|binding| {
                    InvocationLayout::validate_signature_shape(&self.heap.method(binding.head()).signature, positional_count, labels, false).is_ok()
                })
        } else {
            None
        };

        if let Some(binding) = rest {
            let selected = match self.resolve_world_binding_method_with_layout(&binding, arity, caller_authority, Some(layout))? {
                super::send::WorldBindingResolution::Selected(method) => method,
                super::send::WorldBindingResolution::Consumed => return Ok(()),
            };
            if self.dispatch_world_capture_is_current(&dispatch_world) {
                site.cache.set(Some(crate::chunk::InlineCache {
                    class: receiver_class,
                    method: binding.head(),
                    version: dispatch_world.generation(),
                }));
            }
            if let Some(recipe) = call_environment {
                self.validate_specialized_call(recipe, selected)?;
            }
            let (call_type_env, call_conf_env) = if let Some(recipe) = call_environment {
                self.prepare_specialized_call_environments_in_world(recipe, selected, type_environment, conformance_environment)?
            } else {
                (type_environment, conformance_environment)
            };
            let original_candidate = send_site.as_ref().and_then(|site| site.actual_scalar_candidate_arc()).cloned();
            self.activate_rest_method_as_with_environment_at_site(
                &receiver,
                selected,
                receiver_idx,
                positional_count,
                labels,
                selector_sym,
                source_range,
                caller_authority,
                call_type_env,
                call_conf_env,
                send_site,
                original_candidate.as_deref(),
            )?;
        } else {
            self.forward_does_not_understand_with_site_in_world(receiver_idx, selector_sym, source_range, caller_authority, send_site, &dispatch_world)?;
        }
        Ok(())
    }

    /// Confirms that a specialized callsite still dispatches to the canonical
    /// callable identity published by semantic analysis. The selector check is
    /// the fail-closed floor; loaded metadata supplies the owner/side identity
    /// through the VM method semantic index.
    /// Binds canonical callable metadata for `method`'s holder when it is
    /// still missing: `impl` blocks attach members after `FinalizeClass`
    /// bound the declaration, so the first specialized call rebinds it.
    pub(crate) fn resolve_inherited_alias_leaf(&self, mut method: crate::heap::ObjRef, missing_message: &str) -> Result<crate::heap::ObjRef, RuntimeError> {
        let mut visited = Vec::new();
        while matches!(self.heap.method(method).kind, crate::method::MethodKind::InheritedAlias) {
            if visited.contains(&method) {
                return Err(RuntimeError::Internal("inherited alias delegation forms a cycle".into()));
            }
            visited.push(method);
            method = self
                .heap
                .method(method)
                .inherited_alias
                .as_ref()
                .and_then(|alias| alias.delegate)
                .ok_or_else(|| RuntimeError::Internal(missing_message.into()))?;
        }
        Ok(method)
    }

    pub(crate) fn ensure_method_semantics(&mut self, method: crate::heap::ObjRef) -> Result<(), RuntimeError> {
        let method = self.resolve_inherited_alias_leaf(method, "inherited alias has no exact delegate")?;
        if self.typing_registry.method_semantics.get(method).is_some() {
            return Ok(());
        }
        let Some(holder) = self.heap.method(method).holder else {
            return Ok(());
        };
        let instance_class = if let Some(instance) = self
            .classes
            .values()
            .copied()
            .find(|class| *class != holder && self.heap.class(*class).class == holder)
        {
            Some(instance)
        } else if self.classes.values().any(|class| *class == holder) {
            Some(holder)
        } else {
            self.classes.values().copied().find(|class| self.heap.class(*class).class == holder)
        };
        if let Some(class) = instance_class {
            self.bind_metadata_for_class(class)
                .map_err(|error| RuntimeError::Internal(format!("{error:?}")))?;
        }
        Ok(())
    }

    pub(crate) fn validate_specialized_call(
        &mut self,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        method: crate::heap::ObjRef,
    ) -> Result<(), RuntimeError> {
        let method = match self.heap.method(method).kind {
            crate::method::MethodKind::ModuleProjection(crate::method::ModuleProjection::ForwardMethod { target_method, .. }) => target_method,
            _ => method,
        };
        let method = self.resolve_inherited_alias_leaf(method, "specialized call inherited alias has no exact delegate")?;
        self.ensure_method_semantics(method)?;
        let selected_selector = self.resolve_symbol(self.heap.method(method).signature.selector);
        // A rest declaration legitimately serves a fixed-arity call site: its
        // declared selector (`f(_,_,***)`) differs from the caller's (`f(_,_)`).
        // A typed-route arm likewise installs under the shared entry selector,
        // while its canonical callable identity carries the arm-local suffix.
        // Route arms therefore skip only this spelling precheck; their exact
        // callable metadata is mandatory and checked below.
        let selected_is_rest = self.heap.method(method).signature.rest.is_some();
        let recipe_arm_entry = telos_semantic::identity::split_source_callable_selector(recipe.callable.selector.as_ref())
            .filter(|(_, local)| !local.is_primary())
            .map(|(selector, _)| selector);
        let selector_matches = selected_selector == recipe.callable.selector.as_ref() || recipe_arm_entry.is_some_and(|entry| selected_selector == entry);
        if !selected_is_rest && !selector_matches {
            return Err(RuntimeError::Internal(format!(
                "specialized call selected `{selected_selector}` for `{}`",
                recipe.callable.selector
            )));
        }
        let Some(call_ref) = self.typing_registry.method_semantics.get(method) else {
            if recipe_arm_entry.is_some() {
                return Err(RuntimeError::Internal(
                    "specialized typed-route arm has no exact canonical callable metadata".into(),
                ));
            }
            // A generated stub authenticates specialized calls only through
            // certified source callable binders derived from `S`, never by
            // selector match or builtin fallback.
            if matches!(self.heap.method(method).kind, crate::method::MethodKind::ProxyStub) {
                if self
                    .heap
                    .method(method)
                    .proxy_stub
                    .as_ref()
                    .is_some_and(|spec| spec.source_binders.contains(&recipe.callable))
                {
                    return Ok(());
                }
                return Err(RuntimeError::NotAllowed(
                    "specialized proxy route has no certified source callable binder".into(),
                ));
            }
            if matches!(
                recipe.callable.owner.enclosing_declaration().map(|declaration| &declaration.module.project),
                Some(telos_type_meta::identity::StableProjectRef::Builtin { .. })
            ) {
                return Ok(());
            }
            return Err(RuntimeError::Internal(format!(
                "specialized call: selected method has no canonical runtime callable metadata for {:?}",
                recipe.callable
            )));
        };
        let actual = self
            .typing_registry
            .get_pool(call_ref.pool)
            .and_then(|pool| pool.bundle.callables.get(call_ref.record.0 as usize))
            .ok_or_else(|| RuntimeError::Internal("specialized call metadata reference is unavailable".into()))?;
        // Invoking a callable value (`&receiver.member()` captured, then
        // `value()`) selects the builtin `Function.call()` trampoline, while the
        // recipe names the captured member it forwards to. The captured entry
        // re-validates its own recipe when it is activated.
        let is_function_call_trampoline = actual.callable.selector.as_ref() == "call()"
            && actual.callable.owner.enclosing_declaration().is_some_and(|declaration| {
                matches!(declaration.module.project, telos_type_meta::identity::StableProjectRef::Builtin { .. })
                    && declaration.module.path.iter().map(|segment| segment.as_ref()).eq(["callable", "function"])
                    && declaration.path.iter().map(|segment| segment.as_ref()).eq(["Function"])
            });
        let is_route_arm_of_entry = matches!(self.heap.method(method).route.as_deref(), Some(crate::method::MethodRoute::Arm(_)))
            && !recipe.callable.selector.contains('\u{1f}')
            && actual.callable.owner == recipe.callable.owner
            && actual.callable.side == recipe.callable.side
            && actual.callable.selector.strip_prefix(recipe.callable.selector.as_ref()).is_some_and(|rest| {
                rest.is_empty()
                    || rest
                        .strip_prefix('\u{1f}')
                        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
            });
        let is_inherited_data_impl_method = matches!(
            (&actual.callable.owner, &recipe.callable.owner),
            (
                telos_type_meta::identity::StableCallableOwnerRef::Variant(variant),
                telos_type_meta::identity::StableCallableOwnerRef::Declaration(decl),
            ) if &variant.owner == decl
        ) && actual.callable.side == recipe.callable.side
            && actual.callable.selector == recipe.callable.selector;
        let is_subclass_override = self.is_verified_subclass_override(&actual.callable, &recipe.callable);
        if actual.callable != recipe.callable
            && !is_function_call_trampoline
            && !is_route_arm_of_entry
            && !is_inherited_data_impl_method
            && !is_subclass_override
        {
            return Err(RuntimeError::Internal(format!(
                "specialized call canonical callable identity mismatch: metadata {:?} vs recipe {:?}",
                actual.callable, recipe.callable
            )));
        }
        Ok(())
    }

    /// Returns `true` when `actual` is a verified strict-subclass override of
    /// `recipe` (same dispatch side, matching selector, distinct nominal
    /// declaration owners, and live superclass chain proves `actual` strictly
    /// inherits from `recipe`).
    pub(crate) fn is_verified_subclass_override(
        &self,
        actual: &telos_type_meta::identity::StableCallableRef,
        recipe: &telos_type_meta::identity::StableCallableRef,
    ) -> bool {
        if actual.side != recipe.side || actual.selector != recipe.selector {
            return false;
        }
        let (
            telos_type_meta::identity::StableCallableOwnerRef::Declaration(actual_decl),
            telos_type_meta::identity::StableCallableOwnerRef::Declaration(recipe_decl),
        ) = (&actual.owner, &recipe.owner)
        else {
            return false;
        };
        if actual_decl == recipe_decl {
            return false;
        }
        let (Some(actual_class), Some(recipe_class)) = (
            self.typing_registry.resolve_nominal(actual_decl),
            self.typing_registry.resolve_nominal(recipe_decl),
        ) else {
            return false;
        };
        is_strict_subclass(&self.heap, actual_class, recipe_class)
    }

    /// Materializes call environments for a verified subclass override, or
    /// falls back to the caller-materialized environments for exact/other
    /// recipes.
    ///
    /// For a strict subclass override, superclass owner bindings
    /// (`Declaration(recipe_decl)`) are dropped because `send.rs` derives the
    /// subclass's own owner type and conformance environments from `receiver`.
    /// Any method-local bindings (`Callable(_)`) are re-keyed onto the
    /// override's own generic parameter identities.
    pub(super) fn prepare_specialized_call_environments_in_world(
        &mut self,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        selected: crate::heap::ObjRef,
        default_type_env: crate::typing::RuntimeTypeEnvironmentId,
        default_conf_env: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> Result<(crate::typing::RuntimeTypeEnvironmentId, crate::typing::RuntimeConformanceEnvironmentId), RuntimeError> {
        let leaf = match self.heap.method(selected).kind {
            crate::method::MethodKind::ModuleProjection(crate::method::ModuleProjection::ForwardMethod { target_method, .. }) => target_method,
            _ => selected,
        };
        let leaf = self.resolve_inherited_alias_leaf(leaf, "specialized override alias has no delegate")?;
        let Some(call_ref) = self.typing_registry.method_semantics.get(leaf) else {
            return Ok((default_type_env, default_conf_env));
        };
        let Some((actual_callable, actual_parameters)) = self.typing_registry.get_pool(call_ref.pool).and_then(|pool| {
            let record = pool.bundle.callables.get(call_ref.record.0 as usize)?;
            let parameters = record
                .generic_signature
                .and_then(|sig_id| pool.bundle.generic_signatures.get(sig_id.0 as usize))
                .map(|sig| sig.parameters.clone())
                .unwrap_or_default();
            Some((record.callable.clone(), parameters))
        }) else {
            return Ok((default_type_env, default_conf_env));
        };
        if !self.is_verified_subclass_override(&actual_callable, &recipe.callable) {
            return Ok((default_type_env, default_conf_env));
        }

        let caller_type_env_id = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let caller_type_env = self
            .runtime_type_environments
            .get(caller_type_env_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("missing caller runtime type environment {}", caller_type_env_id.0)))?;

        let mut rekeyed = Vec::new();
        for (parameter, type_recipe) in recipe.bindings.iter().cloned() {
            let telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(_) = &parameter.owner else {
                // Drop superclass owner bindings; receiver specialization supplies the subclass owner env.
                continue;
            };
            let target_parameter = actual_parameters.get(parameter.index as usize).cloned().ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "subclass override {:?} lacks method generic parameter at index {}",
                    actual_callable, parameter.index
                ))
            })?;
            let ty = crate::typing::instantiate_type_recipe(type_recipe, &caller_type_env, &mut self.runtime_typing_context, &self.typing_registry)
                .ok_or_else(|| RuntimeError::Internal("subclass override method type recipe could not be instantiated against caller environment".into()))?;
            rekeyed.push((target_parameter, ty));
        }
        if rekeyed.is_empty() {
            return Ok((
                crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            ));
        }
        let type_env = self.runtime_type_environments.intern(crate::typing::RuntimeTypeEnvironment::new(rekeyed));
        Ok((type_env, crate::typing::RuntimeConformanceEnvironmentId::EMPTY))
    }

    pub(super) fn materialize_call_environment(
        &mut self,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
    ) -> Result<crate::typing::RuntimeTypeEnvironmentId, RuntimeError> {
        self.materialize_type_bindings(&recipe.bindings)
    }

    /// Instantiates a checked case call's type bindings against the caller
    /// environment augmented with the exact opened case's constructor type
    /// bindings. Fails closed if the case carries no constructor bindings,
    /// carries an invalid `Self`, conflicts with the caller environment, or
    /// leaves any binding ungrounded.
    pub(super) fn materialize_call_environment_with_case_bindings(
        &mut self,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        case_type_environment: crate::typing::RuntimeTypeEnvironmentId,
    ) -> Result<crate::typing::RuntimeTypeEnvironmentId, RuntimeError> {
        let caller_id = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let caller_env = self
            .runtime_type_environments
            .get(caller_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("missing caller runtime type environment {}", caller_id.0)))?;
        let case_env = self
            .runtime_type_environments
            .get(case_type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("missing opened-case constructor type environment {}", case_type_environment.0)))?;
        if case_env.self_type.is_some() || case_env.bindings.is_empty() {
            return Err(RuntimeError::Internal(
                "opened case lacks exact constructor type bindings for checked case call".into(),
            ));
        }
        let merged = caller_env
            .merge_checked_with_values(
                &case_env,
                |left, right| crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left, right),
                |left, right| crate::typing::identity::equivalent_values(&self.runtime_typing_context, &self.typing_registry, left, right),
            )
            .ok_or_else(|| RuntimeError::Internal("caller and opened-case constructor type environments conflict".into()))?;
        if recipe.bindings.is_empty() {
            return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        }
        let mut materialized = Vec::with_capacity(recipe.bindings.len());
        for (parameter, type_recipe) in recipe.bindings.iter().cloned() {
            crate::perf_counter!(telos_observability::PerfCounter::RuntimeTypeRecipeInstantiations, 1);
            let ty = crate::typing::instantiate_ground_type_recipe(type_recipe, &merged, &mut self.runtime_typing_context, &self.typing_registry).ok_or_else(
                || {
                    RuntimeError::Internal(format!(
                        "checked case-call type recipe could not be grounded for parameter {parameter:?}, recipe {type_recipe:?}"
                    ))
                },
            )?;
            materialized.push((parameter, ty));
        }
        Ok(self.runtime_type_environments.intern(crate::typing::RuntimeTypeEnvironment::new(materialized)))
    }

    /// Materialize a closed complete type-pack witness into physical lane
    /// contracts. The checked pack gateway refuses symbolic/open results
    /// that cannot be instantiated against the caller's generic environment.
    fn checked_complete_pack_entries(
        &self,
        ty: crate::typing::RuntimeTypeRef,
    ) -> Option<(Vec<crate::typing::RuntimeTypeRef>, Vec<(Box<str>, crate::typing::RuntimeTypeRef)>)> {
        use crate::typing::{RuntimeTypeRef as R, overlay::RuntimeOverlayTypeNode as O};
        use telos_type_meta::type_node::TypeNode as N;
        let (positionals, labeled) = match ty {
            R::Base { pool, node } => {
                let N::CompleteTypePack { positionals, labeled } = &self.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form else {
                    return None;
                };
                (R::Base { pool, node: *positionals }, R::Base { pool, node: *labeled })
            }
            R::Overlay(id) => {
                let O::CompleteTypePack { positionals, labeled } = self.runtime_typing_context.overlay.type_node(id)? else {
                    return None;
                };
                (*positionals, *labeled)
            }
        };
        let positionals = match positionals {
            R::Base { pool, node } => {
                let N::TypePack(elements) = &self.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form else {
                    return None;
                };
                elements.iter().map(|node| R::Base { pool, node: *node }).collect()
            }
            R::Overlay(id) => {
                let O::TypePack(elements) = self.runtime_typing_context.overlay.type_node(id)? else {
                    return None;
                };
                elements.to_vec()
            }
        };
        let labeled = match labeled {
            R::Base { pool, node } => {
                let N::LabeledTypePack(elements) = &self.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form else {
                    return None;
                };
                elements
                    .iter()
                    .map(|entry| (entry.label.clone(), R::Base { pool, node: entry.element }))
                    .collect()
            }
            R::Overlay(id) => {
                let O::LabeledTypePack(elements) = self.runtime_typing_context.overlay.type_node(id)? else {
                    return None;
                };
                elements.iter().map(|entry| (entry.label.clone(), entry.element)).collect()
            }
        };
        Some((positionals, labeled))
    }

    /// Checked module complete-rest activation. A dynamically assembled window
    /// must still match the statically selected callable and its instantiated
    /// lane contract; never forward a checked environment through DNU or an
    /// unrelated exact overload.
    #[allow(clippy::too_many_arguments)]
    fn invoke_checked_module_rest_pack(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        base: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        complete_tuple_source: Option<crate::heap::CompleteTupleSource>,
    ) -> VmDriveResult<()> {
        use telos_type_meta::generic::StableTypeParameterOwnerRef;
        use telos_type_meta::identity::{StableCallableOwnerRef, StableDispatchSide};
        let fail = |detail: &str| RuntimeError::Internal(format!("checked module pack call: {detail}"));
        let receiver = self.stack[receiver_idx];
        if self.frames.last().is_none() {
            return Err(fail("no caller frame").into());
        }
        let [binding] = recipe.bindings.as_ref() else {
            return Err(fail("expected one generic lane binding").into());
        };
        let StableCallableOwnerRef::Declaration(owner) = &recipe.callable.owner else {
            return Err(fail("invalid module callable owner").into());
        };
        // A foreign provider must resolve through the registered, complete
        // stable module identity and the canonical live module registry.
        // Never trust a receiver's name, class, or an import alias.
        let canonical_provider = self
            .typing_registry
            .runtime_module_identity(&owner.module)
            .and_then(|id| self.module_registry.get(id))
            .map(|record| record.object)
            .ok_or_else(|| fail("canonical provider module is not registered"))?;
        if receiver != Value::obj(canonical_provider)
            || !owner.is_module_behavior()
            || recipe.callable.side != StableDispatchSide::Instance
            || !matches!(&binding.0.owner, StableTypeParameterOwnerRef::Callable(owner) if *owner == recipe.callable)
            || !recipe.conformance_slots.is_empty()
        {
            return Err(fail("invalid module receiver or binder authority").into());
        }
        layout.validate_window(receiver_idx, self.stack.len())?;
        let capture = self.capture_dispatch_world_for_send_site(source_range);
        let class = receiver.class(self);
        let world_binding = capture
            .world()
            .lookup_method(&self.heap, class, selector)
            .or_else(|| capture.world().lookup_rest_method(&self.heap, class, base))
            .ok_or_else(|| fail("selected rest binding is absent"))?;
        let super::dispatch_world::WorldMethodBinding::Direct(method) = world_binding else {
            return Err(fail("routed pack activation is outside the checked profile").into());
        };
        let object = self.heap.method(method);
        if !matches!(object.kind, MethodKind::Closure(body) if Value::obj(self.heap.closure(body).module) == receiver)
            || object.route.is_some()
            || object.attribute_chain.is_some()
            || object.inherited_alias.is_some()
            || !object.signature.rest.as_ref().is_some_and(|rest| {
                rest.fixed_positionals() == 0 && rest.fixed_labels().is_empty() && matches!(rest.mode(), crate::method::RestMode::Complete { .. })
            })
        {
            return Err(fail("selected method is not an ordinary complete-rest closure").into());
        }
        self.validate_specialized_call(recipe, method)?;
        // Unlike the general gateway, require exact retained metadata even
        // for builtin project identities.
        let metadata = self
            .typing_registry
            .method_semantics
            .get(method)
            .and_then(|call| self.typing_registry.get_pool(call.pool)?.bundle.callables.get(call.record.0 as usize))
            .ok_or_else(|| fail("selected method has no retained callable metadata"))?;
        if metadata.callable != recipe.callable {
            return Err(fail("selected method identity differs from checked recipe").into());
        }
        let caller_id = self.active_caller_type_environment()?;
        let caller = self
            .runtime_type_environments
            .get(caller_id)
            .cloned()
            .ok_or_else(|| fail("caller environment is unavailable"))?;
        let ty = crate::typing::instantiate_ground_type_recipe(binding.1, &caller, &mut self.runtime_typing_context, &self.typing_registry)
            .ok_or_else(|| fail("generic lane has no ground instantiated witness"))?;
        let environment = self
            .runtime_type_environments
            .intern(crate::typing::RuntimeTypeEnvironment::new(vec![(binding.0.clone(), ty)]));
        let (positionals, labeled) = self
            .checked_complete_pack_entries(ty)
            .ok_or_else(|| fail("generic lane is not a closed complete type pack"))?;
        if positionals.len() != layout.structural_positionals()
            || labeled.len() != layout.labeled_count()
            || labeled
                .iter()
                .zip(layout.labels())
                .any(|((label, _), symbol)| label.as_ref() != self.resolve_symbol(*symbol))
        {
            return Err(fail("expanded physical lanes disagree with checked type pack").into());
        }
        // Use the grounded caller specialization, not value-derived runtime
        // classes or a widened declaration contract, for the captured Tuple.
        // The checks above restrict this to a direct unmediated closure.
        use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeTupleElement};
        let types = positionals.iter().copied().chain(labeled.iter().map(|(_, ty)| *ty)).collect::<Vec<_>>();
        for (index, ty) in types.iter().copied().enumerate() {
            let value = self.stack[receiver_idx + 1 + index];
            if crate::typing::membership::reflected_value_membership(self, value, ty) != crate::typing::membership::ReflectedMembership::Member {
                return Err(fail("expanded operand does not satisfy its checked lane type").into());
            }
        }
        // A complete forwarded source can be reused only if its *visible*
        // descriptor is equivalent to the checked closed lane. Otherwise
        // materialize a fresh typed Tuple; never retag an existing object.
        let complete_tuple_source = complete_tuple_source.filter(|source| {
            if source.positional_start != 0 || source.labeled_start != 0 || types.is_empty() {
                return false;
            }
            let elements = positionals
                .iter()
                .map(|ty| RuntimeTupleElement { label: None, ty: *ty })
                .chain(labeled.iter().map(|(label, ty)| RuntimeTupleElement {
                    label: Some(label.clone()),
                    ty: *ty,
                }))
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let expected = self.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(elements));
            let actual = crate::typing::reify::runtime_type_of_value(self, source.value);
            crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, actual, expected)
        });
        let component_types = ScalarRestArgumentTypes(types.into_iter().map(Some).collect::<Vec<_>>().into_boxed_slice());
        let typed_capture = complete_tuple_source.is_none().then_some(&component_types);
        crate::method::InvocationLayout::validate_signature_shape(
            &self.heap.method(method).signature,
            layout.structural_positionals(),
            layout.labels(),
            false,
        )?;
        self.call_rest_method_as_with_environments_at_site(
            &receiver,
            method,
            receiver_idx,
            layout.structural_positionals(),
            layout.labels(),
            selector,
            source_range,
            self.current_caller_authority(),
            environment,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            send_site,
            complete_tuple_source,
            typed_capture,
        )
    }

    fn super_send_environments(
        &mut self,
        callable: &Callable,
        ip: usize,
        method: crate::heap::ObjRef,
        world: &super::send::DispatchWorldCapture,
    ) -> PhResult<(crate::typing::RuntimeTypeEnvironmentId, crate::typing::RuntimeConformanceEnvironmentId)> {
        let Some(recipe) = callable.chunk.resolved_call_environment_at(ip) else {
            return Ok((
                crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            ));
        };
        self.validate_specialized_call(recipe, method)?;
        Ok((
            self.materialize_call_environment(recipe)?,
            self.materialize_conformance_environment_in_world(recipe, world)?,
        ))
    }

    fn record_active_case_type_environment(&mut self, case_env_id: crate::typing::RuntimeTypeEnvironmentId) -> Result<(), RuntimeError> {
        let Some(current_id) = self.frames.last().map(|frame| frame.case_type_environment) else {
            return Ok(());
        };
        if current_id == case_env_id {
            return Ok(());
        }
        let next_id = if current_id == crate::typing::RuntimeTypeEnvironmentId::EMPTY {
            case_env_id
        } else {
            let current = self
                .runtime_type_environments
                .get(current_id)
                .cloned()
                .ok_or_else(|| RuntimeError::Internal(format!("missing frame case type environment {}", current_id.0)))?;
            let opened = self
                .runtime_type_environments
                .get(case_env_id)
                .cloned()
                .ok_or_else(|| RuntimeError::Internal(format!("missing opened case type environment {}", case_env_id.0)))?;
            self.runtime_type_environments.intern(current.merge_case_bindings(&opened))
        };
        if let Some(frame) = self.frames.last_mut() {
            frame.case_type_environment = next_id;
        }
        Ok(())
    }

    pub(crate) fn active_caller_type_environment(&mut self) -> Result<crate::typing::RuntimeTypeEnvironmentId, RuntimeError> {
        let Some(frame) = self.frames.last() else {
            return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        };
        let base_id = frame.type_environment;
        let case_id = frame.case_type_environment;
        if case_id == crate::typing::RuntimeTypeEnvironmentId::EMPTY {
            return Ok(base_id);
        }
        if base_id == crate::typing::RuntimeTypeEnvironmentId::EMPTY {
            return Ok(case_id);
        }
        let base = self
            .runtime_type_environments
            .get(base_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("missing caller runtime type environment {}", base_id.0)))?;
        let case_env = self
            .runtime_type_environments
            .get(case_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("missing caller case runtime type environment {}", case_id.0)))?;
        Ok(self.runtime_type_environments.intern(base.merge_case_bindings(&case_env)))
    }

    fn materialize_type_bindings(
        &mut self,
        bindings: &[(telos_type_meta::StableTypeParameterRef, crate::typing::RuntimeTypeRecipe)],
    ) -> Result<crate::typing::RuntimeTypeEnvironmentId, RuntimeError> {
        let parent_id = self.active_caller_type_environment()?;
        self.materialize_type_bindings_against(bindings, parent_id)
    }

    pub(super) fn materialize_type_bindings_against(
        &mut self,
        bindings: &[(telos_type_meta::StableTypeParameterRef, crate::typing::RuntimeTypeRecipe)],
        parent_id: crate::typing::RuntimeTypeEnvironmentId,
    ) -> Result<crate::typing::RuntimeTypeEnvironmentId, RuntimeError> {
        crate::perf_counter!(telos_observability::PerfCounter::RuntimeBindingRecipeRequests, 1);
        // Even an empty or closed recipe must reject an invalid caller ID.
        let parent = self
            .runtime_type_environments
            .get(parent_id)
            .ok_or_else(|| RuntimeError::Internal(format!("missing caller runtime type environment {}", parent_id.0)))?;
        if bindings.is_empty() {
            return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        }
        crate::vm_counter!(self, send.type_env_materialize);
        // Closed recipes are returned unchanged by instantiate_type_recipe and
        // cannot depend on the parent's bindings or dynamic Self. Templates can
        // yield unresolved projections or erased values, so do not cache them.
        let closed = bindings.iter().all(|(_, recipe)| matches!(recipe, crate::typing::RuntimeTypeRecipe::Closed(_)));
        if closed {
            if let Some(id) = self
                .runtime_type_environments
                .closed_binding_recipe(self.typing_registry.binding_recipe_epoch(), bindings)
            {
                crate::vm_counter!(self, send.closed_binding_reuses);
                crate::perf_counter!(telos_observability::PerfCounter::RuntimeBindingRecipeCacheHits, 1);
                crate::perf_counter!(telos_observability::PerfCounter::RuntimeClosedEnvironmentReuses, 1);
                return Ok(id);
            }
            crate::perf_counter!(telos_observability::PerfCounter::RuntimeBindingRecipeCacheMisses, 1);
        }
        let mut materialized = Vec::with_capacity(bindings.len());
        let mut materialized_values = Vec::new();
        for (parameter, type_recipe) in bindings.iter().cloned() {
            crate::perf_counter!(telos_observability::PerfCounter::RuntimeTypeRecipeInstantiations, 1);
            if let Some(value_ref) = crate::typing::environment::instantiate_static_value_recipe(type_recipe, parent, &self.typing_registry)
                && self.typing_registry.parameter_is_value_classified(&parameter)
            {
                materialized_values.push((parameter, value_ref));
                continue;
            }
            let ty = crate::typing::instantiate_type_recipe(type_recipe, parent, &mut self.runtime_typing_context, &self.typing_registry).ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "generic call-entry type recipe could not be instantiated for parameter {parameter:?}, recipe {type_recipe:?}, against parent {:?}",
                    parent.bindings
                ))
            })?;
            materialized.push((parameter, ty));
        }
        let env = crate::typing::RuntimeTypeEnvironment::new_with_values(materialized, materialized_values)
            .ok_or_else(|| RuntimeError::Internal("generic call-entry bindings alias type and static-value lanes".into()))?;
        let result = self.runtime_type_environments.intern(env);
        if closed {
            self.runtime_type_environments
                .cache_closed_binding_recipe(self.typing_registry.binding_recipe_epoch(), bindings, result);
        }
        Ok(result)
    }

    /// Resolves a trait selection whose `Self` is `receiver`, so an override on
    /// the receiver's dynamic class wins over the statically selected callable.
    pub(super) fn resolve_conformance_method_in_world(
        &mut self,
        callable: &telos_semantic::identity::CallableId,
        selector: &telos_common::selector::Selector,
        receiver: Value,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<super::dispatch_world::WorldMethodBinding> {
        if let Some(&method) = self.detached_method_objects.get(callable) {
            return Ok(super::dispatch_world::WorldMethodBinding::capture(&self.heap, method));
        }
        let selector_sym = self.interner.intern(&selector.encode());
        if let Some(binding) = capture.world().lookup_method(&self.heap, receiver.class(self), selector_sym) {
            return Ok(binding);
        }
        self.resolve_selected_conformance_method_in_world(callable, selector, capture)
    }

    /// Resolves evidence for a type argument from its selected callable alone.
    /// The value receiving the enclosing call has no relation to that argument,
    /// and may answer the same selector with an unrelated method.
    pub(crate) fn resolve_selected_conformance_method_in_world(
        &mut self,
        callable: &telos_semantic::identity::CallableId,
        selector: &telos_common::selector::Selector,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<super::dispatch_world::WorldMethodBinding> {
        if let Some(&method) = self.detached_method_objects.get(callable) {
            return Ok(super::dispatch_world::WorldMethodBinding::capture(&self.heap, method));
        }
        let selector_sym = self.interner.intern(&selector.encode());
        let class_id = callable.owner.try_declaration().and_then(|decl| self.resolve_declaration_class(decl).ok());
        let binding = class_id.and_then(|cls| {
            let class_obj = if callable.side.is_class() { self.heap.class(cls).class } else { cls };
            capture.world().lookup_method(&self.heap, class_obj, selector_sym)
        });
        binding.ok_or_else(|| RuntimeError::Internal(format!("trait-selected callable {callable:?} has no executable method")).into())
    }

    pub(super) fn materialize_conformance_environment_in_world(
        &mut self,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<crate::typing::RuntimeConformanceEnvironmentId> {
        let caller_type_environment = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let caller_conformance_env_id = self
            .frames
            .last()
            .map(|frame| frame.conformance_environment)
            .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
        self.materialize_conformance_environment_against_in_world(recipe, caller_type_environment, caller_conformance_env_id, capture)
    }

    pub(super) fn materialize_conformance_environment_against_in_world(
        &mut self,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        caller_type_environment: crate::typing::RuntimeTypeEnvironmentId,
        caller_conformance_env_id: crate::typing::RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<crate::typing::RuntimeConformanceEnvironmentId> {
        if recipe.conformance_slots.is_empty() {
            return Ok(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
        }

        crate::vm_counter!(self, send.conformance_env_materialize);
        let mut slots = Vec::with_capacity(recipe.conformance_slots.len());
        for slot_recipe in recipe.conformance_slots.iter() {
            slots.push(self.materialize_conformance_entry_against(slot_recipe, caller_type_environment, caller_conformance_env_id, capture)?);
        }
        Ok(self
            .runtime_conformance_environments
            .intern(crate::typing::RuntimeConformanceEnvironment::from_entries(slots)))
    }

    pub(crate) fn materialize_single_conformance_slot_in_world(
        &mut self,
        slot_recipe: &crate::typing::RuntimeConformanceSlotRecipe,
        caller_conformance_env_id: crate::typing::RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<Option<RuntimeConformanceEntry>> {
        let caller_type_environment = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        self.materialize_conformance_entry_against(slot_recipe, caller_type_environment, caller_conformance_env_id, capture)
    }

    pub(crate) fn materialize_single_conformance_slot_against(
        &mut self,
        slot_recipe: &crate::typing::RuntimeConformanceSlotRecipe,
        caller_type_environment: crate::typing::RuntimeTypeEnvironmentId,
        caller_conformance_env_id: crate::typing::RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<Option<crate::typing::RuntimeConformanceSlot>> {
        self.materialize_conformance_entry_against(slot_recipe, caller_type_environment, caller_conformance_env_id, capture)?
            .map(RuntimeConformanceEntry::into_method)
            .transpose()
    }

    /// Reifies a checked witness recipe in the environment of its semantic
    /// caller, which may differ from the frame currently atop the VM stack.
    pub(crate) fn materialize_conformance_entry_against(
        &mut self,
        slot_recipe: &crate::typing::RuntimeConformanceSlotRecipe,
        caller_type_environment: crate::typing::RuntimeTypeEnvironmentId,
        caller_conformance_env_id: crate::typing::RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<Option<RuntimeConformanceEntry>> {
        use crate::typing::{RuntimeConformanceEnvironment, RuntimeConformanceEnvironmentId, RuntimeConformanceSlot, RuntimeConformanceSlotRecipe};

        let (callable, selector, type_bindings, nested_slots) = match slot_recipe {
            RuntimeConformanceSlotRecipe::Selection {
                callable,
                selector,
                nested_slots,
            } => (callable, selector, &[][..], nested_slots),
            RuntimeConformanceSlotRecipe::Packed(view) => return Ok(Some(RuntimeConformanceEntry::Packed(Arc::clone(view)))),
            RuntimeConformanceSlotRecipe::Forwarded(caller_slot) => {
                return Ok(self.runtime_conformance_environments.entry(caller_conformance_env_id, *caller_slot));
            }
            RuntimeConformanceSlotRecipe::DerivedConditional {
                callable,
                selector,
                type_bindings,
                nested_slots,
            } => (callable, selector, type_bindings.as_ref(), nested_slots),
        };
        let binding = self.resolve_selected_conformance_method_in_world(callable, selector, capture)?;
        let type_environment = if type_bindings.is_empty() {
            crate::typing::RuntimeTypeEnvironmentId::EMPTY
        } else {
            self.materialize_type_bindings_against(type_bindings, caller_type_environment)?
        };
        let conformance_environment = if nested_slots.is_empty() {
            RuntimeConformanceEnvironmentId::EMPTY
        } else {
            let len = nested_slots.iter().map(|(slot, _)| *slot as usize + 1).max().unwrap_or(0);
            let mut slots = vec![None; len];
            for (slot, recipe) in nested_slots.iter() {
                // Each checked prerequisite is expressed in the original
                // caller's bindings, with its own independent witness layout.
                slots[*slot as usize] = self.materialize_conformance_entry_against(recipe, caller_type_environment, caller_conformance_env_id, capture)?;
            }
            self.runtime_conformance_environments.intern(RuntimeConformanceEnvironment::from_entries(slots))
        };
        Ok(Some(
            RuntimeConformanceSlot::from_binding(&binding, type_environment, conformance_environment)
                .with_selection(crate::chunk::ExecutableTraitSelectionTarget::Callable(callable.clone()), selector.clone())
                .into(),
        ))
    }

    fn pack_existential(&mut self, callable: &Callable, spec_idx: u16) -> PhResult<()> {
        let value = self.pop()?;
        let underlying = self.unwrap_existential(value);
        let spec = callable.chunk.executable_semantics.existential_pack(spec_idx).clone();
        let evidence_recipe = match &spec.recipe {
            crate::modules::semantic_lowering::ExistentialPackRecipe::Exact(recipe)
            | crate::modules::semantic_lowering::ExistentialPackRecipe::Assumed(recipe)
            | crate::modules::semantic_lowering::ExistentialPackRecipe::Derived(recipe) => recipe,
            crate::modules::semantic_lowering::ExistentialPackRecipe::Union { alternatives } => {
                let mut chosen = None;
                for (discriminator, recipe) in alternatives.iter() {
                    if discriminator.matches(self, underlying) {
                        chosen = Some(recipe);
                        break;
                    }
                }
                chosen.unwrap_or_else(|| &alternatives.last().expect("union alternatives cannot be empty").1)
            }
        };

        let dispatch_world = self.capture_dispatch_world();
        let caller_conformance_env_id = self
            .frames
            .last()
            .map(|f| f.conformance_environment)
            .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
        let mut views = Vec::with_capacity(evidence_recipe.views.len());
        for view_recipe in evidence_recipe.views.iter() {
            let mut slots = Vec::with_capacity(view_recipe.slots.len());
            for slot_recipe in view_recipe.slots.iter() {
                let slot = match slot_recipe {
                    Some(recipe) => self
                        .materialize_single_conformance_slot_in_world(recipe, caller_conformance_env_id, &dispatch_world)?
                        .map(RuntimeConformanceEntry::into_method)
                        .transpose()?,
                    None => None,
                };
                slots.push(slot);
            }
            views.push(crate::typing::conformance_environment::RuntimeExistentialView::new(
                view_recipe.trait_ref.clone(),
                slots,
            ));
        }

        let evidence = crate::typing::conformance_environment::RuntimeExistentialEvidence::new(views);
        let evidence_id = self.runtime_existential_evidence.intern(evidence);
        let carrier_ref = self
            .heap
            .alloc(crate::heap::Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
                underlying,
                evidence: evidence_id,
            })));
        self.stack.push(Value::existential(carrier_ref));
        Ok(())
    }

    /// Opens the `Dynamic` value on top of the stack at `any Tr`.
    ///
    /// The proof is about the concrete receiver, so a method that merely shares
    /// a requirement's selector is never consulted, let alone invoked.
    /// The caller roots the operand until the witness-bearing view is installed.
    /// A missing conformance is distinct from an unavailable proof.
    pub(crate) fn try_pack_runtime_existential(&mut self, value: Value, target: &telos_semantic::traits::TraitRef) -> PhResult<Option<Value>> {
        // A value packed elsewhere keeps the witness it was packed with.
        if let Some(evidence) = self
            .existential_carrier(value)
            .map(|carrier| carrier.evidence)
            .and_then(|id| self.runtime_existential_evidence.get(id))
            && evidence.view_for(target).is_some()
        {
            return Ok(Some(value));
        }
        let underlying = self.unwrap_existential(value);
        let evidence = crate::typing::runtime_conformance::prove_runtime_existential_evidence(self, underlying, target, "checked pack")?;
        let Some(evidence) = evidence else { return Ok(None) };
        let evidence = self.runtime_existential_evidence.intern(evidence);
        let carrier = self
            .heap
            .alloc(crate::heap::Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
                underlying,
                evidence,
            })));
        Ok(Some(Value::existential(carrier)))
    }

    fn pack_existential_checked(&mut self, callable: &Callable, spec_idx: u16) -> VmDriveResult<()> {
        let spec = callable.chunk.executable_semantics.checked_existential_pack(spec_idx).clone();
        // The operand stays on the stack, and so rooted, until it is replaced.
        let value = *self
            .stack
            .last()
            .ok_or_else(|| RuntimeError::Internal("checked existential pack stack underflow".into()))?;
        let Some(packed) = self.try_pack_runtime_existential(value, &spec.target_trait_ref)? else {
            let underlying = self.unwrap_existential(value);
            // Legacy subclasses without an explicit conformance have no witness.
            // They raise through the class primitive that static throws select.
            if crate::primitive::error::raises_through_transitional_class(self, underlying, &spec.target_trait_ref) {
                crate::primitive::error::error_raise(self, &underlying, &[])?;
                return Err(RuntimeError::Internal("transitional Error raise returned".into()).into());
            }
            let environment = self
                .frames
                .last()
                .and_then(|frame| self.runtime_type_environments.get(frame.type_environment))
                .cloned()
                .ok_or_else(|| RuntimeError::Internal("checked existential pack has no frame type environment".into()))?;
            let expected = crate::typing::instantiate_type_recipe(spec.target, &environment, &mut self.runtime_typing_context, &self.typing_registry)
                .ok_or_else(|| RuntimeError::Internal("checked existential target has no runtime type".into()))?;
            return Err(self.boundary_type_error(underlying, expected)?.into());
        };
        *self.stack.last_mut().expect("checked pack operand is still on the stack") = packed;
        Ok(())
    }

    fn invoke_existential_requirement(&mut self, callable: &Callable, ip: usize, spec_index: u16, arity: u8) -> VmDriveResult<()> {
        let spec = callable.chunk.executable_semantics.existential_requirement_invocation(spec_index);
        self.invoke_packed_requirement(
            callable,
            ip,
            spec,
            spec.call_selector.as_ref(),
            arity,
            None,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn invoke_packed_requirement(
        &mut self,
        callable: &Callable,
        ip: usize,
        spec: &crate::modules::semantic_lowering::ExistentialRequirementInvocationSpec,
        call_selector_override: Option<&telos_common::selector::Selector>,
        arity: u8,
        method_recipe: Option<&crate::typing::RuntimeCallEnvironmentRecipe>,
        caller_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        let receiver_idx = self
            .stack
            .len()
            .checked_sub(arity as usize + 1)
            .ok_or_else(|| RuntimeError::Internal("existential requirement stack underflow".into()))?;
        let receiver_val = self.stack[receiver_idx];
        let carrier = self
            .existential_carrier(receiver_val)
            .ok_or_else(|| RuntimeError::Internal(format!("existential dispatch target is not an existential carrier: {:?}", receiver_val.tag())))?;
        let carrier_evidence = carrier.evidence;
        let underlying = carrier.underlying;
        self.stack[receiver_idx] = underlying;

        let slot_entry = {
            let evidence = self
                .runtime_existential_evidence
                .get(carrier_evidence)
                .ok_or_else(|| RuntimeError::Internal(format!("stale or missing existential evidence {:?}", carrier_evidence)))?;

            let view = evidence
                .views
                .get(spec.view_hint as usize)
                .filter(|v| v.trait_ref == spec.trait_ref)
                .or_else(|| evidence.view_for(&spec.trait_ref))
                .ok_or_else(|| RuntimeError::Internal(format!("existential evidence has no view for trait {:?}", spec.trait_ref)))?;

            view.slot(spec.slot)
                .ok_or_else(|| RuntimeError::Internal(format!("no active conformance target for existential requirement {:?}", spec.requirement)))?
        };

        let source_range = callable.chunk.span_at(ip);
        let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
        let binding = if spec.requirement.side == telos_semantic::identity::DispatchSide::Class {
            slot_entry.world_binding()
        } else {
            self.dynamic_witness_override_in_world(&slot_entry, underlying, &dispatch_world)
        };

        let receiver = if spec.requirement.side == telos_semantic::identity::DispatchSide::Class {
            if let Some(holder) = self.heap.method(binding.head()).holder {
                self.stack[receiver_idx] = Value::obj(holder);
                Value::obj(holder)
            } else {
                underlying
            }
        } else {
            underlying
        };

        let call_selector = call_selector_override.or(spec.call_selector.as_ref()).unwrap_or(&spec.requirement.selector);
        let selector = self.interner.intern(&call_selector.encode());
        let layout = self.invocation_layout_for_selector(selector, arity as usize)?;
        layout.validate_for_signature(&self.heap.method(binding.head()).signature)?;
        let send_site = callable.chunk.dispatch_send_site_at(ip);
        // Existential evidence already materializes the selected witness's
        // invocation environments. An empty witness environment is intentional;
        // inheriting the enclosing frame would leak caller-relative Self into
        // an activation whose receiver is the existential's underlying value.
        let (type_environment, method_conf_env) = if let Some(recipe) = method_recipe {
            self.compose_trait_requirement_environments_in_world(&slot_entry, binding.head(), recipe, caller_environment, &dispatch_world)?
        } else {
            (slot_entry.type_environment, slot_entry.conformance_environment)
        };

        let frame_count_before = self.frames.len();
        self.call_world_binding_with_selector_as_and_environments_at_site(
            &receiver,
            &binding,
            arity as usize,
            selector,
            Some(layout),
            source_range,
            self.current_caller_authority(),
            type_environment,
            method_conf_env,
            send_site,
            None,
        )?;

        if spec.erases_self_result {
            if self.frames.len() > frame_count_before {
                if let Some(frame) = self.frames.last_mut() {
                    frame.erases_self_result_with_evidence = Some(carrier_evidence);
                }
            } else {
                if let Some(last) = self.stack.last_mut() {
                    if !last.is_existential() {
                        let carrier_ref = self
                            .heap
                            .alloc(crate::heap::Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
                                underlying: *last,
                                evidence: carrier_evidence,
                            })));
                        *last = Value::existential(carrier_ref);
                    }
                }
            }
        }

        Ok(())
    }

    /// Executes a compiler-emitted call to an internal runtime helper.
    ///
    /// The capability covers method authorization only. It is removed before
    /// any callee frame executes, so generated helpers cannot confer ambient
    /// internal authority to ordinary user code.
    fn invoke_compiler_internal_at(&mut self, callable: &Callable, cache_ip: usize, arity: u8, selector_idx: u16) -> VmDriveResult<()> {
        if arity == 1
            && let Some(sym) = callable.chunk.constants.get(selector_idx as usize).and_then(|v| v.symbol_value())
            && self.resolve_symbol(sym) == "understands(_)"
        {
            let rhs = self.pop()?;
            let receiver = self.pop()?;
            let result = crate::primitive::object::object_understands(self, &receiver, &[rhs])?;
            self.stack.push(result);
            return Ok(());
        }
        self.compiler_internal_dispatch_depth += 1;
        let result = self.invoke_at(callable, cache_ip, arity, selector_idx, None);
        self.compiler_internal_dispatch_depth -= 1;
        result
    }

    /// Drives a native re-entry (`base_frames != 0`) to completion.
    ///
    /// A raise that escapes [`Self::run_until_inner`] is first offered to the
    /// control records whose protected owner frame belongs to this drive
    /// (`callback_floor > base_frames`). Those `try`/`ensure` regions resume
    /// here, while their frames and stack window are still intact and the
    /// native caller is still waiting for this drive's value. Only a raise no
    /// owned record consumes propagates out to the native caller.
    fn run_until_nested(&mut self, base_frames: usize) -> VmDriveResult<Value> {
        loop {
            let error = match self.run_until_inner(base_frames) {
                Err(crate::error::VmDriveError::Guest(error)) => error,
                other => return other,
            };
            self.pending_candidate_probe = None;
            if self.fatal_fault().is_some() {
                return Err(self.fatal_authority(error));
            }
            if self.exit_status().is_some() {
                return Ok(self.unit_value());
            }
            if !error.is_catchable_guest_failure() {
                return Err(error.into());
            }
            if !self.control_stack.top().is_some_and(|control| control.callback_floor > base_frames) {
                return Err(crate::error::VmDriveError::Guest(error));
            }
            match self.step_control_transfer_above(Transfer::Raise(error), Some(base_frames))? {
                ControlStepOutcome::Continued => {}
                ControlStepOutcome::Completed(value) => {
                    if self.frames.len() <= base_frames {
                        return Ok(value);
                    }
                }
                ControlStepOutcome::Propagate(Transfer::Raise(error)) => return Err(error.into()),
                ControlStepOutcome::Propagate(Transfer::Returned(value)) => {
                    if self.frames.len() <= base_frames {
                        return Ok(value);
                    }
                    self.stack.push(value);
                }
                ControlStepOutcome::Propagate(Transfer::NonLocalReturn { target, value }) => {
                    self.execute_non_local_return(target, value)?;
                }
                ControlStepOutcome::Propagate(Transfer::OperatorDecline { .. }) => {
                    return Err(RuntimeError::Internal("operator decline escaped its probe".into()).into());
                }
            }
        }
    }

    /// The inner dispatch loop, unaware of fibers: drains bytecode until
    /// [`Self::frames`] shrinks to `base_frames`, or a [`RuntimeError`]
    /// propagates out. [`Self::run_until`] wraps this with the fiber-floor
    /// capture (ADR-0030 §6); this function's own behavior is otherwise
    /// exactly the pre-U-FIBER `run_until`.
    ///
    /// # Errors
    ///
    /// Returns any [`RuntimeError`] raised during execution (undefined variable,
    /// method-not-found, unsupported operator, and so on).
    fn run_until_inner(&mut self, base_frames: usize) -> VmDriveResult<Value> {
        // The hoisted callable of the frame we are executing (F14 S1a, U-HOTPATH
        // Change 1, resolution (a)). Refreshed by a one-compare guard below rather
        // than re-derived from `self.heap` every instruction.
        //
        // Holding the `Rc` — not a `&Chunk` — is what makes this work: a borrow out
        // of `self.heap` cannot live across the `&mut self` calls the arms make,
        // whereas an `Rc` in a local keeps the `Callable` alive independently of the
        // heap, so the arms keep full `&mut self`. Cut 004 made the `Callable`
        // shared precisely so this hoist would need no `unsafe`; this is that
        // payoff. Soundness rests on 004's invariant that a `Callable` is never
        // mutated after construction.
        let mut hoisted: Option<(ObjRef, Rc<Callable>)> = None;
        loop {
            if self.exit_status().is_some() {
                return Ok(self.unit_value());
            }
            if self.frames.len() <= base_frames {
                self.prune_bilateral_dispatch_world_owner();
                // A drained frame stack with nothing left to yield means the
                // top-level program (or a block activation) fell off its end:
                // surface that absence as `None`, never the private sentinel.
                let result = self.stack.pop().unwrap_or(Value::nil());
                return Ok(self.surface_absence(result));
            }

            // Physical interpreter-loop iterations. Runtime-only RIF plans can retire
            // multiple logical bytecodes in one iteration; this counter therefore
            // provides structural evidence for opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion dispatch removal.
            crate::vm_counter!(self, frame.dispatch_iterations);

            // Safepoint (memory-management.md §4): the *only* place collection runs. Here
            // `stack`/`frames` are coherent — no opcode is mid-flight with a value popped
            // into a Rust local. Servicing before reading `frame` is deliberate: a
            // non-moving collector cannot invalidate the `CallFrame` we are about to copy,
            // but keeping the whole read-decode-execute sequence GC-free is what makes that
            // independent of the collector's future shape.
            self.check_execution_control()?;
            self.service_gc_safepoint();

            let frame = *self.frames.last().unwrap();
            let closure_id = frame.closure;
            let ip = frame.ip;
            let stack_offset = frame.stack_offset;

            // One compare replaces a SlotMap lookup (bounds + generation + enum
            // match) plus an `Rc` deref, per instruction (F14 S1a). The `Rc::clone`
            // is per *frame change*, not per opcode — a refcount bump on call and
            // return only, which is why this does not re-pay cut 004's per-instruction
            // `Rc` hop.
            //
            // Guarding on `closure_id` alone is sound **because only the callable is
            // hoisted, never `ip`**. A chunk is a property of the closure, so any
            // path that reaches this point with the same `closure_id` — including a
            // fiber switch, which swaps `self.frames` wholesale — is entitled to the
            // same chunk. `ip` and `stack_offset` are still read from the live frame
            // every iteration, so a switch into the *same* closure at a *different*
            // `ip` reloads the correct `ip` and executes correctly.
            //
            // **Do not extend this guard to cover a hoisted `ip`.** That is the
            // stale-across-fiber-switch bug U-HOTPATH §4 names as the one this unit
            // could ship: two fibers in the same closure at different `ip`s compare
            // equal here. Hoisting `ip` needs a frame-identity guard, not this one.
            let callable = match &hoisted {
                Some((id, callable)) if *id == closure_id => callable,
                _ => {
                    let callable = Rc::clone(&self.heap.closure(closure_id).callable);
                    &hoisted.insert((closure_id, callable)).1
                }
            };

            // opt.bytecode.runtime-input-quickening runtime-only input quickening. The portable bytecode and
            // its source/provenance rows stay unchanged; when the shared RTO-008
            // policy denies batching this falls through to ordinary dispatch.
            if !callable.chunk.intrinsic_transform_for_ip.is_empty()
                && let Some(plan) = callable.chunk.intrinsic_transform_plan_at(ip)
                && let Some(next_ip) = self.execute_intrinsic_transform(&callable.chunk, plan, stack_offset)?
            {
                crate::vm_counter!(self, frame.transforms_applied);
                crate::vm_counter!(self, frame.producers_bypassed, plan.intrinsic_ip - plan.head_ip);
                self.frames.last_mut().unwrap().ip = next_ip;
                continue;
            }

            // Only `code[ip]` is read here. The parallel `spans[ip]` is needed by
            // exactly two arms (`Invoke`, `SuperSend`, which pass it to
            // `call_method`/`forward_does_not_understand` for the error path) and
            // is re-read there, inside a borrow those arms already take — so the
            // send path pays nothing for it and every other opcode stops paying a
            // bounds-checked load it discards (perf-log S2).
            let opcode = callable.chunk.code[ip];

            // Per-opcode instrumentation is compiled out unless `vm-trace` is on. A runtime
            // filter is not enough: even with every subscriber at `LevelFilter::OFF`, leaving
            // these callsites in the loop costs a measured 18.2% of arith wall-clock, split
            // evenly between the span and the `debug!`s (perf-log 003). The cost is the code
            // the compiler must still emit per opcode, which no subscriber setting can remove.
            #[cfg(feature = "vm-trace")]
            let _opcode_span = {
                let entered = span!(Level::DEBUG, "vm_opcode", opcode = ?opcode).entered();
                debug!("Stack before: {:?}", self.stack);
                entered
            };

            // Counts only — never read a timing from a build with this on; the
            // increment is exactly the per-opcode cost `vm-trace` was gated for.
            // Counts are deterministic, so the protocol is two runs: counts here,
            // wall-clock from a default build (`benchmarks/vm/opcode-cost.py`).
            // `closure_id` and `ip` are what let the counter tell a *fusible* pair
            // (static successor in the same chunk) from a mere execution-order
            // neighbour across a call or back-edge — H13. `ip` is pre-increment.
            #[cfg(feature = "opcode-histogram")]
            crate::opcode_stats::record(&opcode, closure_id, ip);

            self.frames.last_mut().unwrap().ip += 1;

            match opcode {
                Bytecode::Constant(idx) => {
                    let constant = callable.chunk.constants[idx as usize];
                    #[cfg(feature = "vm-trace")]
                    debug!("Pushing constant: {:?}", constant);
                    self.stack.push(constant);
                }
                Bytecode::GetEllipsis => self.stack.push(self.require_semantic_roots()?.ellipsis),
                Bytecode::Closure(idx) => {
                    // The constant is the *template* closure the compiler emitted
                    // (empty upvalue list). Materialize a fresh instance whose
                    // upvalue cells are captured from the current activation per
                    // the callable's descriptors, then wrap it in a BlockObject
                    // stamped with the home frame token (ADR-0013, functions.md §2).
                    let template = callable.chunk.constants[idx as usize];
                    let Some(template_id) = template.as_obj() else {
                        return Err(RuntimeError::Internal("Closure constant is not a closure".to_string()).into());
                    };
                    let descriptors = self.heap.closure(template_id).callable.upvalues.clone();
                    let callable = Rc::clone(&self.heap.closure(template_id).callable);
                    let module = self.heap.closure(template_id).module;
                    // Block templates are compiled before their enclosing
                    // method is installed, so inherit the active closure's
                    // already-bound source class when the template itself
                    // has none.
                    let lexical_class = self.heap.closure(template_id).lexical_class.or(self.heap.closure(closure_id).lexical_class);
                    let super_anchor = self.heap.closure(template_id).super_anchor.or(self.heap.closure(closure_id).super_anchor);
                    let foreign_receiver_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
                    let needs_intrinsic_context = self.heap.closure(template_id).needs_intrinsic_context;
                    // A nested block inherits the member context unchanged, so
                    // its `home` stays the member invocation, not the block's
                    // own activation. The member itself mints the context from
                    // its live frame.
                    let intrinsic_context = needs_intrinsic_context.then(|| self.intrinsic_member_context(closure_id, stack_offset));

                    let mut upvalues = Vec::with_capacity(descriptors.len());
                    for desc in &descriptors {
                        let cell = if desc.is_local {
                            self.capture_upvalue(stack_offset + desc.index)
                        } else {
                            self.heap.closure(closure_id).upvalues[desc.index]
                        };
                        upvalues.push(cell);
                    }

                    let mut conformance_env = self
                        .frames
                        .last()
                        .map(|frame| frame.conformance_environment)
                        .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                    let bilateral_capture = if matches!(
                        self.heap.closure(closure_id).bilateral_capture,
                        Some(super::retained_bilateral::BilateralCapture::Factory(_))
                    ) {
                        let world = self.capture_dispatch_world();
                        conformance_env = self.refresh_family_witness_environment_in_world(conformance_env, &world)?;
                        Some(super::retained_bilateral::BilateralCapture::Bound(world))
                    } else {
                        None
                    };
                    let new_closure = self.heap.alloc(Object::Closure(Box::new(ClosureObject {
                        callable,
                        module,
                        upvalues,
                        lexical_class,
                        super_anchor,
                        foreign_receiver_guard,
                        needs_intrinsic_context,
                        intrinsic_context,
                        bilateral_capture,
                    })));
                    let token = self
                        .frames
                        .last()
                        .and_then(|frame| frame.home_frame_token)
                        .or_else(|| self.current_frame_token())
                        .expect("closure created inside a frame");
                    let type_env = self
                        .frames
                        .last()
                        .map(|f| f.type_environment)
                        .unwrap_or(crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY);
                    let block = self
                        .heap
                        .alloc(Object::Block(BlockObject::with_environments(new_closure, token, type_env, conformance_env)));
                    self.stack.push(Value::obj(block));
                }
                // `Bytecode::Nil` pushes immediate `None` (the surface
                // absence value), never the raw private sentinel. It is emitted
                // both to seed uninitialized slots (e.g. a `var x` with no
                // initializer) and as the result of sacred-inlined one-armed
                // control flow (`ifTrue`, `ifFalse`, `whileTrue`), whose value
                // can flow straight into an arg or `print` without crossing a
                // read boundary — so it must already be `None` here (Invariant 4,
                // [ADR-0007]). The raw `Value::Nil` sentinel is never pushed by
                // any opcode; it only backs unread allocator storage and is
                // surfaced to immediate `None` at reads (see the `Get*` handlers and
                // `surface_absence`). See [`Bytecode::Nil`]'s rustdoc.
                Bytecode::Nil => self.stack.push(self.none_value()),
                Bytecode::UninitializedBinding => self.stack.push(Value::uninitialized_binding()),
                Bytecode::True => self.stack.push(TRUE),
                Bytecode::False => self.stack.push(FALSE),
                Bytecode::Pop => {
                    self.stack.pop();
                }
                Bytecode::DefineGlobal(idx) => {
                    let name_val = callable.chunk.constants[idx as usize];
                    if let Some(name_sym) = name_val.symbol_value() {
                        let module_id = self.heap.closure(closure_id).module;
                        let value = *self.stack.last().unwrap();
                        self.heap.module_mut(module_id).define(name_sym, value).unwrap();
                        self.stack.pop();
                    }
                }
                Bytecode::GetGlobal(idx) => {
                    let name_val = callable.chunk.constants[idx as usize];
                    if let Some(name_sym) = name_val.symbol_value() {
                        let module_id = self.heap.closure(closure_id).module;
                        let version = self.heap.module(module_id).globals_version;

                        // Fast path: this site already resolved the name, and the
                        // accessing module has declared nothing since (so nothing
                        // can have shadowed it). One integer compare replaces the
                        // SipHash probe — and the second, core-module probe that a
                        // kernel name would otherwise pay on every access.
                        let cached = callable.chunk.global_cache(ip).expect("global cache site").get();
                        if let Some(hit) = cached
                            && hit.version == version
                            && let Some(value) = self.heap.module(hit.module).get_by_slot(hit.slot)
                        {
                            if value.is_uninitialized_binding() {
                                let name = self.resolve_symbol(name_sym).to_string();
                                return Err(RuntimeError::UninitializedBinding { name }.into());
                            }
                            let value = self.surface_absence(value);
                            self.stack.push(value);
                            continue;
                        }

                        let (resolved_module, slot) = match self.heap.module(module_id).slot_of(name_sym) {
                            Some(slot) => (module_id, slot),
                            None => {
                                let name = self.resolve_symbol(name_sym).to_string();
                                if std::env::var_os("TELOS_DEBUG_DNU").is_some() {
                                    eprintln!("[UNDEF] {name} module={} span={:?}", self.heap.module(module_id).id, callable.chunk.span_at(ip));
                                }
                                return Err(RuntimeError::UndefinedVariable { name }.into());
                            }
                        };

                        callable.chunk.global_cache(ip).expect("global cache site").set(Some(crate::chunk::GlobalCache {
                            module: resolved_module,
                            slot,
                            version,
                        }));

                        let value = self.heap.module(resolved_module).get_by_slot(slot).expect("resolved slot");
                        if value.is_uninitialized_binding() {
                            let name = self.resolve_symbol(name_sym).to_string();
                            return Err(RuntimeError::UninitializedBinding { name }.into());
                        }
                        // A declared-but-unassigned global holds the private
                        // sentinel (module slots initialize to `Value::Nil`);
                        // surface it as `None` on read.
                        let value = self.surface_absence(value);
                        self.stack.push(value);
                    }
                }
                Bytecode::GetGlobalChecked(idx) => {
                    let name_val = callable.chunk.constants[idx as usize];
                    if let Some(name_sym) = name_val.symbol_value() {
                        let module_id = self.heap.closure(closure_id).module;
                        let version = self.heap.module(module_id).globals_version;

                        let cached = callable.chunk.global_cache(ip).expect("global cache site").get();
                        if let Some(hit) = cached
                            && hit.version == version
                            && let Some(value) = self.heap.module(hit.module).get_by_slot(hit.slot)
                        {
                            if value.is_uninitialized_binding() {
                                let name = self.resolve_symbol(name_sym).to_string();
                                return Err(RuntimeError::UninitializedBinding { name }.into());
                            }
                            let value = self.surface_absence(value);
                            self.stack.push(value);
                            continue;
                        }

                        let (resolved_module, slot) = match self.heap.module(module_id).slot_of(name_sym) {
                            Some(slot) => (module_id, slot),
                            None => {
                                let name = self.resolve_symbol(name_sym).to_string();
                                if std::env::var_os("TELOS_DEBUG_DNU").is_some() {
                                    eprintln!("[UNDEF] {name} module={} span={:?}", self.heap.module(module_id).id, callable.chunk.span_at(ip));
                                }
                                return Err(RuntimeError::UndefinedVariable { name }.into());
                            }
                        };

                        callable.chunk.global_cache(ip).expect("global cache site").set(Some(crate::chunk::GlobalCache {
                            module: resolved_module,
                            slot,
                            version,
                        }));

                        let value = self.heap.module(resolved_module).get_by_slot(slot).expect("resolved slot");
                        if value.is_uninitialized_binding() {
                            let name = self.resolve_symbol(name_sym).to_string();
                            return Err(RuntimeError::UninitializedBinding { name }.into());
                        }
                        let value = self.surface_absence(value);
                        self.stack.push(value);
                    }
                }
                Bytecode::SetGlobal(idx) => {
                    let name_val = callable.chunk.constants[idx as usize];
                    if let Some(name_sym) = name_val.symbol_value() {
                        let module_id = self.heap.closure(closure_id).module;
                        let version = self.heap.module(module_id).globals_version;

                        // Unlike `GetGlobal`, assignment has **no** core-module
                        // fallback: writing a kernel name the module never declared
                        // is an error, not a write into core. So a hit here always
                        // names this module's own slot.
                        let cached = callable.chunk.global_cache(ip).expect("SetGlobal site").get();
                        let slot = match cached {
                            Some(hit) if hit.version == version => Some(hit.slot),
                            _ => {
                                let resolved = self.heap.module(module_id).slot_of(name_sym);
                                if let Some(slot) = resolved {
                                    callable.chunk.global_cache(ip).expect("SetGlobal site").set(Some(crate::chunk::GlobalCache {
                                        module: module_id,
                                        slot,
                                        version,
                                    }));
                                }
                                resolved
                            }
                        };

                        if let Some(slot) = slot {
                            let value = *self.stack.last().unwrap();
                            self.heap.module_mut(module_id).set_global(slot, value).unwrap();
                        } else {
                            let name = self.resolve_symbol(name_sym).to_string();
                            return Err(RuntimeError::UndefinedVariable { name }.into());
                        }
                    }
                }
                Bytecode::GetLocal(slot) => {
                    let local_idx = stack_offset + slot as usize;
                    if local_idx < self.stack.len() {
                        self.stack.push(self.stack[local_idx]);
                    } else {
                        return Err(RuntimeError::Internal(format!("Local variable slot {slot} out of bounds")).into());
                    }
                }
                Bytecode::GetLocalChecked(slot, name_idx) => {
                    let local_idx = stack_offset + slot as usize;
                    if local_idx < self.stack.len() {
                        let value = self.stack[local_idx];
                        if value.is_uninitialized_binding() {
                            let name_val = callable.chunk.constants[name_idx as usize];
                            let name = name_val
                                .symbol_value()
                                .map(|s| self.resolve_symbol(s).to_string())
                                .unwrap_or_else(|| "variable".to_string());
                            return Err(RuntimeError::UninitializedBinding { name }.into());
                        }
                        self.stack.push(value);
                    } else {
                        return Err(RuntimeError::Internal(format!("Local variable slot {slot} out of bounds")).into());
                    }
                }
                Bytecode::SetLocal(slot) => {
                    let local_idx = stack_offset + slot as usize;
                    if local_idx < self.stack.len() {
                        let value = *self.stack.last().unwrap();
                        self.stack[local_idx] = value;
                    } else {
                        return Err(RuntimeError::Internal(format!("Local variable slot {slot} out of bounds")).into());
                    }
                }
                Bytecode::ReserveScratchLocal(slot) => {
                    crate::vm_counter!(self, runtime_intrinsic.scratch_reserve_ops);
                    // Bilateral lowering reserves its operand scratch slots
                    // before evaluating either operand. Clearing a matching
                    // stale lease here guarantees loop re-evaluation starts
                    // from the world current after the new operands finish.
                    self.finish_bilateral_dispatch_world(callable.chunk.span_at(ip));
                    let local_idx = stack_offset + slot as usize;
                    if local_idx > self.stack.len() {
                        return Err(RuntimeError::Internal(format!(
                            "scratch local slot {slot} insertion index {local_idx} exceeds stack length {}",
                            self.stack.len()
                        ))
                        .into());
                    }
                    let higher_keys: Vec<usize> = self.open_upvalues.range(local_idx..).map(|(&idx, _)| idx).collect();
                    for old_idx in higher_keys.into_iter().rev() {
                        let cell = self.open_upvalues.remove(&old_idx).unwrap();
                        if let Upvalue::Open { slot: s, .. } = self.heap.upvalue_mut(cell) {
                            *s += 1;
                        }
                        self.open_upvalues.insert(old_idx + 1, cell);
                    }
                    self.stack.insert(local_idx, Value::nil());
                }
                Bytecode::ReleaseScratchLocal(slot) => {
                    crate::vm_counter!(self, runtime_intrinsic.scratch_release_ops);
                    let local_idx = stack_offset + slot as usize;
                    if local_idx >= self.stack.len() {
                        return Err(RuntimeError::Internal(format!(
                            "scratch local slot {slot} removal index {local_idx} exceeds stack length {}",
                            self.stack.len()
                        ))
                        .into());
                    }
                    if let Some(cell) = self.open_upvalues.remove(&local_idx) {
                        let value = self.stack[local_idx];
                        *self.heap.upvalue_mut(cell) = Upvalue::Closed(value);
                    }
                    self.stack.remove(local_idx);
                    let higher_keys: Vec<usize> = self.open_upvalues.range((local_idx + 1)..).map(|(&idx, _)| idx).collect();
                    for old_idx in higher_keys {
                        let cell = self.open_upvalues.remove(&old_idx).unwrap();
                        if let Upvalue::Open { slot: s, .. } = self.heap.upvalue_mut(cell) {
                            *s -= 1;
                        }
                        self.open_upvalues.insert(old_idx - 1, cell);
                    }
                    self.finish_bilateral_dispatch_world(callable.chunk.span_at(ip));
                }
                Bytecode::Class(idx) => {
                    let name_val = callable.chunk.constants[idx as usize];
                    if let Some(name_sym) = name_val.symbol_value() {
                        let name = self.resolve_symbol(name_sym).to_string();
                        let superclass = self.stack.pop().unwrap();
                        if let Some(sc_id) = superclass.as_obj() {
                            if self.heap.as_class(sc_id).is_some() {
                                let closure_module = self.heap.closure(closure_id).module;
                                self.validate_declared_superclass(closure_module, sc_id)?;
                                let new_class = self
                                    .consume_artifact_preallocated_class(closure_module, name_sym, Some(sc_id))?
                                    .unwrap_or_else(|| self.create_class(closure_module, &name, Some(sc_id)));
                                let key = crate::vm::ClassKey {
                                    module: closure_module,
                                    name: name_sym,
                                };
                                if self.field_layouts.get(&key).is_some_and(|layout| layout.is_abstract) {
                                    self.heap.class_mut(new_class).is_abstract = true;
                                }
                                self.mark_interception_capability_class(closure_module, &name, new_class);
                                self.mark_attribute_capability_class(closure_module, &name, new_class);
                                self.install_class_storage_representations(closure_module, &name, new_class, Some(sc_id))?;
                                self.stack.push(Value::obj(new_class));
                            } else {
                                return Err(RuntimeError::InvalidSuperClass(format!("{superclass}")).into());
                            }
                        } else {
                            return Err(RuntimeError::InvalidSuperClass(format!("{superclass}")).into());
                        }
                    }
                }
                Bytecode::GetLinked(index) => {
                    let module = self.heap.closure(closure_id).module;
                    let linked = self
                        .heap
                        .module(module)
                        .linked_reads
                        .get(index as usize)
                        .copied()
                        .ok_or_else(|| RuntimeError::Internal(format!("linked read index {index} is not materialized")))?;
                    let value = match linked {
                        crate::modules::RuntimeLinkedRead::Module(module) => Value::obj(module),
                        crate::modules::RuntimeLinkedRead::Binding(binding) => self
                            .heap
                            .module(binding.module)
                            .get_by_slot(binding.slot as usize)
                            .ok_or_else(|| RuntimeError::Internal(format!("linked binding slot {} is not materialized", binding.slot)))
                            .map(|value| self.surface_absence(value))?,
                        crate::modules::RuntimeLinkedRead::StaticConstant(reference) => self.resolve_static_constant(reference)?,
                    };
                    self.stack.push(value);
                }
                Bytecode::LoadStaticConstant(index) => {
                    let constant = callable.chunk.constants[index as usize];
                    let name = constant.as_symbol().map_err(RuntimeError::Internal)?;
                    let module = self.heap.closure(closure_id).module;
                    let value = self.resolve_static_constant(crate::modules::RuntimeStaticConstantRef { module, name })?;
                    self.stack.push(value);
                }
                Bytecode::MakeFamily { spec, kind } => {
                    let spec_value = callable.chunk.constants[spec as usize];
                    let family_spec = match kind {
                        crate::bytecode::FamilySpecKind::Exact => {
                            let Some(symbol) = spec_value.symbol_value() else {
                                return Err(RuntimeError::Internal("exact MakeFamily constant is not a Symbol".into()).into());
                            };
                            crate::heap::FamilySpec::Exact(symbol)
                        }
                        crate::bytecode::FamilySpecKind::Pattern => {
                            let Some(pattern) = spec_value.as_obj() else {
                                return Err(RuntimeError::Internal("pattern MakeFamily constant is not an object".into()).into());
                            };
                            if !matches!(self.heap.get(pattern), Object::SelectorPattern(_)) {
                                return Err(RuntimeError::Internal("pattern MakeFamily constant is not a selector pattern".into()).into());
                            }
                            crate::heap::FamilySpec::Pattern(pattern)
                        }
                    };
                    let recv = *self
                        .stack
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("stack underflow in MakeFamily".into()))?;
                    let dispatch_world = self.capture_dispatch_world();
                    let exact_authority = self.acquire_exact_family_authority(recv, family_spec, &[], &dispatch_world)?;
                    self.stack.pop();
                    let family = Object::Family(Box::new(crate::heap::FamilyObject {
                        restricted_scope: None,
                        receiver: recv,
                        spec: family_spec,
                        exact_authority,
                        pattern_authority: None,
                        conditional: Arc::from([]),
                        trait_dispatch: None,
                    }));
                    let family_id = self.heap.alloc(family);
                    self.stack.push(Value::obj(family_id));
                }
                Bytecode::MakeConditionalFamily { spec, kind, .. } | Bytecode::MakeAcquiredFamily { spec, kind, .. } => {
                    let (conditional, inventory) = match opcode {
                        Bytecode::MakeConditionalFamily { conditional, .. } => (Some(conditional), None),
                        Bytecode::MakeAcquiredFamily { inventory, .. } => {
                            let descriptor = &callable.chunk.executable_semantics.acquired_family_descriptors[inventory as usize];
                            (descriptor.conditional, Some(descriptor.clone()))
                        }
                        _ => unreachable!(),
                    };
                    let spec_value = callable.chunk.constants[spec as usize];
                    let family_spec = match kind {
                        crate::bytecode::FamilySpecKind::Exact => {
                            let Some(symbol) = spec_value.symbol_value() else {
                                return Err(RuntimeError::Internal("exact MakeConditionalFamily constant is not a Symbol".into()).into());
                            };
                            crate::heap::FamilySpec::Exact(symbol)
                        }
                        crate::bytecode::FamilySpecKind::Pattern => {
                            let Some(pattern) = spec_value.as_obj() else {
                                return Err(RuntimeError::Internal("pattern MakeConditionalFamily constant is not an object".into()).into());
                            };
                            if !matches!(self.heap.get(pattern), Object::SelectorPattern(_)) {
                                return Err(RuntimeError::Internal("pattern MakeConditionalFamily constant is not a selector pattern".into()).into());
                            }
                            crate::heap::FamilySpec::Pattern(pattern)
                        }
                    };
                    let recv = *self
                        .stack
                        .last()
                        .ok_or(RuntimeError::Internal("stack underflow in MakeConditionalFamily".into()))?;
                    let dispatch_world = self.capture_dispatch_world();
                    let entries = conditional
                        .into_iter()
                        .flat_map(|index| callable.chunk.executable_semantics.conditional_family_descriptor(index).entries.iter())
                        .map(|entry| {
                            let declaring_class = self.resolve_declaration_class(&entry.declaring_owner)?;
                            let declaring_class = if entry.side == telos_semantic::identity::DispatchSide::Class {
                                self.heap.class(declaring_class).class
                            } else {
                                declaring_class
                            };
                            let fallback_method = callable.chunk.constants[entry.fallback_method as usize]
                                .as_obj()
                                .ok_or_else(|| RuntimeError::Internal("conditional family fallback is not an object".into()))?;
                            let (type_environment, conformance_environment) = if let Some(recipe) = &entry.call_environment_recipe {
                                self.validate_specialized_call(recipe, fallback_method)?;
                                (
                                    self.materialize_call_environment(recipe)?,
                                    self.materialize_conformance_environment_in_world(recipe, &dispatch_world)?,
                                )
                            } else {
                                return Err(RuntimeError::Internal("conditional family entry is missing its selected call environment recipe".into()).into());
                            };
                            Ok(crate::heap::ConditionalFamilyDispatchEntry {
                                operation: entry.operation.clone(),
                                selector: entry.selector,
                                declaring_class,
                                fallback_method,
                                type_environment,
                                conformance_environment,
                            })
                        })
                        .collect::<PhResult<Vec<_>>>()?;
                    let pattern_authority = inventory
                        .map(|descriptor| {
                            let caller_type_environment = self
                                .frames
                                .last()
                                .map(|f| f.type_environment)
                                .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
                            let caller_conformance_environment = self
                                .frames
                                .last()
                                .map(|f| f.conformance_environment)
                                .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                            let mut trait_dispatch = Vec::with_capacity(
                                descriptor.trait_invocations.len() + descriptor.assumed_invocations.len() + descriptor.existential_invocations.len(),
                            );
                            for (member, invocation) in descriptor.trait_invocations.iter() {
                                trait_dispatch.push((
                                    *member,
                                    crate::heap::TraitFamilyDispatch::Selected(crate::heap::TraitFamilyDispatchEntry {
                                        invocation: Arc::new(callable.chunk.executable_semantics.trait_invocation(*invocation).clone()),
                                        caller_type_environment,
                                        caller_conformance_environment,
                                    }),
                                ));
                            }
                            for (member, invocation) in descriptor.assumed_invocations.iter() {
                                let spec = callable.chunk.executable_semantics.trait_requirement_invocation(*invocation).clone();
                                trait_dispatch.push((
                                    *member,
                                    crate::heap::TraitFamilyDispatch::Assumed {
                                        requirement: spec.requirement,
                                        slot: spec.requirement_slot,
                                        caller_type_environment,
                                        caller_conformance_environment,
                                    },
                                ));
                            }
                            for (member, invocation) in descriptor.existential_invocations.iter() {
                                let spec = callable.chunk.executable_semantics.existential_requirement_invocation(*invocation).clone();
                                trait_dispatch.push((*member, crate::heap::TraitFamilyDispatch::Existential(Arc::new(spec))));
                            }
                            self.acquire_pattern_family_authority(
                                recv,
                                family_spec,
                                descriptor.members,
                                &entries,
                                trait_dispatch.into_boxed_slice(),
                                &dispatch_world,
                            )
                        })
                        .transpose()?;
                    let exact_authority = self.acquire_exact_family_authority(recv, family_spec, &entries, &dispatch_world)?;
                    self.stack.pop();
                    let family = Object::Family(Box::new(crate::heap::FamilyObject {
                        restricted_scope: None,
                        receiver: recv,
                        spec: family_spec,
                        exact_authority,
                        pattern_authority,
                        conditional: Arc::from(entries.into_boxed_slice()),
                        trait_dispatch: None,
                    }));
                    let family_id = self.heap.alloc(family);
                    self.stack.push(Value::obj(family_id));
                }
                Bytecode::MakeUnboundFamily {
                    spec,
                    kind,
                    inventory,
                    callable: contextual_callable,
                } => {
                    let descriptor = callable
                        .chunk
                        .executable_semantics
                        .acquired_family_descriptors
                        .get(inventory as usize)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("MakeUnboundFamily inventory index is out of bounds".into()))?;
                    let spec_value = callable.chunk.constants[spec as usize];
                    let family_spec = match kind {
                        crate::bytecode::FamilySpecKind::Exact => {
                            let Some(symbol) = spec_value.symbol_value() else {
                                return Err(RuntimeError::Internal("exact MakeUnboundFamily constant is not a Symbol".into()).into());
                            };
                            crate::heap::FamilySpec::Exact(symbol)
                        }
                        crate::bytecode::FamilySpecKind::Pattern => {
                            let Some(pattern) = spec_value.as_obj() else {
                                return Err(RuntimeError::Internal("pattern MakeUnboundFamily constant is not an object".into()).into());
                            };
                            if !matches!(self.heap.get(pattern), Object::SelectorPattern(_)) {
                                return Err(RuntimeError::Internal("pattern MakeUnboundFamily constant is not a selector pattern".into()).into());
                            }
                            crate::heap::FamilySpec::Pattern(pattern)
                        }
                    };
                    let dispatch_world = self.capture_dispatch_world();
                    let entries = descriptor
                        .conditional
                        .into_iter()
                        .flat_map(|index| callable.chunk.executable_semantics.conditional_family_descriptor(index).entries.iter())
                        .map(|entry| {
                            let declaring_class = self.resolve_declaration_class(&entry.declaring_owner)?;
                            let declaring_class = if entry.side == telos_semantic::identity::DispatchSide::Class {
                                self.heap.class(declaring_class).class
                            } else {
                                declaring_class
                            };
                            let fallback_method = callable.chunk.constants[entry.fallback_method as usize]
                                .as_obj()
                                .ok_or_else(|| RuntimeError::Internal("unbound conditional family fallback is not an object".into()))?;
                            let (type_environment, conformance_environment) = if let Some(recipe) = &entry.call_environment_recipe {
                                self.validate_specialized_call(recipe, fallback_method)?;
                                (
                                    self.materialize_call_environment(recipe)?,
                                    self.materialize_conformance_environment_in_world(recipe, &dispatch_world)?,
                                )
                            } else {
                                return Err(
                                    RuntimeError::Internal("unbound conditional family entry is missing its selected call environment recipe".into()).into(),
                                );
                            };
                            Ok(crate::heap::ConditionalFamilyDispatchEntry {
                                operation: entry.operation.clone(),
                                selector: entry.selector,
                                declaring_class,
                                fallback_method,
                                type_environment,
                                conformance_environment,
                            })
                        })
                        .collect::<PhResult<Vec<_>>>()?;
                    let caller_type_environment = self
                        .frames
                        .last()
                        .map(|frame| frame.type_environment)
                        .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
                    let caller_conformance_environment = self
                        .frames
                        .last()
                        .map(|frame| frame.conformance_environment)
                        .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                    let mut trait_dispatch = Vec::with_capacity(
                        descriptor.trait_invocations.len() + descriptor.assumed_invocations.len() + descriptor.existential_invocations.len(),
                    );
                    for (member, invocation) in descriptor.trait_invocations.iter() {
                        trait_dispatch.push((
                            *member,
                            crate::heap::TraitFamilyDispatch::Selected(crate::heap::TraitFamilyDispatchEntry {
                                invocation: Arc::new(callable.chunk.executable_semantics.trait_invocation(*invocation).clone()),
                                caller_type_environment,
                                caller_conformance_environment,
                            }),
                        ));
                    }
                    for (member, invocation) in descriptor.assumed_invocations.iter() {
                        let requirement = callable.chunk.executable_semantics.trait_requirement_invocation(*invocation).clone();
                        trait_dispatch.push((
                            *member,
                            crate::heap::TraitFamilyDispatch::Assumed {
                                requirement: requirement.requirement,
                                slot: requirement.requirement_slot,
                                caller_type_environment,
                                caller_conformance_environment,
                            },
                        ));
                    }
                    for (member, invocation) in descriptor.existential_invocations.iter() {
                        let requirement = callable.chunk.executable_semantics.existential_requirement_invocation(*invocation).clone();
                        trait_dispatch.push((*member, crate::heap::TraitFamilyDispatch::Existential(Arc::new(requirement))));
                    }
                    let (access, origin) = self.current_caller_authority();
                    let (exact_authority, pattern_authority, exact_trait_dispatch) = match family_spec {
                        crate::heap::FamilySpec::Exact(selector) => {
                            if descriptor.members.len() != 1 || trait_dispatch.iter().any(|(member, _)| *member != 0) {
                                return Err(RuntimeError::Internal("exact UnboundFamily inventory is not singleton-canonical".into()).into());
                            }
                            let exact_trait_dispatch = trait_dispatch
                                .into_iter()
                                .find_map(|(member, dispatch)| (member == 0).then(|| Arc::new(dispatch)));
                            (Some(crate::heap::ExactFamilyAuthority { selector, access, origin }), None, exact_trait_dispatch)
                        }
                        crate::heap::FamilySpec::Pattern(pattern_id) => {
                            let pattern = match self.heap.get(pattern_id) {
                                Object::SelectorPattern(pattern) => pattern.pattern.clone(),
                                _ => return Err(RuntimeError::Internal("UnboundFamily pattern handle is not a selector pattern".into()).into()),
                            };
                            (
                                None,
                                Some(crate::heap::UnboundPatternFamilyAuthority {
                                    pattern,
                                    members: descriptor.members.clone(),
                                    trait_dispatch: trait_dispatch.into_boxed_slice(),
                                    access,
                                    origin,
                                }),
                                None,
                            )
                        }
                    };
                    let family = Object::UnboundFamily(Box::new(crate::heap::UnboundFamilyObject {
                        spec: family_spec,
                        callable: contextual_callable,
                        side: telos_semantic::identity::DispatchSide::Instance,
                        exact_authority,
                        pattern_authority,
                        conditional: Arc::from(entries.into_boxed_slice()),
                        trait_dispatch: exact_trait_dispatch,
                    }));
                    let family_id = self.heap.alloc(family);
                    self.stack.push(Value::obj(family_id));
                }
                Bytecode::FinalizeClass => {
                    if let Some(class_id) = self.stack.last().unwrap().as_obj() {
                        self.finalize_class_base_names(class_id);
                        let meta_id = self.heap.class(class_id).class;
                        self.finalize_class_base_names(meta_id);
                        self.install_class_storage_representations_for_class(class_id)?;
                        self.bind_metadata_for_class(class_id)?;
                    }
                }
                Bytecode::SuperSend(argc, selector_idx) => {
                    let selector_val = callable.chunk.constants[selector_idx as usize];
                    // Read here rather than in the loop head (S2) — this arm and
                    // `Invoke` are the only consumers.
                    let source_range = callable.chunk.span_at(ip);
                    let argc = argc as usize;
                    let selector_sym = selector_val.as_symbol().unwrap();

                    // The receiver stays the original `self` pushed by the
                    // compiler; only the lookup start moves above the closure's
                    // lexical anchor (method-lookup.md §1.14, U-INH §3.4).
                    let receiver_idx = self.stack.len() - 1 - argc;
                    let receiver = self.unwrap_existential(self.stack[receiver_idx]);
                    self.stack[receiver_idx] = receiver;

                    let anchor = self
                        .heap
                        .closure(closure_id)
                        .super_anchor
                        .ok_or_else(|| RuntimeError::Internal("super send missing closure anchor".into()))?;
                    let parent = self.heap.class(anchor).superclass;
                    // Receiver and arguments have already been evaluated. Capture
                    // one immutable world now and keep exact/rest/dNU lookup inside it.
                    let dispatch_world = self.capture_dispatch_world();
                    let caller_authority = self.current_caller_authority();
                    let send_site = callable.chunk.dispatch_send_site_at(ip);

                    let exact = parent.and_then(|class| dispatch_world.world().lookup_method(&self.heap, class, selector_sym));

                    if let Some(binding) = exact {
                        let method = match self.resolve_world_binding_method(&binding, argc, caller_authority)? {
                            super::send::WorldBindingResolution::Selected(method) => method,
                            super::send::WorldBindingResolution::Consumed => continue,
                        };
                        let foreign_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
                        let frames_before = self.frames.len();
                        let (type_environment, conformance_environment) = self.super_send_environments(callable, ip, method, &dispatch_world)?;
                        self.call_selected_method_at_site(
                            &receiver,
                            method,
                            argc,
                            selector_sym,
                            None,
                            source_range,
                            caller_authority,
                            type_environment,
                            conformance_environment,
                            send_site,
                            Some(super::send::SelectedSend {
                                binding: &binding,
                                world: Some(&dispatch_world),
                                specialized_call: None,
                            }),
                        )?;
                        if self.frames.len() > frames_before {
                            self.frames.last_mut().unwrap().foreign_receiver_guard = foreign_guard;
                        }
                    } else if callable.chunk.resolved_call_environment_at(ip).is_some() {
                        return Err(RuntimeError::Internal("specialized super send could not find the selected parent initializer".into()).into());
                    } else {
                        crate::vm_counter!(self, send.selector_decode);
                        crate::vm_counter!(self, send.rest_lookup);
                        let (name, slots, kind) = decode_selector(self.resolve_symbol(selector_sym));
                        let positional_count = slots.iter().filter(|slot| slot.is_none()).count();
                        let labels = slots
                            .iter()
                            .filter_map(|slot| slot.as_ref())
                            .map(|label| self.interner.intern(label))
                            .collect::<Vec<_>>();
                        let rest = if matches!(kind, SignatureKind::Method(_)) {
                            let base = self.interner.intern(&name);
                            parent
                                .and_then(|class| dispatch_world.world().lookup_rest_method(&self.heap, class, base))
                                .filter(|binding| {
                                    InvocationLayout::validate_signature_shape(&self.heap.method(binding.head()).signature, positional_count, &labels, false)
                                        .is_ok()
                                })
                        } else {
                            None
                        };
                        if let Some(binding) = rest {
                            let foreign_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
                            let frames_before = self.frames.len();
                            self.activate_rest_world_binding_as_at_site(
                                &receiver,
                                &binding,
                                receiver_idx,
                                positional_count,
                                &labels,
                                selector_sym,
                                source_range,
                                caller_authority,
                                send_site,
                            )?;
                            if self.frames.len() > frames_before {
                                self.frames.last_mut().unwrap().foreign_receiver_guard = foreign_guard;
                            }
                        } else {
                            self.forward_does_not_understand_with_site_in_world(
                                receiver_idx,
                                selector_sym,
                                source_range,
                                caller_authority,
                                send_site,
                                &dispatch_world,
                            )?;
                        }
                    }
                }
                Bytecode::Method(selector_idx, is_static) => {
                    let selector_val = callable.chunk.constants[selector_idx as usize];
                    let selector = selector_val.as_symbol().unwrap();
                    let method_val = self.stack.pop().unwrap();
                    let class_val = *self.stack.last().unwrap();
                    if let (Some(method_id), Some(class_id)) = (method_val.as_obj(), class_val.as_obj()) {
                        let target_class = if is_static { self.heap.class(class_id).class } else { class_id };
                        if matches!(self.heap.method(method_id).kind, crate::method::MethodKind::InheritedAlias) {
                            self.prepare_inherited_method_alias(target_class, selector, method_id)?;
                            self.install_method_binding(target_class, selector, method_id)?;
                        } else if is_static {
                            let meta = self.heap.class(class_id).class;
                            let closure = {
                                let method = self.heap.method_mut(method_id);
                                method.set_holder(meta);
                                method.access_owner = Some(class_id);
                                match method.kind {
                                    crate::method::MethodKind::Closure(closure) => Some(closure),
                                    crate::method::MethodKind::Primitive(_)
                                    | crate::method::MethodKind::ModuleProjection(_)
                                    | crate::method::MethodKind::RouteHead
                                    | crate::method::MethodKind::AttributeProvided
                                    | crate::method::MethodKind::ProxyStub
                                    | crate::method::MethodKind::InheritedAlias => None,
                                }
                            };
                            if let Some(closure) = closure {
                                self.heap.closure_mut(closure).lexical_class = Some(class_id);
                                self.heap.closure_mut(closure).super_anchor = Some(meta);
                            }
                            self.install_method_binding(target_class, selector, method_id)?;
                        } else {
                            let closure = {
                                let method = self.heap.method_mut(method_id);
                                method.set_holder(class_id);
                                method.access_owner = Some(class_id);
                                match method.kind {
                                    crate::method::MethodKind::Closure(closure) => Some(closure),
                                    crate::method::MethodKind::Primitive(_)
                                    | crate::method::MethodKind::ModuleProjection(_)
                                    | crate::method::MethodKind::RouteHead
                                    | crate::method::MethodKind::AttributeProvided
                                    | crate::method::MethodKind::ProxyStub
                                    | crate::method::MethodKind::InheritedAlias => None,
                                }
                            };
                            if let Some(closure) = closure {
                                self.heap.closure_mut(closure).lexical_class = Some(class_id);
                                self.heap.closure_mut(closure).super_anchor = Some(class_id);
                            }
                            self.install_method_binding(target_class, selector, method_id)?;
                        }
                    } else {
                        return Err(RuntimeError::Internal("Invalid types for method definition.".to_string()).into());
                    }
                }
                Bytecode::GetSelf => {
                    let receiver = self.stack[stack_offset];
                    self.stack.push(receiver);
                }
                Bytecode::GetField(slot) => {
                    let receiver = self.stack.pop().ok_or("Stack underflow for GetField receiver")?;
                    if let Some(guard) = self.frames.last().and_then(|frame| frame.foreign_receiver_guard) {
                        self.guard_foreign_layout_access(receiver, guard)?;
                    }
                    if let Some(id) = receiver.as_obj() {
                        if let Some(instance) = self.heap.as_instance(id) {
                            if let Some(rep_id) = self
                                .heap
                                .class(instance.class)
                                .represented_instance_slots
                                .as_ref()
                                .and_then(|reps| reps.get(slot as usize).copied().flatten())
                            {
                                let target_index = self.stack.len();
                                self.start_represented_class_field_read(receiver, id, false, slot, rep_id, target_index, callable.chunk.span_at(ip), None)?;
                                continue;
                            }
                            let val = instance.slots.get(slot as usize).copied().unwrap_or(Value::nil());
                            self.stack.push(self.surface_absence(val));
                        } else if let Some(class) = self.heap.as_class(id) {
                            if let Some(rep_id) = class
                                .represented_static_slots
                                .as_ref()
                                .and_then(|reps| reps.get(slot as usize).copied().flatten())
                            {
                                let target_index = self.stack.len();
                                self.start_represented_class_field_read(receiver, id, true, slot, rep_id, target_index, callable.chunk.span_at(ip), None)?;
                                continue;
                            }
                            let val = class.static_slots.get(slot as usize).copied().unwrap_or(Value::nil());
                            self.stack.push(self.surface_absence(val));
                        } else if matches!(self.heap.get(id), Object::AdtCase(_) | Object::OptionSome(_)) {
                            let val = self.case_payload_at(receiver, slot as usize)?;
                            self.stack.push(self.surface_absence(val));
                        } else {
                            let mut val_str = receiver.to_string(self);
                            if val_str.chars().count() > 40 {
                                val_str = val_str.chars().take(40).collect();
                            }
                            return Err(RuntimeError::AccessFieldsNonInstance {
                                value: val_str,
                                found: receiver.type_name(),
                            }
                            .into());
                        }
                    } else {
                        let mut val_str = receiver.to_string(self);
                        if val_str.chars().count() > 40 {
                            val_str = val_str.chars().take(40).collect();
                        }
                        return Err(RuntimeError::AccessFieldsNonInstance {
                            value: val_str,
                            found: receiver.type_name(),
                        }
                        .into());
                    }
                }
                Bytecode::GetFieldChecked(slot, name_idx) => {
                    let receiver = self.stack.pop().ok_or("Stack underflow for GetFieldChecked receiver")?;
                    if let Some(guard) = self.frames.last().and_then(|frame| frame.foreign_receiver_guard) {
                        self.guard_foreign_layout_access(receiver, guard)?;
                    }
                    let Some(id) = receiver.as_obj() else {
                        let mut val_str = receiver.to_string(self);
                        if val_str.chars().count() > 40 {
                            val_str = val_str.chars().take(40).collect();
                        }
                        return Err(RuntimeError::AccessFieldsNonInstance {
                            value: val_str,
                            found: receiver.type_name(),
                        }
                        .into());
                    };
                    let value = if let Some(instance) = self.heap.as_instance(id) {
                        if let Some(rep_id) = self
                            .heap
                            .class(instance.class)
                            .represented_instance_slots
                            .as_ref()
                            .and_then(|reps| reps.get(slot as usize).copied().flatten())
                        {
                            let target_index = self.stack.len();
                            let name_hint = callable.chunk.constants[name_idx as usize].symbol_value();
                            self.start_represented_class_field_read(receiver, id, false, slot, rep_id, target_index, callable.chunk.span_at(ip), name_hint)?;
                            continue;
                        }
                        instance.slots.get(slot as usize).copied().unwrap_or(Value::nil())
                    } else if let Some(class) = self.heap.as_class(id) {
                        if let Some(rep_id) = class
                            .represented_static_slots
                            .as_ref()
                            .and_then(|reps| reps.get(slot as usize).copied().flatten())
                        {
                            let target_index = self.stack.len();
                            let name_hint = callable.chunk.constants[name_idx as usize].symbol_value();
                            self.start_represented_class_field_read(receiver, id, true, slot, rep_id, target_index, callable.chunk.span_at(ip), name_hint)?;
                            continue;
                        }
                        class.static_slots.get(slot as usize).copied().unwrap_or(Value::nil())
                    } else if matches!(self.heap.get(id), Object::AdtCase(_) | Object::OptionSome(_)) {
                        self.case_payload_at(receiver, slot as usize)?
                    } else {
                        let mut val_str = receiver.to_string(self);
                        if val_str.chars().count() > 40 {
                            val_str = val_str.chars().take(40).collect();
                        }
                        return Err(RuntimeError::AccessFieldsNonInstance {
                            value: val_str,
                            found: receiver.type_name(),
                        }
                        .into());
                    };
                    if value.is_uninitialized_binding() {
                        let name_val = callable.chunk.constants[name_idx as usize];
                        let name = name_val
                            .symbol_value()
                            .map(|symbol| self.resolve_symbol(symbol).to_string())
                            .unwrap_or_else(|| "field".to_string());
                        return Err(RuntimeError::UninitializedField { name }.into());
                    }
                    self.stack.push(self.surface_absence(value));
                }
                Bytecode::SetField(slot) => {
                    let value_to_assign = self.stack.pop().ok_or("Stack underflow on field assignment")?;
                    let receiver = self.stack.pop().ok_or("Stack underflow for SetField receiver")?;
                    if let Some(guard) = self.frames.last().and_then(|frame| frame.foreign_receiver_guard) {
                        self.guard_foreign_layout_access(receiver, guard)?;
                    }
                    if let Some(id) = receiver.as_obj() {
                        if matches!(self.heap.get(id), Object::AdtCase(_) | Object::OptionSome(_)) {
                            return Err(RuntimeError::ImmutableCasePayload.into());
                        }
                        if let Some(instance) = self.heap.as_instance(id) {
                            if let Some(rep_id) = self
                                .heap
                                .class(instance.class)
                                .represented_instance_slots
                                .as_ref()
                                .and_then(|reps| reps.get(slot as usize).copied().flatten())
                            {
                                let target_index = self.stack.len();
                                self.start_represented_class_field_write(
                                    receiver,
                                    id,
                                    false,
                                    slot,
                                    rep_id,
                                    value_to_assign,
                                    target_index,
                                    callable.chunk.span_at(ip),
                                )?;
                                continue;
                            }
                            let instance = self.heap.instance_mut(id);
                            if (slot as usize) < instance.slots.len() {
                                instance.slots[slot as usize] = value_to_assign;
                            } else {
                                return Err(RuntimeError::Internal(format!("Field slot {slot} out of bounds")).into());
                            }
                            self.stack.push(value_to_assign);
                        } else if let Some(class) = self.heap.as_class(id) {
                            if let Some(rep_id) = class
                                .represented_static_slots
                                .as_ref()
                                .and_then(|reps| reps.get(slot as usize).copied().flatten())
                            {
                                let target_index = self.stack.len();
                                self.start_represented_class_field_write(
                                    receiver,
                                    id,
                                    true,
                                    slot,
                                    rep_id,
                                    value_to_assign,
                                    target_index,
                                    callable.chunk.span_at(ip),
                                )?;
                                continue;
                            }
                            let class = self.heap.class_mut(id);
                            if (slot as usize) < class.static_slots.len() {
                                class.static_slots[slot as usize] = value_to_assign;
                            } else {
                                return Err(RuntimeError::Internal(format!("Static field slot {slot} out of bounds")).into());
                            }
                            self.stack.push(value_to_assign);
                        } else {
                            let mut val_str = receiver.to_string(self);
                            if val_str.chars().count() > 40 {
                                val_str = val_str.chars().take(40).collect();
                            }
                            return Err(RuntimeError::AccessFieldsNonInstance {
                                value: val_str,
                                found: receiver.type_name(),
                            }
                            .into());
                        }
                    } else {
                        let mut val_str = receiver.to_string(self);
                        if val_str.chars().count() > 40 {
                            val_str = val_str.chars().take(40).collect();
                        }
                        return Err(RuntimeError::AccessFieldsNonInstance {
                            value: val_str,
                            found: receiver.type_name(),
                        }
                        .into());
                    }
                }
                Bytecode::NewInstance => {
                    let class_val = self.stack.pop().ok_or("Stack underflow for NewInstance class")?;
                    if let Some(class_id) = class_val.as_obj() {
                        if self.adt_registry.is_enum_root(class_id) {
                            return Err(RuntimeError::DirectEnumRootInstantiation.into());
                        }
                        if self.heap.as_class(class_id).is_some() {
                            let instance_ref = self.allocate_class_instance(class_id);
                            let value = Value::obj(instance_ref);
                            let environment = self
                                .frames
                                .last()
                                .map(|frame| frame.type_environment)
                                .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
                            let conformance_environment = self
                                .frames
                                .last()
                                .map(|frame| frame.conformance_environment)
                                .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                            self.retain_class_runtime_type(value, class_id, environment)?;
                            self.heap.retain_constructor_evidence(instance_ref, conformance_environment);
                            self.stack.push(value);
                        } else if self.heap.as_instance(class_id).is_some() {
                            // Super-construct (U-INH §3.5): a parent initializer
                            // reached via `super.construct(…)` runs on the child
                            // instance already allocated by the subclass
                            // constructor's prologue — its `self` slot holds an
                            // instance, not a class. `NewInstance` is idempotent
                            // here: it reuses that instance (filling the inherited
                            // slots in place) rather than allocating a fresh one.
                            self.stack.push(class_val);
                        } else {
                            let mut val_str = class_val.to_string(self);
                            if val_str.chars().count() > 40 {
                                val_str = val_str.chars().take(40).collect();
                            }
                            return Err(RuntimeError::InstantiateNonClass {
                                value: val_str,
                                found: class_val.type_name(),
                            }
                            .into());
                        }
                    } else {
                        let mut val_str = class_val.to_string(self);
                        if val_str.chars().count() > 40 {
                            val_str = val_str.chars().take(40).collect();
                        }
                        return Err(RuntimeError::InstantiateNonClass {
                            value: val_str,
                            found: class_val.type_name(),
                        }
                        .into());
                    }
                }
                Bytecode::Dup => {
                    let val = *self.stack.last().ok_or("Stack underflow on Dup")?;
                    self.stack.push(val);
                }
                Bytecode::WrapSome => {
                    let value = self.stack.pop().ok_or("Stack underflow for WrapSome")?;
                    let wrapped = crate::primitive::option::wrap_some(self, value)?;
                    self.stack.push(wrapped);
                }
                Bytecode::Invoke(arity, selector_idx) => {
                    self.invoke_at(callable, ip, arity, selector_idx, None)?;
                }
                Bytecode::InvokeSpecialized(arity, selector_idx, recipe_idx) => {
                    let recipe = callable.chunk.executable_semantics.call_environment_recipe(recipe_idx).clone();
                    self.invoke_at(callable, ip, arity, selector_idx, Some(&recipe))?;
                }
                Bytecode::InvokeTraitSelected { selection, arity } => {
                    self.invoke_trait_selected(callable, ip, selection, arity)?;
                }
                Bytecode::InvokeTraitRequirement { slot, arity } => {
                    self.invoke_trait_requirement(callable, ip, slot, arity)?;
                }
                Bytecode::InvokeCaseTraitRequirement { slot, case_local, variant } => {
                    let semantics = &callable.chunk.executable_semantics;
                    let expected = self
                        .adt_registry
                        .variant_by_semantic(semantics.variant_target(variant))
                        .ok_or_else(|| RuntimeError::Internal("unknown case witness variant".into()))?;
                    let index = stack_offset + usize::from(case_local);
                    let case = self
                        .stack
                        .get(index)
                        .filter(|_| index + 2 < self.stack.len())
                        .and_then(|value| value.as_obj())
                        .and_then(|object| self.heap.try_get(object));
                    let Some(crate::heap::Object::AdtCase(case)) = case else {
                        return Err(RuntimeError::Internal("case witness operand is not a live heap case".into()).into());
                    };
                    if case.variant != expected {
                        return Err(RuntimeError::Internal("case witness variant does not match the checked arm".into()).into());
                    }
                    let evidence = case.conformance_environment;
                    self.invoke_trait_requirement_with_evidence(callable, ip, slot, 1, evidence)?;
                }
                Bytecode::PackExistential(spec) => {
                    self.pack_existential(callable, spec)?;
                }
                Bytecode::PackExistentialChecked(spec) => {
                    self.pack_existential_checked(callable, spec)?;
                }
                Bytecode::InvokeExistentialRequirement { spec, arity } => {
                    self.invoke_existential_requirement(callable, ip, spec, arity)?;
                }
                Bytecode::InvokeConditional { arity, invocation } => {
                    let descriptor = *callable
                        .chunk
                        .executable_semantics
                        .conditional_invocation(invocation)
                        .ok_or_else(|| RuntimeError::Internal(format!("invalid conditional invocation index {invocation}")))?;
                    self.invoke_conditional_at(
                        callable,
                        ip,
                        ConditionalInvocation {
                            arity,
                            selector: descriptor.selector,
                            declaring_module: descriptor.declaring_module,
                            declaring_name: descriptor.declaring_name,
                            class_side: descriptor.class_side,
                            fallback_method: descriptor.fallback_method,
                            call_environment_recipe: descriptor.call_environment_recipe,
                        },
                    )?;
                }
                Bytecode::BilateralPreferReflected(selector_idx) => {
                    crate::vm_counter!(self, bilateral.prefer_reflected);
                    let rhs = *self.stack.last().ok_or(RuntimeError::Internal("missing bilateral rhs".into()))?;
                    let lhs = *self
                        .stack
                        .get(self.stack.len().checked_sub(2).ok_or(RuntimeError::Internal("missing bilateral lhs".into()))?)
                        .ok_or(RuntimeError::Internal("missing bilateral lhs".into()))?;
                    let reflected = callable.chunk.constants[selector_idx as usize].as_symbol().map_err(RuntimeError::Internal)?;
                    let lhs_class = lhs.class(self);
                    let rhs_class = rhs.class(self);
                    let source_range = callable.chunk.span_at(ip);
                    let dispatch_world = self.begin_bilateral_dispatch_world(source_range);
                    let prefer = dispatch_world.prefers_reflected(&self.heap, lhs_class, rhs_class, reflected);
                    self.stack.push(Value::bool(prefer));
                }
                Bytecode::TryInvokeExact {
                    arity,
                    selector,
                    missing_offset,
                } => {
                    crate::vm_counter!(self, bilateral.try_invoke_exact);
                    let arity = arity as usize;
                    let receiver_idx = self
                        .stack
                        .len()
                        .checked_sub(arity + 1)
                        .ok_or(RuntimeError::Internal("bilateral stack underflow".into()))?;
                    let receiver = self.unwrap_existential(self.stack[receiver_idx]);
                    self.stack[receiver_idx] = receiver;
                    let selector = callable.chunk.constants[selector as usize].as_symbol().map_err(RuntimeError::Internal)?;
                    let span = callable.chunk.span_at(ip);
                    let dispatch_world = self.ensure_bilateral_dispatch_world(span);
                    if let Some(binding) = dispatch_world.world().lookup_method(&self.heap, receiver.class(self), selector) {
                        // Route admission is part of the candidate probe. Arm
                        // selection therefore runs under the same private native
                        // decline boundary as the eventual target call.
                        let frames_before = self.frames.len();
                        let decline_ip = (self.frames.last().map_or(0, |frame| frame.ip) as i64 + i64::from(missing_offset)) as usize;
                        self.native_candidate_boundary = Some(self.native_activation_depth + 1);
                        let selected = self.resolve_world_binding_method(&binding, arity, self.current_caller_authority());
                        match selected {
                            Ok(super::send::WorldBindingResolution::Consumed) => {
                                self.native_candidate_boundary = None;
                            }
                            Ok(super::send::WorldBindingResolution::Selected(method)) => {
                                let send_site = callable.chunk.dispatch_send_site_at(ip);
                                let layout = self.invocation_layout_for_selector(selector, arity)?;
                                let caller_authority = self.current_caller_authority();
                                let recipe = callable.chunk.resolved_call_environment_at(ip).cloned();
                                if recipe.is_none()
                                    && arity == 1
                                    && crate::typing::arm_contract::rejects_generic_product_operand(self, method, self.stack[receiver_idx + 1])
                                {
                                    self.native_candidate_boundary = None;
                                    self.authorize_method_access_as(method, caller_authority.0, caller_authority.1)?;
                                    self.stack.truncate(receiver_idx);
                                    self.apply_jump_offset(missing_offset);
                                    crate::vm_counter!(self, bilateral.outcome_fallback);
                                    continue;
                                }
                                let (type_environment, conformance_environment) = if let Some(recipe) = recipe {
                                    self.validate_specialized_call(&recipe, method)?;
                                    (
                                        self.materialize_call_environment(&recipe)?,
                                        self.materialize_conformance_environment_in_world(&recipe, &dispatch_world)?,
                                    )
                                } else {
                                    (
                                        crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                                        crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                                    )
                                };
                                let outcome = self.call_selected_method_at_site(
                                    &receiver,
                                    method,
                                    arity,
                                    selector,
                                    Some(layout),
                                    span,
                                    caller_authority,
                                    type_environment,
                                    conformance_environment,
                                    send_site,
                                    Some(super::send::SelectedSend {
                                        binding: &binding,
                                        world: Some(&dispatch_world),
                                        specialized_call: None,
                                    }),
                                );
                                self.native_candidate_boundary = None;
                                match outcome {
                                    Ok(()) => {
                                        // A source candidate entered a frame: it owns a
                                        // bilateral probe keyed by that exact activation,
                                        // so only its own lexical `unsupported()` can
                                        // decline to the next orientation.
                                        if self.frames.len() > frames_before
                                            && let Some(candidate) = self.current_frame_token()
                                        {
                                            self.push_bilateral_probe(
                                                candidate,
                                                decline_ip,
                                                receiver_idx,
                                                frames_before,
                                                crate::vm::control::ControlDestination::StackOperand { target_index: receiver_idx },
                                                span,
                                            );
                                        }
                                    }
                                    Err(error) if error.is_native_decline() => {
                                        self.stack.truncate(receiver_idx);
                                        self.apply_jump_offset(missing_offset);
                                        crate::vm_counter!(self, bilateral.outcome_fallback);
                                    }
                                    Err(error) => return Err(error),
                                }
                            }
                            Err(error) if error.is_native_decline() => {
                                self.native_candidate_boundary = None;
                                self.stack.truncate(receiver_idx);
                                self.apply_jump_offset(missing_offset);
                                crate::vm_counter!(self, bilateral.outcome_fallback);
                            }
                            Err(error) => {
                                self.native_candidate_boundary = None;
                                return Err(error);
                            }
                        }
                    } else {
                        self.stack.truncate(receiver_idx);
                        self.apply_jump_offset(missing_offset);
                        crate::vm_counter!(self, bilateral.outcome_fallback);
                    }
                }
                Bytecode::TryRuntimeIntrinsic { site, operands, miss_offset } => {
                    self.execute_try_runtime_intrinsic(&callable.chunk, site, operands, miss_offset)?;
                }
                Bytecode::RuntimeIntrinsic { site, operands } => {
                    self.execute_runtime_intrinsic_at(&callable.chunk, ip, site, operands)?;
                }
                Bytecode::ValidateOrdering { reverse } => {
                    crate::vm_counter!(self, bilateral.validate_ordering);
                    let value = self.pop()?;
                    let class = value.class(self);
                    let ordering = self.require_semantic_roots()?.ordering_class;
                    if class != ordering && !is_strict_subclass(&self.heap, class, ordering) {
                        return Err(RuntimeError::InvalidCompareReturn {
                            found: self.heap.class(class).name.clone(),
                        }
                        .into());
                    }
                    let value = if reverse {
                        let reverse_selector = self.interner.intern("reverse");
                        self.send_dynamic(value, reverse_selector, &[])?
                    } else {
                        value
                    };
                    let reversed_class = value.class(self);
                    if reversed_class != ordering && !is_strict_subclass(&self.heap, reversed_class, ordering) {
                        return Err(RuntimeError::InvalidCompareReturn {
                            found: self.heap.class(reversed_class).name.clone(),
                        }
                        .into());
                    }
                    self.stack.push(value);
                }
                Bytecode::Same => {
                    let rhs = self.pop()?;
                    let lhs = self.pop()?;
                    let same = self.semantic_same(lhs, rhs)?;
                    self.stack.push(Value::bool(same));
                }
                Bytecode::RaiseUnsupported {
                    operator: _,
                    direct,
                    reflected: _,
                } => {
                    crate::vm_counter!(self, bilateral.raise_unsupported);
                    crate::vm_counter!(self, bilateral.outcome_exhausted);
                    self.finish_bilateral_dispatch_world(callable.chunk.span_at(ip));
                    // Bilateral exhaustion: the error carries the original
                    // operands in source order and the direct operator selector.
                    let rhs = self.pop()?;
                    let lhs = self.pop()?;
                    let direct = callable.chunk.constants[direct as usize].as_symbol().map_err(RuntimeError::Internal)?;
                    return Err(self.unsupported_operands_error(direct, lhs, rhs)?.into());
                }
                Bytecode::ArmBilateralCandidate { arity, decline_offset } => {
                    crate::vm_counter!(self, bilateral.arm_candidate);
                    let source_range = callable.chunk.span_at(ip);
                    let _ = self.ensure_bilateral_dispatch_world(source_range);
                    let frame_ip = self.frames.last().map_or(0, |frame| frame.ip);
                    let stack_base = self
                        .stack
                        .len()
                        .checked_sub(usize::from(arity) + 1)
                        .ok_or(RuntimeError::Internal("bilateral candidate stack underflow".into()))?;
                    self.pending_candidate_probe = Some(crate::vm::control::PendingCandidateProbe {
                        decline_ip: (frame_ip as i64 + i64::from(decline_offset)) as usize,
                        stack_base,
                        frames_before: self.frames.len(),
                        source_range,
                    });
                }
                Bytecode::DisarmBilateralCandidate => {
                    crate::vm_counter!(self, bilateral.disarm_candidate);
                    self.pending_candidate_probe = None;
                }
                Bytecode::BottomIntrinsic(kind) => {
                    use telos_semantic::bottom_intrinsic::BottomIntrinsic;
                    match kind {
                        BottomIntrinsic::Unreachable => {
                            return Err(self.enter_fatal(crate::error::FatalFaultKind::Unreachable, Some(callable.chunk.span_at(ip))));
                        }
                        BottomIntrinsic::Unimplemented => {
                            let context = self.intrinsic_member_context(closure_id, stack_offset);
                            let holder = self
                                .heap
                                .closure(closure_id)
                                .lexical_class
                                .ok_or_else(|| RuntimeError::Internal("unimplemented() has no declaring holder".into()))?;
                            return Err(self.unimplemented_error(holder, context.receiver, context.selector)?.into());
                        }
                        BottomIntrinsic::Unsupported => match self.execute_unsupported_intrinsic(closure_id, stack_offset)? {
                            ControlStepOutcome::Continued => {
                                hoisted = None;
                                continue;
                            }
                            _ => {
                                return Err(RuntimeError::Internal("operator decline was not consumed by its owning probe".into()).into());
                            }
                        },
                    }
                }
                Bytecode::RaiseNonIterableStarOperand => {
                    let source = self.pop()?;
                    return Err(RuntimeError::NonIterableStarOperand { found: source.type_name() }.into());
                }
                Bytecode::Enum(spec_idx) => {
                    let spec = callable.chunk.executable_semantics.enum_spec(spec_idx).clone();
                    let root_class_id = self.register_enum_from_spec(&spec)?;
                    self.stack.push(Value::obj(root_class_id));
                }
                Bytecode::VariantMethod { variant, selector } => {
                    let variant_id = callable.chunk.executable_semantics.variant_target(variant).clone();
                    let selector_val = callable.chunk.constants[selector as usize];
                    let selector_sym = selector_val.as_symbol().unwrap();
                    let method_val = self.pop()?;
                    let method_ref = method_val.as_obj().ok_or("method value is not an object")?;
                    let runtime_var_id = self.adt_registry.variant_by_semantic(&variant_id).ok_or("unregistered variant")?;
                    let case_class_id = self.adt_registry.variant_descriptor(runtime_var_id).unwrap().behavior_class;
                    self.bind_variant_callable_metadata(&variant_id, method_ref)?;
                    self.install_method_binding(case_class_id, selector_sym, method_ref)?;
                }
                Bytecode::FinalizeEnum(spec_idx) => {
                    let spec = callable.chunk.executable_semantics.enum_spec(spec_idx);
                    if let Some(enum_id) = self.adt_registry.enum_by_declaration(&spec.owner) {
                        if let Some(desc) = self.adt_registry.enum_descriptor(enum_id).cloned() {
                            self.finalize_class_base_names(desc.root_class);
                            let meta_id = self.heap.class(desc.root_class).class;
                            self.finalize_class_base_names(meta_id);
                            for &v_id in desc.variants.iter() {
                                if let Some(vdesc) = self.adt_registry.variant_descriptor(v_id) {
                                    self.finalize_class_base_names(vdesc.behavior_class);
                                }
                            }
                        }
                    }
                }
                Bytecode::LoadVariantSingleton(variant_idx) => {
                    let variant_id = callable.chunk.executable_semantics.variant_target(variant_idx);
                    let specialization = if let Some(spec) = callable.chunk.variant_construction_at(ip) {
                        if matches!(spec.type_recipe, crate::typing::RuntimeTypeRecipe::Template(_)) {
                            Some(self.get_or_bind_sum_specialization(spec)?)
                        } else if let Some(cache) = callable.chunk.variant_construction_cache_at(ip) {
                            if let Some(id) = cache.get() {
                                Some(id)
                            } else {
                                let id = self.get_or_bind_sum_specialization(spec)?;
                                cache.set(Some(id));
                                Some(id)
                            }
                        } else {
                            Some(self.get_or_bind_sum_specialization(spec)?)
                        }
                    } else {
                        None
                    };
                    let runtime_var_id = match self.adt_registry.variant_by_semantic(variant_id) {
                        Some(runtime_var_id) => runtime_var_id,
                        None if telos_semantic::core_surface::CoreDeclarationIds::default().is_option(&variant_id.owner)
                            && matches!(
                                &variant_id.selector.base,
                                telos_common::selector::SelectorBase::Named(name) if name == "None"
                            ) =>
                        {
                            // Native Option represents None as an immediate
                            // absence value. Preserve that representation even
                            // when a canonical source closure is loaded before
                            // the optional runtime registry row is materialized.
                            self.stack.push(specialization.map_or_else(Value::none, Value::none_with_specialization));
                            continue;
                        }
                        None => return Err(crate::error::RuntimeError::Internal("unregistered variant".into()).into()),
                    };
                    let val = self.construct_variant_value_with_specialization(runtime_var_id, Vec::new(), specialization)?;
                    self.stack.push(val);
                }
                Bytecode::ConstructVariant { variant, arity } => {
                    let variant_id = callable.chunk.executable_semantics.variant_target(variant);
                    let specialization = if let Some(spec) = callable.chunk.variant_construction_at(ip) {
                        if matches!(spec.type_recipe, crate::typing::RuntimeTypeRecipe::Template(_)) {
                            Some(self.get_or_bind_sum_specialization(spec)?)
                        } else if let Some(cache) = callable.chunk.variant_construction_cache_at(ip) {
                            if let Some(id) = cache.get() {
                                Some(id)
                            } else {
                                let id = self.get_or_bind_sum_specialization(spec)?;
                                cache.set(Some(id));
                                Some(id)
                            }
                        } else {
                            Some(self.get_or_bind_sum_specialization(spec)?)
                        }
                    } else {
                        None
                    };
                    let runtime_var_id = self
                        .adt_registry
                        .variant_by_semantic(variant_id)
                        .ok_or_else(|| crate::error::RuntimeError::Internal("unregistered variant".into()))?;
                    let (constructor_type_environment, conformance_environment) = if let Some(recipe) = callable.chunk.resolved_call_environment_at(ip).cloned()
                    {
                        let owner = crate::typing::relation::RuntimeTypes::callable_identity(&self.typing_registry, &recipe.callable);
                        let expected = telos_semantic::identity::CallableId::variant_constructor(variant_id.clone());
                        if owner.as_ref() != Some(&expected) || (recipe.conformance_slots.is_empty() && recipe.bindings.is_empty()) {
                            return Err(RuntimeError::Internal("variant constructor evidence has the wrong owner or no evidence".into()).into());
                        }
                        let constructor_type_environment = self.materialize_call_environment(&recipe)?;
                        let conformance_environment = if recipe.conformance_slots.is_empty() {
                            crate::typing::RuntimeConformanceEnvironmentId::EMPTY
                        } else {
                            let capture = self.capture_dispatch_world();
                            self.materialize_conformance_environment_in_world(&recipe, &capture)?
                        };
                        (constructor_type_environment, conformance_environment)
                    } else {
                        (
                            crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                        )
                    };
                    let argc = arity as usize;
                    let payload: Vec<Value> = self.stack.drain(self.stack.len() - argc..).collect();
                    let val = self.construct_variant_value_with_evidence(
                        runtime_var_id,
                        payload,
                        specialization,
                        constructor_type_environment,
                        conformance_environment,
                    )?;
                    self.stack.push(val);
                }
                Bytecode::Data(spec_idx) => {
                    let spec = callable.chunk.executable_semantics.data_spec(spec_idx).clone();
                    let class_id = self.register_data_from_spec(&spec)?;
                    self.stack.push(Value::obj(class_id));
                }
                Bytecode::FinalizeData(spec_idx) => {
                    let spec = callable.chunk.executable_semantics.data_spec(spec_idx);
                    if let Some(behavior_class) = self.data_registry.behavior_class_for_declaration(&spec.owner) {
                        self.finalize_class_base_names(behavior_class);
                        let meta_id = self.heap.class(behavior_class).class;
                        self.finalize_class_base_names(meta_id);
                    }
                }
                Bytecode::LoadDataSingleton(constructor_idx) => {
                    crate::vm_counter!(self, product.load_singleton);
                    let cache = callable.chunk.executable_semantics.data_construction_cache(constructor_idx);
                    let spec = callable.chunk.executable_semantics.data_construction(constructor_idx);
                    let desc_id = if matches!(spec.type_recipe, crate::typing::RuntimeTypeRecipe::Template(_)) {
                        // A generic nullary constructor can select a different
                        // exact descriptor in each invocation. Keep the
                        // per-site cache only for closed recipes; descriptor
                        // interning handles repeated exact template instances.
                        self.get_or_bind_data_descriptor(spec)?
                    } else {
                        match cache.get() {
                            Some(id) => id,
                            None => {
                                let id = self.get_or_bind_data_descriptor(spec)?;
                                cache.set(Some(id));
                                id
                            }
                        }
                    };
                    self.stack.push(Value::data_singleton(desc_id));
                }
                Bytecode::ConstructData { constructor, arity } => {
                    crate::vm_counter!(self, product.construct_data);
                    let cache = callable.chunk.executable_semantics.data_construction_cache(constructor);
                    let spec = callable.chunk.executable_semantics.data_construction(constructor);
                    let desc_id = if matches!(spec.type_recipe, crate::typing::RuntimeTypeRecipe::Template(_)) {
                        // A generic method may construct the same data
                        // declaration at several applied type identities. Do
                        // not cache one specialization across invocations.
                        self.get_or_bind_data_descriptor(spec)?
                    } else {
                        match cache.get() {
                            Some(id) => id,
                            None => {
                                let id = self.get_or_bind_data_descriptor(spec)?;
                                cache.set(Some(id));
                                id
                            }
                        }
                    };
                    let argc = arity as usize;
                    if let Some(represented_slots) = self.data_registry.descriptor(desc_id).and_then(|desc| desc.represented_slots.clone()) {
                        let components: Vec<Value> = self.stack.drain(self.stack.len() - argc..).collect();
                        let slot_values = self.map_data_arguments_to_slots(desc_id, &spec.argument_to_component, components)?;
                        let target_index = self.stack.len();
                        self.start_represented_data_build(desc_id, slot_values, &represented_slots, target_index, callable.chunk.span_at(ip))?;
                        continue;
                    }
                    let val = if argc <= 8 {
                        let start = self.stack.len() - argc;
                        let mut raw_args = [Value::nil(); 8];
                        raw_args[..argc].copy_from_slice(&self.stack[start..]);
                        self.stack.truncate(start);
                        self.construct_data_value_with_mapping_slice(desc_id, &spec.argument_to_component, &raw_args[..argc])?
                    } else {
                        let components: Vec<Value> = self.stack.drain(self.stack.len() - argc..).collect();
                        self.construct_data_value_with_mapping_slice(desc_id, &spec.argument_to_component, &components)?
                    };
                    self.stack.push(val);
                }
                Bytecode::GetDataComponent(logical_index) => {
                    crate::vm_counter!(self, product.get_data_component);
                    crate::vm_counter!(self, product.data_classify);
                    crate::vm_counter!(self, product.descriptor_lookup);
                    crate::vm_counter!(self, product.component_map);
                    let receiver = self.pop()?;
                    match self.read_data_component_or_represented(receiver, logical_index as u32)? {
                        super::data::DataSlotAccess::Value(component) => {
                            crate::vm_counter!(self, product.product_storage_load);
                            self.stack.push(component);
                        }
                        super::data::DataSlotAccess::Represented(rep) => {
                            crate::vm_counter!(self, product.represented_slot_path);
                            let target_index = self.stack.len();
                            self.start_represented_data_slot_read(
                                rep.data_obj,
                                rep.descriptor,
                                rep.layout,
                                rep.product_slot,
                                rep.rep_id,
                                rep.exact_physical,
                                target_index,
                                callable.chunk.span_at(ip),
                            )?;
                            continue;
                        }
                    }
                }
                Bytecode::GetTupleSlot { labeled, index } => {
                    let receiver = self.pop()?;
                    if let Some(meta) = receiver.as_obj().and_then(|id| self.heap.as_metadata_tuple(id).cloned()) {
                        if labeled || (index as usize) >= (meta.len as usize) {
                            return Err(crate::error::RuntimeError::Internal("Tuple projection outside visible lane".into()).into());
                        }
                        let abs_index = meta
                            .start
                            .checked_add(index)
                            .ok_or_else(|| crate::error::RuntimeError::Internal("MetadataTuple index overflow".into()))?;
                        let value = crate::typing::descriptor_materialize::materialize_metadata_tuple_element(self, &meta.sequence, abs_index)?;
                        self.stack.push(value);
                    } else {
                        let tuple = crate::primitive::expect_tuple_view(self, &receiver)?;
                        let index = index as usize;
                        let positionals = tuple.positional_len();
                        let absolute = if labeled {
                            positionals.checked_add(index)
                        } else {
                            (index < positionals).then_some(index)
                        };
                        let value = absolute
                            .and_then(|index| tuple.get(index))
                            .ok_or_else(|| crate::error::RuntimeError::Internal("Tuple projection outside visible lane".into()))?;
                        self.stack.push(value);
                    }
                }
                Bytecode::TryGetTupleLabel(label_const) => {
                    let receiver = self.pop()?;
                    let label = callable
                        .chunk
                        .constants
                        .get(label_const as usize)
                        .and_then(|value| value.as_symbol().ok())
                        .ok_or_else(|| crate::error::RuntimeError::Internal("TryGetTupleLabel constant must be Symbol".into()))?;
                    if receiver.as_obj().and_then(|id| self.heap.as_metadata_tuple(id)).is_some() {
                        self.stack.push(Value::nil());
                        self.stack.push(Value::bool(false));
                    } else {
                        let tuple = crate::primitive::expect_tuple_view(self, &receiver)?;
                        if let Some(slot_idx) = tuple.find_label_offset(label) {
                            let value = tuple
                                .get_labeled_value(slot_idx)
                                .ok_or_else(|| crate::error::RuntimeError::Internal("TryGetTupleLabel slot out of range".into()))?;
                            crate::vm_counter!(self, tuple.tuple_pattern_label_hits);
                            self.stack.push(value);
                            self.stack.push(Value::bool(true));
                        } else {
                            self.stack.push(Value::nil());
                            self.stack.push(Value::bool(false));
                        }
                    }
                }
                Bytecode::MatchIntRange {
                    has_lower,
                    has_upper,
                    inclusive_upper,
                } => {
                    self.exec_match_int_range(has_lower, has_upper, inclusive_upper)?;
                }
                Bytecode::MatchCharRange(range) => {
                    self.exec_match_char_range(range.min_scalar(), range.max_scalar())?;
                }
                Bytecode::MatchSelectorPattern(pattern_const) => {
                    let pattern_val = callable
                        .chunk
                        .constants
                        .get(pattern_const as usize)
                        .copied()
                        .ok_or_else(|| crate::error::RuntimeError::Internal("MatchSelectorPattern constant out of range".into()))?;
                    self.exec_match_selector_pattern(pattern_val)?;
                }
                Bytecode::MatchTupleShape {
                    min_pos,
                    pos_open,
                    min_lab,
                    lab_open,
                } => {
                    self.exec_match_tuple_shape(min_pos, pos_open, min_lab, lab_open)?;
                }
                Bytecode::CheckTupleLabelAt { index, label } => {
                    let label_val = callable
                        .chunk
                        .constants
                        .get(label as usize)
                        .copied()
                        .ok_or_else(|| crate::error::RuntimeError::Internal("CheckTupleLabelAt constant out of range".into()))?;
                    self.exec_check_tuple_label_at(index, label_val)?;
                }
                Bytecode::SliceTupleRest { pos_skip, lab_skip, mode } => {
                    self.exec_slice_tuple_rest(pos_skip, lab_skip, mode)?;
                }
                Bytecode::MatchRecordShape { min_fields, open } => {
                    self.exec_match_record_shape(min_fields, open)?;
                }
                Bytecode::TryGetRecordField => {
                    self.exec_try_get_record_field()?;
                }
                Bytecode::SliceRecordRest(excluded_count) => {
                    self.exec_slice_record_rest(excluded_count)?;
                }
                Bytecode::MatchSequenceShape { min_len, open, owner_mask } => {
                    self.exec_match_sequence_shape(min_len.into(), open, owner_mask)?;
                }
                Bytecode::GetSequenceElement(index) => {
                    self.exec_get_sequence_element(index.into())?;
                }
                Bytecode::SliceSequenceRest(start) => {
                    self.exec_slice_sequence_rest(start.into())?;
                }
                Bytecode::MatchMapShape { empty_only } => {
                    self.exec_match_map_shape(empty_only)?;
                }
                Bytecode::TryGetMapStaticKey => {
                    self.exec_try_get_map_static_key()?;
                }
                Bytecode::RestWindowCount(slot) => {
                    let frame_gen = self.frames.last().expect("active frame").generation;
                    let window = self
                        .rest_windows
                        .iter()
                        .rev()
                        .find(|w| w.frame_generation == frame_gen && w.slot == slot)
                        .ok_or_else(|| crate::error::RuntimeError::Internal("missing ActiveRestWindow for RestWindowCount".into()))?;
                    let len = window.total_len() as i64;
                    crate::vm_counter!(self, tuple.virtual_rest_elisions);
                    self.stack.push(Value::int(len));
                }
                Bytecode::RestWindowPositionalCount(slot) => {
                    let frame_gen = self.frames.last().expect("active frame").generation;
                    let window = self
                        .rest_windows
                        .iter()
                        .rev()
                        .find(|w| w.frame_generation == frame_gen && w.slot == slot)
                        .ok_or_else(|| crate::error::RuntimeError::Internal("missing ActiveRestWindow for RestWindowPositionalCount".into()))?;
                    let len = window.positional_len() as i64;
                    crate::vm_counter!(self, tuple.virtual_rest_elisions);
                    self.stack.push(Value::int(len));
                }
                Bytecode::RestWindowLabeledCount(slot) => {
                    let frame_gen = self.frames.last().expect("active frame").generation;
                    let window = self
                        .rest_windows
                        .iter()
                        .rev()
                        .find(|w| w.frame_generation == frame_gen && w.slot == slot)
                        .ok_or_else(|| crate::error::RuntimeError::Internal("missing ActiveRestWindow for RestWindowLabeledCount".into()))?;
                    let len = window.labeled_len() as i64;
                    crate::vm_counter!(self, tuple.virtual_rest_elisions);
                    self.stack.push(Value::int(len));
                }
                Bytecode::RestWindowAt(slot) => {
                    let key = self.pop()?;
                    let frame_gen = self.frames.last().expect("active frame").generation;
                    let window = self
                        .rest_windows
                        .iter()
                        .rev()
                        .find(|w| w.frame_generation == frame_gen && w.slot == slot)
                        .ok_or_else(|| crate::error::RuntimeError::Internal("missing ActiveRestWindow for RestWindowAt".into()))?;
                    let found = window.get_at(&self.heap, key)?;
                    crate::vm_counter!(self, tuple.virtual_rest_elisions);
                    let value = found.ok_or_else(|| crate::primitive::tuple::tuple_lookup_error(self, "IndexError", "Tuple index out of range"))?;
                    self.stack.push(value);
                }
                Bytecode::RestWindowLookup(slot) => {
                    let key = self.pop()?;
                    let Ok(label) = key.as_symbol() else {
                        return Err(RuntimeError::Type {
                            expected: "Symbol",
                            found: key.type_name(),
                        }
                        .into());
                    };
                    let frame_gen = self.frames.last().expect("active frame").generation;
                    let window = self
                        .rest_windows
                        .iter()
                        .rev()
                        .find(|w| w.frame_generation == frame_gen && w.slot == slot)
                        .ok_or_else(|| crate::error::RuntimeError::Internal("missing ActiveRestWindow for RestWindowLookup".into()))?;
                    let found = window.lookup_label(label);
                    crate::vm_counter!(self, tuple.virtual_rest_elisions);
                    let value = found.ok_or_else(|| crate::primitive::tuple::tuple_lookup_error(self, "KeyError", "Tuple label not found"))?;
                    self.stack.push(value);
                }
                Bytecode::ReflectTupleCount => {
                    let receiver = self.pop()?;
                    crate::vm_counter!(self, tuple.reflect_tuple_counts);
                    let count = crate::primitive::tuple::tuple_raw_size_kernel(self, receiver).ok_or_else(|| RuntimeError::Type {
                        expected: "Tuple",
                        found: receiver.type_name(),
                    })?;
                    self.stack.push(count);
                }
                Bytecode::ReflectTupleLookup => {
                    let key = self.pop()?;
                    let receiver = self.pop()?;
                    crate::vm_counter!(self, tuple.reflect_tuple_lookups);
                    let value = if key.as_symbol().is_ok() {
                        crate::primitive::tuple::tuple_symbol_lookup(self, receiver, key)?
                            .ok_or_else(|| crate::primitive::tuple::tuple_lookup_error(self, "KeyError", "Tuple label not found"))?
                    } else {
                        crate::primitive::tuple::tuple_integer_lookup(self, receiver, key)?
                            .ok_or_else(|| crate::primitive::tuple::tuple_lookup_error(self, "IndexError", "Tuple index out of range"))?
                    };
                    self.stack.push(value);
                }
                Bytecode::GetDataProductSlot(logical_index) => {
                    crate::vm_counter!(self, product.get_data_product_slot);
                    crate::vm_counter!(self, product.data_classify);
                    crate::vm_counter!(self, product.descriptor_lookup);
                    let receiver = self.pop()?;
                    match self.read_data_product_slot_or_represented(receiver, logical_index as u32)? {
                        super::data::DataSlotAccess::Value(component) => {
                            crate::vm_counter!(self, product.product_storage_load);
                            self.stack.push(component);
                        }
                        super::data::DataSlotAccess::Represented(rep) => {
                            crate::vm_counter!(self, product.represented_slot_path);
                            let target_index = self.stack.len();
                            self.start_represented_data_slot_read(
                                rep.data_obj,
                                rep.descriptor,
                                rep.layout,
                                rep.product_slot,
                                rep.rep_id,
                                rep.exact_physical,
                                target_index,
                                callable.chunk.span_at(ip),
                            )?;
                            continue;
                        }
                    }
                }
                Bytecode::MakeResolvedBoundMethod(target_idx) => {
                    let target = callable.chunk.executable_semantics.associated_target(target_idx).clone();
                    let dispatch_world = self.capture_dispatch_world();
                    let resolved = self.bind_behavioral_associated_target_in_world(&target, &dispatch_world)?;
                    let bound_ref = self.heap.alloc(Object::BoundMethod(Box::new(crate::heap::BoundMethodObject::from_binding(
                        &resolved.binding,
                        resolved.receiver,
                        crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                    ))));
                    self.stack.push(Value::obj(bound_ref));
                }
                Bytecode::MakeAssumedFamily(index) => {
                    let invocation = callable.chunk.executable_semantics.trait_requirement_invocation(index).clone();
                    let receiver = *self
                        .stack
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("stack underflow in MakeAssumedFamily".into()))?;
                    let caller_type_environment = self
                        .frames
                        .last()
                        .map(|frame| frame.type_environment)
                        .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
                    let caller_conformance_environment = self
                        .frames
                        .last()
                        .map(|frame| frame.conformance_environment)
                        .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                    let capture = self.capture_dispatch_world();
                    let witness = self
                        .runtime_conformance_environments
                        .slot(caller_conformance_environment, invocation.requirement_slot)
                        .ok_or_else(|| RuntimeError::NotAllowed("missing acquired Family witness slot".into()))?;
                    let binding = self.live_family_witness_binding_in_world(&witness, &invocation.requirement, receiver, &capture)?;
                    let (access, origin) = self.current_caller_authority();
                    self.authorize_method_access_as(binding.head(), access, origin)?;
                    let selector = self.interner.intern(&invocation.requirement.selector.encode());
                    self.stack.pop();
                    let family_id = self.heap.alloc(Object::Family(Box::new(crate::heap::FamilyObject {
                        restricted_scope: None,
                        receiver,
                        spec: crate::heap::FamilySpec::Exact(selector),
                        exact_authority: Some(crate::heap::ExactFamilyAuthority { selector, access, origin }),
                        pattern_authority: None,
                        conditional: Arc::from([]),
                        trait_dispatch: Some(Arc::new(crate::heap::TraitFamilyDispatch::Assumed {
                            requirement: invocation.requirement,
                            slot: invocation.requirement_slot,
                            caller_type_environment,
                            caller_conformance_environment,
                        })),
                    })));
                    self.stack.push(Value::obj(family_id));
                }
                Bytecode::MakeExistentialFamily(index) => {
                    let spec = callable.chunk.executable_semantics.existential_requirement_invocation(index).clone();
                    let receiver = *self
                        .stack
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("stack underflow in MakeExistentialFamily".into()))?;
                    let capture = self.capture_dispatch_world();
                    let (_, underlying, witness) = self.resolve_existential_family_slot(receiver, &spec)?;
                    let binding = self.live_family_witness_binding_in_world(&witness, &spec.requirement, underlying, &capture)?;
                    let (access, origin) = self.current_caller_authority();
                    self.authorize_method_access_as(binding.head(), access, origin)?;
                    let selector = self.interner.intern(&spec.requirement.selector.encode());
                    self.stack.pop();
                    let family_id = self.heap.alloc(Object::Family(Box::new(crate::heap::FamilyObject {
                        restricted_scope: None,
                        receiver,
                        spec: crate::heap::FamilySpec::Exact(selector),
                        exact_authority: Some(crate::heap::ExactFamilyAuthority { selector, access, origin }),
                        pattern_authority: None,
                        conditional: Arc::from([]),
                        trait_dispatch: Some(Arc::new(crate::heap::TraitFamilyDispatch::Existential(Arc::new(spec)))),
                    })));
                    self.stack.push(Value::obj(family_id));
                }
                Bytecode::MakeTraitBoundMethod(target_idx) => {
                    let invocation = callable.chunk.executable_semantics.trait_invocation(target_idx).clone();
                    let receiver = *self
                        .stack
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("stack underflow in MakeTraitBoundMethod".into()))?;
                    let dispatch_world = self.capture_dispatch_world();
                    let caller_type_environment = self
                        .frames
                        .last()
                        .map(|frame| frame.type_environment)
                        .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
                    let caller_conformance_environment = self
                        .frames
                        .last()
                        .map(|frame| frame.conformance_environment)
                        .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                    // Validate trait evidence and acquisition authority in the
                    // current world without freezing the resolved method or
                    // conformance environment.
                    let (_, binding, _) = self.materialize_trait_environment_with_ground_bindings_against_in_world(
                        receiver,
                        &invocation,
                        caller_type_environment,
                        caller_conformance_environment,
                        &[],
                        &dispatch_world,
                    )?;
                    let (access, origin) = self.current_caller_authority();
                    self.authorize_method_access_as(binding.head(), access, origin)?;
                    let selector = self.interner.intern(&invocation.requirement.selector.encode());
                    self.stack.pop();
                    let family = Object::Family(Box::new(crate::heap::FamilyObject {
                        restricted_scope: None,
                        receiver,
                        spec: crate::heap::FamilySpec::Exact(selector),
                        exact_authority: Some(crate::heap::ExactFamilyAuthority { selector, access, origin }),
                        pattern_authority: None,
                        conditional: Arc::from([]),
                        trait_dispatch: Some(Arc::new(crate::heap::TraitFamilyDispatch::Selected(crate::heap::TraitFamilyDispatchEntry {
                            invocation: Arc::new(invocation),
                            caller_type_environment,
                            caller_conformance_environment,
                        }))),
                    }));
                    let family_id = self.heap.alloc(family);
                    self.stack.push(Value::obj(family_id));
                }
                Bytecode::InvokeResolvedAssociated { target, arity } => {
                    let source_range = callable.chunk.span_at(ip);
                    let argc = arity as usize;
                    let target = callable.chunk.executable_semantics.associated_target(target).clone();
                    let is_module_function_target = matches!(
                        &target,
                        crate::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { callable, .. }
                            if callable.is_module_function()
                    );
                    let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
                    let resolved = self.bind_behavioral_associated_target_in_world(&target, &dispatch_world)?;
                    let receiver_idx = self.stack.len() - argc;
                    self.stack.insert(receiver_idx, resolved.receiver);
                    let foreign_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
                    let frames_before = self.frames.len();
                    let method_head = resolved.binding.head();
                    let selector = self.heap.method(method_head).signature.selector;
                    let caller_authority = if is_module_function_target {
                        (None, self.heap.method(method_head).origin)
                    } else {
                        self.current_caller_authority()
                    };
                    if let Some(recipe) = callable.chunk.resolved_call_environment_at(ip).cloned() {
                        self.validate_specialized_call(&recipe, method_head)?;
                        let type_environment = if let Some(case_ctx) = callable.chunk.case_checked_call_context_at(ip) {
                            let semantics = &callable.chunk.executable_semantics;
                            let expected = self
                                .adt_registry
                                .variant_by_semantic(semantics.variant_target(case_ctx.variant))
                                .ok_or_else(|| RuntimeError::Internal("unknown checked-call case witness variant".into()))?;
                            let index = stack_offset + usize::from(case_ctx.case_local);
                            let case = self
                                .stack
                                .get(index)
                                .filter(|_| index < receiver_idx)
                                .and_then(|value| value.as_obj())
                                .and_then(|object| self.heap.try_get(object));
                            let Some(crate::heap::Object::AdtCase(case)) = case else {
                                return Err(RuntimeError::Internal("checked-call case witness operand is not a live heap case".into()).into());
                            };
                            if case.variant != expected {
                                return Err(RuntimeError::Internal("checked-call case witness variant does not match the checked arm".into()).into());
                            }
                            let case_type_env = case.constructor_type_environment;
                            self.materialize_call_environment_with_case_bindings(&recipe, case_type_env)?
                        } else {
                            self.materialize_call_environment(&recipe)?
                        };
                        let conformance_environment = self.materialize_conformance_environment_in_world(&recipe, &dispatch_world)?;
                        if recipe.bindings.is_empty() {
                            self.call_world_binding_with_selector_as_and_environments(
                                &resolved.receiver,
                                &resolved.binding,
                                argc,
                                selector,
                                None,
                                source_range,
                                caller_authority,
                                type_environment,
                                conformance_environment,
                            )?;
                        } else {
                            self.call_world_binding_with_selector_as_and_environments_with_result_integrity(
                                &resolved.receiver,
                                &resolved.binding,
                                argc,
                                selector,
                                &recipe,
                                None,
                                source_range,
                                caller_authority,
                                type_environment,
                                conformance_environment,
                            )?;
                        }
                    } else {
                        self.call_world_binding_with_selector_as_and_environments(
                            &resolved.receiver,
                            &resolved.binding,
                            argc,
                            selector,
                            None,
                            source_range,
                            caller_authority,
                            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
                            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                        )?;
                    }
                    if self.frames.len() > frames_before {
                        self.frames.last_mut().unwrap().foreign_receiver_guard = foreign_guard;
                    }
                }
                Bytecode::MakeAssociatedFamily(desc_idx) => {
                    let descriptor = callable.chunk.executable_semantics.family_descriptor(desc_idx).clone();
                    let family_obj = crate::heap::AssociatedFamilyObject { descriptor, bound_owner: None };
                    let family_ref = self.heap.alloc(Object::AssociatedFamily(Box::new(family_obj)));
                    self.stack.push(Value::obj(family_ref));
                }
                Bytecode::InvokeAssociatedFamilyStatic { operation, arity } => {
                    let source_range = callable.chunk.span_at(ip);
                    let argc = arity as usize;
                    let callee_idx = self.stack.len() - argc - 1;
                    let callee = self.stack[callee_idx];
                    let entry_target = if let Some(obj_ref) = callee.as_obj() {
                        if let Object::AssociatedFamily(family) = self.heap.get(obj_ref) {
                            let op_shape = callable.chunk.executable_semantics.family_operation(operation);
                            let entry = family
                                .descriptor
                                .entries
                                .iter()
                                .find(|e| &e.operation == op_shape)
                                .ok_or("no matching family operation")?;
                            entry.target.clone()
                        } else {
                            return Err(RuntimeError::NotAnAssociatedFamily.into());
                        }
                    } else {
                        return Err(RuntimeError::NotAnAssociatedFamily.into());
                    };
                    match &entry_target {
                        crate::modules::semantic_lowering::ExecutableFamilyTarget::Singleton { variant, construction } => {
                            let runtime_var_id = self.adt_registry.variant_by_semantic(variant).ok_or("unregistered variant")?;
                            self.stack.pop();
                            let specialization = if let Some(spec) = construction {
                                Some(self.get_or_bind_sum_specialization(spec)?)
                            } else {
                                None
                            };
                            let value = self.construct_variant_value_with_specialization(runtime_var_id, Vec::new(), specialization)?;
                            self.stack.push(value);
                        }
                        crate::modules::semantic_lowering::ExecutableFamilyTarget::VariantConstructor { variant, construction } => {
                            let runtime_var_id = self.adt_registry.variant_by_semantic(variant).ok_or("unregistered variant")?;
                            let payload: Vec<Value> = self.stack.drain(callee_idx + 1..).collect();
                            self.stack.pop();
                            let specialization = if let Some(spec) = construction {
                                Some(self.get_or_bind_sum_specialization(spec)?)
                            } else {
                                None
                            };
                            let value = self.construct_variant_value_with_specialization(runtime_var_id, payload, specialization)?;
                            self.stack.push(value);
                        }
                        crate::modules::semantic_lowering::ExecutableFamilyTarget::Behavioral { target } => {
                            if let crate::modules::semantic_lowering::ExecutableInvocationTarget::Intrinsic { intrinsic, .. } = target {
                                let spec = crate::vm::console_intrinsic::spec_for_dynamic_intrinsic(*intrinsic, argc);
                                let args: Vec<Value> = self.stack.drain(callee_idx + 1..).collect();
                                self.stack.pop();
                                for a in args {
                                    self.stack.push(a);
                                }
                                crate::vm::console_intrinsic::execute_console_intrinsic(self, &spec, argc)?;
                                continue;
                            }
                            let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
                            let resolved = self.bind_behavioral_associated_target_in_world(target, &dispatch_world)?;
                            self.stack[callee_idx] = resolved.receiver;
                            let foreign_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
                            let frames_before = self.frames.len();
                            let selector = self.heap.method(resolved.binding.head()).signature.selector;
                            self.call_world_binding_with_selector_as(
                                &resolved.receiver,
                                &resolved.binding,
                                argc,
                                selector,
                                None,
                                source_range,
                                self.current_caller_authority(),
                            )?;
                            if self.frames.len() > frames_before {
                                self.frames.last_mut().unwrap().foreign_receiver_guard = foreign_guard;
                            }
                        }
                        crate::modules::semantic_lowering::ExecutableFamilyTarget::DataConstructor { constructor: _, construction } => {
                            let args: Vec<Value> = self.stack.drain(callee_idx + 1..).collect();
                            self.stack.pop();
                            let val = self.construct_data_from_spec(construction, args)?;
                            self.stack.push(val);
                        }
                        crate::modules::semantic_lowering::ExecutableFamilyTarget::DataComponent { logical_index, .. } => {
                            if argc != 1 {
                                return Err(RuntimeError::Message(format!("data component associated family expects 1 argument, got {argc}")).into());
                            }
                            let logical_index = *logical_index;
                            let receiver = self.pop()?;
                            self.stack.pop();
                            crate::vm_counter!(self, product.get_data_component);
                            crate::vm_counter!(self, product.data_classify);
                            crate::vm_counter!(self, product.descriptor_lookup);
                            crate::vm_counter!(self, product.component_map);
                            match self.read_data_component_or_represented(receiver, logical_index)? {
                                super::data::DataSlotAccess::Value(val) => {
                                    crate::vm_counter!(self, product.product_storage_load);
                                    self.stack.push(val);
                                }
                                super::data::DataSlotAccess::Represented(rep) => {
                                    crate::vm_counter!(self, product.represented_slot_path);
                                    let target_index = self.stack.len();
                                    self.start_represented_data_slot_read(
                                        rep.data_obj,
                                        rep.descriptor,
                                        rep.layout,
                                        rep.product_slot,
                                        rep.rep_id,
                                        rep.exact_physical,
                                        target_index,
                                        source_range,
                                    )?;
                                    continue;
                                }
                            }
                        }
                    }
                }
                Bytecode::InvokeAssociatedFamilyPack { candidates } => {
                    let candidate_set = callable.chunk.executable_semantics.family_candidate_set(candidates);
                    let builder = self
                        .pop()?
                        .as_obj()
                        .ok_or_else(|| RuntimeError::Internal("family pack is not an object".into()))?;
                    if self.heap.pack_builder(builder).has_pending() {
                        return Err(RuntimeError::Internal("unfinished family pack label".into()).into());
                    }
                    let (positionals, labels, values) = self.heap.pack_builder_mut(builder).take_parts();
                    let pos_len = positionals.len();
                    let total_slots = pos_len + labels.len();
                    let matched = candidate_set.candidates.iter().any(|candidate| {
                        let op = &candidate.operation;
                        op.kind == telos_common::selector::SelectorKind::Method
                            && op.slots.len() == total_slots
                            && op.slots[..pos_len]
                                .iter()
                                .all(|slot| matches!(slot, telos_common::selector::SelectorSlot::Positional))
                            && op.slots[pos_len..]
                                .iter()
                                .zip(labels.iter())
                                .all(|(slot, label)| matches!(slot, telos_common::selector::SelectorSlot::Label(name) if name == self.resolve_symbol(*label)))
                    });
                    if !matched {
                        return Err(RuntimeError::AssociatedFamilyNoMatchingCandidate.into());
                    }
                    let receiver_idx = self.stack.len().checked_sub(1).ok_or(RuntimeError::NotAnAssociatedFamily)?;
                    let arity = positionals.len() + values.len();
                    let base = self.get_or_intern("call");
                    let selector = self.dynamic_pack_selector(base, PackSendKind::Method, positionals.len(), &labels)?;
                    self.stack.extend(positionals);
                    self.stack.extend(values);
                    let send_site = callable.chunk.dispatch_send_site_at(ip);
                    self.invoke_dynamic_selector(receiver_idx, selector, arity, callable.chunk.span_at(ip), send_site)?;
                }
                Bytecode::IsVariant(variant_idx) => {
                    let variant_id = callable.chunk.executable_semantics.variant_target(variant_idx);
                    let runtime_var_id = self.adt_registry.variant_by_semantic(variant_id);
                    let val = self.pop()?;
                    let result = runtime_var_id.map(|expected| self.value_is_variant(val, expected)).unwrap_or(false);
                    self.stack.push(Value::bool(result));
                }
                Bytecode::GetVariantPayload(slot) => {
                    let val = self.pop()?;
                    if let Some(obj) = val.as_obj()
                        && let Object::AdtCase(case) = self.heap.get(obj)
                        && case.constructor_type_environment != crate::typing::RuntimeTypeEnvironmentId::EMPTY
                    {
                        let case_env_id = case.constructor_type_environment;
                        self.record_active_case_type_environment(case_env_id)?;
                    }
                    let payload_val = self.case_payload_at(val, slot as usize)?;
                    self.stack.push(payload_val);
                }
                Bytecode::MatchInvariantFailure => {
                    return Err(RuntimeError::Internal("statically exhaustive match reached runtime fallthrough".into()).into());
                }
                Bytecode::InvokeCompilerInternal(arity, selector_idx) => {
                    self.invoke_compiler_internal_at(callable, ip, arity, selector_idx)?;
                }
                // The fused pairs (cut 008). Each does its first half's work inline,
                // then steps `ip` past the dead `Invoke` the fusion left at `ip + 1`
                // and runs the identical send through `invoke_at`, keyed on that
                // dead instruction's cache/span slots — so the only difference from
                // the unfused pair is one dispatch not taken.
                //
                // The extra `ip` bump must happen BEFORE the send: `call_method`
                // pushes a frame, after which `frames.last_mut()` is the callee's,
                // and this frame's `ip` is the return address.
                Bytecode::InvokeLocal(slot, arity, selector_idx) => {
                    let local_idx = stack_offset + slot as usize;
                    if local_idx >= self.stack.len() {
                        return Err(RuntimeError::Internal(format!("Local variable slot {slot} out of bounds")).into());
                    }
                    let value = self.stack[local_idx];
                    self.stack.push(value);
                    self.frames.last_mut().unwrap().ip += 1;
                    self.invoke_at(callable, ip, arity, selector_idx, None)?;
                }
                Bytecode::InvokeConst(idx, arity, selector_idx) => {
                    let constant = callable.chunk.constants[idx as usize];
                    self.stack.push(constant);
                    self.frames.last_mut().unwrap().ip += 1;
                    self.invoke_at(callable, ip, arity, selector_idx, None)?;
                }
                Bytecode::GetUpvalue(idx) => {
                    let cell = self.heap.closure(closure_id).upvalues[idx as usize];
                    let value = match *self.heap.upvalue(cell) {
                        // Resolve against the owning fiber's stack: the live VM
                        // stack when that fiber is current, else its parked
                        // stack in the `FiberObject` (ADR-0030).
                        Upvalue::Open { fiber, slot } => {
                            if fiber == self.current {
                                self.stack[slot]
                            } else {
                                self.heap.fiber(fiber).stack[slot]
                            }
                        }
                        Upvalue::Closed(value) => value,
                    };
                    if value.is_uninitialized_binding() {
                        return Err(RuntimeError::UninitializedBinding {
                            name: "captured variable".into(),
                        }
                        .into());
                    }
                    let value = self.surface_absence(value);
                    self.stack.push(value);
                }
                Bytecode::GetUpvalueChecked(idx, name_idx) => {
                    let cell = self.heap.closure(closure_id).upvalues[idx as usize];
                    let value = match *self.heap.upvalue(cell) {
                        Upvalue::Open { fiber, slot } => {
                            if fiber == self.current {
                                self.stack[slot]
                            } else {
                                self.heap.fiber(fiber).stack[slot]
                            }
                        }
                        Upvalue::Closed(value) => value,
                    };
                    if value.is_uninitialized_binding() {
                        let name_val = callable.chunk.constants[name_idx as usize];
                        let name = name_val
                            .symbol_value()
                            .map(|s| self.resolve_symbol(s).to_string())
                            .unwrap_or_else(|| "captured variable".to_string());
                        return Err(RuntimeError::UninitializedBinding { name }.into());
                    }
                    let value = self.surface_absence(value);
                    self.stack.push(value);
                }
                Bytecode::SetUpvalue(idx) => {
                    // Assignment is an expression: leave the value on the stack.
                    let value = *self.stack.last().unwrap();
                    let cell = self.heap.closure(closure_id).upvalues[idx as usize];
                    match *self.heap.upvalue(cell) {
                        // Write through to the owning fiber's stack — live when
                        // that fiber is current, else its parked stack (ADR-0030).
                        Upvalue::Open { fiber, slot } => {
                            if fiber == self.current {
                                self.stack[slot] = value;
                            } else {
                                self.heap.fiber_mut(fiber).stack[slot] = value;
                            }
                        }
                        Upvalue::Closed(_) => *self.heap.upvalue_mut(cell) = Upvalue::Closed(value),
                    }
                }
                Bytecode::CloseUpvalue(slot) => {
                    // Promote any open upvalue at this frame slot (or above) to a
                    // heap-owned `Closed` copy before the slot is reclaimed.
                    self.close_upvalues_from(stack_offset + slot as usize);
                }
                Bytecode::Return => {
                    // A bare `return;` (no operand) or a method that produced no
                    // value yields `None`, not the private sentinel
                    // (values-and-absence.md; bare-`return`→`None` pre-authorized).
                    let return_value = self.stack.pop().unwrap_or(Value::nil());
                    let return_value = self.surface_absence(return_value);
                    let popped = self.frames.pop().unwrap();
                    crate::vm_counter!(self, frame.source_returns);
                    crate::vm_counter!(self, frame.generated_getter_returns, self.heap.generated_getters.contains_key(popped.closure));
                    crate::vm_counter!(
                        self,
                        frame.getter_shape_returns,
                        super::runtime_counters::component_body(&callable.chunk.code).is_some()
                    );
                    while self.rest_windows.last().is_some_and(|w| w.frame_generation == popped.generation) {
                        self.rest_windows.pop();
                    }
                    self.prune_bilateral_dispatch_world_owner();
                    // Close any upvalues that still alias this frame's window so
                    // escaping closures survive the frame's disappearance
                    // (ADR-0013). Must run before the stack is truncated.
                    self.close_upvalues_from(popped.stack_offset);
                    self.stack.truncate(popped.stack_offset);
                    let return_value = self.finalize_frame_return(&popped, return_value)?;

                    if self.control_stack.top().is_some_and(|c| c.callback_floor == self.frames.len()) {
                        match self.step_control_transfer(Transfer::Returned(return_value))? {
                            ControlStepOutcome::Continued => {
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Completed(val) => {
                                if self.frames.len() <= base_frames {
                                    return Ok(val);
                                }
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::Returned(val)) => {
                                if self.frames.len() <= base_frames {
                                    return Ok(val);
                                }
                                self.stack.push(val);
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::Raise(e)) => {
                                return Err(e.into());
                            }
                            ControlStepOutcome::Propagate(Transfer::NonLocalReturn { target, value }) => {
                                self.execute_non_local_return(target, value)?;
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::OperatorDecline { .. }) => {
                                return Err(RuntimeError::Internal("operator decline escaped its probe".into()).into());
                            }
                        }
                    }

                    if self.frames.len() <= base_frames {
                        return Ok(return_value);
                    }
                    self.stack.push(return_value);
                }
                Bytecode::ReturnNonLocal => {
                    // Non-local return: unwind to the block's home method
                    // activation, not just this block frame (ADR-0013,
                    // blocks.md §5). The whole unwind happens eagerly, here, in
                    // one shot — control cannot be handed back to the outer
                    // `run_until`/`block_call` Rust frames that sit between here
                    // and the home frame any other way than by mutating the
                    // shared `self.frames`/`self.stack` up front
                    // (U10-implementation-spec.md §2 point 2).
                    let token = self
                        .frames
                        .last()
                        .and_then(|frame| frame.home_frame_token)
                        .ok_or_else(|| RuntimeError::Internal("ReturnNonLocal in a frame with no home-frame token".to_string()))?;

                    // Locate the still-live home frame by (index, generation).
                    // A stale index or a generation mismatch means the home
                    // method already returned — raise `DeadFrameError` *before*
                    // touching any VM state, so a caught error leaves the stack
                    // consistent.
                    let is_live = self.frames.get(token.frame_index).is_some_and(|home| home.generation == token.generation);
                    if !is_live {
                        return Err(RuntimeError::DeadFrameError.into());
                    }

                    // The return value is already on the stack top (the compiler
                    // emits the expression, or `Bytecode::Nil` for a bare
                    // `return`); surface bare/absent to `None`, never the
                    // private sentinel — matching `Bytecode::Return`.
                    let return_value = self.stack.pop().unwrap_or(Value::nil());
                    let return_value = self.surface_absence(return_value);

                    if !self.control_stack.is_empty() {
                        match self.step_control_transfer(Transfer::NonLocalReturn {
                            target: token,
                            value: return_value,
                        })? {
                            ControlStepOutcome::Continued => {
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Completed(v) => {
                                if self.frames.len() <= base_frames {
                                    return Ok(v);
                                }
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::NonLocalReturn { target, value }) => {
                                self.execute_non_local_return(target, value)?;
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::Returned(v)) => {
                                if self.frames.len() <= base_frames {
                                    return Ok(v);
                                }
                                self.stack.push(v);
                                hoisted = None;
                                continue;
                            }
                            ControlStepOutcome::Propagate(Transfer::Raise(e)) => {
                                return Err(e.into());
                            }
                            ControlStepOutcome::Propagate(Transfer::OperatorDecline { .. }) => {
                                return Err(RuntimeError::Internal("operator decline escaped its probe".into()).into());
                            }
                        }
                    } else {
                        self.execute_non_local_return(token, return_value)?;
                        hoisted = None;
                        continue;
                    }
                }
                Bytecode::Jump(offset) => {
                    #[cfg(feature = "runtime-counters")]
                    self.runtime_counters.bilateral.success_jump(&callable.chunk, ip, offset);
                    self.apply_jump_offset(offset);
                }
                Bytecode::JumpIfFalse(offset) => {
                    let cond = self.pop()?;
                    match cond.as_bool() {
                        Some(true) => {}
                        Some(false) => self.apply_jump_offset(offset),
                        None => {
                            let found = cond.type_name();
                            return Err(RuntimeError::Type { expected: "Bool", found }.into());
                        }
                    }
                }
                // Pops the top of stack and, if it is immediate `None`, branches to `offset`.
                // Otherwise, falls through. Realizes the cursor-protocol
                // end-of-iteration test (ADR-0048 §2, iteration.md §2).
                Bytecode::JumpIfNone(offset) => {
                    let cursor = self.pop()?;
                    if cursor.is_none() {
                        self.apply_jump_offset(offset);
                    }
                }
                // Retired: no value is a decline sentinel any more. Native and
                // source refusals travel on the private control channel, and the
                // candidate invocation sites consume them directly. The opcode
                // remains decodable for existing artifacts until the V4 ABI
                // removes it; it never branches.
                Bytecode::JumpIfUnsupported(_) => {
                    crate::vm_counter!(self, bilateral.jump_if_unsupported);
                }
                Bytecode::Loop(offset) => self.apply_jump_offset(offset),
                Bytecode::GuardBool(offset) => {
                    let top = *self.stack.last().ok_or(RuntimeError::Internal("Stack underflow for GuardBool".to_string()))?;
                    let takes_fast_path = top.as_bool().is_some() && self.universe.bool_sacred_pristine;
                    if !takes_fast_path {
                        self.apply_jump_offset(offset);
                    }
                }
                Bytecode::GuardBlock(offset) => {
                    if !self.universe.block_sacred_pristine {
                        self.apply_jump_offset(offset);
                    }
                }
                Bytecode::GuardSymbol => {
                    let value = *self.stack.last().ok_or(RuntimeError::Internal("Stack underflow for GuardSymbol".to_string()))?;
                    if value.symbol_value().is_none() {
                        return Err(RuntimeError::Type {
                            expected: "Symbol product label",
                            found: value.type_name(),
                        }
                        .into());
                    }
                }
                Bytecode::GuardFieldKey => {
                    let value = *self
                        .stack
                        .last()
                        .ok_or(RuntimeError::Internal("Stack underflow for GuardFieldKey".to_string()))?;
                    crate::product::validate_field_key_value(self, value)?;
                }
                Bytecode::RecordLiteralCheckKey => {
                    let key_value = *self
                        .stack
                        .last()
                        .ok_or(RuntimeError::Internal("Stack underflow for RecordLiteralCheckKey".to_string()))?;
                    let builder = *self
                        .stack
                        .get(self.stack.len().saturating_sub(2))
                        .ok_or(RuntimeError::Internal("RecordLiteralCheckKey requires builder and key".to_string()))?;
                    let key = crate::product::value_to_field_key(self, key_value)?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("Record literal builder is not an object".into()).into());
                    };
                    let is_builder = matches!(self.heap.get(id), Object::RecordLiteralBuilder(_));
                    if !is_builder {
                        return Err(RuntimeError::Internal("Record literal builder has wrong object kind".into()).into());
                    }
                    if self.heap.record_literal_builder(id).contains_key(&key) {
                        return Err(RuntimeError::DuplicateProductLabel {
                            product: "Record field",
                            label: key.to_string(),
                        }
                        .into());
                    }
                }
                Bytecode::LoadTypeParameterClass(index) => {
                    let parameter = callable.chunk.executable_semantics.type_parameter_class_receiver(index).clone();
                    let environment_id = self
                        .frames
                        .last()
                        .map(|frame| frame.type_environment)
                        .unwrap_or(crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY);
                    let (static_value, runtime_type) = self
                        .runtime_type_environments
                        .get(environment_id)
                        .map(|environment| (environment.get_value(&parameter), environment.get(&parameter)))
                        .unwrap_or((None, None));
                    if let Some(static_value) = static_value {
                        let value =
                            crate::typing::descriptor_materialize::materialize_runtime_static_value(self, static_value).map_err(|error| match error {
                                crate::typing::descriptor_materialize::MaterializeError::Runtime(error) => error,
                                error => RuntimeError::Internal(format!("static value materialization failed: {error:?}")),
                            })?;
                        self.stack.push(value);
                    } else {
                        let runtime_type = runtime_type.ok_or_else(|| RuntimeError::Internal(format!("no active runtime binding for {parameter:?}")))?;
                        let class = crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, runtime_type)
                            .ok_or_else(|| RuntimeError::Internal(format!("runtime type binding for {parameter:?} has no nominal class object")))?;
                        self.stack.push(crate::value::Value::obj(class));
                    }
                }
                Bytecode::LoadCallKeySelector(index) => {
                    let parameter = callable.chunk.executable_semantics.type_parameter_class_receiver(index).clone();
                    let selector = self.call_key_selector_binding(&parameter)?;
                    let value = self.selector_value(selector)?;
                    self.stack.push(value);
                }
                Bytecode::NewArgumentPack => {
                    let id = self.heap.alloc(Object::PackBuilder(Box::new(crate::heap::ArgumentPackBuilderObject::new())));
                    self.stack.push(Value::obj(id));
                }
                Bytecode::NewTuplePack => {
                    let id = self
                        .heap
                        .alloc(Object::PackBuilder(Box::new(crate::heap::ArgumentPackBuilderObject::new_tuple())));
                    self.stack.push(Value::obj(id));
                }
                Bytecode::InvokeIntrinsic { spec, arity } => {
                    let intrinsic_spec = callable.chunk.executable_semantics.console_intrinsic(spec).clone();
                    crate::vm::console_intrinsic::execute_console_intrinsic(self, &intrinsic_spec, usize::from(arity))?;
                }
                Bytecode::InvokeIntrinsicPack { spec } => {
                    let intrinsic_spec = callable.chunk.executable_semantics.console_intrinsic(spec).clone();
                    crate::vm::console_intrinsic::execute_console_intrinsic_pack(self, &intrinsic_spec)?;
                }
                Bytecode::PackPushPositional => {
                    let builder = self.pop()?;
                    let value = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    self.heap.pack_builder_mut(id).push_positional(value);
                }
                Bytecode::PackReserveStaticLabel(index) => {
                    let builder = self.pop()?;
                    let label = callable.chunk.constants[index as usize].as_symbol().map_err(RuntimeError::Internal)?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    let kind = self.heap.pack_builder(id).kind();
                    self.heap
                        .pack_builder_mut(id)
                        .reserve_label(label)
                        .map_err(|error| self.pack_builder_error(kind, error))?;
                }
                Bytecode::PackReserveComputedLabel => {
                    let builder = self.pop()?;
                    let label = self.pop()?;
                    let Some(label) = label.symbol_value() else {
                        return Err(RuntimeError::ComputedLabelNotSymbol { found: label.type_name() }.into());
                    };
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    let kind = self.heap.pack_builder(id).kind();
                    self.heap
                        .pack_builder_mut(id)
                        .reserve_label(label)
                        .map_err(|error| self.pack_builder_error(kind, error))?;
                }
                Bytecode::PackFillReservedLabel => {
                    let builder = self.pop()?;
                    let value = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    self.heap
                        .pack_builder_mut(id)
                        .fill_reserved(value)
                        .map_err(|error| RuntimeError::Internal(format!("invalid pack reservation state: {error:?}")))?;
                }
                opcode @ (Bytecode::PackExpandLabels | Bytecode::PackExpandComplete) => {
                    let complete = matches!(opcode, Bytecode::PackExpandComplete);
                    let builder = self.pop()?;
                    let operand = self.pop()?;
                    let Some(builder) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    let retained_source = (complete && self.tuple_view_value(operand).is_some()).then(|| {
                        let pack = self.heap.pack_builder(builder);
                        crate::heap::CompleteTupleSource {
                            value: operand,
                            positional_start: pack.positionals().len(),
                            labeled_start: pack.labels().len(),
                        }
                    });
                    let entries = if complete {
                        if operand.is_unit() || operand.is_empty_pack() {
                            Vec::new()
                        } else if let Some(view) = self.tuple_view_value(operand) {
                            view.labeled_entries()
                        } else if let Some(id) = operand.as_obj() {
                            if self.heap.as_metadata_tuple(id).is_some() {
                                Vec::new()
                            } else if matches!(self.heap.get(id), Object::Tuple(_) | Object::TupleSlice(_)) {
                                self.snapshot_labeled_lane(operand)?
                            } else {
                                return Err(RuntimeError::InvalidStarStarStarOperand { found: operand.type_name() }.into());
                            }
                        } else {
                            return Err(RuntimeError::InvalidStarStarStarOperand { found: operand.type_name() }.into());
                        }
                    } else {
                        self.snapshot_labeled_lane(operand)?
                    };
                    let kind = self.heap.pack_builder(builder).kind();
                    for (label, value) in entries {
                        self.heap
                            .pack_builder_mut(builder)
                            .append_labeled(label, value)
                            .map_err(|error| self.pack_builder_error(kind, error))?;
                    }
                    if complete {
                        if let Some(view) = self.tuple_view_value(operand) {
                            for value in view.positionals() {
                                self.heap.pack_builder_mut(builder).push_positional(value);
                            }
                        } else if let Some(id) = operand.as_obj()
                            && self.heap.is_tuple_like(id)
                        {
                            let values = if self.heap.as_metadata_tuple(id).is_some() {
                                crate::typing::descriptor_materialize::materialize_metadata_tuple_all(self, id)?
                            } else {
                                self.tuple_view(id)
                                    .ok_or_else(|| RuntimeError::Internal("Tuple descriptor is unavailable".into()))?
                                    .positionals()
                            };
                            for value in values {
                                self.heap.pack_builder_mut(builder).push_positional(value);
                            }
                        }
                    }
                    if let Some(source) = retained_source {
                        self.heap.pack_builder_mut(builder).retain_complete_tuple_source(source);
                    }
                }
                Bytecode::PackTryExpandTuplePositionals | Bytecode::ListTryExpandTuplePositionals | Bytecode::ArrayTryExpandTuplePositionals => {
                    let target = self.pop()?;
                    let source = self.pop()?;
                    if self.try_append_tuple_positionals(source, target)? {
                        self.stack.push(TRUE);
                    } else {
                        self.stack.push(FALSE);
                    }
                }
                Bytecode::FinishTuplePack => {
                    let builder = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    let kind = self.heap.pack_builder(id).kind();
                    if kind != crate::heap::PackBuilderKind::Tuple {
                        return Err(RuntimeError::Internal("FinishTuplePack requires a Tuple pack builder".into()).into());
                    }
                    let completed = self
                        .heap
                        .pack_builder_mut(id)
                        .complete()
                        .map_err(|error| self.pack_builder_error(kind, error))?;
                    let tuple = crate::product::finish_tuple_from_completed(self, completed)
                        .map_err(|error| crate::product::runtime_error(self, "Tuple label", error))?;
                    self.stack.push(tuple);
                }
                Bytecode::ObserveSite(site_id) => {
                    let value = *self.stack.last().ok_or_else(|| RuntimeError::Internal("ObserveSite stack underflow".into()))?;
                    let mut observer = self
                        .expectation_observer
                        .take()
                        .ok_or_else(|| RuntimeError::Internal("ObserveSite executed without active ExpectationObserver".into()))?;
                    observer.observe(self, site_id, value);
                    self.expectation_observer = Some(observer);
                }
                Bytecode::FinishPack => {
                    let builder = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    if self.heap.pack_builder(id).has_pending() {
                        return Err(RuntimeError::Internal("unfinished pack label at pack finish".into()).into());
                    }
                    let (positionals, labels, values) = self.heap.pack_builder_mut(id).take_parts();
                    let labeled = labels.into_iter().zip(values).collect();
                    let pack =
                        crate::product::finish_pack(self, positionals, labeled).map_err(|error| crate::product::runtime_error(self, "Pack label", error))?;
                    self.stack.push(pack);
                }
                Bytecode::InvokePack { base_name, kind, access } => {
                    let builder = self.pop()?;
                    let receiver_idx = self
                        .stack
                        .len()
                        .checked_sub(1)
                        .ok_or(RuntimeError::Internal("missing dynamic send receiver".into()))?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    let builder_kind = self.heap.pack_builder(id).kind();
                    let completed = self
                        .heap
                        .pack_builder_mut(id)
                        .complete()
                        .map_err(|error| self.pack_builder_error(builder_kind, error))?;
                    let pos_len = completed.positionals.len();
                    let arity = pos_len + completed.labeled_values.len();
                    if arity > u8::MAX as usize {
                        return Err(RuntimeError::SendArityExceedsLimit {
                            found: arity,
                            limit: u8::MAX as usize,
                        }
                        .into());
                    }
                    let base = callable.chunk.constants[base_name as usize].as_symbol().map_err(RuntimeError::Internal)?;
                    let labels_small = crate::method::SmallLabelSlice::from_slice(&completed.labels);
                    let cache_key = crate::vm::DynamicSelectorKey {
                        base,
                        kind,
                        positionals: pos_len as u16,
                        labels: labels_small.clone(),
                    };
                    let selector = if let Some(&cached) = self.dynamic_selector_cache.get(&cache_key) {
                        crate::vm_counter!(self, tuple.dynamic_selector_cache_hits);
                        cached
                    } else {
                        crate::vm_counter!(self, tuple.dynamic_selector_cache_misses);
                        let encoded = self.dynamic_pack_selector(base, kind, pos_len, &completed.labels)?;
                        if self.dynamic_selector_cache.len() >= 2048 {
                            self.dynamic_selector_cache.clear();
                        }
                        self.dynamic_selector_cache.insert(cache_key, encoded);
                        encoded
                    };
                    let layout = match kind {
                        crate::bytecode::PackSendKind::Method | crate::bytecode::PackSendKind::SubscriptGet => {
                            InvocationLayout::ordinary(pos_len, labels_small)
                        }
                        crate::bytecode::PackSendKind::SubscriptSet => InvocationLayout::setter(pos_len.saturating_sub(1), labels_small),
                    };
                    self.stack.extend(completed.positionals);
                    self.stack.extend(completed.labeled_values);
                    let range = callable.chunk.span_at(ip);
                    if access == PackAccess::CompilerInternal {
                        self.compiler_internal_dispatch_depth += 1;
                    }
                    let send_site = callable.chunk.dispatch_send_site_at(ip);
                    if let Some(recipe) = callable.chunk.resolved_call_environment_at(ip).cloned() {
                        // No environment may be applied through a subscript,
                        // compiler-internal send, Family or DNU gateway.
                        if kind != PackSendKind::Method || access != PackAccess::Ordinary {
                            return Err(RuntimeError::Internal("invalid checked pack invocation kind or access".into()).into());
                        }
                        let depth = self.temp_root_depth();
                        if let Some(source) = completed.complete_tuple_source {
                            self.push_temp_root(source.value);
                        }
                        let result = self.invoke_checked_module_rest_pack(
                            receiver_idx,
                            selector,
                            base,
                            layout,
                            range,
                            &recipe,
                            send_site,
                            completed.complete_tuple_source,
                        );
                        self.truncate_temp_roots(depth);
                        result?;
                        continue;
                    }
                    let result = if let Some(source) = completed.complete_tuple_source.filter(|_| matches!(kind, PackSendKind::Method)) {
                        let depth = self.temp_root_depth();
                        self.push_temp_root(source.value);
                        let capture = self.capture_dispatch_world();
                        let result = self.dispatch_shape_at_as_in_world_with_tuple_source(
                            receiver_idx,
                            selector,
                            layout,
                            range,
                            self.current_caller_authority(),
                            send_site,
                            capture,
                            Some(source),
                        );
                        self.truncate_temp_roots(depth);
                        result
                    } else {
                        self.dispatch_selector_window_as_at_site(receiver_idx, selector, layout, range, self.current_caller_authority(), send_site)
                    };
                    if access == PackAccess::CompilerInternal {
                        self.compiler_internal_dispatch_depth -= 1;
                    }
                    result?;
                }
                Bytecode::InvokeSubscriptSetPack { base_name, access } => {
                    let rhs = self.pop()?;
                    let builder = self.pop()?;
                    let receiver_idx = self
                        .stack
                        .len()
                        .checked_sub(1)
                        .ok_or(RuntimeError::Internal("missing dynamic subscript setter receiver".into()))?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    if self.heap.pack_builder(id).has_pending() {
                        return Err(RuntimeError::Internal("unfinished pack label at dynamic subscript setter".into()).into());
                    }
                    let (positionals, labels, values) = self.heap.pack_builder_mut(id).take_parts();
                    let index_arity = positionals.len() + values.len();
                    let arity = index_arity + 1;
                    if arity > u8::MAX as usize {
                        return Err(RuntimeError::SendArityExceedsLimit {
                            found: arity,
                            limit: u8::MAX as usize,
                        }
                        .into());
                    }
                    let base = callable.chunk.constants[base_name as usize].as_symbol().map_err(RuntimeError::Internal)?;
                    let selector = self.dynamic_pack_selector(base, PackSendKind::SubscriptSet, positionals.len(), &labels)?;
                    self.stack.extend(positionals);
                    self.stack.extend(values);
                    self.stack.push(rhs);
                    let range = callable.chunk.span_at(ip);
                    if access == PackAccess::CompilerInternal {
                        self.compiler_internal_dispatch_depth += 1;
                    }
                    let send_site = callable.chunk.dispatch_send_site_at(ip);
                    let result = self.invoke_dynamic_selector(receiver_idx, selector, arity, range, send_site);
                    if access == PackAccess::CompilerInternal {
                        self.compiler_internal_dispatch_depth -= 1;
                    }
                    result?;
                }
                Bytecode::SuperSendPack { base_name } => {
                    let anchor = self
                        .heap
                        .closure(closure_id)
                        .super_anchor
                        .ok_or_else(|| RuntimeError::Internal("dynamic super send missing closure anchor".into()))?;
                    let builder = self.pop()?;
                    let receiver_idx = self
                        .stack
                        .len()
                        .checked_sub(1)
                        .ok_or(RuntimeError::Internal("missing dynamic super receiver".into()))?;
                    let receiver = self.unwrap_existential(self.stack[receiver_idx]);
                    self.stack[receiver_idx] = receiver;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("pack builder is not an object".into()).into());
                    };
                    if self.heap.pack_builder(id).has_pending() {
                        return Err(RuntimeError::Internal("unfinished pack label at dynamic super send".into()).into());
                    }
                    let (positionals, labels, values) = self.heap.pack_builder_mut(id).take_parts();
                    let arity = positionals.len() + values.len();
                    if arity > u8::MAX as usize {
                        return Err(RuntimeError::SendArityExceedsLimit {
                            found: arity,
                            limit: u8::MAX as usize,
                        }
                        .into());
                    }
                    let base = callable.chunk.constants[base_name as usize].as_symbol().map_err(RuntimeError::Internal)?;
                    let selector = self.dynamic_pack_selector(base, PackSendKind::Method, positionals.len(), &labels)?;
                    self.stack.extend(positionals);
                    self.stack.extend(values);
                    let parent = self.heap.class(anchor).superclass;
                    let range = callable.chunk.span_at(ip);
                    // Pack expansion and selector synthesis are complete before
                    // capture. Resolution from here through terminal dNU uses
                    // exactly one immutable dispatch world.
                    let dispatch_world = self.capture_dispatch_world();
                    let caller_authority = self.current_caller_authority();
                    let send_site = callable.chunk.dispatch_send_site_at(ip);
                    let exact = parent.and_then(|class| dispatch_world.world().lookup_method(&self.heap, class, selector));
                    if let Some(binding) = exact {
                        let method = match self.resolve_world_binding_method(&binding, arity, caller_authority)? {
                            super::send::WorldBindingResolution::Selected(method) => method,
                            super::send::WorldBindingResolution::Consumed => continue,
                        };
                        let foreign_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
                        let frames_before = self.frames.len();
                        self.call_method_with_selector_as_and_environments_at_site(
                            &receiver,
                            method,
                            arity,
                            selector,
                            None,
                            range,
                            caller_authority,
                            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
                            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                            send_site,
                        )?;
                        if self.frames.len() > frames_before {
                            self.frames.last_mut().unwrap().foreign_receiver_guard = foreign_guard;
                        }
                    } else {
                        let (name, slots, kind) = decode_selector(self.resolve_symbol(selector));
                        let positional_count = slots.iter().filter(|slot| slot.is_none()).count();
                        let labels = slots
                            .iter()
                            .filter_map(|slot| slot.as_ref())
                            .map(|label| self.interner.intern(label))
                            .collect::<Vec<_>>();
                        let rest = if matches!(kind, SignatureKind::Method(_)) {
                            let base = self.interner.intern(&name);
                            parent
                                .and_then(|class| dispatch_world.world().lookup_rest_method(&self.heap, class, base))
                                .filter(|binding| {
                                    InvocationLayout::validate_signature_shape(&self.heap.method(binding.head()).signature, positional_count, &labels, false)
                                        .is_ok()
                                })
                        } else {
                            None
                        };
                        if let Some(binding) = rest {
                            let foreign_guard = self.frames.last().and_then(|frame| frame.foreign_receiver_guard);
                            let frames_before = self.frames.len();
                            self.activate_rest_world_binding_as_at_site(
                                &receiver,
                                &binding,
                                receiver_idx,
                                positional_count,
                                &labels,
                                selector,
                                range,
                                caller_authority,
                                send_site,
                            )?;
                            if self.frames.len() > frames_before {
                                self.frames.last_mut().unwrap().foreign_receiver_guard = foreign_guard;
                            }
                        } else {
                            self.forward_does_not_understand_with_site_in_world(receiver_idx, selector, range, caller_authority, send_site, &dispatch_world)?;
                        }
                    }
                }
                Bytecode::BuildTuple { positional, labeled } => {
                    let mut entries = Vec::with_capacity(labeled as usize);
                    for _ in 0..labeled {
                        let value = self.pop()?;
                        let label = self.pop()?;
                        let Some(label) = label.symbol_value() else {
                            return Err(RuntimeError::Type {
                                expected: "Symbol tuple label",
                                found: label.type_name(),
                            }
                            .into());
                        };
                        entries.push((label, value));
                    }
                    entries.reverse();
                    let mut positionals = Vec::with_capacity(positional as usize);
                    for _ in 0..positional {
                        positionals.push(self.pop()?);
                    }
                    positionals.reverse();
                    let product =
                        crate::product::finish_tuple(self, positionals, entries).map_err(|error| crate::product::runtime_error(self, "Tuple label", error))?;
                    self.stack.push(product);
                }
                Bytecode::BuildPack { positional, labeled } => {
                    let mut entries = Vec::with_capacity(labeled as usize);
                    for _ in 0..labeled {
                        let value = self.pop()?;
                        let label = self.pop()?;
                        let Some(label) = label.symbol_value() else {
                            return Err(RuntimeError::Type {
                                expected: "Symbol pack label",
                                found: label.type_name(),
                            }
                            .into());
                        };
                        entries.push((label, value));
                    }
                    entries.reverse();
                    let mut positionals = Vec::with_capacity(positional as usize);
                    for _ in 0..positional {
                        positionals.push(self.pop()?);
                    }
                    positionals.reverse();
                    let product =
                        crate::product::finish_pack(self, positionals, entries).map_err(|error| crate::product::runtime_error(self, "Pack label", error))?;
                    self.stack.push(product);
                }
                Bytecode::BuildRecord { fields } => {
                    let mut entries = Vec::with_capacity(fields as usize);
                    for _ in 0..fields {
                        let value = self.pop()?;
                        let key_value = self.pop()?;
                        let key = crate::product::value_to_field_key(self, key_value)?;
                        entries.push((key, value));
                    }
                    entries.reverse();
                    let product = crate::product::finish_record(self, entries).map_err(|error| crate::product::runtime_error(self, "Record field", error))?;
                    self.stack.push(product);
                }
                Bytecode::BuildStaticTuple { spec } => {
                    let spec = callable.chunk.executable_semantics.anonymous_product_spec(spec);
                    let count = match &spec.kind {
                        crate::modules::semantic_lowering::AnonymousProductConstructionKind::Tuple { positional_len, labels } => {
                            usize::try_from(*positional_len).unwrap_or(usize::MAX).saturating_add(labels.len())
                        }
                        _ => return Err(RuntimeError::Internal("Tuple bytecode carried a Record construction spec".into()).into()),
                    };
                    let base = self
                        .stack
                        .len()
                        .checked_sub(count)
                        .ok_or_else(|| RuntimeError::Internal("BuildStaticTuple stack underflow".into()))?;
                    let product =
                        crate::product::finish_tuple_from_spec_stack(self, spec, base).map_err(|error| crate::product::runtime_error(self, "Tuple", error))?;
                    self.stack.push(product);
                }
                Bytecode::BuildStaticRecord { spec } => {
                    let spec = callable.chunk.executable_semantics.anonymous_product_spec(spec);
                    let count = match &spec.kind {
                        crate::modules::semantic_lowering::AnonymousProductConstructionKind::Record { logical_keys, .. } => logical_keys.len(),
                        _ => return Err(RuntimeError::Internal("Record bytecode carried a Tuple construction spec".into()).into()),
                    };
                    let mut values = Vec::with_capacity(count);
                    for _ in 0..count {
                        values.push(self.pop()?);
                    }
                    values.reverse();
                    let product =
                        crate::product::finish_record_from_spec(self, spec, values).map_err(|error| crate::product::runtime_error(self, "Record", error))?;
                    self.stack.push(product);
                }
                Bytecode::BuildStaticPack { spec } => {
                    let spec = callable.chunk.executable_semantics.anonymous_product_spec(spec);
                    let count = match &spec.kind {
                        crate::modules::semantic_lowering::AnonymousProductConstructionKind::Pack { positional_len, labels } => {
                            usize::try_from(*positional_len).unwrap_or(usize::MAX).saturating_add(labels.len())
                        }
                        _ => return Err(RuntimeError::Internal("Pack bytecode carried a non-Pack construction spec".into()).into()),
                    };
                    let mut values = Vec::with_capacity(count);
                    for _ in 0..count {
                        values.push(self.pop()?);
                    }
                    values.reverse();
                    let product =
                        crate::product::finish_pack_from_spec(self, spec, values).map_err(|error| crate::product::runtime_error(self, "Pack", error))?;
                    self.stack.push(product);
                }
                Bytecode::NewRecordLiteralBuilder => {
                    let id = self.heap.alloc_record_literal_builder();
                    self.stack.push(Value::obj(id));
                }
                Bytecode::RecordLiteralAppend => {
                    let value = self.pop()?;
                    let key_value = self.pop()?;
                    let key = crate::product::value_to_field_key(self, key_value)?;
                    let builder = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("Record literal builder is not an object".into()).into());
                    };
                    if !matches!(self.heap.get(id), Object::RecordLiteralBuilder(_)) {
                        return Err(RuntimeError::Internal("Record literal builder has wrong object kind".into()).into());
                    }
                    self.heap.record_literal_builder_mut(id).append(key, value);
                }
                Bytecode::RecordLiteralExpandLabels => {
                    let source = self.pop()?;
                    let builder = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("Record literal builder is not an object".into()).into());
                    };
                    if !matches!(self.heap.get(id), Object::RecordLiteralBuilder(_)) {
                        return Err(RuntimeError::Internal("Record literal builder has wrong object kind".into()).into());
                    }
                    for (key, value) in self.snapshot_record_fields(source)? {
                        if self.heap.record_literal_builder(id).contains_key(&key) {
                            return Err(RuntimeError::DuplicateProductLabel {
                                product: "Record field",
                                label: key.to_string(),
                            }
                            .into());
                        }
                        self.heap.record_literal_builder_mut(id).append(key, value);
                    }
                }
                Bytecode::FinishRecordLiteral => {
                    let builder = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("Record literal builder is not an object".into()).into());
                    };
                    if !matches!(self.heap.get(id), Object::RecordLiteralBuilder(_)) {
                        return Err(RuntimeError::Internal("Record literal builder has wrong object kind".into()).into());
                    }
                    let entries = self.heap.record_literal_builder_mut(id).take_entries();
                    let product = crate::product::finish_record(self, entries).map_err(|error| crate::product::runtime_error(self, "Record field", error))?;
                    self.stack.push(product);
                }
                Bytecode::BeginMapLiteral => self.stack.push(Value::obj(self.heap.alloc_map())),
                Bytecode::MapLiteralInsertUnique => {
                    let value = self.pop()?;
                    let key = self.pop()?;
                    let builder_slot = self
                        .stack
                        .len()
                        .checked_sub(1)
                        .ok_or(RuntimeError::Internal("Stack underflow for MapLiteralInsertUnique".to_string()))?;
                    let map = self.stack[builder_slot];
                    if !map.as_obj().is_some_and(|id| matches!(self.heap.get(id), crate::heap::Object::Map(_))) {
                        return Err(RuntimeError::Internal("Map literal builder is not a Map".to_string()).into());
                    }
                    self.stack[builder_slot] = crate::primitive::map::map_literal_insert_unique(self, map, key, value)?;
                }
                Bytecode::MapLiteralExpandLabels => {
                    let source = self.pop()?;
                    let builder_slot = self
                        .stack
                        .len()
                        .checked_sub(1)
                        .ok_or(RuntimeError::Internal("Stack underflow for MapLiteralExpandLabels".into()))?;
                    let map = self.stack[builder_slot];
                    if !map.as_obj().is_some_and(|id| matches!(self.heap.get(id), Object::Map(_))) {
                        return Err(RuntimeError::Internal("Map literal builder is not a Map".into()).into());
                    }
                    let entries = self.snapshot_labeled_lane(source)?;
                    let count = entries.len();
                    for (label, value) in entries.into_iter().rev() {
                        self.stack.push(Value::symbol(label));
                        self.stack.push(value);
                    }
                    for _ in 0..count {
                        let value = self.pop()?;
                        let key = self.pop()?;
                        let current = self.stack[builder_slot];
                        self.stack[builder_slot] = crate::primitive::map::map_literal_insert_unique(self, current, key, value)?;
                    }
                }
                Bytecode::FinishMapLiteral => {}
                Bytecode::BeginArrayLiteral | Bytecode::BeginVectorLiteral => self.stack.push(Value::obj(self.heap.alloc_array_literal_builder())),
                Bytecode::ArrayLiteralAppend => {
                    let value = self.pop()?;
                    let builder = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("Array literal builder is not an object".to_string()).into());
                    };
                    if !matches!(self.heap.get(id), Object::ArrayLiteralBuilder(_)) {
                        return Err(RuntimeError::Internal("Array literal builder is not an ArrayLiteralBuilder".to_string()).into());
                    }
                    self.heap.array_literal_builder_mut(id).push(value);
                    self.stack.push(builder);
                }
                Bytecode::FinishArrayLiteral => {
                    let builder = self.pop()?;
                    let Some(id) = builder.as_obj() else {
                        return Err(RuntimeError::Internal("Array literal builder is not an object".to_string()).into());
                    };
                    if self.heap.as_array_literal_builder(id).is_none() {
                        return Err(RuntimeError::Internal("Array literal builder is not an ArrayLiteralBuilder".to_string()).into());
                    }
                    let elements = self.heap.array_literal_builder_mut(id).take_elements();
                    *self.heap.get_mut(id) = Object::Array(crate::heap::ArrayObject::from_vec(elements));
                    self.stack.push(builder);
                }
                Bytecode::VectorExpandExactPositionals { vector, expected } => {
                    let source = self.pop()?;
                    let builder = self.pop()?;
                    let id = builder
                        .as_obj()
                        .ok_or_else(|| RuntimeError::Internal("Vector builder is not an object".into()))?;
                    let values = if vector {
                        let source_id = source
                            .as_obj()
                            .ok_or_else(|| RuntimeError::Internal("exact Vector spread is not an object".into()))?;
                        self.heap
                            .as_vector(source_id)
                            .ok_or_else(|| RuntimeError::Internal("exact Vector spread has incorrect native storage".into()))?
                            .elements()
                            .to_vec()
                    } else {
                        self.positional_lane(source)
                            .ok_or_else(|| RuntimeError::NonIterableStarOperand { found: source.type_name() })?
                    };
                    if values.len() != expected as usize || self.heap.as_array_literal_builder(id).is_none() {
                        return Err(RuntimeError::Internal("proved Vector spread cardinality differs from runtime storage".into()).into());
                    }
                    for value in values {
                        self.heap.array_literal_builder_mut(id).push(value);
                    }
                    self.stack.push(builder);
                }
                Bytecode::FinishVectorLiteral(expected) => {
                    let builder = self.pop()?;
                    let id = builder
                        .as_obj()
                        .ok_or_else(|| RuntimeError::Internal("Vector builder is not an object".into()))?;
                    if self
                        .heap
                        .as_array_literal_builder(id)
                        .is_none_or(|builder| builder.elements().len() != expected as usize)
                    {
                        return Err(RuntimeError::Internal("proved Vector extent differs from constructed storage".into()).into());
                    }
                    let elements = self.heap.array_literal_builder_mut(id).take_elements();
                    *self.heap.get_mut(id) = Object::Vector(crate::heap::VectorObject::new(elements.into_boxed_slice()));
                    self.stack.push(builder);
                }
                Bytecode::BeginListLiteral => self.stack.push(Value::obj(self.heap.alloc_list(Vec::new()))),
                Bytecode::ListLiteralAppend => {
                    let value = self.pop()?;
                    let list = self.pop()?;
                    let Some(id) = list.as_obj() else {
                        return Err(RuntimeError::Internal("List literal builder is not an object".to_string()).into());
                    };
                    if !matches!(self.heap.get(id), Object::List(_)) {
                        return Err(RuntimeError::Internal("List literal builder is not a List".to_string()).into());
                    }
                    self.heap.list_mut(id).push(value);
                    self.stack.push(list);
                }
                Bytecode::FinishListLiteral => {
                    let list = *self
                        .stack
                        .last()
                        .ok_or(RuntimeError::Internal("Stack underflow for FinishListLiteral".to_string()))?;
                    let Some(id) = list.as_obj() else {
                        return Err(RuntimeError::Internal("List literal builder is not an object".to_string()).into());
                    };
                    if !matches!(self.heap.get(id), Object::List(_)) {
                        return Err(RuntimeError::Internal("List literal builder is not a List".to_string()).into());
                    }
                }
                Bytecode::BeginSetLiteral => self.stack.push(Value::obj(self.heap.alloc_set())),
                Bytecode::SetLiteralAdd => {
                    let value = self.pop()?;
                    let builder_slot = self
                        .stack
                        .len()
                        .checked_sub(1)
                        .ok_or(RuntimeError::Internal("Stack underflow for SetLiteralAdd".to_string()))?;
                    let set = self.stack[builder_slot];
                    if !set.as_obj().is_some_and(|id| matches!(self.heap.get(id), crate::heap::Object::Set(_))) {
                        return Err(RuntimeError::Internal("Set literal builder is not a Set".to_string()).into());
                    }
                    self.stack[builder_slot] = crate::primitive::set::set_literal_add(self, set, value)?;
                }
                Bytecode::FinishSetLiteral => {}
                Bytecode::BuildRange {
                    has_lower,
                    has_upper,
                    upper_inclusive,
                } => {
                    let upper = if has_upper { Some(self.pop()?) } else { None };
                    let lower = if has_lower { Some(self.pop()?) } else { None };
                    let range = self.heap.alloc_range(lower, upper, upper_inclusive);
                    self.stack.push(Value::obj(range));
                }
                Bytecode::BuildArray(count) | Bytecode::BuildFrozenArray(count) => {
                    let mut elements = Vec::with_capacity(count as usize);
                    for _ in 0..count {
                        elements.push(self.pop()?);
                    }
                    elements.reverse();
                    let array = match opcode {
                        Bytecode::BuildFrozenArray(_) => self.heap.alloc(Object::Array(crate::heap::ArrayObject::from_vec_frozen(elements))),
                        _ => self.heap.alloc_array(elements),
                    };
                    self.stack.push(Value::obj(array));
                }
                Bytecode::CopyVector => {
                    let source = self.pop()?;
                    let source_id = source
                        .as_obj()
                        .ok_or_else(|| RuntimeError::Internal("proved Vector identity source is not an object".into()))?;
                    let elements = self
                        .heap
                        .as_vector(source_id)
                        .ok_or_else(|| RuntimeError::Internal("proved Vector identity source has incorrect native storage".into()))?
                        .elements()
                        .to_vec();
                    let vector = self.heap.alloc_vector(elements);
                    self.stack.push(Value::obj(vector));
                }
                Bytecode::RouteArm { rank, arm_count, slots } => {
                    let method = self
                        .stack
                        .last()
                        .and_then(|value| value.as_obj())
                        .filter(|id| matches!(self.heap.get(*id), Object::Method(_)))
                        .ok_or_else(|| RuntimeError::Internal("typed route arm operand is not a method".into()))?;
                    let expected = match self.heap.method(method).route.as_deref() {
                        Some(crate::method::MethodRoute::Arm(arm)) if arm.rank == rank && arm.arm_count == arm_count && arm.expected_slots == slots => {
                            arm.expected.clone()
                        }
                        _ => None,
                    };
                    self.heap.method_mut(method).route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
                        rank,
                        arm_count,
                        expected_slots: slots,
                        slots: Vec::with_capacity(usize::from(slots)),
                        expected,
                    })));
                }
                Bytecode::RouteArmSlot { slot, count } => {
                    let mut classes = Vec::with_capacity(usize::from(count));
                    for _ in 0..count {
                        let class = self
                            .pop()?
                            .as_obj()
                            .filter(|id| self.heap.as_class(*id).is_some())
                            .ok_or_else(|| RuntimeError::Internal("typed route predicate operand is not a class".into()))?;
                        classes.push(class);
                    }
                    classes.reverse();
                    let method = self
                        .pop()?
                        .as_obj()
                        .filter(|id| matches!(self.heap.get(*id), Object::Method(_)))
                        .ok_or_else(|| RuntimeError::Internal("typed route predicate target is not a method".into()))?;
                    let mut completed_holder: Option<crate::heap::ClassId> = None;
                    match self.heap.method_mut(method).route.as_deref_mut() {
                        Some(crate::method::MethodRoute::Arm(arm)) => {
                            arm.slots.retain(|(existing, _)| *existing != slot);
                            let predicate = if classes.is_empty() {
                                crate::method::RuntimeRoutePredicate::Always
                            } else {
                                let first = classes.remove(0);
                                crate::method::RuntimeRoutePredicate::NominalAnyOf {
                                    first,
                                    rest: classes.into_boxed_slice(),
                                }
                            };
                            arm.slots.push((slot, predicate));
                            if arm.is_complete() {
                                completed_holder = self.heap.method(method).holder;
                            }
                        }
                        _ => return Err(RuntimeError::Internal("typed route predicate target is not a route arm".into()).into()),
                    }
                    if let Some(holder) = completed_holder {
                        self.publish_dispatch_class(holder);
                    }
                }
                Bytecode::TypeTestClasses { count, negated } => {
                    let mut classes = Vec::with_capacity(count as usize);
                    for _ in 0..count {
                        let class = self
                            .pop()?
                            .as_obj()
                            .filter(|id| self.heap.as_class(*id).is_some())
                            .ok_or_else(|| RuntimeError::Internal("type-test class operand is not a class".into()))?;
                        classes.push(class);
                    }
                    let subject = self.pop()?;
                    let matched = classes
                        .iter()
                        .any(|class| crate::typing::membership::value_in_class_ancestry(self, subject, *class));
                    self.stack.push(if matched != negated { TRUE } else { FALSE });
                }
                Bytecode::TypeTestReified { index, negated } => {
                    let subject = self.pop()?;
                    let spec = callable
                        .chunk
                        .executable_semantics
                        .type_tests
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing reified type-test target".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("type test has no frame".into()))?
                        .type_environment;
                    let matched = crate::typing::membership::value_satisfies_reified(self, subject, &spec, environment)?;
                    self.stack.push(if matched != negated { TRUE } else { FALSE });
                }
                Bytecode::TypeTestRuntime { index, negated } => {
                    let carrier = self.pop()?;
                    let subject = self.pop()?;
                    let spec = callable
                        .chunk
                        .executable_semantics
                        .runtime_test_carriers
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing runtime type-test carrier spec".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("runtime type test has no frame".into()))?
                        .type_environment;
                    let matched = crate::typing::membership::value_admits_carrier(self, carrier, subject, &spec, environment)?;
                    self.stack.push(if matched != negated { TRUE } else { FALSE });
                }
                Bytecode::RuntimeTestAsTest { index } => {
                    let carrier = self.pop()?;
                    let spec = callable
                        .chunk
                        .executable_semantics
                        .runtime_test_carriers
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing asTest carrier spec".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("asTest has no frame".into()))?
                        .type_environment;
                    let result = crate::typing::membership::value_as_test_carrier(self, carrier, &spec, environment)?;
                    self.stack.push(result);
                }
                Bytecode::RuntimeTestAdmits { index } => {
                    let subject = self.pop()?;
                    let carrier = self.pop()?;
                    let spec = callable
                        .chunk
                        .executable_semantics
                        .runtime_test_carriers
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing admits carrier spec".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("admits has no frame".into()))?
                        .type_environment;
                    let matched = crate::typing::membership::value_admits_carrier(self, carrier, subject, &spec, environment)?;
                    self.stack.push(if matched { TRUE } else { FALSE });
                }
                Bytecode::RuntimeTestNarrow { index } => {
                    let subject = self.pop()?;
                    let carrier = self.pop()?;
                    let spec = callable
                        .chunk
                        .executable_semantics
                        .runtime_test_carriers
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing narrow carrier spec".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("narrow has no frame".into()))?
                        .type_environment;
                    let result = crate::typing::membership::value_narrow_carrier(self, carrier, subject, &spec, environment)?;
                    self.stack.push(result);
                }
                Bytecode::RuntimeTypeOp(operation) => {
                    let value = match operation {
                        crate::bytecode::RuntimeTypeOperation::Hash => {
                            let receiver = self.pop()?;
                            crate::typing::membership::runtime_type_hash(self, receiver)?
                        }
                        crate::bytecode::RuntimeTypeOperation::Subtype
                        | crate::bytecode::RuntimeTypeOperation::Equivalent
                        | crate::bytecode::RuntimeTypeOperation::Equal => {
                            let right = self.pop()?;
                            let left = self.pop()?;
                            crate::typing::membership::runtime_type_relation(self, left, right, operation)?
                        }
                    };
                    self.stack.push(value);
                }
                Bytecode::RuntimeTypeUnion => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    let value = crate::typing::membership::runtime_type_union(self, left, right)?;
                    self.stack.push(value);
                }
                Bytecode::RuntimeTypeIntersection => {
                    let right = self.pop()?;
                    let left = self.pop()?;
                    let value = crate::typing::membership::runtime_type_intersection(self, left, right)?;
                    self.stack.push(value);
                }
                Bytecode::ReifyTypeForm(index) => {
                    let recipe = *callable
                        .chunk
                        .executable_semantics
                        .exact_value_types
                        .get(index as usize)
                        .ok_or_else(|| RuntimeError::Internal("missing reified type form recipe".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("ReifyTypeForm has no frame".into()))?
                        .type_environment;
                    let env = self
                        .runtime_type_environments
                        .get(environment)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing reification frame environment".into()))?;
                    let ty = crate::typing::environment::instantiate_reified_type_recipe(recipe, &env, &mut self.runtime_typing_context, &self.typing_registry)
                        .ok_or_else(|| RuntimeError::Internal("type form has no closed denotation".into()))?;
                    let class = self
                        .universe
                        .typing_classes
                        .get("TypeDescriptor")
                        .ok_or_else(|| RuntimeError::Internal("TypeDescriptor is not bootstrapped".into()))?;
                    let value =
                        crate::typing::reify::reify_runtime_type_form(&mut self.runtime_typing_context, ty, &self.typing_registry, &mut self.heap, class)?;
                    self.stack.push(value);
                }
                Bytecode::RetainRuntimeType(index) => {
                    let value = *self
                        .stack
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("RetainRuntimeType expects a value on the stack".into()))?;
                    let recipe = *callable
                        .chunk
                        .executable_semantics
                        .exact_value_types
                        .get(index as usize)
                        .ok_or_else(|| RuntimeError::Internal("missing exact value type recipe".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("RetainRuntimeType has no frame".into()))?
                        .type_environment;
                    let env = self
                        .runtime_type_environments
                        .get(environment)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing frame type environment".into()))?;
                    if let Some(exact) = crate::typing::instantiate_ground_type_recipe(recipe, &env, &mut self.runtime_typing_context, &self.typing_registry) {
                        self.retain_value_runtime_type(value, exact);
                    }
                }
                Bytecode::TypeTestSurface { index, negated } => {
                    let subject = self.pop()?;
                    let spec = callable
                        .chunk
                        .type_test_surfaces
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| RuntimeError::Internal("missing TypeTestSurface spec in chunk".into()))?;
                    let environment = self
                        .frames
                        .last()
                        .ok_or_else(|| RuntimeError::Internal("type test has no frame".into()))?
                        .type_environment;
                    let matched = crate::typing::membership::value_satisfies_surface(self, subject, &spec, environment)?;
                    self.stack.push(if matched != negated { TRUE } else { FALSE });
                }
                Bytecode::TypeTestAnyOf { strict, negated } => {
                    // Pack membership: the candidates are one unlabeled native Tuple of
                    // classes, tested in order. Strict is exact class identity; otherwise
                    // nominal ancestry. The left operand was already evaluated once.
                    let candidates = self.pop()?;
                    let subject = self.pop()?;
                    let elements = if let Some(id) = candidates.as_obj().filter(|id| self.heap.as_metadata_tuple(*id).is_some()) {
                        crate::typing::descriptor_materialize::materialize_metadata_tuple_all(self, id)?
                    } else {
                        let tuple = candidates
                            .as_obj()
                            .filter(|id| matches!(self.heap.get(*id), Object::Tuple(_) | Object::TupleSlice(_)))
                            .and_then(|id| self.tuple_view(id))
                            .ok_or_else(|| RuntimeError::Type {
                                expected: "Tuple of classes",
                                found: candidates.type_name(),
                            })?;
                        if !tuple.labeled_entries().is_empty() {
                            return Err(RuntimeError::Type {
                                expected: "unlabeled Tuple of classes",
                                found: "labeled Tuple",
                            }
                            .into());
                        }
                        tuple.positionals()
                    };
                    let mut matched = false;
                    for element in elements {
                        let class = element
                            .as_obj()
                            .filter(|id| self.heap.as_class(*id).is_some())
                            .ok_or_else(|| RuntimeError::Type {
                                expected: "Class",
                                found: element.type_name(),
                            })?;
                        let hit = if strict {
                            subject.class(self) == class
                        } else {
                            crate::typing::membership::value_in_class_ancestry(self, subject, class)
                        };
                        if hit {
                            matched = true;
                            break;
                        }
                    }
                    self.stack.push(if matched != negated { TRUE } else { FALSE });
                }
                Bytecode::BuildVector(count) => {
                    let mut elements = Vec::with_capacity(count as usize);
                    for _ in 0..count {
                        elements.push(self.pop()?);
                    }
                    elements.reverse();
                    let vector = self.heap.alloc_vector(elements);
                    self.stack.push(Value::obj(vector));
                }
                Bytecode::BuildList(count) => {
                    let mut elements = Vec::with_capacity(count as usize);
                    for _ in 0..count {
                        elements.push(self.pop()?);
                    }
                    elements.reverse();
                    let list = self.heap.alloc_list(elements);
                    self.stack.push(Value::obj(list));
                }
            }
            #[cfg(feature = "vm-trace")]
            debug!("Stack after opcode {:?}: {:?}", opcode, self.stack);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ConditionalInvocation, InvocationLayout, VM};
    use crate::callable::Callable;
    use crate::chunk::Chunk;
    use crate::compiler::lib::UnitKind;
    use crate::frame::CallContext;
    use crate::heap::{ClassObject, FiberObject, FiberStatus, InstanceObject, Object};
    use crate::method::{MethodKind, MethodObject, RestLayout, RestMode, Signature, SignatureKind};
    use crate::parameters::ParameterShape;
    use crate::value::Value;
    use crate::vm::BufferedOutput;
    use std::sync::Arc;

    #[test]
    fn call_entry_closed_recipes_reuse_environments_and_validate_parents() {
        use crate::typing::{
            RuntimeOverlayTypeId, RuntimeOverlayTypeNode, RuntimeTypeEnvironment, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef,
        };
        use telos_type_meta::generic::{StableTypeParameterOwnerRef, StableTypeParameterRef};
        use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};

        let mut vm = VM::new_kernel();
        let module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "test".into(),
                version: "1".into(),
            },
            path: Box::new(["recipes".into()]),
        };
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(StableDeclarationRef {
                module: module.clone(),
                path: Box::new(["Owner".into()]),
            }),
            index: 0,
        };
        let first_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("First".into()));
        let second_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Second".into()));
        let parent_a = vm
            .runtime_type_environments
            .intern(RuntimeTypeEnvironment::new(Vec::new()).with_self_type(Some(first_type)));
        let parent_b = vm
            .runtime_type_environments
            .intern(RuntimeTypeEnvironment::new(Vec::new()).with_self_type(Some(second_type)));
        let bindings = [(parameter.clone(), RuntimeTypeRecipe::Closed(first_type))];

        #[cfg(feature = "perf-observability")]
        let (recorder, installed) = {
            use telos_observability::{ObservabilityLevel, PerfRecorder, PerfRunMetadata};
            let recorder = PerfRecorder::new(PerfRunMetadata::new("call-entry-closed-recipes", ObservabilityLevel::Summary));
            let installed = recorder.context().install_current_thread();
            (recorder, installed)
        };

        let first = vm.materialize_type_bindings_against(&bindings, parent_a).unwrap();
        for _ in 0..100 {
            assert_eq!(vm.materialize_type_bindings_against(&bindings, parent_b).unwrap(), first);
        }
        assert_eq!(vm.runtime_type_environments.get(first).unwrap().get(&parameter), Some(first_type));
        assert_eq!(vm.runtime_type_environments.get(first).unwrap().self_type, None);

        #[cfg(feature = "perf-observability")]
        {
            use telos_observability::PerfCounter;
            drop(installed);
            let report = recorder.report();
            let count = |key| report.counters.get(&key).copied().unwrap_or(0);
            assert_eq!(count(PerfCounter::RuntimeBindingRecipeRequests), 101);
            assert_eq!(count(PerfCounter::RuntimeBindingRecipeCacheHits), 100);
            assert_eq!(count(PerfCounter::RuntimeBindingRecipeCacheMisses), 1);
            assert_eq!(count(PerfCounter::RuntimeTypeRecipeInstantiations), 1);
            assert_eq!(count(PerfCounter::RuntimeTypeEnvironmentInternRequests), 1);
            assert_eq!(count(PerfCounter::RuntimeTypeEnvironmentEntriesCreated), 1);
        }

        assert_eq!(vm.materialize_type_bindings_against(&[], parent_a).unwrap(), RuntimeTypeEnvironmentId::EMPTY);
        let invalid = RuntimeTypeEnvironmentId(u32::MAX);
        assert!(vm.materialize_type_bindings_against(&[], invalid).is_err());
        assert!(vm.materialize_type_bindings_against(&bindings, invalid).is_err());

        let self_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::SelfType(None));
        let template = [(parameter.clone(), RuntimeTypeRecipe::Template(self_type))];
        let a = vm.materialize_type_bindings_against(&template, parent_a).unwrap();
        let b = vm.materialize_type_bindings_against(&template, parent_b).unwrap();
        assert_eq!(vm.runtime_type_environments.get(a).unwrap().get(&parameter), Some(first_type));
        assert_eq!(vm.runtime_type_environments.get(b).unwrap().get(&parameter), Some(second_type));
        let missing = [(parameter, RuntimeTypeRecipe::Template(RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(u32::MAX))))];
        assert!(vm.materialize_type_bindings_against(&missing, parent_a).is_err());
        assert!(vm.materialize_type_bindings_against(&missing, parent_a).is_err());

        let runtime_module = telos_modules::ModuleId::universe_root();
        assert_eq!(
            vm.runtime_type_environments
                .closed_binding_recipe(vm.typing_registry.binding_recipe_epoch(), &bindings),
            Some(first)
        );
        vm.typing_registry.register_module_identity(runtime_module, module);
        assert_eq!(
            vm.runtime_type_environments
                .closed_binding_recipe(vm.typing_registry.binding_recipe_epoch(), &bindings),
            None
        );
        assert_eq!(vm.materialize_type_bindings_against(&bindings, parent_a).unwrap(), first);

        // The bounded cache can evict without invalidating interned IDs.
        for index in 1..=4096 {
            let mut other = bindings[0].0.clone();
            other.index = index;
            vm.materialize_type_bindings_against(&[(other, RuntimeTypeRecipe::Closed(first_type))], parent_a)
                .unwrap();
        }
        assert_eq!(
            vm.runtime_type_environments
                .closed_binding_recipe(vm.typing_registry.binding_recipe_epoch(), &bindings),
            None
        );
        assert_eq!(vm.materialize_type_bindings_against(&bindings, parent_a).unwrap(), first);

        // A replacement arena owns no IDs from its predecessor.
        vm.runtime_type_environments = crate::typing::RuntimeTypeEnvironmentRegistry::new();
        let replacement = vm.materialize_type_bindings_against(&bindings, RuntimeTypeEnvironmentId::EMPTY).unwrap();
        assert_eq!(vm.runtime_type_environments.get(replacement).unwrap().get(&bindings[0].0), Some(first_type));
    }

    #[test]
    fn inherited_direct_alias_keeps_frozen_delegate_after_parent_republication() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("alias_freeze", "alias_freeze");
        let parent = vm.heap.alloc_class(ClassObject::bare("FreezeParent"));
        let child = vm.heap.alloc_class(ClassObject::bare("FreezeChild"));
        vm.heap.class_mut(child).set_superclass(Some(parent));

        let selector = vm.get_or_intern("value()");
        let signature = Signature::new(selector, SignatureKind::Method(0), 0);

        let old_body = vm.compile_closure(module, "1\n").expect("old parent body");
        let old = vm.heap.alloc(Object::Method(Box::new(MethodObject::new(
            signature.clone(),
            MethodKind::Closure(old_body),
            Some(parent),
        ))));
        vm.install_method_binding(parent, selector, old).expect("old parent publication");

        let mut alias = MethodObject::new_single(signature.clone(), MethodKind::InheritedAlias);
        alias.inherited_alias = Some(crate::method::InheritedMethodAliasRuntime {
            target: crate::method::InheritedMethodAliasTarget::Direct,
            delegate: None,
        });
        let alias = vm.heap.alloc(Object::Method(Box::new(alias)));
        vm.prepare_inherited_method_alias(child, selector, alias)
            .expect("child freezes inherited delegate");
        vm.install_method_binding(child, selector, alias).expect("child publication");

        let new_body = vm.compile_closure(module, "2\n").expect("replacement parent body");
        let replacement = vm.heap.alloc(Object::Method(Box::new(MethodObject::new(
            signature,
            MethodKind::Closure(new_body),
            Some(parent),
        ))));
        vm.install_method_binding(parent, selector, replacement).expect("later parent republication");

        assert_eq!(
            vm.heap.method(alias).inherited_alias.as_ref().and_then(|alias| alias.delegate),
            Some(old),
            "the child publication must retain the exact delegate frozen before the parent changed"
        );
        assert_eq!(
            vm.capture_dispatch_world()
                .world()
                .lookup_method(&vm.heap, child, selector)
                .map(|binding| binding.head()),
            Some(alias),
            "later parent publication must not replace the descendant-local publication alias"
        );
    }

    #[test]
    fn inherited_route_alias_relocates_descendant_rank_without_rebinding_source_closure() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("alias_test", "alias_test");
        let parent = vm.heap.alloc_class(ClassObject::bare("AliasParent"));
        let child = vm.heap.alloc_class(ClassObject::bare("AliasChild"));
        vm.heap.class_mut(child).set_superclass(Some(parent));

        let selector = vm.get_or_intern("render(_)");
        let signature = Signature::new(selector, SignatureKind::Method(1), 1);
        let body = vm.compile_closure(module, "41\n").expect("source closure");
        vm.heap.closure_mut(body).lexical_class = Some(parent);
        vm.heap.closure_mut(body).super_anchor = Some(parent);

        let mut source = MethodObject::new(signature.clone(), MethodKind::Closure(body), Some(parent));
        source.access_owner = Some(parent);
        source.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: 0,
            arm_count: 2,
            expected_slots: 0,
            slots: Vec::new(),
            expected: Some(Arc::from([])),
        })));
        let source = vm.heap.alloc(Object::Method(Box::new(source)));

        let second_body = vm.compile_closure(module, "42\n").expect("second source closure");
        let mut second = MethodObject::new(signature.clone(), MethodKind::Closure(second_body), Some(parent));
        second.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: 1,
            arm_count: 2,
            expected_slots: 0,
            slots: Vec::new(),
            expected: Some(Arc::from([])),
        })));
        let second = vm.heap.alloc(Object::Method(Box::new(second)));

        let mut parent_head = MethodObject::new(signature.clone(), MethodKind::RouteHead, Some(parent));
        parent_head.route = Some(Box::new(crate::method::MethodRoute::Head {
            arms: vec![Some(source), Some(second)],
        }));
        let parent_head = vm.heap.alloc(Object::Method(Box::new(parent_head)));
        vm.heap.class_mut(parent).add_method(selector, parent_head);

        let mut alias = MethodObject::new_single(signature, MethodKind::InheritedAlias);
        alias.inherited_alias = Some(crate::method::InheritedMethodAliasRuntime {
            target: crate::method::InheritedMethodAliasTarget::RouteArm { parent_rank: 0 },
            delegate: None,
        });
        alias.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: 1,
            arm_count: 3,
            expected_slots: 0,
            slots: Vec::new(),
            expected: Some(Arc::from([])),
        })));
        let alias = vm.heap.alloc(Object::Method(Box::new(alias)));

        vm.prepare_inherited_method_alias(child, selector, alias)
            .expect("alias resolves the exact parent arm");
        vm.install_method_binding(child, selector, alias)
            .expect("descendant route projection installs locally");

        assert_eq!(
            vm.heap.method(alias).inherited_alias.as_ref().and_then(|alias| alias.delegate),
            Some(source),
            "delegate identity is the parent's rank zero arm, not descendant rank one"
        );
        assert_eq!(vm.heap.closure(body).lexical_class, Some(parent));
        assert_eq!(vm.heap.closure(body).super_anchor, Some(parent));
        assert_eq!(vm.heap.method(source).holder, Some(parent));
        assert_eq!(vm.heap.method(source).access_owner, Some(parent));

        let child_head = vm.heap.class(child).get_method(selector).expect("child route head");
        let crate::method::MethodRoute::Head { arms } = vm.heap.method(child_head).route.as_deref().expect("child route metadata") else {
            panic!("child selector must publish a route head");
        };
        assert_eq!(arms.len(), 3);
        assert_eq!(arms[1], Some(alias));
        let crate::method::MethodRoute::Arm(runtime) = vm.heap.method(alias).route.as_deref().expect("alias route arm metadata") else {
            panic!("alias must remain a descendant route arm");
        };
        assert_eq!((runtime.rank, runtime.arm_count), (1, 3));
    }

    #[test]
    fn armed_typed_route_admission_miss_resumes_candidate_continuation() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("route_test", "route_test");
        let body = vm.compile_closure(module, "42\n").expect("test closure");
        let frame = vm.new_call_frame(body, CallContext::Module { module }, 0, 0, None);
        vm.frames.push(frame);
        let admitted_class = vm.heap.alloc_class(ClassObject::bare("Admitted"));
        let actual_class = vm.heap.alloc_class(ClassObject::bare("Actual"));
        let selector = vm.get_or_intern("+(_)");
        let signature = Signature::new(selector, SignatureKind::Method(1), 1);
        let admitted_type = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, admitted_class);
        let expected = crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec {
            slot: 0,
            atoms: vec![admitted_type].into(),
            subtype_of: vec![vec![0].into()].into(),
            arm_atoms: vec![vec![0].into()].into(),
            arm_always: vec![false].into(),
        };
        let mut arm = MethodObject::new_single(signature.clone(), MethodKind::Closure(body));
        arm.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: 0,
            arm_count: 1,
            expected_slots: 1,
            slots: vec![(
                0,
                crate::method::RuntimeRoutePredicate::NominalAnyOf {
                    first: admitted_class,
                    rest: Box::default(),
                },
            )],
            expected: Some(vec![expected].into()),
        })));
        let arm = vm.heap.alloc(Object::Method(Box::new(arm)));
        let mut head = MethodObject::new_single(signature, MethodKind::RouteHead);
        head.route = Some(Box::new(crate::method::MethodRoute::Head { arms: vec![Some(arm)] }));
        let head = vm.heap.alloc(Object::Method(Box::new(head)));
        let receiver = Value::nil();
        let argument = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(actual_class, 0))));
        vm.stack.extend([receiver, argument]);
        vm.pending_candidate_probe = Some(crate::vm::control::PendingCandidateProbe {
            decline_ip: 19,
            stack_base: 0,
            frames_before: 1,
            source_range: Default::default(),
        });

        // Corrupt/incomplete route state is an internal error, not a normal
        // admission miss and not permission to try the next orientation.
        if let Some(crate::method::MethodRoute::Arm(runtime)) = vm.heap.method_mut(arm).route.as_deref_mut() {
            runtime.expected_slots = 2;
        }
        let error = vm
            .call_method(&receiver, head, 1, Default::default())
            .expect_err("incomplete predicates must fail");
        assert!(error.to_string().contains("not initialized"));
        assert!(vm.pending_candidate_probe.is_some());
        assert_eq!(vm.frames[0].ip, 0);
        if let Some(crate::method::MethodRoute::Arm(runtime)) = vm.heap.method_mut(arm).route.as_deref_mut() {
            runtime.expected_slots = 1;
        }
        let saved_expected = match vm.heap.method_mut(arm).route.as_deref_mut() {
            Some(crate::method::MethodRoute::Arm(runtime)) => runtime.expected.take(),
            _ => unreachable!("test arm"),
        };
        let error = vm
            .call_method(&receiver, head, 1, Default::default())
            .expect_err("missing diagnostic metadata must fail");
        assert!(error.to_string().contains("diagnostic product"));
        assert!(vm.pending_candidate_probe.is_some());
        if let Some(crate::method::MethodRoute::Arm(runtime)) = vm.heap.method_mut(arm).route.as_deref_mut() {
            runtime.expected = saved_expected;
        }

        vm.call_method(&receiver, head, 1, Default::default())
            .expect("admission miss declines the candidate");
        assert_eq!(vm.frames[0].ip, 19);
        assert!(vm.stack.is_empty());
        assert!(vm.pending_candidate_probe.is_none());
    }

    #[test]
    fn route_miss_reports_the_first_empty_viable_frontier() {
        let mut vm = VM::new_kernel();
        let a = vm.heap.alloc_class(ClassObject::bare("A"));
        let b = vm.heap.alloc_class(ClassObject::bare("B"));
        let c = vm.heap.alloc_class(ClassObject::bare("C"));
        let selector = vm.get_or_intern("f(_,_)");
        let signature = Signature::new(selector, SignatureKind::Method(2), 2);
        let a_type = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, a);
        let b_type = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, b);
        let expected: Arc<[crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec]> = (0..2)
            .map(|slot| crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec {
                slot,
                atoms: vec![a_type, b_type].into(),
                subtype_of: vec![vec![0].into(), vec![1].into()].into(),
                arm_atoms: vec![vec![0].into(), vec![1].into()].into(),
                arm_always: vec![false, false].into(),
            })
            .collect::<Vec<_>>()
            .into();
        let mut arms = Vec::new();
        for (rank, (first, second)) in [(a, a), (b, b)].into_iter().enumerate() {
            let mut arm = MethodObject::new_single(signature.clone(), MethodKind::RouteHead);
            let predicate = |class| crate::method::RuntimeRoutePredicate::NominalAnyOf {
                first: class,
                rest: Box::default(),
            };
            arm.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
                rank: rank as u16,
                arm_count: 2,
                expected_slots: 2,
                slots: vec![(0, predicate(first)), (1, predicate(second))],
                expected: Some(Arc::clone(&expected)),
            })));
            arms.push(Some(vm.heap.alloc(Object::Method(Box::new(arm)))));
        }
        let mut head = MethodObject::new_single(signature, MethodKind::RouteHead);
        head.route = Some(Box::new(crate::method::MethodRoute::Head { arms }));
        let head = vm.heap.alloc(Object::Method(Box::new(head)));
        let first = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(a, 0))));
        let second = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(c, 0))));
        vm.stack.extend([Value::nil(), first, second]);
        let super::RouteSelection::NoAdmittingArm(frontier) = vm.select_route_arm(head, 2).expect("valid route") else {
            panic!("second argument should empty the frontier");
        };
        assert_eq!(frontier.slot, 1);
        assert_eq!(frontier.actual, second);
        assert_eq!(frontier.viable_ranks, vec![0]);
        #[cfg(feature = "runtime-counters")]
        {
            assert!(vm.runtime_counters.route.route_slot_sorts.get() > 0);
            assert!(vm.runtime_counters.route.route_predicate_linear_scans.get() > 0);
            assert_eq!(vm.runtime_counters.route.route_plan_fast_hits, 0);
        }
    }

    #[test]
    fn route_expected_union_uses_only_certified_frontier_relations() {
        let mut vm = VM::new_kernel();
        let a = vm.heap.alloc_class(ClassObject::bare("A"));
        let b = vm.heap.alloc_class(ClassObject::bare("B"));
        let general = vm.heap.alloc_class(ClassObject::bare("General"));
        let types = [a, b, general].map(|class| crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, class));
        let product = crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec {
            slot: 0,
            atoms: types.into(),
            subtype_of: vec![vec![0, 2].into(), vec![1, 2].into(), vec![2].into()].into(),
            arm_atoms: vec![vec![0].into(), vec![1].into(), vec![2].into()].into(),
            arm_always: vec![false, false, false].into(),
        };
        let selector = vm.get_or_intern("f(_)");
        let signature = Signature::new(selector, SignatureKind::Method(1), 1);
        let mut arm = MethodObject::new_single(signature.clone(), MethodKind::RouteHead);
        arm.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: 0,
            arm_count: 3,
            expected_slots: 1,
            slots: Vec::new(),
            expected: Some(vec![product].into()),
        })));
        let arm = vm.heap.alloc(Object::Method(Box::new(arm)));
        let mut head = MethodObject::new_single(signature, MethodKind::RouteHead);
        head.route = Some(Box::new(crate::method::MethodRoute::Head {
            arms: vec![Some(arm), None, None],
        }));
        let head = vm.heap.alloc(Object::Method(Box::new(head)));
        let mut frontier = super::RouteMissFrontier {
            slot: 0,
            raw_slot: 0,
            actual: Value::nil(),
            viable_ranks: vec![0, 1],
        };
        let union = vm.route_miss_expected_type(head, &frontier).expect("two independent atoms");
        let crate::typing::RuntimeTypeRef::Overlay(id) = union else {
            panic!("union must be an overlay")
        };
        assert!(
            matches!(vm.runtime_typing_context.overlay.type_node(id), Some(crate::typing::overlay::RuntimeOverlayTypeNode::Union(members)) if members.as_ref() == &types[..2])
        );
        frontier.viable_ranks = vec![0, 2];
        assert_eq!(vm.route_miss_expected_type(head, &frontier).expect("certified subtype is subsumed"), types[2]);
    }

    #[test]
    fn tuple_scalar_rest_retains_actual_types_and_reifies_unknown_components() {
        use crate::chunk::{ActualScalarSiteCandidate, ActualScalarSlotCandidate};
        use crate::method::{RestLayout, RestMode};
        use crate::typing::{
            RuntimeTypeRecipe, inspect,
            overlay::{RuntimeOverlayTypeNode, RuntimeTupleElement},
            reify,
        };
        let mut vm = VM::new_kernel();
        let int = inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let boolean = inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.bool_class);
        let false_singleton = reify::runtime_type_of_value(&mut vm, Value::bool(false));
        assert_ne!(boolean, false_singleton);
        let ready = vm.interner.intern("ready");
        let trace = vm.interner.intern("trace");
        let candidate = ActualScalarSiteCandidate {
            expression: 9,
            contributions: Box::new([
                ActualScalarSlotCandidate {
                    producer: 1,
                    label: None,
                    recipe: Some(RuntimeTypeRecipe::Closed(int)),
                },
                ActualScalarSlotCandidate {
                    producer: 2,
                    label: Some("ready".into()),
                    recipe: Some(RuntimeTypeRecipe::Closed(boolean)),
                },
                ActualScalarSlotCandidate {
                    producer: 3,
                    label: Some("trace".into()),
                    recipe: None,
                },
            ]),
        };
        vm.stack.extend([Value::nil(), Value::int(0), Value::bool(true), Value::bool(false)]);
        let before = vm.stack.clone();
        assert!(vm.scalar_rest_argument_types(&candidate, 0, 1, &[trace, ready]).is_err());
        assert_eq!(vm.stack, before);
        let types = vm.scalar_rest_argument_types(&candidate, 0, 1, &[ready, trace]).unwrap().unwrap();
        let layout = RestLayout::new(1, Box::new([]), RestMode::Complete { param_index: 1 });
        vm.reshape_rest_method_arguments_with_authority(0, 1, &[ready, trace], &layout, None, None, Some(&types))
            .unwrap();
        let captured = vm.stack[2];
        let expected = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            RuntimeTupleElement {
                label: Some("ready".into()),
                ty: boolean,
            },
            RuntimeTupleElement {
                label: Some("trace".into()),
                ty: false_singleton,
            },
        ])));
        assert_eq!(reify::runtime_type_of_value(&mut vm, captured), expected);
        assert_eq!(vm.tuple_view_value(captured).unwrap().values(), vec![Value::bool(true), Value::bool(false)]);
        assert_eq!(vm.heap.retained_runtime_type(captured.as_obj().unwrap()), Some(expected));
        vm.force_gc();
        assert_eq!(reify::runtime_type_of_value(&mut vm, captured), expected);
        vm.stack = before;
        vm.stack[2] = Value::int(42);
        let before = vm.stack.clone();
        assert!(vm.scalar_rest_argument_types(&candidate, 0, 1, &[ready, trace]).is_err());
        assert_eq!(vm.stack, before);

        // Independently project both lanes, keeping explicit checked Any
        // distinct from a missing recipe. The latter is value-derived.
        let any = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Any".into()));
        let split = RestLayout::new(
            1,
            Box::new([]),
            RestMode::Split {
                positional_param_index: 1,
                labeled_param_index: 2,
            },
        );
        vm.stack = vec![Value::nil(), Value::int(0), Value::bool(true), Value::bool(false)];
        let split_types = super::ScalarRestArgumentTypes(Box::new([Some(int), Some(any), None]));
        vm.reshape_rest_method_arguments_with_authority(0, 2, &[trace], &split, None, None, Some(&split_types))
            .unwrap();
        let pos = vm.stack[2];
        let lab = vm.stack[3];
        let pos_expected = vm
            .runtime_typing_context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([RuntimeTupleElement { label: None, ty: any }])));
        let lab_expected = vm
            .runtime_typing_context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([RuntimeTupleElement {
                label: Some("trace".into()),
                ty: false_singleton,
            }])));
        assert_eq!(reify::runtime_type_of_value(&mut vm, pos), pos_expected);
        assert_eq!(reify::runtime_type_of_value(&mut vm, lab), lab_expected);
        vm.stack = vec![Value::nil(), Value::int(0)];
        let empty_types = super::ScalarRestArgumentTypes(Box::new([Some(int)]));
        vm.reshape_rest_method_arguments_with_authority(0, 1, &[], &split, None, None, Some(&empty_types))
            .unwrap();
        assert!(vm.stack[2].is_unit() && vm.stack[3].is_unit());
    }

    #[test]
    fn complete_tuple_expansion_preserves_checked_residual_view_and_rejects_mismatch() {
        use crate::method::{RestLayout, RestMode};
        use crate::modules::semantic_lowering::{AnonymousProductConstructionKind, AnonymousProductConstructionLoweringSpec};
        use crate::product::layout::{ProductComponentSpec, ProductLayoutSpec, ProductSlotRepr};
        use crate::typing::{
            RuntimeTypeRecipe, inspect,
            overlay::{RuntimeOverlayTypeNode, RuntimeTupleElement},
            reify,
        };
        let mut vm = VM::new_kernel();
        let int_class = vm.universe.classes.int_class;
        let bool_class = vm.universe.classes.bool_class;
        let int_ty = inspect::nominal_overlay(&mut vm.runtime_typing_context, int_class);
        let bool_ty = inspect::nominal_overlay(&mut vm.runtime_typing_context, bool_class);
        let fixed = vm.interner.intern("mode");
        let rest = vm.interner.intern("ready");
        let root_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            RuntimeTupleElement { label: None, ty: int_ty },
            RuntimeTupleElement { label: None, ty: int_ty },
            RuntimeTupleElement {
                label: Some("mode".into()),
                ty: int_ty,
            },
            RuntimeTupleElement {
                label: Some("ready".into()),
                ty: bool_ty,
            },
        ])));
        let spec = AnonymousProductConstructionLoweringSpec {
            kind: AnonymousProductConstructionKind::Tuple {
                positional_len: 2,
                labels: Box::new(["mode".into(), "ready".into()]),
            },
            layout: ProductLayoutSpec::new(vec![
                ProductComponentSpec {
                    logical_index: 0,
                    repr: ProductSlotRepr::Int64,
                },
                ProductComponentSpec {
                    logical_index: 1,
                    repr: ProductSlotRepr::Int64,
                },
                ProductComponentSpec {
                    logical_index: 2,
                    repr: ProductSlotRepr::Int64,
                },
                ProductComponentSpec {
                    logical_index: 3,
                    repr: ProductSlotRepr::Bool,
                },
            ]),
            type_recipe: RuntimeTypeRecipe::Closed(root_ty),
        };
        let values = vec![Value::int(0), Value::int(7), Value::int(1), Value::bool(true)];
        let source = crate::product::finish_tuple_from_spec(&mut vm, &spec, values.clone()).unwrap();
        let depth = vm.temp_root_depth();
        vm.push_temp_root(source);
        let layout = RestLayout::new(1, Box::new([fixed]), RestMode::Complete { param_index: 2 });
        vm.stack.extend([Value::nil()]);
        vm.stack.extend(values.iter().copied());
        vm.reshape_rest_method_arguments_with_source(
            0,
            2,
            &[fixed, rest],
            &layout,
            None,
            Some(crate::heap::CompleteTupleSource {
                value: source,
                positional_start: 0,
                labeled_start: 0,
            }),
        )
        .unwrap();
        let captured = vm.stack[3];
        assert_eq!(vm.tuple_view_value(captured).unwrap().values(), vec![Value::int(7), Value::bool(true)]);
        let expected = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            RuntimeTupleElement { label: None, ty: int_ty },
            RuntimeTupleElement {
                label: Some("ready".into()),
                ty: bool_ty,
            },
        ])));
        assert_eq!(reify::runtime_type_of_value(&mut vm, captured), expected);
        // A scalar positional prefix can be consumed by a fixed declaration
        // without erasing the expanded suffix's checked component types.
        vm.stack.clear();
        vm.stack.extend([Value::nil(), Value::int(99)]);
        vm.stack.extend(values.iter().copied());
        let prefixed_layout = RestLayout::new(2, Box::new([fixed]), RestMode::Complete { param_index: 3 });
        let prefix_source = crate::heap::CompleteTupleSource {
            value: source,
            positional_start: 1,
            labeled_start: 0,
        };
        vm.reshape_rest_method_arguments_with_source(0, 3, &[fixed, rest], &prefixed_layout, None, Some(prefix_source))
            .unwrap();
        let captured = vm.stack[4];
        assert_eq!(reify::runtime_type_of_value(&mut vm, captured), expected);
        // Both lane offsets are independent, and a malformed offset must
        // fail before the stack is modified.
        let prefix_label = vm.interner.intern("prefix");
        vm.stack.clear();
        vm.stack.extend([
            Value::nil(),
            Value::int(99),
            Value::int(0),
            Value::int(7),
            Value::int(42),
            Value::int(1),
            Value::bool(true),
        ]);
        let both_layout = RestLayout::new(2, Box::new([prefix_label, fixed]), RestMode::Complete { param_index: 4 });
        let both_source = crate::heap::CompleteTupleSource {
            value: source,
            positional_start: 1,
            labeled_start: 1,
        };
        let before = vm.stack.clone();
        let invalid = crate::heap::CompleteTupleSource {
            labeled_start: 0,
            ..both_source
        };
        assert!(
            vm.reshape_rest_method_arguments_with_source(0, 3, &[prefix_label, fixed, rest], &both_layout, None, Some(invalid))
                .is_err()
        );
        assert_eq!(vm.stack, before);
        vm.reshape_rest_method_arguments_with_source(0, 3, &[prefix_label, fixed, rest], &both_layout, None, Some(both_source))
            .unwrap();
        let captured = vm.stack[5];
        assert_eq!(reify::runtime_type_of_value(&mut vm, captured), expected);
        // The source must not authorize a different physical window.
        vm.stack.clear();
        vm.stack.push(Value::nil());
        vm.stack.extend(values);
        vm.stack[2] = Value::int(8);
        let original = vm.stack.clone();
        assert!(
            vm.reshape_rest_method_arguments_with_source(
                0,
                2,
                &[fixed, rest],
                &layout,
                None,
                Some(crate::heap::CompleteTupleSource {
                    value: source,
                    positional_start: 0,
                    labeled_start: 0
                })
            )
            .is_err()
        );
        assert_eq!(vm.stack, original);
        vm.truncate_temp_roots(depth);
    }

    #[test]
    fn typed_rest_head_publishes_frozen_arms_and_maps_fixed_labeled_slots() {
        let mut vm = VM::new_kernel();
        let target = vm.heap.alloc_class(ClassObject::bare("TypedRestTarget"));
        let narrow = vm.heap.alloc_class(ClassObject::bare("RestNarrow"));
        let wide = vm.heap.alloc_class(ClassObject::bare("RestWide"));
        let selector = vm.get_or_intern("route(_,*,mode,**)");
        let base = vm.get_or_intern("route");
        let mode = vm.get_or_intern("mode");
        let extra = vm.get_or_intern("extra");
        let signature = Signature::new_with_arity(
            selector,
            SignatureKind::Method(2),
            1,
            Some(RestLayout::new(
                1,
                Box::new([mode]),
                RestMode::Split {
                    positional_param_index: 1,
                    labeled_param_index: 3,
                },
            )),
        );
        let narrow_ty = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, narrow);
        let expected: Arc<[crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec]> =
            vec![crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec {
                slot: 2,
                atoms: vec![narrow_ty].into(),
                subtype_of: vec![vec![0].into()].into(),
                arm_atoms: vec![vec![0].into(), vec![].into()].into(),
                arm_always: vec![false, true].into(),
            }]
            .into();
        let make_arm = |vm: &mut VM, rank: u16| {
            let mut method = MethodObject::new_single(signature.clone(), MethodKind::RouteHead);
            let predicate = if rank == 0 {
                crate::method::RuntimeRoutePredicate::NominalAnyOf {
                    first: narrow,
                    rest: Box::default(),
                }
            } else {
                crate::method::RuntimeRoutePredicate::Always
            };
            method.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
                rank,
                arm_count: 2,
                expected_slots: 1,
                slots: vec![(2, predicate)],
                expected: Some(expected.clone()),
            })));
            vm.heap.alloc(Object::Method(Box::new(method)))
        };
        let first = make_arm(&mut vm, 0);
        let second = make_arm(&mut vm, 1);
        vm.install_method_binding(target, selector, first).unwrap();
        vm.install_method_binding(target, selector, second).unwrap();
        let old_world = vm.capture_dispatch_world();
        let old = old_world.world().local_rest_method(target, base).expect("rest head published");
        let exact = old_world.world().local_method(target, selector).expect("declaration head published");
        assert_eq!(old.head(), exact.head());
        assert_eq!(old.route_arms().unwrap(), &[Some(first), Some(second)]);
        let replacement = make_arm(&mut vm, 0);
        vm.install_method_binding(target, selector, replacement).unwrap();
        let current = vm.capture_dispatch_world().world().local_rest_method(target, base).unwrap();
        assert_eq!(current.route_arms().unwrap(), &[Some(replacement), Some(second)]);
        assert_eq!(old.route_arms().unwrap(), &[Some(first), Some(second)]);
        let narrow_value = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(narrow, 0))));
        let wide_value = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(wide, 0))));
        // The discriminating label follows two excess positional arguments.
        // Neither the raw slot at formal index 2 nor any rest value may select an arm.
        vm.stack.extend([Value::nil(), wide_value, wide_value, wide_value, narrow_value, wide_value]);
        let invocation = InvocationLayout::ordinary(3, [mode, extra]);
        let selected = vm
            .select_route_arms_with_layout(old.head(), old.route_arms().unwrap(), 5, Some(&invocation))
            .unwrap();
        assert!(matches!(selected, super::RouteSelection::Selected(arm) if arm == first));
        let selected = vm
            .select_route_arms_with_layout(current.head(), current.route_arms().unwrap(), 5, Some(&invocation))
            .unwrap();
        assert!(matches!(selected, super::RouteSelection::Selected(arm) if arm == replacement));
        vm.stack.clear();
        vm.stack.extend([Value::nil(), narrow_value, wide_value]);
        let empty = InvocationLayout::ordinary(1, [mode]);
        assert!(
            matches!(vm.select_route_arms_with_layout(current.head(), current.route_arms().unwrap(), 2, Some(&empty)).unwrap(), super::RouteSelection::Selected(arm) if arm == second)
        );
        assert!(vm.select_route_arms(current.head(), current.route_arms().unwrap(), 2).is_err());
    }

    #[test]
    fn duplicate_rest_family_is_rejected_before_index_mutation() {
        let mut vm = VM::new();
        let module = vm.create_module("main", "duplicate_rest_family");
        let closure = vm
            .compile_closure_as(module, "let marker = 0\n", UnitKind::File)
            .expect("test closure should compile");
        let target = vm.universe.classes.object_class;
        let base = vm.get_or_intern("sum");
        let first_selector = vm.get_or_intern("sum(*)");
        let first_signature = crate::method::Signature::new_with_arity(
            first_selector,
            crate::method::SignatureKind::Method(0),
            0,
            Some(RestLayout::new(0, Vec::new().into_boxed_slice(), RestMode::Positional { param_index: 0 })),
        );
        let first = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            first_signature,
            MethodKind::Closure(closure),
        ))));
        vm.install_method_binding(target, first_selector, first)
            .expect("first rest family should install");

        let second_selector = vm.get_or_intern("sum(**)");
        let second_signature = crate::method::Signature::new_with_arity(
            second_selector,
            crate::method::SignatureKind::Method(0),
            0,
            Some(RestLayout::new(0, Vec::new().into_boxed_slice(), RestMode::Labeled { param_index: 0 })),
        );
        let second = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            second_signature,
            MethodKind::Closure(closure),
        ))));

        let error = vm
            .install_method_binding(target, second_selector, second)
            .expect_err("second rest family must be rejected");
        assert!(error.to_string().contains("already has rest method"), "unexpected error: {error}");
        assert_eq!(
            vm.heap.class(target).methods.get(&first_selector).copied(),
            Some(first),
            "failed install must preserve the first structural method binding"
        );
        assert_eq!(
            vm.heap.class(target).get_rest_method(base),
            Some(first),
            "failed install must preserve existing index entry"
        );
        assert!(
            !vm.heap.class(target).methods.contains_key(&second_selector),
            "rejected rest family must not leak into the structural method dictionary"
        );
    }

    #[test]
    fn invoke_conditional_strict_subclass_override_uses_empty_evidence_environment() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("audit", "direct_conditional_override_environment_isolation");
        let base = vm.heap.alloc_class(ClassObject::bare("ConditionalBase"));
        let subclass = vm.heap.alloc_class(ClassObject::bare("ConditionalSubclass"));
        vm.heap.class_mut(subclass).set_superclass(Some(base));

        let selector_sym = vm.get_or_intern("render");
        let selector = vm.get_or_intern("render");
        let declaring_name = vm.get_or_intern("ConditionalBase");
        let signature = Signature::new(selector, SignatureKind::Getter, 0);
        let body = vm.compile_closure(module, "42\n").expect("override body");
        let fallback = vm
            .heap
            .alloc(Object::Method(Box::new(MethodObject::new_single(signature.clone(), MethodKind::Closure(body)))));
        let override_method = vm
            .heap
            .alloc(Object::Method(Box::new(MethodObject::new_single(signature, MethodKind::Closure(body)))));
        vm.heap.class_mut(subclass).add_method(selector, override_method);
        vm.publish_dispatch_class(subclass);
        let receiver = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(subclass, 0))));
        vm.classes.insert(crate::vm::ClassKey { module, name: declaring_name }, base);

        let mut chunk = Chunk::new();
        let selector_index = chunk.add_constant(Value::symbol(selector_sym), Default::default()).unwrap();
        let module_index = chunk.add_constant(Value::obj(module), Default::default()).unwrap();
        let declaring_name_index = chunk.add_constant(Value::symbol(declaring_name), Default::default()).unwrap();
        let fallback_index = chunk.add_constant(Value::obj(fallback), Default::default()).unwrap();
        chunk
            .executable_semantics
            .call_environment_recipes
            .push(std::sync::Arc::new(crate::typing::RuntimeCallEnvironmentRecipe {
                callable: telos_type_meta::identity::StableCallableRef {
                    owner: telos_type_meta::identity::StableCallableOwnerRef::Declaration(telos_type_meta::identity::StableDeclarationRef {
                        module: telos_type_meta::identity::StableModuleRef {
                            project: telos_type_meta::identity::StableProjectRef::Session {
                                session_fingerprint: telos_type_meta::fingerprint::Fingerprint128::from_u128(0),
                            },
                            path: Box::new([]),
                        },
                        path: Box::new([]),
                    }),
                    side: telos_type_meta::identity::StableDispatchSide::Instance,
                    selector: "render".into(),
                },
                bindings: Box::new([]),
                conformance_slots: Box::new([crate::typing::RuntimeConformanceSlotRecipe::Forwarded(0)]),
            }));
        let callable = Callable {
            chunk,
            max_slots: 1,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 0,
            parameter_shape: ParameterShape::closure(0, false),
            name_sym: selector_sym,
            local_names: Vec::new(),
        };

        vm.stack.push(receiver);
        vm.invoke_conditional_at(
            &callable,
            0,
            ConditionalInvocation {
                arity: 0,
                selector: selector_index,
                declaring_module: module_index,
                declaring_name: declaring_name_index,
                class_side: false,
                fallback_method: fallback_index,
                call_environment_recipe: 0,
            },
        )
        .expect("direct conditional override should activate");

        assert_eq!(vm.frames.len(), 1, "override body should be entered");
        assert_eq!(
            vm.frames.last().expect("override frame").conformance_environment,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            "ordinary override must not receive the fallback's forwarded evidence recipe"
        );
    }

    #[test]
    fn terminal_observer_is_detached_and_admitted_once() {
        let mut vm = VM::new();
        let module = vm.create_module("main", "completion_observer");
        let action = vm.compile_closure_as(module, "42\n", UnitKind::File).expect("action closure should compile");
        let observer = vm.compile_closure_as(module, "1\n", UnitKind::File).expect("observer closure should compile");
        let fiber = vm.heap.alloc(Object::Fiber(Box::new(FiberObject::new_entry(action))));
        vm.mark_fiber_done(fiber, crate::value::Value::int(42));
        vm.heap.fiber_mut(fiber).completion_observer = Some(observer);

        vm.enqueue_completion_observer(fiber).expect("valid observer should enqueue");
        assert_eq!(vm.heap.fiber(fiber).completion_observer, None);
        let observer_fiber = vm.pop_next_queued().expect("observer should be queued");
        assert_eq!(vm.heap.fiber(observer_fiber).status, FiberStatus::Queued);
        assert_eq!(vm.heap.fiber(observer_fiber).entry, Some(observer));
        vm.enqueue_completion_observer(fiber).expect("detached observer is a no-op");
        assert_eq!(vm.pop_next_queued(), None);
    }

    #[test]
    fn root_result_survives_scheduler_drain_and_gc() {
        let mut vm = VM::new();
        let module = vm.create_module("main", "root_result_drain");
        let root = vm
            .compile_closure_as(
                module,
                "System.schedule(|| { System.gc; \"discarded\" })\n\"root-\" + \"result\"\n",
                UnitKind::File,
            )
            .expect("root closure should compile");
        let frame = vm.new_call_frame(root, CallContext::Module { module }, 0, 0, None);
        vm.push_frame(frame).expect("root frame should push");
        let value = vm.run().expect("scheduled work should drain");
        assert_eq!(value.to_string(&vm), "root-result");
    }

    #[test]
    fn failing_completion_observer_becomes_unhandled_scheduler_work() {
        let stdout = BufferedOutput::new();
        let stdout_handle = stdout.handle();
        let stderr = BufferedOutput::new();
        let stderr_handle = stderr.handle();
        let mut vm = VM::new_with_io(Box::new(stdout), Box::new(stderr));
        let module = vm.create_module("main", "completion_observer_failure");
        let action = vm.compile_closure_as(module, "42\n", UnitKind::File).expect("action closure should compile");
        let observer = vm
            .compile_closure_as(module, "Error(\"observer boom\").raise()\n", UnitKind::File)
            .expect("observer closure should compile");
        let root = vm.compile_closure_as(module, "1\n", UnitKind::File).expect("root closure should compile");
        let action_fiber = vm.heap.alloc(Object::Fiber(Box::new(FiberObject::new_entry(action))));
        vm.mark_fiber_done(action_fiber, crate::value::Value::int(42));
        vm.heap.fiber_mut(action_fiber).completion_observer = Some(observer);
        vm.enqueue_completion_observer(action_fiber).expect("observer should be admitted");

        let frame = vm.new_call_frame(root, CallContext::Module { module }, 0, 0, None);
        vm.push_frame(frame).expect("root frame should push");
        vm.run().expect("observer failure must stay isolated");

        assert!(stdout_handle.bytes().is_empty(), "unhandled scheduler failure must not write to stdout");
        assert_eq!(
            String::from_utf8(stderr_handle.bytes()).expect("runtime stderr should be UTF-8"),
            "Unhandled scheduled Fiber failure:\nobserver boom\n"
        );
    }
}
