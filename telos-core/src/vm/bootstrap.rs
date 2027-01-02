use crate::error::{PhResult, VmDriveResult};
use crate::heap::Object;
use crate::universe::Universe;
use crate::value::Value;
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

macro_rules! trace_semantic_bootstrap {
    ($($arg:tt)*) => {
        if std::env::var_os("TELOS_TRACE_SEMANTIC_BOOTSTRAP").is_some() {
            eprintln!("[semantic bootstrap trace] {}", format_args!($($arg)*));
        }
    };
}

#[cfg(test)]
use std::cell::Cell;
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{NativeInstallMode, RuntimeIo, RuntimeOutput, StdoutOutput, VM};

#[cfg(test)]
pub(crate) static UNIVERSE_AST_COMPILATIONS: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
pub(crate) static UNIVERSE_INITIALIZER_EXECUTIONS: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
thread_local! {
    static COUNT_UNIVERSE_BOOTSTRAP: Cell<bool> = const { Cell::new(false) };
}

impl VM {
    /// Creates a new VM: builds the heap, bootstraps the kernel tower, and
    /// installs the Universe package and native primitives.
    pub fn new() -> Self {
        Self::new_with_native_install_mode(NativeInstallMode::DescriptorOnly)
    }

    /// Creates a fully bootstrapped VM whose stdout is sent to `output` and
    /// stderr to the default process stderr sink.
    pub fn new_with_output(output: Box<dyn RuntimeOutput>) -> Self {
        Self::try_new_with_output(output).unwrap_or_else(|error| panic!("{error}"))
    }

    /// Creates a fully bootstrapped VM without panicking on bootstrap failure.
    pub fn try_new_with_output(output: Box<dyn RuntimeOutput>) -> Result<Self, crate::error::VmBootstrapError> {
        Self::try_new_with_native_install_mode_and_output(NativeInstallMode::DescriptorOnly, output)
    }

    /// Creates a fully bootstrapped VM with explicit stdout and stderr sinks.
    pub fn new_with_io(stdout: Box<dyn RuntimeOutput>, stderr: Box<dyn RuntimeOutput>) -> Self {
        let mut vm = Self::new_with_output(stdout);
        vm.set_stderr(stderr);
        vm
    }

    /// Creates a fully bootstrapped VM with explicit stdout and stderr sinks
    /// without panicking on bootstrap failure.
    pub fn try_new_with_io(stdout: Box<dyn RuntimeOutput>, stderr: Box<dyn RuntimeOutput>) -> Result<Self, crate::error::VmBootstrapError> {
        let mut vm = Self::try_new_with_output(stdout)?;
        vm.set_stderr(stderr);
        Ok(vm)
    }

    /// Creates a fresh VM execution kernel without native or source Universe
    /// bootstrap.
    pub fn new_kernel() -> Self {
        Self::new_kernel_with_output(Box::new(StdoutOutput))
    }

    /// Creates a fresh VM execution kernel with explicit stdout and stderr sinks.
    pub fn new_kernel_with_io(stdout: Box<dyn RuntimeOutput>, stderr: Box<dyn RuntimeOutput>) -> Self {
        let mut vm = Self::new_kernel_with_output(stdout);
        vm.set_stderr(stderr);
        vm
    }

    pub(crate) fn new_kernel_with_output(output: Box<dyn RuntimeOutput>) -> Self {
        crate::perf_span!(telos_observability::PerfPhase::VmKernel, || {
            let interner = crate::interner::Interner::with_capacity(100);
            let mut heap = crate::heap::Heap::new();
            let universe = Universe::new(&mut heap);
            // The root fiber (ADR-0030 §1): already `Running`, no entry — its
            // live state is `VM::frames`/`stack`/`open_upvalues` from the start,
            // so this alloc is bookkeeping only, not a behavior change (D-FIB-4,
            // Phase 1 is a pure refactor).
            let current = heap.alloc(Object::Fiber(Box::new(crate::heap::FiberObject::root())));

            let mut vm = Self {
                heap,
                frames: Vec::with_capacity(256),
                stack: Vec::with_capacity(1024),
                control_stack: crate::vm::control::ControlStack::new(),
                current,
                root_fiber: current,
                expectation_observer: None,
                switch_pending: false,
                native_reentry_depth: 0,
                native_activation_depth: 0,
                native_candidate_boundary: None,
                lifecycle: crate::vm::fatal::VmLifecycle::Live,
                pending_candidate_probe: None,
                bilateral_dispatch_world: None,
                initializing_hidden_slots: std::collections::HashSet::new(),
                compiler_internal_dispatch_depth: 0,
                native_method_contexts: Vec::new(),
                native_reentry_owners: Vec::new(),
                next_native_activation_id: 0,
                interner,
                reflection_cache: crate::modules::ReflectionCache::new(),
                start_time: Instant::now(),
                timezone_adapter: crate::timezone::TimeZoneAdapter::new(),
                io: RuntimeIo::with_stdout(output),
                host_variables: std::collections::BTreeMap::new(),
                launch_context: crate::vm::ProgramLaunchContext::default(),
                host_event_sink: None,
                module_registry: crate::modules::ModuleRegistry::new(),
                typing_registry: crate::typing::RuntimeTypingRegistry::new(),
                pending_metadata_pool: None,
                pending_metadata_project_universe: None,
                pending_route_arm_lowering: std::collections::BTreeMap::new(),
                runtime_type_environments: crate::typing::RuntimeTypeEnvironmentRegistry::new(),
                runtime_conformance_environments: crate::typing::RuntimeConformanceEnvironmentRegistry::new(),
                runtime_existential_evidence: crate::typing::conformance_environment::RuntimeExistentialEvidenceRegistry::new(),
                storage_representations: crate::vm::attribute::RepresentationRuntimeRegistry::new(),
                detached_method_objects: HashMap::new(),
                display_witness_callables: HashMap::new(),
                debug_witness_callables: HashMap::new(),
                runtime_typing_context: crate::typing::TypingContextData::new(Box::new([])),
                runtime_roots: None,
                universe_bootstrap_measurement: crate::vm::UniverseBootstrapMeasurement::default(),
                #[cfg(any(test, feature = "test-timings"))]
                bootstrap_timing: crate::instrumentation::VmBootstrapTiming::default(),
                privileged_modules: std::collections::HashSet::new(),
                semantic_roots: None,
                artifact_intrinsic_authority: None,
                classes: HashMap::new(),
                artifact_preallocated_classes: HashMap::new(),
                kernel_class_names: std::collections::HashSet::new(),
                prelude_bindings: HashMap::new(),
                prelude_variant_bindings: HashMap::new(),
                universe,
                next_frame_generation: 0,
                // The root fiber's `seq` is hardcoded to 1 (`FiberObject::root`); the
                // first spawned fiber gets 2 (traceback implementation spec §6).
                next_fiber_seq: 2,
                fiber_spawn_line: Default::default(),
                world_version: 0,
                dispatch_world: std::sync::Arc::new(crate::vm::dispatch_world::DispatchWorld::empty(0)),
                retired_dispatch_worlds: Vec::new(),
                family_publication_leases: Vec::new(),
                open_upvalues: BTreeMap::new(),
                ready_queue: std::collections::VecDeque::new(),
                scheduler_drivers: Vec::new(),
                unhandled_scheduler_failures: std::collections::VecDeque::new(),
                next_scheduler_failure_seq: 0,
                temp_roots: Vec::new(),
                field_layouts: HashMap::new(),
                class_parents: HashMap::new(),
                sealed_classes: HashMap::new(),
                checking: std::collections::HashSet::new(),
                compile_mode: crate::compiler::attributes::CompileMode::Debug,
                strip_contract_metadata: false,
                unit_kind: crate::compiler::lib::UnitKind::File,
                product_optimization_mode: crate::compiler::lib::product_opt::ProductOptimizationMode::Enabled,
                trace_core: false,
                diagnostic_frame_limit: crate::error::DiagnosticOccurrence::MAX_FRAMES,
                trace_format_json: false,
                trace_fibers: false,
                resources: crate::resource::ResourceTable::new(),
                strict_resources: false,
                reactor: crate::reactor::Reactor::default(),
                max_byte_buffer_len: 64 * 1024 * 1024,
                numeric_policy: crate::value::NumericPolicy::standard(),
                adt_registry: crate::adt::RuntimeAdtRegistry::new(),
                data_registry: crate::data::RuntimeDataRegistry::new(),
                proxy_types: HashMap::new(),
                interception_state: Default::default(),
                product_shapes: crate::product::ProductShapeRegistry::new(),
                anonymous_product_descriptors: crate::product::RuntimeAnonymousProductDescriptorRegistry::new(),
                metadata_element_cache: HashMap::new(),
                observation_ids: HashMap::new(),
                last_observation_id: 0,
                dynamic_selector_cache: HashMap::new(),
                rest_windows: Vec::new(),
                execution_control: None,

                #[cfg(feature = "fiber-pool")]
                fiber_pool: Vec::new(),
                #[cfg(feature = "runtime-counters")]
                runtime_counters: crate::vm::runtime_counters::RuntimeCounters::default(),
            };
            let _ = vm.ensure_canonical_universe_enum_registered(&telos_semantic::core_surface::CoreDeclarationIds::default().option);
            let _ = vm.ensure_canonical_universe_enum_registered(&telos_semantic::core_surface::CoreDeclarationIds::default().bool_);
            vm
        })
    }

    /// Creates a fresh VM with the native runtime floor, without executing
    /// source-authored Universe modules.
    pub fn new_native() -> Self {
        Self::new_native_with_native_install_mode(NativeInstallMode::DescriptorOnly)
    }

