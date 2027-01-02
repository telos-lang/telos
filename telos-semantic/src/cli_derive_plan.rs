//! Canonical `CliArguments` derivation planning, validation, and diagnostics (`DRV001`, C7/C8/C10).
//!
//! Single source of truth consumed by:
//! - [`crate::cli_derive`]: ordinary `impl CliArguments for T` AST elaboration,
//! - [`crate::cli_schema`]: source-free `CLI_SCHEMA` artifact projection,
//! - `telos-lsp`: hover, completion, navigation, and live diagnostics.
//!
//! All trait identity resolution uses canonical semantic [`DeclarationId`] rather
//! than syntactic import guessing or leaf-name heuristics.

use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{DeclarationId, ModuleId};
use crate::impls::ConformanceIndex;
use crate::static_constant::{StaticConstantId, StaticConstantTable};
use crate::static_value::{StaticValueData, StaticValueStore};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::{
    AlgebraicCaseSyntax, AlgebraicDef, AlgebraicShapeSyntax, Attribute, BracketLiteralElement, CasePayloadSyntax, DataComponentSyntax, DerivationSyntax, Expr,
    GenericArgumentSyntax, ImplKind, PackItem, ParameterAnnotationSyntax, ParameterDef, Program, Statement, StaticSymbolRef, TypeAnnotation,
    TypeAnnotationExpr, UnaryOp,
};
use telos_common::range::SourceRange;
use telos_modules::identity::{ModulePath, ProjectIdentity};
use telos_modules::interface::UnlinkedModuleInterface;
use telos_modules::linker::{LinkedProgram, LinkedReadSpec, SemanticLinkedProgram, SymbolicImportTarget};
use telos_modules::source::ParsedModuleUnit;

/// Value hint metadata shared by derivation, schema projection, and LSP.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CliValueHintPlan {
    #[default]
    None,
    File,
    Dir,
    Path,
    Command,
}

impl CliValueHintPlan {
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "none" | "" => Some(Self::None),
            "file" => Some(Self::File),
            "dir" | "directory" => Some(Self::Dir),
            "path" => Some(Self::Path),
            "command" | "cmd" => Some(Self::Command),
            _ => None,
        }
    }

    pub fn telos_variant_name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::File => "File",
            Self::Dir => "Dir",
            Self::Path => "Path",
            Self::Command => "Command",
        }
    }
}

/// Deprecation annotation metadata for commands, options, positionals, and aliases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliDeprecationPlan {
    pub message: String,
    pub replacement: Option<String>,
}

/// Alias metadata for options and commands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliAliasPlan {
    pub spelling: String,
    pub hidden: bool,
    pub deprecation: Option<CliDeprecationPlan>,
    pub range: SourceRange,
}

/// Source provenance pointer for static schema inspection and LSP navigation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliSourceRefPlan {
    pub module: String,
    pub declaration: String,
    pub member: Option<String>,
}

/// Literal/expression classification for `@defaultValue(...)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CliDefaultKind {
    String(String),
    Int,
    Float,
    Bool,
    ConstIdent(String),
    OtherExpr,
}

/// Parsed `@defaultValue(...)` payload.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliDefaultExpr {
    pub source_expr: String,
    pub display: String,
    pub kind: CliDefaultKind,
    pub range: SourceRange,
}

/// Canonical field type shape resolved through module imports and Universe prelude.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CliFieldValueType {
    Bool,
    Int,
    Float,
    String,
    OptionOf(Box<CliFieldValueType>),
    ListOf(Box<CliFieldValueType>),
    Nominal { declaration: Option<DeclarationId>, source: String },
    Other(String),
}

impl CliFieldValueType {
    pub fn display_name(&self) -> String {
        match self {
            Self::Bool => "Bool".to_string(),
            Self::Int => "Int".to_string(),
            Self::Float => "Float".to_string(),
            Self::String => "String".to_string(),
            Self::OptionOf(inner) => format!("Option<{}>", inner.display_name()),
            Self::ListOf(inner) => format!("List<{}>", inner.display_name()),
            Self::Nominal { source, .. } => source.clone(),
            Self::Other(s) => s.clone(),
        }
    }

    pub fn telos_source(&self) -> String {
        self.display_name()
    }

    pub fn scalar_inner(&self) -> &CliFieldValueType {
        match self {
            Self::OptionOf(inner) | Self::ListOf(inner) => inner.as_ref(),
            other => other,
        }
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Self::Bool)
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Self::Int)
    }

    pub fn is_option(&self) -> bool {
        matches!(self, Self::OptionOf(_))
    }

    pub fn is_list(&self) -> bool {
        matches!(self, Self::ListOf(_))
    }

    pub fn is_builtin_cli_value(&self) -> bool {
        matches!(self, Self::Bool | Self::Int | Self::Float | Self::String)
    }

    pub fn nominal_declaration(&self) -> Option<&DeclarationId> {
        match self {
            Self::Nominal { declaration, .. } => declaration.as_ref(),
            _ => None,
        }
    }
}

/// Role assigned to a single field in a derived CLI command.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CliFieldRole {
    Flag,
    CountFlag,
    Option,
    Argument,
    Rest,
    Flatten {
        target_decl: Option<DeclarationId>,
        target_type_source: String,
    },
}

/// Validated metadata for one field in a leaf command.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliFieldPlan {
    pub index: u32,
    pub local_name: String,
    pub ctor_label: Option<String>,
    pub range: SourceRange,
    pub name_range: SourceRange,
    pub role: CliFieldRole,
    pub value_type: CliFieldValueType,
    pub long: Option<String>,
    pub short: Option<u8>,
    pub required_attr: bool,
    pub global: bool,
    pub hidden: bool,
    pub value_name: Option<String>,
    pub help: Option<String>,
    pub section: Option<String>,
    pub env_var: Option<String>,
    pub env_delimiter: Option<String>,
    pub default_expr: Option<CliDefaultExpr>,
    pub possible_values: Vec<String>,
    pub value_hint: CliValueHintPlan,
    pub aliases: Vec<CliAliasPlan>,
    pub deprecation: Option<CliDeprecationPlan>,
}

/// Subcommand shape inside a sum `data` CLI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CliSubcommandKind {
    Inline(CliCommandPlan),
    Delegated {
        target_decl: DeclarationId,
        target_type_source: String,
        ctor_label: Option<String>,
        range: SourceRange,
    },
}

/// Validated subcommand variant entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliSubcommandPlan {
    pub case_name: String,
    pub case_range: SourceRange,
    pub name: String,
    pub summary: Option<String>,
    pub long_description: Option<String>,
    pub version: Option<String>,
    pub examples: Vec<String>,
    pub aliases: Vec<CliAliasPlan>,
    pub hidden: bool,
    pub deprecation: Option<CliDeprecationPlan>,
    pub kind: CliSubcommandKind,
}

/// Command shape (leaf or command group).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CliCommandShapePlan {
    Leaf {
        ctor_path: String,
        is_singleton: bool,
        fields: Vec<CliFieldPlan>,
    },
    Group {
        subcommands: Vec<CliSubcommandPlan>,
    },
}

/// Validated plan for a command or subcommand node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliCommandPlan {
    pub name: String,
    pub summary: Option<String>,
    pub long_description: Option<String>,
    pub version: Option<String>,
    pub examples: Vec<String>,
    pub aliases: Vec<CliAliasPlan>,
    pub hidden: bool,
    pub deprecation: Option<CliDeprecationPlan>,
    pub source_ref: CliSourceRefPlan,
    pub shape: CliCommandShapePlan,
}

/// Single validated `deriving CliArguments` plan owned by `SemanticSnapshot`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliDerivationPlan {
    pub declaration: DeclarationId,
    pub module: ModuleId,
    pub type_name: String,
    pub trait_path: String,
    pub cli_root_module: ModuleId,
    pub derivation_range: SourceRange,
    pub root: CliCommandPlan,
    pub valid: bool,
}

/// Output of pre-analysis workspace derivation planning.
#[derive(Clone, Debug, Default)]
pub struct WorkspaceCliDerivationPlans {
    pub plans: BTreeMap<DeclarationId, CliDerivationPlan>,
    pub diagnostics: BTreeMap<ModuleId, Vec<SemanticDiagnostic>>,
}

/// Converts `camelCase` / `PascalCase` / `snake_case` to `kebab-case`.
pub fn to_kebab_case(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 4);
    let mut prev_lower_or_digit = false;
    for ch in input.chars() {
        if ch == '_' {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower_or_digit = false;
        } else if ch.is_ascii_uppercase() {
            if prev_lower_or_digit && !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
            prev_lower_or_digit = false;
        } else {
            out.push(ch);
            prev_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        }
    }
    out
}

/// Converts an identifier to `UPPER-KEBAB-CASE` (default positional metavar).
pub fn to_upper_kebab_case(input: &str) -> String {
    to_kebab_case(input).to_ascii_uppercase()
}

/// Q14 short-option policy: single ASCII alphanumeric byte (`a-z`, `A-Z`, `0-9`),
/// excluding reserved `'h'`. Returns `Err(true)` for reserved `'h'`, `Err(false)`
/// for invalid syntax.
pub fn validate_short_option(raw: &str) -> Result<u8, bool> {
    let bytes = raw.as_bytes();
    if bytes.len() != 1 {
        return Err(false);
    }
    let b = bytes[0];
    if b == b'h' {
        return Err(true);
    }
    if b.is_ascii_alphanumeric() { Ok(b) } else { Err(false) }
}

/// Validates a long option, command, or alias spelling (non-empty, no leading `-`,
/// no `=`, no ASCII whitespace/control characters).
pub fn is_valid_spelling(raw: &str) -> bool {
    !raw.is_empty()
        && !raw.starts_with('-')
        && !raw
            .bytes()
            .any(|b| b == b'=' || b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' || b < 0x20)
}

/// Extracts consecutive `///` doc-comment lines immediately preceding `anchor_start`.
///
/// First paragraph supplies `summary`; remaining paragraphs supply `long_description`.
pub fn extract_doc_comment_help(source_text: &str, anchor_start: usize) -> (Option<String>, Option<String>) {
    if anchor_start == 0 || anchor_start > source_text.len() || !source_text.is_char_boundary(anchor_start) {
        return (None, None);
    }
    let prefix = &source_text[..anchor_start];
    let Some(line_start) = prefix.rfind('\n') else {
        return (None, None);
    };
    if !prefix[line_start..].trim().is_empty() {
        return (None, None);
    }
    let mut cursor = line_start;
    let mut doc_lines = Vec::new();
    loop {
        let before = &source_text[..cursor];
        let prev_start = before.rfind('\n').map(|idx| idx + 1).unwrap_or(0);
        let line = before[prev_start..].trim_end_matches('\r');
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("///") {
            if rest.starts_with('/') {
                break;
            }
            let content = rest.strip_prefix(' ').unwrap_or(rest).trim_end();
            doc_lines.push(content.to_string());
        } else {
            break;
        }
        if prev_start == 0 {
            break;
        }
        cursor = prev_start - 1;
    }
    if doc_lines.is_empty() {
        return (None, None);
    }
    doc_lines.reverse();

    let mut paragraphs: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    for line in doc_lines {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(current.join(" "));
                current.clear();
            }
        } else {
            current.push(line.trim().to_string());
        }
    }
    if !current.is_empty() {
        paragraphs.push(current.join(" "));
    }
    if paragraphs.is_empty() {
        return (None, None);
    }
    let summary = Some(paragraphs[0].clone());
    let long_description = if paragraphs.len() > 1 { Some(paragraphs[1..].join("\n\n")) } else { None };
    (summary, long_description)
}

