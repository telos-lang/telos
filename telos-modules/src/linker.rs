//! Static symbol/import linking for a resolved module universe.

use crate::authority::ModuleAuthorityMap;
use crate::error::ModuleGraphError;
use crate::graph::{
    DependencyPhase, ModuleGraphs, ReferenceEdge, ReferenceKind, RuntimeDependencyEdge, RuntimeDependencyReason, RuntimeRequirementProduct,
    RuntimeRequirementProvenance, RuntimeRequirementTarget, RuntimeRequirementTiming, SemanticEdge, SemanticEdgeKind, SemanticNodeId,
};
use crate::identity::{ImportBindingLocalId, ModuleId, ModulePath, SourceImportBindingId};
use crate::interface::{
    ImportSurface, LinkedModuleInterface, LinkedModuleRoute, LinkedModuleRouteTarget, ModuleBindingAccess, ModuleBindingSemantics, UnlinkedModuleInterface,
    UnlinkedModuleRouteTarget,
};
use crate::project::ProjectUniverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::{ImportPath, NormalizedSelectorSpec, StaticSymbolRef};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorPattern, rebase_selector};
use thiserror::Error;

/// Semantic identity of a module-owned global declaration.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SymbolId {
    /// Module that owns the declaration.
    pub module: ModuleId,
    /// Declaration name in that module.
    pub name: Box<str>,
}

/// A target used by a linked read.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum LinkedReadSpec {
    /// Read the materialized module object.
    Module(ModuleId),
    /// Read a mutable global slot owned by the canonical symbol.
    Binding(SymbolId),
}

/// Executable requirement transported to the finalizer.
///
/// Every requirement contributes a runtime graph edge. Requirements that also
/// need a canonical external read carry its modules-owned target here so the
/// finalizer can allocate the read slot from the same authority as the graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeDependencyRequirement {
    pub importer: ModuleId,
    pub dependency: ModuleId,
    pub range: SourceRange,
    pub reason: RuntimeDependencyReason,
    pub read_target: Option<LinkedReadSpec>,
    /// Exact producer, target, product, and timing for this edge.
    pub provenance: RuntimeRequirementProvenance,
}

impl RuntimeDependencyRequirement {
    /// Returns the semantic obligation identity, excluding observation producer.
    ///
    /// The consumer is intentionally absent because valid requirements separately
    /// require `provenance.consumer == importer`. Distinct reads, targets, products,
    /// timings, reasons, and source spans remain distinct obligations.
    pub fn obligation_key(&self) -> RuntimeDependencyObligationKey<'_> {
        RuntimeDependencyObligationKey {
            importer: &self.importer,
            dependency: &self.dependency,
            range: self.range,
            reason: self.reason,
            read_target: self.read_target.as_ref(),
            target: &self.provenance.target,
            product: self.provenance.product,
            timing: self.provenance.timing,
        }
    }

    /// Orders the complete record, including read effect and observation
    /// provenance, independently of producer traversal order.
    pub fn canonical_cmp(&self, other: &Self) -> std::cmp::Ordering {
        (
            &self.importer,
            &self.dependency,
            self.range,
            self.reason,
            &self.read_target,
            &self.provenance.target,
            self.provenance.product,
            self.provenance.timing,
            &self.provenance.consumer,
            self.provenance.producer,
        )
            .cmp(&(
                &other.importer,
                &other.dependency,
                other.range,
                other.reason,
                &other.read_target,
                &other.provenance.target,
                other.provenance.product,
                other.provenance.timing,
                &other.provenance.consumer,
                other.provenance.producer,
            ))
    }

    pub fn edge(&self) -> RuntimeDependencyEdge {
        RuntimeDependencyEdge {
            importer: self.importer.clone(),
            dependency: self.dependency.clone(),
            range: self.range,
            reason: self.reason,
            provenance: Some(self.provenance.clone()),
        }
    }
}

/// Borrowed semantic identity for a generated runtime requirement.
///
/// Producer provenance is not part of this key: it records how an obligation
/// was observed, not a separate runtime obligation.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RuntimeDependencyObligationKey<'a> {
    importer: &'a ModuleId,
    dependency: &'a ModuleId,
    range: SourceRange,
    reason: RuntimeDependencyReason,
    read_target: Option<&'a LinkedReadSpec>,
    target: &'a RuntimeRequirementTarget,
    product: RuntimeRequirementProduct,
    timing: RuntimeRequirementTiming,
}

/// Authority that guarantees an exact product is installed by a given stage.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AvailabilityAuthority {
    /// Exact module identity was established by semantic linking.
    SemanticIdentityCatalog,
    /// Native binding was written by the Universe binding installation catalog.
    NativeBindingCatalog,
    /// Canonical module object was created by native Universe materialization.
    NativeModuleMaterialization,
    /// Descriptor was installed from the immutable semantic metadata bundle.
    SemanticMetadataBundle,
    /// The canonical source module initializer produced this value.
    CanonicalSourceInitializer,
    /// The full canonical Universe bootstrap completed before user execution.
    FullyInitializedUniverse,
}

/// One exact availability proof. It contains no VM or heap handles.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AvailabilityProof {
    /// Exact module or binding whose product is guaranteed.
    pub target: RuntimeRequirementTarget,
    /// Product guaranteed for the target.
    pub product: RuntimeRequirementProduct,
    /// Installation or initialization authority.
    pub authority: AvailabilityAuthority,
    /// Latest stage at which the product is guaranteed available.
    pub available_at: RuntimeRequirementTiming,
}

/// Immutable exact availability facts accepted during executable finalization.
///
/// Proofs are retained as one sorted, deduplicated vector. Source-backed
/// construction may canonicalize an arbitrary iterator; artifact import can
/// instead consume an already budgeted, validated canonical vector without
/// allocating a second tree-shaped collection.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AvailabilityContract {
    proofs: Vec<AvailabilityProof>,
}

impl AvailabilityContract {
    /// Builds a contract from immutable exact proofs.
    pub fn from_proofs(proofs: impl IntoIterator<Item = AvailabilityProof>) -> Self {
        let mut proofs = proofs.into_iter().collect::<Vec<_>>();
        proofs.sort();
        proofs.dedup();
        Self { proofs }
    }

    /// Adopts an already canonical proof vector without another collection
    /// allocation. Artifact import must validate and budget the vector before
    /// calling this constructor.
    pub fn from_canonical_proofs(proofs: Vec<AvailabilityProof>) -> Result<Self, &'static str> {
        if proofs.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err("availability proofs must be strictly sorted and unique");
        }
        Ok(Self { proofs })
    }

    /// Returns the exact proofs carried by this contract.
    pub fn proofs(&self) -> impl Iterator<Item = &AvailabilityProof> {
        self.proofs.iter()
    }

    fn satisfies(&self, provenance: &RuntimeRequirementProvenance) -> bool {
        self.witness_for(provenance).is_some()
    }

    fn witness_for(&self, provenance: &RuntimeRequirementProvenance) -> Option<&AvailabilityProof> {
        self.proofs.iter().find(|proof| {
            let available_for_consumer = proof.available_at <= provenance.timing
                || (proof.authority == AvailabilityAuthority::FullyInitializedUniverse
                    && provenance.timing == RuntimeRequirementTiming::DuringModuleInitializer);
            proof.target == provenance.target && proof.product == provenance.product && available_for_consumer
        })
    }
}

/// Exact availability evidence that caused an executable runtime edge to be omitted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeAvailabilityWitness {
    /// The dependency obligation discharged by the proof.
    pub requirement: RuntimeDependencyRequirement,
    /// The exact proof selected by executable finalization.
    pub proof: AvailabilityProof,
}

/// Canonical semantic target, independent of runtime read allocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SymbolicImportTarget {
    Module(ModuleId),
    Binding {
        symbol: SymbolId,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },
    Function {
        provider: ModuleId,
        selector: Selector,
    },
}

