use crate::error::{PhResult, RuntimeError, VmDriveError, VmDriveResult};
use crate::heap::ClassObject;
use crate::heap::ModuleObject;
use crate::heap::{ClassId, ObjRef, Object};
use crate::interner::Symbol;
use crate::method::decode_selector;
use crate::value::Value;

use super::VM;

impl VM {
    /// Resolves a canonical builtin class name, including reflection typing
    /// rows kept outside the fixed `CoreClasses` kernel catalog.
    pub fn resolve_builtin_class_name(&self, name: &str) -> Option<ClassId> {
        telos_native_meta::UniverseKey::from_name(name)
            .map(|key| self.universe.classes.resolve(key))
            .or_else(|| self.universe.typing_classes.get(name))
    }

    /// Interns `name`, returning its [`Symbol`].
    pub fn get_or_intern(&mut self, name: &str) -> Symbol {
        self.interner.intern(name)
    }

    /// Resolves `symbol` back to its interned string.
    pub fn resolve_symbol(&self, symbol: Symbol) -> &str {
        self.interner.lookup(symbol)
    }

    /// Allocates an immutable string on the heap and returns it as a [`Value`].
    ///
    /// Native primitives that produce strings (e.g. `toString`, string `+`) use
    /// this to move an owned [`String`] into an
    /// [`Object::Str`] and hand back a
    /// [`Value::obj`](crate::value::Value::obj) handle ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md)).
    pub fn alloc_string_value(&mut self, text: String) -> Value {
        Value::obj(self.heap.alloc_string(text))
    }

    /// Allocates a bare class named `name`, wired only to `superclass`.
    ///
    /// The metaclass link is left unset; callers such as [`Self::create_class`]
    /// patch it. Realizes the allocate-then-patch bootstrap
    /// ([ADR-0009](../../../docs/adr/accepted/0009-handle-arena-heap.md)).
    pub fn create_single_class(&mut self, name: &str, superclass: Option<ClassId>) -> ClassId {
        let id = self.heap.alloc_class(ClassObject::bare(name));
        self.heap.class_mut(id).set_superclass(superclass);
        id
    }

    /// Allocates a runtime class and metaclass pair following the metaclass
    /// parallel rule without inserting into `self.classes`, applying source
    /// field layouts, or registering nominal typing bindings.
    pub fn create_runtime_class_pair(&mut self, display_name: &str, superclass: Option<ClassId>) -> ClassId {
        let metaclass_class = self.universe.classes.metaclass_class;
        let metaclass_superclass = match superclass {
            Some(sc) => self.heap.class(sc).class,
            None => self.universe.classes.class_class,
        };

        let metaclass_name = display_name.to_owned() + ".class";
        let metaclass = self.create_single_class(&metaclass_name, Some(metaclass_superclass));
        self.heap.class_mut(metaclass).set_class(metaclass_class);

        let class = self.create_single_class(display_name, superclass);
        self.heap.class_mut(class).set_class(metaclass);
        if let Some(sc) = superclass {
            if self.heap.class(sc).stratum == crate::heap::InstanceStratum::Value {
                self.heap.class_mut(class).stratum = crate::heap::InstanceStratum::Value;
            }
        }
        class
    }

    /// Ensures `module_ref` owns its synthetic concrete behavioral class (`Module⟨m⟩`).
    pub fn ensure_module_behavior_class(&mut self, module_ref: ObjRef) -> ClassId {
        if let Some(holder) = self.heap.module(module_ref).behavior_class {
            return holder;
        }
        let (kind, display_name) = {
            let module = self.heap.module(module_ref);
            (module.kind, format!("Module<{}>", module.name))
        };
        let superclass = match kind {
            crate::heap::ModuleKind::Module => self.universe.classes.module_class,
            crate::heap::ModuleKind::Package => self.universe.classes.package_class,
        };
        let holder = self.create_runtime_class_pair(&display_name, Some(superclass));
        let metaclass = self.heap.class(holder).class;
        self.finalize_class_base_names(metaclass);
        self.finalize_class_base_names(holder);
        self.heap.module_mut(module_ref).behavior_class = Some(holder);
        holder
    }

    /// Installs an authored or projected module method onto `module_ref`'s behavior holder.
    ///
    /// Module behavior uses the same route/rest validation and one-entry
    /// installation path as class behavior. In particular, a rejected route
    /// arm is never retried as an ordinary direct selector row.
    pub fn install_module_behavior_method(&mut self, module_ref: ObjRef, method: ObjRef) -> PhResult<()> {
        let holder = self.ensure_module_behavior_class(module_ref);
        let closure = {
            let method = self.heap.method_mut(method);
            method.set_holder(holder);
            match method.kind {
                crate::method::MethodKind::Closure(closure) => Some(closure),
                crate::method::MethodKind::Primitive(_)
                | crate::method::MethodKind::ModuleProjection(_)
                | crate::method::MethodKind::RouteHead
                | crate::method::MethodKind::AttributeProvided
                | crate::method::MethodKind::InheritedAlias
                | crate::method::MethodKind::ProxyStub => None,
            }
        };
        // Module functions execute as methods of the canonical synthetic
        // Module<m> behavior. Bind that same holder into the bytecode closure
        // so lexical bottom-intrinsic context and nested blocks agree with
        // MethodObject.holder.
        if let Some(closure) = closure {
            self.heap.closure_mut(closure).lexical_class = Some(holder);
            self.heap.closure_mut(closure).super_anchor = Some(holder);
        }
        let selector = self.heap.method(method).signature.selector;
        self.install_method_binding(holder, selector, method)?;
        self.finalize_class_base_names(holder);
        Ok(())
    }

