//! Canonical semantic documentation ownership, indexing, and resolution.
//!
//! Documentation in Telos/Telos is a compiler-owned presentation product
//! attached to canonical semantic identities (`DocumentationOwnerId`), never
//! textual names or raw strings.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use telos_ast::ast::{Attribute, ClassMember, Program, Statement};
use telos_ast::declaration_documentation_anchor;
use telos_common::range::SourceRange;
use telos_doc::{DocCommentKind, DocDirectiveSyntax, form_doc_blocks, parse_documentation};
pub use telos_doc::{DocDiagnostic, DocDiagnosticCode, DocDiagnosticSeverity, DocExampleMode, DocExampleSyntax, DocMemberSide, DocReferenceSyntax};
use telos_modules::{DeclarationId, ModuleId, ProjectIdentity};

use crate::CallableSignatureTable;
use crate::identity::{
    CallableId, CallableParameterId, DataComponentId, FieldId, SemanticTargetId, SourceSiteId, StaticCaseId, StaticDomainDeclarationId, VariantFamilyId,
    VariantFieldId, VariantId,
};
use crate::source_index::scope::{SourceBindingKind, SourceScopeIndex};
use crate::traits::AssociatedTypeRequirementId;
use crate::types::type_member::TypeMemberDeclarationId;

/// Canonical owner identity for documentation records.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DocumentationOwnerId {
    Module(ModuleId),
    Declaration(DeclarationId),
    Callable(CallableId),
    Field(FieldId),
    Variant(VariantId),
    VariantFamily(VariantFamilyId),
    VariantField(VariantFieldId),
    DataComponent(DataComponentId),
    StaticDomain(StaticDomainDeclarationId),
    StaticCase(StaticCaseId),
    AssociatedType(AssociatedTypeRequirementId),
    TypeMember(TypeMemberDeclarationId),
    Binding(SourceSiteId),
    ModuleBinding(telos_modules::linker::SymbolId),
}

impl TryFrom<&SemanticTargetId> for DocumentationOwnerId {
    type Error = ();

    fn try_from(target: &SemanticTargetId) -> Result<Self, Self::Error> {
        match target {
            SemanticTargetId::Module(id) => Ok(Self::Module(id.clone())),
            SemanticTargetId::Declaration(id) => Ok(Self::Declaration(id.clone())),
            SemanticTargetId::Callable(id) => Ok(Self::Callable(id.clone())),
            SemanticTargetId::Field(id) => Ok(Self::Field(id.clone())),
            SemanticTargetId::Variant(id) => Ok(Self::Variant(id.clone())),
            SemanticTargetId::VariantFamily(id) => Ok(Self::VariantFamily(id.clone())),
            SemanticTargetId::VariantField(id) => Ok(Self::VariantField(id.clone())),
            SemanticTargetId::DataComponent(id) => Ok(Self::DataComponent(id.clone())),
            SemanticTargetId::StaticDomain(id) => Ok(Self::StaticDomain(id.clone())),
            SemanticTargetId::StaticCase(id) => Ok(Self::StaticCase(id.clone())),
            SemanticTargetId::AssociatedType(id) => Ok(Self::AssociatedType(id.clone())),
            SemanticTargetId::TypeMember(id) => Ok(Self::TypeMember(id.clone())),
            SemanticTargetId::Binding(id) => Ok(Self::Binding(id.clone())),
            SemanticTargetId::ModuleBinding(id) => Ok(Self::ModuleBinding(id.clone())),
        }
    }
}