impl SymbolicImportTarget {
    /// Returns the binding symbol if this target is a binding.
    pub fn symbol(&self) -> Option<&SymbolId> {
        match self {
            Self::Binding { symbol, .. } => Some(symbol),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SymbolicImportBinding {
    pub id: SourceImportBindingId,
    pub local_name: Box<str>,
    pub local_selector: Selector,
    pub target: SymbolicImportTarget,
    /// Authored provider, which may differ from the canonical declaration owner.
    pub provider: ModuleId,
    pub kind: ReferenceKind,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SymbolicImportTable {
    pub bindings: BTreeMap<SourceImportBindingId, SymbolicImportBinding>,
    pub by_local_name: BTreeMap<Box<str>, BTreeMap<Selector, SourceImportBindingId>>,
}

impl SymbolicImportTable {
    /// Exact Getter capability for a local name (backwards-compatible value query).
    pub fn get(&self, name: &str) -> Option<&SymbolicImportBinding> {
        let getter = Selector::getter(name).ok()?;
        self.capability(name, &getter)
    }

    /// Looks up a capability by local name and exact selector.
    pub fn capability(&self, name: &str, selector: &Selector) -> Option<&SymbolicImportBinding> {
        self.by_local_name
            .get(name)
            .and_then(|map| map.get(selector))
            .and_then(|id| self.bindings.get(id))
    }

    /// Yields all capabilities registered under a local name.
    pub fn capabilities<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a SymbolicImportBinding> {
        self.by_local_name
            .get(name)
            .into_iter()
            .flat_map(|map| map.values())
            .filter_map(|id| self.bindings.get(id))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SemanticLinkedModule {
    pub interface: LinkedModuleInterface,
    pub local_globals: BTreeMap<Box<str>, GlobalBindingId>,
    pub imports: SymbolicImportTable,
}

/// Symbolic linkage has no runtime slots, graph or initialization order.
/// Executable consumers accept `LinkedProgram`, never this provisional type.
#[derive(Clone, Debug)]
pub struct SemanticLinkedProgram {
    pub universe: Arc<ProjectUniverse>,
    pub modules: BTreeMap<ModuleId, SemanticLinkedModule>,
    pub references: crate::graph::ReferenceGraph,
    pub semantics: crate::graph::SemanticGraph,
    pub entry: ModuleId,
}

impl SemanticLinkedProgram {
    /// Projects every symbolic source import into an executable-shaped program
    /// without claiming that its runtime graph has been validated.
    ///
    /// This compatibility projection is useful while a caller is migrating to
    /// semantic phase evidence. Executable compilation must use
    /// [`ModuleLinker::finalize_executable`] instead.
    pub fn to_unfinalized_program(&self) -> Arc<LinkedProgram> {
        let mut graphs = ModuleGraphs {
            references: self.references.clone(),
            semantics: self.semantics.clone(),
            runtime: crate::graph::RuntimeDependencyGraph::default(),
        };
        let mut modules = BTreeMap::new();

        for (module, symbolic) in &self.modules {
            graphs.runtime.add_node(module.clone());
            let mut bindings = ModuleBindingLayout {
                local_globals: symbolic.local_globals.clone().into(),
                imports: BTreeMap::new().into(),
                import_writes: BTreeMap::new().into(),
            };
            let mut linked_reads = Vec::new();

            for import in symbolic.imports.bindings.values() {
                let target_module = symbolic_import_target_module(&import.target);
                if let Some(read) = symbolic_import_read(&import.target) {
                    let slot = ImportBindingId(linked_reads.len() as u32);
                    linked_reads.push(read);
                    if matches!(
                        import.target,
                        SymbolicImportTarget::Binding {
                            access: ModuleBindingAccess::Set,
                            ..
                        }
                    ) {
                        bindings.import_writes.insert(import.local_name.clone(), slot);
                    } else {
                        bindings.imports.insert(import.local_name.clone(), slot);
                    }
                }

                graphs.runtime.add(RuntimeDependencyEdge {
                    importer: module.clone(),
                    dependency: target_module,
                    range: import.range,
                    reason: runtime_reason(import.kind),
                    provenance: None,
                });
            }

            let mut runtime_dependencies = graphs.runtime.dependencies(module);
            runtime_dependencies.sort();
            modules.insert(
                module.clone(),
                LinkedModule {
                    interface: symbolic.interface.clone(),
                    bindings,
                    linked_reads,
                    runtime_dependencies,
                },
            );
        }

        Arc::new(LinkedProgram {
            universe: self.universe.clone(),
            modules: modules.into(),
            graphs,
            entry: self.entry.clone(),
            initialization_order: Vec::new(),
        })
    }
}

fn symbolic_import_target_module(target: &SymbolicImportTarget) -> ModuleId {
    match target {
        SymbolicImportTarget::Module(module) => module.clone(),
        SymbolicImportTarget::Binding { symbol, .. } => symbol.module.clone(),
        SymbolicImportTarget::Function { provider, .. } => provider.clone(),
    }
}

fn symbolic_import_read(target: &SymbolicImportTarget) -> Option<LinkedReadSpec> {
    match target {
        SymbolicImportTarget::Module(module) => Some(LinkedReadSpec::Module(module.clone())),
        SymbolicImportTarget::Binding { symbol, .. } => Some(LinkedReadSpec::Binding(symbol.clone())),
        SymbolicImportTarget::Function { .. } => None,
    }
}

fn linked_read_module(target: &LinkedReadSpec) -> &ModuleId {
    match target {
        LinkedReadSpec::Module(module) => module,
        LinkedReadSpec::Binding(symbol) => &symbol.module,
    }
}

fn requirement_target_matches(read: &LinkedReadSpec, target: &RuntimeRequirementTarget) -> bool {
    match (read, target) {
        (LinkedReadSpec::Module(read), RuntimeRequirementTarget::Module(target)) => read == target,
        (LinkedReadSpec::Binding(read), RuntimeRequirementTarget::Binding { module, name }) => read.module == *module && read.name == *name,
        _ => false,
    }
}

fn requirement_target_from_read(read: &LinkedReadSpec) -> RuntimeRequirementTarget {
    match read {
        LinkedReadSpec::Module(module) => RuntimeRequirementTarget::Module(module.clone()),
        LinkedReadSpec::Binding(symbol) => RuntimeRequirementTarget::Binding {
            module: symbol.module.clone(),
            name: symbol.name.clone(),
        },
    }
}

fn runtime_reason(kind: ReferenceKind) -> RuntimeDependencyReason {
    match kind {
        ReferenceKind::WholeModuleImport => RuntimeDependencyReason::WholeModuleImport,
        ReferenceKind::ReExport => RuntimeDependencyReason::ReExport,
        _ => RuntimeDependencyReason::SelectiveValueImport,
    }
}

/// Whether semantic analysis covered every phase-relevant owner of a module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhaseEvidenceCoverage {
    Complete,
    Incomplete,
}

/// Conservative phase evidence for one source import binding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportPhaseSummary {
    pub phase: DependencyPhase,
    pub observed: bool,
}

/// Semantic phase product consumed by executable finalization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleImportPhaseProduct {
    pub module: ModuleId,
    pub bindings: crate::authority::ModuleAuthorityMap<SourceImportBindingId, ImportPhaseSummary>,
    pub coverage: PhaseEvidenceCoverage,
}

/// Read-only lookup accepted by executable finalization for source and frozen phase products.
pub trait ModuleImportPhaseProductLookup {
    fn get(&self, module: &ModuleId) -> Option<&ModuleImportPhaseProduct>;
}

impl ModuleImportPhaseProductLookup for BTreeMap<ModuleId, ModuleImportPhaseProduct> {
    fn get(&self, module: &ModuleId) -> Option<&ModuleImportPhaseProduct> {
        BTreeMap::get(self, module)
    }
}

impl ModuleImportPhaseProductLookup for crate::authority::ModuleAuthorityMap<ModuleId, ModuleImportPhaseProduct> {
    fn get(&self, module: &ModuleId) -> Option<&ModuleImportPhaseProduct> {
        crate::authority::ModuleAuthorityMap::get(self, module)
    }
}

impl<T: ModuleImportPhaseProductLookup> ModuleImportPhaseProductLookup for std::sync::Arc<T> {
    fn get(&self, module: &ModuleId) -> Option<&ModuleImportPhaseProduct> {
        (**self).get(module)
    }
}

/// The only linked product accepted by executable compilation/materialization.
#[derive(Clone, Debug)]
pub struct ExecutableLinkedProgram {
    program: LinkedProgram,
    canonical_runtime_reads: BTreeMap<(ModuleId, LinkedReadSpec), ImportBindingId>,
    runtime_requirements: Vec<RuntimeDependencyRequirement>,
    runtime_availability_witnesses: Vec<RuntimeAvailabilityWitness>,
}

impl ExecutableLinkedProgram {
    pub fn as_program(&self) -> &LinkedProgram {
        &self.program
    }

    /// Returns the immutable slot assigned to one canonical runtime target.
    pub fn runtime_read(&self, importer: &ModuleId, target: &LinkedReadSpec) -> Option<ImportBindingId> {
        self.canonical_runtime_reads.get(&(importer.clone(), target.clone())).copied()
    }

    /// Returns the canonical runtime read map for one importing module.
    pub fn runtime_reads_for(&self, importer: &ModuleId) -> impl Iterator<Item = (&LinkedReadSpec, ImportBindingId)> {
        self.canonical_runtime_reads
            .iter()
            .filter_map(move |((module, target), slot)| (module == importer).then_some((target, *slot)))
    }

    /// Returns exact availability proofs used to omit eager runtime edges.
    pub fn runtime_availability_witnesses(&self) -> &[RuntimeAvailabilityWitness] {
        &self.runtime_availability_witnesses
    }

    /// Validates a legacy conservative link product before wrapping it in the
    /// executable stage. Unlike phase-aware finalization, this path retains all
    /// existing reads and runtime edges.
    /// Wraps one loaded artifact generation's already-validated linkage.
    ///
    /// Unlike [`Self::from_conservative_link`], runtime edges may target
    /// modules of earlier artifact generations, and the module map stays the
    /// immutable loaded authority. Read slots keep their validated layout.
    pub fn from_artifact_generation(program: LinkedProgram) -> Self {
        let mut canonical_runtime_reads = BTreeMap::new();
        for (module_id, module) in &program.modules {
            for (slot, read) in module.linked_reads.iter().enumerate() {
                canonical_runtime_reads
                    .entry((module_id.clone(), read.clone()))
                    .or_insert(ImportBindingId(slot as u32));
            }
        }
        Self {
            program,
            canonical_runtime_reads,
            runtime_requirements: Vec::new(),
            runtime_availability_witnesses: Vec::new(),
        }
    }

    pub fn from_conservative_link(mut program: LinkedProgram) -> Result<Self, LinkError> {
        let known_modules = program.modules.keys().cloned().collect::<BTreeSet<_>>();
        for module in program.graphs.runtime.nodes() {
            if !known_modules.contains(&module) {
                return Err(LinkError::MissingModule { module });
            }
        }

        let mut canonical_runtime_reads = BTreeMap::new();
        for (module_id, module) in &program.modules {
            for (slot, read) in module.linked_reads.iter().enumerate().map(|(slot, read)| (slot as u32, read)) {
                let dependency = linked_read_module(read);
                if !program.graphs.runtime.edges_from(module_id).iter().any(|edge| &edge.dependency == dependency) {
                    return Err(LinkError::UncoveredRuntimeRead {
                        importer: module_id.clone(),
                        dependency: dependency.clone(),
                    });
                }
                canonical_runtime_reads
                    .entry((module_id.clone(), read.clone()))
                    .or_insert(ImportBindingId(slot));
            }
            for slot in module.bindings.imports.values().chain(module.bindings.import_writes.values()) {
                if slot.0 as usize >= module.linked_reads.len() {
                    return Err(LinkError::InvalidImportSlot {
                        module: module_id.clone(),
                        slot: slot.0,
                    });
                }
            }
        }

        let initialization_order = program.graphs.runtime.initialization_order().map_err(LinkError::RuntimeCycle)?;
        for (module_id, module) in program
            .modules
            .as_source_mut()
            .expect("source linker output must remain mutable until finalization")
            .iter_mut()
        {
            module.runtime_dependencies = program.graphs.runtime.dependencies(module_id);
        }
        program.initialization_order = initialization_order;
        Ok(Self {
            program,
            canonical_runtime_reads,
            runtime_requirements: Vec::new(),
            runtime_availability_witnesses: Vec::new(),
        })
    }

    /// Returns the exact generated requirements retained during finalization.
    pub fn runtime_requirements(&self) -> &[RuntimeDependencyRequirement] {
        &self.runtime_requirements
    }
}

impl std::ops::Deref for ExecutableLinkedProgram {
    type Target = LinkedProgram;

    fn deref(&self) -> &Self::Target {
        &self.program
    }
}

/// Linked local binding layout. IDs are symbolic and VM-independent.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ModuleBindingLayout {
    /// Module-owned globals.
    pub local_globals: ModuleAuthorityMap<Box<str>, GlobalBindingId>,
    /// Immutable imported bindings.
    pub imports: ModuleAuthorityMap<Box<str>, ImportBindingId>,
    /// Write-capable imported bindings.
    pub import_writes: ModuleAuthorityMap<Box<str>, ImportBindingId>,
}

/// Index of a local global in a linked module layout.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct GlobalBindingId(pub u32);

/// Index of an imported linked read in a linked module layout.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ImportBindingId(pub u32);

/// A linked module and its VM-independent reads/dependencies.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkedModule {
    /// Canonical public interface.
    pub interface: LinkedModuleInterface,
    /// Local/import binding names.
    pub bindings: ModuleBindingLayout,
    /// Indexed reads emitted by a compiler.
    pub linked_reads: Vec<LinkedReadSpec>,
    /// Runtime dependencies in initialization order-independent form.
    pub runtime_dependencies: Vec<ModuleId>,
}

/// A closed, statically linked program plan.
#[derive(Clone, Debug)]
pub struct LinkedProgram {
    /// Resolved project/package universe.
    pub universe: Arc<ProjectUniverse>,
    /// Every linked reachable module.
    pub modules: ModuleAuthorityMap<ModuleId, LinkedModule>,
    /// Reference, semantic, and runtime graphs.
    pub graphs: ModuleGraphs,
    /// Selected entry module.
    pub entry: ModuleId,
    /// Deterministic runtime initialization order.
    pub initialization_order: Vec<ModuleId>,
}

/// Linker failure with source ownership retained for diagnostics.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum LinkError {
    /// A path used by an import was not resolved before linking.
    #[error("unresolved import '{path}' from module {module}")]
    UnresolvedImport { module: ModuleId, path: String, range: SourceRange },
    /// A selected route is absent from a target interface.
    ///
    /// `module` identifies the provider being queried; `importer` owns the
    /// source range and therefore owns the resulting diagnostic.
    #[error("module {module} does not export route '{selector}'")]
    MissingRoute {
        module: ModuleId,
        importer: ModuleId,
        selector: String,
        range: SourceRange,
    },
    /// A local name is not declared or imported.
    #[error("module {module} has no binding '{name}'")]
    MissingBinding { module: ModuleId, name: String, range: SourceRange },
    /// A linked name collides with another top-level binding.
    #[error("module {module} has colliding binding '{name}'")]
    BindingCollision { module: ModuleId, name: String, range: SourceRange },
    /// The selected entry or a statically reached module is absent from the
    /// interface universe supplied to the linker.
    #[error("module {module} is absent from the link universe")]
    MissingModule { module: ModuleId },
    /// An import slot points outside its module's finalized read table.
    #[error("module {module} has invalid finalized import slot {slot}")]
    InvalidImportSlot { module: ModuleId, slot: u32 },
    /// A linked read is not represented in the runtime initialization graph.
    #[error("runtime read from {importer} to {dependency} is not covered by the runtime graph")]
    UncoveredRuntimeRead { importer: ModuleId, dependency: ModuleId },
    /// A generated read target and its declared graph dependency disagree.
    #[error("runtime requirement from {importer} declares {dependency} but targets {target_module}")]
    RuntimeReadTargetMismatch {
        importer: ModuleId,
        dependency: ModuleId,
        target_module: ModuleId,
    },
    /// Generated requirement provenance does not describe its actual canonical target.
    #[error("runtime requirement from {importer} has provenance inconsistent with dependency {dependency}")]
    RuntimeRequirementProvenanceMismatch { importer: ModuleId, dependency: ModuleId },
    /// More than one producer claims the same semantic runtime obligation.
    #[error("duplicate runtime dependency obligation from {importer} to {dependency} at {range:?}")]
    DuplicateRuntimeDependencyRequirement {
        importer: ModuleId,
        dependency: ModuleId,
        range: SourceRange,
    },
    /// A re-export loop cannot produce a canonical symbol or route.
    #[error("cyclic re-export route involving module {module} and '{selector}'")]
    CyclicRoute { module: ModuleId, selector: String },
    /// A pattern import matched no public routes from the provider.
    #[error("selector pattern '{pattern}' matched no exported routes from module {module}")]
    ImportedSelectorEmpty {
        module: ModuleId,
        importer: ModuleId,
        pattern: String,
        range: SourceRange,
    },
    /// A static type lookup did not resolve to a type declaration.
    #[error("static type route '{name}' in module {module} must resolve to a declaration, found {found}")]
    StaticTypeRouteNotDeclaration {
        module: ModuleId,
        name: String,
        found: &'static str,
        range: SourceRange,
    },
    /// Duplicate route produced during pattern expansion.
    #[error("duplicate route '{selector}' in module {module}")]
    DuplicateRoute { module: ModuleId, selector: String, range: SourceRange },
    /// Runtime graph validation failed.
    #[error(transparent)]
    RuntimeCycle(#[from] ModuleGraphError),
}

impl LinkError {
    pub fn module(&self) -> Option<&ModuleId> {
        match self {
            Self::UnresolvedImport { module, .. }
            | Self::MissingRoute { module, .. }
            | Self::MissingBinding { module, .. }
            | Self::BindingCollision { module, .. }
            | Self::MissingModule { module }
            | Self::InvalidImportSlot { module, .. }
            | Self::CyclicRoute { module, .. }
            | Self::ImportedSelectorEmpty { module, .. }
            | Self::StaticTypeRouteNotDeclaration { module, .. }
            | Self::DuplicateRoute { module, .. } => Some(module),
            Self::UncoveredRuntimeRead { importer, .. }
            | Self::RuntimeReadTargetMismatch { importer, .. }
            | Self::RuntimeRequirementProvenanceMismatch { importer, .. } => Some(importer),
            Self::DuplicateRuntimeDependencyRequirement { importer, .. } => Some(importer),
            Self::RuntimeCycle(ModuleGraphError::RuntimeCycle { cycle, .. }) => cycle.first(),
        }
    }

