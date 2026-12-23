//! Canonical `@deprecated` attribute metadata, validation, and warning helpers.

use crate::diagnostic::{DiagnosticCode, LintCode, SemanticDiagnostic};
use crate::identity::{CallableId, DataComponentId, DeclarationId, FieldId, ModuleId};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use telos_ast::ast::{AlgebraicShapeSyntax, Attribute, BehaviorMember, ClassMember, Expr, MemberBody, PackItem, PackLabel, Program, Statement};
use telos_common::range::SourceRange;

/// Canonical deprecation metadata attached to a declaration, callable, field,
/// or data/enum component.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DeprecationInfo {
    pub message: Option<Box<str>>,
    pub replacement: Option<Box<str>>,
}

impl DeprecationInfo {
    pub fn new(message: Option<impl Into<Box<str>>>, replacement: Option<impl Into<Box<str>>>) -> Self {
        Self {
            message: message.map(Into::into),
            replacement: replacement.map(Into::into),
        }
    }

    /// Formats the warning message body for a use of `subject`.
    pub fn warning_message(&self, subject: &str) -> String {
        match self.message.as_deref() {
            Some(msg) if !msg.is_empty() => format!("`{subject}` is deprecated: {msg}"),
            _ => format!("`{subject}` is deprecated"),
        }
    }

    /// Formats the optional help line suggesting a replacement.
    pub fn replacement_help(&self) -> Option<String> {
        self.replacement.as_deref().filter(|r| !r.is_empty()).map(|r| format!("replace with `{r}`"))
    }

    /// Formats a Markdown banner suitable for LSP hover responses.
    pub fn hover_banner(&self, subject: &str) -> String {
        let mut out = format!("**Deprecated** (`{subject}`)");
        if let Some(msg) = self.message.as_deref().filter(|m| !m.is_empty()) {
            out.push_str(": ");
            out.push_str(msg);
        }
        if let Some(repl) = self.replacement.as_deref().filter(|r| !r.is_empty()) {
            out.push_str(&format!("\n\nReplace with `{repl}`."));
        }
        out
    }
}

/// Snapshot-owned table of validated `@deprecated` metadata indexed by
/// canonical semantic identity.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeprecationTable {
    pub declarations: BTreeMap<DeclarationId, DeprecationInfo>,
    pub callables: BTreeMap<CallableId, DeprecationInfo>,
    pub fields: BTreeMap<FieldId, DeprecationInfo>,
    pub data_components: BTreeMap<DataComponentId, DeprecationInfo>,
}

impl DeprecationTable {
    pub fn is_empty(&self) -> bool {
        self.declarations.is_empty() && self.callables.is_empty() && self.fields.is_empty() && self.data_components.is_empty()
    }

    pub fn declaration(&self, id: &DeclarationId) -> Option<&DeprecationInfo> {
        self.declarations.get(id)
    }

    pub fn callable(&self, id: &CallableId) -> Option<&DeprecationInfo> {
        self.callables.get(id)
    }

    pub fn field(&self, id: &FieldId) -> Option<&DeprecationInfo> {
        self.fields.get(id)
    }

    pub fn data_component(&self, id: &DataComponentId) -> Option<&DeprecationInfo> {
        self.data_components.get(id)
    }

    pub fn merge_from(&mut self, other: &DeprecationTable) {
        self.declarations.extend(other.declarations.iter().map(|(k, v)| (k.clone(), v.clone())));
        self.callables.extend(other.callables.iter().map(|(k, v)| (k.clone(), v.clone())));
        self.fields.extend(other.fields.iter().map(|(k, v)| (k.clone(), v.clone())));
        self.data_components.extend(other.data_components.iter().map(|(k, v)| (k.clone(), v.clone())));
    }

    /// Deterministically hashes this table into a fingerprint hasher.
    pub fn hash_into(&self, hasher: &mut impl Hasher) {
        "DeprecationTable/v1".hash(hasher);
        self.declarations.len().hash(hasher);
        for (id, info) in &self.declarations {
            id.hash(hasher);
            info.hash(hasher);
        }
        self.callables.len().hash(hasher);
        for (id, info) in &self.callables {
            id.hash(hasher);
            info.hash(hasher);
        }
        self.fields.len().hash(hasher);
        for (id, info) in &self.fields {
            id.hash(hasher);
            info.hash(hasher);
        }
        self.data_components.len().hash(hasher);
        for (id, info) in &self.data_components {
            id.hash(hasher);
            info.hash(hasher);
        }
    }

