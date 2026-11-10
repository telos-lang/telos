use crate::authority::{ModuleAuthorityBuildError, ModuleAuthorityMap, ModuleAuthoritySet};
use crate::dunder::{DunderPolicy, DunderRole};
use crate::error::InterfaceError;
use crate::identity::{ModuleComponent, ModuleId};
use crate::metadata::ModuleMetadata;
use crate::source::ModuleKind;
use telos_ast::ast::{
    BindingKind, DependencyDecl, ExactSelectorSyntax, ExportDecl, ExportItem, ImportDecl, ImportPath, ModuleImportDecl, NormalizedSelectorSpec, Pattern,
    Program, ReExportDecl, SelectiveImportDecl, SelectorPatternSyntax, SelectorSpecSyntax, Statement, TuplePatternEntry, selector_for_function,
};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorError, SelectorKind, SelectorPattern, rebase_selector, rebase_selector_pattern};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Canonical semantics of a top-level module binding.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ModuleBindingSemantics {
    Runtime { mutable: bool },
    StaticConstant,
    Declaration,
}

/// Capability access mode for a module binding route.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ModuleBindingAccess {
    Get,
    Set,
}

/// Surface declaration for a top-level binding defined in a module.
#[derive(Clone, Debug, PartialEq)]
pub struct DeclarationSurface {
    pub name: String,
    pub semantics: ModuleBindingSemantics,
    pub range: SourceRange,
}

impl DeclarationSurface {
    pub fn is_const(&self) -> bool {
        matches!(self.semantics, ModuleBindingSemantics::StaticConstant)
    }
}

/// Route target before project linking.
#[derive(Clone, Debug, PartialEq)]
pub enum UnlinkedModuleRouteTarget {
    /// Declaration or inline-exported binding in this module.
    LocalBinding {
        name: Box<str>,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },
    /// Authored `fn` in this module; selector is the canonical authored selector.
    LocalFunction {
        selector: Selector,
    },
    /// Local import name (selective import or re-export alias) selected by exact selector.
    ImportedLocal {
        local: Box<str>,
        local_selector: Selector,
    },
    /// `export ... from path`. `remote` is exact; patterns are expanded into one route per match at link time.
    ReExport {
        path: ImportPath,
        remote: Selector,
    },
    /// Provider-owned convenience export (Universe root); replaces CanonicalDeclaration.
    CanonicalBinding {
        module: ModuleId,
        name: Box<str>,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },
    Module {
        path: ImportPath,
    },
}

/// Exact route exposed by an unlinked module interface.
#[derive(Clone, Debug, PartialEq)]
pub struct UnlinkedModuleRoute {
    pub public_selector: Selector,
    pub target: UnlinkedModuleRouteTarget,
    pub range: SourceRange,
}

/// Unexpanded pattern export whose match set depends on a provider that is unknown until linking.
#[derive(Clone, Debug, PartialEq)]
pub struct UnlinkedRoutePatternExport {
    pub path: ImportPath,
    pub remote: SelectorPattern,
    pub public_base: Option<Box<str>>,
    pub range: SourceRange,
}

/// Canonical target of a linked module route.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LinkedModuleRouteTarget {
    Binding {
        symbol: crate::linker::SymbolId,
        semantics: ModuleBindingSemantics,
        access: ModuleBindingAccess,
    },
    Function {
        module: ModuleId,
        selector: Selector,
    },
    Module(ModuleId),
}

/// Canonical route after linking.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LinkedModuleRoute {
    pub public_selector: Selector,
    pub target: LinkedModuleRouteTarget,
    pub range: SourceRange,
}

impl LinkedModuleRoute {
    /// Helper returning reference to the binding symbol if target is `LinkedModuleRouteTarget::Binding`.
    pub fn symbol(&self) -> Option<&crate::linker::SymbolId> {
        match &self.target {
            LinkedModuleRouteTarget::Binding { symbol, .. } => Some(symbol),
            _ => None,
        }
    }
}

/// Module interface after all imports and exports are linked.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkedModuleInterface {
    /// Module identity.
    pub module: ModuleId,
    /// Source kind retained for compile/materialization policy.
    pub kind: ModuleKind,
    /// Canonical public routes.
    pub routes: ModuleAuthorityMap<Selector, LinkedModuleRoute>,
    /// Module metadata retained from source.
    pub metadata: ModuleMetadata,
}

impl LinkedModuleInterface {
    /// Exact route for a given selector.
    pub fn route(&self, selector: &Selector) -> Option<&LinkedModuleRoute> {
        self.routes.get(selector)
    }

    /// Exact Getter route for a public name.
    pub fn getter_route(&self, name: &str) -> Option<&LinkedModuleRoute> {
        let selector = Selector::getter(name).ok()?;
        self.routes.get(&selector)
    }