    /// Creates a native-floor VM whose runtime output is sent to `output`.
    pub fn new_native_with_output(output: Box<dyn RuntimeOutput>) -> Self {
        Self::new_native_with_native_install_mode_and_output(NativeInstallMode::DescriptorOnly, output)
    }

    fn new_native_with_native_install_mode(native_install_mode: NativeInstallMode) -> Self {
        Self::new_native_with_native_install_mode_and_output(native_install_mode, Box::new(StdoutOutput))
    }

    fn new_native_with_native_install_mode_and_output(native_install_mode: NativeInstallMode, output: Box<dyn RuntimeOutput>) -> Self {
        Self::try_new_native_with_native_install_mode_and_output(native_install_mode, output).unwrap_or_else(|error| panic!("{error}"))
    }

    fn try_new_native_with_native_install_mode_and_output(
        native_install_mode: NativeInstallMode,
        output: Box<dyn RuntimeOutput>,
    ) -> Result<Self, crate::error::VmBootstrapError> {
        crate::perf_span_result!(
            telos_observability::PerfPhase::VmNative,
            || {
                let mut vm = Self::new_kernel_with_output(output);
                Self::install_native_runtime(&mut vm, native_install_mode)?;
                Ok(vm)
            },
            |_| telos_observability::PerfOutcome::BootstrapError,
        )
    }

    /// Creates a VM with an explicit native installation path.
    pub fn new_with_native_install_mode(native_install_mode: NativeInstallMode) -> Self {
        Self::try_new_with_native_install_mode_and_output(native_install_mode, Box::new(StdoutOutput)).unwrap_or_else(|error| panic!("{error}"))
    }

    fn try_new_with_native_install_mode_and_output(
        native_install_mode: NativeInstallMode,
        output: Box<dyn RuntimeOutput>,
    ) -> Result<Self, crate::error::VmBootstrapError> {
        Self::try_new_with_native_install_mode_and_output_capture(native_install_mode, output, None)
    }

    pub(crate) fn build_canonical_executable_payload(
        canonical: &crate::modules::CanonicalUniverseProgram,
    ) -> Result<telos_compiler_artifact::executable::staging::StagedExecutableSectionV1, crate::artifact::capture::ExecutableCaptureError> {
        let (staged, attributes) = Self::build_canonical_executable_payload_with_attributes(canonical)?;
        if attributes.is_some() {
            return Err(crate::artifact::capture::ExecutableCaptureError::Codec(
                "executable attribute section must be transported by an Attributes container section".into(),
            ));
        }
        Ok(staged)
    }

    pub(crate) fn build_canonical_executable_payload_with_attributes(
        canonical: &crate::modules::CanonicalUniverseProgram,
    ) -> Result<
        (
            telos_compiler_artifact::executable::staging::StagedExecutableSectionV1,
            Option<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
        ),
        crate::artifact::capture::ExecutableCaptureError,
    > {
        Self::build_canonical_executable_payload_with_capture_policy(canonical, crate::artifact::capture::CaseCapturePolicy::PreserveForValidation)
    }

    #[cfg(test)]
    pub(crate) fn build_canonical_executable_payload_with_attributes_for_test(
        canonical: &crate::modules::CanonicalUniverseProgram,
        policy: crate::artifact::capture::CaseCapturePolicy,
    ) -> Result<
        (
            telos_compiler_artifact::executable::staging::StagedExecutableSectionV1,
            Option<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
        ),
        crate::artifact::capture::ExecutableCaptureError,
    > {
        Self::build_canonical_executable_payload_with_capture_policy(canonical, policy)
    }

    fn build_canonical_executable_payload_with_capture_policy(
        canonical: &crate::modules::CanonicalUniverseProgram,
        policy: crate::artifact::capture::CaseCapturePolicy,
    ) -> Result<
        (
            telos_compiler_artifact::executable::staging::StagedExecutableSectionV1,
            Option<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
        ),
        crate::artifact::capture::ExecutableCaptureError,
    > {
        let mut capture = crate::artifact::capture::ExecutableImageCapture::new_with_case_capture_policy(canonical, policy);
        let mut vm = Self::try_new_from_source_with_output_capture_and_program(
            NativeInstallMode::DescriptorOnly,
            Box::new(crate::artifact::capture::ArtifactBuildOutput),
            Some(&mut capture),
            Some(canonical),
        )
        .map_err(|error| crate::artifact::capture::ExecutableCaptureError::Bootstrap(error.to_string()))?;
        let (image, attributes) = capture.finish_with_attributes(&mut vm, canonical)?;
        let staged = telos_compiler_artifact::executable::staging::StagedExecutableSectionV1::from_image(&image)
            .map_err(|error| crate::artifact::capture::ExecutableCaptureError::Codec(error.to_string()))?;
        Ok((staged, attributes))
    }

    fn try_new_with_native_install_mode_and_output_capture(
        native_install_mode: NativeInstallMode,
        output: Box<dyn RuntimeOutput>,
        capture: Option<&mut crate::artifact::capture::ExecutableImageCapture>,
    ) -> Result<Self, crate::error::VmBootstrapError> {
        // A configured disk artifact replaces source bootstrap for ordinary
        // VMs. Executable capture is how that artifact is built, so it always
        // takes the source path.
        if capture.is_none()
            && native_install_mode == NativeInstallMode::DescriptorOnly
            && let Some(artifact) = crate::modules::universe_artifact_store::configured_universe_artifact()
        {
            return crate::artifact::materialize::bootstrap_vm_with_output(artifact, output);
        }
        Self::try_new_from_source_with_output_capture(native_install_mode, output, capture)
    }

    /// Creates a fully bootstrapped VM from the embedded Universe source,
    /// ignoring any configured disk Universe artifact.
    ///
    /// Tests that exercise source bootstrap itself use this; ordinary callers
    /// use [`VM::new`], which prefers a configured artifact.
    ///
    /// # Panics
    ///
    /// Panics if the canonical Universe fails to build or bootstrap.
    pub fn new_from_source() -> Self {
        Self::try_new_from_source_with_output_capture(NativeInstallMode::DescriptorOnly, Box::new(StdoutOutput), None).unwrap_or_else(|error| panic!("{error}"))
    }

    fn try_new_from_source_with_output_capture(
        native_install_mode: NativeInstallMode,
        output: Box<dyn RuntimeOutput>,
        capture: Option<&mut crate::artifact::capture::ExecutableImageCapture>,
    ) -> Result<Self, crate::error::VmBootstrapError> {
        Self::try_new_from_source_with_output_capture_and_program(native_install_mode, output, capture, None)
    }

