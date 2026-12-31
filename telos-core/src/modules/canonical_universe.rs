//! Process-shared compiler product for the canonical source-authored Universe.
//!
//! This module owns only immutable, VM-independent products. Runtime
//! materialization, bytecode compilation, and source execution remain local to
//! each [`crate::vm::VM`].

use crate::modules::compile::ProgramSemanticDiagnostics;
use crate::modules::{AnalyzedProgram, CompiledProgram, ProgramCompiler};
use crate::native::{MODULE_FUNCTION_PRIMITIVES, NativeContractMode, NativeSourceIndex, PRIMITIVES, verify_native_contracts, verify_native_module_functions};
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};
use telos_common::identity::BUILTIN_UNIVERSE;
use telos_common::range::SourceRange;
use telos_modules::{
    AvailabilityAuthority, AvailabilityContract, AvailabilityProof, ExecutableLinkedProgram, FilesystemSourceProvider, ImportSurface, ModuleComponent,
    ModuleId, ModuleLinker, ModulePath, ModuleResolver, ProjectUniverse, RuntimeRequirementProduct, RuntimeRequirementTarget, RuntimeRequirementTiming,
    UniverseSourceProvider,
};
use telos_semantic::identity::{CallableId, ExpressionId};
use telos_semantic::match_semantics::ExhaustivenessResult;
use telos_semantic::snapshot::SemanticSnapshot;
use thiserror::Error;

#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

/// Immutable compiler-side representation of the canonical source Universe.
///
/// The product may be shared between VMs because it contains no heap handles,
/// runtime classes, closures, chunks, or mutable runtime registries.
#[derive(Clone, Debug)]
pub struct CanonicalUniverseProgram {
    /// VM-independent linked and lowered module program.
    program: Arc<CompiledProgram>,
    /// Canonical semantic authority shared with the persistent artifact producer.
    formal_image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
    /// Canonical parsed source units used by each VM's local compiler.
    source_index: Arc<NativeSourceIndex>,
    /// Modules reachable from the canonical Universe root.
    root_reachable: Arc<[ModuleId]>,
    /// Existing eager source-bootstrap order, retained without recomputation.
    bootstrap_order: Arc<[ModuleId]>,
    /// Availability guaranteed after the native installation floor.
    #[cfg(test)]
    native_floor_availability: AvailabilityContract,
    /// Exact products guaranteed after canonical Universe bootstrap.
    availability_after_bootstrap: AvailabilityContract,
    /// Compiler phase timings.
    pub(crate) phase_timings: crate::incremental::PhaseTimings,
    pub(crate) source_build_metrics: Option<&'static telos_semantic::canonical_image::CanonicalSourceBuildMetrics>,
}

impl CanonicalUniverseProgram {
    pub(crate) fn phase_timings(&self) -> &crate::incremental::PhaseTimings {
        &self.phase_timings
    }

    pub(crate) fn program(&self) -> &CompiledProgram {
        &self.program
    }

    pub(crate) fn formal_image(&self) -> &telos_semantic::canonical_image::CanonicalUniverseFormalImage {
        &self.formal_image
    }

    /// The source-built canonical authority can seed the same user analysis
    /// path as a deserialized Universe without duplicating its analysis.
    pub(crate) fn shared_formal_image(&self) -> Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage> {
        Arc::clone(&self.formal_image)
    }

    /// Serialization boundary composing the canonical semantic image with its
    /// retained runtime metadata and compatibility identity.
    pub fn compiler_image_view(&self) -> Option<CanonicalCompilerImageView<'_>> {
        let metadata = self.program.semantic_metadata.as_deref()?;
        Some(CanonicalCompilerImageView {
            formal: &self.formal_image,
            linked: &self.program.linked,
            metadata,
            bootstrap_order: &self.bootstrap_order,
            availability_after_bootstrap: &self.availability_after_bootstrap,
            compatibility: CanonicalCompatibilityIdentity {
                semantic_world: self.formal_image.world().clone(),
                semantic_model_version: metadata.header.semantic_model_version,
                native_surface_schema_version: metadata.header.native_surface_schema_version,
                native_catalog_fingerprint: telos_native_surface::catalog_fingerprint().0,
                metadata_schema_version: metadata.header.schema_version,
                interface_fingerprint: metadata.header.interface_fingerprint.0,
                source_fingerprint: metadata.header.source_fingerprint.0,
                type_prefix_extent: self.formal_image.type_prefix().type_count(),
                static_lineage_id: self.formal_image.static_lineage(),
            },
        })
    }

    pub(crate) fn source_index(&self) -> &NativeSourceIndex {
        &self.source_index
    }

    pub(crate) fn root_reachable(&self) -> &[ModuleId] {
        &self.root_reachable
    }

    pub(crate) fn bootstrap_order(&self) -> &[ModuleId] {
        &self.bootstrap_order
    }

    pub(crate) fn availability_after_bootstrap(&self) -> &AvailabilityContract {
        &self.availability_after_bootstrap
    }
}

/// Compatibility facts for the in-process canonical compiler image view.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CanonicalCompatibilityIdentity {
    pub semantic_world: telos_semantic::canonical_image::CanonicalSemanticWorldId,
    pub semantic_model_version: u32,
    pub native_surface_schema_version: u32,
    pub native_catalog_fingerprint: [u8; 16],
    pub metadata_schema_version: u32,
    pub interface_fingerprint: [u8; 16],
    pub source_fingerprint: [u8; 16],
    pub type_prefix_extent: usize,
    pub static_lineage_id: telos_semantic::static_value::StaticValueStoreId,
}

/// Serialization-ready view over the canonical semantic image and metadata.
#[derive(Clone, Debug)]
pub struct CanonicalCompilerImageView<'a> {
    pub formal: &'a telos_semantic::canonical_image::CanonicalUniverseFormalImage,
    /// Finalized executable linkage paired with the formal semantic graph.
    pub linked: &'a ExecutableLinkedProgram,
    pub metadata: &'a telos_type_meta::SemanticMetadataBundle,
    /// Exact canonical source-bootstrap schedule. Order is executable authority.
    pub bootstrap_order: &'a [ModuleId],
    /// Complete environment contract guaranteed after canonical bootstrap.
    pub availability_after_bootstrap: &'a AvailabilityContract,
    pub compatibility: CanonicalCompatibilityIdentity,
}

impl CanonicalCompilerImageView<'_> {
    pub fn capabilities(&self) -> telos_semantic::canonical_image::CanonicalImageCapabilities {
        let mut capabilities = self.formal.capabilities();
        capabilities.runtime_metadata_composed = true;
        capabilities
    }
}

