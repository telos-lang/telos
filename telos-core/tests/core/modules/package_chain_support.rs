//! Shared fixtures and stable semantic-authority observation for package-chain
//! regressions (F04-R).
//!
//! The observation is projected from a package artifact's own bytes: its module
//! world (owned modules, import bindings and their canonical link targets) and
//! its portable executable (invocation targets, trait evidence). Every field is a
//! stable reference, so two independent loads compare equal exactly when they carry
//! the same canonical authority. Process-local IDs, rendered strings, and runtime
//! output never take part in equality.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::semantic::{
    PortableConformanceSlotV1, PortableFamilyTargetV1, PortableInvocationTargetV1, PortableTraitSelectionTargetV1, PortableTypeParameterOwnerV1,
};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::module_world_v5::{ModuleRefV1, ModuleWorldV5, TargetV2};
use telos_compiler_artifact::module_world_v8::ModuleWorldV8;
use telos_compiler_artifact::section::SectionKind;
use telos_core::modules::canonical_artifact::{
    LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc, load_universe_telosc_from_bytes, write_full_universe_telosc,
};
use telos_core::modules::canonical_universe::canonical_universe_program;
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableImplRef, StableModuleRef, StableProjectRef,
};

/// Reusable full Universe artifact for one test process; see `TELOS_TEST_FULL_TELOSC_PATH`.
pub(crate) fn full_universe(limits: &ValidationLimits, scratch: &Path) -> Arc<LoadedUniverseArtifact> {
    let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| scratch.join("universe.telosc"));
    if path.is_file() {
        return load_universe_telosc(&path, limits).expect("load reusable full Universe artifact");
    }
    let program = canonical_universe_program().expect("canonical universe program");
    let built = build_full_universe_telosc(program, limits).expect("build full Universe artifact");
    write_full_universe_telosc(&path, &built).expect("write reusable full Universe artifact");
    load_universe_telosc_from_bytes(&built.bytes, limits).expect("load full Universe artifact")
}

/// Writes package `name` with `files` under `src/` and path dependencies on
/// the sibling packages `dependencies`.
pub(super) fn package(root: &Path, name: &str, dependencies: &[&str], files: &[(&str, &str)]) -> PathBuf {
    let directory = root.join(name);
    std::fs::create_dir_all(directory.join("src")).expect("create package source root");
    let mut manifest = format!(
        "[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n\n[dependencies]\n"
    );
    for dependency in dependencies {
        manifest.push_str(&format!("{dependency} = {{ path = \"{}\" }}\n", root.join(dependency).display()));
    }
    std::fs::write(directory.join("Archon.toml"), manifest).expect("write package manifest");
    for (file, text) in files {
        std::fs::write(directory.join("src").join(file), text).expect("write package source");
    }
    directory
}

/// Denies canonical source acquisition: after this, `root` holds no package source.
pub(super) fn remove_package_source(root: &Path) {
    std::fs::remove_dir_all(root).expect("remove package source before admission");
    assert!(!root.exists(), "source-free row must have no provider source left on disk");
}

/// Canonical owner of one lexical import binding (F04-B). The binding name is
/// the consumer-local spelling; the target is the provider-owned identity.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum ImportTarget {
    /// The binding names a whole module.
    Module(StableModuleRef),
    /// The binding names `name` as bound inside `module`.
    Binding { module: StableModuleRef, name: Box<str> },
}

/// One consumer-local import binding and the canonical target it links to.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct ImportObservation {
    /// Module whose import row declares the local name.
    pub(super) importer: StableModuleRef,
    /// Consumer-local spelling.
    pub(super) local_name: Box<str>,
    /// Canonical provider-side target.
    pub(super) target: ImportTarget,
}

/// Stable callable selected by one behavioral invocation.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct CallObservation {
    /// Declaration whose lookup produced the selection.
    pub(super) lookup_owner: StableDeclarationRef,
    /// Exact selected callable.
    pub(super) callable: StableCallableRef,
}

/// Canonical selection made for one trait requirement.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum SelectionObservation {
    /// The requirement resolved to this exact callable.
    Callable(StableCallableRef),
    /// The requirement resolved to a data component of `owner`.
    DataComponent { owner: StableDeclarationRef, index: u32 },
}