    /// All exact Getter routes (name, route). Used by value-only consumers.
    pub fn getter_routes(&self) -> impl Iterator<Item = (&str, &LinkedModuleRoute)> {
        self.routes.iter().filter_map(|(selector, route)| {
            if selector.kind == SelectorKind::Getter {
                if let SelectorBase::Named(name) = &selector.base {
                    return Some((name.as_str(), route));
                }
            }
            None
        })
    }

    /// Clones the interface with budgeted owned identities and metadata.
    /// Frozen routes share their immutable canonical backing; source routes
    /// are copied into a budgeted frozen map.
    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        let routes = if let Some(frozen) = self.routes.as_frozen() {
            ModuleAuthorityMap::Frozen(Arc::clone(frozen))
        } else {
            let mut entries = allocations.vector(self.routes.len())?;
            for (selector, route) in self.routes.iter() {
                entries.push((
                    clone_selector_with_allocation_budget(selector, allocations)?,
                    clone_linked_route_with_allocation_budget(route, allocations)?,
                ));
            }
            ModuleAuthorityMap::from_budgeted_entries(entries, allocations).map_err(|error| match error {
                ModuleAuthorityBuildError::Allocation(error) => error,
                ModuleAuthorityBuildError::Entries(_) | ModuleAuthorityBuildError::SetEntries(_) => AllocationError::Failed,
            })?
        };
        Ok(Self {
            module: self.module.clone_with_allocation_budget(allocations)?,
            kind: self.kind,
            routes,
            metadata: self.metadata.clone_with_allocation_budget(allocations)?,
        })
    }

    /// Computes the semantic product fingerprint for this linked module interface.
    pub fn fingerprint(&self) -> crate::fingerprint::LinkedInterfaceFingerprint {
        crate::fingerprint::linked_interface_fingerprint(self)
    }
}

fn clone_selector_with_allocation_budget(
    selector: &Selector,
    allocations: &mut AllocationBudget,
) -> Result<Selector, AllocationError> {
    let base = match &selector.base {
        SelectorBase::Named(name) => SelectorBase::Named(allocations.string(name)?),
        SelectorBase::Subscript => SelectorBase::Subscript,
    };
    let mut slots_vec = allocations.vector(selector.slots.len())?;
    for slot in selector.slots.iter() {
        let cloned_slot = match slot {
            telos_common::selector::SelectorSlot::Positional => telos_common::selector::SelectorSlot::Positional,
            telos_common::selector::SelectorSlot::Label(label) => {
                telos_common::selector::SelectorSlot::Label(allocations.string(label)?)
            }
        };
        slots_vec.push(cloned_slot);
    }
    Ok(Selector {
        base,
        kind: selector.kind,
        slots: slots_vec.into_boxed_slice(),
    })
}

fn clone_linked_route_with_allocation_budget(
    route: &LinkedModuleRoute,
    allocations: &mut AllocationBudget,
) -> Result<LinkedModuleRoute, AllocationError> {
    let public_selector = clone_selector_with_allocation_budget(&route.public_selector, allocations)?;
    let target = match &route.target {
        LinkedModuleRouteTarget::Binding {
            symbol,
            semantics,
            access,
        } => LinkedModuleRouteTarget::Binding {
            symbol: crate::linker::SymbolId {
                module: symbol.module.clone_with_allocation_budget(allocations)?,
                name: allocations.boxed_str(&symbol.name)?,
            },
            semantics: *semantics,
            access: *access,
        },
        LinkedModuleRouteTarget::Function { module, selector } => {
            LinkedModuleRouteTarget::Function {
                module: module.clone_with_allocation_budget(allocations)?,
                selector: clone_selector_with_allocation_budget(selector, allocations)?,
            }
        }
        LinkedModuleRouteTarget::Module(module) => {
            LinkedModuleRouteTarget::Module(module.clone_with_allocation_budget(allocations)?)
        }
    };
    Ok(LinkedModuleRoute {
        public_selector,
        target,
        range: route.range,
    })
}

/// Surface representation of an imported binding.
#[derive(Clone, Debug, PartialEq)]
pub enum ImportSurface {
    Module(ModuleImportDecl),
    Selective(SelectiveImportDecl),
    ReExport(ReExportDecl),
}

impl ImportSurface {
    /// Logical import path authored at this import site.
    pub fn path(&self) -> &ImportPath {
        match self {
            Self::Module(decl) => &decl.path,
            Self::Selective(decl) => &decl.path,
            Self::ReExport(decl) => &decl.path,
        }
    }

    /// Source span of this import declaration.
    pub fn range(&self) -> SourceRange {
        match self {
            Self::Module(decl) => decl.range,
            Self::Selective(decl) => decl.range,
            Self::ReExport(decl) => decl.range,
        }
    }
}