    /// Collects validated `@deprecated` metadata from parsed module sources.
    pub fn build_from_sources<'a>(
        sources: impl IntoIterator<Item = (&'a ModuleId, &'a Program)>,
        diagnostics: &mut BTreeMap<ModuleId, Vec<SemanticDiagnostic>>,
    ) -> Self {
        let mut table = Self::default();
        for (module, program) in sources {
            let diags = diagnostics.entry(module.clone()).or_default();
            collect_program_deprecations(module, program, &mut table, diags);
        }
        table
    }

    /// Returns `true` if `owner` is itself a deprecated callable or lives inside
    /// a deprecated declaration.
    pub fn is_owner_deprecated(&self, owner: &crate::identity::SourceOwner) -> bool {
        match owner {
            crate::identity::SourceOwner::Callable(callable_id) => {
                self.callables.contains_key(callable_id)
                    || match &callable_id.owner {
                        crate::identity::CallableOwnerId::Declaration(decl) => self.declarations.contains_key(decl),
                        _ => false,
                    }
            }
            crate::identity::SourceOwner::Module(_) => false,
        }
    }

    /// Emits `lint.deprecated` warnings for every recorded reference to a
    /// deprecated declaration, callable, field, or data component, suppressing
    /// references whose enclosing owner is already deprecated.
    pub fn emit_use_site_warnings(
        &self,
        source_index: &crate::source_index::SourceSemanticIndex,
        diagnostics: &mut BTreeMap<ModuleId, Vec<SemanticDiagnostic>>,
    ) {
        if self.is_empty() {
            return;
        }
        use crate::identity::{SemanticTargetId, SourceOwner};

        let refs = source_index.references();
        let emit_for_target =
            |target: &SemanticTargetId, subject: &str, info: &DeprecationInfo, diagnostics: &mut BTreeMap<ModuleId, Vec<SemanticDiagnostic>>| {
                let sites = refs.lexical_references(target).iter().chain(refs.semantic_references(target).iter());
                for site_id in sites {
                    if self.is_owner_deprecated(&site_id.owner) {
                        continue;
                    }
                    let Some(site) = source_index.source_site(site_id) else {
                        continue;
                    };
                    let module = match &site_id.owner {
                        SourceOwner::Module(m) => m.clone(),
                        SourceOwner::Callable(c) => match &c.owner {
                            crate::identity::CallableOwnerId::Declaration(decl) => decl.module.clone(),
                            _ => continue,
                        },
                    };
                    diagnostics
                        .entry(module.clone())
                        .or_default()
                        .push(deprecation_warning(module, site.range, subject, info));
                }
            };

        for (decl_id, info) in &self.declarations {
            emit_for_target(&SemanticTargetId::Declaration(decl_id.clone()), &decl_id.name, info, diagnostics);
        }
        for (callable_id, info) in &self.callables {
            let subject = callable_id.selector.to_string();
            emit_for_target(&SemanticTargetId::Callable(callable_id.clone()), &subject, info, diagnostics);
        }
        for (field_id, info) in &self.fields {
            emit_for_target(&SemanticTargetId::Field(field_id.clone()), &field_id.name, info, diagnostics);
        }
        for (component_id, info) in &self.data_components {
            let subject = format!("{}.{}", component_id.owner.name, component_id.index);
            emit_for_target(&SemanticTargetId::DataComponent(component_id.clone()), &subject, info, diagnostics);
        }
    }
}