/// Trait evidence carried across a package boundary: which implementation
/// witnessed which trait requirement, and what it selected.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct TraitEvidenceObservation {
    /// Implementation that supplies the evidence (stable owner, never a local ID).
    pub(super) source_impl: StableImplRef,
    /// Trait declaring the requirement.
    pub(super) requirement_owner: StableDeclarationRef,
    /// Requirement selector, exactly as encoded.
    pub(super) requirement_selector: Box<str>,
    /// Requirement dispatch side.
    pub(super) requirement_side: StableDispatchSide,
    /// Selected witness.
    pub(super) selection: SelectionObservation,
    /// Whether the witness is the trait's default rather than the impl's own body.
    pub(super) selection_is_trait_default: bool,
    /// Generic parameters bound for this selection, including associated outputs.
    pub(super) parameters: Vec<ParameterObservation>,
}

/// Trait requirement invoked through a generic receiver, resolved at call time by slot.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct RequirementObservation {
    /// Trait declaring the requirement.
    pub(super) owner: StableDeclarationRef,
    /// Requirement selector, exactly as encoded.
    pub(super) selector: Box<str>,
    /// Requirement dispatch side.
    pub(super) side: StableDispatchSide,
    /// Conformance slot the caller environment fills.
    pub(super) slot: u16,
}

/// Owner of one generic type parameter.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum ParameterOwner {
    /// Parameter of a nominal declaration.
    Declaration(StableDeclarationRef),
    /// Parameter of a callable.
    Callable(StableCallableRef),
    /// Parameter of an implementation.
    Implementation(StableImplRef),
}

/// One bound generic parameter, identified by its stable owner.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct ParameterObservation {
    /// Stable owner of the parameter.
    pub(super) owner: ParameterOwner,
    /// Position within the owner's parameter list.
    pub(super) index: u32,
}

/// Exact generic specialization of one callable, with the witnesses its conformance slots name.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct CallEnvironmentObservation {
    /// Specialized callable.
    pub(super) callable: StableCallableRef,
    /// Bound parameters, sorted and deduplicated.
    pub(super) parameters: Vec<ParameterObservation>,
    /// Witness callables named by the conformance slots, in slot order.
    pub(super) witnesses: Vec<StableCallableRef>,
}

/// Stable semantic authority carried by one package artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ArtifactAuthority {
    /// Project identity bound by the artifact.
    pub(super) project: StableProjectRef,
    /// Modules this artifact owns, in artifact row order.
    pub(super) modules: Vec<StableModuleRef>,
    /// Dependency modules this artifact references, in table order.
    pub(super) external_modules: Vec<StableModuleRef>,
    /// Import bindings, sorted and deduplicated.
    pub(super) imports: Vec<ImportObservation>,
    /// Behavioral invocation targets, sorted and deduplicated.
    pub(super) calls: Vec<CallObservation>,
    /// Trait evidence resolved to an exact witness, sorted and deduplicated.
    pub(super) trait_evidence: Vec<TraitEvidenceObservation>,
    /// Trait requirements invoked through generic receivers, sorted and deduplicated.
    pub(super) requirements: Vec<RequirementObservation>,
    /// Exact generic specializations, sorted and deduplicated.
    pub(super) environments: Vec<CallEnvironmentObservation>,
}

impl ArtifactAuthority {
    /// Trait evidence whose witness implementation is owned by `module`.
    pub(super) fn evidence_from(&self, module: &StableModuleRef) -> Vec<&TraitEvidenceObservation> {
        self.trait_evidence.iter().filter(|evidence| &evidence.source_impl.module == module).collect()
    }
}

/// The stable module whose path ends in `last` within one artifact's authority.
pub(super) fn module_named(authority: &ArtifactAuthority, last: &str) -> StableModuleRef {
    authority
        .modules
        .iter()
        .find(|module| module.path.last().is_some_and(|segment| segment.as_ref() == last))
        .cloned()
        .unwrap_or_else(|| panic!("artifact owns no module named `{last}`: {:?}", authority.modules))
}