/// An unlinked module interface extracted from AST local declarations before path resolution.
#[derive(Clone, Debug, PartialEq)]
pub struct UnlinkedModuleInterface {
    pub id: ModuleId,
    pub kind: ModuleKind,
    pub declarations: ModuleAuthorityMap<String, DeclarationSurface>,
    pub routes: ModuleAuthorityMap<Selector, UnlinkedModuleRoute>,
    pub route_patterns: Vec<UnlinkedRoutePatternExport>,
    pub imports: Vec<ImportSurface>,
    pub exposed_children: ModuleAuthoritySet<ModuleComponent>,
    pub metadata: ModuleMetadata,
}

impl UnlinkedModuleInterface {
    /// Computes the semantic product fingerprint for this unlinked module interface.
    pub fn fingerprint(&self) -> crate::fingerprint::InterfaceFingerprint {
        crate::fingerprint::interface_fingerprint(self)
    }

    /// Yields each import surface paired with its deterministic authored import site identity.
    pub fn import_sites(&self) -> impl Iterator<Item = (crate::identity::ImportSiteId, &ImportSurface)> {
        self.imports.iter().enumerate().map(|(idx, import)| {
            (
                crate::identity::ImportSiteId::new(self.id.clone(), crate::identity::ImportSiteLocalId::new(idx as u32)),
                import,
            )
        })
    }

    /// Exact route for a given selector.
    pub fn route(&self, selector: &Selector) -> Option<&UnlinkedModuleRoute> {
        self.routes.get(selector)
    }

    /// Exact Getter route for a public name.
    pub fn getter_route(&self, name: &str) -> Option<&UnlinkedModuleRoute> {
        let selector = Selector::getter(name).ok()?;
        self.routes.get(&selector)
    }

    /// All exact Getter routes (name, route).
    pub fn getter_routes(&self) -> impl Iterator<Item = (&str, &UnlinkedModuleRoute)> {
        self.routes.iter().filter_map(|(selector, route)| {
            if selector.kind == SelectorKind::Getter {
                if let SelectorBase::Named(name) = &selector.base {
                    return Some((name.as_str(), route));
                }
            }
            None
        })
    }
}

/// Path exposure surface of a package.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackagePathSurface {
    pub exposed_children: ModuleAuthoritySet<ModuleComponent>,
}

/// Unified namespace binding record used during source-local interface validation.
#[derive(Clone, Debug, PartialEq)]
pub enum ModuleNamespaceBinding {
    Declaration { semantics: ModuleBindingSemantics, range: SourceRange },
    Import { range: SourceRange, site_range: SourceRange },
}

impl ModuleNamespaceBinding {
    pub fn is_const(&self) -> bool {
        match self {
            Self::Declaration { semantics, .. } => matches!(semantics, ModuleBindingSemantics::StaticConstant),
            Self::Import { .. } => false,
        }
    }
}

/// Module interface builder that performs source-local interface extraction and validation.
pub struct InterfaceBuilder;