/// Failure while deriving the process-shared canonical compiler product.
#[derive(Debug, Error)]
pub enum CanonicalUniverseBuildError {
    /// Canonical source discovery or parsing failed.
    #[error("canonical Universe source index failed: {0}")]
    SourceIndex(String),
    /// Native/source conformance failed.
    #[error("canonical native source contracts failed: {0}")]
    NativeContracts(String),
    /// A canonical interface could not be loaded.
    #[error("canonical Universe interface load failed for {module}: {error}")]
    InterfaceLoad { module: ModuleId, error: String },
    /// A canonical import could not be resolved.
    #[error("canonical Universe import resolution failed for {module} and {path}: {error}")]
    ImportResolution { module: ModuleId, path: String, error: String },
    /// Canonical source linking failed.
    #[error("canonical Universe linking failed: {0}")]
    Linking(String),
    /// Exact availability proof disagreed with the canonical installation path.
    #[error("canonical availability contract failed: {0}")]
    AvailabilityContract(String),
    /// Canonical semantic analysis panicked at its existing boundary.
    #[error("canonical Universe semantic analysis panicked")]
    SemanticAnalysisPanicked,
    /// Canonical semantic analysis failed without publishing a snapshot.
    #[error("canonical Universe semantic analysis failed: {0}")]
    SemanticAnalysisFailed(#[from] telos_semantic::SemanticUpdateFailure),
    /// Canonical source published error-severity semantic diagnostics. Each one
    /// is listed under the module that owns its primary range.
    #[error("canonical Universe source has semantic errors:\n{0}")]
    SemanticDiagnostics(Box<ProgramSemanticDiagnostics>),
    /// Canonical formal-image acquisition failed.
    #[error("canonical Universe formal image failed: {0}")]
    FormalImage(String),
    /// A semantic match product lacks the proof required for executable lowering.
    #[error("canonical Universe semantic product is not executable: match in {module} ({callable:?}) at {range:?} is {reason}")]
    NonExecutableMatch {
        module: Box<ModuleId>,
        callable: Box<CallableId>,
        expression: ExpressionId,
        range: SourceRange,
        reason: Box<str>,
    },
    /// Canonical semantic-to-runtime projection or compilation failed.
    #[error("canonical Universe compilation failed: {0}")]
    Compilation(String),
    /// Canonical root reachability/order derivation failed.
    #[error("canonical Universe bootstrap planning failed: {0}")]
    BootstrapPlanning(String),
    /// A root-reachable module is absent from the canonical parsed source index.
    #[error("canonical Universe root-reachable module {0} has no parsed source")]
    MissingReachableSource(ModuleId),
    /// A root-reachable module is absent from the compiled projection.
    #[error("canonical Universe root-reachable module {0} has no compiled module")]
    MissingReachableCompiledModule(ModuleId),
    /// A root-reachable module is absent from the linked program.
    #[error("canonical Universe root-reachable module {0} has no linked module")]
    MissingReachableLinkedModule(ModuleId),
    /// A bootstrap module is absent from the canonical parsed source index.
    #[error("canonical Universe bootstrap module {0} has no parsed source")]
    MissingBootstrapSource(ModuleId),
    /// A bootstrap module is absent from the compiled projection.
    #[error("canonical Universe bootstrap module {0} has no compiled module")]
    MissingBootstrapCompiledModule(ModuleId),
    /// A bootstrap module is absent from the linked program.
    #[error("canonical Universe bootstrap module {0} has no linked module")]
    MissingBootstrapLinkedModule(ModuleId),
    /// A finalized runtime dependency would initialize after its importer.
    #[error("canonical Universe bootstrap order initializes {importer} before runtime dependency {dependency}")]
    BootstrapRuntimeDependencyOrder { importer: ModuleId, dependency: ModuleId },
    /// The explicit eager bootstrap order must be a set-like ordering.
    #[error("canonical Universe bootstrap order contains duplicate module {0}")]
    DuplicateBootstrapModule(ModuleId),
}

static CANONICAL_UNIVERSE_PROGRAM: OnceLock<Result<CanonicalUniverseProgram, CanonicalUniverseBuildError>> = OnceLock::new();

#[cfg(test)]
pub(crate) static SOURCE_INDEX_BUILDS: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
pub(crate) static NATIVE_CONTRACT_VERIFICATIONS: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
pub(crate) static CANONICAL_LINKS: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
pub(crate) static CANONICAL_SEMANTIC_ANALYSES: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
pub(crate) static CANONICAL_PROGRAM_PROJECTIONS: AtomicUsize = AtomicUsize::new(0);

/// Returns the one immutable canonical Universe compiler product for this process.
pub fn canonical_universe_program() -> Result<&'static CanonicalUniverseProgram, &'static CanonicalUniverseBuildError> {
    canonical_universe_program_with_build_status().map(|(program, _)| program)
}

/// Distinguishes a new canonical program construction from process-local reuse.
pub(crate) fn canonical_universe_program_with_build_status() -> Result<(&'static CanonicalUniverseProgram, bool), &'static CanonicalUniverseBuildError> {
    let mut built_here = false;
    match CANONICAL_UNIVERSE_PROGRAM.get_or_init(|| {
        built_here = true;
        build_canonical_universe_program()
    }) {
        Ok(program) => Ok((program, built_here)),
        Err(error) => Err(error),
    }
}

fn build_canonical_universe_program() -> Result<CanonicalUniverseProgram, CanonicalUniverseBuildError> {
    build_canonical_universe_program_with_image(None)
}

/// Re-lowers current parsed sources using an already reconstructed or updated
/// formal image. Runtime requirements and metadata are projected in full.
pub(crate) fn build_canonical_universe_program_with_image(
    formal_image: Option<Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>>,
) -> Result<CanonicalUniverseProgram, CanonicalUniverseBuildError> {
    let provider = UniverseSourceProvider::new();
    build_canonical_universe_program_with_provider_and_image(&provider, formal_image, true)
}

/// Builds an uncached canonical compiler product from the supplied Universe
/// source provider. The same provider supplies parsed sources, interfaces, and
/// the formal semantic image so test overrides cannot mix with default-source
/// authority.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn build_canonical_universe_program_with_provider(
    provider: &UniverseSourceProvider,
) -> Result<CanonicalUniverseProgram, CanonicalUniverseBuildError> {
    build_canonical_universe_program_with_provider_and_image(provider, None, false)
}

/// Rebuilds the provider-derived compiler product against a supplied formal
/// image, without using the process-wide canonical-program cache.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn build_canonical_universe_program_with_provider_and_formal_image(
    provider: &UniverseSourceProvider,
    formal_image: Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>,
) -> Result<CanonicalUniverseProgram, CanonicalUniverseBuildError> {
    build_canonical_universe_program_with_provider_and_image(provider, Some(formal_image), false)
}

