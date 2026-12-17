//! Turns explicit command-line inputs into a [`ResolvedBuildPlan`] and runs it.
//!
//! This is the only place the driver interprets its arguments as package
//! authority. Everything it produces goes through the same
//! [`ValidatedBuildPlan`] and plan executor that Archon uses.

use crate::cli::{CompileArgs, Documentation, Emit, InputArgs, RunArgs, VerifyArgs};
use crate::error::CliError;
use std::path::{Path, PathBuf};
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::presentation::DocumentationRetentionV1;
use telos_core::compiler::attributes::CompileMode;
use telos_core::modules::canonical_artifact::load_universe_telosc;
use telos_core::modules::{PackageBuildOptions, PackageDocumentation, load_package_telosc, load_package_telosc_from_bytes};
use telos_core::toolchain::{
    BuildAction, BuildRequest, DependencyKind, OutputRequest, PackageOrigin, PlanProjectId, ProjectInputAuthority, RequestedTarget, ResolvedArtifactAuthority,
    ResolvedBuildPlan, ResolvedCompilationConfiguration, ResolvedDependencyEdge, ResolvedPackageIdentity, ResolvedProjectNode, ResolvedSourceAuthority,
    ResolvedToolchainAuthority, ResolvedUniverseArtifact, SelectedTarget, UniverseAuthority, ValidatedBuildPlan, build_package_artifact_incremental,
    check_package, document_package,
};
use telos_modules::{ModuleComponent, ModulePath};

/// Compatibility label of direct invocations. There is no installed toolchain
/// to resolve under, so the toolchain and the named Universe share this label.
const DIRECT_COMPATIBILITY: &str = "telos-direct";

/// One dependency artifact named on the command line.
struct ArtifactSpec {
    name: String,
    version: String,
    path: PathBuf,
    digest: ArtifactDigest,
}

fn parse_hex_digest(text: &str) -> Result<ArtifactDigest, CliError> {
    if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(CliError::usage(format!("`{text}` is not a 64-digit hex digest")));
    }
    let mut bytes = [0u8; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).expect("validated hex digits");
    }
    Ok(ArtifactDigest(bytes))
}

/// The authenticated digest of the artifact at `path`.
fn file_digest(path: &Path, limits: &ValidationLimits) -> Result<ArtifactDigest, CliError> {
    let bytes = std::fs::read(path).map_err(|error| CliError::io(format!("{}: {error}", path.display())))?;
    let view = TeloscContainerView::parse(&bytes, limits).map_err(|error| CliError::artifact(format!("{}: {error}", path.display())))?;
    Ok(view.header().artifact_digest)
}

fn parse_artifact_spec(spec: &str, limits: &ValidationLimits) -> Result<ArtifactSpec, CliError> {
    let usage = || CliError::usage(format!("`{spec}` is not NAME@VERSION=FILE[#DIGEST]"));
    let (identity, location) = spec.split_once('=').ok_or_else(usage)?;
    let (name, version) = identity.split_once('@').ok_or_else(usage)?;
    if name.is_empty() || version.is_empty() || location.is_empty() {
        return Err(usage());
    }
    let (file, digest) = match location.rsplit_once('#') {
        Some((file, digest)) => (file, Some(parse_hex_digest(digest)?)),
        None => (location, None),
    };
    let path = PathBuf::from(file);
    // Naming a file without a digest makes that file its own authority.
    let digest = match digest {
        Some(digest) => digest,
        None => file_digest(&path, limits)?,
    };
    Ok(ArtifactSpec {
        name: name.into(),
        version: version.into(),
        path,
        digest,
    })
}

/// An explicitly supplied `--namespace`, which must already be an identifier.
fn explicit_namespace(namespace: &str) -> Result<ModuleComponent, CliError> {
    ModuleComponent::from_identifier(namespace).map_err(|error| CliError::usage(format!("`{namespace}` is not a valid module namespace: {error}")))
}

fn namespace_of(name: &str) -> Result<ModuleComponent, CliError> {
    ModuleComponent::from_physical(name).map_err(|error| CliError::usage(format!("`{name}` has no valid module namespace: {error}")))
}