/// Provenance of a documentation record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DocumentationOrigin {
    Source { module: ModuleId, range: SourceRange },
    Native,
    Artifact { project: ProjectIdentity },
    LegacyModuleMetadata,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedParameterDoc {
    pub parameter_id: Option<CallableParameterId>,
    pub authored_name: Box<str>,
    pub description: Box<str>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTypeParameterDoc {
    pub authored_name: Box<str>,
    pub description: Box<str>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedReturnsDoc {
    pub description: Box<str>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedRaisesDoc {
    pub target: DocReferenceSyntax,
    pub description: Box<str>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedSeeDoc {
    pub targets: Box<[DocReferenceSyntax]>,
    pub range: SourceRange,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedDocDirective {
    Param(ResolvedParameterDoc),
    TypeParam(ResolvedTypeParameterDoc),
    Returns(ResolvedReturnsDoc),
    Raises(ResolvedRaisesDoc),
    See(ResolvedSeeDoc),
}

/// A fully resolved documentation record attached to a canonical semantic owner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentationRecord {
    pub owner: DocumentationOwnerId,
    pub summary: Option<Box<str>>,
    pub body_markdown: Box<str>,
    pub directives: Box<[ResolvedDocDirective]>,
    pub references: Box<[DocReferenceSyntax]>,
    pub examples: Box<[DocExampleSyntax]>,
    pub origin: DocumentationOrigin,
}

/// Immutable compiler-owned documentation index.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DocumentationIndex {
    by_owner: BTreeMap<DocumentationOwnerId, Arc<DocumentationRecord>>,
    by_module: BTreeMap<ModuleId, Vec<DocumentationOwnerId>>,
    diagnostics: BTreeMap<ModuleId, Vec<DocDiagnostic>>,
}

impl DocumentationIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, record: DocumentationRecord) {
        let owner = record.owner.clone();
        match &record.origin {
            DocumentationOrigin::Source { module, .. } => {
                self.by_module.entry(module.clone()).or_default().push(owner.clone());
            }
            DocumentationOrigin::Artifact { .. } => {
                if let Some(module) = crate::artifact::documentation::owner_module(&owner) {
                    self.by_module.entry(module).or_default().push(owner.clone());
                }
            }
            DocumentationOrigin::Native | DocumentationOrigin::LegacyModuleMetadata => {}
        }
        self.by_owner.insert(owner, Arc::new(record));
    }

    pub fn insert_diagnostic(&mut self, module: ModuleId, diagnostic: DocDiagnostic) {
        self.diagnostics.entry(module).or_default().push(diagnostic);
    }

    pub fn get(&self, owner: &DocumentationOwnerId) -> Option<&DocumentationRecord> {
        self.by_owner.get(owner).map(|r| r.as_ref())
    }

    pub fn get_arc(&self, owner: &DocumentationOwnerId) -> Option<Arc<DocumentationRecord>> {
        self.by_owner.get(owner).cloned()
    }

    pub fn len(&self) -> usize {
        self.by_owner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_owner.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&DocumentationOwnerId, &Arc<DocumentationRecord>)> {
        self.by_owner.iter()
    }

    pub fn for_module(&self, module: &ModuleId) -> impl Iterator<Item = &DocumentationRecord> {
        self.by_module
            .get(module)
            .into_iter()
            .flat_map(|owners| owners.iter().filter_map(|id| self.get(id)))
    }

    pub fn diagnostics(&self) -> &BTreeMap<ModuleId, Vec<DocDiagnostic>> {
        &self.diagnostics
    }

    pub fn diagnostics_for_module(&self, module: &ModuleId) -> &[DocDiagnostic] {
        self.diagnostics.get(module).map(|d| d.as_slice()).unwrap_or(&[])
    }
}

impl DocumentationIndex {
    /// Removes all documentation records and diagnostics owned by `module`.
    pub fn remove_module(&mut self, module: &ModuleId) {
        if let Some(owners) = self.by_module.remove(module) {
            for owner in owners {
                self.by_owner.remove(&owner);
            }
        }
        self.diagnostics.remove(module);
    }

    /// Rebuilds documentation only for `updated_modules` and drops `removed_modules`,
    /// preserving all other modules' records and diagnostics from `self`.
    pub fn update_from_sources<'a, U>(
        &self,
        sources: &BTreeMap<ModuleId, U>,
        updated_modules: &BTreeSet<ModuleId>,
        removed_modules: &BTreeSet<ModuleId>,
        source_index: &crate::source_index::SourceSemanticIndex,
        callable_signatures: &CallableSignatureTable,
    ) -> Self
    where
        U: AsRef<telos_modules::source::ParsedModuleUnit> + 'a,
    {
        let mut index = self.clone();
        for module_id in removed_modules {
            index.remove_module(module_id);
        }
        for module_id in updated_modules {
            index.remove_module(module_id);
            let Some(unit) = sources.get(module_id) else {
                continue;
            };
            let unit = unit.as_ref();
            let Some(module_source) = source_index.module(module_id) else {
                continue;
            };
            let (records, diagnostics) = build_module_documentation(
                module_id.clone(),
                &unit.text,
                &module_source.structure,
                callable_signatures,
                Some(&unit.program),
            );
            for record in records {
                index.insert(record);
            }
            for diagnostic in diagnostics {
                index.insert_diagnostic(module_id.clone(), diagnostic);
            }
        }
        index
    }

    /// Builds the documentation index for every module in `sources`.
    ///
    /// Modules without a source-index shard are skipped. Diagnostics for each
    /// module are retained next to its records.
    pub fn build_from_sources<'a, U>(
        sources: impl IntoIterator<Item = (&'a ModuleId, &'a U)>,
        source_index: &crate::source_index::SourceSemanticIndex,
        callable_signatures: &CallableSignatureTable,
    ) -> Self
    where
        U: AsRef<telos_modules::source::ParsedModuleUnit> + 'a,
    {
        let mut index = Self::new();
        for (module_id, unit) in sources {
            let unit = unit.as_ref();
            let Some(module_source) = source_index.module(module_id) else {
                continue;
            };
            let (records, diagnostics) = build_module_documentation(
                module_id.clone(),
                &unit.text,
                &module_source.structure,
                callable_signatures,
                Some(&unit.program),
            );
            for record in records {
                index.insert(record);
            }
            for diagnostic in diagnostics {
                index.insert_diagnostic(module_id.clone(), diagnostic);
            }
        }
        index
    }
}