fn build_canonical_universe_program_with_provider_and_image(
    provider: &UniverseSourceProvider,
    formal_image: Option<Arc<telos_semantic::canonical_image::CanonicalUniverseFormalImage>>,
    use_builtin_formal_image_metrics: bool,
) -> Result<CanonicalUniverseProgram, CanonicalUniverseBuildError> {
    if std::env::var_os("TELOS_DENY_SOURCE_BOOTSTRAP").is_some() {
        panic!("Canonical universe program source bootstrap attempted while denied by TELOS_DENY_SOURCE_BOOTSTRAP");
    }
    #[cfg(any(test, feature = "test-timings"))]
    crate::instrumentation::record_canonical_universe_product_build();
    #[cfg(test)]
    SOURCE_INDEX_BUILDS.fetch_add(1, Ordering::Relaxed);
    let t_parse = std::time::Instant::now();
    #[cfg(any(test, feature = "test-support"))]
    let source_index = Arc::new(NativeSourceIndex::build_with_provider(provider).map_err(CanonicalUniverseBuildError::SourceIndex)?);
    #[cfg(not(any(test, feature = "test-support")))]
    let source_index = Arc::new(NativeSourceIndex::build_from_provider(provider).map_err(CanonicalUniverseBuildError::SourceIndex)?);
    let parse_ns = t_parse.elapsed().as_nanos() as u64;
    let descriptors = PRIMITIVES.iter().collect::<Vec<_>>();
    #[cfg(test)]
    NATIVE_CONTRACT_VERIFICATIONS.fetch_add(1, Ordering::Relaxed);
    verify_native_contracts(&source_index, &descriptors).map_err(|error| {
        let mut message = error.to_string();
        if telos_modules::builtin::universe_source_mode() == telos_modules::builtin::UniverseSourceMode::Live {
            message.push_str("; binary built before the Universe edit? rebuild with cargo");
        }
        CanonicalUniverseBuildError::NativeContracts(message)
    })?;
    for &key in telos_native_surface::NATIVE_TRAIT_DEFAULTS {
        let callable = crate::native::trait_default_callable(key).map_err(CanonicalUniverseBuildError::NativeContracts)?;
        if !source_index.trait_defaults.contains_key(&callable) {
            return Err(CanonicalUniverseBuildError::NativeContracts(format!(
                "native trait default {callable:?} lacks a canonical source anchor"
            )));
        }
    }
    verify_native_module_functions(
        &source_index,
        &MODULE_FUNCTION_PRIMITIVES.iter().collect::<Vec<_>>(),
        NativeContractMode::Strict,
    )
    .map_err(|error| {
        let mut message = error.to_string();
        if telos_modules::builtin::universe_source_mode() == telos_modules::builtin::UniverseSourceMode::Live {
            message.push_str("; binary built before the Universe edit? rebuild with cargo");
        }
        CanonicalUniverseBuildError::NativeContracts(message)
    })?;

    let t_link = std::time::Instant::now();
    let project_universe = Arc::new(ProjectUniverse::new());
    let filesystem = FilesystemSourceProvider::new();
    let mut resolver = ModuleResolver::with_universe_source_provider(&project_universe, &filesystem, provider.clone());
    let mut interfaces = BTreeMap::new();

    for unit in &source_index.units {
        let interface = resolver.load_interface(&unit.id).map_err(|error| CanonicalUniverseBuildError::InterfaceLoad {
            module: unit.id.clone(),
            error: error.to_string(),
        })?;
        interfaces.insert(unit.id.clone(), interface);
    }

    let mut resolved = BTreeMap::new();
    for (module, interface) in &interfaces {
        for import in &interface.imports {
            let path = match import {
                ImportSurface::Module(decl) => &decl.path,
                ImportSurface::Selective(decl) => &decl.path,
                ImportSurface::ReExport(decl) => &decl.path,
            };
            let target = resolver
                .resolve_import(module, path)
                .map_err(|error| CanonicalUniverseBuildError::ImportResolution {
                    module: module.clone(),
                    path: path.to_string(),
                    error: error.to_string(),
                })?;
            resolved.insert((module.clone(), path.to_string()), target.id);
        }
    }

    #[cfg(test)]
    CANONICAL_LINKS.fetch_add(1, Ordering::Relaxed);
    let linker = ModuleLinker::new(project_universe.clone(), interfaces);
    let symbolic = Arc::new(
        linker
            .link_semantic(ModuleId::universe_root(), &resolved)
            .map_err(|error| CanonicalUniverseBuildError::Linking(error.to_string()))?,
    );
    let sources: BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>> =
        source_index.units.iter().map(|unit| (unit.id.clone(), unit.clone())).collect();
    let symbolic_link_ns = t_link.elapsed().as_nanos() as u64;
    let (formal_image, semantic_ns, freeze_ns, source_build_metrics) = match formal_image {
        Some(image) => (image, 0, 0, None),
        None if use_builtin_formal_image_metrics => {
            let t_sem = std::time::Instant::now();
            #[cfg(test)]
            CANONICAL_SEMANTIC_ANALYSES.fetch_add(1, Ordering::Relaxed);
            let (img, metrics) = telos_semantic::canonical_image::canonical_universe_formal_image_with_build_metrics().map_err(|error| match error {
                telos_semantic::canonical_image::CanonicalImageError::SemanticUpdate(error) => CanonicalUniverseBuildError::SemanticAnalysisFailed(error),
                telos_semantic::canonical_image::CanonicalImageError::BootstrapPanicked => CanonicalUniverseBuildError::SemanticAnalysisPanicked,
                error => CanonicalUniverseBuildError::FormalImage(error.to_string()),
            })?;
            let elapsed = t_sem.elapsed().as_nanos() as u64;
            let freeze_ns = metrics.map_or(0, |metrics| metrics.freeze_ns);
            let semantic_ns = metrics.map_or(0, |_| elapsed.saturating_sub(freeze_ns));
            (img.clone(), semantic_ns, freeze_ns, metrics)
        }
        None => {
            let t_sem = std::time::Instant::now();
            #[cfg(test)]
            if !provider.is_canonical() {
                CANONICAL_SEMANTIC_ANALYSES.fetch_add(1, Ordering::Relaxed);
            }
            let image = telos_semantic::canonical_image::canonical_universe_formal_image_with_provider(provider).map_err(|error| match error {
                telos_semantic::canonical_image::CanonicalImageError::SemanticUpdate(error) => CanonicalUniverseBuildError::SemanticAnalysisFailed(error),
                telos_semantic::canonical_image::CanonicalImageError::BootstrapPanicked => CanonicalUniverseBuildError::SemanticAnalysisPanicked,
                error => CanonicalUniverseBuildError::FormalImage(error.to_string()),
            })?;
            (image, t_sem.elapsed().as_nanos() as u64, 0, None)
        }
    };
    let semantic = formal_image.snapshot().clone();
    if std::env::var_os("TELOS_DEBUG_MATCH").is_some() {
        for (module, diagnostics) in semantic.diagnostics.iter() {
            for d in diagnostics.iter() {
                if d.severity == telos_semantic::DiagnosticSeverity::Error {
                    eprintln!(
                        "DEBUGDIAG {:?} {:?} {:?} {} {:?} {:?}",
                        module,
                        d.code,
                        d.primary_range,
                        d.message,
                        d.notes,
                        d.labels.iter().map(|l| l.message.clone()).collect::<Vec<_>>()
                    );
                }
            }
        }
    }

    reject_semantic_errors(&semantic)?;
    if std::env::var_os("TELOS_DEBUG_SKIP_MATCH").is_none() {
        ensure_executable_match_coverage(&semantic)?;
    }

    let t_finalize_link = std::time::Instant::now();
    let runtime_modules = symbolic.modules.keys().cloned().collect();
    let mut requirements = semantic.generated_runtime_requirements.to_vec();
    let metadata_requirements = crate::modules::compile::runtime_metadata_type_requirements(&semantic, &sources, &runtime_modules, &requirements);
    requirements.extend(metadata_requirements);
    let native_floor_availability = native_floor_availability(&symbolic)?;
    let linked = Arc::new(
        linker
            .finalize_executable_with_availability((*symbolic).clone(), &semantic.import_phase_products, &requirements, &native_floor_availability)
            .map_err(|error| CanonicalUniverseBuildError::Linking(error.to_string()))?,
    );
    let link_ns = symbolic_link_ns + t_finalize_link.elapsed().as_nanos() as u64;

    let analyzed = AnalyzedProgram {
        compile_mode: crate::compiler::attributes::CompileMode::Debug,
        project_universe,
        runtime_modules: linked.modules.keys().cloned().collect(),
        linked,
        semantic,
        sources,
        entry: ModuleId::universe_root(),
    };
    #[cfg(test)]
    CANONICAL_PROGRAM_PROJECTIONS.fetch_add(1, Ordering::Relaxed);
    let t_lower = std::time::Instant::now();
    let program =
        ProgramCompiler::compile_analyzed_for_canonical_bootstrap(&analyzed).map_err(|error| CanonicalUniverseBuildError::Compilation(error.to_string()))?;
    let lower_ns = t_lower.elapsed().as_nanos() as u64;

    let root = ModuleId::universe_root();
    let root_reachable = source_index
        .reachable_units_from_roots(std::slice::from_ref(&root))
        .map_err(CanonicalUniverseBuildError::BootstrapPlanning)?;
    let bootstrap_roots = source_index.bootstrap_roots();
    // Source imports determine the complete execution candidate set, but
    // they may contain legal interface-only cycles. Keep a deterministic
    // provisional order here; the finalized semantic runtime graph below is
    // the authority for dependency-first initializer order and cycle checks.
    let provisional_bootstrap_order = source_index
        .reachable_units_from_roots(&bootstrap_roots)
        .map_err(CanonicalUniverseBuildError::BootstrapPlanning)?
        .into_iter()
        .collect::<Vec<_>>();
    // Module discovery owns the source initializer closure, while the
    // finalized runtime DAG owns dependency-first execution constraints. Use
    // the provisional order only to break ties between unrelated initializers.
    let bootstrap_order = align_bootstrap_order_with_runtime_dependencies(&program.linked.as_program().graphs.runtime, &provisional_bootstrap_order)?;

    validate_canonical_product(&source_index, &program, &root_reachable, &bootstrap_order)?;

    // Only modules whose source initializers execute can publish source-value
    // availability, even when other module identities are linked/catalogued.
    let availability_after_bootstrap = fully_initialized_universe_availability(&native_floor_availability, &program, &bootstrap_order);

    Ok(CanonicalUniverseProgram {
        program: Arc::new(program),
        formal_image,
        source_index,
        root_reachable: Arc::from(root_reachable.into_boxed_slice()),
        bootstrap_order: Arc::from(bootstrap_order.into_boxed_slice()),
        #[cfg(test)]
        native_floor_availability,
        availability_after_bootstrap,
        source_build_metrics,
        phase_timings: crate::incremental::PhaseTimings {
            parse_ns,
            link_ns,
            semantic_ns,
            freeze_ns,
            lower_ns,
            encode_ns: 0,
            validate_ns: 0,
        },
    })
}