fn entry_path(entry: &str) -> Result<ModulePath, CliError> {
    entry
        .split('.')
        .map(|part| ModuleComponent::from_identifier(part).map_err(|error| CliError::usage(format!("invalid entry module `{entry}`: {error}"))))
        .collect::<Result<Vec<_>, _>>()
        .map(ModulePath::from_components)
}

/// Everything a command needs after its arguments were turned into authority.
struct Prepared {
    plan: ValidatedBuildPlan,
    universe: std::sync::Arc<telos_core::modules::canonical_artifact::LoadedUniverseArtifact>,
    limits: ValidationLimits,
}

fn prepare(input: &InputArgs, action: BuildAction, target: RequestedTarget, outputs: OutputRequest) -> Result<Prepared, CliError> {
    let limits = ValidationLimits::default();
    let universe = load_universe_telosc(&input.universe, &limits)?;
    let universe_digest = match &input.universe_digest {
        Some(text) => parse_hex_digest(text)?,
        None => universe.artifact_digest(),
    };

    let direct = input
        .dependency
        .iter()
        .map(|spec| parse_artifact_spec(spec, &limits))
        .collect::<Result<Vec<_>, _>>()?;
    let transitive = input
        .transitive
        .iter()
        .map(|spec| parse_artifact_spec(spec, &limits))
        .collect::<Result<Vec<_>, _>>()?;
    let artifacts = direct.iter().chain(&transitive).collect::<Vec<_>>();

    let identity = |name: &str, version: &str, origin: PackageOrigin, namespace: Option<&str>| -> Result<ResolvedPackageIdentity, CliError> {
        Ok(ResolvedPackageIdentity {
            name: name.into(),
            namespace: namespace.map_or_else(|| namespace_of(name), explicit_namespace)?,
            version: version.into(),
            origin,
        })
    };
    let root_entry = entry_path(&input.entry)?;
    let root_id = PlanProjectId::new(0);
    let node_id = |index: usize| PlanProjectId::new(u32::try_from(index + 1).expect("artifact count fits u32"));

    let mut projects = vec![ResolvedProjectNode {
        id: root_id,
        package: identity(&input.name, &input.version, PackageOrigin::Workspace, input.namespace.as_deref())?,
        input: ProjectInputAuthority::Source(ResolvedSourceAuthority {
            source_root: input.package_root.clone(),
            entry: root_entry.clone(),
        }),
        dependencies: Vec::new(),
    }];
    for (index, artifact) in artifacts.iter().enumerate() {
        projects.push(ResolvedProjectNode {
            id: node_id(index),
            package: identity(&artifact.name, &artifact.version, PackageOrigin::Path, None)?,
            input: ProjectInputAuthority::Artifact(ResolvedArtifactAuthority {
                path: artifact.path.clone(),
                digest: artifact.digest,
                authorized_name: artifact.name.clone(),
                authorized_version: artifact.version.clone(),
            }),
            dependencies: Vec::new(),
        });
    }
    for (index, artifact) in direct.iter().enumerate() {
        projects[0].dependencies.push(ResolvedDependencyEdge {
            alias: namespace_of(&artifact.name)?,
            target: node_id(index),
            kind: DependencyKind::Normal,
        });
    }
    let position = |name: &str| {
        artifacts
            .iter()
            .position(|artifact| artifact.name == name)
            .ok_or_else(|| CliError::usage(format!("--edge names `{name}`, which is not a supplied artifact")))
    };
    for edge in &input.edge {
        let (parent, child) = edge.split_once(':').ok_or_else(|| CliError::usage(format!("`{edge}` is not PARENT:CHILD")))?;
        let (parent, child) = (position(parent)?, position(child)?);
        let alias = namespace_of(&artifacts[child].name)?;
        projects[parent + 1].dependencies.push(ResolvedDependencyEdge {
            alias,
            target: node_id(child),
            kind: DependencyKind::Normal,
        });
    }

    let entry = (!matches!(target, RequestedTarget::Package)).then_some(root_entry);
    let plan = ResolvedBuildPlan {
        toolchain: ResolvedToolchainAuthority {
            id: concat!("telos-", env!("CARGO_PKG_VERSION")).into(),
            compatibility: DIRECT_COMPATIBILITY.into(),
        },
        universe: UniverseAuthority::Artifact(ResolvedUniverseArtifact {
            path: input.universe.clone(),
            digest: universe_digest,
            compatibility: DIRECT_COMPATIBILITY.into(),
        }),
        root: root_id,
        projects,
        request: BuildRequest {
            action,
            target: SelectedTarget { owner: root_id, target, entry },
        },
        configuration: ResolvedCompilationConfiguration {
            compile_mode: CompileMode::Debug,
        },
        outputs,
    };
    Ok(Prepared {
        plan: ValidatedBuildPlan::new(plan)?,
        universe,
        limits,
    })
}