    pub fn range(&self) -> SourceRange {
        match self {
            Self::UnresolvedImport { range, .. }
            | Self::MissingRoute { range, .. }
            | Self::MissingBinding { range, .. }
            | Self::BindingCollision { range, .. }
            | Self::ImportedSelectorEmpty { range, .. }
            | Self::StaticTypeRouteNotDeclaration { range, .. }
            | Self::DuplicateRoute { range, .. } => *range,
            Self::DuplicateRuntimeDependencyRequirement { range, .. } => *range,
            _ => SourceRange::default(),
        }
    }
}

/// Result of linking reachable components in workspace/tolerant mode.
#[derive(Clone, Debug)]
pub struct TolerantLinkResult {
    /// Linked program containing all successfully linked modules.
    pub program: LinkedProgram,
    /// Symbolic import tables and linked interfaces for semantic capability resolution.
    pub semantic_modules: BTreeMap<ModuleId, SemanticLinkedModule>,
    /// Diagnostics accumulated during linking.
    pub diagnostics: Vec<LinkError>,
    /// Modules whose interfaces or bindings failed to link and could not produce valid products.
    pub blocked_modules: BTreeSet<ModuleId>,
}

/// Static linker over source-local interfaces and pre-resolved import targets.
pub struct ModuleLinker {
    universe: Arc<ProjectUniverse>,
    interfaces: BTreeMap<ModuleId, UnlinkedModuleInterface>,
    external: Option<Arc<dyn crate::external_authority::ExternalModuleAuthority>>,
}

impl ModuleLinker {
    /// Creates a linker. The interface map is the complete source universe for
    /// this linking generation; no source is parsed during linking.
    pub fn new(universe: Arc<ProjectUniverse>, interfaces: BTreeMap<ModuleId, UnlinkedModuleInterface>) -> Self {
        Self {
            universe,
            interfaces,
            external: None,
        }
    }

    pub fn interfaces(&self) -> &BTreeMap<ModuleId, UnlinkedModuleInterface> {
        &self.interfaces
    }

    /// Resolves remote exports against completed immutable module products.
    /// External modules never become local linking or initialization work.
    pub fn with_external_modules(mut self, external: Arc<dyn crate::external_authority::ExternalModuleAuthority>) -> Self {
        self.external = Some(external);
        self
    }

    fn is_external(&self, module: &ModuleId) -> bool {
        self.external.as_ref().is_some_and(|image| image.contains(module))
    }

    /// Links all interfaces using `(importer, logical path)` resolutions.
    ///
    /// Resolution remains a separate phase so filesystem/package policy cannot
    /// accidentally leak into symbol linking.
    pub fn link(&self, entry: ModuleId, resolved: &BTreeMap<(ModuleId, String), ModuleId>) -> Result<LinkedProgram, LinkError> {
        self.link_inner(entry, resolved, false)
    }

    /// Links the currently available source universe while retaining modules
    /// whose imports are temporarily unresolved. This is used by persistent
    /// workspace updates so a deleted dependency can publish the importer and
    /// its semantic diagnostics instead of retaining the removed module in the
    /// last-known-good snapshot.
    pub fn link_with_unresolved_imports(&self, entry: ModuleId, resolved: &BTreeMap<(ModuleId, String), ModuleId>) -> Result<LinkedProgram, LinkError> {
        self.link_inner(entry, resolved, true)
    }

    /// Links the reachable component starting at `entry` in tolerant workspace mode,
    /// accumulating diagnostics and marking affected modules as blocked without
    /// failing unaffected canonical module products.
    pub fn link_component_tolerant(&self, entry: ModuleId, resolved: &BTreeMap<(ModuleId, String), ModuleId>) -> TolerantLinkResult {
        let reachable = match self.reachable_interfaces(&entry, resolved, true) {
            Ok(reachable) => reachable,
            Err(err) => {
                let mut blocked = BTreeSet::new();
                blocked.insert(entry.clone());
                return TolerantLinkResult {
                    program: LinkedProgram {
                        universe: self.universe.clone(),
                        modules: ModuleAuthorityMap::new(),
                        graphs: ModuleGraphs::default(),
                        entry,
                        initialization_order: Vec::new(),
                    },
                    semantic_modules: BTreeMap::new(),
                    diagnostics: vec![err],
                    blocked_modules: blocked,
                };
            }
        };
        let reachable_interfaces = self
            .interfaces
            .iter()
            .filter(|(module, _)| reachable.contains(*module))
            .map(|(module, interface)| (module.clone(), interface.clone()))
            .collect();
        let mut reachable_linker = ModuleLinker::new(self.universe.clone(), reachable_interfaces);
        reachable_linker.external = self.external.clone();
        let mut context = LinkContext::new(&reachable_linker, resolved, true, true);
        match context.build() {
            Ok((modules, graphs, initialization_order)) => {
                let semantic_modules = context.build_semantic_modules().unwrap_or_default();
                TolerantLinkResult {
                    program: LinkedProgram {
                        universe: self.universe.clone(),
                        modules: modules.into(),
                        graphs,
                        entry,
                        initialization_order,
                    },
                    semantic_modules,
                    diagnostics: context.diagnostics,
                    blocked_modules: context.blocked_modules,
                }
            }
            Err(err) => {
                let mut blocked = context.blocked_modules;
                blocked.insert(entry.clone());
                let mut diags = context.diagnostics;
                diags.push(err);
                TolerantLinkResult {
                    program: LinkedProgram {
                        universe: self.universe.clone(),
                        modules: ModuleAuthorityMap::new(),
                        graphs: ModuleGraphs::default(),
                        entry,
                        initialization_order: Vec::new(),
                    },
                    semantic_modules: BTreeMap::new(),
                    diagnostics: diags,
                    blocked_modules: blocked,
                }
            }
        }
    }

    /// Links the exact interfaces stored in this linker in tolerant workspace mode.
    pub fn link_component_interfaces_tolerant(&self, entry: ModuleId, resolved: &BTreeMap<(ModuleId, String), ModuleId>) -> TolerantLinkResult {
        let mut context = LinkContext::new(self, resolved, true, true);
        match context.build() {
            Ok((modules, graphs, initialization_order)) => {
                let semantic_modules = context.build_semantic_modules().unwrap_or_default();
                TolerantLinkResult {
                    program: LinkedProgram {
                        universe: self.universe.clone(),
                        modules: modules.into(),
                        graphs,
                        entry,
                        initialization_order,
                    },
                    semantic_modules,
                    diagnostics: context.diagnostics,
                    blocked_modules: context.blocked_modules,
                }
            }
            Err(err) => {
                let mut blocked = context.blocked_modules;
                blocked.insert(entry.clone());
                let mut diags = context.diagnostics;
                diags.push(err);
                TolerantLinkResult {
                    program: LinkedProgram {
                        universe: self.universe.clone(),
                        modules: ModuleAuthorityMap::new(),
                        graphs: ModuleGraphs::default(),
                        entry,
                        initialization_order: Vec::new(),
                    },
                    semantic_modules: BTreeMap::new(),
                    diagnostics: diags,
                    blocked_modules: blocked,
                }
            }
        }
    }

    /// Links every interface supplied to this linker, retaining the complete
    /// source universe for workspace-wide semantic analysis.
    pub fn link_all(&self, entry: ModuleId, resolved: &BTreeMap<(ModuleId, String), ModuleId>) -> Result<LinkedProgram, LinkError> {
        let mut context = LinkContext::new(self, resolved, false, false);
        context.build().map(|(modules, graphs, initialization_order)| LinkedProgram {
            universe: self.universe.clone(),
            modules: modules.into(),
            graphs,
            entry,
            initialization_order,
        })
    }

    /// Links all canonical names without runtime cycle validation or slot
    /// allocation. Semantic analysis can therefore resolve interface cycles.
    pub fn link_semantic(&self, entry: ModuleId, resolved: &BTreeMap<(ModuleId, String), ModuleId>) -> Result<SemanticLinkedProgram, LinkError> {
        if !self.interfaces.contains_key(&entry) {
            return Err(LinkError::MissingModule { module: entry });
        }
        let mut context = LinkContext::new(self, resolved, false, false);
        context.collect_imports_and_graphs()?;
        let modules = context.build_semantic_modules()?;
        Ok(SemanticLinkedProgram {
            universe: self.universe.clone(),
            modules,
            references: context.graphs.references,
            semantics: context.graphs.semantics,
            entry,
        })
    }

    /// Finalizes runtime slots and the strict initialization DAG from the
    /// symbolic product and semantic phase evidence. Missing or incomplete
    /// evidence remains runtime by construction.
    pub fn finalize_executable(
        &self,
        semantic: SemanticLinkedProgram,
        phase_products: &impl ModuleImportPhaseProductLookup,
    ) -> Result<ExecutableLinkedProgram, LinkError> {
        self.finalize_executable_with_requirements(semantic, phase_products, &[])
    }