/// The native materializer creates every canonical Universe module before any
/// source initializer. Only bindings listed by `UNIVERSE_BINDINGS` receive a
/// native-floor runtime-value proof; semantic declaration identities are
/// recorded separately and do not assert that reserved source-only slots are
/// populated.
fn native_floor_availability(symbolic: &telos_modules::SemanticLinkedProgram) -> Result<AvailabilityContract, CanonicalUniverseBuildError> {
    let before_source = RuntimeRequirementTiming::BeforeSourceExecution;
    let mut proofs = Vec::new();
    for (module, linked) in &symbolic.modules {
        proofs.push(AvailabilityProof {
            target: RuntimeRequirementTarget::Module(module.clone()),
            product: RuntimeRequirementProduct::RuntimeObject,
            authority: AvailabilityAuthority::NativeModuleMaterialization,
            available_at: before_source,
        });
        proofs.push(AvailabilityProof {
            target: RuntimeRequirementTarget::Module(module.clone()),
            product: RuntimeRequirementProduct::CanonicalIdentity,
            authority: AvailabilityAuthority::SemanticIdentityCatalog,
            available_at: before_source,
        });
        for name in linked.local_globals.keys() {
            proofs.push(AvailabilityProof {
                target: RuntimeRequirementTarget::Binding {
                    module: module.clone(),
                    name: name.clone(),
                },
                product: RuntimeRequirementProduct::CanonicalIdentity,
                authority: AvailabilityAuthority::SemanticIdentityCatalog,
                available_at: before_source,
            });
        }
    }
    for binding in telos_native_meta::UNIVERSE_BINDINGS {
        let module = universe_module_id(binding.key)?;
        proofs.push(AvailabilityProof {
            target: RuntimeRequirementTarget::Binding {
                module,
                name: binding.name.into(),
            },
            product: RuntimeRequirementProduct::RuntimeObject,
            authority: AvailabilityAuthority::NativeBindingCatalog,
            available_at: before_source,
        });
    }
    Ok(AvailabilityContract::from_proofs(proofs))
}

