//! Parsed AST source index for native universe classes and members.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use telos_ast::ast::{ClassDef, ClassMember, DependencyDecl, ImplementationKind, ImportDecl, MemberBody, MethodDef, Program, RestMode, Statement, Visibility};
use telos_common::range::SourceRange;
use telos_modules::builtin::UniverseSourceProvider;
use telos_modules::identity::{ModuleId, ModulePath};
use telos_modules::source::{ModuleKind, ParsedModuleUnit};
use telos_modules::{FilesystemSourceProvider, ModuleResolver, ProjectUniverse};
use telos_native_meta::{NativeDispatch, NativeVisibility, UNIVERSE_CLASS_RELATIONS, UniverseKey};

/// Deterministic VM-free record for one canonical universe source module.
#[derive(Clone, Debug)]
pub struct UniverseModuleRow {
    pub module: ModuleId,
    pub kind: ModuleKind,
    pub source: Option<telos_modules::identity::SourceLocation>,
    pub parse_succeeded: bool,
    pub documented: bool,
}

/// Deterministic VM-free record for one class presentation in the universe
/// source corpus. `universe_key` is present for runtime classes and absent for
/// source-only helper classes.
#[derive(Clone, Debug)]
pub struct UniverseClassRow {
    pub module: ModuleId,
    pub name: String,
    pub range: SourceRange,
    pub universe_key: Option<UniverseKey>,
    pub native: bool,
    pub superclass: Option<String>,
    pub documented: bool,
}

/// Deterministic VM-free record for one authored class member.
#[derive(Clone, Debug)]
pub struct UniverseMemberRow {
    pub module: ModuleId,
    pub owner: Option<UniverseKey>,
    pub class_name: String,
    pub side: NativeDispatch,
    pub selector: String,
    pub native: bool,
    pub visibility: NativeVisibility,
    pub declaration_only: bool,
    pub typed: bool,
    pub documented: bool,
    pub range: SourceRange,
}

/// Complete source-corpus census used by migration reports and bootstrap
/// preflight. It deliberately contains no VM handles or executable state.
#[derive(Clone, Debug, Default)]
pub struct UniverseSourceCensus {
    pub modules: Vec<UniverseModuleRow>,
    pub classes: Vec<UniverseClassRow>,
    pub members: Vec<UniverseMemberRow>,
    /// Native module functions owned by exact canonical Universe modules.
    pub module_functions: Vec<NativeModuleFunctionRow>,
}

/// Deterministic census row for one native top-level module function.
#[derive(Clone, Debug)]
pub struct NativeModuleFunctionRow {
    pub module: ModuleId,
    pub selector: String,
    pub typed: bool,
    pub documented: bool,
}

/// Owned source key for a module-function native declaration.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NativeModuleFunctionSourceKey {
    pub module: ModuleId,
    pub selector: String,
}

/// Parsed source anchor for one native module function.
#[derive(Clone, Debug)]
pub struct NativeModuleFunctionAnchor {
    pub key: NativeModuleFunctionSourceKey,
    pub range: SourceRange,
    pub typed: bool,
}

/// An AST anchor for a `native` class declaration.
#[derive(Clone, Debug)]
pub struct NativeClassAnchor {
    pub name: String,
    pub universe_key: UniverseKey,
    pub superclass: Option<String>,
    pub range: SourceRange,
}

/// An AST anchor for a `native` method, getter, setter, or field.
#[derive(Clone, Debug)]
pub struct NativeMemberAnchor {
    pub key: NativeMemberKey,
    pub module: ModuleId,
    pub class_name: String,
    pub side: NativeDispatch,
    pub selector: String,
    pub visibility: NativeVisibility,
    pub range: SourceRange,
    pub is_declaration: bool,
    pub typed: bool,
}

/// Result of resolving one authored source declaration against the canonical
/// Universe source identity table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SourceUniverseIdentity {
    NotUniverseName,
    WrongModule(UniverseKey),
    Canonical(UniverseKey),
}

impl SourceUniverseIdentity {
    fn canonical_key(self) -> Option<UniverseKey> {
        match self {
            Self::Canonical(key) => Some(key),
            Self::NotUniverseName | Self::WrongModule(_) => None,
        }
    }

    fn is_known_name(self) -> bool {
        !matches!(self, Self::NotUniverseName)
    }
}

/// Maps authored source identity to a canonical Universe key at the source
/// indexing boundary. Downstream indexers consume this result rather than
/// independently matching declaration names and module paths.
fn source_universe_identity(module: &ModuleId, name: &str) -> SourceUniverseIdentity {
    let Some(key) = UniverseKey::from_name(name) else {
        return SourceUniverseIdentity::NotUniverseName;
    };
    let expected_path = ModulePath::from_components(
        key.source_path()
            .iter()
            .map(|part| telos_modules::ModuleComponent::from_identifier(part).expect("valid Universe module component"))
            .collect::<Vec<_>>(),
    );
    if module.path == expected_path {
        SourceUniverseIdentity::Canonical(key)
    } else {
        SourceUniverseIdentity::WrongModule(key)
    }
}

/// Owned source-side key for a native member.
///
/// Rust descriptors use `&'static str` so they can live in the distributed
/// registry. Source indexes are built from parsed documents and must not leak
/// every selector into the process lifetime merely to reuse that descriptor
/// representation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NativeMemberKey {
    pub owner: UniverseKey,
    pub side: NativeDispatch,
    pub selector: String,
}