/// Lists every owner in one module that can carry a documentation comment.
///
/// This is the denominator of documentation coverage: declarations, callables,
/// fields, and type members declared in `structure`.
pub fn documentable_owners(structure: &SourceScopeIndex) -> Vec<DocumentationOwnerId> {
    let declarations = structure.declaration_sources.keys().cloned().map(DocumentationOwnerId::Declaration);
    let callables = structure.callable_sources.keys().cloned().map(DocumentationOwnerId::Callable);
    let fields = structure.field_sources.keys().cloned().map(DocumentationOwnerId::Field);
    let type_members = structure.type_member_sources.keys().cloned().map(DocumentationOwnerId::TypeMember);
    declarations.chain(callables).chain(fields).chain(type_members).collect()
}

/// Builds documentation records and diagnostics for a single module unit.
pub fn build_module_documentation(
    module_id: ModuleId,
    source: &str,
    scope_index: &SourceScopeIndex,
    callable_signatures: &CallableSignatureTable,
    ast_program: Option<&Program>,
) -> (Vec<DocumentationRecord>, Vec<DocDiagnostic>) {
    let trivia = match telos_ast::scan_comment_trivia(source) {
        Ok(t) => t,
        Err(_) => return (Vec::new(), Vec::new()),
    };

    let doc_blocks = form_doc_blocks(source, &trivia);
    let mut records = Vec::new();
    let mut diagnostics = Vec::new();

    if let Some(program) = ast_program {
        let mut attr_docs = Vec::new();
        let mut attr_range = None;
        for meta in &program.preamble.metadata {
            if meta.name == "documentation" {
                for arg in &meta.arguments {
                    if let telos_ast::ast::MetadataLiteral::String(text) = arg {
                        let trimmed = text.trim();
                        if !trimmed.is_empty() {
                            attr_docs.push(trimmed.to_string());
                            attr_range.get_or_insert(meta.range);
                        }
                    }
                }
            }
        }
        if !attr_docs.is_empty() && !doc_blocks.iter().any(|b| matches!(b.kind, DocCommentKind::Inner)) {
            let body = attr_docs.join("\n\n");
            let summary = body.split("\n\n").next().map(|s| s.to_string().into_boxed_str());
            records.push(DocumentationRecord {
                owner: DocumentationOwnerId::Module(module_id.clone()),
                summary,
                body_markdown: body.into_boxed_str(),
                directives: Box::new([]),
                references: Box::new([]),
                examples: Box::new([]),
                origin: DocumentationOrigin::Source {
                    module: module_id.clone(),
                    range: attr_range.unwrap_or_default(),
                },
            });
        }
    }

    if doc_blocks.is_empty() {
        return (records, diagnostics);
    }

    // Map declaration and callable start positions to their anchors and owners
    let mut anchors = collect_documentable_anchors(scope_index, ast_program);
    anchors.sort_by_key(|a| a.anchor_start);

    for block in doc_blocks {
        match block.kind {
            DocCommentKind::Inner => {
                // Module-level doc comment: valid if in module preamble (before any declaration)
                let first_decl_start = anchors.first().map(|a| a.anchor_start).unwrap_or(usize::MAX);
                if block.source_range.end <= first_decl_start {
                    let parsed = parse_documentation(&block);
                    diagnostics.extend(parsed.diagnostics);

                    let record = DocumentationRecord {
                        owner: DocumentationOwnerId::Module(module_id.clone()),
                        summary: parsed.document.summary.map(|s| s.text),
                        body_markdown: parsed.document.body.text,
                        directives: Box::new([]),
                        references: parsed.document.references,
                        examples: parsed.document.examples,
                        origin: DocumentationOrigin::Source {
                            module: module_id.clone(),
                            range: block.source_range,
                        },
                    };
                    records.push(record);
                } else {
                    diagnostics.push(DocDiagnostic {
                        code: DocDiagnosticCode::MisplacedInnerDoc,
                        severity: DocDiagnosticSeverity::Error,
                        range: block.source_range,
                        message: "inner documentation comments (`//!`) are only supported at module level".into(),
                        labels: Box::new([]),
                    });
                }
            }
            DocCommentKind::Outer => {
                // Find target declarations
                let targets = find_attachment_targets(&anchors, source, block.source_range.end);
                if !targets.is_empty() {
                    let parsed = parse_documentation(&block);
                    diagnostics.extend(parsed.diagnostics);

                    for target in targets {
                        let (resolved_directives, dir_diags) = resolve_directives(&parsed.document.directives, &target.owner, scope_index, callable_signatures);
                        diagnostics.extend(dir_diags);

                        let record = DocumentationRecord {
                            owner: target.owner.clone(),
                            summary: parsed.document.summary.as_ref().map(|s| s.text.clone()),
                            body_markdown: parsed.document.body.text.clone(),
                            directives: resolved_directives.into_boxed_slice(),
                            references: parsed.document.references.clone(),
                            examples: parsed.document.examples.clone(),
                            origin: DocumentationOrigin::Source {
                                module: module_id.clone(),
                                range: block.source_range,
                            },
                        };
                        records.push(record);
                    }
                } else {
                    // Detached doc comment
                    diagnostics.push(DocDiagnostic {
                        code: DocDiagnosticCode::Dangling,
                        severity: DocDiagnosticSeverity::Warning,
                        range: block.source_range,
                        message: "documentation comment is not attached to any declaration".into(),
                        labels: Box::new([]),
                    });
                }
            }
        }
    }

    (records, diagnostics)
}