    /// Finalizes runtime slots and the strict initialization DAG from
    /// symbolic imports, semantic phase evidence, and generated runtime
    /// declaration requirements. Missing or incomplete source evidence stays
    /// runtime by construction.
    pub fn finalize_executable_with_requirements(
        &self,
        semantic: SemanticLinkedProgram,
        phase_products: &impl ModuleImportPhaseProductLookup,
        requirements: &[RuntimeDependencyRequirement],
    ) -> Result<ExecutableLinkedProgram, LinkError> {
        self.finalize_executable_with_availability(semantic, phase_products, requirements, &AvailabilityContract::default())
    }

    /// Finalizes executable reads and strict runtime ordering using exact
    /// availability proofs. Read slots are allocated even when a proof removes
    /// the corresponding eager initialization edge.
    pub fn finalize_executable_with_availability(
        &self,
        semantic: SemanticLinkedProgram,
        phase_products: &impl ModuleImportPhaseProductLookup,
        requirements: &[RuntimeDependencyRequirement],
        availability: &AvailabilityContract,
    ) -> Result<ExecutableLinkedProgram, LinkError> {
        let SemanticLinkedProgram {
            universe,
            modules: semantic_modules,
            references,
            semantics,
            entry,
        } = semantic;
        let mut modules = BTreeMap::new();
        let mut graphs = ModuleGraphs {
            references,
            semantics,
            runtime: crate::graph::RuntimeDependencyGraph::default(),
        };
        let mut canonical_runtime_reads = BTreeMap::new();
        let mut runtime_availability_witnesses = Vec::new();
        for (module, symbolic) in semantic_modules {
            graphs.runtime.add_node(module.clone());
            let evidence = phase_products.get(&module);
            let mut bindings = ModuleBindingLayout {
                local_globals: symbolic.local_globals.clone().into(),
                imports: BTreeMap::new().into(),
                import_writes: BTreeMap::new().into(),
            };
            let mut linked_reads = Vec::new();
            let mut read_slots: BTreeMap<LinkedReadSpec, ImportBindingId> = BTreeMap::new();
            for (id, import) in symbolic.imports.bindings {
                let target_module = symbolic_import_target_module(&import.target);
                let runtime = match import.kind {
                    ReferenceKind::WholeModuleImport | ReferenceKind::ReExport => true,
                    ReferenceKind::SelectiveImport => {
                        evidence.is_none_or(|product| product.module != module || product.coverage != PhaseEvidenceCoverage::Complete)
                            || evidence
                                .and_then(|product| product.bindings.get(&id))
                                .is_none_or(|summary| !summary.observed || summary.phase == DependencyPhase::Runtime)
                    }
                    // This is not an authored import kind. If one reaches the
                    // executable projection without complete selective-import
                    // evidence, retain it conservatively.
                    ReferenceKind::InterfaceOnly => true,
                };
                if !runtime {
                    continue;
                }
                let Some(read) = symbolic_import_read(&import.target) else {
                    graphs.runtime.add(RuntimeDependencyEdge {
                        importer: module.clone(),
                        dependency: target_module.clone(),
                        range: import.range,
                        reason: runtime_reason(import.kind),
                        provenance: None,
                    });
                    continue;
                };
                let slot = *read_slots.entry(read.clone()).or_insert_with(|| {
                    let idx = ImportBindingId(linked_reads.len() as u32);
                    linked_reads.push(read.clone());
                    idx
                });
                canonical_runtime_reads.entry((module.clone(), read.clone())).or_insert(slot);
                if matches!(
                    import.target,
                    SymbolicImportTarget::Binding {
                        access: ModuleBindingAccess::Set,
                        ..
                    }
                ) {
                    bindings.import_writes.insert(import.local_name.clone(), slot);
                } else {
                    bindings.imports.insert(import.local_name.clone(), slot);
                }
                let read = &linked_reads[slot.0 as usize];
                let target = requirement_target_from_read(read);
                let default_provenance = RuntimeRequirementProvenance {
                    consumer: module.clone(),
                    producer: crate::graph::RuntimeRequirementProducer::ImportRead,
                    product: target.conservative_product(),
                    target,
                    timing: RuntimeRequirementTiming::DuringModuleInitializer,
                };
                let mut import_provenances = requirements
                    .iter()
                    .filter(|requirement| {
                        requirement.importer == module
                            && requirement.provenance.producer == crate::graph::RuntimeRequirementProducer::ImportRead
                            && requirement.read_target.as_ref() == Some(read)
                    })
                    .map(|requirement| requirement.provenance.clone())
                    .collect::<Vec<_>>();
                import_provenances.sort();
                import_provenances.dedup();
                let unsatisfied_provenance = import_provenances.iter().find(|provenance| !availability.satisfies(provenance)).cloned();
                let unsatisfied_default = import_provenances
                    .is_empty()
                    .then(|| (!availability.satisfies(&default_provenance)).then_some(default_provenance.clone()));
                if let Some(provenance) = unsatisfied_provenance.or_else(|| unsatisfied_default.flatten()) {
                    graphs.runtime.add(RuntimeDependencyEdge {
                        importer: module.clone(),
                        dependency: target_module.clone(),
                        range: import.range,
                        reason: runtime_reason(import.kind),
                        provenance: Some(provenance),
                    });
                } else if import_provenances.is_empty() {
                    if let Some(proof) = availability.witness_for(&default_provenance) {
                        runtime_availability_witnesses.push(RuntimeAvailabilityWitness {
                            requirement: RuntimeDependencyRequirement {
                                importer: module.clone(),
                                dependency: target_module,
                                range: import.range,
                                reason: runtime_reason(import.kind),
                                read_target: Some(read.clone()),
                                provenance: default_provenance,
                            },
                            proof: proof.clone(),
                        });
                    }
                }
            }
            modules.insert(
                module,
                LinkedModule {
                    interface: symbolic.interface,
                    bindings,
                    linked_reads,
                    runtime_dependencies: Vec::new(),
                },
            );
        }

        let known_modules = modules.keys().cloned().collect::<BTreeSet<_>>();
        let mut ordered_requirements = requirements.to_vec();
        ordered_requirements.sort_by(RuntimeDependencyRequirement::canonical_cmp);
        let mut seen_obligations = BTreeSet::new();
        for requirement in &ordered_requirements {
            if !seen_obligations.insert(requirement.obligation_key()) {
                return Err(LinkError::DuplicateRuntimeDependencyRequirement {
                    importer: requirement.importer.clone(),
                    dependency: requirement.dependency.clone(),
                    range: requirement.range,
                });
            }
        }
        for requirement in &ordered_requirements {
            if !known_modules.contains(&requirement.importer) {
                return Err(LinkError::MissingModule {
                    module: requirement.importer.clone(),
                });
            }
            // Canonical Universe modules are preinitialized by the VM and
            // may own source-backed bindings that the user program did not
            // import explicitly. They still participate in strict DAG checks
            // and receive finalized read slots, but are not compiled as part
            // of this linked source closure. Modules of precompiled package
            // artifacts are likewise initialized before this program.
            if !known_modules.contains(&requirement.dependency) && !requirement.dependency.project.is_universe() && !self.is_external(&requirement.dependency) {
                return Err(LinkError::MissingModule {
                    module: requirement.dependency.clone(),
                });
            }
            if let Some(target) = &requirement.read_target {
                let target_module = linked_read_module(target);
                if target_module != &requirement.dependency {
                    return Err(LinkError::RuntimeReadTargetMismatch {
                        importer: requirement.importer.clone(),
                        dependency: requirement.dependency.clone(),
                        target_module: target_module.clone(),
                    });
                }
                if let std::collections::btree_map::Entry::Vacant(entry) = canonical_runtime_reads.entry((requirement.importer.clone(), target.clone())) {
                    let linked = modules
                        .get_mut(&requirement.importer)
                        .expect("known runtime requirement importer has a linked module");
                    let slot = ImportBindingId(linked.linked_reads.len() as u32);
                    linked.linked_reads.push(target.clone());
                    entry.insert(slot);
                }
            }
            if requirement.provenance.consumer != requirement.importer
                || requirement.provenance.target.module() != &requirement.dependency
                || requirement
                    .read_target
                    .as_ref()
                    .is_some_and(|target| !requirement_target_matches(target, &requirement.provenance.target))
            {
                return Err(LinkError::RuntimeRequirementProvenanceMismatch {
                    importer: requirement.importer.clone(),
                    dependency: requirement.dependency.clone(),
                });
            }
            if let Some(proof) = availability.witness_for(&requirement.provenance) {
                runtime_availability_witnesses.push(RuntimeAvailabilityWitness {
                    requirement: requirement.clone(),
                    proof: proof.clone(),
                });
            } else {
                graphs.runtime.add(requirement.edge());
            }
        }

        runtime_availability_witnesses.sort_by(|left, right| left.requirement.canonical_cmp(&right.requirement).then_with(|| left.proof.cmp(&right.proof)));
        runtime_availability_witnesses.dedup();

        for (module, linked) in &mut modules {
            linked.runtime_dependencies = graphs.runtime.dependencies(module);
        }
        let initialization_order = graphs.runtime.initialization_order().map_err(LinkError::RuntimeCycle)?;
        Ok(ExecutableLinkedProgram {
            program: LinkedProgram {
                universe,
                modules: modules.into(),
                graphs,
                entry,
                initialization_order,
            },
            canonical_runtime_reads,
            runtime_requirements: ordered_requirements,
            runtime_availability_witnesses,
        })
    }

    fn link_inner(
        &self,
        entry: ModuleId,
        resolved: &BTreeMap<(ModuleId, String), ModuleId>,
        allow_unresolved_imports: bool,
    ) -> Result<LinkedProgram, LinkError> {
        let reachable = self.reachable_interfaces(&entry, resolved, allow_unresolved_imports)?;
        let reachable_interfaces = self
            .interfaces
            .iter()
            .filter(|(module, _)| reachable.contains(*module))
            .map(|(module, interface)| (module.clone(), interface.clone()))
            .collect();
        let mut reachable_linker = ModuleLinker::new(self.universe.clone(), reachable_interfaces);
        reachable_linker.external = self.external.clone();
        let mut context = LinkContext::new(&reachable_linker, resolved, allow_unresolved_imports, false);
        context.build().map(|(modules, graphs, initialization_order)| LinkedProgram {
            universe: self.universe.clone(),
            modules: modules.into(),
            graphs,
            entry,
            initialization_order,
        })
    }

    pub(crate) fn reachable_interfaces(
        &self,
        entry: &ModuleId,
        resolved: &BTreeMap<(ModuleId, String), ModuleId>,
        allow_unresolved_imports: bool,
    ) -> Result<BTreeSet<ModuleId>, LinkError> {
        if !self.interfaces.contains_key(entry) {
            return Err(LinkError::MissingModule { module: entry.clone() });
        }
        let mut reachable = BTreeSet::from([entry.clone()]);
        let mut pending = vec![entry.clone()];

        if let Some(project_id) = entry.project.as_resolved() {
            let root_id = ModuleId::resolved(project_id, ModulePath::root());
            if self.interfaces.contains_key(&root_id) && reachable.insert(root_id.clone()) {
                pending.push(root_id);
            }
        } else if let Some(sid) = entry.project.as_synthetic() {
            let root_id = ModuleId::synthetic(sid, ModulePath::root());
            if self.interfaces.contains_key(&root_id) && reachable.insert(root_id.clone()) {
                pending.push(root_id);
            }
        }

        while let Some(module) = pending.pop() {
            let interface = self.interfaces.get(&module).expect("reachable interface exists");
            for import in &interface.imports {
                let path = match import {
                    ImportSurface::Module(decl) => (&decl.path, decl.range),
                    ImportSurface::Selective(decl) => (&decl.path, decl.range),
                    ImportSurface::ReExport(decl) => (&decl.path, decl.range),
                };
                let Some(target) = resolved
                    .get(&(module.clone(), path.0.to_string()))
                    .cloned()
                    .filter(|target| self.interfaces.contains_key(target) || self.is_external(target))
                else {
                    if allow_unresolved_imports {
                        continue;
                    }
                    return Err(LinkError::UnresolvedImport {
                        module: module.clone(),
                        path: path.0.to_string(),
                        range: path.1,
                    });
                };
                if self.is_external(&target) {
                    continue;
                }
                if reachable.insert(target.clone()) {
                    pending.push(target.clone());
                }
                if let Some(project_id) = target.project.as_resolved() {
                    let mut curr_path = target.path.parent();
                    while let Some(parent) = curr_path {
                        let pkg_id = ModuleId::resolved(project_id, parent.clone());
                        if self.interfaces.contains_key(&pkg_id) && reachable.insert(pkg_id.clone()) {
                            pending.push(pkg_id);
                        }
                        curr_path = parent.parent();
                    }
                    let root_id = ModuleId::resolved(project_id, ModulePath::root());
                    if self.interfaces.contains_key(&root_id) && reachable.insert(root_id.clone()) {
                        pending.push(root_id);
                    }
                }
            }
            for route in interface.routes.values() {
                let UnlinkedModuleRouteTarget::CanonicalBinding { module: target, .. } = &route.target else {
                    continue;
                };
                if self.is_external(target) {
                    continue;
                }
                if !self.interfaces.contains_key(target) {
                    return Err(LinkError::MissingModule { module: target.clone() });
                }
                if reachable.insert(target.clone()) {
                    pending.push(target.clone());
                }
            }
        }
        Ok(reachable)
    }

