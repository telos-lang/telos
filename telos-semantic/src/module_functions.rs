//! Canonical source declarations for receiverless module functions.
//!
//! This table owns selector identity and declaration metadata only. Callable
//! signatures remain exclusively in [`crate::signature::CallableSignatureTable`].

use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{CallableId, DispatchSide, ModuleId, module_behavior_declaration};
use std::collections::{BTreeMap, BTreeSet};
use telos_ast::ast::{
    DependencyDecl, ExportItem, FunctionDef, FunctionSelectorForm, ImportDecl, ImportPath, Pattern, Program, Statement, VariantPatternMode,
};
use telos_common::modifier::ImplementationKind;
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorSlot};

/// One canonical module-function declaration, excluding signature facts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleFunctionDecl {
    /// Canonical declaration owner, exact selector, and instance dispatch side.
    pub callable: CallableId,
    /// Implementation provenance copied from the source declaration.
    pub implementation: ImplementationKind,
    /// Complete source range of the function declaration.
    pub source_range: SourceRange,
    /// Source range of the function's base name.
    pub name_range: SourceRange,
}

/// A deterministic set of exact callable identities sharing one base name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleFunctionFamily {
    callables: Box<[CallableId]>,
}

impl ModuleFunctionFamily {
    /// Returns members in selector order.
    pub fn callables(&self) -> &[CallableId] {
        &self.callables
    }
}

/// Closed per-module index of accepted, non-conflicting function declarations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleFunctionTable {
    module: ModuleId,
    by_selector: BTreeMap<Selector, ModuleFunctionDecl>,
    by_base: BTreeMap<Box<str>, ModuleFunctionFamily>,
}

impl ModuleFunctionTable {
    /// Collects module functions and reports selector or namespace collisions.
    ///
    /// A conflicting selector or base family is omitted entirely, so invalid
    /// source never gains a source-order-selected callable. Unrelated valid
    /// families remain available in the returned table.
    pub fn collect(module: ModuleId, program: &Program) -> ModuleFunctionCollection {
        collect_module_functions(module, program)
    }

    /// Returns the module identity this table belongs to.
    pub fn module(&self) -> &ModuleId {
        &self.module
    }

    /// Returns the declaration for an exact selector, if it is unambiguous.
    pub fn by_selector(&self, selector: &Selector) -> Option<&ModuleFunctionDecl> {
        self.by_selector.get(selector)
    }

    /// Returns the exact callable family for a base name.
    pub fn by_base(&self, base: &str) -> Option<&ModuleFunctionFamily> {
        self.by_base.get(base)
    }

    /// Iterates accepted declarations in deterministic selector order.
    pub fn iter(&self) -> impl Iterator<Item = (&Selector, &ModuleFunctionDecl)> {
        self.by_selector.iter()
    }

    /// Number of accepted, non-conflicting declarations.
    pub fn len(&self) -> usize {
        self.by_selector.len()
    }

    /// Whether this module has no accepted function declarations.
    pub fn is_empty(&self) -> bool {
        self.by_selector.is_empty()
    }
}

/// Table and diagnostics produced by deterministic source declaration collection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleFunctionCollection {
    /// Accepted exact selector and family rows.
    pub table: ModuleFunctionTable,
    /// Typed diagnostics for declarations excluded from the table.
    pub diagnostics: Vec<SemanticDiagnostic>,
}

/// Constructs the exact selector authored by a module function.
pub fn selector_for_function(function: &FunctionDef) -> Option<Selector> {
    match function.selector_form {
        FunctionSelectorForm::Getter => Selector::getter(&function.method.name).ok(),
        FunctionSelectorForm::Method => {
            let slots = function
                .method
                .params
                .iter()
                .filter(|parameter| parameter.rest_mode == telos_ast::ast::RestMode::None)
                .map(|parameter| match parameter.label.as_deref() {
                    Some("_") | None => SelectorSlot::Positional,
                    Some(label) => SelectorSlot::Label(label.to_owned()),
                })
                .collect::<Vec<_>>();
            Selector::method(&function.method.name, slots).ok()
        }
    }
}

/// Constructs the canonical receiverless callable identity for one function.
pub fn callable_id_for_function(module: ModuleId, function: &FunctionDef) -> Option<CallableId> {
    let selector = selector_for_function(function)?;
    Some(CallableId::new(module_behavior_declaration(module), selector, DispatchSide::Instance))
}