    fn try_new_from_source_with_output_capture_and_program(
        native_install_mode: NativeInstallMode,
        output: Box<dyn RuntimeOutput>,
        mut capture: Option<&mut crate::artifact::capture::ExecutableImageCapture>,
        canonical: Option<&crate::modules::CanonicalUniverseProgram>,
    ) -> Result<Self, crate::error::VmBootstrapError> {
        crate::perf_span_result!(
            telos_observability::PerfPhase::VmBootstrap,
            || {
                #[cfg(any(test, feature = "test-timings"))]
                crate::instrumentation::record_full_vm_bootstrap();
                #[cfg(any(test, feature = "test-timings"))]
                let canonical_started = Instant::now();
                // Canonical source/native verification, linking, semantic analysis, and
                // lowering are process-shared. Runtime installation remains fresh.
                trace_semantic_bootstrap!("canonical universe start");
                let canonical = match canonical {
                    Some(program) => program,
                    None => {
                        crate::modules::canonical_universe_program().map_err(|error| crate::error::VmBootstrapError::CanonicalUniverse(error.to_string()))?
                    }
                };
                trace_semantic_bootstrap!("canonical universe complete");
                #[cfg(any(test, feature = "test-timings"))]
                let canonical_universe_product = canonical_started.elapsed();
                #[cfg(any(test, feature = "test-timings"))]
                let kernel_native_started = Instant::now();
                let mut vm = Self::try_new_native_with_native_install_mode_and_output(native_install_mode, output)?;
                trace_semantic_bootstrap!("native runtime complete");
                if let Some(capture) = capture.as_deref_mut() {
                    capture.capture_native_anchors(&mut vm);
                }
                #[cfg(any(test, feature = "test-timings"))]
                {
                    vm.bootstrap_timing.canonical_universe_product = canonical_universe_product;
                    vm.bootstrap_timing.kernel_native = kernel_native_started.elapsed();
                }

                // Source-authored Universe classes are referenced by other canonical
                // modules while the source bootstrap is still being compiled. Reserve
                // their real module slots before compiling any initializer so those
                // references can use linked reads just like native Universe bindings.
                trace_semantic_bootstrap!("source bindings start");
                vm.prepare_universe_source_bindings(canonical)?;
                trace_semantic_bootstrap!("source bindings complete");
                vm.prepare_universe_static_constants(canonical)?;
                trace_semantic_bootstrap!("static constants complete");
                crate::native::install::refresh_registered_primitive_origins(&mut vm, canonical.source_index())
                    .map_err(crate::error::VmBootstrapError::Runtime)?;
                trace_semantic_bootstrap!("primitive origins complete");
                if let Some(metadata_bundle) = canonical.program().semantic_metadata.clone() {
                    let snapshot = std::sync::Arc::clone(canonical.formal_image().snapshot());
                    let metadata_pool_id = vm
                        .install_semantic_metadata_bundle_with_snapshot(std::sync::Arc::clone(&metadata_bundle), Some(std::sync::Arc::clone(&snapshot)))
                        .map_err(crate::error::VmBootstrapError::Runtime)?;
                    let identity_context = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&canonical.program().project_universe);
                    for module_id in canonical.program().modules.keys() {
                        let stable_module = telos_semantic::metadata::stable_identity::to_stable_module_with_context(module_id, &identity_context);
                        vm.typing_registry.register_module_identity(module_id.clone(), stable_module.clone());
                        for declaration in metadata_bundle.declarations.iter().filter(|record| record.declaration.module == stable_module) {
                            if let Some(name) = declaration.declaration.path.last() {
                                vm.typing_registry
                                    .register_declaration_identity(module_id.clone(), name.clone(), declaration.declaration.clone());
                            }
                        }
                    }
                    for (decl_id, _) in snapshot.trait_headers.iter() {
                        let stable_decl = telos_semantic::metadata::stable_identity::to_stable_declaration(decl_id);
                        vm.typing_registry
                            .register_declaration_identity(decl_id.module.clone(), decl_id.name.clone(), stable_decl);
                    }
                    // The source bootstrap loads Pool 0 before any Universe
                    // initializer executes. Publish the same nominal and
                    // pending-bundle state used by ordinary program
                    // materialization so a checked send during initialization
                    // can bind its exact semantic callable on demand.
                    for binding in telos_native_meta::UNIVERSE_BINDINGS.iter() {
                        let class_id = vm.universe.classes.resolve(binding.key);
                        let module_path = binding
                            .key
                            .source_path()
                            .iter()
                            .map(|component| (*component).into())
                            .collect::<Vec<_>>()
                            .into_boxed_slice();
                        let declaration = telos_type_meta::identity::StableDeclarationRef {
                            module: telos_type_meta::identity::StableModuleRef {
                                project: telos_type_meta::identity::StableProjectRef::Builtin {
                                    namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                                    version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
                                },
                                path: module_path,
                            },
                            path: Box::new([binding.name.into()]),
                        };
                        vm.typing_registry.register_nominal_binding(declaration, class_id);
                    }
                    vm.pending_metadata_pool = Some((metadata_pool_id, std::sync::Arc::clone(&metadata_bundle)));
                    vm.pending_metadata_project_universe = Some(canonical.program().project_universe.clone());
                    vm.pending_route_arm_lowering = canonical
                        .program()
                        .modules
                        .iter()
                        .map(|(id, compiled)| (id.clone(), compiled.lowering.clone()))
                        .collect();
                }
                trace_semantic_bootstrap!("metadata complete");

                // Compile and run the registered universe modules now that every native
                // primitive is installed: this is what actually attaches each
                // universe submodule's class-reopen (`List`, `Option`, `Some`, `System`,
                // …) to its bootstrapped kernel row. Must run after
                // `install_registered_primitives` so a reopen can call the primitives it wraps
                // (e.g. `List.at(_:)` calling `at_(_:)`).
                trace_semantic_bootstrap!("source module execution start");
                vm.run_universe_modules(canonical, capture).map_err(crate::error::VmBootstrapError::Execution)?;
                trace_semantic_bootstrap!("source module execution complete");
                crate::native::install::install_source_owned_primitives(&mut vm, canonical.source_index()).map_err(crate::error::VmBootstrapError::Runtime)?;
                trace_semantic_bootstrap!("source primitives complete");
                vm.bind_native_error_constructors();
                vm.bind_canonical_variant_aliases()?;
                vm.bind_universe_metadata_callables().map_err(crate::error::VmBootstrapError::Runtime)?;
                vm.sync_universe_class_aliases()?;
                trace_semantic_bootstrap!("aliases complete");

                // Semantic roots are late-bound to the exact values exported by the
                // universe sources. No Rust replacement is valid for these identities.
                vm.bind_semantic_roots_from_universe_exports()?;

                vm.verify_canonical_none_global()?;
                vm.verify_canonical_error_surface()?;

                vm.universe.verify_invariants(&vm.heap).map_err(crate::error::VmBootstrapError::Invariant)?;

                Ok(vm)
            },
            |_| telos_observability::PerfOutcome::BootstrapError,
        )
    }

    /// Verifies the canonical Option singleton binding after Universe module
    /// execution. This invariant is shared by source and artifact bootstrap:
    /// the public `None` global is the immediate absence value, never the
    /// hidden runtime behavior class.
    pub(crate) fn verify_canonical_none_global(&mut self) -> Result<(), crate::error::VmBootstrapError> {
        let option_id = Self::canonical_universe_module_id(telos_native_meta::UniverseKey::Option)?;
        let option_module = self
            .module_registry
            .get(&option_id)
            .ok_or_else(|| crate::error::VmBootstrapError::Invariant(format!("canonical Option owner module {option_id} is not registered")))?
            .object;
        let none_symbol = self
            .interner
            .find("None")
            .ok_or_else(|| crate::error::VmBootstrapError::Invariant("canonical None symbol is not interned".into()))?;
        let none_value = self
            .heap
            .module(option_module)
            .get(none_symbol)
            .ok_or_else(|| crate::error::VmBootstrapError::Invariant("None global must be bound by canonical Option module".into()))?;
        if none_value != Value::none() {
            return Err(crate::error::VmBootstrapError::Invariant(
                "None global must resolve to immediate absence".into(),
            ));
        }
        if none_value == Value::obj(self.universe.classes.none_class) {
            return Err(crate::error::VmBootstrapError::Invariant(
                "None global must not resolve to the None class object".into(),
            ));
        }
        Ok(())
    }

    /// Returns the detached method object registered for `callable`, if any.
    pub fn detached_method_object(&self, callable: &telos_semantic::identity::CallableId) -> Option<crate::heap::ObjRef> {
        self.detached_method_objects.get(callable).copied()
    }

    /// Verifies the canonical Error trait, `AnyError` existential alias, final
    /// native `Error#raise()` default, and `Result` variant identities after
    /// Universe bootstrap. Shared by cold source bootstrap and strict artifact
    /// bootstrap; diagnosing a violation allocates no guest `Error`.
    pub fn verify_canonical_error_surface(&self) -> Result<(), crate::error::VmBootstrapError> {
        use crate::error::VmBootstrapError;

        let error_trait = telos_semantic::core_surface::registered_error_trait();
        let error_class_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Error);
        if error_trait.declaration == error_class_decl {
            return Err(VmBootstrapError::Invariant(
                "canonical Error trait identity must remain distinct from transitional Error class".into(),
            ));
        }
        let stable_error_trait = telos_semantic::metadata::stable_identity::to_stable_declaration(&error_trait.declaration);
        if self
            .typing_registry
            .declaration_identity(&error_trait.declaration.module, &error_trait.declaration.name)
            != Some(&stable_error_trait)
        {
            return Err(VmBootstrapError::Invariant("canonical Error trait identity is not registered".into()));
        }
        if self.typing_registry.resolve_nominal(&stable_error_trait).is_some() {
            return Err(VmBootstrapError::Invariant(
                "canonical Error trait must not bind to a runtime class layout".into(),
            ));
        }

        let any_error_decl = telos_semantic::identity::DeclarationId::new(error_trait.declaration.module.clone(), "AnyError".into());
        let stable_any_error = telos_semantic::metadata::stable_identity::to_stable_declaration(&any_error_decl);
        if self.typing_registry.resolve_nominal(&stable_any_error).is_some() {
            return Err(VmBootstrapError::Invariant(
                "canonical AnyError alias must not bind to a runtime class layout".into(),
            ));
        }
        let matching_any_error_aliases = self
            .typing_registry
            .pools()
            .iter()
            .flat_map(|pool| pool.bundle.aliases.iter().map(move |alias| (pool, alias)))
            .filter(|(_, alias)| alias.declaration == stable_any_error)
            .collect::<Vec<_>>();
        if matching_any_error_aliases.len() != 1 {
            return Err(VmBootstrapError::Invariant(format!(
                "canonical AnyError alias must be registered once, found {}",
                matching_any_error_aliases.len()
            )));
        }
        let (any_error_pool, any_error_record) = matching_any_error_aliases[0];
        if any_error_record.generic_signature.is_some() {
            return Err(VmBootstrapError::Invariant(
                "canonical AnyError alias must not carry generic parameters".into(),
            ));
        }
        let Some(any_error_node) = any_error_pool.bundle.types.get(any_error_record.target.0 as usize) else {
            return Err(VmBootstrapError::Invariant(
                "canonical AnyError alias points to an absent metadata type node".into(),
            ));
        };
        let is_canonical_existential = matches!(
            &any_error_node.form,
            telos_type_meta::type_node::TypeNode::Existential {
                trait_application,
                associated,
            } if trait_application.declaration == stable_error_trait
                && trait_application.arguments.is_empty()
                && associated.is_empty()
        );
        if !is_canonical_existential {
            return Err(VmBootstrapError::Invariant(
                "canonical AnyError alias must resolve to `any Error` for the canonical Error trait".into(),
            ));
        }

        let raise_callable = crate::native::trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT).map_err(VmBootstrapError::Invariant)?;
        let raise_method = self
            .detached_method_objects
            .get(&raise_callable)
            .copied()
            .ok_or_else(|| VmBootstrapError::Invariant("canonical Error#raise() trait default is not installed".into()))?;
        let method_obj = self.heap.method(raise_method);
        if !matches!(method_obj.kind, crate::method::MethodKind::Primitive(_)) {
            return Err(VmBootstrapError::Invariant(
                "canonical Error#raise() trait default must be a native primitive".into(),
            ));
        }
        if method_obj.holder.is_some() || method_obj.access_owner.is_some() {
            return Err(VmBootstrapError::Invariant(
                "canonical Error#raise() trait default must remain detached with no class holder".into(),
            ));
        }
        let protocol_module = self
            .module_registry
            .get(&error_trait.declaration.module)
            .ok_or_else(|| VmBootstrapError::Invariant("canonical Error trait module is not materialized".into()))?
            .object;
        if method_obj.origin.module != Some(protocol_module) {
            return Err(VmBootstrapError::Invariant(
                "canonical Error#raise() trait default origin disagrees with its declaring module".into(),
            ));
        }
        let Some(implementation) = self.typing_registry.method_implementations.get(raise_method) else {
            return Err(VmBootstrapError::Invariant(
                "canonical Error#raise() trait default has no implementation provenance".into(),
            ));
        };
        if implementation.trait_default != Some(telos_native_surface::ERROR_RAISE_DEFAULT) || implementation.key.is_some() {
            return Err(VmBootstrapError::Invariant(
                "canonical Error#raise() trait default provenance must not use a class primitive key".into(),
            ));
        }
        if let Some(raise_sym) = self.interner.find("raise()")
            && let Some(class_raise) = self.heap.class(self.universe.classes.error_class).get_method(raise_sym)
            && (class_raise == raise_method
                || self
                    .typing_registry
                    .method_implementations
                    .get(class_raise)
                    .is_some_and(|entry| entry.trait_default.is_some()))
        {
            return Err(VmBootstrapError::Invariant(
                "transitional Error class raise() must stay separate from the canonical Error trait default".into(),
            ));
        }

        let result_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Result);
        let ok_selector = telos_common::selector::Selector::method("Ok", [telos_common::selector::SelectorSlot::Positional])
            .map_err(|error| VmBootstrapError::Invariant(format!("invalid canonical Result::Ok selector: {error}")))?;
        let err_selector = telos_common::selector::Selector::method("Error", [telos_common::selector::SelectorSlot::Positional])
            .map_err(|error| VmBootstrapError::Invariant(format!("invalid canonical Result::Error selector: {error}")))?;
        let ok_variant = telos_semantic::identity::VariantId::new(result_decl.clone(), ok_selector);
        let err_variant = telos_semantic::identity::VariantId::new(result_decl, err_selector);
        if self.adt_registry.variant_by_semantic(&ok_variant).is_none() || self.adt_registry.variant_by_semantic(&err_variant).is_none() {
            return Err(VmBootstrapError::Invariant(
                "canonical Result::Ok and Result::Error variants must remain registered".into(),
            ));
        }
        if self.interner.find("Err").and_then(|sym| self.prelude_variant_bindings.get(&sym)) != Some(&err_variant) {
            return Err(VmBootstrapError::Invariant(
                "canonical Err compatibility alias must resolve to Result::Error".into(),
            ));
        }

        Ok(())
    }

    /// Publishes the exact source-authored semantic singleton/class values
    /// after canonical Universe module execution. Artifact bootstrap calls the
    /// same projection after executing validated initializers; no source
    /// provider or Rust replacement participates in these identities.
    pub(crate) fn bind_semantic_roots_from_universe_exports(&mut self) -> Result<(), crate::error::VmBootstrapError> {
        // `ellipsis` is a source `const`: a canonical static constant, not a
        // module global slot, so it is materialized from its lowering spec.
        let ellipsis_module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("ellipsis")
                .map_err(|_| crate::error::VmBootstrapError::Invariant("invalid ellipsis module component".into()))?,
        ]));
        let ellipsis = match self.static_constant_spec(&ellipsis_module, "ellipsis") {
            Some(spec) => {
                let reference = self
                    .ensure_static_constant_materialized(&spec)
                    .map_err(|error| crate::error::VmBootstrapError::Invariant(format!("canonical ellipsis constant failed to materialize: {error:?}")))?;
                self.resolve_static_constant(reference)
                    .map_err(|error| crate::error::VmBootstrapError::Invariant(format!("canonical ellipsis constant failed to resolve: {error:?}")))?
            }
            None => self
                .universe_global(&["ellipsis"], "ellipsis")
                .ok_or_else(|| crate::error::VmBootstrapError::Invariant("universe must export canonical ellipsis".into()))?,
        };
        let ordering = self
            .universe_global(&["ordering"], "Ordering")
            .and_then(|value| value.as_obj())
            .ok_or_else(|| crate::error::VmBootstrapError::Invariant("universe must export Ordering class".into()))?;
        self.semantic_roots = Some(crate::vm::SemanticRoots {
            ellipsis,
            ordering_class: ordering,
        });
        Ok(())
    }

    /// Prepares canonical slots for source-only classes before the Universe
    /// initializers are compiled.
    ///
    /// Canonical source modules may refer to an error/helper class owned by a
    /// different Universe module without an explicit import. Those references
    /// are still canonical bindings, not dynamic globals. Reserving their
    /// owning slots lets the compiler emit `GetLinked` reads while preserving
    /// the normal source-class allocation and initialization path.
    fn prepare_universe_source_bindings(&mut self, canonical: &crate::modules::CanonicalUniverseProgram) -> Result<(), crate::error::VmBootstrapError> {
        let source_only = canonical
            .source_index()
            .census
            .classes
            .iter()
            .filter(|class| class.universe_key.is_none())
            .collect::<Vec<_>>();
        for class in source_only {
            let module = self
                .module_registry
                .get(&class.module)
                .ok_or_else(|| crate::error::VmBootstrapError::Invariant(format!("Universe source class module {} is not materialized", class.module)))?
                .object;
            let name = self.interner.intern(&class.name);
            let slot = self.heap.module_mut(module).declare(name).map_err(crate::error::VmBootstrapError::Runtime)?;
            self.prelude_bindings.insert(
                name,
                crate::modules::BindingRef {
                    module,
                    slot: u16::try_from(slot)
                        .map_err(|_| crate::error::VmBootstrapError::Invariant(format!("Universe source class slot for `{}` does not fit u16", class.name)))?,
                },
            );
        }

        Ok(())
    }

    /// Materialize checked constants in their canonical Universe modules before
    /// source initializers access imports. Constants have no runtime slot.
    fn prepare_universe_static_constants(&mut self, canonical: &crate::modules::CanonicalUniverseProgram) -> Result<(), crate::error::VmBootstrapError> {
        for (id, compiled) in &canonical.program().modules {
            let module = self
                .module_registry
                .get(id)
                .ok_or_else(|| crate::error::VmBootstrapError::Invariant(format!("Universe module {id} is not materialized")))?
                .object;
            self.heap.module_mut(module).lowering = Some(compiled.lowering.clone());
        }
        Ok(())
    }

    fn install_native_runtime(vm: &mut Self, native_install_mode: NativeInstallMode) -> Result<(), crate::error::VmBootstrapError> {
        // Initialize canonical builtin 'universe' package with native bindings & exports.
        let universe_pkg = crate::modules::builtin_materialize::initialize_canonical_universe(vm).map_err(crate::error::VmBootstrapError::Runtime)?;
        Self::finish_native_runtime(vm, native_install_mode, universe_pkg)
    }

    pub(crate) fn install_native_runtime_on_artifact_topology(
        vm: &mut Self,
        native_install_mode: NativeInstallMode,
    ) -> Result<(), crate::error::VmBootstrapError> {
        let universe_pkg =
            crate::modules::builtin_materialize::install_universe_native_bindings_from_registry(vm).map_err(crate::error::VmBootstrapError::Runtime)?;
        Self::finish_native_runtime(vm, native_install_mode, universe_pkg)
    }

    fn finish_native_runtime(
        vm: &mut Self,
        native_install_mode: NativeInstallMode,
        universe_pkg: crate::heap::ObjRef,
    ) -> Result<(), crate::error::VmBootstrapError> {
        let universe_sym = vm.interner.intern("universe");
        vm.define_global(universe_pkg, universe_sym, Value::obj(universe_pkg))
            .map_err(crate::error::VmBootstrapError::Runtime)?;
        // Bind primordial classes into their canonical modules and retain root
        // aliases for source prelude compatibility.
        vm.bind_primordial_universe()?;
        vm.sync_universe_class_aliases()?;

        // Stamp fixed layouts for Rust-built error classes. Their fields follow
        // the same inherited slot order as compiler-produced class layouts.
        {
            let error_class = vm.universe.classes.error_class;
            let msg_sym = vm.interner.intern("_message");
            let kind_sym = vm.interner.intern("_kind");
            let cause_sym = vm.interner.intern("_cause");
            let displaced_sym = vm.interner.intern("_displaced");
            vm.heap.class_mut(error_class).field_slots.insert(msg_sym, 0);
            vm.heap.class_mut(error_class).field_slots.insert(kind_sym, 1);
            vm.heap.class_mut(error_class).field_slots.insert(cause_sym, 2);
            vm.heap.class_mut(error_class).field_slots.insert(displaced_sym, 3);
            vm.heap.class_mut(error_class).field_count = 4;
        }
        {
            let mnu = vm.universe.classes.message_not_understood_class;
            let msg_sym = vm.interner.intern("_message");
            let kind_sym = vm.interner.intern("_kind");
            let cause_sym = vm.interner.intern("_cause");
            let displaced_sym = vm.interner.intern("_displaced");
            let reified_sym = vm.interner.intern("_reifiedMessage");
            vm.heap.class_mut(mnu).field_slots.insert(msg_sym, 0);
            vm.heap.class_mut(mnu).field_slots.insert(kind_sym, 1);
            vm.heap.class_mut(mnu).field_slots.insert(cause_sym, 2);
            vm.heap.class_mut(mnu).field_slots.insert(displaced_sym, 3);
            vm.heap.class_mut(mnu).field_slots.insert(reified_sym, 4);
            vm.heap.class_mut(mnu).field_count = 5;
        }
        // `CannotYieldAcrossNativeFrame < Error` has no fields beyond its
        // inherited error layout.
        {
            let cynf = vm.universe.classes.cannot_yield_across_native_frame_class;
            let msg_sym = vm.interner.intern("_message");
            let kind_sym = vm.interner.intern("_kind");
            let cause_sym = vm.interner.intern("_cause");
            let displaced_sym = vm.interner.intern("_displaced");
            vm.heap.class_mut(cynf).field_slots.insert(msg_sym, 0);
            vm.heap.class_mut(cynf).field_slots.insert(kind_sym, 1);
            vm.heap.class_mut(cynf).field_slots.insert(cause_sym, 2);
            vm.heap.class_mut(cynf).field_slots.insert(displaced_sym, 3);
            vm.heap.class_mut(cynf).field_count = 4;
        }

        // Resource base class field stamp (U-RESOURCE): slot 0 is packed handle.
        {
            let res_class = vm.universe.classes.resource_class;
            vm.heap.class_mut(res_class).field_count = 1;
        }

        // UseAfterCloseError < Error.
        {
            let uace = vm.universe.classes.use_after_close_error_class;
            let msg_sym = vm.interner.intern("_message");
            let kind_sym = vm.interner.intern("_kind");
            let cause_sym = vm.interner.intern("_cause");
            let displaced_sym = vm.interner.intern("_displaced");
            vm.heap.class_mut(uace).field_slots.insert(msg_sym, 0);
            vm.heap.class_mut(uace).field_slots.insert(kind_sym, 1);
            vm.heap.class_mut(uace).field_slots.insert(cause_sym, 2);
            vm.heap.class_mut(uace).field_slots.insert(displaced_sym, 3);
            vm.heap.class_mut(uace).field_count = 4;
        }

        // Native descriptors are the sole primitive authority. Keep the public
        // mode parameter for callers during the migration, but never reinstall
        // the retired hand-written primitive table.
        let _ = native_install_mode;
        crate::native::install::install_registered_primitives(vm).map_err(crate::error::VmBootstrapError::Runtime)?;
        // Typing reflection is separate from the primordial native-surface catalog.
        crate::primitive::typing::install(vm);

        // Establish the native floor for base-name dispatch. Source reopens
        // below may finalize their own rows again.
        vm.finalize_all_primordial_base_names();
        Ok(())
    }

    fn compile_universe_module(&mut self, canonical: &crate::modules::CanonicalUniverseProgram, id: &telos_modules::ModuleId) -> PhResult<crate::heap::ObjRef> {
        #[cfg(any(test, feature = "test-timings"))]
        crate::instrumentation::record_universe_module_compilation();
        let parsed = canonical
            .source_index()
            .unit(id)
            .ok_or_else(|| crate::error::RuntimeError::Internal(format!("Universe source module {id} is missing from canonical index")))?;
        let compiled = canonical
            .program()
            .modules
            .get(id)
            .ok_or_else(|| crate::error::RuntimeError::Internal(format!("Universe compiled module {id} is missing from canonical program")))?;
        let module = self
            .module_registry
            .get(id)
            .ok_or_else(|| crate::error::RuntimeError::Internal(format!("Universe module {id} is not materialized")))?
            .object;

        self.heap.module_mut(module).lowering = Some(compiled.lowering.clone());
        self.materialize_linked_reads_for_module(id, compiled)?;
        let bindings = crate::modules::CompileBindings::from_executable_linked_program(&canonical.program().linked, id)
            .ok_or_else(|| crate::error::RuntimeError::Internal(format!("Universe executable link has no finalized module {id}")))?;
        let source_id = self.heap.module_mut(module).push_source(std::sync::Arc::new(parsed.text.to_string()));
        #[cfg(test)]
        if COUNT_UNIVERSE_BOOTSTRAP.with(Cell::get) {
            UNIVERSE_AST_COMPILATIONS.fetch_add(1, Ordering::Relaxed);
        }
        let closure = self
            .compile_ast_as_with_bindings(
                module,
                source_id,
                (*parsed.program).clone(),
                crate::compiler::lib::UnitKind::File,
                Some(bindings),
            )
            .map_err(|error| crate::error::RuntimeError::Internal(format!("failed to compile Universe module {id}: {error}")))?;
        self.materialize_module_function_routes_for_module(id, &compiled.interface)?;
        Ok(closure)
    }

    /// Compiles and runs the precomputed Universe modules in topological order.
    ///
    /// See the call site in [`Self::new`] for why this must run after
    /// [`crate::native::install::install_registered_primitives`].
    ///
    /// # Errors
    ///
    /// Returns any [`crate::error::PhError`] raised while compiling or executing universe modules.
    fn run_universe_modules(
        &mut self,
        canonical: &crate::modules::CanonicalUniverseProgram,
        mut capture: Option<&mut crate::artifact::capture::ExecutableImageCapture>,
    ) -> VmDriveResult<()> {
        crate::perf_counter!(telos_observability::PerfCounter::BootstrapModules, canonical.bootstrap_order().len());
        self.universe_bootstrap_measurement = crate::vm::UniverseBootstrapMeasurement {
            discovered_units: canonical.source_index().units.len(),
            root_reachable_units: canonical.root_reachable().len(),
            executed_units: canonical.bootstrap_order().len(),
        };
        for id in canonical.bootstrap_order().iter() {
            trace_semantic_bootstrap!("module compile start {id}");
            #[cfg(any(test, feature = "test-timings"))]
            let compile_started = Instant::now();
            let closure = crate::perf_span_result!(
                telos_observability::PerfPhase::UniverseVmCompilation,
                || self.compile_universe_module(canonical, id),
                |_| telos_observability::PerfOutcome::BootstrapError,
            )?;
            if let Some(capture) = capture.as_deref_mut() {
                capture.capture_module(self, canonical, id, closure);
                capture.capture_class_layouts(self, id);
                capture.capture_detached_methods(self);
            }
            crate::perf_counter!(telos_observability::PerfCounter::UniverseModuleCompilations, 1);
            trace_semantic_bootstrap!("module compile complete {id}");
            #[cfg(any(test, feature = "test-timings"))]
            {
                self.bootstrap_timing.universe_module_compilation += compile_started.elapsed();
            }
            let module = self
                .module_registry
                .get(id)
                .ok_or_else(|| crate::error::RuntimeError::Internal(format!("Universe module {id} is not materialized")))?
                .object;
            #[cfg(test)]
            if COUNT_UNIVERSE_BOOTSTRAP.with(Cell::get) {
                UNIVERSE_INITIALIZER_EXECUTIONS.fetch_add(1, Ordering::Relaxed);
            }
            #[cfg(any(test, feature = "test-timings"))]
            crate::instrumentation::record_universe_initializer_execution();
            #[cfg(any(test, feature = "test-timings"))]
            let initializer_started = Instant::now();
            trace_semantic_bootstrap!("module initializer start {id}");
            crate::perf_span_result!(
                telos_observability::PerfPhase::UniverseInitializerExecution,
                || self.run_in_module(module, closure),
                |_| telos_observability::PerfOutcome::BootstrapError,
            )?;
            crate::perf_counter!(telos_observability::PerfCounter::UniverseInitializerExecutions, 1);
            trace_semantic_bootstrap!("module initializer complete {id}");
            #[cfg(any(test, feature = "test-timings"))]
            {
                self.bootstrap_timing.universe_initializer_execution += initializer_started.elapsed();
            }
            self.module_registry
                .get_mut(id)
                .ok_or_else(|| crate::error::RuntimeError::Internal(format!("bootstrapped Universe module {id} is not registered")))?
                .state = crate::modules::registry::ModuleState::Initialized;
            // A source module may use the short spelling of a canonical ADT
            // constructor as soon as its owner enum has been registered. Keep
            // the existing exact-VariantId alias authority current before the
            // next module is compiled.
            self.bind_canonical_variant_aliases()
                .map_err(|error| crate::error::RuntimeError::Internal(format!("failed to refresh canonical variant aliases: {error}")))?;
        }
        if let Some(capture) = capture {
            for id in canonical.program().modules.keys().filter(|id| !canonical.bootstrap_order().contains(id)) {
                let closure = self.compile_universe_module(canonical, id)?;
                capture.capture_module(self, canonical, id, closure);
                capture.capture_class_layouts(self, id);
                capture.capture_detached_methods(self);
            }
        }
        Ok(())
    }

    /// Binds primordial runtime classes to canonical Universe modules and
    /// exposes root package aliases for compatibility.
    pub fn bind_primordial_universe(&mut self) -> Result<(), crate::error::VmBootstrapError> {
        let m = self.universe_root_module()?;
        self.runtime_roots = Some(crate::vm::RuntimeRoots { universe: m, entry: None });
        self.privileged_modules.extend(self.module_registry.iter().map(|(_, record)| record.object));

        macro_rules! add_class {
            ($field:ident) => {
                let class_id = self.universe.classes.$field;
                let name = self.heap.class(class_id).name.clone();
                let name_sym = self.interner.intern(&name);
                self.define_global(m, name_sym, Value::obj(class_id))
                    .map_err(crate::error::VmBootstrapError::Runtime)?;
                let key = crate::vm::ClassKey { module: m, name: name_sym };
                self.classes.insert(key, class_id);
                self.kernel_class_names.insert(name_sym);
            };
        }

        add_class!(object_class);
        add_class!(behavior_class);
        add_class!(class_class);
        add_class!(metaclass_class);
        add_class!(number_class);
        add_class!(int_class);
        add_class!(float_class);
        add_class!(string_class);
        add_class!(bool_class);
        // The boolean tower (ADR-0004): `True`/`False` are ordinary class
        // globals — unlike `None`, their global names bind to the class objects
        // (not to a singleton value), so a `class True {}` / `class False {}`
        // reopen in core.telos re-emits the identical `DefineGlobal` binding (a
        // harmless no-op) and resolves the bootstrapped `self.classes` rows.
        add_class!(true_class);
        add_class!(false_class);
        add_class!(method_class);
        add_class!(symbol_class);
        add_class!(selector_pattern_class);
        add_class!(system_class);
        add_class!(function_class);
        add_class!(closure_class);
        add_class!(bound_method_class);
        add_class!(family_class);
        add_class!(unbound_family_class);
        add_class!(associated_family_class);
        // Callable classes carry no VM-side sealing. Their policy is the source
        // policy (`Function` is `abstract base`; `Closure`, `BoundMethod`, `Family`,
        // `Method` are plain non-base classes, packages/universe/src/callable/*),
        // which the semantic checker enforces for user subclasses.
        // Absence type (ADR-0007/PDR-0033). `Option` and `Some` are ordinary
        // class globals. `None`, however, is a *value* global bound to the
        // immediate variant — not the `None` class — so `None` in source resolves
        // to the immediate value (values-and-absence.md §3.1).
        //
        // `Option`/`Some`/`None` are closed `data` sum variants (source: `native data
        // Option<T>`, non-base). No VM sealing is registered for them: the closed-sum
        // rule (variant edges are structural, `validate.rs::is_sum_variant_edge`) and
        // the source non-base policy already forbid user subclasses.
        add_class!(option_class);
        add_class!(some_class);
        add_class!(result_class);
        add_class!(ordering_class);
        add_class!(list_class);
        // `Map`/`Set` (ADR-0039, U-COLLTYPES Phase 1): ordinary class globals,
        // native heap arms mirroring `List`.
        add_class!(mut_map_class);
        add_class!(mut_set_class);
        add_class!(mutable_bag_class);
        add_class!(indexed_dict_class);
        add_class!(ordered_set_class);
        // `Tuple` (ADR-0039, U-COLLTYPES Phase 2): ordinary class global,
        // native heap arm mirroring `List`.
        add_class!(tuple_class);
        add_class!(record_class);
        // `Range` (ADR-0039, U-COLLTYPES Phase 3): ordinary class global,
        // native heap arm mirroring `List`.
        add_class!(range_class);
        // `Bytes` (PDR-0011, U-BYTES): ordinary class global, native heap arm
        // mirroring `List`; the core.telos `class Bytes` block is a stub
        // completion of this row, not a fresh class.
        add_class!(bytes_class);
        // `Error` root + `MessageNotUnderstood < Error` (U-CORE-6, ADR-0008):
        // globals only, no `.telos` reopen — an empty reopen would be harmless
        // (like `Message`'s) but is skipped as unnecessary; a reopen with a
        // body that *reads* `_message` would trip the read-before-write check.
        add_class!(error_class);
        add_class!(message_not_understood_class);
        // `Fiber` (ADR-0030, U-FIBER floor extension) + its restricted-yield
        // guard error, both ordinary class globals.
        add_class!(fiber_class);
        add_class!(cannot_yield_across_native_frame_class);
        add_class!(package_class);
        add_class!(project_class);
        add_class!(resource_class);
        add_class!(use_after_close_error_class);

        // Typing reflection rows are allocated with the VM universe because
        // native typing primitives need them before source execution. Register
        // those same rows under the Universe root so canonical `.telos` class
        // presentations complete the preallocated identities instead of
        // allocating shadow classes during universe bootstrap.
        for (name, class_id) in self.universe.typing_classes.iter() {
            let name_sym = self.interner.intern(name);
            let key = crate::vm::ClassKey { module: m, name: name_sym };
            self.classes.insert(key, class_id);
            self.kernel_class_names.insert(name_sym);
        }

        // The `None` class row is *not* exposed under a class global (that name
        // is the singleton), but it must live in `self.classes` so a
        // `class None { ... }` skeleton in `core.telos` reopens this bootstrapped
        // row (compiler `Statement::Class` handling) instead of forging a fresh
        // one that would clobber the `None` global.
        let none_class = self.universe.classes.none_class;
        let none_class_name = self.heap.class(none_class).name.clone();
        let none_class_sym = self.interner.intern(&none_class_name);
        let none_class_key = crate::vm::ClassKey {
            module: m,
            name: none_class_sym,
        };
        self.classes.insert(none_class_key, none_class);
        // `None` bypasses `add_class!` (its global binds the immediate
        // value, not the class), so it must be reserved (ruling 3) here
        // explicitly rather than falling out of that macro.
        self.kernel_class_names.insert(none_class_sym);

        // `Nil` is the private tagged-value sentinel class. It gets a source
        // presentation for census parity, but must not acquire a public class
        // global when its source module is compiled.
        let nil_class = self.universe.classes.nil_class;
        let nil_class_sym = self.interner.intern(&self.heap.class(nil_class).name.clone());
        let nil_class_key = crate::vm::ClassKey {
            module: m,
            name: nil_class_sym,
        };
        self.classes.insert(nil_class_key, nil_class);
        self.kernel_class_names.insert(nil_class_sym);

        // Bind the `None` global to immediate absence.
        let none_global_sym = self.interner.intern("None");
        self.define_global(m, none_global_sym, Value::none())
            .map_err(crate::error::VmBootstrapError::Runtime)?;

        // The root aliases above preserve bare prelude reads. The authoritative
        // ClassKey for every primordial declaration belongs to its source module.
        for binding in telos_native_meta::UNIVERSE_BINDINGS {
            let owner_id = Self::canonical_universe_module_id(binding.key)?;
            let owner = self
                .module_registry
                .get(&owner_id)
                .ok_or_else(|| crate::error::VmBootstrapError::Invariant(format!("canonical Universe owner module {owner_id} is not registered")))?
                .object;
            let name_sym = self.interner.intern(binding.name);
            let class_id = self.universe.classes.resolve(binding.key);
            self.classes.insert(crate::vm::ClassKey { module: owner, name: name_sym }, class_id);
            self.kernel_class_names.insert(name_sym);
        }

        // User superclass resolution follows the canonical source-module identity
        // above. No callable sealing is registered at canonical keys either: source
        // policy governs these classes (see the callable note above).

        // The private `nil` sentinel has no surface class global: there is no
        // `Nil` name reachable from user code (Invariant 4). The `Nil` class row
        // still exists in the tower to back `Value::Nil::class`, but it is
        // internal only.
        Ok(())
    }

    pub(crate) fn sync_universe_class_aliases(&mut self) -> Result<(), crate::error::VmBootstrapError> {
        let root = self.universe_root_module()?;
        self.prelude_bindings.clear();
        for binding in telos_native_meta::UNIVERSE_BINDINGS {
            let owner_id = Self::canonical_universe_module_id(binding.key)?;
            let owner = self
                .module_registry
                .get(&owner_id)
                .ok_or_else(|| crate::error::VmBootstrapError::Invariant(format!("canonical Universe owner module {owner_id} is not registered")))?
                .object;
            let name = self.interner.intern(binding.name);
            let value = if binding.key == telos_native_meta::UniverseKey::None {
                Value::none()
            } else {
                self.heap
                    .module(owner)
                    .get(name)
                    .unwrap_or_else(|| Value::obj(self.universe.classes.resolve(binding.key)))
            };
            let slot = self.heap.module_mut(root).declare(name).map_err(crate::error::VmBootstrapError::Runtime)?;
            self.heap
                .module_mut(root)
                .set_global(slot, value)
                .map_err(crate::error::VmBootstrapError::Runtime)?;
            if binding.prelude || matches!(binding.key, telos_native_meta::UniverseKey::Some | telos_native_meta::UniverseKey::None) {
                let owner_slot = self.heap.module(owner).slot_of(name).ok_or_else(|| {
                    crate::error::VmBootstrapError::Invariant(format!("canonical Universe binding `{}` is not registered in module {owner_id}", binding.name))
                })?;
                let owner_slot = u16::try_from(owner_slot)
                    .map_err(|_| crate::error::VmBootstrapError::Invariant(format!("canonical Universe binding `{}` slot does not fit u16", binding.name)))?;
                self.prelude_bindings.insert(
                    name,
                    crate::modules::BindingRef {
                        module: owner,
                        slot: owner_slot,
                    },
                );
            }
        }

        // Source-authored class declarations keep their defining module
        // identity, but remain available through bare prelude reads. Record
        // only class declarations here; package children and context
        // intrinsics stay reachable through qualified module paths.
        let universe_modules = self
            .module_registry
            .iter()
            .filter_map(|(id, record)| id.project.is_universe().then_some(record.object))
            .collect::<Vec<_>>();
        let native_names = telos_native_meta::UNIVERSE_BINDINGS
            .iter()
            .map(|binding| (binding.name, binding.prelude))
            .collect::<HashMap<_, _>>();
        let mut source_bindings = Vec::new();
        for key in self.classes.keys().copied() {
            if key.module == root || !universe_modules.contains(&key.module) {
                continue;
            }
            let name_text = self.resolve_symbol(key.name);
            if name_text.ends_with(".class") {
                continue;
            }
            if matches!(
                name_text,
                "Clock"
                    | "SystemClock"
                    | "Instant"
                    | "WallClock"
                    | "SystemWallClock"
                    | "Measurement"
                    | "Date"
                    | "Time"
                    | "DateTime"
                    | "YearMonth"
                    | "MonthDay"
                    | "Period"
                    | "UtcOffset"
                    | "TimeZone"
            ) {
                continue;
            }
            if let Some(&is_prelude) = native_names.get(name_text) {
                if !is_prelude && !matches!(name_text, "Some" | "None") {
                    continue;
                }
            }
            let slot = self.heap.module(key.module).slot_of(key.name).ok_or_else(|| {
                crate::error::VmBootstrapError::Invariant(format!("canonical Universe binding `{name_text}` is not registered in module {:?}", key.module))
            })?;
            let slot = u16::try_from(slot)
                .map_err(|_| crate::error::VmBootstrapError::Invariant(format!("canonical Universe binding `{name_text}` slot does not fit u16")))?;
            source_bindings.push((key.name, crate::modules::BindingRef { module: key.module, slot }));
        }
        for (name, binding) in source_bindings {
            self.prelude_bindings.insert(name, binding);
        }

        // Transparent data declarations publish a behavior-class value from
        // their defining module just like source classes do, but they are
        // tracked by the data registry rather than the VM class map. Publish
        // their canonical prelude bindings here so source-owned data values
        // (for example `Duration.seconds(_)`) remain available through the
        // ordinary unqualified prelude path.
        let mut data_bindings = Vec::new();
        for descriptor in self.data_registry.descriptors() {
            let owner = &descriptor.semantic_owner;
            if !owner.module.project.is_universe() {
                continue;
            }
            if !matches!(owner.name.as_ref(), "Duration" | "Timestamp")
                && matches!(
                    owner.name.as_ref(),
                    "Measurement" | "Date" | "Time" | "DateTime" | "YearMonth" | "MonthDay" | "Period" | "UtcOffset"
                )
            {
                continue;
            }
            let Some(module) = self.module_registry.get(&owner.module).map(|record| record.object) else {
                continue;
            };
            let name = self.interner.intern(&owner.name);
            let Some(slot) = self.heap.module(module).slot_of(name) else {
                continue;
            };
            let slot = u16::try_from(slot)
                .map_err(|_| crate::error::VmBootstrapError::Invariant(format!("canonical data binding `{}` slot does not fit u16", owner.name)))?;
            data_bindings.push((name, crate::modules::BindingRef { module, slot }));
        }
        for (name, binding) in data_bindings {
            self.prelude_bindings.insert(name, binding);
        }

        // The root package itself is a linked prelude target for explicit
        // `universe` reads, while its child package names are not prelude
        // bindings.
        let universe_name = self.interner.intern("universe");
        let universe_slot = self.heap.module(root).slot_of(universe_name);
        if let Some(slot) = universe_slot {
            self.prelude_bindings.insert(
                universe_name,
                crate::modules::BindingRef {
                    module: root,
                    slot: u16::try_from(slot).map_err(|_| crate::error::VmBootstrapError::Invariant("Universe root slot does not fit u16".into()))?,
                },
            );
        }
        Ok(())
    }

    /// Records the source-visible ADT aliases after canonical enum registration.
    ///
    /// These are semantic targets, not a second runtime name registry: the
    /// compiler uses the retained `VariantId` to emit the existing exact ADT
    /// lowering. `Err` is the historical spelling for canonical `Result::Error`.
    pub(crate) fn bind_canonical_variant_aliases(&mut self) -> Result<(), crate::error::VmBootstrapError> {
        let aliases = [
            (
                "Some",
                telos_native_meta::UniverseKey::Option,
                telos_common::selector::Selector::method("Some", vec![telos_common::selector::SelectorSlot::Positional]),
            ),
            ("None", telos_native_meta::UniverseKey::Option, telos_common::selector::Selector::getter("None")),
            (
                "Ok",
                telos_native_meta::UniverseKey::Result,
                telos_common::selector::Selector::method("Ok", vec![telos_common::selector::SelectorSlot::Positional]),
            ),
            (
                "Err",
                telos_native_meta::UniverseKey::Result,
                telos_common::selector::Selector::method("Error", vec![telos_common::selector::SelectorSlot::Positional]),
            ),
            (
                "Less",
                telos_native_meta::UniverseKey::Ordering,
                telos_common::selector::Selector::getter("Less"),
            ),
            (
                "Equal",
                telos_native_meta::UniverseKey::Ordering,
                telos_common::selector::Selector::getter("Equal"),
            ),
            (
                "Greater",
                telos_native_meta::UniverseKey::Ordering,
                telos_common::selector::Selector::getter("Greater"),
            ),
            (
                "Unordered",
                telos_native_meta::UniverseKey::Ordering,
                telos_common::selector::Selector::getter("Unordered"),
            ),
        ];

        for (alias, owner_key, selector) in aliases {
            let selector =
                selector.map_err(|error| crate::error::VmBootstrapError::Invariant(format!("invalid canonical variant alias `{alias}`: {error}")))?;
            let variant = telos_semantic::identity::VariantId::new(telos_semantic::core_surface::universe_declaration(owner_key), selector);
            if self.adt_registry.variant_by_semantic(&variant).is_some() {
                let alias_symbol = self.interner.intern(alias);
                match self.prelude_variant_bindings.get(&alias_symbol) {
                    Some(existing) if existing != &variant => {
                        return Err(crate::error::VmBootstrapError::Invariant(format!(
                            "canonical variant alias `{alias}` changed identity from {existing:?} to {variant:?}"
                        )));
                    }
                    Some(_) => {}
                    None => {
                        self.prelude_variant_bindings.insert(alias_symbol, variant);
                    }
                }
            }
        }
        Ok(())
    }

    /// Makes the source-authored `Error` constructors available on native
    /// error subclasses as well. These classes are presented by empty
    /// native declarations, so their metaclass rows do not receive the
    /// source constructor methods during class-body compilation even though
    /// their instance-side superclass is `Error`.
    pub(crate) fn bind_native_error_constructors(&mut self) {
        let error = self.universe.classes.error_class;
        let error_meta = self.heap.class(error).class;
        let constructors = ["call()", "call(_)"]
            .into_iter()
            .filter_map(|selector| {
                let symbol = self.interner.intern(selector);
                crate::heap::lookup_method_in_hierarchy(&self.heap, error_meta, symbol).map(|method| (symbol, method))
            })
            .collect::<Vec<_>>();

        for class in [
            self.universe.classes.message_not_understood_class,
            self.universe.classes.cannot_yield_across_native_frame_class,
            self.universe.classes.use_after_close_error_class,
        ] {
            let metaclass = self.heap.class(class).class;
            for (selector, method) in &constructors {
                if self.heap.class(metaclass).methods.contains_key(selector) {
                    continue;
                }
                self.heap.class_mut(metaclass).add_method(*selector, *method);
                self.publish_dispatch_class(metaclass);
            }
        }

        let class = self.universe.classes.use_after_close_error_class;
        let metaclass = self.heap.class(class).class;
        let selector = self.interner.intern("call(_)");
        if !self.heap.class(metaclass).methods.contains_key(&selector) {
            let method = crate::method::MethodObject::new_positional_primitive(
                selector,
                crate::method::SignatureKind::Method(1),
                |vm, receiver, args| crate::primitive::error::native_error_new(vm, receiver, args).map_err(Into::into),
                class,
            );
            let method = self.heap.alloc(crate::heap::Object::Method(Box::new(method)));
            self.heap.class_mut(metaclass).add_method(selector, method);
            self.publish_dispatch_class(metaclass);
        }
    }

    /// Finalizes every primordial class row's (and its metaclass's) base-name
    /// index (selectors.md §3.1, U16-Open) right after
    /// [`crate::native::install::install_registered_primitives`] wires up the native floor.
    ///
    /// The list is in dependency order (each row's superclass appears
    /// earlier), matching [`Self::finalize_class_base_names`]'s precondition.
    /// A later `.telos` reopen in a Universe source (or user code) re-finalizes its own
    /// row idempotently via [`crate::bytecode::Bytecode::FinalizeClass`] —
    /// this pass only guarantees every row has *some* finalized index, even
    /// one Universe source never touches (`Behavior`, `Metaclass`, `Message`,
    /// `Fiber`, …).
    fn finalize_all_primordial_base_names(&mut self) {
        let c = self.universe.classes;
        let rows = [
            c.any_class,
            c.object_class,
            c.value_class,
            c.data_class,
            c.sum_data_class,
            c.behavior_class,
            c.class_class,
            c.metaclass_class,
            c.number_class,
            c.string_class,
            c.nil_class,
            c.bool_class,
            c.true_class,
            c.false_class,
            c.method_class,
            c.function_class,
            c.closure_class,
            c.bound_method_class,
            c.symbol_class,
            c.selector_pattern_class,
            c.module_class,
            c.package_class,
            c.project_class,
            c.system_class,
            c.option_class,
            c.some_class,
            c.none_class,
            c.list_class,
            c.mut_map_class,
            c.mut_set_class,
            c.mutable_bag_class,
            c.indexed_dict_class,
            c.ordered_set_class,
            c.tuple_class,
            c.record_class,
            c.range_class,
            c.error_class,
            c.message_not_understood_class,
            c.fiber_class,
            c.cannot_yield_across_native_frame_class,
            c.family_class,
            c.unbound_family_class,
            c.associated_family_class,
        ];
        for class_id in rows {
            self.finalize_class_base_names(class_id);
            let meta_id = self.heap.class(class_id).class;
            self.finalize_class_base_names(meta_id);
        }
        let module_holders = self
            .module_registry
            .iter()
            .filter_map(|(_, record)| self.heap.module(record.object).behavior_class)
            .collect::<Vec<_>>();
        for holder in module_holders {
            self.finalize_class_base_names(holder);
            let meta_id = self.heap.class(holder).class;
            self.finalize_class_base_names(meta_id);
        }
    }

    /// Allocates a builtin package with `logical_name` and registers it in `vm.module_registry`.
    pub fn create_builtin_package(&mut self, logical_name: &str) -> crate::heap::ObjRef {
        if logical_name == "universe" {
            let id = telos_modules::ModuleId::universe_root();
            if let Some(rec) = self.module_registry.get(&id) {
                return rec.object;
            }
        }
        let mut ids = telos_modules::SyntheticProjectIdAllocator;
        let path = telos_modules::ModuleComponent::from_identifier(logical_name)
            .map(|c| telos_modules::ModulePath::from_components(vec![c]))
            .unwrap_or_else(|_| telos_modules::ModulePath::root());
        let id = telos_modules::ModuleId::synthetic(ids.allocate(), path);
        let kind = crate::heap::ModuleKind::Package;
        self.create_module_with_id(id, kind, logical_name, &format!("<builtin:{logical_name}>"))
    }
}

