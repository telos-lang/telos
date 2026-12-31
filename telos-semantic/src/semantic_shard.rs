//! Retained source-local semantic structure for incremental workspace updates.

use crate::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide, FieldId, ImplId, ImplLocalId, ModuleId};
use crate::module_functions::ModuleFunctionTable;
use crate::source::ParsedModuleUnit;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use telos_ast::ast::{BehaviorMember, ClassMember, MemberBody, Statement, TypeAliasDef};
use telos_modules::declaration::{DeclarationBlueprint, DeclarationKind};
use telos_type_meta::stable_hash::StableHasher;

#[derive(Clone, Copy)]
enum StructuralBodyRange {
    Braced(telos_common::range::SourceRange),
    Exact(telos_common::range::SourceRange),
}

impl StructuralBodyRange {
    fn range(self) -> telos_common::range::SourceRange {
        match self {
            Self::Braced(range) | Self::Exact(range) => range,
        }
    }
}

/// Syntax coordinates tied to the shard's exact parsed source generation.
#[derive(Clone, Copy, Debug)]
pub(crate) enum CallableSourceLocation {
    ModuleFunction(usize),
    ClassMember(usize, usize),
    TraitMember(usize, usize),
}

#[derive(Clone, Debug)]
pub(crate) struct CallableSourceIndex {
    pub(crate) locations: BTreeMap<CallableId, CallableSourceLocation>,
    module_functions: Vec<(usize, CallableId)>,
}