    /// Resolves a declaration-only static symbol through the current module's
    /// local declarations or a whole-module import alias.
    pub fn resolve_static_symbol(
        &self,
        module: &ModuleId,
        reference: &StaticSymbolRef,
        resolved: &BTreeMap<(ModuleId, String), ModuleId>,
    ) -> Result<SymbolId, LinkError> {
        let interface = self.interfaces.get(module).ok_or_else(|| LinkError::MissingBinding {
            module: module.clone(),
            name: reference.root.clone(),
            range: reference.range,
        })?;
        if reference.is_bare() {
            if let Some(decl) = interface.declarations.get(&reference.root) {
                let found = match decl.semantics {
                    ModuleBindingSemantics::Declaration => {
                        return Ok(SymbolId {
                            module: module.clone(),
                            name: reference.root.clone().into_boxed_str(),
                        });
                    }
                    ModuleBindingSemantics::StaticConstant => "static constant",
                    ModuleBindingSemantics::Runtime { .. } => "runtime binding",
                };
                return Err(LinkError::StaticTypeRouteNotDeclaration {
                    module: module.clone(),
                    name: reference.root.clone(),
                    found,
                    range: reference.root_range,
                });
            }
            let mut context = LinkContext::new(self, resolved, false, false);
            context.collect_imports_and_graphs()?;
            let getter = Selector::getter(&reference.root).map_err(|_| LinkError::MissingBinding {
                module: module.clone(),
                name: reference.root.clone(),
                range: reference.root_range,
            })?;
            let key = (module.clone(), reference.root.clone().into_boxed_str(), getter);
            if let Some(target) = context.import_routes.get(&key) {
                match target {
                    LinkedModuleRouteTarget::Binding {
                        symbol,
                        semantics: ModuleBindingSemantics::Declaration,
                        access: ModuleBindingAccess::Get,
                    } => return Ok(symbol.clone()),
                    LinkedModuleRouteTarget::Binding {
                        semantics: ModuleBindingSemantics::StaticConstant,
                        ..
                    } => {
                        return Err(LinkError::StaticTypeRouteNotDeclaration {
                            module: module.clone(),
                            name: reference.root.clone(),
                            found: "static constant",
                            range: reference.root_range,
                        });
                    }
                    LinkedModuleRouteTarget::Binding {
                        semantics: ModuleBindingSemantics::Runtime { .. },
                        ..
                    } => {
                        return Err(LinkError::StaticTypeRouteNotDeclaration {
                            module: module.clone(),
                            name: reference.root.clone(),
                            found: "runtime binding",
                            range: reference.root_range,
                        });
                    }
                    LinkedModuleRouteTarget::Function { .. } => {
                        return Err(LinkError::StaticTypeRouteNotDeclaration {
                            module: module.clone(),
                            name: reference.root.clone(),
                            found: "function",
                            range: reference.root_range,
                        });
                    }
                    LinkedModuleRouteTarget::Module(_) => {
                        return Err(LinkError::StaticTypeRouteNotDeclaration {
                            module: module.clone(),
                            name: reference.root.clone(),
                            found: "runtime binding",
                            range: reference.root_range,
                        });
                    }
                    _ => {}
                }
            }
            if context.import_routes.keys().any(|(m, name, _)| m == module && name.as_ref() == reference.root) {
                return Err(LinkError::MissingRoute {
                    module: module.clone(),
                    importer: module.clone(),
                    selector: Selector::getter(&reference.root).map(|s| s.encode()).unwrap_or_else(|_| reference.root.clone()),
                    range: reference.root_range,
                });
            }
            return Err(LinkError::MissingBinding {
                module: module.clone(),
                name: reference.root.clone(),
                range: reference.root_range,
            });
        }

        let import = interface
            .imports
            .iter()
            .find_map(|import| {
                let ImportSurface::Module(decl) = import else { return None };
                let binding = decl
                    .alias
                    .as_ref()
                    .map(|alias| alias.name.as_str())
                    .or_else(|| default_module_binding(&decl.path))?;
                (binding == reference.root).then_some(decl)
            })
            .ok_or_else(|| LinkError::MissingBinding {
                module: module.clone(),
                name: reference.root.clone(),
                range: reference.root_range,
            })?;
        let target = resolved
            .get(&(module.clone(), import.path.to_string()))
            .cloned()
            .ok_or_else(|| LinkError::UnresolvedImport {
                module: module.clone(),
                path: import.path.to_string(),
                range: import.range,
            })?;
        if reference.members.len() != 1 {
            return Err(LinkError::MissingBinding {
                module: target,
                name: reference.leaf_name().to_string(),
                range: reference.range,
            });
        }
        let name = reference.leaf_name();
        let mut context = LinkContext::new(self, resolved, false, false);
        context.collect_imports_and_graphs()?;
        let getter = Selector::getter(name).map_err(|_| LinkError::MissingRoute {
            module: target.clone(),
            importer: module.clone(),
            selector: name.to_string(),
            range: reference.range,
        })?;
        let route = context.resolve_route(&target, &getter, reference.range, module)?;
        match &route.target {
            LinkedModuleRouteTarget::Binding {
                symbol,
                semantics: ModuleBindingSemantics::Declaration,
                access: ModuleBindingAccess::Get,
            } => Ok(symbol.clone()),
            LinkedModuleRouteTarget::Binding {
                semantics: ModuleBindingSemantics::StaticConstant,
                ..
            } => Err(LinkError::StaticTypeRouteNotDeclaration {
                module: target,
                name: name.to_string(),
                found: "static constant",
                range: reference.range,
            }),
            LinkedModuleRouteTarget::Binding {
                semantics: ModuleBindingSemantics::Runtime { .. },
                ..
            } => Err(LinkError::StaticTypeRouteNotDeclaration {
                module: target,
                name: name.to_string(),
                found: "runtime binding",
                range: reference.range,
            }),
            LinkedModuleRouteTarget::Function { .. } => Err(LinkError::StaticTypeRouteNotDeclaration {
                module: target,
                name: name.to_string(),
                found: "function",
                range: reference.range,
            }),
            LinkedModuleRouteTarget::Module(_) => Err(LinkError::StaticTypeRouteNotDeclaration {
                module: target,
                name: name.to_string(),
                found: "runtime binding",
                range: reference.range,
            }),
            _ => Err(LinkError::MissingRoute {
                module: target,
                importer: module.clone(),
                selector: getter.encode(),
                range: reference.range,
            }),
        }
    }
}

type ImportSourceKey = (ModuleId, Box<str>, Selector);
type ImportSourceInfo = (SourceRange, ReferenceKind, ModuleId);

struct LinkContext<'a> {
    linker: &'a ModuleLinker,
    resolved: &'a BTreeMap<(ModuleId, String), ModuleId>,
    allow_unresolved_imports: bool,
    tolerant: bool,
    import_routes: BTreeMap<ImportSourceKey, LinkedModuleRouteTarget>,
    import_sources: BTreeMap<ImportSourceKey, ImportSourceInfo>,
    linked_routes: BTreeMap<(ModuleId, Selector), LinkedModuleRoute>,
    resolving_routes: BTreeSet<(ModuleId, Selector)>,
    expanding_providers: BTreeSet<ModuleId>,
    expanded_providers: BTreeSet<ModuleId>,
    resolved_import_modules: BTreeSet<ModuleId>,
    resolving_import_modules: BTreeSet<ModuleId>,
    graphs: ModuleGraphs,
    pub diagnostics: Vec<LinkError>,
    pub blocked_modules: BTreeSet<ModuleId>,
}

type LinkBuild = (BTreeMap<ModuleId, LinkedModule>, ModuleGraphs, Vec<ModuleId>);

impl<'a> LinkContext<'a> {
    fn new(linker: &'a ModuleLinker, resolved: &'a BTreeMap<(ModuleId, String), ModuleId>, allow_unresolved_imports: bool, tolerant: bool) -> Self {
        Self {
            linker,
            resolved,
            allow_unresolved_imports,
            tolerant,
            import_routes: BTreeMap::new(),
            import_sources: BTreeMap::new(),
            linked_routes: BTreeMap::new(),
            resolving_routes: BTreeSet::new(),
            expanding_providers: BTreeSet::new(),
            expanded_providers: BTreeSet::new(),
            resolved_import_modules: BTreeSet::new(),
            resolving_import_modules: BTreeSet::new(),
            graphs: ModuleGraphs::default(),
            diagnostics: Vec::new(),
            blocked_modules: BTreeSet::new(),
        }
    }