/// Index of all `native` classes and members in the canonical universe source tree.
#[derive(Clone, Debug, Default)]
pub struct NativeSourceIndex {
    /// All provider-parsed canonical universe units. Bootstrap compiles these
    /// same units after verification instead of reparsing source text.
    pub units: Vec<Arc<ParsedModuleUnit>>,
    /// Full VM-free migration census for the bundled source corpus.
    pub census: UniverseSourceCensus,
    /// One canonical source presentation for each runtime universe class.
    pub presentations: HashMap<UniverseKey, UniverseClassRow>,
    /// Native class anchors, retained for compatibility with existing native
    /// verifier consumers.
    pub classes: HashMap<UniverseKey, NativeClassAnchor>,
    /// Native member anchors keyed by canonical owner/side/selector identity.
    pub members: HashMap<NativeMemberKey, NativeMemberAnchor>,
    /// Native top-level functions keyed by canonical module identity and exact
    /// selector.
    pub module_functions: HashMap<NativeModuleFunctionSourceKey, NativeModuleFunctionAnchor>,
    /// Final native defaults indexed by declaration, side and exact selector.
    pub trait_defaults: HashMap<telos_semantic::identity::CallableId, SourceRange>,
}

/// Canonical source index name used by bootstrap and tooling.
pub type UniverseSourceIndex = NativeSourceIndex;

impl NativeSourceIndex {
    /// Builds a new index by scanning all parsed units from the canonical universe project.
    pub fn build() -> Result<Self, String> {
        let provider = UniverseSourceProvider::new();
        Self::build_from_provider(&provider)
    }