#[cfg(test)]
mod tests {
    use super::{UNIVERSE_AST_COMPILATIONS, UNIVERSE_INITIALIZER_EXECUTIONS, VM};
    use crate::modules::RuntimeLinkedRead;
    use std::sync::atomic::Ordering;

    struct UniverseBootstrapCounterScope;

    impl UniverseBootstrapCounterScope {
        fn enter() -> Self {
            super::COUNT_UNIVERSE_BOOTSTRAP.with(|enabled| enabled.set(true));
            Self
        }
    }

    impl Drop for UniverseBootstrapCounterScope {
        fn drop(&mut self) {
            super::COUNT_UNIVERSE_BOOTSTRAP.with(|enabled| enabled.set(false));
        }
    }

    #[test]
    fn kernel_bootstrap_has_no_native_or_source_state() {
        let vm = VM::new_kernel();

        assert!(vm.runtime_roots.is_none());
        assert!(vm.semantic_roots.is_none());
        assert!(vm.classes.is_empty());
        assert!(vm.module_registry.iter().next().is_none());
        assert_eq!(vm.universe_bootstrap_measurement(), super::super::UniverseBootstrapMeasurement::default());
    }

    #[test]
    fn kernel_bootstrap_missing_universe_root_is_structured() {
        let mut vm = VM::new_kernel();

        assert!(matches!(
            vm.universe_root_module(),
            Err(crate::error::VmBootstrapError::Invariant(message)) if message.contains("Universe root")
        ));
        assert!(matches!(
            vm.bind_primordial_universe(),
            Err(crate::error::VmBootstrapError::Invariant(message)) if message.contains("Universe root")
        ));
    }