fn is_builtin_parser_derivation(derivation: &DerivationSyntax) -> bool {
    derivation.target.members.is_empty() && matches!(derivation.target.leaf_name(), "Init" | "Enum" | "Eq" | "Hash" | "Debug")
}

fn format_static_symbol_ref(sym: &StaticSymbolRef) -> String {
    if sym.members.is_empty() {
        sym.root.clone()
    } else {
        let mut s = sym.root.clone();
        for m in &sym.members {
            s.push('.');
            s.push_str(&m.name);
        }
        s
    }
}

fn format_module_path(module: &ModuleId) -> String {
    module.path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join(".")
}

/// Checks whether a canonical [`DeclarationId`] identifies `cli.arguments::CliArguments`.
pub fn is_canonical_cli_arguments_decl(decl: &DeclarationId, linked: &LinkedProgram) -> bool {
    if decl.name.as_ref() != "CliArguments" {
        return false;
    }
    let comps = decl.module.path.components();
    let last_is_arguments = comps.last().is_some_and(|c| c.as_str() == "arguments");
    if !last_is_arguments {
        return false;
    }
    match decl.module.project {
        ProjectIdentity::Resolved(pid) => linked.universe.get_project(pid).is_some_and(|p| p.name.as_str() == "cli"),
        ProjectIdentity::Synthetic(_) => comps.len() >= 2 && comps[comps.len() - 2].as_str() == "cli",
        ProjectIdentity::Universe => false,
    }
}

/// Checks whether a canonical [`DeclarationId`] identifies `cli.value::CliValue`.
pub fn is_canonical_cli_value_decl(decl: &DeclarationId, linked: &LinkedProgram) -> bool {
    if decl.name.as_ref() != "CliValue" {
        return false;
    }
    let comps = decl.module.path.components();
    let last_is_value = comps.last().is_some_and(|c| c.as_str() == "value");
    if !last_is_value {
        return false;
    }
    match decl.module.project {
        ProjectIdentity::Resolved(pid) => linked.universe.get_project(pid).is_some_and(|p| p.name.as_str() == "cli"),
        ProjectIdentity::Synthetic(_) => comps.len() >= 2 && comps[comps.len() - 2].as_str() == "cli",
        ProjectIdentity::Universe => false,
    }
}

/// Resolves the `cli` package root [`ModuleId`] from `cli.arguments::CliArguments`.
pub fn cli_root_for_arguments_decl(decl: &DeclarationId) -> ModuleId {
    let parent = decl.module.path.parent().unwrap_or_else(ModulePath::root);
    ModuleId {
        project: decl.module.project,
        path: parent,
    }
}

/// Context for resolving lexical/imported declarations before full semantic checking.
pub(crate) struct PreSemanticScope<'a> {
    pub(crate) linked: &'a LinkedProgram,
    pub(crate) semantic_linked: Option<&'a SemanticLinkedProgram>,
    pub(crate) sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
    pub(crate) interfaces: &'a BTreeMap<ModuleId, Arc<UnlinkedModuleInterface>>,
}

impl<'a> PreSemanticScope<'a> {
    fn local_decl_exists(&self, module: &ModuleId, name: &str) -> bool {
        let Some(unit) = self.sources.get(module) else {
            return false;
        };
        unit.program.statements.iter().any(|stmt| match stmt {
            Statement::Data(d) => d.name == name,
            Statement::Class(c) => c.name == name,
            Statement::Trait(t) => t.name == name,
            Statement::TypeDefinition(d) => d.name == name,
            #[allow(deprecated)]
            Statement::TypeAlias(a) => a.name == name,
            _ => false,
        })
    }

    fn resolve_symbol_in_module(&self, module: &ModuleId, sym: &StaticSymbolRef) -> Option<DeclarationId> {
        if sym.members.is_empty() {
            return self.resolve_unqualified(module, &sym.root);
        }
        // Qualified path: root must bind to a module import.
        let mut current_module = self.resolve_module_binding(module, &sym.root)?;
        let last_idx = sym.members.len() - 1;
        for member in &sym.members[..last_idx] {
            let comp = telos_modules::identity::ModuleComponent::from_identifier(&member.name).ok()?;
            current_module = ModuleId {
                project: current_module.project,
                path: current_module.path.join(comp),
            };
        }
        let leaf = &sym.members[last_idx].name;
        self.resolve_exported_from_module(&current_module, leaf)
    }

    // Normalize aliases on a private copy. The source AST keeps the spelling
    // and ranges used by attribute checking, diagnostics and navigation.
    fn cli_attributes(&self, module: &ModuleId, attrs: &[Attribute]) -> Vec<Attribute> {
        attrs
            .iter()
            .filter_map(|attr| {
                let mut normalized = attr.clone();
                if let Some(decl) = self.resolve_unqualified(module, &attr.name) {
                    let components = decl.module.path.components();
                    let cli_project = match decl.module.project {
                        ProjectIdentity::Resolved(id) => self.linked.universe.get_project(id).is_some_and(|p| p.name.as_str() == "cli"),
                        ProjectIdentity::Synthetic(_) => components.first().is_some_and(|c| c.as_str() == "cli"),
                        ProjectIdentity::Universe => false,
                    };
                    if !cli_project || !components.last().is_some_and(|c| c.as_str() == "attributes") {
                        return None;
                    }
                    normalized.name = decl.name.to_string();
                }
                Some(normalized)
            })
            .collect()
    }

    pub(crate) fn resolve_unqualified(&self, module: &ModuleId, name: &str) -> Option<DeclarationId> {
        // Local declarations shadow imports.
        if self.local_decl_exists(module, name) {
            return Some(DeclarationId::new(module.clone(), name.into()));
        }
        // Check semantic_linked symbolic imports first (resolves re-exports and aliases).
        if let Some(sem) = self.semantic_linked
            && let Some(sem_mod) = sem.modules.get(module)
        {
            if let Some(binding) = sem_mod.imports.get(name) {
                if let Some(sym) = binding.target.symbol() {
                    return Some(DeclarationId::new(sym.module.clone(), sym.name.clone()));
                }
            }
            for binding in sem_mod.imports.capabilities(name) {
                if let Some(sym) = binding.target.symbol() {
                    return Some(DeclarationId::new(sym.module.clone(), sym.name.clone()));
                }
            }
        }
        // Fallback to LinkedProgram bindings.
        if let Some(linked_mod) = self.linked.modules.get(module)
            && let Some(&slot) = linked_mod.bindings.imports.get(name)
            && let Some(LinkedReadSpec::Binding(sym)) = linked_mod.linked_reads.get(slot.0 as usize)
        {
            return Some(DeclarationId::new(sym.module.clone(), sym.name.clone()));
        }
        None
    }

    fn resolve_module_binding(&self, module: &ModuleId, alias: &str) -> Option<ModuleId> {
        if let Some(sem) = self.semantic_linked
            && let Some(sem_mod) = sem.modules.get(module)
        {
            if let Some(binding) = sem_mod.imports.get(alias)
                && let SymbolicImportTarget::Module(target) = &binding.target
            {
                return Some(target.clone());
            }
            for binding in sem_mod.imports.capabilities(alias) {
                if let SymbolicImportTarget::Module(target) = &binding.target {
                    return Some(target.clone());
                }
            }
        }
        if let Some(linked_mod) = self.linked.modules.get(module)
            && let Some(&slot) = linked_mod.bindings.imports.get(alias)
            && let Some(LinkedReadSpec::Module(target)) = linked_mod.linked_reads.get(slot.0 as usize)
        {
            return Some(target.clone());
        }
        None
    }

    fn resolve_exported_from_module(&self, module: &ModuleId, name: &str) -> Option<DeclarationId> {
        let selector = telos_common::selector::Selector::getter(name).ok()?;
        // Check LinkedModuleInterface routes (already resolves re-exports to canonical SymbolId).
        if let Some(linked_mod) = self.linked.modules.get(module)
            && let Some(route) = linked_mod.interface.routes.get(&selector)
            && let Some(sym) = route.symbol()
        {
            return Some(DeclarationId::new(sym.module.clone(), sym.name.clone()));
        }
        if let Some(sem) = self.semantic_linked
            && let Some(sem_mod) = sem.modules.get(module)
            && let Some(route) = sem_mod.interface.routes.get(&selector)
            && let Some(sym) = route.symbol()
        {
            return Some(DeclarationId::new(sym.module.clone(), sym.name.clone()));
        }
        // Direct local declaration in source module.
        if self.local_decl_exists(module, name) {
            return Some(DeclarationId::new(module.clone(), name.into()));
        }
        // Check UnlinkedModuleInterface fallback.
        if let Some(iface) = self.interfaces.get(module) {
            if iface.routes.contains_key(&selector) {
                return Some(DeclarationId::new(module.clone(), name.into()));
            }
        }
        None
    }

    fn classify_type(&self, module: &ModuleId, annotation: &TypeAnnotation, source_text: &str) -> CliFieldValueType {
        match &annotation.expr {
            TypeAnnotationExpr::Reference(sym) => {
                if sym.members.is_empty() && !self.local_decl_exists(module, &sym.root) && self.resolve_unqualified(module, &sym.root).is_none() {
                    match sym.root.as_str() {
                        "Bool" => return CliFieldValueType::Bool,
                        "Int" => return CliFieldValueType::Int,
                        "Float" => return CliFieldValueType::Float,
                        "String" => return CliFieldValueType::String,
                        _ => {}
                    }
                }
                if let Some(decl) = self.resolve_symbol_in_module(module, sym) {
                    if decl.module.project == ProjectIdentity::Universe {
                        match decl.name.as_ref() {
                            "Bool" => return CliFieldValueType::Bool,
                            "Int" => return CliFieldValueType::Int,
                            "Float" => return CliFieldValueType::Float,
                            "String" => return CliFieldValueType::String,
                            _ => {}
                        }
                    }
                    let src = slice_range(source_text, annotation.range.start, annotation.range.end)
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|| format_static_symbol_ref(sym));
                    return CliFieldValueType::Nominal {
                        declaration: Some(decl),
                        source: src,
                    };
                }
                let src = slice_range(source_text, annotation.range.start, annotation.range.end)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| format_static_symbol_ref(sym));
                CliFieldValueType::Nominal {
                    declaration: None,
                    source: src,
                }
            }
            TypeAnnotationExpr::Application { origin, arguments, .. } => {
                if let TypeAnnotationExpr::Reference(sym) = &origin.expr {
                    let is_canonical_option = is_universe_or_prelude_name(self, module, sym, "Option");
                    let is_canonical_list = is_universe_or_prelude_name(self, module, sym, "List");
                    if let Some(GenericArgumentSyntax::Single(inner)) = arguments.first() {
                        if is_canonical_option {
                            return CliFieldValueType::OptionOf(Box::new(self.classify_type(module, inner, source_text)));
                        }
                        if is_canonical_list {
                            return CliFieldValueType::ListOf(Box::new(self.classify_type(module, inner, source_text)));
                        }
                    }
                    let decl = self.resolve_symbol_in_module(module, sym);
                    let src = slice_range(source_text, annotation.range.start, annotation.range.end)
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|| format_static_symbol_ref(sym));
                    return CliFieldValueType::Nominal {
                        declaration: decl,
                        source: src,
                    };
                }
                let src = slice_range(source_text, annotation.range.start, annotation.range.end)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| "Any".to_string());
                CliFieldValueType::Other(src)
            }
            _ => {
                let src = slice_range(source_text, annotation.range.start, annotation.range.end)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| "Any".to_string());
                CliFieldValueType::Other(src)
            }
        }
    }
}