    /// Allocates and installs a synthetic public projection method onto `module_ref`'s behavior holder.
    pub fn install_module_projection_method(
        &mut self,
        module_ref: ObjRef,
        signature: crate::method::Signature,
        projection: crate::method::ModuleProjection,
    ) -> ObjRef {
        let holder = self.ensure_module_behavior_class(module_ref);
        let origin = crate::method::RuntimeAccessOrigin {
            module: Some(module_ref),
            package: self.heap.module(module_ref).package,
            project: Some(self.heap.module(module_ref).id.project),
        };
        let mut method_obj = crate::method::MethodObject::new(signature, crate::method::MethodKind::ModuleProjection(projection), Some(holder));
        method_obj.visibility = crate::method::MemberVisibility::Public;
        method_obj.origin = origin;
        let method_ref = self.heap.alloc(crate::heap::Object::Method(Box::new(method_obj)));
        self.install_module_behavior_method(module_ref, method_ref)
            .expect("synthetic module projection binding must satisfy ordinary method installation invariants");
        method_ref
    }

    /// Follows the metaclass parallel rule
    /// ([ADR-0002](../../../docs/adr/accepted/0002-metaclass-tower-parallel-rule.md)):
    /// the metaclass `"{name}.class"` is an instance of `Metaclass` whose
    /// superclass is `superclass`'s own metaclass (`Class` if `superclass` is
    /// `None`), and the class itself is an instance of that metaclass with the
    /// requested `superclass`.
    pub fn create_class(&mut self, module: ObjRef, name: &str, superclass: Option<ClassId>) -> ClassId {
        let module_id = self.heap.module(module).id.clone();
        let class = self.create_runtime_class_pair(name, superclass);
        let metaclass = self.heap.class(class).class;
        self.heap.class_mut(class).defining_module = Some(module_id.clone());
        self.heap.class_mut(metaclass).defining_module = Some(module_id.clone());
        let metaclass_name = name.to_owned() + ".class";

        let name_sym = self.interner.intern(name);
        let meta_sym = self.interner.intern(&metaclass_name);

        let class_key = super::ClassKey { module, name: name_sym };
        let inherited_attribute_slots = superclass
            .map(|parent| self.heap.class(parent).uninitialized_attribute_slots.as_ref())
            .unwrap_or_default();
        let own_attribute_slots = self
            .field_layouts
            .get(&class_key)
            .into_iter()
            .flat_map(|layout| layout.hidden_attribute_slots.values());
        self.heap.class_mut(class).uninitialized_attribute_slots = inherited_attribute_slots.iter().chain(own_attribute_slots).copied().collect();
        if let Some(layout) = self.field_layouts.get(&class_key).cloned() {
            self.heap.class_mut(class).is_base = layout.is_base;
            self.heap.class_mut(metaclass).is_base = layout.is_base;
            self.heap.class_mut(class).field_slots = layout.field_slots;
            self.heap.class_mut(class).field_count = layout.field_count;
            self.heap.class_mut(class).immutable_instance_slots = layout.immutable_instance_slots;
            self.heap.class_mut(class).immutable_static_slots = layout.immutable_static_slots.clone();
            self.heap.class_mut(metaclass).field_slots = layout.static_field_slots;
            self.heap.class_mut(metaclass).field_count = layout.static_field_count;
            let mut static_slots = vec![Value::nil(); layout.static_field_count as usize];
            for slot in layout.immutable_static_slots {
                if let Some(value) = static_slots.get_mut(slot as usize) {
                    *value = Value::uninitialized_binding();
                }
            }
            self.heap.class_mut(class).static_slots = static_slots.into_boxed_slice();
        }
        debug_assert_eq!(
            self.heap.class(class).is_base,
            self.heap.class(metaclass).is_base,
            "a generated metaclass must mirror its instance class's inheritance policy"
        );
        debug_assert!(
            !self.heap.class(metaclass).is_abstract,
            "abstractness belongs to the instance class, not its class object"
        );

        let meta_key = super::ClassKey { module, name: meta_sym };
        self.classes.insert(class_key, class);
        self.classes.insert(meta_key, metaclass);

        if let Some(declaration) = self.typing_registry.declaration_identity(&module_id, name).cloned() {
            self.typing_registry.register_nominal_binding(declaration, class);
        }

        class
    }