/// `telos compile`: freeze the package into a `.telosc`.
pub fn compile(args: &CompileArgs) -> Result<(), CliError> {
    let Emit::Artifact = args.emit;
    let prepared = prepare(
        &args.input,
        BuildAction::Build,
        RequestedTarget::Library,
        OutputRequest::FreezePackageArtifact { artifact: args.output.clone() },
    )?;
    let options = PackageBuildOptions {
        documentation: match args.documentation {
            Documentation::None => DocumentationRetentionV1::None,
            Documentation::Public => DocumentationRetentionV1::Public,
            Documentation::All => DocumentationRetentionV1::All,
        },
    };
    let report = build_package_artifact_incremental(&prepared.plan, &prepared.universe, &prepared.limits, &options, &args.state, args.fresh)?;
    if args.explain {
        eprintln!("{}: {:?} (generation {})", args.input.name, report.disposition, report.generation);
    }
    println!("{} -> {}", args.input.name, args.output.display());
    Ok(())
}

/// Captures the package named by `input` and extracts all of its documentation.
pub fn prepare_documentation(input: &InputArgs) -> Result<PackageDocumentation, CliError> {
    let prepared = prepare(input, BuildAction::Check, RequestedTarget::Package, OutputRequest::CheckOnly)?;
    Ok(document_package(&prepared.plan, &prepared.universe, &prepared.limits)?)
}

/// `telos check`: semantic analysis without emitting anything.
pub fn check(args: &InputArgs) -> Result<(), CliError> {
    let prepared = prepare(args, BuildAction::Check, RequestedTarget::Package, OutputRequest::CheckOnly)?;
    check_package(&prepared.plan, &prepared.universe, &prepared.limits)?;
    println!("{} {}: no errors", args.name, args.version);
    Ok(())
}

/// `telos run`: install and initialize a package artifact from artifacts alone.
pub fn run_package(args: &RunArgs) -> Result<(), CliError> {
    if !args.program_args.is_empty() {
        return Err(CliError::usage(
            "program arguments are not yet transported to the runtime; run without `--` arguments",
        ));
    }
    let limits = ValidationLimits::default();
    let universe = load_universe_telosc(&args.universe, &limits)?;
    let loaded = load_package_telosc(&args.artifact, &universe, &args.with_artifact, &limits)?;
    if !loaded.is_executable() {
        return Err(CliError::artifact(format!("{} carries no portable executable", args.artifact.display())));
    }
    let mut vm = universe.new_vm().map_err(|error| CliError::runtime(format!("{error:?}")))?;
    // Diagnostic counts are opt-in and exclude Universe bootstrap.
    #[cfg(feature = "runtime-counters")]
    let report_interception = std::env::var_os("TELOS_INTERCEPTION_COUNTERS").is_some_and(|value| value == "1");
    #[cfg(feature = "runtime-counters")]
    if report_interception {
        vm.runtime_counters.interception = Default::default();
    }
    let result = loaded.install_into(&mut vm);
    #[cfg(feature = "runtime-counters")]
    if report_interception {
        let c = &vm.runtime_counters.interception;
        eprintln!(
            "[interception-counters] {}",
            serde_json::json!({
                "schema": 1,
                "package_completed": result.is_ok(),
                "proxy_stub_entries": c.proxy_stub_entries,
                "capture_entries": c.capture_entries,
                "target_surface_checks": c.target_surface_checks,
                "route_resolutions": c.route_resolutions,
                "value_contract_checks": c.value_contract_checks,
                "handler_entries": c.handler_entries,
                "continuation_entries": c.continuation_entries,
                "handler_result_checks": c.handler_result_checks,
                "proceed_result_checks": c.proceed_result_checks,
                "mapped_refinement_checks": c.mapped_refinement_checks,
                "mapped_refinement_identity_hits": c.mapped_refinement_identity_hits,
                "mapped_refinement_relation_fallbacks": c.mapped_refinement_relation_fallbacks,
            })
        );
    }
    result.map_err(|error| CliError::runtime(format!("{error:?}")))?;
    Ok(())
}