fn is_universe_or_prelude_name(scope: &PreSemanticScope<'_>, module: &ModuleId, sym: &StaticSymbolRef, expected: &str) -> bool {
    if sym.members.is_empty() && sym.root == expected {
        if scope.local_decl_exists(module, expected) {
            return false;
        }
        return match scope.resolve_unqualified(module, expected) {
            None => true,
            Some(decl) => decl.module.project == ProjectIdentity::Universe && decl.name.as_ref() == expected,
        };
    }
    scope
        .resolve_symbol_in_module(module, sym)
        .is_some_and(|decl| decl.module.project == ProjectIdentity::Universe && decl.name.as_ref() == expected)
}

/// Plans and validates all semantic derivations across the workspace before
/// AST elaboration and semantic structure sharding.
pub fn plan_workspace_cli_derivations(
    linked: &LinkedProgram,
    semantic_linked: Option<&SemanticLinkedProgram>,
    sources: &BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
    interfaces: &BTreeMap<ModuleId, Arc<UnlinkedModuleInterface>>,
    external_conformances: Option<&ConformanceIndex>,
) -> WorkspaceCliDerivationPlans {
    let scope = PreSemanticScope {
        linked,
        semantic_linked,
        sources,
        interfaces,
    };

    let mut diagnostics: BTreeMap<ModuleId, Vec<SemanticDiagnostic>> = BTreeMap::new();
    let mut cli_arg_providers: BTreeSet<DeclarationId> = BTreeSet::new();
    let mut candidates: Vec<(ModuleId, usize, String, ModuleId, SourceRange)> = Vec::new();

    // Seed external explicit `impl CliArguments for T` providers.
    if let Some(conf) = external_conformances {
        for (_, contrib) in conf.iter() {
            if is_canonical_cli_arguments_decl(&contrib.trait_ref.declaration, linked) {
                cli_arg_providers.insert(contrib.target.declaration().clone());
            }
        }
    }

    // Pass 1: Resolve all non-builtin `deriving` clauses on top-level `data` and `class`,
    // plus collect explicit local `impl CliArguments for T` conformances.
    for (module_id, unit) in sources {
        for (stmt_idx, stmt) in unit.program.statements.iter().enumerate() {
            match stmt {
                Statement::Class(class_def) => {
                    for derivation in &class_def.derivations {
                        if is_builtin_parser_derivation(derivation) {
                            continue;
                        }
                        if let Some(resolved) = scope.resolve_symbol_in_module(module_id, &derivation.target)
                            && is_canonical_cli_arguments_decl(&resolved, linked)
                        {
                            diagnostics.entry(module_id.clone()).or_default().push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::AttrDerivingInapplicable,
                                format!(
                                    "`CliArguments` cannot be derived for class `{}`; only top-level `data` declarations are supported",
                                    class_def.name
                                ),
                                derivation.range,
                            ));
                        } else {
                            diagnostics.entry(module_id.clone()).or_default().push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::AttrDerivingUnknown,
                                format!("unknown derivation `{}`", format_static_symbol_ref(&derivation.target)),
                                derivation.range,
                            ));
                        }
                    }
                }
                Statement::Data(def) => {
                    let mut canonical_derivation: Option<(String, ModuleId, SourceRange)> = None;
                    for derivation in &def.derivations {
                        if is_builtin_parser_derivation(derivation) {
                            continue;
                        }
                        if let Some(resolved) = scope.resolve_symbol_in_module(module_id, &derivation.target)
                            && is_canonical_cli_arguments_decl(&resolved, linked)
                        {
                            if canonical_derivation.is_some() {
                                diagnostics.entry(module_id.clone()).or_default().push(SemanticDiagnostic::error_in(
                                    module_id.clone(),
                                    DiagnosticCode::CliDeriveDuplicateDerivation,
                                    format!("duplicate `CliArguments` derivation on `{}`", def.name),
                                    derivation.range,
                                ));
                            } else {
                                let cli_root = cli_root_for_arguments_decl(&resolved);
                                canonical_derivation = Some((format_static_symbol_ref(&derivation.target), cli_root, derivation.range));
                            }
                        } else {
                            diagnostics.entry(module_id.clone()).or_default().push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::AttrDerivingUnknown,
                                format!("unknown derivation `{}`", format_static_symbol_ref(&derivation.target)),
                                derivation.range,
                            ));
                        }
                    }
                    if let Some((trait_path, cli_root, range)) = canonical_derivation {
                        let decl_id = DeclarationId::new(module_id.clone(), def.name.clone().into());
                        cli_arg_providers.insert(decl_id);
                        candidates.push((module_id.clone(), stmt_idx, trait_path, cli_root, range));
                    }
                }
                Statement::Impl(impl_def) => {
                    if let ImplKind::Conformance { trait_refs, .. } = &impl_def.kind {
                        for trait_ref in trait_refs {
                            if let TypeAnnotationExpr::Reference(trait_sym) = &trait_ref.expr
                                && let Some(resolved_trait) = scope.resolve_symbol_in_module(module_id, trait_sym)
                                && is_canonical_cli_arguments_decl(&resolved_trait, linked)
                                && let TypeAnnotationExpr::Reference(target_sym) = &impl_def.target.expr
                                && let Some(resolved_target) = scope.resolve_symbol_in_module(module_id, target_sym)
                            {
                                cli_arg_providers.insert(resolved_target);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Pass 2: Build detailed plans for each canonical `deriving CliArguments` target.
    let mut plans: BTreeMap<DeclarationId, CliDerivationPlan> = BTreeMap::new();
    for (module_id, stmt_idx, trait_path, cli_root, derivation_range) in candidates {
        let Some(unit) = sources.get(&module_id) else {
            continue;
        };
        let Some(Statement::Data(def)) = unit.program.statements.get(stmt_idx) else {
            continue;
        };
        let decl_id = DeclarationId::new(module_id.clone(), def.name.clone().into());
        let mut plan_diags = Vec::new();
        let plan = build_data_plan(
            &scope,
            &module_id,
            def,
            &unit.text,
            &trait_path,
            cli_root,
            derivation_range,
            &cli_arg_providers,
            &mut plan_diags,
        );
        let valid = plan_diags.is_empty();
        if !plan_diags.is_empty() {
            diagnostics.entry(module_id.clone()).or_default().extend(plan_diags);
        }
        if let Some(mut plan) = plan {
            plan.valid = valid;
            plans.insert(decl_id, plan);
        }
    }

    // Pass 3: Cross-plan `@flatten` cycle & collision validation.
    validate_flatten_graph(&mut plans, &mut diagnostics);

    WorkspaceCliDerivationPlans { plans, diagnostics }
}

#[allow(clippy::too_many_arguments)]
fn build_data_plan(
    scope: &PreSemanticScope<'_>,
    module_id: &ModuleId,
    def: &AlgebraicDef,
    source_text: &str,
    trait_path: &str,
    cli_root_module: ModuleId,
    derivation_range: SourceRange,
    cli_arg_providers: &BTreeSet<DeclarationId>,
    diags: &mut Vec<SemanticDiagnostic>,
) -> Option<CliDerivationPlan> {
    let decl_id = DeclarationId::new(module_id.clone(), def.name.clone().into());
    if !def.generic_parameters.is_empty() {
        diags.push(SemanticDiagnostic::error_in(
            module_id.clone(),
            DiagnosticCode::CliDeriveUnsupportedShape,
            format!("`deriving CliArguments` is not supported on generic data declaration `{}`", def.name),
            derivation_range,
        ));
        return None;
    }

    let anchor_start = def.attributes.first().map(|a| a.range.start.min(def.range.start)).unwrap_or(def.range.start);
    let (doc_summary, doc_long) = extract_doc_comment_help(source_text, anchor_start);
    let def_attrs = scope.cli_attributes(module_id, &def.attributes);
    let root_name = attr_string(&def_attrs, "long").unwrap_or_else(|| to_kebab_case(&def.name));
    if !is_valid_spelling(&root_name) {
        let range = attr_range(&def_attrs, "long").unwrap_or(def.name_range);
        diags.push(SemanticDiagnostic::error_in(
            module_id.clone(),
            DiagnosticCode::CliDeriveInvalidSpelling,
            format!("invalid command spelling `{root_name}`"),
            range,
        ));
    }
    let summary = attr_string(&def_attrs, "help").or(doc_summary);
    let long_description = attr_string(&def_attrs, "longHelp").or(doc_long);
    let version = attr_string(&def_attrs, "version");
    let examples = attr_all_strings(&def_attrs, "example");
    let hidden = has_attr(&def_attrs, "hidden");
    let deprecation = parse_deprecation(&def_attrs);
    let aliases = parse_aliases(&def_attrs, module_id, diags);
    let source_ref = CliSourceRefPlan {
        module: format_module_path(module_id),
        declaration: def.name.clone(),
        member: None,
    };

    let shape = match &def.shape {
        AlgebraicShapeSyntax::IntrinsicFacade(_) => {
            diags.push(SemanticDiagnostic::error_in(
                module_id.clone(),
                DiagnosticCode::CliDeriveUnsupportedShape,
                format!("`deriving CliArguments` is not supported on intrinsic facade `{}`", def.name),
                derivation_range,
            ));
            return None;
        }
        AlgebraicShapeSyntax::Product(product) => {
            let comps = product.components();
            let raw_fields: Vec<RawField<'_>> = comps
                .iter()
                .map(|c| RawField {
                    local_name: &c.local_name,
                    ctor_label: c.external_label.as_deref(),
                    annotation: Some(&c.annotation),
                    attributes: &c.attributes,
                    range: c.range,
                    name_range: c.name_range,
                    is_rest_param: false,
                })
                .collect();
            let fields = plan_leaf_fields(scope, module_id, &raw_fields, version.is_some(), source_text, diags);
            CliCommandShapePlan::Leaf {
                ctor_path: def.name.clone(),
                is_singleton: false,
                fields,
            }
        }
        AlgebraicShapeSyntax::Sum(sum) => {
            if sum.cases.is_empty() {
                diags.push(SemanticDiagnostic::error_in(
                    module_id.clone(),
                    DiagnosticCode::CliDeriveUnsupportedShape,
                    format!("`deriving CliArguments` cannot be derived for empty sum `{}`", def.name),
                    derivation_range,
                ));
                return None;
            }
            let mut subcommands = Vec::with_capacity(sum.cases.len());
            let mut seen_cmd_names: BTreeSet<String> = BTreeSet::new();
            let mut seen_cmd_aliases: BTreeSet<String> = BTreeSet::new();
            for case in &sum.cases {
                if !case.generic_parameters.is_empty() || case.result_annotation.is_some() {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveUnsupportedShape,
                        format!("`deriving CliArguments` does not support generic or GADT case `{}`", case.name),
                        case.range,
                    ));
                    continue;
                }
                let sub = plan_sum_case(
                    scope,
                    module_id,
                    &def.name,
                    case,
                    source_text,
                    cli_arg_providers,
                    &mut seen_cmd_names,
                    &mut seen_cmd_aliases,
                    diags,
                );
                subcommands.push(sub);
            }
            CliCommandShapePlan::Group { subcommands }
        }
    };

    Some(CliDerivationPlan {
        declaration: decl_id,
        module: module_id.clone(),
        type_name: def.name.clone(),
        trait_path: trait_path.to_string(),
        cli_root_module,
        derivation_range,
        root: CliCommandPlan {
            name: root_name,
            summary,
            long_description,
            version,
            examples,
            aliases,
            hidden,
            deprecation,
            source_ref,
            shape,
        },
        valid: diags.is_empty(),
    })
}

#[allow(clippy::too_many_arguments)]
fn plan_sum_case(
    scope: &PreSemanticScope<'_>,
    module_id: &ModuleId,
    enum_name: &str,
    case: &AlgebraicCaseSyntax,
    source_text: &str,
    cli_arg_providers: &BTreeSet<DeclarationId>,
    seen_cmd_names: &mut BTreeSet<String>,
    seen_cmd_aliases: &mut BTreeSet<String>,
    diags: &mut Vec<SemanticDiagnostic>,
) -> CliSubcommandPlan {
    let anchor_start = case.attributes.first().map(|a| a.range.start.min(case.range.start)).unwrap_or(case.range.start);
    let (doc_summary, doc_long) = extract_doc_comment_help(source_text, anchor_start);
    let case_attrs = scope.cli_attributes(module_id, &case.attributes);
    let cmd_name = attr_string(&case_attrs, "long").unwrap_or_else(|| to_kebab_case(&case.name));
    let cmd_name_range = attr_range(&case_attrs, "long").unwrap_or(case.name_range);
    if !is_valid_spelling(&cmd_name) {
        diags.push(SemanticDiagnostic::error_in(
            module_id.clone(),
            DiagnosticCode::CliDeriveInvalidSpelling,
            format!("invalid subcommand spelling `{cmd_name}`"),
            cmd_name_range,
        ));
    } else if !seen_cmd_names.insert(cmd_name.clone()) {
        diags.push(SemanticDiagnostic::error_in(
            module_id.clone(),
            DiagnosticCode::CliDeriveDuplicateCommand,
            format!("duplicate subcommand name `{cmd_name}`"),
            cmd_name_range,
        ));
    } else if seen_cmd_aliases.contains(&cmd_name) {
        diags.push(SemanticDiagnostic::error_in(
            module_id.clone(),
            DiagnosticCode::CliDeriveDuplicateAlias,
            format!("subcommand `{cmd_name}` collides with an existing alias"),
            cmd_name_range,
        ));
    }

    let summary = attr_string(&case_attrs, "help").or(doc_summary);
    let long_description = attr_string(&case_attrs, "longHelp").or(doc_long);
    let version = attr_string(&case_attrs, "version");
    let examples = attr_all_strings(&case_attrs, "example");
    let hidden = has_attr(&case_attrs, "hidden");
    let deprecation = parse_deprecation(&case_attrs);
    let aliases = parse_aliases(&case_attrs, module_id, diags);
    for alias in &aliases {
        if seen_cmd_names.contains(&alias.spelling) || !seen_cmd_aliases.insert(alias.spelling.clone()) {
            diags.push(SemanticDiagnostic::error_in(
                module_id.clone(),
                DiagnosticCode::CliDeriveDuplicateAlias,
                format!("duplicate or colliding subcommand alias `{}`", alias.spelling),
                alias.range,
            ));
        }
    }

    let ctor_path = format!("{enum_name}::{}", case.name);
    let source_ref = CliSourceRefPlan {
        module: format_module_path(module_id),
        declaration: enum_name.to_string(),
        member: Some(case.name.clone()),
    };

    // Check single-field tuple delegated subcommand: `Serve(_ args: ServeArgs)` where `ServeArgs |= CliArguments`
    // and no explicit inline field role (`@option`/`@argument`/`@flag`/`@countFlag`/`@rest`) overrides delegation.
    if let CasePayloadSyntax::Tuple { parameters, .. } = &case.payload
        && parameters.len() == 1
    {
        let param = &parameters[0];
        let param_attrs = scope.cli_attributes(module_id, &param.attributes);
        let explicit_inline = has_attr(&param_attrs, "option")
            || has_attr(&param_attrs, "argument")
            || has_attr(&param_attrs, "flag")
            || has_attr(&param_attrs, "countFlag")
            || has_attr(&param_attrs, "rest");
        let explicit_flatten = has_attr(&param_attrs, "flatten");
        if !explicit_inline && let Some(ParameterAnnotationSyntax::Type(ty)) = &param.annotation {
            let vty = scope.classify_type(module_id, ty, source_text);
            if let CliFieldValueType::Nominal {
                declaration: Some(target_decl),
                source: target_src,
            } = vty
            {
                if explicit_flatten || cli_arg_providers.contains(&target_decl) {
                    return CliSubcommandPlan {
                        case_name: case.name.clone(),
                        case_range: case.range,
                        name: cmd_name,
                        summary,
                        long_description,
                        version,
                        examples,
                        aliases,
                        hidden,
                        deprecation,
                        kind: CliSubcommandKind::Delegated {
                            target_decl,
                            target_type_source: target_src,
                            ctor_label: param.label.clone().filter(|l| l != "_"),
                            range: param.range,
                        },
                    };
                }
            } else if explicit_flatten {
                diags.push(SemanticDiagnostic::error_in(
                    module_id.clone(),
                    DiagnosticCode::CliDeriveFlattenMissingEvidence,
                    format!("`@flatten` subcommand payload on `{}` does not name a `CliArguments` type", case.name),
                    param.range,
                ));
            }
        }
    }

    let kind = match &case.payload {
        CasePayloadSyntax::Singleton => CliSubcommandKind::Inline(CliCommandPlan {
            name: cmd_name.clone(),
            summary: summary.clone(),
            long_description: long_description.clone(),
            version: version.clone(),
            examples: examples.clone(),
            aliases: aliases.clone(),
            hidden,
            deprecation: deprecation.clone(),
            source_ref,
            shape: CliCommandShapePlan::Leaf {
                ctor_path,
                is_singleton: true,
                fields: Vec::new(),
            },
        }),
        CasePayloadSyntax::Tuple { parameters, .. } => {
            let raw_fields: Vec<RawField<'_>> = parameters
                .iter()
                .map(|p: &ParameterDef| RawField {
                    local_name: &p.name,
                    ctor_label: p.label.as_deref().filter(|l| *l != "_"),
                    annotation: match &p.annotation {
                        Some(ParameterAnnotationSyntax::Type(ty)) => Some(ty),
                        _ => None,
                    },
                    attributes: &p.attributes,
                    range: p.range,
                    name_range: p.name_range.unwrap_or(p.range),
                    is_rest_param: p.rest_mode != telos_ast::ast::RestMode::None,
                })
                .collect();
            let fields = plan_leaf_fields(scope, module_id, &raw_fields, version.is_some(), source_text, diags);
            CliSubcommandKind::Inline(CliCommandPlan {
                name: cmd_name.clone(),
                summary: summary.clone(),
                long_description: long_description.clone(),
                version: version.clone(),
                examples: examples.clone(),
                aliases: aliases.clone(),
                hidden,
                deprecation: deprecation.clone(),
                source_ref,
                shape: CliCommandShapePlan::Leaf {
                    ctor_path,
                    is_singleton: false,
                    fields,
                },
            })
        }
        CasePayloadSyntax::Record { components, .. } => {
            let raw_fields: Vec<RawField<'_>> = components
                .iter()
                .map(|c: &DataComponentSyntax| RawField {
                    local_name: &c.local_name,
                    ctor_label: c.external_label.as_deref().or(Some(&c.local_name)),
                    annotation: Some(&c.annotation),
                    attributes: &c.attributes,
                    range: c.range,
                    name_range: c.name_range,
                    is_rest_param: false,
                })
                .collect();
            let fields = plan_leaf_fields(scope, module_id, &raw_fields, version.is_some(), source_text, diags);
            CliSubcommandKind::Inline(CliCommandPlan {
                name: cmd_name.clone(),
                summary: summary.clone(),
                long_description: long_description.clone(),
                version: version.clone(),
                examples: examples.clone(),
                aliases: aliases.clone(),
                hidden,
                deprecation: deprecation.clone(),
                source_ref,
                shape: CliCommandShapePlan::Leaf {
                    ctor_path,
                    is_singleton: false,
                    fields,
                },
            })
        }
    };

    CliSubcommandPlan {
        case_name: case.name.clone(),
        case_range: case.range,
        name: cmd_name,
        summary,
        long_description,
        version,
        examples,
        aliases,
        hidden,
        deprecation,
        kind,
    }
}

struct RawField<'a> {
    local_name: &'a str,
    ctor_label: Option<&'a str>,
    annotation: Option<&'a TypeAnnotation>,
    attributes: &'a [Attribute],
    range: SourceRange,
    name_range: SourceRange,
    is_rest_param: bool,
}