struct DocumentableAnchor {
    anchor_start: usize,
    owner: DocumentationOwnerId,
}

fn collect_documentable_anchors(scope_index: &SourceScopeIndex, ast_program: Option<&Program>) -> Vec<DocumentableAnchor> {
    let mut anchors = Vec::new();

    // Map ast declaration attributes
    let mut decl_attrs: BTreeMap<usize, &[Attribute]> = BTreeMap::new();
    if let Some(prog) = ast_program {
        for stmt in &prog.statements {
            match stmt {
                Statement::Class(c) => {
                    decl_attrs.insert(c.range.start, &c.attributes);
                    for m in &c.members {
                        match m {
                            ClassMember::Method(m) => {
                                decl_attrs.insert(m.range.start, &m.attributes);
                            }
                            ClassMember::Initializer(initializer) => {
                                decl_attrs.insert(initializer.range.start, &initializer.attributes);
                            }
                            ClassMember::StoredProperty(property) => {
                                decl_attrs.insert(property.range.start, &property.attributes);
                            }
                            ClassMember::Getter(g) => {
                                decl_attrs.insert(g.range.start, &g.attributes);
                            }
                            ClassMember::Setter(s) => {
                                decl_attrs.insert(s.range.start, &s.attributes);
                            }
                            ClassMember::Field(f) => {
                                decl_attrs.insert(f.range.start, &f.attributes);
                            }
                            ClassMember::Index(i) => {
                                decl_attrs.insert(i.range.start, &i.attributes);
                            }
                            ClassMember::TypeMember(tm) => {
                                decl_attrs.insert(tm.range.start, &tm.attributes);
                            }
                            ClassMember::Delegation(_) => {}
                        }
                    }
                }
                Statement::Data(d) => {
                    decl_attrs.insert(d.range.start, &d.attributes);
                }
                Statement::Function(f) => {
                    if let Some(callable) = crate::module_functions::callable_id_for_function_in(scope_index.module.clone(), &prog.statements, f) {
                        let attrs = match &f.behavior {
                            telos_ast::ast::BehaviorMember::Method(m) => m.attributes.as_slice(),
                            telos_ast::ast::BehaviorMember::Getter(g) => g.attributes.as_slice(),
                            telos_ast::ast::BehaviorMember::Setter(s) => s.attributes.as_slice(),
                            telos_ast::ast::BehaviorMember::Index(i) => i.attributes.as_slice(),
                        };
                        anchors.push(DocumentableAnchor {
                            anchor_start: declaration_documentation_anchor(f.range().start, attrs),
                            owner: DocumentationOwnerId::Callable(callable),
                        });
                    }
                }
                Statement::Trait(t) => {
                    decl_attrs.insert(t.range.start, &t.attributes);
                    // The associated-type site covers only the name, so a doc block above
                    // `type Item` would not be contiguous with it; anchor the whole declaration.
                    let owner = DeclarationId::new(scope_index.module.clone(), t.name.clone().into());
                    let associated = t.members.iter().filter_map(|member| match member {
                        telos_ast::ast::TraitMember::AssociatedType(declaration) => Some(declaration),
                        _ => None,
                    });
                    for (index, declaration) in associated.enumerate() {
                        anchors.push(DocumentableAnchor {
                            anchor_start: declaration_documentation_anchor(declaration.range.start, &declaration.attributes),
                            owner: DocumentationOwnerId::AssociatedType(AssociatedTypeRequirementId::new(owner.clone(), index as u32)),
                        });
                    }
                }
                Statement::Let(l) => {
                    for (site, binding_info) in &scope_index.bindings {
                        if matches!(
                            binding_info.kind,
                            SourceBindingKind::TopLevelLet | SourceBindingKind::TopLevelLetMut | SourceBindingKind::TopLevelConst
                        ) && binding_info.declaration_range.start >= l.range.start
                            && binding_info.declaration_range.end <= l.range.end
                        {
                            anchors.push(DocumentableAnchor {
                                anchor_start: l.range.start,
                                owner: DocumentationOwnerId::Binding(site.clone()),
                            });
                            anchors.push(DocumentableAnchor {
                                anchor_start: l.range.start,
                                owner: DocumentationOwnerId::ModuleBinding(telos_modules::linker::SymbolId {
                                    module: scope_index.module.clone(),
                                    name: binding_info.name.clone(),
                                }),
                            });
                        }
                    }
                }
                _ => {}
            }
        }
    }

    for (decl_id, info) in &scope_index.declaration_sources {
        let attrs = decl_attrs.get(&info.declaration_range.start).copied().unwrap_or(&[]);
        let anchor_start = declaration_documentation_anchor(info.declaration_range.start, attrs);
        anchors.push(DocumentableAnchor {
            anchor_start,
            owner: DocumentationOwnerId::Declaration(decl_id.clone()),
        });
    }

    for (callable_id, info) in &scope_index.callable_sources {
        let attrs = decl_attrs.get(&info.declaration_range.start).copied().unwrap_or(&[]);
        let anchor_start = declaration_documentation_anchor(info.declaration_range.start, attrs);
        anchors.push(DocumentableAnchor {
            anchor_start,
            owner: DocumentationOwnerId::Callable(callable_id.clone()),
        });
    }

    for (field_id, info) in &scope_index.field_sources {
        let attrs = decl_attrs.get(&info.declaration_range.start).copied().unwrap_or(&[]);
        let anchor_start = declaration_documentation_anchor(info.declaration_range.start, attrs);
        anchors.push(DocumentableAnchor {
            anchor_start,
            owner: DocumentationOwnerId::Field(field_id.clone()),
        });
    }

    for (type_member_id, info) in &scope_index.type_member_sources {
        anchors.push(DocumentableAnchor {
            anchor_start: info.declaration_range.start,
            owner: DocumentationOwnerId::TypeMember(type_member_id.clone()),
        });
    }

    for (site_id, target) in &scope_index.targets {
        if let Ok(owner) = DocumentationOwnerId::try_from(target) {
            match &owner {
                DocumentationOwnerId::Declaration(_)
                | DocumentationOwnerId::Callable(_)
                | DocumentationOwnerId::Field(_)
                | DocumentationOwnerId::TypeMember(_) => {}
                _ => {
                    if let Some(site) = scope_index.sites.get(site_id) {
                        anchors.push(DocumentableAnchor {
                            anchor_start: site.range.start,
                            owner,
                        });
                    }
                }
            }
        }
    }

    anchors
}