impl InterfaceBuilder {
    /// Builds an `UnlinkedModuleInterface` from a parsed `Program`.
    #[allow(deprecated)]
    pub fn build(id: ModuleId, kind: ModuleKind, program: &Program) -> Result<UnlinkedModuleInterface, InterfaceError> {
        let metadata = ModuleMetadata::from_ast(&program.preamble.metadata, kind)?;
        let mut declarations = BTreeMap::new();
        let mut routes = BTreeMap::new();
        let mut route_patterns = Vec::new();
        let mut imports = Vec::new();
        let mut exposed_children = BTreeSet::new();
        let mut namespace = BTreeMap::new();
        let mut authored_functions: Vec<(Selector, String)> = Vec::new();

        // ─────────────────────────────────────────────────────────────────
        // Pass 1: Collect body declarations into namespace and declaration surface
        // ─────────────────────────────────────────────────────────────────
        for stmt in &program.statements {
            match stmt {
                Statement::Class(class_def) => {
                    let range = (class_def.range.start..class_def.name_range.end).into();
                    Self::validate_dunder(&class_def.name, DunderRole::Binding, range)?;
                    Self::collect_declaration(&class_def.name, ModuleBindingSemantics::Declaration, range, &mut namespace, &mut declarations)?;
                    if let Some(export_range) = class_def.export_range {
                        Self::collect_inline_binding_routes(&class_def.name, ModuleBindingSemantics::Declaration, export_range, &mut routes)?;
                    }
                }
                Statement::Data(data_def) => {
                    let range = (data_def.range.start..data_def.name_range.end).into();
                    Self::validate_dunder(&data_def.name, DunderRole::Binding, range)?;
                    Self::collect_declaration(&data_def.name, ModuleBindingSemantics::Declaration, range, &mut namespace, &mut declarations)?;
                    if let Some(export_range) = data_def.export_range {
                        Self::collect_inline_binding_routes(&data_def.name, ModuleBindingSemantics::Declaration, export_range, &mut routes)?;
                    }
                }
                Statement::Trait(trait_def) => {
                    let range = (trait_def.range.start..trait_def.name_range.end).into();
                    Self::validate_dunder(&trait_def.name, DunderRole::Binding, range)?;
                    Self::collect_declaration(&trait_def.name, ModuleBindingSemantics::Declaration, range, &mut namespace, &mut declarations)?;
                    if let Some(export_range) = trait_def.export_range {
                        Self::collect_inline_binding_routes(&trait_def.name, ModuleBindingSemantics::Declaration, export_range, &mut routes)?;
                    }
                }
                Statement::TypeAlias(alias) | Statement::TypeDefinition(alias) => {
                    let range = (alias.range.start..alias.name_range.end).into();
                    Self::validate_dunder(&alias.name, DunderRole::Binding, range)?;
                    Self::collect_declaration(&alias.name, ModuleBindingSemantics::Declaration, range, &mut namespace, &mut declarations)?;
                    if let Some(export_range) = alias.export_range {
                        Self::collect_inline_binding_routes(&alias.name, ModuleBindingSemantics::Declaration, export_range, &mut routes)?;
                    }
                }
                Statement::Let(let_binding) => {
                    let semantics = match let_binding.kind {
                        BindingKind::Let => ModuleBindingSemantics::Runtime { mutable: false },
                        BindingKind::LetMut => ModuleBindingSemantics::Runtime { mutable: true },
                        BindingKind::Const => ModuleBindingSemantics::StaticConstant,
                    };
                    let previous_names = declarations.keys().cloned().collect::<BTreeSet<_>>();
                    Self::collect_pattern_declarations(&let_binding.pattern, semantics, &mut namespace, &mut declarations)?;
                    if let Some(export_range) = let_binding.export_range {
                        for name in declarations.keys() {
                            if !previous_names.contains(name) {
                                let decl_semantics = declarations[name].semantics;
                                Self::collect_inline_binding_routes(name, decl_semantics, export_range, &mut routes)?;
                            }
                        }
                    }
                }
                Statement::Function(function) => {
                    let name = function.behavior.name().to_string();
                    let selector = selector_for_function(function).ok_or_else(|| InterfaceError::InvalidFunctionExportSelector {
                        name: name.clone(),
                        range: function.behavior.name_range(),
                    })?;
                    authored_functions.push((selector.clone(), name.clone()));
                    if let Some(export_range) = function.export_range {
                        Self::validate_dunder(&name, DunderRole::Export, export_range)?;
                        if routes.contains_key(&selector) {
                            return Err(InterfaceError::DuplicateExportRoute {
                                selector: selector.encode(),
                                range: export_range,
                            });
                        }
                        routes.insert(
                            selector.clone(),
                            UnlinkedModuleRoute {
                                public_selector: selector.clone(),
                                target: UnlinkedModuleRouteTarget::LocalFunction { selector },
                                range: export_range,
                            },
                        );
                    }
                }
                // Inherent impls contribute behavior to their canonical
                // target; they do not declare a module namespace binding.
                Statement::Impl(_) => {}
                _ => {}
            }
        }

        // ─────────────────────────────────────────────────────────────────
        // Pass 2: Collect preamble imports and check collisions with declarations
        // ─────────────────────────────────────────────────────────────────
        for dep in &program.preamble.dependencies {
            match dep {
                DependencyDecl::Import(import_decl) => {
                    match import_decl {
                        ImportDecl::Module(mod_decl) => {
                            let binding_name = if let Some(alias) = &mod_decl.alias {
                                alias.name.clone()
                            } else {
                                // Default binding is the final component
                                if mod_decl.path.segments.is_empty() {
                                    match &mod_decl.path.root {
                                        telos_ast::ast::ImportRoot::Absolute(seg) => seg.name.clone(),
                                        telos_ast::ast::ImportRoot::Relative { .. } => {
                                            return Err(InterfaceError::DuplicateImportBinding {
                                                name: "<root>".to_string(),
                                                range: mod_decl.range,
                                            });
                                        }
                                    }
                                } else {
                                    mod_decl.path.segments.last().unwrap().name.clone()
                                }
                            };

                            Self::validate_dunder(&binding_name, DunderRole::ImportAlias, mod_decl.range)?;
                            Self::declare_namespace(
                                &mut namespace,
                                binding_name,
                                ModuleNamespaceBinding::Import { range: mod_decl.range, site_range: mod_decl.range },
                            )?;
                            imports.push(ImportSurface::Module(mod_decl.clone()));
                        }
                        ImportDecl::Selective(sel_decl) => {
                            for item in &sel_decl.items {
                                let binding_name = if let Some(alias) = &item.alias {
                                    alias.name.clone()
                                } else {
                                    item.name.clone()
                                };

                                Self::validate_dunder(&binding_name, DunderRole::ImportAlias, item.range)?;
                                Self::declare_namespace(
                                    &mut namespace,
                                    binding_name,
                                    ModuleNamespaceBinding::Import { range: item.range, site_range: sel_decl.range },
                                )?;
                            }
                            imports.push(ImportSurface::Selective(sel_decl.clone()));
                        }
                    }
                }
                DependencyDecl::ReExport(reexport_decl) => {
                    for item in &reexport_decl.items {
                        let local_name = item.local_or_remote_name.clone();
                        Self::validate_dunder(&local_name, DunderRole::ImportAlias, item.range)?;
                        Self::declare_namespace(
                            &mut namespace,
                            local_name.clone(),
                            ModuleNamespaceBinding::Import { range: item.range, site_range: reexport_decl.range },
                        )?;

                        let normalized = item.selector.normalize().map_err(|_| InterfaceError::InvalidExportSelector {
                            name: local_name.clone(),
                            range: item.selector.range(),
                        })?;

                        match normalized {
                            NormalizedSelectorSpec::Exact(remote_selector) => {
                                let public_selector = if let Some(alias) = &item.alias {
                                    rebase_selector(&remote_selector, &alias.name).map_err(|e| match e {
                                        SelectorError::SubscriptAliasUnsupported => InterfaceError::ExportAliasOnSubscript { range: item.range },
                                        _ => InterfaceError::InvalidExportSelector { name: alias.name.clone(), range: item.range },
                                    })?
                                } else {
                                    remote_selector.clone()
                                };

                                if let SelectorBase::Named(ref base) = public_selector.base {
                                    Self::validate_dunder(base, DunderRole::Export, item.range)?;
                                }

                                if routes.contains_key(&public_selector) {
                                    return Err(InterfaceError::DuplicateExportRoute {
                                        selector: public_selector.encode(),
                                        range: item.range,
                                    });
                                }

                                routes.insert(
                                    public_selector.clone(),
                                    UnlinkedModuleRoute {
                                        public_selector,
                                        target: UnlinkedModuleRouteTarget::ReExport {
                                            path: reexport_decl.path.clone(),
                                            remote: remote_selector,
                                        },
                                        range: item.range,
                                    },
                                );
                            }
                            NormalizedSelectorSpec::Pattern(remote_pattern) => {
                                if let Some(alias) = &item.alias {
                                    if matches!(remote_pattern.base, SelectorBase::Subscript) {
                                        return Err(InterfaceError::ExportAliasOnSubscript { range: item.range });
                                    }
                                    let _ = rebase_selector_pattern(&remote_pattern, &alias.name).map_err(|e| match e {
                                        SelectorError::SubscriptAliasUnsupported => InterfaceError::ExportAliasOnSubscript { range: item.range },
                                        _ => InterfaceError::InvalidExportSelector { name: alias.name.clone(), range: item.range },
                                    })?;
                                    Self::validate_dunder(&alias.name, DunderRole::Export, item.range)?;
                                } else if let SelectorBase::Named(ref base) = remote_pattern.base {
                                    Self::validate_dunder(base, DunderRole::Export, item.range)?;
                                }

                                route_patterns.push(UnlinkedRoutePatternExport {
                                    path: reexport_decl.path.clone(),
                                    remote: remote_pattern,
                                    public_base: item.alias.as_ref().map(|a| a.name.clone().into_boxed_str()),
                                    range: item.range,
                                });
                            }
                        }
                    }
                    imports.push(ImportSurface::ReExport(reexport_decl.clone()));
                }
                DependencyDecl::Expose(expose_decl) => {
                    if !kind.is_package_like() {
                        return Err(InterfaceError::ExposeOutsidePackage(expose_decl.range));
                    }
                    let comp = ModuleComponent::from_identifier(&expose_decl.child.name)
                        .map_err(|_| InterfaceError::InvalidExposeTarget(expose_decl.child.name.clone(), expose_decl.range))?;
                    exposed_children.insert(comp);
                }
            }
        }

        // ─────────────────────────────────────────────────────────────────
        // Local route catalog (for Pass 3 validation and expansion)
        // ─────────────────────────────────────────────────────────────────
        let mut catalog: BTreeMap<Selector, UnlinkedModuleRouteTarget> = BTreeMap::new();

        // 1. Declarations (Getter, and Setter for mutable runtime bindings)
        for (name, decl) in &declarations {
            if let Ok(getter) = Selector::getter(name) {
                catalog.insert(
                    getter,
                    UnlinkedModuleRouteTarget::LocalBinding {
                        name: name.clone().into_boxed_str(),
                        semantics: decl.semantics,
                        access: ModuleBindingAccess::Get,
                    },
                );
            }
            if matches!(decl.semantics, ModuleBindingSemantics::Runtime { mutable: true }) {
                if let Ok(setter) = Selector::setter(name) {
                    catalog.insert(
                        setter,
                        UnlinkedModuleRouteTarget::LocalBinding {
                            name: name.clone().into_boxed_str(),
                            semantics: decl.semantics,
                            access: ModuleBindingAccess::Set,
                        },
                    );
                }
            }
        }

        // 2. Authored functions
        for (selector, _) in &authored_functions {
            catalog.insert(
                selector.clone(),
                UnlinkedModuleRouteTarget::LocalFunction {
                    selector: selector.clone(),
                },
            );
        }

        // 3. Imported local names (available for re-export in Pass 3)
        for import in &imports {
            match import {
                ImportSurface::Module(decl) => {
                    let local_name = if let Some(alias) = &decl.alias {
                        alias.name.clone()
                    } else if decl.path.segments.is_empty() {
                        match &decl.path.root {
                            telos_ast::ast::ImportRoot::Absolute(seg) => seg.name.clone(),
                            telos_ast::ast::ImportRoot::Relative { .. } => continue,
                        }
                    } else {
                        decl.path.segments.last().unwrap().name.clone()
                    };
                    if let Ok(getter) = Selector::getter(&local_name) {
                        catalog.insert(
                            getter.clone(),
                            UnlinkedModuleRouteTarget::ImportedLocal {
                                local: local_name.into_boxed_str(),
                                local_selector: getter,
                            },
                        );
                    }
                }
                ImportSurface::Selective(decl) => {
                    for item in &decl.items {
                        let local_base = if let Some(alias) = &item.alias {
                            alias.name.clone()
                        } else {
                            item.name.clone()
                        };
                        if let Ok(NormalizedSelectorSpec::Exact(remote_selector)) = item.selector.normalize() {
                            let local_selector = if let Some(alias) = &item.alias {
                                rebase_selector(&remote_selector, &alias.name).unwrap_or(remote_selector)
                            } else {
                                remote_selector
                            };
                            catalog.insert(
                                local_selector.clone(),
                                UnlinkedModuleRouteTarget::ImportedLocal {
                                    local: local_base.into_boxed_str(),
                                    local_selector,
                                },
                            );
                        }
                    }
                }
                ImportSurface::ReExport(decl) => {
                    for item in &decl.items {
                        let local_base = item.local_or_remote_name.clone();
                        if let Ok(NormalizedSelectorSpec::Exact(remote_selector)) = item.selector.normalize() {
                            catalog.insert(
                                remote_selector.clone(),
                                UnlinkedModuleRouteTarget::ImportedLocal {
                                    local: local_base.into_boxed_str(),
                                    local_selector: remote_selector,
                                },
                            );
                        }
                    }
                }
            }
        }

        // ─────────────────────────────────────────────────────────────────
        // Pass 3: Validate body export statements against unified namespace
        // ─────────────────────────────────────────────────────────────────
        for stmt in &program.statements {
            if let Statement::Export(export_decl) = stmt {
                for item in &export_decl.items {
                    let internal = &item.local_or_remote_name;
                    if !namespace.contains_key(internal) && !authored_functions.iter().any(|(_, name)| name == internal) {
                        return Err(InterfaceError::UnknownExport {
                            name: internal.clone(),
                            range: item.range,
                        });
                    }

                    let normalized = item.selector.normalize().map_err(|_| InterfaceError::InvalidExportSelector {
                        name: internal.clone(),
                        range: item.selector.range(),
                    })?;

                    match normalized {
                        NormalizedSelectorSpec::Exact(exact_selector) => {
                            let target = catalog.get(&exact_selector).ok_or_else(|| InterfaceError::MissingExportSelector {
                                name: internal.clone(),
                                selector: exact_selector.encode(),
                                range: item.range,
                            })?.clone();

                            let public_selector = if let Some(alias) = &item.alias {
                                rebase_selector(&exact_selector, &alias.name).map_err(|e| match e {
                                    SelectorError::SubscriptAliasUnsupported => InterfaceError::ExportAliasOnSubscript { range: item.range },
                                    _ => InterfaceError::InvalidExportSelector { name: alias.name.clone(), range: item.range },
                                })?
                            } else {
                                exact_selector
                            };

                            if let SelectorBase::Named(ref base) = public_selector.base {
                                Self::validate_dunder(base, DunderRole::Export, item.range)?;
                            }

                            if routes.contains_key(&public_selector) {
                                return Err(InterfaceError::DuplicateExportRoute {
                                    selector: public_selector.encode(),
                                    range: item.range,
                                });
                            }

                            routes.insert(
                                public_selector.clone(),
                                UnlinkedModuleRoute {
                                    public_selector,
                                    target,
                                    range: item.range,
                                },
                            );
                        }
                        NormalizedSelectorSpec::Pattern(pattern) => {
                            let mut matches = Vec::new();
                            for (cat_sel, cat_target) in &catalog {
                                if let SelectorBase::Named(ref base) = cat_sel.base {
                                    if base == internal && pattern.matches(cat_sel) {
                                        matches.push((cat_sel.clone(), cat_target.clone()));
                                    }
                                }
                            }

                            if matches.is_empty() {
                                return Err(InterfaceError::EmptyExportPattern {
                                    name: internal.clone(),
                                    pattern: pattern.encode(),
                                    range: item.range,
                                });
                            }

                            for (matched_sel, target) in matches {
                                let public_selector = if let Some(alias) = &item.alias {
                                    rebase_selector(&matched_sel, &alias.name).map_err(|e| match e {
                                        SelectorError::SubscriptAliasUnsupported => InterfaceError::ExportAliasOnSubscript { range: item.range },
                                        _ => InterfaceError::InvalidExportSelector { name: alias.name.clone(), range: item.range },
                                    })?
                                } else {
                                    matched_sel
                                };

                                if let SelectorBase::Named(ref base) = public_selector.base {
                                    Self::validate_dunder(base, DunderRole::Export, item.range)?;
                                }

                                if routes.contains_key(&public_selector) {
                                    return Err(InterfaceError::DuplicateExportRoute {
                                        selector: public_selector.encode(),
                                        range: item.range,
                                    });
                                }

                                routes.insert(
                                    public_selector.clone(),
                                    UnlinkedModuleRoute {
                                        public_selector,
                                        target,
                                        range: item.range,
                                    },
                                );
                            }
                        }
                    }
                }
            }
        }

        Ok(UnlinkedModuleInterface {
            id,
            kind,
            declarations: declarations.into(),
            routes: routes.into(),
            route_patterns,
            imports,
            exposed_children: exposed_children.into(),
            metadata,
        })
    }