impl CallableSourceIndex {
    fn new(source: &ParsedModuleUnit) -> Self {
        use crate::checker::declaration_signature as ids;
        let module_functions: Vec<_> = crate::module_functions::callable_ids_for_module_functions(&source.id, &source.program.statements).collect();
        let mut locations = BTreeMap::new();
        for (index, callable) in &module_functions {
            locations.entry(callable.clone()).or_insert(CallableSourceLocation::ModuleFunction(*index));
        }
        for (statement_index, statement) in source.program.statements.iter().enumerate() {
            match statement {
                Statement::Class(class) => {
                    let owner = DeclarationId::new(source.id.clone(), class.name.clone().into());
                    for (member_index, (member, id)) in class.members.iter().zip(ids::callable_ids_for_members(&owner, &class.members)).enumerate() {
                        let id = match member {
                            ClassMember::Initializer(initializer) => ids::initializer_body_id(&owner, initializer),
                            _ => id,
                        };
                        if let Some(id) = id {
                            locations
                                .entry(id)
                                .or_insert(CallableSourceLocation::ClassMember(statement_index, member_index));
                        }
                    }
                }
                Statement::Trait(trait_def) => {
                    let owner = CallableOwnerId::Declaration(DeclarationId::new(source.id.clone(), trait_def.name.clone().into()));
                    for (member_index, member) in trait_def.members.iter().enumerate() {
                        if let Some(member) = member.behavior() {
                            if let Some(id) = ids::callable_id_for_syntax(&owner, ids::CallableSyntaxRef::from(member), behavior_side(member)) {
                                locations
                                    .entry(id)
                                    .or_insert(CallableSourceLocation::TraitMember(statement_index, member_index));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Self { locations, module_functions }
    }
}

/// Source-local declaration structure retained between semantic snapshots.
///
/// This shard contains syntax that can be extracted without solving cross-module
/// meaning. TypeStore forms, resolved aliases, hierarchy edges, and callable
/// products remain owned by the shared semantic workspace and its DB queries.
#[derive(Clone, Debug)]
pub struct ModuleSemanticStructureShard {
    /// Canonical module identity owned by this shard.
    pub module: ModuleId,
    /// Parsed source retained for query inputs and source provenance.
    pub source: Arc<ParsedModuleUnit>,
    pub(crate) callable_source_index: Arc<CallableSourceIndex>,
    /// Stable declaration blueprints needed for predeclaration.
    pub declarations: Arc<[DeclarationBlueprint]>,
    /// Alias identities declared by this module.
    pub aliases: Arc<[DeclarationId]>,
    /// Header input fingerprints keyed by declaration identity.
    pub declaration_header_fingerprints: Arc<BTreeMap<DeclarationId, u64>>,
    /// Direct superclass input fingerprints keyed by declaration identity.
    pub hierarchy_edge_fingerprints: Arc<BTreeMap<DeclarationId, u64>>,
    /// Callable declaration/signature input fingerprints keyed by callable identity.
    pub callable_signature_fingerprints: Arc<BTreeMap<CallableId, u64>>,
    /// Field declaration/signature input fingerprints keyed by field identity.
    pub field_signature_fingerprints: Arc<BTreeMap<FieldId, u64>>,
    /// Callable body input fingerprints keyed by callable identity.
    pub callable_body_fingerprints: Arc<BTreeMap<CallableId, u64>>,
    /// Exact conformance source incarnations, including behavior bodies.
    /// Keys use statement-local identity; movement across statements is not
    /// assumed to preserve an implementation incarnation.
    pub conformance_source_fingerprints: Arc<BTreeMap<ImplId, u64>>,
    /// Formal conformance contributions, including associated-type members.
    pub conformance_formal_fingerprints: Arc<BTreeMap<ImplId, u64>>,
    /// Module-function signature fingerprints, kept separate until their
    /// canonical signatures participate in ordinary callable scheduling.
    pub module_function_signature_fingerprints: Arc<BTreeMap<CallableId, u64>>,
    /// Module-function body fingerprints, kept separate until body checking
    /// is supported by the ordinary callable work queue.
    pub module_function_body_fingerprints: Arc<BTreeMap<CallableId, u64>>,
    /// Canonical selector identities and source metadata for module functions.
    pub module_functions: Arc<ModuleFunctionTable>,
    /// Diagnostics for rejected or colliding module-function declarations.
    pub module_function_diagnostics: Arc<[crate::diagnostic::SemanticDiagnostic]>,
    /// Retained alias source descriptors, avoiding a workspace-wide AST scan
    /// when only a different module changes.
    pub alias_sources: Arc<BTreeMap<DeclarationId, TypeAliasDef>>,
    /// Source identity used to decide whether this shard can be retained.
    pub source_fingerprint: u64,
}

impl ModuleSemanticStructureShard {
    /// Extracts source-local declaration structure once for one parsed module.
    #[allow(deprecated)]
    pub fn from_source(source: Arc<ParsedModuleUnit>) -> Arc<Self> {
        let fingerprint = Self::structural_fingerprint(&source);
        Self::from_source_with_fingerprint(source, fingerprint)
    }

    /// Select a replacement for one exact parsed unit. The fingerprint is
    /// computed once and never supplied by a caller for a different unit.
    pub(crate) fn select_changed_source(source: Arc<ParsedModuleUnit>, previous: Option<&Arc<Self>>, allow_structural_reuse: bool) -> (Arc<Self>, bool, usize) {
        let (fingerprint, range_deletions) = Self::structural_fingerprint_with_work(&source);
        if allow_structural_reuse
            && let Some(previous) = previous
            && fingerprint == previous.source_fingerprint
        {
            return (Self::with_source_and_fingerprint(previous, source, fingerprint), true, range_deletions);
        }
        (Self::from_source_with_fingerprint(source, fingerprint), false, range_deletions)
    }

    #[allow(deprecated)]
    fn from_source_with_fingerprint(source: Arc<ParsedModuleUnit>, source_fingerprint: u64) -> Arc<Self> {
        let mut declarations = Vec::new();
        let mut aliases = Vec::new();
        let mut declaration_header_fingerprints = BTreeMap::new();
        let mut hierarchy_edge_fingerprints = BTreeMap::new();
        let mut callable_signature_fingerprints = BTreeMap::new();
        let mut field_signature_fingerprints = BTreeMap::new();
        let mut callable_body_fingerprints = BTreeMap::new();
        let mut module_function_signature_fingerprints = BTreeMap::new();
        let mut module_function_body_fingerprints = BTreeMap::new();
        let mut alias_sources = BTreeMap::new();
        let callable_source_index = Arc::new(CallableSourceIndex::new(&source));
        let module_function_collection = ModuleFunctionTable::collect(source.id.clone(), &source.program);
        for statement in &source.program.statements {
            let (name, kind) = match statement {
                Statement::Class(class_def) => (&class_def.name, DeclarationKind::Class),
                Statement::Data(data_def) => {
                    let kind = if data_def.is_sum() { DeclarationKind::Adt } else { DeclarationKind::Data };
                    (&data_def.name, kind)
                }
                Statement::Trait(trait_def) => (&trait_def.name, DeclarationKind::Trait),
                Statement::Protocol(protocol_def) => (&protocol_def.name, DeclarationKind::Alias),
                Statement::TypeAlias(alias) | Statement::TypeDefinition(alias) => {
                    let kind = if matches!(alias.body, telos_ast::ast::StaticDefinitionBody::Intrinsic { .. }) {
                        DeclarationKind::IntrinsicType
                    } else {
                        DeclarationKind::Alias
                    };
                    (&alias.name, kind)
                }
                _ => continue,
            };
            let declaration = DeclarationId::new(source.id.clone(), name.clone().into());
            declarations.push(DeclarationBlueprint { id: declaration.clone(), kind });
            if kind == DeclarationKind::Alias {
                aliases.push(declaration.clone());
            }
            match statement {
                Statement::Class(class_def) => {
                    declaration_header_fingerprints.insert(declaration.clone(), declaration_header_fingerprint(&source, class_def.range));
                    hierarchy_edge_fingerprints.insert(
                        declaration.clone(),
                        hierarchy_fingerprint(
                            &source,
                            class_def.superclass.as_ref().map(|superclass| superclass.range),
                            crate::types::relation::ClassInheritancePolicy {
                                is_base: class_def.is_base,
                                is_sealed: class_def.is_sealed,
                            },
                        ),
                    );
                    collect_class_member_fingerprints(
                        &source,
                        &declaration,
                        &class_def.members,
                        &mut callable_signature_fingerprints,
                        &mut field_signature_fingerprints,
                        &mut callable_body_fingerprints,
                    );
                }
                Statement::Data(data_def) => {
                    declaration_header_fingerprints.insert(declaration.clone(), declaration_header_fingerprint(&source, data_def.range));
                    hierarchy_edge_fingerprints.insert(
                        declaration.clone(),
                        hierarchy_fingerprint(&source, None, crate::types::relation::ClassInheritancePolicy::default()),
                    );
                }
                Statement::Trait(trait_def) => {
                    declaration_header_fingerprints.insert(declaration.clone(), declaration_header_fingerprint(&source, trait_def.range));
                    collect_trait_member_fingerprints(
                        &source,
                        &CallableOwnerId::Declaration(declaration.clone()),
                        &trait_def.members,
                        &mut callable_signature_fingerprints,
                        &mut callable_body_fingerprints,
                    );
                }
                Statement::Protocol(protocol_def) => {
                    alias_sources.insert(declaration, protocol_def.to_type_alias_def());
                }
                Statement::TypeAlias(alias) | Statement::TypeDefinition(alias) => {
                    if matches!(alias.body, telos_ast::ast::StaticDefinitionBody::Intrinsic { .. }) {
                        declaration_header_fingerprints.insert(declaration.clone(), declaration_header_fingerprint(&source, alias.range));
                    } else {
                        alias_sources.insert(declaration, alias.clone());
                    }
                }
                _ => {}
            }
        }

        for (index, statement) in source.program.statements.iter().enumerate() {
            if let Statement::Impl(impl_def) = statement {
                let impl_id = ImplId::new(source.id.clone(), ImplLocalId(index as u32));
                collect_impl_member_fingerprints(
                    &source,
                    &impl_id,
                    impl_def,
                    &mut callable_signature_fingerprints,
                    &mut callable_body_fingerprints,
                );
            }
        }

        for (index, callable) in &callable_source_index.module_functions {
            let Statement::Function(function) = &source.program.statements[*index] else {
                unreachable!()
            };
            let callable = callable.clone();
            if !module_function_collection
                .table
                .by_selector(&callable.selector)
                .is_some_and(|declaration| declaration.callable().is_some_and(|entry| entry.same_entry(&callable)))
            {
                continue;
            }
            module_function_signature_fingerprints.insert(callable.clone(), module_function_signature_fingerprint(&source, function));
            if function.behavior.body().is_executable() {
                module_function_body_fingerprints.insert(callable, hash_body_source(&source, function.behavior.range()));
            }
        }

        let (conformance_source_fingerprints, conformance_formal_fingerprints) = conformance_fingerprints(&source);
        Arc::new(Self {
            module: source.id.clone(),
            source: source.clone(),
            callable_source_index,
            declarations: Arc::from(declarations.into_boxed_slice()),
            aliases: Arc::from(aliases.into_boxed_slice()),
            declaration_header_fingerprints: Arc::new(declaration_header_fingerprints),
            hierarchy_edge_fingerprints: Arc::new(hierarchy_edge_fingerprints),
            callable_signature_fingerprints: Arc::new(callable_signature_fingerprints),
            field_signature_fingerprints: Arc::new(field_signature_fingerprints),
            callable_body_fingerprints: Arc::new(callable_body_fingerprints),
            conformance_source_fingerprints: Arc::new(conformance_source_fingerprints),
            conformance_formal_fingerprints: Arc::new(conformance_formal_fingerprints),
            module_function_signature_fingerprints: Arc::new(module_function_signature_fingerprints),
            module_function_body_fingerprints: Arc::new(module_function_body_fingerprints),
            module_functions: Arc::new(module_function_collection.table),
            module_function_diagnostics: Arc::from(module_function_collection.diagnostics.into_boxed_slice()),
            alias_sources: Arc::new(alias_sources),
            source_fingerprint,
        })
    }

    pub(crate) fn source_module_functions(&self) -> impl Iterator<Item = (&telos_ast::ast::FunctionDef, &CallableId)> {
        self.callable_source_index.module_functions.iter().map(|(position, callable)| {
            let Statement::Function(function) = &self.source.program.statements[*position] else {
                unreachable!()
            };
            (function, callable)
        })
    }

    /// Computes source identity after removing callable body text.
    ///
    /// Declaration names, signatures, fields, aliases, and hierarchy syntax
    /// remain in the fingerprint. Callable implementation edits do not.
    pub fn structural_fingerprint(source: &ParsedModuleUnit) -> u64 {
        Self::structural_fingerprint_with_work(source).0
    }

    // Preserve the old byte stream, including recovery behavior. Count actual
    // range deletions rather than assuming all discovered ranges are valid.
    pub(crate) fn structural_fingerprint_with_work(source: &ParsedModuleUnit) -> (u64, usize) {
        let mut body_ranges = Vec::new();
        for statement in &source.program.statements {
            match statement {
                Statement::Class(class_def) => {
                    for member in &class_def.members {
                        if let Some(range) = class_member_body_range(member) {
                            body_ranges.push(StructuralBodyRange::Braced(range));
                        }
                    }
                }
                Statement::Impl(impl_def) => {
                    for member in &impl_def.members {
                        if let Some(range) = member.behavior().and_then(behavior_body_range) {
                            body_ranges.push(StructuralBodyRange::Braced(range));
                        }
                    }
                }
                Statement::Trait(trait_def) => {
                    for member in &trait_def.members {
                        if let Some(range) = member.behavior().and_then(behavior_body_range) {
                            body_ranges.push(StructuralBodyRange::Braced(range));
                        }
                    }
                }
                Statement::Function(function) => match function.behavior.body() {
                    MemberBody::Block(_) => body_ranges.push(StructuralBodyRange::Braced(function.behavior.range())),
                    MemberBody::Expression(expression) => body_ranges.push(StructuralBodyRange::Exact(expression.range())),
                    MemberBody::Declaration => {}
                },
                _ => {}
            }
        }

        body_ranges.sort_by_key(|range| std::cmp::Reverse(range.range().start));
        let mut text = source.text.to_string();
        let mut range_deletions = 0;
        for body_range in body_ranges {
            match body_range {
                StructuralBodyRange::Braced(range) => {
                    let Some((open, close)) = body_braces(&text, range.start, range.end) else {
                        continue;
                    };
                    text.replace_range(open + 1..close, "");
                    range_deletions += 1;
                }
                StructuralBodyRange::Exact(range)
                    if range.start <= range.end && range.end <= text.len() && text.is_char_boundary(range.start) && text.is_char_boundary(range.end) =>
                {
                    text.replace_range(range.start..range.end, "");
                    range_deletions += 1;
                }
                StructuralBodyRange::Exact(_) => {}
            }
        }

        let stripped = strip_comments_outside_strings(&text);
        let mut hasher = StableHasher::new();
        source.id.hash(&mut hasher);
        for word in stripped.split_whitespace() {
            word.hash(&mut hasher);
        }
        (hasher.finish(), range_deletions)
    }

    /// Retains source-local declaration structure while replacing the parsed
    /// source used by body and provenance queries. Module interfaces decide
    /// whether this contribution is structurally unchanged; body-only edits
    /// must not force declaration-shard reconstruction.
    pub fn with_source(previous: &Arc<Self>, source: Arc<ParsedModuleUnit>) -> Arc<Self> {
        let source_fingerprint = Self::structural_fingerprint(&source);
        Self::with_source_and_fingerprint(previous, source, source_fingerprint)
    }

    fn with_source_and_fingerprint(previous: &Arc<Self>, source: Arc<ParsedModuleUnit>, source_fingerprint: u64) -> Arc<Self> {
        let callable_source_index = Arc::new(CallableSourceIndex::new(&source));
        let module_function_collection = ModuleFunctionTable::collect(source.id.clone(), &source.program);
        let module_functions = if previous.module_functions.as_ref() == &module_function_collection.table {
            previous.module_functions.clone()
        } else {
            Arc::new(module_function_collection.table)
        };
        let module_function_diagnostics = if previous.module_function_diagnostics.as_ref() == module_function_collection.diagnostics.as_slice() {
            previous.module_function_diagnostics.clone()
        } else {
            Arc::from(module_function_collection.diagnostics.into_boxed_slice())
        };
        let (conformance_source_fingerprints, conformance_formal_fingerprints) = conformance_fingerprints(&source);
        Arc::new(Self {
            module: previous.module.clone(),
            source: source.clone(),
            callable_source_index: callable_source_index.clone(),
            declarations: previous.declarations.clone(),
            aliases: previous.aliases.clone(),
            declaration_header_fingerprints: previous.declaration_header_fingerprints.clone(),
            hierarchy_edge_fingerprints: previous.hierarchy_edge_fingerprints.clone(),
            callable_signature_fingerprints: previous.callable_signature_fingerprints.clone(),
            field_signature_fingerprints: previous.field_signature_fingerprints.clone(),
            callable_body_fingerprints: Arc::new(callable_body_fingerprints_for_source(&source)),
            conformance_source_fingerprints: Arc::new(conformance_source_fingerprints),
            conformance_formal_fingerprints: Arc::new(conformance_formal_fingerprints),
            module_function_signature_fingerprints: Arc::new(module_function_signature_fingerprints_for_source(
                &source,
                &module_functions,
                &callable_source_index,
            )),
            module_function_body_fingerprints: Arc::new(module_function_body_fingerprints_for_source(&source, &module_functions, &callable_source_index)),
            module_functions,
            module_function_diagnostics,
            alias_sources: previous.alias_sources.clone(),
            source_fingerprint,
        })
    }
}

fn conformance_fingerprints(source: &ParsedModuleUnit) -> (BTreeMap<ImplId, u64>, BTreeMap<ImplId, u64>) {
    let mut complete = BTreeMap::new();
    let mut formal = BTreeMap::new();
    for (index, statement) in source.program.statements.iter().enumerate() {
        let Statement::Impl(implementation) = statement else { continue };
        if !matches!(implementation.kind, telos_ast::ast::ImplKind::Conformance { .. }) {
            continue;
        }
        let id = ImplId::new(source.id.clone(), ImplLocalId(index as u32));
        complete.insert(id.clone(), hash_range(source, implementation.range));
        let body_ranges = implementation
            .members
            .iter()
            .filter_map(|member| member.behavior().and_then(behavior_body_range))
            .collect();
        // The complete impl range retains associated-type members and all
        // other non-behavior contributions, including bodyless impls.
        formal.insert(id, hash_range_without_bodies(source, implementation.range, body_ranges));
    }
    (complete, formal)
}

fn collect_class_member_fingerprints(
    source: &ParsedModuleUnit,
    owner: &DeclarationId,
    members: &[ClassMember],
    callable_signatures: &mut BTreeMap<CallableId, u64>,
    fields: &mut BTreeMap<FieldId, u64>,
    callable_bodies: &mut BTreeMap<CallableId, u64>,
) {
    for member in members {
        if let Some(callable) = crate::checker::declaration_signature::callable_id_for_member_in(owner, members, member) {
            callable_signatures.insert(callable.clone(), member_signature_fingerprint(source, member.range()));
            if class_member_body_range(member).is_some() {
                callable_bodies.insert(callable, hash_body_source(source, member.range()));
            }
        }
        if let Some(field) = crate::checker::declaration_signature::field_id_for_member(owner, member) {
            fields.insert(field, hash_range(source, member.range()));
        }
    }
}

fn callable_body_fingerprints_for_source(source: &ParsedModuleUnit) -> BTreeMap<CallableId, u64> {
    let mut callable_signatures = BTreeMap::new();
    let mut fields = BTreeMap::new();
    let mut callable_bodies = BTreeMap::new();
    for statement in &source.program.statements {
        match statement {
            Statement::Class(class_def) => {
                let owner = DeclarationId::new(source.id.clone(), class_def.name.clone().into());
                collect_class_member_fingerprints(source, &owner, &class_def.members, &mut callable_signatures, &mut fields, &mut callable_bodies);
            }
            Statement::Trait(trait_def) => {
                let owner = DeclarationId::new(source.id.clone(), trait_def.name.clone().into());
                collect_trait_member_fingerprints(
                    source,
                    &CallableOwnerId::Declaration(owner),
                    &trait_def.members,
                    &mut callable_signatures,
                    &mut callable_bodies,
                );
            }
            Statement::Impl(impl_def) => {
                let index = source
                    .program
                    .statements
                    .iter()
                    .position(|candidate| std::ptr::eq(candidate, statement))
                    .expect("impl statement must belong to its source");
                let impl_id = ImplId::new(source.id.clone(), ImplLocalId(index as u32));
                collect_impl_member_fingerprints(source, &impl_id, impl_def, &mut callable_signatures, &mut callable_bodies);
            }
            _ => {}
        }
    }
    callable_bodies
}

fn module_function_signature_fingerprints_for_source(
    source: &ParsedModuleUnit,
    module_functions: &ModuleFunctionTable,
    index: &CallableSourceIndex,
) -> BTreeMap<CallableId, u64> {
    let mut fingerprints = BTreeMap::new();
    for (position, callable) in &index.module_functions {
        let Statement::Function(function) = &source.program.statements[*position] else {
            unreachable!()
        };
        let callable = callable.clone();
        if module_functions
            .by_selector(&callable.selector)
            .is_some_and(|route| route.callable().is_some_and(|entry| entry.same_entry(&callable)))
        {
            fingerprints.insert(callable, module_function_signature_fingerprint(source, function));
        }
    }
    fingerprints
}

fn module_function_signature_fingerprint(source: &ParsedModuleUnit, function: &telos_ast::ast::FunctionDef) -> u64 {
    let range = function.behavior.range();
    match function.behavior.body() {
        MemberBody::Block(_) => hash_range_without_bodies(source, range, vec![range]),
        MemberBody::Expression(expression) => hash_range_without_ranges(source, range, vec![expression.range()]),
        MemberBody::Declaration => hash_range_without_bodies(source, range, Vec::new()),
    }
}

fn module_function_body_fingerprints_for_source(
    source: &ParsedModuleUnit,
    module_functions: &ModuleFunctionTable,
    index: &CallableSourceIndex,
) -> BTreeMap<CallableId, u64> {
    let mut fingerprints = BTreeMap::new();
    for (position, callable) in &index.module_functions {
        let Statement::Function(function) = &source.program.statements[*position] else {
            unreachable!()
        };
        if function.behavior.body().is_declaration() {
            continue;
        }
        let callable = callable.clone();
        if module_functions
            .by_selector(&callable.selector)
            .is_some_and(|route| route.callable().is_some_and(|entry| entry.same_entry(&callable)))
        {
            fingerprints.insert(callable, hash_body_source(source, function.behavior.range()));
        }
    }
    fingerprints
}

fn collect_impl_member_fingerprints(
    source: &ParsedModuleUnit,
    impl_id: &ImplId,
    impl_def: &telos_ast::ast::ImplDef,
    callable_signatures: &mut BTreeMap<CallableId, u64>,
    callable_bodies: &mut BTreeMap<CallableId, u64>,
) {
    let callable_owner = match &impl_def.kind {
        telos_ast::ast::ImplKind::Conformance { .. } => CallableOwnerId::Conformance(impl_id.clone()),
        telos_ast::ast::ImplKind::Inherent => match &impl_def.target.expr {
            telos_ast::ast::TypeAnnotationExpr::ExactEnumCase {
                enum_target,
                variant_name,
                payload_shape,
                ..
            } => {
                let Some(origin) = enum_target.origin_symbol_ref() else {
                    return;
                };
                if !origin.members.is_empty() {
                    return;
                }
                let decl = DeclarationId::new(source.id.clone(), origin.root.clone().into());
                let selector = telos_ast::selector::selector_from_exact_case_target(variant_name, payload_shape.as_ref());
                let variant_id = crate::identity::VariantId::new(decl, selector);
                CallableOwnerId::Variant(variant_id)
            }
            _ => {
                let Some(target) = impl_def.target.origin_symbol_ref() else {
                    return;
                };
                if !target.members.is_empty() {
                    return;
                }
                let owner = DeclarationId::new(source.id.clone(), target.root.clone().into());
                CallableOwnerId::Declaration(owner)
            }
        },
    };
    let context_fingerprint = impl_header_fingerprint(source, impl_def);
    for member in &impl_def.members {
        let Some(behavior) = member.behavior() else {
            continue;
        };
        collect_behavior_member_fingerprints(
            source,
            &callable_owner,
            std::slice::from_ref(behavior),
            callable_signatures,
            callable_bodies,
            Some(context_fingerprint),
        );
    }
}

fn collect_trait_member_fingerprints(
    source: &ParsedModuleUnit,
    callable_owner: &CallableOwnerId,
    members: &[telos_ast::ast::TraitMember],
    callable_signatures: &mut BTreeMap<CallableId, u64>,
    callable_bodies: &mut BTreeMap<CallableId, u64>,
) {
    for member in members {
        let Some(behavior) = member.behavior() else {
            continue;
        };
        collect_behavior_member_fingerprints(
            source,
            callable_owner,
            std::slice::from_ref(behavior),
            callable_signatures,
            callable_bodies,
            None,
        );
    }
}

fn collect_behavior_member_fingerprints(
    source: &ParsedModuleUnit,
    callable_owner: &CallableOwnerId,
    members: &[BehaviorMember],
    callable_signatures: &mut BTreeMap<CallableId, u64>,
    callable_bodies: &mut BTreeMap<CallableId, u64>,
    enclosing_context_fingerprint: Option<u64>,
) {
    for member in members {
        let syntax = crate::checker::declaration_signature::CallableSyntaxRef::from(member);
        let side = behavior_side(member);
        let Some(callable) = crate::checker::declaration_signature::callable_id_for_syntax(callable_owner, syntax, side) else {
            continue;
        };
        let signature_fingerprint = behavior_signature_fingerprint(source, member);
        callable_signatures.insert(
            callable.clone(),
            enclosing_context_fingerprint.map_or(signature_fingerprint, |context| combine_fingerprints(context, signature_fingerprint)),
        );
        if behavior_body_range(member).is_some() {
            let body_fingerprint = hash_body_source(source, member.range());
            callable_bodies.insert(
                callable,
                enclosing_context_fingerprint.map_or(body_fingerprint, |context| combine_fingerprints(context, body_fingerprint)),
            );
        }
    }
}

/// Hashes the portion of an impl that establishes the coordinate system for
/// every member body: its generic binders, target, and where clause.
fn impl_header_fingerprint(source: &ParsedModuleUnit, impl_def: &telos_ast::ast::ImplDef) -> u64 {
    let header_end = impl_def
        .members
        .iter()
        .filter_map(|member| member.behavior().map(|behavior| behavior.range().start))
        .min()
        .unwrap_or(impl_def.range.end);
    let mut hasher = StableHasher::new();
    source.id.hash(&mut hasher);
    source.text.get(impl_def.range.start..header_end).hash(&mut hasher);
    hasher.finish()
}

fn combine_fingerprints(context: u64, member: u64) -> u64 {
    let mut hasher = StableHasher::new();
    context.hash(&mut hasher);
    member.hash(&mut hasher);
    hasher.finish()
}

fn declaration_header_fingerprint(source: &ParsedModuleUnit, range: telos_common::range::SourceRange) -> u64 {
    let mut body_ranges = Vec::new();
    for statement in &source.program.statements {
        let statement_range = match statement {
            Statement::Class(class_def) if class_def.range == range => {
                body_ranges.extend(class_def.members.iter().filter_map(class_member_body_range));
                true
            }
            Statement::Data(data_def) if data_def.range == range => true,
            Statement::Trait(trait_def) if trait_def.range == range => {
                body_ranges.extend(trait_def.members.iter().filter_map(|member| member.behavior().and_then(behavior_body_range)));
                true
            }
            Statement::Protocol(protocol_def) if protocol_def.range == range => true,
            Statement::TypeDefinition(type_def) if type_def.range == range => true,
            _ => false,
        };
        if statement_range {
            break;
        }
    }
    hash_range_without_bodies(source, range, body_ranges)
}

fn hierarchy_fingerprint(
    source: &ParsedModuleUnit,
    range: Option<telos_common::range::SourceRange>,
    policy: crate::types::relation::ClassInheritancePolicy,
) -> u64 {
    let mut hasher = StableHasher::new();
    source.id.hash(&mut hasher);
    range.and_then(|range| source.text.get(range.start..range.end)).hash(&mut hasher);
    policy.hash(&mut hasher);
    hasher.finish()
}

fn member_signature_fingerprint(source: &ParsedModuleUnit, range: telos_common::range::SourceRange) -> u64 {
    hash_range_without_bodies(source, range, vec![range])
}

fn behavior_signature_fingerprint(source: &ParsedModuleUnit, behavior: &BehaviorMember) -> u64 {
    let range = behavior.range();
    hash_range_without_bodies(source, range, vec![range])
}

// Body products carry absolute expression, binding, and diagnostic ranges.
// Include the exact member's source position in the scheduling identity;
// do not widen source movement into a declaration or module contract change.
fn hash_body_source(source: &ParsedModuleUnit, range: telos_common::range::SourceRange) -> u64 {
    let mut hasher = StableHasher::new();
    hash_range(source, range).hash(&mut hasher);
    range.start.hash(&mut hasher);
    range.end.hash(&mut hasher);
    hasher.finish()
}

fn hash_range(source: &ParsedModuleUnit, range: telos_common::range::SourceRange) -> u64 {
    let mut hasher = StableHasher::new();
    source.id.hash(&mut hasher);
    source.text.get(range.start..range.end).hash(&mut hasher);
    hasher.finish()
}

fn hash_range_without_bodies(
    source: &ParsedModuleUnit,
    range: telos_common::range::SourceRange,
    mut body_ranges: Vec<telos_common::range::SourceRange>,
) -> u64 {
    let Some(raw_slice) = source.text.get(range.start..range.end) else {
        let mut hasher = StableHasher::new();
        source.id.hash(&mut hasher);
        return hasher.finish();
    };
    let mut text = raw_slice.to_string();
    body_ranges.sort_by_key(|body| std::cmp::Reverse(body.start));
    for body in body_ranges {
        if body.start < range.start || body.end > range.end {
            continue;
        }
        let rel_start = body.start - range.start;
        let rel_end = body.end - range.start;
        let Some((open, close)) = body_braces(&text, rel_start, rel_end) else {
            continue;
        };
        text.replace_range(open + 1..close, "");
    }
    let mut hasher = StableHasher::new();
    source.id.hash(&mut hasher);
    for word in text.split_whitespace() {
        word.hash(&mut hasher);
    }
    hasher.finish()
}

fn hash_range_without_ranges(
    source: &ParsedModuleUnit,
    range: telos_common::range::SourceRange,
    mut omitted_ranges: Vec<telos_common::range::SourceRange>,
) -> u64 {
    let Some(raw_slice) = source.text.get(range.start..range.end) else {
        let mut hasher = StableHasher::new();
        source.id.hash(&mut hasher);
        return hasher.finish();
    };
    let mut text = raw_slice.to_string();
    omitted_ranges.sort_by_key(|omitted| std::cmp::Reverse(omitted.start));
    for omitted in omitted_ranges {
        if omitted.start < range.start || omitted.end > range.end || omitted.start > omitted.end {
            continue;
        }
        let relative_start = omitted.start - range.start;
        let relative_end = omitted.end - range.start;
        text.replace_range(relative_start..relative_end, "");
    }
    let mut hasher = StableHasher::new();
    source.id.hash(&mut hasher);
    for word in text.split_whitespace() {
        word.hash(&mut hasher);
    }
    hasher.finish()
}

pub(crate) fn behavior_side(member: &BehaviorMember) -> DispatchSide {
    match member {
        BehaviorMember::Method(method) => crate::checker::declaration::syntax_side(method.side),
        BehaviorMember::Getter(getter) => crate::checker::declaration::syntax_side(getter.side),
        BehaviorMember::Setter(setter) => crate::checker::declaration::syntax_side(setter.side),
        BehaviorMember::Index(index) => crate::checker::declaration::syntax_side(index.side),
    }
}

fn class_member_body_range(member: &ClassMember) -> Option<telos_common::range::SourceRange> {
    match member {
        ClassMember::Method(method) if matches!(method.body, MemberBody::Block(_) | MemberBody::Expression(_)) => Some(method.range),
        ClassMember::Initializer(initializer) if matches!(initializer.body, MemberBody::Block(_) | MemberBody::Expression(_)) => Some(initializer.range),
        ClassMember::Getter(getter) if matches!(getter.body, MemberBody::Block(_) | MemberBody::Expression(_)) => Some(getter.range),
        ClassMember::Setter(setter) if matches!(setter.body, MemberBody::Block(_) | MemberBody::Expression(_)) => Some(setter.range),
        ClassMember::Index(index) => Some(index.range),
        _ => None,
    }
}

fn behavior_body_range(member: &BehaviorMember) -> Option<telos_common::range::SourceRange> {
    match member {
        BehaviorMember::Method(method) if matches!(method.body, MemberBody::Block(_) | MemberBody::Expression(_)) => Some(method.range),
        BehaviorMember::Getter(getter) if matches!(getter.body, MemberBody::Block(_) | MemberBody::Expression(_)) => Some(getter.range),
        BehaviorMember::Setter(setter) if matches!(setter.body, MemberBody::Block(_) | MemberBody::Expression(_)) => Some(setter.range),
        BehaviorMember::Index(index) => Some(index.range),
        _ => None,
    }
}

fn body_braces(text: &str, start: usize, end: usize) -> Option<(usize, usize)> {
    let end = end.min(text.len());
    let bytes = text.as_bytes();
    for open in start..end {
        if bytes.get(open) != Some(&b'{') {
            continue;
        }
        let Some(close) = matching_brace(text, open, end) else {
            continue;
        };
        if text[close + 1..end].trim().is_empty() {
            return Some((open, close));
        }
    }
    None
}

fn matching_brace(text: &str, open: usize, end: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut quote = None;
    let mut escaped = false;
    for index in open..end {
        let byte = *bytes.get(index)?;
        if let Some(delimiter) = quote {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == delimiter {
                quote = None;
            }
            continue;
        }
        if byte == b'"' || byte == b'\'' {
            quote = Some(byte);
            continue;
        }
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

/// Strips `//` line comments and `/* ... */` block comments outside string/char
/// literals so comment-only edits preserve structural shard fingerprints.
fn strip_comments_outside_strings(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(delim) = quote {
            let ch = text[i..].chars().next().unwrap();
            out.push(ch);
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == delim {
                quote = None;
            }
            i += ch.len_utf8();
            continue;
        }
        if b == b'"' || b == b'\'' {
            quote = Some(b);
            out.push(b as char);
            i += 1;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{ModuleSemanticStructureShard, behavior_side};
    use crate::checker::declaration_signature::CallableSyntaxRef;
    use crate::identity::{CallableOwnerId, DeclarationId, DispatchSide, ImplId, ImplLocalId, ModuleId};
    use crate::source::ParsedModuleUnit;
    use crate::source_index::{SourceIndexContext, build_source_scope_index};
    use std::sync::Arc;
    use telos_ast::ast::{BehaviorMember, Statement, TraitMember};
    use telos_modules::identity::{ModulePath, ResolvedProjectId};
    use telos_modules::source::ModuleKind;

    fn source(text: &str) -> Arc<ParsedModuleUnit> {
        let module = ModuleId::resolved(ResolvedProjectId::from_raw(8), ModulePath::root());
        let parsed = telos_ast::parse(text, 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
        Arc::new(ParsedModuleUnit::new(
            module,
            ModuleKind::Module,
            None,
            Arc::from(text),
            Arc::new(parsed.program),
        ))
    }

    #[test]
    fn conformance_member_fingerprints_use_impl_owner_in_cold_and_refresh_paths() {
        let first = source("trait Tagged { tag -> String }\nclass User {}\nimpl Tagged for User { tag -> String = \"a\" }\n");
        let shard = ModuleSemanticStructureShard::from_source(first.clone());
        let impl_id = ImplId::new(first.id.clone(), ImplLocalId(2));
        let callable = shard
            .callable_signature_fingerprints
            .keys()
            .find(|callable| callable.conformance_owner() == Some(&impl_id))
            .expect("conformance witness signature fingerprint")
            .clone();
        assert!(matches!(callable.owner, CallableOwnerId::Conformance(_)));
        assert!(shard.callable_body_fingerprints.contains_key(&callable));

        let second = source("trait Tagged { tag -> String }\nclass User {}\nimpl Tagged for User { tag -> String = \"b\" }\n");
        let refreshed = ModuleSemanticStructureShard::with_source(&shard, second);
        assert!(refreshed.callable_signature_fingerprints.contains_key(&callable));
        assert!(refreshed.callable_body_fingerprints.contains_key(&callable));
    }

    #[test]
    fn behavior_side_and_source_index_agree_for_class_side_requirements() {
        let text = r#"
trait Surface {
  Self.make() -> Int
  Self.value -> Int
  Self.value=(_ next: Int) -> Unit
  Self [_ index: Int] -> Int
}
"#;
        let parsed = telos_ast::parse(text, 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
        let program = Arc::new(parsed.program);
        let source = Arc::new(ParsedModuleUnit::new(
            ModuleId::resolved(ResolvedProjectId::from_raw(8), ModulePath::root()),
            ModuleKind::Module,
            None,
            Arc::from(text),
            Arc::clone(&program),
        ));
        let Statement::Trait(trait_def) = &program.statements[0] else {
            panic!("fixture must contain a trait");
        };
        let declaration = DeclarationId::new(source.id.clone(), trait_def.name.clone().into());
        let source_index = build_source_scope_index(source.id.clone(), &program, &SourceIndexContext::default());

        for member in &trait_def.members {
            let TraitMember::Behavior(member) = member else {
                continue;
            };
            let expected_side = match member {
                BehaviorMember::Index(_) => DispatchSide::Class,
                _ => DispatchSide::Class,
            };
            assert_eq!(behavior_side(member), expected_side);
            let syntax = CallableSyntaxRef::from(member);
            let callable =
                crate::checker::declaration_signature::callable_id_for_syntax(&CallableOwnerId::Declaration(declaration.clone()), syntax, expected_side)
                    .expect("canonical callable identity");
            if matches!(member, BehaviorMember::Index(_)) {
                assert!(
                    !source_index.callable_sources.contains_key(&callable),
                    "unsupported class-side index must not enter the source index as Class-side"
                );
            } else {
                assert!(source_index.callable_sources.contains_key(&callable), "source index must retain {callable:?}");
            }
        }
    }

    #[test]
    fn module_function_signatures_survive_body_edits_and_refresh_source_metadata() {
        let first = source("fn ping(_ value: Int) -> Int = value\nfn pi -> Int = 1\n");
        let shard = ModuleSemanticStructureShard::from_source(first.clone());
        let ping_selector = telos_common::selector::Selector::method("ping", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let ping = shard
            .module_functions
            .by_selector(&ping_selector)
            .expect("module function")
            .callable()
            .unwrap()
            .clone();
        let signature_before = shard.module_function_signature_fingerprints[&ping];
        let body_before = shard.module_function_body_fingerprints[&ping];

        let second = source("fn ping(_ value: Int) -> Int = value + 1\nfn pi -> Int = 1\n");
        assert_eq!(
            ModuleSemanticStructureShard::structural_fingerprint(&first),
            ModuleSemanticStructureShard::structural_fingerprint(&second),
            "module function bodies do not change declaration structure",
        );
        let refreshed = ModuleSemanticStructureShard::with_source(&shard, second.clone());
        assert_eq!(refreshed.module_function_signature_fingerprints[&ping], signature_before);
        assert_ne!(refreshed.module_function_body_fingerprints[&ping], body_before);
        assert_eq!(refreshed.module_functions.by_selector(&ping_selector).unwrap().callable().unwrap(), &ping);

        let Statement::Function(updated_ping) = &second.program.statements[0] else {
            panic!("fixture must start with a module function");
        };
        assert_eq!(
            refreshed.module_functions.by_selector(&ping_selector).unwrap().source_range,
            updated_ping.behavior.range(),
            "retained canonical identity must carry current source provenance",
        );
    }

    #[test]
    fn module_function_parameter_annotation_edits_change_the_signature_fingerprint() {
        let first = source("fn ping(_ value: Int) -> Int = value\n");
        let shard = ModuleSemanticStructureShard::from_source(first);
        let selector = telos_common::selector::Selector::method("ping", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let callable = shard.module_functions.by_selector(&selector).unwrap().callable().unwrap().clone();
        let before = shard.module_function_signature_fingerprints[&callable];

        let body_only = ModuleSemanticStructureShard::with_source(&shard, source("fn ping(_ value: Int) -> Int = value + 2\n"));
        assert_eq!(
            body_only.module_function_signature_fingerprints[&callable], before,
            "body edits keep the signature fingerprint"
        );

        let annotated = ModuleSemanticStructureShard::with_source(&shard, source("fn ping(_ value: Bool) -> Int = 1\n"));
        assert_eq!(annotated.module_functions.by_selector(&selector).unwrap().callable().unwrap(), &callable);
        assert_ne!(
            annotated.module_function_signature_fingerprints[&callable], before,
            "parameter annotations change the signature fingerprint"
        );
    }

    #[test]
    fn expression_bodied_module_function_body_edits_preserve_structure_and_signature() {
        let first = source("fn ping(_ value: Int) -> Int = value\n");
        let first_shard = ModuleSemanticStructureShard::from_source(first.clone());
        let selector = telos_common::selector::Selector::method("ping", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let callable = first_shard.module_functions.by_selector(&selector).unwrap().callable().unwrap().clone();
        let signature_before = first_shard.module_function_signature_fingerprints[&callable];
        let body_before = first_shard.module_function_body_fingerprints[&callable];

        let second = source("fn ping(_ value: Int) -> Int = value + 1\n");
        let refreshed = ModuleSemanticStructureShard::with_source(&first_shard, second.clone());
        let cold = ModuleSemanticStructureShard::from_source(second.clone());

        assert_eq!(
            ModuleSemanticStructureShard::structural_fingerprint(&first),
            ModuleSemanticStructureShard::structural_fingerprint(&second),
            "expression body edits do not change declaration structure",
        );
        assert_eq!(refreshed.module_function_signature_fingerprints[&callable], signature_before);
        assert_ne!(refreshed.module_function_body_fingerprints[&callable], body_before);
        assert_eq!(refreshed.module_function_signature_fingerprints, cold.module_function_signature_fingerprints);
        assert_eq!(refreshed.module_function_body_fingerprints, cold.module_function_body_fingerprints);

        let Statement::Function(updated_ping) = &second.program.statements[0] else {
            panic!("fixture must start with a module function");
        };
        let telos_ast::ast::MemberBody::Expression(expression) = updated_ping.behavior.body() else {
            panic!("fixture must use an expression body");
        };
        assert_eq!(
            &second.text[expression.range().start..expression.range().end],
            "value + 1",
            "the expression range remains the source span used for body removal",
        );
        assert_eq!(
            refreshed.module_functions.by_selector(&selector).unwrap().source_range,
            updated_ping.behavior.range(),
            "refresh retains the whole declaration as the current source span",
        );
    }

    #[test]
    fn block_bodied_module_function_fingerprints_keep_existing_body_boundary() {
        let first = source("fn ping(_ value: Int) -> Int { value }\n");
        let first_shard = ModuleSemanticStructureShard::from_source(first.clone());
        let selector = telos_common::selector::Selector::method("ping", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let callable = first_shard.module_functions.by_selector(&selector).unwrap().callable().unwrap().clone();
        let signature_before = first_shard.module_function_signature_fingerprints[&callable];
        let body_before = first_shard.module_function_body_fingerprints[&callable];

        let second = source("fn ping(_ value: Int) -> Int { value + 1 }\n");
        let refreshed = ModuleSemanticStructureShard::with_source(&first_shard, second.clone());

        assert_eq!(
            ModuleSemanticStructureShard::structural_fingerprint(&first),
            ModuleSemanticStructureShard::structural_fingerprint(&second),
            "block body edits do not change declaration structure",
        );
        assert_eq!(refreshed.module_function_signature_fingerprints[&callable], signature_before);
        assert_ne!(refreshed.module_function_body_fingerprints[&callable], body_before);
    }

    #[test]
    fn module_function_selector_edits_invalidate_the_old_callable_identity() {
        let first = source("fn parse(_ value: Int) -> Int = value\n");
        let shard = ModuleSemanticStructureShard::from_source(first);
        let old_selector = telos_common::selector::Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let old_callable = shard.module_functions.by_selector(&old_selector).unwrap().callable().unwrap().clone();

        let revised = source("fn parse(_ value: Int, mode: Bool) -> Int = value\n");
        let revised_shard = ModuleSemanticStructureShard::from_source(revised);
        let new_selector = telos_common::selector::Selector::method(
            "parse",
            [
                telos_common::selector::SelectorSlot::Positional,
                telos_common::selector::SelectorSlot::Label("mode".into()),
            ],
        )
        .unwrap();
        assert!(revised_shard.module_functions.by_selector(&old_selector).is_none());
        assert!(revised_shard.module_function_signature_fingerprints.get(&old_callable).is_none());
        assert!(revised_shard.module_functions.by_selector(&new_selector).is_some());
    }

    #[test]
    fn conformance_impl_method_body_edit_preserves_structural_fingerprint() {
        let first_text = r#"
fn validate(_ name: String) -> Unit {
  if name.size == 0 {
    return
  }
}
impl<R, A> Foo<R, A> for Bar where A |= Baz {
  register(
    _ target: R,
    _ context: A,
  ) -> Unit {
    validate("a")
  }
}
"#;
        let second_text = first_text.replace("validate(\"a\")", "let x = 1\n    validate(\"a\")");
        let first = source(first_text);
        let second = source(&second_text);
        let (fp1, del1) = ModuleSemanticStructureShard::structural_fingerprint_with_work(&first);
        let (fp2, del2) = ModuleSemanticStructureShard::structural_fingerprint_with_work(&second);
        assert_eq!(del1, 2, "expected both fn and impl method bodies to be deleted");
        assert_eq!(del2, 2, "expected both fn and impl method bodies to be deleted after edit");
        assert_eq!(fp1, fp2, "impl method body edits must not change structural fingerprint");
    }
}