fn find_attachment_targets<'a>(anchors: &'a [DocumentableAnchor], source: &str, doc_end: usize) -> Vec<&'a DocumentableAnchor> {
    let mut targets = Vec::new();
    let mut target_start = None;
    for anchor in anchors {
        if anchor.anchor_start >= doc_end {
            match target_start {
                None => {
                    if is_contiguous_gap(source, doc_end, anchor.anchor_start) {
                        target_start = Some(anchor.anchor_start);
                        targets.push(anchor);
                    } else {
                        return Vec::new();
                    }
                }
                Some(start) => {
                    if anchor.anchor_start == start {
                        targets.push(anchor);
                    } else {
                        break;
                    }
                }
            }
        }
    }
    targets
}

fn is_contiguous_gap(source: &str, from: usize, to: usize) -> bool {
    if from > to || to > source.len() {
        return false;
    }
    let gap = &source[from..to];
    let mut newline_count = 0;
    let mut chars = gap.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            newline_count += 1;
        } else if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            newline_count += 1;
        } else if c != ' ' && c != '\t' {
            return false;
        }
    }
    newline_count <= 1
}

fn resolve_directives(
    directives: &[DocDirectiveSyntax],
    owner: &DocumentationOwnerId,
    scope_index: &SourceScopeIndex,
    callable_signatures: &CallableSignatureTable,
) -> (Vec<ResolvedDocDirective>, Vec<DocDiagnostic>) {
    let mut resolved = Vec::new();
    let mut diagnostics = Vec::new();

    let mut seen_params: BTreeMap<String, SourceRange> = BTreeMap::new();
    let mut seen_typeparams: BTreeMap<String, SourceRange> = BTreeMap::new();

    for dir in directives {
        match dir {
            DocDirectiveSyntax::Param { name, description, range } => {
                if let DocumentationOwnerId::Callable(callable_id) = owner {
                    if let Some(prev_range) = seen_params.insert(name.to_string(), *range) {
                        diagnostics.push(DocDiagnostic {
                            code: DocDiagnosticCode::DuplicateParam,
                            severity: DocDiagnosticSeverity::Error,
                            range: *range,
                            message: format!("duplicate parameter documentation for `{name}`").into_boxed_str(),
                            labels: Box::new([telos_doc::DocDiagnosticLabel {
                                range: prev_range,
                                message: "first parameter documentation here".into(),
                            }]),
                        });
                        continue;
                    }

                    let signature = callable_signatures.get(callable_id);
                    let param_id = signature.and_then(|sig| {
                        sig.parameters.iter().enumerate().find_map(|(idx, p)| {
                            if p.local_name.as_ref() == name.as_ref() || p.external_label.as_deref() == Some(name.as_ref()) {
                                Some(CallableParameterId::new(callable_id.clone(), idx as u32))
                            } else {
                                None
                            }
                        })
                    });

                    if param_id.is_none() {
                        diagnostics.push(DocDiagnostic {
                            code: DocDiagnosticCode::UnknownParameter,
                            severity: DocDiagnosticSeverity::Error,
                            range: *range,
                            message: format!("unknown parameter `{name}` in documentation").into_boxed_str(),
                            labels: Box::new([]),
                        });
                    }

                    resolved.push(ResolvedDocDirective::Param(ResolvedParameterDoc {
                        parameter_id: param_id,
                        authored_name: name.clone(),
                        description: description.text.clone(),
                        range: *range,
                    }));
                } else if matches!(owner, DocumentationOwnerId::Variant(_)) {
                    // A data variant is a constructor declaration. Its payload parameters are
                    // represented as variant fields rather than CallableParameterIds, but the
                    // authored directive still belongs on the variant's documentation record.
                    resolved.push(ResolvedDocDirective::Param(ResolvedParameterDoc {
                        parameter_id: None,
                        authored_name: name.clone(),
                        description: description.text.clone(),
                        range: *range,
                    }));
                } else {
                    diagnostics.push(DocDiagnostic {
                        code: DocDiagnosticCode::InvalidDirective,
                        severity: DocDiagnosticSeverity::Error,
                        range: *range,
                        message: "`@param` is only valid on callable or variant constructor declarations".into(),
                        labels: Box::new([]),
                    });
                }
            }
            DocDirectiveSyntax::TypeParam { name, description, range } => {
                if let Some(prev_range) = seen_typeparams.insert(name.to_string(), *range) {
                    diagnostics.push(DocDiagnostic {
                        code: DocDiagnosticCode::DuplicateTypeParam,
                        severity: DocDiagnosticSeverity::Error,
                        range: *range,
                        message: format!("duplicate type parameter documentation for `{name}`").into_boxed_str(),
                        labels: Box::new([telos_doc::DocDiagnosticLabel {
                            range: prev_range,
                            message: "first type parameter documentation here".into(),
                        }]),
                    });
                    continue;
                }

                // Verify that type parameter exists in scope
                let exists = match owner {
                    DocumentationOwnerId::Callable(_) | DocumentationOwnerId::Declaration(_) | DocumentationOwnerId::Variant(_) => {
                        // Check if type parameter binder exists in scopes
                        scope_index.scopes.values().any(|s| s.bindings.contains_key(name.as_ref()))
                    }
                    _ => false,
                };

                if !exists {
                    diagnostics.push(DocDiagnostic {
                        code: DocDiagnosticCode::UnknownTypeParam,
                        severity: DocDiagnosticSeverity::Error,
                        range: *range,
                        message: format!("unknown type parameter `{name}` in documentation").into_boxed_str(),
                        labels: Box::new([]),
                    });
                }

                resolved.push(ResolvedDocDirective::TypeParam(ResolvedTypeParameterDoc {
                    authored_name: name.clone(),
                    description: description.text.clone(),
                    range: *range,
                }));
            }
            DocDirectiveSyntax::Returns { description, range } => {
                if !matches!(owner, DocumentationOwnerId::Callable(_) | DocumentationOwnerId::Variant(_)) {
                    diagnostics.push(DocDiagnostic {
                        code: DocDiagnosticCode::InvalidReturns,
                        severity: DocDiagnosticSeverity::Error,
                        range: *range,
                        message: "`@returns` is only valid on callable or variant constructor declarations".into(),
                        labels: Box::new([]),
                    });
                }
                resolved.push(ResolvedDocDirective::Returns(ResolvedReturnsDoc {
                    description: description.text.clone(),
                    range: *range,
                }));
            }
            DocDirectiveSyntax::Raises { target, description, range } => {
                resolved.push(ResolvedDocDirective::Raises(ResolvedRaisesDoc {
                    target: target.clone(),
                    description: description.text.clone(),
                    range: *range,
                }));
            }
            DocDirectiveSyntax::See { targets, range } => {
                resolved.push(ResolvedDocDirective::See(ResolvedSeeDoc {
                    targets: targets.clone(),
                    range: *range,
                }));
            }
            DocDirectiveSyntax::Expect { .. } | DocDirectiveSyntax::Msg { .. } | DocDirectiveSyntax::Issue { .. } | DocDirectiveSyntax::Note { .. } => {}
        }
    }

    (resolved, diagnostics)
}