    fn collect_inline_binding_routes(
        name: &str,
        semantics: ModuleBindingSemantics,
        range: SourceRange,
        routes: &mut BTreeMap<Selector, UnlinkedModuleRoute>,
    ) -> Result<(), InterfaceError> {
        Self::validate_dunder(name, DunderRole::Export, range)?;
        let getter = Selector::getter(name).map_err(|_| InterfaceError::InvalidExportSelector {
            name: name.to_string(),
            range,
        })?;
        if routes.contains_key(&getter) {
            return Err(InterfaceError::DuplicateExportRoute {
                selector: getter.encode(),
                range,
            });
        }
        routes.insert(
            getter.clone(),
            UnlinkedModuleRoute {
                public_selector: getter,
                target: UnlinkedModuleRouteTarget::LocalBinding {
                    name: name.to_string().into_boxed_str(),
                    semantics,
                    access: ModuleBindingAccess::Get,
                },
                range,
            },
        );

        if matches!(semantics, ModuleBindingSemantics::Runtime { mutable: true }) {
            let setter = Selector::setter(name).expect("validated binding name");
            if routes.contains_key(&setter) {
                return Err(InterfaceError::DuplicateExportRoute {
                    selector: setter.encode(),
                    range,
                });
            }
            routes.insert(
                setter.clone(),
                UnlinkedModuleRoute {
                    public_selector: setter,
                    target: UnlinkedModuleRouteTarget::LocalBinding {
                        name: name.to_string().into_boxed_str(),
                        semantics,
                        access: ModuleBindingAccess::Set,
                    },
                    range,
                },
            );
        }
        Ok(())
    }