/// Projects the stable authority of one package artifact from its bytes alone.
///
/// Reads only the module-world and executable sections; never package source.
pub(super) fn authority_of(bytes: &[u8], limits: &ValidationLimits) -> ArtifactAuthority {
    let container = TeloscContainerView::parse(bytes, limits).expect("parse package artifact");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let world = ModuleWorldV8::decode_any_with_allocation_budget(
        container.require_section(SectionKind::ModuleWorld).expect("package module-world section"),
        limits,
        &mut budget,
    )
    .expect("decode package module world")
    .module_world
    .module_world;
    let executable = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("package executable section"),
        limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode package executable image");

    let mut imports = Vec::new();
    for module in &world.modules {
        for binding in &module.import_bindings {
            let target = module.linked_reads.get(binding.index as usize).expect("import binding names a linked read");
            imports.push(ImportObservation {
                importer: module.identity.clone(),
                local_name: binding.name.as_str().into(),
                target: import_target(&world, target),
            });
        }
    }

    let mut calls = Vec::new();
    let mut trait_evidence = Vec::new();
    let mut requirements = Vec::new();
    let mut environments = Vec::new();
    for pool in &executable.semantic_pools {
        calls.extend(pool.associated_targets.iter().filter_map(call_observation));
        for family in &pool.family_descriptors {
            for entry in &family.entries {
                if let PortableFamilyTargetV1::Behavioral { target } = &entry.target {
                    calls.extend(call_observation(target));
                }
            }
        }
        for invocation in &pool.trait_requirement_invocations {
            requirements.push(RequirementObservation {
                owner: invocation.requirement.owner.clone(),
                selector: invocation.requirement.selector.as_str().into(),
                side: invocation.requirement.side,
                slot: invocation.requirement_slot,
            });
        }
        for environment in &pool.call_environments {
            let mut witnesses = Vec::new();
            for slot in &environment.conformance_slots {
                collect_witnesses(slot, &mut witnesses);
            }
            environments.push(CallEnvironmentObservation {
                callable: environment.callable.clone(),
                parameters: environment
                    .bindings
                    .iter()
                    .map(|binding| ParameterObservation {
                        owner: parameter_owner(&binding.parameter.owner),
                        index: binding.parameter.index,
                    })
                    .collect(),
                witnesses,
            });
        }
        for invocation in &pool.trait_invocations {
            let selection = match &invocation.selection {
                PortableTraitSelectionTargetV1::Callable { callable } => SelectionObservation::Callable(callable.clone()),
                PortableTraitSelectionTargetV1::DataComponent { component, .. } => SelectionObservation::DataComponent {
                    owner: component.owner.clone(),
                    index: component.index,
                },
            };
            trait_evidence.push(TraitEvidenceObservation {
                source_impl: invocation.source_impl.clone(),
                requirement_owner: invocation.requirement.owner.clone(),
                requirement_selector: invocation.requirement.selector.as_str().into(),
                requirement_side: invocation.requirement.side,
                selection,
                selection_is_trait_default: invocation.selection_is_trait_default,
                parameters: invocation
                    .type_bindings
                    .iter()
                    .map(|binding| ParameterObservation {
                        owner: parameter_owner(&binding.parameter.owner),
                        index: binding.parameter.index,
                    })
                    .collect(),
            });
        }
    }
    imports.sort();
    imports.dedup();
    calls.sort();
    calls.dedup();
    trait_evidence.sort();
    trait_evidence.dedup();
    requirements.sort();
    requirements.dedup();
    environments.sort();
    environments.dedup();

    let entry = world.modules.get(world.entry.0 as usize).expect("package artifact has a root module");
    ArtifactAuthority {
        project: entry.identity.project.clone(),
        modules: world.modules.iter().map(|module| module.identity.clone()).collect(),
        external_modules: world.external_modules.clone(),
        imports,
        calls,
        trait_evidence,
        requirements,
        environments,
    }
}