fn plan_leaf_fields(
    scope: &PreSemanticScope<'_>,
    module_id: &ModuleId,
    raw_fields: &[RawField<'_>],
    has_version: bool,
    source_text: &str,
    diags: &mut Vec<SemanticDiagnostic>,
) -> Vec<CliFieldPlan> {
    let mut fields = Vec::with_capacity(raw_fields.len());
    let mut seen_longs: BTreeSet<String> = BTreeSet::new();
    let mut seen_shorts: BTreeSet<u8> = BTreeSet::new();
    let mut seen_aliases: BTreeSet<String> = BTreeSet::new();
    let mut saw_optional_pos = false;
    let mut saw_rest = false;

    for (idx, rf) in raw_fields.iter().enumerate() {
        if rf.is_rest_param {
            diags.push(SemanticDiagnostic::error_in(
                module_id.clone(),
                DiagnosticCode::CliDeriveUnsupportedShape,
                format!("pack/variadic component `{}` is not supported in `deriving CliArguments`", rf.local_name),
                rf.range,
            ));
            continue;
        }
        let Some(annotation) = rf.annotation else {
            diags.push(SemanticDiagnostic::error_in(
                module_id.clone(),
                DiagnosticCode::CliDeriveUnsupportedShape,
                format!("field `{}` requires an explicit type annotation for `deriving CliArguments`", rf.local_name),
                rf.range,
            ));
            continue;
        };

        let value_type = scope.classify_type(module_id, annotation, source_text);

        let normalized = scope.cli_attributes(module_id, rf.attributes);
        let attrs = normalized.as_slice();
        let has_flag = has_attr(attrs, "flag");
        let has_count = has_attr(attrs, "countFlag");
        let has_option_attr = has_attr(attrs, "option");
        let has_argument = has_attr(attrs, "argument");
        let has_rest = has_attr(attrs, "rest");
        let has_flatten = has_attr(attrs, "flatten");
        let role_count = usize::from(has_flag)
            + usize::from(has_count)
            + usize::from(has_option_attr)
            + usize::from(has_argument)
            + usize::from(has_rest)
            + usize::from(has_flatten);
        if role_count > 1 {
            diags.push(SemanticDiagnostic::error_in(
                module_id.clone(),
                DiagnosticCode::CliDeriveConflictingRoles,
                format!("field `{}` declares conflicting CLI role attributes", rf.local_name),
                rf.range,
            ));
        }

        let role = if has_flatten {
            CliFieldRole::Flatten {
                target_decl: value_type.nominal_declaration().cloned(),
                target_type_source: value_type.telos_source(),
            }
        } else if has_rest {
            if !value_type.is_list() {
                diags.push(SemanticDiagnostic::error_in(
                    module_id.clone(),
                    DiagnosticCode::CliDeriveRestNonList,
                    format!(
                        "`@rest` field `{}` must have type `List<T>`, found `{}`",
                        rf.local_name,
                        value_type.display_name()
                    ),
                    attr_range(attrs, "rest").unwrap_or(rf.range),
                ));
            }
            CliFieldRole::Rest
        } else if has_argument {
            CliFieldRole::Argument
        } else if has_count {
            if !value_type.is_int() {
                diags.push(SemanticDiagnostic::error_in(
                    module_id.clone(),
                    DiagnosticCode::CliDeriveCountFlagNonInt,
                    format!(
                        "`@countFlag` field `{}` must have type `Int`, found `{}`",
                        rf.local_name,
                        value_type.display_name()
                    ),
                    attr_range(attrs, "countFlag").unwrap_or(rf.range),
                ));
            }
            CliFieldRole::CountFlag
        } else if has_flag {
            if !value_type.is_bool() {
                diags.push(SemanticDiagnostic::error_in(
                    module_id.clone(),
                    DiagnosticCode::CliDeriveFlagNonBool,
                    format!("`@flag` field `{}` must have type `Bool`, found `{}`", rf.local_name, value_type.display_name()),
                    attr_range(attrs, "flag").unwrap_or(rf.range),
                ));
            }
            CliFieldRole::Flag
        } else if has_option_attr {
            CliFieldRole::Option
        } else if value_type.is_bool() {
            CliFieldRole::Flag
        } else {
            CliFieldRole::Option
        };

        let required_attr = has_attr(attrs, "required");
        if required_attr && !(matches!(role, CliFieldRole::Option) && value_type.is_list()) {
            diags.push(SemanticDiagnostic::error_in(
                module_id.clone(),
                DiagnosticCode::CliDeriveRequiredNonList,
                format!(
                    "`@required` is only valid on repeated `List<T>` option fields (found `{}`)",
                    value_type.display_name()
                ),
                attr_range(attrs, "required").unwrap_or(rf.range),
            ));
        }

        let anchor_start = rf.attributes.first().map(|a| a.range.start.min(rf.range.start)).unwrap_or(rf.range.start);
        let (doc_summary, _) = extract_doc_comment_help(source_text, anchor_start);
        let help = attr_string(attrs, "help").or(doc_summary);
        let value_name = attr_string(attrs, "valueName");
        let hidden = has_attr(attrs, "hidden");
        let global = has_attr(attrs, "global");
        let section = attr_string(attrs, "section");
        let env_var = attr_string(attrs, "env");
        let env_delimiter = attr_string(attrs, "envDelimiter");
        let possible_values = attr_string_list(attrs, "possibleValues");
        let value_hint = attr_string(attrs, "valueHint")
            .and_then(|raw| CliValueHintPlan::parse_str(&raw))
            .unwrap_or(CliValueHintPlan::None);
        let deprecation = parse_deprecation(attrs);
        let aliases = parse_aliases(attrs, module_id, diags);
        let default_expr = parse_default_expr(attrs, source_text);

        if let Some(def_expr) = &default_expr {
            validate_literal_default_type(module_id, &value_type, def_expr, diags);
        }

        let mut long_opt = None;
        let mut short_opt = None;

        match &role {
            CliFieldRole::Flag | CliFieldRole::CountFlag | CliFieldRole::Option => {
                let long_name = attr_string(attrs, "long").unwrap_or_else(|| to_kebab_case(rf.local_name));
                let long_range = attr_range(attrs, "long").unwrap_or(rf.name_range);
                if !is_valid_spelling(&long_name) {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveInvalidSpelling,
                        format!("invalid option spelling `--{long_name}`"),
                        long_range,
                    ));
                } else if long_name == "help" || (has_version && long_name == "version") {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveReservedSpelling,
                        format!("option spelling `--{long_name}` is reserved"),
                        long_range,
                    ));
                } else if !seen_longs.insert(long_name.clone()) {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveDuplicateLong,
                        format!("duplicate long option `--{long_name}`"),
                        long_range,
                    ));
                } else if seen_aliases.contains(&long_name) {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveDuplicateAlias,
                        format!("option `--{long_name}` collides with an existing alias"),
                        long_range,
                    ));
                }
                long_opt = Some(long_name);

                if let Some(short_raw) = attr_string(attrs, "short") {
                    let short_range = attr_range(attrs, "short").unwrap_or(rf.name_range);
                    match validate_short_option(&short_raw) {
                        Ok(b) => {
                            if !seen_shorts.insert(b) {
                                diags.push(SemanticDiagnostic::error_in(
                                    module_id.clone(),
                                    DiagnosticCode::CliDeriveDuplicateShort,
                                    format!("duplicate short option `-{}`", b as char),
                                    short_range,
                                ));
                            } else {
                                short_opt = Some(b);
                            }
                        }
                        Err(true) => {
                            diags.push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::CliDeriveReservedSpelling,
                                "short option `-h` is reserved for help".to_string(),
                                short_range,
                            ));
                        }
                        Err(false) => {
                            diags.push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::CliDeriveInvalidSpelling,
                                format!("invalid short option `{short_raw}`: must be a single ASCII alphanumeric character"),
                                short_range,
                            ));
                        }
                    }
                }

                for alias in &aliases {
                    if alias.spelling == "help" || (has_version && alias.spelling == "version") {
                        diags.push(SemanticDiagnostic::error_in(
                            module_id.clone(),
                            DiagnosticCode::CliDeriveReservedSpelling,
                            format!("option alias `--{}` is reserved", alias.spelling),
                            alias.range,
                        ));
                    } else if seen_longs.contains(&alias.spelling) || !seen_aliases.insert(alias.spelling.clone()) {
                        diags.push(SemanticDiagnostic::error_in(
                            module_id.clone(),
                            DiagnosticCode::CliDeriveDuplicateAlias,
                            format!("duplicate or colliding option alias `--{}`", alias.spelling),
                            alias.range,
                        ));
                    }
                }
            }
            CliFieldRole::Argument => {
                if saw_rest {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDerivePositionalOrder,
                        format!("positional argument `{}` cannot appear after a `@rest` argument", rf.local_name),
                        rf.range,
                    ));
                }
                let is_optional = value_type.is_option() || default_expr.is_some();
                if is_optional {
                    saw_optional_pos = true;
                } else if saw_optional_pos {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDerivePositionalOrder,
                        format!("required positional argument `{}` cannot follow an optional positional argument", rf.local_name),
                        rf.range,
                    ));
                }
            }
            CliFieldRole::Rest => {
                if saw_rest {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveMultipleRest,
                        format!("command cannot declare multiple `@rest` positional arguments (`{}`)", rf.local_name),
                        attr_range(attrs, "rest").unwrap_or(rf.range),
                    ));
                }
                saw_rest = true;
            }
            CliFieldRole::Flatten { .. } => {}
        }

        fields.push(CliFieldPlan {
            index: idx as u32,
            local_name: rf.local_name.to_string(),
            ctor_label: rf.ctor_label.map(str::to_string),
            range: rf.range,
            name_range: rf.name_range,
            role,
            value_type,
            long: long_opt,
            short: short_opt,
            required_attr,
            global,
            hidden,
            value_name,
            help,
            section,
            env_var,
            env_delimiter,
            default_expr,
            possible_values,
            value_hint,
            aliases,
            deprecation,
        });
    }
    fields
}