    /// Checks a superclass at a Telos class-declaration boundary.
    ///
    /// Low-level Rust class-pair builders remain available to bootstrap and
    /// trusted runtime synthesis; source bytecode and artifact preallocation
    /// must pass through this policy check before creating a declared class.
    pub(crate) fn validate_declared_superclass(&self, module: ObjRef, superclass: ClassId) -> Result<(), RuntimeError> {
        let parent = self.heap.class(superclass);
        if !parent.is_base {
            return Err(RuntimeError::InvalidSuperClass(format!("{} (not declared as a base class)", parent.name)));
        }

        let sealed_owner = self
            .sealed_classes
            .iter()
            .find_map(|(key, owner)| (self.classes.get(key) == Some(&superclass)).then_some(*owner));
        // Sealing closes a VM-owned hierarchy to user code. The Universe's own
        // modules declare the concrete members of that hierarchy (`Closure`,
        // `Family`, `Proceed`, ...) in sibling source modules.
        if sealed_owner.is_some_and(|owner| owner != module) && !self.is_privileged_universe_module(module) {
            return Err(RuntimeError::InvalidSuperClass(format!("{} (sealed to another module)", parent.name)));
        }
        Ok(())
    }

    /// Allocates one artifact-authorized class early enough for portable
    /// semantic recipes to resolve its exact nominal runtime identity.
    ///
    /// The ordinary source `Class` opcode does not consult this table unless
    /// an entry was installed here; preallocation is therefore an artifact-only
    /// bootstrap seam, not class reopening or name-based reuse.
    pub(crate) fn preallocate_artifact_class(&mut self, module: ObjRef, name: &str, superclass: Option<ClassId>) -> Result<ClassId, RuntimeError> {
        let name_sym = self.interner.intern(name);
        let key = super::ClassKey { module, name: name_sym };
        if self.artifact_preallocated_classes.contains_key(&key) {
            return Err(RuntimeError::Internal(format!("artifact class {name} was preallocated twice")));
        }
        if self.classes.contains_key(&key) {
            return Err(RuntimeError::Internal(format!(
                "artifact class {name} collides with an already materialized runtime class"
            )));
        }
        if let Some(superclass) = superclass {
            self.validate_declared_superclass(module, superclass)?;
        }
        let class = self.create_class(module, name, superclass);
        self.artifact_preallocated_classes.insert(key, class);
        Ok(class)
    }

    /// Consumes an exact artifact preallocation for the defining runtime
    /// operation. The entry is retained on mismatch so a bad initializer cannot
    /// destroy the authority before reporting the invariant failure.
    pub(crate) fn consume_artifact_preallocated_class(
        &mut self,
        module: ObjRef,
        name: Symbol,
        expected_superclass: Option<ClassId>,
    ) -> Result<Option<ClassId>, RuntimeError> {
        let key = super::ClassKey { module, name };
        let Some(&class) = self.artifact_preallocated_classes.get(&key) else {
            return Ok(None);
        };
        let actual_superclass = self.heap.class(class).superclass;
        if actual_superclass != expected_superclass {
            return Err(RuntimeError::Internal(format!(
                "artifact preallocated class {} has superclass {:?}, initializer requested {:?}",
                self.resolve_symbol(name),
                actual_superclass,
                expected_superclass
            )));
        }
        self.artifact_preallocated_classes.remove(&key);
        Ok(Some(class))
    }

    /// Allocates a source-class instance with explicitly uninitialized immutable
    /// fields and hidden attribute slots.
    pub(crate) fn allocate_class_instance(&mut self, class: ClassId) -> ObjRef {
        let class_object = self.heap.class(class);
        let field_count = class_object.field_count;
        let mut instance = crate::heap::InstanceObject::new(class, field_count);
        for &slot in class_object
            .immutable_instance_slots
            .iter()
            .chain(class_object.uninitialized_attribute_slots.iter())
        {
            if let Some(value) = instance.slots.get_mut(usize::from(slot)) {
                *value = Value::uninitialized_binding();
            }
        }
        self.heap.alloc(Object::Instance(instance))
    }

    /// Allocates an ad-hoc module with a synthetic identity and registers it.
    pub fn create_module(&mut self, logical_name: &str, abs_path: &str) -> ObjRef {
        let mut ids = telos_modules::SyntheticProjectIdAllocator;
        let path = telos_modules::ModuleComponent::from_identifier(logical_name)
            .map(|c| telos_modules::ModulePath::from_components(vec![c]))
            .unwrap_or_else(|_| telos_modules::ModulePath::root());
        let id = telos_modules::ModuleId::synthetic(ids.allocate(), path);
        self.create_module_with_id(id, crate::heap::ModuleKind::Module, logical_name, abs_path)
    }