/// `telos verify`: read-only validation.
///
/// Reports internal validity. Whether the artifact is *authorized* for a
/// resolved package release needs resolver evidence that only a trusted caller
/// can supply, so it is stated as unchecked rather than implied.
pub fn verify(args: &VerifyArgs) -> Result<(), CliError> {
    let limits = ValidationLimits::default();
    let bytes = std::fs::read(&args.artifact).map_err(|error| CliError::io(format!("{}: {error}", args.artifact.display())))?;
    let view = TeloscContainerView::parse(&bytes, &limits).map_err(|error| CliError::artifact(format!("{}: {error}", args.artifact.display())))?;
    println!("{}: container valid, {} sections", args.artifact.display(), view.directory().len());
    if let Some(universe_path) = &args.universe {
        let universe = load_universe_telosc(universe_path, &limits)?;
        let dependencies = args
            .with_artifact
            .iter()
            .map(|path| std::fs::read(path).map_err(|error| CliError::io(format!("{}: {error}", path.display()))))
            .collect::<Result<Vec<_>, _>>()?;
        load_package_telosc_from_bytes(&bytes, &universe, &dependencies, &limits)
            .map_err(|error| CliError::artifact(format!("composition failed: {error}")))?;
        println!("composes over {} and {} dependency artifact(s)", universe_path.display(), dependencies.len());
    }
    println!("external authorization: not checked (requires resolver evidence)");
    Ok(())
}

/// A dependency artifact's documentation, read source-free for `telos doc --with-artifact`.
pub struct DocDependency {
    /// Dependency package name.
    pub name: String,
    /// Dependency package version.
    pub version: String,
    /// Module namespace references are qualified with.
    pub namespace: String,
    /// Retained documentation; `None` when the artifact has no `PRESENTATION` section.
    pub section: Option<telos_compiler_artifact::presentation::PresentationSectionV1>,
}

/// Loads `NAME@VERSION=FILE[#DIGEST]`, refusing a file whose digest differs from the named one.
pub fn load_doc_dependency(spec: &str) -> Result<DocDependency, CliError> {
    use telos_core::modules::{ArtifactPresentationPolicy, load_artifact_presentation};
    let limits = ValidationLimits::default();
    let parsed = parse_artifact_spec(spec, &limits)?;
    let bytes = std::fs::read(&parsed.path).map_err(|error| CliError::io(format!("{}: {error}", parsed.path.display())))?;
    let actual = TeloscContainerView::parse(&bytes, &limits)
        .map_err(|error| CliError::artifact(format!("{}: {error}", parsed.path.display())))?
        .header()
        .artifact_digest;
    if actual != parsed.digest {
        return Err(CliError::artifact(format!(
            "{}: artifact digest does not match the one named for `{}`",
            parsed.path.display(),
            parsed.name
        )));
    }
    let section = load_artifact_presentation(&bytes, ArtifactPresentationPolicy::Documentation, &limits)
        .map_err(|error| CliError::artifact(format!("{}: {error}", parsed.path.display())))?;
    let namespace = namespace_of(&parsed.name)?.to_string();
    Ok(DocDependency {
        name: parsed.name,
        version: parsed.version,
        namespace,
        section,
    })
}