    fn build_semantic_modules(&mut self) -> Result<BTreeMap<ModuleId, SemanticLinkedModule>, LinkError> {
        let mut modules = BTreeMap::new();
        for (module, interface) in &self.linker.interfaces {
            let mut imports = SymbolicImportTable::default();
            for (site, import) in interface.import_sites() {
                let provider = match self.target(module, import.path(), import.range()) {
                    Ok(provider) => provider,
                    Err(_) if self.allow_unresolved_imports || self.tolerant => continue,
                    Err(err) => return Err(err),
                };
                let mut ordinal = 0u32;
                match import {
                    ImportSurface::Module(decl) => {
                        let local = decl
                            .alias
                            .as_ref()
                            .map(|alias| alias.name.clone())
                            .or_else(|| default_module_binding(&decl.path).map(str::to_owned))
                            .unwrap_or_else(|| provider.path.to_string());
                        let local_box = local.into_boxed_str();
                        let local_selector = Selector::getter(&*local_box).unwrap_or_else(|_| {
                            Selector::new(
                                telos_common::selector::SelectorBase::Named(local_box.to_string()),
                                telos_common::selector::SelectorKind::Getter,
                                vec![].into_boxed_slice(),
                            )
                            .expect("valid selector")
                        });
                        let target = match self.import_routes.get(&(module.clone(), local_box.clone(), local_selector.clone())) {
                            Some(LinkedModuleRouteTarget::Module(m)) => SymbolicImportTarget::Module(m.clone()),
                            _ => SymbolicImportTarget::Module(provider.clone()),
                        };
                        let id = SourceImportBindingId {
                            site: site.clone(),
                            local: ImportBindingLocalId(ordinal),
                        };
                        imports
                            .by_local_name
                            .entry(local_box.clone())
                            .or_default()
                            .insert(local_selector.clone(), id.clone());
                        imports.bindings.insert(
                            id.clone(),
                            SymbolicImportBinding {
                                id,
                                local_name: local_box,
                                local_selector,
                                target,
                                provider: provider.clone(),
                                kind: ReferenceKind::WholeModuleImport,
                                range: decl.range,
                            },
                        );
                    }
                    ImportSurface::Selective(decl) => {
                        for item in &decl.items {
                            let local_base = item.alias.as_ref().map(|alias| alias.name.clone()).unwrap_or_else(|| item.name.clone());
                            let local_base_box = local_base.into_boxed_str();
                            let normalized = match item.selector.normalize() {
                                Ok(n) => n,
                                Err(_) => continue,
                            };
                            let selectors = match normalized {
                                NormalizedSelectorSpec::Exact(remote_selector) => {
                                    let local_selector = if let Some(alias) = &item.alias {
                                        rebase_selector(&remote_selector, &alias.name).unwrap_or(remote_selector)
                                    } else {
                                        remote_selector
                                    };
                                    vec![local_selector]
                                }
                                NormalizedSelectorSpec::Pattern(remote_pattern) => {
                                    let matched = self.expand_provider_pattern(&provider, &remote_pattern, item.range, module).unwrap_or_default();
                                    let mut local_sels = Vec::new();
                                    for remote_sel in matched {
                                        let local_sel = if let Some(alias) = &item.alias {
                                            rebase_selector(&remote_sel, &alias.name).unwrap_or(remote_sel)
                                        } else {
                                            remote_sel
                                        };
                                        local_sels.push(local_sel);
                                    }
                                    local_sels
                                }
                            };
                            for local_sel in selectors {
                                let target = match self.import_routes.get(&(module.clone(), local_base_box.clone(), local_sel.clone())) {
                                    Some(LinkedModuleRouteTarget::Binding { symbol, semantics, access }) => SymbolicImportTarget::Binding {
                                        symbol: symbol.clone(),
                                        semantics: *semantics,
                                        access: *access,
                                    },
                                    Some(LinkedModuleRouteTarget::Function {
                                        module: fn_mod,
                                        selector: fn_sel,
                                    }) => SymbolicImportTarget::Function {
                                        provider: fn_mod.clone(),
                                        selector: fn_sel.clone(),
                                    },
                                    Some(LinkedModuleRouteTarget::Module(m)) => SymbolicImportTarget::Module(m.clone()),
                                    None => continue,
                                };
                                let id = SourceImportBindingId {
                                    site: site.clone(),
                                    local: ImportBindingLocalId(ordinal),
                                };
                                ordinal += 1;
                                imports
                                    .by_local_name
                                    .entry(local_base_box.clone())
                                    .or_default()
                                    .insert(local_sel.clone(), id.clone());
                                imports.bindings.insert(
                                    id.clone(),
                                    SymbolicImportBinding {
                                        id,
                                        local_name: local_base_box.clone(),
                                        local_selector: local_sel,
                                        target,
                                        provider: provider.clone(),
                                        kind: ReferenceKind::SelectiveImport,
                                        range: item.range,
                                    },
                                );
                            }
                        }
                    }
                    ImportSurface::ReExport(decl) => {
                        for item in &decl.items {
                            let local_base = item.local_or_remote_name.clone();
                            let local_base_box = local_base.into_boxed_str();
                            let normalized = match item.selector.normalize() {
                                Ok(n) => n,
                                Err(_) => continue,
                            };
                            let selectors = match normalized {
                                NormalizedSelectorSpec::Exact(remote_selector) => {
                                    let local_selector = if let Some(alias) = &item.alias {
                                        rebase_selector(&remote_selector, &alias.name).unwrap_or(remote_selector)
                                    } else {
                                        remote_selector
                                    };
                                    vec![local_selector]
                                }
                                NormalizedSelectorSpec::Pattern(remote_pattern) => {
                                    let matched = self.expand_provider_pattern(&provider, &remote_pattern, item.range, module).unwrap_or_default();
                                    let mut local_sels = Vec::new();
                                    for remote_sel in matched {
                                        let local_sel = if let Some(alias) = &item.alias {
                                            rebase_selector(&remote_sel, &alias.name).unwrap_or(remote_sel)
                                        } else {
                                            remote_sel
                                        };
                                        local_sels.push(local_sel);
                                    }
                                    local_sels
                                }
                            };
                            for local_sel in selectors {
                                let target = match self.import_routes.get(&(module.clone(), local_base_box.clone(), local_sel.clone())) {
                                    Some(LinkedModuleRouteTarget::Binding { symbol, semantics, access }) => SymbolicImportTarget::Binding {
                                        symbol: symbol.clone(),
                                        semantics: *semantics,
                                        access: *access,
                                    },
                                    Some(LinkedModuleRouteTarget::Function {
                                        module: fn_mod,
                                        selector: fn_sel,
                                    }) => SymbolicImportTarget::Function {
                                        provider: fn_mod.clone(),
                                        selector: fn_sel.clone(),
                                    },
                                    Some(LinkedModuleRouteTarget::Module(m)) => SymbolicImportTarget::Module(m.clone()),
                                    None => continue,
                                };
                                let id = SourceImportBindingId {
                                    site: site.clone(),
                                    local: ImportBindingLocalId(ordinal),
                                };
                                ordinal += 1;
                                imports
                                    .by_local_name
                                    .entry(local_base_box.clone())
                                    .or_default()
                                    .insert(local_sel.clone(), id.clone());
                                imports.bindings.insert(
                                    id.clone(),
                                    SymbolicImportBinding {
                                        id,
                                        local_name: local_base_box.clone(),
                                        local_selector: local_sel,
                                        target,
                                        provider: provider.clone(),
                                        kind: ReferenceKind::ReExport,
                                        range: item.range,
                                    },
                                );
                            }
                        }
                    }
                }
            }
            let local_globals = interface
                .declarations
                .keys()
                .enumerate()
                .map(|(index, name)| (name.clone().into_boxed_str(), GlobalBindingId(index as u32)))
                .collect();
            let linked_interface = match self.linked_interface(module) {
                Ok(linked_interface) => linked_interface,
                Err(_) if self.tolerant => continue,
                Err(err) => return Err(err),
            };
            modules.insert(
                module.clone(),
                SemanticLinkedModule {
                    interface: linked_interface,
                    local_globals,
                    imports,
                },
            );
        }
        Ok(modules)
    }

    fn build(&mut self) -> Result<LinkBuild, LinkError> {
        self.collect_imports_and_graphs()?;
        let module_ids = self.linker.interfaces.keys().cloned().collect::<Vec<_>>();
        for module in &module_ids {
            match self.ensure_provider_expanded(module) {
                Ok(_) => {}
                Err(err) => {
                    if self.tolerant {
                        self.diagnostics.push(err);
                        self.blocked_modules.insert(module.clone());
                    } else {
                        return Err(err);
                    }
                }
            }
        }

        // Transitive blocked cascade: if any dependency of `module` is blocked,
        // `module` is also blocked.
        if self.tolerant && !self.blocked_modules.is_empty() {
            let mut changed = true;
            while changed {
                changed = false;
                for module in &module_ids {
                    if self.blocked_modules.contains(module) {
                        continue;
                    }
                    let has_blocked_dep = self
                        .graphs
                        .references
                        .edges_from(module)
                        .iter()
                        .any(|edge| self.blocked_modules.contains(&edge.to));
                    if has_blocked_dep {
                        self.blocked_modules.insert(module.clone());
                        changed = true;
                    }
                }
            }
        }

        // Runtime cycle detection: in tolerant mode, if a cycle occurs among valid modules,
        // capture diagnostic, block cycling modules, and compute a real topological order
        // for surviving unblocked modules.
        let initialization_order = match self.graphs.runtime.initialization_order() {
            Ok(order) => order,
            Err(err) => {
                if self.tolerant {
                    let crate::error::ModuleGraphError::RuntimeCycle { ref cycle, ref components, .. } = err;
                    for component in components {
                        self.blocked_modules.extend(component.iter().cloned());
                    }
                    if components.is_empty() {
                        self.blocked_modules.extend(cycle.iter().cloned());
                    }
                    self.diagnostics.push(LinkError::RuntimeCycle(err));

                    // Cascade blocked: if module depends on a blocked module at runtime
                    let mut changed = true;
                    while changed {
                        changed = false;
                        for module in &module_ids {
                            if self.blocked_modules.contains(module) {
                                continue;
                            }
                            let has_blocked_dep = self
                                .graphs
                                .runtime
                                .edges_from(module)
                                .iter()
                                .any(|edge| self.blocked_modules.contains(&edge.dependency));
                            if has_blocked_dep {
                                self.blocked_modules.insert(module.clone());
                                changed = true;
                            }
                        }
                    }

                    // Filter unblocked modules for real topological order on surviving subgraph
                    let unblocked_nodes: BTreeSet<ModuleId> = self.graphs.runtime.nodes().into_iter().filter(|m| !self.blocked_modules.contains(m)).collect();
                    let surviving_runtime = self.graphs.runtime.filtered_subgraph(&unblocked_nodes);
                    let order = surviving_runtime
                        .initialization_order()
                        .unwrap_or_else(|_| unblocked_nodes.into_iter().collect());
                    self.graphs.runtime = surviving_runtime;
                    order
                } else {
                    return Err(LinkError::RuntimeCycle(err));
                }
            }
        };

        let mut modules = BTreeMap::new();
        for module in module_ids {
            if self.tolerant && self.blocked_modules.contains(&module) {
                continue;
            }
            let interface = match self.linked_interface(&module) {
                Ok(iface) => iface,
                Err(err) => {
                    if self.tolerant {
                        self.diagnostics.push(err);
                        self.blocked_modules.insert(module);
                        continue;
                    } else {
                        return Err(err);
                    }
                }
            };
            let mut bindings = ModuleBindingLayout::default();
            let mut linked_reads = Vec::new();
            let mut read_slots: BTreeMap<LinkedReadSpec, ImportBindingId> = BTreeMap::new();

            if let Some(unlinked) = self.linker.interfaces.get(&module) {
                for name in unlinked.declarations.keys() {
                    let next = bindings.local_globals.len() as u32;
                    bindings.local_globals.insert(name.clone().into_boxed_str(), GlobalBindingId(next));
                }
                for ((owner, local, _sel), target) in &self.import_routes {
                    if owner != &module {
                        continue;
                    }
                    let (read_spec, is_set) = match target {
                        LinkedModuleRouteTarget::Binding { symbol, access, .. } => {
                            (Some(LinkedReadSpec::Binding(symbol.clone())), *access == ModuleBindingAccess::Set)
                        }
                        LinkedModuleRouteTarget::Module(target_mod) => (Some(LinkedReadSpec::Module(target_mod.clone())), false),
                        LinkedModuleRouteTarget::Function { .. } => (None, false),
                    };
                    if let Some(read) = read_spec {
                        let slot = *read_slots.entry(read.clone()).or_insert_with(|| {
                            let idx = ImportBindingId(linked_reads.len() as u32);
                            linked_reads.push(read);
                            idx
                        });
                        if is_set {
                            bindings.import_writes.insert(local.clone(), slot);
                        } else {
                            bindings.imports.insert(local.clone(), slot);
                        }
                    }
                }
            }
            let mut runtime_dependencies = self
                .graphs
                .runtime
                .edges_from(&module)
                .iter()
                .map(|edge| edge.dependency.clone())
                .collect::<Vec<_>>();
            runtime_dependencies.sort();
            runtime_dependencies.dedup();
            modules.insert(
                module,
                LinkedModule {
                    interface,
                    bindings,
                    linked_reads,
                    runtime_dependencies,
                },
            );
        }
        Ok((modules, std::mem::take(&mut self.graphs), initialization_order))
    }