    /// Allocates a module with semantic identity and registers it in the module registry.
    pub fn create_module_with_id(&mut self, id: telos_modules::ModuleId, kind: crate::heap::ModuleKind, logical_name: &str, abs_path: &str) -> ObjRef {
        let module_sym = self.interner.intern(logical_name);
        let module = ModuleObject::new(id.clone(), kind, logical_name.to_string(), module_sym, abs_path.to_string(), None, false);
        let obj_ref = self.heap.alloc(Object::Module(Box::new(module)));
        self.ensure_module_behavior_class(obj_ref);
        self.module_registry.insert(
            id,
            crate::modules::ModuleRecord::prepared(
                obj_ref,
                crate::modules::registry::RuntimeProgramId(0),
                crate::modules::registry::ModulePlanFingerprint(0),
            ),
        );
        obj_ref
    }

    /// Defines global `name_sym = val` directly on `module`.
    ///
    /// # Errors
    ///
    /// Propagates [`ModuleObject::define`](crate::heap::ModuleObject::define)
    /// errors (e.g. too many globals).
    pub fn define_global(&mut self, module: ObjRef, name_sym: Symbol, val: Value) -> PhResult<usize> {
        self.heap.module_mut(module).define(name_sym, val)
    }

    /// Allocates a compiled [`SelectorPatternObject`](crate::heap::SelectorPatternObject) on the heap.
    pub fn alloc_selector_pattern(&mut self, pattern: telos_common::selector::SelectorPattern) -> ObjRef {
        let pattern_obj = crate::heap::SelectorPatternObject::compile(pattern, &mut self.interner);
        self.heap.alloc(Object::SelectorPattern(Box::new(pattern_obj)))
    }

    /// Creates a user class `name` with its own metaclass and wires the tower.
    ///
    /// Rebuilds `class_id`'s [`base_names`](crate::heap::ClassObject::base_names)
    /// index from scratch (selectors.md §3.1, U16-Open): its own directly
    /// bound methods' base names, merged with its superclass's
    /// already-finalized (and thus already-flattened) index.
    ///
    /// Idempotent — safe to call repeatedly (once per kernel row at
    /// bootstrap, `VM::bind_primordial_universe`; again on every `.telos` class body or
    /// reopen, [`crate::bytecode::Bytecode::FinalizeClass`])
    /// since it always recomputes from the row's current
    /// [`methods`](crate::heap::ClassObject::methods) table rather than
    /// accumulating onto the prior index. Requires the superclass to already
    /// be finalized — every caller (the kernel bootstrap's dependency order,
    /// the compiler's single top-down class-compile pass) upholds that.
    pub fn finalize_class_base_names(&mut self, class_id: ClassId) {
        let (own_selectors, superclass): (Vec<Symbol>, Option<ClassId>) = {
            let class = self.heap.class(class_id);
            (class.methods.keys().copied().collect(), class.superclass)
        };
        let mut merged: std::collections::HashMap<Symbol, Vec<Symbol>> = match superclass {
            Some(sc) => self.heap.class(sc).base_names.clone(),
            None => std::collections::HashMap::new(),
        };
        for selector in own_selectors {
            let selector_str = self.resolve_symbol(selector).to_string();
            let (name, _labels, _kind) = decode_selector(&selector_str);
            let name_sym = self.interner.intern(&name);
            let bucket = merged.entry(name_sym).or_default();
            if !bucket.contains(&selector) {
                bucket.push(selector);
            }
        }
        self.heap.class_mut(class_id).base_names = merged;
    }

    /// Maps a native RuntimeError to its surface kind Symbol value, if applicable.
    pub fn error_kind_symbol(&mut self, err: &RuntimeError) -> Option<Value> {
        let sym_str = match err {
            RuntimeError::DivideByZero => "divideByZero",
            RuntimeError::NonFiniteNumber(_) => "nonFiniteNumber",
            RuntimeError::NumericLimit(_) => "numericLimit",
            RuntimeError::InvalidShift(_) => "invalidShift",
            RuntimeError::InvalidBitIndex(_) => "invalidBitIndex",
            RuntimeError::UndefinedNumericOperation(_) => "undefinedNumericOperation",
            RuntimeError::ConcurrentMutation { .. } => "concurrentMutation",
            RuntimeError::SelectorPatternMismatch(_) => "selectorPatternMismatch",
            RuntimeError::UnsupportedOperation(_) => "unsupportedOperation",
            RuntimeError::InvalidCompareReturn { .. } => "invalidCompareReturn",
            RuntimeError::StrictZipLengthMismatch => "strictZipLengthMismatch",
            RuntimeError::PatternMismatch => "patternMismatch",
            RuntimeError::DepthExceeded { .. } => "depthExceeded",
            RuntimeError::DeadFrameError => "deadFrame",
            RuntimeError::NumericConversion { .. } => "numericConversion",
            RuntimeError::NumericOverflow { .. } => "numericOverflow",
            RuntimeError::NumericText { .. } => "numericText",
            RuntimeError::AbstractClass { .. } => "abstractClass",
            RuntimeError::InvalidHash { .. } => "invalidHash",
            RuntimeError::Type { .. }
            | RuntimeError::TypeConversion { .. }
            | RuntimeError::Arity { .. }
            | RuntimeError::InstantiateNonClass { .. }
            | RuntimeError::AccessFieldsNonInstance { .. }
            | RuntimeError::IncompatibleMethodLayout { .. } => "type",
            _ => return None,
        };
        let sym = self.interner.intern(sym_str);
        Some(Value::symbol(sym))
    }