fn collect_program_deprecations(module: &ModuleId, program: &Program, table: &mut DeprecationTable, diagnostics: &mut Vec<SemanticDiagnostic>) {
    use crate::identity::DispatchSide;
    use telos_ast::ast::MemberSideSyntax;

    for stmt in &program.statements {
        match stmt {
            Statement::Class(class_def) => {
                let decl_id = DeclarationId::new(module.clone(), class_def.name.as_str().into());
                if let Some(info) = parse_deprecated_attributes(module, &class_def.attributes, diagnostics) {
                    table.declarations.insert(decl_id.clone(), info);
                }
                for member in &class_def.members {
                    match member {
                        ClassMember::Method(m) => {
                            if let Some(info) = parse_deprecated_attributes(module, &m.attributes, diagnostics) {
                                if let Some(selector) = telos_ast::ast::selector_for_behavior_member(&BehaviorMember::Method(m.clone())) {
                                    let side = if m.side == MemberSideSyntax::Class {
                                        DispatchSide::Class
                                    } else {
                                        DispatchSide::Instance
                                    };
                                    table.callables.insert(CallableId::new(decl_id.clone(), selector, side), info);
                                }
                            }
                            for param in &m.params {
                                reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
                            }
                        }
                        ClassMember::Getter(g) => {
                            if let Some(info) = parse_deprecated_attributes(module, &g.attributes, diagnostics) {
                                if let Some(selector) = telos_ast::ast::selector_for_behavior_member(&BehaviorMember::Getter(g.clone())) {
                                    let side = if g.side == MemberSideSyntax::Class {
                                        DispatchSide::Class
                                    } else {
                                        DispatchSide::Instance
                                    };
                                    table.callables.insert(CallableId::new(decl_id.clone(), selector, side), info);
                                }
                            }
                        }
                        ClassMember::Setter(s) => {
                            if let Some(info) = parse_deprecated_attributes(module, &s.attributes, diagnostics) {
                                if let Some(selector) = telos_ast::ast::selector_for_behavior_member(&BehaviorMember::Setter(s.clone())) {
                                    let side = if s.side == MemberSideSyntax::Class {
                                        DispatchSide::Class
                                    } else {
                                        DispatchSide::Instance
                                    };
                                    table.callables.insert(CallableId::new(decl_id.clone(), selector, side), info);
                                }
                            }
                            reject_deprecated_on_illegal_target(module, &s.param.attributes, "parameter", diagnostics);
                        }
                        ClassMember::Field(f) => {
                            if let Some(info) = parse_deprecated_attributes(module, &f.attributes, diagnostics) {
                                let side = if f.side == MemberSideSyntax::Class {
                                    DispatchSide::Class
                                } else {
                                    DispatchSide::Instance
                                };
                                table.fields.insert(FieldId::new(decl_id.clone(), f.name.as_str(), side), info);
                            }
                        }
                        ClassMember::Initializer(c) => {
                            let _ = parse_deprecated_attributes(module, &c.attributes, diagnostics);
                            for param in &c.params {
                                reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
                            }
                        }
                        ClassMember::Index(idx) => {
                            if let Some(info) = parse_deprecated_attributes(module, &idx.attributes, diagnostics) {
                                if let Some(selector) = telos_ast::ast::selector_for_behavior_member(&BehaviorMember::Index(idx.clone())) {
                                    let side = if idx.side == MemberSideSyntax::Class {
                                        DispatchSide::Class
                                    } else {
                                        DispatchSide::Instance
                                    };
                                    table.callables.insert(CallableId::new(decl_id.clone(), selector, side), info);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Statement::Trait(trait_def) => {
                let decl_id = DeclarationId::new(module.clone(), trait_def.name.as_str().into());
                if let Some(info) = parse_deprecated_attributes(module, &trait_def.attributes, diagnostics) {
                    table.declarations.insert(decl_id.clone(), info);
                }
                for member in &trait_def.members {
                    if let Some(behavior) = member.behavior() {
                        validate_behavior_member(module, behavior, diagnostics);
                    }
                }
            }
            Statement::Data(data_def) => {
                let decl_id = DeclarationId::new(module.clone(), data_def.name.as_str().into());
                if let Some(info) = parse_deprecated_attributes(module, &data_def.attributes, diagnostics) {
                    table.declarations.insert(decl_id, info);
                }
                if let AlgebraicShapeSyntax::Sum(sum) = &data_def.shape {
                    for case in &sum.cases {
                        let _ = parse_deprecated_attributes(module, &case.attributes, diagnostics);
                    }
                }
            }
            Statement::Function(fn_def) => {
                let info = match &fn_def.behavior {
                    BehaviorMember::Method(m) => {
                        let info = parse_deprecated_attributes(module, &m.attributes, diagnostics);
                        for param in &m.params {
                            reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
                        }
                        validate_body(module, &m.body, diagnostics);
                        info
                    }
                    BehaviorMember::Getter(g) => {
                        let info = parse_deprecated_attributes(module, &g.attributes, diagnostics);
                        validate_body(module, &g.body, diagnostics);
                        info
                    }
                    BehaviorMember::Setter(s) => {
                        let info = parse_deprecated_attributes(module, &s.attributes, diagnostics);
                        reject_deprecated_on_illegal_target(module, &s.param.attributes, "parameter", diagnostics);
                        validate_body(module, &s.body, diagnostics);
                        info
                    }
                    BehaviorMember::Index(idx) => {
                        let info = parse_deprecated_attributes(module, &idx.attributes, diagnostics);
                        for param in &idx.params {
                            reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
                        }
                        validate_body(module, &idx.body, diagnostics);
                        info
                    }
                };
                if let Some(info) = info {
                    if let Some(callable_id) = crate::module_functions::callable_id_for_function(module.clone(), fn_def) {
                        table.callables.insert(callable_id, info);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Constructs a canonical `lint.deprecated` warning diagnostic.
pub fn deprecation_warning(module: ModuleId, range: SourceRange, subject: &str, info: &DeprecationInfo) -> SemanticDiagnostic {
    let mut diag = SemanticDiagnostic::warning_in(module, DiagnosticCode::Lint(LintCode::Deprecated), info.warning_message(subject), range);
    if let Some(help) = info.replacement_help() {
        diag = diag.with_note(help);
    }
    diag
}

/// Returns `true` if `attr` is `@deprecated`.
pub fn is_deprecated_attribute(attr: &Attribute) -> bool {
    attr.name == "deprecated"
}

/// Parses and validates a single `@deprecated` attribute according to
/// `deprecation-and-lints.md` §2.1.
pub fn parse_deprecated_attribute(module: &ModuleId, attr: &Attribute, diagnostics: &mut Vec<SemanticDiagnostic>) -> Option<DeprecationInfo> {
    if !is_deprecated_attribute(attr) {
        return None;
    }
    if attr.arguments.is_empty() {
        return Some(DeprecationInfo::default());
    }

    let mut has_positional = false;
    let mut has_labeled = false;
    let mut message: Option<Box<str>> = None;
    let mut replacement: Option<Box<str>> = None;
    let mut valid = true;

    for (index, item) in attr.arguments.iter().enumerate() {
        match item {
            PackItem::Positional { expr, range } => {
                has_positional = true;
                if has_labeled {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        module.clone(),
                        DiagnosticCode::AttributeInvalidArgs,
                        "@deprecated cannot mix positional and labeled arguments",
                        *range,
                    ));
                    valid = false;
                    continue;
                }
                if index > 0 {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        module.clone(),
                        DiagnosticCode::AttributeInvalidArgs,
                        "@deprecated accepts at most one positional string literal message",
                        *range,
                    ));
                    valid = false;
                    continue;
                }
                match extract_plain_string_literal(expr) {
                    Some(text) => message = Some(text),
                    None => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            module.clone(),
                            DiagnosticCode::AttributeInvalidArgs,
                            "@deprecated message argument must be a non-interpolated string literal",
                            *range,
                        ));
                        valid = false;
                    }
                }
            }
            PackItem::Labeled { label, value, range } => {
                has_labeled = true;
                if has_positional {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        module.clone(),
                        DiagnosticCode::AttributeInvalidArgs,
                        "@deprecated cannot mix positional and labeled arguments",
                        *range,
                    ));
                    valid = false;
                    continue;
                }
                let label_text = match label {
                    PackLabel::Static { text, .. } => text.as_str(),
                    PackLabel::Computed { range: label_range, .. } => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            module.clone(),
                            DiagnosticCode::AttributeInvalidArgs,
                            "@deprecated requires static `message:` or `replacement:` labels",
                            *label_range,
                        ));
                        valid = false;
                        continue;
                    }
                };
                match label_text {
                    "message" => {
                        if message.is_some() {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::AttributeInvalidArgs,
                                "duplicate `message:` argument in @deprecated",
                                *range,
                            ));
                            valid = false;
                        } else if let Some(text) = extract_plain_string_literal(value) {
                            message = Some(text);
                        } else {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::AttributeInvalidArgs,
                                "@deprecated `message:` argument must be a non-interpolated string literal",
                                *range,
                            ));
                            valid = false;
                        }
                    }
                    "replacement" => {
                        if replacement.is_some() {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::AttributeInvalidArgs,
                                "duplicate `replacement:` argument in @deprecated",
                                *range,
                            ));
                            valid = false;
                        } else if let Some(text) = extract_plain_string_literal(value) {
                            replacement = Some(text);
                        } else {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module.clone(),
                                DiagnosticCode::AttributeInvalidArgs,
                                "@deprecated `replacement:` argument must be a non-interpolated string literal",
                                *range,
                            ));
                            valid = false;
                        }
                    }
                    other => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            module.clone(),
                            DiagnosticCode::AttributeInvalidArgs,
                            format!("unknown label `{other}:` in @deprecated; expected `message:` or `replacement:`"),
                            *range,
                        ));
                        valid = false;
                    }
                }
            }
            PackItem::Expand { range, .. } => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    module.clone(),
                    DiagnosticCode::AttributeInvalidArgs,
                    "@deprecated does not accept spread arguments",
                    *range,
                ));
                valid = false;
            }
        }
    }

    if valid { Some(DeprecationInfo { message, replacement }) } else { None }
}