    fn collect_imports_and_graphs(&mut self) -> Result<(), LinkError> {
        for (module, interface) in &self.linker.interfaces {
            self.graphs.references.add_node(module.clone());
            self.graphs.runtime.add_node(module.clone());
            let mut reference_edges = Vec::new();
            for import in &interface.imports {
                match import {
                    ImportSurface::Module(decl) => {
                        let Some(target) = self.target_if_present(module, &decl.path, decl.range)? else {
                            continue;
                        };
                        reference_edges.push(ReferenceEdge {
                            from: module.clone(),
                            to: target.clone(),
                            kind: ReferenceKind::WholeModuleImport,
                            range: decl.range,
                        });
                        self.graphs.semantics.add(SemanticEdge {
                            from: SemanticNodeId::Module(module.clone()),
                            to: SemanticNodeId::Module(target.clone()),
                            kind: SemanticEdgeKind::ModuleInterface,
                            range: decl.range,
                        });
                        self.graphs.runtime.add(RuntimeDependencyEdge {
                            importer: module.clone(),
                            dependency: target.clone(),
                            range: decl.range,
                            reason: RuntimeDependencyReason::WholeModuleImport,
                            provenance: None,
                        });
                        let local = decl
                            .alias
                            .as_ref()
                            .map(|alias| alias.name.clone())
                            .or_else(|| default_module_binding(&decl.path).map(str::to_owned))
                            .unwrap_or_else(|| target.path.to_string());
                        let local_box: Box<str> = local.clone().into_boxed_str();
                        let local_selector = Selector::getter(&local).map_err(|_| LinkError::BindingCollision {
                            module: module.clone(),
                            name: local.clone(),
                            range: decl.range,
                        })?;
                        self.check_import_collision(module, &local_box, &local_selector, decl.range)?;
                        self.import_routes.insert(
                            (module.clone(), local_box.clone(), local_selector.clone()),
                            LinkedModuleRouteTarget::Module(target.clone()),
                        );
                        self.import_sources.insert(
                            (module.clone(), local_box, local_selector),
                            (decl.range, ReferenceKind::WholeModuleImport, target),
                        );
                    }
                    ImportSurface::Selective(decl) => {
                        let Some(target) = self.target_if_present(module, &decl.path, decl.range)? else {
                            continue;
                        };
                        for item in &decl.items {
                            reference_edges.push(ReferenceEdge {
                                from: module.clone(),
                                to: target.clone(),
                                kind: ReferenceKind::SelectiveImport,
                                range: item.range,
                            });
                            self.graphs.semantics.add(SemanticEdge {
                                from: SemanticNodeId::Module(module.clone()),
                                to: SemanticNodeId::Module(target.clone()),
                                kind: SemanticEdgeKind::ModuleInterface,
                                range: item.range,
                            });
                        }
                    }
                    ImportSurface::ReExport(decl) => {
                        let Some(target) = self.target_if_present(module, &decl.path, decl.range)? else {
                            continue;
                        };
                        for item in &decl.items {
                            reference_edges.push(ReferenceEdge {
                                from: module.clone(),
                                to: target.clone(),
                                kind: ReferenceKind::ReExport,
                                range: item.range,
                            });
                            self.graphs.semantics.add(SemanticEdge {
                                from: SemanticNodeId::Module(module.clone()),
                                to: SemanticNodeId::Module(target.clone()),
                                kind: SemanticEdgeKind::ModuleInterface,
                                range: item.range,
                            });
                        }
                    }
                }
            }
            self.graphs.references.replace(module.clone(), reference_edges);
        }

        // Pass B: Resolve routes and add runtime edges. Each module's imports
        // resolve on demand (see `resolve_module_imports`) so a route that
        // re-exports an imported local never observes an unregistered import.
        let module_ids: Vec<ModuleId> = self.linker.interfaces.keys().cloned().collect();
        for module in &module_ids {
            self.resolve_module_imports(module)?;
        }
        Ok(())
    }

    /// Resolves and registers every selective/re-export import of `module`.
    ///
    /// Idempotent and re-entrancy guarded: resolving one module's imports can
    /// require another module's imported-local route, which in turn needs that
    /// module's imports registered first.
    fn resolve_module_imports(&mut self, module: &ModuleId) -> Result<(), LinkError> {
        if self.resolved_import_modules.contains(module) || !self.resolving_import_modules.insert(module.clone()) {
            return Ok(());
        }
        let linker = self.linker;
        let Some(interface) = linker.interfaces.get(module) else {
            self.resolving_import_modules.remove(module);
            return Ok(());
        };
        {
            for import in &interface.imports {
                match import {
                    ImportSurface::Selective(decl) => {
                        let Some(target) = self.target_if_present(module, &decl.path, decl.range)? else {
                            continue;
                        };
                        for item in &decl.items {
                            let local_base = item.alias.as_ref().map(|alias| alias.name.clone()).unwrap_or_else(|| item.name.clone());
                            let local_base_box: Box<str> = local_base.into_boxed_str();

                            let normalized = match item.selector.normalize() {
                                Ok(n) => n,
                                Err(_) => {
                                    let err = LinkError::MissingRoute {
                                        module: target.clone(),
                                        importer: module.clone(),
                                        selector: item.name.clone(),
                                        range: item.range,
                                    };
                                    if self.tolerant {
                                        self.diagnostics.push(err);
                                        self.blocked_modules.insert(module.clone());
                                        continue;
                                    } else {
                                        return Err(err);
                                    }
                                }
                            };

                            let selectors_to_resolve = match normalized {
                                NormalizedSelectorSpec::Exact(remote_selector) => {
                                    let local_selector = if let Some(alias) = &item.alias {
                                        match rebase_selector(&remote_selector, &alias.name) {
                                            Ok(rebased) => rebased,
                                            Err(_) => {
                                                let err = LinkError::MissingRoute {
                                                    module: target.clone(),
                                                    importer: module.clone(),
                                                    selector: remote_selector.encode(),
                                                    range: item.range,
                                                };
                                                if self.tolerant {
                                                    self.diagnostics.push(err);
                                                    self.blocked_modules.insert(module.clone());
                                                    continue;
                                                } else {
                                                    return Err(err);
                                                }
                                            }
                                        }
                                    } else {
                                        remote_selector.clone()
                                    };
                                    vec![(remote_selector, local_selector)]
                                }
                                NormalizedSelectorSpec::Pattern(remote_pattern) => {
                                    let matched = match self.expand_provider_pattern(&target, &remote_pattern, item.range, module) {
                                        Ok(m) => m,
                                        Err(err) => {
                                            if self.tolerant {
                                                self.diagnostics.push(err);
                                                self.blocked_modules.insert(module.clone());
                                                continue;
                                            } else {
                                                return Err(err);
                                            }
                                        }
                                    };
                                    let mut pairs = Vec::new();
                                    for remote_sel in matched {
                                        let local_sel = if let Some(alias) = &item.alias {
                                            match rebase_selector(&remote_sel, &alias.name) {
                                                Ok(rebased) => rebased,
                                                Err(_) => continue,
                                            }
                                        } else {
                                            remote_sel.clone()
                                        };
                                        pairs.push((remote_sel, local_sel));
                                    }
                                    pairs
                                }
                            };

                            for (remote_selector, local_selector) in selectors_to_resolve {
                                if let Err(err) = self.check_import_collision(module, &local_base_box, &local_selector, item.range) {
                                    if self.tolerant {
                                        self.diagnostics.push(err);
                                        self.blocked_modules.insert(module.clone());
                                        continue;
                                    } else {
                                        return Err(err);
                                    }
                                }

                                let linked_route = match self.resolve_route(&target, &remote_selector, item.range, module) {
                                    Ok(r) => r,
                                    Err(err) => {
                                        if self.tolerant {
                                            self.diagnostics.push(err);
                                            self.blocked_modules.insert(module.clone());
                                            continue;
                                        } else {
                                            return Err(err);
                                        }
                                    }
                                };

                                let owner = match &linked_route.target {
                                    LinkedModuleRouteTarget::Binding { symbol, .. } => symbol.module.clone(),
                                    LinkedModuleRouteTarget::Module(m) => m.clone(),
                                    LinkedModuleRouteTarget::Function { module: fn_mod, .. } => fn_mod.clone(),
                                };

                                self.graphs.runtime.add(RuntimeDependencyEdge {
                                    importer: module.clone(),
                                    dependency: owner,
                                    range: item.range,
                                    reason: RuntimeDependencyReason::SelectiveValueImport,
                                    provenance: None,
                                });

                                self.import_routes
                                    .insert((module.clone(), local_base_box.clone(), local_selector.clone()), linked_route.target);
                                self.import_sources.insert(
                                    (module.clone(), local_base_box.clone(), local_selector),
                                    (item.range, ReferenceKind::SelectiveImport, target.clone()),
                                );
                            }
                        }
                    }
                    ImportSurface::ReExport(decl) => {
                        let Some(target) = self.target_if_present(module, &decl.path, decl.range)? else {
                            continue;
                        };
                        for item in &decl.items {
                            let local_base = item.local_or_remote_name.clone();
                            let local_base_box: Box<str> = local_base.into_boxed_str();

                            let normalized = match item.selector.normalize() {
                                Ok(n) => n,
                                Err(_) => {
                                    let err = LinkError::MissingRoute {
                                        module: target.clone(),
                                        importer: module.clone(),
                                        selector: item.local_or_remote_name.clone(),
                                        range: item.range,
                                    };
                                    if self.tolerant {
                                        self.diagnostics.push(err);
                                        self.blocked_modules.insert(module.clone());
                                        continue;
                                    } else {
                                        return Err(err);
                                    }
                                }
                            };

                            let selectors_to_resolve = match normalized {
                                NormalizedSelectorSpec::Exact(remote_selector) => {
                                    let local_selector = if let Some(alias) = &item.alias {
                                        match rebase_selector(&remote_selector, &alias.name) {
                                            Ok(rebased) => rebased,
                                            Err(_) => {
                                                let err = LinkError::MissingRoute {
                                                    module: target.clone(),
                                                    importer: module.clone(),
                                                    selector: remote_selector.encode(),
                                                    range: item.range,
                                                };
                                                if self.tolerant {
                                                    self.diagnostics.push(err);
                                                    self.blocked_modules.insert(module.clone());
                                                    continue;
                                                } else {
                                                    return Err(err);
                                                }
                                            }
                                        }
                                    } else {
                                        remote_selector.clone()
                                    };
                                    vec![(remote_selector, local_selector)]
                                }
                                NormalizedSelectorSpec::Pattern(remote_pattern) => {
                                    let matched = match self.expand_provider_pattern(&target, &remote_pattern, item.range, module) {
                                        Ok(m) => m,
                                        Err(err) => {
                                            if self.tolerant {
                                                self.diagnostics.push(err);
                                                self.blocked_modules.insert(module.clone());
                                                continue;
                                            } else {
                                                return Err(err);
                                            }
                                        }
                                    };
                                    let mut pairs = Vec::new();
                                    for remote_sel in matched {
                                        let local_sel = if let Some(alias) = &item.alias {
                                            match rebase_selector(&remote_sel, &alias.name) {
                                                Ok(rebased) => rebased,
                                                Err(_) => continue,
                                            }
                                        } else {
                                            remote_sel.clone()
                                        };
                                        pairs.push((remote_sel, local_sel));
                                    }
                                    pairs
                                }
                            };

                            for (remote_selector, local_selector) in selectors_to_resolve {
                                if let Err(err) = self.check_import_collision(module, &local_base_box, &local_selector, item.range) {
                                    if self.tolerant {
                                        self.diagnostics.push(err);
                                        self.blocked_modules.insert(module.clone());
                                        continue;
                                    } else {
                                        return Err(err);
                                    }
                                }

                                let linked_route = match self.resolve_route(&target, &remote_selector, item.range, module) {
                                    Ok(r) => r,
                                    Err(err) => {
                                        if self.tolerant {
                                            self.diagnostics.push(err);
                                            self.blocked_modules.insert(module.clone());
                                            continue;
                                        } else {
                                            return Err(err);
                                        }
                                    }
                                };

                                let owner = match &linked_route.target {
                                    LinkedModuleRouteTarget::Binding { symbol, .. } => symbol.module.clone(),
                                    LinkedModuleRouteTarget::Module(m) => m.clone(),
                                    LinkedModuleRouteTarget::Function { module: fn_mod, .. } => fn_mod.clone(),
                                };

                                self.graphs.runtime.add(RuntimeDependencyEdge {
                                    importer: module.clone(),
                                    dependency: owner,
                                    range: item.range,
                                    reason: RuntimeDependencyReason::ReExport,
                                    provenance: None,
                                });

                                self.import_routes
                                    .insert((module.clone(), local_base_box.clone(), local_selector.clone()), linked_route.target);
                                self.import_sources.insert(
                                    (module.clone(), local_base_box.clone(), local_selector),
                                    (item.range, ReferenceKind::ReExport, target.clone()),
                                );
                            }
                        }
                    }
                    ImportSurface::Module(_) => {}
                }
            }
        }
        self.resolving_import_modules.remove(module);
        self.resolved_import_modules.insert(module.clone());
        Ok(())
    }

