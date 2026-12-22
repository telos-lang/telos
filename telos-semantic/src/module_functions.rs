//! Canonical source declarations and behavior routes for module holders.
//!
//! This table owns selector identity and declaration metadata only. Callable
//! signatures remain exclusively in [`crate::signature::CallableSignatureTable`].

use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{CallableId, DeclarationId, DispatchSide, ModuleId, module_behavior_declaration};
use std::collections::BTreeMap;
pub use telos_ast::ast::selector_for_function;
use telos_ast::ast::{FunctionDef, Program};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase};

/// Target resolved by a module behavior route.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ModuleBehaviorTarget {
    Callable(CallableId),
    DeclarationGetter {
        declaration: DeclarationId,
        symbol: telos_modules::SymbolId,
    },
    BindingGetter {
        symbol: telos_modules::SymbolId,
    },
    BindingSetter {
        symbol: telos_modules::SymbolId,
    },
    StaticConstantGetter {
        id: crate::static_constant::StaticConstantId,
    },
}

/// One route in the module's behavior surface.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleBehaviorRoute {
    pub selector: Selector,
    pub target: ModuleBehaviorTarget,
    pub source_range: SourceRange,
    pub name_range: SourceRange,
    /// Number of source callables contributing to this entry.
    ///
    /// A function entry has one or more typed route candidates; every other
    /// target has exactly one. The count is part of the route fact, so a
    /// consumer of the entry is invalidated when an arm is added or removed
    /// (TD-QUERY-NEGATIVE).
    pub arm_count: u32,
}

impl ModuleBehaviorRoute {
    /// Returns the callable identity if this route targets a function.
    pub fn callable(&self) -> Option<&CallableId> {
        match &self.target {
            ModuleBehaviorTarget::Callable(c) => Some(c),
            _ => None,
        }
    }

    /// Whether two observations denote the same semantic route.
    ///
    /// Source/name ranges are provenance and deliberately excluded: moving a
    /// declaration refreshes the route product so diagnostics keep fresh spans,
    /// but must not invalidate consumers when selector, target, and typed-arm
    /// cardinality are unchanged.
    pub fn semantically_eq(&self, other: &Self) -> bool {
        self.selector == other.selector && self.target == other.target && self.arm_count == other.arm_count
    }
}

/// Legacy alias for compatibility.
pub type ModuleFunctionDecl = ModuleBehaviorRoute;

/// Legacy family alias for compatibility.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleFunctionFamily {
    callables: Box<[CallableId]>,
}

impl ModuleFunctionFamily {
    pub fn callables(&self) -> &[CallableId] {
        &self.callables
    }
}

/// Unified internal module behavior surface.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleBehaviorSurface {
    module: ModuleId,
    by_selector: BTreeMap<Selector, ModuleBehaviorRoute>,
    by_base: BTreeMap<SelectorBase, Box<[Selector]>>,
}

impl ModuleBehaviorSurface {
    /// Collects the module behavior surface from source statements.
    pub fn collect(module: ModuleId, program: &Program) -> ModuleBehaviorCollection {
        collect_module_behavior(module, program)
    }

    /// Returns the module identity this table belongs to.
    pub fn module(&self) -> &ModuleId {
        &self.module
    }

    /// Returns the route for an exact selector, if unambiguous.
    pub fn by_selector(&self, selector: &Selector) -> Option<&ModuleBehaviorRoute> {
        self.by_selector.get(selector)
    }

    /// Returns all selectors sharing a selector base.
    pub fn by_base(&self, base: &SelectorBase) -> Option<&[Selector]> {
        self.by_base.get(base).map(|s| &**s)
    }

    /// Returns all selectors sharing a named base.
    pub fn by_named_base(&self, base: &str) -> Option<&[Selector]> {
        self.by_base(&SelectorBase::Named(base.into()))
    }

    /// Legacy family lookup helper.
    pub fn family_by_base(&self, base: &str) -> Option<ModuleFunctionFamily> {
        let selectors = self.by_named_base(base)?;
        let mut callables = Vec::new();
        for selector in selectors {
            if let Some(route) = self.by_selector(selector) {
                if let Some(callable) = route.callable() {
                    callables.push(callable.clone());
                }
            }
        }
        if callables.is_empty() {
            None
        } else {
            Some(ModuleFunctionFamily {
                callables: callables.into_boxed_slice(),
            })
        }
    }