fn collect_module_functions(module: ModuleId, program: &Program) -> ModuleFunctionCollection {
    let mut diagnostics = Vec::new();
    let occupied_names = other_module_bindings(program);
    let mut first_by_selector = BTreeMap::<Selector, ModuleFunctionDecl>::new();
    let mut duplicate_selectors = BTreeSet::<Selector>::new();
    let mut function_sources = Vec::<(Selector, ModuleFunctionDecl)>::new();

    for statement in &program.statements {
        let Statement::Function(function) = statement else { continue };
        let Some(callable) = callable_id_for_function(module.clone(), function) else {
            diagnostics.push(SemanticDiagnostic::error_in(
                module.clone(),
                DiagnosticCode::AnalysisBlocked,
                "module function selector could not be formed from its parsed declaration",
                function.fn_range,
            ));
            continue;
        };
        let selector = callable.selector.clone();
        let declaration = ModuleFunctionDecl {
            callable,
            implementation: function.method.implementation,
            source_range: function.method.range,
            name_range: function.method.name_range,
        };
        if let Some(previous) = first_by_selector.get(&selector) {
            duplicate_selectors.insert(selector.clone());
            diagnostics.push(
                SemanticDiagnostic::error_in(
                    module.clone(),
                    DiagnosticCode::DeclarationDuplicateSelector,
                    format!("module function selector `{}` is declared more than once", selector.encode()),
                    declaration.name_range,
                )
                .with_label(previous.name_range, "the first declaration with this selector is here"),
            );
        } else {
            first_by_selector.insert(selector.clone(), declaration.clone());
        }
        function_sources.push((selector, declaration));
    }

    let mut conflicting_bases = BTreeSet::<Box<str>>::new();
    for (selector, declaration) in &function_sources {
        let Some(base) = selector_base(selector) else { continue };
        let Some(binding_range) = occupied_names.get(base) else { continue };
        conflicting_bases.insert(base.into());
        diagnostics.push(
            SemanticDiagnostic::error_in(
                module.clone(),
                DiagnosticCode::DeclarationDuplicateName,
                format!("module function family `{base}` conflicts with another module binding of that name"),
                declaration.name_range,
            )
            .with_label(*binding_range, "the conflicting module binding is declared here"),
        );
    }

    let mut by_selector = BTreeMap::new();
    for (selector, declaration) in first_by_selector {
        if duplicate_selectors.contains(&selector) || selector_base(&selector).is_some_and(|base| conflicting_bases.contains(base)) {
            continue;
        }
        by_selector.insert(selector, declaration);
    }

    let mut by_base_members = BTreeMap::<Box<str>, Vec<CallableId>>::new();
    for (selector, declaration) in &by_selector {
        let Some(base) = selector_base(selector) else { continue };
        by_base_members.entry(base.into()).or_default().push(declaration.callable.clone());
    }
    let by_base = by_base_members
        .into_iter()
        .map(|(base, callables)| (base, ModuleFunctionFamily { callables: callables.into_boxed_slice() }))
        .collect();

    ModuleFunctionCollection {
        table: ModuleFunctionTable { module, by_selector, by_base },
        diagnostics,
    }
}

#[allow(deprecated)] // Legacy `TypeAlias` AST nodes still denote module bindings.
fn other_module_bindings(program: &Program) -> BTreeMap<String, SourceRange> {
    let mut names = BTreeMap::new();
    for statement in &program.statements {
        match statement {
            Statement::Class(definition) => add_binding(&mut names, &definition.name, definition.name_range),
            Statement::Data(definition) => add_binding(&mut names, &definition.name, definition.name_range),
            Statement::Trait(definition) => add_binding(&mut names, &definition.name, definition.name_range),
            Statement::TypeAlias(definition) | Statement::TypeDefinition(definition) => {
                add_binding(&mut names, &definition.name, definition.name_range)
            }
            Statement::Let(binding) => collect_pattern_bindings(&binding.pattern, &mut names),
            _ => {}
        }
    }
    for dependency in &program.preamble.dependencies {
        match dependency {
            DependencyDecl::Import(ImportDecl::Module(import)) => {
                if let Some((name, range)) = module_import_binding(&import.path, import.alias.as_ref()) {
                    add_binding(&mut names, &name, range);
                }
            }
            DependencyDecl::Import(ImportDecl::Selective(import)) => {
                for item in &import.items {
                    let (name, range) = item
                        .alias
                        .as_ref()
                        .map(|alias| (alias.name.as_str(), alias.range))
                        .unwrap_or((item.name.as_str(), item.name_range));
                    add_binding(&mut names, name, range);
                }
            }
            DependencyDecl::ReExport(reexport) => {
                for item in &reexport.items {
                    add_export_binding(&mut names, item);
                }
            }
            DependencyDecl::Expose(_) => {}
        }
    }
    names
}