/// Source-initialized values are available only for modules whose source
/// initializers the canonical bootstrap actually executes. Discovery/linking
/// alone cannot certify that a runtime binding was populated.
fn fully_initialized_universe_availability(
    native_floor: &AvailabilityContract,
    program: &crate::modules::CompiledProgram,
    executed_modules: &[ModuleId],
) -> AvailabilityContract {
    let mut proofs = native_floor.proofs().cloned().collect::<Vec<_>>();
    let executed = executed_modules.iter().cloned().collect::<std::collections::BTreeSet<_>>();
    for (module, linked) in &program.linked.modules {
        if !module.project.is_universe() || !executed.contains(module) {
            continue;
        }
        proofs.push(AvailabilityProof {
            target: RuntimeRequirementTarget::Module(module.clone()),
            product: RuntimeRequirementProduct::RuntimeObject,
            authority: AvailabilityAuthority::FullyInitializedUniverse,
            available_at: RuntimeRequirementTiming::AfterBootstrap,
        });
        proofs.push(AvailabilityProof {
            target: RuntimeRequirementTarget::Module(module.clone()),
            product: RuntimeRequirementProduct::SourceInitializedValue,
            authority: AvailabilityAuthority::FullyInitializedUniverse,
            available_at: RuntimeRequirementTiming::AfterBootstrap,
        });
        for name in linked.bindings.local_globals.keys() {
            proofs.push(AvailabilityProof {
                target: RuntimeRequirementTarget::Binding {
                    module: module.clone(),
                    name: name.clone(),
                },
                product: RuntimeRequirementProduct::SourceInitializedValue,
                authority: AvailabilityAuthority::FullyInitializedUniverse,
                available_at: RuntimeRequirementTiming::AfterBootstrap,
            });
        }
    }
    if let Some(bundle) = &program.semantic_metadata {
        for root in bundle.module_roots.iter() {
            if let Some(module) = runtime_module_from_stable_ref(&root.module) {
                proofs.push(AvailabilityProof {
                    target: RuntimeRequirementTarget::Module(module),
                    product: RuntimeRequirementProduct::MetadataDescriptor,
                    authority: AvailabilityAuthority::FullyInitializedUniverse,
                    available_at: RuntimeRequirementTiming::AfterBootstrap,
                });
            }
        }
    }
    AvailabilityContract::from_proofs(proofs)
}

fn universe_module_id(key: telos_native_meta::UniverseKey) -> Result<ModuleId, CanonicalUniverseBuildError> {
    let components = key
        .source_path()
        .iter()
        .map(|component| ModuleComponent::from_identifier(component).map_err(|error| CanonicalUniverseBuildError::AvailabilityContract(error.to_string())))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ModuleId::universe(ModulePath::from_components(components)))
}

fn runtime_module_from_stable_ref(reference: &telos_type_meta::identity::StableModuleRef) -> Option<ModuleId> {
    match &reference.project {
        telos_type_meta::identity::StableProjectRef::Builtin { namespace, version } if BUILTIN_UNIVERSE.matches_identity(namespace, version) => {
            let components = reference
                .path
                .iter()
                .map(|component| ModuleComponent::from_identifier(component).ok())
                .collect::<Option<Vec<_>>>()?;
            Some(ModuleId::universe(ModulePath::from_components(components)))
        }
        _ => None,
    }
}

/// Rejects a snapshot that carries any error-severity diagnostic.
///
/// Semantic analysis publishes a complete snapshot even for ill-typed source,
/// so a successful update does not prove the source valid. Artifacts do not
/// retain aggregate diagnostics either: an error not reported here is lost, and
/// surfaces only as a misleading failure when the affected code runs. Warnings
/// and lower severities never reject the source.
fn reject_semantic_errors(snapshot: &SemanticSnapshot) -> Result<(), CanonicalUniverseBuildError> {
    let mut errors = ProgramSemanticDiagnostics::default();
    for diagnostic in snapshot.error_diagnostics() {
        errors.by_module.entry(diagnostic.primary.module.clone()).or_default().push(diagnostic.clone());
    }
    if errors.is_empty() {
        return Ok(());
    }
    Err(CanonicalUniverseBuildError::SemanticDiagnostics(Box::new(errors)))
}

/// Ensures the canonical product never asks executable lowering to interpret a
/// match whose semantic coverage proof is absent or blocked.
///
/// Source errors are already rejected by [`reject_semantic_errors`]. Backend
/// match lowering additionally consumes only a proven coverage product and
/// remains fail-closed as a defense in depth.
fn ensure_executable_match_coverage(snapshot: &SemanticSnapshot) -> Result<(), CanonicalUniverseBuildError> {
    let mut failures = Vec::new();

    for analysis in snapshot.callable_analyses.values() {
        for resolution in analysis.match_resolutions.values() {
            let reason = match &resolution.exhaustiveness {
                ExhaustivenessResult::Proven => continue,
                ExhaustivenessResult::Missing(witnesses) => {
                    format!("missing coverage proof ({} witness(es))", witnesses.len())
                }
                ExhaustivenessResult::Blocked(reason) => format!("blocked coverage proof: {reason:?}"),
            };
            if std::env::var_os("TELOS_DEBUG_MATCH").is_some() {
                eprintln!("DEBUGMATCH {:?} {} scrutinee={:?}", analysis.callable, reason, resolution.scrutinee);
                for expression in analysis.expressions.values() {
                    if !expression.knowledge.is_known() {
                        eprintln!("DEBUGEXPR {:?} {:?}", expression.range, expression.knowledge);
                    }
                }
            }
            let range = analysis
                .expressions
                .get(&resolution.expression)
                .map(|expression| expression.range)
                .unwrap_or(analysis.body_range);
            failures.push((
                analysis.callable.module().clone(),
                analysis.callable.clone(),
                resolution.expression,
                range,
                reason,
            ));
        }
    }

    failures.sort_by(|left, right| (&left.0, &left.1, left.3.start, left.3.end, &left.4).cmp(&(&right.0, &right.1, right.3.start, right.3.end, &right.4)));
    if let Some((module, callable, expression, range, reason)) = failures.into_iter().next() {
        return Err(CanonicalUniverseBuildError::NonExecutableMatch {
            module: Box::new(module),
            callable: Box::new(callable),
            expression,
            range,
            reason: reason.into_boxed_str(),
        });
    }

    Ok(())
}