    /// Iterates accepted routes in deterministic selector order.
    pub fn iter(&self) -> impl Iterator<Item = (&Selector, &ModuleBehaviorRoute)> {
        self.by_selector.iter()
    }

    /// Number of accepted, non-conflicting routes.
    pub fn len(&self) -> usize {
        self.by_selector.len()
    }

    /// Whether this module has no accepted routes.
    pub fn is_empty(&self) -> bool {
        self.by_selector.is_empty()
    }
}

/// Legacy aliases.
pub type ModuleFunctionTable = ModuleBehaviorSurface;
pub type ModuleFunctionCollection = ModuleBehaviorCollection;

/// Table and diagnostics produced by deterministic source declaration collection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleBehaviorCollection {
    pub table: ModuleBehaviorSurface,
    pub diagnostics: Vec<SemanticDiagnostic>,
}

/// Constructs the canonical receiverless callable identity for one function.
pub fn callable_id_for_function(module: ModuleId, function: &FunctionDef) -> Option<CallableId> {
    if crate::bottom_intrinsic::BottomIntrinsic::from_name(function.behavior.name()).is_some() {
        return None;
    }
    let selector = selector_for_function(function)?;
    Some(CallableId::new(module_behavior_declaration(module), selector, DispatchSide::Instance))
}

/// Source-callable identity of `function` among the module's statements.
///
/// Repeated module functions with one exact selector are typed route
/// candidates of one module behavior entry: the first keeps the primary local
/// id and later ones receive the next source ordinal (TD-MODULE-BODY). A
/// detached copy of `function` (not an element of `statements`) gets the
/// primary id.
pub fn callable_id_for_function_in(module: ModuleId, statements: &[telos_ast::ast::Statement], function: &FunctionDef) -> Option<CallableId> {
    let base = callable_id_for_function(module.clone(), function)?;
    let mut ordinal = 0u32;
    for statement in statements {
        let telos_ast::ast::Statement::Function(candidate) = statement else {
            continue;
        };
        if std::ptr::eq(candidate, function) {
            return Some(base.with_local(crate::identity::CallableLocalId(ordinal)));
        }
        if callable_id_for_function(module.clone(), candidate).is_some_and(|id| id == base) {
            ordinal += 1;
        }
    }
    Some(base)
}

/// Canonical module function identities in source order, with one base
/// identity formation per function (including repeated exact selectors).
pub(crate) fn callable_ids_for_module_functions<'a>(
    module: &ModuleId,
    statements: &'a [telos_ast::ast::Statement],
) -> impl Iterator<Item = (usize, CallableId)> + 'a {
    let mut seen = BTreeMap::<CallableId, u32>::new();
    let module = module.clone();
    statements.iter().enumerate().filter_map(move |(index, statement)| {
        let telos_ast::ast::Statement::Function(function) = statement else {
            return None;
        };
        let base = callable_id_for_function(module.clone(), function)?;
        let ordinal = seen.entry(base.clone()).or_insert(0);
        let id = base.with_local(crate::identity::CallableLocalId(*ordinal));
        *ordinal += 1;
        Some((index, id))
    })
}