/// Extracts at most one valid `@deprecated` attribute from `attrs`, diagnosing
/// duplicates with `DiagnosticCode::AttributeDuplicate`.
pub fn parse_deprecated_attributes(module: &ModuleId, attrs: &[Attribute], diagnostics: &mut Vec<SemanticDiagnostic>) -> Option<DeprecationInfo> {
    let mut found: Option<DeprecationInfo> = None;
    for attr in attrs {
        if !is_deprecated_attribute(attr) {
            continue;
        }
        if found.is_some() {
            diagnostics.push(SemanticDiagnostic::error_in(
                module.clone(),
                DiagnosticCode::AttributeDuplicate,
                "duplicate @deprecated attribute on the same item",
                attr.range,
            ));
            continue;
        }
        if let Some(info) = parse_deprecated_attribute(module, attr, diagnostics) {
            found = Some(info);
        }
    }
    found
}

fn extract_plain_string_literal(expr: &Expr) -> Option<Box<str>> {
    match expr {
        Expr::String { value, .. } => Some(value.as_str().into()),
        _ => None,
    }
}

/// Rejects `@deprecated` on illegal targets such as local bindings and
/// parameters.
pub fn reject_deprecated_on_illegal_target(module: &ModuleId, attrs: &[Attribute], target_desc: &str, diagnostics: &mut Vec<SemanticDiagnostic>) {
    for attr in attrs {
        if is_deprecated_attribute(attr) {
            diagnostics.push(SemanticDiagnostic::error_in(
                module.clone(),
                DiagnosticCode::AttributeIllegalTarget,
                format!("@deprecated is not allowed on {target_desc}"),
                attr.range,
            ));
        }
    }
}