    /// Builds a new index from an explicit Universe provider.
    ///
    /// This seam is available to unit tests and crate-internal builds that
    /// enable `test-support`. Production callers use [`Self::build`] so the
    /// canonical provider remains the authority.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn build_with_provider(provider: &UniverseSourceProvider) -> Result<Self, String> {
        Self::build_from_provider(provider)
    }

    pub(crate) fn build_from_provider(provider: &UniverseSourceProvider) -> Result<Self, String> {
        let mut index = Self::default();

        for node in provider.nodes() {
            let path = ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .map_err(|e| format!("failed to load parsed universe module {module_id}: {e}"))?;

            index.index_unit(parsed)?;
        }

        Ok(index)
    }

    /// Returns the canonical parsed unit with the requested module identity.
    pub fn unit(&self, id: &ModuleId) -> Option<Arc<ParsedModuleUnit>> {
        self.units.iter().find(|unit| unit.id == *id).cloned()
    }

    /// Returns all canonical source units in dependency-first order.
    ///
    /// This is a census/testing helper. VM bootstrap uses
    /// [`Self::initialization_order_from_roots`] with explicit eager roots.
    pub fn initialization_order(&self) -> Result<Vec<Arc<ParsedModuleUnit>>, String> {
        let roots = self.units.iter().map(|unit| unit.id.clone()).collect::<Vec<_>>();
        self.initialization_order_from_roots(&roots)
    }

    /// Returns canonical source units required by explicit runtime roots in
    /// dependency-first order. Source discovery remains complete and is not
    /// reduced to this execution closure.
    pub fn initialization_order_from_roots(&self, roots: &[ModuleId]) -> Result<Vec<Arc<ParsedModuleUnit>>, String> {
        let dependencies = self.dependency_indices()?;
        let reachable = self.reachable_indices_from_roots(roots, &dependencies)?;
        let mut indegree = vec![0usize; self.units.len()];
        let mut dependents = vec![Vec::<usize>::new(); self.units.len()];

        for &importer_index in &reachable {
            for &dependency_index in &dependencies[importer_index] {
                if !reachable.contains(&dependency_index) {
                    continue;
                }
                indegree[importer_index] += 1;
                dependents[dependency_index].push(importer_index);
            }
        }

        let mut ready = std::collections::BTreeSet::new();
        for &index in &reachable {
            if indegree[index] == 0 {
                ready.insert((self.units[index].id.clone(), index));
            }
        }

        let mut order = Vec::with_capacity(reachable.len());
        while let Some((_, index)) = ready.pop_first() {
            order.push(self.units[index].clone());
            for dependent in &dependents[index] {
                indegree[*dependent] -= 1;
                if indegree[*dependent] == 0 {
                    ready.insert((self.units[*dependent].id.clone(), *dependent));
                }
            }
        }
        if order.len() != reachable.len() {
            return Err("canonical Universe source initialization cycle".into());
        }
        Ok(order)
    }

    /// Returns canonical module IDs reachable from explicit roots through
    /// resolved runtime imports/re-exports. Result ordering is canonical and
    /// independent of provider enumeration.
    pub fn reachable_units_from_roots(&self, roots: &[ModuleId]) -> Result<Vec<ModuleId>, String> {
        let dependencies = self.dependency_indices()?;
        let reachable = self.reachable_indices_from_roots(roots, &dependencies)?;
        let mut modules = reachable.into_iter().map(|index| self.units[index].id.clone()).collect::<Vec<_>>();
        modules.sort();
        Ok(modules)
    }

    /// Returns explicit eager roots for VM bootstrap. Units with source
    /// declarations or top-level executable bindings must run to materialize
    /// their runtime surface; package-only catalog nodes remain discoverable
    /// without becoming roots merely because they are shipped.
    pub fn bootstrap_roots(&self) -> Vec<ModuleId> {
        let mut roots = BTreeSet::from([ModuleId::universe_root()]);
        roots.extend(
            self.units
                .iter()
                .filter(|unit| unit.program.statements.iter().any(is_runtime_bootstrap_root_statement))
                .map(|unit| unit.id.clone()),
        );
        roots.into_iter().collect()
    }

    fn dependency_indices(&self) -> Result<Vec<BTreeSet<usize>>, String> {
        let by_id = self
            .units
            .iter()
            .enumerate()
            .map(|(index, unit)| (unit.id.clone(), index))
            .collect::<HashMap<_, _>>();
        let universe = ProjectUniverse::new();
        let provider = FilesystemSourceProvider::new();
        let mut resolver = ModuleResolver::new(&universe, &provider);
        let mut dependencies = vec![BTreeSet::new(); self.units.len()];

        for (importer_index, unit) in self.units.iter().enumerate() {
            for dependency in &unit.program.preamble.dependencies {
                let path = match dependency {
                    DependencyDecl::Import(ImportDecl::Module(decl)) => Some(&decl.path),
                    DependencyDecl::Import(ImportDecl::Selective(decl)) => Some(&decl.path),
                    DependencyDecl::ReExport(decl) => Some(&decl.path),
                    DependencyDecl::Expose(_) => None,
                };
                let Some(path) = path else { continue };
                let target = resolver
                    .resolve_import(&unit.id, path)
                    .map_err(|error| format!("failed to resolve Universe dependency {path} from {}: {error}", unit.id))?
                    .id;
                let Some(&target_index) = by_id.get(&target) else {
                    return Err(format!("Universe dependency {target} referenced by {} is not materialized", unit.id));
                };
                dependencies[importer_index].insert(target_index);
            }
        }

        Ok(dependencies)
    }

    fn reachable_indices_from_roots(&self, roots: &[ModuleId], dependencies: &[BTreeSet<usize>]) -> Result<BTreeSet<usize>, String> {
        let by_id = self
            .units
            .iter()
            .enumerate()
            .map(|(index, unit)| (unit.id.clone(), index))
            .collect::<HashMap<_, _>>();
        let mut reachable = BTreeSet::new();
        let mut pending = BTreeSet::new();

        for root in roots {
            let Some(&index) = by_id.get(root) else {
                return Err(format!("Universe initialization root {root} is not in source index"));
            };
            pending.insert(index);
        }

        while let Some(index) = pending.pop_first() {
            if !reachable.insert(index) {
                continue;
            }
            pending.extend(dependencies[index].iter().copied());
        }

        Ok(reachable)
    }

    /// Builds an index from one parsed program.
    ///
    /// Kept public so verifier tests can exercise source contracts without
    /// changing the bundled universe corpus.
    pub fn from_program(program: &Program) -> Result<Self, String> {
        Self::from_program_at(&ModuleId::universe_root(), program)
    }

    /// Builds an index from one parsed program with its canonical module
    /// identity. This is the fixture/test equivalent of the provider-backed
    /// path used by [`Self::build`].
    pub fn from_program_at(module: &ModuleId, program: &Program) -> Result<Self, String> {
        let mut index = Self::default();
        index.index_program(module, ModuleKind::Module, None, program)?;
        Ok(index)
    }

    fn index_unit(&mut self, parsed: Arc<ParsedModuleUnit>) -> Result<(), String> {
        let is_doc = parsed.program.preamble.metadata.iter().any(|attribute| attribute.name == "documentation") || parsed.text.trim_start().starts_with("//!");
        self.census.modules.push(UniverseModuleRow {
            module: parsed.id.clone(),
            kind: parsed.kind,
            source: parsed.source.clone(),
            parse_succeeded: true,
            documented: is_doc,
        });
        self.index_program(&parsed.id, parsed.kind, parsed.source.clone(), &parsed.program)?;
        self.units.push(parsed);
        Ok(())
    }

    fn index_program(
        &mut self,
        module: &ModuleId,
        kind: ModuleKind,
        source: Option<telos_modules::identity::SourceLocation>,
        program: &Program,
    ) -> Result<(), String> {
        if self.census.modules.iter().all(|row| row.module != *module) {
            self.census.modules.push(UniverseModuleRow {
                module: module.clone(),
                kind,
                source,
                parse_succeeded: true,
                documented: program.preamble.metadata.iter().any(|attribute| attribute.name == "documentation"),
            });
        }
        for stmt in &program.statements {
            match stmt {
                Statement::Class(class_def) => {
                    let identity = source_universe_identity(module, &class_def.name);
                    self.index_class(module, class_def, identity)?;
                }
                Statement::Data(data_def) if !data_def.domain_facade && data_def.implementation == ImplementationKind::Intrinsic => {
                    let identity = source_universe_identity(module, &data_def.name);
                    self.index_intrinsic_runtime_data(module, data_def, identity)?;
                }
                Statement::Data(data_def) if data_def.is_sum() => {
                    let identity = source_universe_identity(module, &data_def.name);
                    self.index_enum(module, data_def, identity)?;
                }
                Statement::Data(data_def) if !data_def.domain_facade && data_def.implementation == ImplementationKind::Native => {
                    let identity = source_universe_identity(module, &data_def.name);
                    self.index_native_product_data(module, data_def, identity)?;
                }
                Statement::Impl(impl_def) => {
                    let identity = impl_def
                        .target
                        .origin_symbol_ref()
                        .map(|target| source_universe_identity(module, &target.root))
                        .unwrap_or(SourceUniverseIdentity::NotUniverseName);
                    self.index_impl(module, impl_def, identity)?;
                }
                Statement::Trait(declaration) => {
                    for item in &declaration.members {
                        let Some(member) = item.behavior() else { continue };
                        if member.implementation() != ImplementationKind::Native {
                            continue;
                        }
                        let telos_ast::ast::BehaviorMember::Method(method) = member else {
                            return Err(format!("unsupported native trait member in {module}.{}", declaration.name));
                        };
                        let selector = telos_ast::selector::selector_from_method(method);
                        let owner = telos_modules::DeclarationId::new(module.clone(), declaration.name.clone().into());
                        let callable = telos_semantic::identity::CallableId::new(owner, selector, telos_semantic::identity::DispatchSide::Instance);
                        if !method.is_final
                            || method.side == telos_ast::ast::MemberSideSyntax::Class
                            || method.visibility != Visibility::Public
                            || !matches!(method.body, MemberBody::Declaration)
                            || !method.params.is_empty()
                            || !method.generic_parameters.is_empty()
                            || !matches!(method.return_annotation.as_ref().map(|ty| &ty.expr),
                                Some(telos_ast::ast::TypeAnnotationExpr::Reference(name)) if name.is_bare() && name.root == "Never")
                        {
                            return Err(format!(
                                "native trait default {callable:?} must be a public final instance method with signature () -> Never"
                            ));
                        }
                        if super::trait_default_primitive_for_callable(&callable).is_none() {
                            return Err(format!("native trait default {callable:?} has no exact registration"));
                        }
                        if self.trait_defaults.insert(callable.clone(), method.range).is_some() {
                            return Err(format!("duplicate native trait default {callable:?}"));
                        }
                    }
                }
                Statement::Function(function) if function.behavior.implementation() == ImplementationKind::Native => {
                    self.index_module_function(module, function)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn index_module_function(&mut self, module: &ModuleId, function: &telos_ast::ast::FunctionDef) -> Result<(), String> {
        let selector = function
            .selector()
            .ok_or_else(|| format!("native module function at {:?} has no canonical selector", function.range()))?;
        if !module.project.is_universe() {
            return Err(format!(
                "native module function {} is outside the canonical Universe project",
                selector.encode()
            ));
        }

        let typed = match &function.behavior {
            telos_ast::ast::BehaviorMember::Method(method) => {
                method.return_annotation.is_some() && method.params.iter().all(|parameter| parameter.annotation.is_some())
            }
            telos_ast::ast::BehaviorMember::Getter(getter) => getter.return_annotation.is_some(),
            telos_ast::ast::BehaviorMember::Setter(setter) => setter.param.annotation.is_some() && setter.return_annotation.is_some(),
            _ => false,
        };
        let key = NativeModuleFunctionSourceKey {
            module: module.clone(),
            selector: selector.encode(),
        };
        let anchor = NativeModuleFunctionAnchor {
            key: key.clone(),
            range: function.range(),
            typed,
        };
        self.census.module_functions.push(NativeModuleFunctionRow {
            module: module.clone(),
            selector: key.selector.clone(),
            typed,
            documented: false,
        });
        if self.module_functions.insert(key.clone(), anchor).is_some() {
            return Err(format!("duplicate native module-function anchor for {}#{}", key.module, key.selector));
        }
        Ok(())
    }

    /// Indexes a `native data` product declaration as the canonical source
    /// presentation of its Universe class. Its fields are source-defined, so
    /// only the class row is recorded.
    fn index_native_product_data(
        &mut self,
        module: &ModuleId,
        data_def: &telos_ast::ast::DataDef,
        source_identity: SourceUniverseIdentity,
    ) -> Result<(), String> {
        let universe_key = source_identity.canonical_key();
        if source_identity.is_known_name() && universe_key.is_none() {
            return Err(format!("native data {} is declared outside canonical source module", data_def.name));
        }
        let superclass = universe_key
            .and_then(|key| {
                UNIVERSE_CLASS_RELATIONS
                    .iter()
                    .find(|relation| relation.class == key)
                    .and_then(|relation| relation.superclass)
                    .map(|superclass| superclass.name().to_owned())
            })
            .or_else(|| Some("Data".to_owned()));
        let row = UniverseClassRow {
            module: module.clone(),
            name: data_def.name.clone(),
            range: data_def.range,
            universe_key,
            native: true,
            superclass,
            documented: false,
        };
        if let Some(key) = universe_key {
            if self.census.classes.iter().any(|existing| existing.universe_key == Some(key)) {
                return Err(format!("duplicate universe class presentation for {}", key.name()));
            }
            self.presentations.insert(key, row.clone());
        }
        self.census.classes.push(row);
        Ok(())
    }

    fn index_intrinsic_runtime_data(
        &mut self,
        module: &ModuleId,
        data_def: &telos_ast::ast::DataDef,
        source_identity: SourceUniverseIdentity,
    ) -> Result<(), String> {
        let Some(
            key @ (UniverseKey::Tuple
            | UniverseKey::Record
            | UniverseKey::Message
            | UniverseKey::Selector
            | UniverseKey::MethodTable
            | UniverseKey::DispatchRoute
            | UniverseKey::ImplementationKind
            | UniverseKey::RouteSetDescriptor
            | UniverseKey::SurfaceDescriptor
            | UniverseKey::MethodDescriptor
            | UniverseKey::TypeConstructor
            | UniverseKey::TypeDescriptor),
        ) = source_identity.canonical_key()
        else {
            if source_identity == SourceUniverseIdentity::NotUniverseName {
                if data_def.is_sum() {
                    return self.index_enum(module, data_def, source_identity);
                }

                self.census.classes.push(UniverseClassRow {
                    module: module.clone(),
                    name: data_def.name.clone(),
                    range: data_def.range,
                    universe_key: None,
                    native: false,
                    superclass: Some("Object".to_owned()),
                    documented: false,
                });
                return Ok(());
            }

            return Err(format!(
                "intrinsic runtime data {} is not an accepted canonical Universe source declaration",
                data_def.name
            ));
        };
        let superclass = UNIVERSE_CLASS_RELATIONS
            .iter()
            .find(|relation| relation.class == key)
            .and_then(|relation| relation.superclass)
            .map(|superclass| superclass.name().to_owned())
            .or_else(|| Some("Data".to_owned()));
        let row = UniverseClassRow {
            module: module.clone(),
            name: data_def.name.clone(),
            range: data_def.range,
            universe_key: Some(key),
            native: true,
            superclass: superclass.clone(),
            documented: false,
        };
        if self.census.classes.iter().any(|existing| existing.universe_key == Some(key)) {
            return Err(format!("duplicate universe class presentation for {}", key.name()));
        }
        self.presentations.insert(key, row);
        self.census.classes.push(UniverseClassRow {
            module: module.clone(),
            name: data_def.name.clone(),
            range: data_def.range,
            universe_key: Some(key),
            native: true,
            superclass: superclass.clone(),
            documented: false,
        });
        let anchor = NativeClassAnchor {
            name: data_def.name.clone(),
            universe_key: key,
            superclass,
            range: data_def.range,
        };
        if self.classes.insert(key, anchor).is_some() {
            return Err(format!("duplicate native class anchor for {}", key.name()));
        }
        Ok(())
    }

    fn index_impl(&mut self, module: &ModuleId, impl_def: &telos_ast::ast::ImplDef, source_identity: SourceUniverseIdentity) -> Result<(), String> {
        let Some(target_ref) = impl_def.target.origin_symbol_ref() else {
            return Ok(());
        };
        let target_name = &target_ref.root;
        let Some(owner_key) = source_identity.canonical_key() else {
            return Ok(());
        };

        for impl_member in &impl_def.members {
            let Some(member) = impl_member.behavior() else {
                continue;
            };
            let class_member = match member {
                telos_ast::ast::BehaviorMember::Method(m) => ClassMember::Method(m.clone()),
                telos_ast::ast::BehaviorMember::Getter(g) => ClassMember::Getter(g.clone()),
                telos_ast::ast::BehaviorMember::Setter(s) => ClassMember::Setter(s.clone()),
                telos_ast::ast::BehaviorMember::Index(i) => ClassMember::Index(i.clone()),
            };
            self.index_member(module, owner_key, target_name, &class_member)?;
        }
        Ok(())
    }

    fn index_enum(&mut self, module: &ModuleId, enum_def: &telos_ast::ast::EnumDef, source_identity: SourceUniverseIdentity) -> Result<(), String> {
        let has_native_modifier = enum_def.implementation == ImplementationKind::Native;
        let universe_key = source_identity.canonical_key();
        if has_native_modifier && source_identity.is_known_name() && universe_key.is_none() {
            return Err(format!("native enum {} is declared outside canonical source module", enum_def.name));
        }

        let superclass = universe_key
            .and_then(|key| {
                UNIVERSE_CLASS_RELATIONS
                    .iter()
                    .find(|relation| relation.class == key)
                    .and_then(|relation| relation.superclass)
                    .map(|sc| sc.name().to_owned())
            })
            .or_else(|| Some("SumData".to_string()));

        if let Some(key) = universe_key {
            let row = UniverseClassRow {
                module: module.clone(),
                name: enum_def.name.clone(),
                range: enum_def.range,
                universe_key: Some(key),
                native: has_native_modifier,
                superclass: superclass.clone(),
                documented: false,
            };
            if self.census.classes.iter().any(|existing| existing.universe_key == Some(key)) {
                return Err(format!("duplicate universe class presentation for {}", key.name()));
            }
            self.presentations.insert(key, row.clone());
            self.census.classes.push(row);
        } else {
            self.census.classes.push(UniverseClassRow {
                module: module.clone(),
                name: enum_def.name.clone(),
                range: enum_def.range,
                universe_key: None,
                native: has_native_modifier,
                superclass: superclass.clone(),
                documented: false,
            });
        }

        if has_native_modifier {
            if let Some(uk) = universe_key {
                let anchor = NativeClassAnchor {
                    name: enum_def.name.clone(),
                    universe_key: uk,
                    superclass,
                    range: enum_def.range,
                };
                if self.classes.insert(uk, anchor).is_some() {
                    return Err(format!("duplicate native class anchor for {}", uk.name()));
                }
            }
        }

        let Some(owner_key) = universe_key else {
            return Ok(());
        };

        for variant in enum_def.cases().unwrap_or_default() {
            // Only Native Option variants have support-class
            // presentations and implicit constructor descriptors.
            // Result and Ordering variants are semantic ADT variants,
            // not top-level Universe classes.
            if owner_key != UniverseKey::Option {
                continue;
            }
            let Some(variant_key) = UniverseKey::from_name(&variant.name) else {
                continue;
            };
            let row = UniverseClassRow {
                module: module.clone(),
                name: variant.name.clone(),
                range: variant.range,
                universe_key: Some(variant_key),
                native: has_native_modifier,
                superclass: Some("Option".to_owned()),
                documented: false,
            };
            if self.presentations.insert(variant_key, row.clone()).is_some() {
                return Err(format!("duplicate universe variant presentation for {}", variant.name));
            }
            self.census.classes.push(row);

            // Native Option's payload variant has hidden runtime
            // constructor surfaces on its support class. They are
            // generated descriptors, so retain matching source anchors
            // even though constructors are implicit in enum syntax.
            if !has_native_modifier || variant.is_singleton() {
                continue;
            }
            {
                let selector = "call(_)".to_owned();
                let key = NativeMemberKey {
                    owner: variant_key,
                    side: NativeDispatch::Class,
                    selector: selector.clone(),
                };
                self.census.members.push(UniverseMemberRow {
                    module: module.clone(),
                    owner: Some(variant_key),
                    class_name: variant.name.clone(),
                    side: NativeDispatch::Class,
                    selector: selector.clone(),
                    native: true,
                    visibility: NativeVisibility::Public,
                    declaration_only: false,
                    typed: true,
                    documented: false,
                    range: variant.range,
                });
                let anchor = NativeMemberAnchor {
                    key: key.clone(),
                    module: module.clone(),
                    class_name: variant.name.clone(),
                    side: NativeDispatch::Class,
                    selector,
                    visibility: NativeVisibility::Public,
                    range: variant.range,
                    is_declaration: false,
                    typed: true,
                };
                if self.members.insert(key.clone(), anchor).is_some() {
                    return Err(format!("duplicate implicit native variant anchor for {}", key.owner.name()));
                }
            }
        }

        Ok(())
    }

    fn index_class(&mut self, module: &ModuleId, class_def: &ClassDef, source_identity: SourceUniverseIdentity) -> Result<(), String> {
        let has_native_modifier = class_def.implementation == ImplementationKind::Native;
        let universe_key = source_identity.canonical_key();
        if has_native_modifier && source_identity.is_known_name() && universe_key.is_none() {
            return Err(format!("native class {} is declared outside canonical source module", class_def.name));
        }
        let superclass = class_def.superclass_ref().map(|reference| reference.leaf_name().to_owned());

        if let Some(key) = universe_key {
            let row = UniverseClassRow {
                module: module.clone(),
                name: class_def.name.clone(),
                range: class_def.range,
                universe_key: Some(key),
                native: has_native_modifier,
                superclass,
                documented: false,
            };
            if self.census.classes.iter().any(|existing| existing.universe_key == Some(key)) {
                return Err(format!("duplicate universe class presentation for {}", key.name()));
            }
            self.presentations.insert(key, row.clone());
            self.census.classes.push(row);
        } else {
            self.census.classes.push(UniverseClassRow {
                module: module.clone(),
                name: class_def.name.clone(),
                range: class_def.range,
                universe_key: None,
                native: has_native_modifier,
                superclass,
                documented: false,
            });
        }

        if has_native_modifier {
            if let Some(uk) = universe_key {
                let anchor = NativeClassAnchor {
                    name: class_def.name.clone(),
                    universe_key: uk,
                    superclass: class_def.superclass_ref().map(|reference| reference.leaf_name().to_owned()),
                    range: class_def.range,
                };
                if self.classes.insert(uk, anchor).is_some() {
                    return Err(format!("duplicate native class anchor for {}", uk.name()));
                }
            }
        }

        let Some(owner_key) = universe_key else {
            return Ok(());
        };

        for member in &class_def.members {
            self.index_member(module, owner_key, &class_def.name, member)?;
        }

        Ok(())
    }

    fn index_member(&mut self, module: &ModuleId, owner_key: UniverseKey, class_name: &str, member: &ClassMember) -> Result<(), String> {
        let (is_native, side, selector, is_declaration, typed, visibility, range) = match member {
            ClassMember::Method(m) => {
                let is_native = m.implementation == ImplementationKind::Native;
                let side = if m.side == telos_ast::ast::MemberSideSyntax::Class {
                    NativeDispatch::Class
                } else {
                    NativeDispatch::Instance
                };
                let selector = source_method_selector(m);
                let is_declaration = matches!(m.body, MemberBody::Declaration);
                let typed = m.return_annotation.is_some() && m.params.iter().all(|param| param.annotation.is_some());
                (is_native, side, selector, is_declaration, typed, m.visibility, m.range)
            }
            ClassMember::Getter(g) => {
                let is_native = g.implementation == ImplementationKind::Native;
                let side = if g.side == telos_ast::ast::MemberSideSyntax::Class {
                    NativeDispatch::Class
                } else {
                    NativeDispatch::Instance
                };
                let selector = telos_ast::selector::selector_from_getter(g).encode();
                let is_declaration = matches!(g.body, MemberBody::Declaration);
                (is_native, side, selector, is_declaration, g.return_annotation.is_some(), g.visibility, g.range)
            }
            ClassMember::Setter(s) => {
                let is_native = s.implementation == ImplementationKind::Native;
                let side = if s.side == telos_ast::ast::MemberSideSyntax::Class {
                    NativeDispatch::Class
                } else {
                    NativeDispatch::Instance
                };
                let selector = telos_ast::selector::selector_from_setter(s).encode();
                let is_declaration = matches!(s.body, MemberBody::Declaration);
                (
                    is_native,
                    side,
                    selector,
                    is_declaration,
                    s.param.annotation.is_some() && s.return_annotation.is_some(),
                    s.visibility,
                    s.range,
                )
            }
            ClassMember::Field(f) => {
                let is_native = false;
                let side = if f.side == telos_ast::ast::MemberSideSyntax::Class {
                    NativeDispatch::Class
                } else {
                    NativeDispatch::Instance
                };
                let selector = telos_ast::selector::selector_from_field(f).encode();
                (is_native, side, selector, true, f.annotation.is_some(), f.visibility, f.range)
            }
            ClassMember::Index(ix) => {
                let is_native = ix.implementation == ImplementationKind::Native;
                let side = NativeDispatch::Instance;
                let selector = telos_ast::selector::selector_from_index(ix).encode();
                let typed = ix.return_annotation.is_some() && ix.params.iter().all(|param| param.annotation.is_some());
                (is_native, side, selector, false, typed, ix.visibility, ix.range)
            }
            ClassMember::Delegation(_) => return Ok(()),
            ClassMember::Initializer(_) | ClassMember::StoredProperty(_) => return Ok(()),
            ClassMember::TypeMember(_) => return Ok(()),
        };

        self.census.members.push(UniverseMemberRow {
            module: module.clone(),
            owner: Some(owner_key),
            class_name: class_name.to_owned(),
            side,
            selector: selector.clone(),
            native: is_native,
            visibility: native_visibility(visibility),
            declaration_only: is_declaration,
            typed,
            documented: false,
            range,
        });

        if !is_native {
            return Ok(());
        }

        let key = NativeMemberKey {
            owner: owner_key,
            side,
            selector: selector.clone(),
        };

        let anchor = NativeMemberAnchor {
            key: key.clone(),
            module: module.clone(),
            class_name: class_name.to_string(),
            side,
            selector,
            visibility,
            range,
            is_declaration,
            typed,
        };
        // Typed arms repeat one selector by design: every arm's source
        // declaration anchors the same member key. Any other repeat is a
        // duplicate anchor.
        let typed_arm_selector = super::registry::PRIMITIVES.iter().any(|descriptor| {
            let descriptor = descriptor.surface.key;
            descriptor.is_typed_arm() && descriptor.owner == key.owner && descriptor.side == key.side && descriptor.selector == key.selector
        });
        if self.members.insert(key.clone(), anchor).is_some() && !typed_arm_selector {
            return Err(format!(
                "duplicate native member anchor for {} {:?} '{}'",
                key.owner.name(),
                key.side,
                key.selector
            ));
        }

        Ok(())
    }
}

fn is_runtime_bootstrap_root_statement(statement: &Statement) -> bool {
    !matches!(statement, Statement::Export(_))
        && !matches!(statement, Statement::Data(data)
            if data.domain_facade
                && matches!(&data.shape, telos_ast::ast::AlgebraicShapeSyntax::IntrinsicFacade(_)))
}

fn native_visibility(visibility: Visibility) -> NativeVisibility {
    match visibility {
        Visibility::Public => NativeVisibility::Public,
        Visibility::Private => NativeVisibility::Private,
        Visibility::Protected => NativeVisibility::Protected,
        Visibility::Module => NativeVisibility::Module,
        Visibility::Package => NativeVisibility::Package,
        Visibility::Internal => NativeVisibility::Internal,
    }
}

fn source_method_selector(method: &MethodDef) -> String {
    let Some(_) = method.params.iter().find(|param| param.rest_mode != RestMode::None) else {
        return telos_ast::selector::selector_from_method(method).encode();
    };

    let slots = method
        .params
        .iter()
        .map(|param| match param.rest_mode {
            RestMode::None => param.label.clone().unwrap_or_else(|| "_".to_owned()),
            RestMode::Positional => "*".to_owned(),
            RestMode::Labeled => "**".to_owned(),
            RestMode::Complete => "***".to_owned(),
        })
        .collect::<Vec<_>>();
    format!("{}({})", method.name, slots.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_ast::ast::{ClassMember, MemberBody, Statement};

    fn parse_program(source: &str) -> Program {
        let parsed = telos_ast::parser::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
        parsed.program
    }

    #[test]
    fn native_trait_default_requires_exact_registered_source() {
        let callable = super::super::trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT).unwrap();
        let source = "export trait Error {\n  final native raise() -> Never\n}\n";
        let index = NativeSourceIndex::from_program_at(callable.module(), &parse_program(source)).unwrap();
        assert!(index.trait_defaults.contains_key(&callable));
        assert!(NativeSourceIndex::from_program(&parse_program(source)).is_err());
        let non_final = telos_ast::parser::parse(&source.replace("final ", ""), 0);
        assert!(non_final.errors.iter().any(|error| error.to_string().contains("native.illegal_target")));
        for wrong in [
            source.replace("Error", "Other"),
            source.replace("raise", "other"),
            source.replace("raise()", "Self.raise()"),
            source.replace("Never", "Int"),
        ] {
            assert!(
                NativeSourceIndex::from_program_at(callable.module(), &parse_program(&wrong)).is_err(),
                "{wrong}"
            );
        }
    }

    #[test]
    fn source_anchor_uses_owned_selector_key_and_preserves_body_kind() {
        let program = parse_program("class String {\n  internal native rawByteAt(_ index: Int) -> String\n}\n");
        let module = ModuleId::universe(ModulePath::from_components(
            ["string"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).unwrap())
                .collect::<Vec<_>>(),
        ));
        let index = NativeSourceIndex::from_program_at(&module, &program).expect("source index builds");
        let key = NativeMemberKey {
            owner: UniverseKey::String,
            side: NativeDispatch::Instance,
            selector: "rawByteAt(_)".to_owned(),
        };
        let anchor = index.members.get(&key).expect("native anchor indexed");
        assert_eq!(anchor.visibility, NativeVisibility::Internal);
        assert!(anchor.is_declaration);
        assert!(matches!(
            program.statements.first(),
            Some(Statement::Class(class))
                if matches!(class.members.first(), Some(ClassMember::Method(method))
                    if matches!(method.body, MemberBody::Declaration))
        ));
    }

    #[test]
    fn duplicate_source_anchor_is_rejected() {
        let program = parse_program("class String {\n  internal native rawByteCount -> Int\n  internal native rawByteCount -> Int\n}\n");
        let module = ModuleId::universe(ModulePath::from_components(
            ["string"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).unwrap())
                .collect::<Vec<_>>(),
        ));
        let error = NativeSourceIndex::from_program_at(&module, &program).expect_err("duplicate anchor must fail");
        assert!(error.contains("duplicate native member anchor"), "{error}");
    }

    #[test]
    fn type_only_intrinsic_facades_are_not_runtime_bootstrap_roots() {
        let program = parse_program("intrinsic type data CompleteTypePack\n");
        let statement = program.statements.first().expect("facade declaration");
        assert!(!is_runtime_bootstrap_root_statement(statement));

        let runtime = parse_program("intrinsic data Probe()\n");
        assert!(is_runtime_bootstrap_root_statement(runtime.statements.first().expect("runtime declaration")));
    }

    #[test]
    fn intrinsic_runtime_facade_anchors_existing_native_class_and_impl_members() {
        let program = parse_program("intrinsic data Tuple<***Es>\nimpl Tuple<***Es> {\n  internal native rawSize -> Int\n}\n");
        let module = ModuleId::universe(ModulePath::from_components(
            ["tuple"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).unwrap())
                .collect::<Vec<_>>(),
        ));
        let index = NativeSourceIndex::from_program_at(&module, &program).expect("intrinsic runtime facade indexes");
        let class = index.presentations.get(&UniverseKey::Tuple).expect("canonical Tuple presentation");
        assert_eq!(class.superclass.as_deref(), Some("Data"));
        assert!(index.classes.contains_key(&UniverseKey::Tuple));
        let key = NativeMemberKey {
            owner: UniverseKey::Tuple,
            side: NativeDispatch::Instance,
            selector: "rawSize".to_owned(),
        };
        assert!(index.members.contains_key(&key), "impl member retains its native source anchor");
        assert!(
            !index
                .census
                .classes
                .iter()
                .any(|row| row.universe_key == Some(UniverseKey::Tuple) && !row.native)
        );
    }

    #[test]
    fn source_owned_method_table_indexes_native_members_by_canonical_key() {
        let program = parse_program(
            "intrinsic data MethodTable internal(entries: PositionalPack<DynamicMethod>)\n\
             impl MethodTable {\n\
               native lookup(_ selector: Selector) -> PositionalPack<DynamicMethod>\n\
             }\n",
        );
        let module = ModuleId::universe(ModulePath::from_components(
            ["reflect", "dynamic_route"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).unwrap())
                .collect::<Vec<_>>(),
        ));

        let index = NativeSourceIndex::from_program_at(&module, &program).expect("MethodTable source identity indexes");
        let key = NativeMemberKey {
            owner: UniverseKey::MethodTable,
            side: NativeDispatch::Instance,
            selector: "lookup(_)".to_owned(),
        };
        assert!(index.members.contains_key(&key), "native MethodTable member retains its canonical source owner");
    }

    #[test]
    fn non_facade_intrinsic_runtime_data_stays_source_owned() {
        let program = parse_program("intrinsic data ProductKind {\n  Ordered\n  Unordered\n}\nintrinsic data OrderedShape(_ entries: Int)\n");
        let module = ModuleId::universe(ModulePath::from_components(
            ["reflect", "structural"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).unwrap())
                .collect::<Vec<_>>(),
        ));

        let index = NativeSourceIndex::from_program_at(&module, &program).expect("source data indexes without a runtime owner");

        for name in ["ProductKind", "OrderedShape"] {
            let row = index
                .census
                .classes
                .iter()
                .find(|row| row.name == name)
                .unwrap_or_else(|| panic!("{name} has a source census row"));
            assert_eq!(row.universe_key, None);
            assert!(!row.native);
            assert!(!index.presentations.values().any(|presentation| presentation.name == name));
        }
        assert!(index.classes.is_empty(), "source-owned intrinsic data must not claim native runtime classes");
    }

    #[test]
    fn bundled_provider_corpus_is_indexable() {
        NativeSourceIndex::build().expect("bundled universe source must parse");
    }

    #[test]
    fn reachable_source_closure_keeps_interface_import_cycles_as_candidates() {
        let index = NativeSourceIndex::build().expect("bundled universe source must parse");
        let module = ModuleId::universe(ModulePath::from_components(
            ["module"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).expect("module component"))
                .collect::<Vec<_>>(),
        ));
        let package = ModuleId::universe(ModulePath::from_components(
            ["package"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).expect("module component"))
                .collect::<Vec<_>>(),
        ));

        assert!(
            index
                .initialization_order_from_roots(std::slice::from_ref(&module))
                .expect_err("raw source import order cannot order a cycle")
                .contains("initialization cycle")
        );
        let reachable = index
            .reachable_units_from_roots(std::slice::from_ref(&module))
            .expect("source closure traversal terminates across import cycles");
        assert!(reachable.contains(&module));
        assert!(reachable.contains(&package));
    }

    #[test]
    fn native_class_with_familiar_name_at_wrong_path_is_not_associated() {
        let program = parse_program("native class String { }\n");
        let error = NativeSourceIndex::from_program(&program).expect_err("wrong-path native class must fail closed");
        assert!(error.contains("outside canonical source module"), "{error}");
    }

    #[test]
    fn canonical_native_anchor_defaults_to_public_visibility() {
        let program = parse_program("class String {\n  native rawByteCount -> Int\n}\n");
        let module = ModuleId::universe(ModulePath::from_components(
            ["string"]
                .into_iter()
                .map(|part| telos_modules::ModuleComponent::from_identifier(part).unwrap())
                .collect::<Vec<_>>(),
        ));
        let index = NativeSourceIndex::from_program_at(&module, &program).expect("canonical native anchor indexes");
        let key = NativeMemberKey {
            owner: UniverseKey::String,
            side: NativeDispatch::Instance,
            selector: "rawByteCount".to_owned(),
        };
        assert_eq!(index.members.get(&key).expect("native anchor").visibility, NativeVisibility::Public);
    }
}