    /// Converts a native numeric `RuntimeError` into a surface `RuntimeError::Raise`
    /// carrying an `Error` instance with the correct `kind` symbol.
    ///
    /// This is the **single numeric-error construction path** (U-NUMBERS-05 §1):
    /// every numeric failure goes through here so the surface `error.kind` is
    /// always set at the moment of raise, not deferred to a fiber-boundary wrap.
    pub fn raise_numeric_error(&mut self, err: RuntimeError) -> crate::error::PhError {
        let error = crate::error::PhError::Runtime(err);
        match self.try_capture_error_value(&error) {
            Ok(value) => Self::raise_structured(value, error.to_string()).into(),
            Err(non_guest) => non_guest,
        }
    }

    /// Materialize only an already classified guest failure. Handler and
    /// fiber boundaries use the same payload and native kind policy.
    ///
    /// Non-guest outcomes (`RuntimeError::Internal`, host I/O, parser/compiler,
    /// module-initialization, or private `NativeDecline`) are never wrapped
    /// into catchable guest `Error` instances.
    pub(super) fn try_capture_error_value(&mut self, failure: &crate::error::PhError) -> PhResult<Value> {
        if !failure.is_catchable_guest_failure() {
            return Err(failure.clone());
        }
        if let Some(value) = failure.raised_value() {
            return Ok(value);
        }
        let failure = failure.underlying();
        let class = self.universe.classes.error_class;
        let mut instance = crate::heap::InstanceObject::new(class, self.heap.class(class).field_count);
        instance.slots[0] = self.alloc_string_value(failure.to_string());
        if let crate::error::PhError::Runtime(err) = failure
            && let Some(kind) = self.error_kind_symbol(err)
        {
            instance.slots[1] = kind;
        }
        Ok(Value::obj(self.heap.alloc(Object::Instance(instance))))
    }

    /// Snapshot the producer before a callback floor is unwound. A miss or
    /// a second cleanup reuses the captured records without another stack walk.
    pub(super) fn capture_guest_raise(&mut self, failure: crate::error::PhError, payload: Value, floor: usize) -> crate::error::PhError {
        self.capture_guest_raise_at(failure, payload, floor, None)
    }

    pub(super) fn capture_guest_raise_at(
        &mut self,
        failure: crate::error::PhError,
        payload: Value,
        floor: usize,
        initiating_site: Option<crate::error::FrameRecord>,
    ) -> crate::error::PhError {
        use crate::error::{DiagnosticOccurrence, FrameRecord, PhError, RaiseSite};
        use std::sync::Arc;

        let (failure, native) = failure.into_underlying();
        let mut raised = match failure {
            PhError::Runtime(raised @ RuntimeError::Raise { .. }) => raised,
            other => Self::raise_structured(payload, other.to_string()),
        };
        if let RuntimeError::Raise { traceback, rendered, help, .. } = &mut raised
            && traceback.is_none()
        {
            let limit = self.diagnostic_frame_limit.min(DiagnosticOccurrence::MAX_FRAMES);
            // Keep the innermost activations. Even with tracing disabled we
            // retain the exact throw site independently of the frame budget.
            let capacity = limit.saturating_sub(usize::from(native.is_some()));
            let start = floor.max(self.frames.len().saturating_sub(capacity.max(1)));
            let mut frames = self.capture_frames(start);
            let native = native.map(|origin| FrameRecord::Native {
                class: origin.class,
                selector: origin.selector,
            });
            let origin = initiating_site.or_else(|| frames.last().cloned()).or_else(|| native.clone());
            let extraction_caller = self.extraction_caller(&frames);
            let truncated = self.frames.len().saturating_sub(floor) + usize::from(native.is_some()) > limit;
            frames.truncate(capacity);
            if let Some(record) = native
                && limit > 0
            {
                frames.push(record);
            }
            *traceback = Some(Arc::new(DiagnosticOccurrence {
                site: Arc::new(RaiseSite {
                    error: payload,
                    rendered: rendered.clone(),
                    help: help.clone(),
                    origin,
                    extraction_caller,
                    fiber: self.heap.fiber(self.current).seq,
                }),
                frames: Arc::new(frames),
                displaced: None,
                displaced_cut: false,
                truncated,
                limit,
            }));
        }
        PhError::Runtime(raised)
    }