fn validate_literal_default_type(module_id: &ModuleId, value_type: &CliFieldValueType, default_expr: &CliDefaultExpr, diags: &mut Vec<SemanticDiagnostic>) {
    let target = value_type.scalar_inner();
    let mismatch = match &default_expr.kind {
        CliDefaultKind::String(_) => !matches!(target, CliFieldValueType::String),
        CliDefaultKind::Int => !matches!(target, CliFieldValueType::Int | CliFieldValueType::Float),
        CliDefaultKind::Float => !matches!(target, CliFieldValueType::Float),
        CliDefaultKind::Bool => !matches!(target, CliFieldValueType::Bool),
        CliDefaultKind::ConstIdent(_) | CliDefaultKind::OtherExpr => false,
    };
    if mismatch {
        diags.push(SemanticDiagnostic::error_in(
            module_id.clone(),
            DiagnosticCode::CliDeriveDefaultTypeMismatch,
            format!(
                "`@defaultValue({})` does not match field type `{}`",
                default_expr.display,
                value_type.display_name()
            ),
            default_expr.range,
        ));
    }
}

/// Detects recursive `@flatten` cycles and merged option/positional spelling collisions.
fn validate_flatten_graph(plans: &mut BTreeMap<DeclarationId, CliDerivationPlan>, diagnostics: &mut BTreeMap<ModuleId, Vec<SemanticDiagnostic>>) {
    let decl_ids: Vec<DeclarationId> = plans.keys().cloned().collect();
    let mut invalid_decls: BTreeSet<DeclarationId> = BTreeSet::new();

    for decl in &decl_ids {
        let mut stack = Vec::new();
        if has_flatten_cycle(decl, plans, &mut stack) {
            if let Some(plan) = plans.get(decl) {
                let first_flatten_range = first_flatten_range_in_command(&plan.root).unwrap_or(plan.derivation_range);
                diagnostics.entry(plan.module.clone()).or_default().push(SemanticDiagnostic::error_in(
                    plan.module.clone(),
                    DiagnosticCode::CliDeriveFlattenCycle,
                    format!("recursive `@flatten` cycle involving `{}`", plan.type_name),
                    first_flatten_range,
                ));
                invalid_decls.insert(decl.clone());
            }
            continue;
        }

        // Check merged option/alias/short/rest collisions across flattened children.
        if let Some(plan) = plans.get(decl) {
            let mut local_diags = Vec::new();
            check_command_flatten_collisions(&plan.module, &plan.root, plans, &mut local_diags);
            if !local_diags.is_empty() {
                diagnostics.entry(plan.module.clone()).or_default().extend(local_diags);
                invalid_decls.insert(decl.clone());
            }
        }
    }

    for decl in invalid_decls {
        if let Some(plan) = plans.get_mut(&decl) {
            plan.valid = false;
        }
    }
}