fn validate_canonical_product(
    source_index: &NativeSourceIndex,
    program: &CompiledProgram,
    root_reachable: &[ModuleId],
    bootstrap_order: &[ModuleId],
) -> Result<(), CanonicalUniverseBuildError> {
    for id in root_reachable {
        if source_index.unit(id).is_none() {
            return Err(CanonicalUniverseBuildError::MissingReachableSource(id.clone()));
        }
        if !program.modules.contains_key(id) {
            return Err(CanonicalUniverseBuildError::MissingReachableCompiledModule(id.clone()));
        }
        if !program.linked.modules.contains_key(id) {
            return Err(CanonicalUniverseBuildError::MissingReachableLinkedModule(id.clone()));
        }
    }

    let mut seen = std::collections::BTreeSet::new();
    for id in bootstrap_order {
        if !seen.insert(id.clone()) {
            return Err(CanonicalUniverseBuildError::DuplicateBootstrapModule(id.clone()));
        }
        if source_index.unit(id).is_none() {
            return Err(CanonicalUniverseBuildError::MissingBootstrapSource(id.clone()));
        }
        if !program.modules.contains_key(id) {
            return Err(CanonicalUniverseBuildError::MissingBootstrapCompiledModule(id.clone()));
        }
        if !program.linked.modules.contains_key(id) {
            return Err(CanonicalUniverseBuildError::MissingBootstrapLinkedModule(id.clone()));
        }
    }

    // Only executed source initializers participate in this schedule check.
    // Dependencies satisfied by prior native-floor availability are absent
    // from the finalized graph, and nonexecuted targets have separate owners.
    validate_bootstrap_runtime_order(&program.linked.as_program().graphs.runtime, bootstrap_order)?;

    Ok(())
}

/// Stably topologically order the selected source initializer closure
/// against *effective*, finalized runtime dependencies. The source index
/// determines which modules execute; its authored-import-only order is not
/// authoritative when semantic-generated reads introduce additional edges.
/// Use the provisional order as a deterministic tie-breaker for unrelated
/// source initializers. It may itself include modules in an interface-only
/// source-import cycle; finalized runtime edges still must form a DAG.
fn align_bootstrap_order_with_runtime_dependencies(
    graph: &telos_modules::RuntimeDependencyGraph,
    authored_order: &[ModuleId],
) -> Result<Vec<ModuleId>, CanonicalUniverseBuildError> {
    let positions = authored_order
        .iter()
        .enumerate()
        .map(|(index, module)| (module.clone(), index))
        .collect::<BTreeMap<_, _>>();
    if positions.len() != authored_order.len() {
        let mut seen = std::collections::BTreeSet::new();
        let repeated = authored_order
            .iter()
            .find(|module| !seen.insert((*module).clone()))
            .expect("non-unique source order has a duplicate");
        return Err(CanonicalUniverseBuildError::DuplicateBootstrapModule(repeated.clone()));
    }

    let mut remaining = positions.keys().cloned().map(|module| (module, 0usize)).collect::<BTreeMap<_, _>>();
    let mut dependents = BTreeMap::<ModuleId, std::collections::BTreeSet<ModuleId>>::new();
    for importer in authored_order {
        for dependency in graph.dependencies(importer) {
            if !positions.contains_key(&dependency) {
                // Native-floor and other nonexecuted targets have a separate
                // availability owner, rather than a source initializer slot.
                continue;
            }
            *remaining.get_mut(importer).expect("source importer is in closure") += 1;
            dependents.entry(dependency).or_default().insert(importer.clone());
        }
    }

    let mut ready = remaining
        .iter()
        .filter(|(_, degree)| **degree == 0)
        .map(|(module, _)| (positions[module], module.clone()))
        .collect::<std::collections::BTreeSet<_>>();
    let mut result = Vec::with_capacity(authored_order.len());
    while let Some((_, module)) = ready.pop_first() {
        if let Some(affected) = dependents.get(&module) {
            for importer in affected {
                let count = remaining.get_mut(importer).expect("dependent importer is in closure");
                *count -= 1;
                if *count == 0 {
                    ready.insert((positions[importer], importer.clone()));
                }
            }
        }
        result.push(module);
    }

    if result.len() != authored_order.len() {
        return Err(CanonicalUniverseBuildError::BootstrapPlanning(
            "effective finalized runtime dependencies are cyclic within canonical source execution closure".into(),
        ));
    }

    Ok(result)
}