    /// Prefer the immediate caller only for the actual Universe helper
    /// activation. Retain no object handles and respect the trace budget.
    fn extraction_caller(&self, frames: &[crate::error::FrameRecord]) -> Option<Box<crate::error::FrameRecord>> {
        let [.., caller, _] = frames else {
            return None;
        };
        let mut label = caller.clone();
        let crate::error::FrameRecord::Normal { span, .. } = &mut label else {
            return None;
        };
        *span = self.frames.last()?.extraction_range()?;
        Some(Box::new(label))
    }

    /// Pushes a call frame, refusing once the `.telos` call-depth ceiling is reached.
    ///
    /// Every recursive frame push goes through here so the ceiling cannot be
    /// bypassed by a new call site
    /// ([PDR-0007](../../../docs/decisions/0007-bounded-call-depth-and-native-reentrancy.md) §1).
    ///
    /// # Errors
    ///
    /// [`RuntimeError::DepthExceeded`] when the frame stack is already at
    /// [`MAX_CALL_DEPTH`](crate::vm::MAX_CALL_DEPTH).
    pub(crate) fn push_frame(&mut self, frame: crate::frame::CallFrame) -> PhResult<()> {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.frame_push += 1);
        if self.frames.len() >= crate::vm::MAX_CALL_DEPTH {
            return Err(RuntimeError::DepthExceeded {
                what: "call depth",
                limit: crate::vm::MAX_CALL_DEPTH,
            }
            .into());
        }
        self.validate_runtime_intrinsic_entry_guards(&frame)?;
        let armed = self.pending_candidate_probe.filter(|pending| pending.frames_before == self.frames.len());
        #[cfg(feature = "runtime-counters")]
        self.count_frame_push(&frame);
        self.frames.push(frame);
        if let Some(pending) = armed {
            self.pending_candidate_probe = None;
            if let Some(candidate) = self.current_frame_token() {
                self.push_bilateral_probe(
                    candidate,
                    pending.decline_ip,
                    pending.stack_base,
                    pending.frames_before,
                    crate::vm::control::ControlDestination::StackOperand {
                        target_index: pending.stack_base,
                    },
                    pending.source_range,
                );
            }
        }
        Ok(())
    }

    /// Checks the native re-entrancy ceiling before a recursive `run_until`.
    ///
    /// This counter is checked *before* recursing, not after: each native re-entry
    /// consumes a real Rust stack frame, and overflowing that aborts the process —
    /// there is no after (PDR-0007 §4).
    ///
    /// # Errors
    ///
    /// [`RuntimeError::DepthExceeded`] when already at
    /// [`MAX_NATIVE_REENTRY`](crate::vm::MAX_NATIVE_REENTRY).
    pub(crate) fn check_native_reentry(&self) -> PhResult<()> {
        if self.native_reentry_depth >= crate::vm::MAX_NATIVE_REENTRY {
            return Err(RuntimeError::DepthExceeded {
                what: "native re-entrancy depth",
                limit: crate::vm::MAX_NATIVE_REENTRY,
            }
            .into());
        }
        Ok(())
    }

    /// Checks the native primitive activation ceiling before invoking another
    /// Rust native body.
    pub(crate) fn check_native_activation(&self) -> PhResult<()> {
        if self.native_activation_depth >= crate::vm::MAX_NATIVE_ACTIVATION_DEPTH {
            return Err(RuntimeError::DepthExceeded {
                what: "native activation depth",
                limit: crate::vm::MAX_NATIVE_ACTIVATION_DEPTH,
            }
            .into());
        }
        Ok(())
    }

    /// Discards all execution state at a REPL cell boundary, closing any open
    /// upvalues first (U-REPL §D10).
    ///
    /// Raw module entry performs the same close-before-truncate cleanup through
    /// `unwind_to`; callers that need traceback capture before teardown should
    /// use this cell boundary, which reports first and unwinds second.
    pub fn unwind_cell(&mut self) {
        self.unwind_to(0, 0);
    }

    /// Runs a compiled cell top-level closure within `module`, returning its value,
    /// and unwinding execution state at the cell boundary (U-REPL §D1, §D10).
    pub fn run_cell(&mut self, module: ObjRef, closure: ObjRef) -> VmDriveResult<Value> {
        let frame = self.new_call_frame(closure, crate::frame::CallContext::Module { module }, 0, 0, None);
        self.push_frame(frame)?;

        // Report *before* unwinding. `unwind_cell` truncates `frames` to zero, and
        // `runtime_error` builds its traceback by walking exactly that vector — so a
        // caller that reported after `run_cell` returned always rendered an empty
        // traceback, which is what every REPL runtime error did
        // (PDR-0008 §2). `runtime_error` always returns `Err`, so the `map` only
        // adjusts the type.
        let res = match self.run() {
            Ok(value) => Ok(value),
            Err(VmDriveError::Guest(err)) => self.runtime_error(err).map(|()| Value::nil()).map_err(Into::into),
            Err(res @ VmDriveError::Resource(_)) => {
                self.ready_queue.clear();
                Err(res)
            }
            Err(fatal @ VmDriveError::Fatal(_)) => Err(fatal),
        };

        self.unwind_cell();
        res
    }

    /// Runs a single compiled cell inside `module` without printing runtime diagnostics to
    /// the VM output stream, returning the raw [`VmDriveError`] so an embedding host can format
    /// structured diagnostics cleanly.
    pub fn run_cell_quiet(&mut self, module: ObjRef, closure: ObjRef) -> VmDriveResult<Value> {
        let frame = self.new_call_frame(closure, crate::frame::CallContext::Module { module }, 0, 0, None);
        self.push_frame(frame)?;

        let res = match self.run() {
            Ok(value) => Ok(value),
            Err(err @ VmDriveError::Guest(_)) => Err(err),
            Err(res @ VmDriveError::Resource(_)) => {
                self.ready_queue.clear();
                Err(res)
            }
            Err(fatal @ VmDriveError::Fatal(_)) => Err(fatal),
        };

        self.unwind_cell();
        res
    }

    /// Installs cooperative execution budget and cancellation control for subsequent drives.
    pub fn set_execution_control(
        &mut self,
        budget: crate::vm::execution_control::ExecutionBudget,
        cancellation: crate::vm::execution_control::ExecutionCancellation,
    ) {
        let baseline = self.heap.refresh_live_estimated_bytes();
        self.execution_control = Some(crate::vm::execution_control::ExecutionControl::new(budget, cancellation, baseline));
    }

    /// Clears any installed cooperative execution control.
    pub fn clear_execution_control(&mut self) {
        self.execution_control = None;
    }

    /// Returns a summary of loaded classes without triggering any telos dispatch or heap scan.
    pub fn visit_loaded_classes<F>(&self, mut f: F)
    where
        F: FnMut(crate::heap::ClassId, &crate::heap::ClassObject),
    {
        for &class_id in self.classes.values() {
            if let Some(crate::heap::Object::Class(class_obj)) = self.heap.try_get(class_id) {
                f(class_id, class_obj);
            }
        }
    }

    #[inline]
    pub(crate) fn check_execution_control(&mut self) -> VmDriveResult<()> {
        crate::vm_counter!(self, safepoint.check_execution_control_entries);
        if self.execution_control.is_none() {
            return Ok(());
        }
        crate::vm_counter!(self, safepoint.active_execution_control_entries);
        let mut deadline_clock_read = false;
        let charge_result = self
            .execution_control
            .as_mut()
            .expect("execution control checked above")
            .charge_step(&mut deadline_clock_read);
        if deadline_clock_read {
            crate::vm_counter!(self, safepoint.deadline_checks);
        }
        charge_result?;
        let control = self.execution_control.as_ref().expect("execution control remains active");
        let limit = control.allocation_limit();
        let baseline = control.allocation_baseline();
        let steps = control.steps();
        if let Some(limit) = limit {
            let live = if steps % 256 == 0 {
                crate::vm_counter!(self, safepoint.refresh_live_estimated_bytes);
                self.heap.refresh_live_estimated_bytes()
            } else {
                self.heap.live_estimated_bytes()
            };
            let delta = live.saturating_sub(baseline);
            if delta > limit {
                self.force_gc();
                let post_gc_live = self.heap.refresh_live_estimated_bytes();
                let post_gc_delta = post_gc_live.saturating_sub(baseline);
                if post_gc_delta > limit {
                    return Err(crate::error::VmResourceTermination::AllocationBudgetExceeded { limit, used: post_gc_delta }.into());
                }
            }
        }
        Ok(())
    }

    /// Captures a slice of stack frames as `FrameRecord`s.
    pub fn capture_frames(&mut self, start_idx: usize) -> Vec<crate::error::FrameRecord> {
        let mut records = Vec::new();
        let end_idx = self.frames.len();
        for idx in start_idx..end_idx {
            let frame = &self.frames[idx];
            let closure = self.heap.closure(frame.closure);
            let module_id = closure.module;
            let module = self.heap.module(module_id);
            let module_sym = module.name_sym;

            let is_main = matches!(frame.context, crate::frame::CallContext::Module { module: ctx_module } if ctx_module == closure.module)
                && closure.callable.name_sym == module.name_sym;
            let method_sym = if is_main {
                self.interner.intern("<main>")
            } else if let Some(token) = frame.home_frame_token {
                let enclosing = self
                    .frames
                    .get(token.frame_index)
                    .filter(|home| home.generation == token.generation)
                    .map(|home| self.heap.closure(home.closure).callable.name_sym)
                    .unwrap_or(closure.callable.name_sym);
                let enclosing_str = self.resolve_symbol(enclosing);
                let name_str = format!("<closure in {}>", enclosing_str);
                self.interner.intern(&name_str)
            } else {
                closure.callable.name_sym
            };

            let span_index = frame.ip.saturating_sub(1);
            let span = closure.callable.chunk.span_at(span_index);
            let source = module.source_at(closure.callable.chunk.source_id);
            let line = source.as_ref().map_or(0, |text| closure.callable.chunk.line_at(span_index, text));

            records.push(crate::error::FrameRecord::Normal {
                module: module_sym,
                method: method_sym,
                line,
                span,
                source_id: closure.callable.chunk.source_id,
            });
        }
        records
    }

    /// Captures the parked frames of `fiber_ref` as `FrameRecord`s.
    pub fn capture_parked_frames(&mut self, fiber_ref: ObjRef) -> Vec<crate::error::FrameRecord> {
        self.parked_frame_suffix(fiber_ref, usize::MAX)
    }

    pub(super) fn parked_frame_suffix(&mut self, fiber_ref: ObjRef, limit: usize) -> Vec<crate::error::FrameRecord> {
        let mut records = Vec::new();
        let fiber = self.heap.fiber(fiber_ref);
        let end_idx = fiber.frames.len();
        for idx in end_idx.saturating_sub(limit)..end_idx {
            let frame = &fiber.frames[idx];
            let closure = self.heap.closure(frame.closure);
            let module_id = closure.module;
            let module = self.heap.module(module_id);
            let module_sym = module.name_sym;

            let is_main = matches!(frame.context, crate::frame::CallContext::Module { module: ctx_module } if ctx_module == closure.module)
                && closure.callable.name_sym == module.name_sym;
            let method_sym = if is_main {
                self.interner.intern("<main>")
            } else if let Some(token) = frame.home_frame_token {
                let enclosing = fiber
                    .frames
                    .get(token.frame_index)
                    .filter(|home| home.generation == token.generation)
                    .map(|home| self.heap.closure(home.closure).callable.name_sym)
                    .unwrap_or(closure.callable.name_sym);
                let enclosing_str = self.resolve_symbol(enclosing);
                let name_str = format!("<closure in {}>", enclosing_str);
                self.interner.intern(&name_str)
            } else {
                closure.callable.name_sym
            };

            let span_index = frame.ip.saturating_sub(1);
            let span = closure.callable.chunk.span_at(span_index);
            let source = module.source_at(closure.callable.chunk.source_id);
            let line = source.as_ref().map_or(0, |text| closure.callable.chunk.line_at(span_index, text));

            records.push(crate::error::FrameRecord::Normal {
                module: module_sym,
                method: method_sym,
                line,
                span,
                source_id: closure.callable.chunk.source_id,
            });
        }
        records
    }
}