fn has_flatten_cycle(current: &DeclarationId, plans: &BTreeMap<DeclarationId, CliDerivationPlan>, stack: &mut Vec<DeclarationId>) -> bool {
    if stack.contains(current) {
        return true;
    }
    let Some(plan) = plans.get(current) else {
        return false;
    };
    stack.push(current.clone());
    let mut targets = Vec::new();
    collect_flatten_targets(&plan.root, &mut targets);
    for target in targets {
        if has_flatten_cycle(&target, plans, stack) {
            stack.pop();
            return true;
        }
    }
    stack.pop();
    false
}

fn collect_flatten_targets(cmd: &CliCommandPlan, out: &mut Vec<DeclarationId>) {
    match &cmd.shape {
        CliCommandShapePlan::Leaf { fields, .. } => {
            for f in fields {
                if let CliFieldRole::Flatten { target_decl: Some(decl), .. } = &f.role {
                    out.push(decl.clone());
                }
            }
        }
        CliCommandShapePlan::Group { subcommands } => {
            for sub in subcommands {
                if let CliSubcommandKind::Inline(inner) = &sub.kind {
                    collect_flatten_targets(inner, out);
                }
            }
        }
    }
}

fn first_flatten_range_in_command(cmd: &CliCommandPlan) -> Option<SourceRange> {
    match &cmd.shape {
        CliCommandShapePlan::Leaf { fields, .. } => fields.iter().find(|f| matches!(f.role, CliFieldRole::Flatten { .. })).map(|f| f.range),
        CliCommandShapePlan::Group { subcommands } => subcommands.iter().find_map(|sub| match &sub.kind {
            CliSubcommandKind::Inline(inner) => first_flatten_range_in_command(inner),
            CliSubcommandKind::Delegated { .. } => None,
        }),
    }
}

fn check_command_flatten_collisions(
    module_id: &ModuleId,
    cmd: &CliCommandPlan,
    plans: &BTreeMap<DeclarationId, CliDerivationPlan>,
    diags: &mut Vec<SemanticDiagnostic>,
) {
    match &cmd.shape {
        CliCommandShapePlan::Group { subcommands } => {
            for sub in subcommands {
                if let CliSubcommandKind::Inline(inner) = &sub.kind {
                    check_command_flatten_collisions(module_id, inner, plans, diags);
                }
            }
        }
        CliCommandShapePlan::Leaf { fields, .. } => {
            let has_any_flatten = fields.iter().any(|f| matches!(f.role, CliFieldRole::Flatten { .. }));
            if !has_any_flatten {
                return;
            }
            let mut keys: BTreeSet<String> = BTreeSet::new();
            let mut longs: BTreeSet<String> = BTreeSet::new();
            let mut shorts: BTreeSet<u8> = BTreeSet::new();
            let mut saw_rest = false;
            collect_effective_leaf_spellings(module_id, fields, plans, &mut keys, &mut longs, &mut shorts, &mut saw_rest, None, diags);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_effective_leaf_spellings(
    module_id: &ModuleId,
    fields: &[CliFieldPlan],
    plans: &BTreeMap<DeclarationId, CliDerivationPlan>,
    keys: &mut BTreeSet<String>,
    longs: &mut BTreeSet<String>,
    shorts: &mut BTreeSet<u8>,
    saw_rest: &mut bool,
    flatten_site: Option<SourceRange>,
    diags: &mut Vec<SemanticDiagnostic>,
) {
    // Pass 1: direct non-flatten fields first so collisions with flattened fields
    // are always caught regardless of declaration order.
    for f in fields {
        let report_range = flatten_site.unwrap_or(f.range);
        match &f.role {
            CliFieldRole::Flatten { .. } => continue,
            CliFieldRole::Flag | CliFieldRole::CountFlag | CliFieldRole::Option => {
                if !keys.insert(f.local_name.clone()) && flatten_site.is_some() {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveFlattenCollision,
                        format!("`@flatten` introduces colliding binding key `#{}`", f.local_name),
                        report_range,
                    ));
                }
                if let Some(long) = &f.long
                    && !longs.insert(long.clone())
                    && flatten_site.is_some()
                {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveFlattenCollision,
                        format!("`@flatten` introduces colliding long option `--{long}`"),
                        report_range,
                    ));
                }
                if let Some(short) = f.short
                    && !shorts.insert(short)
                    && flatten_site.is_some()
                {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveFlattenCollision,
                        format!("`@flatten` introduces colliding short option `-{}`", short as char),
                        report_range,
                    ));
                }
                for alias in &f.aliases {
                    if !longs.insert(alias.spelling.clone()) && flatten_site.is_some() {
                        diags.push(SemanticDiagnostic::error_in(
                            module_id.clone(),
                            DiagnosticCode::CliDeriveFlattenCollision,
                            format!("`@flatten` introduces colliding option alias `--{}`", alias.spelling),
                            report_range,
                        ));
                    }
                }
            }
            CliFieldRole::Argument => {
                if !keys.insert(f.local_name.clone()) && flatten_site.is_some() {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveFlattenCollision,
                        format!("`@flatten` introduces colliding positional key `#{}`", f.local_name),
                        report_range,
                    ));
                }
            }
            CliFieldRole::Rest => {
                if !keys.insert(f.local_name.clone()) && flatten_site.is_some() {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveFlattenCollision,
                        format!("`@flatten` introduces colliding positional key `#{}`", f.local_name),
                        report_range,
                    ));
                }
                if *saw_rest && flatten_site.is_some() {
                    diags.push(SemanticDiagnostic::error_in(
                        module_id.clone(),
                        DiagnosticCode::CliDeriveFlattenCollision,
                        "`@flatten` introduces a second `@rest` positional argument".to_string(),
                        report_range,
                    ));
                }
                *saw_rest = true;
            }
        }
    }

    // Pass 2: recursively check flattened children against direct fields and earlier flattens.
    for f in fields {
        if let CliFieldRole::Flatten { target_decl, .. } = &f.role
            && let Some(target_decl) = target_decl
            && let Some(target_plan) = plans.get(target_decl)
            && let CliCommandShapePlan::Leaf { fields: child_fields, .. } = &target_plan.root.shape
        {
            collect_effective_leaf_spellings(
                module_id,
                child_fields,
                plans,
                keys,
                longs,
                shorts,
                saw_rest,
                Some(flatten_site.unwrap_or(f.range)),
                diags,
            );
        }
    }
}

/// Post-conformance semantic validation of planned `CliArguments` derivations:
/// checks canonical `T |= CliValue`, `@flatten` `T |= CliArguments`, and `const`
/// `@defaultValue` types against the settled semantic tables.
pub fn validate_cli_derivation_plans_post_analysis(
    plans: &mut BTreeMap<DeclarationId, CliDerivationPlan>,
    linked: &LinkedProgram,
    conformance_index: &ConformanceIndex,
    static_constants: &StaticConstantTable,
    static_values: &StaticValueStore,
) -> BTreeMap<ModuleId, Vec<SemanticDiagnostic>> {
    let mut extra_diags: BTreeMap<ModuleId, Vec<SemanticDiagnostic>> = BTreeMap::new();

    let mut cli_value_targets: BTreeSet<DeclarationId> = BTreeSet::new();
    let mut cli_arguments_targets: BTreeSet<DeclarationId> = BTreeSet::new();
    for (_, contrib) in conformance_index.iter() {
        if !contrib.is_lookup_eligible() {
            continue;
        }
        if is_canonical_cli_value_decl(&contrib.trait_ref.declaration, linked) {
            cli_value_targets.insert(contrib.target.declaration().clone());
        } else if is_canonical_cli_arguments_decl(&contrib.trait_ref.declaration, linked) {
            cli_arguments_targets.insert(contrib.target.declaration().clone());
        }
    }

    for plan in plans.values_mut() {
        let mut plan_diags = Vec::new();
        validate_command_post_analysis(
            &plan.module,
            &plan.root,
            &cli_value_targets,
            &cli_arguments_targets,
            static_constants,
            static_values,
            &mut plan_diags,
        );
        if !plan_diags.is_empty() {
            plan.valid = false;
            extra_diags.entry(plan.module.clone()).or_default().extend(plan_diags);
        }
    }

    extra_diags
}

fn validate_command_post_analysis(
    module: &ModuleId,
    cmd: &CliCommandPlan,
    cli_value_targets: &BTreeSet<DeclarationId>,
    cli_arguments_targets: &BTreeSet<DeclarationId>,
    static_constants: &StaticConstantTable,
    static_values: &StaticValueStore,
    diags: &mut Vec<SemanticDiagnostic>,
) {
    match &cmd.shape {
        CliCommandShapePlan::Group { subcommands } => {
            for sub in subcommands {
                match &sub.kind {
                    CliSubcommandKind::Inline(inner) => {
                        validate_command_post_analysis(module, inner, cli_value_targets, cli_arguments_targets, static_constants, static_values, diags);
                    }
                    CliSubcommandKind::Delegated {
                        target_decl,
                        target_type_source,
                        range,
                        ..
                    } => {
                        if !cli_arguments_targets.contains(target_decl) {
                            diags.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::CliDeriveFlattenMissingEvidence,
                                format!("delegated subcommand type `{target_type_source}` does not conform to `CliArguments`"),
                                *range,
                            ));
                        }
                    }
                }
            }
        }
        CliCommandShapePlan::Leaf { fields, .. } => {
            for field in fields {
                match &field.role {
                    CliFieldRole::Flag | CliFieldRole::CountFlag => {}
                    CliFieldRole::Flatten {
                        target_decl,
                        target_type_source,
                    } => {
                        let has_evidence = target_decl.as_ref().is_some_and(|d| cli_arguments_targets.contains(d));
                        if !has_evidence {
                            diags.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::CliDeriveFlattenMissingEvidence,
                                format!(
                                    "`@flatten` field `{}` type `{target_type_source}` does not conform to `CliArguments`",
                                    field.local_name
                                ),
                                field.range,
                            ));
                        }
                    }
                    CliFieldRole::Option | CliFieldRole::Argument | CliFieldRole::Rest => {
                        let scalar = field.value_type.scalar_inner();
                        let supported = scalar.is_builtin_cli_value() || scalar.nominal_declaration().is_some_and(|d| cli_value_targets.contains(d));
                        if !supported {
                            diags.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::CliDeriveUnsupportedValueType,
                                format!(
                                    "field `{}` scalar type `{}` does not conform to `CliValue`",
                                    field.local_name,
                                    scalar.display_name()
                                ),
                                field.range,
                            ));
                        }
                    }
                }

                // Validate `const` `@defaultValue(IDENT)` evaluated value type when present.
                if let Some(def_expr) = &field.default_expr
                    && let CliDefaultKind::ConstIdent(name) = &def_expr.kind
                {
                    let const_id = StaticConstantId::new(module.clone(), name.as_str());
                    if let Some(product) = static_constants.get(&const_id)
                        && let Some(val_id) = product.value
                        && let Ok(val) = static_values.get(val_id)
                    {
                        let target = field.value_type.scalar_inner();
                        let ok = match val {
                            StaticValueData::Bool(_) => matches!(target, CliFieldValueType::Bool),
                            StaticValueData::Int(_) => matches!(target, CliFieldValueType::Int | CliFieldValueType::Float),
                            StaticValueData::Float(_) => matches!(target, CliFieldValueType::Float),
                            StaticValueData::String(_) => matches!(target, CliFieldValueType::String),
                            _ => true,
                        };
                        if !ok {
                            diags.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::CliDeriveDefaultTypeMismatch,
                                format!(
                                    "`@defaultValue({name})` constant does not match field type `{}`",
                                    field.value_type.display_name()
                                ),
                                def_expr.range,
                            ));
                        }
                    }
                }
            }
        }
    }
}