/// Walks a parsed module AST to validate `@deprecated` attributes on
/// declarations, members, and illegal targets (parameters).
pub fn validate_module_deprecated_attributes(module: &ModuleId, program: &Program, diagnostics: &mut Vec<SemanticDiagnostic>) {
    for stmt in &program.statements {
        validate_stmt(module, stmt, diagnostics);
    }
}

fn validate_stmt(module: &ModuleId, stmt: &Statement, diagnostics: &mut Vec<SemanticDiagnostic>) {
    match stmt {
        Statement::Class(class_def) => {
            let _ = parse_deprecated_attributes(module, &class_def.attributes, diagnostics);
            for member in &class_def.members {
                validate_class_member(module, member, diagnostics);
            }
        }
        Statement::Trait(trait_def) => {
            let _ = parse_deprecated_attributes(module, &trait_def.attributes, diagnostics);
            for member in &trait_def.members {
                if let Some(behavior) = member.behavior() {
                    validate_behavior_member(module, behavior, diagnostics);
                }
            }
        }
        Statement::Data(data_def) => {
            let _ = parse_deprecated_attributes(module, &data_def.attributes, diagnostics);
            if let AlgebraicShapeSyntax::Sum(sum) = &data_def.shape {
                for case in &sum.cases {
                    let _ = parse_deprecated_attributes(module, &case.attributes, diagnostics);
                }
            }
        }
        Statement::Function(fn_def) => {
            validate_behavior_member(module, &fn_def.behavior, diagnostics);
        }
        _ => {}
    }
}

fn validate_body(module: &ModuleId, body: &MemberBody, diagnostics: &mut Vec<SemanticDiagnostic>) {
    if let Some(statements) = body.statements() {
        for s in statements {
            validate_stmt(module, s, diagnostics);
        }
    }
}