fn collect_module_behavior(module: ModuleId, program: &Program) -> ModuleBehaviorCollection {
    let mut routes = BTreeMap::<Selector, ModuleBehaviorRoute>::new();
    let mut diagnostics = Vec::new();
    let contributions = telos_modules::module_source_contributions(program);
    for (name, range) in &contributions.invalid_functions {
        diagnostics.push(SemanticDiagnostic::error_in(
            module.clone(),
            DiagnosticCode::AnalysisBlocked,
            format!("module function `{name}` selector could not be formed from its parsed declaration"),
            *range,
        ));
    }
    for statement in &program.statements {
        if let telos_ast::ast::Statement::Function(function) = statement {
            let name = function.behavior.name();
            if function.behavior.implementation() == telos_common::modifier::ImplementationKind::Intrinsic
                && !module.project.is_universe()
            {
                diagnostics.push(SemanticDiagnostic::error_in(
                    module.clone(),
                    DiagnosticCode::IntrinsicOutsideUniverse,
                    "intrinsic functions may only be declared inside canonical Universe modules",
                    function.fn_range,
                ));
                continue;
            }
            if let Some(intrinsic) = crate::bottom_intrinsic::BottomIntrinsic::from_name(name) {
                diagnostics.push(SemanticDiagnostic::error_in(
                    module.clone(),
                    DiagnosticCode::BindingRedeclared,
                    format!(
                        "{} is reserved for the intrinsic call and cannot be declared as a module function",
                        intrinsic.name()
                    ),
                    function.behavior.name_range(),
                ));
            }
        }
    }
    for dependency in &program.preamble.dependencies {
        if let telos_ast::ast::DependencyDecl::Import(import_decl) = dependency {
            match import_decl {
                telos_ast::ast::ImportDecl::Module(mod_decl) => {
                    let binding_name = if let Some(alias) = &mod_decl.alias {
                        Some((alias.name.as_str(), alias.range))
                    } else if mod_decl.path.segments.is_empty() {
                        match &mod_decl.path.root {
                            telos_ast::ast::ImportRoot::Absolute(seg) => Some((seg.name.as_str(), seg.range)),
                            telos_ast::ast::ImportRoot::Relative { .. } => None,
                        }
                    } else {
                        mod_decl.path.segments.last().map(|seg| (seg.name.as_str(), seg.range))
                    };
                    if let Some((name, range)) = binding_name
                        && let Some(intrinsic) = crate::bottom_intrinsic::BottomIntrinsic::from_name(name)
                    {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            module.clone(),
                            DiagnosticCode::BindingRedeclared,
                            format!(
                                "{} is reserved for the intrinsic call and cannot be used as an import binding",
                                intrinsic.name()
                            ),
                            range,
                        ));
                    }
                }
                telos_ast::ast::ImportDecl::Selective(sel_decl) => {
                    for item in &sel_decl.items {
                        let (name, range) = if let Some(alias) = &item.alias {
                            (alias.name.as_str(), alias.range)
                        } else {
                            (item.name.as_str(), item.range)
                        };
                        if let Some(intrinsic) = crate::bottom_intrinsic::BottomIntrinsic::from_name(name) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::BindingRedeclared,
                                format!(
                                    "{} is reserved for the intrinsic call and cannot be used as an import binding",
                                    intrinsic.name()
                                ),
                                range,
                            ));
                        }
                    }
                }
            }
        } else if let telos_ast::ast::DependencyDecl::ReExport(reexport_decl) = dependency {
            for item in &reexport_decl.items {
                let (name, range) = if let Some(alias) = &item.alias {
                    (alias.name.as_str(), alias.range)
                } else {
                    (item.local_or_remote_name.as_str(), item.range)
                };
                if let Some(intrinsic) = crate::bottom_intrinsic::BottomIntrinsic::from_name(name) {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        module.clone(),
                        DiagnosticCode::BindingRedeclared,
                        format!("{} is reserved for the intrinsic call and cannot be exported or aliased", intrinsic.name()),
                        range,
                    ));
                }
            }
        }
    }
    for collision in &contributions.collisions {
        diagnostics.push(
            SemanticDiagnostic::error_in(
                module.clone(),
                DiagnosticCode::DeclarationDuplicateSelector,
                format!("module behavior selector `{}` is declared more than once", collision.selector.encode()),
                collision.name_range,
            )
            .with_label(collision.first_name_range, "the first declaration of this exact selector is here"),
        );
    }

    for contribution in contributions.routes() {
        let Some(selector) = contribution.selector.as_ref() else { continue };
        let target = match &contribution.kind {
            telos_modules::ModuleSourceContributionKind::DeclarationGetter { name } => {
                let declaration = crate::identity::DeclarationId::new(module.clone(), name.clone());
                let symbol = telos_modules::SymbolId {
                    module: module.clone(),
                    name: name.clone(),
                };
                ModuleBehaviorTarget::DeclarationGetter { declaration, symbol }
            }
            telos_modules::ModuleSourceContributionKind::BindingGetter { name, .. } => ModuleBehaviorTarget::BindingGetter {
                symbol: telos_modules::SymbolId {
                    module: module.clone(),
                    name: name.clone(),
                },
            },
            telos_modules::ModuleSourceContributionKind::BindingSetter { name, .. } => ModuleBehaviorTarget::BindingSetter {
                symbol: telos_modules::SymbolId {
                    module: module.clone(),
                    name: name.clone(),
                },
            },
            telos_modules::ModuleSourceContributionKind::StaticConstantGetter { name } => ModuleBehaviorTarget::StaticConstantGetter {
                id: crate::static_constant::StaticConstantId::new(module.clone(), name.to_string()),
            },
            telos_modules::ModuleSourceContributionKind::Function => {
                if matches!(&selector.base, SelectorBase::Named(name) if crate::bottom_intrinsic::BottomIntrinsic::from_name(name).is_some()) {
                    continue;
                }
                ModuleBehaviorTarget::Callable(CallableId::new(
                    module_behavior_declaration(module.clone()),
                    selector.clone(),
                    DispatchSide::Instance,
                ))
            }
            telos_modules::ModuleSourceContributionKind::ChildModuleExposure { .. } => continue,
        };
        let arm_count = match &target {
            ModuleBehaviorTarget::Callable(_) => contributions.callable_candidates(selector).count() as u32,
            _ => 1,
        };
        let route = ModuleBehaviorRoute {
            selector: selector.clone(),
            target,
            source_range: contribution.source_range,
            name_range: contribution.name_range,
            arm_count,
        };
        if let std::collections::btree_map::Entry::Vacant(entry) = routes.entry(selector.clone()) {
            entry.insert(route);
        }
    }

    let mut by_base_members = BTreeMap::<SelectorBase, Vec<Selector>>::new();
    for selector in routes.keys() {
        by_base_members.entry(selector.base.clone()).or_default().push(selector.clone());
    }
    let by_base = by_base_members
        .into_iter()
        .map(|(base, selectors)| (base, selectors.into_boxed_slice()))
        .collect();

    ModuleBehaviorCollection {
        table: ModuleBehaviorSurface {
            module,
            by_selector: routes,
            by_base,
        },
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use telos_common::selector::{SelectorKind, SelectorSlot};

    fn test_module() -> ModuleId {
        ModuleId::universe_root()
    }

    fn collect(source: &str) -> ModuleBehaviorCollection {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        ModuleBehaviorSurface::collect(test_module(), &parsed.program)
    }

    #[test]
    fn route_semantic_identity_ignores_provenance_but_observes_arm_cardinality() {
        let selector = Selector::method("parse", [SelectorSlot::Positional]).unwrap();
        let target = ModuleBehaviorTarget::Callable(CallableId::new(
            module_behavior_declaration(test_module()),
            selector.clone(),
            DispatchSide::Instance,
        ));
        let original = ModuleBehaviorRoute {
            selector: selector.clone(),
            target: target.clone(),
            source_range: SourceRange::new(10, 30),
            name_range: SourceRange::new(13, 18),
            arm_count: 1,
        };
        let moved = ModuleBehaviorRoute {
            selector: selector.clone(),
            target: target.clone(),
            source_range: SourceRange::new(50, 70),
            name_range: SourceRange::new(53, 58),
            arm_count: 1,
        };
        assert!(original.semantically_eq(&moved), "source movement is provenance, not route identity");

        let additional_arm = ModuleBehaviorRoute {
            selector,
            target,
            source_range: moved.source_range,
            name_range: moved.name_range,
            arm_count: 2,
        };
        assert!(
            !original.semantically_eq(&additional_arm),
            "typed-arm cardinality is part of exact route semantics"
        );
    }

    #[test]
    fn getter_and_zero_argument_method_have_distinct_canonical_callables() {
        let collection = collect("fn pi -> Int = 1\nfn pi() -> Int = 2\n");
        assert!(collection.diagnostics.is_empty());
        let getter = Selector::getter("pi").unwrap();
        let method = Selector::method("pi", []).unwrap();
        assert_eq!(getter.kind, SelectorKind::Getter);
        assert_eq!(method.kind, SelectorKind::Method);
        let route_getter = collection.table.by_selector(&getter).unwrap();
        let route_method = collection.table.by_selector(&method).unwrap();
        assert_ne!(route_getter.callable(), route_method.callable());
    }

    #[test]
    fn overloads_share_a_base_family_but_keep_exact_selector_identity() {
        let collection = collect("fn parse(_ text: Int) -> Int = text\nfn parse(_ text: Int, mode: Bool) -> Int = text\n");
        assert!(collection.diagnostics.is_empty());
        let selectors = collection.table.by_named_base("parse").expect("function family");
        assert_eq!(selectors.len(), 2);
        assert_ne!(selectors[0], selectors[1]);
        assert_eq!(collection.table.len(), 2);
    }

    #[test]
    fn repeated_exact_selector_forms_one_typed_route_entry() {
        // Repeated module functions with one exact selector are typed route arms of one
        // module behavior entry (TD-MODULE-BODY), not duplicate declarations. Arm overlap
        // is judged by route analysis; only function/binding collisions are diagnosed here.
        let collection = collect("fn parse(_ value: Int) -> Int = value\nfn parse(_ value: Text) -> Text = value\nfn pi -> Int = 1\n");
        assert!(collection.diagnostics.is_empty(), "{:?}", collection.diagnostics);
        let selector = Selector::method("parse", [SelectorSlot::Positional]).unwrap();
        let route = collection.table.by_selector(&selector).expect("typed route entry");
        assert_eq!(route.arm_count, 2);
        assert_eq!(collection.table.by_named_base("parse").map(|selectors| selectors.len()), Some(1));
        assert!(collection.table.by_named_base("pi").is_some());
    }

    #[test]
    fn repeated_single_arm_functions_do_not_publish_behavior_entries() {
        for (source, selector) in [
            ("fn parse -> Int = 1\nfn parse -> Int = 2\n", Selector::getter("parse").unwrap()),
            ("fn parse() -> Int = 1\nfn parse() -> Int = 2\n", Selector::method("parse", []).unwrap()),
        ] {
            let collection = collect(source);
            assert_eq!(collection.diagnostics.len(), 1);
            assert_eq!(collection.diagnostics[0].code, DiagnosticCode::DeclarationDuplicateSelector);
            assert!(collection.table.by_selector(&selector).is_none());
        }
    }

    #[test]
    fn function_family_and_binding_do_not_collide_when_selectors_differ() {
        let collection = collect("fn parse(_ value: Int) -> Int = value\nlet parse = 1\nfn pi -> Int = 1\n");
        assert!(collection.diagnostics.is_empty());
        let getter = Selector::getter("parse").unwrap();
        let method = Selector::method("parse", [SelectorSlot::Positional]).unwrap();
        assert!(collection.table.by_selector(&getter).is_some());
        assert!(collection.table.by_selector(&method).is_some());
    }

    #[test]
    fn function_and_binding_collide_on_exact_getter_selector() {
        let collection = collect("fn parse -> Int = 1\nlet parse = 1\n");
        assert_eq!(collection.diagnostics.len(), 1);
        assert_eq!(collection.diagnostics[0].code, DiagnosticCode::DeclarationDuplicateSelector);
        let getter = Selector::getter("parse").unwrap();
        assert!(collection.table.by_selector(&getter).is_none());
    }

    #[test]
    fn mutable_let_installs_both_getter_and_setter_routes() {
        let collection = collect("let mut count = 0\n");
        assert!(collection.diagnostics.is_empty());
        let getter = Selector::getter("count").unwrap();
        let setter = Selector::setter("count").unwrap();
        assert!(matches!(
            collection.table.by_selector(&getter).unwrap().target,
            ModuleBehaviorTarget::BindingGetter { .. }
        ));
        assert!(matches!(
            collection.table.by_selector(&setter).unwrap().target,
            ModuleBehaviorTarget::BindingSetter { .. }
        ));
    }

    #[test]
    fn semantic_surface_uses_the_shared_module_source_contribution_set() {
        let source = "expose .child\nclass Foo {}\ndata Point(x: Int, y: Int)\ntrait Render {}\ntype UserId = Int\nlet value = 1\nlet mut count = 0\nconst limit = 42\nfn parse(_ text: Int) -> Int { text }\n";
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let classified = telos_modules::module_source_contributions(&parsed.program);
        let semantic = ModuleBehaviorSurface::collect(test_module(), &parsed.program);

        let classified_selectors = classified
            .routes()
            .map(|contribution| contribution.selector.as_ref().unwrap().clone())
            .collect::<BTreeSet<_>>();
        let semantic_selectors = semantic.table.iter().map(|(selector, _)| selector.clone()).collect::<BTreeSet<_>>();

        assert!(classified.collisions.is_empty());
        assert!(semantic.diagnostics.is_empty());
        assert_eq!(semantic_selectors, classified_selectors);
        assert!(classified.contributions().iter().any(|contribution| {
            matches!(contribution.kind, telos_modules::ModuleSourceContributionKind::ChildModuleExposure { ref name } if name.as_ref() == "child")
                && contribution.selector.is_none()
        }));
    }
}