    fn validate_dunder(name: &str, role: DunderRole, range: SourceRange) -> Result<(), InterfaceError> {
        DunderPolicy::default()
            .validate_user_declaration(name, role)
            .map_err(|_| InterfaceError::ReservedDunder {
                name: name.to_string(),
                role: match role {
                    DunderRole::Binding => "binding",
                    DunderRole::ImportAlias => "import alias",
                    DunderRole::Export => "export",
                    DunderRole::Field => "field",
                    DunderRole::Method => "method",
                    DunderRole::Parameter => "parameter",
                },
                range,
            })
    }

    fn collect_declaration(
        name: &str,
        semantics: ModuleBindingSemantics,
        range: SourceRange,
        namespace: &mut BTreeMap<String, ModuleNamespaceBinding>,
        declarations: &mut BTreeMap<String, DeclarationSurface>,
    ) -> Result<(), InterfaceError> {
        if let Some(existing) = declarations.get(name) {
            return Err(InterfaceError::DuplicateDeclaration {
                name: name.to_string(),
                first_range: existing.range,
                range,
            });
        }

        namespace.insert(name.to_string(), ModuleNamespaceBinding::Declaration { semantics, range });
        declarations.insert(
            name.to_string(),
            DeclarationSurface {
                name: name.to_string(),
                semantics,
                range,
            },
        );
        Ok(())
    }