fn validate_behavior_member(module: &ModuleId, behavior: &BehaviorMember, diagnostics: &mut Vec<SemanticDiagnostic>) {
    match behavior {
        BehaviorMember::Method(m) => {
            let _ = parse_deprecated_attributes(module, &m.attributes, diagnostics);
            for param in &m.params {
                reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
            }
            validate_body(module, &m.body, diagnostics);
        }
        BehaviorMember::Getter(g) => {
            let _ = parse_deprecated_attributes(module, &g.attributes, diagnostics);
            validate_body(module, &g.body, diagnostics);
        }
        BehaviorMember::Setter(s) => {
            let _ = parse_deprecated_attributes(module, &s.attributes, diagnostics);
            reject_deprecated_on_illegal_target(module, &s.param.attributes, "parameter", diagnostics);
            validate_body(module, &s.body, diagnostics);
        }
        BehaviorMember::Index(idx) => {
            let _ = parse_deprecated_attributes(module, &idx.attributes, diagnostics);
            for param in &idx.params {
                reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
            }
            validate_body(module, &idx.body, diagnostics);
        }
    }
}

fn validate_class_member(module: &ModuleId, member: &ClassMember, diagnostics: &mut Vec<SemanticDiagnostic>) {
    match member {
        ClassMember::Method(m) => {
            let _ = parse_deprecated_attributes(module, &m.attributes, diagnostics);
            for param in &m.params {
                reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
            }
            validate_body(module, &m.body, diagnostics);
        }
        ClassMember::Getter(g) => {
            let _ = parse_deprecated_attributes(module, &g.attributes, diagnostics);
            validate_body(module, &g.body, diagnostics);
        }
        ClassMember::Setter(s) => {
            let _ = parse_deprecated_attributes(module, &s.attributes, diagnostics);
            reject_deprecated_on_illegal_target(module, &s.param.attributes, "parameter", diagnostics);
            validate_body(module, &s.body, diagnostics);
        }
        ClassMember::Field(f) => {
            let _ = parse_deprecated_attributes(module, &f.attributes, diagnostics);
        }
        ClassMember::Initializer(c) => {
            let _ = parse_deprecated_attributes(module, &c.attributes, diagnostics);
            for param in &c.params {
                reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
            }
            validate_body(module, &c.body, diagnostics);
        }
        ClassMember::Index(idx) => {
            let _ = parse_deprecated_attributes(module, &idx.attributes, diagnostics);
            for param in &idx.params {
                reject_deprecated_on_illegal_target(module, &param.attributes, "parameter", diagnostics);
            }
            validate_body(module, &idx.body, diagnostics);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::DiagnosticSeverity;
    use telos_type_meta::stable_hash::StableHasher;

    fn test_module() -> ModuleId {
        crate::core_surface::universe_module(&["test", "deprecation"])
    }

    fn parse(source: &str) -> Program {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "fixture parse errors: {:?}", parsed.errors);
        parsed.program
    }

    #[test]
    fn parses_all_three_valid_deprecated_forms() {
        let source = r#"
@deprecated
class Bare {}

@deprecated("Use NewOne")
class Positional {}

@deprecated(message: "Old API", replacement: "NewAPI")
class Labeled {}
"#;
        let module = test_module();
        let program = parse(source);
        let mut diags = BTreeMap::new();
        let table = DeprecationTable::build_from_sources([(&module, &program)], &mut diags);
        assert!(diags.values().all(Vec::is_empty), "unexpected diagnostics: {diags:?}");

        let bare = table.declaration(&DeclarationId::new(module.clone(), "Bare".into())).expect("Bare deprecated");
        assert_eq!(bare.message, None);
        assert_eq!(bare.replacement, None);

        let pos = table
            .declaration(&DeclarationId::new(module.clone(), "Positional".into()))
            .expect("Positional deprecated");
        assert_eq!(pos.message.as_deref(), Some("Use NewOne"));
        assert_eq!(pos.replacement, None);

        let lab = table
            .declaration(&DeclarationId::new(module.clone(), "Labeled".into()))
            .expect("Labeled deprecated");
        assert_eq!(lab.message.as_deref(), Some("Old API"));
        assert_eq!(lab.replacement.as_deref(), Some("NewAPI"));
    }

    #[test]
    fn rejects_invalid_duplicate_and_illegal_target_deprecated_forms() {
        let source = r#"
@deprecated(someVar)
class NonLiteral {}

@deprecated("msg", replacement: "foo")
class Mixed {}

@deprecated(since: "0.1")
class UnknownLabel {}

@deprecated
@deprecated("again")
class Duplicate {}

fn paramTarget(@deprecated x: Int) -> Int { x }
"#;
        let module = test_module();
        let program = parse(source);
        let mut diags = BTreeMap::new();
        let _table = DeprecationTable::build_from_sources([(&module, &program)], &mut diags);
        let codes: Vec<DiagnosticCode> = diags.get(&module).into_iter().flatten().map(|d| d.code).collect();

        assert!(
            codes.contains(&DiagnosticCode::AttributeInvalidArgs),
            "missing AttributeInvalidArgs in {codes:?}"
        );
        assert!(codes.contains(&DiagnosticCode::AttributeDuplicate), "missing AttributeDuplicate in {codes:?}");
        assert!(
            codes.contains(&DiagnosticCode::AttributeIllegalTarget),
            "missing AttributeIllegalTarget in {codes:?}"
        );
    }

    #[test]
    fn warning_formatting_and_hover_banner_match_spec() {
        let info = DeprecationInfo::new(Some("old helper"), Some("Display::toString"));
        assert_eq!(info.warning_message("Object#toString"), "`Object#toString` is deprecated: old helper");
        assert_eq!(info.replacement_help().as_deref(), Some("replace with `Display::toString`"));
        assert!(info.hover_banner("Object#toString").contains("**Deprecated**"));
        assert!(info.hover_banner("Object#toString").contains("Display::toString"));

        let diag = deprecation_warning(test_module(), SourceRange::new(0, 1), "Object#toString", &info);
        assert_eq!(diag.severity, DiagnosticSeverity::Warning);
        assert_eq!(diag.code, DiagnosticCode::Lint(LintCode::Deprecated));
        assert_eq!(diag.code.as_str(), "lint.deprecated");
        assert_eq!(
            DiagnosticCode::from_stable_code("lint.deprecated"),
            Some(DiagnosticCode::Lint(LintCode::Deprecated))
        );
        assert_eq!(
            DiagnosticCode::from_stable_code("lint.dbg_in_release"),
            Some(DiagnosticCode::Lint(LintCode::DbgInRelease))
        );
    }

    #[test]
    fn fingerprint_changes_when_deprecation_changes() {
        let module = test_module();
        let empty = DeprecationTable::default();
        let mut with_dep = DeprecationTable::default();
        with_dep
            .declarations
            .insert(DeclarationId::new(module, "Foo".into()), DeprecationInfo::new(Some("old"), None::<&str>));

        let mut h1 = StableHasher::new();
        empty.hash_into(&mut h1);
        let mut h2 = StableHasher::new();
        with_dep.hash_into(&mut h2);
        assert_ne!(h1.finish128(), h2.finish128());
    }

    #[test]
    fn owner_suppression_covers_deprecated_callable_and_enclosing_declaration() {
        let module = test_module();
        let decl_dep = DeclarationId::new(module.clone(), "OldType".into());
        let decl_ok = DeclarationId::new(module.clone(), "NewType".into());
        let sel = telos_common::selector::Selector::getter("foo").unwrap();
        let method_in_dep = CallableId::new(decl_dep.clone(), sel.clone(), crate::identity::DispatchSide::Instance);
        let method_dep = CallableId::new(decl_ok.clone(), sel.clone(), crate::identity::DispatchSide::Instance);
        let other_sel = telos_common::selector::Selector::getter("bar").unwrap();
        let method_ok = CallableId::new(decl_ok, other_sel, crate::identity::DispatchSide::Instance);

        let mut table = DeprecationTable::default();
        table.declarations.insert(decl_dep, DeprecationInfo::default());
        table.callables.insert(method_dep.clone(), DeprecationInfo::default());

        assert!(table.is_owner_deprecated(&crate::identity::SourceOwner::Callable(method_in_dep)));
        assert!(table.is_owner_deprecated(&crate::identity::SourceOwner::Callable(method_dep)));
        assert!(!table.is_owner_deprecated(&crate::identity::SourceOwner::Callable(method_ok)));
        assert!(!table.is_owner_deprecated(&crate::identity::SourceOwner::Module(module)));
    }
}