fn slice_range(text: &str, start: usize, end: usize) -> Option<&str> {
    if start <= end && end <= text.len() && text.is_char_boundary(start) && text.is_char_boundary(end) {
        Some(&text[start..end])
    } else {
        None
    }
}

fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.name == name)
}

fn attr_range(attrs: &[Attribute], name: &str) -> Option<SourceRange> {
    attrs.iter().find(|a| a.name == name).map(|a| a.range)
}

fn first_arg_expr<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a Expr> {
    let attr = attrs.iter().find(|a| a.name == name)?;
    pack_item_expr(attr.arguments.first()?)
}

fn pack_item_expr(item: &PackItem) -> Option<&Expr> {
    match item {
        PackItem::Positional { expr, .. } | PackItem::Labeled { value: expr, .. } | PackItem::Expand { expr, .. } => Some(expr),
    }
}

fn attr_string(attrs: &[Attribute], name: &str) -> Option<String> {
    match first_arg_expr(attrs, name)? {
        Expr::String { value, .. } => Some(value.clone()),
        _ => None,
    }
}

fn attr_all_strings(attrs: &[Attribute], name: &str) -> Vec<String> {
    attrs
        .iter()
        .filter(|a| a.name == name)
        .filter_map(|a| match a.arguments.first().and_then(pack_item_expr)? {
            Expr::String { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

fn attr_string_list(attrs: &[Attribute], name: &str) -> Vec<String> {
    let Some(expr) = first_arg_expr(attrs, name) else {
        return Vec::new();
    };
    let Expr::BracketLiteral(bracket) = expr else {
        return Vec::new();
    };
    bracket
        .elements
        .iter()
        .filter_map(|el| match el {
            BracketLiteralElement::Element {
                expr: Expr::String { value, .. },
                ..
            } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

fn parse_deprecation(attrs: &[Attribute]) -> Option<CliDeprecationPlan> {
    let attr = attrs.iter().find(|a| a.name == "deprecated")?;
    let mut message = String::new();
    let mut replacement = None;
    for (idx, item) in attr.arguments.iter().enumerate() {
        match item {
            PackItem::Positional {
                expr: Expr::String { value, .. },
                ..
            } if idx == 0 => {
                message = value.clone();
            }
            PackItem::Labeled {
                label: telos_ast::ast::PackLabel::Static { text, .. },
                value: Expr::String { value, .. },
                ..
            } if text == "replacement" => {
                replacement = Some(value.clone());
            }
            PackItem::Labeled {
                label: telos_ast::ast::PackLabel::Static { text, .. },
                value: Expr::UnqualifiedCall(call),
                ..
            } if text == "replacement" && call.name == "Some" => {
                if let Some(Expr::String { value, .. }) = call.args.first().and_then(pack_item_expr) {
                    replacement = Some(value.clone());
                }
            }
            _ => {}
        }
    }
    Some(CliDeprecationPlan { message, replacement })
}

fn parse_aliases(attrs: &[Attribute], module_id: &ModuleId, diags: &mut Vec<SemanticDiagnostic>) -> Vec<CliAliasPlan> {
    let mut out = Vec::new();
    for attr in attrs {
        let hidden = match attr.name.as_str() {
            "alias" => false,
            "hiddenAlias" => true,
            _ => continue,
        };
        if let Some(Expr::String { value, range }) = attr.arguments.first().and_then(pack_item_expr) {
            if !is_valid_spelling(value) {
                diags.push(SemanticDiagnostic::error_in(
                    module_id.clone(),
                    DiagnosticCode::CliDeriveInvalidSpelling,
                    format!("invalid alias spelling `{value}`"),
                    *range,
                ));
                continue;
            }
            out.push(CliAliasPlan {
                spelling: value.clone(),
                hidden,
                deprecation: None,
                range: *range,
            });
        }
    }
    out
}

fn parse_default_expr(attrs: &[Attribute], source_text: &str) -> Option<CliDefaultExpr> {
    let attr = attrs.iter().find(|a| a.name == "defaultValue")?;
    let expr = attr.arguments.first().and_then(pack_item_expr)?;
    let range = expr.range();
    match expr {
        Expr::String { value, .. } => Some(CliDefaultExpr {
            source_expr: quote_telos_string(value),
            display: value.clone(),
            kind: CliDefaultKind::String(value.clone()),
            range,
        }),
        Expr::Int { digits, .. } => Some(CliDefaultExpr {
            source_expr: digits.clone(),
            display: digits.clone(),
            kind: CliDefaultKind::Int,
            range,
        }),
        Expr::Float { value, .. } => {
            let s = value.to_string();
            Some(CliDefaultExpr {
                source_expr: s.clone(),
                display: s,
                kind: CliDefaultKind::Float,
                range,
            })
        }
        Expr::Boolean { value, .. } => {
            let s = value.to_string();
            Some(CliDefaultExpr {
                source_expr: s.clone(),
                display: s,
                kind: CliDefaultKind::Bool,
                range,
            })
        }
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Minus | UnaryOp::Plus) => {
            let sign = if matches!(unary.op, UnaryOp::Minus) { "-" } else { "" };
            match &unary.expr {
                Expr::Int { digits, .. } => {
                    let s = format!("{sign}{digits}");
                    Some(CliDefaultExpr {
                        source_expr: s.clone(),
                        display: s,
                        kind: CliDefaultKind::Int,
                        range,
                    })
                }
                Expr::Float { value, .. } => {
                    let s = format!("{sign}{value}");
                    Some(CliDefaultExpr {
                        source_expr: s.clone(),
                        display: s,
                        kind: CliDefaultKind::Float,
                        range,
                    })
                }
                _ => {
                    let raw = slice_range(source_text, range.start, range.end)?.trim().to_string();
                    Some(CliDefaultExpr {
                        source_expr: raw.clone(),
                        display: raw,
                        kind: CliDefaultKind::OtherExpr,
                        range,
                    })
                }
            }
        }
        Expr::Var { value, .. } => Some(CliDefaultExpr {
            source_expr: value.clone(),
            display: value.clone(),
            kind: CliDefaultKind::ConstIdent(value.clone()),
            range,
        }),
        _ => {
            let raw = slice_range(source_text, range.start, range.end)?.trim().to_string();
            Some(CliDefaultExpr {
                source_expr: raw.clone(),
                display: raw,
                kind: CliDefaultKind::OtherExpr,
                range,
            })
        }
    }
}

/// Quotes a string literal in Telos source syntax.
pub fn quote_telos_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Collects all identifiers appearing in a parsed module AST so synthetic
/// elaboration names never collide with user identifiers.
pub fn collect_module_identifiers(program: &Program) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for stmt in &program.statements {
        match stmt {
            Statement::Data(d) => {
                names.insert(d.name.clone());
                match &d.shape {
                    AlgebraicShapeSyntax::Product(p) => {
                        for c in p.components() {
                            names.insert(c.local_name.clone());
                        }
                    }
                    AlgebraicShapeSyntax::Sum(s) => {
                        for case in &s.cases {
                            names.insert(case.name.clone());
                            match &case.payload {
                                CasePayloadSyntax::Tuple { parameters, .. } => {
                                    for p in parameters {
                                        names.insert(p.name.clone());
                                    }
                                }
                                CasePayloadSyntax::Record { components, .. } => {
                                    for c in components {
                                        names.insert(c.local_name.clone());
                                    }
                                }
                                CasePayloadSyntax::Singleton => {}
                            }
                        }
                    }
                    AlgebraicShapeSyntax::IntrinsicFacade(_) => {}
                }
            }
            Statement::Class(c) => {
                names.insert(c.name.clone());
            }
            Statement::Trait(t) => {
                names.insert(t.name.clone());
            }
            Statement::TypeDefinition(d) => {
                names.insert(d.name.clone());
            }
            #[allow(deprecated)]
            Statement::TypeAlias(a) => {
                names.insert(a.name.clone());
            }
            Statement::Function(f) => {
                names.insert(f.behavior.name().to_string());
            }
            Statement::Let(l) => {
                if let telos_ast::ast::Pattern::Name { name, .. } = &l.pattern {
                    names.insert(name.clone());
                }
            }
            _ => {}
        }
    }
    names
}

/// Picks a fresh identifier with `base` prefix that is absent from `used`.
pub fn fresh_identifier(base: &str, used: &mut BTreeSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    let mut n = 1usize;
    loop {
        let candidate = format!("{base}_{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli_derive::render_cli_arguments_impl;
    use telos_modules::identity::{ModuleComponent, SyntheticProjectIdAllocator};
    use telos_modules::interface::InterfaceBuilder;
    use telos_modules::linker::ModuleLinker;
    use telos_modules::project::ProjectUniverse;
    use telos_modules::source::ModuleKind;

    fn syn_mod(pid: telos_modules::identity::SyntheticProjectId, path: &[&str]) -> ModuleId {
        let comps: Vec<ModuleComponent> = path.iter().map(|c| ModuleComponent::from_identifier(c).unwrap()).collect();
        ModuleId::synthetic(pid, ModulePath::from_components(comps))
    }

    fn plan_fixture(extra_modules: &[(&[&str], &str)], app_src: &str) -> (ModuleId, WorkspaceCliDerivationPlans) {
        let pid = SyntheticProjectIdAllocator.allocate();
        let cli_root = syn_mod(pid, &["cli"]);
        let cli_args = syn_mod(pid, &["cli", "arguments"]);
        let cli_value = syn_mod(pid, &["cli", "value"]);
        let cli_attrs = syn_mod(pid, &["cli", "attributes"]);
        let app_mod = syn_mod(pid, &["app"]);

        let cli_args_src = "trait CliArguments { Self.cli -> Int }\nexport CliArguments\n";
        let cli_value_src = "trait CliValue {}\nexport CliValue\n";
        let cli_attrs_src = "const data short(_ c: String)\nexport short\n";
        let cli_root_src = "expose .arguments\nexpose .value\nexpose .attributes\nfrom .arguments import CliArguments\nexport CliArguments\n";

        let mut all_mods: Vec<(ModuleId, ModuleKind, &str)> = vec![
            (cli_root.clone(), ModuleKind::Package, cli_root_src),
            (cli_args.clone(), ModuleKind::Module, cli_args_src),
            (cli_value.clone(), ModuleKind::Module, cli_value_src),
            (cli_attrs.clone(), ModuleKind::Module, cli_attrs_src),
            (app_mod.clone(), ModuleKind::Module, app_src),
        ];
        for (path, src) in extra_modules {
            all_mods.push((syn_mod(pid, path), ModuleKind::Module, *src));
        }

        let mut sources = BTreeMap::new();
        let mut unlinked = BTreeMap::new();
        let mut unlinked_arc = BTreeMap::new();
        for (id, kind, src) in &all_mods {
            let parsed = telos_ast::parse(src, 0);
            assert!(parsed.errors.is_empty(), "parse failed for {id}: {:?}", parsed.errors);
            let iface = InterfaceBuilder::build(id.clone(), *kind, &parsed.program).unwrap();
            unlinked.insert(id.clone(), iface.clone());
            unlinked_arc.insert(id.clone(), Arc::new(iface));
            sources.insert(
                id.clone(),
                Arc::new(ParsedModuleUnit::new(id.clone(), *kind, None, Arc::from(*src), Arc::new(parsed.program))),
            );
        }

        let mut resolved = BTreeMap::new();
        resolved.insert((cli_root.clone(), ".arguments".to_string()), cli_args.clone());
        for (id, _, src) in &all_mods {
            let parsed = telos_ast::parse(src, 0);
            for dep in &parsed.program.preamble.dependencies {
                let path = match dep {
                    telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(m)) => &m.path,
                    telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(s)) => &s.path,
                    telos_ast::ast::DependencyDecl::ReExport(r) => &r.path,
                    telos_ast::ast::DependencyDecl::Expose(_) => continue,
                };
                let key = path.to_string();
                let target = match key.as_str() {
                    "cli" => cli_root.clone(),
                    "cli.arguments" | ".arguments" => cli_args.clone(),
                    "cli.value" => cli_value.clone(),
                    "cli.attributes" => cli_attrs.clone(),
                    other => {
                        let parts: Vec<&str> = other.split('.').collect();
                        syn_mod(pid, &parts)
                    }
                };
                resolved.insert((id.clone(), key), target);
            }
        }

        let linker = ModuleLinker::new(Arc::new(ProjectUniverse::new()), unlinked);
        let sem = linker.link_semantic(app_mod.clone(), &resolved).unwrap();
        let linked = sem.to_unfinalized_program();
        let plans = plan_workspace_cli_derivations(&linked, Some(&sem), &sources, &unlinked_arc, None);
        (app_mod, plans)
    }

    #[test]
    fn resolves_aliases_module_imports_reexports_and_rejects_shadowed_and_unknown() {
        // Direct import + alias `as CA`
        let (_, res_alias) = plan_fixture(&[], "from cli.arguments import CliArguments as CA\ndata A(port: Int) deriving CA\n");
        assert!(res_alias.diagnostics.is_empty(), "{:?}", res_alias.diagnostics);
        assert_eq!(res_alias.plans.len(), 1);

        // Module alias `import cli.arguments as ca; deriving ca.CliArguments`
        let (_, res_mod) = plan_fixture(&[], "import cli.arguments as ca\ndata B(port: Int) deriving ca.CliArguments\n");
        assert!(res_mod.diagnostics.is_empty(), "{:?}", res_mod.diagnostics);
        assert_eq!(res_mod.plans.len(), 1);

        // Re-export through intermediate module
        let (_, res_reexport) = plan_fixture(
            &[(&["reexp"], "from cli.arguments import CliArguments\nexport CliArguments\n")],
            "from reexp import CliArguments\ndata C(port: Int) deriving CliArguments\n",
        );
        assert!(res_reexport.diagnostics.is_empty(), "{:?}", res_reexport.diagnostics);
        assert_eq!(res_reexport.plans.len(), 1);

        // Local shadowed `trait CliArguments` -> attr.deriving.unknown
        let (app_mod, res_shadow) = plan_fixture(&[], "trait CliArguments { Self.cli -> Int }\ndata S(port: Int) deriving CliArguments\n");
        let codes: Vec<_> = res_shadow.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![DiagnosticCode::AttrDerivingUnknown]);
        assert!(res_shadow.plans.is_empty());

        // Unknown `Ord` -> attr.deriving.unknown
        let (app_mod, res_ord) = plan_fixture(&[], "data P(_ x: Int) deriving Ord\n");
        let codes: Vec<_> = res_ord.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![DiagnosticCode::AttrDerivingUnknown]);

        // Class deriving canonical CliArguments -> attr.deriving.inapplicable
        let (app_mod, res_class) = plan_fixture(&[], "from cli.arguments import CliArguments\nclass C {} deriving CliArguments\n");
        let codes: Vec<_> = res_class.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert_eq!(codes, vec![DiagnosticCode::AttrDerivingInapplicable]);
    }

    #[test]
    fn reports_complete_source_ranged_cli_derivation_diagnostics() {
        // Aliased duplicate derivation, flag non-bool, countFlag non-int, rest non-list, required non-list, conflicting roles
        let (app_mod, res) = plan_fixture(
            &[],
            r#"
from cli.arguments import CliArguments
from cli.arguments import CliArguments as CA
data Bad(
  @flag f: Int,
  @countFlag c: String,
  @rest r: String,
  @required req: Int,
  @flag @option both: Bool,
) deriving (CliArguments, CA)
"#,
        );
        let codes: Vec<_> = res.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert!(codes.contains(&DiagnosticCode::CliDeriveDuplicateDerivation), "{codes:?}");
        assert!(codes.contains(&DiagnosticCode::CliDeriveFlagNonBool), "{codes:?}");
        assert!(codes.contains(&DiagnosticCode::CliDeriveCountFlagNonInt), "{codes:?}");
        assert!(codes.contains(&DiagnosticCode::CliDeriveRestNonList), "{codes:?}");
        assert!(codes.contains(&DiagnosticCode::CliDeriveRequiredNonList), "{codes:?}");
        assert!(codes.contains(&DiagnosticCode::CliDeriveConflictingRoles), "{codes:?}");

        // Duplicate long/short/alias, reserved -h / --help / --version, invalid spelling, multiple rest, positional order, default mismatch
        let (app_mod, res2) = plan_fixture(
            &[],
            r#"
from cli.arguments import CliArguments
@version("1.0")
data BadSpell(
  @short("h") a: Int,
  @short("!") b: Int,
  @long("help") c: Int,
  @long("version") d: Int,
  @long("dup") e1: Int,
  @long("dup") e2: Int,
  @short("x") s1: Int,
  @short("x") s2: Int,
  @alias("dup") al: Int,
  @defaultValue("oops") num: Int,
  @argument optPos: Option<String>,
  @argument reqAfterOpt: String,
  @rest r1: List<String>,
  @rest r2: List<String>,
) deriving CliArguments
"#,
        );
        let codes2: Vec<_> = res2.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert!(codes2.contains(&DiagnosticCode::CliDeriveReservedSpelling), "{codes2:?}");
        assert!(codes2.contains(&DiagnosticCode::CliDeriveInvalidSpelling), "{codes2:?}");
        assert!(codes2.contains(&DiagnosticCode::CliDeriveDuplicateLong), "{codes2:?}");
        assert!(codes2.contains(&DiagnosticCode::CliDeriveDuplicateShort), "{codes2:?}");
        assert!(codes2.contains(&DiagnosticCode::CliDeriveDuplicateAlias), "{codes2:?}");
        assert!(codes2.contains(&DiagnosticCode::CliDeriveDefaultTypeMismatch), "{codes2:?}");
        assert!(codes2.contains(&DiagnosticCode::CliDerivePositionalOrder), "{codes2:?}");
        assert!(codes2.contains(&DiagnosticCode::CliDeriveMultipleRest), "{codes2:?}");

        // Flatten cycle & collision
        let (app_mod, res_cycle) = plan_fixture(
            &[],
            r#"
from cli.arguments import CliArguments
data A(@flatten b: B) deriving CliArguments
data B(@flatten a: A) deriving CliArguments
"#,
        );
        let c_codes: Vec<_> = res_cycle.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert!(c_codes.contains(&DiagnosticCode::CliDeriveFlattenCycle), "{c_codes:?}");

        let (app_mod, res_coll) = plan_fixture(
            &[],
            r#"
from cli.arguments import CliArguments
data Shared(port: Int) deriving CliArguments
data Outer(@flatten s: Shared, port: Int) deriving CliArguments
"#,
        );
        let col_codes: Vec<_> = res_coll.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert!(col_codes.contains(&DiagnosticCode::CliDeriveFlattenCollision), "{col_codes:?}");

        // Duplicate sum command
        let (app_mod, res_dup_cmd) = plan_fixture(
            &[],
            r#"
from cli.arguments import CliArguments
data Cmd {
  @long("run") A
  @long("run") B
} deriving CliArguments
"#,
        );
        let d_codes: Vec<_> = res_dup_cmd.diagnostics[&app_mod].iter().map(|d| d.code).collect();
        assert!(d_codes.contains(&DiagnosticCode::CliDeriveDuplicateCommand), "{d_codes:?}");
    }

    #[test]
    fn extracts_doc_comments_negative_defaults_delegated_subcommands_and_renders_valid_ast() {
        let (_, res) = plan_fixture(
            &[],
            r#"
from cli.arguments import CliArguments

/// Shared logging options.
///
/// Controls verbosity across commands.
data SharedOpts(
  /// Enable verbose mode.
  @short("v") verbose: Bool,
  @defaultValue(-1) retries: Int,
) deriving CliArguments

/// Run HTTP server.
data ServeArgs(
  @flatten shared: SharedOpts,
  @short("p") @defaultValue(8080) @env("PORT") port: Int,
) deriving CliArguments

/// Main app CLI.
data AppCmd {
  /// Start server
  Serve(_ args: ServeArgs)
  /// Print status
  Status
} deriving CliArguments
"#,
        );
        assert!(res.diagnostics.is_empty(), "{:?}", res.diagnostics);
        assert_eq!(res.plans.len(), 3);
        let shared = res.plans.values().find(|p| p.type_name == "SharedOpts").unwrap();
        assert_eq!(shared.root.summary.as_deref(), Some("Shared logging options."));
        assert_eq!(shared.root.long_description.as_deref(), Some("Controls verbosity across commands."));
        let app = res.plans.values().find(|p| p.type_name == "AppCmd").unwrap();
        match &app.root.shape {
            CliCommandShapePlan::Group { subcommands } => {
                assert!(matches!(subcommands[0].kind, CliSubcommandKind::Delegated { .. }));
            }
            _ => panic!("expected group"),
        }
        for plan in res.plans.values() {
            let mut used = BTreeSet::new();
            let rendered = render_cli_arguments_impl(plan, "telosCli", &mut used);
            let parsed = telos_ast::parse(&rendered, 0);
            assert!(parsed.errors.is_empty(), "invalid rendered Telos:\n{rendered}\n{:?}", parsed.errors);
        }
    }
}