/// Witness callables a conformance slot names, in slot order (nested slots included).
fn collect_witnesses(slot: &PortableConformanceSlotV1, witnesses: &mut Vec<StableCallableRef>) {
    match slot {
        PortableConformanceSlotV1::Selection { callable, nested, .. } => {
            witnesses.push(callable.clone());
            for entry in nested {
                collect_witnesses(&entry.recipe, witnesses);
            }
        }
        PortableConformanceSlotV1::DerivedConditional { callable, nested, .. } => {
            witnesses.push(callable.clone());
            for entry in nested {
                collect_witnesses(&entry.recipe, witnesses);
            }
        }
        PortableConformanceSlotV1::Forwarded { .. } | PortableConformanceSlotV1::Packed { .. } => {}
    }
}

fn parameter_owner(owner: &PortableTypeParameterOwnerV1) -> ParameterOwner {
    match owner {
        PortableTypeParameterOwnerV1::Declaration { owner } => ParameterOwner::Declaration(owner.clone()),
        PortableTypeParameterOwnerV1::Callable { owner } => ParameterOwner::Callable(owner.clone()),
        PortableTypeParameterOwnerV1::Implementation { owner } => ParameterOwner::Implementation(owner.clone()),
    }
}

fn import_target(world: &ModuleWorldV5, target: &TargetV2) -> ImportTarget {
    match target {
        TargetV2::Module { module } => ImportTarget::Module(resolve_module(world, *module)),
        TargetV2::Binding { module, name } => ImportTarget::Binding {
            module: resolve_module(world, *module),
            name: name.as_str().into(),
        },
    }
}

fn resolve_module(world: &ModuleWorldV5, reference: ModuleRefV1) -> StableModuleRef {
    match reference {
        ModuleRefV1::Local { module } => world.modules[module.0 as usize].identity.clone(),
        ModuleRefV1::External { module } => world.external_modules[module.0 as usize].clone(),
    }
}

fn call_observation(target: &PortableInvocationTargetV1) -> Option<CallObservation> {
    match target {
        PortableInvocationTargetV1::Behavioral { lookup_owner, callable, .. } => Some(CallObservation {
            lookup_owner: lookup_owner.clone(),
            callable: callable.clone(),
        }),
        PortableInvocationTargetV1::VariantConstructor { .. }
        | PortableInvocationTargetV1::DataConstructor { .. }
        | PortableInvocationTargetV1::DataComponent { .. }
        | PortableInvocationTargetV1::Intrinsic { .. } => None,
    }
}

/// Rebuilds `bytes` with its executable image edited by `edit`; every other section is kept.
///
/// Hostile fixtures use this to mutate one semantic reference at the lowest layer that
/// can carry it (F04-R.T12), without touching the module world or the metadata.
pub(super) fn with_edited_executable(bytes: &[u8], limits: &ValidationLimits, edit: impl FnOnce(&mut ExecutableImageV1)) -> Vec<u8> {
    let view = TeloscContainerView::parse(bytes, limits).expect("parse package artifact");
    let mut budget = AllocationBudget::new(128 * 1024 * 1024);
    let mut image = ExecutableImageV1::decode(
        view.require_section(SectionKind::Executable).expect("package executable section"),
        limits,
        &ExecutableImageLimitsV1::default(),
        &mut budget,
    )
    .expect("decode package executable image");
    edit(&mut image);
    let payload = image.encode().expect("re-encode package executable image");
    let mut header = view.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in view.directory() {
        let section = if entry.kind == SectionKind::Executable {
            payload.clone()
        } else {
            view.require_section(entry.kind).expect("package section").to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, section);
    }
    builder.build().expect("rebuild package artifact")
}

/// Rewrites the implementation owner of every conformance-slot witness in a consumer executable.
pub(super) fn rewrite_conformance_witnesses(image: &mut ExecutableImageV1, mut rewrite: impl FnMut(&mut StableImplRef)) {
    for pool in &mut image.semantic_pools {
        for environment in &mut pool.call_environments {
            for slot in &mut environment.conformance_slots {
                if let PortableConformanceSlotV1::Selection { callable, .. } = slot {
                    if let StableCallableOwnerRef::Conformance(implementation) = &mut callable.owner {
                        rewrite(implementation);
                    }
                }
            }
        }
    }
}