fn module_import_binding(path: &ImportPath, alias: Option<&telos_ast::ast::ImportAlias>) -> Option<(String, SourceRange)> {
    if let Some(alias) = alias {
        return Some((alias.name.clone(), alias.range));
    }
    if let Some(segment) = path.segments.last() {
        return Some((segment.name.clone(), segment.range));
    }
    match &path.root {
        telos_ast::ast::ImportRoot::Absolute(segment) => Some((segment.name.clone(), segment.range)),
        telos_ast::ast::ImportRoot::Relative { .. } => None,
    }
}

fn selector_base(selector: &Selector) -> Option<&str> {
    match &selector.base {
        SelectorBase::Named(name) => Some(name),
        SelectorBase::Subscript => None,
    }
}

fn add_export_binding(names: &mut BTreeMap<String, SourceRange>, item: &ExportItem) {
    // A re-export creates a local binding for the selected source name; the
    // optional export alias changes only the external name.
    add_binding(names, &item.local_or_remote_name, item.name_range);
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
    use telos_common::selector::SelectorKind;

    fn test_module() -> ModuleId {
        ModuleId::universe_root()
    }

    fn collect(source: &str) -> ModuleFunctionCollection {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        ModuleFunctionTable::collect(test_module(), &parsed.program)
    }

    #[test]
    fn getter_and_zero_argument_method_have_distinct_canonical_callables() {
        let collection = collect("fn pi -> Int = 1\nfn pi() -> Int = 2\n");
        assert!(collection.diagnostics.is_empty());
        let getter = Selector::getter("pi").unwrap();
        let method = Selector::method("pi", []).unwrap();
        assert_eq!(getter.kind, SelectorKind::Getter);
        assert_eq!(method.kind, SelectorKind::Method);
        assert_ne!(collection.table.by_selector(&getter).unwrap().callable, collection.table.by_selector(&method).unwrap().callable);
    }

    #[test]
    fn overloads_share_a_base_family_but_keep_exact_selector_identity() {
        let collection = collect("fn parse(_ text: Int) -> Int = text\nfn parse(_ text: Int, mode: Bool) -> Int = text\n");
        assert!(collection.diagnostics.is_empty());
        let family = collection.table.by_base("parse").expect("function family");
        assert_eq!(family.callables().len(), 2);
        assert_ne!(family.callables()[0].selector, family.callables()[1].selector);
        assert_eq!(collection.table.len(), 2);
    }

    #[test]
    fn duplicate_exact_selector_is_diagnosed_and_neither_candidate_is_selected() {
        let collection = collect("fn parse(_ value: Int) -> Int = value\nfn parse(_ value: Text) -> Text = value\nfn pi -> Int = 1\n");
        assert_eq!(collection.diagnostics.len(), 1);
        assert_eq!(collection.diagnostics[0].code, DiagnosticCode::DeclarationDuplicateSelector);
        assert!(collection.table.by_base("parse").is_none());
        assert!(collection.table.by_base("pi").is_some());
    }

    #[test]
    fn function_family_binding_collision_is_diagnosed_without_dropping_other_families() {
        let collection = collect("fn parse(_ value: Int) -> Int = value\nfn parse(_ value: Text, mode: Bool) -> Text = value\nlet parse = 1\nfn pi -> Int = 1\n");
        assert_eq!(collection.diagnostics.len(), 2);
        assert!(collection
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code == DiagnosticCode::DeclarationDuplicateName));
        assert!(collection.table.by_base("parse").is_none());
        assert!(collection.table.by_base("pi").is_some());
    }

    #[test]
    fn collision_label_uses_the_earliest_source_binding_even_when_it_is_imported() {
        let parsed = telos_ast::parse("from .math import parse\nfn parse(_ value: Int) -> Int = value\n", 0);
        assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
        let collection = ModuleFunctionTable::collect(test_module(), &parsed.program);
        let diagnostic = collection
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == DiagnosticCode::DeclarationDuplicateName)
            .expect("imported base-name collision diagnostic");
        assert!(diagnostic.labels[0].range.start < diagnostic.primary_range.start);
    }

    #[test]
    fn implementation_const_and_generic_contract_do_not_change_callable_identity() {
        let telos = collect("fn convert<T>(_ value: T) -> T = value\n");
        let native = collect("const native fn convert(_ value: Text) -> Text\n");
        let selector = Selector::method("convert", [SelectorSlot::Positional]).unwrap();
        let telos_decl = telos.table.by_selector(&selector).unwrap();
        let native_decl = native.table.by_selector(&selector).unwrap();
        assert_eq!(telos_decl.callable, native_decl.callable);
        assert_ne!(telos_decl.implementation, native_decl.implementation);
    }
}