    #[test]
    fn native_bootstrap_has_native_floor_without_source_semantic_roots() {
        let vm = VM::new_native();

        assert!(vm.runtime_roots.is_some());
        assert!(vm.semantic_roots.is_none());
        assert!(vm.module_registry.iter().next().is_some());
        assert_eq!(vm.universe_bootstrap_measurement(), super::super::UniverseBootstrapMeasurement::default());
    }

    #[test]
    fn lower_tier_source_root_access_is_explicitly_rejected() {
        let vm = VM::new_native();
        let error = vm.require_semantic_roots().expect_err("native VM must not expose source semantic roots");

        assert!(error.to_string().contains("source-authored Universe bootstrap"));
    }

    #[test]
    fn full_vms_keep_mutable_module_state_isolated() {
        let mut first = VM::new();
        let mut second = VM::new();
        let module = first.create_module("bootstrap_isolation_probe", "<test>");
        let symbol = first.interner.intern("value");

        first
            .define_global(module, symbol, crate::value::Value::int(42))
            .expect("probe global definition");
        assert_eq!(first.heap.module(module).get(symbol), Some(crate::value::Value::int(42)));
        let second_symbol = second.interner.intern("bootstrap_isolation_probe");
        assert!(second.find_module_by_symbol(second_symbol).is_none());
    }

