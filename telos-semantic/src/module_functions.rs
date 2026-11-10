//! Canonical source declarations and behavior routes for module holders.
//!
//! This table owns selector identity and declaration metadata only. Callable
//! signatures remain exclusively in [`crate::signature::CallableSignatureTable`].

use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{CallableId, DeclarationId, DispatchSide, ModuleId, module_behavior_declaration};
use std::collections::{BTreeMap, BTreeSet};
use telos_ast::ast::{FunctionDef, Pattern, Program, Statement, VariantPatternMode};
pub use telos_ast::ast::selector_for_function;
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase};

/// Target resolved by a module behavior route.
#[derive(Clone, Debug, Eq, PartialEq)]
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
}

impl ModuleBehaviorRoute {
    /// Returns the callable identity if this route targets a function.
    pub fn callable(&self) -> Option<&CallableId> {
        match &self.target {
            ModuleBehaviorTarget::Callable(c) => Some(c),
            _ => None,
        }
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
    let selector = selector_for_function(function)?;
    Some(CallableId::new(module_behavior_declaration(module), selector, DispatchSide::Instance))
}

fn collect_module_behavior(module: ModuleId, program: &Program) -> ModuleBehaviorCollection {
    let mut routes = BTreeMap::<Selector, ModuleBehaviorRoute>::new();
    let mut duplicate_selectors = BTreeSet::<Selector>::new();
    let mut diagnostics = Vec::new();

    for statement in &program.statements {
        match statement {
            Statement::Class(class_def) => {
                if let Ok(selector) = Selector::getter(&class_def.name) {
                    let declaration = crate::identity::DeclarationId::new(
                        module.clone(),
                        class_def.name.clone().into(),
                    );
                    let symbol = telos_modules::SymbolId {
                        module: module.clone(),
                        name: class_def.name.clone().into_boxed_str(),
                    };
                    insert_route(
                        &module,
                        &mut routes,
                        &mut duplicate_selectors,
                        &mut diagnostics,
                        selector,
                        ModuleBehaviorTarget::DeclarationGetter { declaration, symbol },
                        class_def.name_range,
                        class_def.range,
                    );
                }
            }
            Statement::Data(data_def) => {
                if !data_def.domain_facade {
                    if let Ok(selector) = Selector::getter(&data_def.name) {
                        let declaration = crate::identity::DeclarationId::new(
                            module.clone(),
                            data_def.name.clone().into(),
                        );
                        let symbol = telos_modules::SymbolId {
                            module: module.clone(),
                            name: data_def.name.clone().into_boxed_str(),
                        };
                        insert_route(
                            &module,
                            &mut routes,
                            &mut duplicate_selectors,
                            &mut diagnostics,
                            selector,
                            ModuleBehaviorTarget::DeclarationGetter { declaration, symbol },
                            data_def.name_range,
                            data_def.range,
                        );
                    }
                }
            }
            Statement::Let(binding) => {
                let mut names = BTreeMap::new();
                collect_pattern_bindings(&binding.pattern, &mut names);
                for (name, range) in names {
                    let symbol = telos_modules::SymbolId {
                        module: module.clone(),
                        name: name.clone().into_boxed_str(),
                    };
                    let getter_target = if binding.kind == telos_ast::ast::BindingKind::Const {
                        ModuleBehaviorTarget::StaticConstantGetter {
                            id: crate::static_constant::StaticConstantId::new(
                                module.clone(),
                                name.clone(),
                            ),
                        }
                    } else {
                        ModuleBehaviorTarget::BindingGetter {
                            symbol: symbol.clone(),
                        }
                    };
                    if let Ok(selector) = Selector::getter(&name) {
                        insert_route(
                            &module,
                            &mut routes,
                            &mut duplicate_selectors,
                            &mut diagnostics,
                            selector,
                            getter_target,
                            range,
                            binding.range,
                        );
                    }
                    if binding.kind == telos_ast::ast::BindingKind::LetMut {
                        if let Ok(selector) = Selector::setter(&name) {
                            insert_route(
                                &module,
                                &mut routes,
                                &mut duplicate_selectors,
                                &mut diagnostics,
                                selector,
                                ModuleBehaviorTarget::BindingSetter { symbol },
                                range,
                                binding.range,
                            );
                        }
                    }
                }
            }
            Statement::Function(function) => {
                let Some(callable) = callable_id_for_function(module.clone(), function) else {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        module.clone(),
                        DiagnosticCode::AnalysisBlocked,
                        "module function selector could not be formed from its parsed declaration",
                        function.fn_range,
                    ));
                    continue;
                };
                insert_route(
                    &module,
                    &mut routes,
                    &mut duplicate_selectors,
                    &mut diagnostics,
                    callable.selector.clone(),
                    ModuleBehaviorTarget::Callable(callable),
                    function.behavior.name_range(),
                    function.behavior.range(),
                );
            }
            _ => {}
        }
    }

    let mut by_selector = BTreeMap::new();
    for (selector, route) in routes {
        if duplicate_selectors.contains(&selector) {
            continue;
        }
        by_selector.insert(selector, route);
    }

    let mut by_base_members = BTreeMap::<SelectorBase, Vec<Selector>>::new();
    for selector in by_selector.keys() {
        by_base_members.entry(selector.base.clone()).or_default().push(selector.clone());
    }
    let by_base = by_base_members
        .into_iter()
        .map(|(base, selectors)| (base, selectors.into_boxed_slice()))
        .collect();

    ModuleBehaviorCollection {
        table: ModuleBehaviorSurface {
            module,
            by_selector,
            by_base,
        },
        diagnostics,
    }
}