    fn check_import_collision(&self, module: &ModuleId, local: &str, selector: &Selector, range: SourceRange) -> Result<(), LinkError> {
        let key = (module.clone(), local.to_string().into_boxed_str(), selector.clone());
        if self.import_routes.contains_key(&key) {
            return Err(LinkError::BindingCollision {
                module: module.clone(),
                name: local.to_string(),
                range,
            });
        }
        Ok(())
    }

    fn target(&self, module: &ModuleId, path: &ImportPath, range: SourceRange) -> Result<ModuleId, LinkError> {
        self.resolved
            .get(&(module.clone(), path.to_string()))
            .cloned()
            .filter(|target| self.linker.interfaces.contains_key(target) || self.linker.is_external(target))
            .ok_or_else(|| LinkError::UnresolvedImport {
                module: module.clone(),
                path: path.to_string(),
                range,
            })
    }

    fn target_if_present(&self, module: &ModuleId, path: &ImportPath, range: SourceRange) -> Result<Option<ModuleId>, LinkError> {
        match self.target(module, path, range) {
            Ok(target) => Ok(Some(target)),
            Err(LinkError::UnresolvedImport { .. }) if self.allow_unresolved_imports => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn ensure_provider_expanded(&mut self, provider: &ModuleId) -> Result<(), LinkError> {
        if self.expanded_providers.contains(provider) || self.linker.is_external(provider) {
            return Ok(());
        }
        if !self.expanding_providers.insert(provider.clone()) {
            return Err(LinkError::CyclicRoute {
                module: provider.clone(),
                selector: "*".to_string(),
            });
        }

        let unlinked = self
            .linker
            .interfaces
            .get(provider)
            .ok_or_else(|| LinkError::MissingModule { module: provider.clone() })?;

        // 1. Resolve all exact routes
        let exact_selectors: Vec<(Selector, SourceRange)> = unlinked.routes.iter().map(|(sel, r)| (sel.clone(), r.range)).collect();
        for (sel, range) in exact_selectors {
            self.resolve_route(provider, &sel, range, provider)?;
        }

        // 2. Expand all route_patterns
        let patterns = unlinked.route_patterns.clone();
        for pattern_export in patterns {
            let target_mod = self.target(provider, &pattern_export.path, pattern_export.range)?;
            self.ensure_provider_expanded(&target_mod)?;

            let matched_selectors = self.expand_provider_pattern_internal(&target_mod, &pattern_export.remote, pattern_export.range, provider)?;
            for remote_sel in matched_selectors {
                let public_sel = if let Some(ref public_base) = pattern_export.public_base {
                    rebase_selector(&remote_sel, public_base).map_err(|_| LinkError::DuplicateRoute {
                        module: provider.clone(),
                        selector: remote_sel.encode(),
                        range: pattern_export.range,
                    })?
                } else {
                    remote_sel.clone()
                };

                let resolved = self.resolve_route(&target_mod, &remote_sel, pattern_export.range, provider)?;
                let route = LinkedModuleRoute {
                    public_selector: public_sel.clone(),
                    target: resolved.target,
                    range: pattern_export.range,
                };
                let key = (provider.clone(), public_sel.clone());
                if self.linked_routes.contains_key(&key) {
                    return Err(LinkError::DuplicateRoute {
                        module: provider.clone(),
                        selector: public_sel.encode(),
                        range: pattern_export.range,
                    });
                }
                self.linked_routes.insert(key, route);
            }
        }

        self.expanding_providers.remove(provider);
        self.expanded_providers.insert(provider.clone());
        Ok(())
    }

    fn expand_provider_pattern_internal(
        &self,
        provider: &ModuleId,
        pattern: &SelectorPattern,
        range: SourceRange,
        importer: &ModuleId,
    ) -> Result<Vec<Selector>, LinkError> {
        let mut matches = Vec::new();
        if let Some(remote) = self.linker.external.as_ref().and_then(|image| image.linked_module(provider)) {
            for (sel, _) in &remote.interface.routes {
                if pattern.matches(sel) {
                    matches.push(sel.clone());
                }
            }
        } else {
            for (m, sel) in self.linked_routes.keys() {
                if m == provider && pattern.matches(sel) {
                    matches.push(sel.clone());
                }
            }
        }
        matches.sort();
        matches.dedup();
        if matches.is_empty() {
            return Err(LinkError::ImportedSelectorEmpty {
                module: provider.clone(),
                importer: importer.clone(),
                pattern: pattern.encode(),
                range,
            });
        }
        Ok(matches)
    }

    fn expand_provider_pattern(
        &mut self,
        provider: &ModuleId,
        pattern: &SelectorPattern,
        range: SourceRange,
        importer: &ModuleId,
    ) -> Result<Vec<Selector>, LinkError> {
        self.ensure_provider_expanded(provider)?;
        self.expand_provider_pattern_internal(provider, pattern, range, importer)
    }

    fn resolve_route(&mut self, module: &ModuleId, selector: &Selector, range: SourceRange, importer: &ModuleId) -> Result<LinkedModuleRoute, LinkError> {
        if let Some(remote) = self.linker.external.as_ref().and_then(|image| image.linked_module(module)) {
            return remote.interface.route(selector).cloned().ok_or_else(|| LinkError::MissingRoute {
                module: module.clone(),
                importer: importer.clone(),
                selector: selector.encode(),
                range,
            });
        }
        let key = (module.clone(), selector.clone());
        if let Some(route) = self.linked_routes.get(&key) {
            return Ok(route.clone());
        }
        if !self.resolving_routes.insert(key.clone()) {
            return Err(LinkError::CyclicRoute {
                module: module.clone(),
                selector: selector.encode(),
            });
        }
        let interface = self
            .linker
            .interfaces
            .get(module)
            .ok_or_else(|| LinkError::MissingModule { module: module.clone() })?;

        let unlinked_route = if let Some(r) = interface.routes.get(selector) {
            r.clone()
        } else {
            if !interface.route_patterns.is_empty() && !self.expanded_providers.contains(module) {
                self.resolving_routes.remove(&key);
                self.ensure_provider_expanded(module)?;
                if let Some(r) = self.linked_routes.get(&key) {
                    return Ok(r.clone());
                }
            }
            self.resolving_routes.remove(&key);
            return Err(LinkError::MissingRoute {
                module: module.clone(),
                importer: importer.clone(),
                selector: selector.encode(),
                range,
            });
        };

        let (target, export_range) = match &unlinked_route.target {
            UnlinkedModuleRouteTarget::LocalBinding { name, semantics, access } => {
                if let Some(declaration) = interface.declarations.get(name.as_ref()) {
                    (
                        LinkedModuleRouteTarget::Binding {
                            symbol: SymbolId {
                                module: module.clone(),
                                name: name.clone(),
                            },
                            semantics: *semantics,
                            access: *access,
                        },
                        declaration.range,
                    )
                } else {
                    self.resolving_routes.remove(&key);
                    return Err(LinkError::MissingBinding {
                        module: module.clone(),
                        name: name.to_string(),
                        range: unlinked_route.range,
                    });
                }
            }
            UnlinkedModuleRouteTarget::LocalFunction { selector: fn_sel } => (
                LinkedModuleRouteTarget::Function {
                    module: module.clone(),
                    selector: fn_sel.clone(),
                },
                unlinked_route.range,
            ),
            UnlinkedModuleRouteTarget::ImportedLocal { local, local_selector } => {
                let import_key = (module.clone(), local.clone(), local_selector.clone());
                if !self.import_routes.contains_key(&import_key) {
                    self.resolve_module_imports(module)?;
                }
                if let Some(found) = self.import_routes.get(&import_key) {
                    (found.clone(), unlinked_route.range)
                } else {
                    self.resolving_routes.remove(&key);
                    return Err(LinkError::MissingBinding {
                        module: module.clone(),
                        name: local.to_string(),
                        range: unlinked_route.range,
                    });
                }
            }
            UnlinkedModuleRouteTarget::ReExport { path, remote } => {
                let target_mod = self.target(module, path, unlinked_route.range)?;
                let linked = self.resolve_route(&target_mod, remote, unlinked_route.range, module)?;
                (linked.target, unlinked_route.range)
            }
            UnlinkedModuleRouteTarget::CanonicalBinding {
                module: target_module,
                name,
                semantics,
                access,
            } => {
                let target_interface = self
                    .linker
                    .interfaces
                    .get(target_module)
                    .ok_or_else(|| LinkError::MissingModule { module: target_module.clone() })?;
                if !target_interface.declarations.contains_key(name.as_ref()) {
                    self.resolving_routes.remove(&key);
                    return Err(LinkError::MissingBinding {
                        module: target_module.clone(),
                        name: name.to_string(),
                        range: unlinked_route.range,
                    });
                }
                (
                    LinkedModuleRouteTarget::Binding {
                        symbol: SymbolId {
                            module: target_module.clone(),
                            name: name.clone(),
                        },
                        semantics: *semantics,
                        access: *access,
                    },
                    unlinked_route.range,
                )
            }
            UnlinkedModuleRouteTarget::Module { path } => {
                let target_mod = self.target(module, path, unlinked_route.range)?;
                (LinkedModuleRouteTarget::Module(target_mod), unlinked_route.range)
            }
        };

        self.resolving_routes.remove(&key);
        let linked = LinkedModuleRoute {
            public_selector: selector.clone(),
            target,
            range: export_range,
        };
        self.linked_routes.insert(key, linked.clone());
        Ok(linked)
    }

    fn linked_interface(&mut self, module: &ModuleId) -> Result<LinkedModuleInterface, LinkError> {
        let unlinked = self
            .linker
            .interfaces
            .get(module)
            .ok_or_else(|| LinkError::MissingModule { module: module.clone() })?;
        self.ensure_provider_expanded(module)?;
        let mut routes = BTreeMap::new();
        for ((m, sel), route) in &self.linked_routes {
            if m == module {
                routes.insert(sel.clone(), route.clone());
            }
        }
        Ok(LinkedModuleInterface {
            module: module.clone(),
            kind: unlinked.kind,
            routes: routes.into(),
            metadata: unlinked.metadata.clone(),
        })
    }
}

/// Classifies a source reference into the strongest dependency phase needed by
/// its current v1 runtime representation.
pub fn dependency_phase(kind: ReferenceKind) -> DependencyPhase {
    match kind {
        ReferenceKind::InterfaceOnly => DependencyPhase::InterfaceOnly,
        ReferenceKind::WholeModuleImport | ReferenceKind::SelectiveImport | ReferenceKind::ReExport => DependencyPhase::Runtime,
    }
}

/// Helper for constructing a project-relative path resolution table.
pub fn resolution_key(module: &ModuleId, path: &ImportPath) -> (ModuleId, String) {
    (module.clone(), path.to_string())
}

/// Returns a human-readable module path for diagnostics that do not have a
/// source provider available.
pub fn module_path(module: &ModuleId) -> String {
    ModulePath::from_components(module.path.components().to_vec()).to_string()
}

fn default_module_binding(path: &ImportPath) -> Option<&str> {
    path.segments.last().map(|segment| segment.name.as_str()).or(match &path.root {
        telos_ast::ast::ImportRoot::Absolute(segment) => Some(segment.name.as_str()),
        telos_ast::ast::ImportRoot::Relative { .. } => None,
    })
}