    #[test]
    fn full_vm_publishes_semantic_roots_only_after_source_bootstrap() {
        let mut vm = VM::new();

        assert!(vm.semantic_roots.is_some());
        let ellipsis = vm.require_semantic_roots().expect("full VM owns semantic roots").ellipsis;
        // `ellipsis` is a source `const`, so the root is the canonical static
        // constant rather than a module global slot.
        let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("ellipsis").expect("ellipsis module component"),
        ]));
        let spec = vm.static_constant_spec(&module, "ellipsis").expect("ellipsis is a canonical static constant");
        let reference = vm.ensure_static_constant_materialized(&spec).expect("ellipsis constant materializes");
        let constant = vm.resolve_static_constant(reference).expect("ellipsis constant resolves");
        assert!(ellipsis.same_as(&constant));
    }

    #[test]
    fn canonical_linked_prefix_matches_runtime_materialization() {
        let canonical = crate::modules::canonical_universe_program().expect("canonical Universe compiler product");
        let (id, linked) = canonical
            .program()
            .linked
            .modules
            .iter()
            .find(|(_, module)| !module.bindings.imports.is_empty())
            .expect("Universe must contain a linked import");
        let expected_reads = linked.linked_reads.clone();
        let mut vm = VM::new_native();
        let _closure = vm
            .compile_universe_module(canonical, id)
            .expect("canonical module compiles with linked bindings");
        let runtime = vm.module_registry.get(id).expect("canonical runtime module").object;
        let actual_reads = vm.heap.module(runtime).linked_reads.clone();

        assert!(actual_reads.len() >= expected_reads.len());
        for (expected, actual) in expected_reads.iter().zip(actual_reads.iter()) {
            match (expected, actual) {
                (telos_modules::LinkedReadSpec::Module(target), RuntimeLinkedRead::Module(actual_target)) => {
                    assert_eq!(*actual_target, vm.module_registry.get(target).expect("linked module target").object);
                }
                (telos_modules::LinkedReadSpec::Binding(symbol), RuntimeLinkedRead::Binding(binding)) => {
                    let target = vm.module_registry.get(&symbol.module).expect("linked binding target").object;
                    let name = vm.interner.intern(&symbol.name);
                    assert_eq!(binding.module, target);
                    assert_eq!(Some(binding.slot as usize), vm.heap.module(target).slot_of(name));
                }
                (expected, actual) => panic!("linked read shape changed: {expected:?} -> {actual:?}"),
            }
        }
    }

    #[test]
    fn repeated_full_vms_reuse_global_compiler_work() {
        let _counter_scope = UniverseBootstrapCounterScope::enter();
        let canonical = crate::modules::canonical_universe_program().expect("canonical Universe compiler product");
        let modules_per_vm = canonical.bootstrap_order().len();
        let source_index_builds_before = crate::modules::canonical_universe::SOURCE_INDEX_BUILDS.load(Ordering::Relaxed);
        let native_verifications_before = crate::modules::canonical_universe::NATIVE_CONTRACT_VERIFICATIONS.load(Ordering::Relaxed);
        let canonical_links_before = crate::modules::canonical_universe::CANONICAL_LINKS.load(Ordering::Relaxed);
        let canonical_analyses_before = crate::modules::canonical_universe::CANONICAL_SEMANTIC_ANALYSES.load(Ordering::Relaxed);
        let formal_image_builds_before = telos_semantic::canonical_image::canonical_universe_formal_image_build_count();
        let complete_updates_before = telos_semantic::canonical_image::canonical_universe_complete_update_count();
        let program_projections_before = crate::modules::canonical_universe::CANONICAL_PROGRAM_PROJECTIONS.load(Ordering::Relaxed);
        let compile_before = UNIVERSE_AST_COMPILATIONS.load(Ordering::Relaxed);
        let execute_before = UNIVERSE_INITIALIZER_EXECUTIONS.load(Ordering::Relaxed);
        let full_bootstraps_before = crate::instrumentation::full_vm_bootstrap_count();
        let module_compiles_before = crate::instrumentation::universe_module_compilation_count();
        let initializer_runs_before = crate::instrumentation::universe_initializer_execution_count();

        let _a = VM::new_from_source();
        let _b = VM::new_from_source();
        let _c = VM::new_from_source();

        assert_eq!(
            crate::modules::canonical_universe::SOURCE_INDEX_BUILDS.load(Ordering::Relaxed),
            source_index_builds_before
        );
        assert_eq!(
            crate::modules::canonical_universe::NATIVE_CONTRACT_VERIFICATIONS.load(Ordering::Relaxed),
            native_verifications_before
        );
        assert_eq!(
            crate::modules::canonical_universe::CANONICAL_LINKS.load(Ordering::Relaxed),
            canonical_links_before
        );
        assert_eq!(
            crate::modules::canonical_universe::CANONICAL_SEMANTIC_ANALYSES.load(Ordering::Relaxed),
            canonical_analyses_before
        );
        assert_eq!(
            telos_semantic::canonical_image::canonical_universe_formal_image_build_count(),
            formal_image_builds_before
        );
        assert_eq!(
            telos_semantic::canonical_image::canonical_universe_complete_update_count(),
            complete_updates_before
        );
        assert_eq!(
            crate::modules::canonical_universe::CANONICAL_PROGRAM_PROJECTIONS.load(Ordering::Relaxed),
            program_projections_before
        );
        assert_eq!(UNIVERSE_AST_COMPILATIONS.load(Ordering::Relaxed) - compile_before, modules_per_vm * 3);
        assert_eq!(UNIVERSE_INITIALIZER_EXECUTIONS.load(Ordering::Relaxed) - execute_before, modules_per_vm * 3);
        assert!(crate::instrumentation::full_vm_bootstrap_count() >= full_bootstraps_before + 3);
        assert!(crate::instrumentation::universe_module_compilation_count() >= module_compiles_before + modules_per_vm * 3);
        assert!(crate::instrumentation::universe_initializer_execution_count() >= initializer_runs_before + modules_per_vm * 3);
    }
}