#[cfg(test)]
mod artifact_preallocation_tests {
    use super::*;

    #[test]
    fn module_behavior_installation_binds_method_and_closure_to_same_synthetic_holder() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("module_behavior_context_test", "artifact://module-behavior-context");
        let selector = vm.get_or_intern("stub");
        let closure = vm.compile_closure(module, "42\n").expect("module function body compiles");
        let signature = crate::method::Signature::new(selector, crate::method::SignatureKind::Getter, 0);
        let method = vm.heap.alloc(crate::heap::Object::Method(Box::new(crate::method::MethodObject::new_single(
            signature,
            crate::method::MethodKind::Closure(closure),
        ))));

        vm.install_module_behavior_method(module, method).expect("module behavior installs");

        let holder = vm.heap.module(module).behavior_class();
        assert_eq!(vm.heap.method(method).holder, Some(holder));
        assert_eq!(
            vm.heap.closure(closure).lexical_class,
            Some(holder),
            "bottom-intrinsic holder context must agree with MethodObject.holder"
        );
        assert_eq!(
            vm.heap.closure(closure).super_anchor,
            Some(holder),
            "nested lexical blocks inherit the canonical module behavior anchor"
        );
    }

    #[test]
    fn artifact_class_preallocation_is_exact_superclass_checked_and_one_shot() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("artifact_preallocation_test", "artifact://preallocation-test");
        let object = vm.universe.classes.object_class;
        let wrong_superclass = vm.universe.classes.class_class;

        let class = vm
            .preallocate_artifact_class(module, "Fixture", Some(object))
            .expect("artifact class preallocates");
        let name = vm.interner.intern("Fixture");
        let key = crate::vm::ClassKey { module, name };
        assert_eq!(vm.classes.get(&key).copied(), Some(class));

        assert!(
            vm.consume_artifact_preallocated_class(module, name, Some(wrong_superclass)).is_err(),
            "wrong initializer superclass must not consume preallocation authority"
        );
        assert_eq!(
            vm.consume_artifact_preallocated_class(module, name, Some(object))
                .expect("matching superclass consumes preallocation"),
            Some(class)
        );
        assert_eq!(
            vm.consume_artifact_preallocated_class(module, name, Some(object))
                .expect("consumed authority becomes ordinary source allocation path"),
            None
        );
        assert_eq!(vm.classes.get(&key).copied(), Some(class));
    }
}