/// Validate actual runtime edges against the VM's source-execution schedule.
/// Linker acyclicity alone does not prove that the source-index order honors
/// a generated, unsatisfied runtime requirement.
fn validate_bootstrap_runtime_order(graph: &telos_modules::RuntimeDependencyGraph, bootstrap_order: &[ModuleId]) -> Result<(), CanonicalUniverseBuildError> {
    let positions = bootstrap_order
        .iter()
        .enumerate()
        .map(|(index, module)| (module.clone(), index))
        .collect::<BTreeMap<_, _>>();
    for importer in bootstrap_order {
        for dependency in graph.dependencies(importer) {
            if let Some(&dependency_position) = positions.get(&dependency) {
                if dependency_position >= positions[importer] {
                    return Err(CanonicalUniverseBuildError::BootstrapRuntimeDependencyOrder {
                        importer: importer.clone(),
                        dependency,
                    });
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CanonicalUniverseBuildError, canonical_universe_program};
    use std::sync::Arc;
    use telos_modules::{
        AvailabilityAuthority, ModuleComponent, ModuleId, ModulePath, RuntimeRequirementProduct, RuntimeRequirementTarget, RuntimeRequirementTiming,
        UniverseSourceProvider,
    };
    use telos_native_meta::UniverseKey;
    use telos_semantic::{DiagnosticCode, DiagnosticSeverity};

    #[test]
    fn finalized_bootstrap_order_respects_generated_edges_and_stable_authored_ties() {
        use telos_modules::{RuntimeDependencyEdge, RuntimeDependencyGraph, RuntimeDependencyReason};

        let importer = ModuleId::universe_root();
        let dependency = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("diagnostic").expect("module component"),
        ]));
        let independent = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("number").expect("module component"),
        ]));
        let mut graph = RuntimeDependencyGraph::default();
        graph.add(RuntimeDependencyEdge {
            importer: importer.clone(),
            dependency: dependency.clone(),
            range: Default::default(),
            reason: RuntimeDependencyReason::RuntimeDeclarationReference,
            provenance: None,
        });

        let aligned = super::align_bootstrap_order_with_runtime_dependencies(&graph, &[independent.clone(), importer.clone(), dependency.clone()])
            .expect("acyclic finalized dependencies can be honored by reordering");
        assert_eq!(aligned, [independent, dependency, importer]);
        super::validate_bootstrap_runtime_order(&graph, &aligned).expect("reconciled schedule honors finalized dependencies");
    }

    #[test]
    fn finalized_bootstrap_order_rejects_reversed_generated_dependency() {
        use telos_modules::{RuntimeDependencyEdge, RuntimeDependencyGraph, RuntimeDependencyReason};

        let importer = ModuleId::universe_root();
        let dependency = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("diagnostic").expect("module component"),
        ]));
        let mut graph = RuntimeDependencyGraph::default();
        graph.add(RuntimeDependencyEdge {
            importer: importer.clone(),
            dependency: dependency.clone(),
            range: Default::default(),
            reason: RuntimeDependencyReason::RuntimeDeclarationReference,
            provenance: None,
        });

        assert!(matches!(
            super::validate_bootstrap_runtime_order(&graph, &[importer.clone(), dependency.clone()]),
            Err(CanonicalUniverseBuildError::BootstrapRuntimeDependencyOrder {
                importer: actual_importer, dependency: actual_dependency
            }) if actual_importer == importer && actual_dependency == dependency
        ));
        super::validate_bootstrap_runtime_order(&graph, &[dependency, importer]).expect("dependency-first order must pass");
    }

    #[test]
    fn finalized_bootstrap_order_rejects_runtime_cycles() {
        use telos_modules::{RuntimeDependencyEdge, RuntimeDependencyGraph, RuntimeDependencyReason};

        let left = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("left").expect("module component"),
        ]));
        let right = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("right").expect("module component"),
        ]));
        let mut graph = RuntimeDependencyGraph::default();
        for (importer, dependency) in [(&left, &right), (&right, &left)] {
            graph.add(RuntimeDependencyEdge {
                importer: importer.clone(),
                dependency: dependency.clone(),
                range: Default::default(),
                reason: RuntimeDependencyReason::RuntimeDeclarationReference,
                provenance: None,
            });
        }

        assert!(matches!(
            super::align_bootstrap_order_with_runtime_dependencies(&graph, &[left, right]),
            Err(CanonicalUniverseBuildError::BootstrapPlanning(message))
                if message.contains("runtime dependencies are cyclic")
        ));
    }

    #[test]
    fn finalized_bootstrap_order_ignores_nonexecuted_dependency_targets() {
        use telos_modules::{RuntimeDependencyEdge, RuntimeDependencyGraph, RuntimeDependencyReason};

        let importer = ModuleId::universe_root();
        let dependency = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("diagnostic").expect("module component"),
        ]));
        let mut graph = RuntimeDependencyGraph::default();
        graph.add(RuntimeDependencyEdge {
            importer: importer.clone(),
            dependency,
            range: Default::default(),
            reason: RuntimeDependencyReason::RuntimeDeclarationReference,
            provenance: None,
        });

        super::validate_bootstrap_runtime_order(&graph, &[importer]).expect("nonexecuted target is not part of this source execution schedule");
    }

    #[test]
    fn canonical_semantic_failure_is_distinct_from_panic() {
        let error: CanonicalUniverseBuildError = telos_semantic::SemanticUpdateFailure::Failed("injected update failure".into()).into();
        assert!(
            matches!(error, CanonicalUniverseBuildError::SemanticAnalysisFailed(telos_semantic::SemanticUpdateFailure::Failed(message)) if message == "injected update failure")
        );
    }

    fn tuple_module() -> ModuleId {
        ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("tuple").expect("module component"),
        ]))
    }

    /// Serves canonical Universe source with `suffix` appended to `universe.tuple`.
    fn provider_with_tuple_suffix(suffix: &str) -> UniverseSourceProvider {
        let source = UniverseSourceProvider::new().source_text(&tuple_module()).expect("canonical Tuple source");
        UniverseSourceProvider::with_test_source_override(tuple_module(), Arc::from(format!("{source}\n{suffix}"))).expect("isolated Tuple provider")
    }

    #[test]
    fn semantic_error_in_universe_source_fails_the_build_with_module_and_range() {
        let provider = provider_with_tuple_suffix(
            "trait HiddenProbe { probe(_ value: Int) -> Int }\n\
             class HiddenTarget { private secret(_ value: Int) -> Int { return value } }\n\
             impl HiddenProbe for HiddenTarget { probe(_ value: Int) -> Int { return self.secret(value) } }\n",
        );
        let error = super::build_canonical_universe_program_with_provider(&provider).expect_err("a semantic error must fail the build");
        let CanonicalUniverseBuildError::SemanticDiagnostics(diagnostics) = &error else {
            panic!("expected semantic diagnostics, got {error}");
        };
        assert_eq!(diagnostics.by_module.keys().collect::<Vec<_>>(), [&tuple_module()]);
        let [diagnostic] = diagnostics.for_module(&tuple_module()) else {
            panic!("expected exactly one diagnostic, got {error}");
        };
        assert_eq!(diagnostic.code, DiagnosticCode::MemberInaccessible);
        let source = provider.source_text(&tuple_module()).expect("overridden Tuple source");
        let range = diagnostic.primary_range;
        assert!(source[range.start..range.end].contains("secret"), "range {range:?} must locate the call");

        let message = error.to_string();
        for expected in ["universe:tuple", "member.inaccessible", &format!("{range:?}")] {
            assert!(message.contains(expected), "`{expected}` missing from: {message}");
        }

        // Incremental builds analyze first, then lower the image they supply.
        let image = telos_semantic::canonical_image::canonical_universe_formal_image_with_provider(&provider).expect("analysis publishes a snapshot");
        let supplied = super::build_canonical_universe_program_with_provider_and_formal_image(&provider, image);
        assert!(
            matches!(supplied, Err(CanonicalUniverseBuildError::SemanticDiagnostics(_))),
            "a supplied image must pass the same gate"
        );
    }

    #[test]
    fn semantic_warning_in_universe_source_does_not_fail_the_build() {
        let canonical_len = UniverseSourceProvider::new().source_text(&tuple_module()).expect("canonical Tuple source").len();
        let provider = provider_with_tuple_suffix("class DeprecatedProbe { render(_ value: Any) -> String { return value.toString } }\n");
        let program = super::build_canonical_universe_program_with_provider(&provider).expect("a warning must not fail the build");
        let diagnostics = program.formal_image().snapshot().diagnostics_for(&tuple_module()).unwrap_or_default();
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Warning && diagnostic.primary_range.start > canonical_len),
            "the appended class must produce a warning: {diagnostics:?}"
        );
    }

    #[test]
    fn canonical_universe_program_is_process_singleton() {
        let first = canonical_universe_program().expect("canonical Universe compiler product");
        let second = canonical_universe_program().expect("canonical Universe compiler product");

        assert!(std::ptr::eq(first, second));
        assert!(std::sync::Arc::ptr_eq(&first.program, &second.program));
    }

    #[test]
    fn canonical_product_covers_every_bootstrap_module() {
        let canonical = canonical_universe_program().expect("canonical Universe compiler product");

        let bootstrap = canonical.bootstrap_order().iter().collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            bootstrap.len(),
            canonical.bootstrap_order().len(),
            "bootstrap order must not contain duplicates"
        );

        for id in canonical.bootstrap_order() {
            assert!(
                canonical.source_index().unit(id).is_some(),
                "bootstrap module {id} must have canonical parsed source"
            );
            assert!(
                canonical.program().modules.contains_key(id),
                "bootstrap module {id} must have compiled projection"
            );
            assert!(
                canonical.program().linked.modules.contains_key(id),
                "bootstrap module {id} must exist in linked program"
            );
        }
    }

    #[test]
    fn unexecuted_universe_modules_cannot_publish_source_initialized_value_proofs() {
        let canonical = canonical_universe_program().expect("canonical Universe compiler product");

        let empty_schedule = super::fully_initialized_universe_availability(&canonical.native_floor_availability, canonical.program(), &[]);
        assert!(
            !empty_schedule.proofs().any(|proof| {
                proof.authority == AvailabilityAuthority::FullyInitializedUniverse && proof.product == RuntimeRequirementProduct::SourceInitializedValue
            }),
            "linking a module must not assert that its source initializer executed"
        );

        let executed = canonical.bootstrap_order().iter().cloned().collect::<std::collections::BTreeSet<_>>();
        let source_values = canonical
            .availability_after_bootstrap()
            .proofs()
            .filter(|proof| {
                proof.authority == AvailabilityAuthority::FullyInitializedUniverse && proof.product == RuntimeRequirementProduct::SourceInitializedValue
            })
            .collect::<Vec<_>>();
        assert!(!source_values.is_empty(), "executed canonical modules publish source values");
        for proof in source_values {
            assert!(
                executed.contains(proof.target.module()),
                "module {} has a source-value proof without an executed initializer",
                proof.target.module()
            );
        }
    }

    #[test]
    fn native_floor_contract_matches_fresh_vm_values_and_excludes_source_only_slots() {
        let canonical = canonical_universe_program().expect("canonical Universe compiler product");
        let mut vm = crate::vm::VM::new_native();

        for binding in telos_native_meta::UNIVERSE_BINDINGS {
            let module = super::universe_module_id(binding.key).expect("catalog module path");
            let module_object = vm.module_registry.get(&module).expect("native floor module materialized").object;
            let name = vm.interner.intern(binding.name);
            let value = vm
                .heap
                .module(module_object)
                .get(name)
                .expect("catalog binding populated before source execution");
            if binding.key == UniverseKey::None {
                assert_eq!(value, crate::value::Value::none());
            } else {
                let expected = crate::value::Value::obj(vm.universe.classes.resolve(binding.key));
                assert!(value.same_as(&expected), "{} must retain its canonical class identity", binding.name);
            }
            assert!(canonical.native_floor_availability.proofs().any(|proof| {
                proof.target
                    == RuntimeRequirementTarget::Binding {
                        module: module.clone(),
                        name: binding.name.into(),
                    }
                    && proof.product == RuntimeRequirementProduct::RuntimeObject
                    && proof.authority == AvailabilityAuthority::NativeBindingCatalog
                    && proof.available_at == RuntimeRequirementTiming::BeforeSourceExecution
            }));
        }

        for class in canonical.source_index().census.classes.iter().filter(|class| class.universe_key.is_none()) {
            let module_object = vm
                .module_registry
                .get(&class.module)
                .expect("source-only module object exists at native floor")
                .object;
            let name = vm.interner.intern(&class.name);
            assert!(
                vm.heap.module(module_object).get(name).is_none(),
                "reserved source-only binding {}::{} is not an initialized native-floor value",
                class.module,
                class.name
            );
            assert!(!canonical.native_floor_availability.proofs().any(|proof| {
                proof.target
                    == RuntimeRequirementTarget::Binding {
                        module: class.module.clone(),
                        name: class.name.clone().into_boxed_str(),
                    }
                    && matches!(
                        proof.product,
                        RuntimeRequirementProduct::RuntimeObject | RuntimeRequirementProduct::SourceInitializedValue
                    )
            }));
        }
    }

    #[test]
    fn canonical_product_covers_every_root_reachable_module() {
        let canonical = canonical_universe_program().expect("canonical Universe compiler product");

        for id in canonical.root_reachable() {
            assert!(
                canonical.source_index().unit(id).is_some(),
                "root-reachable module {id} must have canonical parsed source"
            );
            assert!(
                canonical.program().modules.contains_key(id),
                "root-reachable module {id} must have compiled projection"
            );
            assert!(
                canonical.program().linked.modules.contains_key(id),
                "root-reachable module {id} must exist in linked program"
            );
        }
    }

    #[test]
    fn canonical_universe_program_preserves_result_identity() {
        let canonical = canonical_universe_program().expect("canonical Universe compiler product");
        let result_module = ModuleId::universe(ModulePath::from_components(
            UniverseKey::Result
                .source_path()
                .iter()
                .map(|component| ModuleComponent::from_identifier(component).expect("canonical module component"))
                .collect::<Vec<_>>(),
        ));
        let result_owner = telos_semantic::core_surface::universe_declaration(UniverseKey::Result);
        let result_lowering = &canonical.program.modules[&result_module].lowering;

        let result_enum = result_lowering
            .enums
            .iter()
            .find(|enum_lowering| enum_lowering.owner == result_owner)
            .expect("canonical Result enum lowering");
        assert!(result_enum.variants.iter().all(|variant| variant.id.owner == result_owner));
    }

    #[test]
    fn canonical_universe_program_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<super::CanonicalUniverseProgram>();
    }

    #[test]
    fn canonical_universe_lowers_collection_indexing_intrinsics() {
        use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation as Op;
        let canonical = canonical_universe_program().expect("canonical Universe compiler product");
        let ops: Vec<_> = canonical
            .program()
            .modules
            .values()
            .flat_map(|module| module.lowering.runtime_intrinsics.values().map(|spec| spec.operation))
            .collect();
        for expected in [Op::BytesRawAt, Op::ListRawAt, Op::ArrayRawAt, Op::VectorRawAt, Op::SliceRawAt] {
            assert!(ops.contains(&expected), "missing {expected:?} in canonical Universe lowering");
        }
    }
}
