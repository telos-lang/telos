//! Native primitives on `Error` — the raisable root of the surface error
//! hierarchy (object-model.md §4 "Errors",
//! [ADR-0008](../../../docs/adr/accepted/0008-layered-exceptions-and-result.md)).
//!
//! `raise` is the surface half of the unified unwind (the `Raise` sibling of
//! U10's `Return`/[`Bytecode::ReturnNonLocal`](crate::bytecode::Bytecode::ReturnNonLocal));
//! `message` reads the error's `_message` slot, stamped in [`VM::new`]'s
//! Phase E. Both
//! are ADR-0019 floor additions (+2 bindings), pre-cleared in principle by
//! [ADR-0023](../../../docs/adr/accepted/0023-amend-floor-admit-hash-and-kernel-reflection.md)
//! and landed by this unit's own amendment
//! ([ADR-0037](../../../docs/adr/accepted/0037-amend-floor-admit-error-root.md)).
//!
//! [`VM::new`]: crate::vm::VM::new

use crate::error::{PhResult, RuntimeError};
use crate::heap::{InstanceObject, Object};
use crate::primitive::expect_class;
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Error::message` — the error's message string (slot 0),
/// surfaced as `None` if unset (though every reified
/// [`MessageNotUnderstood`](crate::universe::CoreClasses::message_not_understood_class)
/// sets it at construction time). Native slot accessor — avoids the
/// read-before-write hazard a `.telos` getter over this field would trip
/// ([U-CORE-6 §2](../../../docs/forge/units/U-CORE-6/as-built.md)).
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not an `Error` instance.
#[telos_native_macros::primitive(Error, "message")]
pub fn error_message(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let slot0 = receiver
        .as_obj()
        .and_then(|id| vm.heap.as_instance(id).map(|inst| inst.slots[0]))
        .ok_or_else(|| RuntimeError::Type {
            expected: "Error",
            found: receiver.type_name(),
        })?;
    Ok(vm.surface_absence(slot0))
}

/// Constructs a native error subclass while preserving the concrete receiver
/// class. Native error presentations are empty `native` reopens, so they do
/// not acquire the source `Error.call(_)` factory through class-body lowering.
pub(crate) fn native_error_new(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let class = expect_class(vm, receiver)?;
    let field_count = vm.heap.class(class).field_count;
    let mut instance = InstanceObject::new(class, field_count);
    instance.slots[0] = args[0];
    Ok(Value::obj(vm.heap.alloc(Object::Instance(instance))))
}

/// Construct the current source-owned class payload by declaration and
/// field identity. A producer may run before the error module's first use.
pub(super) fn returned_failure(vm: &mut VM, declaration: &telos_modules::DeclarationId, message: &str, fields: &[(&str, Value)]) -> PhResult<Value> {
    let class = vm.resolve_declaration_class(declaration)?;
    let mut failure = InstanceObject::new(class, vm.heap.class(class).field_count);
    for &(name, value) in fields {
        let field = vm.get_or_intern(name);
        let slot = vm
            .heap
            .class(class)
            .field_slots
            .get(&field)
            .ok_or_else(|| RuntimeError::Internal(format!("missing field {declaration:?}.{name}")))?;
        failure.slots[usize::from(*slot)] = value;
    }
    failure.slots[0] = vm.alloc_string_value(message.to_owned());
    let payload = Value::obj(vm.heap.alloc(Object::Instance(failure)));
    returned_result(vm, Err(payload))
}

/// One payload, one Result case. A decoder failure never enters the unwinder.
pub(super) fn returned_result(vm: &mut VM, result: Result<Value, Value>) -> PhResult<Value> {
    let depth = vm.temp_root_depth();
    vm.push_temp_root(result.unwrap_or_else(|error| error));
    let outcome = construct_native_result(vm, result);
    vm.truncate_temp_roots(depth);
    outcome
}

/// A case has its own behavior class, so the nominal native factory path
/// cannot recover its enclosing Result application after construction.
/// Use the producing method's declaration, never a caller's expected type.
fn construct_native_result(vm: &mut VM, result: Result<Value, Value>) -> PhResult<Value> {
    use crate::typing::membership::{ReflectedMembership, reflected_value_membership};
    use crate::typing::{RuntimeTypeRecipe, inspect, instantiate_ground_type_recipe};

    let native = vm
        .native_method_contexts
        .last()
        .ok_or_else(|| RuntimeError::Internal("missing native Result producer".into()))?;
    let (method, environment) = (native.method, native.type_environment);
    vm.ensure_method_semantics(method)?;
    let template = crate::primitive::route_reflection::arm_result_template(vm, method)
        .ok_or_else(|| RuntimeError::Internal("missing native Result declaration".into()))?;
    let environment = vm
        .runtime_type_environments
        .get(environment)
        .ok_or_else(|| RuntimeError::Internal("missing native Result environment".into()))?;
    let exact = instantiate_ground_type_recipe(
        RuntimeTypeRecipe::Template(template),
        environment,
        &mut vm.runtime_typing_context,
        &vm.typing_registry,
    )
    .ok_or_else(|| RuntimeError::Internal("native Result declaration is not ground".into()))?;
    let arguments = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, exact);
    let Some([success, failure]) = arguments.as_deref() else {
        return Err(RuntimeError::Internal("invalid native Result arguments".into()).into());
    };
    let (case, value, target) = match result {
        Ok(value) => ("Ok", value, *success),
        Err(value) => ("Error", value, *failure),
    };
    let variant = crate::modules::reflection_cache::ReflectionCache::universe_variant_id_with_arity(vm, telos_native_meta::UniverseKey::Result, case, 1)?;
    let owner = vm
        .adt_registry
        .variant_descriptor(variant)
        .and_then(|case| vm.adt_registry.enum_descriptor(case.enum_id))
        .ok_or_else(|| RuntimeError::Internal("missing native Result owner".into()))?;
    let enum_id = owner.runtime_id;
    if inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, exact) != Some(owner.root_class)
        || reflected_value_membership(vm, value, target) != ReflectedMembership::Member
    {
        return Err(RuntimeError::Internal("native Result does not match its declaration".into()).into());
    }
    let specialization = vm.adt_registry.get_or_register_specialization(enum_id, exact);
    Ok(vm.construct_variant_value_with_specialization(variant, vec![value], Some(specialization))?)
}

/// Start a guest raise without invoking any guest methods. The transitional
/// class layout can supply an already stored string. Computed presentation
/// belongs to an explicit sink and cannot replace the failure during transfer.
#[telos_native_macros::primitive(Error, "raise()")]
pub fn error_raise(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let rendered = receiver
        .as_obj()
        .and_then(|id| vm.heap.as_instance(id))
        .and_then(|instance| instance.slots.first())
        .and_then(|value| value.as_obj())
        .and_then(|id| vm.heap.as_string(id))
        .map_or_else(|| vm.heap.class(receiver.class(vm)).name.to_string(), |text| text.value());
    Err(VM::raise_structured(*receiver, rendered).into())
}

/// Whether a checked throw of `value` still belongs to the native Error class.
///
/// An override of `raise()` disqualifies the value: it is ordinary guest code,
/// not the primitive that ends the current activation.
pub(crate) fn raises_through_transitional_class(vm: &mut VM, value: Value, target: &telos_semantic::traits::TraitRef) -> bool {
    if *target != telos_semantic::core_surface::registered_error_trait() {
        return false;
    }
    let error_class = vm.universe.classes.error_class;
    let class = value.class(vm);
    if !vm.is_subclass_of(class, error_class) {
        return false;
    }
    let selector = vm.interner.intern("raise()");
    vm.capture_dispatch_world()
        .world()
        .lookup_method(&vm.heap, class, selector)
        .is_some_and(|binding| vm.heap.method(binding.head()).holder == Some(error_class))
}

#[linkme::distributed_slice(crate::native::TRAIT_DEFAULT_PRIMITIVES)]
static ERROR_RAISE_DEFAULT: crate::native::TraitDefaultPrimitiveDescriptor = crate::native::TraitDefaultPrimitiveDescriptor {
    key: telos_native_surface::ERROR_RAISE_DEFAULT,
    entry: raise_default,
    source: telos_native_meta::NativeSourceSpec {
        module_path: module_path!(),
        rust_name: "raise_default",
        file: file!(),
        line: line!(),
    },
};

fn raise_default(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    // A witnessed receiver has no prescribed field layout. Do not call
    // Display or read arbitrary payload slots while transferring control.
    let name = vm.heap.class(receiver.class(vm)).name.to_string();
    Err(VM::raise_structured(*receiver, name).into())
}

// An opaque carrier authenticates the VM's snapshot. The public Raised and
// Traceback objects only project it. No payload-indexed map survives GC.
use crate::error::{DiagnosticOccurrence, FrameRecord};
use std::sync::Arc;

pub(super) fn wrap_occurrence(vm: &mut VM, captured: Option<Arc<DiagnosticOccurrence>>) -> PhResult<Value> {
    let Some(captured) = captured else { return Ok(vm.none_value()) };
    let value = Value::obj(vm.heap.alloc(Object::Raised(captured)));
    Ok(crate::primitive::option::wrap_some(vm, value)?)
}

/// Construct the same private view as Raised.fromCapture without a nested
/// guest drive. The active OnHandler owns the occurrence throughout.
pub(crate) fn handler_occurrence(vm: &mut VM, captured: Arc<DiagnosticOccurrence>) -> PhResult<Value> {
    let class = vm.resolve_declaration_class(&telos_semantic::core_surface::raised_declaration())?;
    let slot = vm
        .interner
        .find("_capture")
        .and_then(|name| vm.heap.class(class).resolve_field(name))
        .ok_or_else(|| RuntimeError::Internal("Raised has no capture slot".into()))?;
    let handle = vm.heap.alloc(Object::Raised(captured));
    let view = vm.allocate_class_instance(class);
    vm.heap.instance_mut(view).slots[usize::from(slot)] = Value::obj(handle);
    Ok(Value::obj(view))
}

fn occurrence(vm: &VM, handle: Value) -> PhResult<&Arc<DiagnosticOccurrence>> {
    match handle.as_obj().and_then(|key| vm.heap.try_get(key)) {
        Some(Object::Raised(captured)) => Ok(captured),
        _ => Err(RuntimeError::NotAllowed("expected a captured guest failure".into()).into()),
    }
}

#[telos_native_macros::primitive(Error, "caughtOccurrence", side = class, visibility = internal)]
pub fn caught_occurrence(vm: &mut VM, _: &Value, _: &[Value]) -> PhResult<Value> {
    let active = vm.control_stack.records.iter().rev().find_map(|record| match &record.phase {
        crate::vm::control::ControlPhase::OnHandler { original_error } => original_error.occurrence().cloned(),
        _ => None,
    });
    wrap_occurrence(vm, active)
}

#[telos_native_macros::primitive(Error, "sameOccurrence(_,_)", side = class, visibility = internal)]
pub fn same_occurrence(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    let a = occurrence(vm, args[0])?;
    let b = occurrence(vm, args[1])?;
    Ok(Value::bool(Arc::ptr_eq(&a.site, &b.site)))
}

#[telos_native_macros::primitive(Error, "occurrenceValue(_)", side = class, visibility = internal)]
pub fn occurrence_value(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(occurrence(vm, args[0])?.site.error)
}

#[telos_native_macros::primitive(Error, "occurrenceHelp(_)", side = class, visibility = internal)]
pub fn occurrence_help(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    let Some(help) = occurrence(vm, args[0])?.site.help.clone() else {
        return Ok(vm.none_value());
    };
    let text = vm.alloc_string_value(help);
    Ok(crate::primitive::option::wrap_some(vm, text)?)
}

#[telos_native_macros::primitive(Error, "occurrenceDisplaced(_)", side = class, visibility = internal)]
pub fn occurrence_displaced(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    let Some(displaced) = occurrence(vm, args[0])?.displaced else {
        return Ok(vm.none_value());
    };
    Ok(crate::primitive::option::wrap_some(vm, Value::obj(displaced))?)
}

#[telos_native_macros::primitive(Error, "occurrenceDisplacedCut(_)", side = class, visibility = internal)]
pub fn occurrence_displaced_cut(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(Value::bool(occurrence(vm, args[0])?.displaced_cut))
}

#[telos_native_macros::primitive(Error, "occurrenceSize(_)", side = class, visibility = internal)]
pub fn occurrence_size(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(Value::int(occurrence(vm, args[0])?.len() as i64))
}

#[telos_native_macros::primitive(Error, "occurrenceTruncated(_)", side = class, visibility = internal)]
pub fn occurrence_truncated(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(Value::bool(occurrence(vm, args[0])?.truncated))
}

#[telos_native_macros::primitive(Error, "occurrenceDisabled(_)", side = class, visibility = internal)]
pub fn occurrence_disabled(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    Ok(Value::bool(occurrence(vm, args[0])?.limit == 0))
}

// The origin slot (-1) is independent of the bounded trace. Traceback.at
// rejects negative indices before calling the internal projection.
fn occurrence_frame_at<'a>(vm: &'a VM, args: &[Value]) -> PhResult<Option<&'a FrameRecord>> {
    let captured = occurrence(vm, args[0])?;
    if args[1].as_int() == Some(-1) {
        return Ok(captured.site.origin.as_ref());
    }
    let index = args[1].as_int().and_then(|n| usize::try_from(n).ok());
    let record = index
        .and_then(|n| captured.get(n))
        .ok_or_else(|| RuntimeError::NotAllowed("trace frame index out of range".into()))?;
    Ok(Some(record))
}

#[telos_native_macros::primitive(Error, "occurrenceFrame(_,_)", side = class, visibility = internal)]
pub fn occurrence_frame(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    let row = match occurrence_frame_at(vm, args)? {
        Some(FrameRecord::Normal { module, source_id, line, span, .. }) => {
            let col = vm
                .find_module_by_symbol(*module)
                .and_then(|id| vm.heap.module(id).source_at(*source_id))
                .map_or(0, |source| crate::diagnostics::line_col(source, span.start).1 as i64);
            [1, i64::from(*line), span.start as i64, span.end as i64, col]
        }
        Some(FrameRecord::Native { .. }) => [2, 0, 0, 0, 0],
        Some(FrameRecord::FiberBoundary { spawn_line, .. }) => [3, i64::from(*spawn_line), 0, 0, 0],
        Some(FrameRecord::AwaitBoundary { module, line, span, .. }) => {
            let col = module
                .and_then(|sym| vm.find_module_by_symbol(sym))
                .map(|id| vm.heap.module(id))
                .filter(|m| m.sources.len() == 1)
                .and_then(|m| m.source_at(0))
                .map_or(0, |source| crate::diagnostics::line_col(source, span.start).1 as i64);
            [4, i64::from(*line), span.start as i64, span.end as i64, col]
        }
        None => [0; 5],
    };
    Ok(Value::obj(vm.heap.alloc_list(row.into_iter().map(Value::int).collect())))
}

#[telos_native_macros::primitive(Error, "occurrenceFile(_,_)", side = class, visibility = internal)]
pub fn occurrence_file(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    let path = match occurrence_frame_at(vm, args)? {
        Some(FrameRecord::Normal { module, .. }) => vm
            .find_module_by_symbol(*module)
            .map(|id| vm.heap.module(id).path.clone())
            .filter(|p| !p.is_empty()),
        Some(FrameRecord::AwaitBoundary { module: Some(sym), .. }) => vm
            .find_module_by_symbol(*sym)
            .map(|id| vm.heap.module(id).path.clone())
            .filter(|p| !p.is_empty()),
        _ => None,
    };
    let Some(path) = path else {
        return Ok(vm.none_value());
    };
    let text = vm.alloc_string_value(path);
    Ok(crate::primitive::option::wrap_some(vm, text)?)
}

#[telos_native_macros::primitive(Error, "occurrenceLabel(_,_,_)", side = class, visibility = internal)]
pub fn occurrence_label(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    let method = args[2].as_bool() == Some(true);
    let sym = match occurrence_frame_at(vm, args)? {
        Some(FrameRecord::Normal { module, method: name, .. }) => Some(if method { *name } else { *module }),
        Some(FrameRecord::Native { class, selector }) => Some(if method { *selector } else { *class }),
        Some(FrameRecord::FiberBoundary { spawn_file, .. }) => *spawn_file,
        Some(FrameRecord::AwaitBoundary { module, .. }) => *module,
        None => None,
    };
    let label = sym.map_or_else(String::new, |s| vm.resolve_symbol(s).to_string());
    Ok(vm.alloc_string_value(label))
}

#[telos_native_macros::primitive(Error, "rethrowOccurrence(_,_)", side = class, visibility = internal)]
pub fn rethrow_occurrence(vm: &mut VM, _: &Value, args: &[Value]) -> PhResult<Value> {
    let mut captured = occurrence(vm, args[0])?.clone();
    if args[1].as_bool() == Some(true) {
        // Only the observing view grows. Skip the library forwarding frames
        // between the await call and the VM, without walking unrelated callers.
        let observer = vm.heap.fiber(vm.current).seq;
        let caller = vm.frames.iter().rev().find_map(|frame| {
            let closure = vm.heap.closure(frame.closure);
            let module = vm.heap.module(closure.module);
            if module.builtin || vm.universe_module() == Some(closure.module) {
                return None;
            }
            let chunk = &closure.callable.chunk;
            let ip = frame.ip.saturating_sub(1);
            let line = module.source_at(chunk.source_id).map_or(0, |source| chunk.line_at(ip, source));
            Some(FrameRecord::AwaitBoundary {
                observer,
                module: Some(module.name_sym),
                line,
                span: chunk.span_at(ip),
            })
        });
        Arc::make_mut(&mut captured).append(caller.unwrap_or(FrameRecord::AwaitBoundary {
            observer,
            module: None,
            line: 0,
            span: Default::default(),
        }));
    }
    Err(captured.rethrow().into())
}