    fn declare_namespace(
        namespace: &mut BTreeMap<String, ModuleNamespaceBinding>,
        name: String,
        binding: ModuleNamespaceBinding,
    ) -> Result<(), InterfaceError> {
        if let Some(previous) = namespace.get(&name) {
            match (previous, &binding) {
                (
                    ModuleNamespaceBinding::Import { site_range: prev_site, .. },
                    ModuleNamespaceBinding::Import { site_range: new_site, .. },
                ) if prev_site == new_site => {
                    // Idempotent for multiple import capabilities of the same name from the same import declaration
                    return Ok(());
                }
                _ => {
                    let previous_range = match previous {
                        ModuleNamespaceBinding::Declaration { range, .. } | ModuleNamespaceBinding::Import { range, .. } => *range,
                    };
                    let range = match &binding {
                        ModuleNamespaceBinding::Declaration { range, .. } | ModuleNamespaceBinding::Import { range, .. } => *range,
                    };
                    return Err(InterfaceError::DuplicateBinding { name, previous_range, range });
                }
            }
        }
        namespace.insert(name, binding);
        Ok(())
    }

    fn collect_pattern_declarations(
        pattern: &Pattern,
        semantics: ModuleBindingSemantics,
        namespace: &mut BTreeMap<String, ModuleNamespaceBinding>,
        declarations: &mut BTreeMap<String, DeclarationSurface>,
    ) -> Result<(), InterfaceError> {
        match pattern {
            Pattern::Name { name, range } => {
                Self::validate_dunder(name, DunderRole::Binding, *range)?;
                Self::collect_declaration(name, semantics, *range, namespace, declarations)
            }
            Pattern::Tuple { entries, .. } => {
                for entry in entries {
                    let elem = match entry {
                        TuplePatternEntry::Positional { pattern, .. } | TuplePatternEntry::Labeled { pattern, .. } => pattern,
                    };
                    Self::collect_pattern_declarations(elem, semantics, namespace, declarations)?;
                }
                Ok(())
            }
            Pattern::List { elements, rest, .. } => {
                for elem in elements {
                    Self::collect_pattern_declarations(elem, semantics, namespace, declarations)?;
                }
                if let Some(rest) = rest {
                    Self::collect_pattern_declarations(rest, semantics, namespace, declarations)?;
                }
                Ok(())
            }
            Pattern::Wildcard { .. } | Pattern::Char { .. } => Ok(()),
            Pattern::Or { alternatives, .. } => {
                for alt in alternatives {
                    Self::collect_pattern_declarations(alt, semantics, namespace, declarations)?;
                }
                Ok(())
            }
            Pattern::Variant(variant) => {
                match &variant.mode {
                    telos_ast::ast::VariantPatternMode::ExactCall { arguments } => {
                        for argument in arguments {
                            Self::collect_pattern_declarations(&argument.pattern, semantics, namespace, declarations)?;
                        }
                    }
                    telos_ast::ast::VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                        for argument in prefix.iter().chain(suffix.iter()) {
                            Self::collect_pattern_declarations(&argument.pattern, semantics, namespace, declarations)?;
                        }
                    }
                    telos_ast::ast::VariantPatternMode::Singleton | telos_ast::ast::VariantPatternMode::WholeFamily { .. } => {}
                }
                Ok(())
            }
            Pattern::Record { entries, .. } => {
                for entry in entries {
                    Self::collect_pattern_declarations(&entry.pattern, semantics, namespace, declarations)?;
                }
                Ok(())
            }
            Pattern::Map { entries, .. } => {
                for entry in entries {
                    Self::collect_pattern_declarations(&entry.pattern, semantics, namespace, declarations)?;
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::ModulePath;
    use telos_ast::parser::parse;

    #[test]
    fn module_surface_distinguishes_runtime_immutable_mutable_static() {
        let source = r#"
let immutable_val = 1
let mut mutable_val = 2
const static_const = 3
class Foo {}
"#;
        let parsed = parse(source, 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
        let id = ModuleId::universe(ModulePath::root());
        let interface = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program).expect("built interface");

        assert_eq!(
            interface.declarations["immutable_val"].semantics,
            ModuleBindingSemantics::Runtime { mutable: false }
        );
        assert_eq!(
            interface.declarations["mutable_val"].semantics,
            ModuleBindingSemantics::Runtime { mutable: true }
        );
        assert_eq!(interface.declarations["static_const"].semantics, ModuleBindingSemantics::StaticConstant);
        assert_eq!(interface.declarations["Foo"].semantics, ModuleBindingSemantics::Declaration);
    }

    #[test]
    fn field_declaration_not_mislabeled_const() {
        let source = r#"
class Entity {
  _id: Int
  mut _count: Int
}
data Point(x: Int, y: Int)
trait Describable {}
type IntAlias = Int
"#;
        let parsed = parse(source, 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
        let id = ModuleId::universe(ModulePath::root());
        let interface = InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program).expect("built interface");

        // Top level declarations must have Declaration semantics, NOT StaticConstant (or is_const = true)
        assert_eq!(interface.declarations["Entity"].semantics, ModuleBindingSemantics::Declaration);
        assert_eq!(interface.declarations["Point"].semantics, ModuleBindingSemantics::Declaration);
        assert_eq!(interface.declarations["Describable"].semantics, ModuleBindingSemantics::Declaration);
        assert_eq!(interface.declarations["IntAlias"].semantics, ModuleBindingSemantics::Declaration);

        assert!(!interface.declarations["Entity"].is_const());
        assert!(!interface.declarations["Point"].is_const());
    }
}