fn insert_route(
    module: &ModuleId,
    routes: &mut BTreeMap<Selector, ModuleBehaviorRoute>,
    duplicate_selectors: &mut BTreeSet<Selector>,
    diagnostics: &mut Vec<SemanticDiagnostic>,
    selector: Selector,
    target: ModuleBehaviorTarget,
    name_range: SourceRange,
    source_range: SourceRange,
) {
    let route = ModuleBehaviorRoute {
        selector: selector.clone(),
        target,
        source_range,
        name_range,
    };
    if let Some(previous) = routes.get(&selector) {
        duplicate_selectors.insert(selector.clone());
        diagnostics.push(
            SemanticDiagnostic::error_in(
                module.clone(),
                DiagnosticCode::DeclarationDuplicateSelector,
                format!("module behavior selector `{}` is declared more than once", selector.encode()),
                name_range,
            )
            .with_label(previous.name_range, "the first declaration of this exact selector is here"),
        );
        return;
    }
    routes.insert(selector, route);
}

fn add_binding(names: &mut BTreeMap<String, SourceRange>, name: &str, range: SourceRange) {
    names
        .entry(name.to_owned())
        .and_modify(|existing| {
            if range.start < existing.start {
                *existing = range;
            }
        })
        .or_insert(range);
}

fn collect_pattern_bindings(pattern: &Pattern, names: &mut BTreeMap<String, SourceRange>) {
    match pattern {
        Pattern::Name { name, range } => add_binding(names, name, *range),
        Pattern::Tuple { entries, .. } => {
            for entry in entries {
                let child = match entry {
                    telos_ast::ast::TuplePatternEntry::Positional { pattern, .. }
                    | telos_ast::ast::TuplePatternEntry::Labeled { pattern, .. } => pattern,
                };
                collect_pattern_bindings(child, names);
            }
        }
        Pattern::List { elements, rest, .. } => {
            for element in elements {
                collect_pattern_bindings(element, names);
            }
            if let Some(rest) = rest {
                collect_pattern_bindings(rest, names);
            }
        }
        Pattern::Or { alternatives, .. } => {
            for alternative in alternatives {
                collect_pattern_bindings(alternative, names);
            }
        }
        Pattern::Variant(variant) => match &variant.mode {
            VariantPatternMode::ExactCall { arguments } => {
                for argument in arguments {
                    collect_pattern_bindings(&argument.pattern, names);
                }
            }
            VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                for argument in prefix.iter().chain(suffix.iter()) {
                    collect_pattern_bindings(&argument.pattern, names);
                }
            }
            VariantPatternMode::Singleton | VariantPatternMode::WholeFamily { .. } => {}
        },
        Pattern::Record { entries, rest, .. } => {
            for entry in entries {
                collect_pattern_bindings(&entry.pattern, names);
            }
            if let Some(rest) = rest {
                collect_pattern_bindings(rest, names);
            }
        }
        Pattern::Map { entries, .. } => {
            for entry in entries {
                collect_pattern_bindings(&entry.pattern, names);
            }
        }
        Pattern::Wildcard { .. } | Pattern::Char { .. } => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn duplicate_exact_selector_is_diagnosed_and_neither_candidate_is_selected() {
        let collection = collect("fn parse(_ value: Int) -> Int = value\nfn parse(_ value: Text) -> Text = value\nfn pi -> Int = 1\n");
        assert_eq!(collection.diagnostics.len(), 1);
        assert_eq!(collection.diagnostics[0].code, DiagnosticCode::DeclarationDuplicateSelector);
        assert!(collection.table.by_named_base("parse").is_none());
        assert!(collection.table.by_named_base("pi").is_some());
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
        assert!(matches!(collection.table.by_selector(&getter).unwrap().target, ModuleBehaviorTarget::BindingGetter { .. }));
        assert!(matches!(collection.table.by_selector(&setter).unwrap().target, ModuleBehaviorTarget::BindingSetter { .. }));
    }
}
